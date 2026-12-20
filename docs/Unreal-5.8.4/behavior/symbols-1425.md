# Записи 1424001–1425000

[По модулям](README.md) · [Предыдущий том](symbols-1424.md) · [Следующий том](symbols-1426.md)

<a id="sym-1424001"></a>

## UE::IoStore::HTTP::DetailTwo::FBody::GetRemaining

Source/Runtime/Experimental/IoStore/HttpClient/Private/TransactionTwo.inl, строка 903 · function

```
int64 UE::IoStore::HTTP::DetailTwo::FBody::GetRemaining() const
```

AST · строки 903–906

```
905 Возвращает Remaining
```

<a id="sym-1424002"></a>

## UE::IoStore::HTTP::DetailTwo::FBody::TryRecv

Source/Runtime/Experimental/IoStore/HttpClient/Private/TransactionTwo.inl, строка 909 · function

```
FOutcome UE::IoStore::HTTP::DetailTwo::FBody::TryRecv(FMutableMemoryView Dest,FTlsPeer & Peer)
```

AST · строки 909–928

```
911 Если (!IsChunked())
913   Если (Remaining < 0)
915     Записывает в Remaining значение GetContentLength()
917   Записывает в Dest значение Dest.Left(Remaining)
920 Объявляет — FOutcome Outcome = GetDriver().RecvBody(Peer, Dest);
921 Если (Outcome.IsError())
923   Возвращает Outcome
926 Обновляет Remaining операцией -= с Outcome.GetResult()
927 Возвращает Outcome
```

<a id="sym-1424003"></a>

## UE::IoStore::HTTP::HandshakeTwo

Source/Runtime/Experimental/IoStore/HttpClient/Private/TransactionTwo.inl, строка 945 · function

```
FOutcome UE::IoStore::HTTP::HandshakeTwo(FTlsPeer & Peer,void * & PeerData)
```

AST · строки 945–956

```
947 Объявляет — using namespace DetailTwo;
949 Если (PeerData == nullptr)
951   Записывает в PeerData значение new FDriverNg(Peer)
954 Объявляет — auto* Driver = (FDriverNg*)PeerData;
955 Возвращает Driver->Handshake(Peer)
```

<a id="sym-1424004"></a>

## UE::IoStore::HTTP::TickTwo

Source/Runtime/Experimental/IoStore/HttpClient/Private/TransactionTwo.inl, строка 959 · function

```
FOutcome UE::IoStore::HTTP::TickTwo(FTlsPeer & Peer,void * PeerData)
```

AST · строки 959–970

```
961 Объявляет — using namespace DetailTwo;
963 Объявляет — auto* Driver = (FDriverNg*)PeerData;
964 Если (Driver == nullptr)
966   Возвращает FOutcome::Error("ng-driver is unexpectedly null")
969 Возвращает Driver->GetTransactId(Peer)
```

<a id="sym-1424005"></a>

## UE::IoStore::HTTP::CancelTwo

Source/Runtime/Experimental/IoStore/HttpClient/Private/TransactionTwo.inl, строка 973 · function

```
bool UE::IoStore::HTTP::CancelTwo(FTlsPeer & Peer,void * PeerData,FTransactId Id)
```

AST · строки 973–984

```
975 Объявляет — using namespace DetailTwo;
977 Объявляет — auto* Driver = (FDriverNg*)PeerData;
978 Если (Driver != nullptr)
980   Возвращает Driver->CancelTransaction(Peer, Id)
983 Возвращает false
```

<a id="sym-1424006"></a>

## UE::IoStore::HTTP::SkipPendingTransactTwo

Source/Runtime/Experimental/IoStore/HttpClient/Private/TransactionTwo.inl, строка 987 · function

```
void UE::IoStore::HTTP::SkipPendingTransactTwo(FTlsPeer &,void * PeerData)
```

AST · строки 987–996

```
989 Объявляет — using namespace DetailTwo;
991 Объявляет — auto* Driver = (FDriverNg*)PeerData;
992 Если (Driver != nullptr)
994   Возвращает Driver->SkipTransaction()
```

<a id="sym-1424007"></a>

## UE::IoStore::HTTP::GoAwayTwo

Source/Runtime/Experimental/IoStore/HttpClient/Private/TransactionTwo.inl, строка 999 · function

```
void UE::IoStore::HTTP::GoAwayTwo(FTlsPeer & Peer,void * PeerData)
```

AST · строки 999–1011

```
1001 Объявляет — using namespace DetailTwo;
1003 Объявляет — auto* Driver = (FDriverNg*)PeerData;
1004 Если (Driver == nullptr)
1006   Завершает вызов без значения
1009 Вызывает Driver->GoAway(Peer)
1010 Операция — delete Driver
```

<a id="sym-1424008"></a>

## UE::IoStore::HTTP::FTransactionTwo::Begin

Source/Runtime/Experimental/IoStore/HttpClient/Private/TransactionTwo.inl, строка 1023 · function

```
void UE::IoStore::HTTP::FTransactionTwo::Begin(...)
```

AST · строки 1023–1023

```
1023 Пустое тело функции.
```

<a id="sym-1424009"></a>

## UE::IoStore::HTTP::FTransactionTwo::AddHeader

Source/Runtime/Experimental/IoStore/HttpClient/Private/TransactionTwo.inl, строка 1024 · function

```
void UE::IoStore::HTTP::FTransactionTwo::AddHeader(...)
```

AST · строки 1024–1024

```
1024 Пустое тело функции.
```

<a id="sym-1424010"></a>

## UE::IoStore::HTTP::FTransactionTwo::End

Source/Runtime/Experimental/IoStore/HttpClient/Private/TransactionTwo.inl, строка 1025 · function

```
FTransactId UE::IoStore::HTTP::FTransactionTwo::End(...)
```

AST · строки 1025–1025

```
1025 Возвращает 0
```

<a id="sym-1424011"></a>

## UE::IoStore::HTTP::FTransactionTwo::TrySendRequest

Source/Runtime/Experimental/IoStore/HttpClient/Private/TransactionTwo.inl, строка 1026 · function

```
FOutcome UE::IoStore::HTTP::FTransactionTwo::TrySendRequest(FTlsPeer &)
```

Возвращает результат FOutcome::None без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1026–1026

```
1026 Возвращает FOutcome::None()
```

<a id="sym-1424012"></a>

## UE::IoStore::HTTP::FTransactionTwo::TryRecvResponse

Source/Runtime/Experimental/IoStore/HttpClient/Private/TransactionTwo.inl, строка 1027 · function

```
FOutcome UE::IoStore::HTTP::FTransactionTwo::TryRecvResponse(FTlsPeer &)
```

Возвращает результат FOutcome::None без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1027–1027

```
1027 Возвращает FOutcome::None()
```

<a id="sym-1424013"></a>

## UE::IoStore::HTTP::FTransactionTwo::IsKeepAlive

Source/Runtime/Experimental/IoStore/HttpClient/Private/TransactionTwo.inl, строка 1028 · function

```
bool UE::IoStore::HTTP::FTransactionTwo::IsKeepAlive() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 1028–1028

```
1028 Возвращает false
```

<a id="sym-1424014"></a>

## UE::IoStore::HTTP::FTransactionTwo::GetStatusCode

Source/Runtime/Experimental/IoStore/HttpClient/Private/TransactionTwo.inl, строка 1029 · function

```
uint32 UE::IoStore::HTTP::FTransactionTwo::GetStatusCode() const
```

AST · строки 1029–1029

```
1029 Возвращает 0
```

<a id="sym-1424015"></a>

## UE::IoStore::HTTP::FTransactionTwo::GetStatusMessage

Source/Runtime/Experimental/IoStore/HttpClient/Private/TransactionTwo.inl, строка 1030 · function

```
FAnsiStringView UE::IoStore::HTTP::FTransactionTwo::GetStatusMessage() const
```

AST · строки 1030–1030

```
1030 Возвращает {}
```

<a id="sym-1424016"></a>

## UE::IoStore::HTTP::FTransactionTwo::GetContentLength

Source/Runtime/Experimental/IoStore/HttpClient/Private/TransactionTwo.inl, строка 1031 · function

```
int64 UE::IoStore::HTTP::FTransactionTwo::GetContentLength() const
```

AST · строки 1031–1031

```
1031 Возвращает -1
```

<a id="sym-1424017"></a>

## UE::IoStore::HTTP::FTransactionTwo::IsChunked

Source/Runtime/Experimental/IoStore/HttpClient/Private/TransactionTwo.inl, строка 1032 · function

```
bool UE::IoStore::HTTP::FTransactionTwo::IsChunked() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 1032–1032

```
1032 Возвращает false
```

<a id="sym-1424018"></a>

## UE::IoStore::HTTP::FTransactionTwo::GetRemaining

Source/Runtime/Experimental/IoStore/HttpClient/Private/TransactionTwo.inl, строка 1033 · function

```
int64 UE::IoStore::HTTP::FTransactionTwo::GetRemaining() const
```

AST · строки 1033–1033

```
1033 Возвращает -1
```

<a id="sym-1424019"></a>

## UE::IoStore::HTTP::FTransactionTwo::ReadHeaders

Source/Runtime/Experimental/IoStore/HttpClient/Private/TransactionTwo.inl, строка 1034 · function

```
void UE::IoStore::HTTP::FTransactionTwo::ReadHeaders(FResponse::FHeaderSink) const
```

AST · строки 1034–1034

```
1034 Пустое тело функции.
```

<a id="sym-1424020"></a>

## UE::IoStore::HTTP::FTransactionTwo::TryRecv

Source/Runtime/Experimental/IoStore/HttpClient/Private/TransactionTwo.inl, строка 1035 · function

```
FOutcome UE::IoStore::HTTP::FTransactionTwo::TryRecv(FMutableMemoryView,FTlsPeer &)
```

Возвращает результат FOutcome::None без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1035–1035

```
1035 Возвращает FOutcome::None()
```

<a id="sym-1424021"></a>

## UE::IoStore::HTTP::HandshakeTwo

Source/Runtime/Experimental/IoStore/HttpClient/Private/TransactionTwo.inl, строка 1038 · function

```
FOutcome UE::IoStore::HTTP::HandshakeTwo(FTlsPeer &,void * &)
```

Возвращает результат FOutcome::None без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1038–1038

```
1038 Возвращает FOutcome::None()
```

<a id="sym-1424022"></a>

## UE::IoStore::HTTP::TickTwo

Source/Runtime/Experimental/IoStore/HttpClient/Private/TransactionTwo.inl, строка 1039 · function

```
FOutcome UE::IoStore::HTTP::TickTwo(FTlsPeer &,void *)
```

Возвращает результат FOutcome::None без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1039–1039

```
1039 Возвращает FOutcome::None()
```

<a id="sym-1424023"></a>

## UE::IoStore::HTTP::CancelTwo

Source/Runtime/Experimental/IoStore/HttpClient/Private/TransactionTwo.inl, строка 1040 · function

```
bool UE::IoStore::HTTP::CancelTwo(FTlsPeer &,void *,FTransactId)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 1040–1040

```
1040 Возвращает false
```

<a id="sym-1424024"></a>

## UE::IoStore::HTTP::SkipPendingTransactTwo

Source/Runtime/Experimental/IoStore/HttpClient/Private/TransactionTwo.inl, строка 1041 · function

```
void UE::IoStore::HTTP::SkipPendingTransactTwo(FTlsPeer &,void *)
```

AST · строки 1041–1041

```
1041 Пустое тело функции.
```

<a id="sym-1424025"></a>

## UE::IoStore::HTTP::GoAwayTwo

Source/Runtime/Experimental/IoStore/HttpClient/Private/TransactionTwo.inl, строка 1042 · function

```
void UE::IoStore::HTTP::GoAwayTwo(FTlsPeer &,void *)
```

AST · строки 1042–1042

```
1042 Пустое тело функции.
```

<a id="sym-1424026"></a>

## UE::TAtomicFlags::Add

Source/Runtime/Experimental/IoStore/OnDemand/Private/AtomicFlags.h, строка 16 · function

```
FlagType UE::TAtomicFlags::Add(FlagType FlagsToAdd,std::memory_order Order=std::memory_order_seq_cst)
```

AST · строки 16–19

```
18 Возвращает (FlagType)Flags.fetch_or((UnderlyingType)FlagsToAdd, Order)
```

<a id="sym-1424027"></a>

## UE::TAtomicFlags::Remove

Source/Runtime/Experimental/IoStore/OnDemand/Private/AtomicFlags.h, строка 21 · function

```
FlagType UE::TAtomicFlags::Remove(FlagType FlagsToAdd,std::memory_order Order=std::memory_order_seq_cst)
```

AST · строки 21–24

```
23 Возвращает (FlagType)Flags.fetch_and(~((UnderlyingType)FlagsToAdd), Order)
```

<a id="sym-1424028"></a>

## UE::TAtomicFlags::HasAny

Source/Runtime/Experimental/IoStore/OnDemand/Private/AtomicFlags.h, строка 26 · function

```
bool UE::TAtomicFlags::HasAny(FlagType Contains,std::memory_order Order=std::memory_order_seq_cst)
```

AST · строки 26–29

```
28 Возвращает (Flags.load(Order) & (UnderlyingType)Contains) != 0
```

<a id="sym-1424029"></a>

## UE::TAtomicFlags::Get

Source/Runtime/Experimental/IoStore/OnDemand/Private/AtomicFlags.h, строка 31 · function

```
FlagType UE::TAtomicFlags::Get(std::memory_order Order=std::memory_order_seq_cst) const
```

AST · строки 31–34

```
33 Возвращает (FlagType)Flags.load(Order)
```

<a id="sym-1424030"></a>

## UE::TAtomicFlags::TrySet

Source/Runtime/Experimental/IoStore/OnDemand/Private/AtomicFlags.h, строка 36 · function

```
bool UE::TAtomicFlags::TrySet(FlagType FlagsToSet,std::memory_order Order=std::memory_order_seq_cst)
```

AST · строки 36–40

```
38 Объявляет — UnderlyingType Expected = Flags.load(Order);
39 Возвращает Flags.compare_exchange_strong(Expected, (UnderlyingType)FlagsToSet)
```

<a id="sym-1424031"></a>

## FConsoleCommandUnregister::operator ()

Source/Runtime/Experimental/IoStore/OnDemand/Private/CVarUtilities.h, строка 12 · prototype

```
void FConsoleCommandUnregister::operator ()(IConsoleCommand * ConsoleCommandPtr) const
```

[Разбор связанной реализации](symbols-1425.md#sym-1424746)

<a id="sym-1424032"></a>

## UE::IoStore::FOnDemandDebugCommands::FOnDemandDebugCommands

Source/Runtime/Experimental/IoStore/OnDemand/Private/DebugCommands.cpp, строка 23 · function

```
UE::IoStore::FOnDemandDebugCommands::FOnDemandDebugCommands(FOnDemandIoStore * InOnDemandIoStore)
```

AST · строки 23–29

```
24 Инициализирует — : OnDemandIoStore(InOnDemandIoStore)
26 Вызывает check(InOnDemandIoStore != nullptr)
28 Вызывает BindConsoleCommands()
```

<a id="sym-1424033"></a>

## UE::IoStore::FOnDemandDebugCommands::~FOnDemandDebugCommands

Source/Runtime/Experimental/IoStore/OnDemand/Private/DebugCommands.cpp, строка 31 · function

```
UE::IoStore::FOnDemandDebugCommands::~FOnDemandDebugCommands()
```

Передаёт управление UnbindConsoleCommands без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 31–34

```
33 Вызывает UnbindConsoleCommands()
```

<a id="sym-1424034"></a>

## UE::IoStore::FOnDemandDebugCommands::BindConsoleCommands

Source/Runtime/Experimental/IoStore/OnDemand/Private/DebugCommands.cpp, строка 36 · function

```
void UE::IoStore::FOnDemandDebugCommands::BindConsoleCommands()
```

AST · строки 36–72

```
38 Ветка препроцессора — #if !NO_CVARS
39   Вызывает DynamicConsoleCommands.Emplace( IConsoleManager::Get().RegisterConsoleCommand( TEXT("ias.InvokeHttpFailure"), TEXT("Marks the current ias http connections as failed and forcing them  to try to reconnect"), FConsoleCommandDelegate::CreateLambda([this]() { UE_LOGF(LogIas, Display, "User invoked http error via 'ias.InvokeHttpFailure'"); FHostGroupManager::Get().DisconnectAll(); }), ECVF_Default) )
51   Вызывает DynamicConsoleCommands.Emplace( IConsoleManager::Get().RegisterConsoleCommand( TEXT("ias.RunRequestTest"), TEXT("[optional Number of requests to make] Creates a number of requests for chunks that can be found in that IAS system"), FConsoleCommandWithArgsDelegate::CreateRaw(this, &FOnDemandDebugCommands::RunRequestTest), ECVF_Default))
58   Вызывает DynamicConsoleCommands.Emplace( IConsoleManager::Get().RegisterConsoleCommand( TEXT("iax.LatencyTests"), TEXT(""), FConsoleCommandDelegate::CreateRaw(this, &FOnDemandDebugCommands::RunLatencyTests), ECVF_Default))
65   Вызывает DynamicConsoleCommands.Emplace( IConsoleManager::Get().RegisterConsoleCommand( TEXT("iad.RecordReplayStop"), TEXT(""), FConsoleCommandDelegate::CreateRaw(this, &FOnDemandDebugCommands::RecordReplayStop), ECVF_Default))
```

<a id="sym-1424035"></a>

## UE::IoStore::FOnDemandDebugCommands::BindConsoleCommands::__anonfb8074720102

Source/Runtime/Experimental/IoStore/OnDemand/Private/DebugCommands.cpp, строка 44 · function

```
UE::IoStore::FOnDemandDebugCommands::BindConsoleCommands::__anonfb8074720102()
```

Лямбда AST · строки 44–47

```
43 Захват лямбды — [this]
45 Вызывает UE_LOGF(LogIas, Display, "User invoked http error via 'ias.InvokeHttpFailure'")
46 Вызывает FHostGroupManager::Get().DisconnectAll()
```

<a id="sym-1424036"></a>

## UE::IoStore::FOnDemandDebugCommands::UnbindConsoleCommands

Source/Runtime/Experimental/IoStore/OnDemand/Private/DebugCommands.cpp, строка 74 · function

```
void UE::IoStore::FOnDemandDebugCommands::UnbindConsoleCommands()
```

AST · строки 74–80

```
76 Перебор — for (IConsoleCommand* Cmd : DynamicConsoleCommands)
78   Вызывает IConsoleManager::Get().UnregisterConsoleObject(Cmd)
```

<a id="sym-1424037"></a>

## UE::IoStore::FOnDemandDebugCommands::RunRequestTest

Source/Runtime/Experimental/IoStore/OnDemand/Private/DebugCommands.cpp, строка 82 · function

```
void UE::IoStore::FOnDemandDebugCommands::RunRequestTest(const TArray<FString> & Args) const
```

AST · строки 82–171

```
84 Объявляет — int32 NumToRequest = -1;
85 Объявляет — const float CancelWaitTime = 5.0f;
86 Объявляет — bool bCancelRequests = false;
87 Объявляет — bool bQuitAfterTest = false;
90 Перебор — for (const FString& Arg : Args)
92   Если (UE::String::IsNumeric(Arg))
94     Если (NumToRequest != -1)
96       Вызывает UE_LOGF(LogIas, Error, "Too many numeric args for 'ias.RunRequestTest'")
97       Завершает вызов без значения
100     Объявляет — int32 ArgValue = TCString<TCHAR>::Atoi(*Arg);
101     Записывает в NumToRequest значение ArgValue > 0 ? ArgValue : MAX_int32
103   Иначе
103     Если (Arg == "Cancel")
105       Записывает в bCancelRequests значение true
107     Иначе
107       Если (Arg == "Quit")
109         Записывает в bQuitAfterTest значение true
111       Иначе
113         Вызывает UE_LOGF(LogIas, Error, "Unknown arg '%ls' for 'ias.RunRequestTest'", *Arg)
114         Завершает вызов без значения
119 Записывает в NumToRequest значение NumToRequest == -1 ? 1000 : NumToRequest
121 Объявляет — TArray<FIoChunkId> RequestIds = OnDemandIoStore->DebugFindStreamingChunkIds(NumToRequest);
123 Вызывает UE_LOGF(LogIas, Display, "Running IAS Request Test with %d requests...", RequestIds.Num())
125 Объявляет — TArray<FIoRequest> Requests;
127 Объявляет — FIoBatch IoBatch;
128 Объявляет — uint64 TotalDownloadSize = 0;
129 Перебор — for (const FIoChunkId& Id : RequestIds)
131   Объявляет — FIoRequest Request = IoBatch.Read(Id, FIoReadOptions(), IoDispatcherPriority_Medium);
132   Вызывает Requests.Emplace(MoveTemp(Request))
134   Обновляет TotalDownloadSize операцией += с OnDemandIoStore->GetStreamingChunkInfo(Id).EncodedSize()
137 Объявляет — const double StartTime = FPlatformTime::Seconds();
139 Вызывает IoBatch.IssueWithCallback([StartTime, TotalDownloadSize, bQuitAfterTest]() { const double TotalTime = FPlatformTime::Seconds() - StartTime; const double DataSizeMiB = static_cast<double>(TotalDownloadSize) / (1024.0 * 1024.0); const double DataRate = TotalTime > 0.0 ? DataSizeMiB / TotalTime : 0.0; UE_LOGF(LogIas, Display, "IAS Request Test downloaded %.2f(MiB) in %.3f(s) %.3f(MiB/s)", DataSizeMiB, TotalTime, DataRate); if (bQuitAfterTest) { UE_LOGF(LogIas, Display, "Quitting now that the request batch has completed"); FPlatformMisc::RequestExitWithStatus(false, 0); } })
154 Если (bCancelRequests)
156   Вызывает UE_LOGF(LogIas, Display, "Requests will be canceled in %f seconds", CancelWaitTime)
158   Вызывает FTSTicker::GetCoreTicker().AddTicker(TEXT("IASDebugCancel"), CancelWaitTime, [Requests = MoveTemp(Requests)](float DeltaTime) mutable { for (FIoRequest& Request : Requests) { Request.Cancel(); } UE_LOGF(LogIas, Display, "Canceled all requests!"); return false; })
170 Вызывает UE_CLOGF(bQuitAfterTest, LogIas, Display, "Process will quit once the requests have been completed")
```

<a id="sym-1424038"></a>

## UE::IoStore::FOnDemandDebugCommands::RunRequestTest::__anonfb8074720202

Source/Runtime/Experimental/IoStore/OnDemand/Private/DebugCommands.cpp, строка 140 · function

```
UE::IoStore::FOnDemandDebugCommands::RunRequestTest::__anonfb8074720202()
```

Лямбда AST · строки 140–152

```
139 Захват лямбды — [StartTime, TotalDownloadSize, bQuitAfterTest]
141 Объявляет — const double TotalTime = FPlatformTime::Seconds() - StartTime;
142 Объявляет — const double DataSizeMiB = static_cast<double>(TotalDownloadSize) / (1024.0 * 1024.0);
143 Объявляет — const double DataRate = TotalTime > 0.0 ? DataSizeMiB / TotalTime : 0.0;
145 Вызывает UE_LOGF(LogIas, Display, "IAS Request Test downloaded %.2f(MiB) in %.3f(s) %.3f(MiB/s)", DataSizeMiB, TotalTime, DataRate)
147 Если (bQuitAfterTest)
149   Вызывает UE_LOGF(LogIas, Display, "Quitting now that the request batch has completed")
150   Вызывает FPlatformMisc::RequestExitWithStatus(false, 0)
```

<a id="sym-1424039"></a>

## UE::IoStore::FOnDemandDebugCommands::RunRequestTest::__anonfb8074720302

Source/Runtime/Experimental/IoStore/OnDemand/Private/DebugCommands.cpp, строка 159 · function

```
UE::IoStore::FOnDemandDebugCommands::RunRequestTest::__anonfb8074720302(float DeltaTime)
```

Лямбда AST · строки 159–167

```
158 Захват лямбды — [Requests = MoveTemp(Requests)]
160 Перебор — for (FIoRequest& Request : Requests)
162   Вызывает Request.Cancel()
165 Вызывает UE_LOGF(LogIas, Display, "Canceled all requests!")
166 Возвращает false
```

<a id="sym-1424040"></a>

## UE::IoStore::FOnDemandDebugCommands::RunLatencyTests

Source/Runtime/Experimental/IoStore/OnDemand/Private/DebugCommands.cpp, строка 173 · function

```
void UE::IoStore::FOnDemandDebugCommands::RunLatencyTests() const
```

AST · строки 173–196

```
175 Объявляет — bool bLoggedHostGroup = false;
177 Вызывает FHostGroupManager::Get().ForEachHostGroup([&bLoggedHostGroup](const FIASHostGroup& HostGroup) { if (!HostGroup.IsResolved() || HostGroup.GetHostUrls().IsEmpty()) { return; } bLoggedHostGroup = true; UE_LOGF(LogIas, Log, "--------------------------------------------------------------------------------"); UE_LOGF(LogIas, Log, "Testing Hostgroup '%ls':", *HostGroup.GetName().ToString()); for (const FAnsiString& Url : HostGroup.GetHostUrls()) { ConnectionTest(Url, HostGroup.GetTestPath(), 0); } })
195 Вызывает UE_CLOGF(bLoggedHostGroup, LogIas, Log, "--------------------------------------------------------------------------------")
```

<a id="sym-1424041"></a>

## UE::IoStore::FOnDemandDebugCommands::RunLatencyTests::__anonfb8074720402

Source/Runtime/Experimental/IoStore/OnDemand/Private/DebugCommands.cpp, строка 178 · function

```
UE::IoStore::FOnDemandDebugCommands::RunLatencyTests::__anonfb8074720402(const FIASHostGroup& HostGroup)
```

Лямбда AST · строки 178–193

```
177 Захват лямбды — [&bLoggedHostGroup]
179 Если (!HostGroup.IsResolved() || HostGroup.GetHostUrls().IsEmpty())
181   Завершает вызов без значения
184 Записывает в bLoggedHostGroup значение true
186 Вызывает UE_LOGF(LogIas, Log, "--------------------------------------------------------------------------------")
187 Вызывает UE_LOGF(LogIas, Log, "Testing Hostgroup '%ls':", *HostGroup.GetName().ToString())
189 Перебор — for (const FAnsiString& Url : HostGroup.GetHostUrls())
191   Вызывает ConnectionTest(Url, HostGroup.GetTestPath(), 0)
```

<a id="sym-1424042"></a>

## UE::IoStore::FOnDemandDebugCommands::RecordReplayStop

Source/Runtime/Experimental/IoStore/OnDemand/Private/DebugCommands.cpp, строка 198 · function

```
void UE::IoStore::FOnDemandDebugCommands::RecordReplayStop()
```

AST · строки 198–216

```
200 Если (FOnDemandContentInstallReplayRecorder* Recorder = FOnDemandContentInstallReplayRecorder::Get())
202   Объявляет — TValueOrError<FOnDemandContentInstallReplay, void> Result = Recorder->StopRecording();
203   Если (Result.HasError())
205     Вызывает UE_LOGF(LogIoStoreOnDemand, Error, "Internal Error occured while recording replay!")
206     Завершает вызов без значения
209   Объявляет — FOnDemandContentInstallReplay Replay = Result.StealValue();
213   Объявляет — int a= 0;
214   Операция — ++a
```

<a id="sym-1424043"></a>

## UE::IoStore::FOnDemandDebugCommands::FOnDemandDebugCommands

Source/Runtime/Experimental/IoStore/OnDemand/Private/DebugCommands.h, строка 22 · prototype

```
UE::IoStore::FOnDemandDebugCommands::FOnDemandDebugCommands()
```

Явное объявление · строки 22–22

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1424044"></a>

## UE::IoStore::FOnDemandDebugCommands::FOnDemandDebugCommands

Source/Runtime/Experimental/IoStore/OnDemand/Private/DebugCommands.h, строка 23 · prototype

```
UE::IoStore::FOnDemandDebugCommands::FOnDemandDebugCommands(FOnDemandIoStore * OnDemandIoStore)
```

[Разбор связанной реализации](symbols-1425.md#sym-1424032)

<a id="sym-1424045"></a>

## UE::IoStore::FOnDemandDebugCommands::~FOnDemandDebugCommands

Source/Runtime/Experimental/IoStore/OnDemand/Private/DebugCommands.h, строка 24 · prototype

```
UE::IoStore::FOnDemandDebugCommands::~FOnDemandDebugCommands()
```

[Разбор связанной реализации](symbols-1425.md#sym-1424033)

<a id="sym-1424046"></a>

## UE::IoStore::FOnDemandDebugCommands::BindConsoleCommands

Source/Runtime/Experimental/IoStore/OnDemand/Private/DebugCommands.h, строка 28 · prototype

```
void UE::IoStore::FOnDemandDebugCommands::BindConsoleCommands()
```

[Разбор связанной реализации](symbols-1425.md#sym-1424034)

<a id="sym-1424047"></a>

## UE::IoStore::FOnDemandDebugCommands::UnbindConsoleCommands

Source/Runtime/Experimental/IoStore/OnDemand/Private/DebugCommands.h, строка 29 · prototype

```
void UE::IoStore::FOnDemandDebugCommands::UnbindConsoleCommands()
```

[Разбор связанной реализации](symbols-1425.md#sym-1424036)

<a id="sym-1424048"></a>

## UE::IoStore::FOnDemandDebugCommands::RunRequestTest

Source/Runtime/Experimental/IoStore/OnDemand/Private/DebugCommands.h, строка 31 · prototype

```
void UE::IoStore::FOnDemandDebugCommands::RunRequestTest(const TArray<FString> & Args) const
```

[Разбор связанной реализации](symbols-1425.md#sym-1424037)

<a id="sym-1424049"></a>

## UE::IoStore::FOnDemandDebugCommands::RunLatencyTests

Source/Runtime/Experimental/IoStore/OnDemand/Private/DebugCommands.h, строка 32 · prototype

```
void UE::IoStore::FOnDemandDebugCommands::RunLatencyTests() const
```

[Разбор связанной реализации](symbols-1425.md#sym-1424040)

<a id="sym-1424050"></a>

## UE::IoStore::FOnDemandDebugCommands::RecordReplayStop

Source/Runtime/Experimental/IoStore/OnDemand/Private/DebugCommands.h, строка 34 · prototype

```
void UE::IoStore::FOnDemandDebugCommands::RecordReplayStop()
```

[Разбор связанной реализации](symbols-1425.md#sym-1424042)

<a id="sym-1424051"></a>

## UE::IoStore::FDiskCacheGovernor::FDiskCacheGovernor

Source/Runtime/Experimental/IoStore/OnDemand/Private/DiskCacheGovernor.cpp, строка 20 · function

```
UE::IoStore::FDiskCacheGovernor::FDiskCacheGovernor()
```

AST · строки 20–24

```
22 Объявляет — FConfig Cfg;
23 Вызывает ConfigureStreamingCache(Cfg)
```

<a id="sym-1424052"></a>

## UE::IoStore::FDiskCacheGovernor::ConfigureStreamingCache

Source/Runtime/Experimental/IoStore/OnDemand/Private/DiskCacheGovernor.cpp, строка 27 · function

```
void UE::IoStore::FDiskCacheGovernor::ConfigureStreamingCache(const FDiskCacheGovernor::FConfig & Config)
```

Передаёт управление Configure с аргументами StreamingCacheState, Config. Сам вызов записан как отдельная инструкция.

AST · строки 27–30

```
29 Вызывает Configure(StreamingCacheState, Config)
```

<a id="sym-1424053"></a>

## UE::IoStore::FDiskCacheGovernor::TryBeginWriteToStreamingCache

Source/Runtime/Experimental/IoStore/OnDemand/Private/DiskCacheGovernor.cpp, строка 33 · function

```
int32 UE::IoStore::FDiskCacheGovernor::TryBeginWriteToStreamingCache(uint32 DemandPercent)
```

Возвращает результат TryBeginWrite с аргументами StreamingCacheState, DemandPercent. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 33–36

```
35 Возвращает TryBeginWrite(StreamingCacheState, DemandPercent)
```

<a id="sym-1424054"></a>

## UE::IoStore::FDiskCacheGovernor::EndWriteToStreamingCache

Source/Runtime/Experimental/IoStore/OnDemand/Private/DiskCacheGovernor.cpp, строка 39 · function

```
int32 UE::IoStore::FDiskCacheGovernor::EndWriteToStreamingCache(uint32 UnusedAllowance)
```

Возвращает результат EndWrite с аргументами StreamingCacheState, UnusedAllowance. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 39–42

```
41 Возвращает EndWrite(StreamingCacheState, UnusedAllowance)
```

<a id="sym-1424055"></a>

## UE::IoStore::FDiskCacheGovernor::Configure

Source/Runtime/Experimental/IoStore/OnDemand/Private/DiskCacheGovernor.cpp, строка 45 · function

```
void UE::IoStore::FDiskCacheGovernor::Configure(FDiskCacheGovernor::FCacheState & CacheState,const FDiskCacheGovernor::FConfig & Config)
```

AST с фрагментами · строки 45–82

```
47 Объявляет — const int64 CycleFreq = int64(1.0 / FPlatformTime::GetSecondsPerCycle64());
48 Объявляет — const FAllowance& Allowance = Config.Allowance;
49 Записывает в CacheState.Demand значение Config.Demand
51 Операция — ON_SCOPE_EXIT { UE_LOGF(LogIoStoreOnDemand, Log, "Streaming cache write limits, BytesPerPeriod=%u, OpsPerPeriod=%u, Period=%us, Factor=%.2f, BytesPerOp=%u, OpInterval=%ums, MaxOps=%u", Allowance.Bytes, Allowance.Ops, Allowance.Seconds, GIasCacheSuspendTimeoutFactor, CacheState.OpAllowance, uint32(FPlatformTime::ToMilliseconds64(CacheState.OpInterval)), CacheState.MaxOpCount); }
58 Если (Config.CommitBufferSize == 0)
60   Записывает в CacheState.OpAllowance значение Allowance.Bytes / Allowance.Ops
61   Записывает в CacheState.OpInterval значение (CycleFreq * Allowance.Seconds) / Allowance.Ops
62   Записывает в CacheState.MaxOpCount значение 4
63   Завершает вызов без значения
67 Если (uint32 CommitWidth = Config.CommitBufferSize * Allowance.Ops; CommitWidth < Allowance.Bytes)
69   Записывает в CacheState.OpAllowance значение Config.CommitBufferSize
70   Записывает в CacheState.OpInterval значение (Allowance.Seconds * CycleFreq * 3) / Allowance.Ops
71   Записывает в CacheState.MaxOpCount значение 1
72   Завершает вызов без значения
76 Объявляет — const int32 BlockCount = FMath::Max<int32>(1, Allowance.Bytes / Config.CommitBufferSize);
77 Объявляет — const int32 CommitOpCost = BlockCount * 3;
78 Записывает в CacheState.MaxOpCount значение (Allowance.Ops - CommitOpCost) / BlockCount
79 Записывает в CacheState.OpAllowance значение Config.CommitBufferSize / CacheState.MaxOpCount
80 Записывает в CacheState.OpInterval значение (Allowance.Seconds * CycleFreq) / (BlockCount * (CacheState.MaxOpCount - 1))
81 Записывает в CacheState.State значение FCacheState::EState::Waiting
```

<a id="sym-1424056"></a>

## UE::IoStore::FDiskCacheGovernor::TryBeginWrite

Source/Runtime/Experimental/IoStore/OnDemand/Private/DiskCacheGovernor.cpp, строка 85 · function

```
int32 UE::IoStore::FDiskCacheGovernor::TryBeginWrite(FDiskCacheGovernor::FCacheState & CacheState,uint32 DemandPercent,int64 Cycles)
```

AST · строки 85–112

```
87 Объявляет — int64 Interval = CacheState.OpInterval;
88 Обновляет Interval операцией >>= с int32(DemandPercent >= CacheState.Demand.Boost)
89 Обновляет Interval операцией >>= с int32(DemandPercent >= CacheState.Demand.SuperBoost)
90 Обновляет Interval операцией <<= с int32(DemandPercent <= CacheState.Demand.Threshold)
92 Объявляет — const int64 Delta = Cycles - CacheState.PrevCycles;
93 Объявляет — bool bNotYet = (Delta < Interval);
96 Объявляет — int64 Remainder = Delta;
97 Записывает в Interval значение GetMaxWaitCycles(CacheState)
98 Цикл — for (; Remainder > Interval; Remainder -= Interval)
98   Операция — ;
100 Если (bNotYet)
104   Возвращает int32(Remainder - Interval)
108 Записывает в CacheState.PrevCycles значение Cycles - Remainder
109 Операция — CacheState.OpCount++
111 Возвращает CacheState.OpAllowance + CacheState.RunOff
```

<a id="sym-1424057"></a>

## UE::IoStore::FDiskCacheGovernor::TryBeginWrite

Source/Runtime/Experimental/IoStore/OnDemand/Private/DiskCacheGovernor.cpp, строка 115 · function

```
int32 UE::IoStore::FDiskCacheGovernor::TryBeginWrite(FDiskCacheGovernor::FCacheState & CacheState,uint32 DemandPercent)
```

AST · строки 115–158

```
120 Если (CacheState.State == FCacheState::EState::Rolling)
122   Объявляет — const int64 Cycles = FPlatformTime::Cycles64();
123   Возвращает TryBeginWrite(CacheState, DemandPercent, Cycles)
127 Если (int64 CyclesSuspended = CacheState.CyclesSuspended.load(std::memory_order_relaxed); CyclesSuspended > 0)
129   Объявляет — const int64 Cycles = FPlatformTime::Cycles64();
130   Объявляет — const int64 Delta = Cycles - CacheState.PrevCycles;
131   Объявляет — const int64 Remainder = CyclesSuspended - Delta;
132   Объявляет — const int64 Consumed = Remainder >= 0 ? Delta : CyclesSuspended;
133   Записывает в CacheState.PrevCycles значение Cycles
135   Вызывает check(Consumed >= 0)
136   Вызывает CacheState.CyclesSuspended.fetch_sub(Consumed)
137   Вызывает FOnDemandIoBackendStats::Get()->OnCacheSuspended( FPlatformTime::ToSeconds64(CacheState.CyclesSuspended.load(std::memory_order_relaxed)))
140   Если (Remainder > 0)
142     Возвращает 0 - FMath::Min(int32(Remainder), GetMaxWaitCycles(CacheState))
147 Если (DemandPercent < CacheState.Demand.Threshold)
149   Возвращает 0 - GetMaxWaitCycles(CacheState)
152 Записывает в CacheState.State значение FCacheState::EState::Rolling
153 Записывает в CacheState.PrevCycles значение FPlatformTime::Cycles64()
154 Записывает в CacheState.OpCount значение 1
155 Записывает в CacheState.RunOff значение 0
157 Возвращает CacheState.OpAllowance
```

<a id="sym-1424058"></a>

## UE::IoStore::FDiskCacheGovernor::EndWrite

Source/Runtime/Experimental/IoStore/OnDemand/Private/DiskCacheGovernor.cpp, строка 161 · function

```
int32 UE::IoStore::FDiskCacheGovernor::EndWrite(FDiskCacheGovernor::FCacheState & CacheState,uint32 UnusedAllowance)
```

AST · строки 161–173

```
163 Записывает в CacheState.RunOff значение UnusedAllowance
166 Если (CacheState.OpCount >= CacheState.MaxOpCount || CacheState.CyclesSuspended.load(std::memory_order_relaxed) > 0)
168   Записывает в CacheState.State значение FCacheState::EState::Waiting
169   Возвращает 0 - GetMaxWaitCycles(CacheState)
172 Возвращает GetMaxWaitCycles(CacheState)
```

<a id="sym-1424059"></a>

## UE::IoStore::FDiskCacheGovernor::GetMaxWaitCycles

Source/Runtime/Experimental/IoStore/OnDemand/Private/DiskCacheGovernor.cpp, строка 176 · function

```
int32 UE::IoStore::FDiskCacheGovernor::GetMaxWaitCycles(FDiskCacheGovernor::FCacheState & CacheState)
```

Возвращает результат int32 с аргументами CacheState.OpInterval >> 2. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 176–180

```
179 Возвращает int32(CacheState.OpInterval >> 2)
```

<a id="sym-1424060"></a>

## UE::IoStore::FDiskCacheGovernor::OnInstallCacheFlushed

Source/Runtime/Experimental/IoStore/OnDemand/Private/DiskCacheGovernor.cpp, строка 183 · function

```
void UE::IoStore::FDiskCacheGovernor::OnInstallCacheFlushed(uint64 ByteCount,uint32 OpCount_Unused)
```

AST · строки 183–199

```
185 Объявляет — const double Factor = FMath::Max(0.0, FMath::Min(1.0, double(GIasCacheSuspendTimeoutFactor)));
186 Если (ByteCount == 0 || Factor <= 0.0 || StreamingCacheState.OpAllowance == 0)
188   Завершает вызов без значения
192 Объявляет — const double Ops = double(ByteCount) / double(StreamingCacheState.OpAllowance);
193 Объявляет — const double CyclesPerOp = double(StreamingCacheState.OpInterval);
195 Если (int64 Cycles = int64(Ops * CyclesPerOp * Factor); Cycles > 0)
197   Вызывает StreamingCacheState.CyclesSuspended.fetch_add(Cycles)
```

<a id="sym-1424061"></a>

## UE::IoStore::FDiskCacheGovernor::FDiskCacheGovernor

Source/Runtime/Experimental/IoStore/OnDemand/Private/DiskCacheGovernor.h, строка 36 · prototype

```
UE::IoStore::FDiskCacheGovernor::FDiskCacheGovernor()
```

[Разбор связанной реализации](symbols-1425.md#sym-1424051)

<a id="sym-1424062"></a>

## UE::IoStore::FDiskCacheGovernor::UE_NONCOPYABLE

Source/Runtime/Experimental/IoStore/OnDemand/Private/DiskCacheGovernor.h, строка 37 · prototype

```
UE::IoStore::FDiskCacheGovernor::UE_NONCOPYABLE(FDiskCacheGovernor)
```

[Одноимённые определения макроса](macros.md#macro-1969)

<a id="sym-1424063"></a>

## UE::IoStore::FDiskCacheGovernor::ConfigureStreamingCache

Source/Runtime/Experimental/IoStore/OnDemand/Private/DiskCacheGovernor.h, строка 39 · prototype

```
void UE::IoStore::FDiskCacheGovernor::ConfigureStreamingCache(const FConfig & Config)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 23](symbols-1425.md#sym-1424051)

<a id="sym-1424064"></a>

## UE::IoStore::FDiskCacheGovernor::TryBeginWriteToStreamingCache

Source/Runtime/Experimental/IoStore/OnDemand/Private/DiskCacheGovernor.h, строка 40 · prototype

```
int32 UE::IoStore::FDiskCacheGovernor::TryBeginWriteToStreamingCache(uint32 DemandPercent)
```

[Разбор связанной реализации](symbols-1425.md#sym-1424053)

<a id="sym-1424065"></a>

## UE::IoStore::FDiskCacheGovernor::EndWriteToStreamingCache

Source/Runtime/Experimental/IoStore/OnDemand/Private/DiskCacheGovernor.h, строка 41 · prototype

```
int32 UE::IoStore::FDiskCacheGovernor::EndWriteToStreamingCache(uint32 UnusedAllowance)
```

[Разбор связанной реализации](symbols-1425.md#sym-1424054)

<a id="sym-1424066"></a>

## UE::IoStore::FDiskCacheGovernor::OnInstallCacheFlushed

Source/Runtime/Experimental/IoStore/OnDemand/Private/DiskCacheGovernor.h, строка 42 · prototype

```
void UE::IoStore::FDiskCacheGovernor::OnInstallCacheFlushed(uint64 ByteCount,uint32 OpCount)
```

[Разбор связанной реализации](symbols-1425.md#sym-1424060)

<a id="sym-1424067"></a>

## UE::IoStore::FDiskCacheGovernor::Configure

Source/Runtime/Experimental/IoStore/OnDemand/Private/DiskCacheGovernor.h, строка 47 · prototype

```
void UE::IoStore::FDiskCacheGovernor::Configure(FCacheState & CacheState,const FConfig & Config)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 29](symbols-1425.md#sym-1424052)

<a id="sym-1424068"></a>

## UE::IoStore::FDiskCacheGovernor::TryBeginWrite

Source/Runtime/Experimental/IoStore/OnDemand/Private/DiskCacheGovernor.h, строка 48 · prototype

```
int32 UE::IoStore::FDiskCacheGovernor::TryBeginWrite(FCacheState & CacheState,uint32 DemandPercent,int64 Cycles)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 35](symbols-1425.md#sym-1424053)

<a id="sym-1424069"></a>

## UE::IoStore::FDiskCacheGovernor::TryBeginWrite

Source/Runtime/Experimental/IoStore/OnDemand/Private/DiskCacheGovernor.h, строка 49 · prototype

```
int32 UE::IoStore::FDiskCacheGovernor::TryBeginWrite(FCacheState & CacheState,uint32 DemandPercent)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 35](symbols-1425.md#sym-1424053)

<a id="sym-1424070"></a>

## UE::IoStore::FDiskCacheGovernor::EndWrite

Source/Runtime/Experimental/IoStore/OnDemand/Private/DiskCacheGovernor.h, строка 50 · prototype

```
int32 UE::IoStore::FDiskCacheGovernor::EndWrite(struct FCacheState & CacheState,uint32 UnusedAllowance)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 41](symbols-1425.md#sym-1424054)

<a id="sym-1424071"></a>

## UE::IoStore::FDiskCacheGovernor::GetMaxWaitCycles

Source/Runtime/Experimental/IoStore/OnDemand/Private/DiskCacheGovernor.h, строка 51 · prototype

```
int32 UE::IoStore::FDiskCacheGovernor::GetMaxWaitCycles(FCacheState & CacheState)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 172](symbols-1425.md#sym-1424058)

<a id="sym-1424072"></a>

## UE::IoStore::IIasCache::~IIasCache

Source/Runtime/Experimental/IoStore/OnDemand/Private/IasCache.h, строка 24 · prototype

```
UE::IoStore::IIasCache::~IIasCache()
```

Явное объявление · строки 24–24

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1424073"></a>

## UE::IoStore::IIasCache::Abandon

Source/Runtime/Experimental/IoStore/OnDemand/Private/IasCache.h, строка 29 · prototype

```
void UE::IoStore::IIasCache::Abandon()
```

Явное объявление · строки 29–29

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1424074"></a>

## UE::IoStore::IIasCache::Drop

Source/Runtime/Experimental/IoStore/OnDemand/Private/IasCache.h, строка 32 · prototype

```
void UE::IoStore::IIasCache::Drop()
```

Явное объявление · строки 32–32

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1424075"></a>

## UE::IoStore::IIasCache::ContainsChunk

Source/Runtime/Experimental/IoStore/OnDemand/Private/IasCache.h, строка 35 · prototype

```
bool UE::IoStore::IIasCache::ContainsChunk(const FIoHash & Key) const
```

Явное объявление · строки 35–35

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1424076"></a>

## UE::IoStore::IIasCache::Get

Source/Runtime/Experimental/IoStore/OnDemand/Private/IasCache.h, строка 40 · prototype

```
EIoErrorCode UE::IoStore::IIasCache::Get(const FIoHash & Key,FIoBuffer & OutData)
```

Явное объявление · строки 40–40

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1424077"></a>

## UE::IoStore::IIasCache::Materialize

Source/Runtime/Experimental/IoStore/OnDemand/Private/IasCache.h, строка 46 · prototype

```
void UE::IoStore::IIasCache::Materialize(const FIoHash & Key,FIoBuffer & Dest,EIoErrorCode & Status,UE::Tasks::FTaskEvent DoneEvent)
```

Явное объявление · строки 46–46

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1424078"></a>

## UE::IoStore::IIasCache::Cancel

Source/Runtime/Experimental/IoStore/OnDemand/Private/IasCache.h, строка 51 · prototype

```
void UE::IoStore::IIasCache::Cancel(FIoBuffer & GivenDest)
```

Явное объявление · строки 51–51

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1424079"></a>

## UE::IoStore::IIasCache::Put

Source/Runtime/Experimental/IoStore/OnDemand/Private/IasCache.h, строка 54 · prototype

```
FIoStatus UE::IoStore::IIasCache::Put(const FIoHash & Key,FIoBuffer & Data)
```

Явное объявление · строки 54–54

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1424080"></a>

## UE::IoStore::IIasCache::Evict

Source/Runtime/Experimental/IoStore/OnDemand/Private/IasCache.h, строка 57 · prototype

```
FIoStatus UE::IoStore::IIasCache::Evict(const FIoHash & Key)
```

Явное объявление · строки 57–57

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1424081"></a>

## UE::IoStore::IIasCache::UpdateMagicValue

Source/Runtime/Experimental/IoStore/OnDemand/Private/IasCache.h, строка 60 · prototype

```
void UE::IoStore::IIasCache::UpdateMagicValue(uint32 MagicValue)
```

Явное объявление · строки 60–60

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1424082"></a>

## UE::IoStore::MakeIasCache

Source/Runtime/Experimental/IoStore/OnDemand/Private/IasCache.h, строка 89 · prototype

```
TUniquePtr<IIasCache> UE::IoStore::MakeIasCache(const TCHAR * RootDir,const FIasCacheConfig & Config,class FDiskCacheGovernor & Governor)
```

[Разбор связанной реализации](symbols-1425.md#sym-1424372)

<a id="sym-1424083"></a>

## UE::IoStore::FBitWindow::FBitWindow

Source/Runtime/Experimental/IoStore/OnDemand/Private/IasHostGroup.cpp, строка 33 · function

```
UE::IoStore::FBitWindow::FBitWindow()
```

Передаёт управление Init с аргументами GIasHttpErrorSampleCount. Сам вызов записан как отдельная инструкция.

AST · строки 33–36

```
35 Вызывает Init(GIasHttpErrorSampleCount)
```

<a id="sym-1424084"></a>

## UE::IoStore::FBitWindow::~FBitWindow

Source/Runtime/Experimental/IoStore/OnDemand/Private/IasHostGroup.cpp, строка 38 · prototype

```
UE::IoStore::FBitWindow::~FBitWindow()
```

Явное объявление · строки 38–38

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1424085"></a>

## UE::IoStore::FBitWindow::Reset

Source/Runtime/Experimental/IoStore/OnDemand/Private/IasHostGroup.cpp, строка 40 · function

```
void UE::IoStore::FBitWindow::Reset()
```

AST · строки 40–43

```
42 Вызывает Init(Bits.Num())
```

<a id="sym-1424086"></a>

## UE::IoStore::FBitWindow::Add

Source/Runtime/Experimental/IoStore/OnDemand/Private/IasHostGroup.cpp, строка 45 · function

```
void UE::IoStore::FBitWindow::Add(bool bValue)
```

AST · строки 45–52

```
47 Если (!Bits.IsEmpty())
49   Объявляет — const uint32 Idx = Counter++ & Mask;
50   Записывает в Bits[Idx] значение bValue
```

<a id="sym-1424087"></a>

## UE::IoStore::FBitWindow::AvgSetBits

Source/Runtime/Experimental/IoStore/OnDemand/Private/IasHostGroup.cpp, строка 54 · function

```
float UE::IoStore::FBitWindow::AvgSetBits() const
```

AST · строки 54–62

```
56 Если (Bits.IsEmpty())
58   Возвращает 0.0f
61 Возвращает float(Bits.CountSetBits()) / float(Bits.Num())
```

<a id="sym-1424088"></a>

## UE::IoStore::FBitWindow::Init

Source/Runtime/Experimental/IoStore/OnDemand/Private/IasHostGroup.cpp, строка 66 · function

```
void UE::IoStore::FBitWindow::Init(uint32 Count)
```

AST · строки 66–75

```
68 Если (Count > 0)
70   Записывает в Count значение FMath::RoundUpToPowerOfTwo(Count)
71   Вызывает Bits.Init(false, Count)
72   Записывает в Counter значение 0
73   Записывает в Mask значение Count - 1
```

<a id="sym-1424089"></a>

## UE::IoStore::FIASHostGroup::FImpl::FImpl

Source/Runtime/Experimental/IoStore/OnDemand/Private/IasHostGroup.cpp, строка 84 · prototype

```
UE::IoStore::FIASHostGroup::FImpl::FImpl()
```

Явное объявление · строки 84–84

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1424090"></a>

## UE::IoStore::FIASHostGroup::FImpl::FImpl

Source/Runtime/Experimental/IoStore/OnDemand/Private/IasHostGroup.cpp, строка 85 · function

```
UE::IoStore::FIASHostGroup::FImpl::FImpl(FName InName,FAnsiStringView InTestPath)
```

AST · строки 85–89

```
86 Инициализирует — : TestPath(InTestPath) , Name(InName)
88 Пустое тело функции.
```

<a id="sym-1424091"></a>

## UE::IoStore::FIASHostGroup::FImpl::FImpl

Source/Runtime/Experimental/IoStore/OnDemand/Private/IasHostGroup.cpp, строка 90 · function

```
UE::IoStore::FIASHostGroup::FImpl::FImpl(FName InName,FOnDemandHostGroup & InHostGroup)
```

AST · строки 90–94

```
91 Инициализирует — : HostGroup(InHostGroup) , Name(InName)
93 Пустое тело функции.
```

<a id="sym-1424092"></a>

## UE::IoStore::FIASHostGroup::FImpl::~FImpl

Source/Runtime/Experimental/IoStore/OnDemand/Private/IasHostGroup.cpp, строка 95 · prototype

```
UE::IoStore::FIASHostGroup::FImpl::~FImpl()
```

Явное объявление · строки 95–95

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1424093"></a>

## UE::IoStore::FIASHostGroup::FImpl::Reset

Source/Runtime/Experimental/IoStore/OnDemand/Private/IasHostGroup.cpp, строка 97 · function

```
void UE::IoStore::FIASHostGroup::FImpl::Reset(FOnDemandHostGroup && InHostGroup)
```

AST · строки 97–102

```
99 Записывает в HostGroup значение MoveTemp(InHostGroup)
100 Вызывает HttpErrorHistory.Reset()
101 Записывает в bHttpEnabled значение true
```

<a id="sym-1424094"></a>

## UE::IoStore::FIASHostGroup::Create

Source/Runtime/Experimental/IoStore/OnDemand/Private/IasHostGroup.cpp, строка 111 · function

```
TIoStatusOr<FIASHostGroup> UE::IoStore::FIASHostGroup::Create(FName Name,TConstArrayView<FAnsiString> HostUrls)
```

AST · строки 111–124

```
113 Объявляет — TIoStatusOr<FOnDemandHostGroup> Result = FOnDemandHostGroup::Create(HostUrls);
115 Если (!Result.IsOk())
117   Возвращает Result.Status()
120 Объявляет — FIASHostGroup HostGroup(Name, Result.ConsumeValueOrDie());
121 Вызывает HostGroup.Impl->HttpErrorHistory.Reset()
123 Возвращает HostGroup
```

<a id="sym-1424095"></a>

## UE::IoStore::FIASHostGroup::Create

Source/Runtime/Experimental/IoStore/OnDemand/Private/IasHostGroup.cpp, строка 126 · function

```
TIoStatusOr<FIASHostGroup> UE::IoStore::FIASHostGroup::Create(FName Name,TConstArrayView<FString> HostUrls)
```

AST · строки 126–139

```
128 Объявляет — TIoStatusOr<FOnDemandHostGroup> Result = FOnDemandHostGroup::Create(HostUrls);
130 Если (!Result.IsOk())
132   Возвращает Result.Status()
135 Объявляет — FIASHostGroup HostGroup(Name, Result.ConsumeValueOrDie());
136 Вызывает HostGroup.Impl->HttpErrorHistory.Reset()
138 Возвращает HostGroup
```

<a id="sym-1424096"></a>

## UE::IoStore::FIASHostGroup::FIASHostGroup

Source/Runtime/Experimental/IoStore/OnDemand/Private/IasHostGroup.cpp, строка 141 · function

```
UE::IoStore::FIASHostGroup::FIASHostGroup()
```

AST · строки 141–144

```
142 Инициализирует — : Impl(MakeShared<FImpl>())
143 Пустое тело функции.
```

<a id="sym-1424097"></a>

## UE::IoStore::FIASHostGroup::FIASHostGroup

Source/Runtime/Experimental/IoStore/OnDemand/Private/IasHostGroup.cpp, строка 146 · function

```
UE::IoStore::FIASHostGroup::FIASHostGroup(FName Name,FAnsiStringView TestPath)
```

AST · строки 146–149

```
147 Инициализирует — : Impl(MakeShared<FImpl>(Name, TestPath))
148 Пустое тело функции.
```

<a id="sym-1424098"></a>

## UE::IoStore::FIASHostGroup::FIASHostGroup

Source/Runtime/Experimental/IoStore/OnDemand/Private/IasHostGroup.cpp, строка 151 · function

```
UE::IoStore::FIASHostGroup::FIASHostGroup(FName Name,FOnDemandHostGroup && HostGroup)
```

AST · строки 151–154

```
152 Инициализирует — : Impl(MakeShared<FImpl>(Name, HostGroup))
153 Пустое тело функции.
```

<a id="sym-1424099"></a>

## UE::IoStore::FIASHostGroup::FIASHostGroup

Source/Runtime/Experimental/IoStore/OnDemand/Private/IasHostGroup.cpp, строка 156 · function

```
UE::IoStore::FIASHostGroup::FIASHostGroup(FIASHostGroup::FSharedImpl && InImpl)
```

AST · строки 156–159

```
157 Инициализирует — : Impl(MoveTemp(InImpl))
158 Пустое тело функции.
```

<a id="sym-1424100"></a>

## UE::IoStore::FIASHostGroup::GetName

Source/Runtime/Experimental/IoStore/OnDemand/Private/IasHostGroup.cpp, строка 161 · function

```
FName UE::IoStore::FIASHostGroup::GetName() const
```

AST · строки 161–164

```
163 Возвращает Impl->Name
```

<a id="sym-1424101"></a>

## UE::IoStore::FIASHostGroup::GetTestPath

Source/Runtime/Experimental/IoStore/OnDemand/Private/IasHostGroup.cpp, строка 166 · function

```
const FAnsiString & UE::IoStore::FIASHostGroup::GetTestPath() const
```

Границы Ctags · строки 166–169

```
168 Возвращает Impl->TestPath
```

<a id="sym-1424102"></a>

## UE::IoStore::FIASHostGroup::IsResolved

Source/Runtime/Experimental/IoStore/OnDemand/Private/IasHostGroup.cpp, строка 171 · function

```
bool UE::IoStore::FIASHostGroup::IsResolved() const
```

AST · строки 171–174

```
173 Возвращает !Impl->HostGroup.IsEmpty()
```

<a id="sym-1424103"></a>

## UE::IoStore::FIASHostGroup::IsConnected

Source/Runtime/Experimental/IoStore/OnDemand/Private/IasHostGroup.cpp, строка 176 · function

```
bool UE::IoStore::FIASHostGroup::IsConnected() const
```

AST · строки 176–179

```
178 Возвращает Impl->HostGroup.PrimaryHostIndex() != INDEX_NONE
```

<a id="sym-1424104"></a>

## UE::IoStore::FIASHostGroup::Resolve

Source/Runtime/Experimental/IoStore/OnDemand/Private/IasHostGroup.cpp, строка 181 · function

```
FIoStatus UE::IoStore::FIASHostGroup::Resolve(TConstArrayView<FAnsiString> HostUrls)
```

AST · строки 181–198

```
183 Если (IsResolved())
185   Возвращает FIoStatus(EIoErrorCode::InvalidCode, TEXT("Host group is already resolved"))
188 Объявляет — TIoStatusOr<FOnDemandHostGroup> Result = FOnDemandHostGroup::Create(HostUrls);
190 Если (!Result.IsOk())
192   Возвращает Result.Status()
195 Вызывает Impl->Reset(Result.ConsumeValueOrDie())
197 Возвращает FIoStatus(EIoErrorCode::Ok)
```

<a id="sym-1424105"></a>

## UE::IoStore::FIASHostGroup::Resolve

Source/Runtime/Experimental/IoStore/OnDemand/Private/IasHostGroup.cpp, строка 200 · function

```
FIoStatus UE::IoStore::FIASHostGroup::Resolve(TConstArrayView<FString> HostUrls)
```

AST · строки 200–217

```
202 Если (IsResolved())
204   Возвращает FIoStatus(EIoErrorCode::InvalidCode, TEXT("Host group is already resolved"))
207 Объявляет — TIoStatusOr<FOnDemandHostGroup> Result = FOnDemandHostGroup::Create(HostUrls);
209 Если (!Result.IsOk())
211   Возвращает Result.Status()
214 Вызывает Impl->Reset(Result.ConsumeValueOrDie())
216 Возвращает FIoStatus(EIoErrorCode::Ok)
```

<a id="sym-1424106"></a>

## UE::IoStore::FIASHostGroup::Connect

Source/Runtime/Experimental/IoStore/OnDemand/Private/IasHostGroup.cpp, строка 220 · function

```
void UE::IoStore::FIASHostGroup::Connect(int32 HostIndex)
```

AST · строки 220–226

```
222 Записывает в Impl->bHttpEnabled значение true
223 Вызывает Impl->HttpErrorHistory.Reset()
225 Вызывает SetPrimaryHost(HostIndex)
```

<a id="sym-1424107"></a>

## UE::IoStore::FIASHostGroup::Disconnect

Source/Runtime/Experimental/IoStore/OnDemand/Private/IasHostGroup.cpp, строка 228 · function

```
bool UE::IoStore::FIASHostGroup::Disconnect()
```

AST · строки 228–245

```
231 Если (Impl->TestPath.IsEmpty())
233   Вызывает Impl->HttpErrorHistory.Reset()
234   Возвращает false
237 Записывает в Impl->bHttpEnabled значение false
238 Вызывает Impl->HttpErrorHistory.Reset()
240 Вызывает SetPrimaryHost(INDEX_NONE)
242 Вызывает FHostGroupManager::Get().OnHostGroupDisconncted().Broadcast()
244 Возвращает true
```

<a id="sym-1424108"></a>

## UE::IoStore::FIASHostGroup::AttemptReconnection

Source/Runtime/Experimental/IoStore/OnDemand/Private/IasHostGroup.cpp, строка 247 · function

```
FIASHostGroup::EReconnectionResult UE::IoStore::FIASHostGroup::AttemptReconnection(bool bForce,uint32 TimeoutMs,std::atomic_bool & CancellationToken)
```

AST · строки 247–286

```
249 Если (!IsConnected() || bForce)
251   Если (Impl->TestPath.IsEmpty())
253     Вызывает Connect(0)
254     Возвращает EReconnectionResult::Reconnected
257   Вызывает UE_LOGFMT(LogIas, Log, "[{HostName}] Trying to reconnect to any available endpoint...", GetName())
259   Если (const int32 Idx = ConnectionTest(GetHostUrls(), Impl->TestPath, TimeoutMs, CancellationToken); Idx != INDEX_NONE)
261     Вызывает Connect(Idx)
263     Вызывает UE_LOGFMT(LogIas, Log, "[{HostName}] Successfully reconnected to '{Url}'", GetName(), GetPrimaryHostUrl())
264     Возвращает EReconnectionResult::Reconnected
266   Иначе
268     Возвращает EReconnectionResult::FailedToConnect
271 Иначе
271   Если (GetPrimaryHostIndex() != 0)
273     Вызывает UE_LOGFMT(LogIas, Log, "[{HostName}] Trying to reconnect to primary endpoint...", GetName())
274     Если (const int32 Idx = ConnectionTest(GetHostUrls().Left(1), Impl->TestPath, TimeoutMs, CancellationToken); Idx != INDEX_NONE)
276       Вызывает SetPrimaryHost(Idx)
277       Вызывает UE_LOGFMT(LogIas, Log, "[{HostName}] Reconnected to primary host '{Url}'", GetName(), GetPrimaryHostUrl())
279     Иначе
281       Вызывает UE_LOGFMT(LogIas, Log, "[{HostName}] Failed to reconnect to primary host, connection remains '{Url}'", GetName(), GetPrimaryHostUrl())
285 Возвращает EReconnectionResult::AlreadyConnected
```

<a id="sym-1424109"></a>

## UE::IoStore::FIASHostGroup::OnSuccessfulResponse

Source/Runtime/Experimental/IoStore/OnDemand/Private/IasHostGroup.cpp, строка 288 · function

```
void UE::IoStore::FIASHostGroup::OnSuccessfulResponse()
```

Передаёт управление Impl->HttpErrorHistory.Add с аргументами false. Сам вызов записан как отдельная инструкция.

AST · строки 288–291

```
290 Вызывает Impl->HttpErrorHistory.Add(false)
```

<a id="sym-1424110"></a>

## UE::IoStore::FIASHostGroup::OnFailedResponse

Source/Runtime/Experimental/IoStore/OnDemand/Private/IasHostGroup.cpp, строка 293 · function

```
bool UE::IoStore::FIASHostGroup::OnFailedResponse()
```

AST · строки 293–314

```
295 Вызывает Impl->HttpErrorHistory.Add(true)
297 Объявляет — const float Average = Impl->HttpErrorHistory.AvgSetBits();
298 Объявляет — const bool bAboveHighWaterMark = Average > GIasHttpErrorHighWater;
300 Вызывает UE_LOGF(LogIas, Verbose, "[%ls] %.2f%% the last %d HTTP requests failed", *Impl->Name.ToString(), Average * 100.0f, GIasHttpErrorSampleCount)
302 Если (bAboveHighWaterMark && IsConnected())
304   Если (Disconnect())
306     Вызывает UE_LOGF(LogIas, Warning, "[%ls] Host group disabled due to high water mark of %.2f of the last %d requests reached", *Impl->Name.ToString(), GIasHttpErrorHighWater * 100.0f, GIasHttpErrorSampleCount)
309     Возвращает true
313 Возвращает false
```

<a id="sym-1424111"></a>

## UE::IoStore::FIASHostGroup::GetUnderlyingHostGroup

Source/Runtime/Experimental/IoStore/OnDemand/Private/IasHostGroup.cpp, строка 316 · function

```
const FOnDemandHostGroup & UE::IoStore::FIASHostGroup::GetUnderlyingHostGroup() const
```

Границы Ctags · строки 316–319

```
318 Возвращает Impl->HostGroup
```

<a id="sym-1424112"></a>

## UE::IoStore::FIASHostGroup::SetPrimaryHost

Source/Runtime/Experimental/IoStore/OnDemand/Private/IasHostGroup.cpp, строка 321 · function

```
void UE::IoStore::FIASHostGroup::SetPrimaryHost(int32 Index) const
```

Передаёт управление Impl->HostGroup.SetPrimaryHost с аргументами Index. Сам вызов записан как отдельная инструкция.

AST · строки 321–324

```
323 Вызывает Impl->HostGroup.SetPrimaryHost(Index)
```

<a id="sym-1424113"></a>

## UE::IoStore::FIASHostGroup::TrySetTestPath

Source/Runtime/Experimental/IoStore/OnDemand/Private/IasHostGroup.cpp, строка 326 · function

```
void UE::IoStore::FIASHostGroup::TrySetTestPath(FAnsiStringView TestPath)
```

AST · строки 326–332

```
328 Если (Impl->TestPath.IsEmpty())
330   Записывает в Impl->TestPath значение TestPath
```

<a id="sym-1424114"></a>

## UE::IoStore::FIASHostGroup::GetPrimaryHostUrl

Source/Runtime/Experimental/IoStore/OnDemand/Private/IasHostGroup.cpp, строка 334 · function

```
FAnsiStringView UE::IoStore::FIASHostGroup::GetPrimaryHostUrl() const
```

Возвращает результат Impl->HostGroup.PrimaryHost без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 334–337

```
336 Возвращает Impl->HostGroup.PrimaryHost()
```

<a id="sym-1424115"></a>

## UE::IoStore::FIASHostGroup::GetPrimaryHostIndex

Source/Runtime/Experimental/IoStore/OnDemand/Private/IasHostGroup.cpp, строка 339 · function

```
int32 UE::IoStore::FIASHostGroup::GetPrimaryHostIndex() const
```

Возвращает результат Impl->HostGroup.PrimaryHostIndex без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 339–342

```
341 Возвращает Impl->HostGroup.PrimaryHostIndex()
```

<a id="sym-1424116"></a>

## UE::IoStore::FIASHostGroup::GetHostUrls

Source/Runtime/Experimental/IoStore/OnDemand/Private/IasHostGroup.cpp, строка 344 · function

```
TConstArrayView<FAnsiString> UE::IoStore::FIASHostGroup::GetHostUrls() const
```

Возвращает результат Impl->HostGroup.Hosts без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 344–347

```
346 Возвращает Impl->HostGroup.Hosts()
```

<a id="sym-1424117"></a>

## UE::IoStore::FHostGroupManager::Get

Source/Runtime/Experimental/IoStore/OnDemand/Private/IasHostGroup.cpp, строка 349 · function

```
FHostGroupManager & UE::IoStore::FHostGroupManager::Get()
```

Границы Ctags · строки 349–353

```
351 Объявляет — static FHostGroupManager Instance;
352 Возвращает Instance
```

<a id="sym-1424118"></a>

## UE::IoStore::FHostGroupManager::Register

Source/Runtime/Experimental/IoStore/OnDemand/Private/IasHostGroup.cpp, строка 355 · function

```
TIoStatusOr<FIASHostGroup> UE::IoStore::FHostGroupManager::Register(FName Name,FAnsiStringView TestPath)
```

AST · строки 355–365

```
357 Объявляет — FIASHostGroup HostGroup(Name, TestPath);
360 Объявляет — UE::TWriteScopeLock _(Mutex);
361 Вызывает HostGroups.Add(HostGroup)
364 Возвращает MoveTemp(HostGroup)
```

<a id="sym-1424119"></a>

## UE::IoStore::FHostGroupManager::Register

Source/Runtime/Experimental/IoStore/OnDemand/Private/IasHostGroup.cpp, строка 367 · function

```
TIoStatusOr<FIASHostGroup> UE::IoStore::FHostGroupManager::Register(FName Name,TConstArrayView<FAnsiString> HostUrls)
```

AST · строки 367–378

```
369 Объявляет — TIoStatusOr<FIASHostGroup> Result = FIASHostGroup::Create(Name, HostUrls);
371 Если (Result.IsOk())
373   Объявляет — UE::TWriteScopeLock _(Mutex);
374   Вызывает HostGroups.Add(Result.ValueOrDie())
377 Возвращает Result
```

<a id="sym-1424120"></a>

## UE::IoStore::FHostGroupManager::Find

Source/Runtime/Experimental/IoStore/OnDemand/Private/IasHostGroup.cpp, строка 380 · function

```
FIASHostGroup UE::IoStore::FHostGroupManager::Find(FName Name)
```

AST · строки 380–397

```
382 Объявляет — UE::TReadScopeLock _(Mutex);
384 Объявляет — FIASHostGroup* FoundHostGroup = Algo::FindByPredicate(HostGroups, [Name](const FIASHostGroup& HostGroup)->bool { return HostGroup.GetName() == Name; });
389 Если (FoundHostGroup != nullptr)
391   Возвращает *FoundHostGroup
393 Иначе
395   Возвращает FIASHostGroup()
```

<a id="sym-1424121"></a>

## UE::IoStore::FHostGroupManager::Find::__anonf195eb410102

Source/Runtime/Experimental/IoStore/OnDemand/Private/IasHostGroup.cpp, строка 385 · function

```
bool UE::IoStore::FHostGroupManager::Find::__anonf195eb410102(const FIASHostGroup& HostGroup)
```

Лямбда AST · строки 385–387

```
384 Захват лямбды — [Name]
386 Возвращает HostGroup.GetName() == Name
```

<a id="sym-1424122"></a>

## UE::IoStore::FHostGroupManager::TrySetTestPath

Source/Runtime/Experimental/IoStore/OnDemand/Private/IasHostGroup.cpp, строка 399 · function

```
void UE::IoStore::FHostGroupManager::TrySetTestPath(FName Name,FAnsiStringView TestPath)
```

AST · строки 399–412

```
401 Объявляет — UE::TWriteScopeLock _(Mutex);
403 Объявляет — FIASHostGroup* Found = HostGroups.FindByPredicate([Name](const FIASHostGroup& Hg) { return Hg.GetName() == Name; });
408 Если (Found != nullptr)
410   Вызывает Found->TrySetTestPath(TestPath)
```

<a id="sym-1424123"></a>

## UE::IoStore::FHostGroupManager::TrySetTestPath::__anonf195eb410202

Source/Runtime/Experimental/IoStore/OnDemand/Private/IasHostGroup.cpp, строка 404 · function

```
UE::IoStore::FHostGroupManager::TrySetTestPath::__anonf195eb410202(const FIASHostGroup& Hg)
```

Лямбда AST · строки 404–406

```
403 Захват лямбды — [Name]
405 Возвращает Hg.GetName() == Name
```

<a id="sym-1424124"></a>

## UE::IoStore::FHostGroupManager::ResolveInitialConnection

Source/Runtime/Experimental/IoStore/OnDemand/Private/IasHostGroup.cpp, строка 414 · function

```
bool UE::IoStore::FHostGroupManager::ResolveInitialConnection(uint32 TimeoutMs,std::atomic_bool & CancellationToken)
```

AST · строки 414–433

```
416 Объявляет — UE::TReadScopeLock _(Mutex);
417 Если (!HostGroups.IsEmpty())
419   Перебор — for (FIASHostGroup& HostGroup : HostGroups)
421     Если (HostGroup.AttemptReconnection(true, TimeoutMs, CancellationToken) == FIASHostGroup::EReconnectionResult::Reconnected)
423       Вызывает FOnDemandIoBackendStats::Get()->OnHttpConnected()
427   Возвращает true
429 Иначе
431   Возвращает false
```

<a id="sym-1424125"></a>

## UE::IoStore::FHostGroupManager::ForEachHostGroup

Source/Runtime/Experimental/IoStore/OnDemand/Private/IasHostGroup.cpp, строка 435 · function

```
void UE::IoStore::FHostGroupManager::ForEachHostGroup(TFunctionRef<void (const FIASHostGroup &)> Callback) const
```

AST · строки 435–443

```
437 Объявляет — UE::TReadScopeLock _(Mutex);
439 Перебор — for (const FIASHostGroup& Host : HostGroups)
441   Вызывает Callback(Host)
```

<a id="sym-1424126"></a>

## UE::IoStore::FHostGroupManager::Tick

Source/Runtime/Experimental/IoStore/OnDemand/Private/IasHostGroup.cpp, строка 445 · function

```
void UE::IoStore::FHostGroupManager::Tick(uint32 TimeoutMs,std::atomic_bool & CancellationToken)
```

AST · строки 445–458

```
447 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(FHostGroupManager::Tick)
449 Объявляет — UE::TReadScopeLock _(Mutex);
451 Перебор — for (FIASHostGroup& HostGroup : HostGroups)
453   Если (HostGroup.AttemptReconnection(false, TimeoutMs, CancellationToken) == FIASHostGroup::EReconnectionResult::Reconnected)
455     Вызывает FOnDemandIoBackendStats::Get()->OnHttpConnected()
```

<a id="sym-1424127"></a>

## UE::IoStore::FHostGroupManager::DisconnectAll

Source/Runtime/Experimental/IoStore/OnDemand/Private/IasHostGroup.cpp, строка 460 · function

```
void UE::IoStore::FHostGroupManager::DisconnectAll()
```

AST · строки 460–467

```
462 Объявляет — UE::TReadScopeLock _(Mutex);
463 Перебор — for (FIASHostGroup& HostGroup : HostGroups)
465   Вызывает HostGroup.Disconnect()
```

<a id="sym-1424128"></a>

## UE::IoStore::FHostGroupManager::GetNumDisconnctedHosts

Source/Runtime/Experimental/IoStore/OnDemand/Private/IasHostGroup.cpp, строка 469 · function

```
uint32 UE::IoStore::FHostGroupManager::GetNumDisconnctedHosts() const
```

AST · строки 469–480

```
471 Объявляет — uint32 NumDisconnectedHosts = 0;
473 Объявляет — UE::TReadScopeLock _(Mutex);
474 Перебор — for (const FIASHostGroup& HostGroup : HostGroups)
476   Обновляет NumDisconnectedHosts операцией += с HostGroup.IsConnected() == false ? 1 : 0
479 Возвращает NumDisconnectedHosts
```

<a id="sym-1424129"></a>

## UE::IoStore::FIASHostGroup::Create

Source/Runtime/Experimental/IoStore/OnDemand/Private/IasHostGroup.h, строка 22 · prototype

```
TIoStatusOr<FIASHostGroup> UE::IoStore::FIASHostGroup::Create(FName Name,TConstArrayView<FAnsiString> HostUrls)
```

[Разбор связанной реализации](symbols-1425.md#sym-1424094)

<a id="sym-1424130"></a>

## UE::IoStore::FIASHostGroup::Create

Source/Runtime/Experimental/IoStore/OnDemand/Private/IasHostGroup.h, строка 23 · prototype

```
TIoStatusOr<FIASHostGroup> UE::IoStore::FIASHostGroup::Create(FName Name,TConstArrayView<FString> HostUrls)
```

[Разбор связанной реализации](symbols-1425.md#sym-1424095)

<a id="sym-1424131"></a>

## UE::IoStore::FIASHostGroup::FIASHostGroup

Source/Runtime/Experimental/IoStore/OnDemand/Private/IasHostGroup.h, строка 25 · prototype

```
UE::IoStore::FIASHostGroup::FIASHostGroup()
```

[Разбор связанной реализации](symbols-1425.md#sym-1424096)

<a id="sym-1424132"></a>

## UE::IoStore::FIASHostGroup::FIASHostGroup

Source/Runtime/Experimental/IoStore/OnDemand/Private/IasHostGroup.h, строка 26 · prototype

```
UE::IoStore::FIASHostGroup::FIASHostGroup(FName Name,FAnsiStringView TestPath)
```

[Разбор связанной реализации](symbols-1425.md#sym-1424097)

<a id="sym-1424133"></a>

## UE::IoStore::FIASHostGroup::FIASHostGroup

Source/Runtime/Experimental/IoStore/OnDemand/Private/IasHostGroup.h, строка 27 · prototype

```
UE::IoStore::FIASHostGroup::FIASHostGroup(FName Name,FOnDemandHostGroup && HostGroup)
```

[Разбор связанной реализации](symbols-1425.md#sym-1424098)

<a id="sym-1424134"></a>

## UE::IoStore::FIASHostGroup::~FIASHostGroup

Source/Runtime/Experimental/IoStore/OnDemand/Private/IasHostGroup.h, строка 28 · prototype

```
UE::IoStore::FIASHostGroup::~FIASHostGroup()
```

Явное объявление · строки 28–28

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1424135"></a>

## UE::IoStore::FIASHostGroup::GetName

Source/Runtime/Experimental/IoStore/OnDemand/Private/IasHostGroup.h, строка 30 · prototype

```
FName UE::IoStore::FIASHostGroup::GetName() const
```

[Разбор связанной реализации](symbols-1425.md#sym-1424100)

<a id="sym-1424136"></a>

## UE::IoStore::FIASHostGroup::GetTestPath

Source/Runtime/Experimental/IoStore/OnDemand/Private/IasHostGroup.h, строка 31 · prototype

```
const FAnsiString & UE::IoStore::FIASHostGroup::GetTestPath() const
```

[Разбор связанной реализации](symbols-1425.md#sym-1424101)

<a id="sym-1424137"></a>

## UE::IoStore::FIASHostGroup::IsResolved

Source/Runtime/Experimental/IoStore/OnDemand/Private/IasHostGroup.h, строка 33 · prototype

```
bool UE::IoStore::FIASHostGroup::IsResolved() const
```

[Разбор связанной реализации](symbols-1425.md#sym-1424102)

<a id="sym-1424138"></a>

## UE::IoStore::FIASHostGroup::IsConnected

Source/Runtime/Experimental/IoStore/OnDemand/Private/IasHostGroup.h, строка 34 · prototype

```
bool UE::IoStore::FIASHostGroup::IsConnected() const
```

[Разбор связанной реализации](symbols-1425.md#sym-1424103)

<a id="sym-1424139"></a>

## UE::IoStore::FIASHostGroup::Resolve

Source/Runtime/Experimental/IoStore/OnDemand/Private/IasHostGroup.h, строка 36 · prototype

```
FIoStatus UE::IoStore::FIASHostGroup::Resolve(TConstArrayView<FAnsiString> HostUrls)
```

[Разбор связанной реализации](symbols-1425.md#sym-1424104)

<a id="sym-1424140"></a>

## UE::IoStore::FIASHostGroup::Resolve

Source/Runtime/Experimental/IoStore/OnDemand/Private/IasHostGroup.h, строка 37 · prototype

```
FIoStatus UE::IoStore::FIASHostGroup::Resolve(TConstArrayView<FString> HostUrls)
```

[Разбор связанной реализации](symbols-1425.md#sym-1424105)

<a id="sym-1424141"></a>

## UE::IoStore::FIASHostGroup::Connect

Source/Runtime/Experimental/IoStore/OnDemand/Private/IasHostGroup.h, строка 39 · prototype

```
void UE::IoStore::FIASHostGroup::Connect(int32 HostIndex)
```

[Разбор связанной реализации](symbols-1425.md#sym-1424106)

<a id="sym-1424142"></a>

## UE::IoStore::FIASHostGroup::Disconnect

Source/Runtime/Experimental/IoStore/OnDemand/Private/IasHostGroup.h, строка 40 · prototype

```
bool UE::IoStore::FIASHostGroup::Disconnect()
```

[Разбор связанной реализации](symbols-1425.md#sym-1424107)

<a id="sym-1424143"></a>

## UE::IoStore::FIASHostGroup::AttemptReconnection

Source/Runtime/Experimental/IoStore/OnDemand/Private/IasHostGroup.h, строка 49 · prototype

```
EReconnectionResult UE::IoStore::FIASHostGroup::AttemptReconnection(bool bForce,uint32 TimeoutMs,std::atomic_bool & CancellationToken)
```

[Разбор связанной реализации](symbols-1425.md#sym-1424108)

<a id="sym-1424144"></a>

## UE::IoStore::FIASHostGroup::OnSuccessfulResponse

Source/Runtime/Experimental/IoStore/OnDemand/Private/IasHostGroup.h, строка 51 · prototype

```
void UE::IoStore::FIASHostGroup::OnSuccessfulResponse()
```

[Разбор связанной реализации](symbols-1425.md#sym-1424109)

<a id="sym-1424145"></a>

## UE::IoStore::FIASHostGroup::OnFailedResponse

Source/Runtime/Experimental/IoStore/OnDemand/Private/IasHostGroup.h, строка 52 · prototype

```
bool UE::IoStore::FIASHostGroup::OnFailedResponse()
```

[Разбор связанной реализации](symbols-1425.md#sym-1424110)

<a id="sym-1424146"></a>

## UE::IoStore::FIASHostGroup::GetPrimaryHostUrl

Source/Runtime/Experimental/IoStore/OnDemand/Private/IasHostGroup.h, строка 54 · prototype

```
FAnsiStringView UE::IoStore::FIASHostGroup::GetPrimaryHostUrl() const
```

[Разбор связанной реализации](symbols-1425.md#sym-1424114)

<a id="sym-1424147"></a>

## UE::IoStore::FIASHostGroup::GetPrimaryHostIndex

Source/Runtime/Experimental/IoStore/OnDemand/Private/IasHostGroup.h, строка 55 · prototype

```
int32 UE::IoStore::FIASHostGroup::GetPrimaryHostIndex() const
```

[Разбор связанной реализации](symbols-1425.md#sym-1424115)

<a id="sym-1424148"></a>

## UE::IoStore::FIASHostGroup::GetUnderlyingHostGroup

Source/Runtime/Experimental/IoStore/OnDemand/Private/IasHostGroup.h, строка 57 · prototype

```
const FOnDemandHostGroup & UE::IoStore::FIASHostGroup::GetUnderlyingHostGroup() const
```

[Разбор связанной реализации](symbols-1425.md#sym-1424111)

<a id="sym-1424149"></a>

## UE::IoStore::FIASHostGroup::GetHostUrls

Source/Runtime/Experimental/IoStore/OnDemand/Private/IasHostGroup.h, строка 59 · prototype

```
TConstArrayView<FAnsiString> UE::IoStore::FIASHostGroup::GetHostUrls() const
```

[Разбор связанной реализации](symbols-1425.md#sym-1424116)

<a id="sym-1424150"></a>

## UE::IoStore::FIASHostGroup::FIASHostGroup

Source/Runtime/Experimental/IoStore/OnDemand/Private/IasHostGroup.h, строка 62 · prototype

```
UE::IoStore::FIASHostGroup::FIASHostGroup(FSharedImpl && Impl)
```

Реализация для этой записи пока не установлена.

<a id="sym-1424151"></a>

## UE::IoStore::FIASHostGroup::SetPrimaryHost

Source/Runtime/Experimental/IoStore/OnDemand/Private/IasHostGroup.h, строка 64 · prototype

```
void UE::IoStore::FIASHostGroup::SetPrimaryHost(int32 Index) const
```

[Разбор связанной реализации](symbols-1425.md#sym-1424112)

<a id="sym-1424152"></a>

## UE::IoStore::FIASHostGroup::TrySetTestPath

Source/Runtime/Experimental/IoStore/OnDemand/Private/IasHostGroup.h, строка 65 · prototype

```
void UE::IoStore::FIASHostGroup::TrySetTestPath(FAnsiStringView TestPath)
```

[Разбор связанной реализации](symbols-1425.md#sym-1424113)

<a id="sym-1424153"></a>

## UE::IoStore::FHostGroupManager::FHostGroupManager

Source/Runtime/Experimental/IoStore/OnDemand/Private/IasHostGroup.h, строка 72 · prototype

```
UE::IoStore::FHostGroupManager::FHostGroupManager()
```

Явное объявление · строки 72–72

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1424154"></a>

## UE::IoStore::FHostGroupManager::~FHostGroupManager

Source/Runtime/Experimental/IoStore/OnDemand/Private/IasHostGroup.h, строка 73 · prototype

```
UE::IoStore::FHostGroupManager::~FHostGroupManager()
```

Явное объявление · строки 73–73

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1424155"></a>

## UE::IoStore::FHostGroupManager::DECLARE_TS_MULTICAST_DELEGATE

Source/Runtime/Experimental/IoStore/OnDemand/Private/IasHostGroup.h, строка 76 · prototype

```
UE::IoStore::FHostGroupManager::DECLARE_TS_MULTICAST_DELEGATE(FOnHostGroupDisconnectedDelegate)
```

[Одноимённые определения макроса](macros.md#macro-374)

<a id="sym-1424156"></a>

## UE::IoStore::FHostGroupManager::Get

Source/Runtime/Experimental/IoStore/OnDemand/Private/IasHostGroup.h, строка 78 · prototype

```
FHostGroupManager & UE::IoStore::FHostGroupManager::Get()
```

[Разбор связанной реализации](symbols-1425.md#sym-1424117)

<a id="sym-1424157"></a>

## UE::IoStore::FHostGroupManager::Register

Source/Runtime/Experimental/IoStore/OnDemand/Private/IasHostGroup.h, строка 82 · prototype

```
TIoStatusOr<FIASHostGroup> UE::IoStore::FHostGroupManager::Register(FName Name,FAnsiStringView TestPath)
```

[Разбор связанной реализации](symbols-1425.md#sym-1424118)

<a id="sym-1424158"></a>

## UE::IoStore::FHostGroupManager::Register

Source/Runtime/Experimental/IoStore/OnDemand/Private/IasHostGroup.h, строка 83 · prototype

```
TIoStatusOr<FIASHostGroup> UE::IoStore::FHostGroupManager::Register(FName Name,TConstArrayView<FAnsiString> HostUrls)
```

[Разбор связанной реализации](symbols-1425.md#sym-1424119)

<a id="sym-1424159"></a>

## UE::IoStore::FHostGroupManager::Find

Source/Runtime/Experimental/IoStore/OnDemand/Private/IasHostGroup.h, строка 85 · prototype

```
FIASHostGroup UE::IoStore::FHostGroupManager::Find(FName Name)
```

[Разбор связанной реализации](symbols-1425.md#sym-1424120)

<a id="sym-1424160"></a>

## UE::IoStore::FHostGroupManager::TrySetTestPath

Source/Runtime/Experimental/IoStore/OnDemand/Private/IasHostGroup.h, строка 86 · prototype

```
void UE::IoStore::FHostGroupManager::TrySetTestPath(FName Name,FAnsiStringView TestPath)
```

[Разбор связанной реализации](symbols-1425.md#sym-1424122)

<a id="sym-1424161"></a>

## UE::IoStore::FHostGroupManager::ResolveInitialConnection

Source/Runtime/Experimental/IoStore/OnDemand/Private/IasHostGroup.h, строка 89 · prototype

```
bool UE::IoStore::FHostGroupManager::ResolveInitialConnection(uint32 TimeoutMs,std::atomic_bool & CancellationToken)
```

[Разбор связанной реализации](symbols-1425.md#sym-1424124)

Комментарий исходника

```
Returns true if we have tried to resolve at least one hostgroup and false if there are currently no hostgroups
```

<a id="sym-1424162"></a>

## UE::IoStore::FHostGroupManager::ForEachHostGroup

Source/Runtime/Experimental/IoStore/OnDemand/Private/IasHostGroup.h, строка 91 · prototype

```
void UE::IoStore::FHostGroupManager::ForEachHostGroup(TFunctionRef<void (const FIASHostGroup &)> Callback) const
```

[Разбор связанной реализации](symbols-1425.md#sym-1424125)

<a id="sym-1424163"></a>

## UE::IoStore::FHostGroupManager::Tick

Source/Runtime/Experimental/IoStore/OnDemand/Private/IasHostGroup.h, строка 93 · prototype

```
void UE::IoStore::FHostGroupManager::Tick(uint32 TimeoutMs,std::atomic_bool & CancellationToken)
```

[Разбор связанной реализации](symbols-1425.md#sym-1424126)

<a id="sym-1424164"></a>

## UE::IoStore::FHostGroupManager::DisconnectAll

Source/Runtime/Experimental/IoStore/OnDemand/Private/IasHostGroup.h, строка 95 · prototype

```
void UE::IoStore::FHostGroupManager::DisconnectAll()
```

[Разбор связанной реализации](symbols-1425.md#sym-1424127)

<a id="sym-1424165"></a>

## UE::IoStore::FHostGroupManager::GetNumDisconnctedHosts

Source/Runtime/Experimental/IoStore/OnDemand/Private/IasHostGroup.h, строка 96 · prototype

```
uint32 UE::IoStore::FHostGroupManager::GetNumDisconnctedHosts() const
```

[Разбор связанной реализации](symbols-1425.md#sym-1424128)

<a id="sym-1424166"></a>

## UE::IoStore::FHostGroupManager::OnHostGroupDisconncted

Source/Runtime/Experimental/IoStore/OnDemand/Private/IasHostGroup.h, строка 98 · function

```
FOnHostGroupDisconnectedDelegate & UE::IoStore::FHostGroupManager::OnHostGroupDisconncted()
```

Границы Ctags · строки 98–101

```
100 Возвращает HostGroupDisconnectedDelegate
```

<a id="sym-1424167"></a>

## UE::IoStore::JournaledCache::LoadCache

Source/Runtime/Experimental/IoStore/OnDemand/Private/JournaledCache.cpp, строка 68 · prototype

```
int32 UE::IoStore::JournaledCache::LoadCache(class FDiskCache &)
```

[Разбор связанной реализации](symbols-1425.md#sym-1424274)

<a id="sym-1424168"></a>

## UE::IoStore::JournaledCache::GetWriteCommitThreshold

Source/Runtime/Experimental/IoStore/OnDemand/Private/JournaledCache.cpp, строка 83 · prototype

```
int32 UE::IoStore::JournaledCache::GetWriteCommitThreshold(FStringView)
```

[Разбор связанной реализации](symbols-1425.md#sym-1424169)

<a id="sym-1424169"></a>

## UE::IoStore::JournaledCache::GetWriteCommitThreshold

Source/Runtime/Experimental/IoStore/OnDemand/Private/JournaledCache.cpp, строка 85 · function

```
int32 UE::IoStore::JournaledCache::GetWriteCommitThreshold(FStringView)
```

AST · строки 85–88

```
87 Возвращает 0
```

<a id="sym-1424170"></a>

## UE::IoStore::JournaledCache::GetCacheFsDir

Source/Runtime/Experimental/IoStore/OnDemand/Private/JournaledCache.cpp, строка 102 · function

```
FStringView UE::IoStore::JournaledCache::GetCacheFsDir()
```

AST · строки 102–109

```
104 Если (GIsEditor)
106   Возвращает FStringView(TEXT("iaseditor"))
108 Возвращает FStringView(TEXT("ias"))
```

<a id="sym-1424171"></a>

## UE::IoStore::JournaledCache::GetCacheFsSuffix

Source/Runtime/Experimental/IoStore/OnDemand/Private/JournaledCache.cpp, строка 110 · function

```
FStringView UE::IoStore::JournaledCache::GetCacheFsSuffix()
```

AST · строки 110–110

```
110 Возвращает FStringView(TEXT(".cache.0"))
```

<a id="sym-1424172"></a>

## UE::IoStore::JournaledCache::GetCacheJrnSuffix

Source/Runtime/Experimental/IoStore/OnDemand/Private/JournaledCache.cpp, строка 111 · function

```
FStringView UE::IoStore::JournaledCache::GetCacheJrnSuffix()
```

AST · строки 111–111

```
111 Возвращает FStringView(TEXT(".jrn"))
```

<a id="sym-1424173"></a>

## UE::IoStore::JournaledCache::FMemCache::FMemCache

Source/Runtime/Experimental/IoStore/OnDemand/Private/JournaledCache.cpp, строка 130 · prototype

```
UE::IoStore::JournaledCache::FMemCache::FMemCache(uint32 InMaxSize=64<<10)
```

Реализация для этой записи пока не установлена.

<a id="sym-1424174"></a>

## UE::IoStore::JournaledCache::FMemCache::GetDemand

Source/Runtime/Experimental/IoStore/OnDemand/Private/JournaledCache.cpp, строка 131 · prototype

```
uint32 UE::IoStore::JournaledCache::FMemCache::GetDemand() const
```

[Разбор связанной реализации](symbols-1425.md#sym-1424187)

<a id="sym-1424175"></a>

## UE::IoStore::JournaledCache::FMemCache::GetCount

Source/Runtime/Experimental/IoStore/OnDemand/Private/JournaledCache.cpp, строка 132 · function

```
uint32 UE::IoStore::JournaledCache::FMemCache::GetCount() const
```

Возвращает результат Items.Num без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 132–132

```
132 Возвращает Items.Num()
```

<a id="sym-1424176"></a>

## UE::IoStore::JournaledCache::FMemCache::GetUsed

Source/Runtime/Experimental/IoStore/OnDemand/Private/JournaledCache.cpp, строка 133 · function

```
uint32 UE::IoStore::JournaledCache::FMemCache::GetUsed() const
```

AST · строки 133–133

```
133 Возвращает UsedSize
```

<a id="sym-1424177"></a>

## UE::IoStore::JournaledCache::FMemCache::GetMax

Source/Runtime/Experimental/IoStore/OnDemand/Private/JournaledCache.cpp, строка 134 · function

```
uint32 UE::IoStore::JournaledCache::FMemCache::GetMax() const
```

AST · строки 134–134

```
134 Возвращает MaxSize
```

<a id="sym-1424178"></a>

## UE::IoStore::JournaledCache::FMemCache::Get

Source/Runtime/Experimental/IoStore/OnDemand/Private/JournaledCache.cpp, строка 135 · prototype

```
const FIoBuffer * UE::IoStore::JournaledCache::FMemCache::Get(uint64 Key) const
```

[Разбор связанной реализации](symbols-1425.md#sym-1424188)

<a id="sym-1424179"></a>

## UE::IoStore::JournaledCache::FMemCache::Put

Source/Runtime/Experimental/IoStore/OnDemand/Private/JournaledCache.cpp, строка 136 · prototype

```
bool UE::IoStore::JournaledCache::FMemCache::Put(uint64 Key,FIoBuffer && Data)
```

[Разбор связанной реализации](symbols-1425.md#sym-1424189)

<a id="sym-1424180"></a>

## UE::IoStore::JournaledCache::FMemCache::Evict

Source/Runtime/Experimental/IoStore/OnDemand/Private/JournaledCache.cpp, строка 137 · prototype

```
bool UE::IoStore::JournaledCache::FMemCache::Evict(uint64 Key,bool bAlways)
```

[Разбор связанной реализации](symbols-1425.md#sym-1424190)

<a id="sym-1424181"></a>

## UE::IoStore::JournaledCache::FMemCache::Drop

Source/Runtime/Experimental/IoStore/OnDemand/Private/JournaledCache.cpp, строка 138 · prototype

```
void UE::IoStore::JournaledCache::FMemCache::Drop()
```

[Разбор связанной реализации](symbols-1425.md#sym-1424191)

<a id="sym-1424182"></a>

## UE::IoStore::JournaledCache::FMemCache::Peel

Source/Runtime/Experimental/IoStore/OnDemand/Private/JournaledCache.cpp, строка 139 · prototype

```
int32 UE::IoStore::JournaledCache::FMemCache::Peel(int32 PeelThreshold,PeelItems & Out)
```

[Разбор связанной реализации](symbols-1425.md#sym-1424192)

<a id="sym-1424183"></a>

## UE::IoStore::JournaledCache::FMemCache::DebugVisit

Source/Runtime/Experimental/IoStore/OnDemand/Private/JournaledCache.cpp, строка 140 · prototype

```
uint32 UE::IoStore::JournaledCache::FMemCache::DebugVisit(void * Param,FDebugCacheEntry::Callback * Callback)
```

[Разбор связанной реализации](symbols-1425.md#sym-1424194)

<a id="sym-1424184"></a>

## UE::IoStore::JournaledCache::FMemCache::DropImpl

Source/Runtime/Experimental/IoStore/OnDemand/Private/JournaledCache.cpp, строка 144 · prototype

```
int32 UE::IoStore::JournaledCache::FMemCache::DropImpl(uint32 Size,Lambda && Callback)
```

[Разбор связанной реализации](symbols-1425.md#sym-1424195)

<a id="sym-1424185"></a>

## UE::IoStore::JournaledCache::FMemCache::Drop

Source/Runtime/Experimental/IoStore/OnDemand/Private/JournaledCache.cpp, строка 145 · prototype

```
int32 UE::IoStore::JournaledCache::FMemCache::Drop(uint32 Size)
```

[Разбор связанной реализации](symbols-1425.md#sym-1424196)

<a id="sym-1424186"></a>

## UE::IoStore::JournaledCache::FMemCache::FMemCache

Source/Runtime/Experimental/IoStore/OnDemand/Private/JournaledCache.cpp, строка 152 · function

```
UE::IoStore::JournaledCache::FMemCache::FMemCache(uint32 InMaxSize)
```

AST · строки 152–155

```
153 Инициализирует — : MaxSize(InMaxSize)
154 Пустое тело функции.
```

<a id="sym-1424187"></a>

## UE::IoStore::JournaledCache::FMemCache::GetDemand

Source/Runtime/Experimental/IoStore/OnDemand/Private/JournaledCache.cpp, строка 158 · function

```
uint32 UE::IoStore::JournaledCache::FMemCache::GetDemand() const
```

AST · строки 158–161

```
160 Возвращает MaxSize > 0 ? (GetUsed() * 100) / MaxSize : 0
```

<a id="sym-1424188"></a>

## UE::IoStore::JournaledCache::FMemCache::Get

Source/Runtime/Experimental/IoStore/OnDemand/Private/JournaledCache.cpp, строка 164 · function

```
const FIoBuffer * UE::IoStore::JournaledCache::FMemCache::Get(uint64 Key) const
```

AST · строки 164–175

```
166 Перебор — for (auto& Item : Items)
168   Если (Item.Key == Key)
170     Возвращает (Item.Data.GetSize() > 0) ? &(Item.Data) : nullptr
174 Возвращает nullptr
```

<a id="sym-1424189"></a>

## UE::IoStore::JournaledCache::FMemCache::Put

Source/Runtime/Experimental/IoStore/OnDemand/Private/JournaledCache.cpp, строка 178 · function

```
bool UE::IoStore::JournaledCache::FMemCache::Put(uint64 Key,FIoBuffer && Data)
```

AST · строки 178–205

```
180 Если (Get(Key) != nullptr)
182   Объявляет — uint32 DataSize = uint32(Data.GetSize());
183   Вызывает FOnDemandIoBackendStats::Get()->OnCachePutExisting(DataSize)
184   Возвращает true
187 Объявляет — uint32 Size = uint32(Data.GetSize());
188 Если (Size == 0 || MaxSize < Size)
190   Возвращает false
193 Если (UsedSize + Size > MaxSize)
195   Объявляет — int32 DroppedSize = Drop(Size);
196   Вызывает FOnDemandIoBackendStats::Get()->OnCachePutReject(DroppedSize)
199 Вызывает Items.Add({ Key, MoveTemp(Data) })
200 Обновляет UsedSize операцией += с Size
202 Вызывает FOnDemandIoBackendStats::Get()->OnCachePut()
203 Вызывает FOnDemandIoBackendStats::Get()->OnCachePendingBytes(UsedSize)
204 Возвращает true
```

<a id="sym-1424190"></a>

## UE::IoStore::JournaledCache::FMemCache::Evict

Source/Runtime/Experimental/IoStore/OnDemand/Private/JournaledCache.cpp, строка 208 · function

```
bool UE::IoStore::JournaledCache::FMemCache::Evict(uint64 Key,bool bAlways)
```

AST · строки 208–235

```
210 Объявляет — bool bEviction = false;
211 Цикл — for (uint32 i = 0, n = Items.Num(); i < n; ++i)
213   Объявляет — FItem& Item = Items[i];
214   Если (Item.Key != Key)
216     Переходит к следующей итерации — continue;
219   Обновляет UsedSize операцией -= с int32(Item.Data.GetSize())
220   Записывает в bEviction значение true
222   Записывает в Item значение MoveTemp(Items[n - 1])
223   Вызывает Items.Pop()
224   Выходит из ближайшего цикла или switch — break;
229 Если (bAlways)
231   Вызывает Items.Add({ Key })
234 Возвращает bEviction
```

<a id="sym-1424191"></a>

## UE::IoStore::JournaledCache::FMemCache::Drop

Source/Runtime/Experimental/IoStore/OnDemand/Private/JournaledCache.cpp, строка 238 · function

```
void UE::IoStore::JournaledCache::FMemCache::Drop()
```

AST · строки 238–244

```
240 Вызывает UE_LOGF(LogIas, Display, "Dropping FMemCache")
242 Вызывает Items.Empty()
243 Записывает в UsedSize значение 0
```

<a id="sym-1424192"></a>

## UE::IoStore::JournaledCache::FMemCache::Peel

Source/Runtime/Experimental/IoStore/OnDemand/Private/JournaledCache.cpp, строка 247 · function

```
int32 UE::IoStore::JournaledCache::FMemCache::Peel(int32 PeelThreshold,PeelItems & Out)
```

AST · строки 247–284

```
249 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(IasCache::Peel)
254 Вызывает Algo::Sort(Items, [] (const FItem& Lhs, const FItem& Rhs) { uint32 OpL = uint32(Lhs.Data.GetSize()); uint32 OpR = uint32(Rhs.Data.GetSize()); if (!OpL || !OpR) { return OpL > OpR; } return OpL < OpR; })
266 Объявляет — int32 NumItems = Items.Num();
267 Объявляет — int32 DropSize = 0;
268 Цикл — for (int32 i = NumItems - 1; i >= 0 && DropSize < PeelThreshold; --i)
270   Объявляет — FItem& Item = Items[i];
272   Обновляет DropSize операцией += с int32(Item.Data.GetSize())
274   Вызывает Out.Add(MoveTemp(Item))
275   Операция — --NumItems
278 Вызывает Items.SetNum(NumItems)
280 Обновляет UsedSize операцией -= с DropSize
281 Вызывает FOnDemandIoBackendStats::Get()->OnCachePendingBytes(UsedSize)
283 Возвращает DropSize
```

<a id="sym-1424193"></a>

## UE::IoStore::JournaledCache::FMemCache::Peel::__anonbbadf1b10102

Source/Runtime/Experimental/IoStore/OnDemand/Private/JournaledCache.cpp, строка 255 · function

```
UE::IoStore::JournaledCache::FMemCache::Peel::__anonbbadf1b10102(const FItem& Lhs, const FItem& Rhs)
```

Лямбда AST · строки 255–263

```
254 Захват лямбды — []
256 Объявляет — uint32 OpL = uint32(Lhs.Data.GetSize());
257 Объявляет — uint32 OpR = uint32(Rhs.Data.GetSize());
258 Если (!OpL || !OpR)
260   Возвращает OpL > OpR
262 Возвращает OpL < OpR
```

<a id="sym-1424194"></a>

## UE::IoStore::JournaledCache::FMemCache::DebugVisit

Source/Runtime/Experimental/IoStore/OnDemand/Private/JournaledCache.cpp, строка 287 · function

```
uint32 UE::IoStore::JournaledCache::FMemCache::DebugVisit(void * Param,FDebugCacheEntry::Callback * Callback)
```

AST · строки 287–298

```
289 Объявляет — FDebugCacheEntry Out = {};
290 Записывает в Out.IsMemCache значение 1
291 Перебор — for (auto& Item : Items)
293   Записывает в Out.Key значение Item.Key
294   Записывает в Out.Size значение uint32(Item.Data.GetSize())
295   Вызывает Callback(Param, Out)
297 Возвращает Items.Num()
```

<a id="sym-1424195"></a>

## UE::IoStore::JournaledCache::FMemCache::DropImpl

Source/Runtime/Experimental/IoStore/OnDemand/Private/JournaledCache.cpp, строка 302 · function

```
int32 UE::IoStore::JournaledCache::FMemCache::DropImpl(uint32 Size,Lambda && Callback)
```

AST · строки 302–328

```
304 Объявляет — int32 DropSize = 0;
305 Объявляет — int32 TargetSize = FMath::Min<int32>(Size, UsedSize);
306 Цикл — for (int32 n = Items.Num(); --n >= 0;)
308   Если (DropSize >= TargetSize)
310     Выходит из ближайшего цикла или switch — break;
313   Объявляет — uint32 Index = n ? (Size * 0x0'a9e0'493) % n : 0;
315   Записывает в Size значение uint32(Items[Index].Data.GetSize())
316   Обновляет DropSize операцией += с Size
318   Вызывает Callback(MoveTemp(Items[Index]))
320   Записывает в Items[Index] значение MoveTemp(Items.Last())
321   Вызывает Items.Pop()
324 Обновляет UsedSize операцией -= с DropSize
325 Вызывает FOnDemandIoBackendStats::Get()->OnCachePendingBytes(UsedSize)
327 Возвращает DropSize
```

<a id="sym-1424196"></a>

## UE::IoStore::JournaledCache::FMemCache::Drop

Source/Runtime/Experimental/IoStore/OnDemand/Private/JournaledCache.cpp, строка 331 · function

```
int32 UE::IoStore::JournaledCache::FMemCache::Drop(uint32 Size)
```

AST · строки 331–334

```
333 Возвращает DropImpl(Size, [] (FItem&&) {})
```

<a id="sym-1424197"></a>

## UE::IoStore::JournaledCache::FMemCache::Drop::__anonbbadf1b10202

Source/Runtime/Experimental/IoStore/OnDemand/Private/JournaledCache.cpp, строка 333 · function

```
UE::IoStore::JournaledCache::FMemCache::Drop::__anonbbadf1b10202(FItem&&)
```

Лямбда AST · строки 333–333

```
333 Захват лямбды — []
333 Пустое тело функции.
```

<a id="sym-1424198"></a>

## UE::IoStore::JournaledCache::FDiskPhrase::FDiskPhrase

Source/Runtime/Experimental/IoStore/OnDemand/Private/JournaledCache.cpp, строка 368 · prototype

```
UE::IoStore::JournaledCache::FDiskPhrase::FDiskPhrase(TArray<FDataEntry> & InEntries,int32 InMaxEntries,uint32 DataSize)
```

[Разбор связанной реализации](symbols-1425.md#sym-1424210)

<a id="sym-1424199"></a>

## UE::IoStore::JournaledCache::FDiskPhrase::FDiskPhrase

Source/Runtime/Experimental/IoStore/OnDemand/Private/JournaledCache.cpp, строка 369 · prototype

```
UE::IoStore::JournaledCache::FDiskPhrase::FDiskPhrase(FDiskPhrase &&)
```

Явное объявление · строки 369–369

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1424200"></a>

## UE::IoStore::JournaledCache::FDiskPhrase::Add

Source/Runtime/Experimental/IoStore/OnDemand/Private/JournaledCache.cpp, строка 370 · prototype

```
bool UE::IoStore::JournaledCache::FDiskPhrase::Add(uint64 Key,FIoBuffer && Data,uint32 PartialBias=0)
```

[Разбор связанной реализации](symbols-1425.md#sym-1424211)

<a id="sym-1424201"></a>

## UE::IoStore::JournaledCache::FDiskPhrase::Drop

Source/Runtime/Experimental/IoStore/OnDemand/Private/JournaledCache.cpp, строка 371 · function

```
void UE::IoStore::JournaledCache::FDiskPhrase::Drop()
```

Возвращает результат Entries.SetNumUninitialized с аргументами Index. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 371–371

```
371 Возвращает Entries.SetNumUninitialized(Index)
```

<a id="sym-1424202"></a>

## UE::IoStore::JournaledCache::FDiskPhrase::GetEntries

Source/Runtime/Experimental/IoStore/OnDemand/Private/JournaledCache.cpp, строка 372 · function

```
const FDataEntry * UE::IoStore::JournaledCache::FDiskPhrase::GetEntries() const
```

AST · строки 372–372

```
372 Возвращает Entries.GetData() + Index
```

<a id="sym-1424203"></a>

## UE::IoStore::JournaledCache::FDiskPhrase::GetEntryCount

Source/Runtime/Experimental/IoStore/OnDemand/Private/JournaledCache.cpp, строка 373 · function

```
int32 UE::IoStore::JournaledCache::FDiskPhrase::GetEntryCount() const
```

AST · строки 373–373

```
373 Возвращает Entries.Num() - Index
```

<a id="sym-1424204"></a>

## UE::IoStore::JournaledCache::FDiskPhrase::GetPhraseData

Source/Runtime/Experimental/IoStore/OnDemand/Private/JournaledCache.cpp, строка 374 · function

```
uint8 * UE::IoStore::JournaledCache::FDiskPhrase::GetPhraseData() const
```

Возвращает результат Buffer.Get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 374–374

```
374 Возвращает Buffer.Get()
```

<a id="sym-1424205"></a>

## UE::IoStore::JournaledCache::FDiskPhrase::GetDataSize

Source/Runtime/Experimental/IoStore/OnDemand/Private/JournaledCache.cpp, строка 375 · function

```
uint32 UE::IoStore::JournaledCache::FDiskPhrase::GetDataSize() const
```

AST · строки 375–375

```
375 Возвращает Cursor
```

<a id="sym-1424206"></a>

## UE::IoStore::JournaledCache::FDiskPhrase::GetRemainingEntries

Source/Runtime/Experimental/IoStore/OnDemand/Private/JournaledCache.cpp, строка 376 · function

```
int32 UE::IoStore::JournaledCache::FDiskPhrase::GetRemainingEntries() const
```

AST · строки 376–376

```
376 Возвращает MaxEntries
```

<a id="sym-1424207"></a>

## UE::IoStore::JournaledCache::FDiskPhrase::FDiskPhrase

Source/Runtime/Experimental/IoStore/OnDemand/Private/JournaledCache.cpp, строка 386 · prototype

```
UE::IoStore::JournaledCache::FDiskPhrase::FDiskPhrase(const FDiskPhrase &)
```

Явное объявление · строки 386–386

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1424208"></a>

## UE::IoStore::JournaledCache::FDiskPhrase::operator =

Source/Runtime/Experimental/IoStore/OnDemand/Private/JournaledCache.cpp, строка 387 · prototype

```
FDiskPhrase & UE::IoStore::JournaledCache::FDiskPhrase::operator =(const FDiskPhrase &)
```

Явное объявление · строки 387–387

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1424209"></a>

## UE::IoStore::JournaledCache::FDiskPhrase::operator =

Source/Runtime/Experimental/IoStore/OnDemand/Private/JournaledCache.cpp, строка 388 · prototype

```
FDiskPhrase & UE::IoStore::JournaledCache::FDiskPhrase::operator =(FDiskPhrase &&)
```

Явное объявление · строки 388–388

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1424210"></a>

## UE::IoStore::JournaledCache::FDiskPhrase::FDiskPhrase

Source/Runtime/Experimental/IoStore/OnDemand/Private/JournaledCache.cpp, строка 392 · function

```
UE::IoStore::JournaledCache::FDiskPhrase::FDiskPhrase(TArray<FDataEntry> & InEntries,int32 InMaxEntries,uint32 DataSize)
```

AST · строки 392–398

```
393 Инициализирует — : Entries(InEntries) , Index(Entries.Num()) , MaxEntries(InMaxEntries)
397 Записывает в Buffer значение TUniquePtr<uint8[]>(new uint8[DataSize])
```

<a id="sym-1424211"></a>

## UE::IoStore::JournaledCache::FDiskPhrase::Add

Source/Runtime/Experimental/IoStore/OnDemand/Private/JournaledCache.cpp, строка 401 · function

```
bool UE::IoStore::JournaledCache::FDiskPhrase::Add(uint64 Key,FIoBuffer && Data,uint32 PartialBias)
```

AST · строки 401–418

```
403 Вызывает check(MaxEntries > 0)
404 Объявляет — const uint32 DataSize = uint32(Data.GetSize());
405 Вызывает check(DataSize < (1 << SIZE_BITS))
406 Вызывает Entries.Add(FDataEntry{ .Key = Key, .Offset = Cursor + PartialBias, .Size = DataSize + PartialBias, .EntryCount = 0, })
412 Операция — --MaxEntries
414 Вызывает std::memcpy(Buffer.Get() + Cursor, Data.GetData(), DataSize)
415 Обновляет Cursor операцией += с DataSize
417 Возвращает MaxEntries > 0
```

<a id="sym-1424212"></a>

## UE::IoStore::JournaledCache::FDiskJournal::FDiskJournal

Source/Runtime/Experimental/IoStore/OnDemand/Private/JournaledCache.cpp, строка 428 · prototype

```
UE::IoStore::JournaledCache::FDiskJournal::FDiskJournal(FStringView InRootPath,uint32 InMaxSize,uint32 MagicSeed=0)
```

[Разбор связанной реализации](symbols-1425.md#sym-1424227)

<a id="sym-1424213"></a>

## UE::IoStore::JournaledCache::FDiskJournal::GetAilments

Source/Runtime/Experimental/IoStore/OnDemand/Private/JournaledCache.cpp, строка 429 · prototype

```
uint32 UE::IoStore::JournaledCache::FDiskJournal::GetAilments() const
```

[Разбор связанной реализации](symbols-1425.md#sym-1424228)

<a id="sym-1424214"></a>

## UE::IoStore::JournaledCache::FDiskJournal::Drop

Source/Runtime/Experimental/IoStore/OnDemand/Private/JournaledCache.cpp, строка 430 · prototype

```
void UE::IoStore::JournaledCache::FDiskJournal::Drop()
```

[Разбор связанной реализации](symbols-1425.md#sym-1424229)

<a id="sym-1424215"></a>

## UE::IoStore::JournaledCache::FDiskJournal::Flush

Source/Runtime/Experimental/IoStore/OnDemand/Private/JournaledCache.cpp, строка 431 · prototype

```
int32 UE::IoStore::JournaledCache::FDiskJournal::Flush()
```

[Разбор связанной реализации](symbols-1425.md#sym-1424237)

<a id="sym-1424216"></a>

## UE::IoStore::JournaledCache::FDiskJournal::OpenPhrase

Source/Runtime/Experimental/IoStore/OnDemand/Private/JournaledCache.cpp, строка 432 · prototype

```
FDiskPhrase UE::IoStore::JournaledCache::FDiskJournal::OpenPhrase(uint32 DataSize)
```

[Разбор связанной реализации](symbols-1425.md#sym-1424234)

<a id="sym-1424217"></a>

## UE::IoStore::JournaledCache::FDiskJournal::ClosePhrase

Source/Runtime/Experimental/IoStore/OnDemand/Private/JournaledCache.cpp, строка 433 · prototype

```
void UE::IoStore::JournaledCache::FDiskJournal::ClosePhrase(FDiskPhrase && Phrase,uint64 DataCursor)
```

[Разбор связанной реализации](symbols-1425.md#sym-1424235)

<a id="sym-1424218"></a>

## UE::IoStore::JournaledCache::FDiskJournal::GetMaxSize

Source/Runtime/Experimental/IoStore/OnDemand/Private/JournaledCache.cpp, строка 434 · function

```
uint32 UE::IoStore::JournaledCache::FDiskJournal::GetMaxSize() const
```

AST · строки 434–434

```
434 Возвращает MaxSize
```

<a id="sym-1424219"></a>

## UE::IoStore::JournaledCache::FDiskJournal::GetCursor

Source/Runtime/Experimental/IoStore/OnDemand/Private/JournaledCache.cpp, строка 435 · function

```
uint32 UE::IoStore::JournaledCache::FDiskJournal::GetCursor() const
```

AST · строки 435–435

```
435 Возвращает Cursor
```

<a id="sym-1424220"></a>

## UE::IoStore::JournaledCache::FDiskJournal::GetMarker

Source/Runtime/Experimental/IoStore/OnDemand/Private/JournaledCache.cpp, строка 436 · function

```
uint32 UE::IoStore::JournaledCache::FDiskJournal::GetMarker() const
```

AST · строки 436–436

```
436 Возвращает Marker
```

<a id="sym-1424221"></a>

## UE::IoStore::JournaledCache::FDiskJournal::DoesMagicSeedMatch

Source/Runtime/Experimental/IoStore/OnDemand/Private/JournaledCache.cpp, строка 438 · prototype

```
bool UE::IoStore::JournaledCache::FDiskJournal::DoesMagicSeedMatch(uint32 MagicSeed) const
```

[Разбор связанной реализации](symbols-1425.md#sym-1424236)

<a id="sym-1424222"></a>

## UE::IoStore::JournaledCache::FDiskJournal::GetMagic

Source/Runtime/Experimental/IoStore/OnDemand/Private/JournaledCache.cpp, строка 442 · function

```
uint32 UE::IoStore::JournaledCache::FDiskJournal::GetMagic() const
```

AST · строки 442–442

```
442 Возвращает Magic
```

<a id="sym-1424223"></a>

## UE::IoStore::JournaledCache::FDiskJournal::GetPath

Source/Runtime/Experimental/IoStore/OnDemand/Private/JournaledCache.cpp, строка 443 · prototype

```
void UE::IoStore::JournaledCache::FDiskJournal::GetPath(TStringBuilder<64> & Out)
```

[Разбор связанной реализации](symbols-1425.md#sym-1424233)

<a id="sym-1424224"></a>

## UE::IoStore::JournaledCache::FDiskJournal::OpenJrnFile

Source/Runtime/Experimental/IoStore/OnDemand/Private/JournaledCache.cpp, строка 444 · prototype

```
void UE::IoStore::JournaledCache::FDiskJournal::OpenJrnFile()
```

[Разбор связанной реализации](symbols-1425.md#sym-1424230)

<a id="sym-1424225"></a>

## UE::IoStore::JournaledCache::FDiskJournal::ProcessMagicSeed

Source/Runtime/Experimental/IoStore/OnDemand/Private/JournaledCache.cpp, строка 446 · prototype

```
uint32 UE::IoStore::JournaledCache::FDiskJournal::ProcessMagicSeed(uint32 MagicSeed)
```

[Разбор связанной реализации](symbols-1425.md#sym-1424231)

<a id="sym-1424226"></a>

## UE::IoStore::JournaledCache::FDiskJournal::HashBytes

Source/Runtime/Experimental/IoStore/OnDemand/Private/JournaledCache.cpp, строка 447 · prototype

```
uint32 UE::IoStore::JournaledCache::FDiskJournal::HashBytes(const uint8 * Data,uint32 Size,uint32 Seed)
```

[Разбор связанной реализации](symbols-1425.md#sym-1424232)

<a id="sym-1424227"></a>

## UE::IoStore::JournaledCache::FDiskJournal::FDiskJournal

Source/Runtime/Experimental/IoStore/OnDemand/Private/JournaledCache.cpp, строка 459 · function

```
UE::IoStore::JournaledCache::FDiskJournal::FDiskJournal(FStringView InRootPath,uint32 InMaxSize,uint32 MagicSeed)
```

AST · строки 459–468

```
460 Инициализирует — : RootPath(InRootPath) , MaxSize(InMaxSize)
464 Обновляет MaxSize операцией &= с ~(sizeof(FDataEntry) - 1)
465 Записывает в Magic значение ProcessMagicSeed(MagicSeed)
467 Вызывает OpenJrnFile()
```

<a id="sym-1424228"></a>

## UE::IoStore::JournaledCache::FDiskJournal::GetAilments

Source/Runtime/Experimental/IoStore/OnDemand/Private/JournaledCache.cpp, строка 471 · function

```
uint32 UE::IoStore::JournaledCache::FDiskJournal::GetAilments() const
```

AST · строки 471–479

```
473 Объявляет — uint32 Ret = 0;
474 Если (!JrnHandle.IsValid())
476   Обновляет Ret операцией |= с uint32(EAilments::NoJrnHandle)
478 Возвращает Ret
```

<a id="sym-1424229"></a>

## UE::IoStore::JournaledCache::FDiskJournal::Drop

Source/Runtime/Experimental/IoStore/OnDemand/Private/JournaledCache.cpp, строка 482 · function

```
void UE::IoStore::JournaledCache::FDiskJournal::Drop()
```

AST · строки 482–503

```
484 Вызывает JrnHandle.Reset()
486 Объявляет — TStringBuilder<64> JrnPath;
487 Вызывает GetPath(JrnPath)
489 Объявляет — IPlatformFile& Ipf = IPlatformFile::GetPlatformPhysical();
490 Если (!Ipf.DeleteFile(*JrnPath))
492   Объявляет — const uint32 SystemError = FPlatformMisc::GetLastError();
493   Объявляет — TCHAR SystemErrorMsg[MAX_SPRINTF] = { 0 };
494   Вызывает FPlatformMisc::GetSystemErrorMessage(SystemErrorMsg, UE_ARRAY_COUNT(SystemErrorMsg), SystemError)
496   Вызывает UE_LOGF(LogIas, Error, "Failed to delete '%ls' for FDiskJournal ('%d' - '%ls'", *JrnPath, SystemError, SystemErrorMsg)
499 Записывает в Cursor значение 0
500 Вызывает Entries.Reset()
502 Вызывает OpenJrnFile()
```

<a id="sym-1424230"></a>

## UE::IoStore::JournaledCache::FDiskJournal::OpenJrnFile

Source/Runtime/Experimental/IoStore/OnDemand/Private/JournaledCache.cpp, строка 506 · function

```
void UE::IoStore::JournaledCache::FDiskJournal::OpenJrnFile()
```

AST · строки 506–522

```
508 Объявляет — TStringBuilder<64> JrnPath;
509 Вызывает GetPath(JrnPath)
511 Объявляет — IPlatformFile& Ipf = IPlatformFile::GetPlatformPhysical();
513 Объявляет — FFileOpenResult Result = Ipf.OpenWrite(*JrnPath, IPlatformFile::EOpenWriteFlags::Append | IPlatformFile::EOpenWriteFlags::AllowRead);
514 Если (Result.IsValid())
516   Записывает в JrnHandle значение Result.StealValue()
518 Иначе
520   Вызывает UE_LOGF(LogIas, Error, "Failed to open '%ls' for FDiskJournal (%ls)", *JrnPath, *Result.GetError().GetMessage())
```

<a id="sym-1424231"></a>

## UE::IoStore::JournaledCache::FDiskJournal::ProcessMagicSeed

Source/Runtime/Experimental/IoStore/OnDemand/Private/JournaledCache.cpp, строка 525 · function

```
uint32 UE::IoStore::JournaledCache::FDiskJournal::ProcessMagicSeed(uint32 MagicSeed)
```

AST · строки 525–534

```
530 Объявляет — uint32 Magic = 0x0493'0003;
531 Обновляет Magic операцией += с ((Magic + MagicSeed) & 0xffff)
533 Возвращает Magic
```

<a id="sym-1424232"></a>

## UE::IoStore::JournaledCache::FDiskJournal::HashBytes

Source/Runtime/Experimental/IoStore/OnDemand/Private/JournaledCache.cpp, строка 537 · function

```
uint32 UE::IoStore::JournaledCache::FDiskJournal::HashBytes(const uint8 * Data,uint32 Size,uint32 Seed)
```

AST · строки 537–540

```
539 Возвращает Seed + CityHash32((const char*)Data, Size)
```

<a id="sym-1424233"></a>

## UE::IoStore::JournaledCache::FDiskJournal::GetPath

Source/Runtime/Experimental/IoStore/OnDemand/Private/JournaledCache.cpp, строка 543 · function

```
void UE::IoStore::JournaledCache::FDiskJournal::GetPath(TStringBuilder<64> & Out)
```

AST · строки 543–547

```
545 Операция — Out << RootPath
546 Операция — Out << GetCacheJrnSuffix()
```

<a id="sym-1424234"></a>

## UE::IoStore::JournaledCache::FDiskJournal::OpenPhrase

Source/Runtime/Experimental/IoStore/OnDemand/Private/JournaledCache.cpp, строка 550 · function

```
FDiskPhrase UE::IoStore::JournaledCache::FDiskJournal::OpenPhrase(uint32 DataSize)
```

AST · строки 550–567

```
554 Если (Cursor >= MaxSize)
556   Записывает в Cursor значение 0
559 Вызывает check((Cursor & (sizeof(FDataEntry) - 1)) == 0)
561 Вызывает Entries.Add(FDataEntry{})
562 Объявляет — int32 MaxEntries = int32((MaxSize - Cursor) / sizeof(FDataEntry)) - Entries.Num();
564 Объявляет — FDiskPhrase Ret(Entries, FMath::Min(MaxEntries, int32(UINT16_MAX)), DataSize);
566 Возвращает Ret
```

<a id="sym-1424235"></a>

## UE::IoStore::JournaledCache::FDiskJournal::ClosePhrase

Source/Runtime/Experimental/IoStore/OnDemand/Private/JournaledCache.cpp, строка 570 · function

```
void UE::IoStore::JournaledCache::FDiskJournal::ClosePhrase(FDiskPhrase && Phrase,uint64 DataCursor)
```

AST · строки 570–609

```
572 Объявляет — uint32 EntryCount = Phrase.GetEntryCount();
573 Если (EntryCount == 0)
575   Вызывает Entries.Pop()
576   Завершает вызов без значения
581 Объявляет — const uint32 Size = Entries.Num() * sizeof(Entries[0]);
582 Объявляет — const int32 PhraseEnd = Cursor + Size;
583 Если (MaxSize - PhraseEnd == sizeof(FDataEntry))
585   Вызывает Phrase.Add(0, FIoBuffer())
586   Операция — ++EntryCount
590 Вызывает check(EntryCount <= UINT16_MAX)
591 Объявляет — FDataEntry& FirstEntry = (FDataEntry&)(Phrase.GetEntries()[0]);
592 Объявляет — FDataEntry& LastEntry = (FDataEntry&) Entries.Last();
593 Записывает в FirstEntry.EntryCount значение uint16(EntryCount)
594 Записывает в LastEntry.EntryCount значение uint16(EntryCount)
596 Объявляет — auto& Desc = (FPhraseDesc&)(Phrase.GetEntries()[-1]);
597 Записывает в Desc.Magic значение GetMagic()
598 Записывает в Desc.Marker значение Marker
599 Записывает в Desc.DataCursor значение DataCursor
601 Объявляет — const uint32 HashSize = FMath::Min(HASH_CHECKSUM_SIZE, Phrase.GetDataSize());
602 Записывает в Desc.Hash значение HashBytes(Phrase.GetPhraseData(), HashSize, Desc.Marker)
605 Если (++Marker > MARKER_MAX)
607   Записывает в Marker значение 0
```

<a id="sym-1424236"></a>

## UE::IoStore::JournaledCache::FDiskJournal::DoesMagicSeedMatch

Source/Runtime/Experimental/IoStore/OnDemand/Private/JournaledCache.cpp, строка 612 · function

```
bool UE::IoStore::JournaledCache::FDiskJournal::DoesMagicSeedMatch(uint32 MagicSeed) const
```

AST · строки 612–615

```
614 Возвращает Magic == ProcessMagicSeed(MagicSeed)
```

<a id="sym-1424237"></a>

## UE::IoStore::JournaledCache::FDiskJournal::Flush

Source/Runtime/Experimental/IoStore/OnDemand/Private/JournaledCache.cpp, строка 618 · function

```
int32 UE::IoStore::JournaledCache::FDiskJournal::Flush()
```

AST · строки 618–645

```
620 Если (Entries.IsEmpty())
622   Возвращает 0
625 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(IasCache::Flush_DiskCache)
627 Объявляет — uint32 Size = Entries.Num() * sizeof(Entries[0]);
629 Вызывает check(Cursor + Size <= MaxSize)
631 Если (JrnHandle.IsValid())
633   Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(IasCache::JournalWrite)
635   Вызывает JrnHandle->Seek(Cursor)
636   Вызывает JrnHandle->Write((uint8*)(Entries.GetData()), Size)
637   Вызывает JrnHandle.Reset()
638   Обновляет Cursor операцией += с Size
641 Вызывает Entries.Reset()
642 Вызывает OpenJrnFile()
644 Возвращает Size
```

<a id="sym-1424238"></a>

## UE::IoStore::JournaledCache::FDiskCache::FDiskCache

Source/Runtime/Experimental/IoStore/OnDemand/Private/JournaledCache.cpp, строка 655 · prototype

```
UE::IoStore::JournaledCache::FDiskCache::FDiskCache(FString && Path,uint64 InMaxDataSize,uint32 InJournalSize,uint32 InJournalMagic)
```

[Разбор связанной реализации](symbols-1425.md#sym-1424256)

<a id="sym-1424239"></a>

## UE::IoStore::JournaledCache::FDiskCache::GetAilments

Source/Runtime/Experimental/IoStore/OnDemand/Private/JournaledCache.cpp, строка 656 · prototype

```
uint32 UE::IoStore::JournaledCache::FDiskCache::GetAilments() const
```

[Разбор связанной реализации](symbols-1425.md#sym-1424257)

<a id="sym-1424240"></a>

## UE::IoStore::JournaledCache::FDiskCache::OpenPhrase

Source/Runtime/Experimental/IoStore/OnDemand/Private/JournaledCache.cpp, строка 657 · prototype

```
FDiskPhrase UE::IoStore::JournaledCache::FDiskCache::OpenPhrase(uint32 DataSize)
```

[Разбор связанной реализации](symbols-1425.md#sym-1424259)

<a id="sym-1424241"></a>

## UE::IoStore::JournaledCache::FDiskCache::ClosePhrase

Source/Runtime/Experimental/IoStore/OnDemand/Private/JournaledCache.cpp, строка 658 · prototype

```
void UE::IoStore::JournaledCache::FDiskCache::ClosePhrase(FDiskPhrase && Phrase)
```

[Разбор связанной реализации](symbols-1425.md#sym-1424261)

<a id="sym-1424242"></a>

## UE::IoStore::JournaledCache::FDiskCache::Has

Source/Runtime/Experimental/IoStore/OnDemand/Private/JournaledCache.cpp, строка 659 · prototype

```
bool UE::IoStore::JournaledCache::FDiskCache::Has(uint64 Key) const
```

[Разбор связанной реализации](symbols-1425.md#sym-1424262)

<a id="sym-1424243"></a>

## UE::IoStore::JournaledCache::FDiskCache::Evict

Source/Runtime/Experimental/IoStore/OnDemand/Private/JournaledCache.cpp, строка 660 · prototype

```
bool UE::IoStore::JournaledCache::FDiskCache::Evict(uint64 Key)
```

[Разбор связанной реализации](symbols-1425.md#sym-1424263)

<a id="sym-1424244"></a>

## UE::IoStore::JournaledCache::FDiskCache::Materialize

Source/Runtime/Experimental/IoStore/OnDemand/Private/JournaledCache.cpp, строка 661 · prototype

```
EIoErrorCode UE::IoStore::JournaledCache::FDiskCache::Materialize(uint64 Key,FIoBuffer & Out,uint32 Offset=0) const
```

[Разбор связанной реализации](symbols-1425.md#sym-1424264)

<a id="sym-1424245"></a>

## UE::IoStore::JournaledCache::FDiskCache::Flush

Source/Runtime/Experimental/IoStore/OnDemand/Private/JournaledCache.cpp, строка 662 · prototype

```
int32 UE::IoStore::JournaledCache::FDiskCache::Flush()
```

[Разбор связанной реализации](symbols-1425.md#sym-1424268)

<a id="sym-1424246"></a>

## UE::IoStore::JournaledCache::FDiskCache::Drop

Source/Runtime/Experimental/IoStore/OnDemand/Private/JournaledCache.cpp, строка 663 · prototype

```
void UE::IoStore::JournaledCache::FDiskCache::Drop()
```

[Разбор связанной реализации](symbols-1425.md#sym-1424269)

<a id="sym-1424247"></a>

## UE::IoStore::JournaledCache::FDiskCache::RemainingUntilWrap

Source/Runtime/Experimental/IoStore/OnDemand/Private/JournaledCache.cpp, строка 664 · prototype

```
uint64 UE::IoStore::JournaledCache::FDiskCache::RemainingUntilWrap()
```

[Разбор связанной реализации](symbols-1425.md#sym-1424270)

<a id="sym-1424248"></a>

## UE::IoStore::JournaledCache::FDiskCache::DebugVisit

Source/Runtime/Experimental/IoStore/OnDemand/Private/JournaledCache.cpp, строка 665 · prototype

```
uint32 UE::IoStore::JournaledCache::FDiskCache::DebugVisit(void * Param,FDebugCacheEntry::Callback * Callback)
```

[Разбор связанной реализации](symbols-1425.md#sym-1424272)

<a id="sym-1424249"></a>

## UE::IoStore::JournaledCache::FDiskCache::UpdateMagicValue

Source/Runtime/Experimental/IoStore/OnDemand/Private/JournaledCache.cpp, строка 667 · prototype

```
void UE::IoStore::JournaledCache::FDiskCache::UpdateMagicValue(FDiskCache * Cache,uint32 MagicValue)
```

[Разбор связанной реализации](symbols-1425.md#sym-1424273)

<a id="sym-1424250"></a>

## UE::IoStore::JournaledCache::FDiskCache::OpenDataFile

Source/Runtime/Experimental/IoStore/OnDemand/Private/JournaledCache.cpp, строка 680 · prototype

```
void UE::IoStore::JournaledCache::FDiskCache::OpenDataFile()
```

[Разбор связанной реализации](symbols-1425.md#sym-1424258)

<a id="sym-1424251"></a>

## UE::IoStore::JournaledCache::FDiskCache::Wrap

Source/Runtime/Experimental/IoStore/OnDemand/Private/JournaledCache.cpp, строка 681 · prototype

```
void UE::IoStore::JournaledCache::FDiskCache::Wrap()
```

[Разбор связанной реализации](symbols-1425.md#sym-1424260)

<a id="sym-1424252"></a>

## UE::IoStore::JournaledCache::FDiskCache::Spam

Source/Runtime/Experimental/IoStore/OnDemand/Private/JournaledCache.cpp, строка 682 · prototype

```
void UE::IoStore::JournaledCache::FDiskCache::Spam()
```

[Разбор связанной реализации](symbols-1425.md#sym-1424271)

<a id="sym-1424253"></a>

## UE::IoStore::JournaledCache::FDiskCache::Insert

Source/Runtime/Experimental/IoStore/OnDemand/Private/JournaledCache.cpp, строка 683 · prototype

```
int64 UE::IoStore::JournaledCache::FDiskCache::Insert(uint64 DataBase,const FDataEntry & Entry)
```

[Разбор связанной реализации](symbols-1425.md#sym-1424265)

<a id="sym-1424254"></a>

## UE::IoStore::JournaledCache::FDiskCache::Insert

Source/Runtime/Experimental/IoStore/OnDemand/Private/JournaledCache.cpp, строка 684 · prototype

```
uint64 UE::IoStore::JournaledCache::FDiskCache::Insert(uint64 DataBase,const FDataEntry * Entries,uint32 EntryCount)
```

[Разбор связанной реализации](symbols-1425.md#sym-1424266)

<a id="sym-1424255"></a>

## UE::IoStore::JournaledCache::FDiskCache::Prune

Source/Runtime/Experimental/IoStore/OnDemand/Private/JournaledCache.cpp, строка 685 · prototype

```
void UE::IoStore::JournaledCache::FDiskCache::Prune(uint64 DataBase,uint32 Size)
```

[Разбор связанной реализации](symbols-1425.md#sym-1424267)

<a id="sym-1424256"></a>

## UE::IoStore::JournaledCache::FDiskCache::FDiskCache

Source/Runtime/Experimental/IoStore/OnDemand/Private/JournaledCache.cpp, строка 698 · function

```
UE::IoStore::JournaledCache::FDiskCache::FDiskCache(FString && Path,uint64 InMaxDataSize,uint32 InJournalSize,uint32 InJournalMagic)
```

AST · строки 698–711

```
699 Инициализирует — : BinPath(MoveTemp(Path)) , MaxDataSize(InMaxDataSize) , Journal(BinPath, InJournalSize, InJournalMagic)
703 Вызывает check(MaxDataSize >= HASH_CHECKSUM_SIZE)
706 Записывает в MaxDataSize значение (MaxDataSize - Journal.GetMaxSize()) & ~((1ull << 20) - 1)
708 Вызывает OpenDataFile()
710 Вызывает FOnDemandIoBackendStats::Get()->OnCacheSetMaxBytes(MaxDataSize)
```

<a id="sym-1424257"></a>

## UE::IoStore::JournaledCache::FDiskCache::GetAilments

Source/Runtime/Experimental/IoStore/OnDemand/Private/JournaledCache.cpp, строка 714 · function

```
uint32 UE::IoStore::JournaledCache::FDiskCache::GetAilments() const
```

AST · строки 714–722

```
716 Объявляет — uint32 Ret = Journal.GetAilments();
717 Если (!DataHandle.IsValid())
719   Обновляет Ret операцией |= с uint32(EAilments::NoDataHandle)
721 Возвращает Ret
```

<a id="sym-1424258"></a>

## UE::IoStore::JournaledCache::FDiskCache::OpenDataFile

Source/Runtime/Experimental/IoStore/OnDemand/Private/JournaledCache.cpp, строка 725 · function

```
void UE::IoStore::JournaledCache::FDiskCache::OpenDataFile()
```

AST · строки 725–731

```
727 Объявляет — IPlatformFile& Ipf = IPlatformFile::GetPlatformPhysical();
729 Операция — IFileHandle* Handle(Ipf.OpenWrite(*BinPath, true, true))
730 Вызывает DataHandle.Reset(Handle)
```

<a id="sym-1424259"></a>

## UE::IoStore::JournaledCache::FDiskCache::OpenPhrase

Source/Runtime/Experimental/IoStore/OnDemand/Private/JournaledCache.cpp, строка 734 · function

```
FDiskPhrase UE::IoStore::JournaledCache::FDiskCache::OpenPhrase(uint32 DataSize)
```

Возвращает результат Journal.OpenPhrase с аргументами DataSize. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 734–737

```
736 Возвращает Journal.OpenPhrase(DataSize)
```

<a id="sym-1424260"></a>

## UE::IoStore::JournaledCache::FDiskCache::Wrap

Source/Runtime/Experimental/IoStore/OnDemand/Private/JournaledCache.cpp, строка 740 · function

```
void UE::IoStore::JournaledCache::FDiskCache::Wrap()
```

AST · строки 740–745

```
742 Вызывает check(DataCursor >= MaxDataSize)
743 Записывает в OverRemoval значение 0
744 Записывает в DataCursor значение 0
```

<a id="sym-1424261"></a>

## UE::IoStore::JournaledCache::FDiskCache::ClosePhrase

Source/Runtime/Experimental/IoStore/OnDemand/Private/JournaledCache.cpp, строка 748 · function

```
void UE::IoStore::JournaledCache::FDiskCache::ClosePhrase(FDiskPhrase && Phrase)
```

AST · строки 748–794

```
750 Объявляет — int32 EntryCount = Phrase.GetEntryCount();
751 Если (Phrase.GetDataSize() == 0)
753   Вызывает Journal.ClosePhrase(MoveTemp(Phrase), 0)
754   Завершает вызов без значения
757 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(IasCache::ClosePhrase)
759 Если (!DataHandle.IsValid())
761   Вызывает Phrase.Drop()
762   Вызывает Journal.ClosePhrase(MoveTemp(Phrase), 0)
763   Завершает вызов без значения
766 Объявляет — uint32 WriteSize = Phrase.GetDataSize();
767 Вызывает check(DataCursor + WriteSize <= MaxDataSize)
769 Объявляет — bool bWriteOk;
771 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(IasCache::DataWrite)
772 Объявляет — const uint8* Buffer = Phrase.GetPhraseData();
773 Вызывает DataHandle->Seek(DataCursor)
774 Записывает в bWriteOk значение DataHandle->Write(Buffer, WriteSize)
777 Если (!bWriteOk)
779   Вызывает Phrase.Drop()
780   Вызывает Journal.ClosePhrase(MoveTemp(Phrase), 0)
781   Завершает вызов без значения
784 Вызывает FOnDemandIoBackendStats::Get()->OnCacheWriteBytes(WriteSize)
787 Объявляет — FWriteScopeLock _(Lock);
788 Вызывает Prune(DataCursor, WriteSize)
789 Вызывает Insert(DataCursor, Phrase.GetEntries(), EntryCount)
792 Вызывает Journal.ClosePhrase(MoveTemp(Phrase), DataCursor)
793 Обновляет DataCursor операцией += с WriteSize
```

<a id="sym-1424262"></a>

## UE::IoStore::JournaledCache::FDiskCache::Has

Source/Runtime/Experimental/IoStore/OnDemand/Private/JournaledCache.cpp, строка 797 · function

```
bool UE::IoStore::JournaledCache::FDiskCache::Has(uint64 Key) const
```

AST · строки 797–801

```
799 Объявляет — FReadScopeLock _(Lock);
800 Возвращает (DataMap.Find(Key) != nullptr)
```

<a id="sym-1424263"></a>

## UE::IoStore::JournaledCache::FDiskCache::Evict

Source/Runtime/Experimental/IoStore/OnDemand/Private/JournaledCache.cpp, строка 804 · function

```
bool UE::IoStore::JournaledCache::FDiskCache::Evict(uint64 Key)
```

AST · строки 804–824

```
806 Объявляет — FWriteScopeLock _(Lock);
808 Объявляет — FSetElementId Id = DataMap.FindId(Key);
809 Если (!Id.IsValidId())
811   Возвращает false
814 Объявляет — const TPair<uint64, FMapEntry>& Element = DataMap.Get(Id);
815 Обновляет MappedBytes операцией -= с Element.Value.Size
817 Вызывает FOnDemandIoBackendStats::Get()->OnCacheEvictedBytes(Element.Value.Size)
819 Вызывает DataMap.Remove(Id)
821 Вызывает FOnDemandIoBackendStats::Get()->OnCachePersistedBytes(MappedBytes, DataMap.Num())
823 Возвращает true
```

<a id="sym-1424264"></a>

## UE::IoStore::JournaledCache::FDiskCache::Materialize

Source/Runtime/Experimental/IoStore/OnDemand/Private/JournaledCache.cpp, строка 827 · function

```
EIoErrorCode UE::IoStore::JournaledCache::FDiskCache::Materialize(uint64 Key,FIoBuffer & Out,uint32 Offset) const
```

AST · строки 827–873

```
829 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(IasCache::Materialize_Disk)
831 Если (!DataHandle.IsValid())
833   Возвращает EIoErrorCode::FileNotOpen
836 Объявляет — uint32 ReadSize;
837 Объявляет — uint64 EntryDataCursor;
839 Объявляет — FReadScopeLock _(Lock);
841 Объявляет — const FMapEntry* Entry = DataMap.Find(Key);
842 Если (Entry == nullptr)
844   Возвращает EIoErrorCode::NotFound
847 Если (Offset > uint32(Entry->Size))
849   Возвращает EIoErrorCode::InvalidParameter
852 Записывает в ReadSize значение uint32(Entry->Size) - Offset
853 Записывает в EntryDataCursor значение Entry->DataCursor
856 Если (Out.GetData() == nullptr)
858   Записывает в Out значение FIoBuffer(ReadSize)
861 Записывает в ReadSize значение FMath::Min<uint32>(uint32(Out.GetSize()), ReadSize)
863 Если (EntryDataCursor + Offset + ReadSize > uint64(DataHandle->Size()))
865   Возвращает EIoErrorCode::ReadError
868 Вызывает TRACE_COUNTER_SET(IasReadCursor, EntryDataCursor + Offset)
870 Вызывает DataHandle->Seek(EntryDataCursor + Offset)
871 Объявляет — bool bOk = DataHandle->Read(Out.GetData(), ReadSize);
872 Возвращает bOk ? EIoErrorCode::Ok : EIoErrorCode::ReadError
```

<a id="sym-1424265"></a>

## UE::IoStore::JournaledCache::FDiskCache::Insert

Source/Runtime/Experimental/IoStore/OnDemand/Private/JournaledCache.cpp, строка 876 · function

```
int64 UE::IoStore::JournaledCache::FDiskCache::Insert(uint64 DataBase,const FDataEntry & Entry)
```

AST · строки 876–901

```
878 Если (Entry.Key == 0)
880   Возвращает 0
883 Если (Entry.Size == 0)
885   Объявляет — int64 Ret = 0;
886   Если (const FMapEntry* Existing = DataMap.Find(Entry.Key); Existing != nullptr)
888     Записывает в Ret значение -int64(Existing->Size)
891   Вызывает DataMap.Remove(Entry.Key)
892   Возвращает Ret
895 Объявляет — FMapEntry Value;
896 Записывает в Value.DataCursor значение DataBase + Entry.Offset
897 Вызывает check(Value.DataCursor < MaxDataSize)
898 Записывает в Value.Size значение Entry.Size
899 Вызывает DataMap.Add(Entry.Key, Value)
900 Возвращает Entry.Size
```

<a id="sym-1424266"></a>

## UE::IoStore::JournaledCache::FDiskCache::Insert

Source/Runtime/Experimental/IoStore/OnDemand/Private/JournaledCache.cpp, строка 904 · function

```
uint64 UE::IoStore::JournaledCache::FDiskCache::Insert(uint64 DataBase,const FDataEntry * Entries,uint32 EntryCount)
```

AST · строки 904–930

```
906 Объявляет — uint32 PartialBias = 0;
907 Если (EntryCount > 0)
909   Записывает в PartialBias значение Entries[0].Offset
912 Объявляет — int64 TotalSize = 0;
913 Цикл — for (uint32 i = 0; i < EntryCount; ++i)
915   Вызывает check(int64(DataBase - PartialBias) >= 0)
917   Объявляет — FDataEntry Entry = Entries[i];
918   Обновляет Entry.Offset операцией -= с PartialBias
920   Обновляет TotalSize операцией += с Insert(DataBase - PartialBias, Entry)
921   Записывает в PartialBias значение 0
924 Обновляет MappedBytes операцией += с TotalSize
927 Вызывает FOnDemandIoBackendStats::Get()->OnCachePersistedBytes(MappedBytes, DataMap.Num())
929 Возвращает MappedBytes
```

<a id="sym-1424267"></a>

## UE::IoStore::JournaledCache::FDiskCache::Prune

Source/Runtime/Experimental/IoStore/OnDemand/Private/JournaledCache.cpp, строка 933 · function

```
void UE::IoStore::JournaledCache::FDiskCache::Prune(uint64 DataBase,uint32 Size)
```

AST · строки 933–977

```
935 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(IasCache::Prune)
937 Объявляет — int32 BytesRemoved = OverRemoval;
938 Если (BytesRemoved >= int32(Size))
940   Обновляет OverRemoval операцией -= с Size
941   Завершает вызов без значения
943 Записывает в OverRemoval значение 0
945 Объявляет — int64 A[] = { int64(DataBase), int64(DataBase + Size) };
947 Объявляет — int64 Overage = 0;
948 Цикл — for (auto Iter = DataMap.CreateIterator(); Iter; ++Iter)
950   Объявляет — const FMapEntry& Candidate = Iter.Value();
952   Объявляет — int64 B[] = { int64(Candidate.DataCursor), int64(Candidate.DataCursor + Candidate.Size) };
957   Объявляет — int32 Outside = (B[0] >= A[1]) | (B[1] <= A[0]);
958   Если (Outside)
960     Переходит к следующей итерации — continue;
963   Объявляет — const int64 CandidateSize = Candidate.Size;
964   Вызывает Iter.RemoveCurrent()
966   Обновляет MappedBytes операцией -= с CandidateSize
967   Вызывает FOnDemandIoBackendStats::Get()->OnCacheEvictedBytes(CandidateSize)
969   Записывает в Overage значение FMath::Max(Overage, B[1] - A[1])
970   Обновляет BytesRemoved операцией += с int32(B[1] - B[0])
971   Если (BytesRemoved - Overage >= int32(Size))
973     Записывает в OverRemoval значение int32(Overage)
974     Выходит из ближайшего цикла или switch — break;
```

<a id="sym-1424268"></a>

## UE::IoStore::JournaledCache::FDiskCache::Flush

Source/Runtime/Experimental/IoStore/OnDemand/Private/JournaledCache.cpp, строка 980 · function

```
int32 UE::IoStore::JournaledCache::FDiskCache::Flush()
```

AST · строки 980–987

```
982 Вызывает DataHandle.Reset()
983 Объявляет — int32 Ret = Journal.Flush();
984 Вызывает Spam()
985 Вызывает OpenDataFile()
986 Возвращает Ret
```

<a id="sym-1424269"></a>

## UE::IoStore::JournaledCache::FDiskCache::Drop

Source/Runtime/Experimental/IoStore/OnDemand/Private/JournaledCache.cpp, строка 990 · function

```
void UE::IoStore::JournaledCache::FDiskCache::Drop()
```

AST · строки 990–1009

```
992 Вызывает UE_LOGF(LogIas, Display, "Dropping FDiskCache")
994 Вызывает DataHandle.Reset()
996 Объявляет — IPlatformFile& Ipf = IPlatformFile::GetPlatformPhysical();
997 Вызывает Ipf.DeleteFile(*BinPath)
999 Вызывает Journal.Drop()
1001 Записывает в DataCursor значение 0
1002 Записывает в OverRemoval значение 0
1003 Записывает в MappedBytes значение 0
1004 Вызывает DataMap.Reset()
1006 Вызывает FOnDemandIoBackendStats::Get()->OnCachePersistedBytes(MappedBytes, DataMap.Num())
1008 Вызывает OpenDataFile()
```

<a id="sym-1424270"></a>

## UE::IoStore::JournaledCache::FDiskCache::RemainingUntilWrap

Source/Runtime/Experimental/IoStore/OnDemand/Private/JournaledCache.cpp, строка 1012 · function

```
uint64 UE::IoStore::JournaledCache::FDiskCache::RemainingUntilWrap()
```

AST · строки 1012–1020

```
1014 Если (DataCursor >= MaxDataSize)
1016   Вызывает Wrap()
1019 Возвращает MaxDataSize - DataCursor
```

<a id="sym-1424271"></a>

## UE::IoStore::JournaledCache::FDiskCache::Spam

Source/Runtime/Experimental/IoStore/OnDemand/Private/JournaledCache.cpp, строка 1023 · function

```
void UE::IoStore::JournaledCache::FDiskCache::Spam()
```

AST · строки 1023–1035

```
1025 Объявляет — FReadScopeLock _(Lock);
1027 Вызывает UE_LOGF(LogIas, VeryVerbose, "JournaledCache: MappedKiB=%llu Entries=%d DataCur=%llu JournalCur=%u Marker=%u)", (MappedBytes >> 10), DataMap.Num(), DataCursor, Journal.GetCursor(), Journal.GetMarker() )
```

<a id="sym-1424272"></a>

## UE::IoStore::JournaledCache::FDiskCache::DebugVisit

Source/Runtime/Experimental/IoStore/OnDemand/Private/JournaledCache.cpp, строка 1038 · function

```
uint32 UE::IoStore::JournaledCache::FDiskCache::DebugVisit(void * Param,FDebugCacheEntry::Callback * Callback)
```

AST · строки 1038–1050

```
1040 Объявляет — FReadScopeLock _(Lock);
1042 Объявляет — FDebugCacheEntry Out = {};
1043 Перебор — for (const auto& Entry : DataMap)
1045   Записывает в Out.Key значение Entry.Key
1046   Записывает в Out.Size значение Entry.Value.Size
1047   Вызывает Callback(Param, Out)
1049 Возвращает DataMap.Num()
```

<a id="sym-1424273"></a>

## UE::IoStore::JournaledCache::FDiskCache::UpdateMagicValue

Source/Runtime/Experimental/IoStore/OnDemand/Private/JournaledCache.cpp, строка 1053 · function

```
void UE::IoStore::JournaledCache::FDiskCache::UpdateMagicValue(FDiskCache * Cache,uint32 MagicValue)
```

AST · строки 1053–1081

```
1055 Вызывает check(Cache != nullptr)
1058 Если (Cache->Journal.DoesMagicSeedMatch(MagicValue))
1060   Завершает вызов без значения
1063 Вызывает UE_LOGF(LogIas, Display, "JournaledCache: A new magic value (%u) has been set, reloading the cache from disk...", MagicValue)
1066 Объявляет — FString Path = MoveTemp(Cache->BinPath);
1067 Объявляет — const uint64 MaxDataSize = Cache->MaxDataSize;
1068 Объявляет — const uint32 JournalMaxSize = Cache->Journal.GetMaxSize();
1071 Вызывает Cache->~FDiskCache()
1074 Вызывает FOnDemandIoBackendStats::Get()->OnCachePersistedBytes(0, 0)
1077 Операция — new (Cache) FDiskCache(MoveTemp(Path), MaxDataSize, JournalMaxSize, MagicValue)
1078 Вызывает LoadCache(*Cache)
1080 Вызывает UE_LOGF(LogIas, Display, "JournaledCache: Cache has been reloaded with the new magic value")
```

<a id="sym-1424274"></a>

## UE::IoStore::JournaledCache::LoadCache

Source/Runtime/Experimental/IoStore/OnDemand/Private/JournaledCache.cpp, строка 1086 · function

```
int32 UE::IoStore::JournaledCache::LoadCache(FDiskCache & DiskCache)
```

AST с фрагментами · строки 1086–1385

```
1088 Объявляет — FWriteScopeLock _(DiskCache.Lock);
1090 Объявляет — FDiskJournal& Journal = DiskCache.Journal;
1092 Объявляет — uint32 DataSize = 0;
1093 Объявляет — TUniquePtr<uint8[]> Data;
1095 Если (auto& Handle = Journal.JrnHandle; Handle.IsValid())
1097   Записывает в DataSize значение uint32(Handle->Size())
1098   Если (DataSize == 0)
1100     Возвращает 0
1103   Записывает в Data значение TUniquePtr<uint8[]>(new uint8[DataSize])
1104   Вызывает Handle->Seek(0)
1105   Если (!Handle->Read(Data.Get(), DataSize))
1107     Вызывает UE_LOGF(LogIas, Error, "JournaledCache: failed reading journal")
1111 Если (DataSize == 0)
1113   Возвращает 0
1116 Вызывает UE_LOGF(LogIas, VeryVerbose, "JournaledCache: %u byte journal found", DataSize)
1118 Объявляет — uint64 BootTimestamp = FPlatformTime::Cycles64();
1119 Операция — ON_SCOPE_EXIT { BootTimestamp = FPlatformTime::Cycles64() - BootTimestamp
1122 Объявляет — uint64 TimeMs = uint64(FPlatformTime::ToMilliseconds64(BootTimestamp));
1123 Вызывает FOnDemandIoBackendStats::Get()->OnCacheBootMs(TimeMs)
```

<a id="sym-1424275"></a>

## UE::IoStore::JournaledCache::LoadCache::__anonbbadf1b10302

Source/Runtime/Experimental/IoStore/OnDemand/Private/JournaledCache.cpp, строка 1134 · function

```
UE::IoStore::JournaledCache::LoadCache::__anonbbadf1b10302(const void* Address)
```

Лямбда AST · строки 1134–1136

```
1133 Захват лямбды — [&Data, DataSize]
1135 Возвращает (UPTRINT(Address) - UPTRINT(Data.Get())) > DataSize
```

<a id="sym-1424276"></a>

## UE::IoStore::JournaledCache::LoadCache::__anonbbadf1b10402

Source/Runtime/Experimental/IoStore/OnDemand/Private/JournaledCache.cpp, строка 1140 · function

```
const uint8 * UE::IoStore::JournaledCache::LoadCache::__anonbbadf1b10402(const uint8* Cursor, FParagraph& Out)
```

Лямбда AST · строки 1140–1180

```
1139 Захват лямбды — [&IsOob, Magic]
1142 Если (IsOob(Cursor + sizeof(FPhraseDesc)))
1144   Возвращает nullptr
1147 Объявляет — const auto* Header = (FPhraseDesc*)Cursor;
1148 Если (Header->Magic != Magic)
1150   Возвращает nullptr
1153 Обновляет Cursor операцией += с sizeof(FPhraseDesc)
1155 Объявляет — const auto* FirstEntry = Header->Entries;
1156 Если (IsOob(Cursor + sizeof(FDataEntry)))
1158   Возвращает nullptr
1161 Объявляет — const uint32 BytesToConsume = sizeof(FDataEntry) * (FirstEntry->EntryCount);
1162 Если (IsOob(Cursor + BytesToConsume))
1164   Возвращает nullptr
1167 Обновляет Cursor операцией += с BytesToConsume
1169 Объявляет — const auto* LastEntry = (FDataEntry*)Cursor - 1;
1170 Если (LastEntry->EntryCount != FirstEntry->EntryCount)
1172   Возвращает nullptr
1175 Записывает в Out.Phrase значение Header
1176 Записывает в Out.EntryCount значение uint32(LastEntry->EntryCount)
1177 Записывает в Out.DataSize значение uint32(LastEntry->Offset + LastEntry->Size)
1179 Возвращает Cursor
```

<a id="sym-1424277"></a>

## UE::IoStore::JournaledCache::LoadCache::__anonbbadf1b10502

Source/Runtime/Experimental/IoStore/OnDemand/Private/JournaledCache.cpp, строка 1233 · function

```
UE::IoStore::JournaledCache::LoadCache::__anonbbadf1b10502( const FParagraph& Lhs, const FParagraph& Rhs)
```

Лямбда AST с фрагментами · строки 1233–1240

```
1230 Захват лямбды — []
1234 Объявляет — const auto L = Lhs.Phrase->Marker;
1235 Объявляет — const auto R = Rhs.Phrase->Marker;
1236 Операция — enum : uint32 { LowQuarter = 1u << 30, HighQuarter = 3u << 30 }
1237 Объявляет — int32 Wrap = (L < LowQuarter) & (R >= HighQuarter);
1238 Обновляет Wrap операцией |= с (R < LowQuarter) & (L >= HighQuarter)
1239 Возвращает (L < R) != Wrap
```

<a id="sym-1424278"></a>

## UE::IoStore::JournaledCache::LoadCache::__anonbbadf1b10702

Source/Runtime/Experimental/IoStore/OnDemand/Private/JournaledCache.cpp, строка 1282 · function

```
UE::IoStore::JournaledCache::LoadCache::__anonbbadf1b10702(uint64 Cursor, uint32& OutHash, uint32 MaxHashSize, uint32 Seed)
```

Лямбда AST · строки 1282–1298

```
1281 Захват лямбды — [File]
1283 Если (Cursor + MaxHashSize > uint64(File->Size()))
1285   Возвращает false
1288 Вызывает File->Seek(Cursor)
1290 Объявляет — const uint32 HashSize = FMath::Min(HASH_CHECKSUM_SIZE, MaxHashSize);
1291 Объявляет — uint8 Buffer[HASH_CHECKSUM_SIZE];
1292 Если (const bool Result = File->Read(Buffer, HashSize))
1294   Записывает в OutHash значение FDiskJournal::HashBytes(Buffer, HashSize, Seed)
1295   Возвращает true
1297 Возвращает false
```

<a id="sym-1424279"></a>

## UE::IoStore::JournaledCache::FCache::FCache

Source/Runtime/Experimental/IoStore/OnDemand/Private/JournaledCache.cpp, строка 1401 · prototype

```
UE::IoStore::JournaledCache::FCache::FCache(FConfig && Config)
```

[Разбор связанной реализации](symbols-1425.md#sym-1424293)

<a id="sym-1424280"></a>

## UE::IoStore::JournaledCache::FCache::GetAilments

Source/Runtime/Experimental/IoStore/OnDemand/Private/JournaledCache.cpp, строка 1402 · prototype

```
uint32 UE::IoStore::JournaledCache::FCache::GetAilments() const
```

[Разбор связанной реализации](symbols-1425.md#sym-1424294)

<a id="sym-1424281"></a>

## UE::IoStore::JournaledCache::FCache::Load

Source/Runtime/Experimental/IoStore/OnDemand/Private/JournaledCache.cpp, строка 1403 · prototype

```
bool UE::IoStore::JournaledCache::FCache::Load()
```

[Разбор связанной реализации](symbols-1425.md#sym-1424295)

<a id="sym-1424282"></a>

## UE::IoStore::JournaledCache::FCache::Drop

Source/Runtime/Experimental/IoStore/OnDemand/Private/JournaledCache.cpp, строка 1404 · prototype

```
void UE::IoStore::JournaledCache::FCache::Drop()
```

[Разбор связанной реализации](symbols-1425.md#sym-1424296)

<a id="sym-1424283"></a>

## UE::IoStore::JournaledCache::FCache::GetDemand

Source/Runtime/Experimental/IoStore/OnDemand/Private/JournaledCache.cpp, строка 1405 · prototype

```
uint32 UE::IoStore::JournaledCache::FCache::GetDemand() const
```

[Разбор связанной реализации](symbols-1425.md#sym-1424297)

<a id="sym-1424284"></a>

## UE::IoStore::JournaledCache::FCache::Has

Source/Runtime/Experimental/IoStore/OnDemand/Private/JournaledCache.cpp, строка 1406 · prototype

```
bool UE::IoStore::JournaledCache::FCache::Has(uint64 Key) const
```

[Разбор связанной реализации](symbols-1425.md#sym-1424298)

<a id="sym-1424285"></a>

## UE::IoStore::JournaledCache::FCache::Get

Source/Runtime/Experimental/IoStore/OnDemand/Private/JournaledCache.cpp, строка 1407 · prototype

```
FGetToken UE::IoStore::JournaledCache::FCache::Get(uint64 Key,FIoBuffer & OutData) const
```

[Разбор связанной реализации](symbols-1425.md#sym-1424299)

<a id="sym-1424286"></a>

## UE::IoStore::JournaledCache::FCache::Put

Source/Runtime/Experimental/IoStore/OnDemand/Private/JournaledCache.cpp, строка 1408 · prototype

```
bool UE::IoStore::JournaledCache::FCache::Put(uint64 Key,FIoBuffer & Data)
```

[Разбор связанной реализации](symbols-1425.md#sym-1424300)

<a id="sym-1424287"></a>

## UE::IoStore::JournaledCache::FCache::Evict

Source/Runtime/Experimental/IoStore/OnDemand/Private/JournaledCache.cpp, строка 1409 · prototype

```
bool UE::IoStore::JournaledCache::FCache::Evict(uint64 Key)
```

[Разбор связанной реализации](symbols-1425.md#sym-1424301)

<a id="sym-1424288"></a>

## UE::IoStore::JournaledCache::FCache::Materialize

Source/Runtime/Experimental/IoStore/OnDemand/Private/JournaledCache.cpp, строка 1410 · prototype

```
EIoErrorCode UE::IoStore::JournaledCache::FCache::Materialize(FGetToken Token,FIoBuffer & OutData,uint32 Offset=0) const
```

[Разбор связанной реализации](symbols-1425.md#sym-1424302)

<a id="sym-1424289"></a>

## UE::IoStore::JournaledCache::FCache::Flush

Source/Runtime/Experimental/IoStore/OnDemand/Private/JournaledCache.cpp, строка 1411 · prototype

```
uint32 UE::IoStore::JournaledCache::FCache::Flush()
```

[Разбор связанной реализации](symbols-1425.md#sym-1424303)

<a id="sym-1424290"></a>

## UE::IoStore::JournaledCache::FCache::WriteMemToDisk

Source/Runtime/Experimental/IoStore/OnDemand/Private/JournaledCache.cpp, строка 1412 · prototype

```
uint32 UE::IoStore::JournaledCache::FCache::WriteMemToDisk(int32 Allowance)
```

[Разбор связанной реализации](symbols-1425.md#sym-1424304)

<a id="sym-1424291"></a>

## UE::IoStore::JournaledCache::FCache::DebugVisit

Source/Runtime/Experimental/IoStore/OnDemand/Private/JournaledCache.cpp, строка 1413 · prototype

```
uint32 UE::IoStore::JournaledCache::FCache::DebugVisit(void * Param,FDebugCacheEntry::Callback * Callback)
```

[Разбор связанной реализации](symbols-1425.md#sym-1424305)

<a id="sym-1424292"></a>

## UE::IoStore::JournaledCache::FCache::UpdateMagicValue

Source/Runtime/Experimental/IoStore/OnDemand/Private/JournaledCache.cpp, строка 1415 · prototype

```
void UE::IoStore::JournaledCache::FCache::UpdateMagicValue(uint32 MagicValue)
```

[Разбор связанной реализации](symbols-1425.md#sym-1424306)

<a id="sym-1424293"></a>

## UE::IoStore::JournaledCache::FCache::FCache

Source/Runtime/Experimental/IoStore/OnDemand/Private/JournaledCache.cpp, строка 1433 · function

```
UE::IoStore::JournaledCache::FCache::FCache(FConfig && Config)
```

AST · строки 1433–1441

```
1434 Инициализирует — : MemCache(Config.MemoryQuota) , DiskCache(MoveTemp(Config.Path), Config.DiskQuota, Config.JournalQuota, Config.JournalMagic)
1437 Если (Config.DropCache)
1439   Вызывает DiskCache.Drop()
```

<a id="sym-1424294"></a>

## UE::IoStore::JournaledCache::FCache::GetAilments

Source/Runtime/Experimental/IoStore/OnDemand/Private/JournaledCache.cpp, строка 1444 · function

```
uint32 UE::IoStore::JournaledCache::FCache::GetAilments() const
```

AST · строки 1444–1449

```
1446 Объявляет — uint32 Ret = 0;
1447 Обновляет Ret операцией |= с DiskCache.GetAilments()
1448 Возвращает Ret
```

<a id="sym-1424295"></a>

## UE::IoStore::JournaledCache::FCache::Load

Source/Runtime/Experimental/IoStore/OnDemand/Private/JournaledCache.cpp, строка 1452 · function

```
bool UE::IoStore::JournaledCache::FCache::Load()
```

AST · строки 1452–1461

```
1454 Объявляет — int32 Result = LoadCache(DiskCache);
1455 Если (Result < 0)
1457   Вызывает Drop()
1460 Возвращает Result > 0
```

<a id="sym-1424296"></a>

## UE::IoStore::JournaledCache::FCache::Drop

Source/Runtime/Experimental/IoStore/OnDemand/Private/JournaledCache.cpp, строка 1464 · function

```
void UE::IoStore::JournaledCache::FCache::Drop()
```

AST · строки 1464–1474

```
1466 Вызывает DiskCache.Drop()
1469 Объявляет — FWriteScopeLock _(MemLock);
1470 Вызывает MemCache.Drop()
1473 Записывает в Partial значение FPartial()
```

<a id="sym-1424297"></a>

## UE::IoStore::JournaledCache::FCache::GetDemand

Source/Runtime/Experimental/IoStore/OnDemand/Private/JournaledCache.cpp, строка 1477 · function

```
uint32 UE::IoStore::JournaledCache::FCache::GetDemand() const
```

Возвращает результат Demand.load с аргументами std::memory_order_relaxed. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1477–1480

```
1479 Возвращает Demand.load(std::memory_order_relaxed)
```

<a id="sym-1424298"></a>

## UE::IoStore::JournaledCache::FCache::Has

Source/Runtime/Experimental/IoStore/OnDemand/Private/JournaledCache.cpp, строка 1483 · function

```
bool UE::IoStore::JournaledCache::FCache::Has(uint64 Key) const
```

AST · строки 1483–1494

```
1485 Вызывает check(Key)
1487 Если (DiskCache.Has(Key))
1489   Возвращает true
1492 Объявляет — FReadScopeLock _(MemLock);
1493 Возвращает (MemCache.Get(Key) != nullptr) || (Partial.Key == Key)
```

<a id="sym-1424299"></a>

## UE::IoStore::JournaledCache::FCache::Get

Source/Runtime/Experimental/IoStore/OnDemand/Private/JournaledCache.cpp, строка 1497 · function

```
FCache::FGetToken UE::IoStore::JournaledCache::FCache::Get(uint64 Key,FIoBuffer & OutData) const
```

AST · строки 1497–1540

```
1499 Вызывает check(Key)
1502 Если (DiskCache.Has(Key))
1504   Возвращает FGetToken(Key)
1509 Объявляет — FReadScopeLock _(MemLock);
1511 Если (CloneCachedIOBufferData > 0)
1514   Если (Partial.Key == Key)
1516     Записывает в OutData значение FIoBuffer(FIoBuffer::Clone, Partial.Data.Data(), Partial.Data.GetSize())
1518   Иначе
1518     Если (const FIoBuffer* Data = MemCache.Get(Key); Data != nullptr)
1520       Записывает в OutData значение FIoBuffer(FIoBuffer::Clone, Data->Data(), Data->GetSize())
1521       Вызывает FOnDemandIoBackendStats::Get()->OnCacheGet(OutData.GetSize(), ECacheType::Memory)
1524 Иначе
1526   Если (const FIoBuffer* Data = MemCache.Get(Key); Data != nullptr)
1528     Записывает в OutData значение *Data
1529     Вызывает FOnDemandIoBackendStats::Get()->OnCacheGet(OutData.GetSize(), ECacheType::Memory)
1532   Если (Partial.Key == Key)
1534     Записывает в OutData значение Partial.Data
1539 Возвращает 0
```

<a id="sym-1424300"></a>

## UE::IoStore::JournaledCache::FCache::Put

Source/Runtime/Experimental/IoStore/OnDemand/Private/JournaledCache.cpp, строка 1543 · function

```
bool UE::IoStore::JournaledCache::FCache::Put(uint64 Key,FIoBuffer & Data)
```

AST · строки 1543–1554

```
1545 Объявляет — FIoBuffer Cloned = Data;
1546 Объявляет — FWriteScopeLock _(MemLock);
1547 Объявляет — bool Ok = MemCache.Put(Key, MoveTemp(Cloned));
1548 Если (Ok)
1550   Объявляет — uint32 NewDemand = MemCache.GetDemand();
1551   Вызывает Demand.store(NewDemand, std::memory_order_relaxed)
1553 Возвращает Ok
```

<a id="sym-1424301"></a>

## UE::IoStore::JournaledCache::FCache::Evict

Source/Runtime/Experimental/IoStore/OnDemand/Private/JournaledCache.cpp, строка 1557 · function

```
bool UE::IoStore::JournaledCache::FCache::Evict(uint64 Key)
```

AST · строки 1557–1572

```
1559 Объявляет — bool Ok = DiskCache.Evict(Key);
1561 Объявляет — FWriteScopeLock _(MemLock);
1562 Обновляет Ok операцией |= с MemCache.Evict(Key, Ok)
1565 Если (Partial.Key == Key)
1567   Записывает в Partial значение FPartial()
1568   Записывает в Ok значение true
1571 Возвращает (Ok != 0)
```

<a id="sym-1424302"></a>

## UE::IoStore::JournaledCache::FCache::Materialize

Source/Runtime/Experimental/IoStore/OnDemand/Private/JournaledCache.cpp, строка 1575 · function

```
EIoErrorCode UE::IoStore::JournaledCache::FCache::Materialize(FGetToken Token,FIoBuffer & OutData,uint32 Offset) const
```

AST · строки 1575–1585

```
1577 Объявляет — uint64 Key = Token;
1578 Объявляет — EIoErrorCode Ret = DiskCache.Materialize(Key, OutData, Offset);
1579 Если (Ret == EIoErrorCode::Ok)
1581   Вызывает FOnDemandIoBackendStats::Get()->OnCacheGet(OutData.GetSize(), ECacheType::Disk)
1584 Возвращает Ret
```

<a id="sym-1424303"></a>

## UE::IoStore::JournaledCache::FCache::Flush

Source/Runtime/Experimental/IoStore/OnDemand/Private/JournaledCache.cpp, строка 1588 · function

```
uint32 UE::IoStore::JournaledCache::FCache::Flush()
```

Возвращает результат DiskCache.Flush без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1588–1591

```
1590 Возвращает DiskCache.Flush()
```

<a id="sym-1424304"></a>

## UE::IoStore::JournaledCache::FCache::WriteMemToDisk

Source/Runtime/Experimental/IoStore/OnDemand/Private/JournaledCache.cpp, строка 1594 · function

```
uint32 UE::IoStore::JournaledCache::FCache::WriteMemToDisk(int32 Allowance)
```

AST · строки 1594–1692

```
1596 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(IasCache::Flush_MemCache)
1598 Объявляет — bool bEof = false;
1599 Если (int64 UntilWrap = DiskCache.RemainingUntilWrap(); UntilWrap <= int64(Allowance))
1601   Записывает в bEof значение true
1602   Записывает в Allowance значение int32(UntilWrap)
1605 Объявляет — uint32 PartialBias = 0;
1606 Объявляет — FMemCache::PeelItems PeelItems;
1607 Объявляет — int32 WriteSize = 0;
1609 Объявляет — FWriteScopeLock _(MemLock);
1613 Если (Partial.Key)
1615   Объявляет — FMemoryView View = Partial.Data.GetView();
1616   Записывает в View значение View.Mid(Partial.Cursor, Allowance)
1618   Объявляет — uint32 ViewSize = uint32(View.GetSize());
1619   Обновляет Partial.Cursor операцией += с ViewSize
1620   Обновляет WriteSize операцией += с ViewSize
1622   Объявляет — FMemCache::FItem PeelItem = { .Key = 0, .Data = FIoBuffer(View, Partial.Data), };
1626   Если (Partial.Cursor >= uint32(Partial.Data.GetSize()))
1628     Записывает в PeelItem.Key значение Partial.Key
1629     Записывает в PartialBias значение uint32(Partial.Data.GetSize()) - ViewSize
1630     Записывает в Partial значение FPartial()
1632   Иначе
1632     Если (bEof)
1634       Записывает в Partial.Cursor значение 0
1636   Вызывает PeelItems.Push(PeelItem)
1640 Если (WriteSize < Allowance)
1642   Обновляет WriteSize операцией += с MemCache.Peel(Allowance - WriteSize, PeelItems)
1644   Объявляет — uint32 NewDemand = MemCache.GetDemand();
1645   Вызывает Demand.store(NewDemand, std::memory_order_relaxed)
1652 Если (int32 Overshoot = WriteSize - Allowance; Overshoot > 0)
1654   Объявляет — auto [Key, Data] = PeelItems.Pop();
1656   Объявляет — int32 PartialSize = int32(Data.GetSize()) - Overshoot;
1657   Объявляет — const FMemoryView PartialSlice = Data.GetView().Left(PartialSize);
1658   Вызывает PeelItems.Push(FMemCache::FItem{0, FIoBuffer(PartialSlice, Data)})
1660   Обновляет WriteSize операцией -= с Overshoot
1662   Объявляет — uint32 Cursor = bEof ? 0 : PartialSize;
1663   Записывает в Partial значение FPartial{Key, MoveTemp(Data), uint32(Cursor)}
1667 Вызывает check(WriteSize >= 0 && WriteSize <= Allowance)
1668 Объявляет — FDiskPhrase Phrase = DiskCache.OpenPhrase(WriteSize);
1669 Объявляет — int32 PeelIndex = -1;
1670 Цикл — for (int32 i = 0, n = PeelItems.Num(); i < n; ++i)
1672   Объявляет — auto& [Key, Data] = PeelItems[i];
1673   Вызывает check(Key || i == (PeelItems.Num() - 1))
1674   Если (Phrase.GetRemainingEntries() < 1 || !Phrase.Add(Key, MoveTemp(Data), PartialBias))
1676     Записывает в PeelIndex значение i
1677     Выходит из ближайшего цикла или switch — break;
1679   Записывает в PartialBias значение 0
1682 Если (PeelIndex >= 0)
1686   Записывает в WriteSize значение Phrase.GetDataSize()
1689 Вызывает DiskCache.ClosePhrase(MoveTemp(Phrase))
1691 Возвращает WriteSize
```

<a id="sym-1424305"></a>

## UE::IoStore::JournaledCache::FCache::DebugVisit

Source/Runtime/Experimental/IoStore/OnDemand/Private/JournaledCache.cpp, строка 1695 · function

```
uint32 UE::IoStore::JournaledCache::FCache::DebugVisit(void * Param,FDebugCacheEntry::Callback * Callback)
```

AST · строки 1695–1707

```
1697 Объявляет — FReadScopeLock _(MemLock);
1698 Объявляет — uint32 Count = 0;
1699 Обновляет Count операцией += с MemCache.DebugVisit(Param, Callback)
1700 Обновляет Count операцией += с DiskCache.DebugVisit(Param, Callback)
1701 Если (Partial.Key)
1703   Операция — Count++
1704   Вызывает Callback(Param, {Partial.Key, uint32(Partial.Data.GetSize()), 1})
1706 Возвращает Count
```

<a id="sym-1424306"></a>

## UE::IoStore::JournaledCache::FCache::UpdateMagicValue

Source/Runtime/Experimental/IoStore/OnDemand/Private/JournaledCache.cpp, строка 1710 · function

```
void UE::IoStore::JournaledCache::FCache::UpdateMagicValue(uint32 MagicValue)
```

Передаёт управление FDiskCache::UpdateMagicValue с аргументами &DiskCache, MagicValue. Сам вызов записан как отдельная инструкция.

AST · строки 1710–1713

```
1712 Вызывает FDiskCache::UpdateMagicValue(&DiskCache, MagicValue)
```

<a id="sym-1424307"></a>

## UE::IoStore::JournaledCache::FServiceThread::FReadSink::OnRead

Source/Runtime/Experimental/IoStore/OnDemand/Private/JournaledCache.cpp, строка 1725 · prototype

```
void UE::IoStore::JournaledCache::FServiceThread::FReadSink::OnRead(const FReadResult * Results,int32 Num)
```

Явное объявление · строки 1725–1725

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1424308"></a>

## UE::IoStore::JournaledCache::FServiceThread::Get

Source/Runtime/Experimental/IoStore/OnDemand/Private/JournaledCache.cpp, строка 1737 · prototype

```
FServiceThread & UE::IoStore::JournaledCache::FServiceThread::Get()
```

[Разбор связанной реализации](symbols-1425.md#sym-1424327)

<a id="sym-1424309"></a>

## UE::IoStore::JournaledCache::FServiceThread::~FServiceThread

Source/Runtime/Experimental/IoStore/OnDemand/Private/JournaledCache.cpp, строка 1738 · prototype

```
UE::IoStore::JournaledCache::FServiceThread::~FServiceThread()
```

[Разбор связанной реализации](symbols-1425.md#sym-1424328)

<a id="sym-1424310"></a>

## UE::IoStore::JournaledCache::FServiceThread::RegisterCache

Source/Runtime/Experimental/IoStore/OnDemand/Private/JournaledCache.cpp, строка 1739 · prototype

```
void UE::IoStore::JournaledCache::FServiceThread::RegisterCache(TUniquePtr<FCache> Cache)
```

[Разбор связанной реализации](symbols-1425.md#sym-1424330)

<a id="sym-1424311"></a>

## UE::IoStore::JournaledCache::FServiceThread::UnregisterCache

Source/Runtime/Experimental/IoStore/OnDemand/Private/JournaledCache.cpp, строка 1740 · prototype

```
void UE::IoStore::JournaledCache::FServiceThread::UnregisterCache(FCache * Cache)
```

[Разбор связанной реализации](symbols-1425.md#sym-1424331)

<a id="sym-1424312"></a>

## UE::IoStore::JournaledCache::FServiceThread::SetGovernor

Source/Runtime/Experimental/IoStore/OnDemand/Private/JournaledCache.cpp, строка 1741 · prototype

```
void UE::IoStore::JournaledCache::FServiceThread::SetGovernor(FDiskCacheGovernor * Governor)
```

[Разбор связанной реализации](symbols-1425.md#sym-1424332)

<a id="sym-1424313"></a>

## UE::IoStore::JournaledCache::FServiceThread::ClaimReadId

Source/Runtime/Experimental/IoStore/OnDemand/Private/JournaledCache.cpp, строка 1742 · prototype

```
uint32 UE::IoStore::JournaledCache::FServiceThread::ClaimReadId()
```

[Разбор связанной реализации](symbols-1425.md#sym-1424333)

<a id="sym-1424314"></a>

## UE::IoStore::JournaledCache::FServiceThread::BeginRead

Source/Runtime/Experimental/IoStore/OnDemand/Private/JournaledCache.cpp, строка 1743 · prototype

```
void UE::IoStore::JournaledCache::FServiceThread::BeginRead(const FCache * Cache,const FReadRequest & Request)
```

[Разбор связанной реализации](symbols-1425.md#sym-1424334)

<a id="sym-1424315"></a>

## UE::IoStore::JournaledCache::FServiceThread::CancelRead

Source/Runtime/Experimental/IoStore/OnDemand/Private/JournaledCache.cpp, строка 1744 · prototype

```
void UE::IoStore::JournaledCache::FServiceThread::CancelRead(const FIoBuffer * GivenDest)
```

[Разбор связанной реализации](symbols-1425.md#sym-1424335)

<a id="sym-1424316"></a>

## UE::IoStore::JournaledCache::FServiceThread::Drop

Source/Runtime/Experimental/IoStore/OnDemand/Private/JournaledCache.cpp, строка 1745 · prototype

```
void UE::IoStore::JournaledCache::FServiceThread::Drop()
```

[Разбор связанной реализации](symbols-1425.md#sym-1424336)

<a id="sym-1424317"></a>

## UE::IoStore::JournaledCache::FServiceThread::UpdateMagicValue

Source/Runtime/Experimental/IoStore/OnDemand/Private/JournaledCache.cpp, строка 1746 · prototype

```
void UE::IoStore::JournaledCache::FServiceThread::UpdateMagicValue(FCache * Cache,uint32 MagicValue)
```

[Разбор связанной реализации](symbols-1425.md#sym-1424337)

<a id="sym-1424318"></a>

## UE::IoStore::JournaledCache::FServiceThread::FWork::TField::operator =

Source/Runtime/Experimental/IoStore/OnDemand/Private/JournaledCache.cpp, строка 1764 · function

```
void UE::IoStore::JournaledCache::FServiceThread::FWork::TField::operator =(auto In)
```

AST · строки 1764–1764

```
1764 Вызывает ::memcpy(Value, &In, sizeof(Value))
```

<a id="sym-1424319"></a>

## UE::IoStore::JournaledCache::FServiceThread::FWork::TField::operator Type

Source/Runtime/Experimental/IoStore/OnDemand/Private/JournaledCache.cpp, строка 1765 · function

```
UE::IoStore::JournaledCache::FServiceThread::FWork::TField::operator Type() const
```

Границы Ctags · строки 1765–1765

```
1765 Объявляет — Type Ret;
1765 Вызывает ::memcpy(&Ret, Value, sizeof(Ret))
1765 Возвращает Ret
```

<a id="sym-1424320"></a>

## UE::IoStore::JournaledCache::FServiceThread::StartThread

Source/Runtime/Experimental/IoStore/OnDemand/Private/JournaledCache.cpp, строка 1786 · prototype

```
void UE::IoStore::JournaledCache::FServiceThread::StartThread()
```

[Разбор связанной реализации](symbols-1425.md#sym-1424338)

<a id="sym-1424321"></a>

## UE::IoStore::JournaledCache::FServiceThread::Update

Source/Runtime/Experimental/IoStore/OnDemand/Private/JournaledCache.cpp, строка 1787 · prototype

```
int32 UE::IoStore::JournaledCache::FServiceThread::Update()
```

[Разбор связанной реализации](symbols-1425.md#sym-1424341)

<a id="sym-1424322"></a>

## UE::IoStore::JournaledCache::FServiceThread::UpdateCache

Source/Runtime/Experimental/IoStore/OnDemand/Private/JournaledCache.cpp, строка 1788 · prototype

```
uint32 UE::IoStore::JournaledCache::FServiceThread::UpdateCache(FCache * Cache)
```

[Разбор связанной реализации](symbols-1425.md#sym-1424343)

<a id="sym-1424323"></a>

## UE::IoStore::JournaledCache::FServiceThread::Run

Source/Runtime/Experimental/IoStore/OnDemand/Private/JournaledCache.cpp, строка 1789 · prototype

```
uint32 UE::IoStore::JournaledCache::FServiceThread::Run()
```

[Разбор связанной реализации](symbols-1425.md#sym-1424339)

<a id="sym-1424324"></a>

## UE::IoStore::JournaledCache::FServiceThread::Stop

Source/Runtime/Experimental/IoStore/OnDemand/Private/JournaledCache.cpp, строка 1790 · prototype

```
void UE::IoStore::JournaledCache::FServiceThread::Stop()
```

[Разбор связанной реализации](symbols-1425.md#sym-1424340)

<a id="sym-1424325"></a>

## UE::IoStore::JournaledCache::FServiceThread::SubmitWork

Source/Runtime/Experimental/IoStore/OnDemand/Private/JournaledCache.cpp, строка 1791 · prototype

```
void UE::IoStore::JournaledCache::FServiceThread::SubmitWork(const FWork * Work,uint32 Num)
```

[Разбор связанной реализации](symbols-1425.md#sym-1424329)

<a id="sym-1424326"></a>

## UE::IoStore::JournaledCache::FServiceThread::ReceiveWork

Source/Runtime/Experimental/IoStore/OnDemand/Private/JournaledCache.cpp, строка 1792 · prototype

```
void UE::IoStore::JournaledCache::FServiceThread::ReceiveWork()
```

[Разбор связанной реализации](symbols-1425.md#sym-1424342)

<a id="sym-1424327"></a>

## UE::IoStore::JournaledCache::FServiceThread::Get

Source/Runtime/Experimental/IoStore/OnDemand/Private/JournaledCache.cpp, строка 1807 · function

```
FServiceThread & UE::IoStore::JournaledCache::FServiceThread::Get()
```

Границы Ctags · строки 1807–1818

```
1809 Объявляет — static FServiceThread* Ptr;
1810 Если (Ptr != nullptr)
1812   Возвращает *Ptr
1815 Объявляет — static FServiceThread Instance;
1816 Записывает в Ptr значение &Instance
1817 Возвращает *Ptr
```

<a id="sym-1424328"></a>

## UE::IoStore::JournaledCache::FServiceThread::~FServiceThread

Source/Runtime/Experimental/IoStore/OnDemand/Private/JournaledCache.cpp, строка 1821 · function

```
UE::IoStore::JournaledCache::FServiceThread::~FServiceThread()
```

Передаёт управление Thread.Reset без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 1821–1824

```
1823 Вызывает Thread.Reset()
```

<a id="sym-1424329"></a>

## UE::IoStore::JournaledCache::FServiceThread::SubmitWork

Source/Runtime/Experimental/IoStore/OnDemand/Private/JournaledCache.cpp, строка 1827 · function

```
void UE::IoStore::JournaledCache::FServiceThread::SubmitWork(const FWork * Work,uint32 Num)
```

AST · строки 1827–1833

```
1829 Объявляет — FScopeLock _(&Lock);
1830 Вызывает PendingWork.Append(Work, Num)
1831 Вызывает PendingCount.fetch_add(1, std::memory_order_relaxed)
1832 Вызывает WakeEvent->Trigger()
```

<a id="sym-1424330"></a>

## UE::IoStore::JournaledCache::FServiceThread::RegisterCache

Source/Runtime/Experimental/IoStore/OnDemand/Private/JournaledCache.cpp, строка 1836 · function

```
void UE::IoStore::JournaledCache::FServiceThread::RegisterCache(TUniquePtr<FCache> Cache)
```

AST · строки 1836–1851

```
1838 Объявляет — uint32 PrevRunCount = RunCount.fetch_add(1, std::memory_order_relaxed);
1840 Объявляет — FCache* RawPtr = Cache.Release();
1842 Объявляет — FWork Work;
1843 Записывает в Work.What значение FWork::Work_Register
1844 Записывает в Work.Cache значение RawPtr
1845 Вызывает SubmitWork(&Work, 1)
1847 Если (PrevRunCount == 0)
1849   Вызывает StartThread()
```

<a id="sym-1424331"></a>

## UE::IoStore::JournaledCache::FServiceThread::UnregisterCache

Source/Runtime/Experimental/IoStore/OnDemand/Private/JournaledCache.cpp, строка 1854 · function

```
void UE::IoStore::JournaledCache::FServiceThread::UnregisterCache(FCache * Cache)
```

AST · строки 1854–1869

```
1856 Объявляет — FWork Work;
1857 Записывает в Work.What значение FWork::Work_Unregister
1858 Записывает в Work.Cache значение Cache
1859 Вызывает SubmitWork(&Work, 1)
1861 Объявляет — int32 PrevRunCount = RunCount.fetch_sub(1, std::memory_order_relaxed);
1862 Если (PrevRunCount == 1)
```

<a id="sym-1424332"></a>

## UE::IoStore::JournaledCache::FServiceThread::SetGovernor

Source/Runtime/Experimental/IoStore/OnDemand/Private/JournaledCache.cpp, строка 1872 · function

```
void UE::IoStore::JournaledCache::FServiceThread::SetGovernor(FDiskCacheGovernor * Gov)
```

AST · строки 1872–1878

```
1874 Объявляет — FWork Work;
1875 Записывает в Work.What значение FWork::Work_Gov
1876 Записывает в Work.Gov значение Gov
1877 Вызывает SubmitWork(&Work, 1)
```

<a id="sym-1424333"></a>

## UE::IoStore::JournaledCache::FServiceThread::ClaimReadId

Source/Runtime/Experimental/IoStore/OnDemand/Private/JournaledCache.cpp, строка 1881 · function

```
uint32 UE::IoStore::JournaledCache::FServiceThread::ClaimReadId()
```

AST · строки 1881–1885

```
1883 Операция — ++ReadIdCounter
1884 Возвращает uint16(ReadIdCounter)
```

<a id="sym-1424334"></a>

## UE::IoStore::JournaledCache::FServiceThread::BeginRead

Source/Runtime/Experimental/IoStore/OnDemand/Private/JournaledCache.cpp, строка 1888 · function

```
void UE::IoStore::JournaledCache::FServiceThread::BeginRead(const FCache * Cache,const FReadRequest & Request)
```

AST · строки 1888–1901

```
1890 Объявляет — FWork Works[2] = {};
1892 Записывает в Works[0].Cache значение Cache
1893 Записывает в Works[0].What значение FWork::Work_Read
1894 Записывает в Works[0].Key значение Request.Key
1896 Записывает в Works[1].ReadId значение uint16(Request.ReadId)
1897 Записывает в Works[1].Sink значение Request.Sink
1898 Записывает в Works[1].Dest значение Request.Dest
1900 Вызывает SubmitWork(Works, 2)
```

<a id="sym-1424335"></a>

## UE::IoStore::JournaledCache::FServiceThread::CancelRead

Source/Runtime/Experimental/IoStore/OnDemand/Private/JournaledCache.cpp, строка 1904 · function

```
void UE::IoStore::JournaledCache::FServiceThread::CancelRead(const FIoBuffer * GivenData)
```

AST · строки 1904–1910

```
1906 Объявляет — FWork Work;
1907 Записывает в Work.What значение FWork::Work_Cancel
1908 Записывает в Work.Dest значение GivenData
1909 Вызывает SubmitWork(&Work, 1)
```

<a id="sym-1424336"></a>

## UE::IoStore::JournaledCache::FServiceThread::Drop

Source/Runtime/Experimental/IoStore/OnDemand/Private/JournaledCache.cpp, строка 1913 · function

```
void UE::IoStore::JournaledCache::FServiceThread::Drop()
```

AST · строки 1913–1918

```
1915 Объявляет — FWork Work;
1916 Записывает в Work.What значение FWork::Work_Drop
1917 Вызывает SubmitWork(&Work, 1)
```

<a id="sym-1424337"></a>

## UE::IoStore::JournaledCache::FServiceThread::UpdateMagicValue

Source/Runtime/Experimental/IoStore/OnDemand/Private/JournaledCache.cpp, строка 1921 · function

```
void UE::IoStore::JournaledCache::FServiceThread::UpdateMagicValue(FCache * Cache,uint32 MagicValue)
```

AST · строки 1921–1930

```
1923 Объявляет — FWork Work[1] = {};
1925 Записывает в Work[0].Cache значение Cache
1926 Записывает в Work[0].What значение FWork::Work_UpdateMagicValue
1927 Записывает в Work[0].Key значение MagicValue
1929 Вызывает SubmitWork(Work, 1)
```

<a id="sym-1424338"></a>

## UE::IoStore::JournaledCache::FServiceThread::StartThread

Source/Runtime/Experimental/IoStore/OnDemand/Private/JournaledCache.cpp, строка 1933 · function

```
void UE::IoStore::JournaledCache::FServiceThread::StartThread()
```

AST · строки 1933–1939

```
1935 Вызывает RunCount.fetch_add(1, std::memory_order_relaxed)
1937 Объявляет — auto* Inst = FRunnableThread::Create(this, TEXT("Ias.CacheIo"), 0, TPri_BelowNormal);
1938 Вызывает Thread.Reset(Inst)
```

<a id="sym-1424339"></a>

## UE::IoStore::JournaledCache::FServiceThread::Run

Source/Runtime/Experimental/IoStore/OnDemand/Private/JournaledCache.cpp, строка 1942 · function

```
uint32 UE::IoStore::JournaledCache::FServiceThread::Run()
```

AST · строки 1942–1972

```
1944 Вызывает LLM_SCOPE_BYTAG(Ias)
1946 Объявляет — int64 CycleFreq = int64(1.0 / FPlatformTime::GetSecondsPerCycle64());
1948 Цикл с условием — while (RunCount.load(std::memory_order_relaxed))
1950   Вызывает ReceiveWork()
1952   Объявляет — int32 WaitCycles = Update();
1953   Если (WaitCycles < 0)
1955     Переходит к следующей итерации — continue;
1958   Объявляет — uint32 WaitMs = MAX_uint32;
1959   Если (WaitCycles != MAX_int32)
1961     Записывает в WaitMs значение uint32((int64(WaitCycles) * 1000) / CycleFreq)
1964   Вызывает WakeEvent->Wait(WaitMs)
1968 Вызывает ReceiveWork()
1969 Вызывает check(Caches.Num() == 0)
1971 Возвращает 0
```

<a id="sym-1424340"></a>

## UE::IoStore::JournaledCache::FServiceThread::Stop

Source/Runtime/Experimental/IoStore/OnDemand/Private/JournaledCache.cpp, строка 1975 · function

```
void UE::IoStore::JournaledCache::FServiceThread::Stop()
```

AST · строки 1975–1979

```
1977 Вызывает RunCount.fetch_sub(1, std::memory_order_relaxed)
1978 Вызывает WakeEvent->Trigger()
```

<a id="sym-1424341"></a>

## UE::IoStore::JournaledCache::FServiceThread::Update

Source/Runtime/Experimental/IoStore/OnDemand/Private/JournaledCache.cpp, строка 1982 · function

```
int32 UE::IoStore::JournaledCache::FServiceThread::Update()
```

AST · строки 1982–2048

```
1984 Если (Caches.Num() == 0)
1986   Возвращает MAX_int32
1990 Объявляет — uint32 CycleSlice = MAX_uint32;
1991 Если (ensureMsgf(Governor != nullptr, TEXT("Trying to update the streaming cache without a valid disk governor")))
1993   Перебор — for (TUniquePtr<FCache>& Item : Caches)
1995     Объявляет — FCache* Cache = Item.Get();
1996     Объявляет — uint32 CyclesTillActive = UpdateCache(Cache);
1997     Записывает в CycleSlice значение FMath::Min(CyclesTillActive, CycleSlice)
2002 Если (ActiveReads.Num() == 0)
2004   Возвращает CycleSlice
2008 Объявляет — int64 Cycle = FPlatformTime::Cycles64();
2009 Объявляет — int64 StopReadsCycle = Cycle + CycleSlice;
2011 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(IasCache::ProcessReads)
2013 Объявляет — uint32 Index = 0;
2014 Цикл — for (uint32 n = ActiveReads.Num(); Index < n;)
2016   Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(IasCache::ActiveRead)
2019   Объявляет — FWork& Work = ActiveReads[Index];
2020   Объявляет — FWork& Param = ActiveReads[Index + 1];
2021   Обновляет Index операцией += с 2
2024   Объявляет — EIoErrorCode Status = EIoErrorCode::Cancelled;
2025   Если (Param.Dest != nullptr)
2027     Объявляет — FCache* Cache = Work.Cache;
2028     Записывает в Status значение Cache->Materialize(Work.Key, *Param.Dest)
2031   Объявляет — auto Sink = (FReadSink*)(Param.Sink);
2032   Объявляет — FReadSink::FReadResult Result = { uint16(Param.ReadId), uint16(Status) };
2033   Вызывает Sink->OnRead(&Result, 1)
2035   Записывает в Cycle значение FPlatformTime::Cycles64()
2036   Если (Cycle >= StopReadsCycle)
2038     Выходит из ближайшего цикла или switch — break;
2042 Вызывает check(Index > 0)
2043 Вызывает ActiveReads.RemoveAt(0, Index)
2047 Возвращает int32(StopReadsCycle - Cycle)
```

<a id="sym-1424342"></a>

## UE::IoStore::JournaledCache::FServiceThread::ReceiveWork

Source/Runtime/Experimental/IoStore/OnDemand/Private/JournaledCache.cpp, строка 2051 · function

```
void UE::IoStore::JournaledCache::FServiceThread::ReceiveWork()
```

AST · строки 2051–2184

```
2053 Объявляет — int32 PendingLoad = PendingCount.load(std::memory_order_relaxed);
2054 Если (PendingLoad == PendingPrev)
2056   Завершает вызов без значения
2059 Вызывает Lock.Lock()
2060 Объявляет — TArray<FWork> InboundWork = MoveTemp(PendingWork);
2061 Вызывает Lock.Unlock()
2062 Записывает в PendingPrev значение PendingLoad
2065 Объявляет — bool bDropCache = false;
2067 Цикл — for (uint32 i = 0, n = InboundWork.Num(); i < n; ++i)
2069   Объявляет — const FWork& Work = InboundWork[i];
2071   Если (Work.What == FWork::Work_Drop)
2073     Записывает в bDropCache значение true
2076   Если (Work.What != FWork::Work_Unregister)
2078     Обновляет i операцией += с (Work.What == FWork::Work_Read)
2079     Переходит к следующей итерации — continue;
2082   Объявляет — FCache* CachePtr = Work.Cache;
2083   Объявляет — bool bFound = false;
2084   Цикл — for (int32 j = 0, m = Caches.Num(); j < m; ++j)
2086     Если (Caches[j].Get() != CachePtr)
2088       Переходит к следующей итерации — continue;
2091     Вызывает Caches.RemoveAtSwap(j)
2092     Записывает в bFound значение true
2093     Выходит из ближайшего цикла или switch — break;
2098   Если (!bFound)
2100     Перебор — for(const FWork& RegWork : InboundWork)
2102       Если (RegWork.What == FWork::Work_Register && RegWork.Cache == CachePtr)
2104         Вызывает SubmitWork(&Work, 1)
2111 Цикл — for (uint32 i = 0, n = InboundWork.Num(); i < n; ++i)
2113   Объявляет — const FWork& Work = InboundWork[i];
2115   Если (Work.What == FWork::Work_Unregister || Work.What == FWork::Work_Cancel || Work.What == FWork::Work_Drop)
2117     Переходит к следующей итерации — continue;
2120   Если (Work.What == FWork::Work_Register)
2122     Объявляет — FCache* Cache = Work.Cache;
2123     Вызывает Cache->Load()
2124     Вызывает Caches.Add(TUniquePtr<FCache>(Cache))
2125     Переходит к следующей итерации — continue;
2128   Если (Work.What == FWork::Work_UpdateMagicValue)
2130     Объявляет — FCache* Cache = Work.Cache;
2131     Вызывает Cache->UpdateMagicValue((uint32)Work.Key)
2132     Переходит к следующей итерации — continue;
2135   Если (Work.What == FWork::Work_Gov)
2137     Записывает в Governor значение Work.Gov
2138     Переходит к следующей итерации — continue;
2141   Вызывает check(Work.What == FWork::Work_Read)
2142   Вызывает ActiveReads.Add(Work)
2143   Вызывает ActiveReads.Add(InboundWork[++i])
2147 Цикл — for (uint32 i = 0, n = InboundWork.Num(); i < n; ++i)
2149   Объявляет — const FWork& Work = InboundWork[i];
2151   Если (Work.What != FWork::Work_Cancel)
2153     Обновляет i операцией += с (Work.What == FWork::Work_Read)
2154     Переходит к следующей итерации — continue;
2157   Объявляет — const void* ToCancel = Work.Dest;
2158   Цикл — for (uint32 j = 1, m = ActiveReads.Num(); j < m; j += 2)
2160     Если (ActiveReads[j].Dest == ToCancel)
2162       Записывает в ActiveReads[j].Dest значение nullptr
2163       Выходит из ближайшего цикла или switch — break;
2169 Если (bDropCache)
2171   Перебор — for (TUniquePtr<FCache>& Cache : Caches)
2173     Вызывает Cache->Drop()
2177   Цикл — for (uint32 j = 1, m = ActiveReads.Num(); j < m; j += 2)
2179     Записывает в ActiveReads[j].Dest значение nullptr
2183 Вызывает check((ActiveReads.Num() & 1) == 0)
```

<a id="sym-1424343"></a>

## UE::IoStore::JournaledCache::FServiceThread::UpdateCache

Source/Runtime/Experimental/IoStore/OnDemand/Private/JournaledCache.cpp, строка 2187 · function

```
uint32 UE::IoStore::JournaledCache::FServiceThread::UpdateCache(FCache * Cache)
```

AST · строки 2187–2220

```
2189 Объявляет — uint32 Demand = Cache->GetDemand();
2190 Объявляет — int32 Allowance = Governor->TryBeginWriteToStreamingCache(Demand);
2191 Если (Allowance <= 0)
2193   Возвращает -Allowance
2196 Вызывает TRACE_COUNTER_SET(IasMemDemand, Demand)
2197 Вызывает TRACE_COUNTER_SET(IasAllowance, 0)
2198 Вызывает TRACE_COUNTER_SET(IasAllowance, Allowance)
2200 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(IasCache::Update)
2202 Объявляет — uint32 AllowanceUsed = Cache->WriteMemToDisk(Allowance);
2203 Объявляет — uint32 Unused = Allowance - AllowanceUsed;
2204 Вызывает TRACE_COUNTER_SET(IasAllowance, Unused)
2205 Вызывает TRACE_COUNTER_ADD(IasOpCount, 1)
2207 Объявляет — int32 WaitCycles = Governor->EndWriteToStreamingCache(Unused);
2208 Если (WaitCycles < 0)
2210   Записывает в WaitCycles значение -WaitCycles
2212   Вызывает TRACE_COUNTER_ADD(IasOpCount, 1)
2213   Вызывает TRACE_COUNTER_ADD(IasOpCount, 3)
2214   Вызывает Cache->Flush()
2217 Вызывает TRACE_COUNTER_SET(IasAllowance, 0)
2219 Возвращает WaitCycles
```

<a id="sym-1424344"></a>

## UE::IoStore::FJournaledCache::FJournaledCache

Source/Runtime/Experimental/IoStore/OnDemand/Private/JournaledCache.cpp, строка 2238 · prototype

```
UE::IoStore::FJournaledCache::FJournaledCache(FDiskCacheGovernor & DiskCacheGovernor)
```

[Разбор связанной реализации](symbols-1425.md#sym-1424358)

<a id="sym-1424345"></a>

## UE::IoStore::FJournaledCache::~FJournaledCache

Source/Runtime/Experimental/IoStore/OnDemand/Private/JournaledCache.cpp, строка 2239 · prototype

```
UE::IoStore::FJournaledCache::~FJournaledCache()
```

[Разбор связанной реализации](symbols-1425.md#sym-1424359)

<a id="sym-1424346"></a>

## UE::IoStore::FJournaledCache::Initialize

Source/Runtime/Experimental/IoStore/OnDemand/Private/JournaledCache.cpp, строка 2240 · prototype

```
bool UE::IoStore::FJournaledCache::Initialize(const TCHAR * RootDir,const FIasCacheConfig & Config)
```

[Разбор связанной реализации](symbols-1425.md#sym-1424360)

<a id="sym-1424347"></a>

## UE::IoStore::FJournaledCache::Abandon

Source/Runtime/Experimental/IoStore/OnDemand/Private/JournaledCache.cpp, строка 2241 · prototype

```
void UE::IoStore::FJournaledCache::Abandon()
```

[Разбор связанной реализации](symbols-1425.md#sym-1424361)

<a id="sym-1424348"></a>

## UE::IoStore::FJournaledCache::Drop

Source/Runtime/Experimental/IoStore/OnDemand/Private/JournaledCache.cpp, строка 2242 · prototype

```
void UE::IoStore::FJournaledCache::Drop()
```

[Разбор связанной реализации](symbols-1425.md#sym-1424362)

<a id="sym-1424349"></a>

## UE::IoStore::FJournaledCache::ContainsChunk

Source/Runtime/Experimental/IoStore/OnDemand/Private/JournaledCache.cpp, строка 2243 · prototype

```
bool UE::IoStore::FJournaledCache::ContainsChunk(const FIoHash & Key) const
```

[Разбор связанной реализации](symbols-1425.md#sym-1424363)

<a id="sym-1424350"></a>

## UE::IoStore::FJournaledCache::Get

Source/Runtime/Experimental/IoStore/OnDemand/Private/JournaledCache.cpp, строка 2244 · prototype

```
EIoErrorCode UE::IoStore::FJournaledCache::Get(const FIoHash & Key,FIoBuffer & OutData)
```

[Разбор связанной реализации](symbols-1425.md#sym-1424364)

<a id="sym-1424351"></a>

## UE::IoStore::FJournaledCache::Materialize

Source/Runtime/Experimental/IoStore/OnDemand/Private/JournaledCache.cpp, строка 2245 · prototype

```
void UE::IoStore::FJournaledCache::Materialize(const FIoHash & Key,FIoBuffer & Dest,EIoErrorCode & Status,UE::Tasks::FTaskEvent DoneEvent)
```

[Разбор связанной реализации](symbols-1425.md#sym-1424365)

<a id="sym-1424352"></a>

## UE::IoStore::FJournaledCache::Cancel

Source/Runtime/Experimental/IoStore/OnDemand/Private/JournaledCache.cpp, строка 2246 · prototype

```
void UE::IoStore::FJournaledCache::Cancel(FIoBuffer & GivenDest)
```

[Разбор связанной реализации](symbols-1425.md#sym-1424366)

<a id="sym-1424353"></a>

## UE::IoStore::FJournaledCache::Put

Source/Runtime/Experimental/IoStore/OnDemand/Private/JournaledCache.cpp, строка 2247 · prototype

```
FIoStatus UE::IoStore::FJournaledCache::Put(const FIoHash & Key,FIoBuffer & Data)
```

[Разбор связанной реализации](symbols-1425.md#sym-1424368)

<a id="sym-1424354"></a>

## UE::IoStore::FJournaledCache::Evict

Source/Runtime/Experimental/IoStore/OnDemand/Private/JournaledCache.cpp, строка 2248 · prototype

```
FIoStatus UE::IoStore::FJournaledCache::Evict(const FIoHash & Key)
```

[Разбор связанной реализации](symbols-1425.md#sym-1424369)

<a id="sym-1424355"></a>

## UE::IoStore::FJournaledCache::UpdateMagicValue

Source/Runtime/Experimental/IoStore/OnDemand/Private/JournaledCache.cpp, строка 2249 · prototype

```
void UE::IoStore::FJournaledCache::UpdateMagicValue(uint32 MagicValue)
```

[Разбор связанной реализации](symbols-1425.md#sym-1424370)

<a id="sym-1424356"></a>

## UE::IoStore::FJournaledCache::OnRead

Source/Runtime/Experimental/IoStore/OnDemand/Private/JournaledCache.cpp, строка 2257 · prototype

```
void UE::IoStore::FJournaledCache::OnRead(const FReadResult * Results,int32 Num)
```

[Разбор связанной реализации](symbols-1425.md#sym-1424367)

<a id="sym-1424357"></a>

## UE::IoStore::FJournaledCache::ReduceKey

Source/Runtime/Experimental/IoStore/OnDemand/Private/JournaledCache.cpp, строка 2258 · prototype

```
uint64 UE::IoStore::FJournaledCache::ReduceKey(const FIoHash & Key)
```

[Разбор связанной реализации](symbols-1425.md#sym-1424371)

<a id="sym-1424358"></a>

## UE::IoStore::FJournaledCache::FJournaledCache

Source/Runtime/Experimental/IoStore/OnDemand/Private/JournaledCache.cpp, строка 2267 · function

```
UE::IoStore::FJournaledCache::FJournaledCache(FDiskCacheGovernor & InDiskCacheGovernor)
```

AST · строки 2267–2270

```
2268 Инициализирует — : DiskCacheGovernor(InDiskCacheGovernor)
2269 Пустое тело функции.
```

<a id="sym-1424359"></a>

## UE::IoStore::FJournaledCache::~FJournaledCache

Source/Runtime/Experimental/IoStore/OnDemand/Private/JournaledCache.cpp, строка 2273 · function

```
UE::IoStore::FJournaledCache::~FJournaledCache()
```

AST · строки 2273–2280

```
2275 Если (Cache != nullptr)
2277   Вызывает JournaledCache::FServiceThread::Get().UnregisterCache(Cache)
2279 Вызывает JournaledCache::FServiceThread::Get().SetGovernor(nullptr)
```

<a id="sym-1424360"></a>

## UE::IoStore::FJournaledCache::Initialize

Source/Runtime/Experimental/IoStore/OnDemand/Private/JournaledCache.cpp, строка 2283 · function

```
bool UE::IoStore::FJournaledCache::Initialize(const TCHAR * RootDir,const FIasCacheConfig & Config)
```

AST · строки 2283–2339

```
2285 Объявляет — using namespace JournaledCache;
2288 Объявляет — FStringView Name = Config.Name;
2289 Вызывает check(Name.Len() > 0 && !Name.EndsWith('/') && !Name.EndsWith('\\'))
2291 Объявляет — TStringBuilder<256> CachePath;
2292 Операция — CachePath << RootDir
2293 Вызывает FPathViews::Append(CachePath, GetCacheFsDir())
2294 Вызывает FPathViews::Append(CachePath, FPathViews::GetPath(Name))
2296 Если (IFileManager& Ifm = IFileManager::Get(); !Ifm.MakeDirectory(CachePath.ToString(), true))
2298   Вызывает UE_LOGF(LogIas, Error, "JournaledCache: Unable to create directory '%ls'", CachePath.ToString())
2299   Возвращает false
2302 Вызывает FPathViews::Append(CachePath, FPathViews::GetBaseFilename(Name))
2303 Операция — CachePath << GetCacheFsSuffix()
2306 Объявляет — FCache::FConfig EventualConfig;
2307 Записывает в static_cast<FIasCacheConfig&>(EventualConfig) значение Config
2308 Записывает в EventualConfig.Path значение CachePath
2310 Объявляет — const FIasCacheConfig::FRate& WriteRate = Config.WriteRate;
2311 Объявляет — const FIasCacheConfig::FDemand& Demand = Config.Demand;
2314 Объявляет — FDiskCacheGovernor::FConfig Cfg;
2315 Записывает в Cfg.Allowance.Bytes значение WriteRate.Allowance
2316 Записывает в Cfg.Allowance.Ops значение WriteRate.Ops
2317 Записывает в Cfg.Allowance.Seconds значение WriteRate.Seconds
2318 Записывает в Cfg.Demand.Threshold значение Demand.Threshold
2319 Записывает в Cfg.Demand.Boost значение Demand.Boost
2320 Записывает в Cfg.Demand.SuperBoost значение Demand.SuperBoost
2321 Записывает в Cfg.CommitBufferSize значение JournaledCache::GetWriteCommitThreshold(CachePath)
2322 Вызывает DiskCacheGovernor.ConfigureStreamingCache(Cfg)
2324 Объявляет — TUniquePtr<FCache> NewCache = MakeUnique<FCache>(MoveTemp(EventualConfig));
2326 Если (uint32 Ailments = NewCache->GetAilments(); Ailments != 0)
2328   Вызывает UE_LOGF(LogIas, Error, "JournaledCache: Error initialising inner cache '%x'", Ailments)
2329   Возвращает false
2332 Записывает в Cache значение NewCache.Get()
2334 Объявляет — FServiceThread& ServiceThread = FServiceThread::Get();
2335 Вызывает ServiceThread.SetGovernor(&DiskCacheGovernor)
2336 Вызывает ServiceThread.RegisterCache(MoveTemp(NewCache))
2338 Возвращает true
```

<a id="sym-1424361"></a>

## UE::IoStore::FJournaledCache::Abandon

Source/Runtime/Experimental/IoStore/OnDemand/Private/JournaledCache.cpp, строка 2342 · function

```
void UE::IoStore::FJournaledCache::Abandon()
```

AST · строки 2342–2348

```
2344 Вызывает LLM_SCOPE_BYTAG(Ias)
2346 Вызывает Cache->Drop()
2347 Операция — delete this
```

<a id="sym-1424362"></a>

## UE::IoStore::FJournaledCache::Drop

Source/Runtime/Experimental/IoStore/OnDemand/Private/JournaledCache.cpp, строка 2351 · function

```
void UE::IoStore::FJournaledCache::Drop()
```

AST · строки 2351–2354

```
2353 Вызывает JournaledCache::FServiceThread::Get().Drop()
```

<a id="sym-1424363"></a>

## UE::IoStore::FJournaledCache::ContainsChunk

Source/Runtime/Experimental/IoStore/OnDemand/Private/JournaledCache.cpp, строка 2357 · function

```
bool UE::IoStore::FJournaledCache::ContainsChunk(const FIoHash & Key) const
```

AST · строки 2357–2361

```
2359 Объявляет — uint64 InnerKey = ReduceKey(Key);
2360 Возвращает Cache->Has(InnerKey)
```

<a id="sym-1424364"></a>

## UE::IoStore::FJournaledCache::Get

Source/Runtime/Experimental/IoStore/OnDemand/Private/JournaledCache.cpp, строка 2364 · function

```
EIoErrorCode UE::IoStore::FJournaledCache::Get(const FIoHash & Key,FIoBuffer & OutData)
```

AST · строки 2364–2380

```
2366 Объявляет — using namespace JournaledCache;
2368 Вызывает check(OutData.GetData() == nullptr)
2370 Объявляет — uint64 InnerKey = ReduceKey(Key);
2372 Объявляет — uint64 GetKey = Cache->Get(InnerKey, OutData);
2373 Если (OutData.GetData() != nullptr)
2375   Возвращает EIoErrorCode::Ok
2379 Возвращает (GetKey == 0) ? EIoErrorCode::NotFound : EIoErrorCode::FileNotOpen
```

<a id="sym-1424365"></a>

## UE::IoStore::FJournaledCache::Materialize

Source/Runtime/Experimental/IoStore/OnDemand/Private/JournaledCache.cpp, строка 2383 · function

```
void UE::IoStore::FJournaledCache::Materialize(const FIoHash & Key,FIoBuffer & Dest,EIoErrorCode & Status,UE::Tasks::FTaskEvent DoneEvent)
```

AST · строки 2383–2407

```
2389 Объявляет — using namespace JournaledCache;
2391 Объявляет — FServiceThread& ServiceThread = FServiceThread::Get();
2393 Объявляет — uint32 ReadId;
2395 Объявляет — FScopeLock _(&Lock);
2396 Записывает в ReadId значение ServiceThread.ClaimReadId()
2397 Вызывает PendingMaterializes.Add(ReadId, { MoveTemp(DoneEvent), &Status })
2400 Объявляет — FServiceThread::FReadRequest Request = { .Key = ReduceKey(Key), .Dest = &Dest, .Sink = this, .ReadId = ReadId, };
2406 Вызывает ServiceThread.BeginRead(Cache, Request)
```

<a id="sym-1424366"></a>

## UE::IoStore::FJournaledCache::Cancel

Source/Runtime/Experimental/IoStore/OnDemand/Private/JournaledCache.cpp, строка 2410 · function

```
void UE::IoStore::FJournaledCache::Cancel(FIoBuffer & GivenDest)
```

AST · строки 2410–2413

```
2412 Вызывает JournaledCache::FServiceThread::Get().CancelRead(&GivenDest)
```

<a id="sym-1424367"></a>

## UE::IoStore::FJournaledCache::OnRead

Source/Runtime/Experimental/IoStore/OnDemand/Private/JournaledCache.cpp, строка 2416 · function

```
void UE::IoStore::FJournaledCache::OnRead(const FReadResult * Results,int32 Num)
```

AST · строки 2416–2432

```
2418 Объявляет — FScopeLock _(&Lock);
2420 Цикл — for (; Num-- > 0; ++Results)
2422   Объявляет — const FReadResult& Result = Results[0];
2424   Объявляет — FMaterialOp* Pend = PendingMaterializes.Find(Result.ReadId);
2425   Вызывает check(Pend != nullptr)
2427   Записывает в Pend->Status[0] значение EIoErrorCode(Result.Status)
2428   Вызывает Pend->DoneEvent.Trigger()
2430   Вызывает PendingMaterializes.Remove(Result.ReadId)
```

<a id="sym-1424368"></a>

## UE::IoStore::FJournaledCache::Put

Source/Runtime/Experimental/IoStore/OnDemand/Private/JournaledCache.cpp, строка 2435 · function

```
FIoStatus UE::IoStore::FJournaledCache::Put(const FIoHash & Key,FIoBuffer & Data)
```

AST · строки 2435–2440

```
2437 Объявляет — uint64 InnerKey = ReduceKey(Key);
2438 Объявляет — bool Ok = Cache->Put(InnerKey, Data);
2439 Возвращает Ok ? FIoStatus::Ok : FIoStatus(EIoErrorCode::Unknown)
```

<a id="sym-1424369"></a>

## UE::IoStore::FJournaledCache::Evict

Source/Runtime/Experimental/IoStore/OnDemand/Private/JournaledCache.cpp, строка 2443 · function

```
FIoStatus UE::IoStore::FJournaledCache::Evict(const FIoHash & Key)
```

AST · строки 2443–2448

```
2445 Объявляет — uint64 InnerKey = ReduceKey(Key);
2446 Объявляет — bool Ok = Cache->Evict(InnerKey);
2447 Возвращает Ok ? FIoStatus::Ok : FIoStatus(EIoErrorCode::Unknown)
```

<a id="sym-1424370"></a>

## UE::IoStore::FJournaledCache::UpdateMagicValue

Source/Runtime/Experimental/IoStore/OnDemand/Private/JournaledCache.cpp, строка 2451 · function

```
void UE::IoStore::FJournaledCache::UpdateMagicValue(uint32 MagicValue)
```

AST · строки 2451–2454

```
2453 Вызывает JournaledCache::FServiceThread::Get().UpdateMagicValue(Cache, MagicValue)
```

<a id="sym-1424371"></a>

## UE::IoStore::FJournaledCache::ReduceKey

Source/Runtime/Experimental/IoStore/OnDemand/Private/JournaledCache.cpp, строка 2457 · function

```
uint64 UE::IoStore::FJournaledCache::ReduceKey(const FIoHash & Key)
```

AST · строки 2457–2465

```
2459 Объявляет — const uint8* Bytes = Key.GetBytes();
2460 Объявляет — uint64 Ret[3] = {};
2461 Вызывает std::memcpy(Ret + 0, Bytes + 0, sizeof(uint64))
2462 Вызывает std::memcpy(Ret + 1, Bytes + 8, sizeof(uint64))
2463 Вызывает std::memcpy(Ret + 2, Bytes + 16, sizeof(uint32))
2464 Возвращает (Ret[0] + Ret[2]) ^ Ret[1]
```

<a id="sym-1424372"></a>

## UE::IoStore::MakeIasCache

Source/Runtime/Experimental/IoStore/OnDemand/Private/JournaledCache.cpp, строка 2470 · function

```
TUniquePtr<IIasCache> UE::IoStore::MakeIasCache(const TCHAR * RootPath,const FIasCacheConfig & Config,FDiskCacheGovernor & Governor)
```

AST · строки 2470–2482

```
2472 Вызывает LLM_SCOPE_BYTAG(Ias)
2474 Объявляет — FJournaledCache* Cache = new FJournaledCache(Governor);
2475 Если (Cache->Initialize(RootPath, Config))
2477   Возвращает TUniquePtr<IIasCache>(Cache)
2480 Операция — delete Cache
2481 Возвращает nullptr
```

<a id="sym-1424373"></a>

## UE::IoStore::IasJournaledFileCacheTest::operator ""_Ki

Source/Runtime/Experimental/IoStore/OnDemand/Private/JournaledCache.cpp, строка 2494 · function

```
uint64 UE::IoStore::IasJournaledFileCacheTest::operator ""_Ki(unsigned long long value)
```

AST · строки 2494–2494

```
2494 Возвращает value << 10
```

<a id="sym-1424374"></a>

## UE::IoStore::IasJournaledFileCacheTest::operator ""_Mi

Source/Runtime/Experimental/IoStore/OnDemand/Private/JournaledCache.cpp, строка 2495 · function

```
uint64 UE::IoStore::IasJournaledFileCacheTest::operator ""_Mi(unsigned long long value)
```

AST · строки 2495–2495

```
2495 Возвращает value << 20
```

<a id="sym-1424375"></a>

## UE::IoStore::IasJournaledFileCacheTest::KeyGen

Source/Runtime/Experimental/IoStore/OnDemand/Private/JournaledCache.cpp, строка 2498 · function

```
uint64 UE::IoStore::IasJournaledFileCacheTest::KeyGen(const uint8 * Data,uint32 Size)
```

AST · строки 2498–2503

```
2500 Объявляет — uint64 Ret = 0x0'a9e0'493;
2501 Цикл — for (; Size; Ret = (Data[--Size] + Ret) * 0x369dea0f31a53f85ull)
2501   Операция — ;
2502 Возвращает Ret
```

<a id="sym-1424376"></a>

## UE::IoStore::IasJournaledFileCacheTest::KeyGen

Source/Runtime/Experimental/IoStore/OnDemand/Private/JournaledCache.cpp, строка 2505 · function

```
uint64 UE::IoStore::IasJournaledFileCacheTest::KeyGen(const FIoBuffer & Data)
```

AST · строки 2505–2508

```
2507 Возвращает KeyGen(Data.GetData(), uint32(Data.GetSize()))
```

<a id="sym-1424377"></a>

## UE::IoStore::IasJournaledFileCacheTest::FSupport::FSupport

Source/Runtime/Experimental/IoStore/OnDemand/Private/JournaledCache.cpp, строка 2513 · function

```
UE::IoStore::IasJournaledFileCacheTest::FSupport::FSupport(const TCHAR * InCacheDir=nullptr)
```

AST · строки 2513–2524

```
2515 Цикл — for (uint32 i = 0; i < WorkingSize; i += 8)
2517   Записывает в *(uint64*)(Working + i) значение Mix()
2520 Записывает в TestDir значение (InCacheDir != nullptr) ? FString(InCacheDir) : FPaths::ProjectPersistentDownloadDir()
2521 Обновляет TestDir операцией /= с TEXT("ias_cache_test")
2523 Вызывает CleanFs()
```

<a id="sym-1424378"></a>

## UE::IoStore::IasJournaledFileCacheTest::FSupport::~FSupport

Source/Runtime/Experimental/IoStore/OnDemand/Private/JournaledCache.cpp, строка 2526 · function

```
UE::IoStore::IasJournaledFileCacheTest::FSupport::~FSupport()
```

Передаёт управление CleanFs без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 2526–2529

```
2528 Вызывает CleanFs()
```

<a id="sym-1424379"></a>

## UE::IoStore::IasJournaledFileCacheTest::FSupport::CleanFs

Source/Runtime/Experimental/IoStore/OnDemand/Private/JournaledCache.cpp, строка 2531 · function

```
void UE::IoStore::IasJournaledFileCacheTest::FSupport::CleanFs()
```

AST · строки 2531–2543

```
2533 Объявляет — IFileManager& Ifm = IFileManager::Get();
2534 Если (Ifm.DirectoryExists(*TestDir))
2538   Объявляет — FString TempDir = TestDir + "~";
2539   Вызывает check(Ifm.Move(*TempDir, *TestDir, false))
2540   Вызывает check(Ifm.DeleteDirectory(*TempDir, false, true))
2542 Вызывает check(Ifm.MakeDirectory(*TestDir, true))
```

<a id="sym-1424380"></a>

## UE::IoStore::IasJournaledFileCacheTest::FSupport::DummyData

Source/Runtime/Experimental/IoStore/OnDemand/Private/JournaledCache.cpp, строка 2545 · function

```
auto UE::IoStore::IasJournaledFileCacheTest::FSupport::DummyData(uint64 Size)
```

AST · строки 2545–2549

```
2547 Объявляет — uint64 Offset = Mix() % (WorkingSize - Size);
2548 Возвращает FIoBuffer(FIoBuffer::Wrap, Working + Offset, Size)
```

<a id="sym-1424381"></a>

## UE::IoStore::IasJournaledFileCacheTest::FSupport::Mix

Source/Runtime/Experimental/IoStore/OnDemand/Private/JournaledCache.cpp, строка 2551 · function

```
uint64 UE::IoStore::IasJournaledFileCacheTest::FSupport::Mix()
```

AST · строки 2551–2551

```
2551 Возвращает Th *= 0x369dea0f31a53f85ull
```

<a id="sym-1424382"></a>

## UE::IoStore::IasJournaledFileCacheTest::MemCacheTests

Source/Runtime/Experimental/IoStore/OnDemand/Private/JournaledCache.cpp, строка 2560 · function

```
void UE::IoStore::IasJournaledFileCacheTest::MemCacheTests(FSupport & Support)
```

AST · строки 2560–2618

```
2562 Объявляет — using namespace JournaledCache;
2564 Объявляет — struct { int32 Size; int32 Expected; } TestCases[] = { { 0, 0 }, { 10, 0 }, { 1023, 511 }, { 1024, 1024 }, { 1025, 1024 }, };
2575 Перебор — for (auto& [Size, Expected] : TestCases)
2577   Объявляет — FMemCache MemCache(Size);
2579   Вызывает MemCache.Put(0x493, FIoBuffer())
2580   Вызывает MemCache.Put(0x493, Support.DummyData(0))
2581   Вызывает check(MemCache.GetCount() == 0)
2583   Вызывает MemCache.Put(0x493, Support.DummyData(513))
2584   Вызывает MemCache.Put(0xa9e, Support.DummyData(511))
2585   Вызывает check(MemCache.GetUsed() == Expected)
2587   Вызывает MemCache.Put(0x49e, Support.DummyData(11))
2588   Записывает в Expected значение (Expected == 0) ? 0 : (511 + 11)
2589   Вызывает check(MemCache.GetUsed() == Expected)
2592 Объявляет — FMemCache::PeelItems Peeled;
2594 Объявляет — FMemCache MemCache(64);
2595 Вызывает MemCache.Put(1, Support.DummyData(1))
2596 Вызывает check(MemCache.Peel(0, Peeled) == 0)
2597 Вызывает check(Peeled.Num() == 0)
2598 Вызывает check(MemCache.Peel(64, Peeled) == 1)
2599 Вызывает check(Peeled.Num() == 1)
2600 Вызывает check(MemCache.GetUsed() == 0)
2601 Вызывает Peeled.Reset()
2603 Записывает в MemCache значение FMemCache(64)
2604 Цикл — for (int32 i = 0; i < 64; ++i)
2606   Вызывает MemCache.Put(i + 1, Support.DummyData(1))
2609 Вызывает check(MemCache.Peel(32, Peeled) == 32)
2610 Вызывает check(Peeled.Num() == 32)
2611 Вызывает check(MemCache.GetUsed() == 32)
2612 Перебор — for (auto& [Key, _] : Peeled)
2614   Объявляет — FIoBuffer Data;
2615   Вызывает check(MemCache.Get(Key) == 0)
2617 Вызывает Peeled.Reset()
```

<a id="sym-1424383"></a>

## UE::IoStore::IasJournaledFileCacheTest::BigCache

Source/Runtime/Experimental/IoStore/OnDemand/Private/JournaledCache.cpp, строка 2621 · function

```
void UE::IoStore::IasJournaledFileCacheTest::BigCache(FSupport & Support)
```

AST · строки 2621–2649

```
2623 Объявляет — using namespace JournaledCache;
2625 Объявляет — FCache::FConfig Config;
2626 Записывает в Config.Path значение Support.TestDir / "big_cache"
2627 Записывает в Config.MemoryQuota значение uint32(2_Mi)
2628 Записывает в Config.DiskQuota значение 512_Mi
2629 Записывает в Config.JournalQuota значение uint32(32_Ki)
2630 Записывает в Config.DropCache значение false
2631 Объявляет — FCache Cache(MoveTemp(Config));
2633 Объявляет — uint32 FlushPeriod = 3;
2634 Цикл — for (uint32 Countdown = 1171; Countdown-- != 0;)
2636   Цикл — for (uint64 Num = (Support.Mix() % 26) + 1; Num-- != 0;)
2638     Объявляет — uint64 Size = Support.Mix() & ((128_Ki) - 1);
2639     Объявляет — FIoBuffer Data = Support.DummyData(Size);
2640     Вызывает Cache.Put(KeyGen(Data), Data)
2643   Вызывает Cache.WriteMemToDisk(uint32(768_Ki))
2644   Если ((Countdown % FlushPeriod) == 0)
2646     Вызывает Cache.Flush()
```

<a id="sym-1424384"></a>

## UE::IoStore::IasJournaledFileCacheTest::CacheTests

Source/Runtime/Experimental/IoStore/OnDemand/Private/JournaledCache.cpp, строка 2652 · function

```
void UE::IoStore::IasJournaledFileCacheTest::CacheTests(FSupport & Support)
```

AST · строки 2652–3172

```
2654 Объявляет — using namespace JournaledCache;
2657 Операция — struct FStoredData { uint64 Key; uint64 Size; uint64 Hash; }
2664 Объявляет — FCache::FConfig DefaultSettings;
2665 Записывает в DefaultSettings.Path значение Support.TestDir / "cache_tests"
2666 Записывает в DefaultSettings.MemoryQuota значение uint32(512_Ki)
2667 Записывает в DefaultSettings.DiskQuota значение 8_Mi
2668 Записывает в DefaultSettings.JournalQuota значение uint32(7_Ki)
2670 Объявляет — FCache* Cache = nullptr;
2671 Объявляет — auto NewCache = [&Cache, &Support, DefaultSettings] (bool Drop=false, const FCache::FConfig* Settings = nullptr) { delete Cache; FCache::FConfig Config = Settings ? *Settings : DefaultSettings; Config.DropCache = Drop; Cache = new FCache(MoveTemp(Config)); };
2679 Объявляет — auto PrimePuts = [&] (int64 PutMax) { TMap<uint64, FIoBuffer> Ret; while (true) { uint64 Size = Support.Mix() & ((128_Ki) - 1); if ((PutMax -= Size) < 0) { break; } FIoBuffer Data = Support.DummyData(Size); uint64 Key = KeyGen(Data); Cache->Put(Key, Data); Ret.Add(Key, Data); } return Ret; };
2696 Объявляет — uint32 WriteAllowance;
2699 Вызывает NewCache(true)
2700 Записывает в WriteAllowance значение uint32(1_Ki)
2701 Вызывает check(Cache->WriteMemToDisk(WriteAllowance) == 0)
2702 Вызывает check(Cache->Flush() == 0)
2704 Вызывает NewCache(true)
2705 Записывает в WriteAllowance значение uint32(512_Ki)
2706 Вызывает PrimePuts(WriteAllowance)
2707 Вызывает check(Cache->WriteMemToDisk(0) == 0)
2708 Вызывает check(Cache->WriteMemToDisk(WriteAllowance) > 0)
2709 Вызывает check(Cache->Flush() > 0)
2711 Объявляет — auto Validate = [&] () { struct FVisitState { FCache& Cache; const uint8* WorkRange[2]; }; auto Visitor = [] (void* Param, const FDebugCacheEntry& Entry) { auto& State = *(FVisitState*)Param; FIoBuffer Data; auto Token = State.Cache.Get(Entry.Key, Data); if (const uint8* Ptr = Data.GetData(); Ptr == nullptr) { check(Token == Entry.Key); check(State.Cache.Materialize(Token, Data, 0) == EIoErrorCode::Ok); } check(Data.GetSize() == Entry.Size); check(KeyGen(Data) == Entry.Key); const uint8* Ptr = Data.GetData(); int32 IsFromDisk = 0; IsFromDisk |= Ptr >= State.WorkRange[1]; IsFromDisk |= (Ptr + Data.GetSize()) <= State.WorkRange[0]; check(Entry.IsMemCache != IsFromDisk); }; FVisitState State = {*Cache, {Support.Working, Support.Working + Support.WorkingSize}}; return Cache->DebugVisit(&State, Visitor); };
2740 Вызывает NewCache()
2741 Вызывает check(Validate() == 0)
2743 Записывает в WriteAllowance значение uint32(512_Ki)
2746 Перебор — for (uint32 i : {1, 2, 4, 7, 11})
2748   Цикл — for (uint32 j = 0; j < i; ++j)
2750     Объявляет — FIoBuffer Data = Support.DummyData(32);
2751     Вызывает Cache->Put(KeyGen(Data), Data)
2753   Вызывает Cache->WriteMemToDisk(WriteAllowance)
2754   Вызывает check(Validate() == i)
2756   Вызывает NewCache(false)
2757   Вызывает check(Cache->Load())
2758   Вызывает check(Validate() == 0)
2762 Перебор — for (int32 i : {1, 4, 136, 137})
2764   Операция — enum { Jfi = 4 }
2765   Цикл — for (int32 j = 0; j < i; ++j)
2767     Вызывает PrimePuts(WriteAllowance)
2768     Вызывает Cache->WriteMemToDisk(WriteAllowance)
2769     Если (j % Jfi)
2771       Вызывает Cache->Flush()
2774   Объявляет — uint32 PreCount = Validate();
2776   Вызывает NewCache()
2777   Вызывает check(Cache->Load())
2779   Объявляет — uint32 PostCount = Validate();
2780   Вызывает check(!PostCount == !(i / Jfi))
2781   Вызывает check(PostCount <= PreCount)
2783 Вызывает NewCache(true)
2786 Перебор — for (int32 i : {74, 75})
2788   Цикл с условием — while (i--)
2790     Цикл — for (int32 j = 0; j < 3; ++j)
2792       Объявляет — FIoBuffer Data = Support.DummyData(64_Ki);
2793       Вызывает Cache->Put(KeyGen(Data), Data)
2794       Вызывает Cache->WriteMemToDisk(WriteAllowance)
2796     Вызывает Cache->Flush()
2798   Вызывает Validate()
2799   Вызывает NewCache(true)
2804 Объявляет — const uint32 Key = 0x493;
2805 Объявляет — const uint32 DataSize = uint32(64_Ki);
2806 Объявляет — FIoBuffer Data = Support.DummyData(DataSize);
2807 Вызывает Cache->Put(Key, Data)
2808 Перебор — for (int32 i : {0, 1})
2810   Вызывает Cache->WriteMemToDisk(uint32(16_Ki + (16_Ki * i)))
2811   Записывает в Data значение FIoBuffer()
2812   Вызывает Cache->Get(Key, Data)
2813   Вызывает check(Data.GetData() != nullptr)
2814   Вызывает check(Data.GetSize() == DataSize)
2817 Вызывает Cache->WriteMemToDisk(uint32(16_Ki))
2818 Записывает в Data значение FIoBuffer()
2819 Вызывает check(Cache->Get(Key, Data) == Key)
2820 Вызывает check(Data.GetData() == nullptr)
2822 Вызывает Cache->Flush()
2823 Вызывает NewCache()
2824 Вызывает Cache->Load()
2825 Вызывает check(Cache->Get(Key, Data) == Key)
2826 Вызывает check(Data.GetData() == nullptr)
2828 Вызывает NewCache(true)
2833 Объявляет — FIoBuffer Data;
2834 Записывает в Data значение Support.DummyData(2)
2834 Вызывает Cache->Put(1, Data)
2835 Записывает в Data значение Support.DummyData(126)
2835 Вызывает Cache->Put(2, Data)
2837 Вызывает Cache->WriteMemToDisk(32)
2838 Вызывает Cache->WriteMemToDisk(32)
2839 Вызывает Cache->WriteMemToDisk(64)
2840 Вызывает Cache->Flush()
2842 Вызывает NewCache()
2843 Вызывает Cache->Load()
2844 Записывает в Data значение FIoBuffer()
2845 Вызывает check(Cache->Get(1, Data) == 1)
2845 Вызывает check(Data.GetData() == nullptr)
2846 Вызывает check(Cache->Get(2, Data) == 2)
2846 Вызывает check(Data.GetData() == nullptr)
2848 Вызывает NewCache(true)
2853 Объявляет — FIoBuffer Data;
2854 Записывает в Data значение Support.DummyData(5)
2854 Вызывает Cache->Put(5, Data)
2855 Записывает в Data значение Support.DummyData(6)
2855 Вызывает Cache->Put(6, Data)
2856 Записывает в Data значение Support.DummyData(7)
2856 Вызывает Cache->Put(7, Data)
2857 Записывает в Data значение Support.DummyData(8)
2857 Вызывает Cache->Put(8, Data)
2861 Записывает в Data значение FIoBuffer()
2862 Вызывает Cache->Get(6, Data)
2862 Вызывает check(Data.GetData() != nullptr)
2863 Вызывает Cache->Evict(6)
2864 Записывает в Data значение FIoBuffer()
2865 Вызывает check(!Cache->Has(6))
2870 Вызывает Cache->WriteMemToDisk(uint32(1_Ki))
2871 Вызывает Cache->Flush()
2873 Записывает в Data значение FIoBuffer()
2874 Вызывает check(Cache->Get(7, Data) != 0)
2875 Вызывает Cache->Evict(7)
2876 Записывает в Data значение FIoBuffer()
2877 Вызывает check(!Cache->Has(7))
2879 Вызывает Cache->WriteMemToDisk(uint32(1_Ki))
2880 Вызывает Cache->Flush()
2882 Вызывает NewCache()
2883 Вызывает Cache->Load()
2884 Вызывает check( Cache->Has(5))
2885 Вызывает check(!Cache->Has(6))
2886 Вызывает check(!Cache->Has(7))
2887 Вызывает check( Cache->Has(8))
2892 Записывает в Data значение Support.DummyData(2_Ki)
2892 Вызывает Cache->Put(9, Data)
2893 Вызывает Cache->WriteMemToDisk(uint32(1_Ki))
2894 Вызывает Cache->Flush()
2895 Вызывает check(Cache->Has(9))
2896 Вызывает Cache->Evict(9)
2897 Вызывает check(!Cache->Has(9))
2900 Вызывает NewCache(true)
2905 Объявляет — FCache::FConfig Config;
2906 Записывает в Config.Path значение Support.TestDir / "cache_jrn_wrap"
2907 Записывает в Config.MemoryQuota значение uint32(4_Mi)
2908 Записывает в Config.DiskQuota значение 16_Mi
2909 Записывает в Config.JournalQuota значение uint32(2_Ki - 1)
2911 Вызывает NewCache(true, &Config)
2913 Объявляет — auto PutAndCommit = [&] (int64 FillCnt, uint64 SizeMax, TArrayView<int32> Allowance) { TArray<FStoredData> Ret; for(uint32 i = 0; i < FillCnt; ++i) { const uint64 Size = Support.Mix() & (SizeMax - 1); FIoBuffer Data = Support.DummyData(Size); const uint64 Key = KeyGen(Data); Ret.Push(FStoredData{Key, Size, CityHash64((const char*)Data.GetData(), uint32(Data.GetSize()))}); Cache->Put(Key, Data); const uint32 AllowanceIdx = i % Allowance.Num(); if (Allowance[AllowanceIdx]) { Cache->WriteMemToDisk(Allowance[AllowanceIdx]); if (i % 3 == 0) { Cache->Flush(); } } } Cache->Flush(); return Ret; };
2936 Объявляет — int32 Allowances[] = { int32(1_Mi) };
2937 Объявляет — auto CommittedBuffers = PutAndCommit(2048, 16_Ki, Allowances);
2939 Вызывает NewCache(false, &Config)
2940 Вызывает Cache->Load()
2942 Объявляет — uint32 Found(0), Lost(0);
2944 Перебор — for (const FStoredData& Committed : CommittedBuffers)
2946   Объявляет — FIoBuffer Data;
2947   Если (const auto Token = Cache->Get(Committed.Key, Data); Token == Committed.Key)
2949     Вызывает check(Cache->Materialize(Token, Data, 0) == EIoErrorCode::Ok)
2952   Если (Data.GetSize())
2954     Вызывает check(Data.DataSize() == Committed.Size)
2955     Объявляет — const uint64 Hash = CityHash64((const char*)Data.GetData(), uint32(Data.GetSize()));
2956     Вызывает check(Committed.Hash == Hash)
2957     Операция — ++Found
2959   Иначе
2961     Операция — ++Lost
2965 Вызывает UE_LOGF(LogIas, Display, "Journal wrap test found %u correct entries. %u entries were lost.", Found, Lost)
2966 Вызывает check(Found > 40)
2971 Объявляет — FCache::FConfig Config;
2972 Записывает в Config.Path значение Support.TestDir / "cache_jrn_wrap2"
2973 Записывает в Config.MemoryQuota значение uint32(4_Mi)
2974 Записывает в Config.DiskQuota значение uint64(16_Ki*819)
2975 Записывает в Config.JournalQuota значение uint32(2_Ki)
2977 Вызывает NewCache(true, &Config)
2979 Объявляет — auto PutAndCommit = [&] (int64 FillCnt, uint64 SizeMax, TArrayView<int32> Allowance) { TArray<FStoredData> Ret; for(uint32 i = 0; i < FillCnt; ++i) { const uint64 Size = SizeMax; FIoBuffer Data = Support.DummyData(Size); const uint64 Key = KeyGen(Data); Ret.Push(FStoredData{Key, Size, CityHash64((const char*)Data.GetData(), uint32(Data.GetSize()))}); Cache->Put(Key, Data); const uint32 AllowanceIdx = i % Allowance.Num(); if (Allowance[AllowanceIdx]) { Cache->WriteMemToDisk(Allowance[AllowanceIdx]); if (i % 3 == 0) { Cache->Flush(); } } } Cache->Flush(); return Ret; };
3002 Объявляет — int32 Allowances[] = { int32(1_Mi), 0, 0, 0, 0, int32(2_Mi), 0, 0, 0, int32(500_Ki), 0 };
3003 Объявляет — auto CommittedBuffers = PutAndCommit(2048, 16_Ki, Allowances);
3005 Вызывает NewCache(false, &Config)
3006 Вызывает Cache->Load()
3008 Объявляет — uint32 Found(0), Lost(0);
3010 Перебор — for (const FStoredData& Committed : CommittedBuffers)
3012   Объявляет — FIoBuffer Data;
3013   Если (const auto Token = Cache->Get(Committed.Key, Data); Token == Committed.Key)
3015     Вызывает check(Cache->Materialize(Token, Data, 0) == EIoErrorCode::Ok)
3018   Если (Data.GetSize())
3020     Вызывает check(Data.DataSize() == Committed.Size)
3021     Объявляет — const uint64 Hash = CityHash64((const char*)Data.GetData(), uint32(Data.GetSize()));
3022     Вызывает check(Committed.Hash == Hash)
3023     Операция — ++Found
3025   Иначе
3027     Операция — ++Lost
3031 Вызывает UE_LOGF(LogIas, Display, "Journal wrap test 2 found %u correct entries. %u entries were lost.", Found, Lost)
3032 Вызывает check(Found > 40)
3037 Объявляет — constexpr uint64 AllowanceMax = 1_Mi;
3038 Объявляет — int32 Allowances[] = { int32(Support.Mix() & (AllowanceMax-1)), int32(Support.Mix() & (AllowanceMax-1)), int32(Support.Mix() & (AllowanceMax-1)), int32(Support.Mix() & (AllowanceMax-1)), 0, 0, int32(Support.Mix() & (AllowanceMax-1)), int32(Support.Mix() & (AllowanceMax-1)), int32(Support.Mix() & (AllowanceMax-1)), int32(Support.Mix() & (AllowanceMax-1)), int32(Support.Mix() & (AllowanceMax-1)), 0, int32(Support.Mix() & (AllowanceMax-1)), int32(Support.Mix() & (AllowanceMax-1)), };
3054 Объявляет — auto PutAndCommit = [&] (int64 FillCnt, uint64 SizeMax, TArrayView<int32> Allowance) { TArray<FStoredData> Ret; for(uint32 i = 0; i < FillCnt; ++i) { const uint64 Size = Support.Mix() & (SizeMax - 1); FIoBuffer Data = Support.DummyData(Size); const uint64 Key = KeyGen(Data); Ret.Push(FStoredData{Key, Size, CityHash64((const char*)Data.GetData(), uint32(Data.GetSize()))}); Cache->Put(Key, Data); const uint32 AllowanceIdx = i % Allowance.Num(); if (Allowance[AllowanceIdx]) { Cache->WriteMemToDisk(Allowance[AllowanceIdx]); if (i % 3 == 0) { Cache->Flush(); } } } Cache->Flush(); return Ret; };
3077 Объявляет — auto CheckCommitted = [&Cache](const TArray<FStoredData>& CommittedBuffers) { uint32 Found(0); for (const FStoredData& Committed : CommittedBuffers) { FIoBuffer Data; if (const auto Token = Cache->Get(Committed.Key, Data); Token == Committed.Key) { check(Cache->Materialize(Token, Data, 0) == EIoErrorCode::Ok); } // Some items have been lost by this point, as expected if (Data.GetSize()) { check(Data.DataSize() == Committed.Size); const uint64 Hash = CityHash64((const char*)Data.GetData(), uint32(Data.GetSize())); check(Committed.Hash == Hash); ++Found; } } return Found; };
3101 Объявляет — auto CheckCached = [&Cache](const TArray<FStoredData>& CommittedBuffers) { uint32 Found(0); TArray<uint64> KnownKeys; Cache->DebugVisit(&KnownKeys, [](void* Param, const FDebugCacheEntry& Entry) { TArray<uint64>* KnownKeys = (TArray<uint64>*) Param; KnownKeys->Add(Entry.Key); }); for (uint64 Key : KnownKeys) { FIoBuffer Data; if (const auto Token = Cache->Get(Key, Data); Token == Key) { check(Cache->Materialize(Token, Data, 0) == EIoErrorCode::Ok); } if (const FStoredData* Stored = CommittedBuffers.FindByPredicate([&](const FStoredData& Entry){ return Key == Entry.Key; })) { check(Data.DataSize() == Stored->Size); const uint64 Hash = CityHash64((const char*)Data.GetData(), uint32(Data.GetSize())); check(Stored->Hash == Hash); ++Found; } } return Found; };
3129 Объявляет — FCache::FConfig Config;
3130 Записывает в Config.Path значение Support.TestDir / "cache_random"
3131 Записывает в Config.MemoryQuota значение uint32(4_Mi)
3132 Записывает в Config.DiskQuota значение 16_Mi
3133 Записывает в Config.JournalQuota значение uint32(32_Ki)
3135 Вызывает NewCache(true, &Config)
3137 Объявляет — uint32 Loops = 8;
3138 Цикл с условием — while (--Loops)
3140   Объявляет — auto CommittedBuffers = PutAndCommit(32, 1_Mi, Allowances);
3142   Объявляет — uint32 FoundBefore = CheckCached(CommittedBuffers);
3144   Вызывает NewCache(false, &Config)
3145   Вызывает Cache->Load()
3147   Объявляет — uint32 FoundAfter = CheckCommitted(CommittedBuffers);
3149   Вызывает UE_LOGF(LogIas, Display, "Random cache test found %u correct entries before reload and %u after out of %d.", FoundBefore, FoundAfter, CommittedBuffers.Num())
3150   Вызывает check(FoundBefore > 10 && FoundAfter > 10)
3155 Операция — delete Cache
```

<a id="sym-1424385"></a>

## UE::IoStore::IasJournaledFileCacheTest::CacheTests::__anonbbadf1b10e02

Source/Runtime/Experimental/IoStore/OnDemand/Private/JournaledCache.cpp, строка 2672 · function

```
UE::IoStore::IasJournaledFileCacheTest::CacheTests::__anonbbadf1b10e02(bool Drop=false, const FCache::FConfig* Settings = nullptr)
```

Лямбда AST · строки 2672–2677

```
2671 Захват лямбды — [&Cache, &Support, DefaultSettings]
2673 Операция — delete Cache
2674 Объявляет — FCache::FConfig Config = Settings ? *Settings : DefaultSettings;
2675 Записывает в Config.DropCache значение Drop
2676 Записывает в Cache значение new FCache(MoveTemp(Config))
```

<a id="sym-1424386"></a>

## UE::IoStore::IasJournaledFileCacheTest::CacheTests::__anonbbadf1b10f02

Source/Runtime/Experimental/IoStore/OnDemand/Private/JournaledCache.cpp, строка 2679 · function

```
UE::IoStore::IasJournaledFileCacheTest::CacheTests::__anonbbadf1b10f02(int64 PutMax)
```

Лямбда AST · строки 2679–2694

```
2679 Захват лямбды — [&]
2680 Объявляет — TMap<uint64, FIoBuffer> Ret;
2681 Цикл с условием — while (true)
2683   Объявляет — uint64 Size = Support.Mix() & ((128_Ki) - 1);
2684   Если ((PutMax -= Size) < 0)
2686     Выходит из ближайшего цикла или switch — break;
2688   Объявляет — FIoBuffer Data = Support.DummyData(Size);
2689   Объявляет — uint64 Key = KeyGen(Data);
2690   Вызывает Cache->Put(Key, Data)
2691   Вызывает Ret.Add(Key, Data)
2693 Возвращает Ret
```

<a id="sym-1424387"></a>

## UE::IoStore::IasJournaledFileCacheTest::CacheTests::__anonbbadf1b11002

Source/Runtime/Experimental/IoStore/OnDemand/Private/JournaledCache.cpp, строка 2711 · function

```
UE::IoStore::IasJournaledFileCacheTest::CacheTests::__anonbbadf1b11002()
```

Лямбда AST · строки 2711–2738

```
2711 Захват лямбды — [&]
2712 Операция — struct FVisitState { FCache& Cache; const uint8* WorkRange[2]; }
2716 Объявляет — auto Visitor = [] (void* Param, const FDebugCacheEntry& Entry) { auto& State = *(FVisitState*)Param; FIoBuffer Data; auto Token = State.Cache.Get(Entry.Key, Data); if (const uint8* Ptr = Data.GetData(); Ptr == nullptr) { check(Token == Entry.Key); check(State.Cache.Materialize(Token, Data, 0) == EIoErrorCode::Ok); } check(Data.GetSize() == Entry.Size); check(KeyGen(Data) == Entry.Key); const uint8* Ptr = Data.GetData(); int32 IsFromDisk = 0; IsFromDisk |= Ptr >= State.WorkRange[1]; IsFromDisk |= (Ptr + Data.GetSize()) <= State.WorkRange[0]; check(Entry.IsMemCache != IsFromDisk); };
2736 Объявляет — FVisitState State = {*Cache, {Support.Working, Support.Working + Support.WorkingSize}};
2737 Возвращает Cache->DebugVisit(&State, Visitor)
```

<a id="sym-1424388"></a>

## UE::IoStore::IasJournaledFileCacheTest::CacheTests::__anonbbadf1b11002::__anonbbadf1b11102

Source/Runtime/Experimental/IoStore/OnDemand/Private/JournaledCache.cpp, строка 2716 · function

```
UE::IoStore::IasJournaledFileCacheTest::CacheTests::__anonbbadf1b11002::__anonbbadf1b11102(void* Param, const FDebugCacheEntry& Entry)
```

Лямбда AST · строки 2716–2735

```
2716 Захват лямбды — []
2717 Объявляет — auto& State = *(FVisitState*)Param;
2719 Объявляет — FIoBuffer Data;
2720 Объявляет — auto Token = State.Cache.Get(Entry.Key, Data);
2721 Если (const uint8* Ptr = Data.GetData(); Ptr == nullptr)
2723   Вызывает check(Token == Entry.Key)
2724   Вызывает check(State.Cache.Materialize(Token, Data, 0) == EIoErrorCode::Ok)
2727 Вызывает check(Data.GetSize() == Entry.Size)
2728 Вызывает check(KeyGen(Data) == Entry.Key)
2730 Объявляет — const uint8* Ptr = Data.GetData();
2731 Объявляет — int32 IsFromDisk = 0;
2732 Обновляет IsFromDisk операцией |= с Ptr >= State.WorkRange[1]
2733 Обновляет IsFromDisk операцией |= с (Ptr + Data.GetSize()) <= State.WorkRange[0]
2734 Вызывает check(Entry.IsMemCache != IsFromDisk)
```

<a id="sym-1424389"></a>

## UE::IoStore::IasJournaledFileCacheTest::CacheTests::__anonbbadf1b11302

Source/Runtime/Experimental/IoStore/OnDemand/Private/JournaledCache.cpp, строка 2913 · function

```
UE::IoStore::IasJournaledFileCacheTest::CacheTests::__anonbbadf1b11302(int64 FillCnt, uint64 SizeMax, TArrayView<int32> Allowance)
```

Лямбда AST · строки 2913–2934

```
2913 Захват лямбды — [&]
2914 Объявляет — TArray<FStoredData> Ret;
2915 Цикл — for(uint32 i = 0; i < FillCnt; ++i)
2917   Объявляет — const uint64 Size = Support.Mix() & (SizeMax - 1);
2918   Объявляет — FIoBuffer Data = Support.DummyData(Size);
2919   Объявляет — const uint64 Key = KeyGen(Data);
2920   Вызывает Ret.Push(FStoredData{Key, Size, CityHash64((const char*)Data.GetData(), uint32(Data.GetSize()))})
2921   Вызывает Cache->Put(Key, Data)
2922   Объявляет — const uint32 AllowanceIdx = i % Allowance.Num();
2923   Если (Allowance[AllowanceIdx])
2925     Вызывает Cache->WriteMemToDisk(Allowance[AllowanceIdx])
2926     Если (i % 3 == 0)
2928       Вызывает Cache->Flush()
2932 Вызывает Cache->Flush()
2933 Возвращает Ret
```

<a id="sym-1424390"></a>

## UE::IoStore::IasJournaledFileCacheTest::CacheTests::__anonbbadf1b11402

Source/Runtime/Experimental/IoStore/OnDemand/Private/JournaledCache.cpp, строка 2979 · function

```
UE::IoStore::IasJournaledFileCacheTest::CacheTests::__anonbbadf1b11402(int64 FillCnt, uint64 SizeMax, TArrayView<int32> Allowance)
```

Лямбда AST · строки 2979–3000

```
2979 Захват лямбды — [&]
2980 Объявляет — TArray<FStoredData> Ret;
2981 Цикл — for(uint32 i = 0; i < FillCnt; ++i)
2983   Объявляет — const uint64 Size = SizeMax;
2984   Объявляет — FIoBuffer Data = Support.DummyData(Size);
2985   Объявляет — const uint64 Key = KeyGen(Data);
2986   Вызывает Ret.Push(FStoredData{Key, Size, CityHash64((const char*)Data.GetData(), uint32(Data.GetSize()))})
2987   Вызывает Cache->Put(Key, Data)
2988   Объявляет — const uint32 AllowanceIdx = i % Allowance.Num();
2989   Если (Allowance[AllowanceIdx])
2991     Вызывает Cache->WriteMemToDisk(Allowance[AllowanceIdx])
2992     Если (i % 3 == 0)
2994       Вызывает Cache->Flush()
2998 Вызывает Cache->Flush()
2999 Возвращает Ret
```

<a id="sym-1424391"></a>

## UE::IoStore::IasJournaledFileCacheTest::CacheTests::__anonbbadf1b11502

Source/Runtime/Experimental/IoStore/OnDemand/Private/JournaledCache.cpp, строка 3054 · function

```
UE::IoStore::IasJournaledFileCacheTest::CacheTests::__anonbbadf1b11502(int64 FillCnt, uint64 SizeMax, TArrayView<int32> Allowance)
```

Лямбда AST · строки 3054–3075

```
3054 Захват лямбды — [&]
3055 Объявляет — TArray<FStoredData> Ret;
3056 Цикл — for(uint32 i = 0; i < FillCnt; ++i)
3058   Объявляет — const uint64 Size = Support.Mix() & (SizeMax - 1);
3059   Объявляет — FIoBuffer Data = Support.DummyData(Size);
3060   Объявляет — const uint64 Key = KeyGen(Data);
3061   Вызывает Ret.Push(FStoredData{Key, Size, CityHash64((const char*)Data.GetData(), uint32(Data.GetSize()))})
3062   Вызывает Cache->Put(Key, Data)
3063   Объявляет — const uint32 AllowanceIdx = i % Allowance.Num();
3064   Если (Allowance[AllowanceIdx])
3066     Вызывает Cache->WriteMemToDisk(Allowance[AllowanceIdx])
3067     Если (i % 3 == 0)
3069       Вызывает Cache->Flush()
3073 Вызывает Cache->Flush()
3074 Возвращает Ret
```

<a id="sym-1424392"></a>

## UE::IoStore::IasJournaledFileCacheTest::CacheTests::__anonbbadf1b11602

Source/Runtime/Experimental/IoStore/OnDemand/Private/JournaledCache.cpp, строка 3078 · function

```
UE::IoStore::IasJournaledFileCacheTest::CacheTests::__anonbbadf1b11602(const TArray<FStoredData>& CommittedBuffers)
```

Лямбда AST · строки 3078–3099

```
3077 Захват лямбды — [&Cache]
3079 Объявляет — uint32 Found(0);
3081 Перебор — for (const FStoredData& Committed : CommittedBuffers)
3083   Объявляет — FIoBuffer Data;
3084   Если (const auto Token = Cache->Get(Committed.Key, Data); Token == Committed.Key)
3086     Вызывает check(Cache->Materialize(Token, Data, 0) == EIoErrorCode::Ok)
3089   Если (Data.GetSize())
3091     Вызывает check(Data.DataSize() == Committed.Size)
3092     Объявляет — const uint64 Hash = CityHash64((const char*)Data.GetData(), uint32(Data.GetSize()));
3093     Вызывает check(Committed.Hash == Hash)
3094     Операция — ++Found
3098 Возвращает Found
```

<a id="sym-1424393"></a>

## UE::IoStore::IasJournaledFileCacheTest::CacheTests::__anonbbadf1b11702

Source/Runtime/Experimental/IoStore/OnDemand/Private/JournaledCache.cpp, строка 3102 · function

```
UE::IoStore::IasJournaledFileCacheTest::CacheTests::__anonbbadf1b11702(const TArray<FStoredData>& CommittedBuffers)
```

Лямбда AST · строки 3102–3127

```
3101 Захват лямбды — [&Cache]
3103 Объявляет — uint32 Found(0);
3104 Объявляет — TArray<uint64> KnownKeys;
3105 Вызывает Cache->DebugVisit(&KnownKeys, [](void* Param, const FDebugCacheEntry& Entry) { TArray<uint64>* KnownKeys = (TArray<uint64>*) Param; KnownKeys->Add(Entry.Key); })
3111 Перебор — for (uint64 Key : KnownKeys)
3113   Объявляет — FIoBuffer Data;
3114   Если (const auto Token = Cache->Get(Key, Data); Token == Key)
3116     Вызывает check(Cache->Materialize(Token, Data, 0) == EIoErrorCode::Ok)
3118   Если (const FStoredData* Stored = CommittedBuffers.FindByPredicate([&](const FStoredData& Entry){ return Key == Entry.Key; }))
3120     Вызывает check(Data.DataSize() == Stored->Size)
3121     Объявляет — const uint64 Hash = CityHash64((const char*)Data.GetData(), uint32(Data.GetSize()));
3122     Вызывает check(Stored->Hash == Hash)
3123     Операция — ++Found
3126 Возвращает Found
```

<a id="sym-1424394"></a>

## UE::IoStore::IasJournaledFileCacheTest::CacheTests::__anonbbadf1b11702::__anonbbadf1b11802

Source/Runtime/Experimental/IoStore/OnDemand/Private/JournaledCache.cpp, строка 3106 · function

```
UE::IoStore::IasJournaledFileCacheTest::CacheTests::__anonbbadf1b11702::__anonbbadf1b11802(void* Param, const FDebugCacheEntry& Entry)
```

Лямбда AST · строки 3106–3109

```
3105 Захват лямбды — []
3107 Объявляет — TArray<uint64>* KnownKeys = (TArray<uint64>*) Param;
3108 Вызывает KnownKeys->Add(Entry.Key)
```

<a id="sym-1424395"></a>

## UE::IoStore::IasJournaledFileCacheTest::CacheTests::__anonbbadf1b11702::__anonbbadf1b11902

Source/Runtime/Experimental/IoStore/OnDemand/Private/JournaledCache.cpp, строка 3118 · function

```
UE::IoStore::IasJournaledFileCacheTest::CacheTests::__anonbbadf1b11702::__anonbbadf1b11902(const FStoredData& Entry)
```

Лямбда AST · строки 3118–3118

```
3118 Захват лямбды — [&]
3118 Возвращает Key == Entry.Key
```

<a id="sym-1424396"></a>

## UE::IoStore::IasJournaledFileCacheTest::MiscTests

Source/Runtime/Experimental/IoStore/OnDemand/Private/JournaledCache.cpp, строка 3175 · function

```
void UE::IoStore::IasJournaledFileCacheTest::MiscTests(FSupport & Support)
```

AST с фрагментами · строки 3175–3228

```
3177 Объявляет — using namespace JournaledCache;
3179 Объявляет — FIasCacheConfig Config;
3180 Записывает в Config.Name значение TEXT("misc")
3183 Вызывает Support.CleanFs()
3184 Объявляет — FDiskCacheGovernor Gov;
3185 Объявляет — auto Jc = MakeIasCache(*Support.TestDir, Config, Gov);
3186 Вызывает check(Jc.IsValid())
3187 Вызывает Jc.Reset()
3191 Вызывает Support.CleanFs()
3192 Перебор — for (int32 i : { 0, 1 })
3194   Объявляет — const TCHAR* TestName = TEXT("m/i/s/c");
3195   Записывает в Config.Name значение TestName + i
3196   Объявляет — FDiskCacheGovernor Gov;
3197   Объявляет — auto Jc = MakeIasCache(*Support.TestDir, Config, Gov);
3198   Вызывает check(Jc.IsValid())
3199   Вызывает Jc.Reset()
3201 Записывает в Config.Name значение TEXT("misc")
3205 Записывает в Config.Name значение TEXT("Blocked")
3207 Перебор — for (int32 i : { 0, 1 })
3209   Вызывает Support.CleanFs()
3211   Объявляет — FString Blocker = Support.TestDir;
3212   Обновляет Blocker операцией /= с GetCacheFsDir()
3213   Обновляет Blocker операцией /= с FString(Config.Name)
3214   Обновляет Blocker операцией += с GetCacheFsSuffix()
3215   Если (i == 1)
3217     Обновляет Blocker операцией += с GetCacheJrnSuffix()
3220   Объявляет — IFileManager& Ifm = IFileManager::Get();
3221   Вызывает check(Ifm.MakeDirectory(*Blocker, true))
3223   Объявляет — FDiskCacheGovernor Gov;
3224   Объявляет — auto Jc = MakeIasCache(*Support.TestDir, Config, Gov);
3225   Вызывает check(!Jc.IsValid())
```

<a id="sym-1424397"></a>

## UE::IoStore::IasJournaledFileCacheTest::Truncation

Source/Runtime/Experimental/IoStore/OnDemand/Private/JournaledCache.cpp, строка 3231 · function

```
void UE::IoStore::IasJournaledFileCacheTest::Truncation(FSupport & Support)
```

AST · строки 3231–3293

```
3235 Объявляет — using namespace JournaledCache;
3237 Объявляет — const ANSICHAR* CacheName = "truncate";
3238 Объявляет — FString CachePath = Support.TestDir / CacheName;
3240 Цикл — for (uint32 i = 0; i < 512; ++i)
3242   Вызывает Support.CleanFs()
3244   Объявляет — auto NewCache = [&CachePath] { FCache::FConfig Config; Config.Path = CachePath; Config.MemoryQuota = uint32(2_Mi); Config.DiskQuota = 512_Mi; Config.JournalQuota = uint32(128_Ki); Config.DropCache = false; return new FCache(MoveTemp(Config)); };
3255   Объявляет — FCache* Cache = NewCache();
3256   Операция — enum { PhraseNum = 31, EntryNum = 13 }
3257   Цикл — for (uint32 p = 0; p < PhraseNum; ++p)
3259     Цикл — for (uint32 e = 0; e < EntryNum; ++e)
3261       Объявляет — uint32 Size = (e & 1) ? 37 : 11;
3262       Объявляет — FIoBuffer Data = Support.DummyData(Size);
3263       Вызывает Cache->Put(KeyGen(Data), Data)
3264       Вызывает Cache->WriteMemToDisk(1 << 30)
3266     Вызывает Cache->Flush()
3268   Операция — delete Cache
3271   Записывает в Cache значение NewCache()
3272   Вызывает Cache->Load()
3273   Операция — delete Cache
3276   Объявляет — FString JrnPath = Support.TestDir;
3277   Обновляет JrnPath операцией /= с FString(CacheName)
3278   Обновляет JrnPath операцией += с GetCacheJrnSuffix()
3280   Объявляет — IPlatformFile& Ipf = IPlatformFile::GetPlatformPhysical();
3281   Объявляет — IFileHandle* JrnFile = Ipf.OpenWrite(*JrnPath, true, true);
3282   Объявляет — uint64 JrnSize = JrnFile->Size();
3283   Вызывает check(JrnSize > i)
3284   Обновляет JrnSize операцией -= с i
3285   Вызывает JrnFile->Truncate(JrnSize)
3286   Операция — delete JrnFile
3289   Записывает в Cache значение NewCache()
3290   Вызывает Cache->Load()
3291   Операция — delete Cache
```

<a id="sym-1424398"></a>

## UE::IoStore::IasJournaledFileCacheTest::Truncation::__anonbbadf1b11a02

Source/Runtime/Experimental/IoStore/OnDemand/Private/JournaledCache.cpp, строка 3244 · function

```
UE::IoStore::IasJournaledFileCacheTest::Truncation::__anonbbadf1b11a02
```

Лямбда AST · строки 3244–3252

```
3244 Захват лямбды — [&CachePath]
3245 Объявляет — FCache::FConfig Config;
3246 Записывает в Config.Path значение CachePath
3247 Записывает в Config.MemoryQuota значение uint32(2_Mi)
3248 Записывает в Config.DiskQuota значение 512_Mi
3249 Записывает в Config.JournalQuota значение uint32(128_Ki)
3250 Записывает в Config.DropCache значение false
3251 Возвращает new FCache(MoveTemp(Config))
```

<a id="sym-1424399"></a>

## UE::IoStore::IasJournaledFileCacheTest::Tests

Source/Runtime/Experimental/IoStore/OnDemand/Private/JournaledCache.cpp, строка 3296 · function

```
void UE::IoStore::IasJournaledFileCacheTest::Tests(const TCHAR * CacheDir=nullptr)
```

AST · строки 3296–3304

```
3298 Объявляет — FSupport Support(CacheDir);
3299 Вызывает MiscTests(Support)
3300 Вызывает MemCacheTests(Support)
3301 Вызывает CacheTests(Support)
3302 Вызывает BigCache(Support)
3303 Вызывает Truncation(Support)
```

<a id="sym-1424400"></a>

## UE::IoStore::LatencyTest

Source/Runtime/Experimental/IoStore/OnDemand/Private/LatencyTesting.cpp, строка 19 · function

```
void UE::IoStore::LatencyTest(FAnsiStringView InUrl,FAnsiStringView InPath,uint32 TimeOutMs,TArrayView<int32> OutResults)
```

AST · строки 19–90

```
21 Объявляет — using namespace HTTP;
23 Объявляет — FConnectionPool::FParams PoolParams;
24 Вызывает PoolParams.SetHostFromUrl(InUrl)
25 Записывает в PoolParams.ConnectionCount значение 1
26 Записывает в PoolParams.HttpVersion значение (GIaxHttpVersion == 2) ? EHttpVersion::Two : EHttpVersion::One
27 Если (PoolParams.HttpVersion == EHttpVersion::Two)
29   Записывает в PoolParams.VerifyCert значение FCertRoots::Default()
32 Объявляет — FConnectionPool Pool(PoolParams);
33 Вызывает Pool.Resolve()
35 Объявляет — TAnsiStringBuilder<512> ConnectionDesc;
36 Вызывает Pool.Describe(ConnectionDesc)
37 Вызывает UE_LOGFMT(LogIas, Log, "Testing endpoint {Url}", ConnectionDesc.ToString())
39 Объявляет — TAnsiStringBuilder<256> AnsiPath;
40 Если (!InPath.StartsWith(TEXT('/')))
42   Операция — AnsiPath << '/'
44 Операция — AnsiPath << InPath
46 Объявляет — FEventLoop Loop;
47 Вызывает Loop.SetFailTimeout(TimeOutMs)
49 Перебор — for (int32& Result : OutResults)
51   Объявляет — bool Ok = false;
53   Объявляет — FRequest Request = Loop.Request("HEAD", AnsiPath, Pool);
54   Вызывает Loop.Send(MoveTemp(Request), [&](const FTicketStatus& Status) { if (Status.GetId() == FTicketStatus::EId::Error) { FTicketStatus::FError Error = Status.GetError(); UE_LOGFMT(LogIas, Warning, "LatencyTest Error: 'HEAD {Url}{Path}' {ErrorReason} ({ErrorCode})", InUrl, AnsiPath, Error.Reason, Error.Code); return; } else if (Status.GetId() != FTicketStatus::EId::Response) { return; } const FResponse& Response = Status.GetResponse(); Ok = (Response.GetStatus() == EStatusCodeClass::Successful); if (Response.GetStatus() == EStatusCodeClass::Successful) { Ok = true; } else { UE_LOGFMT(LogIas, Warning, "LatencyTest Failed: 'HEAD {Url}{Path}' HTTP response ({ResponseCode})", InUrl, AnsiPath, Response.GetStatusCode()); } })
80   Объявляет — const double StartTime = FPlatformTime::Seconds();
82   Цикл с условием — while (Loop.Tick(TimeOutMs) != 0)
87   Объявляет — const int32 TimeMs = FMath::RoundToInt32((FPlatformTime::Seconds() - StartTime) * 1000.0);
88   Записывает в Result значение Ok ? TimeMs : -1
```

<a id="sym-1424401"></a>

## UE::IoStore::LatencyTest::__anonb94f08270102

Source/Runtime/Experimental/IoStore/OnDemand/Private/LatencyTesting.cpp, строка 55 · function

```
UE::IoStore::LatencyTest::__anonb94f08270102(const FTicketStatus& Status)
```

Лямбда AST · строки 55–78

```
54 Захват лямбды — [&]
56 Если (Status.GetId() == FTicketStatus::EId::Error)
58   Объявляет — FTicketStatus::FError Error = Status.GetError();
59   Вызывает UE_LOGFMT(LogIas, Warning, "LatencyTest Error: 'HEAD {Url}{Path}' {ErrorReason} ({ErrorCode})", InUrl, AnsiPath, Error.Reason, Error.Code)
60   Завершает вызов без значения
62 Иначе
62   Если (Status.GetId() != FTicketStatus::EId::Response)
64     Завершает вызов без значения
67 Объявляет — const FResponse& Response = Status.GetResponse();
68 Записывает в Ok значение (Response.GetStatus() == EStatusCodeClass::Successful)
70 Если (Response.GetStatus() == EStatusCodeClass::Successful)
72   Записывает в Ok значение true
74 Иначе
76   Вызывает UE_LOGFMT(LogIas, Warning, "LatencyTest Failed: 'HEAD {Url}{Path}' HTTP response ({ResponseCode})", InUrl, AnsiPath, Response.GetStatusCode())
```

<a id="sym-1424402"></a>

## UE::IoStore::ConnectionTest

Source/Runtime/Experimental/IoStore/OnDemand/Private/LatencyTesting.cpp, строка 92 · function

```
bool UE::IoStore::ConnectionTest(FAnsiStringView Url,FAnsiStringView Path,uint32 TimeoutMs)
```

AST · строки 92–112

```
94 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(IasBackend::ConnectionTest)
96 Объявляет — int32 Results[4] = {};
97 Вызывает LatencyTest(Url, Path, TimeoutMs, MakeArrayView(Results))
99 Если (Results[0] >= 0 || Results[1] >= 0 || Results[2] >= 0 || Results[3] >= 0)
101   Ветка препроцессора — #if !UE_BUILD_SHIPPING
102     Вызывает UE_LOGFMT(LogIas, Display, "Endpoint '{Url}' latency test (ms): {Result0} {Result1} {Result2} {Result3}", Url, Results[0], Results[1], Results[2], Results[3])
106   Возвращает true
108 Иначе
110   Возвращает false
```

<a id="sym-1424403"></a>

## UE::IoStore::ConnectionTest

Source/Runtime/Experimental/IoStore/OnDemand/Private/LatencyTesting.cpp, строка 114 · function

```
int32 UE::IoStore::ConnectionTest(TConstArrayView<FAnsiString> Urls,FAnsiStringView Path,uint32 TimeoutMs,std::atomic_bool & bCancel)
```

AST · строки 114–129

```
116 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(IasBackend::ConnectionTest)
118 Цикл — for (int32 Idx = 0; Idx < Urls.Num() && !bCancel.load(std::memory_order_relaxed); ++Idx)
120   Объявляет — int32 LatencyMs = -1;
121   Вызывает LatencyTest(Urls[Idx], Path, TimeoutMs, MakeArrayView(&LatencyMs, 1))
122   Если (LatencyMs >= 0)
124     Возвращает Idx
128 Возвращает INDEX_NONE
```

<a id="sym-1424404"></a>

## UE::IoStore::LatencyTest

Source/Runtime/Experimental/IoStore/OnDemand/Private/LatencyTesting.h, строка 18 · prototype

```
void UE::IoStore::LatencyTest(FAnsiStringView Url,FAnsiStringView Path,uint32 TimeoutMs,TArrayView<int32> OutResults)
```

[Разбор связанной реализации](symbols-1425.md#sym-1424400)

Комментарий исходника

```
Tests a single url.

@param Url			The url to be tested
@param Path			The path on the CDN to be tested
@param TimeoutMs		How long to wait for a response (in ms) before timing out
@param OutResults	A pre-sized array to hold the results. One latency test will be made per element in this container.
```

<a id="sym-1424405"></a>

## UE::IoStore::ConnectionTest

Source/Runtime/Experimental/IoStore/OnDemand/Private/LatencyTesting.h, строка 30 · prototype

```
bool UE::IoStore::ConnectionTest(FAnsiStringView Url,FAnsiStringView Path,uint32 TimeoutMs)
```

[Разбор связанной реализации](symbols-1425.md#sym-1424402)

Комментарий исходника

```
An easy way to test if a valid connection can be made to a CDN or not. Instead of returning the latency to the CDN this
function returns if the CDN can be contacted at all.

@param Url			The url to be tested
@param Path			The path on the CDN to be tested
@param TimeoutMs		How long to wait for a response (in ms) before timing out

@return True if the CDN can be reached and false if it cannot.
```

<a id="sym-1424406"></a>

## UE::IoStore::ConnectionTest

Source/Runtime/Experimental/IoStore/OnDemand/Private/LatencyTesting.h, строка 42 · prototype

```
int32 UE::IoStore::ConnectionTest(TConstArrayView<FAnsiString> Urls,FAnsiStringView Path,uint32 TimeoutMs,std::atomic_bool & bCancel)
```

[Разбор связанной реализации](symbols-1425.md#sym-1424403)

Комментарий исходника

```
Runs latency tests on a list of urls to find the first CDN that can be reached.

@param Urls			A list of urls that should be tested
@param Path			The path on the CDN(s) to be tested
@param TimeoutMs		How long to wait for a response (in ms) before timing out
@param bCancel		Provides a way for the caller to cancel the tests. When this bool is set to true the test will
					attempt to exit as fast as possible, usually when the next latency test has completed.
@return				The index of the CDN that was successfully reached. INDEX_NONE will be returned if no CDN could be reached.
```

<a id="sym-1424407"></a>

## UE::IoStore::FBackendStatus::IsHttpEnabled

Source/Runtime/Experimental/IoStore/OnDemand/Private/OnDemandBackendStatus.cpp, строка 14 · function

```
bool UE::IoStore::FBackendStatus::IsHttpEnabled(EIoChunkType ChunkType) const
```

AST · строки 14–20

```
16 Объявляет — const uint8 CurrentFlags = Flags.load(std::memory_order_relaxed);
17 Возвращает IsHttpEnabled(CurrentFlags) && (ChunkType != EIoChunkType::OptionalBulkData || ((CurrentFlags & uint8(EFlags::HttpBulkOptionalDisabled)) == 0 && GIasHttpOptionalBulkDataEnabled))
```

<a id="sym-1424408"></a>

## UE::IoStore::FBackendStatus::ToString

Source/Runtime/Experimental/IoStore/OnDemand/Private/OnDemandBackendStatus.cpp, строка 22 · function

```
void UE::IoStore::FBackendStatus::ToString(FStringBuilderBase & Builder) const
```

AST · строки 22–54

```
24 Если (IsCacheEnabled())
26   Операция — Builder << TEXT("Caching - Enabled")
28 Иначе
30   Операция — Builder << TEXT("Caching - Disabled")
33 Операция — Builder << TEXT(" | ")
35 Если (IsHttpEnabled())
37   Операция — Builder << TEXT("Http - Enabled")
39 Иначе
41   Операция — Builder << TEXT("Http - Disabled")
44 Операция — Builder << TEXT(" | ")
46 Если (IsHttpEnabled(EIoChunkType::OptionalBulkData))
48   Операция — Builder << TEXT("Optional Mips Enabled")
50 Иначе
52   Операция — Builder << TEXT("Optional Mips Disabled")
```

<a id="sym-1424409"></a>

## UE::IoStore::FBackendStatus::IsHttpEnabled

Source/Runtime/Experimental/IoStore/OnDemand/Private/OnDemandBackendStatus.cpp, строка 56 · function

```
bool UE::IoStore::FBackendStatus::IsHttpEnabled(uint8 FlagsToTest)
```

AST · строки 56–60

```
58 Объявляет — constexpr uint8 HttpFlags = uint8(EFlags::HttpEnabled);
59 Возвращает ((FlagsToTest & HttpFlags) == uint8(EFlags::HttpEnabled)) && GIasHttpEnabled
```

<a id="sym-1424410"></a>

## UE::IoStore::FBackendStatus::AddOrRemoveFlags

Source/Runtime/Experimental/IoStore/OnDemand/Private/OnDemandBackendStatus.cpp, строка 62 · function

```
void UE::IoStore::FBackendStatus::AddOrRemoveFlags(EFlags FlagsToAddOrRemove,bool bValue,const TCHAR * DebugText)
```

AST · строки 62–79

```
64 Объявляет — const uint8 PrevFlags = AddOrRemoveFlags(FlagsToAddOrRemove, bValue);
66 Объявляет — TStringBuilder<128> Sb;
68 Операция — Sb.Append(DebugText) << TEXT(" '")
71 Операция — Sb.Append(bValue ? TEXT("true") : TEXT("false")) << TEXT("', backend status '(") << EFlags(PrevFlags) << TEXT(") -> (") << EFlags(Flags.load(std::memory_order_relaxed)) << TEXT(")'")
78 Вызывает UE_LOGFMT(LogIas, Log, "{Message}", Sb)
```

<a id="sym-1424411"></a>

## UE::IoStore::operator <<

Source/Runtime/Experimental/IoStore/OnDemand/Private/OnDemandBackendStatus.cpp, строка 81 · function

```
FStringBuilderBase & UE::IoStore::operator <<(FStringBuilderBase & Sb,FBackendStatus::EFlags StatusFlags)
```

Границы Ctags · строки 81–108

```
83 Если (StatusFlags == FBackendStatus::EFlags::None)
85   Вызывает Sb.Append(TEXT("None"))
86   Возвращает Sb
89 Объявляет — bool bFirst = true;
90 Объявляет — auto AppendIf = [StatusFlags, &Sb, &bFirst](FBackendStatus::EFlags Contains, const TCHAR* Str) { if (uint8(StatusFlags) & uint8(Contains)) { if (!bFirst) { Sb.AppendChar(TEXT('|')); } Sb.Append(Str); bFirst = false; } };
103 Вызывает AppendIf(FBackendStatus::EFlags::CacheEnabled, TEXT("CacheEnabled"))
104 Вызывает AppendIf(FBackendStatus::EFlags::HttpEnabled, TEXT("HttpEnabled"))
105 Вызывает AppendIf(FBackendStatus::EFlags::HttpBulkOptionalDisabled, TEXT("HttpBulkOptionalDisabled"))
107 Возвращает Sb
```

<a id="sym-1424412"></a>

## UE::IoStore::operator <<::__anonc2ea690b0102

Source/Runtime/Experimental/IoStore/OnDemand/Private/OnDemandBackendStatus.cpp, строка 91 · function

```
UE::IoStore::operator <<::__anonc2ea690b0102(FBackendStatus::EFlags Contains, const TCHAR* Str)
```

Лямбда AST · строки 91–101

```
90 Захват лямбды — [StatusFlags, &Sb, &bFirst]
92 Если (uint8(StatusFlags) & uint8(Contains))
94   Если (!bFirst)
96     Вызывает Sb.AppendChar(TEXT('|'))
98   Вызывает Sb.Append(Str)
99   Записывает в bFirst значение false
```

<a id="sym-1424413"></a>

## UE::IoStore::FBackendStatus::IsHttpEnabled

Source/Runtime/Experimental/IoStore/OnDemand/Private/OnDemandBackendStatus.h, строка 28 · function

```
bool UE::IoStore::FBackendStatus::IsHttpEnabled() const
```

AST · строки 28–31

```
30 Возвращает IsHttpEnabled(Flags.load(std::memory_order_relaxed))
```

<a id="sym-1424414"></a>

## UE::IoStore::FBackendStatus::IsHttpEnabled

Source/Runtime/Experimental/IoStore/OnDemand/Private/OnDemandBackendStatus.h, строка 33 · prototype

```
bool UE::IoStore::FBackendStatus::IsHttpEnabled(EIoChunkType ChunkType) const
```

[Разбор связанной реализации](symbols-1425.md#sym-1424407)

<a id="sym-1424415"></a>

## UE::IoStore::FBackendStatus::IsCacheEnabled

Source/Runtime/Experimental/IoStore/OnDemand/Private/OnDemandBackendStatus.h, строка 35 · function

```
bool UE::IoStore::FBackendStatus::IsCacheEnabled() const
```

Возвращает результат HasAnyFlags с аргументами EFlags::CacheEnabled. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 35–38

```
37 Возвращает HasAnyFlags(EFlags::CacheEnabled)
```

<a id="sym-1424416"></a>

## UE::IoStore::FBackendStatus::IsCacheWriteable

Source/Runtime/Experimental/IoStore/OnDemand/Private/OnDemandBackendStatus.h, строка 40 · function

```
bool UE::IoStore::FBackendStatus::IsCacheWriteable() const
```

AST · строки 40–44

```
42 Объявляет — const uint8 CurrentFlags = Flags.load(std::memory_order_relaxed);
43 Возвращает (CurrentFlags & uint8(EFlags::CacheEnabled)) && IsHttpEnabled(CurrentFlags)
```

<a id="sym-1424417"></a>

## UE::IoStore::FBackendStatus::IsCacheReadOnly

Source/Runtime/Experimental/IoStore/OnDemand/Private/OnDemandBackendStatus.h, строка 46 · function

```
bool UE::IoStore::FBackendStatus::IsCacheReadOnly() const
```

AST · строки 46–50

```
48 Объявляет — const uint8 CurrentFlags = Flags.load(std::memory_order_relaxed);
49 Возвращает (CurrentFlags & uint8(EFlags::CacheEnabled)) && !IsHttpEnabled(CurrentFlags)
```

<a id="sym-1424418"></a>

## UE::IoStore::FBackendStatus::SetHttpEnabled

Source/Runtime/Experimental/IoStore/OnDemand/Private/OnDemandBackendStatus.h, строка 52 · function

```
void UE::IoStore::FBackendStatus::SetHttpEnabled(bool bEnabled)
```

AST · строки 52–56

```
54 Вызывает AddOrRemoveFlags(EFlags::HttpEnabled, bEnabled, TEXT("HTTP streaming enabled"))
55 Вызывает FGenericCrashContext::SetEngineData(TEXT("IAS.Enabled"), bEnabled ? TEXT("true") : TEXT("false"))
```

<a id="sym-1424419"></a>

## UE::IoStore::FBackendStatus::SetHttpOptionalBulkEnabled

Source/Runtime/Experimental/IoStore/OnDemand/Private/OnDemandBackendStatus.h, строка 58 · function

```
void UE::IoStore::FBackendStatus::SetHttpOptionalBulkEnabled(bool bEnabled)
```

AST · строки 58–61

```
60 Вызывает AddOrRemoveFlags(EFlags::HttpBulkOptionalDisabled, bEnabled == false, TEXT("HTTP streaming of optional bulk data disabled"))
```

<a id="sym-1424420"></a>

## UE::IoStore::FBackendStatus::SetCacheEnabled

Source/Runtime/Experimental/IoStore/OnDemand/Private/OnDemandBackendStatus.h, строка 63 · function

```
void UE::IoStore::FBackendStatus::SetCacheEnabled(bool bEnabled)
```

AST · строки 63–66

```
65 Вызывает AddOrRemoveFlags(EFlags::CacheEnabled, bEnabled, TEXT("Cache enabled"))
```

<a id="sym-1424421"></a>

## UE::IoStore::FBackendStatus::ToString

Source/Runtime/Experimental/IoStore/OnDemand/Private/OnDemandBackendStatus.h, строка 68 · prototype

```
void UE::IoStore::FBackendStatus::ToString(FStringBuilderBase & Builder) const
```

[Разбор связанной реализации](symbols-1425.md#sym-1424408)

<a id="sym-1424422"></a>

## UE::IoStore::FBackendStatus::IsHttpEnabled

Source/Runtime/Experimental/IoStore/OnDemand/Private/OnDemandBackendStatus.h, строка 72 · prototype

```
bool UE::IoStore::FBackendStatus::IsHttpEnabled(uint8 FlagsToTest)
```

[Разбор связанной реализации](symbols-1425.md#sym-1424409)

<a id="sym-1424423"></a>

## UE::IoStore::FBackendStatus::HasAnyFlags

Source/Runtime/Experimental/IoStore/OnDemand/Private/OnDemandBackendStatus.h, строка 74 · function

```
bool UE::IoStore::FBackendStatus::HasAnyFlags(uint8 Contains) const
```

AST · строки 74–77

```
76 Возвращает (Flags.load(std::memory_order_relaxed) & Contains) != 0
```

<a id="sym-1424424"></a>

## UE::IoStore::FBackendStatus::HasAnyFlags

Source/Runtime/Experimental/IoStore/OnDemand/Private/OnDemandBackendStatus.h, строка 79 · function

```
bool UE::IoStore::FBackendStatus::HasAnyFlags(EFlags Contains) const
```

AST · строки 79–82

```
81 Возвращает HasAnyFlags(uint8(Contains))
```

<a id="sym-1424425"></a>

## UE::IoStore::FBackendStatus::AddFlags

Source/Runtime/Experimental/IoStore/OnDemand/Private/OnDemandBackendStatus.h, строка 84 · function

```
uint8 UE::IoStore::FBackendStatus::AddFlags(EFlags FlagsToAdd)
```

AST · строки 84–87

```
86 Возвращает Flags.fetch_or(uint8(FlagsToAdd))
```

<a id="sym-1424426"></a>

## UE::IoStore::FBackendStatus::RemoveFlags

Source/Runtime/Experimental/IoStore/OnDemand/Private/OnDemandBackendStatus.h, строка 89 · function

```
uint8 UE::IoStore::FBackendStatus::RemoveFlags(EFlags FlagsToRemove)
```

AST · строки 89–92

```
91 Возвращает Flags.fetch_and(static_cast<uint8>(~uint8(FlagsToRemove)))
```

<a id="sym-1424427"></a>

## UE::IoStore::FBackendStatus::AddOrRemoveFlags

Source/Runtime/Experimental/IoStore/OnDemand/Private/OnDemandBackendStatus.h, строка 94 · function

```
uint8 UE::IoStore::FBackendStatus::AddOrRemoveFlags(EFlags FlagsToAddOrRemove,bool bValue)
```

AST · строки 94–97

```
96 Возвращает bValue ? AddFlags(FlagsToAddOrRemove) : RemoveFlags(FlagsToAddOrRemove)
```

<a id="sym-1424428"></a>

## UE::IoStore::FBackendStatus::AddOrRemoveFlags

Source/Runtime/Experimental/IoStore/OnDemand/Private/OnDemandBackendStatus.h, строка 99 · prototype

```
void UE::IoStore::FBackendStatus::AddOrRemoveFlags(EFlags FlagsToAddOrRemove,bool bValue,const TCHAR * DebugText)
```

[Разбор связанной реализации](symbols-1425.md#sym-1424410)

<a id="sym-1424429"></a>

## UE::IoStore::Config::ParseEncryptionKeyParam

Source/Runtime/Experimental/IoStore/OnDemand/Private/OnDemandConfig.cpp, строка 51 · function

```
bool UE::IoStore::Config::ParseEncryptionKeyParam(const FString & Param,FGuid & OutKeyGuid,FAES::FAESKey & OutKey)
```

AST · строки 51–70

```
53 Объявляет — TArray<FString> Tokens;
54 Вызывает Param.ParseIntoArray(Tokens, TEXT(":"), true)
56 Если (Tokens.Num() == 2)
58   Объявляет — TArray<uint8> KeyBytes;
59   Если (FGuid::Parse(Tokens[0], OutKeyGuid) && FBase64::Decode(Tokens[1], KeyBytes))
61     Если (OutKeyGuid != FGuid() && KeyBytes.Num() == FAES::FAESKey::KeySize)
63       Вызывает FMemory::Memcpy(OutKey.Key, KeyBytes.GetData(), FAES::FAESKey::KeySize)
64       Возвращает true
69 Возвращает false
```

<a id="sym-1424430"></a>

## UE::IoStore::Config::ApplyEncryptionKeyFromString

Source/Runtime/Experimental/IoStore/OnDemand/Private/OnDemandConfig.cpp, строка 73 · function

```
bool UE::IoStore::Config::ApplyEncryptionKeyFromString(const FString & GuidKeyPair)
```

AST · строки 73–90

```
75 Объявляет — FGuid KeyGuid;
76 Объявляет — FAES::FAESKey Key;
78 Если (ParseEncryptionKeyParam(GuidKeyPair, KeyGuid, Key))
81   Вызывает FEncryptionKeyManager::Get().AddKey(KeyGuid, Key)
82   Вызывает FCoreDelegates::GetRegisterEncryptionKeyMulticastDelegate().Broadcast(KeyGuid, Key)
84   Возвращает true
86 Иначе
88   Возвращает false
```

<a id="sym-1424431"></a>

## UE::IoStore::Config::ParseSizeParam

Source/Runtime/Experimental/IoStore/OnDemand/Private/OnDemandConfig.cpp, строка 93 · function

```
int64 UE::IoStore::Config::ParseSizeParam(FStringView Value)
```

AST · строки 93–120

```
95 Записывает в Value значение Value.TrimStartAndEnd()
97 Объявляет — int64 Size = 0;
98 Вызывает LexFromString(Size, Value)
100 Если (Size > 0)
104   Если (Value.EndsWith(TEXT("GB")) || Value.EndsWith(TEXT("GiB")))
106     Возвращает Size << 30
109   Если (Value.EndsWith(TEXT("MB")) || Value.EndsWith(TEXT("MiB")))
111     Возвращает Size << 20
114   Если (Value.EndsWith(TEXT("KB")) || Value.EndsWith(TEXT("KiB")))
116     Возвращает Size << 10
119 Возвращает Size
```

<a id="sym-1424432"></a>

## UE::IoStore::Config::ParseSizeParam

Source/Runtime/Experimental/IoStore/OnDemand/Private/OnDemandConfig.cpp, строка 123 · function

```
int64 UE::IoStore::Config::ParseSizeParam(const TCHAR * CommandLine,const TCHAR * Param)
```

AST · строки 123–132

```
125 Объявляет — FString ParamValue;
126 Если (!FParse::Value(CommandLine, Param, ParamValue))
128   Возвращает -1
131 Возвращает ParseSizeParam(ParamValue)
```

<a id="sym-1424433"></a>

## UE::IoStore::Config::FindTocFiles

Source/Runtime/Experimental/IoStore/OnDemand/Private/OnDemandConfig.cpp, строка 135 · function

```
void UE::IoStore::Config::FindTocFiles(const FString & WildCard,TArray<FString> & OutFiles)
```

AST · строки 135–161

```
137 Если (WildCard.IsEmpty())
139   Завершает вызов без значения
142 Объявляет — TStringBuilder<128> Sb;
143 Операция — Sb << FPaths::ProjectContentDir() << TEXT("Paks/") << WildCard
145 Объявляет — TArray<FString> FileNames;
146 Вызывает IFileManager::Get().FindFiles(FileNames, Sb.ToString(), true, false)
148 Объявляет — const FStringView TocExt = FStringView(UE::IoStore::Serialization::FOnDemandFileExt::Toc);
149 Перебор — for (const FString& FileName : FileNames)
151   Объявляет — FStringView Ext = FPathViews::GetExtension(FileName, UE::Paths::EFlags::IncludeDot);
152   Если (Ext != TocExt)
154     Переходит к следующей итерации — continue;
157   Вызывает Sb.Reset()
158   Операция — Sb << FPaths::ProjectContentDir() << TEXT("Paks/") << FileName
159   Вызывает OutFiles.Add(Sb.ToString())
```

<a id="sym-1424434"></a>

## UE::IoStore::Config::GetStreamingCacheConfig

Source/Runtime/Experimental/IoStore/OnDemand/Private/OnDemandConfig.cpp, строка 164 · function

```
FIasCacheConfig UE::IoStore::Config::GetStreamingCacheConfig(const TCHAR * CommandLine)
```

AST с фрагментами · строки 164–216

```
166 Объявляет — FIasCacheConfig Ret;
169 Объявляет — auto GetConfigIntImpl = [CommandLine] (const TCHAR* ConfigKey, const TCHAR* ParamName, auto& Out) { int64 Value = -1; if (FString Temp; GConfig->GetString(TEXT("Ias"), ConfigKey, Temp, GEngineIni)) { Value = ParseSizeParam(Temp); } #if !UE_BUILD_SHIPPING if (int64 Override = ParseSizeParam(CommandLine, ParamName); Override >= 0) { Value = Override; } #endif if (Value >= 0) { Out = decltype(Out)(Value); } return true; };
191 Операция — #define GetConfigInt(Name, Dest) \ do { GetConfigIntImpl(TEXT("FileCache.") Name, TEXT("Ias.FileCache.") Name TEXT("="), Dest); } while (false)
193 Вызывает GetConfigInt(TEXT("WritePeriodSeconds"), Ret.WriteRate.Seconds)
194 Вызывает GetConfigInt(TEXT("WriteOpsPerPeriod"), Ret.WriteRate.Ops)
195 Вызывает GetConfigInt(TEXT("WriteBytesPerPeriod"), Ret.WriteRate.Allowance)
196 Вызывает GetConfigInt(TEXT("DiskQuota"), Ret.DiskQuota)
197 Вызывает GetConfigInt(TEXT("MemoryQuota"), Ret.MemoryQuota)
198 Вызывает GetConfigInt(TEXT("JournalQuota"), Ret.JournalQuota)
199 Вызывает GetConfigInt(TEXT("DemandThreshold"), Ret.Demand.Threshold)
200 Вызывает GetConfigInt(TEXT("DemandBoost"), Ret.Demand.Boost)
201 Вызывает GetConfigInt(TEXT("DemandSuperBoost"), Ret.Demand.SuperBoost)
202 Операция — #undef GetConfigInt
204 Ветка препроцессора — #if !UE_BUILD_SHIPPING
205   Если (FParse::Param(CommandLine, TEXT("Ias.DropCache")))
207     Записывает в Ret.DropCache значение true
209   Если (FParse::Param(CommandLine, TEXT("Ias.NoCache")))
211     Записывает в Ret.DiskQuota значение 0
215 Возвращает Ret
```

<a id="sym-1424435"></a>

## UE::IoStore::Config::GetStreamingCacheConfig::__anon388649950102

Source/Runtime/Experimental/IoStore/OnDemand/Private/OnDemandConfig.cpp, строка 170 · function

```
UE::IoStore::Config::GetStreamingCacheConfig::__anon388649950102(const TCHAR* ConfigKey, const TCHAR* ParamName, auto& Out)
```

Лямбда AST с фрагментами · строки 170–189

```
169 Захват лямбды — [CommandLine]
171 Объявляет — int64 Value = -1;
172 Если (FString Temp; GConfig->GetString(TEXT("Ias"), ConfigKey, Temp, GEngineIni))
174   Записывает в Value значение ParseSizeParam(Temp)
176 Ветка препроцессора — #if !UE_BUILD_SHIPPING
177   Если (int64 Override = ParseSizeParam(CommandLine, ParamName); Override >= 0)
179     Записывает в Value значение Override
183 Если (Value >= 0)
185   Обновляет Out операцией = decltype(Out) с (Value)
188 Возвращает true
```

<a id="sym-1424436"></a>

## UE::IoStore::Config::TryParseConfig

Source/Runtime/Experimental/IoStore/OnDemand/Private/OnDemandConfig.cpp, строка 219 · function

```
TIoStatusOr<FOnDemandIoStoreConfig> UE::IoStore::Config::TryParseConfig(const TCHAR * CommandLine)
```

AST · строки 219–304

```
222 Объявляет — FString EncryptionKey;
223 Если (FParse::Value(CommandLine, TEXT("Ias.EncryptionKey="), EncryptionKey))
225   Если (!ApplyEncryptionKeyFromString(EncryptionKey))
227     Вызывает UE_LOGF(LogIoStoreOnDemand, Error, "Failed to parse encryption key from cmdline 'Ias.EncryptionKey'")
232 Объявляет — FOnDemandIoStoreConfig OutConfig;
234 Объявляет — const FString GlobalTocPath = FString::Printf(TEXT("%sPaks/global%s"), *FPaths::ProjectContentDir(), UE::IoStore::Serialization::FOnDemandFileExt::Toc);
238 Если (IFileManager::Get().FileExists(*GlobalTocPath))
240   Вызывает OutConfig.StartupMountArgs.Add(FOnDemandMountArgs { .MountId = GlobalTocPath, .FilePath = GlobalTocPath })
246 Иначе
248   Объявляет — const FString StartupWildCard = TEXT(UE_MOUNT_STARTUP_ONDEMAND_TOCS_WILDCARD);
249   Объявляет — TArray<FString> FilePaths;
250   Вызывает FindTocFiles(StartupWildCard, FilePaths)
252   Перебор — for (const FString& FilePath : FilePaths)
254     Вызывает OutConfig.StartupMountArgs.Add(FOnDemandMountArgs { .MountId = FilePath, .FilePath = FilePath })
264 Ветка препроцессора — #if !UE_BUILD_SHIPPING
265   Объявляет — FString HostsOverride;
266   Если (FParse::Value(CommandLine, TEXT("Iax.DefaultHostGroup="), HostsOverride))
268     Объявляет — FOnDemandHostGroupConfig& HostConfig = OutConfig.HostConfigs.AddDefaulted_GetRef();
269     Записывает в HostConfig.HostGroupName значение FOnDemandHostGroup::DefaultName
270     Объявляет — TArray<FString> Urls;
271     Вызывает HostsOverride.ParseIntoArray(Urls, TEXT(","), true)
272     Перебор — for (FString& Url : Urls)
274       Вызывает Url.TrimStartAndEndInline()
275       Если (!Url.StartsWith(TEXT("http")))
278         Записывает в Url значение TEXT("https://") + Url
280       Вызывает HostConfig.Urls.Add(*Url)
283   Иначе
283     Если (FParse::Param(CommandLine, TEXT("Iax.Zen")))
285       Объявляет — FOnDemandHostGroupConfig& HostConfig = OutConfig.HostConfigs.AddDefaulted_GetRef();
286       Записывает в HostConfig.HostGroupName значение FOnDemandHostGroup::DefaultName
287       Вызывает HostConfig.Urls.Add(TEXT("http://localhost:8558"))
291 Если (GConfig)
293   Вызывает GConfig->GetBool(TEXT("Ias"), TEXT("UsePerContainerTocs"), OutConfig.bUsePerContainerTocs, GEngineIni)
296 Ветка препроцессора — #if !UE_BUILD_SHIPPING
297   Если (FParse::Param(CommandLine, TEXT("Ias.UsePerContainerTocs")))
299     Записывает в OutConfig.bUsePerContainerTocs значение true
303 Возвращает OutConfig
```

<a id="sym-1424437"></a>

## UE::IoStore::Config::GetInstallCacheDirectory

Source/Runtime/Experimental/IoStore/OnDemand/Private/OnDemandConfig.cpp, строка 307 · function

```
FString UE::IoStore::Config::GetInstallCacheDirectory(const TCHAR * CommandLine)
```

AST с фрагментами · строки 307–367

```
309 Объявляет — FString DirName;
311 Если (IsRunningDedicatedServer())
313   Если (!FForkProcessHelper::IsForkRequested())
315     Записывает в DirName значение TEXT("InstallCacheServer")
317   Иначе
319     Если (!FForkProcessHelper::IsForkedChildProcess())
321       Вызывает UE_LOGF(LogIoStoreOnDemand, Fatal, "Attempting to create install cache before forking!")
324     Объявляет — FString CommandLineDir;
325     Объявляет — bool bUsePathFromCommandLine = FParse::Value(CommandLine, TEXT("ServerIOInstallCacheDir="), CommandLineDir);
326     Если (bUsePathFromCommandLine)
328       Вызывает FPaths::NormalizeDirectoryName(CommandLineDir)
330       Если (!FPaths::ValidatePath(CommandLineDir))
332         Записывает в bUsePathFromCommandLine значение false
333         Вызывает UE_LOGF(LogIoStoreOnDemand, Error, "Invalid ServerIOInstallCacheDir from command line: %ls", *CommandLineDir)
335       Иначе
335         Если (!FPaths::CollapseRelativeDirectories(CommandLineDir))
337           Записывает в bUsePathFromCommandLine значение false
338           Вызывает UE_LOGF(LogIoStoreOnDemand, Error, "ServerIOInstallCacheDir from command line would end up outside of the PersistentDownloadDirectory: %ls", *CommandLineDir)
340         Иначе
340           Если (!FPaths::IsRelative(CommandLineDir))
342             Записывает в bUsePathFromCommandLine значение false
343             Вызывает UE_LOGF(LogIoStoreOnDemand, Error, "ServerIOInstallCacheDir from command line is not relative: %ls", *CommandLineDir)
346       Если (bUsePathFromCommandLine)
348         Возвращает FPaths::ProjectPersistentDownloadDir() / CommandLineDir
352     Записывает в DirName значение FString::Printf(TEXT("InstallCacheServer-%u"), FPlatformProcess::GetCurrentProcessId())
355 Ветка препроцессора — #if WITH_EDITOR
356   Вложенное определение — else if (GIsEditor)
361 Операция — else { DirName = TEXT("InstallCache")
```

<a id="sym-1424438"></a>

## UE::IoStore::Config::TryParseInstallCacheConfig

Source/Runtime/Experimental/IoStore/OnDemand/Private/OnDemandConfig.cpp, строка 370 · function

```
TIoStatusOr<FOnDemandInstallCacheConfig> UE::IoStore::Config::TryParseInstallCacheConfig(const TCHAR * CommandLine)
```

AST · строки 370–577

```
372 Объявляет — bool bUseInstallCache = GIoStoreOnDemandInstallCacheEnabled;
373 Ветка препроцессора — #if !UE_BUILD_SHIPPING
374   Записывает в bUseInstallCache значение FParse::Param(CommandLine, TEXT("NoIAD")) == false
376 Если (bUseInstallCache == false)
378   Объявляет — FIoStatus Status = FIoStatusBuilder(EIoErrorCode::Disabled) << TEXT("Disabled");
379   Возвращает Status
382 Если (FPaths::HasProjectPersistentDownloadDir() == false)
384   Объявляет — FIoStatus Status = FIoStatusBuilder(EIoErrorCode::Disabled) << TEXT("Persistent storage not configured");
385   Возвращает Status
388 Объявляет — FOnDemandInstallCacheConfig OutConfig;
390 Объявляет — const FString ICSName = [CommandLine] { if (FString ParamValue; FParse::Value(CommandLine, TEXT("-Iad.IndexedCacheStorage.IndexName="), ParamValue)) { return ParamValue; } else if (FString ValueStr; GConfig->GetString(TEXT("OnDemandInstall"), TEXT("IndexedCacheStorage.IndexName"), ValueStr, GEngineIni)) { return ValueStr; } return FString(); }();
403 Если (ICSName.IsEmpty() == false)
405   Записывает в OutConfig.IndexedCacheStorageName значение ICSName
408 Объявляет — const int64 JournalMaxSize = [CommandLine] { if (FString ParamValue; FParse::Value(CommandLine, TEXT("-Iad.Journal.MaxSize="), ParamValue)) { return Config::ParseSizeParam(ParamValue); } else if (FString ValueStr; GConfig->GetString(TEXT("OnDemandInstall"), TEXT("Journal.MaxSize"), ValueStr, GEngineIni)) { return Config::ParseSizeParam(ValueStr); } return int64(-1); }();
421 Если (JournalMaxSize > 0)
423   Записывает в OutConfig.JournalMaxSize значение JournalMaxSize
426 Ветка препроцессора — #if !UE_BUILD_SHIPPING
427   Записывает в OutConfig.bDropCache значение FParse::Param(CommandLine, TEXT("Iad.DropCache"))
430 Объявляет — const TCHAR* ConfigPrefixByType[EOnDemandInstallCasType::Count];
431 Записывает в ConfigPrefixByType[EOnDemandInstallCasType::General] значение TEXT("FileCache")
432 Записывает в ConfigPrefixByType[EOnDemandInstallCasType::MMap] значение TEXT("MMapCache")
434 Объявляет — auto TryParseCasConfig = [&ConfigPrefixByType, CommandLine](FOnDemandInstallCasConfig& OutConfig, EOnDemandInstallCasType CasType) { const TCHAR* ConfigPrefix = ConfigPrefixByType[CasType]; const int64 DiskQuota = [ConfigPrefix, CommandLine] { const FString Param = FString::Printf(TEXT("-Iad.%s.DiskQuota="), ConfigPrefix); const FString ConfigKey = FString::Printf(TEXT("%s.DiskQuota"), ConfigPrefix); if (FString ParamValue; FParse::Value(CommandLine, *Param, ParamValue)) { return Config::ParseSizeParam(ParamValue); } else if (FString ValueStr; GConfig->GetString(TEXT("OnDemandInstall"), *ConfigKey, ValueStr, GEngineIni)) { return Config::ParseSizeParam(ValueStr); } return int64(-1); }(); if (DiskQuota > 0) { OutConfig.DiskQuota = DiskQuota; } const int64 MinBlockSize = [ConfigPrefix, CommandLine] { const FString Param = FString::Printf(TEXT("-Iad.%s.MinBlockSize="), ConfigPrefix); const FString ConfigKey = FString::Printf(TEXT("%s.MinBlockSize"), ConfigPrefix); if (FString ParamValue; FParse::Value(CommandLine, *Param, ParamValue)) { return Config::ParseSizeParam(ParamValue); } else if (FString ValueStr; GConfig->GetString(TEXT("OnDemandInstall"), *ConfigKey, ValueStr, GEngineIni)) { return Config::ParseSizeParam(ValueStr); } return int64(-1); }(); if (MinBlockSize > 0) { OutConfig.MinBlockSize = MinBlockSize; } const int64 MaxBlockSize = [ConfigPrefix, CommandLine] { const FString Param = FString::Printf(TEXT("-Iad.%s.MaxBlockSize="), ConfigPrefix); const FString ConfigKey = FString::Printf(TEXT("%s.MaxBlockSize"), ConfigPrefix); if (FString ParamValue; FParse::Value(CommandLine, *Param, ParamValue)) { return Config::ParseSizeParam(ParamValue); } else if (FString ValueStr; GConfig->GetString(TEXT("OnDemandInstall"), *ConfigKey, ValueStr, GEngineIni)) { return Config::ParseSizeParam(ValueStr); } return int64(-1); }(); if (MaxBlockSize > 0) { OutConfig.MaxBlockSize = MaxBlockSize; } const double LastAccessGranularitySeconds = [ConfigPrefix, CommandLine] { const FString Param = FString::Printf(TEXT("-Iad.%s.LastAccessGranularitySeconds="), ConfigPrefix); const FString ConfigKey = FString::Printf(TEXT("%s.LastAccessGranularitySeconds"), ConfigPrefix); if (double ParamValue; FParse::Value(CommandLine, *Param, ParamValue)) { return ParamValue; } else if (GConfig->GetDouble(TEXT("OnDemandInstall"), *ConfigKey, ParamValue, GEngineIni)) { return ParamValue; } return double(-1.0); }(); if (LastAccessGranularitySeconds >= 0) { OutConfig.LastAccessGranularitySeconds = LastAccessGranularitySeconds; } const uint32 EagerDefragBlockCount = [ConfigPrefix, CommandLine]() -> uint32 { const FString Param = FString::Printf(TEXT("-Iad.%s.EagerDefragBlockCount="), ConfigPrefix); const FString ConfigKey = FString::Printf(TEXT("%s.EagerDefragBlockCount"), ConfigPrefix); if (FString ParamValue; FParse::Value(CommandLine, *Param, ParamValue)) { uint32 Count = 0; LexFromString(Count, ParamValue); return Count; } else if (int32 Count; GConfig->GetInt(TEXT("OnDemandInstall"), *ConfigKey, Count, GEngineIni)) { if (Count > 0) { return static_cast<uint32>(Count); } } return 0u; }(); if (EagerDefragBlockCount > 0) { OutConfig.EagerDefragBlockCount = EagerDefragBlockCount; } };
550 Объявляет — FOnDemandInstallCasConfig& GeneralCasConfig = OutConfig.CasConfig.Emplace_GetRef();
551 Записывает в GeneralCasConfig.Type значение EOnDemandInstallCasType::General
552 Записывает в GeneralCasConfig.CasSubdirectory значение TEXT("blocks")
554 Вызывает TryParseCasConfig(GeneralCasConfig, GeneralCasConfig.Type)
557 Объявляет — bool bUseMMapCache = false;
558 Вызывает GConfig->GetBool(TEXT("OnDemandInstall"), TEXT("MMapCache.Enabled"), bUseMMapCache, GEngineIni)
559 Если (bUseMMapCache)
561   Объявляет — constexpr bool bPlatformSupportsMmap = FPlatformProperties::SupportsMemoryMappedFiles();
562   Вызывает UE_CLOGF(!bPlatformSupportsMmap, LogIoStoreOnDemand, Error, "MMap cache cannot be enabled on a platform that does not support memory mapping!")
564   Если (bPlatformSupportsMmap)
566     Вызывает ensure(bPlatformSupportsMmap)
567     Объявляет — FOnDemandInstallCasConfig& CasConfig = OutConfig.CasConfig.Emplace_GetRef();
568     Записывает в CasConfig.Type значение EOnDemandInstallCasType::MMap
569     Записывает в CasConfig.CasSubdirectory значение TEXT("mmap")
570     Записывает в CasConfig.EagerDefragBlockCount значение 2
572     Вызывает TryParseCasConfig(CasConfig, CasConfig.Type)
576 Возвращает OutConfig
```

<a id="sym-1424439"></a>

## UE::IoStore::Config::TryParseInstallCacheConfig::__anon388649950202

Source/Runtime/Experimental/IoStore/OnDemand/Private/OnDemandConfig.cpp, строка 391 · function

```
UE::IoStore::Config::TryParseInstallCacheConfig::__anon388649950202
```

Лямбда AST · строки 391–401

```
390 Захват лямбды — [CommandLine]
392 Если (FString ParamValue; FParse::Value(CommandLine, TEXT("-Iad.IndexedCacheStorage.IndexName="), ParamValue))
394   Возвращает ParamValue
396 Иначе
396   Если (FString ValueStr; GConfig->GetString(TEXT("OnDemandInstall"), TEXT("IndexedCacheStorage.IndexName"), ValueStr, GEngineIni))
398     Возвращает ValueStr
400 Возвращает FString()
```

<a id="sym-1424440"></a>

## UE::IoStore::Config::TryParseInstallCacheConfig::__anon388649950302

Source/Runtime/Experimental/IoStore/OnDemand/Private/OnDemandConfig.cpp, строка 409 · function

```
UE::IoStore::Config::TryParseInstallCacheConfig::__anon388649950302
```

Лямбда AST · строки 409–419

```
408 Захват лямбды — [CommandLine]
410 Если (FString ParamValue; FParse::Value(CommandLine, TEXT("-Iad.Journal.MaxSize="), ParamValue))
412   Возвращает Config::ParseSizeParam(ParamValue)
414 Иначе
414   Если (FString ValueStr; GConfig->GetString(TEXT("OnDemandInstall"), TEXT("Journal.MaxSize"), ValueStr, GEngineIni))
416     Возвращает Config::ParseSizeParam(ValueStr)
418 Возвращает int64(-1)
```

<a id="sym-1424441"></a>

## UE::IoStore::Config::TryParseInstallCacheConfig::__anon388649950402

Source/Runtime/Experimental/IoStore/OnDemand/Private/OnDemandConfig.cpp, строка 435 · function

```
UE::IoStore::Config::TryParseInstallCacheConfig::__anon388649950402(FOnDemandInstallCasConfig& OutConfig, EOnDemandInstallCasType CasType)
```

Лямбда AST · строки 435–547

```
434 Захват лямбды — [&ConfigPrefixByType, CommandLine]
436 Объявляет — const TCHAR* ConfigPrefix = ConfigPrefixByType[CasType];
438 Объявляет — const int64 DiskQuota = [ConfigPrefix, CommandLine] { const FString Param = FString::Printf(TEXT("-Iad.%s.DiskQuota="), ConfigPrefix); const FString ConfigKey = FString::Printf(TEXT("%s.DiskQuota"), ConfigPrefix); if (FString ParamValue; FParse::Value(CommandLine, *Param, ParamValue)) { return Config::ParseSizeParam(ParamValue); } else if (FString ValueStr; GConfig->GetString(TEXT("OnDemandInstall"), *ConfigKey, ValueStr, GEngineIni)) { return Config::ParseSizeParam(ValueStr); } return int64(-1); }();
454 Если (DiskQuota > 0)
456   Записывает в OutConfig.DiskQuota значение DiskQuota
459 Объявляет — const int64 MinBlockSize = [ConfigPrefix, CommandLine] { const FString Param = FString::Printf(TEXT("-Iad.%s.MinBlockSize="), ConfigPrefix); const FString ConfigKey = FString::Printf(TEXT("%s.MinBlockSize"), ConfigPrefix); if (FString ParamValue; FParse::Value(CommandLine, *Param, ParamValue)) { return Config::ParseSizeParam(ParamValue); } else if (FString ValueStr; GConfig->GetString(TEXT("OnDemandInstall"), *ConfigKey, ValueStr, GEngineIni)) { return Config::ParseSizeParam(ValueStr); } return int64(-1); }();
475 Если (MinBlockSize > 0)
477   Записывает в OutConfig.MinBlockSize значение MinBlockSize
480 Объявляет — const int64 MaxBlockSize = [ConfigPrefix, CommandLine] { const FString Param = FString::Printf(TEXT("-Iad.%s.MaxBlockSize="), ConfigPrefix); const FString ConfigKey = FString::Printf(TEXT("%s.MaxBlockSize"), ConfigPrefix); if (FString ParamValue; FParse::Value(CommandLine, *Param, ParamValue)) { return Config::ParseSizeParam(ParamValue); } else if (FString ValueStr; GConfig->GetString(TEXT("OnDemandInstall"), *ConfigKey, ValueStr, GEngineIni)) { return Config::ParseSizeParam(ValueStr); } return int64(-1); }();
496 Если (MaxBlockSize > 0)
498   Записывает в OutConfig.MaxBlockSize значение MaxBlockSize
501 Объявляет — const double LastAccessGranularitySeconds = [ConfigPrefix, CommandLine] { const FString Param = FString::Printf(TEXT("-Iad.%s.LastAccessGranularitySeconds="), ConfigPrefix); const FString ConfigKey = FString::Printf(TEXT("%s.LastAccessGranularitySeconds"), ConfigPrefix); if (double ParamValue; FParse::Value(CommandLine, *Param, ParamValue)) { return ParamValue; } else if (GConfig->GetDouble(TEXT("OnDemandInstall"), *ConfigKey, ParamValue, GEngineIni)) { return ParamValue; } return double(-1.0); }();
517 Если (LastAccessGranularitySeconds >= 0)
519   Записывает в OutConfig.LastAccessGranularitySeconds значение LastAccessGranularitySeconds
522 Объявляет — const uint32 EagerDefragBlockCount = [ConfigPrefix, CommandLine]() -> uint32 { const FString Param = FString::Printf(TEXT("-Iad.%s.EagerDefragBlockCount="), ConfigPrefix); const FString ConfigKey = FString::Printf(TEXT("%s.EagerDefragBlockCount"), ConfigPrefix); if (FString ParamValue; FParse::Value(CommandLine, *Param, ParamValue)) { uint32 Count = 0; LexFromString(Count, ParamValue); return Count; } else if (int32 Count; GConfig->GetInt(TEXT("OnDemandInstall"), *ConfigKey, Count, GEngineIni)) { if (Count > 0) { return static_cast<uint32>(Count); } } return 0u; }();
543 Если (EagerDefragBlockCount > 0)
545   Записывает в OutConfig.EagerDefragBlockCount значение EagerDefragBlockCount
```

<a id="sym-1424442"></a>

## UE::IoStore::Config::TryParseInstallCacheConfig::__anon388649950402::__anon388649950502

Source/Runtime/Experimental/IoStore/OnDemand/Private/OnDemandConfig.cpp, строка 439 · function

```
UE::IoStore::Config::TryParseInstallCacheConfig::__anon388649950402::__anon388649950502
```

Лямбда AST · строки 439–452

```
438 Захват лямбды — [ConfigPrefix, CommandLine]
440 Объявляет — const FString Param = FString::Printf(TEXT("-Iad.%s.DiskQuota="), ConfigPrefix);
441 Объявляет — const FString ConfigKey = FString::Printf(TEXT("%s.DiskQuota"), ConfigPrefix);
443 Если (FString ParamValue; FParse::Value(CommandLine, *Param, ParamValue))
445   Возвращает Config::ParseSizeParam(ParamValue)
447 Иначе
447   Если (FString ValueStr; GConfig->GetString(TEXT("OnDemandInstall"), *ConfigKey, ValueStr, GEngineIni))
449     Возвращает Config::ParseSizeParam(ValueStr)
451 Возвращает int64(-1)
```

<a id="sym-1424443"></a>

## UE::IoStore::Config::TryParseInstallCacheConfig::__anon388649950402::__anon388649950602

Source/Runtime/Experimental/IoStore/OnDemand/Private/OnDemandConfig.cpp, строка 460 · function

```
UE::IoStore::Config::TryParseInstallCacheConfig::__anon388649950402::__anon388649950602
```

Лямбда AST · строки 460–473

```
459 Захват лямбды — [ConfigPrefix, CommandLine]
461 Объявляет — const FString Param = FString::Printf(TEXT("-Iad.%s.MinBlockSize="), ConfigPrefix);
462 Объявляет — const FString ConfigKey = FString::Printf(TEXT("%s.MinBlockSize"), ConfigPrefix);
464 Если (FString ParamValue; FParse::Value(CommandLine, *Param, ParamValue))
466   Возвращает Config::ParseSizeParam(ParamValue)
468 Иначе
468   Если (FString ValueStr; GConfig->GetString(TEXT("OnDemandInstall"), *ConfigKey, ValueStr, GEngineIni))
470     Возвращает Config::ParseSizeParam(ValueStr)
472 Возвращает int64(-1)
```

<a id="sym-1424444"></a>

## UE::IoStore::Config::TryParseInstallCacheConfig::__anon388649950402::__anon388649950702

Source/Runtime/Experimental/IoStore/OnDemand/Private/OnDemandConfig.cpp, строка 481 · function

```
UE::IoStore::Config::TryParseInstallCacheConfig::__anon388649950402::__anon388649950702
```

Лямбда AST · строки 481–494

```
480 Захват лямбды — [ConfigPrefix, CommandLine]
482 Объявляет — const FString Param = FString::Printf(TEXT("-Iad.%s.MaxBlockSize="), ConfigPrefix);
483 Объявляет — const FString ConfigKey = FString::Printf(TEXT("%s.MaxBlockSize"), ConfigPrefix);
485 Если (FString ParamValue; FParse::Value(CommandLine, *Param, ParamValue))
487   Возвращает Config::ParseSizeParam(ParamValue)
489 Иначе
489   Если (FString ValueStr; GConfig->GetString(TEXT("OnDemandInstall"), *ConfigKey, ValueStr, GEngineIni))
491     Возвращает Config::ParseSizeParam(ValueStr)
493 Возвращает int64(-1)
```

<a id="sym-1424445"></a>

## UE::IoStore::Config::TryParseInstallCacheConfig::__anon388649950402::__anon388649950802

Source/Runtime/Experimental/IoStore/OnDemand/Private/OnDemandConfig.cpp, строка 502 · function

```
UE::IoStore::Config::TryParseInstallCacheConfig::__anon388649950402::__anon388649950802
```

Лямбда AST · строки 502–515

```
501 Захват лямбды — [ConfigPrefix, CommandLine]
503 Объявляет — const FString Param = FString::Printf(TEXT("-Iad.%s.LastAccessGranularitySeconds="), ConfigPrefix);
504 Объявляет — const FString ConfigKey = FString::Printf(TEXT("%s.LastAccessGranularitySeconds"), ConfigPrefix);
506 Если (double ParamValue; FParse::Value(CommandLine, *Param, ParamValue))
508   Возвращает ParamValue
510 Иначе
510   Если (GConfig->GetDouble(TEXT("OnDemandInstall"), *ConfigKey, ParamValue, GEngineIni))
512     Возвращает ParamValue
514 Возвращает double(-1.0)
```

<a id="sym-1424446"></a>

## UE::IoStore::Config::TryParseInstallCacheConfig::__anon388649950402::__anon388649950902

Source/Runtime/Experimental/IoStore/OnDemand/Private/OnDemandConfig.cpp, строка 523 · function

```
uint32 UE::IoStore::Config::TryParseInstallCacheConfig::__anon388649950402::__anon388649950902()
```

Лямбда AST · строки 523–541

```
522 Захват лямбды — [ConfigPrefix, CommandLine]
524 Объявляет — const FString Param = FString::Printf(TEXT("-Iad.%s.EagerDefragBlockCount="), ConfigPrefix);
525 Объявляет — const FString ConfigKey = FString::Printf(TEXT("%s.EagerDefragBlockCount"), ConfigPrefix);
527 Если (FString ParamValue; FParse::Value(CommandLine, *Param, ParamValue))
529   Объявляет — uint32 Count = 0;
530   Вызывает LexFromString(Count, ParamValue)
531   Возвращает Count
533 Иначе
533   Если (int32 Count; GConfig->GetInt(TEXT("OnDemandInstall"), *ConfigKey, Count, GEngineIni))
535     Если (Count > 0)
537       Возвращает static_cast<uint32>(Count)
540 Возвращает 0u
```

<a id="sym-1424447"></a>

## UE::IoStore::Config::ParseSizeParam

Source/Runtime/Experimental/IoStore/OnDemand/Private/OnDemandConfig.h, строка 47 · prototype

```
int64 UE::IoStore::Config::ParseSizeParam(FStringView Value)
```

[Разбор связанной реализации](symbols-1425.md#sym-1424431)

Комментарий исходника

```
Attempts to convert the provided string to an integer.
Unlike LexFromString this method supports postfixing the number with one of the following units of measurement:
KB/KiB
MB/MiB
GB/GiB
For example "1KB" would return 1024 or "1MiB" would return 1048576.
Note that the SI units (KB) are treated as the IEC version (KiB).

@param	Value	The string to parse the integer from.

@return	The integer in the string, 0 if no valid integer was found.
```

<a id="sym-1424448"></a>

## UE::IoStore::Config::ParseSizeParam

Source/Runtime/Experimental/IoStore/OnDemand/Private/OnDemandConfig.h, строка 65 · prototype

```
int64 UE::IoStore::Config::ParseSizeParam(const TCHAR * CommandLine,const TCHAR * Param)
```

[Разбор связанной реализации](symbols-1425.md#sym-1424432)

Комментарий исходника

```
Attempt to find the given Parameter in the provided CommandLine and return it's value as an integer.
Unlike using FParse::Value directly this method supports postfixing the number with one of the following
units of measurement:
KB/KiB
MB/MiB
GB/GiB
For example "-Param=1KB" would return 1024 or "-Param=1MiB" would return 1048576.
Note that the SI units (KB) are treated as the IEC version (KiB).

@param	CommandLine	The commandline to parse from.
@param	Param		The parameter on the commandline to parse.

@return	The parameter value as an integer, -1 if the parameter could not be found on the commandline
		and 0 if the parameter was not a valid integer.
```

<a id="sym-1424449"></a>

## UE::IoStore::Config::TryParseConfig

Source/Runtime/Experimental/IoStore/OnDemand/Private/OnDemandConfig.h, строка 67 · prototype

```
TIoStatusOr<FOnDemandIoStoreConfig> UE::IoStore::Config::TryParseConfig(const TCHAR * CommandLine)
```

[Разбор связанной реализации](symbols-1425.md#sym-1424436)

<a id="sym-1424450"></a>

## UE::IoStore::Config::GetStreamingCacheConfig

Source/Runtime/Experimental/IoStore/OnDemand/Private/OnDemandConfig.h, строка 69 · prototype

```
FIasCacheConfig UE::IoStore::Config::GetStreamingCacheConfig(const TCHAR * CommandLine)
```

[Разбор связанной реализации](symbols-1425.md#sym-1424434)

<a id="sym-1424451"></a>

## UE::IoStore::Config::GetInstallCacheDirectory

Source/Runtime/Experimental/IoStore/OnDemand/Private/OnDemandConfig.h, строка 71 · prototype

```
FString UE::IoStore::Config::GetInstallCacheDirectory(const TCHAR * CommandLine)
```

[Разбор связанной реализации](symbols-1425.md#sym-1424437)

<a id="sym-1424452"></a>

## UE::IoStore::Config::TryParseInstallCacheConfig

Source/Runtime/Experimental/IoStore/OnDemand/Private/OnDemandConfig.h, строка 73 · prototype

```
TIoStatusOr<FOnDemandInstallCacheConfig> UE::IoStore::Config::TryParseInstallCacheConfig(const TCHAR * CommandLine)
```

[Разбор связанной реализации](symbols-1425.md#sym-1424438)

<a id="sym-1424453"></a>

## UE::IoStore::FOnDemandContentInstallReplay::FHeader::IsValid

Source/Runtime/Experimental/IoStore/OnDemand/Private/OnDemandContentInstallReplay.cpp, строка 24 · function

```
bool UE::IoStore::FOnDemandContentInstallReplay::FHeader::IsValid() const
```

Границы Ctags · строки 24–37

```
26 Если (FMemory::Memcmp(&Magic, &FHeader::MagicSequence, sizeof(FHeader::MagicSequence)) != 0)
28   Возвращает false
31 Если (static_cast<uint32>(Version) > static_cast<uint32>(EVersion::Latest))
33   Возвращает false
36 Возвращает true
```

<a id="sym-1424454"></a>

## UE::IoStore::FOnDemandContentInstallReplay::FFooter::IsValid

Source/Runtime/Experimental/IoStore/OnDemand/Private/OnDemandContentInstallReplay.cpp, строка 39 · function

```
bool UE::IoStore::FOnDemandContentInstallReplay::FFooter::IsValid() const
```

Границы Ctags · строки 39–42

```
41 Возвращает FMemory::Memcmp(Magic, FFooter::MagicSequence, sizeof(FFooter::MagicSequence)) == 0
```

<a id="sym-1424455"></a>

## UE::IoStore::operator <<

Source/Runtime/Experimental/IoStore/OnDemand/Private/OnDemandContentInstallReplay.cpp, строка 44 · function

```
FArchive & UE::IoStore::operator <<(FArchive & Ar,FOnDemandContentInstallReplay::FContentHandleEventData & EventData)
```

Границы Ctags · строки 44–48

```
46 Операция — Ar << EventData.DebugName
47 Возвращает Ar
```

<a id="sym-1424456"></a>

## UE::IoStore::operator <<

Source/Runtime/Experimental/IoStore/OnDemand/Private/OnDemandContentInstallReplay.cpp, строка 50 · function

```
FArchive & UE::IoStore::operator <<(FArchive & Ar,FOnDemandContentInstallReplay::FContentHandleDestroyedEventData & EventData)
```

Границы Ctags · строки 50–54

```
52 Операция — Ar << EventData.ContentHandleEventId
53 Возвращает Ar
```

<a id="sym-1424457"></a>

## UE::IoStore::operator <<

Source/Runtime/Experimental/IoStore/OnDemand/Private/OnDemandContentInstallReplay.cpp, строка 56 · function

```
FArchive & UE::IoStore::operator <<(FArchive & Ar,FOnDemandContentInstallReplay::FInstallEventData & EventData)
```

Границы Ctags · строки 56–65

```
58 Операция — Ar << EventData.MountId
59 Операция — Ar << EventData.TagSets
60 Операция — Ar << EventData.PackageIds
61 Операция — Ar << EventData.ContentHandleEventId
62 Операция — Ar << EventData.Priority
63 Операция — Ar << EventData.Options
64 Возвращает Ar
```

<a id="sym-1424458"></a>

## UE::IoStore::operator <<

Source/Runtime/Experimental/IoStore/OnDemand/Private/OnDemandContentInstallReplay.cpp, строка 67 · function

```
FArchive & UE::IoStore::operator <<(FArchive & Ar,FOnDemandContentInstallReplay::FCancelInstallEventData & EventData)
```

Границы Ctags · строки 67–71

```
69 Операция — Ar << EventData.InstallEventId
70 Возвращает Ar
```

<a id="sym-1424459"></a>

## UE::IoStore::operator <<

Source/Runtime/Experimental/IoStore/OnDemand/Private/OnDemandContentInstallReplay.cpp, строка 73 · function

```
FArchive & UE::IoStore::operator <<(FArchive & Ar,FOnDemandContentInstallReplay::FUpdatePriorityEventData & EventData)
```

Границы Ctags · строки 73–78

```
75 Операция — Ar << EventData.InstallEventId
76 Операция — Ar << EventData.NewPriority
77 Возвращает Ar
```

<a id="sym-1424460"></a>

## UE::IoStore::operator <<

Source/Runtime/Experimental/IoStore/OnDemand/Private/OnDemandContentInstallReplay.cpp, строка 80 · function

```
FArchive & UE::IoStore::operator <<(FArchive & Ar,FOnDemandContentInstallReplay::FInstallDestroyedEventData & EventData)
```

Границы Ctags · строки 80–84

```
82 Операция — Ar << EventData.InstallEventId
83 Возвращает Ar
```

<a id="sym-1424461"></a>

## UE::IoStore::operator <<

Source/Runtime/Experimental/IoStore/OnDemand/Private/OnDemandContentInstallReplay.cpp, строка 86 · function

```
FArchive & UE::IoStore::operator <<(FArchive & Ar,FOnDemandContentInstallReplay::FEvent & Event)
```

Границы Ctags · строки 86–92

```
88 Операция — Ar << Event.TimeOffset
89 Операция — Ar << Event.EventData
91 Возвращает Ar
```

<a id="sym-1424462"></a>

## UE::IoStore::FOnDemandContentInstallReplayEventDataEqualityVistor::operator ()

Source/Runtime/Experimental/IoStore/OnDemand/Private/OnDemandContentInstallReplay.cpp, строка 99 · function

```
bool UE::IoStore::FOnDemandContentInstallReplayEventDataEqualityVistor::operator ()(const FEmptyVariantState & OtherData) const
```

AST · строки 99–104

```
101 Вызывает CHECK(false)
102 Вызывает ensure(false)
103 Возвращает true
```

<a id="sym-1424463"></a>

## UE::IoStore::FOnDemandContentInstallReplayEventDataEqualityVistor::operator ()

Source/Runtime/Experimental/IoStore/OnDemand/Private/OnDemandContentInstallReplay.cpp, строка 107 · function

```
bool UE::IoStore::FOnDemandContentInstallReplayEventDataEqualityVistor::operator ()(const TVistedType & OtherData) const
```

AST · строки 107–110

```
109 Возвращает EventData.Get<TVistedType>() == OtherData
```

<a id="sym-1424464"></a>

## UE::IoStore::FOnDemandContentInstallReplay::operator ==

Source/Runtime/Experimental/IoStore/OnDemand/Private/OnDemandContentInstallReplay.cpp, строка 113 · function

```
bool UE::IoStore::FOnDemandContentInstallReplay::operator ==(const FOnDemandContentInstallReplay & Other) const
```

AST · строки 113–143

```
115 Если (Events.Num() != Other.Events.Num())
117   Возвращает false
120 Перебор — for (int i = 0; const FEvent& Event : Events)
122   Объявляет — const FEvent& OtherEvent = Other.Events[i++];
124   Если (Event.TimeOffset != OtherEvent.TimeOffset)
126     Возвращает false
129   Если (Event.EventData.GetIndex() != OtherEvent.EventData.GetIndex())
131     Возвращает false
134   Объявляет — FOnDemandContentInstallReplayEventDataEqualityVistor Vistor{ .EventData = Event.EventData };
135   Объявляет — bool bEventDataResult = Visit(Vistor, OtherEvent.EventData);
136   Если (bEventDataResult == false)
138     Возвращает false
142 Возвращает true
```

<a id="sym-1424465"></a>

## UE::IoStore::FOnDemandContentInstallReplay::Load

Source/Runtime/Experimental/IoStore/OnDemand/Private/OnDemandContentInstallReplay.cpp, строка 146 · function

```
TResult<FOnDemandContentInstallReplay> UE::IoStore::FOnDemandContentInstallReplay::Load(const FString & Filename,int64 * OutFileSize)
```

AST · строки 146–183

```
148 Объявляет — using namespace UE::IoStore::OnDemand;
150 Объявляет — IFileManager& Ifm = IFileManager::Get();
152 Объявляет — TUniquePtr<FArchive> Ar(Ifm.CreateFileReader(*Filename));
153 Если (Ar.IsValid() == false)
155   Возвращает MakeError(InstallReplayLoadError())
158 Объявляет — FHeader Header;
159 Вызывает Ar->Serialize(reinterpret_cast<uint8*>(&Header), FHeader::Size())
160 Если (Ar->IsError() || Header.IsValid() == false)
162   Возвращает MakeError(InstallReplayLoadError())
165 Вызывает Ar->SetCustomVersion(CustomVersionGuid, static_cast<int32>(Header.Version), "InstallReplayVersion")
167 Объявляет — FOnDemandContentInstallReplay Replay;
168 Операция — *Ar << Replay.Events
170 Объявляет — FFooter Footer;
171 Вызывает Ar->Serialize(reinterpret_cast<uint8*>(&Footer), FFooter::Size())
172 Если (Ar->IsError() || Footer.IsValid() == false)
174   Возвращает MakeError(InstallReplayLoadError())
177 Если (OutFileSize != nullptr)
179   Записывает в *OutFileSize значение Ar->Tell()
182 Возвращает MakeValue(MoveTemp(Replay))
```

<a id="sym-1424466"></a>

## UE::IoStore::FOnDemandContentInstallReplay::Save

Source/Runtime/Experimental/IoStore/OnDemand/Private/OnDemandContentInstallReplay.cpp, строка 185 · function

```
TResult<int64> UE::IoStore::FOnDemandContentInstallReplay::Save(const FOnDemandContentInstallReplay & Replay,const FString & Filename)
```

AST · строки 185–243

```
187 Объявляет — using namespace UE::IoStore::OnDemand;
189 Объявляет — IFileManager& Ifm = IFileManager::Get();
191 Объявляет — TUniquePtr<FArchive> Ar(Ifm.CreateFileWriter(*Filename));
192 Если (Ar.IsValid() == false)
194   Возвращает MakeError(InstallReplaySaveError())
197 Объявляет — FHeader Header;
198 Вызывает FMemory::Memcpy(&Header.Magic, &FHeader::MagicSequence, sizeof(FHeader::MagicSequence))
199 Записывает в Header.Version значение EVersion::Latest
201 Вызывает Ar->SetCustomVersion(CustomVersionGuid, static_cast<int32>(Header.Version), "InstallReplayVersion")
203 Вызывает Ar->Serialize(reinterpret_cast<uint8*>(&Header), FHeader::Size())
204 Если (Ar->IsError())
206   Объявляет — const uint32 LastError = FPlatformMisc::GetLastError();
207   Вызывает Ar.Reset()
208   Вызывает Ifm.Delete(*Filename)
209   Возвращает MakeError(InstallReplaySaveError())
212 Объявляет — FOnDemandContentInstallReplay& NonConst = const_cast<FOnDemandContentInstallReplay&>(Replay);
213 Операция — *Ar << NonConst.Events
215 Если (Ar->IsError())
217   Вызывает Ar.Reset()
218   Вызывает Ifm.Delete(*Filename)
219   Возвращает MakeError(InstallReplaySaveError())
222 Объявляет — FFooter Footer;
223 Вызывает FMemory::Memcpy(&Footer.Magic, &FFooter::MagicSequence, sizeof(FFooter::MagicSequence))
224 Вызывает Ar->Serialize(reinterpret_cast<uint8*>(&Footer), FFooter::Size())
225 Если (Ar->IsError())
227   Объявляет — const uint32 LastError = FPlatformMisc::GetLastError();
228   Вызывает Ar.Reset()
229   Вызывает Ifm.Delete(*Filename)
230   Возвращает MakeError(InstallReplaySaveError())
233 Объявляет — const int64 FileSize = Ar->TotalSize();
234 Если (Ar->Close() == false)
236   Объявляет — const uint32 LastError = FPlatformMisc::GetLastError();
237   Вызывает Ar.Reset()
238   Вызывает Ifm.Delete(*Filename)
239   Возвращает MakeError(InstallReplaySaveError())
242 Возвращает MakeValue(FileSize)
```

<a id="sym-1424467"></a>

## UE::IoStore::FOnDemandContentInstallReplayRecorder::Get

Source/Runtime/Experimental/IoStore/OnDemand/Private/OnDemandContentInstallReplay.cpp, строка 247 · function

```
FOnDemandContentInstallReplayRecorder * UE::IoStore::FOnDemandContentInstallReplayRecorder::Get()
```

AST · строки 247–250

```
249 Возвращает FOnDemandContentInstallReplayRecorder::Instance
```

<a id="sym-1424468"></a>

## UE::IoStore::FOnDemandContentInstallReplayRecorder::StartRecording

Source/Runtime/Experimental/IoStore/OnDemand/Private/OnDemandContentInstallReplay.cpp, строка 252 · function

```
void UE::IoStore::FOnDemandContentInstallReplayRecorder::StartRecording(FOnDemandContentInstallReplayRecorder * InInstance)
```

AST · строки 252–259

```
255 Вызывает check(Instance == nullptr)
256 Записывает в Instance значение InInstance
258 Вызывает Instance->StartRecordingInternal()
```

<a id="sym-1424469"></a>

## UE::IoStore::FOnDemandContentInstallReplayRecorder::StartRecordingInternal

Source/Runtime/Experimental/IoStore/OnDemand/Private/OnDemandContentInstallReplay.cpp, строка 261 · function

```
void UE::IoStore::FOnDemandContentInstallReplayRecorder::StartRecordingInternal()
```

AST · строки 261–268

```
263 Объявляет — TUniqueLock Lock(Mutex);
265 Объявляет — constexpr bool bRecorderValid = true;
266 Вызывает Reset(bRecorderValid)
267 Записывает в StartTime значение FDateTime::UtcNow()
```

<a id="sym-1424470"></a>

## UE::IoStore::FOnDemandContentInstallReplayRecorder::StopRecording

Source/Runtime/Experimental/IoStore/OnDemand/Private/OnDemandContentInstallReplay.cpp, строка 270 · function

```
TValueOrError<FOnDemandContentInstallReplay,void> UE::IoStore::FOnDemandContentInstallReplayRecorder::StopRecording()
```

AST · строки 270–285

```
272 Объявляет — TUniqueLock Lock(Mutex);
274 Если (!IsValid())
276   Вызывает Reset()
277   Возвращает MakeError()
280 Объявляет — FOnDemandContentInstallReplay Replay;
281 Вызывает MoveTemp(Events).ToArray(Replay.Events)
283 Вызывает Reset()
284 Возвращает MakeValue(MoveTemp(Replay))
```

<a id="sym-1424471"></a>

## UE::IoStore::FOnDemandContentInstallReplayRecorder::RecordContentHandle

Source/Runtime/Experimental/IoStore/OnDemand/Private/OnDemandContentInstallReplay.cpp, строка 287 · function

```
void UE::IoStore::FOnDemandContentInstallReplayRecorder::RecordContentHandle(UPTRINT HandleId,FString && DebugName)
```

AST · строки 287–305

```
289 Объявляет — TUniqueLock Lock(Mutex);
291 Если (ensure(HandleId) == false)
293   Записывает в bValid значение false
296 Если (!IsValid())
298   Завершает вызов без значения
301 Объявляет — const int64 EventIndex = AddEvent( FOnDemandContentInstallReplay::FContentHandleEventData{ MoveTemp(DebugName) });
304 Вызывает ContentHandleEventToIndex.Add(HandleId, EventIndex)
```

<a id="sym-1424472"></a>

## UE::IoStore::FOnDemandContentInstallReplayRecorder::RecordContentHandleDestroyed

Source/Runtime/Experimental/IoStore/OnDemand/Private/OnDemandContentInstallReplay.cpp, строка 307 · function

```
void UE::IoStore::FOnDemandContentInstallReplayRecorder::RecordContentHandleDestroyed(UPTRINT HandleId)
```

AST · строки 307–324

```
309 Объявляет — TUniqueLock Lock(Mutex);
311 Если (!IsValid())
313   Завершает вызов без значения
316 Объявляет — int64 ContentHandleEventIndex = -1;
317 Если (ensure(ContentHandleEventToIndex.RemoveAndCopyValue(HandleId, ContentHandleEventIndex)) == false)
319   Записывает в bValid значение false
320   Завершает вызов без значения
323 Вызывает AddEvent(FOnDemandContentInstallReplay::FContentHandleDestroyedEventData{ ContentHandleEventIndex })
```

<a id="sym-1424473"></a>

## UE::IoStore::FOnDemandContentInstallReplayRecorder::RecordInstall

Source/Runtime/Experimental/IoStore/OnDemand/Private/OnDemandContentInstallReplay.cpp, строка 326 · function

```
void UE::IoStore::FOnDemandContentInstallReplayRecorder::RecordInstall(UPTRINT RequestId,UPTRINT HandleId,const FString & MountId,const TArray<FString> & TagSets,const TArray<FPackageId> & PackageIds,int32 Priority,EOnDemandInstallOptions Options)
```

AST · строки 326–344

```
335 Вызывает RecordInstall( RequestId, HandleId, CopyTemp(MountId), CopyTemp(TagSets), CopyTemp(PackageIds), Priority, Options )
```

<a id="sym-1424474"></a>

## UE::IoStore::FOnDemandContentInstallReplayRecorder::RecordInstall

Source/Runtime/Experimental/IoStore/OnDemand/Private/OnDemandContentInstallReplay.cpp, строка 346 · function

```
void UE::IoStore::FOnDemandContentInstallReplayRecorder::RecordInstall(UPTRINT RequestId,UPTRINT HandleId,FString && MountId,TArray<FString> && TagSets,TArray<FPackageId> && PackageIds,int32 Priority,EOnDemandInstallOptions Options)
```

AST · строки 346–387

```
355 Объявляет — TUniqueLock Lock(Mutex);
357 Если (ensure(RequestId) == false)
359   Записывает в bValid значение false
362 Если (!IsValid())
364   Завершает вызов без значения
367 Объявляет — const int64 ContentHandleEventIndex = ContentHandleEventToIndex.FindRef(HandleId, -1);
368 Если (ensure(ContentHandleEventIndex >= 0) == false)
370   Записывает в bValid значение false
371   Завершает вызов без значения
374 Объявляет — const int64 EventIndex = AddEvent( FOnDemandContentInstallReplay::FInstallEventData { .MountId = MoveTemp(MountId), .TagSets = MoveTemp(TagSets), .PackageIds = MoveTemp(PackageIds), .ContentHandleEventId = ContentHandleEventIndex, .Priority = Priority, .Options = Options } );
386 Вызывает InstallEventToIndex.Add(RequestId, EventIndex)
```

<a id="sym-1424475"></a>

## UE::IoStore::FOnDemandContentInstallReplayRecorder::RecordCancel

Source/Runtime/Experimental/IoStore/OnDemand/Private/OnDemandContentInstallReplay.cpp, строка 389 · function

```
void UE::IoStore::FOnDemandContentInstallReplayRecorder::RecordCancel(UPTRINT RequestId)
```

AST · строки 389–406

```
391 Объявляет — TUniqueLock Lock(Mutex);
393 Если (!IsValid())
395   Завершает вызов без значения
398 Объявляет — const int64 InstallEventIndex = InstallEventToIndex.FindRef(RequestId, -1);
399 Если (ensure(InstallEventIndex >= 0) == false)
401   Записывает в bValid значение false
402   Завершает вызов без значения
405 Вызывает AddEvent(FOnDemandContentInstallReplay::FCancelInstallEventData{ InstallEventIndex })
```

<a id="sym-1424476"></a>

## UE::IoStore::FOnDemandContentInstallReplayRecorder::RecordUpdatePriority

Source/Runtime/Experimental/IoStore/OnDemand/Private/OnDemandContentInstallReplay.cpp, строка 408 · function

```
void UE::IoStore::FOnDemandContentInstallReplayRecorder::RecordUpdatePriority(UPTRINT RequestId,int32 NewPriority)
```

AST · строки 408–429

```
410 Объявляет — TUniqueLock Lock(Mutex);
412 Если (!IsValid())
414   Завершает вызов без значения
417 Объявляет — const int64 InstallEventIndex = InstallEventToIndex.FindRef(RequestId, -1);
418 Если (ensure(InstallEventIndex >= 0) == false)
420   Записывает в bValid значение false
421   Завершает вызов без значения
424 Вызывает AddEvent(FOnDemandContentInstallReplay::FUpdatePriorityEventData { .InstallEventId = InstallEventIndex, .NewPriority = NewPriority })
```

<a id="sym-1424477"></a>

## UE::IoStore::FOnDemandContentInstallReplayRecorder::RecordInstallDestroyed

Source/Runtime/Experimental/IoStore/OnDemand/Private/OnDemandContentInstallReplay.cpp, строка 431 · function

```
void UE::IoStore::FOnDemandContentInstallReplayRecorder::RecordInstallDestroyed(UPTRINT RequestId)
```

AST · строки 431–448

```
433 Объявляет — TUniqueLock Lock(Mutex);
435 Если (!IsValid())
437   Завершает вызов без значения
440 Объявляет — int64 InstallEventIndex = -1;
441 Если (ensure(InstallEventToIndex.RemoveAndCopyValue(RequestId, InstallEventIndex)) == false)
443   Записывает в bValid значение false
444   Завершает вызов без значения
447 Вызывает AddEvent(FOnDemandContentInstallReplay::FInstallDestroyedEventData{ InstallEventIndex })
```

<a id="sym-1424478"></a>

## UE::IoStore::FOnDemandContentInstallReplayRecorder::Reset

Source/Runtime/Experimental/IoStore/OnDemand/Private/OnDemandContentInstallReplay.cpp, строка 450 · function

```
void UE::IoStore::FOnDemandContentInstallReplayRecorder::Reset(bool bInValid)
```

AST · строки 450–457

```
452 Вызывает ContentHandleEventToIndex.Empty()
453 Вызывает InstallEventToIndex.Empty()
454 Вызывает Events.Empty()
455 Записывает в StartTime значение FDateTime()
456 Записывает в bValid значение bInValid
```

<a id="sym-1424479"></a>

## UE::IoStore::FOnDemandContentInstallReplayRecorder::GetTimeOffset

Source/Runtime/Experimental/IoStore/OnDemand/Private/OnDemandContentInstallReplay.cpp, строка 459 · function

```
int64 UE::IoStore::FOnDemandContentInstallReplayRecorder::GetTimeOffset() const
```

AST · строки 459–463

```
461 Объявляет — const int64 TimeOffset = (FDateTime::UtcNow() - StartTime).GetTicks();
462 Возвращает TimeOffset
```

<a id="sym-1424480"></a>

## FTmpDirectoryScope::FTmpDirectoryScope

Source/Runtime/Experimental/IoStore/OnDemand/Private/OnDemandContentInstallReplay.cpp, строка 477 · function

```
FTmpDirectoryScope::FTmpDirectoryScope(const FString & InDir)
```

AST · строки 477–485

```
478 Инициализирует — : Ifm(IFileManager::Get()) , Dir(InDir)
481 Объявляет — const bool bTree = true;
482 Объявляет — const bool bRequireExists = false;
483 Вызывает Ifm.DeleteDirectory(*Dir, bRequireExists, bTree)
484 Вызывает Ifm.MakeDirectory(*Dir, bTree)
```

<a id="sym-1424481"></a>

## FTmpDirectoryScope::~FTmpDirectoryScope

Source/Runtime/Experimental/IoStore/OnDemand/Private/OnDemandContentInstallReplay.cpp, строка 487 · function

```
FTmpDirectoryScope::~FTmpDirectoryScope()
```

AST · строки 487–492

```
489 Объявляет — const bool bTree = true;
490 Объявляет — const bool bRequireExists = false;
491 Вызывает Ifm.DeleteDirectory(*Dir, bRequireExists, bTree)
```

<a id="sym-1424482"></a>

## Emplace

Source/Runtime/Experimental/IoStore/OnDemand/Private/OnDemandContentInstallReplay.cpp, строка 505 · prototype

```
ExpectedReplay.Events. Emplace(FOnDemandContentInstallReplay::FEvent{ .TimeOffset = 1, .EventData{ TInPlaceType<FOnDemandContentInstallReplay::FContentHandleEventData>(), FOnDemandContentInstallReplay::FContentHandleEventData { .DebugName = TEXT("ContentHandle") } } })
```

Реализация для этой записи пока не установлена.

<a id="sym-1424483"></a>

## Emplace

Source/Runtime/Experimental/IoStore/OnDemand/Private/OnDemandContentInstallReplay.cpp, строка 516 · prototype

```
ExpectedReplay.Events. Emplace(FOnDemandContentInstallReplay::FEvent{ .TimeOffset = 2, .EventData{ TInPlaceType<FOnDemandContentInstallReplay::FInstallEventData>(), FOnDemandContentInstallReplay::FInstallEventData { .MountId = TEXT("MountId"), .TagSets{ TEXT("TagA"), TEXT("TagB") }, .PackageIds{ FPackageId::FromValue(0xABAB) }, .ContentHandleEventId = 0, .Priority = 1, .Options = EOnDemandInstallOptions::InstallSoftReferences } } })
```

Реализация для этой записи пока не установлена.

<a id="sym-1424484"></a>

## Emplace

Source/Runtime/Experimental/IoStore/OnDemand/Private/OnDemandContentInstallReplay.cpp, строка 532 · prototype

```
ExpectedReplay.Events. Emplace(FOnDemandContentInstallReplay::FEvent{ .TimeOffset = 3, .EventData{ TInPlaceType<FOnDemandContentInstallReplay::FUpdatePriorityEventData>(), FOnDemandContentInstallReplay::FUpdatePriorityEventData { .InstallEventId = 1, .NewPriority = 3 } } })
```

Реализация для этой записи пока не установлена.

<a id="sym-1424485"></a>

## Emplace

Source/Runtime/Experimental/IoStore/OnDemand/Private/OnDemandContentInstallReplay.cpp, строка 544 · prototype

```
ExpectedReplay.Events. Emplace(FOnDemandContentInstallReplay::FEvent{ .TimeOffset = 4, .EventData{ TInPlaceType<FOnDemandContentInstallReplay::FCancelInstallEventData>(), FOnDemandContentInstallReplay::FCancelInstallEventData { .InstallEventId = 1 } } })
```

Реализация для этой записи пока не установлена.

<a id="sym-1424486"></a>

## Emplace

Source/Runtime/Experimental/IoStore/OnDemand/Private/OnDemandContentInstallReplay.cpp, строка 555 · prototype

```
ExpectedReplay.Events. Emplace(FOnDemandContentInstallReplay::FEvent{ .TimeOffset = 5, .EventData{ TInPlaceType<FOnDemandContentInstallReplay::FInstallDestroyedEventData>(), FOnDemandContentInstallReplay::FInstallDestroyedEventData { .InstallEventId = 1 } } })
```

Реализация для этой записи пока не установлена.

<a id="sym-1424487"></a>

## Emplace

Source/Runtime/Experimental/IoStore/OnDemand/Private/OnDemandContentInstallReplay.cpp, строка 566 · prototype

```
ExpectedReplay.Events. Emplace(FOnDemandContentInstallReplay::FEvent{ .TimeOffset = 6, .EventData{ TInPlaceType<FOnDemandContentInstallReplay::FContentHandleDestroyedEventData>(), FOnDemandContentInstallReplay::FContentHandleDestroyedEventData { .ContentHandleEventId = 0 } } })
```

Реализация для этой записи пока не установлена.

<a id="sym-1424488"></a>

## _

Source/Runtime/Experimental/IoStore/OnDemand/Private/OnDemandContentInstallReplay.cpp, строка 578 · prototype

```
FTmpDirectoryScope _(TestBaseDir)
```

[Одноимённые определения макроса](macros.md#macro-2059)

<a id="sym-1424489"></a>

## UE::IoStore::FOnDemandContentInstallReplay::FHeader::IsValid

Source/Runtime/Experimental/IoStore/OnDemand/Private/OnDemandContentInstallReplay.h, строка 41 · prototype

```
bool UE::IoStore::FOnDemandContentInstallReplay::FHeader::IsValid() const
```

[Разбор связанной реализации](symbols-1425.md#sym-1424453)

<a id="sym-1424490"></a>

## UE::IoStore::FOnDemandContentInstallReplay::FHeader::Size

Source/Runtime/Experimental/IoStore/OnDemand/Private/OnDemandContentInstallReplay.h, строка 42 · function

```
int64 UE::IoStore::FOnDemandContentInstallReplay::FHeader::Size()
```

Возвращает результат sizeof с аргументами FHeader. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 42–42

```
42 Возвращает sizeof(FHeader)
```

<a id="sym-1424491"></a>

## UE::IoStore::FOnDemandContentInstallReplay::FFooter::Size

Source/Runtime/Experimental/IoStore/OnDemand/Private/OnDemandContentInstallReplay.h, строка 54 · function

```
int64 UE::IoStore::FOnDemandContentInstallReplay::FFooter::Size()
```

Возвращает результат sizeof с аргументами FFooter. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 54–54

```
54 Возвращает sizeof(FFooter)
```

<a id="sym-1424492"></a>

## UE::IoStore::FOnDemandContentInstallReplay::FFooter::IsValid

Source/Runtime/Experimental/IoStore/OnDemand/Private/OnDemandContentInstallReplay.h, строка 55 · prototype

```
bool UE::IoStore::FOnDemandContentInstallReplay::FFooter::IsValid() const
```

[Разбор связанной реализации](symbols-1425.md#sym-1424454)

<a id="sym-1424493"></a>

## UE::IoStore::FOnDemandContentInstallReplay::FContentHandleEventData::operator ==

Source/Runtime/Experimental/IoStore/OnDemand/Private/OnDemandContentInstallReplay.h, строка 65 · prototype

```
bool UE::IoStore::FOnDemandContentInstallReplay::FContentHandleEventData::operator ==(const FContentHandleEventData & Other) const
```

Явное объявление · строки 65–65

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1424494"></a>

## UE::IoStore::FOnDemandContentInstallReplay::FContentHandleDestroyedEventData::operator ==

Source/Runtime/Experimental/IoStore/OnDemand/Private/OnDemandContentInstallReplay.h, строка 72 · prototype

```
bool UE::IoStore::FOnDemandContentInstallReplay::FContentHandleDestroyedEventData::operator ==(const FContentHandleDestroyedEventData & Other) const
```

Явное объявление · строки 72–72

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1424495"></a>

## UE::IoStore::FOnDemandContentInstallReplay::FInstallEventData::operator ==

Source/Runtime/Experimental/IoStore/OnDemand/Private/OnDemandContentInstallReplay.h, строка 84 · prototype

```
bool UE::IoStore::FOnDemandContentInstallReplay::FInstallEventData::operator ==(const FInstallEventData & Other) const
```

Явное объявление · строки 84–84

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1424496"></a>

## UE::IoStore::FOnDemandContentInstallReplay::FCancelInstallEventData::operator ==

Source/Runtime/Experimental/IoStore/OnDemand/Private/OnDemandContentInstallReplay.h, строка 91 · prototype

```
bool UE::IoStore::FOnDemandContentInstallReplay::FCancelInstallEventData::operator ==(const FCancelInstallEventData & Other) const
```

Явное объявление · строки 91–91

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1424497"></a>

## UE::IoStore::FOnDemandContentInstallReplay::FUpdatePriorityEventData::operator ==

Source/Runtime/Experimental/IoStore/OnDemand/Private/OnDemandContentInstallReplay.h, строка 99 · prototype

```
bool UE::IoStore::FOnDemandContentInstallReplay::FUpdatePriorityEventData::operator ==(const FUpdatePriorityEventData & Other) const
```

Явное объявление · строки 99–99

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1424498"></a>

## UE::IoStore::FOnDemandContentInstallReplay::FInstallDestroyedEventData::operator ==

Source/Runtime/Experimental/IoStore/OnDemand/Private/OnDemandContentInstallReplay.h, строка 106 · prototype

```
bool UE::IoStore::FOnDemandContentInstallReplay::FInstallDestroyedEventData::operator ==(const FInstallDestroyedEventData & Other) const
```

Явное объявление · строки 106–106

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1424499"></a>

## UE::IoStore::FOnDemandContentInstallReplay::operator ==

Source/Runtime/Experimental/IoStore/OnDemand/Private/OnDemandContentInstallReplay.h, строка 125 · prototype

```
bool UE::IoStore::FOnDemandContentInstallReplay::operator ==(const FOnDemandContentInstallReplay & Other) const
```

[Разбор связанной реализации](symbols-1425.md#sym-1424464)

<a id="sym-1424500"></a>

## UE::IoStore::FOnDemandContentInstallReplay::Load

Source/Runtime/Experimental/IoStore/OnDemand/Private/OnDemandContentInstallReplay.h, строка 128 · prototype

```
TResult<FOnDemandContentInstallReplay> UE::IoStore::FOnDemandContentInstallReplay::Load(const FString & Filename,int64 * OutFileSize=nullptr)
```

[Разбор связанной реализации](symbols-1425.md#sym-1424465)

<a id="sym-1424501"></a>

## UE::IoStore::FOnDemandContentInstallReplay::Save

Source/Runtime/Experimental/IoStore/OnDemand/Private/OnDemandContentInstallReplay.h, строка 129 · prototype

```
TResult<int64> UE::IoStore::FOnDemandContentInstallReplay::Save(const FOnDemandContentInstallReplay & Replay,const FString & Filename)
```

[Разбор связанной реализации](symbols-1425.md#sym-1424466)

<a id="sym-1424502"></a>

## UE::IoStore::FOnDemandContentInstallReplayRecorder::Get

Source/Runtime/Experimental/IoStore/OnDemand/Private/OnDemandContentInstallReplay.h, строка 140 · prototype

```
FOnDemandContentInstallReplayRecorder * UE::IoStore::FOnDemandContentInstallReplayRecorder::Get()
```

[Разбор связанной реализации](symbols-1425.md#sym-1424467)

<a id="sym-1424503"></a>

## UE::IoStore::FOnDemandContentInstallReplayRecorder::StartRecording

Source/Runtime/Experimental/IoStore/OnDemand/Private/OnDemandContentInstallReplay.h, строка 142 · prototype

```
void UE::IoStore::FOnDemandContentInstallReplayRecorder::StartRecording(FOnDemandContentInstallReplayRecorder * InInstance)
```

[Разбор связанной реализации](symbols-1425.md#sym-1424468)

<a id="sym-1424504"></a>

## UE::IoStore::FOnDemandContentInstallReplayRecorder::StopRecording

Source/Runtime/Experimental/IoStore/OnDemand/Private/OnDemandContentInstallReplay.h, строка 145 · prototype

```
TValueOrError<FOnDemandContentInstallReplay,void> UE::IoStore::FOnDemandContentInstallReplayRecorder::StopRecording()
```

[Разбор связанной реализации](symbols-1425.md#sym-1424470)

Комментарий исходника

```
TODO: return TResult
```

<a id="sym-1424505"></a>

## UE::IoStore::FOnDemandContentInstallReplayRecorder::RecordContentHandle

Source/Runtime/Experimental/IoStore/OnDemand/Private/OnDemandContentInstallReplay.h, строка 148 · prototype

```
void UE::IoStore::FOnDemandContentInstallReplayRecorder::RecordContentHandle(UPTRINT HandleId,FString && DebugName)
```

[Разбор связанной реализации](symbols-1425.md#sym-1424471)

Комментарий исходника

```
Records the public content handle, no the internal implementation
```

<a id="sym-1424506"></a>

## UE::IoStore::FOnDemandContentInstallReplayRecorder::RecordContentHandleDestroyed

Source/Runtime/Experimental/IoStore/OnDemand/Private/OnDemandContentInstallReplay.h, строка 150 · prototype

```
void UE::IoStore::FOnDemandContentInstallReplayRecorder::RecordContentHandleDestroyed(UPTRINT HandleId)
```

[Разбор связанной реализации](symbols-1425.md#sym-1424472)

<a id="sym-1424507"></a>

## UE::IoStore::FOnDemandContentInstallReplayRecorder::RecordInstall

Source/Runtime/Experimental/IoStore/OnDemand/Private/OnDemandContentInstallReplay.h, строка 152 · prototype

```
void UE::IoStore::FOnDemandContentInstallReplayRecorder::RecordInstall(UPTRINT RequestId,UPTRINT HandleId,const FString & MountId,const TArray<FString> & TagSets,const TArray<FPackageId> & PackageIds,int32 Priority,EOnDemandInstallOptions Options)
```

[Разбор связанной реализации](symbols-1425.md#sym-1424473)

<a id="sym-1424508"></a>

## UE::IoStore::FOnDemandContentInstallReplayRecorder::RecordInstall

Source/Runtime/Experimental/IoStore/OnDemand/Private/OnDemandContentInstallReplay.h, строка 161 · prototype

```
void UE::IoStore::FOnDemandContentInstallReplayRecorder::RecordInstall(UPTRINT RequestId,UPTRINT HandleId,FString && MountId,TArray<FString> && TagSets,TArray<FPackageId> && PackageIds,int32 Priority,EOnDemandInstallOptions Options)
```

[Разбор связанной реализации](symbols-1425.md#sym-1424474)

<a id="sym-1424509"></a>

## UE::IoStore::FOnDemandContentInstallReplayRecorder::RecordCancel

Source/Runtime/Experimental/IoStore/OnDemand/Private/OnDemandContentInstallReplay.h, строка 170 · prototype

```
void UE::IoStore::FOnDemandContentInstallReplayRecorder::RecordCancel(UPTRINT RequestId)
```

[Разбор связанной реализации](symbols-1425.md#sym-1424475)

<a id="sym-1424510"></a>

## UE::IoStore::FOnDemandContentInstallReplayRecorder::RecordUpdatePriority

Source/Runtime/Experimental/IoStore/OnDemand/Private/OnDemandContentInstallReplay.h, строка 172 · prototype

```
void UE::IoStore::FOnDemandContentInstallReplayRecorder::RecordUpdatePriority(UPTRINT RequestId,int32 NewPriority)
```

[Разбор связанной реализации](symbols-1425.md#sym-1424476)

<a id="sym-1424511"></a>

## UE::IoStore::FOnDemandContentInstallReplayRecorder::RecordInstallDestroyed

Source/Runtime/Experimental/IoStore/OnDemand/Private/OnDemandContentInstallReplay.h, строка 174 · prototype

```
void UE::IoStore::FOnDemandContentInstallReplayRecorder::RecordInstallDestroyed(UPTRINT RequestId)
```

[Разбор связанной реализации](symbols-1425.md#sym-1424477)

<a id="sym-1424512"></a>

## UE::IoStore::FOnDemandContentInstallReplayRecorder::IsValid

Source/Runtime/Experimental/IoStore/OnDemand/Private/OnDemandContentInstallReplay.h, строка 176 · function

```
bool UE::IoStore::FOnDemandContentInstallReplayRecorder::IsValid() const
```

AST · строки 176–176

```
176 Возвращает bValid
```

<a id="sym-1424513"></a>

## UE::IoStore::FOnDemandContentInstallReplayRecorder::StartRecordingInternal

Source/Runtime/Experimental/IoStore/OnDemand/Private/OnDemandContentInstallReplay.h, строка 179 · prototype

```
void UE::IoStore::FOnDemandContentInstallReplayRecorder::StartRecordingInternal()
```

[Разбор связанной реализации](symbols-1425.md#sym-1424469)

<a id="sym-1424514"></a>

## UE::IoStore::FOnDemandContentInstallReplayRecorder::Reset

Source/Runtime/Experimental/IoStore/OnDemand/Private/OnDemandContentInstallReplay.h, строка 181 · prototype

```
void UE::IoStore::FOnDemandContentInstallReplayRecorder::Reset(bool bInValid=false)
```

[Разбор связанной реализации](symbols-1425.md#sym-1424478)

<a id="sym-1424515"></a>

## UE::IoStore::FOnDemandContentInstallReplayRecorder::GetTimeOffset

Source/Runtime/Experimental/IoStore/OnDemand/Private/OnDemandContentInstallReplay.h, строка 183 · prototype

```
int64 UE::IoStore::FOnDemandContentInstallReplayRecorder::GetTimeOffset() const
```

[Разбор связанной реализации](symbols-1425.md#sym-1424479)

<a id="sym-1424516"></a>

## UE::IoStore::FOnDemandContentInstallReplayRecorder::AddEvent

Source/Runtime/Experimental/IoStore/OnDemand/Private/OnDemandContentInstallReplay.h, строка 186 · function

```
int64 UE::IoStore::FOnDemandContentInstallReplayRecorder::AddEvent(EventType && InEvent)
```

AST · строки 186–198

```
188 Объявляет — const int64 TimeOffset = GetTimeOffset();
189 Объявляет — const int64 EventIndex = Events.Add( FOnDemandContentInstallReplay::FEvent { .TimeOffset = TimeOffset, .EventData = FOnDemandContentInstallReplay::FEventVariant( TInPlaceType<EventType>(), MoveTemp(InEvent)) } );
197 Возвращает EventIndex
```

<a id="sym-1424517"></a>

## UE::IoStore::Private::SecondsToMillicseconds

Source/Runtime/Experimental/IoStore/OnDemand/Private/OnDemandContentInstaller.cpp, строка 106 · function

```
int32 UE::IoStore::Private::SecondsToMillicseconds(double Seconds)
```

AST · строки 106–109

```
108 Возвращает Seconds > 0.0 ? int32(Seconds * 1000.0) : 0
```

<a id="sym-1424518"></a>

## UE::IoStore::Private::GetPackageStoreEntry

Source/Runtime/Experimental/IoStore/OnDemand/Private/OnDemandContentInstaller.cpp, строка 112 · function

```
EPackageStoreEntryStatus UE::IoStore::Private::GetPackageStoreEntry(FPackageStore & PackageStore,IOnDemandPackageStoreBackend & OnDemandPackageStore,const FPackageId & PackageId,FPackageStoreEntry & OutPackageStoreEntry,bool & bOnDemand)
```

AST · строки 112–146

```
119 Объявляет — EPackageStoreEntryStatus EntryStatus = EPackageStoreEntryStatus::Missing;
120 Записывает в bOnDemand значение false
122 Вызывает FPackageStoreInternal::IterateBackends( PackageStore, [&EntryStatus, &OutPackageStoreEntry, &bOnDemand, &OnDemandPackageStore, &PackageId](IPackageStoreBackend& Backend) { const bool bOnDemandPackageStore = &OnDemandPackageStore == &Backend; if (bOnDemandPackageStore) { // When running with -iax.devmode, the on-demand package store reports // unreferenced entries as 'Missing' so that lower-priority backends // (e.g., the file backend) can attempt to load the package. // Query the on-demand package store directly to bypass the development mode check. EntryStatus = OnDemandPackageStore.GetPackageStoreEntryInternal(PackageId, OutPackageStoreEntry); } else { EntryStatus = Backend.GetPackageStoreEntry(PackageId, NAME_None, OutPackageStoreEntry); } const bool bMissing = EntryStatus == EPackageStoreEntryStatus::None || EntryStatus == EPackageStoreEntryStatus::Missing; bOnDemand = !bMissing && bOnDemandPackageStore; return bMissing; })
145 Возвращает EntryStatus
```

<a id="sym-1424519"></a>

## UE::IoStore::Private::GetPackageStoreEntry::__anond7d7dfa80102

Source/Runtime/Experimental/IoStore/OnDemand/Private/OnDemandContentInstaller.cpp, строка 125 · function

```
UE::IoStore::Private::GetPackageStoreEntry::__anond7d7dfa80102(IPackageStoreBackend& Backend)
```

Лямбда AST · строки 125–143

```
124 Захват лямбды — [&EntryStatus, &OutPackageStoreEntry, &bOnDemand, &OnDemandPackageStore, &PackageId]
126 Объявляет — const bool bOnDemandPackageStore = &OnDemandPackageStore == &Backend;
127 Если (bOnDemandPackageStore)
133   Записывает в EntryStatus значение OnDemandPackageStore.GetPackageStoreEntryInternal(PackageId, OutPackageStoreEntry)
135 Иначе
137   Записывает в EntryStatus значение Backend.GetPackageStoreEntry(PackageId, NAME_None, OutPackageStoreEntry)
140 Объявляет — const bool bMissing = EntryStatus == EPackageStoreEntryStatus::None || EntryStatus == EPackageStoreEntryStatus::Missing;
141 Записывает в bOnDemand значение !bMissing && bOnDemandPackageStore
142 Возвращает bMissing
```

<a id="sym-1424520"></a>

## UE::IoStore::Private::VisitPackageDependencies

Source/Runtime/Experimental/IoStore/OnDemand/Private/OnDemandContentInstaller.cpp, строка 149 · function

```
void UE::IoStore::Private::VisitPackageDependencies(const TSharedPtr<IOnDemandPackageStoreBackend> & OnDemandPackageStore,const TSet<FPackageId> & PackageIds,bool bIncludeSoftReferences,FPackageDependencyVisitor Visitor,FPackageStoreReadScope * InReadScope)
```

AST · строки 149–234

```
156 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(FOnDemandContentInstaller::TVisitPackageDependencies)
158 Объявляет — TRingBuffer<FPackageId> Queue;
159 Объявляет — TSet<FPackageId> Visitied;
161 Вызывает Visitied.Reserve(PackageIds.Num())
162 Вызывает Queue.Reserve(PackageIds.Num())
163 Перебор — for (const FPackageId& PackageId : PackageIds)
165   Вызывает Queue.Add(PackageId)
168 Объявляет — FPackageStore& PackageStore = FPackageStore::Get();
169 Объявляет — TOptional<FPackageStoreReadScope> ReadScope;
170 Если (InReadScope == nullptr)
172   Вызывает ReadScope.Emplace(PackageStore)
175 Цикл с условием — while (!Queue.IsEmpty())
177   Объявляет — FPackageId PackageId = Queue.PopFrontValue();
179   Объявляет — FName SourcePackageName;
180   Объявляет — FPackageId RedirectedToPackageId;
181   Если (PackageStore.GetPackageRedirectInfo(PackageId, SourcePackageName, RedirectedToPackageId))
183     Записывает в PackageId значение RedirectedToPackageId
187   Объявляет — bool bIsAlreadyInSet = false;
188   Вызывает Visitied.Add(PackageId, &bIsAlreadyInSet)
189   Если (bIsAlreadyInSet)
191     Переходит к следующей итерации — continue;
194   Объявляет — FPackageStoreEntry PackageStoreEntry;
195   Объявляет — bool bOnDemand = false;
196   Объявляет — const EPackageStoreEntryStatus EntryStatus = GetPackageStoreEntry( PackageStore, *OnDemandPackageStore, PackageId, PackageStoreEntry, bOnDemand);
203   Объявляет — const bool bContinue = Visitor(PackageId, EntryStatus, PackageStoreEntry, bOnDemand);
204   Если (bContinue == false)
206     Выходит из ближайшего цикла или switch — break;
209   Если (EntryStatus != EPackageStoreEntryStatus::Missing)
211     Перебор — for (const FPackageId& ImportedPackageId : PackageStoreEntry.ImportedPackageIds)
213       Если (!Visitied.Contains(ImportedPackageId))
215         Вызывает Queue.Add(ImportedPackageId)
219     Если (bIncludeSoftReferences)
221       Объявляет — TConstArrayView<FPackageId> SoftReferences;
222       Объявляет — TConstArrayView<uint32> Indices = PackageStore.GetSoftReferences(PackageId, SoftReferences);
223       Перебор — for (uint32 Idx : Indices)
225         Объявляет — const FPackageId& SoftRef = SoftReferences[Idx];
226         Если (!Visitied.Contains(SoftRef))
228           Вызывает Queue.Add(SoftRef)
```

<a id="sym-1424521"></a>

## UE::IoStore::Private::IsPackageStoreEntryMissing

Source/Runtime/Experimental/IoStore/OnDemand/Private/OnDemandContentInstaller.cpp, строка 236 · function

```
bool UE::IoStore::Private::IsPackageStoreEntryMissing(EPackageStoreEntryStatus EntryStatus)
```

AST · строки 236–246

```
238 Ветка препроцессора — #if !UE_BUILD_SHIPPING
239   Объявляет — const float ErrorChance = UE::IoStore::CVars::IoStoreChunkMissingErrorChance;
240   Если (ErrorChance > 0.0f && (FMath::RandRange(0.0f, 100.0f) < ErrorChance))
242     Записывает в EntryStatus значение EPackageStoreEntryStatus::Missing
245 Возвращает EntryStatus == EPackageStoreEntryStatus::Missing
```

<a id="sym-1424522"></a>

## UE::IoStore::Private::ResolveChunksToInstall

Source/Runtime/Experimental/IoStore/OnDemand/Private/OnDemandContentInstaller.cpp, строка 249 · function

```
void UE::IoStore::Private::ResolveChunksToInstall(const TSharedPtr<IOnDemandPackageStoreBackend> & OnDemandPackageStore,const TSet<FSharedOnDemandContainer> & Containers,const TSet<FPackageId> & PackageIds,bool bIncludeSoftReferences,bool bIncludeOptionalBulkData,TArray<FOnDemandChunkInfoList> & OutResolvedContainerChunks,TSet<FIoChunkId> & OutMissing)
```

AST · строки 249–374

```
258 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(FOnDemandContentInstaller::ResolveChunksToInstall)
260 Перебор — for (const FSharedOnDemandContainer& Container : Containers)
262   Объявляет — FOnDemandChunkInfoList& ResolvedChunks = OutResolvedContainerChunks.Emplace_GetRef(Container);
265 Объявляет — TSet<FPackageId> ResolvedPackageIds;
266 Объявляет — TSet<FIoChunkId> ShaderMapChunkIds;
267 Вызывает VisitPackageDependencies( OnDemandPackageStore, PackageIds, bIncludeSoftReferences, [&ResolvedPackageIds, &ShaderMapChunkIds, &OutMissing]( FPackageId PackageId, EPackageStoreEntryStatus EntryStatus, const FPackageStoreEntry& PackageStoreEntry, bool bOnDemand) { if (IsPackageStoreEntryMissing(EntryStatus)) { OutMissing.Add(CreatePackageDataChunkId(PackageId)); } else if (bOnDemand) { ResolvedPackageIds.Add(PackageId); if (PackageStoreEntry.ShaderMapHashes.IsEmpty() == false) { FCoreDelegates::ResolvePackageShaderMaps.ExecuteIfBound( PackageStoreEntry.ShaderMapHashes, [&ShaderMapChunkIds](const FIoChunkId& ChunkId) { ShaderMapChunkIds.Add(ChunkId); }); } } return true; })
298 Объявляет — auto FindChunkEntry = [&OutResolvedContainerChunks](const FIoChunkId& ChunkId, int32& OutIndex) -> FOnDemandChunkInfoList* { for (FOnDemandChunkInfoList& ContainerChunks : OutResolvedContainerChunks) { if (OutIndex = ContainerChunks.SharedContainer->FindChunkEntryIndex(ChunkId); OutIndex != INDEX_NONE) { return &ContainerChunks; } } return nullptr; };
311 Перебор — for (const FIoChunkId& ChunkId : ShaderMapChunkIds)
313   Объявляет — int32 EntryIndex = INDEX_NONE;
314   Если (FOnDemandChunkInfoList* ResolvedChunks = FindChunkEntry(ChunkId, EntryIndex))
316     Вызывает check(EntryIndex != INDEX_NONE)
317     Вызывает ResolvedChunks->Indices.Emplace(EntryIndex)
319   Иначе
321     Вызывает OutMissing.Add(ChunkId)
326 Перебор — for (const FPackageId& PackageId : ResolvedPackageIds)
328   Объявляет — const FIoChunkId PackageChunkId = CreatePackageDataChunkId(PackageId);
329   Объявляет — int32 EntryIndex = INDEX_NONE;
330   Объявляет — FOnDemandChunkInfoList* ResolvedChunks = FindChunkEntry(PackageChunkId, EntryIndex);
332   Если (ResolvedChunks == nullptr)
334     Вызывает UE_LOGF(LogIoStoreOnDemand, Warning, "Failed to resolve I/O store chunk for package ID '%ls'", *LexToString(PackageId))
335     Переходит к следующей итерации — continue;
338   Вызывает check(EntryIndex != INDEX_NONE)
339   Вызывает ResolvedChunks->Indices.Emplace(EntryIndex)
341   Объявляет — static constexpr const EIoChunkType RequiredChunkTypes[] = { EIoChunkType::BulkData, EIoChunkType::MemoryMappedBulkData };
347   Объявляет — static constexpr const EIoChunkType RequiredAndOptionalChunkTypes[] = { EIoChunkType::BulkData, EIoChunkType::OptionalBulkData, EIoChunkType::MemoryMappedBulkData };
354   Объявляет — TConstArrayView<EIoChunkType> AdditionalChunkTypes = bIncludeOptionalBulkData ? MakeArrayView<const EIoChunkType>(RequiredAndOptionalChunkTypes, UE_ARRAY_COUNT(RequiredAndOptionalChunkTypes)) : MakeArrayView<const EIoChunkType>(RequiredChunkTypes, UE_ARRAY_COUNT(RequiredChunkTypes));
358   Перебор — for (EIoChunkType ChunkType : AdditionalChunkTypes)
361     Объявляет — const FIoChunkId ChunkId = CreateBulkDataIoChunkId(PackageId.Value(), 0, 0, ChunkType);
362     Если (ResolvedChunks = FindChunkEntry(ChunkId, EntryIndex); ResolvedChunks != nullptr)
364       Вызывает check(EntryIndex != INDEX_NONE)
365       Вызывает ResolvedChunks->Indices.Emplace(EntryIndex)
370 Перебор — for (FOnDemandChunkInfoList& ResolvedChunks : OutResolvedContainerChunks)
372   Вызывает ResolvedChunks.Indices.Sort()
```

<a id="sym-1424523"></a>

## UE::IoStore::Private::ResolveChunksToInstall::__anond7d7dfa80202

Source/Runtime/Experimental/IoStore/OnDemand/Private/OnDemandContentInstaller.cpp, строка 276 · function

```
UE::IoStore::Private::ResolveChunksToInstall::__anond7d7dfa80202( FPackageId PackageId, EPackageStoreEntryStatus EntryStatus, const FPackageStoreEntry& PackageStoreEntry, bool bOnDemand)
```

Лямбда AST · строки 276–296

```
271 Захват лямбды — [&ResolvedPackageIds, &ShaderMapChunkIds, &OutMissing]
277 Если (IsPackageStoreEntryMissing(EntryStatus))
279   Вызывает OutMissing.Add(CreatePackageDataChunkId(PackageId))
281 Иначе
281   Если (bOnDemand)
283     Вызывает ResolvedPackageIds.Add(PackageId)
284     Если (PackageStoreEntry.ShaderMapHashes.IsEmpty() == false)
286       Вызывает FCoreDelegates::ResolvePackageShaderMaps.ExecuteIfBound( PackageStoreEntry.ShaderMapHashes, [&ShaderMapChunkIds](const FIoChunkId& ChunkId) { ShaderMapChunkIds.Add(ChunkId); })
295 Возвращает true
```

<a id="sym-1424524"></a>

## UE::IoStore::Private::ResolveChunksToInstall::__anond7d7dfa80202::__anond7d7dfa80302

Source/Runtime/Experimental/IoStore/OnDemand/Private/OnDemandContentInstaller.cpp, строка 289 · function

```
UE::IoStore::Private::ResolveChunksToInstall::__anond7d7dfa80202::__anond7d7dfa80302(const FIoChunkId& ChunkId)
```

Лямбда AST · строки 289–291

```
288 Захват лямбды — [&ShaderMapChunkIds]
290 Вызывает ShaderMapChunkIds.Add(ChunkId)
```

<a id="sym-1424525"></a>

## UE::IoStore::Private::ResolveChunksToInstall::__anond7d7dfa80402

Source/Runtime/Experimental/IoStore/OnDemand/Private/OnDemandContentInstaller.cpp, строка 299 · function

```
FOnDemandChunkInfoList * UE::IoStore::Private::ResolveChunksToInstall::__anond7d7dfa80402(const FIoChunkId& ChunkId, int32& OutIndex)
```

Лямбда AST · строки 299–308

```
298 Захват лямбды — [&OutResolvedContainerChunks]
300 Перебор — for (FOnDemandChunkInfoList& ContainerChunks : OutResolvedContainerChunks)
302   Если (OutIndex = ContainerChunks.SharedContainer->FindChunkEntryIndex(ChunkId); OutIndex != INDEX_NONE)
304     Возвращает &ContainerChunks
307 Возвращает nullptr
```

<a id="sym-1424526"></a>

## UE::IoStore::FOnDemandContentInstaller::FRequest::ConsumeError

Source/Runtime/Experimental/IoStore/OnDemand/Private/OnDemandContentInstaller.cpp, строка 381 · function

```
TOptional<UE::UnifiedError::FError> UE::IoStore::FOnDemandContentInstaller::FRequest::ConsumeError()
```

Границы Ctags · строки 381–393

```
383 Если (Result.HasError())
385   Возвращает TOptional<UE::UnifiedError::FError>(Result.StealError())
387 Иначе
387   Если (IsCancelled())
389     Возвращает TOptional<UE::UnifiedError::FError>(UE::Core::CancellationError())
392 Возвращает TOptional<UE::UnifiedError::FError>()
```

<a id="sym-1424527"></a>

## UE::IoStore::FOnDemandContentInstaller::FRequest::FInstall::FInstall

Source/Runtime/Experimental/IoStore/OnDemand/Private/OnDemandContentInstaller.cpp, строка 396 · function

```
UE::IoStore::FOnDemandContentInstaller::FRequest::FInstall::FInstall(UPTRINT InstallerRequest,FOnDemandInstallArgs && InArgs,FOnDemandInstallCompleted && InOnCompleted,FOnDemandInstallProgressed && InOnProgress)
```

Границы Ctags · строки 396–406

```
405 Пустое тело функции.
```

<a id="sym-1424528"></a>

## UE::IoStore::FOnDemandContentInstaller::FRequest::FInstall::~FInstall

Source/Runtime/Experimental/IoStore/OnDemand/Private/OnDemandContentInstaller.cpp, строка 408 · prototype

```
UE::IoStore::FOnDemandContentInstaller::FRequest::FInstall::~FInstall()
```

Явное объявление · строки 408–408

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1424529"></a>

## UE::IoStore::FOnDemandContentInstaller::FOnDemandContentInstaller

Source/Runtime/Experimental/IoStore/OnDemand/Private/OnDemandContentInstaller.cpp, строка 410 · function

```
UE::IoStore::FOnDemandContentInstaller::FOnDemandContentInstaller(FOnDemandIoStore & InIoStore)
```

AST · строки 410–414

```
411 Инициализирует — : IoStore(InIoStore) , InstallerPipe(TEXT("IoStoreOnDemandInstallerPipe"))
413 Пустое тело функции.
```

<a id="sym-1424530"></a>

## UE::IoStore::FOnDemandContentInstaller::~FOnDemandContentInstaller

Source/Runtime/Experimental/IoStore/OnDemand/Private/OnDemandContentInstaller.cpp, строка 416 · function

```
UE::IoStore::FOnDemandContentInstaller::~FOnDemandContentInstaller()
```

Передаёт управление Shutdown без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 416–419

```
418 Вызывает Shutdown()
```

<a id="sym-1424531"></a>

## UE::IoStore::FOnDemandContentInstaller::EnqueueInstallRequest

Source/Runtime/Experimental/IoStore/OnDemand/Private/OnDemandContentInstaller.cpp, строка 421 · function

```
FSharedInternalInstallRequest UE::IoStore::FOnDemandContentInstaller::EnqueueInstallRequest(FOnDemandInstallArgs && Args,FOnDemandInstallCompleted && OnCompleted,FOnDemandInstallProgressed && OnProgress)
```

AST · строки 421–445

```
426 Объявляет — FRequest* Request = nullptr;
428 Объявляет — TUniqueLock Lock(Mutex);
429 Записывает в Request значение RequestAllocator.Alloc()
432 Операция — new(Request) FRequest(MoveTemp(Args), MoveTemp(OnCompleted), MoveTemp(OnProgress))
433 Объявляет — FRequest::FInstall& InstallData = Request->AsInstall();
434 Записывает в InstallData.Request->IoStore значение IoStore.AsWeak()
435 Записывает в InstallData.CacheHandle значение IoStore.InstallCache->BeginInstall()
437 Вызывает FOnDemandContentInstallerStats::OnRequestEnqueued()
439 Вызывает InstallerPipe.Launch( TEXT("ProcessIoStoreOnDemandInstallRequest"), [this, Request] { ProcessInstallRequest(*Request); }, UE::Tasks::ETaskPriority::BackgroundLow)
444 Возвращает InstallData.Request
```

<a id="sym-1424532"></a>

## UE::IoStore::FOnDemandContentInstaller::EnqueueInstallRequest::__anond7d7dfa80502

Source/Runtime/Experimental/IoStore/OnDemand/Private/OnDemandContentInstaller.cpp, строка 441 · function

```
UE::IoStore::FOnDemandContentInstaller::EnqueueInstallRequest::__anond7d7dfa80502
```

Лямбда AST · строки 441–441

```
441 Захват лямбды — [this, Request]
441 Вызывает ProcessInstallRequest(*Request)
```

<a id="sym-1424533"></a>

## UE::IoStore::FOnDemandContentInstaller::EnqueuePurgeRequest

Source/Runtime/Experimental/IoStore/OnDemand/Private/OnDemandContentInstaller.cpp, строка 447 · function

```
void UE::IoStore::FOnDemandContentInstaller::EnqueuePurgeRequest(FOnDemandPurgeArgs && Args,FOnDemandPurgeCompleted && OnCompleted)
```

AST · строки 447–455

```
450 Объявляет — TUniqueLock Lock(Mutex);
451 Вызывает RequestQueue.HeapPush(RequestAllocator.Construct(MoveTemp(Args), MoveTemp(OnCompleted)), RequestSortPredicate)
454 Вызывает TryExecuteNextRequest()
```

<a id="sym-1424534"></a>

## UE::IoStore::FOnDemandContentInstaller::EnqueueDefragRequest

Source/Runtime/Experimental/IoStore/OnDemand/Private/OnDemandContentInstaller.cpp, строка 457 · function

```
void UE::IoStore::FOnDemandContentInstaller::EnqueueDefragRequest(FOnDemandDefragArgs && Args,FOnDemandDefragCompleted && OnCompleted)
```

AST · строки 457–465

```
460 Объявляет — TUniqueLock Lock(Mutex);
461 Вызывает RequestQueue.HeapPush(RequestAllocator.Construct(MoveTemp(Args), MoveTemp(OnCompleted)), RequestSortPredicate)
464 Вызывает TryExecuteNextRequest()
```

<a id="sym-1424535"></a>

## UE::IoStore::FOnDemandContentInstaller::EnqueueVerifyRequest

Source/Runtime/Experimental/IoStore/OnDemand/Private/OnDemandContentInstaller.cpp, строка 467 · function

```
void UE::IoStore::FOnDemandContentInstaller::EnqueueVerifyRequest(FOnDemandVerifyCacheCompleted && OnCompleted)
```

AST · строки 467–475

```
470 Объявляет — TUniqueLock Lock(Mutex);
471 Вызывает RequestQueue.HeapPush(RequestAllocator.Construct(MoveTemp(OnCompleted)), RequestSortPredicate)
474 Вызывает TryExecuteNextRequest()
```

<a id="sym-1424536"></a>

## UE::IoStore::FOnDemandContentInstaller::EnqueueFlushLastAccessRequest

Source/Runtime/Experimental/IoStore/OnDemand/Private/OnDemandContentInstaller.cpp, строка 477 · function

```
void UE::IoStore::FOnDemandContentInstaller::EnqueueFlushLastAccessRequest(FOnDemandFlushLastAccessArgs && Args,FOnDemandFlushLastAccessCompleted && OnCompleted)
```

AST · строки 477–485

```
480 Объявляет — TUniqueLock Lock(Mutex);
481 Вызывает RequestQueue.HeapPush(RequestAllocator.Construct(MoveTemp(Args), MoveTemp(OnCompleted)), RequestSortPredicate)
484 Вызывает TryExecuteNextRequest()
```

<a id="sym-1424537"></a>

## UE::IoStore::FOnDemandContentInstaller::ScheduleReleaseContentRequestTask

Source/Runtime/Experimental/IoStore/OnDemand/Private/OnDemandContentInstaller.cpp, строка 487 · function

```
void UE::IoStore::FOnDemandContentInstaller::ScheduleReleaseContentRequestTask(UPTRINT HandleId)
```

AST · строки 487–556

```
489 Объявляет — auto Task = [this, HandleId] { TRACE_CPUPROFILER_EVENT_SCOPE(FOnDemandContentInstaller::ReleaseContentTask); FOnDemandFlushLastAccessArgs FlushLastAccessArgs; FlushLastAccessArgs.bForceLastAccessDirty = false; { UE::TUniqueLock Lock(IoStore.ContainerMutex); for (FSharedOnDemandContainer& Container : IoStore.Containers) { if (EnumHasAnyFlags(Container->Flags, EOnDemandContainerFlags::StreamOnDemand)) { continue; } TUniqueLock RefsLock(Container->ReferencesMutex); const int32 RemoveIndex = Container->ChunkEntryReferences.IndexOfByPredicate( [HandleId](const FOnDemandChunkEntryReferences& Refs) { return Refs.ContentHandleId == HandleId; } ); if (RemoveIndex == INDEX_NONE) { continue; } // Note: A referencer is only added to the first container found that has a chunk, and the // referencer is not added the same container more than once. So once the referencer is removed, // we only need to inspect the current container for unreffed chunks. FlushLastAccessArgs.RemovedChunkEntryReferences.Add(MakeTuple( Container, MoveTemp(Container->ChunkEntryReferences[RemoveIndex].Indices) )); Container->ChunkEntryReferences.RemoveAtSwap(RemoveIndex); } } // Package store needs to be aware of install state if (ensureMsgf(IoStore.PackageStoreBackend, TEXT("PackageStoreBackend is null, is this a prefork server?"))) { IoStore.PackageStoreBackend->NeedsUpdate(EOnDemandPackageStoreUpdateMode::ReferencedPackages); } if (FlushLastAccessArgs.RemovedChunkEntryReferences.IsEmpty() == false) { LLM_SCOPE_BYNAME(TEXT("FileSystem/OnDemandIoStore")); EnqueueFlushLastAccessRequest(MoveTemp(FlushLastAccessArgs), nullptr); } };
545 Если (CVars::bReleaseContentAsync)
547   Вызывает InstallerPipe.Launch( TEXT("OnDemandIoStore::CompleteReleaseContentRequest"), MoveTemp(Task), UE::Tasks::ETaskPriority::BackgroundLow)
552 Иначе
554   Вызывает Task()
```

<a id="sym-1424538"></a>

## UE::IoStore::FOnDemandContentInstaller::ScheduleReleaseContentRequestTask::__anond7d7dfa80602

Source/Runtime/Experimental/IoStore/OnDemand/Private/OnDemandContentInstaller.cpp, строка 490 · function

```
UE::IoStore::FOnDemandContentInstaller::ScheduleReleaseContentRequestTask::__anond7d7dfa80602
```

Лямбда AST · строки 490–543

```
489 Захват лямбды — [this, HandleId]
491 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(FOnDemandContentInstaller::ReleaseContentTask)
493 Объявляет — FOnDemandFlushLastAccessArgs FlushLastAccessArgs;
494 Записывает в FlushLastAccessArgs.bForceLastAccessDirty значение false
497 Объявляет — UE::TUniqueLock Lock(IoStore.ContainerMutex);
499 Перебор — for (FSharedOnDemandContainer& Container : IoStore.Containers)
501   Если (EnumHasAnyFlags(Container->Flags, EOnDemandContainerFlags::StreamOnDemand))
503     Переходит к следующей итерации — continue;
506   Объявляет — TUniqueLock RefsLock(Container->ReferencesMutex);
508   Объявляет — const int32 RemoveIndex = Container->ChunkEntryReferences.IndexOfByPredicate( [HandleId](const FOnDemandChunkEntryReferences& Refs) { return Refs.ContentHandleId == HandleId; } );
515   Если (RemoveIndex == INDEX_NONE)
517     Переходит к следующей итерации — continue;
524   Вызывает FlushLastAccessArgs.RemovedChunkEntryReferences.Add(MakeTuple( Container, MoveTemp(Container->ChunkEntryReferences[RemoveIndex].Indices) ))
528   Вызывает Container->ChunkEntryReferences.RemoveAtSwap(RemoveIndex)
533 Если (ensureMsgf(IoStore.PackageStoreBackend, TEXT("PackageStoreBackend is null, is this a prefork server?")))
535   Вызывает IoStore.PackageStoreBackend->NeedsUpdate(EOnDemandPackageStoreUpdateMode::ReferencedPackages)
538 Если (FlushLastAccessArgs.RemovedChunkEntryReferences.IsEmpty() == false)
540   Вызывает LLM_SCOPE_BYNAME(TEXT("FileSystem/OnDemandIoStore"))
541   Вызывает EnqueueFlushLastAccessRequest(MoveTemp(FlushLastAccessArgs), nullptr)
```

<a id="sym-1424539"></a>

## UE::IoStore::FOnDemandContentInstaller::ScheduleReleaseContentRequestTask::__anond7d7dfa80602::__anond7d7dfa80702

Source/Runtime/Experimental/IoStore/OnDemand/Private/OnDemandContentInstaller.cpp, строка 510 · function

```
UE::IoStore::FOnDemandContentInstaller::ScheduleReleaseContentRequestTask::__anond7d7dfa80602::__anond7d7dfa80702(const FOnDemandChunkEntryReferences& Refs)
```

Лямбда AST · строки 510–512

```
509 Захват лямбды — [HandleId]
511 Возвращает Refs.ContentHandleId == HandleId
```

<a id="sym-1424540"></a>

## UE::IoStore::FOnDemandContentInstaller::CancelInstallRequest

Source/Runtime/Experimental/IoStore/OnDemand/Private/OnDemandContentInstaller.cpp, строка 558 · function

```
void UE::IoStore::FOnDemandContentInstaller::CancelInstallRequest(FSharedInternalInstallRequest InstallRequest)
```

AST · строки 558–629

```
560 Вызывает InstallerPipe.Launch( TEXT("CancelIoStoreOnDemandInstallRequest"), [this, InstallRequest] { TRACE_CPUPROFILER_EVENT_SCOPE(FOnDemandContentInstaller::CancelIoStoreOnDemandInstallRequest); FRequest* ToComplete = nullptr; { if (InstallRequest->InstallerRequest == 0) { return; } FRequest* Request = reinterpret_cast<FRequest*>(InstallRequest->InstallerRequest); FRequest::FInstall& Install = Request->AsInstall(); if (Install.bHttpRequestsIssued) { if (Request->TryCancel() == false) { return; } #if !UE_BUILD_SHIPPING if (FOnDemandContentInstallReplayRecorder* Recorder = FOnDemandContentInstallReplayRecorder::Get()) { Recorder->RecordCancel(InstallRequest->InstallerRequest); } #endif // !UE_BUILD_SHIPPING UE_LOGF(LogIoStoreOnDemand, Verbose, "Cancelling install request, ContentHandle=(%ls)", *LexToString(Install.Args.ContentHandle)); int32 NumCancelled = 0; TryCancelHttpRequestsForInstallRequest(Install, NumCancelled); UE_LOGF(LogIoStoreOnDemand, Verbose, "Cancelled %d HTTP request(s) due to install request cancellation", NumCancelled); } else { if (Request->TryCancel() == false) { return; } #if !UE_BUILD_SHIPPING if (FOnDemandContentInstallReplayRecorder* Recorder = FOnDemandContentInstallReplayRecorder::Get()) { Recorder->RecordCancel(InstallRequest->InstallerRequest); } #endif // !UE_BUILD_SHIPPING UE_LOGF(LogIoStoreOnDemand, Verbose, "Cancelling install request, ContentHandle=(%ls)", *LexToString(Install.Args.ContentHandle)); TUniqueLock Lock(Mutex); if (RequestQueue.Remove(Request) > 0) { ToComplete = Request; RequestQueue.Heapify(RequestSortPredicate); } } } if (ToComplete != nullptr) { CompleteInstallRequest(*ToComplete); } })
```

<a id="sym-1424541"></a>

## UE::IoStore::FOnDemandContentInstaller::CancelInstallRequest::__anond7d7dfa80802

Source/Runtime/Experimental/IoStore/OnDemand/Private/OnDemandContentInstaller.cpp, строка 563 · function

```
UE::IoStore::FOnDemandContentInstaller::CancelInstallRequest::__anond7d7dfa80802
```

Лямбда AST · строки 563–628

```
562 Захват лямбды — [this, InstallRequest]
564 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(FOnDemandContentInstaller::CancelIoStoreOnDemandInstallRequest)
566 Объявляет — FRequest* ToComplete = nullptr;
568 Если (InstallRequest->InstallerRequest == 0)
570   Завершает вызов без значения
573 Объявляет — FRequest* Request = reinterpret_cast<FRequest*>(InstallRequest->InstallerRequest);
574 Объявляет — FRequest::FInstall& Install = Request->AsInstall();
576 Если (Install.bHttpRequestsIssued)
578   Если (Request->TryCancel() == false)
580     Завершает вызов без значения
583   Ветка препроцессора — #if !UE_BUILD_SHIPPING
584     Если (FOnDemandContentInstallReplayRecorder* Recorder = FOnDemandContentInstallReplayRecorder::Get())
586       Вызывает Recorder->RecordCancel(InstallRequest->InstallerRequest)
590   Вызывает UE_LOGF(LogIoStoreOnDemand, Verbose, "Cancelling install request, ContentHandle=(%ls)", *LexToString(Install.Args.ContentHandle))
593   Объявляет — int32 NumCancelled = 0;
594   Вызывает TryCancelHttpRequestsForInstallRequest(Install, NumCancelled)
595   Вызывает UE_LOGF(LogIoStoreOnDemand, Verbose, "Cancelled %d HTTP request(s) due to install request cancellation", NumCancelled)
597 Иначе
599   Если (Request->TryCancel() == false)
601     Завершает вызов без значения
604   Ветка препроцессора — #if !UE_BUILD_SHIPPING
605     Если (FOnDemandContentInstallReplayRecorder* Recorder = FOnDemandContentInstallReplayRecorder::Get())
607       Вызывает Recorder->RecordCancel(InstallRequest->InstallerRequest)
611   Вызывает UE_LOGF(LogIoStoreOnDemand, Verbose, "Cancelling install request, ContentHandle=(%ls)", *LexToString(Install.Args.ContentHandle))
614   Объявляет — TUniqueLock Lock(Mutex);
616   Если (RequestQueue.Remove(Request) > 0)
618     Записывает в ToComplete значение Request
619     Вызывает RequestQueue.Heapify(RequestSortPredicate)
624 Если (ToComplete != nullptr)
626   Вызывает CompleteInstallRequest(*ToComplete)
```

<a id="sym-1424542"></a>

## UE::IoStore::FOnDemandContentInstaller::UpdateInstallRequestPriority

Source/Runtime/Experimental/IoStore/OnDemand/Private/OnDemandContentInstaller.cpp, строка 631 · function

```
void UE::IoStore::FOnDemandContentInstaller::UpdateInstallRequestPriority(FSharedInternalInstallRequest InstallRequest,const int32 NewPriority)
```

AST · строки 631–700

```
633 Вызывает InstallerPipe.Launch( TEXT("UpdateIoStoreOnDemandInstallRequestPriority"), [this, InstallRequest, NewPriority] { TRACE_CPUPROFILER_EVENT_SCOPE(FOnDemandContentInstaller::UpdateInstallRequestPriority); if (InstallRequest->InstallerRequest == 0) { return; } #if !UE_BUILD_SHIPPING if (FOnDemandContentInstallReplayRecorder* Recorder = FOnDemandContentInstallReplayRecorder::Get()) { Recorder->RecordUpdatePriority(InstallRequest->InstallerRequest, NewPriority); } #endif // !UE_BUILD_SHIPPING FRequest& Request = *reinterpret_cast<FRequest*>(InstallRequest->InstallerRequest); FRequest::FInstall& Install = Request.AsInstall(); UE_LOGF(LogIoStoreOnDemand, VeryVerbose, "Updating install request priority, SeqNo=%u, Priority=%d, NewPriority=%d, ContentHandle=(%ls)", Request.SeqNo, Request.Priority, NewPriority, *LexToString(Install.Args.ContentHandle)); if (Install.bHttpRequestsIssued) { // The request has definitely left the RequestQueue Request.Priority = NewPriority; for (FChunkHttpRequestHandle& PendingHttpRequest : Install.HttpRequestHandles) { const FOnDemandChunkInfoList& Container = Install.ResolvedChunks[PendingHttpRequest.ContainerIndex]; const FOnDemandChunkHash& ChunkHash = Container.Hash(PendingHttpRequest.EntryIndex); for (auto It = PendingChunkDownloads.CreateKeyIterator(ChunkHash); It; ++It) { FChunkDownloadRequest& ChunkDownload = It.Value(); if (ChunkDownload.bChunkCanceled) { continue; } // Use the maximum priority of all requests waiting on this chunk int32 MaxPriority = std::numeric_limits<int32>::min(); for (FChunkHttpRequestHandle& Handle : ChunkDownload.ChunkRequestHttpHandles) { const int32 RequestPriority = Handle.OwnerRequest->Priority; if (RequestPriority > MaxPriority) { MaxPriority = RequestPriority; } } ChunkDownload.HttpHandle.UpdatePriorty(MaxPriority); break; } } } else { // The request may or may not still be in the RequestQueue TUniqueLock Lock(Mutex); Request.Priority = NewPriority; RequestQueue.Heapify(RequestSortPredicate); } })
```

<a id="sym-1424543"></a>

## UE::IoStore::FOnDemandContentInstaller::UpdateInstallRequestPriority::__anond7d7dfa80902

Source/Runtime/Experimental/IoStore/OnDemand/Private/OnDemandContentInstaller.cpp, строка 636 · function

```
UE::IoStore::FOnDemandContentInstaller::UpdateInstallRequestPriority::__anond7d7dfa80902
```

Лямбда AST · строки 636–699

```
635 Захват лямбды — [this, InstallRequest, NewPriority]
637 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(FOnDemandContentInstaller::UpdateInstallRequestPriority)
639 Если (InstallRequest->InstallerRequest == 0)
641   Завершает вызов без значения
644 Ветка препроцессора — #if !UE_BUILD_SHIPPING
645   Если (FOnDemandContentInstallReplayRecorder* Recorder = FOnDemandContentInstallReplayRecorder::Get())
647     Вызывает Recorder->RecordUpdatePriority(InstallRequest->InstallerRequest, NewPriority)
651 Объявляет — FRequest& Request = *reinterpret_cast<FRequest*>(InstallRequest->InstallerRequest);
652 Объявляет — FRequest::FInstall& Install = Request.AsInstall();
654 Вызывает UE_LOGF(LogIoStoreOnDemand, VeryVerbose, "Updating install request priority, SeqNo=%u, Priority=%d, NewPriority=%d, ContentHandle=(%ls)", Request.SeqNo, Request.Priority, NewPriority, *LexToString(Install.Args.ContentHandle))
657 Если (Install.bHttpRequestsIssued)
661   Записывает в Request.Priority значение NewPriority
663   Перебор — for (FChunkHttpRequestHandle& PendingHttpRequest : Install.HttpRequestHandles)
665     Объявляет — const FOnDemandChunkInfoList& Container = Install.ResolvedChunks[PendingHttpRequest.ContainerIndex];
666     Объявляет — const FOnDemandChunkHash& ChunkHash = Container.Hash(PendingHttpRequest.EntryIndex);
668     Цикл — for (auto It = PendingChunkDownloads.CreateKeyIterator(ChunkHash); It; ++It)
670       Объявляет — FChunkDownloadRequest& ChunkDownload = It.Value();
671       Если (ChunkDownload.bChunkCanceled)
673         Переходит к следующей итерации — continue;
677       Объявляет — int32 MaxPriority = std::numeric_limits<int32>::min();
678       Перебор — for (FChunkHttpRequestHandle& Handle : ChunkDownload.ChunkRequestHttpHandles)
680         Объявляет — const int32 RequestPriority = Handle.OwnerRequest->Priority;
681         Если (RequestPriority > MaxPriority)
683           Записывает в MaxPriority значение RequestPriority
687       Вызывает ChunkDownload.HttpHandle.UpdatePriorty(MaxPriority)
688       Выходит из ближайшего цикла или switch — break;
692 Иначе
695   Объявляет — TUniqueLock Lock(Mutex);
696   Записывает в Request.Priority значение NewPriority
697   Вызывает RequestQueue.Heapify(RequestSortPredicate)
```

<a id="sym-1424544"></a>

## UE::IoStore::FOnDemandContentInstaller::ReportAnalytics

Source/Runtime/Experimental/IoStore/OnDemand/Private/OnDemandContentInstaller.cpp, строка 702 · function

```
void UE::IoStore::FOnDemandContentInstaller::ReportAnalytics(TArray<FAnalyticsEventAttribute> & OutAnalyticsArray) const
```

Передаёт управление FOnDemandContentInstallerStats::ReportAnalytics с аргументами OutAnalyticsArray. Сам вызов записан как отдельная инструкция.

AST · строки 702–705

```
704 Вызывает FOnDemandContentInstallerStats::ReportAnalytics(OutAnalyticsArray)
```

<a id="sym-1424545"></a>

## UE::IoStore::FOnDemandContentInstaller::CanExecuteRequest

Source/Runtime/Experimental/IoStore/OnDemand/Private/OnDemandContentInstaller.cpp, строка 707 · function

```
bool UE::IoStore::FOnDemandContentInstaller::CanExecuteRequest(FRequest & Request) const
```

AST · строки 707–717

```
710 Объявляет — bool bExecute = RunningRequests.IsEmpty() || ( Request.IsInstall() && (RunningRequests.Num() > 1 || RunningRequests[0]->IsInstall()) );
716 Возвращает bExecute
```

<a id="sym-1424546"></a>

## UE::IoStore::FOnDemandContentInstaller::TryExecuteNextRequest

Source/Runtime/Experimental/IoStore/OnDemand/Private/OnDemandContentInstaller.cpp, строка 719 · function

```
void UE::IoStore::FOnDemandContentInstaller::TryExecuteNextRequest()
```

AST · строки 719–762

```
721 Если (bShuttingDown.load(std::memory_order_relaxed))
723   Завершает вызов без значения
726 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(FOnDemandContentInstaller::TryExecuteNextRequest)
728 Объявляет — bool bRequestQueueIsEmpty = false;
729 Цикл с условием — while (bRequestQueueIsEmpty == false)
731   Объявляет — FRequest* NextRequest = nullptr;
733   Объявляет — TUniqueLock Lock(Mutex);
734   Записывает в bRequestQueueIsEmpty значение RequestQueue.IsEmpty()
735   Если (bRequestQueueIsEmpty == false)
737     Если (CanExecuteRequest(*RequestQueue.HeapTop()))
739       Вызывает RequestQueue.HeapPop(NextRequest, RequestSortPredicate, EAllowShrinking::No)
740       Вызывает RunningRequests.Add(NextRequest)
745   Если (NextRequest == nullptr)
747     Выходит из ближайшего цикла или switch — break;
750   Вызывает InstallerPipe.Launch( TEXT("OnDemandContentInstaller::ExecuteRequest"), [this, NextRequest] { ExecuteRequest(*NextRequest); }, UE::Tasks::ETaskPriority::BackgroundLow)
757   Если (NextRequest->IsInstall() == false)
759     Выходит из ближайшего цикла или switch — break;
```

<a id="sym-1424547"></a>

## UE::IoStore::FOnDemandContentInstaller::TryExecuteNextRequest::__anond7d7dfa80a02

Source/Runtime/Experimental/IoStore/OnDemand/Private/OnDemandContentInstaller.cpp, строка 752 · function

```
UE::IoStore::FOnDemandContentInstaller::TryExecuteNextRequest::__anond7d7dfa80a02
```

Лямбда AST · строки 752–752

```
752 Захват лямбды — [this, NextRequest]
752 Вызывает ExecuteRequest(*NextRequest)
```

<a id="sym-1424548"></a>

## UE::IoStore::FOnDemandContentInstaller::ExecuteRequest

Source/Runtime/Experimental/IoStore/OnDemand/Private/OnDemandContentInstaller.cpp, строка 764 · function

```
void UE::IoStore::FOnDemandContentInstaller::ExecuteRequest(FRequest & Request)
```

AST · строки 764–804

```
766 Операция — struct FVisitor { void operator()(FEmptyVariantState& Empty) { ensure(false); } void operator()(FRequest::FInstall&) { Installer.ExecuteInstallRequest(Request); } void operator()(FRequest::FPurge&) { Installer.ExecutePurgeRequest(Request); } void operator()(FRequest::FDefrag&) { Installer.ExecuteDefragRequest(Request); } void operator()(FRequest::FVerify&) { Installer.ExecuteVerifyRequest(Request); } void operator()(FRequest::FFlushLastAccess&) { Installer.ExectuteFlushLastAccessRequest(Request); } FOnDemandContentInstaller& Installer; FRequest& Request; }
802 Объявляет — FVisitor Visitor { .Installer = *this, .Request = Request };
803 Вызывает Visit(Visitor, Request.Variant)
```

<a id="sym-1424549"></a>

## UE::IoStore::FOnDemandContentInstaller::ExecuteRequest::FVisitor::operator ()

Source/Runtime/Experimental/IoStore/OnDemand/Private/OnDemandContentInstaller.cpp, строка 768 · function

```
void UE::IoStore::FOnDemandContentInstaller::ExecuteRequest::FVisitor::operator ()(FEmptyVariantState & Empty)
```

Передаёт управление ensure с аргументами false. Сам вызов записан как отдельная инструкция.

AST · строки 768–771

```
770 Вызывает ensure(false)
```

<a id="sym-1424550"></a>

## UE::IoStore::FOnDemandContentInstaller::ExecuteRequest::FVisitor::operator ()

Source/Runtime/Experimental/IoStore/OnDemand/Private/OnDemandContentInstaller.cpp, строка 773 · function

```
void UE::IoStore::FOnDemandContentInstaller::ExecuteRequest::FVisitor::operator ()(FRequest::FInstall &)
```

Передаёт управление Installer.ExecuteInstallRequest с аргументами Request. Сам вызов записан как отдельная инструкция.

AST · строки 773–776

```
775 Вызывает Installer.ExecuteInstallRequest(Request)
```

<a id="sym-1424551"></a>

## UE::IoStore::FOnDemandContentInstaller::ExecuteRequest::FVisitor::operator ()

Source/Runtime/Experimental/IoStore/OnDemand/Private/OnDemandContentInstaller.cpp, строка 778 · function

```
void UE::IoStore::FOnDemandContentInstaller::ExecuteRequest::FVisitor::operator ()(FRequest::FPurge &)
```

Передаёт управление Installer.ExecutePurgeRequest с аргументами Request. Сам вызов записан как отдельная инструкция.

AST · строки 778–781

```
780 Вызывает Installer.ExecutePurgeRequest(Request)
```

<a id="sym-1424552"></a>

## UE::IoStore::FOnDemandContentInstaller::ExecuteRequest::FVisitor::operator ()

Source/Runtime/Experimental/IoStore/OnDemand/Private/OnDemandContentInstaller.cpp, строка 783 · function

```
void UE::IoStore::FOnDemandContentInstaller::ExecuteRequest::FVisitor::operator ()(FRequest::FDefrag &)
```

Передаёт управление Installer.ExecuteDefragRequest с аргументами Request. Сам вызов записан как отдельная инструкция.

AST · строки 783–786

```
785 Вызывает Installer.ExecuteDefragRequest(Request)
```

<a id="sym-1424553"></a>

## UE::IoStore::FOnDemandContentInstaller::ExecuteRequest::FVisitor::operator ()

Source/Runtime/Experimental/IoStore/OnDemand/Private/OnDemandContentInstaller.cpp, строка 788 · function

```
void UE::IoStore::FOnDemandContentInstaller::ExecuteRequest::FVisitor::operator ()(FRequest::FVerify &)
```

Передаёт управление Installer.ExecuteVerifyRequest с аргументами Request. Сам вызов записан как отдельная инструкция.

AST · строки 788–791

```
790 Вызывает Installer.ExecuteVerifyRequest(Request)
```

<a id="sym-1424554"></a>

## UE::IoStore::FOnDemandContentInstaller::ExecuteRequest::FVisitor::operator ()

Source/Runtime/Experimental/IoStore/OnDemand/Private/OnDemandContentInstaller.cpp, строка 793 · function

```
void UE::IoStore::FOnDemandContentInstaller::ExecuteRequest::FVisitor::operator ()(FRequest::FFlushLastAccess &)
```

Передаёт управление Installer.ExectuteFlushLastAccessRequest с аргументами Request. Сам вызов записан как отдельная инструкция.

AST · строки 793–796

```
795 Вызывает Installer.ExectuteFlushLastAccessRequest(Request)
```

<a id="sym-1424555"></a>

## UE::IoStore::FOnDemandContentInstaller::PinCachedChunks

Source/Runtime/Experimental/IoStore/OnDemand/Private/OnDemandContentInstaller.cpp, строка 806 · function

```
void UE::IoStore::FOnDemandContentInstaller::PinCachedChunks(FOnDemandContentInstaller::FRequest::FInstall & InstallRequest,TFunctionRef<void (int32,int32,bool)> OnChunkFound) const
```

AST · строки 806–823

```
810 Объявляет — const TSharedPtr<FOnDemandInternalContentHandle>& ContentHandle = InstallRequest.Args.ContentHandle.Handle;
812 Перебор — for (int32 ContainerIndex = 0; FOnDemandChunkInfoList& ResolvedChunks : InstallRequest.ResolvedChunks)
814   Вызывает IoStore.InstallCache->PinCachedChunks(*InstallRequest.CacheHandle, *ContentHandle, ResolvedChunks, [OnChunkFound, ContainerIndex](int32 EntryIndex, bool bCached) { OnChunkFound(ContainerIndex, EntryIndex, bCached); } )
821   Операция — ContainerIndex++
```

<a id="sym-1424556"></a>

## UE::IoStore::FOnDemandContentInstaller::PinCachedChunks::__anond7d7dfa80b02

Source/Runtime/Experimental/IoStore/OnDemand/Private/OnDemandContentInstaller.cpp, строка 816 · function

```
UE::IoStore::FOnDemandContentInstaller::PinCachedChunks::__anond7d7dfa80b02(int32 EntryIndex, bool bCached)
```

Лямбда AST · строки 816–818

```
815 Захват лямбды — [OnChunkFound, ContainerIndex]
817 Вызывает OnChunkFound(ContainerIndex, EntryIndex, bCached)
```

<a id="sym-1424557"></a>

## UE::IoStore::FOnDemandContentInstaller::ProcessInstallRequest

Source/Runtime/Experimental/IoStore/OnDemand/Private/OnDemandContentInstaller.cpp, строка 825 · function

```
void UE::IoStore::FOnDemandContentInstaller::ProcessInstallRequest(FRequest & Request)
```

AST · строки 825–1032

```
827 Объявляет — using namespace UE::IoStore::Private;
829 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(FOnDemandContentInstaller::ProcessInstallRequest)
831 Объявляет — FRequest::FInstall& InstallRequest = Request.AsInstall();
832 Записывает в Request.Priority значение InstallRequest.Args.Priority
834 Вызывает UE_LOGF(LogIoStoreOnDemand, Verbose, "Processing install request, SeqNo=%u, Priority=%d, ContentHandle=(%ls)", Request.SeqNo, Request.Priority, *LexToString(InstallRequest.Args.ContentHandle))
837 Если (InstallRequest.Args.ContentHandle.IsValid() == false)
839   Записывает в Request.Result значение MakeError(UE::Core::ArgumentError(TEXT("ContentHandle"), TEXT("Invalid content handle")))
840   Возвращает CompleteInstallRequest(Request)
843 Объявляет — const TSharedPtr<FOnDemandInternalContentHandle>& ContentHandle = InstallRequest.Args.ContentHandle.Handle;
844 Если (ContentHandle->IoStore.IsValid() == false)
850   Записывает в ContentHandle->IoStore значение IoStore.AsWeak()
852   Ветка препроцессора — #if !UE_BUILD_SHIPPING
853     Если (FOnDemandContentInstallReplayRecorder* Recorder = FOnDemandContentInstallReplayRecorder::Get())
855       Объявляет — const FSharedString& DebugName = ContentHandle->DebugName;
856       Вызывает Recorder->RecordContentHandle(ContentHandle->HandleId(), FString::ConstructFromPtrSize(*DebugName, DebugName.Len()))
861 Ветка препроцессора — #if !UE_BUILD_SHIPPING
862   Если (FOnDemandContentInstallReplayRecorder* Recorder = FOnDemandContentInstallReplayRecorder::Get())
864     Объявляет — const FOnDemandInstallArgs& Args = InstallRequest.Args;
865     Вызывает Recorder->RecordInstall( InstallRequest.Request->InstallerRequest, ContentHandle->HandleId(), Args.MountId, Args.TagSets, Args.PackageIds, Args.Priority, Args.Options)
876 Объявляет — TSet<FSharedOnDemandContainer> ContainersForInstallation;
877 Объявляет — TSet<FPackageId> PackageIdsToInstall;
878 Если (FIoStatus Status = IoStore.GetContainersAndPackagesForInstall( InstallRequest.Args.MountId, InstallRequest.Args.TagSets, InstallRequest.Args.PackageIds, ContainersForInstallation, PackageIdsToInstall); !Status.IsOk())
885   Записывает в Request.Result значение MakeError(UE::Core::ArgumentError(TEXT("InstallArgs"), Status.ToString()))
886   Возвращает CompleteInstallRequest(Request)
889 Ветка препроцессора — #if !UE_BUILD_SHIPPING
890   Если (!UE::IoStore::CVars::IoStoreErrorOnRequest.IsEmpty())
892     Если (FCString::Stristr(*ContentHandle->DebugName, *UE::IoStore::CVars::IoStoreErrorOnRequest) != nullptr || FCString::Stristr(*InstallRequest.Args.DebugName, *UE::IoStore::CVars::IoStoreErrorOnRequest) != nullptr)
895       Записывает в Request.Result значение MakeError( UE::Core::ArgumentError( TEXT("InstallArgs"), FString::Printf(TEXT("Debug error requested on debug name %s"), *UE::IoStore::CVars::IoStoreErrorOnRequest)))
899       Возвращает CompleteInstallRequest(Request)
903   Если (!UE::IoStore::CVars::IoStoreDebugRequest.IsEmpty())
905     Если (FCString::Strstr(*ContentHandle->DebugName, *UE::IoStore::CVars::IoStoreDebugRequest) != nullptr || FCString::Strstr(*InstallRequest.Args.DebugName, *UE::IoStore::CVars::IoStoreDebugRequest) != nullptr)
908       Вызывает UE_LOGF(LogIoStoreOnDemand, Log, "Place breakpoint here to debug FOnDemandContentInstaller::ProcessInstallRequest for asset %ls", *ContentHandle->DebugName)
913 Если (Request.IsCancelled())
915   Возвращает CompleteInstallRequest(Request)
918 Объявляет — TSet<FIoChunkId> Missing;
919 Объявляет — const bool bIncludeSoftReferences = EnumHasAnyFlags(InstallRequest.Args.Options, EOnDemandInstallOptions::InstallSoftReferences);
920 Объявляет — const bool bIncludeOptionalBulkData = EnumHasAnyFlags(InstallRequest.Args.Options, EOnDemandInstallOptions::InstallOptionalBulkData);
921 Вызывает Private::ResolveChunksToInstall( IoStore.PackageStoreBackend, ContainersForInstallation, PackageIdsToInstall, bIncludeSoftReferences, bIncludeOptionalBulkData, InstallRequest.ResolvedChunks, Missing)
931 Если (Missing.IsEmpty() == false)
933   Объявляет — FIoDispatcher& IoDispatcher = FIoDispatcher::Get();
934   Объявляет — TArray<FIoChunkId> MissingChunkIds;
935   Объявляет — TUtf8StringBuilder<128> Filename;
936   Объявляет — TStringBuilder<128> Sb;
938   Перебор — for (const FIoChunkId& ChunkId : Missing)
940     Если (IoDispatcher.DoesChunkExist(ChunkId) == false)
942       Вызывает UE_CLOGF(MissingChunkIds.Num() == 0, LogIoStoreOnDemand, Warning, "Failed to resolve the following chunk(s) for content handle '%ls':", *LexToString(InstallRequest.Args.ContentHandle))
945       Вызывает Sb.Reset()
946       Вызывает Filename.Reset()
948       Операция — Sb << TEXT("PackageName='")
949       Вызывает TryConvertChunkIdToPackageName(ChunkId, Filename, Sb)
950       Операция — Sb << TEXT("' Filename='") << Filename << TEXT("'")
951       Операция — Sb << TEXT(" ChunkId='") << ChunkId << TEXT("' (") << LexToString(ChunkId.GetChunkType()) << TEXT(")")
952       Вызывает UE_LOGFMT(LogIoStoreOnDemand, Warning, "\t{Msg}", Sb)
953       Вызывает MissingChunkIds.Add(ChunkId)
957   Если (MissingChunkIds.IsEmpty() == false && !EnumHasAnyFlags(InstallRequest.Args.Options, EOnDemandInstallOptions::AllowMissingDependencies) && !IoStore::CVars::bAllowAllMissingDependencies)
959     Записывает в Request.Result значение MakeError(UE::IoStore::OnDemand::ChunkMissingError( UE::IoStore::OnDemand::FChunkMissingError { .MissingChunkIds = MoveTemp(MissingChunkIds), .DiscoveredChunksCount = InstallRequest.ResolvedChunks.Num() }))
965     Возвращает CompleteInstallRequest(Request)
969 Если (Request.IsCancelled())
971   Возвращает CompleteInstallRequest(Request)
974 Объявляет — bool bExecuteRequest = false;
976 Объявляет — TUniqueLock Lock(Mutex);
977 Если (CanExecuteRequest(Request))
979   Вызывает RunningRequests.Add(&Request)
980   Записывает в bExecuteRequest значение true
984 Если (bExecuteRequest)
987   Вызывает ExecuteInstallRequest(Request)
988   Завершает вызов без значения
991 Объявляет — uint64 TotalContentSize = 0;
992 Объявляет — uint64 TotalInstallSize = 0;
995 Вызывает PinCachedChunks( InstallRequest, [&InstallRequest, &TotalContentSize, &TotalInstallSize](const int32 ContainerIndex, const int32 EntryIndex, const bool bCached) { const uint32 DiskSize = InstallRequest.ResolvedChunks[ContainerIndex].DiskSize(EntryIndex); TotalContentSize += DiskSize; if (bCached) { return; } TotalInstallSize += DiskSize; } )
1011 Записывает в InstallRequest.Progress.TotalContentSize значение TotalContentSize
1012 Записывает в InstallRequest.Progress.TotalInstallSize значение TotalInstallSize
1013 Записывает в InstallRequest.Progress.CurrentInstallSize значение 0
1015 Если (TotalInstallSize == 0)
1017   Если (!IoStore.InstallCache->IsEagerDefragRequired(*InstallRequest.CacheHandle))
1019     Возвращает CompleteInstallRequest(Request)
1023 Если (Request.IsCancelled())
1025   Возвращает CompleteInstallRequest(Request)
1029 Объявляет — TUniqueLock Lock(Mutex);
1030 Вызывает RequestQueue.HeapPush(&Request, RequestSortPredicate)
```

<a id="sym-1424558"></a>

## UE::IoStore::FOnDemandContentInstaller::ProcessInstallRequest::__anond7d7dfa80c02

Source/Runtime/Experimental/IoStore/OnDemand/Private/OnDemandContentInstaller.cpp, строка 998 · function

```
UE::IoStore::FOnDemandContentInstaller::ProcessInstallRequest::__anond7d7dfa80c02(const int32 ContainerIndex, const int32 EntryIndex, const bool bCached)
```

Лямбда AST · строки 998–1008

```
997 Захват лямбды — [&InstallRequest, &TotalContentSize, &TotalInstallSize]
999 Объявляет — const uint32 DiskSize = InstallRequest.ResolvedChunks[ContainerIndex].DiskSize(EntryIndex);
1000 Обновляет TotalContentSize операцией += с DiskSize
1002 Если (bCached)
1004   Завершает вызов без значения
1007 Обновляет TotalInstallSize операцией += с DiskSize
```

<a id="sym-1424559"></a>

## UE::IoStore::FOnDemandContentInstaller::ExecuteInstallRequest

Source/Runtime/Experimental/IoStore/OnDemand/Private/OnDemandContentInstaller.cpp, строка 1034 · function

```
void UE::IoStore::FOnDemandContentInstaller::ExecuteInstallRequest(FRequest & Request)
```

AST · строки 1034–1171

```
1036 Вызывает check(Request.IsInstall())
1037 Вызывает check(RunningRequests.Contains(&Request))
1039 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(FOnDemandContentInstaller::ExecuteInstallRequest)
1041 Объявляет — FRequest::FInstall& InstallRequest = Request.AsInstall();
1042 Вызывает check(InstallRequest.HttpRequestHandles.IsEmpty())
1044 Вызывает UE_LOGF(LogIoStoreOnDemand, Verbose, "Executing install request, SeqNo=%u, Priority=%d, ContentHandle=(%ls)", Request.SeqNo, Request.Priority, *LexToString(InstallRequest.Args.ContentHandle))
1047 Если (Request.IsCancelled())
1049   Возвращает CompleteInstallRequest(Request)
1052 Объявляет — uint64 TotalContentSize = 0;
1053 Объявляет — uint64 TotalInstallSize = 0;
1055 Вызывает PinCachedChunks( InstallRequest, [&Request, &TotalContentSize, &TotalInstallSize](const int32 ContainerIndex, const int32 EntryIndex, const bool bCached) { FRequest::FInstall& InstallRequest = Request.AsInstall(); const uint32 DiskSize = InstallRequest.ResolvedChunks[ContainerIndex].DiskSize(EntryIndex); TotalContentSize += DiskSize; if (bCached) { return; } InstallRequest.HttpRequestHandles.Add(FChunkHttpRequestHandle { .OwnerRequest = &Request, .ContainerIndex = ContainerIndex, .EntryIndex = EntryIndex }); TotalInstallSize += DiskSize; } )
1078 Записывает в InstallRequest.Progress.TotalContentSize значение TotalContentSize
1079 Записывает в InstallRequest.Progress.TotalInstallSize значение TotalInstallSize
1080 Записывает в InstallRequest.Progress.CurrentInstallSize значение 0
1082 Если (InstallRequest.HttpRequestHandles.IsEmpty())
1084   Вызывает IoStore.InstallCache->EagerDefrag(*InstallRequest.CacheHandle)
1085   Возвращает CompleteInstallRequest(Request)
1088 Если (EnumHasAnyFlags(InstallRequest.Args.Options, EOnDemandInstallOptions::DoNotDownload))
1090   Записывает в Request.Result значение MakeError(UE::IoStore::OnDemand::DownloadRequired())
1091   Возвращает CompleteInstallRequest(Request)
1094 Если (Request.IsCancelled())
1096   Возвращает CompleteInstallRequest(Request)
1099 Вызывает NotifyInstallProgress(Request)
1101 Объявляет — FIoHttpBatch Batch = FHttpIoDispatcher::NewBatch();
1103 Объявляет — constexpr const int32 HttpRetryCount = 2;
1104 Перебор — for (FChunkHttpRequestHandle& HttpRequest : InstallRequest.HttpRequestHandles)
1106   Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(FOnDemandContentInstaller::IssueRequest)
1107   Объявляет — FOnDemandChunkInfoList& ChunkInfo = InstallRequest.ResolvedChunks[HttpRequest.ContainerIndex];
1108   Объявляет — const FIoChunkId& ChunkId = ChunkInfo.Id(HttpRequest.EntryIndex);
1109   Объявляет — const FOnDemandChunkHash& ChunkHash = ChunkInfo.Hash(HttpRequest.EntryIndex);
1110   Объявляет — const uint8 HttpCategory = 1;
1112   Объявляет — FChunkDownloadRequest* PendingChunkRequest = nullptr;
1113   Цикл — for (auto It = PendingChunkDownloads.CreateKeyIterator(ChunkHash); It; ++It)
1115     Объявляет — FChunkDownloadRequest& ChunkDownload = It.Value();
1116     Если (ChunkDownload.bChunkCanceled == false)
1118       Записывает в PendingChunkRequest значение &ChunkDownload
1119       Выходит из ближайшего цикла или switch — break;
1123   Если (PendingChunkRequest)
1125     Вызывает PendingChunkRequest->ChunkRequestHttpHandles.AddHead(&HttpRequest)
1127   Иначе
1129     Записывает в PendingChunkRequest значение &PendingChunkDownloads.Add(ChunkHash)
1130     Записывает в PendingChunkRequest->RequestId значение Request.SeqNo
1131     Вызывает PendingChunkRequest->ChunkRequestHttpHandles.AddHead(&HttpRequest)
1134     Объявляет — FIoHttpOptions HttpOptions = FIoHttpOptions(Request.Priority, HttpRetryCount, EIoHttpFlags::None);
1135     Вызывает HttpOptions.SetCategory(HttpCategory)
1136     Вызывает HttpOptions.SetRange(FIoHttpRange( ChunkInfo.PartitionOffset(HttpRequest.EntryIndex), ChunkInfo.PartitionOffset(HttpRequest.EntryIndex) + ChunkInfo.DiskSize(HttpRequest.EntryIndex)))
1139     Вызывает HttpOptions.SetMetadata(FIoHttpMetadata(ChunkId))
1141     Вызывает UE_LOGF(LogIoStoreOnDemand, VeryVerbose, "Created request for chunk: ChunkHash=%ls, RequestId=%u", *LexToString(ChunkHash), PendingChunkRequest->RequestId)
1144     Вызывает TRACE_COUNTER_INCREMENT(OnDemandContentInstaller_HttpRequestsIssued)
1145     Записывает в PendingChunkRequest->HttpHandle значение Batch.Get( ChunkInfo.HostGroupName(), ChunkInfo.RelativeUrl(), FIoHttpHeaders(), HttpOptions, ChunkInfo.PartitionHash(HttpRequest.EntryIndex), [this, ChunkHash, RequestId = PendingChunkRequest->RequestId](FIoHttpResponse&& HttpResponse) { InstallerPipe.Launch( TEXT("ProcessIoStoreOnDemandDownloadedChunk"), [this, ChunkHash, RequestId, HttpResponse = MoveTemp(HttpResponse)]() mutable { FIoBuffer Chunk = HttpResponse.GetBody(); ProcessDownloadedChunk(ChunkHash, RequestId, HttpResponse.GetErrorCode(), HttpResponse.GetStatusCode(), MoveTemp(Chunk)); }, UE::Tasks::ETaskPriority::BackgroundLow); })
1166 Вызывает Batch.Issue()
1168 Записывает в InstallRequest.bHttpRequestsIssued значение true
1170 Вызывает IoStore.InstallCache->EagerDefrag(*InstallRequest.CacheHandle)
```

<a id="sym-1424560"></a>

## UE::IoStore::FOnDemandContentInstaller::ExecuteInstallRequest::__anond7d7dfa80d02

Source/Runtime/Experimental/IoStore/OnDemand/Private/OnDemandContentInstaller.cpp, строка 1057 · function

```
UE::IoStore::FOnDemandContentInstaller::ExecuteInstallRequest::__anond7d7dfa80d02(const int32 ContainerIndex, const int32 EntryIndex, const bool bCached)
```

Лямбда AST · строки 1057–1074

```
1056 Захват лямбды — [&Request, &TotalContentSize, &TotalInstallSize]
1058 Объявляет — FRequest::FInstall& InstallRequest = Request.AsInstall();
1059 Объявляет — const uint32 DiskSize = InstallRequest.ResolvedChunks[ContainerIndex].DiskSize(EntryIndex);
1060 Обновляет TotalContentSize операцией += с DiskSize
1062 Если (bCached)
1064   Завершает вызов без значения
1067 Вызывает InstallRequest.HttpRequestHandles.Add(FChunkHttpRequestHandle { .OwnerRequest = &Request, .ContainerIndex = ContainerIndex, .EntryIndex = EntryIndex })
1073 Обновляет TotalInstallSize операцией += с DiskSize
```

<a id="sym-1424561"></a>

## UE::IoStore::FOnDemandContentInstaller::ExecuteInstallRequest::__anond7d7dfa80e02

Source/Runtime/Experimental/IoStore/OnDemand/Private/OnDemandContentInstaller.cpp, строка 1152 · function

```
UE::IoStore::FOnDemandContentInstaller::ExecuteInstallRequest::__anond7d7dfa80e02(FIoHttpResponse&& HttpResponse)
```

Лямбда AST · строки 1152–1161

```
1151 Захват лямбды — [this, ChunkHash, RequestId = PendingChunkRequest->RequestId]
1153 Вызывает InstallerPipe.Launch( TEXT("ProcessIoStoreOnDemandDownloadedChunk"), [this, ChunkHash, RequestId, HttpResponse = MoveTemp(HttpResponse)]() mutable { FIoBuffer Chunk = HttpResponse.GetBody(); ProcessDownloadedChunk(ChunkHash, RequestId, HttpResponse.GetErrorCode(), HttpResponse.GetStatusCode(), MoveTemp(Chunk)); }, UE::Tasks::ETaskPriority::BackgroundLow)
```

<a id="sym-1424562"></a>

## UE::IoStore::FOnDemandContentInstaller::ExecuteInstallRequest::__anond7d7dfa80e02::__anond7d7dfa80f02

Source/Runtime/Experimental/IoStore/OnDemand/Private/OnDemandContentInstaller.cpp, строка 1156 · function

```
UE::IoStore::FOnDemandContentInstaller::ExecuteInstallRequest::__anond7d7dfa80e02::__anond7d7dfa80f02()
```

Лямбда AST · строки 1156–1159

```
1155 Захват лямбды — [this, ChunkHash, RequestId, HttpResponse = MoveTemp(HttpResponse)]
1157 Объявляет — FIoBuffer Chunk = HttpResponse.GetBody();
1158 Вызывает ProcessDownloadedChunk(ChunkHash, RequestId, HttpResponse.GetErrorCode(), HttpResponse.GetStatusCode(), MoveTemp(Chunk))
```

<a id="sym-1424563"></a>

## UE::IoStore::FOnDemandContentInstaller::ExecutePurgeRequest

Source/Runtime/Experimental/IoStore/OnDemand/Private/OnDemandContentInstaller.cpp, строка 1173 · function

```
void UE::IoStore::FOnDemandContentInstaller::ExecutePurgeRequest(FRequest & Request)
```

AST · строки 1173–1192

```
1175 Вызывает check(Request.IsPurge())
1176 Вызывает check(RunningRequests.Num() == 1 && RunningRequests.Contains(&Request))
1178 Объявляет — FRequest::FPurge& PurgeRequest = Request.AsPurge();
1179 Объявляет — const bool bDefrag = EnumHasAnyFlags(PurgeRequest.Args.Options, EOnDemandPurgeOptions::Defrag);
1180 Объявляет — const uint64* BytesToPurge = PurgeRequest.Args.BytesToPurge.GetPtrOrNull();
1181 Объявляет — const EOnDemandInstallCasType CasType = PurgeRequest.Args.CasType;
1183 Вызывает UE_LOGF(LogIoStoreOnDemand, Log, "Executing purge request, CasType=%ls, BytesToPurge=%llu, Defrag='%ls'", LexToString(CasType), BytesToPurge != nullptr ? *BytesToPurge : -1, bDefrag ? TEXT("True") : TEXT("False"))
1186 Если (Request.IsCancelled() == false)
1188   Записывает в Request.Result значение IoStore.InstallCache->PurgeAllUnreferenced(CasType, bDefrag, BytesToPurge)
1191 Вызывает CompletePurgeRequest(Request)
```

<a id="sym-1424564"></a>

## UE::IoStore::FOnDemandContentInstaller::ExecuteDefragRequest

Source/Runtime/Experimental/IoStore/OnDemand/Private/OnDemandContentInstaller.cpp, строка 1194 · function

```
void UE::IoStore::FOnDemandContentInstaller::ExecuteDefragRequest(FRequest & Request)
```

AST · строки 1194–1212

```
1196 Вызывает check(Request.IsDefrag())
1197 Вызывает check(RunningRequests.Num() == 1 && RunningRequests.Contains(&Request))
1199 Объявляет — FRequest::FDefrag& DefragRequest = Request.AsDefrag();
1200 Объявляет — const uint64* BytesToFree = DefragRequest.Args.BytesToFree.GetPtrOrNull();
1201 Объявляет — const EOnDemandInstallCasType CasType = DefragRequest.Args.CasType;
1203 Вызывает UE_LOGF(LogIoStoreOnDemand, Log, "Executing defrag request, CasType=%ls, BytesToFree=%llu", LexToString(CasType), BytesToFree != nullptr ? *BytesToFree : -1)
1206 Если (Request.IsCancelled() == false)
1208   Записывает в Request.Result значение IoStore.InstallCache->DefragAll(CasType, BytesToFree)
1211 Вызывает CompleteDefragRequest(Request)
```

<a id="sym-1424565"></a>

## UE::IoStore::FOnDemandContentInstaller::ExecuteVerifyRequest

Source/Runtime/Experimental/IoStore/OnDemand/Private/OnDemandContentInstaller.cpp, строка 1214 · function

```
void UE::IoStore::FOnDemandContentInstaller::ExecuteVerifyRequest(FRequest & Request)
```

AST · строки 1214–1227

```
1216 Вызывает check(Request.IsVerify())
1217 Вызывает check(RunningRequests.Num() == 1 && RunningRequests.Contains(&Request))
1219 Вызывает UE_LOGF(LogIoStoreOnDemand, Log, "Executing verify cache request")
1221 Если (Request.IsCancelled() == false)
1223   Записывает в Request.Result значение IoStore.InstallCache->Verify()
1226 Вызывает CompleteVerifyRequest(Request)
```

<a id="sym-1424566"></a>

## UE::IoStore::FOnDemandContentInstaller::ExectuteFlushLastAccessRequest

Source/Runtime/Experimental/IoStore/OnDemand/Private/OnDemandContentInstaller.cpp, строка 1229 · function

```
void UE::IoStore::FOnDemandContentInstaller::ExectuteFlushLastAccessRequest(FRequest & Request)
```

AST · строки 1229–1276

```
1231 Вызывает check(Request.IsFlushLastAccess())
1232 Вызывает check(RunningRequests.Num() == 1 && RunningRequests.Contains(&Request))
1234 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(FOnDemandContentInstaller::ExectuteFlushLastAccessRequest)
1236 Объявляет — const FRequest::FFlushLastAccess& FlushLastAccessReqest = Request.AsFlushLastAccess();
1238 Вызывает UE_LOGF(LogIoStoreOnDemand, VeryVerbose, "Executing flush last access request")
1240 Если (Request.IsCancelled())
1242   Вызывает CompleteFlushLastAccessRequest(Request)
1243   Завершает вызов без значения
1246 Объявляет — TArray<FOnDemandChunkHash> TouchedChunks;
1247 Перебор — for (const TPair<FSharedOnDemandContainer, TBitArray<>>& Pair : FlushLastAccessReqest.Args.RemovedChunkEntryReferences)
1249   Объявляет — const FSharedOnDemandContainer& Container = Pair.Key;
1250   Объявляет — const TBitArray<>& RemovedRefs = Pair.Value;
1251   Вызывает check(RemovedRefs.Num() == Container->ChunkEntries.Num())
1253   Цикл — for (TBitArray<>::FConstIterator It(RemovedRefs); It; ++It)
1255     Если (It.GetValue())
1257       Вызывает TouchedChunks.Add(Container->ChunkEntries[It.GetIndex()].Hash)
1262 Объявляет — TStaticArray<bool, EOnDemandInstallCasType::Count> bLastAccessDirty(EInPlace::InPlace, false);
1263 Вызывает IoStore.InstallCache->UpdateLastAccess(TouchedChunks, bLastAccessDirty)
1264 Перебор — for (bool& bCasLastAccessDirty : bLastAccessDirty)
1266   Записывает в bCasLastAccessDirty значение bCasLastAccessDirty || FlushLastAccessReqest.Args.bForceLastAccessDirty
1269 Если (Algo::AnyOf(bLastAccessDirty))
1271   Вызывает UE_LOGF(LogIoStoreOnDemand, Log, "Flushing last access to journal")
1272   Записывает в Request.Result значение IoStore.InstallCache->FlushLastAccess(bLastAccessDirty)
1275 Вызывает CompleteFlushLastAccessRequest(Request)
```

<a id="sym-1424567"></a>

## UE::IoStore::FOnDemandContentInstaller::ProcessDownloadedChunk

Source/Runtime/Experimental/IoStore/OnDemand/Private/OnDemandContentInstaller.cpp, строка 1278 · function

```
void UE::IoStore::FOnDemandContentInstaller::ProcessDownloadedChunk(const FOnDemandChunkHash & ChunkHash,uint32 RequestId,EIoErrorCode InErrorCode,uint32 HttpStatusCode,FIoBuffer && Chunk)
```

AST · строки 1278–1426

```
1281 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(FOnDemandContentInstaller::ProcessDownloadedChunk)
1284 Объявляет — bool bFoundRequest = false;
1285 Объявляет — auto It = PendingChunkDownloads.CreateKeyIterator(ChunkHash);
1286 Цикл — for (; It; ++It)
1288   Объявляет — FChunkDownloadRequest& ChunkRequest = It.Value();
1289   Если (ChunkRequest.RequestId == RequestId)
1291     Записывает в bFoundRequest значение true
1292     Выходит из ближайшего цикла или switch — break;
1295 Вызывает check(bFoundRequest)
1296 Объявляет — FChunkDownloadRequest& ChunkRequest = It.Value();
1298 Объявляет — FResult Result = MakeValue();
1300 Объявляет — const bool bHttpCancelled = (InErrorCode == EIoErrorCode::Cancelled);
1301 Вызывает check(ChunkRequest.bChunkCanceled || !bHttpCancelled)
1303 Объявляет — const bool bHttpOk = HttpStatusCode > 199 && HttpStatusCode < 300 && Chunk.GetSize() > 0;
1304 Если (bHttpOk == false)
1306   Ветка препроцессора — #if COUNTERSTRACE_ENABLED
1307     Если (InErrorCode == EIoErrorCode::Cancelled)
1309       Вызывает TRACE_COUNTER_INCREMENT(OnDemandContentInstaller_HttpRequestsActuallyCanceled)
1311     Иначе
1313       Вызывает TRACE_COUNTER_INCREMENT(OnDemandContentInstaller_HttpRequestsFail)
1317   Записывает в Result значение MakeError(IoStore::OnDemand::HttpError(HttpStatusCode))
1319 Иначе
1319   Если (ChunkRequest.bChunkCanceled)
1321     Записывает в Result значение MakeError(Core::CancellationError())
1323   Иначе
1325     Объявляет — const FOnDemandChunkHash VerifyChunkHash = FOnDemandChunkHash::HashBuffer(Chunk.GetView());
1326     Если (ChunkHash == VerifyChunkHash)
1328       Вызывает TRACE_COUNTER_INCREMENT(OnDemandContentInstaller_HttpRequestsSuccess)
1331       Объявляет — EIoChunkType ChunkType = EIoChunkType::Invalid;
1333       Объявляет — const FChunkHttpRequestHandle& HttpRequest = *ChunkRequest.ChunkRequestHttpHandles.PeekHead();
1334       Объявляет — const FRequest& Request = *HttpRequest.OwnerRequest;
1335       Объявляет — const FRequest::FInstall& InstallRequest = Request.AsInstall();
1336       Объявляет — const FOnDemandChunkInfoList& Container = InstallRequest.ResolvedChunks[HttpRequest.ContainerIndex];
1337       Объявляет — const FIoChunkId& ChunkId = Container.Id(HttpRequest.EntryIndex);
1338       Записывает в ChunkType значение ChunkId.GetChunkType()
1341       Объявляет — using namespace UE::IoStore::OnDemand;
1343       Объявляет — FResult PutResult = IoStore.InstallCache->PutChunk(ChunkType, MoveTemp(Chunk), ChunkHash);
1344       Если (PutResult.HasError() && PutResult.GetError() != InstallerCacheFullError)
1346         Записывает в Result значение MoveTemp(PutResult)
1348       Иначе
1348         Если (PutResult.HasError() && PutResult.GetError() == InstallerCacheFullError)
1350           Объявляет — FInstallCachePurgeHandle PurgeHandle = IoStore.InstallCache->BeginPurge(ChunkType);
1351           Перебор — for (const TPair<FOnDemandChunkHash, FChunkDownloadRequest>& Kv : PendingChunkDownloads)
1353             Объявляет — const FChunkDownloadRequest& PendingChunkRequest = Kv.Value;
1354             Если (PendingChunkRequest.bChunkCanceled)
1356               Переходит к следующей итерации — continue;
1361             Объявляет — const FChunkHttpRequestHandle* ChunkHttpRequestHandle = PendingChunkRequest.ChunkRequestHttpHandles.PeekHead();
1362             Если (!ensure(ChunkHttpRequestHandle))
1364               Переходит к следующей итерации — continue;
1367             Объявляет — const FRequest& Request = *ChunkHttpRequestHandle->OwnerRequest;
1368             Объявляет — const FRequest::FInstall& InstallRequest = Request.AsInstall();
1369             Объявляет — const FOnDemandChunkInfoList& Container = InstallRequest.ResolvedChunks[ChunkHttpRequestHandle->ContainerIndex];
1370             Объявляет — const FIoChunkId& ChunkId = Container.Id(ChunkHttpRequestHandle->EntryIndex);
1371             Вызывает IoStore.InstallCache->AddToPurge(PurgeHandle, ChunkId.GetChunkType(), Container.DiskSize(ChunkHttpRequestHandle->EntryIndex))
1374           Записывает в Result значение IoStore.InstallCache->Purge(PurgeHandle)
1375           Если (Result.HasValue())
1377             Записывает в PutResult значение IoStore.InstallCache->PutChunk(ChunkType, MoveTemp(Chunk), ChunkHash)
1378             Если (PutResult.HasError())
1380               Если (PutResult.GetError() == InstallerCacheFullError)
1382                 Вызывает UE_LOGF(LogIoStoreOnDemand, Error, "Insuffucient cache space after purge, this should never happen. ChunkType: %ls", *LexToString(ChunkType))
1383                 Вызывает ensure(false)
1386               Записывает в Result значение MoveTemp(PutResult)
1391     Иначе
1393       Вызывает TRACE_COUNTER_INCREMENT(OnDemandContentInstaller_HttpRequestsFail)
1395       Записывает в Result значение MakeError(IoStore::OnDemand::ChunkHashError( IoStore::OnDemand::FChunkHashError { .ChunkId = FIoChunkId::InvalidChunkId, .ExpectedHash = LexToString(ChunkHash), .ActualHash = LexToString(VerifyChunkHash) }))
1405 Объявляет — static constexpr const TCHAR LogFmt[] = TEXT("ProcessDownloadedChunk: ChunkHash=%s, RequestId=%u, DownloadResult=%s");
1406 Если (ChunkRequest.bChunkCanceled)
1408   Вызывает UE_LOG(LogIoStoreOnDemand, Verbose, LogFmt, *LexToString(ChunkHash), ChunkRequest.RequestId, TEXT("Cancelled"))
1410 Иначе
1410   Если (Result.HasError())
1412     Вызывает UE_LOG(LogIoStoreOnDemand, Warning, LogFmt, *LexToString(ChunkHash), ChunkRequest.RequestId, *Result.GetError().GetErrorMessage(true).ToString())
1414   Иначе
1416     Вызывает UE_LOG(LogIoStoreOnDemand, VeryVerbose, LogFmt, *LexToString(ChunkHash), ChunkRequest.RequestId, TEXT("OK"))
1419 Цикл с условием — while (FChunkHttpRequestHandle* ChunkHttpRequestHandle = ChunkRequest.ChunkRequestHttpHandles.PopHead())
1421   Вызывает OnProcessDownloadedChunkNotifyRequest(*ChunkHttpRequestHandle, Result, ChunkRequest.bChunkCanceled)
1425 Вызывает It.RemoveCurrent()
```

<a id="sym-1424568"></a>

## UE::IoStore::FOnDemandContentInstaller::OnProcessDownloadedChunkNotifyRequest

Source/Runtime/Experimental/IoStore/OnDemand/Private/OnDemandContentInstaller.cpp, строка 1428 · function

```
void UE::IoStore::FOnDemandContentInstaller::OnProcessDownloadedChunkNotifyRequest(const FChunkHttpRequestHandle & HttpRequest,const FResult & ChunkDownloadResult,bool bChunkCancelled)
```

AST · строки 1428–1529

```
1431 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(FOnDemandContentInstaller::OnProcessDownloadedChunkNotifyRequest)
1433 Объявляет — FRequest& Request = *HttpRequest.OwnerRequest;
1434 Объявляет — FRequest::FInstall& InstallRequest = Request.AsInstall();
1435 Объявляет — FOnDemandChunkInfoList& Container = InstallRequest.ResolvedChunks[HttpRequest.ContainerIndex];
1436 Объявляет — const FOnDemandChunkEntry& ChunkEntry = Container.ChunkEntry(HttpRequest.EntryIndex);
1437 Объявляет — const FIoChunkId& ChunkId = Container.Id(HttpRequest.EntryIndex);
1439 Объявляет — bool bSetErrorOnRequest = false;
1440 Если (Request.IsOk())
1442   Если (!ensureMsgf(!bChunkCancelled, TEXT("Received cancelled http callback for active Request %s ! This should never happen."), *InstallRequest.Args.DebugName))
1444     Записывает в bSetErrorOnRequest значение true
1445     Записывает в Request.Result значение ChunkDownloadResult
1447   Иначе
1447     Если (const UnifiedError::FError* Error = ChunkDownloadResult.TryGetError())
1449       Записывает в bSetErrorOnRequest значение true
1452       Объявляет — const IoStore::OnDemand::FChunkHashError* ErrorContext = Error->GetErrorContext<IoStore::OnDemand::ChunkHashError>();
1454       Если (ErrorContext)
1458         Записывает в Request.Result значение MakeError(IoStore::OnDemand::ChunkHashError( IoStore::OnDemand::FChunkHashError { .ChunkId = ChunkId, .ExpectedHash = ErrorContext->ExpectedHash, .ActualHash = ErrorContext->ActualHash }))
1466       Иначе
1468         Записывает в Request.Result значение ChunkDownloadResult
1471     Иначе
1471       Если (CVars::bPinDownloadedChunksImmediately)
1474         Объявляет — FOnDemandContentHandle& ContentHandle = InstallRequest.Args.ContentHandle;
1475         Объявляет — FOnDemandChunkInfoList& ChunkInfoList = InstallRequest.ResolvedChunks[HttpRequest.ContainerIndex];
1478         Объявляет — TUniqueLock Lock(ChunkInfoList.SharedContainer->ReferencesMutex);
1479         Объявляет — const FSharedOnDemandContainer& C = ChunkInfoList.SharedContainer;
1480         Объявляет — FOnDemandChunkEntryReferences& References = C->FindOrAddChunkEntryReferences(*ContentHandle.Handle);
1481         Записывает в References.Indices[HttpRequest.EntryIndex] значение true
1486 Объявляет — static constexpr const TCHAR LogFmt[] = TEXT("Install progress %.2lf/%.2lf MiB, SeqNo=%u, Priority=%d, ContentHandle=(%s), ChunkId='%s', ChunkSize=%.2lf KiB, DownloadResult=%s");
1487 Если (bChunkCancelled)
1489   Вызывает UE_LOG(LogIoStoreOnDemand, VeryVerbose, LogFmt, double(InstallRequest.Progress.CurrentInstallSize) / 1024.0 / 1024.0, double(InstallRequest.Progress.TotalInstallSize) / 1024.0 / 1024.0, Request.SeqNo, Request.Priority, *LexToString(InstallRequest.Args.ContentHandle), *LexToString(ChunkId), double(ChunkEntry.GetDiskSize()) / 1024.0, TEXT("Cancelled"))
1494 Иначе
1494   Если (ChunkDownloadResult.HasError())
1496     Вызывает UE_LOG(LogIoStoreOnDemand, Warning, LogFmt, double(InstallRequest.Progress.CurrentInstallSize) / 1024.0 / 1024.0, double(InstallRequest.Progress.TotalInstallSize) / 1024.0 / 1024.0, Request.SeqNo, Request.Priority, *LexToString(InstallRequest.Args.ContentHandle), *LexToString(ChunkId), double(ChunkEntry.GetDiskSize()) / 1024.0, *ChunkDownloadResult.GetError().GetErrorMessage(true).ToString())
1501   Иначе
1503     Обновляет InstallRequest.Progress.CurrentInstallSize операцией += с ChunkEntry.GetDiskSize()
1505     Вызывает UE_LOG(LogIoStoreOnDemand, Verbose, LogFmt, double(InstallRequest.Progress.CurrentInstallSize) / 1024.0 / 1024.0, double(InstallRequest.Progress.TotalInstallSize) / 1024.0 / 1024.0, Request.SeqNo, Request.Priority, *LexToString(InstallRequest.Args.ContentHandle), *LexToString(ChunkId), double(ChunkEntry.GetDiskSize()) / 1024.0, TEXT("OK"))
1511 Вызывает IoStore.InstallCache->PostPutChunk(*InstallRequest.CacheHandle, ChunkId.GetChunkType())
1512 Объявляет — const bool bCompleted = ++InstallRequest.DownloadedChunkCount >= InstallRequest.HttpRequestHandles.Num();
1513 Если (bCompleted)
1515   Вызывает CompleteInstallRequest(Request)
1517 Иначе
1519   Вызывает NotifyInstallProgress(Request)
1522   Если (bSetErrorOnRequest)
1524     Объявляет — int32 NumCancelled = 0;
1525     Вызывает TryCancelHttpRequestsForInstallRequest(InstallRequest, NumCancelled)
1526     Вызывает UE_CLOGF(NumCancelled == 0, LogIoStoreOnDemand, Warning, "Cancelled %d HTTP request(s) due to install error", NumCancelled)
```

<a id="sym-1424569"></a>

## UE::IoStore::FOnDemandContentInstaller::TryCancelHttpRequestsForInstallRequest

Source/Runtime/Experimental/IoStore/OnDemand/Private/OnDemandContentInstaller.cpp, строка 1531 · function

```
void UE::IoStore::FOnDemandContentInstaller::TryCancelHttpRequestsForInstallRequest(FRequest::FInstall & InstallRequest,int32 & OutNumCancelled)
```

AST · строки 1531–1584

```
1533 Объявляет — int32 NumCancelled = 0;
1535 Если (CVars::bContentInstallerEnableHttpCancel == false)
1537   Записывает в OutNumCancelled значение NumCancelled
1538   Завершает вызов без значения
1541 Перебор — for (FChunkHttpRequestHandle& PendingHttpRequest : InstallRequest.HttpRequestHandles)
1543   Объявляет — const FOnDemandChunkInfoList& PendingContainer = InstallRequest.ResolvedChunks[PendingHttpRequest.ContainerIndex];
1544   Объявляет — const FOnDemandChunkHash& PendingChunkHash = PendingContainer.Hash(PendingHttpRequest.EntryIndex);
1546   Объявляет — FChunkDownloadRequest* ChunkDownload = nullptr;
1547   Цикл — for (auto It = PendingChunkDownloads.CreateKeyIterator(PendingChunkHash); It; ++It)
1549     Объявляет — FChunkDownloadRequest& FoundChunkDownload = It.Value();
1550     Если (FoundChunkDownload.bChunkCanceled == false)
1552       Записывает в ChunkDownload значение &FoundChunkDownload
1553       Выходит из ближайшего цикла или switch — break;
1557   Если (ChunkDownload)
1559     Объявляет — bool bCancelHttpRequest = true;
1560     Перебор — for (FChunkHttpRequestHandle& Handle : ChunkDownload->ChunkRequestHttpHandles)
1562       Если (Handle.OwnerRequest->IsOk())
1564         Записывает в bCancelHttpRequest значение false
1565         Выходит из ближайшего цикла или switch — break;
1569     Если (bCancelHttpRequest)
1571       Вызывает ChunkDownload->HttpHandle.Cancel()
1572       Записывает в ChunkDownload->bChunkCanceled значение true
1573       Операция — ++NumCancelled
1574       Вызывает UE_LOGF(LogIoStoreOnDemand, Verbose, "Cancelled chunk download: hash - %ls, Id - %u", *LexToString(PendingChunkHash), ChunkDownload->RequestId)
1581 Вызывает TRACE_COUNTER_ADD(OnDemandContentInstaller_HttpRequestsTryCanceled, NumCancelled)
1583 Записывает в OutNumCancelled значение NumCancelled
```

<a id="sym-1424570"></a>

## UE::IoStore::FOnDemandContentInstaller::NotifyInstallProgress

Source/Runtime/Experimental/IoStore/OnDemand/Private/OnDemandContentInstaller.cpp, строка 1586 · function

```
void UE::IoStore::FOnDemandContentInstaller::NotifyInstallProgress(FRequest & Request)
```

AST · строки 1586–1622

```
1588 Вызывает ensure(Request.IsInstall())
1590 Объявляет — FRequest::FInstall& InstallRequest = Request.AsInstall();
1592 Если (!InstallRequest.OnProgress)
1594   Завершает вызов без значения
1597 Объявляет — const uint64 Cycles = FPlatformTime::Cycles64();
1598 Объявляет — const double SecondsSinceLastProgress = FPlatformTime::ToSeconds64(Cycles - InstallRequest.LastProgressCycles);
1599 Если (InstallRequest.bNotifyingProgressOnGameThread.load(std::memory_order_seq_cst) || SecondsSinceLastProgress < .25)
1601   Завершает вызов без значения
1603 Записывает в InstallRequest.LastProgressCycles значение Cycles
1606 Объявляет — FOnDemandInstallProgress Progress = InstallRequest.Progress;
1607 Если (EnumHasAnyFlags(InstallRequest.Args.Options, EOnDemandInstallOptions::CallbackOnGameThread))
1609   Записывает в InstallRequest.bNotifyingProgressOnGameThread значение true
1610   Вызывает ExecuteOnGameThread( UE_SOURCE_LOCATION, [&InstallRequest, Progress]() { InstallRequest.OnProgress(InstallRequest.Progress); InstallRequest.bNotifyingProgressOnGameThread = false; })
1618 Иначе
1620   Вызывает InstallRequest.OnProgress(Progress)
```

<a id="sym-1424571"></a>

## UE::IoStore::FOnDemandContentInstaller::NotifyInstallProgress::__anond7d7dfa81002

Source/Runtime/Experimental/IoStore/OnDemand/Private/OnDemandContentInstaller.cpp, строка 1613 · function

```
UE::IoStore::FOnDemandContentInstaller::NotifyInstallProgress::__anond7d7dfa81002()
```

Лямбда AST · строки 1613–1616

```
1612 Захват лямбды — [&InstallRequest, Progress]
1614 Вызывает InstallRequest.OnProgress(InstallRequest.Progress)
1615 Записывает в InstallRequest.bNotifyingProgressOnGameThread значение false
```

<a id="sym-1424572"></a>

## UE::IoStore::FOnDemandContentInstaller::DestroyRequest

Source/Runtime/Experimental/IoStore/OnDemand/Private/OnDemandContentInstaller.cpp, строка 1624 · function

```
void UE::IoStore::FOnDemandContentInstaller::DestroyRequest(FRequest & Request)
```

AST · строки 1624–1631

```
1627 Вызывает Request.~FRequest()
1629 Объявляет — TUniqueLock Lock(Mutex);
1630 Вызывает RequestAllocator.Free(&Request)
```

<a id="sym-1424573"></a>

## UE::IoStore::FOnDemandContentInstaller::CompleteInstallRequest

Source/Runtime/Experimental/IoStore/OnDemand/Private/OnDemandContentInstaller.cpp, строка 1633 · function

```
void UE::IoStore::FOnDemandContentInstaller::CompleteInstallRequest(FRequest & Request)
```

AST · строки 1633–1770

```
1635 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(FOnDemandContentInstaller::CompleteInstallRequest)
1637 Объявляет — FRequest::FInstall& InstallRequest = Request.AsInstall();
1642 Если (Request.IsOk())
1644   Записывает в Request.Result значение IoStore.InstallCache->ConditionallyFlushInstall(*InstallRequest.CacheHandle)
1647 Ветка препроцессора — #if !UE_BUILD_SHIPPING
1648   Объявляет — TArray<FString> DebugInfo;
1651 Объявляет — const uint64 ResolvedChunkCount = Algo::TransformAccumulate( InstallRequest.ResolvedChunks, [](const FOnDemandChunkInfoList& ContainerChunks) { return ContainerChunks.Indices.Num(); }, uint64(0) );
1661 Если (Request.IsOk() && ResolvedChunkCount > 0)
1663   Объявляет — FOnDemandContentHandle& ContentHandle = InstallRequest.Args.ContentHandle;
1665   Перебор — for (const FOnDemandChunkInfoList& ResolvedChunks : InstallRequest.ResolvedChunks)
1667     Ветка препроцессора — #if !UE_BUILD_SHIPPING
1668       Объявляет — const FSharedOnDemandContainer& Container = ResolvedChunks.SharedContainer;
1669       Вызывает IoStore.InstallCache->PinChunks(*InstallRequest.CacheHandle, *ContentHandle.Handle, ResolvedChunks, [&DebugInfo, &Container](int32 EntryIndex) { if (UE_LOG_ACTIVE(LogIoStoreOnDemand, Verbose)) { DebugInfo.Add(FString::Printf(TEXT("ID:%s, Size:%d"), *LexToString(Container->ChunkEntries[EntryIndex].Hash), Container->ChunkEntries[EntryIndex].GetDiskSize())); } } )
1678       Ветка препроцессора — #else
1679         Вызывает IoStore.InstallCache->PinChunks(*InstallRequest.CacheHandle, *ContentHandle.Handle, ResolvedChunks, [](int32){})
1683   Вызывает IoStore.PackageStoreBackend->NeedsUpdate(EOnDemandPackageStoreUpdateMode::ReferencedPackages)
1686 Объявляет — const bool bCancelled = Request.IsCancelled();
1687 Объявляет — const uint64 DurationCycles = FPlatformTime::Cycles64() - Request.StartTimeCycles;
1688 Объявляет — const double DurationInSeconds = FPlatformTime::ToSeconds64(DurationCycles);
1689 Объявляет — const double CacheHitRatio = InstallRequest.Progress.TotalContentSize > 0 ? double(InstallRequest.Progress.TotalContentSize - InstallRequest.Progress.TotalInstallSize) / double(InstallRequest.Progress.TotalContentSize) : 1.0;
1693 Ветка препроцессора — #if !UE_BUILD_SHIPPING
1694   Объявляет — FString DebugInfoString = FString::Join(DebugInfo, TEXT(","));
1695   Вызывает UE_LOGF(LogIoStoreOnDemand, Verbose, "ContentHandle=(%ls), ResolvedChunks(%ls)", *LexToString(InstallRequest.Args.ContentHandle), *DebugInfoString)
1697 Вызывает UE_LOGF(LogIoStoreOnDemand, Verbose, "Install request completed, Result='%ls', SeqNo=%u, Priority=%d, ContentHandle=(%ls), ContentSize=%.2lf MiB, InstallSize=%.2lf MiB, CacheHitRatio=%d%%, Duration=%dms", *Request.GetErrorString(), Request.SeqNo, Request.Priority, *LexToString(InstallRequest.Args.ContentHandle), double(InstallRequest.Progress.TotalContentSize) / 1024.0 / 1024.0, double(InstallRequest.Progress.TotalInstallSize) / 1024.0 / 1024.0, int32(CacheHitRatio * 100), Private::SecondsToMillicseconds(DurationInSeconds))
1701 Вызывает FOnDemandContentInstallerStats::OnRequestCompleted( Request.Result, ResolvedChunkCount, InstallRequest.Progress.TotalContentSize, static_cast<uint64>(InstallRequest.HttpRequestHandles.Num()), InstallRequest.Progress.CurrentInstallSize, CacheHitRatio, DurationCycles)
1710 Объявляет — FOnDemandInstallResult InstallResult;
1711 Записывает в InstallResult.Progress значение InstallRequest.Progress
1712 Записывает в InstallResult.DurationInSeconds значение DurationInSeconds
1713 Записывает в InstallResult.Error значение Request.ConsumeError()
1715 Ветка препроцессора — #if !UE_BUILD_SHIPPING
1716   Если (FOnDemandContentInstallReplayRecorder* Recorder = FOnDemandContentInstallReplayRecorder::Get())
1718     Вызывает Recorder->RecordInstallDestroyed(InstallRequest.Request->InstallerRequest)
1723 Объявляет — TUniqueLock Lock(Mutex);
1725 Записывает в InstallRequest.Request->InstallerRequest значение 0
1726 Вызывает RunningRequests.RemoveSingleSwap(&Request)
1729 Вызывает TryExecuteNextRequest()
1731 Объявляет — const FOnDemandInstallRequest::EStatus FinalRequestStatus = bCancelled ? FOnDemandInstallRequest::EStatus::Cancelled : InstallResult.Error.IsSet() ? FOnDemandInstallRequest::EStatus::Error : FOnDemandInstallRequest::Ok;
1737 Если (!InstallRequest.OnCompleted)
1739   Вызывает InstallRequest.Request->Status.store(FinalRequestStatus)
1740   Вызывает DestroyRequest(Request)
1741   Завершает вызов без значения
1745 Вызывает InstallRequest.Request->Status.store(FOnDemandInstallRequest::PendingCallbacks)
1747 Объявляет — const bool bCallbackOnGameThread = EnumHasAnyFlags(InstallRequest.Args.Options, EOnDemandInstallOptions::CallbackOnGameThread);
1748 Если (bCallbackOnGameThread)
1750   Вызывает ExecuteOnGameThread( UE_SOURCE_LOCATION, [this, &Request, InstallResult = MoveTemp(InstallResult), FinalRequestStatus]() mutable { FRequest::FInstall& InstallRequest = Request.AsInstall(); FOnDemandInstallCompleted OnCompleted = MoveTemp(InstallRequest.OnCompleted); ensure(InstallRequest.bNotifyingProgressOnGameThread == false); OnCompleted(MoveTemp(InstallResult)); InstallRequest.Request->Status.store(FinalRequestStatus); DestroyRequest(Request); })
1763 Иначе
1765   Объявляет — FOnDemandInstallCompleted OnCompleted = MoveTemp(InstallRequest.OnCompleted);
1766   Вызывает OnCompleted(MoveTemp(InstallResult))
1767   Вызывает InstallRequest.Request->Status.store(FinalRequestStatus)
1768   Вызывает DestroyRequest(Request)
```

<a id="sym-1424574"></a>

## UE::IoStore::FOnDemandContentInstaller::CompleteInstallRequest::__anond7d7dfa81102

Source/Runtime/Experimental/IoStore/OnDemand/Private/OnDemandContentInstaller.cpp, строка 1654 · function

```
UE::IoStore::FOnDemandContentInstaller::CompleteInstallRequest::__anond7d7dfa81102(const FOnDemandChunkInfoList& ContainerChunks)
```

Лямбда AST · строки 1654–1656

```
1653 Захват лямбды — []
1655 Возвращает ContainerChunks.Indices.Num()
```

<a id="sym-1424575"></a>

## UE::IoStore::FOnDemandContentInstaller::CompleteInstallRequest::__anond7d7dfa81202

Source/Runtime/Experimental/IoStore/OnDemand/Private/OnDemandContentInstaller.cpp, строка 1671 · function

```
UE::IoStore::FOnDemandContentInstaller::CompleteInstallRequest::__anond7d7dfa81202(int32 EntryIndex)
```

Лямбда AST · строки 1671–1676

```
1670 Захват лямбды — [&DebugInfo, &Container]
1672 Если (UE_LOG_ACTIVE(LogIoStoreOnDemand, Verbose))
1674   Вызывает DebugInfo.Add(FString::Printf(TEXT("ID:%s, Size:%d"), *LexToString(Container->ChunkEntries[EntryIndex].Hash), Container->ChunkEntries[EntryIndex].GetDiskSize()))
```

<a id="sym-1424576"></a>

## UE::IoStore::FOnDemandContentInstaller::CompleteInstallRequest::__anond7d7dfa81302

Source/Runtime/Experimental/IoStore/OnDemand/Private/OnDemandContentInstaller.cpp, строка 1753 · function

```
UE::IoStore::FOnDemandContentInstaller::CompleteInstallRequest::__anond7d7dfa81302()
```

Лямбда AST · строки 1753–1761

```
1752 Захват лямбды — [this, &Request, InstallResult = MoveTemp(InstallResult), FinalRequestStatus]
1754 Объявляет — FRequest::FInstall& InstallRequest = Request.AsInstall();
1755 Объявляет — FOnDemandInstallCompleted OnCompleted = MoveTemp(InstallRequest.OnCompleted);
1757 Вызывает ensure(InstallRequest.bNotifyingProgressOnGameThread == false)
1758 Вызывает OnCompleted(MoveTemp(InstallResult))
1759 Вызывает InstallRequest.Request->Status.store(FinalRequestStatus)
1760 Вызывает DestroyRequest(Request)
```

<a id="sym-1424577"></a>

## UE::IoStore::FOnDemandContentInstaller::CompletePurgeRequest

Source/Runtime/Experimental/IoStore/OnDemand/Private/OnDemandContentInstaller.cpp, строка 1772 · function

```
void UE::IoStore::FOnDemandContentInstaller::CompletePurgeRequest(FRequest & Request)
```

AST · строки 1772–1813

```
1774 Вызывает check(RunningRequests.Num() == 1 && RunningRequests.Contains(&Request))
1776 Объявляет — const double DurationInSeconds = FPlatformTime::ToSeconds64(FPlatformTime::Cycles64() - Request.StartTimeCycles);
1778 Вызывает UE_LOGF(LogIoStoreOnDemand, Log, "Purge request completed, Result='%ls', Duration=%d ms", *Request.GetErrorString(), Private::SecondsToMillicseconds(DurationInSeconds))
1781 Объявляет — FOnDemandPurgeResult PurgeResult;
1782 Записывает в PurgeResult.DurationInSeconds значение DurationInSeconds
1783 Записывает в PurgeResult.Error значение Request.ConsumeError()
1785 Объявляет — const bool bCallbackOnGameThread = EnumHasAnyFlags(Request.AsPurge().Args.Options, EOnDemandPurgeOptions::CallbackOnGameThread);
1786 Объявляет — FOnDemandPurgeCompleted OnCompleted = MoveTemp(Request.AsPurge().OnCompleted);
1788 Объявляет — TUniqueLock Lock(Mutex);
1789 Вызывает RunningRequests.RemoveSingleSwap(&Request)
1791 Вызывает DestroyRequest(Request)
1793 Вызывает TryExecuteNextRequest()
1795 Если (!OnCompleted)
1797   Завершает вызов без значения
1800 Если (bCallbackOnGameThread)
1802   Вызывает ExecuteOnGameThread( UE_SOURCE_LOCATION, [OnCompleted = MoveTemp(OnCompleted), PurgeResult = MoveTemp(PurgeResult)]() mutable { OnCompleted(MoveTemp(PurgeResult)); })
1809 Иначе
1811   Вызывает OnCompleted(MoveTemp(PurgeResult))
```

<a id="sym-1424578"></a>

## UE::IoStore::FOnDemandContentInstaller::CompletePurgeRequest::__anond7d7dfa81402

Source/Runtime/Experimental/IoStore/OnDemand/Private/OnDemandContentInstaller.cpp, строка 1805 · function

```
UE::IoStore::FOnDemandContentInstaller::CompletePurgeRequest::__anond7d7dfa81402()
```

Лямбда AST · строки 1805–1807

```
1804 Захват лямбды — [OnCompleted = MoveTemp(OnCompleted), PurgeResult = MoveTemp(PurgeResult)]
1806 Вызывает OnCompleted(MoveTemp(PurgeResult))
```

<a id="sym-1424579"></a>

## UE::IoStore::FOnDemandContentInstaller::CompleteDefragRequest

Source/Runtime/Experimental/IoStore/OnDemand/Private/OnDemandContentInstaller.cpp, строка 1815 · function

```
void UE::IoStore::FOnDemandContentInstaller::CompleteDefragRequest(FRequest & Request)
```

AST · строки 1815–1856

```
1817 Вызывает check(RunningRequests.Num() == 1 && RunningRequests.Contains(&Request))
1819 Объявляет — const double DurationInSeconds = FPlatformTime::ToSeconds64(FPlatformTime::Cycles64() - Request.StartTimeCycles);
1821 Вызывает UE_LOGF(LogIoStoreOnDemand, Log, "Defrag request completed, Result='%ls', Duration=%d ms", *Request.GetErrorString(), Private::SecondsToMillicseconds(DurationInSeconds))
1824 Объявляет — FOnDemandDefragResult DefragResult;
1825 Записывает в DefragResult.DurationInSeconds значение DurationInSeconds
1826 Записывает в DefragResult.Error значение Request.ConsumeError()
1828 Объявляет — const bool bCallbackOnGameThread = EnumHasAnyFlags(Request.AsDefrag().Args.Options, EOnDemandDefragOptions::CallbackOnGameThread);
1829 Объявляет — FOnDemandDefragCompleted OnCompleted = MoveTemp(Request.AsDefrag().OnCompleted);
1831 Объявляет — TUniqueLock Lock(Mutex);
1832 Вызывает RunningRequests.RemoveSingleSwap(&Request)
1834 Вызывает DestroyRequest(Request)
1836 Вызывает TryExecuteNextRequest()
1838 Если (!OnCompleted)
1840   Завершает вызов без значения
1843 Если (bCallbackOnGameThread)
1845   Вызывает ExecuteOnGameThread( UE_SOURCE_LOCATION, [OnCompleted = MoveTemp(OnCompleted), DefragResult = MoveTemp(DefragResult)]() mutable { OnCompleted(MoveTemp(DefragResult)); })
1852 Иначе
1854   Вызывает OnCompleted(MoveTemp(DefragResult))
```

<a id="sym-1424580"></a>

## UE::IoStore::FOnDemandContentInstaller::CompleteDefragRequest::__anond7d7dfa81502

Source/Runtime/Experimental/IoStore/OnDemand/Private/OnDemandContentInstaller.cpp, строка 1848 · function

```
UE::IoStore::FOnDemandContentInstaller::CompleteDefragRequest::__anond7d7dfa81502()
```

Лямбда AST · строки 1848–1850

```
1847 Захват лямбды — [OnCompleted = MoveTemp(OnCompleted), DefragResult = MoveTemp(DefragResult)]
1849 Вызывает OnCompleted(MoveTemp(DefragResult))
```

<a id="sym-1424581"></a>

## UE::IoStore::FOnDemandContentInstaller::CompleteVerifyRequest

Source/Runtime/Experimental/IoStore/OnDemand/Private/OnDemandContentInstaller.cpp, строка 1858 · function

```
void UE::IoStore::FOnDemandContentInstaller::CompleteVerifyRequest(FRequest & Request)
```

AST · строки 1858–1884

```
1860 Объявляет — const double DurationInSeconds = FPlatformTime::ToSeconds64(FPlatformTime::Cycles64() - Request.StartTimeCycles);
1862 Вызывает UE_LOGF(LogIoStoreOnDemand, Log, "Verify request completed, Result='%ls', Duration=%d ms", *Request.GetErrorString(), Private::SecondsToMillicseconds(DurationInSeconds))
1865 Объявляет — FOnDemandVerifyCacheResult VerifyResult;
1866 Записывает в VerifyResult.DurationInSeconds значение DurationInSeconds
1867 Записывает в VerifyResult.Error значение Request.ConsumeError()
1869 Объявляет — FOnDemandVerifyCacheCompleted OnCompleted = MoveTemp(Request.AsVerify().OnCompleted);
1871 Объявляет — TUniqueLock Lock(Mutex);
1872 Вызывает RunningRequests.RemoveSingleSwap(&Request)
1874 Вызывает DestroyRequest(Request)
1876 Вызывает TryExecuteNextRequest()
1878 Если (!OnCompleted)
1880   Завершает вызов без значения
1883 Вызывает OnCompleted(MoveTemp(VerifyResult))
```

<a id="sym-1424582"></a>

## UE::IoStore::FOnDemandContentInstaller::CompleteFlushLastAccessRequest

Source/Runtime/Experimental/IoStore/OnDemand/Private/OnDemandContentInstaller.cpp, строка 1886 · function

```
void UE::IoStore::FOnDemandContentInstaller::CompleteFlushLastAccessRequest(FRequest & Request)
```

AST · строки 1886–1919

```
1888 Объявляет — const double DurationInSeconds = FPlatformTime::ToSeconds64(FPlatformTime::Cycles64() - Request.StartTimeCycles);
1890 Объявляет — static constexpr const TCHAR FmtStr[] = TEXT("Flush last access request completed, Result='%s', Duration=%d ms");
1891 Если (Request.Result.HasError())
1893   Вызывает UE_LOG(LogIoStoreOnDemand, Error, FmtStr, *Request.GetErrorString(), Private::SecondsToMillicseconds(DurationInSeconds))
1895 Иначе
1897   Вызывает UE_LOG(LogIoStoreOnDemand, VeryVerbose, FmtStr, *Request.GetErrorString(), Private::SecondsToMillicseconds(DurationInSeconds))
1900 Объявляет — FOnDemandFlushLastAccessResult FlushResult;
1901 Записывает в FlushResult.DurationInSeconds значение DurationInSeconds
1902 Записывает в FlushResult.Error значение Request.ConsumeError()
1904 Объявляет — FOnDemandFlushLastAccessCompleted OnCompleted = MoveTemp(Request.AsFlushLastAccess().OnCompleted);
1906 Объявляет — TUniqueLock Lock(Mutex);
1907 Вызывает RunningRequests.RemoveSingleSwap(&Request)
1909 Вызывает DestroyRequest(Request)
1911 Вызывает TryExecuteNextRequest()
1913 Если (!OnCompleted)
1915   Завершает вызов без значения
1918 Вызывает OnCompleted(MoveTemp(FlushResult))
```

<a id="sym-1424583"></a>

## UE::IoStore::FOnDemandContentInstaller::Shutdown

Source/Runtime/Experimental/IoStore/OnDemand/Private/OnDemandContentInstaller.cpp, строка 1921 · function

```
void UE::IoStore::FOnDemandContentInstaller::Shutdown()
```

AST · строки 1921–2014

```
1923 Записывает в bShuttingDown значение true
1924 Объявляет — const double WaitTimeoutSeconds = 5.0;
1925 Объявляет — const uint64 StartTimeCycles = FPlatformTime::Cycles64();
1929 Объявляет — TUniqueLock Lock(Mutex);
1930 Перебор — for (FRequest* Request : RunningRequests)
1932   Вызывает Request->TryCancel()
1937 Вызывает InstallerPipe.Launch(TEXT("OnDemandContentInstallerShutdown"), [this] { TUniqueLock Lock(Mutex); for (FRequest* Request : RunningRequests) { if (Request->IsInstall() == false) { continue; } FRequest::FInstall& Install = Request->AsInstall(); if (Install.bHttpRequestsIssued) { int32 NumCancelled = 0; TryCancelHttpRequestsForInstallRequest(Install, NumCancelled); UE_LOGF(LogIoStoreOnDemand, Verbose, "Cancelled %d HTTP request(s) due to install request cancellation", NumCancelled); } } } )
1961 Цикл — for (;;)
1963   Объявляет — double WaitTimeSeconds = FPlatformTime::ToSeconds64(FPlatformTime::Cycles64() - StartTimeCycles);
1964   Если (WaitTimeSeconds > WaitTimeoutSeconds)
1966     Вызывает UE_LOGF(LogIoStoreOnDemand, Warning, "Content installer shutdown cancelled after %.2lf", WaitTimeSeconds)
1967     Выходит из ближайшего цикла или switch — break;
1970   Вызывает InstallerPipe.WaitUntilEmpty(FTimespan::FromSeconds(1.0))
1972   Объявляет — TUniqueLock Lock(Mutex);
1973   Если (RunningRequests.IsEmpty())
1975     Вызывает UE_LOGF(LogIoStoreOnDemand, Display, "Content installer shutdown flushed requests after %.2lf", WaitTimeSeconds)
1976     Выходит из ближайшего цикла или switch — break;
1982 Объявляет — TUniqueLock Lock(Mutex);
1983 Вызывает UE_CLOGF(RunningRequests.IsEmpty() == false, LogIoStoreOnDemand, Error, "Content installer has still inflight request(s) while shutting down")
1984 Вызывает RunningRequests.Reset()
1988 Цикл — for (;;)
1990   Объявляет — FRequest* NextRequest = nullptr;
1992   Объявляет — TUniqueLock Lock(Mutex);
1993   Если (RequestQueue.IsEmpty() == false)
1995     Вызывает RequestQueue.HeapPop(NextRequest, RequestSortPredicate, EAllowShrinking::No)
1996     Вызывает RunningRequests.Add(NextRequest)
2000   Если (NextRequest == nullptr)
2002     Выходит из ближайшего цикла или switch — break;
2005   Вызывает NextRequest->TryCancel()
2006   Вызывает ExecuteRequest(*NextRequest)
2007   Вызывает check(RunningRequests.IsEmpty())
2010 Если (FApp::IsUnattended())
2012   Вызывает FOnDemandContentInstallerStats::LogAnalytics()
```

<a id="sym-1424584"></a>

## UE::IoStore::FOnDemandContentInstaller::Shutdown::__anond7d7dfa81602

Source/Runtime/Experimental/IoStore/OnDemand/Private/OnDemandContentInstaller.cpp, строка 1939 · function

```
UE::IoStore::FOnDemandContentInstaller::Shutdown::__anond7d7dfa81602
```

Лямбда AST · строки 1939–1957

```
1938 Захват лямбды — [this]
1940 Объявляет — TUniqueLock Lock(Mutex);
1941 Перебор — for (FRequest* Request : RunningRequests)
1943   Если (Request->IsInstall() == false)
1945     Переходит к следующей итерации — continue;
1948   Объявляет — FRequest::FInstall& Install = Request->AsInstall();
1950   Если (Install.bHttpRequestsIssued)
1952     Объявляет — int32 NumCancelled = 0;
1953     Вызывает TryCancelHttpRequestsForInstallRequest(Install, NumCancelled)
1954     Вызывает UE_LOGF(LogIoStoreOnDemand, Verbose, "Cancelled %d HTTP request(s) due to install request cancellation", NumCancelled)
```

<a id="sym-1424585"></a>

## UE::IoStore::Private::VisitPackageDependencies

Source/Runtime/Experimental/IoStore/OnDemand/Private/OnDemandContentInstaller.h, строка 49 · prototype

```
void UE::IoStore::Private::VisitPackageDependencies(const TSharedPtr<IOnDemandPackageStoreBackend> & OnDemandPackageStore,const TSet<FPackageId> & PackageIds,bool bIncludeSoftReferences,FPackageDependencyVisitor Visitor,FPackageStoreReadScope * InReadScope=nullptr)
```

[Разбор связанной реализации](symbols-1425.md#sym-1424520)

<a id="sym-1424586"></a>

## UE::IoStore::Private::ResolveChunksToInstall

Source/Runtime/Experimental/IoStore/OnDemand/Private/OnDemandContentInstaller.h, строка 57 · prototype

```
void UE::IoStore::Private::ResolveChunksToInstall(const TSharedPtr<IOnDemandPackageStoreBackend> & OnDemandPackageStore,const TSet<FSharedOnDemandContainer> & Containers,const TSet<FPackageId> & PackageIds,bool bIncludeSoftReferences,bool bIncludeOptionalBulkData,TArray<FOnDemandChunkInfoList> & OutResolvedContainerChunks,TSet<FIoChunkId> & OutMissing)
```

[Разбор связанной реализации](symbols-1425.md#sym-1424522)

<a id="sym-1424587"></a>

## UE::IoStore::FOnDemandContentInstaller::FRequest::FInstall::FInstall

Source/Runtime/Experimental/IoStore/OnDemand/Private/OnDemandContentInstaller.h, строка 86 · prototype

```
UE::IoStore::FOnDemandContentInstaller::FRequest::FInstall::FInstall(UPTRINT InstallerRequest,FOnDemandInstallArgs && InArgs,FOnDemandInstallCompleted && InOnCompleted,FOnDemandInstallProgressed && InOnProgress)
```

[Разбор связанной реализации](symbols-1425.md#sym-1424527)

<a id="sym-1424588"></a>

## UE::IoStore::FOnDemandContentInstaller::FRequest::FInstall::~FInstall

Source/Runtime/Experimental/IoStore/OnDemand/Private/OnDemandContentInstaller.h, строка 92 · prototype

```
UE::IoStore::FOnDemandContentInstaller::FRequest::FInstall::~FInstall()
```

[Разбор связанной реализации](symbols-1425.md#sym-1424528)

<a id="sym-1424589"></a>

## UE::IoStore::FOnDemandContentInstaller::FRequest::FPurge::FPurge

Source/Runtime/Experimental/IoStore/OnDemand/Private/OnDemandContentInstaller.h, строка 110 · function

```
UE::IoStore::FOnDemandContentInstaller::FRequest::FPurge::FPurge(FOnDemandPurgeArgs && InArgs,FOnDemandPurgeCompleted && InOnCompleted)
```

AST · строки 110–112

```
111 Инициализирует — : Args(MoveTemp(InArgs)) , OnCompleted(MoveTemp(InOnCompleted))
112 Пустое тело функции.
```

<a id="sym-1424590"></a>

## UE::IoStore::FOnDemandContentInstaller::FRequest::FDefrag::FDefrag

Source/Runtime/Experimental/IoStore/OnDemand/Private/OnDemandContentInstaller.h, строка 120 · function

```
UE::IoStore::FOnDemandContentInstaller::FRequest::FDefrag::FDefrag(FOnDemandDefragArgs && InArgs,FOnDemandDefragCompleted && InOnCompleted)
```

AST · строки 120–122

```
121 Инициализирует — : Args(MoveTemp(InArgs)) , OnCompleted(MoveTemp(InOnCompleted))
122 Пустое тело функции.
```

<a id="sym-1424591"></a>

## UE::IoStore::FOnDemandContentInstaller::FRequest::FVerify::FVerify

Source/Runtime/Experimental/IoStore/OnDemand/Private/OnDemandContentInstaller.h, строка 130 · function

```
UE::IoStore::FOnDemandContentInstaller::FRequest::FVerify::FVerify(FOnDemandVerifyCacheCompleted && InOnCompleted)
```

AST · строки 130–131

```
131 Инициализирует — : OnCompleted(MoveTemp(InOnCompleted))
131 Пустое тело функции.
```

<a id="sym-1424592"></a>

## UE::IoStore::FOnDemandContentInstaller::FRequest::FFlushLastAccess::FFlushLastAccess

Source/Runtime/Experimental/IoStore/OnDemand/Private/OnDemandContentInstaller.h, строка 138 · function

```
UE::IoStore::FOnDemandContentInstaller::FRequest::FFlushLastAccess::FFlushLastAccess(FOnDemandFlushLastAccessArgs && InArgs,FOnDemandFlushLastAccessCompleted && InOnCompleted)
```

AST · строки 138–140

```
139 Инициализирует — : Args(MoveTemp(InArgs)) , OnCompleted(MoveTemp(InOnCompleted))
140 Пустое тело функции.
```

<a id="sym-1424593"></a>

## UE::IoStore::FOnDemandContentInstaller::FRequest::FRequest

Source/Runtime/Experimental/IoStore/OnDemand/Private/OnDemandContentInstaller.h, строка 148 · function

```
UE::IoStore::FOnDemandContentInstaller::FRequest::FRequest(FOnDemandInstallArgs && Args,FOnDemandInstallCompleted && OnCompleted,FOnDemandInstallProgressed && OnProgress)
```

AST · строки 148–151

```
150 Вызывает Variant.Emplace<FInstall>(UPTRINT(this), MoveTemp(Args), MoveTemp(OnCompleted), MoveTemp(OnProgress))
```

<a id="sym-1424594"></a>

## UE::IoStore::FOnDemandContentInstaller::FRequest::FRequest

Source/Runtime/Experimental/IoStore/OnDemand/Private/OnDemandContentInstaller.h, строка 153 · function

```
UE::IoStore::FOnDemandContentInstaller::FRequest::FRequest(FOnDemandPurgeArgs && Args,FOnDemandPurgeCompleted && OnCompleted)
```

AST · строки 153–156

```
155 Вызывает Variant.Emplace<FPurge>(MoveTemp(Args), MoveTemp(OnCompleted))
```

<a id="sym-1424595"></a>

## UE::IoStore::FOnDemandContentInstaller::FRequest::FRequest

Source/Runtime/Experimental/IoStore/OnDemand/Private/OnDemandContentInstaller.h, строка 158 · function

```
UE::IoStore::FOnDemandContentInstaller::FRequest::FRequest(FOnDemandDefragArgs && Args,FOnDemandDefragCompleted && OnCompleted)
```

AST · строки 158–161

```
160 Вызывает Variant.Emplace<FDefrag>(MoveTemp(Args), MoveTemp(OnCompleted))
```

<a id="sym-1424596"></a>

## UE::IoStore::FOnDemandContentInstaller::FRequest::FRequest

Source/Runtime/Experimental/IoStore/OnDemand/Private/OnDemandContentInstaller.h, строка 163 · function

```
UE::IoStore::FOnDemandContentInstaller::FRequest::FRequest(FOnDemandVerifyCacheCompleted && OnCompleted)
```

AST · строки 163–166

```
165 Вызывает Variant.Emplace<FVerify>(MoveTemp(OnCompleted))
```

<a id="sym-1424597"></a>

## UE::IoStore::FOnDemandContentInstaller::FRequest::FRequest

Source/Runtime/Experimental/IoStore/OnDemand/Private/OnDemandContentInstaller.h, строка 168 · function

```
UE::IoStore::FOnDemandContentInstaller::FRequest::FRequest(FOnDemandFlushLastAccessArgs && Args,FOnDemandFlushLastAccessCompleted && OnCompleted)
```

AST · строки 168–171

```
170 Вызывает Variant.Emplace<FFlushLastAccess>(MoveTemp(Args), MoveTemp(OnCompleted))
```

<a id="sym-1424598"></a>

## UE::IoStore::FOnDemandContentInstaller::FRequest::IsCancelled

Source/Runtime/Experimental/IoStore/OnDemand/Private/OnDemandContentInstaller.h, строка 173 · function

```
bool UE::IoStore::FOnDemandContentInstaller::FRequest::IsCancelled() const
```

Возвращает результат bCancelled.load с аргументами std::memory_order_relaxed. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 173–173

```
173 Возвращает bCancelled.load(std::memory_order_relaxed)
```

<a id="sym-1424599"></a>

## UE::IoStore::FOnDemandContentInstaller::FRequest::TryCancel

Source/Runtime/Experimental/IoStore/OnDemand/Private/OnDemandContentInstaller.h, строка 174 · function

```
bool UE::IoStore::FOnDemandContentInstaller::FRequest::TryCancel()
```

AST · строки 174–178

```
176 Объявляет — bool bExpected = false;
177 Возвращает bCancelled.compare_exchange_strong(bExpected, true)
```

<a id="sym-1424600"></a>

## UE::IoStore::FOnDemandContentInstaller::FRequest::IsOk

Source/Runtime/Experimental/IoStore/OnDemand/Private/OnDemandContentInstaller.h, строка 179 · function

```
bool UE::IoStore::FOnDemandContentInstaller::FRequest::IsOk() const
```

AST · строки 179–179

```
179 Возвращает !IsCancelled() && !Result.HasError()
```

<a id="sym-1424601"></a>

## UE::IoStore::FOnDemandContentInstaller::FRequest::GetErrorString

Source/Runtime/Experimental/IoStore/OnDemand/Private/OnDemandContentInstaller.h, строка 180 · function

```
FString UE::IoStore::FOnDemandContentInstaller::FRequest::GetErrorString() const
```

AST · строки 180–180

```
180 Возвращает IsOk() ? TEXT("Ok") : IsCancelled() ? TEXT("Cancelled") : LexToString(Result.GetError())
```

<a id="sym-1424602"></a>

## UE::IoStore::FOnDemandContentInstaller::FRequest::IsInstall

Source/Runtime/Experimental/IoStore/OnDemand/Private/OnDemandContentInstaller.h, строка 182 · function

```
bool UE::IoStore::FOnDemandContentInstaller::FRequest::IsInstall() const
```

AST · строки 182–182

```
182 Возвращает Variant.IsType<FInstall>()
```

<a id="sym-1424603"></a>

## UE::IoStore::FOnDemandContentInstaller::FRequest::IsPurge

Source/Runtime/Experimental/IoStore/OnDemand/Private/OnDemandContentInstaller.h, строка 183 · function

```
bool UE::IoStore::FOnDemandContentInstaller::FRequest::IsPurge() const
```

AST · строки 183–183

```
183 Возвращает Variant.IsType<FPurge>()
```

<a id="sym-1424604"></a>

## UE::IoStore::FOnDemandContentInstaller::FRequest::IsDefrag

Source/Runtime/Experimental/IoStore/OnDemand/Private/OnDemandContentInstaller.h, строка 184 · function

```
bool UE::IoStore::FOnDemandContentInstaller::FRequest::IsDefrag() const
```

AST · строки 184–184

```
184 Возвращает Variant.IsType<FDefrag>()
```

<a id="sym-1424605"></a>

## UE::IoStore::FOnDemandContentInstaller::FRequest::IsVerify

Source/Runtime/Experimental/IoStore/OnDemand/Private/OnDemandContentInstaller.h, строка 185 · function

```
bool UE::IoStore::FOnDemandContentInstaller::FRequest::IsVerify() const
```

AST · строки 185–185

```
185 Возвращает Variant.IsType<FVerify>()
```

<a id="sym-1424606"></a>

## UE::IoStore::FOnDemandContentInstaller::FRequest::IsFlushLastAccess

Source/Runtime/Experimental/IoStore/OnDemand/Private/OnDemandContentInstaller.h, строка 186 · function

```
bool UE::IoStore::FOnDemandContentInstaller::FRequest::IsFlushLastAccess() const
```

AST · строки 186–186

```
186 Возвращает Variant.IsType<FFlushLastAccess>()
```

<a id="sym-1424607"></a>

## UE::IoStore::FOnDemandContentInstaller::FRequest::AsInstall

Source/Runtime/Experimental/IoStore/OnDemand/Private/OnDemandContentInstaller.h, строка 188 · function

```
FInstall & UE::IoStore::FOnDemandContentInstaller::FRequest::AsInstall()
```

Границы Ctags · строки 188–188

```
188 Возвращает Variant.Get<FInstall>()
```

<a id="sym-1424608"></a>

## UE::IoStore::FOnDemandContentInstaller::FRequest::AsPurge

Source/Runtime/Experimental/IoStore/OnDemand/Private/OnDemandContentInstaller.h, строка 189 · function

```
FPurge & UE::IoStore::FOnDemandContentInstaller::FRequest::AsPurge()
```

Границы Ctags · строки 189–189

```
189 Возвращает Variant.Get<FPurge>()
```

<a id="sym-1424609"></a>

## UE::IoStore::FOnDemandContentInstaller::FRequest::AsDefrag

Source/Runtime/Experimental/IoStore/OnDemand/Private/OnDemandContentInstaller.h, строка 190 · function

```
FDefrag & UE::IoStore::FOnDemandContentInstaller::FRequest::AsDefrag()
```

Границы Ctags · строки 190–190

```
190 Возвращает Variant.Get<FDefrag>()
```

<a id="sym-1424610"></a>

## UE::IoStore::FOnDemandContentInstaller::FRequest::AsVerify

Source/Runtime/Experimental/IoStore/OnDemand/Private/OnDemandContentInstaller.h, строка 191 · function

```
FVerify & UE::IoStore::FOnDemandContentInstaller::FRequest::AsVerify()
```

Границы Ctags · строки 191–191

```
191 Возвращает Variant.Get<FVerify>()
```

<a id="sym-1424611"></a>

## UE::IoStore::FOnDemandContentInstaller::FRequest::AsFlushLastAccess

Source/Runtime/Experimental/IoStore/OnDemand/Private/OnDemandContentInstaller.h, строка 192 · function

```
FFlushLastAccess & UE::IoStore::FOnDemandContentInstaller::FRequest::AsFlushLastAccess()
```

Границы Ctags · строки 192–192

```
192 Возвращает Variant.Get<FFlushLastAccess>()
```

<a id="sym-1424612"></a>

## UE::IoStore::FOnDemandContentInstaller::FRequest::AsInstall

Source/Runtime/Experimental/IoStore/OnDemand/Private/OnDemandContentInstaller.h, строка 194 · function

```
const FInstall & UE::IoStore::FOnDemandContentInstaller::FRequest::AsInstall() const
```

Границы Ctags · строки 194–194

```
194 Возвращает Variant.Get<FInstall>()
```

<a id="sym-1424613"></a>

## UE::IoStore::FOnDemandContentInstaller::FRequest::AsPurge

Source/Runtime/Experimental/IoStore/OnDemand/Private/OnDemandContentInstaller.h, строка 195 · function

```
const FPurge & UE::IoStore::FOnDemandContentInstaller::FRequest::AsPurge() const
```

Границы Ctags · строки 195–195

```
195 Возвращает Variant.Get<FPurge>()
```

<a id="sym-1424614"></a>

## UE::IoStore::FOnDemandContentInstaller::FRequest::AsDefrag

Source/Runtime/Experimental/IoStore/OnDemand/Private/OnDemandContentInstaller.h, строка 196 · function

```
const FDefrag & UE::IoStore::FOnDemandContentInstaller::FRequest::AsDefrag() const
```

Границы Ctags · строки 196–196

```
196 Возвращает Variant.Get<FDefrag>()
```

<a id="sym-1424615"></a>

## UE::IoStore::FOnDemandContentInstaller::FRequest::AsVerify

Source/Runtime/Experimental/IoStore/OnDemand/Private/OnDemandContentInstaller.h, строка 197 · function

```
const FVerify & UE::IoStore::FOnDemandContentInstaller::FRequest::AsVerify() const
```

Границы Ctags · строки 197–197

```
197 Возвращает Variant.Get<FVerify>()
```

<a id="sym-1424616"></a>

## UE::IoStore::FOnDemandContentInstaller::FRequest::AsFlushLastAccess

Source/Runtime/Experimental/IoStore/OnDemand/Private/OnDemandContentInstaller.h, строка 198 · function

```
const FFlushLastAccess & UE::IoStore::FOnDemandContentInstaller::FRequest::AsFlushLastAccess() const
```

Границы Ctags · строки 198–198

```
198 Возвращает Variant.Get<FFlushLastAccess>()
```

<a id="sym-1424617"></a>

## UE::IoStore::FOnDemandContentInstaller::FRequest::ConsumeError

Source/Runtime/Experimental/IoStore/OnDemand/Private/OnDemandContentInstaller.h, строка 200 · prototype

```
TOptional<UE::UnifiedError::FError> UE::IoStore::FOnDemandContentInstaller::FRequest::ConsumeError()
```

[Разбор связанной реализации](symbols-1425.md#sym-1424526)

<a id="sym-1424618"></a>

## UE::IoStore::FOnDemandContentInstaller::RequestSortPredicate

Source/Runtime/Experimental/IoStore/OnDemand/Private/OnDemandContentInstaller.h, строка 221 · function

```
bool UE::IoStore::FOnDemandContentInstaller::RequestSortPredicate(const FRequest & LHS,const FRequest & RHS)
```

AST · строки 221–234

```
223 Если (LHS.Variant.GetIndex() == RHS.Variant.GetIndex())
225   Если (LHS.Priority == RHS.Priority)
227     Возвращает LHS.SeqNo < RHS.SeqNo
230   Возвращает LHS.Priority > RHS.Priority
233 Возвращает LHS.SeqNo < RHS.SeqNo
```

<a id="sym-1424619"></a>

## UE::IoStore::FOnDemandContentInstaller::FOnDemandContentInstaller

Source/Runtime/Experimental/IoStore/OnDemand/Private/OnDemandContentInstaller.h, строка 240 · prototype

```
UE::IoStore::FOnDemandContentInstaller::FOnDemandContentInstaller(FOnDemandIoStore & IoStore)
```

[Разбор связанной реализации](symbols-1425.md#sym-1424529)

<a id="sym-1424620"></a>

## UE::IoStore::FOnDemandContentInstaller::~FOnDemandContentInstaller

Source/Runtime/Experimental/IoStore/OnDemand/Private/OnDemandContentInstaller.h, строка 241 · prototype

```
UE::IoStore::FOnDemandContentInstaller::~FOnDemandContentInstaller()
```

[Разбор связанной реализации](symbols-1425.md#sym-1424530)

<a id="sym-1424621"></a>

## UE::IoStore::FOnDemandContentInstaller::EnqueueInstallRequest

Source/Runtime/Experimental/IoStore/OnDemand/Private/OnDemandContentInstaller.h, строка 243 · prototype

```
FSharedInternalInstallRequest UE::IoStore::FOnDemandContentInstaller::EnqueueInstallRequest(FOnDemandInstallArgs && Args,FOnDemandInstallCompleted && OnCompleted,FOnDemandInstallProgressed && OnProgress)
```

[Разбор связанной реализации](symbols-1425.md#sym-1424531)

<a id="sym-1424622"></a>

## UE::IoStore::FOnDemandContentInstaller::EnqueuePurgeRequest

Source/Runtime/Experimental/IoStore/OnDemand/Private/OnDemandContentInstaller.h, строка 247 · prototype

```
void UE::IoStore::FOnDemandContentInstaller::EnqueuePurgeRequest(FOnDemandPurgeArgs && Args,FOnDemandPurgeCompleted && OnCompleted)
```

[Разбор связанной реализации](symbols-1425.md#sym-1424533)

<a id="sym-1424623"></a>

## UE::IoStore::FOnDemandContentInstaller::EnqueueDefragRequest

Source/Runtime/Experimental/IoStore/OnDemand/Private/OnDemandContentInstaller.h, строка 248 · prototype

```
void UE::IoStore::FOnDemandContentInstaller::EnqueueDefragRequest(FOnDemandDefragArgs && Args,FOnDemandDefragCompleted && OnCompleted)
```

[Разбор связанной реализации](symbols-1425.md#sym-1424534)

<a id="sym-1424624"></a>

## UE::IoStore::FOnDemandContentInstaller::EnqueueVerifyRequest

Source/Runtime/Experimental/IoStore/OnDemand/Private/OnDemandContentInstaller.h, строка 249 · prototype

```
void UE::IoStore::FOnDemandContentInstaller::EnqueueVerifyRequest(FOnDemandVerifyCacheCompleted && OnCompleted)
```

[Разбор связанной реализации](symbols-1425.md#sym-1424535)

<a id="sym-1424625"></a>

## UE::IoStore::FOnDemandContentInstaller::EnqueueFlushLastAccessRequest

Source/Runtime/Experimental/IoStore/OnDemand/Private/OnDemandContentInstaller.h, строка 250 · prototype

```
void UE::IoStore::FOnDemandContentInstaller::EnqueueFlushLastAccessRequest(FOnDemandFlushLastAccessArgs && Args,FOnDemandFlushLastAccessCompleted && OnCompleted)
```

[Разбор связанной реализации](symbols-1425.md#sym-1424536)

<a id="sym-1424626"></a>

## UE::IoStore::FOnDemandContentInstaller::ScheduleReleaseContentRequestTask

Source/Runtime/Experimental/IoStore/OnDemand/Private/OnDemandContentInstaller.h, строка 251 · prototype

```
void UE::IoStore::FOnDemandContentInstaller::ScheduleReleaseContentRequestTask(UPTRINT HandleId)
```

[Разбор связанной реализации](symbols-1425.md#sym-1424537)

<a id="sym-1424627"></a>

## UE::IoStore::FOnDemandContentInstaller::CancelInstallRequest

Source/Runtime/Experimental/IoStore/OnDemand/Private/OnDemandContentInstaller.h, строка 252 · prototype

```
void UE::IoStore::FOnDemandContentInstaller::CancelInstallRequest(FSharedInternalInstallRequest InstallRequest)
```

[Разбор связанной реализации](symbols-1425.md#sym-1424540)

<a id="sym-1424628"></a>

## UE::IoStore::FOnDemandContentInstaller::UpdateInstallRequestPriority

Source/Runtime/Experimental/IoStore/OnDemand/Private/OnDemandContentInstaller.h, строка 253 · prototype

```
void UE::IoStore::FOnDemandContentInstaller::UpdateInstallRequestPriority(FSharedInternalInstallRequest InstallRequest,int32 NewPriority)
```

[Разбор связанной реализации](symbols-1425.md#sym-1424542)

<a id="sym-1424629"></a>

## UE::IoStore::FOnDemandContentInstaller::ReportAnalytics

Source/Runtime/Experimental/IoStore/OnDemand/Private/OnDemandContentInstaller.h, строка 254 · prototype

```
void UE::IoStore::FOnDemandContentInstaller::ReportAnalytics(TArray<FAnalyticsEventAttribute> & OutAnalyticsArray) const
```

[Разбор связанной реализации](symbols-1425.md#sym-1424544)

<a id="sym-1424630"></a>

## UE::IoStore::FOnDemandContentInstaller::CanExecuteRequest

Source/Runtime/Experimental/IoStore/OnDemand/Private/OnDemandContentInstaller.h, строка 257 · prototype

```
bool UE::IoStore::FOnDemandContentInstaller::CanExecuteRequest(FRequest & Request) const
```

[Разбор связанной реализации](symbols-1425.md#sym-1424545)

<a id="sym-1424631"></a>

## UE::IoStore::FOnDemandContentInstaller::TryExecuteNextRequest

Source/Runtime/Experimental/IoStore/OnDemand/Private/OnDemandContentInstaller.h, строка 258 · prototype

```
void UE::IoStore::FOnDemandContentInstaller::TryExecuteNextRequest()
```

[Разбор связанной реализации](symbols-1425.md#sym-1424546)

<a id="sym-1424632"></a>

## UE::IoStore::FOnDemandContentInstaller::ExecuteRequest

Source/Runtime/Experimental/IoStore/OnDemand/Private/OnDemandContentInstaller.h, строка 259 · prototype

```
void UE::IoStore::FOnDemandContentInstaller::ExecuteRequest(FRequest & Request)
```

[Разбор связанной реализации](symbols-1425.md#sym-1424548)

<a id="sym-1424633"></a>

## UE::IoStore::FOnDemandContentInstaller::PinCachedChunks

Source/Runtime/Experimental/IoStore/OnDemand/Private/OnDemandContentInstaller.h, строка 260 · prototype

```
void UE::IoStore::FOnDemandContentInstaller::PinCachedChunks(FRequest::FInstall & InstallRequest,TFunctionRef<void (int32,int32,bool)> OnChunkFound) const
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 995](symbols-1425.md#sym-1424557) · [строка 1055](symbols-1425.md#sym-1424559)

<a id="sym-1424634"></a>

## UE::IoStore::FOnDemandContentInstaller::ProcessInstallRequest

Source/Runtime/Experimental/IoStore/OnDemand/Private/OnDemandContentInstaller.h, строка 263 · prototype

```
void UE::IoStore::FOnDemandContentInstaller::ProcessInstallRequest(FRequest & Request)
```

[Разбор связанной реализации](symbols-1425.md#sym-1424557)

<a id="sym-1424635"></a>

## UE::IoStore::FOnDemandContentInstaller::ExecuteInstallRequest

Source/Runtime/Experimental/IoStore/OnDemand/Private/OnDemandContentInstaller.h, строка 264 · prototype

```
void UE::IoStore::FOnDemandContentInstaller::ExecuteInstallRequest(FRequest & Request)
```

[Разбор связанной реализации](symbols-1425.md#sym-1424559)

<a id="sym-1424636"></a>

## UE::IoStore::FOnDemandContentInstaller::ExecutePurgeRequest

Source/Runtime/Experimental/IoStore/OnDemand/Private/OnDemandContentInstaller.h, строка 265 · prototype

```
void UE::IoStore::FOnDemandContentInstaller::ExecutePurgeRequest(FRequest & Request)
```

[Разбор связанной реализации](symbols-1425.md#sym-1424563)

<a id="sym-1424637"></a>

## UE::IoStore::FOnDemandContentInstaller::ExecuteDefragRequest

Source/Runtime/Experimental/IoStore/OnDemand/Private/OnDemandContentInstaller.h, строка 266 · prototype

```
void UE::IoStore::FOnDemandContentInstaller::ExecuteDefragRequest(FRequest & Request)
```

[Разбор связанной реализации](symbols-1425.md#sym-1424564)

<a id="sym-1424638"></a>

## UE::IoStore::FOnDemandContentInstaller::ExecuteVerifyRequest

Source/Runtime/Experimental/IoStore/OnDemand/Private/OnDemandContentInstaller.h, строка 267 · prototype

```
void UE::IoStore::FOnDemandContentInstaller::ExecuteVerifyRequest(FRequest & Request)
```

[Разбор связанной реализации](symbols-1425.md#sym-1424565)

<a id="sym-1424639"></a>

## UE::IoStore::FOnDemandContentInstaller::ExectuteFlushLastAccessRequest

Source/Runtime/Experimental/IoStore/OnDemand/Private/OnDemandContentInstaller.h, строка 268 · prototype

```
void UE::IoStore::FOnDemandContentInstaller::ExectuteFlushLastAccessRequest(FRequest & Request)
```

[Разбор связанной реализации](symbols-1425.md#sym-1424566)

<a id="sym-1424640"></a>

## UE::IoStore::FOnDemandContentInstaller::ProcessDownloadedChunk

Source/Runtime/Experimental/IoStore/OnDemand/Private/OnDemandContentInstaller.h, строка 269 · prototype

```
void UE::IoStore::FOnDemandContentInstaller::ProcessDownloadedChunk(const FOnDemandChunkHash & Hash,uint32 RequestId,EIoErrorCode InErrorCode,uint32 HttpStatusCode,FIoBuffer && Chunk)
```

[Разбор связанной реализации](symbols-1425.md#sym-1424567)

<a id="sym-1424641"></a>

## UE::IoStore::FOnDemandContentInstaller::OnProcessDownloadedChunkNotifyRequest

Source/Runtime/Experimental/IoStore/OnDemand/Private/OnDemandContentInstaller.h, строка 275 · prototype

```
void UE::IoStore::FOnDemandContentInstaller::OnProcessDownloadedChunkNotifyRequest(const FChunkHttpRequestHandle & HttpRequest,const FResult & ChunkDownloadResult,bool bChunkCancelled)
```

[Разбор связанной реализации](symbols-1425.md#sym-1424568)

<a id="sym-1424642"></a>

## UE::IoStore::FOnDemandContentInstaller::TryCancelHttpRequestsForInstallRequest

Source/Runtime/Experimental/IoStore/OnDemand/Private/OnDemandContentInstaller.h, строка 276 · prototype

```
void UE::IoStore::FOnDemandContentInstaller::TryCancelHttpRequestsForInstallRequest(FRequest::FInstall & InstallRequest,int32 & OutNumCancelled)
```

[Разбор связанной реализации](symbols-1425.md#sym-1424569)

<a id="sym-1424643"></a>

## UE::IoStore::FOnDemandContentInstaller::NotifyInstallProgress

Source/Runtime/Experimental/IoStore/OnDemand/Private/OnDemandContentInstaller.h, строка 277 · prototype

```
void UE::IoStore::FOnDemandContentInstaller::NotifyInstallProgress(FRequest & Request)
```

[Разбор связанной реализации](symbols-1425.md#sym-1424570)

<a id="sym-1424644"></a>

## UE::IoStore::FOnDemandContentInstaller::DestroyRequest

Source/Runtime/Experimental/IoStore/OnDemand/Private/OnDemandContentInstaller.h, строка 278 · prototype

```
void UE::IoStore::FOnDemandContentInstaller::DestroyRequest(FRequest & Request)
```

[Разбор связанной реализации](symbols-1425.md#sym-1424572)

<a id="sym-1424645"></a>

## UE::IoStore::FOnDemandContentInstaller::CompleteInstallRequest

Source/Runtime/Experimental/IoStore/OnDemand/Private/OnDemandContentInstaller.h, строка 279 · prototype

```
void UE::IoStore::FOnDemandContentInstaller::CompleteInstallRequest(FRequest & Request)
```

[Разбор связанной реализации](symbols-1425.md#sym-1424573)

<a id="sym-1424646"></a>

## UE::IoStore::FOnDemandContentInstaller::CompletePurgeRequest

Source/Runtime/Experimental/IoStore/OnDemand/Private/OnDemandContentInstaller.h, строка 280 · prototype

```
void UE::IoStore::FOnDemandContentInstaller::CompletePurgeRequest(FRequest & Request)
```

[Разбор связанной реализации](symbols-1425.md#sym-1424577)

<a id="sym-1424647"></a>

## UE::IoStore::FOnDemandContentInstaller::CompleteDefragRequest

Source/Runtime/Experimental/IoStore/OnDemand/Private/OnDemandContentInstaller.h, строка 281 · prototype

```
void UE::IoStore::FOnDemandContentInstaller::CompleteDefragRequest(FRequest & Request)
```

[Разбор связанной реализации](symbols-1425.md#sym-1424579)

<a id="sym-1424648"></a>

## UE::IoStore::FOnDemandContentInstaller::CompleteVerifyRequest

Source/Runtime/Experimental/IoStore/OnDemand/Private/OnDemandContentInstaller.h, строка 282 · prototype

```
void UE::IoStore::FOnDemandContentInstaller::CompleteVerifyRequest(FRequest & Request)
```

[Разбор связанной реализации](symbols-1425.md#sym-1424581)

<a id="sym-1424649"></a>

## UE::IoStore::FOnDemandContentInstaller::CompleteFlushLastAccessRequest

Source/Runtime/Experimental/IoStore/OnDemand/Private/OnDemandContentInstaller.h, строка 283 · prototype

```
void UE::IoStore::FOnDemandContentInstaller::CompleteFlushLastAccessRequest(FRequest & Request)
```

[Разбор связанной реализации](symbols-1425.md#sym-1424582)

<a id="sym-1424650"></a>

## UE::IoStore::FOnDemandContentInstaller::Shutdown

Source/Runtime/Experimental/IoStore/OnDemand/Private/OnDemandContentInstaller.h, строка 284 · prototype

```
void UE::IoStore::FOnDemandContentInstaller::Shutdown()
```

[Разбор связанной реализации](symbols-1425.md#sym-1424583)

<a id="sym-1424651"></a>

## UE::IoStore::JoinIoBuffers

Source/Runtime/Experimental/IoStore/OnDemand/Private/OnDemandHttpClient.cpp, строка 62 · function

```
FIoBuffer UE::IoStore::JoinIoBuffers(const FIoBuffer & LHS,const FIoBuffer & RHS)
```

AST · строки 62–70

```
64 Объявляет — const uint64 TotalSize = LHS.GetSize() + RHS.GetSize();
65 Объявляет — FIoBuffer Output(TotalSize);
67 Вызывает Output.GetMutableView().CopyFrom(LHS.GetView()).CopyFrom(RHS.GetView())
69 Возвращает Output
```

<a id="sym-1424652"></a>

## UE::IoStore::TrackCdnCacheStats

Source/Runtime/Experimental/IoStore/OnDemand/Private/OnDemandHttpClient.cpp, строка 72 · function

```
int8 UE::IoStore::TrackCdnCacheStats(const HTTP::FResponse & Response)
```

AST · строки 72–90

```
74 Объявляет — int8 Result = -1;
76 Ветка препроцессора — #if UE_TRACK_CDN_HIT_STATUS
79   Вызывает Response.ReadHeaders([&Result] (FAnsiStringView Key, FAnsiStringView Value) { if (Key == "CF-Cache-Status" || (Key.StartsWith("X-") && Key.EndsWith("-Cache"))) { Result = Value.Find("HIT", 0, ESearchCase::IgnoreCase) >= 0 ? 1 : 0; } return true; })
89 Возвращает Result
```

<a id="sym-1424653"></a>

## UE::IoStore::TrackCdnCacheStats::__anon0530d23e0102

Source/Runtime/Experimental/IoStore/OnDemand/Private/OnDemandHttpClient.cpp, строка 80 · function

```
UE::IoStore::TrackCdnCacheStats::__anon0530d23e0102(FAnsiStringView Key, FAnsiStringView Value)
```

Лямбда AST · строки 80–86

```
79 Захват лямбды — [&Result]
81 Если (Key == "CF-Cache-Status" || (Key.StartsWith("X-") && Key.EndsWith("-Cache")))
83   Записывает в Result значение Value.Find("HIT", 0, ESearchCase::IgnoreCase) >= 0 ? 1 : 0
85 Возвращает true
```

<a id="sym-1424654"></a>

## UE::IoStore::ParseMultiRangeBoundary

Source/Runtime/Experimental/IoStore/OnDemand/Private/OnDemandHttpClient.cpp, строка 98 · function

```
FAnsiString UE::IoStore::ParseMultiRangeBoundary(UE::IoStore::HTTP::FResponse & Response)
```

AST · строки 98–137

```
100 Объявляет — FAnsiStringView ContentType = Response.GetHeader(ANSITEXTVIEW("content-type"));
101 Если (ContentType.IsEmpty())
103   Возвращает FAnsiString()
106 Объявляет — constexpr FAnsiStringView MultipartType = ANSITEXTVIEW("multipart/byteranges;");
107 Если (!ContentType.StartsWith(MultipartType))
109   Возвращает FAnsiString()
113 Объявляет — constexpr FAnsiStringView BoundaryKey = ANSITEXTVIEW("boundary=");
114 Объявляет — int32 StartIndex = ContentType.Find(BoundaryKey, MultipartType.Len(), ESearchCase::IgnoreCase);
115 Если (StartIndex == INDEX_NONE)
117   Возвращает FAnsiString()
120 Обновляет StartIndex операцией += с BoundaryKey.Len()
122 Объявляет — const int32 EndIndex = ContentType.Find(";", StartIndex);
123 Объявляет — const int32 NumChars = (EndIndex != INDEX_NONE ? EndIndex : ContentType.Len()) - StartIndex;
125 Объявляет — FAnsiStringView BoundaryValue = ContentType.SubStr(StartIndex, NumChars);
126 Вызывает BoundaryValue.TrimStartAndEndInline()
129 Объявляет — constexpr FAnsiStringView BoundaryPrefix = ANSITEXTVIEW("--");
131 Объявляет — FAnsiString Output;
132 Вызывает Output.Reserve(BoundaryPrefix.Len() + BoundaryValue.Len())
133 Вызывает Output.Append(BoundaryPrefix)
134 Вызывает Output.Append(BoundaryValue)
136 Возвращает Output
```

<a id="sym-1424655"></a>

## UE::IoStore::FindSequence

Source/Runtime/Experimental/IoStore/OnDemand/Private/OnDemandHttpClient.cpp, строка 143 · function

```
uint64 UE::IoStore::FindSequence(FMemoryView View,FAnsiStringView Sequence,uint64 Offset=0)
```

AST · строки 143–170

```
145 Если (Sequence.IsEmpty())
147   Возвращает Offset
150 Объявляет — const uint64 DataSize = View.GetSize();
151 Объявляет — const uint64 SequenceLen = (uint64)Sequence.Len();
153 Если (DataSize < Offset + SequenceLen)
155   Возвращает INDEX_NONE
158 Объявляет — const uint8* Data = static_cast<const uint8*>(View.GetData());
159 Объявляет — const uint8* SequenceData = reinterpret_cast<const uint8*>(Sequence.GetData());
161 Цикл — for (uint64 Index = Offset; Index + SequenceLen <= DataSize; ++Index)
163   Если (FMemory::Memcmp(Data + Index, SequenceData, SequenceLen) == 0)
165     Возвращает Index
169 Возвращает INDEX_NONE
```

<a id="sym-1424656"></a>

## UE::IoStore::SkipToNextLine

Source/Runtime/Experimental/IoStore/OnDemand/Private/OnDemandHttpClient.cpp, строка 172 · function

```
FMemoryView UE::IoStore::SkipToNextLine(FMemoryView View,uint64 Offset=0)
```

AST · строки 172–185

```
174 Объявляет — constexpr FAnsiStringView CRLF = ANSITEXTVIEW("\r\n");
176 Объявляет — const uint64 LineEndingIndex = FindSequence(View, CRLF, Offset);
177 Если (LineEndingIndex != INDEX_NONE)
179   Возвращает View.RightChop(LineEndingIndex + CRLF.Len())
181 Иначе
183   Возвращает FMemoryView()
```

<a id="sym-1424657"></a>

## UE::IoStore::ExtractTextLine

Source/Runtime/Experimental/IoStore/OnDemand/Private/OnDemandHttpClient.cpp, строка 187 · function

```
TIoStatusOr<FAnsiStringView> UE::IoStore::ExtractTextLine(FMemoryView View)
```

AST · строки 187–203

```
189 Объявляет — constexpr FAnsiStringView CRLF = ANSITEXTVIEW("\r\n");
191 Объявляет — const uint64 LineEndingIndex = FindSequence(View, CRLF, 0);
192 Если (LineEndingIndex != INDEX_NONE)
194   Записывает в View значение View.Left(LineEndingIndex)
197 Если (View.GetSize() > (uint64)MAX_int32)
199   Возвращает FIoStatus(EIoErrorCode::HttpReadError, TEXT("Multirange request: Oversized line indicates malformed data"))
202 Возвращает FAnsiStringView(static_cast<const char*>(View.GetData()), (int32)View.GetSize())
```

<a id="sym-1424658"></a>

## UE::IoStore::ExtractData

Source/Runtime/Experimental/IoStore/OnDemand/Private/OnDemandHttpClient.cpp, строка 205 · function

```
FMemoryView UE::IoStore::ExtractData(FMemoryView View,FAnsiStringView Boundary,TPair<uint32,uint32> ByteRange)
```

AST · строки 205–210

```
208 Объявляет — const uint64 DataLength = (uint64)(ByteRange.Value - ByteRange.Key) + 1;
209 Возвращает View.Left(DataLength)
```

<a id="sym-1424659"></a>

## UE::IoStore::ExtractFromString

Source/Runtime/Experimental/IoStore/OnDemand/Private/OnDemandHttpClient.cpp, строка 213 · function

```
void UE::IoStore::ExtractFromString(uint64 & OutValue,const FAnsiStringView & InString)
```

AST · строки 213–217

```
215 Объявляет — TAnsiStringBuilder<64> Builder;
216 Вызывает LexFromString(OutValue, *(Builder << InString))
```

<a id="sym-1424660"></a>

## UE::IoStore::ParseContentRange

Source/Runtime/Experimental/IoStore/OnDemand/Private/OnDemandHttpClient.cpp, строка 219 · function

```
FIoStatus UE::IoStore::ParseContentRange(FAnsiStringView Line,TPair<uint32,uint32> & ByteRange)
```

AST · строки 219–265

```
221 Объявляет — constexpr FAnsiStringView Bytes = ANSITEXTVIEW("bytes ");
223 Объявляет — int32 BytesIndex = Line.Find(Bytes);
224 Если (BytesIndex == INDEX_NONE)
226   Возвращает FIoStatus(EIoErrorCode::HttpReadError, TEXT("Multirange request: Unable to find bytes for 'Content-Range'"))
229 Объявляет — FAnsiStringView DataView = Line.RightChop(BytesIndex + Bytes.Len());
230 Вызывает DataView.TrimEndInline()
232 Объявляет — uint64 StartByte = 0;
233 Вызывает ExtractFromString(StartByte, DataView)
235 Если (StartByte > MAX_uint32)
237   Возвращает FIoStatus(EIoErrorCode::HttpReadError, *WriteToString<32>(TEXT("Multirange request: Start byte is too large: "), StartByte))
240 Объявляет — int32 SecondByteOffset = 0;
241 Если (!DataView.FindChar('-', SecondByteOffset))
243   Возвращает FIoStatus(EIoErrorCode::HttpReadError, TEXT("Multirange request: Malformed byte range for 'Content-Range'"))
246 Вызывает DataView.RightChopInline(SecondByteOffset + 1)
248 Объявляет — uint64 EndByte = 0;
249 Вызывает ExtractFromString(EndByte, DataView)
251 Если (EndByte > MAX_uint32)
253   Возвращает FIoStatus(EIoErrorCode::HttpReadError, *WriteToString<32>(TEXT("Multirange request: End byte is too large: "), EndByte))
256 Если (EndByte < StartByte)
258   Возвращает FIoStatus(EIoErrorCode::HttpReadError, TEXT("Multirange request: Malformed byte range for 'Content-Range'"))
261 Записывает в ByteRange.Key значение (uint32)StartByte
262 Записывает в ByteRange.Value значение (uint32)EndByte
264 Возвращает EIoErrorCode::Ok
```

<a id="sym-1424661"></a>

## UE::IoStore::ParseHeader

Source/Runtime/Experimental/IoStore/OnDemand/Private/OnDemandHttpClient.cpp, строка 267 · function

```
FIoStatus UE::IoStore::ParseHeader(FMemoryView & BodyView,FAnsiStringView Boundary,TPair<uint32,uint32> & OutByteRange)
```

AST · строки 267–311

```
269 Объявляет — constexpr FAnsiStringView ContentRange = ANSITEXTVIEW("Content-Range");
271 Объявляет — bool bReadRange = false;
272 Цикл с условием — while (!BodyView.IsEmpty())
274   Объявляет — TIoStatusOr<FAnsiStringView> LineResult = ExtractTextLine(BodyView);
275   Если (!LineResult.IsOk())
277     Возвращает LineResult.Status()
279   Объявляет — FAnsiStringView Line = LineResult.ConsumeValueOrDie();
280   Записывает в BodyView значение SkipToNextLine(BodyView, (uint64)Line.Len())
283   Если (Line.StartsWith(ContentRange))
285     Если (FIoStatus Status = ParseContentRange(Line.RightChop(ContentRange.Len()), OutByteRange); !Status.IsOk())
287       Возвращает Status
290     Записывает в bReadRange значение true
292   Иначе
292     Если (Line.IsEmpty())
294       Если (bReadRange)
296         Возвращает EIoErrorCode::Ok
298       Иначе
300         Возвращает FIoStatus(EIoErrorCode::HttpReadError, TEXT("Multirange request:Ranged header did not contain a 'Content-Range'"))
304     Иначе
304       Если (Line.StartsWith(Boundary))
306         Возвращает FIoStatus(EIoErrorCode::HttpReadError, TEXT("Multirange request: End of ranged header was unexpectedly reached"))
310 Возвращает FIoStatus(EIoErrorCode::HttpReadError, TEXT("Multirange request: Ranged header was truncated"))
```

<a id="sym-1424662"></a>

## UE::IoStore::FResponseBody::FResponseBody

Source/Runtime/Experimental/IoStore/OnDemand/Private/OnDemandHttpClient.cpp, строка 313 · function

```
UE::IoStore::FResponseBody::FResponseBody(FIoBuffer && InBody,const FIoOffsetAndLength & Range)
```

AST · строки 313–324

```
314 Инициализирует — : Body(MoveTemp(InBody))
318 Вызывает DataRanges.Add(FResponseBody::FRange { .BodyOffset = 0, .StartByte = (uint32)Range.GetOffset(), .EndByte = (uint32)(Range.GetOffset() + Range.GetLength() - 1), })
```

<a id="sym-1424663"></a>

## UE::IoStore::FResponseBody::Parse

Source/Runtime/Experimental/IoStore/OnDemand/Private/OnDemandHttpClient.cpp, строка 326 · function

```
FIoStatus UE::IoStore::FResponseBody::Parse(FIoBuffer && InBody,FAnsiStringView Boundary)
```

AST · строки 326–383

```
328 Объявляет — constexpr FAnsiStringView DelimEnd = ANSITEXTVIEW("--");
330 Объявляет — FMemoryView BodyView(InBody.GetData(), InBody.GetSize());
332 Цикл с условием — while (!BodyView.IsEmpty())
334   Объявляет — TIoStatusOr<FAnsiStringView> LineResult = ExtractTextLine(BodyView);
335   Если (!LineResult.IsOk())
337     Вызывает Reset()
338     Возвращает LineResult.Status()
340   Объявляет — FAnsiStringView Line = LineResult.ConsumeValueOrDie();
341   Записывает в BodyView значение SkipToNextLine(BodyView, (uint64)Line.Len())
343   Если (Line.StartsWith(Boundary))
345     Объявляет — FAnsiStringView PostBoundary = Line.SubStr(Boundary.Len(), 2);
346     Если (PostBoundary == DelimEnd)
348       Записывает в Body значение MoveTemp(InBody)
349       Возвращает EIoErrorCode::Ok
352     Объявляет — TPair<uint32, uint32> ByteRange;
353     Если (FIoStatus Status = ParseHeader(BodyView, Boundary, ByteRange); !Status.IsOk())
355       Вызывает Reset()
356       Возвращает Status
360     Объявляет — FMemoryView DataView = ExtractData(BodyView, Boundary, ByteRange);
361     Записывает в BodyView значение SkipToNextLine(BodyView, DataView.GetSize())
364     Объявляет — const uint32 DataOffset = (uint32)((const uint8*)DataView.GetData() - InBody.GetData());
367     Вызывает DataRanges.Add(FResponseBody::FRange { .BodyOffset = DataOffset, .StartByte = ByteRange.Key, .EndByte = ByteRange.Value, })
374   Иначе
374     Если (!Line.IsEmpty())
376       Вызывает Reset()
377       Возвращает FIoStatus(EIoErrorCode::HttpReadError, TEXT("Multirange request: Unexpected data found in the body"))
381 Вызывает Reset()
382 Возвращает FIoStatus(EIoErrorCode::HttpReadError, TEXT("Multirange request: Truncated data"))
```

<a id="sym-1424664"></a>

## UE::IoStore::FResponseBody::GetData

Source/Runtime/Experimental/IoStore/OnDemand/Private/OnDemandHttpClient.cpp, строка 385 · function

```
FIoBuffer UE::IoStore::FResponseBody::GetData(const FIoOffsetAndLength & Range) const
```

AST · строки 385–416

```
387 Если (!Range.IsValid())
389   Возвращает Body
391 Иначе
391   Если (DataRanges.IsEmpty())
393     Возвращает FIoBuffer(Body.GetView().Mid(Range.GetOffset(), Range.GetLength()), Body)
395   Иначе
397     Перебор — for (const FRange& DataRange : DataRanges)
399       Если (Range.GetOffset() >= DataRange.StartByte && Range.GetOffset() <= DataRange.EndByte)
401         Объявляет — const uint64 EndByte = (Range.GetOffset() + Range.GetLength()) - 1;
402         Если (EndByte >= DataRange.StartByte && EndByte <= DataRange.EndByte)
405           Объявляет — const uint64 Offset = Range.GetOffset() - DataRange.StartByte;
406           Возвращает FIoBuffer(Body.GetView().Mid(DataRange.BodyOffset + Offset, Range.GetLength()), Body)
412 Вызывает checkNoEntry()
415 Возвращает FIoBuffer()
```

<a id="sym-1424665"></a>

## UE::IoStore::CDNCacheStatusToString

Source/Runtime/Experimental/IoStore/OnDemand/Private/OnDemandHttpClient.cpp, строка 418 · function

```
const TCHAR * UE::IoStore::CDNCacheStatusToString(int8 Status)
```

AST · строки 418–425

```
420 Ветка препроцессора — #if UE_TRACK_CDN_HIT_STATUS
421   Возвращает Status > 0 ? TEXT("HIT") : Status == 0 ? TEXT("MISS") : TEXT("???")
422   Ветка препроцессора — #else
423     Возвращает TEXT("???")
```

<a id="sym-1424666"></a>

## UE::IoStore::MergeOverlappingRanges

Source/Runtime/Experimental/IoStore/OnDemand/Private/OnDemandHttpClient.cpp, строка 428 · function

```
bool UE::IoStore::MergeOverlappingRanges(FIoOffsetAndLength & MergeDst,const FIoOffsetAndLength & PotentialOverlap)
```

AST · строки 428–448

```
430 Объявляет — const uint64 DstLastByte = MergeDst.GetOffset() + MergeDst.GetLength();
431 Если (PotentialOverlap.GetOffset() <= DstLastByte)
433   Объявляет — const uint64 PotentialLastByte = PotentialOverlap.GetOffset() + PotentialOverlap.GetLength();
434   Если (DstLastByte > PotentialLastByte)
436     Возвращает true
439   Объявляет — const uint64 MergedLength = PotentialLastByte - MergeDst.GetOffset();
440   Вызывает MergeDst.SetLength(MergedLength)
442   Возвращает true
444 Иначе
446   Возвращает false
```

<a id="sym-1424667"></a>

## UE::IoStore::SortAndMergeRanges

Source/Runtime/Experimental/IoStore/OnDemand/Private/OnDemandHttpClient.cpp, строка 450 · function

```
TArray<FIoOffsetAndLength> UE::IoStore::SortAndMergeRanges(TArray<FIoOffsetAndLength> & RangesToMerge)
```

AST · строки 450–473

```
452 Если (!GHttpClientOptimizeRanges || RangesToMerge.IsEmpty())
454   Возвращает RangesToMerge
457 Вызывает RangesToMerge.Sort([](const FIoOffsetAndLength& LHS, const FIoOffsetAndLength& RHS) { return LHS.GetOffset() < RHS.GetOffset(); })
462 Объявляет — TArray<FIoOffsetAndLength> SortedRanges;
463 Вызывает SortedRanges.Add(RangesToMerge[0])
465 Цикл — for (int32 Index = 1; Index < RangesToMerge.Num(); ++Index)
467   Если (!MergeOverlappingRanges(SortedRanges.Last(), RangesToMerge[Index]))
469     Вызывает SortedRanges.Add(RangesToMerge[Index])
472 Возвращает SortedRanges
```

<a id="sym-1424668"></a>

## UE::IoStore::SortAndMergeRanges::__anon0530d23e0202

Source/Runtime/Experimental/IoStore/OnDemand/Private/OnDemandHttpClient.cpp, строка 458 · function

```
UE::IoStore::SortAndMergeRanges::__anon0530d23e0202(const FIoOffsetAndLength& LHS, const FIoOffsetAndLength& RHS)
```

Лямбда AST · строки 458–460

```
457 Захват лямбды — []
459 Возвращает LHS.GetOffset() < RHS.GetOffset()
```

<a id="sym-1424669"></a>

## UE::IoStore::LoadDefaultHttpCertificates

Source/Runtime/Experimental/IoStore/OnDemand/Private/OnDemandHttpClient.cpp, строка 475 · function

```
FIoStatus UE::IoStore::LoadDefaultHttpCertificates(bool & bWasLoaded)
```

AST · строки 475–541

```
477 Объявляет — using namespace UE::IoStore::HTTP;
479 Записывает в bWasLoaded значение false
481 Объявляет — static struct FDefaultCerts { FDefaultCerts(bool& bWasLoadedd) { bWasLoadedd = true; Status = FIoStatus::Ok; // The following config option is used when staging to copy root certs PEM const TCHAR* CertSection = TEXT("/Script/Engine.NetworkSettings"); const TCHAR* CertKey = TEXT("n.VerifyPeer"); bool bVerifyPeer = false; if (GConfig != nullptr) { GConfig->GetBool(CertSection, CertKey, bVerifyPeer, GEngineIni); } if (GUseSystemCaStore) { FCertRoots CaRoots(FMemoryView{}); if (CaRoots.IsValid()) { uint32 NumCerts = CaRoots.Num(); FCertRoots::SetDefault(MoveTemp(CaRoots)); UE_LOGF(LogIoStoreOnDemand, Display, "Loaded %u certificates from system", NumCerts); return; } } // Open the certs file IFileManager& Ifm = IFileManager::Get(); const FString PemPath = FPaths::EngineContentDir() / TEXT("Certificates/ThirdParty/cacert.pem"); TUniquePtr<FArchive> Reader(Ifm.CreateFileReader(*PemPath)); if (Reader.IsValid()) { // Buffer certificate data const uint64 Size = Reader->TotalSize(); FIoBuffer PemData(Size); FMutableMemoryView PemView = PemData.GetMutableView(); Reader->Serialize(PemView.GetData(), Size); // Load the certs FCertRoots CaRoots(PemData.GetView()); const uint32 NumCerts = CaRoots.Num(); FCertRoots::SetDefault(MoveTemp(CaRoots)); UE_LOGF(LogIoStoreOnDemand, Display, "Loaded %u certificates from '%ls'", NumCerts, *PemPath); } else if (bVerifyPeer) { Status = FIoStatusBuilder(EIoErrorCode::FileNotOpen) << TEXT("Failed to open certificates file '") << PemPath << TEXT("'"); } } FIoStatus Status; } DefaultCerts(bWasLoaded);
540 Возвращает DefaultCerts.Status
```

<a id="sym-1424670"></a>

## UE::IoStore::LoadDefaultHttpCertificates::FDefaultCerts::FDefaultCerts

Source/Runtime/Experimental/IoStore/OnDemand/Private/OnDemandHttpClient.cpp, строка 483 · function

```
UE::IoStore::LoadDefaultHttpCertificates::FDefaultCerts::FDefaultCerts(bool & bWasLoadedd)
```

AST · строки 483–535

```
485 Записывает в bWasLoadedd значение true
486 Записывает в Status значение FIoStatus::Ok
489 Объявляет — const TCHAR* CertSection = TEXT("/Script/Engine.NetworkSettings");
490 Объявляет — const TCHAR* CertKey = TEXT("n.VerifyPeer");
492 Объявляет — bool bVerifyPeer = false;
493 Если (GConfig != nullptr)
495   Вызывает GConfig->GetBool(CertSection, CertKey, bVerifyPeer, GEngineIni)
498 Если (GUseSystemCaStore)
500   Объявляет — FCertRoots CaRoots(FMemoryView{});
501   Если (CaRoots.IsValid())
503     Объявляет — uint32 NumCerts = CaRoots.Num();
504     Вызывает FCertRoots::SetDefault(MoveTemp(CaRoots))
505     Вызывает UE_LOGF(LogIoStoreOnDemand, Display, "Loaded %u certificates from system", NumCerts)
506     Завершает вызов без значения
511 Объявляет — IFileManager& Ifm = IFileManager::Get();
512 Объявляет — const FString PemPath = FPaths::EngineContentDir() / TEXT("Certificates/ThirdParty/cacert.pem");
513 Объявляет — TUniquePtr<FArchive> Reader(Ifm.CreateFileReader(*PemPath));
515 Если (Reader.IsValid())
518   Объявляет — const uint64 Size = Reader->TotalSize();
519   Объявляет — FIoBuffer PemData(Size);
520   Объявляет — FMutableMemoryView PemView = PemData.GetMutableView();
521   Вызывает Reader->Serialize(PemView.GetData(), Size)
524   Объявляет — FCertRoots CaRoots(PemData.GetView());
526   Объявляет — const uint32 NumCerts = CaRoots.Num();
527   Вызывает FCertRoots::SetDefault(MoveTemp(CaRoots))
529   Вызывает UE_LOGF(LogIoStoreOnDemand, Display, "Loaded %u certificates from '%ls'", NumCerts, *PemPath)
531 Иначе
531   Если (bVerifyPeer)
533     Записывает в Status значение FIoStatusBuilder(EIoErrorCode::FileNotOpen) << TEXT("Failed to open certificates file '") << PemPath << TEXT("'")
```

<a id="sym-1424671"></a>

## UE::IoStore::GenerateTicketId

Source/Runtime/Experimental/IoStore/OnDemand/Private/OnDemandHttpClient.cpp, строка 551 · function

```
FMultiEndpointHttpClient::FHttpTicketId UE::IoStore::GenerateTicketId()
```

AST · строки 551–565

```
553 Объявляет — static std::atomic<FMultiEndpointHttpClient::FHttpTicketId> NextFreeId = 1;
555 Объявляет — FMultiEndpointHttpClient::FHttpTicketId NewId = 0;
559 Тело цикла — do
561   Записывает в NewId значение NextFreeId++
559 Условие продолжения — (NewId == 0)
564 Возвращает NewId
```

<a id="sym-1424672"></a>

## UE::IoStore::FMultiEndpointHttpClient::FRequest::GetTotalRangeLength

Source/Runtime/Experimental/IoStore/OnDemand/Private/OnDemandHttpClient.cpp, строка 569 · function

```
uint64 UE::IoStore::FMultiEndpointHttpClient::FRequest::GetTotalRangeLength() const
```

Границы Ctags · строки 569–582

```
571 Объявляет — uint64 TotalLength = 0;
573 Перебор — for (const FIoOffsetAndLength& Range : Ranges)
575   Если (Range.IsValid())
577     Обновляет TotalLength операцией += с Range.GetLength()
581 Возвращает TotalLength
```

<a id="sym-1424673"></a>

## UE::IoStore::FMultiEndpointHttpClient::FRequest::BuildRangeHeaderValue

Source/Runtime/Experimental/IoStore/OnDemand/Private/OnDemandHttpClient.cpp, строка 584 · function

```
bool UE::IoStore::FMultiEndpointHttpClient::FRequest::BuildRangeHeaderValue(FAnsiStringBuilderBase & OutString) const
```

Границы Ctags · строки 584–605

```
586 Записывает в OutString значение "bytes="
588 Объявляет — bool bHasAddedRange = false;
590 Перебор — for (const FIoOffsetAndLength& Range : Ranges)
592   Если (Range.IsValid())
594     Если (bHasAddedRange)
596       Операция — OutString << ","
599     Операция — OutString << Range.GetOffset() << "-" << (Range.GetOffset() + Range.GetLength() - 1)
600     Записывает в bHasAddedRange значение true
604 Возвращает bHasAddedRange
```

<a id="sym-1424674"></a>

## UE::IoStore::FMultiEndpointHttpClient::FMultiEndpointHttpClient

Source/Runtime/Experimental/IoStore/OnDemand/Private/OnDemandHttpClient.cpp, строка 609 · function

```
UE::IoStore::FMultiEndpointHttpClient::FMultiEndpointHttpClient(const FMultiEndpointHttpClientConfig & InConfig)
```

AST · строки 609–613

```
610 Инициализирует — : Config(InConfig)
612 Вызывает EventLoop.SetFailTimeout(Config.TimeoutMs)
```

<a id="sym-1424675"></a>

## UE::IoStore::FMultiEndpointHttpClient::~FMultiEndpointHttpClient

Source/Runtime/Experimental/IoStore/OnDemand/Private/OnDemandHttpClient.cpp, строка 615 · function

```
UE::IoStore::FMultiEndpointHttpClient::~FMultiEndpointHttpClient()
```

AST · строки 615–619

```
617 Вызывает checkf(EventLoop.IsIdle(), TEXT("FMultiEndpointHttpClient still has active requests on shutdown"))
618 Вызывает check(TicketLookupMap.IsEmpty())
```

<a id="sym-1424676"></a>

## UE::IoStore::FMultiEndpointHttpClient::Create

Source/Runtime/Experimental/IoStore/OnDemand/Private/OnDemandHttpClient.cpp, строка 621 · function

```
TUniquePtr<FMultiEndpointHttpClient> UE::IoStore::FMultiEndpointHttpClient::Create(const FMultiEndpointHttpClientConfig & Config)
```

AST · строки 621–624

```
623 Возвращает TUniquePtr<FMultiEndpointHttpClient>(new FMultiEndpointHttpClient(Config))
```

<a id="sym-1424677"></a>

## UE::IoStore::FMultiEndpointHttpClient::Get

Source/Runtime/Experimental/IoStore/OnDemand/Private/OnDemandHttpClient.cpp, строка 626 · function

```
TIoStatusOr<FMultiEndpointHttpClientResponse> UE::IoStore::FMultiEndpointHttpClient::Get(FAnsiStringView Url,const FMultiEndpointHttpClientConfig & Config)
```

AST · строки 626–695

```
628 Объявляет — using namespace UE::IoStore::HTTP;
630 Объявляет — FEventLoop::FRequestParams Params = FEventLoop::FRequestParams { .bAutoRedirect = Config.Redirects == EHttpRedirects::Follow, .HttpVersion = (GIaxHttpVersion == 2) ? EHttpVersion::Two : EHttpVersion::One, };
635 Если (Params.HttpVersion == EHttpVersion::Two)
637   Записывает в Params.VerifyCert значение FCertRoots::Default()
640 Объявляет — FEventLoop Loop;
641 Объявляет — FIoBuffer Body;
642 Объявляет — TStringBuilder<128> Reason;
643 Объявляет — HTTP::FTicketPerf::FSample PerfSample;
644 Объявляет — uint32 StatusCode = 0;
646 Объявляет — const uint32 MaxAttempts = Config.MaxRetryCount == -1 ? 3u : static_cast<uint32>(Config.MaxRetryCount);
647 Цикл — for (uint32 Attempt = 0; Attempt <= MaxAttempts; ++Attempt)
649   Вызывает Loop.Send(Loop.Request("GET", Url, &Params), [&Body, &Reason, &PerfSample, &StatusCode](const FTicketStatus& Status) { if (Status.GetId() == FTicketStatus::EId::Response) { Status.GetResponse().SetDestination(&Body); StatusCode = Status.GetResponse().GetStatusCode(); PerfSample = Status.GetPerf().GetSample(); return; } if (Status.GetId() == FTicketStatus::EId::Content) { PerfSample = Status.GetPerf().GetSample(); } if (Status.GetId() == FTicketStatus::EId::Error) { Reason << Status.GetError().Reason; } })
670   Цикл с условием — while (Loop.Tick(-1))
675   Если (IsHttpStatusOk(StatusCode))
677     Объявляет — FMultiEndpointHttpClientResponse Response { .Body = FResponseBody(MoveTemp(Body)), .Sample = PerfSample, .StatusCode = StatusCode, .RetryCount = Attempt, };
685     Возвращает Response
689 Если (Reason.Len() == 0)
691   Операция — Reason << TEXT("StatusCode: ") << StatusCode
694 Возвращает FIoStatus(EIoErrorCode::ReadError, Reason.ToView())
```

<a id="sym-1424678"></a>

## UE::IoStore::FMultiEndpointHttpClient::Get::__anon0530d23e0302

Source/Runtime/Experimental/IoStore/OnDemand/Private/OnDemandHttpClient.cpp, строка 650 · function

```
UE::IoStore::FMultiEndpointHttpClient::Get::__anon0530d23e0302(const FTicketStatus& Status)
```

Лямбда AST · строки 650–668

```
649 Захват лямбды — [&Body, &Reason, &PerfSample, &StatusCode]
651 Если (Status.GetId() == FTicketStatus::EId::Response)
653   Вызывает Status.GetResponse().SetDestination(&Body)
654   Записывает в StatusCode значение Status.GetResponse().GetStatusCode()
655   Записывает в PerfSample значение Status.GetPerf().GetSample()
656   Завершает вызов без значения
659 Если (Status.GetId() == FTicketStatus::EId::Content)
661   Записывает в PerfSample значение Status.GetPerf().GetSample()
664 Если (Status.GetId() == FTicketStatus::EId::Error)
666   Операция — Reason << Status.GetError().Reason
```

<a id="sym-1424679"></a>

## UE::IoStore::FMultiEndpointHttpClient::Get

Source/Runtime/Experimental/IoStore/OnDemand/Private/OnDemandHttpClient.cpp, строка 697 · function

```
FMultiEndpointHttpClient::FHttpTicketId UE::IoStore::FMultiEndpointHttpClient::Get(const FOnDemandHostGroup & HostGroup,FAnsiStringView RelativeUrl,FOnHttpResponse && OnResponse)
```

AST · строки 697–700

```
699 Возвращает Get(HostGroup, RelativeUrl, TArray<FIoOffsetAndLength>(), MoveTemp(OnResponse))
```

<a id="sym-1424680"></a>

## UE::IoStore::FMultiEndpointHttpClient::Get

Source/Runtime/Experimental/IoStore/OnDemand/Private/OnDemandHttpClient.cpp, строка 702 · function

```
FMultiEndpointHttpClient::FHttpTicketId UE::IoStore::FMultiEndpointHttpClient::Get(const FOnDemandHostGroup & HostGroup,FAnsiStringView RelativeUrl,TArray<FIoOffsetAndLength> && ChunkRanges,FOnHttpResponse && OnResponse)
```

AST · строки 702–705

```
704 Возвращает Get(HostGroup, RelativeUrl, MoveTemp(ChunkRanges), TArray<FAnsiString>(), EMultiEndpointRequestFlags::None, MoveTemp(OnResponse))
```

<a id="sym-1424681"></a>

## UE::IoStore::FMultiEndpointHttpClient::Get

Source/Runtime/Experimental/IoStore/OnDemand/Private/OnDemandHttpClient.cpp, строка 707 · function

```
FMultiEndpointHttpClient::FHttpTicketId UE::IoStore::FMultiEndpointHttpClient::Get(const FOnDemandHostGroup & HostGroup,FAnsiStringView RelativeUrl,TArray<FIoOffsetAndLength> && ChunkRanges,TArray<FAnsiString> && Headers,EMultiEndpointRequestFlags Flags,FOnHttpResponse && OnResponse)
```

AST · строки 707–732

```
715 Объявляет — FConnection& Connection = GetConnection(HostGroup);
717 Объявляет — TArray<FIoOffsetAndLength> SortedRanged = SortAndMergeRanges(ChunkRanges);
719 Объявляет — FHttpTicketId TicketId = IssueRequest(FRequest { .OnResponse = MoveTemp(OnResponse), .RequestHeaders = MoveTemp(Headers), .RelativeUrl = FAnsiString(RelativeUrl), .Ranges = MoveTemp(SortedRanged), .Connection = Connection, .StartTime = FPlatformTime::Cycles64(), .Host = Connection.CurrentHost, .Flags = Flags });
731 Возвращает TicketId
```

<a id="sym-1424682"></a>

## UE::IoStore::FMultiEndpointHttpClient::Tick

Source/Runtime/Experimental/IoStore/OnDemand/Private/OnDemandHttpClient.cpp, строка 734 · function

```
bool UE::IoStore::FMultiEndpointHttpClient::Tick(int32 WaitTimeMs,uint32 MaxKiBPerSecond)
```

AST · строки 734–761

```
736 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(FMultiEndpointHttpClient::Tick)
737 Вызывает EventLoop.Throttle(MaxKiBPerSecond)
739 Объявляет — const uint32 TicketCount = EventLoop.Tick(WaitTimeMs);
741 Вызывает ProcessFailedRequests()
742 Вызывает ProcessRetryAttempts(TicketCount)
744 Объявляет — const bool bIsIdle = EventLoop.IsIdle();
745 Если (bIsIdle)
748   Перебор — for (TUniquePtr<FConnection>& Connection : Connections)
750     Цикл — for (int32 Idx = 0, Count = Connection->Pools.Num(); Idx < Count; ++Idx)
752       Если (Idx != Connection->CurrentHost)
754         Вызывает Connection->Pools[Idx].Reset()
760 Возвращает bIsIdle == false
```

<a id="sym-1424683"></a>

## UE::IoStore::FMultiEndpointHttpClient::CancelRequest

Source/Runtime/Experimental/IoStore/OnDemand/Private/OnDemandHttpClient.cpp, строка 763 · function

```
void UE::IoStore::FMultiEndpointHttpClient::CancelRequest(FHttpTicketId TicketId)
```

AST · строки 763–788

```
765 Если (TicketId == 0)
767   Завершает вызов без значения
770 Объявляет — UE::TUniqueLock _(TicketLookupMutex);
775 Если (FTicketInfo* Ticket = TicketLookupMap.Find(TicketId))
777   Записывает в Ticket->bCancelRequested значение true
779   Если (Ticket->HttpTicket != 0)
781     Ветка препроцессора — #if !NO_LOGGING
782       Вызывает UE_LOGF(LogHttpIoDispatcher, Verbose, "Canceling FHttpTicketId %u with FTicket: %llu", TicketId, Ticket->HttpTicket)
785     Вызывает EventLoop.Cancel(Ticket->HttpTicket)
```

<a id="sym-1424684"></a>

## UE::IoStore::FMultiEndpointHttpClient::UpdateConnections

Source/Runtime/Experimental/IoStore/OnDemand/Private/OnDemandHttpClient.cpp, строка 790 · function

```
void UE::IoStore::FMultiEndpointHttpClient::UpdateConnections()
```

AST · строки 790–808

```
792 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(FMultiEndpointHttpClient::UpdateConnections)
794 Перебор — for (TUniquePtr<FConnection>& Connection : Connections)
796   Вызывает check(Connection.IsValid())
798   Записывает в Connection->CurrentHost значение Connection->HostGroup.PrimaryHostIndex()
800   Если (Connection->CurrentHost != INDEX_NONE)
802     Если (Connection->Pools[Connection->CurrentHost].IsValid() == false)
804       Записывает в Connection->Pools[Connection->CurrentHost] значение CreateConnection(Connection->HostGroup.PrimaryHost())
```

<a id="sym-1424685"></a>

## UE::IoStore::FMultiEndpointHttpClient::GetHttpStats

Source/Runtime/Experimental/IoStore/OnDemand/Private/OnDemandHttpClient.cpp, строка 810 · function

```
void UE::IoStore::FMultiEndpointHttpClient::GetHttpStats(FOnDemandHttpStats & Out) const
```

AST · строки 810–832

```
812 Объявляет — using namespace HTTP;
814 Операция — struct FLoopHttpStats : public IOnDemandInternalHttpStats { static_assert(SAMPLE_COUNT == FLoopPerf::RecvBucketCount); virtual uint32 GetRecvKiBps() const { return Perf.GetRecvKiBps(); } virtual void GetRecvKiBps(uint32 (&Out)[SAMPLE_COUNT]) const { return Perf.GetRecvKiBps(Out); } virtual uint32 GetTotalRecvKiB() const { return Perf.GetTotalRecvKiB(); } virtual uint32 GetTimeToFirstByteMs() const { return Perf.GetTimeToFirstByteMs(); } FLoopPerf Perf; }
825 Если (!Out.Internal.IsValid())
827   Записывает в Out.Internal значение MakeUnique<FLoopHttpStats>()
830 Объявляет — auto* HttpStats = static_cast<FLoopHttpStats*>(Out.Internal.Get());
831 Вызывает EventLoop.SamplePerf(HttpStats->Perf)
```

<a id="sym-1424686"></a>

## UE::IoStore::FMultiEndpointHttpClient::GetHttpStats::FLoopHttpStats::GetRecvKiBps

Source/Runtime/Experimental/IoStore/OnDemand/Private/OnDemandHttpClient.cpp, строка 818 · function

```
uint32 UE::IoStore::FMultiEndpointHttpClient::GetHttpStats::FLoopHttpStats::GetRecvKiBps() const
```

Возвращает результат Perf.GetRecvKiBps без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 818–818

```
818 Возвращает Perf.GetRecvKiBps()
```

<a id="sym-1424687"></a>

## UE::IoStore::FMultiEndpointHttpClient::GetHttpStats::FLoopHttpStats::GetRecvKiBps

Source/Runtime/Experimental/IoStore/OnDemand/Private/OnDemandHttpClient.cpp, строка 819 · function

```
void UE::IoStore::FMultiEndpointHttpClient::GetHttpStats::FLoopHttpStats::GetRecvKiBps(uint32 (& Out)[SAMPLE_COUNT]) const
```

Возвращает результат Perf.GetRecvKiBps с аргументами Out. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 819–819

```
819 Возвращает Perf.GetRecvKiBps(Out)
```

<a id="sym-1424688"></a>

## UE::IoStore::FMultiEndpointHttpClient::GetHttpStats::FLoopHttpStats::GetTotalRecvKiB

Source/Runtime/Experimental/IoStore/OnDemand/Private/OnDemandHttpClient.cpp, строка 820 · function

```
uint32 UE::IoStore::FMultiEndpointHttpClient::GetHttpStats::FLoopHttpStats::GetTotalRecvKiB() const
```

Возвращает результат Perf.GetTotalRecvKiB без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 820–820

```
820 Возвращает Perf.GetTotalRecvKiB()
```

<a id="sym-1424689"></a>

## UE::IoStore::FMultiEndpointHttpClient::GetHttpStats::FLoopHttpStats::GetTimeToFirstByteMs

Source/Runtime/Experimental/IoStore/OnDemand/Private/OnDemandHttpClient.cpp, строка 821 · function

```
uint32 UE::IoStore::FMultiEndpointHttpClient::GetHttpStats::FLoopHttpStats::GetTimeToFirstByteMs() const
```

Возвращает результат Perf.GetTimeToFirstByteMs без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 821–821

```
821 Возвращает Perf.GetTimeToFirstByteMs()
```

<a id="sym-1424690"></a>

## UE::IoStore::FMultiEndpointHttpClient::IssueRequest

Source/Runtime/Experimental/IoStore/OnDemand/Private/OnDemandHttpClient.cpp, строка 834 · function

```
FMultiEndpointHttpClient::FHttpTicketId UE::IoStore::FMultiEndpointHttpClient::IssueRequest(FRequest && Request)
```

AST · строки 834–1014

```
836 Объявляет — using namespace UE::IoStore::HTTP;
838 Если (Request.Connection.CurrentHost == INDEX_NONE)
842   Вызывает FailedRequests.Emplace(MoveTemp(Request))
844   Возвращает 0
847 Вызывает check(Request.Connection.HostGroup.IsEmpty() == false)
848 Вызывает check(Request.Connection.Pools[Request.Connection.CurrentHost].IsValid())
850 Объявляет — FAnsiStringView Url = Request.RelativeUrl;
851 Объявляет — FConnectionPool& ConnectionPool = *Request.Connection.Pools[Request.Connection.CurrentHost];
853 Объявляет — FEventLoop::FRequestParams RequestParams = FEventLoop::FRequestParams { .ContentSizeEst = (uint32)Request.GetTotalRangeLength(), // TODO - Safer cast? .bAutoRedirect = Config.Redirects == EHttpRedirects::Follow, .bAllowChunked = Config.bAllowChunkedTransfer };
860 Объявляет — UE::IoStore::HTTP::FRequest HttpRequest = EventLoop.Get(Url, ConnectionPool, &RequestParams);
862 Ветка препроцессора — #if UE_TRACK_CDN_HIT_STATUS
863   Вызывает HttpRequest.Header("pragma", "akamai-x-cache-on")
866 Вызывает check(Request.RequestHeaders.IsEmpty() || ((Request.RequestHeaders.Num() % 2) == 0))
867 Если (!Request.RequestHeaders.IsEmpty())
869   Цикл — for (int32 Idx = 0; Idx < Request.RequestHeaders.Num(); Idx += 2)
871     Вызывает HttpRequest.Header(Request.RequestHeaders[Idx], Request.RequestHeaders[Idx + 1])
875 Если (GAllowRangeRequests)
877   Объявляет — TAnsiStringBuilder<128> HeaderValue;
879   Если (Request.BuildRangeHeaderValue(HeaderValue))
881     Вызывает HttpRequest.Header(ANSITEXTVIEW("range"), *HeaderValue)
886 Если (Request.TicketId == 0)
888   Записывает в Request.TicketId значение GenerateTicketId()
891 Объявляет — FHttpTicketId RequestId = Request.TicketId;
893 Объявляет — auto HttpSink = [this, Request = MoveTemp(Request)](const FTicketStatus& TicketStatus) mutable { bool bCompleted = false; bool bCanceled = false; bool bError = false; switch (TicketStatus.GetId()) { case FTicketStatus::EId::Response: { FResponse& HttpResponse = TicketStatus.GetResponse(); Request.StatusCode = HttpResponse.GetStatusCode(); Request.bIsChunkedTransfer = HttpResponse.GetContentLength() == -1; if(Request.Ranges.Num() > 1) { Request.MultiRangeBoundary = ParseMultiRangeBoundary(HttpResponse); // TODO - Only do this is we sent multi-range? } if (EnumHasAnyFlags(Request.Flags, EMultiEndpointRequestFlags::ResponseHeaders)) { Request.ResponseHeaders.Empty(16); HttpResponse.ReadHeaders([&Request] (FAnsiStringView Key, FAnsiStringView Value) { //TODO: Can we get all headers in one buffer? Request.ResponseHeaders.Add(FAnsiString(Key)); Request.ResponseHeaders.Add(FAnsiString(Value)); return true; }); } if (IsHttpStatusOk(Request.StatusCode)) { Request.CDNCacheStatus = TrackCdnCacheStats(HttpResponse); } else { Request.ResponseMessage = FString(HttpResponse.GetStatusMessage().TrimEnd()); } // Returns true if the response has no content, i.e. 204, 205 and 304 bCompleted = TicketStatus.IsComplete(); if (!bCompleted) { HttpResponse.SetDestination(Request.bIsChunkedTransfer == false ? &Request.Body : &Request.Chunk); } break; } case FTicketStatus::EId::Content: { bCompleted = true; if (Request.bIsChunkedTransfer) { // If the current chunk size is zero that means all the chunks have been transfered and FRequest::Body should be complete bCompleted = Request.Chunk.GetSize() == 0; if (!bCompleted) { if (IsHttpStatusOk(Request.StatusCode) || Config.bResponseBodyOnError) { // Could consider using FRequest::Range to presize FRequest::Body and copy the chunks // into it rather than resizing each time. Request.Body = JoinIoBuffers(Request.Body, Request.Chunk); } } } break; } case FTicketStatus::EId::Cancelled: { bCompleted = bCanceled = true; break; } case FTicketStatus::EId::Error: { bCompleted = bError = true; break; } default: { checkNoReentry(); bCompleted = bCanceled = true; UE_LOGF(LogHttpIoDispatcher, Error, "Unexpected HTTP ticket status"); break; } } // The callback is triggered multiple times, i.e. first the response and then the content if (!bCompleted) { return; } // Only retry if there was a connection error or a server error bool bRetry = false; if (!bCanceled && (bError || IsHttpServerError(Request.StatusCode))) { bRetry = Request.RetryCount < GetRetryLimitForRequest(Request); } if (bRetry) { #if DO_CHECK Request.SinkCounter++; #endif RetryRequest(MoveTemp(Request)); } else { CompleteRequest(MoveTemp(Request), TicketStatus); } };
1005 Объявляет — FTicket RequestTicket = EventLoop.Send(MoveTemp(HttpRequest), MoveTemp(HttpSink));
1006 Вызывает check(RequestTicket != 0)
1009 Объявляет — UE::TUniqueLock _(TicketLookupMutex);
1010 Вызывает TicketLookupMap.Add(RequestId, FTicketInfo{ .HttpTicket = RequestTicket})
1013 Возвращает RequestId
```

<a id="sym-1424691"></a>

## UE::IoStore::FMultiEndpointHttpClient::IssueRequest::__anon0530d23e0402

Source/Runtime/Experimental/IoStore/OnDemand/Private/OnDemandHttpClient.cpp, строка 894 · function

```
UE::IoStore::FMultiEndpointHttpClient::IssueRequest::__anon0530d23e0402(const FTicketStatus& TicketStatus)
```

Лямбда AST · строки 894–1003

```
893 Захват лямбды — [this, Request = MoveTemp(Request)]
895 Объявляет — bool bCompleted = false;
896 Объявляет — bool bCanceled = false;
897 Объявляет — bool bError = false;
899 Выбор ветви — switch (TicketStatus.GetId())
901   Ветка FTicketStatus::EId::Response
903     Объявляет — FResponse& HttpResponse = TicketStatus.GetResponse();
904     Записывает в Request.StatusCode значение HttpResponse.GetStatusCode()
905     Записывает в Request.bIsChunkedTransfer значение HttpResponse.GetContentLength() == -1
907     Если (Request.Ranges.Num() > 1)
909       Записывает в Request.MultiRangeBoundary значение ParseMultiRangeBoundary(HttpResponse)
912     Если (EnumHasAnyFlags(Request.Flags, EMultiEndpointRequestFlags::ResponseHeaders))
914       Вызывает Request.ResponseHeaders.Empty(16)
915       Вызывает HttpResponse.ReadHeaders([&Request] (FAnsiStringView Key, FAnsiStringView Value) { //TODO: Can we get all headers in one buffer? Request.ResponseHeaders.Add(FAnsiString(Key)); Request.ResponseHeaders.Add(FAnsiString(Value)); return true; })
924     Если (IsHttpStatusOk(Request.StatusCode))
926       Записывает в Request.CDNCacheStatus значение TrackCdnCacheStats(HttpResponse)
928     Иначе
930       Записывает в Request.ResponseMessage значение FString(HttpResponse.GetStatusMessage().TrimEnd())
934     Записывает в bCompleted значение TicketStatus.IsComplete()
935     Если (!bCompleted)
937       Вызывает HttpResponse.SetDestination(Request.bIsChunkedTransfer == false ? &Request.Body : &Request.Chunk)
939     Выходит из ближайшего цикла или switch — break;
941   Ветка FTicketStatus::EId::Content
943     Записывает в bCompleted значение true
944     Если (Request.bIsChunkedTransfer)
947       Записывает в bCompleted значение Request.Chunk.GetSize() == 0
948       Если (!bCompleted)
950         Если (IsHttpStatusOk(Request.StatusCode) || Config.bResponseBodyOnError)
954           Записывает в Request.Body значение JoinIoBuffers(Request.Body, Request.Chunk)
958     Выходит из ближайшего цикла или switch — break;
960   Ветка FTicketStatus::EId::Cancelled
962     Записывает в bCompleted значение bCanceled = true
963     Выходит из ближайшего цикла или switch — break;
965   Ветка FTicketStatus::EId::Error
967     Записывает в bCompleted значение bError = true
968     Выходит из ближайшего цикла или switch — break;
970   Ветка default
972     Вызывает checkNoReentry()
973     Записывает в bCompleted значение bCanceled = true
974     Вызывает UE_LOGF(LogHttpIoDispatcher, Error, "Unexpected HTTP ticket status")
975     Выходит из ближайшего цикла или switch — break;
980 Если (!bCompleted)
982   Завершает вызов без значения
986 Объявляет — bool bRetry = false;
987 Если (!bCanceled && (bError || IsHttpServerError(Request.StatusCode)))
989   Записывает в bRetry значение Request.RetryCount < GetRetryLimitForRequest(Request)
992 Если (bRetry)
994   Ветка препроцессора — #if DO_CHECK
995     Операция — Request.SinkCounter++
997   Вызывает RetryRequest(MoveTemp(Request))
999 Иначе
1001   Вызывает CompleteRequest(MoveTemp(Request), TicketStatus)
```

<a id="sym-1424692"></a>

## UE::IoStore::FMultiEndpointHttpClient::IssueRequest::__anon0530d23e0402::__anon0530d23e0502

Source/Runtime/Experimental/IoStore/OnDemand/Private/OnDemandHttpClient.cpp, строка 916 · function

```
UE::IoStore::FMultiEndpointHttpClient::IssueRequest::__anon0530d23e0402::__anon0530d23e0502(FAnsiStringView Key, FAnsiStringView Value)
```

Лямбда AST · строки 916–921

```
915 Захват лямбды — [&Request]
918 Вызывает Request.ResponseHeaders.Add(FAnsiString(Key))
919 Вызывает Request.ResponseHeaders.Add(FAnsiString(Value))
920 Возвращает true
```

<a id="sym-1424693"></a>

## UE::IoStore::FMultiEndpointHttpClient::CompleteRequest

Source/Runtime/Experimental/IoStore/OnDemand/Private/OnDemandHttpClient.cpp, строка 1016 · function

```
void UE::IoStore::FMultiEndpointHttpClient::CompleteRequest(FRequest && Request,const UE::IoStore::HTTP::FTicketStatus & TicketStatus)
```

AST · строки 1016–1092

```
1018 Объявляет — using namespace UE::IoStore::HTTP;
1020 Ветка препроцессора — #if DO_CHECK
1021   Вызывает check(Request.SinkCounter == Request.RetryCount)
1024 Объявляет — FMultiEndpointHttpClientResponse Response { .Headers = MoveTemp(Request.ResponseHeaders), .StatusCode = Request.StatusCode, .RetryCount = Request.RetryCount, .HostIndex = Request.Host, .CDNCacheStatus = Request.CDNCacheStatus };
1033 Если (IsHttpStatusOk(Request.StatusCode) || Config.bResponseBodyOnError)
1035   Если (Request.StatusCode == 206)
1037     Если (Request.MultiRangeBoundary.Len() > 0)
1039       Если (FIoStatus Status = Response.Body.Parse(MoveTemp(Request.Body), Request.MultiRangeBoundary); !Status.IsOk())
1041         Записывает в Response.StatusCode значение 0
1042         Записывает в Response.Reason значение Status.ToString()
1047     Иначе
1050       Вызывает check(!Request.Ranges.IsEmpty())
1051       Записывает в Response.Body значение FResponseBody(MoveTemp(Request.Body), Request.Ranges[0])
1054   Иначе
1056     Записывает в Response.Body значение FResponseBody(MoveTemp(Request.Body))
1059 Иначе
1059   Если (Config.bResponseBodyOnError)
1061     Записывает в Response.Body значение FResponseBody(MoveTemp(Request.Body))
1064 Если (TicketStatus.GetId() == FTicketStatus::EId::Content)
1066   Записывает в Response.Sample значение TicketStatus.GetPerf().GetSample()
1069 Если (TicketStatus.GetId() == FTicketStatus::EId::Error)
1071   Записывает в Response.Reason значение WriteToString<128>(TicketStatus.GetError().Reason, TEXT(" ("), TicketStatus.GetError().Code, TEXT(")"))
1073 Иначе
1073   Если (TicketStatus.GetId() == FTicketStatus::EId::Cancelled)
1075     Записывает в Response.Reason значение TEXT("Canceled")
1076     Записывает в Response.bCanceled значение true
1078   Иначе
1078     Если (!Request.ResponseMessage.IsEmpty())
1080       Записывает в Response.Reason значение MoveTemp(Request.ResponseMessage)
1084 Объявляет — UE::TUniqueLock _(TicketLookupMutex);
1085 Вызывает TicketLookupMap.Remove(Request.TicketId)
1088 Вызывает Log(Response, Request)
1090 Объявляет — FOnHttpResponse OnResponse = MoveTemp(Request.OnResponse);
1091 Вызывает OnResponse(MoveTemp(Response))
```

<a id="sym-1424694"></a>

## UE::IoStore::FMultiEndpointHttpClient::RetryRequest

Source/Runtime/Experimental/IoStore/OnDemand/Private/OnDemandHttpClient.cpp, строка 1094 · function

```
void UE::IoStore::FMultiEndpointHttpClient::RetryRequest(FRequest && Request)
```

AST · строки 1094–1128

```
1096 Объявляет — FConnection& Connection = Request.Connection;
1099 Если (Request.RetryCount > 0 && Request.Host == Request.Connection.CurrentHost)
1101   Объявляет — FAnsiStringView HostUrl = Request.Connection.HostGroup.CycleHost(Connection.CurrentHost);
1102   Если (Connection.Pools[Connection.CurrentHost].IsValid() == false)
1104     Записывает в Connection.Pools[Connection.CurrentHost] значение CreateConnection(HostUrl)
1112 Объявляет — UE::TUniqueLock _(TicketLookupMutex);
1113 Если (FTicketInfo* TicketInfo = TicketLookupMap.Find(Request.TicketId))
1115   Записывает в TicketInfo->HttpTicket значение 0
1117 Иначе
1119   Вызывает checkNoEntry()
1123 Записывает в Request.StatusCode значение 0
1124 Операция — Request.RetryCount++
1125 Записывает в Request.Host значение Connection.CurrentHost
1126 Записывает в Request.Body значение FIoBuffer()
1127 Вызывает Retries.Emplace(MoveTemp(Request))
```

<a id="sym-1424695"></a>

## UE::IoStore::FMultiEndpointHttpClient::ProcessFailedRequests

Source/Runtime/Experimental/IoStore/OnDemand/Private/OnDemandHttpClient.cpp, строка 1130 · function

```
void UE::IoStore::FMultiEndpointHttpClient::ProcessFailedRequests()
```

AST · строки 1130–1156

```
1132 Если (FailedRequests.IsEmpty())
1134   Завершает вызов без значения
1137 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(FMultiEndpointHttpClient::ProcessFailedRequests)
1139 Перебор — for (FRequest& Request :FailedRequests)
1141   Ветка препроцессора — #if DO_CHECK
1142     Вызывает check(Request.SinkCounter == 0)
1145   Объявляет — FMultiEndpointHttpClientResponse Response { .Reason = TEXT("Hostgroup had no valid urls for the request") };
1150   Вызывает LogError(Request, Response.Reason)
1152   Вызывает Request.OnResponse(MoveTemp(Response))
1155 Вызывает FailedRequests.Empty()
```

<a id="sym-1424696"></a>

## UE::IoStore::FMultiEndpointHttpClient::ProcessRetryAttempts

Source/Runtime/Experimental/IoStore/OnDemand/Private/OnDemandHttpClient.cpp, строка 1158 · function

```
void UE::IoStore::FMultiEndpointHttpClient::ProcessRetryAttempts(uint32 TicketCount)
```

AST · строки 1158–1215

```
1160 Если (Retries.IsEmpty())
1162   Завершает вызов без значения
1165 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(FMultiEndpointHttpClient::ProcessRetryAttempts)
1167 Объявляет — auto IsTicketCanceled = [this](FHttpTicketId TicketId) -> bool { UE::TUniqueLock _(TicketLookupMutex); FTicketInfo* TicketInfo = TicketLookupMap.Find(TicketId); if (!ensureMsgf(TicketInfo != nullptr, TEXT("Could not find a valid FTicketInfo for FHttpTicketId %d"), TicketId)) { // I think we can survive at this point by assuming that the request just needs to be retried. return false; } checkf(TicketInfo->HttpTicket == 0, TEXT("FHttpTicketId %d is still in progress!"), TicketId); return TicketInfo->bCancelRequested; };
1182 Объявляет — const int32 RequestCount = FMath::Min(Retries.Num(), int32(HTTP::FEventLoop::MaxActiveTickets - TicketCount));
1183 Цикл — for (int32 Idx = 0; Idx < RequestCount; Idx++)
1185   Объявляет — FRequest& Request = Retries[Idx];
1187   Если (IsTicketCanceled(Request.TicketId) == false)
1189     Вызывает IssueRequest(MoveTemp(Request))
1191   Иначе
1193     Объявляет — FMultiEndpointHttpClientResponse Response { .Reason = TEXT("Canceled"), .StatusCode = Request.StatusCode, .RetryCount = Request.RetryCount - 1, // Reduce retry count by 1 as this retry attempt didn't really do anything .HostIndex = Request.Host, .bCanceled = true, .CDNCacheStatus = Request.CDNCacheStatus };
1205     Объявляет — UE::TUniqueLock _(TicketLookupMutex);
1206     Вызывает TicketLookupMap.Remove(Request.TicketId)
1209     Объявляет — FOnHttpResponse OnResponse = MoveTemp(Request.OnResponse);
1210     Вызывает OnResponse(MoveTemp(Response))
1214 Вызывает Retries.RemoveAtSwap(0, RequestCount)
```

<a id="sym-1424697"></a>

## UE::IoStore::FMultiEndpointHttpClient::ProcessRetryAttempts::__anon0530d23e0602

Source/Runtime/Experimental/IoStore/OnDemand/Private/OnDemandHttpClient.cpp, строка 1168 · function

```
bool UE::IoStore::FMultiEndpointHttpClient::ProcessRetryAttempts::__anon0530d23e0602(FHttpTicketId TicketId)
```

Лямбда AST · строки 1168–1180

```
1167 Захват лямбды — [this]
1169 Объявляет — UE::TUniqueLock _(TicketLookupMutex);
1171 Объявляет — FTicketInfo* TicketInfo = TicketLookupMap.Find(TicketId);
1172 Если (!ensureMsgf(TicketInfo != nullptr, TEXT("Could not find a valid FTicketInfo for FHttpTicketId %d"), TicketId))
1175   Возвращает false
1178 Вызывает checkf(TicketInfo->HttpTicket == 0, TEXT("FHttpTicketId %d is still in progress!"), TicketId)
1179 Возвращает TicketInfo->bCancelRequested
```

<a id="sym-1424698"></a>

## UE::IoStore::FMultiEndpointHttpClient::CreateConnection

Source/Runtime/Experimental/IoStore/OnDemand/Private/OnDemandHttpClient.cpp, строка 1217 · function

```
TUniquePtr<HTTP::FConnectionPool> UE::IoStore::FMultiEndpointHttpClient::CreateConnection(FAnsiStringView HostUrl) const
```

AST · строки 1217–1251

```
1219 Объявляет — using namespace HTTP;
1221 Объявляет — FConnectionPool::FParams Params;
1222 Вызывает ensure(Params.SetHostFromUrl(HostUrl) >= 0)
1224 Если (Config.ReceiveBufferSize >= 0)
1226   Записывает в Params.RecvBufSize значение Config.ReceiveBufferSize
1229 Если (Config.SendBufferSize >= 0)
1231   Записывает в Params.SendBufSize значение Config.SendBufferSize
1234 Объявляет — bool bUseHttpTwo = (GIaxHttpVersion == 2);
1235 Обновляет bUseHttpTwo операцией &= с HostUrl.StartsWith("https://")
1236 Записывает в Params.HttpVersion значение bUseHttpTwo ? EHttpVersion::Two : EHttpVersion::One
1238 Если (Params.HttpVersion == EHttpVersion::Two)
1240   Записывает в Params.ConnectionCount значение 1
1241   Записывает в Params.VerifyCert значение HTTP::FCertRoots::Default()
1242   Записывает в Params.MaxInflight значение HTTP::FEventLoop::MaxActiveTickets
1244 Иначе
1246   Записывает в Params.ConnectionCount значение uint16(Config.MaxConnectionCount)
1247   Записывает в Params.MaxInflight значение (uint8)FMath::Clamp(GIaxHttpOneRequestsPerConnection, 1, MAX_uint8)
1250 Возвращает MakeUnique<HTTP::FConnectionPool>(Params)
```

<a id="sym-1424699"></a>

## UE::IoStore::FMultiEndpointHttpClient::GetConnection

Source/Runtime/Experimental/IoStore/OnDemand/Private/OnDemandHttpClient.cpp, строка 1253 · function

```
FMultiEndpointHttpClient::FConnection & UE::IoStore::FMultiEndpointHttpClient::GetConnection(const FOnDemandHostGroup & HostGroup)
```

Границы Ctags · строки 1253–1278

```
1255 Перебор — for (TUniquePtr<FConnection>& Conn : Connections)
1257   Вызывает check(Conn.IsValid())
1258   Если (Conn->HostGroup == HostGroup)
1260     Возвращает *Conn
1264 Объявляет — FConnection& Conn = *Connections.Emplace_GetRef(new FConnection { .HostGroup = HostGroup, });
1269 Вызывает Conn.Pools.SetNum(HostGroup.Hosts().Num())
1270 Записывает в Conn.CurrentHost значение HostGroup.PrimaryHostIndex()
1272 Если (Conn.CurrentHost != INDEX_NONE)
1274   Записывает в Conn.Pools[Conn.CurrentHost] значение CreateConnection(HostGroup.PrimaryHost())
1277 Возвращает Conn
```

<a id="sym-1424700"></a>

## UE::IoStore::FMultiEndpointHttpClient::FindConnection

Source/Runtime/Experimental/IoStore/OnDemand/Private/OnDemandHttpClient.cpp, строка 1280 · function

```
FMultiEndpointHttpClient::FConnection * UE::IoStore::FMultiEndpointHttpClient::FindConnection(const FOnDemandHostGroup & HostGroup)
```

AST · строки 1280–1292

```
1282 Перебор — for (TUniquePtr<FConnection>& Conn : Connections)
1284   Вызывает check(Conn.IsValid())
1285   Если (Conn->HostGroup == HostGroup)
1287     Возвращает Conn.Get()
1291 Возвращает nullptr
```

<a id="sym-1424701"></a>

## UE::IoStore::FMultiEndpointHttpClient::GetRetryLimitForRequest

Source/Runtime/Experimental/IoStore/OnDemand/Private/OnDemandHttpClient.cpp, строка 1294 · function

```
uint32 UE::IoStore::FMultiEndpointHttpClient::GetRetryLimitForRequest(const FRequest & Request) const
```

AST · строки 1294–1297

```
1296 Возвращает Config.MaxRetryCount == -1 ? Request.Connection.HostGroup.Hosts().Num() : Config.MaxRetryCount
```

<a id="sym-1424702"></a>

## UE::IoStore::FMultiEndpointHttpClient::Log

Source/Runtime/Experimental/IoStore/OnDemand/Private/OnDemandHttpClient.cpp, строка 1299 · function

```
void UE::IoStore::FMultiEndpointHttpClient::Log(const FMultiEndpointHttpClientResponse & Response,const FRequest & Request) const
```

AST с фрагментами · строки 1299–1343

```
1301 Ветка препроцессора — #if !NO_LOGGING
1303   Объявляет — using namespace UE::IoStore::HTTP;
1305   Объявляет — ELogVerbosity::Type Verbosity = ELogVerbosity::VeryVerbose;
1307   Если (GIaxWarnOnFailure && !IsHttpStatusOk(Response.StatusCode) && !Response.bCanceled)
1309     Записывает в Verbosity значение ELogVerbosity::Type::Warning
1312   Если (LogHttpIoDispatcher.IsSuppressed(Verbosity))
1314     Завершает вызов без значения
1317   Объявляет — const uint32 DurationMs = Response.Sample.GetTotalMs();
1318   Объявляет — const uint64 Size = Response.Body.GetSize() >> 10;
1320   Объявляет — TStringBuilder<256> Reason;
1321   Если (!Response.Reason.IsEmpty())
1323     Операция — Reason << TEXT(" ") << Response.Reason
1325   Иначе
1325     Если (Response.bCanceled)
1327       Операция — Reason << TEXT(" Canceled")
1330   Вызывает FMsg::Logf(__FILE__, __LINE__, LogHttpIoDispatcher.GetCategoryName(), Verbosity, TEXT("http-%3u: %5dms %5" UINT64_FMT "KiB [%4s] %s (Attempt %u/%u)%s"), Response.StatusCode, DurationMs, Size, CDNCacheStatusToString(Request.CDNCacheStatus), WriteToString<512>(Request.Connection.HostGroup.Host(Request.Host), Request.RelativeUrl).ToString(), Request.RetryCount, GetRetryLimitForRequest(Request), *Reason )
```

<a id="sym-1424703"></a>

## UE::IoStore::FMultiEndpointHttpClient::LogError

Source/Runtime/Experimental/IoStore/OnDemand/Private/OnDemandHttpClient.cpp, строка 1345 · function

```
void UE::IoStore::FMultiEndpointHttpClient::LogError(const FRequest & Request,const FString & ErrorReason) const
```

AST · строки 1345–1349

```
1348 Вызывает UE_LOGF(LogHttpIoDispatcher, Error, "http-  0:     0ms      0KiB [ ???] %hs (Attempt 0/0) %ls", *Request.RelativeUrl, *ErrorReason)
```

<a id="sym-1424704"></a>

## UE::IoStore::LoadDefaultHttpCertificates

Source/Runtime/Experimental/IoStore/OnDemand/Private/OnDemandHttpClient.h, строка 32 · prototype

```
FIoStatus UE::IoStore::LoadDefaultHttpCertificates(bool & bWasLoaded)
```

[Разбор связанной реализации](symbols-1425.md#sym-1424669)

<a id="sym-1424705"></a>

## UE::IoStore::IsHttpStatusOk

Source/Runtime/Experimental/IoStore/OnDemand/Private/OnDemandHttpClient.h, строка 35 · function

```
bool UE::IoStore::IsHttpStatusOk(uint32 StatusCode)
```

AST · строки 35–38

```
37 Возвращает StatusCode >= 200 && StatusCode < 300
```

<a id="sym-1424706"></a>

## UE::IoStore::IsHttpServerError

Source/Runtime/Experimental/IoStore/OnDemand/Private/OnDemandHttpClient.h, строка 41 · function

```
bool UE::IoStore::IsHttpServerError(uint32 StatusCode)
```

AST · строки 41–44

```
43 Возвращает StatusCode >= 500 && StatusCode < 600
```

<a id="sym-1424707"></a>

## UE::IoStore::ENUM_CLASS_FLAGS

Source/Runtime/Experimental/IoStore/OnDemand/Private/OnDemandHttpClient.h, строка 75 · prototype

```
UE::IoStore::ENUM_CLASS_FLAGS(EMultiEndpointRequestFlags)
```

[Одноимённые определения макроса](macros.md#macro-508)

<a id="sym-1424708"></a>

## UE::IoStore::FResponseBody::FResponseBody

Source/Runtime/Experimental/IoStore/OnDemand/Private/OnDemandHttpClient.h, строка 80 · prototype

```
UE::IoStore::FResponseBody::FResponseBody()
```

Явное объявление · строки 80–80

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1424709"></a>

## UE::IoStore::FResponseBody::FResponseBody

Source/Runtime/Experimental/IoStore/OnDemand/Private/OnDemandHttpClient.h, строка 82 · function

```
UE::IoStore::FResponseBody::FResponseBody(const FIoBuffer & InBody)
```

AST · строки 82–85

```
83 Инициализирует — : Body(InBody)
84 Пустое тело функции.
```

<a id="sym-1424710"></a>

## UE::IoStore::FResponseBody::FResponseBody

Source/Runtime/Experimental/IoStore/OnDemand/Private/OnDemandHttpClient.h, строка 87 · function

```
UE::IoStore::FResponseBody::FResponseBody(FIoBuffer && InBody)
```

AST · строки 87–90

```
88 Инициализирует — : Body(MoveTemp(InBody))
89 Пустое тело функции.
```

<a id="sym-1424711"></a>

## UE::IoStore::FResponseBody::FResponseBody

Source/Runtime/Experimental/IoStore/OnDemand/Private/OnDemandHttpClient.h, строка 92 · prototype

```
UE::IoStore::FResponseBody::FResponseBody(FIoBuffer && InBody,const FIoOffsetAndLength & Range)
```

[Разбор связанной реализации](symbols-1425.md#sym-1424662)

<a id="sym-1424712"></a>

## UE::IoStore::FResponseBody::Parse

Source/Runtime/Experimental/IoStore/OnDemand/Private/OnDemandHttpClient.h, строка 94 · prototype

```
FIoStatus UE::IoStore::FResponseBody::Parse(FIoBuffer && Body,FAnsiStringView Boundary)
```

[Разбор связанной реализации](symbols-1425.md#sym-1424663)

<a id="sym-1424713"></a>

## UE::IoStore::FResponseBody::GetSize

Source/Runtime/Experimental/IoStore/OnDemand/Private/OnDemandHttpClient.h, строка 103 · function

```
uint64 UE::IoStore::FResponseBody::GetSize() const
```

Возвращает результат Body.GetSize без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 103–106

```
105 Возвращает Body.GetSize()
```

<a id="sym-1424714"></a>

## UE::IoStore::FResponseBody::GetBody

Source/Runtime/Experimental/IoStore/OnDemand/Private/OnDemandHttpClient.h, строка 114 · function

```
FIoBuffer UE::IoStore::FResponseBody::GetBody() const
```

AST · строки 114–117

```
116 Возвращает Body
```

<a id="sym-1424715"></a>

## UE::IoStore::FResponseBody::GetData

Source/Runtime/Experimental/IoStore/OnDemand/Private/OnDemandHttpClient.h, строка 124 · prototype

```
FIoBuffer UE::IoStore::FResponseBody::GetData(const FIoOffsetAndLength & Range) const
```

[Разбор связанной реализации](symbols-1425.md#sym-1424664)

Комментарий исходника

```
Returns a view of the data for the given range.

The requested range must be within the ranges for the initial request.
```

<a id="sym-1424716"></a>

## UE::IoStore::FResponseBody::Reset

Source/Runtime/Experimental/IoStore/OnDemand/Private/OnDemandHttpClient.h, строка 128 · function

```
void UE::IoStore::FResponseBody::Reset()
```

AST · строки 128–132

```
130 Записывает в Body значение FIoBuffer()
131 Вызывает DataRanges.Empty()
```

<a id="sym-1424717"></a>

## UE::IoStore::FMultiEndpointHttpClientResponse::IsOk

Source/Runtime/Experimental/IoStore/OnDemand/Private/OnDemandHttpClient.h, строка 156 · function

```
bool UE::IoStore::FMultiEndpointHttpClientResponse::IsOk() const
```

Возвращает результат IsHttpStatusOk с аргументами StatusCode. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 156–159

```
158 Возвращает IsHttpStatusOk(StatusCode)
```

<a id="sym-1424718"></a>

## UE::IoStore::FMultiEndpointHttpClientResponse::IsCanceled

Source/Runtime/Experimental/IoStore/OnDemand/Private/OnDemandHttpClient.h, строка 161 · function

```
bool UE::IoStore::FMultiEndpointHttpClientResponse::IsCanceled() const
```

AST · строки 161–164

```
163 Возвращает bCanceled
```

<a id="sym-1424719"></a>

## UE::IoStore::FMultiEndpointHttpClient::UE_NONCOPYABLE

Source/Runtime/Experimental/IoStore/OnDemand/Private/OnDemandHttpClient.h, строка 191 · prototype

```
UE::IoStore::FMultiEndpointHttpClient::UE_NONCOPYABLE(FMultiEndpointHttpClient)
```

[Одноимённые определения макроса](macros.md#macro-1969)

<a id="sym-1424720"></a>

## UE::IoStore::FMultiEndpointHttpClient::~FMultiEndpointHttpClient

Source/Runtime/Experimental/IoStore/OnDemand/Private/OnDemandHttpClient.h, строка 196 · prototype

```
UE::IoStore::FMultiEndpointHttpClient::~FMultiEndpointHttpClient()
```

[Разбор связанной реализации](symbols-1425.md#sym-1424675)

<a id="sym-1424721"></a>

## UE::IoStore::FMultiEndpointHttpClient::Create

Source/Runtime/Experimental/IoStore/OnDemand/Private/OnDemandHttpClient.h, строка 198 · prototype

```
TUniquePtr<FMultiEndpointHttpClient> UE::IoStore::FMultiEndpointHttpClient::Create(const FMultiEndpointHttpClientConfig & Config)
```

[Разбор связанной реализации](symbols-1425.md#sym-1424676)

<a id="sym-1424722"></a>

## UE::IoStore::FMultiEndpointHttpClient::Get

Source/Runtime/Experimental/IoStore/OnDemand/Private/OnDemandHttpClient.h, строка 201 · prototype

```
TIoStatusOr<FMultiEndpointHttpClientResponse> UE::IoStore::FMultiEndpointHttpClient::Get(FAnsiStringView Url,const FMultiEndpointHttpClientConfig & Config)
```

[Разбор связанной реализации](symbols-1425.md#sym-1424677)

Комментарий исходника

```
Blocking method
```

<a id="sym-1424723"></a>

## UE::IoStore::FMultiEndpointHttpClient::Get

Source/Runtime/Experimental/IoStore/OnDemand/Private/OnDemandHttpClient.h, строка 203 · prototype

```
FHttpTicketId UE::IoStore::FMultiEndpointHttpClient::Get(const FOnDemandHostGroup & HostGroup,FAnsiStringView RelativeUrl,FOnHttpResponse && OnResponse)
```

[Разбор связанной реализации](symbols-1425.md#sym-1424679)

<a id="sym-1424724"></a>

## UE::IoStore::FMultiEndpointHttpClient::Get

Source/Runtime/Experimental/IoStore/OnDemand/Private/OnDemandHttpClient.h, строка 204 · prototype

```
FHttpTicketId UE::IoStore::FMultiEndpointHttpClient::Get(const FOnDemandHostGroup & HostGroup,FAnsiStringView RelativeUrl,TArray<FIoOffsetAndLength> && ChunkRanges,FOnHttpResponse && OnResponse)
```

[Разбор связанной реализации](symbols-1425.md#sym-1424680)

<a id="sym-1424725"></a>

## UE::IoStore::FMultiEndpointHttpClient::Get

Source/Runtime/Experimental/IoStore/OnDemand/Private/OnDemandHttpClient.h, строка 205 · prototype

```
FHttpTicketId UE::IoStore::FMultiEndpointHttpClient::Get(const FOnDemandHostGroup & HostGroup,FAnsiStringView RelativeUrl,TArray<FIoOffsetAndLength> && ChunkRanges,TArray<FAnsiString> && Headers,EMultiEndpointRequestFlags Flags,FOnHttpResponse && OnResponse)
```

[Разбор связанной реализации](symbols-1425.md#sym-1424681)

<a id="sym-1424726"></a>

## UE::IoStore::FMultiEndpointHttpClient::Tick

Source/Runtime/Experimental/IoStore/OnDemand/Private/OnDemandHttpClient.h, строка 216 · prototype

```
bool UE::IoStore::FMultiEndpointHttpClient::Tick(int32 WaitTimeMs,uint32 MaxKiBPerSecond)
```

[Разбор связанной реализации](symbols-1425.md#sym-1424682)

Комментарий исходника

```
Process the underlying http client.

@param WaitTimeMs		How long (in milliseconds) should the underlying http client wait for poll events before returning.
@param MaxKiBPerSecond	The max amount of bandwidth that the underlying http client should use per second. A value of
						zero indicates that the bandwidth use should not be capped.

@return True if the client still has work pending and more Tick calls will be needed, false if all work has been completed.
```

<a id="sym-1424727"></a>

## UE::IoStore::FMultiEndpointHttpClient::Tick

Source/Runtime/Experimental/IoStore/OnDemand/Private/OnDemandHttpClient.h, строка 217 · function

```
bool UE::IoStore::FMultiEndpointHttpClient::Tick()
```

Возвращает результат Tick с аргументами -1, 0. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 217–220

```
219 Возвращает Tick(-1, 0)
```

<a id="sym-1424728"></a>

## UE::IoStore::FMultiEndpointHttpClient::CancelRequest

Source/Runtime/Experimental/IoStore/OnDemand/Private/OnDemandHttpClient.h, строка 222 · prototype

```
void UE::IoStore::FMultiEndpointHttpClient::CancelRequest(FHttpTicketId TicketId)
```

[Разбор связанной реализации](symbols-1425.md#sym-1424683)

<a id="sym-1424729"></a>

## UE::IoStore::FMultiEndpointHttpClient::UpdateConnections

Source/Runtime/Experimental/IoStore/OnDemand/Private/OnDemandHttpClient.h, строка 224 · prototype

```
void UE::IoStore::FMultiEndpointHttpClient::UpdateConnections()
```

[Разбор связанной реализации](symbols-1425.md#sym-1424684)

<a id="sym-1424730"></a>

## UE::IoStore::FMultiEndpointHttpClient::GetHttpStats

Source/Runtime/Experimental/IoStore/OnDemand/Private/OnDemandHttpClient.h, строка 230 · prototype

```
void UE::IoStore::FMultiEndpointHttpClient::GetHttpStats(FOnDemandHttpStats & Out) const
```

[Разбор связанной реализации](symbols-1425.md#sym-1424685)

Комментарий исходника

```
Samples the underlying http client for performance statistics and stores them in the provided FOnDemandHttpStats.
Can be called from any thread, not just the http thread.
```

<a id="sym-1424731"></a>

## UE::IoStore::FMultiEndpointHttpClient::FRequest::GetTotalRangeLength

Source/Runtime/Experimental/IoStore/OnDemand/Private/OnDemandHttpClient.h, строка 275 · prototype

```
uint64 UE::IoStore::FMultiEndpointHttpClient::FRequest::GetTotalRangeLength() const
```

[Разбор связанной реализации](symbols-1425.md#sym-1424672)

Комментарий исходника

```
Returns the total length of all the ranges in the provided request
```

<a id="sym-1424732"></a>

## UE::IoStore::FMultiEndpointHttpClient::FRequest::BuildRangeHeaderValue

Source/Runtime/Experimental/IoStore/OnDemand/Private/OnDemandHttpClient.h, строка 281 · prototype

```
bool UE::IoStore::FMultiEndpointHttpClient::FRequest::BuildRangeHeaderValue(FAnsiStringBuilderBase & OutString) const
```

[Разбор связанной реализации](symbols-1425.md#sym-1424673)

Комментарий исходника

```
Builds the value for a http 'range' header based on the ranges from the provided request.
Returns true if a valid range exists and false if not.
```

<a id="sym-1424733"></a>

## UE::IoStore::FMultiEndpointHttpClient::FMultiEndpointHttpClient

Source/Runtime/Experimental/IoStore/OnDemand/Private/OnDemandHttpClient.h, строка 284 · prototype

```
UE::IoStore::FMultiEndpointHttpClient::FMultiEndpointHttpClient(const FMultiEndpointHttpClientConfig & Config)
```

[Разбор связанной реализации](symbols-1425.md#sym-1424674)

<a id="sym-1424734"></a>

## UE::IoStore::FMultiEndpointHttpClient::IssueRequest

Source/Runtime/Experimental/IoStore/OnDemand/Private/OnDemandHttpClient.h, строка 286 · prototype

```
FHttpTicketId UE::IoStore::FMultiEndpointHttpClient::IssueRequest(FRequest && Request)
```

[Разбор связанной реализации](symbols-1425.md#sym-1424690)

<a id="sym-1424735"></a>

## UE::IoStore::FMultiEndpointHttpClient::CompleteRequest

Source/Runtime/Experimental/IoStore/OnDemand/Private/OnDemandHttpClient.h, строка 287 · prototype

```
void UE::IoStore::FMultiEndpointHttpClient::CompleteRequest(FRequest && Request,const UE::IoStore::HTTP::FTicketStatus & TicketStatus)
```

[Разбор связанной реализации](symbols-1425.md#sym-1424693)

<a id="sym-1424736"></a>

## UE::IoStore::FMultiEndpointHttpClient::RetryRequest

Source/Runtime/Experimental/IoStore/OnDemand/Private/OnDemandHttpClient.h, строка 288 · prototype

```
void UE::IoStore::FMultiEndpointHttpClient::RetryRequest(FRequest && Request)
```

[Разбор связанной реализации](symbols-1425.md#sym-1424694)

<a id="sym-1424737"></a>

## UE::IoStore::FMultiEndpointHttpClient::ProcessFailedRequests

Source/Runtime/Experimental/IoStore/OnDemand/Private/OnDemandHttpClient.h, строка 290 · prototype

```
void UE::IoStore::FMultiEndpointHttpClient::ProcessFailedRequests()
```

[Разбор связанной реализации](symbols-1425.md#sym-1424695)

<a id="sym-1424738"></a>

## UE::IoStore::FMultiEndpointHttpClient::ProcessRetryAttempts

Source/Runtime/Experimental/IoStore/OnDemand/Private/OnDemandHttpClient.h, строка 291 · prototype

```
void UE::IoStore::FMultiEndpointHttpClient::ProcessRetryAttempts(uint32 TicketCount)
```

[Разбор связанной реализации](symbols-1425.md#sym-1424696)

<a id="sym-1424739"></a>

## UE::IoStore::FMultiEndpointHttpClient::CreateConnection

Source/Runtime/Experimental/IoStore/OnDemand/Private/OnDemandHttpClient.h, строка 293 · prototype

```
TUniquePtr<HTTP::FConnectionPool> UE::IoStore::FMultiEndpointHttpClient::CreateConnection(FAnsiStringView HostUrl) const
```

[Разбор связанной реализации](symbols-1425.md#sym-1424698)

<a id="sym-1424740"></a>

## UE::IoStore::FMultiEndpointHttpClient::GetConnection

Source/Runtime/Experimental/IoStore/OnDemand/Private/OnDemandHttpClient.h, строка 294 · prototype

```
FConnection & UE::IoStore::FMultiEndpointHttpClient::GetConnection(const FOnDemandHostGroup & HostGroup)
```

[Разбор связанной реализации](symbols-1425.md#sym-1424699)

<a id="sym-1424741"></a>

## UE::IoStore::FMultiEndpointHttpClient::FindConnection

Source/Runtime/Experimental/IoStore/OnDemand/Private/OnDemandHttpClient.h, строка 295 · prototype

```
FConnection * UE::IoStore::FMultiEndpointHttpClient::FindConnection(const FOnDemandHostGroup & HostGroup)
```

[Разбор связанной реализации](symbols-1425.md#sym-1424700)

<a id="sym-1424742"></a>

## UE::IoStore::FMultiEndpointHttpClient::GetRetryLimitForRequest

Source/Runtime/Experimental/IoStore/OnDemand/Private/OnDemandHttpClient.h, строка 297 · prototype

```
uint32 UE::IoStore::FMultiEndpointHttpClient::GetRetryLimitForRequest(const FRequest & Request) const
```

[Разбор связанной реализации](symbols-1425.md#sym-1424701)

<a id="sym-1424743"></a>

## UE::IoStore::FMultiEndpointHttpClient::Log

Source/Runtime/Experimental/IoStore/OnDemand/Private/OnDemandHttpClient.h, строка 299 · prototype

```
void UE::IoStore::FMultiEndpointHttpClient::Log(const FMultiEndpointHttpClientResponse & Response,const FRequest & Request) const
```

[Разбор связанной реализации](symbols-1425.md#sym-1424702)

<a id="sym-1424744"></a>

## UE::IoStore::FMultiEndpointHttpClient::LogError

Source/Runtime/Experimental/IoStore/OnDemand/Private/OnDemandHttpClient.h, строка 300 · prototype

```
void UE::IoStore::FMultiEndpointHttpClient::LogError(const FRequest & Request,const FString & ErrorReason) const
```

[Разбор связанной реализации](symbols-1425.md#sym-1424703)

<a id="sym-1424745"></a>

## LexToString

Source/Runtime/Experimental/IoStore/OnDemand/Private/OnDemandHttpIoDispacher.cpp, строка 62 · function

```
const TCHAR * LexToString(EThreadPriority Priority)
```

AST · строки 62–84

```
64 Выбор ветви — switch (Priority)
66   Ветка EThreadPriority::TPri_Normal
67     Возвращает TEXT("TPri_Normal")
68   Ветка EThreadPriority::TPri_AboveNormal
69     Возвращает TEXT("TPri_AboveNormal")
70   Ветка EThreadPriority::TPri_BelowNormal
71     Возвращает TEXT("TPri_BelowNormal")
72   Ветка EThreadPriority::TPri_Highest
73     Возвращает TEXT("TPri_Highest")
74   Ветка EThreadPriority::TPri_Lowest
75     Возвращает TEXT("TPri_Lowest")
76   Ветка EThreadPriority::TPri_SlightlyBelowNormal
77     Возвращает TEXT("TPri_SlightlyBelowNormal")
78   Ветка EThreadPriority::TPri_TimeCritical
79     Возвращает TEXT("TPri_TimeCritical")
80   Ветка EThreadPriority::TPri_Num
81   Ветка default
82     Возвращает TEXT("TPri_Undefined")
83 Операция — ;
```

<a id="sym-1424746"></a>

## FConsoleCommandUnregister::operator ()

Source/Runtime/Experimental/IoStore/OnDemand/Private/OnDemandHttpIoDispacher.cpp, строка 88 · function

```
void FConsoleCommandUnregister::operator ()(IConsoleCommand * ConsoleCommandPtr) const
```

AST · строки 88–91

```
90 Вызывает IConsoleManager::Get().UnregisterConsoleObject(ConsoleCommandPtr)
```

<a id="sym-1424747"></a>

## UE::IoStore::ENUM_CLASS_FLAGS

Source/Runtime/Experimental/IoStore/OnDemand/Private/OnDemandHttpIoDispacher.cpp, строка 108 · prototype

```
UE::IoStore::ENUM_CLASS_FLAGS(EHttpRequestTypeFilter)
```

[Одноимённые определения макроса](macros.md#macro-508)

<a id="sym-1424748"></a>

## UE::IoStore::DECLARE_MULTICAST_DELEGATE

Source/Runtime/Experimental/IoStore/OnDemand/Private/OnDemandHttpIoDispacher.cpp, строка 111 · prototype

```
UE::IoStore::DECLARE_MULTICAST_DELEGATE(FOnRecreateHttpClient)
```

Явное объявление · строки 111–111

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnRecreateHttpClient). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:23  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void())
```

<a id="sym-1424749"></a>

## UE::IoStore::OnHttpClientCVarChanged

Source/Runtime/Experimental/IoStore/OnDemand/Private/OnDemandHttpIoDispacher.cpp, строка 115 · function

```
void UE::IoStore::OnHttpClientCVarChanged(IConsoleVariable * CVar)
```

AST · строки 115–124

```
117 Если (ensure(CVar != nullptr))
119   Объявляет — const FString CVarName = IConsoleManager::Get().FindConsoleObjectName(CVar);
120   Вызывает UE_LOGFMT(LogIas, Log, "Existing http client config invalidated as cvar '{0}' has changed", CVarName)
122   Вызывает OnRecreateHttpClient.Broadcast()
```

<a id="sym-1424750"></a>

## UE::IoStore::CalculateRequestQueueLengthMax

Source/Runtime/Experimental/IoStore/OnDemand/Private/OnDemandHttpIoDispacher.cpp, строка 391 · function

```
int32 UE::IoStore::CalculateRequestQueueLengthMax()
```

AST · строки 391–401

```
396 Объявляет — int32 ConnNum = (GIaxHttpVersion == 2) ? 1 : GIasHttpConnectionCount;
397 Объявляет — int32 InflightNum = (GIaxHttpVersion == 2) ? GIaxHttpMaxInflight : GIaxHttpOneRequestsPerConnection;
398 Объявляет — int32 Value = FMath::Max((ConnNum * InflightNum) + 2, 1);
400 Возвращает FMath::Min(Value, int32(HTTP::FEventLoop::MaxActiveTickets))
```

<a id="sym-1424751"></a>

## UE::IoStore::GetHttpRateLimitKiBPerSecond

Source/Runtime/Experimental/IoStore/OnDemand/Private/OnDemandHttpIoDispacher.cpp, строка 408 · function

```
int32 UE::IoStore::GetHttpRateLimitKiBPerSecond()
```

AST · строки 408–418

```
410 Ветка препроцессора — #if UE_ALLOW_DISABLE_HTTP_LIMITS
411   Если (GIasHttpNoRateLimits)
413     Возвращает 0
417 Возвращает (GUseDownlinkBandwidthManager && FDownlinkBandwidthManager::HasValueEnforcementPassed()) ? DLBWHttpRateLimitKiBPerSecond.load() : GIasHttpRateLimitKiBPerSecond
```

<a id="sym-1424752"></a>

## UE::IoStore::HttpIoDispatcher::FRequestErrorSimulator::FRequestErrorSimulator

Source/Runtime/Experimental/IoStore/OnDemand/Private/OnDemandHttpIoDispacher.cpp, строка 440 · function

```
UE::IoStore::HttpIoDispatcher::FRequestErrorSimulator::FRequestErrorSimulator()
```

AST · строки 440–444

```
442 Вызывает SimulateError.Bind(TEXT("iax.HttpErrorChance"), TEXT("Chance that a request will fail with an error (0-100%) and optional request type filter [IAD/IAS/All]. By default the request filter will be set to All."))
443 Вызывает SimulateInvalidUrl.Bind(TEXT("iax.InvalidUrlChance"), TEXT("Chance that a url for a GET request will be invalid (0-100%) and optional request type filter [IAD/IAS/All]. By default the request filter will be set to All."))
```

<a id="sym-1424753"></a>

## UE::IoStore::HttpIoDispatcher::FRequestErrorSimulator::~FRequestErrorSimulator

Source/Runtime/Experimental/IoStore/OnDemand/Private/OnDemandHttpIoDispacher.cpp, строка 446 · prototype

```
UE::IoStore::HttpIoDispatcher::FRequestErrorSimulator::~FRequestErrorSimulator()
```

Явное объявление · строки 446–446

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1424754"></a>

## UE::IoStore::HttpIoDispatcher::FRequestErrorSimulator::ShouldSimulateError

Source/Runtime/Experimental/IoStore/OnDemand/Private/OnDemandHttpIoDispacher.cpp, строка 448 · function

```
bool UE::IoStore::HttpIoDispatcher::FRequestErrorSimulator::ShouldSimulateError(EHttpRequestType RequestType)
```

Возвращает результат SimulateError.TriggerForRequestType с аргументами RequestType. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 448–451

```
450 Возвращает SimulateError.TriggerForRequestType(RequestType)
```

<a id="sym-1424755"></a>

## UE::IoStore::HttpIoDispatcher::FRequestErrorSimulator::ShouldSimulateInvalidUrl

Source/Runtime/Experimental/IoStore/OnDemand/Private/OnDemandHttpIoDispacher.cpp, строка 453 · function

```
bool UE::IoStore::HttpIoDispatcher::FRequestErrorSimulator::ShouldSimulateInvalidUrl(EHttpRequestType RequestType)
```

Возвращает результат SimulateInvalidUrl.TriggerForRequestType с аргументами RequestType. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 453–456

```
455 Возвращает SimulateInvalidUrl.TriggerForRequestType(RequestType)
```

<a id="sym-1424756"></a>

## UE::IoStore::HttpIoDispatcher::FRequestErrorSimulator::FChance::Bind

Source/Runtime/Experimental/IoStore/OnDemand/Private/OnDemandHttpIoDispacher.cpp, строка 462 · function

```
void UE::IoStore::HttpIoDispatcher::FRequestErrorSimulator::FChance::Bind(const TCHAR * Name,const TCHAR * HelpTip)
```

AST · строки 462–468

```
464 Записывает в ConsoleCommandHandle значение FConsoleCommandPtr(IConsoleManager::Get().RegisterConsoleCommand( Name, HelpTip, FConsoleCommandWithArgsAndOutputDeviceDelegate::CreateRaw(this, &FChance::OnSet), ECVF_Default))
```

<a id="sym-1424757"></a>

## UE::IoStore::HttpIoDispatcher::FRequestErrorSimulator::FChance::TriggerForRequestType

Source/Runtime/Experimental/IoStore/OnDemand/Private/OnDemandHttpIoDispacher.cpp, строка 470 · function

```
bool UE::IoStore::HttpIoDispatcher::FRequestErrorSimulator::FChance::TriggerForRequestType(EHttpRequestType RequestType)
```

AST · строки 470–483

```
472 Если (Chance <= 0.0f)
474   Возвращает false
477 Если (!EnumHasAnyFlags(Filter, ToFilter(RequestType)))
479   Возвращает false
482 Возвращает (FMath::FRand() * 100.0f) < Chance
```

<a id="sym-1424758"></a>

## UE::IoStore::HttpIoDispatcher::FRequestErrorSimulator::FChance::ToFilter

Source/Runtime/Experimental/IoStore/OnDemand/Private/OnDemandHttpIoDispacher.cpp, строка 495 · function

```
ERequestFilter UE::IoStore::HttpIoDispatcher::FRequestErrorSimulator::FChance::ToFilter(EHttpRequestType Type)
```

AST · строки 495–507

```
497 Выбор ветви — switch (Type)
499   Ветка EHttpRequestType::Installed
500     Возвращает ERequestFilter::Installed
501   Ветка EHttpRequestType::Streaming
502     Возвращает ERequestFilter::Streaming
503   Ветка default
504     Вызывает checkNoEntry()
505     Возвращает ERequestFilter::All
```

<a id="sym-1424759"></a>

## UE::IoStore::HttpIoDispatcher::FRequestErrorSimulator::FChance::OnSet

Source/Runtime/Experimental/IoStore/OnDemand/Private/OnDemandHttpIoDispacher.cpp, строка 509 · function

```
void UE::IoStore::HttpIoDispatcher::FRequestErrorSimulator::FChance::OnSet(const TArray<FString> & Args,FOutputDevice & Ar)
```

AST · строки 509–532

```
511 Если (Args.Num() < 1 || Args.Num() > 2)
513   Вызывает UE_CVAR_ERROR_LOG(TEXT("Invalid args! Expected '<command> [chance (float)] [IAD/IAS/All (string)]'"))
514   Завершает вызов без значения
517 Объявляет — float ParsedChance = 0.0f;
518 Если (!LexTryParseString(ParsedChance, *Args[0]) || ParsedChance < 0.0f || ParsedChance > 100.0f)
520   Вызывает UE_CVAR_ERROR_LOG(TEXT("Invalid arg!, first arg should be a number between 0.0 and 100.0"))
521   Завершает вызов без значения
524 Объявляет — ERequestFilter ParsedFilter = ParseFilter(Args, Ar);
525 Если (ParsedFilter == ERequestFilter::Invalid)
527   Завершает вызов без значения
530 Записывает в Chance значение ParsedChance
531 Записывает в Filter значение ParsedFilter
```

<a id="sym-1424760"></a>

## UE::IoStore::HttpIoDispatcher::FRequestErrorSimulator::FChance::ParseFilter

Source/Runtime/Experimental/IoStore/OnDemand/Private/OnDemandHttpIoDispacher.cpp, строка 534 · function

```
ERequestFilter UE::IoStore::HttpIoDispatcher::FRequestErrorSimulator::FChance::ParseFilter(const TArray<FString> & Args,FOutputDevice & Ar)
```

AST · строки 534–558

```
536 Если (Args.Num() == 2)
538   Если (Args[1] == TEXT("IAD"))
540     Возвращает ERequestFilter::Installed
542   Иначе
542     Если (Args[1] == TEXT("IAS"))
544       Возвращает ERequestFilter::Streaming
546     Иначе
546       Если (Args[1] == TEXT("All"))
548         Возвращает ERequestFilter::All
550       Иначе
552         Вызывает UE_CVAR_ERROR_LOG(TEXT("Unrecognized arg!, filter arg should be [IAD/IAS/All]"))
553         Возвращает ERequestFilter::Invalid
557 Возвращает ERequestFilter::All
```

<a id="sym-1424761"></a>

## UE::IoStore::HttpIoDispatcher::FCancellationToken::FCancellationToken

Source/Runtime/Experimental/IoStore/OnDemand/Private/OnDemandHttpIoDispacher.cpp, строка 578 · function

```
UE::IoStore::HttpIoDispatcher::FCancellationToken::FCancellationToken(FMultiEndpointHttpClient & InClient,FMultiEndpointHttpClient::FHttpTicketId InTicketId)
```

AST · строки 578–582

```
579 Инициализирует — : Client(InClient) , TicketId(InTicketId)
581 Пустое тело функции.
```

<a id="sym-1424762"></a>

## UE::IoStore::HttpIoDispatcher::FCancellationToken::~FCancellationToken

Source/Runtime/Experimental/IoStore/OnDemand/Private/OnDemandHttpIoDispacher.cpp, строка 584 · function

```
UE::IoStore::HttpIoDispatcher::FCancellationToken::~FCancellationToken()
```

AST · строки 584–590

```
586 Если (TicketId != 0)
588   Вызывает Client.CancelRequest(TicketId)
```

<a id="sym-1424763"></a>

## UE::IoStore::HttpIoDispatcher::FCancellationToken::OnRequestCompleted

Source/Runtime/Experimental/IoStore/OnDemand/Private/OnDemandHttpIoDispacher.cpp, строка 592 · function

```
void UE::IoStore::HttpIoDispatcher::FCancellationToken::OnRequestCompleted()
```

Выполняет присваивание TicketId из 0. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 592–595

```
594 Записывает в TicketId значение 0
```

<a id="sym-1424764"></a>

## UE::IoStore::HttpIoDispatcher::GetCacheKey

Source/Runtime/Experimental/IoStore/OnDemand/Private/OnDemandHttpIoDispacher.cpp, строка 603 · function

```
FIoHash UE::IoStore::HttpIoDispatcher::GetCacheKey(const FIoHash & ChunkHash,const FIoHttpRange & Range)
```

AST · строки 603–610

```
605 Объявляет — FIoHashBuilder HashBuilder;
606 Вызывает HashBuilder.Update(ChunkHash.GetBytes(), sizeof(FIoHash::ByteArray))
607 Вызывает HashBuilder.Update(&Range, sizeof(FIoHttpRange))
609 Возвращает HashBuilder.Finalize()
```

<a id="sym-1424765"></a>

## UE::IoStore::HttpIoDispatcher::GetCacheKey

Source/Runtime/Experimental/IoStore/OnDemand/Private/OnDemandHttpIoDispacher.cpp, строка 613 · function

```
FIoHash UE::IoStore::HttpIoDispatcher::GetCacheKey(const FName & HostGroup,const FIoRelativeUrl Url,const FIoHttpHeaders & Headers,const FIoHttpOptions & Options)
```

AST · строки 613–634

```
615 Объявляет — FIoHashBuilder HashBuilder;
617 Объявляет — TCHAR NameString[NAME_SIZE];
618 Объявляет — const uint32 NameLength = HostGroup.GetPlainNameString(NameString);
619 Вызывает HashBuilder.Update(NameString, NameLength * sizeof(TCHAR))
620 Вызывает HashBuilder.Update(Url.ToString(), Url.Len() * sizeof(FIoRelativeUrl::ElementType))
622 Объявляет — TConstArrayView<FAnsiString> HeadersView = Headers.ToArrayView();
623 Вызывает check(HeadersView.IsEmpty() || ((HeadersView.Num() % 2) == 0))
624 Цикл — for (int32 Idx = 0; Idx < HeadersView.Num(); Idx += 2)
626   Объявляет — const FAnsiString Name = HeadersView[Idx];
627   Объявляет — const FAnsiString Value = HeadersView[Idx + 1];
628   Вызывает HashBuilder.Update(*Name, Name.Len())
629   Вызывает HashBuilder.Update(*Value, Value.Len())
632 Вызывает HashBuilder.Update(&Options.GetRange(), sizeof(FIoHttpRange))
633 Возвращает HashBuilder.Finalize()
```

<a id="sym-1424766"></a>

## UE::IoStore::HttpIoDispatcher::ENUM_CLASS_FLAGS

Source/Runtime/Experimental/IoStore/OnDemand/Private/OnDemandHttpIoDispacher.cpp, строка 660 · prototype

```
UE::IoStore::HttpIoDispatcher::ENUM_CLASS_FLAGS(EHttpRequestFlags)
```

[Одноимённые определения макроса](macros.md#macro-508)

<a id="sym-1424767"></a>

## UE::IoStore::HttpIoDispatcher::FHttpRequest::GetHttpRequestType

Source/Runtime/Experimental/IoStore/OnDemand/Private/OnDemandHttpIoDispacher.cpp, строка 672 · function

```
EHttpRequestType UE::IoStore::HttpIoDispatcher::FHttpRequest::GetHttpRequestType() const
```

AST · строки 672–672

```
672 Возвращает Options.GetCategory() == 1 ? EHttpRequestType::Installed : EHttpRequestType::Streaming
```

<a id="sym-1424768"></a>

## UE::IoStore::HttpIoDispatcher::FHttpRequest::GetStatus

Source/Runtime/Experimental/IoStore/OnDemand/Private/OnDemandHttpIoDispacher.cpp, строка 673 · function

```
EIoErrorCode UE::IoStore::HttpIoDispatcher::FHttpRequest::GetStatus() const
```

Возвращает результат CompletionStatus.load с аргументами std::memory_order_acquire. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 673–673

```
673 Возвращает CompletionStatus.load(std::memory_order_acquire)
```

<a id="sym-1424769"></a>

## UE::IoStore::HttpIoDispatcher::FHttpRequest::GetRangeSize

Source/Runtime/Experimental/IoStore/OnDemand/Private/OnDemandHttpIoDispacher.cpp, строка 674 · function

```
uint32 UE::IoStore::HttpIoDispatcher::FHttpRequest::GetRangeSize() const
```

AST · строки 674–674

```
674 Возвращает Options.GetRange().IsValid() ? Options.GetRange().GetSize() : 0
```

<a id="sym-1424770"></a>

## UE::IoStore::HttpIoDispatcher::FHttpRequest::AddRef

Source/Runtime/Experimental/IoStore/OnDemand/Private/OnDemandHttpIoDispacher.cpp, строка 676 · function

```
void UE::IoStore::HttpIoDispatcher::FHttpRequest::AddRef() const
```

Передаёт управление RefCount.fetch_add с аргументами 1, std::memory_order_acq_rel. Сам вызов записан как отдельная инструкция.

AST · строки 676–676

```
676 Вызывает RefCount.fetch_add(1, std::memory_order_acq_rel)
```

<a id="sym-1424771"></a>

## UE::IoStore::HttpIoDispatcher::FHttpRequest::GetRefCount

Source/Runtime/Experimental/IoStore/OnDemand/Private/OnDemandHttpIoDispacher.cpp, строка 677 · function

```
FRefCountValue UE::IoStore::HttpIoDispatcher::FHttpRequest::GetRefCount() const
```

AST · строки 677–677

```
677 Возвращает FRefCountValue(RefCount.load(std::memory_order_relaxed))
```

<a id="sym-1424772"></a>

## UE::IoStore::HttpIoDispatcher::FHttpRequest::Release

Source/Runtime/Experimental/IoStore/OnDemand/Private/OnDemandHttpIoDispacher.cpp, строка 678 · prototype

```
FRefCountValue UE::IoStore::HttpIoDispatcher::FHttpRequest::Release() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1424773"></a>

## UE::IoStore::HttpIoDispatcher::FHttpRequest::Release

Source/Runtime/Experimental/IoStore/OnDemand/Private/OnDemandHttpIoDispacher.cpp, строка 699 · function

```
FReturnedRefCountValue UE::IoStore::HttpIoDispatcher::FHttpRequest::Release() const
```

AST · строки 699–715

```
701 Объявляет — const int32 PrevRefs = RefCount.fetch_sub(1, std::memory_order_acq_rel);
702 Если (PrevRefs == 1)
704   Вызывает ensureMsgf(Next == nullptr, TEXT("The HTTP request must not be released while in a batch"))
705   Ветка препроцессора — #if !UE_BUILD_SHIPPING
706     Объявляет — const EHttpRequestFlags CurrentFlags = Flags.Get(std::memory_order_acq_rel);
707     Вызывает ensureMsgf(CurrentFlags == EHttpRequestFlags::None || EnumHasAnyFlags(CurrentFlags, EHttpRequestFlags::Completing | EHttpRequestFlags::Completed), TEXT("The HTTP request handle must not be released before the completion callback has been triggered."))
710   Операция — delete this
713 Вызывает check(PrevRefs > 0)
714 Возвращает FReturnedRefCountValue(PrevRefs - 1)
```

<a id="sym-1424774"></a>

## UE::IoStore::HttpIoDispatcher::HttpRequestSortPredicate

Source/Runtime/Experimental/IoStore/OnDemand/Private/OnDemandHttpIoDispacher.cpp, строка 718 · function

```
bool UE::IoStore::HttpIoDispatcher::HttpRequestSortPredicate(const FHttpRequest & LHS,const FHttpRequest & RHS)
```

AST · строки 718–741

```
722 Если (GIaxHttpSortRequestsByType != 0 && LHS.GetHttpRequestType() != RHS.GetHttpRequestType())
724   Если (GIaxHttpSortRequestsByType < 0)
726     Возвращает LHS.GetHttpRequestType() == EHttpRequestType::Streaming
729   Если (GIaxHttpSortRequestsByType > 0)
731     Возвращает LHS.GetHttpRequestType() == EHttpRequestType::Installed
735 Если (LHS.Options.GetPriority() == RHS.Options.GetPriority())
737   Возвращает LHS.SeqNo < RHS.SeqNo
740 Возвращает LHS.Options.GetPriority() > RHS.Options.GetPriority()
```

<a id="sym-1424775"></a>

## UE::IoStore::HttpIoDispatcher::GetTotalRange

Source/Runtime/Experimental/IoStore/OnDemand/Private/OnDemandHttpIoDispacher.cpp, строка 746 · function

```
TArray<FIoOffsetAndLength> UE::IoStore::HttpIoDispatcher::GetTotalRange(FHttpRequest * Request)
```

AST · строки 746–785

```
748 Объявляет — TArray<FIoOffsetAndLength> Ranges;
750 Если (GHttpIoDispatcherMaxRangeKiB < 0)
755   Цикл — for (FHttpRequest* It = Request; It != nullptr; It = It->Next)
758     Если (It->Options.GetRange().IsValid() == false)
760       Возвращает TArray<FIoOffsetAndLength>()
763     Вызывает Ranges.Add(It->Options.GetRange().ToOffsetAndLength())
766 Иначе
770   Объявляет — FIoHttpRange TotalRange;
771   Цикл — for (FHttpRequest* It = Request; It != nullptr; It = It->Next)
774     Если (It->Options.GetRange().IsValid() == false)
776       Возвращает TArray<FIoOffsetAndLength>()
778     Обновляет TotalRange операцией += с It->Options.GetRange()
781   Вызывает Ranges.Add(TotalRange.ToOffsetAndLength())
784 Возвращает Ranges
```

<a id="sym-1424776"></a>

## UE::IoStore::HttpIoDispatcher::CreateBatch

Source/Runtime/Experimental/IoStore/OnDemand/Private/OnDemandHttpIoDispacher.cpp, строка 788 · function

```
FHttpRequestList UE::IoStore::HttpIoDispatcher::CreateBatch(FHttpRequest & Request,uint32 MaxRangeSize,uint32 MaxGapSize,FHttpRequestList && List,FHttpRequestList & OutRemaining)
```

AST · строки 788–941

```
796 Перебор — for (const FHttpRequest& Existing : List)
798   Если (Existing.Options.GetRange().IsValid() == false)
800     Возвращает MoveTemp(List)
804 Если (GLegacyBatchSorting)
807   Объявляет — const bool bRemoved = List.Remove(&Request);
808   Вызывает check(bRemoved)
810   Объявляет — FIoHttpRange Range = Request.Options.GetRange();
811   Объявляет — FHttpRequestList Batch(&Request);
813   Цикл с условием — while (FHttpRequest* NextRequest = List.PopHead())
815     Объявляет — FIoHttpRange NextRange = Range + NextRequest->Options.GetRange();
816     Если (NextRange.GetSize() > MaxRangeSize)
818       Вызывает OutRemaining.AddTail(NextRequest)
820     Иначе
822       Записывает в Range значение NextRange
823       Вызывает Batch.AddTail(NextRequest)
827   Возвращает Batch
829 Иначе
831   Объявляет — auto AddRange = [](const FIoHttpRange& Lhs, const FIoHttpRange& Rhs, uint32& OutGap) -> FIoHttpRange { const FIoHttpRange Sum = Lhs + Rhs; const uint32 Growth = Sum.GetSize() - Lhs.GetSize(); const uint32 Useful = Rhs.GetSize(); OutGap = Growth > Useful ? Growth - Useful : 0; return Sum; };
841   Записывает в OutRemaining значение MoveTemp(List)
843   Объявляет — TArray<FHttpRequest*, TInlineAllocator<32>> SortedRequests;
844   Перебор — for (FHttpRequest& R : OutRemaining)
846     Вызывает SortedRequests.Add(&R)
848   Вызывает SortedRequests.Sort([](const FHttpRequest& Lhs, const FHttpRequest& Rhs) { return Lhs.Options.GetRange().GetMin() < Rhs.Options.GetRange().GetMin(); })
853   Объявляет — const bool bRemoved = OutRemaining.Remove(&Request);
854   Вызывает check(bRemoved)
856   Объявляет — FHttpRequestList Batch(&Request);
857   Объявляет — FIoHttpRange Range = Request.Options.GetRange();
859   Объявляет — const int32 Count = SortedRequests.Num();
860   Объявляет — const int32 Index = SortedRequests.Find(&Request);
861   Объявляет — int32 LhsIdx = Index - 1;
862   Объявляет — int32 RhsIdx = Index + 1;
864   Цикл — for (;;)
866     Объявляет — FHttpRequest* Lhs = LhsIdx > INDEX_NONE ? SortedRequests[LhsIdx] : nullptr;
867     Объявляет — FHttpRequest* Rhs = RhsIdx < Count ? SortedRequests[RhsIdx] : nullptr;
868     Объявляет — FHttpRequest* Candidate = nullptr;
870     Если (Lhs == nullptr)
872       Записывает в Candidate значение Rhs
874     Иначе
874       Если (Rhs == nullptr)
876         Записывает в Candidate значение Lhs
878       Иначе
880         Объявляет — uint32 LhsGap = 0;
881         Объявляет — uint32 RhsGap = 0;
882         Объявляет — const FIoHttpRange LhsRange = AddRange(Range, Lhs->Options.GetRange(), LhsGap);
883         Объявляет — const FIoHttpRange RhsRange = AddRange(Range, Rhs->Options.GetRange(), RhsGap);
885         Объявляет — const bool bLhsValid = LhsRange.GetSize() <= MaxRangeSize && (MaxGapSize == MAX_uint32 || LhsGap <= MaxGapSize);
886         Объявляет — const bool bRhsValid = RhsRange.GetSize() <= MaxRangeSize && (MaxGapSize == MAX_uint32 || RhsGap <= MaxGapSize);
888         Если (!bLhsValid && !bRhsValid)
890           Записывает в Candidate значение nullptr
892         Иначе
892           Если (!bLhsValid)
894             Записывает в Candidate значение Rhs
896           Иначе
896             Если (!bRhsValid)
898               Записывает в Candidate значение Lhs
900             Иначе
902               Если (LhsGap != RhsGap)
904                 Записывает в Candidate значение LhsGap < RhsGap ? Lhs : Rhs
906               Иначе
908                 Записывает в Candidate значение LhsRange.GetSize() < RhsRange.GetSize() ? Lhs : Rhs
913     Если (Candidate == nullptr)
915       Выходит из ближайшего цикла или switch — break;
918     Объявляет — uint32 Gap = 0;
919     Объявляет — const FIoHttpRange NextRange = AddRange(Range, Candidate->Options.GetRange(), Gap);
920     Если ((NextRange.GetSize() > MaxRangeSize) || (MaxGapSize < MAX_uint32 && Gap > MaxGapSize))
922       Выходит из ближайшего цикла или switch — break;
925     Записывает в Range значение NextRange
926     Вызывает OutRemaining.Remove(Candidate)
927     Вызывает Batch.AddTail(Candidate)
929     Если (Candidate == Lhs)
931       Операция — LhsIdx--
933     Иначе
935       Операция — RhsIdx++
939   Возвращает Batch
```

<a id="sym-1424777"></a>

## UE::IoStore::HttpIoDispatcher::CreateBatch::__anon45c1392a0102

Source/Runtime/Experimental/IoStore/OnDemand/Private/OnDemandHttpIoDispacher.cpp, строка 832 · function

```
FIoHttpRange UE::IoStore::HttpIoDispatcher::CreateBatch::__anon45c1392a0102(const FIoHttpRange& Lhs, const FIoHttpRange& Rhs, uint32& OutGap)
```

Лямбда AST · строки 832–839

```
831 Захват лямбды — []
833 Объявляет — const FIoHttpRange Sum = Lhs + Rhs;
834 Объявляет — const uint32 Growth = Sum.GetSize() - Lhs.GetSize();
835 Объявляет — const uint32 Useful = Rhs.GetSize();
836 Записывает в OutGap значение Growth > Useful ? Growth - Useful : 0
838 Возвращает Sum
```

<a id="sym-1424778"></a>

## UE::IoStore::HttpIoDispatcher::CreateBatch::__anon45c1392a0202

Source/Runtime/Experimental/IoStore/OnDemand/Private/OnDemandHttpIoDispacher.cpp, строка 849 · function

```
UE::IoStore::HttpIoDispatcher::CreateBatch::__anon45c1392a0202(const FHttpRequest& Lhs, const FHttpRequest& Rhs)
```

Лямбда AST · строки 849–851

```
848 Захват лямбды — []
850 Возвращает Lhs.Options.GetRange().GetMin() < Rhs.Options.GetRange().GetMin()
```

<a id="sym-1424779"></a>

## UE::IoStore::HttpIoDispatcher::FTraceContext::Init

Source/Runtime/Experimental/IoStore/OnDemand/Private/OnDemandHttpIoDispacher.cpp, строка 949 · prototype

```
void UE::IoStore::HttpIoDispatcher::FTraceContext::Init(void * Dispatcher)
```

[Разбор связанной реализации](symbols-1425.md#sym-1424785)

<a id="sym-1424780"></a>

## UE::IoStore::HttpIoDispatcher::FTraceContext::TraceRequestStarted

Source/Runtime/Experimental/IoStore/OnDemand/Private/OnDemandHttpIoDispacher.cpp, строка 950 · prototype

```
void UE::IoStore::HttpIoDispatcher::FTraceContext::TraceRequestStarted(FHttpRequest * Request,const ANSICHAR * Url)
```

[Разбор связанной реализации](symbols-1425.md#sym-1424787)

<a id="sym-1424781"></a>

## UE::IoStore::HttpIoDispatcher::FTraceContext::TraceRequestCompleted

Source/Runtime/Experimental/IoStore/OnDemand/Private/OnDemandHttpIoDispacher.cpp, строка 951 · prototype

```
void UE::IoStore::HttpIoDispatcher::FTraceContext::TraceRequestCompleted(const FHttpRequest * Request,const FMultiEndpointHttpClientResponse & Response,const FIASHostGroup & HostGroup)
```

[Разбор связанной реализации](symbols-1425.md#sym-1424788)

<a id="sym-1424782"></a>

## UE::IoStore::HttpIoDispatcher::FTraceContext::TracePackageName

Source/Runtime/Experimental/IoStore/OnDemand/Private/OnDemandHttpIoDispacher.cpp, строка 955 · prototype

```
void UE::IoStore::HttpIoDispatcher::FTraceContext::TracePackageName(const FIoChunkId & ChunkId)
```

[Разбор связанной реализации](symbols-1425.md#sym-1424789)

<a id="sym-1424783"></a>

## UE::IoStore::HttpIoDispatcher::FTraceContext::Get

Source/Runtime/Experimental/IoStore/OnDemand/Private/OnDemandHttpIoDispacher.cpp, строка 956 · prototype

```
FTraceContext & UE::IoStore::HttpIoDispatcher::FTraceContext::Get()
```

[Разбор связанной реализации](symbols-1425.md#sym-1424786)

<a id="sym-1424784"></a>

## UE::IoStore::HttpIoDispatcher::FTraceContext::FPackageNameCache::Reset

Source/Runtime/Experimental/IoStore/OnDemand/Private/OnDemandHttpIoDispacher.cpp, строка 963 · function

```
void UE::IoStore::HttpIoDispatcher::FTraceContext::FPackageNameCache::Reset()
```

AST · строки 963–967

```
965 Вызывает PackageName.Reset()
966 Вызывает Filename.Reset()
```

<a id="sym-1424785"></a>

## UE::IoStore::HttpIoDispatcher::FTraceContext::Init

Source/Runtime/Experimental/IoStore/OnDemand/Private/OnDemandHttpIoDispacher.cpp, строка 978 · function

```
void UE::IoStore::HttpIoDispatcher::FTraceContext::Init(void * InDispatcher)
```

AST · строки 978–984

```
980 Записывает в Get().Dispatcher значение uint64(InDispatcher)
981 Вызывает TRACE_HTTP_DISPATCHER_CREATED(uint64(InDispatcher), "HttpIoDispatcher")
982 Вызывает TRACE_HTTP_CATEGORY_CREATED(uint8(EHttpRequestType::Streaming), "Streaming")
983 Вызывает TRACE_HTTP_CATEGORY_CREATED(uint8(EHttpRequestType::Installed), "Install")
```

<a id="sym-1424786"></a>

## UE::IoStore::HttpIoDispatcher::FTraceContext::Get

Source/Runtime/Experimental/IoStore/OnDemand/Private/OnDemandHttpIoDispacher.cpp, строка 986 · function

```
FTraceContext & UE::IoStore::HttpIoDispatcher::FTraceContext::Get()
```

Границы Ctags · строки 986–990

```
988 Объявляет — static FTraceContext Ctx;
989 Возвращает Ctx
```

<a id="sym-1424787"></a>

## UE::IoStore::HttpIoDispatcher::FTraceContext::TraceRequestStarted

Source/Runtime/Experimental/IoStore/OnDemand/Private/OnDemandHttpIoDispacher.cpp, строка 992 · function

```
void UE::IoStore::HttpIoDispatcher::FTraceContext::TraceRequestStarted(FHttpRequest * Request,const ANSICHAR * Url)
```

AST · строки 992–1009

```
994 Вызывает TRACE_HTTP_REQUEST_STARTED(Dispatcher, uint64(Request), Url, Request->Options.GetPriority(), Request->Options.GetCategory())
996 Если (Request->ChunkHash.IsZero())
999   Завершает вызов без значения
1002 Цикл — for (const FHttpRequest* It = Request; It != nullptr; It = It->Next)
1004   Объявляет — const FIoChunkId& ChunkId = It->Options.GetMetadata().GetChunkId();
1005   Объявляет — const FIoHttpRange Range = It->Options.GetRange();
1006   Вызывает TracePackageName(ChunkId)
1007   Вызывает TRACE_HTTP_CHUNK_RANGE_ADDED(uint64(Request), ChunkId, Range.GetMin(), Range.GetMax())
```

<a id="sym-1424788"></a>

## UE::IoStore::HttpIoDispatcher::FTraceContext::TraceRequestCompleted

Source/Runtime/Experimental/IoStore/OnDemand/Private/OnDemandHttpIoDispacher.cpp, строка 1011 · function

```
void UE::IoStore::HttpIoDispatcher::FTraceContext::TraceRequestCompleted(const FHttpRequest * Request,const FMultiEndpointHttpClientResponse & Response,const FIASHostGroup & HostGroup)
```

AST · строки 1011–1018

```
1016 Объявляет — FAnsiStringView Host = Response.HostIndex != INDEX_NONE ? HostGroup.GetHostUrls()[Response.HostIndex] : HostGroup.GetPrimaryHostUrl();
1017 Вызывает TRACE_HTTP_REQUEST_COMPLETED(uint64(Request), Host.GetData(), Response.StatusCode, uint32(Response.Body.GetSize()))
```

<a id="sym-1424789"></a>

## UE::IoStore::HttpIoDispatcher::FTraceContext::TracePackageName

Source/Runtime/Experimental/IoStore/OnDemand/Private/OnDemandHttpIoDispacher.cpp, строка 1020 · function

```
void UE::IoStore::HttpIoDispatcher::FTraceContext::TracePackageName(const FIoChunkId & ChunkId)
```

AST · строки 1020–1041

```
1022 Ветка препроцессора — #if UE_TRACE_HTTP_METADATA_ENABLED
1023   Объявляет — const bool bTraceHttpChannelEnabled = UE_TRACE_CHANNELEXPR_IS_ENABLED(HttpChannel);
1024   Если (bTraceHttpChannelEnabled == false)
1026     Завершает вызов без значения
1029   Вызывает PackageNameCache.Reset()
1030   Если (FStringView PackageName = UE::IoStore::TryConvertChunkIdToPackageName( ChunkId, PackageNameCache.Filename, PackageNameCache.PackageName); !PackageName.IsEmpty())
1035     Объявляет — FPackageId PackageId;
1036     Вызывает FMemory::Memcpy(&PackageId, &ChunkId, sizeof(FPackageId))
1037     Вызывает UE_TRACE_PACKAGE_NAME(PackageId, FName(PackageNameCache.PackageName))
```

<a id="sym-1424790"></a>

## UE::IoStore::HttpIoDispatcher::FHttpQueue::FHttpQueue

Source/Runtime/Experimental/IoStore/OnDemand/Private/OnDemandHttpIoDispacher.cpp, строка 1063 · prototype

```
UE::IoStore::HttpIoDispatcher::FHttpQueue::FHttpQueue()
```

[Разбор связанной реализации](symbols-1425.md#sym-1424799)

<a id="sym-1424791"></a>

## UE::IoStore::HttpIoDispatcher::FHttpQueue::~FHttpQueue

Source/Runtime/Experimental/IoStore/OnDemand/Private/OnDemandHttpIoDispacher.cpp, строка 1064 · prototype

```
UE::IoStore::HttpIoDispatcher::FHttpQueue::~FHttpQueue()
```

Явное объявление · строки 1064–1064

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1424792"></a>

## UE::IoStore::HttpIoDispatcher::FHttpQueue::Reprioritize

Source/Runtime/Experimental/IoStore/OnDemand/Private/OnDemandHttpIoDispacher.cpp, строка 1066 · prototype

```
void UE::IoStore::HttpIoDispatcher::FHttpQueue::Reprioritize(FHttpRequest * Request,int32 NewPriority)
```

[Разбор связанной реализации](symbols-1425.md#sym-1424800)

<a id="sym-1424793"></a>

## UE::IoStore::HttpIoDispatcher::FHttpQueue::Cancel

Source/Runtime/Experimental/IoStore/OnDemand/Private/OnDemandHttpIoDispacher.cpp, строка 1067 · prototype

```
bool UE::IoStore::HttpIoDispatcher::FHttpQueue::Cancel(FHttpRequest * Request)
```

[Разбор связанной реализации](symbols-1425.md#sym-1424801)

<a id="sym-1424794"></a>

## UE::IoStore::HttpIoDispatcher::FHttpQueue::Enqueue

Source/Runtime/Experimental/IoStore/OnDemand/Private/OnDemandHttpIoDispacher.cpp, строка 1068 · prototype

```
void UE::IoStore::HttpIoDispatcher::FHttpQueue::Enqueue(FHttpRequest * Request)
```

[Разбор связанной реализации](symbols-1425.md#sym-1424802)

<a id="sym-1424795"></a>

## UE::IoStore::HttpIoDispatcher::FHttpQueue::Dequeue

Source/Runtime/Experimental/IoStore/OnDemand/Private/OnDemandHttpIoDispacher.cpp, строка 1073 · prototype

```
FHttpRequest * UE::IoStore::HttpIoDispatcher::FHttpQueue::Dequeue()
```

[Разбор связанной реализации](symbols-1425.md#sym-1424804)

Комментарий исходника

```
Returns one or more requests. Multiple requests will returned as a linked list (FHttpRequest::Next)
and will all be for the same chunk.
```

<a id="sym-1424796"></a>

## UE::IoStore::HttpIoDispatcher::FHttpQueue::OnTogglePause

Source/Runtime/Experimental/IoStore/OnDemand/Private/OnDemandHttpIoDispacher.cpp, строка 1076 · prototype

```
void UE::IoStore::HttpIoDispatcher::FHttpQueue::OnTogglePause(bool bPause,EHttpRequestTypeFilter Filter)
```

[Разбор связанной реализации](symbols-1425.md#sym-1424805)

<a id="sym-1424797"></a>

## UE::IoStore::HttpIoDispatcher::FHttpQueue::IsPaused

Source/Runtime/Experimental/IoStore/OnDemand/Private/OnDemandHttpIoDispacher.cpp, строка 1077 · prototype

```
bool UE::IoStore::HttpIoDispatcher::FHttpQueue::IsPaused(FHttpRequest * Request) const
```

[Разбор связанной реализации](symbols-1425.md#sym-1424806)

<a id="sym-1424798"></a>

## UE::IoStore::HttpIoDispatcher::FHttpQueue::EnqueueInternal

Source/Runtime/Experimental/IoStore/OnDemand/Private/OnDemandHttpIoDispacher.cpp, строка 1082 · prototype

```
void UE::IoStore::HttpIoDispatcher::FHttpQueue::EnqueueInternal(FHttpRequest * Request)
```

[Разбор связанной реализации](symbols-1425.md#sym-1424803)

<a id="sym-1424799"></a>

## UE::IoStore::HttpIoDispatcher::FHttpQueue::FHttpQueue

Source/Runtime/Experimental/IoStore/OnDemand/Private/OnDemandHttpIoDispacher.cpp, строка 1099 · function

```
UE::IoStore::HttpIoDispatcher::FHttpQueue::FHttpQueue()
```

AST · строки 1099–1103

```
1101 Вызывает Heap.Reserve(ContainerSlackSize)
1102 Вызывает ByChunkKey.Reserve(ContainerSlackSize)
```

<a id="sym-1424800"></a>

## UE::IoStore::HttpIoDispatcher::FHttpQueue::Reprioritize

Source/Runtime/Experimental/IoStore/OnDemand/Private/OnDemandHttpIoDispacher.cpp, строка 1105 · function

```
void UE::IoStore::HttpIoDispatcher::FHttpQueue::Reprioritize(FHttpRequest * Request,int32 NewPriority)
```

AST · строки 1105–1143

```
1107 Объявляет — TUniqueLock Lock(Mutex);
1109 Ветка препроцессора — #if UE_ALLOW_HTTP_PAUSE
1110   Если (IsPaused(Request))
1112     Вызывает Request->Options.SetPriority(NewPriority)
1113     Завершает вызов без значения
1117 Объявляет — const bool bGenericHttpRequest = Request->ChunkHash.IsZero();
1118 Если (bGenericHttpRequest)
1120   Если (int32 Index = Heap.Find(Request); Index != INDEX_NONE)
1122     Вызывает Request->Options.SetPriority(NewPriority)
1123     Записывает в bReprioritize значение true
1125   Завершает вызов без значения
1128 Объявляет — FHttpRequestList* List = ByChunkKey.Find(Request->ChunkHash);
1129 Если (List == nullptr)
1131   Вызывает ensure(Heap.Find(Request) == INDEX_NONE)
1132   Завершает вызов без значения
1135 Перебор — for (FHttpRequest& Existing : *List)
1137   Если (NewPriority > Existing.Options.GetPriority())
1139     Вызывает Existing.Options.SetPriority(NewPriority)
1140     Записывает в bReprioritize значение true
```

<a id="sym-1424801"></a>

## UE::IoStore::HttpIoDispatcher::FHttpQueue::Cancel

Source/Runtime/Experimental/IoStore/OnDemand/Private/OnDemandHttpIoDispacher.cpp, строка 1145 · function

```
bool UE::IoStore::HttpIoDispatcher::FHttpQueue::Cancel(FHttpRequest * Request)
```

AST · строки 1145–1207

```
1147 Объявляет — TUniqueLock Lock(Mutex);
1149 Ветка препроцессора — #if UE_ALLOW_HTTP_PAUSE
1150   Если (IsPaused(Request))
1152     Если (PausedRequests.Remove(Request) != 0)
1155       Вызывает FOnDemandIoBackendStats::Get()->OnHttpEnqueued(Request->GetHttpRequestType(), 0)
1156       Вызывает FOnDemandIoBackendStats::Get()->OnHttpDequeued(Request->GetHttpRequestType(), 0, /*bWasCanceled=*/true)
1157       Вызывает FOnDemandIoBackendStats::Get()->OnHttpUnpaused(Request->GetHttpRequestType())
1158       Возвращает true
1163 Объявляет — const bool bGenericHttpRequest = Request->ChunkHash.IsZero();
1164 Если (bGenericHttpRequest)
1166   Вызывает ensure(Request->Next == nullptr)
1167   Если (int32 Index = Heap.Find(Request); Index != INDEX_NONE)
1169     Вызывает Heap.HeapRemoveAt(Index, HttpRequestSortPredicate)
1170     Объявляет — const bool bWasCanceled = true;
1171     Вызывает FOnDemandIoBackendStats::Get()->OnHttpDequeued(Request->GetHttpRequestType(), Request->GetRangeSize(), bWasCanceled)
1172     Возвращает true
1174   Возвращает false
1178 Объявляет — FHttpRequestList* List = ByChunkKey.Find(Request->ChunkHash);
1179 Если ((List == nullptr) || (List->Remove(Request) == false))
1181   Вызывает ensure(Heap.Find(Request) == INDEX_NONE)
1182   Возвращает false
1186 Если (int32 Index = Heap.Find(Request); Index != INDEX_NONE)
1188   Вызывает Heap.HeapRemoveAt(Index, HttpRequestSortPredicate)
1190   Если (!List->IsEmpty())
1192     Объявляет — FHttpRequest* Head = List->PeekHead();
1193     Вызывает ensure(Heap.Find(Head) == INDEX_NONE)
1194     Вызывает Heap.HeapPush(Head, HttpRequestSortPredicate)
1198 Если (List->IsEmpty())
1200   Вызывает ByChunkKey.Remove(Request->ChunkHash)
1203 Объявляет — const bool bWasCanceled = true;
1204 Вызывает FOnDemandIoBackendStats::Get()->OnHttpDequeued(Request->GetHttpRequestType(), Request->GetRangeSize(), bWasCanceled)
1206 Возвращает true
```

<a id="sym-1424802"></a>

## UE::IoStore::HttpIoDispatcher::FHttpQueue::Enqueue

Source/Runtime/Experimental/IoStore/OnDemand/Private/OnDemandHttpIoDispacher.cpp, строка 1209 · function

```
void UE::IoStore::HttpIoDispatcher::FHttpQueue::Enqueue(FHttpRequest * Request)
```

AST · строки 1209–1224

```
1211 Объявляет — TUniqueLock Lock(Mutex);
1213 Ветка препроцессора — #if UE_ALLOW_HTTP_PAUSE
1214   Если (IsPaused(Request))
1216     Вызывает PausedRequests.Add(Request)
1217     Вызывает FOnDemandIoBackendStats::Get()->OnHttpPaused(Request->GetHttpRequestType())
1219     Завершает вызов без значения
1223 Вызывает EnqueueInternal(Request)
```

<a id="sym-1424803"></a>

## UE::IoStore::HttpIoDispatcher::FHttpQueue::EnqueueInternal

Source/Runtime/Experimental/IoStore/OnDemand/Private/OnDemandHttpIoDispacher.cpp, строка 1226 · function

```
void UE::IoStore::HttpIoDispatcher::FHttpQueue::EnqueueInternal(FHttpRequest * Request)
```

AST · строки 1226–1264

```
1228 Вызывает check(Request->Next == nullptr)
1230 Вызывает Request->Flags.Remove(EHttpRequestFlags::CacheInflight)
1231 Вызывает FOnDemandIoBackendStats::Get()->OnHttpEnqueued(Request->GetHttpRequestType(), Request->GetRangeSize())
1233 Объявляет — const bool bGenericHttpRequest = Request->ChunkHash.IsZero();
1234 Если (bGenericHttpRequest)
1236   Вызывает Heap.HeapPush(Request, HttpRequestSortPredicate)
1237   Вызывает Request->Flags.Add(EHttpRequestFlags::HttpQueued)
1238   Завершает вызов без значения
1241 Если (FHttpRequestList* List = ByChunkKey.Find(Request->ChunkHash))
1243   Вызывает ensure(List->IsEmpty() == false)
1244   Объявляет — FHttpRequest& Head = *List->PeekHead();
1245   Если (Request->Options.GetPriority() > Head.Options.GetPriority())
1247     Вызывает Head.Options.SetPriority(Request->Options.GetPriority())
1248     Записывает в bReprioritize значение true
1250   Иначе
1252     Вызывает Request->Options.SetPriority(Head.Options.GetPriority())
1255   Вызывает List->AddTail(Request)
1257 Иначе
1259   Вызывает Heap.HeapPush(Request, HttpRequestSortPredicate)
1260   Вызывает ByChunkKey.Add(Request->ChunkHash, FHttpRequestList(Request))
1263 Вызывает Request->Flags.Add(EHttpRequestFlags::HttpQueued)
```

<a id="sym-1424804"></a>

## UE::IoStore::HttpIoDispatcher::FHttpQueue::Dequeue

Source/Runtime/Experimental/IoStore/OnDemand/Private/OnDemandHttpIoDispacher.cpp, строка 1266 · function

```
FHttpRequest * UE::IoStore::HttpIoDispatcher::FHttpQueue::Dequeue()
```

AST · строки 1266–1343

```
1268 Объявляет — TUniqueLock Lock(Mutex);
1270 Если (Heap.IsEmpty())
1272   Вызывает ensure(ByChunkKey.IsEmpty())
1273   Возвращает nullptr
1276 Если (bReprioritize)
1278   Записывает в bReprioritize значение false
1279   Вызывает Heap.Heapify(HttpRequestSortPredicate)
1282 Объявляет — FHttpRequest* Next = nullptr;
1283 Вызывает Heap.HeapPop(Next, HttpRequestSortPredicate, EAllowShrinking::No)
1284 Если (Heap.IsEmpty())
1286   Вызывает Heap.Empty(ContainerSlackSize)
1289 Если (Next == nullptr)
1291   Возвращает Next
1294 Если (FHttpRequestList* List = ByChunkKey.Find(Next->ChunkHash))
1297   Вызывает ensure(Next == List->PeekHead())
1299   Если (GHttpIoDispatcherMaxRangeKiB < 0)
1302     Записывает в Next значение List->PeekHead()
1303     Вызывает ByChunkKey.Remove(Next->ChunkHash)
1305   Иначе
1307     Объявляет — FHttpRequestList Requests(MoveTemp(*List));
1308     Записывает в *List значение FHttpRequestList()
1309     Объявляет — const uint32 MaxRangeSize = uint32(GHttpIoDispatcherMaxRangeKiB) << 10;
1310     Объявляет — const uint32 MaxGapSize = GHttpIoDispatcherMaxMergeGapKiB > 0 ? uint32(GHttpIoDispatcherMaxMergeGapKiB) << 10 : MAX_uint32;
1311     Объявляет — FHttpRequestList Batch = CreateBatch(*Next, MaxRangeSize, MaxGapSize, MoveTemp(Requests), *List);
1313     Если (List->IsEmpty())
1315       Вызывает ByChunkKey.Remove(Next->ChunkHash)
1317     Иначе
1320       Объявляет — FHttpRequest* Head = List->PeekHead();
1321       Вызывает ensure(Heap.Find(Head) == INDEX_NONE)
1322       Вызывает Heap.HeapPush(Head, HttpRequestSortPredicate)
1325     Записывает в Next значение Batch.PeekHead()
1329 Если (ByChunkKey.IsEmpty())
1331   Вызывает ByChunkKey.Empty(ContainerSlackSize)
1334 Цикл — for (FHttpRequest* It = Next; It != nullptr; It = It->Next)
1336   Вызывает It->Flags.Add(EHttpRequestFlags::HttpInflight)
1337   Вызывает It->Flags.Remove(EHttpRequestFlags::HttpQueued)
1338   Объявляет — bool bWasCanceled = false;
1339   Вызывает FOnDemandIoBackendStats::Get()->OnHttpDequeued(It->GetHttpRequestType(), It->GetRangeSize(), bWasCanceled)
1342 Возвращает Next
```

<a id="sym-1424805"></a>

## UE::IoStore::HttpIoDispatcher::FHttpQueue::OnTogglePause

Source/Runtime/Experimental/IoStore/OnDemand/Private/OnDemandHttpIoDispacher.cpp, строка 1347 · function

```
void UE::IoStore::HttpIoDispatcher::FHttpQueue::OnTogglePause(bool bPause,EHttpRequestTypeFilter Filter)
```

AST · строки 1347–1436

```
1349 Объявляет — UE::TUniqueLock _(Mutex);
1351 Если (bPause)
1353   Вызывает EnumAddFlags(PauseFilter, Filter)
1356   Объявляет — TArray<FHttpRequest*> NewHeap;
1357   Перебор — for (FHttpRequest* HeadRequest :Heap)
1359     Если (FHttpRequestList* List = ByChunkKey.Find(HeadRequest->ChunkHash))
1361       Объявляет — bool bRemovedHeadRequest = false;
1364       Объявляет — FHttpRequest* Iterator = List->PeekHead();
1365       Цикл с условием — while (Iterator != nullptr)
1367         Объявляет — FHttpRequest* ListRequest = Iterator;
1368         Записывает в Iterator значение ListRequest->Next
1370         Если (IsPaused(ListRequest))
1372           Если (ListRequest == HeadRequest)
1374             Записывает в bRemovedHeadRequest значение true
1377           Вызывает List->Remove(ListRequest)
1379           Вызывает check(ListRequest->Next == nullptr)
1380           Вызывает PausedRequests.Add(ListRequest)
1381           Вызывает FOnDemandIoBackendStats::Get()->OnHttpPaused(ListRequest->GetHttpRequestType())
1386       Если (List->IsEmpty())
1388         Вызывает FOnDemandIoBackendStats::Get()->OnHttpOnRemovedPending(HeadRequest->GetHttpRequestType())
1389         Вызывает ByChunkKey.Remove(HeadRequest->ChunkHash)
1392       Иначе
1392         Если (bRemovedHeadRequest)
1394           Вызывает FOnDemandIoBackendStats::Get()->OnHttpOnRemovedPending(HeadRequest->GetHttpRequestType())
1396           Объявляет — FHttpRequest* NewHeadRequest = List->PeekHead();
1397           Вызывает NewHeap.HeapPush(NewHeadRequest, HttpRequestSortPredicate)
1398           Вызывает FOnDemandIoBackendStats::Get()->OnHttpEnqueued(NewHeadRequest->GetHttpRequestType(), NewHeadRequest->GetRangeSize())
1401     Иначе
1401       Если (IsPaused(HeadRequest))
1403         Вызывает check(HeadRequest->Next == nullptr)
1404         Вызывает PausedRequests.Add(HeadRequest)
1406         Вызывает FOnDemandIoBackendStats::Get()->OnHttpOnRemovedPending(HeadRequest->GetHttpRequestType())
1407         Вызывает FOnDemandIoBackendStats::Get()->OnHttpPaused(HeadRequest->GetHttpRequestType())
1409       Иначе
1411         Вызывает NewHeap.HeapPush(HeadRequest, HttpRequestSortPredicate)
1415   Записывает в Heap значение MoveTemp(NewHeap)
1417 Иначе
1419   Вызывает EnumRemoveFlags(PauseFilter, Filter)
1421   Цикл — for (int32 Index = 0; Index < PausedRequests.Num(); ++Index)
1423     Объявляет — FHttpRequest* Request = PausedRequests[Index];
1425     Если (IsPaused(Request) == false)
1428       Вызывает EnqueueInternal(Request)
1429       Вызывает FOnDemandIoBackendStats::Get()->OnHttpUnpaused(Request->GetHttpRequestType())
1431       Вызывает PausedRequests.RemoveAt(Index)
1432       Операция — --Index
```

<a id="sym-1424806"></a>

## UE::IoStore::HttpIoDispatcher::FHttpQueue::IsPaused

Source/Runtime/Experimental/IoStore/OnDemand/Private/OnDemandHttpIoDispacher.cpp, строка 1438 · function

```
bool UE::IoStore::HttpIoDispatcher::FHttpQueue::IsPaused(FHttpRequest * Request) const
```

AST · строки 1438–1458

```
1440 Вызывает check(Request != nullptr)
1442 Выбор ветви — switch (Request->GetHttpRequestType())
1444   Ветка EHttpRequestType::Installed
1446     Возвращает EnumHasAnyFlags(PauseFilter, EHttpRequestTypeFilter::Installed)
1448   Ветка EHttpRequestType::Streaming
1450     Возвращает EnumHasAnyFlags(PauseFilter, EHttpRequestTypeFilter::Streaming)
1452   Ветка default
1454     Вызывает checkNoEntry()
1455     Возвращает false
```

<a id="sym-1424807"></a>

## UE::IoStore::HttpIoDispatcher::FHttpDispatcher::FHttpDispatcher

Source/Runtime/Experimental/IoStore/OnDemand/Private/OnDemandHttpIoDispacher.cpp, строка 1469 · prototype

```
UE::IoStore::HttpIoDispatcher::FHttpDispatcher::FHttpDispatcher(TUniquePtr<IIasCache> && Cache)
```

[Разбор связанной реализации](symbols-1425.md#sym-1424843)

<a id="sym-1424808"></a>

## UE::IoStore::HttpIoDispatcher::FHttpDispatcher::~FHttpDispatcher

Source/Runtime/Experimental/IoStore/OnDemand/Private/OnDemandHttpIoDispacher.cpp, строка 1470 · prototype

```
UE::IoStore::HttpIoDispatcher::FHttpDispatcher::~FHttpDispatcher()
```

[Разбор связанной реализации](symbols-1425.md#sym-1424848)

<a id="sym-1424809"></a>

## UE::IoStore::HttpIoDispatcher::FHttpDispatcher::Init

Source/Runtime/Experimental/IoStore/OnDemand/Private/OnDemandHttpIoDispacher.cpp, строка 1474 · prototype

```
bool UE::IoStore::HttpIoDispatcher::FHttpDispatcher::Init()
```

[Разбор связанной реализации](symbols-1425.md#sym-1424849)

Комментарий исходника

```
FRunnable
```

<a id="sym-1424810"></a>

## UE::IoStore::HttpIoDispatcher::FHttpDispatcher::Run

Source/Runtime/Experimental/IoStore/OnDemand/Private/OnDemandHttpIoDispacher.cpp, строка 1475 · prototype

```
uint32 UE::IoStore::HttpIoDispatcher::FHttpDispatcher::Run()
```

[Разбор связанной реализации](symbols-1425.md#sym-1424853)

<a id="sym-1424811"></a>

## UE::IoStore::HttpIoDispatcher::FHttpDispatcher::Stop

Source/Runtime/Experimental/IoStore/OnDemand/Private/OnDemandHttpIoDispacher.cpp, строка 1476 · prototype

```
void UE::IoStore::HttpIoDispatcher::FHttpDispatcher::Stop()
```

[Разбор связанной реализации](symbols-1425.md#sym-1424855)

<a id="sym-1424812"></a>

## UE::IoStore::HttpIoDispatcher::FHttpDispatcher::Exit

Source/Runtime/Experimental/IoStore/OnDemand/Private/OnDemandHttpIoDispacher.cpp, строка 1477 · prototype

```
void UE::IoStore::HttpIoDispatcher::FHttpDispatcher::Exit()
```

[Разбор связанной реализации](symbols-1425.md#sym-1424856)

<a id="sym-1424813"></a>

## UE::IoStore::HttpIoDispatcher::FHttpDispatcher::GetSingleThreadInterface

Source/Runtime/Experimental/IoStore/OnDemand/Private/OnDemandHttpIoDispacher.cpp, строка 1478 · function

```
FSingleThreadRunnable * UE::IoStore::HttpIoDispatcher::FHttpDispatcher::GetSingleThreadInterface()
```

Возвращает указатель на текущий экземпляр (this).

AST · строки 1478–1481

```
1480 Возвращает this
```

<a id="sym-1424814"></a>

## UE::IoStore::HttpIoDispatcher::FHttpDispatcher::Tick

Source/Runtime/Experimental/IoStore/OnDemand/Private/OnDemandHttpIoDispacher.cpp, строка 1484 · prototype

```
void UE::IoStore::HttpIoDispatcher::FHttpDispatcher::Tick()
```

[Разбор связанной реализации](symbols-1425.md#sym-1424857)

Комментарий исходника

```
FSingleThreadRunnable
```

<a id="sym-1424815"></a>

## UE::IoStore::HttpIoDispatcher::FHttpDispatcher::Shutdown

Source/Runtime/Experimental/IoStore/OnDemand/Private/OnDemandHttpIoDispacher.cpp, строка 1486 · prototype

```
void UE::IoStore::HttpIoDispatcher::FHttpDispatcher::Shutdown()
```

[Разбор связанной реализации](symbols-1425.md#sym-1424858)

Комментарий исходника

```
IHttpIoDispatcher
```

<a id="sym-1424816"></a>

## UE::IoStore::HttpIoDispatcher::FHttpDispatcher::GetHttpStats

Source/Runtime/Experimental/IoStore/OnDemand/Private/OnDemandHttpIoDispacher.cpp, строка 1487 · prototype

```
void UE::IoStore::HttpIoDispatcher::FHttpDispatcher::GetHttpStats(FOnDemandHttpStats & Out) const
```

[Разбор связанной реализации](symbols-1425.md#sym-1424859)

<a id="sym-1424817"></a>

## UE::IoStore::HttpIoDispatcher::FHttpDispatcher::RegisterHostGroup

Source/Runtime/Experimental/IoStore/OnDemand/Private/OnDemandHttpIoDispacher.cpp, строка 1488 · prototype

```
FIoStatus UE::IoStore::HttpIoDispatcher::FHttpDispatcher::RegisterHostGroup(const FName & HostGroupName,TConstArrayView<FAnsiString> HostNames,FAnsiStringView TestUrl)
```

[Разбор связанной реализации](symbols-1425.md#sym-1424860)

<a id="sym-1424818"></a>

## UE::IoStore::HttpIoDispatcher::FHttpDispatcher::IsHostGroupRegistered

Source/Runtime/Experimental/IoStore/OnDemand/Private/OnDemandHttpIoDispacher.cpp, строка 1489 · prototype

```
bool UE::IoStore::HttpIoDispatcher::FHttpDispatcher::IsHostGroupRegistered(const FName & HostGroup)
```

[Разбор связанной реализации](symbols-1425.md#sym-1424861)

<a id="sym-1424819"></a>

## UE::IoStore::HttpIoDispatcher::FHttpDispatcher::IsHostGroupOk

Source/Runtime/Experimental/IoStore/OnDemand/Private/OnDemandHttpIoDispacher.cpp, строка 1490 · prototype

```
bool UE::IoStore::HttpIoDispatcher::FHttpDispatcher::IsHostGroupOk(const FName & HostGroup)
```

[Разбор связанной реализации](symbols-1425.md#sym-1424862)

<a id="sym-1424820"></a>

## UE::IoStore::HttpIoDispatcher::FHttpDispatcher::OnHostGroupRegistered

Source/Runtime/Experimental/IoStore/OnDemand/Private/OnDemandHttpIoDispacher.cpp, строка 1491 · function

```
FHostGroupRegistered & UE::IoStore::HttpIoDispatcher::FHttpDispatcher::OnHostGroupRegistered()
```

Границы Ctags · строки 1491–1491

```
1491 Возвращает HostGroupRegisterd
```

<a id="sym-1424821"></a>

## UE::IoStore::HttpIoDispatcher::FHttpDispatcher::CreateRequest

Source/Runtime/Experimental/IoStore/OnDemand/Private/OnDemandHttpIoDispacher.cpp, строка 1492 · prototype

```
FIoHttpRequest UE::IoStore::HttpIoDispatcher::FHttpDispatcher::CreateRequest(IIoHttpRequestHandle * & First,IIoHttpRequestHandle * & Last,const FName & HostGroupName,const FIoRelativeUrl & RelativeUrl,const FIoHttpOptions & Options,FIoHttpHeaders && Headers,FIoHttpRequestCompleted && OnCompleted,const FIoHash * ChunkHash)
```

[Разбор связанной реализации](symbols-1425.md#sym-1424863)

<a id="sym-1424822"></a>

## UE::IoStore::HttpIoDispatcher::FHttpDispatcher::IssueRequest

Source/Runtime/Experimental/IoStore/OnDemand/Private/OnDemandHttpIoDispacher.cpp, строка 1501 · prototype

```
void UE::IoStore::HttpIoDispatcher::FHttpDispatcher::IssueRequest(IIoHttpRequestHandle & Handle)
```

[Разбор связанной реализации](symbols-1425.md#sym-1424864)

<a id="sym-1424823"></a>

## UE::IoStore::HttpIoDispatcher::FHttpDispatcher::CancelRequest

Source/Runtime/Experimental/IoStore/OnDemand/Private/OnDemandHttpIoDispacher.cpp, строка 1502 · prototype

```
void UE::IoStore::HttpIoDispatcher::FHttpDispatcher::CancelRequest(FIoHttpRequest Handle)
```

[Разбор связанной реализации](symbols-1425.md#sym-1424865)

<a id="sym-1424824"></a>

## UE::IoStore::HttpIoDispatcher::FHttpDispatcher::UpdateRequestPriority

Source/Runtime/Experimental/IoStore/OnDemand/Private/OnDemandHttpIoDispacher.cpp, строка 1503 · prototype

```
void UE::IoStore::HttpIoDispatcher::FHttpDispatcher::UpdateRequestPriority(FIoHttpRequest Handle,int32 NewPriority)
```

[Разбор связанной реализации](symbols-1425.md#sym-1424867)

<a id="sym-1424825"></a>

## UE::IoStore::HttpIoDispatcher::FHttpDispatcher::CacheResponse

Source/Runtime/Experimental/IoStore/OnDemand/Private/OnDemandHttpIoDispacher.cpp, строка 1505 · prototype

```
FIoStatus UE::IoStore::HttpIoDispatcher::FHttpDispatcher::CacheResponse(const FIoHttpResponse & Response)
```

[Разбор связанной реализации](symbols-1425.md#sym-1424868)

<a id="sym-1424826"></a>

## UE::IoStore::HttpIoDispatcher::FHttpDispatcher::EvictFromCache

Source/Runtime/Experimental/IoStore/OnDemand/Private/OnDemandHttpIoDispacher.cpp, строка 1506 · prototype

```
FIoStatus UE::IoStore::HttpIoDispatcher::FHttpDispatcher::EvictFromCache(const FIoHttpResponse & Response)
```

[Разбор связанной реализации](symbols-1425.md#sym-1424872)

<a id="sym-1424827"></a>

## UE::IoStore::HttpIoDispatcher::FHttpDispatcher::UpdateThreadPriorityIfNeeded

Source/Runtime/Experimental/IoStore/OnDemand/Private/OnDemandHttpIoDispacher.cpp, строка 1508 · prototype

```
void UE::IoStore::HttpIoDispatcher::FHttpDispatcher::UpdateThreadPriorityIfNeeded()
```

[Разбор связанной реализации](symbols-1425.md#sym-1424869)

<a id="sym-1424828"></a>

## UE::IoStore::HttpIoDispatcher::FHttpDispatcher::TryCreateHttpClient

Source/Runtime/Experimental/IoStore/OnDemand/Private/OnDemandHttpIoDispacher.cpp, строка 1510 · prototype

```
bool UE::IoStore::HttpIoDispatcher::FHttpDispatcher::TryCreateHttpClient()
```

[Разбор связанной реализации](symbols-1425.md#sym-1424870)

<a id="sym-1424829"></a>

## UE::IoStore::HttpIoDispatcher::FHttpDispatcher::RecreateHttpClientIfNeeded

Source/Runtime/Experimental/IoStore/OnDemand/Private/OnDemandHttpIoDispacher.cpp, строка 1511 · prototype

```
void UE::IoStore::HttpIoDispatcher::FHttpDispatcher::RecreateHttpClientIfNeeded()
```

[Разбор связанной реализации](symbols-1425.md#sym-1424871)

<a id="sym-1424830"></a>

## UE::IoStore::HttpIoDispatcher::FHttpDispatcher::TryReadFromCache

Source/Runtime/Experimental/IoStore/OnDemand/Private/OnDemandHttpIoDispacher.cpp, строка 1513 · prototype

```
bool UE::IoStore::HttpIoDispatcher::FHttpDispatcher::TryReadFromCache(FHttpRequest * Request)
```

[Разбор связанной реализации](symbols-1425.md#sym-1424873)

<a id="sym-1424831"></a>

## UE::IoStore::HttpIoDispatcher::FHttpDispatcher::ProcessHttpRequests

Source/Runtime/Experimental/IoStore/OnDemand/Private/OnDemandHttpIoDispacher.cpp, строка 1515 · prototype

```
bool UE::IoStore::HttpIoDispatcher::FHttpDispatcher::ProcessHttpRequests()
```

[Разбор связанной реализации](symbols-1425.md#sym-1424876)

<a id="sym-1424832"></a>

## UE::IoStore::HttpIoDispatcher::FHttpDispatcher::CancelRemainingHttpRequests

Source/Runtime/Experimental/IoStore/OnDemand/Private/OnDemandHttpIoDispacher.cpp, строка 1516 · prototype

```
void UE::IoStore::HttpIoDispatcher::FHttpDispatcher::CancelRemainingHttpRequests()
```

[Разбор связанной реализации](symbols-1425.md#sym-1424879)

<a id="sym-1424833"></a>

## UE::IoStore::HttpIoDispatcher::FHttpDispatcher::DequeueHttpRequests

Source/Runtime/Experimental/IoStore/OnDemand/Private/OnDemandHttpIoDispacher.cpp, строка 1517 · prototype

```
FHttpRequest * UE::IoStore::HttpIoDispatcher::FHttpDispatcher::DequeueHttpRequests()
```

[Разбор связанной реализации](symbols-1425.md#sym-1424880)

<a id="sym-1424834"></a>

## UE::IoStore::HttpIoDispatcher::FHttpDispatcher::CompleteHttpRequest

Source/Runtime/Experimental/IoStore/OnDemand/Private/OnDemandHttpIoDispacher.cpp, строка 1518 · prototype

```
void UE::IoStore::HttpIoDispatcher::FHttpDispatcher::CompleteHttpRequest(FHttpRequest & Request,FMultiEndpointHttpClientResponse && HttpResponse)
```

[Разбор связанной реализации](symbols-1425.md#sym-1424881)

<a id="sym-1424835"></a>

## UE::IoStore::HttpIoDispatcher::FHttpDispatcher::CompleteRequest

Source/Runtime/Experimental/IoStore/OnDemand/Private/OnDemandHttpIoDispacher.cpp, строка 1519 · prototype

```
void UE::IoStore::HttpIoDispatcher::FHttpDispatcher::CompleteRequest(FHttpRequest & Request,TArray<FAnsiString> && Headers,const FResponseBody & Data,uint32 StatusCode,bool bCached)
```

[Разбор связанной реализации](symbols-1425.md#sym-1424882)

<a id="sym-1424836"></a>

## UE::IoStore::HttpIoDispatcher::FHttpDispatcher::CompleteRequest

Source/Runtime/Experimental/IoStore/OnDemand/Private/OnDemandHttpIoDispacher.cpp, строка 1520 · function

```
void UE::IoStore::HttpIoDispatcher::FHttpDispatcher::CompleteRequest(FHttpRequest & Request,const FIoBuffer & Body,uint32 StatusCode,bool bCached)
```

AST · строки 1520–1523

```
1522 Вызывает CompleteRequest(Request, TArray<FAnsiString>(), FResponseBody(Body), StatusCode, bCached)
```

<a id="sym-1424837"></a>

## UE::IoStore::HttpIoDispatcher::FHttpDispatcher::ApplyCancellationToken

Source/Runtime/Experimental/IoStore/OnDemand/Private/OnDemandHttpIoDispacher.cpp, строка 1525 · prototype

```
void UE::IoStore::HttpIoDispatcher::FHttpDispatcher::ApplyCancellationToken(FHttpRequest * RequestChain,FMultiEndpointHttpClient::FHttpTicketId TicketId)
```

[Разбор связанной реализации](symbols-1425.md#sym-1424885)

<a id="sym-1424838"></a>

## UE::IoStore::HttpIoDispatcher::FHttpDispatcher::CompleteCancellationToken

Source/Runtime/Experimental/IoStore/OnDemand/Private/OnDemandHttpIoDispacher.cpp, строка 1526 · prototype

```
void UE::IoStore::HttpIoDispatcher::FHttpDispatcher::CompleteCancellationToken(FHttpRequest * RequestChain)
```

[Разбор связанной реализации](symbols-1425.md#sym-1424886)

<a id="sym-1424839"></a>

## UE::IoStore::HttpIoDispatcher::FHttpDispatcher::UpdateHostGroup

Source/Runtime/Experimental/IoStore/OnDemand/Private/OnDemandHttpIoDispacher.cpp, строка 1528 · prototype

```
void UE::IoStore::HttpIoDispatcher::FHttpDispatcher::UpdateHostGroup(FIASHostGroup & Hostgroup,const FMultiEndpointHttpClientResponse & Response) const
```

[Разбор связанной реализации](symbols-1425.md#sym-1424887)

<a id="sym-1424840"></a>

## UE::IoStore::HttpIoDispatcher::FHttpDispatcher::SubscribeToBandwidthManager

Source/Runtime/Experimental/IoStore/OnDemand/Private/OnDemandHttpIoDispacher.cpp, строка 1530 · prototype

```
void UE::IoStore::HttpIoDispatcher::FHttpDispatcher::SubscribeToBandwidthManager()
```

[Разбор связанной реализации](symbols-1425.md#sym-1424851)

<a id="sym-1424841"></a>

## UE::IoStore::HttpIoDispatcher::FHttpDispatcher::ShouldSimulateError

Source/Runtime/Experimental/IoStore/OnDemand/Private/OnDemandHttpIoDispacher.cpp, строка 1531 · prototype

```
bool UE::IoStore::HttpIoDispatcher::FHttpDispatcher::ShouldSimulateError(EHttpRequestType RequestType)
```

[Разбор связанной реализации](symbols-1425.md#sym-1424884)

<a id="sym-1424842"></a>

## UE::IoStore::HttpIoDispatcher::FHttpDispatcher::OnPauseCommand

Source/Runtime/Experimental/IoStore/OnDemand/Private/OnDemandHttpIoDispacher.cpp, строка 1534 · prototype

```
void UE::IoStore::HttpIoDispatcher::FHttpDispatcher::OnPauseCommand(bool bShouldPause,const TArray<FString> & Args,FOutputDevice & Ar)
```

[Разбор связанной реализации](symbols-1425.md#sym-1424883)

<a id="sym-1424843"></a>

## UE::IoStore::HttpIoDispatcher::FHttpDispatcher::FHttpDispatcher

Source/Runtime/Experimental/IoStore/OnDemand/Private/OnDemandHttpIoDispacher.cpp, строка 1572 · function

```
UE::IoStore::HttpIoDispatcher::FHttpDispatcher::FHttpDispatcher(TUniquePtr<IIasCache> && InCache)
```

AST · строки 1572–1630

```
1573 Инициализирует — : Cache(MoveTemp(InCache))
1575 Ветка препроцессора — #if !NO_CVARS
1576   Если (Cache)
1578     Записывает в OnJournalMagicChangedHandle значение CVar_IasHttpCacheJournalMagic->OnChangedDelegate().AddLambda([this](IConsoleVariable* Cvar) { Cache->UpdateMagicValue(GIasHttpCacheJournalMagic); })
1585 Ветка препроцессора — #if UE_ALLOW_HTTP_PAUSE
1586   Записывает в PauseCommand значение FConsoleCommandPtr(IConsoleManager::Get().RegisterConsoleCommand( TEXT("iax.HttpPause"), TEXT("Pause all http requests. Passing in 'IAD' or 'IAS' as an arg to only pause requests of that type"), FConsoleCommandWithArgsAndOutputDeviceDelegate::CreateLambda([this](const TArray<FString>& Args, FOutputDevice& Ar) -> void { OnPauseCommand(/*bShouldPause*/ true, Args, Ar); }), ECVF_Default))
1595   Записывает в UnpauseCommand значение FConsoleCommandPtr(IConsoleManager::Get().RegisterConsoleCommand( TEXT("iax.HttpUnpause"), TEXT("Unpause all http requests. Passing in 'IAD' or 'IAS' as an arg to only unpause requests of that type"), FConsoleCommandWithArgsAndOutputDeviceDelegate::CreateLambda([this](const TArray<FString>& Args, FOutputDevice& Ar) -> void { OnPauseCommand(/*bShouldPause*/ false, Args, Ar); }), ECVF_Default))
1605 Ветка препроцессора — #if UE_ALLOW_DROP_CACHE
1606   Записывает в DropCacheCommand значение FConsoleCommandPtr(IConsoleManager::Get().RegisterConsoleCommand( TEXT("ias.DropCache"), TEXT("Resets the IAS cache and deletes the data from disk."), FConsoleCommandDelegate::CreateLambda([this]() -> void { if (Cache) { Cache->Drop(); } }), ECVF_Default))
1619 Объявляет — const int32 ThreadPriorityIndex = FMath::Clamp(GOnDemandBackendThreadPriorityIndex, 0, (int32)UE_ARRAY_COUNT(GThreadPriorities) - 1);
1620 Объявляет — EThreadPriority DesiredThreadPriority = (EThreadPriority)GThreadPriorities[ThreadPriorityIndex];
1621 Записывает в ThreadPriority значение DesiredThreadPriority
1623 Объявляет — const uint32 StackSize = 0;
1624 Объявляет — const uint64 ThreadAffinityMask = FGenericPlatformAffinity::GetNoAffinityMask();
1625 Объявляет — const EThreadCreateFlags CreateFlags = EThreadCreateFlags::None;
1626 Объявляет — const bool bAllowPreFork = FParse::Param(FCommandLine::IsInitialized() ? FCommandLine::Get() : TEXT(""), TEXT("-Ias.EnableHttpThreadPreFork"));
1628 Вызывает Thread.Reset(FForkProcessHelper::CreateForkableThread(this, TEXT("IoService.Http"), StackSize, ThreadPriority, ThreadAffinityMask, CreateFlags, bAllowPreFork))
1629 Вызывает TRACE_INIT(this)
```

<a id="sym-1424844"></a>

## UE::IoStore::HttpIoDispatcher::FHttpDispatcher::FHttpDispatcher::__anon45c1392a0302

Source/Runtime/Experimental/IoStore/OnDemand/Private/OnDemandHttpIoDispacher.cpp, строка 1579 · function

```
UE::IoStore::HttpIoDispatcher::FHttpDispatcher::FHttpDispatcher::__anon45c1392a0302(IConsoleVariable* Cvar)
```

Лямбда AST · строки 1579–1581

```
1578 Захват лямбды — [this]
1580 Вызывает Cache->UpdateMagicValue(GIasHttpCacheJournalMagic)
```

<a id="sym-1424845"></a>

## UE::IoStore::HttpIoDispatcher::FHttpDispatcher::FHttpDispatcher::__anon45c1392a0402

Source/Runtime/Experimental/IoStore/OnDemand/Private/OnDemandHttpIoDispacher.cpp, строка 1590 · function

```
void UE::IoStore::HttpIoDispatcher::FHttpDispatcher::FHttpDispatcher::__anon45c1392a0402(const TArray<FString>& Args, FOutputDevice& Ar)
```

Лямбда AST · строки 1590–1592

```
1589 Захват лямбды — [this]
1591 Вызывает OnPauseCommand(/*bShouldPause*/ true, Args, Ar)
```

<a id="sym-1424846"></a>

## UE::IoStore::HttpIoDispatcher::FHttpDispatcher::FHttpDispatcher::__anon45c1392a0502

Source/Runtime/Experimental/IoStore/OnDemand/Private/OnDemandHttpIoDispacher.cpp, строка 1599 · function

```
void UE::IoStore::HttpIoDispatcher::FHttpDispatcher::FHttpDispatcher::__anon45c1392a0502(const TArray<FString>& Args, FOutputDevice& Ar)
```

Лямбда AST · строки 1599–1601

```
1598 Захват лямбды — [this]
1600 Вызывает OnPauseCommand(/*bShouldPause*/ false, Args, Ar)
```

<a id="sym-1424847"></a>

## UE::IoStore::HttpIoDispatcher::FHttpDispatcher::FHttpDispatcher::__anon45c1392a0602

Source/Runtime/Experimental/IoStore/OnDemand/Private/OnDemandHttpIoDispacher.cpp, строка 1610 · function

```
void UE::IoStore::HttpIoDispatcher::FHttpDispatcher::FHttpDispatcher::__anon45c1392a0602()
```

Лямбда AST · строки 1610–1615

```
1609 Захват лямбды — [this]
1611 Если (Cache)
1613   Вызывает Cache->Drop()
```

<a id="sym-1424848"></a>

## UE::IoStore::HttpIoDispatcher::FHttpDispatcher::~FHttpDispatcher

Source/Runtime/Experimental/IoStore/OnDemand/Private/OnDemandHttpIoDispacher.cpp, строка 1632 · function

```
UE::IoStore::HttpIoDispatcher::FHttpDispatcher::~FHttpDispatcher()
```

AST · строки 1632–1653

```
1634 Если (OnRecreateHttpClientHandle.IsValid())
1636   Вызывает OnRecreateHttpClient.Remove(OnRecreateHttpClientHandle)
1637   Вызывает OnRecreateHttpClientHandle.Reset()
1640 Ветка препроцессора — #if !NO_CVARS
1641   Если (OnJournalMagicChangedHandle.IsValid())
1643     Вызывает CVar_IasHttpCacheJournalMagic->OnChangedDelegate().Remove(OnJournalMagicChangedHandle)
1644     Вызывает OnJournalMagicChangedHandle.Reset()
1648 Объявляет — FDownlinkBandwidthManager& DBManager = FDownlinkBandwidthManager::Get();
1649 Вызывает DBManager.UnregisterMonitoredService(BandwidthManagerServiceHandle)
1650 Вызывает DBManager.UnbindToCVarSubscription(BandwidthManagerDelayedSetHandle)
1652 Вызывает Thread.Reset()
```

<a id="sym-1424849"></a>

## UE::IoStore::HttpIoDispatcher::FHttpDispatcher::Init

Source/Runtime/Experimental/IoStore/OnDemand/Private/OnDemandHttpIoDispacher.cpp, строка 1655 · function

```
bool UE::IoStore::HttpIoDispatcher::FHttpDispatcher::Init()
```

AST · строки 1655–1666

```
1657 Записывает в OnRecreateHttpClientHandle значение OnRecreateHttpClient.AddLambda([this]() { bRecreateHttpClient = true; WakeUp->Trigger(); })
1664 Записывает в DLBWHttpRateLimitKiBPerSecond значение static_cast<int32>(GIasHttpRateLimitKiBPerSecond)
1665 Возвращает TryCreateHttpClient()
```

<a id="sym-1424850"></a>

## UE::IoStore::HttpIoDispatcher::FHttpDispatcher::Init::__anon45c1392a0702

Source/Runtime/Experimental/IoStore/OnDemand/Private/OnDemandHttpIoDispacher.cpp, строка 1658 · function

```
UE::IoStore::HttpIoDispatcher::FHttpDispatcher::Init::__anon45c1392a0702()
```

Лямбда AST · строки 1658–1661

```
1657 Захват лямбды — [this]
1659 Записывает в bRecreateHttpClient значение true
1660 Вызывает WakeUp->Trigger()
```

<a id="sym-1424851"></a>

## UE::IoStore::HttpIoDispatcher::FHttpDispatcher::SubscribeToBandwidthManager

Source/Runtime/Experimental/IoStore/OnDemand/Private/OnDemandHttpIoDispacher.cpp, строка 1668 · function

```
void UE::IoStore::HttpIoDispatcher::FHttpDispatcher::SubscribeToBandwidthManager()
```

AST · строки 1668–1683

```
1670 Объявляет — FDownlinkBandwidthManager& DBManager = FDownlinkBandwidthManager::Get();
1671 Объявляет — UE::BandwidthManager::FManagedServiceConfigurableData BandwidthConfig;
1673 Записывает в BandwidthConfig.IdleGameplayPriority значение UE::BandwidthManager::EBandwidthPriority::HighPriority
1674 Записывает в BandwidthConfig.InGameplayPriority значение UE::BandwidthManager::EBandwidthPriority::LowPriority
1676 Записывает в BandwidthManagerServiceHandle значение DBManager.RegisterMonitoredService(TEXT("HttpDispatcher"), BandwidthConfig, true, [this](int32 AllottedBandwidthKbps) { // 1 Kilobyte is equal to (1000 / 1024) kibibytes constexpr float KilobyteToKibibyte = (1000.0f / 1024.0f); DLBWHttpRateLimitKiBPerSecond = static_cast<int32>((float)AllottedBandwidthKbps * KilobyteToKibibyte); })
```

<a id="sym-1424852"></a>

## UE::IoStore::HttpIoDispatcher::FHttpDispatcher::SubscribeToBandwidthManager::__anon45c1392a0802

Source/Runtime/Experimental/IoStore/OnDemand/Private/OnDemandHttpIoDispacher.cpp, строка 1678 · function

```
UE::IoStore::HttpIoDispatcher::FHttpDispatcher::SubscribeToBandwidthManager::__anon45c1392a0802(int32 AllottedBandwidthKbps)
```

Лямбда AST · строки 1678–1682

```
1677 Захват лямбды — [this]
1680 Объявляет — constexpr float KilobyteToKibibyte = (1000.0f / 1024.0f);
1681 Записывает в DLBWHttpRateLimitKiBPerSecond значение static_cast<int32>((float)AllottedBandwidthKbps * KilobyteToKibibyte)
```

<a id="sym-1424853"></a>

## UE::IoStore::HttpIoDispatcher::FHttpDispatcher::Run

Source/Runtime/Experimental/IoStore/OnDemand/Private/OnDemandHttpIoDispacher.cpp, строка 1685 · function

```
uint32 UE::IoStore::HttpIoDispatcher::FHttpDispatcher::Run()
```

AST · строки 1685–1772

```
1687 Вызывает check(HttpClient.IsValid())
1689 Если (GIaxHttpForceInitialConnectionCheck)
1691   Объявляет — bool bFirstAttempt = false;
1692   Если (FIoStatus CertStatus = LoadDefaultHttpCertificates(bFirstAttempt); !CertStatus.IsOk())
1694     Вызывает UE_LOGF(LogHttpIoDispatcher, Error, "Failed to load certificates, reason '%ls'", *CertStatus.ToString())
1697   Цикл — for (;;)
1699     Если (FHostGroupManager::Get().ResolveInitialConnection(GIasHttpTimeOutMs, bStopRequested))
1701       Выходит из ближайшего цикла или switch — break;
1704     Если (bStopRequested.load(std::memory_order_relaxed))
1706       Выходит из ближайшего цикла или switch — break;
1709     Вызывает WakeUp->Wait(GIasHttpHealthCheckWaitTime)
1713 Цикл — for (;;)
1715   Если (FDownlinkBandwidthManager::HasLocalUserPassedRolloutCheck() && BandwidthManagerServiceHandle == UE_INVALID_BANDWIDTH_SERVICE_HANDLE)
1717     Вызывает SubscribeToBandwidthManager()
1719   Иначе
1719     Если (!BandwidthManagerDelayedSetHandle.IsValid() && BandwidthManagerServiceHandle == UE_INVALID_BANDWIDTH_SERVICE_HANDLE)
1721       Объявляет — FDownlinkBandwidthManager& DBManager = FDownlinkBandwidthManager::Get();
1722       Записывает в BandwidthManagerDelayedSetHandle значение DBManager.BindToCVarSubscription([this]() { if (GUseDelayedDownlinkBandwidthManagerSubscription && FDownlinkBandwidthManager::HasLocalUserPassedRolloutCheck() && BandwidthManagerServiceHandle == UE_INVALID_BANDWIDTH_SERVICE_HANDLE) { SubscribeToBandwidthManager(); } })
1730     Иначе
1730       Если (FDownlinkBandwidthManager::HasLocalUserPassedRolloutCheck())
1732         Объявляет — FDownlinkBandwidthManager& DBManager = FDownlinkBandwidthManager::Get();
1733         Вызывает DBManager.SetActivationForService(BandwidthManagerServiceHandle, true)
1736   Вызывает UpdateThreadPriorityIfNeeded()
1738   Вызывает Tick()
1740   Если (bStopRequested.load(std::memory_order_relaxed))
1742     Выходит из ближайшего цикла или switch — break;
1745   Вызывает WakeUp->Wait(FHostGroupManager::Get().GetNumDisconnctedHosts() > 0 ? GIasHttpHealthCheckWaitTime : MAX_uint32)
1748 Вызывает CancelRemainingHttpRequests()
1751 Объявляет — const float SleepTimeSeconds = 0.5f;
1752 Объявляет — const double WaitTimeoutSeconds = GHttpIoDispatcherShutdownTimeoutSeconds;
1753 Объявляет — const double StartTimeSeconds = FPlatformTime::Seconds();
1754 Объявляет — int32 Remaining = InflightRequestCount.load(std::memory_order_seq_cst);
1756 Вызывает UE_CLOGF(Remaining > 0, LogHttpIoDispatcher, Log, "Waiting on %d request(s) before shutting down...", Remaining)
1758 Цикл с условием — while (Remaining > 0)
1760   Если ((FPlatformTime::Seconds() - StartTimeSeconds) > WaitTimeoutSeconds)
1762     Вызывает UE_LOGF(LogHttpIoDispatcher, Warning, "Shutting down with %d inflight request(s) after waiting %.2lf second(s)", Remaining, WaitTimeoutSeconds)
1763     Выходит из ближайшего цикла или switch — break;
1766   Вызывает FPlatformProcess::SleepNoStats(SleepTimeSeconds)
1767   Записывает в Remaining значение InflightRequestCount.load(std::memory_order_seq_cst)
1771 Возвращает 0
```

<a id="sym-1424854"></a>

## UE::IoStore::HttpIoDispatcher::FHttpDispatcher::Run::__anon45c1392a0902

Source/Runtime/Experimental/IoStore/OnDemand/Private/OnDemandHttpIoDispacher.cpp, строка 1723 · function

```
UE::IoStore::HttpIoDispatcher::FHttpDispatcher::Run::__anon45c1392a0902()
```

Лямбда AST · строки 1723–1728

```
1722 Захват лямбды — [this]
1724 Если (GUseDelayedDownlinkBandwidthManagerSubscription && FDownlinkBandwidthManager::HasLocalUserPassedRolloutCheck() && BandwidthManagerServiceHandle == UE_INVALID_BANDWIDTH_SERVICE_HANDLE)
1726   Вызывает SubscribeToBandwidthManager()
```

<a id="sym-1424855"></a>

## UE::IoStore::HttpIoDispatcher::FHttpDispatcher::Stop

Source/Runtime/Experimental/IoStore/OnDemand/Private/OnDemandHttpIoDispacher.cpp, строка 1774 · function

```
void UE::IoStore::HttpIoDispatcher::FHttpDispatcher::Stop()
```

AST · строки 1774–1787

```
1776 Объявляет — bool bExpected = false;
1777 Если (bStopRequested.compare_exchange_strong(bExpected, true))
1779   Вызывает WakeUp->Trigger()
1782 Если (FDownlinkBandwidthManager::HasLocalUserPassedRolloutCheck())
1784   Объявляет — FDownlinkBandwidthManager& DBManager = FDownlinkBandwidthManager::Get();
1785   Вызывает DBManager.SetActivationForService(BandwidthManagerServiceHandle, false)
```

<a id="sym-1424856"></a>

## UE::IoStore::HttpIoDispatcher::FHttpDispatcher::Exit

Source/Runtime/Experimental/IoStore/OnDemand/Private/OnDemandHttpIoDispacher.cpp, строка 1789 · function

```
void UE::IoStore::HttpIoDispatcher::FHttpDispatcher::Exit()
```

AST · строки 1789–1794

```
1791 Объявляет — FDownlinkBandwidthManager& DBManager = FDownlinkBandwidthManager::Get();
1792 Вызывает DBManager.UnregisterMonitoredService(BandwidthManagerServiceHandle)
1793 Вызывает DBManager.UnbindToCVarSubscription(BandwidthManagerDelayedSetHandle)
```

<a id="sym-1424857"></a>

## UE::IoStore::HttpIoDispatcher::FHttpDispatcher::Tick

Source/Runtime/Experimental/IoStore/OnDemand/Private/OnDemandHttpIoDispacher.cpp, строка 1796 · function

```
void UE::IoStore::HttpIoDispatcher::FHttpDispatcher::Tick()
```

AST · строки 1796–1805

```
1798 Вызывает FHostGroupManager::Get().Tick(GIasHttpTimeOutMs, bStopRequested)
1802 Вызывает HttpClient->UpdateConnections()
1804 Вызывает ProcessHttpRequests()
```

<a id="sym-1424858"></a>

## UE::IoStore::HttpIoDispatcher::FHttpDispatcher::Shutdown

Source/Runtime/Experimental/IoStore/OnDemand/Private/OnDemandHttpIoDispacher.cpp, строка 1807 · function

```
void UE::IoStore::HttpIoDispatcher::FHttpDispatcher::Shutdown()
```

AST · строки 1807–1814

```
1809 Объявляет — bool bExpected = false;
1810 Если (bStopRequested.compare_exchange_strong(bExpected, true))
1812   Вызывает WakeUp->Trigger()
```

<a id="sym-1424859"></a>

## UE::IoStore::HttpIoDispatcher::FHttpDispatcher::GetHttpStats

Source/Runtime/Experimental/IoStore/OnDemand/Private/OnDemandHttpIoDispacher.cpp, строка 1816 · function

```
void UE::IoStore::HttpIoDispatcher::FHttpDispatcher::GetHttpStats(FOnDemandHttpStats & Out) const
```

Возвращает результат HttpClient->GetHttpStats с аргументами Out. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1816–1819

```
1818 Возвращает HttpClient->GetHttpStats(Out)
```

<a id="sym-1424860"></a>

## UE::IoStore::HttpIoDispatcher::FHttpDispatcher::RegisterHostGroup

Source/Runtime/Experimental/IoStore/OnDemand/Private/OnDemandHttpIoDispacher.cpp, строка 1821 · function

```
FIoStatus UE::IoStore::HttpIoDispatcher::FHttpDispatcher::RegisterHostGroup(const FName & HostGroupName,TConstArrayView<FAnsiString> HostNames,FAnsiStringView TestUrl)
```

AST · строки 1821–1858

```
1823 Объявляет — FIASHostGroup Existing = FHostGroupManager::Get().Find(HostGroupName);
1824 Если (Existing.GetName() == HostGroupName)
1826   Возвращает FIoStatus::Ok
1829 Объявляет — TIoStatusOr<FIASHostGroup> RegisterResult = FHostGroupManager::Get().Register(HostGroupName, TestUrl);
1830 Если (RegisterResult.IsOk() == false)
1832   Возвращает RegisterResult.Status()
1835 Объявляет — FIASHostGroup NewGroup = RegisterResult.ConsumeValueOrDie();
1837 Если (FIoStatus Status = NewGroup.Resolve(HostNames); !Status.IsOk())
1839   Вызывает UE_LOGF(LogHttpIoDispatcher, Warning, "Failed to create host group '%ls'", *HostGroupName.ToString())
1840   Возвращает Status
1843 Вызывает UE_LOGF(LogHttpIoDispatcher, Log, "Registered new host group '%ls'", *HostGroupName.ToString())
1844 Перебор — for (const FAnsiString& HostName : NewGroup.GetHostUrls())
1846   Вызывает UE_LOGF(LogHttpIoDispatcher, Log, "\t* %ls", *FString(HostName))
1849 Если (HostGroupRegisterd.IsBound())
1851   Вызывает HostGroupRegisterd.Broadcast(HostGroupName)
1855 Вызывает WakeUp->Trigger()
1857 Возвращает FIoStatus::Ok
```

<a id="sym-1424861"></a>

## UE::IoStore::HttpIoDispatcher::FHttpDispatcher::IsHostGroupRegistered

Source/Runtime/Experimental/IoStore/OnDemand/Private/OnDemandHttpIoDispacher.cpp, строка 1860 · function

```
bool UE::IoStore::HttpIoDispatcher::FHttpDispatcher::IsHostGroupRegistered(const FName & HostGroup)
```

AST · строки 1860–1864

```
1862 Объявляет — FIASHostGroup Existing = FHostGroupManager::Get().Find(HostGroup);
1863 Возвращает Existing.GetName() == HostGroup
```

<a id="sym-1424862"></a>

## UE::IoStore::HttpIoDispatcher::FHttpDispatcher::IsHostGroupOk

Source/Runtime/Experimental/IoStore/OnDemand/Private/OnDemandHttpIoDispacher.cpp, строка 1866 · function

```
bool UE::IoStore::HttpIoDispatcher::FHttpDispatcher::IsHostGroupOk(const FName & HostGroup)
```

AST · строки 1866–1870

```
1868 Объявляет — FIASHostGroup Existing = FHostGroupManager::Get().Find(HostGroup);
1869 Возвращает Existing.IsConnected()
```

<a id="sym-1424863"></a>

## UE::IoStore::HttpIoDispatcher::FHttpDispatcher::CreateRequest

Source/Runtime/Experimental/IoStore/OnDemand/Private/OnDemandHttpIoDispacher.cpp, строка 1872 · function

```
FIoHttpRequest UE::IoStore::HttpIoDispatcher::FHttpDispatcher::CreateRequest(IIoHttpRequestHandle * & First,IIoHttpRequestHandle * & Last,const FName & HostGroupName,const FIoRelativeUrl & RelativeUrl,const FIoHttpOptions & Options,FIoHttpHeaders && Headers,FIoHttpRequestCompleted && OnCompleted,const FIoHash * ChunkHash)
```

AST · строки 1872–1920

```
1883 Объявляет — FHttpRequest* Request = new FHttpRequest();
1884 Записывает в Request->OnCompleted значение MoveTemp(OnCompleted)
1885 Записывает в Request->Headers значение MoveTemp(Headers)
1886 Записывает в Request->Options значение Options
1887 Записывает в Request->RelativeUrl значение RelativeUrl
1888 Записывает в Request->HostGroupName значение HostGroupName
1889 Вызывает check(Request->Next == nullptr)
1891 Если (ChunkHash != nullptr)
1893   Записывает в Request->ChunkHash значение *ChunkHash
1894   Если (Options.GetCacheKey().IsZero())
1896     Вызывает Request->Options.SetCacheKey(GetCacheKey(*ChunkHash, Options.GetRange()))
1899 Иначе
1901   Записывает в Request->ChunkHash значение FIoHash::Zero
1902   Если (Options.GetCacheKey().IsZero())
1904     Вызывает Request->Options.SetCacheKey(GetCacheKey(HostGroupName, Request->RelativeUrl, Request->Headers, Request->Options))
1908 Если (Last == nullptr)
1910   Вызывает ensure(First == nullptr)
1911   Записывает в First значение Request
1913 Иначе
1915   Записывает в static_cast<FHttpRequest*>(Last)->Next значение Request
1917 Записывает в Last значение Request
1919 Возвращает FIoHttpRequest(Request)
```

<a id="sym-1424864"></a>

## UE::IoStore::HttpIoDispatcher::FHttpDispatcher::IssueRequest

Source/Runtime/Experimental/IoStore/OnDemand/Private/OnDemandHttpIoDispacher.cpp, строка 1922 · function

```
void UE::IoStore::HttpIoDispatcher::FHttpDispatcher::IssueRequest(IIoHttpRequestHandle & Handle)
```

AST · строки 1922–1947

```
1924 Объявляет — bool bWakeUp = false;
1925 Объявляет — FHttpRequest* NextRequest = static_cast<FHttpRequest*>(&Handle);
1927 Цикл с условием — while (NextRequest != nullptr)
1929   Объявляет — FHttpRequest* Request = NextRequest;
1930   Записывает в NextRequest значение Request->Next
1931   Записывает в Request->Next значение nullptr
1934   Вызывает Request->AddRef()
1935   Вызывает Request->Flags.Add(EHttpRequestFlags::Issued)
1936   Если (TryReadFromCache(Request) == false)
1938     Вызывает HttpQueue.Enqueue(Request)
1939     Записывает в bWakeUp значение true
1943 Если (bWakeUp)
1945   Вызывает WakeUp->Trigger()
```

<a id="sym-1424865"></a>

## UE::IoStore::HttpIoDispatcher::FHttpDispatcher::CancelRequest

Source/Runtime/Experimental/IoStore/OnDemand/Private/OnDemandHttpIoDispacher.cpp, строка 1949 · function

```
void UE::IoStore::HttpIoDispatcher::FHttpDispatcher::CancelRequest(FIoHttpRequest Handle)
```

AST · строки 1949–1985

```
1951 Объявляет — FHttpRequest* Request = static_cast<FHttpRequest*>(Handle.GetHandle());
1952 Если (Request == nullptr)
1954   Завершает вызов без значения
1957 Объявляет — const EHttpRequestFlags CurrentFlags = Request->Flags.Get();
1958 Если (EnumHasAnyFlags(CurrentFlags, EHttpRequestFlags::CancelRequested | EHttpRequestFlags::Completing | EHttpRequestFlags::Completed))
1960   Завершает вызов без значения
1962 Вызывает Request->Flags.Add(EHttpRequestFlags::CancelRequested)
1966 Если (EnumHasAnyFlags(CurrentFlags, EHttpRequestFlags::CacheInflight))
1968   Вызывает Cache->Cancel(Request->Buffer)
1971 Если (HttpQueue.Cancel(Request))
1973   Вызывает InflightRequestCount.fetch_add(1, std::memory_order_relaxed)
1974   Вызывает UE::Tasks::Launch(UE_SOURCE_LOCATION, [this, Request] { CompleteRequest(*Request, Request->Buffer, 0, false); }, UE::Tasks::ETaskPriority::BackgroundLow)
1980 Если (GIaxHttpEnableInflightCancellation)
1982   Объявляет — TUniqueLock _(CancellationMutex);
1983   Вызывает Request->CancellationToken.Reset()
```

<a id="sym-1424866"></a>

## UE::IoStore::HttpIoDispatcher::FHttpDispatcher::CancelRequest::__anon45c1392a0a02

Source/Runtime/Experimental/IoStore/OnDemand/Private/OnDemandHttpIoDispacher.cpp, строка 1975 · function

```
UE::IoStore::HttpIoDispatcher::FHttpDispatcher::CancelRequest::__anon45c1392a0a02
```

Лямбда AST · строки 1975–1977

```
1974 Захват лямбды — [this, Request]
1976 Вызывает CompleteRequest(*Request, Request->Buffer, 0, false)
```

<a id="sym-1424867"></a>

## UE::IoStore::HttpIoDispatcher::FHttpDispatcher::UpdateRequestPriority

Source/Runtime/Experimental/IoStore/OnDemand/Private/OnDemandHttpIoDispacher.cpp, строка 1987 · function

```
void UE::IoStore::HttpIoDispatcher::FHttpDispatcher::UpdateRequestPriority(FIoHttpRequest Handle,int32 NewPriority)
```

AST · строки 1987–1998

```
1989 Объявляет — FHttpRequest* Request = static_cast<FHttpRequest*>(Handle.GetHandle());
1990 Если (Request == nullptr)
1992   Завершает вызов без значения
1995 Вызывает UE_LOGF(LogHttpIoDispatcher, Verbose, "Updating request priority, SeqNo=%u, Priority=%d, NewPriority=%d", Request->SeqNo, Request->Options.GetPriority(), NewPriority)
1997 Вызывает HttpQueue.Reprioritize(Request, NewPriority)
```

<a id="sym-1424868"></a>

## UE::IoStore::HttpIoDispatcher::FHttpDispatcher::CacheResponse

Source/Runtime/Experimental/IoStore/OnDemand/Private/OnDemandHttpIoDispacher.cpp, строка 2000 · function

```
FIoStatus UE::IoStore::HttpIoDispatcher::FHttpDispatcher::CacheResponse(const FIoHttpResponse & Response)
```

AST · строки 2000–2021

```
2002 Если (Response.IsCached())
2004   Возвращает EIoErrorCode::Ok
2009 Если (!GHttpCacheEnabled || !Cache.IsValid())
2011   Возвращает EIoErrorCode::Ok
2014 Если (Response.GetErrorCode() != EIoErrorCode::Ok || Response.GetCacheKey().IsZero() || Response.GetBody().GetSize() == 0)
2016   Возвращает EIoErrorCode::InvalidParameter
2019 Объявляет — FIoBuffer Copy(Response.GetBody());
2020 Возвращает Cache->Put(Response.GetCacheKey(), Copy)
```

<a id="sym-1424869"></a>

## UE::IoStore::HttpIoDispatcher::FHttpDispatcher::UpdateThreadPriorityIfNeeded

Source/Runtime/Experimental/IoStore/OnDemand/Private/OnDemandHttpIoDispacher.cpp, строка 2023 · function

```
void UE::IoStore::HttpIoDispatcher::FHttpDispatcher::UpdateThreadPriorityIfNeeded()
```

AST · строки 2023–2035

```
2026 Объявляет — int32 ThreadPriorityIndex = FMath::Clamp(GOnDemandBackendThreadPriorityIndex, 0, (int32)UE_ARRAY_COUNT(GThreadPriorities) - 1);
2027 Объявляет — EThreadPriority DesiredThreadPriority = (EThreadPriority)GThreadPriorities[ThreadPriorityIndex];
2028 Если (DesiredThreadPriority != ThreadPriority)
2030   Вызывает UE_LOGFMT(LogHttpIoDispatcher, Log, "Updated IoService.Http thread priority to '{0}'", LexToString(DesiredThreadPriority))
2032   Вызывает FPlatformProcess::SetThreadPriority(DesiredThreadPriority)
2033   Записывает в ThreadPriority значение DesiredThreadPriority
```

<a id="sym-1424870"></a>

## UE::IoStore::HttpIoDispatcher::FHttpDispatcher::TryCreateHttpClient

Source/Runtime/Experimental/IoStore/OnDemand/Private/OnDemandHttpIoDispacher.cpp, строка 2037 · function

```
bool UE::IoStore::HttpIoDispatcher::FHttpDispatcher::TryCreateHttpClient()
```

AST · строки 2037–2055

```
2040 Объявляет — const int32 MaxNumberOfConnections = FMath::Clamp(GIasHttpConnectionCount, 1, (int32)MAX_uint16);
2041 Вызывает UE_CLOGF(MaxNumberOfConnections != GIasHttpConnectionCount, LogHttpIoDispatcher, Error, "ias.HttpConnectionCount (%d) outside of valid range 1-%d", GIasHttpConnectionCount, MAX_uint16)
2043 Записывает в HttpClient значение FMultiEndpointHttpClient::Create(FMultiEndpointHttpClientConfig { .MaxConnectionCount = MaxNumberOfConnections, .ReceiveBufferSize = GIasHttpRecvBufKiB >= 0 ? GIasHttpRecvBufKiB << 10 : -1, .SendBufferSize = GIasHttpSendBufKiB >= 0 ? GIasHttpSendBufKiB << 10 : -1, .MaxRetryCount = GIasHttpRetryCount, .TimeoutMs = GIasHttpFailTimeOutMs, .Redirects = EHttpRedirects::Follow, .bAllowChunkedTransfer = true })
2054 Возвращает HttpClient.IsValid()
```

<a id="sym-1424871"></a>

## UE::IoStore::HttpIoDispatcher::FHttpDispatcher::RecreateHttpClientIfNeeded

Source/Runtime/Experimental/IoStore/OnDemand/Private/OnDemandHttpIoDispacher.cpp, строка 2057 · function

```
void UE::IoStore::HttpIoDispatcher::FHttpDispatcher::RecreateHttpClientIfNeeded()
```

AST · строки 2057–2077

```
2059 Если (bRecreateHttpClient.exchange(false))
2061   Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(FHttpDispatcher::RecreateHttpClientIfNeeded)
2065   Объявляет — TUniquePtr<FMultiEndpointHttpClient> OldHttpClient = MoveTemp(HttpClient);
2066   Если (TryCreateHttpClient())
2068     Вызывает OldHttpClient.Reset()
2069     Вызывает UE_LOGFMT(LogIas, Display, "FHttpDispatcher: Successfully created a new http client for use")
2071   Иначе
2073     Записывает в HttpClient значение MoveTemp(OldHttpClient)
2074     Вызывает UE_LOGFMT(LogIas, Warning, "FHttpDispatcher: Failed to create a new http client, the existing client will continue to be used")
```

<a id="sym-1424872"></a>

## UE::IoStore::HttpIoDispatcher::FHttpDispatcher::EvictFromCache

Source/Runtime/Experimental/IoStore/OnDemand/Private/OnDemandHttpIoDispacher.cpp, строка 2079 · function

```
FIoStatus UE::IoStore::HttpIoDispatcher::FHttpDispatcher::EvictFromCache(const FIoHttpResponse & Response)
```

AST · строки 2079–2094

```
2083 Если (!GHttpCacheEnabled || !Cache.IsValid())
2085   Возвращает EIoErrorCode::Ok
2088 Если (Response.GetErrorCode() != EIoErrorCode::Ok || Response.GetCacheKey().IsZero())
2090   Возвращает EIoErrorCode::InvalidParameter
2093 Возвращает Cache->Evict(Response.GetCacheKey())
```

<a id="sym-1424873"></a>

## UE::IoStore::HttpIoDispatcher::FHttpDispatcher::TryReadFromCache

Source/Runtime/Experimental/IoStore/OnDemand/Private/OnDemandHttpIoDispacher.cpp, строка 2096 · function

```
bool UE::IoStore::HttpIoDispatcher::FHttpDispatcher::TryReadFromCache(FHttpRequest * Request)
```

AST · строки 2096–2156

```
2098 Если (!GHttpCacheEnabled || !Cache.IsValid())
2100   Возвращает false
2103 Если (EnumHasAnyFlags(Request->Options.GetFlags(), EIoHttpFlags::ReadCache) == false)
2105   Возвращает false
2108 Вызывает Request->Flags.Add(EHttpRequestFlags::CacheInflight)
2109 Объявляет — const EIoErrorCode CacheStatus = Cache->Get(Request->Options.GetCacheKey(), Request->Buffer);
2110 Если (CacheStatus == EIoErrorCode::Ok)
2112   Вызывает InflightRequestCount.fetch_add(1, std::memory_order_relaxed)
2114   Вызывает UE::Tasks::Launch(UE_SOURCE_LOCATION, [this, Request] { CompleteRequest(*Request, Request->Buffer, 200, true); }, UE::Tasks::ETaskPriority::BackgroundLow)
2119   Возвращает true
2122 Если (CacheStatus == EIoErrorCode::FileNotOpen)
2124   Вызывает InflightRequestCount.fetch_add(1, std::memory_order_relaxed)
2125   Объявляет — UE::Tasks::FTaskEvent OnReadyEvent(TEXT("HttpCacheReadComplete"));
2127   Вызывает Launch(UE_SOURCE_LOCATION, [this, Request] { if (Request->CacheStatus == EIoErrorCode::Ok) { CompleteRequest(*Request, Request->Buffer, 200, true); } else if ((Request->CacheStatus == EIoErrorCode::Cancelled) || Request->Flags.HasAny(EHttpRequestFlags::CancelRequested) || bStopRequested.load(std::memory_order_relaxed)) { CompleteRequest(*Request, Request->Buffer, 0, false); } else { if (Request->CacheStatus == EIoErrorCode::ReadError) { FOnDemandIoBackendStats::Get()->OnCacheError(); } ensure(InflightRequestCount.fetch_sub(1, std::memory_order_relaxed) > 0); HttpQueue.Enqueue(Request); WakeUp->Trigger(); } }, OnReadyEvent, UE::Tasks::ETaskPriority::BackgroundLow)
2150   Вызывает Cache->Materialize(Request->Options.GetCacheKey(), Request->Buffer, Request->CacheStatus, MoveTemp(OnReadyEvent))
2152   Возвращает true
2155 Возвращает false
```

<a id="sym-1424874"></a>

## UE::IoStore::HttpIoDispatcher::FHttpDispatcher::TryReadFromCache::__anon45c1392a0b02

Source/Runtime/Experimental/IoStore/OnDemand/Private/OnDemandHttpIoDispacher.cpp, строка 2115 · function

```
UE::IoStore::HttpIoDispatcher::FHttpDispatcher::TryReadFromCache::__anon45c1392a0b02
```

Лямбда AST · строки 2115–2117

```
2114 Захват лямбды — [this, Request]
2116 Вызывает CompleteRequest(*Request, Request->Buffer, 200, true)
```

<a id="sym-1424875"></a>

## UE::IoStore::HttpIoDispatcher::FHttpDispatcher::TryReadFromCache::__anon45c1392a0c02

Source/Runtime/Experimental/IoStore/OnDemand/Private/OnDemandHttpIoDispacher.cpp, строка 2128 · function

```
UE::IoStore::HttpIoDispatcher::FHttpDispatcher::TryReadFromCache::__anon45c1392a0c02
```

Лямбда AST · строки 2128–2148

```
2127 Захват лямбды — [this, Request]
2129 Если (Request->CacheStatus == EIoErrorCode::Ok)
2131   Вызывает CompleteRequest(*Request, Request->Buffer, 200, true)
2133 Иначе
2133   Если ((Request->CacheStatus == EIoErrorCode::Cancelled) || Request->Flags.HasAny(EHttpRequestFlags::CancelRequested) || bStopRequested.load(std::memory_order_relaxed))
2135     Вызывает CompleteRequest(*Request, Request->Buffer, 0, false)
2137   Иначе
2139     Если (Request->CacheStatus == EIoErrorCode::ReadError)
2141       Вызывает FOnDemandIoBackendStats::Get()->OnCacheError()
2144     Вызывает ensure(InflightRequestCount.fetch_sub(1, std::memory_order_relaxed) > 0)
2145     Вызывает HttpQueue.Enqueue(Request)
2146     Вызывает WakeUp->Trigger()
```

<a id="sym-1424876"></a>

## UE::IoStore::HttpIoDispatcher::FHttpDispatcher::ProcessHttpRequests

Source/Runtime/Experimental/IoStore/OnDemand/Private/OnDemandHttpIoDispacher.cpp, строка 2158 · function

```
bool UE::IoStore::HttpIoDispatcher::FHttpDispatcher::ProcessHttpRequests()
```

AST · строки 2158–2296

```
2160 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(FHttpDispatcher::ProcessHttpRequests)
2162 Вызывает RecreateHttpClientIfNeeded()
2164 Объявляет — const int32 MaxConcurrentRequests = CalculateRequestQueueLengthMax();
2165 Объявляет — int32 NumConcurrentRequests = 0;
2167 Объявляет — FHttpRequest* NextHttpRequest = DequeueHttpRequests();
2168 Если (NextHttpRequest == nullptr)
2170   Возвращает false
2173 Объявляет — TAnsiStringBuilder<128> Url;
2174 Объявляет — TAnsiStringBuilder<41> HashString;
2176 Цикл с условием — while (NextHttpRequest)
2178   Цикл с условием — while (NextHttpRequest)
2180     Объявляет — FHttpRequest* HttpRequest = NextHttpRequest;
2181     Записывает в NextHttpRequest значение nullptr
2183     Вызывает ensure(!HttpRequest->Flags.HasAny(EHttpRequestFlags::HttpQueued | EHttpRequestFlags::CacheInflight))
2184     Вызывает FOnDemandIoBackendStats::Get()->OnHttpStarted(HttpRequest->GetHttpRequestType())
2186     Объявляет — FIASHostGroup HostGroup = FHostGroupManager::Get().Find(HttpRequest->HostGroupName);
2187     Если (!HostGroup.IsConnected() || ShouldSimulateError(HttpRequest->GetHttpRequestType()))
2191       Объявляет — const bool bWasCanceled = !HostGroup.IsConnected();
2192       Вызывает FOnDemandIoBackendStats::Get()->OnHttpCompleted(HttpRequest->GetHttpRequestType(), 0, 0, 0, 0, 0, bWasCanceled)
2193       Вызывает CompleteRequest(*HttpRequest, HttpRequest->Buffer, 0, false)
2195       Вызывает check(NextHttpRequest == nullptr)
2196       Записывает в NextHttpRequest значение DequeueHttpRequests()
2197       Переходит к следующей итерации — continue;
2200     Вызывает Url.Reset()
2201     Вызывает HashString.Reset()
2203     Объявляет — TArray<FAnsiString> Headers;
2204     Объявляет — TArray<FIoOffsetAndLength> Ranges;
2206     Объявляет — const bool bGenericHttpRequest = HttpRequest->ChunkHash.IsZero();
2207     Если (bGenericHttpRequest)
2209       Вызывает ensure(HttpRequest->Next == nullptr)
2210       Операция — Url << *HttpRequest->RelativeUrl
2211       Записывает в Headers значение MoveTemp(HttpRequest->Headers).ToArray()
2213     Иначе
2216       Операция — HashString << HttpRequest->ChunkHash
2217       Операция — Url << *HttpRequest->RelativeUrl << "/" << HashString.ToView().Left(2) << "/" << HashString << UE::IoStore::Serialization::FOnDemandFileExt::Partition
2221       Записывает в Ranges значение GetTotalRange(HttpRequest)
2224     Ветка препроцессора — #if UE_ALLOW_ERROR_SIMULATION
2225       Если (RequestErrorSimulator.ShouldSimulateInvalidUrl(HttpRequest->GetHttpRequestType()))
2227         Операция — Url << "-DebugInvalidUrl"
2231     Операция — NumConcurrentRequests++
2232     Объявляет — EMultiEndpointRequestFlags Flags = EnumHasAnyFlags(HttpRequest->Options.GetFlags(), EIoHttpFlags::ResponseHeaders) ? EMultiEndpointRequestFlags::ResponseHeaders : EMultiEndpointRequestFlags::None;
2237     Вызывает TRACE_REQUEST_STARTED(HttpRequest, Url.ToString())
2238     Объявляет — FMultiEndpointHttpClient::FHttpTicketId TicketId = HttpClient->Get(HostGroup.GetUnderlyingHostGroup(), Url, MoveTemp(Ranges), MoveTemp(Headers), Flags, [this, HttpRequest, &NumConcurrentRequests, HostGroup = MoveTemp(HostGroup)] (FMultiEndpointHttpClientResponse&& HttpResponse) mutable { TRACE_REQUEST_COMPLETED(HttpRequest, HttpResponse, HostGroup); FOnDemandIoBackendStats::Get()->OnHttpCompleted( HttpRequest->GetHttpRequestType(), HttpResponse.StatusCode, HttpResponse.Body.GetSize(), HttpResponse.Sample.GetTotalMs(), HttpResponse.RetryCount, HttpResponse.CDNCacheStatus, HttpResponse.IsCanceled()); NumConcurrentRequests--; CompleteCancellationToken(HttpRequest); UpdateHostGroup(HostGroup, HttpResponse); UE::Tasks::Launch( UE_SOURCE_LOCATION, [this, HttpRequest, HttpResponse = MoveTemp(HttpResponse)]() mutable { CompleteHttpRequest(*HttpRequest, MoveTemp(HttpResponse)); }, UE::Tasks::ETaskPriority::BackgroundLow); });
2264     Вызывает ApplyCancellationToken(HttpRequest, TicketId)
2266     Если (NumConcurrentRequests >= MaxConcurrentRequests)
2268       Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(FHttpDispatcher::TickHttpSaturated)
2270       Цикл с условием — while (NumConcurrentRequests >= MaxConcurrentRequests) //-V654
2272         Вызывает HttpClient->Tick(MAX_uint32, GetHttpRateLimitKiBPerSecond())
2276     Вызывает check(NextHttpRequest == nullptr)
2277     Записывает в NextHttpRequest значение DequeueHttpRequests()
2281   Вызывает check(NextHttpRequest == nullptr)
2284   Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(FHttpDispatcher::TickHttp)
2285   Цикл с условием — while (NextHttpRequest == nullptr && HttpClient->Tick(GIasHttpPollTimeoutMs, GetHttpRateLimitKiBPerSecond()))
2287     Записывает в NextHttpRequest значение DequeueHttpRequests()
2293 Вызывает check(NumConcurrentRequests == 0)
2295 Возвращает true
```

<a id="sym-1424877"></a>

## UE::IoStore::HttpIoDispatcher::FHttpDispatcher::ProcessHttpRequests::__anon45c1392a0d02

Source/Runtime/Experimental/IoStore/OnDemand/Private/OnDemandHttpIoDispacher.cpp, строка 2241 · function

```
UE::IoStore::HttpIoDispatcher::FHttpDispatcher::ProcessHttpRequests::__anon45c1392a0d02(FMultiEndpointHttpClientResponse&& HttpResponse)
```

Лямбда AST · строки 2241–2262

```
2239 Захват лямбды — [this, HttpRequest, &NumConcurrentRequests, HostGroup = MoveTemp(HostGroup)]
2242 Вызывает TRACE_REQUEST_COMPLETED(HttpRequest, HttpResponse, HostGroup)
2243 Вызывает FOnDemandIoBackendStats::Get()->OnHttpCompleted( HttpRequest->GetHttpRequestType(), HttpResponse.StatusCode, HttpResponse.Body.GetSize(), HttpResponse.Sample.GetTotalMs(), HttpResponse.RetryCount, HttpResponse.CDNCacheStatus, HttpResponse.IsCanceled())
2251 Операция — NumConcurrentRequests--
2253 Вызывает CompleteCancellationToken(HttpRequest)
2254 Вызывает UpdateHostGroup(HostGroup, HttpResponse)
2256 Вызывает UE::Tasks::Launch( UE_SOURCE_LOCATION, [this, HttpRequest, HttpResponse = MoveTemp(HttpResponse)]() mutable { CompleteHttpRequest(*HttpRequest, MoveTemp(HttpResponse)); }, UE::Tasks::ETaskPriority::BackgroundLow)
```

<a id="sym-1424878"></a>

## UE::IoStore::HttpIoDispatcher::FHttpDispatcher::ProcessHttpRequests::__anon45c1392a0d02::__anon45c1392a0e02

Source/Runtime/Experimental/IoStore/OnDemand/Private/OnDemandHttpIoDispacher.cpp, строка 2259 · function

```
UE::IoStore::HttpIoDispatcher::FHttpDispatcher::ProcessHttpRequests::__anon45c1392a0d02::__anon45c1392a0e02()
```

Лямбда AST · строки 2259–2261

```
2258 Захват лямбды — [this, HttpRequest, HttpResponse = MoveTemp(HttpResponse)]
2260 Вызывает CompleteHttpRequest(*HttpRequest, MoveTemp(HttpResponse))
```

<a id="sym-1424879"></a>

## UE::IoStore::HttpIoDispatcher::FHttpDispatcher::CancelRemainingHttpRequests

Source/Runtime/Experimental/IoStore/OnDemand/Private/OnDemandHttpIoDispacher.cpp, строка 2298 · function

```
void UE::IoStore::HttpIoDispatcher::FHttpDispatcher::CancelRemainingHttpRequests()
```

AST · строки 2298–2311

```
2300 Цикл с условием — while (FHttpRequest* Requests = HttpQueue.Dequeue())
2302   Цикл — for (FHttpRequest* It = Requests; It != nullptr; It = It->Next)
2304     Вызывает It->Flags.Add(EHttpRequestFlags::CancelRequested)
2307   Вызывает InflightRequestCount.fetch_add(1, std::memory_order_relaxed)
2308   Объявляет — FIoBuffer Buffer;
2309   Вызывает CompleteRequest(*Requests, Buffer, 0, false)
```

<a id="sym-1424880"></a>

## UE::IoStore::HttpIoDispatcher::FHttpDispatcher::DequeueHttpRequests

Source/Runtime/Experimental/IoStore/OnDemand/Private/OnDemandHttpIoDispacher.cpp, строка 2313 · function

```
FHttpRequest * UE::IoStore::HttpIoDispatcher::FHttpDispatcher::DequeueHttpRequests()
```

AST · строки 2313–2328

```
2316 Если (bRecreateHttpClient.load(std::memory_order_relaxed) || bStopRequested.load(std::memory_order_relaxed))
2318   Возвращает nullptr
2321 Если (FHttpRequest* Requests = HttpQueue.Dequeue())
2323   Вызывает InflightRequestCount.fetch_add(1, std::memory_order_relaxed)
2324   Возвращает Requests
2327 Возвращает nullptr
```

<a id="sym-1424881"></a>

## UE::IoStore::HttpIoDispatcher::FHttpDispatcher::CompleteHttpRequest

Source/Runtime/Experimental/IoStore/OnDemand/Private/OnDemandHttpIoDispacher.cpp, строка 2330 · function

```
void UE::IoStore::HttpIoDispatcher::FHttpDispatcher::CompleteHttpRequest(FHttpRequest & Request,FMultiEndpointHttpClientResponse && HttpResponse)
```

AST · строки 2330–2333

```
2332 Вызывает CompleteRequest(Request, MoveTemp(HttpResponse.Headers), HttpResponse.Body, HttpResponse.StatusCode, false)
```

<a id="sym-1424882"></a>

## UE::IoStore::HttpIoDispatcher::FHttpDispatcher::CompleteRequest

Source/Runtime/Experimental/IoStore/OnDemand/Private/OnDemandHttpIoDispacher.cpp, строка 2335 · function

```
void UE::IoStore::HttpIoDispatcher::FHttpDispatcher::CompleteRequest(FHttpRequest & Request,TArray<FAnsiString> && Headers,const FResponseBody & ResponseBody,const uint32 StatusCode,bool bCached)
```

AST · строки 2335–2399

```
2337 Ветка препроцессора — #if UE_ALLOW_CACHE_POISONING
2338   Если (GIasPoisonCache && bCached)
2340     Объявляет — FIoBuffer Body = ResponseBody.GetBody();
2341     Цикл — for (uint64 Index = 0; Index < Body.GetSize(); Index++)
2343       Записывает в Body.GetData()[Index] значение 0x4d
2348 Объявляет — FHttpRequest* NextRequest = &Request;
2350 Цикл с условием — while (NextRequest != nullptr)
2352   Объявляет — FHttpRequest* ToComplete = NextRequest;
2353   Записывает в NextRequest значение ToComplete->Next
2354   Записывает в ToComplete->Next значение nullptr
2356   Объявляет — uint32 RequestStatusCode = StatusCode;
2358   Вызывает ensure(!ToComplete->Flags.HasAny(EHttpRequestFlags::Completing | EHttpRequestFlags::Completed))
2359   Вызывает ToComplete->Flags.Add(EHttpRequestFlags::Completing)
2360   Вызывает ToComplete->Flags.Remove(EHttpRequestFlags::CacheInflight | EHttpRequestFlags::HttpInflight)
2362   Объявляет — const FIoHttpRange& Range = ToComplete->Options.GetRange();
2363   Объявляет — EIoErrorCode CompletionStatus = IsHttpStatusOk(StatusCode) ? EIoErrorCode::Ok : EIoErrorCode::ReadError;
2365   Объявляет — FIoBuffer Body;
2367   Если (ToComplete->Flags.HasAny(EHttpRequestFlags::CancelRequested))
2369     Записывает в CompletionStatus значение EIoErrorCode::Cancelled
2370     Записывает в RequestStatusCode значение 0
2372   Иначе
2372     Если (bCached)
2374       Записывает в Body значение ResponseBody.GetData(FIoOffsetAndLength())
2376     Иначе
2378       Записывает в Body значение ResponseBody.GetData(Range.ToOffsetAndLength())
2381   Объявляет — const EIoHttpResponseFlags Flags = bCached ? EIoHttpResponseFlags::Cached : EIoHttpResponseFlags::None;
2382   Объявляет — FIoHttpRequestCompleted OnCompleted = MoveTemp(ToComplete->OnCompleted);
2383   Объявляет — TArray<FAnsiString> HeadersCopy = Headers;
2385   Вызывает OnCompleted(FIoHttpResponse( ToComplete->Options.GetCacheKey(), FIoHttpHeaders::Create(MoveTemp(HeadersCopy)), MoveTemp(Body), CompletionStatus, RequestStatusCode, Flags))
2393   Вызывает ToComplete->Flags.Add(EHttpRequestFlags::Completed)
2394   Вызывает ToComplete->CompletionStatus.store(CompletionStatus, std::memory_order_seq_cst)
2395   Вызывает ToComplete->Release()
2398 Вызывает ensure(InflightRequestCount.fetch_sub(1, std::memory_order_relaxed) > 0)
```

<a id="sym-1424883"></a>

## UE::IoStore::HttpIoDispatcher::FHttpDispatcher::OnPauseCommand

Source/Runtime/Experimental/IoStore/OnDemand/Private/OnDemandHttpIoDispacher.cpp, строка 2403 · function

```
void UE::IoStore::HttpIoDispatcher::FHttpDispatcher::OnPauseCommand(bool bShouldPause,const TArray<FString> & Args,FOutputDevice & Ar)
```

AST · строки 2403–2438

```
2405 Если (Args.Num() > 1)
2407   Вызывает UE_CVAR_ERROR_LOG(TEXT("Too many args for command, either 0 (all) or 1 (IAD/IAS) expected"))
2408   Завершает вызов без значения
2411 Объявляет — EHttpRequestTypeFilter Filter = EHttpRequestTypeFilter::All;
2413 Если (!Args.IsEmpty())
2415   Если (Args[0] == TEXT("IAD"))
2417     Записывает в Filter значение EHttpRequestTypeFilter::Installed
2419   Иначе
2419     Если (Args[0] == TEXT("IAS"))
2421       Записывает в Filter значение EHttpRequestTypeFilter::Streaming
2423     Иначе
2425       Вызывает UE_CVAR_ERROR_LOG(TEXT("Invalid arg for command, expecting 'IAD' or 'IAS'"))
2426       Завершает вызов без значения
2430 Вызывает HttpQueue.OnTogglePause(bShouldPause, Filter)
2432 Если (!bShouldPause)
2436   Вызывает WakeUp->Trigger()
```

<a id="sym-1424884"></a>

## UE::IoStore::HttpIoDispatcher::FHttpDispatcher::ShouldSimulateError

Source/Runtime/Experimental/IoStore/OnDemand/Private/OnDemandHttpIoDispacher.cpp, строка 2442 · function

```
bool UE::IoStore::HttpIoDispatcher::FHttpDispatcher::ShouldSimulateError(EHttpRequestType RequestType)
```

AST · строки 2442–2449

```
2444 Ветка препроцессора — #if UE_ALLOW_ERROR_SIMULATION
2445   Возвращает RequestErrorSimulator.ShouldSimulateError(RequestType)
2446   Ветка препроцессора — #else
2447     Возвращает false
```

<a id="sym-1424885"></a>

## UE::IoStore::HttpIoDispatcher::FHttpDispatcher::ApplyCancellationToken

Source/Runtime/Experimental/IoStore/OnDemand/Private/OnDemandHttpIoDispacher.cpp, строка 2450 · function

```
void UE::IoStore::HttpIoDispatcher::FHttpDispatcher::ApplyCancellationToken(FHttpRequest * RequestChain,FMultiEndpointHttpClient::FHttpTicketId TicketId)
```

AST · строки 2450–2465

```
2452 Объявляет — TUniqueLock _(CancellationMutex);
2454 Объявляет — TSharedPtr<FCancellationToken> Token = MakeShared<FCancellationToken>(*HttpClient.Get(), TicketId);
2456 Цикл с условием — while (RequestChain != nullptr)
2458   Если (!RequestChain->Flags.HasAny(EHttpRequestFlags::CancelRequested))
2460     Записывает в RequestChain->CancellationToken значение Token
2463   Записывает в RequestChain значение RequestChain->Next
```

<a id="sym-1424886"></a>

## UE::IoStore::HttpIoDispatcher::FHttpDispatcher::CompleteCancellationToken

Source/Runtime/Experimental/IoStore/OnDemand/Private/OnDemandHttpIoDispacher.cpp, строка 2467 · function

```
void UE::IoStore::HttpIoDispatcher::FHttpDispatcher::CompleteCancellationToken(FHttpRequest * RequestChain)
```

AST · строки 2467–2482

```
2469 Объявляет — TUniqueLock _(CancellationMutex);
2471 Цикл с условием — while (RequestChain != nullptr)
2473   Если (RequestChain->CancellationToken)
2475     Вызывает RequestChain->CancellationToken->OnRequestCompleted()
2477     Завершает вызов без значения
2480   Записывает в RequestChain значение RequestChain->Next
```

<a id="sym-1424887"></a>

## UE::IoStore::HttpIoDispatcher::FHttpDispatcher::UpdateHostGroup

Source/Runtime/Experimental/IoStore/OnDemand/Private/OnDemandHttpIoDispacher.cpp, строка 2484 · function

```
void UE::IoStore::HttpIoDispatcher::FHttpDispatcher::UpdateHostGroup(FIASHostGroup & Hostgroup,const FMultiEndpointHttpClientResponse & Response) const
```

AST · строки 2484–2497

```
2486 Если (Response.IsOk())
2488   Вызывает Hostgroup.OnSuccessfulResponse()
2490 Иначе
2490   Если (!Response.IsCanceled())
2492     Если (Hostgroup.OnFailedResponse())
2494       Вызывает FOnDemandIoBackendStats::Get()->OnHttpDisconnected()
```

<a id="sym-1424888"></a>

## UE::IoStore::MakeOnDemanHttpIoDispatcher

Source/Runtime/Experimental/IoStore/OnDemand/Private/OnDemandHttpIoDispacher.cpp, строка 2502 · function

```
TSharedPtr<IOnDemandHttpIoDispatcher> UE::IoStore::MakeOnDemanHttpIoDispatcher(TUniquePtr<class IIasCache> && Cache)
```

AST · строки 2502–2505

```
2504 Возвращает MakeShared<HttpIoDispatcher::FHttpDispatcher>(MoveTemp(Cache))
```

<a id="sym-1424889"></a>

## UE::IoStore::IOnDemandHttpIoDispatcher::~IOnDemandHttpIoDispatcher

Source/Runtime/Experimental/IoStore/OnDemand/Private/OnDemandHttpIoDispatcher.h, строка 26 · prototype

```
UE::IoStore::IOnDemandHttpIoDispatcher::~IOnDemandHttpIoDispatcher()
```

Явное объявление · строки 26–26

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1424890"></a>

## UE::IoStore::MakeOnDemanHttpIoDispatcher

Source/Runtime/Experimental/IoStore/OnDemand/Private/OnDemandHttpIoDispatcher.h, строка 29 · prototype

```
TSharedPtr<IOnDemandHttpIoDispatcher> UE::IoStore::MakeOnDemanHttpIoDispatcher(TUniquePtr<class IIasCache> && Cache)
```

[Разбор связанной реализации](symbols-1425.md#sym-1424888)

<a id="sym-1424891"></a>

## UE::IoStore::GetHttpCacheKey

Source/Runtime/Experimental/IoStore/OnDemand/Private/OnDemandHttpIoDispatcherBackend.cpp, строка 45 · function

```
FIoHash UE::IoStore::GetHttpCacheKey(const FOnDemandChunkHash & ChunkHash,const FIoHttpRange & Range)
```

AST · строки 45–52

```
47 Объявляет — FIoHashBuilder HashBuilder;
48 Вызывает HashBuilder.Update(ChunkHash.GetData(), sizeof(FOnDemandChunkHash::ByteArray))
49 Вызывает HashBuilder.Update(&Range, sizeof(FIoHttpRange))
51 Возвращает HashBuilder.Finalize()
```

<a id="sym-1424892"></a>

## UE::IoStore::FHttpIoDispatcherBackend::FResolvedRequest::FResolvedRequest

Source/Runtime/Experimental/IoStore/OnDemand/Private/OnDemandHttpIoDispatcherBackend.cpp, строка 62 · function

```
UE::IoStore::FHttpIoDispatcherBackend::FResolvedRequest::FResolvedRequest(FIoRequestImpl & InRequest,FOnDemandChunkInfo && InChunkInfo,const FIoOffsetAndLength & InChunkRange)
```

AST · строки 62–70

```
63 Инициализирует — : DispatcherRequest(&InRequest) , ChunkInfo(MoveTemp(InChunkInfo)) , ChunkRange(InChunkRange) , StartTimeCycles(FPlatformTime::Cycles64())
68 Вызывает check(DispatcherRequest->BackendData == nullptr)
69 Записывает в DispatcherRequest->BackendData значение this
```

<a id="sym-1424893"></a>

## UE::IoStore::FHttpIoDispatcherBackend::FResolvedRequest::Get

Source/Runtime/Experimental/IoStore/OnDemand/Private/OnDemandHttpIoDispatcherBackend.cpp, строка 72 · function

```
FResolvedRequest * UE::IoStore::FHttpIoDispatcherBackend::FResolvedRequest::Get(FIoRequestImpl & DispatcherRequest)
```

AST · строки 72–75

```
74 Возвращает reinterpret_cast<FResolvedRequest*>(DispatcherRequest.BackendData)
```

<a id="sym-1424894"></a>

## UE::IoStore::FHttpIoDispatcherBackend::FResolvedRequest::Create

Source/Runtime/Experimental/IoStore/OnDemand/Private/OnDemandHttpIoDispatcherBackend.cpp, строка 77 · function

```
FResolvedRequest * UE::IoStore::FHttpIoDispatcherBackend::FResolvedRequest::Create(FIoRequestImpl & DispatcherRequest,FOnDemandChunkInfo && ChunkInfo,const FIoOffsetAndLength & ChunkRange)
```

AST · строки 77–81

```
79 Объявляет — TUniqueLock Lock(AllocatorMutex);
80 Возвращает Allocator.Construct(DispatcherRequest, MoveTemp(ChunkInfo), ChunkRange)
```

<a id="sym-1424895"></a>

## UE::IoStore::FHttpIoDispatcherBackend::FResolvedRequest::Release

Source/Runtime/Experimental/IoStore/OnDemand/Private/OnDemandHttpIoDispatcherBackend.cpp, строка 83 · function

```
void UE::IoStore::FHttpIoDispatcherBackend::FResolvedRequest::Release(FResolvedRequest * ResolvedRequest)
```

AST · строки 83–91

```
85 Если (1 == ResolvedRequest->RefCount.fetch_sub(1, std::memory_order_acq_rel))
87   Вызывает ResolvedRequest->~FResolvedRequest()
88   Объявляет — TUniqueLock Lock(AllocatorMutex);
89   Вызывает Allocator.Free(ResolvedRequest)
```

<a id="sym-1424896"></a>

## UE::IoStore::FHttpIoDispatcherBackend::FHttpIoDispatcherBackend

Source/Runtime/Experimental/IoStore/OnDemand/Private/OnDemandHttpIoDispatcherBackend.cpp, строка 107 · prototype

```
UE::IoStore::FHttpIoDispatcherBackend::FHttpIoDispatcherBackend(FOnDemandIoStore & IoStore)
```

[Разбор связанной реализации](symbols-1425.md#sym-1424912)

<a id="sym-1424897"></a>

## UE::IoStore::FHttpIoDispatcherBackend::SetOptionalBulkDataEnabled

Source/Runtime/Experimental/IoStore/OnDemand/Private/OnDemandHttpIoDispatcherBackend.cpp, строка 109 · prototype

```
void UE::IoStore::FHttpIoDispatcherBackend::SetOptionalBulkDataEnabled(bool bEnabled)
```

[Разбор связанной реализации](symbols-1425.md#sym-1424913)

Комментарий исходника

```
IOnDemandHttpIoDispatcherBackend
```

<a id="sym-1424898"></a>

## UE::IoStore::FHttpIoDispatcherBackend::ReportAnalytics

Source/Runtime/Experimental/IoStore/OnDemand/Private/OnDemandHttpIoDispatcherBackend.cpp, строка 110 · prototype

```
void UE::IoStore::FHttpIoDispatcherBackend::ReportAnalytics(TArray<FAnalyticsEventAttribute> & OutAnalyticsArray) const
```

[Разбор связанной реализации](symbols-1425.md#sym-1424914)

<a id="sym-1424899"></a>

## UE::IoStore::FHttpIoDispatcherBackend::Initialize

Source/Runtime/Experimental/IoStore/OnDemand/Private/OnDemandHttpIoDispatcherBackend.cpp, строка 112 · prototype

```
void UE::IoStore::FHttpIoDispatcherBackend::Initialize(TSharedRef<const FIoDispatcherBackendContext> Context)
```

[Разбор связанной реализации](symbols-1425.md#sym-1424915)

Комментарий исходника

```
I/O dispatcher backend
```

<a id="sym-1424900"></a>

## UE::IoStore::FHttpIoDispatcherBackend::Shutdown

Source/Runtime/Experimental/IoStore/OnDemand/Private/OnDemandHttpIoDispatcherBackend.cpp, строка 113 · prototype

```
void UE::IoStore::FHttpIoDispatcherBackend::Shutdown()
```

[Разбор связанной реализации](symbols-1425.md#sym-1424916)

<a id="sym-1424901"></a>

## UE::IoStore::FHttpIoDispatcherBackend::ResolveIoRequests

Source/Runtime/Experimental/IoStore/OnDemand/Private/OnDemandHttpIoDispatcherBackend.cpp, строка 114 · prototype

```
void UE::IoStore::FHttpIoDispatcherBackend::ResolveIoRequests(FIoRequestList Requests,FIoRequestList & OutUnresolved)
```

[Разбор связанной реализации](symbols-1425.md#sym-1424917)

<a id="sym-1424902"></a>

## UE::IoStore::FHttpIoDispatcherBackend::GetCompletedIoRequests

Source/Runtime/Experimental/IoStore/OnDemand/Private/OnDemandHttpIoDispatcherBackend.cpp, строка 115 · prototype

```
FIoRequestImpl * UE::IoStore::FHttpIoDispatcherBackend::GetCompletedIoRequests()
```

[Разбор связанной реализации](symbols-1425.md#sym-1424919)

<a id="sym-1424903"></a>

## UE::IoStore::FHttpIoDispatcherBackend::CancelIoRequest

Source/Runtime/Experimental/IoStore/OnDemand/Private/OnDemandHttpIoDispatcherBackend.cpp, строка 116 · prototype

```
void UE::IoStore::FHttpIoDispatcherBackend::CancelIoRequest(FIoRequestImpl * Request)
```

[Разбор связанной реализации](symbols-1425.md#sym-1424920)

<a id="sym-1424904"></a>

## UE::IoStore::FHttpIoDispatcherBackend::UpdatePriorityForIoRequest

Source/Runtime/Experimental/IoStore/OnDemand/Private/OnDemandHttpIoDispatcherBackend.cpp, строка 117 · prototype

```
void UE::IoStore::FHttpIoDispatcherBackend::UpdatePriorityForIoRequest(FIoRequestImpl * Request)
```

[Разбор связанной реализации](symbols-1425.md#sym-1424921)

<a id="sym-1424905"></a>

## UE::IoStore::FHttpIoDispatcherBackend::DoesChunkExist

Source/Runtime/Experimental/IoStore/OnDemand/Private/OnDemandHttpIoDispatcherBackend.cpp, строка 118 · prototype

```
bool UE::IoStore::FHttpIoDispatcherBackend::DoesChunkExist(const FIoChunkId & ChunkId) const
```

[Разбор связанной реализации](symbols-1425.md#sym-1424922)

<a id="sym-1424906"></a>

## UE::IoStore::FHttpIoDispatcherBackend::DoesChunkExist

Source/Runtime/Experimental/IoStore/OnDemand/Private/OnDemandHttpIoDispatcherBackend.cpp, строка 119 · prototype

```
bool UE::IoStore::FHttpIoDispatcherBackend::DoesChunkExist(const FIoChunkId & ChunkId,const FIoOffsetAndLength & ChunkRange) const
```

[Разбор связанной реализации](symbols-1425.md#sym-1424923)

<a id="sym-1424907"></a>

## UE::IoStore::FHttpIoDispatcherBackend::GetSizeForChunk

Source/Runtime/Experimental/IoStore/OnDemand/Private/OnDemandHttpIoDispatcherBackend.cpp, строка 120 · prototype

```
TIoStatusOr<uint64> UE::IoStore::FHttpIoDispatcherBackend::GetSizeForChunk(const FIoChunkId & ChunkId) const
```

[Разбор связанной реализации](symbols-1425.md#sym-1424924)

<a id="sym-1424908"></a>

## UE::IoStore::FHttpIoDispatcherBackend::OpenMapped

Source/Runtime/Experimental/IoStore/OnDemand/Private/OnDemandHttpIoDispatcherBackend.cpp, строка 121 · function

```
TIoStatusOr<FIoMappedRegion> UE::IoStore::FHttpIoDispatcherBackend::OpenMapped(const FIoChunkId & ChunkId,const FIoReadOptions & Options)
```

Возвращает результат FIoStatus с аргументами EIoErrorCode::NotFound. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 121–121

```
121 Возвращает FIoStatus(EIoErrorCode::NotFound)
```

<a id="sym-1424909"></a>

## UE::IoStore::FHttpIoDispatcherBackend::GetName

Source/Runtime/Experimental/IoStore/OnDemand/Private/OnDemandHttpIoDispatcherBackend.cpp, строка 122 · function

```
const TCHAR * UE::IoStore::FHttpIoDispatcherBackend::GetName() const
```

Возвращает результат TEXT с аргументами "HttpIoDispatcherBackend". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 122–122

```
122 Возвращает TEXT("HttpIoDispatcherBackend")
```

<a id="sym-1424910"></a>

## UE::IoStore::FHttpIoDispatcherBackend::CompleteRequest

Source/Runtime/Experimental/IoStore/OnDemand/Private/OnDemandHttpIoDispatcherBackend.cpp, строка 125 · prototype

```
void UE::IoStore::FHttpIoDispatcherBackend::CompleteRequest(FResolvedRequest & ResolvedRequst,FIoHttpResponse && HttpResponse)
```

[Разбор связанной реализации](symbols-1425.md#sym-1424925)

<a id="sym-1424911"></a>

## UE::IoStore::FHttpIoDispatcherBackend::LogRequest

Source/Runtime/Experimental/IoStore/OnDemand/Private/OnDemandHttpIoDispatcherBackend.cpp, строка 126 · prototype

```
void UE::IoStore::FHttpIoDispatcherBackend::LogRequest(FResolvedRequest & ResolvedRequest,FIoRequestImpl & DispacherRequest,bool bDecoded,bool bCached,bool bCancelled,uint64 DurationMs)
```

[Разбор связанной реализации](symbols-1425.md#sym-1424926)

<a id="sym-1424912"></a>

## UE::IoStore::FHttpIoDispatcherBackend::FHttpIoDispatcherBackend

Source/Runtime/Experimental/IoStore/OnDemand/Private/OnDemandHttpIoDispatcherBackend.cpp, строка 140 · function

```
UE::IoStore::FHttpIoDispatcherBackend::FHttpIoDispatcherBackend(FOnDemandIoStore & InIoStore)
```

AST · строки 140–146

```
141 Инициализирует — : Stats(BackendStatus) , IoStore(InIoStore)
144 Вызывает BackendStatus.SetHttpEnabled(true)
145 Вызывает BackendStatus.SetCacheEnabled(true)
```

<a id="sym-1424913"></a>

## UE::IoStore::FHttpIoDispatcherBackend::SetOptionalBulkDataEnabled

Source/Runtime/Experimental/IoStore/OnDemand/Private/OnDemandHttpIoDispatcherBackend.cpp, строка 148 · function

```
void UE::IoStore::FHttpIoDispatcherBackend::SetOptionalBulkDataEnabled(bool bEnabled)
```

Передаёт управление BackendStatus.SetHttpOptionalBulkEnabled с аргументами bEnabled. Сам вызов записан как отдельная инструкция.

AST · строки 148–151

```
150 Вызывает BackendStatus.SetHttpOptionalBulkEnabled(bEnabled)
```

<a id="sym-1424914"></a>

## UE::IoStore::FHttpIoDispatcherBackend::ReportAnalytics

Source/Runtime/Experimental/IoStore/OnDemand/Private/OnDemandHttpIoDispatcherBackend.cpp, строка 153 · function

```
void UE::IoStore::FHttpIoDispatcherBackend::ReportAnalytics(TArray<FAnalyticsEventAttribute> & OutAnalyticsArray) const
```

AST · строки 153–157

```
155 Вызывает Stats.ReportGeneralAnalytics(OutAnalyticsArray)
156 Вызывает Stats.ReportEndPointAnalytics(OutAnalyticsArray)
```

<a id="sym-1424915"></a>

## UE::IoStore::FHttpIoDispatcherBackend::Initialize

Source/Runtime/Experimental/IoStore/OnDemand/Private/OnDemandHttpIoDispatcherBackend.cpp, строка 159 · function

```
void UE::IoStore::FHttpIoDispatcherBackend::Initialize(TSharedRef<const FIoDispatcherBackendContext> Context)
```

Выполняет присваивание BackendContext из Context. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 159–162

```
161 Записывает в BackendContext значение Context
```

<a id="sym-1424916"></a>

## UE::IoStore::FHttpIoDispatcherBackend::Shutdown

Source/Runtime/Experimental/IoStore/OnDemand/Private/OnDemandHttpIoDispatcherBackend.cpp, строка 164 · function

```
void UE::IoStore::FHttpIoDispatcherBackend::Shutdown()
```

Передаёт управление BackendContext.Reset без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 164–167

```
166 Вызывает BackendContext.Reset()
```

<a id="sym-1424917"></a>

## UE::IoStore::FHttpIoDispatcherBackend::ResolveIoRequests

Source/Runtime/Experimental/IoStore/OnDemand/Private/OnDemandHttpIoDispatcherBackend.cpp, строка 169 · function

```
void UE::IoStore::FHttpIoDispatcherBackend::ResolveIoRequests(FIoRequestList Requests,FIoRequestList & OutUnresolved)
```

AST · строки 169–249

```
171 Объявляет — const int32 HttpRetryCount = 2;
173 Объявляет — FIoHttpBatch Batch = FHttpIoDispatcher::NewBatch();
174 Цикл с условием — while (FIoRequestImpl* Request = Requests.PopHead())
176   Объявляет — FOnDemandChunkInfo ChunkInfo = IoStore.GetStreamingChunkInfo(Request->ChunkId);
177   Если (!ChunkInfo.IsValid())
179     Вызывает OutUnresolved.AddTail(Request)
180     Переходит к следующей итерации — continue;
183   Если (FHttpIoDispatcher::IsHostGroupOk(ChunkInfo.HostGroupName()) == false)
185     Вызывает OutUnresolved.AddTail(Request)
186     Переходит к следующей итерации — continue;
189   Если (BackendStatus.IsHttpEnabled(Request->ChunkId.GetChunkType()) == false)
191     Вызывает OutUnresolved.AddTail(Request)
192     Переходит к следующей итерации — continue;
195   Если (Request->Options.GetOffset() > ChunkInfo.RawSize())
198     Вызывает Request->SetLastBackendError(EIoErrorCode::InvalidParameter)
201     Объявляет — TUniqueLock _(CompletedRequestMutex);
202     Вызывает CompletedRequests.AddTail(Request)
205     Вызывает BackendContext->WakeUpDispatcherThreadDelegate.Execute()
206     Переходит к следующей итерации — continue;
209   Объявляет — const uint64 ResolvedSize = FMath::Min<uint64>(Request->Options.GetSize(), ChunkInfo.RawSize() - Request->Options.GetOffset());
210   Вызывает Request->Options.SetRange(Request->Options.GetOffset(), ResolvedSize)
212   Объявляет — FIoOffsetAndLength ChunkRange;
213   Объявляет — const uint64 ChunkSize = ChunkInfo.ChunkEntry().GetDiskSize();
214   Если (ChunkSize <= (uint64(GIasHttpRangeRequestMinSizeKiB) << 10))
216     Записывает в ChunkRange значение FIoOffsetAndLength(0, ChunkSize)
218   Иначе
220     Записывает в ChunkRange значение FIoChunkEncoding::GetChunkRange( ChunkInfo.RawSize(), ChunkInfo.BlockSize(), ChunkInfo.Blocks(), Request->Options.GetOffset(), ResolvedSize).ConsumeValueOrDie()
228   Объявляет — FResolvedRequest* ResolvedRequest = FResolvedRequest::Create(*Request, MoveTemp(ChunkInfo), ChunkRange);
229   Объявляет — const FIoHash CacheKey = GetHttpCacheKey(ResolvedRequest->ChunkInfo.ChunkEntry().Hash, FIoHttpRange::FromOffsetAndLength(ChunkRange));
230   Объявляет — const FIoOffsetAndLength PartitionRange(ChunkInfo.PartitionOffset() + ChunkRange.GetOffset(), ChunkRange.GetLength());
231   Объявляет — const FIoHttpRange HttpRange = FIoHttpRange::FromOffsetAndLength(PartitionRange);
232   Объявляет — const FIoHash& ResourceHash = ResolvedRequest->ChunkInfo.PartitionHash();
233   Объявляет — const EIoHttpFlags Flags = EIoHttpFlags::Default;
235   Записывает в ResolvedRequest->HttpRequest значение Batch.Get( ResolvedRequest->ChunkInfo.HostGroupName(), ResolvedRequest->ChunkInfo.RelativeUrl(), FIoHttpHeaders(), FIoHttpOptions(Request->Priority, HttpRetryCount, Flags, HttpRange, CacheKey, FIoHttpMetadata(Request->ChunkId)), ResourceHash, [this, ResolvedRequest](FIoHttpResponse&& HttpResponse) { // Callbacks are always triggered from the task pool CompleteRequest(*ResolvedRequest, MoveTemp(HttpResponse)); })
248 Вызывает Batch.Issue()
```

<a id="sym-1424918"></a>

## UE::IoStore::FHttpIoDispatcherBackend::ResolveIoRequests::__anon60276d460102

Source/Runtime/Experimental/IoStore/OnDemand/Private/OnDemandHttpIoDispatcherBackend.cpp, строка 242 · function

```
UE::IoStore::FHttpIoDispatcherBackend::ResolveIoRequests::__anon60276d460102(FIoHttpResponse&& HttpResponse)
```

Лямбда AST · строки 242–245

```
241 Захват лямбды — [this, ResolvedRequest]
244 Вызывает CompleteRequest(*ResolvedRequest, MoveTemp(HttpResponse))
```

<a id="sym-1424919"></a>

## UE::IoStore::FHttpIoDispatcherBackend::GetCompletedIoRequests

Source/Runtime/Experimental/IoStore/OnDemand/Private/OnDemandHttpIoDispatcherBackend.cpp, строка 251 · function

```
FIoRequestImpl * UE::IoStore::FHttpIoDispatcherBackend::GetCompletedIoRequests()
```

AST · строки 251–272

```
253 Объявляет — FIoRequestList Out;
255 Объявляет — TUniqueLock Lock(CompletedRequestMutex);
256 Записывает в Out значение MoveTemp(CompletedRequests)
257 Записывает в CompletedRequests значение FIoRequestList()
260 Перебор — for (FIoRequestImpl& R : Out)
262   Если (R.BackendData == nullptr)
264     Переходит к следующей итерации — continue;
267   Вызывает FResolvedRequest::Release(reinterpret_cast<FResolvedRequest*>(R.BackendData))
268   Записывает в R.BackendData значение nullptr
271 Возвращает Out.GetHead()
```

<a id="sym-1424920"></a>

## UE::IoStore::FHttpIoDispatcherBackend::CancelIoRequest

Source/Runtime/Experimental/IoStore/OnDemand/Private/OnDemandHttpIoDispatcherBackend.cpp, строка 274 · function

```
void UE::IoStore::FHttpIoDispatcherBackend::CancelIoRequest(FIoRequestImpl * Request)
```

AST · строки 274–295

```
276 Если (FResolvedRequest* Resolved = FResolvedRequest::Get(*Request))
278   Вызывает Resolved->HttpRequest.Cancel()
281   Если (GIasFastCancelEnabled)
283     Объявляет — bool bExpected = false;
284     Если (Resolved->bCompleted.compare_exchange_strong(bExpected, true))
286       Записывает в Resolved->DispatcherRequest значение nullptr
288       Объявляет — TUniqueLock Lock(CompletedRequestMutex);
289       Вызывает CompletedRequests.AddTail(Request)
291       Вызывает BackendContext->WakeUpDispatcherThreadDelegate.Execute()
```

<a id="sym-1424921"></a>

## UE::IoStore::FHttpIoDispatcherBackend::UpdatePriorityForIoRequest

Source/Runtime/Experimental/IoStore/OnDemand/Private/OnDemandHttpIoDispatcherBackend.cpp, строка 297 · function

```
void UE::IoStore::FHttpIoDispatcherBackend::UpdatePriorityForIoRequest(FIoRequestImpl * Request)
```

AST · строки 297–303

```
299 Если (FResolvedRequest* Resolved = FResolvedRequest::Get(*Request))
301   Вызывает Resolved->HttpRequest.UpdatePriorty(Request->Priority)
```

<a id="sym-1424922"></a>

## UE::IoStore::FHttpIoDispatcherBackend::DoesChunkExist

Source/Runtime/Experimental/IoStore/OnDemand/Private/OnDemandHttpIoDispatcherBackend.cpp, строка 305 · function

```
bool UE::IoStore::FHttpIoDispatcherBackend::DoesChunkExist(const FIoChunkId & ChunkId) const
```

AST · строки 305–309

```
307 Объявляет — const TIoStatusOr<uint64> ChunkSize = GetSizeForChunk(ChunkId);
308 Возвращает ChunkSize.IsOk()
```

<a id="sym-1424923"></a>

## UE::IoStore::FHttpIoDispatcherBackend::DoesChunkExist

Source/Runtime/Experimental/IoStore/OnDemand/Private/OnDemandHttpIoDispatcherBackend.cpp, строка 311 · function

```
bool UE::IoStore::FHttpIoDispatcherBackend::DoesChunkExist(const FIoChunkId & ChunkId,const FIoOffsetAndLength & ChunkRange) const
```

Возвращает результат DoesChunkExist с аргументами ChunkId. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 311–314

```
313 Возвращает DoesChunkExist(ChunkId)
```

<a id="sym-1424924"></a>

## UE::IoStore::FHttpIoDispatcherBackend::GetSizeForChunk

Source/Runtime/Experimental/IoStore/OnDemand/Private/OnDemandHttpIoDispatcherBackend.cpp, строка 316 · function

```
TIoStatusOr<uint64> UE::IoStore::FHttpIoDispatcherBackend::GetSizeForChunk(const FIoChunkId & ChunkId) const
```

AST · строки 316–325

```
318 Объявляет — const FOnDemandChunkInfo ChunkInfo = IoStore.GetStreamingChunkInfo(ChunkId);
319 Если (!ChunkInfo.IsValid() || !BackendStatus.IsHttpEnabled(ChunkId.GetChunkType()))
321   Возвращает FIoStatus(EIoErrorCode::UnknownChunkID)
324 Возвращает ChunkInfo.RawSize()
```

<a id="sym-1424925"></a>

## UE::IoStore::FHttpIoDispatcherBackend::CompleteRequest

Source/Runtime/Experimental/IoStore/OnDemand/Private/OnDemandHttpIoDispatcherBackend.cpp, строка 327 · function

```
void UE::IoStore::FHttpIoDispatcherBackend::CompleteRequest(FResolvedRequest & ResolvedRequest,FIoHttpResponse && HttpResponse)
```

AST · строки 327–410

```
330 Если (GIasFastCancelEnabled)
332   Объявляет — bool bExpected = false;
333   Если (ResolvedRequest.bCompleted.compare_exchange_strong(bExpected, true) == false)
335     Возвращает FResolvedRequest::Release(&ResolvedRequest)
339 Вызывает check(ResolvedRequest.DispatcherRequest != nullptr)
340 Объявляет — FIoBuffer Chunk = HttpResponse.GetBody();
341 Объявляет — FOnDemandChunkInfo& ChunkInfo = ResolvedRequest.ChunkInfo;
342 Объявляет — FIoRequestImpl& DispatcherRequest = *ResolvedRequest.DispatcherRequest;
344 Объявляет — const bool bCancelled = DispatcherRequest.IsCancelled();
345 Объявляет — bool bDecoded = false;
347 Если (!bCancelled && HttpResponse.IsOk() && Chunk.GetSize() > 0)
349   Объявляет — FIoChunkDecodingParams Params;
350   Записывает в Params.EncryptionKey значение ChunkInfo.EncryptionKey()
351   Записывает в Params.CompressionFormat значение ChunkInfo.CompressionFormat()
352   Записывает в Params.BlockSize значение ChunkInfo.BlockSize()
353   Записывает в Params.TotalRawSize значение ChunkInfo.RawSize()
354   Записывает в Params.EncodedBlockSize значение ChunkInfo.Blocks()
355   Записывает в Params.BlockHash значение ChunkInfo.BlockHashes()
356   Записывает в Params.EncodedOffset значение ResolvedRequest.ChunkRange.GetOffset()
357   Записывает в Params.RawOffset значение DispatcherRequest.Options.GetOffset()
359   Вызывает DispatcherRequest.CreateBuffer(DispatcherRequest.Options.GetSize())
361   Объявляет — const EIoDecodeFlags Options = GIasEnableWriteOnlyDecoding && EnumHasAnyFlags(DispatcherRequest.Options.GetFlags(), EIoReadOptionsFlags::HardwareTargetBuffer) ? EIoDecodeFlags::WriteOnly : EIoDecodeFlags::None;
364   Записывает в bDecoded значение FIoChunkEncoding::Decode(Params, Chunk.GetView(), DispatcherRequest.GetBuffer().GetMutableView(), Options)
366   Если (!bDecoded)
368     Если (HttpResponse.IsCached())
370       Вызывает Stats.OnCacheDecodeError()
372       Если (FIoStatus Status = FHttpIoDispatcher::EvictFromCache(HttpResponse); !Status.IsOk())
374         Вызывает UE_LOGF(LogHttpIoDispatcher, Error, "Evict HTTP cache failed, reason '%ls'", *Status.ToString())
377     Иначе
379       Вызывает Stats.OnHttpDecodeError(EHttpRequestType::Streaming)
384 Объявляет — const uint64 DurationMs = ResolvedRequest.StartTimeCycles > 0 ? uint64(FPlatformTime::ToMilliseconds64(FPlatformTime::Cycles64() - ResolvedRequest.StartTimeCycles)) : 0;
388 Если (bDecoded)
390   Если (!HttpResponse.IsCached())
392     Объявляет — FIoStatus Status = FHttpIoDispatcher::CacheResponse(HttpResponse);
393     Вызывает UE_CLOGF(!Status.IsOk(), LogHttpIoDispatcher, Error, "Put HTTP cache failed, reason '%ls'", *Status.ToString())
396 Иначе
396   Если (!bCancelled)
398     Вызывает DispatcherRequest.SetFailed()
401 Вызывает LogRequest(ResolvedRequest, DispatcherRequest, bDecoded, HttpResponse.IsCached(), bCancelled, DurationMs)
402 Вызывает FResolvedRequest::Release(&ResolvedRequest)
405 Объявляет — TUniqueLock Lock(CompletedRequestMutex);
406 Вызывает CompletedRequests.AddTail(&DispatcherRequest)
409 Вызывает BackendContext->WakeUpDispatcherThreadDelegate.Execute()
```

<a id="sym-1424926"></a>

## UE::IoStore::FHttpIoDispatcherBackend::LogRequest

Source/Runtime/Experimental/IoStore/OnDemand/Private/OnDemandHttpIoDispatcherBackend.cpp, строка 412 · function

```
void UE::IoStore::FHttpIoDispatcherBackend::LogRequest(FResolvedRequest & ResolvedRequest,FIoRequestImpl & DispacherRequest,bool bDecoded,bool bCached,bool bCancelled,uint64 DurationMs)
```

AST с фрагментами · строки 412–465

```
414 Если (bCancelled)
416   Завершает вызов без значения
419 Объявляет — const TCHAR* Prefix = [bDecoded, bCached]() -> const TCHAR* { if (bDecoded) { return bCached ? TEXT("io-cache") : TEXT("io-http "); } return bCached ? TEXT("io-cache-error") : TEXT("io-http-error "); }();
428 Объявляет — auto PrioToString = [](int32 Prio) -> const TCHAR* { if (Prio < IoDispatcherPriority_Low) { return TEXT("Min"); } if (Prio < IoDispatcherPriority_Medium) { return TEXT("Low"); } if (Prio < IoDispatcherPriority_High) { return TEXT("Medium"); } if (Prio < IoDispatcherPriority_Max) { return TEXT("High"); } return TEXT("Max"); };
450 Объявляет — FOnDemandChunkInfo& ChunkInfo = ResolvedRequest.ChunkInfo;
451 Объявляет — const uint64 UncompressedSize = bDecoded ? DispacherRequest.GetBuffer().GetSize() : 0;
452 Объявляет — const FIoOffsetAndLength& ChunkRange = ResolvedRequest.ChunkRange;
453 Объявляет — const uint64 ChunkSize = ChunkInfo.ChunkEntry().GetDiskSize();
455 Вызывает UE_LOG(LogIas, VeryVerbose, TEXT("%s: %5" UINT64_FMT "ms %5" UINT64_FMT "KiB[%8" UINT64_FMT "] % s: % s | Range: %" UINT64_FMT "-%" UINT64_FMT "/%" UINT64_FMT " (%.2f%%) | Prio: %s"), Prefix, DurationMs, UncompressedSize >> 10, DispacherRequest.Options.GetOffset(), *LexToString(DispacherRequest.ChunkId), *LexToString(ChunkInfo.PartitionHash()), ChunkRange.GetOffset(), (ChunkRange.GetOffset() + ChunkRange.GetLength() - 1), ChunkSize, 100.0f * (float(ChunkRange.GetLength()) / float(ChunkSize)), PrioToString(DispacherRequest.Priority))
```

<a id="sym-1424927"></a>

## UE::IoStore::FHttpIoDispatcherBackend::LogRequest::__anon60276d460202

Source/Runtime/Experimental/IoStore/OnDemand/Private/OnDemandHttpIoDispatcherBackend.cpp, строка 420 · function

```
const TCHAR * UE::IoStore::FHttpIoDispatcherBackend::LogRequest::__anon60276d460202()
```

Лямбда AST · строки 420–426

```
419 Захват лямбды — [bDecoded, bCached]
421 Если (bDecoded)
423   Возвращает bCached ? TEXT("io-cache") : TEXT("io-http ")
425 Возвращает bCached ? TEXT("io-cache-error") : TEXT("io-http-error ")
```

<a id="sym-1424928"></a>

## UE::IoStore::FHttpIoDispatcherBackend::LogRequest::__anon60276d460302

Source/Runtime/Experimental/IoStore/OnDemand/Private/OnDemandHttpIoDispatcherBackend.cpp, строка 429 · function

```
const TCHAR * UE::IoStore::FHttpIoDispatcherBackend::LogRequest::__anon60276d460302(int32 Prio)
```

Лямбда AST · строки 429–448

```
428 Захват лямбды — []
430 Если (Prio < IoDispatcherPriority_Low)
432   Возвращает TEXT("Min")
434 Если (Prio < IoDispatcherPriority_Medium)
436   Возвращает TEXT("Low")
438 Если (Prio < IoDispatcherPriority_High)
440   Возвращает TEXT("Medium")
442 Если (Prio < IoDispatcherPriority_Max)
444   Возвращает TEXT("High")
447 Возвращает TEXT("Max")
```

<a id="sym-1424929"></a>

## UE::IoStore::MakeOnDemandHttpIoDispatcherBackend

Source/Runtime/Experimental/IoStore/OnDemand/Private/OnDemandHttpIoDispatcherBackend.cpp, строка 468 · function

```
TSharedPtr<IOnDemandHttpIoDispatcherBackend> UE::IoStore::MakeOnDemandHttpIoDispatcherBackend(FOnDemandIoStore & IoStore)
```

AST · строки 468–471

```
470 Возвращает TSharedPtr<IOnDemandHttpIoDispatcherBackend>(new FHttpIoDispatcherBackend(IoStore))
```

<a id="sym-1424930"></a>

## UE::IoStore::IOnDemandHttpIoDispatcherBackend::~IOnDemandHttpIoDispatcherBackend

Source/Runtime/Experimental/IoStore/OnDemand/Private/OnDemandHttpIoDispatcherBackend.h, строка 17 · prototype

```
UE::IoStore::IOnDemandHttpIoDispatcherBackend::~IOnDemandHttpIoDispatcherBackend()
```

Явное объявление · строки 17–17

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1424931"></a>

## UE::IoStore::IOnDemandHttpIoDispatcherBackend::SetOptionalBulkDataEnabled

Source/Runtime/Experimental/IoStore/OnDemand/Private/OnDemandHttpIoDispatcherBackend.h, строка 18 · prototype

```
void UE::IoStore::IOnDemandHttpIoDispatcherBackend::SetOptionalBulkDataEnabled(bool bEnabled)
```

Явное объявление · строки 18–18

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1424932"></a>

## UE::IoStore::IOnDemandHttpIoDispatcherBackend::ReportAnalytics

Source/Runtime/Experimental/IoStore/OnDemand/Private/OnDemandHttpIoDispatcherBackend.h, строка 19 · prototype

```
void UE::IoStore::IOnDemandHttpIoDispatcherBackend::ReportAnalytics(TArray<FAnalyticsEventAttribute> & OutAnalyticsArray) const
```

Явное объявление · строки 19–19

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1424933"></a>

## UE::IoStore::MakeOnDemandHttpIoDispatcherBackend

Source/Runtime/Experimental/IoStore/OnDemand/Private/OnDemandHttpIoDispatcherBackend.h, строка 22 · prototype

```
TSharedPtr<IOnDemandHttpIoDispatcherBackend> UE::IoStore::MakeOnDemandHttpIoDispatcherBackend(class FOnDemandIoStore & IoStore)
```

[Разбор связанной реализации](symbols-1425.md#sym-1424929)

<a id="sym-1424934"></a>

## UE::IoStore::CVars::EagerDefragBlockCount

Source/Runtime/Experimental/IoStore/OnDemand/Private/OnDemandInstallCache.cpp, строка 105 · function

```
const TStaticArray<int32,EOnDemandInstallCasType::Count> & UE::IoStore::CVars::EagerDefragBlockCount()
```

Границы Ctags · строки 105–150

```
107 Объявляет — auto GetFromCVar = []() -> TStaticArray<int32, EOnDemandInstallCasType::Count> { using namespace UE::String; TStaticArray<int32, EOnDemandInstallCasType::Count> ReturnValue(InPlace, -1); FString Str = CVar_IoStoreOnDemandEagerDefragBlockCount.GetValueOnAnyThread(); ParseTokens(Str, TEXT(';'), [&ReturnValue](FStringView Token) { FStringView Key; FStringView Val; if (!SplitFirstChar(Token, TEXT('='), Key, Val)) { UE_LOGFMT(LogIoStoreOnDemand, Error, "CVar iostore.EagerDefragBlockCount contains bad token: {Token}, skipping", Token); return; } EOnDemandInstallCasType CasType = EOnDemandInstallCasType::None; LexFromString(CasType, Key); if (CasType == EOnDemandInstallCasType::None) { UE_LOGFMT(LogIoStoreOnDemand, Error, "CVar iostore.EagerDefragBlockCount contains unknown EOnDemandInstallCasType: {Key}, skipping", Key); return; } int32 Count = 0; if (!LexTryParseString(Count, *TStringBuilder<16>(InPlace, Val))) // Needs a CStr, bleh { UE_LOGFMT(LogIoStoreOnDemand, Error, "CVar iostore.EagerDefragBlockCount contains non-numeric Count value: {Val}, skipping", Val); return; } ReturnValue[CasType] = Count; }, EParseTokensOptions::SkipEmpty | EParseTokensOptions::Trim ); return ReturnValue; };
148 Объявляет — static const TStaticArray<int32, EOnDemandInstallCasType::Count> Values = GetFromCVar();
149 Возвращает Values
```

<a id="sym-1424935"></a>

## UE::IoStore::CVars::EagerDefragBlockCount::__anon0ae5afea0102

Source/Runtime/Experimental/IoStore/OnDemand/Private/OnDemandInstallCache.cpp, строка 108 · function

```
TStaticArray<int32,EOnDemandInstallCasType::Count> UE::IoStore::CVars::EagerDefragBlockCount::__anon0ae5afea0102()
```

Лямбда AST · строки 108–146

```
107 Захват лямбды — []
109 Объявляет — using namespace UE::String;
111 Объявляет — TStaticArray<int32, EOnDemandInstallCasType::Count> ReturnValue(InPlace, -1);
113 Объявляет — FString Str = CVar_IoStoreOnDemandEagerDefragBlockCount.GetValueOnAnyThread();
114 Вызывает ParseTokens(Str, TEXT(';'), [&ReturnValue](FStringView Token) { FStringView Key; FStringView Val; if (!SplitFirstChar(Token, TEXT('='), Key, Val)) { UE_LOGFMT(LogIoStoreOnDemand, Error, "CVar iostore.EagerDefragBlockCount contains bad token: {Token}, skipping", Token); return; } EOnDemandInstallCasType CasType = EOnDemandInstallCasType::None; LexFromString(CasType, Key); if (CasType == EOnDemandInstallCasType::None) { UE_LOGFMT(LogIoStoreOnDemand, Error, "CVar iostore.EagerDefragBlockCount contains unknown EOnDemandInstallCasType: {Key}, skipping", Key); return; } int32 Count = 0; if (!LexTryParseString(Count, *TStringBuilder<16>(InPlace, Val))) // Needs a CStr, bleh { UE_LOGFMT(LogIoStoreOnDemand, Error, "CVar iostore.EagerDefragBlockCount contains non-numeric Count value: {Val}, skipping", Val); return; } ReturnValue[CasType] = Count; }, EParseTokensOptions::SkipEmpty | EParseTokensOptions::Trim )
145 Возвращает ReturnValue
```

<a id="sym-1424936"></a>

## UE::IoStore::CVars::EagerDefragBlockCount::__anon0ae5afea0102::__anon0ae5afea0202

Source/Runtime/Experimental/IoStore/OnDemand/Private/OnDemandInstallCache.cpp, строка 116 · function

```
UE::IoStore::CVars::EagerDefragBlockCount::__anon0ae5afea0102::__anon0ae5afea0202(FStringView Token)
```

Лямбда AST · строки 116–141

```
115 Захват лямбды — [&ReturnValue]
117 Объявляет — FStringView Key;
118 Объявляет — FStringView Val;
119 Если (!SplitFirstChar(Token, TEXT('='), Key, Val))
121   Вызывает UE_LOGFMT(LogIoStoreOnDemand, Error, "CVar iostore.EagerDefragBlockCount contains bad token: {Token}, skipping", Token)
122   Завершает вызов без значения
125 Объявляет — EOnDemandInstallCasType CasType = EOnDemandInstallCasType::None;
126 Вызывает LexFromString(CasType, Key)
127 Если (CasType == EOnDemandInstallCasType::None)
129   Вызывает UE_LOGFMT(LogIoStoreOnDemand, Error, "CVar iostore.EagerDefragBlockCount contains unknown EOnDemandInstallCasType: {Key}, skipping", Key)
130   Завершает вызов без значения
133 Объявляет — int32 Count = 0;
134 Если (!LexTryParseString(Count, *TStringBuilder<16>(InPlace, Val)))
136   Вызывает UE_LOGFMT(LogIoStoreOnDemand, Error, "CVar iostore.EagerDefragBlockCount contains non-numeric Count value: {Val}, skipping", Val)
137   Завершает вызов без значения
140 Записывает в ReturnValue[CasType] значение Count
```

<a id="sym-1424937"></a>

## UE::IoStore::CVars::MemoryMappedShadersEnabled

Source/Runtime/Experimental/IoStore/OnDemand/Private/OnDemandInstallCache.cpp, строка 159 · function

```
bool UE::IoStore::CVars::MemoryMappedShadersEnabled()
```

AST · строки 159–167

```
161 Ветка препроцессора — #if USE_MMAPPED_SHADERARCHIVE
162   Объявляет — static bool bMmapShadersEnabled = CVar_MMapShadersEnabled.GetValueOnAnyThread();
163   Возвращает bMmapShadersEnabled
164   Ветка препроцессора — #else
165     Возвращает false
```

<a id="sym-1424938"></a>

## UE::IoStore::ToKiB

Source/Runtime/Experimental/IoStore/OnDemand/Private/OnDemandInstallCache.cpp, строка 171 · function

```
double UE::IoStore::ToKiB(uint64 Value)
```

AST · строки 171–174

```
173 Возвращает double(Value) / 1024.0
```

<a id="sym-1424939"></a>

## UE::IoStore::ToMiB

Source/Runtime/Experimental/IoStore/OnDemand/Private/OnDemandInstallCache.cpp, строка 177 · function

```
double UE::IoStore::ToMiB(uint64 Value)
```

AST · строки 177–180

```
179 Возвращает double(Value) / 1024.0 / 1024.0
```

<a id="sym-1424940"></a>

## UE::IoStore::FSharedMappedFileHandleProxy::FSharedMappedFileHandleProxy

Source/Runtime/Experimental/IoStore/OnDemand/Private/OnDemandInstallCache.cpp, строка 197 · function

```
UE::IoStore::FSharedMappedFileHandleProxy::FSharedMappedFileHandleProxy(EOnDemandInstallCasType InCasType,FSharedMappedFileHandleRef && InSharedMappedFileHandle)
```

AST · строки 197–200

```
198 Инициализирует — : IMappedFileHandle(InSharedMappedFileHandle->GetFileSize()) , SharedMappedFileHandle(MoveTemp(InSharedMappedFileHandle))
200 Пустое тело функции.
```

<a id="sym-1424941"></a>

## UE::IoStore::FSharedMappedFileHandleProxy::MapRegion

Source/Runtime/Experimental/IoStore/OnDemand/Private/OnDemandInstallCache.cpp, строка 202 · function

```
IMappedFileRegion * UE::IoStore::FSharedMappedFileHandleProxy::MapRegion(int64 Offset=0,int64 BytesToMap=MAX_int64,FFileMappingFlags Flags=EMappedFileFlags::ENone)
```

AST · строки 202–223

```
205 Вызывает check(Offset < GetFileSize())
206 Записывает в BytesToMap значение FMath::Min<int64>(BytesToMap, GetFileSize() - Offset)
207 Вызывает check(BytesToMap > 0)
209 Если (EnumHasAnyFlags(Flags.Flags, EMappedFileFlags::EFileWritable))
211   Вызывает FOnDemandInstallCacheStats::OnReadCompleted(CasType, EIoErrorCode::ReadError, 0)
214   Вызывает checkf(false, TEXT("Writes to the OnDeamnd cache are only allowed from the OnDemandContentInstaller!"))
215   Возвращает nullptr
218 Объявляет — IMappedFileRegion* Region = SharedMappedFileHandle->MapRegion(Offset, BytesToMap, Flags);
220 Вызывает FOnDemandInstallCacheStats::OnReadCompleted(CasType, Region ? EIoErrorCode::Ok : EIoErrorCode::ReadError, BytesToMap)
222 Возвращает Region
```

<a id="sym-1424942"></a>

## UE::IoStore::FSharedMappedFileHandleProxy::Flush

Source/Runtime/Experimental/IoStore/OnDemand/Private/OnDemandInstallCache.cpp, строка 225 · function

```
void UE::IoStore::FSharedMappedFileHandleProxy::Flush()
```

Передаёт управление SharedMappedFileHandle->Flush без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 225–228

```
227 Вызывает SharedMappedFileHandle->Flush()
```

<a id="sym-1424943"></a>

## UE::IoStore::FCasBlockId::FCasBlockId

Source/Runtime/Experimental/IoStore/OnDemand/Private/OnDemandInstallCache.cpp, строка 238 · prototype

```
UE::IoStore::FCasBlockId::FCasBlockId()
```

Явное объявление · строки 238–238

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1424944"></a>

## UE::IoStore::FCasBlockId::FCasBlockId

Source/Runtime/Experimental/IoStore/OnDemand/Private/OnDemandInstallCache.cpp, строка 239 · function

```
UE::IoStore::FCasBlockId::FCasBlockId(uint32 InId)
```

AST · строки 239–240

```
240 Инициализирует — : Id(InId)
240 Пустое тело функции.
```

<a id="sym-1424945"></a>

## UE::IoStore::FCasBlockId::IsValid

Source/Runtime/Experimental/IoStore/OnDemand/Private/OnDemandInstallCache.cpp, строка 242 · function

```
bool UE::IoStore::FCasBlockId::IsValid() const
```

Результат определяет оператор != для левого операнда Id и правого операнда 0.

AST · строки 242–242

```
242 Возвращает Id != 0
```

<a id="sym-1424946"></a>

## UE::IoStore::operator ==

Source/Runtime/Experimental/IoStore/OnDemand/Private/OnDemandInstallCache.cpp, строка 244 · function

```
bool UE::IoStore::operator ==(FCasBlockId LHS,FCasBlockId RHS)
```

Результат определяет оператор == для левого операнда LHS.Id и правого операнда RHS.Id.

AST · строки 244–247

```
246 Возвращает LHS.Id == RHS.Id
```

<a id="sym-1424947"></a>

## UE::IoStore::GetTypeHash

Source/Runtime/Experimental/IoStore/OnDemand/Private/OnDemandInstallCache.cpp, строка 249 · function

```
uint32 UE::IoStore::GetTypeHash(FCasBlockId BlockId)
```

Возвращает результат GetTypeHash с аргументами BlockId.Id. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 249–252

```
251 Возвращает GetTypeHash(BlockId.Id)
```

<a id="sym-1424948"></a>

## UE::IoStore::operator <<

Source/Runtime/Experimental/IoStore/OnDemand/Private/OnDemandInstallCache.cpp, строка 254 · function

```
FArchive & UE::IoStore::operator <<(FArchive & Ar,FCasBlockId & BlockId)
```

Границы Ctags · строки 254–258

```
256 Операция — Ar << BlockId.Id
257 Возвращает Ar
```

<a id="sym-1424949"></a>

## UE::IoStore::FCasLocation::IsValid

Source/Runtime/Experimental/IoStore/OnDemand/Private/OnDemandInstallCache.cpp, строка 270 · function

```
bool UE::IoStore::FCasLocation::IsValid() const
```

AST · строки 270–270

```
270 Возвращает BlockId.IsValid() && BlockOffset != MAX_uint32
```

<a id="sym-1424950"></a>

## UE::IoStore::operator ==

Source/Runtime/Experimental/IoStore/OnDemand/Private/OnDemandInstallCache.cpp, строка 272 · function

```
bool UE::IoStore::operator ==(FCasLocation LHS,FCasLocation RHS)
```

AST · строки 272–275

```
274 Возвращает LHS.BlockId == RHS.BlockId && LHS.BlockOffset == RHS.BlockOffset
```

<a id="sym-1424951"></a>

## UE::IoStore::GetTypeHash

Source/Runtime/Experimental/IoStore/OnDemand/Private/OnDemandInstallCache.cpp, строка 277 · function

```
uint32 UE::IoStore::GetTypeHash(FCasLocation Loc)
```

AST · строки 277–280

```
279 Возвращает HashCombine(GetTypeHash(Loc.BlockId), GetTypeHash(Loc.BlockOffset))
```

<a id="sym-1424952"></a>

## UE::IoStore::operator <<

Source/Runtime/Experimental/IoStore/OnDemand/Private/OnDemandInstallCache.cpp, строка 282 · function

```
FArchive & UE::IoStore::operator <<(FArchive & Ar,FCasLocation & Loc)
```

Границы Ctags · строки 282–287

```
284 Операция — Ar << Loc.BlockId
285 Операция — Ar << Loc.BlockOffset
286 Возвращает Ar
```

<a id="sym-1424953"></a>

## UE::IoStore::FCasBlockInfo::operator ==

Source/Runtime/Experimental/IoStore/OnDemand/Private/OnDemandInstallCache.cpp, строка 305 · function

```
bool UE::IoStore::FCasBlockInfo::operator ==(const FCasBlockInfo & Other) const
```

AST · строки 305–312

```
307 Возвращает FileSize == Other.FileSize && LastAccess == Other.LastAccess && LastModification == Other.LastModification && RefSize == Other.RefSize
```

<a id="sym-1424954"></a>

## UE::IoStore::FCasJournal::FHeader::IsValid

Source/Runtime/Experimental/IoStore/OnDemand/Private/OnDemandInstallCache.cpp, строка 358 · prototype

```
bool UE::IoStore::FCasJournal::FHeader::IsValid() const
```

[Разбор связанной реализации](symbols-1425.md#sym-1424975)

<a id="sym-1424955"></a>

## UE::IoStore::FCasJournal::FHeader::Size

Source/Runtime/Experimental/IoStore/OnDemand/Private/OnDemandInstallCache.cpp, строка 359 · function

```
int64 UE::IoStore::FCasJournal::FHeader::Size()
```

Возвращает результат sizeof с аргументами FHeader. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 359–359

```
359 Возвращает sizeof(FHeader)
```

<a id="sym-1424956"></a>

## UE::IoStore::FCasJournal::FFooter::IsValid

Source/Runtime/Experimental/IoStore/OnDemand/Private/OnDemandInstallCache.cpp, строка 371 · prototype

```
bool UE::IoStore::FCasJournal::FFooter::IsValid() const
```

[Разбор связанной реализации](symbols-1425.md#sym-1424976)

<a id="sym-1424957"></a>

## UE::IoStore::FCasJournal::FFooter::Size

Source/Runtime/Experimental/IoStore/OnDemand/Private/OnDemandInstallCache.cpp, строка 372 · function

```
int64 UE::IoStore::FCasJournal::FFooter::Size()
```

Возвращает результат sizeof с аргументами FFooter. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 372–372

```
372 Возвращает sizeof(FFooter)
```

<a id="sym-1424958"></a>

## UE::IoStore::FCasJournal::FEntry::Type

Source/Runtime/Experimental/IoStore/OnDemand/Private/OnDemandInstallCache.cpp, строка 430 · function

```
EType UE::IoStore::FCasJournal::FEntry::Type() const
```

AST · строки 430–430

```
430 Возвращает *reinterpret_cast<const EType*>(this)
```

<a id="sym-1424959"></a>

## UE::IoStore::FCasJournal::FEntry::CasType

Source/Runtime/Experimental/IoStore/OnDemand/Private/OnDemandInstallCache.cpp, строка 431 · function

```
EOnDemandInstallCasType UE::IoStore::FCasJournal::FEntry::CasType() const
```

AST · строки 431–435

```
433 Объявляет — const uint8* pThis = reinterpret_cast<const uint8*>(this);
434 Возвращает *reinterpret_cast<const EOnDemandInstallCasType*>(pThis + sizeof(EType))
```

<a id="sym-1424960"></a>

## UE::IoStore::FCasJournal::FEntry::Size

Source/Runtime/Experimental/IoStore/OnDemand/Private/OnDemandInstallCache.cpp, строка 436 · function

```
int64 UE::IoStore::FCasJournal::FEntry::Size()
```

Возвращает результат sizeof с аргументами FEntry. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 436–436

```
436 Возвращает sizeof(FEntry)
```

<a id="sym-1424961"></a>

## UE::IoStore::FCasJournal::FEntry::FEntry

Source/Runtime/Experimental/IoStore/OnDemand/Private/OnDemandInstallCache.cpp, строка 438 · function

```
UE::IoStore::FCasJournal::FEntry::FEntry()
```

AST · строки 438–438

```
438 Пустое тело функции.
```

<a id="sym-1424962"></a>

## UE::IoStore::FCasJournal::FTransaction::ChunkLocation

Source/Runtime/Experimental/IoStore/OnDemand/Private/OnDemandInstallCache.cpp, строка 444 · prototype

```
void UE::IoStore::FCasJournal::FTransaction::ChunkLocation(const FCasLocation & Location,const FCasAddr & Addr)
```

[Разбор связанной реализации](symbols-1425.md#sym-1424982)

<a id="sym-1424963"></a>

## UE::IoStore::FCasJournal::FTransaction::BlockCreated

Source/Runtime/Experimental/IoStore/OnDemand/Private/OnDemandInstallCache.cpp, строка 445 · prototype

```
void UE::IoStore::FCasJournal::FTransaction::BlockCreated(FCasBlockId BlockId)
```

[Разбор связанной реализации](symbols-1425.md#sym-1424983)

<a id="sym-1424964"></a>

## UE::IoStore::FCasJournal::FTransaction::BlockDeleted

Source/Runtime/Experimental/IoStore/OnDemand/Private/OnDemandInstallCache.cpp, строка 446 · prototype

```
void UE::IoStore::FCasJournal::FTransaction::BlockDeleted(FCasBlockId BlockId)
```

[Разбор связанной реализации](symbols-1425.md#sym-1424984)

<a id="sym-1424965"></a>

## UE::IoStore::FCasJournal::FTransaction::BlockAccess

Source/Runtime/Experimental/IoStore/OnDemand/Private/OnDemandInstallCache.cpp, строка 447 · prototype

```
void UE::IoStore::FCasJournal::FTransaction::BlockAccess(FCasBlockId BlockId,int64 UtcTicks)
```

[Разбор связанной реализации](symbols-1425.md#sym-1424985)

<a id="sym-1424966"></a>

## UE::IoStore::FCasJournal::FTransaction::BlockModification

Source/Runtime/Experimental/IoStore/OnDemand/Private/OnDemandInstallCache.cpp, строка 448 · prototype

```
void UE::IoStore::FCasJournal::FTransaction::BlockModification(FCasBlockId BlockId,int64 UtcTicks)
```

[Разбор связанной реализации](symbols-1425.md#sym-1424986)

<a id="sym-1424967"></a>

## UE::IoStore::FCasJournal::FTransaction::CriticalError

Source/Runtime/Experimental/IoStore/OnDemand/Private/OnDemandInstallCache.cpp, строка 449 · prototype

```
void UE::IoStore::FCasJournal::FTransaction::CriticalError(FCasJournal::EErrorCode ErrorCode)
```

[Разбор связанной реализации](symbols-1425.md#sym-1424987)

<a id="sym-1424968"></a>

## UE::IoStore::FCasJournal::Replay

Source/Runtime/Experimental/IoStore/OnDemand/Private/OnDemandInstallCache.cpp, строка 458 · prototype

```
FResult UE::IoStore::FCasJournal::Replay(const FString & JournalFile,FEntryHandler && Handler)
```

[Разбор связанной реализации](symbols-1425.md#sym-1424977)

<a id="sym-1424969"></a>

## UE::IoStore::FCasJournal::Create

Source/Runtime/Experimental/IoStore/OnDemand/Private/OnDemandInstallCache.cpp, строка 459 · prototype

```
FResult UE::IoStore::FCasJournal::Create(const FString & JournalFile)
```

[Разбор связанной реализации](symbols-1425.md#sym-1424978)

<a id="sym-1424970"></a>

## UE::IoStore::FCasJournal::Begin

Source/Runtime/Experimental/IoStore/OnDemand/Private/OnDemandInstallCache.cpp, строка 460 · prototype

```
FTransaction UE::IoStore::FCasJournal::Begin(EOnDemandInstallCasType InCasType,FString && JournalFile)
```

[Разбор связанной реализации](symbols-1425.md#sym-1424979)

<a id="sym-1424971"></a>

## UE::IoStore::FCasJournal::Begin

Source/Runtime/Experimental/IoStore/OnDemand/Private/OnDemandInstallCache.cpp, строка 461 · function

```
FTransaction UE::IoStore::FCasJournal::Begin(EOnDemandInstallCasType InCasType,const FString & JournalFile)
```

AST · строки 461–461

```
461 Возвращает Begin(InCasType, FString(JournalFile))
```

<a id="sym-1424972"></a>

## UE::IoStore::FCasJournal::Commit

Source/Runtime/Experimental/IoStore/OnDemand/Private/OnDemandInstallCache.cpp, строка 462 · prototype

```
FResult UE::IoStore::FCasJournal::Commit(FTransaction && Transaction)
```

[Разбор связанной реализации](symbols-1425.md#sym-1424981)

<a id="sym-1424973"></a>

## UE::IoStore::FCasJournal::Commit

Source/Runtime/Experimental/IoStore/OnDemand/Private/OnDemandInstallCache.cpp, строка 463 · prototype

```
FResult UE::IoStore::FCasJournal::Commit(FTransaction && Transaction,uint64 & OutByteCount,uint32 & OutOpCount)
```

[Разбор связанной реализации](symbols-1425.md#sym-1424980)

<a id="sym-1424974"></a>

## UE::IoStore::GetErrorText

Source/Runtime/Experimental/IoStore/OnDemand/Private/OnDemandInstallCache.cpp, строка 467 · function

```
const TCHAR * UE::IoStore::GetErrorText(FCasJournal::EErrorCode ErrorCode)
```

AST · строки 467–482

```
469 Выбор ветви — switch (ErrorCode)
471   Ветка FCasJournal::EErrorCode::None
472     Возвращает TEXT("None")
473   Ветка FCasJournal::EErrorCode::Simulated
474     Возвращает TEXT("Simulated error")
475   Ветка FCasJournal::EErrorCode::DefragOutOfDiskSpace
476     Возвращает TEXT("Defrag failed due to out of disk space")
477   Ветка FCasJournal::EErrorCode::DefragHashMismatch
478     Возвращает TEXT("Found corrupt chunk while defragging")
481 Возвращает TEXT("Unknown")
```

<a id="sym-1424975"></a>

## UE::IoStore::FCasJournal::FHeader::IsValid

Source/Runtime/Experimental/IoStore/OnDemand/Private/OnDemandInstallCache.cpp, строка 485 · function

```
bool UE::IoStore::FCasJournal::FHeader::IsValid() const
```

Границы Ctags · строки 485–508

```
487 Если (FMemory::Memcmp(&Magic, &FHeader::MagicSequence, sizeof(FHeader::MagicSequence)) != 0)
489   Возвращает false
492 Если (static_cast<uint32>(Version) > static_cast<uint32>(EVersion::Latest))
494   Возвращает false
498 Объявляет — const EVersion BadVersions[] = { UE_ONDEMANDINSTALLCACHE_BAD_JOURNAL_VERSIONS };
499 Перебор — for (EVersion BadVersion : BadVersions)
501   Если (Version == BadVersion)
503     Возвращает false
507 Возвращает true
```

<a id="sym-1424976"></a>

## UE::IoStore::FCasJournal::FFooter::IsValid

Source/Runtime/Experimental/IoStore/OnDemand/Private/OnDemandInstallCache.cpp, строка 510 · function

```
bool UE::IoStore::FCasJournal::FFooter::IsValid() const
```

Границы Ctags · строки 510–513

```
512 Возвращает FMemory::Memcmp(Magic, FFooter::MagicSequence, sizeof(FFooter::MagicSequence)) == 0
```

<a id="sym-1424977"></a>

## UE::IoStore::FCasJournal::Replay

Source/Runtime/Experimental/IoStore/OnDemand/Private/OnDemandInstallCache.cpp, строка 515 · function

```
FResult UE::IoStore::FCasJournal::Replay(const FString & JournalFile,FEntryHandler && Handler)
```

AST с фрагментами · строки 515–608

```
517 Объявляет — using namespace UE::IoStore::OnDemand;
519 Объявляет — IPlatformFile& Ipf = FPlatformFileManager::Get().GetPlatformFile();
521 Если (Ipf.FileExists(*JournalFile) == false)
523   Возвращает MakeJournalError(ECasErrorCode::ReplayJournalFailed, EIoErrorCode::NotFound, FString::Printf(TEXT("Failed to find '%s'"), *JournalFile))
526 Объявляет — FFileOpenResult OpenReadResult = Ipf.OpenRead(*JournalFile, IPlatformFile::EOpenReadFlags::None);
527 Если (OpenReadResult.HasError())
529   Возвращает MakeJournalError(ECasErrorCode::ReplayJournalFailed, EIoErrorCode::FileOpenFailed, FString::Printf(TEXT("Failed to open '%s'"), *JournalFile), OpenReadResult.StealError())
532 Объявляет — TUniquePtr<IFileHandle> FileHandle = OpenReadResult.StealValue();
534 Объявляет — FHeader Header;
535 Если ((FileHandle->Read(reinterpret_cast<uint8*>(&Header), FHeader::Size()) == false) || (Header.IsValid() == false))
537   Возвращает MakeJournalError(ECasErrorCode::ReplayJournalFailed, EIoErrorCode::ReadError, FString::Printf(TEXT("Failed to validate journal header in '%s'"), *JournalFile))
540 Объявляет — const int64 FileSize = FileHandle->Size();
541 Объявляет — const int64 EntryCount = (FileSize - FHeader::Size() - FFooter::Size()) / FEntry::Size();
543 Если (EntryCount < 0)
545   Возвращает MakeJournalError(ECasErrorCode::ReplayJournalFailed, EIoErrorCode::FileCorrupt, FString::Printf(TEXT("Invalid journal file '%s'"), *JournalFile))
548 Если (EntryCount == 0)
550   Возвращает MakeValue()
553 Объявляет — const int64 FooterPos = FileSize - FFooter::Size();
554 Если (FooterPos < 0)
556   Возвращает MakeJournalError(ECasErrorCode::ReplayJournalFailed, EIoErrorCode::FileCorrupt, FString::Printf(TEXT("Invalid journal footer in '%s'"), *JournalFile))
559 Объявляет — const int64 EntriesPos = FileHandle->Tell();
560 Если (FileHandle->Seek(FooterPos) == false)
562   Возвращает MakeJournalError(ECasErrorCode::ReplayJournalFailed, EIoErrorCode::FileSeekFailed, FString::Printf(TEXT("Failed to seek to footer offset %" INT64_FMT " in '%s'"), FooterPos, *JournalFile))
565 Объявляет — FFooter Footer;
566 Если ((FileHandle->Read(reinterpret_cast<uint8*>(&Footer), FFooter::Size()) == false) || (Footer.IsValid() == false))
568   Возвращает MakeJournalError(ECasErrorCode::ReplayJournalFailed, EIoErrorCode::ReadError, FString::Printf(TEXT("Failed to validate journal footer in '%s'"), *JournalFile))
571 Если (FileHandle->Seek(EntriesPos) == false)
573   Возвращает MakeJournalError(ECasErrorCode::ReplayJournalFailed, EIoErrorCode::FileSeekFailed, FString::Printf(TEXT("Failed to seek to entries offset %" INT64_FMT " in '%s'"), EntriesPos, *JournalFile))
576 Объявляет — TArray<FEntry> Entries;
577 Вызывает Entries.SetNumZeroed(IntCastChecked<int32>(EntryCount))
579 Если (FileHandle->Read(reinterpret_cast<uint8*>(Entries.GetData()), FEntry::Size() * EntryCount) == false)
581   Возвращает MakeJournalError(ECasErrorCode::ReplayJournalFailed, EIoErrorCode::ReadError, FString::Printf(TEXT("Failed to read journal entries in '%s'"), *JournalFile))
584 Вызывает UE_LOG(LogIoStoreOnDemand, Log, TEXT("Replaying %" INT64_FMT " CAS journal entries of total %.2lf KiB from '%s'"), EntryCount, ToKiB(FEntry::Size() * EntryCount), *JournalFile)
587 Перебор — for (const FEntry& Entry : Entries)
589   Если (Entry.Type() == FEntry::EType::CriticalError)
591     Объявляет — const FEntry::FCriticalError& Error = Entry.CriticalError;
592     Вызывает UE_LOGF(LogIoStoreOnDemand, Warning, "Found critical error entry '%ls' (%d) in journal '%ls'", GetErrorText(Error.ErrorCode), EnumToUnderlyingType(Error.ErrorCode), *JournalFile)
597     Возвращает MakeJournalError(ECasErrorCode::ReplayJournalFailed, EIoErrorCode::InvalidCode, FString::Printf(TEXT("Found critical error journal entry in '%s'"), *JournalFile))
600   Объявляет — FResult HandlerResult = Handler(Entry);
601   Если (HandlerResult.HasError())
603     Возвращает HandlerResult
607 Возвращает MakeValue()
```

<a id="sym-1424978"></a>

## UE::IoStore::FCasJournal::Create

Source/Runtime/Experimental/IoStore/OnDemand/Private/OnDemandInstallCache.cpp, строка 610 · function

```
FResult UE::IoStore::FCasJournal::Create(const FString & JournalFile)
```

AST · строки 610–645

```
612 Объявляет — using namespace UE::IoStore::OnDemand;
614 Объявляет — IPlatformFile& Ipf = FPlatformFileManager::Get().GetPlatformFile();
615 Вызывает Ipf.DeleteFile(*JournalFile)
617 Объявляет — FFileOpenResult OpenWriteResult(Ipf.OpenWrite(*JournalFile, IPhysicalPlatformFile::EOpenWriteFlags::None));
618 Если (OpenWriteResult.HasError())
620   Возвращает MakeJournalError( ECasErrorCode::CreateJournalFailed, EIoErrorCode::FileOpenFailed, FString::Printf(TEXT("Failed to create journal '%s'"), *JournalFile), OpenWriteResult.StealError())
626 Объявляет — TUniquePtr<IFileHandle> FileHandle = OpenWriteResult.StealValue();
628 Объявляет — FHeader Header;
629 Вызывает FMemory::Memcpy(&Header.Magic, &FHeader::MagicSequence, sizeof(FHeader::MagicSequence))
630 Записывает в Header.Version значение EVersion::Latest
632 Если (FileHandle->Write(reinterpret_cast<uint8*>(&Header), FHeader::Size()) == false)
634   Возвращает MakeJournalError(ECasErrorCode::CreateJournalFailed, EIoErrorCode::WriteError, FString::Printf(TEXT("Failed to write journal header in '%s'"), *JournalFile))
637 Объявляет — FFooter Footer;
638 Вызывает FMemory::Memcpy(&Footer.Magic, &FFooter::MagicSequence, sizeof(FFooter::MagicSequence))
639 Если (FileHandle->Write(reinterpret_cast<uint8*>(&Footer), FFooter::Size()) == false)
641   Возвращает MakeJournalError(ECasErrorCode::CreateJournalFailed, EIoErrorCode::WriteError, FString::Printf(TEXT("Failed to write journal footer in '%s'"), *JournalFile))
644 Возвращает MakeValue()
```

<a id="sym-1424979"></a>

## UE::IoStore::FCasJournal::Begin

Source/Runtime/Experimental/IoStore/OnDemand/Private/OnDemandInstallCache.cpp, строка 647 · function

```
FCasJournal::FTransaction UE::IoStore::FCasJournal::Begin(EOnDemandInstallCasType InCasType,FString && JournalFile)
```

AST · строки 647–654

```
649 Возвращает FTransaction { .JournalFile = MoveTemp(JournalFile), .CasType = InCasType }
```

<a id="sym-1424980"></a>

## UE::IoStore::FCasJournal::Commit

Source/Runtime/Experimental/IoStore/OnDemand/Private/OnDemandInstallCache.cpp, строка 656 · function

```
FResult UE::IoStore::FCasJournal::Commit(FTransaction && Transaction,uint64 & OutByteCount,uint32 & OutOpCount)
```

AST с фрагментами · строки 656–788

```
658 Объявляет — using namespace UE::IoStore::OnDemand;
660 Записывает в OutByteCount значение 0
661 Записывает в OutOpCount значение 0
663 Если (Transaction.Entries.IsEmpty())
665   Возвращает MakeValue()
668 Объявляет — IPlatformFile& Ipf = FPlatformFileManager::Get().GetPlatformFile();
672 Объявляет — FFileOpenResult OpenReadResult = Ipf.OpenRead(*Transaction.JournalFile, IPlatformFile::EOpenReadFlags::None);
673 Если (OpenReadResult.HasError())
675   Объявляет — FResult Result = MakeJournalError( ECasErrorCode::CommitJournalFailed, EIoErrorCode::FileOpenFailed, FString::Printf(TEXT("Failed to open journal '%s'"), *Transaction.JournalFile), OpenReadResult.StealError());
679   Вызывает FOnDemandInstallCacheStats::OnJournalCommit(Transaction.CasType, Result, 0)
680   Возвращает Result
683 Объявляет — TUniquePtr<IFileHandle> FileHandle = OpenReadResult.StealValue();
685 Объявляет — const int64 FileSize = FileHandle->Size();
686 Если (FileSize < FHeader::Size())
688   Объявляет — FResult Result = MakeJournalError( ECasErrorCode::CommitJournalFailed, EIoErrorCode::FileCorrupt, FString::Printf(TEXT("Failed to validate journal header in '%s'"), *Transaction.JournalFile));
690   Вызывает FOnDemandInstallCacheStats::OnJournalCommit(Transaction.CasType, Result, 0)
691   Возвращает Result
694 Объявляет — FHeader Header;
695 Если ((FileHandle->Read(reinterpret_cast<uint8*>(&Header), FHeader::Size()) == false) || (Header.IsValid() == false))
697   Объявляет — FResult Result = MakeJournalError( ECasErrorCode::CommitJournalFailed, EIoErrorCode::ReadError, FString::Printf(TEXT("Failed to validate journal header in '%s'"), *Transaction.JournalFile));
699   Вызывает FOnDemandInstallCacheStats::OnJournalCommit(Transaction.CasType, Result, 0)
700   Возвращает Result
703 Объявляет — const int64 FooterPos = FileSize - FFooter::Size();
704 Если (FileHandle->Seek(FooterPos) == false)
706   Объявляет — FResult Result = MakeJournalError( ECasErrorCode::CommitJournalFailed, EIoErrorCode::FileSeekFailed, FString::Printf(TEXT("Failed to validate journal footer in '%s'"), *Transaction.JournalFile));
708   Вызывает FOnDemandInstallCacheStats::OnJournalCommit(Transaction.CasType, Result, 0)
709   Возвращает Result
712 Объявляет — FFooter Footer;
713 Если ((FileHandle->Read(reinterpret_cast<uint8*>(&Footer), FFooter::Size()) == false) || (Footer.IsValid() == false))
715   Объявляет — FResult Result = MakeJournalError( ECasErrorCode::CommitJournalFailed, EIoErrorCode::ReadError, FString::Printf(TEXT("Found to validate journal footer in '%s'"), *Transaction.JournalFile));
717   Вызывает FOnDemandInstallCacheStats::OnJournalCommit(Transaction.CasType, Result, 0)
718   Возвращает Result
724 Объявляет — FFileOpenResult OpenWriteResult(Ipf.OpenWrite(*Transaction.JournalFile, IPhysicalPlatformFile::EOpenWriteFlags::Append));
725 Объявляет — TUniquePtr<IFileHandle> FileHandle = OpenWriteResult.HasValue() ? OpenWriteResult.StealValue() : nullptr;
726 Объявляет — const int64 FileSize = FileHandle.IsValid() ? FileHandle->Size() : -1;
727 Объявляет — const int64 EntriesPos = FileSize > 0 ? FileSize - FFooter::Size() : -1;
729 Если (EntriesPos < 0)
731   Объявляет — FResult Result = MakeJournalError( ECasErrorCode::CommitJournalFailed, EIoErrorCode::FileOpenFailed, FString::Printf(TEXT("Failed to open journal '%s'"), *Transaction.JournalFile), OpenWriteResult.HasError() ? OpenWriteResult.StealError() : FFileSystemError(FString()));
735   Вызывает FOnDemandInstallCacheStats::OnJournalCommit(Transaction.CasType, Result, 0)
736   Возвращает Result
739 Если (FileHandle->Seek(EntriesPos) == false)
741   Объявляет — FResult Result = MakeJournalError( ECasErrorCode::CommitJournalFailed, EIoErrorCode::FileSeekFailed, FString::Printf(TEXT("Failed to seek to journal entries offset %" INT64_FMT " in '%s'"), EntriesPos, *Transaction.JournalFile));
743   Вызывает FOnDemandInstallCacheStats::OnJournalCommit(Transaction.CasType, Result, 0)
744   Возвращает Result
747 Объявляет — const int64 TotalEntrySize = Transaction.Entries.Num() * FEntry::Size();
748 Если (FileHandle->Write( reinterpret_cast<const uint8*>(Transaction.Entries.GetData()), TotalEntrySize) == false)
752   Объявляет — FResult Result = MakeJournalError( ECasErrorCode::CommitJournalFailed, EIoErrorCode::WriteError, FString::Printf(TEXT("Failed to write journal entries to '%s'"), *Transaction.JournalFile));
754   Вызывает FOnDemandInstallCacheStats::OnJournalCommit(Transaction.CasType, Result, 0)
755   Возвращает Result
757 Операция — OutOpCount++
758 Обновляет OutByteCount операцией += с TotalEntrySize
760 Объявляет — FFooter Footer;
761 Вызывает FMemory::Memcpy(&Footer.Magic, &FFooter::MagicSequence, sizeof(FFooter::MagicSequence))
762 Если (FileHandle->Write(reinterpret_cast<uint8*>(&Footer), FFooter::Size()) == false)
764   Объявляет — FResult Result = MakeJournalError( ECasErrorCode::CommitJournalFailed, EIoErrorCode::WriteError, FString::Printf(TEXT("Failed to write journal footer to '%s'"), *Transaction.JournalFile));
766   Вызывает FOnDemandInstallCacheStats::OnJournalCommit(Transaction.CasType, Result, 0)
767   Возвращает Result
769 Операция — OutOpCount++
770 Обновляет OutByteCount операцией += с uint64(FFooter::Size())
772 Если (FileHandle->Flush() == false)
774   Объявляет — FResult Result = MakeJournalError( ECasErrorCode::CommitJournalFailed, EIoErrorCode::FileFlushFailed, FString::Printf(TEXT("Failed to flush journal entries to '%s'"), *Transaction.JournalFile));
776   Вызывает FOnDemandInstallCacheStats::OnJournalCommit(Transaction.CasType, Result, 0)
777   Возвращает Result
779 Операция — OutOpCount++
781 Вызывает UE_LOGF(LogIoStoreOnDemand, Log, "Committed %d CAS journal entries of total %.2lf KiB to '%ls'", Transaction.Entries.Num(), ToKiB(TotalEntrySize), *Transaction.JournalFile)
784 Объявляет — FResult Result = MakeValue();
785 Вызывает FOnDemandInstallCacheStats::OnJournalCommit(Transaction.CasType, Result, TotalEntrySize)
786 Возвращает Result
```

<a id="sym-1424981"></a>

## UE::IoStore::FCasJournal::Commit

Source/Runtime/Experimental/IoStore/OnDemand/Private/OnDemandInstallCache.cpp, строка 790 · function

```
FResult UE::IoStore::FCasJournal::Commit(FTransaction && Transaction)
```

AST · строки 790–795

```
792 Объявляет — uint64 ByteCount = 0;
793 Объявляет — uint32 OpCount = 0;
794 Возвращает Commit(MoveTemp(Transaction), ByteCount, OpCount)
```

<a id="sym-1424982"></a>

## UE::IoStore::FCasJournal::FTransaction::ChunkLocation

Source/Runtime/Experimental/IoStore/OnDemand/Private/OnDemandInstallCache.cpp, строка 797 · function

```
void UE::IoStore::FCasJournal::FTransaction::ChunkLocation(const FCasLocation & Location,const FCasAddr & Addr)
```

Границы Ctags · строки 797–805

```
799 Операция — new(&Entries.AddDefaulted_GetRef().ChunkLocation) FEntry::FChunkLocation { .CasType = CasType, .CasLocation = Location, .CasAddr = Addr }
```

<a id="sym-1424983"></a>

## UE::IoStore::FCasJournal::FTransaction::BlockCreated

Source/Runtime/Experimental/IoStore/OnDemand/Private/OnDemandInstallCache.cpp, строка 807 · function

```
void UE::IoStore::FCasJournal::FTransaction::BlockCreated(FCasBlockId BlockId)
```

Границы Ctags · строки 807–816

```
809 Операция — new(&Entries.AddDefaulted_GetRef().BlockOperation) FEntry::FBlockOperation { .Type = FEntry::EType::BlockCreated, .CasType = CasType, .BlockId = BlockId, .UtcTicks = FDateTime::UtcNow().GetTicks() }
```

<a id="sym-1424984"></a>

## UE::IoStore::FCasJournal::FTransaction::BlockDeleted

Source/Runtime/Experimental/IoStore/OnDemand/Private/OnDemandInstallCache.cpp, строка 818 · function

```
void UE::IoStore::FCasJournal::FTransaction::BlockDeleted(FCasBlockId BlockId)
```

Границы Ctags · строки 818–827

```
820 Операция — new(&Entries.AddDefaulted_GetRef().BlockOperation) FEntry::FBlockOperation { .Type = FEntry::EType::BlockDeleted, .CasType = CasType, .BlockId = BlockId, .UtcTicks = FDateTime::UtcNow().GetTicks() }
```

<a id="sym-1424985"></a>

## UE::IoStore::FCasJournal::FTransaction::BlockAccess

Source/Runtime/Experimental/IoStore/OnDemand/Private/OnDemandInstallCache.cpp, строка 829 · function

```
void UE::IoStore::FCasJournal::FTransaction::BlockAccess(FCasBlockId BlockId,int64 UtcTicks)
```

Границы Ctags · строки 829–838

```
831 Операция — new(&Entries.AddDefaulted_GetRef().BlockOperation) FEntry::FBlockOperation { .Type = FEntry::EType::BlockAccess, .CasType = CasType, .BlockId = BlockId, .UtcTicks = UtcTicks }
```

<a id="sym-1424986"></a>

## UE::IoStore::FCasJournal::FTransaction::BlockModification

Source/Runtime/Experimental/IoStore/OnDemand/Private/OnDemandInstallCache.cpp, строка 840 · function

```
void UE::IoStore::FCasJournal::FTransaction::BlockModification(FCasBlockId BlockId,int64 UtcTicks)
```

Границы Ctags · строки 840–849

```
842 Операция — new(&Entries.AddDefaulted_GetRef().BlockOperation) FEntry::FBlockOperation { .Type = FEntry::EType::BlockModification, .CasType = CasType, .BlockId = BlockId, .UtcTicks = UtcTicks }
```

<a id="sym-1424987"></a>

## UE::IoStore::FCasJournal::FTransaction::CriticalError

Source/Runtime/Experimental/IoStore/OnDemand/Private/OnDemandInstallCache.cpp, строка 851 · function

```
void UE::IoStore::FCasJournal::FTransaction::CriticalError(FCasJournal::EErrorCode ErrorCode)
```

Границы Ctags · строки 851–859

```
853 Операция — new(&Entries.AddDefaulted_GetRef().CriticalError) FEntry::FCriticalError { .Type = FEntry::EType::CriticalError, .CasType = CasType, .ErrorCode = ErrorCode }
```

<a id="sym-1424988"></a>

## UE::IoStore::FCasSnapshot::FHeader::IsValid

Source/Runtime/Experimental/IoStore/OnDemand/Private/OnDemandInstallCache.cpp, строка 884 · prototype

```
bool UE::IoStore::FCasSnapshot::FHeader::IsValid() const
```

[Разбор связанной реализации](symbols-1426.md#sym-1425040)

<a id="sym-1424989"></a>

## UE::IoStore::FCasSnapshot::FHeader::Size

Source/Runtime/Experimental/IoStore/OnDemand/Private/OnDemandInstallCache.cpp, строка 885 · function

```
int64 UE::IoStore::FCasSnapshot::FHeader::Size()
```

Возвращает результат sizeof с аргументами FHeader. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 885–885

```
885 Возвращает sizeof(FHeader)
```

<a id="sym-1424990"></a>

## UE::IoStore::FCasSnapshot::FFooter::Size

Source/Runtime/Experimental/IoStore/OnDemand/Private/OnDemandInstallCache.cpp, строка 897 · function

```
int64 UE::IoStore::FCasSnapshot::FFooter::Size()
```

Возвращает результат sizeof с аргументами FFooter. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 897–897

```
897 Возвращает sizeof(FFooter)
```

<a id="sym-1424991"></a>

## UE::IoStore::FCasSnapshot::FFooter::IsValid

Source/Runtime/Experimental/IoStore/OnDemand/Private/OnDemandInstallCache.cpp, строка 898 · prototype

```
bool UE::IoStore::FCasSnapshot::FFooter::IsValid() const
```

[Разбор связанной реализации](symbols-1426.md#sym-1425041)

<a id="sym-1424992"></a>

## UE::IoStore::FCasSnapshot::operator <<

Source/Runtime/Experimental/IoStore/OnDemand/Private/OnDemandInstallCache.cpp, строка 906 · function

```
FArchive & UE::IoStore::FCasSnapshot::operator <<(FArchive & Ar,FBlock & Block)
```

Границы Ctags · строки 906–917

```
908 Операция — Ar << Block.BlockId
909 Операция — Ar << Block.LastAccess
911 Если (Ar.CustomVer(FCasSnapshot::CustomVersionGuid) >= static_cast<int32>(EVersion::AddModificationTime))
913   Операция — Ar << Block.ModTime
916 Возвращает Ar
```

<a id="sym-1424993"></a>

## UE::IoStore::FCasSnapshot::operator <<

Source/Runtime/Experimental/IoStore/OnDemand/Private/OnDemandInstallCache.cpp, строка 928 · function

```
FArchive & UE::IoStore::FCasSnapshot::operator <<(FArchive & Ar,FCasState & InCasState)
```

Границы Ctags · строки 928–950

```
930 Операция — Ar << InCasState.Blocks
931 Операция — Ar << InCasState.ChunkLocations
932 Операция — Ar << InCasState.CurrentBlockId
934 Если (Ar.CustomVer(FCasSnapshot::CustomVersionGuid) >= static_cast<int32>(EVersion::AddCasType))
936   Операция — using UnderType = std::underlying_type<EOnDemandInstallCasType>::type;
937   Объявляет — UnderType Val = static_cast<UnderType>(InCasState.CasType);
938   Если (Ar.IsLoading())
940     Операция — Ar << Val
941     Записывает в InCasState.CasType значение static_cast<EOnDemandInstallCasType>(Val)
943   Иначе
945     Операция — Ar << Val
949 Возвращает Ar
```

<a id="sym-1424994"></a>

## UE::IoStore::FCasSnapshot::FromJournal

Source/Runtime/Experimental/IoStore/OnDemand/Private/OnDemandInstallCache.cpp, строка 958 · prototype

```
TResult<FCasSnapshot> UE::IoStore::FCasSnapshot::FromJournal(const FString & JournalFile,FCasSnapshot && BaseSnapshot)
```

[Разбор связанной реализации](symbols-1426.md#sym-1425042)

<a id="sym-1424995"></a>

## UE::IoStore::FCasSnapshot::Load

Source/Runtime/Experimental/IoStore/OnDemand/Private/OnDemandInstallCache.cpp, строка 959 · prototype

```
TResult<FCasSnapshot> UE::IoStore::FCasSnapshot::Load(const FString & SnapshotFile,int64 * OutFileSize=nullptr)
```

[Разбор связанной реализации](symbols-1426.md#sym-1425045)

<a id="sym-1424996"></a>

## UE::IoStore::FCasSnapshot::Save

Source/Runtime/Experimental/IoStore/OnDemand/Private/OnDemandInstallCache.cpp, строка 960 · prototype

```
TResult<int64> UE::IoStore::FCasSnapshot::Save(const FCasSnapshot & Snapshot,const FString & SnapshotFile)
```

[Разбор связанной реализации](symbols-1426.md#sym-1425044)

<a id="sym-1424997"></a>

## UE::IoStore::FCasSnapshot::AppendAndResetJournal

Source/Runtime/Experimental/IoStore/OnDemand/Private/OnDemandInstallCache.cpp, строка 971 · prototype

```
TResult<int64> UE::IoStore::FCasSnapshot::AppendAndResetJournal(const FString & SnapshotFile,const FString & JournalFile)
```

[Разбор связанной реализации](symbols-1426.md#sym-1425046)

Комментарий исходника

```
Append the journal file to the snapshot and reset the journal file.

@param SnapshotFile	The snapshot file to appened the journal to. May not exist yet.
@param JournalFile	The journal file to append to the snapshot, and then reset.

Note: If this operation fails, it will leave behind temporary files, call TempFilesExist() check for them.
There is no provided method to cleanup temporary files. If they are discovered, the
cache is in an inconsistent state and should be reset.
```

<a id="sym-1424998"></a>

## UE::IoStore::FCasSnapshot::TempFilesExist

Source/Runtime/Experimental/IoStore/OnDemand/Private/OnDemandInstallCache.cpp, строка 979 · prototype

```
bool UE::IoStore::FCasSnapshot::TempFilesExist(const FString & SnapshotFile,const FString & JournalFile)
```

[Разбор связанной реализации](symbols-1426.md#sym-1425047)

Комментарий исходника

```
There is no provided method to cleanup temporary files. If they are discovered, the
cacche is in an inconsistent state and should be reset.
```

<a id="sym-1424999"></a>

## UE::IoStore::FCasSnapshot::MakeTempFileName

Source/Runtime/Experimental/IoStore/OnDemand/Private/OnDemandInstallCache.cpp, строка 981 · function

```
FString UE::IoStore::FCasSnapshot::MakeTempFileName(const FString & FileName)
```

AST · строки 981–986

```
983 Объявляет — const bool bIncludeDot = true;
984 Объявляет — const FString Extension = FPaths::GetExtension(FileName, bIncludeDot) + TEXT("tmp");
985 Возвращает FPaths::ChangeExtension(FileName, Extension)
```

<a id="sym-1425000"></a>

## UE::IoStore::FCasSnapshot::FindOrAddCasState

Source/Runtime/Experimental/IoStore/OnDemand/Private/OnDemandInstallCache.cpp, строка 991 · function

```
FCasState & UE::IoStore::FCasSnapshot::FindOrAddCasState(EOnDemandInstallCasType CasType)
```

Границы Ctags · строки 991–1005

```
993 Объявляет — FCasState* Found = Algo::FindBy(CasState, CasType, &FCasState::CasType);
994 Если (Found)
996   Возвращает *Found
999 Записывает в CasState.Emplace_GetRef().CasType значение CasType
1001 Вызывает Algo::SortBy(CasState, &FCasState::CasType)
1003 Записывает в Found значение Algo::FindBy(CasState, CasType, &FCasState::CasType)
1004 Возвращает *Found
```

