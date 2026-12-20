# Записи 991001–992000

[По модулям](README.md) · [Предыдущий том](symbols-0991.md) · [Следующий том](symbols-0993.md)

<a id="sym-991001"></a>

## UE::Virtualization::SRevisionControlConnectionDialog::GetUserName

Source/Developer/Virtualization/Private/SVirtualizationRevisionControlConnectionDialog.h, строка 64 · function

```
const FString & UE::Virtualization::SRevisionControlConnectionDialog::GetUserName() const
```

Границы Ctags · строки 64–67

```
66 Возвращает UserName
```

<a id="sym-991002"></a>

## UE::Virtualization::SRevisionControlConnectionDialog::CloseModalDialog

Source/Developer/Virtualization/Private/SVirtualizationRevisionControlConnectionDialog.h, строка 71 · prototype

```
void UE::Virtualization::SRevisionControlConnectionDialog::CloseModalDialog()
```

[Разбор связанной реализации](symbols-0991.md#sym-990988)

<a id="sym-991003"></a>

## UE::Virtualization::SRevisionControlConnectionDialog::OnResetToDefaults

Source/Developer/Virtualization/Private/SVirtualizationRevisionControlConnectionDialog.h, строка 73 · prototype

```
FReply UE::Virtualization::SRevisionControlConnectionDialog::OnResetToDefaults()
```

[Разбор связанной реализации](symbols-0991.md#sym-990989)

<a id="sym-991004"></a>

## UE::Virtualization::SRevisionControlConnectionDialog::OnRetryConnection

Source/Developer/Virtualization/Private/SVirtualizationRevisionControlConnectionDialog.h, строка 74 · prototype

```
FReply UE::Virtualization::SRevisionControlConnectionDialog::OnRetryConnection()
```

[Разбор связанной реализации](symbols-0991.md#sym-990990)

<a id="sym-991005"></a>

## UE::Virtualization::SRevisionControlConnectionDialog::OnSkip

Source/Developer/Virtualization/Private/SVirtualizationRevisionControlConnectionDialog.h, строка 75 · prototype

```
FReply UE::Virtualization::SRevisionControlConnectionDialog::OnSkip()
```

[Разбор связанной реализации](symbols-0991.md#sym-990991)

<a id="sym-991006"></a>

## UE::Virtualization::SRevisionControlConnectionDialog::OnUrlClicked

Source/Developer/Virtualization/Private/SVirtualizationRevisionControlConnectionDialog.h, строка 77 · prototype

```
void UE::Virtualization::SRevisionControlConnectionDialog::OnUrlClicked() const
```

[Разбор связанной реализации](symbols-0991.md#sym-990992)

<a id="sym-991007"></a>

## UE::Virtualization::FVirtualizationModule::StartupModule

Source/Developer/Virtualization/Private/Virtualization.cpp, строка 20 · function

```
void UE::Virtualization::FVirtualizationModule::StartupModule()
```

AST · строки 20–28

```
22 Вызывает IModularFeatures::Get().RegisterModularFeature(FName("VirtualizationSourceControlUtilities"), &SourceControlutility)
24 Ветка препроцессора — #if UE_VA_WITH_SLATE
25   Объявляет — FMessageLogModule& MessageLogModule = FModuleManager::LoadModuleChecked<FMessageLogModule>("MessageLog");
26   Вызывает MessageLogModule.RegisterLogListing("LogVirtualization", LOCTEXT("AssetVirtualizationLogLabel", "Asset Virtualization"))
```

<a id="sym-991008"></a>

## UE::Virtualization::FVirtualizationModule::ShutdownModule

Source/Developer/Virtualization/Private/Virtualization.cpp, строка 30 · function

```
void UE::Virtualization::FVirtualizationModule::ShutdownModule()
```

AST · строки 30–41

```
32 Ветка препроцессора — #if UE_VA_WITH_SLATE
33   Если (FModuleManager::Get().IsModuleLoaded("MessageLog"))
35     Объявляет — FMessageLogModule& MessageLogModule = FModuleManager::GetModuleChecked<FMessageLogModule>("MessageLog");
36     Вызывает MessageLogModule.UnregisterLogListing("LogVirtualization&")
40 Вызывает IModularFeatures::Get().UnregisterModularFeature(FName("VirtualizationSourceControlUtilities"), &SourceControlutility)
```

<a id="sym-991009"></a>

## IMPLEMENT_MODULE

Source/Developer/Virtualization/Private/Virtualization.cpp, строка 51 · prototype

```
IMPLEMENT_MODULE(UE::Virtualization::FVirtualizationModule,Virtualization)
```

[Одноимённые определения макроса](macros.md#macro-656)

<a id="sym-991010"></a>

## UE::Virtualization::ToDerivedDataValueId

Source/Developer/Virtualization/Private/VirtualizationDDCBackend.cpp, строка 15 · function

```
UE::DerivedData::FValueId UE::Virtualization::ToDerivedDataValueId(const FIoHash & Id)
```

Возвращает результат UE::DerivedData::FValueId::FromHash с аргументами Id. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 15–18

```
17 Возвращает UE::DerivedData::FValueId::FromHash(Id)
```

<a id="sym-991011"></a>

## UE::Virtualization::FDDCBackend::FDDCBackend

Source/Developer/Virtualization/Private/VirtualizationDDCBackend.cpp, строка 20 · function

```
UE::Virtualization::FDDCBackend::FDDCBackend(FStringView ProjectName,FStringView ConfigName,FStringView InDebugName)
```

AST · строки 20–27

```
21 Инициализирует — : IVirtualizationBackend(ConfigName, InDebugName, EOperations::Push | EOperations::Pull) , BucketName(TEXT("BulkData")) , TransferPolicy(UE::DerivedData::ECachePolicy::None) , QueryPolicy(UE::DerivedData::ECachePolicy::None)
25 Пустое тело функции.
```

<a id="sym-991012"></a>

## UE::Virtualization::FDDCBackend::Initialize

Source/Developer/Virtualization/Private/VirtualizationDDCBackend.cpp, строка 29 · function

```
bool UE::Virtualization::FDDCBackend::Initialize(const FString & ConfigEntry)
```

AST · строки 29–70

```
31 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(Initialize::Initialize)
33 Объявляет — FString BucketNameIniFile;
34 Если (FParse::Value(*ConfigEntry, TEXT("Bucket="), BucketNameIniFile))
36   Записывает в BucketName значение BucketNameIniFile
39 Объявляет — bool bAllowLocal = true;
40 Вызывает FParse::Bool(*ConfigEntry, TEXT("LocalStorage="), bAllowLocal)
42 Объявляет — bool bAllowRemote = true;
43 Вызывает FParse::Bool(*ConfigEntry, TEXT("RemoteStorage="), bAllowRemote)
45 Вызывает UE_LOGF(LogVirtualization, Log, "[%ls] Bucket set to '%ls", *GetDebugName(), *BucketName)
46 Вызывает UE_LOGF(LogVirtualization, Log, "[%ls] Use of local storage set to '%ls", *GetDebugName(), bAllowLocal ? TEXT("true") : TEXT("false"))
47 Вызывает UE_LOGF(LogVirtualization, Log, "[%ls] Use of remote storage set to '%ls", *GetDebugName(), bAllowRemote ? TEXT("true") : TEXT("false"))
49 Если (!bAllowLocal && !bAllowRemote)
51   Вызывает UE_LOGF(LogVirtualization, Error, "[%ls] LocalStorage and RemoteStorage cannot both be disabled", *GetDebugName())
52   Возвращает false
55 Если (bAllowLocal)
57   Обновляет TransferPolicy операцией |= с UE::DerivedData::ECachePolicy::Local
58   Обновляет QueryPolicy операцией |= с UE::DerivedData::ECachePolicy::QueryLocal
61 Если (bAllowRemote)
63   Обновляет TransferPolicy операцией |= с UE::DerivedData::ECachePolicy::Remote
64   Обновляет QueryPolicy операцией |= с UE::DerivedData::ECachePolicy::QueryRemote
67 Записывает в Bucket значение UE::DerivedData::FCacheBucket(BucketName)
69 Возвращает true
```

<a id="sym-991013"></a>

## UE::Virtualization::FDDCBackend::OnConnect

Source/Developer/Virtualization/Private/VirtualizationDDCBackend.cpp, строка 72 · function

```
IVirtualizationBackend::EConnectionStatus UE::Virtualization::FDDCBackend::OnConnect()
```

AST · строки 72–75

```
74 Возвращает IVirtualizationBackend::EConnectionStatus::Connected
```

<a id="sym-991014"></a>

## UE::Virtualization::FDDCBackend::PushData

Source/Developer/Virtualization/Private/VirtualizationDDCBackend.cpp, строка 77 · function

```
bool UE::Virtualization::FDDCBackend::PushData(TArrayView<FPushRequest> Requests,EPushFlags Flags)
```

AST · строки 77–133

```
79 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(FDDCBackend::PushData)
81 Объявляет — UE::DerivedData::ICache& Cache = UE::DerivedData::GetCache();
83 Объявляет — UE::DerivedData::FRequestOwner Owner(UE::DerivedData::EPriority::Normal);
85 Объявляет — bool bWasSuccess = true;
87 Объявляет — const bool bEnableExistenceCheck = !EnumHasAllFlags(Flags, EPushFlags::Force);
92 Перебор — for (FPushRequest& Request : Requests)
94   Если (bEnableExistenceCheck && DoesPayloadExist(Request.GetIdentifier()))
96     Вызывает Request.SetResult(FPushResult::GetAsAlreadyExists())
98   Иначе
100     Объявляет — UE::DerivedData::FRequestBarrier Barrier(Owner);
102     Объявляет — UE::DerivedData::FCacheKey Key;
103     Записывает в Key.Bucket значение Bucket
104     Записывает в Key.Hash значение Request.GetIdentifier()
106     Объявляет — UE::DerivedData::FValue DerivedDataValue(Request.GetPayload());
107     Вызывает check(DerivedDataValue.GetRawHash() == Request.GetIdentifier())
109     Объявляет — UE::DerivedData::FCacheRecordBuilder RecordBuilder(Key);
110     Вызывает RecordBuilder.AddValue(ToDerivedDataValueId(Request.GetIdentifier()), DerivedDataValue)
112     Объявляет — auto Callback = [&Request, &bWasSuccess](UE::DerivedData::FCachePutResponse&& Response) { if (Response.Status == UE::DerivedData::EStatus::Ok) { Request.SetResult(FPushResult::GetAsPushed()); } else { Request.SetResult(FPushResult::GetAsError()); bWasSuccess = false; } };
126     Вызывает Cache.Put({ {{TEXT("Mirage")}, RecordBuilder.Build(), TransferPolicy} }, Owner, MoveTemp(Callback))
130 Вызывает Owner.Wait()
132 Возвращает bWasSuccess
```

<a id="sym-991015"></a>

## UE::Virtualization::FDDCBackend::PushData::__anon8acbd5610102

Source/Developer/Virtualization/Private/VirtualizationDDCBackend.cpp, строка 113 · function

```
UE::Virtualization::FDDCBackend::PushData::__anon8acbd5610102(UE::DerivedData::FCachePutResponse&& Response)
```

Лямбда AST · строки 113–123

```
112 Захват лямбды — [&Request, &bWasSuccess]
114 Если (Response.Status == UE::DerivedData::EStatus::Ok)
116   Вызывает Request.SetResult(FPushResult::GetAsPushed())
118 Иначе
120   Вызывает Request.SetResult(FPushResult::GetAsError())
121   Записывает в bWasSuccess значение false
```

<a id="sym-991016"></a>

## UE::Virtualization::FDDCBackend::PullData

Source/Developer/Virtualization/Private/VirtualizationDDCBackend.cpp, строка 135 · function

```
bool UE::Virtualization::FDDCBackend::PullData(TArrayView<FPullRequest> Requests,EPullFlags Flags,FText & OutErrors)
```

AST · строки 135–167

```
137 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(FDDCBackend::PullData)
139 Объявляет — UE::DerivedData::ICache& Cache = UE::DerivedData::GetCache();
141 Объявляет — UE::DerivedData::FRequestOwner Owner(UE::DerivedData::EPriority::Normal);
143 Перебор — for (FPullRequest& Request : Requests)
145   Объявляет — UE::DerivedData::FRequestBarrier Barrier(Owner);
147   Объявляет — UE::DerivedData::FCacheKey Key;
148   Записывает в Key.Bucket значение Bucket
149   Записывает в Key.Hash значение Request.GetIdentifier()
151   Объявляет — auto Callback = [&Request](UE::DerivedData::FCacheGetResponse&& Response) { if (Response.Status == UE::DerivedData::EStatus::Ok) { UE::DerivedData::FValueId ValueId = ToDerivedDataValueId(Request.GetIdentifier()); Request.SetPayload(Response.Record.GetValue(ValueId).GetData()); } };
161   Вызывает Cache.Get({ {{TEXT("Mirage")}, Key, TransferPolicy} }, Owner, MoveTemp(Callback))
164 Вызывает Owner.Wait()
166 Возвращает true
```

<a id="sym-991017"></a>

## UE::Virtualization::FDDCBackend::PullData::__anon8acbd5610202

Source/Developer/Virtualization/Private/VirtualizationDDCBackend.cpp, строка 152 · function

```
UE::Virtualization::FDDCBackend::PullData::__anon8acbd5610202(UE::DerivedData::FCacheGetResponse&& Response)
```

Лямбда AST · строки 152–158

```
151 Захват лямбды — [&Request]
153 Если (Response.Status == UE::DerivedData::EStatus::Ok)
155   Объявляет — UE::DerivedData::FValueId ValueId = ToDerivedDataValueId(Request.GetIdentifier());
156   Вызывает Request.SetPayload(Response.Record.GetValue(ValueId).GetData())
```

<a id="sym-991018"></a>

## UE::Virtualization::FDDCBackend::DoesPayloadExist

Source/Developer/Virtualization/Private/VirtualizationDDCBackend.cpp, строка 169 · function

```
bool UE::Virtualization::FDDCBackend::DoesPayloadExist(const FIoHash & Id)
```

AST · строки 169–193

```
171 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(FDDCBackend::DoesPayloadExist)
173 Объявляет — UE::DerivedData::ICache& Cache = UE::DerivedData::GetCache();
175 Объявляет — UE::DerivedData::FCacheKey Key;
176 Записывает в Key.Bucket значение Bucket
177 Записывает в Key.Hash значение Id
179 Объявляет — UE::DerivedData::FRequestOwner Owner(UE::DerivedData::EPriority::Blocking);
181 Объявляет — UE::DerivedData::EStatus ResultStatus;
182 Объявляет — auto Callback = [&ResultStatus](UE::DerivedData::FCacheGetResponse&& Response) { ResultStatus = Response.Status; };
188 Вызывает Cache.Get({{{TEXT("Mirage")}, Key, QueryPolicy | UE::DerivedData::ECachePolicy::SkipData}}, Owner, MoveTemp(Callback))
190 Вызывает Owner.Wait()
192 Возвращает ResultStatus == UE::DerivedData::EStatus::Ok
```

<a id="sym-991019"></a>

## UE::Virtualization::FDDCBackend::DoesPayloadExist::__anon8acbd5610302

Source/Developer/Virtualization/Private/VirtualizationDDCBackend.cpp, строка 183 · function

```
UE::Virtualization::FDDCBackend::DoesPayloadExist::__anon8acbd5610302(UE::DerivedData::FCacheGetResponse&& Response)
```

Лямбда AST · строки 183–185

```
182 Захват лямбды — [&ResultStatus]
184 Записывает в ResultStatus значение Response.Status
```

<a id="sym-991020"></a>

## UE::Virtualization::UE_REGISTER_VIRTUALIZATION_BACKEND_FACTORY

Source/Developer/Virtualization/Private/VirtualizationDDCBackend.cpp, строка 195 · prototype

```
UE::Virtualization::UE_REGISTER_VIRTUALIZATION_BACKEND_FACTORY(FDDCBackend,DDCBackend)
```

[Одноимённые определения макроса](macros.md#macro-1972)

<a id="sym-991021"></a>

## UE::Virtualization::FDDCBackend::FDDCBackend

Source/Developer/Virtualization/Private/VirtualizationDDCBackend.h, строка 31 · prototype

```
UE::Virtualization::FDDCBackend::FDDCBackend(FStringView ProjectName,FStringView ConfigName,FStringView InDebugName)
```

[Разбор связанной реализации](symbols-0992.md#sym-991011)

<a id="sym-991022"></a>

## UE::Virtualization::FDDCBackend::~FDDCBackend

Source/Developer/Virtualization/Private/VirtualizationDDCBackend.h, строка 32 · prototype

```
UE::Virtualization::FDDCBackend::~FDDCBackend()
```

Явное объявление · строки 32–32

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-991023"></a>

## UE::Virtualization::FDDCBackend::Initialize

Source/Developer/Virtualization/Private/VirtualizationDDCBackend.h, строка 37 · prototype

```
bool UE::Virtualization::FDDCBackend::Initialize(const FString & ConfigEntry)
```

[Разбор связанной реализации](symbols-0992.md#sym-991012)

<a id="sym-991024"></a>

## UE::Virtualization::FDDCBackend::OnConnect

Source/Developer/Virtualization/Private/VirtualizationDDCBackend.h, строка 39 · prototype

```
EConnectionStatus UE::Virtualization::FDDCBackend::OnConnect()
```

[Разбор связанной реализации](symbols-0992.md#sym-991013)

<a id="sym-991025"></a>

## UE::Virtualization::FDDCBackend::PushData

Source/Developer/Virtualization/Private/VirtualizationDDCBackend.h, строка 41 · prototype

```
bool UE::Virtualization::FDDCBackend::PushData(TArrayView<FPushRequest> Requests,EPushFlags Flags)
```

[Разбор связанной реализации](symbols-0992.md#sym-991014)

<a id="sym-991026"></a>

## UE::Virtualization::FDDCBackend::PullData

Source/Developer/Virtualization/Private/VirtualizationDDCBackend.h, строка 42 · prototype

```
bool UE::Virtualization::FDDCBackend::PullData(TArrayView<FPullRequest> Requests,EPullFlags Flags,FText & OutErrors)
```

[Разбор связанной реализации](symbols-0992.md#sym-991016)

<a id="sym-991027"></a>

## UE::Virtualization::FDDCBackend::DoesPayloadExist

Source/Developer/Virtualization/Private/VirtualizationDDCBackend.h, строка 44 · prototype

```
bool UE::Virtualization::FDDCBackend::DoesPayloadExist(const FIoHash & Id)
```

[Разбор связанной реализации](symbols-0992.md#sym-991018)

<a id="sym-991028"></a>

## UE::Virtualization::FFileSystemBackend::FFileSystemBackend

Source/Developer/Virtualization/Private/VirtualizationFileBackend.cpp, строка 14 · function

```
UE::Virtualization::FFileSystemBackend::FFileSystemBackend(FStringView ProjectName,FStringView ConfigName,FStringView DebugName)
```

AST · строки 14–17

```
15 Инициализирует — : IVirtualizationBackend(ConfigName, DebugName, EOperations::Push | EOperations::Pull)
16 Пустое тело функции.
```

<a id="sym-991029"></a>

## UE::Virtualization::FFileSystemBackend::Initialize

Source/Developer/Virtualization/Private/VirtualizationFileBackend.cpp, строка 19 · function

```
bool UE::Virtualization::FFileSystemBackend::Initialize(const FString & ConfigEntry)
```

AST · строки 19–65

```
21 Если (!FParse::Value(*ConfigEntry, TEXT("Path="), RootDirectory))
23   Записывает в RootDirectory значение *WriteToString<512>(FPaths::ProjectSavedDir(), TEXT("VAPayloads"))
26 Объявляет — FString EnvOverrideName;
27 Если (FParse::Value(*ConfigEntry, TEXT("EnvPathOverride="), EnvOverrideName))
29   Объявляет — FString OverridePath = FPlatformMisc::GetEnvironmentVariable(*EnvOverrideName);
30   Если (!OverridePath.IsEmpty())
32     Вызывает UE_LOGF(LogVirtualization, Log, "[%ls] Overriding path with envvar '%ls'", *GetDebugName(), *EnvOverrideName)
33     Записывает в RootDirectory значение OverridePath
37 Вызывает FPaths::NormalizeDirectoryName(RootDirectory)
38 Вызывает FPaths::RemoveDuplicateSlashes(RootDirectory)
40 Если (RootDirectory.IsEmpty())
42   Вызывает UE_LOGF(LogVirtualization, Error, "[%ls] Config file entry 'Path=' was empty", *GetDebugName())
43   Возвращает false
48 Объявляет — int32 RetryCountIniFile = INDEX_NONE;
49 Если (FParse::Value(*ConfigEntry, TEXT("RetryCount="), RetryCountIniFile))
51   Записывает в RetryCount значение RetryCountIniFile
54 Объявляет — int32 RetryWaitTimeMSIniFile = INDEX_NONE;
55 Если (FParse::Value(*ConfigEntry, TEXT("RetryWaitTime="), RetryWaitTimeMSIniFile))
57   Записывает в RetryWaitTimeMS значение RetryWaitTimeMSIniFile
61 Вызывает UE_LOGF(LogVirtualization, Log, "[%ls] Using path: '%ls'", *GetDebugName(), *FPaths::ConvertRelativePathToFull(RootDirectory))
62 Вызывает UE_LOGF(LogVirtualization, Log, "[%ls] Will retry failed read attempts %d times with a gap of %dms between them", *GetDebugName(), RetryCount, RetryWaitTimeMS)
64 Возвращает true
```

<a id="sym-991030"></a>

## UE::Virtualization::FFileSystemBackend::OnConnect

Source/Developer/Virtualization/Private/VirtualizationFileBackend.cpp, строка 67 · function

```
IVirtualizationBackend::EConnectionStatus UE::Virtualization::FFileSystemBackend::OnConnect()
```

AST · строки 67–70

```
69 Возвращает IVirtualizationBackend::EConnectionStatus::Connected
```

<a id="sym-991031"></a>

## UE::Virtualization::FFileSystemBackend::PushData

Source/Developer/Virtualization/Private/VirtualizationFileBackend.cpp, строка 72 · function

```
bool UE::Virtualization::FFileSystemBackend::PushData(TArrayView<FPushRequest> Requests,EPushFlags Flags)
```

AST · строки 72–181

```
74 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(FFileSystemBackend::PushData)
76 Объявляет — int32 ErrorCount = 0;
78 Объявляет — const bool bEnableExistenceCheck = !EnumHasAllFlags(Flags, EPushFlags::Force);
80 Перебор — for (FPushRequest& Request : Requests)
82   Объявляет — const FIoHash& PayloadId = Request.GetIdentifier();
84   Если (bEnableExistenceCheck && DoesPayloadExist(PayloadId))
86     Вызывает UE_LOGF(LogVirtualization, Verbose, "[%ls] Already has a copy of the payload '%ls'.", *GetDebugName(), *LexToString(PayloadId))
87     Вызывает Request.SetResult(FPushResult::GetAsAlreadyExists())
89     Переходит к следующей итерации — continue;
97   Объявляет — const FString TempFilePath = FPaths::CreateTempFilename(*FPaths::ProjectSavedDir(), TEXT("vapayload"));
99   Объявляет — TUniquePtr<FArchive> FileAr(IFileManager::Get().CreateFileWriter(*TempFilePath));
101   Если (FileAr == nullptr)
103     Объявляет — TStringBuilder<MAX_SPRINTF> SystemErrorMsg;
104     Вызывает Utils::GetFormattedSystemError(SystemErrorMsg)
106     Вызывает UE_LOGF(LogVirtualization, Error, "[%ls] Failed to write payload '%ls' to '%ls' due to system error: %ls", *GetDebugName(), *LexToString(PayloadId), *TempFilePath, SystemErrorMsg.ToString())
112     Операция — ErrorCount++
113     Вызывает Request.SetResult(FPushResult::GetAsError())
115     Переходит к следующей итерации — continue;
119   Объявляет — FCompressedBuffer Payload = Request.GetPayload();
120   Операция — *FileAr << Payload
123   Если (!FileAr->Close())
125     Объявляет — TStringBuilder<MAX_SPRINTF> SystemErrorMsg;
126     Вызывает Utils::GetFormattedSystemError(SystemErrorMsg)
128     Вызывает UE_LOGF(LogVirtualization, Error, "[%ls] Failed to write payload '%ls' contents to '%ls' due to system error: %ls", *GetDebugName(), *LexToString(PayloadId), *TempFilePath, SystemErrorMsg.ToString())
134     Вызывает IFileManager::Get().Delete(*TempFilePath, true, false, true)
136     Операция — ErrorCount++
137     Вызывает Request.SetResult(FPushResult::GetAsError())
139     Переходит к следующей итерации — continue;
142   Объявляет — TStringBuilder<512> FilePath;
143   Вызывает CreateFilePath(PayloadId, FilePath)
146   Если (IFileManager::Get().Move(FilePath.ToString(), *TempFilePath, /*Replace*/ false, /*EvenIfReadOnly*/ false, /*Attributes*/ false, /*bDoNotRetryOrError*/ true))
148     Вызывает Request.SetResult(FPushResult::GetAsPushed())
150   Иначе
153     Объявляет — TStringBuilder<MAX_SPRINTF> SystemErrorMsg;
154     Вызывает Utils::GetFormattedSystemError(SystemErrorMsg)
156     Вызывает IFileManager::Get().Delete(*TempFilePath, true, false, true)
160     Если (DoesPayloadExist(PayloadId))
162       Вызывает UE_LOGF(LogVirtualization, Verbose, "[%ls] Already has a copy of the payload '%ls'.", *GetDebugName(), *LexToString(PayloadId))
163       Вызывает Request.SetResult(FPushResult::GetAsAlreadyExists())
164       Переходит к следующей итерации — continue;
166     Иначе
168       Вызывает UE_LOGF(LogVirtualization, Error, "[%ls] Failed to move payload '%ls' to it's final location '%ls' due to system error: %ls", *GetDebugName(), *LexToString(PayloadId), *FilePath, SystemErrorMsg.ToString())
174       Операция — ErrorCount++
175       Вызывает Request.SetResult(FPushResult::GetAsError())
180 Возвращает ErrorCount == 0
```

<a id="sym-991032"></a>

## UE::Virtualization::FFileSystemBackend::PullData

Source/Developer/Virtualization/Private/VirtualizationFileBackend.cpp, строка 183 · function

```
bool UE::Virtualization::FFileSystemBackend::PullData(TArrayView<FPullRequest> Requests,EPullFlags Flags,FText & OutErrors)
```

AST · строки 183–236

```
185 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(FFileSystemBackend::PullData)
187 Перебор — for (FPullRequest& Request : Requests)
189   Объявляет — TStringBuilder<512> FilePath;
190   Вызывает CreateFilePath(Request.GetIdentifier(), FilePath)
193   Если (!IFileManager::Get().FileExists(FilePath.ToString()))
195     Вызывает UE_LOGF(LogVirtualization, VeryVerbose, "[%ls] Does not contain the payload '%ls'", *GetDebugName(), *LexToString(Request.GetIdentifier()))
199     Переходит к следующей итерации — continue;
202   Объявляет — TUniquePtr<FArchive> FileAr = OpenFileForReading(FilePath.ToString());
204   Если (FileAr == nullptr)
206     Объявляет — TStringBuilder<MAX_SPRINTF> SystemErrorMsg;
207     Вызывает Utils::GetFormattedSystemError(SystemErrorMsg)
209     Вызывает UE_LOGF(LogVirtualization, Error, "[%ls] Failed to load payload '%ls' from file '%ls' due to system error: %ls", *GetDebugName(), *LexToString(Request.GetIdentifier()), FilePath.ToString(), SystemErrorMsg.ToString())
215     Вызывает Request.SetError()
217     Переходит к следующей итерации — continue;
220   Вызывает Request.SetPayload(FCompressedBuffer::Load(*FileAr))
222   Если (FileAr->IsError())
224     Вызывает UE_LOGF(LogVirtualization, Error, "[%ls] Failed to serialize payload '%ls' from file '%ls'", *GetDebugName(), *LexToString(Request.GetIdentifier()), FilePath.ToString())
229     Вызывает Request.SetError()
231     Переходит к следующей итерации — continue;
235 Возвращает true
```

<a id="sym-991033"></a>

## UE::Virtualization::FFileSystemBackend::DoesPayloadExist

Source/Developer/Virtualization/Private/VirtualizationFileBackend.cpp, строка 238 · function

```
bool UE::Virtualization::FFileSystemBackend::DoesPayloadExist(const FIoHash & Id)
```

AST · строки 238–246

```
240 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(FFileSystemBackend::DoesPayloadExist)
242 Объявляет — TStringBuilder<512> FilePath;
243 Вызывает CreateFilePath(Id, FilePath)
245 Возвращает IFileManager::Get().FileExists(FilePath.ToString())
```

<a id="sym-991034"></a>

## UE::Virtualization::FFileSystemBackend::CreateFilePath

Source/Developer/Virtualization/Private/VirtualizationFileBackend.cpp, строка 248 · function

```
void UE::Virtualization::FFileSystemBackend::CreateFilePath(const FIoHash & PayloadId,FStringBuilderBase & OutPath)
```

AST · строки 248–254

```
250 Объявляет — TStringBuilder<52> PayloadPath;
251 Вызывает Utils::PayloadIdToPath(PayloadId, PayloadPath)
253 Операция — OutPath << RootDirectory << TEXT("/") << PayloadPath
```

<a id="sym-991035"></a>

## UE::Virtualization::FFileSystemBackend::OpenFileForReading

Source/Developer/Virtualization/Private/VirtualizationFileBackend.cpp, строка 256 · function

```
TUniquePtr<FArchive> UE::Virtualization::FFileSystemBackend::OpenFileForReading(const TCHAR * FilePath)
```

AST · строки 256–279

```
258 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(FFileSystemBackend::OpenFileForReading)
260 Объявляет — int32 Retries = 0;
262 Цикл с условием — while (Retries < RetryCount)
264   Объявляет — TUniquePtr<FArchive> FileAr(IFileManager::Get().CreateFileReader(FilePath));
265   Если (FileAr)
267     Возвращает FileAr
269   Иначе
271     Вызывает UE_LOGF(LogVirtualization, Warning, "[%ls] Failed to open '%ls' for reading attempt retrying (%d/%d) in %dms...", *GetDebugName(), FilePath, Retries, RetryCount, RetryWaitTimeMS)
272     Вызывает FPlatformProcess::SleepNoStats(static_cast<float>(RetryWaitTimeMS) * 0.001f)
274     Операция — Retries++
278 Возвращает nullptr
```

<a id="sym-991036"></a>

## UE::Virtualization::UE_REGISTER_VIRTUALIZATION_BACKEND_FACTORY

Source/Developer/Virtualization/Private/VirtualizationFileBackend.cpp, строка 281 · prototype

```
UE::Virtualization::UE_REGISTER_VIRTUALIZATION_BACKEND_FACTORY(FFileSystemBackend,FileSystem)
```

[Одноимённые определения макроса](macros.md#macro-1972)

<a id="sym-991037"></a>

## UE::Virtualization::FFileSystemBackend::FFileSystemBackend

Source/Developer/Virtualization/Private/VirtualizationFileBackend.h, строка 37 · prototype

```
UE::Virtualization::FFileSystemBackend::FFileSystemBackend(FStringView ProjectName,FStringView ConfigName,FStringView DebugName)
```

[Разбор связанной реализации](symbols-0992.md#sym-991028)

<a id="sym-991038"></a>

## UE::Virtualization::FFileSystemBackend::~FFileSystemBackend

Source/Developer/Virtualization/Private/VirtualizationFileBackend.h, строка 38 · prototype

```
UE::Virtualization::FFileSystemBackend::~FFileSystemBackend()
```

Явное объявление · строки 38–38

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-991039"></a>

## UE::Virtualization::FFileSystemBackend::Initialize

Source/Developer/Virtualization/Private/VirtualizationFileBackend.h, строка 43 · prototype

```
bool UE::Virtualization::FFileSystemBackend::Initialize(const FString & ConfigEntry)
```

[Разбор связанной реализации](symbols-0992.md#sym-991029)

<a id="sym-991040"></a>

## UE::Virtualization::FFileSystemBackend::OnConnect

Source/Developer/Virtualization/Private/VirtualizationFileBackend.h, строка 45 · prototype

```
EConnectionStatus UE::Virtualization::FFileSystemBackend::OnConnect()
```

[Разбор связанной реализации](symbols-0992.md#sym-991030)

<a id="sym-991041"></a>

## UE::Virtualization::FFileSystemBackend::PushData

Source/Developer/Virtualization/Private/VirtualizationFileBackend.h, строка 47 · prototype

```
bool UE::Virtualization::FFileSystemBackend::PushData(TArrayView<FPushRequest> Requests,EPushFlags Flags)
```

[Разбор связанной реализации](symbols-0992.md#sym-991031)

<a id="sym-991042"></a>

## UE::Virtualization::FFileSystemBackend::PullData

Source/Developer/Virtualization/Private/VirtualizationFileBackend.h, строка 48 · prototype

```
bool UE::Virtualization::FFileSystemBackend::PullData(TArrayView<FPullRequest> Requests,EPullFlags Flags,FText & OutErrors)
```

[Разбор связанной реализации](symbols-0992.md#sym-991032)

<a id="sym-991043"></a>

## UE::Virtualization::FFileSystemBackend::DoesPayloadExist

Source/Developer/Virtualization/Private/VirtualizationFileBackend.h, строка 50 · prototype

```
bool UE::Virtualization::FFileSystemBackend::DoesPayloadExist(const FIoHash & Id)
```

[Разбор связанной реализации](symbols-0992.md#sym-991033)

<a id="sym-991044"></a>

## UE::Virtualization::FFileSystemBackend::CreateFilePath

Source/Developer/Virtualization/Private/VirtualizationFileBackend.h, строка 54 · prototype

```
void UE::Virtualization::FFileSystemBackend::CreateFilePath(const FIoHash & PayloadId,FStringBuilderBase & OutPath)
```

[Разбор связанной реализации](symbols-0992.md#sym-991034)

<a id="sym-991045"></a>

## UE::Virtualization::FFileSystemBackend::OpenFileForReading

Source/Developer/Virtualization/Private/VirtualizationFileBackend.h, строка 56 · prototype

```
TUniquePtr<FArchive> UE::Virtualization::FFileSystemBackend::OpenFileForReading(const TCHAR * FilePath)
```

[Разбор связанной реализации](symbols-0992.md#sym-991035)

<a id="sym-991046"></a>

## UVirtualizationFilterSettings::UVirtualizationFilterSettings

Source/Developer/Virtualization/Private/VirtualizationFilterSettings.cpp, строка 7 · function

```
UVirtualizationFilterSettings::UVirtualizationFilterSettings(const FObjectInitializer & ObjectInitializer)
```

AST · строки 7–11

```
8 Инициализирует — : Super(ObjectInitializer)
9 Пустое тело функции.
```

<a id="sym-991047"></a>

## UE::Virtualization::UE_REGISTER_VIRTUALIZATION_SYSTEM

Source/Developer/Virtualization/Private/VirtualizationManager.cpp, строка 28 · prototype

```
UE::Virtualization::UE_REGISTER_VIRTUALIZATION_SYSTEM(UE::Virtualization::FVirtualizationManager,Default)
```

[Одноимённые определения макроса](macros.md#macro-1974)

<a id="sym-991048"></a>

## UE::Virtualization::ENUM_CLASS_FLAGS

Source/Developer/Virtualization/Private/VirtualizationManager.cpp, строка 30 · prototype

```
UE::Virtualization::ENUM_CLASS_FLAGS(FVirtualizationManager::ECachingPolicy)
```

[Одноимённые определения макроса](macros.md#macro-508)

<a id="sym-991049"></a>

## UE::Virtualization::FConditionalScopeLock::UE_NONCOPYABLE

Source/Developer/Virtualization/Private/VirtualizationManager.cpp, строка 62 · prototype

```
UE::Virtualization::FConditionalScopeLock::UE_NONCOPYABLE(FConditionalScopeLock)
```

[Одноимённые определения макроса](macros.md#macro-1969)

<a id="sym-991050"></a>

## UE::Virtualization::FConditionalScopeLock::FConditionalScopeLock

Source/Developer/Virtualization/Private/VirtualizationManager.cpp, строка 64 · function

```
UE::Virtualization::FConditionalScopeLock::FConditionalScopeLock(FCriticalSection * InSyncObject,bool bShouldLock)
```

AST · строки 64–77

```
66 Вызывает checkf(InSyncObject != nullptr, TEXT("InSyncObject must point to a valid FCriticalSection"))
68 Если (bShouldLock)
70   Записывает в SyncObject значение InSyncObject
71   Вызывает SyncObject->Lock()
73 Иначе
75   Записывает в SyncObject значение nullptr
```

<a id="sym-991051"></a>

## UE::Virtualization::FConditionalScopeLock::~FConditionalScopeLock

Source/Developer/Virtualization/Private/VirtualizationManager.cpp, строка 80 · function

```
UE::Virtualization::FConditionalScopeLock::~FConditionalScopeLock()
```

AST · строки 80–86

```
82 Если (SyncObject != nullptr)
84   Вызывает SyncObject->Unlock()
```

<a id="sym-991052"></a>

## UE::Virtualization::FDisableUnattendedScriptGlobal::FDisableUnattendedScriptGlobal

Source/Developer/Virtualization/Private/VirtualizationManager.cpp, строка 103 · function

```
UE::Virtualization::FDisableUnattendedScriptGlobal::FDisableUnattendedScriptGlobal()
```

AST · строки 103–110

```
105 Если (IsInGameThread())
107   Записывает в bOriginalValue значение GIsRunningUnattendedScript
108   Записывает в GIsRunningUnattendedScript значение false
```

<a id="sym-991053"></a>

## UE::Virtualization::FDisableUnattendedScriptGlobal::~FDisableUnattendedScriptGlobal

Source/Developer/Virtualization/Private/VirtualizationManager.cpp, строка 112 · function

```
UE::Virtualization::FDisableUnattendedScriptGlobal::~FDisableUnattendedScriptGlobal()
```

AST · строки 112–118

```
114 Если (IsInGameThread())
116   Записывает в GIsRunningUnattendedScript значение bOriginalValue
```

<a id="sym-991054"></a>

## UE::Virtualization::FPullRequestCollection::UE_NONCOPYABLE

Source/Developer/Virtualization/Private/VirtualizationManager.cpp, строка 140 · prototype

```
UE::Virtualization::FPullRequestCollection::UE_NONCOPYABLE(FPullRequestCollection)
```

[Одноимённые определения макроса](macros.md#macro-1969)

<a id="sym-991055"></a>

## UE::Virtualization::FPullRequestCollection::FPullRequestCollection

Source/Developer/Virtualization/Private/VirtualizationManager.cpp, строка 142 · prototype

```
UE::Virtualization::FPullRequestCollection::FPullRequestCollection()
```

Явное объявление · строки 142–142

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-991056"></a>

## UE::Virtualization::FPullRequestCollection::FPullRequestCollection

Source/Developer/Virtualization/Private/VirtualizationManager.cpp, строка 143 · function

```
UE::Virtualization::FPullRequestCollection::FPullRequestCollection(TArrayView<FPullRequest> InRequests)
```

AST · строки 143–164

```
144 Инициализирует — : OriginalRequests(InRequests)
146 Вызывает CurrentRequests.Reserve(OriginalRequests.Num())
149 Объявляет — TSet<FIoHash, DefaultKeyFuncs<FIoHash>, TInlineSetAllocator<UE_INLINE_ALLOCATION_COUNT>> UniquePayloads;
151 Перебор — for (FPullRequest& Request : OriginalRequests)
153   Если (Request.GetIdentifier().IsZero())
155     Вызывает Request.SetError()
156     Вызывает UE_LOGF(LogVirtualization, Error, "Attempting to pull a virtualized payload with an invalid FIoHash")
158   Иначе
158     Если (!UniquePayloads.Contains(Request.GetIdentifier()))
160       Вызывает CurrentRequests.Add(Request)
161       Вызывает UniquePayloads.Add(Request.GetIdentifier())
```

<a id="sym-991057"></a>

## UE::Virtualization::FPullRequestCollection::~FPullRequestCollection

Source/Developer/Virtualization/Private/VirtualizationManager.cpp, строка 166 · function

```
UE::Virtualization::FPullRequestCollection::~FPullRequestCollection()
```

AST · строки 166–179

```
168 Перебор — for (FPullRequest& Request : OriginalRequests)
170   Если (FCompressedBuffer* Payload = LoadedPayloads.Find(Request.GetIdentifier()))
172     Вызывает Request.SetPayload(*Payload)
174   Иначе
176     Вызывает Request.SetError()
```

<a id="sym-991058"></a>

## UE::Virtualization::FPullRequestCollection::OnPullCompleted

Source/Developer/Virtualization/Private/VirtualizationManager.cpp, строка 191 · function

```
TArray<FPushRequest> UE::Virtualization::FPullRequestCollection::OnPullCompleted(const IVirtualizationBackend & Backend,bool bRequirePayloadsToCache)
```

AST · строки 191–222

```
193 Объявляет — TArray<FPushRequest> PayloadsToCache;
194 Если (bRequirePayloadsToCache)
196   Вызывает PayloadsToCache.Reserve(CurrentRequests.Num())
199 Цикл — for (int32 Index = 0; Index < CurrentRequests.Num();)
201   Объявляет — const FPullRequest& Request = CurrentRequests[Index];
202   Если (Request.IsSuccess())
204     Если (bRequirePayloadsToCache)
206       Вызывает PayloadsToCache.Emplace(FPushRequest(Request.GetIdentifier(), Request.GetPayload(), FString()))
209     Вызывает LoadedPayloads.Add(Request.GetIdentifier(), Request.GetPayload())
211     Вызывает CurrentRequests.RemoveAtSwap(Index)
213     Вызывает UE_LOGF(LogVirtualization, VeryVerbose, "[%ls] pulled payload '%ls'", *Backend.GetDebugName(), *LexToString(Request.GetIdentifier()))
215   Иначе
217     Операция — ++Index
221 Возвращает PayloadsToCache
```

<a id="sym-991059"></a>

## UE::Virtualization::FPullRequestCollection::GetRequests

Source/Developer/Virtualization/Private/VirtualizationManager.cpp, строка 225 · function

```
TArrayView<FPullRequest> UE::Virtualization::FPullRequestCollection::GetRequests()
```

AST · строки 225–228

```
227 Возвращает CurrentRequests
```

<a id="sym-991060"></a>

## UE::Virtualization::FPullRequestCollection::GetFailedPayloads

Source/Developer/Virtualization/Private/VirtualizationManager.cpp, строка 230 · function

```
TArray<FIoHash> UE::Virtualization::FPullRequestCollection::GetFailedPayloads() const
```

AST · строки 230–243

```
232 Объявляет — TArray<FIoHash> FailedPayloads;
234 Перебор — for (const FPullRequest& Request : CurrentRequests)
236   Если (!Request.IsSuccess())
238     Вызывает FailedPayloads.Add(Request.GetIdentifier())
242 Возвращает FailedPayloads
```

<a id="sym-991061"></a>

## UE::Virtualization::FPullRequestCollection::IsWorkComplete

Source/Developer/Virtualization/Private/VirtualizationManager.cpp, строка 246 · function

```
bool UE::Virtualization::FPullRequestCollection::IsWorkComplete() const
```

Возвращает результат CurrentRequests.IsEmpty без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 246–249

```
248 Возвращает CurrentRequests.IsEmpty()
```

<a id="sym-991062"></a>

## UE::Virtualization::LexToString

Source/Developer/Virtualization/Private/VirtualizationManager.cpp, строка 258 · function

```
const TCHAR * UE::Virtualization::LexToString(EPackageFilterMode Value)
```

AST · строки 258–270

```
260 Выбор ветви — switch (Value)
262   Ветка EPackageFilterMode::OptIn
263     Возвращает TEXT("OptIn")
264   Ветка EPackageFilterMode::OptOut
265     Возвращает TEXT("OptOut")
266   Ветка default
267     Вызывает checkNoEntry()
268     Возвращает TEXT("")
```

<a id="sym-991063"></a>

## UE::Virtualization::LexTryParseString

Source/Developer/Virtualization/Private/VirtualizationManager.cpp, строка 272 · function

```
bool UE::Virtualization::LexTryParseString(EPackageFilterMode & OutValue,FStringView Buffer)
```

AST · строки 272–286

```
274 Если (Buffer == TEXT("OptOut"))
276   Записывает в OutValue значение EPackageFilterMode::OptOut
277   Возвращает true
279 Иначе
279   Если (Buffer == TEXT("OptIn"))
281     Записывает в OutValue значение EPackageFilterMode::OptIn
282     Возвращает true
285 Возвращает false
```

<a id="sym-991064"></a>

## UE::Virtualization::IsCmdLineParamSet

Source/Developer/Virtualization/Private/VirtualizationManager.cpp, строка 292 · function

```
bool UE::Virtualization::IsCmdLineParamSet(const TCHAR * Cmd,const TCHAR * AlternativeCmd)
```

AST · строки 292–307

```
294 Объявляет — const TCHAR* CmdLine = FCommandLine::Get();
296 Если (FParse::Param(CmdLine, Cmd))
298   Возвращает true
301 Если (FParse::Param(CmdLine, AlternativeCmd))
303   Возвращает true
306 Возвращает false
```

<a id="sym-991065"></a>

## UE::Virtualization::IsCmdLineValueSet

Source/Developer/Virtualization/Private/VirtualizationManager.cpp, строка 314 · function

```
bool UE::Virtualization::IsCmdLineValueSet(const TCHAR * Cmd,const TCHAR * AlternativeCmd,T & OutValue)
```

AST · строки 314–329

```
316 Объявляет — const TCHAR* CmdLine = FCommandLine::Get();
318 Если (FParse::Value(CmdLine, Cmd, OutValue))
320   Возвращает true
323 Если (FParse::Value(CmdLine, AlternativeCmd, OutValue))
325   Возвращает true
328 Возвращает false
```

<a id="sym-991066"></a>

## UE::Virtualization::SetPushRequestsResult

Source/Developer/Virtualization/Private/VirtualizationManager.cpp, строка 332 · function

```
void UE::Virtualization::SetPushRequestsResult(TArrayView<FPushRequest> Requests,FPushResult Result)
```

AST · строки 332–338

```
334 Перебор — for (FPushRequest& Request : Requests)
336   Вызывает Request.SetResult(Result)
```

<a id="sym-991067"></a>

## UE::Virtualization::FindBackendFactories

Source/Developer/Virtualization/Private/VirtualizationManager.cpp, строка 341 · function

```
FVirtualizationManager::FRegistedFactories UE::Virtualization::FindBackendFactories()
```

AST · строки 341–363

```
343 Объявляет — FVirtualizationManager::FRegistedFactories BackendFactories;
345 Объявляет — TArray<IVirtualizationBackendFactory*> FactoriesArray = IModularFeatures::Get().GetModularFeatureImplementations<IVirtualizationBackendFactory>(FName("VirtualizationBackendFactory"));
346 Перебор — for (IVirtualizationBackendFactory* FactoryInterface : FactoriesArray)
348   Вызывает checkf(FactoryInterface != nullptr, TEXT("A nullptr was added to the modular features for 'VirtualizationBackendFactory'"))
350   Объявляет — const FName FactoryName = FactoryInterface->GetName();
352   Если (!BackendFactories.Contains(FactoryName))
354     Вызывает BackendFactories.Add(FactoryName, FactoryInterface)
356   Иначе
358     Вызывает UE_LOGF(LogVirtualization, Error, "Duplicate IBackendFactory found! Name '%ls'", *FactoryName.ToString())
362 Возвращает BackendFactories
```

<a id="sym-991068"></a>

## UE::Virtualization::ParseEntries

Source/Developer/Virtualization/Private/VirtualizationManager.cpp, строка 366 · function

```
TArray<FString> UE::Virtualization::ParseEntries(const FString & Data)
```

AST · строки 366–386

```
368 Объявляет — TArray<FString> Entries;
370 Объявляет — const TCHAR* DataPtr = *Data;
372 Объявляет — const TCHAR* EntryLabel = TEXT("Entry=");
373 Объявляет — const int32 EntryLabelLength = FCString::Strlen(EntryLabel);
375 Объявляет — FString ConfigEntryName;
376 Цикл с условием — while (FParse::Value(DataPtr, EntryLabel, ConfigEntryName))
378   Вызывает Entries.Add(ConfigEntryName)
382   Обновляет DataPtr операцией += с EntryLabelLength + ConfigEntryName.Len()
385 Возвращает Entries
```

<a id="sym-991069"></a>

## UE::Virtualization::SanitizeFilePaths

Source/Developer/Virtualization/Private/VirtualizationManager.cpp, строка 395 · function

```
TArray<FString> UE::Virtualization::SanitizeFilePaths(TConstArrayView<FString> FilePaths)
```

AST · строки 395–413

```
397 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(SanitizeFilePaths)
399 Объявляет — TArray<FString> SanitizedPaths;
400 Вызывает SanitizedPaths.Reserve(FilePaths.Num())
402 Перебор — for (const FString& Path : FilePaths)
404   Объявляет — FString SanitizedPath = Path;
406   Вызывает FPaths::NormalizeFilename(SanitizedPath)
407   Вызывает FPaths::RemoveDuplicateSlashes(SanitizedPath)
409   Вызывает SanitizedPaths.Emplace(MoveTemp(SanitizedPath))
412 Возвращает SanitizedPaths
```

<a id="sym-991070"></a>

## UE::Virtualization::Profiling::CreateStats

Source/Developer/Virtualization/Private/VirtualizationManager.cpp, строка 429 · function

```
void UE::Virtualization::Profiling::CreateStats(const IVirtualizationBackend & Backend)
```

AST · строки 429–434

```
431 Вызывает CacheStats.Add(Backend.GetDebugName())
432 Вызывает PushStats.Add(Backend.GetDebugName())
433 Вызывает PullStats.Add(Backend.GetDebugName())
```

<a id="sym-991071"></a>

## UE::Virtualization::Profiling::GetCacheStats

Source/Developer/Virtualization/Private/VirtualizationManager.cpp, строка 436 · function

```
FCookStats::CallStats & UE::Virtualization::Profiling::GetCacheStats(const IVirtualizationBackend & Backend)
```

Границы Ctags · строки 436–439

```
438 Возвращает *CacheStats.Find(Backend.GetDebugName())
```

<a id="sym-991072"></a>

## UE::Virtualization::Profiling::GetPushStats

Source/Developer/Virtualization/Private/VirtualizationManager.cpp, строка 441 · function

```
FCookStats::CallStats & UE::Virtualization::Profiling::GetPushStats(const IVirtualizationBackend & Backend)
```

Границы Ctags · строки 441–444

```
443 Возвращает *PushStats.Find(Backend.GetDebugName())
```

<a id="sym-991073"></a>

## UE::Virtualization::Profiling::GetPullStats

Source/Developer/Virtualization/Private/VirtualizationManager.cpp, строка 446 · function

```
FCookStats::CallStats & UE::Virtualization::Profiling::GetPullStats(const IVirtualizationBackend & Backend)
```

Границы Ctags · строки 446–449

```
448 Возвращает *PullStats.Find(Backend.GetDebugName())
```

<a id="sym-991074"></a>

## UE::Virtualization::Profiling::HasProfilingData

Source/Developer/Virtualization/Private/VirtualizationManager.cpp, строка 451 · function

```
bool UE::Virtualization::Profiling::HasProfilingData(const TMap<FString,FCookStats::CallStats> & Stats)
```

AST · строки 451–467

```
453 Перебор — for (const auto& Iterator : Stats)
455   Если (Iterator.Value.GetAccumulatedValueAnyThread(FCookStats::CallStats::EHitOrMiss::Hit, FCookStats::CallStats::EStatType::Counter) > 0)
457     Возвращает true
460   Если (Iterator.Value.GetAccumulatedValueAnyThread(FCookStats::CallStats::EHitOrMiss::Miss, FCookStats::CallStats::EStatType::Counter) > 0)
462     Возвращает true
466 Возвращает false
```

<a id="sym-991075"></a>

## UE::Virtualization::Profiling::HasProfilingData

Source/Developer/Virtualization/Private/VirtualizationManager.cpp, строка 470 · function

```
bool UE::Virtualization::Profiling::HasProfilingData()
```

AST · строки 470–473

```
472 Возвращает HasProfilingData(CacheStats) || HasProfilingData(PushStats) || HasProfilingData(PullStats)
```

<a id="sym-991076"></a>

## UE::Virtualization::Profiling::LogStats

Source/Developer/Virtualization/Private/VirtualizationManager.cpp, строка 475 · function

```
void UE::Virtualization::Profiling::LogStats()
```

AST · строки 475–516

```
477 Если (!HasProfilingData())
479   Вызывает UE_LOGF(LogVirtualization, Display, "Skipping profile data as there was no activity to report")
480   Завершает вызов без значения
483 Вызывает UE_LOGF(LogVirtualization, Display, "")
484 Вызывает UE_LOGF(LogVirtualization, Display, "Virtualization ProfileData")
485 Вызывает UE_LOGF(LogVirtualization, Display, "=============================================================================================")
487 Объявляет — auto PrintStats = [](const TCHAR* Name, const TMap<FString, FCookStats::CallStats>& Stats) { if (HasProfilingData(Stats)) { UE_LOGF(LogVirtualization, Display, "%-40ls|%10ls|%15ls|%12ls|%11ls|", Name, TEXT("TotalCount"), TEXT("TotalSize (MiB)"), TEXT("TotalTime(s)"), TEXT("AvgTime(ms)")); UE_LOGF(LogVirtualization, Display, "----------------------------------------|----------|---------------|------------|-----------|"); for (const auto& Iterator : Stats) { const int64 Count = Iterator.Value.GetAccumulatedValueAnyThread(FCookStats::CallStats::EHitOrMiss::Hit, FCookStats::CallStats::EStatType::Counter); const double TotalTime = (double)Iterator.Value.GetAccumulatedValueAnyThread(FCookStats::CallStats::EHitOrMiss::Hit, FCookStats::CallStats::EStatType::Cycles) * FPlatformTime::GetSecondsPerCycle(); const double DataSizeMB = (double)Iterator.Value.GetAccumulatedValueAnyThread(FCookStats::CallStats::EHitOrMiss::Hit, FCookStats::CallStats::EStatType::Bytes) / (1024.0f * 1024.0f); const double AvgTime = Count > 0 ? (TotalTime * 1000.0) / static_cast<double>(Count) : 0.0; UE_LOGF(LogVirtualization, Display, "%-40.40ls|%10lld|%15.1lf|%12.1lf|%11.0lf|", *Iterator.Key, Count, DataSizeMB, TotalTime, AvgTime); } UE_LOGF(LogVirtualization, Display, "============================================================================================="); } };
513 Вызывает PrintStats(TEXT("Caching Data"), CacheStats)
514 Вызывает PrintStats(TEXT("Pushing Data"), PushStats)
515 Вызывает PrintStats(TEXT("Pulling Data"), PullStats)
```

<a id="sym-991077"></a>

## UE::Virtualization::Profiling::LogStats::__anoncca514090102

Source/Developer/Virtualization/Private/VirtualizationManager.cpp, строка 488 · function

```
UE::Virtualization::Profiling::LogStats::__anoncca514090102(const TCHAR* Name, const TMap<FString, FCookStats::CallStats>& Stats)
```

Лямбда AST · строки 488–511

```
487 Захват лямбды — []
489 Если (HasProfilingData(Stats))
491   Вызывает UE_LOGF(LogVirtualization, Display, "%-40ls|%10ls|%15ls|%12ls|%11ls|", Name, TEXT("TotalCount"), TEXT("TotalSize (MiB)"), TEXT("TotalTime(s)"), TEXT("AvgTime(ms)"))
492   Вызывает UE_LOGF(LogVirtualization, Display, "----------------------------------------|----------|---------------|------------|-----------|")
494   Перебор — for (const auto& Iterator : Stats)
496     Объявляет — const int64 Count = Iterator.Value.GetAccumulatedValueAnyThread(FCookStats::CallStats::EHitOrMiss::Hit, FCookStats::CallStats::EStatType::Counter);
497     Объявляет — const double TotalTime = (double)Iterator.Value.GetAccumulatedValueAnyThread(FCookStats::CallStats::EHitOrMiss::Hit, FCookStats::CallStats::EStatType::Cycles) * FPlatformTime::GetSecondsPerCycle();
498     Объявляет — const double DataSizeMB = (double)Iterator.Value.GetAccumulatedValueAnyThread(FCookStats::CallStats::EHitOrMiss::Hit, FCookStats::CallStats::EStatType::Bytes) / (1024.0f * 1024.0f);
499     Объявляет — const double AvgTime = Count > 0 ? (TotalTime * 1000.0) / static_cast<double>(Count) : 0.0;
501     Вызывает UE_LOGF(LogVirtualization, Display, "%-40.40ls|%10lld|%15.1lf|%12.1lf|%11.0lf|", *Iterator.Key, Count, DataSizeMB, TotalTime, AvgTime)
509   Вызывает UE_LOGF(LogVirtualization, Display, "=============================================================================================")
```

<a id="sym-991078"></a>

## UE::Virtualization::FVirtualizationManager::FVirtualizationManager

Source/Developer/Virtualization/Private/VirtualizationManager.cpp, строка 522 · function

```
UE::Virtualization::FVirtualizationManager::FVirtualizationManager()
```

AST · строки 522–536

```
523 Инициализирует — : bAllowPackageVirtualization(true) , CachingPolicy(ECachingPolicy::AlwaysCache) , MinPayloadLength(0) , BackendGraphName(TEXT("ContentVirtualizationBackendGraph_None")) , VirtualizationProcessTag(TEXT("#virtualized")) , FilteringMode(EPackageFilterMode::OptOut) , bFilterMapContent(true) , bAllowSubmitIfVirtualizationFailed(false) , bLazyInitConnections(false) , bUseLegacyErrorHandling(false) , bForceCachingOnPull(false) , bAllowBackendReconnection(true)
535 Пустое тело функции.
```

<a id="sym-991079"></a>

## UE::Virtualization::FVirtualizationManager::~FVirtualizationManager

Source/Developer/Virtualization/Private/VirtualizationManager.cpp, строка 538 · function

```
UE::Virtualization::FVirtualizationManager::~FVirtualizationManager()
```

AST · строки 538–562

```
540 Перебор — for (const TPair<IConsoleVariable*, FDelegateHandle>& KV : DebugValues.ConsoleDelegateHandles)
542   Объявляет — IConsoleVariable* ConsoleVariable = KV.Key;
543   Объявляет — const FDelegateHandle& Handle = KV.Value;
545   Вызывает ConsoleVariable->OnChangedDelegate().Remove(Handle)
548 Перебор — for (IConsoleObject* ConsoleObject : DebugValues.ConsoleObjects)
550   Вызывает IConsoleManager::Get().UnregisterConsoleObject(ConsoleObject)
553 Вызывает UE_LOGF(LogVirtualization, Verbose, "Destroying backends")
555 Вызывает CacheStorageBackends.Empty()
556 Вызывает PersistentStorageBackends.Empty()
557 Вызывает PullEnabledBackends.Empty()
559 Вызывает AllBackends.Empty()
561 Вызывает UE_LOGF(LogVirtualization, Verbose, "Virtualization manager destroyed")
```

<a id="sym-991080"></a>

## UE::Virtualization::FVirtualizationManager::Initialize

Source/Developer/Virtualization/Private/VirtualizationManager.cpp, строка 564 · function

```
bool UE::Virtualization::FVirtualizationManager::Initialize(const FInitParams & InitParams)
```

AST · строки 564–595

```
566 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(FVirtualizationManager::Initialize)
568 Вызывает UE_LOGF(LogVirtualization, Display, "Initializing the virtualization manager...")
575 Объявляет — FScopedSlowTask SlowTask(1.0f, LOCTEXT("VAInitialize", "Initializing virtualized asset system..."));
576 Вызывает SlowTask.EnterProgressFrame(1.0f)
578 Записывает в ProjectName значение InitParams.ProjectName
580 Вызывает ApplySettingsFromConfigFiles(InitParams.ConfigFile)
581 Вызывает ApplySettingsFromFromCmdline()
582 Вызывает ApplySettingsFromCVar()
584 Вызывает ApplyDebugSettingsFromFromCmdline()
588 Вызывает RegisterConsoleCommands()
590 Вызывает MountBackends(InitParams.ConfigFile)
592 Вызывает UE_LOGF(LogVirtualization, Display, "Virtualization manager initialization completed")
594 Возвращает true
```

<a id="sym-991081"></a>

## UE::Virtualization::FVirtualizationManager::IsEnabled

Source/Developer/Virtualization/Private/VirtualizationManager.cpp, строка 597 · function

```
bool UE::Virtualization::FVirtualizationManager::IsEnabled() const
```

AST · строки 597–600

```
599 Возвращает !AllBackends.IsEmpty()
```

<a id="sym-991082"></a>

## UE::Virtualization::FVirtualizationManager::IsPushingEnabled

Source/Developer/Virtualization/Private/VirtualizationManager.cpp, строка 602 · function

```
bool UE::Virtualization::FVirtualizationManager::IsPushingEnabled(EStorageType StorageType) const
```

AST · строки 602–621

```
604 Если (!bAllowPackageVirtualization)
606   Возвращает false
609 Выбор ветви — switch (StorageType)
611   Ветка EStorageType::Cache
612     Возвращает !CacheStorageBackends.IsEmpty() && EnumHasAllFlags(CachingPolicy, ECachingPolicy::CacheOnPush)
614   Ветка EStorageType::Persistent
615     Возвращает !PersistentStorageBackends.IsEmpty()
617   Ветка default
618     Вызывает checkNoEntry()
619     Возвращает false
```

<a id="sym-991083"></a>

## UE::Virtualization::FVirtualizationManager::FilterPayload

Source/Developer/Virtualization/Private/VirtualizationManager.cpp, строка 623 · function

```
EPayloadFilterReason UE::Virtualization::FVirtualizationManager::FilterPayload(const UObject * Owner) const
```

AST · строки 623–651

```
625 Объявляет — UE::Virtualization::EPayloadFilterReason PayloadFilter = UE::Virtualization::EPayloadFilterReason::None;
626 Если (!ShouldVirtualizeAsset(Owner))
628   Обновляет PayloadFilter операцией |= с UE::Virtualization::EPayloadFilterReason::Asset
633 Если (bFilterMapContent)
635   Если (const UObject* Outer = Owner->GetOutermostObject())
637     Если (const UClass* OuterClass = Outer->GetClass())
639       Объявляет — const FName OuterClassName = OuterClass->GetFName();
640       Если (OuterClassName == FName("Level") || OuterClassName == FName("World") || OuterClassName == FName("MapBuildDataRegistry"))
644         Обновляет PayloadFilter операцией |= с UE::Virtualization::EPayloadFilterReason::MapContent
650 Возвращает PayloadFilter
```

<a id="sym-991084"></a>

## UE::Virtualization::FVirtualizationManager::AllowSubmitIfVirtualizationFailed

Source/Developer/Virtualization/Private/VirtualizationManager.cpp, строка 653 · function

```
bool UE::Virtualization::FVirtualizationManager::AllowSubmitIfVirtualizationFailed() const
```

AST · строки 653–656

```
655 Возвращает bAllowSubmitIfVirtualizationFailed
```

<a id="sym-991085"></a>

## UE::Virtualization::FVirtualizationManager::PushData

Source/Developer/Virtualization/Private/VirtualizationManager.cpp, строка 658 · function

```
bool UE::Virtualization::FVirtualizationManager::PushData(TArrayView<FPushRequest> Requests,EStorageType StorageType)
```

AST с фрагментами · строки 658–792

```
660 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(FVirtualizationManager::PushData)
663 Если (Requests.IsEmpty())
665   Возвращает true
669 Если (!IsEnabled() || !bAllowPackageVirtualization)
671   Вызывает SetPushRequestsResult(Requests, FPushResult::GetAsProcessDisabled())
672   Возвращает false
675 Объявляет — FBackendArray& Backends = StorageType == EStorageType::Cache ? CacheStorageBackends : PersistentStorageBackends;
677 Если (Backends.IsEmpty())
679   Вызывает SetPushRequestsResult(Requests, FPushResult::GetAsNoBackend())
680   Возвращает false
683 Объявляет — TArray<FPushRequest> ValidatedRequests;
684 Вызывает ValidatedRequests.Reserve(Requests.Num())
686 Объявляет — TArray<int32> OriginalToValidatedRequest;
687 Вызывает OriginalToValidatedRequest.SetNum(Requests.Num())
690 Цикл — for (int32 Index = 0; Index < Requests.Num(); ++Index)
692   Записывает в OriginalToValidatedRequest[Index] значение INDEX_NONE
694   Объявляет — FPushRequest& Request = Requests[Index];
695   Если (Request.GetIdentifier().IsZero() || Request.GetPayloadSize() == 0)
697     Вызывает Request.SetResult(FPushResult::GetAsInvalid())
698     Переходит к следующей итерации — continue;
701   Если ((int64)Request.GetPayloadSize() < MinPayloadLength)
703     Вызывает UE_LOG( LogVirtualization, Verbose, TEXT("Pushing payload (id: %s) with context ('%s') was prevented as it is smaller (%" UINT64_FMT ") than the MinPayloadLength (%" INT64_FMT ")"), *LexToString(Request.GetIdentifier()), *Request.GetContext(), Request.GetPayloadSize(), MinPayloadLength)
709     Вызывает Request.SetResult(FPushResult::GetAsFiltered(EPayloadFilterReason::MinSize))
710     Переходит к следующей итерации — continue;
713   Если (!ShouldVirtualize(Request.GetContext()))
715     Вызывает UE_LOGF( LogVirtualization, Verbose, "Pushing payload (id: %ls) with context ('%ls') was prevented by filtering", *LexToString(Request.GetIdentifier()), *Request.GetContext())
719     Вызывает Request.SetResult(FPushResult::GetAsFiltered(EPayloadFilterReason::Path))
720     Переходит к следующей итерации — continue;
723   Записывает в OriginalToValidatedRequest[Index] значение ValidatedRequests.Num()
724   Вызывает ValidatedRequests.Add(Request)
728 Если (ValidatedRequests.IsEmpty())
730   Возвращает true
733 Объявляет — FConditionalScopeLock _(&DebugValues.ForceSingleThreadedCS, DebugValues.bSingleThreaded);
739 Объявляет — int32 ErrorCount = 0;
740 Объявляет — bool bWasPayloadPushed = false;
742 Перебор — for (IVirtualizationBackend* Backend : Backends)
744   Если (Backend->TryConnect(bAllowBackendReconnection) != IVirtualizationBackend::EConnectionStatus::Connected)
746     Вызывает UE_LOGF(LogVirtualization, Verbose, "Cannot push to backend  '%ls' as it was unable to connect", *Backend->GetDebugName())
747     Переходит к следующей итерации — continue;
750   Объявляет — const bool bResult = TryPushDataToBackend(*Backend, ValidatedRequests);
752   Вызывает UE_CLOGF(bResult == true, LogVirtualization, Verbose, "[%ls] Pushed '%d' payload(s)", *Backend->GetDebugName(), ValidatedRequests.Num())
753   Вызывает UE_CLOGF(bResult == false, LogVirtualization, Error, "[%ls] Failed to push '%d' payload(s)", *Backend->GetDebugName(), ValidatedRequests.Num())
755   Если (!bResult)
757     Операция — ErrorCount++
761   Если (DebugValues.bValidateAfterPush && bResult == true && Backend->IsOperationSupported(IVirtualizationBackend::EOperations::Pull))
763     Перебор — for (FPushRequest& PushRequest : ValidatedRequests)
765       Объявляет — FText Errors;
766       Объявляет — FPullRequest PullRequest(PushRequest.GetIdentifier());
767       Вызывает PullDataFromBackend(*Backend, MakeArrayView(&PullRequest, 1), Errors)
769       Вызывает checkf(PushRequest.GetIdentifier() == PullRequest.GetPayload().GetRawHash(), TEXT("[%s] Failed to pull payload '%s' after it was pushed to backend"), *Backend->GetDebugName(), *LexToString(PushRequest.GetIdentifier()))
777 Вызывает UE_CLOGF(ErrorCount == Backends.Num(), LogVirtualization, Error, "Failed to push '%d' payload(s) to any backend", ValidatedRequests.Num())
780 Цикл — for (int32 Index = 0; Index < Requests.Num(); ++Index)
782   Объявляет — const int32 MappingIndex = OriginalToValidatedRequest[Index];
783   Если (MappingIndex != INDEX_NONE)
785     Вызывает Requests[Index].SetResult(ValidatedRequests[MappingIndex].GetResult())
791 Возвращает StorageType == EStorageType::Cache ? ErrorCount < Backends.Num() : ErrorCount == 0
```

<a id="sym-991086"></a>

## UE::Virtualization::FVirtualizationManager::PullData

Source/Developer/Virtualization/Private/VirtualizationManager.cpp, строка 794 · function

```
bool UE::Virtualization::FVirtualizationManager::PullData(TArrayView<FPullRequest> Requests)
```

AST · строки 794–842

```
796 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(FVirtualizationManager::PullData)
798 Если (PullEnabledBackends.IsEmpty())
801   Вызывает UE_LOGF(LogVirtualization, Error, "Failed to pull payload(s) as there are no backends mounted!'")
802   Возвращает false
805 Объявляет — FConditionalScopeLock _(&DebugValues.ForceSingleThreadedCS, DebugValues.bSingleThreaded);
807 Вызывает BroadcastEvent(Requests, IVirtualizationSystem::PullBegunNotification)
809 Вызывает PullDataFromAllBackends(Requests)
811 Вызывает BroadcastEvent(Requests, IVirtualizationSystem::PullEndedNotification)
813 Объявляет — bool bSuccess = true;
814 Перебор — for (const FPullRequest& Request : Requests)
817   Если (!Request.IsSuccess() && !Request.GetIdentifier().IsZero())
819     Вызывает GetNotificationEvent().Broadcast(IVirtualizationSystem::PullFailedNotification, Request.GetIdentifier())
825     Вызывает UE_LOGF(LogVirtualization, Error, "Payload '%ls' failed to be pulled from any backend", *LexToString(Request.GetIdentifier()))
827     Записывает в bSuccess значение false
830   Если (Request.IsSuccess())
832     Вызывает checkf(Request.GetIdentifier() == Request.GetPayload().GetRawHash(), TEXT("Invalid payload for '%s'"), *LexToString(Request.GetIdentifier()))
836 Если (bSuccess)
838   Записывает в UnattendedFailureMsgCount значение 0
841 Возвращает bSuccess
```

<a id="sym-991087"></a>

## UE::Virtualization::FVirtualizationManager::QueryPayloadStatuses

Source/Developer/Virtualization/Private/VirtualizationManager.cpp, строка 844 · function

```
EQueryResult UE::Virtualization::FVirtualizationManager::QueryPayloadStatuses(TArrayView<const FIoHash> Ids,EStorageType StorageType,TArray<EPayloadStatus> & OutStatuses)
```

AST · строки 844–917

```
846 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(FVirtualizationManager::DoPayloadsExist)
848 Вызывает OutStatuses.SetNum(Ids.Num())
850 Если (Ids.IsEmpty())
852   Возвращает EQueryResult::Success
855 Цикл — for (int32 Index = 0; Index < Ids.Num(); ++Index)
857   Записывает в OutStatuses[Index] значение Ids[Index].IsZero() ? EPayloadStatus::Invalid : EPayloadStatus::NotFound
860 Объявляет — FBackendArray& Backends = StorageType == EStorageType::Cache ? CacheStorageBackends : PersistentStorageBackends;
862 Объявляет — TArray<int8> HitCount;
863 Объявляет — TArray<bool> Results;
865 Вызывает HitCount.SetNum(Ids.Num())
866 Вызывает Results.SetNum(Ids.Num())
869 Объявляет — FConditionalScopeLock _(&DebugValues.ForceSingleThreadedCS, DebugValues.bSingleThreaded);
871 Перебор — for (IVirtualizationBackend* Backend : Backends)
873   Если (Backend->TryConnect(bAllowBackendReconnection) != IVirtualizationBackend::EConnectionStatus::Connected)
875     Вызывает UE_LOGF(LogVirtualization, Verbose, "Cannot query backend  '%ls' as it was unable to connect", *Backend->GetDebugName())
876     Переходит к следующей итерации — continue;
879   Если (!Backend->DoPayloadsExist(Ids, Results))
882     Вызывает OutStatuses.Reset()
883     Возвращает EQueryResult::Failure_Unknown
886   Цикл — for (int32 Index = 0; Index < Ids.Num(); ++Index)
888     Если (!Ids[Index].IsZero() && Results[Index])
890       Операция — HitCount[Index]++
897 Цикл — for (int32 Index = 0; Index < Ids.Num(); ++Index)
899   Если (!Ids[Index].IsZero())
901     Если (HitCount[Index] == 0)
903       Записывает в OutStatuses[Index] значение EPayloadStatus::NotFound
905     Иначе
905       Если (HitCount[Index] == Backends.Num())
907         Записывает в OutStatuses[Index] значение EPayloadStatus::FoundAll
909       Иначе
911         Записывает в OutStatuses[Index] значение EPayloadStatus::FoundPartial
916 Возвращает EQueryResult::Success
```

<a id="sym-991088"></a>

## UE::Virtualization::FVirtualizationManager::TryVirtualizePackages

Source/Developer/Virtualization/Private/VirtualizationManager.cpp, строка 919 · function

```
FVirtualizationResult UE::Virtualization::FVirtualizationManager::TryVirtualizePackages(TConstArrayView<FString> PackagePaths,EVirtualizationOptions Options)
```

AST · строки 919–935

```
921 Объявляет — FVirtualizationResult Result;
923 Если (IsEnabled() && IsPushingEnabled(EStorageType::Persistent))
925   Объявляет — const TArray<FString> SanitizedPaths = SanitizeFilePaths(PackagePaths);
926   Вызывает UE::Virtualization::VirtualizePackages(SanitizedPaths, Options, Result)
928   Если (Result.WasSuccessful() && !VirtualizationProcessTag.IsEmpty())
930     Вызывает Result.DescriptionTags.Add(FText::FromString(VirtualizationProcessTag))
934 Возвращает Result
```

<a id="sym-991089"></a>

## UE::Virtualization::FVirtualizationManager::TryRehydratePackages

Source/Developer/Virtualization/Private/VirtualizationManager.cpp, строка 937 · function

```
FRehydrationResult UE::Virtualization::FVirtualizationManager::TryRehydratePackages(TConstArrayView<FString> PackagePaths,ERehydrationOptions Options)
```

AST · строки 937–945

```
939 Объявляет — FRehydrationResult Result;
941 Объявляет — const TArray<FString> SanitizedPaths = SanitizeFilePaths(PackagePaths);
942 Вызывает UE::Virtualization::RehydratePackages(SanitizedPaths, Options, Result)
944 Возвращает Result
```

<a id="sym-991090"></a>

## UE::Virtualization::FVirtualizationManager::TryRehydratePackages

Source/Developer/Virtualization/Private/VirtualizationManager.cpp, строка 947 · function

```
ERehydrationResult UE::Virtualization::FVirtualizationManager::TryRehydratePackages(TConstArrayView<FString> PackagePaths,uint64 PaddingAlignment,TArray<FText> & OutErrors,TArray<FSharedBuffer> & OutPackages,TArray<FRehydrationInfo> * OutInfo)
```

AST · строки 947–954

```
949 Вызывает OutErrors.Reset()
951 Вызывает UE::Virtualization::RehydratePackages(PackagePaths, PaddingAlignment, OutErrors, OutPackages, OutInfo)
953 Возвращает OutErrors.IsEmpty() ? ERehydrationResult::Success : ERehydrationResult::Failed
```

<a id="sym-991091"></a>

## UE::Virtualization::FVirtualizationManager::DumpStats

Source/Developer/Virtualization/Private/VirtualizationManager.cpp, строка 956 · function

```
void UE::Virtualization::FVirtualizationManager::DumpStats() const
```

AST · строки 956–961

```
958 Ветка препроцессора — #if ENABLE_COOK_STATS
959   Вызывает Profiling::LogStats()
```

<a id="sym-991092"></a>

## UE::Virtualization::FVirtualizationManager::GetSystemStatistics

Source/Developer/Virtualization/Private/VirtualizationManager.cpp, строка 963 · function

```
FPayloadActivityInfo UE::Virtualization::FVirtualizationManager::GetSystemStatistics() const
```

AST · строки 963–991

```
965 Объявляет — FPayloadActivityInfo Info;
967 Ветка препроцессора — #if ENABLE_COOK_STATS
968   Перебор — for (const auto& Iterator : Profiling::CacheStats)
970     Обновляет Info.Cache.PayloadCount операцией += с Iterator.Value.GetAccumulatedValueAnyThread(FCookStats::CallStats::EHitOrMiss::Hit, FCookStats::CallStats::EStatType::Counter)
971     Обновляет Info.Cache.TotalBytes операцией += с Iterator.Value.GetAccumulatedValueAnyThread(FCookStats::CallStats::EHitOrMiss::Hit, FCookStats::CallStats::EStatType::Bytes)
972     Обновляет Info.Cache.CyclesSpent операцией += с Iterator.Value.GetAccumulatedValueAnyThread(FCookStats::CallStats::EHitOrMiss::Hit, FCookStats::CallStats::EStatType::Cycles)
975   Перебор — for (const auto& Iterator : Profiling::PushStats)
977     Обновляет Info.Push.PayloadCount операцией += с Iterator.Value.GetAccumulatedValueAnyThread(FCookStats::CallStats::EHitOrMiss::Hit, FCookStats::CallStats::EStatType::Counter)
978     Обновляет Info.Push.TotalBytes операцией += с Iterator.Value.GetAccumulatedValueAnyThread(FCookStats::CallStats::EHitOrMiss::Hit, FCookStats::CallStats::EStatType::Bytes)
979     Обновляет Info.Push.CyclesSpent операцией += с Iterator.Value.GetAccumulatedValueAnyThread(FCookStats::CallStats::EHitOrMiss::Hit, FCookStats::CallStats::EStatType::Cycles)
982   Перебор — for (const auto& Iterator : Profiling::PullStats)
984     Обновляет Info.Pull.PayloadCount операцией += с Iterator.Value.GetAccumulatedValueAnyThread(FCookStats::CallStats::EHitOrMiss::Hit, FCookStats::CallStats::EStatType::Counter)
985     Обновляет Info.Pull.TotalBytes операцией += с Iterator.Value.GetAccumulatedValueAnyThread(FCookStats::CallStats::EHitOrMiss::Hit, FCookStats::CallStats::EStatType::Bytes)
986     Обновляет Info.Pull.CyclesSpent операцией += с Iterator.Value.GetAccumulatedValueAnyThread(FCookStats::CallStats::EHitOrMiss::Hit, FCookStats::CallStats::EStatType::Cycles)
990 Возвращает Info
```

<a id="sym-991093"></a>

## UE::Virtualization::FVirtualizationManager::GetBackendStatistics

Source/Developer/Virtualization/Private/VirtualizationManager.cpp, строка 993 · function

```
TArray<FBackendStats> UE::Virtualization::FVirtualizationManager::GetBackendStatistics() const
```

AST · строки 993–1032

```
995 Объявляет — TArray<FBackendStats> Stats;
997 Ветка препроцессора — #if ENABLE_COOK_STATS
999   Вызывает Stats.Reserve(AllBackends.Num())
1001   Перебор — for (const TUniquePtr<IVirtualizationBackend>& Backend : AllBackends)
1003     Объявляет — FBackendStats& BackendStats = Stats.AddDefaulted_GetRef();
1005     Записывает в BackendStats.DebugName значение Backend->GetDebugName()
1006     Записывает в BackendStats.ConfigName значение Backend->GetConfigName()
1007     Записывает в BackendStats.Type значение PersistentStorageBackends.Contains(Backend.Get()) ? EStorageType::Persistent : EStorageType::Cache
1009     Объявляет — FPayloadActivityInfo& Info = BackendStats.PayloadActivity;
1011     Объявляет — const FCookStats::CallStats& CacheStats = Profiling::GetCacheStats(*Backend);
1013     Записывает в Info.Cache.PayloadCount значение CacheStats.GetAccumulatedValueAnyThread(FCookStats::CallStats::EHitOrMiss::Hit, FCookStats::CallStats::EStatType::Counter)
1014     Записывает в Info.Cache.TotalBytes значение CacheStats.GetAccumulatedValueAnyThread(FCookStats::CallStats::EHitOrMiss::Hit, FCookStats::CallStats::EStatType::Bytes)
1015     Записывает в Info.Cache.CyclesSpent значение CacheStats.GetAccumulatedValueAnyThread(FCookStats::CallStats::EHitOrMiss::Hit, FCookStats::CallStats::EStatType::Cycles)
1017     Объявляет — const FCookStats::CallStats& PushStats = Profiling::GetPushStats(*Backend);
1019     Записывает в Info.Push.PayloadCount значение PushStats.GetAccumulatedValueAnyThread(FCookStats::CallStats::EHitOrMiss::Hit, FCookStats::CallStats::EStatType::Counter)
1020     Записывает в Info.Push.TotalBytes значение PushStats.GetAccumulatedValueAnyThread(FCookStats::CallStats::EHitOrMiss::Hit, FCookStats::CallStats::EStatType::Bytes)
1021     Записывает в Info.Push.CyclesSpent значение PushStats.GetAccumulatedValueAnyThread(FCookStats::CallStats::EHitOrMiss::Hit, FCookStats::CallStats::EStatType::Cycles)
1023     Объявляет — const FCookStats::CallStats& PullStats = Profiling::GetPullStats(*Backend);
1025     Записывает в Info.Pull.PayloadCount значение PullStats.GetAccumulatedValueAnyThread(FCookStats::CallStats::EHitOrMiss::Hit, FCookStats::CallStats::EStatType::Counter)
1026     Записывает в Info.Pull.TotalBytes значение PullStats.GetAccumulatedValueAnyThread(FCookStats::CallStats::EHitOrMiss::Hit, FCookStats::CallStats::EStatType::Bytes)
1027     Записывает в Info.Pull.CyclesSpent значение PullStats.GetAccumulatedValueAnyThread(FCookStats::CallStats::EHitOrMiss::Hit, FCookStats::CallStats::EStatType::Cycles)
1031 Возвращает Stats
```

<a id="sym-991094"></a>

## UE::Virtualization::FVirtualizationManager::ApplySettingsFromConfigFiles

Source/Developer/Virtualization/Private/VirtualizationManager.cpp, строка 1034 · function

```
void UE::Virtualization::FVirtualizationManager::ApplySettingsFromConfigFiles(const FConfigFile & ConfigFile)
```

AST с фрагментами · строки 1034–1268

```
1036 Вызывает UE_LOGF(LogVirtualization, Display, "Loading virtualization manager settings from config files...")
1038 Объявляет — const TCHAR* LegacyConfigSection = TEXT("Core.ContentVirtualization");
1039 Объявляет — const TCHAR* ConfigSection = TEXT("Core.VirtualizationModule");
1046 Если (!ConfigFile.GetString(LegacyConfigSection, TEXT("BackendGraph"), BackendGraphName))
1048   Вызывает ConfigFile.GetString(ConfigSection, TEXT("BackendGraph"), BackendGraphName)
1051 Вызывает UE_LOGF(LogVirtualization, Display, "\tBackendGraphName : %ls", *BackendGraphName)
1058 Если (ConfigFile.GetBool(LegacyConfigSection, TEXT("EnablePushToBackend"), bAllowPackageVirtualization))
1060   Вызывает UE_LOGF(LogVirtualization, Warning, "\tFound legacy ini file setting [Core.ContentVirtualization].EnablePushToBackend, rename to [Core.VirtualizationModule].EnablePayloadVirtualization")
1062 Иначе
1062   Если (ConfigFile.GetBool(ConfigSection, TEXT("EnablePushToBackend"), bAllowPackageVirtualization))
1064     Вызывает UE_LOGF(LogVirtualization, Warning, "\tFound legacy ini file setting [Core.VirtualizationModule].EnablePushToBackend, rename to [Core.VirtualizationModule].EnablePayloadVirtualization")
1066   Иначе
1068     Вызывает ConfigFile.GetBool(ConfigSection, TEXT("EnablePayloadVirtualization"), bAllowPackageVirtualization)
1071 Вызывает UE_LOGF(LogVirtualization, Display, "\tEnablePayloadVirtualization : %ls", bAllowPackageVirtualization ? TEXT("true") : TEXT("false"))
1075 Объявляет — bool bCacheOnPull = true;
1076 Если (ConfigFile.GetBool(LegacyConfigSection, TEXT("EnableCacheAfterPull"), bCacheOnPull) || ConfigFile.GetBool(ConfigSection, TEXT("EnableCacheAfterPull"), bCacheOnPull))
1079   Вызывает UE_LOGF(LogVirtualization, Warning, "\tEnableCacheAfterPull is deprecated, replace with 'EnableCacheOnPull=True|False'")
1081 Иначе
1083   Вызывает ConfigFile.GetBool(ConfigSection, TEXT("EnableCacheOnPull"), bCacheOnPull)
1086 Если (!bCacheOnPull)
1088   Вызывает EnumRemoveFlags(CachingPolicy, ECachingPolicy::CacheOnPull)
1091 Вызывает UE_LOGF(LogVirtualization, Display, "\tEnableCacheOnPull : %ls", EnumHasAllFlags(CachingPolicy, ECachingPolicy::CacheOnPull) ? TEXT("true") : TEXT("false"))
1095 Объявляет — bool bCacheOnPush = true;
1096 Вызывает ConfigFile.GetBool(ConfigSection, TEXT("EnableCacheOnPush"), bCacheOnPush)
1098 Если (!bCacheOnPush)
1100   Вызывает EnumRemoveFlags(CachingPolicy, ECachingPolicy::CacheOnPush)
1103 Вызывает UE_LOGF(LogVirtualization, Display, "\tEnableCacheOnPush : %ls", EnumHasAllFlags(CachingPolicy, ECachingPolicy::CacheOnPush) ? TEXT("true") : TEXT("false"))
1107 Если (!ConfigFile.GetInt64(LegacyConfigSection, TEXT("MinPayloadLength"), MinPayloadLength))
1109   Вызывает ConfigFile.GetInt64(ConfigSection, TEXT("MinPayloadLength"), MinPayloadLength)
1112 Вызывает UE_LOG(LogVirtualization, Display, TEXT("\tMinPayloadLength : %" INT64_FMT), MinPayloadLength)
1116 Вызывает ConfigFile.GetString(ConfigSection, TEXT("VirtualizationProcessTag"), VirtualizationProcessTag)
1117 Вызывает UE_LOGF(LogVirtualization, Display, "\tVirtualizationProcessTag : %ls", *VirtualizationProcessTag)
1121 Объявляет — FString FilterModeString;
1122 Если (ConfigFile.GetString(LegacyConfigSection, TEXT("FilterMode"), FilterModeString) || ConfigFile.GetString(ConfigSection, TEXT("FilterMode"), FilterModeString))
1125   Если (!LexTryParseString(FilteringMode, FilterModeString))
1127     Вызывает UE_LOGF(LogVirtualization, Error, "[Core.VirtualizationModule].FilterMode was an invalid value! Allowed: 'OptIn'|'OptOut' Found '%ls'", *FilterModeString)
1131 Вызывает UE_LOGF(LogVirtualization, Display, "\tFilterMode : %ls", LexToString(FilteringMode))
1135 Вызывает ConfigFile.GetBool(ConfigSection, TEXT("FilterMapContent"), bFilterMapContent)
1136 Вызывает UE_LOGF(LogVirtualization, Display, "\tFilterMapContent : %ls", bFilterMapContent ? TEXT("true") : TEXT("false"))
1140 Объявляет — TArray<FString> DisabledAssetTypesFromIni;
1141 Если (ConfigFile.GetArray(LegacyConfigSection, TEXT("DisabledAsset"), DisabledAssetTypesFromIni) > 0 || ConfigFile.GetArray(ConfigSection, TEXT("DisabledAsset"), DisabledAssetTypesFromIni) > 0)
1144   Вызывает UE_LOGF(LogVirtualization, Display, "\tVirtualization is disabled for payloads of the following assets:")
1145   Вызывает DisabledAssetTypes.Reserve(DisabledAssetTypesFromIni.Num())
1146   Перебор — for(const FString& AssetType : DisabledAssetTypesFromIni)
1148     Вызывает UE_LOGF(LogVirtualization, Display, "\t\t%ls", *AssetType)
1149     Вызывает DisabledAssetTypes.Add(FName(AssetType))
1154 Вызывает ConfigFile.GetBool(ConfigSection, TEXT("AllowSubmitIfVirtualizationFailed"), bAllowSubmitIfVirtualizationFailed)
1155 Вызывает UE_LOGF(LogVirtualization, Display, "\tAllowSubmitIfVirtualizationFailed : %ls", bAllowSubmitIfVirtualizationFailed ? TEXT("true") : TEXT("false"))
1158 Ветка препроцессора — #if UE_VIRTUALIZATION_CONNECTION_LAZY_INIT == 0
1159   Вызывает ConfigFile.GetBool(ConfigSection, TEXT("LazyInitConnections"), bLazyInitConnections)
1161   Если (bLazyInitConnections)
1164     Объявляет — bool bDisableLazyInitIfInteractive = false;
1165     Вызывает ConfigFile.GetBool(ConfigSection, TEXT("DisableLazyInitIfInteractive"), bDisableLazyInitIfInteractive)
1167     Объявляет — const bool bIsUsingSlate = UE_VA_WITH_SLATE != 0;
1168     Объявляет — const bool bIsUnattended = FApp::IsUnattended();
1169     Объявляет — const bool bIsRunningCommandlet = IsRunningCommandlet();
1171     Объявляет — const bool bIsInteractive = bIsUsingSlate && !bIsUnattended && !bIsRunningCommandlet;
1173     Если (bDisableLazyInitIfInteractive && bIsInteractive)
1175       Записывает в bLazyInitConnections значение false
1179   Вызывает UE_LOGF(LogVirtualization, Display, "\tLazyInitConnections : %ls", bLazyInitConnections ? TEXT("true") : TEXT("false"))
1180   Ветка препроцессора — #else
1181     Записывает в bLazyInitConnections значение true
1182     Вызывает UE_LOGF(LogVirtualization, Display, "\tLazyInitConnections : true (set by code)")
1186 Вызывает ConfigFile.GetBool(ConfigSection, TEXT("UseLegacyErrorHandling"), bUseLegacyErrorHandling)
1187 Вызывает UE_LOGF(LogVirtualization, Display, "\tUseLegacyErrorHandling : %ls", bUseLegacyErrorHandling ? TEXT("true") : TEXT("false"))
1191 Вызывает ConfigFile.GetString(ConfigSection, TEXT("PullErrorAdditionalMsg"), PullErrorAdditionalMsg)
1196 Вызывает ConfigFile.GetString(ConfigSection, TEXT("ConnectionHelpUrl"), ConnectionHelpUrl)
1201 Вызывает ConfigFile.GetBool(ConfigSection, TEXT("ForceCachingOnPull"), bForceCachingOnPull)
1202 Вызывает UE_LOGF(LogVirtualization, Display, "\tForceCachingOnPull : %ls", bForceCachingOnPull ? TEXT("true") : TEXT("false"))
1206 Вызывает ConfigFile.GetBool(ConfigSection, TEXT("AllowBackendReconnection"), bAllowBackendReconnection)
1207 Вызывает UE_LOGF(LogVirtualization, Display, "\tAllowBackendReconnection : %ls", bAllowBackendReconnection ? TEXT("true") : TEXT("false"))
1211 Вызывает ConfigFile.GetInt(ConfigSection, TEXT("UnattendedRetryTimer"), UnattendedRetryTimer)
1212 Вызывает ConfigFile.GetInt(ConfigSection, TEXT("UnattendedRetryCount"), UnattendedRetryCount)
1214 Если (ShouldRetryWhenUnattended())
1216   Вызывает UE_LOGF(LogVirtualization, Display, "\tUnattendedRetryTimer : %d retries every %d(s)", UnattendedRetryCount, UnattendedRetryTimer)
1218 Иначе
1220   Вызывает UE_LOGF(LogVirtualization, Display, "\tUnattendedRetries : disabled")
1226 Объявляет — bool bDummyValue = true;
1227 Если (ConfigFile.GetBool(LegacyConfigSection, TEXT("FilterEngineContent"), bDummyValue) || ConfigFile.GetBool(ConfigSection, TEXT("FilterEngineContent"), bDummyValue))
1230   Вызывает UE_LOGF(LogVirtualization, Error, "\tFilterEngineContent is now deprecated (engine content is never virtualized) please update before compatibility is removed in UE 5.9")
1233 Если (ConfigFile.GetBool(LegacyConfigSection, TEXT("FilterEnginePluginContent"), bDummyValue) || ConfigFile.GetBool(ConfigSection, TEXT("FilterEnginePluginContent"), bDummyValue))
1236   Вызывает UE_LOGF(LogVirtualization, Error, "\tFilterEnginePluginContent is now deprecated (engine content is never virtualized) please update before compatibility is removed in UE 5.9")
1243 Объявляет — static const TArray<FString> AllowedEntries = { TEXT("SystemName") , TEXT("LazyInit"), TEXT("InitPreSlate") };
1245 Объявляет — TArray<FString> LegacyEntries;
1246 Если (const FConfigSection* LegacySection = ConfigFile.FindSection(LegacyConfigSection))
1248   Перебор — for (const TPair<FName, FConfigValue>& It : *LegacySection)
1250     Объявляет — FString Name = It.Key.ToString();
1252     Если (!AllowedEntries.Contains(Name))
1254       Вызывает LegacyEntries.Add(MoveTemp(Name))
1259 Если (!LegacyEntries.IsEmpty())
1261   Вызывает UE_LOGF(LogVirtualization, Error, "\tFound %d legacy ini file settings under [Core.ContentVirtualization] that should be moved to [Core.VirtualizationModule], please update before compatibility is removed in UE 5.9", LegacyEntries.Num())
1262   Перебор — for (const FString& LegacyEntry : LegacyEntries)
1264     Вызывает UE_LOGF(LogVirtualization, Error, "\t\t%ls", *LegacyEntry)
```

<a id="sym-991095"></a>

## UE::Virtualization::FVirtualizationManager::ApplySettingsFromFromCmdline

Source/Developer/Virtualization/Private/VirtualizationManager.cpp, строка 1270 · function

```
void UE::Virtualization::FVirtualizationManager::ApplySettingsFromFromCmdline()
```

AST · строки 1270–1283

```
1272 Если (!bLazyInitConnections && IsCmdLineParamSet(TEXT("VALazyInitConnections"), TEXT("VA-LazyInitConnections")))
1274   Записывает в bLazyInitConnections значение true
1275   Вызывает UE_LOGF(LogVirtualization, Display, "Cmdline has set the virtualization system backends to lazy init their connections")
1278 Если (bAllowPackageVirtualization && IsCmdLineParamSet(TEXT("VASkipPkgVirtualization"), TEXT("VA-SkipPkgVirtualization")))
1280   Записывает в bAllowPackageVirtualization значение false
1281   Вызывает UE_LOGF(LogVirtualization, Warning, "The virtualization process has been disabled via the command line")
```

<a id="sym-991096"></a>

## UE::Virtualization::FVirtualizationManager::ApplySettingsFromCVar

Source/Developer/Virtualization/Private/VirtualizationManager.cpp, строка 1285 · function

```
void UE::Virtualization::FVirtualizationManager::ApplySettingsFromCVar()
```

AST · строки 1285–1292

```
1287 Если (!bLazyInitConnections && CVarLazyInitConnections.GetValueOnAnyThread())
1289   Записывает в bLazyInitConnections значение true
1290   Вызывает UE_LOGF(LogVirtualization, Display, "CVar has set the virtualization system backends to lazy init their connections")
```

<a id="sym-991097"></a>

## UE::Virtualization::FVirtualizationManager::ApplyDebugSettingsFromFromCmdline

Source/Developer/Virtualization/Private/VirtualizationManager.cpp, строка 1294 · function

```
void UE::Virtualization::FVirtualizationManager::ApplyDebugSettingsFromFromCmdline()
```

AST · строки 1294–1334

```
1296 Если (IsCmdLineParamSet(TEXT("VASingleThreaded"), TEXT("VA-SingleThreaded")))
1298   Записывает в DebugValues.bSingleThreaded значение true
1299   Вызывает UE_LOGF(LogVirtualization, Warning, "Cmdline has set the virtualization system to run single threaded")
1302 Если (IsCmdLineParamSet(TEXT("VAValidatePushes"), TEXT("VA-ValidatePushes")))
1304   Записывает в DebugValues.bValidateAfterPush значение true
1305   Вызывает UE_LOGF(LogVirtualization, Warning, "Cmdline has set the virtualization system to pull each payload after pushing to either local or persistent storage")
1308 Объявляет — FString CmdlineGraphName;
1309 Если (IsCmdLineValueSet(TEXT("-VABackendGraph="), TEXT("-VA-BackendGraph="), CmdlineGraphName))
1311   Вызывает UE_LOGF(LogVirtualization, Display, "Backend graph overridden from the cmdline: '%ls'", *CmdlineGraphName)
1312   Записывает в BackendGraphName значение CmdlineGraphName
1315 Объявляет — FString MissOptions;
1316 Если (IsCmdLineValueSet(TEXT("-VAMissBackends="), TEXT("-VA-MissBackends="), MissOptions))
1318   Вызывает MissOptions.ParseIntoArray(DebugValues.MissBackends, TEXT("+"), true)
1320   Вызывает UE_LOGF(LogVirtualization, Warning, "Cmdline has disabled payload pulling for the following backends:")
1321   Перебор — for (const FString& Backend : DebugValues.MissBackends)
1323     Вызывает UE_LOGF(LogVirtualization, Warning, "\t%ls", *Backend)
1327 Записывает в DebugValues.MissChance значение 0.0f
1328 Если (IsCmdLineValueSet(TEXT("-VAMissChance="), TEXT("-VA-MissChance="), DebugValues.MissChance))
1330   Записывает в DebugValues.MissChance значение FMath::Clamp(DebugValues.MissChance, 0.0f, 100.0f)
1332   Вызывает UE_LOGF(LogVirtualization, Warning, "Cmdline has set a %.1f%% chance of a payload pull failing", DebugValues.MissChance)
```

<a id="sym-991098"></a>

## UE::Virtualization::FVirtualizationManager::RegisterConsoleCommands

Source/Developer/Virtualization/Private/VirtualizationManager.cpp, строка 1336 · function

```
void UE::Virtualization::FVirtualizationManager::RegisterConsoleCommands()
```

AST · строки 1336–1433

```
1339 Ветка препроцессора — #if UE_USE_GLOBAL_CVAR
1340   Объявляет — IConsoleVariable* Handle = IConsoleManager::Get().FindConsoleVariable(TEXT("VA.AllowPkgVirtualization"));
1342   Если (Handle != nullptr)
1344     Объявляет — auto Callback = [this](IConsoleVariable* CVar) { this->bAllowPackageVirtualization = CVar->GetBool(); if (this->bAllowPackageVirtualization) { UE_LOGF(LogVirtualization, Display, "The virtualization process has been enabled via the cvar 'VA.SkipPkgVirtualization'"); } else { UE_LOGF(LogVirtualization, Display, "The virtualization process has been disabled via the cvar 'VA.SkipPkgVirtualization'"); } };
1358     Объявляет — FDelegateHandle CallbackHandle = Handle->OnChangedDelegate().AddLambda(MoveTemp(Callback));
1360     Если (bAllowPackageVirtualization != Handle->GetBool())
1362       Вызывает Callback(Handle)
1365     Вызывает DebugValues.ConsoleDelegateHandles.Add({ Handle, CallbackHandle })
1367   Иначе
1369     Вызывает UE_LOGF(LogVirtualization, Warning, "CVar VA.AllowPkgVirtualization could not be found and will not function")
1371   Ветка препроцессора — #else
1372     Объявляет — bool bOriginalValue = bAllowPackageVirtualization;
1374     Объявляет — IConsoleVariable* Handle = IConsoleManager::Get().RegisterConsoleVariableRef( TEXT("VA.AllowPkgVirtualization"), bAllowPackageVirtualization, TEXT("When true submitting packages in the editor will no longer trigger the virtualization process") );
1380     Объявляет — auto Callback = [](IConsoleVariable* CVar) { if (CVar->GetBool()) { UE_LOGF(LogVirtualization, Display, "The virtualization process has been enabled via the cvar 'VA.SkipPkgVirtualization'"); } else { UE_LOGF(LogVirtualization, Display, "The virtualization process has been disabled via the cvar 'VA.SkipPkgVirtualization'"); } };
1393     Если (bOriginalValue != bAllowPackageVirtualization)
1395       Вызывает Callback(Handle)
1398     Вызывает Handle->OnChangedDelegate().AddLambda(MoveTemp(Callback))
1400     Вызывает DebugValues.ConsoleObjects.Add(Handle)
1404 Вызывает DebugValues.ConsoleObjects.Add(IConsoleManager::Get().RegisterConsoleCommand( TEXT("VA.MissBackends"), TEXT("A debug command which can be used to disable payload pulling on one or more backends"), FConsoleCommandWithArgsAndOutputDeviceDelegate::CreateRaw(this, &FVirtualizationManager::OnUpdateDebugMissBackendsFromConsole) ))
1410 Вызывает DebugValues.ConsoleObjects.Add(IConsoleManager::Get().RegisterConsoleCommand( TEXT("VA.MissChance"), TEXT("A debug command which can be used to set the chance that a payload pull will fail"), FConsoleCommandWithArgsAndOutputDeviceDelegate::CreateRaw(this, &FVirtualizationManager::OnUpdateDebugMissChanceFromConsole) ))
1416 Вызывает DebugValues.ConsoleObjects.Add(IConsoleManager::Get().RegisterConsoleCommand( TEXT("VA.MissCount"), TEXT("A debug command which can be used to cause the next X number of payload pulls to fail"), FConsoleCommandWithArgsAndOutputDeviceDelegate::CreateRaw(this, &FVirtualizationManager::OnUpdateDebugMissCountFromConsole) ))
1422 Вызывает DebugValues.ConsoleObjects.Add(IConsoleManager::Get().RegisterConsoleVariableRef( TEXT("VA.SingleThreaded"), DebugValues.bSingleThreaded, TEXT("When set the asset virtualization system will only access backends in a single threaded manner") ))
1428 Вызывает DebugValues.ConsoleObjects.Add(IConsoleManager::Get().RegisterConsoleVariableRef( TEXT("VA.ValidatePushes"), DebugValues.bValidateAfterPush, TEXT("When set the asset virtualization system will pull each payload after pushing to either local or persistent storage") ))
```

<a id="sym-991099"></a>

## UE::Virtualization::FVirtualizationManager::RegisterConsoleCommands::__anoncca514090202

Source/Developer/Virtualization/Private/VirtualizationManager.cpp, строка 1345 · function

```
UE::Virtualization::FVirtualizationManager::RegisterConsoleCommands::__anoncca514090202(IConsoleVariable* CVar)
```

Лямбда AST · строки 1345–1356

```
1344 Захват лямбды — [this]
1346 Записывает в this->bAllowPackageVirtualization значение CVar->GetBool()
1348 Если (this->bAllowPackageVirtualization)
1350   Вызывает UE_LOGF(LogVirtualization, Display, "The virtualization process has been enabled via the cvar 'VA.SkipPkgVirtualization'")
1352 Иначе
1354   Вызывает UE_LOGF(LogVirtualization, Display, "The virtualization process has been disabled via the cvar 'VA.SkipPkgVirtualization'")
```

<a id="sym-991100"></a>

## UE::Virtualization::FVirtualizationManager::OnUpdateDebugMissBackendsFromConsole

Source/Developer/Virtualization/Private/VirtualizationManager.cpp, строка 1435 · function

```
void UE::Virtualization::FVirtualizationManager::OnUpdateDebugMissBackendsFromConsole(const TArray<FString> & Args,FOutputDevice & OutputDevice)
```

AST · строки 1435–1497

```
1437 Если (Args.IsEmpty())
1439   Вызывает OutputDevice.Log(TEXT("VA.MissBackends command help"))
1440   Вызывает OutputDevice.Log(TEXT("This command allows you to disable the pulling of payloads by specific backends"))
1441   Вызывает OutputDevice.Log(TEXT(""))
1442   Вызывает OutputDevice.Log(TEXT("Commands:"))
1443   Вызывает OutputDevice.Log(TEXT("VA.MissBackends reset            - Empties the list of backends, everything will function normally"))
1444   Вызывает OutputDevice.Log(TEXT("VA.MissBackends list             - Prints the list of backends affected"))
1445   Вызывает OutputDevice.Log(TEXT("VA.MissBackends set Name0 Name1  - List each backend that you want to fail to pull payloads"))
1446   Вызывает OutputDevice.Log(TEXT("VA.MissBackends set All          - All backends will fail to pull payloads"))
1447   Вызывает OutputDevice.Log(TEXT(""))
1448   Вызывает OutputDevice.Log(TEXT("Valid backend names:"))
1450   Перебор — for (const TUniquePtr<IVirtualizationBackend>& Backend : AllBackends)
1452     Вызывает OutputDevice.Logf(TEXT("\t%s"), *Backend->GetConfigName())
1455 Иначе
1455   Если (Args.Num() == 1)
1457     Если (Args[0] == TEXT("reset"))
1459       Вызывает DebugValues.MissBackends.Empty()
1460       Вызывает UpdateBackendDebugState()
1462     Иначе
1462       Если (Args[0] == TEXT("list"))
1464         Если (!DebugValues.MissBackends.IsEmpty())
1466           Вызывает OutputDevice.Log(TEXT("Disabled backends:"))
1467           Перебор — for (const FString& Backend : DebugValues.MissBackends)
1469             Вызывает OutputDevice.Logf(TEXT("\t%s"), *Backend)
1472         Иначе
1474           Вызывает OutputDevice.Log(TEXT("No backends are disabled"))
1477       Иначе
1479         Вызывает OutputDevice.Log(ELogVerbosity::Error, TEXT("Invalid args for the VA.MissBackends command!"))
1482   Иначе
1482     Если (Args[0] == TEXT("set"))
1484       Вызывает DebugValues.MissBackends.Empty(Args.Num() - 1)
1486       Цикл — for (int32 Index = 1; Index < Args.Num(); ++Index)
1488         Вызывает DebugValues.MissBackends.Add(Args[Index])
1491       Вызывает UpdateBackendDebugState()
1493     Иначе
1495       Вызывает OutputDevice.Log(ELogVerbosity::Error, TEXT("Invalid args for the VA.MissBackends command!"))
```

<a id="sym-991101"></a>

## UE::Virtualization::FVirtualizationManager::OnUpdateDebugMissChanceFromConsole

Source/Developer/Virtualization/Private/VirtualizationManager.cpp, строка 1499 · function

```
void UE::Virtualization::FVirtualizationManager::OnUpdateDebugMissChanceFromConsole(const TArray<FString> & Args,FOutputDevice & OutputDevice)
```

AST · строки 1499–1531

```
1501 Если (Args.IsEmpty())
1503   Вызывает OutputDevice.Log(TEXT("VA.MissChance command help"))
1504   Вызывает OutputDevice.Log(TEXT("This command allows you to set the chance (in percent) that a payload pull request will just fail"))
1505   Вызывает OutputDevice.Log(TEXT(""))
1506   Вызывает OutputDevice.Log(TEXT("Commands:"))
1507   Вызывает OutputDevice.Log(TEXT("VA.MissChance show     - prints the current miss percent chance"))
1508   Вызывает OutputDevice.Log(TEXT("VA.MissChance set Num - Sets the miss percent chance to the given value"))
1510 Иначе
1510   Если (Args.Num() == 1 && Args[0] == TEXT("show"))
1512     Вызывает OutputDevice.Logf(TEXT("Current debug miss chance: %.1f%%"), DebugValues.MissChance)
1514   Иначе
1514     Если (Args.Num() == 2 && Args[0] == TEXT("set"))
1516       Если (::LexTryParseString(DebugValues.MissChance, *Args[1]))
1518         Записывает в DebugValues.MissChance значение FMath::Clamp(DebugValues.MissChance, 0.0f, 100.0f)
1519         Вызывает OutputDevice.Logf(TEXT("Current debug miss chance set to %.1f%%"), DebugValues.MissChance)
1521       Иначе
1523         Записывает в DebugValues.MissChance значение 0.0f
1524         Вызывает OutputDevice.Log(ELogVerbosity::Error, TEXT("Invalid value, current debug miss chance reset to 0.0%"))
1527     Иначе
1529       Вызывает OutputDevice.Log(ELogVerbosity::Error, TEXT("Invalid args for the VA.MissChance command!"))
```

<a id="sym-991102"></a>

## UE::Virtualization::FVirtualizationManager::OnUpdateDebugMissCountFromConsole

Source/Developer/Virtualization/Private/VirtualizationManager.cpp, строка 1533 · function

```
void UE::Virtualization::FVirtualizationManager::OnUpdateDebugMissCountFromConsole(const TArray<FString> & Args,FOutputDevice & OutputDevice)
```

AST · строки 1533–1568

```
1535 Если (Args.IsEmpty())
1537   Вызывает OutputDevice.Log(TEXT("VA.MissCount command help"))
1538   Вызывает OutputDevice.Log(TEXT("This command allows you to set the next X number of payload pulls to fail"))
1539   Вызывает OutputDevice.Log(TEXT(""))
1540   Вызывает OutputDevice.Log(TEXT("Commands:"))
1541   Вызывает OutputDevice.Log(TEXT("VA.MissCount show     - prints the current number of future payload pulls that will fail"))
1542   Вызывает OutputDevice.Log(TEXT("VA.MissChance set Num - Sets the number of future payload pulls to fail"))
1544 Иначе
1544   Если (Args.Num() == 1 && Args[0] == TEXT("show"))
1547     Объявляет — const int32 Value = FMath::Max(DebugValues.MissCount.load(std::memory_order_relaxed), 0);
1548     Вызывает OutputDevice.Logf(TEXT("The next '%d' payload pulls will fail"), Value)
1550   Иначе
1550     Если (Args.Num() == 2 && Args[0] == TEXT("set"))
1552       Объявляет — int32 ValueToSet = 0;
1553       Если (::LexTryParseString(ValueToSet, *Args[1]))
1555         Вызывает DebugValues.MissCount.store(ValueToSet, std::memory_order_relaxed)
1556         Вызывает OutputDevice.Logf(TEXT("The next '%d' payload pulls have been set to fail"), ValueToSet)
1558       Иначе
1560         Вызывает DebugValues.MissCount.store(0, std::memory_order_relaxed)
1561         Вызывает OutputDevice.Log(ELogVerbosity::Error, TEXT("Invalid value, the number of future payload pulls to fail has been set to zero"))
1564     Иначе
1566       Вызывает OutputDevice.Log(ELogVerbosity::Error, TEXT("Invalid args for the VA.MissCount command!"))
```

<a id="sym-991103"></a>

## UE::Virtualization::FVirtualizationManager::UpdateBackendDebugState

Source/Developer/Virtualization/Private/VirtualizationManager.cpp, строка 1570 · function

```
void UE::Virtualization::FVirtualizationManager::UpdateBackendDebugState()
```

AST · строки 1570–1577

```
1572 Перебор — for (TUniquePtr<IVirtualizationBackend>& Backend : AllBackends)
1574   Объявляет — const bool bDisable = ShouldDebugDisablePulling(Backend->GetConfigName());
1575   Вызывает Backend->SetOperationDebugState(IVirtualizationBackend::EOperations::Pull, bDisable)
```

<a id="sym-991104"></a>

## UE::Virtualization::FVirtualizationManager::ShouldDebugDisablePulling

Source/Developer/Virtualization/Private/VirtualizationManager.cpp, строка 1579 · function

```
bool UE::Virtualization::FVirtualizationManager::ShouldDebugDisablePulling(FStringView BackendConfigName) const
```

AST · строки 1579–1600

```
1581 Если (DebugValues.MissBackends.IsEmpty())
1583   Возвращает false
1586 Если (DebugValues.MissBackends[0] == TEXT("All"))
1588   Возвращает true
1591 Перебор — for (const FString& Name : DebugValues.MissBackends)
1593   Если (Name == BackendConfigName)
1595     Возвращает true
1599 Возвращает false
```

<a id="sym-991105"></a>

## UE::Virtualization::FVirtualizationManager::ShouldDebugFailPulling

Source/Developer/Virtualization/Private/VirtualizationManager.cpp, строка 1602 · function

```
bool UE::Virtualization::FVirtualizationManager::ShouldDebugFailPulling()
```

AST · строки 1602–1633

```
1607 Если (DebugValues.MissCount.load(std::memory_order_relaxed) > 0)
1609   Если (DebugValues.MissCount.fetch_sub(1, std::memory_order_relaxed) > 0)
1611     Возвращает true
1615 Если (DebugValues.MissChance == 0.0f)
1617   Возвращает false
1619 Иначе
1628   Объявляет — static FRandomStream RandomStream(NAME_None);
1630   Объявляет — const float RandValue = RandomStream.FRand() * 100.0f;
1631   Возвращает RandValue <= DebugValues.MissChance
```

<a id="sym-991106"></a>

## UE::Virtualization::FVirtualizationManager::MountBackends

Source/Developer/Virtualization/Private/VirtualizationManager.cpp, строка 1635 · function

```
void UE::Virtualization::FVirtualizationManager::MountBackends(const FConfigFile & ConfigFile)
```

AST · строки 1635–1658

```
1637 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(FVirtualizationManager::MountBackends)
1639 Объявляет — const FRegistedFactories FactoryLookupTable = FindBackendFactories();
1640 Вызывает UE_LOGF(LogVirtualization, Verbose, "Found %d backend factories", FactoryLookupTable.Num())
1642 Объявляет — const TCHAR* GraphName = *BackendGraphName;
1644 Если (!ConfigFile.DoesSectionExist(GraphName))
1646   Вызывает UE_LOGF(LogVirtualization, Fatal, "Unable to find the backend graph: '%ls' [ini=%ls].", GraphName, *GEngineIni)
1649 Вызывает UE_LOGF(LogVirtualization, Display, "Mounting virtualization backend graph: '%ls'", GraphName)
1653 Вызывает ParseHierarchy(ConfigFile, GraphName, TEXT("CacheStorageHierarchy"), TEXT("LocalStorageHierarchy"), FactoryLookupTable, CacheStorageBackends)
1654 Вызывает ParseHierarchy(ConfigFile, GraphName, TEXT("PersistentStorageHierarchy"), nullptr, FactoryLookupTable, PersistentStorageBackends)
1657 Вызывает UpdateBackendDebugState()
```

<a id="sym-991107"></a>

## UE::Virtualization::FVirtualizationManager::ParseHierarchy

Source/Developer/Virtualization/Private/VirtualizationManager.cpp, строка 1660 · function

```
void UE::Virtualization::FVirtualizationManager::ParseHierarchy(const FConfigFile & ConfigFile,const TCHAR * GraphName,const TCHAR * HierarchyKey,const TCHAR * LegacyHierarchyKey,const FRegistedFactories & FactoryLookupTable,FBackendArray & PushArray)
```

AST · строки 1660–1695

```
1662 Объявляет — bool bFoundHierarchy = false;
1663 Объявляет — FString HierarchyData;
1665 Если (LegacyHierarchyKey != nullptr && ConfigFile.GetValue(GraphName, LegacyHierarchyKey, HierarchyData))
1667   Вызывает UE_LOGF(LogVirtualization, Warning, "\tFound legacy HierarchyKey '%ls', rename to '%ls'", LegacyHierarchyKey, HierarchyKey)
1668   Записывает в bFoundHierarchy значение true
1670 Иначе
1670   Если (ConfigFile.GetValue(GraphName, HierarchyKey, HierarchyData))
1672     Записывает в bFoundHierarchy значение true
1675 Если (bFoundHierarchy)
1677   Если (HierarchyData.IsEmpty())
1679     Вызывает UE_LOGF(LogVirtualization, Fatal, "\tThe '%ls' entry for backend graph '%ls' is empty [ini=%ls].", HierarchyKey, GraphName, *GEngineIni)
1682   Объявляет — const TArray<FString> Entries = ParseEntries(HierarchyData);
1684   Вызывает UE_LOGF(LogVirtualization, Display, "\tThe '%ls' has %d backend(s)", HierarchyKey, Entries.Num())
1686   Перебор — for (const FString& Entry : Entries)
1688     Вызывает CreateBackend(ConfigFile, GraphName, Entry, FactoryLookupTable, PushArray)
1691 Иначе
1693   Вызывает UE_LOGF(LogVirtualization, Display, "\tNo entries for '%ls' in the content virtualization backend graph '%ls' [ini=%ls].", HierarchyKey, GraphName, *GEngineIni)
```

<a id="sym-991108"></a>

## UE::Virtualization::FVirtualizationManager::CreateBackend

Source/Developer/Virtualization/Private/VirtualizationManager.cpp, строка 1697 · function

```
bool UE::Virtualization::FVirtualizationManager::CreateBackend(const FConfigFile & ConfigFile,const TCHAR * GraphName,const FString & ConfigEntryName,const FRegistedFactories & FactoryLookupTable,FBackendArray & PushArray)
```

AST · строки 1697–1761

```
1701 Вызывает UE_LOGF(LogVirtualization, Display, "Mounting backend entry '%ls'", *ConfigEntryName)
1703 Объявляет — FString BackendData;
1704 Если (!ConfigFile.GetValue(GraphName, *ConfigEntryName, BackendData))
1706   Вызывает UE_LOGF(LogVirtualization, Fatal, "Unable to find the entry '%ls' in the content virtualization backend graph '%ls' [ini=%ls].", *ConfigEntryName, GraphName, *GEngineIni)
1707   Возвращает false
1710 Объявляет — FString BackendType;
1711 Если (FParse::Value(*BackendData, TEXT("Type="), BackendType) && !BackendType.IsEmpty())
1714   Объявляет — FString Cmdine = BackendData.RightChop(BackendData.Find(BackendType) + BackendType.Len());
1715   Вызывает Cmdine.RemoveFromEnd(TEXT(")"))
1717   Объявляет — UE::Virtualization::IVirtualizationBackendFactory* const* FactoryPtr = FactoryLookupTable.Find(FName(BackendType));
1718   Если (FactoryPtr != nullptr && *FactoryPtr != nullptr)
1720     Объявляет — IVirtualizationBackendFactory* Factory = *FactoryPtr;
1721     Объявляет — TUniquePtr<IVirtualizationBackend> Backend = Factory->CreateInstance(ProjectName, ConfigEntryName);
1723     Если (Backend == nullptr)
1725       Вызывает UE_LOGF(LogVirtualization, Fatal, "IVirtualizationBackendFactory '%ls' failed to create an instance!", *Factory->GetName().ToString())
1726       Возвращает false
1729     Если (Backend->Initialize(Cmdine))
1732       Объявляет — bool bReadOnly = false;
1733       Вызывает FParse::Bool(*Cmdine, TEXT("ReadOnly="), bReadOnly)
1735       Если (bReadOnly && Backend->DisableOperation(IVirtualizationBackend::EOperations::Push))
1737         Вызывает UE_LOGF(LogVirtualization, Display, "The backend '%ls' was set to readonly by the config file!", *Backend->GetDebugName())
1740       Вызывает AddBackend(MoveTemp(Backend), PushArray)
1742     Иначе
1744       Вызывает UE_LOGF(LogVirtualization, Fatal, "Backend '%ls' reported errors when initializing", *ConfigEntryName)
1745       Возвращает false
1748   Иначе
1750     Вызывает UE_LOGF(LogVirtualization, Fatal, "No backend factory found that can create the type '%ls'", *BackendType)
1751     Возвращает false
1754 Иначе
1756   Вызывает UE_LOGF(LogVirtualization, Fatal, "No 'Type=' entry found for '%ls' in the config file", *ConfigEntryName)
1757   Возвращает false
1760 Возвращает true
```

<a id="sym-991109"></a>

## UE::Virtualization::FVirtualizationManager::AddBackend

Source/Developer/Virtualization/Private/VirtualizationManager.cpp, строка 1763 · function

```
void UE::Virtualization::FVirtualizationManager::AddBackend(TUniquePtr<IVirtualizationBackend> Backend,FBackendArray & PushArray)
```

AST · строки 1763–1792

```
1765 Вызывает checkf(!AllBackends.Contains(Backend), TEXT("Adding the same virtualization backend (%s) multiple times!"), *Backend->GetDebugName())
1768 Вызывает AllBackends.Add(MoveTemp(Backend))
1771 Объявляет — IVirtualizationBackend* BackendRef = AllBackends.Last().Get();
1772 Вызывает check(BackendRef != nullptr)
1774 Если (BackendRef->IsOperationSupported(IVirtualizationBackend::EOperations::Pull))
1776   Вызывает PullEnabledBackends.Add(BackendRef)
1779 Если (BackendRef->IsOperationSupported(IVirtualizationBackend::EOperations::Push))
1781   Вызывает PushArray.Add(BackendRef)
1786 Если (!bLazyInitConnections)
1788   Вызывает BackendRef->TryConnect(bAllowBackendReconnection)
1791 Вызывает COOK_STAT(Profiling::CreateStats(*BackendRef))
```

<a id="sym-991110"></a>

## UE::Virtualization::FVirtualizationManager::IsPersistentBackend

Source/Developer/Virtualization/Private/VirtualizationManager.cpp, строка 1794 · function

```
bool UE::Virtualization::FVirtualizationManager::IsPersistentBackend(IVirtualizationBackend & Backend)
```

Возвращает результат PersistentStorageBackends.Contains с аргументами &Backend. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1794–1797

```
1796 Возвращает PersistentStorageBackends.Contains(&Backend)
```

<a id="sym-991111"></a>

## UE::Virtualization::FVirtualizationManager::CachePayloads

Source/Developer/Virtualization/Private/VirtualizationManager.cpp, строка 1799 · function

```
void UE::Virtualization::FVirtualizationManager::CachePayloads(TArrayView<FPushRequest> Requests,const IVirtualizationBackend * BackendSource,IVirtualizationBackend::EPushFlags Flags)
```

AST · строки 1799–1849

```
1801 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(FVirtualizationManager::CachePayload)
1807 Перебор — for (IVirtualizationBackend* BackendToCache : CacheStorageBackends)
1810   Если (BackendToCache == BackendSource)
1812     Завершает вызов без значения
1816   Перебор — for (FPushRequest& Request : Requests)
1818     Вызывает Request.ResetResult()
1821   Объявляет — const bool bResult = TryCacheDataToBackend(*BackendToCache, Requests, Flags);
1823   Если (!bResult)
1825     Перебор — for (const FPushRequest& Request : Requests)
1827       Вызывает UE_CLOGF(Request.GetResult().WasError(), LogVirtualization, Warning, "Failed to cache payload '%ls' to backend '%ls'", *LexToString(Request.GetIdentifier()), *BackendToCache->GetDebugName())
1834   Если (DebugValues.bValidateAfterPush && bResult && BackendToCache->IsOperationSupported(IVirtualizationBackend::EOperations::Pull))
1836     Перебор — for (const FPushRequest& Request : Requests)
1838       Объявляет — FText Errors;
1839       Объявляет — FPullRequest ValidationRequest(Request.GetIdentifier());
1840       Вызывает PullDataFromBackend(*BackendToCache, MakeArrayView(&ValidationRequest, 1), Errors)
1842       Вызывает checkf(Request.GetPayload().GetRawHash() == ValidationRequest.GetPayload().GetRawHash(), TEXT("[%s] Failed to pull payload '%s' after it was cached to backend"), *BackendToCache->GetDebugName(), *LexToString(Request.GetIdentifier()))
```

<a id="sym-991112"></a>

## UE::Virtualization::FVirtualizationManager::TryCacheDataToBackend

Source/Developer/Virtualization/Private/VirtualizationManager.cpp, строка 1851 · function

```
bool UE::Virtualization::FVirtualizationManager::TryCacheDataToBackend(IVirtualizationBackend & Backend,TArrayView<FPushRequest> Requests,IVirtualizationBackend::EPushFlags Flags)
```

AST с фрагментами · строки 1851–1888

```
1853 Вызывает COOK_STAT(FCookStats::CallStats & Stats = Profiling::GetCacheStats(Backend))
1854 Фрагмент с неоднозначным синтаксисом — COOK_STAT(FCookStats::FScopedStatsCounter Timer(Stats))
1854 Операция — ;
1855 Вызывает COOK_STAT(Timer.TrackCyclesOnly())
1857 Если (Backend.PushData(Requests, Flags))
1859   Ветка препроцессора — #if ENABLE_COOK_STATS
1860     Объявляет — const bool bIsInGameThread = IsInGameThread();
1861     Объявляет — bool bWasDataPushed = false;
1863     Перебор — for (const FPushRequest& Request : Requests)
1865       Если (Request.GetResult().WasPushed())
1867         Вызывает Stats.Accumulate(FCookStats::CallStats::EHitOrMiss::Hit, FCookStats::CallStats::EStatType::Counter, 1l, bIsInGameThread)
1868         Вызывает Stats.Accumulate(FCookStats::CallStats::EHitOrMiss::Hit, FCookStats::CallStats::EStatType::Bytes, Request.GetPayload().GetCompressedSize(), bIsInGameThread)
1870         Записывает в bWasDataPushed значение true
1872         Вызывает UE_LOGF(LogVirtualization, Verbose, "[%ls] Cached payload '%ls'", *Backend.GetDebugName(), *LexToString(Request.GetIdentifier()))
1876     Если (bWasDataPushed)
1878       Вызывает Timer.AddHit(0)
1882   Возвращает true
1884 Иначе
1886   Возвращает false
```

<a id="sym-991113"></a>

## UE::Virtualization::FVirtualizationManager::TryPushDataToBackend

Source/Developer/Virtualization/Private/VirtualizationManager.cpp, строка 1890 · function

```
bool UE::Virtualization::FVirtualizationManager::TryPushDataToBackend(IVirtualizationBackend & Backend,TArrayView<FPushRequest> Requests)
```

AST с фрагментами · строки 1890–1917

```
1892 Вызывает COOK_STAT(FCookStats::CallStats & Stats = Profiling::GetPushStats(Backend))
1893 Фрагмент с неоднозначным синтаксисом — COOK_STAT(FCookStats::FScopedStatsCounter Timer(Stats))
1893 Операция — ;
1894 Вызывает COOK_STAT(Timer.TrackCyclesOnly())
1896 Объявляет — const bool bPushResult = Backend.PushData(Requests, IVirtualizationBackend::EPushFlags::None);
1898 Ветка препроцессора — #if ENABLE_COOK_STATS
1899   Если (bPushResult)
1901     Вызывает Timer.AddHit(0)
1903     Объявляет — const bool bIsInGameThread = IsInGameThread();
1905     Перебор — for (const FPushRequest& Request : Requests)
1907       Если (Request.GetResult().WasPushed())
1909         Вызывает Stats.Accumulate(FCookStats::CallStats::EHitOrMiss::Hit, FCookStats::CallStats::EStatType::Counter, 1l, bIsInGameThread)
1910         Вызывает Stats.Accumulate(FCookStats::CallStats::EHitOrMiss::Hit, FCookStats::CallStats::EStatType::Bytes, Request.GetPayloadSize(), bIsInGameThread)
1916 Возвращает bPushResult
```

<a id="sym-991114"></a>

## UE::Virtualization::FVirtualizationManager::PullDataFromAllBackends

Source/Developer/Virtualization/Private/VirtualizationManager.cpp, строка 1919 · function

```
void UE::Virtualization::FVirtualizationManager::PullDataFromAllBackends(TArrayView<FPullRequest> Requests)
```

AST · строки 1919–1993

```
1921 Если (ShouldDebugFailPulling())
1923   Вызывает UE_LOGF(LogVirtualization, Verbose, "Debug miss chance (%.1f%%) invoked", DebugValues.MissChance)
1924   Завершает вызов без значения
1927 Объявляет — FPullRequestCollection RequestsCollection(Requests);
1929 Цикл с условием — while(true)
1931   Объявляет — TStringBuilder<512> BackendErrors;
1933   Перебор — for (IVirtualizationBackend* Backend : PullEnabledBackends)
1935     Вызывает check(Backend != nullptr)
1937     Если (Backend->IsOperationDebugDisabled(IVirtualizationBackend::EOperations::Pull))
1939       Вызывает UE_LOGF(LogVirtualization, Verbose, "Pulling from backend '%ls' is debug disabled", *Backend->GetDebugName())
1940       Переходит к следующей итерации — continue;
1943     Если (Backend->TryConnect(bAllowBackendReconnection) != IVirtualizationBackend::EConnectionStatus::Connected)
1945       Вызывает UE_LOGF(LogVirtualization, Verbose, "Cannot pull from backend '%ls' as it was unable to connect", *Backend->GetDebugName())
1946       Переходит к следующей итерации — continue;
1949     Объявляет — FText Errors;
1950     Вызывает PullDataFromBackend(*Backend, RequestsCollection.GetRequests(), Errors)
1953     Если (!Errors.IsEmpty() && IsPersistentBackend(*Backend))
1955       Если (BackendErrors.Len() != 0)
1957         Операция — BackendErrors << LINE_TERMINATOR
1960       Операция — BackendErrors << Backend->GetDebugName() << TEXT(": ") << Errors.ToString()
1963     Объявляет — const bool bShouldCache = EnumHasAllFlags(CachingPolicy, ECachingPolicy::CacheOnPull);
1965     Объявляет — TArray<FPushRequest> PayloadsToCache = RequestsCollection.OnPullCompleted(*Backend, bShouldCache);
1966     Если (!PayloadsToCache.IsEmpty())
1968       Объявляет — const IVirtualizationBackend::EPushFlags CacheOnPullFlags = bForceCachingOnPull ? IVirtualizationBackend::EPushFlags::Force : IVirtualizationBackend::EPushFlags::None;
1971       Вызывает CachePayloads(PayloadsToCache, Backend, CacheOnPullFlags)
1975     Если (RequestsCollection.IsWorkComplete())
1977       Выходит из ближайшего цикла или switch — break;
1981   Если (RequestsCollection.IsWorkComplete())
1983     Завершает вызов без значения
1985   Иначе
1985     Если (OnPayloadPullError(RequestsCollection, BackendErrors) == ErrorHandlingResult::AcceptFailedPayloads)
1987       Завершает вызов без значения
```

<a id="sym-991115"></a>

## UE::Virtualization::FVirtualizationManager::PullDataFromBackend

Source/Developer/Virtualization/Private/VirtualizationManager.cpp, строка 1995 · function

```
void UE::Virtualization::FVirtualizationManager::PullDataFromBackend(IVirtualizationBackend & Backend,TArrayView<FPullRequest> Requests,FText & OutErrors)
```

AST с фрагментами · строки 1995–2017

```
1997 Вызывает COOK_STAT(FCookStats::CallStats & Stats = Profiling::GetPullStats(Backend))
1998 Фрагмент с неоднозначным синтаксисом — COOK_STAT(FCookStats::FScopedStatsCounter Timer(Stats))
1998 Операция — ;
1999 Вызывает COOK_STAT(Timer.TrackCyclesOnly())
2001 Вызывает Backend.PullData(Requests, IVirtualizationBackend::EPullFlags::None, OutErrors)
2003 Ветка препроцессора — #if ENABLE_COOK_STATS
2004   Объявляет — const bool bIsInGameThread = IsInGameThread();
2006   Перебор — for (const FPullRequest& Request : Requests)
2008     Вызывает Timer.AddHit(0)
2010     Если (Request.IsSuccess())
2012       Вызывает Stats.Accumulate(FCookStats::CallStats::EHitOrMiss::Hit, FCookStats::CallStats::EStatType::Counter, 1l, bIsInGameThread)
2013       Вызывает Stats.Accumulate(FCookStats::CallStats::EHitOrMiss::Hit, FCookStats::CallStats::EStatType::Bytes, Request.GetPayload().GetCompressedSize(), bIsInGameThread)
```

<a id="sym-991116"></a>

## UE::Virtualization::FVirtualizationManager::OnPayloadPullError

Source/Developer/Virtualization/Private/VirtualizationManager.cpp, строка 2019 · function

```
FVirtualizationManager::ErrorHandlingResult UE::Virtualization::FVirtualizationManager::OnPayloadPullError(const FPullRequestCollection & Requests,FStringView BackendErrors) const
```

AST · строки 2019–2130

```
2021 Если (bUseLegacyErrorHandling)
2023   Возвращает ErrorHandlingResult::AcceptFailedPayloads
2031 Перебор — for (const FIoHash& FailedPayload : Requests.GetFailedPayloads())
2033   Вызывает UE_LOGF(LogVirtualization, Warning, "Failed to pull payload '%ls'", *LexToString(FailedPayload))
2036 Объявляет — static FCriticalSection CriticalSection;
2041 Если (CriticalSection.TryLock())
2043   Объявляет — const FText Title(LOCTEXT("VAPullTitle", "Failed to pull virtualized data!"));
2045   Объявляет — FTextBuilder MsgBuilder;
2046   Вызывает MsgBuilder.AppendLine(LOCTEXT("VAPullMsgHeader", "Failed to pull payload(s) from virtualization storage and allowing the editor to continue could corrupt data!"))
2048   Если (!BackendErrors.IsEmpty())
2050     Вызывает MsgBuilder.AppendLine(FString(TEXT("")))
2051     Вызывает MsgBuilder.AppendLine(FString(BackendErrors))
2054   Если (!PullErrorAdditionalMsg.IsEmpty())
2056     Вызывает MsgBuilder.AppendLine(FString(TEXT("")))
2057     Вызывает MsgBuilder.AppendLine(PullErrorAdditionalMsg)
2061   Объявляет — EAppReturnType::Type Result = EAppReturnType::No;
2063   Если (Utils::IsProcessInteractive())
2065     Вызывает MsgBuilder.AppendLine(FString(TEXT("")))
2066     Вызывает MsgBuilder.AppendLine(LOCTEXT("VAPullMsgYes", "[Yes] Retry pulling the data"))
2067     Вызывает MsgBuilder.AppendLine(LOCTEXT("VAPullMsgNo", "[No] Quit the editor"))
2069     Объявляет — const FText Message = MsgBuilder.ToText();
2071     Объявляет — FDisableUnattendedScriptGlobal DisableScope;
2072     Записывает в Result значение FMessageDialog::Open(EAppMsgType::YesNo, EAppReturnType::No, Message, Title)
2074   Иначе
2076     Объявляет — const FText Message = MsgBuilder.ToText();
2078     Если (!ShouldRetryWhenUnattended() || UnattendedFailureMsgCount >= UnattendedRetryCount)
2080       Вызывает UE_LOGF(LogVirtualization, Error, "%ls", *Message.ToString())
2082     Иначе
2086       Вызывает UE_LOGF(LogVirtualization, Warning, "Failed to pull from any backend on attempt (%d/%d)", UnattendedFailureMsgCount.load(), UnattendedRetryCount)
2088       Записывает в Result значение EAppReturnType::Yes
2090       Если (UnattendedRetryTimer > 0)
2092         Вызывает UE_LOGF(LogVirtualization, Warning, "Waiting for %d seconds before trying to pull again...", UnattendedRetryTimer)
2093         Вызывает FPlatformProcess::SleepNoStats(static_cast<float>(UnattendedRetryTimer))
2096       Операция — UnattendedFailureMsgCount++
2101   Объявляет — TArray<FAnalyticsEventAttribute> Attributes;
2102   Вызывает Attributes.Add({ TEXT("UserSelection"), Result == EAppReturnType::No ? TEXT("Quit") : TEXT("Retry")})
2105   Объявляет — const EAnalyticsFlags Flags = Result == EAppReturnType::No ? EAnalyticsFlags::Flush : EAnalyticsFlags::None;
2107   Вызывает GetAnalyticsRecordEvent().Broadcast(TEXT("Editor.VA.PayloadPullError"), Attributes, Flags)
2110   Если (Result == EAppReturnType::No)
2115     Вызывает UE_LOGF(LogVirtualization, Error, "Failed to pull payloads from persistent storage and the connection could not be re-established, exiting...")
2116     Записывает в GIsCriticalError значение 1
2117     Вызывает FPlatformMisc::RequestExit(true)
2120   Вызывает CriticalSection.Unlock()
2122 Иначе
2126   Объявляет — FScopeLock _(&CriticalSection);
2129 Возвращает ErrorHandlingResult::Retry
```

<a id="sym-991117"></a>

## UE::Virtualization::FVirtualizationManager::ShouldVirtualizeAsset

Source/Developer/Virtualization/Private/VirtualizationManager.cpp, строка 2132 · function

```
bool UE::Virtualization::FVirtualizationManager::ShouldVirtualizeAsset(const UObject * OwnerObject) const
```

AST · строки 2132–2148

```
2134 Если (OwnerObject == nullptr)
2136   Возвращает true
2139 Объявляет — const UClass* OwnerClass = OwnerObject->GetClass();
2140 Если (OwnerClass == nullptr)
2143   Возвращает true
2146 Объявляет — const FName ClassName = OwnerClass->GetFName();
2147 Возвращает DisabledAssetTypes.Find(ClassName) == nullptr
```

<a id="sym-991118"></a>

## UE::Virtualization::FVirtualizationManager::ShouldVirtualizePackage

Source/Developer/Virtualization/Private/VirtualizationManager.cpp, строка 2150 · function

```
bool UE::Virtualization::FVirtualizationManager::ShouldVirtualizePackage(const FPackagePath & PackagePath) const
```

AST · строки 2150–2221

```
2152 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(FVirtualizationManager::ShouldVirtualizePackage)
2155 Если (!PackagePath.IsMountedPath())
2157   Возвращает true
2160 Объявляет — TStringBuilder<256> PackageName;
2161 Вызывает PackagePath.AppendPackageName(PackageName)
2163 Объявляет — TStringBuilder<64> MountPointName;
2164 Объявляет — TStringBuilder<256> MountPointPath;
2165 Объявляет — TStringBuilder<256> RelativePath;
2167 Если (!FPackageName::TryGetMountPointForPath(PackageName, MountPointName, MountPointPath, RelativePath))
2169   Возвращает true
2173 Если (MountPointName.ToView() == TEXT("/Engine/") || FPaths::IsUnderDirectory(MountPointPath.ToString(), FPaths::EnginePluginsDir()))
2175   Возвращает false
2178 Объявляет — const UVirtualizationFilterSettings* Settings = GetDefault<UVirtualizationFilterSettings>();
2179 Если (Settings != nullptr)
2181   Объявляет — auto DoesMatch = [](const TArray<FString>& Paths, const FStringView& PackagePath) -> bool { for (const FString& PathToMatch : Paths) { if (PathToMatch.EndsWith(TEXT("/"))) { // Directory path, exclude everything under it if (PackagePath.StartsWith(PathToMatch)) { return true; } } else { // Path to an asset, exclude if it matches exactly if (PackagePath == PathToMatch) { return true; } } } return false; };
2206   Объявляет — const FStringView PackageNameView = PackageName.ToView();
2208   Если (DoesMatch(Settings->ExcludePackagePaths, PackageNameView))
2210     Возвращает false
2213   Если (DoesMatch(Settings->IncludePackagePaths, PackageNameView))
2215     Возвращает true
2220 Возвращает ShouldVirtualizeAsDefault()
```

<a id="sym-991119"></a>

## UE::Virtualization::FVirtualizationManager::ShouldVirtualizePackage::__anoncca514090302

Source/Developer/Virtualization/Private/VirtualizationManager.cpp, строка 2182 · function

```
bool UE::Virtualization::FVirtualizationManager::ShouldVirtualizePackage::__anoncca514090302(const TArray<FString>& Paths, const FStringView& PackagePath)
```

Лямбда AST · строки 2182–2204

```
2181 Захват лямбды — []
2183 Перебор — for (const FString& PathToMatch : Paths)
2185   Если (PathToMatch.EndsWith(TEXT("/")))
2188     Если (PackagePath.StartsWith(PathToMatch))
2190       Возвращает true
2193   Иначе
2196     Если (PackagePath == PathToMatch)
2198       Возвращает true
2203 Возвращает false
```

<a id="sym-991120"></a>

## UE::Virtualization::FVirtualizationManager::ShouldVirtualize

Source/Developer/Virtualization/Private/VirtualizationManager.cpp, строка 2223 · function

```
bool UE::Virtualization::FVirtualizationManager::ShouldVirtualize(FStringView Context) const
```

AST · строки 2223–2241

```
2228 Объявляет — FPackagePath PackagePath;
2229 Если (FPackagePath::TryFromPackageName(Context, PackagePath))
2231   Возвращает ShouldVirtualizePackage(PackagePath)
2234 Если (FPackagePath::TryFromMountedName(Context, PackagePath))
2236   Возвращает ShouldVirtualizePackage(PackagePath)
2240 Возвращает ShouldVirtualizeAsDefault()
```

<a id="sym-991121"></a>

## UE::Virtualization::FVirtualizationManager::ShouldVirtualizeAsDefault

Source/Developer/Virtualization/Private/VirtualizationManager.cpp, строка 2243 · function

```
bool UE::Virtualization::FVirtualizationManager::ShouldVirtualizeAsDefault() const
```

AST · строки 2243–2255

```
2245 Выбор ветви — switch (FilteringMode)
2247   Ветка EPackageFilterMode::OptOut
2248     Возвращает true
2249   Ветка EPackageFilterMode::OptIn
2250     Возвращает false
2251   Ветка default
2252     Вызывает checkNoEntry()
2253     Возвращает false
```

<a id="sym-991122"></a>

## UE::Virtualization::FVirtualizationManager::ShouldRetryWhenUnattended

Source/Developer/Virtualization/Private/VirtualizationManager.cpp, строка 2257 · function

```
bool UE::Virtualization::FVirtualizationManager::ShouldRetryWhenUnattended() const
```

Результат определяет оператор > для левого операнда UnattendedRetryCount и правого операнда 0.

AST · строки 2257–2260

```
2259 Возвращает UnattendedRetryCount > 0
```

<a id="sym-991123"></a>

## UE::Virtualization::FVirtualizationManager::BroadcastEvent

Source/Developer/Virtualization/Private/VirtualizationManager.cpp, строка 2262 · function

```
void UE::Virtualization::FVirtualizationManager::BroadcastEvent(TConstArrayView<FPullRequest> Requests,ENotification Event)
```

AST · строки 2262–2268

```
2264 Перебор — for (const FPullRequest& Request : Requests)
2266   Вызывает GetNotificationEvent().Broadcast(IVirtualizationSystem::PullEndedNotification, Request.GetIdentifier())
```

<a id="sym-991124"></a>

## UE::Virtualization::FVirtualizationManager::GatherAnalytics

Source/Developer/Virtualization/Private/VirtualizationManager.cpp, строка 2270 · function

```
void UE::Virtualization::FVirtualizationManager::GatherAnalytics(TArray<FAnalyticsEventAttribute> & Attributes) const
```

AST · строки 2270–2327

```
2272 Вызывает Attributes.Reserve(Attributes.Num() + 10)
2274 Объявляет — FPayloadActivityInfo PayloadActivityInfo = GetSystemStatistics();
2276 Объявляет — const FString BaseName = TEXT("Virtualization");
2279 Объявляет — FString AttrName = BaseName + TEXT("_Enabled");
2280 Вызывает Attributes.Emplace(MoveTemp(AttrName), IsEnabled())
2284 Объявляет — FString AttrName = BaseName + TEXT("_Cache_TimeSpent");
2285 Вызывает Attributes.Emplace(MoveTemp(AttrName), (double)PayloadActivityInfo.Cache.CyclesSpent * FPlatformTime::GetSecondsPerCycle())
2289 Объявляет — FString AttrName = BaseName + TEXT("_Cache_PayloadCount");
2290 Вызывает Attributes.Emplace(MoveTemp(AttrName), (double)PayloadActivityInfo.Cache.PayloadCount)
2294 Объявляет — FString AttrName = BaseName + TEXT("_Cache_TotalBytes");
2295 Вызывает Attributes.Emplace(MoveTemp(AttrName), (double)PayloadActivityInfo.Cache.TotalBytes)
2299 Объявляет — FString AttrName = BaseName + TEXT("_Push_TimeSpent");
2300 Вызывает Attributes.Emplace(MoveTemp(AttrName), (double)PayloadActivityInfo.Push.CyclesSpent * FPlatformTime::GetSecondsPerCycle())
2304 Объявляет — FString AttrName = BaseName + TEXT("_Push_PayloadCount");
2305 Вызывает Attributes.Emplace(MoveTemp(AttrName), (double)PayloadActivityInfo.Push.PayloadCount)
2309 Объявляет — FString AttrName = BaseName + TEXT("_Push_TotalBytes");
2310 Вызывает Attributes.Emplace(MoveTemp(AttrName), (double)PayloadActivityInfo.Push.TotalBytes)
2314 Объявляет — FString AttrName = BaseName + TEXT("_Pull_TimeSpent");
2315 Вызывает Attributes.Emplace(MoveTemp(AttrName), (double)PayloadActivityInfo.Pull.CyclesSpent * FPlatformTime::GetSecondsPerCycle())
2319 Объявляет — FString AttrName = BaseName + TEXT("_Pull_PayloadCount");
2320 Вызывает Attributes.Emplace(MoveTemp(AttrName), (double)PayloadActivityInfo.Pull.PayloadCount)
2324 Объявляет — FString AttrName = BaseName + TEXT("_Pull_TotalBytes");
2325 Вызывает Attributes.Emplace(MoveTemp(AttrName), (double)PayloadActivityInfo.Pull.TotalBytes)
```

<a id="sym-991125"></a>

## UE::Virtualization::FVirtualizationManager::FixFilterFlags

Source/Developer/Virtualization/Private/VirtualizationManager.cpp, строка 2329 · function

```
EPayloadFilterReason UE::Virtualization::FVirtualizationManager::FixFilterFlags(FStringView PackagePath,uint64 SizeOnDisk,EPayloadFilterReason CurrentFilterFlags)
```

AST · строки 2329–2347

```
2333 Если (CurrentFilterFlags == EPayloadFilterReason::None)
2335   Если (static_cast<int64>(SizeOnDisk) < MinPayloadLength)
2337     Возвращает EPayloadFilterReason::MinSize
2340   Если (!ShouldVirtualize(PackagePath))
2342     Возвращает EPayloadFilterReason::Path
2346 Возвращает CurrentFilterFlags
```

<a id="sym-991126"></a>

## UE::Virtualization::FVirtualizationManager::GetConnectionHelpUrl

Source/Developer/Virtualization/Private/VirtualizationManager.cpp, строка 2349 · function

```
FString UE::Virtualization::FVirtualizationManager::GetConnectionHelpUrl()
```

AST · строки 2349–2352

```
2351 Возвращает ConnectionHelpUrl
```

<a id="sym-991127"></a>

## UE::Virtualization::LexTryParseString

Source/Developer/Virtualization/Private/VirtualizationManager.h, строка 168 · prototype

```
bool UE::Virtualization::LexTryParseString(EPackageFilterMode & OutValue,FStringView Buffer)
```

[Разбор связанной реализации](symbols-0992.md#sym-991063)

Комментарий исходника

```
Attempt to convert a string buffer to EPackageFilterMode
```

<a id="sym-991128"></a>

## UE::Virtualization::FVirtualizationManager::FVirtualizationManager

Source/Developer/Virtualization/Private/VirtualizationManager.h, строка 178 · prototype

```
UE::Virtualization::FVirtualizationManager::FVirtualizationManager()
```

[Разбор связанной реализации](symbols-0992.md#sym-991078)

<a id="sym-991129"></a>

## UE::Virtualization::FVirtualizationManager::~FVirtualizationManager

Source/Developer/Virtualization/Private/VirtualizationManager.h, строка 179 · prototype

```
UE::Virtualization::FVirtualizationManager::~FVirtualizationManager()
```

[Разбор связанной реализации](symbols-0992.md#sym-991079)

<a id="sym-991130"></a>

## UE::Virtualization::FVirtualizationManager::Initialize

Source/Developer/Virtualization/Private/VirtualizationManager.h, строка 184 · prototype

```
bool UE::Virtualization::FVirtualizationManager::Initialize(const FInitParams & InitParams)
```

[Разбор связанной реализации](symbols-0992.md#sym-991080)

<a id="sym-991131"></a>

## UE::Virtualization::FVirtualizationManager::IsEnabled

Source/Developer/Virtualization/Private/VirtualizationManager.h, строка 186 · prototype

```
bool UE::Virtualization::FVirtualizationManager::IsEnabled() const
```

[Разбор связанной реализации](symbols-0992.md#sym-991081)

<a id="sym-991132"></a>

## UE::Virtualization::FVirtualizationManager::IsPushingEnabled

Source/Developer/Virtualization/Private/VirtualizationManager.h, строка 187 · prototype

```
bool UE::Virtualization::FVirtualizationManager::IsPushingEnabled(EStorageType StorageType) const
```

[Разбор связанной реализации](symbols-0992.md#sym-991082)

<a id="sym-991133"></a>

## UE::Virtualization::FVirtualizationManager::FilterPayload

Source/Developer/Virtualization/Private/VirtualizationManager.h, строка 189 · prototype

```
EPayloadFilterReason UE::Virtualization::FVirtualizationManager::FilterPayload(const UObject * Owner) const
```

[Разбор связанной реализации](symbols-0992.md#sym-991083)

<a id="sym-991134"></a>

## UE::Virtualization::FVirtualizationManager::AllowSubmitIfVirtualizationFailed

Source/Developer/Virtualization/Private/VirtualizationManager.h, строка 191 · prototype

```
bool UE::Virtualization::FVirtualizationManager::AllowSubmitIfVirtualizationFailed() const
```

[Разбор связанной реализации](symbols-0992.md#sym-991084)

<a id="sym-991135"></a>

## UE::Virtualization::FVirtualizationManager::PushData

Source/Developer/Virtualization/Private/VirtualizationManager.h, строка 193 · prototype

```
bool UE::Virtualization::FVirtualizationManager::PushData(TArrayView<FPushRequest> Requests,EStorageType StorageType)
```

[Разбор связанной реализации](symbols-0992.md#sym-991085)

<a id="sym-991136"></a>

## UE::Virtualization::FVirtualizationManager::PullData

Source/Developer/Virtualization/Private/VirtualizationManager.h, строка 194 · prototype

```
bool UE::Virtualization::FVirtualizationManager::PullData(TArrayView<FPullRequest> Requests)
```

[Разбор связанной реализации](symbols-0992.md#sym-991086)

<a id="sym-991137"></a>

## UE::Virtualization::FVirtualizationManager::QueryPayloadStatuses

Source/Developer/Virtualization/Private/VirtualizationManager.h, строка 196 · prototype

```
EQueryResult UE::Virtualization::FVirtualizationManager::QueryPayloadStatuses(TArrayView<const FIoHash> Ids,EStorageType StorageType,TArray<EPayloadStatus> & OutStatuses)
```

[Разбор связанной реализации](symbols-0992.md#sym-991087)

<a id="sym-991138"></a>

## UE::Virtualization::FVirtualizationManager::TryVirtualizePackages

Source/Developer/Virtualization/Private/VirtualizationManager.h, строка 198 · prototype

```
FVirtualizationResult UE::Virtualization::FVirtualizationManager::TryVirtualizePackages(TConstArrayView<FString> PackagePaths,EVirtualizationOptions Options)
```

[Разбор связанной реализации](symbols-0992.md#sym-991088)

<a id="sym-991139"></a>

## UE::Virtualization::FVirtualizationManager::TryRehydratePackages

Source/Developer/Virtualization/Private/VirtualizationManager.h, строка 200 · prototype

```
FRehydrationResult UE::Virtualization::FVirtualizationManager::TryRehydratePackages(TConstArrayView<FString> PackagePaths,ERehydrationOptions Options)
```

[Разбор связанной реализации](symbols-0992.md#sym-991089)

<a id="sym-991140"></a>

## UE::Virtualization::FVirtualizationManager::TryRehydratePackages

Source/Developer/Virtualization/Private/VirtualizationManager.h, строка 201 · prototype

```
ERehydrationResult UE::Virtualization::FVirtualizationManager::TryRehydratePackages(TConstArrayView<FString> PackagePaths,uint64 PaddingAlignment,TArray<FText> & OutErrors,TArray<FSharedBuffer> & OutPackages,TArray<FRehydrationInfo> * OutInfo)
```

[Разбор связанной реализации](symbols-0992.md#sym-991090)

<a id="sym-991141"></a>

## UE::Virtualization::FVirtualizationManager::DumpStats

Source/Developer/Virtualization/Private/VirtualizationManager.h, строка 203 · prototype

```
void UE::Virtualization::FVirtualizationManager::DumpStats() const
```

[Разбор связанной реализации](symbols-0992.md#sym-991091)

<a id="sym-991142"></a>

## UE::Virtualization::FVirtualizationManager::GetSystemStatistics

Source/Developer/Virtualization/Private/VirtualizationManager.h, строка 205 · prototype

```
FPayloadActivityInfo UE::Virtualization::FVirtualizationManager::GetSystemStatistics() const
```

[Разбор связанной реализации](symbols-0992.md#sym-991092)

<a id="sym-991143"></a>

## UE::Virtualization::FVirtualizationManager::GetBackendStatistics

Source/Developer/Virtualization/Private/VirtualizationManager.h, строка 207 · prototype

```
TArray<FBackendStats> UE::Virtualization::FVirtualizationManager::GetBackendStatistics() const
```

[Разбор связанной реализации](symbols-0992.md#sym-991093)

<a id="sym-991144"></a>

## UE::Virtualization::FVirtualizationManager::GatherAnalytics

Source/Developer/Virtualization/Private/VirtualizationManager.h, строка 209 · prototype

```
void UE::Virtualization::FVirtualizationManager::GatherAnalytics(TArray<FAnalyticsEventAttribute> & Attributes) const
```

[Разбор связанной реализации](symbols-0992.md#sym-991124)

<a id="sym-991145"></a>

## UE::Virtualization::FVirtualizationManager::GetNotificationEvent

Source/Developer/Virtualization/Private/VirtualizationManager.h, строка 211 · function

```
FOnNotification & UE::Virtualization::FVirtualizationManager::GetNotificationEvent()
```

Границы Ctags · строки 211–214

```
213 Возвращает NotificationEvent
```

<a id="sym-991146"></a>

## UE::Virtualization::FVirtualizationManager::FixFilterFlags

Source/Developer/Virtualization/Private/VirtualizationManager.h, строка 218 · prototype

```
EPayloadFilterReason UE::Virtualization::FVirtualizationManager::FixFilterFlags(FStringView PackagePath,uint64 SizeOnDisk,EPayloadFilterReason CurrentFilterFlags)
```

[Разбор связанной реализации](symbols-0992.md#sym-991125)

Комментарий исходника

```
@see UE::Virtualization::Utils::FixFilterFlags
```

<a id="sym-991147"></a>

## UE::Virtualization::FVirtualizationManager::ApplySettingsFromConfigFiles

Source/Developer/Virtualization/Private/VirtualizationManager.h, строка 222 · prototype

```
void UE::Virtualization::FVirtualizationManager::ApplySettingsFromConfigFiles(const FConfigFile & ConfigFile)
```

[Разбор связанной реализации](symbols-0992.md#sym-991094)

<a id="sym-991148"></a>

## UE::Virtualization::FVirtualizationManager::ApplySettingsFromFromCmdline

Source/Developer/Virtualization/Private/VirtualizationManager.h, строка 223 · prototype

```
void UE::Virtualization::FVirtualizationManager::ApplySettingsFromFromCmdline()
```

[Разбор связанной реализации](symbols-0992.md#sym-991095)

<a id="sym-991149"></a>

## UE::Virtualization::FVirtualizationManager::ApplySettingsFromCVar

Source/Developer/Virtualization/Private/VirtualizationManager.h, строка 224 · prototype

```
void UE::Virtualization::FVirtualizationManager::ApplySettingsFromCVar()
```

[Разбор связанной реализации](symbols-0992.md#sym-991096)

<a id="sym-991150"></a>

## UE::Virtualization::FVirtualizationManager::ApplyDebugSettingsFromFromCmdline

Source/Developer/Virtualization/Private/VirtualizationManager.h, строка 226 · prototype

```
void UE::Virtualization::FVirtualizationManager::ApplyDebugSettingsFromFromCmdline()
```

[Разбор связанной реализации](symbols-0992.md#sym-991097)

<a id="sym-991151"></a>

## UE::Virtualization::FVirtualizationManager::RegisterConsoleCommands

Source/Developer/Virtualization/Private/VirtualizationManager.h, строка 228 · prototype

```
void UE::Virtualization::FVirtualizationManager::RegisterConsoleCommands()
```

[Разбор связанной реализации](symbols-0992.md#sym-991098)

<a id="sym-991152"></a>

## UE::Virtualization::FVirtualizationManager::OnUpdateDebugMissBackendsFromConsole

Source/Developer/Virtualization/Private/VirtualizationManager.h, строка 230 · prototype

```
void UE::Virtualization::FVirtualizationManager::OnUpdateDebugMissBackendsFromConsole(const TArray<FString> & Args,FOutputDevice & OutputDevice)
```

[Разбор связанной реализации](symbols-0992.md#sym-991100)

<a id="sym-991153"></a>

## UE::Virtualization::FVirtualizationManager::OnUpdateDebugMissChanceFromConsole

Source/Developer/Virtualization/Private/VirtualizationManager.h, строка 231 · prototype

```
void UE::Virtualization::FVirtualizationManager::OnUpdateDebugMissChanceFromConsole(const TArray<FString> & Args,FOutputDevice & OutputDevice)
```

[Разбор связанной реализации](symbols-0992.md#sym-991101)

<a id="sym-991154"></a>

## UE::Virtualization::FVirtualizationManager::OnUpdateDebugMissCountFromConsole

Source/Developer/Virtualization/Private/VirtualizationManager.h, строка 232 · prototype

```
void UE::Virtualization::FVirtualizationManager::OnUpdateDebugMissCountFromConsole(const TArray<FString> & Args,FOutputDevice & OutputDevice)
```

[Разбор связанной реализации](symbols-0992.md#sym-991102)

<a id="sym-991155"></a>

## UE::Virtualization::FVirtualizationManager::UpdateBackendDebugState

Source/Developer/Virtualization/Private/VirtualizationManager.h, строка 233 · prototype

```
void UE::Virtualization::FVirtualizationManager::UpdateBackendDebugState()
```

[Разбор связанной реализации](symbols-0992.md#sym-991103)

<a id="sym-991156"></a>

## UE::Virtualization::FVirtualizationManager::ShouldDebugDisablePulling

Source/Developer/Virtualization/Private/VirtualizationManager.h, строка 235 · prototype

```
bool UE::Virtualization::FVirtualizationManager::ShouldDebugDisablePulling(FStringView BackendConfigName) const
```

[Разбор связанной реализации](symbols-0992.md#sym-991104)

<a id="sym-991157"></a>

## UE::Virtualization::FVirtualizationManager::ShouldDebugFailPulling

Source/Developer/Virtualization/Private/VirtualizationManager.h, строка 236 · prototype

```
bool UE::Virtualization::FVirtualizationManager::ShouldDebugFailPulling()
```

[Разбор связанной реализации](symbols-0992.md#sym-991105)

<a id="sym-991158"></a>

## UE::Virtualization::FVirtualizationManager::MountBackends

Source/Developer/Virtualization/Private/VirtualizationManager.h, строка 238 · prototype

```
void UE::Virtualization::FVirtualizationManager::MountBackends(const FConfigFile & ConfigFile)
```

[Разбор связанной реализации](symbols-0992.md#sym-991106)

<a id="sym-991159"></a>

## UE::Virtualization::FVirtualizationManager::ParseHierarchy

Source/Developer/Virtualization/Private/VirtualizationManager.h, строка 239 · prototype

```
void UE::Virtualization::FVirtualizationManager::ParseHierarchy(const FConfigFile & ConfigFile,const TCHAR * GraphName,const TCHAR * HierarchyKey,const TCHAR * LegacyHierarchyKey,const FRegistedFactories & FactoryLookupTable,FBackendArray & PushArray)
```

[Разбор связанной реализации](symbols-0992.md#sym-991107)

<a id="sym-991160"></a>

## UE::Virtualization::FVirtualizationManager::CreateBackend

Source/Developer/Virtualization/Private/VirtualizationManager.h, строка 240 · prototype

```
bool UE::Virtualization::FVirtualizationManager::CreateBackend(const FConfigFile & ConfigFile,const TCHAR * GraphName,const FString & ConfigEntryName,const FRegistedFactories & FactoryLookupTable,FBackendArray & PushArray)
```

[Разбор связанной реализации](symbols-0992.md#sym-991108)

<a id="sym-991161"></a>

## UE::Virtualization::FVirtualizationManager::AddBackend

Source/Developer/Virtualization/Private/VirtualizationManager.h, строка 242 · prototype

```
void UE::Virtualization::FVirtualizationManager::AddBackend(TUniquePtr<IVirtualizationBackend> Backend,FBackendArray & PushArray)
```

[Разбор связанной реализации](symbols-0992.md#sym-991109)

<a id="sym-991162"></a>

## UE::Virtualization::FVirtualizationManager::IsPersistentBackend

Source/Developer/Virtualization/Private/VirtualizationManager.h, строка 244 · prototype

```
bool UE::Virtualization::FVirtualizationManager::IsPersistentBackend(IVirtualizationBackend & Backend)
```

[Разбор связанной реализации](symbols-0992.md#sym-991110)

<a id="sym-991163"></a>

## UE::Virtualization::FVirtualizationManager::CachePayloads

Source/Developer/Virtualization/Private/VirtualizationManager.h, строка 246 · prototype

```
void UE::Virtualization::FVirtualizationManager::CachePayloads(TArrayView<FPushRequest> Requests,const IVirtualizationBackend * BackendSource,IVirtualizationBackend::EPushFlags Flags)
```

[Разбор связанной реализации](symbols-0992.md#sym-991111)

<a id="sym-991164"></a>

## UE::Virtualization::FVirtualizationManager::TryCacheDataToBackend

Source/Developer/Virtualization/Private/VirtualizationManager.h, строка 248 · prototype

```
bool UE::Virtualization::FVirtualizationManager::TryCacheDataToBackend(IVirtualizationBackend & Backend,TArrayView<FPushRequest> Requests,IVirtualizationBackend::EPushFlags Flags)
```

[Разбор связанной реализации](symbols-0992.md#sym-991112)

<a id="sym-991165"></a>

## UE::Virtualization::FVirtualizationManager::TryPushDataToBackend

Source/Developer/Virtualization/Private/VirtualizationManager.h, строка 249 · prototype

```
bool UE::Virtualization::FVirtualizationManager::TryPushDataToBackend(IVirtualizationBackend & Backend,TArrayView<FPushRequest> Requests)
```

[Разбор связанной реализации](symbols-0992.md#sym-991113)

<a id="sym-991166"></a>

## UE::Virtualization::FVirtualizationManager::PullDataFromAllBackends

Source/Developer/Virtualization/Private/VirtualizationManager.h, строка 251 · prototype

```
void UE::Virtualization::FVirtualizationManager::PullDataFromAllBackends(TArrayView<FPullRequest> Requests)
```

[Разбор связанной реализации](symbols-0992.md#sym-991114)

<a id="sym-991167"></a>

## UE::Virtualization::FVirtualizationManager::PullDataFromBackend

Source/Developer/Virtualization/Private/VirtualizationManager.h, строка 252 · prototype

```
void UE::Virtualization::FVirtualizationManager::PullDataFromBackend(IVirtualizationBackend & Backend,TArrayView<FPullRequest> Requests,FText & OutErrors)
```

[Разбор связанной реализации](symbols-0992.md#sym-991115)

<a id="sym-991168"></a>

## UE::Virtualization::FVirtualizationManager::OnPayloadPullError

Source/Developer/Virtualization/Private/VirtualizationManager.h, строка 262 · prototype

```
ErrorHandlingResult UE::Virtualization::FVirtualizationManager::OnPayloadPullError(const FPullRequestCollection & Requests,FStringView BackendErrors) const
```

[Разбор связанной реализации](symbols-0992.md#sym-991116)

<a id="sym-991169"></a>

## UE::Virtualization::FVirtualizationManager::ShouldVirtualizeAsset

Source/Developer/Virtualization/Private/VirtualizationManager.h, строка 264 · prototype

```
bool UE::Virtualization::FVirtualizationManager::ShouldVirtualizeAsset(const UObject * Owner) const
```

[Разбор связанной реализации](symbols-0992.md#sym-991117)

<a id="sym-991170"></a>

## UE::Virtualization::FVirtualizationManager::ShouldVirtualizePackage

Source/Developer/Virtualization/Private/VirtualizationManager.h, строка 277 · prototype

```
bool UE::Virtualization::FVirtualizationManager::ShouldVirtualizePackage(const FPackagePath & PackagePath) const
```

[Разбор связанной реализации](symbols-0992.md#sym-991118)

Комментарий исходника

```
Determines if a package path should be virtualized or not based on any exclusion/inclusion patterns
that might have been set in UVirtualizationFilterSettings.
If the path does not match any pattern set in UVirtualizationFilterSettings then use the default 
FilterMode to determine if the payload should be virtualized or not.

@param PackagePath	The path of the package to check. This can be empty which would indicate that
					a payload is not owned by a specific package.
@return				True if the package should be virtualized and false if the package path is 
					excluded by the projects current filter set up.
```

<a id="sym-991171"></a>

## UE::Virtualization::FVirtualizationManager::ShouldVirtualize

Source/Developer/Virtualization/Private/VirtualizationManager.h, строка 288 · prototype

```
bool UE::Virtualization::FVirtualizationManager::ShouldVirtualize(FStringView Context) const
```

[Разбор связанной реализации](symbols-0992.md#sym-991120)

Комментарий исходника

```
Determines if a package should be virtualized or not based on the given content.
If the context can be turned into a package path then ::ShouldVirtualizePackage 
will be used instead.
If the context is not a package path then we use the default FilterMode to determine
if the payload should be virtualized or not.

@return True if the context should be virtualized and false if not.
```

<a id="sym-991172"></a>

## UE::Virtualization::FVirtualizationManager::ShouldVirtualizeAsDefault

Source/Developer/Virtualization/Private/VirtualizationManager.h, строка 291 · prototype

```
bool UE::Virtualization::FVirtualizationManager::ShouldVirtualizeAsDefault() const
```

[Разбор связанной реализации](symbols-0992.md#sym-991121)

Комментарий исходника

```
Determines if the default filtering behavior is to virtualize a payload or not
```

<a id="sym-991173"></a>

## UE::Virtualization::FVirtualizationManager::ShouldRetryWhenUnattended

Source/Developer/Virtualization/Private/VirtualizationManager.h, строка 294 · prototype

```
bool UE::Virtualization::FVirtualizationManager::ShouldRetryWhenUnattended() const
```

[Разбор связанной реализации](symbols-0992.md#sym-991122)

Комментарий исходника

```
Returns if the process will attempt to retry a failed pull when the process is unattended mode
```

<a id="sym-991174"></a>

## UE::Virtualization::FVirtualizationManager::BroadcastEvent

Source/Developer/Virtualization/Private/VirtualizationManager.h, строка 296 · prototype

```
void UE::Virtualization::FVirtualizationManager::BroadcastEvent(TConstArrayView<FPullRequest> Ids,ENotification Event)
```

[Разбор связанной реализации](symbols-0992.md#sym-991123)

<a id="sym-991175"></a>

## UE::Virtualization::FVirtualizationManager::FRIEND_ENUM_CLASS_FLAGS

Source/Developer/Virtualization/Private/VirtualizationManager.h, строка 316 · prototype

```
UE::Virtualization::FVirtualizationManager::FRIEND_ENUM_CLASS_FLAGS(ECachingPolicy)
```

[Одноимённые определения макроса](macros.md#macro-560)

<a id="sym-991176"></a>

## UE::Virtualization::FVirtualizationManager::GetConnectionHelpUrl

Source/Developer/Virtualization/Private/VirtualizationManager.h, строка 433 · prototype

```
FString UE::Virtualization::FVirtualizationManager::GetConnectionHelpUrl()
```

[Разбор связанной реализации](symbols-0992.md#sym-991126)

Комментарий исходника

```
Temp accessor for backends until we add a better system for connection failure notification. Note that
this is not exposed outside of the module so that we can change/remove this easily in the future.
```

<a id="sym-991177"></a>

## UE::Virtualization::FSemaphore::UE_NONCOPYABLE

Source/Developer/Virtualization/Private/VirtualizationSourceControlBackend.cpp, строка 57 · prototype

```
UE::Virtualization::FSemaphore::UE_NONCOPYABLE(FSemaphore)
```

[Одноимённые определения макроса](macros.md#macro-1969)

<a id="sym-991178"></a>

## UE::Virtualization::FSemaphore::FRIEND_ENUM_CLASS_FLAGS

Source/Developer/Virtualization/Private/VirtualizationSourceControlBackend.cpp, строка 73 · prototype

```
UE::Virtualization::FSemaphore::FRIEND_ENUM_CLASS_FLAGS(EFlags)
```

[Одноимённые определения макроса](macros.md#macro-560)

<a id="sym-991179"></a>

## UE::Virtualization::FSemaphore::FSemaphore

Source/Developer/Virtualization/Private/VirtualizationSourceControlBackend.cpp, строка 75 · prototype

```
UE::Virtualization::FSemaphore::FSemaphore()
```

Явное объявление · строки 75–75

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-991180"></a>

## UE::Virtualization::FSemaphore::FSemaphore

Source/Developer/Virtualization/Private/VirtualizationSourceControlBackend.cpp, строка 76 · function

```
UE::Virtualization::FSemaphore::FSemaphore(int32 InitialCount,EFlags Options)
```

AST · строки 76–82

```
77 Инициализирует — : WaitEvent(EEventMode::ManualReset) , Counter(InitialCount) , DebugCount(0)
81 Записывает в bPrioritizeGameThread значение EnumHasAnyFlags(Options, EFlags::PrioritizeGameThread)
```

<a id="sym-991181"></a>

## UE::Virtualization::FSemaphore::~FSemaphore

Source/Developer/Virtualization/Private/VirtualizationSourceControlBackend.cpp, строка 84 · function

```
UE::Virtualization::FSemaphore::~FSemaphore()
```

AST · строки 84–87

```
86 Вызывает checkf(DebugCount == 0, TEXT("'%d' threads are still waiting on the UE::Virtualization::FSemaphore being destroyed"), DebugCount.load())
```

<a id="sym-991182"></a>

## UE::Virtualization::FSemaphore::Acquire

Source/Developer/Virtualization/Private/VirtualizationSourceControlBackend.cpp, строка 90 · function

```
EAcquireResult UE::Virtualization::FSemaphore::Acquire()
```

AST · строки 90–120

```
92 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(FSemaphore::Acquire)
94 Вызывает CriticalSection.Lock()
95 Операция — DebugCount++
97 Если (bPrioritizeGameThread && IsInGameThread())
99   Возвращает AcquireFromGameThread()
102 Цикл с условием — while (Counter-- <= 0)
104   Операция — Counter++
105   Вызывает WaitEvent->Reset()
107   Вызывает CriticalSection.Unlock()
109   Если (!WaitEvent->Wait())
111     Операция — --DebugCount
112     Возвращает EAcquireResult::EventFailed
114   Вызывает CriticalSection.Lock()
117 Вызывает CriticalSection.Unlock()
119 Возвращает EAcquireResult::Success
```

<a id="sym-991183"></a>

## UE::Virtualization::FSemaphore::Release

Source/Developer/Virtualization/Private/VirtualizationSourceControlBackend.cpp, строка 122 · function

```
void UE::Virtualization::FSemaphore::Release()
```

AST · строки 122–130

```
124 Объявляет — FScopeLock _(&CriticalSection);
126 Операция — Counter++
127 Вызывает WaitEvent->Trigger()
129 Операция — --DebugCount
```

<a id="sym-991184"></a>

## UE::Virtualization::FSemaphore::AcquireFromGameThread

Source/Developer/Virtualization/Private/VirtualizationSourceControlBackend.cpp, строка 134 · function

```
EAcquireResult UE::Virtualization::FSemaphore::AcquireFromGameThread()
```

AST · строки 134–154

```
136 Если (Counter-- > 0)
138   Вызывает CriticalSection.Unlock()
140 Иначе
142   Вызывает WaitEvent->Reset()
144   Вызывает CriticalSection.Unlock()
146   Если (!WaitEvent->Wait())
148     Операция — --DebugCount
149     Возвращает EAcquireResult::EventFailed
153 Возвращает EAcquireResult::Success
```

<a id="sym-991185"></a>

## UE::Virtualization::ENUM_CLASS_FLAGS

Source/Developer/Virtualization/Private/VirtualizationSourceControlBackend.cpp, строка 165 · prototype

```
UE::Virtualization::ENUM_CLASS_FLAGS(FSemaphore::EFlags)
```

[Одноимённые определения макроса](macros.md#macro-508)

<a id="sym-991186"></a>

## UE::Virtualization::FSemaphoreScopeLock::FSemaphoreScopeLock

Source/Developer/Virtualization/Private/VirtualizationSourceControlBackend.cpp, строка 170 · function

```
UE::Virtualization::FSemaphoreScopeLock::FSemaphoreScopeLock(FSemaphore * InSemaphore)
```

AST · строки 170–177

```
171 Инициализирует — : Semaphore(InSemaphore)
173 Если (Semaphore != nullptr)
175   Вызывает Semaphore->Acquire()
```

<a id="sym-991187"></a>

## UE::Virtualization::FSemaphoreScopeLock::~FSemaphoreScopeLock

Source/Developer/Virtualization/Private/VirtualizationSourceControlBackend.cpp, строка 179 · function

```
UE::Virtualization::FSemaphoreScopeLock::~FSemaphoreScopeLock()
```

AST · строки 179–185

```
181 Если (Semaphore != nullptr)
183   Вызывает Semaphore->Release()
```

<a id="sym-991188"></a>

## UE::Virtualization::GetPortFromProvider

Source/Developer/Virtualization/Private/VirtualizationSourceControlBackend.cpp, строка 197 · function

```
FString UE::Virtualization::GetPortFromProvider(ISourceControlProvider * SCCProvider)
```

AST · строки 197–211

```
199 Если (SCCProvider != nullptr)
201   Объявляет — const FString Status = SCCProvider->GetStatusText().ToString();
203   Объявляет — FString Port;
204   Если (FParse::Value(*Status, TEXT("Port:"), Port))
206     Возвращает Port
210 Возвращает FString(TEXT("Unknown"))
```

<a id="sym-991189"></a>

## UE::Virtualization::TrySetupSubmissionSessionDirectory

Source/Developer/Virtualization/Private/VirtualizationSourceControlBackend.cpp, строка 214 · function

```
bool UE::Virtualization::TrySetupSubmissionSessionDirectory(FStringView SessionDirectoryPath,FStringView IgnoreFileName)
```

AST · строки 214–251

```
216 Если (!FPlatformFileManager::Get().GetPlatformFile().CreateDirectoryTree(WriteToString<512>(SessionDirectoryPath).ToString()))
218   Объявляет — TStringBuilder<MAX_SPRINTF> SystemErrorMsg;
219   Вызывает Utils::GetFormattedSystemError(SystemErrorMsg)
221   Вызывает UE_LOGFMT(LogVirtualization, Error, "Failed to create '{SubmissionDir}' due to: {SysError}", SessionDirectoryPath, SystemErrorMsg)
222   Возвращает false
227 Объявляет — TStringBuilder<260> IgnoreFilePath;
228 Вызывает FPathViews::Append(IgnoreFilePath, SessionDirectoryPath, IgnoreFileName)
235 Объявляет — TStringBuilder<512> FileContents;
237 Операция — FileContents << TEXT("# Ignore all files\n*\n\n")
238 Операция — FileContents << TEXT("# Allow.payload files as long as they are the expected 3 directories deep\n!*/*/*/*.upayload\n\n")
240 Если (!FFileHelper::SaveStringToFile(FileContents, IgnoreFilePath.ToString()))
242   Объявляет — TStringBuilder<MAX_SPRINTF> SystemErrorMsg;
243   Вызывает Utils::GetFormattedSystemError(SystemErrorMsg)
245   Вызывает UE_LOGFMT(LogVirtualization, Error, "Failed to create '{IgnoreFile}' due to: {SysError}", IgnoreFilePath, SystemErrorMsg)
246   Возвращает false
250 Возвращает true
```

<a id="sym-991190"></a>

## UE::Virtualization::CreateDescription

Source/Developer/Virtualization/Private/VirtualizationSourceControlBackend.cpp, строка 254 · function

```
void UE::Virtualization::CreateDescription(const FString & ProjectName,TArrayView<const FPushRequest * > & FileRequests,TStringBuilder<512> & OutDescription)
```

AST · строки 254–275

```
257 Операция — OutDescription << TEXT("Submitted for project: ")
258 Операция — OutDescription << ProjectName
260 Объявляет — bool bInitialNewline = false;
262 Перебор — for (const FPushRequest* Request : FileRequests)
264   Если (!Request->GetContext().IsEmpty())
266     Если (!bInitialNewline)
268       Операция — OutDescription << TEXT("\n")
269       Записывает в bInitialNewline значение true
272     Операция — OutDescription << TEXT("\n") << Request->GetIdentifier() << "\t: " << Request->GetContext()
```

<a id="sym-991191"></a>

## UE::Virtualization::GetDepotPathStates

Source/Developer/Virtualization/Private/VirtualizationSourceControlBackend.cpp, строка 277 · function

```
ECommandResult::Type UE::Virtualization::GetDepotPathStates(ISourceControlProvider & SCCProvider,const TArray<FString> & DepotPaths,TArray<FSourceControlStateRef> & OutStates)
```

AST · строки 277–289

```
279 Объявляет — TSharedRef<FUpdateStatus, ESPMode::ThreadSafe> UpdateOperation = ISourceControlOperation::Create<FUpdateStatus>();
280 Вызывает UpdateOperation->SetRequireDirPathEndWithSeparator(true)
282 Объявляет — ECommandResult::Type Result = SCCProvider.Execute(UpdateOperation, DepotPaths);
283 Если (Result != ECommandResult::Succeeded)
285   Возвращает Result
288 Возвращает SCCProvider.GetState(DepotPaths, OutStates, EStateCacheUsage::Use)
```

<a id="sym-991192"></a>

## UE::Virtualization::ShouldRetryOperation

Source/Developer/Virtualization/Private/VirtualizationSourceControlBackend.cpp, строка 300 · function

```
bool UE::Virtualization::ShouldRetryOperation(const FSourceControlResultInfo & ResultInfo)
```

AST · строки 300–317

```
302 Если (ResultInfo.ErrorMessages.IsEmpty())
304   Возвращает true
308 Перебор — for (const FText& ErrorTest : ResultInfo.ErrorMessages)
310   Если (ErrorTest.ToString().Find(" - no such file(s).") == INDEX_NONE)
312     Возвращает true
316 Возвращает false
```

<a id="sym-991193"></a>

## UE::Virtualization::FSourceControlBackend::FSourceControlBackend

Source/Developer/Virtualization/Private/VirtualizationSourceControlBackend.cpp, строка 319 · function

```
UE::Virtualization::FSourceControlBackend::FSourceControlBackend(FStringView ProjectName,FStringView ConfigName,FStringView InDebugName)
```

AST · строки 319–323

```
320 Инициализирует — : IVirtualizationBackend(ConfigName, InDebugName, EOperations::Push | EOperations::Pull) , ProjectName(ProjectName)
322 Пустое тело функции.
```

<a id="sym-991194"></a>

## UE::Virtualization::FSourceControlBackend::Initialize

Source/Developer/Virtualization/Private/VirtualizationSourceControlBackend.cpp, строка 325 · function

```
bool UE::Virtualization::FSourceControlBackend::Initialize(const FString & ConfigEntry)
```

AST · строки 325–335

```
327 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(FSourceControlBackend::Initialize)
329 Если (!TryApplySettingsFromConfigFiles(ConfigEntry))
331   Возвращает false
334 Возвращает true
```

<a id="sym-991195"></a>

## UE::Virtualization::FSourceControlBackend::OnConnect

Source/Developer/Virtualization/Private/VirtualizationSourceControlBackend.cpp, строка 337 · function

```
IVirtualizationBackend::EConnectionStatus UE::Virtualization::FSourceControlBackend::OnConnect()
```

AST с фрагментами · строки 337–452

```
339 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(FSourceControlBackend::OnConnect)
341 Объявляет — FScopedSlowTask SlowTask(1.0f, LOCTEXT("OnConnect", "Connecting to virtualized asset revision control backend..."));
342 Вызывает SlowTask.EnterProgressFrame(1.0f)
343 Вызывает SlowTask.ForceRefresh()
352 Объявляет — TSharedPtr<IPlugin> P4Plugin = IPluginManager::Get().FindPlugin("PerforceSourceControl");
353 Если (!P4Plugin)
355   Вызывает UE_LOGF(LogVirtualization, Error, "[%ls] Failed to find the 'PerforceSourceControl' plugin", *GetDebugName())
356   Возвращает IVirtualizationBackend::EConnectionStatus::Error
359 Если (!P4Plugin->IsEnabled())
361   Вызывает UE_LOGF(LogVirtualization, Error, "[%ls] The 'PerforceSourceControl' plugin is disabled for this target", *GetDebugName())
362   Возвращает IVirtualizationBackend::EConnectionStatus::Error
365 Объявляет — FString Port = ServerAddress;
366 Объявляет — FString UserName;
368 Объявляет — bool bSaveSettings = false;
371 Объявляет — int32 Attempts = 0;
372 Объявляет — double TotalConnectionTime = 0.0;
374 Цикл с условием — while (true)
376   Объявляет — const double ConnectionStartTime = FPlatformTime::Seconds();
382   Объявляет — FText ErrorMessage;
383   Объявляет — IVirtualizationBackend::EConnectionStatus ConnectionResult = OnConnectInternal(Port, UserName, bSaveSettings, ErrorMessage);
386   Операция — Attempts++
387   Обновляет TotalConnectionTime операцией += с FPlatformTime::Seconds() - ConnectionStartTime
389   Если (ConnectionResult == IVirtualizationBackend::EConnectionStatus::Connected)
391     Если (bSaveSettings)
393       Вызывает check(::IsInGameThread())
394       Вызывает GConfig->Flush(false, SourceControlHelpers::GetSettingsIni())
398     Объявляет — TArray<FAnalyticsEventAttribute> Attributes;
399     Вызывает Attributes.Reserve(4)
401     Вызывает Attributes.Add({ TEXT("Connected"), true })
402     Вызывает Attributes.Add({ TEXT("Attempts"), Attempts })
403     Вызывает Attributes.Add({ TEXT("TotalConnectionTime"), TotalConnectionTime })
404     Вызывает Attributes.Add({ TEXT("Interactive"), Utils::IsProcessInteractive() })
406     Вызывает GetAnalyticsRecordEvent().Broadcast(TEXT("Editor.VA.SourceControlOnConnect"), Attributes, EAnalyticsFlags::None)
409     Возвращает IVirtualizationBackend::EConnectionStatus::Connected
412   Ветка препроцессора — #if UE_VA_WITH_SLATE
416     Если (bUseRetryConnectionDialog && bUseLocalIniFileSettings && Utils::IsProcessInteractive())
418       Объявляет — SRevisionControlConnectionDialog::FResult DialogResult = SRevisionControlConnectionDialog::RunDialog( TEXT("Perforce"), TEXT("PerforceSourceControl.VirtualizationSettings"), Port, UserName, ErrorMessage);
425       Объявляет — TArray<FAnalyticsEventAttribute> Attributes;
426       Вызывает Attributes.Add({ TEXT("UserSelection"), DialogResult.bShouldRetry ? TEXT("Retry") : TEXT("Skip") })
429       Объявляет — const EAnalyticsFlags Flags = DialogResult.bShouldRetry ? EAnalyticsFlags::None : EAnalyticsFlags::Flush;
431       Вызывает GetAnalyticsRecordEvent().Broadcast(TEXT("Editor.VA.SourceControlLoginFail"), Attributes, EAnalyticsFlags::None)
434       Если (!DialogResult.bShouldRetry)
437         Вызывает OnConnectionError(ErrorMessage)
438         Возвращает IVirtualizationBackend::EConnectionStatus::Error
441       Записывает в Port значение DialogResult.Port
442       Записывает в UserName значение DialogResult.UserName
443       Записывает в bSaveSettings значение true
445     Фрагмент с неоднозначным синтаксисом — else
448   Вызывает OnConnectionError(ErrorMessage)
449   Возвращает IVirtualizationBackend::EConnectionStatus::Error
```

<a id="sym-991196"></a>

## UE::Virtualization::FSourceControlBackend::OnConnectInternal

Source/Developer/Virtualization/Private/VirtualizationSourceControlBackend.cpp, строка 455 · function

```
IVirtualizationBackend::EConnectionStatus UE::Virtualization::FSourceControlBackend::OnConnectInternal(FString & InOutPort,FString & InOutUsername,bool bSaveConnectionSettings,FText & OutErrorMessage)
```

Текст тела в диапазоне Ctags · строки 455–556

```
458 Строка реализации — FSourceControlInitSettings SCCSettings(FSourceControlInitSettings::EBehavior::OverrideExisting);
460 Строка реализации — FSourceControlInitSettings::EConfigBehavior IniBehavior = bSaveConnectionSettings	? FSourceControlInitSettings::EConfigBehavior::ReadWrite
461 Строка реализации — : FSourceControlInitSettings::EConfigBehavior::ReadOnly;
463 Условие в исходнике — if (!bUseLocalIniFileSettings)
465 Строка реализации — IniBehavior = FSourceControlInitSettings::EConfigBehavior::None;
468 Строка реализации — SCCSettings.SetConfigBehavior(IniBehavior);
470 Условие в исходнике — if (!InOutPort.IsEmpty())
472 Строка реализации — SCCSettings.AddSetting(TEXT("P4Port"), InOutPort);
475 Условие в исходнике — if (!InOutUsername.IsEmpty())
477 Строка реализации — SCCSettings.AddSetting(TEXT("P4User"), InOutUsername);
481 Строка реализации — SCCSettings.AddSetting(TEXT("P4Client"), TEXT(""));
483 Строка реализации — SCCProvider = ISourceControlModule::Get().CreateProvider(FName("Perforce"), TEXT("Virtualization"), SCCSettings);
484 Условие в исходнике — if (!SCCProvider.IsValid())
486 Строка реализации — UE_LOGF(LogVirtualization, Error, "[%ls] Failed to create a perforce revision control provider", *GetDebugName());
487 Возвращает — return IVirtualizationBackend::EConnectionStatus::Error;
490 Строка реализации — const ISourceControlProvider::EInitFlags InitOptions =	ISourceControlProvider::EInitFlags::AttemptConnection |
491 Строка реализации — ISourceControlProvider::EInitFlags::SuppressErrorLogging;
493 Строка реализации — ISourceControlProvider::FInitResult Result = SCCProvider->Init(InitOptions);
495 Условие в исходнике — if (FString* Value = Result.ConnectionSettings.Find(ISourceControlProvider::EStatus::Port))
497 Строка реализации — InOutPort = *Value;
500 Условие в исходнике — if (FString* Value = Result.ConnectionSettings.Find(ISourceControlProvider::EStatus::User))
502 Строка реализации — InOutUsername = *Value;
505 Условие в исходнике — if (!Result.bIsAvailable)
507 Строка реализации — FTextBuilder MsgBuilder;
508 Условие в исходнике — if (!Result.Errors.ErrorMessage.IsEmpty())
510 Строка реализации — MsgBuilder.AppendLine(Result.Errors.ErrorMessage);
513 Цикл — for (const FText& Error : Result.Errors.AdditionalErrors)
515 Строка реализации — MsgBuilder.AppendLine(Error);
518 Строка реализации — OutErrorMessage = MsgBuilder.ToText();
520 Возвращает — return IVirtualizationBackend::EConnectionStatus::Error;
525 Строка реализации — const FString PayloadMetaInfoPath = WriteToString<512>(DepotPathRoot, TEXT("payload_metainfo.txt")).ToString();
527 Строка реализации — FSharedBuffer MetaInfoBuffer;
529 Директива препроцессора — #if IS_SOURCE_CONTROL_THREAD_SAFE
530 Строка реализации — TSharedRef<FDownloadFile, ESPMode::ThreadSafe> DownloadCommand = ISourceControlOperation::Create<FDownloadFile>();
531 Условие в исходнике — if (SCCProvider->Execute(DownloadCommand, PayloadMetaInfoPath, EConcurrency::Synchronous) != ECommandResult::Succeeded)
533 Директива препроцессора — #else
534 Строка реализации — TSharedRef<FDownloadFile, ESPMode::ThreadSafe> DownloadCommand = ISourceControlOperation::Create<FDownloadFile>();
535 Условие в исходнике — if (SCCProvider->TryToDownloadFileFromBackgroundThread(DownloadCommand, PayloadMetaInfoPath))
537 Директива препроцессора — #endif //IS_SOURCE_CONTROL_THREAD_SAFE
539 Строка реализации — MetaInfoBuffer = DownloadCommand->GetFileData(PayloadMetaInfoPath);
542 Условие в исходнике — if (MetaInfoBuffer.IsNull())
544 Строка реализации — OutErrorMessage = FText::Format(LOCTEXT("FailedMetaInfo", "Failed to find '{0}' on server '{1}'\nThe revision control backend will be unable to pull payloads, is your revision control config set up correctly?"),
545 Строка реализации — FText::FromString(PayloadMetaInfoPath),
546 Строка реализации — FText::FromString(GetPortFromProvider(SCCProvider.Get())));
548 Возвращает — return IVirtualizationBackend::EConnectionStatus::Error;
555 Возвращает — return IVirtualizationBackend::EConnectionStatus::Connected;
```

<a id="sym-991197"></a>

## UE::Virtualization::FSourceControlBackend::PullData

Source/Developer/Virtualization/Private/VirtualizationSourceControlBackend.cpp, строка 558 · function

```
bool UE::Virtualization::FSourceControlBackend::PullData(TArrayView<FPullRequest> Requests,EPullFlags Flags,FText & OutErrors)
```

AST · строки 558–661

```
560 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(FSourceControlBackend::PullData)
562 Объявляет — TArray<FString> DepotPaths;
563 Вызывает DepotPaths.Reserve(Requests.Num())
565 Перебор — for (FPullRequest& Request : Requests)
567   Объявляет — TStringBuilder<512> DepotPath;
568   Вызывает CreateDepotPath(Request.GetIdentifier(), DepotPath)
570   Вызывает DepotPaths.Add(DepotPath.ToString())
576 Объявляет — FSemaphoreScopeLock _(ConcurrentConnectionLimit.Get());
578 Объявляет — int32 Retries = 0;
580 Объявляет — bool bConnectionFailed = false;
584 Если (RetryCount <= 0)
586   Вызывает UE_LOGF(LogVirtualization, Warning, "[%ls] Retry count is set to 0, no attempts can be made!", *GetDebugName())
587   Возвращает false
590 Цикл с условием — while (true)
593   Если (Retries != 0)
595     Вызывает UE_LOGF(LogVirtualization, Warning, "[%ls] Failed to pull payloads! Attempt (%d/%d) retrying in %d(ms)...", *GetDebugName(), Retries, RetryCount, RetryWaitTimeMS)
596     Вызывает FPlatformProcess::SleepNoStats(static_cast<float>(RetryWaitTimeMS) * 0.001f)
599   Объявляет — TSharedRef<FDownloadFile> DownloadCommand = ISourceControlOperation::Create<FDownloadFile>();
600   Вызывает DownloadCommand->SetEnableErrorLogging(false)
602   Ветка препроцессора — #if IS_SOURCE_CONTROL_THREAD_SAFE
603     Объявляет — const bool bOperationSuccess = SCCProvider->Execute(DownloadCommand, DepotPaths, EConcurrency::Synchronous) == ECommandResult::Succeeded;
604     Ветка препроцессора — #else
605       Объявляет — const bool bOperationSuccess = SCCProvider->TryToDownloadFileFromBackgroundThread(DownloadCommand, DepotPaths);
610   Цикл — for (int32 Index = 0; Index < Requests.Num(); ++Index)
613     Объявляет — FSharedBuffer Buffer = DownloadCommand->GetFileData(DepotPaths[Index]);
614     Если (!Buffer.IsNull())
616       Вызывает Requests[Index].SetPayload(FCompressedBuffer::FromCompressed(Buffer))
620   Если (bOperationSuccess)
622     Возвращает true
627   Если (Retries == 0 && !ShouldRetryOperation(DownloadCommand->GetResultInfo()))
629     Возвращает false
632   Если (++Retries >= RetryCount)
634     Вызывает UE_LOGF(LogVirtualization, Warning, "[%ls] Failed to pull payloads! Attempt (%d/%d)", *GetDebugName(), Retries, RetryCount)
636     Объявляет — FTextBuilder ErrorBuilder;
637     Если (DownloadCommand->GetResultInfo().DidConnectionFail())
639       Объявляет — TMap<ISourceControlProvider::EStatus, FString> SCPStatus = SCCProvider->GetStatus();
641       Объявляет — FText ErrorMsg = FText::Format(LOCTEXT("VA_SCP", "Failed to connect to perforce server '{0}' with username '{1}'"), FText::FromString(SCPStatus[ISourceControlProvider::EStatus::Port]), FText::FromString(SCPStatus[ISourceControlProvider::EStatus::User]));
645       Вызывает ErrorBuilder.AppendLine(ErrorMsg)
648     Перебор — for (const FText& ErrorMsg : DownloadCommand->GetResultInfo().ErrorMessages)
650       Вызывает ErrorBuilder.AppendLine(ErrorMsg)
653     Если (!ErrorBuilder.IsEmpty())
655       Записывает в OutErrors значение ErrorBuilder.ToText()
658     Возвращает false
```

<a id="sym-991198"></a>

## UE::Virtualization::FSourceControlBackend::DoesPayloadExist

Source/Developer/Virtualization/Private/VirtualizationSourceControlBackend.cpp, строка 663 · function

```
bool UE::Virtualization::FSourceControlBackend::DoesPayloadExist(const FIoHash & Id)
```

AST · строки 663–676

```
665 Объявляет — TArray<bool> Result;
667 Если (FSourceControlBackend::DoPayloadsExist(MakeArrayView<const FIoHash>(&Id, 1), Result))
669   Вызывает check(Result.Num() == 1)
670   Возвращает Result[0]
672 Иначе
674   Возвращает false
```

<a id="sym-991199"></a>

## UE::Virtualization::FSourceControlBackend::PushData

Source/Developer/Virtualization/Private/VirtualizationSourceControlBackend.cpp, строка 678 · function

```
bool UE::Virtualization::FSourceControlBackend::PushData(TArrayView<FPushRequest> Requests,EPushFlags Flags)
```

AST с фрагментами · строки 678–1018

```
680 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(FSourceControlBackend::PushData)
685 Объявляет — FSemaphoreScopeLock _(ConcurrentConnectionLimit.Get());
692 Объявляет — TMap<FIoHash, FPushResult> PayloadStatusMap;
693 Вызывает PayloadStatusMap.Reserve(Requests.Num())
695 Объявляет — TArray<const FPushRequest*> UniqueRequests;
696 Вызывает UniqueRequests.Reserve(Requests.Num())
699 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(FSourceControlBackend::PushData::FindUniquePayloads)
701 Перебор — for (const FPushRequest& Request : Requests)
703   Если (!PayloadStatusMap.Contains(Request.GetIdentifier()))
705     Вызывает PayloadStatusMap.Add(Request.GetIdentifier(), FPushResult::GetAsError())
706     Вызывает UniqueRequests.Add(&Request)
710 Вызывает UE_LOGF(LogVirtualization, Log, "[%ls] Found %d unique payload(s)", *GetDebugName(), UniqueRequests.Num())
713 Объявляет — TArray<const FPushRequest*> RequestsToPush;
714 Вызывает RequestsToPush.Reserve(UniqueRequests.Num())
722 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(FSourceControlBackend::PushData::CheckIfPayloadsAlreadyExist)
724 Объявляет — const int32 NumBatches = FMath::DivideAndRoundUp<int32>(UniqueRequests.Num(), MaxBatchCount);
726 Объявляет — TArray<FIoHash> PayloadIdentifiers;
727 Вызывает PayloadIdentifiers.Reserve(MaxBatchCount)
729 Объявляет — TArray<bool> PayloadResults;
730 Вызывает PayloadResults.Reserve(MaxBatchCount)
732 Цикл — for (int32 BatchIndex = 0; BatchIndex < NumBatches; ++BatchIndex)
734   Вызывает PayloadIdentifiers.Reset(0)
735   Вызывает PayloadResults.Reset(0)
737   Объявляет — const int32 BatchStart = BatchIndex * MaxBatchCount;
738   Объявляет — const int32 BatchEnd = FMath::Min((BatchIndex + 1) * MaxBatchCount, UniqueRequests.Num());
740   Цикл — for (int32 ReqIndex = BatchStart; ReqIndex < BatchEnd; ++ReqIndex)
742     Вызывает PayloadIdentifiers.Add(UniqueRequests[ReqIndex]->GetIdentifier())
745   Если (!DoPayloadsExist(PayloadIdentifiers, PayloadResults))
747     Вызывает UE_LOGF(LogVirtualization, Error, "[%ls] Failed to find the current file state for payloads", *GetDebugName())
748     Возвращает false
751   Вызывает check(PayloadIdentifiers.Num() == PayloadResults.Num())
753   Цикл — for (int32 Index = 0; Index < PayloadResults.Num(); ++Index)
755     Объявляет — const FPushRequest* Request = UniqueRequests[BatchStart + Index];
757     Если (PayloadResults[Index])
759       Записывает в PayloadStatusMap[Request->GetIdentifier()] значение FPushResult::GetAsAlreadyExists()
761     Иначе
763       Вызывает RequestsToPush.Add(Request)
769 Вызывает UE_LOGF(LogVirtualization, Log, "[%ls] Determined that %d payload(s) require submission to revision control", *GetDebugName(), RequestsToPush.Num())
771 Если (RequestsToPush.IsEmpty())
773   Перебор — for (FPushRequest& Request : Requests)
775     Вызывает Request.SetResult(PayloadStatusMap[Request.GetIdentifier()])
778   Возвращает true
791 Объявляет — const FGuid SessionGuid = FGuid::NewGuid();
793 Вызывает UE_LOGF(LogVirtualization, Log, "[%ls] Started payload submission session '%ls' for '%d' payload(s)", *GetDebugName(), *LexToString(SessionGuid), RequestsToPush.Num())
795 Объявляет — TStringBuilder<260> SessionDirectory;
796 Вызывает FPathViews::Append(SessionDirectory, SubmissionRootDir, SessionGuid)
798 Если (!TrySetupSubmissionSessionDirectory(SessionDirectory, IgnoreFileName))
800   Вызывает UE_LOGF(LogVirtualization, Error, "[%ls] Failed to setup the directory to submit payloads from", *GetDebugName())
801   Возвращает false
804 Вызывает UE_LOGF(LogVirtualization, Log, "[%ls] Created directory '%ls' to submit payloads from", *GetDebugName(), SessionDirectory.ToString())
806 Операция — ON_SCOPE_EXIT { // Clean up the payload file from disk and the temp directories, but we do not need to give errors if any of these operations fail. IFileManager::Get().DeleteDirectory(SessionDirectory.ToString(), false, true); }
812 Объявляет — TStringBuilder<64> WorkspaceName;
813 Операция — WorkspaceName << TEXT("VASubmission-") << SessionGuid
817 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(FSourceControlBackend::PushData::CreateWorkspace)
818 Объявляет — TSharedRef<FCreateWorkspace> CreateWorkspaceCommand = ISourceControlOperation::Create<FCreateWorkspace>(WorkspaceName, SessionDirectory);
820 Если (ClientStream.IsEmpty())
822   Объявляет — TStringBuilder<512> DepotMapping;
823   Операция — DepotMapping << DepotPathRoot << TEXT("...")
825   Объявляет — TStringBuilder<128> ClientMapping;
826   Операция — ClientMapping << TEXT("//") << WorkspaceName << TEXT("/...")
828   Вызывает CreateWorkspaceCommand->AddNativeClientViewMapping(DepotMapping, ClientMapping)
830 Иначе
832   Вызывает CreateWorkspaceCommand->SetStream(ClientStream)
835 Если (bUsePartitionedClient)
837   Вызывает CreateWorkspaceCommand->SetType(FCreateWorkspace::EType::Partitioned)
840 Вызывает CreateWorkspaceCommand->SetDescription(TEXT("This workspace was auto generated when submitting virtualized payloads to revision control"))
842 Если (SCCProvider->Execute(CreateWorkspaceCommand) != ECommandResult::Succeeded)
844   Вызывает UE_LOGF(LogVirtualization, Error, "[%ls] Failed to create temp workspace '%ls' to use for payload submission", *GetDebugName(), WorkspaceName.ToString())
848   Возвращает false
852 Операция — ON_SCOPE_EXIT { // Remove the temp workspace mapping if (SCCProvider->Execute(ISourceControlOperation::Create<FDeleteWorkspace>(WorkspaceName)) != ECommandResult::Succeeded) { UE_LOGF(LogVirtualization, Warning, "[%ls] Failed to remove temp workspace '%ls' please delete manually", *GetDebugName(), WorkspaceName.ToString()); } }
861 Объявляет — FString OriginalWorkspace;
863 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(FSourceControlBackend::PushData::SwitchWorkspace)
865 Объявляет — FSourceControlResultInfo SwitchToNewWorkspaceInfo;
866 Если (SCCProvider->SwitchWorkspace(WorkspaceName, SwitchToNewWorkspaceInfo, &OriginalWorkspace) != ECommandResult::Succeeded)
868   Вызывает UE_LOGF(LogVirtualization, Error, "[%ls] Failed to switch to temp workspace '%ls' when trying to submit payloads", *GetDebugName(), WorkspaceName.ToString())
872   Возвращает false
876 Операция — ON_SCOPE_EXIT { FSourceControlResultInfo SwitchToOldWorkspaceInfo; if (SCCProvider->SwitchWorkspace(OriginalWorkspace, SwitchToOldWorkspaceInfo, nullptr) != ECommandResult::Succeeded) { UE_LOGF(LogVirtualization, Error, "[%ls] Failed to restore the original workspace '%ls'", *GetDebugName(), *OriginalWorkspace); } }
885 Объявляет — const int32 NumBatches = FMath::DivideAndRoundUp<int32>(RequestsToPush.Num(), MaxBatchCount);
887 Вызывает UE_LOGF(LogVirtualization, Log, "[%ls] Splitting the submission into '%d' batches", *GetDebugName(), NumBatches)
889 Цикл — for (int32 BatchIndex = 0; BatchIndex < NumBatches; ++BatchIndex)
891   Вызывает UE_LOGF(LogVirtualization, Log, "[%ls] Processing batch %d/%d...", *GetDebugName(), BatchIndex + 1, NumBatches)
893   Объявляет — const int32 BatchStart = BatchIndex * MaxBatchCount;
894   Объявляет — const int32 BatchEnd = FMath::Min((BatchIndex + 1) * MaxBatchCount, RequestsToPush.Num());
896   Объявляет — TArrayView<const FPushRequest*> RequestBatch(&RequestsToPush[BatchStart], BatchEnd - BatchStart);
898   Объявляет — TArray<FString> FilesToSubmit;
899   Вызывает FilesToSubmit.Reserve(RequestBatch.Num())
904   Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(FSourceControlBackend::PushData::CreateFiles)
906   Перебор — for (const FPushRequest* Request : RequestBatch)
908     Вызывает check(Request != nullptr)
910     Объявляет — TStringBuilder<52> LocalPayloadPath;
911     Вызывает Utils::PayloadIdToPath(Request->GetIdentifier(), LocalPayloadPath)
913     Объявляет — TStringBuilder<260> PayloadFilePath;
914     Вызывает FPathViews::Append(PayloadFilePath, SessionDirectory, LocalPayloadPath)
916     Вызывает UE_LOGF(LogVirtualization, Verbose, "[%ls] Writing payload to '%ls' for submission", *GetDebugName(), PayloadFilePath.ToString())
918     Объявляет — FCompressedBuffer Payload = Request->GetPayload();
919     Если (Payload.IsNull())
921       Вызывает UE_LOGF(LogVirtualization, Error, "[%ls] Failed to acquire payload '%ls' contents to '%ls' for writing", *GetDebugName(), *LexToString(Request->GetIdentifier()), PayloadFilePath.ToString())
926       Возвращает false
929     Объявляет — TUniquePtr<FArchive> FileAr(IFileManager::Get().CreateFileWriter(PayloadFilePath.ToString()));
930     Если (!FileAr)
932       Объявляет — TStringBuilder<MAX_SPRINTF> SystemErrorMsg;
933       Вызывает Utils::GetFormattedSystemError(SystemErrorMsg)
935       Вызывает UE_LOGF(LogVirtualization, Error, "[%ls] Failed to write payload '%ls' contents to '%ls' due to system error: %ls", *GetDebugName(), *LexToString(Request->GetIdentifier()), PayloadFilePath.ToString(), SystemErrorMsg.ToString())
941       Возвращает false
944     Вызывает Payload.Save(*FileAr)
946     Если (!FileAr->Close())
948       Объявляет — TStringBuilder<MAX_SPRINTF> SystemErrorMsg;
949       Вызывает Utils::GetFormattedSystemError(SystemErrorMsg)
951       Вызывает UE_LOGF(LogVirtualization, Error, "[%ls] Failed to write payload '%ls' contents to '%ls' due to system error: %ls", *GetDebugName(), *LexToString(Request->GetIdentifier()), *PayloadFilePath, SystemErrorMsg. ToString())
958       Возвращает false
961     Вызывает FilesToSubmit.Emplace(MoveTemp(PayloadFilePath))
965   Вызывает check(RequestBatch.Num() == FilesToSubmit.Num())
968   Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(FSourceControlBackend::PushData::AddFiles)
970   Если (SCCProvider->Execute(ISourceControlOperation::Create<FMarkForAdd>(), FilesToSubmit) != ECommandResult::Succeeded)
972     Вызывает UE_LOGF(LogVirtualization, Error, "[%ls] Failed to mark the payload file for Add in revision control", *GetDebugName())
973     Возвращает false
979   Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(FSourceControlBackend::PushData::SubmitFiles)
981   Объявляет — TSharedRef<FCheckIn, ESPMode::ThreadSafe> CheckInOperation = ISourceControlOperation::Create<FCheckIn>();
983   Объявляет — TStringBuilder<512> Description;
984   Вызывает CreateDescription(ProjectName, RequestBatch, Description)
986   Вызывает CheckInOperation->SetDescription(FText::FromString(Description.ToString()))
988   Если (SCCProvider->Execute(CheckInOperation, FilesToSubmit) != ECommandResult::Succeeded)
990     Вызывает UE_LOGF(LogVirtualization, Error, "[%ls] Failed to submit the payload file(s) to revision control", *GetDebugName())
991     Возвращает false
995   Перебор — for (const FPushRequest* Request : RequestBatch)
997     Записывает в PayloadStatusMap[Request->GetIdentifier()] значение FPushResult::GetAsPushed()
1001   Перебор — for (const FString& FilePath : FilesToSubmit)
1003     Объявляет — const bool bRequireExists = false;
1004     Объявляет — const bool bEvenReadOnly = true;
1005     Объявляет — const bool bQuiet = false;
1007     Вызывает IFileManager::Get().Delete(*FilePath, bRequireExists, bEvenReadOnly, bQuiet)
1012 Перебор — for (FPushRequest& Request : Requests)
1014   Вызывает Request.SetResult(PayloadStatusMap[Request.GetIdentifier()])
1017 Возвращает true
```

<a id="sym-991200"></a>

## UE::Virtualization::FSourceControlBackend::DoPayloadsExist

Source/Developer/Virtualization/Private/VirtualizationSourceControlBackend.cpp, строка 1020 · function

```
bool UE::Virtualization::FSourceControlBackend::DoPayloadsExist(TArrayView<const FIoHash> PayloadIds,TArray<bool> & OutResults)
```

AST · строки 1020–1059

```
1022 Объявляет — TArray<FString> DepotPaths;
1023 Вызывает DepotPaths.Reserve(PayloadIds.Num())
1025 Объявляет — TArray<FSourceControlStateRef> PathStates;
1027 Перебор — for (const FIoHash& PayloadId : PayloadIds)
1029   Если (!PayloadId.IsZero())
1031     Объявляет — TStringBuilder<52> LocalPayloadPath;
1032     Вызывает Utils::PayloadIdToPath(PayloadId, LocalPayloadPath)
1034     Вызывает DepotPaths.Emplace(WriteToString<512>(DepotPathRoot, LocalPayloadPath))
1038 Объявляет — ECommandResult::Type Result = GetDepotPathStates(*SCCProvider, DepotPaths, PathStates);
1039 Если (Result != ECommandResult::Type::Succeeded)
1041   Вызывает UE_LOGF(LogVirtualization, Error, "[%ls] Failed to query the state of files in the revision control depot", *GetDebugName())
1042   Возвращает false
1045 Вызывает check(DepotPaths.Num() == PathStates.Num())
1047 Вызывает OutResults.SetNum(PayloadIds.Num())
1049 Объявляет — int32 StatusIndex = 0;
1050 Цикл — for (int32 Index = 0; Index < PayloadIds.Num(); ++Index)
1052   Если (!PayloadIds[Index].IsZero())
1054     Записывает в OutResults[Index] значение PathStates[StatusIndex++]->IsSourceControlled()
1058 Возвращает true
```

<a id="sym-991201"></a>

## UE::Virtualization::FSourceControlBackend::TryApplySettingsFromConfigFiles

Source/Developer/Virtualization/Private/VirtualizationSourceControlBackend.cpp, строка 1061 · function

```
bool UE::Virtualization::FSourceControlBackend::TryApplySettingsFromConfigFiles(const FString & ConfigEntry)
```

AST · строки 1061–1221

```
1065 Вызывает FParse::Value(*ConfigEntry, TEXT("ClientStream="), ClientStream)
1066 Если (!ClientStream.IsEmpty())
1068   Вызывает UE_LOGF(LogVirtualization, Log, "[%ls] Using client stream: '%ls'", *GetDebugName(), *ClientStream)
1070 Иначе
1072   Вызывает UE_LOGF(LogVirtualization, Log, "[%ls] Not using client stream", *GetDebugName())
1078 Если (FParse::Value(*ConfigEntry, TEXT("DepotRoot="), DepotPathRoot))
1080   Вызывает UE_LOGF(LogVirtualization, Warning, "[%ls] Entry 'DepotRoot' is deprecated, replace with 'DepotPath'", *GetDebugName())
1082 Иначе
1084   Вызывает FParse::Value(*ConfigEntry, TEXT("DepotPath="), DepotPathRoot)
1087 Если (DepotPathRoot.IsEmpty())
1089   Записывает в DepotPathRoot значение ClientStream
1092 Если (DepotPathRoot.IsEmpty())
1094   Вызывает UE_LOGF(LogVirtualization, Error, "[%ls] 'DepotPath' was not found in the config file!", *GetDebugName())
1095   Возвращает false
1098 Если (!DepotPathRoot.EndsWith(TEXT("/")))
1100   Вызывает DepotPathRoot.AppendChar(TEXT('/'))
1105 Вызывает FParse::Value(*ConfigEntry, TEXT("Server="), ServerAddress)
1107 Если (!ServerAddress.IsEmpty())
1109   Вызывает UE_LOGF(LogVirtualization, Log, "[%ls] Using server address: '%ls'", *GetDebugName(), *ServerAddress)
1111 Иначе
1113   Вызывает UE_LOGF(LogVirtualization, Log, "[%ls] Will connect to the default server address", *GetDebugName())
1119 Вызывает FParse::Bool(*ConfigEntry, TEXT("UsePartitionedClient="), bUsePartitionedClient)
1120 Вызывает UE_LOGF(LogVirtualization, Log, "[%ls] Using partitioned clients: '%ls'", *GetDebugName(), bUsePartitionedClient ? TEXT("true") : TEXT("false"))
1125 Объявляет — int32 RetryCountIniFile = INDEX_NONE;
1126 Если (FParse::Value(*ConfigEntry, TEXT("RetryCount="), RetryCountIniFile))
1128   Записывает в RetryCount значение RetryCountIniFile
1131 Объявляет — int32 RetryWaitTimeMSIniFile = INDEX_NONE;
1132 Если (FParse::Value(*ConfigEntry, TEXT("RetryWaitTime="), RetryWaitTimeMSIniFile))
1134   Записывает в RetryWaitTimeMS значение RetryWaitTimeMSIniFile
1137 Вызывает UE_LOGF(LogVirtualization, Log, "[%ls] Will retry failed downloads attempts %d time(s) with a gap of %dms between them", *GetDebugName(), RetryCount, RetryWaitTimeMS)
1142 Объявляет — int32 MaxLimit = 8;
1143 Вызывает FParse::Value(*ConfigEntry, TEXT("MaxConnections="), MaxLimit)
1145 Если (MaxLimit != INDEX_NONE)
1147   Записывает в ConcurrentConnectionLimit значение MakeUnique<FSemaphore>(MaxLimit, FSemaphore::EFlags::PrioritizeGameThread)
1148   Вызывает UE_LOGF(LogVirtualization, Log, "[%ls] Limited to %d concurrent revision control connections", *GetDebugName(), MaxLimit)
1150 Иначе
1152   Вызывает UE_LOGF(LogVirtualization, Log, "[%ls] Has no limit to it's concurrent revision control connections", *GetDebugName())
1158 Объявляет — int32 MaxBatchCountIniFile = 0;
1159 Если (FParse::Value(*ConfigEntry, TEXT("MaxBatchCount="), MaxBatchCountIniFile))
1161   Записывает в MaxBatchCount значение MaxBatchCountIniFile
1164 Вызывает UE_LOGF(LogVirtualization, Log, "[%ls] Will push payloads in batches of up to %d payloads(s) at a time", *GetDebugName(), MaxBatchCount)
1169 Вызывает FParse::Bool(*ConfigEntry, TEXT("SuppressNotifications="), bSuppressNotifications)
1171 Если (bSuppressNotifications)
1173   Вызывает UE_LOGF(LogVirtualization, Log, "[%ls] Connection pop up warnings are suppressed", *GetDebugName())
1175 Иначе
1177   Вызывает UE_LOGF(LogVirtualization, Log, "[%ls] Connection pop up warnings will be shown", *GetDebugName())
1182 Вызывает FParse::Bool(*ConfigEntry, TEXT("UseLocalIniFileSettings="), bUseLocalIniFileSettings)
1183 Вызывает UE_LOGF(LogVirtualization, Log, "[%ls] Reading settings from local SourceControlSettings.ini is %ls", *GetDebugName(), bUseLocalIniFileSettings ? TEXT("enabled") : TEXT("disabled"))
1187 Вызывает FParse::Bool(*ConfigEntry, TEXT("UseRetryConnectionDialog="), bUseRetryConnectionDialog)
1189 Если (FParse::Param(FCommandLine::Get(), TEXT("VADisableDialog")))
1191   Записывает в bUseRetryConnectionDialog значение false
1194 Вызывает UE_LOGF(LogVirtualization, Log, "[%ls] Showing a reconnect dialog on initial failure %ls", *GetDebugName(), bUseRetryConnectionDialog ? TEXT("enabled") : TEXT("disabled"))
1201 Если (FParse::Value(*ConfigEntry, TEXT("IgnoreFile="), IgnoreFileName))
1203   Ветка препроцессора — #if 0
1204     Если (IgnoreFileName.Contains(TEXT("\\")) || IgnoreFileName.Contains(TEXT("/")))
1206       Вызывает UE_LOGF(LogVirtualization, Error, "[%ls] Invalid IgnoreFile entry! This value should just be the filename and not contain any path info", *GetDebugName())
1207       Возвращает false
1212 Вызывает UE_LOGF(LogVirtualization, Log, "[%ls] Using '%ls' as the p4 ignore file name", *GetDebugName(), *IgnoreFileName)
1215 Если (!FindSubmissionWorkingDir(ConfigEntry))
1217   Возвращает false
1220 Возвращает true
```

<a id="sym-991202"></a>

## UE::Virtualization::FSourceControlBackend::CreateDepotPath

Source/Developer/Virtualization/Private/VirtualizationSourceControlBackend.cpp, строка 1223 · function

```
void UE::Virtualization::FSourceControlBackend::CreateDepotPath(const FIoHash & PayloadId,FStringBuilderBase & OutPath)
```

AST · строки 1223–1229

```
1225 Объявляет — TStringBuilder<52> PayloadPath;
1226 Вызывает Utils::PayloadIdToPath(PayloadId, PayloadPath)
1228 Операция — OutPath << DepotPathRoot << PayloadPath
```

<a id="sym-991203"></a>

## UE::Virtualization::FSourceControlBackend::FindSubmissionWorkingDir

Source/Developer/Virtualization/Private/VirtualizationSourceControlBackend.cpp, строка 1231 · function

```
bool UE::Virtualization::FSourceControlBackend::FindSubmissionWorkingDir(const FString & ConfigEntry)
```

AST · строки 1231–1299

```
1237 Объявляет — FString WorkingDirFromIniFile;
1238 Если (FParse::Value(*ConfigEntry, TEXT("WorkingDir="), WorkingDirFromIniFile) && !WorkingDirFromIniFile.IsEmpty())
1240   Объявляет — TStringBuilder<512> ExpandedPath;
1241   Если (Utils::ExpandEnvironmentVariables(WorkingDirFromIniFile, ExpandedPath))
1243     Записывает в SubmissionRootDir значение ExpandedPath
1245   Иначе
1247     Вызывает UE_LOGF(LogVirtualization, Log, "[%ls] Failed to correctly expand 'WorkingDir=%ls'", *GetDebugName(), *WorkingDirFromIniFile)
1251 Если (SubmissionRootDir.IsEmpty())
1253   Записывает в SubmissionRootDir значение FPlatformMisc::GetEnvironmentVariable(TEXT("UE-VirtualizationWorkingDir"))
1254   Если (!SubmissionRootDir.IsEmpty())
1256     Вызывает UE_LOGF(LogVirtualization, Log, "[%ls] Found Environment Variable: UE-VirtualizationWorkingDir", *GetDebugName())
1260 Если (SubmissionRootDir.IsEmpty())
1263   Объявляет — bool bSubmitFromTempDir = false;
1264   Если (FParse::Bool(*ConfigEntry, TEXT("SubmitFromTempDir="), bSubmitFromTempDir))
1266     Вызывает UE_LOGF(LogVirtualization, Warning, "[%ls] Found legacy ini file setting 'SubmitFromTempDir' use '-WorkingDir=$(Temp)/UnrealEngine/VASubmission' instead!", *GetDebugName())
1269   Объявляет — TStringBuilder<260> PathBuilder;
1270   Если (bSubmitFromTempDir)
1272     Вызывает FPathViews::Append(PathBuilder, FPlatformProcess::UserTempDir(), TEXT("UnrealEngine/VASubmission"))
1274   Иначе
1276     Вызывает FPathViews::Append(PathBuilder, FPaths::ProjectSavedDir(), TEXT("VASubmission"))
1279   Записывает в SubmissionRootDir значение PathBuilder
1282 Вызывает FPaths::NormalizeDirectoryName(SubmissionRootDir)
1284 Если (IFileManager::Get().DirectoryExists(*SubmissionRootDir) || IFileManager::Get().MakeDirectory(*SubmissionRootDir))
1286   Вызывает UE_LOGF(LogVirtualization, Log, "[%ls] Setting '%ls' as the working directory", *GetDebugName(), *SubmissionRootDir)
1287   Возвращает true
1289 Иначе
1291   Объявляет — TStringBuilder<MAX_SPRINTF> SystemErrorMsg;
1292   Вызывает Utils::GetFormattedSystemError(SystemErrorMsg)
1294   Вызывает UE_LOGF(LogVirtualization, Error, "[%ls] Failed to set the  working directory to '%ls' due to %ls", *GetDebugName(), *SubmissionRootDir, SystemErrorMsg.ToString())
1295   Вызывает SubmissionRootDir.Empty()
1297   Возвращает false
```

<a id="sym-991204"></a>

## UE::Virtualization::FSourceControlBackend::OnConnectionError

Source/Developer/Virtualization/Private/VirtualizationSourceControlBackend.cpp, строка 1301 · function

```
void UE::Virtualization::FSourceControlBackend::OnConnectionError(FText ErrorMessage)
```

AST · строки 1301–1393

```
1313 Если (ErrorMessage.IsEmpty())
1315   Завершает вызов без значения
1318 Объявляет — const FText UserMessage(LOCTEXT("FailedSourceControlConnection", "Failed to connect to revision control backend, see the Message Log 'Revision Control' errors for details.\nThe revision control backend will be unable to pull payloads, is your revision control config set up correctly?"));
1320 Объявляет — TSharedRef<FTokenizedMessage> TokenizedMsg = FTokenizedMessage::Create(EMessageSeverity::Error);
1321 Вызывает TokenizedMsg->AddToken(FTextToken::Create(UserMessage))
1323 Объявляет — FString ConnectionHelpUrl = FVirtualizationManager::GetConnectionHelpUrl();
1324 Если (!ConnectionHelpUrl.IsEmpty())
1326   Вызывает TokenizedMsg->AddToken(FURLToken::Create(ConnectionHelpUrl, LOCTEXT("URL", "Additional connection help")))
1329 Если (!Utils::IsProcessInteractive())
1331   Вызывает UE_LOGF(LogVirtualization, Warning, "%ls", *ErrorMessage.ToString())
1332   Вызывает UE_LOGF(LogVirtualization, Warning, "%ls", *UserMessage.ToString())
1334   Завершает вызов без значения
1337 Если (::IsInGameThread())
1341   Объявляет — FMessageLog Log("LogVirtualization");
1342   Вызывает Log.Error(ErrorMessage)
1346   Объявляет — FMessageLog Log("LogVirtualization");
1347   Вызывает Log.AddMessage(TokenizedMsg)
1350 Иначе
1354   Вызывает UE_LOGF(LogVirtualization, Error, "%ls", *ErrorMessage.ToString())
1355   Вызывает UE_LOGF(LogVirtualization, Error, "%ls", *UserMessage.ToString())
1357   Объявляет — auto Callback = [ErrorMessage, TokenizedMsg, bShouldNotify = !bSuppressNotifications](float Delta)->bool { { FMessageLog Log("LogVirtualization"); Log.SuppressLoggingToOutputLog(); Log.Error(ErrorMessage); } { FMessageLog Log("LogVirtualization"); Log.SuppressLoggingToOutputLog(); Log.AddMessage(TokenizedMsg); } return false; };
1374   Вызывает FTSTicker::GetCoreTicker().AddTicker(FTickerDelegate::CreateLambda(MoveTemp(Callback)))
1377 Если (!bSuppressNotifications)
1381   Объявляет — auto NotificationCallback = [](float Delta)->bool { FMessageLog Notification("LogVirtualization"); Notification.SuppressLoggingToOutputLog(); Notification.Notify(LOCTEXT("ConnectionError", "Asset virtualization connection errors were encountered, see the message log for more info")); return false; };
1391   Вызывает FTSTicker::GetCoreTicker().AddTicker(FTickerDelegate::CreateLambda(MoveTemp(NotificationCallback)))
```

<a id="sym-991205"></a>

## UE::Virtualization::FSourceControlBackend::OnConnectionError::__anonf4f7c5c80102

Source/Developer/Virtualization/Private/VirtualizationSourceControlBackend.cpp, строка 1358 · function

```
bool UE::Virtualization::FSourceControlBackend::OnConnectionError::__anonf4f7c5c80102(float Delta)
```

Лямбда AST · строки 1358–1372

```
1357 Захват лямбды — [ErrorMessage, TokenizedMsg, bShouldNotify = !bSuppressNotifications]
1360 Объявляет — FMessageLog Log("LogVirtualization");
1361 Вызывает Log.SuppressLoggingToOutputLog()
1362 Вызывает Log.Error(ErrorMessage)
1366 Объявляет — FMessageLog Log("LogVirtualization");
1367 Вызывает Log.SuppressLoggingToOutputLog()
1368 Вызывает Log.AddMessage(TokenizedMsg)
1371 Возвращает false
```

<a id="sym-991206"></a>

## UE::Virtualization::FSourceControlBackend::OnConnectionError::__anonf4f7c5c80202

Source/Developer/Virtualization/Private/VirtualizationSourceControlBackend.cpp, строка 1382 · function

```
bool UE::Virtualization::FSourceControlBackend::OnConnectionError::__anonf4f7c5c80202(float Delta)
```

Лямбда AST · строки 1382–1389

```
1381 Захват лямбды — []
1383 Объявляет — FMessageLog Notification("LogVirtualization");
1384 Вызывает Notification.SuppressLoggingToOutputLog()
1386 Вызывает Notification.Notify(LOCTEXT("ConnectionError", "Asset virtualization connection errors were encountered, see the message log for more info"))
1388 Возвращает false
```

<a id="sym-991207"></a>

## UE::Virtualization::UE_REGISTER_VIRTUALIZATION_BACKEND_FACTORY

Source/Developer/Virtualization/Private/VirtualizationSourceControlBackend.cpp, строка 1395 · prototype

```
UE::Virtualization::UE_REGISTER_VIRTUALIZATION_BACKEND_FACTORY(FSourceControlBackend,P4SourceControl)
```

[Одноимённые определения макроса](macros.md#macro-1972)

<a id="sym-991208"></a>

## UE::Virtualization::UE_REGISTER_VIRTUALIZATION_BACKEND_FACTORY_LEGACY

Source/Developer/Virtualization/Private/VirtualizationSourceControlBackend.cpp, строка 1396 · prototype

```
UE::Virtualization::UE_REGISTER_VIRTUALIZATION_BACKEND_FACTORY_LEGACY(FSourceControlBackend,SourceControl,P4SourceControl)
```

[Одноимённые определения макроса](macros.md#macro-1973)

<a id="sym-991209"></a>

## UE::Virtualization::FSourceControlBackend::FSourceControlBackend

Source/Developer/Virtualization/Private/VirtualizationSourceControlBackend.h, строка 123 · prototype

```
UE::Virtualization::FSourceControlBackend::FSourceControlBackend(FStringView ProjectName,FStringView ConfigName,FStringView InDebugName)
```

[Разбор связанной реализации](symbols-0992.md#sym-991193)

<a id="sym-991210"></a>

## UE::Virtualization::FSourceControlBackend::~FSourceControlBackend

Source/Developer/Virtualization/Private/VirtualizationSourceControlBackend.h, строка 124 · prototype

```
UE::Virtualization::FSourceControlBackend::~FSourceControlBackend()
```

Явное объявление · строки 124–124

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-991211"></a>

## UE::Virtualization::FSourceControlBackend::Initialize

Source/Developer/Virtualization/Private/VirtualizationSourceControlBackend.h, строка 129 · prototype

```
bool UE::Virtualization::FSourceControlBackend::Initialize(const FString & ConfigEntry)
```

[Разбор связанной реализации](symbols-0992.md#sym-991194)

<a id="sym-991212"></a>

## UE::Virtualization::FSourceControlBackend::OnConnect

Source/Developer/Virtualization/Private/VirtualizationSourceControlBackend.h, строка 131 · prototype

```
EConnectionStatus UE::Virtualization::FSourceControlBackend::OnConnect()
```

[Разбор связанной реализации](symbols-0992.md#sym-991195)

<a id="sym-991213"></a>

## UE::Virtualization::FSourceControlBackend::OnConnectInternal

Source/Developer/Virtualization/Private/VirtualizationSourceControlBackend.h, строка 132 · prototype

```
IVirtualizationBackend::EConnectionStatus UE::Virtualization::FSourceControlBackend::OnConnectInternal(FString & InOutPort,FString & InOutUsername,bool bSaveConnectionSettings,FText & OutErrorMessage)
```

[Разбор связанной реализации](symbols-0992.md#sym-991196)

<a id="sym-991214"></a>

## UE::Virtualization::FSourceControlBackend::PushData

Source/Developer/Virtualization/Private/VirtualizationSourceControlBackend.h, строка 134 · prototype

```
bool UE::Virtualization::FSourceControlBackend::PushData(TArrayView<FPushRequest> Requests,EPushFlags Flags)
```

[Разбор связанной реализации](symbols-0992.md#sym-991199)

<a id="sym-991215"></a>

## UE::Virtualization::FSourceControlBackend::PullData

Source/Developer/Virtualization/Private/VirtualizationSourceControlBackend.h, строка 135 · prototype

```
bool UE::Virtualization::FSourceControlBackend::PullData(TArrayView<FPullRequest> Requests,EPullFlags Flags,FText & OutErrors)
```

[Разбор связанной реализации](symbols-0992.md#sym-991197)

<a id="sym-991216"></a>

## UE::Virtualization::FSourceControlBackend::DoesPayloadExist

Source/Developer/Virtualization/Private/VirtualizationSourceControlBackend.h, строка 137 · prototype

```
bool UE::Virtualization::FSourceControlBackend::DoesPayloadExist(const FIoHash & Id)
```

[Разбор связанной реализации](symbols-0992.md#sym-991198)

<a id="sym-991217"></a>

## UE::Virtualization::FSourceControlBackend::DoPayloadsExist

Source/Developer/Virtualization/Private/VirtualizationSourceControlBackend.h, строка 139 · prototype

```
bool UE::Virtualization::FSourceControlBackend::DoPayloadsExist(TArrayView<const FIoHash> PayloadIds,TArray<bool> & OutResults)
```

[Разбор связанной реализации](symbols-0992.md#sym-991200)

<a id="sym-991218"></a>

## UE::Virtualization::FSourceControlBackend::TryApplySettingsFromConfigFiles

Source/Developer/Virtualization/Private/VirtualizationSourceControlBackend.h, строка 143 · prototype

```
bool UE::Virtualization::FSourceControlBackend::TryApplySettingsFromConfigFiles(const FString & ConfigEntry)
```

[Разбор связанной реализации](symbols-0992.md#sym-991201)

<a id="sym-991219"></a>

## UE::Virtualization::FSourceControlBackend::CreateDepotPath

Source/Developer/Virtualization/Private/VirtualizationSourceControlBackend.h, строка 145 · prototype

```
void UE::Virtualization::FSourceControlBackend::CreateDepotPath(const FIoHash & PayloadId,FStringBuilderBase & OutPath)
```

[Разбор связанной реализации](symbols-0992.md#sym-991202)

<a id="sym-991220"></a>

## UE::Virtualization::FSourceControlBackend::FindSubmissionWorkingDir

Source/Developer/Virtualization/Private/VirtualizationSourceControlBackend.h, строка 147 · prototype

```
bool UE::Virtualization::FSourceControlBackend::FindSubmissionWorkingDir(const FString & ConfigEntry)
```

[Разбор связанной реализации](symbols-0992.md#sym-991203)

<a id="sym-991221"></a>

## UE::Virtualization::FSourceControlBackend::OnConnectionError

Source/Developer/Virtualization/Private/VirtualizationSourceControlBackend.h, строка 150 · prototype

```
void UE::Virtualization::FSourceControlBackend::OnConnectionError(FText ErrorMessage)
```

[Разбор связанной реализации](symbols-0992.md#sym-991204)

Комментарий исходника

```
Will display a FMessage notification to the user on the next valid engine tick to try and keep them aware of connection failures
```

<a id="sym-991222"></a>

## UE::Virtualization::Experimental::FVirtualizationSourceControlUtilities::SyncPayloadSidecarFile

Source/Developer/Virtualization/Private/VirtualizationSourceControlUtilities.cpp, строка 29 · function

```
bool UE::Virtualization::Experimental::FVirtualizationSourceControlUtilities::SyncPayloadSidecarFile(const FPackagePath & PackagePath)
```

AST · строки 29–61

```
31 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(FPayloadSideCarFunctionality::SyncPayloadSidecarFile)
33 Если (!ISourceControlModule::Get().IsEnabled())
35   Вызывает UE_LOGF(LogVirtualization, Error, "Attempting to sync a .upayload for '%ls' but revision control is disabled!", *PackagePath.GetDebugName())
36   Возвращает false
40 Объявляет — const FName SourceControlName = ISourceControlModule::Get().GetProvider().GetName();
41 Если (SourceControlName != TEXT("Perforce"))
43   Вызывает UE_LOGF(LogVirtualization, Error, "Attempting to sync a .upayload for '%ls' but revision control is '%ls' and only Perforce is currently supported!", *PackagePath.GetDebugName(), *SourceControlName.ToString())
44   Возвращает false
47 Ветка препроцессора — #if UE_FORCE_SOURCECONTROL_TO_MAIN_THREAD
50   Объявляет — bool bResult = false;
51   Объявляет — FGraphEventRef EventRef = FFunctionGraphTask::CreateAndDispatchWhenReady([this, &bResult, PackagePath]() { bResult = SyncPayloadSidecarFileInternal(PackagePath); }, TStatId(), nullptr, ENamedThreads::GameThread);
56   Вызывает FTaskGraphInterface::Get().WaitUntilTaskCompletes(EventRef)
57   Возвращает bResult
58   Ветка препроцессора — #else
59     Возвращает SyncPayloadSidecarFileInternal(PackagePath)
```

<a id="sym-991223"></a>

## UE::Virtualization::Experimental::FVirtualizationSourceControlUtilities::SyncPayloadSidecarFile::__anon19fda57c0102

Source/Developer/Virtualization/Private/VirtualizationSourceControlUtilities.cpp, строка 52 · function

```
UE::Virtualization::Experimental::FVirtualizationSourceControlUtilities::SyncPayloadSidecarFile::__anon19fda57c0102()
```

Лямбда AST · строки 52–54

```
51 Захват лямбды — [this, &bResult, PackagePath]
53 Записывает в bResult значение SyncPayloadSidecarFileInternal(PackagePath)
```

<a id="sym-991224"></a>

## UE::Virtualization::Experimental::FVirtualizationSourceControlUtilities::SyncPayloadSidecarFileInternal

Source/Developer/Virtualization/Private/VirtualizationSourceControlUtilities.cpp, строка 63 · function

```
bool UE::Virtualization::Experimental::FVirtualizationSourceControlUtilities::SyncPayloadSidecarFileInternal(const FPackagePath & PackagePath)
```

AST · строки 63–147

```
65 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(FPayloadSideCarFunctionality::SyncPayloadSidecarFileInternal)
67 Объявляет — ISourceControlProvider& SCCProvider = ISourceControlModule::Get().GetProvider();
69 Объявляет — const FString AssetFilePath = PackagePath.GetLocalFullPath(EPackageSegment::Header);
70 Объявляет — const FString SidecarFilePath = PackagePath.GetLocalFullPath(EPackageSegment::PayloadSidecar);
74 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(FPayloadSideCarFunctionality::SyncPayloadSidecarGameThread::UpdateStatus)
76 Объявляет — TSharedRef<FUpdateStatus, ESPMode::ThreadSafe> UpdateStatusOperation = ISourceControlOperation::Create<FUpdateStatus>();
77 Вызывает UpdateStatusOperation->SetUpdateHistory(true)
78 Если (SCCProvider.Execute(UpdateStatusOperation, AssetFilePath) != ECommandResult::Succeeded)
80   Вызывает UE_LOGF(LogVirtualization, Error, "Failed to update revision control state for '%ls'", *PackagePath.GetDebugName())
81   Возвращает false
86 Объявляет — FSourceControlStatePtr State;
88 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(FPayloadSideCarFunctionality::SyncPayloadSidecarGameThread::GetState)
89 Записывает в State значение SCCProvider.GetState(AssetFilePath, EStateCacheUsage::Use)
90 Если (!State)
92   Вызывает UE_LOGF(LogVirtualization, Error, "Failed to find revision control state for '%ls'", *PackagePath.GetDebugName())
93   Возвращает false
98 Ветка препроцессора — #if UE_FIX_COMPILE_ISSUES
99   Вызывает checkf(false, TEXT("Attempting to call SyncPayloadSidecarFile before UE_FIX_COMPILE_ISSUES was fixed!"))
100   Объявляет — const int32 LocalRevision = INDEX_NONE;
101   Ветка препроцессора — #else
102     Объявляет — const int32 LocalRevision = State->GetLocalRevision();
105 Если (LocalRevision == INDEX_NONE)
107   Вызывает UE_LOGF(LogVirtualization, Error, "Failed to find revision control revision for '%ls'", *PackagePath.GetDebugName())
108   Возвращает false
112 Объявляет — TSharedPtr<ISourceControlRevision, ESPMode::ThreadSafe> Revision = State->FindHistoryRevision(LocalRevision);
113 Если (!Revision)
115   Вызывает UE_LOGF(LogVirtualization, Error, "Failed to find the revision (%d) history for '%ls'", LocalRevision, *PackagePath.GetDebugName())
116   Возвращает false
120 Объявляет — const int32 ChangelistNumber = Revision->GetCheckInIdentifier();
121 Если (ChangelistNumber == INDEX_NONE)
123   Вызывает UE_LOGF(LogVirtualization, Error, "Revision (%d) history was invalid for '%ls'", LocalRevision, *PackagePath.GetDebugName())
124   Возвращает false
131 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(FPayloadSideCarFunctionality::SyncPayloadSidecarGameThread::Sync)
133 Объявляет — TSharedRef<FSync, ESPMode::ThreadSafe> SyncCommand = ISourceControlOperation::Create<FSync>();
134 Вызывает SyncCommand->SetRevision(FString::Printf(TEXT("%d"), ChangelistNumber))
136 Если (SCCProvider.Execute(SyncCommand, SidecarFilePath, EConcurrency::Asynchronous) == ECommandResult::Succeeded)
138   Вызывает UE_LOGF(LogVirtualization, Verbose, "Successfully synced .upayload file for '%ls'", *PackagePath.GetDebugName())
139   Возвращает true
141 Иначе
143   Вызывает UE_LOGF(LogVirtualization, Error, "Failed to sync .upayload file for '%ls'", *PackagePath.GetDebugName())
144   Возвращает false
```

<a id="sym-991225"></a>

## UE::Virtualization::TryCheckoutFiles

Source/Developer/Virtualization/Private/VirtualizationSourceControlUtilities.cpp, строка 154 · function

```
bool UE::Virtualization::TryCheckoutFiles(const TArray<FString> & FilesToCheckState,TArray<FText> & OutErrors,TArray<FString> * OutFilesCheckedOut)
```

AST · строки 154–210

```
156 Объявляет — TArray<FSourceControlStateRef> PathStates;
157 Вызывает PathStates.Reserve(FilesToCheckState.Num())
159 Объявляет — ISourceControlProvider& SCCProvider = ISourceControlModule::Get().GetProvider();
162 Если (!SCCProvider.IsEnabled())
164   Возвращает true
170 Объявляет — ECommandResult::Type UpdateResult = SCCProvider.GetState(FilesToCheckState, PathStates, EStateCacheUsage::ForceUpdate);
171 Если (UpdateResult != ECommandResult::Type::Succeeded)
173   Объявляет — FText Message = LOCTEXT("VA_FileState", "Failed to find the state of package files in revision control when trying to check them out");
174   Вызывает OutErrors.Add(MoveTemp(Message))
176   Возвращает false
179 Объявляет — TArray<FString> FilesToCheckout;
180 Вызывает FilesToCheckout.Reserve(PathStates.Num())
182 Перебор — for (const FSourceControlStateRef& State : PathStates)
184   Если (State->IsSourceControlled() && !State->CanEdit() && State->CanCheckout())
186     Вызывает FilesToCheckout.Add(State->GetFilename())
190 Если (!FilesToCheckout.IsEmpty())
192   Объявляет — ECommandResult::Type CheckoutResult = SCCProvider.Execute(ISourceControlOperation::Create<FCheckOut>(), FilesToCheckout);
193   Если (CheckoutResult == ECommandResult::Type::Succeeded)
195     Если (OutFilesCheckedOut != nullptr)
197       Записывает в *OutFilesCheckedOut значение MoveTemp(FilesToCheckout)
200   Иначе
202     Объявляет — FText Message = LOCTEXT("VA_Checkout", "Failed to checkout packages from revision control");
203     Вызывает OutErrors.Add(MoveTemp(Message))
205     Возвращает false
209 Возвращает true
```

<a id="sym-991226"></a>

## UE::Virtualization::TryCheckoutFiles

Source/Developer/Virtualization/Private/VirtualizationSourceControlUtilities.h, строка 22 · prototype

```
bool UE::Virtualization::TryCheckoutFiles(const TArray<FString> & FilesToCheckout,TArray<FText> & OutErrors,TArray<FString> * OutFilesCheckedOut)
```

[Разбор связанной реализации](symbols-0992.md#sym-991225)

Комментарий исходника

```
Utility function to make it easier to check out a number of files from revision control. Note that
the function does not do anything to files that are already checked out.

@param FilesToCheckout		A list of files to check out of revision control
@param OutErrors				The function will place any errors encountered here
@param OutFilesCheckedOut	An optional array, which if provided will be filled in with the list
							of files that were actually checked out from revision control.

@return	True if the files were checked our OR revision control is not enabled. If revision control was enabled
		and we encountered errors, then the function will return false.
```

<a id="sym-991227"></a>

## UE::Virtualization::Experimental::FVirtualizationSourceControlUtilities::FVirtualizationSourceControlUtilities

Source/Developer/Virtualization/Private/VirtualizationSourceControlUtilities.h, строка 32 · prototype

```
UE::Virtualization::Experimental::FVirtualizationSourceControlUtilities::FVirtualizationSourceControlUtilities()
```

Явное объявление · строки 32–32

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-991228"></a>

## UE::Virtualization::Experimental::FVirtualizationSourceControlUtilities::~FVirtualizationSourceControlUtilities

Source/Developer/Virtualization/Private/VirtualizationSourceControlUtilities.h, строка 33 · prototype

```
UE::Virtualization::Experimental::FVirtualizationSourceControlUtilities::~FVirtualizationSourceControlUtilities()
```

Явное объявление · строки 33–33

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-991229"></a>

## UE::Virtualization::Experimental::FVirtualizationSourceControlUtilities::SyncPayloadSidecarFile

Source/Developer/Virtualization/Private/VirtualizationSourceControlUtilities.h, строка 40 · prototype

```
bool UE::Virtualization::Experimental::FVirtualizationSourceControlUtilities::SyncPayloadSidecarFile(const FPackagePath & PackagePath)
```

[Разбор связанной реализации](symbols-0992.md#sym-991222)

Комментарий исходника

```
Wrapper call around SyncPayloadSidecarFileInternal which will either call it directly
or attempt to marshal it to the main thread if needed
```

<a id="sym-991230"></a>

## UE::Virtualization::Experimental::FVirtualizationSourceControlUtilities::SyncPayloadSidecarFileInternal

Source/Developer/Virtualization/Private/VirtualizationSourceControlUtilities.h, строка 43 · prototype

```
bool UE::Virtualization::Experimental::FVirtualizationSourceControlUtilities::SyncPayloadSidecarFileInternal(const FPackagePath & PackagePath)
```

[Разбор связанной реализации](symbols-0992.md#sym-991224)

Комментарий исходника

```
Effectively the override of IVirtualizationSourceControlUtilities::SyncPayloadSidecarFile
```

<a id="sym-991231"></a>

## UE::Virtualization::Utils::PayloadIdToPath

Source/Developer/Virtualization/Private/VirtualizationUtilities.cpp, строка 22 · function

```
void UE::Virtualization::Utils::PayloadIdToPath(const FIoHash & Id,FStringBuilderBase & OutPath)
```

AST · строки 22–35

```
24 Вызывает OutPath.Reset()
25 Операция — OutPath << Id
27 Объявляет — TStringBuilder<10> Directory;
28 Операция — Directory << OutPath.ToView().Left(2) << TEXT("/")
29 Операция — Directory << OutPath.ToView().Mid(2, 2) << TEXT("/")
30 Операция — Directory << OutPath.ToView().Mid(4, 2) << TEXT("/")
32 Вызывает OutPath.ReplaceAt(0, 6, Directory)
34 Операция — OutPath << TEXT(".upayload")
```

<a id="sym-991232"></a>

## UE::Virtualization::Utils::PayloadIdToPath

Source/Developer/Virtualization/Private/VirtualizationUtilities.cpp, строка 37 · function

```
FString UE::Virtualization::Utils::PayloadIdToPath(const FIoHash & Id)
```

AST · строки 37–43

```
39 Объявляет — TStringBuilder<52> Path;
40 Вызывает PayloadIdToPath(Id, Path)
42 Возвращает FString(Path)
```

<a id="sym-991233"></a>

## UE::Virtualization::Utils::GetFormattedSystemError

Source/Developer/Virtualization/Private/VirtualizationUtilities.cpp, строка 45 · function

```
void UE::Virtualization::Utils::GetFormattedSystemError(FStringBuilderBase & SystemErrorMessage)
```

AST · строки 45–63

```
47 Вызывает SystemErrorMessage.Reset()
49 Объявляет — const uint32 SystemError = FPlatformMisc::GetLastError();
52 Если (SystemError != 0)
54   Объявляет — TCHAR SystemErrorMsg[MAX_SPRINTF] = { 0 };
55   Вызывает FPlatformMisc::GetSystemErrorMessage(SystemErrorMsg, UE_ARRAY_COUNT(SystemErrorMsg), SystemError)
57   Вызывает SystemErrorMessage.Appendf(TEXT("'%s' (%d)"), SystemErrorMsg, SystemError)
59 Иначе
61   Операция — SystemErrorMessage << TEXT("'unknown reason' (0)")
```

<a id="sym-991234"></a>

## UE::Virtualization::Utils::FindTrailerFailedReason

Source/Developer/Virtualization/Private/VirtualizationUtilities.cpp, строка 65 · function

```
ETrailerFailedReason UE::Virtualization::Utils::FindTrailerFailedReason(const FPackagePath & PackagePath)
```

AST · строки 65–88

```
67 Объявляет — TUniquePtr<FArchive> Ar = IPackageResourceManager::Get().OpenReadExternalResource(EPackageExternalResource::WorkspaceDomainFile, PackagePath.GetPackageName());
69 Если (!Ar)
71   Возвращает ETrailerFailedReason::NotFound
74 Объявляет — FPackageFileSummary Summary;
75 Операция — *Ar << Summary
77 Если (Ar->IsError() || Summary.Tag != PACKAGE_FILE_TAG)
79   Возвращает ETrailerFailedReason::InvalidSummary
82 Если (Summary.GetFileVersionUE() < EUnrealEngineObjectUE5Version::PAYLOAD_TOC)
84   Возвращает ETrailerFailedReason::OutOfDate
87 Возвращает ETrailerFailedReason::Unknown
```

<a id="sym-991235"></a>

## UE::Virtualization::Utils::ExpandEnvironmentVariables

Source/Developer/Virtualization/Private/VirtualizationUtilities.cpp, строка 90 · function

```
bool UE::Virtualization::Utils::ExpandEnvironmentVariables(FStringView InputPath,FStringBuilderBase & OutExpandedPath)
```

AST · строки 90–147

```
92 Цикл с условием — while (true)
94   Объявляет — const int32 EnvVarStart = InputPath.Find(TEXT("$("));
95   Если (EnvVarStart == INDEX_NONE)
99     Если (OutExpandedPath.Len() == 0)
101       Записывает в OutExpandedPath значение InputPath
102       Возвращает true
104     Иначе
106       Операция — OutExpandedPath << InputPath
107       Возвращает true
111   Объявляет — const int32 EnvVarEnd = InputPath.Find(TEXT(")"), EnvVarStart + 2);
112   Объявляет — const int32 EnvVarNameLength = EnvVarEnd - (EnvVarStart + 2);
114   Объявляет — TStringBuilder<128> EnvVarName;
115   Записывает в EnvVarName значение InputPath.Mid(EnvVarStart + 2, EnvVarNameLength)
117   Объявляет — FString EnvVarValue;
118   Если (EnvVarName.ToView() == TEXT("Temp") || EnvVarName.ToView() == TEXT("Tmp"))
127     Записывает в EnvVarValue значение FPlatformProcess::UserTempDir()
129     Вызывает FPaths::NormalizeDirectoryName(EnvVarValue)
131   Иначе
133     Записывает в EnvVarValue значение FPlatformMisc::GetEnvironmentVariable(EnvVarName.ToString())
134     Если (EnvVarValue.IsEmpty())
136       Вызывает UE_LOGF(LogVirtualization, Warning, "Could not find environment variable '%ls' to expand", EnvVarName.ToString())
137       Вызывает OutExpandedPath.Reset()
138       Возвращает false
142   Операция — OutExpandedPath << InputPath.Mid(0, EnvVarStart)
143   Операция — OutExpandedPath << EnvVarValue
145   Записывает в InputPath значение InputPath.Mid(EnvVarEnd + 1)
```

<a id="sym-991236"></a>

## UE::Virtualization::Utils::IsProcessInteractive

Source/Developer/Virtualization/Private/VirtualizationUtilities.cpp, строка 149 · function

```
bool UE::Virtualization::Utils::IsProcessInteractive()
```

AST · строки 149–174

```
151 Если (FApp::IsUnattended())
153   Возвращает false
156 Если (IsRunningCommandlet())
158   Возвращает false
168 Если (IS_PROGRAM)
170   Возвращает false
173 Возвращает true
```

<a id="sym-991237"></a>

## UE::Virtualization::Utils::FixFilterFlags

Source/Developer/Virtualization/Private/VirtualizationUtilities.cpp, строка 176 · function

```
EPayloadFilterReason UE::Virtualization::Utils::FixFilterFlags(FStringView PackagePath,uint64 SizeOnDisk,EPayloadFilterReason CurrentFilterFlags)
```

AST · строки 176–187

```
178 Если (IVirtualizationSystem::IsInitialized() && IVirtualizationSystem::GetSystemName() == FName("Default") && IVirtualizationSystem::Get().IsEnabled())
181   Объявляет — FVirtualizationManager& Manager = static_cast<FVirtualizationManager&>(IVirtualizationSystem::Get());
183   Возвращает Manager.FixFilterFlags(PackagePath, SizeOnDisk, CurrentFilterFlags)
186 Возвращает CurrentFilterFlags
```

<a id="sym-991238"></a>

## UE::Virtualization::Utils::TryFindProject

Source/Developer/Virtualization/Private/VirtualizationUtilities.cpp, строка 189 · function

```
bool UE::Virtualization::Utils::TryFindProject(const FString & PackagePath,const FString & ProjectExtension,FString & OutProjectFilePath,FString & OutPluginFilePath)
```

AST · строки 189–192

```
191 Возвращает TryFindProject(PackagePath, MakeConstArrayView(&ProjectExtension, 1), OutProjectFilePath, OutPluginFilePath)
```

<a id="sym-991239"></a>

## UE::Virtualization::Utils::FProjectFileVistitor::FProjectFileVistitor

Source/Developer/Virtualization/Private/VirtualizationUtilities.cpp, строка 197 · function

```
UE::Virtualization::Utils::FProjectFileVistitor::FProjectFileVistitor(TConstArrayView<FString> InProjectExtensions,TArray<FString> & OutProjectFiles)
```

AST · строки 197–201

```
198 Инициализирует — : ProjectExtensions(InProjectExtensions) , ProjectFiles(OutProjectFiles)
200 Пустое тело функции.
```

<a id="sym-991240"></a>

## UE::Virtualization::Utils::FProjectFileVistitor::Visit

Source/Developer/Virtualization/Private/VirtualizationUtilities.cpp, строка 203 · function

```
bool UE::Virtualization::Utils::FProjectFileVistitor::Visit(const TCHAR * FilenameOrDirectory,bool bIsDirectory)
```

AST · строки 203–218

```
205 Если (!bIsDirectory)
207   Перебор — for (const FString& Extension : ProjectExtensions)
209     Если (FStringView(FilenameOrDirectory).EndsWith(Extension))
211       Вызывает ProjectFiles.Add(FilenameOrDirectory)
212       Возвращает true
217 Возвращает true
```

<a id="sym-991241"></a>

## UE::Virtualization::Utils::TryFindProject

Source/Developer/Virtualization/Private/VirtualizationUtilities.cpp, строка 225 · function

```
bool UE::Virtualization::Utils::TryFindProject(const FString & PackagePath,TConstArrayView<FString> ProjectExtensions,FString & ProjectFilePath,FString & PluginFilePath)
```

AST · строки 225–299

```
227 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(UE::Virtualization::Utils::TryFindProject)
232 Объявляет — int32 ContentIndex = PackagePath.Find(TEXT("/content/"), ESearchCase::IgnoreCase, ESearchDir::FromEnd);
235 Если (ContentIndex == INDEX_NONE)
237   Вызывает UE_LOGF(LogVirtualization, Verbose, "'%ls' is not under a content directory", *PackagePath)
238   Возвращает false
241 Цикл с условием — while (ContentIndex != INDEX_NONE)
244   Объявляет — FString ProjectDirectory = PackagePath.Left(ContentIndex);
245   Объявляет — FString PluginDirectory;
247   Объявляет — TArray<FString> ProjectFile;
248   Объявляет — TArray<FString> PluginFile;
250   Объявляет — FProjectFileVistitor ProjectFileVistitor(ProjectExtensions, ProjectFile);
252   Вызывает IFileManager::Get().IterateDirectory(*ProjectDirectory, ProjectFileVistitor)
254   Если (ProjectFile.IsEmpty())
257     Записывает в PluginDirectory значение ProjectDirectory
258     Вызывает IFileManager::Get().FindFiles(PluginFile, *PluginDirectory, TEXT(".uplugin"))
260     Если (PluginFile.Num() == 1)
262       Записывает в PluginFilePath значение PluginDirectory / PluginFile[0]
265       Объявляет — const int32 PluginIndex = PluginDirectory.Find(TEXT("/plugins/"), ESearchCase::IgnoreCase, ESearchDir::FromEnd);
266       Если (PluginIndex != INDEX_NONE)
269         Записывает в ProjectDirectory значение PluginDirectory.Left(PluginIndex)
270         Вызывает IFileManager::Get().IterateDirectory(*ProjectDirectory, ProjectFileVistitor)
273     Иначе
273       Если (PluginFile.Num() > 1)
275         Вызывает UE_LOGF(LogVirtualization, Warning, "Found multiple .uplugin files for '%ls' at '%ls'", *PackagePath, *PluginDirectory)
276         Возвращает false
280   Если (ProjectFile.Num() == 1)
282     Записывает в ProjectFilePath значение ProjectFile[0]
283     Возвращает true
285   Иначе
285     Если (!ProjectFile.IsEmpty())
287       Вызывает UE_LOGF(LogVirtualization, Warning, "Found multiple .uproject files for '%ls' at '%ls'", *PackagePath, *ProjectDirectory)
288       Возвращает false
292   Записывает в ContentIndex значение PackagePath.Find(TEXT("/content/"), ESearchCase::IgnoreCase, ESearchDir::FromEnd, ContentIndex)
296 Вызывает UE_LOGF(LogVirtualization, Verbose, "Failed to find project file for '%ls'", *PackagePath)
298 Возвращает false
```

<a id="sym-991242"></a>

## UE::Virtualization::IVirtualizationBackend::FRIEND_ENUM_CLASS_FLAGS

Source/Developer/Virtualization/Public/IVirtualizationBackend.h, строка 42 · prototype

```
UE::Virtualization::IVirtualizationBackend::FRIEND_ENUM_CLASS_FLAGS(EOperations)
```

[Одноимённые определения макроса](macros.md#macro-560)

<a id="sym-991243"></a>

## UE::Virtualization::IVirtualizationBackend::FRIEND_ENUM_CLASS_FLAGS

Source/Developer/Virtualization/Public/IVirtualizationBackend.h, строка 63 · prototype

```
UE::Virtualization::IVirtualizationBackend::FRIEND_ENUM_CLASS_FLAGS(EPushFlags)
```

[Одноимённые определения макроса](macros.md#macro-560)

<a id="sym-991244"></a>

## UE::Virtualization::IVirtualizationBackend::FRIEND_ENUM_CLASS_FLAGS

Source/Developer/Virtualization/Public/IVirtualizationBackend.h, строка 71 · prototype

```
UE::Virtualization::IVirtualizationBackend::FRIEND_ENUM_CLASS_FLAGS(EPullFlags)
```

[Одноимённые определения макроса](macros.md#macro-560)

<a id="sym-991245"></a>

## UE::Virtualization::IVirtualizationBackend::IVirtualizationBackend

Source/Developer/Virtualization/Public/IVirtualizationBackend.h, строка 75 · function

```
UE::Virtualization::IVirtualizationBackend::IVirtualizationBackend(FStringView InConfigName,FStringView InDebugName,EOperations InSupportedOperations)
```

AST · строки 75–82

```
76 Инициализирует — : ConfigName(InConfigName) , DebugName(InDebugName) , SupportedOperations(InSupportedOperations) , DebugDisabledOperations(EOperations::None)
81 Вызывает checkf(InSupportedOperations != EOperations::None, TEXT("Cannot create a backend with no supported operations!"))
```

<a id="sym-991246"></a>

## UE::Virtualization::IVirtualizationBackend::~IVirtualizationBackend

Source/Developer/Virtualization/Public/IVirtualizationBackend.h, строка 85 · prototype

```
UE::Virtualization::IVirtualizationBackend::~IVirtualizationBackend()
```

Явное объявление · строки 85–85

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-991247"></a>

## UE::Virtualization::IVirtualizationBackend::Initialize

Source/Developer/Virtualization/Public/IVirtualizationBackend.h, строка 99 · prototype

```
bool UE::Virtualization::IVirtualizationBackend::Initialize(const FString & ConfigEntry)
```

Явное объявление · строки 99–99

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-991248"></a>

## UE::Virtualization::IVirtualizationBackend::Connect

Source/Developer/Virtualization/Public/IVirtualizationBackend.h, строка 103 · function

```
void UE::Virtualization::IVirtualizationBackend::Connect()
```

Передаёт управление TryConnect с аргументами false. Сам вызов записан как отдельная инструкция.

AST · строки 103–106

```
105 Вызывает TryConnect(false)
```

<a id="sym-991249"></a>

## UE::Virtualization::IVirtualizationBackend::TryConnect

Source/Developer/Virtualization/Public/IVirtualizationBackend.h, строка 118 · function

```
EConnectionStatus UE::Virtualization::IVirtualizationBackend::TryConnect(bool bAllowReconnect)
```

AST · строки 118–130

```
120 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(IVirtualizationBackend::TryConnect)
122 Объявляет — UE::TUniqueLock _(ConnectionMutex);
124 Если ((bAllowReconnect && ConnectionStatus != EConnectionStatus::Connected) || (!bAllowReconnect && ConnectionStatus == EConnectionStatus::None))
126   Записывает в ConnectionStatus значение OnConnect()
129 Возвращает ConnectionStatus
```

<a id="sym-991250"></a>

## UE::Virtualization::IVirtualizationBackend::GetConnectionStatus

Source/Developer/Virtualization/Public/IVirtualizationBackend.h, строка 137 · function

```
EConnectionStatus UE::Virtualization::IVirtualizationBackend::GetConnectionStatus() const
```

AST · строки 137–141

```
139 Объявляет — UE::TUniqueLock _(ConnectionMutex);
140 Возвращает ConnectionStatus
```

<a id="sym-991251"></a>

## UE::Virtualization::IVirtualizationBackend::PushData

Source/Developer/Virtualization/Public/IVirtualizationBackend.h, строка 146 · prototype

```
bool UE::Virtualization::IVirtualizationBackend::PushData(TArrayView<FPushRequest> Requests,EPushFlags Flags)
```

Явное объявление · строки 146–146

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-991252"></a>

## UE::Virtualization::IVirtualizationBackend::PullData

Source/Developer/Virtualization/Public/IVirtualizationBackend.h, строка 171 · prototype

```
bool UE::Virtualization::IVirtualizationBackend::PullData(TArrayView<FPullRequest> Requests,EPullFlags Flags,FText & OutErrors)
```

Явное объявление · строки 171–171

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-991253"></a>

## UE::Virtualization::IVirtualizationBackend::DoesPayloadExist

Source/Developer/Virtualization/Public/IVirtualizationBackend.h, строка 180 · prototype

```
bool UE::Virtualization::IVirtualizationBackend::DoesPayloadExist(const FIoHash & Id)
```

Явное объявление · строки 180–180

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-991254"></a>

## UE::Virtualization::IVirtualizationBackend::DoPayloadsExist

Source/Developer/Virtualization/Public/IVirtualizationBackend.h, строка 192 · function

```
bool UE::Virtualization::IVirtualizationBackend::DoPayloadsExist(TArrayView<const FIoHash> PayloadIds,TArray<bool> & OutResults)
```

AST · строки 192–207

```
199 Вызывает OutResults.SetNum(PayloadIds.Num())
201 Цикл — for (int32 Index = 0; Index < PayloadIds.Num(); ++Index)
203   Записывает в OutResults[Index] значение DoesPayloadExist(PayloadIds[Index])
206 Возвращает true
```

<a id="sym-991255"></a>

## UE::Virtualization::IVirtualizationBackend::DisableOperation

Source/Developer/Virtualization/Public/IVirtualizationBackend.h, строка 216 · function

```
bool UE::Virtualization::IVirtualizationBackend::DisableOperation(EOperations Operation)
```

AST · строки 216–223

```
218 Объявляет — EOperations OriginalValue = SupportedOperations;
220 Вызывает EnumRemoveFlags(SupportedOperations, Operation)
222 Возвращает OriginalValue != SupportedOperations
```

<a id="sym-991256"></a>

## UE::Virtualization::IVirtualizationBackend::IsOperationSupported

Source/Developer/Virtualization/Public/IVirtualizationBackend.h, строка 229 · function

```
bool UE::Virtualization::IVirtualizationBackend::IsOperationSupported(EOperations Operation) const
```

Возвращает результат EnumHasAnyFlags с аргументами SupportedOperations, Operation. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 229–232

```
231 Возвращает EnumHasAnyFlags(SupportedOperations, Operation)
```

<a id="sym-991257"></a>

## UE::Virtualization::IVirtualizationBackend::SetOperationDebugState

Source/Developer/Virtualization/Public/IVirtualizationBackend.h, строка 235 · function

```
void UE::Virtualization::IVirtualizationBackend::SetOperationDebugState(EOperations Operation,bool bIsDisabled)
```

AST · строки 235–246

```
237 Если (bIsDisabled)
239   Вызывает EnumAddFlags(DebugDisabledOperations, Operation)
242 Иначе
244   Вызывает EnumRemoveFlags(DebugDisabledOperations, Operation)
```

<a id="sym-991258"></a>

## UE::Virtualization::IVirtualizationBackend::IsOperationDebugDisabled

Source/Developer/Virtualization/Public/IVirtualizationBackend.h, строка 249 · function

```
bool UE::Virtualization::IVirtualizationBackend::IsOperationDebugDisabled(EOperations Operation) const
```

Возвращает результат EnumHasAnyFlags с аргументами DebugDisabledOperations, Operation. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 249–252

```
251 Возвращает EnumHasAnyFlags(DebugDisabledOperations, Operation)
```

<a id="sym-991259"></a>

## UE::Virtualization::IVirtualizationBackend::GetConfigName

Source/Developer/Virtualization/Public/IVirtualizationBackend.h, строка 255 · function

```
const FString & UE::Virtualization::IVirtualizationBackend::GetConfigName() const
```

Границы Ctags · строки 255–258

```
257 Возвращает ConfigName
```

<a id="sym-991260"></a>

## UE::Virtualization::IVirtualizationBackend::GetDebugName

Source/Developer/Virtualization/Public/IVirtualizationBackend.h, строка 261 · function

```
const FString & UE::Virtualization::IVirtualizationBackend::GetDebugName() const
```

Границы Ctags · строки 261–264

```
263 Возвращает DebugName
```

<a id="sym-991261"></a>

## UE::Virtualization::IVirtualizationBackend::OnConnect

Source/Developer/Virtualization/Public/IVirtualizationBackend.h, строка 269 · prototype

```
EConnectionStatus UE::Virtualization::IVirtualizationBackend::OnConnect()
```

Явное объявление · строки 269–269

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-991262"></a>

## UE::Virtualization::IVirtualizationBackendFactory::CreateInstance

Source/Developer/Virtualization/Public/IVirtualizationBackend.h, строка 310 · prototype

```
TUniquePtr<IVirtualizationBackend> UE::Virtualization::IVirtualizationBackendFactory::CreateInstance(FStringView ProjectName,FStringView ConfigName)
```

Явное объявление · строки 310–310

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-991263"></a>

## UE::Virtualization::IVirtualizationBackendFactory::GetName

Source/Developer/Virtualization/Public/IVirtualizationBackend.h, строка 313 · prototype

```
FName UE::Virtualization::IVirtualizationBackendFactory::GetName()
```

Явное объявление · строки 313–313

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-991264"></a>

## UE::Virtualization::ENUM_CLASS_FLAGS

Source/Developer/Virtualization/Public/IVirtualizationBackend.h, строка 316 · prototype

```
UE::Virtualization::ENUM_CLASS_FLAGS(IVirtualizationBackend::EOperations)
```

[Одноимённые определения макроса](macros.md#macro-508)

<a id="sym-991265"></a>

## UE::Virtualization::Utils::PayloadIdToPath

Source/Developer/Virtualization/Public/VirtualizationUtilities.h, строка 34 · prototype

```
UE_API void UE::Virtualization::Utils::PayloadIdToPath(const FIoHash & Id,FStringBuilderBase & OutPath)
```

[Разбор связанной реализации](symbols-0992.md#sym-991231)

Комментарий исходника

```
Converts a FIoHash into a file path.

This utility will take an FIoHash and return a file path that is
3 directories deep. The first six characters of the id will be used to
create the directory names, with each directory using two characters.
The remaining thirty four characters will be used as the file name.
Lastly the extension '.payload' will be applied to complete the path/
Example: FIoHash 0139d6d5d477e32dfd2abd3c5bc8ea8507e8eef8 becomes
		01/39/d6/d5d477e32dfd2abd3c5bc8ea8507e8eef8.payload'

@param	Id The payload identifier used to create the file path.
@param	OutPath Will be reset and then assigned the resulting file path.
		The string builder must have a capacity of at least 52 characters 
to avoid reallocation.
```

<a id="sym-991266"></a>

## UE::Virtualization::Utils::PayloadIdToPath

Source/Developer/Virtualization/Public/VirtualizationUtilities.h, строка 44 · prototype

```
UE_API FString UE::Virtualization::Utils::PayloadIdToPath(const FIoHash & Id)
```

[Разбор связанной реализации](symbols-0992.md#sym-991232)

Комментарий исходника

```
Converts a FIoHash into a file path.

See above for further details

@param	Id The payload identifier used to create the file path.
@return	The resulting file path.
```

<a id="sym-991267"></a>

## UE::Virtualization::Utils::GetFormattedSystemError

Source/Developer/Virtualization/Public/VirtualizationUtilities.h, строка 53 · prototype

```
UE_API void UE::Virtualization::Utils::GetFormattedSystemError(FStringBuilderBase & SystemErrorMessage)
```

[Разбор связанной реализации](symbols-0992.md#sym-991233)

Комментарий исходника

```
Fill in the given string builder with the human readable message of the current system
code, followed by the code value itself.
In the system value is currently 0, then we assume that it was cleared before this was
able to be called and write that the error is unknown instead of assuming that the
operation was a success.
```

<a id="sym-991268"></a>

## UE::Virtualization::Utils::FindTrailerFailedReason

Source/Developer/Virtualization/Public/VirtualizationUtilities.h, строка 74 · prototype

```
UE_API ETrailerFailedReason UE::Virtualization::Utils::FindTrailerFailedReason(const FPackagePath & PackagePath)
```

[Разбор связанной реализации](symbols-0992.md#sym-991234)

Комментарий исходника

```
Utility that returns the reason why a given package does not have a package trailer.
Note that it does not actually try to load the trailer or validate that the trailer
is in fact missing and assumes that the caller previously attempted to a call to
load a trailer from the package but it failed.
```

<a id="sym-991269"></a>

## UE::Virtualization::Utils::ExpandEnvironmentVariables

Source/Developer/Virtualization/Public/VirtualizationUtilities.h, строка 81 · prototype

```
UE_API bool UE::Virtualization::Utils::ExpandEnvironmentVariables(FStringView InputPath,FStringBuilderBase & OutExpandedPath)
```

[Разбор связанной реализации](symbols-0992.md#sym-991235)

Комментарий исходника

```
Parse the given path and expand any environment variables found with the format
$(EnvVarName). If the variable cannot be found the function will return false 
and OutExpandedPath will be reset.
```

<a id="sym-991270"></a>

## UE::Virtualization::Utils::IsProcessInteractive

Source/Developer/Virtualization/Public/VirtualizationUtilities.h, строка 87 · prototype

```
UE_API bool UE::Virtualization::Utils::IsProcessInteractive()
```

[Разбор связанной реализации](symbols-0992.md#sym-991236)

Комментарий исходника

```
Returns true if the process is interactive and we should display error dialogs to
the user.
```

<a id="sym-991271"></a>

## UE::Virtualization::Utils::TryFindProject

Source/Developer/Virtualization/Public/VirtualizationUtilities.h, строка 100 · prototype

```
UE_API bool UE::Virtualization::Utils::TryFindProject(const FString & PackagePath,const FString & ProjectExtension,FString & OutProjectFilePath,FString & OutPluginFilePath)
```

[Разбор связанной реализации](symbols-0992.md#sym-991238)

Комментарий исходника

```
Find the project file for the project that contains the provided package file. Note that this only intended to work for package files as it makes
several assumptions about the path conventions in order to speed up the search.

@PackagePath			Path of a package file to start searching from. The file must be stored under a /content/ directory to be considered valid.
@ProjectExtension	The extension that the project file may have.
@OutProjectFilePath	The project path will be written to this string if found.
@OutPluginFilePath	If the package is stored in a plugin then the path to it's '.uplugin' file will be written to this string.

@return				True if a project file is found otherwise it will return false.
```

<a id="sym-991272"></a>

## UE::Virtualization::Utils::TryFindProject

Source/Developer/Virtualization/Public/VirtualizationUtilities.h, строка 113 · prototype

```
UE_API bool UE::Virtualization::Utils::TryFindProject(const FString & PackagePath,TConstArrayView<FString> ProjectExtensions,FString & OutProjectFilePath,FString & OutPluginFilePath)
```

[Разбор связанной реализации](symbols-0992.md#sym-991241)

Комментарий исходника

```
Find the project file for the project that contains the provided package file. Note that this only intended to work for package files as it makes
several assumptions about the path conventions in order to speed up the search.

@PackagePath			Path of a package file to start searching from. The file must be stored under a /content/ directory to be considered valid.
@ProjectExtensions	An array of potential extensions that the project file may have.
@OutProjectFilePath	The project path will be written to this string if found.
@OutPluginFilePath	If the package is stored in a plugin then the path to it's '.uplugin' file will be written to this string.

@return				True if a project file is found otherwise it will return false.
```

<a id="sym-991273"></a>

## FVisualGraphSubGraph::DumpDot

Source/Developer/VisualGraphUtils/Private/VisualGraph.cpp, строка 9 · function

```
FString FVisualGraphSubGraph::DumpDot(const FVisualGraph * InGraph,int32 InIndendation) const
```

AST · строки 9–68

```
11 Объявляет — FString EdgeContent;
13 Если (!Nodes.IsEmpty())
15   Перебор — for(const FVisualGraphEdge& Edge : InGraph->GetEdges())
17     Если (Nodes.Contains(Edge.GetSourceNode()) && Nodes.Contains(Edge.GetTargetNode()))
20       Обновляет EdgeContent операцией += с Edge.DumpDot(InGraph, InIndendation + 1)
25 Объявляет — FString SubGraphContent;
26 Перебор — for(const FVisualGraphSubGraph& SubGraph : InGraph->GetSubGraphs())
28   Если (SubGraph.GetParentGraphIndex() == GetIndex())
30     Обновляет SubGraphContent операцией += с SubGraph.DumpDot(InGraph, InIndendation + 1)
34 Если (EdgeContent.IsEmpty() && SubGraphContent.IsEmpty())
36   Возвращает FString()
39 Объявляет — const FString Indentation1 = DumpDotIndentation(InIndendation);
40 Объявляет — const FString Indentation2 = DumpDotIndentation(InIndendation + 1);
41 Объявляет — const FString ColorContent = DumpDotColor(GetColor());
42 Объявляет — const FString StyleContent = DumpDotStyle(GetStyle());
44 Объявляет — FString AttributeContent;
45 Если (DisplayName.IsSet())
47   Обновляет AttributeContent операцией += с FString::Printf(TEXT("%slabel = \"%s\";\n"), *Indentation2, *DisplayName.GetValue().ToString())
50 Если (!ColorContent.IsEmpty())
52   Обновляет AttributeContent операцией += с FString::Printf(TEXT("%scolor = %s;\n"), *Indentation2, *ColorContent)
55 Если (!StyleContent.IsEmpty())
57   Обновляет AttributeContent операцией += с FString::Printf(TEXT("%sstyle = %s;\n"), *Indentation2, *StyleContent)
61 Возвращает FString::Printf(TEXT("%ssubgraph cluster_%s {\n%s%s%s%s}\n"), *Indentation1, *GetName().ToString(), *AttributeContent, *EdgeContent, *SubGraphContent, *Indentation1 )
```

<a id="sym-991274"></a>

## FVisualGraph::FVisualGraph

Source/Developer/VisualGraphUtils/Private/VisualGraph.cpp, строка 74 · function

```
FVisualGraph::FVisualGraph(const FName & InName,const FName & InDisplayName)
```

AST · строки 74–79

```
76 Записывает в Name значение InName
77 Записывает в DisplayName значение InDisplayName
78 Записывает в Style значение EVisualGraphStyle::Filled
```

<a id="sym-991275"></a>

## FVisualGraph::AddNode

Source/Developer/VisualGraphUtils/Private/VisualGraph.cpp, строка 81 · function

```
int32 FVisualGraph::AddNode(const FName & InName,TOptional<FName> InDisplayName,TOptional<FLinearColor> InColor,TOptional<EVisualGraphShape> InShape,TOptional<EVisualGraphStyle> InStyle)
```

AST · строки 81–96

```
84 Вызывает RefreshNameMapIfNeeded(Nodes, NodeNameMap)
86 Объявляет — const FName UniqueName = GetUniqueName(InName, NodeNameMap);
87 Объявляет — FVisualGraphNode Node;
88 Записывает в Node.Name значение UniqueName
89 Записывает в Node.DisplayName значение InDisplayName
90 Записывает в Node.Color значение InColor
91 Записывает в Node.Shape значение InShape
92 Записывает в Node.Style значение InStyle
93 Записывает в Node.SubGraphIndex значение INDEX_NONE
95 Возвращает AddElement(Node, Nodes, NodeNameMap)
```

<a id="sym-991276"></a>

## FVisualGraph::AddEdge

Source/Developer/VisualGraphUtils/Private/VisualGraph.cpp, строка 98 · function

```
int32 FVisualGraph::AddEdge(int32 InSourceNode,int32 InTargetNode,EVisualGraphEdgeDirection InDirection,const FName & InName,TOptional<FName> InDisplayName,TOptional<FLinearColor> InColor,TOptional<EVisualGraphStyle> InStyle)
```

AST · строки 98–121

```
102 Вызывает RefreshNameMapIfNeeded(Edges, EdgeNameMap)
104 Объявляет — FName DesiredName = InName;
105 Если (DesiredName.IsNone())
107   Записывает в DesiredName значение TEXT("Edge")
110 Объявляет — const FName UniqueName = GetUniqueName(DesiredName, EdgeNameMap);
111 Объявляет — FVisualGraphEdge Edge;
112 Записывает в Edge.Name значение UniqueName
113 Записывает в Edge.DisplayName значение InDisplayName
114 Записывает в Edge.Color значение InColor
115 Записывает в Edge.Style значение InStyle
116 Записывает в Edge.SourceNode значение InSourceNode
117 Записывает в Edge.TargetNode значение InTargetNode
118 Записывает в Edge.Direction значение InDirection
120 Возвращает AddElement(Edge, Edges, EdgeNameMap)
```

<a id="sym-991277"></a>

## FVisualGraph::AddSubGraph

Source/Developer/VisualGraphUtils/Private/VisualGraph.cpp, строка 123 · function

```
int32 FVisualGraph::AddSubGraph(const FName & InName,TOptional<FName> InDisplayName,int32 InParentGraphIndex,TOptional<FLinearColor> InColor,TOptional<EVisualGraphStyle> InStyle,const TArray<int32> InNodes)
```

AST · строки 123–144

```
126 Вызывает RefreshNameMapIfNeeded(SubGraphs, SubGraphNameMap)
128 Объявляет — const FName UniqueName = GetUniqueName(InName, SubGraphNameMap);
129 Объявляет — FVisualGraphSubGraph SubGraph;
130 Записывает в SubGraph.Name значение UniqueName
131 Записывает в SubGraph.DisplayName значение InDisplayName
132 Записывает в SubGraph.Color значение InColor
133 Записывает в SubGraph.Style значение InStyle
134 Записывает в SubGraph.ParentGraphIndex значение InParentGraphIndex
136 Объявляет — const int32 SubGraphIndex = AddElement(SubGraph, SubGraphs, SubGraphNameMap);
138 Перебор — for(const int32 Node : InNodes)
140   Вызывает AddNodeToSubGraph(Node, SubGraphIndex)
143 Возвращает SubGraphIndex
```

<a id="sym-991278"></a>

## FVisualGraph::FindNode

Source/Developer/VisualGraphUtils/Private/VisualGraph.cpp, строка 146 · function

```
int32 FVisualGraph::FindNode(const FName & InName) const
```

AST · строки 146–153

```
148 Если (const int32* IndexPtr= NodeNameMap.Find(InName))
150   Возвращает *IndexPtr
152 Возвращает INDEX_NONE
```

<a id="sym-991279"></a>

## FVisualGraph::FindEdge

Source/Developer/VisualGraphUtils/Private/VisualGraph.cpp, строка 155 · function

```
int32 FVisualGraph::FindEdge(const FName & InName) const
```

AST · строки 155–162

```
157 Если (const int32* IndexPtr= EdgeNameMap.Find(InName))
159   Возвращает *IndexPtr
161 Возвращает INDEX_NONE
```

<a id="sym-991280"></a>

## FVisualGraph::FindSubGraph

Source/Developer/VisualGraphUtils/Private/VisualGraph.cpp, строка 164 · function

```
int32 FVisualGraph::FindSubGraph(const FName & InName) const
```

AST · строки 164–171

```
166 Если (const int32* IndexPtr= SubGraphNameMap.Find(InName))
168   Возвращает *IndexPtr
170 Возвращает INDEX_NONE
```

<a id="sym-991281"></a>

## FVisualGraph::AddNodeToSubGraph

Source/Developer/VisualGraphUtils/Private/VisualGraph.cpp, строка 173 · function

```
bool FVisualGraph::AddNodeToSubGraph(int32 InNodeIndex,int32 InSubGraphIndex)
```

AST · строки 173–189

```
175 Если (!Nodes.IsValidIndex(InNodeIndex))
177   Возвращает false
180 Если (!SubGraphs.IsValidIndex(InSubGraphIndex))
182   Возвращает false
185 Вызывает RemoveNodeFromSubGraph(InNodeIndex)
186 Вызывает SubGraphs[InSubGraphIndex].Nodes.Add(InNodeIndex)
187 Записывает в Nodes[InNodeIndex].SubGraphIndex значение InSubGraphIndex
188 Возвращает true
```

<a id="sym-991282"></a>

## FVisualGraph::RemoveNodeFromSubGraph

Source/Developer/VisualGraphUtils/Private/VisualGraph.cpp, строка 191 · function

```
bool FVisualGraph::RemoveNodeFromSubGraph(int32 InNodeIndex)
```

AST · строки 191–209

```
193 Если (!Nodes.IsValidIndex(InNodeIndex))
195   Возвращает false
197 Если (Nodes[InNodeIndex].SubGraphIndex == INDEX_NONE)
199   Возвращает false
201 Если (!SubGraphs.IsValidIndex(Nodes[InNodeIndex].SubGraphIndex))
203   Возвращает false
206 Вызывает SubGraphs[Nodes[InNodeIndex].SubGraphIndex].Nodes.Remove(InNodeIndex)
207 Записывает в Nodes[InNodeIndex].SubGraphIndex значение INDEX_NONE
208 Возвращает true
```

<a id="sym-991283"></a>

## FVisualGraph::DumpDot

Source/Developer/VisualGraphUtils/Private/VisualGraph.cpp, строка 211 · function

```
FString FVisualGraph::DumpDot(const FVisualGraph * InGraph,int32 InIndendation) const
```

AST · строки 211–289

```
213 Вызывает check(InGraph == this)
215 Объявляет — const FString Indentation = DumpDotIndentation(InIndendation);
216 Объявляет — const FString Indentation2 = DumpDotIndentation(InIndendation + 1);
218 Объявляет — const FString ColorContent = DumpDotColor(GetColor());
219 Объявляет — const FString StyleContent = DumpDotStyle(GetStyle());
220 Объявляет — FString AttributeContent;
221 Если (!ColorContent.IsEmpty())
223   Если (!AttributeContent.IsEmpty())
225     Обновляет AttributeContent операцией += с TEXT(", ")
227   Обновляет AttributeContent операцией += с FString::Printf(TEXT("color = %s"), *ColorContent)
229 Если (!StyleContent.IsEmpty())
231   Если (!AttributeContent.IsEmpty())
233     Обновляет AttributeContent операцией += с TEXT(", ")
235   Обновляет AttributeContent операцией += с FString::Printf(TEXT("style = %s"), *StyleContent)
237 Если (!AttributeContent.IsEmpty())
239   Записывает в AttributeContent значение FString::Printf(TEXT("%snode [ %s ];\n"), *Indentation2, *AttributeContent)
242 Объявляет — FString SubGraphContent;
243 Перебор — for(const FVisualGraphSubGraph& SubGraph : SubGraphs)
245   Если (SubGraph.GetParentGraphIndex() == INDEX_NONE)
247     Обновляет SubGraphContent операцией += с SubGraph.DumpDot(this, InIndendation + 1)
251 Объявляет — bool bIsDirectedGraph = true;
252 Объявляет — FString EdgeContent;
253 Перебор — for(const FVisualGraphEdge& Edge : Edges)
255   Если (Edge.GetDirection() == EVisualGraphEdgeDirection::BothWays)
257     Записывает в bIsDirectedGraph значение false
260   Объявляет — const FVisualGraphNode& SourceNode = Nodes[Edge.GetSourceNode()];
261   Объявляет — const FVisualGraphNode& TargetNode = Nodes[Edge.GetTargetNode()];
264   Если ((SourceNode.SubGraphIndex == TargetNode.SubGraphIndex) && (SourceNode.SubGraphIndex != INDEX_NONE))
267     Переходит к следующей итерации — continue;
270   Обновляет EdgeContent операцией += с Edge.DumpDot(this, InIndendation + 1)
273 Объявляет — FString NodeContent;
274 Перебор — for(const FVisualGraphNode& Node : Nodes)
276   Обновляет NodeContent операцией += с Node.DumpDot(this, InIndendation + 1)
279 Объявляет — const FString GraphToken = bIsDirectedGraph ? TEXT("digraph") : TEXT("graph");
280 Возвращает FString::Printf(TEXT("%s%s %s {\n%srankdir=\"LR\";\n%s%s%s%s%s}\n"), *Indentation, *GraphToken, *GetName().ToString(), *Indentation2, *AttributeContent, *SubGraphContent, *EdgeContent, *NodeContent, *Indentation )
```

<a id="sym-991284"></a>

## FVisualGraph::IsNameAvailable

Source/Developer/VisualGraphUtils/Private/VisualGraph.cpp, строка 291 · function

```
bool FVisualGraph::IsNameAvailable(const FName & InName,const TMap<FName,int32> & InMap)
```

AST · строки 291–294

```
293 Возвращает !InMap.Contains(InName)
```

<a id="sym-991285"></a>

## FVisualGraph::GetUniqueName

Source/Developer/VisualGraphUtils/Private/VisualGraph.cpp, строка 296 · function

```
FName FVisualGraph::GetUniqueName(const FName & InName,const TMap<FName,int32> & InMap)
```

AST · строки 296–307

```
298 Объявляет — const FName DesiredName = InName;
299 Объявляет — FName Name = DesiredName;
300 Объявляет — int32 Suffix = 0;
301 Цикл с условием — while (!IsNameAvailable(Name, InMap))
303   Операция — Suffix++
304   Записывает в Name значение *FString::Printf(TEXT("%s_%d"), *DesiredName.ToString(), Suffix)
306 Возвращает Name
```

<a id="sym-991286"></a>

## FVisualGraph::TransitiveReduction

Source/Developer/VisualGraphUtils/Private/VisualGraph.cpp, строка 309 · function

```
void FVisualGraph::TransitiveReduction(TFunction<bool (FVisualGraphEdge &)> KeepEdgeFunction)
```

AST · строки 309–360

```
312 Объявляет — TArray<int32> ValidEdge;
313 Вызывает ValidEdge.AddUninitialized(Nodes.Num() * Nodes.Num())
314 Цикл — for(int32 EdgeIndex = 0; EdgeIndex < ValidEdge.Num(); EdgeIndex++)
316   Записывает в ValidEdge[EdgeIndex] значение -1
318 Перебор — for(const FVisualGraphEdge& Edge : Edges)
320   Объявляет — const int32 EdgeIndex = Edge.GetSourceNode() * Nodes.Num() + Edge.GetTargetNode();
321   Записывает в ValidEdge[EdgeIndex] значение Edge.GetIndex()
325 Объявляет — TArray<int32> EdgesToRemove;
328 Перебор — for(const FVisualGraphNode& NodeA : Nodes)
330   Перебор — for(const FVisualGraphNode& NodeB : Nodes)
332     Перебор — for(const FVisualGraphNode& NodeC : Nodes)
334       Объявляет — const int32 EdgeIndexAB = NodeA.GetIndex() * Nodes.Num() + NodeB.GetIndex();
335       Объявляет — const int32 EdgeIndexBC = NodeB.GetIndex() * Nodes.Num() + NodeC.GetIndex();
336       Объявляет — const int32 EdgeIndexAC = NodeA.GetIndex() * Nodes.Num() + NodeC.GetIndex();
338       Если (ValidEdge[EdgeIndexAC] != INDEX_NONE && ValidEdge[EdgeIndexAB] != INDEX_NONE && ValidEdge[EdgeIndexBC] != INDEX_NONE)
342         Объявляет — const int32 EdgeIndex = ValidEdge[EdgeIndexAC];
343         Если (!KeepEdgeFunction(Edges[EdgeIndex]))
345           Вызывает EdgesToRemove.AddUnique(EdgeIndex)
347         Записывает в ValidEdge[EdgeIndexAC] значение INDEX_NONE
353 Вызывает Algo::Sort(EdgesToRemove)
354 Вызывает Algo::Reverse(EdgesToRemove)
356 Перебор — for(const int32 EdgeToRemove : EdgesToRemove)
358   Вызывает Edges.RemoveAt(EdgeToRemove)
```

<a id="sym-991287"></a>

## FVisualGraphEdge::DumpDot

Source/Developer/VisualGraphUtils/Private/VisualGraphEdge.cpp, строка 12 · function

```
FString FVisualGraphEdge::DumpDot(const FVisualGraph * InGraph,int32 InIndendation) const
```

AST · строки 12–67

```
14 Объявляет — const FString Indentation = DumpDotIndentation(InIndendation);
15 Объявляет — const FString ColorContent = DumpDotColor(GetColor());
16 Объявляет — const FString StyleContent = DumpDotStyle(GetStyle());
18 Объявляет — static const FString DigraphConnector = TEXT("->");
19 Объявляет — static const FString GraphConnector = TEXT("--");
20 Объявляет — const FString& ConnectorContent = (GetDirection() == EVisualGraphEdgeDirection::BothWays) ? GraphConnector : DigraphConnector;
22 Объявляет — FString SourceNodeName = InGraph->GetNodes()[GetSourceNode()].GetName().ToString();
23 Объявляет — FString TargetNodeName = InGraph->GetNodes()[GetTargetNode()].GetName().ToString();
25 Если (GetDirection() == EVisualGraphEdgeDirection::SourceToTarget)
27   Вызывает Swap(SourceNodeName, TargetNodeName)
30 Объявляет — FString AttributeContent;
31 Если (DisplayName.IsSet())
33   Обновляет AttributeContent операцией += с FString::Printf(TEXT("label = \"%s\""), *DisplayName.GetValue().ToString())
35 Если (Tooltip.IsSet())
37   Если (!AttributeContent.IsEmpty())
39     Обновляет AttributeContent операцией += с TEXT(", ")
41   Обновляет AttributeContent операцией += с FString::Printf(TEXT("tooltip = \"%s\""), *Tooltip.GetValue())
43 Если (!ColorContent.IsEmpty())
45   Если (!AttributeContent.IsEmpty())
47     Обновляет AttributeContent операцией += с TEXT(", ")
49   Обновляет AttributeContent операцией += с FString::Printf(TEXT("color = %s"), *ColorContent)
51 Если (!StyleContent.IsEmpty())
53   Если (!AttributeContent.IsEmpty())
55     Обновляет AttributeContent операцией += с TEXT(", ")
57   Обновляет AttributeContent операцией += с FString::Printf(TEXT("style = %s"), *StyleContent)
60 Если (!AttributeContent.IsEmpty())
62   Записывает в AttributeContent значение FString::Printf(TEXT(" [ %s ]"), *AttributeContent)
65 Возвращает FString::Printf(TEXT("%s%s %s %s%s;\n"), *Indentation, *SourceNodeName, *ConnectorContent, *TargetNodeName, *AttributeContent)
```

<a id="sym-991288"></a>

## FVisualGraphElement::DumpDotIndentation

Source/Developer/VisualGraphUtils/Private/VisualGraphElement.cpp, строка 12 · function

```
FString FVisualGraphElement::DumpDotIndentation(int32 InIndentation)
```

AST · строки 12–31

```
14 Вызывает check(InIndentation >= 0)
16 Объявляет — static TArray<FString> Indentations;
17 Цикл с условием — while(Indentations.Num() <= InIndentation)
19   Объявляет — const int32 Indentation = Indentations.Num();
20   Если (Indentation == 0)
22     Вызывает Indentations.Add(FString())
24   Иначе
26     Вызывает Indentations.Add(Indentations[Indentation - 1] + TEXT("  "))
30 Возвращает Indentations[InIndentation]
```

<a id="sym-991289"></a>

## FVisualGraphElement::DumpDotColor

Source/Developer/VisualGraphUtils/Private/VisualGraphElement.cpp, строка 33 · function

```
FString FVisualGraphElement::DumpDotColor(const TOptional<FLinearColor> & InColor)
```

AST · строки 33–207

```
35 Если (!InColor.IsSet())
37   Возвращает FString()
40 Объявляет — const FLinearColor Color = InColor.GetValue();
42 Объявляет — static TMap<FName, FLinearColor> ColorScheme;
43 Если (ColorScheme.IsEmpty())
45   Вызывает ColorScheme.Add(TEXT("alice blue"), FColor::FromHex(TEXT("#F0F8FF")))
46   Вызывает ColorScheme.Add(TEXT("antique white"), FColor::FromHex(TEXT("#FAEBD7")))
48   Вызывает ColorScheme.Add(TEXT("aquamarine"), FColor::FromHex(TEXT("#7FFFD4")))
49   Вызывает ColorScheme.Add(TEXT("azure"), FColor::FromHex(TEXT("#F0FFFF")))
50   Вызывает ColorScheme.Add(TEXT("beige"), FColor::FromHex(TEXT("#F5F5DC")))
51   Вызывает ColorScheme.Add(TEXT("bisque"), FColor::FromHex(TEXT("#FFE4C4")))
52   Вызывает ColorScheme.Add(TEXT("black"), FColor::FromHex(TEXT("#000000")))
53   Вызывает ColorScheme.Add(TEXT("blanched almond"), FColor::FromHex(TEXT("#FFEBCD")))
54   Вызывает ColorScheme.Add(TEXT("blue"), FColor::FromHex(TEXT("#0000FF")))
55   Вызывает ColorScheme.Add(TEXT("blue violet"), FColor::FromHex(TEXT("#8A2BE2")))
56   Вызывает ColorScheme.Add(TEXT("brown"), FColor::FromHex(TEXT("#A52A2A")))
57   Вызывает ColorScheme.Add(TEXT("burlywood"), FColor::FromHex(TEXT("#DEB887")))
58   Вызывает ColorScheme.Add(TEXT("cadet blue"), FColor::FromHex(TEXT("#5F9EA0")))
59   Вызывает ColorScheme.Add(TEXT("chartreuse"), FColor::FromHex(TEXT("#7FFF00")))
60   Вызывает ColorScheme.Add(TEXT("chocolate"), FColor::FromHex(TEXT("#D2691E")))
61   Вызывает ColorScheme.Add(TEXT("coral"), FColor::FromHex(TEXT("#FF7F50")))
62   Вызывает ColorScheme.Add(TEXT("cornflower blue"), FColor::FromHex(TEXT("#6495ED")))
63   Вызывает ColorScheme.Add(TEXT("cornsilk"), FColor::FromHex(TEXT("#FFF8DC")))
64   Вызывает ColorScheme.Add(TEXT("crimson"), FColor::FromHex(TEXT("#DC143C")))
65   Вызывает ColorScheme.Add(TEXT("cyan"), FColor::FromHex(TEXT("#00FFFF")))
66   Вызывает ColorScheme.Add(TEXT("dark blue"), FColor::FromHex(TEXT("#00008B")))
67   Вызывает ColorScheme.Add(TEXT("dark cyan"), FColor::FromHex(TEXT("#008B8B")))
68   Вызывает ColorScheme.Add(TEXT("dark goldenrod"), FColor::FromHex(TEXT("#B8860B")))
69   Вызывает ColorScheme.Add(TEXT("dark gray"), FColor::FromHex(TEXT("#A9A9A9")))
70   Вызывает ColorScheme.Add(TEXT("dark green"), FColor::FromHex(TEXT("#006400")))
71   Вызывает ColorScheme.Add(TEXT("dark khaki"), FColor::FromHex(TEXT("#BDB76B")))
72   Вызывает ColorScheme.Add(TEXT("dark magenta"), FColor::FromHex(TEXT("#8B008B")))
73   Вызывает ColorScheme.Add(TEXT("dark olive green"), FColor::FromHex(TEXT("#556B2F")))
74   Вызывает ColorScheme.Add(TEXT("dark orange"), FColor::FromHex(TEXT("#FF8C00")))
75   Вызывает ColorScheme.Add(TEXT("dark orchid"), FColor::FromHex(TEXT("#9932CC")))
76   Вызывает ColorScheme.Add(TEXT("dark red"), FColor::FromHex(TEXT("#8B0000")))
77   Вызывает ColorScheme.Add(TEXT("dark salmon"), FColor::FromHex(TEXT("#E9967A")))
78   Вызывает ColorScheme.Add(TEXT("dark sea green"), FColor::FromHex(TEXT("#8FBC8F")))
79   Вызывает ColorScheme.Add(TEXT("dark slate blue"), FColor::FromHex(TEXT("#483D8B")))
80   Вызывает ColorScheme.Add(TEXT("dark slate gray"), FColor::FromHex(TEXT("#2F4F4F")))
81   Вызывает ColorScheme.Add(TEXT("dark turquoise"), FColor::FromHex(TEXT("#00CED1")))
82   Вызывает ColorScheme.Add(TEXT("dark violet"), FColor::FromHex(TEXT("#9400D3")))
83   Вызывает ColorScheme.Add(TEXT("deep pink"), FColor::FromHex(TEXT("#FF1493")))
84   Вызывает ColorScheme.Add(TEXT("deep sky blue"), FColor::FromHex(TEXT("#00BFFF")))
85   Вызывает ColorScheme.Add(TEXT("dim gray"), FColor::FromHex(TEXT("#696969")))
86   Вызывает ColorScheme.Add(TEXT("dodger blue"), FColor::FromHex(TEXT("#1E90FF")))
87   Вызывает ColorScheme.Add(TEXT("firebrick"), FColor::FromHex(TEXT("#B22222")))
88   Вызывает ColorScheme.Add(TEXT("floral white"), FColor::FromHex(TEXT("#FFFAF0")))
89   Вызывает ColorScheme.Add(TEXT("forest green"), FColor::FromHex(TEXT("#228B22")))
90   Вызывает ColorScheme.Add(TEXT("fuchsia"), FColor::FromHex(TEXT("#FF00FF")))
91   Вызывает ColorScheme.Add(TEXT("gainsboro"), FColor::FromHex(TEXT("#DCDCDC")))
92   Вызывает ColorScheme.Add(TEXT("ghost white"), FColor::FromHex(TEXT("#F8F8FF")))
93   Вызывает ColorScheme.Add(TEXT("gold"), FColor::FromHex(TEXT("#FFD700")))
94   Вызывает ColorScheme.Add(TEXT("goldenrod"), FColor::FromHex(TEXT("#DAA520")))
95   Вызывает ColorScheme.Add(TEXT("gray"), FColor::FromHex(TEXT("#BEBEBE")))
96   Вызывает ColorScheme.Add(TEXT("web gray"), FColor::FromHex(TEXT("#808080")))
97   Вызывает ColorScheme.Add(TEXT("green"), FColor::FromHex(TEXT("#00FF00")))
98   Вызывает ColorScheme.Add(TEXT("web green"), FColor::FromHex(TEXT("#008000")))
99   Вызывает ColorScheme.Add(TEXT("green yellow"), FColor::FromHex(TEXT("#ADFF2F")))
100   Вызывает ColorScheme.Add(TEXT("honeydew"), FColor::FromHex(TEXT("#F0FFF0")))
101   Вызывает ColorScheme.Add(TEXT("hot pink"), FColor::FromHex(TEXT("#FF69B4")))
102   Вызывает ColorScheme.Add(TEXT("indian red"), FColor::FromHex(TEXT("#CD5C5C")))
103   Вызывает ColorScheme.Add(TEXT("indigo"), FColor::FromHex(TEXT("#4B0082")))
104   Вызывает ColorScheme.Add(TEXT("ivory"), FColor::FromHex(TEXT("#FFFFF0")))
105   Вызывает ColorScheme.Add(TEXT("khaki"), FColor::FromHex(TEXT("#F0E68C")))
106   Вызывает ColorScheme.Add(TEXT("lavender"), FColor::FromHex(TEXT("#E6E6FA")))
107   Вызывает ColorScheme.Add(TEXT("lavender blush"), FColor::FromHex(TEXT("#FFF0F5")))
108   Вызывает ColorScheme.Add(TEXT("lawn green"), FColor::FromHex(TEXT("#7CFC00")))
109   Вызывает ColorScheme.Add(TEXT("lemon chiffon"), FColor::FromHex(TEXT("#FFFACD")))
110   Вызывает ColorScheme.Add(TEXT("light blue"), FColor::FromHex(TEXT("#ADD8E6")))
111   Вызывает ColorScheme.Add(TEXT("light coral"), FColor::FromHex(TEXT("#F08080")))
112   Вызывает ColorScheme.Add(TEXT("light cyan"), FColor::FromHex(TEXT("#E0FFFF")))
113   Вызывает ColorScheme.Add(TEXT("light goldenrod"), FColor::FromHex(TEXT("#FAFAD2")))
114   Вызывает ColorScheme.Add(TEXT("light gray"), FColor::FromHex(TEXT("#D3D3D3")))
115   Вызывает ColorScheme.Add(TEXT("light green"), FColor::FromHex(TEXT("#90EE90")))
116   Вызывает ColorScheme.Add(TEXT("light pink"), FColor::FromHex(TEXT("#FFB6C1")))
117   Вызывает ColorScheme.Add(TEXT("light salmon"), FColor::FromHex(TEXT("#FFA07A")))
118   Вызывает ColorScheme.Add(TEXT("light sea green"), FColor::FromHex(TEXT("#20B2AA")))
119   Вызывает ColorScheme.Add(TEXT("light sky blue"), FColor::FromHex(TEXT("#87CEFA")))
120   Вызывает ColorScheme.Add(TEXT("light slate gray"), FColor::FromHex(TEXT("#778899")))
121   Вызывает ColorScheme.Add(TEXT("light steel blue"), FColor::FromHex(TEXT("#B0C4DE")))
122   Вызывает ColorScheme.Add(TEXT("light yellow"), FColor::FromHex(TEXT("#FFFFE0")))
123   Вызывает ColorScheme.Add(TEXT("lime"), FColor::FromHex(TEXT("#00FF00")))
124   Вызывает ColorScheme.Add(TEXT("lime green"), FColor::FromHex(TEXT("#32CD32")))
125   Вызывает ColorScheme.Add(TEXT("linen"), FColor::FromHex(TEXT("#FAF0E6")))
126   Вызывает ColorScheme.Add(TEXT("magenta"), FColor::FromHex(TEXT("#FF00FF")))
127   Вызывает ColorScheme.Add(TEXT("maroon"), FColor::FromHex(TEXT("#B03060")))
128   Вызывает ColorScheme.Add(TEXT("web maroon"), FColor::FromHex(TEXT("#800000")))
129   Вызывает ColorScheme.Add(TEXT("medium aquamarine"), FColor::FromHex(TEXT("#66CDAA")))
130   Вызывает ColorScheme.Add(TEXT("medium blue"), FColor::FromHex(TEXT("#0000CD")))
131   Вызывает ColorScheme.Add(TEXT("medium orchid"), FColor::FromHex(TEXT("#BA55D3")))
132   Вызывает ColorScheme.Add(TEXT("medium purple"), FColor::FromHex(TEXT("#9370DB")))
133   Вызывает ColorScheme.Add(TEXT("medium sea green"), FColor::FromHex(TEXT("#3CB371")))
134   Вызывает ColorScheme.Add(TEXT("medium slate blue"), FColor::FromHex(TEXT("#7B68EE")))
135   Вызывает ColorScheme.Add(TEXT("medium spring green"), FColor::FromHex(TEXT("#00FA9A")))
136   Вызывает ColorScheme.Add(TEXT("medium turquoise"), FColor::FromHex(TEXT("#48D1CC")))
137   Вызывает ColorScheme.Add(TEXT("medium violet red"), FColor::FromHex(TEXT("#C71585")))
138   Вызывает ColorScheme.Add(TEXT("midnight blue"), FColor::FromHex(TEXT("#191970")))
139   Вызывает ColorScheme.Add(TEXT("mint cream"), FColor::FromHex(TEXT("#F5FFFA")))
140   Вызывает ColorScheme.Add(TEXT("misty rose"), FColor::FromHex(TEXT("#FFE4E1")))
141   Вызывает ColorScheme.Add(TEXT("moccasin"), FColor::FromHex(TEXT("#FFE4B5")))
142   Вызывает ColorScheme.Add(TEXT("navajo white"), FColor::FromHex(TEXT("#FFDEAD")))
143   Вызывает ColorScheme.Add(TEXT("navy blue"), FColor::FromHex(TEXT("#000080")))
144   Вызывает ColorScheme.Add(TEXT("old lace"), FColor::FromHex(TEXT("#FDF5E6")))
145   Вызывает ColorScheme.Add(TEXT("olive"), FColor::FromHex(TEXT("#808000")))
146   Вызывает ColorScheme.Add(TEXT("olive drab"), FColor::FromHex(TEXT("#6B8E23")))
147   Вызывает ColorScheme.Add(TEXT("orange"), FColor::FromHex(TEXT("#FFA500")))
148   Вызывает ColorScheme.Add(TEXT("orange red"), FColor::FromHex(TEXT("#FF4500")))
149   Вызывает ColorScheme.Add(TEXT("orchid"), FColor::FromHex(TEXT("#DA70D6")))
150   Вызывает ColorScheme.Add(TEXT("pale goldenrod"), FColor::FromHex(TEXT("#EEE8AA")))
151   Вызывает ColorScheme.Add(TEXT("pale green"), FColor::FromHex(TEXT("#98FB98")))
152   Вызывает ColorScheme.Add(TEXT("pale turquoise"), FColor::FromHex(TEXT("#AFEEEE")))
153   Вызывает ColorScheme.Add(TEXT("pale violet red"), FColor::FromHex(TEXT("#DB7093")))
154   Вызывает ColorScheme.Add(TEXT("papaya whip"), FColor::FromHex(TEXT("#FFEFD5")))
155   Вызывает ColorScheme.Add(TEXT("peach puff"), FColor::FromHex(TEXT("#FFDAB9")))
156   Вызывает ColorScheme.Add(TEXT("peru"), FColor::FromHex(TEXT("#CD853F")))
157   Вызывает ColorScheme.Add(TEXT("pink"), FColor::FromHex(TEXT("#FFC0CB")))
158   Вызывает ColorScheme.Add(TEXT("plum"), FColor::FromHex(TEXT("#DDA0DD")))
159   Вызывает ColorScheme.Add(TEXT("powder blue"), FColor::FromHex(TEXT("#B0E0E6")))
160   Вызывает ColorScheme.Add(TEXT("purple"), FColor::FromHex(TEXT("#A020F0")))
161   Вызывает ColorScheme.Add(TEXT("web purple"), FColor::FromHex(TEXT("#800080")))
162   Вызывает ColorScheme.Add(TEXT("rebecca purple"), FColor::FromHex(TEXT("#663399")))
163   Вызывает ColorScheme.Add(TEXT("red"), FColor::FromHex(TEXT("#FF0000")))
164   Вызывает ColorScheme.Add(TEXT("rosy brown"), FColor::FromHex(TEXT("#BC8F8F")))
165   Вызывает ColorScheme.Add(TEXT("royal blue"), FColor::FromHex(TEXT("#4169E1")))
166   Вызывает ColorScheme.Add(TEXT("saddle brown"), FColor::FromHex(TEXT("#8B4513")))
167   Вызывает ColorScheme.Add(TEXT("salmon"), FColor::FromHex(TEXT("#FA8072")))
168   Вызывает ColorScheme.Add(TEXT("sandy brown"), FColor::FromHex(TEXT("#F4A460")))
169   Вызывает ColorScheme.Add(TEXT("sea green"), FColor::FromHex(TEXT("#2E8B57")))
170   Вызывает ColorScheme.Add(TEXT("seashell"), FColor::FromHex(TEXT("#FFF5EE")))
171   Вызывает ColorScheme.Add(TEXT("sienna"), FColor::FromHex(TEXT("#A0522D")))
172   Вызывает ColorScheme.Add(TEXT("silver"), FColor::FromHex(TEXT("#C0C0C0")))
173   Вызывает ColorScheme.Add(TEXT("sky blue"), FColor::FromHex(TEXT("#87CEEB")))
174   Вызывает ColorScheme.Add(TEXT("slate blue"), FColor::FromHex(TEXT("#6A5ACD")))
175   Вызывает ColorScheme.Add(TEXT("slate gray"), FColor::FromHex(TEXT("#708090")))
176   Вызывает ColorScheme.Add(TEXT("snow"), FColor::FromHex(TEXT("#FFFAFA")))
177   Вызывает ColorScheme.Add(TEXT("spring green"), FColor::FromHex(TEXT("#00FF7F")))
178   Вызывает ColorScheme.Add(TEXT("steel blue"), FColor::FromHex(TEXT("#4682B4")))
179   Вызывает ColorScheme.Add(TEXT("tan"), FColor::FromHex(TEXT("#D2B48C")))
180   Вызывает ColorScheme.Add(TEXT("teal"), FColor::FromHex(TEXT("#008080")))
181   Вызывает ColorScheme.Add(TEXT("thistle"), FColor::FromHex(TEXT("#D8BFD8")))
182   Вызывает ColorScheme.Add(TEXT("tomato"), FColor::FromHex(TEXT("#FF6347")))
183   Вызывает ColorScheme.Add(TEXT("turquoise"), FColor::FromHex(TEXT("#40E0D0")))
184   Вызывает ColorScheme.Add(TEXT("violet"), FColor::FromHex(TEXT("#EE82EE")))
185   Вызывает ColorScheme.Add(TEXT("wheat"), FColor::FromHex(TEXT("#F5DEB3")))
186   Вызывает ColorScheme.Add(TEXT("white"), FColor::FromHex(TEXT("#FFFFFF")))
187   Вызывает ColorScheme.Add(TEXT("white smoke"), FColor::FromHex(TEXT("#F5F5F5")))
188   Вызывает ColorScheme.Add(TEXT("yellow"), FColor::FromHex(TEXT("#FFFF00")))
189   Вызывает ColorScheme.Add(TEXT("yellow green"), FColor::FromHex(TEXT("#9ACD32")))
192 Объявляет — FName SchemeName = NAME_None;
193 Объявляет — float MinDelta = FLT_MAX;
194 Перебор — for(const TPair<FName, FLinearColor>& Pair : ColorScheme)
196   Объявляет — const float Delta = FLinearColor::Dist(Pair.Value, Color);
197   Если (MinDelta > Delta)
199     Записывает в MinDelta значение Delta
200     Записывает в SchemeName значение Pair.Key
204 Объявляет — FString SchemeString = SchemeName.ToString();
205 Вызывает SchemeString.RemoveSpacesInline()
206 Возвращает SchemeString
```

<a id="sym-991290"></a>

## FVisualGraphElement::DumpDotShape

Source/Developer/VisualGraphUtils/Private/VisualGraphElement.cpp, строка 209 · function

```
FString FVisualGraphElement::DumpDotShape(const TOptional<EVisualGraphShape> & InShape)
```

AST · строки 209–216

```
211 Если (!InShape.IsSet())
213   Возвращает FString()
215 Возвращает StaticEnum<EVisualGraphShape>()->GetDisplayNameTextByValue((int64)InShape.GetValue()).ToString().ToLower()
```

<a id="sym-991291"></a>

## FVisualGraphElement::DumpDotStyle

Source/Developer/VisualGraphUtils/Private/VisualGraphElement.cpp, строка 218 · function

```
FString FVisualGraphElement::DumpDotStyle(const TOptional<EVisualGraphStyle> & InStyle)
```

AST · строки 218–225

```
220 Если (!InStyle.IsSet())
222   Возвращает FString()
224 Возвращает StaticEnum<EVisualGraphStyle>()->GetDisplayNameTextByValue((int64)InStyle.GetValue()).ToString().ToLower()
```

<a id="sym-991292"></a>

## FVisualGraphNode::DumpDot

Source/Developer/VisualGraphUtils/Private/VisualGraphNode.cpp, строка 10 · function

```
FString FVisualGraphNode::DumpDot(const FVisualGraph * InGraph,int32 InIndendation) const
```

AST · строки 10–74

```
12 Объявляет — const FString Indentation = DumpDotIndentation(InIndendation);
13 Объявляет — const FString StyleContent = DumpDotStyle(GetStyle());
14 Объявляет — const FString ShapeContent = DumpDotShape(GetShape());
15 Объявляет — const FString ColorContent = DumpDotColor(GetColor());
17 Объявляет — FString AttributeContent;
18 Если (DisplayName.IsSet())
20   Обновляет AttributeContent операцией += с FString::Printf(TEXT("label = \"%s\""), *DisplayName.GetValue().ToString())
22 Если (Tooltip.IsSet())
24   Если (!AttributeContent.IsEmpty())
26     Обновляет AttributeContent операцией += с TEXT(", ")
28   Обновляет AttributeContent операцией += с FString::Printf(TEXT("tooltip = \"%s\""), *Tooltip.GetValue())
30 Если (!StyleContent.IsEmpty())
32   Если (!AttributeContent.IsEmpty())
34     Обновляет AttributeContent операцией += с TEXT(", ")
36   Обновляет AttributeContent операцией += с FString::Printf(TEXT("style = %s"), *StyleContent)
38 Если (!ShapeContent.IsEmpty())
40   Если (!AttributeContent.IsEmpty())
42     Обновляет AttributeContent операцией += с TEXT(", ")
44   Обновляет AttributeContent операцией += с FString::Printf(TEXT("shape = %s"), *ShapeContent)
46 Если (!ColorContent.IsEmpty())
48   Если (!AttributeContent.IsEmpty())
50     Обновляет AttributeContent операцией += с TEXT(", ")
52   Обновляет AttributeContent операцией += с FString::Printf(TEXT("color = %s"), *ColorContent)
54   Если (GetColor().IsSet())
56     Если (!GetStyle().IsSet() || GetStyle().GetValue() == EVisualGraphStyle::Filled)
58       Объявляет — const FLinearColor CurrentColor = GetColor().GetValue();
59       Объявляет — const float Brightness = (0.299f * CurrentColor.R + 0.587f * CurrentColor.G + 0.114f * CurrentColor.B);
60       Если (Brightness < 0.5f)
62         Обновляет AttributeContent операцией += с TEXT(", fontcolor = white")
68 Если (!AttributeContent.IsEmpty())
70   Записывает в AttributeContent значение FString::Printf(TEXT(" [ %s ]"), *AttributeContent)
73 Возвращает FString::Printf(TEXT("%s%s%s;\n"), *Indentation, *GetName().ToString(), *AttributeContent)
```

<a id="sym-991293"></a>

## __anon8d54fe290102

Source/Developer/VisualGraphUtils/Private/VisualGraphObjectUtils.cpp, строка 27 · function

```
__anon8d54fe290102(const TArray<FString>& InParams, UWorld* InWorld)
```

Лямбда AST · строки 27–54

```
26 Захват лямбды — []
28 Если (InParams.Num() == 0)
30   Вызывает UE_LOGF(LogVisualGraphUtils, Error, "Unsufficient parameters. Command usage:")
31   Вызывает UE_LOGF(LogVisualGraphUtils, Error, "Example: VisualGraphUtils.Object.LogClassNames skeletal material")
32   Вызывает UE_LOGF(LogVisualGraphUtils, Error, "Provide one or more search tokens for case insensitive search within all known (loaded) class names.")
33   Завершает вызов без значения
36 Объявляет — FString ClipboardContent;
38 Перебор — for(const FString& SearchToken : InParams)
40   Цикл — for (TObjectIterator<UClass> ClassIt; ClassIt; ++ClassIt)
42     Если (ClassIt->GetName().Contains(SearchToken, ESearchCase::IgnoreCase))
44       Объявляет — const FString PathName = ClassIt->GetPathName();
45       Обновляет ClipboardContent операцией += с PathName + TEXT("\n")
46       Вызывает UE_LOGF(LogVisualGraphUtils, Display, "Found Class %ls", *PathName)
51 Вызывает FPlatformApplicationMisc::ClipboardCopy(*ClipboardContent)
53 Вызывает UE_LOGF(LogVisualGraphUtils, Display, "The content has also been copied to the clipboard.")
```

<a id="sym-991294"></a>

## __anon8d54fe290202

Source/Developer/VisualGraphUtils/Private/VisualGraphObjectUtils.cpp, строка 62 · function

```
__anon8d54fe290202(const TArray<FString>& InParams, UWorld* InWorld)
```

Лямбда AST · строки 62–93

```
61 Захват лямбды — []
63 Если (InParams.Num() == 0)
65   Вызывает UE_LOGF(LogVisualGraphUtils, Error, "Unsufficient parameters. Command usage:")
66   Вызывает UE_LOGF(LogVisualGraphUtils, Error, "Example: VisualGraphUtils.Object.LogInstancesOfClass /Script/Engine.EdGraphNode")
67   Вызывает UE_LOGF(LogVisualGraphUtils, Error, "Provide one or more class path names")
68   Завершает вызов без значения
71 Объявляет — FString ClipboardContent;
72 Перебор — for(const FString& ObjectPathName : InParams)
74   Если (UClass* Class = UClass::TryFindTypeSlow<UClass>(ObjectPathName))
76     Вызывает ForEachObjectOfClass(Class, [&ClipboardContent](UObject* ObjectOfClass) { const FString PathName = ObjectOfClass->GetPathName(); ClipboardContent += PathName + TEXT("\n"); UE_LOGF(LogVisualGraphUtils, Display, "Found Instance %ls", *PathName); }, true, RF_NoFlags)
83   Иначе
85     Вызывает UE_LOGF(LogVisualGraphUtils, Error, "Class with pathname '%ls' not found.", *ObjectPathName)
86     Завершает вызов без значения
90 Вызывает FPlatformApplicationMisc::ClipboardCopy(*ClipboardContent)
92 Вызывает UE_LOGF(LogVisualGraphUtils, Display, "The content has also been copied to the clipboard.")
```

<a id="sym-991295"></a>

## __anon8d54fe290202::__anon8d54fe290302

Source/Developer/VisualGraphUtils/Private/VisualGraphObjectUtils.cpp, строка 77 · function

```
__anon8d54fe290202::__anon8d54fe290302(UObject* ObjectOfClass)
```

Лямбда AST · строки 77–81

```
76 Захват лямбды — [&ClipboardContent]
78 Объявляет — const FString PathName = ObjectOfClass->GetPathName();
79 Обновляет ClipboardContent операцией += с PathName + TEXT("\n")
80 Вызывает UE_LOGF(LogVisualGraphUtils, Display, "Found Instance %ls", *PathName)
```

<a id="sym-991296"></a>

## __anon8d54fe290402

Source/Developer/VisualGraphUtils/Private/VisualGraphObjectUtils.cpp, строка 101 · function

```
__anon8d54fe290402(const TArray<FString>& InParams, UWorld* InWorld)
```

Лямбда AST · строки 101–215

```
100 Захват лямбды — []
102 Если (InParams.Num() == 0)
104   Вызывает UE_LOGF(LogVisualGraphUtils, Error, "Unsufficient parameters. Command usage:")
105   Вызывает UE_LOGF(LogVisualGraphUtils, Error, "Example: VisualGraphUtils.Object.CollectReferences /Game/Animation/ControlRig/BasicControls_CtrlRig skip=/Script/RigVMDeveloper.RigVMNode skip=/Script/RigVMDeveloper.RigVMLink skip=/Script/Engine.EdGraph skip=/Script/Engine.EdGraphNode withinpackageonly")
106   Вызывает UE_LOGF(LogVisualGraphUtils, Error, "Provide one or more path names for packages or objects to collect all references.")
107   Вызывает UE_LOGF(LogVisualGraphUtils, Error, "Optionally provide one or more path names for classes / outers to skip using the skip= token.")
108   Вызывает UE_LOGF(LogVisualGraphUtils, Error, "Use the the withinpackageonly token to limit the search within the source package(s) only.")
109   Вызывает UE_LOGF(LogVisualGraphUtils, Error, "Use the the skipchildren token to skip following objects within each outer (children).")
110   Вызывает UE_LOGF(LogVisualGraphUtils, Error, "Use the the skipreferences token to skip following direct references.")
111   Завершает вызов без значения
114 Объявляет — bool bTraverseOuters = true;
115 Объявляет — bool bCollectReferences = true;
116 Объявляет — bool bWithinPackageOnly = false;
118 Объявляет — TArray<FString> ObjectPathNames;
119 Объявляет — TArray<FString> SkipPathNames;
120 Перебор — for(const FString& InParam : InParams)
122   Объявляет — static const FString ObjectPathToken = TEXT("path");
123   Объявляет — static const FString SkipToken = TEXT("skip");
124   Объявляет — static const FString SkipChildrenToken = TEXT("skipchildren");
125   Объявляет — static const FString SkipReferencesToken = TEXT("skipreferences");
126   Объявляет — static const FString WithinPackageOnlyToken = TEXT("withinpackageonly");
127   Объявляет — FString Token = ObjectPathToken;
128   Объявляет — FString Content = InParam;
130   Если (InParam.Contains(TEXT("=")))
132     Объявляет — const int32 Pos = InParam.Find(TEXT("="));
133     Записывает в Token значение InParam.Left(Pos)
134     Записывает в Content значение InParam.Mid(Pos+1)
135     Вызывает Token.TrimStartAndEndInline()
136     Вызывает Token.ToLowerInline()
137     Вызывает Content.TrimStartAndEndInline()
139   Иначе
139     Если (InParam.ToLower() == SkipChildrenToken)
141       Записывает в bTraverseOuters значение false
142       Переходит к следующей итерации — continue;
144     Иначе
144       Если (InParam.ToLower() == SkipReferencesToken)
146         Записывает в bCollectReferences значение false
147         Переходит к следующей итерации — continue;
149       Иначе
149         Если (InParam.ToLower() == WithinPackageOnlyToken)
151           Записывает в bWithinPackageOnly значение true
152           Переходит к следующей итерации — continue;
155   Если (Token == ObjectPathToken)
157     Вызывает ObjectPathNames.Add(Content)
159   Иначе
159     Если (Token == SkipToken)
161       Вызывает SkipPathNames.Add(Content)
165 Объявляет — TArray<UObject*> Objects;
166 Объявляет — TArray<UObject*> OutersToUse;
167 Перебор — for(const FString& ObjectPathName : ObjectPathNames)
169   Вызывает UE_CLOGF(FPackageName::IsShortPackageName(ObjectPathName), LogVisualGraphUtils, Warning, "Expected path name but got short name: \"%ls\"", *ObjectPathName)
170   Если (UObject* Object = FindObject<UObject>(nullptr, *ObjectPathName, EFindObjectFlags::None))
172     Вызывает Objects.Add(Object)
174     Если (bWithinPackageOnly)
176       Вызывает OutersToUse.AddUnique(Object->GetOutermost())
179   Иначе
181     Вызывает UE_LOGF(LogVisualGraphUtils, Error, "Object with pathname '%ls' not found.", *ObjectPathName)
182     Завершает вызов без значения
186 Объявляет — TArray<UClass*> ClassesToSkip;
187 Объявляет — TArray<UObject*> OutersToSkip;
188 Перебор — for(const FString& SkipPathName : SkipPathNames)
190   Вызывает UE_CLOGF(FPackageName::IsShortPackageName(SkipPathName), LogVisualGraphUtils, Warning, "Expected path name but got short name: \"%ls\"", *SkipPathName)
191   Если (UObject* ObjectToSkip = FindObject<UObject>(nullptr, *SkipPathName, EFindObjectFlags::None))
193     Если (UClass* ClassToSkip = Cast<UClass>(ObjectToSkip))
195       Вызывает ClassesToSkip.Add(ClassToSkip)
197     Иначе
199       Вызывает OutersToSkip.Add(ObjectToSkip)
202   Иначе
204     Вызывает UE_LOGF(LogVisualGraphUtils, Error, "Object with pathname '%ls' not found.", *SkipPathName)
205     Завершает вызов без значения
209 Объявляет — const FString DotGraphContent = FVisualGraphObjectUtils::TraverseUObjectReferences( Objects, ClassesToSkip, OutersToSkip, OutersToUse, bTraverseOuters, bCollectReferences).DumpDot();
212 Вызывает FPlatformApplicationMisc::ClipboardCopy(*DotGraphContent)
214 Вызывает UE_LOGF(LogVisualGraphUtils, Display, "The content has been copied to the clipboard.")
```

<a id="sym-991297"></a>

## __anon8d54fe290502

Source/Developer/VisualGraphUtils/Private/VisualGraphObjectUtils.cpp, строка 223 · function

```
__anon8d54fe290502(const TArray<FString>& InParams, UWorld* InWorld)
```

Лямбда AST · строки 223–276

```
222 Захват лямбды — []
224 Если (InParams.Num() == 0)
226   Вызывает UE_LOGF(LogVisualGraphUtils, Error, "Unsufficient parameters. Command usage:")
227   Вызывает UE_LOGF(LogVisualGraphUtils, Error, "Example: VisualGraphUtils.Object.CollectTickables /Game/Animation/ControlRig/BasicControls_CtrlRig skip=/Script/RigVMDeveloper.RigVMNode skip=/Script/RigVMDeveloper.RigVMLink skip=/Script/Engine.EdGraph skip=/Script/Engine.EdGraphNode withinpackageonly")
228   Вызывает UE_LOGF(LogVisualGraphUtils, Error, "Provide one or more path names for packages or objects to collect all tickables.")
229   Завершает вызов без значения
232 Объявляет — TArray<FString> ObjectPathNames;
233 Перебор — for(const FString& InParam : InParams)
235   Объявляет — static const FString ObjectPathToken = TEXT("path");
236   Объявляет — FString Token = ObjectPathToken;
237   Объявляет — FString Content = InParam;
239   Если (InParam.Contains(TEXT("=")))
241     Объявляет — const int32 Pos = InParam.Find(TEXT("="));
242     Записывает в Token значение InParam.Left(Pos)
243     Записывает в Content значение InParam.Mid(Pos+1)
244     Вызывает Token.TrimStartAndEndInline()
245     Вызывает Token.ToLowerInline()
246     Вызывает Content.TrimStartAndEndInline()
249   Если (Token == ObjectPathToken)
251     Вызывает ObjectPathNames.Add(Content)
255 Объявляет — TArray<UObject*> Objects;
256 Объявляет — TArray<UObject*> OutersToUse;
257 Перебор — for(const FString& ObjectPathName : ObjectPathNames)
259   Вызывает UE_CLOGF(FPackageName::IsShortPackageName(ObjectPathName), LogVisualGraphUtils, Warning, "Expected path name but got short name: \"%ls\"", *ObjectPathName)
260   Если (UObject* Object = FindObject<UObject>(nullptr, *ObjectPathName, EFindObjectFlags::None))
262     Вызывает Objects.Add(Object)
264   Иначе
266     Вызывает UE_LOGF(LogVisualGraphUtils, Error, "Object with pathname '%ls' not found.", *ObjectPathName)
267     Завершает вызов без значения
271 Объявляет — const FString DotGraphContent = FVisualGraphObjectUtils::TraverseTickOrder( Objects).DumpDot();
273 Вызывает FPlatformApplicationMisc::ClipboardCopy(*DotGraphContent)
275 Вызывает UE_LOGF(LogVisualGraphUtils, Display, "The content has been copied to the clipboard.")
```

<a id="sym-991298"></a>

## FVisualGraphObjectUtilsReferenceCollector::FReference::operator ==

Source/Developer/VisualGraphUtils/Private/VisualGraphObjectUtils.cpp, строка 300 · function

```
bool FVisualGraphObjectUtilsReferenceCollector::FReference::operator ==(const FReference & InReference) const
```

Результат определяет оператор == для левого операнда InReference.Object и правого операнда Object.

AST · строки 300–303

```
302 Возвращает InReference.Object == Object
```

<a id="sym-991299"></a>

## FVisualGraphObjectUtilsReferenceCollector::GetTypeHash

Source/Developer/VisualGraphUtils/Private/VisualGraphObjectUtils.cpp, строка 305 · function

```
uint32 FVisualGraphObjectUtilsReferenceCollector::GetTypeHash(const FReference & InReference)
```

Возвращает результат GetTypeHash с аргументами InReference.Object. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 305–308

```
307 Возвращает GetTypeHash(InReference.Object)
```

<a id="sym-991300"></a>

## FVisualGraphObjectUtilsReferenceCollector::operator <<

Source/Developer/VisualGraphUtils/Private/VisualGraphObjectUtils.cpp, строка 314 · function

```
FArchive & FVisualGraphObjectUtilsReferenceCollector::operator <<(UObject * & Obj)
```

Границы Ctags · строки 314–321

```
316 Если ( Obj )
318   Вызывает FoundReference( Obj, EReferenceKind_Direct )
320 Возвращает *this
```

<a id="sym-991301"></a>

## FVisualGraphObjectUtilsReferenceCollector::operator <<

Source/Developer/VisualGraphUtils/Private/VisualGraphObjectUtils.cpp, строка 323 · function

```
FArchive & FVisualGraphObjectUtilsReferenceCollector::operator <<(struct FSoftObjectPtr & Value)
```

Границы Ctags · строки 323–335

```
325 Если ( Value.Get() )
327   Вызывает FoundReference(Value.Get(), EReferenceKind_Direct)
329   Если (bCollectReferencesBySerialize)
331     Вызывает Value.Get()->Serialize( *this )
334 Возвращает *this
```

<a id="sym-991302"></a>

## FVisualGraphObjectUtilsReferenceCollector::operator <<

Source/Developer/VisualGraphUtils/Private/VisualGraphObjectUtils.cpp, строка 337 · function

```
FArchive & FVisualGraphObjectUtilsReferenceCollector::operator <<(struct FSoftObjectPath & Value)
```

Границы Ctags · строки 337–349

```
339 Если ( Value.ResolveObject() )
341   Вызывает FoundReference(Value.ResolveObject(), EReferenceKind_Direct)
343   Если (bCollectReferencesBySerialize)
345     Вызывает Value.ResolveObject()->Serialize( *this )
348 Возвращает *this
```

<a id="sym-991303"></a>

## FVisualGraphObjectUtilsReferenceCollector::FoundReference

Source/Developer/VisualGraphUtils/Private/VisualGraphObjectUtils.cpp, строка 351 · function

```
void FVisualGraphObjectUtilsReferenceCollector::FoundReference(UObject * Object,EReferenceKind Kind)
```

AST · строки 351–404

```
353 Объявляет — FReference Target;
354 Записывает в Target.Kind значение Kind
355 Записывает в Target.Object значение Object
356 Объявляет — const TPair<UObject*, FReference> Reference(CurrentObject, Target);
358 Если (!ClassesToSkip.IsEmpty())
360   Перебор — for(const UClass* ClassToSkip : ClassesToSkip)
362     Если (Object->GetClass()->IsChildOf(ClassToSkip))
364       Завершает вызов без значения
369 Если (!OutersToSkip.IsEmpty())
371   Перебор — for(const UObject* OuterToSkip : OutersToSkip)
373     Если (Object->IsInOuter(OuterToSkip))
375       Завершает вызов без значения
380 Если (!OutersToUse.IsEmpty())
382   Перебор — for(const UObject* OuterToUse : OutersToUse)
384     Если (!Object->IsInOuter(OuterToUse))
386       Завершает вызов без значения
391 Если ( RootSet.Find(Object) == nullptr )
393   Если (bRecursive)
395     Вызывает RootSetArray.Add( Object )
397   Вызывает RootSet.Add(Object)
398   Вызывает References.Add(Reference)
400 Иначе
402   Вызывает References.FindOrAdd(Reference)
```

<a id="sym-991304"></a>

## FVisualGraphObjectUtilsReferenceCollector::FVisualGraphObjectUtilsReferenceCollector

Source/Developer/VisualGraphUtils/Private/VisualGraphObjectUtils.cpp, строка 419 · function

```
FVisualGraphObjectUtilsReferenceCollector::FVisualGraphObjectUtilsReferenceCollector(TSet<UObject * > InRootSet,TSet<TPair<UObject *,FReference>> & InReferences,const TArray<UClass * > & InClassesToSkip,const TArray<UObject * > & InOutersToSkip,const TArray<UObject * > & InOutersToUse,bool InTraverseObjectsInOuter,bool InCollectReferencesBySerialize,bool InRecursive)
```

AST · строки 419–472

```
429 Инициализирует — : CurrentObject(nullptr) , References(InReferences) , RootSet(InRootSet) , ClassesToSkip(InClassesToSkip) , OutersToSkip(InOutersToSkip) , OutersToUse(InOutersToUse) , bTraverseObjectsInOuter(InTraverseObjectsInOuter) , bCollectReferencesBySerialize(InCollectReferencesBySerialize) , bRecursive(InRecursive)
439 Записывает в ArIsObjectReferenceCollector значение true
440 Вызывает this->SetIsSaving(true)
442 Перебор — for ( UObject* Object : RootSet )
444   Вызывает RootSetArray.Add( Object )
448 Цикл — for ( int RootIndex = 0; RootIndex < RootSetArray.Num(); ++RootIndex )
450   Объявляет — UObject* SourceObject = RootSetArray[RootIndex];
453   Вызывает check(SourceObject)
454   Вызывает check(SourceObject->IsValidLowLevel())
456   Объявляет — TGuardValue<UObject*> Guard(CurrentObject, SourceObject);
458   Если (bCollectReferencesBySerialize)
460     Вызывает SourceObject->Serialize( *this )
463   Если (bTraverseObjectsInOuter)
465     Вызывает ForEachObjectWithOuter(SourceObject, [this](UObject* Inner) { FoundReference(Inner, EReferenceKind_Outer); }, EGetObjectsFlags::None)
```

<a id="sym-991305"></a>

## FVisualGraphObjectUtilsReferenceCollector::FVisualGraphObjectUtilsReferenceCollector::__anon8d54fe290602

Source/Developer/VisualGraphUtils/Private/VisualGraphObjectUtils.cpp, строка 466 · function

```
FVisualGraphObjectUtilsReferenceCollector::FVisualGraphObjectUtilsReferenceCollector::__anon8d54fe290602(UObject* Inner)
```

Лямбда AST · строки 466–468

```
465 Захват лямбды — [this]
467 Вызывает FoundReference(Inner, EReferenceKind_Outer)
```

<a id="sym-991306"></a>

## FVisualGraphObjectUtilsReferenceCollector::GetArchiveName

Source/Developer/VisualGraphUtils/Private/VisualGraphObjectUtils.cpp, строка 474 · function

```
FString FVisualGraphObjectUtilsReferenceCollector::GetArchiveName() const
```

Возвращает результат TEXT с аргументами "FVisualGraphObjectUtilsReferenceCollector". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 474–474

```
474 Возвращает TEXT("FVisualGraphObjectUtilsReferenceCollector")
```

<a id="sym-991307"></a>

## FVisualGraphObjectUtils::TraverseUObjectReferences

Source/Developer/VisualGraphUtils/Private/VisualGraphObjectUtils.cpp, строка 481 · function

```
FVisualGraph FVisualGraphObjectUtils::TraverseUObjectReferences(const TArray<UObject * > & InObjects,const TArray<UClass * > & InClassesToSkip,const TArray<UObject * > & InOutersToSkip,const TArray<UObject * > & InOutersToUse,bool bTraverseObjectsInOuter,bool bCollectReferencesBySerialize,bool bRecursive)
```

AST · строки 481–573

```
490 Операция — typedef FVisualGraphObjectUtilsReferenceCollector::FReference FReference;
492 Объявляет — FVisualGraph Graph(TEXT("References"));
493 Если (InObjects.IsEmpty())
495   Возвращает Graph
498 Объявляет — TSet<UObject*> RootObjects;
499 Перебор — for(UObject* InObject : InObjects)
501   Вызывает RootObjects.Add(InObject)
504 Операция — struct Local { static int32 TraverseUObjectReferences(UObject* InObject, FVisualGraph& OutGraph) { const FName GuidName = *FString::Printf(TEXT("node_%d"), (int32)InObject->GetUniqueID()); int32 NodeIndex = OutGraph.FindNode(GuidName); if(NodeIndex != INDEX_NONE) { return NodeIndex; } const FString PathName = InObject->GetPathName(); if(PathName.StartsWith(TEXT("/Script/"))) { return INDEX_NONE; } if(PathName.Contains(TEXT("TRASH_"), ESearchCase::CaseSensitive)) { return INDEX_NONE; } NodeIndex = OutGraph.AddNode(GuidName, InObject->GetFName()); OutGraph.GetNodes()[NodeIndex].SetTooltip(PathName); return NodeIndex; } }
533 Объявляет — TSet<TPair<UObject*, FReference>> References;
534 Объявляет — FVisualGraphObjectUtilsReferenceCollector Collector( RootObjects, References, InClassesToSkip, InOutersToSkip, InOutersToUse, bTraverseObjectsInOuter, bCollectReferencesBySerialize, bRecursive);
544 Перебор — for(const TPair<UObject*, FReference>& Reference : References)
546   Объявляет — UObject* Source = Reference.Key;
547   Объявляет — const FReference& Target = Reference.Value;
549   Объявляет — const int32 SourceNodeIndex = Local::TraverseUObjectReferences(Source, Graph);
550   Объявляет — const int32 TargetNodeIndex = Local::TraverseUObjectReferences(Target.Object, Graph);
552   Если (SourceNodeIndex != INDEX_NONE && TargetNodeIndex != INDEX_NONE)
554     Объявляет — TOptional<EVisualGraphStyle> Style;
556     Если (Target.Kind == FVisualGraphObjectUtilsReferenceCollector::EReferenceKind_Outer)
558       Записывает в Style значение EVisualGraphStyle::Dashed
561     Вызывает Graph.AddEdge( SourceNodeIndex, TargetNodeIndex, EVisualGraphEdgeDirection::TargetToSource, NAME_None, TOptional<FName>(), TOptional<FLinearColor>(), Style)
572 Возвращает Graph
```

<a id="sym-991308"></a>

## FVisualGraphObjectUtils::TraverseUObjectReferences::Local::TraverseUObjectReferences

Source/Developer/VisualGraphUtils/Private/VisualGraphObjectUtils.cpp, строка 506 · function

```
int32 FVisualGraphObjectUtils::TraverseUObjectReferences::Local::TraverseUObjectReferences(UObject * InObject,FVisualGraph & OutGraph)
```

AST · строки 506–530

```
508 Объявляет — const FName GuidName = *FString::Printf(TEXT("node_%d"), (int32)InObject->GetUniqueID());
509 Объявляет — int32 NodeIndex = OutGraph.FindNode(GuidName);
510 Если (NodeIndex != INDEX_NONE)
512   Возвращает NodeIndex
515 Объявляет — const FString PathName = InObject->GetPathName();
516 Если (PathName.StartsWith(TEXT("/Script/")))
518   Возвращает INDEX_NONE
520 Если (PathName.Contains(TEXT("TRASH_"), ESearchCase::CaseSensitive))
522   Возвращает INDEX_NONE
525 Записывает в NodeIndex значение OutGraph.AddNode(GuidName, InObject->GetFName())
527 Вызывает OutGraph.GetNodes()[NodeIndex].SetTooltip(PathName)
529 Возвращает NodeIndex
```

<a id="sym-991309"></a>

## FVisualGraphObjectUtils::TraverseTickOrder

Source/Developer/VisualGraphUtils/Private/VisualGraphObjectUtils.cpp, строка 575 · function

```
FVisualGraph FVisualGraphObjectUtils::TraverseTickOrder(const TArray<UObject * > & InObjects)
```

AST · строки 575–809

```
577 Операция — typedef FVisualGraphObjectUtilsReferenceCollector::FReference FReference;
579 Объявляет — FVisualGraph Graph(TEXT("References"));
580 Если (InObjects.IsEmpty())
582   Возвращает Graph
585 Объявляет — TSet<UObject*> RootObjects;
586 Перебор — for(UObject* InObject : InObjects)
588   Вызывает RootObjects.Add(InObject)
591 Операция — struct Local { static bool HasTickPrerequisite( UObject* InTargetObject, UObject* InSourceObject) { // we have found a potential edge - do we also have a tick order relationship? if(const AActor* TargetActor = Cast<AActor>(InTargetObject)) { const TArray<struct FTickPrerequisite>& Prerequisites = TargetActor->PrimaryActorTick.GetPrerequisites(); for(const struct FTickPrerequisite& Prerequisite : Prerequisites) { if(UObject* TickObject = Prerequisite.PrerequisiteObject.Get()) { if(TickObject == InSourceObject) { return true; } } } if(const UActorComponent* SourceComponent = Cast<UActorComponent>(InSourceObject)) { if(SourceComponent->GetOwner() == TargetActor) { return true; } } } if(const UActorComponent* TargetComponent = Cast<UActorComponent>(InTargetObject)) { const TArray<struct FTickPrerequisite>& Prerequisites = TargetComponent->PrimaryComponentTick.GetPrerequisites(); for(const struct FTickPrerequisite& Prerequisite : Prerequisites) { if(UObject* TickObject = Prerequisite.PrerequisiteObject.Get()) { if(TickObject == InSourceObject) { return true; } } } if(const UActorComponent* SourceComponent = Cast<UActorComponent>(InSourceObject)) { if(TargetComponent->IsInOuter(SourceComponent)) { return true; } } } return false; } static void TraverseTickOrderEdges( const UObject* InTargetObject, const int32 InTargetNodeIndex, UObject* InTraversingObject, FVisualGraph& OutGraph, const TMap<UObject*, TArray<FReference>>& InTargetToSource, TMap<TPair<UObject*, UObject*>, bool>& OutVisitedEdges, TMap<UObject*, int32>& OutFarthestDistance, int32 InDistance ) { check(InTargetNodeIndex != INDEX_NONE); const TArray<FReference>& Sources = InTargetToSource.FindChecked(InTargetObject); for(const FReference& Source : Sources) { TPair<UObject*, UObject*> Edge(Source.Object, InTraversingObject); if(OutVisitedEdges.Contains(Edge)) { return; } OutVisitedEdges.Add(Edge, true); if(Source.Object == InTraversingObject) { return; } const FName GuidName = *FString::Printf(TEXT("node_%d"), (int32)Source.Object->GetUniqueID()); const int32 SourceNodeIndex = OutGraph.FindNode(GuidName); if(SourceNodeIndex != INDEX_NONE) { TOptional<EVisualGraphStyle> Style; // we have found a potential edge - do we also have a tick order relationship? if(!HasTickPrerequisite(InTraversingObject, Source.Object) && !HasTickPrerequisite(Source.Object, InTraversingObject)) { Style = EVisualGraphStyle::Dotted; } OutGraph.AddEdge( SourceNodeIndex, InTargetNodeIndex, EVisualGraphEdgeDirection::TargetToSource, NAME_None, TOptional<FName>(), TOptional<FLinearColor>(), Style); } TraverseTickOrderEdges(Source.Object, InTargetNodeIndex, InTraversingObject, OutGraph, InTargetToSource, OutVisitedEdges, OutFarthestDistance, InDistance + 1); } } static int32 TraverseTickOrder( UObject* InObject, FVisualGraph& OutGraph, const TMap<UObject*, TArray<FReference>>& InTargetToSource, TMap<UObject*, bool>& OutVisitedObjects, TMap<TPair<UObject*, UObject*>, bool>& OutVisitedEdges, TMap<UObject*, int32>& OutFarthestDistance ) { const FName GuidName = *FString::Printf(TEXT("node_%d"), (int32)InObject->GetUniqueID()); int32 NodeIndex = OutGraph.FindNode(GuidName); if(NodeIndex != INDEX_NONE) { return NodeIndex; } if(OutVisitedObjects.Contains(InObject)) { return INDEX_NONE; } OutVisitedObjects.Add(InObject, true); const FString PathName = InObject->GetPathName(); if(PathName.StartsWith(TEXT("/Script/"))) { return INDEX_NONE; } if(PathName.Contains(TEXT("TRASH_"), ESearchCase::CaseSensitive)) { return INDEX_NONE; } bool bHasTick = false; if(const AActor* Actor = Cast<AActor>(InObject)) { bHasTick = Actor->CanEverTick(); } else if(const UActorComponent* ActorComponent = Cast<UActorComponent>(InObject)) { bHasTick = ActorComponent->IsComponentTickEnabled(); } if(bHasTick) { NodeIndex = OutGraph.AddNode(GuidName, InObject->GetFName()); } // visit all targets. we do this to be sure that sources are processed prior to targets const TArray<FReference>& Sources = InTargetToSource.FindChecked(InObject); for(const FReference& Source : Sources) { TraverseTickOrder(Source.Object, OutGraph, InTargetToSource, OutVisitedObjects, OutVisitedEdges, OutFarthestDistance); } // for myself - walk back up and see if I am going to hit anything if(NodeIndex != INDEX_NONE) { OutGraph.GetNodes()[NodeIndex].SetTooltip(PathName); TraverseTickOrderEdges(InObject, NodeIndex, InObject, OutGraph, InTargetToSource, OutVisitedEdges, OutFarthestDistance, 0); } return NodeIndex; } }
772 Объявляет — TSet<TPair<UObject*, FReference>> References;
773 Объявляет — FVisualGraphObjectUtilsReferenceCollector Collector( RootObjects, References, TArray<UClass*>(), TArray<UObject*>(), TArray<UObject*>(), true, true, true);
783 Объявляет — TMap<UObject*, TArray<FReference>> TargetToSource;
785 Перебор — for(const TPair<UObject*, FReference>& Reference : References)
787   Объявляет — TArray<FReference>& Sources = TargetToSource.FindOrAdd(Reference.Value.Object);
788   Объявляет — FReference ReverseReference = Reference.Value;
789   Записывает в ReverseReference.Object значение Reference.Key
790   Вызывает Sources.Add(ReverseReference)
791   Вызывает TargetToSource.FindOrAdd(Reference.Key)
794 Объявляет — TMap<UObject*, bool> VisitedObjects;
795 Объявляет — TMap<TPair<UObject*, UObject*>, bool> VisitedEdges;
796 Объявляет — TMap<UObject*, int32> ObjectDistance;
797 Перебор — for(const TPair<UObject*, FReference>& Reference : References)
799   Вызывает Local::TraverseTickOrder(Reference.Key, Graph, TargetToSource, VisitedObjects, VisitedEdges, ObjectDistance)
802 Вызывает Graph.TransitiveReduction([](FVisualGraphEdge& Edge) -> bool { Edge.SetColor(FLinearColor::Gray); return true /* keep edge */; })
808 Возвращает Graph
```

<a id="sym-991310"></a>

## FVisualGraphObjectUtils::TraverseTickOrder::Local::HasTickPrerequisite

Source/Developer/VisualGraphUtils/Private/VisualGraphObjectUtils.cpp, строка 593 · function

```
bool FVisualGraphObjectUtils::TraverseTickOrder::Local::HasTickPrerequisite(UObject * InTargetObject,UObject * InSourceObject)
```

AST · строки 593–649

```
598 Если (const AActor* TargetActor = Cast<AActor>(InTargetObject))
600   Объявляет — const TArray<struct FTickPrerequisite>& Prerequisites = TargetActor->PrimaryActorTick.GetPrerequisites();
603   Перебор — for(const struct FTickPrerequisite& Prerequisite : Prerequisites)
605     Если (UObject* TickObject = Prerequisite.PrerequisiteObject.Get())
607       Если (TickObject == InSourceObject)
609         Возвращает true
614   Если (const UActorComponent* SourceComponent = Cast<UActorComponent>(InSourceObject))
616     Если (SourceComponent->GetOwner() == TargetActor)
618       Возвращает true
623 Если (const UActorComponent* TargetComponent = Cast<UActorComponent>(InTargetObject))
625   Объявляет — const TArray<struct FTickPrerequisite>& Prerequisites = TargetComponent->PrimaryComponentTick.GetPrerequisites();
628   Перебор — for(const struct FTickPrerequisite& Prerequisite : Prerequisites)
630     Если (UObject* TickObject = Prerequisite.PrerequisiteObject.Get())
632       Если (TickObject == InSourceObject)
634         Возвращает true
639   Если (const UActorComponent* SourceComponent = Cast<UActorComponent>(InSourceObject))
641     Если (TargetComponent->IsInOuter(SourceComponent))
643       Возвращает true
648 Возвращает false
```

<a id="sym-991311"></a>

## FVisualGraphObjectUtils::TraverseTickOrder::Local::TraverseTickOrderEdges

Source/Developer/VisualGraphUtils/Private/VisualGraphObjectUtils.cpp, строка 651 · function

```
void FVisualGraphObjectUtils::TraverseTickOrder::Local::TraverseTickOrderEdges(const UObject * InTargetObject,const int32 InTargetNodeIndex,UObject * InTraversingObject,FVisualGraph & OutGraph,const TMap<UObject *,TArray<FReference>> & InTargetToSource,TMap<TPair<UObject *,UObject * >,bool> & OutVisitedEdges,TMap<UObject *,int32> & OutFarthestDistance,int32 InDistance)
```

AST · строки 651–705

```
662 Вызывает check(InTargetNodeIndex != INDEX_NONE)
664 Объявляет — const TArray<FReference>& Sources = InTargetToSource.FindChecked(InTargetObject);
665 Перебор — for(const FReference& Source : Sources)
667   Объявляет — TPair<UObject*, UObject*> Edge(Source.Object, InTraversingObject);
668   Если (OutVisitedEdges.Contains(Edge))
670     Завершает вызов без значения
672   Вызывает OutVisitedEdges.Add(Edge, true)
674   Если (Source.Object == InTraversingObject)
676     Завершает вызов без значения
679   Объявляет — const FName GuidName = *FString::Printf(TEXT("node_%d"), (int32)Source.Object->GetUniqueID());
680   Объявляет — const int32 SourceNodeIndex = OutGraph.FindNode(GuidName);
681   Если (SourceNodeIndex != INDEX_NONE)
684     Объявляет — TOptional<EVisualGraphStyle> Style;
687     Если (!HasTickPrerequisite(InTraversingObject, Source.Object) && !HasTickPrerequisite(Source.Object, InTraversingObject))
690       Записывает в Style значение EVisualGraphStyle::Dotted
693     Вызывает OutGraph.AddEdge( SourceNodeIndex, InTargetNodeIndex, EVisualGraphEdgeDirection::TargetToSource, NAME_None, TOptional<FName>(), TOptional<FLinearColor>(), Style)
703   Вызывает TraverseTickOrderEdges(Source.Object, InTargetNodeIndex, InTraversingObject, OutGraph, InTargetToSource, OutVisitedEdges, OutFarthestDistance, InDistance + 1)
```

<a id="sym-991312"></a>

## FVisualGraphObjectUtils::TraverseTickOrder::Local::TraverseTickOrder

Source/Developer/VisualGraphUtils/Private/VisualGraphObjectUtils.cpp, строка 707 · function

```
int32 FVisualGraphObjectUtils::TraverseTickOrder::Local::TraverseTickOrder(UObject * InObject,FVisualGraph & OutGraph,const TMap<UObject *,TArray<FReference>> & InTargetToSource,TMap<UObject *,bool> & OutVisitedObjects,TMap<TPair<UObject *,UObject * >,bool> & OutVisitedEdges,TMap<UObject *,int32> & OutFarthestDistance)
```

AST · строки 707–769

```
716 Объявляет — const FName GuidName = *FString::Printf(TEXT("node_%d"), (int32)InObject->GetUniqueID());
717 Объявляет — int32 NodeIndex = OutGraph.FindNode(GuidName);
718 Если (NodeIndex != INDEX_NONE)
720   Возвращает NodeIndex
723 Если (OutVisitedObjects.Contains(InObject))
725   Возвращает INDEX_NONE
727 Вызывает OutVisitedObjects.Add(InObject, true)
729 Объявляет — const FString PathName = InObject->GetPathName();
730 Если (PathName.StartsWith(TEXT("/Script/")))
732   Возвращает INDEX_NONE
734 Если (PathName.Contains(TEXT("TRASH_"), ESearchCase::CaseSensitive))
736   Возвращает INDEX_NONE
739 Объявляет — bool bHasTick = false;
740 Если (const AActor* Actor = Cast<AActor>(InObject))
742   Записывает в bHasTick значение Actor->CanEverTick()
744 Иначе
744   Если (const UActorComponent* ActorComponent = Cast<UActorComponent>(InObject))
746     Записывает в bHasTick значение ActorComponent->IsComponentTickEnabled()
749 Если (bHasTick)
751   Записывает в NodeIndex значение OutGraph.AddNode(GuidName, InObject->GetFName())
755 Объявляет — const TArray<FReference>& Sources = InTargetToSource.FindChecked(InObject);
756 Перебор — for(const FReference& Source : Sources)
758   Вызывает TraverseTickOrder(Source.Object, OutGraph, InTargetToSource, OutVisitedObjects, OutVisitedEdges, OutFarthestDistance)
762 Если (NodeIndex != INDEX_NONE)
764   Вызывает OutGraph.GetNodes()[NodeIndex].SetTooltip(PathName)
765   Вызывает TraverseTickOrderEdges(InObject, NodeIndex, InObject, OutGraph, InTargetToSource, OutVisitedEdges, OutFarthestDistance, 0)
768 Возвращает NodeIndex
```

<a id="sym-991313"></a>

## FVisualGraphObjectUtils::TraverseTickOrder::__anon8d54fe290702

Source/Developer/VisualGraphUtils/Private/VisualGraphObjectUtils.cpp, строка 803 · function

```
bool FVisualGraphObjectUtils::TraverseTickOrder::__anon8d54fe290702(FVisualGraphEdge& Edge)
```

Лямбда AST · строки 803–806

```
802 Захват лямбды — []
804 Вызывает Edge.SetColor(FLinearColor::Gray)
805 Возвращает true /* keep edge */
```

<a id="sym-991314"></a>

## IMPLEMENT_MODULE

Source/Developer/VisualGraphUtils/Private/VisualGraphUtilsModule.cpp, строка 6 · prototype

```
IMPLEMENT_MODULE(FDefaultModuleImpl,VisualGraphUtils)
```

[Одноимённые определения макроса](macros.md#macro-656)

<a id="sym-991315"></a>

## DEFINE_LOG_CATEGORY

Source/Developer/VisualGraphUtils/Private/VisualGraphUtilsModule.cpp, строка 8 · prototype

```
DEFINE_LOG_CATEGORY(LogVisualGraphUtils)
```

[Одноимённые определения макроса](macros.md#macro-422)

<a id="sym-991316"></a>

## FVisualGraphSubGraph::FVisualGraphSubGraph

Source/Developer/VisualGraphUtils/Public/VisualGraph.h, строка 26 · function

```
FVisualGraphSubGraph::FVisualGraphSubGraph()
```

AST · строки 26–29

```
27 Инициализирует — : FVisualGraphElement() , ParentGraphIndex(INDEX_NONE)
29 Пустое тело функции.
```

<a id="sym-991317"></a>

## FVisualGraphSubGraph::~FVisualGraphSubGraph

Source/Developer/VisualGraphUtils/Public/VisualGraph.h, строка 31 · prototype

```
FVisualGraphSubGraph::~FVisualGraphSubGraph()
```

Явное объявление · строки 31–31

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-991318"></a>

## FVisualGraphSubGraph::GetParentGraphIndex

Source/Developer/VisualGraphUtils/Public/VisualGraph.h, строка 33 · function

```
int32 FVisualGraphSubGraph::GetParentGraphIndex() const
```

AST · строки 33–33

```
33 Возвращает ParentGraphIndex
```

<a id="sym-991319"></a>

## FVisualGraphSubGraph::GetNodes

Source/Developer/VisualGraphUtils/Public/VisualGraph.h, строка 34 · function

```
const TArray<int32> & FVisualGraphSubGraph::GetNodes() const
```

Границы Ctags · строки 34–34

```
34 Возвращает Nodes
```

<a id="sym-991320"></a>

## FVisualGraphSubGraph::DumpDot

Source/Developer/VisualGraphUtils/Public/VisualGraph.h, строка 38 · prototype

```
UE_API FString FVisualGraphSubGraph::DumpDot(const FVisualGraph * InGraph,int32 InIndendation) const
```

[Разбор связанной реализации](symbols-0992.md#sym-991273)

<a id="sym-991321"></a>

## FVisualGraph::FVisualGraph

Source/Developer/VisualGraphUtils/Public/VisualGraph.h, строка 50 · function

```
FVisualGraph::FVisualGraph()
```

AST · строки 50–52

```
51 Инициализирует — : FVisualGraphElement()
52 Пустое тело функции.
```

<a id="sym-991322"></a>

## FVisualGraph::~FVisualGraph

Source/Developer/VisualGraphUtils/Public/VisualGraph.h, строка 54 · prototype

```
FVisualGraph::~FVisualGraph()
```

Явное объявление · строки 54–54

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-991323"></a>

## FVisualGraph::FVisualGraph

Source/Developer/VisualGraphUtils/Public/VisualGraph.h, строка 56 · prototype

```
UE_API FVisualGraph::FVisualGraph(const FName & InName,const FName & InDisplayName=NAME_None)
```

[Разбор связанной реализации](symbols-0992.md#sym-991274)

<a id="sym-991324"></a>

## FVisualGraph::GetNodes

Source/Developer/VisualGraphUtils/Public/VisualGraph.h, строка 58 · function

```
const TArray<FVisualGraphNode> & FVisualGraph::GetNodes() const
```

Границы Ctags · строки 58–58

```
58 Возвращает Nodes
```

<a id="sym-991325"></a>

## FVisualGraph::GetEdges

Source/Developer/VisualGraphUtils/Public/VisualGraph.h, строка 59 · function

```
const TArray<FVisualGraphEdge> & FVisualGraph::GetEdges() const
```

Границы Ctags · строки 59–59

```
59 Возвращает Edges
```

<a id="sym-991326"></a>

## FVisualGraph::GetSubGraphs

Source/Developer/VisualGraphUtils/Public/VisualGraph.h, строка 60 · function

```
const TArray<FVisualGraphSubGraph> & FVisualGraph::GetSubGraphs() const
```

Границы Ctags · строки 60–60

```
60 Возвращает SubGraphs
```

<a id="sym-991327"></a>

## FVisualGraph::AddNode

Source/Developer/VisualGraphUtils/Public/VisualGraph.h, строка 62 · prototype

```
UE_API int32 FVisualGraph::AddNode(const FName & InName,TOptional<FName> InDisplayName=TOptional<FName> (),TOptional<FLinearColor> InColor=TOptional<FLinearColor> (),TOptional<EVisualGraphShape> InShape=TOptional<EVisualGraphShape> (),TOptional<EVisualGraphStyle> InStyle=TOptional<EVisualGraphStyle> ())
```

[Разбор связанной реализации](symbols-0992.md#sym-991275)

<a id="sym-991328"></a>

## FVisualGraph::AddEdge

Source/Developer/VisualGraphUtils/Public/VisualGraph.h, строка 69 · prototype

```
UE_API int32 FVisualGraph::AddEdge(int32 InSourceNode,int32 InTargetNode,EVisualGraphEdgeDirection InDirection,const FName & InName=NAME_None,TOptional<FName> InDisplayName=TOptional<FName> (),TOptional<FLinearColor> InColor=TOptional<FLinearColor> (),TOptional<EVisualGraphStyle> InStyle=TOptional<EVisualGraphStyle> ())
```

[Разбор связанной реализации](symbols-0992.md#sym-991276)

<a id="sym-991329"></a>

## FVisualGraph::AddSubGraph

Source/Developer/VisualGraphUtils/Public/VisualGraph.h, строка 78 · prototype

```
UE_API int32 FVisualGraph::AddSubGraph(const FName & InName,TOptional<FName> InDisplayName=TOptional<FName> (),int32 InParentGraphIndex=INDEX_NONE,TOptional<FLinearColor> InColor=TOptional<FLinearColor> (),TOptional<EVisualGraphStyle> InStyle=TOptional<EVisualGraphStyle> (),const TArray<int32> InNodes=TArray<int32> ())
```

[Разбор связанной реализации](symbols-0992.md#sym-991277)

<a id="sym-991330"></a>

## FVisualGraph::FindNode

Source/Developer/VisualGraphUtils/Public/VisualGraph.h, строка 86 · prototype

```
UE_API int32 FVisualGraph::FindNode(const FName & InName) const
```

[Разбор связанной реализации](symbols-0992.md#sym-991278)

<a id="sym-991331"></a>

## FVisualGraph::FindEdge

Source/Developer/VisualGraphUtils/Public/VisualGraph.h, строка 87 · prototype

```
UE_API int32 FVisualGraph::FindEdge(const FName & InName) const
```

[Разбор связанной реализации](symbols-0992.md#sym-991279)

<a id="sym-991332"></a>

## FVisualGraph::FindSubGraph

Source/Developer/VisualGraphUtils/Public/VisualGraph.h, строка 88 · prototype

```
UE_API int32 FVisualGraph::FindSubGraph(const FName & InName) const
```

[Разбор связанной реализации](symbols-0992.md#sym-991280)

<a id="sym-991333"></a>

## FVisualGraph::AddNodeToSubGraph

Source/Developer/VisualGraphUtils/Public/VisualGraph.h, строка 90 · prototype

```
UE_API bool FVisualGraph::AddNodeToSubGraph(int32 InNodeIndex,int32 InSubGraphIndex)
```

[Разбор связанной реализации](symbols-0992.md#sym-991281)

<a id="sym-991334"></a>

## FVisualGraph::RemoveNodeFromSubGraph

Source/Developer/VisualGraphUtils/Public/VisualGraph.h, строка 91 · prototype

```
UE_API bool FVisualGraph::RemoveNodeFromSubGraph(int32 InNodeIndex)
```

[Разбор связанной реализации](symbols-0992.md#sym-991282)

<a id="sym-991335"></a>

## FVisualGraph::TransitiveReduction

Source/Developer/VisualGraphUtils/Public/VisualGraph.h, строка 93 · prototype

```
UE_API void FVisualGraph::TransitiveReduction(TFunction<bool (FVisualGraphEdge &)> KeepEdgeFunction)
```

[Разбор связанной реализации](symbols-0992.md#sym-991286)

<a id="sym-991336"></a>

## FVisualGraph::DumpDot

Source/Developer/VisualGraphUtils/Public/VisualGraph.h, строка 95 · function

```
FString FVisualGraph::DumpDot() const
```

Возвращает результат DumpDot с аргументами this, 0. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 95–98

```
97 Возвращает DumpDot(this, 0)
```

<a id="sym-991337"></a>

## FVisualGraph::DumpDot

Source/Developer/VisualGraphUtils/Public/VisualGraph.h, строка 102 · prototype

```
UE_API FString FVisualGraph::DumpDot(const FVisualGraph * InGraph,int32 InIndendation) const
```

[Разбор связанной реализации](symbols-0992.md#sym-991283)

<a id="sym-991338"></a>

## FVisualGraph::RefreshNameMap

Source/Developer/VisualGraphUtils/Public/VisualGraph.h, строка 105 · function

```
void FVisualGraph::RefreshNameMap(const TArray<T> & InElements,TMap<FName,int32> & OutMap)
```

AST · строки 105–112

```
107 Вызывает OutMap.Reset()
108 Перебор — for(const T& Element: InElements)
110   Вызывает OutMap.Add(Element.Name, Element.Index)
```

<a id="sym-991339"></a>

## FVisualGraph::RefreshNameMapIfNeeded

Source/Developer/VisualGraphUtils/Public/VisualGraph.h, строка 115 · function

```
void FVisualGraph::RefreshNameMapIfNeeded(const TArray<T> & InElements,TMap<FName,int32> & OutMap)
```

AST · строки 115–122

```
117 Если (OutMap.Num() == InElements.Num())
119   Завершает вызов без значения
121 Вызывает RefreshNameMap(InElements, OutMap)
```

<a id="sym-991340"></a>

## FVisualGraph::AddElement

Source/Developer/VisualGraphUtils/Public/VisualGraph.h, строка 125 · function

```
int32 FVisualGraph::AddElement(const T & InElement,TArray<T> & OutElements,TMap<FName,int32> & OutMap)
```

AST · строки 125–134

```
127 Объявляет — const int32 AddedIndex = OutElements.Add(InElement);
128 Если (OutElements.IsValidIndex(AddedIndex))
130   Записывает в OutElements[AddedIndex].Index значение AddedIndex
131   Вызывает OutMap.Add(InElement.Name, AddedIndex)
133 Возвращает AddedIndex
```

<a id="sym-991341"></a>

## FVisualGraph::IsNameAvailable

Source/Developer/VisualGraphUtils/Public/VisualGraph.h, строка 136 · prototype

```
UE_API bool FVisualGraph::IsNameAvailable(const FName & InName,const TMap<FName,int32> & InMap)
```

[Разбор связанной реализации](symbols-0992.md#sym-991284)

<a id="sym-991342"></a>

## FVisualGraph::GetUniqueName

Source/Developer/VisualGraphUtils/Public/VisualGraph.h, строка 137 · prototype

```
UE_API FName FVisualGraph::GetUniqueName(const FName & InName,const TMap<FName,int32> & InMap)
```

[Разбор связанной реализации](symbols-0992.md#sym-991285)

<a id="sym-991343"></a>

## FVisualGraphEdge::FVisualGraphEdge

Source/Developer/VisualGraphUtils/Public/VisualGraphEdge.h, строка 28 · function

```
FVisualGraphEdge::FVisualGraphEdge()
```

AST · строки 28–31

```
29 Инициализирует — : FVisualGraphElement() , Direction(EVisualGraphEdgeDirection::SourceToTarget)
31 Пустое тело функции.
```

<a id="sym-991344"></a>

## FVisualGraphEdge::~FVisualGraphEdge

Source/Developer/VisualGraphUtils/Public/VisualGraphEdge.h, строка 33 · prototype

```
FVisualGraphEdge::~FVisualGraphEdge()
```

Явное объявление · строки 33–33

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-991345"></a>

## FVisualGraphEdge::GetSourceNode

Source/Developer/VisualGraphUtils/Public/VisualGraphEdge.h, строка 35 · function

```
int32 FVisualGraphEdge::GetSourceNode() const
```

AST · строки 35–35

```
35 Возвращает SourceNode
```

<a id="sym-991346"></a>

## FVisualGraphEdge::GetTargetNode

Source/Developer/VisualGraphUtils/Public/VisualGraphEdge.h, строка 36 · function

```
int32 FVisualGraphEdge::GetTargetNode() const
```

AST · строки 36–36

```
36 Возвращает TargetNode
```

<a id="sym-991347"></a>

## FVisualGraphEdge::GetDirection

Source/Developer/VisualGraphUtils/Public/VisualGraphEdge.h, строка 37 · function

```
EVisualGraphEdgeDirection FVisualGraphEdge::GetDirection() const
```

AST · строки 37–37

```
37 Возвращает Direction
```

<a id="sym-991348"></a>

## FVisualGraphEdge::DumpDot

Source/Developer/VisualGraphUtils/Public/VisualGraphEdge.h, строка 41 · prototype

```
UE_API FString FVisualGraphEdge::DumpDot(const FVisualGraph * InGraph,int32 InIndendation) const
```

[Разбор связанной реализации](symbols-0992.md#sym-991287)

<a id="sym-991349"></a>

## FVisualGraphElement::FVisualGraphElement

Source/Developer/VisualGraphUtils/Public/VisualGraphElement.h, строка 51 · function

```
FVisualGraphElement::FVisualGraphElement()
```

AST · строки 51–57

```
52 Инициализирует — : Name(NAME_None) , DisplayName() , Index(INDEX_NONE) , Color() , Style()
57 Пустое тело функции.
```

<a id="sym-991350"></a>

## FVisualGraphElement::~FVisualGraphElement

Source/Developer/VisualGraphUtils/Public/VisualGraphElement.h, строка 59 · prototype

```
FVisualGraphElement::~FVisualGraphElement()
```

Явное объявление · строки 59–59

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-991351"></a>

## FVisualGraphElement::GetName

Source/Developer/VisualGraphUtils/Public/VisualGraphElement.h, строка 61 · function

```
FName FVisualGraphElement::GetName() const
```

AST · строки 61–61

```
61 Возвращает Name
```

<a id="sym-991352"></a>

## FVisualGraphElement::GetDisplayName

Source/Developer/VisualGraphUtils/Public/VisualGraphElement.h, строка 62 · function

```
FName FVisualGraphElement::GetDisplayName() const
```

AST · строки 62–62

```
62 Возвращает DisplayName.IsSet() ? DisplayName.GetValue() : Name
```

<a id="sym-991353"></a>

## FVisualGraphElement::GetTooltip

Source/Developer/VisualGraphUtils/Public/VisualGraphElement.h, строка 63 · function

```
TOptional<FString> FVisualGraphElement::GetTooltip() const
```

AST · строки 63–63

```
63 Возвращает Tooltip
```

<a id="sym-991354"></a>

## FVisualGraphElement::SetTooltip

Source/Developer/VisualGraphUtils/Public/VisualGraphElement.h, строка 64 · function

```
void FVisualGraphElement::SetTooltip(const FString & InTooltip) const
```

Выполняет присваивание Tooltip из InTooltip. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 64–64

```
64 Записывает в Tooltip значение InTooltip
```

<a id="sym-991355"></a>

## FVisualGraphElement::GetIndex

Source/Developer/VisualGraphUtils/Public/VisualGraphElement.h, строка 65 · function

```
int32 FVisualGraphElement::GetIndex() const
```

AST · строки 65–65

```
65 Возвращает Index
```

<a id="sym-991356"></a>

## FVisualGraphElement::GetColor

Source/Developer/VisualGraphUtils/Public/VisualGraphElement.h, строка 66 · function

```
TOptional<FLinearColor> FVisualGraphElement::GetColor() const
```

AST · строки 66–66

```
66 Возвращает Color
```

<a id="sym-991357"></a>

## FVisualGraphElement::SetColor

Source/Developer/VisualGraphUtils/Public/VisualGraphElement.h, строка 67 · function

```
void FVisualGraphElement::SetColor(FLinearColor InValue)
```

Выполняет присваивание Color из InValue. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 67–67

```
67 Записывает в Color значение InValue
```

<a id="sym-991358"></a>

## FVisualGraphElement::GetStyle

Source/Developer/VisualGraphUtils/Public/VisualGraphElement.h, строка 68 · function

```
TOptional<EVisualGraphStyle> FVisualGraphElement::GetStyle() const
```

AST · строки 68–68

```
68 Возвращает Style
```

<a id="sym-991359"></a>

## FVisualGraphElement::SetStyle

Source/Developer/VisualGraphUtils/Public/VisualGraphElement.h, строка 69 · function

```
void FVisualGraphElement::SetStyle(EVisualGraphStyle InValue)
```

Выполняет присваивание Style из InValue. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 69–69

```
69 Записывает в Style значение InValue
```

<a id="sym-991360"></a>

## FVisualGraphElement::DumpDot

Source/Developer/VisualGraphUtils/Public/VisualGraphElement.h, строка 73 · prototype

```
FString FVisualGraphElement::DumpDot(const FVisualGraph * InGraph,int32 InIndendation) const
```

Явное объявление · строки 73–73

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-991361"></a>

## FVisualGraphElement::DumpDotIndentation

Source/Developer/VisualGraphUtils/Public/VisualGraphElement.h, строка 74 · prototype

```
UE_API FString FVisualGraphElement::DumpDotIndentation(int32 InIndentation)
```

[Разбор связанной реализации](symbols-0992.md#sym-991288)

<a id="sym-991362"></a>

## FVisualGraphElement::DumpDotColor

Source/Developer/VisualGraphUtils/Public/VisualGraphElement.h, строка 75 · prototype

```
UE_API FString FVisualGraphElement::DumpDotColor(const TOptional<FLinearColor> & InColor)
```

[Разбор связанной реализации](symbols-0992.md#sym-991289)

<a id="sym-991363"></a>

## FVisualGraphElement::DumpDotShape

Source/Developer/VisualGraphUtils/Public/VisualGraphElement.h, строка 76 · prototype

```
UE_API FString FVisualGraphElement::DumpDotShape(const TOptional<EVisualGraphShape> & InShape)
```

[Разбор связанной реализации](symbols-0992.md#sym-991290)

<a id="sym-991364"></a>

## FVisualGraphElement::DumpDotStyle

Source/Developer/VisualGraphUtils/Public/VisualGraphElement.h, строка 77 · prototype

```
UE_API FString FVisualGraphElement::DumpDotStyle(const TOptional<EVisualGraphStyle> & InStyle)
```

[Разбор связанной реализации](symbols-0992.md#sym-991291)

<a id="sym-991365"></a>

## FVisualGraphNode::FVisualGraphNode

Source/Developer/VisualGraphUtils/Public/VisualGraphNode.h, строка 19 · function

```
FVisualGraphNode::FVisualGraphNode()
```

AST · строки 19–23

```
20 Инициализирует — : FVisualGraphElement() , Shape() , SubGraphIndex(INDEX_NONE)
23 Пустое тело функции.
```

<a id="sym-991366"></a>

## FVisualGraphNode::~FVisualGraphNode

Source/Developer/VisualGraphUtils/Public/VisualGraphNode.h, строка 25 · prototype

```
FVisualGraphNode::~FVisualGraphNode()
```

Явное объявление · строки 25–25

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-991367"></a>

## FVisualGraphNode::GetShape

Source/Developer/VisualGraphUtils/Public/VisualGraphNode.h, строка 27 · function

```
TOptional<EVisualGraphShape> FVisualGraphNode::GetShape() const
```

AST · строки 27–27

```
27 Возвращает Shape
```

<a id="sym-991368"></a>

## FVisualGraphNode::SetShape

Source/Developer/VisualGraphUtils/Public/VisualGraphNode.h, строка 28 · function

```
void FVisualGraphNode::SetShape(EVisualGraphShape InValue)
```

Выполняет присваивание Shape из InValue. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 28–28

```
28 Записывает в Shape значение InValue
```

<a id="sym-991369"></a>

## FVisualGraphNode::DumpDot

Source/Developer/VisualGraphUtils/Public/VisualGraphNode.h, строка 32 · prototype

```
UE_API FString FVisualGraphNode::DumpDot(const FVisualGraph * InGraph,int32 InIndendation) const
```

[Разбор связанной реализации](symbols-0992.md#sym-991292)

<a id="sym-991370"></a>

## FVisualGraphObjectUtils::TraverseUObjectReferences

Source/Developer/VisualGraphUtils/Public/VisualGraphObjectUtils.h, строка 17 · prototype

```
UE_API FVisualGraph FVisualGraphObjectUtils::TraverseUObjectReferences(const TArray<UObject * > & InObjects,const TArray<UClass * > & InClassesToSkip=TArray<UClass * > (),const TArray<UObject * > & InOutersToSkip=TArray<UObject * > (),const TArray<UObject * > & InOutersToUse=TArray<UObject * > (),bool bTraverseObjectsInOuter=true,bool bCollectReferencesBySerialize=true,bool bRecursive=true)
```

[Разбор связанной реализации](symbols-0992.md#sym-991307)

<a id="sym-991371"></a>

## FVisualGraphObjectUtils::TraverseTickOrder

Source/Developer/VisualGraphUtils/Public/VisualGraphObjectUtils.h, строка 27 · prototype

```
UE_API FVisualGraph FVisualGraphObjectUtils::TraverseTickOrder(const TArray<UObject * > & InObjects)
```

[Разбор связанной реализации](symbols-0992.md#sym-991309)

<a id="sym-991372"></a>

## DECLARE_LOG_CATEGORY_EXTERN

Source/Developer/VisualGraphUtils/Public/VisualGraphUtilsModule.h, строка 8 · prototype

```
DECLARE_LOG_CATEGORY_EXTERN(LogVisualGraphUtils,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-328)

<a id="sym-991373"></a>

## FSpirvShaderCompilerInternalState::FSpirvShaderCompilerInternalState

Source/Developer/VulkanShaderFormat/Private/SpirVShaderCompiler.inl, строка 21 · function

```
FSpirvShaderCompilerInternalState::FSpirvShaderCompilerInternalState(const FShaderCompilerInput & InInput,const FShaderParameterParser * InParameterParser)
```

AST · строки 21–35

```
22 Инициализирует — : Input(InInput) , ParameterParser(InParameterParser) , bUseBindlessUniformBuffer(InInput.IsRayTracingShader() && ((EShaderFrequency)InInput.Target.Frequency != SF_RayGen)) , bUseStaticUniformBufferBindings((EShaderFrequency)InInput.Target.Frequency == SF_RayGen) , bIsRayHitGroupShader(InInput.IsRayTracingShader() && ((EShaderFrequency)InInput.Target.Frequency == SF_RayHitGroup)) , bSupportsBindless(InInput.IsBindlessEnabled()) , bDebugDump(InInput.DumpDebugInfoEnabled())
30 Если (bIsRayHitGroupShader)
32   Вызывает UE::ShaderCompilerCommon::ParseRayTracingEntryPoint(Input.EntryPointName, ClosestHitEntry, AnyHitEntry, IntersectionEntry)
33   Вызывает checkf(!ClosestHitEntry.IsEmpty(), TEXT("All hit groups must contain at least a closest hit shader module"))
```

<a id="sym-991374"></a>

## FSpirvShaderCompilerInternalState::~FSpirvShaderCompilerInternalState

Source/Developer/VulkanShaderFormat/Private/SpirVShaderCompiler.inl, строка 37 · prototype

```
FSpirvShaderCompilerInternalState::~FSpirvShaderCompilerInternalState()
```

Явное объявление · строки 37–37

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-991375"></a>

## FSpirvShaderCompilerInternalState::GetShaderFrequency

Source/Developer/VulkanShaderFormat/Private/SpirVShaderCompiler.inl, строка 67 · function

```
EShaderFrequency FSpirvShaderCompilerInternalState::GetShaderFrequency() const
```

AST · строки 67–70

```
69 Возвращает static_cast<EShaderFrequency>(Input.Target.Frequency)
```

<a id="sym-991376"></a>

## FSpirvShaderCompilerInternalState::GetEntryPointName

Source/Developer/VulkanShaderFormat/Private/SpirVShaderCompiler.inl, строка 71 · function

```
const FString & FSpirvShaderCompilerInternalState::GetEntryPointName() const
```

Границы Ctags · строки 71–94

```
73 Если (bIsRayHitGroupShader)
75   Выбор ветви — switch (HitGroupShaderType)
77     Ветка EHitGroupShaderType::AnyHit
78       Возвращает AnyHitEntry
79     Ветка EHitGroupShaderType::Intersection
80       Возвращает IntersectionEntry
81     Ветка EHitGroupShaderType::ClosestHit
82       Возвращает ClosestHitEntry
84     Ветка EHitGroupShaderType::None
85       Операция — [[fallthrough]];
86     Ветка default
87       Возвращает Input.EntryPointName
88   Операция — ;
90 Иначе
92   Возвращает Input.EntryPointName
```

<a id="sym-991377"></a>

## FSpirvShaderCompilerInternalState::IsRayTracingShader

Source/Developer/VulkanShaderFormat/Private/SpirVShaderCompiler.inl, строка 95 · function

```
bool FSpirvShaderCompilerInternalState::IsRayTracingShader() const
```

Возвращает результат Input.IsRayTracingShader без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 95–98

```
97 Возвращает Input.IsRayTracingShader()
```

<a id="sym-991378"></a>

## FSpirvShaderCompilerInternalState::UseRootParametersStructure

Source/Developer/VulkanShaderFormat/Private/SpirVShaderCompiler.inl, строка 99 · function

```
bool FSpirvShaderCompilerInternalState::UseRootParametersStructure() const
```

AST · строки 99–103

```
102 Возвращает (GetShaderFrequency() == SF_RayGen) && (Input.RootParametersStructure != nullptr)
```

<a id="sym-991379"></a>

## FSpirvShaderCompilerInternalState::GetDebugName

Source/Developer/VulkanShaderFormat/Private/SpirVShaderCompiler.inl, строка 104 · function

```
FString FSpirvShaderCompilerInternalState::GetDebugName() const
```

AST · строки 104–107

```
106 Возвращает Input.DumpDebugInfoPath.Right(Input.DumpDebugInfoPath.Len() - Input.DumpDebugInfoRootPath.Len())
```

<a id="sym-991380"></a>

## FSpirvShaderCompilerInternalState::HasMultipleEntryPoints

Source/Developer/VulkanShaderFormat/Private/SpirVShaderCompiler.inl, строка 108 · function

```
bool FSpirvShaderCompilerInternalState::HasMultipleEntryPoints() const
```

AST · строки 108–111

```
110 Возвращает !ClosestHitEntry.IsEmpty() && (!AnyHitEntry.IsEmpty() || !IntersectionEntry.IsEmpty())
```

<a id="sym-991381"></a>

## FSpirvShaderCompilerInternalState::GetSPVExtension

Source/Developer/VulkanShaderFormat/Private/SpirVShaderCompiler.inl, строка 112 · function

```
FString FSpirvShaderCompilerInternalState::GetSPVExtension() const
```

AST · строки 112–127

```
114 Выбор ветви — switch (HitGroupShaderType)
116   Ветка EHitGroupShaderType::AnyHit
117     Возвращает TEXT("anyhit.spv")
118   Ветка EHitGroupShaderType::Intersection
119     Возвращает TEXT("intersection.spv")
120   Ветка EHitGroupShaderType::ClosestHit
121     Возвращает TEXT("closesthit.spv")
122   Ветка EHitGroupShaderType::None
123     Операция — [[fallthrough]];
124   Ветка default
125     Возвращает TEXT("spv")
126 Операция — ;
```

<a id="sym-991382"></a>

## FSpirvShaderCompilerInternalState::ShouldStripReflect

Source/Developer/VulkanShaderFormat/Private/SpirVShaderCompiler.inl, строка 128 · function

```
bool FSpirvShaderCompilerInternalState::ShouldStripReflect() const
```

AST · строки 128–131

```
130 Возвращает (IsRayTracingShader() || (IsAndroid() && Input.Environment.GetCompileArgument(TEXT("STRIP_REFLECT_ANDROID"), true)))
```

<a id="sym-991383"></a>

## FSpirvShaderCompilerInternalState::IsSM6

Source/Developer/VulkanShaderFormat/Private/SpirVShaderCompiler.inl, строка 134 · prototype

```
bool FSpirvShaderCompilerInternalState::IsSM6() const
```

Явное объявление · строки 134–134

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-991384"></a>

## FSpirvShaderCompilerInternalState::IsSM5

Source/Developer/VulkanShaderFormat/Private/SpirVShaderCompiler.inl, строка 135 · prototype

```
bool FSpirvShaderCompilerInternalState::IsSM5() const
```

Явное объявление · строки 135–135

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-991385"></a>

## FSpirvShaderCompilerInternalState::IsMobileES31

Source/Developer/VulkanShaderFormat/Private/SpirVShaderCompiler.inl, строка 136 · prototype

```
bool FSpirvShaderCompilerInternalState::IsMobileES31() const
```

Явное объявление · строки 136–136

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-991386"></a>

## FSpirvShaderCompilerInternalState::GetMinimumTargetEnvironment

Source/Developer/VulkanShaderFormat/Private/SpirVShaderCompiler.inl, строка 137 · prototype

```
CrossCompiler::FShaderConductorOptions::ETargetEnvironment FSpirvShaderCompilerInternalState::GetMinimumTargetEnvironment() const
```

Явное объявление · строки 137–137

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-991387"></a>

## FSpirvShaderCompilerInternalState::IsAndroid

Source/Developer/VulkanShaderFormat/Private/SpirVShaderCompiler.inl, строка 138 · prototype

```
bool FSpirvShaderCompilerInternalState::IsAndroid() const
```

Явное объявление · строки 138–138

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-991388"></a>

## FSpirvShaderCompilerInternalState::SupportsOfflineCompiler

Source/Developer/VulkanShaderFormat/Private/SpirVShaderCompiler.inl, строка 139 · prototype

```
bool FSpirvShaderCompilerInternalState::SupportsOfflineCompiler() const
```

Явное объявление · строки 139–139

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-991389"></a>

## SpirvShaderCompilerSerializedOutput::SpirvShaderCompilerSerializedOutput

Source/Developer/VulkanShaderFormat/Private/SpirVShaderCompiler.inl, строка 146 · function

```
SpirvShaderCompilerSerializedOutput::SpirvShaderCompilerSerializedOutput()
```

AST · строки 146–150

```
147 Инициализирует — : Header(FVulkanShaderHeader::EZero)
149 Вызывает FMemory::Memzero(PackedResourceCounts)
```

<a id="sym-991390"></a>

## SpirvShaderCompiler::GetBindlessUBNameFromHeap

Source/Developer/VulkanShaderFormat/Private/SpirVShaderCompiler.inl, строка 171 · function

```
FString SpirvShaderCompiler::GetBindlessUBNameFromHeap(const FString & HeapName)
```

AST · строки 171–180

```
173 Вызывает check(HeapName.StartsWith(kBindlessCBPrefix))
174 Вызывает check(HeapName.EndsWith(kBindlessHeapSuffix))
176 Объявляет — int32 NameStart = HeapName.Find(TEXT("_"), ESearchCase::IgnoreCase, ESearchDir::FromStart, kBindlessCBPrefix.Len() + 1);
177 Вызывает check(NameStart != INDEX_NONE)
178 Операция — NameStart++
179 Возвращает HeapName.Mid(NameStart, HeapName.Len() - NameStart - kBindlessHeapSuffix.Len())
```

<a id="sym-991391"></a>

## SpirvShaderCompiler::GetUBLayoutHash

Source/Developer/VulkanShaderFormat/Private/SpirVShaderCompiler.inl, строка 183 · function

```
uint32 SpirvShaderCompiler::GetUBLayoutHash(const FShaderCompilerInput & ShaderInput,const FString & UBName)
```

AST · строки 183–198

```
185 Объявляет — uint32 LayoutHash = 0;
187 Объявляет — const FUniformBufferEntry* UniformBufferEntry = ShaderInput.Environment.UniformBufferMap.Find(UBName);
188 Если (UniformBufferEntry)
190   Записывает в LayoutHash значение UniformBufferEntry->LayoutHash
192 Иначе
192   Если ((UBName == FShaderParametersMetadata::kRootUniformBufferBindingName) && ShaderInput.RootParametersStructure)
194     Записывает в LayoutHash значение ShaderInput.RootParametersStructure->GetLayoutHash()
197 Возвращает LayoutHash
```

<a id="sym-991392"></a>

## SpirvShaderCompiler::GetGlobalSamplerType

Source/Developer/VulkanShaderFormat/Private/SpirVShaderCompiler.inl, строка 203 · function

```
FVulkanShaderHeader::EGlobalSamplerType SpirvShaderCompiler::GetGlobalSamplerType(const FString & ResourceName)
```

AST · строки 203–219

```
205 Операция — #define VULKAN_GLOBAL_SAMPLER_NAME(FilterWrapName) if (ResourceName.EndsWith(TEXT(#FilterWrapName))) return FVulkanShaderHeader::EGlobalSamplerType::FilterWrapName
207 Если (ResourceName.StartsWith(TEXT("VulkanGlobal")))
209   Вызывает VULKAN_GLOBAL_SAMPLER_NAME(PointClampedSampler)
210   Вызывает VULKAN_GLOBAL_SAMPLER_NAME(PointWrappedSampler)
211   Вызывает VULKAN_GLOBAL_SAMPLER_NAME(BilinearClampedSampler)
212   Вызывает VULKAN_GLOBAL_SAMPLER_NAME(BilinearWrappedSampler)
213   Вызывает VULKAN_GLOBAL_SAMPLER_NAME(TrilinearClampedSampler)
214   Вызывает VULKAN_GLOBAL_SAMPLER_NAME(TrilinearWrappedSampler)
216 Возвращает FVulkanShaderHeader::EGlobalSamplerType::Invalid
218 Операция — #undef VULKAN_GLOBAL_SAMPLER_NAME
```

<a id="sym-991393"></a>

## SpirvShaderCompiler::HasDerivatives

Source/Developer/VulkanShaderFormat/Private/SpirVShaderCompiler.inl, строка 221 · function

```
bool SpirvShaderCompiler::HasDerivatives(const FSpirv & Spirv)
```

AST · строки 221–248

```
223 Цикл — for (FSpirvConstIterator Iter = Spirv.begin(); Iter != Spirv.end(); ++Iter)
225   Выбор ветви — switch (Iter.Opcode())
227     Ветка SpvOpCapability
229       Объявляет — const uint32 Capability = Iter.Operand(1);
230       Если ((Capability == SpvCapabilityComputeDerivativeGroupLinearNV) || (Capability == SpvCapabilityComputeDerivativeGroupQuadsNV))
233         Возвращает true
236       Выходит из ближайшего цикла или switch — break;
238     Ветка SpvOpExtension
239     Ветка SpvOpEntryPoint
241       Возвращает false
243     Ветка default
244       Выходит из ближайшего цикла или switch — break;
247 Возвращает false
```

<a id="sym-991394"></a>

## SpirvShaderCompiler::FillShaderResourceUsageFlags

Source/Developer/VulkanShaderFormat/Private/SpirVShaderCompiler.inl, строка 250 · function

```
void SpirvShaderCompiler::FillShaderResourceUsageFlags(const FSpirvShaderCompilerInternalState & InternalState,SpirvShaderCompilerSerializedOutput & SerializedOutput)
```

AST · строки 250–276

```
252 Объявляет — FShaderCodePackedResourceCounts& PackedResourceCounts = SerializedOutput.PackedResourceCounts;
254 Если (InternalState.Input.Target.GetFrequency() == SF_Compute && InternalState.Input.Environment.CompilerFlags.Contains(CFLAG_CheckForDerivativeOps))
257   Если (!HasDerivatives(SerializedOutput.Spirv))
259     Обновляет PackedResourceCounts.UsageFlags операцией |= с EShaderResourceUsageFlags::NoDerivativeOps
263 Если (InternalState.bSupportsBindless)
265   Обновляет PackedResourceCounts.UsageFlags операцией |= с EShaderResourceUsageFlags::BindlessResources
266   Обновляет PackedResourceCounts.UsageFlags операцией |= с EShaderResourceUsageFlags::BindlessSamplers
269 Если (InternalState.Input.Environment.CompilerFlags.Contains(CFLAG_ShaderBundle))
271   Обновляет PackedResourceCounts.UsageFlags операцией |= с EShaderResourceUsageFlags::ShaderBundle
```

<a id="sym-991395"></a>

## SpirvShaderCompiler::BuildShaderOutput

Source/Developer/VulkanShaderFormat/Private/SpirVShaderCompiler.inl, строка 278 · function

```
void SpirvShaderCompiler::BuildShaderOutput(SpirvShaderCompilerSerializedOutput & SerializedOutput,FShaderCompilerOutput & ShaderOutput,const FSpirvShaderCompilerInternalState & InternalState,const FSpirvReflectBindings & SpirvReflectBindings,const FString & DebugName,TBitArray<> & UsedUniformBufferSlots)
```

AST · строки 278–519

```
287 Объявляет — auto ParseNumber = []<typename T>(const T * Str, bool bEmptyIsZero = false) { check(Str); uint32 Num = 0; int32 Len = 0; // Find terminating character for (int32 Index = 0; Index < 128; Index++) { if (Str[Index] == 0) { Len = Index; break; } } if (Len == 0) { if (bEmptyIsZero) { return 0u; } else { check(0); } } // Find offset to integer type int32 Offset = -1; for (int32 Index = 0; Index < Len; Index++) { if (*(Str + Index) >= '0' && *(Str + Index) <= '9') { Offset = Index; break; } } // Check if we found a number check(Offset >= 0); Str += Offset; while (*(Str) && *Str >= '0' && *Str <= '9') { Num = Num * 10 + *Str++ - '0'; } return Num; };
340 Объявляет — const FShaderCompilerInput& ShaderInput = InternalState.Input;
341 Объявляет — const EShaderFrequency Frequency = InternalState.GetShaderFrequency();
342 Объявляет — FVulkanShaderHeader& Header = SerializedOutput.Header;
344 Записывает в Header.SpirvCRC значение SerializedOutput.SpirvCRC
345 Записывает в Header.RayTracingPayloadType значение ShaderInput.Environment.GetCompileArgument(TEXT("RT_PAYLOAD_TYPE"), 0u)
346 Записывает в Header.RayTracingPayloadSize значение ShaderInput.Environment.GetCompileArgument(TEXT("RT_PAYLOAD_MAX_SIZE"), 0u)
349 Записывает в Header.CodeHash значение FShaderHash::HashBuffer(SerializedOutput.Spirv.Data.GetData(), SerializedOutput.Spirv.GetByteSize())
353 Объявляет — auto FlattenAttributeArrayDimension = [](const SpvReflectInterfaceVariable& Attribute, uint32 FirstArrayDim = 0) { uint32 FlattenedArrayDim = 1; for (uint32 ArrayDimIndex = FirstArrayDim; ArrayDimIndex < Attribute.array.dims_count; ++ArrayDimIndex) { FlattenedArrayDim *= Attribute.array.dims[ArrayDimIndex]; } return FlattenedArrayDim; };
365 Если (Frequency == SF_Vertex)
367   Объявляет — static const FString AttributePrefix = TEXT("ATTRIBUTE");
369   Перебор — for (const SpvReflectInterfaceVariable* Attribute : SpirvReflectBindings.InputAttributes)
371     Если (CrossCompiler::FShaderConductorContext::IsIntermediateSpirvOutputVariable(Attribute->name))
373       Переходит к следующей итерации — continue;
376     Если (!Attribute->semantic)
378       Переходит к следующей итерации — continue;
381     Объявляет — const FString InputAttrName(Attribute->semantic);
382     Если (InputAttrName.StartsWith(AttributePrefix))
384       Объявляет — const uint32 AttributeIndex = ParseNumber(*InputAttrName + AttributePrefix.Len(), /*bEmptyIsZero:*/ true);
385       Объявляет — const uint32 FlattenedArrayDim = FlattenAttributeArrayDimension(*Attribute);
386       Цикл — for (uint32 Index = 0; Index < FlattenedArrayDim; ++Index)
388         Объявляет — const uint32 BitIndex = (AttributeIndex + Index);
389         Обновляет Header.InOutMask операцией |= с (1u << BitIndex)
396 Если (Frequency == SF_Pixel)
398   Объявляет — static const FString TargetPrefix = "SV_Target";
400   Перебор — for (const SpvReflectInterfaceVariable* Attribute : SpirvReflectBindings.OutputAttributes)
403     Если (Attribute->built_in == SpvBuiltInFragDepth)
405       Объявляет — const uint32 BitIndex = (CrossCompiler::FShaderBindingInOutMask::DepthStencilMaskIndex);
406       Обновляет Header.InOutMask операцией |= с (1u << BitIndex)
408     Иначе
411       Объявляет — const FString OutputAttrName(Attribute->semantic);
412       Если (OutputAttrName.StartsWith(TargetPrefix))
414         Объявляет — const uint32 TargetIndex = ParseNumber(*OutputAttrName + TargetPrefix.Len(), /*bEmptyIsZero:*/ true);
416         Объявляет — const uint32 FlattenedArrayDim = FlattenAttributeArrayDimension(*Attribute);
417         Цикл — for (uint32 Index = 0; Index < FlattenedArrayDim; ++Index)
419           Объявляет — const uint32 BitIndex = (TargetIndex + Index);
420           Обновляет Header.InOutMask операцией |= с (1u << BitIndex)
429 Вызывает checkf(Header.UniformBufferInfos.Num() == (UsedUniformBufferSlots.FindLast(true) + 1), TEXT("Some of the Uniform Buffers containing constants weren't flag as in-use.  This might lead to duplicate indices being assigned."))
432 Объявляет — FShaderCompilerResourceTable CompilerSRT;
433 Если (!BuildResourceTableMapping(ShaderInput.Environment.ResourceTableMap, ShaderInput.Environment.UniformBufferMap, UsedUniformBufferSlots, ShaderOutput.ParameterMap, CompilerSRT))
435   Вызывает ShaderOutput.AddErrorf(TEXT("Internal error on BuildResourceTableMapping."))
436   Завершает вызов без значения
438 Вызывает UE::ShaderCompilerCommon::BuildShaderResourceTable(CompilerSRT, SerializedOutput.ShaderResourceTable)
443 Объявляет — const int32 NumUBSlots = CompilerSRT.MaxBoundResourceTable + 1;
444 Если (Header.UniformBufferInfos.Num() < NumUBSlots)
446   Вызывает Header.UniformBufferInfos.SetNumZeroed(NumUBSlots)
449 Объявляет — TArray<FStringView> UBParameterNames = ShaderOutput.ParameterMap.GetAllParameterNamesOfType(EShaderParameterType::UniformBuffer);
450 Перебор — for (const FStringView& ParameterName : UBParameterNames)
452   Объявляет — TOptional<FParameterAllocation> Allocation = ShaderOutput.ParameterMap.FindParameterAllocation(ParameterName);
453   Вызывает check(Allocation.IsSet())
454   Объявляет — const uint32 UniformBufferIndex = Allocation.GetValue().BufferIndex;
456   Объявляет — FVulkanShaderHeader::FUniformBufferInfo& UniformBufferInfo = Header.UniformBufferInfos[UniformBufferIndex];
457   Записывает в UniformBufferInfo.bHasResources значение 1
459   Объявляет — const bool bIsRootParamStructure = (ParameterName == FShaderParametersMetadata::kRootUniformBufferBindingName) && ShaderInput.RootParametersStructure;
460   Если (bIsRootParamStructure)
462     Вызывает check(UniformBufferIndex == FShaderParametersMetadata::kRootCBufferBindingIndex)
463     Объявляет — const uint32 UBLayoutHash = CompilerSRT.ResourceTableLayoutHashes[UniformBufferIndex];
465     Вызывает checkf(!UBLayoutHash || (UBLayoutHash == ShaderInput.RootParametersStructure->GetLayoutHash()), TEXT("Resource table layout hash for RootParametersStructure (0x%08X) should be unset (0x0) or identical to shader input (0x%08X)!"), UBLayoutHash, ShaderInput.RootParametersStructure->GetLayoutHash())
469     Записывает в CompilerSRT.ResourceTableLayoutHashes[UniformBufferIndex] значение ShaderInput.RootParametersStructure->GetLayoutHash()
471   Иначе
473     Объявляет — const uint32 UBLayoutHash = CompilerSRT.ResourceTableLayoutHashes[UniformBufferIndex];
474     Вызывает checkf(!UniformBufferInfo.LayoutHash || (UniformBufferInfo.LayoutHash == UBLayoutHash), TEXT("Existing layout hash (0x%08X) should be unset (resource only UB) or identical to resource table (0x%08X)!"), UniformBufferInfo.LayoutHash, UBLayoutHash)
477     Записывает в UniformBufferInfo.LayoutHash значение UBLayoutHash
483 Записывает в ShaderOutput.bSucceeded значение true
489 Если (ShaderInput.ExtraSettings.bExtractShaderSource)
491   Объявляет — TArray<ANSICHAR> AssemblyText;
492   Если (CrossCompiler::FShaderConductorContext::Disassemble(CrossCompiler::EShaderConductorIR::Spirv, SerializedOutput.Spirv.GetByteData(), SerializedOutput.Spirv.GetByteSize(), AssemblyText))
494     Записывает в ShaderOutput.ModifiedShaderSource значение FString(AssemblyText.GetData())
497 Если (ShaderInput.ExtraSettings.OfflineCompilerPath.Len() > 0)
499   Если (InternalState.SupportsOfflineCompiler())
501     Вызывает CompileShaderOffline(ShaderInput, ShaderOutput, (const ANSICHAR*)SerializedOutput.Spirv.GetByteData(), SerializedOutput.Spirv.GetByteSize(), true, SerializedOutput.SpirvEntryPointName)
506 Если (!InternalState.IsRayTracingShader())
508   Вызывает CullGlobalUniformBuffers(ShaderInput.Environment.UniformBufferMap, ShaderOutput.ParameterMap)
511 Ветка препроцессора — #if VULKAN_ENABLE_BINDING_DEBUG_NAMES
512   Записывает в Header.DebugName значение DebugName
513   Ветка препроцессора — #else
514     Если (ShaderInput.Environment.CompilerFlags.Contains(CFLAG_ExtraShaderData))
516       Записывает в Header.DebugName значение ShaderInput.GenerateShaderName()
```

<a id="sym-991396"></a>

## SpirvShaderCompiler::BuildShaderOutput::__anoncacf12fb0102

Source/Developer/VulkanShaderFormat/Private/SpirVShaderCompiler.inl, строка 354 · function

```
SpirvShaderCompiler::BuildShaderOutput::__anoncacf12fb0102(const SpvReflectInterfaceVariable& Attribute, uint32 FirstArrayDim = 0)
```

Лямбда AST · строки 354–361

```
353 Захват лямбды — []
355 Объявляет — uint32 FlattenedArrayDim = 1;
356 Цикл — for (uint32 ArrayDimIndex = FirstArrayDim; ArrayDimIndex < Attribute.array.dims_count; ++ArrayDimIndex)
358   Обновляет FlattenedArrayDim операцией *= с Attribute.array.dims[ArrayDimIndex]
360 Возвращает FlattenedArrayDim
```

<a id="sym-991397"></a>

## SpirvShaderCompiler::GatherSpirvReflectionBindings

Source/Developer/VulkanShaderFormat/Private/SpirVShaderCompiler.inl, строка 524 · function

```
void SpirvShaderCompiler::GatherSpirvReflectionBindings(spv_reflect::ShaderModule & Reflection,FSpirvReflectBindings & OutBindings,TSet<FString> & OutBindlessUB,const FSpirvShaderCompilerInternalState & InternalState)
```

AST · строки 524–630

```
531 Объявляет — TArray<SpvReflectDescriptorSet*> DescriptorSets;
532 Объявляет — uint32 NumDescriptorSets = 0;
535 Объявляет — const EShaderFrequency ShaderFrequency = InternalState.GetShaderFrequency();
536 Объявляет — const uint32 StageIndex = (uint32)ShaderStage::GetStageForFrequency(ShaderFrequency);
537 Объявляет — const uint32 DescSetNo = InternalState.bSupportsBindless ? VulkanBindless::MaxNumSets + StageIndex : StageIndex;
539 Объявляет — SpvReflectResult SpvResult = Reflection.EnumerateDescriptorSets(&NumDescriptorSets, nullptr);
540 Вызывает check(SpvResult == SPV_REFLECT_RESULT_SUCCESS)
541 Если (NumDescriptorSets > 0)
543   Вызывает DescriptorSets.SetNum(NumDescriptorSets)
544   Записывает в SpvResult значение Reflection.EnumerateDescriptorSets(&NumDescriptorSets, DescriptorSets.GetData())
545   Вызывает check(SpvResult == SPV_REFLECT_RESULT_SUCCESS)
547   Перебор — for (const SpvReflectDescriptorSet* DescSet : DescriptorSets)
549     Вызывает Reflection.ChangeDescriptorSetNumber(DescSet, DescSetNo)
553 Вызывает OutBindings.GatherInputAttributes(Reflection)
554 Вызывает OutBindings.GatherOutputAttributes(Reflection)
555 Вызывает OutBindings.GatherDescriptorBindings(Reflection)
558 Вызывает OutBindings.SBufferUAVs.Append(OutBindings.SBufferSRVs)
559 Вызывает OutBindings.SBufferSRVs.Empty()
562 Если (ShaderFrequency == SF_Vertex)
564   Вызывает OutBindings.AssignInputAttributeLocationsBySemanticIndex(Reflection, CrossCompiler::FShaderConductorContext::GetIdentifierTable().InputAttribute)
568 Если (InternalState.bSupportsBindless)
571   Объявляет — auto MoveBindlessHeaps = [&](TArray<SpvReflectDescriptorBinding*>& BindingArray, const TCHAR* HeapPrefix, uint32 BinldessDescSetNo, int32& InOutNumBindlessEntries) { InOutNumBindlessEntries += BindingArray.Num(); for (int32 Index = BindingArray.Num() - 1; Index >= 0; --Index) { const SpvReflectDescriptorBinding* pBinding = BindingArray[Index]; const FString BindingName(pBinding->name); if (BindingName.StartsWith(HeapPrefix)) { const uint32 Binding = 0; // single bindless heap per descriptor set Reflection.ChangeDescriptorBindingNumbers(pBinding, Binding, BinldessDescSetNo); BindingArray.RemoveAtSwap(Index); } } };
589   Вызывает MoveBindlessHeaps(OutBindings.Samplers, FShaderParameterParser::kBindlessSamplerArrayPrefix, VulkanBindless::BindlessSamplerSet, OutBindings.NumBindlessSamplers)
592   Вызывает MoveBindlessHeaps(OutBindings.SBufferUAVs, FShaderParameterParser::kBindlessUAVArrayPrefix, VulkanBindless::BindlessStorageBufferSet, OutBindings.NumBindlessResources)
593   Вызывает MoveBindlessHeaps(OutBindings.SBufferUAVs, FShaderParameterParser::kBindlessSRVArrayPrefix, VulkanBindless::BindlessStorageBufferSet, OutBindings.NumBindlessResources)
594   Вызывает MoveBindlessHeaps(OutBindings.TextureSRVs, FShaderParameterParser::kBindlessSRVArrayPrefix, VulkanBindless::BindlessSampledImageSet, OutBindings.NumBindlessResources)
595   Вызывает MoveBindlessHeaps(OutBindings.TextureUAVs, FShaderParameterParser::kBindlessUAVArrayPrefix, VulkanBindless::BindlessStorageImageSet, OutBindings.NumBindlessResources)
596   Вызывает MoveBindlessHeaps(OutBindings.TextureUAVs, FShaderParameterParser::kBindlessSRVArrayPrefix, VulkanBindless::BindlessStorageImageSet, OutBindings.NumBindlessResources)
597   Вызывает MoveBindlessHeaps(OutBindings.TBufferSRVs, FShaderParameterParser::kBindlessSRVArrayPrefix, VulkanBindless::BindlessUniformTexelBufferSet, OutBindings.NumBindlessResources)
598   Вызывает MoveBindlessHeaps(OutBindings.TBufferUAVs, FShaderParameterParser::kBindlessUAVArrayPrefix, VulkanBindless::BindlessStorageTexelBufferSet, OutBindings.NumBindlessResources)
599   Вызывает MoveBindlessHeaps(OutBindings.AccelerationStructures, FShaderParameterParser::kBindlessSRVArrayPrefix, VulkanBindless::BindlessAccelerationStructureSet, OutBindings.NumBindlessResources)
600   Вызывает MoveBindlessHeaps(OutBindings.UniformBuffers, FShaderParameterParser::kBindlessCBVArrayPrefix, VulkanBindless::BindlessUniformBufferSet, OutBindings.NumBindlessResources)
604   Объявляет — const uint32 BindingOffset = (StageIndex * VulkanBindless::MaxUniformBuffersPerStage);
605   Цикл — for (int32 Index = OutBindings.UniformBuffers.Num() - 1; Index >= 0; --Index)
607     Объявляет — const SpvReflectDescriptorBinding* pBinding = OutBindings.UniformBuffers[Index];
608     Объявляет — const FString BindingName(pBinding->name);
609     Если (BindingName.StartsWith(kBindlessCBPrefix))
611       Вызывает check(InternalState.bUseBindlessUniformBuffer || InternalState.bUseStaticUniformBufferBindings)
612       Вызывает Reflection.ChangeDescriptorBindingNumbers(pBinding, 0, VulkanBindless::BindlessUniformBufferSet)
613       Объявляет — const FString BindlessUBName = GetBindlessUBNameFromHeap(BindingName);
614       Если (!InternalState.PushConstantUBs.Contains(BindlessUBName))
616         Вызывает checkf(InternalState.AllBindlessUBs.Contains(BindlessUBName), TEXT("Bindless Uniform Buffer was found in SPIRV but not tracked in internal state"))
617         Вызывает OutBindlessUB.Add(BindlessUBName)
619       Вызывает OutBindings.UniformBuffers.RemoveAtSwap(Index)
621     Иначе
623       Вызывает Reflection.ChangeDescriptorBindingNumbers(pBinding, BindingOffset + pBinding->binding, VulkanBindless::BindlessSingleUseUniformBufferSet)
627   Вызывает checkf(OutBindings.UniformBuffers.Num() <= VulkanBindless::MaxUniformBuffersPerStage, TEXT("Too many UB bindings in shader."))
```

<a id="sym-991398"></a>

## SpirvShaderCompiler::GatherSpirvReflectionBindings::__anoncacf12fb0202

Source/Developer/VulkanShaderFormat/Private/SpirVShaderCompiler.inl, строка 572 · function

```
SpirvShaderCompiler::GatherSpirvReflectionBindings::__anoncacf12fb0202(TArray<SpvReflectDescriptorBinding*>& BindingArray, const TCHAR* HeapPrefix, uint32 BinldessDescSetNo, int32& InOutNumBindlessEntries)
```

Лямбда AST · строки 572–586

```
571 Захват лямбды — [&]
573 Обновляет InOutNumBindlessEntries операцией += с BindingArray.Num()
575 Цикл — for (int32 Index = BindingArray.Num() - 1; Index >= 0; --Index)
577   Объявляет — const SpvReflectDescriptorBinding* pBinding = BindingArray[Index];
578   Объявляет — const FString BindingName(pBinding->name);
579   Если (BindingName.StartsWith(HeapPrefix))
581     Объявляет — const uint32 Binding = 0;
582     Вызывает Reflection.ChangeDescriptorBindingNumbers(pBinding, Binding, BinldessDescSetNo)
583     Вызывает BindingArray.RemoveAtSwap(Index)
```

<a id="sym-991399"></a>

## SpirvShaderCompiler::CalculateSpirvInstructionCount

Source/Developer/VulkanShaderFormat/Private/SpirVShaderCompiler.inl, строка 632 · function

```
uint32 SpirvShaderCompiler::CalculateSpirvInstructionCount(FSpirv & Spirv)
```

AST · строки 632–679

```
635 Объявляет — bool bInsideFunction = false;
636 Объявляет — uint32 ApproxInstructionCount = 0;
637 Цикл — for (FSpirvConstIterator Iter = Spirv.cbegin(); Iter != Spirv.cend(); ++Iter)
639   Выбор ветви — switch (Iter.Opcode())
642     Ветка SpvOpFunction
644       Вызывает check(!bInsideFunction)
645       Записывает в bInsideFunction значение true
647       Выходит из ближайшего цикла или switch — break;
649     Ветка SpvOpFunctionEnd
651       Вызывает check(bInsideFunction)
652       Записывает в bInsideFunction значение false
654       Выходит из ближайшего цикла или switch — break;
656     Ветка SpvOpLabel
657     Ветка SpvOpAccessChain
658     Ветка SpvOpSelectionMerge
659     Ветка SpvOpCompositeConstruct
660     Ветка SpvOpCompositeInsert
661     Ветка SpvOpCompositeExtract
663       Выходит из ближайшего цикла или switch — break;
665     Ветка default
667       Если (bInsideFunction)
669         Операция — ++ApproxInstructionCount
672       Выходит из ближайшего цикла или switch — break;
676 Вызывает check(!bInsideFunction)
678 Возвращает ApproxInstructionCount
```

<a id="sym-991400"></a>

## SpirvShaderCompiler::BuildShaderOutputFromSpirv

Source/Developer/VulkanShaderFormat/Private/SpirVShaderCompiler.inl, строка 682 · function

```
bool SpirvShaderCompiler::BuildShaderOutputFromSpirv(CrossCompiler::FShaderConductorContext & CompilerContext,const FSpirvShaderCompilerInternalState & InternalState,SpirvShaderCompilerSerializedOutput & SerializedOutput,FShaderCompilerOutput & Output)
```

AST · строки 682–1038

```
690 Объявляет — const size_t SpirvDataSize = SerializedOutput.Spirv.GetByteSize();
691 Объявляет — spv_reflect::ShaderModule Reflection(SpirvDataSize, SerializedOutput.Spirv.GetByteData(), SPV_REFLECT_MODULE_FLAG_SAMPLER_IMAGE_USAGE);
692 Вызывает check(Reflection.GetResult() == SPV_REFLECT_RESULT_SUCCESS)
698 Вызывает checkf(Reflection.GetEntryPointCount() == 1, TEXT("Too many entry points in SPIR-V module: Expected 1, but got %d"), Reflection.GetEntryPointCount())
699 Объявляет — const SpvReflectResult Result = Reflection.ChangeEntryPointName(0, "main_00000000_00000000");
700 Вызывает check(Result == SPV_REFLECT_RESULT_SUCCESS)
703 Объявляет — FSpirvReflectBindings Bindings;
704 Вызывает GatherSpirvReflectionBindings(Reflection, Bindings, SerializedOutput.UsedBindlessUB, InternalState)
706 Если (InternalState.bHasShaderRecordGlobals)
710   Объявляет — TArray<FSpirvStructureMemberData> Members = ParseSpirvStructureMembers(SerializedOutput.Spirv, "VulkanShaderRecordLooseParameterData");
711   Перебор — for (const FSpirvStructureMemberData& MemberData : Members)
713     Если (MemberData.Name.Len() > 0)
715       Вызывает checkf(MemberData.Offset >= 0, TEXT("Shader Record Global was named but never decorated with an Offset."))
716       Вызывает checkf(MemberData.Size > 0, TEXT("Shader Record Global was named but the structure never assigned types."))
718       Вызывает HandleReflectedGlobalConstantBufferMember( InternalState.Input, *InternalState.ParameterParser, MemberData.Name, 0 /*ConstantBufferIndex*/, MemberData.Offset /*ReflectionOffset*/, MemberData.Size /*ReflectionSize*/, Output )
731 Объявляет — const FString UBOGlobalsNameSpv(CrossCompiler::FShaderConductorContext::GetIdentifierTable().GlobalsUniformBuffer);
732 Объявляет — const FString UBORootParamNameSpv(FShaderParametersMetadata::kRootUniformBufferBindingName);
734 Объявляет — TBitArray<> UsedUniformBufferSlots;
735 Объявляет — const int32 MaxNumBits = VulkanBindless::MaxUniformBuffersPerStage * SF_NumFrequencies;
736 Вызывает UsedUniformBufferSlots.Init(false, MaxNumBits)
740 Объявляет — const ShaderStage::EStage UEStage = ShaderStage::GetStageForFrequency(InternalState.GetShaderFrequency());
741 Объявляет — const int32 StageOffset = InternalState.bSupportsBindless ? VulkanBindless::GetOffsetForFrequency(InternalState.GetShaderFrequency()) : 0;
742 Объявляет — const uint32_t DescSetNumber = InternalState.bSupportsBindless ? (uint32_t)VulkanBindless::BindlessSingleUseUniformBufferSet : (uint32_t)UEStage;
744 Объявляет — auto AddShaderValidationType = [](uint32_t VulkanBindingIndex, const FShaderParameterParser::FParsedShaderParameter* ParsedParam, FShaderCompilerOutput& Output) { /*if (ParsedParam) { if (IsResourceBindingTypeSRV(ParsedParam->ParsedTypeDecl)) { AddShaderValidationSRVType(VulkanBindingIndex, ParsedParam->ParsedTypeDecl, Output); } else { AddShaderValidationUAVType(VulkanBindingIndex, ParsedParam->ParsedTypeDecl, Output); } }*/ };
759 Объявляет — auto AddReflectionInfos = [&](TArray<SpvReflectDescriptorBinding*>& BindingArray, const VkDescriptorType DescriptorType, int32 BindingTypeCount, bool bIsPackedUniformBuffer=false) { for (const SpvReflectDescriptorBinding* Binding : BindingArray) { checkf(!InternalState.bSupportsBindless || (DescriptorType == VK_DESCRIPTOR_TYPE_UNIFORM_BUFFER), TEXT("Bindless shaders should only have uniform buffers.")); const FString ResourceName(Binding->name); const bool bIsGlobalOrRootBuffer = ((UBOGlobalsNameSpv == ResourceName) || (UBORootParamNameSpv == ResourceName)); if ((bIsPackedUniformBuffer && !bIsGlobalOrRootBuffer) || ((!bIsPackedUniformBuffer) && bIsGlobalOrRootBuffer)) { continue; } const int32 BindingSlot = SerializedOutput.Header.Bindings.Num(); const int32 BindingIndex = (StageOffset < 0) ? VulkanBindless::MaxUniformBuffersTotal - BindingSlot - 1 : StageOffset + BindingSlot; FVulkanShaderHeader::FBindingInfo& BindingInfo = SerializedOutput.Header.Bindings.AddZeroed_GetRef(); BindingInfo.DescriptorType = DescriptorType; #if VULKAN_ENABLE_BINDING_DEBUG_NAMES BindingInfo.DebugName = ResourceName; #endif const SpvReflectResult SpvResult = Reflection.ChangeDescriptorBindingNumbers(Binding, BindingIndex, DescSetNumber); check(SpvResult == SPV_REFLECT_RESULT_SUCCESS); const int32 ReflectionSlot = BindingSlot; check(InternalState.ParameterParser); const FShaderParameterParser::FParsedShaderParameter* ParsedParam = InternalState.ParameterParser->FindParameterInfosUnsafe(ResourceName); switch (DescriptorType) { case VK_DESCRIPTOR_TYPE_STORAGE_TEXEL_BUFFER: case VK_DESCRIPTOR_TYPE_STORAGE_BUFFER: case VK_DESCRIPTOR_TYPE_STORAGE_IMAGE: HandleReflectedShaderUAV(ResourceName, BindingTypeCount, ReflectionSlot, 1, Output); AddShaderValidationType(BindingTypeCount, ParsedParam, Output); break; case VK_DESCRIPTOR_TYPE_SAMPLED_IMAGE: case VK_DESCRIPTOR_TYPE_UNIFORM_TEXEL_BUFFER: HandleReflectedShaderResource(ResourceName, BindingTypeCount, ReflectionSlot, 1, Output); AddShaderValidationType(BindingTypeCount, ParsedParam, Output); break; case VK_DESCRIPTOR_TYPE_SAMPLER: { // Regular samplers need reflection to get bindings, global samplers get bound automagically. FVulkanShaderHeader::EGlobalSamplerType GlobalSamplerType = GetGlobalSamplerType(ResourceName); if (GlobalSamplerType == FVulkanShaderHeader::EGlobalSamplerType::Invalid) { HandleReflectedShaderSampler(ResourceName, ReflectionSlot, Output); } else { FVulkanShaderHeader::FGlobalSamplerInfo& GlobalSamplerInfo = SerializedOutput.Header.GlobalSamplerInfos.AddZeroed_GetRef(); GlobalSamplerInfo.BindingIndex = BindingSlot; GlobalSamplerInfo.Type = GlobalSamplerType; } } break; case VK_DESCRIPTOR_TYPE_ACCELERATION_STRUCTURE_KHR: HandleReflectedShaderResource(ResourceName, BindingTypeCount, ReflectionSlot, 1, Output); AddShaderValidationType(BindingTypeCount, ParsedParam, Output); break; case VK_DESCRIPTOR_TYPE_INPUT_ATTACHMENT: { SerializedOutput.Header.InputAttachmentsMask |= (1u << Binding->input_attachment_index); FVulkanShaderHeader::FInputAttachmentInfo& InputAttachmentInfo = SerializedOutput.Header.InputAttachmentInfos.AddZeroed_GetRef(); InputAttachmentInfo.BindingIndex = BindingSlot; InputAttachmentInfo.Type = (FVulkanShaderHeader::EAttachmentType)Binding->input_attachment_index; } break; case VK_DESCRIPTOR_TYPE_UNIFORM_BUFFER: { if (bIsPackedUniformBuffer) { // Use the given global ResourceName instead of patching it to _Globals_h if (InternalState.UseRootParametersStructure()) { check(ReflectionSlot == FShaderParametersMetadata::kRootCBufferBindingIndex); HandleReflectedUniformBuffer(InternalState.Input, ResourceName, ReflectionSlot, Output); } // Register all uniform buffer members of Globals as loose data for (uint32 MemberIndex = 0; MemberIndex < Binding->block.member_count; ++MemberIndex) { const SpvReflectBlockVariable& Member = Binding->block.members[MemberIndex]; const FString MemberName(Member.name); FStringView AdjustedMemberName(MemberName); const EShaderParameterType BindlessParameterType = FShaderParameterParser::ParseAndRemoveBindlessParameterPrefix(AdjustedMemberName); // Add all members of global ub, and only bindless samplers/resources for root param if (!InternalState.UseRootParametersStructure() || BindlessParameterType != EShaderParameterType::LooseData) { check(BindingTypeCount == 0); // Global constants should always be the first UB HandleReflectedGlobalConstantBufferMember( InternalState.Input, *InternalState.ParameterParser, MemberName, BindingTypeCount, Member.absolute_offset, Member.size, Output ); } SerializedOutput.Header.PackedGlobalsSize = FMath::Max<uint32>((Member.absolute_offset + Member.size), SerializedOutput.Header.PackedGlobalsSize); SerializedOutput.Header.PackedGlobalsSize = Align(SerializedOutput.Header.PackedGlobalsSize, 16u); } } else { check(BindingTypeCount == ReflectionSlot); check(!UsedUniformBufferSlots[ReflectionSlot]); HandleReflectedUniformBuffer(InternalState.Input, ResourceName, ReflectionSlot, Output); AddShaderValidationUBSize(BindingTypeCount, Binding->block.padded_size, Output); const EUniformBufferMemberReflectionReason Reason = ShouldReflectUniformBufferMembers(InternalState.Input, ResourceName); if (Reason != EUniformBufferMemberReflectionReason::None) { // Register uniform buffer members that are in use for (uint32 MemberIndex = 0; MemberIndex < Binding->block.member_count; ++MemberIndex) { const SpvReflectBlockVariable& Member = Binding->block.members[MemberIndex]; if ((Member.flags & SPV_REFLECT_VARIABLE_FLAGS_UNUSED) != 0) { continue; } const FString MemberName(Member.name); HandleReflectedUniformBufferConstantBufferMember( InternalState.Input, Reason, ResourceName, ReflectionSlot, MemberName, Member.absolute_offset, Member.size, Output ); } } } check(!UsedUniformBufferSlots[ReflectionSlot]); UsedUniformBufferSlots[ReflectionSlot] = true; FVulkanShaderHeader::FUniformBufferInfo& UniformBufferInfo = SerializedOutput.Header.UniformBufferInfos.AddZeroed_GetRef(); UniformBufferInfo.LayoutHash = GetUBLayoutHash(InternalState.Input, ResourceName); check(SerializedOutput.Header.Bindings.Num() == SerializedOutput.Header.UniformBufferInfos.Num()); } break; default: check(false); break; }; BindingTypeCount++; } return BindingTypeCount; };
932 Объявляет — const int32 GlobalUBCount = AddReflectionInfos(Bindings.UniformBuffers, VK_DESCRIPTOR_TYPE_UNIFORM_BUFFER, 0, true);
933 Объявляет — const int32 UBOBindings = AddReflectionInfos(Bindings.UniformBuffers, VK_DESCRIPTOR_TYPE_UNIFORM_BUFFER, GlobalUBCount);
934 Записывает в SerializedOutput.Header.NumBoundUniformBuffers значение UBOBindings
935 Записывает в SerializedOutput.PackedResourceCounts.NumCBs значение (uint8)UBOBindings
936 Вызывает checkf(UBOBindings <= VulkanBindless::MaxUniformBuffersPerStage, TEXT("Too many UB bindings in shader."))
938 Вызывает AddReflectionInfos(Bindings.InputAttachments, VK_DESCRIPTOR_TYPE_INPUT_ATTACHMENT, 0)
940 Объявляет — int32 UAVBindings = 0;
941 Записывает в UAVBindings значение AddReflectionInfos(Bindings.TBufferUAVs, VK_DESCRIPTOR_TYPE_STORAGE_TEXEL_BUFFER, UAVBindings)
942 Записывает в UAVBindings значение AddReflectionInfos(Bindings.SBufferUAVs, VK_DESCRIPTOR_TYPE_STORAGE_BUFFER, UAVBindings)
943 Записывает в UAVBindings значение AddReflectionInfos(Bindings.TextureUAVs, VK_DESCRIPTOR_TYPE_STORAGE_IMAGE, UAVBindings)
944 Записывает в SerializedOutput.PackedResourceCounts.NumUAVs значение (uint8)UAVBindings
946 Объявляет — int32 SRVBindings = 0;
947 Записывает в SRVBindings значение AddReflectionInfos(Bindings.TBufferSRVs, VK_DESCRIPTOR_TYPE_UNIFORM_TEXEL_BUFFER, SRVBindings)
948 Вызывает checkf(Bindings.SBufferSRVs.IsEmpty(), TEXT("GatherSpirvReflectionBindings should have dumped all SBufferSRVs into SBufferUAVs."))
949 Записывает в SRVBindings значение AddReflectionInfos(Bindings.TextureSRVs, VK_DESCRIPTOR_TYPE_SAMPLED_IMAGE, SRVBindings)
950 Записывает в SerializedOutput.PackedResourceCounts.NumSRVs значение (uint8)SRVBindings
952 Записывает в Output.NumTextureSamplers значение AddReflectionInfos(Bindings.Samplers, VK_DESCRIPTOR_TYPE_SAMPLER, 0)
953 Записывает в SerializedOutput.PackedResourceCounts.NumSamplers значение (uint8)Output.NumTextureSamplers
956 Если (InternalState.bSupportsBindless)
958   Вызывает Output.AddStatistic<uint32>(TEXT("Bindless Resources"), Bindings.NumBindlessResources)
959   Вызывает Output.AddStatistic<uint32>(TEXT("Bindless Samplers"), Bindings.NumBindlessSamplers)
961 Иначе
963   Вызывает Output.AddStatistic<uint32>(TEXT("Resources Used"), (uint32)SRVBindings)
964   Вызывает Output.AddStatistic<uint32>(TEXT("RW Resources Used"), (uint32)UAVBindings)
965   Вызывает Output.AddStatistic<uint32>(TEXT("Samplers Used"), Output.NumTextureSamplers)
968 Вызывает AddReflectionInfos(Bindings.AccelerationStructures, VK_DESCRIPTOR_TYPE_ACCELERATION_STRUCTURE_KHR, 0)
971 Записывает в Output.Target значение InternalState.Input.Target
974 Записывает в SerializedOutput.Spirv.Data значение TArray<uint32>(Reflection.GetCode(), Reflection.GetCodeSize() / 4)
977 Записывает в SerializedOutput.Header.SpecializationConstantData значение UE::ShaderCompilerCommon::ProcessSpirvSpecializationConstants(InternalState.Input, CompilerContext, Reflection, Bindings, Output)
980 Если (InternalState.ShouldStripReflect())
982   Объявляет — const char* OptArgs[] = { "--strip-reflect", "-O"};
983   Если (!CompilerContext.OptimizeSpirv(SerializedOutput.Spirv.Data, OptArgs, UE_ARRAY_COUNT(OptArgs)))
985     Вызывает Output.AddErrorf(TEXT("Failed to strip debug instructions from SPIR-V module"))
986     Возвращает false
991 Если (InternalState.IsAndroid())
993   Объявляет — const char* OptArgs[] = { "--android-driver-patch", // FORT-733360: Some Adreno drivers have bugs for interpolators, which are arrays, // hence we need to get rid of them. "--adv-interface-variable-scalar-replacement=skip-matrices" };
999   Если (!CompilerContext.OptimizeSpirv(SerializedOutput.Spirv.Data, OptArgs, UE_ARRAY_COUNT(OptArgs)))
1001     Вызывает Output.AddErrorf(TEXT("Failed to apply driver patches for Android"))
1002     Возвращает false
1007 Если (InternalState.HasMultipleEntryPoints() && (InternalState.HitGroupShaderType != FSpirvShaderCompilerInternalState::EHitGroupShaderType::ClosestHit))
1009   Записывает в SerializedOutput.SpirvEntryPointName значение "main_00000000_00000000"
1011 Иначе
1013   Записывает в SerializedOutput.SpirvEntryPointName значение PatchSpirvEntryPointWithCRC(SerializedOutput.Spirv, SerializedOutput.SpirvCRC)
1016 Записывает в Output.NumInstructions значение CalculateSpirvInstructionCount(SerializedOutput.Spirv)
1018 Вызывает BuildShaderOutput( SerializedOutput, Output, InternalState, Bindings, InternalState.GetDebugName(), UsedUniformBufferSlots )
1027 Если (InternalState.bDebugDump)
1029   Объявляет — FString SPVExt(InternalState.GetSPVExtension());
1030   Объявляет — FString SPVASMExt(SPVExt + TEXT("asm"));
1033   Вызывает DumpDebugShaderBinary(InternalState.Input, SerializedOutput.Spirv.GetByteData(), SerializedOutput.Spirv.GetByteSize(), SPVExt)
1034   Вызывает DumpDebugShaderDisassembledSpirv(InternalState.Input, SerializedOutput.Spirv.GetByteData(), SerializedOutput.Spirv.GetByteSize(), SPVASMExt)
1037 Возвращает true
```

<a id="sym-991401"></a>

## SpirvShaderCompiler::BuildShaderOutputFromSpirv::__anoncacf12fb0302

Source/Developer/VulkanShaderFormat/Private/SpirVShaderCompiler.inl, строка 745 · function

```
SpirvShaderCompiler::BuildShaderOutputFromSpirv::__anoncacf12fb0302(uint32_t VulkanBindingIndex, const FShaderParameterParser::FParsedShaderParameter* ParsedParam, FShaderCompilerOutput& Output)
```

Лямбда AST · строки 745–757

```
744 Захват лямбды — []
745 Пустое тело функции.
```

<a id="sym-991402"></a>

## SpirvShaderCompiler::BuildShaderOutputFromSpirv::__anoncacf12fb0402

Source/Developer/VulkanShaderFormat/Private/SpirVShaderCompiler.inl, строка 760 · function

```
SpirvShaderCompiler::BuildShaderOutputFromSpirv::__anoncacf12fb0402(TArray<SpvReflectDescriptorBinding*>& BindingArray, const VkDescriptorType DescriptorType, int32 BindingTypeCount, bool bIsPackedUniformBuffer=false)
```

Лямбда AST · строки 760–929

```
759 Захват лямбды — [&]
761 Перебор — for (const SpvReflectDescriptorBinding* Binding : BindingArray)
763   Вызывает checkf(!InternalState.bSupportsBindless || (DescriptorType == VK_DESCRIPTOR_TYPE_UNIFORM_BUFFER), TEXT("Bindless shaders should only have uniform buffers."))
766   Объявляет — const FString ResourceName(Binding->name);
768   Объявляет — const bool bIsGlobalOrRootBuffer = ((UBOGlobalsNameSpv == ResourceName) || (UBORootParamNameSpv == ResourceName));
769   Если ((bIsPackedUniformBuffer && !bIsGlobalOrRootBuffer) || ((!bIsPackedUniformBuffer) && bIsGlobalOrRootBuffer))
771     Переходит к следующей итерации — continue;
774   Объявляет — const int32 BindingSlot = SerializedOutput.Header.Bindings.Num();
775   Объявляет — const int32 BindingIndex = (StageOffset < 0) ? VulkanBindless::MaxUniformBuffersTotal - BindingSlot - 1 : StageOffset + BindingSlot;
776   Объявляет — FVulkanShaderHeader::FBindingInfo& BindingInfo = SerializedOutput.Header.Bindings.AddZeroed_GetRef();
777   Записывает в BindingInfo.DescriptorType значение DescriptorType
779   Ветка препроцессора — #if VULKAN_ENABLE_BINDING_DEBUG_NAMES
780     Записывает в BindingInfo.DebugName значение ResourceName
783   Объявляет — const SpvReflectResult SpvResult = Reflection.ChangeDescriptorBindingNumbers(Binding, BindingIndex, DescSetNumber);
784   Вызывает check(SpvResult == SPV_REFLECT_RESULT_SUCCESS)
786   Объявляет — const int32 ReflectionSlot = BindingSlot;
787   Вызывает check(InternalState.ParameterParser)
788   Объявляет — const FShaderParameterParser::FParsedShaderParameter* ParsedParam = InternalState.ParameterParser->FindParameterInfosUnsafe(ResourceName);
790   Выбор ветви — switch (DescriptorType)
792     Ветка VK_DESCRIPTOR_TYPE_STORAGE_TEXEL_BUFFER
793     Ветка VK_DESCRIPTOR_TYPE_STORAGE_BUFFER
794     Ветка VK_DESCRIPTOR_TYPE_STORAGE_IMAGE
795       Вызывает HandleReflectedShaderUAV(ResourceName, BindingTypeCount, ReflectionSlot, 1, Output)
796       Вызывает AddShaderValidationType(BindingTypeCount, ParsedParam, Output)
797       Выходит из ближайшего цикла или switch — break;
799     Ветка VK_DESCRIPTOR_TYPE_SAMPLED_IMAGE
800     Ветка VK_DESCRIPTOR_TYPE_UNIFORM_TEXEL_BUFFER
801       Вызывает HandleReflectedShaderResource(ResourceName, BindingTypeCount, ReflectionSlot, 1, Output)
802       Вызывает AddShaderValidationType(BindingTypeCount, ParsedParam, Output)
803       Выходит из ближайшего цикла или switch — break;
805     Ветка VK_DESCRIPTOR_TYPE_SAMPLER
808       Объявляет — FVulkanShaderHeader::EGlobalSamplerType GlobalSamplerType = GetGlobalSamplerType(ResourceName);
809       Если (GlobalSamplerType == FVulkanShaderHeader::EGlobalSamplerType::Invalid)
811         Вызывает HandleReflectedShaderSampler(ResourceName, ReflectionSlot, Output)
813       Иначе
815         Объявляет — FVulkanShaderHeader::FGlobalSamplerInfo& GlobalSamplerInfo = SerializedOutput.Header.GlobalSamplerInfos.AddZeroed_GetRef();
816         Записывает в GlobalSamplerInfo.BindingIndex значение BindingSlot
817         Записывает в GlobalSamplerInfo.Type значение GlobalSamplerType
820       Выходит из ближайшего цикла или switch — break;
822     Ветка VK_DESCRIPTOR_TYPE_ACCELERATION_STRUCTURE_KHR
823       Вызывает HandleReflectedShaderResource(ResourceName, BindingTypeCount, ReflectionSlot, 1, Output)
824       Вызывает AddShaderValidationType(BindingTypeCount, ParsedParam, Output)
825       Выходит из ближайшего цикла или switch — break;
827     Ветка VK_DESCRIPTOR_TYPE_INPUT_ATTACHMENT
829       Обновляет SerializedOutput.Header.InputAttachmentsMask операцией |= с (1u << Binding->input_attachment_index)
830       Объявляет — FVulkanShaderHeader::FInputAttachmentInfo& InputAttachmentInfo = SerializedOutput.Header.InputAttachmentInfos.AddZeroed_GetRef();
831       Записывает в InputAttachmentInfo.BindingIndex значение BindingSlot
832       Записывает в InputAttachmentInfo.Type значение (FVulkanShaderHeader::EAttachmentType)Binding->input_attachment_index
834       Выходит из ближайшего цикла или switch — break;
836     Ветка VK_DESCRIPTOR_TYPE_UNIFORM_BUFFER
838       Если (bIsPackedUniformBuffer)
841         Если (InternalState.UseRootParametersStructure())
843           Вызывает check(ReflectionSlot == FShaderParametersMetadata::kRootCBufferBindingIndex)
844           Вызывает HandleReflectedUniformBuffer(InternalState.Input, ResourceName, ReflectionSlot, Output)
848         Цикл — for (uint32 MemberIndex = 0; MemberIndex < Binding->block.member_count; ++MemberIndex)
850           Объявляет — const SpvReflectBlockVariable& Member = Binding->block.members[MemberIndex];
852           Объявляет — const FString MemberName(Member.name);
853           Объявляет — FStringView AdjustedMemberName(MemberName);
855           Объявляет — const EShaderParameterType BindlessParameterType = FShaderParameterParser::ParseAndRemoveBindlessParameterPrefix(AdjustedMemberName);
858           Если (!InternalState.UseRootParametersStructure() || BindlessParameterType != EShaderParameterType::LooseData)
860             Вызывает check(BindingTypeCount == 0)
861             Вызывает HandleReflectedGlobalConstantBufferMember( InternalState.Input, *InternalState.ParameterParser, MemberName, BindingTypeCount, Member.absolute_offset, Member.size, Output )
872           Записывает в SerializedOutput.Header.PackedGlobalsSize значение FMath::Max<uint32>((Member.absolute_offset + Member.size), SerializedOutput.Header.PackedGlobalsSize)
873           Записывает в SerializedOutput.Header.PackedGlobalsSize значение Align(SerializedOutput.Header.PackedGlobalsSize, 16u)
876       Иначе
878         Вызывает check(BindingTypeCount == ReflectionSlot)
879         Вызывает check(!UsedUniformBufferSlots[ReflectionSlot])
880         Вызывает HandleReflectedUniformBuffer(InternalState.Input, ResourceName, ReflectionSlot, Output)
881         Вызывает AddShaderValidationUBSize(BindingTypeCount, Binding->block.padded_size, Output)
883         Объявляет — const EUniformBufferMemberReflectionReason Reason = ShouldReflectUniformBufferMembers(InternalState.Input, ResourceName);
884         Если (Reason != EUniformBufferMemberReflectionReason::None)
887           Цикл — for (uint32 MemberIndex = 0; MemberIndex < Binding->block.member_count; ++MemberIndex)
889             Объявляет — const SpvReflectBlockVariable& Member = Binding->block.members[MemberIndex];
891             Если ((Member.flags & SPV_REFLECT_VARIABLE_FLAGS_UNUSED) != 0)
893               Переходит к следующей итерации — continue;
896             Объявляет — const FString MemberName(Member.name);
897             Вызывает HandleReflectedUniformBufferConstantBufferMember( InternalState.Input, Reason, ResourceName, ReflectionSlot, MemberName, Member.absolute_offset, Member.size, Output )
911       Вызывает check(!UsedUniformBufferSlots[ReflectionSlot])
912       Записывает в UsedUniformBufferSlots[ReflectionSlot] значение true
914       Объявляет — FVulkanShaderHeader::FUniformBufferInfo& UniformBufferInfo = SerializedOutput.Header.UniformBufferInfos.AddZeroed_GetRef();
915       Записывает в UniformBufferInfo.LayoutHash значение GetUBLayoutHash(InternalState.Input, ResourceName)
916       Вызывает check(SerializedOutput.Header.Bindings.Num() == SerializedOutput.Header.UniformBufferInfos.Num())
918       Выходит из ближайшего цикла или switch — break;
920     Ветка default
921       Вызывает check(false)
922       Выходит из ближайшего цикла или switch — break;
923   Операция — ;
925   Операция — BindingTypeCount++
928 Возвращает BindingTypeCount
```

<a id="sym-991403"></a>

## SpirvShaderCompiler::Patch64bitSamplers

Source/Developer/VulkanShaderFormat/Private/SpirVShaderCompiler.inl, строка 1041 · function

```
void SpirvShaderCompiler::Patch64bitSamplers(FSpirv & Spirv)
```

AST · строки 1041–1165

```
1043 Объявляет — uint32_t ULongSampledTypeId = 0;
1044 Объявляет — uint32_t LongSampledTypeId = 0;
1046 Объявляет — TArray<uint32_t, TInlineAllocator<2>> ImageTypeIDs;
1047 Объявляет — TArray<uint32_t, TInlineAllocator<2>> LoadedIDs;
1051 Цикл — for (FSpirvIterator Iter = Spirv.begin(); Iter != Spirv.end(); ++Iter)
1053   Выбор ветви — switch (Iter.Opcode())
1056     Ветка SpvOpTypeInt
1063       Объявляет — const uint32_t IntWidth = Iter.Operand(2);
1064       Если (IntWidth == 64)
1066         Объявляет — const uint32_t IntSignedness = Iter.Operand(3);
1067         Если (IntSignedness == 1)
1069           Вызывает check(LongSampledTypeId == 0)
1070           Записывает в LongSampledTypeId значение Iter.Operand(1)
1072         Иначе
1074           Вызывает check(ULongSampledTypeId == 0)
1075           Записывает в ULongSampledTypeId значение Iter.Operand(1)
1079       Выходит из ближайшего цикла или switch — break;
1081     Ветка SpvOpTypeImage
1093       Если ((Iter.Operand(7) == 1) && (Iter.Operand(6) == 0) && (Iter.Operand(5) == 0))
1096         Объявляет — const uint32_t SampledTypeId = Iter.Operand(2);
1097         Объявляет — const uint32_t WithoutSampler = 2;
1098         Если (SampledTypeId == LongSampledTypeId)
1100           Объявляет — uint32* CurrentOpPtr = *Iter;
1101           Записывает в CurrentOpPtr[7] значение WithoutSampler
1102           Записывает в CurrentOpPtr[8] значение (uint32_t)SpvImageFormatR64i
1103           Вызывает ImageTypeIDs.Add(Iter.Operand(1))
1105         Иначе
1105           Если (SampledTypeId == ULongSampledTypeId)
1107             Объявляет — uint32* CurrentOpPtr = *Iter;
1108             Записывает в CurrentOpPtr[7] значение WithoutSampler
1109             Записывает в CurrentOpPtr[8] значение (uint32_t)SpvImageFormatR64ui
1110             Вызывает ImageTypeIDs.Add(Iter.Operand(1))
1114       Выходит из ближайшего цикла или switch — break;
1116     Ветка SpvOpLoad
1124       Если (ImageTypeIDs.Find(Iter.Operand(1)) != INDEX_NONE)
1126         Вызывает LoadedIDs.Add(Iter.Operand(2))
1129       Выходит из ближайшего цикла или switch — break;
1131     Ветка SpvOpImageFetch
1141       Если (LoadedIDs.Find(Iter.Operand(3)) != INDEX_NONE)
1143         Объявляет — const uint32_t OldWordCount = Iter.WordCount();
1144         Объявляет — const uint32_t NewWordCount = 5;
1145         Вызывает check(OldWordCount >= NewWordCount)
1146         Объявляет — const uint32_t EncodedOpImageRead = (NewWordCount << 16) | ((uint32_t)SpvOpImageRead & 0xFFFF);
1147         Объявляет — uint32* CurrentOpPtr = *Iter;
1148         Записывает в (*CurrentOpPtr) значение EncodedOpImageRead
1151         Объявляет — const uint32_t NopWordCount = 1;
1152         Объявляет — const uint32_t EncodedOpNop = (NopWordCount << 16) | ((uint32_t)SpvOpNop & 0xFFFF);
1153         Цикл — for (uint32_t ImageOperandIndex = NewWordCount; ImageOperandIndex < OldWordCount; ++ImageOperandIndex)
1155           Записывает в CurrentOpPtr[ImageOperandIndex] значение EncodedOpNop
1159       Выходит из ближайшего цикла или switch — break;
1161     Ветка default
1162       Выходит из ближайшего цикла или switch — break;
```

<a id="sym-991404"></a>

## SpirvShaderCompiler::SpirvCreateDXCCompileBatchFiles

Source/Developer/VulkanShaderFormat/Private/SpirVShaderCompiler.inl, строка 1167 · function

```
void SpirvShaderCompiler::SpirvCreateDXCCompileBatchFiles(const CrossCompiler::FShaderConductorContext & CompilerContext,const FSpirvShaderCompilerInternalState & InternalState,const CrossCompiler::FShaderConductorOptions & Options)
```

AST · строки 1167–1220

```
1172 Объявляет — const FString USFFilename = InternalState.Input.GetSourceFilename();
1173 Объявляет — const FString SPVFilename = FPaths::GetBaseFilename(USFFilename) + TEXT(".DXC.spv");
1174 Объявляет — const FString GLSLFilename = FPaths::GetBaseFilename(USFFilename) + TEXT(".SPV.glsl");
1176 Объявляет — FString DxcPath = FPaths::ConvertRelativePathToFull(FPaths::EngineDir());
1178 Записывает в DxcPath значение FPaths::Combine(DxcPath, TEXT("Binaries/ThirdParty/ShaderConductor/Win64"))
1179 Вызывает FPaths::MakePlatformFilename(DxcPath)
1181 Объявляет — FString DxcFilename = FPaths::Combine(DxcPath, TEXT("dxc.exe"));
1182 Вызывает FPaths::MakePlatformFilename(DxcFilename)
1186 Объявляет — const FString DxcArguments = CompilerContext.GenerateDxcArguments(Options);
1188 Объявляет — FString BatchFileContents = FString::Printf( TEXT( "@ECHO OFF\n" "SET DXC=\"%s\"\n" "SET SPIRVCROSS=\"spirv-cross.exe\"\n" "IF NOT EXIST %%DXC%% (\n" "\tECHO Couldn't find dxc.exe under \"%s\"\n" "\tGOTO :END\n" ")\n" "ECHO Compiling with DXC...\n" "%%DXC%% %s -Fo %s %s\n" "WHERE %%SPIRVCROSS%%\n" "IF %%ERRORLEVEL%% NEQ 0 (\n" "\tECHO spirv-cross.exe not found in Path environment variable, please build it from source https://github.com/KhronosGroup/SPIRV-Cross\n" "\tGOTO :END\n" ")\n" "ECHO Translating SPIRV back to glsl...\n" "%%SPIRVCROSS%% --vulkan-semantics --output %s %s\n" ":END\n" "PAUSE\n" ), *DxcFilename, *DxcPath, *DxcArguments, *SPVFilename, *USFFilename, *GLSLFilename, *SPVFilename );
1218 Вызывает FFileHelper::SaveStringToFile(BatchFileContents, *(InternalState.Input.DumpDebugInfoPath / TEXT("CompileDXC.bat")))
```

<a id="sym-991405"></a>

## SpirvShaderCompiler::ParseEntrypointDecl

Source/Developer/VulkanShaderFormat/Private/SpirVShaderCompiler.inl, строка 1224 · function

```
FString SpirvShaderCompiler::ParseEntrypointDecl(FShaderSource::FViewType PreprocessedShader,FStringView Entrypoint)
```

AST · строки 1224–1311

```
1226 Объявляет — FShaderSource::FStringType EntrypointConverted(Entrypoint);
1227 Объявляет — auto SkipWhitespace = [&](int32& Index) { while (FChar::IsWhitespace(PreprocessedShader[Index])) { ++Index; } };
1235 Объявляет — auto EraseDebugLines = [](FString& EntryPointDecl) { int32 HashIndex; while (EntryPointDecl.FindChar(TEXT('#'), HashIndex)) { while ((HashIndex < EntryPointDecl.Len()) && (!FChar::IsLinebreak(EntryPointDecl[HashIndex]))) { EntryPointDecl[HashIndex] = TEXT(' '); ++HashIndex; } } };
1248 Объявляет — FString EntryPointDecl;
1251 Объявляет — int32 EntrypointIndex = PreprocessedShader.Find(EntrypointConverted);
1252 Вызывает check(EntrypointIndex != INDEX_NONE)
1253 Цикл с условием — while (EntrypointIndex != INDEX_NONE)
1256   Если ((EntrypointIndex == 0) || !FChar::IsWhitespace(PreprocessedShader[EntrypointIndex - 1]))
1258     Записывает в EntrypointIndex значение PreprocessedShader.Find(EntrypointConverted, EntrypointIndex + 1)
1259     Переходит к следующей итерации — continue;
1265   Объявляет — int32 ParamsStart = EntrypointIndex + Entrypoint.Len();
1266   Вызывает SkipWhitespace(ParamsStart)
1267   Если (PreprocessedShader[ParamsStart] != '(')
1269     Записывает в EntrypointIndex значение PreprocessedShader.Find(EntrypointConverted, ParamsStart)
1270     Переходит к следующей итерации — continue;
1273   Объявляет — int32 ParamsEnd = PreprocessedShader.Find(ANSITEXTVIEW(")"), ParamsStart + 1);
1274   Вызывает check(ParamsEnd != INDEX_NONE)
1275   Если (ParamsEnd == INDEX_NONE)
1278     Записывает в EntrypointIndex значение PreprocessedShader.Find(EntrypointConverted, ParamsStart)
1279     Переходит к следующей итерации — continue;
1284   Объявляет — int32 DeclEnd = ParamsEnd + 1;
1285   Цикл с условием — while (PreprocessedShader[DeclEnd] != '{' && (PreprocessedShader[DeclEnd] != ';'))
1287     Операция — ++DeclEnd
1289   Если (PreprocessedShader[DeclEnd] != '{')
1291     Записывает в EntrypointIndex значение PreprocessedShader.Find(EntrypointConverted, DeclEnd)
1292     Переходит к следующей итерации — continue;
1297   Объявляет — int32 DeclBegin = EntrypointIndex - 1;
1298   Цикл с условием — while ( (DeclBegin > 0) && (PreprocessedShader[DeclBegin] != ';') && (PreprocessedShader[DeclBegin] != '}'))
1300     Операция — --DeclBegin
1302   Операция — ++DeclBegin
1304   Записывает в EntryPointDecl значение FString::ConstructFromPtrSize(&PreprocessedShader[DeclBegin], DeclEnd - DeclBegin)
1305   Вызывает EraseDebugLines(EntryPointDecl)
1306   Вызывает EntryPointDecl.TrimStartAndEndInline()
1307   Выходит из ближайшего цикла или switch — break;
1310 Возвращает EntryPointDecl
```

<a id="sym-991406"></a>

## SpirvShaderCompiler::ParseEntrypointDecl::__anoncacf12fb0502

Source/Developer/VulkanShaderFormat/Private/SpirVShaderCompiler.inl, строка 1228 · function

```
SpirvShaderCompiler::ParseEntrypointDecl::__anoncacf12fb0502(int32& Index)
```

Лямбда AST · строки 1228–1233

```
1227 Захват лямбды — [&]
1229 Цикл с условием — while (FChar::IsWhitespace(PreprocessedShader[Index]))
1231   Операция — ++Index
```

<a id="sym-991407"></a>

## SpirvShaderCompiler::ParseEntrypointDecl::__anoncacf12fb0602

Source/Developer/VulkanShaderFormat/Private/SpirVShaderCompiler.inl, строка 1236 · function

```
SpirvShaderCompiler::ParseEntrypointDecl::__anoncacf12fb0602(FString& EntryPointDecl)
```

Лямбда AST · строки 1236–1246

```
1235 Захват лямбды — []
1237 Объявляет — int32 HashIndex;
1238 Цикл с условием — while (EntryPointDecl.FindChar(TEXT('#'), HashIndex))
1240   Цикл с условием — while ((HashIndex < EntryPointDecl.Len()) && (!FChar::IsLinebreak(EntryPointDecl[HashIndex])))
1242     Записывает в EntryPointDecl[HashIndex] значение TEXT(' ')
1243     Операция — ++HashIndex
```

<a id="sym-991408"></a>

## SpirvShaderCompiler::ParseWaveSize

Source/Developer/VulkanShaderFormat/Private/SpirVShaderCompiler.inl, строка 1313 · function

```
uint8 SpirvShaderCompiler::ParseWaveSize(const FSpirvShaderCompilerInternalState & InternalState,FShaderSource::FViewType PreprocessedShader)
```

AST · строки 1313–1363

```
1318 Объявляет — uint8 WaveSize = 0;
1319 Если (!InternalState.IsRayTracingShader())
1321   Объявляет — const FString EntrypointDecl = ParseEntrypointDecl(PreprocessedShader, InternalState.GetEntryPointName());
1323   Объявляет — const FString WaveSizeMacro(TEXT("VULKAN_WAVESIZE("));
1324   Объявляет — int32 WaveSizeIndex = EntrypointDecl.Find(*WaveSizeMacro, ESearchCase::CaseSensitive);
1325   Цикл с условием — while (WaveSizeIndex != INDEX_NONE)
1327     Объявляет — const int32 StartNumber = WaveSizeIndex + WaveSizeMacro.Len();
1328     Объявляет — const int32 EndNumber = EntrypointDecl.Find(TEXT(")"), ESearchCase::CaseSensitive, ESearchDir::FromStart, StartNumber);
1329     Вызывает check(EndNumber != INDEX_NONE)
1331     Объявляет — FString WaveSizeValue = FString::ConstructFromPtrSize(&EntrypointDecl[StartNumber], EndNumber - StartNumber);
1332     Вызывает WaveSizeValue.RemoveSpacesInline()
1333     Если (WaveSizeValue != TEXT("N"))
1335       Объявляет — float FloatResult = 0.0;
1336       Если (FMath::Eval(WaveSizeValue, FloatResult))
1338         Вызывает checkf((FloatResult >= 0.0f) && (FloatResult < (float)MAX_uint8), TEXT("Specified wave size is too large for 8bit uint!"))
1339         Записывает в WaveSize значение static_cast<uint8>(FloatResult)
1342       Иначе
1344         Вызывает check(WaveSizeValue.IsNumeric())
1345         Объявляет — const int32 ConvertedWaveSize = FCString::Atoi(*WaveSizeValue);
1346         Вызывает checkf((ConvertedWaveSize > 0) && (ConvertedWaveSize < MAX_uint8), TEXT("Specified wave size is too large for 8bit uint!"))
1347         Записывает в WaveSize значение (uint8)ConvertedWaveSize
1349       Выходит из ближайшего цикла или switch — break;
1352     Записывает в WaveSizeIndex значение EntrypointDecl.Find(*WaveSizeMacro, ESearchCase::CaseSensitive, ESearchDir::FromStart, EndNumber)
1357 Если ((WaveSize == 0) && InternalState.Input.Environment.CompilerFlags.Contains(CFLAG_Wave32))
1359   Записывает в WaveSize значение 32
1362 Возвращает WaveSize
```

<a id="sym-991409"></a>

## SpirvShaderCompiler::CompileWithShaderConductor

Source/Developer/VulkanShaderFormat/Private/SpirVShaderCompiler.inl, строка 1365 · function

```
bool SpirvShaderCompiler::CompileWithShaderConductor(const FSpirvShaderCompilerInternalState & InternalState,FShaderSource::FViewType PreprocessedShader,SpirvShaderCompilerSerializedOutput & SerializedOutput,FShaderCompilerOutput & Output)
```

AST · строки 1365–1449

```
1372 Объявляет — const FShaderCompilerInput& Input = InternalState.Input;
1374 Объявляет — CrossCompiler::FShaderConductorContext CompilerContext;
1377 Объявляет — FShaderCompilerDefinitions AdditionalDefines;
1379 Объявляет — TArray<FString> ExtraDxcArgs;
1380 Если (InternalState.IsSM6())
1382   Вызывает ExtraDxcArgs.Add(TEXT("-fvk-allow-rwstructuredbuffer-arrays"))
1387 Вызывает ExtraDxcArgs.Add(TEXT("-fspv-use-legacy-buffer-matrix-order"))
1390 Вызывает CompilerContext.LoadSource(PreprocessedShader, Input.VirtualSourceFilePath, InternalState.GetEntryPointName(), InternalState.GetShaderFrequency(), &AdditionalDefines, &ExtraDxcArgs)
1393 Объявляет — CrossCompiler::FShaderConductorOptions Options(Input.Environment.CompilerFlags);
1394 Записывает в Options.TargetEnvironment значение InternalState.GetMinimumTargetEnvironment()
1397 Записывает в Options.bDisableScalarBlockLayout значение !(InternalState.IsRayTracingShader() || InternalState.IsSM6())
1399 Если (InternalState.IsRayTracingShader() || InternalState.IsSM6())
1402   Записывает в Options.ShaderModel.Major значение 6
1403   Записывает в Options.ShaderModel.Minor значение 6
1406 Если (Input.Environment.CompilerFlags.Contains(CFLAG_AllowRealTypes))
1408   Записывает в Options.bEnable16bitTypes значение true
1411 Если (InternalState.bDebugDump)
1413   Вызывает SpirvCreateDXCCompileBatchFiles(CompilerContext, InternalState, Options)
1417 Записывает в SerializedOutput.Header.WaveSize значение ParseWaveSize(InternalState, PreprocessedShader)
1420 Если (!CompilerContext.CompileHlslToSpirv(Options, SerializedOutput.Spirv.Data))
1422   Вызывает CompilerContext.FlushErrors(Output.Errors)
1423   Возвращает false
1428 Вызывает Patch64bitSamplers(SerializedOutput.Spirv)
1431 Записывает в Output.bSucceeded значение BuildShaderOutputFromSpirv(CompilerContext, InternalState, SerializedOutput, Output)
1434 Вызывает CompilerContext.FlushErrors(Output.Errors)
1437 Если (Input.Environment.CompilerFlags.Contains(CFLAG_OutputAnalysisArtifacts) && Output.bSucceeded)
1439   Объявляет — const TArray<uint32>& SpirvData = SerializedOutput.Spirv.Data;
1440   Объявляет — FGenericShaderStat ShaderReflection;
1441   Если (CrossCompiler::FShaderConductorContext::Disassemble(CrossCompiler::EShaderConductorIR::Spirv, SpirvData.GetData(), SpirvData.Num() * SpirvData.GetTypeSize(), ShaderReflection))
1443     Записывает в ShaderReflection.StatName значение FName(FString::Printf(TEXT("%s (%s)"), *ShaderReflection.StatName.ToString(), *InternalState.Input.EntryPointName))
1444     Вызывает Output.ShaderStatistics.Add(MoveTemp(ShaderReflection))
1448 Возвращает true
```

<a id="sym-991410"></a>

## SpirvShaderCompiler::ModifyCompilerInput

Source/Developer/VulkanShaderFormat/Private/SpirVShaderCompiler.inl, строка 1454 · function

```
void SpirvShaderCompiler::ModifyCompilerInput(FSpirvShaderCompilerInternalState & InternalState,FShaderCompilerInput & Input)
```

AST · строки 1454–1533

```
1456 Вызывает Input.Environment.SetDefine(TEXT("COMPILER_HLSLCC"), 1)
1457 Вызывает Input.Environment.SetDefine(TEXT("COMPILER_VULKAN"), 1)
1458 Если (InternalState.IsMobileES31())
1460   Вызывает Input.Environment.SetDefine(TEXT("ES3_1_PROFILE"), 1)
1461   Вызывает Input.Environment.SetDefine(TEXT("VULKAN_PROFILE"), 1)
1462   Вызывает Input.Environment.SetDefine(TEXT("PLATFORM_SUPPORTS_RELAXED_PRECISION"), 1)
1464 Иначе
1464   Если (InternalState.IsSM6())
1466     Вызывает Input.Environment.SetDefine(TEXT("VULKAN_PROFILE_SM6"), 1)
1467     Вызывает Input.Environment.SetDefine(TEXT("PLATFORM_SUPPORTS_CALLABLE_SHADERS"), 1)
1468     Вызывает Input.Environment.SetDefine(TEXT("PLATFORM_SUPPORTS_CONSTANTBUFFER_OBJECT"), true)
1470   Иначе
1470     Если (InternalState.IsSM5())
1472       Вызывает Input.Environment.SetDefine(TEXT("VULKAN_PROFILE_SM5"), 1)
1475       Если (InternalState.IsAndroid())
1477         Вызывает Input.Environment.SetDefine(TEXT("PLATFORM_SUPPORTS_RELAXED_PRECISION"), 1)
1480 Вызывает Input.Environment.SetDefine(TEXT("row_major"), TEXT(""))
1482 Вызывает Input.Environment.SetDefine(TEXT("COMPILER_SUPPORTS_ATTRIBUTES"), (uint32)1)
1483 Вызывает Input.Environment.SetDefine(TEXT("COMPILER_SUPPORTS_DUAL_SOURCE_BLENDING_SLOT_DECORATION"), (uint32)1)
1484 Вызывает Input.Environment.SetDefine(TEXT("PLATFORM_SUPPORTS_ROV"), 0)
1486 Если (Input.Environment.FullPrecisionInPS || (Input.SharedEnvironment.IsValid() && Input.SharedEnvironment->FullPrecisionInPS))
1488   Вызывает Input.Environment.SetDefine(TEXT("FORCE_FLOATS"), (uint32)1)
1491 Если (Input.Environment.CompilerFlags.Contains(CFLAG_InlineRayTracing))
1493   Вызывает Input.Environment.SetDefine(TEXT("PLATFORM_SUPPORTS_INLINE_RAY_TRACING"), 1)
1496   Вызывает Input.Environment.SetDefine(TEXT("VULKAN_SUPPORTS_RAY_TRACING_POSITION_FETCH"), InternalState.IsAndroid() ? 0 : 1)
1499 Если (Input.Environment.CompilerFlags.Contains(CFLAG_AllowRealTypes))
1501   Вызывает Input.Environment.SetDefine(TEXT("PLATFORM_SUPPORTS_REAL_TYPES"), 1)
1506 Вызывает Input.Environment.SetDefine(TEXT("PLATFORM_SUPPORTS_SM6_0_WAVE_OPERATIONS"), 1)
1507 Вызывает Input.Environment.SetDefine(TEXT("VULKAN_SUPPORTS_SUBGROUP_SIZE_CONTROL"), 1)
1510 Вызывает Input.Environment.SetDefine(TEXT("BINDLESS_SRV_ARRAY_PREFIX"), FShaderParameterParser::kBindlessSRVArrayPrefix)
1511 Вызывает Input.Environment.SetDefine(TEXT("BINDLESS_UAV_ARRAY_PREFIX"), FShaderParameterParser::kBindlessUAVArrayPrefix)
1512 Вызывает Input.Environment.SetDefine(TEXT("BINDLESS_CBV_ARRAY_PREFIX"), FShaderParameterParser::kBindlessCBVArrayPrefix)
1513 Вызывает Input.Environment.SetDefine(TEXT("BINDLESS_SAMPLER_ARRAY_PREFIX"), FShaderParameterParser::kBindlessSamplerArrayPrefix)
1515 Если (InternalState.IsAndroid())
1518   Вызывает Input.Environment.SetDefine(TEXT("EMULATE_VKDEVICEADRESS"), 1)
1521 Если (Input.IsRayTracingShader())
1524   Вызывает Input.RequiredSymbols.Add(TEXT("HitGroupSystemRootConstants"))
1527   Вызывает Input.RequiredSymbols.Add(TEXT("VulkanPushConstants"))
1531   Вызывает Input.Environment.CompilerFlags.Add(CFLAG_RemoveDeadCode)
```

<a id="sym-991411"></a>

## SpirvShaderCompiler::UpdateBindlessUBs

Source/Developer/VulkanShaderFormat/Private/SpirVShaderCompiler.inl, строка 1535 · function

```
void SpirvShaderCompiler::UpdateBindlessUBs(const FSpirvShaderCompilerInternalState & InternalState,SpirvShaderCompilerSerializedOutput & SerializedOutput,FShaderCompilerOutput & Output)
```

AST · строки 1535–1553

```
1537 Вызывает checkf(SerializedOutput.Header.Bindings.Num() == 0, TEXT("Shaders using bindless UBs should have no other bindings."))
1538 Цикл — for (int32 CBIndex = 0; CBIndex < InternalState.AllBindlessUBs.Num(); CBIndex++)
1540   Объявляет — const FString& CBName = InternalState.AllBindlessUBs[CBIndex];
1543   Если (SerializedOutput.UsedBindlessUB.Contains(CBName))
1545     Объявляет — FVulkanShaderHeader::FUniformBufferInfo& Info = SerializedOutput.Header.UniformBufferInfos.AddZeroed_GetRef();
1546     Записывает в Info.LayoutHash значение SpirvShaderCompiler::GetUBLayoutHash(InternalState.Input, CBName)
1547     Записывает в Info.BindlessCBIndex значение CBIndex
1549     Объявляет — const int32 UBIndex = SerializedOutput.Header.UniformBufferInfos.Num() - 1;
1550     Вызывает Output.ParameterMap.AddParameterAllocation(CBName, UBIndex, 0, 1, EShaderParameterType::UniformBuffer)
```

<a id="sym-991412"></a>

## SpirvShaderCompiler::ConvertUBToBindless

Source/Developer/VulkanShaderFormat/Private/SpirVShaderCompiler.inl, строка 1562 · function

```
TArray<FString> SpirvShaderCompiler::ConvertUBToBindless(FString & PreprocessedShaderSource,EBindlessUniformBufferType BindlessUniformBufferType=EBindlessUniformBufferType::ShaderRecord,TArrayView<FString> UBNames={})
```

AST · строки 1562–1778

```
1568 Объявляет — auto GenerateNewDecl = [BindlessUniformBufferType](const int32 CBIndex, const FString& Members, const FString& CBName) { const FString PrefixedCBName = FString::Printf(TEXT("%s%d_%s"), *SpirvShaderCompiler::kBindlessCBPrefix, CBIndex, *CBName); const FString BindlessCBType = PrefixedCBName + TEXT("_Type"); const FString BindlessCBHeapName = PrefixedCBName + SpirvShaderCompiler::kBindlessHeapSuffix; const FString PaddingName = FString::Printf(TEXT("%s_Padding"), *CBName); const TCHAR* BindlessIndexName = (BindlessUniformBufferType == EBindlessUniformBufferType::ShaderRecord) ? TEXT("VulkanHitGroupSystemParameters.BindlessUniformBuffers") : TEXT("VulkanPushConstants.StaticUniformBufferBindings"); FString CBDecl; CBDecl.Reserve(Members.Len() * 3); // start somewhere approx less bad // Declare the struct CBDecl += TEXT("struct ") + BindlessCBType + TEXT(" \n{\n") + Members + TEXT("\n};\n"); // Declare the safetype and bindless array for this cb CBDecl += FString::Printf(TEXT("ConstantBuffer<%s> %s[];\n"), *BindlessCBType, *BindlessCBHeapName); // Now bring in the CB CBDecl += FString::Printf(TEXT("static const %s %s = %s[%s[%d]];\n"), *BindlessCBType, *PrefixedCBName, *BindlessCBHeapName, BindlessIndexName, CBIndex); // Now create a global scope var for each value (as the cbuffer would provide) to patch in seemlessly with the rest of the code uint32 MemberOffset = 0; const TCHAR* MemberSearchPtr = *Members; const uint32 LastMemberSemicolonIndex = Members.Find(TEXT(";"), ESearchCase::CaseSensitive, ESearchDir::FromEnd, -1); check(LastMemberSemicolonIndex != INDEX_NONE); const TCHAR* LastMemberSemicolon = &Members[LastMemberSemicolonIndex]; do { const TCHAR* MemberTypeStartPtr = nullptr; const TCHAR* MemberTypeEndPtr = nullptr; ParseHLSLTypeName(MemberSearchPtr, MemberTypeStartPtr, MemberTypeEndPtr); const FString MemberTypeName = FString::ConstructFromPtrSize(MemberTypeStartPtr, MemberTypeEndPtr - MemberTypeStartPtr); FString MemberName; MemberSearchPtr = ParseHLSLSymbolName(MemberTypeEndPtr, MemberName); check(MemberName.Len() > 0); if (MemberName.StartsWith(PaddingName)) { while (*MemberSearchPtr && *MemberSearchPtr != ';') { MemberSearchPtr++; } } else { // Skip over trailing tokens and pick up arrays FString ArrayDecl; while (*MemberSearchPtr && *MemberSearchPtr != ';') { if (*MemberSearchPtr == '[') { ArrayDecl.AppendChar(*MemberSearchPtr); MemberSearchPtr++; while (*MemberSearchPtr && *MemberSearchPtr != ']') { ArrayDecl.AppendChar(*MemberSearchPtr); MemberSearchPtr++; } ArrayDecl.AppendChar(*MemberSearchPtr); } MemberSearchPtr++; } CBDecl += FString::Printf(TEXT("static const %s %s%s = %s.%s;\n"), *MemberTypeName, *MemberName, *ArrayDecl, *PrefixedCBName, *MemberName); } MemberSearchPtr++; } while (MemberSearchPtr < LastMemberSemicolon); return CBDecl; };
1651 Объявляет — TArray<FString> BindlessUBs;
1652 Если (!UBNames.IsEmpty())
1654   Вызывает BindlessUBs.SetNum(UBNames.Num())
1659 Объявляет — const FString UniformBufferDeclIdentifier = TEXT("ConstantBuffer");
1661 Объявляет — int32 SearchIndex = PreprocessedShaderSource.Find(UniformBufferDeclIdentifier, ESearchCase::CaseSensitive, ESearchDir::FromStart, -1);
1662 Цикл с условием — while (SearchIndex != INDEX_NONE)
1664   Объявляет — const TCHAR* TemplateBeginPtr = FCString::Strstr(&PreprocessedShaderSource[SearchIndex + UniformBufferDeclIdentifier.Len()], TEXT("<"));
1665   Объявляет — const TCHAR* TemplateEndPtr = FCString::Strstr(TemplateBeginPtr + 1, TEXT(">"));
1667   Объявляет — FString TemplateName;
1668   Объявляет — const TCHAR* TemplateNameEndPtr = ParseHLSLSymbolName(TemplateBeginPtr + 1, TemplateName);
1669   Вызывает check(TemplateName.Len() > 0)
1671   Объявляет — FString CBName;
1672   Объявляет — const TCHAR* CBNameEndPtr = ParseHLSLSymbolName(TemplateEndPtr + 1, CBName);
1673   Вызывает check(CBName.Len() > 0)
1676   Объявляет — int32 CBIndex = INDEX_NONE;
1679   Если (CBName != TEXT("VulkanHitGroupSystemParameters"))
1681     Если (UBNames.IsEmpty())
1683       Записывает в CBIndex значение BindlessUBs.Add(CBName)
1684       Вызывает check(CBIndex < 16)
1686     Иначе
1688       Записывает в CBIndex значение UBNames.Find(*CBName)
1689       Если (CBIndex != INDEX_NONE)
1691         Записывает в BindlessUBs[CBIndex] значение CBName
1696   Объявляет — const TCHAR* EndDeclPtr = FCString::Strstr(CBNameEndPtr, TEXT(";"));
1697   Объявляет — const int32 EndDeclIndex = EndDeclPtr - (*PreprocessedShaderSource);
1699   Объявляет — int32 NextStartIndex = EndDeclIndex;
1700   Если (CBIndex != INDEX_NONE)
1702     Объявляет — FString NewDecl;
1705     Объявляет — const FString BindlessCBHeapName = FString::Printf(TEXT("%s%d_%s%s"), *SpirvShaderCompiler::kBindlessCBPrefix, CBIndex, *CBName, *SpirvShaderCompiler::kBindlessHeapSuffix);
1707     Обновляет NewDecl операцией += с FString::Printf(TEXT("ConstantBuffer<%s> %s[]; "), *TemplateName, *BindlessCBHeapName)
1710     Объявляет — const TCHAR* BindlessIndexName = (BindlessUniformBufferType == EBindlessUniformBufferType::ShaderRecord) ? TEXT("VulkanHitGroupSystemParameters.BindlessUniformBuffers") : TEXT("VulkanPushConstants.StaticUniformBufferBindings");
1714     Обновляет NewDecl операцией += с FString::Printf(TEXT("static const %s %s = %s[%s[%d]];"), *TemplateName, *CBName, *BindlessCBHeapName, BindlessIndexName, CBIndex)
1717     Объявляет — const int32 OldDeclLen = EndDeclIndex - SearchIndex + 1;
1718     Вызывает PreprocessedShaderSource.RemoveAt(SearchIndex, OldDeclLen, EAllowShrinking::No)
1719     Вызывает PreprocessedShaderSource.InsertAt(SearchIndex, NewDecl)
1721     Записывает в NextStartIndex значение SearchIndex + NewDecl.Len()
1724   Записывает в SearchIndex значение PreprocessedShaderSource.Find(UniformBufferDeclIdentifier, ESearchCase::CaseSensitive, ESearchDir::FromStart, NextStartIndex)
1730 Объявляет — const FString UniformBufferDeclIdentifier = TEXT("cbuffer");
1732 Объявляет — int32 SearchIndex = PreprocessedShaderSource.Find(UniformBufferDeclIdentifier, ESearchCase::CaseSensitive, ESearchDir::FromStart, -1);
1733 Цикл с условием — while (SearchIndex != INDEX_NONE)
1735   Объявляет — FString StructName;
1736   Объявляет — const TCHAR* StructNameEndPtr = ParseHLSLSymbolName(&PreprocessedShaderSource[SearchIndex + UniformBufferDeclIdentifier.Len()], StructName);
1737   Вызывает check(StructName.Len() > 0)
1739   Объявляет — const TCHAR* OpeningBracePtr = FCString::Strstr(&PreprocessedShaderSource[SearchIndex + UniformBufferDeclIdentifier.Len()], TEXT("{"));
1740   Вызывает check(OpeningBracePtr)
1741   Объявляет — const TCHAR* ClosingBracePtr = FindMatchingClosingBrace(OpeningBracePtr + 1);
1742   Вызывает check(ClosingBracePtr)
1743   Объявляет — const int32 ClosingBraceIndex = ClosingBracePtr - (*PreprocessedShaderSource);
1745   Объявляет — int32 CBIndex;
1746   Если (UBNames.IsEmpty())
1748     Записывает в CBIndex значение BindlessUBs.Add(StructName)
1749     Вызывает check(CBIndex < 16)
1751   Иначе
1753     Записывает в CBIndex значение UBNames.Find(*StructName)
1754     Если (CBIndex != INDEX_NONE)
1756       Записывает в BindlessUBs[CBIndex] значение StructName
1760   Объявляет — int32 NextStartIndex = ClosingBraceIndex;
1761   Если (CBIndex != INDEX_NONE)
1763     Объявляет — const FString Members = FString::ConstructFromPtrSize(OpeningBracePtr + 1, ClosingBracePtr - OpeningBracePtr - 1);
1764     Объявляет — const FString NewDecl = GenerateNewDecl(CBIndex, Members, StructName);
1766     Объявляет — const int32 OldDeclLen = ClosingBraceIndex - SearchIndex + 1;
1767     Вызывает PreprocessedShaderSource.RemoveAt(SearchIndex, OldDeclLen, EAllowShrinking::No)
1768     Вызывает PreprocessedShaderSource.InsertAt(SearchIndex, NewDecl)
1770     Записывает в NextStartIndex значение SearchIndex + NewDecl.Len()
1773   Записывает в SearchIndex значение PreprocessedShaderSource.Find(UniformBufferDeclIdentifier, ESearchCase::CaseSensitive, ESearchDir::FromStart, NextStartIndex)
1777 Возвращает BindlessUBs
```

<a id="sym-991413"></a>

## SpirvShaderCompiler::ConvertUBToBindless::__anoncacf12fb0702

Source/Developer/VulkanShaderFormat/Private/SpirVShaderCompiler.inl, строка 1569 · function

```
SpirvShaderCompiler::ConvertUBToBindless::__anoncacf12fb0702(const int32 CBIndex, const FString& Members, const FString& CBName)
```

Лямбда AST · строки 1569–1648

```
1568 Захват лямбды — [BindlessUniformBufferType]
1570 Объявляет — const FString PrefixedCBName = FString::Printf(TEXT("%s%d_%s"), *SpirvShaderCompiler::kBindlessCBPrefix, CBIndex, *CBName);
1571 Объявляет — const FString BindlessCBType = PrefixedCBName + TEXT("_Type");
1572 Объявляет — const FString BindlessCBHeapName = PrefixedCBName + SpirvShaderCompiler::kBindlessHeapSuffix;
1573 Объявляет — const FString PaddingName = FString::Printf(TEXT("%s_Padding"), *CBName);
1574 Объявляет — const TCHAR* BindlessIndexName = (BindlessUniformBufferType == EBindlessUniformBufferType::ShaderRecord) ? TEXT("VulkanHitGroupSystemParameters.BindlessUniformBuffers") : TEXT("VulkanPushConstants.StaticUniformBufferBindings");
1579 Объявляет — FString CBDecl;
1580 Вызывает CBDecl.Reserve(Members.Len() * 3)
1583 Обновляет CBDecl операцией += с TEXT("struct ") + BindlessCBType + TEXT(" \n{\n") + Members + TEXT("\n};\n")
1586 Обновляет CBDecl операцией += с FString::Printf(TEXT("ConstantBuffer<%s> %s[];\n"), *BindlessCBType, *BindlessCBHeapName)
1589 Обновляет CBDecl операцией += с FString::Printf(TEXT("static const %s %s = %s[%s[%d]];\n"), *BindlessCBType, *PrefixedCBName, *BindlessCBHeapName, BindlessIndexName, CBIndex)
1593 Объявляет — uint32 MemberOffset = 0;
1594 Объявляет — const TCHAR* MemberSearchPtr = *Members;
1595 Объявляет — const uint32 LastMemberSemicolonIndex = Members.Find(TEXT(";"), ESearchCase::CaseSensitive, ESearchDir::FromEnd, -1);
1596 Вызывает check(LastMemberSemicolonIndex != INDEX_NONE)
1597 Объявляет — const TCHAR* LastMemberSemicolon = &Members[LastMemberSemicolonIndex];
1599 Тело цикла — do
1601   Объявляет — const TCHAR* MemberTypeStartPtr = nullptr;
1602   Объявляет — const TCHAR* MemberTypeEndPtr = nullptr;
1603   Вызывает ParseHLSLTypeName(MemberSearchPtr, MemberTypeStartPtr, MemberTypeEndPtr)
1604   Объявляет — const FString MemberTypeName = FString::ConstructFromPtrSize(MemberTypeStartPtr, MemberTypeEndPtr - MemberTypeStartPtr);
1606   Объявляет — FString MemberName;
1607   Записывает в MemberSearchPtr значение ParseHLSLSymbolName(MemberTypeEndPtr, MemberName)
1608   Вызывает check(MemberName.Len() > 0)
1610   Если (MemberName.StartsWith(PaddingName))
1612     Цикл с условием — while (*MemberSearchPtr && *MemberSearchPtr != ';')
1614       Операция — MemberSearchPtr++
1617   Иначе
1620     Объявляет — FString ArrayDecl;
1621     Цикл с условием — while (*MemberSearchPtr && *MemberSearchPtr != ';')
1623       Если (*MemberSearchPtr == '[')
1625         Вызывает ArrayDecl.AppendChar(*MemberSearchPtr)
1627         Операция — MemberSearchPtr++
1628         Цикл с условием — while (*MemberSearchPtr && *MemberSearchPtr != ']')
1630           Вызывает ArrayDecl.AppendChar(*MemberSearchPtr)
1631           Операция — MemberSearchPtr++
1634         Вызывает ArrayDecl.AppendChar(*MemberSearchPtr)
1637       Операция — MemberSearchPtr++
1640     Обновляет CBDecl операцией += с FString::Printf(TEXT("static const %s %s%s = %s.%s;\n"), *MemberTypeName, *MemberName, *ArrayDecl, *PrefixedCBName, *MemberName)
1643   Операция — MemberSearchPtr++
1599 Условие продолжения — (MemberSearchPtr < LastMemberSemicolon)
1647 Возвращает CBDecl
```

<a id="sym-991414"></a>

## SpirvShaderCompiler::CompileShaderGroup

Source/Developer/VulkanShaderFormat/Private/SpirVShaderCompiler.inl, строка 1780 · function

```
bool SpirvShaderCompiler::CompileShaderGroup(FSpirvShaderCompilerInternalState & InternalState,const FShaderSource::FStringType & OriginalPreprocessedShaderSource,FShaderCompilerOutput & MergedOutput)
```

AST · строки 1780–1921

```
1786 Вызывает checkf(InternalState.bSupportsBindless && InternalState.bUseBindlessUniformBuffer, TEXT("Ray tracing requires full bindless in Vulkan."))
1789 Объявляет — auto CompilePartialExport = [&OriginalPreprocessedShaderSource, &InternalState, &MergedOutput]( FSpirvShaderCompilerInternalState::EHitGroupShaderType HitGroupShaderType, const TCHAR* PartialFileExtension, SpirvShaderCompilerSerializedOutput& PartialSerializedOutput) { InternalState.HitGroupShaderType = HitGroupShaderType; FShaderCompilerOutput TempOutput; const bool bIsClosestHit = (HitGroupShaderType == FSpirvShaderCompilerInternalState::EHitGroupShaderType::ClosestHit); FShaderCompilerOutput& PartialOutput = bIsClosestHit ? MergedOutput : TempOutput; FShaderSource::FViewType OrigSourceView(OriginalPreprocessedShaderSource); FShaderSource PartialPreprocessedShaderSource(OrigSourceView); UE::ShaderCompilerCommon::RemoveDeadCode(PartialPreprocessedShaderSource, InternalState.GetEntryPointName(), PartialOutput.Errors); if (InternalState.bDebugDump) { DumpDebugShaderText(InternalState.Input, PartialPreprocessedShaderSource.GetView().GetData(), *FString::Printf(TEXT("%s.hlsl"), PartialFileExtension)); } const bool bPartialSuccess = SpirvShaderCompiler::CompileWithShaderConductor(InternalState, PartialPreprocessedShaderSource.GetView(), PartialSerializedOutput, PartialOutput); if (!bIsClosestHit) { MergedOutput.NumInstructions = FMath::Max(MergedOutput.NumInstructions, PartialOutput.NumInstructions); MergedOutput.NumTextureSamplers = FMath::Max(MergedOutput.NumTextureSamplers, PartialOutput.NumTextureSamplers); MergedOutput.Errors.Append(MoveTemp(PartialOutput.Errors)); } return bPartialSuccess; };
1821 Объявляет — bool bSuccess = false;
1824 Объявляет — SpirvShaderCompilerSerializedOutput ClosestHitSerializedOutput;
1826 Записывает в bSuccess значение CompilePartialExport(FSpirvShaderCompilerInternalState::EHitGroupShaderType::ClosestHit, TEXT("closest"), ClosestHitSerializedOutput)
1830 Объявляет — const bool bHasAnyHitModule = !InternalState.AnyHitEntry.IsEmpty();
1831 Объявляет — SpirvShaderCompilerSerializedOutput AnyHitSerializedOutput;
1832 Если (bSuccess && bHasAnyHitModule)
1834   Записывает в bSuccess значение CompilePartialExport(FSpirvShaderCompilerInternalState::EHitGroupShaderType::AnyHit, TEXT("anyhit"), AnyHitSerializedOutput)
1838 Объявляет — const bool bHasIntersectionModule = !InternalState.IntersectionEntry.IsEmpty();
1839 Объявляет — SpirvShaderCompilerSerializedOutput IntersectionSerializedOutput;
1840 Если (bSuccess && bHasIntersectionModule)
1842   Записывает в bSuccess значение CompilePartialExport(FSpirvShaderCompilerInternalState::EHitGroupShaderType::Intersection, TEXT("intersection"), IntersectionSerializedOutput)
1846 Вызывает ClosestHitSerializedOutput.UsedBindlessUB.Append(AnyHitSerializedOutput.UsedBindlessUB)
1847 Вызывает ClosestHitSerializedOutput.UsedBindlessUB.Append(IntersectionSerializedOutput.UsedBindlessUB)
1848 Вызывает UpdateBindlessUBs(InternalState, ClosestHitSerializedOutput, MergedOutput)
1850 Если (bSuccess)
1854   Записывает в ClosestHitSerializedOutput.Header.RayGroupAnyHit значение bHasAnyHitModule ? FVulkanShaderHeader::ERayHitGroupEntrypoint::SeparateBlob : FVulkanShaderHeader::ERayHitGroupEntrypoint::NotPresent
1855   Записывает в ClosestHitSerializedOutput.Header.RayGroupIntersection значение bHasIntersectionModule ? FVulkanShaderHeader::ERayHitGroupEntrypoint::SeparateBlob : FVulkanShaderHeader::ERayHitGroupEntrypoint::NotPresent
1857   Вызывает check(ClosestHitSerializedOutput.Spirv.Data.Num() != 0)
1858   Объявляет — FMemoryWriter Ar(MergedOutput.ShaderCode.GetWriteAccess(), true);
1859   Операция — Ar << ClosestHitSerializedOutput.Header
1860   Операция — Ar << ClosestHitSerializedOutput.ShaderResourceTable
1863   Объявляет — uint32 SpirvCodeSizeBytes = ClosestHitSerializedOutput.Spirv.GetByteSize();
1864   Операция — Ar << SpirvCodeSizeBytes
1865   Вызывает Ar.Serialize((uint8*)ClosestHitSerializedOutput.Spirv.Data.GetData(), SpirvCodeSizeBytes)
1868   Если (bHasAnyHitModule)
1870     Объявляет — uint32 SpirvCodeSizeBytes = AnyHitSerializedOutput.Spirv.GetByteSize();
1871     Операция — Ar << SpirvCodeSizeBytes
1872     Вызывает Ar.Serialize((uint8*)AnyHitSerializedOutput.Spirv.Data.GetData(), SpirvCodeSizeBytes)
1875   Если (bHasIntersectionModule)
1877     Объявляет — uint32 SpirvCodeSizeBytes = IntersectionSerializedOutput.Spirv.GetByteSize();
1878     Операция — Ar << SpirvCodeSizeBytes
1879     Вызывает Ar.Serialize((uint8*)IntersectionSerializedOutput.Spirv.Data.GetData(), SpirvCodeSizeBytes)
1884 Если (InternalState.Input.Environment.CompilerFlags.Contains(CFLAG_OutputAnalysisArtifacts) && bSuccess)
1887   Объявляет — const TArray<uint32>& SpirvData = ClosestHitSerializedOutput.Spirv.Data;
1888   Объявляет — FGenericShaderStat ClosestHitReflection;
1889   Если (CrossCompiler::FShaderConductorContext::Disassemble(CrossCompiler::EShaderConductorIR::Spirv, SpirvData.GetData(), SpirvData.Num() * SpirvData.GetTypeSize(), ClosestHitReflection))
1891     Записывает в ClosestHitReflection.StatName значение FName(FString::Printf(TEXT("%s (%s)"), *ClosestHitReflection.StatName.ToString(), *InternalState.GetEntryPointName()))
1892     Вызывает MergedOutput.ShaderStatistics.Add(MoveTemp(ClosestHitReflection))
1896   Если (bHasAnyHitModule)
1898     Объявляет — const TArray<uint32>& SpirvData = AnyHitSerializedOutput.Spirv.Data;
1899     Объявляет — FGenericShaderStat AnyHitReflection;
1900     Если (CrossCompiler::FShaderConductorContext::Disassemble(CrossCompiler::EShaderConductorIR::Spirv, SpirvData.GetData(), SpirvData.Num() * SpirvData.GetTypeSize(), AnyHitReflection))
1902       Записывает в AnyHitReflection.StatName значение FName(FString::Printf(TEXT("%s (%s)"), *AnyHitReflection.StatName.ToString(), *InternalState.AnyHitEntry))
1903       Вызывает MergedOutput.ShaderStatistics.Add(MoveTemp(AnyHitReflection))
1907   Если (bHasIntersectionModule)
1909     Объявляет — const TArray<uint32>& SpirvData = IntersectionSerializedOutput.Spirv.Data;
1910     Объявляет — FGenericShaderStat IntersectionReflection;
1911     Если (CrossCompiler::FShaderConductorContext::Disassemble(CrossCompiler::EShaderConductorIR::Spirv, SpirvData.GetData(), SpirvData.Num()* SpirvData.GetTypeSize(), IntersectionReflection))
1913       Записывает в IntersectionReflection.StatName значение FName(FString::Printf(TEXT("%s (%s)"), *IntersectionReflection.StatName.ToString(), *InternalState.IntersectionEntry))
1914       Вызывает MergedOutput.ShaderStatistics.Add(MoveTemp(IntersectionReflection))
1919 Записывает в MergedOutput.bSucceeded значение bSuccess
1920 Возвращает bSuccess
```

<a id="sym-991415"></a>

## SpirvShaderCompiler::CompileShaderGroup::__anoncacf12fb0802

Source/Developer/VulkanShaderFormat/Private/SpirVShaderCompiler.inl, строка 1793 · function

```
SpirvShaderCompiler::CompileShaderGroup::__anoncacf12fb0802( FSpirvShaderCompilerInternalState::EHitGroupShaderType HitGroupShaderType, const TCHAR* PartialFileExtension, SpirvShaderCompilerSerializedOutput& PartialSerializedOutput)
```

Лямбда AST · строки 1793–1819

```
1789 Захват лямбды — [&OriginalPreprocessedShaderSource, &InternalState, &MergedOutput]
1794 Записывает в InternalState.HitGroupShaderType значение HitGroupShaderType
1796 Объявляет — FShaderCompilerOutput TempOutput;
1797 Объявляет — const bool bIsClosestHit = (HitGroupShaderType == FSpirvShaderCompilerInternalState::EHitGroupShaderType::ClosestHit);
1798 Объявляет — FShaderCompilerOutput& PartialOutput = bIsClosestHit ? MergedOutput : TempOutput;
1800 Объявляет — FShaderSource::FViewType OrigSourceView(OriginalPreprocessedShaderSource);
1801 Объявляет — FShaderSource PartialPreprocessedShaderSource(OrigSourceView);
1802 Вызывает UE::ShaderCompilerCommon::RemoveDeadCode(PartialPreprocessedShaderSource, InternalState.GetEntryPointName(), PartialOutput.Errors)
1804 Если (InternalState.bDebugDump)
1806   Вызывает DumpDebugShaderText(InternalState.Input, PartialPreprocessedShaderSource.GetView().GetData(), *FString::Printf(TEXT("%s.hlsl"), PartialFileExtension))
1809 Объявляет — const bool bPartialSuccess = SpirvShaderCompiler::CompileWithShaderConductor(InternalState, PartialPreprocessedShaderSource.GetView(), PartialSerializedOutput, PartialOutput);
1811 Если (!bIsClosestHit)
1813   Записывает в MergedOutput.NumInstructions значение FMath::Max(MergedOutput.NumInstructions, PartialOutput.NumInstructions)
1814   Записывает в MergedOutput.NumTextureSamplers значение FMath::Max(MergedOutput.NumTextureSamplers, PartialOutput.NumTextureSamplers)
1815   Вызывает MergedOutput.Errors.Append(MoveTemp(PartialOutput.Errors))
1818 Возвращает bPartialSuccess
```

<a id="sym-991416"></a>

## IsVulkanShaderFormat

Source/Developer/VulkanShaderFormat/Private/VulkanShaderCompiler.cpp, строка 20 · function

```
bool IsVulkanShaderFormat(FName ShaderFormat)
```

AST · строки 20–27

```
22 Возвращает ShaderFormat == NAME_VULKAN_ES3_1_ANDROID || ShaderFormat == NAME_VULKAN_ES3_1 || ShaderFormat == NAME_VULKAN_SM5 || ShaderFormat == NAME_VULKAN_SM6 || ShaderFormat == NAME_VULKAN_SM5_ANDROID
```

<a id="sym-991417"></a>

## IsAndroidShaderFormat

Source/Developer/VulkanShaderFormat/Private/VulkanShaderCompiler.cpp, строка 29 · function

```
bool IsAndroidShaderFormat(FName ShaderFormat)
```

AST · строки 29–33

```
31 Возвращает ShaderFormat == NAME_VULKAN_ES3_1_ANDROID || ShaderFormat == NAME_VULKAN_SM5_ANDROID
```

<a id="sym-991418"></a>

## DEFINE_LOG_CATEGORY_STATIC

Source/Developer/VulkanShaderFormat/Private/VulkanShaderCompiler.cpp, строка 47 · prototype

```
DEFINE_LOG_CATEGORY_STATIC(LogVulkanShaderCompiler,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-424)

<a id="sym-991419"></a>

## FVulkanShaderCompilerInternalState::FormatToVersion

Source/Developer/VulkanShaderFormat/Private/VulkanShaderCompiler.cpp, строка 52 · function

```
EVulkanShaderVersion FVulkanShaderCompilerInternalState::FormatToVersion(FName Format)
```

AST · строки 52–80

```
54 Если (Format == NAME_VULKAN_ES3_1)
56   Возвращает EVulkanShaderVersion::ES3_1
58 Иначе
58   Если (Format == NAME_VULKAN_ES3_1_ANDROID)
60     Возвращает EVulkanShaderVersion::ES3_1_ANDROID
62   Иначе
62     Если (Format == NAME_VULKAN_SM5_ANDROID)
64       Возвращает EVulkanShaderVersion::SM5_ANDROID
66     Иначе
66       Если (Format == NAME_VULKAN_SM5)
68         Возвращает EVulkanShaderVersion::SM5
70       Иначе
70         Если (Format == NAME_VULKAN_SM6)
72           Возвращает EVulkanShaderVersion::SM6
74         Иначе
76           Объявляет — FString FormatStr = Format.ToString();
77           Вызывает checkf(0, TEXT("Invalid shader format passed to Vulkan shader compiler: %s"), *FormatStr)
78           Возвращает EVulkanShaderVersion::Invalid
```

<a id="sym-991420"></a>

## FVulkanShaderCompilerInternalState::FVulkanShaderCompilerInternalState

Source/Developer/VulkanShaderFormat/Private/VulkanShaderCompiler.cpp, строка 83 · function

```
FVulkanShaderCompilerInternalState::FVulkanShaderCompilerInternalState(const FShaderCompilerInput & InInput,const FShaderParameterParser * InParameterParser)
```

AST · строки 83–107

```
84 Инициализирует — : FSpirvShaderCompilerInternalState(InInput, InParameterParser)
86 Записывает в Version значение FormatToVersion(Input.ShaderFormat)
88 Если (Version == EVulkanShaderVersion::SM6)
90   Записывает в MinimumTargetEnvironment значение CrossCompiler::FShaderConductorOptions::ETargetEnvironment::Vulkan_1_3
92 Иначе
92   Если (Input.IsRayTracingShader() || Input.Environment.CompilerFlags.Contains(CFLAG_InlineRayTracing))
94     Записывает в MinimumTargetEnvironment значение CrossCompiler::FShaderConductorOptions::ETargetEnvironment::Vulkan_1_2
96   Иначе
98     Записывает в MinimumTargetEnvironment значение CrossCompiler::FShaderConductorOptions::ETargetEnvironment::Vulkan_1_1
101 Записывает в bIsAndroid значение IsAndroidShaderFormat(Input.ShaderFormat)
103 Записывает в bSupportsOfflineCompiler значение Input.ShaderFormat == NAME_VULKAN_ES3_1_ANDROID || Input.ShaderFormat == NAME_VULKAN_ES3_1 || Input.ShaderFormat == NAME_VULKAN_SM5_ANDROID
106 Операция — ;
```

<a id="sym-991421"></a>

## FVulkanShaderCompilerInternalState::IsSM6

Source/Developer/VulkanShaderFormat/Private/VulkanShaderCompiler.cpp, строка 109 · function

```
bool FVulkanShaderCompilerInternalState::IsSM6() const
```

AST · строки 109–112

```
111 Возвращает (Version == EVulkanShaderVersion::SM6)
```

<a id="sym-991422"></a>

## FVulkanShaderCompilerInternalState::IsSM5

Source/Developer/VulkanShaderFormat/Private/VulkanShaderCompiler.cpp, строка 114 · function

```
bool FVulkanShaderCompilerInternalState::IsSM5() const
```

AST · строки 114–117

```
116 Возвращает (Version == EVulkanShaderVersion::SM5) || (Version == EVulkanShaderVersion::SM5_ANDROID)
```

<a id="sym-991423"></a>

## FVulkanShaderCompilerInternalState::IsMobileES31

Source/Developer/VulkanShaderFormat/Private/VulkanShaderCompiler.cpp, строка 119 · function

```
bool FVulkanShaderCompilerInternalState::IsMobileES31() const
```

AST · строки 119–122

```
121 Возвращает (Version == EVulkanShaderVersion::ES3_1 || Version == EVulkanShaderVersion::ES3_1_ANDROID)
```

<a id="sym-991424"></a>

## FVulkanShaderCompilerInternalState::GetMinimumTargetEnvironment

Source/Developer/VulkanShaderFormat/Private/VulkanShaderCompiler.cpp, строка 124 · function

```
CrossCompiler::FShaderConductorOptions::ETargetEnvironment FVulkanShaderCompilerInternalState::GetMinimumTargetEnvironment() const
```

AST · строки 124–127

```
126 Возвращает MinimumTargetEnvironment
```

<a id="sym-991425"></a>

## FVulkanShaderCompilerInternalState::IsAndroid

Source/Developer/VulkanShaderFormat/Private/VulkanShaderCompiler.cpp, строка 129 · function

```
bool FVulkanShaderCompilerInternalState::IsAndroid() const
```

AST · строки 129–132

```
131 Возвращает bIsAndroid
```

<a id="sym-991426"></a>

## FVulkanShaderCompilerInternalState::SupportsOfflineCompiler

Source/Developer/VulkanShaderFormat/Private/VulkanShaderCompiler.cpp, строка 134 · function

```
bool FVulkanShaderCompilerInternalState::SupportsOfflineCompiler() const
```

AST · строки 134–137

```
136 Возвращает bSupportsOfflineCompiler
```

<a id="sym-991427"></a>

## ModifyVulkanCompilerInput

Source/Developer/VulkanShaderFormat/Private/VulkanShaderCompiler.cpp, строка 147 · function

```
void ModifyVulkanCompilerInput(FShaderCompilerInput & Input)
```

AST · строки 147–151

```
149 Объявляет — FVulkanShaderCompilerInternalState InternalState(Input, nullptr);
150 Вызывает SpirvShaderCompiler::ModifyCompilerInput(InternalState, Input)
```

<a id="sym-991428"></a>

## GetSizeForType

Source/Developer/VulkanShaderFormat/Private/VulkanShaderCompiler.cpp, строка 154 · function

```
uint32 GetSizeForType(FStringView TypeName,FStringView ArraySize)
```

AST · строки 154–174

```
156 Объявляет — static TMap<FStringView, uint32> SizeForTypeMap;
157 Если (SizeForTypeMap.Num() == 0)
159   Вызывает SizeForTypeMap.Add(FStringView(TEXT("uint")), 4)
160   Вызывает SizeForTypeMap.Add(FStringView(TEXT("uint2")), 8)
161   Вызывает SizeForTypeMap.Add(FStringView(TEXT("uint3")), 12)
162   Вызывает SizeForTypeMap.Add(FStringView(TEXT("uint4")), 16)
163   Вызывает SizeForTypeMap.Add(FStringView(TEXT("float")), 4)
164   Вызывает SizeForTypeMap.Add(FStringView(TEXT("float2")), 8)
165   Вызывает SizeForTypeMap.Add(FStringView(TEXT("float3")), 12)
166   Вызывает SizeForTypeMap.Add(FStringView(TEXT("float4")), 16)
169 Вызывает checkf(ArraySize.Len() == 0, TEXT("Need to add array support!"))
171 Объявляет — const uint32* TypeSize = SizeForTypeMap.Find(TypeName);
172 Вызывает checkf(TypeSize, TEXT("Missing type size for %.*s"), TypeName.Len(), TypeName.GetData())
173 Возвращает *TypeSize
```

<a id="sym-991429"></a>

## ConvertGlobalsToShaderRecord

Source/Developer/VulkanShaderFormat/Private/VulkanShaderCompiler.cpp, строка 178 · function

```
bool ConvertGlobalsToShaderRecord(const FShaderCompilerInput & Input,const FShaderParameterParser & ShaderParameterParser,const TMap<FStringView,FStringView> & ReplacedGlobals,FString & PreprocessedShaderSource,FShaderCompilerOutput & Output)
```

AST · строки 178–194

```
180 Объявляет — FString ShaderRecordGlobalsString;
181 Перебор — for (const auto& ParamDecl : ReplacedGlobals)
183   Обновляет ShaderRecordGlobalsString операцией += с ParamDecl.Value
186 Если (ShaderRecordGlobalsString.Len())
188   Объявляет — const int32 ReplacementCount = PreprocessedShaderSource.ReplaceInline(TEXT("uint VulkanShaderRecordDummyGlobals;"), *ShaderRecordGlobalsString, ESearchCase::CaseSensitive);
189   Вызывает checkf(ReplacementCount == 1, TEXT("VulkanShaderRecordDummyGlobals was replaced %d times!"), ReplacementCount)
190   Возвращает true
193 Возвращает false
```

<a id="sym-991430"></a>

## FVulkanShaderParameterParserPlatformConfiguration::FVulkanShaderParameterParserPlatformConfiguration

Source/Developer/VulkanShaderFormat/Private/VulkanShaderCompiler.cpp, строка 199 · function

```
FVulkanShaderParameterParserPlatformConfiguration::FVulkanShaderParameterParserPlatformConfiguration(const FShaderCompilerInput & Input,TMap<FStringView,FStringView> & InReplacedGlobals)
```

AST · строки 199–220

```
200 Инициализирует — : FShaderParameterParser::FPlatformConfiguration() , bIsRayTracingShader(Input.IsRayTracingShader()) , HitGroupSystemIndexBufferName(FShaderParameterParser::kBindlessSRVPrefix + FString(TEXT("HitGroupSystemIndexBuffer"))) , HitGroupSystemVertexBufferName(FShaderParameterParser::kBindlessSRVPrefix + FString(TEXT("HitGroupSystemVertexBuffer"))) , ReplacedGlobals(InReplacedGlobals)
206 Вызывает EnumAddFlags(Flags, EShaderParameterParserConfigurationFlags::SupportsBindless | EShaderParameterParserConfigurationFlags::BindlessUsesArrays)
209 Если (Input.Target.GetFrequency() == SF_RayGen && Input.RootParametersStructure != nullptr)
211   Записывает в StableConstantBufferType значение TEXTVIEW("cbuffer")
212   Вызывает EnumAddFlags(Flags, EShaderParameterParserConfigurationFlags::UseStableConstantBuffer)
216 Если (bIsRayTracingShader && (Input.Target.GetFrequency() != SF_RayGen))
218   Вызывает EnumAddFlags(Flags, EShaderParameterParserConfigurationFlags::ReplaceGlobals)
```

<a id="sym-991431"></a>

## FVulkanShaderParameterParserPlatformConfiguration::GenerateBindlessAccess

Source/Developer/VulkanShaderFormat/Private/VulkanShaderCompiler.cpp, строка 221 · function

```
FString FVulkanShaderParameterParserPlatformConfiguration::GenerateBindlessAccess(EBindlessConversionType BindlessType,FStringView FullTypeString,FStringView ArrayNameOverride,FStringView IndexString) const
```

AST · строки 221–251

```
227 Если (bIsRayTracingShader)
229   Если (BindlessType == EBindlessConversionType::SRV)
232     Если (IndexString == HitGroupSystemIndexBufferName)
234       Записывает в IndexString значение TEXTVIEW("VulkanHitGroupSystemParameters.BindlessHitGroupSystemIndexBuffer")
236     Иначе
236       Если (IndexString == HitGroupSystemVertexBufferName)
238         Записывает в IndexString значение TEXTVIEW("VulkanHitGroupSystemParameters.BindlessHitGroupSystemVertexBuffer")
243   Возвращает FString::Printf(TEXT("%.*s[NonUniformResourceIndex(%.*s)]"), ArrayNameOverride.Len(), ArrayNameOverride.GetData(), IndexString.Len(), IndexString.GetData())
248 Возвращает FString::Printf(TEXT("%.*s[%.*s]"), ArrayNameOverride.Len(), ArrayNameOverride.GetData(), IndexString.Len(), IndexString.GetData())
```

<a id="sym-991432"></a>

## FVulkanShaderParameterParserPlatformConfiguration::ReplaceGlobal

Source/Developer/VulkanShaderFormat/Private/VulkanShaderCompiler.cpp, строка 254 · function

```
FString FVulkanShaderParameterParserPlatformConfiguration::ReplaceGlobal(FStringView FullDeclString,FStringView ParamName) const
```

AST · строки 254–265

```
256 Объявляет — FString NewDecl(FullDeclString);
257 Если (!FullDeclString.Contains(TEXT("ConstantBuffer")))
259   Вызывает ReplacedGlobals.Add(ParamName, FullDeclString)
261   Записывает в NewDecl значение TEXT("static ") + NewDecl
262   Вызывает NewDecl.InsertAt(NewDecl.Find(TEXT(";")), FString::Printf(TEXT(" = VulkanHitGroupSystemParameters.Globals.%.*s"), ParamName.Len(), ParamName.GetData()))
264 Возвращает NewDecl
```

<a id="sym-991433"></a>

## CompileVulkanShader

Source/Developer/VulkanShaderFormat/Private/VulkanShaderCompiler.cpp, строка 273 · function

```
void CompileVulkanShader(const FShaderCompilerInput & Input,const FShaderPreprocessOutput & InPreprocessOutput,FShaderCompilerOutput & Output)
```

AST · строки 273–385

```
275 Вызывает check(IsVulkanShaderFormat(Input.ShaderFormat))
277 Объявляет — FString EntryPointName = Input.EntryPointName;
278 Объявляет — FString PreprocessedSource(InPreprocessOutput.GetSourceViewWide());
281 Объявляет — const bool bSDCEMinified = UE::ShaderMinifier::SDCE::MinifyInPlace(Input, InPreprocessOutput, PreprocessedSource);
283 Объявляет — TMap<FStringView, FStringView> ReplacedGlobals;
284 Объявляет — FVulkanShaderParameterParserPlatformConfiguration PlatformConfiguration(Input, ReplacedGlobals);
285 Объявляет — FShaderParameterParser ShaderParameterParser(PlatformConfiguration);
286 Если (!ShaderParameterParser.ParseAndModify(Input, Output.Errors, PreprocessedSource))
289   Завершает вызов без значения
292 Объявляет — FVulkanShaderCompilerInternalState InternalState(Input, &ShaderParameterParser);
294 Если (InternalState.bUseStaticUniformBufferBindings)
297   Объявляет — TArray<FString> RayTracingStaticUniformBufferNames;
298   Вызывает RayTracingStaticUniformBufferNames.Add(TEXT("Scene"))
299   Вызывает RayTracingStaticUniformBufferNames.Add(TEXT("View"))
300   Вызывает RayTracingStaticUniformBufferNames.Add(TEXT("NaniteRayTracing"))
301   Вызывает RayTracingStaticUniformBufferNames.Add(TEXT("LumenHardwareRayTracingUniformBuffer"))
303   Записывает в InternalState.PushConstantUBs значение SpirvShaderCompiler::ConvertUBToBindless(PreprocessedSource, SpirvShaderCompiler::EBindlessUniformBufferType::PushConstant, RayTracingStaticUniformBufferNames)
306 Если (InternalState.bUseBindlessUniformBuffer)
308   Записывает в InternalState.AllBindlessUBs значение SpirvShaderCompiler::ConvertUBToBindless(PreprocessedSource, SpirvShaderCompiler::EBindlessUniformBufferType::ShaderRecord)
309   Записывает в InternalState.bHasShaderRecordGlobals значение ConvertGlobalsToShaderRecord(Input, ShaderParameterParser, ReplacedGlobals, PreprocessedSource, Output)
312 Если (ShaderParameterParser.DidModifyShader() || bSDCEMinified || InternalState.AllBindlessUBs.Num() || InternalState.bHasShaderRecordGlobals || InternalState.PushConstantUBs.Num())
314   Записывает в Output.ModifiedShaderSource значение PreprocessedSource
317 Объявляет — bool bSuccess = false;
322 Объявляет — const FShaderSource::FStringType PreprocessedSourceToCompile(PreprocessedSource);
324 Ветка препроцессора — #if PLATFORM_MAC || PLATFORM_WINDOWS || PLATFORM_LINUX
326   Если (InternalState.HasMultipleEntryPoints())
328     Записывает в bSuccess значение SpirvShaderCompiler::CompileShaderGroup(InternalState, PreprocessedSourceToCompile, Output)
330   Иначе
333     Объявляет — SpirvShaderCompilerSerializedOutput SerializedOutput;
334     Записывает в bSuccess значение SpirvShaderCompiler::CompileWithShaderConductor(InternalState, PreprocessedSourceToCompile, SerializedOutput, Output)
336     Если (InternalState.bUseBindlessUniformBuffer)
338       Вызывает SpirvShaderCompiler::UpdateBindlessUBs(InternalState, SerializedOutput, Output)
342     Вызывает checkf(!(bSuccess && SerializedOutput.Spirv.Data.Num() == 0), TEXT("shader compilation was reported as successful but SPIR-V module is empty"))
343     Объявляет — FMemoryWriter Ar(Output.ShaderCode.GetWriteAccess(), true);
344     Операция — Ar << SerializedOutput.Header
345     Операция — Ar << SerializedOutput.ShaderResourceTable
347     Объявляет — uint32 SpirvCodeSizeBytes = SerializedOutput.Spirv.GetByteSize();
348     Операция — Ar << SpirvCodeSizeBytes
349     Если (SerializedOutput.Spirv.Data.Num() > 0)
351       Вызывает Ar.Serialize((uint8*)SerializedOutput.Spirv.Data.GetData(), SpirvCodeSizeBytes)
354     Вызывает SpirvShaderCompiler::FillShaderResourceUsageFlags(InternalState, SerializedOutput)
355     Вызывает Output.ShaderCode.AddOptionalData(SerializedOutput.PackedResourceCounts)
359 Если (InternalState.bUseBindlessUniformBuffer)
362   Перебор — for (FShaderCompilerError& ErrorMsg : Output.Errors)
364     Вызывает ErrorMsg.StrippedErrorMessage.ReplaceInline(TEXT("__UE_FILENAME_SENTINEL"), *Input.GenerateShaderName())
368 Если (Input.Environment.CompilerFlags.Contains(CFLAG_ExtraShaderData))
370   Вызывает Output.ShaderCode.AddOptionalData(FShaderCodeName::Key, TCHAR_TO_UTF8(*Input.GenerateShaderName()))
373 Вызывает Output.SerializeShaderCodeValidation()
375 Вызывает ShaderParameterParser.ValidateShaderParameterTypes(Input, InternalState.IsMobileES31(), Output)
377 Если (EnumHasAnyFlags(Input.DebugInfoFlags, EShaderDebugInfoFlags::CompileFromDebugUSF))
379   Перебор — for (const auto& Error : Output.Errors)
381     Вызывает FPlatformMisc::LowLevelOutputDebugStringf(TEXT("%s\n"), *Error.GetErrorStringWithLineMarker())
383   Вызывает ensure(bSuccess)
```

<a id="sym-991434"></a>

## ModifyVulkanCompilerInput

Source/Developer/VulkanShaderFormat/Private/VulkanShaderFormat.cpp, строка 18 · prototype

```
void ModifyVulkanCompilerInput(FShaderCompilerInput & Input)
```

Реализация для этой записи пока не установлена.

<a id="sym-991435"></a>

## CompileVulkanShader

Source/Developer/VulkanShaderFormat/Private/VulkanShaderFormat.cpp, строка 20 · prototype

```
void CompileVulkanShader(const FShaderCompilerInput & Input,const FShaderPreprocessOutput & InPreprocessOutput,FShaderCompilerOutput & Output)
```

Реализация для этой записи пока не установлена.

<a id="sym-991436"></a>

## FShaderFormatVulkan::InternalGetVersion

Source/Developer/VulkanShaderFormat/Private/VulkanShaderFormat.cpp, строка 31 · function

```
FGuid FShaderFormatVulkan::InternalGetVersion(FName Format) const
```

AST · строки 31–51

```
33 Если (Format == NAME_VULKAN_SM6)
35   Возвращает UE_SHADER_VULKAN_SM6_VER
38 Если (Format == NAME_VULKAN_SM5 || Format == NAME_VULKAN_SM5_ANDROID)
40   Возвращает UE_SHADER_VULKAN_SM5_VER
43 Если (Format == NAME_VULKAN_ES3_1_ANDROID || Format == NAME_VULKAN_ES3_1)
45   Возвращает UE_SHADER_VULKAN_ES3_1_VER
48 Объявляет — FString FormatStr = Format.ToString();
49 Вызывает checkf(0, TEXT("Invalid shader format passed to Vulkan shader compiler: %s"), *FormatStr)
50 Возвращает FGuid()
```

<a id="sym-991437"></a>

## FShaderFormatVulkan::FShaderFormatVulkan

Source/Developer/VulkanShaderFormat/Private/VulkanShaderFormat.cpp, строка 57 · function

```
FShaderFormatVulkan::FShaderFormatVulkan(uint32 InShaderConductorVersionHash)
```

AST · строки 57–60

```
58 Инициализирует — : ShaderConductorVersionHash(InShaderConductorVersionHash)
59 Пустое тело функции.
```

<a id="sym-991438"></a>

## FShaderFormatVulkan::GetVersion

Source/Developer/VulkanShaderFormat/Private/VulkanShaderFormat.cpp, строка 62 · function

```
uint32 FShaderFormatVulkan::GetVersion(FName Format) const
```

AST · строки 62–72

```
64 Объявляет — uint32 Version = GetTypeHash(InternalGetVersion(Format));
65 Записывает в Version значение HashCombine(Version, GetTypeHash(ShaderConductorVersionHash))
67 Ветка препроцессора — #if VULKAN_ENABLE_BINDING_DEBUG_NAMES
68   Записывает в Version значение HashCombine(Version, 0xFC0848E2)
71 Возвращает Version
```

<a id="sym-991439"></a>

## FShaderFormatVulkan::GetSupportedFormats

Source/Developer/VulkanShaderFormat/Private/VulkanShaderFormat.cpp, строка 73 · function

```
void FShaderFormatVulkan::GetSupportedFormats(TArray<FName> & OutFormats) const
```

AST · строки 73–80

```
75 Вызывает OutFormats.Add(NAME_VULKAN_SM5)
76 Вызывает OutFormats.Add(NAME_VULKAN_ES3_1_ANDROID)
77 Вызывает OutFormats.Add(NAME_VULKAN_ES3_1)
78 Вызывает OutFormats.Add(NAME_VULKAN_SM5_ANDROID)
79 Вызывает OutFormats.Add(NAME_VULKAN_SM6)
```

<a id="sym-991440"></a>

## FShaderFormatVulkan::ModifyShaderCompilerInput

Source/Developer/VulkanShaderFormat/Private/VulkanShaderFormat.cpp, строка 82 · function

```
void FShaderFormatVulkan::ModifyShaderCompilerInput(FShaderCompilerInput & Input) const
```

Передаёт управление ModifyVulkanCompilerInput с аргументами Input. Сам вызов записан как отдельная инструкция.

AST · строки 82–85

```
84 Вызывает ModifyVulkanCompilerInput(Input)
```

<a id="sym-991441"></a>

## FShaderFormatVulkan::CompilePreprocessedShader

Source/Developer/VulkanShaderFormat/Private/VulkanShaderFormat.cpp, строка 87 · function

```
void FShaderFormatVulkan::CompilePreprocessedShader(const FShaderCompilerInput & Input,const FShaderPreprocessOutput & PreprocessOutput,FShaderCompilerOutput & Output) const
```

Передаёт управление CompileVulkanShader с аргументами Input, PreprocessOutput, Output. Сам вызов записан как отдельная инструкция.

AST · строки 87–90

```
89 Вызывает CompileVulkanShader(Input, PreprocessOutput, Output)
```

<a id="sym-991442"></a>

## FShaderFormatVulkan::GetPlatformIncludeDirectory

Source/Developer/VulkanShaderFormat/Private/VulkanShaderFormat.cpp, строка 92 · function

```
const TCHAR * FShaderFormatVulkan::GetPlatformIncludeDirectory() const
```

Возвращает результат TEXT с аргументами "Vulkan". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 92–95

```
94 Возвращает TEXT("Vulkan")
```

<a id="sym-991443"></a>

## FVulkanShaderFormatModule::~FVulkanShaderFormatModule

Source/Developer/VulkanShaderFormat/Private/VulkanShaderFormat.cpp, строка 107 · function

```
FVulkanShaderFormatModule::~FVulkanShaderFormatModule()
```

AST · строки 107–111

```
109 Операция — delete Singleton
110 Записывает в Singleton значение nullptr
```

<a id="sym-991444"></a>

## FVulkanShaderFormatModule::GetShaderFormat

Source/Developer/VulkanShaderFormat/Private/VulkanShaderFormat.cpp, строка 113 · function

```
IShaderFormat * FVulkanShaderFormatModule::GetShaderFormat()
```

AST · строки 113–121

```
115 Если (!Singleton)
117   Записывает в Singleton значение new FShaderFormatVulkan(FShaderConductorModuleWrapper::GetModuleVersionHash())
120 Возвращает Singleton
```

<a id="sym-991445"></a>

## FVulkanShaderFormatModule::ShutdownModule

Source/Developer/VulkanShaderFormat/Private/VulkanShaderFormat.cpp, строка 123 · function

```
void FVulkanShaderFormatModule::ShutdownModule()
```

Передаёт управление CrossCompiler::FShaderConductorContext::Shutdown без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 123–126

```
125 Вызывает CrossCompiler::FShaderConductorContext::Shutdown()
```

<a id="sym-991446"></a>

## IMPLEMENT_MODULE

Source/Developer/VulkanShaderFormat/Private/VulkanShaderFormat.cpp, строка 129 · prototype

```
IMPLEMENT_MODULE(FVulkanShaderFormatModule,VulkanShaderFormat)
```

[Одноимённые определения макроса](macros.md#macro-656)

<a id="sym-991447"></a>

## UE::DisplayBuilders::FBuilderKey::ToName

Source/Developer/WidgetRegistration/Private/BuilderKey.cpp, строка 17 · function

```
FName UE::DisplayBuilders::FBuilderKey::ToName() const
```

Границы Ctags · строки 17–20

```
19 Возвращает Key
```

<a id="sym-991448"></a>

## UE::DisplayBuilders::FBuilderKey::FBuilderKey

Source/Developer/WidgetRegistration/Private/BuilderKey.cpp, строка 22 · function

```
UE::DisplayBuilders::FBuilderKey::FBuilderKey()
```

Границы Ctags · строки 22–25

```
24 Пустое тело функции.
```

<a id="sym-991449"></a>

## UE::DisplayBuilders::FBuilderKey::GetKeyWithSuffix

Source/Developer/WidgetRegistration/Private/BuilderKey.cpp, строка 27 · function

```
FString UE::DisplayBuilders::FBuilderKey::GetKeyWithSuffix(const FName Suffix) const
```

Границы Ctags · строки 27–30

```
29 Возвращает Key.ToString() + UE::DisplayBuilders::BuilderKey::Separator + Suffix.ToString()
```

<a id="sym-991450"></a>

## UE::DisplayBuilders::FBuilderKey::IsNone

Source/Developer/WidgetRegistration/Private/BuilderKey.cpp, строка 32 · function

```
bool UE::DisplayBuilders::FBuilderKey::IsNone() const
```

Возвращает результат Key.IsNone без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 32–35

```
34 Возвращает Key.IsNone()
```

<a id="sym-991451"></a>

## UE::DisplayBuilders::FBuilderKeys::Get

Source/Developer/WidgetRegistration/Private/BuilderKey.cpp, строка 37 · function

```
const UE::DisplayBuilders::FBuilderKeys & UE::DisplayBuilders::FBuilderKeys::Get()
```

Границы Ctags · строки 37–41

```
39 Объявляет — static const FBuilderKeys Keys;
40 Возвращает Keys
```

<a id="sym-991452"></a>

## UE::DisplayBuilders::FBuilderKeys::PlaceActors

Source/Developer/WidgetRegistration/Private/BuilderKey.cpp, строка 43 · function

```
const UE::DisplayBuilders::FBuilderKey & UE::DisplayBuilders::FBuilderKeys::PlaceActors() const
```

Границы Ctags · строки 43–47

```
45 Объявляет — static const UE::DisplayBuilders::FBuilderKey Key{ BuilderKey::KeyNames::PlaceActors };
46 Возвращает Key
```

<a id="sym-991453"></a>

## UE::DisplayBuilders::FBuilderKeys::None

Source/Developer/WidgetRegistration/Private/BuilderKey.cpp, строка 49 · function

```
const UE::DisplayBuilders::FBuilderKey & UE::DisplayBuilders::FBuilderKeys::None() const
```

Границы Ctags · строки 49–53

```
51 Объявляет — static const UE::DisplayBuilders::FBuilderKey Key{ BuilderKey::KeyNames::None };
52 Возвращает Key
```

<a id="sym-991454"></a>

## UE::DisplayBuilders::FBuilderKeys::FBuilderKeys

Source/Developer/WidgetRegistration/Private/BuilderKey.cpp, строка 55 · function

```
UE::DisplayBuilders::FBuilderKeys::FBuilderKeys()
```

Границы Ctags · строки 55–57

```
56 Пустое тело функции.
```

<a id="sym-991455"></a>

## UE::DisplayBuilders::FLabelAndIconArgs::FLabelAndIconArgs

Source/Developer/WidgetRegistration/Private/Common/BuilderTypes.cpp, строка 5 · function

```
UE::DisplayBuilders::FLabelAndIconArgs::FLabelAndIconArgs(FText InLabel,FSlateIcon InIcon)
```

Границы Ctags · строки 5–9

```
8 Пустое тело функции.
```

<a id="sym-991456"></a>

## FZeroStateBuilder::FZeroStateBuilder

Source/Developer/WidgetRegistration/Private/DataVisualization/ZeroStateBuilder.cpp, строка 10 · function

```
FZeroStateBuilder::FZeroStateBuilder(UE::DisplayBuilders::FLabelAndIconArgs LabelAndIconArgs)
```

AST · строки 10–14

```
10 Инициализирует — : Icon( LabelAndIconArgs.Icon ) , Label( LabelAndIconArgs.Label )
13 Пустое тело функции.
```

<a id="sym-991457"></a>

## FZeroStateBuilder::GenerateWidget

Source/Developer/WidgetRegistration/Private/DataVisualization/ZeroStateBuilder.cpp, строка 16 · function

```
TSharedPtr<SWidget> FZeroStateBuilder::GenerateWidget()
```

AST · строки 16–47

```
19 Возвращает SNew( SVerticalBox ) + SVerticalBox::Slot() .HAlign( HAlign_Center ) .AutoHeight() [ SNew(SBox) .MaxDesiredWidth(40.f) .Padding(0.f, 20.f ) [ SNew(SImage ) .Image( Icon.GetIcon() ) .DesiredSizeOverride( FVector2D(40.f, 40.f ) ) ] ] + SVerticalBox::Slot() .AutoHeight() [ SNew(SBox) .MaxDesiredWidth( 250.f ) [ SNew(STextBlock) .Text( Label ) .TextStyle( FAppStyle::Get(), "HintText") .OverflowPolicy( ETextOverflowPolicy::MultilineEllipsis ) .Justification( ETextJustify::Center ) .AutoWrapText( true ) ] ]
```

<a id="sym-991458"></a>

## FZeroStateBuilder::UpdateWidget

Source/Developer/WidgetRegistration/Private/DataVisualization/ZeroStateBuilder.cpp, строка 49 · function

```
void FZeroStateBuilder::UpdateWidget()
```

AST · строки 49–51

```
50 Пустое тело функции.
```

<a id="sym-991459"></a>

## FZeroStateBuilder::ResetWidget

Source/Developer/WidgetRegistration/Private/DataVisualization/ZeroStateBuilder.cpp, строка 53 · function

```
void FZeroStateBuilder::ResetWidget()
```

AST · строки 53–55

```
54 Пустое тело функции.
```

<a id="sym-991460"></a>

## FZeroStateBuilder::FZeroStateBuilder

Source/Developer/WidgetRegistration/Private/DataVisualization/ZeroStateBuilder.h, строка 23 · prototype

```
FZeroStateBuilder::FZeroStateBuilder(UE::DisplayBuilders::FLabelAndIconArgs LabelAndIconArgs=UE::DisplayBuilders::FLabelAndIconArgs{ LOCTEXT("ZeroStateBuilderDefaultLabel", "No items available." ) , FBuilderIconKeys::Get().ZeroStateDefaultMedium().GetSlateIcon() } )
```

[Разбор связанной реализации](symbols-0992.md#sym-991456)

Комментарий исходника

```
The constructor which takes a FLabelAndIconArgs to initialize the Zero state

@param LabelAndIconArgs a parameter object to provide the label and icon information
```

<a id="sym-991461"></a>

## FZeroStateBuilder::GenerateWidget

Source/Developer/WidgetRegistration/Private/DataVisualization/ZeroStateBuilder.h, строка 30 · prototype

```
TSharedPtr<SWidget> FZeroStateBuilder::GenerateWidget()
```

[Разбор связанной реализации](symbols-0992.md#sym-991457)

Комментарий исходника

```
Build the Zero state SWidget and return it
```

<a id="sym-991462"></a>

## FZeroStateBuilder::UpdateWidget

Source/Developer/WidgetRegistration/Private/DataVisualization/ZeroStateBuilder.h, строка 36 · prototype

```
void FZeroStateBuilder::UpdateWidget()
```

[Разбор связанной реализации](symbols-0992.md#sym-991458)

Комментарий исходника

```
Keeping UpdateWidget private until/unless there is a need for it
```

<a id="sym-991463"></a>

## FZeroStateBuilder::ResetWidget

Source/Developer/WidgetRegistration/Private/DataVisualization/ZeroStateBuilder.h, строка 41 · prototype

```
void FZeroStateBuilder::ResetWidget()
```

[Разбор связанной реализации](symbols-0992.md#sym-991459)

Комментарий исходника

```
Keeping ResetWidget private until/unless there is a need for it
```

<a id="sym-991464"></a>

## FZeroStateBuilderTemplates::Get

Source/Developer/WidgetRegistration/Private/DataVisualization/ZeroStateBuilderTemplates.cpp, строка 8 · function

```
const FZeroStateBuilderTemplates & FZeroStateBuilderTemplates::Get()
```

Границы Ctags · строки 8–12

```
10 Объявляет — static const FZeroStateBuilderTemplates Templates;
11 Возвращает Templates
```

<a id="sym-991465"></a>

## FZeroStateBuilderTemplates::GetDefault

Source/Developer/WidgetRegistration/Private/DataVisualization/ZeroStateBuilderTemplates.cpp, строка 14 · function

```
TSharedRef<FZeroStateBuilder> FZeroStateBuilderTemplates::GetDefault(FText DefaultText) const
```

AST · строки 14–27

```
16 Объявляет — const FText LabelText = DefaultText.IsEmpty() ? LOCTEXT("ZeroStateDefaultLabel", "No results.") : DefaultText;
18 Объявляет — const FSlateIcon SlateIcon = FBuilderIconKeys::Get().ZeroStateDefaultMedium().GetSlateIcon();
20 Возвращает MakeShared<FZeroStateBuilder>( UE::DisplayBuilders::FLabelAndIconArgs { LabelText, SlateIcon } )
```

<a id="sym-991466"></a>

## FZeroStateBuilderTemplates::GetFavorites

Source/Developer/WidgetRegistration/Private/DataVisualization/ZeroStateBuilderTemplates.cpp, строка 29 · function

```
TSharedRef<FZeroStateBuilder> FZeroStateBuilderTemplates::GetFavorites(FText NoFavoritesAvailableText) const
```

AST · строки 29–44

```
31 Объявляет — const FText LabelText = NoFavoritesAvailableText.IsEmpty() ? LOCTEXT("ZeroStateFavoritesLabel", "No favorites." ) : NoFavoritesAvailableText;
35 Объявляет — const FSlateIcon SlateIcon = FBuilderIconKeys::Get().ZeroStateFavoritesMedium().GetSlateIcon();
37 Возвращает MakeShared<FZeroStateBuilder>( UE::DisplayBuilders::FLabelAndIconArgs { LabelText, SlateIcon } )
```

<a id="sym-991467"></a>

## FZeroStateBuilderTemplates::Get

Source/Developer/WidgetRegistration/Private/DataVisualization/ZeroStateBuilderTemplates.h, строка 13 · prototype

```
const FZeroStateBuilderTemplates & FZeroStateBuilderTemplates::Get()
```

[Разбор связанной реализации](symbols-0992.md#sym-991464)

<a id="sym-991468"></a>

## FZeroStateBuilderTemplates::GetDefault

Source/Developer/WidgetRegistration/Private/DataVisualization/ZeroStateBuilderTemplates.h, строка 20 · prototype

```
TSharedRef<FZeroStateBuilder> FZeroStateBuilderTemplates::GetDefault(FText DefaultText=FText::GetEmpty ()) const
```

[Разбор связанной реализации](symbols-0992.md#sym-991465)

Комментарий исходника

```
A default Zero state builder which gives a general default icon and text for unavailable items

@param DefaultText the text shown below the icon in the zero state view
```

<a id="sym-991469"></a>

## FZeroStateBuilderTemplates::GetFavorites

Source/Developer/WidgetRegistration/Private/DataVisualization/ZeroStateBuilderTemplates.h, строка 27 · prototype

```
TSharedRef<FZeroStateBuilder> FZeroStateBuilderTemplates::GetFavorites(FText NoFavoritesAvailableText=FText::GetEmpty ()) const
```

[Разбор связанной реализации](symbols-0992.md#sym-991466)

Комментарий исходника

```
A Zero state builder which gives an icon and text for no favorites items available

@param NoFavoritesAvailableText the text shown below the icon in the zero state view
```

<a id="sym-991470"></a>

## FToolkitWidgetStyle::SetActiveToolTitleBorderPadding

Source/Developer/WidgetRegistration/Private/FToolkitWidgetStyle.cpp, строка 6 · function

```
FToolkitWidgetStyle & FToolkitWidgetStyle::SetActiveToolTitleBorderPadding(const FMargin & InActiveToolTitleBorderPadding)
```

Границы Ctags · строки 6–9

```
8 Записывает в ActiveToolTitleBorderPadding значение InActiveToolTitleBorderPadding
8 Возвращает *this
```

<a id="sym-991471"></a>

## FToolkitWidgetStyle::SetToolContextTextBlockPadding

Source/Developer/WidgetRegistration/Private/FToolkitWidgetStyle.cpp, строка 11 · function

```
FToolkitWidgetStyle & FToolkitWidgetStyle::SetToolContextTextBlockPadding(const FMargin & InToolContextTextBlockPadding)
```

Границы Ctags · строки 11–14

```
13 Записывает в ToolContextTextBlockPadding значение InToolContextTextBlockPadding
13 Возвращает *this
```

<a id="sym-991472"></a>

## FToolkitWidgetStyle::SetTitleBackgroundBrush

Source/Developer/WidgetRegistration/Private/FToolkitWidgetStyle.cpp, строка 16 · function

```
FToolkitWidgetStyle & FToolkitWidgetStyle::SetTitleBackgroundBrush(const FSlateBrush & InPaletteTitleBackgroundBrush)
```

Границы Ctags · строки 16–19

```
18 Записывает в TitleBackgroundBrush значение InPaletteTitleBackgroundBrush
18 Возвращает *this
```

<a id="sym-991473"></a>

## FToolkitWidgetStyle::SetToolDetailsBackgroundBrush

Source/Developer/WidgetRegistration/Private/FToolkitWidgetStyle.cpp, строка 21 · function

```
FToolkitWidgetStyle & FToolkitWidgetStyle::SetToolDetailsBackgroundBrush(const FSlateBrush & InToolDetailsBackgroundBrush)
```

Границы Ctags · строки 21–24

```
23 Записывает в ToolDetailsBackgroundBrush значение InToolDetailsBackgroundBrush
23 Возвращает *this
```

<a id="sym-991474"></a>

## FToolkitWidgetStyle::GetDefault

Source/Developer/WidgetRegistration/Private/FToolkitWidgetStyle.cpp, строка 26 · function

```
const FToolkitWidgetStyle & FToolkitWidgetStyle::GetDefault()
```

Границы Ctags · строки 26–30

```
28 Объявляет — static FToolkitWidgetStyle Default;
29 Возвращает Default
```

<a id="sym-991475"></a>

## FToolkitWidgetStyle::GetResources

Source/Developer/WidgetRegistration/Private/FToolkitWidgetStyle.cpp, строка 34 · function

```
void FToolkitWidgetStyle::GetResources(TArray<const FSlateBrush * > & OutBrushes) const
```

Передаёт управление OutBrushes.Add с аргументами &TitleBackgroundBrush. Сам вызов записан как отдельная инструкция.

AST · строки 34–37

```
36 Вызывает OutBrushes.Add(&TitleBackgroundBrush)
```

<a id="sym-991476"></a>

## FToolkitWidgetStyle::SetTitleForegroundColor

Source/Developer/WidgetRegistration/Private/FToolkitWidgetStyle.cpp, строка 39 · function

```
FToolkitWidgetStyle & FToolkitWidgetStyle::SetTitleForegroundColor(const FSlateColor & InTitleForegroundColor)
```

Границы Ctags · строки 39–42

```
41 Записывает в TitleForegroundColor значение InTitleForegroundColor
41 Возвращает *this
```

<a id="sym-991477"></a>

## FToolkitWidgetStyle::SetTitlePadding

Source/Developer/WidgetRegistration/Private/FToolkitWidgetStyle.cpp, строка 44 · function

```
FToolkitWidgetStyle & FToolkitWidgetStyle::SetTitlePadding(const FMargin & InTitlePadding)
```

Границы Ctags · строки 44–47

```
46 Записывает в TitlePadding значение InTitlePadding
46 Возвращает *this
```

<a id="sym-991478"></a>

## FToolkitWidgetStyle::SetTitleFont

Source/Developer/WidgetRegistration/Private/FToolkitWidgetStyle.cpp, строка 49 · function

```
FToolkitWidgetStyle & FToolkitWidgetStyle::SetTitleFont(const FSlateFontInfo & InTitleFont)
```

Границы Ctags · строки 49–52

```
51 Записывает в TitleFont значение InTitleFont
51 Возвращает *this
```

<a id="sym-991479"></a>

## FBuilderCommandCreationManager::FBuilderCommandCreationManager

Source/Developer/WidgetRegistration/Private/Inputs/BuilderCommandCreationManager.cpp, строка 9 · function

```
FBuilderCommandCreationManager::FBuilderCommandCreationManager()
```

AST · строки 9–16

```
10 Инициализирует — : TCommands<FBuilderCommandCreationManager>( TEXT("BuilderCommandCreationManager"), LOCTEXT("BuilderCommandCreationManager", "Dynamic FUI Commands"), NAME_None, "FBuilderCommandCreationManagerStyle")
15 Пустое тело функции.
```

<a id="sym-991480"></a>

## FBuilderCommandCreationManager::RegisterCommands

Source/Developer/WidgetRegistration/Private/Inputs/BuilderCommandCreationManager.cpp, строка 18 · function

```
void FBuilderCommandCreationManager::RegisterCommands()
```

AST · строки 18–28

```
23 Объявляет — static const FName Default{ "Default" };
24 Объявляет — static UE::DisplayBuilders::FBuilderInput Input{};
25 Записывает в Input.Name значение Default
26 Записывает в Input.Label значение FText::FromName(Default)
27 Вызывает RegisterCommandForBuilder( Input )
```

<a id="sym-991481"></a>

## FBuilderCommandCreationManager::RegisterCommandForBuilder

Source/Developer/WidgetRegistration/Private/Inputs/BuilderCommandCreationManager.cpp, строка 30 · function

```
void FBuilderCommandCreationManager::RegisterCommandForBuilder(UE::DisplayBuilders::FBuilderInput & Input) const
```

AST · строки 30–51

```
32 Если (IsRegistered() && !Input.IsNameNone() )
34   Объявляет — const TSharedPtr<FBuilderCommandCreationManager> Commands = GetInstance().Pin();
36   Объявляет — TSharedPtr<FUICommandInfo> NewCommandInfo;
38   Вызывает FUICommandInfo::MakeCommandInfo( Commands->AsShared(), NewCommandInfo, Input.Name, Input.Label, Input.Tooltip, Input.Icon, EUserInterfaceActionType::RadioButton, Input.DefaultChords )
48   Записывает в Input.UICommandInfo значение NewCommandInfo
49   Записывает в Input.ButtonArgs.Command значение NewCommandInfo
50 Операция — ;
```

<a id="sym-991482"></a>

## FBuilderCommandCreationManager::UnregisterCommandForBuilder

Source/Developer/WidgetRegistration/Private/Inputs/BuilderCommandCreationManager.cpp, строка 53 · function

```
void FBuilderCommandCreationManager::UnregisterCommandForBuilder(UE::DisplayBuilders::FBuilderInput & Input) const
```

AST · строки 53–59

```
55 Если ( Input.UICommandInfo.IsValid() )
57   Вызывает FUICommandInfo::UnregisterCommandInfo( GetInstance().Pin().ToSharedRef(), Input.UICommandInfo.ToSharedRef() )
```

<a id="sym-991483"></a>

## FBuilderCommandCreationManager::FBuilderCommandCreationManager

Source/Developer/WidgetRegistration/Private/Inputs/BuilderCommandCreationManager.h, строка 22 · prototype

```
FBuilderCommandCreationManager::FBuilderCommandCreationManager()
```

[Разбор связанной реализации](symbols-0992.md#sym-991479)

Комментарий исходника

```
default constructor
```

<a id="sym-991484"></a>

## FBuilderCommandCreationManager::RegisterCommands

Source/Developer/WidgetRegistration/Private/Inputs/BuilderCommandCreationManager.h, строка 27 · prototype

```
void FBuilderCommandCreationManager::RegisterCommands()
```

[Разбор связанной реализации](symbols-0992.md#sym-991480)

Комментарий исходника

```
Creates the current commands specified in FUICommandInfoArray
```

<a id="sym-991485"></a>

## FBuilderCommandCreationManager::RegisterCommandForBuilder

Source/Developer/WidgetRegistration/Private/Inputs/BuilderCommandCreationManager.h, строка 35 · prototype

```
void FBuilderCommandCreationManager::RegisterCommandForBuilder(UE::DisplayBuilders::FBuilderInput & OutBuilderInput) const
```

[Разбор связанной реализации](symbols-0992.md#sym-991481)

Комментарий исходника

```
Given a FBuilderInput, registers a TSharedPtr<FUICommandInfo> which can be used to create Slate 
toolbars, menus, and other command-centric objects and initializes the Command information for the FBuilderInput 

@param OutBuilderInput the FBuilderInput for which to register and initialize the related TSharedPtr<FUICommandInfo>
```

<a id="sym-991486"></a>

## FBuilderCommandCreationManager::UnregisterCommandForBuilder

Source/Developer/WidgetRegistration/Private/Inputs/BuilderCommandCreationManager.h, строка 42 · prototype

```
void FBuilderCommandCreationManager::UnregisterCommandForBuilder(UE::DisplayBuilders::FBuilderInput & OutBuilderInput) const
```

[Разбор связанной реализации](symbols-0992.md#sym-991482)

Комментарий исходника

```
Given a FBuilderInput, unregisters and tears down the related TSharedPtr<FUICommandInfo> 

@param OutBuilderInput the FBuilderInput for which to unregister and tear down TSharedPtr<FUICommandInfo>
```

<a id="sym-991487"></a>

## FBuilderInputManager::Get

Source/Developer/WidgetRegistration/Private/Inputs/BuilderInputManager.cpp, строка 7 · function

```
FBuilderInputManager & FBuilderInputManager::Get()
```

Границы Ctags · строки 7–11

```
9 Объявляет — static FBuilderInputManager Manager;
10 Возвращает Manager
```

<a id="sym-991488"></a>

## FBuilderInputManager::Initialize

Source/Developer/WidgetRegistration/Private/Inputs/BuilderInputManager.cpp, строка 13 · function

```
void FBuilderInputManager::Initialize()
```

Передаёт управление FBuilderCommandCreationManager::Register без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 13–16

```
15 Вызывает FBuilderCommandCreationManager::Register()
```

<a id="sym-991489"></a>

## FBuilderInputManager::Shutdown

Source/Developer/WidgetRegistration/Private/Inputs/BuilderInputManager.cpp, строка 18 · function

```
void FBuilderInputManager::Shutdown()
```

Передаёт управление FBuilderCommandCreationManager::Unregister без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 18–21

```
20 Вызывает FBuilderCommandCreationManager::Unregister()
```

<a id="sym-991490"></a>

## FBuilderInputManager::GetCommandManager

Source/Developer/WidgetRegistration/Private/Inputs/BuilderInputManager.cpp, строка 23 · function

```
const FBuilderCommandCreationManager & FBuilderInputManager::GetCommandManager()
```

Границы Ctags · строки 23–27

```
25 Объявляет — static const FBuilderCommandCreationManager& CommandManager = FBuilderCommandCreationManager::Get();
26 Возвращает CommandManager
```

<a id="sym-991491"></a>

## FBuilderInputManager::Get

Source/Developer/WidgetRegistration/Private/Inputs/BuilderInputManager.h, строка 24 · prototype

```
FBuilderInputManager & FBuilderInputManager::Get()
```

[Разбор связанной реализации](symbols-0992.md#sym-991487)

Комментарий исходника

```
Gets the singleton instance of FBuilderInputManager
```

<a id="sym-991492"></a>

## FBuilderInputManager::Initialize

Source/Developer/WidgetRegistration/Private/Inputs/BuilderInputManager.h, строка 29 · prototype

```
void FBuilderInputManager::Initialize()
```

[Разбор связанной реализации](symbols-0992.md#sym-991488)

Комментарий исходника

```
Registers and initializes the Command binding context.
```

<a id="sym-991493"></a>

## FBuilderInputManager::Shutdown

Source/Developer/WidgetRegistration/Private/Inputs/BuilderInputManager.h, строка 34 · prototype

```
void FBuilderInputManager::Shutdown()
```

[Разбор связанной реализации](symbols-0992.md#sym-991489)

Комментарий исходника

```
Unregisters the Command context.
```

<a id="sym-991494"></a>

## FBuilderInputManager::GetCommandManager

Source/Developer/WidgetRegistration/Private/Inputs/BuilderInputManager.h, строка 39 · prototype

```
const FBuilderCommandCreationManager & FBuilderInputManager::GetCommandManager()
```

[Разбор связанной реализации](symbols-0992.md#sym-991490)

Комментарий исходника

```
@return the Command manager for Builders
```

<a id="sym-991495"></a>

## FCategoryDrivenContentBuilder::GetFavorites

Source/Developer/WidgetRegistration/Private/Layout/CategoryDrivenContentBuilder.cpp, строка 21 · function

```
const TArray<FName> & FCategoryDrivenContentBuilder::GetFavorites() const
```

Границы Ctags · строки 21–24

```
23 Возвращает Favorites
```

<a id="sym-991496"></a>

## FCategoryDrivenContentBuilder::CreateFavoritesContextMenu

Source/Developer/WidgetRegistration/Private/Layout/CategoryDrivenContentBuilder.cpp, строка 26 · function

```
TSharedRef<SWidget> FCategoryDrivenContentBuilder::CreateFavoritesContextMenu(FString FavoritesItemName)
```

AST · строки 26–41

```
28 Объявляет — bool bInShouldCloseWindowAfterMenuSelection = true;
29 Объявляет — TSharedPtr< const FUICommandList > InCommandList;
31 Объявляет — FMenuBuilder MenuBuilder(bInShouldCloseWindowAfterMenuSelection, InCommandList);
33 Объявляет — const FText ItemText = Favorites.Contains( FavoritesItemName ) ? LOCTEXT("CategoryDrivenContentBuilder_RemoveFromFavorites", "Remove from Favorites") : LOCTEXT("CategoryDrivenContentBuilder_AddToFavorites", "Add to Favorites");
37 Объявляет — const FUIAction ItemAction(FExecuteAction::CreateSP( this, &FCategoryDrivenContentBuilder::ToggleFavorite, FName( FavoritesItemName ) ) );
38 Вызывает MenuBuilder.AddMenuEntry(ItemText, ItemText, FSlateIcon(), ItemAction)
40 Возвращает MenuBuilder.MakeWidget()
```

<a id="sym-991497"></a>

## FCategoryDrivenContentBuilder::CreateShowCategoryLabelsContextMenu

Source/Developer/WidgetRegistration/Private/Layout/CategoryDrivenContentBuilder.cpp, строка 43 · function

```
TSharedRef<SWidget> FCategoryDrivenContentBuilder::CreateShowCategoryLabelsContextMenu()
```

AST · строки 43–58

```
45 Объявляет — const bool bInShouldCloseWindowAfterMenuSelection = true;
46 Объявляет — const TSharedPtr< const FUICommandList > CommandList = nullptr;
48 Объявляет — FMenuBuilder MenuBuilder(bInShouldCloseWindowAfterMenuSelection, CommandList);
50 Объявляет — const FText ItemText = CategoryButtonLabelVisibility.IsVisible() ? LOCTEXT("CategoryDrivenContentBuilder_HideLabels", "Hide Labels") : LOCTEXT("CategoryDrivenContentBuilder_ShowLabels", "Show Labels");
54 Объявляет — const FUIAction ItemAction(FExecuteAction::CreateSP(this, &FCategoryDrivenContentBuilder::ToggleShowLabels));
55 Вызывает MenuBuilder.AddMenuEntry(ItemText, ItemText, FSlateIcon(), ItemAction)
57 Возвращает MenuBuilder.MakeWidget()
```

<a id="sym-991498"></a>

## FCategoryDrivenContentBuilder::FCategoryDrivenContentBuilder

Source/Developer/WidgetRegistration/Private/Layout/CategoryDrivenContentBuilder.cpp, строка 60 · function

```
FCategoryDrivenContentBuilder::FCategoryDrivenContentBuilder(FCategoryDrivenContentBuilderArgs & Args)
```

AST · строки 60–72

```
60 Инициализирует — : FCategoryDrivenContentBuilderBase(Args ) , FavoritesCategoryName( Args.FavoritesCommandName ) , CategoryLabel( Args.CategoryLabel ) , TitleContainer( nullptr ) , bIsFilledWithWidget( false ) , bShowNoCategorySelection( false )
68 Записывает в Favorites значение UBuilderPersistenceManager::Get()->GetFavoritesNames( BuilderKey )
69 Объявляет — const bool bCategoryButtonLabelVisibilityBool = UBuilderPersistenceManager::Get()->GetShowButtonLabels( BuilderKey, CategoryButtonLabelVisibility.IsVisible() );
70 Записывает в CategoryButtonLabelVisibility значение bCategoryButtonLabelVisibilityBool ? EVisibility::Visible : EVisibility::Collapsed
71 Записывает в ActiveCategoryName значение Args.ActiveCategoryName
```

<a id="sym-991499"></a>

## FCategoryDrivenContentBuilder::~FCategoryDrivenContentBuilder

Source/Developer/WidgetRegistration/Private/Layout/CategoryDrivenContentBuilder.cpp, строка 74 · function

```
FCategoryDrivenContentBuilder::~FCategoryDrivenContentBuilder()
```

Передаёт управление UpdateContentForCategoryDelegate.Unbind без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 74–77

```
76 Вызывает UpdateContentForCategoryDelegate.Unbind()
```

<a id="sym-991500"></a>

## FCategoryDrivenContentBuilder::UpdateContentForCategory

Source/Developer/WidgetRegistration/Private/Layout/CategoryDrivenContentBuilder.cpp, строка 79 · function

```
void FCategoryDrivenContentBuilder::UpdateContentForCategory(FName InActiveCategoryName,FText InActiveCategoryText)
```

AST · строки 79–87

```
81 Записывает в bShowNoCategorySelection значение false
82 Вызывает ChildBuilderArray.Empty()
84 Записывает в ActiveCategoryName значение InActiveCategoryName
86 Вызывает UpdateWidget()
```

<a id="sym-991501"></a>

## FCategoryDrivenContentBuilder::ToggleFavorite

Source/Developer/WidgetRegistration/Private/Layout/CategoryDrivenContentBuilder.cpp, строка 89 · function

```
void FCategoryDrivenContentBuilder::ToggleFavorite(FName InFavoriteCommandName)
```

AST · строки 89–102

```
91 Если ( Favorites.Contains( InFavoriteCommandName ) )
93   Вызывает Favorites.Remove( InFavoriteCommandName )
95 Иначе
97   Вызывает Favorites.Add( InFavoriteCommandName )
100 Вызывает UBuilderPersistenceManager::Get()->PersistFavoritesNames( BuilderKey, Favorites )
101 Вызывает UpdateWidget()
```

<a id="sym-991502"></a>

## FCategoryDrivenContentBuilder::ToggleShowLabels

Source/Developer/WidgetRegistration/Private/Layout/CategoryDrivenContentBuilder.cpp, строка 104 · function

```
void FCategoryDrivenContentBuilder::ToggleShowLabels()
```

AST · строки 104–113

```
106 Записывает в CategoryButtonLabelVisibility значение CategoryButtonLabelVisibility.IsVisible() ? EVisibility::Collapsed : EVisibility::Visible
107 Вызывает UBuilderPersistenceManager::Get()->PersistShowButtonLabels( BuilderKey, CategoryButtonLabelVisibility.IsVisible() )
109 Объявляет — const bool bShowReinitialize = true;
110 Вызывает RefreshCategoryToolbarWidget( bShowReinitialize )
111 Вызывает InitializeCategoryButtons()
112 Вызывает CreateWidget()
```

<a id="sym-991503"></a>

## FCategoryDrivenContentBuilder::AddFavorite

Source/Developer/WidgetRegistration/Private/Layout/CategoryDrivenContentBuilder.cpp, строка 115 · function

```
void FCategoryDrivenContentBuilder::AddFavorite(FName InFavoriteCommandName)
```

AST · строки 115–121

```
117 Если ( !Favorites.Contains( InFavoriteCommandName ) )
119   Вызывает ToggleFavorite( InFavoriteCommandName )
```

<a id="sym-991504"></a>

## FCategoryDrivenContentBuilder::AddBuilder

Source/Developer/WidgetRegistration/Private/Layout/CategoryDrivenContentBuilder.cpp, строка 123 · function

```
void FCategoryDrivenContentBuilder::AddBuilder(TSharedRef<SWidget> Widget)
```

AST · строки 123–127

```
125 Записывает в bIsFilledWithWidget значение false
126 Вызывает ChildBuilderArray.Add( MakeShared<FSlateBuilder>( Widget ) )
```

<a id="sym-991505"></a>

## FCategoryDrivenContentBuilder::FillWithBuilder

Source/Developer/WidgetRegistration/Private/Layout/CategoryDrivenContentBuilder.cpp, строка 129 · function

```
void FCategoryDrivenContentBuilder::FillWithBuilder(TSharedRef<SWidget> Widget)
```

AST · строки 129–134

```
131 Вызывает ChildBuilderArray.Empty()
132 Вызывает ChildBuilderArray.Add( MakeShared<FSlateBuilder>( Widget ) )
133 Записывает в bIsFilledWithWidget значение true
```

<a id="sym-991506"></a>

## FCategoryDrivenContentBuilder::ClearCategoryContent

Source/Developer/WidgetRegistration/Private/Layout/CategoryDrivenContentBuilder.cpp, строка 136 · function

```
void FCategoryDrivenContentBuilder::ClearCategoryContent()
```

AST · строки 136–140

```
138 Вызывает MainContentVerticalBox->ClearChildren()
139 Вызывает ChildBuilderArray.Empty()
```

<a id="sym-991507"></a>

## FCategoryDrivenContentBuilder::InitializeCategoryToolbar

Source/Developer/WidgetRegistration/Private/Layout/CategoryDrivenContentBuilder.cpp, строка 142 · function

```
void FCategoryDrivenContentBuilder::InitializeCategoryToolbar()
```

AST · строки 142–176

```
144 Если (!LoadPaletteToolBarBuilder)
146   Завершает вызов без значения
149 Вызывает LoadPaletteToolBarBuilder->SetLabelVisibility(CategoryButtonLabelVisibility)
151 Перебор — for ( TTuple<FName, UE::DisplayBuilders::FBuilderInput> Pair : CategoryNameToBuilderInputMap )
153   Объявляет — FButtonArgs ButtonArgs = Pair.Value.ButtonArgs;
154   Объявляет — const TSharedPtr<const FUICommandInfo> Command = ButtonArgs.Command;
155   Объявляет — const FName CommandName = Command->GetCommandName();
156   Вызывает ButtonArgs.OnGetMenuContent.BindSP(this, &FCategoryDrivenContentBuilder::CreateShowCategoryLabelsContextMenu )
158   Вызывает LoadToolPaletteCommandList->MapAction( Command, FExecuteAction::CreateSP(this, &FCategoryDrivenContentBuilder::UpdateContentForCategory, CommandName, Command->GetLabel() ), FCanExecuteAction::CreateLambda([] { return true; }), FGetActionCheckState::CreateLambda([this, CommandName] () { if ( !bShowNoCategorySelection ) { return ActiveCategoryName == CommandName ? ECheckBoxState::Checked : ECheckBoxState::Unchecked; } return ECheckBoxState::Unchecked; } ) )
174   Вызывает LoadPaletteToolBarBuilder->AddToolBarButton( ButtonArgs )
```

<a id="sym-991508"></a>

## FCategoryDrivenContentBuilder::InitializeCategoryToolbar::__anon9386d8f80102

Source/Developer/WidgetRegistration/Private/Layout/CategoryDrivenContentBuilder.cpp, строка 162 · function

```
FCategoryDrivenContentBuilder::InitializeCategoryToolbar::__anon9386d8f80102
```

Лямбда AST · строки 162–162

```
162 Захват лямбды — []
162 Возвращает true
```

<a id="sym-991509"></a>

## FCategoryDrivenContentBuilder::InitializeCategoryToolbar::__anon9386d8f80202

Source/Developer/WidgetRegistration/Private/Layout/CategoryDrivenContentBuilder.cpp, строка 164 · function

```
FCategoryDrivenContentBuilder::InitializeCategoryToolbar::__anon9386d8f80202()
```

Лямбда AST · строки 164–170

```
163 Захват лямбды — [this, CommandName]
165 Если ( !bShowNoCategorySelection )
167   Возвращает ActiveCategoryName == CommandName ? ECheckBoxState::Checked : ECheckBoxState::Unchecked
169 Возвращает ECheckBoxState::Unchecked
```

<a id="sym-991510"></a>

## FCategoryDrivenContentBuilder::GenerateWidget

Source/Developer/WidgetRegistration/Private/Layout/CategoryDrivenContentBuilder.cpp, строка 178 · function

```
TSharedPtr<SWidget> FCategoryDrivenContentBuilder::GenerateWidget()
```

AST · строки 178–188

```
180 Объявляет — TSharedRef<SWidget> Widget = FCategoryDrivenContentBuilderBase::GenerateWidget().ToSharedRef();
182 Если ( !ActiveCategoryName.IsNone() )
184   Вызывает UpdateContentForCategory( ActiveCategoryName )
187 Возвращает Widget
```

<a id="sym-991511"></a>

## FCategoryDrivenContentBuilder::UpdateWidget

Source/Developer/WidgetRegistration/Private/Layout/CategoryDrivenContentBuilder.cpp, строка 190 · function

```
void FCategoryDrivenContentBuilder::UpdateWidget()
```

AST · строки 190–261

```
192 Если ( !CategoryNameToBuilderInputMap.IsEmpty() )
194   Записывает в CategoryLabel значение FText::GetEmpty()
196   Если ( const UE::DisplayBuilders::FBuilderInput* Input = CategoryNameToBuilderInputMap.Find( ActiveCategoryName ) )
198     Записывает в CategoryLabel значение (*Input).Label
200     Если ( LoadPaletteToolBarBuilder && !bShowNoCategorySelection )
202       Вызывает LoadPaletteToolBarBuilder->SetLastSelectedCommandIndex( (*Input).Index )
206   Объявляет — FName Name = bShowNoCategorySelection ? NAME_None : ActiveCategoryName;
207   Объявляет — FText Text = bShowNoCategorySelection ? FText::GetEmpty() : CategoryLabel;
208   Вызывает UpdateContentForCategoryDelegate.ExecuteIfBound( Name, Text )
209   Объявляет — FSimpleTitleContainerArgs Args{ CategoryLabel };
210   Записывает в Args.bIsHeaderHiddenOnCreate значение bShowNoCategorySelection
211   Объявляет — TSharedPtr<FZeroStateBuilder> ZeroStateBuilder;
213   Записывает в TitleContainer значение MakeShared<FSimpleTitleContainer>( Args )
214   Объявляет — bool bIsFavoritesCategory = ActiveCategoryName == FavoritesCategoryName;
216   Если ( bIsFilledWithWidget && ChildBuilderArray.Num() == 1 )
218     Вызывает TitleContainer->SetBody( ChildBuilderArray[0] )
220   Иначе
220     Если ( !ChildBuilderArray.IsEmpty() )
222       Если ( !ColumnWrappingContainer.IsValid() )
224         Записывает в ColumnWrappingContainer значение FColumnWrappingContainerTemplates::Get().GetBestFitColumnsWithSmallCells()
227       Вызывает ColumnWrappingContainer->SetBuilders( ChildBuilderArray )
228       Вызывает TitleContainer->SetBody ( ColumnWrappingContainer->GenerateWidgetSharedRef() )
233     Иначе
235       Записывает в ZeroStateBuilder значение bIsFavoritesCategory ? FZeroStateBuilderTemplates::Get().GetFavorites( LOCTEXT("CategoryDrivenContentBuilder_NoFavoritesYet", "No favorites yet.\n\n To create favorites, right-click on items from other categories and add them to the Favorites.")) : FZeroStateBuilderTemplates::Get().GetDefault( LOCTEXT("CategoryDrivenContentBuilder_NoActorsMatchSearch", "No actors match your search."))
245   Объявляет — const bool bIsZeroState = ZeroStateBuilder.IsValid();
247   Вызывает MainContentVerticalBox->ClearChildren()
248   Операция — MainContentVerticalBox->AddSlot() .FillHeight(1.0f) .VAlign(VAlign_Fill) .HAlign( bIsZeroState ? HAlign_Center : HAlign_Fill ) [ bIsZeroState ? SNew(SBox) [ ZeroStateBuilder->GenerateWidgetSharedRef() ]: TitleContainer->GenerateWidgetSharedRef() ]
```

<a id="sym-991512"></a>

## FCategoryDrivenContentBuilder::SetShowNoCategorySelection

Source/Developer/WidgetRegistration/Private/Layout/CategoryDrivenContentBuilder.cpp, строка 263 · function

```
void FCategoryDrivenContentBuilder::SetShowNoCategorySelection(bool bInShowNoCategorySelection)
```

AST · строки 263–279

```
265 Если (bShowNoCategorySelection != bInShowNoCategorySelection)
267   Записывает в bShowNoCategorySelection значение bInShowNoCategorySelection
268   Объявляет — const UE::DisplayBuilders::FBuilderInput* Input = CategoryNameToBuilderInputMap.Find( ActiveCategoryName );
270   Если ( bShowNoCategorySelection )
272     Вызывает LoadPaletteToolBarBuilder->SetLastSelectedCommandIndex( INDEX_NONE )
274   Иначе
274     Если ( Input != nullptr)
276       Вызывает LoadPaletteToolBarBuilder->SetLastSelectedCommandIndex( (*Input).Index )
```

<a id="sym-991513"></a>

## FCategoryDrivenContentBuilder::InitializeCategoryButtons

Source/Developer/WidgetRegistration/Private/Layout/CategoryDrivenContentBuilder.cpp, строка 281 · function

```
void FCategoryDrivenContentBuilder::InitializeCategoryButtons(TArray<UE::DisplayBuilders::FBuilderInput> InBuilderInputArray)
```

AST · строки 281–285

```
283 Записывает в BuilderInputArray значение InBuilderInputArray
284 Вызывает InitializeCategoryButtons()
```

<a id="sym-991514"></a>

## FCategoryDrivenContentBuilder::InitializeCategoryButtons

Source/Developer/WidgetRegistration/Private/Layout/CategoryDrivenContentBuilder.cpp, строка 287 · function

```
void FCategoryDrivenContentBuilder::InitializeCategoryButtons()
```

AST · строки 287–314

```
289 Вызывает CategoryNameToBuilderInputMap.Empty()
291 Цикл — for ( int32 Index = 0; Index < BuilderInputArray.Num(); Index++ )
293   Объявляет — UE::DisplayBuilders::FBuilderInput& BuilderInput = BuilderInputArray[Index];
294   Записывает в BuilderInput.Index значение Index
296   Если ( BuilderInput.Name == FavoritesCategoryName && GetDecoratedButtonDelegate.IsBound() )
298     Записывает в BuilderInput.ButtonArgs.GetDecoratedButtonDelegate значение GetDecoratedButtonDelegate
299     Записывает в BuilderInput.ButtonArgs.IconOverride значение FSlateIcon(FAppStyle::Get().GetStyleSetName(), "Icons.Favorites.Small")
301   Вызывает CategoryNameToBuilderInputMap.Add( BuilderInput.Name, BuilderInput )
304 Объявляет — constexpr bool bForceSmallIcons = true;
306 Записывает в LoadToolPaletteCommandList значение MakeShared<FUICommandList>()
307 Записывает в LoadPaletteToolBarBuilder значение MakeShared<FVerticalToolBarBuilder>(LoadToolPaletteCommandList, FMultiBoxCustomization::None, TSharedPtr<FExtender>(), bForceSmallIcons)
309 Объявляет — const FName StyleName = GetCategoryToolBarStyleName();
310 Вызывает LoadPaletteToolBarBuilder->SetStyle(&FAppStyle::Get(), StyleName )
311 Вызывает LoadPaletteToolBarBuilder->SetLabelVisibility( CategoryButtonLabelVisibility )
313 Вызывает InitializeCategoryToolbar()
```

<a id="sym-991515"></a>

## FCategoryDrivenContentBuilderBase::FCategoryDrivenContentBuilderBase

Source/Developer/WidgetRegistration/Private/Layout/CategoryDrivenContentBuilderBase.cpp, строка 25 · function

```
FCategoryDrivenContentBuilderBase::FCategoryDrivenContentBuilderBase(FName InBuilderName)
```

AST · строки 25–30

```
25 Инициализирует — : FToolElementRegistrationArgs( InBuilderName ) , CategoryReclickBehavior( ECategoryReclickBehavior::NoEffect) , BuilderName( InBuilderName )
29 Пустое тело функции.
```

<a id="sym-991516"></a>

## FCategoryDrivenContentBuilderBase::FCategoryDrivenContentBuilderBase

Source/Developer/WidgetRegistration/Private/Layout/CategoryDrivenContentBuilderBase.cpp, строка 32 · function

```
FCategoryDrivenContentBuilderBase::FCategoryDrivenContentBuilderBase(FCategoryDrivenContentBuilderArgs & Args)
```

AST · строки 32–39

```
32 Инициализирует — : FToolElementRegistrationArgs( Args.Key ) , GetDecoratedButtonDelegate( Args.GetDecoratedButtonDelegate ) , CategoryReclickBehavior( Args.CategoryReclickBehavior ) , BuilderName(Args.BuilderName) , ActiveCategoryName( Args.ActiveCategoryName )
38 Пустое тело функции.
```

<a id="sym-991517"></a>

## FCategoryDrivenContentBuilderBase::~FCategoryDrivenContentBuilderBase

Source/Developer/WidgetRegistration/Private/Layout/CategoryDrivenContentBuilderBase.cpp, строка 41 · function

```
FCategoryDrivenContentBuilderBase::~FCategoryDrivenContentBuilderBase()
```

AST · строки 41–47

```
43 Если (VerticalToolbarElement.IsValid())
45   Вызывает ToolRegistry.UnregisterElement(VerticalToolbarElement.ToSharedRef())
```

<a id="sym-991518"></a>

## FCategoryDrivenContentBuilderBase::GetLoadPaletteToolbar

Source/Developer/WidgetRegistration/Private/Layout/CategoryDrivenContentBuilderBase.cpp, строка 49 · function

```
TSharedPtr<FToolBarBuilder> FCategoryDrivenContentBuilderBase::GetLoadPaletteToolbar()
```

AST · строки 49–52

```
51 Возвращает LoadPaletteToolBarBuilder
```

<a id="sym-991519"></a>

## FCategoryDrivenContentBuilderBase::InitCategoryToolbarContainerWidget

Source/Developer/WidgetRegistration/Private/Layout/CategoryDrivenContentBuilderBase.cpp, строка 54 · function

```
void FCategoryDrivenContentBuilderBase::InitCategoryToolbarContainerWidget()
```

AST · строки 54–83

```
56 Если (!CategoryToolbarVBox.IsValid())
58   Записывает в CategoryToolbarVBox значение SNew(SVerticalBox) .Visibility(CategoryToolbarVisibility)
61 Иначе
63   Вызывает CategoryToolbarVBox->ClearChildren()
64   Вызывает CategoryToolbarVBox->SetVisibility(CategoryToolbarVisibility)
67 Объявляет — float ToolbarBoxWidth = UE::CategoryDrivenContentBuilderBase::Private::UnlabelledButtonToolbarButtonWidth;
69 Если ( CategoryButtonLabelVisibility.IsVisible() )
71   Записывает в ToolbarBoxWidth значение UE::CategoryDrivenContentBuilderBase::Private::LabelledButtonToolbarButtonWidth
74 Операция — CategoryToolbarVBox->AddSlot() .Padding(0.f) [ SNew(SBox) .WidthOverride( ToolbarBoxWidth ) [ CreateToolbarWidget() ] ]
```

<a id="sym-991520"></a>

## FCategoryDrivenContentBuilderBase::RefreshCategoryToolbarWidget

Source/Developer/WidgetRegistration/Private/Layout/CategoryDrivenContentBuilderBase.cpp, строка 85 · function

```
void FCategoryDrivenContentBuilderBase::RefreshCategoryToolbarWidget(bool bShouldReinitialize)
```

AST · строки 85–113

```
87 Если ( !LoadPaletteToolBarBuilder.IsValid() )
89   Завершает вызов без значения
91 Объявляет — FToolElementRegistrationKey ElementKey = FToolElementRegistrationKey(BuilderName, EToolElement::Toolbar);
92 Записывает в VerticalToolbarElement значение ToolRegistry.GetToolElementSP(ElementKey)
93 Вызывает LoadPaletteToolBarBuilder->SetLabelVisibility( CategoryButtonLabelVisibility )
94 Объявляет — const TSharedRef<FToolbarRegistrationArgs> VerticalToolbarRegistrationArgs = MakeShareable<FToolbarRegistrationArgs>( new FToolbarRegistrationArgs(LoadPaletteToolBarBuilder.ToSharedRef()));
97 Если (VerticalToolbarElement.IsValid() && bShouldReinitialize)
99   Вызывает ToolRegistry.UnregisterElement(VerticalToolbarElement.ToSharedRef())
100   Записывает в VerticalToolbarElement значение nullptr
103 Если (!VerticalToolbarElement.IsValid() || bShouldReinitialize)
105   Записывает в VerticalToolbarElement значение MakeShareable(new FToolElement (BuilderName, VerticalToolbarRegistrationArgs))
108   Вызывает ToolRegistry.RegisterElement(VerticalToolbarElement.ToSharedRef())
111 Вызывает VerticalToolbarElement->SetRegistrationArgs(VerticalToolbarRegistrationArgs)
112 Вызывает InitCategoryToolbarContainerWidget()
```

<a id="sym-991521"></a>

## FCategoryDrivenContentBuilderBase::GenerateWidget

Source/Developer/WidgetRegistration/Private/Layout/CategoryDrivenContentBuilderBase.cpp, строка 115 · function

```
TSharedPtr<SWidget> FCategoryDrivenContentBuilderBase::GenerateWidget()
```

AST · строки 115–126

```
117 Если ( !LoadPaletteToolBarBuilder.IsValid() )
119   Возвращает SNullWidget::NullWidget
121 Если (!ToolkitWidgetContainerVBox )
123   Вызывает CreateWidget()
125 Возвращает ToolkitWidgetContainerVBox.ToSharedRef()
```

<a id="sym-991522"></a>

## FCategoryDrivenContentBuilderBase::CreateWidget

Source/Developer/WidgetRegistration/Private/Layout/CategoryDrivenContentBuilderBase.cpp, строка 129 · function

```
void FCategoryDrivenContentBuilderBase::CreateWidget()
```

AST с фрагментами · строки 129–179

```
131 Записывает в MainContentVerticalBox значение MainContentVerticalBox.IsValid() ? MainContentVerticalBox : SNew(SVerticalBox)
132 Вызывает MainContentVerticalBox->ClearChildren()
133 Вызывает RefreshCategoryToolbarWidget()
134 Вызывает UpdateContentForCategory( ActiveCategoryName )
137 Записывает в ToolkitWidgetContainerVBox значение SNew(SVerticalBox) + SVerticalBox::Slot().AutoHeight() [ *FSeparatorTemplates::SmallHorizontalPanelNoBorder() ] + SVerticalBox::Slot().AutoHeight() [ *FSeparatorTemplates::SmallHorizontalBackgroundNoBorder() ]
141 Объявляет — TSharedPtr<SWidget> MainSplitter = SNew(SSplitter) .PhysicalSplitterHandleSize(2.0f) + SSplitter::Slot() .Resizable(false) .SizeRule(SSplitter::SizeToContent) [ #if UE_SLATE_WITH_DYNAMIC_INVALIDATION SNew(SInvalidationPanel) .UseDynamicInvalidation(true) [ #endif CategoryToolbarVBox.ToSharedRef() #if UE_SLATE_WITH_DYNAMIC_INVALIDATION ] #endif ] + SSplitter::Slot() .SizeRule(SSplitter::FractionOfParent) [ #if UE_SLATE_WITH_DYNAMIC_INVALIDATION SNew(SInvalidationPanel) .UseDynamicInvalidation(true) [ #endif MainContentVerticalBox->AsShared() #if UE_SLATE_WITH_DYNAMIC_INVALIDATION ] #endif ];
173 Операция — ToolkitWidgetContainerVBox->AddSlot() .VAlign(VAlign_Fill) .FillHeight(1) [ MainSplitter->AsShared() ]
```

<a id="sym-991523"></a>

## FCategoryDrivenContentBuilderArgs::FCategoryDrivenContentBuilderArgs

Source/Developer/WidgetRegistration/Private/Layout/CategoryDrivenContentBuilderBase.cpp, строка 181 · function

```
FCategoryDrivenContentBuilderArgs::FCategoryDrivenContentBuilderArgs(FName InBuilderName,const UE::DisplayBuilders::FBuilderKey & InKey)
```

AST · строки 181–192

```
183 Инициализирует — : Key( InKey ) , BuilderName( InBuilderName ) , bShowCategoryButtonLabels(false) , CategoryReclickBehavior(FCategoryDrivenContentBuilderBase::ECategoryReclickBehavior::NoEffect) , FavoritesCommandName( NAME_None ) , CategoryLabel( FText::GetEmpty() ) , ActiveCategoryName( NAME_None )
191 Пустое тело функции.
```

<a id="sym-991524"></a>

## FCategoryDrivenContentBuilderBase::SetCategoryButtonLabelVisibility

Source/Developer/WidgetRegistration/Private/Layout/CategoryDrivenContentBuilderBase.cpp, строка 194 · function

```
void FCategoryDrivenContentBuilderBase::SetCategoryButtonLabelVisibility(EVisibility Visibility)
```

AST · строки 194–198

```
196 Записывает в CategoryButtonLabelVisibility значение Visibility
197 Вызывает InitializeCategoryToolbar()
```

<a id="sym-991525"></a>

## FCategoryDrivenContentBuilderBase::SetCategoryButtonLabelVisibility

Source/Developer/WidgetRegistration/Private/Layout/CategoryDrivenContentBuilderBase.cpp, строка 200 · function

```
void FCategoryDrivenContentBuilderBase::SetCategoryButtonLabelVisibility(bool bIsCategoryButtonLabelVisible)
```

Передаёт управление SetCategoryButtonLabelVisibility с аргументами bIsCategoryButtonLabelVisible ? EVisibility::Visible : EVisibility::Collapsed. Сам вызов записан как отдельная инструкция.

AST · строки 200–203

```
202 Вызывает SetCategoryButtonLabelVisibility(bIsCategoryButtonLabelVisible ? EVisibility::Visible : EVisibility::Collapsed)
```

<a id="sym-991526"></a>

## FCategoryDrivenContentBuilderBase::CreateToolbarWidget

Source/Developer/WidgetRegistration/Private/Layout/CategoryDrivenContentBuilderBase.cpp, строка 206 · function

```
TSharedRef<SWidget> FCategoryDrivenContentBuilderBase::CreateToolbarWidget() const
```

AST · строки 206–209

```
208 Возвращает ToolRegistry.GenerateWidget(VerticalToolbarElement.ToSharedRef())
```

<a id="sym-991527"></a>

## FCategoryDrivenContentBuilderBase::GetCategoryToolBarStyleName

Source/Developer/WidgetRegistration/Private/Layout/CategoryDrivenContentBuilderBase.cpp, строка 212 · function

```
FName FCategoryDrivenContentBuilderBase::GetCategoryToolBarStyleName() const
```

AST · строки 212–217

```
214 Возвращает CategoryButtonLabelVisibility.IsVisible() ? "CategoryDrivenContentBuilderToolbarWithLabels" : "CategoryDrivenContentBuilderToolbarWithoutLabels"
```

<a id="sym-991528"></a>

## FColumnWrappingContainerArgs::FColumnWrappingContainerArgs

Source/Developer/WidgetRegistration/Private/Layout/Containers/ColumnWrappingContainer.cpp, строка 11 · function

```
FColumnWrappingContainerArgs::FColumnWrappingContainerArgs(float InCellHeight,int32 InNumColumnsOverride,FName InIdentifier)
```

AST · строки 11–16

```
11 Инициализирует — : FWidgetContainerArgs( InIdentifier ) , NumColumns( InNumColumnsOverride ) , CellHeight( InCellHeight )
15 Пустое тело функции.
```

<a id="sym-991529"></a>

## FColumnWrappingContainer::FColumnWrappingContainer

Source/Developer/WidgetRegistration/Private/Layout/Containers/ColumnWrappingContainer.cpp, строка 18 · function

```
FColumnWrappingContainer::FColumnWrappingContainer(FColumnWrappingContainerArgs && Args)
```

AST · строки 18–24

```
18 Инициализирует — : FWidgetContainer ( Args ) , NumColumns( Args.NumColumns ) , CellHeight( Args.CellHeight )
23 Вызывает Initialize()
```

<a id="sym-991530"></a>

## FColumnWrappingContainer::FColumnWrappingContainer

Source/Developer/WidgetRegistration/Private/Layout/Containers/ColumnWrappingContainer.cpp, строка 26 · function

```
FColumnWrappingContainer::FColumnWrappingContainer(const FColumnWrappingContainerArgs & Args)
```

AST · строки 26–32

```
26 Инициализирует — : FWidgetContainer ( Args ) , NumColumns( Args.NumColumns ) , CellHeight( Args.CellHeight )
31 Вызывает Initialize()
```

<a id="sym-991531"></a>

## FColumnWrappingContainer::SetNumColumns

Source/Developer/WidgetRegistration/Private/Layout/Containers/ColumnWrappingContainer.cpp, строка 34 · function

```
FColumnWrappingContainer & FColumnWrappingContainer::SetNumColumns(const int32 & InNumColumns)
```

Границы Ctags · строки 34–39

```
36 Записывает в NumColumns значение InNumColumns
37 Вызывает UniformWrapPanel->SetNumColumnsOverride( NumColumns )
38 Возвращает *this
```

<a id="sym-991532"></a>

## FColumnWrappingContainer::Empty

Source/Developer/WidgetRegistration/Private/Layout/Containers/ColumnWrappingContainer.cpp, строка 41 · function

```
void FColumnWrappingContainer::Empty()
```

AST · строки 41–45

```
43 Вызывает FWidgetContainer::Empty()
44 Вызывает UniformWrapPanel->ClearChildren()
```

<a id="sym-991533"></a>

## FColumnWrappingContainer::CreateAndPositionWidgetAtIndex

Source/Developer/WidgetRegistration/Private/Layout/Containers/ColumnWrappingContainer.cpp, строка 47 · function

```
void FColumnWrappingContainer::CreateAndPositionWidgetAtIndex(int32 ChildBuilderIndex)
```

AST · строки 47–53

```
49 Операция — UniformWrapPanel->AddSlot() [ GetBuilderAtIndex( ChildBuilderIndex )->GenerateWidgetSharedRef() ]
```

<a id="sym-991534"></a>

## FColumnWrappingContainer::Initialize

Source/Developer/WidgetRegistration/Private/Layout/Containers/ColumnWrappingContainer.cpp, строка 55 · function

```
void FColumnWrappingContainer::Initialize()
```

AST · строки 55–77

```
57 Операция — SAssignNew (MainContentSBorder, SBorder ) .Padding(8.f) .BorderImage(FAppStyle::GetBrush("Brushes.Panel")) [ SAssignNew(UniformWrapPanel, SUniformWrapPanel) .HAlign(HAlign_Fill) .SlotPadding(FMargin{4.f, 2.f, 4.f, 2.f }) ]
66 Если ( NumColumns > 0 )
68   Вызывает UniformWrapPanel->SetNumColumnsOverride( NumColumns )
70 Если ( CellHeight != TNumericLimits<float>::Min())
72   Вызывает UniformWrapPanel->SetMinDesiredSlotHeight( CellHeight )
73   Вызывает UniformWrapPanel->SetMaxDesiredSlotHeight( CellHeight )
76 Записывает в MainContentWidget значение MainContentSBorder
```

<a id="sym-991535"></a>

## FColumnWrappingContainerArgs::FColumnWrappingContainerArgs

Source/Developer/WidgetRegistration/Private/Layout/Containers/ColumnWrappingContainer.h, строка 24 · prototype

```
FColumnWrappingContainerArgs::FColumnWrappingContainerArgs(float InCellHeight=TNumericLimits<float>::Min (),int32 InNumColumnsOverride=TNumericLimits<float>::Min (),FName InIdentifier="FColumnWrappingContainer")
```

[Разбор связанной реализации](symbols-0992.md#sym-991528)

Комментарий исходника

```
A constructor that initializes the arguments

@param InCellHeight the height of the cells in this container
@param InNumColumnsOverride the number of columns in the container. If not provided, the number of columns is dynamic,
	  based on the container width and the width of the text of the buttons
@param InIdentifier the identifier for this container
```

<a id="sym-991536"></a>

## FColumnWrappingContainer::FColumnWrappingContainer

Source/Developer/WidgetRegistration/Private/Layout/Containers/ColumnWrappingContainer.h, строка 49 · prototype

```
FColumnWrappingContainer::FColumnWrappingContainer(FColumnWrappingContainerArgs && Args)
```

[Разбор связанной реализации](symbols-0992.md#sym-991529)

Комментарий исходника

```
Constructs the FColumnWrappingContainer

@param Args the parameter object to initialize this container
```

<a id="sym-991537"></a>

## FColumnWrappingContainer::FColumnWrappingContainer

Source/Developer/WidgetRegistration/Private/Layout/Containers/ColumnWrappingContainer.h, строка 56 · prototype

```
FColumnWrappingContainer::FColumnWrappingContainer(const FColumnWrappingContainerArgs & Args={} )
```

[Разбор связанной реализации](symbols-0992.md#sym-991530)

Комментарий исходника

```
Constructs the FColumnWrappingContainer

@param Args the parameter object to initialize this container
```

<a id="sym-991538"></a>

## FColumnWrappingContainer::SetNumColumns

Source/Developer/WidgetRegistration/Private/Layout/Containers/ColumnWrappingContainer.h, строка 64 · prototype

```
FColumnWrappingContainer & FColumnWrappingContainer::SetNumColumns(const int32 & InNumColumns)
```

[Разбор связанной реализации](symbols-0992.md#sym-991531)

Комментарий исходника

```
Sets the number of columns to the int32 InNumColumns, and returns a reference to this to support chaining

@param InNumColumns the number of columns to have in the container
@return a reference to this to support chaining
```

<a id="sym-991539"></a>

## FColumnWrappingContainer::Empty

Source/Developer/WidgetRegistration/Private/Layout/Containers/ColumnWrappingContainer.h, строка 69 · prototype

```
void FColumnWrappingContainer::Empty()
```

[Разбор связанной реализации](symbols-0992.md#sym-991532)

Комментарий исходника

```
Clear the container and any widget content within it
```

<a id="sym-991540"></a>

## FColumnWrappingContainer::CreateAndPositionWidgetAtIndex

Source/Developer/WidgetRegistration/Private/Layout/Containers/ColumnWrappingContainer.h, строка 77 · prototype

```
void FColumnWrappingContainer::CreateAndPositionWidgetAtIndex(int32 Index)
```

[Разбор связанной реализации](symbols-0992.md#sym-991533)

Комментарий исходника

```
Creates and positions within this container the Widget generated by the Builder at index "Index" in ChildBuilderArray 

@param Index the index of the builder in ChildBuilderArray to create and position the widget
```

<a id="sym-991541"></a>

## FColumnWrappingContainer::Initialize

Source/Developer/WidgetRegistration/Private/Layout/Containers/ColumnWrappingContainer.h, строка 83 · prototype

```
void FColumnWrappingContainer::Initialize()
```

[Разбор связанной реализации](symbols-0992.md#sym-991534)

Комментарий исходника

```
Initializes this container
```

<a id="sym-991542"></a>

## FColumnWrappingContainerTemplates::GetBestFitColumnsWithSmallCells

Source/Developer/WidgetRegistration/Private/Layout/Containers/ColumnWrappingContainerTemplates.cpp, строка 7 · function

```
TSharedRef<FColumnWrappingContainer> FColumnWrappingContainerTemplates::GetBestFitColumnsWithSmallCells()
```

AST · строки 7–11

```
10 Возвращает MakeShared<FColumnWrappingContainer>( FColumnWrappingContainerArgs{ 32 } )
```

<a id="sym-991543"></a>

## FColumnWrappingContainerTemplates::Get

Source/Developer/WidgetRegistration/Private/Layout/Containers/ColumnWrappingContainerTemplates.cpp, строка 13 · function

```
FColumnWrappingContainerTemplates & FColumnWrappingContainerTemplates::Get()
```

Границы Ctags · строки 13–17

```
15 Объявляет — static FColumnWrappingContainerTemplates Presets;
16 Возвращает Presets
```

<a id="sym-991544"></a>

## FColumnWrappingContainerTemplates::Get

Source/Developer/WidgetRegistration/Private/Layout/Containers/ColumnWrappingContainerTemplates.h, строка 14 · prototype

```
FColumnWrappingContainerTemplates & FColumnWrappingContainerTemplates::Get()
```

[Разбор связанной реализации](symbols-0992.md#sym-991543)

Комментарий исходника

```
Gets the singleton instance of FColumnWrappingContainerTemplates
```

<a id="sym-991545"></a>

## FColumnWrappingContainerTemplates::GetBestFitColumnsWithSmallCells

Source/Developer/WidgetRegistration/Private/Layout/Containers/ColumnWrappingContainerTemplates.h, строка 19 · prototype

```
TSharedRef<FColumnWrappingContainer> FColumnWrappingContainerTemplates::GetBestFitColumnsWithSmallCells()
```

[Разбор связанной реализации](symbols-0992.md#sym-991542)

Комментарий исходника

```
Creates a TSharedRef<FColumnWrappingContainer> that will create columns on a best fit for size basis
```

<a id="sym-991546"></a>

## FHeaderAndBodyContainerArgs::FHeaderAndBodyContainerArgs

Source/Developer/WidgetRegistration/Private/Layout/Containers/HeaderAndBodyContainer.cpp, строка 12 · function

```
FHeaderAndBodyContainerArgs::FHeaderAndBodyContainerArgs(const FName & InIdentifier,const TSharedRef<FSlateBuilder> & InHeader,const TSharedRef<FSlateBuilder> & InBody,const bool bInIsCollapsible,const bool InIsBodyHidden,const bool InIsHeaderHidden)
```

AST · строки 12–26

```
18 Инициализирует — : Identifier(InIdentifier) , HeaderBuilder (InHeader ) , BodyBuilder( InBody ) , bHasToggleButtonToCollapseBody( bInIsCollapsible ) , bIsBodyHidden( InIsBodyHidden ) , bIsHeaderHiddenOnCreate( InIsHeaderHidden )
25 Пустое тело функции.
```

<a id="sym-991547"></a>

## FHeaderAndBodyContainer::SetHeader

Source/Developer/WidgetRegistration/Private/Layout/Containers/HeaderAndBodyContainer.cpp, строка 28 · function

```
void FHeaderAndBodyContainer::SetHeader(const TSharedRef<FSlateBuilder> & InHeaderBuilder)
```

Выполняет присваивание HeaderBuilder из InHeaderBuilder. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 28–31

```
30 Записывает в HeaderBuilder значение InHeaderBuilder
```

<a id="sym-991548"></a>

## FHeaderAndBodyContainer::SetHeader

Source/Developer/WidgetRegistration/Private/Layout/Containers/HeaderAndBodyContainer.cpp, строка 33 · function

```
void FHeaderAndBodyContainer::SetHeader(const TSharedRef<SWidget> & HeaderWidget)
```

AST · строки 33–36

```
35 Записывает в HeaderBuilder значение MakeShared<FSlateBuilder>( HeaderWidget )
35 Операция — ;
```

<a id="sym-991549"></a>

## FHeaderAndBodyContainer::SetBody

Source/Developer/WidgetRegistration/Private/Layout/Containers/HeaderAndBodyContainer.cpp, строка 38 · function

```
void FHeaderAndBodyContainer::SetBody(const TSharedRef<FSlateBuilder> & InBodyBuilder)
```

Выполняет присваивание BodyBuilder из InBodyBuilder. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 38–41

```
40 Записывает в BodyBuilder значение InBodyBuilder
```

<a id="sym-991550"></a>

## FHeaderAndBodyContainer::SetBody

Source/Developer/WidgetRegistration/Private/Layout/Containers/HeaderAndBodyContainer.cpp, строка 43 · function

```
void FHeaderAndBodyContainer::SetBody(const TSharedRef<SWidget> & BodyWidget)
```

AST · строки 43–46

```
45 Записывает в BodyBuilder значение MakeShared<FSlateBuilder>( BodyWidget )
```

<a id="sym-991551"></a>

## FHeaderAndBodyContainer::FHeaderAndBodyContainer

Source/Developer/WidgetRegistration/Private/Layout/Containers/HeaderAndBodyContainer.cpp, строка 48 · function

```
FHeaderAndBodyContainer::FHeaderAndBodyContainer(const FHeaderAndBodyContainerArgs & Args)
```

AST · строки 48–56

```
48 Инициализирует — : FSlateBuilder(Args.Identifier) , HeaderBuilder( Args.HeaderBuilder ) , BodyBuilder( Args.BodyBuilder ) , bHasToggleButtonToCollapseBody( Args.bHasToggleButtonToCollapseBody ) , bIsBodyHidden( Args.bIsBodyHidden ) , bIsHeaderHidden( Args.bIsHeaderHiddenOnCreate )
55 Пустое тело функции.
```

<a id="sym-991552"></a>

## FHeaderAndBodyContainer::GenerateWidget

Source/Developer/WidgetRegistration/Private/Layout/Containers/HeaderAndBodyContainer.cpp, строка 58 · function

```
TSharedPtr<SWidget> FHeaderAndBodyContainer::GenerateWidget()
```

AST · строки 58–149

```
61 Объявляет — FCurveSequence RolloutCurve = FCurveSequence(0.0f, 1.0f, ECurveEaseFunction::CubicOut);
63 Объявляет — constexpr EStyleColor HeaderForegroundColor = EStyleColor::Foreground;
64 Объявляет — const FSlateBrush* ContainerBackgroundBrush = FAppStyle::GetBrush("Brushes.Recessed");
67 Объявляет — const FName NoBorderButtonStyle = "NoBorder";
68 Объявляет — const float FillHeight1 = 1.0f;
69 Объявляет — const FMargin HeaderMargin{ 4.f, 0.f, 0.f, 0.f };
70 Объявляет — const float NoPadding = 0.f;
72 Объявляет — TSharedPtr<SButton> ExpansionButton;
74 Если ( !bIsBodyHidden )
76   Вызывает RolloutCurve.JumpToEnd()
79 Объявляет — TSharedRef<SVerticalBox> FullWidgetVerticalBox = SNew(SVerticalBox) + SVerticalBox::Slot() .AutoHeight() [ SAssignNew( HeaderContentSBox, SBox ) .WidthOverride( FOptionalSize() ) .HeightOverride( FOptionalSize() ) [ SAssignNew( HeaderContentSBorder, SBorder ) .BorderImage( FAppStyle::GetBrush("Brushes.Dropdown") ) .Padding( NoPadding ) [ SAssignNew( ExpansionButton, SButton ) .Cursor( EMouseCursor::GrabHand ) .ButtonStyle(FCoreStyle::Get(), NoBorderButtonStyle ) .ButtonColorAndOpacity( FStyleColors::Transparent ) .ContentPadding( NoPadding ) .ForegroundColor( HeaderForegroundColor ) [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .AutoWidth() .Padding( HeaderMargin ) .HAlign(HAlign_Left) .VAlign(VAlign_Center) [ bHasToggleButtonToCollapseBody ? SAssignNew( ToggleExpansionImage, SImage ) .ColorAndOpacity(FSlateColor::UseForeground()) : SNullWidget::NullWidget ] + SHorizontalBox::Slot() .FillWidth( FillHeight1 ) .VAlign(VAlign_Fill) [ HeaderBuilder->GenerateWidgetSharedRef() ] ] ] ] ] + SVerticalBox::Slot() .FillHeight(1.0f) [ SNew(SBorder) .BorderImage(ContainerBackgroundBrush) .Padding(0.f) [ SAssignNew(BodyContentSBox, SBox) .WidthOverride( FOptionalSize() ) .HeightOverride( FOptionalSize() ) [ SAssignNew( BodyContentSScrollBox, SScrollBox) + SScrollBox::Slot() [ BodyBuilder->GenerateWidgetSharedRef() ] ] ] ];
141 Если ( bHasToggleButtonToCollapseBody )
143   Вызывает ExpansionButton->SetOnClicked( FOnClicked::CreateSP(this, &FHeaderAndBodyContainer::ToggleBodyExpansionState ) )
146 Вызывает UpdateWidget()
148 Возвращает FullWidgetVerticalBox
```

<a id="sym-991553"></a>

## FHeaderAndBodyContainer::UpdateWidget

Source/Developer/WidgetRegistration/Private/Layout/Containers/HeaderAndBodyContainer.cpp, строка 151 · function

```
void FHeaderAndBodyContainer::UpdateWidget()
```

AST · строки 151–169

```
153 Если ( bIsBodyHidden )
155   Вызывает UpdateToBodyRemovedState()
157 Иначе
159   Вызывает UpdateToBodyAddedState()
161 Если ( bIsHeaderHidden )
163   Вызывает UpdateToHeaderRemovedState()
165 Иначе
167   Вызывает UpdateToHeaderAddedState()
```

<a id="sym-991554"></a>

## FHeaderAndBodyContainer::SetHeaderHidden

Source/Developer/WidgetRegistration/Private/Layout/Containers/HeaderAndBodyContainer.cpp, строка 171 · function

```
void FHeaderAndBodyContainer::SetHeaderHidden(bool bInIsHeaderHidden)
```

AST · строки 171–175

```
173 Записывает в bIsHeaderHidden значение bInIsHeaderHidden
174 Вызывает UpdateWidget()
```

<a id="sym-991555"></a>

## FHeaderAndBodyContainer::ToggleBodyExpansionState

Source/Developer/WidgetRegistration/Private/Layout/Containers/HeaderAndBodyContainer.cpp, строка 177 · function

```
FReply FHeaderAndBodyContainer::ToggleBodyExpansionState()
```

AST · строки 177–182

```
179 Записывает в bIsBodyHidden значение !bIsBodyHidden
180 Вызывает UpdateWidget()
181 Возвращает FReply::Handled()
```

<a id="sym-991556"></a>

## FHeaderAndBodyContainer::UpdateToBodyRemovedState

Source/Developer/WidgetRegistration/Private/Layout/Containers/HeaderAndBodyContainer.cpp, строка 184 · function

```
void FHeaderAndBodyContainer::UpdateToBodyRemovedState()
```

AST · строки 184–193

```
186 Если ( ToggleExpansionImage.IsValid() )
188   Объявляет — const FName CollapsedArrow = "TreeArrow_Collapsed";
189   Вызывает ToggleExpansionImage->SetImage( FCoreStyle::Get().GetBrush( CollapsedArrow ) )
191 Вызывает BodyContentSBox->SetContent( SNullWidget::NullWidget )
192 Вызывает OnBodyAddedOrRemoved.ExecuteIfBound( EBodyLifeCycleEventType::Removed )
```

<a id="sym-991557"></a>

## FHeaderAndBodyContainer::UpdateToBodyAddedState

Source/Developer/WidgetRegistration/Private/Layout/Containers/HeaderAndBodyContainer.cpp, строка 195 · function

```
void FHeaderAndBodyContainer::UpdateToBodyAddedState()
```

AST · строки 195–208

```
197 Если ( BodyContentSScrollBox.IsValid() )
199   Вызывает BodyContentSBox->SetContent( BodyContentSScrollBox.ToSharedRef() )
201   Если ( ToggleExpansionImage.IsValid() )
203     Объявляет — const FName ExpandedArrow = "TreeArrow_Expanded";
204     Вызывает ToggleExpansionImage->SetImage( FCoreStyle::Get().GetBrush( ExpandedArrow ) )
206   Вызывает OnBodyAddedOrRemoved.ExecuteIfBound( EBodyLifeCycleEventType::Added )
```

<a id="sym-991558"></a>

## FHeaderAndBodyContainer::UpdateToHeaderRemovedState

Source/Developer/WidgetRegistration/Private/Layout/Containers/HeaderAndBodyContainer.cpp, строка 210 · function

```
void FHeaderAndBodyContainer::UpdateToHeaderRemovedState()
```

AST · строки 210–216

```
212 Если ( HeaderContentSBox.IsValid() )
214   Вызывает HeaderContentSBox->SetContent( SNullWidget::NullWidget )
```

<a id="sym-991559"></a>

## FHeaderAndBodyContainer::UpdateToHeaderAddedState

Source/Developer/WidgetRegistration/Private/Layout/Containers/HeaderAndBodyContainer.cpp, строка 218 · function

```
void FHeaderAndBodyContainer::UpdateToHeaderAddedState()
```

AST · строки 218–224

```
220 Если ( HeaderContentSBorder.IsValid() && HeaderContentSBox.IsValid() )
222   Вызывает HeaderContentSBox->SetContent( HeaderContentSBorder.ToSharedRef() )
```

<a id="sym-991560"></a>

## FHeaderAndBodyContainer::ResetWidget

Source/Developer/WidgetRegistration/Private/Layout/Containers/HeaderAndBodyContainer.cpp, строка 226 · function

```
void FHeaderAndBodyContainer::ResetWidget()
```

AST · строки 226–228

```
227 Пустое тело функции.
```

<a id="sym-991561"></a>

## FHeaderAndBodyContainerArgs::FHeaderAndBodyContainerArgs

Source/Developer/WidgetRegistration/Private/Layout/Containers/HeaderAndBodyContainer.h, строка 18 · prototype

```
FHeaderAndBodyContainerArgs::FHeaderAndBodyContainerArgs(const FName & InIdentifier="FHeaderAndBodyContainer",const TSharedRef<FSlateBuilder> & InHeader=MakeShared<FSlateBuilder> (),const TSharedRef<FSlateBuilder> & InBody=MakeShared<FSlateBuilder> (),const bool bInHasToggleButtonToCollapseBody=false,const bool bIsBodyHidden=false,const bool bIsHeaderHiddenOnCreate=false)
```

[Разбор связанной реализации](symbols-0992.md#sym-991546)

<a id="sym-991562"></a>

## FHeaderAndBodyContainer::DECLARE_DELEGATE_OneParam

Source/Developer/WidgetRegistration/Private/Layout/Containers/HeaderAndBodyContainer.h, строка 62 · prototype

```
FHeaderAndBodyContainer::DECLARE_DELEGATE_OneParam(FOnBodyAddedOrRemoved,EBodyLifeCycleEventType LifeCycleEventType)
```

Явное объявление · строки 62–62

```
Объявляет одноадресный делегат. Аргументы объявления — (FOnBodyAddedOrRemoved,EBodyLifeCycleEventType LifeCycleEventType). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:48  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-991563"></a>

## FHeaderAndBodyContainer::SetHeader

Source/Developer/WidgetRegistration/Private/Layout/Containers/HeaderAndBodyContainer.h, строка 67 · prototype

```
void FHeaderAndBodyContainer::SetHeader(const TSharedRef<FSlateBuilder> & InHeaderBuilder)
```

[Разбор связанной реализации](symbols-0992.md#sym-991547)

Комментарий исходника

```
Sets the FSlateBuilder InHeaderBuilder to build the widget for the header of this container
```

<a id="sym-991564"></a>

## FHeaderAndBodyContainer::SetHeader

Source/Developer/WidgetRegistration/Private/Layout/Containers/HeaderAndBodyContainer.h, строка 72 · prototype

```
void FHeaderAndBodyContainer::SetHeader(const TSharedRef<SWidget> & HeaderWidget)
```

[Разбор связанной реализации](symbols-0992.md#sym-991548)

Комментарий исходника

```
Converts the SWidget HeaderWidget to an FSlateBuilder which will build the widget for the header of this container
```

<a id="sym-991565"></a>

## FHeaderAndBodyContainer::SetBody

Source/Developer/WidgetRegistration/Private/Layout/Containers/HeaderAndBodyContainer.h, строка 77 · prototype

```
void FHeaderAndBodyContainer::SetBody(const TSharedRef<FSlateBuilder> & InBodyBuilder)
```

[Разбор связанной реализации](symbols-0992.md#sym-991549)

Комментарий исходника

```
Sets the FSlateBuilder InBodyBuilder to build the widget for the body of this container
```

<a id="sym-991566"></a>

## FHeaderAndBodyContainer::SetBody

Source/Developer/WidgetRegistration/Private/Layout/Containers/HeaderAndBodyContainer.h, строка 82 · prototype

```
void FHeaderAndBodyContainer::SetBody(const TSharedRef<SWidget> & BodyWidget)
```

[Разбор связанной реализации](symbols-0992.md#sym-991550)

Комментарий исходника

```
Converts the SWidget BodyWidget to an FSlateBuilder which will build the widget for the body of this container
```

<a id="sym-991567"></a>

## FHeaderAndBodyContainer::FHeaderAndBodyContainer

Source/Developer/WidgetRegistration/Private/Layout/Containers/HeaderAndBodyContainer.h, строка 89 · prototype

```
FHeaderAndBodyContainer::FHeaderAndBodyContainer(const FHeaderAndBodyContainerArgs & Args=FHeaderAndBodyContainerArgs ())
```

[Разбор связанной реализации](symbols-0992.md#sym-991551)

Комментарий исходника

```
Constructs this container.

@param Args the FHeaderAndBodyContainerArgs which will initialize this FHeaderAndBodyContainer
```

<a id="sym-991568"></a>

## FHeaderAndBodyContainer::GenerateWidget

Source/Developer/WidgetRegistration/Private/Layout/Containers/HeaderAndBodyContainer.h, строка 96 · prototype

```
TSharedPtr<SWidget> FHeaderAndBodyContainer::GenerateWidget()
```

[Разбор связанной реализации](symbols-0992.md#sym-991552)

Комментарий исходника

```
Generates the widget for this header and body container and returns it
```

<a id="sym-991569"></a>

## FHeaderAndBodyContainer::UpdateWidget

Source/Developer/WidgetRegistration/Private/Layout/Containers/HeaderAndBodyContainer.h, строка 99 · prototype

```
void FHeaderAndBodyContainer::UpdateWidget()
```

[Разбор связанной реализации](symbols-0992.md#sym-991553)

Комментарий исходника

```
Updates/reloads this widget. This should be called after a consumer has changed any Data in this
```

<a id="sym-991570"></a>

## FHeaderAndBodyContainer::SetHeaderHidden

Source/Developer/WidgetRegistration/Private/Layout/Containers/HeaderAndBodyContainer.h, строка 106 · prototype

```
void FHeaderAndBodyContainer::SetHeaderHidden(bool bInIsHeaderHidden)
```

[Разбор связанной реализации](symbols-0992.md#sym-991554)

Комментарий исходника

```
Sets the header content to be hidden

@param bInIsHeaderHidden if true the header is hidden, else it is false
```

<a id="sym-991571"></a>

## FHeaderAndBodyContainer::IsBodyEmpty

Source/Developer/WidgetRegistration/Private/Layout/Containers/HeaderAndBodyContainer.h, строка 109 · function

```
bool FHeaderAndBodyContainer::IsBodyEmpty()
```

Возвращает результат BodyBuilder->IsEmpty без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 109–112

```
111 Возвращает BodyBuilder->IsEmpty()
```

<a id="sym-991572"></a>

## FHeaderAndBodyContainer::ToggleBodyExpansionState

Source/Developer/WidgetRegistration/Private/Layout/Containers/HeaderAndBodyContainer.h, строка 118 · prototype

```
FReply FHeaderAndBodyContainer::ToggleBodyExpansionState()
```

[Разбор связанной реализации](symbols-0992.md#sym-991555)

Комментарий исходника

```
called when the user toggles the expansion of the body
```

<a id="sym-991573"></a>

## FHeaderAndBodyContainer::UpdateToBodyAddedState

Source/Developer/WidgetRegistration/Private/Layout/Containers/HeaderAndBodyContainer.h, строка 121 · prototype

```
void FHeaderAndBodyContainer::UpdateToBodyAddedState()
```

[Разбор связанной реализации](symbols-0992.md#sym-991557)

Комментарий исходника

```
* Makes the body visible by adding it
```

<a id="sym-991574"></a>

## FHeaderAndBodyContainer::UpdateToBodyRemovedState

Source/Developer/WidgetRegistration/Private/Layout/Containers/HeaderAndBodyContainer.h, строка 124 · prototype

```
void FHeaderAndBodyContainer::UpdateToBodyRemovedState()
```

[Разбор связанной реализации](symbols-0992.md#sym-991556)

Комментарий исходника

```
* Makes the body invisible by removing it
```

<a id="sym-991575"></a>

## FHeaderAndBodyContainer::UpdateToHeaderRemovedState

Source/Developer/WidgetRegistration/Private/Layout/Containers/HeaderAndBodyContainer.h, строка 127 · prototype

```
void FHeaderAndBodyContainer::UpdateToHeaderRemovedState()
```

[Разбор связанной реализации](symbols-0992.md#sym-991558)

Комментарий исходника

```
* Makes the header invisible by removing it
```

<a id="sym-991576"></a>

## FHeaderAndBodyContainer::UpdateToHeaderAddedState

Source/Developer/WidgetRegistration/Private/Layout/Containers/HeaderAndBodyContainer.h, строка 130 · prototype

```
void FHeaderAndBodyContainer::UpdateToHeaderAddedState()
```

[Разбор связанной реализации](symbols-0992.md#sym-991559)

Комментарий исходника

```
* Makes the header visible by adding it
```

<a id="sym-991577"></a>

## FHeaderAndBodyContainer::ResetWidget

Source/Developer/WidgetRegistration/Private/Layout/Containers/HeaderAndBodyContainer.h, строка 133 · prototype

```
void FHeaderAndBodyContainer::ResetWidget()
```

[Разбор связанной реализации](symbols-0992.md#sym-991560)

Комментарий исходника

```
overriding to hide the method, as it is not needed
```

<a id="sym-991578"></a>

## FSimpleTitleContainer::FSimpleTitleContainer

Source/Developer/WidgetRegistration/Private/Layout/Containers/SimpleTitleContainer.cpp, строка 9 · function

```
FSimpleTitleContainer::FSimpleTitleContainer(const FSimpleTitleContainerArgs & Args)
```

AST · строки 9–24

```
9 Инициализирует — : FHeaderAndBodyContainer( Args ) , Title(Args.Title)
13 Объявляет — TSharedRef<FSlateBuilder> Header = MakeShared<FSlateBuilder> ( SNew (SHorizontalBox ) + SHorizontalBox::Slot().HAlign( HAlign_Left ).VAlign( VAlign_Center ).FillWidth( 1.f ) .Padding(2.f, 4.f, 0.f, 4.f ) [ SNew(STextBlock) .Text( Title ) ] );
23 Вызывает SetHeader( Header )
```

<a id="sym-991579"></a>

## FSimpleTitleContainer::FSimpleTitleContainer

Source/Developer/WidgetRegistration/Private/Layout/Containers/SimpleTitleContainer.cpp, строка 26 · function

```
FSimpleTitleContainer::FSimpleTitleContainer(FSimpleTitleContainerArgs && Args)
```

AST · строки 26–29

```
26 Инициализирует — : FSimpleTitleContainer( Args )
28 Пустое тело функции.
```

<a id="sym-991580"></a>

## FSimpleTitleContainerArgs::FSimpleTitleContainerArgs

Source/Developer/WidgetRegistration/Private/Layout/Containers/SimpleTitleContainer.h, строка 12 · function

```
FSimpleTitleContainerArgs::FSimpleTitleContainerArgs(FText InTitle=FText::GetEmpty (),const FName & InIdentifier="FSimpleTitleContainer",const TSharedRef<FSlateBuilder> & InHeader=MakeShared<FSlateBuilder> (),const TSharedRef<FSlateBuilder> & InBody=MakeShared<FSlateBuilder> (),const bool bIsExpanded=false)
```

AST · строки 12–21

```
17 Инициализирует — : FHeaderAndBodyContainerArgs(InIdentifier , InHeader, InBody, bIsExpanded ) , Title( InTitle )
20 Пустое тело функции.
```

<a id="sym-991581"></a>

## FSimpleTitleContainer::FSimpleTitleContainer

Source/Developer/WidgetRegistration/Private/Layout/Containers/SimpleTitleContainer.h, строка 35 · prototype

```
FSimpleTitleContainer::FSimpleTitleContainer(const FSimpleTitleContainerArgs & Args)
```

[Разбор связанной реализации](symbols-0992.md#sym-991578)

Комментарий исходника

```
A constructor taking const FSimpleTitleContainerArgs& to initialize it
```

<a id="sym-991582"></a>

## FSimpleTitleContainer::FSimpleTitleContainer

Source/Developer/WidgetRegistration/Private/Layout/Containers/SimpleTitleContainer.h, строка 40 · prototype

```
FSimpleTitleContainer::FSimpleTitleContainer(FSimpleTitleContainerArgs && Args)
```

[Разбор связанной реализации](symbols-0992.md#sym-991579)

Комментарий исходника

```
A constructor taking const FSimpleTitleContainerArgs& to initialize it
```

<a id="sym-991583"></a>

## FSlateBuilderArgs::FSlateBuilderArgs

Source/Developer/WidgetRegistration/Private/Layout/Containers/SlateBuilder.cpp, строка 5 · function

```
FSlateBuilderArgs::FSlateBuilderArgs(const FName & InName,const TSharedPtr<SWidget> InContent)
```

AST · строки 5–9

```
5 Инициализирует — : BuilderKey( UE::DisplayBuilders::FBuilderKeys::Get().None() ) , Content( InContent )
8 Пустое тело функции.
```

<a id="sym-991584"></a>

## FSlateBuilderArgs::FSlateBuilderArgs

Source/Developer/WidgetRegistration/Private/Layout/Containers/SlateBuilder.cpp, строка 11 · function

```
FSlateBuilderArgs::FSlateBuilderArgs(const UE::DisplayBuilders::FBuilderKey & InBuilderKey,const TSharedPtr<SWidget> InContent)
```

AST · строки 11–15

```
11 Инициализирует — : BuilderKey( InBuilderKey ) , Content( InContent )
14 Пустое тело функции.
```

<a id="sym-991585"></a>

## FSlateBuilder::FSlateBuilder

Source/Developer/WidgetRegistration/Private/Layout/Containers/SlateBuilder.cpp, строка 17 · function

```
FSlateBuilder::FSlateBuilder(TSharedPtr<SWidget> Content,FName InIdentifier)
```

AST · строки 17–21

```
17 Инициализирует — : FToolElementRegistrationArgs( InIdentifier ) , SlateContent( Content )
20 Пустое тело функции.
```

<a id="sym-991586"></a>

## FSlateBuilder::FSlateBuilder

Source/Developer/WidgetRegistration/Private/Layout/Containers/SlateBuilder.cpp, строка 23 · function

```
FSlateBuilder::FSlateBuilder(UE::DisplayBuilders::FBuilderKey InBuilderKey)
```

AST · строки 23–26

```
23 Инициализирует — : FToolElementRegistrationArgs( InBuilderKey )
25 Пустое тело функции.
```

<a id="sym-991587"></a>

## FSlateBuilder::FSlateBuilder

Source/Developer/WidgetRegistration/Private/Layout/Containers/SlateBuilder.cpp, строка 28 · function

```
FSlateBuilder::FSlateBuilder(FName InIdentifier)
```

AST · строки 28–31

```
28 Инициализирует — : FToolElementRegistrationArgs( InIdentifier )
30 Пустое тело функции.
```

<a id="sym-991588"></a>

## FSlateBuilder::GenerateWidget

Source/Developer/WidgetRegistration/Private/Layout/Containers/SlateBuilder.cpp, строка 33 · function

```
TSharedPtr<SWidget> FSlateBuilder::GenerateWidget()
```

AST · строки 33–40

```
35 Если ( SlateBuilder.IsValid() )
37   Записывает в SlateContent значение SlateBuilder->GenerateWidget()
39 Возвращает SlateContent
```

<a id="sym-991589"></a>

## FSlateBuilder::IsEmpty

Source/Developer/WidgetRegistration/Private/Layout/Containers/SlateBuilder.cpp, строка 42 · function

```
bool FSlateBuilder::IsEmpty()
```

AST · строки 42–45

```
44 Возвращает !SlateContent.IsValid() || SlateContent == SNullWidget::NullWidget
```

<a id="sym-991590"></a>

## FSlateBuilder::Empty

Source/Developer/WidgetRegistration/Private/Layout/Containers/SlateBuilder.cpp, строка 47 · function

```
void FSlateBuilder::Empty()
```

Выполняет присваивание SlateContent из SNullWidget::NullWidget. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 47–50

```
49 Записывает в SlateContent значение SNullWidget::NullWidget
```

<a id="sym-991591"></a>

## FSlateBuilderArgs::FSlateBuilderArgs

Source/Developer/WidgetRegistration/Private/Layout/Containers/SlateBuilder.h, строка 21 · prototype

```
FSlateBuilderArgs::FSlateBuilderArgs(const FName & InName="SlateBuilder",const TSharedPtr<SWidget> InContent=SNullWidget::NullWidget.ToSharedPtr ())
```

[Разбор связанной реализации](symbols-0992.md#sym-991583)

Комментарий исходника

```
Creates the slate builder parameter object.

@param InName the name of the builder
@param InContent the shared pointer to the SWidget that provides the content for this slate builder. If this is nullptr or it is not
provided, this builder will show a NullWidget
```

<a id="sym-991592"></a>

## FSlateBuilderArgs::FSlateBuilderArgs

Source/Developer/WidgetRegistration/Private/Layout/Containers/SlateBuilder.h, строка 30 · prototype

```
FSlateBuilderArgs::FSlateBuilderArgs(const UE::DisplayBuilders::FBuilderKey & InBuilderKey=UE::DisplayBuilders::FBuilderKeys::Get ().None (),const TSharedPtr<SWidget> InContent=nullptr)
```

[Разбор связанной реализации](symbols-0992.md#sym-991584)

Комментарий исходника

```
Creates the slate builder parameter object.

@param InBuilderKey the FBuilderKey for this builder
@param InContent the shared pointer to the SWidget that provides the content for this slate builder. If this is nullptr or it is not
provided, this builder will show a NullWidget
```

<a id="sym-991593"></a>

## FSlateBuilder::FSlateBuilder

Source/Developer/WidgetRegistration/Private/Layout/Containers/SlateBuilder.h, строка 54 · prototype

```
FSlateBuilder::FSlateBuilder(TSharedPtr<SWidget> InContent=nullptr,FName InIdentifier="FSlateBuilder")
```

[Разбор связанной реализации](symbols-0992.md#sym-991585)

Комментарий исходника

```
A constructor which takes the TSharedPtr<SWidget> that provides the content for this builder, and the identifier for the builder

@param InContent the TSharedPtr<SWidget> that provides the content for this builder
@param InIdentifier the identifier for this container
```

<a id="sym-991594"></a>

## FSlateBuilder::FSlateBuilder

Source/Developer/WidgetRegistration/Private/Layout/Containers/SlateBuilder.h, строка 61 · prototype

```
FSlateBuilder::FSlateBuilder(FName InIdentifier)
```

[Разбор связанной реализации](symbols-0992.md#sym-991587)

Комментарий исходника

```
A constructor providing the identifier for the builder

@param InIdentifier the identifier for this container
```

<a id="sym-991595"></a>

## FSlateBuilder::FSlateBuilder

Source/Developer/WidgetRegistration/Private/Layout/Containers/SlateBuilder.h, строка 68 · prototype

```
FSlateBuilder::FSlateBuilder(UE::DisplayBuilders::FBuilderKey InBuilderKey)
```

[Разбор связанной реализации](symbols-0992.md#sym-991586)

Комментарий исходника

```
A constructor providing an FBuilderKey for the builder

@param InBuilderKey the FBuilderKey for this FSlateBuilder
```

<a id="sym-991596"></a>

## FSlateBuilder::GenerateWidget

Source/Developer/WidgetRegistration/Private/Layout/Containers/SlateBuilder.h, строка 73 · prototype

```
TSharedPtr<SWidget> FSlateBuilder::GenerateWidget()
```

[Разбор связанной реализации](symbols-0992.md#sym-991588)

Комментарий исходника

```
@return the TSharedPtr<SWidget> specified as the content for this FSlateBuilder
```

<a id="sym-991597"></a>

## FSlateBuilder::IsEmpty

Source/Developer/WidgetRegistration/Private/Layout/Containers/SlateBuilder.h, строка 78 · prototype

```
bool FSlateBuilder::IsEmpty()
```

[Разбор связанной реализации](symbols-0992.md#sym-991589)

Комментарий исходника

```
@return true if the content of this is equivalent to an SNullWidget
```

<a id="sym-991598"></a>

## FSlateBuilder::Empty

Source/Developer/WidgetRegistration/Private/Layout/Containers/SlateBuilder.h, строка 83 · prototype

```
void FSlateBuilder::Empty()
```

[Разбор связанной реализации](symbols-0992.md#sym-991590)

Комментарий исходника

```
Empties the content
```

<a id="sym-991599"></a>

## FWidgetContainer::FWidgetContainer

Source/Developer/WidgetRegistration/Private/Layout/Containers/WidgetContainer.cpp, строка 7 · function

```
FWidgetContainer::FWidgetContainer(const FWidgetContainerArgs Args)
```

AST · строки 7–10

```
7 Инициализирует — : FSlateBuilder ( nullptr, Args.Identifier )
9 Пустое тело функции.
```

<a id="sym-991600"></a>

## FWidgetContainerArgs::FWidgetContainerArgs

Source/Developer/WidgetRegistration/Private/Layout/Containers/WidgetContainer.cpp, строка 12 · function

```
FWidgetContainerArgs::FWidgetContainerArgs(FName InIdentifier)
```

AST · строки 12–15

```
12 Инициализирует — : Identifier( InIdentifier )
14 Пустое тело функции.
```

<a id="sym-991601"></a>

## FWidgetContainer::AddBuilder

Source/Developer/WidgetRegistration/Private/Layout/Containers/WidgetContainer.cpp, строка 17 · function

```
FWidgetContainer & FWidgetContainer::AddBuilder(const TSharedRef<FSlateBuilder> & Builder)
```

Границы Ctags · строки 17–21

```
19 Вызывает ChildBuilderArray.Add( Builder )
20 Возвращает *this
```

<a id="sym-991602"></a>

## FWidgetContainer::GetBuilderAtIndex

Source/Developer/WidgetRegistration/Private/Layout/Containers/WidgetContainer.cpp, строка 23 · function

```
TSharedPtr<FSlateBuilder> FWidgetContainer::GetBuilderAtIndex(int32 Index)
```

AST · строки 23–30

```
25 Если ( Index < ChildBuilderArray.Num() )
27   Возвращает ChildBuilderArray[Index]
29 Возвращает nullptr
```

<a id="sym-991603"></a>

## FWidgetContainer::Empty

Source/Developer/WidgetRegistration/Private/Layout/Containers/WidgetContainer.cpp, строка 32 · function

```
void FWidgetContainer::Empty()
```

Передаёт управление ChildBuilderArray.Empty без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 32–35

```
34 Вызывает ChildBuilderArray.Empty()
```

<a id="sym-991604"></a>

## FWidgetContainer::AddBuilder

Source/Developer/WidgetRegistration/Private/Layout/Containers/WidgetContainer.cpp, строка 37 · function

```
FWidgetContainer & FWidgetContainer::AddBuilder(TSharedRef<SWidget> Widget)
```

Границы Ctags · строки 37–41

```
39 Вызывает ChildBuilderArray.Add( MakeShared<FSlateBuilder>( Widget ) )
40 Возвращает *this
```

<a id="sym-991605"></a>

## FWidgetContainer::GenerateWidget

Source/Developer/WidgetRegistration/Private/Layout/Containers/WidgetContainer.cpp, строка 43 · function

```
TSharedPtr<SWidget> FWidgetContainer::GenerateWidget()
```

AST · строки 43–51

```
45 Цикл — for ( int32 ChildBuilderIndex = 0; ChildBuilderIndex < ChildBuilderArray.Num(); ChildBuilderIndex++)
47   Вызывает CreateAndPositionWidgetAtIndex( ChildBuilderIndex )
50 Возвращает MainContentWidget.IsValid() ? MainContentWidget : SNullWidget::NullWidget.ToSharedPtr()
```

<a id="sym-991606"></a>

## FWidgetContainer::UpdateWidget

Source/Developer/WidgetRegistration/Private/Layout/Containers/WidgetContainer.cpp, строка 53 · function

```
void FWidgetContainer::UpdateWidget()
```

AST · строки 53–59

```
55 Цикл — for ( int32 ChildBuilderIndex = 0; ChildBuilderIndex < ChildBuilderArray.Num(); ChildBuilderIndex++)
57   Вызывает ChildBuilderArray[ChildBuilderIndex]->UpdateWidget()
```

<a id="sym-991607"></a>

## FWidgetContainer::SetBuilders

Source/Developer/WidgetRegistration/Private/Layout/Containers/WidgetContainer.cpp, строка 61 · function

```
FWidgetContainer & FWidgetContainer::SetBuilders(TArray<TSharedRef<FSlateBuilder>> Builders)
```

Границы Ctags · строки 61–70

```
63 Вызывает Empty()
65 Перебор — for ( const TSharedRef<FSlateBuilder>& Builder : Builders )
67   Вызывает ChildBuilderArray.Add( Builder )
69 Возвращает *this
```

<a id="sym-991608"></a>

## FWidgetContainerArgs::FWidgetContainerArgs

Source/Developer/WidgetRegistration/Private/Layout/Containers/WidgetContainer.h, строка 19 · prototype

```
FWidgetContainerArgs::FWidgetContainerArgs(FName InIdentifier="FWidgetContainer")
```

[Разбор связанной реализации](symbols-0992.md#sym-991600)

Комментарий исходника

```
The constructor for the widget arguments

@param InIdentifier the identifier for this container
```

<a id="sym-991609"></a>

## FWidgetContainer::FWidgetContainer

Source/Developer/WidgetRegistration/Private/Layout/Containers/WidgetContainer.h, строка 38 · prototype

```
FWidgetContainer::FWidgetContainer(const FWidgetContainerArgs Args)
```

[Разбор связанной реализации](symbols-0992.md#sym-991599)

Комментарий исходника

```
A constructor with const Args which can be used with Presets of extending containers

@param Args the arugments to initializes this container
```

<a id="sym-991610"></a>

## FWidgetContainer::GenerateWidget

Source/Developer/WidgetRegistration/Private/Layout/Containers/WidgetContainer.h, строка 43 · prototype

```
TSharedPtr<SWidget> FWidgetContainer::GenerateWidget()
```

[Разбор связанной реализации](symbols-0992.md#sym-991605)

Комментарий исходника

```
Generates the container and its children.
```

<a id="sym-991611"></a>

## FWidgetContainer::UpdateWidget

Source/Developer/WidgetRegistration/Private/Layout/Containers/WidgetContainer.h, строка 48 · prototype

```
void FWidgetContainer::UpdateWidget()
```

[Разбор связанной реализации](symbols-0992.md#sym-991606)

Комментарий исходника

```
Updates the container and its children.
```

<a id="sym-991612"></a>

## FWidgetContainer::SetBuilders

Source/Developer/WidgetRegistration/Private/Layout/Containers/WidgetContainer.h, строка 56 · prototype

```
FWidgetContainer & FWidgetContainer::SetBuilders(TArray<TSharedRef<FSlateBuilder>> Builders)
```

[Разбор связанной реализации](symbols-0992.md#sym-991607)

Комментарий исходника

```
Sets the FSlateBuilders in Builders as the children of this container to provide the contents of this container. If there were previously any builders in
this container, they will be cleared and these Builders will provide the entire content of this container

@param Widgets the SWidgets that will provide the contents of this container
```

<a id="sym-991613"></a>

## FWidgetContainer::AddBuilder

Source/Developer/WidgetRegistration/Private/Layout/Containers/WidgetContainer.h, строка 63 · prototype

```
FWidgetContainer & FWidgetContainer::AddBuilder(TSharedRef<SWidget> Widget)
```

[Разбор связанной реализации](symbols-0992.md#sym-991604)

Комментарий исходника

```
Converts "Widget" to an FSlateBuilder and adds it to the existing FSlateBuilders in this container

@param Widget the widget to add to this container
```

<a id="sym-991614"></a>

## FWidgetContainer::AddBuilder

Source/Developer/WidgetRegistration/Private/Layout/Containers/WidgetContainer.h, строка 70 · prototype

```
FWidgetContainer & FWidgetContainer::AddBuilder(const TSharedRef<FSlateBuilder> & Builder)
```

[Разбор связанной реализации](symbols-0992.md#sym-991601)

Комментарий исходника

```
Adds Builder to the contents

@param Builder the shared pointer to the FSlateBuilder to add to this container
```

<a id="sym-991615"></a>

## FWidgetContainer::Empty

Source/Developer/WidgetRegistration/Private/Layout/Containers/WidgetContainer.h, строка 75 · prototype

```
void FWidgetContainer::Empty()
```

[Разбор связанной реализации](symbols-0992.md#sym-991603)

Комментарий исходника

```
Clear the container and any widget content within it
```

<a id="sym-991616"></a>

## FWidgetContainer::GetBuilderAtIndex

Source/Developer/WidgetRegistration/Private/Layout/Containers/WidgetContainer.h, строка 88 · prototype

```
TSharedPtr<FSlateBuilder> FWidgetContainer::GetBuilderAtIndex(int32 Index)
```

[Разбор связанной реализации](symbols-0992.md#sym-991602)

Комментарий исходника

```
@return the Builder at index "Index" in ChildBuilderArray

@param Index the index of the builder in ChildBuilderArray to return
```

<a id="sym-991617"></a>

## FWidgetContainer::CreateAndPositionWidgetAtIndex

Source/Developer/WidgetRegistration/Private/Layout/Containers/WidgetContainer.h, строка 95 · prototype

```
void FWidgetContainer::CreateAndPositionWidgetAtIndex(int32 Index)
```

Явное объявление · строки 95–95

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-991618"></a>

## FSeparatorBuilder::GenerateWidget

Source/Developer/WidgetRegistration/Private/Layout/SeparatorBuilder.cpp, строка 5 · function

```
TSharedPtr<SWidget> FSeparatorBuilder::GenerateWidget()
```

AST · строки 5–13

```
7 Возвращает SNew( SSeparator ) .SeparatorImage(Image) .Thickness(Size) .Orientation(Orientation) .Visibility(Visibility) .ColorAndOpacity(SlateColor)
```

<a id="sym-991619"></a>

## FSeparatorBuilder::ToSSeparatorSharedRef

Source/Developer/WidgetRegistration/Private/Layout/SeparatorBuilder.cpp, строка 15 · function

```
TSharedRef<SSeparator> FSeparatorBuilder::ToSSeparatorSharedRef()
```

AST · строки 15–18

```
17 Возвращает StaticCastSharedRef<SSeparator>(GenerateWidget().ToSharedRef())
```

<a id="sym-991620"></a>

## FSeparatorBuilder::operator *

Source/Developer/WidgetRegistration/Private/Layout/SeparatorBuilder.cpp, строка 20 · function

```
TSharedRef<SSeparator> FSeparatorBuilder::operator *()
```

Возвращает результат ToSSeparatorSharedRef без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 20–23

```
22 Возвращает ToSSeparatorSharedRef()
```

<a id="sym-991621"></a>

## FSeparatorBuilder::InitializeSize

Source/Developer/WidgetRegistration/Private/Layout/SeparatorBuilder.cpp, строка 25 · function

```
FSeparatorBuilder & FSeparatorBuilder::InitializeSize(const FSeparatorSize & NewSize)
```

Границы Ctags · строки 25–29

```
27 Записывает в Size значение NewSize.ToFloat()
28 Возвращает *this
```

<a id="sym-991622"></a>

## FSeparatorBuilder::SetColor

Source/Developer/WidgetRegistration/Private/Layout/SeparatorBuilder.cpp, строка 31 · function

```
FSeparatorBuilder & FSeparatorBuilder::SetColor(const EStyleColor & NewColor)
```

Границы Ctags · строки 31–36

```
34 Записывает в SlateColor значение NewColor
35 Возвращает *this
```

<a id="sym-991623"></a>

## FSeparatorBuilder::FSeparatorBuilder

Source/Developer/WidgetRegistration/Private/Layout/SeparatorBuilder.cpp, строка 38 · function

```
FSeparatorBuilder::FSeparatorBuilder(EStyleColor InColor,EOrientation InOrientation,FSeparatorSize InSize,const FSlateBrush * InImage)
```

AST · строки 38–46

```
39 Инициализирует — : FToolElementRegistrationArgs(EToolElement::Separator), Image(InImage), Orientation(InOrientation), SlateColor(InColor), Size(InSize.ToFloat())
45 Пустое тело функции.
```

<a id="sym-991624"></a>

## FSeparatorTemplates::SmallVerticalBackgroundNoBorder

Source/Developer/WidgetRegistration/Private/Layout/SeparatorTemplates.cpp, строка 5 · function

```
FSeparatorBuilder FSeparatorTemplates::SmallVerticalBackgroundNoBorder()
```

AST · строки 5–8

```
7 Возвращает FSeparatorBuilder{ EStyleColor::Background, Orient_Vertical }
```

<a id="sym-991625"></a>

## FSeparatorTemplates::SmallHorizontalBackgroundNoBorder

Source/Developer/WidgetRegistration/Private/Layout/SeparatorTemplates.cpp, строка 10 · function

```
FSeparatorBuilder FSeparatorTemplates::SmallHorizontalBackgroundNoBorder()
```

AST · строки 10–13

```
12 Возвращает FSeparatorBuilder{}
```

<a id="sym-991626"></a>

## FSeparatorTemplates::SmallHorizontalPanelNoBorder

Source/Developer/WidgetRegistration/Private/Layout/SeparatorTemplates.cpp, строка 15 · function

```
FSeparatorBuilder FSeparatorTemplates::SmallHorizontalPanelNoBorder()
```

AST · строки 15–18

```
17 Возвращает FSeparatorBuilder{ EStyleColor::Panel }
```

<a id="sym-991627"></a>

## UBuilderPersistenceManager::Initialize

Source/Developer/WidgetRegistration/Private/Persistence/BuilderPersistenceManager.cpp, строка 15 · function

```
void UBuilderPersistenceManager::Initialize()
```

AST · строки 15–24

```
17 Если (!Instance)
19   Записывает в Instance значение NewObject<UBuilderPersistenceManager>()
20   Вызывает Instance->AddToRoot()
22   Вызывает Instance->LoadEditorConfig()
```

<a id="sym-991628"></a>

## UBuilderPersistenceManager::ShutDown

Source/Developer/WidgetRegistration/Private/Persistence/BuilderPersistenceManager.cpp, строка 26 · function

```
void UBuilderPersistenceManager::ShutDown()
```

AST · строки 26–33

```
28 Если ( UObjectInitialized() )
30   Вызывает Instance->RemoveFromRoot()
32 Записывает в Instance значение nullptr
```

<a id="sym-991629"></a>

## UBuilderPersistenceManager::GetFavoritesNames

Source/Developer/WidgetRegistration/Private/Persistence/BuilderPersistenceManager.cpp, строка 35 · function

```
TArray<FName> UBuilderPersistenceManager::GetFavoritesNames(const UE::DisplayBuilders::FBuilderKey & Key)
```

Возвращает результат GetPersistedArrayOfNames с аргументами  Key, UE::DisplayBuilders::BuilderPersistenceManager::FavoritesSuffix . Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 35–38

```
37 Возвращает GetPersistedArrayOfNames( Key, UE::DisplayBuilders::BuilderPersistenceManager::FavoritesSuffix )
```

<a id="sym-991630"></a>

## UBuilderPersistenceManager::PersistFavoritesNames

Source/Developer/WidgetRegistration/Private/Persistence/BuilderPersistenceManager.cpp, строка 40 · function

```
void UBuilderPersistenceManager::PersistFavoritesNames(const UE::DisplayBuilders::FBuilderKey & Key,TArray<FName> & Favorites)
```

Возвращает результат PersistArrayOfNames с аргументами Key, UE::DisplayBuilders::BuilderPersistenceManager::FavoritesSuffix, Favorites. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 40–43

```
42 Возвращает PersistArrayOfNames(Key, UE::DisplayBuilders::BuilderPersistenceManager::FavoritesSuffix, Favorites)
```

<a id="sym-991631"></a>

## UBuilderPersistenceManager::GetShowButtonLabels

Source/Developer/WidgetRegistration/Private/Persistence/BuilderPersistenceManager.cpp, строка 45 · function

```
bool UBuilderPersistenceManager::GetShowButtonLabels(const UE::DisplayBuilders::FBuilderKey & Key,bool bDefaultValue)
```

Возвращает результат GetPersistedBool с аргументами  Key, UE::DisplayBuilders::BuilderPersistenceManager::ShowButtonLabelsSuffix, bDefaultValue . Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 45–48

```
47 Возвращает GetPersistedBool( Key, UE::DisplayBuilders::BuilderPersistenceManager::ShowButtonLabelsSuffix, bDefaultValue )
```

<a id="sym-991632"></a>

## UBuilderPersistenceManager::PersistShowButtonLabels

Source/Developer/WidgetRegistration/Private/Persistence/BuilderPersistenceManager.cpp, строка 50 · function

```
void UBuilderPersistenceManager::PersistShowButtonLabels(const UE::DisplayBuilders::FBuilderKey & Key,bool bValue)
```

Возвращает результат PersistBool с аргументами  Key, UE::DisplayBuilders::BuilderPersistenceManager::ShowButtonLabelsSuffix, bValue . Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 50–53

```
52 Возвращает PersistBool( Key, UE::DisplayBuilders::BuilderPersistenceManager::ShowButtonLabelsSuffix, bValue )
```

<a id="sym-991633"></a>

## UBuilderPersistenceManager::GetPersistedArrayOfNames

Source/Developer/WidgetRegistration/Private/Persistence/BuilderPersistenceManager.cpp, строка 55 · function

```
TArray<FName> UBuilderPersistenceManager::GetPersistedArrayOfNames(const UE::DisplayBuilders::FBuilderKey & Key,FName PersistenceKeySuffix)
```

AST · строки 55–66

```
57 Если ( !Key.IsNone() && !PersistenceKeySuffix.IsNone() )
59   Если ( const FPersistedNameArray* Settings = SavedNameToPersistedFNameArrayMap.Find( Key.GetKeyWithSuffix( PersistenceKeySuffix ) ) )
61     Возвращает Settings->ArrayOfNamesToPersist
65 Возвращает {}
```

<a id="sym-991634"></a>

## UBuilderPersistenceManager::PersistArrayOfNames

Source/Developer/WidgetRegistration/Private/Persistence/BuilderPersistenceManager.cpp, строка 68 · function

```
void UBuilderPersistenceManager::PersistArrayOfNames(const UE::DisplayBuilders::FBuilderKey & Key,FName PersistenceKeySuffix,TArray<FName> & ArrayOfNamesToPersist)
```

AST · строки 68–79

```
70 Если (PersistenceKeySuffix.IsNone())
72   Завершает вызов без значения
75 Объявляет — FPersistedNameArray& Settings = SavedNameToPersistedFNameArrayMap.Add( Key.GetKeyWithSuffix( PersistenceKeySuffix ) );
77 Записывает в Settings.ArrayOfNamesToPersist значение ArrayOfNamesToPersist
77 Операция — ;
78 Вызывает SaveEditorConfig()
```

<a id="sym-991635"></a>

## UBuilderPersistenceManager::GetPersistedBool

Source/Developer/WidgetRegistration/Private/Persistence/BuilderPersistenceManager.cpp, строка 81 · function

```
bool UBuilderPersistenceManager::GetPersistedBool(const UE::DisplayBuilders::FBuilderKey & Key,FName PersistenceKeySuffix,bool bDefaultValue)
```

AST · строки 81–92

```
83 Если ( !Key.IsNone() && !PersistenceKeySuffix.IsNone() )
85   Если ( const FPersistedBool* BoolSettings = SavedNameToPersistedBoolMap.Find( Key.GetKeyWithSuffix( PersistenceKeySuffix ) ) )
87     Возвращает BoolSettings->PersistedBool
91 Возвращает bDefaultValue
```

<a id="sym-991636"></a>

## UBuilderPersistenceManager::PersistBool

Source/Developer/WidgetRegistration/Private/Persistence/BuilderPersistenceManager.cpp, строка 94 · function

```
void UBuilderPersistenceManager::PersistBool(const UE::DisplayBuilders::FBuilderKey & Key,FName PersistenceKeySuffix,bool bValue)
```

AST · строки 94–104

```
96 Если (PersistenceKeySuffix.IsNone())
98   Завершает вызов без значения
101 Объявляет — FPersistedBool& Settings = SavedNameToPersistedBoolMap.Add( Key.GetKeyWithSuffix( PersistenceKeySuffix ) );
102 Записывает в Settings.PersistedBool значение bValue
103 Вызывает SaveEditorConfig()
```

<a id="sym-991637"></a>

## FBuilderIconKeys::Get

Source/Developer/WidgetRegistration/Private/Styles/BuilderIconKeys.cpp, строка 22 · function

```
const FBuilderIconKeys & FBuilderIconKeys::Get()
```

Границы Ctags · строки 22–26

```
24 Объявляет — static const FBuilderIconKeys Keys;
25 Возвращает Keys
```

<a id="sym-991638"></a>

## FBuilderIconKeys::ZeroStateDefaultMedium

Source/Developer/WidgetRegistration/Private/Styles/BuilderIconKeys.cpp, строка 28 · function

```
const FBuilderIconKey & FBuilderIconKeys::ZeroStateDefaultMedium() const
```

Границы Ctags · строки 28–32

```
30 Объявляет — static const FBuilderIconKey Key( UE::DisplayBuilders::BuilderIconsKeys::Paths::Icons_DataVisualization,UE::DisplayBuilders::BuilderIconsKeys:: Icons::ZeroStateDefault, FBuilderIconSizeKeys::Get().Medium() );
31 Возвращает Key
```

<a id="sym-991639"></a>

## FBuilderIconKeys::ZeroStateFavoritesMedium

Source/Developer/WidgetRegistration/Private/Styles/BuilderIconKeys.cpp, строка 34 · function

```
const FBuilderIconKey & FBuilderIconKeys::ZeroStateFavoritesMedium() const
```

Границы Ctags · строки 34–38

```
36 Объявляет — static const FBuilderIconKey Key( UE::DisplayBuilders::BuilderIconsKeys::Paths::Icons_DataVisualization,UE::DisplayBuilders::BuilderIconsKeys:: Icons::ZeroStateFavorites, FBuilderIconSizeKeys::Get().Medium() );
37 Возвращает Key
```

<a id="sym-991640"></a>

## FBuilderIconKey::GetSlateIcon

Source/Developer/WidgetRegistration/Private/Styles/BuilderIconKeys.cpp, строка 40 · function

```
FSlateIcon FBuilderIconKey::GetSlateIcon() const
```

AST · строки 40–43

```
42 Возвращает FSlateIcon( FBuilderStyleManager::Get().GetStyleSetName(), FileNameWithoutExtension )
```

<a id="sym-991641"></a>

## FBuilderIconKey::FBuilderIconKey

Source/Developer/WidgetRegistration/Private/Styles/BuilderIconKeys.cpp, строка 45 · function

```
FBuilderIconKey::FBuilderIconKey(FString InRelativePathToContainingFolder,const FName InName,const FBuilderIconSizeKey & InSizeKey)
```

AST · строки 45–52

```
45 Инициализирует — : RelativePathToContainingFolder( InRelativePathToContainingFolder ) , Name( InName ) , SizeKey( InSizeKey ) , FileNameWithoutExtension( Name.ToString() + InSizeKey.Name.ToString() ) , RelativePathToFileWithoutExtension( RelativePathToContainingFolder + UE::DisplayBuilders::BuilderIconsKeys::Paths::Slash + FileNameWithoutExtension.ToString() )
51 Пустое тело функции.
```

<a id="sym-991642"></a>

## FBuilderIconKeys::FBuilderIconKeys

Source/Developer/WidgetRegistration/Private/Styles/BuilderIconKeys.cpp, строка 54 · function

```
FBuilderIconKeys::FBuilderIconKeys()
```

AST · строки 54–56

```
55 Пустое тело функции.
```

<a id="sym-991643"></a>

## FBuilderIconKey::InitializeIcon

Source/Developer/WidgetRegistration/Private/Styles/BuilderIconKeys.h, строка 21 · function

```
void FBuilderIconKey::InitializeIcon()
```

AST · строки 21–24

```
23 Записывает в SlateIcon значение FSlateIcon( FBuilderStyleManager::Get().GetStyleSetName(), FileNameWithoutExtension )
```

<a id="sym-991644"></a>

## FBuilderIconKey::GetSlateIcon

Source/Developer/WidgetRegistration/Private/Styles/BuilderIconKeys.h, строка 56 · prototype

```
FSlateIcon FBuilderIconKey::GetSlateIcon() const
```

[Разбор связанной реализации](symbols-0992.md#sym-991640)

Комментарий исходника

```
@return the FSlateIcon for this FBuilderIconKey
```

<a id="sym-991645"></a>

## FBuilderIconKey::FBuilderIconKey

Source/Developer/WidgetRegistration/Private/Styles/BuilderIconKeys.h, строка 70 · prototype

```
FBuilderIconKey::FBuilderIconKey(const FString InRelativePathToContainingFolder,const FName InName,const FBuilderIconSizeKey & InSizeKey)
```

[Разбор связанной реализации](symbols-0992.md#sym-991641)

Комментарий исходника

```
The constructor which takes an FName which provides the identifier for this BuilderIconKey

@param InName the FName which provides the identifier for this BuilderIconKey
@param InRelativePathToContainingFolder the relative path to the containing folder
@param InSizeKey the icon size key for this
```

<a id="sym-991646"></a>

## FBuilderIconKeys::Get

Source/Developer/WidgetRegistration/Private/Styles/BuilderIconKeys.h, строка 83 · prototype

```
const FBuilderIconKeys & FBuilderIconKeys::Get()
```

[Разбор связанной реализации](symbols-0992.md#sym-991637)

Комментарий исходника

```
Gets the FBuilderIconKeys singleton
```

<a id="sym-991647"></a>

## FBuilderIconKeys::ZeroStateDefaultMedium

Source/Developer/WidgetRegistration/Private/Styles/BuilderIconKeys.h, строка 86 · prototype

```
const FBuilderIconKey & FBuilderIconKeys::ZeroStateDefaultMedium() const
```

[Разбор связанной реализации](symbols-0992.md#sym-991638)

Комментарий исходника

```
An Icon for the default Zero State view. This shows a default icon that denotes that there are no items available
```

<a id="sym-991648"></a>

## FBuilderIconKeys::ZeroStateFavoritesMedium

Source/Developer/WidgetRegistration/Private/Styles/BuilderIconKeys.h, строка 89 · prototype

```
const FBuilderIconKey & FBuilderIconKeys::ZeroStateFavoritesMedium() const
```

[Разбор связанной реализации](symbols-0992.md#sym-991639)

Комментарий исходника

```
An Icon for the favorites Zero State view. This shows a zero state favorites icon that denotes that there are no favorites available
```

<a id="sym-991649"></a>

## FBuilderIconKeys::FBuilderIconKeys

Source/Developer/WidgetRegistration/Private/Styles/BuilderIconKeys.h, строка 93 · prototype

```
FBuilderIconKeys::FBuilderIconKeys()
```

[Разбор связанной реализации](symbols-0992.md#sym-991642)

Комментарий исходника

```
private constructor as these keys should map to icons that we include with builder content
```

<a id="sym-991650"></a>

## FBuilderIconSizeKey::FBuilderIconSizeKey

Source/Developer/WidgetRegistration/Private/Styles/BuilderIconSizeKeys.h, строка 20 · prototype

```
FBuilderIconSizeKey::FBuilderIconSizeKey(FString RelativePathToContainingFolder)
```

Комментарий исходника

```
default constructor that initializes the key
```

<a id="sym-991651"></a>

## FBuilderIconSizeKey::FBuilderIconSizeKey

Source/Developer/WidgetRegistration/Private/Styles/BuilderIconSizeKeys.h, строка 43 · function

```
FBuilderIconSizeKey::FBuilderIconSizeKey(const FName InName,const FVector2D InSize)
```

AST · строки 43–47

```
43 Инициализирует — : Name( InName ) , Size( InSize )
46 Пустое тело функции.
```

<a id="sym-991652"></a>

## FBuilderIconSizeKeys::Get

Source/Developer/WidgetRegistration/Private/Styles/BuilderIconSizeKeys.h, строка 56 · prototype

```
const FBuilderIconSizeKeys & FBuilderIconSizeKeys::Get()
```

[Разбор связанной реализации](symbols-0992.md#sym-991657)

<a id="sym-991653"></a>

## FBuilderIconSizeKeys::ExtraSmall

Source/Developer/WidgetRegistration/Private/Styles/BuilderIconSizeKeys.h, строка 58 · function

```
const FBuilderIconSizeKey & FBuilderIconSizeKeys::ExtraSmall() const
```

Границы Ctags · строки 58–62

```
60 Объявляет — static const FBuilderIconSizeKey Key( "ExtraSmall", FVector2D(16, 16) );
61 Возвращает Key
```

<a id="sym-991654"></a>

## FBuilderIconSizeKeys::Small

Source/Developer/WidgetRegistration/Private/Styles/BuilderIconSizeKeys.h, строка 64 · function

```
const FBuilderIconSizeKey & FBuilderIconSizeKeys::Small() const
```

Границы Ctags · строки 64–68

```
66 Объявляет — static const FBuilderIconSizeKey Key( "ExtraSmall", FVector2D(20, 20) );
67 Возвращает Key
```

<a id="sym-991655"></a>

## FBuilderIconSizeKeys::Medium

Source/Developer/WidgetRegistration/Private/Styles/BuilderIconSizeKeys.h, строка 70 · function

```
const FBuilderIconSizeKey & FBuilderIconSizeKeys::Medium() const
```

Границы Ctags · строки 70–74

```
72 Объявляет — static const FBuilderIconSizeKey Key( "ExtraSmall", FVector2D(40, 40) );
73 Возвращает Key
```

<a id="sym-991656"></a>

## FBuilderIconSizeKeys::FBuilderIconSizeKeys

Source/Developer/WidgetRegistration/Private/Styles/BuilderIconSizeKeys.h, строка 77 · prototype

```
FBuilderIconSizeKeys::FBuilderIconSizeKeys()
```

[Разбор связанной реализации](symbols-0992.md#sym-991658)

<a id="sym-991657"></a>

## FBuilderIconSizeKeys::Get

Source/Developer/WidgetRegistration/Private/Styles/BuilderIconSizeKeys.h, строка 80 · function

```
const FBuilderIconSizeKeys & FBuilderIconSizeKeys::Get()
```

Границы Ctags · строки 80–84

```
82 Объявляет — static const FBuilderIconSizeKeys Keys;
83 Возвращает Keys
```

<a id="sym-991658"></a>

## FBuilderIconSizeKeys::FBuilderIconSizeKeys

Source/Developer/WidgetRegistration/Private/Styles/BuilderIconSizeKeys.h, строка 86 · function

```
FBuilderIconSizeKeys::FBuilderIconSizeKeys()
```

AST · строки 86–88

```
87 Пустое тело функции.
```

<a id="sym-991659"></a>

## FBuilderStyleManager::RegisterSlateIcon

Source/Developer/WidgetRegistration/Private/Styles/BuilderStyleManager.cpp, строка 15 · function

```
void FBuilderStyleManager::RegisterSlateIcon(FBuilderIconKey Key)
```

AST · строки 15–19

```
17 Вызывает Set( Key.FileNameWithoutExtension, new CORE_IMAGE_BRUSH_SVG( Key.RelativePathToFileWithoutExtension, Key.SizeKey.Size ))
18 Вызывает Key.InitializeIcon()
```

<a id="sym-991660"></a>

## FBuilderStyleManager::FBuilderStyleManager

Source/Developer/WidgetRegistration/Private/Styles/BuilderStyleManager.cpp, строка 21 · function

```
FBuilderStyleManager::FBuilderStyleManager()
```

AST · строки 21–29

```
22 Инициализирует — : FSlateStyleSet(TEXT("Builder"))
25 Вызывает SetContentRoot(FPaths::EngineContentDir() / TEXT("Editor/Slate/Builders"))
26 Вызывает SetCoreContentRoot(FPaths::EngineContentDir() / TEXT("Slate"))
28 Вызывает FSlateStyleRegistry::RegisterSlateStyle(*this)
```

<a id="sym-991661"></a>

## FBuilderStyleManager::~FBuilderStyleManager

Source/Developer/WidgetRegistration/Private/Styles/BuilderStyleManager.cpp, строка 31 · function

```
FBuilderStyleManager::~FBuilderStyleManager()
```

Передаёт управление FSlateStyleRegistry::UnRegisterSlateStyle с аргументами *this. Сам вызов записан как отдельная инструкция.

AST · строки 31–34

```
33 Вызывает FSlateStyleRegistry::UnRegisterSlateStyle(*this)
```

<a id="sym-991662"></a>

## FBuilderStyleManager::Get

Source/Developer/WidgetRegistration/Private/Styles/BuilderStyleManager.h, строка 15 · function

```
FBuilderStyleManager & FBuilderStyleManager::Get()
```

Границы Ctags · строки 15–19

```
17 Объявляет — static FBuilderStyleManager Instance;
18 Возвращает Instance
```

<a id="sym-991663"></a>

## FBuilderStyleManager::RegisterSlateIcon

Source/Developer/WidgetRegistration/Private/Styles/BuilderStyleManager.h, строка 26 · prototype

```
void FBuilderStyleManager::RegisterSlateIcon(const FBuilderIconKey Key)
```

[Разбор связанной реализации](symbols-0992.md#sym-991659)

Комментарий исходника

```
Given Key, registers the FSlateIcon for it

@param Key the FBuilderIconKey to register the FSlateIcon for
```

<a id="sym-991664"></a>

## FBuilderStyleManager::FBuilderStyleManager

Source/Developer/WidgetRegistration/Private/Styles/BuilderStyleManager.h, строка 28 · prototype

```
FBuilderStyleManager::FBuilderStyleManager()
```

[Разбор связанной реализации](symbols-0992.md#sym-991660)

<a id="sym-991665"></a>

## FSlateBrushTemplates::DragHandle

Source/Developer/WidgetRegistration/Private/Styles/SlateBrushTemplates.cpp, строка 11 · function

```
PRAGMA_DISABLE_DEPRECATION_WARNINGS const FSlateBrush * FSlateBrushTemplates::DragHandle()
```

AST · строки 11–15

```
13 Объявляет — const FSlateBrush* Brush = FCoreStyle::Get().GetBrush("VerticalBoxDragIndicatorShort");
14 Возвращает Brush
```

<a id="sym-991666"></a>

## FSlateBrushTemplates::ThinLineHorizontal

Source/Developer/WidgetRegistration/Private/Styles/SlateBrushTemplates.cpp, строка 17 · function

```
const FSlateBrush * FSlateBrushTemplates::ThinLineHorizontal()
```

Возвращает результат FAppStyle::GetBrush с аргументами  "ThinLine.Horizontal". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 17–20

```
19 Возвращает FAppStyle::GetBrush( "ThinLine.Horizontal")
```

<a id="sym-991667"></a>

## FSlateBrushTemplates::Dropdown

Source/Developer/WidgetRegistration/Private/Styles/SlateBrushTemplates.cpp, строка 22 · function

```
const FSlateBrush * FSlateBrushTemplates::Dropdown()
```

AST · строки 22–26

```
24 Объявляет — static const FSlateColorBrush ColorBrush{ FStyleColors::Dropdown };
25 Возвращает &ColorBrush
```

<a id="sym-991668"></a>

## FSlateBrushTemplates::Transparent

Source/Developer/WidgetRegistration/Private/Styles/SlateBrushTemplates.cpp, строка 28 · function

```
const FSlateBrush * FSlateBrushTemplates::Transparent()
```

AST · строки 28–32

```
30 Объявляет — static const FSlateColorBrush ColorBrush{ FLinearColor::Transparent };
31 Возвращает &ColorBrush
```

<a id="sym-991669"></a>

## FSlateBrushTemplates::Panel

Source/Developer/WidgetRegistration/Private/Styles/SlateBrushTemplates.cpp, строка 34 · function

```
const FSlateBrush * FSlateBrushTemplates::Panel()
```

AST · строки 34–38

```
36 Объявляет — static const FSlateColorBrush ColorBrush{ FStyleColors::Panel };
37 Возвращает &ColorBrush
```

<a id="sym-991670"></a>

## FSlateBrushTemplates::Recessed

Source/Developer/WidgetRegistration/Private/Styles/SlateBrushTemplates.cpp, строка 40 · function

```
const FSlateBrush * FSlateBrushTemplates::Recessed()
```

AST · строки 40–44

```
42 Объявляет — static const FSlateColorBrush ColorBrush{ FStyleColors::Recessed };
43 Возвращает &ColorBrush
```

<a id="sym-991671"></a>

## FSlateBrushTemplates::GetBrushWithColor

Source/Developer/WidgetRegistration/Private/Styles/SlateBrushTemplates.cpp, строка 46 · function

```
const FSlateBrush * FSlateBrushTemplates::GetBrushWithColor(EStyleColor Color)
```

AST · строки 46–51

```
48 Объявляет — const TUniquePtr<FSlateColorBrush>& ColorBrushPtr = EStyleColorToSlateBrushMap.FindOrAdd(Color, MakeUnique<FSlateColorBrush>(Color));
50 Возвращает ColorBrushPtr.Get()
```

<a id="sym-991672"></a>

## FSlateBrushTemplates::Get

Source/Developer/WidgetRegistration/Private/Styles/SlateBrushTemplates.cpp, строка 53 · function

```
FSlateBrushTemplates & FSlateBrushTemplates::Get()
```

Границы Ctags · строки 53–57

```
55 Объявляет — static FSlateBrushTemplates Templates;
56 Возвращает Templates
```

<a id="sym-991673"></a>

## FToolElementRegistrationArgs::UpdateWidget

Source/Developer/WidgetRegistration/Private/ToolElementRegistry.cpp, строка 7 · function

```
void FToolElementRegistrationArgs::UpdateWidget()
```

AST · строки 7–10

```
8 Пустое тело функции.
```

<a id="sym-991674"></a>

## FToolElementRegistrationArgs::ResetWidget

Source/Developer/WidgetRegistration/Private/ToolElementRegistry.cpp, строка 12 · function

```
void FToolElementRegistrationArgs::ResetWidget()
```

AST · строки 12–15

```
13 Пустое тело функции.
```

<a id="sym-991675"></a>

## FToolElementRegistrationArgs::FToolElementRegistrationArgs

Source/Developer/WidgetRegistration/Private/ToolElementRegistry.cpp, строка 17 · function

```
FToolElementRegistrationArgs::FToolElementRegistrationArgs(EToolElement InToolElementType)
```

AST · строки 17–22

```
18 Инициализирует — : ToolElementType(InToolElementType), StyleClassName("Section")
21 Пустое тело функции.
```

<a id="sym-991676"></a>

## FToolElementRegistrationArgs::FToolElementRegistrationArgs

Source/Developer/WidgetRegistration/Private/ToolElementRegistry.cpp, строка 24 · function

```
FToolElementRegistrationArgs::FToolElementRegistrationArgs(FName InStyleClassName)
```

AST · строки 24–28

```
24 Инициализирует — : ToolElementType(EToolElement::Section), StyleClassName(InStyleClassName)
27 Пустое тело функции.
```

<a id="sym-991677"></a>

## FToolElementRegistrationArgs::FToolElementRegistrationArgs

Source/Developer/WidgetRegistration/Private/ToolElementRegistry.cpp, строка 30 · function

```
FToolElementRegistrationArgs::FToolElementRegistrationArgs(UE::DisplayBuilders::FBuilderKey InBuilderKey)
```

AST · строки 30–35

```
30 Инициализирует — : ToolElementType(EToolElement::Section) , StyleClassName( InBuilderKey.ToName() ) , BuilderKey( InBuilderKey )
34 Пустое тело функции.
```

<a id="sym-991678"></a>

## FToolElementRegistrationArgs::GenerateWidget

Source/Developer/WidgetRegistration/Private/ToolElementRegistry.cpp, строка 37 · function

```
TSharedPtr<SWidget> FToolElementRegistrationArgs::GenerateWidget()
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 37–40

```
39 Возвращает nullptr
```

<a id="sym-991679"></a>

## FToolElementRegistrationArgs::GenerateWidgetSharedRef

Source/Developer/WidgetRegistration/Private/ToolElementRegistry.cpp, строка 42 · function

```
TSharedRef<SWidget> FToolElementRegistrationArgs::GenerateWidgetSharedRef()
```

AST · строки 42–49

```
44 Если (TSharedPtr<SWidget> Widget = GenerateWidget())
46   Возвращает Widget.ToSharedRef()
48 Возвращает SNullWidget::NullWidget
```

<a id="sym-991680"></a>

## FToolElementRegistrationKey::FToolElementRegistrationKey

Source/Developer/WidgetRegistration/Private/ToolElementRegistry.cpp, строка 51 · function

```
FToolElementRegistrationKey::FToolElementRegistrationKey(FName InName,EToolElement InToolElementType)
```

AST · строки 51–57

```
51 Инициализирует — : Name(InName), ToolElementType(InToolElementType)
54 Объявляет — FString KeyStr = Name.ToString().AppendChar(' ');
55 Вызывает KeyStr.AppendInt( static_cast<int32>(ToolElementType))
56 Записывает в KeyString значение KeyStr
```

<a id="sym-991681"></a>

## FToolElementRegistrationKey::GetKeyString

Source/Developer/WidgetRegistration/Private/ToolElementRegistry.cpp, строка 59 · function

```
FString FToolElementRegistrationKey::GetKeyString()
```

AST · строки 59–62

```
61 Возвращает KeyString
```

<a id="sym-991682"></a>

## FToolElement::FToolElement

Source/Developer/WidgetRegistration/Private/ToolElementRegistry.cpp, строка 64 · function

```
FToolElement::FToolElement(const FName InName,TSharedRef<FToolElementRegistrationArgs> InBuilderArgs)
```

AST · строки 64–72

```
66 Инициализирует — : FToolElementRegistrationKey( InName, InBuilderArgs->ToolElementType), RegistrationArgs(InBuilderArgs)
71 Пустое тело функции.
```

<a id="sym-991683"></a>

## FToolElement::SetRegistrationArgs

Source/Developer/WidgetRegistration/Private/ToolElementRegistry.cpp, строка 74 · function

```
void FToolElement::SetRegistrationArgs(TSharedRef<FToolElementRegistrationArgs> InRegistrationArgs)
```

Выполняет присваивание RegistrationArgs из InRegistrationArgs. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 74–77

```
76 Записывает в RegistrationArgs значение InRegistrationArgs
```

<a id="sym-991684"></a>

## FToolElement::GenerateWidget

Source/Developer/WidgetRegistration/Private/ToolElementRegistry.cpp, строка 79 · function

```
TSharedRef<SWidget> FToolElement::GenerateWidget()
```

AST · строки 79–82

```
81 Возвращает RegistrationArgs->GenerateWidget().ToSharedRef()
```

<a id="sym-991685"></a>

## FToolElementRegistry::FToolElementRegistry

Source/Developer/WidgetRegistration/Private/ToolElementRegistry.cpp, строка 84 · function

```
FToolElementRegistry::FToolElementRegistry()
```

Передаёт управление ToolElementKeyToToolElementMap.Reset без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 84–87

```
86 Вызывает ToolElementKeyToToolElementMap.Reset()
```

<a id="sym-991686"></a>

## FToolElementRegistry::Get

Source/Developer/WidgetRegistration/Private/ToolElementRegistry.cpp, строка 89 · function

```
FToolElementRegistry & FToolElementRegistry::Get()
```

Границы Ctags · строки 89–93

```
91 Объявляет — static FToolElementRegistry Registry;
92 Возвращает Registry
```

<a id="sym-991687"></a>

## FToolElementRegistry::GetToolElementSP

Source/Developer/WidgetRegistration/Private/ToolElementRegistry.cpp, строка 95 · function

```
TSharedPtr<FToolElement> FToolElementRegistry::GetToolElementSP(FToolElementRegistrationKey & ToolElementKey)
```

AST · строки 95–99

```
97 Объявляет — TSharedPtr<FToolElement>* Element = ToolElementKeyToToolElementMap.Find(*(ToolElementKey.GetKeyString()));
98 Возвращает Element != nullptr ? *Element : nullptr
```

<a id="sym-991688"></a>

## FToolElementRegistry::GenerateWidget

Source/Developer/WidgetRegistration/Private/ToolElementRegistry.cpp, строка 101 · function

```
TSharedRef<SWidget> FToolElementRegistry::GenerateWidget(TSharedRef<FToolElementRegistrationKey> ToolElementKeySR,TSharedPtr<FToolElementRegistrationArgs> RegistrationArgsSP,bool bUpdateRegistrationArgs)
```

AST · строки 101–126

```
106 Если (const TSharedPtr<FToolElement> Element = GetToolElementSP(ToolElementKeySR.Get()))
108   Объявляет — const bool bHasNewRegistrationArgs = RegistrationArgsSP != nullptr;
109   Объявляет — const TSharedRef<FToolElementRegistrationArgs> TempArgsSR = Element->RegistrationArgs;
111   Если (bHasNewRegistrationArgs)
113     Записывает в Element->RegistrationArgs значение RegistrationArgsSP.ToSharedRef()
115   Объявляет — const TSharedPtr<SWidget> Widget = Element->RegistrationArgs->GenerateWidget();
117   Если ( !bUpdateRegistrationArgs && bHasNewRegistrationArgs )
119     Записывает в Element->RegistrationArgs значение TempArgsSR
122   Возвращает Widget != nullptr && Widget.IsValid() ? Widget.ToSharedRef() : SNullWidget::NullWidget
125 Возвращает SNullWidget::NullWidget
```

<a id="sym-991689"></a>

## FToolElementRegistry::RegisterElement

Source/Developer/WidgetRegistration/Private/ToolElementRegistry.cpp, строка 129 · function

```
void FToolElementRegistry::RegisterElement(const TSharedRef<FToolElement> ToolElement)
```

AST · строки 129–132

```
131 Вызывает ToolElementKeyToToolElementMap.Add(*ToolElement->GetKeyString(), ToolElement)
```

<a id="sym-991690"></a>

## FToolElementRegistry::UnregisterElement

Source/Developer/WidgetRegistration/Private/ToolElementRegistry.cpp, строка 134 · function

```
void FToolElementRegistry::UnregisterElement(const TSharedRef<FToolElement> ToolElement)
```

AST · строки 134–137

```
136 Вызывает ToolElementKeyToToolElementMap.Remove(*ToolElement->GetKeyString())
```

<a id="sym-991691"></a>

## FToolbarRegistrationArgs::FToolbarRegistrationArgs

Source/Developer/WidgetRegistration/Private/ToolbarRegistrationArgs.cpp, строка 6 · function

```
FToolbarRegistrationArgs::FToolbarRegistrationArgs(TSharedRef<FToolBarBuilder> InToolBarBuilder)
```

AST · строки 6–11

```
6 Инициализирует — : FToolElementRegistrationArgs(EToolElement::Toolbar), ToolBarBuilder(InToolBarBuilder)
9 Пустое тело функции.
```

<a id="sym-991692"></a>

## FToolbarRegistrationArgs::GenerateWidget

Source/Developer/WidgetRegistration/Private/ToolbarRegistrationArgs.cpp, строка 13 · function

```
TSharedPtr<SWidget> FToolbarRegistrationArgs::GenerateWidget()
```

Возвращает результат ToolBarBuilder->MakeWidget без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 13–16

```
15 Возвращает ToolBarBuilder->MakeWidget()
```

<a id="sym-991693"></a>

## FEditablePalette::IsInPalette

Source/Developer/WidgetRegistration/Private/ToolkitBuilder.cpp, строка 19 · function

```
bool FEditablePalette::IsInPalette(const FName CommandName) const
```

AST · строки 19–22

```
21 Возвращает this->PaletteCommandNameArray.Contains(CommandName.ToString())
```

<a id="sym-991694"></a>

## FEditablePalette::GetPaletteCommandNames

Source/Developer/WidgetRegistration/Private/ToolkitBuilder.cpp, строка 24 · function

```
TArray<FString> FEditablePalette::GetPaletteCommandNames() const
```

AST · строки 24–27

```
26 Возвращает PaletteCommandNameArray
```

<a id="sym-991695"></a>

## FEditablePalette::AddCommandToPalette

Source/Developer/WidgetRegistration/Private/ToolkitBuilder.cpp, строка 29 · function

```
void FEditablePalette::AddCommandToPalette(const FString CommandNameString)
```

AST · строки 29–36

```
31 Вызывает PaletteCommandNameArray.Add(CommandNameString)
33 Вызывает SaveToConfig()
35 Вызывает OnPaletteEdited.ExecuteIfBound()
```

<a id="sym-991696"></a>

## FEditablePalette::RemoveCommandFromPalette

Source/Developer/WidgetRegistration/Private/ToolkitBuilder.cpp, строка 38 · function

```
void FEditablePalette::RemoveCommandFromPalette(const FString CommandNameString)
```

AST · строки 38–45

```
40 Вызывает PaletteCommandNameArray.Remove(CommandNameString)
42 Вызывает SaveToConfig()
44 Вызывает OnPaletteEdited.ExecuteIfBound()
```

<a id="sym-991697"></a>

## FEditablePalette::SaveToConfig

Source/Developer/WidgetRegistration/Private/ToolkitBuilder.cpp, строка 47 · function

```
void FEditablePalette::SaveToConfig()
```

AST · строки 47–61

```
49 Если (GetConfigManager.IsBound())
51   Объявляет — IEditableToolPaletteConfigManager* ConfigManager = GetConfigManager.Execute();
52   Если (ConfigManager)
54     Если (FEditableToolPaletteSettings* Config = ConfigManager->GetMutablePaletteConfig(EditablePaletteName))
56       Записывает в Config->PaletteCommandNames значение PaletteCommandNameArray
57       Вызывает ConfigManager->SavePaletteConfig(EditablePaletteName)
```

<a id="sym-991698"></a>

## FEditablePalette::LoadFromConfig

Source/Developer/WidgetRegistration/Private/ToolkitBuilder.cpp, строка 63 · function

```
void FEditablePalette::LoadFromConfig()
```

AST · строки 63–75

```
65 Если (GetConfigManager.IsBound())
67   Если (IEditableToolPaletteConfigManager* ConfigManager = GetConfigManager.Execute())
69     Если (FEditableToolPaletteSettings* Config = ConfigManager->GetMutablePaletteConfig(EditablePaletteName))
71       Записывает в PaletteCommandNameArray значение Config->PaletteCommandNames
```

<a id="sym-991699"></a>

## FToolkitBuilderArgs::FToolkitBuilderArgs

Source/Developer/WidgetRegistration/Private/ToolkitBuilder.cpp, строка 77 · function

```
FToolkitBuilderArgs::FToolkitBuilderArgs(const FName InToolbarCustomizationName)
```

AST · строки 77–81

```
77 Инициализирует — : FCategoryDrivenContentBuilderArgs(InToolbarCustomizationName) , ToolbarCustomizationName(InToolbarCustomizationName)
80 Пустое тело функции.
```

<a id="sym-991700"></a>

## FEditablePalette::FEditablePalette

Source/Developer/WidgetRegistration/Private/ToolkitBuilder.cpp, строка 83 · function

```
FEditablePalette::FEditablePalette(TSharedPtr<FUICommandInfo> InLoadToolPaletteAction,TSharedPtr<FUICommandInfo> InAddToPaletteAction,TSharedPtr<FUICommandInfo> InRemoveFromPaletteAction,FName InEditablePaletteName,FGetEditableToolPaletteConfigManager InGetConfigManager)
```

AST · строки 83–95

```
87 Инициализирует — : FToolPalette(InLoadToolPaletteAction, {}), AddToPaletteAction(InAddToPaletteAction), RemoveFromPaletteAction(InRemoveFromPaletteAction), EditablePaletteName(InEditablePaletteName), GetConfigManager(InGetConfigManager)
94 Вызывает LoadFromConfig()
```

<a id="sym-991701"></a>

## FToolkitBuilder::FToolkitBuilder

Source/Developer/WidgetRegistration/Private/ToolkitBuilder.cpp, строка 98 · function

```
FToolkitBuilder::FToolkitBuilder(FToolkitBuilderArgs & Args)
```

AST · строки 98–107

```
98 Инициализирует — : FCategoryDrivenContentBuilderBase(Args), ToolkitCommandList(Args.ToolkitCommandList), SelectedCategoryTitleVisibility(Args.SelectedCategoryTitleVisibility), ToolkitSections(Args.ToolkitSections)
104 Объявляет — const bool bInitLoadToolPaletteMap = true;
105 Вызывает InitializeCategoryToolbar( bInitLoadToolPaletteMap )
106 Вызывает ResetWidget()
```

<a id="sym-991702"></a>

## FToolkitBuilder::~FToolkitBuilder

Source/Developer/WidgetRegistration/Private/ToolkitBuilder.cpp, строка 109 · function

```
FToolkitBuilder::~FToolkitBuilder()
```

AST · строки 109–115

```
111 Перебор — for (const TSharedRef<FToolElement>& PaletteElement : ToolPaletteElementArray)
113   Вызывает ToolRegistry.UnregisterElement(PaletteElement)
```

<a id="sym-991703"></a>

## FToolkitBuilder::FToolkitBuilder

Source/Developer/WidgetRegistration/Private/ToolkitBuilder.cpp, строка 117 · function

```
FToolkitBuilder::FToolkitBuilder(FName InToolbarCustomizationName,TSharedPtr<FUICommandList> InToolkitCommandList,TSharedPtr<FToolkitSections> InToolkitSections)
```

AST · строки 117–127

```
120 Инициализирует — : FCategoryDrivenContentBuilderBase("FToolkitBuilder"), ToolbarCustomizationName(InToolbarCustomizationName), ToolkitCommandList(InToolkitCommandList), ToolkitSections(InToolkitSections)
126 Вызывает ResetWidget()
```

<a id="sym-991704"></a>

## FToolkitBuilder::GetCommandsForEditablePalette

Source/Developer/WidgetRegistration/Private/ToolkitBuilder.cpp, строка 129 · function

```
void FToolkitBuilder::GetCommandsForEditablePalette(TSharedRef<FEditablePalette> EditablePalette,TArray<TSharedPtr<const FUICommandInfo>> & OutCommands)
```

AST · строки 129–147

```
131 Объявляет — TArray<FString> CommandNames = EditablePalette->GetPaletteCommandNames();
133 Перебор — for(const FString& CommandName : CommandNames)
135   Если (TSharedPtr<const FUICommandInfo>* FoundCommand = PaletteCommandInfos.Find(CommandName))
137     Если (*FoundCommand)
139       Вызывает OutCommands.Add(*FoundCommand)
141     Иначе
143       Вызывает UE_LOGF(LogTemp, Display, "%ls: Could not find Favorited Tool %ls", *ToolbarCustomizationName.ToString(), *CommandName)
```

<a id="sym-991705"></a>

## FToolkitBuilder::GetActivePaletteName

Source/Developer/WidgetRegistration/Private/ToolkitBuilder.cpp, строка 149 · function

```
FName FToolkitBuilder::GetActivePaletteName() const
```

AST · строки 149–156

```
151 Если (ActivePalette.IsValid() && ActivePalette->LoadToolPaletteAction.IsValid())
153   Возвращает ActivePalette->LoadToolPaletteAction->GetCommandName()
155 Возвращает NAME_None
```

<a id="sym-991706"></a>

## FToolkitBuilder::AddPalette

Source/Developer/WidgetRegistration/Private/ToolkitBuilder.cpp, строка 158 · function

```
void FToolkitBuilder::AddPalette(TSharedPtr<FEditablePalette> Palette)
```

AST · строки 158–163

```
160 Вызывает Palette->OnPaletteEdited.BindSP(this, &FToolkitBuilder::OnEditablePaletteEdited, Palette.ToSharedRef())
161 Вызывает EditablePalettesArray.Add(Palette.ToSharedRef())
162 Вызывает AddPalette(StaticCastSharedRef<FToolPalette>(Palette.ToSharedRef()) )
```

<a id="sym-991707"></a>

## FToolkitBuilder::AddPalette

Source/Developer/WidgetRegistration/Private/ToolkitBuilder.cpp, строка 165 · function

```
void FToolkitBuilder::AddPalette(TSharedPtr<FToolPalette> Palette)
```

AST · строки 165–187

```
167 Перебор — for (TSharedRef<FButtonArgs> Button : Palette->PaletteActions)
169   Вызывает PaletteCommandNameToButtonArgsMap.Add(Button->Command->GetCommandName().ToString(), Button)
170   Вызывает PaletteCommandInfos.Add(Button->Command->GetCommandName().ToString(), Button->Command)
172 Объявляет — const FName CommandName = Palette->LoadToolPaletteAction->GetCommandName();
173 Вызывает LoadCommandNameToToolPaletteMap.Add(CommandName.ToString(), Palette)
174 Вызывает LoadCommandArray.Add( CommandName )
176 Вызывает LoadToolPaletteCommandList->MapAction( Palette->LoadToolPaletteAction, FExecuteAction::CreateSP(SharedThis(this), &FToolkitBuilder::TogglePalette, Palette), FCanExecuteAction(), FGetActionCheckState::CreateSP(SharedThis(this), &FToolkitBuilder::IsActiveToolPalette, Palette->LoadToolPaletteAction->GetCommandName()) )
186 Вызывает LoadPaletteToolBarBuilder->AddToolBarButton(Palette->LoadToolPaletteAction)
```

<a id="sym-991708"></a>

## FToolkitBuilder::IsActiveToolPalette

Source/Developer/WidgetRegistration/Private/ToolkitBuilder.cpp, строка 189 · function

```
ECheckBoxState FToolkitBuilder::IsActiveToolPalette(FName CommandName) const
```

AST · строки 189–194

```
191 Возвращает (ActivePalette && ActivePalette->LoadToolPaletteAction->GetCommandName() == CommandName) ? ECheckBoxState::Checked : ECheckBoxState::Unchecked
```

<a id="sym-991709"></a>

## FToolkitBuilder::UpdateEditablePalette

Source/Developer/WidgetRegistration/Private/ToolkitBuilder.cpp, строка 196 · function

```
void FToolkitBuilder::UpdateEditablePalette(TSharedRef<FEditablePalette> Palette)
```

AST · строки 196–210

```
198 Вызывает Palette->PaletteActions.Empty()
200 Объявляет — TArray<FString> PaletteComandNameArray = Palette->GetPaletteCommandNames();
202 Перебор — for (const FString& Key : PaletteComandNameArray)
204   Если (const TSharedPtr<FButtonArgs>* FoundButton = PaletteCommandNameToButtonArgsMap.Find(Key))
206     Объявляет — const TSharedRef<FButtonArgs> Button = (*FoundButton).ToSharedRef();
207     Вызывает Palette->PaletteActions.Add(Button)
```

<a id="sym-991710"></a>

## FToolkitBuilder::OnEditablePaletteEdited

Source/Developer/WidgetRegistration/Private/ToolkitBuilder.cpp, строка 212 · function

```
void FToolkitBuilder::OnEditablePaletteEdited(TSharedRef<FEditablePalette> EditablePalette)
```

AST · строки 212–222

```
214 Вызывает UpdateEditablePalette(EditablePalette)
218 Если ( ActivePalette == EditablePalette )
220   Вызывает CreatePalette(EditablePalette)
```

<a id="sym-991711"></a>

## FToolkitBuilder::UpdateWidget

Source/Developer/WidgetRegistration/Private/ToolkitBuilder.cpp, строка 224 · function

```
void FToolkitBuilder::UpdateWidget()
```

AST · строки 224–230

```
226 Перебор — for (const TSharedRef<FEditablePalette>& EditablePalette : EditablePalettesArray)
228   Вызывает UpdateEditablePalette(EditablePalette)
```

<a id="sym-991712"></a>

## FToolkitBuilder::ToggleCommandInPalette

Source/Developer/WidgetRegistration/Private/ToolkitBuilder.cpp, строка 232 · function

```
void FToolkitBuilder::ToggleCommandInPalette(TSharedRef<FEditablePalette> Palette,FString CommandNameString)
```

AST · строки 232–242

```
234 Если (!Palette->IsInPalette(FName(CommandNameString)))
236   Вызывает Palette->AddCommandToPalette(CommandNameString)
238 Иначе
240   Вызывает Palette->RemoveCommandFromPalette(CommandNameString)
```

<a id="sym-991713"></a>

## FToolkitBuilder::HasActivePalette

Source/Developer/WidgetRegistration/Private/ToolkitBuilder.cpp, строка 244 · function

```
bool FToolkitBuilder::HasActivePalette() const
```

Результат определяет оператор != для левого операнда ActivePalette и правого операнда nullptr.

AST · строки 244–247

```
246 Возвращает ActivePalette != nullptr
```

<a id="sym-991714"></a>

## FToolkitBuilder::InitializeCategoryToolbar

Source/Developer/WidgetRegistration/Private/ToolkitBuilder.cpp, строка 249 · function

```
void FToolkitBuilder::InitializeCategoryToolbar()
```

AST · строки 249–253

```
251 Объявляет — const bool bInitializeToolbar = false;
252 Вызывает InitializeCategoryToolbar( bInitializeToolbar )
```

<a id="sym-991715"></a>

## FToolkitBuilder::InitializeCategoryToolbar

Source/Developer/WidgetRegistration/Private/ToolkitBuilder.cpp, строка 255 · function

```
void FToolkitBuilder::InitializeCategoryToolbar(bool bInitLoadToolPaletteMap)
```

AST · строки 255–287

```
258 Объявляет — const bool bForceSmallIcons = true;
259 Записывает в Style значение FToolkitStyle::Get().GetWidgetStyle<FToolkitWidgetStyle>("FToolkitWidgetStyle")
260 Записывает в LoadToolPaletteCommandList значение MakeShareable(new FUICommandList)
261 Записывает в LoadPaletteToolBarBuilder значение MakeShared<FVerticalToolBarBuilder>(LoadToolPaletteCommandList, FMultiBoxCustomization::None, TSharedPtr<FExtender>(), bForceSmallIcons)
263 Вызывает LoadPaletteToolBarBuilder->SetLabelVisibility( CategoryButtonLabelVisibility )
264 Объявляет — const FName StyleName = GetCategoryToolBarStyleName();
265 Вызывает LoadPaletteToolBarBuilder->SetStyle(&FAppStyle::Get(), StyleName )
267 Вызывает EditablePalettesArray.Reset()
269 Если (bInitLoadToolPaletteMap)
271   Вызывает LoadCommandNameToPaletteToolbarBuilderMap.Reset()
273 Иначе
275   Объявляет — TArray<FString> Keys;
276   Вызывает LoadCommandNameToToolPaletteMap.GetKeys(Keys)
277   Перебор — for ( const FString& Name : Keys)
279     Объявляет — const TSharedPtr<FToolPalette>* Palette = LoadCommandNameToToolPaletteMap.Find(Name);
280     Если (Palette)
282       Вызывает AddPalette(*Palette)
```

<a id="sym-991716"></a>

## FToolkitBuilder::SetCategoryToolbarVisibility

Source/Developer/WidgetRegistration/Private/ToolkitBuilder.cpp, строка 289 · function

```
void FToolkitBuilder::SetCategoryToolbarVisibility(EVisibility Visibility)
```

Выполняет присваивание CategoryToolbarVisibility из Visibility. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 289–292

```
291 Записывает в CategoryToolbarVisibility значение Visibility
```

<a id="sym-991717"></a>

## FToolkitBuilder::TogglePalette

Source/Developer/WidgetRegistration/Private/ToolkitBuilder.cpp, строка 294 · function

```
void FToolkitBuilder::TogglePalette(TSharedPtr<FToolPalette> Palette)
```

AST · строки 294–320

```
296 Объявляет — const FName CommandName = Palette->LoadToolPaletteAction->GetCommandName();
298 Если (ActivePalette && ActivePalette->LoadToolPaletteAction->GetCommandName() == CommandName)
300   Выбор ветви — switch (CategoryReclickBehavior)
302     Ветка ECategoryReclickBehavior::NoEffect
303       Завершает вызов без значения
304     Ветка ECategoryReclickBehavior::ToggleOff
305       Записывает в ActivePalette значение nullptr
306       Вызывает ResetToolPaletteWidget()
307       Завершает вызов без значения
308     Ветка ECategoryReclickBehavior::TreatAsChanged
310       Выходит из ближайшего цикла или switch — break;
311     Ветка default
312       Вызывает ensure(false)
316 Вызывает CreatePalette(Palette)
319 Вызывает OnActivePaletteChanged.Broadcast()
```

<a id="sym-991718"></a>

## FToolkitBuilder::CreatePalette

Source/Developer/WidgetRegistration/Private/ToolkitBuilder.cpp, строка 322 · function

```
void FToolkitBuilder::CreatePalette(TSharedPtr<FToolPalette> Palette)
```

AST · строки 322–369

```
324 Если (!Palette)
326   Завершает вызов без значения
329 Объявляет — const FName CommandName = Palette->LoadToolPaletteAction->GetCommandName();
330 Записывает в ActivePalette значение Palette
331 Вызывает ResetToolPaletteWidget()
332 Объявляет — const TSharedPtr<FSlimHorizontalUniformToolBarBuilder> PaletteToolbarBuilder = MakeShareable(new FSlimHorizontalUniformToolBarBuilder(ToolkitCommandList, FMultiBoxCustomization(ToolbarCustomizationName)));
336 Объявляет — const TSharedPtr<FToolbarRegistrationArgs> RegistrationArgs = MakeShareable<FToolbarRegistrationArgs>( new FToolbarRegistrationArgs(PaletteToolbarBuilder.ToSharedRef()));
338 Объявляет — FToolElementRegistrationKey Key = FToolElementRegistrationKey(CommandName, EToolElement::Toolbar);
339 Объявляет — TSharedPtr<FToolElement> Element = ToolRegistry.GetToolElementSP(Key);
341 Если (!Element)
343   Записывает в Element значение MakeShareable( new FToolElement(Palette->LoadToolPaletteAction->GetCommandName(), RegistrationArgs.ToSharedRef()))
346   Вызывает ToolRegistry.RegisterElement(Element.ToSharedRef())
349 Вызывает Element->SetRegistrationArgs(RegistrationArgs.ToSharedRef())
351 Вызывает LoadCommandNameToPaletteToolbarBuilderMap.Add(Palette->LoadToolPaletteAction->GetCommandName(), PaletteToolbarBuilder.ToSharedRef())
352 Вызывает ToolPaletteElementArray.Add(Element.ToSharedRef())
354 Вызывает PaletteToolbarBuilder->SetStyle(&FAppStyle::Get(), "SlimPaletteToolBar")
356 Перебор — for (TSharedRef<FButtonArgs> PaletteButton : Palette->PaletteActions)
358   Записывает в PaletteButton->CommandList значение ToolkitCommandList
359   Записывает в PaletteButton->UserInterfaceActionType значение (PaletteButton->UserInterfaceActionType != EUserInterfaceActionType::None) ? PaletteButton->UserInterfaceActionType : EUserInterfaceActionType::ToggleButton
362   Вызывает PaletteButton->OnGetMenuContent.BindSP(SharedThis(this), &FToolkitBuilder::GetContextMenuContent, PaletteButton->Command->GetCommandName())
365   Вызывает PaletteToolbarBuilder->AddToolBarButton(PaletteButton.Get())
367 Вызывает CreatePaletteWidget(*Palette.Get(), *Element.Get())
368 Вызывает LoadPaletteToolBarBuilder->SetLastSelectedCommandIndex( LoadCommandArray.IndexOfByKey(Palette->LoadToolPaletteAction->GetCommandName()) )
```

<a id="sym-991719"></a>

## FToolkitBuilder::CreatePaletteWidget

Source/Developer/WidgetRegistration/Private/ToolkitBuilder.cpp, строка 371 · function

```
void FToolkitBuilder::CreatePaletteWidget(FToolPalette & Palette,FToolElement & Element)
```

AST · строки 371–403

```
373 Операция — ToolPaletteWidget->AddSlot() .HAlign(HAlign_Fill) .Padding(0.f) .FillHeight(1.0f) [ SNew(SBorder) .Padding(Style.TitlePadding) .VAlign(VAlign_Center) .Visibility( SelectedCategoryTitleVisibility ) .BorderImage(&Style.TitleBackgroundBrush) .HAlign(HAlign_Left) [ SNew(STextBlock) .Justification(ETextJustify::Left) .Font(Style.TitleFont) .Text(Palette.LoadToolPaletteAction->GetLabel()) .ColorAndOpacity(Style.TitleForegroundColor) ]]
394 Объявляет — TSharedPtr<SWidget> PaletteButtonsWidget = Element.GenerateWidget();
395 Вызывает PaletteButtonsWidget->SetVisibility(TAttribute<EVisibility>::CreateSP(this, &FToolkitBuilder::GetActivePaletteCommandsVisibility))
397 Операция — ToolPaletteWidget->AddSlot() .HAlign(HAlign_Fill) .AutoHeight() [ PaletteButtonsWidget.ToSharedRef() ]
```

<a id="sym-991720"></a>

## FToolkitBuilder::GetToolPaletteWidget

Source/Developer/WidgetRegistration/Private/ToolkitBuilder.cpp, строка 405 · function

```
TSharedRef<SWidget> FToolkitBuilder::GetToolPaletteWidget() const
```

Возвращает результат ToolPaletteWidget->AsShared без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 405–408

```
407 Возвращает ToolPaletteWidget->AsShared()
```

<a id="sym-991721"></a>

## FToolkitBuilder::GetContextMenuContent

Source/Developer/WidgetRegistration/Private/ToolkitBuilder.cpp, строка 410 · function

```
TSharedRef<SWidget> FToolkitBuilder::GetContextMenuContent(const FName CommandName)
```

AST · строки 410–430

```
412 Объявляет — FMenuBuilder MenuBuilder(true, nullptr);
414 Перебор — for (const TSharedRef<FEditablePalette>& EditablePalette : EditablePalettesArray)
416   Объявляет — const FUIAction ItemAction(FExecuteAction::CreateSP( SharedThis(this), &FToolkitBuilder::ToggleCommandInPalette, EditablePalette, CommandName.ToString()));
420   Объявляет — const FText LoadPaletteActionCommandLabelFText = EditablePalette->LoadToolPaletteAction->GetLabel();
421   Объявляет — const FText& ItemText = EditablePalette->IsInPalette(CommandName) ? FText::Format(LOCTEXT("RemoveFromPalette", "Remove from {0}"), LoadPaletteActionCommandLabelFText) : FText::Format(LOCTEXT("AddToPalette", "Add to {0}"), LoadPaletteActionCommandLabelFText);
425   Вызывает MenuBuilder.AddMenuEntry(ItemText, ItemText, FSlateIcon(), ItemAction)
429 Возвращает MenuBuilder.MakeWidget()
```

<a id="sym-991722"></a>

## FToolkitBuilder::ResetWidget

Source/Developer/WidgetRegistration/Private/ToolkitBuilder.cpp, строка 432 · function

```
void FToolkitBuilder::ResetWidget()
```

AST · строки 432–437

```
434 Объявляет — const bool bInitLoadToolPaletteMap = true;
435 Вызывает InitializeCategoryToolbar( bInitLoadToolPaletteMap )
436 Записывает в ToolPaletteWidget значение SNew(SVerticalBox)
```

<a id="sym-991723"></a>

## FToolkitBuilder::ResetToolPaletteWidget

Source/Developer/WidgetRegistration/Private/ToolkitBuilder.cpp, строка 439 · function

```
void FToolkitBuilder::ResetToolPaletteWidget()
```

AST · строки 439–447

```
441 Если (ToolPaletteWidget)
443   Вызывает ToolPaletteWidget->ClearChildren()
444   Завершает вызов без значения
446 Записывает в ToolPaletteWidget значение SNew(SVerticalBox)
```

<a id="sym-991724"></a>

## FToolkitBuilder::HasSelectedToolSet

Source/Developer/WidgetRegistration/Private/ToolkitBuilder.cpp, строка 449 · function

```
bool FToolkitBuilder::HasSelectedToolSet() const
```

Возвращает результат HasActivePalette без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 449–452

```
451 Возвращает HasActivePalette()
```

<a id="sym-991725"></a>

## FToolkitBuilder::SetActivePaletteOnLoad

Source/Developer/WidgetRegistration/Private/ToolkitBuilder.cpp, строка 454 · function

```
void FToolkitBuilder::SetActivePaletteOnLoad(const FUICommandInfo * Command)
```

AST · строки 454–460

```
456 Если (const TSharedPtr<FToolPalette>* LoadPalette = LoadCommandNameToToolPaletteMap.Find(Command->GetCommandName().ToString()))
458   Вызывает CreatePalette(*LoadPalette)
```

<a id="sym-991726"></a>

## FToolkitBuilder::SetActiveToolDisplayName

Source/Developer/WidgetRegistration/Private/ToolkitBuilder.cpp, строка 462 · function

```
void FToolkitBuilder::SetActiveToolDisplayName(FText InActiveToolDisplayName)
```

Выполняет присваивание ActiveToolDisplayName из InActiveToolDisplayName. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 462–465

```
464 Записывает в ActiveToolDisplayName значение InActiveToolDisplayName
```

<a id="sym-991727"></a>

## FToolkitBuilder::GetActiveToolDisplayName

Source/Developer/WidgetRegistration/Private/ToolkitBuilder.cpp, строка 467 · function

```
FText FToolkitBuilder::GetActiveToolDisplayName() const
```

AST · строки 467–470

```
469 Возвращает ActiveToolDisplayName
```

<a id="sym-991728"></a>

## FToolkitBuilder::GetActiveToolTitleVisibility

Source/Developer/WidgetRegistration/Private/ToolkitBuilder.cpp, строка 472 · function

```
EVisibility FToolkitBuilder::GetActiveToolTitleVisibility() const
```

AST · строки 472–475

```
474 Возвращает ActiveToolDisplayName.IsEmpty() ? EVisibility::Collapsed : EVisibility::Visible
```

<a id="sym-991729"></a>

## FToolkitBuilder::UpdateContentForCategory

Source/Developer/WidgetRegistration/Private/ToolkitBuilder.cpp, строка 477 · function

```
void FToolkitBuilder::UpdateContentForCategory(FName InActiveCategoryName,FText InActiveCategoryText)
```

AST · строки 477–611

```
479 Объявляет — TSharedPtr<SHorizontalBox> ToolNameHeaderBox;
481 Если ( !MainContentVerticalBox.IsValid() )
483   Завершает вызов без значения
486 Если (ToolkitSections->ModeWarningArea)
488   Операция — MainContentVerticalBox->AddSlot() .AutoHeight() .HAlign(HAlign_Fill) .Padding(5) [ ToolkitSections->ModeWarningArea->AsShared() ]
497 Если (ToolkitSections->Header)
499   Операция — MainContentVerticalBox->AddSlot() .AutoHeight() .HAlign(HAlign_Fill) .Padding(0) [ ToolkitSections->Header->AsShared() ]
508 Операция — MainContentVerticalBox->AddSlot() .AutoHeight() .HAlign(HAlign_Fill) .Padding(0) [ GetToolPaletteWidget() ]
516 Операция — MainContentVerticalBox->AddSlot() .AutoHeight() [ *FSeparatorTemplates::SmallHorizontalBackgroundNoBorder().BindVisibility( TAttribute<EVisibility>::CreateLambda([this] () { return ActivePaletteButtonVisibility; }))]
521 Операция — MainContentVerticalBox->AddSlot() .AutoHeight() .HAlign(HAlign_Fill) .Padding(0) [ SNew(SBorder) .HAlign(HAlign_Fill) .Padding(Style.ActiveToolTitleBorderPadding) .BorderImage(&Style.ToolDetailsBackgroundBrush) [ SNew(SBorder) .Visibility(SharedThis(this), &FToolkitBuilder::GetActiveToolTitleVisibility) .BorderImage(&Style.TitleBackgroundBrush) .Padding(Style.ToolContextTextBlockPadding) [ SAssignNew(ToolNameHeaderBox, SHorizontalBox) +SHorizontalBox::Slot() .Padding(0) .VAlign(EVerticalAlignment::VAlign_Center) .HAlign(EHorizontalAlignment::HAlign_Left) [ SNew(STextBlock) .Justification(ETextJustify::Left) .Margin(0) .Font(Style.TitleFont) .Text(TAttribute<FText>(SharedThis(this), &FToolkitBuilder::GetActiveToolDisplayName)) .ColorAndOpacity(Style.TitleForegroundColor) ] ] ] ]
554 Если (ToolkitSections->ToolPresetArea)
556   Операция — ToolNameHeaderBox->AddSlot() .HAlign(EHorizontalAlignment::HAlign_Right) [ ToolkitSections->ToolPresetArea->AsShared() ]
563 Если (ToolkitSections->ToolWarningArea)
565   Операция — MainContentVerticalBox->AddSlot() .AutoHeight() .HAlign(HAlign_Fill) .Padding(5) [ ToolkitSections->ToolWarningArea->AsShared() ]
574 Если (ToolkitSections->ToolHeader)
576   Операция — MainContentVerticalBox->AddSlot() .AutoHeight() .HAlign(HAlign_Fill) .Padding(0) [ ToolkitSections->ToolHeader->AsShared() ]
585 Если (ToolkitSections->DetailsView)
587   Операция — MainContentVerticalBox->AddSlot() .HAlign(HAlign_Fill) .FillHeight(1.f) [ SNew(SBorder) .BorderImage(&Style.ToolDetailsBackgroundBrush) .Padding(0.f, 2.f, 0.f, 2.f) [ ToolkitSections->DetailsView->AsShared() ] ]
600 Если (ToolkitSections->Footer)
602   Операция — MainContentVerticalBox->AddSlot() .AutoHeight() .HAlign(HAlign_Fill) .VAlign(VAlign_Bottom) .Padding(0) [ ToolkitSections->Footer->AsShared() ]
```

<a id="sym-991730"></a>

## FToolkitBuilder::UpdateContentForCategory::__anon38c930300102

Source/Developer/WidgetRegistration/Private/ToolkitBuilder.cpp, строка 519 · function

```
FToolkitBuilder::UpdateContentForCategory::__anon38c930300102()
```

Лямбда AST · строки 519–519

```
519 Захват лямбды — [this]
519 Возвращает ActivePaletteButtonVisibility
```

<a id="sym-991731"></a>

## FToolkitBuilder::SetActivePaletteCommandsVisibility

Source/Developer/WidgetRegistration/Private/ToolkitBuilder.cpp, строка 613 · function

```
void FToolkitBuilder::SetActivePaletteCommandsVisibility(EVisibility Visibility)
```

Выполняет присваивание ActivePaletteButtonVisibility из Visibility. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 613–616

```
615 Записывает в ActivePaletteButtonVisibility значение Visibility
```

<a id="sym-991732"></a>

## FToolkitBuilder::GetActivePaletteCommandsVisibility

Source/Developer/WidgetRegistration/Private/ToolkitBuilder.cpp, строка 618 · function

```
EVisibility FToolkitBuilder::GetActivePaletteCommandsVisibility() const
```

AST · строки 618–621

```
620 Возвращает ActivePaletteButtonVisibility
```

<a id="sym-991733"></a>

## FToolkitStyle::FToolkitStyle

Source/Developer/WidgetRegistration/Private/ToolkitStyle.cpp, строка 16 · function

```
FToolkitStyle::FToolkitStyle()
```

AST · строки 16–20

```
17 Инициализирует — : FSlateStyleSet(StyleName)
18 Пустое тело функции.
```

<a id="sym-991734"></a>

## FToolkitStyle::Initialize

Source/Developer/WidgetRegistration/Private/ToolkitStyle.cpp, строка 22 · function

```
void FToolkitStyle::Initialize()
```

AST · строки 22–41

```
24 Если (!StyleSet.IsValid())
26   Записывает в StyleSet значение Create()
27   Вызывает FSlateStyleRegistry::RegisterSlateStyle(*StyleSet)
30 Объявляет — FToolkitWidgetStyle Style;
32 Вызывает Style.SetTitleBackgroundBrush(FSlateRoundedBoxBrush(FStyleColors::Header, 0.f, FLinearColor(0, 0, 0, .8f), 0)) .SetToolDetailsBackgroundBrush( FSlateRoundedBoxBrush(FStyleColors::Background, 0.f, FLinearColor(0, 0, 0, .8f), 0)) .SetTitleForegroundColor(FStyleColors::Foreground) .SetTitlePadding(FMargin(16.f, 4.f)) .SetTitleFont(FCoreStyle::GetDefaultFontStyle("Bold", 10)) .SetActiveToolTitleBorderPadding(FMargin(0.f, 0.f, 0.f, 0.f)) .SetToolContextTextBlockPadding(FMargin(16.f, 4.f))
40 Вызывает StyleSet->Set("FToolkitWidgetStyle", Style)
```

<a id="sym-991735"></a>

## FToolkitStyle::Shutdown

Source/Developer/WidgetRegistration/Private/ToolkitStyle.cpp, строка 43 · function

```
void FToolkitStyle::Shutdown()
```

AST · строки 43–48

```
45 Вызывает FSlateStyleRegistry::UnRegisterSlateStyle(*StyleSet)
46 Вызывает ensure(StyleSet.IsUnique())
47 Вызывает StyleSet.Reset()
```

<a id="sym-991736"></a>

## FToolkitStyle::GetStyleSetName

Source/Developer/WidgetRegistration/Private/ToolkitStyle.cpp, строка 50 · function

```
const FName & FToolkitStyle::GetStyleSetName() const
```

Границы Ctags · строки 50–53

```
52 Возвращает StyleName
```

<a id="sym-991737"></a>

## FToolkitStyle::Create

Source/Developer/WidgetRegistration/Private/ToolkitStyle.cpp, строка 55 · function

```
TSharedRef<FSlateStyleSet> FToolkitStyle::Create()
```

AST · строки 55–60

```
57 Объявляет — TSharedRef< FSlateStyleSet > Style = MakeShareable(new FSlateStyleSet(StyleName));
59 Возвращает Style
```

<a id="sym-991738"></a>

## FToolkitStyle::Get

Source/Developer/WidgetRegistration/Private/ToolkitStyle.cpp, строка 62 · function

```
const ISlateStyle & FToolkitStyle::Get()
```

Границы Ctags · строки 62–65

```
64 Возвращает *StyleSet
```

<a id="sym-991739"></a>

## IMPLEMENT_MODULE

Source/Developer/WidgetRegistration/Private/WidgetRegistrationModule.cpp, строка 8 · prototype

```
IMPLEMENT_MODULE(FWidgetRegistrationModule,WidgetRegistration)
```

[Одноимённые определения макроса](macros.md#macro-656)

<a id="sym-991740"></a>

## FWidgetRegistrationModule::StartupModule

Source/Developer/WidgetRegistration/Private/WidgetRegistrationModule.cpp, строка 10 · function

```
void FWidgetRegistrationModule::StartupModule()
```

AST · строки 10–15

```
12 Вызывает FToolkitStyle::Initialize()
13 Вызывает UBuilderPersistenceManager::Initialize()
14 Вызывает FBuilderInputManager::Initialize()
```

<a id="sym-991741"></a>

## FWidgetRegistrationModule::ShutdownModule

Source/Developer/WidgetRegistration/Private/WidgetRegistrationModule.cpp, строка 17 · function

```
void FWidgetRegistrationModule::ShutdownModule()
```

AST · строки 17–22

```
19 Вызывает FToolkitStyle::Shutdown()
20 Вызывает UBuilderPersistenceManager::ShutDown()
21 Вызывает FBuilderInputManager::Shutdown()
```

<a id="sym-991742"></a>

## UE::DisplayBuilders::FBuilderKey::FBuilderKey

Source/Developer/WidgetRegistration/Public/BuilderKey.h, строка 20 · prototype

```
UE::DisplayBuilders::FBuilderKey::FBuilderKey()
```

[Разбор связанной реализации](symbols-0992.md#sym-991448)

Комментарий исходника

```
default constructor that initializes the key
```

<a id="sym-991743"></a>

## UE::DisplayBuilders::FBuilderKey::ToName

Source/Developer/WidgetRegistration/Public/BuilderKey.h, строка 25 · prototype

```
FName UE::DisplayBuilders::FBuilderKey::ToName() const
```

[Разбор связанной реализации](symbols-0992.md#sym-991447)

Комментарий исходника

```
converts the BuilderKey to its FName
```

<a id="sym-991744"></a>

## UE::DisplayBuilders::FBuilderKey::GetKeyWithSuffix

Source/Developer/WidgetRegistration/Public/BuilderKey.h, строка 32 · prototype

```
FString UE::DisplayBuilders::FBuilderKey::GetKeyWithSuffix(const FName Suffix) const
```

[Разбор связанной реализации](symbols-0992.md#sym-991449)

Комментарий исходника

```
@return a combined key with Suffix

@param Suffix the FName that will provide the Suffix for the combined Key
```

<a id="sym-991745"></a>

## UE::DisplayBuilders::FBuilderKey::IsNone

Source/Developer/WidgetRegistration/Public/BuilderKey.h, строка 37 · prototype

```
bool UE::DisplayBuilders::FBuilderKey::IsNone() const
```

[Разбор связанной реализации](symbols-0992.md#sym-991450)

Комментарий исходника

```
@return true if this builder is set to None, meaning that it has not been initialized
```

<a id="sym-991746"></a>

## UE::DisplayBuilders::FBuilderKey::FBuilderKey

Source/Developer/WidgetRegistration/Public/BuilderKey.h, строка 53 · function

```
UE::DisplayBuilders::FBuilderKey::FBuilderKey(const FName InKey)
```

AST · строки 53–56

```
53 Инициализирует — : Key( InKey )
55 Пустое тело функции.
```

<a id="sym-991747"></a>

## UE::DisplayBuilders::FBuilderKeys::Get

Source/Developer/WidgetRegistration/Public/BuilderKey.h, строка 68 · prototype

```
const FBuilderKeys & UE::DisplayBuilders::FBuilderKeys::Get()
```

Комментарий исходника

```
Get the singleton FBuilderKeys
```

<a id="sym-991748"></a>

## UE::DisplayBuilders::FBuilderKeys::PlaceActors

Source/Developer/WidgetRegistration/Public/BuilderKey.h, строка 71 · prototype

```
const FBuilderKey & UE::DisplayBuilders::FBuilderKeys::PlaceActors() const
```

Комментарий исходника

```
The FBuilderKey for the Place Actors FCategoryDrivenContentBuilder. This provides the key into the favorites storage for place actors.
```

<a id="sym-991749"></a>

## UE::DisplayBuilders::FBuilderKeys::None

Source/Developer/WidgetRegistration/Public/BuilderKey.h, строка 74 · prototype

```
const FBuilderKey & UE::DisplayBuilders::FBuilderKeys::None() const
```

Комментарий исходника

```
A "None" key to provide a null state when needed.
```

<a id="sym-991750"></a>

## UE::DisplayBuilders::FBuilderKeys::FBuilderKeys

Source/Developer/WidgetRegistration/Public/BuilderKey.h, строка 80 · prototype

```
UE::DisplayBuilders::FBuilderKeys::FBuilderKeys()
```

[Разбор связанной реализации](symbols-0992.md#sym-991454)

Комментарий исходника

```
The constructor is kept private because these are for UE supported builders.
```

<a id="sym-991751"></a>

## UE::DisplayBuilders::FLabelAndIconArgs::FLabelAndIconArgs

Source/Developer/WidgetRegistration/Public/Common/BuilderTypes.h, строка 16 · prototype

```
UE::DisplayBuilders::FLabelAndIconArgs::FLabelAndIconArgs(FText InLabel=FText::GetEmpty (),FSlateIcon InIcon=FSlateIcon ())
```

[Разбор связанной реализации](symbols-0992.md#sym-991455)

<a id="sym-991752"></a>

## FToolkitWidgetStyle::FToolkitWidgetStyle

Source/Developer/WidgetRegistration/Public/FToolkitWidgetStyle.h, строка 23 · function

```
FToolkitWidgetStyle::FToolkitWidgetStyle()
```

AST · строки 23–29

```
23 Инициализирует — : TitleBackgroundBrush(FSlateNoResource()), ToolDetailsBackgroundBrush(FSlateNoResource()), TitleForegroundColor(FStyleColors::Panel)
27 Пустое тело функции.
```

<a id="sym-991753"></a>

## FToolkitWidgetStyle::GetTypeName

Source/Developer/WidgetRegistration/Public/FToolkitWidgetStyle.h, строка 32 · function

```
const FName FToolkitWidgetStyle::GetTypeName() const
```

AST · строки 32–32

```
32 Возвращает TypeName
```

<a id="sym-991754"></a>

## FToolkitWidgetStyle::GetDefault

Source/Developer/WidgetRegistration/Public/FToolkitWidgetStyle.h, строка 34 · prototype

```
UE_API const FToolkitWidgetStyle & FToolkitWidgetStyle::GetDefault()
```

[Разбор связанной реализации](symbols-0992.md#sym-991474)

<a id="sym-991755"></a>

## FToolkitWidgetStyle::GetResources

Source/Developer/WidgetRegistration/Public/FToolkitWidgetStyle.h, строка 35 · prototype

```
UE_API void FToolkitWidgetStyle::GetResources(TArray<const FSlateBrush * > & OutBrushes) const
```

[Разбор связанной реализации](symbols-0992.md#sym-991475)

<a id="sym-991756"></a>

## FToolkitWidgetStyle::SetTitleBackgroundBrush

Source/Developer/WidgetRegistration/Public/FToolkitWidgetStyle.h, строка 39 · prototype

```
UE_API FToolkitWidgetStyle & FToolkitWidgetStyle::SetTitleBackgroundBrush(const FSlateBrush & InPaletteTitleBackgroundBrush)
```

[Разбор связанной реализации](symbols-0992.md#sym-991472)

<a id="sym-991757"></a>

## FToolkitWidgetStyle::SetToolDetailsBackgroundBrush

Source/Developer/WidgetRegistration/Public/FToolkitWidgetStyle.h, строка 43 · prototype

```
UE_API FToolkitWidgetStyle & FToolkitWidgetStyle::SetToolDetailsBackgroundBrush(const FSlateBrush & InToolDetailsBackgroundBrush)
```

[Разбор связанной реализации](symbols-0992.md#sym-991473)

<a id="sym-991758"></a>

## FToolkitWidgetStyle::SetTitleForegroundColor

Source/Developer/WidgetRegistration/Public/FToolkitWidgetStyle.h, строка 47 · prototype

```
UE_API FToolkitWidgetStyle & FToolkitWidgetStyle::SetTitleForegroundColor(const FSlateColor & InTitleForegroundColor)
```

[Разбор связанной реализации](symbols-0992.md#sym-991476)

<a id="sym-991759"></a>

## FToolkitWidgetStyle::SetTitlePadding

Source/Developer/WidgetRegistration/Public/FToolkitWidgetStyle.h, строка 51 · prototype

```
UE_API FToolkitWidgetStyle & FToolkitWidgetStyle::SetTitlePadding(const FMargin & InTitlePadding)
```

[Разбор связанной реализации](symbols-0992.md#sym-991477)

<a id="sym-991760"></a>

## FToolkitWidgetStyle::SetActiveToolTitleBorderPadding

Source/Developer/WidgetRegistration/Public/FToolkitWidgetStyle.h, строка 55 · prototype

```
UE_API FToolkitWidgetStyle & FToolkitWidgetStyle::SetActiveToolTitleBorderPadding(const FMargin & InActiveToolTitleBorderPadding)
```

[Разбор связанной реализации](symbols-0992.md#sym-991470)

<a id="sym-991761"></a>

## FToolkitWidgetStyle::SetToolContextTextBlockPadding

Source/Developer/WidgetRegistration/Public/FToolkitWidgetStyle.h, строка 59 · prototype

```
UE_API FToolkitWidgetStyle & FToolkitWidgetStyle::SetToolContextTextBlockPadding(const FMargin & InToolContextTextBlockPadding)
```

[Разбор связанной реализации](symbols-0992.md#sym-991471)

<a id="sym-991762"></a>

## FToolkitWidgetStyle::SetTitleFont

Source/Developer/WidgetRegistration/Public/FToolkitWidgetStyle.h, строка 63 · prototype

```
UE_API FToolkitWidgetStyle & FToolkitWidgetStyle::SetTitleFont(const FSlateFontInfo & InTitleFont)
```

[Разбор связанной реализации](symbols-0992.md#sym-991478)

<a id="sym-991763"></a>

## UE::DisplayBuilders::FBuilderInput::~FBuilderInput

Source/Developer/WidgetRegistration/Public/Inputs/BuilderInput.cpp, строка 8 · function

```
UE::DisplayBuilders::FBuilderInput::~FBuilderInput()
```

Границы Ctags · строки 8–14

```
10 Если ( !IsNameNone() && FBuilderCommandCreationManager::IsRegistered() )
12   Вызывает FBuilderCommandCreationManager::Get().UnregisterCommandForBuilder( *this )
```

<a id="sym-991764"></a>

## UE::DisplayBuilders::FBuilderInput::IsNameNone

Source/Developer/WidgetRegistration/Public/Inputs/BuilderInput.cpp, строка 16 · function

```
bool UE::DisplayBuilders::FBuilderInput::IsNameNone() const
```

Возвращает результат Name.IsNone без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 16–19

```
18 Возвращает Name.IsNone()
```

<a id="sym-991765"></a>

## UE::DisplayBuilders::FBuilderInput::InitializeCommandInfo

Source/Developer/WidgetRegistration/Public/Inputs/BuilderInput.cpp, строка 21 · function

```
void UE::DisplayBuilders::FBuilderInput::InitializeCommandInfo()
```

Границы Ctags · строки 21–27

```
23 Если ( !IsNameNone() )
25   Вызывает FBuilderCommandCreationManager::Get().RegisterCommandForBuilder( *this )
```

<a id="sym-991766"></a>

## UE::DisplayBuilders::FBuilderInput::FBuilderInput

Source/Developer/WidgetRegistration/Public/Inputs/BuilderInput.cpp, строка 29 · function

```
UE::DisplayBuilders::FBuilderInput::FBuilderInput(FName InName,FText InLabel,FSlateIcon InIcon,EUserInterfaceActionType InUserInterfaceType,FText InToolTip,FText InDescription,TArray<TSharedRef<FInputChord>> InActiveChords,FInputChord InDefaultChords,FName InUiStyle,FName InBindingContext,FName InBundle)
```

Передаёт управление InitializeCommandInfo без аргументов. Сам вызов записан как отдельная инструкция.

Границы Ctags · строки 29–54

```
53 Вызывает InitializeCommandInfo()
```

<a id="sym-991767"></a>

## UE::DisplayBuilders::FBuilderInput::FBuilderInput

Source/Developer/WidgetRegistration/Public/Inputs/BuilderInput.h, строка 25 · prototype

```
UE::DisplayBuilders::FBuilderInput::FBuilderInput(FName InName=FName (),FText InLabel=FText::GetEmpty (),FSlateIcon InIcon=FSlateIcon (),EUserInterfaceActionType InUserInterfaceType=EUserInterfaceActionType::Button,FText InToolTip=FText::GetEmpty (),FText InDescription=FText::GetEmpty (),TArray<TSharedRef<FInputChord>> InActiveChords={},FInputChord InDefaultChords=FInputChord (),FName InUiStyle=NAME_None,FName InBindingContext=NAME_None,FName InBundle=NAME_None)
```

[Разбор связанной реализации](symbols-0992.md#sym-991766)

<a id="sym-991768"></a>

## UE::DisplayBuilders::FBuilderInput::~FBuilderInput

Source/Developer/WidgetRegistration/Public/Inputs/BuilderInput.h, строка 41 · prototype

```
UE::DisplayBuilders::FBuilderInput::~FBuilderInput()
```

[Разбор связанной реализации](symbols-0992.md#sym-991763)

Комментарий исходника

```
The destructor, destroys any command related information
```

<a id="sym-991769"></a>

## UE::DisplayBuilders::FBuilderInput::IsNameNone

Source/Developer/WidgetRegistration/Public/Inputs/BuilderInput.h, строка 85 · prototype

```
bool UE::DisplayBuilders::FBuilderInput::IsNameNone() const
```

[Разбор связанной реализации](symbols-0992.md#sym-991764)

Комментарий исходника

```
@return true if the input name is equivalent to Name_NONE
```

<a id="sym-991770"></a>

## UE::DisplayBuilders::FBuilderInput::InitializeCommandInfo

Source/Developer/WidgetRegistration/Public/Inputs/BuilderInput.h, строка 91 · prototype

```
void UE::DisplayBuilders::FBuilderInput::InitializeCommandInfo()
```

[Разбор связанной реализации](symbols-0992.md#sym-991765)

Комментарий исходника

```
Initializes the related FUICommandInfo
```

<a id="sym-991771"></a>

## FCategoryDrivenContentBuilder::DECLARE_DELEGATE_RetVal_OneParam

Source/Developer/WidgetRegistration/Public/Layout/CategoryDrivenContentBuilder.h, строка 28 · prototype

```
FCategoryDrivenContentBuilder::DECLARE_DELEGATE_RetVal_OneParam(TSharedRef<SWidget>,FProvideSelectedCategoryContent,const FName &)
```

Явное объявление · строки 28–28

```
Объявляет одноадресный делегат. Аргументы объявления — (TSharedRef<SWidget>,FProvideSelectedCategoryContent,const FName &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:54  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, ReturnValueType(Param1Type))
```

<a id="sym-991772"></a>

## FCategoryDrivenContentBuilder::DECLARE_DELEGATE_TwoParams

Source/Developer/WidgetRegistration/Public/Layout/CategoryDrivenContentBuilder.h, строка 31 · prototype

```
FCategoryDrivenContentBuilder::DECLARE_DELEGATE_TwoParams(FUpdateContentForCategoryDelegate,FName,FText)
```

Явное объявление · строки 31–31

```
Объявляет одноадресный делегат. Аргументы объявления — (FUpdateContentForCategoryDelegate,FName,FText). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:57  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void(Param1Type, Param2Type))
```

<a id="sym-991773"></a>

## FCategoryDrivenContentBuilder::GetFavorites

Source/Developer/WidgetRegistration/Public/Layout/CategoryDrivenContentBuilder.h, строка 36 · prototype

```
const TArray<FName> & FCategoryDrivenContentBuilder::GetFavorites() const
```

[Разбор связанной реализации](symbols-0992.md#sym-991495)

Комментарий исходника

```
@return the TArray<FName> of Favorites for this
```

<a id="sym-991774"></a>

## FCategoryDrivenContentBuilder::CreateFavoritesContextMenu

Source/Developer/WidgetRegistration/Public/Layout/CategoryDrivenContentBuilder.h, строка 44 · prototype

```
TSharedRef<SWidget> FCategoryDrivenContentBuilder::CreateFavoritesContextMenu(FString FavoritesItemName)
```

[Разбор связанной реализации](symbols-0992.md#sym-991496)

Комментарий исходника

```
@return the context menu containing an item to add or remove a favorite. If FavoritesItemName is a
current favorite it will return a context menu with the proper item to add or remove the favorite

@param FavoritesItemName the name of the Favorites item that would be toggled with the menu
```

<a id="sym-991775"></a>

## FCategoryDrivenContentBuilder::CreateShowCategoryLabelsContextMenu

Source/Developer/WidgetRegistration/Public/Layout/CategoryDrivenContentBuilder.h, строка 51 · prototype

```
TSharedRef<SWidget> FCategoryDrivenContentBuilder::CreateShowCategoryLabelsContextMenu()
```

[Разбор связанной реализации](symbols-0992.md#sym-991497)

Комментарий исходника

```
Returns the context menu containing an item to show or hide category labels.

@param bInShowCategoryLabelsItemName the name of the Show Category Labels item that would be toggled with the menu
```

<a id="sym-991776"></a>

## FCategoryDrivenContentBuilder::FCategoryDrivenContentBuilder

Source/Developer/WidgetRegistration/Public/Layout/CategoryDrivenContentBuilder.h, строка 64 · prototype

```
FCategoryDrivenContentBuilder::FCategoryDrivenContentBuilder(FCategoryDrivenContentBuilderArgs & Args)
```

[Разбор связанной реализации](symbols-0992.md#sym-991498)

Комментарий исходника

```
initializes this FCategoryDrivenContentBuilder with the given FCategoryDrivenContentBuilderArgs
@param Args the parameter object which provides the information to initialize this FCategoryDrivenContentBuilder
```

<a id="sym-991777"></a>

## FCategoryDrivenContentBuilder::~FCategoryDrivenContentBuilder

Source/Developer/WidgetRegistration/Public/Layout/CategoryDrivenContentBuilder.h, строка 69 · prototype

```
FCategoryDrivenContentBuilder::~FCategoryDrivenContentBuilder()
```

[Разбор связанной реализации](symbols-0992.md#sym-991499)

Комментарий исходника

```
destroys the FCategoryDrivenContentBuilder and frees any resources
```

<a id="sym-991778"></a>

## FCategoryDrivenContentBuilder::InitializeCategoryToolbar

Source/Developer/WidgetRegistration/Public/Layout/CategoryDrivenContentBuilder.h, строка 74 · prototype

```
void FCategoryDrivenContentBuilder::InitializeCategoryToolbar()
```

[Разбор связанной реализации](symbols-0992.md#sym-991507)

Комментарий исходника

```
Initializes the data necessary to build the category toolbar
```

<a id="sym-991779"></a>

## FCategoryDrivenContentBuilder::GenerateWidget

Source/Developer/WidgetRegistration/Public/Layout/CategoryDrivenContentBuilder.h, строка 79 · prototype

```
TSharedPtr<SWidget> FCategoryDrivenContentBuilder::GenerateWidget()
```

[Разбор связанной реализации](symbols-0992.md#sym-991510)

Комментарий исходника

```
Generate the widget built by this builder and return a shared pointer to it.
```

<a id="sym-991780"></a>

## FCategoryDrivenContentBuilder::UpdateWidget

Source/Developer/WidgetRegistration/Public/Layout/CategoryDrivenContentBuilder.h, строка 84 · prototype

```
void FCategoryDrivenContentBuilder::UpdateWidget()
```

[Разбор связанной реализации](symbols-0992.md#sym-991511)

Комментарий исходника

```
Refreshes the existing widget.
```

<a id="sym-991781"></a>

## FCategoryDrivenContentBuilder::SetShowNoCategorySelection

Source/Developer/WidgetRegistration/Public/Layout/CategoryDrivenContentBuilder.h, строка 92 · prototype

```
void FCategoryDrivenContentBuilder::SetShowNoCategorySelection(bool bInShowNoCategorySelection)
```

[Разбор связанной реализации](symbols-0992.md#sym-991512)

Комментарий исходника

```
Sets whether we should show that no category selected. If true, the category picker shows no selection and there is no category title.

@param bInShowNoCategorySelection if true, the category picker will show no selection and the category title is not shown
```

<a id="sym-991782"></a>

## FCategoryDrivenContentBuilder::InitializeCategoryButtons

Source/Developer/WidgetRegistration/Public/Layout/CategoryDrivenContentBuilder.h, строка 99 · prototype

```
void FCategoryDrivenContentBuilder::InitializeCategoryButtons(TArray<UE::DisplayBuilders::FBuilderInput> InBuilderInputArray)
```

[Разбор связанной реализации](symbols-0992.md#sym-991513)

Комментарий исходника

```
Initializes the category buttons with the given FBuilderInputs

@param InBuilderInputArray the array of FBuilderInput instances that will initialize the Category buttons
```

<a id="sym-991783"></a>

## FCategoryDrivenContentBuilder::InitializeCategoryButtons

Source/Developer/WidgetRegistration/Public/Layout/CategoryDrivenContentBuilder.h, строка 104 · prototype

```
void FCategoryDrivenContentBuilder::InitializeCategoryButtons()
```

[Разбор связанной реализации](symbols-0992.md#sym-991514)

Комментарий исходника

```
Initializes the category buttons with the given FBuilderInputs
```

<a id="sym-991784"></a>

## FCategoryDrivenContentBuilder::AddBuilder

Source/Developer/WidgetRegistration/Public/Layout/CategoryDrivenContentBuilder.h, строка 111 · prototype

```
void FCategoryDrivenContentBuilder::AddBuilder(TSharedRef<SWidget> Widget)
```

[Разбор связанной реализации](symbols-0992.md#sym-991504)

Комментарий исходника

```
Converts the SWidget Widget to a FSlateBuilder and adds it to the main content for the currently selected category

@param Widget the SWidget to convert to an FSlateBuilder and add to the content for the current category
```

<a id="sym-991785"></a>

## FCategoryDrivenContentBuilder::FillWithBuilder

Source/Developer/WidgetRegistration/Public/Layout/CategoryDrivenContentBuilder.h, строка 118 · prototype

```
void FCategoryDrivenContentBuilder::FillWithBuilder(TSharedRef<SWidget> Widget)
```

[Разбор связанной реализации](symbols-0992.md#sym-991505)

Комментарий исходника

```
Converts the SWidget Widget to a FSlateBuilder and sets it as the entire main content for the currently selected category

@param Widget the SWidget to convert to an FSlateBuilder and set as the content for the current category
```

<a id="sym-991786"></a>

## FCategoryDrivenContentBuilder::ClearCategoryContent

Source/Developer/WidgetRegistration/Public/Layout/CategoryDrivenContentBuilder.h, строка 123 · prototype

```
void FCategoryDrivenContentBuilder::ClearCategoryContent()
```

[Разбор связанной реализации](symbols-0992.md#sym-991506)

Комментарий исходника

```
Clears the content for the currently selected category
```

<a id="sym-991787"></a>

## FCategoryDrivenContentBuilder::AddFavorite

Source/Developer/WidgetRegistration/Public/Layout/CategoryDrivenContentBuilder.h, строка 129 · prototype

```
void FCategoryDrivenContentBuilder::AddFavorite(FName InFavoriteCommandName)
```

[Разбор связанной реализации](symbols-0992.md#sym-991503)

Комментарий исходника

```
Adds the favorites with the name InFavoriteCommandName to the favorites list. If InFavoriteCommandName is already in
the Favorites list, this is a no-op
```

<a id="sym-991788"></a>

## FCategoryDrivenContentBuilder::UpdateContentForCategory

Source/Developer/WidgetRegistration/Public/Layout/CategoryDrivenContentBuilder.h, строка 137 · prototype

```
void FCategoryDrivenContentBuilder::UpdateContentForCategory(FName ActiveCategoryName=NAME_None,FText InActiveCategoryText=FText::GetEmpty ())
```

[Разбор связанной реализации](symbols-0992.md#sym-991500)

Комментарий исходника

```
Given the active category name, return an SWidget to provide the content

@param ActiveCategoryName the name of the Category that will be loaded, which will be the title in the header of the returned content
```

<a id="sym-991789"></a>

## FCategoryDrivenContentBuilder::ToggleFavorite

Source/Developer/WidgetRegistration/Public/Layout/CategoryDrivenContentBuilder.h, строка 159 · prototype

```
void FCategoryDrivenContentBuilder::ToggleFavorite(FName InFavoriteCommandName)
```

[Разбор связанной реализации](symbols-0992.md#sym-991501)

Комментарий исходника

```
Toggles the favorite with the name InFavoriteCommandName
```

<a id="sym-991790"></a>

## FCategoryDrivenContentBuilder::ToggleShowLabels

Source/Developer/WidgetRegistration/Public/Layout/CategoryDrivenContentBuilder.h, строка 164 · prototype

```
void FCategoryDrivenContentBuilder::ToggleShowLabels()
```

[Разбор связанной реализации](symbols-0992.md#sym-991502)

Комментарий исходника

```
Toggles the visibility of the categories names
```

<a id="sym-991791"></a>

## FCategoryDrivenContentBuilderBase::FCategoryDrivenContentBuilderBase

Source/Developer/WidgetRegistration/Public/Layout/CategoryDrivenContentBuilderBase.h, строка 44 · prototype

```
FCategoryDrivenContentBuilderBase::FCategoryDrivenContentBuilderBase(FName InBuilderName="FCategoryDrivenContentBuilderBase")
```

[Разбор связанной реализации](symbols-0992.md#sym-991515)

Комментарий исходника

```
A constructor for the FCategoryDrivenContentBuilderBase which defines the builder name
@param InBuilderName the name for the builder
```

<a id="sym-991792"></a>

## FCategoryDrivenContentBuilderBase::FCategoryDrivenContentBuilderBase

Source/Developer/WidgetRegistration/Public/Layout/CategoryDrivenContentBuilderBase.h, строка 51 · prototype

```
FCategoryDrivenContentBuilderBase::FCategoryDrivenContentBuilderBase(FCategoryDrivenContentBuilderArgs & Args)
```

[Разбор связанной реализации](symbols-0992.md#sym-991516)

Комментарий исходника

```
A constructor for the FCategoryDrivenContentBuilderBase which takes a
FCategoryDrivenContentBuilderArgs to initialize this
@param Args the FCategoryDrivenContentBuilderArgs used to initialize this FCategoryDrivenContentBuilderBase
```

<a id="sym-991793"></a>

## FCategoryDrivenContentBuilderBase::InitializeCategoryToolbar

Source/Developer/WidgetRegistration/Public/Layout/CategoryDrivenContentBuilderBase.h, строка 58 · prototype

```
void FCategoryDrivenContentBuilderBase::InitializeCategoryToolbar()
```

Явное объявление · строки 58–58

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-991794"></a>

## FCategoryDrivenContentBuilderBase::InitCategoryToolbarContainerWidget

Source/Developer/WidgetRegistration/Public/Layout/CategoryDrivenContentBuilderBase.h, строка 65 · prototype

```
void FCategoryDrivenContentBuilderBase::InitCategoryToolbarContainerWidget()
```

[Разбор связанной реализации](symbols-0992.md#sym-991519)

Комментарий исходника

```
Initializes the category toolbar container VBox, and the children inside it.
On any repeat calls, the SVerticalBox created on the first pass will be
emptied and the children repopulated.
```

<a id="sym-991795"></a>

## FCategoryDrivenContentBuilderBase::SetCategoryButtonLabelVisibility

Source/Developer/WidgetRegistration/Public/Layout/CategoryDrivenContentBuilderBase.h, строка 74 · prototype

```
void FCategoryDrivenContentBuilderBase::SetCategoryButtonLabelVisibility(EVisibility Visibility)
```

[Разбор связанной реализации](symbols-0992.md#sym-991524)

Комментарий исходника

```
Sets category button label visibility to Visibility. It also reinitializes the
category toolbar data, as the toolbar's LabelVisibility member is now stale.

@param Visibility If Visibility == EVisibility::Collapsed, the category button labels
will be shown, else they will not be shown.
```

<a id="sym-991796"></a>

## FCategoryDrivenContentBuilderBase::SetCategoryButtonLabelVisibility

Source/Developer/WidgetRegistration/Public/Layout/CategoryDrivenContentBuilderBase.h, строка 83 · prototype

```
void FCategoryDrivenContentBuilderBase::SetCategoryButtonLabelVisibility(bool bIsCategoryButtonLabelVisible)
```

[Разбор связанной реализации](symbols-0992.md#sym-991525)

Комментарий исходника

```
Sets category button label visibility to Visibility. It also reinitializes the
category toolbar data, as the toolbar's LabelVisibility member is now stale.

@param bIsCategoryButtonLabelVisible If bIsCategoryButtonLabelVisible == true,
the category button labels will be shown, else they will not be shown.
```

<a id="sym-991797"></a>

## FCategoryDrivenContentBuilderBase::RefreshCategoryToolbarWidget

Source/Developer/WidgetRegistration/Public/Layout/CategoryDrivenContentBuilderBase.h, строка 88 · prototype

```
void FCategoryDrivenContentBuilderBase::RefreshCategoryToolbarWidget(bool bShouldReinitialize=false)
```

[Разбор связанной реализации](symbols-0992.md#sym-991520)

Комментарий исходника

```
refreshes the UI display of the category toolbar
```

<a id="sym-991798"></a>

## FCategoryDrivenContentBuilderBase::GenerateWidget

Source/Developer/WidgetRegistration/Public/Layout/CategoryDrivenContentBuilderBase.h, строка 91 · prototype

```
TSharedPtr<SWidget> FCategoryDrivenContentBuilderBase::GenerateWidget()
```

[Разбор связанной реализации](symbols-0992.md#sym-991521)

Комментарий исходника

```
Implements the generation of the TSharedPtr<SWidget>
```

<a id="sym-991799"></a>

## FCategoryDrivenContentBuilderBase::CreateToolbarWidget

Source/Developer/WidgetRegistration/Public/Layout/CategoryDrivenContentBuilderBase.h, строка 94 · prototype

```
TSharedRef<SWidget> FCategoryDrivenContentBuilderBase::CreateToolbarWidget() const
```

[Разбор связанной реализации](symbols-0992.md#sym-991526)

Комментарий исходника

```
Creates the Toolbar for the widget with the FUICommandInfos that load the Palettes
```

<a id="sym-991800"></a>

## FCategoryDrivenContentBuilderBase::GetLoadPaletteToolbar

Source/Developer/WidgetRegistration/Public/Layout/CategoryDrivenContentBuilderBase.h, строка 97 · prototype

```
TSharedPtr<FToolBarBuilder> FCategoryDrivenContentBuilderBase::GetLoadPaletteToolbar()
```

[Разбор связанной реализации](symbols-0992.md#sym-991518)

Комментарий исходника

```
@return a TSharedPointer to the FToolbarBuilder with the FUICommandInfos that load the Palettes
```

<a id="sym-991801"></a>

## FCategoryDrivenContentBuilderBase::CreateWidget

Source/Developer/WidgetRegistration/Public/Layout/CategoryDrivenContentBuilderBase.h, строка 125 · prototype

```
void FCategoryDrivenContentBuilderBase::CreateWidget()
```

[Разбор связанной реализации](symbols-0992.md#sym-991522)

Комментарий исходника

```
Creates the SWidget
```

<a id="sym-991802"></a>

## FCategoryDrivenContentBuilderBase::GetCategoryToolBarStyleName

Source/Developer/WidgetRegistration/Public/Layout/CategoryDrivenContentBuilderBase.h, строка 127 · prototype

```
FName FCategoryDrivenContentBuilderBase::GetCategoryToolBarStyleName() const
```

[Разбор связанной реализации](symbols-0992.md#sym-991527)

<a id="sym-991803"></a>

## FCategoryDrivenContentBuilderBase::UpdateContentForCategory

Source/Developer/WidgetRegistration/Public/Layout/CategoryDrivenContentBuilderBase.h, строка 129 · prototype

```
void FCategoryDrivenContentBuilderBase::UpdateContentForCategory(FName ActiveCategoryName=NAME_None,FText InActiveCategoryText=FText::GetEmpty ())
```

Явное объявление · строки 129–129

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-991804"></a>

## FCategoryDrivenContentBuilderArgs::FCategoryDrivenContentBuilderArgs

Source/Developer/WidgetRegistration/Public/Layout/CategoryDrivenContentBuilderBase.h, строка 179 · prototype

```
FCategoryDrivenContentBuilderArgs::FCategoryDrivenContentBuilderArgs(FName InBuilderName,const UE::DisplayBuilders::FBuilderKey & InKey=UE::DisplayBuilders::FBuilderKeys::Get ().None ())
```

[Разбор связанной реализации](symbols-0992.md#sym-991523)

Комментарий исходника

```
Constructor taking the builder name and the FBuilderKey

@param InBuilderName the name of the builder
@param InKey the FBuilderKey for this
```

<a id="sym-991805"></a>

## FSeparatorSize::FSeparatorSize

Source/Developer/WidgetRegistration/Public/Layout/SeparatorBuilder.h, строка 25 · function

```
FSeparatorSize::FSeparatorSize(float InMagnitude)
```

AST · строки 25–27

```
25 Инициализирует — : Magnitude(InMagnitude)
26 Пустое тело функции.
```

<a id="sym-991806"></a>

## FSeparatorSize::ToFloat

Source/Developer/WidgetRegistration/Public/Layout/SeparatorBuilder.h, строка 34 · function

```
float FSeparatorSize::ToFloat() const
```

AST · строки 34–37

```
36 Возвращает Magnitude
```

<a id="sym-991807"></a>

## FSeparatorBuilder::GenerateWidget

Source/Developer/WidgetRegistration/Public/Layout/SeparatorBuilder.h, строка 73 · prototype

```
TSharedPtr<SWidget> FSeparatorBuilder::GenerateWidget()
```

[Разбор связанной реализации](symbols-0992.md#sym-991618)

Комментарий исходника

```
Implements the generation of the TSharedPtr<SWidget>
```

<a id="sym-991808"></a>

## FSeparatorBuilder::ToSSeparatorSharedRef

Source/Developer/WidgetRegistration/Public/Layout/SeparatorBuilder.h, строка 80 · prototype

```
TSharedRef<SSeparator> FSeparatorBuilder::ToSSeparatorSharedRef()
```

[Разбор связанной реализации](symbols-0992.md#sym-991619)

Комментарий исходника

```
Generates the SSeparator and returns the TSharedRef<SSeparator> as a reference to it

@return the TSharedRef<SSeparator> as a reference to the generated SSeparator
```

<a id="sym-991809"></a>

## FSeparatorBuilder::operator *

Source/Developer/WidgetRegistration/Public/Layout/SeparatorBuilder.h, строка 89 · prototype

```
TSharedRef<SSeparator> FSeparatorBuilder::operator *()
```

[Разбор связанной реализации](symbols-0992.md#sym-991620)

Комментарий исходника

```
Generates the SSeparator and returns the TSharedRef<SSeparator> as a reference to it.
This provides some convenience syntax to generate the widget and get a reference to it
in a concise way.

@return the TSharedRef<SSeparator> as a reference to the generated SSeparator
```

<a id="sym-991810"></a>

## FSeparatorBuilder::InitializeSize

Source/Developer/WidgetRegistration/Public/Layout/SeparatorBuilder.h, строка 98 · prototype

```
FSeparatorBuilder & FSeparatorBuilder::InitializeSize(const FSeparatorSize & NewSize)
```

[Разбор связанной реализации](symbols-0992.md#sym-991621)

Комментарий исходника

```
Initializes the size of the separator. If called after the widget creation (that is, a call to GenerateWidget)
this call will have no effect.

@param NewSize the FSeparatorSize& that will provide the size for the Separator
@return this FSeparatorBuilder to enable cascading.
```

<a id="sym-991811"></a>

## FSeparatorBuilder::SetColor

Source/Developer/WidgetRegistration/Public/Layout/SeparatorBuilder.h, строка 108 · prototype

```
FSeparatorBuilder & FSeparatorBuilder::SetColor(const EStyleColor & NewColor)
```

[Разбор связанной реализации](symbols-0992.md#sym-991622)

Комментарий исходника

```
Sets the color of the Separator. This will update the color of the Separator even after widget creation.

@param NewColor the EStyleColor to set the color of the SSeparator. Note that the EStyleColor is a key into
the color table, so providing an EStyleColor such as EStyleColor::Panel will honor updates to changes in themes
for that EStyleColor immediately.
@return this FSeparatorBuilder to enable cascading.
```

<a id="sym-991812"></a>

## FSeparatorBuilder::BindVisibility

Source/Developer/WidgetRegistration/Public/Layout/SeparatorBuilder.h, строка 116 · function

```
FSeparatorBuilder & FSeparatorBuilder::BindVisibility(TAttribute<EVisibility> NewVisibility)
```

Границы Ctags · строки 116–120

```
118 Записывает в Visibility значение NewVisibility
119 Возвращает *this
```

<a id="sym-991813"></a>

## FSeparatorBuilder::FSeparatorBuilder

Source/Developer/WidgetRegistration/Public/Layout/SeparatorBuilder.h, строка 135 · prototype

```
FSeparatorBuilder::FSeparatorBuilder(EStyleColor InColor=EStyleColor::Background,EOrientation InOrientation=Orient_Horizontal,FSeparatorSize InSize=FSeparatorSizes::Small,const FSlateBrush * InImage=FAppStyle::GetBrush ("ThinLine.Horizontal"))
```

[Разбор связанной реализации](symbols-0992.md#sym-991623)

Комментарий исходника

```
Constructs the FSeparatorBuilder. This is private to keep the end user API simple. By starting with a template
callers should not have a need to construct an FSeparatorBuilder.

@param InColor the EStyleColor to provide the color for this Separator
@param InOrientation the EOrientation that sets the orientation for this Separator
@param InSize the FSeparatorSize that sets the size for this Separator
@param InImage the const FSlateBrush* which specifies the FSlateBrush to use for this Separator
```

<a id="sym-991814"></a>

## FSeparatorTemplates::SmallVerticalBackgroundNoBorder

Source/Developer/WidgetRegistration/Public/Layout/SeparatorTemplates.h, строка 20 · prototype

```
FSeparatorBuilder FSeparatorTemplates::SmallVerticalBackgroundNoBorder()
```

[Разбор связанной реализации](symbols-0992.md#sym-991624)

Комментарий исходника

```
Creates and returns a small (2 Slate Unit), vertical FSeparatorBuilder with the color of the theme
specified color for Background

@return a small (2 Slate Unit), vertical FSeparatorBuilder with the color of the theme
specified color for Background
```

<a id="sym-991815"></a>

## FSeparatorTemplates::SmallHorizontalBackgroundNoBorder

Source/Developer/WidgetRegistration/Public/Layout/SeparatorTemplates.h, строка 29 · prototype

```
FSeparatorBuilder FSeparatorTemplates::SmallHorizontalBackgroundNoBorder()
```

[Разбор связанной реализации](symbols-0992.md#sym-991625)

Комментарий исходника

```
Creates and returns a small (2 Slate Unit), horizontal FSeparatorBuilder set to the color of the theme
specified color for Background

@return a small (2 Slate Unit), horizontal FSeparatorBuilder with the color of the theme
specified color for Background
```

<a id="sym-991816"></a>

## FSeparatorTemplates::SmallHorizontalPanelNoBorder

Source/Developer/WidgetRegistration/Public/Layout/SeparatorTemplates.h, строка 38 · prototype

```
FSeparatorBuilder FSeparatorTemplates::SmallHorizontalPanelNoBorder()
```

[Разбор связанной реализации](symbols-0992.md#sym-991626)

Комментарий исходника

```
Creates and returns a small (2 Slate Unit), horizontal FSeparatorBuilder set to the color of the theme
specified color for Panels.

@return a small (2 Slate Unit), horizontal FSeparatorBuilder with the color of the theme
specified color for Panels.
```

<a id="sym-991817"></a>

## UBuilderPersistenceManager::GetFavoritesNames

Source/Developer/WidgetRegistration/Public/Persistence/BuilderPersistenceManager.h, строка 55 · prototype

```
UE_API TArray<FName> UBuilderPersistenceManager::GetFavoritesNames(const UE::DisplayBuilders::FBuilderKey & Key)
```

[Разбор связанной реализации](symbols-0992.md#sym-991629)

Комментарий исходника

```
@return the default named favorites array for the Builder with FBuilderKey Key, if one exists, else an empty array is returned

@param Key the FBuilderKey to retrieve the favorites for
```

<a id="sym-991818"></a>

## UBuilderPersistenceManager::PersistFavoritesNames

Source/Developer/WidgetRegistration/Public/Persistence/BuilderPersistenceManager.h, строка 63 · prototype

```
UE_API void UBuilderPersistenceManager::PersistFavoritesNames(const UE::DisplayBuilders::FBuilderKey & Key,TArray<FName> & Favorites)
```

[Разбор связанной реализации](symbols-0992.md#sym-991630)

Комментарий исходника

```
Sets the default named favorites array for the Builder with FBuilderKey Key

@param Key the FBuilderKey to retrieve the favorites for
@param Favorites the array of FNames for the favorites to persist
```

<a id="sym-991819"></a>

## UBuilderPersistenceManager::PersistShowButtonLabels

Source/Developer/WidgetRegistration/Public/Persistence/BuilderPersistenceManager.h, строка 71 · prototype

```
UE_API void UBuilderPersistenceManager::PersistShowButtonLabels(const UE::DisplayBuilders::FBuilderKey & Key,bool bValue)
```

[Разбор связанной реализации](symbols-0992.md#sym-991632)

Комментарий исходника

```
Sets the default button label EVisisbility for the Builder with FBuilderKey Key

@param Key the FBuilderKey to retrieve the button label Bool for
@param Bool the bool for the button labels to persist
```

<a id="sym-991820"></a>

## UBuilderPersistenceManager::GetShowButtonLabels

Source/Developer/WidgetRegistration/Public/Persistence/BuilderPersistenceManager.h, строка 79 · prototype

```
UE_API bool UBuilderPersistenceManager::GetShowButtonLabels(const UE::DisplayBuilders::FBuilderKey & Key,bool bDefaultValue)
```

[Разбор связанной реализации](symbols-0992.md#sym-991631)

Комментарий исходника

```
@return the bool or the buttons labels for the Builder with FBuilderKey Key, if one exists, else an empty array is returned

@param Key the FBuilderKey to retrieve the button label bool
@param PersistedBoolIfNoneFound the Bool to set as the new persistence value, if one is not found
```

<a id="sym-991821"></a>

## UBuilderPersistenceManager::Initialize

Source/Developer/WidgetRegistration/Public/Persistence/BuilderPersistenceManager.h, строка 84 · prototype

```
UE_API void UBuilderPersistenceManager::Initialize()
```

[Разбор связанной реализации](symbols-0992.md#sym-991627)

Комментарий исходника

```
Initialize the Persistence manager
```

<a id="sym-991822"></a>

## UBuilderPersistenceManager::ShutDown

Source/Developer/WidgetRegistration/Public/Persistence/BuilderPersistenceManager.h, строка 89 · prototype

```
UE_API void UBuilderPersistenceManager::ShutDown()
```

[Разбор связанной реализации](symbols-0992.md#sym-991628)

Комментарий исходника

```
Shuts down the Persistence manager
```

<a id="sym-991823"></a>

## UBuilderPersistenceManager::Get

Source/Developer/WidgetRegistration/Public/Persistence/BuilderPersistenceManager.h, строка 94 · function

```
UBuilderPersistenceManager * UBuilderPersistenceManager::Get()
```

AST · строки 94–97

```
96 Возвращает Instance
```

<a id="sym-991824"></a>

## UBuilderPersistenceManager::GetPersistedArrayOfNames

Source/Developer/WidgetRegistration/Public/Persistence/BuilderPersistenceManager.h, строка 117 · prototype

```
UE_API TArray<FName> UBuilderPersistenceManager::GetPersistedArrayOfNames(const UE::DisplayBuilders::FBuilderKey & Key,FName PersistenceKeySuffix)
```

[Разбор связанной реализации](symbols-0992.md#sym-991633)

Комментарий исходника

```
@return the an array for the Builder with FBuilderKey Key and the suffix that the array was persisted with, if one exists, else an empty array is returned

@param Key the FBuilderKey to retrieve the FNames array for
@param PersistenceKeySuffix the suffix to add to the FBuilderKey to persist the array of FNames with
```

<a id="sym-991825"></a>

## UBuilderPersistenceManager::PersistArrayOfNames

Source/Developer/WidgetRegistration/Public/Persistence/BuilderPersistenceManager.h, строка 125 · prototype

```
UE_API void UBuilderPersistenceManager::PersistArrayOfNames(const UE::DisplayBuilders::FBuilderKey & Key,FName PersistenceKeySuffix,TArray<FName> & ArrayOfNamesToPersist)
```

[Разбор связанной реализации](symbols-0992.md#sym-991634)

Комментарий исходника

```
Persists the array of FNames the Builder with FBuilderKey Key and suffix PersistenceKeySuffix

@param Key the FBuilderKey to retrieve the favorites for
@param PersistenceKeySuffix the suffix added to the FBuilderKey to persist the array of FNames with
```

<a id="sym-991826"></a>

## UBuilderPersistenceManager::GetPersistedBool

Source/Developer/WidgetRegistration/Public/Persistence/BuilderPersistenceManager.h, строка 134 · prototype

```
UE_API bool UBuilderPersistenceManager::GetPersistedBool(const UE::DisplayBuilders::FBuilderKey & Key,FName PersistenceKeySuffix,bool bDefaultValue)
```

[Разбор связанной реализации](symbols-0992.md#sym-991635)

Комментарий исходника

```
Returns the bool for the Builder with FBuilderKey Key and the suffix that the array was persisted with, if one exists, else an empty array is returned

@param Key the FBuilderKey to retrieve the bool
@param PersistenceKeySuffix the suffix to add to the FBuilderKey to get the bool with
@param bDefaultValue the Bool to set as the new persistence value, if one is not found
```

<a id="sym-991827"></a>

## UBuilderPersistenceManager::PersistBool

Source/Developer/WidgetRegistration/Public/Persistence/BuilderPersistenceManager.h, строка 142 · prototype

```
UE_API void UBuilderPersistenceManager::PersistBool(const UE::DisplayBuilders::FBuilderKey & Key,FName PersistenceKeySuffix,bool bInPersistedBool)
```

[Разбор связанной реализации](symbols-0992.md#sym-991636)

Комментарий исходника

```
Persists the Bool the Builder with FBuilderKey Key and suffix PersistenceKeySuffix

@param Key the FBuilderKey to retrieve the favorites for
@param PersistenceKeySuffix the suffix added to the FBuilderKey to persist the Bool with
```

<a id="sym-991828"></a>

## FSlateBrushTemplates::DragHandle

Source/Developer/WidgetRegistration/Public/Styles/SlateBrushTemplates.h, строка 16 · prototype

```
UE_API const FSlateBrush * FSlateBrushTemplates::DragHandle()
```

[Разбор связанной реализации](symbols-0992.md#sym-991665)

Комментарий исходника

```
Images
UE_DEPRECATED 5.8 : Use FAppStyle::GetBrush("VerticalBoxDragIndicatorShort") instead
```

<a id="sym-991829"></a>

## FSlateBrushTemplates::ThinLineHorizontal

Source/Developer/WidgetRegistration/Public/Styles/SlateBrushTemplates.h, строка 18 · prototype

```
UE_API const FSlateBrush * FSlateBrushTemplates::ThinLineHorizontal()
```

[Разбор связанной реализации](symbols-0992.md#sym-991666)

Комментарий исходника

```
UE_DEPRECATED 5.8 : "Use FAppStyle::GetBrush("ThinLine.Horizontal") instead
```

<a id="sym-991830"></a>

## FSlateBrushTemplates::Dropdown

Source/Developer/WidgetRegistration/Public/Styles/SlateBrushTemplates.h, строка 22 · prototype

```
UE_API const FSlateBrush * FSlateBrushTemplates::Dropdown()
```

[Разбор связанной реализации](symbols-0992.md#sym-991667)

Комментарий исходника

```
Colors
UE_DEPRECATED 5.8 : Use FAppStyle::GetBrush("Brushes.Dropdown") instead
```

<a id="sym-991831"></a>

## FSlateBrushTemplates::Transparent

Source/Developer/WidgetRegistration/Public/Styles/SlateBrushTemplates.h, строка 24 · prototype

```
UE_API const FSlateBrush * FSlateBrushTemplates::Transparent()
```

[Разбор связанной реализации](symbols-0992.md#sym-991668)

Комментарий исходника

```
UE_DEPRECATED 5.8 : Use FAppStyle::GetBrush("Brushes.Transparent") instead
```

<a id="sym-991832"></a>

## FSlateBrushTemplates::Panel

Source/Developer/WidgetRegistration/Public/Styles/SlateBrushTemplates.h, строка 26 · prototype

```
UE_API const FSlateBrush * FSlateBrushTemplates::Panel()
```

[Разбор связанной реализации](symbols-0992.md#sym-991669)

Комментарий исходника

```
UE_DEPRECATED 5.8 : Use FAppStyle::GetBrush("Brushes.Panel") instead
```

<a id="sym-991833"></a>

## FSlateBrushTemplates::Recessed

Source/Developer/WidgetRegistration/Public/Styles/SlateBrushTemplates.h, строка 28 · prototype

```
UE_API const FSlateBrush * FSlateBrushTemplates::Recessed()
```

[Разбор связанной реализации](symbols-0992.md#sym-991670)

Комментарий исходника

```
UE_DEPRECATED 5.8 : Use FAppStyle::GetBrush("Brushes.Recessed") instead
```

<a id="sym-991834"></a>

## FSlateBrushTemplates::GetBrushWithColor

Source/Developer/WidgetRegistration/Public/Styles/SlateBrushTemplates.h, строка 36 · prototype

```
UE_API const FSlateBrush * FSlateBrushTemplates::GetBrushWithColor(EStyleColor Color)
```

[Разбор связанной реализации](symbols-0992.md#sym-991671)

Комментарий исходника

```
UE_DEPRECATED 5.8 : Use FAppStyle::GetBrush() with a predefined brush name in StyleSheets instead
```

<a id="sym-991835"></a>

## FSlateBrushTemplates::Get

Source/Developer/WidgetRegistration/Public/Styles/SlateBrushTemplates.h, строка 42 · prototype

```
UE_API FSlateBrushTemplates & FSlateBrushTemplates::Get()
```

[Разбор связанной реализации](symbols-0992.md#sym-991672)

Комментарий исходника

```
UE_DEPRECATED 5.8: This struct is deprecated. You should use FAppStyle instead
```

<a id="sym-991836"></a>

## FToolElementRegistrationArgs::FToolElementRegistrationArgs

Source/Developer/WidgetRegistration/Public/ToolElementRegistry.h, строка 32 · prototype

```
UE_API FToolElementRegistrationArgs::FToolElementRegistrationArgs(EToolElement InToolElementType)
```

[Разбор связанной реализации](symbols-0992.md#sym-991675)

Комментарий исходника

```
The constructor, which takes an EToolElement which will define the type of Tool Element
```

<a id="sym-991837"></a>

## FToolElementRegistrationArgs::FToolElementRegistrationArgs

Source/Developer/WidgetRegistration/Public/ToolElementRegistry.h, строка 35 · prototype

```
UE_API FToolElementRegistrationArgs::FToolElementRegistrationArgs(FName InStyleClassName)
```

[Разбор связанной реализации](symbols-0992.md#sym-991676)

Комментарий исходника

```
The constructor, which takes an EToolElement which will define the type of Tool Element
```

<a id="sym-991838"></a>

## FToolElementRegistrationArgs::FToolElementRegistrationArgs

Source/Developer/WidgetRegistration/Public/ToolElementRegistry.h, строка 42 · prototype

```
UE_API FToolElementRegistrationArgs::FToolElementRegistrationArgs(UE::DisplayBuilders::FBuilderKey InBuilderKey)
```

[Разбор связанной реализации](symbols-0992.md#sym-991677)

Комментарий исходника

```
The constructor, which takes an FBuilderKey which will define the type of Tool Element

@param InBuilderKey the FBuilderKey that provides the Key for this builder
```

<a id="sym-991839"></a>

## FToolElementRegistrationArgs::~FToolElementRegistrationArgs

Source/Developer/WidgetRegistration/Public/ToolElementRegistry.h, строка 45 · prototype

```
FToolElementRegistrationArgs::~FToolElementRegistrationArgs()
```

Явное объявление · строки 45–45

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-991840"></a>

## FToolElementRegistrationArgs::GenerateWidget

Source/Developer/WidgetRegistration/Public/ToolElementRegistry.h, строка 48 · prototype

```
UE_API TSharedPtr<SWidget> FToolElementRegistrationArgs::GenerateWidget()
```

[Разбор связанной реализации](symbols-0992.md#sym-991678)

Комментарий исходника

```
Implements the generation of the TSharedPtr<SWidget>
```

<a id="sym-991841"></a>

## FToolElementRegistrationArgs::GenerateWidgetSharedRef

Source/Developer/WidgetRegistration/Public/ToolElementRegistry.h, строка 51 · prototype

```
UE_API TSharedRef<SWidget> FToolElementRegistrationArgs::GenerateWidgetSharedRef()
```

[Разбор связанной реализации](symbols-0992.md#sym-991679)

Комментарий исходника

```
Implements the generation of the TSharedRef<SWidget>
```

<a id="sym-991842"></a>

## FToolElementRegistrationArgs::UpdateWidget

Source/Developer/WidgetRegistration/Public/ToolElementRegistry.h, строка 54 · prototype

```
UE_API void FToolElementRegistrationArgs::UpdateWidget()
```

[Разбор связанной реализации](symbols-0992.md#sym-991673)

Комментарий исходника

```
Updates/reloads this widget. This should be called after a consumer has changed any Data in this
```

<a id="sym-991843"></a>

## FToolElementRegistrationArgs::ResetWidget

Source/Developer/WidgetRegistration/Public/ToolElementRegistry.h, строка 57 · prototype

```
UE_API void FToolElementRegistrationArgs::ResetWidget()
```

[Разбор связанной реализации](symbols-0992.md#sym-991674)

Комментарий исходника

```
Resets the widget to its initial state
```

<a id="sym-991844"></a>

## FToolElementRegistrationKey::FToolElementRegistrationKey

Source/Developer/WidgetRegistration/Public/ToolElementRegistry.h, строка 83 · prototype

```
UE_API FToolElementRegistrationKey::FToolElementRegistrationKey(FName InName,EToolElement InToolElementType)
```

[Разбор связанной реализации](symbols-0992.md#sym-991680)

Комментарий исходника

```
Constructor for FToolElementRegistrationKey.

@param InName the FName that will be part of the compound key for the FToolElement this denotes
@param InToolElementType the EToolElementType that will be part of the compound key for the FToolElement this denotes
```

<a id="sym-991845"></a>

## FToolElementRegistrationKey::GetKeyString

Source/Developer/WidgetRegistration/Public/ToolElementRegistry.h, строка 91 · prototype

```
UE_API FString FToolElementRegistrationKey::GetKeyString()
```

[Разбор связанной реализации](symbols-0992.md#sym-991681)

<a id="sym-991846"></a>

## FToolElement::FToolElement

Source/Developer/WidgetRegistration/Public/ToolElementRegistry.h, строка 112 · prototype

```
UE_API FToolElement::FToolElement(const FName InName,TSharedRef<FToolElementRegistrationArgs> InBuilderArgs)
```

[Разбор связанной реализации](symbols-0992.md#sym-991682)

Комментарий исходника

```
FToolElement constructor

@param InName the FName of the FToolElement
@param InBuilderArgs the shared reference to the FToolElementRegistrationArgs. Need to have a shared reference
here so that if the registered outlives the registrar, we maintain a copy
```

<a id="sym-991847"></a>

## FToolElement::GenerateWidget

Source/Developer/WidgetRegistration/Public/ToolElementRegistry.h, строка 122 · prototype

```
UE_API TSharedRef<SWidget> FToolElement::GenerateWidget()
```

[Разбор связанной реализации](symbols-0992.md#sym-991684)

Комментарий исходника

```
a convenience pass through method to the FToolElementRegistrationArgs GenerateWidget method
which generates the TSharedRef<SWidget>

@return the TSharedRef<SWidget> which makes up the UI for this tool element
```

<a id="sym-991848"></a>

## FToolElement::SetRegistrationArgs

Source/Developer/WidgetRegistration/Public/ToolElementRegistry.h, строка 129 · prototype

```
UE_API void FToolElement::SetRegistrationArgs(TSharedRef<FToolElementRegistrationArgs> RegistrationArgs)
```

[Разбор связанной реализации](symbols-0992.md#sym-991683)

Комментарий исходника

```
Sets the FToolElementRegistrationArgs for the this tool element to RegistrationArgs

@param RegistrationArgs the FToolElementRegistrationArgs for the this tool element
```

<a id="sym-991849"></a>

## FToolElementRegistry::GetToolElementSP

Source/Developer/WidgetRegistration/Public/ToolElementRegistry.h, строка 147 · prototype

```
UE_API TSharedPtr<FToolElement> FToolElementRegistry::GetToolElementSP(FToolElementRegistrationKey & ToolElementKey)
```

[Разбор связанной реализации](symbols-0992.md#sym-991687)

Комментарий исходника

```
Gets the TSharedPtr<FToolElement> for the given FToolElementRegistrationKey& tool element key

@param ToolElementKey the given FToolElementRegistrationKey& tool element key for which to find the tool element
```

<a id="sym-991850"></a>

## FToolElementRegistry::FToolElementRegistry

Source/Developer/WidgetRegistration/Public/ToolElementRegistry.h, строка 148 · prototype

```
UE_API FToolElementRegistry::FToolElementRegistry()
```

[Разбор связанной реализации](symbols-0992.md#sym-991685)

<a id="sym-991851"></a>

## FToolElementRegistry::Get

Source/Developer/WidgetRegistration/Public/ToolElementRegistry.h, строка 150 · prototype

```
UE_API FToolElementRegistry & FToolElementRegistry::Get()
```

[Разбор связанной реализации](symbols-0992.md#sym-991686)

<a id="sym-991852"></a>

## FToolElementRegistry::GenerateWidget

Source/Developer/WidgetRegistration/Public/ToolElementRegistry.h, строка 165 · prototype

```
UE_API TSharedRef<SWidget> FToolElementRegistry::GenerateWidget(TSharedRef<FToolElementRegistrationKey> ToolElementKeySR,TSharedPtr<FToolElementRegistrationArgs> RegistrationArgsSP=nullptr,bool bUpdateRegistrationArgs=false)
```

[Разбор связанной реализации](symbols-0992.md#sym-991688)

Комментарий исходника

```
Generates the widget for the tool element denoted by the FToolElementRegistrationKey, using the specified
TSharedPtr<FToolElementRegistrationArgs> if provided (otherwise it will use the default registered registration
arguments. If bUpdateRegistrationArgs is set to true and RegistrationArgsSP is not nullptr, the specified
registration args will replace the existing ones for the tool element.

@param ToolElementKeySR the TSharedRef<FToolElementRegistrationKey> which is the key to the tool element for 
which we want to generate the widget
@param RegistrationArgsSP The SharedPtr to the FToolElementRegistrationArgs for the tool element for which
which we want to generate the widget
@param bUpdateRegistrationArgs a bool that indicates whether we store any provided FToolElementRegistrationArgs
as the new FToolElementRegistrationArgs for this tool element
```

<a id="sym-991853"></a>

## FToolElementRegistry::RegisterElement

Source/Developer/WidgetRegistration/Public/ToolElementRegistry.h, строка 174 · prototype

```
UE_API void FToolElementRegistry::RegisterElement(const TSharedRef<FToolElement> ToolElement)
```

[Разбор связанной реализации](symbols-0992.md#sym-991689)

Комментарий исходника

```
registers the FToolElement ToolElement

@param ToolElement the FToolElement that is to be registered
```

<a id="sym-991854"></a>

## FToolElementRegistry::UnregisterElement

Source/Developer/WidgetRegistration/Public/ToolElementRegistry.h, строка 180 · prototype

```
UE_API void FToolElementRegistry::UnregisterElement(const TSharedRef<FToolElement> ToolElement)
```

[Разбор связанной реализации](symbols-0992.md#sym-991690)

Комментарий исходника

```
Unregisters the FToolElement ToolElement

@param ToolElement the FToolElement that is to be registered
```

<a id="sym-991855"></a>

## FToolbarRegistrationArgs::FToolbarRegistrationArgs

Source/Developer/WidgetRegistration/Public/ToolbarRegistrationArgs.h, строка 21 · prototype

```
UE_API FToolbarRegistrationArgs::FToolbarRegistrationArgs(TSharedRef<FToolBarBuilder> InToolBarBuilder)
```

[Разбор связанной реализации](symbols-0992.md#sym-991691)

Комментарий исходника

```
the constructor for FToolbarRegistrationArgs

@param InToolBarBuilder a TSharedRef to the FToolBarBuilder  which will be used by
this to build up a toolbar SWidget
```

<a id="sym-991856"></a>

## FToolbarRegistrationArgs::GenerateWidget

Source/Developer/WidgetRegistration/Public/ToolbarRegistrationArgs.h, строка 28 · prototype

```
UE_API TSharedPtr<SWidget> FToolbarRegistrationArgs::GenerateWidget()
```

[Разбор связанной реализации](symbols-0992.md#sym-991692)

Комментарий исходника

```
Generates the TSharedPtr<SWidget> for a toolbar

@return the the TSharedPtr<SWidget> for a toolbar
```

<a id="sym-991857"></a>

## FToolPalette::FToolPalette

Source/Developer/WidgetRegistration/Public/ToolkitBuilder.h, строка 34 · function

```
FToolPalette::FToolPalette(TSharedPtr<FUICommandInfo> InLoadToolPaletteAction,const TArray<TSharedPtr<FUICommandInfo>> & InPaletteActions)
```

AST · строки 34–44

```
35 Инициализирует — : LoadToolPaletteAction(InLoadToolPaletteAction)
38 Перебор — for (const TSharedPtr< const FUICommandInfo > CommandInfo : InPaletteActions)
40   Объявляет — TSharedPtr<FButtonArgs> Button = MakeShareable(new FButtonArgs);
41   Записывает в Button->Command значение CommandInfo
42   Вызывает PaletteActions.Add(Button.ToSharedRef())
```

<a id="sym-991858"></a>

## FEditablePalette::FEditablePalette

Source/Developer/WidgetRegistration/Public/ToolkitBuilder.h, строка 59 · prototype

```
UE_API FEditablePalette::FEditablePalette(TSharedPtr<FUICommandInfo> InLoadToolPaletteAction,TSharedPtr<FUICommandInfo> InAddToPaletteAction,TSharedPtr<FUICommandInfo> InRemoveFromPaletteAction,FName InEditablePaletteName=FName (),FGetEditableToolPaletteConfigManager InGetConfigManager=FGetEditableToolPaletteConfigManager ())
```

[Разбор связанной реализации](symbols-0992.md#sym-991700)

<a id="sym-991859"></a>

## FEditablePalette::IsInPalette

Source/Developer/WidgetRegistration/Public/ToolkitBuilder.h, строка 79 · prototype

```
UE_API bool FEditablePalette::IsInPalette(const FName CommandName) const
```

[Разбор связанной реализации](symbols-0992.md#sym-991693)

Комментарий исходника

```
Given a reference to a FUICommandInfo, returns whether it is in the current Palette

@param CommandName the name of the FUICommandInfo queried as to whether it is in the Palette
```

<a id="sym-991860"></a>

## FEditablePalette::GetPaletteCommandNames

Source/Developer/WidgetRegistration/Public/ToolkitBuilder.h, строка 81 · prototype

```
UE_API TArray<FString> FEditablePalette::GetPaletteCommandNames() const
```

[Разбор связанной реализации](symbols-0992.md#sym-991694)

<a id="sym-991861"></a>

## FEditablePalette::AddCommandToPalette

Source/Developer/WidgetRegistration/Public/ToolkitBuilder.h, строка 83 · prototype

```
UE_API void FEditablePalette::AddCommandToPalette(const FString CommandNameString)
```

[Разбор связанной реализации](symbols-0992.md#sym-991695)

<a id="sym-991862"></a>

## FEditablePalette::RemoveCommandFromPalette

Source/Developer/WidgetRegistration/Public/ToolkitBuilder.h, строка 85 · prototype

```
UE_API void FEditablePalette::RemoveCommandFromPalette(const FString CommandNameString)
```

[Разбор связанной реализации](symbols-0992.md#sym-991696)

<a id="sym-991863"></a>

## FEditablePalette::SaveToConfig

Source/Developer/WidgetRegistration/Public/ToolkitBuilder.h, строка 89 · prototype

```
UE_API void FEditablePalette::SaveToConfig()
```

[Разбор связанной реализации](symbols-0992.md#sym-991697)

<a id="sym-991864"></a>

## FEditablePalette::LoadFromConfig

Source/Developer/WidgetRegistration/Public/ToolkitBuilder.h, строка 91 · prototype

```
UE_API void FEditablePalette::LoadFromConfig()
```

[Разбор связанной реализации](symbols-0992.md#sym-991698)

<a id="sym-991865"></a>

## FToolkitBuilderArgs::FToolkitBuilderArgs

Source/Developer/WidgetRegistration/Public/ToolkitBuilder.h, строка 111 · prototype

```
FToolkitBuilderArgs::FToolkitBuilderArgs(const FName InToolbarCustomizationName)
```

[Разбор связанной реализации](symbols-0992.md#sym-991699)

<a id="sym-991866"></a>

## FToolkitBuilder::FToolkitBuilder

Source/Developer/WidgetRegistration/Public/ToolkitBuilder.h, строка 137 · prototype

```
UE_API FToolkitBuilder::FToolkitBuilder(FName ToolbarCustomizationName,TSharedPtr<FUICommandList> InToolkitCommandList,TSharedPtr<FToolkitSections> InToolkitSections)
```

[Разбор связанной реализации](symbols-0992.md#sym-991703)

Комментарий исходника

```
Constructor

@param ToolbarCustomizationName the name of the  customization fr the category toolbar 
@param InToolkitCommandList  the toolkit FUICommandList
@param InToolkitSections The FToolkitSections for this toolkit builder
```

<a id="sym-991867"></a>

## FToolkitBuilder::FToolkitBuilder

Source/Developer/WidgetRegistration/Public/ToolkitBuilder.h, строка 143 · prototype

```
UE_API FToolkitBuilder::FToolkitBuilder(FToolkitBuilderArgs & Args)
```

[Разбор связанной реализации](symbols-0992.md#sym-991701)

Комментарий исходника

```
default constructor
```

<a id="sym-991868"></a>

## FToolkitBuilder::~FToolkitBuilder

Source/Developer/WidgetRegistration/Public/ToolkitBuilder.h, строка 145 · prototype

```
UE_API FToolkitBuilder::~FToolkitBuilder()
```

[Разбор связанной реализации](symbols-0992.md#sym-991702)

<a id="sym-991869"></a>

## FToolkitBuilder::SetActivePaletteCommandsVisibility

Source/Developer/WidgetRegistration/Public/ToolkitBuilder.h, строка 147 · prototype

```
UE_API void FToolkitBuilder::SetActivePaletteCommandsVisibility(EVisibility Visibility)
```

[Разбор связанной реализации](symbols-0992.md#sym-991731)

<a id="sym-991870"></a>

## FToolkitBuilder::GetActivePaletteCommandsVisibility

Source/Developer/WidgetRegistration/Public/ToolkitBuilder.h, строка 152 · prototype

```
UE_API EVisibility FToolkitBuilder::GetActivePaletteCommandsVisibility() const
```

[Разбор связанной реализации](symbols-0992.md#sym-991732)

Комментарий исходника

```
@return the Visibility state of the active palette command buttons
```

<a id="sym-991871"></a>

## FToolkitBuilder::AddPalette

Source/Developer/WidgetRegistration/Public/ToolkitBuilder.h, строка 159 · prototype

```
UE_API void FToolkitBuilder::AddPalette(TSharedPtr<FToolPalette> Palette)
```

[Разбор связанной реализации](symbols-0992.md#sym-991707)

Комментарий исходника

```
Adds the FToolPalette Palette to this FToolkitBuilder

@param Palette the FToolPalette being added to this FToolkitBuilder
```

<a id="sym-991872"></a>

## FToolkitBuilder::AddPalette

Source/Developer/WidgetRegistration/Public/ToolkitBuilder.h, строка 166 · prototype

```
UE_API void FToolkitBuilder::AddPalette(TSharedPtr<FEditablePalette> Palette)
```

[Разбор связанной реализации](symbols-0992.md#sym-991706)

Комментарий исходника

```
Adds the FEditablePalette Palette to this FToolkitBuilder

@param Palette the FEditablePalette being added to this FToolkitBuilder
```

<a id="sym-991873"></a>

## FToolkitBuilder::ResetWidget

Source/Developer/WidgetRegistration/Public/ToolkitBuilder.h, строка 169 · prototype

```
UE_API void FToolkitBuilder::ResetWidget()
```

[Разбор связанной реализации](symbols-0992.md#sym-991722)

Комментарий исходника

```
Cleans up any previously set data in this FToolkitBuilder and reset the members to their initial values
```

<a id="sym-991874"></a>

## FToolkitBuilder::UpdateWidget

Source/Developer/WidgetRegistration/Public/ToolkitBuilder.h, строка 173 · prototype

```
UE_API void FToolkitBuilder::UpdateWidget()
```

[Разбор связанной реализации](symbols-0992.md#sym-991711)

Комментарий исходника

```
Updates the Toolkit. This should be called after any changes to the data of this FToolkitBuilder, and the UI
will be regenerated to reflect it.
```

<a id="sym-991875"></a>

## FToolkitBuilder::HasActivePalette

Source/Developer/WidgetRegistration/Public/ToolkitBuilder.h, строка 176 · prototype

```
UE_API bool FToolkitBuilder::HasActivePalette() const
```

[Разбор связанной реализации](symbols-0992.md#sym-991713)

Комментарий исходника

```
@return true is there is an active palette selected, else it returns false
```

<a id="sym-991876"></a>

## FToolkitBuilder::SetActivePaletteOnLoad

Source/Developer/WidgetRegistration/Public/ToolkitBuilder.h, строка 183 · prototype

```
UE_API void FToolkitBuilder::SetActivePaletteOnLoad(const FUICommandInfo * Command)
```

[Разбор связанной реализации](symbols-0992.md#sym-991725)

Комментарий исходника

```
Loads the palette for the FUICommandInfo Command on first visit to the mode.

 @param Command the FUICommandInfo which defines the palette that will be loaded on first visit to the mode.
```

<a id="sym-991877"></a>

## FToolkitBuilder::IsActiveToolPalette

Source/Developer/WidgetRegistration/Public/ToolkitBuilder.h, строка 191 · prototype

```
UE_API ECheckBoxState FToolkitBuilder::IsActiveToolPalette(FName CommandName) const
```

[Разбор связанной реализации](symbols-0992.md#sym-991708)

Комментарий исходника

```
@return true if the FUICommandInfo with the name CommandName is the active tool palette,
else it returns false

@param CommandName the name of the FUICommandInfo we are checking to see if it is the active tool palette
```

<a id="sym-991878"></a>

## FToolkitBuilder::InitializeCategoryToolbar

Source/Developer/WidgetRegistration/Public/ToolkitBuilder.h, строка 196 · prototype

```
UE_API void FToolkitBuilder::InitializeCategoryToolbar()
```

[Разбор связанной реализации](symbols-0992.md#sym-991714)

Комментарий исходника

```
Initializes the data necessary to build the category toolbar
```

<a id="sym-991879"></a>

## FToolkitBuilder::InitializeCategoryToolbar

Source/Developer/WidgetRegistration/Public/ToolkitBuilder.h, строка 206 · prototype

```
UE_API void FToolkitBuilder::InitializeCategoryToolbar(bool bInitLoadToolPaletteMap)
```

[Разбор связанной реализации](symbols-0992.md#sym-991715)

Комментарий исходника

```
Initializes the data necessary to build the category toolbar

@param bInitLoadToolPaletteMap If true, the map which holds the load
action names as keys and the ToolPalettes as value will be cleared and available
to add new data when the method completes. Otherwise, the map will keep
the load action name to ToolPalette mappings that it was initially set up with.
```

<a id="sym-991880"></a>

## FToolkitBuilder::SetCategoryToolbarVisibility

Source/Developer/WidgetRegistration/Public/ToolkitBuilder.h, строка 213 · prototype

```
UE_API void FToolkitBuilder::SetCategoryToolbarVisibility(EVisibility Visibility)
```

[Разбор связанной реализации](symbols-0992.md#sym-991716)

Комментарий исходника

```
Sets the visibility of the category toolbar. Call RefreshCategoryToolbarWidget to apply
changes in visibility.
@param Visibility the visibility state to apply
```

<a id="sym-991881"></a>

## FToolkitBuilder::SetActiveToolDisplayName

Source/Developer/WidgetRegistration/Public/ToolkitBuilder.h, строка 220 · prototype

```
UE_API void FToolkitBuilder::SetActiveToolDisplayName(FText InActiveToolDisplayName)
```

[Разбор связанной реализации](symbols-0992.md#sym-991726)

Комментарий исходника

```
Sets the display name for the active tool

@param InActiveToolDisplayName an FText that holds the name of the currently active tool
```

<a id="sym-991882"></a>

## FToolkitBuilder::GetActiveToolDisplayName

Source/Developer/WidgetRegistration/Public/ToolkitBuilder.h, строка 225 · prototype

```
UE_API FText FToolkitBuilder::GetActiveToolDisplayName() const
```

[Разбор связанной реализации](symbols-0992.md#sym-991727)

Комментарий исходника

```
@returns the display name for the active tool
```

<a id="sym-991883"></a>

## FToolkitBuilder::GetCommandsForEditablePalette

Source/Developer/WidgetRegistration/Public/ToolkitBuilder.h, строка 233 · prototype

```
UE_API void FToolkitBuilder::GetCommandsForEditablePalette(TSharedRef<FEditablePalette> EditablePalette,TArray<TSharedPtr<const FUICommandInfo>> & OutCommands)
```

[Разбор связанной реализации](symbols-0992.md#sym-991704)

Комментарий исходника

```
Fills the OutCommands TArray with TSharedPtr<const FUICommandInfo> instances that are present in the FEditablePalette
EditablePalette

@param EditablePalette the FEditablePalette whose FUICommandInfo
```

<a id="sym-991884"></a>

## FToolkitBuilder::GetActivePaletteName

Source/Developer/WidgetRegistration/Public/ToolkitBuilder.h, строка 238 · prototype

```
UE_API FName FToolkitBuilder::GetActivePaletteName() const
```

[Разбор связанной реализации](symbols-0992.md#sym-991705)

Комментарий исходника

```
@returns the name of the Active Palette if one is available, else it returns NAME_NONE
```

<a id="sym-991885"></a>

## FToolkitBuilder::UpdateEditablePalette

Source/Developer/WidgetRegistration/Public/ToolkitBuilder.h, строка 268 · prototype

```
UE_API void FToolkitBuilder::UpdateEditablePalette(TSharedRef<FEditablePalette> EditablePalette)
```

[Разбор связанной реализации](symbols-0992.md#sym-991709)

Комментарий исходника

```
Updates the Editable Palette with any commands that are on it
```

<a id="sym-991886"></a>

## FToolkitBuilder::OnEditablePaletteEdited

Source/Developer/WidgetRegistration/Public/ToolkitBuilder.h, строка 270 · prototype

```
UE_API void FToolkitBuilder::OnEditablePaletteEdited(TSharedRef<FEditablePalette> EditablePalette)
```

[Разбор связанной реализации](symbols-0992.md#sym-991710)

<a id="sym-991887"></a>

## FToolkitBuilder::ResetToolPaletteWidget

Source/Developer/WidgetRegistration/Public/ToolkitBuilder.h, строка 273 · prototype

```
UE_API void FToolkitBuilder::ResetToolPaletteWidget()
```

[Разбор связанной реализации](symbols-0992.md#sym-991723)

Комментарий исходника

```
Resets the tool palette widget, on which the buttons for the currently chosen toolset are shown
```

<a id="sym-991888"></a>

## FToolkitBuilder::CreatePalette

Source/Developer/WidgetRegistration/Public/ToolkitBuilder.h, строка 285 · prototype

```
UE_API void FToolkitBuilder::CreatePalette(TSharedPtr<FToolPalette> Palette)
```

[Разбор связанной реализации](symbols-0992.md#sym-991718)

Комментарий исходника

```
Creates the UI for the Palette specified by the FToolPalette Palette

@param Palette the FToolPalette for which this method will build the UI
```

<a id="sym-991889"></a>

## FToolkitBuilder::TogglePalette

Source/Developer/WidgetRegistration/Public/ToolkitBuilder.h, строка 293 · prototype

```
UE_API void FToolkitBuilder::TogglePalette(TSharedPtr<FToolPalette> Palette)
```

[Разбор связанной реализации](symbols-0992.md#sym-991717)

Комментарий исходника

```
Creates the UI for the Palette specified by the FToolPalette Palette if it is not currently active,
else it removes it.

@param Palette the FToolPalette for which this method will build the UI
```

<a id="sym-991890"></a>

## FToolkitBuilder::GetContextMenuContent

Source/Developer/WidgetRegistration/Public/ToolkitBuilder.h, строка 301 · prototype

```
UE_API TSharedRef<SWidget> FToolkitBuilder::GetContextMenuContent(const FName CommandName)
```

[Разбор связанной реализации](symbols-0992.md#sym-991721)

Комментарий исходника

```
Retrieves the context menu content for the FUICommandInfo with the command name CommandName

@param CommandName the command name of the FUICommandInfo to get the context menu widget for
@return the TSharedRef<SWidget> which contains the context menu for the FUICommandInfo with the name CommandName
```

<a id="sym-991891"></a>

## FToolkitBuilder::CreatePaletteWidget

Source/Developer/WidgetRegistration/Public/ToolkitBuilder.h, строка 303 · prototype

```
UE_API void FToolkitBuilder::CreatePaletteWidget(FToolPalette & Palette,FToolElement & Element)
```

[Разбор связанной реализации](symbols-0992.md#sym-991719)

<a id="sym-991892"></a>

## FToolkitBuilder::ToggleCommandInPalette

Source/Developer/WidgetRegistration/Public/ToolkitBuilder.h, строка 312 · prototype

```
UE_API void FToolkitBuilder::ToggleCommandInPalette(TSharedRef<FEditablePalette> Palette,FString CommandNameString)
```

[Разбор связанной реализации](symbols-0992.md#sym-991712)

Комментарий исходника

```
Adds the FUICommandInfo with the command name CommandNameString to the FEditablePalette Palette if
it is not on Palette, and removes the FUICommandInfo from Palette if it is on the Palette

@param Palette the FEditablePalette to which the FUICommandInfo will be toggled on/off
@param CommandNameString the name of the FUICommandInfo command which will be toggled on/off of Palette
```

<a id="sym-991893"></a>

## FToolkitBuilder::HasSelectedToolSet

Source/Developer/WidgetRegistration/Public/ToolkitBuilder.h, строка 315 · prototype

```
UE_API bool FToolkitBuilder::HasSelectedToolSet() const
```

[Разбор связанной реализации](symbols-0992.md#sym-991724)

Комментарий исходника

```
@return true if the Toolkit builder has some tools that are currently active/selected
```

<a id="sym-991894"></a>

## FToolkitBuilder::UpdateContentForCategory

Source/Developer/WidgetRegistration/Public/ToolkitBuilder.h, строка 322 · prototype

```
UE_API void FToolkitBuilder::UpdateContentForCategory(FName ActiveCategoryName=NAME_None,FText InActiveCategoryText=FText::GetEmpty ())
```

[Разбор связанной реализации](symbols-0992.md#sym-991729)

Комментарий исходника

```
Given the active category name, update the toolkit content

@param ActiveCategoryName
```

<a id="sym-991895"></a>

## FToolkitBuilder::GetActiveToolTitleVisibility

Source/Developer/WidgetRegistration/Public/ToolkitBuilder.h, строка 329 · prototype

```
UE_API EVisibility FToolkitBuilder::GetActiveToolTitleVisibility() const
```

[Разбор связанной реализации](symbols-0992.md#sym-991728)

Комментарий исходника

```
Gets the EVisibility of the active tool title. This should only be visible if a tool is currently chosen in the palette.

@return the EVisibility of the active tool title
```

<a id="sym-991896"></a>

## FToolkitBuilder::GetToolPaletteWidget

Source/Developer/WidgetRegistration/Public/ToolkitBuilder.h, строка 343 · prototype

```
UE_API TSharedRef<SWidget> FToolkitBuilder::GetToolPaletteWidget() const
```

[Разбор связанной реализации](symbols-0992.md#sym-991720)

Комментарий исходника

```
@return a TSharedPointer to the FToolbarBuilder with the FUICommandInfos that load the Palettes
```

<a id="sym-991897"></a>

## IEditableToolPaletteConfigManager::GetMutablePaletteConfig

Source/Developer/WidgetRegistration/Public/ToolkitBuilderConfig.h, строка 26 · prototype

```
FEditableToolPaletteSettings * IEditableToolPaletteConfigManager::GetMutablePaletteConfig(const FName & InstanceName)
```

Явное объявление · строки 26–26

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-991898"></a>

## IEditableToolPaletteConfigManager::GetConstPaletteConfig

Source/Developer/WidgetRegistration/Public/ToolkitBuilderConfig.h, строка 27 · prototype

```
const FEditableToolPaletteSettings * IEditableToolPaletteConfigManager::GetConstPaletteConfig(const FName & InstanceName)
```

Явное объявление · строки 27–27

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-991899"></a>

## IEditableToolPaletteConfigManager::SavePaletteConfig

Source/Developer/WidgetRegistration/Public/ToolkitBuilderConfig.h, строка 28 · prototype

```
void IEditableToolPaletteConfigManager::SavePaletteConfig(const FName & InstanceName)
```

Явное объявление · строки 28–28

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-991900"></a>

## IEditableToolPaletteConfigManager::~IEditableToolPaletteConfigManager

Source/Developer/WidgetRegistration/Public/ToolkitBuilderConfig.h, строка 29 · prototype

```
IEditableToolPaletteConfigManager::~IEditableToolPaletteConfigManager()
```

Явное объявление · строки 29–29

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-991901"></a>

## FToolkitStyle::FToolkitStyle

Source/Developer/WidgetRegistration/Public/ToolkitStyle.h, строка 19 · prototype

```
UE_API FToolkitStyle::FToolkitStyle()
```

[Разбор связанной реализации](symbols-0992.md#sym-991733)

<a id="sym-991902"></a>

## FToolkitStyle::Initialize

Source/Developer/WidgetRegistration/Public/ToolkitStyle.h, строка 20 · prototype

```
UE_API void FToolkitStyle::Initialize()
```

[Разбор связанной реализации](symbols-0992.md#sym-991734)

<a id="sym-991903"></a>

## FToolkitStyle::Shutdown

Source/Developer/WidgetRegistration/Public/ToolkitStyle.h, строка 21 · prototype

```
UE_API void FToolkitStyle::Shutdown()
```

[Разбор связанной реализации](symbols-0992.md#sym-991735)

<a id="sym-991904"></a>

## FToolkitStyle::Get

Source/Developer/WidgetRegistration/Public/ToolkitStyle.h, строка 22 · prototype

```
UE_API const ISlateStyle & FToolkitStyle::Get()
```

[Разбор связанной реализации](symbols-0992.md#sym-991738)

<a id="sym-991905"></a>

## FToolkitStyle::GetStyleSetName

Source/Developer/WidgetRegistration/Public/ToolkitStyle.h, строка 23 · prototype

```
UE_API const FName & FToolkitStyle::GetStyleSetName() const
```

[Разбор связанной реализации](symbols-0992.md#sym-991736)

<a id="sym-991906"></a>

## FToolkitStyle::Create

Source/Developer/WidgetRegistration/Public/ToolkitStyle.h, строка 27 · prototype

```
UE_API TSharedRef<class FSlateStyleSet> FToolkitStyle::Create()
```

[Разбор связанной реализации](symbols-0992.md#sym-991737)

<a id="sym-991907"></a>

## FWidgetRegistrationModule::StartupModule

Source/Developer/WidgetRegistration/Public/WidgetRegistrationModule.h, строка 19 · prototype

```
void FWidgetRegistrationModule::StartupModule()
```

[Разбор связанной реализации](symbols-0992.md#sym-991740)

<a id="sym-991908"></a>

## FWidgetRegistrationModule::ShutdownModule

Source/Developer/WidgetRegistration/Public/WidgetRegistrationModule.h, строка 21 · prototype

```
void FWidgetRegistrationModule::ShutdownModule()
```

[Разбор связанной реализации](symbols-0992.md#sym-991741)

<a id="sym-991909"></a>

## __anonaa45b2fc0111::CheckForStartup

Source/Developer/Windows/LiveCoding/Private/External/LC_API.cpp, строка 32 · function

```
bool __anonaa45b2fc0111::CheckForStartup(void)
```

AST · строки 32–41

```
34 Если (!g_startupThread)
36   Вызывает LC_ERROR_USER("%s", "Live++ was not started properly. Call lppStartup() first.")
37   Возвращает false
40 Возвращает true
```

<a id="sym-991910"></a>

## LppStartup

Source/Developer/Windows/LiveCoding/Private/External/LC_API.cpp, строка 45 · function

```
void LppStartup(void)
```

AST · строки 45–50

```
47 Записывает в g_startupThread значение new ClientStartupThread()
49 Вызывает restart::Startup()
```

<a id="sym-991911"></a>

## LppShutdown

Source/Developer/Windows/LiveCoding/Private/External/LC_API.cpp, строка 53 · function

```
void LppShutdown(void)
```

AST · строки 53–60

```
55 Вызывает restart::Shutdown()
58 Вызывает g_startupThread->Join()
59 Вызывает memory::DeleteAndNull(g_startupThread)
```

<a id="sym-991912"></a>

## LppGetVersion

Source/Developer/Windows/LiveCoding/Private/External/LC_API.cpp, строка 63 · function

```
const char * LppGetVersion(void)
```

AST · строки 63–66

```
65 Возвращает LPP_VERSION
```

<a id="sym-991913"></a>

## LppCheckVersion

Source/Developer/Windows/LiveCoding/Private/External/LC_API.cpp, строка 69 · function

```
int LppCheckVersion(const char * apiVersion)
```

AST · строки 69–78

```
71 Если (strcmp(apiVersion, LPP_VERSION) == 0)
73   Возвращает 1
76 Вызывает LC_ERROR_USER("Version mismatch detected. API version: %s, DLL version: %s", LPP_VERSION, apiVersion)
77 Возвращает 0
```

<a id="sym-991914"></a>

## LppRegisterProcessGroup

Source/Developer/Windows/LiveCoding/Private/External/LC_API.cpp, строка 81 · function

```
void LppRegisterProcessGroup(const char * groupName)
```

AST · строки 81–104

```
83 Если (!CheckForStartup())
85   Завершает вызов без значения
91 Объявляет — CriticalSection::ScopedLock lock(&g_ensureOneTimeStartup);
93 Объявляет — static bool firstTime = true;
94 Если (!firstTime)
97   Завершает вызов без значения
100 Записывает в firstTime значение false
103 Вызывает g_startupThread->Start(groupName, g_runMode)
```

<a id="sym-991915"></a>

## LppSyncPoint

Source/Developer/Windows/LiveCoding/Private/External/LC_API.cpp, строка 107 · function

```
void LppSyncPoint(void)
```

AST · строки 107–115

```
109 Если (!CheckForStartup())
111   Завершает вызов без значения
114 Вызывает syncPoint::EnterTarget()
```

<a id="sym-991916"></a>

## LppWaitForToken

Source/Developer/Windows/LiveCoding/Private/External/LC_API.cpp, строка 118 · function

```
void LppWaitForToken(void * token)
```

AST · строки 118–133

```
120 Если (!CheckForStartup())
122   Завершает вызов без значения
125 Если (!token)
129   Завершает вызов без значения
132 Вызывает g_startupThread->WaitForToken(token)
```

<a id="sym-991917"></a>

## LppTryWaitForToken

Source/Developer/Windows/LiveCoding/Private/External/LC_API.cpp, строка 137 · function

```
bool LppTryWaitForToken(void * token)
```

AST · строки 137–152

```
139 Если (!CheckForStartup())
141   Возвращает false
144 Если (!token)
148   Возвращает true
151 Возвращает g_startupThread->TryWaitForToken(token)
```

<a id="sym-991918"></a>

## LppTriggerRecompile

Source/Developer/Windows/LiveCoding/Private/External/LC_API.cpp, строка 156 · function

```
void LppTriggerRecompile(void)
```

AST · строки 156–164

```
158 Если (!CheckForStartup())
160   Завершает вызов без значения
163 Вызывает g_startupThread->TriggerRecompile()
```

<a id="sym-991919"></a>

## LppLogMessage

Source/Developer/Windows/LiveCoding/Private/External/LC_API.cpp, строка 167 · function

```
void LppLogMessage(const wchar_t * message)
```

AST · строки 167–175

```
169 Если (!CheckForStartup())
171   Завершает вызов без значения
174 Вызывает g_startupThread->LogMessage(message)
```

<a id="sym-991920"></a>

## LppBuildPatch

Source/Developer/Windows/LiveCoding/Private/External/LC_API.cpp, строка 178 · function

```
void LppBuildPatch(const wchar_t * moduleNames[],const wchar_t * objPaths[],const wchar_t * amalgamatedObjPaths[],unsigned int count)
```

AST · строки 178–186

```
180 Если (!CheckForStartup())
182   Завершает вызов без значения
185 Вызывает g_startupThread->BuildPatch(moduleNames, objPaths, amalgamatedObjPaths, count)
```

<a id="sym-991921"></a>

## LppInstallExceptionHandler

Source/Developer/Windows/LiveCoding/Private/External/LC_API.cpp, строка 189 · function

```
void LppInstallExceptionHandler(void)
```

AST · строки 189–197

```
191 Если (!CheckForStartup())
193   Завершает вызов без значения
196 Вызывает g_startupThread->InstallExceptionHandler()
```

<a id="sym-991922"></a>

## LppUseExternalBuildSystem

Source/Developer/Windows/LiveCoding/Private/External/LC_API.cpp, строка 200 · function

```
void LppUseExternalBuildSystem(void)
```

AST · строки 200–208

```
202 Если (!CheckForStartup())
204   Завершает вызов без значения
207 Записывает в g_runMode значение RunMode::EXTERNAL_BUILD_SYSTEM
```

<a id="sym-991923"></a>

## LppTriggerRestart

Source/Developer/Windows/LiveCoding/Private/External/LC_API.cpp, строка 211 · function

```
void LppTriggerRestart(void)
```

AST · строки 211–219

```
213 Если (!CheckForStartup())
215   Завершает вызов без значения
218 Возвращает g_startupThread->TriggerRestart()
```

<a id="sym-991924"></a>

## LppWantsRestart

Source/Developer/Windows/LiveCoding/Private/External/LC_API.cpp, строка 222 · function

```
int LppWantsRestart(void)
```

AST · строки 222–230

```
224 Если (!CheckForStartup())
226   Возвращает 0
229 Возвращает restart::WasRequested()
```

<a id="sym-991925"></a>

## LppRestart

Source/Developer/Windows/LiveCoding/Private/External/LC_API.cpp, строка 233 · function

```
void LppRestart(lpp::RestartBehaviour behaviour,unsigned int exitCode)
```

AST · строки 233–241

```
235 Если (!CheckForStartup())
237   Завершает вызов без значения
240 Вызывает restart::Execute(behaviour, exitCode)
```

<a id="sym-991926"></a>

## LppEnableModule

Source/Developer/Windows/LiveCoding/Private/External/LC_API.cpp, строка 244 · function

```
void * LppEnableModule(const wchar_t * nameOfExeOrDll)
```

AST · строки 244–252

```
246 Если (!CheckForStartup())
248   Возвращает nullptr
251 Возвращает g_startupThread->EnableModule(nameOfExeOrDll)
```

<a id="sym-991927"></a>

## LppEnableModules

Source/Developer/Windows/LiveCoding/Private/External/LC_API.cpp, строка 255 · function

```
void * LppEnableModules(const wchar_t * namesOfExeOrDll[],unsigned int count)
```

AST · строки 255–263

```
257 Если (!CheckForStartup())
259   Возвращает nullptr
262 Возвращает g_startupThread->EnableModules(namesOfExeOrDll, count)
```

<a id="sym-991928"></a>

## LppEnableAllModules

Source/Developer/Windows/LiveCoding/Private/External/LC_API.cpp, строка 266 · function

```
void * LppEnableAllModules(const wchar_t * nameOfExeOrDll)
```

AST · строки 266–274

```
268 Если (!CheckForStartup())
270   Возвращает nullptr
273 Возвращает g_startupThread->EnableAllModules(nameOfExeOrDll)
```

<a id="sym-991929"></a>

## LppDisableModule

Source/Developer/Windows/LiveCoding/Private/External/LC_API.cpp, строка 277 · function

```
void * LppDisableModule(const wchar_t * nameOfExeOrDll)
```

AST · строки 277–285

```
279 Если (!CheckForStartup())
281   Возвращает nullptr
284 Возвращает g_startupThread->DisableModule(nameOfExeOrDll)
```

<a id="sym-991930"></a>

## LppDisableModules

Source/Developer/Windows/LiveCoding/Private/External/LC_API.cpp, строка 288 · function

```
void * LppDisableModules(const wchar_t * namesOfExeOrDll[],unsigned int count)
```

AST · строки 288–296

```
290 Если (!CheckForStartup())
292   Возвращает nullptr
295 Возвращает g_startupThread->DisableModules(namesOfExeOrDll, count)
```

<a id="sym-991931"></a>

## LppDisableAllModules

Source/Developer/Windows/LiveCoding/Private/External/LC_API.cpp, строка 299 · function

```
void * LppDisableAllModules(const wchar_t * nameOfExeOrDll)
```

AST · строки 299–307

```
301 Если (!CheckForStartup())
303   Возвращает nullptr
306 Возвращает g_startupThread->DisableAllModules(nameOfExeOrDll)
```

<a id="sym-991932"></a>

## LppShowConsole

Source/Developer/Windows/LiveCoding/Private/External/LC_API.cpp, строка 311 · function

```
void LppShowConsole()
```

Передаёт управление g_startupThread->ShowConsole без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 311–314

```
313 Вызывает g_startupThread->ShowConsole()
```

<a id="sym-991933"></a>

## LppSetVisible

Source/Developer/Windows/LiveCoding/Private/External/LC_API.cpp, строка 319 · function

```
void LppSetVisible(bool visible)
```

Передаёт управление g_startupThread->SetVisible с аргументами visible. Сам вызов записан как отдельная инструкция.

AST · строки 319–322

```
321 Вызывает g_startupThread->SetVisible(visible)
```

<a id="sym-991934"></a>

## LppSetActive

Source/Developer/Windows/LiveCoding/Private/External/LC_API.cpp, строка 328 · function

```
void LppSetActive(bool active)
```

Передаёт управление g_startupThread->SetActive с аргументами active. Сам вызов записан как отдельная инструкция.

AST · строки 328–331

```
330 Вызывает g_startupThread->SetActive(active)
```

<a id="sym-991935"></a>

## LppSetBuildArguments

Source/Developer/Windows/LiveCoding/Private/External/LC_API.cpp, строка 336 · function

```
void LppSetBuildArguments(const wchar_t * arguments)
```

Передаёт управление g_startupThread->SetBuildArguments с аргументами arguments. Сам вызов записан как отдельная инструкция.

AST · строки 336–339

```
338 Вызывает g_startupThread->SetBuildArguments(arguments)
```

<a id="sym-991936"></a>

## LppEnableLazyLoadedModule

Source/Developer/Windows/LiveCoding/Private/External/LC_API.cpp, строка 343 · function

```
void * LppEnableLazyLoadedModule(const wchar_t * nameOfExeOrDll)
```

AST · строки 343–347

```
345 Объявляет — HMODULE baseAddress = GetModuleHandle(nameOfExeOrDll);
346 Возвращает g_startupThread->EnableLazyLoadedModule(nameOfExeOrDll, baseAddress)
```

<a id="sym-991937"></a>

## LppSetReinstancingFlow

Source/Developer/Windows/LiveCoding/Private/External/LC_API.cpp, строка 351 · function

```
void LppSetReinstancingFlow(bool enable)
```

Передаёт управление g_startupThread->SetReinstancingFlow с аргументами enable. Сам вызов записан как отдельная инструкция.

AST · строки 351–354

```
353 Вызывает g_startupThread->SetReinstancingFlow(enable)
```

<a id="sym-991938"></a>

## LppDisableCompileFinishNotification

Source/Developer/Windows/LiveCoding/Private/External/LC_API.cpp, строка 358 · function

```
void LppDisableCompileFinishNotification()
```

Передаёт управление g_startupThread->DisableCompileFinishNotification без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 358–361

```
360 Вызывает g_startupThread->DisableCompileFinishNotification()
```

<a id="sym-991939"></a>

## LppEnableModulesEx

Source/Developer/Windows/LiveCoding/Private/External/LC_API.cpp, строка 365 · function

```
void * LppEnableModulesEx(const wchar_t * moduleNames[],unsigned int moduleCount,const wchar_t * lazyLoadModuleNames[],unsigned int lazyLoadModuleCount,const uintptr_t * reservedPages,unsigned int reservedPagesCount)
```

AST · строки 365–373

```
367 Если (!CheckForStartup())
369   Возвращает nullptr
372 Возвращает g_startupThread->EnableModulesEx(moduleNames, moduleCount, lazyLoadModuleNames, lazyLoadModuleCount, reservedPages, reservedPagesCount)
```

<a id="sym-991940"></a>

## LppApplySettingBool

Source/Developer/Windows/LiveCoding/Private/External/LC_API.cpp, строка 377 · function

```
void LppApplySettingBool(const char * settingName,int value)
```

AST · строки 377–385

```
379 Если (!CheckForStartup())
381   Завершает вызов без значения
384 Вызывает g_startupThread->ApplySettingBool(settingName, value)
```

<a id="sym-991941"></a>

## LppApplySettingInt

Source/Developer/Windows/LiveCoding/Private/External/LC_API.cpp, строка 388 · function

```
void LppApplySettingInt(const char * settingName,int value)
```

AST · строки 388–396

```
390 Если (!CheckForStartup())
392   Завершает вызов без значения
395 Вызывает g_startupThread->ApplySettingInt(settingName, value)
```

<a id="sym-991942"></a>

## LppApplySettingString

Source/Developer/Windows/LiveCoding/Private/External/LC_API.cpp, строка 399 · function

```
void LppApplySettingString(const char * settingName,const wchar_t * value)
```

AST · строки 399–407

```
401 Если (!CheckForStartup())
403   Завершает вызов без значения
406 Вызывает g_startupThread->ApplySettingString(settingName, value)
```

<a id="sym-991943"></a>

## LppStartup

Source/Developer/Windows/LiveCoding/Private/External/LC_API.h, строка 20 · prototype

```
void LppStartup(void)
```

[Разбор связанной реализации](symbols-0992.md#sym-991910)

<a id="sym-991944"></a>

## LppShutdown

Source/Developer/Windows/LiveCoding/Private/External/LC_API.h, строка 21 · prototype

```
void LppShutdown(void)
```

[Разбор связанной реализации](symbols-0992.md#sym-991911)

<a id="sym-991945"></a>

## LppGetVersion

Source/Developer/Windows/LiveCoding/Private/External/LC_API.h, строка 22 · prototype

```
const char * LppGetVersion(void)
```

[Разбор связанной реализации](symbols-0992.md#sym-991912)

<a id="sym-991946"></a>

## LppCheckVersion

Source/Developer/Windows/LiveCoding/Private/External/LC_API.h, строка 23 · prototype

```
int LppCheckVersion(const char * apiVersion)
```

[Разбор связанной реализации](symbols-0992.md#sym-991913)

<a id="sym-991947"></a>

## LppRegisterProcessGroup

Source/Developer/Windows/LiveCoding/Private/External/LC_API.h, строка 24 · prototype

```
void LppRegisterProcessGroup(const char * groupName)
```

[Разбор связанной реализации](symbols-0992.md#sym-991914)

<a id="sym-991948"></a>

## LppSyncPoint

Source/Developer/Windows/LiveCoding/Private/External/LC_API.h, строка 25 · prototype

```
void LppSyncPoint(void)
```

[Разбор связанной реализации](symbols-0992.md#sym-991915)

<a id="sym-991949"></a>

## LppWaitForToken

Source/Developer/Windows/LiveCoding/Private/External/LC_API.h, строка 26 · prototype

```
void LppWaitForToken(void * token)
```

[Разбор связанной реализации](symbols-0992.md#sym-991916)

<a id="sym-991950"></a>

## LppTryWaitForToken

Source/Developer/Windows/LiveCoding/Private/External/LC_API.h, строка 28 · prototype

```
bool LppTryWaitForToken(void * token)
```

[Разбор связанной реализации](symbols-0992.md#sym-991917)

Комментарий исходника

```
BEGIN EPIC MOD - Adding LppTryWaitForToken
```

<a id="sym-991951"></a>

## LppTriggerRecompile

Source/Developer/Windows/LiveCoding/Private/External/LC_API.h, строка 30 · prototype

```
void LppTriggerRecompile(void)
```

[Разбор связанной реализации](symbols-0992.md#sym-991918)

Комментарий исходника

```
END EPIC MOD
```

<a id="sym-991952"></a>

## LppLogMessage

Source/Developer/Windows/LiveCoding/Private/External/LC_API.h, строка 31 · prototype

```
void LppLogMessage(const wchar_t * message)
```

[Разбор связанной реализации](symbols-0992.md#sym-991919)

<a id="sym-991953"></a>

## LppBuildPatch

Source/Developer/Windows/LiveCoding/Private/External/LC_API.h, строка 32 · prototype

```
void LppBuildPatch(const wchar_t * moduleNames[],const wchar_t * objPaths[],const wchar_t * amalgamatedObjPaths[],unsigned int count)
```

[Разбор связанной реализации](symbols-0992.md#sym-991920)

<a id="sym-991954"></a>

## LppInstallExceptionHandler

Source/Developer/Windows/LiveCoding/Private/External/LC_API.h, строка 33 · prototype

```
void LppInstallExceptionHandler(void)
```

[Разбор связанной реализации](symbols-0992.md#sym-991921)

<a id="sym-991955"></a>

## LppUseExternalBuildSystem

Source/Developer/Windows/LiveCoding/Private/External/LC_API.h, строка 34 · prototype

```
void LppUseExternalBuildSystem(void)
```

[Разбор связанной реализации](symbols-0992.md#sym-991922)

<a id="sym-991956"></a>

## LppTriggerRestart

Source/Developer/Windows/LiveCoding/Private/External/LC_API.h, строка 35 · prototype

```
void LppTriggerRestart(void)
```

[Разбор связанной реализации](symbols-0992.md#sym-991923)

<a id="sym-991957"></a>

## LppWantsRestart

Source/Developer/Windows/LiveCoding/Private/External/LC_API.h, строка 36 · prototype

```
int LppWantsRestart(void)
```

[Разбор связанной реализации](symbols-0992.md#sym-991924)

<a id="sym-991958"></a>

## LppRestart

Source/Developer/Windows/LiveCoding/Private/External/LC_API.h, строка 37 · prototype

```
void LppRestart(lpp::RestartBehaviour behaviour,unsigned int exitCode)
```

[Разбор связанной реализации](symbols-0992.md#sym-991925)

<a id="sym-991959"></a>

## LppEnableModule

Source/Developer/Windows/LiveCoding/Private/External/LC_API.h, строка 38 · prototype

```
void * LppEnableModule(const wchar_t * nameOfExeOrDll)
```

[Разбор связанной реализации](symbols-0992.md#sym-991926)

<a id="sym-991960"></a>

## LppEnableModules

Source/Developer/Windows/LiveCoding/Private/External/LC_API.h, строка 39 · prototype

```
void * LppEnableModules(const wchar_t * namesOfExeOrDll[],unsigned int count)
```

[Разбор связанной реализации](symbols-0992.md#sym-991927)

<a id="sym-991961"></a>

## LppEnableAllModules

Source/Developer/Windows/LiveCoding/Private/External/LC_API.h, строка 40 · prototype

```
void * LppEnableAllModules(const wchar_t * nameOfExeOrDll)
```

[Разбор связанной реализации](symbols-0992.md#sym-991928)

<a id="sym-991962"></a>

## LppDisableModule

Source/Developer/Windows/LiveCoding/Private/External/LC_API.h, строка 41 · prototype

```
void * LppDisableModule(const wchar_t * nameOfExeOrDll)
```

[Разбор связанной реализации](symbols-0992.md#sym-991929)

<a id="sym-991963"></a>

## LppDisableModules

Source/Developer/Windows/LiveCoding/Private/External/LC_API.h, строка 42 · prototype

```
void * LppDisableModules(const wchar_t * namesOfExeOrDll[],unsigned int count)
```

[Разбор связанной реализации](symbols-0992.md#sym-991930)

<a id="sym-991964"></a>

## LppDisableAllModules

Source/Developer/Windows/LiveCoding/Private/External/LC_API.h, строка 43 · prototype

```
void * LppDisableAllModules(const wchar_t * nameOfExeOrDll)
```

[Разбор связанной реализации](symbols-0992.md#sym-991931)

<a id="sym-991965"></a>

## LppShowConsole

Source/Developer/Windows/LiveCoding/Private/External/LC_API.h, строка 45 · prototype

```
void LppShowConsole()
```

[Разбор связанной реализации](symbols-0992.md#sym-991932)

Комментарий исходника

```
BEGIN EPIC MOD - Additional functions
```

<a id="sym-991966"></a>

## LppSetVisible

Source/Developer/Windows/LiveCoding/Private/External/LC_API.h, строка 46 · prototype

```
void LppSetVisible(bool visible)
```

[Разбор связанной реализации](symbols-0992.md#sym-991933)

<a id="sym-991967"></a>

## LppSetActive

Source/Developer/Windows/LiveCoding/Private/External/LC_API.h, строка 47 · prototype

```
void LppSetActive(bool active)
```

[Разбор связанной реализации](symbols-0992.md#sym-991934)

<a id="sym-991968"></a>

## LppSetBuildArguments

Source/Developer/Windows/LiveCoding/Private/External/LC_API.h, строка 48 · prototype

```
void LppSetBuildArguments(const wchar_t * arguments)
```

[Разбор связанной реализации](symbols-0992.md#sym-991935)

<a id="sym-991969"></a>

## LppEnableLazyLoadedModule

Source/Developer/Windows/LiveCoding/Private/External/LC_API.h, строка 49 · prototype

```
void * LppEnableLazyLoadedModule(const wchar_t * nameOfExeOrDll)
```

[Разбор связанной реализации](symbols-0992.md#sym-991936)

<a id="sym-991970"></a>

## LppSetReinstancingFlow

Source/Developer/Windows/LiveCoding/Private/External/LC_API.h, строка 50 · prototype

```
void LppSetReinstancingFlow(bool enable)
```

[Разбор связанной реализации](symbols-0992.md#sym-991937)

<a id="sym-991971"></a>

## LppDisableCompileFinishNotification

Source/Developer/Windows/LiveCoding/Private/External/LC_API.h, строка 51 · prototype

```
void LppDisableCompileFinishNotification()
```

[Разбор связанной реализации](symbols-0992.md#sym-991938)

<a id="sym-991972"></a>

## LppEnableModulesEx

Source/Developer/Windows/LiveCoding/Private/External/LC_API.h, строка 52 · prototype

```
void * LppEnableModulesEx(const wchar_t * moduleNames[],unsigned int moduleCount,const wchar_t * lazyLoadModuleNames[],unsigned int lazyLoadModuleCount,const uintptr_t * reservedPages,unsigned int reservedPagesCount)
```

[Разбор связанной реализации](symbols-0992.md#sym-991939)

<a id="sym-991973"></a>

## LppApplySettingBool

Source/Developer/Windows/LiveCoding/Private/External/LC_API.h, строка 54 · prototype

```
void LppApplySettingBool(const char * settingName,int value)
```

[Разбор связанной реализации](symbols-0992.md#sym-991940)

Комментарий исходника

```
END EPIC MOD
```

<a id="sym-991974"></a>

## LppApplySettingInt

Source/Developer/Windows/LiveCoding/Private/External/LC_API.h, строка 55 · prototype

```
void LppApplySettingInt(const char * settingName,int value)
```

[Разбор связанной реализации](symbols-0992.md#sym-991941)

<a id="sym-991975"></a>

## LppApplySettingString

Source/Developer/Windows/LiveCoding/Private/External/LC_API.h, строка 56 · prototype

```
void LppApplySettingString(const char * settingName,const wchar_t * value)
```

[Разбор связанной реализации](symbols-0992.md#sym-991942)

<a id="sym-991976"></a>

## Atomic::IncrementConsistent

Source/Developer/Windows/LiveCoding/Private/External/LC_Atomic_Windows.cpp, строка 12 · function

```
void Atomic::IncrementConsistent(volatile int32_t * value)
```

AST · строки 12–21

```
14 Операция — LC_COMPILER_FENCE
15 Операция — LC_MEMORY_FENCE
16 Операция — LC_COMPILER_FENCE
17 Вызывает ::_InterlockedIncrement(reinterpret_cast<volatile long*>(value))
18 Операция — LC_COMPILER_FENCE
19 Операция — LC_MEMORY_FENCE
20 Операция — LC_COMPILER_FENCE
```

<a id="sym-991977"></a>

## Atomic::DecrementConsistent

Source/Developer/Windows/LiveCoding/Private/External/LC_Atomic_Windows.cpp, строка 24 · function

```
void Atomic::DecrementConsistent(volatile int32_t * value)
```

AST · строки 24–33

```
26 Операция — LC_COMPILER_FENCE
27 Операция — LC_MEMORY_FENCE
28 Операция — LC_COMPILER_FENCE
29 Вызывает ::_InterlockedDecrement(reinterpret_cast<volatile long*>(value))
30 Операция — LC_COMPILER_FENCE
31 Операция — LC_MEMORY_FENCE
32 Операция — LC_COMPILER_FENCE
```

<a id="sym-991978"></a>

## Atomic::IncrementConsistent

Source/Developer/Windows/LiveCoding/Private/External/LC_Atomic_Windows.h, строка 14 · prototype

```
void Atomic::IncrementConsistent(volatile int32_t * value)
```

[Разбор связанной реализации](symbols-0992.md#sym-991976)

Комментарий исходника

```
Increments a value atomically, guaranteeing sequential consistency.
```

<a id="sym-991979"></a>

## Atomic::DecrementConsistent

Source/Developer/Windows/LiveCoding/Private/External/LC_Atomic_Windows.h, строка 17 · prototype

```
void Atomic::DecrementConsistent(volatile int32_t * value)
```

[Разбор связанной реализации](symbols-0992.md#sym-991977)

Комментарий исходника

```
Decrements a value atomically, guaranteeing sequential consistency.
```

<a id="sym-991980"></a>

## bitUtil::RoundUpToMultiple

Source/Developer/Windows/LiveCoding/Private/External/LC_BitUtil.h, строка 16 · function

```
T bitUtil::RoundUpToMultiple(T numToRound,T multipleOf)
```

AST · строки 16–20

```
18 Операция — static_assert(std::is_unsigned<T>::value == true, "T must be an unsigned type.");
19 Возвращает (numToRound + (multipleOf - 1u)) & ~(multipleOf - 1u)
```

<a id="sym-991981"></a>

## bitUtil::IsPowerOfTwo

Source/Developer/Windows/LiveCoding/Private/External/LC_BitUtil.h, строка 25 · function

```
bool bitUtil::IsPowerOfTwo(T value)
```

AST · строки 25–29

```
27 Операция — static_assert(std::is_unsigned<T>::value == true, "T must be an unsigned type.");
28 Возвращает value && !(value & (value - 1u))
```

<a id="sym-991982"></a>

## bitUtil::BitScanReverse

Source/Developer/Windows/LiveCoding/Private/External/LC_BitUtil.h, строка 33 · function

```
uint32_t bitUtil::BitScanReverse(uint32_t value)
```

AST · строки 33–38

```
35 Объявляет — DWORD index = 0u;
36 Вызывает ::_BitScanReverse(&index, value)
37 Возвращает index
```

<a id="sym-991983"></a>

## actions::RegisterProcessFinished::Execute

Source/Developer/Windows/LiveCoding/Private/External/LC_ClientCommandActions.cpp, строка 19 · function

```
bool actions::RegisterProcessFinished::Execute(const CommandType * command,const DuplexPipe * pipe,void * context,const void *,size_t)
```

Границы Ctags · строки 19–28

```
21 Объявляет — bool* successfullyRegisteredProcess = static_cast<bool*>(context);
22 Записывает в *successfullyRegisteredProcess значение command->success
24 Вызывает pipe->SendAck()
27 Возвращает false
```

<a id="sym-991984"></a>

## actions::EnableModulesFinished::Execute

Source/Developer/Windows/LiveCoding/Private/External/LC_ClientCommandActions.cpp, строка 31 · function

```
bool actions::EnableModulesFinished::Execute(const CommandType * command,const DuplexPipe * pipe,void *,const void *,size_t)
```

Границы Ctags · строки 31–38

```
33 Объявляет — Event* event = static_cast<Event*>(command->token);
34 Вызывает event->Signal()
35 Вызывает pipe->SendAck()
37 Возвращает false
```

<a id="sym-991985"></a>

## actions::DisableModulesFinished::Execute

Source/Developer/Windows/LiveCoding/Private/External/LC_ClientCommandActions.cpp, строка 41 · function

```
bool actions::DisableModulesFinished::Execute(const CommandType * command,const DuplexPipe * pipe,void *,const void *,size_t)
```

Границы Ctags · строки 41–48

```
43 Объявляет — Event* event = static_cast<Event*>(command->token);
44 Вызывает event->Signal()
45 Вызывает pipe->SendAck()
47 Возвращает false
```

<a id="sym-991986"></a>

## actions::EnterSyncPoint::Execute

Source/Developer/Windows/LiveCoding/Private/External/LC_ClientCommandActions.cpp, строка 51 · function

```
bool actions::EnterSyncPoint::Execute(const CommandType *,const DuplexPipe * pipe,void *,const void *,size_t)
```

Границы Ctags · строки 51–57

```
53 Вызывает syncPoint::Enter()
54 Вызывает pipe->SendAck()
56 Возвращает true
```

<a id="sym-991987"></a>

## actions::LeaveSyncPoint::Execute

Source/Developer/Windows/LiveCoding/Private/External/LC_ClientCommandActions.cpp, строка 60 · function

```
bool actions::LeaveSyncPoint::Execute(const CommandType *,const DuplexPipe * pipe,void *,const void *,size_t)
```

Границы Ctags · строки 60–66

```
62 Вызывает syncPoint::Leave()
63 Вызывает pipe->SendAck()
65 Возвращает true
```

<a id="sym-991988"></a>

## actions::CallHooks::Execute

Source/Developer/Windows/LiveCoding/Private/External/LC_ClientCommandActions.cpp, строка 69 · function

```
bool actions::CallHooks::Execute(const CommandType * command,const DuplexPipe * pipe,void *,const void * payload,size_t)
```

Границы Ctags · строки 69–101

```
71 Выбор ветви — switch (command->type)
73   Ветка hook::Type::PREPATCH
74     Вызывает hook::CallHooksInRange<hook::PrepatchFunction>(command->rangeBegin, command->rangeEnd)
75     Выходит из ближайшего цикла или switch — break;
77   Ветка hook::Type::POSTPATCH
78     Вызывает hook::CallHooksInRange<hook::PostpatchFunction>(command->rangeBegin, command->rangeEnd)
79     Выходит из ближайшего цикла или switch — break;
81   Ветка hook::Type::COMPILE_START
82     Вызывает hook::CallHooksInRange<hook::CompileStartFunction>(command->rangeBegin, command->rangeEnd)
83     Выходит из ближайшего цикла или switch — break;
85   Ветка hook::Type::COMPILE_SUCCESS
86     Вызывает hook::CallHooksInRange<hook::CompileSuccessFunction>(command->rangeBegin, command->rangeEnd)
87     Выходит из ближайшего цикла или switch — break;
89   Ветка hook::Type::COMPILE_ERROR
90     Вызывает hook::CallHooksInRange<hook::CompileErrorFunction>(command->rangeBegin, command->rangeEnd)
91     Выходит из ближайшего цикла или switch — break;
93   Ветка hook::Type::COMPILE_ERROR_MESSAGE
94     Вызывает hook::CallHooksInRange<hook::CompileErrorMessageFunction>(command->rangeBegin, command->rangeEnd, static_cast<const wchar_t*>(payload))
95     Выходит из ближайшего цикла или switch — break;
98 Вызывает pipe->SendAck()
100 Возвращает true
```

<a id="sym-991989"></a>

## LiveCodingBeginPatch

Source/Developer/Windows/LiveCoding/Private/External/LC_ClientCommandActions.cpp, строка 115 · prototype

```
void LiveCodingBeginPatch()
```

Комментарий исходника

```
BEGIN EPIC MOD - Support for object reinstancing. We need to call a global post-patch handler, rather than just getting individual callbacks for modified modules.
```

<a id="sym-991990"></a>

## LiveCodingEndCompile

Source/Developer/Windows/LiveCoding/Private/External/LC_ClientCommandActions.cpp, строка 119 · prototype

```
void LiveCodingEndCompile()
```

Комментарий исходника

```
BEGIN EPIC MOD - Notification that compilation has finished
```

<a id="sym-991991"></a>

## LiveCodingPreCompile

Source/Developer/Windows/LiveCoding/Private/External/LC_ClientCommandActions.cpp, строка 123 · prototype

```
void LiveCodingPreCompile()
```

Комментарий исходника

```
BEGIN EPIC MOD
```

<a id="sym-991992"></a>

## LiveCodingPostCompile

Source/Developer/Windows/LiveCoding/Private/External/LC_ClientCommandActions.cpp, строка 124 · prototype

```
void LiveCodingPostCompile(commands::PostCompileResult postCompileResult)
```

Реализация для этой записи пока не установлена.

<a id="sym-991993"></a>

## LiveCodingTriggerReload

Source/Developer/Windows/LiveCoding/Private/External/LC_ClientCommandActions.cpp, строка 125 · prototype

```
void LiveCodingTriggerReload()
```

Реализация для этой записи пока не установлена.

<a id="sym-991994"></a>

## actions::LoadPatch::Execute

Source/Developer/Windows/LiveCoding/Private/External/LC_ClientCommandActions.cpp, строка 128 · function

```
bool actions::LoadPatch::Execute(const CommandType * command,const DuplexPipe * pipe,void *,const void *,size_t)
```

Границы Ctags · строки 128–155

```
131 Объявляет — HMODULE module = ::LoadLibraryW(command->path);
134 Если (module != nullptr)
136   Операция — typedef void InitNatvisHelpersFunc(uint8** NameTable, FChunkedFixedUObjectArray* ObjectArray, UE::Core::FVisualizerDebuggingState* DebuggingState);
138   Объявляет — InitNatvisHelpersFunc* InitNatvisHelpers = (InitNatvisHelpersFunc*)(void*)GetProcAddress(module, "InitNatvisHelpers");
139   Если (InitNatvisHelpers != nullptr)
141     Вызывает (*InitNatvisHelpers)(GNameBlocksDebug, GObjectArrayForDebugVisualizers, GDebuggingState)
146 Вызывает LiveCodingBeginPatch()
149 Вызывает pipe->SendAck()
152 Вызывает pipe->SendCommandAndWaitForAck(commands::LoadPatchInfo { module }, nullptr, 0u)
154 Возвращает true
```

<a id="sym-991995"></a>

## actions::UnloadPatch::Execute

Source/Developer/Windows/LiveCoding/Private/External/LC_ClientCommandActions.cpp, строка 158 · function

```
bool actions::UnloadPatch::Execute(const CommandType * command,const DuplexPipe * pipe,void *,const void *,size_t)
```

Границы Ctags · строки 158–165

```
161 Вызывает ::FreeLibrary(command->module)
162 Вызывает pipe->SendAck()
164 Возвращает true
```

<a id="sym-991996"></a>

## actions::CallEntryPoint::Execute

Source/Developer/Windows/LiveCoding/Private/External/LC_ClientCommandActions.cpp, строка 168 · function

```
bool actions::CallEntryPoint::Execute(const CommandType * command,const DuplexPipe * pipe,void *,const void *,size_t)
```

Границы Ctags · строки 168–174

```
170 Вызывает executable::CallDllEntryPoint(command->moduleBase, command->entryPointRva)
171 Вызывает pipe->SendAck()
173 Возвращает true
```

<a id="sym-991997"></a>

## actions::LogOutput::Execute

Source/Developer/Windows/LiveCoding/Private/External/LC_ClientCommandActions.cpp, строка 177 · function

```
bool actions::LogOutput::Execute(const CommandType *,const DuplexPipe * pipe,void *,const void * payload,size_t)
```

Границы Ctags · строки 177–185

```
180 Вызывает Logging::LogNoFormat<Logging::Channel::USER>(static_cast<const wchar_t*>(payload))
182 Вызывает pipe->SendAck()
184 Возвращает true
```

<a id="sym-991998"></a>

## actions::CompilationFinished::Execute

Source/Developer/Windows/LiveCoding/Private/External/LC_ClientCommandActions.cpp, строка 187 · function

```
bool actions::CompilationFinished::Execute(const CommandType *,const DuplexPipe * pipe,void *,const void *,size_t)
```

Границы Ctags · строки 187–197

```
189 Вызывает pipe->SendAck()
192 Вызывает LiveCodingEndCompile()
196 Возвращает false
```

<a id="sym-991999"></a>

## actions::HandleExceptionFinished::Execute

Source/Developer/Windows/LiveCoding/Private/External/LC_ClientCommandActions.cpp, строка 200 · function

```
bool actions::HandleExceptionFinished::Execute(const CommandType * command,const DuplexPipe * pipe,void * context,const void *,size_t)
```

Границы Ctags · строки 200–212

```
202 Объявляет — ClientUserCommandThread::ExceptionResult* resultContext = static_cast<ClientUserCommandThread::ExceptionResult*>(context);
203 Записывает в resultContext->returnAddress значение command->returnAddress
204 Записывает в resultContext->framePointer значение command->framePointer
205 Записывает в resultContext->stackPointer значение command->stackPointer
206 Записывает в resultContext->continueExecution значение command->continueExecution
208 Вызывает pipe->SendAck()
211 Возвращает false
```

<a id="sym-992000"></a>

## actions::PreCompile::Execute

Source/Developer/Windows/LiveCoding/Private/External/LC_ClientCommandActions.cpp, строка 216 · function

```
bool actions::PreCompile::Execute(const CommandType *,const DuplexPipe * pipe,void *,const void *,size_t)
```

Границы Ctags · строки 216–222

```
218 Вызывает LiveCodingPreCompile()
219 Вызывает pipe->SendAck()
221 Возвращает true
```

