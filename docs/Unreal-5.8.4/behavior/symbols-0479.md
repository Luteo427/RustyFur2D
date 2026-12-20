# Записи 478001–479000

[По модулям](README.md) · [Предыдущий том](symbols-0478.md) · [Следующий том](symbols-0480.md)

<a id="sym-478001"></a>

## TMetaHumanExportResponseSerializeOneTestError::RunTest

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanCaptureProtocolStack/Private/Tests/Export/TestExportResponse.cpp, строка 78 · function

```
IMPLEMENT_SIMPLE_AUTOMATION_TEST (TMetaHumanExportResponseSerializeOneTestError,"MetaHumanCaptureProtocolStack.Export.ExportResponse.SerializeOne.Error",EAutomationTestFlags_ApplicationContextMask|EAutomationTestFlags::SmokeFilter)bool TMetaHumanExportResponseSerializeOneTestError::RunTest(const FString & InParameters)
```

AST · строки 78–97

```
81 Объявляет — const FExportResponse::EStatus Status = FExportResponse::EStatus::Success;
82 Объявляет — const uint64 Length = 50;
84 Объявляет — TArray<uint8> Packet;
85 Вызывает Packet.Append(reinterpret_cast<const uint8*>(&Status), sizeof(Status))
86 Вызывает Packet.Append(reinterpret_cast<const uint8*>(&Length), sizeof(Length))
88 Объявляет — FFailedDataSender DataSender;
90 Объявляет — FExportResponse Response(Status, Length);
93 Объявляет — TProtocolResult<void> ExportResponseResult = FExportResponse::Serialize(Response, DataSender);
94 Вызывает TestTrue(TEXT("Response Serialize"), ExportResponseResult.IsError())
96 Возвращает true
```

<a id="sym-478002"></a>

## FDataProvider::FDataProvider

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanCaptureProtocolStack/Private/Tests/Utility.h, строка 11 · function

```
FDataProvider::FDataProvider(TArray<uint8> InData)
```

AST · строки 11–14

```
12 Инициализирует — : Data(MoveTemp(InData))
13 Пустое тело функции.
```

<a id="sym-478003"></a>

## FDataProvider::ReceiveMessage

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanCaptureProtocolStack/Private/Tests/Utility.h, строка 16 · function

```
TProtocolResult<TArray<uint8>> FDataProvider::ReceiveMessage(const uint64 InSize,const uint32 InMaxWaitTimeMs=DefaultWaitTimeoutMs)
```

AST с фрагментами · строки 16–30

```
18 Если (InSize > Data.Num())
20   Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS return FCaptureProtocolError(TEXT("Failed to receive data"));
22   Операция — PRAGMA_ENABLE_DEPRECATION_WARNINGS
25 Объявляет — TArray<uint8> DataToBeReturned(Data.GetData(), InSize);
27 Вызывает Data.RemoveAt(0, InSize)
29 Возвращает DataToBeReturned
```

<a id="sym-478004"></a>

## FDataSender::FDataSender

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanCaptureProtocolStack/Private/Tests/Utility.h, строка 41 · function

```
FDataSender::FDataSender()
```

AST · строки 41–43

```
42 Пустое тело функции.
```

<a id="sym-478005"></a>

## FDataSender::SendMessage

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanCaptureProtocolStack/Private/Tests/Utility.h, строка 46 · function

```
PRAGMA_DISABLE_DEPRECATION_WARNINGS TProtocolResult<void> FDataSender::SendMessage(const TArray<uint8> & InPayload)
```

AST · строки 46–51

```
48 Вызывает Data.Append(InPayload.GetData(), InPayload.Num())
50 Возвращает ResultOk
```

<a id="sym-478006"></a>

## FDataSender::GetData

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanCaptureProtocolStack/Private/Tests/Utility.h, строка 54 · function

```
PRAGMA_ENABLE_DEPRECATION_WARNINGS const TArray<uint8> & FDataSender::GetData() const
```

Границы Ctags · строки 54–57

```
56 Возвращает Data
```

<a id="sym-478007"></a>

## FFailedDataSender::SendMessage

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanCaptureProtocolStack/Private/Tests/Utility.h, строка 68 · function

```
TProtocolResult<void> FFailedDataSender::SendMessage(const TArray<uint8> & InPayload)
```

AST с фрагментами · строки 68–73

```
70 Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS return FCaptureProtocolError(TEXT("Failed to send the data"));
72 Операция — PRAGMA_ENABLE_DEPRECATION_WARNINGS
```

<a id="sym-478008"></a>

## FCaptureProtocolError::FCaptureProtocolError

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanCaptureProtocolStack/Private/Utility/Error.cpp, строка 5 · function

```
FCaptureProtocolError::FCaptureProtocolError()
```

AST · строки 5–9

```
6 Инициализирует — : Message("") , Code(0)
8 Пустое тело функции.
```

<a id="sym-478009"></a>

## FCaptureProtocolError::FCaptureProtocolError

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanCaptureProtocolStack/Private/Utility/Error.cpp, строка 11 · function

```
FCaptureProtocolError::FCaptureProtocolError(FString InMessage,int32 InCode)
```

AST · строки 11–15

```
12 Инициализирует — : Message(MoveTemp(InMessage)) , Code(InCode)
14 Пустое тело функции.
```

<a id="sym-478010"></a>

## FCaptureProtocolError::GetMessage

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanCaptureProtocolStack/Private/Utility/Error.cpp, строка 18 · function

```
PRAGMA_DISABLE_DEPRECATION_WARNINGS const FString & FCaptureProtocolError::GetMessage() const
```

Границы Ctags · строки 18–22

```
21 Возвращает Message
```

<a id="sym-478011"></a>

## FCaptureProtocolError::GetCode

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanCaptureProtocolStack/Private/Utility/Error.cpp, строка 24 · function

```
int32 FCaptureProtocolError::GetCode() const
```

AST · строки 24–27

```
26 Возвращает Code
```

<a id="sym-478012"></a>

## FCPSTimerManager::Get

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanCaptureProtocolStack/Private/Utility/TimerManager.cpp, строка 8 · function

```
FCPSTimerManager & FCPSTimerManager::Get()
```

Границы Ctags · строки 8–12

```
10 Объявляет — static FCPSTimerManager Manager;
11 Возвращает Manager
```

<a id="sym-478013"></a>

## FCPSTimerManager::FCPSTimerManager

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanCaptureProtocolStack/Private/Utility/TimerManager.cpp, строка 14 · function

```
FCPSTimerManager::FCPSTimerManager(const float Resolution)
```

AST · строки 14–18

```
16 Записывает в Runnable значение MakeUnique<FTimerManagerRunnable>(this, Resolution)
17 Вызывает Thread.Reset(FRunnableThread::Create(Runnable.Get(), TEXT("Timer Manager"), 128 * 1024, TPri_Normal, FPlatformAffinity::GetPoolThreadMask()))
```

<a id="sym-478014"></a>

## FCPSTimerManager::~FCPSTimerManager

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanCaptureProtocolStack/Private/Utility/TimerManager.cpp, строка 20 · function

```
FCPSTimerManager::~FCPSTimerManager()
```

AST · строки 20–26

```
22 Вызывает Thread->Kill(true)
24 Записывает в Thread значение nullptr
25 Записывает в Runnable значение nullptr
```

<a id="sym-478015"></a>

## FCPSTimerManager::AddTimer

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanCaptureProtocolStack/Private/Utility/TimerManager.cpp, строка 28 · function

```
FCPSTimerManager::FTimerHandle FCPSTimerManager::AddTimer(FTimerDelegate InDelegate,float InRate,bool InbLoop,float InFirstDelay)
```

AST · строки 28–40

```
30 Объявляет — FCPSTimerManager::FTimerHandle Handle = Ticker.AddTicker(TEXT("Timer"), InRate, [InbLoop, Delegate = MoveTemp(InDelegate)](float InDelay) { Delegate.Execute(); return InbLoop; });
37 Обновляет Handle.Pin()->FireTime операцией -= с InRate - InFirstDelay
39 Возвращает Handle
```

<a id="sym-478016"></a>

## FCPSTimerManager::AddTimer::__anon5ee8ad540102

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanCaptureProtocolStack/Private/Utility/TimerManager.cpp, строка 31 · function

```
FCPSTimerManager::AddTimer::__anon5ee8ad540102(float InDelay)
```

Лямбда AST · строки 31–35

```
30 Захват лямбды — [InbLoop, Delegate = MoveTemp(InDelegate)]
32 Вызывает Delegate.Execute()
34 Возвращает InbLoop
```

<a id="sym-478017"></a>

## FCPSTimerManager::RemoveTimer

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanCaptureProtocolStack/Private/Utility/TimerManager.cpp, строка 42 · function

```
void FCPSTimerManager::RemoveTimer(FTimerHandle Handle)
```

AST · строки 42–45

```
44 Вызывает Ticker.RemoveTicker(MoveTemp(Handle))
```

<a id="sym-478018"></a>

## FCPSTimerManager::FTimerManagerRunnable::FTimerManagerRunnable

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanCaptureProtocolStack/Private/Utility/TimerManager.cpp, строка 47 · function

```
FCPSTimerManager::FTimerManagerRunnable::FTimerManagerRunnable(FCPSTimerManager * InOwner,const float InResolution)
```

Границы Ctags · строки 47–51

```
50 Пустое тело функции.
```

<a id="sym-478019"></a>

## FCPSTimerManager::FTimerManagerRunnable::Run

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanCaptureProtocolStack/Private/Utility/TimerManager.cpp, строка 53 · function

```
uint32 FCPSTimerManager::FTimerManagerRunnable::Run()
```

Границы Ctags · строки 53–72

```
55 Объявляет — double LastTime = FPlatformTime::Seconds();
57 Цикл с условием — while (bShouldRun.load())
59   Объявляет — const double CurrentTime = FPlatformTime::Seconds();
60   Объявляет — const double DeltaTime = CurrentTime - LastTime;
62   Вызывает Owner->Ticker.Tick(DeltaTime)
64   Вызывает FPlatformProcess::Sleep(FMath::Max<float>(0.0f, IdealTimeResolution - (FPlatformTime::Seconds() - LastTime)))
66   Записывает в LastTime значение CurrentTime
69 Вызывает Owner->Ticker.Reset()
71 Возвращает 0
```

<a id="sym-478020"></a>

## FCPSTimerManager::FTimerManagerRunnable::Stop

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanCaptureProtocolStack/Private/Utility/TimerManager.cpp, строка 74 · function

```
void FCPSTimerManager::FTimerManagerRunnable::Stop()
```

Передаёт управление bShouldRun.store с аргументами false. Сам вызов записан как отдельная инструкция.

Границы Ctags · строки 74–77

```
76 Вызывает bShouldRun.store(false)
```

<a id="sym-478021"></a>

## FCPSTimerManager::FCPSTimerManager

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanCaptureProtocolStack/Private/Utility/TimerManager.h, строка 18 · prototype

```
FCPSTimerManager::FCPSTimerManager(const float Resolution=IdealTimeResolution)
```

[Разбор связанной реализации](symbols-0479.md#sym-478013)

<a id="sym-478022"></a>

## FCPSTimerManager::Get

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanCaptureProtocolStack/Private/Utility/TimerManager.h, строка 20 · prototype

```
FCPSTimerManager & FCPSTimerManager::Get()
```

[Разбор связанной реализации](symbols-0479.md#sym-478012)

<a id="sym-478023"></a>

## FCPSTimerManager::~FCPSTimerManager

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanCaptureProtocolStack/Private/Utility/TimerManager.h, строка 21 · prototype

```
FCPSTimerManager::~FCPSTimerManager()
```

[Разбор связанной реализации](symbols-0479.md#sym-478014)

<a id="sym-478024"></a>

## FCPSTimerManager::AddTimer

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanCaptureProtocolStack/Private/Utility/TimerManager.h, строка 23 · prototype

```
FTimerHandle FCPSTimerManager::AddTimer(FTimerDelegate InDelegate,float InRate,bool InbLoop=false,float InFirstDelay=0.f)
```

[Разбор связанной реализации](symbols-0479.md#sym-478015)

<a id="sym-478025"></a>

## FCPSTimerManager::RemoveTimer

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanCaptureProtocolStack/Private/Utility/TimerManager.h, строка 24 · prototype

```
void FCPSTimerManager::RemoveTimer(FTimerHandle Handle)
```

[Разбор связанной реализации](symbols-0479.md#sym-478017)

<a id="sym-478026"></a>

## FCPSTimerManager::FTimerManagerRunnable::FTimerManagerRunnable

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanCaptureProtocolStack/Private/Utility/TimerManager.h, строка 32 · prototype

```
FCPSTimerManager::FTimerManagerRunnable::FTimerManagerRunnable(FCPSTimerManager * InOwner,const float InResolution)
```

[Разбор связанной реализации](symbols-0479.md#sym-478018)

<a id="sym-478027"></a>

## FCPSTimerManager::FTimerManagerRunnable::Run

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanCaptureProtocolStack/Private/Utility/TimerManager.h, строка 34 · prototype

```
uint32 FCPSTimerManager::FTimerManagerRunnable::Run()
```

[Разбор связанной реализации](symbols-0479.md#sym-478019)

<a id="sym-478028"></a>

## FCPSTimerManager::FTimerManagerRunnable::Stop

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanCaptureProtocolStack/Private/Utility/TimerManager.h, строка 35 · prototype

```
void FCPSTimerManager::FTimerManagerRunnable::Stop()
```

[Разбор связанной реализации](symbols-0479.md#sym-478020)

<a id="sym-478029"></a>

## FTcpClient::FTcpClient

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanCaptureProtocolStack/Public/Communication/TcpClient.h, строка 33 · prototype

```
FTcpClient::FTcpClient()
```

[Разбор связанной реализации](symbols-0478.md#sym-477616)

<a id="sym-478030"></a>

## FTcpClient::~FTcpClient

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanCaptureProtocolStack/Public/Communication/TcpClient.h, строка 34 · prototype

```
FTcpClient::~FTcpClient()
```

[Разбор связанной реализации](symbols-0478.md#sym-477617)

<a id="sym-478031"></a>

## FTcpClient::Init

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanCaptureProtocolStack/Public/Communication/TcpClient.h, строка 36 · prototype

```
TProtocolResult<void> FTcpClient::Init()
```

[Разбор связанной реализации](symbols-0478.md#sym-477618)

<a id="sym-478032"></a>

## FTcpClient::Start

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanCaptureProtocolStack/Public/Communication/TcpClient.h, строка 38 · prototype

```
TProtocolResult<void> FTcpClient::Start(const FString & InServerAddress)
```

[Разбор связанной реализации](symbols-0478.md#sym-477619)

Комментарий исходника

```
Blocking function until connection is established
```

<a id="sym-478033"></a>

## FTcpClient::Stop

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanCaptureProtocolStack/Public/Communication/TcpClient.h, строка 39 · prototype

```
TProtocolResult<void> FTcpClient::Stop()
```

[Разбор связанной реализации](symbols-0478.md#sym-477620)

<a id="sym-478034"></a>

## FTcpClient::IsRunning

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanCaptureProtocolStack/Public/Communication/TcpClient.h, строка 41 · prototype

```
bool FTcpClient::IsRunning() const
```

[Разбор связанной реализации](symbols-0478.md#sym-477621)

<a id="sym-478035"></a>

## FTcpClient::SendMessage

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanCaptureProtocolStack/Public/Communication/TcpClient.h, строка 43 · prototype

```
TProtocolResult<void> FTcpClient::SendMessage(const TArray<uint8> & InPayload)
```

[Разбор связанной реализации](symbols-0478.md#sym-477622)

<a id="sym-478036"></a>

## FTcpClient::ReceiveMessage

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanCaptureProtocolStack/Public/Communication/TcpClient.h, строка 44 · prototype

```
TProtocolResult<TArray<uint8>> FTcpClient::ReceiveMessage(const uint64 InSize,const uint32 InWaitTimeoutMs=ITcpSocketReader::DefaultWaitTimeoutMs)
```

[Разбор связанной реализации](symbols-0478.md#sym-477623)

<a id="sym-478037"></a>

## FTcpClientReader::FTcpClientReader

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanCaptureProtocolStack/Public/Communication/TcpClient.h, строка 56 · prototype

```
FTcpClientReader::FTcpClientReader(FTcpClient & InClient)
```

[Разбор связанной реализации](symbols-0478.md#sym-477624)

<a id="sym-478038"></a>

## FTcpClientReader::ReceiveMessage

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanCaptureProtocolStack/Public/Communication/TcpClient.h, строка 58 · prototype

```
TProtocolResult<TArray<uint8>> FTcpClientReader::ReceiveMessage(const uint64 InSize,const uint32 InWaitTimeoutMs=DefaultWaitTimeoutMs)
```

[Разбор связанной реализации](symbols-0478.md#sym-477625)

<a id="sym-478039"></a>

## FTcpClientWriter::FTcpClientWriter

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanCaptureProtocolStack/Public/Communication/TcpClient.h, строка 67 · prototype

```
FTcpClientWriter::FTcpClientWriter(FTcpClient & InClient)
```

[Разбор связанной реализации](symbols-0478.md#sym-477626)

<a id="sym-478040"></a>

## FTcpClientWriter::SendMessage

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanCaptureProtocolStack/Public/Communication/TcpClient.h, строка 69 · prototype

```
TProtocolResult<void> FTcpClientWriter::SendMessage(const TArray<uint8> & InPayload)
```

[Разбор связанной реализации](symbols-0478.md#sym-477627)

<a id="sym-478041"></a>

## ITcpSocketReader::~ITcpSocketReader

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanCaptureProtocolStack/Public/Communication/TcpReaderWriter.h, строка 14 · prototype

```
ITcpSocketReader::~ITcpSocketReader()
```

Явное объявление · строки 14–14

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-478042"></a>

## ITcpSocketReader::ReceiveMessage

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanCaptureProtocolStack/Public/Communication/TcpReaderWriter.h, строка 16 · prototype

```
TProtocolResult<TArray<uint8>> ITcpSocketReader::ReceiveMessage(const uint64 InSize,const uint32 InWaitTimeoutMs=DefaultWaitTimeoutMs)
```

Явное объявление · строки 16–16

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-478043"></a>

## ITcpSocketWriter::~ITcpSocketWriter

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanCaptureProtocolStack/Public/Communication/TcpReaderWriter.h, строка 22 · prototype

```
ITcpSocketWriter::~ITcpSocketWriter()
```

Явное объявление · строки 22–22

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-478044"></a>

## ITcpSocketWriter::SendMessage

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanCaptureProtocolStack/Public/Communication/TcpReaderWriter.h, строка 24 · prototype

```
TProtocolResult<void> ITcpSocketWriter::SendMessage(const TArray<uint8> & InPayload)
```

Явное объявление · строки 24–24

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-478045"></a>

## FTcpClientHandler::FTcpClientHandler

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanCaptureProtocolStack/Public/Communication/TcpServer.h, строка 34 · prototype

```
FTcpClientHandler::FTcpClientHandler(FSocketPtr InSocket,FString InEndpoint)
```

[Разбор связанной реализации](symbols-0478.md#sym-477628)

<a id="sym-478046"></a>

## FTcpClientHandler::~FTcpClientHandler

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanCaptureProtocolStack/Public/Communication/TcpServer.h, строка 35 · prototype

```
FTcpClientHandler::~FTcpClientHandler()
```

[Разбор связанной реализации](symbols-0478.md#sym-477629)

<a id="sym-478047"></a>

## FTcpClientHandler::SendMessage

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanCaptureProtocolStack/Public/Communication/TcpServer.h, строка 37 · prototype

```
TProtocolResult<void> FTcpClientHandler::SendMessage(const TArray<uint8> & InData)
```

[Разбор связанной реализации](symbols-0478.md#sym-477630)

<a id="sym-478048"></a>

## FTcpClientHandler::ReceiveMessage

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanCaptureProtocolStack/Public/Communication/TcpServer.h, строка 38 · prototype

```
TProtocolResult<TArray<uint8>> FTcpClientHandler::ReceiveMessage(const uint64 InSize,const uint32 InWaitTimeoutMs=ITcpSocketReader::DefaultWaitTimeoutMs)
```

[Разбор связанной реализации](symbols-0478.md#sym-477631)

<a id="sym-478049"></a>

## FTcpClientHandler::GetEndpoint

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanCaptureProtocolStack/Public/Communication/TcpServer.h, строка 40 · prototype

```
const FString & FTcpClientHandler::GetEndpoint() const
```

[Разбор связанной реализации](symbols-0478.md#sym-477632)

<a id="sym-478050"></a>

## FTcpClientHandler::operator ==

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanCaptureProtocolStack/Public/Communication/TcpServer.h, строка 42 · prototype

```
bool FTcpClientHandler::operator ==(const FTcpClientHandler & InOther)
```

[Разбор связанной реализации](symbols-0478.md#sym-477633)

<a id="sym-478051"></a>

## FTcpServer::DECLARE_DELEGATE_TwoParams

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanCaptureProtocolStack/Public/Communication/TcpServer.h, строка 57 · prototype

```
FTcpServer::DECLARE_DELEGATE_TwoParams(FConnectionHandler,TWeakPtr<FTcpClientHandler> InClient,bool bConnected)
```

Явное объявление · строки 57–57

```
Объявляет одноадресный делегат. Аргументы объявления — (FConnectionHandler,TWeakPtr<FTcpClientHandler> InClient,bool bConnected). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:57  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void(Param1Type, Param2Type))
```

<a id="sym-478052"></a>

## FTcpServer::Start

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanCaptureProtocolStack/Public/Communication/TcpServer.h, строка 61 · prototype

```
TProtocolResult<uint16> FTcpServer::Start(const uint16 InListenPort=AnyPort)
```

[Разбор связанной реализации](symbols-0478.md#sym-477635)

<a id="sym-478053"></a>

## FTcpServer::Stop

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanCaptureProtocolStack/Public/Communication/TcpServer.h, строка 62 · prototype

```
TProtocolResult<void> FTcpServer::Stop()
```

[Разбор связанной реализации](symbols-0478.md#sym-477637)

<a id="sym-478054"></a>

## FTcpServer::SendMessage

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanCaptureProtocolStack/Public/Communication/TcpServer.h, строка 64 · prototype

```
TProtocolResult<void> FTcpServer::SendMessage(const TArray<uint8> & InMessage,const FString & InEndpoint)
```

[Разбор связанной реализации](symbols-0478.md#sym-477638)

<a id="sym-478055"></a>

## FTcpServer::DisconnectClient

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanCaptureProtocolStack/Public/Communication/TcpServer.h, строка 66 · prototype

```
void FTcpServer::DisconnectClient(const FString & InEndpoint)
```

[Разбор связанной реализации](symbols-0478.md#sym-477639)

<a id="sym-478056"></a>

## FTcpServer::DisconnectClientAsync

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanCaptureProtocolStack/Public/Communication/TcpServer.h, строка 67 · prototype

```
void FTcpServer::DisconnectClientAsync(const FString & InEndpoint)
```

[Разбор связанной реализации](symbols-0478.md#sym-477640)

<a id="sym-478057"></a>

## FTcpServer::SetConnectionHandler

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanCaptureProtocolStack/Public/Communication/TcpServer.h, строка 68 · prototype

```
void FTcpServer::SetConnectionHandler(FConnectionHandler InOnConnectionHandler)
```

[Разбор связанной реализации](symbols-0478.md#sym-477642)

<a id="sym-478058"></a>

## FTcpServer::GetPort

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanCaptureProtocolStack/Public/Communication/TcpServer.h, строка 70 · prototype

```
int32 FTcpServer::GetPort() const
```

[Разбор связанной реализации](symbols-0478.md#sym-477643)

<a id="sym-478059"></a>

## FTcpConnectionReader::FTcpConnectionReader

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanCaptureProtocolStack/Public/Communication/TcpServer.h, строка 89 · prototype

```
FTcpConnectionReader::FTcpConnectionReader(FTcpClientHandler & InClient)
```

[Разбор связанной реализации](symbols-0478.md#sym-477644)

<a id="sym-478060"></a>

## FTcpConnectionReader::ReceiveMessage

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanCaptureProtocolStack/Public/Communication/TcpServer.h, строка 91 · prototype

```
TProtocolResult<TArray<uint8>> FTcpConnectionReader::ReceiveMessage(const uint64 InSize,const uint32 InWaitTimeoutMs=DefaultWaitTimeoutMs)
```

[Разбор связанной реализации](symbols-0478.md#sym-477645)

<a id="sym-478061"></a>

## FTcpConnectionWriter::FTcpConnectionWriter

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanCaptureProtocolStack/Public/Communication/TcpServer.h, строка 100 · prototype

```
FTcpConnectionWriter::FTcpConnectionWriter(FTcpClientHandler & InClient)
```

[Разбор связанной реализации](symbols-0478.md#sym-477646)

<a id="sym-478062"></a>

## FTcpConnectionWriter::SendMessage

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanCaptureProtocolStack/Public/Communication/TcpServer.h, строка 102 · prototype

```
TProtocolResult<void> FTcpConnectionWriter::SendMessage(const TArray<uint8> & InPayload)
```

[Разбор связанной реализации](symbols-0478.md#sym-477647)

<a id="sym-478063"></a>

## FUdpClient::FUdpClient

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanCaptureProtocolStack/Public/Communication/UdpClient.h, строка 42 · prototype

```
FUdpClient::FUdpClient()
```

[Разбор связанной реализации](symbols-0478.md#sym-477648)

<a id="sym-478064"></a>

## FUdpClient::~FUdpClient

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanCaptureProtocolStack/Public/Communication/UdpClient.h, строка 43 · prototype

```
FUdpClient::~FUdpClient()
```

[Разбор связанной реализации](symbols-0478.md#sym-477649)

<a id="sym-478065"></a>

## FUdpClient::Init

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanCaptureProtocolStack/Public/Communication/UdpClient.h, строка 45 · prototype

```
TProtocolResult<void> FUdpClient::Init(FUdpClientConfigure InConfig,FOnSocketDataReceived InReceiveHandler)
```

[Разбор связанной реализации](symbols-0478.md#sym-477650)

<a id="sym-478066"></a>

## FUdpClient::Start

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanCaptureProtocolStack/Public/Communication/UdpClient.h, строка 46 · prototype

```
TProtocolResult<void> FUdpClient::Start()
```

[Разбор связанной реализации](symbols-0478.md#sym-477651)

<a id="sym-478067"></a>

## FUdpClient::Stop

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanCaptureProtocolStack/Public/Communication/UdpClient.h, строка 47 · prototype

```
TProtocolResult<void> FUdpClient::Stop()
```

[Разбор связанной реализации](symbols-0478.md#sym-477652)

<a id="sym-478068"></a>

## FUdpClient::SendMessage

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanCaptureProtocolStack/Public/Communication/UdpClient.h, строка 49 · prototype

```
TProtocolResult<int32> FUdpClient::SendMessage(const TArray<uint8> & InPayload,const FString & InEndpoint)
```

[Разбор связанной реализации](symbols-0478.md#sym-477653)

<a id="sym-478069"></a>

## FControlCommunication::FControlCommunication

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanCaptureProtocolStack/Public/Control/Communication/ControlCommunication.h, строка 23 · prototype

```
FControlCommunication::FControlCommunication()
```

Реализация для этой записи пока не установлена.

<a id="sym-478070"></a>

## FControlCommunication::Init

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanCaptureProtocolStack/Public/Control/Communication/ControlCommunication.h, строка 25 · prototype

```
TProtocolResult<void> FControlCommunication::Init()
```

[Разбор связанной реализации](symbols-0478.md#sym-477655)

<a id="sym-478071"></a>

## FControlCommunication::Start

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanCaptureProtocolStack/Public/Control/Communication/ControlCommunication.h, строка 26 · prototype

```
TProtocolResult<void> FControlCommunication::Start(const FString & InServerIp,const uint16 InServerPort)
```

[Разбор связанной реализации](symbols-0478.md#sym-477656)

<a id="sym-478072"></a>

## FControlCommunication::Stop

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanCaptureProtocolStack/Public/Control/Communication/ControlCommunication.h, строка 27 · prototype

```
TProtocolResult<void> FControlCommunication::Stop()
```

[Разбор связанной реализации](symbols-0478.md#sym-477657)

<a id="sym-478073"></a>

## FControlCommunication::IsRunning

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanCaptureProtocolStack/Public/Control/Communication/ControlCommunication.h, строка 29 · prototype

```
bool FControlCommunication::IsRunning() const
```

[Разбор связанной реализации](symbols-0478.md#sym-477658)

<a id="sym-478074"></a>

## FControlCommunication::SendMessage

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanCaptureProtocolStack/Public/Control/Communication/ControlCommunication.h, строка 31 · prototype

```
void FControlCommunication::SendMessage(FControlPacket InMessage)
```

[Разбор связанной реализации](symbols-0478.md#sym-477659)

<a id="sym-478075"></a>

## FControlCommunication::SetReceiveHandler

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanCaptureProtocolStack/Public/Control/Communication/ControlCommunication.h, строка 33 · prototype

```
void FControlCommunication::SetReceiveHandler(FOnPacketReceived InReceiveHandler)
```

[Разбор связанной реализации](symbols-0478.md#sym-477660)

<a id="sym-478076"></a>

## FControlCommunication::FCommunicationRunnable::FCommunicationRunnable

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanCaptureProtocolStack/Public/Control/Communication/ControlCommunication.h, строка 41 · prototype

```
FControlCommunication::FCommunicationRunnable::FCommunicationRunnable(FControlCommunication & InCommunication)
```

[Разбор связанной реализации](symbols-0478.md#sym-477666)

<a id="sym-478077"></a>

## FControlCommunication::FCommunicationRunnable::~FCommunicationRunnable

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanCaptureProtocolStack/Public/Control/Communication/ControlCommunication.h, строка 42 · prototype

```
FControlCommunication::FCommunicationRunnable::~FCommunicationRunnable()
```

[Разбор связанной реализации](symbols-0478.md#sym-477667)

<a id="sym-478078"></a>

## FControlCommunication::FCommunicationRunnable::Run

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanCaptureProtocolStack/Public/Control/Communication/ControlCommunication.h, строка 44 · prototype

```
uint32 FControlCommunication::FCommunicationRunnable::Run()
```

[Разбор связанной реализации](symbols-0478.md#sym-477668)

<a id="sym-478079"></a>

## FControlCommunication::FCommunicationRunnable::Stop

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanCaptureProtocolStack/Public/Control/Communication/ControlCommunication.h, строка 45 · prototype

```
void FControlCommunication::FCommunicationRunnable::Stop()
```

[Разбор связанной реализации](symbols-0478.md#sym-477669)

<a id="sym-478080"></a>

## FControlCommunication::FCommunicationRunnable::Join

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanCaptureProtocolStack/Public/Control/Communication/ControlCommunication.h, строка 47 · prototype

```
void FControlCommunication::FCommunicationRunnable::Join()
```

[Разбор связанной реализации](symbols-0478.md#sym-477670)

<a id="sym-478081"></a>

## FControlCommunication::OnProcessReceivedPacket

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanCaptureProtocolStack/Public/Control/Communication/ControlCommunication.h, строка 57 · prototype

```
void FControlCommunication::OnProcessReceivedPacket(FControlPacket InMessage)
```

[Разбор связанной реализации](symbols-0478.md#sym-477661)

<a id="sym-478082"></a>

## FControlCommunication::OnProcessSentPacket

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanCaptureProtocolStack/Public/Control/Communication/ControlCommunication.h, строка 58 · prototype

```
void FControlCommunication::OnProcessSentPacket(FControlPacket InMessage)
```

[Разбор связанной реализации](symbols-0478.md#sym-477662)

<a id="sym-478083"></a>

## FControlCommunication::RunnableHandler

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanCaptureProtocolStack/Public/Control/Communication/ControlCommunication.h, строка 59 · prototype

```
void FControlCommunication::RunnableHandler(TSharedPtr<FRunnable> InRunnable)
```

[Разбор связанной реализации](symbols-0478.md#sym-477663)

<a id="sym-478084"></a>

## FControlCommunication::ReceiveControlHeader

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanCaptureProtocolStack/Public/Control/Communication/ControlCommunication.h, строка 61 · prototype

```
TProtocolResult<FControlPacketHeader> FControlCommunication::ReceiveControlHeader()
```

[Разбор связанной реализации](symbols-0478.md#sym-477664)

<a id="sym-478085"></a>

## FControlCommunication::ReceiveControlPacket

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanCaptureProtocolStack/Public/Control/Communication/ControlCommunication.h, строка 62 · prototype

```
TProtocolResult<void> FControlCommunication::ReceiveControlPacket(const FControlPacketHeader & InHeader)
```

[Разбор связанной реализации](symbols-0478.md#sym-477665)

<a id="sym-478086"></a>

## FControlPacketHeader::Deserialize

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanCaptureProtocolStack/Public/Control/Communication/ControlPacket.h, строка 19 · prototype

```
TProtocolResult<FControlPacketHeader> FControlPacketHeader::Deserialize(ITcpSocketReader & InReader)
```

[Разбор связанной реализации](symbols-0478.md#sym-477671)

<a id="sym-478087"></a>

## FControlPacketHeader::GetHeaderSize

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanCaptureProtocolStack/Public/Control/Communication/ControlPacket.h, строка 20 · prototype

```
uint32 FControlPacketHeader::GetHeaderSize()
```

[Разбор связанной реализации](symbols-0478.md#sym-477672)

<a id="sym-478088"></a>

## FControlPacketHeader::FControlPacketHeader

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanCaptureProtocolStack/Public/Control/Communication/ControlPacket.h, строка 22 · prototype

```
FControlPacketHeader::FControlPacketHeader()
```

[Разбор связанной реализации](symbols-0478.md#sym-477673)

<a id="sym-478089"></a>

## FControlPacketHeader::FControlPacketHeader

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanCaptureProtocolStack/Public/Control/Communication/ControlPacket.h, строка 23 · prototype

```
FControlPacketHeader::FControlPacketHeader(uint16 InVersion,uint32 InPayloadSize)
```

[Разбор связанной реализации](symbols-0478.md#sym-477674)

<a id="sym-478090"></a>

## FControlPacketHeader::GetVersion

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanCaptureProtocolStack/Public/Control/Communication/ControlPacket.h, строка 25 · prototype

```
uint16 FControlPacketHeader::GetVersion() const
```

[Разбор связанной реализации](symbols-0478.md#sym-477675)

<a id="sym-478091"></a>

## FControlPacketHeader::GetPayloadSize

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanCaptureProtocolStack/Public/Control/Communication/ControlPacket.h, строка 26 · prototype

```
uint32 FControlPacketHeader::GetPayloadSize() const
```

[Разбор связанной реализации](symbols-0478.md#sym-477676)

<a id="sym-478092"></a>

## FControlPacket::Deserialize

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanCaptureProtocolStack/Public/Control/Communication/ControlPacket.h, строка 38 · prototype

```
TProtocolResult<FControlPacket> FControlPacket::Deserialize(const FControlPacketHeader & InPacketHeader,ITcpSocketReader & InReader)
```

[Разбор связанной реализации](symbols-0478.md#sym-477677)

<a id="sym-478093"></a>

## FControlPacket::Serialize

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanCaptureProtocolStack/Public/Control/Communication/ControlPacket.h, строка 39 · prototype

```
TProtocolResult<void> FControlPacket::Serialize(const FControlPacket & InMessage,ITcpSocketWriter & InWriter)
```

[Разбор связанной реализации](symbols-0478.md#sym-477678)

<a id="sym-478094"></a>

## FControlPacket::FControlPacket

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanCaptureProtocolStack/Public/Control/Communication/ControlPacket.h, строка 41 · prototype

```
FControlPacket::FControlPacket()
```

[Разбор связанной реализации](symbols-0478.md#sym-477679)

<a id="sym-478095"></a>

## FControlPacket::FControlPacket

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanCaptureProtocolStack/Public/Control/Communication/ControlPacket.h, строка 42 · prototype

```
FControlPacket::FControlPacket(uint16 InVersion,TArray<uint8> InPayload)
```

[Разбор связанной реализации](symbols-0478.md#sym-477680)

<a id="sym-478096"></a>

## FControlPacket::FControlPacket

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanCaptureProtocolStack/Public/Control/Communication/ControlPacket.h, строка 44 · prototype

```
FControlPacket::FControlPacket(const FControlPacket & InOther)
```

Явное объявление · строки 44–44

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-478097"></a>

## FControlPacket::FControlPacket

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanCaptureProtocolStack/Public/Control/Communication/ControlPacket.h, строка 45 · prototype

```
FControlPacket::FControlPacket(FControlPacket && InOther)
```

Явное объявление · строки 45–45

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-478098"></a>

## FControlPacket::operator =

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanCaptureProtocolStack/Public/Control/Communication/ControlPacket.h, строка 47 · prototype

```
FControlPacket & FControlPacket::operator =(const FControlPacket & InOther)
```

Явное объявление · строки 47–47

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-478099"></a>

## FControlPacket::operator =

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanCaptureProtocolStack/Public/Control/Communication/ControlPacket.h, строка 48 · prototype

```
FControlPacket & FControlPacket::operator =(FControlPacket && InOther)
```

Явное объявление · строки 48–48

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-478100"></a>

## FControlPacket::GetVersion

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanCaptureProtocolStack/Public/Control/Communication/ControlPacket.h, строка 50 · prototype

```
uint16 FControlPacket::GetVersion() const
```

[Разбор связанной реализации](symbols-0478.md#sym-477681)

<a id="sym-478101"></a>

## FControlPacket::GetPayload

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanCaptureProtocolStack/Public/Control/Communication/ControlPacket.h, строка 51 · prototype

```
const TArray<uint8> & FControlPacket::GetPayload() const
```

[Разбор связанной реализации](symbols-0478.md#sym-477682)

<a id="sym-478102"></a>

## FControlPacket::GetPayloadSize

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanCaptureProtocolStack/Public/Control/Communication/ControlPacket.h, строка 52 · prototype

```
uint32 FControlPacket::GetPayloadSize() const
```

[Разбор связанной реализации](symbols-0478.md#sym-477683)

<a id="sym-478103"></a>

## FKeepAliveCounter::FKeepAliveCounter

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanCaptureProtocolStack/Public/Control/ControlMessenger.h, строка 27 · prototype

```
FKeepAliveCounter::FKeepAliveCounter()
```

Реализация для этой записи пока не установлена.

<a id="sym-478104"></a>

## FKeepAliveCounter::Increment

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanCaptureProtocolStack/Public/Control/ControlMessenger.h, строка 29 · prototype

```
void FKeepAliveCounter::Increment()
```

[Разбор связанной реализации](symbols-0478.md#sym-477685)

<a id="sym-478105"></a>

## FKeepAliveCounter::Reset

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanCaptureProtocolStack/Public/Control/ControlMessenger.h, строка 30 · prototype

```
void FKeepAliveCounter::Reset()
```

[Разбор связанной реализации](symbols-0478.md#sym-477686)

<a id="sym-478106"></a>

## FKeepAliveCounter::HasReached

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanCaptureProtocolStack/Public/Control/ControlMessenger.h, строка 31 · prototype

```
bool FKeepAliveCounter::HasReached(uint16 InBound)
```

[Разбор связанной реализации](symbols-0478.md#sym-477687)

<a id="sym-478107"></a>

## FControlMessenger::DECLARE_DELEGATE_OneParam

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanCaptureProtocolStack/Public/Control/ControlMessenger.h, строка 48 · prototype

```
PRAGMA_ENABLE_DEPRECATION_WARNINGS FControlMessenger::DECLARE_DELEGATE_OneParam(FOnDisconnect,const FString & InCause)
```

Явное объявление · строки 48–48

```
Объявляет одноадресный делегат. Аргументы объявления — (FOnDisconnect,const FString & InCause). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:48  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-478108"></a>

## FControlMessenger::FControlMessenger

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanCaptureProtocolStack/Public/Control/ControlMessenger.h, строка 54 · prototype

```
UE_API FControlMessenger::FControlMessenger()
```

[Разбор связанной реализации](symbols-0478.md#sym-477688)

<a id="sym-478109"></a>

## FControlMessenger::~FControlMessenger

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanCaptureProtocolStack/Public/Control/ControlMessenger.h, строка 55 · prototype

```
UE_API FControlMessenger::~FControlMessenger()
```

[Разбор связанной реализации](symbols-0478.md#sym-477689)

<a id="sym-478110"></a>

## FControlMessenger::RegisterUpdateHandler

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanCaptureProtocolStack/Public/Control/ControlMessenger.h, строка 58 · prototype

```
PRAGMA_DISABLE_DEPRECATION_WARNINGS UE_API void FControlMessenger::RegisterUpdateHandler(FString InAddressPath,FControlUpdate::FOnUpdateMessage InUpdateHandler)
```

[Разбор связанной реализации](symbols-0478.md#sym-477690)

<a id="sym-478111"></a>

## FControlMessenger::RegisterDisconnectHandler

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanCaptureProtocolStack/Public/Control/ControlMessenger.h, строка 59 · prototype

```
UE_API void FControlMessenger::RegisterDisconnectHandler(FOnDisconnect InOnDisconnectHandler)
```

[Разбор связанной реализации](symbols-0478.md#sym-477691)

<a id="sym-478112"></a>

## FControlMessenger::Start

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanCaptureProtocolStack/Public/Control/ControlMessenger.h, строка 62 · prototype

```
PRAGMA_ENABLE_DEPRECATION_WARNINGS UE_API TProtocolResult<void> FControlMessenger::Start(const FString & InServerIp,const uint16 InServerPort)
```

[Разбор связанной реализации](symbols-0478.md#sym-477692)

<a id="sym-478113"></a>

## FControlMessenger::Stop

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanCaptureProtocolStack/Public/Control/ControlMessenger.h, строка 63 · prototype

```
UE_API TProtocolResult<void> FControlMessenger::Stop()
```

[Разбор связанной реализации](symbols-0478.md#sym-477693)

<a id="sym-478114"></a>

## FControlMessenger::StartSession

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanCaptureProtocolStack/Public/Control/ControlMessenger.h, строка 65 · prototype

```
UE_API TProtocolResult<void> FControlMessenger::StartSession()
```

[Разбор связанной реализации](symbols-0478.md#sym-477694)

<a id="sym-478115"></a>

## FControlMessenger::GetServerInformation

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanCaptureProtocolStack/Public/Control/ControlMessenger.h, строка 67 · prototype

```
PRAGMA_DISABLE_DEPRECATION_WARNINGS UE_API TProtocolResult<FGetServerInformationResponse> FControlMessenger::GetServerInformation()
```

[Разбор связанной реализации](symbols-0478.md#sym-477695)

<a id="sym-478116"></a>

## FControlMessenger::SendRequest

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanCaptureProtocolStack/Public/Control/ControlMessenger.h, строка 71 · function

```
PRAGMA_ENABLE_DEPRECATION_WARNINGS TProtocolResult<typename RequestType::ResponseType> FControlMessenger::SendRequest(RequestType InRequest)
```

AST с фрагментами · строки 71–148

```
73 Объявляет — FControlMessage Message(InRequest.GetAddressPath(), FControlMessage::EType::Request, InRequest.GetBody());
75 Объявляет — uint32 TransactionId = GenerateTransactionId();
78 Объявляет — FScopeLock SessionLock(&SessionIdMutex);
79 Вызывает Message.SetSessionId(SessionId)
82 Вызывает Message.SetTransactionId(TransactionId)
83 Вызывает Message.SetTimestamp(GetTimestamp())
85 Объявляет — TProtocolResult<FControlPacket> SerializeResult = FControlMessage::Serialize(Message);
87 Если (SerializeResult.IsError())
89   Возвращает FCaptureProtocolError(TEXT("Failed to serialize a request."))
92 Объявляет — TPromise<TProtocolResult<FControlMessage>> Promise;
93 Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS TFuture<TProtocolResult<FControlMessage>> Future = Promise.GetFuture();
95 Операция — PRAGMA_ENABLE_DEPRECATION_WARNINGS { FScopeLock Lock(&RequestsMutex); RequestContexts.Emplace(TransactionId, MakeUnique<FRequestContext>(MoveTemp(Message), MoveTemp(Promise)))
```

<a id="sym-478117"></a>

## FControlMessenger::SendAsyncRequest

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanCaptureProtocolStack/Public/Control/ControlMessenger.h, строка 152 · function

```
PRAGMA_DISABLE_DEPRECATION_WARNINGS void FControlMessenger::SendAsyncRequest(RequestType InRequest,FOnControlResponse<RequestType> InOnResponse)
```

AST с фрагментами · строки 152–160

```
154 Фрагмент с неоднозначным синтаксисом — AsyncRequestRunner.Add(FAsyncRequestDelegate::CreateLambda([this, Request(MoveTemp(InRequest)), OnResponse(MoveTemp(InOnResponse))]() mutable
156 Объявляет — TProtocolResult<typename RequestType::ResponseType> Result = SendRequest(MoveTemp(Request));
158 Вызывает OnResponse.ExecuteIfBound(MoveTemp(Result))
159 Фрагмент с неоднозначным синтаксисом — ))
159 Операция — ;
```

<a id="sym-478118"></a>

## FControlMessenger::SendAsyncRequest::__anon36f1f0f80102

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanCaptureProtocolStack/Public/Control/ControlMessenger.h, строка 155 · function

```
FControlMessenger::SendAsyncRequest::__anon36f1f0f80102()
```

Тело лямбды · строки 155–159

```
156 Объявляет — TProtocolResult<typename RequestType::ResponseType> Result = SendRequest(MoveTemp(Request));
158 Вызывает OnResponse.ExecuteIfBound(MoveTemp(Result))
```

<a id="sym-478119"></a>

## FControlMessenger::FRequestContext::FRequestContext

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanCaptureProtocolStack/Public/Control/ControlMessenger.h, строка 169 · function

```
PRAGMA_DISABLE_DEPRECATION_WARNINGS FControlMessenger::FRequestContext::FRequestContext(FControlMessage InRequest,TPromise<TProtocolResult<FControlMessage>> InPromise)
```

AST · строки 169–173

```
170 Инициализирует — : Request(MoveTemp(InRequest)) , Promise(MoveTemp(InPromise))
172 Пустое тело функции.
```

<a id="sym-478120"></a>

## FControlMessenger::SendPacket

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanCaptureProtocolStack/Public/Control/ControlMessenger.h, строка 180 · prototype

```
UE_API void FControlMessenger::SendPacket(FControlPacket InPacket)
```

[Разбор связанной реализации](symbols-0478.md#sym-477696)

<a id="sym-478121"></a>

## FControlMessenger::KeepAlive

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanCaptureProtocolStack/Public/Control/ControlMessenger.h, строка 181 · prototype

```
UE_API void FControlMessenger::KeepAlive()
```

[Разбор связанной реализации](symbols-0478.md#sym-477697)

<a id="sym-478122"></a>

## FControlMessenger::MessageHandler

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanCaptureProtocolStack/Public/Control/ControlMessenger.h, строка 182 · prototype

```
UE_API void FControlMessenger::MessageHandler(FControlPacket InPacket)
```

[Разбор связанной реализации](symbols-0478.md#sym-477699)

<a id="sym-478123"></a>

## FControlMessenger::GenerateTransactionId

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanCaptureProtocolStack/Public/Control/ControlMessenger.h, строка 184 · prototype

```
UE_API uint32 FControlMessenger::GenerateTransactionId() const
```

[Разбор связанной реализации](symbols-0478.md#sym-477700)

<a id="sym-478124"></a>

## FControlMessenger::GetTimestamp

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanCaptureProtocolStack/Public/Control/ControlMessenger.h, строка 185 · prototype

```
UE_API uint64 FControlMessenger::GetTimestamp() const
```

[Разбор связанной реализации](symbols-0478.md#sym-477701)

<a id="sym-478125"></a>

## FControlMessenger::StartKeepAliveTimer

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanCaptureProtocolStack/Public/Control/ControlMessenger.h, строка 187 · prototype

```
UE_API void FControlMessenger::StartKeepAliveTimer()
```

[Разбор связанной реализации](symbols-0478.md#sym-477702)

<a id="sym-478126"></a>

## FControlMessenger::StopKeepAliveTimer

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanCaptureProtocolStack/Public/Control/ControlMessenger.h, строка 188 · prototype

```
UE_API void FControlMessenger::StopKeepAliveTimer()
```

[Разбор связанной реализации](symbols-0478.md#sym-477703)

<a id="sym-478127"></a>

## FControlMessenger::OnAsyncRequestProcess

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanCaptureProtocolStack/Public/Control/ControlMessenger.h, строка 190 · prototype

```
UE_API void FControlMessenger::OnAsyncRequestProcess(FAsyncRequestDelegate InAsyncDelegate)
```

[Разбор связанной реализации](symbols-0478.md#sym-477704)

<a id="sym-478128"></a>

## FJsonUtility::CreateJsonFromUTF8Data

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanCaptureProtocolStack/Public/Control/Messages/ControlJsonUtilities.h, строка 20 · prototype

```
UE_API bool FJsonUtility::CreateJsonFromUTF8Data(const TArray<uint8> & InData,TSharedPtr<FJsonObject> & OutObject)
```

[Разбор связанной реализации](symbols-0478.md#sym-477705)

<a id="sym-478129"></a>

## FJsonUtility::CreateUTF8DataFromJson

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanCaptureProtocolStack/Public/Control/Messages/ControlJsonUtilities.h, строка 21 · prototype

```
UE_API bool FJsonUtility::CreateUTF8DataFromJson(TSharedPtr<FJsonObject> InObject,TArray<uint8> & OutData)
```

[Разбор связанной реализации](symbols-0478.md#sym-477706)

<a id="sym-478130"></a>

## FJsonUtility::ParseNumber

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanCaptureProtocolStack/Public/Control/Messages/ControlJsonUtilities.h, строка 24 · function

```
TProtocolResult<void> FJsonUtility::ParseNumber(const TSharedPtr<FJsonObject> & InBody,const FString & InFieldName,T & OutFieldValue)
```

AST · строки 24–32

```
26 Если (!InBody->TryGetNumberField(InFieldName, OutFieldValue))
28   Возвращает FCaptureProtocolError(TEXT("Failed to parse key: ") + InFieldName)
31 Возвращает ResultOk
```

<a id="sym-478131"></a>

## FJsonUtility::ParseString

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanCaptureProtocolStack/Public/Control/Messages/ControlJsonUtilities.h, строка 33 · prototype

```
UE_API TProtocolResult<void> FJsonUtility::ParseString(const TSharedPtr<FJsonObject> & InBody,const FString & InFieldName,FString & OutFieldValue)
```

[Разбор связанной реализации](symbols-0478.md#sym-477707)

<a id="sym-478132"></a>

## FJsonUtility::ParseBool

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanCaptureProtocolStack/Public/Control/Messages/ControlJsonUtilities.h, строка 34 · prototype

```
UE_API TProtocolResult<void> FJsonUtility::ParseBool(const TSharedPtr<FJsonObject> & InBody,const FString & InFieldName,bool & OutFieldValue)
```

[Разбор связанной реализации](symbols-0478.md#sym-477708)

<a id="sym-478133"></a>

## FJsonUtility::ParseObject

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanCaptureProtocolStack/Public/Control/Messages/ControlJsonUtilities.h, строка 35 · prototype

```
UE_API TProtocolResult<void> FJsonUtility::ParseObject(const TSharedPtr<FJsonObject> & InBody,const FString & InFieldName,const TSharedPtr<FJsonObject> * & OutFieldValue)
```

[Разбор связанной реализации](symbols-0478.md#sym-477709)

<a id="sym-478134"></a>

## FJsonUtility::ParseArray

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanCaptureProtocolStack/Public/Control/Messages/ControlJsonUtilities.h, строка 36 · prototype

```
UE_API TProtocolResult<void> FJsonUtility::ParseArray(const TSharedPtr<FJsonObject> & InBody,const FString & InFieldName,const TArray<TSharedPtr<FJsonValue>> * & OutFieldValue)
```

[Разбор связанной реализации](symbols-0478.md#sym-477710)

<a id="sym-478135"></a>

## FControlMessage::FControlMessage

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanCaptureProtocolStack/Public/Control/Messages/ControlMessage.h, строка 23 · prototype

```
UE_API FControlMessage::FControlMessage(FString InAddressPath,EType InType,TSharedPtr<FJsonObject> InBody)
```

[Разбор связанной реализации](symbols-0478.md#sym-477714)

<a id="sym-478136"></a>

## FControlMessage::FControlMessage

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanCaptureProtocolStack/Public/Control/Messages/ControlMessage.h, строка 25 · prototype

```
FControlMessage::FControlMessage(const FControlMessage & InOther)
```

Явное объявление · строки 25–25

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-478137"></a>

## FControlMessage::FControlMessage

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanCaptureProtocolStack/Public/Control/Messages/ControlMessage.h, строка 26 · prototype

```
FControlMessage::FControlMessage(FControlMessage && InOther)
```

Явное объявление · строки 26–26

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-478138"></a>

## FControlMessage::operator =

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanCaptureProtocolStack/Public/Control/Messages/ControlMessage.h, строка 28 · prototype

```
FControlMessage & FControlMessage::operator =(const FControlMessage & InOther)
```

Явное объявление · строки 28–28

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-478139"></a>

## FControlMessage::operator =

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanCaptureProtocolStack/Public/Control/Messages/ControlMessage.h, строка 29 · prototype

```
FControlMessage & FControlMessage::operator =(FControlMessage && InOther)
```

Явное объявление · строки 29–29

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-478140"></a>

## FControlMessage::Deserialize

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanCaptureProtocolStack/Public/Control/Messages/ControlMessage.h, строка 31 · prototype

```
UE_API TProtocolResult<FControlMessage> FControlMessage::Deserialize(const FControlPacket & InPacket)
```

[Разбор связанной реализации](symbols-0478.md#sym-477711)

<a id="sym-478141"></a>

## FControlMessage::Serialize

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanCaptureProtocolStack/Public/Control/Messages/ControlMessage.h, строка 32 · prototype

```
UE_API TProtocolResult<FControlPacket> FControlMessage::Serialize(const FControlMessage & InMessage)
```

[Разбор связанной реализации](symbols-0478.md#sym-477712)

<a id="sym-478142"></a>

## FControlMessage::SetSessionId

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanCaptureProtocolStack/Public/Control/Messages/ControlMessage.h, строка 34 · prototype

```
UE_API void FControlMessage::SetSessionId(FString InSessionId)
```

[Разбор связанной реализации](symbols-0478.md#sym-477715)

<a id="sym-478143"></a>

## FControlMessage::SetTransactionId

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanCaptureProtocolStack/Public/Control/Messages/ControlMessage.h, строка 35 · prototype

```
UE_API void FControlMessage::SetTransactionId(uint32 InTransactionId)
```

[Разбор связанной реализации](symbols-0478.md#sym-477716)

<a id="sym-478144"></a>

## FControlMessage::SetTimestamp

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanCaptureProtocolStack/Public/Control/Messages/ControlMessage.h, строка 36 · prototype

```
UE_API void FControlMessage::SetTimestamp(uint64 InTimestamp)
```

[Разбор связанной реализации](symbols-0478.md#sym-477717)

<a id="sym-478145"></a>

## FControlMessage::GetSessionId

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanCaptureProtocolStack/Public/Control/Messages/ControlMessage.h, строка 38 · prototype

```
UE_API const FString & FControlMessage::GetSessionId() const
```

[Разбор связанной реализации](symbols-0478.md#sym-477718)

<a id="sym-478146"></a>

## FControlMessage::GetAddressPath

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanCaptureProtocolStack/Public/Control/Messages/ControlMessage.h, строка 39 · prototype

```
UE_API const FString & FControlMessage::GetAddressPath() const
```

[Разбор связанной реализации](symbols-0478.md#sym-477719)

<a id="sym-478147"></a>

## FControlMessage::GetTransactionId

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanCaptureProtocolStack/Public/Control/Messages/ControlMessage.h, строка 40 · prototype

```
UE_API uint32 FControlMessage::GetTransactionId() const
```

[Разбор связанной реализации](symbols-0478.md#sym-477720)

<a id="sym-478148"></a>

## FControlMessage::GetTimestamp

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanCaptureProtocolStack/Public/Control/Messages/ControlMessage.h, строка 41 · prototype

```
UE_API uint64 FControlMessage::GetTimestamp() const
```

[Разбор связанной реализации](symbols-0478.md#sym-477721)

<a id="sym-478149"></a>

## FControlMessage::GetType

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanCaptureProtocolStack/Public/Control/Messages/ControlMessage.h, строка 42 · prototype

```
UE_API EType FControlMessage::GetType() const
```

[Разбор связанной реализации](symbols-0478.md#sym-477722)

<a id="sym-478150"></a>

## FControlMessage::GetBody

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanCaptureProtocolStack/Public/Control/Messages/ControlMessage.h, строка 43 · prototype

```
UE_API const TSharedPtr<FJsonObject> & FControlMessage::GetBody() const
```

[Разбор связанной реализации](symbols-0478.md#sym-477723)

<a id="sym-478151"></a>

## FControlMessage::GetBody

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanCaptureProtocolStack/Public/Control/Messages/ControlMessage.h, строка 44 · prototype

```
UE_API TSharedPtr<FJsonObject> & FControlMessage::GetBody()
```

[Разбор связанной реализации](symbols-0478.md#sym-477724)

<a id="sym-478152"></a>

## FControlMessage::GetErrorName

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanCaptureProtocolStack/Public/Control/Messages/ControlMessage.h, строка 46 · prototype

```
UE_API const FString & FControlMessage::GetErrorName() const
```

[Разбор связанной реализации](symbols-0478.md#sym-477725)

<a id="sym-478153"></a>

## FControlMessage::GetErrorDescription

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanCaptureProtocolStack/Public/Control/Messages/ControlMessage.h, строка 47 · prototype

```
UE_API const FString & FControlMessage::GetErrorDescription() const
```

[Разбор связанной реализации](symbols-0478.md#sym-477726)

<a id="sym-478154"></a>

## FControlMessage::FControlMessage

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanCaptureProtocolStack/Public/Control/Messages/ControlMessage.h, строка 57 · prototype

```
UE_API FControlMessage::FControlMessage(FString InSessionId,FString InAddressPath,uint32 InTransactionId,uint64 InTimestamp,EType InMessageType,TSharedPtr<FJsonObject> InBody,FErrorResponse InError)
```

[Разбор связанной реализации](symbols-0478.md#sym-477713)

<a id="sym-478155"></a>

## FControlMessage::DeserializeType

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanCaptureProtocolStack/Public/Control/Messages/ControlMessage.h, строка 65 · prototype

```
UE_API EType FControlMessage::DeserializeType(FString InMessageTypeStr)
```

[Разбор связанной реализации](symbols-0478.md#sym-477727)

<a id="sym-478156"></a>

## FControlMessage::SerializeType

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanCaptureProtocolStack/Public/Control/Messages/ControlMessage.h, строка 66 · prototype

```
UE_API FString FControlMessage::SerializeType(EType InMessageType)
```

[Разбор связанной реализации](symbols-0478.md#sym-477728)

<a id="sym-478157"></a>

## FControlRequest::FControlRequest

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanCaptureProtocolStack/Public/Control/Messages/ControlRequest.h, строка 14 · prototype

```
UE_API FControlRequest::FControlRequest(FString InAddressPath)
```

[Разбор связанной реализации](symbols-0478.md#sym-477729)

<a id="sym-478158"></a>

## FControlRequest::~FControlRequest

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanCaptureProtocolStack/Public/Control/Messages/ControlRequest.h, строка 15 · prototype

```
FControlRequest::~FControlRequest()
```

Явное объявление · строки 15–15

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-478159"></a>

## FControlRequest::GetAddressPath

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanCaptureProtocolStack/Public/Control/Messages/ControlRequest.h, строка 17 · prototype

```
UE_API const FString & FControlRequest::GetAddressPath() const
```

[Разбор связанной реализации](symbols-0478.md#sym-477730)

<a id="sym-478160"></a>

## FControlRequest::GetBody

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanCaptureProtocolStack/Public/Control/Messages/ControlRequest.h, строка 18 · prototype

```
UE_API TSharedPtr<FJsonObject> FControlRequest::GetBody() const
```

[Разбор связанной реализации](symbols-0478.md#sym-477731)

<a id="sym-478161"></a>

## FKeepAliveRequest::FKeepAliveRequest

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanCaptureProtocolStack/Public/Control/Messages/ControlRequest.h, строка 32 · prototype

```
UE_API FKeepAliveRequest::FKeepAliveRequest()
```

[Разбор связанной реализации](symbols-0478.md#sym-477732)

<a id="sym-478162"></a>

## FStartSessionRequest::FStartSessionRequest

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanCaptureProtocolStack/Public/Control/Messages/ControlRequest.h, строка 41 · prototype

```
UE_API FStartSessionRequest::FStartSessionRequest()
```

[Разбор связанной реализации](symbols-0478.md#sym-477733)

<a id="sym-478163"></a>

## FStopSessionRequest::FStopSessionRequest

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanCaptureProtocolStack/Public/Control/Messages/ControlRequest.h, строка 50 · prototype

```
UE_API FStopSessionRequest::FStopSessionRequest()
```

[Разбор связанной реализации](symbols-0478.md#sym-477734)

<a id="sym-478164"></a>

## FGetServerInformationRequest::FGetServerInformationRequest

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanCaptureProtocolStack/Public/Control/Messages/ControlRequest.h, строка 60 · prototype

```
UE_API FGetServerInformationRequest::FGetServerInformationRequest()
```

[Разбор связанной реализации](symbols-0478.md#sym-477735)

<a id="sym-478165"></a>

## FSubscribeRequest::FSubscribeRequest

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanCaptureProtocolStack/Public/Control/Messages/ControlRequest.h, строка 69 · prototype

```
UE_API FSubscribeRequest::FSubscribeRequest()
```

[Разбор связанной реализации](symbols-0478.md#sym-477736)

<a id="sym-478166"></a>

## FUnsubscribeRequest::FUnsubscribeRequest

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanCaptureProtocolStack/Public/Control/Messages/ControlRequest.h, строка 78 · prototype

```
UE_API FUnsubscribeRequest::FUnsubscribeRequest()
```

[Разбор связанной реализации](symbols-0478.md#sym-477737)

<a id="sym-478167"></a>

## FGetStateRequest::FGetStateRequest

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanCaptureProtocolStack/Public/Control/Messages/ControlRequest.h, строка 87 · prototype

```
UE_API FGetStateRequest::FGetStateRequest()
```

[Разбор связанной реализации](symbols-0478.md#sym-477738)

<a id="sym-478168"></a>

## FStartRecordingTakeRequest::FStartRecordingTakeRequest

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanCaptureProtocolStack/Public/Control/Messages/ControlRequest.h, строка 96 · prototype

```
UE_API FStartRecordingTakeRequest::FStartRecordingTakeRequest(FString InSlateName,uint16 InTakeNumber,TOptional<FString> InSubject=TOptional<FString> (),TOptional<FString> InScenario=TOptional<FString> (),TOptional<TArray<FString>> InTags=TOptional<TArray<FString>> ())
```

[Разбор связанной реализации](symbols-0478.md#sym-477739)

<a id="sym-478169"></a>

## FStartRecordingTakeRequest::GetBody

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanCaptureProtocolStack/Public/Control/Messages/ControlRequest.h, строка 102 · prototype

```
UE_API TSharedPtr<FJsonObject> FStartRecordingTakeRequest::GetBody() const
```

[Разбор связанной реализации](symbols-0478.md#sym-477740)

<a id="sym-478170"></a>

## FStopRecordingTakeRequest::FStopRecordingTakeRequest

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanCaptureProtocolStack/Public/Control/Messages/ControlRequest.h, строка 119 · prototype

```
UE_API FStopRecordingTakeRequest::FStopRecordingTakeRequest()
```

[Разбор связанной реализации](symbols-0478.md#sym-477741)

<a id="sym-478171"></a>

## FAbortRecordingTakeRequest::FAbortRecordingTakeRequest

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanCaptureProtocolStack/Public/Control/Messages/ControlRequest.h, строка 128 · prototype

```
UE_API FAbortRecordingTakeRequest::FAbortRecordingTakeRequest()
```

[Разбор связанной реализации](symbols-0478.md#sym-477742)

<a id="sym-478172"></a>

## FGetTakeListRequest::FGetTakeListRequest

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanCaptureProtocolStack/Public/Control/Messages/ControlRequest.h, строка 137 · prototype

```
UE_API FGetTakeListRequest::FGetTakeListRequest()
```

[Разбор связанной реализации](symbols-0478.md#sym-477743)

<a id="sym-478173"></a>

## FGetTakeMetadataRequest::FGetTakeMetadataRequest

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanCaptureProtocolStack/Public/Control/Messages/ControlRequest.h, строка 146 · prototype

```
UE_API FGetTakeMetadataRequest::FGetTakeMetadataRequest(TArray<FString> InNames)
```

[Разбор связанной реализации](symbols-0478.md#sym-477744)

<a id="sym-478174"></a>

## FGetTakeMetadataRequest::GetBody

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanCaptureProtocolStack/Public/Control/Messages/ControlRequest.h, строка 148 · prototype

```
UE_API TSharedPtr<FJsonObject> FGetTakeMetadataRequest::GetBody() const
```

[Разбор связанной реализации](symbols-0478.md#sym-477745)

<a id="sym-478175"></a>

## FControlResponse::FControlResponse

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanCaptureProtocolStack/Public/Control/Messages/ControlResponse.h, строка 13 · prototype

```
UE_API FControlResponse::FControlResponse(FString InAddressPath)
```

[Разбор связанной реализации](symbols-0478.md#sym-477746)

<a id="sym-478176"></a>

## FControlResponse::~FControlResponse

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanCaptureProtocolStack/Public/Control/Messages/ControlResponse.h, строка 14 · prototype

```
FControlResponse::~FControlResponse()
```

Явное объявление · строки 14–14

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-478177"></a>

## FControlResponse::Parse

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanCaptureProtocolStack/Public/Control/Messages/ControlResponse.h, строка 16 · prototype

```
UE_API TProtocolResult<void> FControlResponse::Parse(TSharedPtr<FJsonObject> InBody)
```

[Разбор связанной реализации](symbols-0478.md#sym-477747)

<a id="sym-478178"></a>

## FControlResponse::GetAddressPath

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanCaptureProtocolStack/Public/Control/Messages/ControlResponse.h, строка 18 · prototype

```
UE_API const FString & FControlResponse::GetAddressPath() const
```

[Разбор связанной реализации](symbols-0478.md#sym-477748)

<a id="sym-478179"></a>

## FKeepAliveResponse::FKeepAliveResponse

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanCaptureProtocolStack/Public/Control/Messages/ControlResponse.h, строка 30 · prototype

```
UE_API FKeepAliveResponse::FKeepAliveResponse()
```

[Разбор связанной реализации](symbols-0478.md#sym-477749)

<a id="sym-478180"></a>

## FStartSessionResponse::FStartSessionResponse

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanCaptureProtocolStack/Public/Control/Messages/ControlResponse.h, строка 37 · prototype

```
UE_API FStartSessionResponse::FStartSessionResponse()
```

[Разбор связанной реализации](symbols-0478.md#sym-477750)

<a id="sym-478181"></a>

## FStartSessionResponse::Parse

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanCaptureProtocolStack/Public/Control/Messages/ControlResponse.h, строка 39 · prototype

```
UE_API TProtocolResult<void> FStartSessionResponse::Parse(TSharedPtr<FJsonObject> InBody)
```

[Разбор связанной реализации](symbols-0478.md#sym-477751)

<a id="sym-478182"></a>

## FStartSessionResponse::GetSessionId

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanCaptureProtocolStack/Public/Control/Messages/ControlResponse.h, строка 41 · prototype

```
UE_API const FString & FStartSessionResponse::GetSessionId() const
```

[Разбор связанной реализации](symbols-0478.md#sym-477752)

<a id="sym-478183"></a>

## FStopSessionResponse::FStopSessionResponse

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanCaptureProtocolStack/Public/Control/Messages/ControlResponse.h, строка 52 · prototype

```
UE_API FStopSessionResponse::FStopSessionResponse()
```

[Разбор связанной реализации](symbols-0478.md#sym-477753)

<a id="sym-478184"></a>

## FGetServerInformationResponse::FGetServerInformationResponse

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanCaptureProtocolStack/Public/Control/Messages/ControlResponse.h, строка 59 · prototype

```
UE_API FGetServerInformationResponse::FGetServerInformationResponse()
```

[Разбор связанной реализации](symbols-0478.md#sym-477754)

<a id="sym-478185"></a>

## FGetServerInformationResponse::Parse

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanCaptureProtocolStack/Public/Control/Messages/ControlResponse.h, строка 61 · prototype

```
UE_API TProtocolResult<void> FGetServerInformationResponse::Parse(TSharedPtr<FJsonObject> InBody)
```

[Разбор связанной реализации](symbols-0478.md#sym-477755)

<a id="sym-478186"></a>

## FGetServerInformationResponse::GetId

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanCaptureProtocolStack/Public/Control/Messages/ControlResponse.h, строка 63 · prototype

```
UE_API const FString & FGetServerInformationResponse::GetId() const
```

[Разбор связанной реализации](symbols-0478.md#sym-477756)

<a id="sym-478187"></a>

## FGetServerInformationResponse::GetName

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanCaptureProtocolStack/Public/Control/Messages/ControlResponse.h, строка 64 · prototype

```
UE_API const FString & FGetServerInformationResponse::GetName() const
```

[Разбор связанной реализации](symbols-0478.md#sym-477757)

<a id="sym-478188"></a>

## FGetServerInformationResponse::GetModel

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanCaptureProtocolStack/Public/Control/Messages/ControlResponse.h, строка 65 · prototype

```
UE_API const FString & FGetServerInformationResponse::GetModel() const
```

[Разбор связанной реализации](symbols-0478.md#sym-477758)

<a id="sym-478189"></a>

## FGetServerInformationResponse::GetPlatformName

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanCaptureProtocolStack/Public/Control/Messages/ControlResponse.h, строка 66 · prototype

```
UE_API const FString & FGetServerInformationResponse::GetPlatformName() const
```

[Разбор связанной реализации](symbols-0478.md#sym-477759)

<a id="sym-478190"></a>

## FGetServerInformationResponse::GetPlatformVersion

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanCaptureProtocolStack/Public/Control/Messages/ControlResponse.h, строка 67 · prototype

```
UE_API const FString & FGetServerInformationResponse::GetPlatformVersion() const
```

[Разбор связанной реализации](symbols-0478.md#sym-477760)

<a id="sym-478191"></a>

## FGetServerInformationResponse::GetSoftwareName

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanCaptureProtocolStack/Public/Control/Messages/ControlResponse.h, строка 68 · prototype

```
UE_API const FString & FGetServerInformationResponse::GetSoftwareName() const
```

[Разбор связанной реализации](symbols-0478.md#sym-477761)

<a id="sym-478192"></a>

## FGetServerInformationResponse::GetSoftwareVersion

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanCaptureProtocolStack/Public/Control/Messages/ControlResponse.h, строка 69 · prototype

```
UE_API const FString & FGetServerInformationResponse::GetSoftwareVersion() const
```

[Разбор связанной реализации](symbols-0478.md#sym-477762)

<a id="sym-478193"></a>

## FGetServerInformationResponse::GetExportPort

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanCaptureProtocolStack/Public/Control/Messages/ControlResponse.h, строка 70 · prototype

```
UE_API uint16 FGetServerInformationResponse::GetExportPort() const
```

[Разбор связанной реализации](symbols-0478.md#sym-477763)

<a id="sym-478194"></a>

## FSubscribeResponse::FSubscribeResponse

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanCaptureProtocolStack/Public/Control/Messages/ControlResponse.h, строка 88 · prototype

```
UE_API FSubscribeResponse::FSubscribeResponse()
```

[Разбор связанной реализации](symbols-0478.md#sym-477764)

<a id="sym-478195"></a>

## FUnsubscribeResponse::FUnsubscribeResponse

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanCaptureProtocolStack/Public/Control/Messages/ControlResponse.h, строка 95 · prototype

```
UE_API FUnsubscribeResponse::FUnsubscribeResponse()
```

[Разбор связанной реализации](symbols-0478.md#sym-477765)

<a id="sym-478196"></a>

## FGetStateResponse::FGetStateResponse

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanCaptureProtocolStack/Public/Control/Messages/ControlResponse.h, строка 103 · prototype

```
UE_API FGetStateResponse::FGetStateResponse()
```

[Разбор связанной реализации](symbols-0478.md#sym-477766)

<a id="sym-478197"></a>

## FGetStateResponse::Parse

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanCaptureProtocolStack/Public/Control/Messages/ControlResponse.h, строка 105 · prototype

```
UE_API TProtocolResult<void> FGetStateResponse::Parse(TSharedPtr<FJsonObject> InBody)
```

[Разбор связанной реализации](symbols-0478.md#sym-477767)

<a id="sym-478198"></a>

## FGetStateResponse::IsRecording

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanCaptureProtocolStack/Public/Control/Messages/ControlResponse.h, строка 107 · prototype

```
UE_API bool FGetStateResponse::IsRecording() const
```

[Разбор связанной реализации](symbols-0478.md#sym-477768)

<a id="sym-478199"></a>

## FGetStateResponse::GetPlatformState

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanCaptureProtocolStack/Public/Control/Messages/ControlResponse.h, строка 108 · prototype

```
UE_API const TSharedPtr<FJsonObject> & FGetStateResponse::GetPlatformState() const
```

[Разбор связанной реализации](symbols-0478.md#sym-477769)

<a id="sym-478200"></a>

## FStartRecordingTakeResponse::FStartRecordingTakeResponse

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanCaptureProtocolStack/Public/Control/Messages/ControlResponse.h, строка 120 · prototype

```
UE_API FStartRecordingTakeResponse::FStartRecordingTakeResponse()
```

[Разбор связанной реализации](symbols-0478.md#sym-477770)

<a id="sym-478201"></a>

## FStopRecordingTakeResponse::FStopRecordingTakeResponse

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanCaptureProtocolStack/Public/Control/Messages/ControlResponse.h, строка 127 · prototype

```
UE_API FStopRecordingTakeResponse::FStopRecordingTakeResponse()
```

[Разбор связанной реализации](symbols-0478.md#sym-477771)

<a id="sym-478202"></a>

## FStopRecordingTakeResponse::Parse

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanCaptureProtocolStack/Public/Control/Messages/ControlResponse.h, строка 129 · prototype

```
UE_API TProtocolResult<void> FStopRecordingTakeResponse::Parse(TSharedPtr<FJsonObject> InBody)
```

[Разбор связанной реализации](symbols-0478.md#sym-477773)

<a id="sym-478203"></a>

## FStopRecordingTakeResponse::GetTakeName

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanCaptureProtocolStack/Public/Control/Messages/ControlResponse.h, строка 131 · prototype

```
UE_API const FString & FStopRecordingTakeResponse::GetTakeName() const
```

[Разбор связанной реализации](symbols-0478.md#sym-477774)

<a id="sym-478204"></a>

## FAbortRecordingTakeResponse::FAbortRecordingTakeResponse

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanCaptureProtocolStack/Public/Control/Messages/ControlResponse.h, строка 141 · prototype

```
UE_API FAbortRecordingTakeResponse::FAbortRecordingTakeResponse()
```

[Разбор связанной реализации](symbols-0478.md#sym-477772)

<a id="sym-478205"></a>

## FGetTakeListResponse::FGetTakeListResponse

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanCaptureProtocolStack/Public/Control/Messages/ControlResponse.h, строка 148 · prototype

```
UE_API FGetTakeListResponse::FGetTakeListResponse()
```

[Разбор связанной реализации](symbols-0478.md#sym-477775)

<a id="sym-478206"></a>

## FGetTakeListResponse::Parse

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanCaptureProtocolStack/Public/Control/Messages/ControlResponse.h, строка 150 · prototype

```
UE_API TProtocolResult<void> FGetTakeListResponse::Parse(TSharedPtr<FJsonObject> InBody)
```

[Разбор связанной реализации](symbols-0478.md#sym-477776)

<a id="sym-478207"></a>

## FGetTakeListResponse::GetNames

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanCaptureProtocolStack/Public/Control/Messages/ControlResponse.h, строка 152 · prototype

```
UE_API const TArray<FString> & FGetTakeListResponse::GetNames() const
```

[Разбор связанной реализации](symbols-0478.md#sym-477777)

<a id="sym-478208"></a>

## FGetTakeMetadataResponse::FGetTakeMetadataResponse

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanCaptureProtocolStack/Public/Control/Messages/ControlResponse.h, строка 202 · prototype

```
UE_API FGetTakeMetadataResponse::FGetTakeMetadataResponse()
```

[Разбор связанной реализации](symbols-0478.md#sym-477778)

<a id="sym-478209"></a>

## FGetTakeMetadataResponse::Parse

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanCaptureProtocolStack/Public/Control/Messages/ControlResponse.h, строка 204 · prototype

```
UE_API TProtocolResult<void> FGetTakeMetadataResponse::Parse(TSharedPtr<FJsonObject> InBody)
```

[Разбор связанной реализации](symbols-0478.md#sym-477779)

<a id="sym-478210"></a>

## FGetTakeMetadataResponse::GetTakes

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanCaptureProtocolStack/Public/Control/Messages/ControlResponse.h, строка 206 · prototype

```
UE_API const TArray<FTakeObject> & FGetTakeMetadataResponse::GetTakes() const
```

Реализация для этой записи пока не установлена.

<a id="sym-478211"></a>

## FGetTakeMetadataResponse::CreateTakeObject

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanCaptureProtocolStack/Public/Control/Messages/ControlResponse.h, строка 210 · prototype

```
UE_API TProtocolResult<void> FGetTakeMetadataResponse::CreateTakeObject(const TSharedPtr<FJsonObject> & InTakeObject,FTakeObject & OutTake) const
```

[Разбор связанной реализации](symbols-0478.md#sym-477781)

<a id="sym-478212"></a>

## FGetTakeMetadataResponse::CreateFileObject

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanCaptureProtocolStack/Public/Control/Messages/ControlResponse.h, строка 211 · prototype

```
UE_API TProtocolResult<void> FGetTakeMetadataResponse::CreateFileObject(const TSharedPtr<FJsonObject> & InFileObject,FFileObject & OutFile) const
```

[Разбор связанной реализации](symbols-0478.md#sym-477782)

<a id="sym-478213"></a>

## FControlUpdateCreator::Create

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanCaptureProtocolStack/Public/Control/Messages/ControlUpdate.h, строка 17 · prototype

```
TProtocolResult<TSharedRef<FControlUpdate>> FControlUpdateCreator::Create(const FString & InAddressPath)
```

[Разбор связанной реализации](symbols-0478.md#sym-477783)

<a id="sym-478214"></a>

## FControlUpdate::DECLARE_DELEGATE_OneParam

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanCaptureProtocolStack/Public/Control/Messages/ControlUpdate.h, строка 24 · prototype

```
FControlUpdate::DECLARE_DELEGATE_OneParam(FOnUpdateMessage,TSharedPtr<FControlUpdate> InUpdateMessage)
```

Явное объявление · строки 24–24

```
Объявляет одноадресный делегат. Аргументы объявления — (FOnUpdateMessage,TSharedPtr<FControlUpdate> InUpdateMessage). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:48  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-478215"></a>

## FControlUpdate::FControlUpdate

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanCaptureProtocolStack/Public/Control/Messages/ControlUpdate.h, строка 26 · prototype

```
UE_API FControlUpdate::FControlUpdate(FString InAddressPath)
```

[Разбор связанной реализации](symbols-0478.md#sym-477784)

<a id="sym-478216"></a>

## FControlUpdate::~FControlUpdate

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanCaptureProtocolStack/Public/Control/Messages/ControlUpdate.h, строка 27 · prototype

```
FControlUpdate::~FControlUpdate()
```

Явное объявление · строки 27–27

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-478217"></a>

## FControlUpdate::GetAddressPath

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanCaptureProtocolStack/Public/Control/Messages/ControlUpdate.h, строка 29 · prototype

```
UE_API const FString & FControlUpdate::GetAddressPath() const
```

[Разбор связанной реализации](symbols-0478.md#sym-477785)

<a id="sym-478218"></a>

## FControlUpdate::Parse

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanCaptureProtocolStack/Public/Control/Messages/ControlUpdate.h, строка 31 · prototype

```
UE_API TProtocolResult<void> FControlUpdate::Parse(TSharedPtr<FJsonObject> InBody)
```

[Разбор связанной реализации](symbols-0478.md#sym-477786)

<a id="sym-478219"></a>

## FSessionStopped::FSessionStopped

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanCaptureProtocolStack/Public/Control/Messages/ControlUpdate.h, строка 43 · prototype

```
UE_API FSessionStopped::FSessionStopped()
```

[Разбор связанной реализации](symbols-0478.md#sym-477787)

<a id="sym-478220"></a>

## FRecordingStatusUpdate::FRecordingStatusUpdate

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanCaptureProtocolStack/Public/Control/Messages/ControlUpdate.h, строка 50 · prototype

```
UE_API FRecordingStatusUpdate::FRecordingStatusUpdate()
```

[Разбор связанной реализации](symbols-0478.md#sym-477788)

<a id="sym-478221"></a>

## FRecordingStatusUpdate::Parse

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanCaptureProtocolStack/Public/Control/Messages/ControlUpdate.h, строка 52 · prototype

```
UE_API TProtocolResult<void> FRecordingStatusUpdate::Parse(TSharedPtr<FJsonObject> InBody)
```

[Разбор связанной реализации](symbols-0478.md#sym-477789)

<a id="sym-478222"></a>

## FRecordingStatusUpdate::IsRecording

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanCaptureProtocolStack/Public/Control/Messages/ControlUpdate.h, строка 54 · prototype

```
UE_API bool FRecordingStatusUpdate::IsRecording() const
```

[Разбор связанной реализации](symbols-0478.md#sym-477790)

<a id="sym-478223"></a>

## FBaseTakeUpdate::Parse

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanCaptureProtocolStack/Public/Control/Messages/ControlUpdate.h, строка 67 · prototype

```
UE_API TProtocolResult<void> FBaseTakeUpdate::Parse(TSharedPtr<FJsonObject> InBody)
```

[Разбор связанной реализации](symbols-0478.md#sym-477791)

<a id="sym-478224"></a>

## FBaseTakeUpdate::GetTakeName

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanCaptureProtocolStack/Public/Control/Messages/ControlUpdate.h, строка 69 · prototype

```
UE_API const FString & FBaseTakeUpdate::GetTakeName() const
```

[Разбор связанной реализации](symbols-0478.md#sym-477792)

<a id="sym-478225"></a>

## FTakeAddedUpdate::FTakeAddedUpdate

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanCaptureProtocolStack/Public/Control/Messages/ControlUpdate.h, строка 80 · prototype

```
UE_API FTakeAddedUpdate::FTakeAddedUpdate()
```

[Разбор связанной реализации](symbols-0478.md#sym-477793)

<a id="sym-478226"></a>

## FTakeRemovedUpdate::FTakeRemovedUpdate

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanCaptureProtocolStack/Public/Control/Messages/ControlUpdate.h, строка 87 · prototype

```
UE_API FTakeRemovedUpdate::FTakeRemovedUpdate()
```

[Разбор связанной реализации](symbols-0478.md#sym-477794)

<a id="sym-478227"></a>

## FTakeUpdatedUpdate::FTakeUpdatedUpdate

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanCaptureProtocolStack/Public/Control/Messages/ControlUpdate.h, строка 94 · prototype

```
UE_API FTakeUpdatedUpdate::FTakeUpdatedUpdate()
```

[Разбор связанной реализации](symbols-0478.md#sym-477795)

<a id="sym-478228"></a>

## FDiskCapacityUpdate::FDiskCapacityUpdate

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanCaptureProtocolStack/Public/Control/Messages/ControlUpdate.h, строка 103 · prototype

```
UE_API FDiskCapacityUpdate::FDiskCapacityUpdate()
```

[Разбор связанной реализации](symbols-0478.md#sym-477796)

<a id="sym-478229"></a>

## FDiskCapacityUpdate::Parse

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanCaptureProtocolStack/Public/Control/Messages/ControlUpdate.h, строка 105 · prototype

```
UE_API TProtocolResult<void> FDiskCapacityUpdate::Parse(TSharedPtr<FJsonObject> InBody)
```

[Разбор связанной реализации](symbols-0478.md#sym-477797)

<a id="sym-478230"></a>

## FDiskCapacityUpdate::GetTotal

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanCaptureProtocolStack/Public/Control/Messages/ControlUpdate.h, строка 107 · prototype

```
UE_API uint64 FDiskCapacityUpdate::GetTotal() const
```

[Разбор связанной реализации](symbols-0478.md#sym-477798)

<a id="sym-478231"></a>

## FDiskCapacityUpdate::GetRemaining

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanCaptureProtocolStack/Public/Control/Messages/ControlUpdate.h, строка 108 · prototype

```
UE_API uint64 FDiskCapacityUpdate::GetRemaining() const
```

[Разбор связанной реализации](symbols-0478.md#sym-477799)

<a id="sym-478232"></a>

## FBatteryPercentageUpdate::FBatteryPercentageUpdate

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanCaptureProtocolStack/Public/Control/Messages/ControlUpdate.h, строка 120 · prototype

```
UE_API FBatteryPercentageUpdate::FBatteryPercentageUpdate()
```

[Разбор связанной реализации](symbols-0478.md#sym-477800)

<a id="sym-478233"></a>

## FBatteryPercentageUpdate::Parse

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanCaptureProtocolStack/Public/Control/Messages/ControlUpdate.h, строка 122 · prototype

```
UE_API TProtocolResult<void> FBatteryPercentageUpdate::Parse(TSharedPtr<FJsonObject> InBody)
```

[Разбор связанной реализации](symbols-0478.md#sym-477801)

<a id="sym-478234"></a>

## FBatteryPercentageUpdate::GetLevel

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanCaptureProtocolStack/Public/Control/Messages/ControlUpdate.h, строка 124 · prototype

```
UE_API float FBatteryPercentageUpdate::GetLevel() const
```

[Разбор связанной реализации](symbols-0478.md#sym-477802)

<a id="sym-478235"></a>

## FThermalStateUpdate::FThermalStateUpdate

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanCaptureProtocolStack/Public/Control/Messages/ControlUpdate.h, строка 145 · prototype

```
UE_API FThermalStateUpdate::FThermalStateUpdate()
```

[Разбор связанной реализации](symbols-0478.md#sym-477803)

<a id="sym-478236"></a>

## FThermalStateUpdate::Parse

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanCaptureProtocolStack/Public/Control/Messages/ControlUpdate.h, строка 147 · prototype

```
UE_API TProtocolResult<void> FThermalStateUpdate::Parse(TSharedPtr<FJsonObject> InBody)
```

[Разбор связанной реализации](symbols-0478.md#sym-477804)

<a id="sym-478237"></a>

## FThermalStateUpdate::GetState

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanCaptureProtocolStack/Public/Control/Messages/ControlUpdate.h, строка 149 · prototype

```
UE_API EState FThermalStateUpdate::GetState() const
```

[Разбор связанной реализации](symbols-0478.md#sym-477805)

<a id="sym-478238"></a>

## FThermalStateUpdate::ConvertState

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanCaptureProtocolStack/Public/Control/Messages/ControlUpdate.h, строка 153 · prototype

```
UE_API EState FThermalStateUpdate::ConvertState(const FString & InStateString)
```

[Разбор связанной реализации](symbols-0478.md#sym-477806)

<a id="sym-478239"></a>

## FDiscoveryCommunication::FDiscoveryCommunication

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanCaptureProtocolStack/Public/Discovery/Communication/DiscoveryCommunication.h, строка 23 · prototype

```
FDiscoveryCommunication::FDiscoveryCommunication()
```

[Разбор связанной реализации](symbols-0478.md#sym-477808)

<a id="sym-478240"></a>

## FDiscoveryCommunication::Start

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanCaptureProtocolStack/Public/Discovery/Communication/DiscoveryCommunication.h, строка 25 · prototype

```
TProtocolResult<void> FDiscoveryCommunication::Start()
```

[Разбор связанной реализации](symbols-0478.md#sym-477809)

<a id="sym-478241"></a>

## FDiscoveryCommunication::Stop

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanCaptureProtocolStack/Public/Discovery/Communication/DiscoveryCommunication.h, строка 26 · prototype

```
TProtocolResult<void> FDiscoveryCommunication::Stop()
```

[Разбор связанной реализации](symbols-0478.md#sym-477810)

<a id="sym-478242"></a>

## FDiscoveryCommunication::SendMessage

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanCaptureProtocolStack/Public/Discovery/Communication/DiscoveryCommunication.h, строка 28 · prototype

```
void FDiscoveryCommunication::SendMessage(FDiscoveryPacket InMessage,const FString & Endpoint)
```

[Разбор связанной реализации](symbols-0478.md#sym-477811)

<a id="sym-478243"></a>

## FDiscoveryCommunication::SendMessage

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanCaptureProtocolStack/Public/Discovery/Communication/DiscoveryCommunication.h, строка 29 · prototype

```
void FDiscoveryCommunication::SendMessage(FDiscoveryPacket InMessage,const FString & EndpointIp,const uint16 EndpointPort)
```

[Разбор связанной реализации](symbols-0478.md#sym-477812)

<a id="sym-478244"></a>

## FDiscoveryCommunication::SetReceiveHandler

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanCaptureProtocolStack/Public/Discovery/Communication/DiscoveryCommunication.h, строка 31 · prototype

```
void FDiscoveryCommunication::SetReceiveHandler(FOnPacketReceived InReceiveHandler)
```

[Разбор связанной реализации](symbols-0478.md#sym-477813)

<a id="sym-478245"></a>

## FDiscoveryCommunication::OnProcessReceivedPacket

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanCaptureProtocolStack/Public/Discovery/Communication/DiscoveryCommunication.h, строка 35 · prototype

```
void FDiscoveryCommunication::OnProcessReceivedPacket(FDiscoveryPacket InPacket)
```

[Разбор связанной реализации](symbols-0478.md#sym-477815)

<a id="sym-478246"></a>

## FDiscoveryCommunication::OnPacketArrived

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanCaptureProtocolStack/Public/Discovery/Communication/DiscoveryCommunication.h, строка 36 · prototype

```
void FDiscoveryCommunication::OnPacketArrived(const FArrayReaderPtr & InPayload,const FIPv4Endpoint & InEndpoint)
```

[Разбор связанной реализации](symbols-0478.md#sym-477814)

<a id="sym-478247"></a>

## FDiscoveryPacket::Deserialize

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanCaptureProtocolStack/Public/Discovery/Communication/DiscoveryPacket.h, строка 25 · prototype

```
TProtocolResult<FDiscoveryPacket> FDiscoveryPacket::Deserialize(const TConstArrayView<uint8> & InData)
```

[Разбор связанной реализации](symbols-0478.md#sym-477817)

<a id="sym-478248"></a>

## FDiscoveryPacket::Serialize

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanCaptureProtocolStack/Public/Discovery/Communication/DiscoveryPacket.h, строка 26 · prototype

```
TProtocolResult<TArray<uint8>> FDiscoveryPacket::Serialize(const FDiscoveryPacket & InPacket)
```

[Разбор связанной реализации](symbols-0478.md#sym-477818)

<a id="sym-478249"></a>

## FDiscoveryPacket::FDiscoveryPacket

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanCaptureProtocolStack/Public/Discovery/Communication/DiscoveryPacket.h, строка 28 · prototype

```
FDiscoveryPacket::FDiscoveryPacket()
```

Явное объявление · строки 28–28

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-478250"></a>

## FDiscoveryPacket::FDiscoveryPacket

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanCaptureProtocolStack/Public/Discovery/Communication/DiscoveryPacket.h, строка 29 · prototype

```
FDiscoveryPacket::FDiscoveryPacket(EMessageType InMessageType,TArray<uint8> InPayload)
```

[Разбор связанной реализации](symbols-0478.md#sym-477816)

<a id="sym-478251"></a>

## FDiscoveryPacket::FDiscoveryPacket

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanCaptureProtocolStack/Public/Discovery/Communication/DiscoveryPacket.h, строка 31 · prototype

```
FDiscoveryPacket::FDiscoveryPacket(const FDiscoveryPacket & InOther)
```

Явное объявление · строки 31–31

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-478252"></a>

## FDiscoveryPacket::FDiscoveryPacket

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanCaptureProtocolStack/Public/Discovery/Communication/DiscoveryPacket.h, строка 32 · prototype

```
FDiscoveryPacket::FDiscoveryPacket(FDiscoveryPacket && InOther)
```

Явное объявление · строки 32–32

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-478253"></a>

## FDiscoveryPacket::operator =

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanCaptureProtocolStack/Public/Discovery/Communication/DiscoveryPacket.h, строка 34 · prototype

```
FDiscoveryPacket & FDiscoveryPacket::operator =(const FDiscoveryPacket & InOther)
```

Явное объявление · строки 34–34

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-478254"></a>

## FDiscoveryPacket::operator =

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanCaptureProtocolStack/Public/Discovery/Communication/DiscoveryPacket.h, строка 35 · prototype

```
FDiscoveryPacket & FDiscoveryPacket::operator =(FDiscoveryPacket && InOther)
```

Явное объявление · строки 35–35

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-478255"></a>

## FDiscoveryPacket::GetMessageType

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanCaptureProtocolStack/Public/Discovery/Communication/DiscoveryPacket.h, строка 37 · prototype

```
const EMessageType FDiscoveryPacket::GetMessageType() const
```

Реализация для этой записи пока не установлена.

<a id="sym-478256"></a>

## FDiscoveryPacket::GetPayload

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanCaptureProtocolStack/Public/Discovery/Communication/DiscoveryPacket.h, строка 38 · prototype

```
const TArray<uint8> & FDiscoveryPacket::GetPayload() const
```

[Разбор связанной реализации](symbols-0478.md#sym-477820)

<a id="sym-478257"></a>

## FDiscoveryPacket::ToMessageType

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanCaptureProtocolStack/Public/Discovery/Communication/DiscoveryPacket.h, строка 42 · prototype

```
EMessageType FDiscoveryPacket::ToMessageType(uint8 InMessageType)
```

[Разбор связанной реализации](symbols-0478.md#sym-477821)

<a id="sym-478258"></a>

## FDiscoveryPacket::FromMessageType

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanCaptureProtocolStack/Public/Discovery/Communication/DiscoveryPacket.h, строка 43 · prototype

```
uint8 FDiscoveryPacket::FromMessageType(EMessageType InMessageType)
```

[Разбор связанной реализации](symbols-0478.md#sym-477822)

<a id="sym-478259"></a>

## FDiscoveryMessenger::DECLARE_DELEGATE_OneParam

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanCaptureProtocolStack/Public/Discovery/DiscoveryMessenger.h, строка 21 · prototype

```
PRAGMA_DISABLE_DEPRECATION_WARNINGS FDiscoveryMessenger::DECLARE_DELEGATE_OneParam(FOnResponseArrived,FDiscoveryResponse InResponse)
```

Явное объявление · строки 21–21

```
Объявляет одноадресный делегат. Аргументы объявления — (FOnResponseArrived,FDiscoveryResponse InResponse). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:48  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-478260"></a>

## FDiscoveryMessenger::DECLARE_DELEGATE_OneParam

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanCaptureProtocolStack/Public/Discovery/DiscoveryMessenger.h, строка 22 · prototype

```
FDiscoveryMessenger::DECLARE_DELEGATE_OneParam(FOnNotifyArrived,FDiscoveryNotify InResponse)
```

Явное объявление · строки 22–22

```
Объявляет одноадресный делегат. Аргументы объявления — (FOnNotifyArrived,FDiscoveryNotify InResponse). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:48  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-478261"></a>

## FDiscoveryMessenger::FDiscoveryMessenger

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanCaptureProtocolStack/Public/Discovery/DiscoveryMessenger.h, строка 25 · prototype

```
PRAGMA_ENABLE_DEPRECATION_WARNINGS UE_API FDiscoveryMessenger::FDiscoveryMessenger()
```

Реализация для этой записи пока не установлена.

<a id="sym-478262"></a>

## FDiscoveryMessenger::~FDiscoveryMessenger

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanCaptureProtocolStack/Public/Discovery/DiscoveryMessenger.h, строка 26 · prototype

```
UE_API FDiscoveryMessenger::~FDiscoveryMessenger()
```

[Разбор связанной реализации](symbols-0478.md#sym-477824)

<a id="sym-478263"></a>

## FDiscoveryMessenger::Start

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanCaptureProtocolStack/Public/Discovery/DiscoveryMessenger.h, строка 28 · prototype

```
UE_API TProtocolResult<void> FDiscoveryMessenger::Start()
```

[Разбор связанной реализации](symbols-0478.md#sym-477825)

<a id="sym-478264"></a>

## FDiscoveryMessenger::Stop

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanCaptureProtocolStack/Public/Discovery/DiscoveryMessenger.h, строка 29 · prototype

```
UE_API TProtocolResult<void> FDiscoveryMessenger::Stop()
```

[Разбор связанной реализации](symbols-0478.md#sym-477826)

<a id="sym-478265"></a>

## FDiscoveryMessenger::SendMulticastRequest

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanCaptureProtocolStack/Public/Discovery/DiscoveryMessenger.h, строка 31 · prototype

```
UE_API TProtocolResult<void> FDiscoveryMessenger::SendMulticastRequest()
```

[Разбор связанной реализации](symbols-0478.md#sym-477827)

<a id="sym-478266"></a>

## FDiscoveryMessenger::SetResponseHandler

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanCaptureProtocolStack/Public/Discovery/DiscoveryMessenger.h, строка 33 · prototype

```
UE_API void FDiscoveryMessenger::SetResponseHandler(FOnResponseArrived InOnResponse)
```

[Разбор связанной реализации](symbols-0478.md#sym-477828)

<a id="sym-478267"></a>

## FDiscoveryMessenger::SetNotifyHandler

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanCaptureProtocolStack/Public/Discovery/DiscoveryMessenger.h, строка 34 · prototype

```
UE_API void FDiscoveryMessenger::SetNotifyHandler(FOnNotifyArrived InOnNotify)
```

[Разбор связанной реализации](symbols-0478.md#sym-477829)

<a id="sym-478268"></a>

## FDiscoveryMessenger::OnPacketArrived

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanCaptureProtocolStack/Public/Discovery/DiscoveryMessenger.h, строка 38 · prototype

```
UE_API void FDiscoveryMessenger::OnPacketArrived(FDiscoveryPacket InPacket)
```

[Разбор связанной реализации](symbols-0478.md#sym-477830)

<a id="sym-478269"></a>

## FDiscoveryNotify::FDiscoveryNotify

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanCaptureProtocolStack/Public/Discovery/Messages/DiscoveryNotify.h, строка 30 · prototype

```
UE_API FDiscoveryNotify::FDiscoveryNotify(FServerId InServerId,uint16 InControlPort,EConnectionState InConnectionState,TArray<uint16> InSupportedVersions)
```

[Разбор связанной реализации](symbols-0478.md#sym-477831)

<a id="sym-478270"></a>

## FDiscoveryNotify::Deserialize

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanCaptureProtocolStack/Public/Discovery/Messages/DiscoveryNotify.h, строка 32 · prototype

```
UE_API TProtocolResult<FDiscoveryNotify> FDiscoveryNotify::Deserialize(const FDiscoveryPacket & InPacket)
```

[Разбор связанной реализации](symbols-0478.md#sym-477832)

<a id="sym-478271"></a>

## FDiscoveryNotify::Serialize

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanCaptureProtocolStack/Public/Discovery/Messages/DiscoveryNotify.h, строка 33 · prototype

```
UE_API TProtocolResult<FDiscoveryPacket> FDiscoveryNotify::Serialize(const FDiscoveryNotify & InNotify)
```

[Разбор связанной реализации](symbols-0478.md#sym-477833)

<a id="sym-478272"></a>

## FDiscoveryNotify::GetServerId

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanCaptureProtocolStack/Public/Discovery/Messages/DiscoveryNotify.h, строка 35 · prototype

```
UE_API const FServerId & FDiscoveryNotify::GetServerId() const
```

Реализация для этой записи пока не установлена.

<a id="sym-478273"></a>

## FDiscoveryNotify::GetControlPort

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanCaptureProtocolStack/Public/Discovery/Messages/DiscoveryNotify.h, строка 36 · prototype

```
UE_API uint16 FDiscoveryNotify::GetControlPort() const
```

[Разбор связанной реализации](symbols-0478.md#sym-477835)

<a id="sym-478274"></a>

## FDiscoveryNotify::GetConnectionState

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanCaptureProtocolStack/Public/Discovery/Messages/DiscoveryNotify.h, строка 37 · prototype

```
UE_API EConnectionState FDiscoveryNotify::GetConnectionState() const
```

[Разбор связанной реализации](symbols-0478.md#sym-477836)

<a id="sym-478275"></a>

## FDiscoveryNotify::GetSupportedVersions

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanCaptureProtocolStack/Public/Discovery/Messages/DiscoveryNotify.h, строка 38 · prototype

```
UE_API const TArray<uint16> & FDiscoveryNotify::GetSupportedVersions() const
```

[Разбор связанной реализации](symbols-0478.md#sym-477837)

<a id="sym-478276"></a>

## FDiscoveryNotify::ToConnectionState

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanCaptureProtocolStack/Public/Discovery/Messages/DiscoveryNotify.h, строка 42 · prototype

```
UE_API EConnectionState FDiscoveryNotify::ToConnectionState(uint8 InConnectionState)
```

[Разбор связанной реализации](symbols-0478.md#sym-477838)

<a id="sym-478277"></a>

## FDiscoveryNotify::FromConnectionState

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanCaptureProtocolStack/Public/Discovery/Messages/DiscoveryNotify.h, строка 43 · prototype

```
UE_API uint8 FDiscoveryNotify::FromConnectionState(EConnectionState InConnectionState)
```

[Разбор связанной реализации](symbols-0478.md#sym-477839)

<a id="sym-478278"></a>

## FDiscoveryRequest::FDiscoveryRequest

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanCaptureProtocolStack/Public/Discovery/Messages/DiscoveryRequest.h, строка 18 · prototype

```
FDiscoveryRequest::FDiscoveryRequest()
```

Явное объявление · строки 18–18

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-478279"></a>

## FDiscoveryRequest::Deserialize

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanCaptureProtocolStack/Public/Discovery/Messages/DiscoveryRequest.h, строка 20 · prototype

```
TProtocolResult<FDiscoveryRequest> FDiscoveryRequest::Deserialize(const FDiscoveryPacket & InPacket)
```

[Разбор связанной реализации](symbols-0478.md#sym-477840)

<a id="sym-478280"></a>

## FDiscoveryRequest::Serialize

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanCaptureProtocolStack/Public/Discovery/Messages/DiscoveryRequest.h, строка 21 · prototype

```
TProtocolResult<FDiscoveryPacket> FDiscoveryRequest::Serialize(const FDiscoveryRequest & InRequest)
```

[Разбор связанной реализации](symbols-0478.md#sym-477841)

<a id="sym-478281"></a>

## FDiscoveryResponse::FDiscoveryResponse

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanCaptureProtocolStack/Public/Discovery/Messages/DiscoveryResponse.h, строка 22 · prototype

```
UE_API FDiscoveryResponse::FDiscoveryResponse(FServerId InServerId,uint16 InControlPort,TArray<uint16> InSupportedVersions)
```

[Разбор связанной реализации](symbols-0478.md#sym-477842)

<a id="sym-478282"></a>

## FDiscoveryResponse::Deserialize

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanCaptureProtocolStack/Public/Discovery/Messages/DiscoveryResponse.h, строка 24 · prototype

```
UE_API TProtocolResult<FDiscoveryResponse> FDiscoveryResponse::Deserialize(const FDiscoveryPacket & InPacket)
```

[Разбор связанной реализации](symbols-0478.md#sym-477843)

<a id="sym-478283"></a>

## FDiscoveryResponse::Serialize

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanCaptureProtocolStack/Public/Discovery/Messages/DiscoveryResponse.h, строка 25 · prototype

```
UE_API TProtocolResult<FDiscoveryPacket> FDiscoveryResponse::Serialize(const FDiscoveryResponse & InResponse)
```

[Разбор связанной реализации](symbols-0478.md#sym-477844)

<a id="sym-478284"></a>

## FDiscoveryResponse::GetServerId

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanCaptureProtocolStack/Public/Discovery/Messages/DiscoveryResponse.h, строка 27 · prototype

```
UE_API const FServerId & FDiscoveryResponse::GetServerId() const
```

Реализация для этой записи пока не установлена.

<a id="sym-478285"></a>

## FDiscoveryResponse::GetControlPort

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanCaptureProtocolStack/Public/Discovery/Messages/DiscoveryResponse.h, строка 28 · prototype

```
UE_API uint16 FDiscoveryResponse::GetControlPort() const
```

[Разбор связанной реализации](symbols-0478.md#sym-477846)

<a id="sym-478286"></a>

## FDiscoveryResponse::GetSupportedVersions

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanCaptureProtocolStack/Public/Discovery/Messages/DiscoveryResponse.h, строка 29 · prototype

```
UE_API const TArray<uint16> & FDiscoveryResponse::GetSupportedVersions() const
```

[Разбор связанной реализации](symbols-0478.md#sym-477847)

<a id="sym-478287"></a>

## FExportRequestPacket::Serialize

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanCaptureProtocolStack/Public/ExportClient/Communication/ExportCommunication.h, строка 19 · prototype

```
TProtocolResult<void> FExportRequestPacket::Serialize(const FExportRequestPacket & InRequestPacket,ITcpSocketWriter & InWriter)
```

[Разбор связанной реализации](symbols-0478.md#sym-477857)

<a id="sym-478288"></a>

## FExportResponseHeader::Deserialize

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanCaptureProtocolStack/Public/ExportClient/Communication/ExportCommunication.h, строка 27 · prototype

```
TProtocolResult<FExportResponseHeader> FExportResponseHeader::Deserialize(ITcpSocketReader & InReader)
```

[Разбор связанной реализации](symbols-0478.md#sym-477858)

<a id="sym-478289"></a>

## FExportCommunication::FExportCommunication

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanCaptureProtocolStack/Public/ExportClient/Communication/ExportCommunication.h, строка 37 · prototype

```
FExportCommunication::FExportCommunication()
```

[Разбор связанной реализации](symbols-0478.md#sym-477848)

<a id="sym-478290"></a>

## FExportCommunication::Init

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanCaptureProtocolStack/Public/ExportClient/Communication/ExportCommunication.h, строка 39 · prototype

```
TProtocolResult<void> FExportCommunication::Init()
```

[Разбор связанной реализации](symbols-0478.md#sym-477849)

<a id="sym-478291"></a>

## FExportCommunication::Start

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanCaptureProtocolStack/Public/ExportClient/Communication/ExportCommunication.h, строка 40 · prototype

```
TProtocolResult<void> FExportCommunication::Start(const FString & InServerIp,const uint16 InServerPort)
```

[Разбор связанной реализации](symbols-0478.md#sym-477850)

<a id="sym-478292"></a>

## FExportCommunication::Stop

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanCaptureProtocolStack/Public/ExportClient/Communication/ExportCommunication.h, строка 41 · prototype

```
TProtocolResult<void> FExportCommunication::Stop()
```

[Разбор связанной реализации](symbols-0478.md#sym-477851)

<a id="sym-478293"></a>

## FExportCommunication::IsRunning

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanCaptureProtocolStack/Public/ExportClient/Communication/ExportCommunication.h, строка 43 · prototype

```
bool FExportCommunication::IsRunning() const
```

[Разбор связанной реализации](symbols-0478.md#sym-477852)

<a id="sym-478294"></a>

## FExportCommunication::SendRequest

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanCaptureProtocolStack/Public/ExportClient/Communication/ExportCommunication.h, строка 45 · prototype

```
TProtocolResult<void> FExportCommunication::SendRequest(FExportHeader InHeader,FExportRequest InRequest)
```

[Разбор связанной реализации](symbols-0478.md#sym-477853)

<a id="sym-478295"></a>

## FExportCommunication::ReceiveResponseHeader

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanCaptureProtocolStack/Public/ExportClient/Communication/ExportCommunication.h, строка 46 · prototype

```
TProtocolResult<FExportResponseHeader> FExportCommunication::ReceiveResponseHeader()
```

[Разбор связанной реализации](symbols-0478.md#sym-477854)

<a id="sym-478296"></a>

## FExportCommunication::ReceiveResponseData

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanCaptureProtocolStack/Public/ExportClient/Communication/ExportCommunication.h, строка 47 · prototype

```
TProtocolResult<TArray<uint8>> FExportCommunication::ReceiveResponseData(const uint64 InSize)
```

[Разбор связанной реализации](symbols-0478.md#sym-477855)

<a id="sym-478297"></a>

## FExportCommunication::ReceiveFileHash

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanCaptureProtocolStack/Public/ExportClient/Communication/ExportCommunication.h, строка 48 · prototype

```
TProtocolResult<TStaticArray<uint8,16>> FExportCommunication::ReceiveFileHash()
```

[Разбор связанной реализации](symbols-0478.md#sym-477856)

<a id="sym-478298"></a>

## FExportHeader::FExportHeader

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanCaptureProtocolStack/Public/ExportClient/Communication/ExportHeader.h, строка 18 · prototype

```
FExportHeader::FExportHeader()
```

Явное объявление · строки 18–18

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-478299"></a>

## FExportHeader::FExportHeader

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanCaptureProtocolStack/Public/ExportClient/Communication/ExportHeader.h, строка 19 · prototype

```
FExportHeader::FExportHeader(uint16 InVersion,uint32 InTransactionId)
```

[Разбор связанной реализации](symbols-0478.md#sym-477859)

<a id="sym-478300"></a>

## FExportHeader::FExportHeader

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanCaptureProtocolStack/Public/ExportClient/Communication/ExportHeader.h, строка 21 · prototype

```
FExportHeader::FExportHeader(const FExportHeader & InOther)
```

Явное объявление · строки 21–21

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-478301"></a>

## FExportHeader::FExportHeader

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanCaptureProtocolStack/Public/ExportClient/Communication/ExportHeader.h, строка 22 · prototype

```
FExportHeader::FExportHeader(FExportHeader && InOther)
```

Явное объявление · строки 22–22

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-478302"></a>

## FExportHeader::operator =

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanCaptureProtocolStack/Public/ExportClient/Communication/ExportHeader.h, строка 24 · prototype

```
FExportHeader & FExportHeader::operator =(const FExportHeader & InOther)
```

Явное объявление · строки 24–24

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-478303"></a>

## FExportHeader::operator =

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanCaptureProtocolStack/Public/ExportClient/Communication/ExportHeader.h, строка 25 · prototype

```
FExportHeader & FExportHeader::operator =(FExportHeader && InOther)
```

Явное объявление · строки 25–25

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-478304"></a>

## FExportHeader::Deserialize

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanCaptureProtocolStack/Public/ExportClient/Communication/ExportHeader.h, строка 27 · prototype

```
TProtocolResult<FExportHeader> FExportHeader::Deserialize(ITcpSocketReader & InReader)
```

[Разбор связанной реализации](symbols-0478.md#sym-477860)

<a id="sym-478305"></a>

## FExportHeader::Serialize

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanCaptureProtocolStack/Public/ExportClient/Communication/ExportHeader.h, строка 28 · prototype

```
TProtocolResult<void> FExportHeader::Serialize(const FExportHeader & InHeader,ITcpSocketWriter & InWriter)
```

[Разбор связанной реализации](symbols-0478.md#sym-477861)

<a id="sym-478306"></a>

## FExportHeader::GetVersion

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanCaptureProtocolStack/Public/ExportClient/Communication/ExportHeader.h, строка 30 · prototype

```
uint16 FExportHeader::GetVersion() const
```

[Разбор связанной реализации](symbols-0478.md#sym-477862)

<a id="sym-478307"></a>

## FExportHeader::GetTransactionId

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanCaptureProtocolStack/Public/ExportClient/Communication/ExportHeader.h, строка 31 · prototype

```
uint32 FExportHeader::GetTransactionId() const
```

[Разбор связанной реализации](symbols-0478.md#sym-477863)

<a id="sym-478308"></a>

## FExportTaskStopToken::FExportTaskStopToken

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanCaptureProtocolStack/Public/ExportClient/ExportClient.h, строка 16 · prototype

```
FExportTaskStopToken::FExportTaskStopToken()
```

[Разбор связанной реализации](symbols-0478.md#sym-477864)

<a id="sym-478309"></a>

## FExportTaskStopToken::Cancel

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanCaptureProtocolStack/Public/ExportClient/ExportClient.h, строка 18 · prototype

```
void FExportTaskStopToken::Cancel()
```

[Разбор связанной реализации](symbols-0478.md#sym-477865)

<a id="sym-478310"></a>

## FExportTaskStopToken::IsCanceled

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanCaptureProtocolStack/Public/ExportClient/ExportClient.h, строка 19 · prototype

```
bool FExportTaskStopToken::IsCanceled()
```

[Разбор связанной реализации](symbols-0478.md#sym-477866)

<a id="sym-478311"></a>

## FExportClient::FExportClient

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanCaptureProtocolStack/Public/ExportClient/ExportClient.h, строка 36 · prototype

```
UE_API FExportClient::FExportClient(FString InServerIp,const uint16 InExportPort)
```

[Разбор связанной реализации](symbols-0478.md#sym-477867)

<a id="sym-478312"></a>

## FExportClient::~FExportClient

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanCaptureProtocolStack/Public/ExportClient/ExportClient.h, строка 37 · prototype

```
UE_API FExportClient::~FExportClient()
```

[Разбор связанной реализации](symbols-0478.md#sym-477868)

<a id="sym-478313"></a>

## FExportClient::ExportTakeFiles

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanCaptureProtocolStack/Public/ExportClient/ExportClient.h, строка 39 · prototype

```
UE_API FTaskId FExportClient::ExportTakeFiles(FString InTakeName,FTakeFileArray InTakeFileArray,TUniquePtr<FBaseStream> InStream)
```

[Разбор связанной реализации](symbols-0478.md#sym-477869)

<a id="sym-478314"></a>

## FExportClient::ExportFiles

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanCaptureProtocolStack/Public/ExportClient/ExportClient.h, строка 40 · prototype

```
UE_API FTaskId FExportClient::ExportFiles(TMap<FString,FTakeFileArray> InTakesFilesMap,TUniquePtr<FBaseStream> InStream)
```

[Разбор связанной реализации](symbols-0478.md#sym-477870)

<a id="sym-478315"></a>

## FExportClient::AbortExport

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanCaptureProtocolStack/Public/ExportClient/ExportClient.h, строка 42 · prototype

```
UE_API void FExportClient::AbortExport(const FTaskId InTaskId)
```

[Разбор связанной реализации](symbols-0478.md#sym-477871)

<a id="sym-478316"></a>

## FExportClient::AbortAllExports

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanCaptureProtocolStack/Public/ExportClient/ExportClient.h, строка 43 · prototype

```
UE_API void FExportClient::AbortAllExports()
```

[Разбор связанной реализации](symbols-0478.md#sym-477872)

<a id="sym-478317"></a>

## FExportClient::StartExport

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanCaptureProtocolStack/Public/ExportClient/ExportClient.h, строка 47 · prototype

```
UE_API FTaskId FExportClient::StartExport(FExportTakeTask::FExportContexts InContexts,TUniquePtr<FBaseStream> InStream)
```

[Разбор связанной реализации](symbols-0478.md#sym-477873)

<a id="sym-478318"></a>

## FExportClient::OnTask

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanCaptureProtocolStack/Public/ExportClient/ExportClient.h, строка 49 · prototype

```
UE_API void FExportClient::OnTask(TUniquePtr<FExportTakeTask> InTask)
```

[Разбор связанной реализации](symbols-0478.md#sym-477876)

<a id="sym-478319"></a>

## FExportClient::OnExportTask

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanCaptureProtocolStack/Public/ExportClient/ExportClient.h, строка 50 · prototype

```
UE_API bool FExportClient::OnExportTask(TUniquePtr<FExportTakeTask> InTask)
```

[Разбор связанной реализации](symbols-0478.md#sym-477877)

<a id="sym-478320"></a>

## FExportClient::SendRequests

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanCaptureProtocolStack/Public/ExportClient/ExportClient.h, строка 52 · prototype

```
UE_API TProtocolResult<TMap<uint32,TPair<FString,FTakeFile>>> FExportClient::SendRequests(FExportTakeTask::FExportContexts InContexts)
```

[Разбор связанной реализации](symbols-0478.md#sym-477878)

<a id="sym-478321"></a>

## FExportClient::ReceiveResponses

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanCaptureProtocolStack/Public/ExportClient/ExportClient.h, строка 53 · prototype

```
UE_API TProtocolResult<void> FExportClient::ReceiveResponses(TMap<uint32,TPair<FString,FTakeFile>> InResponseMap,FBaseStream & InBaseStream)
```

[Разбор связанной реализации](symbols-0478.md#sym-477879)

<a id="sym-478322"></a>

## FExportClient::Start

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanCaptureProtocolStack/Public/ExportClient/ExportClient.h, строка 56 · prototype

```
UE_API TProtocolResult<void> FExportClient::Start()
```

[Разбор связанной реализации](symbols-0478.md#sym-477874)

<a id="sym-478323"></a>

## FExportClient::Stop

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanCaptureProtocolStack/Public/ExportClient/ExportClient.h, строка 57 · prototype

```
UE_API TProtocolResult<void> FExportClient::Stop()
```

[Разбор связанной реализации](symbols-0478.md#sym-477875)

<a id="sym-478324"></a>

## FExportTakeTask::FExportTakeTask

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanCaptureProtocolStack/Public/ExportClient/ExportWorker.h, строка 29 · prototype

```
FExportTakeTask::FExportTakeTask(FExportContexts InExportContexts,TUniquePtr<FBaseStream> InStream)
```

[Разбор связанной реализации](symbols-0478.md#sym-477880)

<a id="sym-478325"></a>

## FExportTaskExecutor::~FExportTaskExecutor

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanCaptureProtocolStack/Public/ExportClient/ExportWorker.h, строка 39 · prototype

```
FExportTaskExecutor::~FExportTaskExecutor()
```

Явное объявление · строки 39–39

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-478326"></a>

## FExportTaskExecutor::OnTask

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanCaptureProtocolStack/Public/ExportClient/ExportWorker.h, строка 41 · prototype

```
void FExportTaskExecutor::OnTask(TUniquePtr<FExportTakeTask> InTask)
```

Явное объявление · строки 41–41

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-478327"></a>

## FExportQueue::FExportQueue

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanCaptureProtocolStack/Public/ExportClient/ExportWorker.h, строка 49 · prototype

```
FExportQueue::FExportQueue()
```

[Разбор связанной реализации](symbols-0478.md#sym-477881)

<a id="sym-478328"></a>

## FExportQueue::~FExportQueue

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanCaptureProtocolStack/Public/ExportClient/ExportWorker.h, строка 50 · prototype

```
FExportQueue::~FExportQueue()
```

Явное объявление · строки 50–50

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-478329"></a>

## FExportQueue::Add

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanCaptureProtocolStack/Public/ExportClient/ExportWorker.h, строка 52 · prototype

```
TProtocolResult<void> FExportQueue::Add(const uint32 InTaskId,TUniquePtr<FExportTakeTask> InElement)
```

[Разбор связанной реализации](symbols-0478.md#sym-477882)

<a id="sym-478330"></a>

## FExportQueue::Pop

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanCaptureProtocolStack/Public/ExportClient/ExportWorker.h, строка 53 · prototype

```
TUniquePtr<FExportTakeTask> FExportQueue::Pop()
```

[Разбор связанной реализации](symbols-0478.md#sym-477883)

<a id="sym-478331"></a>

## FExportQueue::Remove

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanCaptureProtocolStack/Public/ExportClient/ExportWorker.h, строка 55 · prototype

```
TProtocolResult<TUniquePtr<FExportTakeTask>> FExportQueue::Remove(uint32 InTaskId)
```

[Разбор связанной реализации](symbols-0478.md#sym-477884)

<a id="sym-478332"></a>

## FExportQueue::IsEmpty

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanCaptureProtocolStack/Public/ExportClient/ExportWorker.h, строка 57 · prototype

```
bool FExportQueue::IsEmpty() const
```

[Разбор связанной реализации](symbols-0478.md#sym-477885)

<a id="sym-478333"></a>

## FExportQueue::GetAndEmpty

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanCaptureProtocolStack/Public/ExportClient/ExportWorker.h, строка 59 · prototype

```
TArray<TUniquePtr<FExportTakeTask>> FExportQueue::GetAndEmpty()
```

[Разбор связанной реализации](symbols-0478.md#sym-477886)

<a id="sym-478334"></a>

## FExportWorker::FExportWorker

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanCaptureProtocolStack/Public/ExportClient/ExportWorker.h, строка 72 · prototype

```
FExportWorker::FExportWorker(FExportTaskExecutor & InClient)
```

[Разбор связанной реализации](symbols-0478.md#sym-477887)

<a id="sym-478335"></a>

## FExportWorker::Add

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanCaptureProtocolStack/Public/ExportClient/ExportWorker.h, строка 75 · prototype

```
TProtocolResult<void> FExportWorker::Add(const uint32 InTaskId,TUniquePtr<FExportTakeTask> InElement)
```

[Разбор связанной реализации](symbols-0478.md#sym-477889)

<a id="sym-478336"></a>

## FExportWorker::Remove

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanCaptureProtocolStack/Public/ExportClient/ExportWorker.h, строка 76 · prototype

```
TProtocolResult<TUniquePtr<FExportTakeTask>> FExportWorker::Remove(uint32 InTaskId)
```

[Разбор связанной реализации](symbols-0478.md#sym-477890)

<a id="sym-478337"></a>

## FExportWorker::IsEmpty

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanCaptureProtocolStack/Public/ExportClient/ExportWorker.h, строка 78 · prototype

```
bool FExportWorker::IsEmpty() const
```

[Разбор связанной реализации](symbols-0478.md#sym-477891)

<a id="sym-478338"></a>

## FExportWorker::GetAndEmpty

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanCaptureProtocolStack/Public/ExportClient/ExportWorker.h, строка 80 · prototype

```
TArray<TUniquePtr<FExportTakeTask>> FExportWorker::GetAndEmpty()
```

[Разбор связанной реализации](symbols-0478.md#sym-477892)

<a id="sym-478339"></a>

## FExportWorker::Run

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanCaptureProtocolStack/Public/ExportClient/ExportWorker.h, строка 84 · prototype

```
uint32 FExportWorker::Run()
```

[Разбор связанной реализации](symbols-0478.md#sym-477893)

<a id="sym-478340"></a>

## FExportWorker::Stop

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanCaptureProtocolStack/Public/ExportClient/ExportWorker.h, строка 85 · prototype

```
void FExportWorker::Stop()
```

[Разбор связанной реализации](symbols-0478.md#sym-477894)

<a id="sym-478341"></a>

## FBaseStream::FBaseStream

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanCaptureProtocolStack/Public/ExportClient/ExportWorker.h, строка 100 · prototype

```
FBaseStream::FBaseStream()
```

Явное объявление · строки 100–100

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-478342"></a>

## FBaseStream::~FBaseStream

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanCaptureProtocolStack/Public/ExportClient/ExportWorker.h, строка 101 · prototype

```
FBaseStream::~FBaseStream()
```

Явное объявление · строки 101–101

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-478343"></a>

## FBaseStream::StartFile

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanCaptureProtocolStack/Public/ExportClient/ExportWorker.h, строка 103 · prototype

```
bool FBaseStream::StartFile(const FString & InTakeName,const FString & InFileName)
```

Явное объявление · строки 103–103

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-478344"></a>

## FBaseStream::ProcessData

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanCaptureProtocolStack/Public/ExportClient/ExportWorker.h, строка 104 · prototype

```
bool FBaseStream::ProcessData(const FString & InTakeName,const FString & InFileName,const TConstArrayView<uint8> & InData)
```

Явное объявление · строки 104–104

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-478345"></a>

## FBaseStream::FinishFile

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanCaptureProtocolStack/Public/ExportClient/ExportWorker.h, строка 105 · prototype

```
bool FBaseStream::FinishFile(const FString & InTakeName,const FString & InFileName,const TStaticArray<uint8,16> & InHash)
```

Явное объявление · строки 105–105

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-478346"></a>

## FBaseStream::Done

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanCaptureProtocolStack/Public/ExportClient/ExportWorker.h, строка 107 · prototype

```
void FBaseStream::Done(TProtocolResult<void> InResult)
```

Явное объявление · строки 107–107

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-478347"></a>

## FExportRequest::FExportRequest

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanCaptureProtocolStack/Public/ExportClient/Messages/ExportRequest.h, строка 11 · prototype

```
FExportRequest::FExportRequest()
```

Явное объявление · строки 11–11

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-478348"></a>

## FExportRequest::FExportRequest

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanCaptureProtocolStack/Public/ExportClient/Messages/ExportRequest.h, строка 12 · prototype

```
FExportRequest::FExportRequest(FString InTakeName,FString InFileName,uint64 InOffset)
```

[Разбор связанной реализации](symbols-0478.md#sym-477895)

<a id="sym-478349"></a>

## FExportRequest::FExportRequest

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanCaptureProtocolStack/Public/ExportClient/Messages/ExportRequest.h, строка 14 · prototype

```
FExportRequest::FExportRequest(const FExportRequest & InOther)
```

Явное объявление · строки 14–14

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-478350"></a>

## FExportRequest::FExportRequest

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanCaptureProtocolStack/Public/ExportClient/Messages/ExportRequest.h, строка 15 · prototype

```
FExportRequest::FExportRequest(FExportRequest && InOther)
```

Явное объявление · строки 15–15

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-478351"></a>

## FExportRequest::operator =

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanCaptureProtocolStack/Public/ExportClient/Messages/ExportRequest.h, строка 17 · prototype

```
FExportRequest & FExportRequest::operator =(const FExportRequest & InOther)
```

Явное объявление · строки 17–17

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-478352"></a>

## FExportRequest::operator =

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanCaptureProtocolStack/Public/ExportClient/Messages/ExportRequest.h, строка 18 · prototype

```
FExportRequest & FExportRequest::operator =(FExportRequest && InOther)
```

Явное объявление · строки 18–18

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-478353"></a>

## FExportRequest::Deserialize

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanCaptureProtocolStack/Public/ExportClient/Messages/ExportRequest.h, строка 20 · prototype

```
TProtocolResult<FExportRequest> FExportRequest::Deserialize(ITcpSocketReader & InReader)
```

[Разбор связанной реализации](symbols-0478.md#sym-477896)

<a id="sym-478354"></a>

## FExportRequest::Serialize

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanCaptureProtocolStack/Public/ExportClient/Messages/ExportRequest.h, строка 21 · prototype

```
TProtocolResult<void> FExportRequest::Serialize(const FExportRequest & InRequest,ITcpSocketWriter & InWriter)
```

[Разбор связанной реализации](symbols-0478.md#sym-477897)

<a id="sym-478355"></a>

## FExportRequest::GetTakeName

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanCaptureProtocolStack/Public/ExportClient/Messages/ExportRequest.h, строка 23 · prototype

```
const FString & FExportRequest::GetTakeName() const
```

[Разбор связанной реализации](symbols-0478.md#sym-477898)

<a id="sym-478356"></a>

## FExportRequest::GetFileName

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanCaptureProtocolStack/Public/ExportClient/Messages/ExportRequest.h, строка 24 · prototype

```
const FString & FExportRequest::GetFileName() const
```

[Разбор связанной реализации](symbols-0478.md#sym-477899)

<a id="sym-478357"></a>

## FExportRequest::GetOffset

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanCaptureProtocolStack/Public/ExportClient/Messages/ExportRequest.h, строка 25 · prototype

```
uint64 FExportRequest::GetOffset() const
```

[Разбор связанной реализации](symbols-0478.md#sym-477900)

<a id="sym-478358"></a>

## FExportResponse::FExportResponse

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanCaptureProtocolStack/Public/ExportClient/Messages/ExportResponse.h, строка 23 · prototype

```
FExportResponse::FExportResponse(EStatus InStatus,uint64 InLength)
```

[Разбор связанной реализации](symbols-0478.md#sym-477901)

<a id="sym-478359"></a>

## FExportResponse::FExportResponse

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanCaptureProtocolStack/Public/ExportClient/Messages/ExportResponse.h, строка 25 · prototype

```
FExportResponse::FExportResponse(const FExportResponse & InOther)
```

Явное объявление · строки 25–25

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-478360"></a>

## FExportResponse::FExportResponse

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanCaptureProtocolStack/Public/ExportClient/Messages/ExportResponse.h, строка 26 · prototype

```
FExportResponse::FExportResponse(FExportResponse && InOther)
```

Явное объявление · строки 26–26

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-478361"></a>

## FExportResponse::operator =

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanCaptureProtocolStack/Public/ExportClient/Messages/ExportResponse.h, строка 28 · prototype

```
FExportResponse & FExportResponse::operator =(const FExportResponse & InOther)
```

Явное объявление · строки 28–28

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-478362"></a>

## FExportResponse::operator =

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanCaptureProtocolStack/Public/ExportClient/Messages/ExportResponse.h, строка 29 · prototype

```
FExportResponse & FExportResponse::operator =(FExportResponse && InOther)
```

Явное объявление · строки 29–29

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-478363"></a>

## FExportResponse::Deserialize

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanCaptureProtocolStack/Public/ExportClient/Messages/ExportResponse.h, строка 31 · prototype

```
TProtocolResult<FExportResponse> FExportResponse::Deserialize(ITcpSocketReader & InReader)
```

[Разбор связанной реализации](symbols-0478.md#sym-477902)

<a id="sym-478364"></a>

## FExportResponse::DeserializeHash

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanCaptureProtocolStack/Public/ExportClient/Messages/ExportResponse.h, строка 32 · prototype

```
TProtocolResult<TStaticArray<uint8,16>> FExportResponse::DeserializeHash(ITcpSocketReader & InReader)
```

[Разбор связанной реализации](symbols-0478.md#sym-477903)

<a id="sym-478365"></a>

## FExportResponse::Serialize

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanCaptureProtocolStack/Public/ExportClient/Messages/ExportResponse.h, строка 34 · prototype

```
TProtocolResult<void> FExportResponse::Serialize(const FExportResponse & InResponse,ITcpSocketWriter & InWriter)
```

[Разбор связанной реализации](symbols-0478.md#sym-477904)

<a id="sym-478366"></a>

## FExportResponse::SerializeHash

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanCaptureProtocolStack/Public/ExportClient/Messages/ExportResponse.h, строка 35 · prototype

```
TProtocolResult<void> FExportResponse::SerializeHash(const TStaticArray<uint8,16> & InHash,ITcpSocketWriter & InWriter)
```

[Разбор связанной реализации](symbols-0478.md#sym-477905)

<a id="sym-478367"></a>

## FExportResponse::GetStatus

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanCaptureProtocolStack/Public/ExportClient/Messages/ExportResponse.h, строка 37 · prototype

```
EStatus FExportResponse::GetStatus() const
```

[Разбор связанной реализации](symbols-0478.md#sym-477906)

<a id="sym-478368"></a>

## FExportResponse::GetLength

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanCaptureProtocolStack/Public/ExportClient/Messages/ExportResponse.h, строка 38 · prototype

```
uint64 FExportResponse::GetLength() const
```

[Разбор связанной реализации](symbols-0478.md#sym-477907)

<a id="sym-478369"></a>

## FExportResponse::FExportResponse

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanCaptureProtocolStack/Public/ExportClient/Messages/ExportResponse.h, строка 42 · prototype

```
FExportResponse::FExportResponse()
```

Явное объявление · строки 42–42

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-478370"></a>

## FExportResponse::ToStatus

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanCaptureProtocolStack/Public/ExportClient/Messages/ExportResponse.h, строка 44 · prototype

```
EStatus FExportResponse::ToStatus(uint8 InStatus)
```

[Разбор связанной реализации](symbols-0478.md#sym-477908)

<a id="sym-478371"></a>

## FExportResponse::FromStatus

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanCaptureProtocolStack/Public/ExportClient/Messages/ExportResponse.h, строка 45 · prototype

```
uint8 FExportResponse::FromStatus(EStatus InStatus)
```

[Разбор связанной реализации](symbols-0478.md#sym-477909)

<a id="sym-478372"></a>

## DECLARE_LOG_CATEGORY_EXTERN

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanCaptureProtocolStack/Public/Utility/Definitions.h, строка 9 · prototype

```
DECLARE_LOG_CATEGORY_EXTERN(LogCPSControlMessenger,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-328)

<a id="sym-478373"></a>

## DECLARE_LOG_CATEGORY_EXTERN

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanCaptureProtocolStack/Public/Utility/Definitions.h, строка 10 · prototype

```
DECLARE_LOG_CATEGORY_EXTERN(LogCPSControlCommunication,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-328)

<a id="sym-478374"></a>

## DECLARE_LOG_CATEGORY_EXTERN

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanCaptureProtocolStack/Public/Utility/Definitions.h, строка 11 · prototype

```
DECLARE_LOG_CATEGORY_EXTERN(LogCPSDiscoveryMessenger,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-328)

<a id="sym-478375"></a>

## DECLARE_LOG_CATEGORY_EXTERN

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanCaptureProtocolStack/Public/Utility/Definitions.h, строка 12 · prototype

```
DECLARE_LOG_CATEGORY_EXTERN(LogCPSDiscoveryCommunication,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-328)

<a id="sym-478376"></a>

## DECLARE_LOG_CATEGORY_EXTERN

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanCaptureProtocolStack/Public/Utility/Definitions.h, строка 13 · prototype

```
DECLARE_LOG_CATEGORY_EXTERN(LogCPSExportHandler,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-328)

<a id="sym-478377"></a>

## FCaptureProtocolError::FCaptureProtocolError

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanCaptureProtocolStack/Public/Utility/Error.h, строка 19 · prototype

```
UE_API FCaptureProtocolError::FCaptureProtocolError()
```

[Разбор связанной реализации](symbols-0479.md#sym-478008)

Комментарий исходника

```
We can't deprecate the type itself without encountering seemingly impossible to suppress warnings, so we
deprecate the constructors to at least provide some degree of warning
```

<a id="sym-478378"></a>

## FCaptureProtocolError::FCaptureProtocolError

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanCaptureProtocolStack/Public/Utility/Error.h, строка 22 · prototype

```
UE_API FCaptureProtocolError::FCaptureProtocolError(FString InMessage,int32 InCode=0)
```

[Разбор связанной реализации](symbols-0479.md#sym-478009)

<a id="sym-478379"></a>

## FCaptureProtocolError::GetMessage

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanCaptureProtocolStack/Public/Utility/Error.h, строка 24 · prototype

```
UE_API const FString & FCaptureProtocolError::GetMessage() const
```

[Разбор связанной реализации](symbols-0479.md#sym-478010)

<a id="sym-478380"></a>

## FCaptureProtocolError::GetCode

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanCaptureProtocolStack/Public/Utility/Error.h, строка 25 · prototype

```
UE_API int32 FCaptureProtocolError::GetCode() const
```

[Разбор связанной реализации](symbols-0479.md#sym-478011)

<a id="sym-478381"></a>

## TQueueRunner::DECLARE_DELEGATE_OneParam

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanCaptureProtocolStack/Public/Utility/QueueRunner.h, строка 18 · function

```
TQueueRunner::DECLARE_DELEGATE_OneParam(FOnProcess,T InElem)
```

Границы Ctags · строки 18–28

```
24 Записывает в Event значение FGenericPlatformProcess::GetSynchEventFromPool(false)
25 Вызывает check(Event)
27 Вызывает Thread.Reset(FRunnableThread::Create(this, TEXT("Queue Runner"), 128 * 1024, TPri_Normal, FPlatformAffinity::GetPoolThreadMask()))
```

<a id="sym-478382"></a>

## TQueueRunner::~TQueueRunner

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanCaptureProtocolStack/Public/Utility/QueueRunner.h, строка 30 · function

```
TQueueRunner::~TQueueRunner()
```

AST · строки 30–35

```
32 Вызывает Thread->Kill(true)
34 Вызывает FGenericPlatformProcess::ReturnSynchEventToPool(Event)
```

<a id="sym-478383"></a>

## TQueueRunner::Add

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanCaptureProtocolStack/Public/Utility/QueueRunner.h, строка 37 · function

```
void TQueueRunner::Add(T InElement)
```

AST · строки 37–45

```
40 Объявляет — FScopeLock lock(&Mutex);
41 Вызывает Queue.Enqueue(MoveTemp(InElement))
44 Вызывает Event->Trigger()
```

<a id="sym-478384"></a>

## TQueueRunner::Run

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanCaptureProtocolStack/Public/Utility/QueueRunner.h, строка 49 · function

```
uint32 TQueueRunner::Run()
```

AST · строки 49–72

```
51 Объявляет — T Elem;
53 Цикл с условием — while (bRunning.load())
55   Вызывает Event->Wait()
57   Цикл — for (;;)
60     Объявляет — FScopeLock Lock(&Mutex);
61     Если (!Queue.Dequeue(Elem))
63       Выходит из ближайшего цикла или switch — break;
67     Вызывает OnProcess.ExecuteIfBound(MoveTemp(Elem))
71 Возвращает 0
```

<a id="sym-478385"></a>

## TQueueRunner::Stop

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanCaptureProtocolStack/Public/Utility/QueueRunner.h, строка 74 · function

```
void TQueueRunner::Stop()
```

AST · строки 74–79

```
76 Вызывает bRunning.store(false)
78 Вызывает Event->Trigger()
```

<a id="sym-478386"></a>

## UAssetDefinition_MetaHumanCaptureSource::GetAssetDisplayName

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanCaptureSource/Private/AssetDefinitions/AssetDefinition_MetaHumanCaptureSource.cpp, строка 9 · function

```
FText UAssetDefinition_MetaHumanCaptureSource::GetAssetDisplayName() const
```

Возвращает результат NSLOCTEXT с аргументами "MetaHuman", "MetaHumanCaptureSourceAssetName", "Capture Source". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 9–12

```
11 Возвращает NSLOCTEXT("MetaHuman", "MetaHumanCaptureSourceAssetName", "Capture Source")
```

<a id="sym-478387"></a>

## UAssetDefinition_MetaHumanCaptureSource::GetAssetColor

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanCaptureSource/Private/AssetDefinitions/AssetDefinition_MetaHumanCaptureSource.cpp, строка 14 · function

```
FLinearColor UAssetDefinition_MetaHumanCaptureSource::GetAssetColor() const
```

AST · строки 14–17

```
16 Возвращает FColor::Yellow
```

<a id="sym-478388"></a>

## UAssetDefinition_MetaHumanCaptureSource::GetAssetClass

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanCaptureSource/Private/AssetDefinitions/AssetDefinition_MetaHumanCaptureSource.cpp, строка 19 · function

```
TSoftClassPtr<UObject> UAssetDefinition_MetaHumanCaptureSource::GetAssetClass() const
```

AST с фрагментами · строки 19–24

```
21 Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS return UMetaHumanCaptureSource::StaticClass();
23 Операция — PRAGMA_ENABLE_DEPRECATION_WARNINGS
```

<a id="sym-478389"></a>

## UAssetDefinition_MetaHumanCaptureSource::GetAssetCategories

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanCaptureSource/Private/AssetDefinitions/AssetDefinition_MetaHumanCaptureSource.cpp, строка 26 · function

```
TConstArrayView<FAssetCategoryPath> UAssetDefinition_MetaHumanCaptureSource::GetAssetCategories() const
```

AST · строки 26–29

```
28 Возвращает FModuleManager::GetModuleChecked<IMetaHumanCoreEditorModule>(TEXT("MetaHumanCoreEditor")).GetMetaHumanAssetCategoryPath()
```

<a id="sym-478390"></a>

## UAssetDefinition_MetaHumanCaptureSource::GetAssetDisplayName

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanCaptureSource/Private/AssetDefinitions/AssetDefinition_MetaHumanCaptureSource.h, строка 18 · prototype

```
FText UAssetDefinition_MetaHumanCaptureSource::GetAssetDisplayName() const
```

[Разбор связанной реализации](symbols-0479.md#sym-478386)

Комментарий исходника

```
~Begin UAssetDefinitionDefault interface
```

<a id="sym-478391"></a>

## UAssetDefinition_MetaHumanCaptureSource::GetAssetColor

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanCaptureSource/Private/AssetDefinitions/AssetDefinition_MetaHumanCaptureSource.h, строка 19 · prototype

```
FLinearColor UAssetDefinition_MetaHumanCaptureSource::GetAssetColor() const
```

[Разбор связанной реализации](symbols-0479.md#sym-478387)

<a id="sym-478392"></a>

## UAssetDefinition_MetaHumanCaptureSource::GetAssetClass

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanCaptureSource/Private/AssetDefinitions/AssetDefinition_MetaHumanCaptureSource.h, строка 20 · prototype

```
TSoftClassPtr<UObject> UAssetDefinition_MetaHumanCaptureSource::GetAssetClass() const
```

[Разбор связанной реализации](symbols-0479.md#sym-478388)

<a id="sym-478393"></a>

## UAssetDefinition_MetaHumanCaptureSource::GetAssetCategories

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanCaptureSource/Private/AssetDefinitions/AssetDefinition_MetaHumanCaptureSource.h, строка 21 · prototype

```
TConstArrayView<FAssetCategoryPath> UAssetDefinition_MetaHumanCaptureSource::GetAssetCategories() const
```

[Разбор связанной реализации](symbols-0479.md#sym-478389)

<a id="sym-478394"></a>

## FCubicCameraSystemIngest::FCubicCameraSystemIngest

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanCaptureSource/Private/FootageIngest/CubicCameraSystemIngest.cpp, строка 20 · function

```
PRAGMA_DISABLE_DEPRECATION_WARNINGS FCubicCameraSystemIngest::FCubicCameraSystemIngest(const FString & InInputDirectory,bool bInShouldCompressDepthFiles,bool bInCopyImagesToProject,EMetaHumanCaptureDepthPrecisionType InDepthPrecision,EMetaHumanCaptureDepthResolutionType InDepthResolution)
```

AST · строки 20–31

```
25 Инициализирует — : FFileFootageIngest(InInputDirectory) , bShouldCompressDepthFiles(bInShouldCompressDepthFiles) , bCopyImagesToProject(bInCopyImagesToProject) , DepthPrecision(InDepthPrecision) , DepthResolution(InDepthResolution)
30 Пустое тело функции.
```

<a id="sym-478395"></a>

## FCubicCameraSystemIngest::~FCubicCameraSystemIngest

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanCaptureSource/Private/FootageIngest/CubicCameraSystemIngest.cpp, строка 33 · prototype

```
FCubicCameraSystemIngest::~FCubicCameraSystemIngest()
```

Явное объявление · строки 33–33

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-478396"></a>

## FCubicCameraSystemIngest::RefreshTakeListAsync

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanCaptureSource/Private/FootageIngest/CubicCameraSystemIngest.cpp, строка 35 · function

```
void FCubicCameraSystemIngest::RefreshTakeListAsync(TCallback<void> InCallback)
```

AST · строки 35–41

```
37 Вызывает Cameras.Empty()
38 Вызывает TakeInfos.Empty()
40 Вызывает FFileFootageIngest::RefreshTakeListAsync(MoveTemp(InCallback))
```

<a id="sym-478397"></a>

## FCubicCameraSystemIngest::CheckResolutions

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanCaptureSource/Private/FootageIngest/CubicCameraSystemIngest.cpp, строка 43 · function

```
bool FCubicCameraSystemIngest::CheckResolutions(const FMetaHumanTakeInfo & InTakeInfo,const FCameraCalibration & InCalibrationInfo) const
```

AST · строки 43–47

```
45 Объявляет — FIntPoint CalibrationResolution(InCalibrationInfo.ImageSize.X, InCalibrationInfo.ImageSize.Y);
46 Возвращает InTakeInfo.Resolution == CalibrationResolution
```

<a id="sym-478398"></a>

## FCubicCameraSystemIngest::ReadTake

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanCaptureSource/Private/FootageIngest/CubicCameraSystemIngest.cpp, строка 49 · function

```
FMetaHumanTakeInfo FCubicCameraSystemIngest::ReadTake(const FString & InFilePath,const FStopToken & InStopToken,const TakeId InNewTakeId)
```

AST · строки 49–101

```
51 Объявляет — TOptional<FCubicTakeInfo> CubicTakeInfo = FCubicCameraSystemTakeParser::ParseTakeMetadataFile(InFilePath, InStopToken);
53 Если (!CubicTakeInfo)
57   Объявляет — FMetaHumanTakeInfo MetaHumanTakeInfo;
58   Записывает в MetaHumanTakeInfo.Id значение InNewTakeId
61   Записывает в MetaHumanTakeInfo.Name значение LOCTEXT("TakeNameUnknown", "Unknown").ToString()
63   Объявляет — FText Message = FText::Format(LOCTEXT("TakeMetadataReadFailed", "Failed to load metadata (check format): {0}"), FText::FromString(InFilePath));
66   Вызывает UE_LOGF(LogMetaHumanCaptureSource, Warning, "%ls", *Message.ToString())
67   Вызывает MetaHumanTakeInfo.Issues.Emplace(MoveTemp(Message))
69   Возвращает MetaHumanTakeInfo
72 Объявляет — FString OutputFolderName = FPaths::GetPathLeaf(FPaths::GetPath(InFilePath));
73 Объявляет — FMetaHumanTakeInfo MetaHumanTakeInfo;
74 Объявляет — TMap<FString, FCubicCameraInfo> TakeCameras;
76 Вызывает FCubicCameraSystemTakeParser::CubicToMetaHumanTakeInfo( InFilePath, MoveTemp(OutputFolderName), *CubicTakeInfo, InStopToken, InNewTakeId, CameraCount, Type, MetaHumanTakeInfo, TakeCameras )
88 Объявляет — TOptional<FText> Result = FFootageIngest::TakeDurationExceedsLimit(static_cast<float>(MetaHumanTakeInfo.NumFrames) / MetaHumanTakeInfo.FrameRate);
90 Если (Result.IsSet())
92   Вызывает MetaHumanTakeInfo.Issues.Emplace(Result.GetValue())
94   Вызывает UE_LOGF(LogMetaHumanCaptureSource, Warning, "The maximum audio duration can be increased by setting the \"au.SoundWaveImportLengthLimitInSeconds\" CVar.")
97 Вызывает Cameras.Emplace(MetaHumanTakeInfo.Id, MoveTemp(TakeCameras))
98 Вызывает TakeInfos.Emplace(MetaHumanTakeInfo.Id, MoveTemp(CubicTakeInfo.GetValue()))
100 Возвращает MetaHumanTakeInfo
```

<a id="sym-478399"></a>

## FCubicCameraSystemIngest::CreateAssets

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanCaptureSource/Private/FootageIngest/CubicCameraSystemIngest.cpp, строка 103 · function

```
TResult<void,FMetaHumanCaptureError> FCubicCameraSystemIngest::CreateAssets(const FMetaHumanTakeInfo & InTakeInfo,const FStopToken & InStopToken,FCreateAssetsData & OutCreateAssetsData)
```

AST · строки 103–140

```
105 Записывает в OutCreateAssetsData.TakeId значение InTakeInfo.Id
106 Записывает в OutCreateAssetsData.PackagePath значение TargetIngestBasePackagePath / InTakeInfo.OutputDirectory
108 Объявляет — TMap<FString, FCubicCameraInfo> TakeCameras = Cameras[InTakeInfo.Id];
109 Объявляет — const FCubicTakeInfo TakeInfo = TakeInfos[InTakeInfo.Id];
111 Если (!CheckResolutions(InTakeInfo, TakeCameras.CreateIterator()->Value.Calibration))
113   Объявляет — FText Message = LOCTEXT("IngestError_ResolutionValidationFailed", "Calibration and Image resolution differ");
114   Возвращает FMetaHumanCaptureError(EMetaHumanCaptureError::InvalidArguments, Message.ToString())
117 Вызывает Pipeline.Reset()
119 Объявляет — TResult<FCubicCameraSystemIngest::FCameraContextMap, FMetaHumanCaptureError> CameraContextMapResult = PrepareCameraContext(InTakeInfo.Id, TakeInfo.CameraMap);
120 Если (CameraContextMapResult.IsError())
122   Возвращает CameraContextMapResult.ClaimError()
125 Объявляет — FCubicCameraSystemIngest::FCameraContextMap CameraContextMap = CameraContextMapResult.ClaimResult();
126 Объявляет — FCameraCalibration DepthCameraCalibration;
127 Объявляет — TResult<void, FMetaHumanCaptureError> IngestResult = IngestFiles(InStopToken, InTakeInfo, TakeInfo, CameraContextMap, TakeCameras, DepthCameraCalibration);
129 Если (!IngestResult.IsError() || IngestResult.GetError().GetCode() == EMetaHumanCaptureError::Warning)
131   Записывает в IngestResult значение PrepareAssetsForCreation(InTakeInfo, TakeInfo, TakeCameras, CameraContextMap, DepthCameraCalibration, OutCreateAssetsData)
134 Если (IngestResult.IsError())
136   Возвращает IngestResult.ClaimError()
139 Возвращает ResultOk
```

<a id="sym-478400"></a>

## FCubicCameraSystemIngest::PrepareCameraContext

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanCaptureSource/Private/FootageIngest/CubicCameraSystemIngest.cpp, строка 142 · function

```
TResult<FCubicCameraSystemIngest::FCameraContextMap,FMetaHumanCaptureError> FCubicCameraSystemIngest::PrepareCameraContext(const int32 InTakeIndex,const FCubicTakeInfo::FCameraMap & InCubicCamerasInfo) const
```

AST · строки 142–223

```
145 Объявляет — FCubicCameraSystemIngest::FCameraContextMap CameraContextMap;
146 Вызывает CameraContextMap.Reserve(InCubicCamerasInfo.Num())
148 Объявляет — FFrameNumber MaxStartFrameNumber(-1);
149 Объявляет — FFrameNumber MinEndFrameNumber(MAX_int32);
150 Объявляет — FString MaxFrameNumberCameraName;
151 Объявляет — FString MinFrameNumberCameraName;
152 Перебор — for (const TPair<FString, FCubicTakeInfo::FCamera>& CameraInfo : InCubicCamerasInfo)
154   Вызывает CameraContextMap.Emplace(CameraInfo.Key)
155   Записывает в CameraContextMap[CameraInfo.Key].Timecode значение ParseTimecode(CameraInfo.Value.StartTimecode)
156   Записывает в CameraContextMap[CameraInfo.Key].FrameRate значение ConvertFrameRate(CameraInfo.Value.FrameRate)
157   Записывает в CameraContextMap[CameraInfo.Key].FrameCount значение (CameraInfo.Value.FrameRange.Value - CameraInfo.Value.FrameRange.Key) + 1
159   Объявляет — bool Result = PrepareImageSequenceFilePath(CameraInfo.Value.FramesPath, CameraContextMap[CameraInfo.Key].FrameCount, CameraContextMap[CameraInfo.Key].FramesPath, CameraContextMap[CameraInfo.Key].FirstFrameIndex);
163   Если (!Result)
165     Объявляет — FText Message = FText::Format(LOCTEXT("IngestFailed_InvalidImageFiles", "Number of frames in {0} doesn't match the information in `take.json`"), FText::FromString(CameraInfo.Value.FramesPath));
166     Объявляет — FMetaHumanCaptureError Error(EMetaHumanCaptureError::InternalError, Message.ToString());
167     Возвращает Error
170   Записывает в CameraContextMap[CameraInfo.Key].FrameOffset значение CameraContextMap[CameraInfo.Key].FirstFrameIndex
172   Объявляет — const FTimecode& CurrentTimecode = CameraContextMap[CameraInfo.Key].Timecode;
174   Объявляет — FFrameNumber CurrentStartFrameNumber = CurrentTimecode.ToFrameNumber(CameraContextMap[CameraInfo.Key].FrameRate);
175   Если (MaxStartFrameNumber < CurrentStartFrameNumber)
177     Записывает в MaxStartFrameNumber значение CurrentStartFrameNumber
178     Записывает в MaxFrameNumberCameraName значение CameraInfo.Key
181   Объявляет — FFrameNumber CurrentEndFrameNumber = CurrentStartFrameNumber + CameraContextMap[CameraInfo.Key].FrameCount;
182   Если (MinEndFrameNumber > CurrentEndFrameNumber)
184     Записывает в MinEndFrameNumber значение CurrentEndFrameNumber
185     Записывает в MinFrameNumberCameraName значение CameraInfo.Key
189 Перебор — for (TPair<FString, FCameraContext>& CameraContext : CameraContextMap)
191   Объявляет — FFrameNumber CurrentStartFrameNumber = CameraContext.Value.Timecode.ToFrameNumber(CameraContext.Value.FrameRate);
192   Объявляет — FFrameNumber CurrentEndFrameNumber = CurrentStartFrameNumber + CameraContext.Value.FrameCount;
194   Если (CameraContext.Key != MaxFrameNumberCameraName)
196     Если (MaxStartFrameNumber != CurrentStartFrameNumber)
198       Объявляет — int32 Offset = (MaxStartFrameNumber - CurrentStartFrameNumber).Value;
199       Вызывает UE_LOGF(LogMetaHumanCaptureSource, Warning, "Mismatch detected: Start timecode in \"%ls\"(%ls) differs from start timecode in \"%ls\"(%ls).", *CameraContext.Key, *CameraContext.Value.Timecode.ToString(), *MaxFrameNumberCameraName, *CameraContextMap[MaxFrameNumberCameraName].Timecode.ToString())
203       Записывает в CameraContext.Value.FrameOffset значение CameraContext.Value.FirstFrameIndex + Offset
205       Записывает в CameraContext.Value.Timecode значение CameraContextMap[MaxFrameNumberCameraName].Timecode
209   Если (CameraContext.Key != MinFrameNumberCameraName)
211     Если (MinEndFrameNumber < CurrentEndFrameNumber)
213       Объявляет — uint32 DiffFromEnd = (CurrentEndFrameNumber - MinEndFrameNumber).Value;
214       Вызывает UE_LOGF(LogMetaHumanCaptureSource, Warning, "Mismatch detected: %d trailing frames in \"%ls\" do not have corresponding frames in \"%ls\". They will be ignored.", DiffFromEnd, *CameraContext.Key, *MinFrameNumberCameraName)
220 Вызывает UE_LOGF(LogMetaHumanCaptureSource, Display, "Number of frames that will be used for depth reconstruction %d", (MinEndFrameNumber - MaxStartFrameNumber).Value)
222 Возвращает CameraContextMap
```

<a id="sym-478401"></a>

## FCubicCameraSystemIngest::PrepareImageSequenceFilePath

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanCaptureSource/Private/FootageIngest/CubicCameraSystemIngest.cpp, строка 225 · function

```
bool FCubicCameraSystemIngest::PrepareImageSequenceFilePath(const FString & InOriginalFramesPath,const uint32 InFrameCount,FString & OutFilePath,int32 & OutOffset) const
```

AST · строки 225–244

```
227 Объявляет — int32 FirstFrameNumber = 0;
228 Объявляет — int32 FrameCount = 0;
229 Объявляет — FString FrameFilePath;
230 Если (!FTrackingPathUtils::GetTrackingFilePathAndInfo(InOriginalFramesPath, FrameFilePath, FirstFrameNumber, FrameCount))
232   Возвращает false
235 Если ((int32)InFrameCount != FrameCount)
237   Возвращает false
240 Записывает в OutFilePath значение FrameFilePath
241 Записывает в OutOffset значение FirstFrameNumber
243 Возвращает true
```

<a id="sym-478402"></a>

## FCubicCameraSystemIngest::PrepareAssetsForCreation

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanCaptureSource/Private/FootageIngest/CubicCameraSystemIngest.cpp, строка 246 · function

```
TResult<void,FMetaHumanCaptureError> FCubicCameraSystemIngest::PrepareAssetsForCreation(const FMetaHumanTakeInfo & InTakeInfo,const FCubicTakeInfo & InCubicTakeInfo,const TMap<FString,FCubicCameraInfo> & InTakeCameras,const FCameraContextMap & InTakeCameraContextMap,const FCameraCalibration & InDepthCameraCalibration,FCreateAssetsData & OutCreateAssetsData) const
```

AST · строки 246–360

```
253 Объявляет — const FString BasePath = TargetIngestBaseDirectory / InTakeInfo.OutputDirectory;
254 Перебор — for (const TPair<FString, FCubicCameraInfo>& Elem : InTakeCameras)
256   Объявляет — FCreateAssetsData::FViewData ImageView;
257   Объявляет — FCreateAssetsData::FImageSequenceData ImageSequence;
258   Записывает в ImageSequence.FrameRate значение InTakeInfo.FrameRate
260   Записывает в ImageSequence.Name значение FString::Format(TEXT("{0}_{1}_ImageSequence"), { InTakeInfo.Name, Elem.Key })
262   Объявляет — FString FramesPath = BasePath / Elem.Key;
267   Записывает в ImageSequence.SequenceDirectory значение bCopyImagesToProject ? MoveTemp(FramesPath) : InCubicTakeInfo.CameraMap[Elem.Key].FramesPath
268   Записывает в ImageView.Video значение ImageSequence
270   Если (InCubicTakeInfo.CameraMap[Elem.Key].StartTimecode.IsEmpty())
272     Записывает в ImageView.Video.bTimecodePresent значение false
273     Записывает в ImageView.Video.Timecode значение FTimecode(0, 0, 0, 0, false)
274     Записывает в ImageView.Video.TimecodeRate значение FFrameRate(60, 1)
276   Иначе
278     Записывает в ImageView.Video.bTimecodePresent значение true
279     Записывает в ImageView.Video.Timecode значение bCopyImagesToProject ? InTakeCameraContextMap[Elem.Key].Timecode : ParseTimecode(InCubicTakeInfo.CameraMap[Elem.Key].StartTimecode)
280     Записывает в ImageView.Video.TimecodeRate значение InTakeCameraContextMap[Elem.Key].FrameRate
283   Перебор — for (const FFrameRange& FrameRange : InCubicTakeInfo.CameraMap[Elem.Key].CaptureExcludedFrames)
285     Если (!OutCreateAssetsData.CaptureExcludedFrames.Contains(FrameRange))
287       Вызывает OutCreateAssetsData.CaptureExcludedFrames.Add(FrameRange)
291   Вызывает OutCreateAssetsData.Views.Add(MoveTemp(ImageView))
294 Объявляет — FString DepthDirectory = BasePath / TEXT("Depth");
296 Объявляет — FCreateAssetsData::FViewData DepthViewData;
297 Объявляет — FCreateAssetsData::FImageSequenceData DepthSequence;
298 Записывает в DepthSequence.Name значение FString::Format(TEXT("{0}_DepthSequence"), { InTakeInfo.Name })
299 Записывает в DepthSequence.SequenceDirectory значение MoveTemp(DepthDirectory)
300 Записывает в DepthSequence.bTimecodePresent значение OutCreateAssetsData.Views[0].Video.bTimecodePresent
303 Записывает в DepthSequence.Timecode значение InTakeCameraContextMap.CreateConstIterator()->Value.Timecode
304 Записывает в DepthSequence.TimecodeRate значение OutCreateAssetsData.Views[0].Video.TimecodeRate
305 Записывает в DepthSequence.FrameRate значение OutCreateAssetsData.Views[0].Video.FrameRate
306 Записывает в DepthViewData.Depth значение DepthSequence
309 Цикл — for (int32 Index = 0; Index < OutCreateAssetsData.Views.Num(); ++Index)
311   Записывает в OutCreateAssetsData.Views[Index].Depth значение DepthSequence
315 Перебор — for (const FCubicTakeInfo::FAudio& Audio : InCubicTakeInfo.AudioArray)
317   Если (IFileManager::Get().FileExists(*Audio.StreamPath))
319     Объявляет — FCreateAssetsData::FAudioData AudioAsset;
320     Записывает в AudioAsset.Name значение FPaths::GetBaseFilename(Audio.StreamPath)
321     Записывает в AudioAsset.WAVFile значение Audio.StreamPath
323     Если (!Audio.StartTimecode.IsEmpty())
325       Записывает в AudioAsset.Timecode значение ParseTimecode(Audio.StartTimecode)
328     Если (Audio.TimecodeRate > 0.0f)
330       Записывает в AudioAsset.TimecodeRate значение ConvertFrameRate(Audio.TimecodeRate)
333     Вызывает OutCreateAssetsData.AudioClips.Add(AudioAsset)
335   Иначе
337     Объявляет — FString AudioPath = Audio.StreamPath;
338     Вызывает FPaths::NormalizeDirectoryName(AudioPath)
340     Объявляет — FText Message = FText::Format(LOCTEXT("IngestError_AudioFileSpecifiedNotFound", "Specified audio file {0} doesn't exist for take {1}."), FText::FromString(AudioPath), FText::FromString(InTakeInfo.Name));
345     Возвращает FMetaHumanCaptureError(EMetaHumanCaptureError::InternalError, Message.ToString())
350 Записывает в OutCreateAssetsData.Calibration.Name значение FString::Format(TEXT("{0}_Calibration"), { InTakeInfo.Name })
352 Перебор — for (const TPair<FString, FCubicCameraInfo>& Elem : InTakeCameras)
354   Вызывает OutCreateAssetsData.Calibration.CalibrationData.Add(Elem.Value.Calibration)
357 Вызывает OutCreateAssetsData.Calibration.CalibrationData.Add(InDepthCameraCalibration)
359 Возвращает ResultOk
```

<a id="sym-478403"></a>

## FCubicCameraSystemIngest::FCubicCameraSystemIngest

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanCaptureSource/Private/FootageIngest/CubicCameraSystemIngest.h, строка 17 · prototype

```
FCubicCameraSystemIngest::FCubicCameraSystemIngest(const FString & InInputDirectory,bool bInShouldCompressDepthFiles,bool bInCopyImagesToProject,EMetaHumanCaptureDepthPrecisionType InDepthPrecision,EMetaHumanCaptureDepthResolutionType InDepthResolution)
```

Вхождение вызова · строки 17–21

```
17 В теле другой функции вызывается FCubicCameraSystemIngest(const FString& InInputDirectory, bool bInShouldCompressDepthFiles, bool bInCopyImagesToProject, EMetaHumanCaptureDepthPrecisionType InDepthPrecision, EMetaHumanCaptureDepthResolutionType InDepthResolution). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-478404"></a>

## FCubicCameraSystemIngest::~FCubicCameraSystemIngest

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanCaptureSource/Private/FootageIngest/CubicCameraSystemIngest.h, строка 23 · prototype

```
FCubicCameraSystemIngest::~FCubicCameraSystemIngest()
```

[Разбор связанной реализации](symbols-0479.md#sym-478395)

<a id="sym-478405"></a>

## FCubicCameraSystemIngest::RefreshTakeListAsync

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanCaptureSource/Private/FootageIngest/CubicCameraSystemIngest.h, строка 25 · prototype

```
void FCubicCameraSystemIngest::RefreshTakeListAsync(TCallback<void> InCallback)
```

[Разбор связанной реализации](symbols-0479.md#sym-478396)

<a id="sym-478406"></a>

## FCubicCameraSystemIngest::ReadTake

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanCaptureSource/Private/FootageIngest/CubicCameraSystemIngest.h, строка 28 · prototype

```
FMetaHumanTakeInfo FCubicCameraSystemIngest::ReadTake(const FString & InFilePath,const FStopToken & InStopToken,TakeId InNewTakeId)
```

[Разбор связанной реализации](symbols-0479.md#sym-478398)

Комментарий исходника

```
~ FFileFootageIngest interface
```

<a id="sym-478407"></a>

## FCubicCameraSystemIngest::CreateAssets

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanCaptureSource/Private/FootageIngest/CubicCameraSystemIngest.h, строка 29 · prototype

```
TResult<void,FMetaHumanCaptureError> FCubicCameraSystemIngest::CreateAssets(const FMetaHumanTakeInfo & InTakeInfo,const FStopToken & InStopToken,FCreateAssetsData & OutCreateAssetsData)
```

[Разбор связанной реализации](symbols-0479.md#sym-478399)

<a id="sym-478408"></a>

## FCubicCameraSystemIngest::CheckResolutions

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanCaptureSource/Private/FootageIngest/CubicCameraSystemIngest.h, строка 56 · prototype

```
bool FCubicCameraSystemIngest::CheckResolutions(const FMetaHumanTakeInfo & InTakeInfo,const FCameraCalibration & InCalibrationInfo) const
```

[Разбор связанной реализации](symbols-0479.md#sym-478397)

<a id="sym-478409"></a>

## FCubicCameraSystemIngest::PrepareCameraContext

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanCaptureSource/Private/FootageIngest/CubicCameraSystemIngest.h, строка 58 · prototype

```
TResult<FCubicCameraSystemIngest::FCameraContextMap,FMetaHumanCaptureError> FCubicCameraSystemIngest::PrepareCameraContext(const int32 InTakeIndex,const FCubicTakeInfo::FCameraMap & InCubicCamerasInfo) const
```

[Разбор связанной реализации](symbols-0479.md#sym-478400)

<a id="sym-478410"></a>

## FCubicCameraSystemIngest::PrepareImageSequenceFilePath

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanCaptureSource/Private/FootageIngest/CubicCameraSystemIngest.h, строка 61 · prototype

```
bool FCubicCameraSystemIngest::PrepareImageSequenceFilePath(const FString & InOriginalFramesPath,const uint32 InFrameCount,FString & OutFilePath,int32 & OutOffset) const
```

[Разбор связанной реализации](symbols-0479.md#sym-478401)

<a id="sym-478411"></a>

## FCubicCameraSystemIngest::PrepareAssetsForCreation

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanCaptureSource/Private/FootageIngest/CubicCameraSystemIngest.h, строка 66 · prototype

```
TResult<void,FMetaHumanCaptureError> FCubicCameraSystemIngest::PrepareAssetsForCreation(const FMetaHumanTakeInfo & InTakeInfo,const FCubicTakeInfo & InCubicTakeInfo,const TMap<FString,FCubicCameraInfo> & InTakeCameras,const FCameraContextMap & InTakeCameraContextMap,const FCameraCalibration & InDepthCameraCalibration,FCreateAssetsData & OutCreateAssetsData) const
```

[Разбор связанной реализации](symbols-0479.md#sym-478402)

<a id="sym-478412"></a>

## FCubicCameraSystemIngest::IngestFiles

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanCaptureSource/Private/FootageIngest/CubicCameraSystemIngest.h, строка 74 · prototype

```
TResult<void,FMetaHumanCaptureError> FCubicCameraSystemIngest::IngestFiles(const FStopToken & InStopToken,const FMetaHumanTakeInfo & InTakeInfo,const FCubicTakeInfo & InCubicTakeInfo,const FCameraContextMap & InCameraContextMap,const TMap<FString,FCubicCameraInfo> & InTakeCameras,FCameraCalibration & OutDepthCameraCalibration)
```

Явное объявление · строки 74–74

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-478413"></a>

## ConvertPathToAbsolute

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanCaptureSource/Private/FootageIngest/CubicCameraSystemTakeMetadata.cpp, строка 27 · function

```
PRAGMA_DISABLE_DEPRECATION_WARNINGS FString ConvertPathToAbsolute(const FString & InBasePath,const FString & InPath)
```

AST · строки 27–37

```
30 Если (FPaths::IsRelative(InPath))
32   Объявляет — const FString Directory = FPaths::GetPath(InBasePath);
33   Возвращает FPaths::Combine(Directory, InPath)
36 Возвращает InPath
```

<a id="sym-478414"></a>

## WrapLogMessage

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanCaptureSource/Private/FootageIngest/CubicCameraSystemTakeMetadata.cpp, строка 39 · function

```
FString WrapLogMessage(const FString InMessage,const FCubicTakeInfo & InTakeInfo)
```

AST · строки 39–42

```
41 Возвращает FString::Format(TEXT("{0} ({1} #{2})"), { InMessage, InTakeInfo.Slate, InTakeInfo.Take })
```

<a id="sym-478415"></a>

## ReportIssue

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanCaptureSource/Private/FootageIngest/CubicCameraSystemTakeMetadata.cpp, строка 44 · function

```
void ReportIssue(FText InMessage,const FCubicTakeInfo & InTakeInfo,FMetaHumanTakeInfo & OutTakeInfo)
```

AST · строки 44–49

```
47 Вызывает UE_LOGF(LogMetaHumanCaptureSource, Warning, "%ls", *WrapLogMessage(InMessage.ToString(), InTakeInfo))
48 Вызывает OutTakeInfo.Issues.Emplace(MoveTemp(InMessage))
```

<a id="sym-478416"></a>

## ReportResolutionAddError

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanCaptureSource/Private/FootageIngest/CubicCameraSystemTakeMetadata.cpp, строка 51 · function

```
void ReportResolutionAddError(const UE::MetaHuman::FResolutionResolver::EAddError AddError,const FString & CameraId,const FCubicTakeInfo & InCubicTakeInfo,FMetaHumanTakeInfo & OutTakeInfo)
```

AST · строки 51–122

```
58 Объявляет — using namespace UE::MetaHuman;
60 Объявляет — FText Message;
62 Выбор ветви — switch (AddError)
64   Ветка FResolutionResolver::EAddError::FramesPathDoesNotExist
67     Объявляет — const FCubicTakeInfo::FCamera *Camera = InCubicTakeInfo.CameraMap.Find(CameraId);
69     Если (Camera)
72       Вызывает ReportIssue( FText::Format( LOCTEXT("FramesPathDoesNotExistForCamera", "Frames path does not exist for camera: {0} ({1})"), FText::FromString(CameraId), FText::FromString(Camera->FramesPath) ), InCubicTakeInfo, OutTakeInfo )
82     Иначе
84       Вызывает ReportIssue( FText::Format( LOCTEXT("FramesPathDoesNotExist", "Frames path does not exist: {0}"), FText::FromString(CameraId) ), InCubicTakeInfo, OutTakeInfo )
93     Выходит из ближайшего цикла или switch — break;
96   Ветка FResolutionResolver::EAddError::NoImagesFound
97     Записывает в Message значение NoImagesFound
98     Выходит из ближайшего цикла или switch — break;
100   Ветка FResolutionResolver::EAddError::ImageLoadFailed
101     Записывает в Message значение ImageLoadFailed
102     Выходит из ближайшего цикла или switch — break;
104   Ветка FResolutionResolver::EAddError::InvalidImageWrapper
106     Вызывает UE_LOGF(LogMetaHumanCaptureSource, Warning, "%ls", *WrapLogMessage(FString::Format(TEXT("Image wrapper is in an invalid state for camera: {0}"), { CameraId, }), InCubicTakeInfo) )
109     Записывает в Message значение FailedToDetermineCameraResolution
110     Выходит из ближайшего цикла или switch — break;
112   Ветка default
113     Записывает в Message значение FailedToDetermineCameraResolution
114     Выходит из ближайшего цикла или switch — break;
117 Если (!Message.IsEmpty())
119   Объявляет — FText IssueMessage = FText::Format(LOCTEXT("ResolutionAddError", "{0} for camera: {1}"), Message, FText::FromString(CameraId));
120   Вызывает ReportIssue(MoveTemp(IssueMessage), InCubicTakeInfo, OutTakeInfo)
```

<a id="sym-478417"></a>

## ReportResolutionResolveError

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanCaptureSource/Private/FootageIngest/CubicCameraSystemTakeMetadata.cpp, строка 124 · function

```
void ReportResolutionResolveError(const UE::MetaHuman::FResolutionResolver::EResolveError ResolutionError,const FCubicTakeInfo & InCubicTakeInfo,FMetaHumanTakeInfo & OutTakeInfo)
```

AST · строки 124–145

```
130 Объявляет — using namespace UE::MetaHuman;
132 Объявляет — FText Message;
134 Выбор ветви — switch (ResolutionError)
136   Ветка FResolutionResolver::EResolveError::Mismatched
137     Записывает в Message значение CameraResolutionMismatch
138     Выходит из ближайшего цикла или switch — break;
139   Ветка default
140     Записывает в Message значение FailedToDetermineCameraResolution
141     Выходит из ближайшего цикла или switch — break;
144 Вызывает ReportIssue(MoveTemp(Message), InCubicTakeInfo, OutTakeInfo)
```

<a id="sym-478418"></a>

## CheckCameraIds

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanCaptureSource/Private/FootageIngest/CubicCameraSystemTakeMetadata.cpp, строка 147 · function

```
void CheckCameraIds(const FCubicTakeInfo & InCubicTakeInfo,const TMap<FString,FCubicCameraInfo> & OutTakeCameras,FMetaHumanTakeInfo & OutTakeInfo)
```

AST · строки 147–165

```
149 Перебор — for (const TPair<FString, FCubicTakeInfo::FCamera>& ExpectedCamera : InCubicTakeInfo.CameraMap)
151   Объявляет — const FString& ExpectedId = ExpectedCamera.Key;
153   Если (!OutTakeCameras.Contains(ExpectedId))
155     Вызывает ReportIssue( FText::Format( LOCTEXT("CameraUserIdMismatch", "Camera ID present in take metadata but not present in the calibration: {0}"), FText::FromString(ExpectedId) ), InCubicTakeInfo, OutTakeInfo )
```

<a id="sym-478419"></a>

## CheckAudio

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanCaptureSource/Private/FootageIngest/CubicCameraSystemTakeMetadata.cpp, строка 167 · function

```
void CheckAudio(const FCubicTakeInfo & InCubicTakeInfo,FMetaHumanTakeInfo & OutTakeInfo)
```

AST · строки 167–180

```
169 Перебор — for (const FCubicTakeInfo::FAudio& Audio : InCubicTakeInfo.AudioArray)
171   Если (!FPaths::FileExists(Audio.StreamPath))
173     Вызывает ReportIssue( FText::Format(LOCTEXT("MissingAudio", "Audio file not found: {0}"), FText::FromString(Audio.StreamPath)), InCubicTakeInfo, OutTakeInfo )
```

<a id="sym-478420"></a>

## LoadThumbnail

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanCaptureSource/Private/FootageIngest/CubicCameraSystemTakeMetadata.cpp, строка 182 · function

```
void LoadThumbnail(const FCubicTakeInfo & InCubicTakeInfo,FMetaHumanTakeInfo & OutTakeInfo)
```

AST · строки 182–197

```
186 Если (FPaths::FileExists(InCubicTakeInfo.ThumbnailPath))
188   Если (!FFileHelper::LoadFileToArray(OutTakeInfo.RawThumbnailData, *InCubicTakeInfo.ThumbnailPath))
190     Вызывает UE_LOGF(LogMetaHumanCaptureSource, Warning, "Failed to load thumbnail: %ls", *InCubicTakeInfo.ThumbnailPath)
193 Иначе
195   Вызывает UE_LOGF(LogMetaHumanCaptureSource, Warning, "Thumbnail not found: %ls", *InCubicTakeInfo.ThumbnailPath)
```

<a id="sym-478421"></a>

## LoadCalibration

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanCaptureSource/Private/FootageIngest/CubicCameraSystemTakeMetadata.cpp, строка 199 · function

```
void LoadCalibration(const FCubicTakeInfo & InCubicTakeInfo,const FStopToken & InStopToken,TMap<FString,FCubicCameraInfo> & OutTakeCameras,FMetaHumanTakeInfo & OutTakeInfo)
```

AST · строки 199–223

```
201 Если (FPaths::FileExists(InCubicTakeInfo.CalibrationFilePath))
203   Если (!FCubicCameraSystemTakeParser::ParseCalibrationFile(InCubicTakeInfo.CalibrationFilePath, InStopToken, OutTakeCameras))
205     Вызывает ReportIssue( FText::Format( LOCTEXT("CalibrationLoadFailed", "Failed to load calibration: {0}"), FText::FromString(InCubicTakeInfo.CalibrationFilePath) ), InCubicTakeInfo, OutTakeInfo )
215 Иначе
217   Вызывает ReportIssue( FText::Format(LOCTEXT("CalibrationNotFound", "Calibration file not found: {0}"), FText::FromString(InCubicTakeInfo.CalibrationFilePath)), InCubicTakeInfo, OutTakeInfo )
```

<a id="sym-478422"></a>

## CheckForEmptyFramesPaths

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanCaptureSource/Private/FootageIngest/CubicCameraSystemTakeMetadata.cpp, строка 225 · function

```
void CheckForEmptyFramesPaths(const FCubicTakeInfo & InCubicTakeInfo,FMetaHumanTakeInfo & OutTakeInfo)
```

AST · строки 225–240

```
229 Перебор — for (const TPair<FString, FCubicTakeInfo::FCamera>& Camera : InCubicTakeInfo.CameraMap)
231   Если (Camera.Value.FramesPath.IsEmpty())
233     Вызывает ReportIssue( FText::Format(LOCTEXT("EmptyFramesPath", "Empty frames path for camera: {0}"), FText::FromString(Camera.Value.UserId)), InCubicTakeInfo, OutTakeInfo )
```

<a id="sym-478423"></a>

## CheckForNonANSICharacters

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanCaptureSource/Private/FootageIngest/CubicCameraSystemTakeMetadata.cpp, строка 242 · function

```
void CheckForNonANSICharacters(const FCubicTakeInfo & InCubicTakeInfo,FMetaHumanTakeInfo & OutTakeInfo)
```

AST · строки 242–302

```
244 Объявляет — TArray<FString> NonANSIContainingProperties;
246 Если (!FCString::IsPureAnsi(*InCubicTakeInfo.Id))
248   Вызывает NonANSIContainingProperties.Add(TEXT("Id"))
251 Если (!FCString::IsPureAnsi(*InCubicTakeInfo.Slate))
253   Вызывает NonANSIContainingProperties.Add(TEXT("Slate"))
256 Если (!FCString::IsPureAnsi(*InCubicTakeInfo.ThumbnailPath))
258   Вызывает NonANSIContainingProperties.Add(TEXT("ThumbnailPath"))
261 Если (!FCString::IsPureAnsi(*InCubicTakeInfo.CalibrationFilePath))
263   Вызывает NonANSIContainingProperties.Add(TEXT("CalibrationFilePath"))
266 Перебор — for (const TPair<FString, FCubicTakeInfo::FCamera>& Camera : InCubicTakeInfo.CameraMap)
268   Объявляет — const FString& CameraUserId = Camera.Value.UserId;
269   Объявляет — FString CameraPropertyPrefix = FString::Format(TEXT("Camera({0})."), { CameraUserId });
270   Если (!FCString::IsPureAnsi(*CameraUserId))
272     Вызывает NonANSIContainingProperties.Add(CameraPropertyPrefix + TEXT("UserId"))
275   Если (!FCString::IsPureAnsi(*Camera.Value.FramesPath))
277     Вызывает NonANSIContainingProperties.Add(CameraPropertyPrefix + TEXT("FramesPath"))
281 Перебор — for (const FCubicTakeInfo::FAudio& Audio : InCubicTakeInfo.AudioArray)
283   Объявляет — const FString& AudioUserId = Audio.UserId;
284   Объявляет — FString AudioPropertyPrefix = FString::Format(TEXT("Audio({0})."), { AudioUserId });
285   Если (!FCString::IsPureAnsi(*AudioUserId))
287     Вызывает NonANSIContainingProperties.Add(AudioPropertyPrefix + TEXT("UserId"))
290   Если (!FCString::IsPureAnsi(*Audio.StreamPath))
292     Вызывает NonANSIContainingProperties.Add(AudioPropertyPrefix + TEXT("StreamPath"))
296 Перебор — for (const FString& NonANSIContainingProperty : NonANSIContainingProperties)
298   Объявляет — const FText Message = FText::Format(LOCTEXT("UnsupportedCharactersWithinTakeInfo", "Take '{0}' contains unsupported text characters"), FText::FromString(NonANSIContainingProperty));
299   Вызывает OutTakeInfo.Issues.Add(Message)
300   Вызывает UE_LOGF(LogMetaHumanCaptureSource, Warning, "InCubicTakeInfo property '%ls' contains unsupported non-ansi text characters.", *NonANSIContainingProperty)
```

<a id="sym-478424"></a>

## FCubicTakeInfo::GetName

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanCaptureSource/Private/FootageIngest/CubicCameraSystemTakeMetadata.cpp, строка 304 · function

```
FString FCubicTakeInfo::GetName() const
```

AST · строки 304–307

```
306 Возвращает FString::Format(TEXT("{0}_{1}"), { Slate, Take })
```

<a id="sym-478425"></a>

## FCubicCameraSystemTakeParser::ParseCalibrationFile

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanCaptureSource/Private/FootageIngest/CubicCameraSystemTakeMetadata.cpp, строка 309 · function

```
bool FCubicCameraSystemTakeParser::ParseCalibrationFile(const FString & InFileName,const FStopToken & InStopToken,TMap<FString,FCubicCameraInfo> & OutCameras)
```

AST · строки 309–371

```
311 Объявляет — TArray<TSharedPtr<FJsonValue>> CalibrationJson = ParseJsonArrayFromFile(InFileName);
313 Если (CalibrationJson.IsEmpty())
315   Вызывает UE_LOGF(LogMetaHumanCaptureSource, Warning, "Calibration file is empty: %ls", *InFileName)
316   Возвращает false
319 Перебор — for (TSharedPtr<FJsonValue> Value : CalibrationJson)
321   Объявляет — const TSharedPtr<FJsonObject>* Object = nullptr;
322   Если (Value->TryGetObject(Object))
324     Объявляет — const TSharedPtr<FJsonObject>* MetaData = nullptr;
325     Если (Object->ToSharedRef()->TryGetObjectField(TEXT("metadata"), MetaData))
327       Объявляет — FCubicCameraInfo CameraInfo;
328       Вызывает MetaData->ToSharedRef()->TryGetStringField(TEXT("camera"), CameraInfo.Name)
330       Если (!CameraInfo.Name.IsEmpty())
332         Объявляет — bool bOK = true;
333         Записывает в CameraInfo.Calibration.CameraId значение CameraInfo.Name
334         Обновляет bOK операцией &= с Object->ToSharedRef()->TryGetNumberField(TEXT("image_size_x"), CameraInfo.Calibration.ImageSize.X)
335         Обновляет bOK операцией &= с Object->ToSharedRef()->TryGetNumberField(TEXT("image_size_y"), CameraInfo.Calibration.ImageSize.Y)
336         Обновляет bOK операцией &= с Object->ToSharedRef()->TryGetNumberField(TEXT("fx"), CameraInfo.Calibration.FocalLength.X)
337         Обновляет bOK операцией &= с Object->ToSharedRef()->TryGetNumberField(TEXT("fy"), CameraInfo.Calibration.FocalLength.Y)
338         Обновляет bOK операцией &= с Object->ToSharedRef()->TryGetNumberField(TEXT("cx"), CameraInfo.Calibration.PrincipalPoint.X)
339         Обновляет bOK операцией &= с Object->ToSharedRef()->TryGetNumberField(TEXT("cy"), CameraInfo.Calibration.PrincipalPoint.Y)
340         Обновляет bOK операцией &= с Object->ToSharedRef()->TryGetNumberField(TEXT("k1"), CameraInfo.Calibration.K1)
341         Обновляет bOK операцией &= с Object->ToSharedRef()->TryGetNumberField(TEXT("k2"), CameraInfo.Calibration.K2)
342         Обновляет bOK операцией &= с Object->ToSharedRef()->TryGetNumberField(TEXT("k3"), CameraInfo.Calibration.K3)
343         Обновляет bOK операцией &= с Object->ToSharedRef()->TryGetNumberField(TEXT("p1"), CameraInfo.Calibration.P1)
344         Обновляет bOK операцией &= с Object->ToSharedRef()->TryGetNumberField(TEXT("p2"), CameraInfo.Calibration.P2)
346         Записывает в CameraInfo.Calibration.CameraType значение FCameraCalibration::Video
348         Объявляет — const TArray<TSharedPtr<FJsonValue>>* Transform = nullptr;
349         Обновляет bOK операцией &= с Object->ToSharedRef()->TryGetArrayField(TEXT("transform"), Transform)
350         Обновляет bOK операцией &= с Transform && Transform->Num() == 16
352         Если (bOK)
354           Цикл — for (int32 I = 0; I < 4; ++I)
356             Цикл — for (int32 J = 0; J < 4; ++J)
358               Записывает в CameraInfo.Calibration.Transform.M[J][I] значение (*Transform)[I * 4 + J]->AsNumber()
362           Объявляет — FString Name = CameraInfo.Name;
363           Вызывает OutCameras.Add(MoveTemp(Name), MoveTemp(CameraInfo))
370 Возвращает true
```

<a id="sym-478426"></a>

## FCubicCameraSystemTakeParser::ParseTakeMetadataFile

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanCaptureSource/Private/FootageIngest/CubicCameraSystemTakeMetadata.cpp, строка 373 · function

```
TOptional<FCubicTakeInfo> FCubicCameraSystemTakeParser::ParseTakeMetadataFile(const FString & InFileName,const FStopToken & InStopToken)
```

AST · строки 373–515

```
375 Объявляет — FCubicTakeInfo CubicTakeInfo;
376 Объявляет — const FString CurrentFileName = FPaths::GetCleanFilename(InFileName);
378 Если (CurrentFileName == TEXT("take.json"))
380   Если (TSharedPtr<FJsonObject> TakeMetadataJson = ParseJsonObjectFromFile(InFileName))
382     Вызывает CHECK_RESULT_AND_RETURN(TakeMetadataJson->TryGetNumberField(TEXT("Version"), CubicTakeInfo.Version))
383     Вызывает CHECK_RESULT_AND_RETURN(TakeMetadataJson->TryGetStringField(TEXT("Id"), CubicTakeInfo.Id))
384     Вызывает CHECK_RESULT_AND_RETURN(TakeMetadataJson->TryGetNumberField(TEXT("Take"), CubicTakeInfo.Take))
385     Вызывает CHECK_RESULT_AND_RETURN(TakeMetadataJson->TryGetStringField(TEXT("Slate"), CubicTakeInfo.Slate))
387     Объявляет — FString Thumbnail;
388     Если (TakeMetadataJson->TryGetStringField(TEXT("Thumbnail"), Thumbnail))
390       Записывает в CubicTakeInfo.ThumbnailPath значение ConvertPathToAbsolute(InFileName, Thumbnail)
393     Объявляет — FString Date;
394     Вызывает CHECK_RESULT_AND_RETURN(TakeMetadataJson->TryGetStringField(TEXT("LocalDateTime"), Date))
396     Если (!FDateTime::ParseIso8601(*Date, CubicTakeInfo.Date))
398       Вызывает UE_LOGF(LogMetaHumanCaptureSource, Warning, "Failed to parse date string '%ls' as an ISO8601 date", *Date)
401     Объявляет — FString CalibrationFilePath;
402     Вызывает CHECK_RESULT_AND_RETURN(TakeMetadataJson->TryGetStringField(TEXT("CalibrationInfo"), CalibrationFilePath))
403     Записывает в CubicTakeInfo.CalibrationFilePath значение ConvertPathToAbsolute(InFileName, CalibrationFilePath)
405     Объявляет — const TSharedPtr<FJsonObject>* DeviceInfoObject;
406     Вызывает CHECK_RESULT_AND_RETURN(TakeMetadataJson->TryGetObjectField(TEXT("DeviceInfo"), DeviceInfoObject))
408     Вызывает CHECK_RESULT_AND_RETURN((*DeviceInfoObject)->TryGetStringField(TEXT("Model"), CubicTakeInfo.DeviceInfo.Model))
409     Вызывает CHECK_RESULT_AND_RETURN((*DeviceInfoObject)->TryGetStringField(TEXT("Type"), CubicTakeInfo.DeviceInfo.Type))
410     Вызывает CHECK_RESULT_AND_RETURN((*DeviceInfoObject)->TryGetStringField(TEXT("Id"), CubicTakeInfo.DeviceInfo.Id))
412     Объявляет — const TArray<TSharedPtr<FJsonValue>>* CamerasJson;
413     Вызывает CHECK_RESULT_AND_RETURN(TakeMetadataJson->TryGetArrayField(TEXT("Cameras"), CamerasJson))
416     Перебор — for (const TSharedPtr<FJsonValue>& CameraJson : *CamerasJson)
418       Объявляет — FCubicTakeInfo::FCamera Camera;
419       Объявляет — const TSharedPtr<FJsonObject>& CameraObject = CameraJson->AsObject();
421       Вызывает CHECK_RESULT_AND_RETURN(CameraObject->TryGetStringField(TEXT("UserID"), Camera.UserId))
424       Объявляет — const TArray<TSharedPtr<FJsonValue>>* FrameRangeJson = nullptr;
425       Если (CameraObject->TryGetArrayField(TEXT("FrameRange"), FrameRangeJson))
427         Вызывает CHECK_RESULT_AND_RETURN(((*FrameRangeJson).Num() == 2))
428         Записывает в Camera.FrameRange.Key значение (*FrameRangeJson)[0]->AsNumber()
429         Записывает в Camera.FrameRange.Value значение (*FrameRangeJson)[1]->AsNumber()
432       Вызывает CHECK_RESULT_AND_RETURN(CameraObject->TryGetNumberField(TEXT("FrameRate"), Camera.FrameRate))
434       Объявляет — FString FramesPath;
435       Вызывает CHECK_RESULT_AND_RETURN(CameraObject->TryGetStringField(TEXT("FramesPath"), FramesPath))
437       Если (!FramesPath.IsEmpty())
439         Записывает в Camera.FramesPath значение ConvertPathToAbsolute(InFileName, FramesPath)
443       Вызывает CameraObject->TryGetStringField(TEXT("StartTimecode"), Camera.StartTimecode)
446       Объявляет — const TArray<TSharedPtr<FJsonValue>>* FramesDroppedJson;
447       Если (CameraObject->TryGetArrayField(TEXT("FramesDropped"), FramesDroppedJson))
449         Перебор — for (const TSharedPtr<FJsonValue>& DroppedFrameJson : *FramesDroppedJson)
451           Объявляет — FString DroppedFrame;
452           Вызывает CHECK_RESULT_AND_RETURN(DroppedFrameJson->TryGetString(DroppedFrame))
454           Объявляет — TArray<FString> FrameTokens;
455           Вызывает DroppedFrame.ParseIntoArray(FrameTokens, TEXT("-"))
456           Вызывает CHECK_RESULT_AND_RETURN(FrameTokens.Num() > 0 && FrameTokens.Num() <= 2)
458           Объявляет — FFrameRange FrameRange;
459           Записывает в FrameRange.StartFrame значение FCString::Atoi(*FrameTokens[0])
460           Записывает в FrameRange.EndFrame значение FrameTokens.Num() == 2 ? FCString::Atoi(*FrameTokens[1]) : FrameRange.StartFrame
462           Вызывает CHECK_RESULT_AND_RETURN(FrameRange.StartFrame >= 0)
463           Вызывает CHECK_RESULT_AND_RETURN(FrameRange.EndFrame >= 0)
464           Вызывает CHECK_RESULT_AND_RETURN(FrameRange.EndFrame >= FrameRange.StartFrame)
466           Если (FrameRangeJson)
469             Обновляет FrameRange.StartFrame операцией -= с Camera.FrameRange.Key
470             Обновляет FrameRange.EndFrame операцией -= с Camera.FrameRange.Key
473           Если (FrameRange.StartFrame >= 0)
475             Вызывает Camera.CaptureExcludedFrames.Add(FrameRange)
480       Объявляет — FString Name = Camera.UserId;
481       Вызывает CubicTakeInfo.CameraMap.Add(MoveTemp(Name), MoveTemp(Camera))
484     Объявляет — const TArray<TSharedPtr<FJsonValue>>* AudioArrayJson;
486     Объявляет — bool HasAudio = TakeMetadataJson->TryGetArrayField(TEXT("Audio"), AudioArrayJson);
487     Если (HasAudio)
490       Перебор — for (const TSharedPtr<FJsonValue>& AudioJson : *AudioArrayJson)
492         Объявляет — FCubicTakeInfo::FAudio Audio;
493         Объявляет — const TSharedPtr<FJsonObject>& AudioObject = AudioJson->AsObject();
495         Вызывает CHECK_RESULT_AND_RETURN(AudioObject->TryGetStringField(TEXT("UserID"), Audio.UserId))
497         Объявляет — FString StreamPath;
498         Вызывает CHECK_RESULT_AND_RETURN(AudioObject->TryGetStringField(TEXT("StreamPath"), StreamPath))
499         Записывает в Audio.StreamPath значение ConvertPathToAbsolute(InFileName, StreamPath)
502         Вызывает AudioObject->TryGetNumberField(TEXT("TimecodeRate"), Audio.TimecodeRate)
503         Вызывает AudioObject->TryGetStringField(TEXT("StartTimecode"), Audio.StartTimecode)
505         Вызывает CubicTakeInfo.AudioArray.Add(MoveTemp(Audio))
509     Записывает в CubicTakeInfo.TakeJsonFilePath значение InFileName
510     Возвращает MoveTemp(CubicTakeInfo)
514 Возвращает {}
```

<a id="sym-478427"></a>

## FCubicCameraSystemTakeParser::CubicToMetaHumanTakeInfo

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanCaptureSource/Private/FootageIngest/CubicCameraSystemTakeMetadata.cpp, строка 517 · function

```
void FCubicCameraSystemTakeParser::CubicToMetaHumanTakeInfo(const FString & InFilePath,const FString InOutputDirectory,const FCubicTakeInfo & InCubicTakeInfo,const FStopToken & InStopToken,const TakeId InNewTakeId,const int32 InExpectedCameraCount,const FString & InDeviceType,FMetaHumanTakeInfo & OutTakeInfo,TMap<FString,FCubicCameraInfo> & OutTakeCameras)
```

AST · строки 517–600

```
529 Записывает в OutTakeInfo.Id значение InNewTakeId
530 Записывает в OutTakeInfo.Name значение InCubicTakeInfo.GetName()
531 Записывает в OutTakeInfo.NumFrames значение MAX_int32
532 Записывает в OutTakeInfo.TakeNumber значение InCubicTakeInfo.Take
533 Записывает в OutTakeInfo.DepthResolution значение FIntPoint(0, 0)
534 Записывает в OutTakeInfo.Date значение InCubicTakeInfo.Date
535 Записывает в OutTakeInfo.NumStreams значение InCubicTakeInfo.CameraMap.Num() / 2
536 Записывает в OutTakeInfo.DeviceModel значение InCubicTakeInfo.DeviceInfo.Model
537 Записывает в OutTakeInfo.OutputDirectory значение InOutputDirectory
539 Если (!FCString::IsPureAnsi(*InFilePath))
541   Вызывает ReportIssue( LOCTEXT("UnsupportedCharactersWithinFilePath", "Take File Path contains unsupported text characters"), InCubicTakeInfo, OutTakeInfo )
548 Если (MetaHumanStringContainsWhitespace(OutTakeInfo.OutputDirectory))
550   Вызывает ReportIssue(LOCTEXT("TakeFolderContainsWhiteSpace", "Take Folder contains whitespace"), InCubicTakeInfo, OutTakeInfo)
553 Если (MetaHumanStringContainsWhitespace(OutTakeInfo.Name))
555   Вызывает ReportIssue(LOCTEXT("TakeNameContainsWhiteSpace", "Take name contains whitespace"), InCubicTakeInfo, OutTakeInfo)
558 Если (InCubicTakeInfo.DeviceInfo.Type != InDeviceType)
560   Вызывает ReportIssue( FText::Format( LOCTEXT("UnexpectedDeviceType", "Unexpected device type: {0} instead of {1}"), FText::FromString(InCubicTakeInfo.DeviceInfo.Type), FText::FromString(InDeviceType) ), InCubicTakeInfo, OutTakeInfo )
571 Если (InCubicTakeInfo.CameraMap.Num() != InExpectedCameraCount)
573   Вызывает ReportIssue( FText::Format( LOCTEXT("UnexpectedNumberOfCameras", "Unexpected number of cameras: expected {0}, found {1}"), InExpectedCameraCount, InCubicTakeInfo.CameraMap.Num() ), InCubicTakeInfo, OutTakeInfo )
584 Вызывает CheckForNonANSICharacters(InCubicTakeInfo, OutTakeInfo)
586 Вызывает CheckAudio(InCubicTakeInfo, OutTakeInfo)
587 Вызывает CheckForEmptyFramesPaths(InCubicTakeInfo, OutTakeInfo)
590 Вызывает LoadCalibration(InCubicTakeInfo, InStopToken, OutTakeCameras, OutTakeInfo)
593 Если (!OutTakeCameras.IsEmpty())
595   Вызывает CheckCameraIds(InCubicTakeInfo, OutTakeCameras, OutTakeInfo)
598 Вызывает LoadCameras(InCubicTakeInfo, OutTakeInfo)
599 Вызывает LoadThumbnail(InCubicTakeInfo, OutTakeInfo)
```

<a id="sym-478428"></a>

## FCubicCameraSystemTakeParser::LoadCameras

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanCaptureSource/Private/FootageIngest/CubicCameraSystemTakeMetadata.cpp, строка 602 · function

```
void FCubicCameraSystemTakeParser::LoadCameras(const FCubicTakeInfo & InCubicTakeInfo,FMetaHumanTakeInfo & OutTakeInfo)
```

AST · строки 602–649

```
604 Объявляет — using namespace UE::MetaHuman;
606 Объявляет — FResolutionResolver ResolutionResolver;
608 Перебор — for (const TPair<FString, FCubicTakeInfo::FCamera>& CameraIt : InCubicTakeInfo.CameraMap)
610   Объявляет — const FCubicTakeInfo::FCamera& Camera = CameraIt.Value;
613   Объявляет — const int32 CurrentCameraFrames = (Camera.FrameRange.Value - Camera.FrameRange.Key) + 1;
615   Если (OutTakeInfo.NumFrames > CurrentCameraFrames)
617     Записывает в OutTakeInfo.NumFrames значение CurrentCameraFrames
620   Объявляет — const TValueOrError<FIntPoint, FResolutionResolver::EAddError> CameraResolution = ResolutionResolver.Add(Camera);
622   Если (CameraResolution.HasError())
624     Вызывает ReportResolutionAddError(CameraResolution.GetError(), Camera.UserId, InCubicTakeInfo, OutTakeInfo)
627   Если (OutTakeInfo.FrameRate != Camera.FrameRate)
629     Записывает в OutTakeInfo.FrameRate значение Camera.FrameRate
633 Объявляет — TValueOrError<FIntPoint, FResolutionResolver::EResolveError> Resolution = ResolutionResolver.Resolve();
635 Если (Resolution.HasValue())
637   Записывает в OutTakeInfo.Resolution значение Resolution.GetValue()
639 Иначе
641   Вызывает ReportResolutionResolveError(Resolution.GetError(), InCubicTakeInfo, OutTakeInfo)
642   Записывает в OutTakeInfo.Resolution значение FIntPoint::NoneValue
645 Если (OutTakeInfo.NumFrames == MAX_uint32)
647   Записывает в OutTakeInfo.NumFrames значение 0
```

<a id="sym-478429"></a>

## FCubicCameraSystemTakeParser::ParseJsonArrayFromFile

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanCaptureSource/Private/FootageIngest/CubicCameraSystemTakeMetadata.cpp, строка 651 · function

```
TArray<TSharedPtr<FJsonValue>> FCubicCameraSystemTakeParser::ParseJsonArrayFromFile(const FString & InFilePath)
```

AST · строки 651–663

```
653 Объявляет — FString JsonStringBuffer;
654 Объявляет — TArray<TSharedPtr<FJsonValue>> Result;
656 Если (FFileHelper::LoadFileToString(JsonStringBuffer, *InFilePath) && FJsonSerializer::Deserialize(TJsonReaderFactory<>::Create(JsonStringBuffer), Result))
659   Возвращает Result
662 Возвращает TArray<TSharedPtr<FJsonValue>>()
```

<a id="sym-478430"></a>

## FCubicCameraSystemTakeParser::ParseJsonObjectFromFile

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanCaptureSource/Private/FootageIngest/CubicCameraSystemTakeMetadata.cpp, строка 665 · function

```
TSharedPtr<FJsonObject> FCubicCameraSystemTakeParser::ParseJsonObjectFromFile(const FString & InFilePath)
```

AST · строки 665–677

```
667 Объявляет — FString JsonStringBuffer;
668 Объявляет — TSharedPtr<FJsonObject> Result;
670 Если (FFileHelper::LoadFileToString(JsonStringBuffer, *InFilePath) && FJsonSerializer::Deserialize(TJsonReaderFactory<>::Create(JsonStringBuffer), Result))
673   Возвращает Result
676 Возвращает TSharedPtr<FJsonObject>()
```

<a id="sym-478431"></a>

## FCubicTakeInfo::GetName

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanCaptureSource/Private/FootageIngest/CubicCameraSystemTakeMetadata.h, строка 64 · prototype

```
FString FCubicTakeInfo::GetName() const
```

[Разбор связанной реализации](symbols-0479.md#sym-478424)

<a id="sym-478432"></a>

## FCubicCameraSystemTakeParser::ParseCalibrationFile

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanCaptureSource/Private/FootageIngest/CubicCameraSystemTakeMetadata.h, строка 72 · prototype

```
bool FCubicCameraSystemTakeParser::ParseCalibrationFile(const FString & InFileName,const FStopToken & InStopToken,TMap<FString,FCubicCameraInfo> & OutCameras)
```

[Разбор связанной реализации](symbols-0479.md#sym-478425)

<a id="sym-478433"></a>

## FCubicCameraSystemTakeParser::ParseTakeMetadataFile

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanCaptureSource/Private/FootageIngest/CubicCameraSystemTakeMetadata.h, строка 73 · prototype

```
TOptional<FCubicTakeInfo> FCubicCameraSystemTakeParser::ParseTakeMetadataFile(const FString & InFileName,const FStopToken & InStopToken)
```

[Разбор связанной реализации](symbols-0479.md#sym-478426)

<a id="sym-478434"></a>

## FCubicCameraSystemTakeParser::CubicToMetaHumanTakeInfo

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanCaptureSource/Private/FootageIngest/CubicCameraSystemTakeMetadata.h, строка 75 · prototype

```
void FCubicCameraSystemTakeParser::CubicToMetaHumanTakeInfo(const FString & InFilePath,const FString InOutputDirectory,const FCubicTakeInfo & InCubicTakeInfo,const FStopToken & InStopToken,const TakeId InNewTakeId,const int32 InExpectedCameraCount,const FString & InDeviceType,FMetaHumanTakeInfo & OutTakeInfo,TMap<FString,FCubicCameraInfo> & OutTakeCameras)
```

[Разбор связанной реализации](symbols-0479.md#sym-478427)

<a id="sym-478435"></a>

## FCubicCameraSystemTakeParser::LoadCameras

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanCaptureSource/Private/FootageIngest/CubicCameraSystemTakeMetadata.h, строка 88 · prototype

```
void FCubicCameraSystemTakeParser::LoadCameras(const FCubicTakeInfo & InCubicTakeInfo,FMetaHumanTakeInfo & OutTakeInfo)
```

[Разбор связанной реализации](symbols-0479.md#sym-478428)

<a id="sym-478436"></a>

## FCubicCameraSystemTakeParser::ParseJsonArrayFromFile

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanCaptureSource/Private/FootageIngest/CubicCameraSystemTakeMetadata.h, строка 89 · prototype

```
TArray<TSharedPtr<class FJsonValue>> FCubicCameraSystemTakeParser::ParseJsonArrayFromFile(const FString & InFilePath)
```

[Разбор связанной реализации](symbols-0479.md#sym-478429)

<a id="sym-478437"></a>

## FCubicCameraSystemTakeParser::ParseJsonObjectFromFile

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanCaptureSource/Private/FootageIngest/CubicCameraSystemTakeMetadata.h, строка 90 · prototype

```
TSharedPtr<class FJsonObject> FCubicCameraSystemTakeParser::ParseJsonObjectFromFile(const FString & InFilePath)
```

[Разбор связанной реализации](symbols-0479.md#sym-478430)

<a id="sym-478438"></a>

## FFileFootageIngest::FFileFootageIngest

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanCaptureSource/Private/FootageIngest/FileFootageIngest.cpp, строка 24 · function

```
PRAGMA_DISABLE_DEPRECATION_WARNINGS FFileFootageIngest::FFileFootageIngest(const FString & InInputDirectory)
```

AST · строки 24–29

```
25 Инициализирует — : FFootageIngest() , InputDirectory{ InInputDirectory }
28 Вызывает FPaths::NormalizeDirectoryName(InputDirectory)
```

<a id="sym-478439"></a>

## FFileFootageIngest::~FFileFootageIngest

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanCaptureSource/Private/FootageIngest/FileFootageIngest.cpp, строка 31 · function

```
FFileFootageIngest::~FFileFootageIngest()
```

AST · строки 31–37

```
33 Вызывает Shutdown()
35 Записывает в ProcessTakesAsyncTask значение nullptr
36 Записывает в RefreshTakeListTask значение nullptr
```

<a id="sym-478440"></a>

## FFileFootageIngest::Startup

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanCaptureSource/Private/FootageIngest/FileFootageIngest.cpp, строка 39 · function

```
void FFileFootageIngest::Startup(ETakeIngestMode InMode)
```

AST · строки 39–47

```
41 Вызывает FFootageIngest::Startup(InMode)
43 Объявляет — FConnectionChangedEvent::EState ConnState = FPaths::DirectoryExists(*InputDirectory) ? FConnectionChangedEvent::EState::Connected : FConnectionChangedEvent::EState::Disconnected;
46 Вызывает PublishEvent<FConnectionChangedEvent>(ConnState)
```

<a id="sym-478441"></a>

## FFileFootageIngest::RefreshTakeListAsync

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanCaptureSource/Private/FootageIngest/FileFootageIngest.cpp, строка 49 · function

```
void FFileFootageIngest::RefreshTakeListAsync(IFootageIngestAPI::TCallback<void> InCallback)
```

AST · строки 49–76

```
51 Объявляет — int32 PreviousTakeCount = ClearTakeInfoCache();
53 Если (PreviousTakeCount != 0)
55   Вызывает PublishEvent<FTakeListResetEvent>()
58 Записывает в RefreshTakeListTask значение MakeUnique<FAbortableAsyncTask>([this, ClientCallback = MoveTemp(InCallback)](const FStopToken& InStopToken) mutable { TResult<void, FMetaHumanCaptureError> Result = ReadTakeList(InStopToken); ClientCallback(MoveTemp(Result)); })
63 Выбор ветви — switch (Mode)
65   Ветка ETakeIngestMode::Async
66     Вызывает RefreshTakeListTask->StartAsync()
67     Выходит из ближайшего цикла или switch — break;
69   Ветка ETakeIngestMode::Blocking
70     Вызывает RefreshTakeListTask->StartSync()
71     Выходит из ближайшего цикла или switch — break;
73   Ветка default
74     Выходит из ближайшего цикла или switch — break;
```

<a id="sym-478442"></a>

## FFileFootageIngest::RefreshTakeListAsync::__anon0ddb03cb0102

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanCaptureSource/Private/FootageIngest/FileFootageIngest.cpp, строка 58 · function

```
FFileFootageIngest::RefreshTakeListAsync::__anon0ddb03cb0102(const FStopToken& InStopToken)
```

Лямбда AST · строки 58–61

```
58 Захват лямбды — [this, ClientCallback = MoveTemp(InCallback)]
59 Объявляет — TResult<void, FMetaHumanCaptureError> Result = ReadTakeList(InStopToken);
60 Вызывает ClientCallback(MoveTemp(Result))
```

<a id="sym-478443"></a>

## FFileFootageIngest::Shutdown

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanCaptureSource/Private/FootageIngest/FileFootageIngest.cpp, строка 78 · function

```
void FFileFootageIngest::Shutdown()
```

AST · строки 78–85

```
81 Объявляет — TArray<int32> EmptyList;
82 Вызывает CancelProcessing(EmptyList)
84 Операция — RefreshTakeListTask ? RefreshTakeListTask->Abort() : void()
```

<a id="sym-478444"></a>

## FFileFootageIngest::GetNumTakes

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanCaptureSource/Private/FootageIngest/FileFootageIngest.cpp, строка 87 · function

```
int32 FFileFootageIngest::GetNumTakes() const
```

AST · строки 87–91

```
89 Объявляет — FScopeLock Lock(&TakeInfoCacheMutex);
90 Возвращает TakeInfoCache.Num()
```

<a id="sym-478445"></a>

## FFileFootageIngest::GetTakeIds

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanCaptureSource/Private/FootageIngest/FileFootageIngest.cpp, строка 93 · function

```
TArray<TakeId> FFileFootageIngest::GetTakeIds() const
```

AST · строки 93–100

```
95 Объявляет — TArray<TakeId> TakeIds;
97 Объявляет — FScopeLock Lock(&TakeInfoCacheMutex);
98 Вызывает TakeInfoCache.GetKeys(TakeIds)
99 Возвращает TakeIds
```

<a id="sym-478446"></a>

## FFileFootageIngest::GetTakeInfo

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanCaptureSource/Private/FootageIngest/FileFootageIngest.cpp, строка 102 · function

```
FMetaHumanTakeInfo FFileFootageIngest::GetTakeInfo(TakeId InId) const
```

AST · строки 102–108

```
104 Объявляет — FScopeLock Lock(&TakeInfoCacheMutex);
106 Вызывает check(TakeInfoCache.Contains(InId))
107 Возвращает TakeInfoCache[InId]
```

<a id="sym-478447"></a>

## FFileFootageIngest::GetTakesProcessing

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanCaptureSource/Private/FootageIngest/FileFootageIngest.cpp, строка 110 · function

```
void FFileFootageIngest::GetTakesProcessing(const TArray<TakeId> & InTakeIdList,TPerTakeCallback<void> InCallback,const FStopToken & InStopToken)
```

AST · строки 110–238

```
112 Объявляет — TPerTakeCallback<void> PerTakeCallbackInner = TPerTakeCallback<void>([this, UserPerTakeCallback = MoveTemp(InCallback)](TPerTakeResult<void> InResult) { if (InResult.Value.IsError() && InResult.Value.GetError().GetCode() != EMetaHumanCaptureError::Warning) { DeleteDataForTake(InResult.Key); RemoveTakeFromIngestCache(InResult.Key); } UserPerTakeCallback(MoveTemp(InResult)); }, EDelegateExecutionThread::InternalThread);
123 Перебор — for (TakeId Id : InTakeIdList)
125   Объявляет — const FMetaHumanTakeInfo TakeInfo = GetCachedTakeInfo(Id);
126   Вызывает TakeProgressFrameCount[Id].store(0, std::memory_order_relaxed)
127   Вызывает TakeProgressTotalFrames[Id].store(TakeInfo.NumFrames, std::memory_order_relaxed)
128   Вызывает TakeProgress[Id].store(0.0f, std::memory_order_relaxed)
130   Вызывает TakeIngestStopTokens.Add(Id, FStopToken())
132   Объявляет — FScopeLock Lock(&TakeProcessNameMutex);
133   Записывает в TakeProcessName[Id] значение LOCTEXT("ProgressBarPendingCaption", "Pending...")
136 Объявляет — TArray<FCreateAssetsData> CreateAssetsDataList;
137 Цикл — for (int32 TakeEntryIndex = 0; TakeEntryIndex < InTakeIdList.Num(); ++TakeEntryIndex)
139   Объявляет — const TakeId TakeId = InTakeIdList[TakeEntryIndex];
141   Если (InStopToken.IsStopRequested() || TakeIngestStopTokens[TakeId].IsStopRequested())
143     Объявляет — FText Message = LOCTEXT("IngestError_Cancellation", "The ingest was aborted by the user");
144     Объявляет — TPerTakeResult<void> TakeResult = TPerTakeResult<void>(TakeId, FMetaHumanCaptureError(EMetaHumanCaptureError::AbortedByUser, Message.ToString()));
145     Вызывает PerTakeCallbackInner(MoveTemp(TakeResult))
147     Переходит к следующей итерации — continue;
150   Если (TakeProgressTotalFrames[TakeId] > 0)
152     Вызывает TakeProgress[TakeId].store(float(TakeProgressFrameCount[TakeId]) / TakeProgressTotalFrames[TakeId], std::memory_order_relaxed)
154   Иначе
156     Вызывает TakeProgress[TakeId].store(0.0f, std::memory_order_relaxed)
159   Объявляет — const FMetaHumanTakeInfo TakeInfo = GetCachedTakeInfo(TakeId);
160   Объявляет — const FString& TakeName = TakeInfo.Name;
162   Вызывает UE_LOGF(LogMetaHumanCaptureSource, Display, "Processing take (%d of %d): %ls", TakeEntryIndex + 1, InTakeIdList.Num(), *TakeInfo.Name)
165   Объявляет — FScopeLock Lock(&TakeProcessNameMutex);
166   Записывает в TakeProcessName[TakeId] значение LOCTEXT("ProgressBarProcessingCaption", "Processing...")
169   Объявляет — FCreateAssetsData CreateAssetsData;
170   Объявляет — TResult<void, FMetaHumanCaptureError> Result = CreateAssets(TakeInfo, TakeIngestStopTokens[TakeId], CreateAssetsData);
172   Если (Result.IsValid())
174     Вызывает CreateAssetsDataList.Add(CreateAssetsData)
176   Иначе
178     Объявляет — FMetaHumanCaptureError Error = Result.ClaimError();
179     Объявляет — FString Message;
180     Если (Error.GetCode() == EMetaHumanCaptureError::Warning)
182       Вызывает CreateAssetsDataList.Add(CreateAssetsData)
184       Записывает в Message значение FText::Format(LOCTEXT("FileFootageIngest_IngestWarning", "Warning occurred while ingesting take {0}: {1}"), FText::FromString(TakeInfo.Name), FText::FromString(Error.GetMessage())).ToString()
186     Иначе
188       Записывает в Message значение FText::Format(LOCTEXT("FileFootageIngest_IngestError", "Error occurred while ingesting take {0}: {1}"), FText::FromString(TakeInfo.Name), FText::FromString(Error.GetMessage())).ToString()
190     Объявляет — EMetaHumanCaptureError Status;
191     Если (TakeIngestStopTokens[TakeId].IsStopRequested())
193       Записывает в Status значение EMetaHumanCaptureError::AbortedByUser
195     Иначе
197       Записывает в Status значение Error.GetCode()
200     Объявляет — TPerTakeResult<void> TakeResult = TPerTakeResult<void>(TakeId, FMetaHumanCaptureError(Status, MoveTemp(Message)));
201     Вызывает PerTakeCallbackInner(MoveTemp(TakeResult))
205 Вызывает TakeIngestStopTokens.Empty()
207 Если (!InStopToken.IsStopRequested())
209   Объявляет — TArray<FMetaHumanTake> Takes;
211   Если (Mode == ETakeIngestMode::Async)
213     Объявляет — TPromise<TArray<FMetaHumanTake>> TakePromise;
216     Вызывает AsyncTask(ENamedThreads::GameThread, [PerTakeCallback = MoveTemp(PerTakeCallbackInner), &TakePromise, &CreateAssetsDataList, this]() mutable { TArray<FMetaHumanTake> Takes; FIngestAssetCreator::CreateAssets_GameThread(CreateAssetsDataList, Takes, MoveTemp(PerTakeCallback)); TakePromise.SetValue(Takes); })
225     Записывает в Takes значение TakePromise.GetFuture().Get()
227   Иначе
229     Вызывает check(IsInGameThread())
230     Вызывает FIngestAssetCreator::CreateAssets_GameThread(CreateAssetsDataList, Takes, MoveTemp(PerTakeCallbackInner))
234   Объявляет — FScopeLock CurrentIngestedLock(&CurrentIngestedTakeMutex);
235   Записывает в CurrentIngestedTakes значение MoveTemp(Takes)
```

<a id="sym-478448"></a>

## FFileFootageIngest::GetTakesProcessing::__anon0ddb03cb0202

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanCaptureSource/Private/FootageIngest/FileFootageIngest.cpp, строка 113 · function

```
FFileFootageIngest::GetTakesProcessing::__anon0ddb03cb0202(TPerTakeResult<void> InResult)
```

Лямбда AST · строки 113–121

```
112 Захват лямбды — [this, UserPerTakeCallback = MoveTemp(InCallback)]
114 Если (InResult.Value.IsError() && InResult.Value.GetError().GetCode() != EMetaHumanCaptureError::Warning)
116   Вызывает DeleteDataForTake(InResult.Key)
117   Вызывает RemoveTakeFromIngestCache(InResult.Key)
120 Вызывает UserPerTakeCallback(MoveTemp(InResult))
```

<a id="sym-478449"></a>

## FFileFootageIngest::GetTakesProcessing::__anon0ddb03cb0302

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanCaptureSource/Private/FootageIngest/FileFootageIngest.cpp, строка 217 · function

```
FFileFootageIngest::GetTakesProcessing::__anon0ddb03cb0302()
```

Лямбда AST · строки 217–222

```
216 Захват лямбды — [PerTakeCallback = MoveTemp(PerTakeCallbackInner), &TakePromise, &CreateAssetsDataList, this]
218 Объявляет — TArray<FMetaHumanTake> Takes;
219 Вызывает FIngestAssetCreator::CreateAssets_GameThread(CreateAssetsDataList, Takes, MoveTemp(PerTakeCallback))
221 Вызывает TakePromise.SetValue(Takes)
```

<a id="sym-478450"></a>

## FFileFootageIngest::GetTakes

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanCaptureSource/Private/FootageIngest/FileFootageIngest.cpp, строка 240 · function

```
void FFileFootageIngest::GetTakes(const TArray<TakeId> & InIdList,TPerTakeCallback<void> InCallback)
```

AST · строки 240–246

```
242 Вызывает ProcessTakes([TakeIdList = InIdList, PerTakeCallback = MoveTemp(InCallback), this](const FStopToken& InStopToken) mutable { GetTakesProcessing(TakeIdList, PerTakeCallback, InStopToken); })
```

<a id="sym-478451"></a>

## FFileFootageIngest::GetTakes::__anon0ddb03cb0402

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanCaptureSource/Private/FootageIngest/FileFootageIngest.cpp, строка 243 · function

```
FFileFootageIngest::GetTakes::__anon0ddb03cb0402(const FStopToken& InStopToken)
```

Лямбда AST · строки 243–245

```
242 Захват лямбды — [TakeIdList = InIdList, PerTakeCallback = MoveTemp(InCallback), this]
244 Вызывает GetTakesProcessing(TakeIdList, PerTakeCallback, InStopToken)
```

<a id="sym-478452"></a>

## FFileFootageIngest::AddTakeInfo

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanCaptureSource/Private/FootageIngest/FileFootageIngest.cpp, строка 248 · function

```
void FFileFootageIngest::AddTakeInfo(FMetaHumanTakeInfo && InTakeInfo)
```

AST · строки 248–260

```
250 Объявляет — FScopeLock Lock(&TakeInfoCacheMutex);
251 Вызывает check(!TakeInfoCache.Contains(InTakeInfo.Id))
252 Вызывает TakeInfoCache.Emplace(InTakeInfo.Id, Forward<FMetaHumanTakeInfo>(InTakeInfo))
254 Вызывает TakeProgress.Emplace(InTakeInfo.Id, 0.0f)
255 Вызывает TakeProgressFrameCount.Emplace(InTakeInfo.Id, 0)
256 Вызывает TakeProgressTotalFrames.Emplace(InTakeInfo.Id, 0)
258 Объявляет — FScopeLock ProcessNameLock(&TakeProcessNameMutex);
259 Вызывает TakeProcessName.Emplace(InTakeInfo.Id, FText())
```

<a id="sym-478453"></a>

## FFileFootageIngest::GenerateNewTakeId

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanCaptureSource/Private/FootageIngest/FileFootageIngest.cpp, строка 262 · function

```
TakeId FFileFootageIngest::GenerateNewTakeId()
```

AST · строки 262–265

```
264 Возвращает ++CurrId
```

<a id="sym-478454"></a>

## FFileFootageIngest::GetCachedTakeInfo

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanCaptureSource/Private/FootageIngest/FileFootageIngest.cpp, строка 267 · function

```
FMetaHumanTakeInfo FFileFootageIngest::GetCachedTakeInfo(TakeId InId) const
```

AST · строки 267–271

```
269 Объявляет — FScopeLock Lock(&TakeInfoCacheMutex);
270 Возвращает TakeInfoCache[InId]
```

<a id="sym-478455"></a>

## FFileFootageIngest::ClearTakeInfoCache

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanCaptureSource/Private/FootageIngest/FileFootageIngest.cpp, строка 273 · function

```
int32 FFileFootageIngest::ClearTakeInfoCache()
```

AST · строки 273–287

```
275 Объявляет — FScopeLock Lock(&TakeInfoCacheMutex);
276 Объявляет — int32 PreviousTakeCount = TakeInfoCache.Num();
277 Вызывает TakeInfoCache.Empty()
278 Вызывает TakeIngestStopTokens.Empty()
279 Вызывает TakeProgress.Empty()
280 Вызывает TakeProgressFrameCount.Empty()
281 Вызывает TakeProgressTotalFrames.Empty()
283 Объявляет — FScopeLock ProcessNameLock(&TakeProcessNameMutex);
284 Вызывает TakeProcessName.Empty()
286 Возвращает PreviousTakeCount
```

<a id="sym-478456"></a>

## FFileFootageIngest::CancelProcessing

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanCaptureSource/Private/FootageIngest/FileFootageIngest.cpp, строка 289 · function

```
void FFileFootageIngest::CancelProcessing(const TArray<TakeId> & InIdList)
```

AST · строки 289–320

```
291 Объявляет — bool bShouldCancelPipeline = false;
292 Если (!InIdList.IsEmpty())
294   Перебор — for (TakeId Id : InIdList)
296     Вызывает TakeIngestStopTokens[Id].RequestStop()
298     Если (Id == TakeIdInPipeline)
300       Записывает в bShouldCancelPipeline значение true
304 Иначе
306   Перебор — for (TPair<TakeId, FStopToken> StopToken : TakeIngestStopTokens)
308     Вызывает StopToken.Value.RequestStop()
311   Вызывает FFootageIngest::CancelProcessing(InIdList)
313   Записывает в bShouldCancelPipeline значение true
316 Если (Pipeline.IsRunning() && bShouldCancelPipeline)
318   Вызывает Pipeline.Cancel()
```

<a id="sym-478457"></a>

## FFileFootageIngest::RunPipeline

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanCaptureSource/Private/FootageIngest/FileFootageIngest.cpp, строка 322 · function

```
TResult<void,FMetaHumanCaptureError> FFileFootageIngest::RunPipeline(const FStopToken & InStopToken,TakeId InTakeId,bool bInShouldRunMultiThreaded)
```

AST · строки 322–358

```
324 Объявляет — TResult<void, FMetaHumanCaptureError> Result = ResultOk;
326 Объявляет — UE::MetaHuman::Pipeline::FFrameComplete OnFrameComplete;
327 Объявляет — UE::MetaHuman::Pipeline::FProcessComplete OnProcessComplete;
329 Вызывает OnFrameComplete.AddRaw(this, &FFileFootageIngest::FrameComplete, InTakeId)
330 Вызывает OnProcessComplete.AddRaw(this, &FFileFootageIngest::ProcessComplete, TRetainedRef<TResult<void, FMetaHumanCaptureError>>(Result))
332 Объявляет — UE::MetaHuman::Pipeline::FPipelineRunParameters PipelineRunParameters;
333 Если (bInShouldRunMultiThreaded)
335   Вызывает PipelineRunParameters.SetMode(UE::MetaHuman::Pipeline::EPipelineMode::PushSyncNodes)
337 Иначе
339   Вызывает PipelineRunParameters.SetMode(UE::MetaHuman::Pipeline::EPipelineMode::PushSync)
342 Вызывает PipelineRunParameters.SetOnFrameComplete(OnFrameComplete)
343 Вызывает PipelineRunParameters.SetOnProcessComplete(OnProcessComplete)
344 Вызывает PipelineRunParameters.SetRestrictStartingToGameThread(false)
347 Записывает в TakeIdInPipeline значение InTakeId
348 Вызывает Pipeline.Run(PipelineRunParameters)
350 Если (InStopToken.IsStopRequested() && Result.IsValid())
352   Записывает в Result значение FMetaHumanCaptureError(EMetaHumanCaptureError::AbortedByUser)
355 Записывает в TakeIdInPipeline значение INVALID_ID
357 Возвращает Result
```

<a id="sym-478458"></a>

## FFileFootageIngest::FrameComplete

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanCaptureSource/Private/FootageIngest/FileFootageIngest.cpp, строка 360 · function

```
void FFileFootageIngest::FrameComplete(TSharedPtr<UE::MetaHuman::Pipeline::FPipelineData> InPipelineData,TakeId InTakeId)
```

AST · строки 360–372

```
362 Операция — TakeProgressFrameCount[InTakeId]++
364 Если (TakeProgressTotalFrames[InTakeId] > 0)
366   Вызывает TakeProgress[InTakeId].store(float(TakeProgressFrameCount[InTakeId]) / TakeProgressTotalFrames[InTakeId], std::memory_order_relaxed)
368 Иначе
370   Вызывает TakeProgress[InTakeId].store(0.0f, std::memory_order_relaxed)
```

<a id="sym-478459"></a>

## FFileFootageIngest::ProcessComplete

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanCaptureSource/Private/FootageIngest/FileFootageIngest.cpp, строка 374 · function

```
void FFileFootageIngest::ProcessComplete(TSharedPtr<UE::MetaHuman::Pipeline::FPipelineData> InPipelineData,TRetainedRef<TResult<void,FMetaHumanCaptureError>> OutResult)
```

AST · строки 374–394

```
376 Объявляет — TResult<void, FMetaHumanCaptureError>& Result = OutResult.Get();
378 Если (InPipelineData->GetExitStatus() != UE::MetaHuman::Pipeline::EPipelineExitStatus::Ok && InPipelineData->GetExitStatus() != UE::MetaHuman::Pipeline::EPipelineExitStatus::Aborted)
381   Объявляет — FText Message = FText::Format(LOCTEXT("IngestError_PipelineError", "An error occurred in the ingest pipeline: {0}"), FText::FromString(InPipelineData->GetErrorMessage()));
382   Записывает в Result значение FMetaHumanCaptureError(EMetaHumanCaptureError::InternalError, Message.ToString())
384   Завершает вызов без значения
387 Если (InPipelineData->GetExitStatus() == UE::MetaHuman::Pipeline::EPipelineExitStatus::Aborted)
389   Записывает в Result значение FMetaHumanCaptureError(EMetaHumanCaptureError::AbortedByUser)
390   Завершает вызов без значения
393 Записывает в Result значение ResultOk
```

<a id="sym-478460"></a>

## FFileFootageIngest::DeleteDataForTake

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanCaptureSource/Private/FootageIngest/FileFootageIngest.cpp, строка 396 · function

```
void FFileFootageIngest::DeleteDataForTake(TakeId InId)
```

AST · строки 396–411

```
398 Объявляет — FScopeLock Lock(&TakeInfoCacheMutex);
399 Вызывает check(TakeInfoCache.Contains(InId))
401 Объявляет — FMetaHumanTakeInfo& TakeInfo = TakeInfoCache[InId];
403 Объявляет — const FString PathToDirectory = TargetIngestBaseDirectory / TakeInfo.OutputDirectory;
404 Объявляет — const FString PathToAssets = TargetIngestBasePackagePath / TakeInfo.OutputDirectory;
406 Вызывает ExecuteFromGameThread(TEXT("TakeDataDeletion"), [PathToAssets, PathToDirectory]() { FIngestAssetCreator::RemoveAssetsByPath(PathToAssets); IFileManager::Get().DeleteDirectory(*PathToDirectory, true, true); })
```

<a id="sym-478461"></a>

## FFileFootageIngest::DeleteDataForTake::__anon0ddb03cb0502

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanCaptureSource/Private/FootageIngest/FileFootageIngest.cpp, строка 407 · function

```
FFileFootageIngest::DeleteDataForTake::__anon0ddb03cb0502()
```

Лямбда AST · строки 407–410

```
406 Захват лямбды — [PathToAssets, PathToDirectory]
408 Вызывает FIngestAssetCreator::RemoveAssetsByPath(PathToAssets)
409 Вызывает IFileManager::Get().DeleteDirectory(*PathToDirectory, true, true)
```

<a id="sym-478462"></a>

## FFileFootageIngest::ReadTakeList

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanCaptureSource/Private/FootageIngest/FileFootageIngest.cpp, строка 413 · function

```
TResult<void,FMetaHumanCaptureError> FFileFootageIngest::ReadTakeList(const FStopToken & InStopToken)
```

AST · строки 413–451

```
415 Объявляет — TResult<void, FMetaHumanCaptureError> Result = ResultOk;
416 Объявляет — TakeId NextTakeId = GenerateNewTakeId();
417 Объявляет — bool bIterationResult = IFileManager::Get().IterateDirectoryRecursively(*InputDirectory, [&](const TCHAR* InFileNameOrDirectory, bool bInIsDirectory) { if (InStopToken.IsStopRequested()) { Result = FMetaHumanCaptureError(EMetaHumanCaptureError::AbortedByUser); return false; } if (!bInIsDirectory) { FString FullFilePath(InFileNameOrDirectory); if (FPaths::GetPathLeaf(FullFilePath).Equals(TEXT("take.json"))) { FMetaHumanTakeInfo TakeInfo = ReadTake(FullFilePath, InStopToken, NextTakeId); AddTakeInfo(MoveTemp(TakeInfo)); PublishEvent<FNewTakesAddedEvent>(NextTakeId); NextTakeId = GenerateNewTakeId(); } } return true; });
441 Если (Result.IsError())
443   Возвращает Result
445 Иначе
445   Если (bIterationResult)
447     Возвращает FMetaHumanCaptureError(EMetaHumanCaptureError::InvalidArguments, "Invalid path to the takes directory.")
450 Возвращает ResultOk
```

<a id="sym-478463"></a>

## FFileFootageIngest::ReadTakeList::__anon0ddb03cb0602

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanCaptureSource/Private/FootageIngest/FileFootageIngest.cpp, строка 418 · function

```
FFileFootageIngest::ReadTakeList::__anon0ddb03cb0602(const TCHAR* InFileNameOrDirectory, bool bInIsDirectory)
```

Лямбда AST · строки 418–439

```
417 Захват лямбды — [&]
419 Если (InStopToken.IsStopRequested())
421   Записывает в Result значение FMetaHumanCaptureError(EMetaHumanCaptureError::AbortedByUser)
422   Возвращает false
425 Если (!bInIsDirectory)
427   Объявляет — FString FullFilePath(InFileNameOrDirectory);
429   Если (FPaths::GetPathLeaf(FullFilePath).Equals(TEXT("take.json")))
431     Объявляет — FMetaHumanTakeInfo TakeInfo = ReadTake(FullFilePath, InStopToken, NextTakeId);
432     Вызывает AddTakeInfo(MoveTemp(TakeInfo))
433     Вызывает PublishEvent<FNewTakesAddedEvent>(NextTakeId)
434     Записывает в NextTakeId значение GenerateNewTakeId()
438 Возвращает true
```

<a id="sym-478464"></a>

## FFileFootageIngest::FFileFootageIngest

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanCaptureSource/Private/FootageIngest/FileFootageIngest.h, строка 20 · prototype

```
FFileFootageIngest::FFileFootageIngest(const FString & InInputDirectory)
```

Вхождение вызова · строки 20–20

```
20 В теле другой функции вызывается FFileFootageIngest(const FString& InInputDirectory). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-478465"></a>

## FFileFootageIngest::~FFileFootageIngest

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanCaptureSource/Private/FootageIngest/FileFootageIngest.h, строка 21 · prototype

```
FFileFootageIngest::~FFileFootageIngest()
```

[Разбор связанной реализации](symbols-0479.md#sym-478439)

<a id="sym-478466"></a>

## FFileFootageIngest::Startup

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanCaptureSource/Private/FootageIngest/FileFootageIngest.h, строка 24 · prototype

```
void FFileFootageIngest::Startup(ETakeIngestMode InMode)
```

[Разбор связанной реализации](symbols-0479.md#sym-478440)

Комментарий исходника

```
~ FFootageIngest interface
```

<a id="sym-478467"></a>

## FFileFootageIngest::Shutdown

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanCaptureSource/Private/FootageIngest/FileFootageIngest.h, строка 25 · prototype

```
void FFileFootageIngest::Shutdown()
```

[Разбор связанной реализации](symbols-0479.md#sym-478443)

<a id="sym-478468"></a>

## FFileFootageIngest::GetNumTakes

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanCaptureSource/Private/FootageIngest/FileFootageIngest.h, строка 26 · prototype

```
int32 FFileFootageIngest::GetNumTakes() const
```

[Разбор связанной реализации](symbols-0479.md#sym-478444)

<a id="sym-478469"></a>

## FFileFootageIngest::GetTakeIds

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanCaptureSource/Private/FootageIngest/FileFootageIngest.h, строка 27 · prototype

```
TArray<TakeId> FFileFootageIngest::GetTakeIds() const
```

[Разбор связанной реализации](symbols-0479.md#sym-478445)

<a id="sym-478470"></a>

## FFileFootageIngest::GetTakeInfo

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanCaptureSource/Private/FootageIngest/FileFootageIngest.h, строка 28 · prototype

```
FMetaHumanTakeInfo FFileFootageIngest::GetTakeInfo(TakeId InId) const
```

[Разбор связанной реализации](symbols-0479.md#sym-478446)

<a id="sym-478471"></a>

## FFileFootageIngest::GetTakes

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanCaptureSource/Private/FootageIngest/FileFootageIngest.h, строка 29 · prototype

```
void FFileFootageIngest::GetTakes(const TArray<TakeId> & InIdList,TPerTakeCallback<void> InCallback)
```

[Разбор связанной реализации](symbols-0479.md#sym-478450)

<a id="sym-478472"></a>

## FFileFootageIngest::RefreshTakeListAsync

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanCaptureSource/Private/FootageIngest/FileFootageIngest.h, строка 30 · prototype

```
void FFileFootageIngest::RefreshTakeListAsync(TCallback<void> InCallback)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 40](symbols-0479.md#sym-478396)

<a id="sym-478473"></a>

## FFileFootageIngest::CancelProcessing

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanCaptureSource/Private/FootageIngest/FileFootageIngest.h, строка 31 · prototype

```
void FFileFootageIngest::CancelProcessing(const TArray<TakeId> & InIdList)
```

[Разбор связанной реализации](symbols-0479.md#sym-478456)

<a id="sym-478474"></a>

## FFileFootageIngest::ReadTake

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanCaptureSource/Private/FootageIngest/FileFootageIngest.h, строка 45 · prototype

```
FMetaHumanTakeInfo FFileFootageIngest::ReadTake(const FString & InFilePath,const FStopToken & InStopToken,TakeId InNewTakeId)
```

Явное объявление · строки 45–45

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-478475"></a>

## FFileFootageIngest::CreateAssets

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanCaptureSource/Private/FootageIngest/FileFootageIngest.h, строка 46 · prototype

```
TResult<void,FMetaHumanCaptureError> FFileFootageIngest::CreateAssets(const FMetaHumanTakeInfo & InTakeInfo,const FStopToken & InStopToken,FCreateAssetsData & OutCreateAssetsData)
```

Явное объявление · строки 46–46

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-478476"></a>

## FFileFootageIngest::AddTakeInfo

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanCaptureSource/Private/FootageIngest/FileFootageIngest.h, строка 48 · prototype

```
void FFileFootageIngest::AddTakeInfo(FMetaHumanTakeInfo && InTakeInfo)
```

[Разбор связанной реализации](symbols-0479.md#sym-478452)

<a id="sym-478477"></a>

## FFileFootageIngest::GetCachedTakeInfo

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanCaptureSource/Private/FootageIngest/FileFootageIngest.h, строка 49 · prototype

```
FMetaHumanTakeInfo FFileFootageIngest::GetCachedTakeInfo(TakeId InId) const
```

[Разбор связанной реализации](symbols-0479.md#sym-478454)

<a id="sym-478478"></a>

## FFileFootageIngest::ClearTakeInfoCache

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanCaptureSource/Private/FootageIngest/FileFootageIngest.h, строка 50 · prototype

```
int32 FFileFootageIngest::ClearTakeInfoCache()
```

[Разбор связанной реализации](symbols-0479.md#sym-478455)

<a id="sym-478479"></a>

## FFileFootageIngest::FrameComplete

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanCaptureSource/Private/FootageIngest/FileFootageIngest.h, строка 55 · prototype

```
void FFileFootageIngest::FrameComplete(TSharedPtr<UE::MetaHuman::Pipeline::FPipelineData> InPipelineData,TakeId InId)
```

[Разбор связанной реализации](symbols-0479.md#sym-478458)

<a id="sym-478480"></a>

## FFileFootageIngest::ProcessComplete

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanCaptureSource/Private/FootageIngest/FileFootageIngest.h, строка 56 · prototype

```
void FFileFootageIngest::ProcessComplete(TSharedPtr<UE::MetaHuman::Pipeline::FPipelineData> InPipelineData,TRetainedRef<TResult<void,FMetaHumanCaptureError>> OutResult)
```

[Разбор связанной реализации](symbols-0479.md#sym-478459)

<a id="sym-478481"></a>

## FFileFootageIngest::RunPipeline

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanCaptureSource/Private/FootageIngest/FileFootageIngest.h, строка 58 · prototype

```
TResult<void,FMetaHumanCaptureError> FFileFootageIngest::RunPipeline(const FStopToken & InStopToken,TakeId InId,bool bInShouldRunMultiThreaded)
```

[Разбор связанной реализации](symbols-0479.md#sym-478457)

<a id="sym-478482"></a>

## FFileFootageIngest::GetTakesProcessing

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanCaptureSource/Private/FootageIngest/FileFootageIngest.h, строка 59 · prototype

```
void FFileFootageIngest::GetTakesProcessing(const TArray<TakeId> & InTakeIdList,TPerTakeCallback<void> InCallback,const FStopToken & InStopToken)
```

[Разбор связанной реализации](symbols-0479.md#sym-478447)

<a id="sym-478483"></a>

## FFileFootageIngest::DeleteDataForTake

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanCaptureSource/Private/FootageIngest/FileFootageIngest.h, строка 63 · prototype

```
void FFileFootageIngest::DeleteDataForTake(TakeId InTakeIndex)
```

[Разбор связанной реализации](symbols-0479.md#sym-478460)

<a id="sym-478484"></a>

## FFileFootageIngest::GenerateNewTakeId

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanCaptureSource/Private/FootageIngest/FileFootageIngest.h, строка 64 · prototype

```
TakeId FFileFootageIngest::GenerateNewTakeId()
```

[Разбор связанной реализации](symbols-0479.md#sym-478453)

<a id="sym-478485"></a>

## FFileFootageIngest::ReadTakeList

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanCaptureSource/Private/FootageIngest/FileFootageIngest.h, строка 66 · prototype

```
TResult<void,FMetaHumanCaptureError> FFileFootageIngest::ReadTakeList(const FStopToken & InStopToken)
```

[Разбор связанной реализации](symbols-0479.md#sym-478462)

<a id="sym-478486"></a>

## FFootageIngest::FFootageIngest

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanCaptureSource/Private/FootageIngest/FootageIngest.cpp, строка 30 · function

```
PRAGMA_DISABLE_DEPRECATION_WARNINGS FFootageIngest::FFootageIngest()
```

AST · строки 30–38

```
32 Вызывает RegisterEvent(FTakeListResetEvent::Name)
33 Вызывает RegisterEvent(FNewTakesAddedEvent::Name)
34 Вызывает RegisterEvent(FThumbnailChangedEvent::Name)
35 Вызывает RegisterEvent(FConnectionChangedEvent::Name)
36 Вызывает RegisterEvent(FRecordingStatusChangedEvent::Name)
37 Вызывает RegisterEvent(FTakesRemovedEvent::Name)
```

<a id="sym-478487"></a>

## FFootageIngest::~FFootageIngest

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanCaptureSource/Private/FootageIngest/FootageIngest.cpp, строка 40 · prototype

```
FFootageIngest::~FFootageIngest()
```

Явное объявление · строки 40–40

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-478488"></a>

## FFootageIngest::Startup

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanCaptureSource/Private/FootageIngest/FootageIngest.cpp, строка 42 · function

```
void FFootageIngest::Startup(ETakeIngestMode InMode)
```

Выполняет присваивание Mode из InMode. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 42–45

```
44 Записывает в Mode значение InMode
```

<a id="sym-478489"></a>

## FFootageIngest::SetTargetPath

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanCaptureSource/Private/FootageIngest/FootageIngest.cpp, строка 47 · function

```
void FFootageIngest::SetTargetPath(const FString & InTargetIngestDirectory,const FString & InTargetPackagePath)
```

AST · строки 47–53

```
49 Записывает в TargetIngestBaseDirectory значение InTargetIngestDirectory
50 Записывает в TargetIngestBasePackagePath значение InTargetPackagePath
52 Вызывает FPaths::NormalizeDirectoryName(TargetIngestBaseDirectory)
```

<a id="sym-478490"></a>

## FFootageIngest::IsProcessing

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanCaptureSource/Private/FootageIngest/FootageIngest.cpp, строка 55 · function

```
bool FFootageIngest::IsProcessing() const
```

AST · строки 55–58

```
57 Возвращает ProcessTakesAsyncTask.IsValid() && !ProcessTakesAsyncTask->IsDone()
```

<a id="sym-478491"></a>

## FFootageIngest::CancelProcessing

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanCaptureSource/Private/FootageIngest/FootageIngest.cpp, строка 60 · function

```
void FFootageIngest::CancelProcessing(const TArray<TakeId> &)
```

AST · строки 60–70

```
65 Если (IsProcessing())
67   Вызывает ProcessTakesAsyncTask->Abort()
68   Записывает в bCancelAllRequested значение true
```

<a id="sym-478492"></a>

## FFootageIngest::IsCancelling

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanCaptureSource/Private/FootageIngest/FootageIngest.cpp, строка 72 · function

```
bool FFootageIngest::IsCancelling() const
```

AST · строки 72–75

```
74 Возвращает bCancelAllRequested
```

<a id="sym-478493"></a>

## FFootageIngest::GetTaskProgress

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanCaptureSource/Private/FootageIngest/FootageIngest.cpp, строка 77 · function

```
float FFootageIngest::GetTaskProgress(TakeId InId) const
```

AST · строки 77–85

```
79 Если (IsProcessing())
81   Возвращает TakeProgress[InId].load(std::memory_order_relaxed)
84 Возвращает 0.0f
```

<a id="sym-478494"></a>

## FFootageIngest::GetTaskName

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanCaptureSource/Private/FootageIngest/FootageIngest.cpp, строка 87 · function

```
FText FFootageIngest::GetTaskName(TakeId InId) const
```

AST · строки 87–96

```
89 Если (IsProcessing())
91   Объявляет — FScopeLock Lock(&TakeProcessNameMutex);
92   Возвращает TakeProcessName[InId]
95 Возвращает FText()
```

<a id="sym-478495"></a>

## FFootageIngest::Tick

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanCaptureSource/Private/FootageIngest/FootageIngest.cpp, строка 98 · function

```
bool FFootageIngest::Tick(float InDeltaTime)
```

AST · строки 98–102

```
100 Вызывает ProcessTakesFinished()
101 Возвращает true
```

<a id="sym-478496"></a>

## FFootageIngest::OnGetTakesFinished

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanCaptureSource/Private/FootageIngest/FootageIngest.cpp, строка 104 · function

```
IFootageIngestAPI::FOnGetTakesFinished & FFootageIngest::OnGetTakesFinished()
```

Границы Ctags · строки 104–107

```
106 Возвращает OnGetTakesFinishedDelegate
```

<a id="sym-478497"></a>

## FFootageIngest::TakeDurationExceedsLimit

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanCaptureSource/Private/FootageIngest/FootageIngest.cpp, строка 109 · function

```
TOptional<FText> FFootageIngest::TakeDurationExceedsLimit(const float InDurationInSeconds)
```

AST · строки 109–130

```
111 Объявляет — IConsoleVariable* CVar = IConsoleManager::Get().FindConsoleVariable(TEXT("au.SoundWaveImportLengthLimitInSeconds"));
112 Если (CVar)
114   Объявляет — static constexpr float Unlimited = -1.f;
115   Объявляет — float Limit = CVar->GetFloat();
117   Если (!FMath::IsNearlyEqual(Limit, Unlimited) && FMath::IsNegativeOrNegativeZero(Limit - InDurationInSeconds))
119     Объявляет — const FText Message = LOCTEXT("IngestError_TakeDurationExceedsLimit", "Take duration ({0} seconds) exceeds allowed limit ({1} seconds).");
121     Объявляет — FNumberFormattingOptions Options;
122     Записывает в Options.MaximumFractionalDigits значение 2
123     Записывает в Options.MinimumFractionalDigits значение 2
125     Возвращает FText::Format(Message, FText::AsNumber(InDurationInSeconds, &Options), FText::AsNumber(Limit, &Options))
129 Возвращает {}
```

<a id="sym-478498"></a>

## FFootageIngest::ProcessTakes

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanCaptureSource/Private/FootageIngest/FootageIngest.cpp, строка 132 · function

```
void FFootageIngest::ProcessTakes(FAbortableAsyncTask::FTaskFunction InProcessTakesFunction)
```

AST · строки 132–150

```
134 Записывает в ProcessTakesAsyncTask значение MakeUnique<FAbortableAsyncTask>(InProcessTakesFunction)
136 Выбор ветви — switch (Mode)
138   Ветка ETakeIngestMode::Async
139     Вызывает ProcessTakesAsyncTask->StartAsync()
140     Выходит из ближайшего цикла или switch — break;
142   Ветка ETakeIngestMode::Blocking
143     Вызывает ProcessTakesAsyncTask->StartSync()
144     Вызывает ProcessTakesFinished()
145     Выходит из ближайшего цикла или switch — break;
147   Ветка default
148     Выходит из ближайшего цикла или switch — break;
```

<a id="sym-478499"></a>

## FFootageIngest::ProcessTakesFinished

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanCaptureSource/Private/FootageIngest/FootageIngest.cpp, строка 152 · function

```
void FFootageIngest::ProcessTakesFinished()
```

AST · строки 152–175

```
154 Если (ProcessTakesAsyncTask.IsValid() && ProcessTakesAsyncTask->IsDone())
156   Вызывает ProcessTakesAsyncTask.Reset()
158   Объявляет — TArray<FMetaHumanTake> IngestedTakes;
160   Если (!bCancelAllRequested)
162     Объявляет — FScopeLock Lock(&CurrentIngestedTakeMutex);
163     Записывает в IngestedTakes значение MoveTemp(CurrentIngestedTakes)
166   Вызывает OnGetTakesFinishedDelegate.ExecuteIfBound(IngestedTakes)
167   Вызывает ClearTakesFromIngestCache()
170   Если (bCancelAllRequested)
172     Записывает в bCancelAllRequested значение false
```

<a id="sym-478500"></a>

## FFootageIngest::RemoveTakeFromIngestCache

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanCaptureSource/Private/FootageIngest/FootageIngest.cpp, строка 177 · function

```
void FFootageIngest::RemoveTakeFromIngestCache(const TakeId InId)
```

AST · строки 177–190

```
179 Объявляет — FScopeLock Lock(&CurrentIngestedTakeMutex);
181 Объявляет — const int32 TakeToRemove = CurrentIngestedTakes.IndexOfByPredicate([InId](const FMetaHumanTake& InTake) { return InId == InTake.TakeId; });
186 Если (TakeToRemove != INDEX_NONE)
188   Вызывает CurrentIngestedTakes.RemoveAt(TakeToRemove)
```

<a id="sym-478501"></a>

## FFootageIngest::RemoveTakeFromIngestCache::__anonc304d6cb0102

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanCaptureSource/Private/FootageIngest/FootageIngest.cpp, строка 182 · function

```
FFootageIngest::RemoveTakeFromIngestCache::__anonc304d6cb0102(const FMetaHumanTake& InTake)
```

Лямбда AST · строки 182–184

```
181 Захват лямбды — [InId]
183 Возвращает InId == InTake.TakeId
```

<a id="sym-478502"></a>

## FFootageIngest::ClearTakesFromIngestCache

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanCaptureSource/Private/FootageIngest/FootageIngest.cpp, строка 192 · function

```
void FFootageIngest::ClearTakesFromIngestCache()
```

AST · строки 192–196

```
194 Объявляет — FScopeLock Lock(&CurrentIngestedTakeMutex);
195 Вызывает CurrentIngestedTakes.Empty()
```

<a id="sym-478503"></a>

## FFootageIngest::FFootageIngest

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanCaptureSource/Private/FootageIngest/FootageIngest.h, строка 21 · prototype

```
FFootageIngest::FFootageIngest()
```

[Разбор связанной реализации](symbols-0479.md#sym-478486)

<a id="sym-478504"></a>

## FFootageIngest::~FFootageIngest

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanCaptureSource/Private/FootageIngest/FootageIngest.h, строка 22 · prototype

```
FFootageIngest::~FFootageIngest()
```

[Разбор связанной реализации](symbols-0479.md#sym-478487)

<a id="sym-478505"></a>

## FFootageIngest::Startup

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanCaptureSource/Private/FootageIngest/FootageIngest.h, строка 26 · prototype

```
PRAGMA_DISABLE_DEPRECATION_WARNINGS void FFootageIngest::Startup(ETakeIngestMode InMode)
```

[Разбор связанной реализации](symbols-0479.md#sym-478488)

<a id="sym-478506"></a>

## FFootageIngest::IsProcessing

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanCaptureSource/Private/FootageIngest/FootageIngest.h, строка 28 · prototype

```
PRAGMA_ENABLE_DEPRECATION_WARNINGS bool FFootageIngest::IsProcessing() const
```

[Разбор связанной реализации](symbols-0479.md#sym-478490)

<a id="sym-478507"></a>

## FFootageIngest::CancelProcessing

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanCaptureSource/Private/FootageIngest/FootageIngest.h, строка 29 · prototype

```
void FFootageIngest::CancelProcessing(const TArray<TakeId> & InIdList)
```

[Разбор связанной реализации](symbols-0479.md#sym-478491)

<a id="sym-478508"></a>

## FFootageIngest::IsCancelling

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanCaptureSource/Private/FootageIngest/FootageIngest.h, строка 30 · prototype

```
bool FFootageIngest::IsCancelling() const
```

[Разбор связанной реализации](symbols-0479.md#sym-478492)

<a id="sym-478509"></a>

## FFootageIngest::GetTaskProgress

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanCaptureSource/Private/FootageIngest/FootageIngest.h, строка 31 · prototype

```
float FFootageIngest::GetTaskProgress(TakeId InId) const
```

[Разбор связанной реализации](symbols-0479.md#sym-478493)

<a id="sym-478510"></a>

## FFootageIngest::GetTaskName

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanCaptureSource/Private/FootageIngest/FootageIngest.h, строка 32 · prototype

```
FText FFootageIngest::GetTaskName(TakeId InId) const
```

[Разбор связанной реализации](symbols-0479.md#sym-478494)

<a id="sym-478511"></a>

## FFootageIngest::SetTargetPath

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanCaptureSource/Private/FootageIngest/FootageIngest.h, строка 33 · prototype

```
void FFootageIngest::SetTargetPath(const FString & InTargetIngestDirectory,const FString & InTargetPackagePath)
```

[Разбор связанной реализации](symbols-0479.md#sym-478489)

<a id="sym-478512"></a>

## FFootageIngest::Tick

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanCaptureSource/Private/FootageIngest/FootageIngest.h, строка 36 · prototype

```
bool FFootageIngest::Tick(float InDeltaTime)
```

[Разбор связанной реализации](symbols-0479.md#sym-478495)

Комментарий исходника

```
~ FTSTickerObjectBase interface
```

<a id="sym-478513"></a>

## FFootageIngest::OnGetTakesFinished

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanCaptureSource/Private/FootageIngest/FootageIngest.h, строка 38 · prototype

```
FOnGetTakesFinished & FFootageIngest::OnGetTakesFinished()
```

[Разбор связанной реализации](symbols-0479.md#sym-478496)

<a id="sym-478514"></a>

## FFootageIngest::ExecuteFromGameThread

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanCaptureSource/Private/FootageIngest/FootageIngest.h, строка 43 · function

```
void FFootageIngest::ExecuteFromGameThread(const FString & InName,Functor && InFunctor)
```

AST · строки 43–53

```
45 Если (IsInGameThread())
47   Вызывает InFunctor()
49 Иначе
51   Вызывает ExecuteOnGameThread(*InName, MoveTemp(InFunctor))
```

<a id="sym-478515"></a>

## FFootageIngest::ProcessTakes

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanCaptureSource/Private/FootageIngest/FootageIngest.h, строка 61 · prototype

```
void FFootageIngest::ProcessTakes(FAbortableAsyncTask::FTaskFunction InProcessTakesFunction)
```

[Разбор связанной реализации](symbols-0479.md#sym-478498)

Комментарий исходника

```
@brief Runs a function to process takes.
	This can be called by derived classes to run a function in either blocking or async modes.
@param InTaskType The type of task to be executed. Used to call the appropriate delegates when the task finishes executing
@param InProcessTakesFunction A callable to process takes. It receives an abort flag as a parameter that should be checked
							 by implementations that indicates the user requested the task to be cancelled.
```

<a id="sym-478516"></a>

## FFootageIngest::TakeDurationExceedsLimit

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanCaptureSource/Private/FootageIngest/FootageIngest.h, строка 62 · prototype

```
TOptional<FText> FFootageIngest::TakeDurationExceedsLimit(float InDurationInSeconds)
```

[Разбор связанной реализации](symbols-0479.md#sym-478497)

<a id="sym-478517"></a>

## FFootageIngest::ProcessTakesFinished

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanCaptureSource/Private/FootageIngest/FootageIngest.h, строка 69 · prototype

```
void FFootageIngest::ProcessTakesFinished()
```

[Разбор связанной реализации](symbols-0479.md#sym-478499)

Комментарий исходника

```
@brief Called after a process takes task finishes, being it blocking or async.
	Calls delegates to notify observers that the task has finished
```

<a id="sym-478518"></a>

## FFootageIngest::RemoveTakeFromIngestCache

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanCaptureSource/Private/FootageIngest/FootageIngest.h, строка 91 · prototype

```
void FFootageIngest::RemoveTakeFromIngestCache(const TakeId InId)
```

[Разбор связанной реализации](symbols-0479.md#sym-478500)

<a id="sym-478519"></a>

## FFootageIngest::ClearTakesFromIngestCache

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanCaptureSource/Private/FootageIngest/FootageIngest.h, строка 92 · prototype

```
void FFootageIngest::ClearTakesFromIngestCache()
```

[Разбор связанной реализации](symbols-0479.md#sym-478502)

<a id="sym-478520"></a>

## FHMCArchiveIngest::FHMCArchiveIngest

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanCaptureSource/Private/FootageIngest/HMCArchiveIngest.cpp, строка 31 · function

```
PRAGMA_DISABLE_DEPRECATION_WARNINGS FHMCArchiveIngest::FHMCArchiveIngest(const FString & InInputDirectory,bool bInShouldCompressDepthFiles,bool bInCopyImagesToProject,TRange<float> InDepthDistance,EMetaHumanCaptureDepthPrecisionType InDepthPrecision,EMetaHumanCaptureDepthResolutionType InDepthResolution)
```

AST · строки 31–41

```
37 Инициализирует — : FStereoReconstructionSystemIngest(InInputDirectory, bInShouldCompressDepthFiles, bInCopyImagesToProject, InDepthDistance, InDepthPrecision, InDepthResolution)
39 Записывает в CameraCount значение 2
40 Записывает в Type значение TEXT("HMC")
```

<a id="sym-478521"></a>

## FHMCArchiveIngest::~FHMCArchiveIngest

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanCaptureSource/Private/FootageIngest/HMCArchiveIngest.cpp, строка 43 · prototype

```
FHMCArchiveIngest::~FHMCArchiveIngest()
```

Явное объявление · строки 43–43

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-478522"></a>

## FHMCArchiveIngest::IngestFiles

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanCaptureSource/Private/FootageIngest/HMCArchiveIngest.cpp, строка 45 · function

```
TResult<void,FMetaHumanCaptureError> FHMCArchiveIngest::IngestFiles(const FStopToken & InStopToken,const FMetaHumanTakeInfo & InTakeInfo,const FCubicTakeInfo & InCubicTakeInfo,const FCameraContextMap & InCameraContextMap,const TMap<FString,FCubicCameraInfo> & InTakeCameraCalibrations,FCameraCalibration & OutDepthCameraCalibration)
```

AST · строки 45–254

```
52 Объявляет — TArray<FText> Warnings;
54 Объявляет — const FString BasePath = TargetIngestBaseDirectory / InTakeInfo.OutputDirectory;
56 Объявляет — TArray<TSharedPtr<UE::MetaHuman::Pipeline::FUEImageLoadNode>> Load;
58 Объявляет — int32 DepthGenerateNodeCount = 2;
59 Перебор — for (const TPair<FString, FCubicCameraInfo>& Elem : InTakeCameraCalibrations)
61   Объявляет — const int32 ImageRes = Elem.Value.Calibration.ImageSize.X * Elem.Value.Calibration.ImageSize.Y;
62   Если (ImageRes > MaxStandardHMCImageSize)
64     Записывает в DepthGenerateNodeCount значение 1
65     Вызывает UE_LOGF(LogMetaHumanCaptureSource, Warning, "Image resolution of %i is larger than the expected maximum size for the MetaHuman plugin (1536 x 2048). Image sequence ingest will be slow and may run out of graphics memory.", ImageRes)
67     Выходит из ближайшего цикла или switch — break;
69   Если (CVarForceSingleThreadedStereoReconstruction.GetValueOnAnyThread())
71     Записывает в DepthGenerateNodeCount значение 1
72     Вызывает UE_LOGF(LogMetaHumanCaptureSource, Warning, "CVar mh.CaptureSource.ForceSingleThreadedStereoReconstruction is set; stereo HMC reconstruction will be run in a single thread of execution.")
73     Выходит из ближайшего цикла или switch — break;
77 Объявляет — TSharedPtr<UE::MetaHuman::Pipeline::FAsyncNode<UE::MetaHuman::Pipeline::FDepthGenerateNode>> GenerateDepths = Pipeline.MakeNode<UE::MetaHuman::Pipeline::FAsyncNode<UE::MetaHuman::Pipeline::FDepthGenerateNode>>(DepthGenerateNodeCount, TEXT("GenerateDepths"));
79 Объявляет — TSharedPtr<UE::MetaHuman::Pipeline::FDepthResizeNode> ResizeDepth;
80 Объявляет — TSharedPtr<UE::MetaHuman::Pipeline::FDepthQuantizeNode> QuantizeDepth;
81 Объявляет — TSharedPtr<UE::MetaHuman::Pipeline::FAsyncNode<UE::MetaHuman::Pipeline::FDepthSaveNode>> SaveDepths = Pipeline.MakeNode<UE::MetaHuman::Pipeline::FAsyncNode<UE::MetaHuman::Pipeline::FDepthSaveNode>>(DepthSaveNodeCount, TEXT("SaveDepths"));
83 Объявляет — TArray<TSharedPtr<UE::MetaHuman::Pipeline::FCopyImagesNode>> Copy;
85 Объявляет — int32 NodeIndex = 0;
87 Перебор — for (const TPair<FString, FCubicCameraInfo>& Elem : InTakeCameraCalibrations)
89   Объявляет — FString LoadNodeName = FString::Format(TEXT("Load{0}"), { NodeIndex });
90   Объявляет — TSharedPtr<UE::MetaHuman::Pipeline::FUEImageLoadNode> LoadNode = Pipeline.MakeNode<UE::MetaHuman::Pipeline::FUEImageLoadNode>(LoadNodeName);
92   Объявляет — UE::MetaHuman::FFrameNumberTransformer FrameNumberTransformer(InCameraContextMap[Elem.Key].FrameOffset);
93   Записывает в LoadNode->FramePathResolver значение MakeUnique<UE::MetaHuman::FFramePathResolver>(InCameraContextMap[Elem.Key].FramesPath, MoveTemp(FrameNumberTransformer))
95   Вызывает Load.Add(MoveTemp(LoadNode))
97   Перебор — for (TSharedPtr<UE::MetaHuman::Pipeline::FDepthGenerateNode> GenerateDepth : GenerateDepths->GetNodes())
99     Вызывает GenerateDepth->Calibrations.Add(Elem.Value.Calibration)
102   Если (bCopyImagesToProject)
104     Объявляет — const FString FramePath = BasePath / Elem.Key;
106     Объявляет — FString CopyNodeName = FString::Format(TEXT("Copy{0}"), { NodeIndex });
107     Объявляет — TSharedPtr<UE::MetaHuman::Pipeline::FCopyImagesNode> CopyNode = Pipeline.MakeNode<UE::MetaHuman::Pipeline::FCopyImagesNode>(CopyNodeName);
109     Записывает в CopyNode->InputFilePath значение InCameraContextMap[Elem.Key].FramesPath
110     Записывает в CopyNode->OutputDirectoryPath значение FramePath
111     Записывает в CopyNode->FrameNumberOffset значение InCameraContextMap[Elem.Key].FrameOffset
113     Вызывает Copy.Add(MoveTemp(CopyNode))
116   Операция — ++NodeIndex
119 Перебор — for (TSharedPtr<UE::MetaHuman::Pipeline::FDepthGenerateNode> GenerateDepth : GenerateDepths->GetNodes())
121   Записывает в GenerateDepth->DistanceRange значение DepthDistance
124 Объявляет — const FString DepthDirectory = BasePath / TEXT("Depth");
126 Перебор — for (TSharedPtr<UE::MetaHuman::Pipeline::FDepthSaveNode> SaveDepthNode : SaveDepths->GetNodes())
128   Записывает в SaveDepthNode->FilePath значение DepthDirectory / TEXT("%06d.exr")
129   Записывает в SaveDepthNode->FrameNumberOffset значение 1
130   Записывает в SaveDepthNode->bShouldCompressFiles значение bShouldCompressDepthFiles
133 Если (bCopyImagesToProject)
135   Вызывает Pipeline.MakeConnection(Load[0], Copy[0])
136   Вызывает Pipeline.MakeConnection(Load[1], Copy[1])
138   Вызывает Pipeline.MakeConnection(Copy[0], GenerateDepths, 0, 0)
139   Вызывает Pipeline.MakeConnection(Copy[1], GenerateDepths, 0, 1)
141 Иначе
143   Вызывает Pipeline.MakeConnection(Load[0], GenerateDepths, 0, 0)
144   Вызывает Pipeline.MakeConnection(Load[1], GenerateDepths, 0, 1)
147 Объявляет — TSharedPtr<UE::MetaHuman::Pipeline::FNode> PreviousNode = GenerateDepths;
149 Если (DepthResolution != EMetaHumanCaptureDepthResolutionType::Full)
151   Записывает в ResizeDepth значение Pipeline.MakeNode<UE::MetaHuman::Pipeline::FDepthResizeNode>("Resize")
153   Выбор ветви — switch (DepthResolution)
155     Ветка EMetaHumanCaptureDepthResolutionType::Half
156       Записывает в ResizeDepth->Factor значение 2
157       Выходит из ближайшего цикла или switch — break;
159     Ветка EMetaHumanCaptureDepthResolutionType::Quarter
160       Записывает в ResizeDepth->Factor значение 4
161       Выходит из ближайшего цикла или switch — break;
163     Ветка default
164       Вызывает check(false)
167   Вызывает Pipeline.MakeConnection(PreviousNode, ResizeDepth)
168   Записывает в PreviousNode значение ResizeDepth
171 Если (DepthPrecision != EMetaHumanCaptureDepthPrecisionType::Full)
173   Записывает в QuantizeDepth значение Pipeline.MakeNode<UE::MetaHuman::Pipeline::FDepthQuantizeNode>("Quantize")
175   Выбор ветви — switch (DepthPrecision)
177     Ветка EMetaHumanCaptureDepthPrecisionType::Eightieth
178       Записывает в QuantizeDepth->Factor значение 80
179       Выходит из ближайшего цикла или switch — break;
181     Ветка default
182       Вызывает check(false)
185   Вызывает Pipeline.MakeConnection(PreviousNode, QuantizeDepth)
186   Записывает в PreviousNode значение QuantizeDepth
189 Вызывает Pipeline.MakeConnection(PreviousNode, SaveDepths)
191 Объявляет — int32 TheadsRequiredForParallelProcessing = DepthGenerateNodeCount + DepthSaveNodeCount + 2 * InCubicTakeInfo.CameraMap.Num() + 2;
194 Объявляет — const bool bShouldRunMultiThreaded = FTaskGraphInterface::Get().GetNumBackgroundThreads() >= TheadsRequiredForParallelProcessing;
195 Если (!bShouldRunMultiThreaded)
197   Вызывает UE_LOGF(LogMetaHumanCaptureSource, Warning, "Not enough background threads available: required %i, available %i. The HMC ingest pipeline is going to run on a single thread", TheadsRequiredForParallelProcessing, FTaskGraphInterface::Get().GetNumBackgroundThreads())
200 Объявляет — TResult<void, FMetaHumanCaptureError> PipelineResult = RunPipeline(InStopToken, InTakeInfo.Id, bShouldRunMultiThreaded);
201 Если (PipelineResult.IsError())
203   Возвращает PipelineResult.ClaimError()
206 Объявляет — static constexpr int32 DepthCalibrationIndex = 2;
207 Если (!GenerateDepths->GetNodes()[0]->Calibrations.IsValidIndex(DepthCalibrationIndex))
209   Объявляет — FString Message = TEXT("Node failed to provide calibration for the depth camera.");
210   Возвращает FMetaHumanCaptureError(EMetaHumanCaptureError::InternalError, MoveTemp(Message))
213 Записывает в OutDepthCameraCalibration значение GenerateDepths->GetNodes()[0]->Calibrations[DepthCalibrationIndex]
215 Записывает в OutDepthCameraCalibration.CameraId значение TEXT("Depth")
216 Записывает в OutDepthCameraCalibration.CameraType значение FCameraCalibration::Depth
218 Если (ResizeDepth.IsValid())
220   Объявляет — float OrigImageSize = OutDepthCameraCalibration.ImageSize.X;
222   Обновляет OutDepthCameraCalibration.ImageSize.X операцией /= с ResizeDepth->Factor
223   Обновляет OutDepthCameraCalibration.ImageSize.Y операцией /= с ResizeDepth->Factor
224   Обновляет OutDepthCameraCalibration.PrincipalPoint.X операцией /= с ResizeDepth->Factor
225   Обновляет OutDepthCameraCalibration.PrincipalPoint.Y операцией /= с ResizeDepth->Factor
227   Объявляет — float FocalScale = OrigImageSize / OutDepthCameraCalibration.ImageSize.X;
229   Обновляет OutDepthCameraCalibration.FocalLength.X операцией /= с FocalScale
230   Обновляет OutDepthCameraCalibration.FocalLength.Y операцией /= с FocalScale
232   Если (OutDepthCameraCalibration.ImageSize.X < 640 || OutDepthCameraCalibration.ImageSize.Y < 360)
234     Объявляет — FText Warning = FText::Format(LOCTEXT("LowDepthResWarning", "Resized depth image has low resolution {0}x{1}"), OutDepthCameraCalibration.ImageSize.X, OutDepthCameraCalibration.ImageSize.Y);
236     Вызывает UE_LOGF(LogMetaHumanCaptureSource, Warning, "%ls", *Warning.ToString())
237     Вызывает Warnings.Add(MoveTemp(Warning))
241 Если (!Warnings.IsEmpty())
243   Объявляет — FString Message;
245   Перебор — for (const FText& Warning : Warnings)
247     Обновляет Message операцией += с LINE_TERMINATOR + Warning.ToString()
250   Возвращает FMetaHumanCaptureError(EMetaHumanCaptureError::Warning, MoveTemp(Message))
253 Возвращает ResultOk
```

<a id="sym-478523"></a>

## FHMCArchiveIngest::FHMCArchiveIngest

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanCaptureSource/Private/FootageIngest/HMCArchiveIngest.h, строка 14 · prototype

```
PRAGMA_DISABLE_DEPRECATION_WARNINGS FHMCArchiveIngest::FHMCArchiveIngest(const FString & InInputDirectory,bool bInShouldCompressDepthFiles,bool bInCopyImagesToProject,TRange<float> InDepthDistance,EMetaHumanCaptureDepthPrecisionType InDepthPrecision,EMetaHumanCaptureDepthResolutionType InDepthResolution)
```

[Разбор связанной реализации](symbols-0479.md#sym-478520)

<a id="sym-478524"></a>

## FHMCArchiveIngest::~FHMCArchiveIngest

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanCaptureSource/Private/FootageIngest/HMCArchiveIngest.h, строка 22 · prototype

```
PRAGMA_ENABLE_DEPRECATION_WARNINGS FHMCArchiveIngest::~FHMCArchiveIngest()
```

[Разбор связанной реализации](symbols-0479.md#sym-478521)

<a id="sym-478525"></a>

## FHMCArchiveIngest::IngestFiles

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanCaptureSource/Private/FootageIngest/HMCArchiveIngest.h, строка 32 · prototype

```
PRAGMA_DISABLE_DEPRECATION_WARNINGS TResult<void,FMetaHumanCaptureError> FHMCArchiveIngest::IngestFiles(const FStopToken & InStopToken,const FMetaHumanTakeInfo & InTakeInfo,const FCubicTakeInfo & InCubicTakeInfo,const FCameraContextMap & InCameraContextMap,const TMap<FString,FCubicCameraInfo> & InTakeCameras,FCameraCalibration & OutDepthCameraCalibration)
```

[Разбор связанной реализации](symbols-0479.md#sym-478522)

<a id="sym-478526"></a>

## IFootageIngestAPI::OnGetTakesFinished

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanCaptureSource/Private/FootageIngest/IFootageIngestAPI.h, строка 31 · prototype

```
FOnGetTakesFinished & IFootageIngestAPI::OnGetTakesFinished()
```

Явное объявление · строки 31–31

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-478527"></a>

## IFootageIngestAPI::Startup

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanCaptureSource/Private/FootageIngest/IFootageIngestAPI.h, строка 33 · prototype

```
void IFootageIngestAPI::Startup(ETakeIngestMode InMode=ETakeIngestMode::Async)
```

Явное объявление · строки 33–33

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-478528"></a>

## IFootageIngestAPI::SetTargetPath

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanCaptureSource/Private/FootageIngest/IFootageIngestAPI.h, строка 34 · prototype

```
void IFootageIngestAPI::SetTargetPath(const FString & InTargetIngestDirectory,const FString & InTargetPackagePath)
```

Явное объявление · строки 34–34

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-478529"></a>

## IFootageIngestAPI::Shutdown

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanCaptureSource/Private/FootageIngest/IFootageIngestAPI.h, строка 35 · prototype

```
void IFootageIngestAPI::Shutdown()
```

Явное объявление · строки 35–35

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-478530"></a>

## IFootageIngestAPI::IsProcessing

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanCaptureSource/Private/FootageIngest/IFootageIngestAPI.h, строка 37 · prototype

```
bool IFootageIngestAPI::IsProcessing() const
```

Явное объявление · строки 37–37

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-478531"></a>

## IFootageIngestAPI::IsCancelling

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanCaptureSource/Private/FootageIngest/IFootageIngestAPI.h, строка 39 · prototype

```
bool IFootageIngestAPI::IsCancelling() const
```

Явное объявление · строки 39–39

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-478532"></a>

## IFootageIngestAPI::CancelProcessing

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanCaptureSource/Private/FootageIngest/IFootageIngestAPI.h, строка 40 · prototype

```
void IFootageIngestAPI::CancelProcessing(const TArray<TakeId> & InIdList)
```

Явное объявление · строки 40–40

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-478533"></a>

## IFootageIngestAPI::GetTaskProgress

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanCaptureSource/Private/FootageIngest/IFootageIngestAPI.h, строка 43 · prototype

```
float IFootageIngestAPI::GetTaskProgress(TakeId InId) const
```

Явное объявление · строки 43–43

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-478534"></a>

## IFootageIngestAPI::GetTaskName

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanCaptureSource/Private/FootageIngest/IFootageIngestAPI.h, строка 44 · prototype

```
FText IFootageIngestAPI::GetTaskName(TakeId InId) const
```

Явное объявление · строки 44–44

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-478535"></a>

## IFootageIngestAPI::RefreshTakeListAsync

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanCaptureSource/Private/FootageIngest/IFootageIngestAPI.h, строка 46 · prototype

```
void IFootageIngestAPI::RefreshTakeListAsync(TCallback<void> InCallback)
```

Явное объявление · строки 46–46

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-478536"></a>

## IFootageIngestAPI::GetNumTakes

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanCaptureSource/Private/FootageIngest/IFootageIngestAPI.h, строка 47 · prototype

```
int32 IFootageIngestAPI::GetNumTakes() const
```

Явное объявление · строки 47–47

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-478537"></a>

## IFootageIngestAPI::GetTakeIds

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanCaptureSource/Private/FootageIngest/IFootageIngestAPI.h, строка 48 · prototype

```
TArray<TakeId> IFootageIngestAPI::GetTakeIds() const
```

Явное объявление · строки 48–48

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-478538"></a>

## IFootageIngestAPI::GetTakeInfo

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanCaptureSource/Private/FootageIngest/IFootageIngestAPI.h, строка 49 · prototype

```
FMetaHumanTakeInfo IFootageIngestAPI::GetTakeInfo(TakeId InId) const
```

Явное объявление · строки 49–49

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-478539"></a>

## IFootageIngestAPI::GetTakes

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanCaptureSource/Private/FootageIngest/IFootageIngestAPI.h, строка 51 · prototype

```
void IFootageIngestAPI::GetTakes(const TArray<TakeId> & InIdList,TPerTakeCallback<void> InCallback)
```

Явное объявление · строки 51–51

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-478540"></a>

## IFootageIngestAPI::~IFootageIngestAPI

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanCaptureSource/Private/FootageIngest/IFootageIngestAPI.h, строка 53 · prototype

```
IFootageIngestAPI::~IFootageIngestAPI()
```

Явное объявление · строки 53–53

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-478541"></a>

## FLiveLinkFaceConnectionIngest::FLiveLinkFaceConnectionIngest

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanCaptureSource/Private/FootageIngest/LiveLinkFaceConnectionIngest.cpp, строка 25 · function

```
PRAGMA_DISABLE_DEPRECATION_WARNINGS FLiveLinkFaceConnectionIngest::FLiveLinkFaceConnectionIngest(const FString & InDeviceIPAddress,uint16 InDeviceControlPort,bool bInShouldCompressDepthFiles)
```

AST · строки 25–37

```
28 Инициализирует — : FLiveLinkFaceIngestBase(bInShouldCompressDepthFiles) , DeviceIPAddress { InDeviceIPAddress } , DeviceControlPort { InDeviceControlPort } , ExportClient{ nullptr } , bIsConnected{ false } , CommsThread{ TQueueRunner<FCommsRequestParams>::FOnProcess::CreateRaw(this, &FLiveLinkFaceConnectionIngest::ConnectControlClient)}
35 Объявляет — FControlMessenger::FOnDisconnect ControlClientDisconnected = FControlMessenger::FOnDisconnect::CreateRaw(this, &FLiveLinkFaceConnectionIngest::OnControlClientDisconnected);
36 Вызывает ControlMessenger.RegisterDisconnectHandler(MoveTemp(ControlClientDisconnected))
```

<a id="sym-478542"></a>

## FLiveLinkFaceConnectionIngest::~FLiveLinkFaceConnectionIngest

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanCaptureSource/Private/FootageIngest/LiveLinkFaceConnectionIngest.cpp, строка 39 · function

```
FLiveLinkFaceConnectionIngest::~FLiveLinkFaceConnectionIngest()
```

Передаёт управление Shutdown без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 39–42

```
41 Вызывает Shutdown()
```

<a id="sym-478543"></a>

## FLiveLinkFaceConnectionIngest::Startup

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanCaptureSource/Private/FootageIngest/LiveLinkFaceConnectionIngest.cpp, строка 43 · function

```
void FLiveLinkFaceConnectionIngest::Startup(ETakeIngestMode InMode)
```

AST · строки 43–56

```
46 Вызывает FLiveLinkFaceIngestBase::Startup(InMode)
48 Вызывает RegisterCommand(FStartCaptureCommandArgs::CommandName, FCommandHandler::FExecutor::CreateRaw(this, &FLiveLinkFaceConnectionIngest::StartCaptureHandler))
49 Вызывает RegisterCommand(FStopCaptureCommandArgs::CommandName, FCommandHandler::FExecutor::CreateRaw(this, &FLiveLinkFaceConnectionIngest::StopCaptureHandler))
51 Вызывает RegisterForAllEvents()
53 Вызывает PublishEvent<FConnectionChangedEvent>(FConnectionChangedEvent::EState::Disconnected)
55 Вызывает StartConnectTimer()
```

<a id="sym-478544"></a>

## FLiveLinkFaceConnectionIngest::GetTakesOriginDirectory

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanCaptureSource/Private/FootageIngest/LiveLinkFaceConnectionIngest.cpp, строка 58 · function

```
const FString & FLiveLinkFaceConnectionIngest::GetTakesOriginDirectory() const
```

Границы Ctags · строки 58–61

```
60 Возвращает TargetIngestBaseDirectory
```

<a id="sym-478545"></a>

## FLiveLinkFaceConnectionIngest::Shutdown

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanCaptureSource/Private/FootageIngest/LiveLinkFaceConnectionIngest.cpp, строка 63 · function

```
void FLiveLinkFaceConnectionIngest::Shutdown()
```

AST · строки 63–79

```
65 Вызывает FLiveLinkFaceIngestBase::Shutdown()
67 Вызывает StopConnectTimer()
69 Вызывает ControlMessenger.Stop()
72 Объявляет — FScopeLock Lock(&ExportMapMutex);
73 Вызывает ExportMap.Empty()
76 Записывает в ExportClient значение nullptr
78 Вызывает FilesTakeContainsMap.Empty()
```

<a id="sym-478546"></a>

## FLiveLinkFaceConnectionIngest::GetTakes

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanCaptureSource/Private/FootageIngest/LiveLinkFaceConnectionIngest.cpp, строка 81 · function

```
void FLiveLinkFaceConnectionIngest::GetTakes(const TArray<TakeId> & InTakeIdList,TPerTakeCallback<void> InCallback)
```

AST · строки 81–126

```
83 Вызывает AsyncTask(ENamedThreads::AnyThread, [this, PerTakeCallback = MoveTemp(InCallback), InTakeIdList]() mutable { bCancelAllRequested = false; CurrentTakeIdList.Empty(); GetTakesCallback = MoveTemp(PerTakeCallback); for (const TakeId TakeId : InTakeIdList) { TakeIngestStopTokens.Add(TakeId, FStopToken()); TakeProgress[TakeId].store(0.0f); { FScopeLock lock(&TakeProcessNameMutex); TakeProcessName[TakeId] = LOCTEXT("ProgressBarPendingCaption", "Pending..."); } FLiveLinkFaceTakeInfo TakeInfo = GetLiveLinkFaceTakeInfo(TakeId); FExportClient::FTakeFileArray ExportArray; uint64 TotalLength = 0; if (FilesTakeContainsMap.Contains(TakeInfo.TakeMetadata.Identifier)) { const TArray<FGetTakeMetadataResponse::FFileObject>& Files = FilesTakeContainsMap[TakeInfo.TakeMetadata.Identifier]; for (const FGetTakeMetadataResponse::FFileObject& FileObject : Files) { ExportArray.Add({ FileObject.Name, FileObject.Length, 0 }); TotalLength += FileObject.Length; } } TUniquePtr<FFileStream> FileStream = MakeUnique<FFileStream>(TargetIngestBaseDirectory, TakeInfo.TakeMetadata.Identifier, TotalLength); FileStream->SetProgressHandler(FFileStream::FReportProgress::CreateRaw(this, &FLiveLinkFaceConnectionIngest::OnProgressReport)); FileStream->SetExportFinished(FFileStream::FExportFinished::CreateRaw(this, &FLiveLinkFaceConnectionIngest::OnExportFinished)); checkf(ExportClient, TEXT("Export client not configured")); uint32 TaskId = ExportClient->ExportTakeFiles(TakeInfo.TakeMetadata.Identifier, MoveTemp(ExportArray), MoveTemp(FileStream)); ExportMap.Add(TaskId, TakeInfo.TakeMetadata.Identifier); CurrentTakeIdList.Add(TakeId); } })
```

<a id="sym-478547"></a>

## FLiveLinkFaceConnectionIngest::GetTakes::__anon178972c30102

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanCaptureSource/Private/FootageIngest/LiveLinkFaceConnectionIngest.cpp, строка 84 · function

```
FLiveLinkFaceConnectionIngest::GetTakes::__anon178972c30102()
```

Лямбда AST · строки 84–125

```
83 Захват лямбды — [this, PerTakeCallback = MoveTemp(InCallback), InTakeIdList]
85 Записывает в bCancelAllRequested значение false
87 Вызывает CurrentTakeIdList.Empty()
89 Записывает в GetTakesCallback значение MoveTemp(PerTakeCallback)
91 Перебор — for (const TakeId TakeId : InTakeIdList)
93   Вызывает TakeIngestStopTokens.Add(TakeId, FStopToken())
94   Вызывает TakeProgress[TakeId].store(0.0f)
97   Объявляет — FScopeLock lock(&TakeProcessNameMutex);
98   Записывает в TakeProcessName[TakeId] значение LOCTEXT("ProgressBarPendingCaption", "Pending...")
101   Объявляет — FLiveLinkFaceTakeInfo TakeInfo = GetLiveLinkFaceTakeInfo(TakeId);
103   Объявляет — FExportClient::FTakeFileArray ExportArray;
104   Объявляет — uint64 TotalLength = 0;
105   Если (FilesTakeContainsMap.Contains(TakeInfo.TakeMetadata.Identifier))
107     Объявляет — const TArray<FGetTakeMetadataResponse::FFileObject>& Files = FilesTakeContainsMap[TakeInfo.TakeMetadata.Identifier];
108     Перебор — for (const FGetTakeMetadataResponse::FFileObject& FileObject : Files)
110       Вызывает ExportArray.Add({ FileObject.Name, FileObject.Length, 0 })
111       Обновляет TotalLength операцией += с FileObject.Length
115   Объявляет — TUniquePtr<FFileStream> FileStream = MakeUnique<FFileStream>(TargetIngestBaseDirectory, TakeInfo.TakeMetadata.Identifier, TotalLength);
116   Вызывает FileStream->SetProgressHandler(FFileStream::FReportProgress::CreateRaw(this, &FLiveLinkFaceConnectionIngest::OnProgressReport))
117   Вызывает FileStream->SetExportFinished(FFileStream::FExportFinished::CreateRaw(this, &FLiveLinkFaceConnectionIngest::OnExportFinished))
119   Вызывает checkf(ExportClient, TEXT("Export client not configured"))
121   Объявляет — uint32 TaskId = ExportClient->ExportTakeFiles(TakeInfo.TakeMetadata.Identifier, MoveTemp(ExportArray), MoveTemp(FileStream));
122   Вызывает ExportMap.Add(TaskId, TakeInfo.TakeMetadata.Identifier)
123   Вызывает CurrentTakeIdList.Add(TakeId)
```

<a id="sym-478548"></a>

## FLiveLinkFaceConnectionIngest::OnProgressReport

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanCaptureSource/Private/FootageIngest/LiveLinkFaceConnectionIngest.cpp, строка 128 · function

```
void FLiveLinkFaceConnectionIngest::OnProgressReport(const FString & InTakeName,float InProgress)
```

AST · строки 128–144

```
130 Объявляет — TProtocolResult<TakeId> FindResult = FindTakeIdByName(InTakeName);
131 Если (FindResult.IsValid())
133   Объявляет — TakeId TakeId = FindResult.ClaimResult();
135   Вызывает TakeProgress[TakeId].store(InProgress)
137   Объявляет — FScopeLock lock(&TakeProcessNameMutex);
138   Объявляет — FText Transferring = LOCTEXT("ProgressBarDownloadingCaption", "Transferring...");
139   Если (!Transferring.IdenticalTo(TakeProcessName[TakeId]))
141     Записывает в TakeProcessName[TakeId] значение MoveTemp(Transferring)
```

<a id="sym-478549"></a>

## FLiveLinkFaceConnectionIngest::OnExportFinished

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanCaptureSource/Private/FootageIngest/LiveLinkFaceConnectionIngest.cpp, строка 146 · function

```
void FLiveLinkFaceConnectionIngest::OnExportFinished(const FString & InTakeName,TProtocolResult<void> InResult)
```

AST · строки 146–233

```
148 Объявляет — TProtocolResult<TakeId> FindResult = FindTakeIdByName(InTakeName);
149 Если (FindResult.IsError())
151   Завершает вызов без значения
154 Объявляет — TakeId CurrentTake = FindResult.ClaimResult();
156 Если (!bIsConnected.load())
158   Вызывает RemoveTakeFromTakeCache(CurrentTake)
159   Вызывает CurrentTakeIdList.Remove(CurrentTake)
160   Вызывает RemoveExportByName(InTakeName)
162   Объявляет — TPerTakeResult<void> TakeResult = TPerTakeResult<void>(CurrentTake, FMetaHumanCaptureError(EMetaHumanCaptureError::CommunicationError, LOCTEXT("IngestError_Connection", "Communication error while transferring data: Control connection lost").ToString()));
165   Вызывает GetTakesCallback(MoveTemp(TakeResult))
167   Вызывает InvokeGetTakesCallbackFromGameThread()
169   Объявляет — FScopeLock Lock(&ExportMapMutex);
170   Если (ExportMap.IsEmpty())
172     Вызывает ClearCachedTakesWithEvent()
175 Иначе
178   Если (InResult.IsError())
180     Объявляет — FString TakePath = FPaths::Combine(TargetIngestBaseDirectory, InTakeName);
181     Объявляет — IFileManager& FileManager = IFileManager::Get();
182     Вызывает FileManager.DeleteDirectory(*TakePath, false, true)
184     Объявляет — TPerTakeResult<void> TakeResult = TPerTakeResult<void>(CurrentTake, FMetaHumanCaptureError(EMetaHumanCaptureError::InternalError, LOCTEXT("IngestError_Communication", "Communication error while transferring data").ToString() + TEXT(": ") + InResult.GetError().GetMessage()));
189     Если (IsCancelling() || TakeIngestStopTokens[CurrentTake].IsStopRequested())
191       Вызывает TakeIngestStopTokens.Remove(CurrentTake)
193       Записывает в TakeResult значение TPerTakeResult<void>(CurrentTake, FMetaHumanCaptureError(EMetaHumanCaptureError::AbortedByUser))
196     Вызывает GetTakesCallback(MoveTemp(TakeResult))
198     Вызывает CurrentTakeIdList.Remove(CurrentTake)
201   Вызывает RemoveExportByName(InTakeName)
203   Объявляет — FScopeLock Lock(&ExportMapMutex);
204   Если (ExportMap.IsEmpty())
206     Если (IsCancelling())
209       Записывает в bCancelAllRequested значение false
217     Перебор — for (const TakeId TakeId : CurrentTakeIdList)
219       Объявляет — FScopeLock TakeInfoLock(&TakeInfoCacheMutex);
220       Объявляет — FLiveLinkFaceTakeInfo& OldTakeInfo = TakeInfoCache[TakeId];
222       Объявляет — const FString TakeDirectory = FPaths::Combine(TargetIngestBaseDirectory, OldTakeInfo.TakeMetadata.Identifier);
223       Вызывает FLiveLinkFaceMetadataParser::ParseTakeInfo(TakeDirectory, OldTakeInfo)
224       Вызывает FLiveLinkFaceMetadataParser::ParseVideoMetadata(TakeDirectory, OldTakeInfo.VideoMetadata)
225       Вызывает FLiveLinkFaceMetadataParser::ParseAudioMetadata(TakeDirectory, OldTakeInfo.AudioMetadata)
226       Вызывает FLiveLinkFaceMetadataParser::ParseDepthMetadata(TakeDirectory, OldTakeInfo.DepthMetadata)
227       Записывает в OldTakeInfo.DepthMetadata.bShouldCompressFiles значение bShouldCompressDepthFiles
230     Вызывает FLiveLinkFaceIngestBase::GetTakes(CurrentTakeIdList, MoveTemp(GetTakesCallback))
```

<a id="sym-478550"></a>

## FLiveLinkFaceConnectionIngest::RefreshTakeListAsync

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanCaptureSource/Private/FootageIngest/LiveLinkFaceConnectionIngest.cpp, строка 235 · function

```
void FLiveLinkFaceConnectionIngest::RefreshTakeListAsync(TCallback<void> InCallback)
```

AST · строки 235–242

```
237 Вызывает ClearCachedTakesWithEvent()
239 Вызывает FilesTakeContainsMap.Empty()
241 Вызывает CommsThread.Add(FCommsRequestParams{ true, MoveTemp(InCallback) })
```

<a id="sym-478551"></a>

## FLiveLinkFaceConnectionIngest::OnControlClientDisconnected

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanCaptureSource/Private/FootageIngest/LiveLinkFaceConnectionIngest.cpp, строка 244 · function

```
void FLiveLinkFaceConnectionIngest::OnControlClientDisconnected(const FString & InCause)
```

AST · строки 244–268

```
246 Объявляет — bool Expected = true;
247 Если (bIsConnected.compare_exchange_strong(Expected, false))
249   Если (!IsCancelling())
251     Объявляет — FScopeLock Lock(&ExportMapMutex);
253     Если (!ExportMap.IsEmpty())
255       Записывает в bCancelAllRequested значение true
256       Вызывает CancelAllExports()
258     Иначе
260       Вызывает ClearCachedTakesWithEvent()
264   Вызывает PublishEvent<FConnectionChangedEvent>(FConnectionChangedEvent::EState::Disconnected)
266   Вызывает StartConnectTimer(true)
```

<a id="sym-478552"></a>

## FLiveLinkFaceConnectionIngest::CreateTakeMetadata

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanCaptureSource/Private/FootageIngest/LiveLinkFaceConnectionIngest.cpp, строка 270 · function

```
FLiveLinkFaceTakeMetadata FLiveLinkFaceConnectionIngest::CreateTakeMetadata(const FGetTakeMetadataResponse::FTakeObject & InTake)
```

AST · строки 270–284

```
272 Объявляет — FLiveLinkFaceTakeMetadata TakeMetadata;
274 Записывает в TakeMetadata.SlateName значение InTake.Slate
275 Записывает в TakeMetadata.AppVersion значение InTake.AppVersion
276 Записывает в TakeMetadata.DeviceModel значение InTake.Model
277 Записывает в TakeMetadata.Subject значение InTake.Subject
278 Записывает в TakeMetadata.Identifier значение InTake.Name
279 Вызывает FDateTime::ParseIso8601(*InTake.DateTime, TakeMetadata.Date)
280 Записывает в TakeMetadata.TakeNumber значение InTake.TakeNumber
281 Записывает в TakeMetadata.NumFrames значение InTake.Video.Frames
283 Возвращает TakeMetadata
```

<a id="sym-478553"></a>

## FLiveLinkFaceConnectionIngest::CreateVideoMetadata

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanCaptureSource/Private/FootageIngest/LiveLinkFaceConnectionIngest.cpp, строка 286 · function

```
FLiveLinkFaceVideoMetadata FLiveLinkFaceConnectionIngest::CreateVideoMetadata(const FGetTakeMetadataResponse::FVideoObject & InVideo)
```

AST · строки 286–295

```
288 Объявляет — FLiveLinkFaceVideoMetadata VideoMetadata;
290 Записывает в VideoMetadata.FrameRate значение InVideo.FrameRate
291 Записывает в VideoMetadata.Resolution.X значение InVideo.Width
292 Записывает в VideoMetadata.Resolution.Y значение InVideo.Height
294 Возвращает VideoMetadata
```

<a id="sym-478554"></a>

## FLiveLinkFaceConnectionIngest::CreateAudioMetadata

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanCaptureSource/Private/FootageIngest/LiveLinkFaceConnectionIngest.cpp, строка 297 · function

```
FLiveLinkFaceAudioMetadata FLiveLinkFaceConnectionIngest::CreateAudioMetadata(const FGetTakeMetadataResponse::FAudioObject & InAudio)
```

AST · строки 297–306

```
299 Объявляет — FLiveLinkFaceAudioMetadata AudioMetadata;
301 Записывает в AudioMetadata.ChannelsPerFrame значение InAudio.Channels
302 Записывает в AudioMetadata.SampleRate значение InAudio.SampleRate
303 Записывает в AudioMetadata.BitsPerChannel значение InAudio.BitsPerChannel
305 Возвращает AudioMetadata
```

<a id="sym-478555"></a>

## FLiveLinkFaceConnectionIngest::IsProcessing

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanCaptureSource/Private/FootageIngest/LiveLinkFaceConnectionIngest.cpp, строка 308 · function

```
bool FLiveLinkFaceConnectionIngest::IsProcessing() const
```

AST · строки 308–319

```
310 Объявляет — FScopeLock Lock(&ExportMapMutex);
311 Если (!ExportMap.IsEmpty() && !IsCancelling())
313   Возвращает true
315 Иначе
317   Возвращает FLiveLinkFaceIngestBase::IsProcessing()
```

<a id="sym-478556"></a>

## FLiveLinkFaceConnectionIngest::CancelProcessing

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanCaptureSource/Private/FootageIngest/LiveLinkFaceConnectionIngest.cpp, строка 321 · function

```
void FLiveLinkFaceConnectionIngest::CancelProcessing(const TArray<TakeId> & InTakeIdList)
```

AST · строки 321–361

```
323 Если (InTakeIdList.IsEmpty())
325   Объявляет — FScopeLock Lock(&ExportMapMutex);
327   Если (!ExportMap.IsEmpty())
329     Записывает в bCancelAllRequested значение true
330     Вызывает CancelAllExports()
332     Вызывает InvokeGetTakesCallbackFromGameThread()
335 Иначе
337   Объявляет — FScopeLock Lock(&ExportMapMutex);
339   Перебор — for (TakeId TakeId : InTakeIdList)
341     Вызывает TakeIngestStopTokens[TakeId].RequestStop()
343     Объявляет — const FLiveLinkFaceTakeInfo& TakeInfo = GetLiveLinkFaceTakeInfo(TakeId);
345     Объявляет — const uint32* TaskId = ExportMap.FindKey(TakeInfo.TakeMetadata.Identifier);
346     Если (TaskId)
348       Вызывает checkf(ExportClient, TEXT("Export client not configured"))
349       Вызывает ExportClient->AbortExport(*TaskId)
350       Вызывает ExportMap.Remove(*TaskId)
353     Вызывает CancelCleanup(TakeInfo.TakeMetadata.Identifier)
357 Если (FLiveLinkFaceIngestBase::IsProcessing())
359   Вызывает FLiveLinkFaceIngestBase::CancelProcessing(InTakeIdList)
```

<a id="sym-478557"></a>

## FLiveLinkFaceConnectionIngest::CancelAllExports

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanCaptureSource/Private/FootageIngest/LiveLinkFaceConnectionIngest.cpp, строка 363 · function

```
void FLiveLinkFaceConnectionIngest::CancelAllExports()
```

AST · строки 363–374

```
365 Вызывает checkf(ExportClient, TEXT("Export client not configured"))
366 Вызывает ExportClient->AbortAllExports()
368 Перебор — for (const TPair<uint32, FString>& Export : ExportMap)
370   Вызывает CancelCleanup(Export.Value)
373 Вызывает ExportMap.Empty()
```

<a id="sym-478558"></a>

## FLiveLinkFaceConnectionIngest::CancelCleanup

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanCaptureSource/Private/FootageIngest/LiveLinkFaceConnectionIngest.cpp, строка 376 · function

```
void FLiveLinkFaceConnectionIngest::CancelCleanup(const FString & InTakeName)
```

AST · строки 376–384

```
378 Объявляет — FString DirectoryPath = FPaths::Combine(TargetIngestBaseDirectory, InTakeName);
379 Объявляет — IFileManager& FileManager = IFileManager::Get();
380 Если (FileManager.DirectoryExists(*DirectoryPath))
382   Вызывает FileManager.DeleteDirectory(*DirectoryPath, true, true)
```

<a id="sym-478559"></a>

## FLiveLinkFaceConnectionIngest::FindTakeIdByName

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanCaptureSource/Private/FootageIngest/LiveLinkFaceConnectionIngest.cpp, строка 386 · function

```
TProtocolResult<TakeId> FLiveLinkFaceConnectionIngest::FindTakeIdByName(const FString & InTakeName) const
```

AST · строки 386–399

```
388 Объявляет — FScopeLock Lock(&TakeInfoCacheMutex);
389 Перебор — for (const TPair<TakeId, FLiveLinkFaceTakeInfo>& Elem : TakeInfoCache)
391   Объявляет — const FLiveLinkFaceTakeInfo& TakeInfo = Elem.Value;
392   Если (TakeInfo.TakeMetadata.Identifier == InTakeName)
394     Возвращает TakeInfo.Id
398 Возвращает FCaptureProtocolError(TEXT("Can't find take index with given take name"))
```

<a id="sym-478560"></a>

## FLiveLinkFaceConnectionIngest::RemoveExportByName

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanCaptureSource/Private/FootageIngest/LiveLinkFaceConnectionIngest.cpp, строка 401 · function

```
void FLiveLinkFaceConnectionIngest::RemoveExportByName(const FString & InTakeName)
```

AST · строки 401–409

```
403 Объявляет — FScopeLock Lock(&ExportMapMutex);
404 Объявляет — const uint32* TaskId = ExportMap.FindKey(InTakeName);
405 Если (TaskId)
407   Вызывает ExportMap.Remove(*TaskId)
```

<a id="sym-478561"></a>

## FLiveLinkFaceConnectionIngest::FetchThumbnails

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanCaptureSource/Private/FootageIngest/LiveLinkFaceConnectionIngest.cpp, строка 411 · function

```
void FLiveLinkFaceConnectionIngest::FetchThumbnails(TArray<TakeId> InTakeIdList)
```

AST · строки 411–475

```
413 Объявляет — TArray<FString> TakeNames = GetTakeNamesByIds(InTakeIdList);
414 Если (TakeNames.IsEmpty())
416   Завершает вызов без значения
419 Объявляет — TMap<FString, FExportClient::FTakeFileArray> TakeFileArrayMap;
421 Объявляет — FString FileName = TEXT("thumbnail.jpg");
423 Перебор — for (FString& Take : TakeNames)
425   Вызывает check(FilesTakeContainsMap.Contains(Take))
427   Объявляет — uint64 Length = 0;
428   Перебор — for (const FGetTakeMetadataResponse::FFileObject& FileObject : FilesTakeContainsMap[Take])
430     Если (FileObject.Name == FileName)
432       Записывает в Length значение FileObject.Length
436   Если (Length == 0)
438     Переходит к следующей итерации — continue;
441   Объявляет — FTakeFile TakeFile;
442   Записывает в TakeFile.FileName значение FileName
443   Записывает в TakeFile.Length значение Length
444   Записывает в TakeFile.Offset значение 0
446   Вызывает TakeFileArrayMap.Add(MoveTemp(Take), { MoveTemp(TakeFile) })
449 Объявляет — TUniquePtr<FDataStream> DataStream = MakeUnique<FDataStream>();
450 Вызывает DataStream->SetExportFinished(FDataStream::FFileExportFinished::CreateLambda( [this](const FString& InTakeName, TProtocolResult<FDataStream::FData> InData) { if (InData.IsError()) { UE_LOGF(LogMetaHumanCaptureSource, Warning, "Failed to fetch thumbnail for take: %ls", *InTakeName); return; } FDataStream::FData Data = InData.ClaimResult(); FScopeLock Lock(&TakeInfoCacheMutex); for (TPair<TakeId, FLiveLinkFaceTakeInfo>& Elem : TakeInfoCache) { FLiveLinkFaceTakeInfo& TakeInfo = Elem.Value; if (InTakeName == TakeInfo.TakeMetadata.Identifier) { TakeInfo.RawThumbnailData = MoveTemp(Data); PublishEvent<FThumbnailChangedEvent>(TakeInfo.Id); } } }))
473 Вызывает checkf(ExportClient, TEXT("Export client not configured"))
474 Вызывает ExportClient->ExportFiles(MoveTemp(TakeFileArrayMap), MoveTemp(DataStream))
```

<a id="sym-478562"></a>

## FLiveLinkFaceConnectionIngest::FetchThumbnails::__anon178972c30202

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanCaptureSource/Private/FootageIngest/LiveLinkFaceConnectionIngest.cpp, строка 452 · function

```
FLiveLinkFaceConnectionIngest::FetchThumbnails::__anon178972c30202(const FString& InTakeName, TProtocolResult<FDataStream::FData> InData)
```

Лямбда AST · строки 452–471

```
451 Захват лямбды — [this]
453 Если (InData.IsError())
455   Вызывает UE_LOGF(LogMetaHumanCaptureSource, Warning, "Failed to fetch thumbnail for take: %ls", *InTakeName)
456   Завершает вызов без значения
459 Объявляет — FDataStream::FData Data = InData.ClaimResult();
461 Объявляет — FScopeLock Lock(&TakeInfoCacheMutex);
462 Перебор — for (TPair<TakeId, FLiveLinkFaceTakeInfo>& Elem : TakeInfoCache)
464   Объявляет — FLiveLinkFaceTakeInfo& TakeInfo = Elem.Value;
465   Если (InTakeName == TakeInfo.TakeMetadata.Identifier)
467     Записывает в TakeInfo.RawThumbnailData значение MoveTemp(Data)
468     Вызывает PublishEvent<FThumbnailChangedEvent>(TakeInfo.Id)
```

<a id="sym-478563"></a>

## FLiveLinkFaceConnectionIngest::GetTakeNamesByIds

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanCaptureSource/Private/FootageIngest/LiveLinkFaceConnectionIngest.cpp, строка 477 · function

```
TArray<FString> FLiveLinkFaceConnectionIngest::GetTakeNamesByIds(TArray<TakeId> InTakeIdList)
```

AST · строки 477–488

```
479 Объявляет — TArray<FString> TakeNames;
481 Объявляет — FScopeLock Lock(&TakeInfoCacheMutex);
482 Перебор — for (const TakeId TakeId : InTakeIdList)
484   Вызывает TakeNames.Add(TakeInfoCache[TakeId].TakeMetadata.Identifier)
487 Возвращает TakeNames
```

<a id="sym-478564"></a>

## FLiveLinkFaceConnectionIngest::StartConnectTimer

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanCaptureSource/Private/FootageIngest/LiveLinkFaceConnectionIngest.cpp, строка 490 · function

```
void FLiveLinkFaceConnectionIngest::StartConnectTimer(bool bInInvokeDelay)
```

AST · строки 490–507

```
492 Объявляет — float InvokeDelay = bInInvokeDelay ? -1.0f : 0.0f;
495 Если (IsInGameThread())
497   Вызывает StartConnectTimer_GameThread(InvokeDelay)
499 Иначе
502   Вызывает AsyncTask(ENamedThreads::GameThread, [this, InvokeDelay] { StartConnectTimer_GameThread(InvokeDelay); })
```

<a id="sym-478565"></a>

## FLiveLinkFaceConnectionIngest::StartConnectTimer::__anon178972c30302

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanCaptureSource/Private/FootageIngest/LiveLinkFaceConnectionIngest.cpp, строка 503 · function

```
FLiveLinkFaceConnectionIngest::StartConnectTimer::__anon178972c30302
```

Лямбда AST · строки 503–505

```
502 Захват лямбды — [this, InvokeDelay]
504 Вызывает StartConnectTimer_GameThread(InvokeDelay)
```

<a id="sym-478566"></a>

## FLiveLinkFaceConnectionIngest::StopConnectTimer

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanCaptureSource/Private/FootageIngest/LiveLinkFaceConnectionIngest.cpp, строка 509 · function

```
void FLiveLinkFaceConnectionIngest::StopConnectTimer()
```

AST · строки 509–524

```
512 Если (IsInGameThread())
514   Вызывает StopConnectTimer_GameThread()
516 Иначе
519   Вызывает AsyncTask(ENamedThreads::GameThread, [this] { StopConnectTimer_GameThread(); })
```

<a id="sym-478567"></a>

## FLiveLinkFaceConnectionIngest::StopConnectTimer::__anon178972c30402

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanCaptureSource/Private/FootageIngest/LiveLinkFaceConnectionIngest.cpp, строка 520 · function

```
FLiveLinkFaceConnectionIngest::StopConnectTimer::__anon178972c30402
```

Лямбда AST · строки 520–522

```
519 Захват лямбды — [this]
521 Вызывает StopConnectTimer_GameThread()
```

<a id="sym-478568"></a>

## FLiveLinkFaceConnectionIngest::StartConnectTimer_GameThread

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanCaptureSource/Private/FootageIngest/LiveLinkFaceConnectionIngest.cpp, строка 526 · function

```
void FLiveLinkFaceConnectionIngest::StartConnectTimer_GameThread(float InInvokeDelay)
```

AST · строки 526–533

```
529 Если (GEditor && GEditor->IsTimerManagerValid())
531   Вызывает GEditor->GetTimerManager()->SetTimer(ConnectionTimer, FTimerDelegate::CreateRaw(this, &FLiveLinkFaceConnectionIngest::OnConnectTimer), ConnectInterval, true, InInvokeDelay)
```

<a id="sym-478569"></a>

## FLiveLinkFaceConnectionIngest::StopConnectTimer_GameThread

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanCaptureSource/Private/FootageIngest/LiveLinkFaceConnectionIngest.cpp, строка 535 · function

```
void FLiveLinkFaceConnectionIngest::StopConnectTimer_GameThread()
```

AST · строки 535–542

```
538 Если (GEditor && GEditor->IsTimerManagerValid())
540   Вызывает GEditor->GetTimerManager()->ClearTimer(ConnectionTimer)
```

<a id="sym-478570"></a>

## FLiveLinkFaceConnectionIngest::OnConnectTimer

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanCaptureSource/Private/FootageIngest/LiveLinkFaceConnectionIngest.cpp, строка 544 · function

```
void FLiveLinkFaceConnectionIngest::OnConnectTimer()
```

AST · строки 544–555

```
546 Если (!bIsConnected.load())
548   Вызывает UE_LOGF(LogMetaHumanCaptureSource, Verbose, "Connecting to the server: %ls:%d.", *DeviceIPAddress, DeviceControlPort)
549   Вызывает CommsThread.Add(FCommsRequestParams{})
551 Иначе
553   Вызывает StopConnectTimer()
```

<a id="sym-478571"></a>

## FLiveLinkFaceConnectionIngest::ConnectControlClient

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanCaptureSource/Private/FootageIngest/LiveLinkFaceConnectionIngest.cpp, строка 565 · function

```
void FLiveLinkFaceConnectionIngest::ConnectControlClient(FCommsRequestParams InParams)
```

AST · строки 565–635

```
568 Объявляет — TResult<void, FMetaHumanCaptureError> Result = ResultOk;
569 Объявляет — auto CallbackInvokeGuard = MakeScopeGuard([&] { InParams.ClientCallback(MoveTemp(Result)); });
573 Объявляет — bool bIsConnectedLocal = bIsConnected.load();
574 Если (!bIsConnectedLocal)
576   Объявляет — auto MessengerGuard = MakeScopeGuard([&] { ControlMessenger.Stop(); });
581   Если (!ControlMessenger.Start(DeviceIPAddress, DeviceControlPort).IsValid())
583     Записывает в Result значение FMetaHumanCaptureError{ EMetaHumanCaptureError::CommunicationError }
584     Вызывает UE_LOGF(LogMetaHumanCaptureSource, Verbose, "Failed to connect to %ls.", *DeviceIPAddress)
585     Завершает вызов без значения
587   Вызывает CHECK_LOG_RETURN(ControlMessenger.StartSession().IsValid(), TEXT("Failed to start session for the Control client. Note: Please ensure you are using compatible versions of LLF and UE"))
589   Вызывает CHECK_LOG_RETURN(ControlMessenger.SendRequest(FSubscribeRequest()).IsValid(), TEXT("Failed to subscribe to events for Control client."))
591   Объявляет — TProtocolResult<FGetServerInformationResponse> GetServerInformationResult = ControlMessenger.GetServerInformation();
592   Вызывает CHECK_LOG_RETURN(GetServerInformationResult.IsValid(), TEXT("Failed to fetch the Control server information"))
593   Объявляет — FGetServerInformationResponse GetServerInformationResponse = GetServerInformationResult.ClaimResult();
595   Записывает в ExportClient значение MakeUnique<FExportClient>(DeviceIPAddress, GetServerInformationResponse.GetExportPort())
597   Объявляет — TProtocolResult<FGetStateResponse> GetStateResult = ControlMessenger.SendRequest(FGetStateRequest());
598   Вызывает CHECK_LOG_RETURN(GetStateResult.IsValid(), TEXT("Failed to fetch the current state of the Control server"))
600   Объявляет — FGetStateResponse GetStateResponse = GetStateResult.ClaimResult();
601   Вызывает PublishEvent<FRecordingStatusChangedEvent>(GetStateResponse.IsRecording())
603   Вызывает PublishEvent<FConnectionChangedEvent>(FConnectionChangedEvent::EState::Connected)
605   Вызывает bIsConnected.store(true)
606   Вызывает StopConnectTimer()
608   Вызывает MessengerGuard.Dismiss()
610   Вызывает UE_LOGF(LogMetaHumanCaptureSource, Display, "Connected to the server: %ls:%d.", *DeviceIPAddress, DeviceControlPort)
613 Если (bIsConnectedLocal && InParams.bForceFetchingTakeList)
615   Объявляет — TProtocolResult<FGetTakeListResponse> TakeListRequestResult = ControlMessenger.SendRequest(FGetTakeListRequest());
616   Вызывает CHECK_LOG_RETURN(TakeListRequestResult.IsValid(), TEXT("Failed to fetch the take list from the remote host."))
618   Объявляет — FGetTakeListResponse TakeListResponse = TakeListRequestResult.ClaimResult();
620   Объявляет — FGetTakeMetadataRequest TakeMetadataRequest(TakeListResponse.GetNames());
622   Объявляет — TProtocolResult<FGetTakeMetadataResponse> TakeMetadataRequestResult = ControlMessenger.SendRequest(MoveTemp(TakeMetadataRequest));
623   Вызывает CHECK_LOG_RETURN(TakeMetadataRequestResult.IsValid(), TEXT("Failed to fetch the take metadata from the remote host. Note: Please ensure you are using compatible versions of LLF and UE"))
625   Объявляет — FGetTakeMetadataResponse TakeMetadataResponse = TakeMetadataRequestResult.ClaimResult();
628   Объявляет — const TArray<FGetTakeMetadataResponse::FTakeObject> Takes = TakeMetadataResponse.GetTakes();
630   Объявляет — TArray<TakeId> NewTakes = AddTakes(Takes);
631   Вызывает PublishEvent<FNewTakesAddedEvent>(NewTakes)
633   Вызывает FetchThumbnails(MoveTemp(NewTakes))
```

<a id="sym-478572"></a>

## FLiveLinkFaceConnectionIngest::ConnectControlClient::__anon178972c30502

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanCaptureSource/Private/FootageIngest/LiveLinkFaceConnectionIngest.cpp, строка 569 · function

```
FLiveLinkFaceConnectionIngest::ConnectControlClient::__anon178972c30502
```

Лямбда AST · строки 569–571

```
569 Захват лямбды — [&]
570 Вызывает InParams.ClientCallback(MoveTemp(Result))
```

<a id="sym-478573"></a>

## FLiveLinkFaceConnectionIngest::ConnectControlClient::__anon178972c30602

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanCaptureSource/Private/FootageIngest/LiveLinkFaceConnectionIngest.cpp, строка 577 · function

```
FLiveLinkFaceConnectionIngest::ConnectControlClient::__anon178972c30602
```

Лямбда AST · строки 577–579

```
576 Захват лямбды — [&]
578 Вызывает ControlMessenger.Stop()
```

<a id="sym-478574"></a>

## FLiveLinkFaceConnectionIngest::CheckIfTakeExists

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanCaptureSource/Private/FootageIngest/LiveLinkFaceConnectionIngest.cpp, строка 637 · function

```
bool FLiveLinkFaceConnectionIngest::CheckIfTakeExists(const FString & InTakeName) const
```

AST · строки 637–649

```
639 Объявляет — FScopeLock Lock(&TakeInfoCacheMutex);
640 Перебор — for (const TPair<TakeId, FLiveLinkFaceTakeInfo>& Elem : TakeInfoCache)
642   Объявляет — const FLiveLinkFaceTakeInfo& TakeInfo = Elem.Value;
643   Если (TakeInfo.TakeMetadata.Identifier == InTakeName)
645     Возвращает true
648 Возвращает false
```

<a id="sym-478575"></a>

## FLiveLinkFaceConnectionIngest::AddTakes

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanCaptureSource/Private/FootageIngest/LiveLinkFaceConnectionIngest.cpp, строка 651 · function

```
TArray<TakeId> FLiveLinkFaceConnectionIngest::AddTakes(const TArray<FGetTakeMetadataResponse::FTakeObject> & InTakeObjects)
```

AST · строки 651–708

```
653 Объявляет — TArray<TakeId> NewTakes;
655 Перебор — for (const FGetTakeMetadataResponse::FTakeObject& Take : InTakeObjects)
657   Если (CheckIfTakeExists(Take.Name))
659     Переходит к следующей итерации — continue;
662   Объявляет — FLiveLinkFaceTakeInfo LiveLinkFaceTakeInfo;
663   Записывает в LiveLinkFaceTakeInfo.TakeMetadata значение CreateTakeMetadata(Take)
664   Записывает в LiveLinkFaceTakeInfo.VideoMetadata значение CreateVideoMetadata(Take.Video)
665   Записывает в LiveLinkFaceTakeInfo.AudioMetadata значение CreateAudioMetadata(Take.Audio)
668   Если (!TakeContainsFiles(Take, LiveLinkFaceTakeInfo.TakeMetadata.GetMHAFileNames()))
670     Объявляет — const FText Message = LOCTEXT("IngestError_UnsupportedTakeFormat", "Unsupported take format.");
671     Вызывает LiveLinkFaceTakeInfo.Issues.Emplace(Message)
674   Объявляет — const FString& Slate = LiveLinkFaceTakeInfo.TakeMetadata.SlateName;
675   Если (!FCString::IsPureAnsi(*Slate))
677     Объявляет — const FText Message = LOCTEXT("IngestError_UnsupportedCharactersInSlateName", "Slate name '{0}' contains unsupported text characters.");
678     Вызывает LiveLinkFaceTakeInfo.Issues.Emplace(FText::Format(Message, FText::FromString(Slate)))
681   Если (MetaHumanStringContainsWhitespace(Slate))
683     Объявляет — const FText Message = LOCTEXT("IngestError_UnsupportedWhiteSpaceCharactersInSlateName", "Slate name '{0}' contains unsupported white space character(s).");
684     Вызывает LiveLinkFaceTakeInfo.Issues.Emplace(FText::Format(Message, FText::FromString(Slate)))
687   Объявляет — const FString& Subject = LiveLinkFaceTakeInfo.TakeMetadata.Subject;
688   Если (!FCString::IsPureAnsi(*Subject))
690     Объявляет — const FText Message = LOCTEXT("IngestError_UnsupportedCharactersInSubjectName", "Subject name '{0}' contains unsupported text characters.");
691     Вызывает LiveLinkFaceTakeInfo.Issues.Emplace(FText::Format(Message, FText::FromString(Subject)))
694   Если (MetaHumanStringContainsWhitespace(Subject))
696     Объявляет — const FText Message = LOCTEXT("IngestError_UnsupportedWhitespaceCharactersInSubjectName", "Subject name '{0}' contains unsupported white space character(s).");
697     Вызывает LiveLinkFaceTakeInfo.Issues.Emplace(FText::Format(Message, FText::FromString(Subject)))
700   Записывает в LiveLinkFaceTakeInfo.TakeOriginDirectory значение FPaths::Combine(TargetIngestBaseDirectory, Take.Name)
702   Вызывает NewTakes.Add(AddTakeInfo(MoveTemp(LiveLinkFaceTakeInfo)))
704   Вызывает FilesTakeContainsMap.Emplace(Take.Name, Take.Files)
707 Возвращает NewTakes
```

<a id="sym-478576"></a>

## FLiveLinkFaceConnectionIngest::InvokeGetTakesCallbackFromGameThread

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanCaptureSource/Private/FootageIngest/LiveLinkFaceConnectionIngest.cpp, строка 710 · function

```
void FLiveLinkFaceConnectionIngest::InvokeGetTakesCallbackFromGameThread()
```

AST · строки 710–723

```
712 Если (IsInGameThread())
714   Вызывает OnGetTakesFinishedDelegate.ExecuteIfBound(TArray<FMetaHumanTake>())
716 Иначе
718   Вызывает AsyncTask(ENamedThreads::GameThread, [this]() { OnGetTakesFinishedDelegate.ExecuteIfBound(TArray<FMetaHumanTake>()); })
```

<a id="sym-478577"></a>

## FLiveLinkFaceConnectionIngest::InvokeGetTakesCallbackFromGameThread::__anon178972c30702

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanCaptureSource/Private/FootageIngest/LiveLinkFaceConnectionIngest.cpp, строка 719 · function

```
FLiveLinkFaceConnectionIngest::InvokeGetTakesCallbackFromGameThread::__anon178972c30702()
```

Лямбда AST · строки 719–721

```
718 Захват лямбды — [this]
720 Вызывает OnGetTakesFinishedDelegate.ExecuteIfBound(TArray<FMetaHumanTake>())
```

<a id="sym-478578"></a>

## FLiveLinkFaceConnectionIngest::StartCaptureHandler

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanCaptureSource/Private/FootageIngest/LiveLinkFaceConnectionIngest.cpp, строка 725 · function

```
bool FLiveLinkFaceConnectionIngest::StartCaptureHandler(TSharedPtr<FBaseCommandArgs> InCommand)
```

AST · строки 725–751

```
727 Если (bIsConnected.load())
729   Объявляет — const FStartCaptureCommandArgs& StartCapture = static_cast<const FStartCaptureCommandArgs&>(*InCommand);
731   Объявляет — FStartRecordingTakeRequest Request(StartCapture.SlateName, StartCapture.TakeNumber, StartCapture.Subject, StartCapture.Scenario, StartCapture.Tags);
738   Объявляет — TProtocolResult<FStartRecordingTakeResponse> Response = ControlMessenger.SendRequest(MoveTemp(Request));
740   Если (Response.IsError())
742     Вызывает UE_LOGF(LogMetaHumanCaptureSource, Error, "Failed to start recording for slate %ls, take number %d", *StartCapture.SlateName, StartCapture.TakeNumber)
743     Возвращает false
746   Вызывает UE_LOGF(LogMetaHumanCaptureSource, Display, "Recording started for slate %ls, take number %d", *StartCapture.SlateName, StartCapture.TakeNumber)
747   Возвращает true
750 Возвращает false
```

<a id="sym-478579"></a>

## FLiveLinkFaceConnectionIngest::StopCaptureHandler

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanCaptureSource/Private/FootageIngest/LiveLinkFaceConnectionIngest.cpp, строка 753 · function

```
bool FLiveLinkFaceConnectionIngest::StopCaptureHandler(TSharedPtr<FBaseCommandArgs> InCommand)
```

AST · строки 753–777

```
755 Если (bIsConnected.load())
757   Объявляет — TProtocolResult<FStopRecordingTakeResponse> Response = ControlMessenger.SendRequest(FStopRecordingTakeRequest());
758   Если (Response.IsError())
760     Вызывает UE_LOGF(LogMetaHumanCaptureSource, Error, "Failed to stop recording.")
761     Возвращает false
764   Объявляет — const FStopCaptureCommandArgs& StopCapture = static_cast<const FStopCaptureCommandArgs&>(*InCommand);
766   Если (StopCapture.bShouldFetchTake)
768     Вызывает AddTakeByName(Response.GetResult().GetTakeName())
771   Вызывает UE_LOGF(LogMetaHumanCaptureSource, Display, "Recording stopped, resulting take name: %ls", *Response.GetResult().GetTakeName())
773   Возвращает true
776 Возвращает false
```

<a id="sym-478580"></a>

## FLiveLinkFaceConnectionIngest::ClearCachedTakesWithEvent

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanCaptureSource/Private/FootageIngest/LiveLinkFaceConnectionIngest.cpp, строка 779 · function

```
void FLiveLinkFaceConnectionIngest::ClearCachedTakesWithEvent()
```

AST · строки 779–787

```
781 Объявляет — int32 PreviousTakeCount = ClearTakeInfoCache();
783 Если (PreviousTakeCount != 0)
785   Вызывает PublishEvent<FTakeListResetEvent>()
```

<a id="sym-478581"></a>

## FLiveLinkFaceConnectionIngest::RegisterForAllEvents

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanCaptureSource/Private/FootageIngest/LiveLinkFaceConnectionIngest.cpp, строка 789 · function

```
void FLiveLinkFaceConnectionIngest::RegisterForAllEvents()
```

AST · строки 789–798

```
791 Вызывает ControlMessenger.RegisterUpdateHandler(UE::CPS::AddressPaths::GTakeAdded, FControlUpdate::FOnUpdateMessage::CreateRaw(this, &FLiveLinkFaceConnectionIngest::OnEvent))
792 Вызывает ControlMessenger.RegisterUpdateHandler(UE::CPS::AddressPaths::GTakeRemoved, FControlUpdate::FOnUpdateMessage::CreateRaw(this, &FLiveLinkFaceConnectionIngest::OnEvent))
793 Вызывает ControlMessenger.RegisterUpdateHandler(UE::CPS::AddressPaths::GTakeUpdated, FControlUpdate::FOnUpdateMessage::CreateRaw(this, &FLiveLinkFaceConnectionIngest::OnEvent))
794 Вызывает ControlMessenger.RegisterUpdateHandler(UE::CPS::AddressPaths::GRecordingStatus, FControlUpdate::FOnUpdateMessage::CreateRaw(this, &FLiveLinkFaceConnectionIngest::OnEvent))
795 Вызывает ControlMessenger.RegisterUpdateHandler(UE::CPS::AddressPaths::GDiskCapacity, FControlUpdate::FOnUpdateMessage::CreateRaw(this, &FLiveLinkFaceConnectionIngest::OnEvent))
796 Вызывает ControlMessenger.RegisterUpdateHandler(UE::CPS::AddressPaths::GBattery, FControlUpdate::FOnUpdateMessage::CreateRaw(this, &FLiveLinkFaceConnectionIngest::OnEvent))
797 Вызывает ControlMessenger.RegisterUpdateHandler(UE::CPS::AddressPaths::GThermalState, FControlUpdate::FOnUpdateMessage::CreateRaw(this, &FLiveLinkFaceConnectionIngest::OnEvent))
```

<a id="sym-478582"></a>

## FLiveLinkFaceConnectionIngest::OnEvent

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanCaptureSource/Private/FootageIngest/LiveLinkFaceConnectionIngest.cpp, строка 800 · function

```
void FLiveLinkFaceConnectionIngest::OnEvent(TSharedPtr<FControlUpdate> InEvent)
```

AST · строки 800–817

```
802 Объявляет — const FString& AddressPath = InEvent->GetAddressPath();
803 Если (AddressPath == UE::CPS::AddressPaths::GTakeAdded)
805   Объявляет — TSharedPtr<FTakeAddedUpdate> TakeAdded = StaticCastSharedPtr<FTakeAddedUpdate>(InEvent);
807 Иначе
807   Если (AddressPath == UE::CPS::AddressPaths::GTakeRemoved)
809     Объявляет — TSharedPtr<FTakeRemovedUpdate> TakeRemoved = StaticCastSharedPtr<FTakeRemovedUpdate>(InEvent);
811   Иначе
811     Если (AddressPath == UE::CPS::AddressPaths::GRecordingStatus)
813       Объявляет — TSharedPtr<FRecordingStatusUpdate> RecordingStatus = StaticCastSharedPtr<FRecordingStatusUpdate>(InEvent);
815       Вызывает PublishEvent<FRecordingStatusChangedEvent>(RecordingStatus->IsRecording())
```

<a id="sym-478583"></a>

## FLiveLinkFaceConnectionIngest::AddTakeByName

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanCaptureSource/Private/FootageIngest/LiveLinkFaceConnectionIngest.cpp, строка 819 · function

```
void FLiveLinkFaceConnectionIngest::AddTakeByName(const FString & InTakeName)
```

AST · строки 819–835

```
821 Объявляет — FGetTakeMetadataRequest TakeMetadataRequest({ InTakeName });
823 Вызывает ControlMessenger.SendAsyncRequest(MoveTemp(TakeMetadataRequest), FControlMessenger::FOnControlResponse<FGetTakeMetadataRequest>::CreateLambda([this](TProtocolResult<FGetTakeMetadataResponse> InResponse) { if (InResponse.IsValid()) { FGetTakeMetadataResponse Response = InResponse.ClaimResult(); TArray<TakeId> NewTakes = AddTakes(Response.GetTakes()); PublishEvent<FNewTakesAddedEvent>(NewTakes); FetchThumbnails(MoveTemp(NewTakes)); } }))
```

<a id="sym-478584"></a>

## FLiveLinkFaceConnectionIngest::AddTakeByName::__anon178972c30802

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanCaptureSource/Private/FootageIngest/LiveLinkFaceConnectionIngest.cpp, строка 825 · function

```
FLiveLinkFaceConnectionIngest::AddTakeByName::__anon178972c30802(TProtocolResult<FGetTakeMetadataResponse> InResponse)
```

Лямбда AST · строки 825–834

```
824 Захват лямбды — [this]
826 Если (InResponse.IsValid())
828   Объявляет — FGetTakeMetadataResponse Response = InResponse.ClaimResult();
829   Объявляет — TArray<TakeId> NewTakes = AddTakes(Response.GetTakes());
830   Вызывает PublishEvent<FNewTakesAddedEvent>(NewTakes)
832   Вызывает FetchThumbnails(MoveTemp(NewTakes))
```

<a id="sym-478585"></a>

## FLiveLinkFaceConnectionIngest::RemoveTakeByName

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanCaptureSource/Private/FootageIngest/LiveLinkFaceConnectionIngest.cpp, строка 837 · function

```
void FLiveLinkFaceConnectionIngest::RemoveTakeByName(const FString & InTakeName)
```

AST · строки 837–852

```
839 Объявляет — TProtocolResult<TakeId> FindResult = FindTakeIdByName(InTakeName);
840 Если (FindResult.IsError())
843   Завершает вызов без значения
846 Объявляет — TakeId Id = FindResult.ClaimResult();
847 Вызывает CancelProcessing({ Id })
849 Вызывает RemoveTakeFromTakeCache(Id)
851 Вызывает PublishEvent<FTakesRemovedEvent>(Id)
```

<a id="sym-478586"></a>

## FLiveLinkFaceConnectionIngest::TakeContainsFiles

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanCaptureSource/Private/FootageIngest/LiveLinkFaceConnectionIngest.cpp, строка 854 · function

```
bool FLiveLinkFaceConnectionIngest::TakeContainsFiles(const FGetTakeMetadataResponse::FTakeObject & Take,const TArray<FString> & FileNames)
```

AST · строки 854–864

```
856 Перебор — for (const FString& FileName : FileNames)
858   Если (!Take.Files.ContainsByPredicate([&FileName](const FGetTakeMetadataResponse::FFileObject& InFile) { return InFile.Name == FileName; }))
860     Возвращает false
863 Возвращает true
```

<a id="sym-478587"></a>

## FLiveLinkFaceConnectionIngest::TakeContainsFiles::__anon178972c30902

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanCaptureSource/Private/FootageIngest/LiveLinkFaceConnectionIngest.cpp, строка 858 · function

```
FLiveLinkFaceConnectionIngest::TakeContainsFiles::__anon178972c30902(const FGetTakeMetadataResponse::FFileObject& InFile)
```

Лямбда AST · строки 858–858

```
858 Захват лямбды — [&FileName]
858 Возвращает InFile.Name == FileName
```

<a id="sym-478588"></a>

## FLiveLinkFaceConnectionIngest::FLiveLinkFaceConnectionIngest

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanCaptureSource/Private/FootageIngest/LiveLinkFaceConnectionIngest.h, строка 15 · prototype

```
FLiveLinkFaceConnectionIngest::FLiveLinkFaceConnectionIngest(const FString & InDeviceIPAddress,uint16 InDeviceControlPort,bool bInShouldCompressDepthFiles)
```

[Разбор связанной реализации](symbols-0479.md#sym-478541)

<a id="sym-478589"></a>

## FLiveLinkFaceConnectionIngest::Startup

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanCaptureSource/Private/FootageIngest/LiveLinkFaceConnectionIngest.h, строка 22 · prototype

```
PRAGMA_DISABLE_DEPRECATION_WARNINGS void FLiveLinkFaceConnectionIngest::Startup(ETakeIngestMode InMode)
```

[Разбор связанной реализации](symbols-0479.md#sym-478543)

<a id="sym-478590"></a>

## FLiveLinkFaceConnectionIngest::Shutdown

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanCaptureSource/Private/FootageIngest/LiveLinkFaceConnectionIngest.h, строка 24 · prototype

```
PRAGMA_ENABLE_DEPRECATION_WARNINGS void FLiveLinkFaceConnectionIngest::Shutdown()
```

[Разбор связанной реализации](symbols-0479.md#sym-478545)

<a id="sym-478591"></a>

## FLiveLinkFaceConnectionIngest::GetTakes

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanCaptureSource/Private/FootageIngest/LiveLinkFaceConnectionIngest.h, строка 25 · prototype

```
void FLiveLinkFaceConnectionIngest::GetTakes(const TArray<TakeId> & InIdList,TPerTakeCallback<void> InCallback)
```

[Разбор связанной реализации](symbols-0479.md#sym-478546)

<a id="sym-478592"></a>

## FLiveLinkFaceConnectionIngest::RefreshTakeListAsync

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanCaptureSource/Private/FootageIngest/LiveLinkFaceConnectionIngest.h, строка 26 · prototype

```
void FLiveLinkFaceConnectionIngest::RefreshTakeListAsync(TCallback<void> InCallback)
```

[Разбор связанной реализации](symbols-0479.md#sym-478550)

<a id="sym-478593"></a>

## FLiveLinkFaceConnectionIngest::GetTakesOriginDirectory

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanCaptureSource/Private/FootageIngest/LiveLinkFaceConnectionIngest.h, строка 29 · prototype

```
const FString & FLiveLinkFaceConnectionIngest::GetTakesOriginDirectory() const
```

[Разбор связанной реализации](symbols-0479.md#sym-478544)

Комментарий исходника

```
~ FLiveLinkFaceIngestBase interface
```

<a id="sym-478594"></a>

## FLiveLinkFaceConnectionIngest::IsProcessing

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanCaptureSource/Private/FootageIngest/LiveLinkFaceConnectionIngest.h, строка 31 · prototype

```
bool FLiveLinkFaceConnectionIngest::IsProcessing() const
```

[Разбор связанной реализации](symbols-0479.md#sym-478555)

<a id="sym-478595"></a>

## FLiveLinkFaceConnectionIngest::CancelProcessing

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanCaptureSource/Private/FootageIngest/LiveLinkFaceConnectionIngest.h, строка 32 · prototype

```
void FLiveLinkFaceConnectionIngest::CancelProcessing(const TArray<TakeId> & InIdList)
```

[Разбор связанной реализации](symbols-0479.md#sym-478556)

<a id="sym-478596"></a>

## FLiveLinkFaceConnectionIngest::OnProgressReport

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanCaptureSource/Private/FootageIngest/LiveLinkFaceConnectionIngest.h, строка 47 · prototype

```
void FLiveLinkFaceConnectionIngest::OnProgressReport(const FString & InTakeName,float InProgress)
```

[Разбор связанной реализации](symbols-0479.md#sym-478548)

<a id="sym-478597"></a>

## FLiveLinkFaceConnectionIngest::OnExportFinished

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanCaptureSource/Private/FootageIngest/LiveLinkFaceConnectionIngest.h, строка 48 · prototype

```
void FLiveLinkFaceConnectionIngest::OnExportFinished(const FString & InTakeName,TProtocolResult<void> InResult)
```

[Разбор связанной реализации](symbols-0479.md#sym-478549)

<a id="sym-478598"></a>

## FLiveLinkFaceConnectionIngest::OnControlClientDisconnected

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanCaptureSource/Private/FootageIngest/LiveLinkFaceConnectionIngest.h, строка 50 · prototype

```
void FLiveLinkFaceConnectionIngest::OnControlClientDisconnected(const FString & InCause)
```

[Разбор связанной реализации](symbols-0479.md#sym-478551)

<a id="sym-478599"></a>

## FLiveLinkFaceConnectionIngest::CreateTakeMetadata

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanCaptureSource/Private/FootageIngest/LiveLinkFaceConnectionIngest.h, строка 52 · prototype

```
FLiveLinkFaceTakeMetadata FLiveLinkFaceConnectionIngest::CreateTakeMetadata(const FGetTakeMetadataResponse::FTakeObject & InTake)
```

[Разбор связанной реализации](symbols-0479.md#sym-478552)

<a id="sym-478600"></a>

## FLiveLinkFaceConnectionIngest::CreateVideoMetadata

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanCaptureSource/Private/FootageIngest/LiveLinkFaceConnectionIngest.h, строка 53 · prototype

```
FLiveLinkFaceVideoMetadata FLiveLinkFaceConnectionIngest::CreateVideoMetadata(const FGetTakeMetadataResponse::FVideoObject & InVideo)
```

[Разбор связанной реализации](symbols-0479.md#sym-478553)

<a id="sym-478601"></a>

## FLiveLinkFaceConnectionIngest::CreateAudioMetadata

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanCaptureSource/Private/FootageIngest/LiveLinkFaceConnectionIngest.h, строка 54 · prototype

```
FLiveLinkFaceAudioMetadata FLiveLinkFaceConnectionIngest::CreateAudioMetadata(const FGetTakeMetadataResponse::FAudioObject & InAudio)
```

[Разбор связанной реализации](symbols-0479.md#sym-478554)

<a id="sym-478602"></a>

## FLiveLinkFaceConnectionIngest::CancelAllExports

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanCaptureSource/Private/FootageIngest/LiveLinkFaceConnectionIngest.h, строка 56 · prototype

```
void FLiveLinkFaceConnectionIngest::CancelAllExports()
```

[Разбор связанной реализации](symbols-0479.md#sym-478557)

<a id="sym-478603"></a>

## FLiveLinkFaceConnectionIngest::CancelCleanup

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanCaptureSource/Private/FootageIngest/LiveLinkFaceConnectionIngest.h, строка 57 · prototype

```
void FLiveLinkFaceConnectionIngest::CancelCleanup(const FString & InTakeName)
```

[Разбор связанной реализации](symbols-0479.md#sym-478558)

<a id="sym-478604"></a>

## FLiveLinkFaceConnectionIngest::StartConnectTimer

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanCaptureSource/Private/FootageIngest/LiveLinkFaceConnectionIngest.h, строка 59 · prototype

```
void FLiveLinkFaceConnectionIngest::StartConnectTimer(bool bInInvokeDelay=false)
```

[Разбор связанной реализации](symbols-0479.md#sym-478564)

<a id="sym-478605"></a>

## FLiveLinkFaceConnectionIngest::StopConnectTimer

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanCaptureSource/Private/FootageIngest/LiveLinkFaceConnectionIngest.h, строка 60 · prototype

```
void FLiveLinkFaceConnectionIngest::StopConnectTimer()
```

[Разбор связанной реализации](symbols-0479.md#sym-478566)

<a id="sym-478606"></a>

## FLiveLinkFaceConnectionIngest::StartConnectTimer_GameThread

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanCaptureSource/Private/FootageIngest/LiveLinkFaceConnectionIngest.h, строка 61 · prototype

```
void FLiveLinkFaceConnectionIngest::StartConnectTimer_GameThread(float InInvokeDelay)
```

[Разбор связанной реализации](symbols-0479.md#sym-478568)

<a id="sym-478607"></a>

## FLiveLinkFaceConnectionIngest::StopConnectTimer_GameThread

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanCaptureSource/Private/FootageIngest/LiveLinkFaceConnectionIngest.h, строка 62 · prototype

```
void FLiveLinkFaceConnectionIngest::StopConnectTimer_GameThread()
```

[Разбор связанной реализации](symbols-0479.md#sym-478569)

<a id="sym-478608"></a>

## FLiveLinkFaceConnectionIngest::OnConnectTimer

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanCaptureSource/Private/FootageIngest/LiveLinkFaceConnectionIngest.h, строка 63 · prototype

```
void FLiveLinkFaceConnectionIngest::OnConnectTimer()
```

[Разбор связанной реализации](symbols-0479.md#sym-478570)

<a id="sym-478609"></a>

## FLiveLinkFaceConnectionIngest::ConnectControlClient

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanCaptureSource/Private/FootageIngest/LiveLinkFaceConnectionIngest.h, строка 65 · prototype

```
void FLiveLinkFaceConnectionIngest::ConnectControlClient(FCommsRequestParams InParams)
```

[Разбор связанной реализации](symbols-0479.md#sym-478571)

<a id="sym-478610"></a>

## FLiveLinkFaceConnectionIngest::CheckIfTakeExists

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanCaptureSource/Private/FootageIngest/LiveLinkFaceConnectionIngest.h, строка 66 · prototype

```
bool FLiveLinkFaceConnectionIngest::CheckIfTakeExists(const FString & InTakeName) const
```

[Разбор связанной реализации](symbols-0479.md#sym-478574)

<a id="sym-478611"></a>

## FLiveLinkFaceConnectionIngest::AddTakes

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanCaptureSource/Private/FootageIngest/LiveLinkFaceConnectionIngest.h, строка 67 · prototype

```
TArray<TakeId> FLiveLinkFaceConnectionIngest::AddTakes(const TArray<FGetTakeMetadataResponse::FTakeObject> & InTakeObjects)
```

[Разбор связанной реализации](symbols-0479.md#sym-478575)

<a id="sym-478612"></a>

## FLiveLinkFaceConnectionIngest::FindTakeIdByName

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanCaptureSource/Private/FootageIngest/LiveLinkFaceConnectionIngest.h, строка 69 · prototype

```
TProtocolResult<TakeId> FLiveLinkFaceConnectionIngest::FindTakeIdByName(const FString & InTakeName) const
```

[Разбор связанной реализации](symbols-0479.md#sym-478559)

<a id="sym-478613"></a>

## FLiveLinkFaceConnectionIngest::RemoveExportByName

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanCaptureSource/Private/FootageIngest/LiveLinkFaceConnectionIngest.h, строка 70 · prototype

```
void FLiveLinkFaceConnectionIngest::RemoveExportByName(const FString & InTakeName)
```

[Разбор связанной реализации](symbols-0479.md#sym-478560)

<a id="sym-478614"></a>

## FLiveLinkFaceConnectionIngest::FetchThumbnails

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanCaptureSource/Private/FootageIngest/LiveLinkFaceConnectionIngest.h, строка 72 · prototype

```
void FLiveLinkFaceConnectionIngest::FetchThumbnails(TArray<TakeId> InIdList)
```

[Разбор связанной реализации](symbols-0479.md#sym-478561)

<a id="sym-478615"></a>

## FLiveLinkFaceConnectionIngest::GetTakeNamesByIds

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanCaptureSource/Private/FootageIngest/LiveLinkFaceConnectionIngest.h, строка 73 · prototype

```
TArray<FString> FLiveLinkFaceConnectionIngest::GetTakeNamesByIds(TArray<TakeId> InTakeIds)
```

[Разбор связанной реализации](symbols-0479.md#sym-478563)

<a id="sym-478616"></a>

## FLiveLinkFaceConnectionIngest::InvokeGetTakesCallbackFromGameThread

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanCaptureSource/Private/FootageIngest/LiveLinkFaceConnectionIngest.h, строка 75 · prototype

```
void FLiveLinkFaceConnectionIngest::InvokeGetTakesCallbackFromGameThread()
```

[Разбор связанной реализации](symbols-0479.md#sym-478576)

<a id="sym-478617"></a>

## FLiveLinkFaceConnectionIngest::StartCaptureHandler

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanCaptureSource/Private/FootageIngest/LiveLinkFaceConnectionIngest.h, строка 77 · prototype

```
bool FLiveLinkFaceConnectionIngest::StartCaptureHandler(TSharedPtr<FBaseCommandArgs> InCommand)
```

[Разбор связанной реализации](symbols-0479.md#sym-478578)

<a id="sym-478618"></a>

## FLiveLinkFaceConnectionIngest::StopCaptureHandler

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanCaptureSource/Private/FootageIngest/LiveLinkFaceConnectionIngest.h, строка 78 · prototype

```
bool FLiveLinkFaceConnectionIngest::StopCaptureHandler(TSharedPtr<FBaseCommandArgs> InCommand)
```

[Разбор связанной реализации](symbols-0479.md#sym-478579)

<a id="sym-478619"></a>

## FLiveLinkFaceConnectionIngest::ClearCachedTakesWithEvent

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanCaptureSource/Private/FootageIngest/LiveLinkFaceConnectionIngest.h, строка 80 · prototype

```
void FLiveLinkFaceConnectionIngest::ClearCachedTakesWithEvent()
```

[Разбор связанной реализации](symbols-0479.md#sym-478580)

<a id="sym-478620"></a>

## FLiveLinkFaceConnectionIngest::RegisterForAllEvents

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanCaptureSource/Private/FootageIngest/LiveLinkFaceConnectionIngest.h, строка 82 · prototype

```
void FLiveLinkFaceConnectionIngest::RegisterForAllEvents()
```

[Разбор связанной реализации](symbols-0479.md#sym-478581)

<a id="sym-478621"></a>

## FLiveLinkFaceConnectionIngest::OnEvent

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanCaptureSource/Private/FootageIngest/LiveLinkFaceConnectionIngest.h, строка 83 · prototype

```
void FLiveLinkFaceConnectionIngest::OnEvent(TSharedPtr<FControlUpdate> InEvent)
```

[Разбор связанной реализации](symbols-0479.md#sym-478582)

<a id="sym-478622"></a>

## FLiveLinkFaceConnectionIngest::AddTakeByName

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanCaptureSource/Private/FootageIngest/LiveLinkFaceConnectionIngest.h, строка 85 · prototype

```
void FLiveLinkFaceConnectionIngest::AddTakeByName(const FString & InTakeName)
```

[Разбор связанной реализации](symbols-0479.md#sym-478583)

<a id="sym-478623"></a>

## FLiveLinkFaceConnectionIngest::RemoveTakeByName

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanCaptureSource/Private/FootageIngest/LiveLinkFaceConnectionIngest.h, строка 86 · prototype

```
void FLiveLinkFaceConnectionIngest::RemoveTakeByName(const FString & InTakeName)
```

[Разбор связанной реализации](symbols-0479.md#sym-478585)

<a id="sym-478624"></a>

## FLiveLinkFaceConnectionIngest::TakeContainsFiles

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanCaptureSource/Private/FootageIngest/LiveLinkFaceConnectionIngest.h, строка 88 · prototype

```
bool FLiveLinkFaceConnectionIngest::TakeContainsFiles(const FGetTakeMetadataResponse::FTakeObject & Take,const TArray<FString> & FileNames)
```

[Разбор связанной реализации](symbols-0479.md#sym-478586)

<a id="sym-478625"></a>

## FLiveLinkFaceIngestBase::FLiveLinkFaceIngestBase

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanCaptureSource/Private/FootageIngest/LiveLinkFaceFootageIngest.cpp, строка 31 · function

```
PRAGMA_DISABLE_DEPRECATION_WARNINGS FLiveLinkFaceIngestBase::FLiveLinkFaceIngestBase(bool bInShouldCompressDepthFiles)
```

AST · строки 31–34

```
32 Инициализирует — : bShouldCompressDepthFiles(bInShouldCompressDepthFiles)
33 Пустое тело функции.
```

<a id="sym-478626"></a>

## FLiveLinkFaceIngestBase::Shutdown

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanCaptureSource/Private/FootageIngest/LiveLinkFaceFootageIngest.cpp, строка 36 · function

```
void FLiveLinkFaceIngestBase::Shutdown()
```

AST · строки 36–41

```
39 Объявляет — TArray<TakeId> EmptyList;
40 Вызывает CancelProcessing(EmptyList)
```

<a id="sym-478627"></a>

## FLiveLinkFaceIngestBase::GetNumTakes

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanCaptureSource/Private/FootageIngest/LiveLinkFaceFootageIngest.cpp, строка 43 · function

```
int32 FLiveLinkFaceIngestBase::GetNumTakes() const
```

AST · строки 43–47

```
45 Объявляет — FScopeLock Lock(&TakeInfoCacheMutex);
46 Возвращает TakeInfoCache.Num()
```

<a id="sym-478628"></a>

## FLiveLinkFaceIngestBase::GetTakeIds

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanCaptureSource/Private/FootageIngest/LiveLinkFaceFootageIngest.cpp, строка 49 · function

```
TArray<TakeId> FLiveLinkFaceIngestBase::GetTakeIds() const
```

AST · строки 49–56

```
51 Объявляет — TArray<TakeId> TakeIds;
53 Объявляет — FScopeLock Lock(&TakeInfoCacheMutex);
54 Вызывает TakeInfoCache.GetKeys(TakeIds)
55 Возвращает TakeIds
```

<a id="sym-478629"></a>

## FLiveLinkFaceIngestBase::GetTakeInfo

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanCaptureSource/Private/FootageIngest/LiveLinkFaceFootageIngest.cpp, строка 58 · function

```
FMetaHumanTakeInfo FLiveLinkFaceIngestBase::GetTakeInfo(TakeId InId) const
```

AST · строки 58–65

```
60 Объявляет — FScopeLock Lock(&TakeInfoCacheMutex);
62 Вызывает check(TakeInfoCache.Contains(InId))
63 Объявляет — const FLiveLinkFaceTakeInfo& LiveLinkTakeInfo = TakeInfoCache[InId];
64 Возвращает LiveLinkTakeInfo.ConvertToMetaHumanTakeInfo(GetTakesOriginDirectory())
```

<a id="sym-478630"></a>

## FLiveLinkFaceIngestBase::GetTake

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanCaptureSource/Private/FootageIngest/LiveLinkFaceFootageIngest.cpp, строка 67 · function

```
void FLiveLinkFaceIngestBase::GetTake(TakeId InTaskTakeId,FTakeConversionTaskInfo & OutTaskInfo)
```

AST · строки 67–148

```
69 Записывает в OutTaskInfo.TakeInfo значение GetLiveLinkFaceTakeInfo(InTaskTakeId)
71 Если (TakeIngestStopTokens[InTaskTakeId].IsStopRequested())
73   Записывает в OutTaskInfo.bCanceled значение true
74   Завершает вызов без значения
77 Объявляет — FString TakesTargetRelativeDirectory = GetTakeIngestRelativePath(OutTaskInfo.TakeInfo);
80 Объявляет — const FString TargetIngestDirectory = TargetIngestBaseDirectory / TakesTargetRelativeDirectory;
81 Объявляет — const FString TargetIngestPackagePath = TargetIngestBasePackagePath / TakesTargetRelativeDirectory;
83 Если (!IFileManager::Get().DirectoryExists(*TargetIngestDirectory))
85   Объявляет — const bool bMakeTree = true;
86   Если (!IFileManager::Get().MakeDirectory(*TargetIngestDirectory, bMakeTree))
89     Записывает в OutTaskInfo.bHasErrors значение true
90     Записывает в OutTaskInfo.ErrorText значение FText::Format(LOCTEXT("IngestDirectoryError", "Unable to create ingest directory '{0}' for take '{1}'"), FText::FromString(TargetIngestDirectory), FText::FromString(OutTaskInfo.TakeInfo.GetTakeName()))
92     Завершает вызов без значения
97 Объявляет — FLiveLinkFaceTakeDataConverter TakeDataConverter;
99 Вызывает TakeDataConverter.OnProgress().BindLambda([this, &OutTaskInfo, InTaskTakeId](float InDataConverterProgress) { OutTaskInfo.Progress.store(InDataConverterProgress, std::memory_order_relaxed); float IndividualTaskProgress = OutTaskInfo.Progress.load(std::memory_order_relaxed); // Store the progress so it can be visualized in the UI TakeProgress[InTaskTakeId].store(IndividualTaskProgress, std::memory_order_relaxed); })
109 Вызывает TakeDataConverter.OnFinished().BindLambda([this, &OutTaskInfo, InTaskTakeId](TResult<void, FMetaHumanCaptureError> InResult) { if (InResult.IsValid()) { return; } FMetaHumanCaptureError Error = InResult.ClaimError(); if (Error.GetCode() == EMetaHumanCaptureError::AbortedByUser) { if (!OutTaskInfo.bHasErrors) { OutTaskInfo.bCanceled = true; } } else { // There is an error, cancel all tasks for specific take TakeIngestStopTokens[InTaskTakeId].RequestStop(); // Make sure we don't overwrite a previously notified error if (!OutTaskInfo.bHasErrors) { FText ErrorMessagePrefix = FText::Format(LOCTEXT("IngestError_ConversionMessagePrefix", "Conversion of data for take {0} failed"), FText::FromString(OutTaskInfo.TakeInfo.GetTakeName())); OutTaskInfo.bHasErrors = true; OutTaskInfo.ErrorText = FText::Format(LOCTEXT("IngestError_ConversionMessage", "{0}: {1}"), ErrorMessagePrefix, FText::FromString(Error.GetMessage())); } } })
141 Объявляет — FLiveLinkFaceTakeDataConverter::FConvertParams ConvertParams;
142 Записывает в ConvertParams.TakeInfo значение OutTaskInfo.TakeInfo
143 Записывает в ConvertParams.TargetIngestDirectory значение TargetIngestDirectory
144 Записывает в ConvertParams.TargetIngestPackagePath значение TargetIngestPackagePath
146 Объявляет — bool bInitialized = TakeDataConverter.Initialize(ConvertParams);
147 Записывает в OutTaskInfo.Result значение TakeDataConverter.Convert(TakeIngestStopTokens[InTaskTakeId])
```

<a id="sym-478631"></a>

## FLiveLinkFaceIngestBase::GetTake::__anon1a352f580102

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanCaptureSource/Private/FootageIngest/LiveLinkFaceFootageIngest.cpp, строка 100 · function

```
FLiveLinkFaceIngestBase::GetTake::__anon1a352f580102(float InDataConverterProgress)
```

Лямбда AST · строки 100–107

```
99 Захват лямбды — [this, &OutTaskInfo, InTaskTakeId]
101 Вызывает OutTaskInfo.Progress.store(InDataConverterProgress, std::memory_order_relaxed)
103 Объявляет — float IndividualTaskProgress = OutTaskInfo.Progress.load(std::memory_order_relaxed);
106 Вызывает TakeProgress[InTaskTakeId].store(IndividualTaskProgress, std::memory_order_relaxed)
```

<a id="sym-478632"></a>

## FLiveLinkFaceIngestBase::GetTake::__anon1a352f580202

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanCaptureSource/Private/FootageIngest/LiveLinkFaceFootageIngest.cpp, строка 110 · function

```
FLiveLinkFaceIngestBase::GetTake::__anon1a352f580202(TResult<void, FMetaHumanCaptureError> InResult)
```

Лямбда AST · строки 110–139

```
109 Захват лямбды — [this, &OutTaskInfo, InTaskTakeId]
111 Если (InResult.IsValid())
113   Завершает вызов без значения
116 Объявляет — FMetaHumanCaptureError Error = InResult.ClaimError();
118 Если (Error.GetCode() == EMetaHumanCaptureError::AbortedByUser)
120   Если (!OutTaskInfo.bHasErrors)
122     Записывает в OutTaskInfo.bCanceled значение true
125 Иначе
128   Вызывает TakeIngestStopTokens[InTaskTakeId].RequestStop()
131   Если (!OutTaskInfo.bHasErrors)
133     Объявляет — FText ErrorMessagePrefix = FText::Format(LOCTEXT("IngestError_ConversionMessagePrefix", "Conversion of data for take {0} failed"), FText::FromString(OutTaskInfo.TakeInfo.GetTakeName()));
135     Записывает в OutTaskInfo.bHasErrors значение true
136     Записывает в OutTaskInfo.ErrorText значение FText::Format(LOCTEXT("IngestError_ConversionMessage", "{0}: {1}"), ErrorMessagePrefix, FText::FromString(Error.GetMessage()))
```

<a id="sym-478633"></a>

## FLiveLinkFaceIngestBase::IsMetaHumanAnimatorTake

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanCaptureSource/Private/FootageIngest/LiveLinkFaceFootageIngest.cpp, строка 150 · function

```
bool FLiveLinkFaceIngestBase::IsMetaHumanAnimatorTake(const FString & Directory,const FLiveLinkFaceTakeInfo & TakeInfo)
```

AST · строки 150–162

```
152 Перебор — for (const FString& ExpectedFile : TakeInfo.TakeMetadata.GetMHAFileNames())
154   Объявляет — const FString& FilePath = Directory / ExpectedFile;
155   Если (!IFileManager::Get().FileExists(*FilePath))
157     Возвращает false
161 Возвращает true
```

<a id="sym-478634"></a>

## FLiveLinkFaceIngestBase::GetTakesProcessing

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanCaptureSource/Private/FootageIngest/LiveLinkFaceFootageIngest.cpp, строка 164 · function

```
void FLiveLinkFaceIngestBase::GetTakesProcessing(const TArray<TakeId> & InTakeIdList,TPerTakeCallback<void> InCallback,const FStopToken & InStopToken)
```

AST · строки 164–307

```
166 Объявляет — TPerTakeCallback<void> PerTakeCallbackInner = TPerTakeCallback<void>([this, UserPerTakeCallback = MoveTemp(InCallback)](TPerTakeResult<void> InResult) { if (InResult.Value.IsError()) { DeleteDataForTake(InResult.Key); RemoveTakeFromIngestCache(InResult.Key); } UserPerTakeCallback(MoveTemp(InResult)); }, EDelegateExecutionThread::InternalThread);
177 Объявляет — const int32 TakesToProcess = InTakeIdList.Num();
182 Объявляет — TArray<FTakeConversionTaskInfo> TaskInfoList;
183 Вызывает TaskInfoList.SetNum(TakesToProcess)
185 Перебор — for (TakeId TakeId : InTakeIdList)
187   Вызывает TakeIngestStopTokens.Emplace(TakeId, FStopToken())
188   Вызывает TakeProgress[TakeId].store(0.0f, std::memory_order_relaxed)
191   Объявляет — FScopeLock lock(&TakeProcessNameMutex);
192   Записывает в TakeProcessName[TakeId] значение LOCTEXT("ProgressBarPendingCaption", "Pending...")
196 Вызывает MHA_CPUPROFILER_EVENT_SCOPE(FLiveLinkFaceIngestBase::GetTakes)
198 Объявляет — EParallelForFlags ParallelForFlags = EParallelForFlags::Unbalanced;
201 Если (GetMutableDefault<UMetaHumanEditorSettings>()->bForceSerialIngestion)
203   Обновляет ParallelForFlags операцией |= с EParallelForFlags::ForceSingleThread
206 Объявляет — const int32 BatchSize = CalculateBatchSize(TakesToProcess);
207 Вызывает ParallelFor(TEXT("MetaHuman.CaptureSource.GetTakesAsync"), TakesToProcess, BatchSize, [this, &InTakeIdList, &InStopToken, &TaskInfoList, TakesToProcess](int32 TaskIndex) { const TakeId TaskTakeId = InTakeIdList[TaskIndex]; { FScopeLock lock(&TakeProcessNameMutex); TakeProcessName[TaskTakeId] = LOCTEXT("ProgressBarProcessingCaption", "Processing..."); } // Get a reference to the task info we are processing for this instance of the parallel for FTakeConversionTaskInfo& TaskInfo = TaskInfoList[TaskIndex]; UE_LOGF(LogMetaHumanCaptureSource, Display, "Processing take (%d of %d): %ls", TaskIndex + 1, TaskInfoList.Num(), *TaskInfo.TakeInfo.TakeOriginDirectory); // convert a single take; this is a virtual method so can be overridden GetTake(TaskTakeId, TaskInfo); }, ParallelForFlags)
225 Объявляет — TArray<FLiveLinkFaceTakeInfo> ConvertedTakes;
226 Объявляет — TArray<FLiveLinkFaceTakeDataConverter::FConvertResult> ConvertedResults;
227 Вызывает ConvertedTakes.Reserve(TaskInfoList.Num())
228 Вызывает ConvertedResults.Reserve(TaskInfoList.Num())
229 Перебор — for (const FTakeConversionTaskInfo& TaskInfo : TaskInfoList)
231   Если (!TaskInfo.bCanceled)
233     Если (TaskInfo.ErrorText.IsEmpty())
235       Вызывает ConvertedTakes.Add(TaskInfo.TakeInfo)
236       Вызывает ConvertedResults.Add(TaskInfo.Result)
238     Иначе
240       Объявляет — TPerTakeResult<void> TakeResult = TPerTakeResult<void>(TaskInfo.TakeInfo.Id, FMetaHumanCaptureError(EMetaHumanCaptureError::InternalError, TaskInfo.ErrorText.ToString()));
241       Вызывает PerTakeCallbackInner(MoveTemp(TakeResult))
244   Иначе
246     Объявляет — TResult<void, FMetaHumanCaptureError> TakeResult = ResultOk;
249     Если (!TaskInfo.bHasErrors)
251       Объявляет — FText Message = LOCTEXT("IngestError_Cancellation", "The ingest was aborted by the user");
252       Записывает в TakeResult значение FMetaHumanCaptureError(EMetaHumanCaptureError::AbortedByUser, Message.ToString())
254     Иначе
256       Записывает в TakeResult значение FMetaHumanCaptureError(EMetaHumanCaptureError::InternalError, TaskInfo.ErrorText.ToString())
258     Вызывает PerTakeCallbackInner(TPerTakeResult<void>(TaskInfo.TakeInfo.Id, MoveTemp(TakeResult)))
262 Вызывает TakeIngestStopTokens.Empty()
264 Если (!ConvertedTakes.IsEmpty())
266   Объявляет — TArray<FMetaHumanTake> Takes;
268   Выбор ветви — switch (Mode)
270     Ветка ETakeIngestMode::Async
272       Объявляет — TPromise<TArray<FMetaHumanTake>> TakePromise;
275       Вызывает AsyncTask(ENamedThreads::GameThread, [this, PerTakeCallback = MoveTemp(PerTakeCallbackInner), &TakePromise, &ConvertedTakes, &ConvertedResults]() mutable { TArray<FCreateAssetsData> CreateAssetsList = PrepareTakeAssets_GameThread(ConvertedResults, ConvertedTakes); TArray<FMetaHumanTake> Takes; FIngestAssetCreator::CreateAssets_GameThread(CreateAssetsList, Takes, MoveTemp(PerTakeCallback)); TakePromise.SetValue(Takes); })
286       Записывает в Takes значение TakePromise.GetFuture().Get()
287       Выходит из ближайшего цикла или switch — break;
290     Ветка ETakeIngestMode::Blocking
292       Вызывает check(IsInGameThread())
293       Объявляет — TArray<FCreateAssetsData> CreateAssetsList = PrepareTakeAssets_GameThread(ConvertedResults, ConvertedTakes);
295       Вызывает FIngestAssetCreator::CreateAssets_GameThread(CreateAssetsList, Takes, MoveTemp(PerTakeCallbackInner))
296       Выходит из ближайшего цикла или switch — break;
298     Ветка default
299       Выходит из ближайшего цикла или switch — break;
303   Объявляет — FScopeLock CurrentIngestedLock(&CurrentIngestedTakeMutex);
304   Записывает в CurrentIngestedTakes значение MoveTemp(Takes)
```

<a id="sym-478635"></a>

## FLiveLinkFaceIngestBase::GetTakesProcessing::__anon1a352f580302

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanCaptureSource/Private/FootageIngest/LiveLinkFaceFootageIngest.cpp, строка 167 · function

```
FLiveLinkFaceIngestBase::GetTakesProcessing::__anon1a352f580302(TPerTakeResult<void> InResult)
```

Лямбда AST · строки 167–175

```
166 Захват лямбды — [this, UserPerTakeCallback = MoveTemp(InCallback)]
168 Если (InResult.Value.IsError())
170   Вызывает DeleteDataForTake(InResult.Key)
171   Вызывает RemoveTakeFromIngestCache(InResult.Key)
174 Вызывает UserPerTakeCallback(MoveTemp(InResult))
```

<a id="sym-478636"></a>

## FLiveLinkFaceIngestBase::GetTakesProcessing::__anon1a352f580402

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanCaptureSource/Private/FootageIngest/LiveLinkFaceFootageIngest.cpp, строка 208 · function

```
FLiveLinkFaceIngestBase::GetTakesProcessing::__anon1a352f580402(int32 TaskIndex)
```

Лямбда AST · строки 208–222

```
207 Захват лямбды — [this, &InTakeIdList, &InStopToken, &TaskInfoList, TakesToProcess]
209 Объявляет — const TakeId TaskTakeId = InTakeIdList[TaskIndex];
211 Объявляет — FScopeLock lock(&TakeProcessNameMutex);
212 Записывает в TakeProcessName[TaskTakeId] значение LOCTEXT("ProgressBarProcessingCaption", "Processing...")
216 Объявляет — FTakeConversionTaskInfo& TaskInfo = TaskInfoList[TaskIndex];
217 Вызывает UE_LOGF(LogMetaHumanCaptureSource, Display, "Processing take (%d of %d): %ls", TaskIndex + 1, TaskInfoList.Num(), *TaskInfo.TakeInfo.TakeOriginDirectory)
220 Вызывает GetTake(TaskTakeId, TaskInfo)
```

<a id="sym-478637"></a>

## FLiveLinkFaceIngestBase::GetTakesProcessing::__anon1a352f580502

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanCaptureSource/Private/FootageIngest/LiveLinkFaceFootageIngest.cpp, строка 276 · function

```
FLiveLinkFaceIngestBase::GetTakesProcessing::__anon1a352f580502()
```

Лямбда AST · строки 276–284

```
275 Захват лямбды — [this, PerTakeCallback = MoveTemp(PerTakeCallbackInner), &TakePromise, &ConvertedTakes, &ConvertedResults]
277 Объявляет — TArray<FCreateAssetsData> CreateAssetsList = PrepareTakeAssets_GameThread(ConvertedResults, ConvertedTakes);
279 Объявляет — TArray<FMetaHumanTake> Takes;
281 Вызывает FIngestAssetCreator::CreateAssets_GameThread(CreateAssetsList, Takes, MoveTemp(PerTakeCallback))
283 Вызывает TakePromise.SetValue(Takes)
```

<a id="sym-478638"></a>

## FLiveLinkFaceIngestBase::GetTakes

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanCaptureSource/Private/FootageIngest/LiveLinkFaceFootageIngest.cpp, строка 309 · function

```
void FLiveLinkFaceIngestBase::GetTakes(const TArray<TakeId> & InTakeIdList,TPerTakeCallback<void> InCallback)
```

AST · строки 309–315

```
311 Вызывает ProcessTakes([TakeIdList = InTakeIdList, PerTakeCallback = MoveTemp(InCallback), this](const FStopToken& InStopToken) mutable { GetTakesProcessing(TakeIdList, PerTakeCallback, InStopToken); })
```

<a id="sym-478639"></a>

## FLiveLinkFaceIngestBase::GetTakes::__anon1a352f580602

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanCaptureSource/Private/FootageIngest/LiveLinkFaceFootageIngest.cpp, строка 312 · function

```
FLiveLinkFaceIngestBase::GetTakes::__anon1a352f580602(const FStopToken& InStopToken)
```

Лямбда AST · строки 312–314

```
311 Захват лямбды — [TakeIdList = InTakeIdList, PerTakeCallback = MoveTemp(InCallback), this]
313 Вызывает GetTakesProcessing(TakeIdList, PerTakeCallback, InStopToken)
```

<a id="sym-478640"></a>

## FLiveLinkFaceIngestBase::CalculateBatchSize

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanCaptureSource/Private/FootageIngest/LiveLinkFaceFootageIngest.cpp, строка 317 · function

```
int32 FLiveLinkFaceIngestBase::CalculateBatchSize(int32 InTakesToProcess)
```

AST · строки 317–324

```
319 Объявляет — const int32 WorkersAvailable = LowLevelTasks::FScheduler::Get().GetNumWorkers();
321 Объявляет — const int32 NumOfTakesInParallel = WorkersAvailable / 3;
323 Возвращает FMath::CeilToInt((float)InTakesToProcess / NumOfTakesInParallel)
```

<a id="sym-478641"></a>

## FLiveLinkFaceIngestBase::GetTakeIngestRelativePath

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanCaptureSource/Private/FootageIngest/LiveLinkFaceFootageIngest.cpp, строка 326 · function

```
FString FLiveLinkFaceIngestBase::GetTakeIngestRelativePath(const FLiveLinkFaceTakeInfo & InTakeInfo) const
```

AST · строки 326–341

```
328 Объявляет — const FString& TakesOriginDirectory = GetTakesOriginDirectory();
329 Объявляет — const FString TakePath = InTakeInfo.GetTakePath();
334 Объявляет — FString TakesTargetRelativeDirectory = InTakeInfo.TakeOriginDirectory.Mid(TakesOriginDirectory.Len());
335 Если (TakesTargetRelativeDirectory.IsEmpty())
337   Записывает в TakesTargetRelativeDirectory значение TakePath
340 Возвращает TakesTargetRelativeDirectory
```

<a id="sym-478642"></a>

## FLiveLinkFaceIngestBase::DeleteDataForTake

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanCaptureSource/Private/FootageIngest/LiveLinkFaceFootageIngest.cpp, строка 343 · function

```
void FLiveLinkFaceIngestBase::DeleteDataForTake(TakeId InId)
```

AST · строки 343–359

```
345 Объявляет — FScopeLock Lock(&TakeInfoCacheMutex);
346 Вызывает check(TakeInfoCache.Contains(InId))
347 Объявляет — const FLiveLinkFaceTakeInfo& TakeToDelete = TakeInfoCache[InId];
349 Объявляет — FString TakesTargetRelativeDirectory = GetTakeIngestRelativePath(TakeToDelete);
351 Объявляет — const FString PathToDirectory = TargetIngestBaseDirectory / TakesTargetRelativeDirectory;
352 Объявляет — const FString PathToAssets = TargetIngestBasePackagePath / TakesTargetRelativeDirectory;
354 Вызывает ExecuteFromGameThread(TEXT("TakeDataDeletion"), [PathToAssets, PathToDirectory]() { FIngestAssetCreator::RemoveAssetsByPath(PathToAssets); IFileManager::Get().DeleteDirectory(*PathToDirectory, true, true); })
```

<a id="sym-478643"></a>

## FLiveLinkFaceIngestBase::DeleteDataForTake::__anon1a352f580702

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanCaptureSource/Private/FootageIngest/LiveLinkFaceFootageIngest.cpp, строка 355 · function

```
FLiveLinkFaceIngestBase::DeleteDataForTake::__anon1a352f580702()
```

Лямбда AST · строки 355–358

```
354 Захват лямбды — [PathToAssets, PathToDirectory]
356 Вызывает FIngestAssetCreator::RemoveAssetsByPath(PathToAssets)
357 Вызывает IFileManager::Get().DeleteDirectory(*PathToDirectory, true, true)
```

<a id="sym-478644"></a>

## FLiveLinkFaceIngestBase::AddTakeInfo

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanCaptureSource/Private/FootageIngest/LiveLinkFaceFootageIngest.cpp, строка 361 · function

```
TakeId FLiveLinkFaceIngestBase::AddTakeInfo(FLiveLinkFaceTakeInfo && InTakeInfo)
```

AST · строки 361–376

```
363 Объявляет — FScopeLock Lock(&TakeInfoCacheMutex);
364 Объявляет — TakeId NewTakeId = GenerateNewTakeId();
365 Записывает в InTakeInfo.Id значение NewTakeId
366 Вызывает TakeInfoCache.Emplace(NewTakeId, Forward<FLiveLinkFaceTakeInfo>(InTakeInfo))
368 Вызывает TakeProgress.Emplace(NewTakeId, 0)
369 Вызывает TakeProgressFrameCount.Emplace(NewTakeId, 0)
370 Вызывает TakeProgressTotalFrames.Emplace(NewTakeId, 0)
372 Объявляет — FScopeLock ProcessNameLock(&TakeProcessNameMutex);
373 Вызывает TakeProcessName.Emplace(NewTakeId, FText())
375 Возвращает NewTakeId
```

<a id="sym-478645"></a>

## FLiveLinkFaceIngestBase::GenerateNewTakeId

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanCaptureSource/Private/FootageIngest/LiveLinkFaceFootageIngest.cpp, строка 378 · function

```
TakeId FLiveLinkFaceIngestBase::GenerateNewTakeId()
```

AST · строки 378–381

```
380 Возвращает ++CurrId
```

<a id="sym-478646"></a>

## FLiveLinkFaceIngestBase::ClearTakeInfoCache

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanCaptureSource/Private/FootageIngest/LiveLinkFaceFootageIngest.cpp, строка 383 · function

```
int32 FLiveLinkFaceIngestBase::ClearTakeInfoCache()
```

AST · строки 383–397

```
385 Объявляет — FScopeLock Lock(&TakeInfoCacheMutex);
386 Объявляет — int32 PreviousTakeCount = TakeInfoCache.Num();
387 Вызывает TakeInfoCache.Empty()
388 Вызывает TakeIngestStopTokens.Empty()
389 Вызывает TakeProgress.Empty()
390 Вызывает TakeProgressFrameCount.Empty()
391 Вызывает TakeProgressTotalFrames.Empty()
393 Объявляет — FScopeLock ProcessNameLock(&TakeProcessNameMutex);
394 Вызывает TakeProcessName.Empty()
396 Возвращает PreviousTakeCount
```

<a id="sym-478647"></a>

## FLiveLinkFaceIngestBase::RemoveTakeFromTakeCache

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanCaptureSource/Private/FootageIngest/LiveLinkFaceFootageIngest.cpp, строка 399 · function

```
void FLiveLinkFaceIngestBase::RemoveTakeFromTakeCache(TakeId InTakeId)
```

AST · строки 399–409

```
401 Объявляет — FScopeLock Lock(&TakeInfoCacheMutex);
402 Вызывает TakeInfoCache.Remove(InTakeId)
403 Вызывает TakeProgress.Remove(InTakeId)
404 Вызывает TakeProgressFrameCount.Remove(InTakeId)
405 Вызывает TakeProgressTotalFrames.Remove(InTakeId)
407 Объявляет — FScopeLock ProcessNameLock(&TakeProcessNameMutex);
408 Вызывает TakeProcessName.Remove(InTakeId)
```

<a id="sym-478648"></a>

## FLiveLinkFaceIngestBase::CancelProcessing

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanCaptureSource/Private/FootageIngest/LiveLinkFaceFootageIngest.cpp, строка 411 · function

```
void FLiveLinkFaceIngestBase::CancelProcessing(const TArray<TakeId> & InIdList)
```

AST · строки 411–431

```
413 Если (!InIdList.IsEmpty())
415   Перебор — for (TakeId TakeId : InIdList)
417     Вызывает TakeIngestStopTokens[TakeId].RequestStop()
420 Иначе
423   Перебор — for (TPair<TakeId, FStopToken> StopToken: TakeIngestStopTokens)
425     Вызывает StopToken.Value.RequestStop()
429   Вызывает FFootageIngest::CancelProcessing(InIdList)
```

<a id="sym-478649"></a>

## FLiveLinkFaceIngestBase::GetLiveLinkFaceTakeInfo

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanCaptureSource/Private/FootageIngest/LiveLinkFaceFootageIngest.cpp, строка 433 · function

```
FLiveLinkFaceTakeInfo FLiveLinkFaceIngestBase::GetLiveLinkFaceTakeInfo(TakeId InId) const
```

AST · строки 433–437

```
435 Объявляет — FScopeLock Lock(&TakeInfoCacheMutex);
436 Возвращает TakeInfoCache[InId]
```

<a id="sym-478650"></a>

## FLiveLinkFaceIngestBase::PrepareTakeAssets_GameThread

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanCaptureSource/Private/FootageIngest/LiveLinkFaceFootageIngest.cpp, строка 443 · function

```
TArray<FCreateAssetsData> FLiveLinkFaceIngestBase::PrepareTakeAssets_GameThread(const TArray<FLiveLinkFaceTakeDataConverter::FConvertResult> & InConvertResultList,const TArray<FLiveLinkFaceTakeInfo> & InTakeInfoList)
```

AST · строки 443–495

```
445 Вызывает check(InConvertResultList.Num() == InTakeInfoList.Num())
447 Объявляет — TArray<FCreateAssetsData> CreateAssetDataList;
448 Цикл — for (int32 Index = 0; Index < InConvertResultList.Num(); ++Index)
450   Объявляет — const FLiveLinkFaceTakeDataConverter::FConvertResult& ConvertResult = InConvertResultList[Index];
451   Объявляет — const FLiveLinkFaceTakeInfo& TakeInfo = InTakeInfoList[Index];
453   Объявляет — FCreateAssetsData CreateAssetData;
454   Объявляет — FCreateAssetsData::FViewData ViewData;
455   Объявляет — FCreateAssetsData::FImageSequenceData ImageSequenceData;
456   Объявляет — FCreateAssetsData::FAudioData AudioData;
458   Записывает в CreateAssetData.TakeId значение TakeInfo.Id
459   Записывает в CreateAssetData.PackagePath значение ConvertResult.TargetIngestPackagePath
461   Объявляет — const FString TakeName = TakeInfo.GetTakeName();
463   Записывает в ImageSequenceData.FrameRate значение TakeInfo.DepthMetadata.FrameRate
464   Записывает в ImageSequenceData.Name значение FString::Format(TEXT("{0}_RGB_MediaSource"), { TakeName })
465   Записывает в ImageSequenceData.SequenceDirectory значение ConvertResult.ImageSequenceDirectory
466   Записывает в ViewData.Video значение ImageSequenceData
467   Записывает в ViewData.Video.bTimecodePresent значение ConvertResult.bVideoTimecodePresent
468   Записывает в ViewData.Video.Timecode значение ConvertResult.VideoTimecode
469   Записывает в ViewData.Video.TimecodeRate значение ConvertResult.TimecodeRate
471   Записывает в ImageSequenceData.Name значение FString::Format(TEXT("{0}_Depth_MediaSource"), { TakeName })
472   Записывает в ImageSequenceData.SequenceDirectory значение ConvertResult.DepthSequenceDirectory
473   Записывает в ViewData.Depth значение ImageSequenceData
474   Записывает в ViewData.Depth.bTimecodePresent значение ConvertResult.bVideoTimecodePresent
475   Записывает в ViewData.Depth.Timecode значение ConvertResult.VideoTimecode
476   Записывает в ViewData.Depth.TimecodeRate значение ConvertResult.TimecodeRate
478   Вызывает CreateAssetData.Views.Add(ViewData)
480   Записывает в AudioData.Name значение FString::Format(TEXT("{0}_Audio"), { TakeName })
481   Записывает в AudioData.WAVFile значение ConvertResult.WAVFilePath
482   Записывает в AudioData.Timecode значение ConvertResult.AudioTimecode
483   Записывает в AudioData.TimecodeRate значение ConvertResult.TimecodeRate
484   Вызывает CreateAssetData.AudioClips.Add(AudioData)
486   Записывает в CreateAssetData.Calibration.Name значение FString::Format(TEXT("{0}_Calibration"), { TakeName })
487   Записывает в CreateAssetData.Calibration.CalibrationFile значение TakeInfo.GetCameraCalibrationFilePath()
489   Записывает в CreateAssetData.CaptureExcludedFrames значение ConvertResult.CaptureExcludedFrames
491   Вызывает CreateAssetDataList.Add(MoveTemp(CreateAssetData))
494 Возвращает CreateAssetDataList
```

<a id="sym-478651"></a>

## FLiveLinkFaceArchiveIngest::FLiveLinkFaceArchiveIngest

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanCaptureSource/Private/FootageIngest/LiveLinkFaceFootageIngest.cpp, строка 500 · function

```
FLiveLinkFaceArchiveIngest::FLiveLinkFaceArchiveIngest(const FString & InInputDirectory,bool bInShouldCompressDepthFiles)
```

AST · строки 500–505

```
501 Инициализирует — : FLiveLinkFaceIngestBase(bInShouldCompressDepthFiles) , InputDirectory{ InInputDirectory }
504 Вызывает FPaths::NormalizeDirectoryName(InputDirectory)
```

<a id="sym-478652"></a>

## FLiveLinkFaceArchiveIngest::~FLiveLinkFaceArchiveIngest

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanCaptureSource/Private/FootageIngest/LiveLinkFaceFootageIngest.cpp, строка 507 · function

```
FLiveLinkFaceArchiveIngest::~FLiveLinkFaceArchiveIngest()
```

AST · строки 507–512

```
509 Вызывает Shutdown()
511 Записывает в ProcessTakesAsyncTask значение nullptr
```

<a id="sym-478653"></a>

## FLiveLinkFaceArchiveIngest::Startup

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanCaptureSource/Private/FootageIngest/LiveLinkFaceFootageIngest.cpp, строка 514 · function

```
void FLiveLinkFaceArchiveIngest::Startup(ETakeIngestMode InMode)
```

AST · строки 514–522

```
516 Вызывает FLiveLinkFaceIngestBase::Startup(InMode)
518 Объявляет — FConnectionChangedEvent::EState ConnState = FPaths::DirectoryExists(*InputDirectory) ? FConnectionChangedEvent::EState::Connected : FConnectionChangedEvent::EState::Disconnected;
521 Вызывает PublishEvent<FConnectionChangedEvent>(ConnState)
```

<a id="sym-478654"></a>

## FLiveLinkFaceArchiveIngest::Shutdown

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanCaptureSource/Private/FootageIngest/LiveLinkFaceFootageIngest.cpp, строка 524 · function

```
void FLiveLinkFaceArchiveIngest::Shutdown()
```

AST · строки 524–529

```
526 Вызывает FLiveLinkFaceIngestBase::Shutdown()
528 Операция — RefreshTakeListTask ? RefreshTakeListTask->Abort() : void()
```

<a id="sym-478655"></a>

## FLiveLinkFaceArchiveIngest::RefreshTakeListAsync

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanCaptureSource/Private/FootageIngest/LiveLinkFaceFootageIngest.cpp, строка 531 · function

```
void FLiveLinkFaceArchiveIngest::RefreshTakeListAsync(IFootageIngestAPI::TCallback<void> InCallback)
```

AST · строки 531–557

```
533 Объявляет — int32 PreviousTakeCount = ClearTakeInfoCache();
535 Если (PreviousTakeCount != 0)
537   Вызывает PublishEvent<FTakeListResetEvent>()
540 Записывает в RefreshTakeListTask значение MakeUnique<FAbortableAsyncTask>([this, ClientCallback = MoveTemp(InCallback)](const FStopToken& InStopToken) mutable { TResult<void, FMetaHumanCaptureError> Result = ReadTakeList(InStopToken); ClientCallback(MoveTemp(Result)); })
544 Выбор ветви — switch (Mode)
546   Ветка ETakeIngestMode::Async
547     Вызывает RefreshTakeListTask->StartAsync()
548     Выходит из ближайшего цикла или switch — break;
550   Ветка ETakeIngestMode::Blocking
551     Вызывает RefreshTakeListTask->StartSync()
552     Выходит из ближайшего цикла или switch — break;
554   Ветка default
555     Выходит из ближайшего цикла или switch — break;
```

<a id="sym-478656"></a>

## FLiveLinkFaceArchiveIngest::RefreshTakeListAsync::__anon1a352f580802

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanCaptureSource/Private/FootageIngest/LiveLinkFaceFootageIngest.cpp, строка 540 · function

```
FLiveLinkFaceArchiveIngest::RefreshTakeListAsync::__anon1a352f580802(const FStopToken& InStopToken)
```

Лямбда AST · строки 540–543

```
540 Захват лямбды — [this, ClientCallback = MoveTemp(InCallback)]
541 Объявляет — TResult<void, FMetaHumanCaptureError> Result = ReadTakeList(InStopToken);
542 Вызывает ClientCallback(MoveTemp(Result))
```

<a id="sym-478657"></a>

## FLiveLinkFaceIngestBase::ReadTake

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanCaptureSource/Private/FootageIngest/LiveLinkFaceFootageIngest.cpp, строка 559 · function

```
FLiveLinkFaceTakeInfo FLiveLinkFaceIngestBase::ReadTake(const FString & CurrentDirectory)
```

AST · строки 559–643

```
560 Объявляет — FLiveLinkFaceTakeInfo TakeInfo;
564 Если (!FLiveLinkFaceMetadataParser::ParseTakeInfo(CurrentDirectory, TakeInfo))
566   Вызывает TakeInfo.Issues.Emplace(LOCTEXT("IngestError_TakeInfoParsingFailed", "Failed to parse take info"))
569 Если (!FLiveLinkFaceMetadataParser::ParseVideoMetadata(CurrentDirectory, TakeInfo.VideoMetadata))
571   Вызывает TakeInfo.Issues.Emplace(LOCTEXT("IngestError_VideoMetadataFailed", "Failed to parse video metadata"))
574 Если (!FLiveLinkFaceMetadataParser::ParseAudioMetadata(CurrentDirectory, TakeInfo.AudioMetadata))
576   Вызывает TakeInfo.Issues.Emplace(LOCTEXT("IngestError_AudioMetadataParsingFailed", "Failed to parse audio metadata"))
579 Вызывает FLiveLinkFaceMetadataParser::ParseThumbnail(CurrentDirectory, TakeInfo)
581 Объявляет — TOptional<FText> Result = TakeDurationExceedsLimit(TakeInfo.GetTakeDurationInSeconds());
582 Если (Result.IsSet())
584   Вызывает TakeInfo.Issues.Emplace(Result.GetValue())
586   Вызывает UE_LOGF(LogMetaHumanCaptureSource, Warning, "Allowed limit can be extended using \"au.SoundWaveImportLengthLimitInSeconds\"")
589 Объявляет — FString FolderName = FPaths::GetPathLeaf(CurrentDirectory);
590 Если (MetaHumanStringContainsWhitespace(FolderName))
592   Вызывает TakeInfo.Issues.Emplace(LOCTEXT("IngestError_TakeFolderContainsWhiteSpace", "Take Folder contains white space character(s)"))
595 Если (MetaHumanStringContainsWhitespace(TakeInfo.TakeMetadata.Subject))
597   Вызывает TakeInfo.Issues.Emplace(LOCTEXT("IngestError_SubjectContainsWhiteSpace", "Subject contains white space character(s)"))
600 Если (MetaHumanStringContainsWhitespace(TakeInfo.TakeMetadata.SlateName))
602   Вызывает TakeInfo.Issues.Emplace(LOCTEXT("IngestError_SlateNameContainsWhiteSpace", "Slate name contains white space character(s)"))
605 Если (!FCString::IsPureAnsi(*CurrentDirectory))
607   Вызывает TakeInfo.Issues.Emplace(LOCTEXT("IngestError_UnsupportedCharactersInTakeDirectoryPath", "Take path contains unsupported text characters"))
610 Объявляет — const FString& SlateName = TakeInfo.TakeMetadata.SlateName;
611 Если (!FCString::IsPureAnsi(*SlateName))
613   Объявляет — const FText Message = LOCTEXT("IngestError_UnsupportedCharactersInSlateName", "Slate name '{0}' contains unsupported text characters");
614   Вызывает TakeInfo.Issues.Emplace(FText::Format(Message, FText::FromString(SlateName)))
617 Объявляет — const FString& Subject = TakeInfo.TakeMetadata.Subject;
618 Если (!FCString::IsPureAnsi(*Subject))
620   Объявляет — const FText Message = LOCTEXT("IngestError_UnsupportedCharactersInSubjectName", "Subject name '{0}' contains unsupported text characters");
621   Вызывает TakeInfo.Issues.Emplace(FText::Format(Message, FText::FromString(Subject)))
624 Если (IsMetaHumanAnimatorTake(CurrentDirectory, TakeInfo))
629   Записывает в TakeInfo.DepthMetadata.bShouldCompressFiles значение bShouldCompressDepthFiles
631   Если (!FLiveLinkFaceMetadataParser::ParseDepthMetadata(CurrentDirectory, TakeInfo.DepthMetadata))
633     Вызывает TakeInfo.Issues.Emplace(LOCTEXT("IngestError_DepthMetadataFailed", "Failed to parse depth metadata"))
636 Иначе
639   Вызывает TakeInfo.Issues.Emplace(LOCTEXT("IngestError_UnsupportedTakeFormat", "Unsupported take format"))
642 Возвращает TakeInfo
```

<a id="sym-478658"></a>

## FLiveLinkFaceArchiveIngest::ReadTakeList

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanCaptureSource/Private/FootageIngest/LiveLinkFaceFootageIngest.cpp, строка 645 · function

```
TResult<void,FMetaHumanCaptureError> FLiveLinkFaceArchiveIngest::ReadTakeList(const FStopToken & InStopToken)
```

AST · строки 645–701

```
647 Объявляет — TResult<void, FMetaHumanCaptureError> Result = ResultOk;
650 Объявляет — TArray<FString> TakeDirectories;
651 Объявляет — const bool bIterationResult = IFileManager::Get().IterateDirectoryRecursively(*InputDirectory, [&](const TCHAR* InFileNameOrDirectory, bool bInIsDirectory) { if (InStopToken.IsStopRequested()) { Result = FMetaHumanCaptureError(EMetaHumanCaptureError::AbortedByUser); return false; } if (!bInIsDirectory) { const FString CurrentDirectory = FPaths::GetPath(InFileNameOrDirectory); const FString CurrentFileName = FPaths::GetCleanFilename(InFileNameOrDirectory); if (CurrentFileName == FLiveLinkFaceStaticFileNames::TakeMetadata) { TakeDirectories.Add(CurrentDirectory); } } return true; });
672 Если (Result.IsError())
674   Возвращает Result
676 Иначе
676   Если (!bIterationResult)
678     Возвращает FMetaHumanCaptureError(EMetaHumanCaptureError::InvalidArguments, "Invalid path to the takes directory.")
682 Объявляет — const int32 NumTakeDirectories = TakeDirectories.Num();
683 Цикл — for (int32 DirectoryIndex = 0; DirectoryIndex < NumTakeDirectories; ++DirectoryIndex)
685   Если (InStopToken.IsStopRequested())
687     Возвращает FMetaHumanCaptureError(EMetaHumanCaptureError::AbortedByUser)
690   Объявляет — const FString& CurrentDirectory = TakeDirectories[DirectoryIndex];
692   Вызывает UE_LOGF(LogMetaHumanCaptureSource, Display, "Parsing recording in folder (%d of %d): %ls", DirectoryIndex + 1, NumTakeDirectories, *CurrentDirectory)
694   Объявляет — FLiveLinkFaceTakeInfo TakeInfo = ReadTake(CurrentDirectory);
696   Объявляет — TakeId NewTakeId = AddTakeInfo(MoveTemp(TakeInfo));
697   Вызывает PublishEvent<FNewTakesAddedEvent>(NewTakeId)
700 Возвращает ResultOk
```

<a id="sym-478659"></a>

## FLiveLinkFaceArchiveIngest::ReadTakeList::__anon1a352f580902

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanCaptureSource/Private/FootageIngest/LiveLinkFaceFootageIngest.cpp, строка 652 · function

```
FLiveLinkFaceArchiveIngest::ReadTakeList::__anon1a352f580902(const TCHAR* InFileNameOrDirectory, bool bInIsDirectory)
```

Лямбда AST · строки 652–670

```
651 Захват лямбды — [&]
653 Если (InStopToken.IsStopRequested())
655   Записывает в Result значение FMetaHumanCaptureError(EMetaHumanCaptureError::AbortedByUser)
656   Возвращает false
659 Если (!bInIsDirectory)
661   Объявляет — const FString CurrentDirectory = FPaths::GetPath(InFileNameOrDirectory);
662   Объявляет — const FString CurrentFileName = FPaths::GetCleanFilename(InFileNameOrDirectory);
663   Если (CurrentFileName == FLiveLinkFaceStaticFileNames::TakeMetadata)
665     Вызывает TakeDirectories.Add(CurrentDirectory)
669 Возвращает true
```

<a id="sym-478660"></a>

## FLiveLinkFaceArchiveIngest::GetTakesOriginDirectory

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanCaptureSource/Private/FootageIngest/LiveLinkFaceFootageIngest.cpp, строка 703 · function

```
const FString & FLiveLinkFaceArchiveIngest::GetTakesOriginDirectory() const
```

Границы Ctags · строки 703–706

```
705 Возвращает InputDirectory
```

<a id="sym-478661"></a>

## FLiveLinkFaceIngestBase::FLiveLinkFaceIngestBase

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanCaptureSource/Private/FootageIngest/LiveLinkFaceFootageIngest.h, строка 23 · prototype

```
FLiveLinkFaceIngestBase::FLiveLinkFaceIngestBase(bool bInShouldCompressDepthFiles)
```

Вхождение вызова · строки 23–23

```
23 В теле другой функции вызывается FLiveLinkFaceIngestBase(bool bInShouldCompressDepthFiles). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-478662"></a>

## FLiveLinkFaceIngestBase::Shutdown

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanCaptureSource/Private/FootageIngest/LiveLinkFaceFootageIngest.h, строка 26 · prototype

```
void FLiveLinkFaceIngestBase::Shutdown()
```

[Разбор связанной реализации](symbols-0479.md#sym-478626)

Комментарий исходника

```
~ IFootageRetrievalAPI interface
```

<a id="sym-478663"></a>

## FLiveLinkFaceIngestBase::GetNumTakes

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanCaptureSource/Private/FootageIngest/LiveLinkFaceFootageIngest.h, строка 27 · prototype

```
int32 FLiveLinkFaceIngestBase::GetNumTakes() const
```

[Разбор связанной реализации](symbols-0479.md#sym-478627)

<a id="sym-478664"></a>

## FLiveLinkFaceIngestBase::GetTakeIds

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanCaptureSource/Private/FootageIngest/LiveLinkFaceFootageIngest.h, строка 28 · prototype

```
TArray<TakeId> FLiveLinkFaceIngestBase::GetTakeIds() const
```

[Разбор связанной реализации](symbols-0479.md#sym-478628)

<a id="sym-478665"></a>

## FLiveLinkFaceIngestBase::GetTakeInfo

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanCaptureSource/Private/FootageIngest/LiveLinkFaceFootageIngest.h, строка 29 · prototype

```
FMetaHumanTakeInfo FLiveLinkFaceIngestBase::GetTakeInfo(TakeId InId) const
```

[Разбор связанной реализации](symbols-0479.md#sym-478629)

<a id="sym-478666"></a>

## FLiveLinkFaceIngestBase::GetTakes

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanCaptureSource/Private/FootageIngest/LiveLinkFaceFootageIngest.h, строка 30 · prototype

```
void FLiveLinkFaceIngestBase::GetTakes(const TArray<TakeId> & InTakeIdList,TPerTakeCallback<void> InCallback)
```

[Разбор связанной реализации](symbols-0479.md#sym-478638)

<a id="sym-478667"></a>

## FLiveLinkFaceIngestBase::CancelProcessing

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanCaptureSource/Private/FootageIngest/LiveLinkFaceFootageIngest.h, строка 31 · prototype

```
void FLiveLinkFaceIngestBase::CancelProcessing(const TArray<TakeId> & InTakeIdList)
```

[Разбор связанной реализации](symbols-0479.md#sym-478648)

<a id="sym-478668"></a>

## FLiveLinkFaceIngestBase::GetTakesOriginDirectory

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanCaptureSource/Private/FootageIngest/LiveLinkFaceFootageIngest.h, строка 34 · prototype

```
const FString & FLiveLinkFaceIngestBase::GetTakesOriginDirectory() const
```

Явное объявление · строки 34–34

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-478669"></a>

## FLiveLinkFaceIngestBase::GetTake

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanCaptureSource/Private/FootageIngest/LiveLinkFaceFootageIngest.h, строка 48 · prototype

```
void FLiveLinkFaceIngestBase::GetTake(TakeId InTaskTakeId,FTakeConversionTaskInfo & OutTaskInfo)
```

[Разбор связанной реализации](symbols-0479.md#sym-478630)

Комментарий исходника

```
a virtual method to get an individual take
```

<a id="sym-478670"></a>

## FLiveLinkFaceIngestBase::IsMetaHumanAnimatorTake

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanCaptureSource/Private/FootageIngest/LiveLinkFaceFootageIngest.h, строка 51 · prototype

```
bool FLiveLinkFaceIngestBase::IsMetaHumanAnimatorTake(const FString & Directory,const FLiveLinkFaceTakeInfo & TakeInfo)
```

[Разбор связанной реализации](symbols-0479.md#sym-478633)

<a id="sym-478671"></a>

## FLiveLinkFaceIngestBase::GetTakesProcessing

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanCaptureSource/Private/FootageIngest/LiveLinkFaceFootageIngest.h, строка 53 · prototype

```
void FLiveLinkFaceIngestBase::GetTakesProcessing(const TArray<TakeId> & InTakeIdList,TPerTakeCallback<void> InCallback,const FStopToken & InStopToken)
```

[Разбор связанной реализации](symbols-0479.md#sym-478634)

<a id="sym-478672"></a>

## FLiveLinkFaceIngestBase::AddTakeInfo

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanCaptureSource/Private/FootageIngest/LiveLinkFaceFootageIngest.h, строка 54 · prototype

```
int32 FLiveLinkFaceIngestBase::AddTakeInfo(FLiveLinkFaceTakeInfo && InTakeInfo)
```

Реализация для этой записи пока не установлена.

<a id="sym-478673"></a>

## FLiveLinkFaceIngestBase::GetLiveLinkFaceTakeInfo

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanCaptureSource/Private/FootageIngest/LiveLinkFaceFootageIngest.h, строка 55 · prototype

```
FLiveLinkFaceTakeInfo FLiveLinkFaceIngestBase::GetLiveLinkFaceTakeInfo(TakeId InId) const
```

[Разбор связанной реализации](symbols-0479.md#sym-478649)

<a id="sym-478674"></a>

## FLiveLinkFaceIngestBase::ClearTakeInfoCache

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanCaptureSource/Private/FootageIngest/LiveLinkFaceFootageIngest.h, строка 56 · prototype

```
int32 FLiveLinkFaceIngestBase::ClearTakeInfoCache()
```

[Разбор связанной реализации](symbols-0479.md#sym-478646)

<a id="sym-478675"></a>

## FLiveLinkFaceIngestBase::RemoveTakeFromTakeCache

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanCaptureSource/Private/FootageIngest/LiveLinkFaceFootageIngest.h, строка 57 · prototype

```
void FLiveLinkFaceIngestBase::RemoveTakeFromTakeCache(TakeId InId)
```

[Разбор связанной реализации](symbols-0479.md#sym-478647)

<a id="sym-478676"></a>

## FLiveLinkFaceIngestBase::GetTakeIngestRelativePath

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanCaptureSource/Private/FootageIngest/LiveLinkFaceFootageIngest.h, строка 58 · prototype

```
FString FLiveLinkFaceIngestBase::GetTakeIngestRelativePath(const FLiveLinkFaceTakeInfo & InTakeInfo) const
```

[Разбор связанной реализации](symbols-0479.md#sym-478641)

<a id="sym-478677"></a>

## FLiveLinkFaceIngestBase::PrepareTakeAssets_GameThread

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanCaptureSource/Private/FootageIngest/LiveLinkFaceFootageIngest.h, строка 60 · prototype

```
TArray<FCreateAssetsData> FLiveLinkFaceIngestBase::PrepareTakeAssets_GameThread(const TArray<FLiveLinkFaceTakeDataConverter::FConvertResult> & InConvertResult,const TArray<FLiveLinkFaceTakeInfo> & InTakeInfoList)
```

[Разбор связанной реализации](symbols-0479.md#sym-478650)

<a id="sym-478678"></a>

## FLiveLinkFaceIngestBase::ReadTake

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanCaptureSource/Private/FootageIngest/LiveLinkFaceFootageIngest.h, строка 62 · prototype

```
FLiveLinkFaceTakeInfo FLiveLinkFaceIngestBase::ReadTake(const FString & CurrentDirectory)
```

[Разбор связанной реализации](symbols-0479.md#sym-478657)

<a id="sym-478679"></a>

## FLiveLinkFaceIngestBase::CalculateBatchSize

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanCaptureSource/Private/FootageIngest/LiveLinkFaceFootageIngest.h, строка 85 · prototype

```
int32 FLiveLinkFaceIngestBase::CalculateBatchSize(int32 InTakesToProcess)
```

[Разбор связанной реализации](symbols-0479.md#sym-478640)

Комментарий исходника

```
ParallelFor uses Background Workers to parallelize its work for each take.
We then instantiate 3 threads per each take and we wait until all 3 threads are done.
This causes "deadlock" because no more threads can be started to start the per take work, 
because all take work is waiting for it to end.

This function calculates the batch size based on how many threads are currently available.

Proper solution would be to not wait until the per take job is finish and therefore remove ParallelFor and 
use regular for to execute everything. This work requires a redesign of this and all other class that would be
affected by this change.
```

<a id="sym-478680"></a>

## FLiveLinkFaceIngestBase::DeleteDataForTake

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanCaptureSource/Private/FootageIngest/LiveLinkFaceFootageIngest.h, строка 87 · prototype

```
void FLiveLinkFaceIngestBase::DeleteDataForTake(TakeId InId)
```

[Разбор связанной реализации](symbols-0479.md#sym-478642)

<a id="sym-478681"></a>

## FLiveLinkFaceIngestBase::GenerateNewTakeId

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanCaptureSource/Private/FootageIngest/LiveLinkFaceFootageIngest.h, строка 88 · prototype

```
TakeId FLiveLinkFaceIngestBase::GenerateNewTakeId()
```

[Разбор связанной реализации](symbols-0479.md#sym-478645)

<a id="sym-478682"></a>

## FLiveLinkFaceArchiveIngest::FLiveLinkFaceArchiveIngest

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanCaptureSource/Private/FootageIngest/LiveLinkFaceFootageIngest.h, строка 99 · prototype

```
FLiveLinkFaceArchiveIngest::FLiveLinkFaceArchiveIngest(const FString & InInputDirectory,bool bInShouldCompressDepthFiles)
```

[Разбор связанной реализации](symbols-0479.md#sym-478651)

<a id="sym-478683"></a>

## FLiveLinkFaceArchiveIngest::~FLiveLinkFaceArchiveIngest

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanCaptureSource/Private/FootageIngest/LiveLinkFaceFootageIngest.h, строка 100 · prototype

```
FLiveLinkFaceArchiveIngest::~FLiveLinkFaceArchiveIngest()
```

[Разбор связанной реализации](symbols-0479.md#sym-478652)

<a id="sym-478684"></a>

## FLiveLinkFaceArchiveIngest::Startup

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanCaptureSource/Private/FootageIngest/LiveLinkFaceFootageIngest.h, строка 103 · prototype

```
void FLiveLinkFaceArchiveIngest::Startup(ETakeIngestMode InMode)
```

[Разбор связанной реализации](symbols-0479.md#sym-478653)

Комментарий исходника

```
~ IFootageRetrievalAPI interface
```

<a id="sym-478685"></a>

## FLiveLinkFaceArchiveIngest::Shutdown

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanCaptureSource/Private/FootageIngest/LiveLinkFaceFootageIngest.h, строка 104 · prototype

```
void FLiveLinkFaceArchiveIngest::Shutdown()
```

[Разбор связанной реализации](symbols-0479.md#sym-478654)

<a id="sym-478686"></a>

## FLiveLinkFaceArchiveIngest::RefreshTakeListAsync

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanCaptureSource/Private/FootageIngest/LiveLinkFaceFootageIngest.h, строка 105 · prototype

```
void FLiveLinkFaceArchiveIngest::RefreshTakeListAsync(TCallback<void> InCallback)
```

Реализация для этой записи пока не установлена.

<a id="sym-478687"></a>

## FLiveLinkFaceArchiveIngest::GetTakesOriginDirectory

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanCaptureSource/Private/FootageIngest/LiveLinkFaceFootageIngest.h, строка 108 · prototype

```
const FString & FLiveLinkFaceArchiveIngest::GetTakesOriginDirectory() const
```

[Разбор связанной реализации](symbols-0479.md#sym-478660)

Комментарий исходника

```
~ FLiveLinkFaceIngestBase interface
```

<a id="sym-478688"></a>

## FLiveLinkFaceArchiveIngest::ReadTakeList

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanCaptureSource/Private/FootageIngest/LiveLinkFaceFootageIngest.h, строка 111 · prototype

```
TResult<void,FMetaHumanCaptureError> FLiveLinkFaceArchiveIngest::ReadTakeList(const FStopToken & InStopToken)
```

[Разбор связанной реализации](symbols-0479.md#sym-478658)

<a id="sym-478689"></a>

## FLiveLinkFaceTakeMetadata::GetCommonFileNames

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanCaptureSource/Private/FootageIngest/LiveLinkFaceMetadata.cpp, строка 11 · function

```
TArray<FString> FLiveLinkFaceTakeMetadata::GetCommonFileNames() const
```

AST · строки 11–21

```
13 Возвращает { FLiveLinkFaceStaticFileNames::AudioMetadata, FLiveLinkFaceStaticFileNames::FrameLog, FLiveLinkFaceStaticFileNames::TakeMetadata, FLiveLinkFaceStaticFileNames::Thumbnail, FLiveLinkFaceStaticFileNames::VideoMetadata, MOVFileName() }
```

<a id="sym-478690"></a>

## FLiveLinkFaceTakeMetadata::GetMHAFileNames

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanCaptureSource/Private/FootageIngest/LiveLinkFaceMetadata.cpp, строка 23 · function

```
TArray<FString> FLiveLinkFaceTakeMetadata::GetMHAFileNames() const
```

AST · строки 23–31

```
25 Объявляет — TArray FileNames = GetCommonFileNames();
26 Вызывает FileNames.Append({ FLiveLinkFaceStaticFileNames::DepthData, FLiveLinkFaceStaticFileNames::DepthMetadata })
30 Возвращает FileNames
```

<a id="sym-478691"></a>

## FLiveLinkFaceTakeMetadata::GetARKitFileNames

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanCaptureSource/Private/FootageIngest/LiveLinkFaceMetadata.cpp, строка 33 · function

```
TArray<FString> FLiveLinkFaceTakeMetadata::GetARKitFileNames() const
```

AST · строки 33–46

```
35 Объявляет — TArray FileNames = GetCommonFileNames();
36 Если (bIsCalibrated)
38   Вызывает FileNames.Append(GetCalibratedBlendshapeFileNames())
40 Иначе
42   Объявляет — const FString BlendshapeFileName = FString::Format(TEXT("{0}.csv"), { CommonFileNamePrefix() });
43   Вызывает FileNames.Add(BlendshapeFileName)
45 Возвращает FileNames
```

<a id="sym-478692"></a>

## FLiveLinkFaceTakeMetadata::CommonFileNamePrefix

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanCaptureSource/Private/FootageIngest/LiveLinkFaceMetadata.cpp, строка 48 · function

```
FString FLiveLinkFaceTakeMetadata::CommonFileNamePrefix() const
```

AST · строки 48–51

```
50 Возвращает FString::Format(TEXT("{0}_{1}_{2}"), { SlateName, TakeNumber, Subject })
```

<a id="sym-478693"></a>

## FLiveLinkFaceTakeMetadata::GetCalibratedBlendshapeFileNames

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanCaptureSource/Private/FootageIngest/LiveLinkFaceMetadata.cpp, строка 53 · function

```
TArray<FString> FLiveLinkFaceTakeMetadata::GetCalibratedBlendshapeFileNames() const
```

AST · строки 53–61

```
55 Объявляет — FString Prefix = CommonFileNamePrefix();
56 Возвращает { FString::Format(TEXT("{0}_cal.csv"), { Prefix }), FString::Format(TEXT("{0}_neutral.csv"), { Prefix }), FString::Format(TEXT("{0}_raw.csv"), { Prefix }) }
```

<a id="sym-478694"></a>

## FLiveLinkFaceTakeMetadata::MOVFileName

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanCaptureSource/Private/FootageIngest/LiveLinkFaceMetadata.cpp, строка 63 · function

```
FString FLiveLinkFaceTakeMetadata::MOVFileName() const
```

AST · строки 63–66

```
65 Возвращает FString::Format(TEXT("{0}.mov"), { CommonFileNamePrefix() })
```

<a id="sym-478695"></a>

## FLiveLinkFaceTakeInfo::ConvertToMetaHumanTakeInfo

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanCaptureSource/Private/FootageIngest/LiveLinkFaceMetadata.cpp, строка 69 · function

```
PRAGMA_DISABLE_DEPRECATION_WARNINGS FMetaHumanTakeInfo FLiveLinkFaceTakeInfo::ConvertToMetaHumanTakeInfo(const FString & InTakesOriginDirectory) const
```

AST · строки 69–86

```
71 Объявляет — FMetaHumanTakeInfo TakeInfo;
72 Записывает в TakeInfo.Name значение GetTakeName()
73 Записывает в TakeInfo.Id значение Id
74 Записывает в TakeInfo.NumFrames значение TakeMetadata.NumFrames
75 Записывает в TakeInfo.FrameRate значение VideoMetadata.FrameRate
76 Записывает в TakeInfo.TakeNumber значение TakeMetadata.TakeNumber
77 Записывает в TakeInfo.Resolution значение VideoMetadata.Resolution
78 Записывает в TakeInfo.DepthResolution значение DepthMetadata.Resolution
79 Записывает в TakeInfo.Date значение TakeMetadata.Date
80 Записывает в TakeInfo.NumStreams значение 1
81 Записывает в TakeInfo.DeviceModel значение TakeMetadata.DeviceModel
82 Записывает в TakeInfo.RawThumbnailData значение RawThumbnailData
83 Записывает в TakeInfo.OutputDirectory значение GetOutputDirectory(InTakesOriginDirectory)
84 Записывает в TakeInfo.Issues значение Issues
85 Возвращает TakeInfo
```

<a id="sym-478696"></a>

## FLiveLinkFaceTakeInfo::GetTakeName

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanCaptureSource/Private/FootageIngest/LiveLinkFaceMetadata.cpp, строка 89 · function

```
PRAGMA_ENABLE_DEPRECATION_WARNINGS FString FLiveLinkFaceTakeInfo::GetTakeName() const
```

AST · строки 89–92

```
91 Возвращает FString::Format(TEXT("{0}_{1}"), { TakeMetadata.SlateName, TakeMetadata.TakeNumber })
```

<a id="sym-478697"></a>

## FLiveLinkFaceTakeInfo::GetTakePath

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanCaptureSource/Private/FootageIngest/LiveLinkFaceMetadata.cpp, строка 94 · function

```
FString FLiveLinkFaceTakeInfo::GetTakePath() const
```

AST · строки 94–97

```
96 Возвращает FString::Format(TEXT("{0}_{1}_{2}"), { TakeMetadata.SlateName, TakeMetadata.TakeNumber, TakeMetadata.Subject })
```

<a id="sym-478698"></a>

## FLiveLinkFaceTakeInfo::GetMOVFilePath

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanCaptureSource/Private/FootageIngest/LiveLinkFaceMetadata.cpp, строка 99 · function

```
FString FLiveLinkFaceTakeInfo::GetMOVFilePath() const
```

AST · строки 99–102

```
101 Возвращает FString::Format(TEXT("{0}/{1}"), { TakeOriginDirectory, TakeMetadata.MOVFileName() })
```

<a id="sym-478699"></a>

## FLiveLinkFaceTakeInfo::GetDepthFilePath

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanCaptureSource/Private/FootageIngest/LiveLinkFaceMetadata.cpp, строка 104 · function

```
FString FLiveLinkFaceTakeInfo::GetDepthFilePath() const
```

AST · строки 104–107

```
106 Возвращает FString::Format(TEXT("{0}/{1}"), { TakeOriginDirectory, FLiveLinkFaceStaticFileNames::DepthData })
```

<a id="sym-478700"></a>

## FLiveLinkFaceTakeInfo::GetFrameLogFilePath

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanCaptureSource/Private/FootageIngest/LiveLinkFaceMetadata.cpp, строка 109 · function

```
FString FLiveLinkFaceTakeInfo::GetFrameLogFilePath() const
```

AST · строки 109–112

```
111 Возвращает FString::Format(TEXT("{0}/{1}"), { TakeOriginDirectory, FLiveLinkFaceStaticFileNames::FrameLog })
```

<a id="sym-478701"></a>

## FLiveLinkFaceTakeInfo::GetCameraCalibrationFilePath

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanCaptureSource/Private/FootageIngest/LiveLinkFaceMetadata.cpp, строка 114 · function

```
FString FLiveLinkFaceTakeInfo::GetCameraCalibrationFilePath() const
```

AST · строки 114–117

```
116 Возвращает FString::Format(TEXT("{0}/{1}"), { TakeOriginDirectory, FLiveLinkFaceStaticFileNames::DepthMetadata })
```

<a id="sym-478702"></a>

## FLiveLinkFaceTakeInfo::GetOutputDirectory

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanCaptureSource/Private/FootageIngest/LiveLinkFaceMetadata.cpp, строка 119 · function

```
FString FLiveLinkFaceTakeInfo::GetOutputDirectory(const FString & InTakesOriginDirectory) const
```

AST · строки 119–122

```
121 Возвращает TakeOriginDirectory.Mid(InTakesOriginDirectory.Len())
```

<a id="sym-478703"></a>

## FLiveLinkFaceTakeInfo::GetTakeDurationInSeconds

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanCaptureSource/Private/FootageIngest/LiveLinkFaceMetadata.cpp, строка 124 · function

```
float FLiveLinkFaceTakeInfo::GetTakeDurationInSeconds() const
```

AST · строки 124–127

```
126 Возвращает static_cast<float>(TakeMetadata.NumFrames) / VideoMetadata.FrameRate
```

<a id="sym-478704"></a>

## FLiveLinkFaceMetadataParser::ParseOrientation

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanCaptureSource/Private/FootageIngest/LiveLinkFaceMetadata.cpp, строка 129 · function

```
EMediaOrientation FLiveLinkFaceMetadataParser::ParseOrientation(int32 InOrientation)
```

AST · строки 129–144

```
132 Выбор ветви — switch (InOrientation)
134   Ветка 1
135     Возвращает EMediaOrientation::Original
136   Ветка 2
137     Возвращает EMediaOrientation::CW180
138   Ветка 3
139     Возвращает EMediaOrientation::CW90
140   Ветка 4
141   Ветка default
142     Возвращает EMediaOrientation::CW270
```

<a id="sym-478705"></a>

## FLiveLinkFaceMetadataParser::ParseVideoMetadata

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanCaptureSource/Private/FootageIngest/LiveLinkFaceMetadata.cpp, строка 146 · function

```
bool FLiveLinkFaceMetadataParser::ParseVideoMetadata(const FString & InTakeDirectory,FLiveLinkFaceVideoMetadata & OutVideoMetadata)
```

AST · строки 146–189

```
148 Объявляет — const FString& VideoMetadataFile = InTakeDirectory / FLiveLinkFaceStaticFileNames::VideoMetadata;
150 Если (TSharedPtr<FJsonObject> VideoMetadataJson = ParseJsonObjectFromFile(VideoMetadataFile))
163   Объявляет — bool success = true;
164   Обновляет success операцией &= с VideoMetadataJson->TryGetNumberField(TEXT("FrameRate"), OutVideoMetadata.FrameRate)
166   Объявляет — const TSharedPtr<FJsonObject>* DimensionsJson;
167   Обновляет success операцией &= с VideoMetadataJson->TryGetObjectField(TEXT("Dimensions"), DimensionsJson)
168   Если (success)
170     Обновляет success операцией &= с DimensionsJson->ToSharedRef()->TryGetNumberField(TEXT("width"), OutVideoMetadata.Resolution.X)
171     Обновляет success операцией &= с DimensionsJson->ToSharedRef()->TryGetNumberField(TEXT("height"), OutVideoMetadata.Resolution.Y)
174   Обновляет success операцией &= с VideoMetadataJson->TryGetStringField(TEXT("Quality"), OutVideoMetadata.Quality)
175   Обновляет success операцией &= с VideoMetadataJson->TryGetNumberField(TEXT("JpegCompressionQuality"), OutVideoMetadata.JpegCompressionQuality)
177   Объявляет — int32 Orientation = 4;
178   Объявляет — bool bHasOrientation = VideoMetadataJson->HasField(TEXT("Orientation"));
179   Если (bHasOrientation)
181     Обновляет success операцией &= с VideoMetadataJson->TryGetNumberField(TEXT("Orientation"), Orientation)
183   Записывает в OutVideoMetadata.Orientation значение ParseOrientation(Orientation)
185   Возвращает success
188 Возвращает false
```

<a id="sym-478706"></a>

## FLiveLinkFaceMetadataParser::ParseDepthMetadata

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanCaptureSource/Private/FootageIngest/LiveLinkFaceMetadata.cpp, строка 191 · function

```
bool FLiveLinkFaceMetadataParser::ParseDepthMetadata(const FString & InTakeDirectory,FLiveLinkFaceDepthMetadata & OutDepthMetadata)
```

AST · строки 191–281

```
193 Объявляет — const FString& DepthMetadataFile = InTakeDirectory / FLiveLinkFaceStaticFileNames::DepthMetadata;
195 Если (TSharedPtr<FJsonObject> DepthMetadataJson = ParseJsonObjectFromFile(DepthMetadataFile))
197   Объявляет — bool success = true;
199   Обновляет success операцией &= с DepthMetadataJson->TryGetStringField(TEXT("Compression"), OutDepthMetadata.Compression)
200   Обновляет success операцией &= с DepthMetadataJson->TryGetNumberField(TEXT("PixelSize"), OutDepthMetadata.PixelSize)
201   Обновляет success операцией &= с DepthMetadataJson->TryGetNumberField(TEXT("DepthFrameRate"), OutDepthMetadata.FrameRate)
203   Объявляет — int32 Orientation = 4;
204   Объявляет — bool bHasOrientation = DepthMetadataJson->HasField(TEXT("Orientation"));
205   Если (bHasOrientation)
207     Обновляет success операцией &= с DepthMetadataJson->TryGetNumberField(TEXT("Orientation"), Orientation)
209   Записывает в OutDepthMetadata.Orientation значение ParseOrientation(Orientation)
211   Если (OutDepthMetadata.Compression == TEXT("Oodle"))
213     Объявляет — const TSharedPtr<FJsonObject>* OodleCompression;
214     Обновляет success операцией &= с DepthMetadataJson->TryGetObjectField(TEXT("Oodle"), OodleCompression)
215     Если (success)
217       Обновляет success операцией &= с OodleCompression->ToSharedRef()->TryGetStringField(TEXT("CompressionLevel"), OutDepthMetadata.OodleInfo.CompressionLevel)
218       Обновляет success операцией &= с OodleCompression->ToSharedRef()->TryGetStringField(TEXT("Compressor"), OutDepthMetadata.OodleInfo.Compressor)
219       Обновляет success операцией &= с OodleCompression->ToSharedRef()->TryGetStringField(TEXT("Version"), OutDepthMetadata.OodleInfo.Version)
223   Объявляет — const TArray<TSharedPtr<FJsonValue>>* LensDistortionLUTArray;
224   Обновляет success операцией &= с DepthMetadataJson->TryGetArrayField(TEXT("LensDistortionLookupTable"), LensDistortionLUTArray)
225   Если (success)
227     Перебор — for (const TSharedPtr<FJsonValue>& Value : *LensDistortionLUTArray)
229       Вызывает OutDepthMetadata.LensDistortionLookupTable.Add(Value->AsNumber())
233   Объявляет — const TArray<TSharedPtr<FJsonValue>>* InverseLensDistortionLUTArray;
234   Обновляет success операцией &= с DepthMetadataJson->TryGetArrayField(TEXT("InverseLensDistortionLookupTable"), InverseLensDistortionLUTArray)
235   Если (success)
237     Перебор — for (const TSharedPtr<FJsonValue>& Value : *InverseLensDistortionLUTArray)
239       Вызывает OutDepthMetadata.InverseLensDistortionLookupTable.Add(Value->AsNumber())
243   Объявляет — const TSharedPtr<FJsonObject>* IntrinsicMatrixReferenceDimensions;
244   Обновляет success операцией &= с DepthMetadataJson->TryGetObjectField(TEXT("IntrinsicMatrixReferenceDimensions"), IntrinsicMatrixReferenceDimensions)
245   Если (success)
247     Обновляет success операцией &= с IntrinsicMatrixReferenceDimensions->ToSharedRef()->TryGetNumberField(TEXT("Width"), OutDepthMetadata.IntrinsicMatrixReferenceDimensions.X)
248     Обновляет success операцией &= с IntrinsicMatrixReferenceDimensions->ToSharedRef()->TryGetNumberField(TEXT("Height"), OutDepthMetadata.IntrinsicMatrixReferenceDimensions.Y)
251   Объявляет — const TSharedPtr<FJsonObject>* DepthDimensions;
252   Обновляет success операцией &= с DepthMetadataJson->TryGetObjectField(TEXT("DepthDimensions"), DepthDimensions)
253   Если (success)
255     Обновляет success операцией &= с DepthDimensions->ToSharedRef()->TryGetNumberField(TEXT("Width"), OutDepthMetadata.Resolution.X)
256     Обновляет success операцией &= с DepthDimensions->ToSharedRef()->TryGetNumberField(TEXT("Height"), OutDepthMetadata.Resolution.Y)
259   Объявляет — const TSharedPtr<FJsonObject>* LensDistorionCenter;
260   Обновляет success операцией &= с DepthMetadataJson->TryGetObjectField(TEXT("LensDistortionCenter"), LensDistorionCenter)
261   Если (success)
263     Обновляет success операцией &= с LensDistorionCenter->ToSharedRef()->TryGetNumberField(TEXT("X"), OutDepthMetadata.LensDistortionCenter.X)
264     Обновляет success операцией &= с LensDistorionCenter->ToSharedRef()->TryGetNumberField(TEXT("Y"), OutDepthMetadata.LensDistortionCenter.Y)
267   Объявляет — const TArray<TSharedPtr<FJsonValue>>* IntrinsicMatrix;
268   Обновляет success операцией &= с DepthMetadataJson->TryGetArrayField(TEXT("IntrinsicMatrix"), IntrinsicMatrix)
269   Если (success)
271     Перебор — for (const TSharedPtr<FJsonValue>& Value : *IntrinsicMatrix)
273       Вызывает OutDepthMetadata.IntrinsicMatrix.Add(Value->AsNumber())
277   Возвращает success
280 Возвращает false
```

<a id="sym-478707"></a>

## FLiveLinkFaceMetadataParser::ParseAudioMetadata

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanCaptureSource/Private/FootageIngest/LiveLinkFaceMetadata.cpp, строка 283 · function

```
bool FLiveLinkFaceMetadataParser::ParseAudioMetadata(const FString & InTakeDirectory,FLiveLinkFaceAudioMetadata & OutAudioMetadata)
```

AST · строки 283–307

```
285 Объявляет — const FString& AudioMetadataFile = InTakeDirectory / FLiveLinkFaceStaticFileNames::AudioMetadata;
287 Если (TSharedPtr<FJsonObject> AudioMetadataJson = ParseJsonObjectFromFile(AudioMetadataFile))
296   Объявляет — bool success = true;
298   Обновляет success операцией &= с AudioMetadataJson->TryGetNumberField(TEXT("BitsPerChannel"), OutAudioMetadata.BitsPerChannel)
299   Обновляет success операцией &= с AudioMetadataJson->TryGetNumberField(TEXT("SampleRate"), OutAudioMetadata.SampleRate)
300   Обновляет success операцией &= с AudioMetadataJson->TryGetNumberField(TEXT("ChannelsPerFrame"), OutAudioMetadata.ChannelsPerFrame)
301   Обновляет success операцией &= с AudioMetadataJson->TryGetNumberField(TEXT("FormatFlags"), OutAudioMetadata.FormatFlags)
303   Возвращает success
306 Возвращает false
```

<a id="sym-478708"></a>

## FLiveLinkFaceMetadataParser::ParseTakeInfo

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanCaptureSource/Private/FootageIngest/LiveLinkFaceMetadata.cpp, строка 309 · function

```
bool FLiveLinkFaceMetadataParser::ParseTakeInfo(const FString & InTakeDirectory,FLiveLinkFaceTakeInfo & OutTakeInfo)
```

AST с фрагментами · строки 309–356

```
311 Объявляет — const FString& TakeMetadataFile = InTakeDirectory / FLiveLinkFaceStaticFileNames::TakeMetadata;
313 Объявляет — const TSharedPtr TakeMetadataJson = ParseJsonObjectFromFile(TakeMetadataFile);
315 Если (!TakeMetadataJson.IsValid())
317   Вызывает UE_LOGF(LogMetaHumanCaptureSource, Error, "Failed to parse JSON object from take metadata file")
318   Возвращает false
335 Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS TValueOrError<FLiveLinkFaceTakeMetadata, FMetaHumanCaptureError> ParseResult = ParseTakeMetadata(TakeMetadataJson);
338 Если (ParseResult.HasError())
340   Объявляет — const FMetaHumanCaptureError& Error = ParseResult.StealError();
341   Вызывает UE_LOGF(LogMetaHumanCaptureSource, Warning, "Failed to parse take metadata: %ls", *Error.GetMessage())
342   Возвращает false
344 Объявляет — PRAGMA_ENABLE_DEPRECATION_WARNINGS if (!ParseResult.HasValue())
348 Вызывает UE_LOGF(LogMetaHumanCaptureSource, Error, "Take metadata parse result did not contain an error but no value was provided")
349 Возвращает false
352 Записывает в OutTakeInfo.TakeMetadata значение ParseResult.StealValue()
353 Записывает в OutTakeInfo.TakeOriginDirectory значение InTakeDirectory
355 Возвращает true
```

<a id="sym-478709"></a>

## FLiveLinkFaceMetadataParser::ParseThumbnail

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanCaptureSource/Private/FootageIngest/LiveLinkFaceMetadata.cpp, строка 358 · function

```
bool FLiveLinkFaceMetadataParser::ParseThumbnail(const FString & InTakeDirectory,FLiveLinkFaceTakeInfo & OutTakeInfo)
```

AST · строки 358–363

```
360 Объявляет — const FString& ThumbnailFile = InTakeDirectory / FLiveLinkFaceStaticFileNames::Thumbnail;
362 Возвращает FFileHelper::LoadFileToArray(OutTakeInfo.RawThumbnailData, *ThumbnailFile)
```

<a id="sym-478710"></a>

## FLiveLinkFaceMetadataParser::ParseTakeMetadata

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanCaptureSource/Private/FootageIngest/LiveLinkFaceMetadata.cpp, строка 366 · function

```
PRAGMA_DISABLE_DEPRECATION_WARNINGS TValueOrError<FLiveLinkFaceTakeMetadata,FMetaHumanCaptureError> FLiveLinkFaceMetadataParser::ParseTakeMetadata(const TSharedPtr<FJsonObject> JsonObject)
```

AST · строки 366–397

```
368 Объявляет — FLiveLinkFaceTakeMetadata TakeMetadata;
370 Объявляет — FString DateString;
371 Объявляет — const TArray ParseErrors = { ParseString(JsonObject, TEXT("slate"), TakeMetadata.SlateName), ParseString(JsonObject, TEXT("appVersion"), TakeMetadata.AppVersion), ParseString(JsonObject, TEXT("deviceModel"), TakeMetadata.DeviceModel), ParseString(JsonObject, TEXT("subject"), TakeMetadata.Subject), ParseString(JsonObject, TEXT("identifier"), TakeMetadata.Identifier), ParseString(JsonObject, TEXT("date"), DateString), ParseNumber(JsonObject, TEXT("version"), TakeMetadata.Version), ParseNumber(JsonObject, TEXT("take"), TakeMetadata.TakeNumber), ParseNumber(JsonObject, TEXT("frames"), TakeMetadata.NumFrames), ParseBool(JsonObject, TEXT("calibrated"), TakeMetadata.bIsCalibrated) };
384 Объявляет — TArray Errors = ParseErrors.FilterByPredicate([](const TOptional<FMetaHumanCaptureError>& Error) { return Error.IsSet(); });
386 Если (!Errors.IsEmpty())
388   Возвращает MakeError(Errors[0].GetValue())
391 Если (!FDateTime::ParseIso8601(*DateString, TakeMetadata.Date))
393   Возвращает MakeError(FMetaHumanCaptureError(InternalError, FString::Format(TEXT("Failed to parse DateString '{0}' as an Iso8601 date"), { *DateString })))
396 Возвращает MakeValue(TakeMetadata)
```

<a id="sym-478711"></a>

## FLiveLinkFaceMetadataParser::ParseTakeMetadata::__anon6ae6770a0102

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanCaptureSource/Private/FootageIngest/LiveLinkFaceMetadata.cpp, строка 384 · function

```
FLiveLinkFaceMetadataParser::ParseTakeMetadata::__anon6ae6770a0102(const TOptional<FMetaHumanCaptureError>& Error)
```

Лямбда AST · строки 384–384

```
384 Захват лямбды — []
384 Возвращает Error.IsSet()
```

<a id="sym-478712"></a>

## FLiveLinkFaceMetadataParser::ParseString

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanCaptureSource/Private/FootageIngest/LiveLinkFaceMetadata.cpp, строка 399 · function

```
TOptional<FMetaHumanCaptureError> FLiveLinkFaceMetadataParser::ParseString(const TSharedPtr<FJsonObject> JsonObject,const FString & Key,FString & OutString)
```

AST · строки 399–406

```
401 Если (!JsonObject->TryGetStringField(Key, OutString))
403   Возвращает { CreateErrorForMissingJsonKey(Key) }
405 Возвращает {}
```

<a id="sym-478713"></a>

## FLiveLinkFaceMetadataParser::ParseNumber

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanCaptureSource/Private/FootageIngest/LiveLinkFaceMetadata.cpp, строка 408 · function

```
TOptional<FMetaHumanCaptureError> FLiveLinkFaceMetadataParser::ParseNumber(const TSharedPtr<FJsonObject> JsonObject,const FString & Key,int32 & OutNumber)
```

AST · строки 408–415

```
410 Если (!JsonObject->TryGetNumberField(Key, OutNumber))
412   Возвращает { CreateErrorForMissingJsonKey(Key) }
414 Возвращает {}
```

<a id="sym-478714"></a>

## FLiveLinkFaceMetadataParser::ParseBool

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanCaptureSource/Private/FootageIngest/LiveLinkFaceMetadata.cpp, строка 417 · function

```
TOptional<FMetaHumanCaptureError> FLiveLinkFaceMetadataParser::ParseBool(const TSharedPtr<FJsonObject> JsonObject,const FString & Key,bool & OutBool)
```

AST · строки 417–424

```
419 Если (!JsonObject->TryGetBoolField(Key, OutBool))
421   Возвращает { CreateErrorForMissingJsonKey(Key) }
423 Возвращает {}
```

<a id="sym-478715"></a>

## FLiveLinkFaceMetadataParser::CreateErrorForMissingJsonKey

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanCaptureSource/Private/FootageIngest/LiveLinkFaceMetadata.cpp, строка 426 · function

```
FMetaHumanCaptureError FLiveLinkFaceMetadataParser::CreateErrorForMissingJsonKey(const FString & Key)
```

AST · строки 426–429

```
428 Возвращает FMetaHumanCaptureError(NotFound, FString::Format(TEXT("Missing value for key '{0}' in Live Link Face Metadata"), {Key}))
```

<a id="sym-478716"></a>

## FLiveLinkFaceMetadataParser::ParseJsonArrayFromFile

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanCaptureSource/Private/FootageIngest/LiveLinkFaceMetadata.cpp, строка 432 · function

```
PRAGMA_ENABLE_DEPRECATION_WARNINGS TArray<TSharedPtr<FJsonValue>> FLiveLinkFaceMetadataParser::ParseJsonArrayFromFile(const FString & InFilePath)
```

AST · строки 432–444

```
434 Объявляет — FString JsonStringBuffer;
435 Объявляет — TArray<TSharedPtr<FJsonValue>> Result;
437 Если (FFileHelper::LoadFileToString(JsonStringBuffer, *InFilePath) && FJsonSerializer::Deserialize(TJsonReaderFactory<>::Create(JsonStringBuffer), Result))
440   Возвращает Result
443 Возвращает TArray<TSharedPtr<FJsonValue>>()
```

<a id="sym-478717"></a>

## FLiveLinkFaceMetadataParser::ParseJsonObjectFromFile

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanCaptureSource/Private/FootageIngest/LiveLinkFaceMetadata.cpp, строка 446 · function

```
TSharedPtr<FJsonObject> FLiveLinkFaceMetadataParser::ParseJsonObjectFromFile(const FString & InFilePath)
```

AST · строки 446–458

```
448 Объявляет — FString JsonStringBuffer;
449 Объявляет — TSharedPtr<FJsonObject> Result;
451 Если (FFileHelper::LoadFileToString(JsonStringBuffer, *InFilePath) && FJsonSerializer::Deserialize(TJsonReaderFactory<>::Create(JsonStringBuffer), Result))
454   Возвращает Result
457 Возвращает TSharedPtr<FJsonObject>()
```

<a id="sym-478718"></a>

## FLiveLinkFaceTakeMetadata::MOVFileName

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanCaptureSource/Private/FootageIngest/LiveLinkFaceMetadata.h, строка 33 · prototype

```
FString FLiveLinkFaceTakeMetadata::MOVFileName() const
```

[Разбор связанной реализации](symbols-0479.md#sym-478694)

<a id="sym-478719"></a>

## FLiveLinkFaceTakeMetadata::GetMHAFileNames

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanCaptureSource/Private/FootageIngest/LiveLinkFaceMetadata.h, строка 34 · prototype

```
TArray<FString> FLiveLinkFaceTakeMetadata::GetMHAFileNames() const
```

[Разбор связанной реализации](symbols-0479.md#sym-478690)

<a id="sym-478720"></a>

## FLiveLinkFaceTakeMetadata::GetCommonFileNames

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanCaptureSource/Private/FootageIngest/LiveLinkFaceMetadata.h, строка 35 · prototype

```
TArray<FString> FLiveLinkFaceTakeMetadata::GetCommonFileNames() const
```

[Разбор связанной реализации](symbols-0479.md#sym-478689)

<a id="sym-478721"></a>

## FLiveLinkFaceTakeMetadata::GetARKitFileNames

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanCaptureSource/Private/FootageIngest/LiveLinkFaceMetadata.h, строка 36 · prototype

```
TArray<FString> FLiveLinkFaceTakeMetadata::GetARKitFileNames() const
```

[Разбор связанной реализации](symbols-0479.md#sym-478691)

<a id="sym-478722"></a>

## FLiveLinkFaceTakeMetadata::CommonFileNamePrefix

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanCaptureSource/Private/FootageIngest/LiveLinkFaceMetadata.h, строка 39 · prototype

```
FString FLiveLinkFaceTakeMetadata::CommonFileNamePrefix() const
```

[Разбор связанной реализации](symbols-0479.md#sym-478692)

<a id="sym-478723"></a>

## FLiveLinkFaceTakeMetadata::GetCalibratedBlendshapeFileNames

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanCaptureSource/Private/FootageIngest/LiveLinkFaceMetadata.h, строка 40 · prototype

```
TArray<FString> FLiveLinkFaceTakeMetadata::GetCalibratedBlendshapeFileNames() const
```

[Разбор связанной реализации](symbols-0479.md#sym-478693)

<a id="sym-478724"></a>

## FLiveLinkFaceTakeInfo::GetTakeName

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanCaptureSource/Private/FootageIngest/LiveLinkFaceMetadata.h, строка 100 · prototype

```
FString FLiveLinkFaceTakeInfo::GetTakeName() const
```

[Разбор связанной реализации](symbols-0479.md#sym-478696)

<a id="sym-478725"></a>

## FLiveLinkFaceTakeInfo::GetTakePath

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanCaptureSource/Private/FootageIngest/LiveLinkFaceMetadata.h, строка 101 · prototype

```
FString FLiveLinkFaceTakeInfo::GetTakePath() const
```

[Разбор связанной реализации](symbols-0479.md#sym-478697)

<a id="sym-478726"></a>

## FLiveLinkFaceTakeInfo::GetMOVFilePath

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanCaptureSource/Private/FootageIngest/LiveLinkFaceMetadata.h, строка 102 · prototype

```
FString FLiveLinkFaceTakeInfo::GetMOVFilePath() const
```

[Разбор связанной реализации](symbols-0479.md#sym-478698)

<a id="sym-478727"></a>

## FLiveLinkFaceTakeInfo::GetDepthFilePath

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanCaptureSource/Private/FootageIngest/LiveLinkFaceMetadata.h, строка 103 · prototype

```
FString FLiveLinkFaceTakeInfo::GetDepthFilePath() const
```

[Разбор связанной реализации](symbols-0479.md#sym-478699)

<a id="sym-478728"></a>

## FLiveLinkFaceTakeInfo::GetFrameLogFilePath

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanCaptureSource/Private/FootageIngest/LiveLinkFaceMetadata.h, строка 104 · prototype

```
FString FLiveLinkFaceTakeInfo::GetFrameLogFilePath() const
```

[Разбор связанной реализации](symbols-0479.md#sym-478700)

<a id="sym-478729"></a>

## FLiveLinkFaceTakeInfo::GetCameraCalibrationFilePath

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanCaptureSource/Private/FootageIngest/LiveLinkFaceMetadata.h, строка 105 · prototype

```
FString FLiveLinkFaceTakeInfo::GetCameraCalibrationFilePath() const
```

[Разбор связанной реализации](symbols-0479.md#sym-478701)

<a id="sym-478730"></a>

## FLiveLinkFaceTakeInfo::GetOutputDirectory

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanCaptureSource/Private/FootageIngest/LiveLinkFaceMetadata.h, строка 106 · prototype

```
FString FLiveLinkFaceTakeInfo::GetOutputDirectory(const FString & InTakesOriginDirectory) const
```

[Разбор связанной реализации](symbols-0479.md#sym-478702)

<a id="sym-478731"></a>

## FLiveLinkFaceTakeInfo::GetTakeDurationInSeconds

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanCaptureSource/Private/FootageIngest/LiveLinkFaceMetadata.h, строка 107 · prototype

```
float FLiveLinkFaceTakeInfo::GetTakeDurationInSeconds() const
```

[Разбор связанной реализации](symbols-0479.md#sym-478703)

<a id="sym-478732"></a>

## FLiveLinkFaceTakeInfo::ConvertToMetaHumanTakeInfo

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanCaptureSource/Private/FootageIngest/LiveLinkFaceMetadata.h, строка 110 · prototype

```
PRAGMA_DISABLE_DEPRECATION_WARNINGS FMetaHumanTakeInfo FLiveLinkFaceTakeInfo::ConvertToMetaHumanTakeInfo(const FString & InTakesOriginDirectory) const
```

[Разбор связанной реализации](symbols-0479.md#sym-478695)

<a id="sym-478733"></a>

## FLiveLinkFaceMetadataParser::ParseOrientation

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanCaptureSource/Private/FootageIngest/LiveLinkFaceMetadata.h, строка 117 · prototype

```
EMediaOrientation FLiveLinkFaceMetadataParser::ParseOrientation(int32 InOrientation=4)
```

[Разбор связанной реализации](symbols-0479.md#sym-478704)

<a id="sym-478734"></a>

## FLiveLinkFaceMetadataParser::ParseVideoMetadata

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanCaptureSource/Private/FootageIngest/LiveLinkFaceMetadata.h, строка 118 · prototype

```
bool FLiveLinkFaceMetadataParser::ParseVideoMetadata(const FString & InTakeDirectory,FLiveLinkFaceVideoMetadata & OutVideoMetadata)
```

[Разбор связанной реализации](symbols-0479.md#sym-478705)

<a id="sym-478735"></a>

## FLiveLinkFaceMetadataParser::ParseDepthMetadata

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanCaptureSource/Private/FootageIngest/LiveLinkFaceMetadata.h, строка 119 · prototype

```
bool FLiveLinkFaceMetadataParser::ParseDepthMetadata(const FString & InTakeDirectory,FLiveLinkFaceDepthMetadata & OutDepthMetadata)
```

[Разбор связанной реализации](symbols-0479.md#sym-478706)

<a id="sym-478736"></a>

## FLiveLinkFaceMetadataParser::ParseAudioMetadata

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanCaptureSource/Private/FootageIngest/LiveLinkFaceMetadata.h, строка 120 · prototype

```
bool FLiveLinkFaceMetadataParser::ParseAudioMetadata(const FString & InTakeDirectory,FLiveLinkFaceAudioMetadata & OutAudioMetadata)
```

[Разбор связанной реализации](symbols-0479.md#sym-478707)

<a id="sym-478737"></a>

## FLiveLinkFaceMetadataParser::ParseTakeInfo

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanCaptureSource/Private/FootageIngest/LiveLinkFaceMetadata.h, строка 121 · prototype

```
bool FLiveLinkFaceMetadataParser::ParseTakeInfo(const FString & InTakeDirectory,FLiveLinkFaceTakeInfo & OutTakeInfo)
```

[Разбор связанной реализации](symbols-0479.md#sym-478708)

<a id="sym-478738"></a>

## FLiveLinkFaceMetadataParser::ParseThumbnail

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanCaptureSource/Private/FootageIngest/LiveLinkFaceMetadata.h, строка 122 · prototype

```
bool FLiveLinkFaceMetadataParser::ParseThumbnail(const FString & InTakeDirectory,FLiveLinkFaceTakeInfo & OutTakeInfo)
```

[Разбор связанной реализации](symbols-0479.md#sym-478709)

<a id="sym-478739"></a>

## FLiveLinkFaceMetadataParser::ParseTakeMetadata

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanCaptureSource/Private/FootageIngest/LiveLinkFaceMetadata.h, строка 126 · prototype

```
PRAGMA_DISABLE_DEPRECATION_WARNINGS TValueOrError<FLiveLinkFaceTakeMetadata,FMetaHumanCaptureError> FLiveLinkFaceMetadataParser::ParseTakeMetadata(const TSharedPtr<FJsonObject> JsonObject)
```

[Разбор связанной реализации](symbols-0479.md#sym-478710)

<a id="sym-478740"></a>

## FLiveLinkFaceMetadataParser::ParseString

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanCaptureSource/Private/FootageIngest/LiveLinkFaceMetadata.h, строка 127 · prototype

```
TOptional<FMetaHumanCaptureError> FLiveLinkFaceMetadataParser::ParseString(const TSharedPtr<FJsonObject> JsonObject,const FString & Key,FString & OutString)
```

[Разбор связанной реализации](symbols-0479.md#sym-478712)

<a id="sym-478741"></a>

## FLiveLinkFaceMetadataParser::ParseNumber

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanCaptureSource/Private/FootageIngest/LiveLinkFaceMetadata.h, строка 128 · prototype

```
TOptional<FMetaHumanCaptureError> FLiveLinkFaceMetadataParser::ParseNumber(const TSharedPtr<FJsonObject> JsonObject,const FString & Key,int32 & OutNumber)
```

[Разбор связанной реализации](symbols-0479.md#sym-478713)

<a id="sym-478742"></a>

## FLiveLinkFaceMetadataParser::ParseBool

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanCaptureSource/Private/FootageIngest/LiveLinkFaceMetadata.h, строка 129 · prototype

```
TOptional<FMetaHumanCaptureError> FLiveLinkFaceMetadataParser::ParseBool(const TSharedPtr<FJsonObject> JsonObject,const FString & Key,bool & OutBool)
```

[Разбор связанной реализации](symbols-0479.md#sym-478714)

<a id="sym-478743"></a>

## FLiveLinkFaceMetadataParser::CreateErrorForMissingJsonKey

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanCaptureSource/Private/FootageIngest/LiveLinkFaceMetadata.h, строка 130 · prototype

```
FMetaHumanCaptureError FLiveLinkFaceMetadataParser::CreateErrorForMissingJsonKey(const FString & Key)
```

[Разбор связанной реализации](symbols-0479.md#sym-478715)

<a id="sym-478744"></a>

## FLiveLinkFaceMetadataParser::ParseJsonArrayFromFile

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanCaptureSource/Private/FootageIngest/LiveLinkFaceMetadata.h, строка 132 · prototype

```
PRAGMA_ENABLE_DEPRECATION_WARNINGS TArray<TSharedPtr<class FJsonValue>> FLiveLinkFaceMetadataParser::ParseJsonArrayFromFile(const FString & InFilePath)
```

[Разбор связанной реализации](symbols-0479.md#sym-478716)

<a id="sym-478745"></a>

## FLiveLinkFaceMetadataParser::ParseJsonObjectFromFile

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanCaptureSource/Private/FootageIngest/LiveLinkFaceMetadata.h, строка 133 · prototype

```
TSharedPtr<class FJsonObject> FLiveLinkFaceMetadataParser::ParseJsonObjectFromFile(const FString & InFilePath)
```

[Разбор связанной реализации](symbols-0479.md#sym-478717)

<a id="sym-478746"></a>

## UE::MetaHuman::FResolutionResolver::Add

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanCaptureSource/Private/FootageIngest/ResolutionResolver.cpp, строка 15 · function

```
TValueOrError<FIntPoint,FResolutionResolver::EAddError> UE::MetaHuman::FResolutionResolver::Add(const FCubicTakeInfo::FCamera & InCamera)
```

AST · строки 15–37

```
17 Объявляет — TValueOrError<FIntPoint, EAddError> Resolution = GetCameraResolution(InCamera);
19 Если (Resolution.HasValue())
21   Если (CommonResolution == FIntPoint::NoneValue)
23     Записывает в CommonResolution значение Resolution.GetValue()
26   Если (CommonResolution != FIntPoint::NoneValue)
28     Обновляет bAllEqual операцией &= с Resolution.GetValue() == CommonResolution
30   Иначе
32     Записывает в bAllEqual значение false
36 Возвращает Resolution
```

<a id="sym-478747"></a>

## UE::MetaHuman::FResolutionResolver::Resolve

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanCaptureSource/Private/FootageIngest/ResolutionResolver.cpp, строка 39 · function

```
TValueOrError<FIntPoint,FResolutionResolver::EResolveError> UE::MetaHuman::FResolutionResolver::Resolve() const
```

AST · строки 39–49

```
41 Если (bAllEqual)
43   Возвращает MakeValue(CommonResolution)
45 Иначе
47   Возвращает MakeError(EResolveError::Mismatched)
```

<a id="sym-478748"></a>

## UE::MetaHuman::FResolutionResolver::GetCameraResolution

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanCaptureSource/Private/FootageIngest/ResolutionResolver.cpp, строка 51 · function

```
TValueOrError<FIntPoint,FResolutionResolver::EAddError> UE::MetaHuman::FResolutionResolver::GetCameraResolution(const FCubicTakeInfo::FCamera & InCamera) const
```

AST · строки 51–73

```
53 Если (InCamera.Resolution == FIntPoint::NoneValue)
55   Если (FPaths::DirectoryExists(InCamera.FramesPath))
57     Возвращает GetResolutionFromSingleImage(InCamera.FramesPath)
59   Иначе
61     Возвращает MakeError(EAddError::FramesPathDoesNotExist)
64 Иначе
71   Возвращает MakeValue(InCamera.Resolution)
```

<a id="sym-478749"></a>

## UE::MetaHuman::FResolutionResolver::GetResolutionFromSingleImage

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanCaptureSource/Private/FootageIngest/ResolutionResolver.cpp, строка 75 · function

```
TValueOrError<FIntPoint,FResolutionResolver::EAddError> UE::MetaHuman::FResolutionResolver::GetResolutionFromSingleImage(const FString & InDirectoryPath) const
```

AST · строки 75–117

```
77 Объявляет — FString FirstFilePath;
78 Объявляет — TArray<FString> SupportedExtensions = { TEXT("png"), TEXT("jpg"), TEXT("jpeg") };
80 Вызывает IFileManager::Get().IterateDirectory(*InDirectoryPath, [&FirstFilePath, &SupportedExtensions](const TCHAR* InFilenameOrDirectory, bool bInIsDirectory) mutable { if (!bInIsDirectory && SupportedExtensions.Contains(FPaths::GetExtension(InFilenameOrDirectory))) { FString FileNamePath = InFilenameOrDirectory; FPaths::NormalizeFilename(FileNamePath); FirstFilePath = MoveTemp(FileNamePath); // Returning false because we only need the first file return false; } return true; })
96 Если (FirstFilePath.IsEmpty())
98   Возвращает MakeError(EAddError::NoImagesFound)
101 Объявляет — TArray<uint8> RawFileData;
102 Если (!FFileHelper::LoadFileToArray(RawFileData, *FirstFilePath))
104   Возвращает MakeError(EAddError::ImageLoadFailed)
107 Объявляет — IImageWrapperModule& ImageWrapperModule = FModuleManager::LoadModuleChecked<IImageWrapperModule>(TEXT("ImageWrapper"));
108 Объявляет — EImageFormat ImageFormat = ImageWrapperModule.DetectImageFormat(RawFileData.GetData(), RawFileData.Num());
109 Объявляет — TSharedPtr<IImageWrapper> ImageWrapper = ImageWrapperModule.CreateImageWrapper(ImageFormat);
111 Если (!ImageWrapper.IsValid() || !ImageWrapper->SetCompressed(RawFileData.GetData(), RawFileData.Num()))
113   Возвращает MakeError(EAddError::InvalidImageWrapper)
116 Возвращает MakeValue(static_cast<int>(ImageWrapper->GetWidth()), static_cast<int>(ImageWrapper->GetHeight()))
```

<a id="sym-478750"></a>

## UE::MetaHuman::FResolutionResolver::GetResolutionFromSingleImage::__anonb7c9c7220102

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanCaptureSource/Private/FootageIngest/ResolutionResolver.cpp, строка 81 · function

```
UE::MetaHuman::FResolutionResolver::GetResolutionFromSingleImage::__anonb7c9c7220102(const TCHAR* InFilenameOrDirectory, bool bInIsDirectory)
```

Лямбда AST · строки 81–94

```
80 Захват лямбды — [&FirstFilePath, &SupportedExtensions]
82 Если (!bInIsDirectory && SupportedExtensions.Contains(FPaths::GetExtension(InFilenameOrDirectory)))
85   Объявляет — FString FileNamePath = InFilenameOrDirectory;
86   Вызывает FPaths::NormalizeFilename(FileNamePath)
87   Записывает в FirstFilePath значение MoveTemp(FileNamePath)
90   Возвращает false
93 Возвращает true
```

<a id="sym-478751"></a>

## UE::MetaHuman::FResolutionResolver::Add

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanCaptureSource/Private/FootageIngest/ResolutionResolver.h, строка 36 · prototype

```
TValueOrError<FIntPoint,EAddError> UE::MetaHuman::FResolutionResolver::Add(const FCubicTakeInfo::FCamera & Camera)
```

Реализация для этой записи пока не установлена.

<a id="sym-478752"></a>

## UE::MetaHuman::FResolutionResolver::Resolve

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanCaptureSource/Private/FootageIngest/ResolutionResolver.h, строка 37 · prototype

```
TValueOrError<FIntPoint,EResolveError> UE::MetaHuman::FResolutionResolver::Resolve() const
```

Реализация для этой записи пока не установлена.

<a id="sym-478753"></a>

## UE::MetaHuman::FResolutionResolver::GetCameraResolution

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanCaptureSource/Private/FootageIngest/ResolutionResolver.h, строка 40 · prototype

```
TValueOrError<FIntPoint,EAddError> UE::MetaHuman::FResolutionResolver::GetCameraResolution(const FCubicTakeInfo::FCamera & Camera) const
```

Реализация для этой записи пока не установлена.

<a id="sym-478754"></a>

## UE::MetaHuman::FResolutionResolver::GetResolutionFromSingleImage

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanCaptureSource/Private/FootageIngest/ResolutionResolver.h, строка 41 · prototype

```
TValueOrError<FIntPoint,EAddError> UE::MetaHuman::FResolutionResolver::GetResolutionFromSingleImage(const FString & InDirectoryPath) const
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 57](symbols-0479.md#sym-478748)

<a id="sym-478755"></a>

## FStereoReconstructionSystemIngest::FStereoReconstructionSystemIngest

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanCaptureSource/Private/FootageIngest/StereoReconstructionSystemIngest.cpp, строка 8 · function

```
PRAGMA_DISABLE_DEPRECATION_WARNINGS FStereoReconstructionSystemIngest::FStereoReconstructionSystemIngest(const FString & InInputDirectory,bool bInShouldCompressDepthFiles,bool bInCopyImagesToProject,TRange<float> InDepthDistance,EMetaHumanCaptureDepthPrecisionType InDepthPrecision,EMetaHumanCaptureDepthResolutionType InDepthResolution)
```

AST · строки 8–17

```
14 Инициализирует — : FCubicCameraSystemIngest(InInputDirectory, bInShouldCompressDepthFiles, bInCopyImagesToProject, InDepthPrecision, InDepthResolution), DepthDistance(MoveTemp(InDepthDistance))
16 Пустое тело функции.
```

<a id="sym-478756"></a>

## FStereoReconstructionSystemIngest::~FStereoReconstructionSystemIngest

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanCaptureSource/Private/FootageIngest/StereoReconstructionSystemIngest.cpp, строка 20 · prototype

```
PRAGMA_ENABLE_DEPRECATION_WARNINGS FStereoReconstructionSystemIngest::~FStereoReconstructionSystemIngest()
```

Явное объявление · строки 20–20

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-478757"></a>

## FStereoReconstructionSystemIngest::FStereoReconstructionSystemIngest

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanCaptureSource/Private/FootageIngest/StereoReconstructionSystemIngest.h, строка 15 · prototype

```
PRAGMA_DISABLE_DEPRECATION_WARNINGS FStereoReconstructionSystemIngest::FStereoReconstructionSystemIngest(const FString & InInputDirectory,bool bInShouldCompressDepthFiles,bool bInCopyImagesToProject,TRange<float> InDepthDistance,EMetaHumanCaptureDepthPrecisionType InDepthPrecision,EMetaHumanCaptureDepthResolutionType InDepthResolution)
```

[Разбор связанной реализации](symbols-0479.md#sym-478755)

<a id="sym-478758"></a>

## FStereoReconstructionSystemIngest::~FStereoReconstructionSystemIngest

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanCaptureSource/Private/FootageIngest/StereoReconstructionSystemIngest.h, строка 23 · prototype

```
PRAGMA_ENABLE_DEPRECATION_WARNINGS FStereoReconstructionSystemIngest::~FStereoReconstructionSystemIngest()
```

[Разбор связанной реализации](symbols-0479.md#sym-478756)

<a id="sym-478759"></a>

## IMetaHumanMediaAudioSourceReader::Create

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanCaptureSource/Private/FootageIngest/Utils/Apple/MetaHumanMediaSourceReader_Apple.cpp, строка 8 · function

```
TSharedPtr<IMetaHumanMediaAudioSourceReader> IMetaHumanMediaAudioSourceReader::Create()
```

AST · строки 8–13

```
10 Вызывает UE_LOGF(LogMetaHumanCaptureSource, Error, "MetaHumanMediaAudioSourceReader is not supported on this platform. Use Live Link Hub, or the Capture Manager Python / Blueprint ingest interface.")
12 Возвращает nullptr
```

<a id="sym-478760"></a>

## IMetaHumanMediaVideoSourceReader::Create

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanCaptureSource/Private/FootageIngest/Utils/Apple/MetaHumanMediaSourceReader_Apple.cpp, строка 15 · function

```
TSharedPtr<IMetaHumanMediaVideoSourceReader> IMetaHumanMediaVideoSourceReader::Create()
```

AST · строки 15–20

```
17 Вызывает UE_LOGF(LogMetaHumanCaptureSource, Error, "MetaHumanMediaVideoSourceReader is not supported on this platform. Use Live Link Hub, or the Capture Manager Python / Blueprint ingest interface.")
19 Возвращает nullptr
```

<a id="sym-478761"></a>

## FBaseCommandArgs::FBaseCommandArgs

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanCaptureSource/Private/FootageIngest/Utils/BaseCommand.cpp, строка 6 · function

```
PRAGMA_DISABLE_DEPRECATION_WARNINGS FBaseCommandArgs::FBaseCommandArgs(const FString & InCommandName)
```

AST · строки 6–9

```
7 Инициализирует — : CommandName(InCommandName)
8 Пустое тело функции.
```

<a id="sym-478762"></a>

## FBaseCommandArgs::GetCommandName

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanCaptureSource/Private/FootageIngest/Utils/BaseCommand.cpp, строка 11 · function

```
const FString & FBaseCommandArgs::GetCommandName() const
```

Границы Ctags · строки 11–14

```
13 Возвращает CommandName
```

<a id="sym-478763"></a>

## FCommandHandler::Execute

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanCaptureSource/Private/FootageIngest/Utils/CommandHandler.cpp, строка 7 · function

```
PRAGMA_DISABLE_DEPRECATION_WARNINGS bool FCommandHandler::Execute(TSharedPtr<FBaseCommandArgs> InCommandArgs)
```

AST · строки 7–18

```
9 Если (FExecutor* Executor = Executors.Find(InCommandArgs->GetCommandName()); Executor)
11   Если (Executor->IsBound())
13     Возвращает Executor->Execute(MoveTemp(InCommandArgs))
17 Возвращает false
```

<a id="sym-478764"></a>

## FCommandHandler::GetCommands

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanCaptureSource/Private/FootageIngest/Utils/CommandHandler.cpp, строка 21 · function

```
PRAGMA_ENABLE_DEPRECATION_WARNINGS TArray<FString> FCommandHandler::GetCommands() const
```

AST · строки 21–27

```
23 Объявляет — TArray<FString> Commands;
24 Вызывает Executors.GetKeys(Commands)
26 Возвращает Commands
```

<a id="sym-478765"></a>

## FCommandHandler::RegisterCommand

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanCaptureSource/Private/FootageIngest/Utils/CommandHandler.cpp, строка 29 · function

```
void FCommandHandler::RegisterCommand(const FString & InCommandName,FExecutor InExecutor)
```

AST · строки 29–35

```
31 Если (!Executors.Contains(InCommandName))
33   Вызывает Executors.Emplace(InCommandName, MoveTemp(InExecutor))
```

<a id="sym-478766"></a>

## FCommandHandler::DECLARE_DELEGATE_RetVal_OneParam

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanCaptureSource/Private/FootageIngest/Utils/CommandHandler.h, строка 12 · prototype

```
FCommandHandler::DECLARE_DELEGATE_RetVal_OneParam(bool,FExecutor,TSharedPtr<FBaseCommandArgs>)
```

Явное объявление · строки 12–12

```
Объявляет одноадресный делегат. Аргументы объявления — (bool,FExecutor,TSharedPtr<FBaseCommandArgs>). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:54  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, ReturnValueType(Param1Type))
```

<a id="sym-478767"></a>

## FCommandHandler::FCommandHandler

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanCaptureSource/Private/FootageIngest/Utils/CommandHandler.h, строка 14 · prototype

```
FCommandHandler::FCommandHandler()
```

Явное объявление · строки 14–14

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-478768"></a>

## FCommandHandler::~FCommandHandler

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanCaptureSource/Private/FootageIngest/Utils/CommandHandler.h, строка 15 · prototype

```
FCommandHandler::~FCommandHandler()
```

Явное объявление · строки 15–15

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-478769"></a>

## FCommandHandler::Execute

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanCaptureSource/Private/FootageIngest/Utils/CommandHandler.h, строка 17 · prototype

```
bool FCommandHandler::Execute(TSharedPtr<FBaseCommandArgs> InCommandArgs)
```

[Разбор связанной реализации](symbols-0479.md#sym-478763)

<a id="sym-478770"></a>

## FCommandHandler::GetCommands

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanCaptureSource/Private/FootageIngest/Utils/CommandHandler.h, строка 19 · prototype

```
TArray<FString> FCommandHandler::GetCommands() const
```

[Разбор связанной реализации](symbols-0479.md#sym-478764)

<a id="sym-478771"></a>

## FCommandHandler::RegisterCommand

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanCaptureSource/Private/FootageIngest/Utils/CommandHandler.h, строка 22 · prototype

```
void FCommandHandler::RegisterCommand(const FString & InCommandName,FExecutor InExecutor)
```

[Разбор связанной реализации](symbols-0479.md#sym-478765)

<a id="sym-478772"></a>

## IMetaHumanMediaAudioSourceReader::Create

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanCaptureSource/Private/FootageIngest/Utils/Dummy/MetaHumanMediaSourceReader_Dummy.cpp, строка 8 · function

```
TSharedPtr<IMetaHumanMediaAudioSourceReader> IMetaHumanMediaAudioSourceReader::Create()
```

AST · строки 8–13

```
10 Вызывает UE_LOGF(LogMetaHumanCaptureSource, Error, "MetaHumanMediaAudioSourceReader is not supported on this platform. Use Live Link Hub, or the Capture Manager Python / Blueprint ingest interface.")
12 Возвращает nullptr
```

<a id="sym-478773"></a>

## IMetaHumanMediaVideoSourceReader::Create

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanCaptureSource/Private/FootageIngest/Utils/Dummy/MetaHumanMediaSourceReader_Dummy.cpp, строка 15 · function

```
TSharedPtr<IMetaHumanMediaVideoSourceReader> IMetaHumanMediaVideoSourceReader::Create()
```

AST · строки 15–20

```
17 Вызывает UE_LOGF(LogMetaHumanCaptureSource, Error, "MetaHumanMediaVideoSourceReader is not supported on this platform. Use Live Link Hub, or the Capture Manager Python / Blueprint ingest interface.")
19 Возвращает nullptr
```

<a id="sym-478774"></a>

## DEFINE_LOG_CATEGORY_STATIC

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanCaptureSource/Private/FootageIngest/Utils/ImageSequenceWriter.cpp, строка 20 · prototype

```
THIRD_PARTY_INCLUDES_START THIRD_PARTY_INCLUDES_END DEFINE_LOG_CATEGORY_STATIC(LogMetaHumanImageSequenceWriter,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-424)

<a id="sym-478775"></a>

## FImageSequenceWriter::FImageSequenceWriter

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanCaptureSource/Private/FootageIngest/Utils/ImageSequenceWriter.cpp, строка 25 · prototype

```
FImageSequenceWriter::FImageSequenceWriter()
```

[Разбор связанной реализации](symbols-0479.md#sym-478779)

<a id="sym-478776"></a>

## FImageSequenceWriter::Open

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanCaptureSource/Private/FootageIngest/Utils/ImageSequenceWriter.cpp, строка 28 · prototype

```
bool FImageSequenceWriter::Open(const FString & InDirPath)
```

[Разбор связанной реализации](symbols-0479.md#sym-478781)

<a id="sym-478777"></a>

## FImageSequenceWriter::Append

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanCaptureSource/Private/FootageIngest/Utils/ImageSequenceWriter.cpp, строка 29 · prototype

```
bool FImageSequenceWriter::Append(IMediaTextureSample * InTexture)
```

[Разбор связанной реализации](symbols-0479.md#sym-478782)

<a id="sym-478778"></a>

## FImageSequenceWriter::Close

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanCaptureSource/Private/FootageIngest/Utils/ImageSequenceWriter.cpp, строка 30 · prototype

```
void FImageSequenceWriter::Close()
```

[Разбор связанной реализации](symbols-0479.md#sym-478783)

<a id="sym-478779"></a>

## FImageSequenceWriter::FImageSequenceWriter

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanCaptureSource/Private/FootageIngest/Utils/ImageSequenceWriter.cpp, строка 39 · function

```
FImageSequenceWriter::FImageSequenceWriter()
```

AST · строки 39–42

```
39 Инициализирует — : SequenceIndex(0), TransformInstance()
41 Записывает в TransformInstance значение tjInitTransform()
```

<a id="sym-478780"></a>

## FImageSequenceWriter::~FImageSequenceWriter

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanCaptureSource/Private/FootageIngest/Utils/ImageSequenceWriter.cpp, строка 44 · function

```
FImageSequenceWriter::~FImageSequenceWriter()
```

AST · строки 44–51

```
46 Если (TransformInstance)
48   Вызывает tjDestroy(TransformInstance)
49   Записывает в TransformInstance значение nullptr
```

<a id="sym-478781"></a>

## FImageSequenceWriter::Open

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanCaptureSource/Private/FootageIngest/Utils/ImageSequenceWriter.cpp, строка 53 · function

```
bool FImageSequenceWriter::Open(const FString & InDirPath)
```

AST · строки 53–65

```
56 Если (!FPlatformFileManager::Get().GetPlatformFile().CreateDirectoryTree(*InDirPath))
58   Вызывает UE_LOGF(LogMetaHumanImageSequenceWriter, Error, "Failed to create the image sequence directory: %ls", *InDirPath)
59   Возвращает false
62 Записывает в DirPath значение InDirPath
64 Возвращает true
```

<a id="sym-478782"></a>

## FImageSequenceWriter::Append

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanCaptureSource/Private/FootageIngest/Utils/ImageSequenceWriter.cpp, строка 67 · function

```
bool FImageSequenceWriter::Append(IMediaTextureSample * InTexture)
```

AST · строки 67–149

```
69 Объявляет — const FString JPEGFileName = FPaths::Combine(DirPath, FString::Printf(TEXT("video_%06d.jpg"), SequenceIndex));
71 Объявляет — const void* Buffer = InTexture->GetBuffer();
72 Вызывает checkf(Buffer != nullptr, TEXT("The texture should have a valid bitmap buffer"))
74 Вызывает checkf(InTexture->GetFormat() == EMediaTextureSampleFormat::Undefined, TEXT("Only MJPG textures are supported"))
76 Объявляет — TUniquePtr<IFileHandle> Handle(FPlatformFileManager::Get().GetPlatformFile().OpenWrite(*JPEGFileName));
78 Если (!Handle)
80   Вызывает UE_LOGF(LogMetaHumanImageSequenceWriter, Error, "Cannot open the file: %ls", *JPEGFileName)
81   Возвращает false
84 Если (InTexture->GetOrientation() == EMediaOrientation::Original)
86   Если (!Handle->Write(static_cast<const uint8*>(Buffer), InTexture->GetStride()) || !Handle->Flush())
88     Вызывает UE_LOGF(LogMetaHumanImageSequenceWriter, Error, "Cannot write the content of the file: %ls", *JPEGFileName)
89     Возвращает false
92 Иначе
93   Объявляет — const int32 MaxSize = tjBufSize(InTexture->GetDim().X, InTexture->GetDim().Y, TJSAMP_444);
94   Объявляет — tjtransform Transform;
95   Если (TransformBuffer.Num() < MaxSize)
97     Вызывает TransformBuffer.SetNum(MaxSize)
99   Записывает в Transform.customFilter значение nullptr
100   Записывает в Transform.data значение nullptr
101   Записывает в Transform.r.x значение 0
102   Записывает в Transform.r.y значение 0
103   Записывает в Transform.r.h значение InTexture->GetDim().X
104   Записывает в Transform.r.w значение InTexture->GetDim().Y
105   Выбор ветви — switch (InTexture->GetOrientation())
107     Ветка EMediaOrientation::CW90
108       Записывает в Transform.op значение TJXOP_ROT270
109       Выходит из ближайшего цикла или switch — break;
110     Ветка EMediaOrientation::CW180
111       Записывает в Transform.op значение TJXOP_ROT180
112       Выходит из ближайшего цикла или switch — break;
113     Ветка EMediaOrientation::CW270
114       Записывает в Transform.op значение TJXOP_ROT90
115       Выходит из ближайшего цикла или switch — break;
116     Ветка EMediaOrientation::Original
117     Ветка default
118       Записывает в Transform.op значение TJXOP_NONE
120   Записывает в Transform.options значение 0
121   Объявляет — unsigned char* OutBuffer = TransformBuffer.GetData();
122   Объявляет — unsigned long OutBufferSize = TransformBuffer.Num();
123   Если (0 != tjTransform(TransformInstance, static_cast<const unsigned char*>(InTexture->GetBuffer()), InTexture->GetStride(), 1, &OutBuffer, &OutBufferSize, &Transform, TJFLAG_NOREALLOC))
126     Объявляет — char* Error = tjGetErrorStr2(TransformInstance);
127     Если (Error == nullptr)
129       Записывает в Error значение tjGetErrorStr()
132     Объявляет — FString ErrorString(Error);
134     Вызывает UE_LOGF(LogMetaHumanImageSequenceWriter, Error, "Failed to apply transform to image: %d. Error: %ls", SequenceIndex, *ErrorString)
135     Возвращает false
137   Если (!Handle->Write(OutBuffer, OutBufferSize) || !Handle->Flush())
139     Вызывает UE_LOGF(LogMetaHumanImageSequenceWriter, Error, "Cannot write the content of the file: %ls", *JPEGFileName)
140     Возвращает false
144 Вызывает Handle->Flush()
146 Обновляет SequenceIndex операцией += с 1
148 Возвращает true
```

<a id="sym-478783"></a>

## FImageSequenceWriter::Close

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanCaptureSource/Private/FootageIngest/Utils/ImageSequenceWriter.cpp, строка 151 · function

```
void FImageSequenceWriter::Close()
```

AST · строки 151–158

```
153 Если (TransformInstance)
155   Вызывает tjDestroy(TransformInstance)
156   Записывает в TransformInstance значение nullptr
```

<a id="sym-478784"></a>

## IImageSequenceWriter::Create

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanCaptureSource/Private/FootageIngest/Utils/ImageSequenceWriter.cpp, строка 160 · function

```
TSharedPtr<IImageSequenceWriter,ESPMode::ThreadSafe> IImageSequenceWriter::Create()
```

Внешние ветви препроцессора по исходному тексту

```
#if WITH_LIBJPEGTURBO
```

AST · строки 160–163

```
162 Возвращает MakeShared<FImageSequenceWriter, ESPMode::ThreadSafe>()
```

<a id="sym-478785"></a>

## IImageSequenceWriter::Create

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanCaptureSource/Private/FootageIngest/Utils/ImageSequenceWriter.cpp, строка 167 · function

```
TSharedPtr<IImageSequenceWriter,ESPMode::ThreadSafe> IImageSequenceWriter::Create()
```

Внешние ветви препроцессора по исходному тексту

```
#if WITH_LIBJPEGTURBO → #else // WITH_LIBJPEGTURBO
```

AST · строки 167–171

```
169 Вызывает checkf(false, TEXT("Image sequence writer is not supported on this platform"))
170 Возвращает nullptr
```

<a id="sym-478786"></a>

## IImageSequenceWriter::Open

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanCaptureSource/Private/FootageIngest/Utils/ImageSequenceWriter.h, строка 12 · prototype

```
bool IImageSequenceWriter::Open(const FString & InDirPath)
```

Явное объявление · строки 12–12

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-478787"></a>

## IImageSequenceWriter::Append

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanCaptureSource/Private/FootageIngest/Utils/ImageSequenceWriter.h, строка 13 · prototype

```
bool IImageSequenceWriter::Append(IMediaTextureSample * InDirPath)
```

Явное объявление · строки 13–13

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-478788"></a>

## IImageSequenceWriter::Close

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanCaptureSource/Private/FootageIngest/Utils/ImageSequenceWriter.h, строка 14 · prototype

```
void IImageSequenceWriter::Close()
```

Явное объявление · строки 14–14

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-478789"></a>

## IImageSequenceWriter::~IImageSequenceWriter

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanCaptureSource/Private/FootageIngest/Utils/ImageSequenceWriter.h, строка 15 · prototype

```
IImageSequenceWriter::~IImageSequenceWriter()
```

Явное объявление · строки 15–15

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-478790"></a>

## IImageSequenceWriter::Create

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanCaptureSource/Private/FootageIngest/Utils/ImageSequenceWriter.h, строка 17 · prototype

```
TSharedPtr<IImageSequenceWriter,ESPMode::ThreadSafe> IImageSequenceWriter::Create()
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-0479.md#sym-478784) · [вариант 2](symbols-0479.md#sym-478785)

<a id="sym-478791"></a>

## UE::MetaHuman::Private::CreateTimecodeString

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanCaptureSource/Private/FootageIngest/Utils/IngestAssetCreator.cpp, строка 31 · function

```
FString UE::MetaHuman::Private::CreateTimecodeString(const FTimecode & InTimecode,const FFrameRate InFrameRate)
```

AST · строки 31–40

```
35 Возвращает FString::Printf( TEXT("(%s %s @ %.2f fps)"), *InTimecode.ToString(), InTimecode.bDropFrameFormat ? TEXT("DF") : TEXT("ND"), InFrameRate.AsDecimal() )
```

<a id="sym-478792"></a>

## UE::MetaHuman::Private::DetermineTakeVideoRate

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanCaptureSource/Private/FootageIngest/Utils/IngestAssetCreator.cpp, строка 43 · function

```
TOptional<FFrameRate> UE::MetaHuman::Private::DetermineTakeVideoRate(const FMetaHumanTake & InMetaHumanTake)
```

AST · строки 43–78

```
45 Объявляет — TArray<FFrameRate> VideoRates;
46 Вызывает VideoRates.Reserve(InMetaHumanTake.Views.Num())
48 Перебор — for (const FMetaHumanTakeView& View : InMetaHumanTake.Views)
50   Если (View.VideoTimecodeRate != FFrameRate())
52     Вызывает VideoRates.Emplace(View.VideoTimecodeRate)
54   Иначе
54     Если (View.Video && View.Video->FrameRateOverride != FFrameRate())
57       Вызывает VideoRates.Emplace(View.Video->FrameRateOverride)
61 Если (VideoRates.IsEmpty())
63   Возвращает {}
66 Объявляет — const FFrameRate FirstVideoRate = VideoRates[0];
68 Цикл — for (int32 Idx = 1; Idx < VideoRates.Num(); ++Idx)
70   Если (VideoRates[Idx] != FirstVideoRate)
73     Возвращает {}
77 Возвращает FirstVideoRate
```

<a id="sym-478793"></a>

## UE::MetaHuman::Private::CheckForAudioTimecodeOverride

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanCaptureSource/Private/FootageIngest/Utils/IngestAssetCreator.cpp, строка 80 · function

```
TOptional<FSoundWaveTimecodeInfo> UE::MetaHuman::Private::CheckForAudioTimecodeOverride(const UAssetImportTask * InAssetImportTask,const FMetaHumanTake & InMetaHumanTake,const FSoundWaveTimecodeInfo & InSoundWaveTimecodeInfo)
```

AST · строки 80–215

```
86 Если (!IsValid(InAssetImportTask))
88   Возвращает {}
91 Объявляет — const bool bTimecodeRateIsSampleRate = InSoundWaveTimecodeInfo.TimecodeRate == FFrameRate(InSoundWaveTimecodeInfo.NumSamplesPerSecond, 1);
92 Объявляет — const bool bSoundWaveTimecodeRateIsValid = InSoundWaveTimecodeInfo.TimecodeRate != FFrameRate() && !bTimecodeRateIsSampleRate;
94 Если (bTimecodeRateIsSampleRate)
96   Вызывает UE_LOGF( LogMetaHumanIngestAssetCreator, Display, "Embedded timecode rate is %.2f fps (the sample rate). " "This usually indicates there is no timecode rate information in the wav file: %ls", InSoundWaveTimecodeInfo.TimecodeRate.AsDecimal(), *InAssetImportTask->Filename )
106 Объявляет — TOptional<FSoundWaveTimecodeInfo> Override;
108 Объявляет — constexpr bool bTimecodeRollover = true;
109 Объявляет — const FFrameRate EmbeddedTimecodeRate = InSoundWaveTimecodeInfo.TimecodeRate;
110 Объявляет — const FTimecode EmbeddedTimecode = FTimecode(InSoundWaveTimecodeInfo.GetNumSecondsSinceMidnight(), EmbeddedTimecodeRate, bTimecodeRollover);
111 Объявляет — const TOptional<FFrameRate> TakeVideoRate = DetermineTakeVideoRate(InMetaHumanTake);
113 Если (InMetaHumanTake.bAudioTimecodePresent && InMetaHumanTake.AudioTimecodeRate != FFrameRate())
116   Объявляет — const FTimecode NewTimecode = InMetaHumanTake.AudioTimecode;
117   Объявляет — const FFrameRate NewTimecodeRate = InMetaHumanTake.AudioTimecodeRate;
118   Объявляет — const FTimespan Timespan = NewTimecode.ToTimespan(NewTimecodeRate);
120   Записывает в Override значение InSoundWaveTimecodeInfo
121   Записывает в Override->NumSamplesSinceMidnight значение Timespan.GetTotalSeconds() * Override->NumSamplesPerSecond
122   Записывает в Override->bTimecodeIsDropFrame значение NewTimecode.bDropFrameFormat
123   Записывает в Override->TimecodeRate значение NewTimecodeRate
125   Вызывает UE_LOGF( LogMetaHumanIngestAssetCreator, Display, "Overriding embedded audio timecode %ls with %ls. Taking the audio timecode from the take metadata file", *CreateTimecodeString(EmbeddedTimecode, EmbeddedTimecodeRate), *CreateTimecodeString(NewTimecode, NewTimecodeRate) )
133 Иначе
133   Если (InMetaHumanTake.bAudioTimecodePresent && TakeVideoRate)
137     Объявляет — const FTimecode NewTimecode = InMetaHumanTake.AudioTimecode;
138     Объявляет — const FFrameRate NewTimecodeRate = *TakeVideoRate;
139     Объявляет — const FTimespan Timespan = NewTimecode.ToTimespan(NewTimecodeRate);
141     Записывает в Override значение InSoundWaveTimecodeInfo
142     Записывает в Override->NumSamplesSinceMidnight значение Timespan.GetTotalSeconds() * Override->NumSamplesPerSecond
143     Записывает в Override->bTimecodeIsDropFrame значение NewTimecode.bDropFrameFormat
144     Записывает в Override->TimecodeRate значение NewTimecodeRate
146     Вызывает UE_LOGF( LogMetaHumanIngestAssetCreator, Warning, "Overriding embedded audio timecode %ls with %ls. " "Taking the audio timecode from the take metadata file but assuming the timecode rate matches the video rate", *CreateTimecodeString(EmbeddedTimecode, EmbeddedTimecodeRate), *CreateTimecodeString(NewTimecode, NewTimecodeRate) )
155   Иначе
155     Если (InMetaHumanTake.AudioTimecodeRate != FFrameRate())
158       Записывает в Override значение InSoundWaveTimecodeInfo
159       Записывает в Override->TimecodeRate значение InMetaHumanTake.AudioTimecodeRate
161       Объявляет — const FTimecode NewTimecode = FTimecode(Override->GetNumSecondsSinceMidnight(), Override->TimecodeRate, bTimecodeRollover);
163       Вызывает UE_LOGF( LogMetaHumanIngestAssetCreator, Display, "Overriding embedded audio timecode %ls with %ls. " "Taking the embedded audio timecode but with the timecode rate from the take metadata file", *CreateTimecodeString(EmbeddedTimecode, EmbeddedTimecodeRate), *CreateTimecodeString(NewTimecode, Override->TimecodeRate) )
172     Иначе
172       Если (!bSoundWaveTimecodeRateIsValid)
175         Если (TakeVideoRate)
178           Объявляет — const FFrameRate NewTimecodeRate = UE::CaptureData::EstimateSmpteTimecodeRate(*TakeVideoRate);
179           Записывает в Override значение InSoundWaveTimecodeInfo
180           Записывает в Override->TimecodeRate значение NewTimecodeRate
182           Объявляет — const FTimecode NewTimecode = FTimecode(Override->GetNumSecondsSinceMidnight(), Override->TimecodeRate, bTimecodeRollover);
184           Вызывает UE_LOGF( LogMetaHumanIngestAssetCreator, Display, "Overriding embedded audio timecode %ls with %ls. " "Taking the embedded audio timecode but estimating an SMPTE audio timecode rate from the video", *CreateTimecodeString(EmbeddedTimecode, EmbeddedTimecodeRate), *CreateTimecodeString(NewTimecode, Override->TimecodeRate) )
193         Иначе
197           Записывает в Override значение InSoundWaveTimecodeInfo
198           Записывает в Override->TimecodeRate значение FFrameRate(0, 1'000)
200           Объявляет — const FTimecode NewTimecode = FTimecode(Override->GetNumSecondsSinceMidnight(), Override->TimecodeRate, bTimecodeRollover);
202           Вызывает UE_LOGF( LogMetaHumanIngestAssetCreator, Display, "Overriding embedded audio timecode %ls with %ls. " "Taking the embedded audio timecode but we could not determine an audio timecode rate", *CreateTimecodeString(EmbeddedTimecode, EmbeddedTimecodeRate), *CreateTimecodeString(NewTimecode, Override->TimecodeRate) )
210           Вызывает check(false)
214 Возвращает Override
```

<a id="sym-478794"></a>

## UE::MetaHuman::Private::CheckMetadataForAudioTimecode

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanCaptureSource/Private/FootageIngest/Utils/IngestAssetCreator.cpp, строка 217 · function

```
TOptional<FSoundWaveTimecodeInfo> UE::MetaHuman::Private::CheckMetadataForAudioTimecode(const UAssetImportTask * InAssetImportTask,const FMetaHumanTake & InMetaHumanTake,const uint32 InSampleRate)
```

AST · строки 217–274

```
223 Объявляет — TOptional<FSoundWaveTimecodeInfo> Override;
225 Если (!IsValid(InAssetImportTask))
227   Возвращает Override
230 Если (InMetaHumanTake.bAudioTimecodePresent && InMetaHumanTake.AudioTimecodeRate != FFrameRate())
232   Объявляет — const FTimecode NewTimecode = InMetaHumanTake.AudioTimecode;
233   Объявляет — const FFrameRate NewTimecodeRate = InMetaHumanTake.AudioTimecodeRate;
234   Объявляет — const FTimespan Timespan = NewTimecode.ToTimespan(NewTimecodeRate);
236   Записывает в Override значение FSoundWaveTimecodeInfo()
237   Записывает в Override->NumSamplesPerSecond значение InSampleRate
238   Записывает в Override->NumSamplesSinceMidnight значение Timespan.GetTotalSeconds() * Override->NumSamplesPerSecond
239   Записывает в Override->bTimecodeIsDropFrame значение NewTimecode.bDropFrameFormat
240   Записывает в Override->TimecodeRate значение NewTimecodeRate
242   Вызывает UE_LOGF( LogMetaHumanIngestAssetCreator, Display, "No embedded audio timecode, using %ls instead. Taking the audio timecode from the take metadata file", *CreateTimecodeString(NewTimecode, Override->TimecodeRate) )
249 Иначе
249   Если (InMetaHumanTake.bAudioTimecodePresent)
251     Если (const TOptional<FFrameRate> TakeVideoRate = DetermineTakeVideoRate(InMetaHumanTake))
253       Объявляет — const FTimecode NewTimecode = InMetaHumanTake.AudioTimecode;
254       Объявляет — const FFrameRate NewTimecodeRate = *TakeVideoRate;
255       Объявляет — const FTimespan Timespan = NewTimecode.ToTimespan(NewTimecodeRate);
257       Записывает в Override значение FSoundWaveTimecodeInfo()
258       Записывает в Override->NumSamplesPerSecond значение InSampleRate
259       Записывает в Override->NumSamplesSinceMidnight значение Timespan.GetTotalSeconds() * Override->NumSamplesPerSecond
260       Записывает в Override->bTimecodeIsDropFrame значение NewTimecode.bDropFrameFormat
261       Записывает в Override->TimecodeRate значение NewTimecodeRate
263       Вызывает UE_LOGF( LogMetaHumanIngestAssetCreator, Display, "No embedded audio timecode, using %ls instead. " "Taking the audio timecode from the take metadata file but assuming the timecode rate matches the video rate", *CreateTimecodeString(NewTimecode, Override->TimecodeRate) )
273 Возвращает Override
```

<a id="sym-478795"></a>

## FIngestAssetCreator::CreateAssets_GameThread

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanCaptureSource/Private/FootageIngest/Utils/IngestAssetCreator.cpp, строка 278 · function

```
void FIngestAssetCreator::CreateAssets_GameThread(TArray<FCreateAssetsData> & InOutCreateAssetDataList,TArray<FMetaHumanTake> & InOutTakeList,FPerTakeCallback InPerTakeCallback)
```

AST · строки 278–298

```
282 Объявляет — TArray<TakeId> TakesToDelete;
283 Объявляет — auto PerTakesLambda = FPerTakeCallback([PerTakeCallback = MoveTemp(InPerTakeCallback), &TakesToDelete](FPerTakeResult InResult) mutable { if (InResult.Value.IsError() && InResult.Value.GetError().GetCode() != EMetaHumanCaptureError::Warning) { TakesToDelete.Add(InResult.Key); } PerTakeCallback(MoveTemp(InResult)); }, EDelegateExecutionThread::InternalThread);
293 Вызывает CreateTakeAssets_GameThread(InOutCreateAssetDataList, InOutTakeList, PerTakesLambda)
294 Вызывает DeleteFailedTakes(MoveTemp(TakesToDelete), InOutTakeList, InOutCreateAssetDataList)
296 Вызывает VerifyIngestedData_GameThread(InOutCreateAssetDataList, InOutTakeList, PerTakesLambda)
297 Вызывает DeleteFailedTakes(MoveTemp(TakesToDelete), InOutTakeList, InOutCreateAssetDataList)
```

<a id="sym-478796"></a>

## FIngestAssetCreator::CreateAssets_GameThread::__anon715f19160102

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanCaptureSource/Private/FootageIngest/Utils/IngestAssetCreator.cpp, строка 284 · function

```
FIngestAssetCreator::CreateAssets_GameThread::__anon715f19160102(FPerTakeResult InResult)
```

Лямбда AST · строки 284–291

```
283 Захват лямбды — [PerTakeCallback = MoveTemp(InPerTakeCallback), &TakesToDelete]
285 Если (InResult.Value.IsError() && InResult.Value.GetError().GetCode() != EMetaHumanCaptureError::Warning)
287   Вызывает TakesToDelete.Add(InResult.Key)
290 Вызывает PerTakeCallback(MoveTemp(InResult))
```

<a id="sym-478797"></a>

## FIngestAssetCreator::CreateTakeAssets_GameThread

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanCaptureSource/Private/FootageIngest/Utils/IngestAssetCreator.cpp, строка 300 · function

```
void FIngestAssetCreator::CreateTakeAssets_GameThread(TArray<FCreateAssetsData> & InOutCreateAssetsData,TArray<FMetaHumanTake> & OutTakes,const FPerTakeCallback & InPerTakeCallback)
```

AST · строки 300–519

```
304 Операция — struct FTakeAssetImportTaskInfo { // The index in the current OutTakes array that this import task info refers to int32 TakeEntryIndex = INDEX_NONE; // The index of the audio clip to import for the given FMetaHumanTake int32 AudioClipIndex = INDEX_NONE; // True if the task refers to importing camera calibration files bool bIsCameraCalibrationAsset = false; }
316 Объявляет — FScopedSlowTask CreateAssetsProgress(InOutCreateAssetsData.Num(), LOCTEXT("CreateAssetsTask", "Creating assets for ingested takes"));
317 Вызывает CreateAssetsProgress.MakeDialog()
320 Объявляет — TMap<TStrongObjectPtr<UAssetImportTask>, FTakeAssetImportTaskInfo> ImportTasksMap;
322 Объявляет — TArray<FMetaHumanCaptureError> AudioCreationErrors;
324 Цикл — for (int32 Index = 0; Index < InOutCreateAssetsData.Num(); ++Index)
326   Объявляет — FCreateAssetsData& CreateAssetData = InOutCreateAssetsData[Index];
328   Объявляет — FMetaHumanTake& Take = OutTakes.AddDefaulted_GetRef();
329   Записывает в Take.TakeId значение CreateAssetData.TakeId
331   Вызывает CreateAssetsProgress.EnterProgressFrame(1.0f, FText::Format(LOCTEXT("CreateAssetsForTakeMessage", "Creating assets ({0} of {1}) for {2}"), Index + 1, InOutCreateAssetsData.Num(), FText::FromString(CreateAssetData.PackagePath)))
334   Если (!CreateTakeAssetViews_GameThread(CreateAssetData, Take.Views))
336     Объявляет — FText Message = LOCTEXT("IngestError_ViewsCreation", "Failed to create views for assets");
337     Объявляет — FPerTakeResult TakeResult = FPerTakeResult(Take.TakeId, FMetaHumanCaptureError(EMetaHumanCaptureError::InternalError, Message.ToString()));
338     Вызывает InPerTakeCallback(MoveTemp(TakeResult))
340     Переходит к следующей итерации — continue;
345   Вызывает check(CreateAssetData.AudioClips.Num() < 2)
346   Цикл — for (int32 AudioClipIndex = 0; AudioClipIndex < CreateAssetData.AudioClips.Num(); ++AudioClipIndex)
348     Объявляет — FCreateAssetsData::FAudioData& Audio = CreateAssetData.AudioClips[AudioClipIndex];
350     Записывает в Audio.Asset значение GetAssetIfExists<USoundWave>(CreateAssetData.PackagePath, Audio.Name)
352     Если (Audio.Asset == nullptr)
355       Если (FApp::CanEverRenderAudio())
358         Объявляет — TStrongObjectPtr<UAssetImportTask> ImportTask(NewObject<UAssetImportTask>());
359         Записывает в ImportTask->bAutomated значение true
360         Записывает в ImportTask->bReplaceExisting значение true
361         Записывает в ImportTask->bSave значение false
362         Записывает в ImportTask->DestinationPath значение CreateAssetData.PackagePath
363         Записывает в ImportTask->DestinationName значение Audio.Name
364         Записывает в ImportTask->Filename значение Audio.WAVFile
366         Объявляет — FTakeAssetImportTaskInfo ImportTaskInfo;
367         Записывает в ImportTaskInfo.TakeEntryIndex значение Index
368         Записывает в ImportTaskInfo.AudioClipIndex значение AudioClipIndex
369         Вызывает ImportTasksMap.Emplace(MoveTemp(ImportTask), MoveTemp(ImportTaskInfo))
371       Иначе
373         Объявляет — FText AudioFailedMessage = FText::Format(LOCTEXT("IngestAssetCreatorError_AudioDisabled", "Failed to create USoundWave '{0}' at package path '{1}'.\nAudio is disabled in UE. If this is not intentional, please check command line arguments for \"-nosound\"."), FText::FromString(Audio.Name), FText::FromString(CreateAssetData.PackagePath));
374         Вызывает AudioCreationErrors.Emplace(FMetaHumanCaptureError(EMetaHumanCaptureError::InternalError, AudioFailedMessage.ToString()))
377     Иначе
380       Записывает в Take.Audio значение Audio.Asset
383     Записывает в Take.bAudioTimecodePresent значение Audio.Timecode.IsSet()
385     Если (Audio.Timecode)
387       Записывает в Take.AudioTimecode значение *Audio.Timecode
390     Если (Audio.TimecodeRate)
392       Записывает в Take.AudioTimecodeRate значение *Audio.TimecodeRate
397   Объявляет — FCreateAssetsData::FCalibrationData& Calibration = CreateAssetData.Calibration;
398   Записывает в Calibration.Asset значение GetOrCreateAsset<UCameraCalibration>(CreateAssetData.PackagePath, Calibration.Name)
399   Вызывает Calibration.Asset->CameraCalibrations.Reset()
400   Вызывает Calibration.Asset->StereoPairs.Reset()
402   Если (Calibration.CalibrationFile.IsEmpty())
404     Вызывает Calibration.Asset->ConvertFromTrackerNodeCameraModels(Calibration.CalibrationData)
406     Записывает в Take.CameraCalibration значение Calibration.Asset
408   Иначе
411     Объявляет — TStrongObjectPtr<UAssetImportTask> ImportTask(NewObject<UAssetImportTask>());
412     Записывает в ImportTask->bAutomated значение true
413     Записывает в ImportTask->bReplaceExisting значение true
414     Записывает в ImportTask->bSave значение false
415     Записывает в ImportTask->DestinationPath значение CreateAssetData.PackagePath
416     Записывает в ImportTask->DestinationName значение Calibration.Name
417     Записывает в ImportTask->Filename значение Calibration.CalibrationFile
418     Записывает в ImportTask->Factory значение NewObject<UMetaHumanCameraCalibrationImporterFactory>()
420     Объявляет — FTakeAssetImportTaskInfo ImportTaskInfo;
421     Записывает в ImportTaskInfo.TakeEntryIndex значение Index
422     Записывает в ImportTaskInfo.bIsCameraCalibrationAsset значение true
423     Вызывает ImportTasksMap.Emplace(MoveTemp(ImportTask), MoveTemp(ImportTaskInfo))
426   Записывает в Take.CaptureExcludedFrames значение CreateAssetData.CaptureExcludedFrames
430 Объявляет — IAssetTools& AssetTools = FModuleManager::GetModuleChecked<FAssetToolsModule>(TEXT("AssetTools")).Get();
434 Объявляет — TArray<UAssetImportTask*> ImportTasks;
435 Вызывает ImportTasks.Reserve(ImportTasksMap.Num())
437 Перебор — for (const TPair<TStrongObjectPtr<UAssetImportTask>, FTakeAssetImportTaskInfo>& ImportTasksEntry : ImportTasksMap)
439   Вызывает ImportTasks.Add(ImportTasksEntry.Key.Get())
442 Вызывает AssetTools.ImportAssetTasks(ImportTasks)
446 Цикл — for (int32 Index = 0; Index < OutTakes.Num(); ++Index)
448   Объявляет — TMap<UAssetImportTask*, FTakeAssetImportTaskInfo> TakeTasks;
450   Перебор — for (const TPair<TStrongObjectPtr<UAssetImportTask>, FTakeAssetImportTaskInfo>& ImportTasksEntry : ImportTasksMap)
452     Если (ImportTasksEntry.Value.TakeEntryIndex == Index)
454       Вызывает TakeTasks.Emplace(ImportTasksEntry.Key.Get(), ImportTasksEntry.Value)
458   Объявляет — FMetaHumanTake& Take = OutTakes[Index];
460   Если (TakeTasks.IsEmpty())
462     Объявляет — TResult<void, FMetaHumanCaptureError> Result = CheckTakeAssets(Take, !InOutCreateAssetsData[Index].AudioClips.IsEmpty());
464     Если (Result.IsError())
466       Объявляет — FPerTakeResult TakeResult = FPerTakeResult(Take.TakeId, Result.ClaimError());
467       Вызывает InPerTakeCallback(MoveTemp(TakeResult))
470     Переходит к следующей итерации — continue;
473   Объявляет — TArray<TResult<void, FMetaHumanCaptureError>> TakeResults;
474   Вызывает TakeResults.Reserve(TakeTasks.Num() + AudioCreationErrors.Num())
476   Перебор — for (FMetaHumanCaptureError Error : AudioCreationErrors)
478     Вызывает TakeResults.Add(Error)
481   Перебор — for (const TPair<UAssetImportTask*, FTakeAssetImportTaskInfo>& TakeImportTask : TakeTasks)
483     Объявляет — const FTakeAssetImportTaskInfo& ImportTaskInfo = TakeImportTask.Value;
484     Объявляет — const TObjectPtr<UAssetImportTask> ImportTask(TakeImportTask.Key);
485     Объявляет — const FCreateAssetsData& CreateAssetData = InOutCreateAssetsData[ImportTaskInfo.TakeEntryIndex];
487     Если (ImportTaskInfo.AudioClipIndex != INDEX_NONE)
489       Вызывает TakeResults.Add(AssignAudioAsset(ImportTask, Take))
491       Объявляет — FString AudioAssetName = CreateAssetData.AudioClips[ImportTaskInfo.AudioClipIndex].Name;
492       Если (USoundWave* Asset = GetAssetIfExists<USoundWave>(CreateAssetData.PackagePath, AudioAssetName); Asset != nullptr)
494         Вызывает UE_LOGF(LogMetaHumanIngestAssetCreator, Display, "Sound Wave asset created successfully")
497     Иначе
497       Если (ImportTaskInfo.bIsCameraCalibrationAsset)
499         Вызывает TakeResults.Add(AssignCalibrationAsset(ImportTask, Take))
501         Если (UCameraCalibration* Asset = GetAssetIfExists<UCameraCalibration>(CreateAssetData.PackagePath, CreateAssetData.Calibration.Name); Asset != nullptr)
503           Вызывает UE_LOGF(LogMetaHumanIngestAssetCreator, Display, "Camera Calibration asset created successfully")
508   Перебор — for (TResult<void, FMetaHumanCaptureError> Result : TakeResults)
510     Если (Result.IsError())
512       Объявляет — FPerTakeResult TakeResult = FPerTakeResult(Take.TakeId, Result.ClaimError());
513       Вызывает InPerTakeCallback(MoveTemp(TakeResult))
515       Выходит из ближайшего цикла или switch — break;
```

<a id="sym-478798"></a>

## FIngestAssetCreator::CreateTakeAssetViews_GameThread

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanCaptureSource/Private/FootageIngest/Utils/IngestAssetCreator.cpp, строка 521 · function

```
bool FIngestAssetCreator::CreateTakeAssetViews_GameThread(FCreateAssetsData & InCreateAssetDate,TArray<FMetaHumanTakeView> & OutViews)
```

AST · строки 521–553

```
524 Перебор — for (FCreateAssetsData::FViewData& View : InCreateAssetDate.Views)
526   Перебор — for (FCreateAssetsData::FImageSequenceData* ImageSequence : { &View.Video, &View.Depth })
528     Записывает в ImageSequence->Asset значение GetOrCreateAsset<UImgMediaSource>(InCreateAssetDate.PackagePath, ImageSequence->Name)
529     Если (!ImageSequence->Asset)
531       Вызывает UE_LOGF(LogMetaHumanCaptureSource, Error, "Failed to create UImgMediaSource '%ls'", *(ImageSequence->Name))
532       Возвращает false
535     Вызывает ImageSequence->Asset->SetTokenizedSequencePath(ImageSequence->SequenceDirectory)
536     Записывает в ImageSequence->Asset->FrameRateOverride значение ConvertFrameRate(ImageSequence->FrameRate)
537     Записывает в ImageSequence->Asset->StartTimecode значение ImageSequence->Timecode
540   Объявляет — FMetaHumanTakeView TakeView;
541   Записывает в TakeView.Video значение View.Video.Asset
542   Записывает в TakeView.bVideoTimecodePresent значение View.Video.bTimecodePresent
543   Записывает в TakeView.VideoTimecode значение View.Video.Timecode
544   Записывает в TakeView.VideoTimecodeRate значение View.Video.TimecodeRate
545   Записывает в TakeView.Depth значение View.Depth.Asset
546   Записывает в TakeView.bDepthTimecodePresent значение View.Depth.bTimecodePresent
547   Записывает в TakeView.DepthTimecode значение View.Depth.Timecode
548   Записывает в TakeView.DepthTimecodeRate значение View.Depth.TimecodeRate
549   Вызывает OutViews.Add(TakeView)
552 Возвращает true
```

<a id="sym-478799"></a>

## FIngestAssetCreator::PrepareSoundWave

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanCaptureSource/Private/FootageIngest/Utils/IngestAssetCreator.cpp, строка 555 · function

```
void FIngestAssetCreator::PrepareSoundWave(const FMetaHumanTake & InMetaHumanTake,const UAssetImportTask * InAssetImportTask,USoundWave * OutSoundWave)
```

AST · строки 555–614

```
557 Объявляет — using namespace UE::MetaHuman::Private;
559 Если (!ensure(IsValid(InAssetImportTask)))
561   Завершает вызов без значения
564 Если (!ensure(IsValid(OutSoundWave)))
566   Завершает вызов без значения
569 Объявляет — TOptional<FSoundWaveTimecodeInfo> TimecodeInfoOverride;
571 Если (const TOptional<FSoundWaveTimecodeInfo> SoundWaveTimecodeInfo = OutSoundWave->GetTimecodeInfo())
574   Записывает в TimecodeInfoOverride значение CheckForAudioTimecodeOverride(InAssetImportTask, InMetaHumanTake, *SoundWaveTimecodeInfo)
576 Иначе
579   Объявляет — const uint32 SampleRate = OutSoundWave->GetSampleRateForCurrentPlatform();
580   Объявляет — const bool bIsValidSampleRate = SampleRate > 0;
581   Вызывает check(bIsValidSampleRate)
583   Если (bIsValidSampleRate)
585     Записывает в TimecodeInfoOverride значение CheckMetadataForAudioTimecode(InAssetImportTask, InMetaHumanTake, SampleRate)
589 Если (TimecodeInfoOverride)
591   Вызывает OutSoundWave->SetTimecodeInfo(*TimecodeInfoOverride)
595 Вызывает OutSoundWave->SetSoundAssetCompressionType(ESoundAssetCompressionType::BinkAudio)
597 Если (const TOptional<FSoundWaveTimecodeInfo> SoundWaveTimecodeInfo = OutSoundWave->GetTimecodeInfo())
599   Объявляет — const double FinalTimecodeRate = SoundWaveTimecodeInfo->TimecodeRate.AsDecimal();
601   Если (FinalTimecodeRate > 1000.0)
603     Вызывает UE_LOGF( LogMetaHumanIngestAssetCreator, Warning, "Sound wave timecode rate is very high (%.2f fps), this is usually an error: %ls", FinalTimecodeRate, *InAssetImportTask->DestinationPath )
611     Вызывает check(false)
```

<a id="sym-478800"></a>

## FIngestAssetCreator::AssignAudioAsset

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanCaptureSource/Private/FootageIngest/Utils/IngestAssetCreator.cpp, строка 616 · function

```
TResult<void,FMetaHumanCaptureError> FIngestAssetCreator::AssignAudioAsset(const TObjectPtr<UAssetImportTask> & InAssetImportTask,FMetaHumanTake & OutTake)
```

AST · строки 616–642

```
618 Если (!ensure(IsValid(InAssetImportTask)))
620   Вызывает UE_LOGF(LogMetaHumanIngestAssetCreator, Error, "Failed to import audio (invalid asset import task)")
621   Возвращает FMetaHumanCaptureError(EMetaHumanCaptureError::InternalError, AudioImportFailedText.ToString())
624 Объявляет — const TArray<UObject*>& ImportTaskObjects = InAssetImportTask->GetObjects();
626 Если (ImportTaskObjects.IsEmpty())
628   Вызывает UE_LOGF(LogMetaHumanIngestAssetCreator, Error, "Failed to import audio (no objects found in the asset import task)")
629   Возвращает FMetaHumanCaptureError(EMetaHumanCaptureError::InternalError, AudioImportFailedText.ToString())
632 Объявляет — USoundWave* Audio = Cast<USoundWave>(ImportTaskObjects[0]);
634 Если (ensure(IsValid(Audio)))
636   Вызывает PrepareSoundWave(OutTake, InAssetImportTask, Audio)
639 Записывает в OutTake.Audio значение Audio
641 Возвращает ResultOk
```

<a id="sym-478801"></a>

## FIngestAssetCreator::AssignCalibrationAsset

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanCaptureSource/Private/FootageIngest/Utils/IngestAssetCreator.cpp, строка 644 · function

```
TResult<void,FMetaHumanCaptureError> FIngestAssetCreator::AssignCalibrationAsset(const TObjectPtr<UAssetImportTask> & InAssetImportTask,FMetaHumanTake & OutTake)
```

AST · строки 644–655

```
646 Если (InAssetImportTask->GetObjects().IsEmpty())
648   Объявляет — FText Message = LOCTEXT("IngestError_CalibrationImport", "Error importing camera calibration");
649   Возвращает FMetaHumanCaptureError(EMetaHumanCaptureError::InternalError, Message.ToString())
652 Записывает в OutTake.CameraCalibration значение Cast<UCameraCalibration>(InAssetImportTask->GetObjects()[0])
654 Возвращает ResultOk
```

<a id="sym-478802"></a>

## FIngestAssetCreator::VerifyIngestedData_GameThread

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanCaptureSource/Private/FootageIngest/Utils/IngestAssetCreator.cpp, строка 660 · function

```
void FIngestAssetCreator::VerifyIngestedData_GameThread(const TArray<FCreateAssetsData> & InCreateAssetsData,const TArray<FMetaHumanTake> & InTakes,const FPerTakeCallback & InPerTakeCallback)
```

AST · строки 660–703

```
664 Объявляет — IFileManager& FileManager = IFileManager::Get();
665 Перебор — for (const FCreateAssetsData& AssetsData : InCreateAssetsData)
667   Объявляет — TResult<void, FMetaHumanCaptureError> Result = CheckCreatedTakeAssets_GameThread(AssetsData);
669   Объявляет — const FMetaHumanTake* FoundTake = InTakes.FindByPredicate([TakeId = AssetsData.TakeId](const FMetaHumanTake& InElem) { return InElem.TakeId == TakeId; });
674   Вызывает checkf(FoundTake, TEXT("Take for created assets doesn't exist"))
676   Если (Result.IsError())
678     Объявляет — FText Message = FText::Format(LOCTEXT("IngestError_Validation_IngestedFilesMessage", "Validation of ingested files failed: {0}"), FText::FromString(Result.GetError().GetMessage()));
681     Объявляет — FPerTakeResult TakeResult = FPerTakeResult(AssetsData.TakeId, FMetaHumanCaptureError(EMetaHumanCaptureError::InternalError, Message.ToString()));
682     Вызывает InPerTakeCallback(MoveTemp(TakeResult))
684     Переходит к следующей итерации — continue;
687   Записывает в Result значение CheckCreatedTakeStruct_GameThread(*FoundTake, !AssetsData.AudioClips.IsEmpty())
689   Если (Result.IsError())
691     Объявляет — FText Message = FText::Format(LOCTEXT("IngestError_Validation_TakeStructureMessage", "Validation of created Take structure failed: {0}"), FText::FromString(Result.GetError().GetMessage()));
694     Объявляет — FPerTakeResult TakeResult = FPerTakeResult(AssetsData.TakeId, FMetaHumanCaptureError(EMetaHumanCaptureError::InternalError, Message.ToString()));
695     Вызывает InPerTakeCallback(MoveTemp(TakeResult))
697     Переходит к следующей итерации — continue;
700   Объявляет — FPerTakeResult TakeResult = FPerTakeResult(AssetsData.TakeId, Result);
701   Вызывает InPerTakeCallback(MoveTemp(TakeResult))
```

<a id="sym-478803"></a>

## FIngestAssetCreator::VerifyIngestedData_GameThread::__anon715f19160202

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanCaptureSource/Private/FootageIngest/Utils/IngestAssetCreator.cpp, строка 670 · function

```
FIngestAssetCreator::VerifyIngestedData_GameThread::__anon715f19160202(const FMetaHumanTake& InElem)
```

Лямбда AST · строки 670–672

```
669 Захват лямбды — [TakeId = AssetsData.TakeId]
671 Возвращает InElem.TakeId == TakeId
```

<a id="sym-478804"></a>

## FIngestAssetCreator::CheckCreatedTakeAssets_GameThread

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanCaptureSource/Private/FootageIngest/Utils/IngestAssetCreator.cpp, строка 705 · function

```
TResult<void,FMetaHumanCaptureError> FIngestAssetCreator::CheckCreatedTakeAssets_GameThread(const FCreateAssetsData & InCreateAssetsData)
```

AST · строки 705–746

```
707 Объявляет — IFileManager& FileManager = IFileManager::Get();
709 Перебор — for (const FCreateAssetsData::FViewData& ViewData : InCreateAssetsData.Views)
711   Объявляет — UImgMediaSource* ImageSequence = GetAssetIfExists<UImgMediaSource>(InCreateAssetsData.PackagePath, ViewData.Video.Name);
712   Вызывает CHECK_UOBJECT_RET(ImageSequence, *ViewData.Video.Name)
714   Объявляет — UImgMediaSource* DepthSequence = GetAssetIfExists<UImgMediaSource>(InCreateAssetsData.PackagePath, ViewData.Depth.Name);
715   Вызывает CHECK_UOBJECT_RET(DepthSequence, *ViewData.Depth.Name)
717   Объявляет — FString ImageSequencePath = ImageSequence->GetFullPath();
718   Объявляет — FString DepthSequencePath = DepthSequence->GetFullPath();
720   Вызывает CHECK_RET(FPaths::DirectoryExists(ImageSequencePath), TEXT("Image Sequence directory doesn't exist"))
721   Вызывает CHECK_RET(FPaths::DirectoryExists(DepthSequencePath), TEXT("Depth Sequence directory doesn't exist"))
723   Объявляет — TArray<FString> ImageSequenceFiles;
724   Вызывает CHECK_RET(FImageSequenceUtils::GetImageSequenceFilesFromPath(*ImageSequencePath, ImageSequenceFiles), TEXT("No supported image files could be found"))
726   Объявляет — TArray<FString> DepthSequenceFiles;
727   Вызывает CHECK_RET(FImageSequenceUtils::GetImageSequenceFilesFromPath(*DepthSequencePath, DepthSequenceFiles), TEXT("No supported depth files could be found"))
730 Перебор — for (const FCreateAssetsData::FAudioData& AudioData : InCreateAssetsData.AudioClips)
732   Объявляет — UObject* SoundWave = GetAssetIfExists(InCreateAssetsData.PackagePath, AudioData.Name);
733   Вызывает CHECK_UOBJECT_RET(SoundWave, *AudioData.Name)
736 Объявляет — FCreateAssetsData::FCalibrationData Calibration = InCreateAssetsData.Calibration;
737 Объявляет — UCameraCalibration* CalibrationAsset = GetAssetIfExists<UCameraCalibration>(InCreateAssetsData.PackagePath, Calibration.Name);
738 Вызывает CHECK_UOBJECT_RET(CalibrationAsset, *Calibration.Name)
740 Перебор — for (const FExtendedLensFile& ExtendedLensFile : CalibrationAsset->CameraCalibrations)
742   Вызывает CHECK_UOBJECT_RET(ExtendedLensFile.LensFile, TEXT("LensFile"))
745 Возвращает ResultOk
```

<a id="sym-478805"></a>

## FIngestAssetCreator::CheckCreatedTakeStruct_GameThread

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanCaptureSource/Private/FootageIngest/Utils/IngestAssetCreator.cpp, строка 748 · function

```
TResult<void,FMetaHumanCaptureError> FIngestAssetCreator::CheckCreatedTakeStruct_GameThread(const FMetaHumanTake & InCreatedTakeStruct,bool bInShouldContainAudio)
```

AST · строки 748–764

```
750 Перебор — for (const FMetaHumanTakeView& TakeView : InCreatedTakeStruct.Views)
752   Вызывает CHECK_RET(TakeView.Video, TEXT("Image Sequence asset not linked to the take"))
753   Вызывает CHECK_RET(TakeView.Depth, TEXT("Depth Sequence asset not linked to the take"))
756 Вызывает CHECK_RET(InCreatedTakeStruct.CameraCalibration, TEXT("Camera Calibration asset not linked to the take"))
758 Если (bInShouldContainAudio)
760   Вызывает CHECK_RET(InCreatedTakeStruct.Audio, TEXT("Sound Wave asset not linked to the take"))
763 Возвращает ResultOk
```

<a id="sym-478806"></a>

## FindArrayIndexByTakeId

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanCaptureSource/Private/FootageIngest/Utils/IngestAssetCreator.cpp, строка 767 · function

```
int32 FindArrayIndexByTakeId(const TArray<ArrayElement> & InArray,TakeId InTakeId)
```

AST · строки 767–776

```
769 Операция — static_assert(TIsClass<ArrayElement>::Value, "Array element must be a struct/class");
770 Операция — static_assert(TIsIntegral<decltype(ArrayElement::TakeId)>::Value, "Array element must contain TakeId member");
772 Возвращает InArray.IndexOfByPredicate([InTakeId](const ArrayElement& InElem) { return InElem.TakeId == InTakeId; })
```

<a id="sym-478807"></a>

## FindArrayIndexByTakeId::__anon715f19160302

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanCaptureSource/Private/FootageIngest/Utils/IngestAssetCreator.cpp, строка 773 · function

```
FindArrayIndexByTakeId::__anon715f19160302(const ArrayElement& InElem)
```

Лямбда AST · строки 773–775

```
772 Захват лямбды — [InTakeId]
774 Возвращает InElem.TakeId == InTakeId
```

<a id="sym-478808"></a>

## FIngestAssetCreator::DeleteFailedTakes

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanCaptureSource/Private/FootageIngest/Utils/IngestAssetCreator.cpp, строка 778 · function

```
void FIngestAssetCreator::DeleteFailedTakes(TArray<TakeId> InTakesToDelete,TArray<FMetaHumanTake> & OutTakeList,TArray<FCreateAssetsData> & OutCreateAssetDataList)
```

AST · строки 778–797

```
782 Перебор — for (TakeId TakeId : InTakesToDelete)
784   Объявляет — const int32 ItemIndex = FindArrayIndexByTakeId(OutTakeList, TakeId);
785   Объявляет — const int32 AssetIndex = FindArrayIndexByTakeId(OutCreateAssetDataList, TakeId);
787   Если (ItemIndex != INDEX_NONE)
789     Вызывает OutTakeList.RemoveAt(ItemIndex)
792   Если (AssetIndex != INDEX_NONE)
794     Вызывает OutCreateAssetDataList.RemoveAt(AssetIndex)
```

<a id="sym-478809"></a>

## FIngestAssetCreator::CheckTakeAssets

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanCaptureSource/Private/FootageIngest/Utils/IngestAssetCreator.cpp, строка 799 · function

```
TResult<void,FMetaHumanCaptureError> FIngestAssetCreator::CheckTakeAssets(const FMetaHumanTake & InTake,bool bInHasAudio)
```

AST · строки 799–817

```
801 Объявляет — FString Message = TEXT("");
802 Если (bInHasAudio && !InTake.Audio)
804   Записывает в Message значение LOCTEXT("IngestError_Initialize_ImportingAudioAssetsFailed", "Error importing audio assets").ToString()
806 Иначе
806   Если (!InTake.CameraCalibration)
808     Записывает в Message значение LOCTEXT("IngestError_Initialized_ImportCalibrationAssetFailed", "Error importing calibration assets").ToString()
811 Если (!Message.IsEmpty())
813   Возвращает FMetaHumanCaptureError(EMetaHumanCaptureError::InternalError, MoveTemp(Message))
816 Возвращает ResultOk
```

<a id="sym-478810"></a>

## FIngestAssetCreator::RemoveAssetsByPath

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanCaptureSource/Private/FootageIngest/Utils/IngestAssetCreator.cpp, строка 819 · function

```
void FIngestAssetCreator::RemoveAssetsByPath(const FString & InPackagePath)
```

AST · строки 819–835

```
821 Объявляет — IAssetRegistry& AssetRegistry = FModuleManager::GetModuleChecked<FAssetRegistryModule>(TEXT("AssetRegistry")).Get();
823 Объявляет — TArray<FAssetData> AssetData;
824 Вызывает AssetRegistry.GetAssetsByPath(*(InPackagePath), AssetData)
826 Если (AssetData.IsEmpty())
828   Завершает вызов без значения
831 Если (ObjectTools::DeleteAssets(AssetData, false) != AssetData.Num())
833   Вызывает UE_LOGF(LogMetaHumanIngestAssetCreator, Warning, "Not all assets are deleted")
```

<a id="sym-478811"></a>

## FIngestAssetCreator::GetAssetIfExists

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanCaptureSource/Private/FootageIngest/Utils/IngestAssetCreator.cpp, строка 837 · function

```
UObject * FIngestAssetCreator::GetAssetIfExists(const FString & InTargetPackagePath,const FString & InAssetName)
```

AST · строки 837–845

```
839 Объявляет — IAssetRegistry& AssetRegistry = FModuleManager::GetModuleChecked<FAssetRegistryModule>(TEXT("AssetRegistry")).Get();
841 Объявляет — TArray<FAssetData> AssetData;
842 Вызывает AssetRegistry.GetAssetsByPackageName(*(InTargetPackagePath / InAssetName), AssetData)
844 Возвращает !AssetData.IsEmpty() ? AssetData[0].GetAsset() : nullptr
```

<a id="sym-478812"></a>

## FIngestAssetCreator::GetOrCreateAsset

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanCaptureSource/Private/FootageIngest/Utils/IngestAssetCreator.cpp, строка 847 · function

```
UObject * FIngestAssetCreator::GetOrCreateAsset(const FString & InTargetPackagePath,const FString & InAssetName,UClass * InClass)
```

AST · строки 847–858

```
849 Если (UObject* FoundAsset = GetAssetIfExists(InTargetPackagePath, InAssetName))
851   Возвращает FoundAsset
853 Иначе
855   Объявляет — IAssetTools& AssetTools = FModuleManager::GetModuleChecked<FAssetToolsModule>(TEXT("AssetTools")).Get();
856   Возвращает AssetTools.CreateAsset(InAssetName, InTargetPackagePath, InClass, nullptr)
```

<a id="sym-478813"></a>

## FIngestAssetCreator::CreateAssets_GameThread

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanCaptureSource/Private/FootageIngest/Utils/IngestAssetCreator.h, строка 63 · prototype

```
void FIngestAssetCreator::CreateAssets_GameThread(TArray<FCreateAssetsData> & InOutCreateAssetDataList,TArray<FMetaHumanTake> & InOutTakeList,FPerTakeCallback InPerTakeCallback)
```

[Разбор связанной реализации](symbols-0479.md#sym-478795)

<a id="sym-478814"></a>

## FIngestAssetCreator::RemoveAssetsByPath

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanCaptureSource/Private/FootageIngest/Utils/IngestAssetCreator.h, строка 67 · prototype

```
void FIngestAssetCreator::RemoveAssetsByPath(const FString & InPackagePath)
```

[Разбор связанной реализации](symbols-0479.md#sym-478810)

<a id="sym-478815"></a>

## FIngestAssetCreator::GetOrCreateAsset

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanCaptureSource/Private/FootageIngest/Utils/IngestAssetCreator.h, строка 70 · function

```
TReturnType * FIngestAssetCreator::GetOrCreateAsset(const FString & InTargetPackagePath,const FString & InAssetName)
```

AST · строки 70–73

```
72 Возвращает Cast<TReturnType>(GetOrCreateAsset(InTargetPackagePath, InAssetName, TReturnType::StaticClass()))
```

<a id="sym-478816"></a>

## FIngestAssetCreator::CreateTakeAssets_GameThread

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanCaptureSource/Private/FootageIngest/Utils/IngestAssetCreator.h, строка 78 · prototype

```
void FIngestAssetCreator::CreateTakeAssets_GameThread(TArray<FCreateAssetsData> & InOutCreateAssetsData,TArray<FMetaHumanTake> & OutTakes,const FPerTakeCallback & InPerTakeCallback)
```

[Разбор связанной реализации](symbols-0479.md#sym-478797)

<a id="sym-478817"></a>

## FIngestAssetCreator::VerifyIngestedData_GameThread

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanCaptureSource/Private/FootageIngest/Utils/IngestAssetCreator.h, строка 82 · prototype

```
void FIngestAssetCreator::VerifyIngestedData_GameThread(const TArray<FCreateAssetsData> & InCreateAssetsData,const TArray<FMetaHumanTake> & InTakes,const FPerTakeCallback & InPerTakeCallback)
```

[Разбор связанной реализации](symbols-0479.md#sym-478802)

<a id="sym-478818"></a>

## FIngestAssetCreator::CreateTakeAssetViews_GameThread

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanCaptureSource/Private/FootageIngest/Utils/IngestAssetCreator.h, строка 86 · prototype

```
bool FIngestAssetCreator::CreateTakeAssetViews_GameThread(FCreateAssetsData & InCreateAssetDate,TArray<FMetaHumanTakeView> & OutViews)
```

[Разбор связанной реализации](symbols-0479.md#sym-478798)

<a id="sym-478819"></a>

## FIngestAssetCreator::AssignAudioAsset

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanCaptureSource/Private/FootageIngest/Utils/IngestAssetCreator.h, строка 89 · prototype

```
TResult<void,FMetaHumanCaptureError> FIngestAssetCreator::AssignAudioAsset(const TObjectPtr<UAssetImportTask> & InAssetImportTask,FMetaHumanTake & OutTake)
```

[Разбор связанной реализации](symbols-0479.md#sym-478800)

<a id="sym-478820"></a>

## FIngestAssetCreator::AssignCalibrationAsset

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanCaptureSource/Private/FootageIngest/Utils/IngestAssetCreator.h, строка 90 · prototype

```
TResult<void,FMetaHumanCaptureError> FIngestAssetCreator::AssignCalibrationAsset(const TObjectPtr<UAssetImportTask> & InAssetImportTask,FMetaHumanTake & OutTake)
```

[Разбор связанной реализации](symbols-0479.md#sym-478801)

<a id="sym-478821"></a>

## FIngestAssetCreator::CheckCreatedTakeAssets_GameThread

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanCaptureSource/Private/FootageIngest/Utils/IngestAssetCreator.h, строка 92 · prototype

```
TResult<void,FMetaHumanCaptureError> FIngestAssetCreator::CheckCreatedTakeAssets_GameThread(const FCreateAssetsData & InCreateAssetsData)
```

[Разбор связанной реализации](symbols-0479.md#sym-478804)

<a id="sym-478822"></a>

## FIngestAssetCreator::CheckCreatedTakeStruct_GameThread

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanCaptureSource/Private/FootageIngest/Utils/IngestAssetCreator.h, строка 93 · prototype

```
TResult<void,FMetaHumanCaptureError> FIngestAssetCreator::CheckCreatedTakeStruct_GameThread(const FMetaHumanTake & InCreatedTakeStruct,bool bInShouldContainAudio)
```

[Разбор связанной реализации](symbols-0479.md#sym-478805)

<a id="sym-478823"></a>

## FIngestAssetCreator::DeleteFailedTakes

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanCaptureSource/Private/FootageIngest/Utils/IngestAssetCreator.h, строка 95 · prototype

```
void FIngestAssetCreator::DeleteFailedTakes(TArray<int32> InTakesToDelete,TArray<FMetaHumanTake> & OutTakeList,TArray<FCreateAssetsData> & OutCreateAssetDataList)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 294](symbols-0479.md#sym-478795)

<a id="sym-478824"></a>

## FIngestAssetCreator::CheckTakeAssets

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanCaptureSource/Private/FootageIngest/Utils/IngestAssetCreator.h, строка 99 · prototype

```
TResult<void,FMetaHumanCaptureError> FIngestAssetCreator::CheckTakeAssets(const FMetaHumanTake & InTake,bool bInHasAudio)
```

[Разбор связанной реализации](symbols-0479.md#sym-478809)

<a id="sym-478825"></a>

## FIngestAssetCreator::GetAssetIfExists

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanCaptureSource/Private/FootageIngest/Utils/IngestAssetCreator.h, строка 101 · prototype

```
UObject * FIngestAssetCreator::GetAssetIfExists(const FString & InTargetPackagePath,const FString & InAssetName)
```

[Разбор связанной реализации](symbols-0479.md#sym-478811)

<a id="sym-478826"></a>

## FIngestAssetCreator::GetAssetIfExists

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanCaptureSource/Private/FootageIngest/Utils/IngestAssetCreator.h, строка 104 · function

```
TReturnType * FIngestAssetCreator::GetAssetIfExists(const FString & InTargetPackagePath,const FString & InAssetName)
```

AST · строки 104–107

```
106 Возвращает Cast<TReturnType>(GetAssetIfExists(InTargetPackagePath, InAssetName))
```

<a id="sym-478827"></a>

## FIngestAssetCreator::GetOrCreateAsset

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanCaptureSource/Private/FootageIngest/Utils/IngestAssetCreator.h, строка 109 · prototype

```
UObject * FIngestAssetCreator::GetOrCreateAsset(const FString & InTargetPackagePath,const FString & InAssetName,UClass * InClass)
```

[Разбор связанной реализации](symbols-0479.md#sym-478812)

<a id="sym-478828"></a>

## FIngestAssetCreator::PrepareSoundWave

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanCaptureSource/Private/FootageIngest/Utils/IngestAssetCreator.h, строка 110 · prototype

```
void FIngestAssetCreator::PrepareSoundWave(const FMetaHumanTake & InMetaHumanTake,const UAssetImportTask * InAssetImportTask,USoundWave * OutSoundWave)
```

[Разбор связанной реализации](symbols-0479.md#sym-478799)

<a id="sym-478829"></a>

## FStartCaptureCommandArgs::FStartCaptureCommandArgs

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanCaptureSource/Private/FootageIngest/Utils/LiveLinkFaceConnectionCommands.cpp, строка 8 · function

```
FStartCaptureCommandArgs::FStartCaptureCommandArgs(FString InSlateName,uint16 InTakeNumber,TOptional<FString> InSubject,TOptional<FString> InScenario,TOptional<TArray<FString>> InTags)
```

AST · строки 8–20

```
13 Инициализирует — : FBaseCommandArgs(CommandName) , SlateName(MoveTemp(InSlateName)) , TakeNumber(InTakeNumber) , Subject(MoveTemp(InSubject)) , Scenario(MoveTemp(InScenario)) , Tags(MoveTemp(InTags))
19 Пустое тело функции.
```

<a id="sym-478830"></a>

## FStopCaptureCommandArgs::FStopCaptureCommandArgs

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanCaptureSource/Private/FootageIngest/Utils/LiveLinkFaceConnectionCommands.cpp, строка 24 · function

```
FStopCaptureCommandArgs::FStopCaptureCommandArgs(bool bInShouldFetchTake)
```

AST · строки 24–28

```
25 Инициализирует — : FBaseCommandArgs(CommandName) , bShouldFetchTake(bInShouldFetchTake)
27 Пустое тело функции.
```

<a id="sym-478831"></a>

## FFileStream::FFileStream

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanCaptureSource/Private/FootageIngest/Utils/LiveLinkFaceConnectionExportStreams.cpp, строка 10 · function

```
FFileStream::FFileStream(FString InBaseDir,FString InTakeName,uint64 InSize)
```

AST · строки 10–16

```
11 Инициализирует — : BaseDir(MoveTemp(InBaseDir)) , TakeName(MoveTemp(InTakeName)) , TotalExportExpectedSize(InSize) , TotalExportArrivedSize(0)
15 Пустое тело функции.
```

<a id="sym-478832"></a>

## FFileStream::StartFile

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanCaptureSource/Private/FootageIngest/Utils/LiveLinkFaceConnectionExportStreams.cpp, строка 18 · function

```
bool FFileStream::StartFile(const FString & InTakeName,const FString & InFileName)
```

AST · строки 18–36

```
20 Вызывает check(TakeName == InTakeName)
22 Объявляет — FString FilePathToBeSaved = FPaths::Combine(BaseDir, InTakeName, InFileName);
24 Если (!FPaths::IsUnderDirectory(FilePathToBeSaved, BaseDir))
26   Возвращает false
29 Вызывает checkf(!Writer, TEXT("Writer must be nullptr when new file arrives"))
30 Записывает в Writer значение TUniquePtr<FArchive>(IFileManager::Get().CreateFileWriter(*FilePathToBeSaved, EFileWrite::FILEWRITE_None))
32 Вызывает checkf(!MD5Generator, TEXT("MD5 generator must be nullptr when new file arrives"))
33 Записывает в MD5Generator значение MakeUnique<FMD5>()
35 Возвращает true
```

<a id="sym-478833"></a>

## FFileStream::ProcessData

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanCaptureSource/Private/FootageIngest/Utils/LiveLinkFaceConnectionExportStreams.cpp, строка 38 · function

```
bool FFileStream::ProcessData(const FString & InTakeName,const FString & InFileName,const TConstArrayView<uint8> & InData)
```

AST · строки 38–47

```
40 Вызывает check(TakeName == InTakeName)
41 Вызывает Writer->Serialize(const_cast<uint8*>(InData.GetData()), InData.Num())
42 Вызывает ReportProgressStep(InFileName, InData.Num())
44 Вызывает MD5Generator->Update(InData.GetData(), InData.Num())
46 Возвращает true
```

<a id="sym-478834"></a>

## FFileStream::FinishFile

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanCaptureSource/Private/FootageIngest/Utils/LiveLinkFaceConnectionExportStreams.cpp, строка 49 · function

```
bool FFileStream::FinishFile(const FString & InTakeName,const FString & InFileName,const TStaticArray<uint8,16> & InHash)
```

AST с фрагментами · строки 49–72

```
51 Вызывает check(TakeName == InTakeName)
53 Вызывает checkf(Writer, TEXT("Writer must be valid when file has arrived"))
54 Вызывает Writer->Close()
55 Записывает в Writer значение nullptr
57 Вызывает checkf(MD5Generator, TEXT("MD5 Generator must be valid when file has arrived"))
58 Объявляет — TStaticArray<uint8, 16> Hash;
59 Вызывает MD5Generator->Final(Hash.GetData())
60 Записывает в MD5Generator значение nullptr
62 Если (FMemory::Memcmp(Hash.GetData(), InHash.GetData(), Hash.Num()) != 0)
64   Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS Done(FCaptureProtocolError(TEXT("Invalid hash file")));
66   Объявляет — PRAGMA_ENABLE_DEPRECATION_WARNINGS return false;
71 Возвращает true
```

<a id="sym-478835"></a>

## FFileStream::Done

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanCaptureSource/Private/FootageIngest/Utils/LiveLinkFaceConnectionExportStreams.cpp, строка 74 · function

```
void FFileStream::Done(TProtocolResult<void> InResult)
```

AST · строки 74–84

```
77 Если (Writer)
79   Вызывает Writer->Close()
80   Записывает в Writer значение nullptr
83 Вызывает OnExportFinished.ExecuteIfBound(TakeName, MoveTemp(InResult))
```

<a id="sym-478836"></a>

## FFileStream::SetExportFinished

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanCaptureSource/Private/FootageIngest/Utils/LiveLinkFaceConnectionExportStreams.cpp, строка 86 · function

```
void FFileStream::SetExportFinished(FExportFinished InExportFinished)
```

AST · строки 86–89

```
88 Записывает в OnExportFinished значение MoveTemp(InExportFinished)
```

<a id="sym-478837"></a>

## FFileStream::SetProgressHandler

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanCaptureSource/Private/FootageIngest/Utils/LiveLinkFaceConnectionExportStreams.cpp, строка 91 · function

```
void FFileStream::SetProgressHandler(FReportProgress InReportProgress)
```

AST · строки 91–94

```
93 Записывает в OnReportProgress значение MoveTemp(InReportProgress)
```

<a id="sym-478838"></a>

## FFileStream::ReportProgressStep

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanCaptureSource/Private/FootageIngest/Utils/LiveLinkFaceConnectionExportStreams.cpp, строка 96 · function

```
void FFileStream::ReportProgressStep(const FString & InFileName,const uint32 InArrivedSize)
```

AST · строки 96–100

```
98 Обновляет TotalExportArrivedSize операцией += с InArrivedSize
99 Вызывает OnReportProgress.ExecuteIfBound(TakeName, (float) TotalExportArrivedSize / TotalExportExpectedSize)
```

<a id="sym-478839"></a>

## FDataStream::FDataStream

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanCaptureSource/Private/FootageIngest/Utils/LiveLinkFaceConnectionExportStreams.cpp, строка 102 · function

```
FDataStream::FDataStream()
```

AST · строки 102–104

```
103 Пустое тело функции.
```

<a id="sym-478840"></a>

## FDataStream::StartFile

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanCaptureSource/Private/FootageIngest/Utils/LiveLinkFaceConnectionExportStreams.cpp, строка 106 · function

```
bool FDataStream::StartFile(const FString & InTakeName,const FString & InFileName)
```

AST · строки 106–110

```
108 Вызывает checkf(Data.IsEmpty(), TEXT("Data buffer must be empty"))
109 Возвращает true
```

<a id="sym-478841"></a>

## FDataStream::ProcessData

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanCaptureSource/Private/FootageIngest/Utils/LiveLinkFaceConnectionExportStreams.cpp, строка 112 · function

```
bool FDataStream::ProcessData(const FString & InTakeName,const FString & InFileName,const TConstArrayView<uint8> & InData)
```

AST · строки 112–116

```
114 Вызывает Data.Append(InData)
115 Возвращает true
```

<a id="sym-478842"></a>

## FDataStream::FinishFile

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanCaptureSource/Private/FootageIngest/Utils/LiveLinkFaceConnectionExportStreams.cpp, строка 118 · function

```
bool FDataStream::FinishFile(const FString & InTakeName,const FString & InFileName,const TStaticArray<uint8,16> & InHash)
```

AST с фрагментами · строки 118–136

```
120 Объявляет — FMD5 MD5;
121 Вызывает MD5.Update(Data.GetData(), Data.Num())
123 Объявляет — FMD5Hash Hash;
124 Вызывает Hash.Set(MD5)
126 Если (FMemory::Memcmp(Hash.GetBytes(), InHash.GetData(), Hash.GetSize()) != 0)
128   Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS FileExportFinished.ExecuteIfBound(InTakeName, FCaptureProtocolError(TEXT("Invalid file hash")));
130   Операция — PRAGMA_ENABLE_DEPRECATION_WARNINGS
133 Вызывает FileExportFinished.ExecuteIfBound(InTakeName, MoveTemp(Data))
135 Возвращает true
```

<a id="sym-478843"></a>

## FDataStream::Done

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanCaptureSource/Private/FootageIngest/Utils/LiveLinkFaceConnectionExportStreams.cpp, строка 138 · function

```
void FDataStream::Done(TProtocolResult<void> InResult)
```

AST · строки 138–140

```
139 Пустое тело функции.
```

<a id="sym-478844"></a>

## FDataStream::SetExportFinished

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanCaptureSource/Private/FootageIngest/Utils/LiveLinkFaceConnectionExportStreams.cpp, строка 142 · function

```
void FDataStream::SetExportFinished(FFileExportFinished InFileExportFinished)
```

AST · строки 142–145

```
144 Записывает в FileExportFinished значение MoveTemp(InFileExportFinished)
```

<a id="sym-478845"></a>

## FFileStream::DECLARE_DELEGATE_TwoParams

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanCaptureSource/Private/FootageIngest/Utils/LiveLinkFaceConnectionExportStreams.h, строка 11 · prototype

```
FFileStream::DECLARE_DELEGATE_TwoParams(FReportProgress,const FString & InTakeName,float InProgress)
```

Явное объявление · строки 11–11

```
Объявляет одноадресный делегат. Аргументы объявления — (FReportProgress,const FString & InTakeName,float InProgress). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:57  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void(Param1Type, Param2Type))
```

<a id="sym-478846"></a>

## FFileStream::DECLARE_DELEGATE_TwoParams

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanCaptureSource/Private/FootageIngest/Utils/LiveLinkFaceConnectionExportStreams.h, строка 12 · prototype

```
FFileStream::DECLARE_DELEGATE_TwoParams(FExportFinished,const FString & InTakeName,TProtocolResult<void> InResult)
```

Явное объявление · строки 12–12

```
Объявляет одноадресный делегат. Аргументы объявления — (FExportFinished,const FString & InTakeName,TProtocolResult<void> InResult). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:57  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void(Param1Type, Param2Type))
```

<a id="sym-478847"></a>

## FFileStream::FFileStream

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanCaptureSource/Private/FootageIngest/Utils/LiveLinkFaceConnectionExportStreams.h, строка 14 · prototype

```
FFileStream::FFileStream(FString InBaseDir,FString InTakeName,uint64 InSize)
```

[Разбор связанной реализации](symbols-0479.md#sym-478831)

<a id="sym-478848"></a>

## FFileStream::StartFile

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanCaptureSource/Private/FootageIngest/Utils/LiveLinkFaceConnectionExportStreams.h, строка 16 · prototype

```
bool FFileStream::StartFile(const FString & InTakeName,const FString & InFileName)
```

[Разбор связанной реализации](symbols-0479.md#sym-478832)

<a id="sym-478849"></a>

## FFileStream::ProcessData

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanCaptureSource/Private/FootageIngest/Utils/LiveLinkFaceConnectionExportStreams.h, строка 18 · prototype

```
bool FFileStream::ProcessData(const FString & InTakeName,const FString & InFileName,const TConstArrayView<uint8> & InData)
```

[Разбор связанной реализации](symbols-0479.md#sym-478833)

<a id="sym-478850"></a>

## FFileStream::FinishFile

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanCaptureSource/Private/FootageIngest/Utils/LiveLinkFaceConnectionExportStreams.h, строка 19 · prototype

```
bool FFileStream::FinishFile(const FString & InTakeName,const FString & InFileName,const TStaticArray<uint8,16> & InHash)
```

[Разбор связанной реализации](symbols-0479.md#sym-478834)

<a id="sym-478851"></a>

## FFileStream::Done

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanCaptureSource/Private/FootageIngest/Utils/LiveLinkFaceConnectionExportStreams.h, строка 21 · prototype

```
void FFileStream::Done(TProtocolResult<void> InResult)
```

[Разбор связанной реализации](symbols-0479.md#sym-478835)

<a id="sym-478852"></a>

## FFileStream::SetExportFinished

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanCaptureSource/Private/FootageIngest/Utils/LiveLinkFaceConnectionExportStreams.h, строка 23 · prototype

```
void FFileStream::SetExportFinished(FExportFinished InExportFinished)
```

[Разбор связанной реализации](symbols-0479.md#sym-478836)

<a id="sym-478853"></a>

## FFileStream::SetProgressHandler

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanCaptureSource/Private/FootageIngest/Utils/LiveLinkFaceConnectionExportStreams.h, строка 24 · prototype

```
void FFileStream::SetProgressHandler(FReportProgress InReportProgress)
```

[Разбор связанной реализации](symbols-0479.md#sym-478837)

<a id="sym-478854"></a>

## FFileStream::ReportProgressStep

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanCaptureSource/Private/FootageIngest/Utils/LiveLinkFaceConnectionExportStreams.h, строка 28 · prototype

```
void FFileStream::ReportProgressStep(const FString & InFileName,const uint32 InArrivedSize)
```

[Разбор связанной реализации](symbols-0479.md#sym-478838)

<a id="sym-478855"></a>

## FDataStream::DECLARE_DELEGATE_TwoParams

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanCaptureSource/Private/FootageIngest/Utils/LiveLinkFaceConnectionExportStreams.h, строка 47 · prototype

```
FDataStream::DECLARE_DELEGATE_TwoParams(FFileExportFinished,const FString & InTakeName,TProtocolResult<FData> InDataResult)
```

Явное объявление · строки 47–47

```
Объявляет одноадресный делегат. Аргументы объявления — (FFileExportFinished,const FString & InTakeName,TProtocolResult<FData> InDataResult). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:57  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void(Param1Type, Param2Type))
```

<a id="sym-478856"></a>

## FDataStream::FDataStream

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanCaptureSource/Private/FootageIngest/Utils/LiveLinkFaceConnectionExportStreams.h, строка 49 · prototype

```
FDataStream::FDataStream()
```

[Разбор связанной реализации](symbols-0479.md#sym-478839)

<a id="sym-478857"></a>

## FDataStream::StartFile

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanCaptureSource/Private/FootageIngest/Utils/LiveLinkFaceConnectionExportStreams.h, строка 51 · prototype

```
bool FDataStream::StartFile(const FString & InTakeName,const FString & InFileName)
```

[Разбор связанной реализации](symbols-0479.md#sym-478840)

<a id="sym-478858"></a>

## FDataStream::ProcessData

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanCaptureSource/Private/FootageIngest/Utils/LiveLinkFaceConnectionExportStreams.h, строка 52 · prototype

```
bool FDataStream::ProcessData(const FString & InTakeName,const FString & InFileName,const TConstArrayView<uint8> & InData)
```

[Разбор связанной реализации](symbols-0479.md#sym-478841)

<a id="sym-478859"></a>

## FDataStream::FinishFile

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanCaptureSource/Private/FootageIngest/Utils/LiveLinkFaceConnectionExportStreams.h, строка 53 · prototype

```
bool FDataStream::FinishFile(const FString & InTakeName,const FString & InFileName,const TStaticArray<uint8,16> & InHash)
```

[Разбор связанной реализации](symbols-0479.md#sym-478842)

<a id="sym-478860"></a>

## FDataStream::Done

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanCaptureSource/Private/FootageIngest/Utils/LiveLinkFaceConnectionExportStreams.h, строка 55 · prototype

```
void FDataStream::Done(TProtocolResult<void> InResult)
```

[Разбор связанной реализации](symbols-0479.md#sym-478843)

<a id="sym-478861"></a>

## FDataStream::SetExportFinished

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanCaptureSource/Private/FootageIngest/Utils/LiveLinkFaceConnectionExportStreams.h, строка 57 · prototype

```
void FDataStream::SetExportFinished(FFileExportFinished InFileExportFinished)
```

[Разбор связанной реализации](symbols-0479.md#sym-478844)

<a id="sym-478862"></a>

## FScopedMediaIO::FScopedMediaIO

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanCaptureSource/Private/FootageIngest/Utils/LiveLinkFaceTakeDataConverter.cpp, строка 29 · function

```
FScopedMediaIO::FScopedMediaIO()
```

AST · строки 29–32

```
30 Инициализирует — : InputOutputOp{ TMediaIOType::Create() }
31 Пустое тело функции.
```

<a id="sym-478863"></a>

## FScopedMediaIO::~FScopedMediaIO

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanCaptureSource/Private/FootageIngest/Utils/LiveLinkFaceTakeDataConverter.cpp, строка 34 · function

```
FScopedMediaIO::~FScopedMediaIO()
```

AST · строки 34–40

```
36 Если (InputOutputOp)
38   Вызывает InputOutputOp->Close()
```

<a id="sym-478864"></a>

## FScopedMediaIO::IsValid

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanCaptureSource/Private/FootageIngest/Utils/LiveLinkFaceTakeDataConverter.cpp, строка 42 · function

```
bool FScopedMediaIO::IsValid() const
```

Возвращает результат InputOutputOp.IsValid без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 42–45

```
44 Возвращает InputOutputOp.IsValid()
```

<a id="sym-478865"></a>

## FScopedMediaIO::operator ->

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanCaptureSource/Private/FootageIngest/Utils/LiveLinkFaceTakeDataConverter.cpp, строка 47 · function

```
const TSharedPtr<TMediaIOType> & FScopedMediaIO::operator ->() const
```

Границы Ctags · строки 47–50

```
49 Возвращает InputOutputOp
```

<a id="sym-478866"></a>

## FLiveLinkFaceTakeDataConverter::FrameLogEntry::Parse

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanCaptureSource/Private/FootageIngest/Utils/LiveLinkFaceTakeDataConverter.cpp, строка 53 · function

```
bool FLiveLinkFaceTakeDataConverter::FrameLogEntry::Parse(const FString & InLogLine,FrameLogEntry & OutLogEntry)
```

Границы Ctags · строки 53–65

```
55 Объявляет — TArray<FString> Tokens;
56 Вызывает InLogLine.ParseIntoArray(Tokens, TEXT(","))
58 Если (Tokens.Num() < 5 || Tokens.Num() > 6)
60   Возвращает false
63 Записывает в OutLogEntry значение FrameLogEntry{ MoveTemp(Tokens) }
64 Возвращает true
```

<a id="sym-478867"></a>

## FLiveLinkFaceTakeDataConverter::FrameLogEntry::FrameLogEntry

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanCaptureSource/Private/FootageIngest/Utils/LiveLinkFaceTakeDataConverter.cpp, строка 67 · function

```
FLiveLinkFaceTakeDataConverter::FrameLogEntry::FrameLogEntry(TArray<FString> && InTokens)
```

Границы Ctags · строки 67–69

```
68 Пустое тело функции.
```

<a id="sym-478868"></a>

## FLiveLinkFaceTakeDataConverter::FrameLogEntry::EntryType

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanCaptureSource/Private/FootageIngest/Utils/LiveLinkFaceTakeDataConverter.cpp, строка 71 · function

```
char FLiveLinkFaceTakeDataConverter::FrameLogEntry::EntryType()
```

Границы Ctags · строки 71–74

```
73 Возвращает !Tokens[0].IsEmpty() ? Tokens[0][0] : InvalidType
```

<a id="sym-478869"></a>

## FLiveLinkFaceTakeDataConverter::FrameLogEntry::FrameIndex

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanCaptureSource/Private/FootageIngest/Utils/LiveLinkFaceTakeDataConverter.cpp, строка 76 · function

```
int64 FLiveLinkFaceTakeDataConverter::FrameLogEntry::FrameIndex()
```

Возвращает результат FCString::Atoi64 с аргументами *Tokens[1]. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 76–79

```
78 Возвращает FCString::Atoi64(*Tokens[1])
```

<a id="sym-478870"></a>

## FLiveLinkFaceTakeDataConverter::FrameLogEntry::Time

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanCaptureSource/Private/FootageIngest/Utils/LiveLinkFaceTakeDataConverter.cpp, строка 81 · function

```
double FLiveLinkFaceTakeDataConverter::FrameLogEntry::Time()
```

Границы Ctags · строки 81–86

```
83 Объявляет — const int64 Numerator = FCString::Atoi64(*Tokens[2]);
84 Объявляет — const double Denominator = FCString::Atod(*Tokens[3]);
85 Возвращает Numerator / Denominator
```

<a id="sym-478871"></a>

## FLiveLinkFaceTakeDataConverter::FrameLogEntry::Timecode

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanCaptureSource/Private/FootageIngest/Utils/LiveLinkFaceTakeDataConverter.cpp, строка 88 · function

```
bool FLiveLinkFaceTakeDataConverter::FrameLogEntry::Timecode(FTimecode & OutTimecode)
```

Границы Ctags · строки 88–128

```
90 Объявляет — TArray<FString> TimecodeTokens;
91 Вызывает Tokens[4].ParseIntoArray(TimecodeTokens, TEXT(":"))
92 Если (TimecodeTokens.Num() != 4 && TimecodeTokens.Num() != 3)
94   Возвращает false
99 Объявляет — const int32 Hours = FCString::Atoi(*TimecodeTokens[0]) % 24;
100 Объявляет — const int32 Mins = FCString::Atoi(*TimecodeTokens[1]);
102 Объявляет — int32 Secs = 0;
103 Объявляет — int32 Frames = 0;
104 Объявляет — bool bIsDropFrame = TimecodeTokens[2].Contains(TEXT(";"));
105 Если (bIsDropFrame)
108   Объявляет — TArray<FString> SecondsAndFrames;
109   Вызывает TimecodeTokens[2].ParseIntoArray(SecondsAndFrames, TEXT(";"))
111   Если (SecondsAndFrames.Num() != 2)
113     Возвращает false
116   Записывает в Secs значение FCString::Atoi(*SecondsAndFrames[0])
117   Записывает в Frames значение FMath::RoundHalfFromZero(FCString::Atof(*SecondsAndFrames[1]))
119 Иначе
121   Записывает в Secs значение FCString::Atoi(*TimecodeTokens[2])
122   Записывает в Frames значение FMath::RoundHalfFromZero(FCString::Atof(*TimecodeTokens[3]))
126 Записывает в OutTimecode значение FTimecode(Hours, Mins, Secs, Frames, bIsDropFrame)
127 Возвращает true
```

<a id="sym-478872"></a>

## FLiveLinkFaceTakeDataConverter::FrameLogEntry::IsDroppedFrame

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanCaptureSource/Private/FootageIngest/Utils/LiveLinkFaceTakeDataConverter.cpp, строка 130 · function

```
bool FLiveLinkFaceTakeDataConverter::FrameLogEntry::IsDroppedFrame()
```

Границы Ctags · строки 130–139

```
133 Если (Tokens.Num() == 5)
135   Возвращает false
138 Возвращает Tokens[5] != TEXT("0")
```

<a id="sym-478873"></a>

## FLiveLinkFaceTakeDataConverter::Initialize

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanCaptureSource/Private/FootageIngest/Utils/LiveLinkFaceTakeDataConverter.cpp, строка 141 · function

```
bool FLiveLinkFaceTakeDataConverter::Initialize(const FConvertParams & InConvertParams)
```

AST · строки 141–146

```
143 Записывает в bInitialized значение true
144 Записывает в ConvertParams значение InConvertParams
145 Возвращает true
```

<a id="sym-478874"></a>

## FLiveLinkFaceTakeDataConverter::Convert

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanCaptureSource/Private/FootageIngest/Utils/LiveLinkFaceTakeDataConverter.cpp, строка 149 · function

```
FLiveLinkFaceTakeDataConverter::FConvertResult FLiveLinkFaceTakeDataConverter::Convert(const FStopToken & InStopToken)
```

AST · строки 149–188

```
151 Вызывает check(bInitialized)
153 Ветка препроцессора — #if !PLATFORM_WINDOWS || UE_SERVER
154   Объявляет — const FText Message = LOCTEXT( "LiveLinkFaceConversionUnsupportedPlatform", "FLiveLinkFaceTakeDataConverter is not supported on this platform. Use Live Link Hub, or the Capture Manager Python / Blueprint ingest interface.");
157   Вызывает NotifyFailure(FMetaHumanCaptureError(EMetaHumanCaptureError::InternalError, Message.ToString()))
158   Возвращает FConvertResult()
159   Ветка препроцессора — #else
160     Записывает в TakeInfo значение ConvertParams.TakeInfo
161     Записывает в TargetIngestDirectory значение ConvertParams.TargetIngestDirectory
162     Записывает в TargetIngestPackagePath значение ConvertParams.TargetIngestPackagePath
164     Объявляет — TArray<TPair<double, bool>> VideoFrameTimeInSeconds;
165     Объявляет — TArray<TPair<double, bool>> DepthFrameTimeInSeconds;
167     Вызывает ParseFrameLog(VideoFrameTimeInSeconds, DepthFrameTimeInSeconds)
169     Вызывает BuildVideoDepthSyncMap(VideoFrameTimeInSeconds, DepthFrameTimeInSeconds)
171     Вызывает ExecuteAsyncTasks(InStopToken)
173     Вызывает NotifySuccess()
175     Объявляет — FConvertResult Result;
176     Записывает в Result.TargetIngestPackagePath значение TargetIngestPackagePath
177     Записывает в Result.ImageSequenceDirectory значение TargetVideoSequenceDirectory
178     Записывает в Result.DepthSequenceDirectory значение TargetDepthSequenceDirectory
179     Записывает в Result.WAVFilePath значение TargetWAVFilePath
180     Записывает в Result.bVideoTimecodePresent значение true
181     Записывает в Result.VideoTimecode значение VideoTimecode
182     Записывает в Result.bAudioTimecodePresent значение true
183     Записывает в Result.AudioTimecode значение AudioTimecode
184     Записывает в Result.TimecodeRate значение TimecodeRate
185     Записывает в Result.CaptureExcludedFrames значение CaptureExcludedFrames
186     Возвращает Result
```

<a id="sym-478875"></a>

## FLiveLinkFaceTakeDataConverter::ExecuteAsyncTasks

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanCaptureSource/Private/FootageIngest/Utils/LiveLinkFaceTakeDataConverter.cpp, строка 190 · function

```
void FLiveLinkFaceTakeDataConverter::ExecuteAsyncTasks(const FStopToken & InStopToken)
```

AST · строки 190–219

```
193 Объявляет — FAsyncTask<FIngestTask> ExtractWav(AsyncTaskProgresses.Num(), FIngestTask::FTaskHandler::CreateRaw(this, &FLiveLinkFaceTakeDataConverter::ConvertMovToWav), InStopToken);
196 Вызывает AsyncTaskProgresses.Emplace(0.0f)
198 Объявляет — FAsyncTask<FIngestTask> ExtractImageSequence(AsyncTaskProgresses.Num(), FIngestTask::FTaskHandler::CreateRaw(this, &FLiveLinkFaceTakeDataConverter::ConvertVideoToImageSequence), InStopToken);
201 Вызывает AsyncTaskProgresses.Emplace(0.0f)
203 Объявляет — FAsyncTask<FIngestTask> ExtractDepth(AsyncTaskProgresses.Num(), FIngestTask::FTaskHandler::CreateRaw(this, &FLiveLinkFaceTakeDataConverter::ConvertVideoToDepth), InStopToken);
206 Вызывает AsyncTaskProgresses.Emplace(0.0f)
210 Вызывает ExtractWav.StartBackgroundTask()
211 Вызывает ExtractImageSequence.StartBackgroundTask()
212 Вызывает ExtractDepth.StartBackgroundTask()
214 Вызывает ExtractWav.EnsureCompletion(false, true)
215 Вызывает ExtractImageSequence.EnsureCompletion(false, true)
216 Вызывает ExtractDepth.EnsureCompletion(true, true)
218 Вызывает AsyncTaskProgresses.Empty()
```

<a id="sym-478876"></a>

## FLiveLinkFaceTakeDataConverter::ConvertMovToWav

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanCaptureSource/Private/FootageIngest/Utils/LiveLinkFaceTakeDataConverter.cpp, строка 221 · function

```
void FLiveLinkFaceTakeDataConverter::ConvertMovToWav(const FIngestTask & InTask,const FStopToken & InStopToken)
```

AST · строки 221–304

```
223 Если (InStopToken.IsStopRequested())
225   Вызывает NotifyFailure(FMetaHumanCaptureError(EMetaHumanCaptureError::AbortedByUser))
226   Завершает вызов без значения
229 Объявляет — const FString MOVFilePath = TakeInfo.GetMOVFilePath();
230 Вызывает UE_LOGF(LogMetaHumanCaptureSource, Display, "Convert Mov To Wav: %ls", *MOVFilePath)
232 Объявляет — const FString WAVFileName = FPaths::ChangeExtension(FPaths::GetCleanFilename(MOVFilePath), TEXT(".wav"));
233 Записывает в TargetWAVFilePath значение TargetIngestDirectory / WAVFileName
235 Объявляет — const TSharedPtr<IMetaHumanMediaAudioSourceReader> Reader = IMetaHumanMediaAudioSourceReader::Create();
236 Если (!Reader)
238   Объявляет — const FText Message = LOCTEXT( "AudioSourceReaderUnsupported", "Audio extraction from .mov is not supported on this platform.");
241   Вызывает NotifyFailure(FMetaHumanCaptureError(EMetaHumanCaptureError::InternalError, Message.ToString()))
242   Завершает вызов без значения
244 Если (!Reader->Open(TakeInfo.GetMOVFilePath()))
246   Объявляет — FText Message = FText::Format(LOCTEXT("VideoOpenFailed", "Failed to open the video file: {0}."), FText::FromString(MOVFilePath));
247   Вызывает NotifyFailure(FMetaHumanCaptureError(EMetaHumanCaptureError::InternalError, Message.ToString()))
248   Завершает вызов без значения
251 Объявляет — auto ScopedReaderClose = MakeScopeGuard([Reader]() { Reader->Close(); });
256 Объявляет — const FTimespan Duration = Reader->GetTotalDuration();
258 Если (Reader->GetFormat() != EMediaAudioSampleFormat::Int16)
260   Объявляет — FText Message = FText::Format(LOCTEXT("InvalidAudioFormatPCM", "Invalid audio format in file {0}. Only 16-bit PCM is currently supported."), FText::FromString(MOVFilePath));
261   Вызывает NotifyFailure(FMetaHumanCaptureError(EMetaHumanCaptureError::InternalError, Message.ToString()))
262   Завершает вызов без значения
265 Объявляет — const TSharedPtr<IMetaHumanWaveFileWriter> Writer = IMetaHumanWaveFileWriter::Create();
266 Если (!Writer->Open(TargetWAVFilePath, Reader->GetSampleRate(), Reader->GetChannels(), 16))
268   Объявляет — FText Message = FText::Format(LOCTEXT("WavFileCreationFailure", "Failed to create the audio file: {0}"), FText::FromString(TargetWAVFilePath));
269   Вызывает NotifyFailure(FMetaHumanCaptureError(EMetaHumanCaptureError::InternalError, Message.ToString()))
270   Завершает вызов без значения
273 Объявляет — auto ScopedWriterClose = MakeScopeGuard([Writer]() { Writer->Close(); });
278 Цикл с условием — while (true)
280   Объявляет — IMediaAudioSample* Sample = Reader->Next();
281   Если (!Sample)
283     Выходит из ближайшего цикла или switch — break;
285   Если (!Writer->Append(Sample))
287     Объявляет — FText Message = FText::Format(LOCTEXT("WavFileWriteFailure", "Failed to write onto the audio file: {0}"), FText::FromString(TargetWAVFilePath));
288     Вызывает NotifyFailure(FMetaHumanCaptureError(EMetaHumanCaptureError::InternalError, Message.ToString()))
289     Завершает вызов без значения
292   Если (Duration.GetTotalSeconds() > 0.0)
294     Объявляет — const float LocalProgress = Sample->GetTime().Time.GetTotalSeconds() / Duration.GetTotalSeconds();
295     Вызывает OnAsyncTaskProgressUpdate(InTask, LocalProgress)
298   Если (InStopToken.IsStopRequested())
300     Вызывает NotifyFailure(FMetaHumanCaptureError(EMetaHumanCaptureError::AbortedByUser))
301     Завершает вызов без значения
```

<a id="sym-478877"></a>

## FLiveLinkFaceTakeDataConverter::ConvertMovToWav::__anond49f24a00102

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanCaptureSource/Private/FootageIngest/Utils/LiveLinkFaceTakeDataConverter.cpp, строка 252 · function

```
FLiveLinkFaceTakeDataConverter::ConvertMovToWav::__anond49f24a00102()
```

Лямбда AST · строки 252–254

```
251 Захват лямбды — [Reader]
253 Вызывает Reader->Close()
```

<a id="sym-478878"></a>

## FLiveLinkFaceTakeDataConverter::ConvertMovToWav::__anond49f24a00202

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanCaptureSource/Private/FootageIngest/Utils/LiveLinkFaceTakeDataConverter.cpp, строка 274 · function

```
FLiveLinkFaceTakeDataConverter::ConvertMovToWav::__anond49f24a00202()
```

Лямбда AST · строки 274–276

```
273 Захват лямбды — [Writer]
275 Вызывает Writer->Close()
```

<a id="sym-478879"></a>

## FLiveLinkFaceTakeDataConverter::ConvertVideoToImageSequence

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanCaptureSource/Private/FootageIngest/Utils/LiveLinkFaceTakeDataConverter.cpp, строка 306 · function

```
void FLiveLinkFaceTakeDataConverter::ConvertVideoToImageSequence(const FIngestTask & InTask,const FStopToken & InStopToken)
```

Передаёт управление ConvertVideoToImageSequenceImplementation с аргументами InTask, InStopToken. Сам вызов записан как отдельная инструкция.

AST · строки 306–309

```
308 Вызывает ConvertVideoToImageSequenceImplementation(InTask, InStopToken)
```

<a id="sym-478880"></a>

## FLiveLinkFaceTakeDataConverter::ConvertVideoToImageSequenceImplementation

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanCaptureSource/Private/FootageIngest/Utils/LiveLinkFaceTakeDataConverter.cpp, строка 311 · function

```
bool FLiveLinkFaceTakeDataConverter::ConvertVideoToImageSequenceImplementation(const FIngestTask & InTask,const FStopToken & InStopToken)
```

AST · строки 311–396

```
313 Если (InStopToken.IsStopRequested())
315   Вызывает NotifyFailure(FMetaHumanCaptureError(EMetaHumanCaptureError::AbortedByUser))
316   Возвращает false
319 Объявляет — const FString MOVFilePath = TakeInfo.GetMOVFilePath();
320 Записывает в TargetVideoSequenceDirectory значение TargetIngestDirectory / TEXT("Video_Frames")
322 Вызывает UE_LOGF(LogMetaHumanCaptureSource, Display, "Convert Mov To Image Sequence Start: %ls", *MOVFilePath)
323 Вызывает UE_LOGF(LogMetaHumanCaptureSource, Display, "Writing the video frames into %ls", *TargetVideoSequenceDirectory)
325 Если (!IFileManager::Get().DirectoryExists(*TargetVideoSequenceDirectory))
327   Если (!IFileManager::Get().MakeDirectory(*TargetVideoSequenceDirectory))
329     Объявляет — FText Message = FText::Format(LOCTEXT("MovToImSeqFailureDirCreation1", "Failed to create target directory: '{0}'."), FText::FromString(TargetVideoSequenceDirectory));
330     Вызывает NotifyFailure(FMetaHumanCaptureError(EMetaHumanCaptureError::InternalError, Message.ToString()))
331     Возвращает false
335 Объявляет — int32 LastVideoFrameIndex = -1;
337 Объявляет — FScopedMediaIO<IMetaHumanMediaVideoSourceReader> VideoReader;
338 Объявляет — FScopedMediaIO<IImageSequenceWriter> VideoWriter;
340 Если (!VideoReader.IsValid() || !VideoReader->Open(MOVFilePath))
342   Объявляет — FText Message = FText::Format(LOCTEXT("MovToImSeqFailure", "Failed to convert .mov file: '{0}' to an image sequence."), FText::FromString(MOVFilePath));
343   Вызывает NotifyFailure(FMetaHumanCaptureError(EMetaHumanCaptureError::InternalError, Message.ToString()))
344   Возвращает false
347 Объявляет — const double TotalDuration = VideoReader->GetTotalDuration().GetTotalSeconds();
348 Вызывает VideoReader->SetDefaultOrientation(TakeInfo.VideoMetadata.Orientation)
350 Если (!VideoWriter->Open(TargetVideoSequenceDirectory))
352   Объявляет — FText Message = FText::Format(LOCTEXT("ImSeqCreationFailure", "Failed to create the image sequence: '{0}'"), FText::FromString(TargetVideoSequenceDirectory));
353   Вызывает NotifyFailure(FMetaHumanCaptureError(EMetaHumanCaptureError::InternalError, Message.ToString()))
354   Возвращает false
357 Перебор — for (const TTuple<int32, int32, bool>& Tuple : VideoDepthSyncMap)
359   Объявляет — const int32 VideoFrameIndex = Tuple.Get<0>();
361   Объявляет — IMediaTextureSample* VideoSample = nullptr;
362   Цикл — for (; LastVideoFrameIndex < VideoFrameIndex; ++LastVideoFrameIndex)
364     Записывает в VideoSample значение VideoReader->Next()
365     Если (!VideoSample)
367       Объявляет — FText Message = FText::Format(LOCTEXT("MovToImSeqFailure", "Failed to convert .mov file: '{0}' to an image sequence."), FText::FromString(MOVFilePath));
368       Вызывает NotifyFailure(FMetaHumanCaptureError(EMetaHumanCaptureError::InternalError, Message.ToString()))
369       Возвращает false
374   Если (!VideoSample || !VideoWriter->Append(VideoSample))
376     Объявляет — FText Message = FText::Format(LOCTEXT("MovToImSeqFailure", "Failed to convert .mov file: '{0}' to an image sequence."), FText::FromString(MOVFilePath));
377     Вызывает NotifyFailure(FMetaHumanCaptureError(EMetaHumanCaptureError::InternalError, Message.ToString()))
378     Возвращает false
381   Объявляет — const double Time = VideoSample->GetTime().Time.GetTotalSeconds();
382   Если (TotalDuration > 0.0)
384     Вызывает OnAsyncTaskProgressUpdate(InTask, TotalProgressForImageSequence * Time / TotalDuration)
387   Если (InStopToken.IsStopRequested())
389     Вызывает NotifyFailure(FMetaHumanCaptureError(EMetaHumanCaptureError::AbortedByUser))
390     Возвращает false
394 Вызывает UE_LOGF(LogTemp, Display, "Convert Mov To Image Sequence Finished: %ls", *MOVFilePath)
395 Возвращает true
```

<a id="sym-478881"></a>

## FLiveLinkFaceTakeDataConverter::ConvertVideoToDepth

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanCaptureSource/Private/FootageIngest/Utils/LiveLinkFaceTakeDataConverter.cpp, строка 398 · function

```
void FLiveLinkFaceTakeDataConverter::ConvertVideoToDepth(const FIngestTask & InTask,const FStopToken & InStopToken)
```

AST · строки 398–482

```
400 Если (InStopToken.IsStopRequested())
402   Вызывает NotifyFailure(FMetaHumanCaptureError(EMetaHumanCaptureError::AbortedByUser))
403   Завершает вызов без значения
406 Объявляет — const FString MOVFilePath = TakeInfo.GetMOVFilePath();
407 Записывает в TargetDepthSequenceDirectory значение TargetIngestDirectory / TEXT("Depth_Frames")
409 Вызывает UE_LOGF(LogMetaHumanCaptureSource, Display, "Convert Mov To Depth Sequence Start: %ls", *MOVFilePath)
410 Вызывает UE_LOGF(LogMetaHumanCaptureSource, Display, "Writing the depth frames into %ls", *TargetDepthSequenceDirectory)
412 Если (!IFileManager::Get().DirectoryExists(*TargetDepthSequenceDirectory))
414   Если (!IFileManager::Get().MakeDirectory(*TargetDepthSequenceDirectory))
416     Объявляет — FText Message = FText::Format(LOCTEXT("MovToImSeqFailureDirCreation2", "Failed to create target directory: '{0}'."), FText::FromString(TargetDepthSequenceDirectory));
417     Вызывает NotifyFailure(FMetaHumanCaptureError(EMetaHumanCaptureError::InternalError, Message.ToString()))
418     Завершает вызов без значения
422 Объявляет — int32 LastDepthFrameIndex = -1;
423 Объявляет — FDepthConverter DepthConverter(TakeInfo.DepthMetadata.bShouldCompressFiles);
425 Если (!DepthConverter.Open(TakeInfo.GetDepthFilePath(), *TargetDepthSequenceDirectory))
427   Вызывает NotifyFailure(FMetaHumanCaptureError(EMetaHumanCaptureError::InternalError, DepthConverter.GetError().ToString()))
428   Завершает вызов без значения
432 Вызывает DepthConverter.SetGeometry(TakeInfo.DepthMetadata.Resolution, TakeInfo.DepthMetadata.Orientation)
434 Объявляет — const float Step = 1.0f / VideoDepthSyncMap.Num();
436 Объявляет — FDepthWriterTask::FOnWriteComplete OnWriteComplete = FDepthWriterTask::FOnWriteComplete::CreateLambda([this, Step, &InTask, &InStopToken](FDepthWriterTask::DepthWriteResult InResult) { if (InStopToken.IsStopRequested()) { return; } if (InResult.IsValid()) { int32 CurrentFrame = InResult.ClaimResult(); const float LocalProgress = Step * (CurrentFrame + 1); OnAsyncTaskProgressUpdate(InTask, LocalProgress); } else { NotifyFailure(FMetaHumanCaptureError(EMetaHumanCaptureError::InternalError, InResult.ClaimError().GetMessage())); } });
456 Перебор — for (const TTuple<int32, int32, bool>& Tuple : VideoDepthSyncMap)
458   Объявляет — const int32 DepthFrameIndex = Tuple.Get<1>();
460   Цикл — for (; LastDepthFrameIndex < DepthFrameIndex; ++LastDepthFrameIndex)
462     Если (!DepthConverter.Next())
464       Вызывает NotifyFailure(FMetaHumanCaptureError(EMetaHumanCaptureError::InternalError, DepthConverter.GetError().ToString()))
465       Завершает вызов без значения
470   Вызывает DepthConverter.WriteAsync(OnWriteComplete)
472   Если (InStopToken.IsStopRequested())
474     Вызывает NotifyFailure(FMetaHumanCaptureError(EMetaHumanCaptureError::AbortedByUser))
475     Завершает вызов без значения
479 Вызывает DepthConverter.WaitAsync()
481 Вызывает UE_LOGF(LogMetaHumanCaptureSource, Display, "Convert Mov To Depth Sequence Finished: %ls", *MOVFilePath)
```

<a id="sym-478882"></a>

## FLiveLinkFaceTakeDataConverter::ConvertVideoToDepth::__anond49f24a00302

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanCaptureSource/Private/FootageIngest/Utils/LiveLinkFaceTakeDataConverter.cpp, строка 437 · function

```
FLiveLinkFaceTakeDataConverter::ConvertVideoToDepth::__anond49f24a00302(FDepthWriterTask::DepthWriteResult InResult)
```

Лямбда AST · строки 437–454

```
436 Захват лямбды — [this, Step, &InTask, &InStopToken]
438 Если (InStopToken.IsStopRequested())
440   Завершает вызов без значения
443 Если (InResult.IsValid())
445   Объявляет — int32 CurrentFrame = InResult.ClaimResult();
447   Объявляет — const float LocalProgress = Step * (CurrentFrame + 1);
448   Вызывает OnAsyncTaskProgressUpdate(InTask, LocalProgress)
450 Иначе
452   Вызывает NotifyFailure(FMetaHumanCaptureError(EMetaHumanCaptureError::InternalError, InResult.ClaimError().GetMessage()))
```

<a id="sym-478883"></a>

## FLiveLinkFaceTakeDataConverter::BuildVideoDepthSyncMap

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanCaptureSource/Private/FootageIngest/Utils/LiveLinkFaceTakeDataConverter.cpp, строка 484 · function

```
void FLiveLinkFaceTakeDataConverter::BuildVideoDepthSyncMap(const TArray<TPair<double,bool>> & InVideoFrameTimeInSeconds,const TArray<TPair<double,bool>> & InDepthFrameTimeInSeconds)
```

AST · строки 484–575

```
488 Объявляет — const double SyncTolerance = 0.5 / TakeInfo.VideoMetadata.FrameRate;
491 Объявляет — int32 VideoIndexStart = -1;
492 Цикл — for (int32 VideoIndex = 0; VideoIndex < InVideoFrameTimeInSeconds.Num() && VideoIndexStart == -1; ++VideoIndex)
494   Объявляет — const double VideoFrameTime = InVideoFrameTimeInSeconds[VideoIndex].Key;
495   Цикл — for (int32 DepthIndex = 0; DepthIndex < InDepthFrameTimeInSeconds.Num(); ++DepthIndex)
497     Объявляет — const double DepthFrameTime = InDepthFrameTimeInSeconds[DepthIndex].Key;
498     Если (FMath::Abs(VideoFrameTime - DepthFrameTime) <= SyncTolerance)
500       Записывает в VideoIndexStart значение VideoIndex
501       Выходит из ближайшего цикла или switch — break;
503     Если (DepthFrameTime > VideoFrameTime)
505       Выходит из ближайшего цикла или switch — break;
510 Если (VideoIndexStart == -1)
512   Завершает вызов без значения
516 Вызывает check(TakeInfo.VideoMetadata.FrameRate >= 1.0)
517 Вызывает check(TakeInfo.DepthMetadata.FrameRate >= 1.0)
520 Вызывает check(FMath::IsNearlyZero(FMath::Fmod(TakeInfo.VideoMetadata.FrameRate, TakeInfo.DepthMetadata.FrameRate)))
522 Объявляет — int32 Step = TakeInfo.VideoMetadata.FrameRate / TakeInfo.DepthMetadata.FrameRate;
523 Объявляет — int32 LastDepthFrameIndex = 0;
524 Объявляет — int32 SyncFrameIndex = 0;
525 Объявляет — FFrameRange CurrentExcludedFrameRange;
526 Цикл — for (int32 VideoIndex = VideoIndexStart; VideoIndex < InVideoFrameTimeInSeconds.Num(); VideoIndex += Step, ++SyncFrameIndex)
528   Объявляет — const double VideoFrameTime = InVideoFrameTimeInSeconds[VideoIndex].Key;
529   Цикл — for (int32 DepthIndex = LastDepthFrameIndex; DepthIndex < InDepthFrameTimeInSeconds.Num(); ++DepthIndex)
531     Объявляет — const double DepthFrameTime = InDepthFrameTimeInSeconds[DepthIndex].Key;
532     Объявляет — const bool bMatchingVideoAndDepth = FMath::Abs(VideoFrameTime - DepthFrameTime) <= SyncTolerance;
533     Объявляет — const bool bNoMatchingVideoAndDepth = (!bMatchingVideoAndDepth && (DepthFrameTime > VideoFrameTime));
534     Если (bMatchingVideoAndDepth || bNoMatchingVideoAndDepth)
536       Объявляет — bool bIsDroppedFrame = false;
538       Если (bMatchingVideoAndDepth)
540         Записывает в bIsDroppedFrame значение InVideoFrameTimeInSeconds[VideoIndex].Value || InDepthFrameTimeInSeconds[DepthIndex].Value
541         Вызывает VideoDepthSyncMap.Add({ VideoIndex, DepthIndex, bIsDroppedFrame })
542         Записывает в LastDepthFrameIndex значение DepthIndex
544       Иначе
546         Записывает в bIsDroppedFrame значение true
547         Вызывает VideoDepthSyncMap.Add({ VideoIndex, LastDepthFrameIndex, bIsDroppedFrame })
550       Если (bIsDroppedFrame)
552         Если (CurrentExcludedFrameRange.StartFrame == -1)
554           Записывает в CurrentExcludedFrameRange.StartFrame значение SyncFrameIndex
556         Иначе
556           Если (CurrentExcludedFrameRange.EndFrame != SyncFrameIndex - 1)
558             Вызывает CaptureExcludedFrames.Add(CurrentExcludedFrameRange)
560             Записывает в CurrentExcludedFrameRange.StartFrame значение SyncFrameIndex
563         Записывает в CurrentExcludedFrameRange.EndFrame значение SyncFrameIndex
566       Выходит из ближайшего цикла или switch — break;
571 Если (CurrentExcludedFrameRange.StartFrame != -1)
573   Вызывает CaptureExcludedFrames.Add(CurrentExcludedFrameRange)
```

<a id="sym-478884"></a>

## FLiveLinkFaceTakeDataConverter::ParseFrameLog

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanCaptureSource/Private/FootageIngest/Utils/LiveLinkFaceTakeDataConverter.cpp, строка 577 · function

```
void FLiveLinkFaceTakeDataConverter::ParseFrameLog(TArray<TPair<double,bool>> & OutVideoFrameTimeInSeconds,TArray<TPair<double,bool>> & OutDepthFrameTimeInSeconds)
```

AST · строки 577–670

```
580 Объявляет — const FString FrameLogPath = TakeInfo.GetFrameLogFilePath();
582 Объявляет — TArray<FString> FrameLogLines;
583 Если (!FFileHelper::LoadFileToStringArray(FrameLogLines, *FrameLogPath))
585   Объявляет — FText Message = FText::Format(LOCTEXT("ReadFrameLogFailure", "Failed to read the frame log: {0}."), FText::FromString(FrameLogPath));
586   Вызывает NotifyFailure(FMetaHumanCaptureError(EMetaHumanCaptureError::InternalError, Message.ToString()))
587   Завершает вызов без значения
590 Объявляет — bool bAudioTimecodeFound = false;
591 Объявляет — FFrameRate OriginalFrameRate;
592 Если (TakeInfo.VideoMetadata.FrameRate == 30.0)
594   Записывает в OriginalFrameRate значение FFrameRate{ 30, 1 }
596 Иначе
596   Если (TakeInfo.VideoMetadata.FrameRate == 60.0)
598     Записывает в OriginalFrameRate значение FFrameRate{ 60, 1 }
601 Перебор — for (const FString& Line : FrameLogLines)
603   Объявляет — FrameLogEntry LogEntry;
604   Если (!FrameLogEntry::Parse(Line, LogEntry))
606     Переходит к следующей итерации — continue;
609   Если (LogEntry.EntryType() == FrameLogEntry::VideoType)
611     Вызывает OutVideoFrameTimeInSeconds.Add({ LogEntry.Time(), LogEntry.IsDroppedFrame() })
613     Если (LogEntry.FrameIndex() == 0)
615       Объявляет — FTimecode Timecode;
616       Если (!LogEntry.Timecode(Timecode))
618         Переходит к следующей итерации — continue;
622       Если (OriginalFrameRate == FFrameRate{})
624         Переходит к следующей итерации — continue;
630       Объявляет — FFrameRate TargetFrameRate{30, 1};
631       Записывает в VideoTimecode значение FTimecode::FromTimespan(Timecode.ToTimespan(OriginalFrameRate), TargetFrameRate, true)
632       Записывает в TimecodeRate значение TargetFrameRate
635   Иначе
635     Если (LogEntry.EntryType() == FrameLogEntry::DepthType)
637       Вызывает OutDepthFrameTimeInSeconds.Add({ LogEntry.Time(), LogEntry.IsDroppedFrame() })
639     Иначе
639       Если (LogEntry.EntryType() == FrameLogEntry::AudioType)
641         Если (!bAudioTimecodeFound)
643           Объявляет — FTimecode Timecode;
644           Если (!LogEntry.Timecode(Timecode))
646             Переходит к следующей итерации — continue;
650           Если (OriginalFrameRate == FFrameRate{})
652             Переходит к следующей итерации — continue;
658           Объявляет — FFrameRate TargetFrameRate{ 30, 1};
659           Записывает в AudioTimecode значение FTimecode::FromTimespan(Timecode.ToTimespan(OriginalFrameRate), TargetFrameRate, true)
660           Записывает в bAudioTimecodeFound значение true
666 Если (!bAudioTimecodeFound)
668   Записывает в AudioTimecode значение VideoTimecode
```

<a id="sym-478885"></a>

## FLiveLinkFaceTakeDataConverter::NotifyProgress

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanCaptureSource/Private/FootageIngest/Utils/LiveLinkFaceTakeDataConverter.cpp, строка 672 · function

```
void FLiveLinkFaceTakeDataConverter::NotifyProgress(float InProgress)
```

Передаёт управление OnProgressDelegate.ExecuteIfBound с аргументами InProgress. Сам вызов записан как отдельная инструкция.

AST · строки 672–675

```
674 Вызывает OnProgressDelegate.ExecuteIfBound(InProgress)
```

<a id="sym-478886"></a>

## FLiveLinkFaceTakeDataConverter::NotifyFailure

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanCaptureSource/Private/FootageIngest/Utils/LiveLinkFaceTakeDataConverter.cpp, строка 677 · function

```
void FLiveLinkFaceTakeDataConverter::NotifyFailure(FMetaHumanCaptureError InError)
```

AST · строки 677–680

```
679 Вызывает OnFinishedDelegate.ExecuteIfBound(MoveTemp(InError))
```

<a id="sym-478887"></a>

## FLiveLinkFaceTakeDataConverter::NotifySuccess

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanCaptureSource/Private/FootageIngest/Utils/LiveLinkFaceTakeDataConverter.cpp, строка 682 · function

```
void FLiveLinkFaceTakeDataConverter::NotifySuccess()
```

AST · строки 682–686

```
684 Вызывает OnProgressDelegate.ExecuteIfBound(1.0f)
685 Вызывает OnFinishedDelegate.ExecuteIfBound(ResultOk)
```

<a id="sym-478888"></a>

## FLiveLinkFaceTakeDataConverter::OnAsyncTaskProgressUpdate

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanCaptureSource/Private/FootageIngest/Utils/LiveLinkFaceTakeDataConverter.cpp, строка 688 · function

```
void FLiveLinkFaceTakeDataConverter::OnAsyncTaskProgressUpdate(const FIngestTask & InTask,float InAsyncTaskProgress)
```

AST · строки 688–704

```
690 Если (InAsyncTaskProgress < AsyncTaskProgresses[InTask.Id].load())
692   Завершает вызов без значения
695 Вызывает AsyncTaskProgresses[InTask.Id].store(InAsyncTaskProgress, std::memory_order_relaxed)
697 Объявляет — float TotalProgress = 0.0f;
698 Перебор — for (const std::atomic<float>& AsyncTaskProgress : AsyncTaskProgresses)
700   Обновляет TotalProgress операцией += с AsyncTaskProgress.load()
703 Вызывает NotifyProgress(TotalProgress / AsyncTaskProgresses.Num())
```

<a id="sym-478889"></a>

## FIngestTask::DECLARE_DELEGATE_TwoParams

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanCaptureSource/Private/FootageIngest/Utils/LiveLinkFaceTakeDataConverter.h, строка 15 · prototype

```
FIngestTask::DECLARE_DELEGATE_TwoParams(FTaskHandler,const FIngestTask & InThisTask,const FStopToken & InStopToken)
```

Явное объявление · строки 15–15

```
Объявляет одноадресный делегат. Аргументы объявления — (FTaskHandler,const FIngestTask & InThisTask,const FStopToken & InStopToken). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:57  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void(Param1Type, Param2Type))
```

<a id="sym-478890"></a>

## FIngestTask::FIngestTask

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanCaptureSource/Private/FootageIngest/Utils/LiveLinkFaceTakeDataConverter.h, строка 17 · function

```
FIngestTask::FIngestTask(int32 InId,FTaskHandler InTaskHandler,const FStopToken & InStopToken)
```

AST · строки 17–22

```
18 Инициализирует — : Id(InId) , TaskHandler(MoveTemp(InTaskHandler)) , StopToken(InStopToken)
21 Пустое тело функции.
```

<a id="sym-478891"></a>

## FIngestTask::GetStatId

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanCaptureSource/Private/FootageIngest/Utils/LiveLinkFaceTakeDataConverter.h, строка 24 · function

```
TStatId FIngestTask::GetStatId() const
```

Передаёт управление RETURN_QUICK_DECLARE_CYCLE_STAT с аргументами FIngestTask, STATGROUP_ThreadPoolAsyncTasks. Сам вызов записан как отдельная инструкция.

AST · строки 24–27

```
26 Вызывает RETURN_QUICK_DECLARE_CYCLE_STAT(FIngestTask, STATGROUP_ThreadPoolAsyncTasks)
```

<a id="sym-478892"></a>

## FIngestTask::DoWork

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanCaptureSource/Private/FootageIngest/Utils/LiveLinkFaceTakeDataConverter.h, строка 29 · function

```
void FIngestTask::DoWork()
```

Передаёт управление TaskHandler.ExecuteIfBound с аргументами *this, StopToken. Сам вызов записан как отдельная инструкция.

AST · строки 29–32

```
31 Вызывает TaskHandler.ExecuteIfBound(*this, StopToken)
```

<a id="sym-478893"></a>

## FLiveLinkFaceTakeDataConverter::DECLARE_DELEGATE_OneParam

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanCaptureSource/Private/FootageIngest/Utils/LiveLinkFaceTakeDataConverter.h, строка 42 · prototype

```
FLiveLinkFaceTakeDataConverter::DECLARE_DELEGATE_OneParam(FOnProgress,const float)
```

Явное объявление · строки 42–42

```
Объявляет одноадресный делегат. Аргументы объявления — (FOnProgress,const float). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:48  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-478894"></a>

## FLiveLinkFaceTakeDataConverter::~FLiveLinkFaceTakeDataConverter

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanCaptureSource/Private/FootageIngest/Utils/LiveLinkFaceTakeDataConverter.h, строка 47 · prototype

```
PRAGMA_ENABLE_DEPRECATION_WARNINGS FLiveLinkFaceTakeDataConverter::~FLiveLinkFaceTakeDataConverter()
```

Явное объявление · строки 47–47

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-478895"></a>

## FLiveLinkFaceTakeDataConverter::Convert

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanCaptureSource/Private/FootageIngest/Utils/LiveLinkFaceTakeDataConverter.h, строка 70 · prototype

```
FConvertResult FLiveLinkFaceTakeDataConverter::Convert(const FStopToken & InStopToken)
```

[Разбор связанной реализации](symbols-0479.md#sym-478874)

<a id="sym-478896"></a>

## FLiveLinkFaceTakeDataConverter::Initialize

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanCaptureSource/Private/FootageIngest/Utils/LiveLinkFaceTakeDataConverter.h, строка 71 · prototype

```
bool FLiveLinkFaceTakeDataConverter::Initialize(const FConvertParams & InConvertParams)
```

[Разбор связанной реализации](symbols-0479.md#sym-478873)

<a id="sym-478897"></a>

## FLiveLinkFaceTakeDataConverter::OnFinished

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanCaptureSource/Private/FootageIngest/Utils/LiveLinkFaceTakeDataConverter.h, строка 73 · function

```
FOnFinished & FLiveLinkFaceTakeDataConverter::OnFinished()
```

Границы Ctags · строки 73–76

```
75 Возвращает OnFinishedDelegate
```

<a id="sym-478898"></a>

## FLiveLinkFaceTakeDataConverter::OnProgress

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanCaptureSource/Private/FootageIngest/Utils/LiveLinkFaceTakeDataConverter.h, строка 78 · function

```
FOnProgress & FLiveLinkFaceTakeDataConverter::OnProgress()
```

Границы Ctags · строки 78–81

```
80 Возвращает OnProgressDelegate
```

<a id="sym-478899"></a>

## FLiveLinkFaceTakeDataConverter::ConvertMovToWav

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanCaptureSource/Private/FootageIngest/Utils/LiveLinkFaceTakeDataConverter.h, строка 85 · prototype

```
void FLiveLinkFaceTakeDataConverter::ConvertMovToWav(const FIngestTask & InTask,const FStopToken & InStopToken)
```

[Разбор связанной реализации](symbols-0479.md#sym-478876)

Комментарий исходника

```
Steps to perform the task
```

<a id="sym-478900"></a>

## FLiveLinkFaceTakeDataConverter::ConvertVideoToImageSequenceImplementation

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanCaptureSource/Private/FootageIngest/Utils/LiveLinkFaceTakeDataConverter.h, строка 86 · prototype

```
bool FLiveLinkFaceTakeDataConverter::ConvertVideoToImageSequenceImplementation(const FIngestTask & InTask,const FStopToken & InStopToken)
```

[Разбор связанной реализации](symbols-0479.md#sym-478880)

<a id="sym-478901"></a>

## FLiveLinkFaceTakeDataConverter::ConvertVideoToImageSequence

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanCaptureSource/Private/FootageIngest/Utils/LiveLinkFaceTakeDataConverter.h, строка 88 · prototype

```
void FLiveLinkFaceTakeDataConverter::ConvertVideoToImageSequence(const FIngestTask & InTask,const FStopToken & InStopToken)
```

[Разбор связанной реализации](symbols-0479.md#sym-478879)

<a id="sym-478902"></a>

## FLiveLinkFaceTakeDataConverter::ConvertVideoToDepth

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanCaptureSource/Private/FootageIngest/Utils/LiveLinkFaceTakeDataConverter.h, строка 89 · prototype

```
void FLiveLinkFaceTakeDataConverter::ConvertVideoToDepth(const FIngestTask & InTask,const FStopToken & InStopToken)
```

[Разбор связанной реализации](symbols-0479.md#sym-478881)

<a id="sym-478903"></a>

## FLiveLinkFaceTakeDataConverter::FrameLogEntry::FrameLogEntry

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanCaptureSource/Private/FootageIngest/Utils/LiveLinkFaceTakeDataConverter.h, строка 99 · prototype

```
FLiveLinkFaceTakeDataConverter::FrameLogEntry::FrameLogEntry()
```

Явное объявление · строки 99–99

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-478904"></a>

## FLiveLinkFaceTakeDataConverter::FrameLogEntry::Parse

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanCaptureSource/Private/FootageIngest/Utils/LiveLinkFaceTakeDataConverter.h, строка 100 · prototype

```
bool FLiveLinkFaceTakeDataConverter::FrameLogEntry::Parse(const FString & InLogLine,FrameLogEntry & OutLogEntry)
```

[Разбор связанной реализации](symbols-0479.md#sym-478866)

<a id="sym-478905"></a>

## FLiveLinkFaceTakeDataConverter::FrameLogEntry::EntryType

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanCaptureSource/Private/FootageIngest/Utils/LiveLinkFaceTakeDataConverter.h, строка 102 · prototype

```
char FLiveLinkFaceTakeDataConverter::FrameLogEntry::EntryType()
```

[Разбор связанной реализации](symbols-0479.md#sym-478868)

<a id="sym-478906"></a>

## FLiveLinkFaceTakeDataConverter::FrameLogEntry::FrameIndex

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanCaptureSource/Private/FootageIngest/Utils/LiveLinkFaceTakeDataConverter.h, строка 103 · prototype

```
int64 FLiveLinkFaceTakeDataConverter::FrameLogEntry::FrameIndex()
```

[Разбор связанной реализации](symbols-0479.md#sym-478869)

<a id="sym-478907"></a>

## FLiveLinkFaceTakeDataConverter::FrameLogEntry::Time

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanCaptureSource/Private/FootageIngest/Utils/LiveLinkFaceTakeDataConverter.h, строка 104 · prototype

```
double FLiveLinkFaceTakeDataConverter::FrameLogEntry::Time()
```

[Разбор связанной реализации](symbols-0479.md#sym-478870)

<a id="sym-478908"></a>

## FLiveLinkFaceTakeDataConverter::FrameLogEntry::Timecode

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanCaptureSource/Private/FootageIngest/Utils/LiveLinkFaceTakeDataConverter.h, строка 105 · prototype

```
bool FLiveLinkFaceTakeDataConverter::FrameLogEntry::Timecode(FTimecode & OutTimecode)
```

[Разбор связанной реализации](symbols-0479.md#sym-478871)

<a id="sym-478909"></a>

## FLiveLinkFaceTakeDataConverter::FrameLogEntry::IsDroppedFrame

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanCaptureSource/Private/FootageIngest/Utils/LiveLinkFaceTakeDataConverter.h, строка 106 · prototype

```
bool FLiveLinkFaceTakeDataConverter::FrameLogEntry::IsDroppedFrame()
```

[Разбор связанной реализации](symbols-0479.md#sym-478872)

<a id="sym-478910"></a>

## FLiveLinkFaceTakeDataConverter::FrameLogEntry::FrameLogEntry

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanCaptureSource/Private/FootageIngest/Utils/LiveLinkFaceTakeDataConverter.h, строка 109 · prototype

```
FLiveLinkFaceTakeDataConverter::FrameLogEntry::FrameLogEntry(TArray<FString> && InTokens)
```

[Разбор связанной реализации](symbols-0479.md#sym-478867)

<a id="sym-478911"></a>

## FLiveLinkFaceTakeDataConverter::ExecuteAsyncTasks

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanCaptureSource/Private/FootageIngest/Utils/LiveLinkFaceTakeDataConverter.h, строка 114 · prototype

```
void FLiveLinkFaceTakeDataConverter::ExecuteAsyncTasks(const FStopToken & InStopToken)
```

[Разбор связанной реализации](symbols-0479.md#sym-478875)

<a id="sym-478912"></a>

## FLiveLinkFaceTakeDataConverter::BuildVideoDepthSyncMap

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanCaptureSource/Private/FootageIngest/Utils/LiveLinkFaceTakeDataConverter.h, строка 118 · prototype

```
void FLiveLinkFaceTakeDataConverter::BuildVideoDepthSyncMap(const TArray<TPair<double,bool>> & InVideoFrameTimeInSeconds,const TArray<TPair<double,bool>> & InDepthFrameTimeInSeconds)
```

[Разбор связанной реализации](symbols-0479.md#sym-478883)

Комментарий исходника

```
Video - depth synchronization
```

<a id="sym-478913"></a>

## FLiveLinkFaceTakeDataConverter::NotifyProgress

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanCaptureSource/Private/FootageIngest/Utils/LiveLinkFaceTakeDataConverter.h, строка 121 · prototype

```
void FLiveLinkFaceTakeDataConverter::NotifyProgress(float InProgress)
```

[Разбор связанной реализации](symbols-0479.md#sym-478885)

<a id="sym-478914"></a>

## FLiveLinkFaceTakeDataConverter::NotifyFailure

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanCaptureSource/Private/FootageIngest/Utils/LiveLinkFaceTakeDataConverter.h, строка 123 · prototype

```
PRAGMA_DISABLE_DEPRECATION_WARNINGS void FLiveLinkFaceTakeDataConverter::NotifyFailure(FMetaHumanCaptureError InError)
```

[Разбор связанной реализации](symbols-0479.md#sym-478886)

<a id="sym-478915"></a>

## FLiveLinkFaceTakeDataConverter::NotifySuccess

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanCaptureSource/Private/FootageIngest/Utils/LiveLinkFaceTakeDataConverter.h, строка 125 · prototype

```
PRAGMA_ENABLE_DEPRECATION_WARNINGS void FLiveLinkFaceTakeDataConverter::NotifySuccess()
```

[Разбор связанной реализации](symbols-0479.md#sym-478887)

<a id="sym-478916"></a>

## FLiveLinkFaceTakeDataConverter::OnAsyncTaskProgressUpdate

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanCaptureSource/Private/FootageIngest/Utils/LiveLinkFaceTakeDataConverter.h, строка 127 · prototype

```
void FLiveLinkFaceTakeDataConverter::OnAsyncTaskProgressUpdate(const FIngestTask & InTask,float InAsyncTaskProgress)
```

[Разбор связанной реализации](symbols-0479.md#sym-478888)

<a id="sym-478917"></a>

## FLiveLinkFaceTakeDataConverter::ParseFrameLog

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanCaptureSource/Private/FootageIngest/Utils/LiveLinkFaceTakeDataConverter.h, строка 129 · prototype

```
void FLiveLinkFaceTakeDataConverter::ParseFrameLog(TArray<TPair<double,bool>> & OutVideoFrameTimeInSeconds,TArray<TPair<double,bool>> & OutDepthFrameTimeInSeconds)
```

[Разбор связанной реализации](symbols-0479.md#sym-478884)

<a id="sym-478918"></a>

## FDepthWriteError::FDepthWriteError

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanCaptureSource/Private/FootageIngest/Utils/MetaHumanDepthConverter.cpp, строка 19 · function

```
FDepthWriteError::FDepthWriteError(FString InMessage)
```

AST · строки 19–22

```
20 Инициализирует — : Message(MoveTemp(InMessage))
21 Пустое тело функции.
```

<a id="sym-478919"></a>

## FDepthWriteError::GetMessage

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanCaptureSource/Private/FootageIngest/Utils/MetaHumanDepthConverter.cpp, строка 24 · function

```
const FString & FDepthWriteError::GetMessage() const
```

Границы Ctags · строки 24–27

```
26 Возвращает Message
```

<a id="sym-478920"></a>

## FDepthConverter::FDepthConverter

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanCaptureSource/Private/FootageIngest/Utils/MetaHumanDepthConverter.cpp, строка 29 · function

```
FDepthConverter::FDepthConverter(bool bInShouldCompressFiles)
```

AST · строки 29–37

```
30 Инициализирует — : ReadHandle(nullptr) , Orientation() , FrameIndex(0) , bShouldCompressFiles(bInShouldCompressFiles) , ImageWrapperModule(FModuleManager::LoadModuleChecked<IImageWrapperModule>(FName("ImageWrapper"))) , ImageWriteQueue(FModuleManager::Get().LoadModuleChecked<IImageWriteQueueModule>("ImageWriteQueue").GetWriteQueue())
36 Пустое тело функции.
```

<a id="sym-478921"></a>

## FDepthConverter::Open

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanCaptureSource/Private/FootageIngest/Utils/MetaHumanDepthConverter.cpp, строка 39 · function

```
bool FDepthConverter::Open(const FString & InDepthFilePath,const FString & InExrSequencePath)
```

AST · строки 39–63

```
41 Записывает в DepthFilePath значение InDepthFilePath
42 Записывает в ExrSequencePath значение InExrSequencePath
44 Вызывает ReadHandle.Reset(FPlatformFileManager::Get().GetPlatformFile().OpenRead(*InDepthFilePath))
45 Если (!ReadHandle)
47   Записывает в ErrorText значение FText::Format(LOCTEXT("DepthFileOpenFailed", "Failed to open the depth file: {0}."), FText::FromString(InDepthFilePath))
48   Вызывает UE_LOGF(LogMetaHumanCaptureSource, Error, "%ls", *ErrorText.ToString())
49   Возвращает false
52 Если (const bool bCreatedDirectory = FPlatformFileManager::Get().GetPlatformFile().CreateDirectory(*InExrSequencePath) ; !bCreatedDirectory)
55   Записывает в ErrorText значение FText::Format( LOCTEXT("DirectoryCreationFailed", "Failed to create the directory: {0}."), FText::FromString(InExrSequencePath))
58   Вызывает UE_LOGF(LogMetaHumanCaptureSource, Error, "%ls", *ErrorText.ToString())
59   Возвращает false
62 Возвращает true
```

<a id="sym-478922"></a>

## FDepthConverter::SetGeometry

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanCaptureSource/Private/FootageIngest/Utils/MetaHumanDepthConverter.cpp, строка 65 · function

```
void FDepthConverter::SetGeometry(const FIntPoint InSize,const EMediaOrientation InOrientation)
```

AST · строки 65–85

```
67 Записывает в InputSize значение InSize
68 Записывает в Orientation значение InOrientation
70 Выбор ветви — switch (Orientation)
72   Ветка EMediaOrientation::CW90
73   Ветка EMediaOrientation::CW270
74     Записывает в OutputSize значение FIntPoint(InputSize.Y, InputSize.X)
75     Выходит из ближайшего цикла или switch — break;
76   Ветка EMediaOrientation::Original
77   Ветка EMediaOrientation::CW180
78   Ветка default
79     Записывает в OutputSize значение InputSize
80     Выходит из ближайшего цикла или switch — break;
83 Вызывает DepthBuffer.SetNumZeroed(InputSize.X * InputSize.Y)
84 Вызывает RotatedDepthBuffer.SetNumZeroed(InputSize.X * InputSize.Y)
```

<a id="sym-478923"></a>

## FDepthConverter::Next

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanCaptureSource/Private/FootageIngest/Utils/MetaHumanDepthConverter.cpp, строка 87 · function

```
bool FDepthConverter::Next()
```

AST · строки 87–122

```
89 Объявляет — FFrameHeader Header;
91 Если (!ReadHandle)
93   Возвращает false
96 Цикл с условием — while (ReadHandle->Read(reinterpret_cast<uint8_t*>(&Header), sizeof Header))
98   Выбор ветви — switch (Header.FrameType)
100     Ветка FFrameHeader::EFrameType::DepthData
101       Вызывает CompressedDepthBuffer.SetNum(Header.PayloadLength)
102       Если (!ReadHandle->Read(CompressedDepthBuffer.GetData(), Header.PayloadLength))
104         Записывает в ErrorText значение FText::Format(LOCTEXT("DepthFileDepthDataReadFailed", "Failed to read the depth file: {0}."), FText::FromString(DepthFilePath))
105         Вызывает UE_LOGF(LogMetaHumanCaptureSource, Error, "%ls", *ErrorText.ToString())
106         Возвращает false
108       Возвращает true
109     Ветка default
110       Если (!ReadHandle->Seek(ReadHandle->Tell() + Header.PayloadLength))
112         Записывает в ErrorText значение FText::Format( LOCTEXT("DepthFileReadFailed", "Failed to read from the depth file: {0}."), FText::FromString(ExrSequencePath))
115         Вызывает UE_LOGF(LogMetaHumanCaptureSource, Error, "%ls", *ErrorText.ToString())
120 Записывает в ErrorText значение FText::FromString(TEXT("End of file reached."))
121 Возвращает false
```

<a id="sym-478924"></a>

## ZigzagDecode

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanCaptureSource/Private/FootageIngest/Utils/MetaHumanDepthConverter.cpp, строка 124 · function

```
int16 ZigzagDecode(int16 InValue)
```

AST · строки 124–127

```
126 Возвращает (InValue >> 1) ^ (-(InValue & 1))
```

<a id="sym-478925"></a>

## FDepthConverter::WriteAsync

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanCaptureSource/Private/FootageIngest/Utils/MetaHumanDepthConverter.cpp, строка 129 · function

```
void FDepthConverter::WriteAsync(FDepthWriterTask::FOnWriteComplete InOnWriteComplete)
```

AST · строки 129–146

```
131 Если (!Decompress())
133   Вызывает InOnWriteComplete.ExecuteIfBound(FDepthWriteError(ErrorText.ToString()))
136 Вызывает Transform()
138 Объявляет — FWriteDepthContext WriteContext = { ImageWrapperModule.CreateImageWrapper(EImageFormat::EXR), ExrSequencePath, OutputSize, RotatedDepthBuffer, FrameIndex, bShouldCompressFiles };
139 Объявляет — FDepthWriterTask::FOnWrite OnWriteHandler = FDepthWriterTask::FOnWrite::CreateRaw(this, &FDepthConverter::OnWriteHandler);
141 Объявляет — TUniquePtr<FDepthWriterTask> Task = MakeUnique<FDepthWriterTask>(MoveTemp(WriteContext), MoveTemp(OnWriteHandler), MoveTemp(InOnWriteComplete));
143 Вызывает ImageWriteQueue.Enqueue(MoveTemp(Task))
145 Операция — ++FrameIndex
```

<a id="sym-478926"></a>

## FDepthConverter::WaitAsync

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanCaptureSource/Private/FootageIngest/Utils/MetaHumanDepthConverter.cpp, строка 148 · function

```
void FDepthConverter::WaitAsync()
```

AST · строки 148–152

```
150 Объявляет — TFuture<void> Fence = ImageWriteQueue.CreateFence();
151 Вызывает Fence.Wait()
```

<a id="sym-478927"></a>

## FDepthConverter::Write

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanCaptureSource/Private/FootageIngest/Utils/MetaHumanDepthConverter.cpp, строка 154 · function

```
bool FDepthConverter::Write()
```

AST · строки 154–173

```
156 Если (!Decompress())
158   Возвращает false
161 Вызывает Transform()
163 Объявляет — FWriteDepthContext WriteContext = { ImageWrapperModule.CreateImageWrapper(EImageFormat::EXR), ExrSequencePath, OutputSize, RotatedDepthBuffer, FrameIndex, bShouldCompressFiles };
164 Объявляет — FDepthVoidResult WriteToFileResult = WriteToFile(WriteContext);
165 Если (WriteToFileResult.IsError())
167   Записывает в ErrorText значение FText::FromString(WriteToFileResult.ClaimError().GetMessage())
170 Операция — ++FrameIndex
172 Возвращает WriteToFileResult.IsValid()
```

<a id="sym-478928"></a>

## FDepthConverter::Decompress

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanCaptureSource/Private/FootageIngest/Utils/MetaHumanDepthConverter.cpp, строка 175 · function

```
bool FDepthConverter::Decompress()
```

AST · строки 175–199

```
178 Если (OodleLZ_Decompress(CompressedDepthBuffer.GetData(), CompressedDepthBuffer.Num(), DepthBuffer.GetData(), DepthBuffer.Num() * sizeof(int16)) != DepthBuffer.Num() * sizeof(int16))
181   Записывает в ErrorText значение FText::Format( LOCTEXT("DepthDataCorrupted", "Corrupted depth data: {0}."), FText::FromString(DepthFilePath))
184   Вызывает UE_LOGF(LogMetaHumanCaptureSource, Error, "%ls", *ErrorText.ToString())
185   Возвращает false
189 Объявляет — int16 PreviousValue = 0;
191 Цикл — for (int32 Index = 0; Index < DepthBuffer.Num(); ++Index)
193   Объявляет — const int16 ThisValue = PreviousValue + ZigzagDecode(DepthBuffer[Index]);
194   Записывает в PreviousValue значение ThisValue
195   Записывает в DepthBuffer[Index] значение ThisValue
198 Возвращает true
```

<a id="sym-478929"></a>

## FDepthConverter::Transform

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanCaptureSource/Private/FootageIngest/Utils/MetaHumanDepthConverter.cpp, строка 201 · function

```
void FDepthConverter::Transform()
```

AST · строки 201–245

```
203 Выбор ветви — switch (Orientation)
205   Ветка EMediaOrientation::Original
206     Цикл — for (int32 Y = 0; Y < OutputSize.Y; ++Y)
208       Цикл — for (int32 X = 0; X < OutputSize.X; ++X)
210         Записывает в RotatedDepthBuffer[Y * OutputSize.X + X] значение DepthBuffer[Y * InputSize.X + X] / TrueDepthResolutionPerCentimeter
214     Выходит из ближайшего цикла или switch — break;
215   Ветка EMediaOrientation::CW90
216     Цикл — for (int32 Y = 0; Y < OutputSize.Y; ++Y)
218       Цикл — for (int32 X = 0; X < OutputSize.X; ++X)
220         Записывает в RotatedDepthBuffer[Y * OutputSize.X + X] значение DepthBuffer[X * InputSize.X + (OutputSize.Y - Y - 1)] / TrueDepthResolutionPerCentimeter
224   Ветка EMediaOrientation::CW180
225     Цикл — for (int32 Y = 0; Y < OutputSize.Y; ++Y)
227       Цикл — for (int32 X = 0; X < OutputSize.X; ++X)
229         Записывает в RotatedDepthBuffer[Y * OutputSize.X + X] значение DepthBuffer[(InputSize.Y - Y - 1) * InputSize.X + (InputSize.X - X - 1)] / TrueDepthResolutionPerCentimeter
233     Выходит из ближайшего цикла или switch — break;
234   Ветка EMediaOrientation::CW270
235     Цикл — for (int32 Y = 0; Y < OutputSize.Y; ++Y)
237       Цикл — for (int32 X = 0; X < OutputSize.X; ++X)
239         Записывает в RotatedDepthBuffer[Y * OutputSize.X + X] значение DepthBuffer[(OutputSize.X - X - 1) * InputSize.X + Y] / TrueDepthResolutionPerCentimeter
243     Выходит из ближайшего цикла или switch — break;
```

<a id="sym-478930"></a>

## FDepthConverter::WriteToFile

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanCaptureSource/Private/FootageIngest/Utils/MetaHumanDepthConverter.cpp, строка 247 · function

```
FDepthVoidResult FDepthConverter::WriteToFile(const FWriteDepthContext & InWriteContext)
```

AST · строки 247–274

```
249 Объявляет — const FString ExrFilePath = FPaths::Combine(InWriteContext.ExrSequencePath, FString::Printf(TEXT("depth_%06d.exr"), InWriteContext.FrameIndex));
251 Если (!InWriteContext.ImageWrapper)
253   Объявляет — FString Error = TEXT("Failed to create the image wrapper.");
254   Возвращает FDepthWriteError(MoveTemp(Error))
257 Если (!InWriteContext.ImageWrapper->SetRaw(InWriteContext.RotatedDepthBuffer.GetData(), InWriteContext.RotatedDepthBuffer.Num() * sizeof(float), InWriteContext.OutputSize.X, InWriteContext.OutputSize.Y, ERGBFormat::GrayF, sizeof(float) * 8))
259   Объявляет — FText Error = FText::Format(LOCTEXT("DepthImageCreationFailed", "Failed to create the depth image: {0}."), FText::FromString(ExrFilePath));
260   Возвращает FDepthWriteError(Error.ToString())
263 Объявляет — EImageCompressionQuality Compression = InWriteContext.bShouldCompressFiles ? EImageCompressionQuality::Default : EImageCompressionQuality::Uncompressed;
265 Объявляет — const TArray64<uint8> ExrBuffer = InWriteContext.ImageWrapper->GetCompressed((int32) Compression);
267 Если (!FFileHelper::SaveArrayToFile(ExrBuffer, *ExrFilePath))
269   Объявляет — FText Error = FText::Format(LOCTEXT("DepthImageSaveFailed", "Failed to save the depth image: {0}."), FText::FromString(ExrFilePath));
270   Возвращает FDepthWriteError(Error.ToString())
273 Возвращает ResultOk
```

<a id="sym-478931"></a>

## FDepthConverter::Close

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanCaptureSource/Private/FootageIngest/Utils/MetaHumanDepthConverter.cpp, строка 276 · function

```
void FDepthConverter::Close()
```

AST · строки 276–282

```
278 Вызывает DepthBuffer.Reset()
279 Вызывает RotatedDepthBuffer.Reset()
281 Записывает в ReadHandle значение nullptr
```

<a id="sym-478932"></a>

## FDepthConverter::GetError

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanCaptureSource/Private/FootageIngest/Utils/MetaHumanDepthConverter.cpp, строка 284 · function

```
const FText & FDepthConverter::GetError() const
```

Границы Ctags · строки 284–287

```
286 Возвращает ErrorText
```

<a id="sym-478933"></a>

## FDepthConverter::~FDepthConverter

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanCaptureSource/Private/FootageIngest/Utils/MetaHumanDepthConverter.cpp, строка 289 · function

```
FDepthConverter::~FDepthConverter()
```

AST · строки 289–294

```
291 Вызывает Close()
293 Вызывает WaitAsync()
```

<a id="sym-478934"></a>

## FDepthConverter::OnWriteHandler

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanCaptureSource/Private/FootageIngest/Utils/MetaHumanDepthConverter.cpp, строка 296 · function

```
void FDepthConverter::OnWriteHandler(const FWriteDepthContext & InWriteDepthContext,FDepthWriterTask::FOnWriteComplete InOnWriteComplete)
```

AST · строки 296–306

```
298 Объявляет — FDepthVoidResult WriteToFileResult = WriteToFile(InWriteDepthContext);
299 Если (WriteToFileResult.IsError())
301   Вызывает InOnWriteComplete.ExecuteIfBound(WriteToFileResult.ClaimError())
302   Завершает вызов без значения
305 Вызывает InOnWriteComplete.ExecuteIfBound(InWriteDepthContext.FrameIndex)
```

<a id="sym-478935"></a>

## FDepthWriteError::FDepthWriteError

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanCaptureSource/Private/FootageIngest/Utils/MetaHumanDepthConverter.h, строка 50 · prototype

```
FDepthWriteError::FDepthWriteError()
```

Явное объявление · строки 50–50

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-478936"></a>

## FDepthWriteError::FDepthWriteError

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanCaptureSource/Private/FootageIngest/Utils/MetaHumanDepthConverter.h, строка 51 · prototype

```
FDepthWriteError::FDepthWriteError(FString InMessage)
```

[Разбор связанной реализации](symbols-0479.md#sym-478918)

<a id="sym-478937"></a>

## FDepthWriteError::FDepthWriteError

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanCaptureSource/Private/FootageIngest/Utils/MetaHumanDepthConverter.h, строка 53 · prototype

```
FDepthWriteError::FDepthWriteError(const FDepthWriteError & InOther)
```

Явное объявление · строки 53–53

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-478938"></a>

## FDepthWriteError::FDepthWriteError

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanCaptureSource/Private/FootageIngest/Utils/MetaHumanDepthConverter.h, строка 54 · prototype

```
FDepthWriteError::FDepthWriteError(FDepthWriteError && InOther)
```

Явное объявление · строки 54–54

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-478939"></a>

## FDepthWriteError::operator =

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanCaptureSource/Private/FootageIngest/Utils/MetaHumanDepthConverter.h, строка 56 · prototype

```
FDepthWriteError & FDepthWriteError::operator =(const FDepthWriteError & InOther)
```

Явное объявление · строки 56–56

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-478940"></a>

## FDepthWriteError::operator =

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanCaptureSource/Private/FootageIngest/Utils/MetaHumanDepthConverter.h, строка 57 · prototype

```
FDepthWriteError & FDepthWriteError::operator =(FDepthWriteError && InOther)
```

Явное объявление · строки 57–57

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-478941"></a>

## FDepthWriteError::GetMessage

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanCaptureSource/Private/FootageIngest/Utils/MetaHumanDepthConverter.h, строка 59 · prototype

```
const FString & FDepthWriteError::GetMessage() const
```

[Разбор связанной реализации](symbols-0479.md#sym-478919)

<a id="sym-478942"></a>

## FDepthWriterTask::DECLARE_DELEGATE_OneParam

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanCaptureSource/Private/FootageIngest/Utils/MetaHumanDepthConverter.h, строка 73 · prototype

```
FDepthWriterTask::DECLARE_DELEGATE_OneParam(FOnWriteComplete,DepthWriteResult InResult)
```

Явное объявление · строки 73–73

```
Объявляет одноадресный делегат. Аргументы объявления — (FOnWriteComplete,DepthWriteResult InResult). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:48  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-478943"></a>

## FDepthWriterTask::DECLARE_DELEGATE_TwoParams

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanCaptureSource/Private/FootageIngest/Utils/MetaHumanDepthConverter.h, строка 74 · prototype

```
FDepthWriterTask::DECLARE_DELEGATE_TwoParams(FOnWrite,const FWriteDepthContext & InDepthContext,FOnWriteComplete InCallback)
```

Явное объявление · строки 74–74

```
Объявляет одноадресный делегат. Аргументы объявления — (FOnWrite,const FWriteDepthContext & InDepthContext,FOnWriteComplete InCallback). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:57  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void(Param1Type, Param2Type))
```

<a id="sym-478944"></a>

## FDepthWriterTask::FDepthWriterTask

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanCaptureSource/Private/FootageIngest/Utils/MetaHumanDepthConverter.h, строка 76 · function

```
FDepthWriterTask::FDepthWriterTask()
```

AST · строки 76–78

```
77 Пустое тело функции.
```

<a id="sym-478945"></a>

## FDepthWriterTask::FDepthWriterTask

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanCaptureSource/Private/FootageIngest/Utils/MetaHumanDepthConverter.h, строка 80 · function

```
FDepthWriterTask::FDepthWriterTask(FWriteDepthContext InWriteDepthContext,FOnWrite InOnWrite,FOnWriteComplete InOnWriteComplete)
```

AST · строки 80–85

```
81 Инициализирует — : WriteDepthContext(MoveTemp(InWriteDepthContext)) , OnWrite(MoveTemp(InOnWrite)) , OnWriteComplete(MoveTemp(InOnWriteComplete))
84 Пустое тело функции.
```

<a id="sym-478946"></a>

## FDepthWriterTask::RunTask

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanCaptureSource/Private/FootageIngest/Utils/MetaHumanDepthConverter.h, строка 87 · function

```
bool FDepthWriterTask::RunTask()
```

AST · строки 87–92

```
89 Вызывает OnWrite.ExecuteIfBound(WriteDepthContext, OnWriteComplete)
91 Возвращает true
```

<a id="sym-478947"></a>

## FDepthWriterTask::OnAbandoned

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanCaptureSource/Private/FootageIngest/Utils/MetaHumanDepthConverter.h, строка 94 · function

```
void FDepthWriterTask::OnAbandoned()
```

AST · строки 94–96

```
95 Пустое тело функции.
```

<a id="sym-478948"></a>

## FDepthConverter::FDepthConverter

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanCaptureSource/Private/FootageIngest/Utils/MetaHumanDepthConverter.h, строка 107 · prototype

```
FDepthConverter::FDepthConverter(bool bInShouldCompressFiles)
```

[Разбор связанной реализации](symbols-0479.md#sym-478920)

<a id="sym-478949"></a>

## FDepthConverter::~FDepthConverter

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanCaptureSource/Private/FootageIngest/Utils/MetaHumanDepthConverter.h, строка 108 · prototype

```
FDepthConverter::~FDepthConverter()
```

[Разбор связанной реализации](symbols-0479.md#sym-478933)

<a id="sym-478950"></a>

## FDepthConverter::Open

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanCaptureSource/Private/FootageIngest/Utils/MetaHumanDepthConverter.h, строка 110 · prototype

```
bool FDepthConverter::Open(const FString & InDepthFilePath,const FString & InExrSequencePath)
```

[Разбор связанной реализации](symbols-0479.md#sym-478921)

<a id="sym-478951"></a>

## FDepthConverter::SetGeometry

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanCaptureSource/Private/FootageIngest/Utils/MetaHumanDepthConverter.h, строка 111 · prototype

```
void FDepthConverter::SetGeometry(FIntPoint InSize,EMediaOrientation InOrientation)
```

[Разбор связанной реализации](symbols-0479.md#sym-478922)

<a id="sym-478952"></a>

## FDepthConverter::Next

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanCaptureSource/Private/FootageIngest/Utils/MetaHumanDepthConverter.h, строка 114 · prototype

```
bool FDepthConverter::Next()
```

[Разбор связанной реализации](symbols-0479.md#sym-478923)

Комментарий исходника

```
Jump to the next frame.
```

<a id="sym-478953"></a>

## FDepthConverter::WriteAsync

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanCaptureSource/Private/FootageIngest/Utils/MetaHumanDepthConverter.h, строка 117 · prototype

```
void FDepthConverter::WriteAsync(FDepthWriterTask::FOnWriteComplete InOnWriteComplete)
```

[Разбор связанной реализации](symbols-0479.md#sym-478925)

Комментарий исходника

```
Save the current frame to the next exr file in the image sequence.
```

<a id="sym-478954"></a>

## FDepthConverter::WaitAsync

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanCaptureSource/Private/FootageIngest/Utils/MetaHumanDepthConverter.h, строка 118 · prototype

```
void FDepthConverter::WaitAsync()
```

[Разбор связанной реализации](symbols-0479.md#sym-478926)

<a id="sym-478955"></a>

## FDepthConverter::Write

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanCaptureSource/Private/FootageIngest/Utils/MetaHumanDepthConverter.h, строка 119 · prototype

```
bool FDepthConverter::Write()
```

[Разбор связанной реализации](symbols-0479.md#sym-478927)

<a id="sym-478956"></a>

## FDepthConverter::Close

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanCaptureSource/Private/FootageIngest/Utils/MetaHumanDepthConverter.h, строка 120 · prototype

```
void FDepthConverter::Close()
```

[Разбор связанной реализации](symbols-0479.md#sym-478931)

<a id="sym-478957"></a>

## FDepthConverter::GetError

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanCaptureSource/Private/FootageIngest/Utils/MetaHumanDepthConverter.h, строка 122 · prototype

```
const FText & FDepthConverter::GetError() const
```

[Разбор связанной реализации](symbols-0479.md#sym-478932)

<a id="sym-478958"></a>

## FDepthConverter::Decompress

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanCaptureSource/Private/FootageIngest/Utils/MetaHumanDepthConverter.h, строка 144 · prototype

```
bool FDepthConverter::Decompress()
```

[Разбор связанной реализации](symbols-0479.md#sym-478928)

<a id="sym-478959"></a>

## FDepthConverter::Transform

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanCaptureSource/Private/FootageIngest/Utils/MetaHumanDepthConverter.h, строка 145 · prototype

```
void FDepthConverter::Transform()
```

[Разбор связанной реализации](symbols-0479.md#sym-478929)

<a id="sym-478960"></a>

## FDepthConverter::WriteToFile

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanCaptureSource/Private/FootageIngest/Utils/MetaHumanDepthConverter.h, строка 146 · prototype

```
FDepthVoidResult FDepthConverter::WriteToFile(const FWriteDepthContext & InWriteDepthContext)
```

[Разбор связанной реализации](symbols-0479.md#sym-478930)

<a id="sym-478961"></a>

## FDepthConverter::OnWriteHandler

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanCaptureSource/Private/FootageIngest/Utils/MetaHumanDepthConverter.h, строка 148 · prototype

```
void FDepthConverter::OnWriteHandler(const FWriteDepthContext & InWriteDepthContext,FDepthWriterTask::FOnWriteComplete InOnWriteComplete)
```

[Разбор связанной реализации](symbols-0479.md#sym-478934)

<a id="sym-478962"></a>

## IMetaHumanMediaAudioSourceReader::~IMetaHumanMediaAudioSourceReader

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanCaptureSource/Private/FootageIngest/Utils/MetaHumanMediaSourceReader.h, строка 15 · prototype

```
IMetaHumanMediaAudioSourceReader::~IMetaHumanMediaAudioSourceReader()
```

Явное объявление · строки 15–15

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-478963"></a>

## IMetaHumanMediaAudioSourceReader::Open

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanCaptureSource/Private/FootageIngest/Utils/MetaHumanMediaSourceReader.h, строка 17 · prototype

```
bool IMetaHumanMediaAudioSourceReader::Open(const FString & URL)
```

Явное объявление · строки 17–17

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-478964"></a>

## IMetaHumanMediaAudioSourceReader::GetTotalDuration

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanCaptureSource/Private/FootageIngest/Utils/MetaHumanMediaSourceReader.h, строка 18 · prototype

```
FTimespan IMetaHumanMediaAudioSourceReader::GetTotalDuration() const
```

Явное объявление · строки 18–18

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-478965"></a>

## IMetaHumanMediaAudioSourceReader::Next

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanCaptureSource/Private/FootageIngest/Utils/MetaHumanMediaSourceReader.h, строка 19 · prototype

```
IMediaAudioSample * IMetaHumanMediaAudioSourceReader::Next()
```

Явное объявление · строки 19–19

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-478966"></a>

## IMetaHumanMediaAudioSourceReader::GetFormat

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanCaptureSource/Private/FootageIngest/Utils/MetaHumanMediaSourceReader.h, строка 20 · prototype

```
EMediaAudioSampleFormat IMetaHumanMediaAudioSourceReader::GetFormat() const
```

Явное объявление · строки 20–20

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-478967"></a>

## IMetaHumanMediaAudioSourceReader::GetSampleRate

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanCaptureSource/Private/FootageIngest/Utils/MetaHumanMediaSourceReader.h, строка 21 · prototype

```
uint32 IMetaHumanMediaAudioSourceReader::GetSampleRate() const
```

Явное объявление · строки 21–21

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-478968"></a>

## IMetaHumanMediaAudioSourceReader::GetChannels

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanCaptureSource/Private/FootageIngest/Utils/MetaHumanMediaSourceReader.h, строка 22 · prototype

```
uint32 IMetaHumanMediaAudioSourceReader::GetChannels() const
```

Явное объявление · строки 22–22

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-478969"></a>

## IMetaHumanMediaAudioSourceReader::Close

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanCaptureSource/Private/FootageIngest/Utils/MetaHumanMediaSourceReader.h, строка 23 · prototype

```
void IMetaHumanMediaAudioSourceReader::Close()
```

Явное объявление · строки 23–23

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-478970"></a>

## IMetaHumanMediaAudioSourceReader::Create

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanCaptureSource/Private/FootageIngest/Utils/MetaHumanMediaSourceReader.h, строка 24 · prototype

```
TSharedPtr<IMetaHumanMediaAudioSourceReader,ESPMode::ThreadSafe> IMetaHumanMediaAudioSourceReader::Create()
```

[Разбор связанной реализации](symbols-0480.md#sym-479022)

<a id="sym-478971"></a>

## IMetaHumanMediaVideoSourceReader::~IMetaHumanMediaVideoSourceReader

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanCaptureSource/Private/FootageIngest/Utils/MetaHumanMediaSourceReader.h, строка 30 · prototype

```
IMetaHumanMediaVideoSourceReader::~IMetaHumanMediaVideoSourceReader()
```

Явное объявление · строки 30–30

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-478972"></a>

## IMetaHumanMediaVideoSourceReader::Open

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanCaptureSource/Private/FootageIngest/Utils/MetaHumanMediaSourceReader.h, строка 32 · prototype

```
bool IMetaHumanMediaVideoSourceReader::Open(const FString & URL)
```

Явное объявление · строки 32–32

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-478973"></a>

## IMetaHumanMediaVideoSourceReader::GetTotalDuration

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanCaptureSource/Private/FootageIngest/Utils/MetaHumanMediaSourceReader.h, строка 33 · prototype

```
FTimespan IMetaHumanMediaVideoSourceReader::GetTotalDuration() const
```

Явное объявление · строки 33–33

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-478974"></a>

## IMetaHumanMediaVideoSourceReader::Next

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanCaptureSource/Private/FootageIngest/Utils/MetaHumanMediaSourceReader.h, строка 34 · prototype

```
IMediaTextureSample * IMetaHumanMediaVideoSourceReader::Next()
```

Явное объявление · строки 34–34

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-478975"></a>

## IMetaHumanMediaVideoSourceReader::GetDim

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanCaptureSource/Private/FootageIngest/Utils/MetaHumanMediaSourceReader.h, строка 35 · prototype

```
FIntPoint IMetaHumanMediaVideoSourceReader::GetDim() const
```

Явное объявление · строки 35–35

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-478976"></a>

## IMetaHumanMediaVideoSourceReader::GetFormat

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanCaptureSource/Private/FootageIngest/Utils/MetaHumanMediaSourceReader.h, строка 36 · prototype

```
EMediaTextureSampleFormat IMetaHumanMediaVideoSourceReader::GetFormat() const
```

Явное объявление · строки 36–36

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-478977"></a>

## IMetaHumanMediaVideoSourceReader::SetDefaultOrientation

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanCaptureSource/Private/FootageIngest/Utils/MetaHumanMediaSourceReader.h, строка 37 · prototype

```
void IMetaHumanMediaVideoSourceReader::SetDefaultOrientation(EMediaOrientation InOrientation)
```

Явное объявление · строки 37–37

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-478978"></a>

## IMetaHumanMediaVideoSourceReader::Close

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanCaptureSource/Private/FootageIngest/Utils/MetaHumanMediaSourceReader.h, строка 38 · prototype

```
void IMetaHumanMediaVideoSourceReader::Close()
```

Явное объявление · строки 38–38

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-478979"></a>

## IMetaHumanMediaVideoSourceReader::Create

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanCaptureSource/Private/FootageIngest/Utils/MetaHumanMediaSourceReader.h, строка 39 · prototype

```
TSharedPtr<IMetaHumanMediaVideoSourceReader,ESPMode::ThreadSafe> IMetaHumanMediaVideoSourceReader::Create()
```

[Разбор связанной реализации](symbols-0480.md#sym-479051)

<a id="sym-478980"></a>

## MetaHumanStringContainsWhitespace

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanCaptureSource/Private/FootageIngest/Utils/MetaHumanStringUtils.cpp, строка 5 · function

```
bool MetaHumanStringContainsWhitespace(const FString & InString)
```

AST · строки 5–15

```
7 Перебор — for (const FString::ElementType& Character : InString)
9   Если (FChar::IsWhitespace(Character))
11     Возвращает true
14 Возвращает false
```

<a id="sym-478981"></a>

## MetaHumanStringContainsWhitespace

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanCaptureSource/Private/FootageIngest/Utils/MetaHumanStringUtils.h, строка 7 · prototype

```
bool MetaHumanStringContainsWhitespace(const FString & InString)
```

[Разбор связанной реализации](symbols-0479.md#sym-478980)

<a id="sym-478982"></a>

## DEFINE_LOG_CATEGORY_STATIC

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanCaptureSource/Private/FootageIngest/Utils/MetaHumanWaveFileWriter.cpp, строка 9 · prototype

```
DEFINE_LOG_CATEGORY_STATIC(LogMetaHumanWaveFileWriter,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-424)

<a id="sym-478983"></a>

## FMetaHumanWaveFileWriter::FMetaHumanWaveFileWriter

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanCaptureSource/Private/FootageIngest/Utils/MetaHumanWaveFileWriter.cpp, строка 14 · prototype

```
FMetaHumanWaveFileWriter::FMetaHumanWaveFileWriter()
```

[Разбор связанной реализации](symbols-0479.md#sym-478987)

<a id="sym-478984"></a>

## FMetaHumanWaveFileWriter::Open

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanCaptureSource/Private/FootageIngest/Utils/MetaHumanWaveFileWriter.cpp, строка 17 · prototype

```
bool FMetaHumanWaveFileWriter::Open(const FString & InWavFilename,int32 InSampleRate,int32 InNumChannels,int32 InBitsPerSample)
```

[Разбор связанной реализации](symbols-0479.md#sym-478989)

<a id="sym-478985"></a>

## FMetaHumanWaveFileWriter::Append

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanCaptureSource/Private/FootageIngest/Utils/MetaHumanWaveFileWriter.cpp, строка 18 · prototype

```
bool FMetaHumanWaveFileWriter::Append(IMediaAudioSample * InSample)
```

[Разбор связанной реализации](symbols-0479.md#sym-478990)

<a id="sym-478986"></a>

## FMetaHumanWaveFileWriter::Close

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanCaptureSource/Private/FootageIngest/Utils/MetaHumanWaveFileWriter.cpp, строка 19 · prototype

```
bool FMetaHumanWaveFileWriter::Close()
```

[Разбор связанной реализации](symbols-0479.md#sym-478991)

<a id="sym-478987"></a>

## FMetaHumanWaveFileWriter::FMetaHumanWaveFileWriter

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanCaptureSource/Private/FootageIngest/Utils/MetaHumanWaveFileWriter.cpp, строка 41 · function

```
FMetaHumanWaveFileWriter::FMetaHumanWaveFileWriter()
```

AST · строки 41–46

```
41 Инициализирует — : SampleRate(44100), NumChannels(1), BitsPerSample(16), BlockSize(2), TotalDataBytesWritten(0), FileHandle(nullptr)
45 Пустое тело функции.
```

<a id="sym-478988"></a>

## FMetaHumanWaveFileWriter::~FMetaHumanWaveFileWriter

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanCaptureSource/Private/FootageIngest/Utils/MetaHumanWaveFileWriter.cpp, строка 48 · function

```
FMetaHumanWaveFileWriter::~FMetaHumanWaveFileWriter()
```

AST · строки 48–55

```
50 Если (FileHandle)
52   Операция — delete FileHandle
53   Записывает в FileHandle значение nullptr
```

<a id="sym-478989"></a>

## FMetaHumanWaveFileWriter::Open

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanCaptureSource/Private/FootageIngest/Utils/MetaHumanWaveFileWriter.cpp, строка 57 · function

```
bool FMetaHumanWaveFileWriter::Open(const FString & InWavFilename,const int32 InSampleRate,const int32 InNumChannels,const int32 InBitsPerSample)
```

AST · строки 57–80

```
61 Записывает в SampleRate значение InSampleRate
62 Записывает в NumChannels значение InNumChannels
63 Записывает в BitsPerSample значение InBitsPerSample
64 Записывает в BlockSize значение InNumChannels * InBitsPerSample / 8
66 Записывает в FileHandle значение FPlatformFileManager::Get().GetPlatformFile().OpenWrite(*InWavFilename)
68 Если (!FileHandle)
70   Вызывает UE_LOGF(LogMetaHumanWaveFileWriter, Error, "Failed to create the wave file: %ls", *InWavFilename)
71   Возвращает false
74 Если (!FileHandle->Seek(WaveFileHeaderSize))
76   Вызывает UE_LOGF(LogMetaHumanWaveFileWriter, Error, "Failed to access the wave file: %ls", *InWavFilename)
77   Возвращает false
79 Возвращает true
```

<a id="sym-478990"></a>

## FMetaHumanWaveFileWriter::Append

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanCaptureSource/Private/FootageIngest/Utils/MetaHumanWaveFileWriter.cpp, строка 82 · function

```
bool FMetaHumanWaveFileWriter::Append(IMediaAudioSample * InSample)
```

AST · строки 82–132

```
85 Объявляет — const int64 Time = InSample->GetTime().Time.GetTicks();
86 Объявляет — const int64 Duration = InSample->GetDuration().GetTicks();
87 Объявляет — const uint8* Data = static_cast<const uint8*>(InSample->GetBuffer());
88 Объявляет — const int32 Frames = InSample->GetFrames();
89 Объявляет — const uint32 Size = Frames * BlockSize;
90 Объявляет — uint32 BytesToSkip = 0;
92 Если (Time + Duration < 0)
94   Возвращает true
97 Если (TotalDataBytesWritten <= 0)
101   Если (Time < 0)
103     Записывает в BytesToSkip значение FMath::RoundToInt(Time * SampleRate * -1.0e-7) * BlockSize
105   Иначе
107     Объявляет — const int32 SamplesToPad = FMath::RoundToInt(Time * SampleRate * 1e-7);
108     Объявляет — TArray<uint8> ZeroBlock;
109     Вызывает ZeroBlock.SetNumZeroed(BlockSize)
111     Цикл — for (int32 i = 0; i < SamplesToPad; ++i)
113       Вызывает FileHandle->Write(ZeroBlock.GetData(), ZeroBlock.Num())
114       Обновляет TotalDataBytesWritten операцией += с BlockSize
119 Если (BytesToSkip >= Size)
121   Возвращает true
124 Если (!FileHandle->Write(Data + BytesToSkip, Size - BytesToSkip))
126   Вызывает UE_LOGF(LogMetaHumanWaveFileWriter, Error, "Failed to write onto the wave file")
127   Возвращает false
129 Обновляет TotalDataBytesWritten операцией += с Size - BytesToSkip
131 Возвращает true
```

<a id="sym-478991"></a>

## FMetaHumanWaveFileWriter::Close

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanCaptureSource/Private/FootageIngest/Utils/MetaHumanWaveFileWriter.cpp, строка 134 · function

```
bool FMetaHumanWaveFileWriter::Close()
```

AST · строки 134–181

```
136 Если (!FileHandle)
138   Вызывает UE_LOGF(LogMetaHumanWaveFileWriter, Error, "Failed to close the wave file")
139   Возвращает false
142 Объявляет — uint32 UInt32Buffer;
143 Объявляет — FFormatChunk PCMFormatChunk;
144 Вызывает FileHandle->Seek(0)
146 Записывает в UInt32Buffer значение CHUNK_ID_RIFF
147 Вызывает FileHandle->Write(reinterpret_cast<const uint8*>(&UInt32Buffer), sizeof(uint32))
149 Записывает в UInt32Buffer значение TotalDataBytesWritten + WaveFileHeaderSize - 8
150 Вызывает FileHandle->Write(reinterpret_cast<const uint8*>(&UInt32Buffer), sizeof(uint32))
152 Записывает в UInt32Buffer значение CHUNK_TYPE_WAVE
153 Вызывает FileHandle->Write(reinterpret_cast<const uint8*>(&UInt32Buffer), sizeof(uint32))
155 Записывает в UInt32Buffer значение CHUNK_ID_FMT
156 Вызывает FileHandle->Write(reinterpret_cast<const uint8*>(&UInt32Buffer), sizeof(uint32))
158 Записывает в UInt32Buffer значение PCMFormatChunkSize
159 Вызывает FileHandle->Write(reinterpret_cast<const uint8*>(&UInt32Buffer), sizeof(uint32))
161 Записывает в PCMFormatChunk.FormatTag значение 1
162 Записывает в PCMFormatChunk.NumChannels значение NumChannels
163 Записывает в PCMFormatChunk.SamplesPerSec значение SampleRate
164 Записывает в PCMFormatChunk.AverageBytesPerSec значение SampleRate * NumChannels * BitsPerSample / 8
165 Записывает в PCMFormatChunk.BlockAlign значение NumChannels * BitsPerSample / 8
166 Записывает в PCMFormatChunk.BitsPerSample значение BitsPerSample
168 Вызывает FileHandle->Write(reinterpret_cast<const uint8*>(&PCMFormatChunk), PCMFormatChunkSize)
170 Записывает в UInt32Buffer значение CHUNK_ID_DATA
171 Вызывает FileHandle->Write(reinterpret_cast<const uint8*>(&UInt32Buffer), sizeof(uint32))
173 Записывает в UInt32Buffer значение TotalDataBytesWritten
174 Вызывает FileHandle->Write(reinterpret_cast<const uint8*>(&UInt32Buffer), sizeof(uint32))
176 Вызывает FileHandle->Flush()
177 Операция — delete FileHandle
178 Записывает в FileHandle значение nullptr
180 Возвращает true
```

<a id="sym-478992"></a>

## IMetaHumanWaveFileWriter::Create

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanCaptureSource/Private/FootageIngest/Utils/MetaHumanWaveFileWriter.cpp, строка 183 · function

```
TSharedPtr<IMetaHumanWaveFileWriter> IMetaHumanWaveFileWriter::Create()
```

AST · строки 183–186

```
185 Возвращает MakeShared<FMetaHumanWaveFileWriter>()
```

<a id="sym-478993"></a>

## IMetaHumanWaveFileWriter::Open

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanCaptureSource/Private/FootageIngest/Utils/MetaHumanWaveFileWriter.h, строка 10 · prototype

```
bool IMetaHumanWaveFileWriter::Open(const FString & WavFilename,int32 SampleRate,int32 NumChannels,int32 BitsPerSample)
```

Явное объявление · строки 10–10

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-478994"></a>

## IMetaHumanWaveFileWriter::Append

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanCaptureSource/Private/FootageIngest/Utils/MetaHumanWaveFileWriter.h, строка 11 · prototype

```
bool IMetaHumanWaveFileWriter::Append(class IMediaAudioSample * Sample)
```

Явное объявление · строки 11–11

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-478995"></a>

## IMetaHumanWaveFileWriter::Close

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanCaptureSource/Private/FootageIngest/Utils/MetaHumanWaveFileWriter.h, строка 12 · prototype

```
bool IMetaHumanWaveFileWriter::Close()
```

Явное объявление · строки 12–12

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-478996"></a>

## IMetaHumanWaveFileWriter::~IMetaHumanWaveFileWriter

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanCaptureSource/Private/FootageIngest/Utils/MetaHumanWaveFileWriter.h, строка 14 · prototype

```
IMetaHumanWaveFileWriter::~IMetaHumanWaveFileWriter()
```

Явное объявление · строки 14–14

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-478997"></a>

## IMetaHumanWaveFileWriter::Create

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanCaptureSource/Private/FootageIngest/Utils/MetaHumanWaveFileWriter.h, строка 16 · prototype

```
TSharedPtr<IMetaHumanWaveFileWriter> IMetaHumanWaveFileWriter::Create()
```

[Разбор связанной реализации](symbols-0479.md#sym-478992)

<a id="sym-478998"></a>

## FMetaHumanMediaAudioSample::GetBuffer

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanCaptureSource/Private/FootageIngest/Utils/Windows/MetaHumanMediaSourceReader_Windows.cpp, строка 30 · function

```
const void * FMetaHumanMediaAudioSample::GetBuffer()
```

Возвращает результат Buffer.GetData без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 30–30

```
30 Возвращает Buffer.GetData()
```

<a id="sym-478999"></a>

## FMetaHumanMediaAudioSample::GetChannels

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanCaptureSource/Private/FootageIngest/Utils/Windows/MetaHumanMediaSourceReader_Windows.cpp, строка 31 · function

```
uint32 FMetaHumanMediaAudioSample::GetChannels() const
```

AST · строки 31–31

```
31 Возвращает Channels
```

<a id="sym-479000"></a>

## FMetaHumanMediaAudioSample::GetDuration

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanCaptureSource/Private/FootageIngest/Utils/Windows/MetaHumanMediaSourceReader_Windows.cpp, строка 32 · function

```
FTimespan FMetaHumanMediaAudioSample::GetDuration() const
```

AST · строки 32–32

```
32 Возвращает Duration
```

