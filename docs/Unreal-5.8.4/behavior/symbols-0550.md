# Записи 549001–550000

[По модулям](README.md) · [Предыдущий том](symbols-0549.md) · [Следующий том](symbols-0551.md)

<a id="sym-549001"></a>

## UE::Online::FStatsOSSAdapter::QueryStats::__anonfa6b3f8c0302

Plugins/Online/OnlineServicesOSSAdapter/Source/Private/Online/StatsOSSAdapter.cpp, строка 156 · function

```
UE::Online::FStatsOSSAdapter::QueryStats::__anonfa6b3f8c0302(TOnlineAsyncOp<FQueryStats>& Op)
```

Лямбда AST · строки 156–192

```
155 Захват лямбды — [this]
157 Объявляет — const FUniqueNetIdPtr LocalUniqueNetId = Auth->GetUniqueNetId(Op.GetParams().LocalAccountId);
158 Объявляет — const FUniqueNetIdPtr TargetUniqueNetId = Auth->GetUniqueNetId(Op.GetParams().TargetAccountId);
160 Если (!LocalUniqueNetId || !TargetUniqueNetId)
162   Вызывает Op.SetError(Errors::InvalidUser())
163   Завершает вызов без значения
166 Вызывает StatsInterface->QueryStats(LocalUniqueNetId.ToSharedRef(), TargetUniqueNetId.ToSharedRef(), *MakeDelegateAdapter(this, [this, WeakOp = Op.AsWeak()](const FOnlineErrorOss& OnlineError, const TSharedPtr<const FOnlineStatsUserStats>& QueriedStats) mutable { if (TSharedPtr<TOnlineAsyncOp<FQueryStats>> PinnedOp = WeakOp.Pin()) { if (!OnlineError.WasSuccessful()) { PinnedOp->SetError(Errors::FromOssError(OnlineError)); return; } FQueryStats::Result Result; for (const TPair<FString, FOnlineStatValue>& StatPair : QueriedStats->Stats) { FStatValue StatValue; ConvertStatValueV1ToStatValueV2(StatPair.Value, StatValue); Result.Stats.Emplace(StatPair.Key, MoveTemp(StatValue)); } FUserStats UserStats; UserStats.AccountId = PinnedOp->GetParams().TargetAccountId; UserStats.Stats = Result.Stats; CacheUserStats(UserStats); PinnedOp->SetResult(MoveTemp(Result)); } }))
```

<a id="sym-549002"></a>

## UE::Online::FStatsOSSAdapter::QueryStats::__anonfa6b3f8c0302::__anonfa6b3f8c0402

Plugins/Online/OnlineServicesOSSAdapter/Source/Private/Online/StatsOSSAdapter.cpp, строка 167 · function

```
UE::Online::FStatsOSSAdapter::QueryStats::__anonfa6b3f8c0302::__anonfa6b3f8c0402(const FOnlineErrorOss& OnlineError, const TSharedPtr<const FOnlineStatsUserStats>& QueriedStats)
```

Лямбда AST · строки 167–191

```
166 Захват лямбды — [this, WeakOp = Op.AsWeak()]
168 Если (TSharedPtr<TOnlineAsyncOp<FQueryStats>> PinnedOp = WeakOp.Pin())
170   Если (!OnlineError.WasSuccessful())
172     Вызывает PinnedOp->SetError(Errors::FromOssError(OnlineError))
173     Завершает вызов без значения
176   Объявляет — FQueryStats::Result Result;
177   Перебор — for (const TPair<FString, FOnlineStatValue>& StatPair : QueriedStats->Stats)
179     Объявляет — FStatValue StatValue;
180     Вызывает ConvertStatValueV1ToStatValueV2(StatPair.Value, StatValue)
181     Вызывает Result.Stats.Emplace(StatPair.Key, MoveTemp(StatValue))
184   Объявляет — FUserStats UserStats;
185   Записывает в UserStats.AccountId значение PinnedOp->GetParams().TargetAccountId
186   Записывает в UserStats.Stats значение Result.Stats
187   Вызывает CacheUserStats(UserStats)
189   Вызывает PinnedOp->SetResult(MoveTemp(Result))
```

<a id="sym-549003"></a>

## UE::Online::FStatsOSSAdapter::BatchQueryStats

Plugins/Online/OnlineServicesOSSAdapter/Source/Private/Online/StatsOSSAdapter.cpp, строка 198 · function

```
TOnlineAsyncOpHandle<FBatchQueryStats> UE::Online::FStatsOSSAdapter::BatchQueryStats(FBatchQueryStats::Params && Params)
```

AST · строки 198–257

```
200 Объявляет — TOnlineAsyncOpRef<FBatchQueryStats> Op = GetOp<FBatchQueryStats>(MoveTemp(Params));
202 Вызывает Op->Then([this](TOnlineAsyncOp<FBatchQueryStats>& Op) { const FUniqueNetIdPtr LocalUserId = Auth->GetUniqueNetId(Op.GetParams().LocalAccountId); if (!LocalUserId) { Op.SetError(Errors::InvalidUser()); return; } TArray<FUniqueNetIdRef> NetIds; for (const FAccountId& TargetAccountId : Op.GetParams().TargetAccountIds) { const FUniqueNetIdPtr UniqueNetId = Auth->GetUniqueNetId(TargetAccountId); if (!UniqueNetId) { Op.SetError(Errors::InvalidUser()); return; } NetIds.Add(UniqueNetId.ToSharedRef()); } StatsInterface->QueryStats(LocalUserId.ToSharedRef(), NetIds, Op.GetParams().StatNames, *MakeDelegateAdapter(this, [this, WeakOp = Op.AsWeak()](const FOnlineErrorOss& OnlineError, const TArray<TSharedRef<const FOnlineStatsUserStats>>& UsersStatsResult) mutable { if (TSharedPtr<TOnlineAsyncOp<FBatchQueryStats>> PinnedOp = WeakOp.Pin()) { if (!OnlineError.WasSuccessful()) { PinnedOp->SetError(Errors::FromOssError(OnlineError)); } FBatchQueryStats::Result Result; for (const TSharedRef<const FOnlineStatsUserStats>& OnlineStatsUserStats : UsersStatsResult) { FUserStats& UserStats = Result.UsersStats.Emplace_GetRef(); UserStats.AccountId = Auth->GetAccountId(OnlineStatsUserStats->Account); for (const TPair<FString, FOnlineStatValue>& StatPair : OnlineStatsUserStats->Stats) { FStatValue StatValue; ConvertStatValueV1ToStatValueV2(StatPair.Value, StatValue); UserStats.Stats.Emplace(StatPair.Key, MoveTemp(StatValue)); } CacheUserStats(UserStats); } PinnedOp->SetResult(MoveTemp(Result)); } })); }) .Enqueue(GetSerialQueue())
256 Возвращает Op->GetHandle()
```

<a id="sym-549004"></a>

## UE::Online::FStatsOSSAdapter::BatchQueryStats::__anonfa6b3f8c0502

Plugins/Online/OnlineServicesOSSAdapter/Source/Private/Online/StatsOSSAdapter.cpp, строка 203 · function

```
UE::Online::FStatsOSSAdapter::BatchQueryStats::__anonfa6b3f8c0502(TOnlineAsyncOp<FBatchQueryStats>& Op)
```

Лямбда AST · строки 203–253

```
202 Захват лямбды — [this]
204 Объявляет — const FUniqueNetIdPtr LocalUserId = Auth->GetUniqueNetId(Op.GetParams().LocalAccountId);
205 Если (!LocalUserId)
207   Вызывает Op.SetError(Errors::InvalidUser())
208   Завершает вызов без значения
211 Объявляет — TArray<FUniqueNetIdRef> NetIds;
212 Перебор — for (const FAccountId& TargetAccountId : Op.GetParams().TargetAccountIds)
214   Объявляет — const FUniqueNetIdPtr UniqueNetId = Auth->GetUniqueNetId(TargetAccountId);
215   Если (!UniqueNetId)
217     Вызывает Op.SetError(Errors::InvalidUser())
218     Завершает вызов без значения
221   Вызывает NetIds.Add(UniqueNetId.ToSharedRef())
224 Вызывает StatsInterface->QueryStats(LocalUserId.ToSharedRef(), NetIds, Op.GetParams().StatNames, *MakeDelegateAdapter(this, [this, WeakOp = Op.AsWeak()](const FOnlineErrorOss& OnlineError, const TArray<TSharedRef<const FOnlineStatsUserStats>>& UsersStatsResult) mutable { if (TSharedPtr<TOnlineAsyncOp<FBatchQueryStats>> PinnedOp = WeakOp.Pin()) { if (!OnlineError.WasSuccessful()) { PinnedOp->SetError(Errors::FromOssError(OnlineError)); } FBatchQueryStats::Result Result; for (const TSharedRef<const FOnlineStatsUserStats>& OnlineStatsUserStats : UsersStatsResult) { FUserStats& UserStats = Result.UsersStats.Emplace_GetRef(); UserStats.AccountId = Auth->GetAccountId(OnlineStatsUserStats->Account); for (const TPair<FString, FOnlineStatValue>& StatPair : OnlineStatsUserStats->Stats) { FStatValue StatValue; ConvertStatValueV1ToStatValueV2(StatPair.Value, StatValue); UserStats.Stats.Emplace(StatPair.Key, MoveTemp(StatValue)); } CacheUserStats(UserStats); } PinnedOp->SetResult(MoveTemp(Result)); } }))
```

<a id="sym-549005"></a>

## UE::Online::FStatsOSSAdapter::BatchQueryStats::__anonfa6b3f8c0502::__anonfa6b3f8c0602

Plugins/Online/OnlineServicesOSSAdapter/Source/Private/Online/StatsOSSAdapter.cpp, строка 225 · function

```
UE::Online::FStatsOSSAdapter::BatchQueryStats::__anonfa6b3f8c0502::__anonfa6b3f8c0602(const FOnlineErrorOss& OnlineError, const TArray<TSharedRef<const FOnlineStatsUserStats>>& UsersStatsResult)
```

Лямбда AST · строки 225–252

```
224 Захват лямбды — [this, WeakOp = Op.AsWeak()]
226 Если (TSharedPtr<TOnlineAsyncOp<FBatchQueryStats>> PinnedOp = WeakOp.Pin())
228   Если (!OnlineError.WasSuccessful())
230     Вызывает PinnedOp->SetError(Errors::FromOssError(OnlineError))
233   Объявляет — FBatchQueryStats::Result Result;
235   Перебор — for (const TSharedRef<const FOnlineStatsUserStats>& OnlineStatsUserStats : UsersStatsResult)
237     Объявляет — FUserStats& UserStats = Result.UsersStats.Emplace_GetRef();
238     Записывает в UserStats.AccountId значение Auth->GetAccountId(OnlineStatsUserStats->Account)
240     Перебор — for (const TPair<FString, FOnlineStatValue>& StatPair : OnlineStatsUserStats->Stats)
242       Объявляет — FStatValue StatValue;
243       Вызывает ConvertStatValueV1ToStatValueV2(StatPair.Value, StatValue)
244       Вызывает UserStats.Stats.Emplace(StatPair.Key, MoveTemp(StatValue))
247     Вызывает CacheUserStats(UserStats)
250   Вызывает PinnedOp->SetResult(MoveTemp(Result))
```

<a id="sym-549006"></a>

## UE::Online::FStatsOSSAdapter::ResetStats

Plugins/Online/OnlineServicesOSSAdapter/Source/Private/Online/StatsOSSAdapter.cpp, строка 260 · function

```
TOnlineAsyncOpHandle<FResetStats> UE::Online::FStatsOSSAdapter::ResetStats(FResetStats::Params && Params)
```

AST · строки 260–279

```
262 Объявляет — TOnlineAsyncOpRef<FResetStats> Op = GetOp<FResetStats>(MoveTemp(Params));
264 Вызывает Op->Then([this](TOnlineAsyncOp<FResetStats>& Op) { const FUniqueNetIdPtr LocalUserId = Auth->GetUniqueNetId(Op.GetParams().LocalAccountId); if (!LocalUserId) { Op.SetError(Errors::InvalidUser()); return; } StatsInterface->ResetStats(LocalUserId.ToSharedRef()); Op.SetResult({}); }) .Enqueue(GetSerialQueue())
278 Возвращает Op->GetHandle()
```

<a id="sym-549007"></a>

## UE::Online::FStatsOSSAdapter::ResetStats::__anonfa6b3f8c0702

Plugins/Online/OnlineServicesOSSAdapter/Source/Private/Online/StatsOSSAdapter.cpp, строка 265 · function

```
UE::Online::FStatsOSSAdapter::ResetStats::__anonfa6b3f8c0702(TOnlineAsyncOp<FResetStats>& Op)
```

Лямбда AST · строки 265–275

```
264 Захват лямбды — [this]
266 Объявляет — const FUniqueNetIdPtr LocalUserId = Auth->GetUniqueNetId(Op.GetParams().LocalAccountId);
267 Если (!LocalUserId)
269   Вызывает Op.SetError(Errors::InvalidUser())
270   Завершает вызов без значения
273 Вызывает StatsInterface->ResetStats(LocalUserId.ToSharedRef())
274 Вызывает Op.SetResult({})
```

<a id="sym-549008"></a>

## UE::Online::FTitleFileOSSAdapter::PostInitialize

Plugins/Online/OnlineServicesOSSAdapter/Source/Private/Online/TitleFileOSSAdapter.cpp, строка 16 · function

```
void UE::Online::FTitleFileOSSAdapter::PostInitialize()
```

AST · строки 16–24

```
18 Вызывает Super::PostInitialize()
20 Объявляет — IOnlineSubsystem& SubsystemV1 = static_cast<FOnlineServicesOSSAdapter&>(Services).GetSubsystem();
22 Записывает в TitleFileInterface значение SubsystemV1.GetTitleFileInterface()
23 Вызывает check(TitleFileInterface)
```

<a id="sym-549009"></a>

## UE::Online::FTitleFileOSSAdapter::EnumerateFiles

Plugins/Online/OnlineServicesOSSAdapter/Source/Private/Online/TitleFileOSSAdapter.cpp, строка 26 · function

```
TOnlineAsyncOpHandle<FTitleFileEnumerateFiles> UE::Online::FTitleFileOSSAdapter::EnumerateFiles(FTitleFileEnumerateFiles::Params && InParams)
```

AST · строки 26–74

```
28 Объявляет — TOnlineAsyncOpRef<FTitleFileEnumerateFiles> Op = GetOp<FTitleFileEnumerateFiles>(MoveTemp(InParams));
30 Вызывает Op->Then([this](TOnlineAsyncOp<FTitleFileEnumerateFiles>& Op) { TPromise<void> Promise; TFuture<void> Future = Promise.GetFuture(); MakeMulticastAdapter(this, TitleFileInterface->OnEnumerateFilesCompleteDelegates, [this, WeakOp = Op.AsWeak(), Promise = MoveTemp(Promise)](bool bSuccess, const FString& ErrorStr) mutable { if (TOnlineAsyncOpPtr<FTitleFileEnumerateFiles> Op = WeakOp.Pin()) { if (!bSuccess) { Op->SetError(Errors::Unknown()); } } Promise.SetValue(); }); if (!TitleFileInterface->EnumerateFiles()) { Op.SetError(Errors::Unknown()); return MakeFulfilledPromise<void>().GetFuture(); } return Future; }) .Then([this](TOnlineAsyncOp<FTitleFileEnumerateFiles>& InAsyncOp) { TArray<FCloudFileHeader> FileList; TitleFileInterface->GetFileList(FileList); TArray<FString> NewEnumeratedFiles; NewEnumeratedFiles.Reserve(FileList.Num()); for (const FCloudFileHeader& File : FileList) { NewEnumeratedFiles.Emplace(File.FileName); } EnumeratedFiles.Emplace(MoveTemp(NewEnumeratedFiles)); InAsyncOp.SetResult({}); }) .Enqueue(GetSerialQueue())
73 Возвращает Op->GetHandle()
```

<a id="sym-549010"></a>

## UE::Online::FTitleFileOSSAdapter::EnumerateFiles::__anonc9fec05f0102

Plugins/Online/OnlineServicesOSSAdapter/Source/Private/Online/TitleFileOSSAdapter.cpp, строка 31 · function

```
UE::Online::FTitleFileOSSAdapter::EnumerateFiles::__anonc9fec05f0102(TOnlineAsyncOp<FTitleFileEnumerateFiles>& Op)
```

Лямбда AST · строки 31–55

```
30 Захват лямбды — [this]
32 Объявляет — TPromise<void> Promise;
33 Объявляет — TFuture<void> Future = Promise.GetFuture();
35 Вызывает MakeMulticastAdapter(this, TitleFileInterface->OnEnumerateFilesCompleteDelegates, [this, WeakOp = Op.AsWeak(), Promise = MoveTemp(Promise)](bool bSuccess, const FString& ErrorStr) mutable { if (TOnlineAsyncOpPtr<FTitleFileEnumerateFiles> Op = WeakOp.Pin()) { if (!bSuccess) { Op->SetError(Errors::Unknown()); } } Promise.SetValue(); })
48 Если (!TitleFileInterface->EnumerateFiles())
50   Вызывает Op.SetError(Errors::Unknown())
51   Возвращает MakeFulfilledPromise<void>().GetFuture()
54 Возвращает Future
```

<a id="sym-549011"></a>

## UE::Online::FTitleFileOSSAdapter::EnumerateFiles::__anonc9fec05f0102::__anonc9fec05f0202

Plugins/Online/OnlineServicesOSSAdapter/Source/Private/Online/TitleFileOSSAdapter.cpp, строка 37 · function

```
UE::Online::FTitleFileOSSAdapter::EnumerateFiles::__anonc9fec05f0102::__anonc9fec05f0202(bool bSuccess, const FString& ErrorStr)
```

Лямбда AST · строки 37–46

```
36 Захват лямбды — [this, WeakOp = Op.AsWeak(), Promise = MoveTemp(Promise)]
38 Если (TOnlineAsyncOpPtr<FTitleFileEnumerateFiles> Op = WeakOp.Pin())
40   Если (!bSuccess)
42     Вызывает Op->SetError(Errors::Unknown())
45 Вызывает Promise.SetValue()
```

<a id="sym-549012"></a>

## UE::Online::FTitleFileOSSAdapter::EnumerateFiles::__anonc9fec05f0302

Plugins/Online/OnlineServicesOSSAdapter/Source/Private/Online/TitleFileOSSAdapter.cpp, строка 57 · function

```
UE::Online::FTitleFileOSSAdapter::EnumerateFiles::__anonc9fec05f0302(TOnlineAsyncOp<FTitleFileEnumerateFiles>& InAsyncOp)
```

Лямбда AST · строки 57–71

```
56 Захват лямбды — [this]
58 Объявляет — TArray<FCloudFileHeader> FileList;
59 Вызывает TitleFileInterface->GetFileList(FileList)
61 Объявляет — TArray<FString> NewEnumeratedFiles;
62 Вызывает NewEnumeratedFiles.Reserve(FileList.Num())
64 Перебор — for (const FCloudFileHeader& File : FileList)
66   Вызывает NewEnumeratedFiles.Emplace(File.FileName)
69 Вызывает EnumeratedFiles.Emplace(MoveTemp(NewEnumeratedFiles))
70 Вызывает InAsyncOp.SetResult({})
```

<a id="sym-549013"></a>

## UE::Online::FTitleFileOSSAdapter::GetEnumeratedFiles

Plugins/Online/OnlineServicesOSSAdapter/Source/Private/Online/TitleFileOSSAdapter.cpp, строка 76 · function

```
TOnlineResult<FTitleFileGetEnumeratedFiles> UE::Online::FTitleFileOSSAdapter::GetEnumeratedFiles(FTitleFileGetEnumeratedFiles::Params && Params)
```

AST · строки 76–85

```
78 Если (!EnumeratedFiles.IsSet())
81   Возвращает TOnlineResult<FTitleFileGetEnumeratedFiles>(Errors::InvalidState())
84 Возвращает TOnlineResult<FTitleFileGetEnumeratedFiles>({ *EnumeratedFiles })
```

<a id="sym-549014"></a>

## UE::Online::FTitleFileOSSAdapter::ReadFile

Plugins/Online/OnlineServicesOSSAdapter/Source/Private/Online/TitleFileOSSAdapter.cpp, строка 87 · function

```
TOnlineAsyncOpHandle<FTitleFileReadFile> UE::Online::FTitleFileOSSAdapter::ReadFile(FTitleFileReadFile::Params && InParams)
```

AST · строки 87–154

```
89 Объявляет — static const TCHAR* FileContentsKey = TEXT("FileContents");
91 Объявляет — TOnlineAsyncOpRef<FTitleFileReadFile> Op = GetOp<FTitleFileReadFile>(MoveTemp(InParams));
92 Объявляет — const FTitleFileReadFile::Params& Params = Op->GetParams();
94 Если (Params.Filename.IsEmpty())
96   Вызывает Op->SetError(Errors::InvalidParams())
97   Возвращает Op->GetHandle()
100 Вызывает Op->Then([this](TOnlineAsyncOp<FTitleFileReadFile>& Op) { const FTitleFileReadFile::Params& Params = Op.GetParams(); // First just try and read the file contents, if this succeeds we can return immediately. TArray<uint8> FileContents; if (TitleFileInterface->GetFileContents(Params.Filename, FileContents)) { FTitleFileContentsRef FileContentsRef = MakeShared<FTitleFileContents>(MoveTemp(FileContents)); Op.SetResult({FileContentsRef}); return MakeFulfilledPromise<void>().GetFuture(); } TPromise<void> Promise; TFuture<void> Future = Promise.GetFuture(); MakeMulticastAdapter(this, TitleFileInterface->OnEnumerateFilesCompleteDelegates, [this, WeakOp = Op.AsWeak(), Promise = MoveTemp(Promise)](bool bSuccess, const FString& ErrorStr) mutable { if (TOnlineAsyncOpPtr<FTitleFileReadFile> Op = WeakOp.Pin()) { if (!bSuccess) { Op->SetError(Errors::Unknown()); } } Promise.SetValue(); }); if (!TitleFileInterface->ReadFile(Params.Filename)) { Op.SetError(Errors::Unknown()); return MakeFulfilledPromise<void>().GetFuture(); } return Future; }) .Then([this](TOnlineAsyncOp<FTitleFileReadFile>& Op) { const FTitleFileReadFile::Params& Params = Op.GetParams(); TArray<uint8> FileContents; if (TitleFileInterface->GetFileContents(Params.Filename, FileContents)) { FTitleFileContentsRef FileContentsRef = MakeShared<FTitleFileContents>(MoveTemp(FileContents)); Op.SetResult({ FileContentsRef }); } else { Op.SetError(Errors::Unknown()); } }) .Enqueue(GetSerialQueue())
153 Возвращает Op->GetHandle()
```

<a id="sym-549015"></a>

## UE::Online::FTitleFileOSSAdapter::ReadFile::__anonc9fec05f0402

Plugins/Online/OnlineServicesOSSAdapter/Source/Private/Online/TitleFileOSSAdapter.cpp, строка 101 · function

```
UE::Online::FTitleFileOSSAdapter::ReadFile::__anonc9fec05f0402(TOnlineAsyncOp<FTitleFileReadFile>& Op)
```

Лямбда AST · строки 101–136

```
100 Захват лямбды — [this]
102 Объявляет — const FTitleFileReadFile::Params& Params = Op.GetParams();
105 Объявляет — TArray<uint8> FileContents;
106 Если (TitleFileInterface->GetFileContents(Params.Filename, FileContents))
108   Объявляет — FTitleFileContentsRef FileContentsRef = MakeShared<FTitleFileContents>(MoveTemp(FileContents));
109   Вызывает Op.SetResult({FileContentsRef})
110   Возвращает MakeFulfilledPromise<void>().GetFuture()
113 Объявляет — TPromise<void> Promise;
114 Объявляет — TFuture<void> Future = Promise.GetFuture();
116 Вызывает MakeMulticastAdapter(this, TitleFileInterface->OnEnumerateFilesCompleteDelegates, [this, WeakOp = Op.AsWeak(), Promise = MoveTemp(Promise)](bool bSuccess, const FString& ErrorStr) mutable { if (TOnlineAsyncOpPtr<FTitleFileReadFile> Op = WeakOp.Pin()) { if (!bSuccess) { Op->SetError(Errors::Unknown()); } } Promise.SetValue(); })
129 Если (!TitleFileInterface->ReadFile(Params.Filename))
131   Вызывает Op.SetError(Errors::Unknown())
132   Возвращает MakeFulfilledPromise<void>().GetFuture()
135 Возвращает Future
```

<a id="sym-549016"></a>

## UE::Online::FTitleFileOSSAdapter::ReadFile::__anonc9fec05f0402::__anonc9fec05f0502

Plugins/Online/OnlineServicesOSSAdapter/Source/Private/Online/TitleFileOSSAdapter.cpp, строка 118 · function

```
UE::Online::FTitleFileOSSAdapter::ReadFile::__anonc9fec05f0402::__anonc9fec05f0502(bool bSuccess, const FString& ErrorStr)
```

Лямбда AST · строки 118–127

```
117 Захват лямбды — [this, WeakOp = Op.AsWeak(), Promise = MoveTemp(Promise)]
119 Если (TOnlineAsyncOpPtr<FTitleFileReadFile> Op = WeakOp.Pin())
121   Если (!bSuccess)
123     Вызывает Op->SetError(Errors::Unknown())
126 Вызывает Promise.SetValue()
```

<a id="sym-549017"></a>

## UE::Online::FTitleFileOSSAdapter::ReadFile::__anonc9fec05f0602

Plugins/Online/OnlineServicesOSSAdapter/Source/Private/Online/TitleFileOSSAdapter.cpp, строка 138 · function

```
UE::Online::FTitleFileOSSAdapter::ReadFile::__anonc9fec05f0602(TOnlineAsyncOp<FTitleFileReadFile>& Op)
```

Лямбда AST · строки 138–151

```
137 Захват лямбды — [this]
139 Объявляет — const FTitleFileReadFile::Params& Params = Op.GetParams();
141 Объявляет — TArray<uint8> FileContents;
142 Если (TitleFileInterface->GetFileContents(Params.Filename, FileContents))
144   Объявляет — FTitleFileContentsRef FileContentsRef = MakeShared<FTitleFileContents>(MoveTemp(FileContents));
145   Вызывает Op.SetResult({ FileContentsRef })
147 Иначе
149   Вызывает Op.SetError(Errors::Unknown())
```

<a id="sym-549018"></a>

## UE::Online::FUserFileOSSAdapter::PostInitialize

Plugins/Online/OnlineServicesOSSAdapter/Source/Private/Online/UserFileOSSAdapter.cpp, строка 16 · function

```
void UE::Online::FUserFileOSSAdapter::PostInitialize()
```

AST · строки 16–24

```
18 Вызывает Super::PostInitialize()
20 Объявляет — IOnlineSubsystem& SubsystemV1 = static_cast<FOnlineServicesOSSAdapter&>(Services).GetSubsystem();
22 Записывает в UserCloudInterface значение SubsystemV1.GetUserCloudInterface()
23 Вызывает check(UserCloudInterface)
```

<a id="sym-549019"></a>

## UE::Online::FUserFileOSSAdapter::UpdateConfig

Plugins/Online/OnlineServicesOSSAdapter/Source/Private/Online/UserFileOSSAdapter.cpp, строка 26 · function

```
void UE::Online::FUserFileOSSAdapter::UpdateConfig()
```

AST · строки 26–30

```
28 Вызывает Super::UpdateConfig()
29 Вызывает LoadConfig(Config)
```

<a id="sym-549020"></a>

## UE::Online::FUserFileOSSAdapter::EnumerateFiles

Plugins/Online/OnlineServicesOSSAdapter/Source/Private/Online/UserFileOSSAdapter.cpp, строка 32 · function

```
TOnlineAsyncOpHandle<FUserFileEnumerateFiles> UE::Online::FUserFileOSSAdapter::EnumerateFiles(FUserFileEnumerateFiles::Params && InParams)
```

AST · строки 32–95

```
34 Объявляет — TOnlineAsyncOpRef<FUserFileEnumerateFiles> Op = GetOp<FUserFileEnumerateFiles>(MoveTemp(InParams));
36 Вызывает Op->Then([this](TOnlineAsyncOp<FUserFileEnumerateFiles>& Op) { const FUniqueNetIdPtr LocalUserId = Services.Get<FAuthOSSAdapter>()->GetUniqueNetId(Op.GetParams().LocalAccountId); if (!LocalUserId) { Op.SetError(Errors::InvalidUser()); return MakeFulfilledPromise<void>().GetFuture(); } TPromise<void> Promise; TFuture<void> Future = Promise.GetFuture(); MakeMulticastAdapter(this, UserCloudInterface->OnEnumerateUserFilesCompleteDelegates, [WeakOp = Op.AsWeak(), Promise = MoveTemp(Promise), LocalUserId](bool bSuccess, const FUniqueNetId& UserId) mutable { const bool bThisUser = *LocalUserId == UserId; if(bThisUser) { if (TOnlineAsyncOpPtr<FUserFileEnumerateFiles> Op = WeakOp.Pin()) { if (!bSuccess) { Op->SetError(Errors::Unknown()); } } Promise.SetValue(); } return bThisUser; }); UserCloudInterface->EnumerateUserFiles(*LocalUserId); return Future; }) .Then([this](TOnlineAsyncOp<FUserFileEnumerateFiles>& Op) { const FUniqueNetIdPtr LocalUserId = Services.Get<FAuthOSSAdapter>()->GetUniqueNetId(Op.GetParams().LocalAccountId); if (!LocalUserId) { Op.SetError(Errors::InvalidUser()); return; } TArray<FCloudFileHeader> FileList; UserCloudInterface->GetUserFileList(*LocalUserId, FileList); TArray<FString> NewEnumeratedFiles; NewEnumeratedFiles.Reserve(FileList.Num()); for (const FCloudFileHeader& File : FileList) { NewEnumeratedFiles.Emplace(File.FileName); } EnumeratedFiles.Emplace(Op.GetParams().LocalAccountId, MoveTemp(NewEnumeratedFiles)); Op.SetResult({}); }) .Enqueue(GetSerialQueue())
94 Возвращает Op->GetHandle()
```

<a id="sym-549021"></a>

## UE::Online::FUserFileOSSAdapter::EnumerateFiles::__anon9de3cfdc0102

Plugins/Online/OnlineServicesOSSAdapter/Source/Private/Online/UserFileOSSAdapter.cpp, строка 37 · function

```
UE::Online::FUserFileOSSAdapter::EnumerateFiles::__anon9de3cfdc0102(TOnlineAsyncOp<FUserFileEnumerateFiles>& Op)
```

Лямбда AST · строки 37–69

```
36 Захват лямбды — [this]
38 Объявляет — const FUniqueNetIdPtr LocalUserId = Services.Get<FAuthOSSAdapter>()->GetUniqueNetId(Op.GetParams().LocalAccountId);
39 Если (!LocalUserId)
41   Вызывает Op.SetError(Errors::InvalidUser())
42   Возвращает MakeFulfilledPromise<void>().GetFuture()
45 Объявляет — TPromise<void> Promise;
46 Объявляет — TFuture<void> Future = Promise.GetFuture();
48 Вызывает MakeMulticastAdapter(this, UserCloudInterface->OnEnumerateUserFilesCompleteDelegates, [WeakOp = Op.AsWeak(), Promise = MoveTemp(Promise), LocalUserId](bool bSuccess, const FUniqueNetId& UserId) mutable { const bool bThisUser = *LocalUserId == UserId; if(bThisUser) { if (TOnlineAsyncOpPtr<FUserFileEnumerateFiles> Op = WeakOp.Pin()) { if (!bSuccess) { Op->SetError(Errors::Unknown()); } } Promise.SetValue(); } return bThisUser; })
66 Вызывает UserCloudInterface->EnumerateUserFiles(*LocalUserId)
68 Возвращает Future
```

<a id="sym-549022"></a>

## UE::Online::FUserFileOSSAdapter::EnumerateFiles::__anon9de3cfdc0102::__anon9de3cfdc0202

Plugins/Online/OnlineServicesOSSAdapter/Source/Private/Online/UserFileOSSAdapter.cpp, строка 50 · function

```
UE::Online::FUserFileOSSAdapter::EnumerateFiles::__anon9de3cfdc0102::__anon9de3cfdc0202(bool bSuccess, const FUniqueNetId& UserId)
```

Лямбда AST · строки 50–64

```
49 Захват лямбды — [WeakOp = Op.AsWeak(), Promise = MoveTemp(Promise), LocalUserId]
51 Объявляет — const bool bThisUser = *LocalUserId == UserId;
52 Если (bThisUser)
54   Если (TOnlineAsyncOpPtr<FUserFileEnumerateFiles> Op = WeakOp.Pin())
56     Если (!bSuccess)
58       Вызывает Op->SetError(Errors::Unknown())
61   Вызывает Promise.SetValue()
63 Возвращает bThisUser
```

<a id="sym-549023"></a>

## UE::Online::FUserFileOSSAdapter::EnumerateFiles::__anon9de3cfdc0302

Plugins/Online/OnlineServicesOSSAdapter/Source/Private/Online/UserFileOSSAdapter.cpp, строка 71 · function

```
UE::Online::FUserFileOSSAdapter::EnumerateFiles::__anon9de3cfdc0302(TOnlineAsyncOp<FUserFileEnumerateFiles>& Op)
```

Лямбда AST · строки 71–92

```
70 Захват лямбды — [this]
72 Объявляет — const FUniqueNetIdPtr LocalUserId = Services.Get<FAuthOSSAdapter>()->GetUniqueNetId(Op.GetParams().LocalAccountId);
73 Если (!LocalUserId)
75   Вызывает Op.SetError(Errors::InvalidUser())
76   Завершает вызов без значения
79 Объявляет — TArray<FCloudFileHeader> FileList;
80 Вызывает UserCloudInterface->GetUserFileList(*LocalUserId, FileList)
82 Объявляет — TArray<FString> NewEnumeratedFiles;
83 Вызывает NewEnumeratedFiles.Reserve(FileList.Num())
85 Перебор — for (const FCloudFileHeader& File : FileList)
87   Вызывает NewEnumeratedFiles.Emplace(File.FileName)
90 Вызывает EnumeratedFiles.Emplace(Op.GetParams().LocalAccountId, MoveTemp(NewEnumeratedFiles))
91 Вызывает Op.SetResult({})
```

<a id="sym-549024"></a>

## UE::Online::FUserFileOSSAdapter::GetEnumeratedFiles

Plugins/Online/OnlineServicesOSSAdapter/Source/Private/Online/UserFileOSSAdapter.cpp, строка 97 · function

```
TOnlineResult<FUserFileGetEnumeratedFiles> UE::Online::FUserFileOSSAdapter::GetEnumeratedFiles(FUserFileGetEnumeratedFiles::Params && Params)
```

AST · строки 97–113

```
99 Объявляет — const FUniqueNetIdPtr LocalUserId = Services.Get<FAuthOSSAdapter>()->GetUniqueNetId(Params.LocalAccountId);
100 Если (!LocalUserId)
102   Возвращает TOnlineResult<FUserFileGetEnumeratedFiles>(Errors::InvalidUser())
105 Объявляет — const TArray<FString>* UserFiles = EnumeratedFiles.Find(Params.LocalAccountId);
106 Если (!UserFiles)
109   Возвращает TOnlineResult<FUserFileGetEnumeratedFiles>(Errors::InvalidState())
112 Возвращает TOnlineResult<FUserFileGetEnumeratedFiles>({ *UserFiles })
```

<a id="sym-549025"></a>

## UE::Online::FUserFileOSSAdapter::ReadFile

Plugins/Online/OnlineServicesOSSAdapter/Source/Private/Online/UserFileOSSAdapter.cpp, строка 115 · function

```
TOnlineAsyncOpHandle<FUserFileReadFile> UE::Online::FUserFileOSSAdapter::ReadFile(FUserFileReadFile::Params && InParams)
```

AST · строки 115–203

```
117 Объявляет — static const TCHAR* FileContentsKey = TEXT("FileContents");
119 Объявляет — TOnlineAsyncOpRef<FUserFileReadFile> Op = GetOp<FUserFileReadFile>(MoveTemp(InParams));
120 Объявляет — const FUserFileReadFile::Params& Params = Op->GetParams();
122 Если (Params.Filename.IsEmpty())
124   Вызывает Op->SetError(Errors::InvalidParams())
125   Возвращает Op->GetHandle()
128 Вызывает Op->Then([this](TOnlineAsyncOp<FUserFileReadFile>& Op) { const FUserFileReadFile::Params& Params = Op.GetParams(); const FUniqueNetIdPtr LocalUserId = Services.Get<FAuthOSSAdapter>()->GetUniqueNetId(Params.LocalAccountId); if (!LocalUserId) { Op.SetError(Errors::InvalidUser()); return MakeFulfilledPromise<void>().GetFuture(); } // First just try and read the file contents, if this succeeds we can return immediately. TArray<uint8> FileContents; if (UserCloudInterface->GetFileContents(*LocalUserId, Params.Filename, FileContents)) { FUserFileContentsRef FileContentsRef = MakeShared<FUserFileContents>(MoveTemp(FileContents)); Op.SetResult({FileContentsRef}); return MakeFulfilledPromise<void>().GetFuture(); } TPromise<void> Promise; TFuture<void> Future = Promise.GetFuture(); MakeMulticastAdapter(this, UserCloudInterface->OnReadUserFileCompleteDelegates, [WeakOp = Op.AsWeak(), Promise = MoveTemp(Promise), LocalUserId, Filename = Params.Filename](bool bSuccess, const FUniqueNetId& UserId, const FString& InFilename) mutable { const bool bThisUser = *LocalUserId == UserId; const bool bThisFile = Filename == InFilename; const bool bThis = bThisUser && bThisFile; if (bThis) { if (TOnlineAsyncOpPtr<FUserFileReadFile> Op = WeakOp.Pin()) { if (!bSuccess) { Op->SetError(Errors::Unknown()); } } Promise.SetValue(); } return bThis; }); if (!UserCloudInterface->ReadUserFile(*LocalUserId, Params.Filename)) { Op.SetError(Errors::Unknown()); return MakeFulfilledPromise<void>().GetFuture(); } return Future; }) .Then([this](TOnlineAsyncOp<FUserFileReadFile>& Op) { const FUserFileReadFile::Params& Params = Op.GetParams(); const FUniqueNetIdPtr LocalUserId = Services.Get<FAuthOSSAdapter>()->GetUniqueNetId(Params.LocalAccountId); if (!LocalUserId) { Op.SetError(Errors::InvalidUser()); return; } TArray<uint8> FileContents; if (UserCloudInterface->GetFileContents(*LocalUserId, Params.Filename, FileContents)) { FUserFileContentsRef FileContentsRef = MakeShared<FUserFileContents>(MoveTemp(FileContents)); Op.SetResult({ FileContentsRef }); } else { Op.SetError(Errors::Unknown()); } }) .Enqueue(GetSerialQueue())
202 Возвращает Op->GetHandle()
```

<a id="sym-549026"></a>

## UE::Online::FUserFileOSSAdapter::ReadFile::__anon9de3cfdc0402

Plugins/Online/OnlineServicesOSSAdapter/Source/Private/Online/UserFileOSSAdapter.cpp, строка 129 · function

```
UE::Online::FUserFileOSSAdapter::ReadFile::__anon9de3cfdc0402(TOnlineAsyncOp<FUserFileReadFile>& Op)
```

Лямбда AST · строки 129–178

```
128 Захват лямбды — [this]
130 Объявляет — const FUserFileReadFile::Params& Params = Op.GetParams();
132 Объявляет — const FUniqueNetIdPtr LocalUserId = Services.Get<FAuthOSSAdapter>()->GetUniqueNetId(Params.LocalAccountId);
133 Если (!LocalUserId)
135   Вызывает Op.SetError(Errors::InvalidUser())
136   Возвращает MakeFulfilledPromise<void>().GetFuture()
140 Объявляет — TArray<uint8> FileContents;
141 Если (UserCloudInterface->GetFileContents(*LocalUserId, Params.Filename, FileContents))
143   Объявляет — FUserFileContentsRef FileContentsRef = MakeShared<FUserFileContents>(MoveTemp(FileContents));
144   Вызывает Op.SetResult({FileContentsRef})
145   Возвращает MakeFulfilledPromise<void>().GetFuture()
148 Объявляет — TPromise<void> Promise;
149 Объявляет — TFuture<void> Future = Promise.GetFuture();
151 Вызывает MakeMulticastAdapter(this, UserCloudInterface->OnReadUserFileCompleteDelegates, [WeakOp = Op.AsWeak(), Promise = MoveTemp(Promise), LocalUserId, Filename = Params.Filename](bool bSuccess, const FUniqueNetId& UserId, const FString& InFilename) mutable { const bool bThisUser = *LocalUserId == UserId; const bool bThisFile = Filename == InFilename; const bool bThis = bThisUser && bThisFile; if (bThis) { if (TOnlineAsyncOpPtr<FUserFileReadFile> Op = WeakOp.Pin()) { if (!bSuccess) { Op->SetError(Errors::Unknown()); } } Promise.SetValue(); } return bThis; })
171 Если (!UserCloudInterface->ReadUserFile(*LocalUserId, Params.Filename))
173   Вызывает Op.SetError(Errors::Unknown())
174   Возвращает MakeFulfilledPromise<void>().GetFuture()
177 Возвращает Future
```

<a id="sym-549027"></a>

## UE::Online::FUserFileOSSAdapter::ReadFile::__anon9de3cfdc0402::__anon9de3cfdc0502

Plugins/Online/OnlineServicesOSSAdapter/Source/Private/Online/UserFileOSSAdapter.cpp, строка 153 · function

```
UE::Online::FUserFileOSSAdapter::ReadFile::__anon9de3cfdc0402::__anon9de3cfdc0502(bool bSuccess, const FUniqueNetId& UserId, const FString& InFilename)
```

Лямбда AST · строки 153–169

```
152 Захват лямбды — [WeakOp = Op.AsWeak(), Promise = MoveTemp(Promise), LocalUserId, Filename = Params.Filename]
154 Объявляет — const bool bThisUser = *LocalUserId == UserId;
155 Объявляет — const bool bThisFile = Filename == InFilename;
156 Объявляет — const bool bThis = bThisUser && bThisFile;
157 Если (bThis)
159   Если (TOnlineAsyncOpPtr<FUserFileReadFile> Op = WeakOp.Pin())
161     Если (!bSuccess)
163       Вызывает Op->SetError(Errors::Unknown())
166   Вызывает Promise.SetValue()
168 Возвращает bThis
```

<a id="sym-549028"></a>

## UE::Online::FUserFileOSSAdapter::ReadFile::__anon9de3cfdc0602

Plugins/Online/OnlineServicesOSSAdapter/Source/Private/Online/UserFileOSSAdapter.cpp, строка 180 · function

```
UE::Online::FUserFileOSSAdapter::ReadFile::__anon9de3cfdc0602(TOnlineAsyncOp<FUserFileReadFile>& Op)
```

Лямбда AST · строки 180–200

```
179 Захват лямбды — [this]
181 Объявляет — const FUserFileReadFile::Params& Params = Op.GetParams();
183 Объявляет — const FUniqueNetIdPtr LocalUserId = Services.Get<FAuthOSSAdapter>()->GetUniqueNetId(Params.LocalAccountId);
184 Если (!LocalUserId)
186   Вызывает Op.SetError(Errors::InvalidUser())
187   Завершает вызов без значения
190 Объявляет — TArray<uint8> FileContents;
191 Если (UserCloudInterface->GetFileContents(*LocalUserId, Params.Filename, FileContents))
193   Объявляет — FUserFileContentsRef FileContentsRef = MakeShared<FUserFileContents>(MoveTemp(FileContents));
194   Вызывает Op.SetResult({ FileContentsRef })
196 Иначе
198   Вызывает Op.SetError(Errors::Unknown())
```

<a id="sym-549029"></a>

## UE::Online::FUserFileOSSAdapter::WriteFile

Plugins/Online/OnlineServicesOSSAdapter/Source/Private/Online/UserFileOSSAdapter.cpp, строка 205 · function

```
TOnlineAsyncOpHandle<FUserFileWriteFile> UE::Online::FUserFileOSSAdapter::WriteFile(FUserFileWriteFile::Params && InParams)
```

AST · строки 205–267

```
207 Объявляет — TOnlineAsyncOpRef<FUserFileWriteFile> Op = GetOp<FUserFileWriteFile>(MoveTemp(InParams));
208 Объявляет — const FUserFileWriteFile::Params& Params = Op->GetParams();
210 Если (Params.Filename.IsEmpty())
212   Вызывает Op->SetError(Errors::InvalidParams())
213   Возвращает Op->GetHandle()
216 Вызывает Op->Then([this](TOnlineAsyncOp<FUserFileWriteFile>& Op) { const FUserFileWriteFile::Params& Params = Op.GetParams(); const FUniqueNetIdPtr LocalUserId = Services.Get<FAuthOSSAdapter>()->GetUniqueNetId(Params.LocalAccountId); if (!LocalUserId) { Op.SetError(Errors::InvalidUser()); return MakeFulfilledPromise<void>().GetFuture(); } TPromise<void> Promise; TFuture<void> Future = Promise.GetFuture(); MakeMulticastAdapter(this, UserCloudInterface->OnWriteUserFileCompleteDelegates, [WeakOp = Op.AsWeak(), Promise = MoveTemp(Promise), LocalUserId, Filename = Params.Filename](bool bSuccess, const FUniqueNetId& UserId, const FString& InFilename) mutable { const bool bThisUser = *LocalUserId == UserId; const bool bThisFile = Filename == InFilename; const bool bThis = bThisUser && bThisFile; if (bThis) { if (TOnlineAsyncOpPtr<FUserFileWriteFile> Op = WeakOp.Pin()) { if (bSuccess) { Op->SetResult({}); } else { Op->SetError(Errors::Unknown()); } } Promise.SetValue(); } return bThis; }); // WriteUserFile takes a non-const ref, not sure why. FUserFileContents& FileContents = const_cast<FUserFileContents&>(Params.FileContents); if (!UserCloudInterface->WriteUserFile(*LocalUserId, Params.Filename, FileContents, Config.bCompressBeforeUpload)) { Op.SetError(Errors::Unknown()); return MakeFulfilledPromise<void>().GetFuture(); } return Future; }) .Enqueue(GetSerialQueue())
266 Возвращает Op->GetHandle()
```

<a id="sym-549030"></a>

## UE::Online::FUserFileOSSAdapter::WriteFile::__anon9de3cfdc0702

Plugins/Online/OnlineServicesOSSAdapter/Source/Private/Online/UserFileOSSAdapter.cpp, строка 217 · function

```
UE::Online::FUserFileOSSAdapter::WriteFile::__anon9de3cfdc0702(TOnlineAsyncOp<FUserFileWriteFile>& Op)
```

Лямбда AST · строки 217–264

```
216 Захват лямбды — [this]
218 Объявляет — const FUserFileWriteFile::Params& Params = Op.GetParams();
220 Объявляет — const FUniqueNetIdPtr LocalUserId = Services.Get<FAuthOSSAdapter>()->GetUniqueNetId(Params.LocalAccountId);
221 Если (!LocalUserId)
223   Вызывает Op.SetError(Errors::InvalidUser())
224   Возвращает MakeFulfilledPromise<void>().GetFuture()
227 Объявляет — TPromise<void> Promise;
228 Объявляет — TFuture<void> Future = Promise.GetFuture();
230 Вызывает MakeMulticastAdapter(this, UserCloudInterface->OnWriteUserFileCompleteDelegates, [WeakOp = Op.AsWeak(), Promise = MoveTemp(Promise), LocalUserId, Filename = Params.Filename](bool bSuccess, const FUniqueNetId& UserId, const FString& InFilename) mutable { const bool bThisUser = *LocalUserId == UserId; const bool bThisFile = Filename == InFilename; const bool bThis = bThisUser && bThisFile; if (bThis) { if (TOnlineAsyncOpPtr<FUserFileWriteFile> Op = WeakOp.Pin()) { if (bSuccess) { Op->SetResult({}); } else { Op->SetError(Errors::Unknown()); } } Promise.SetValue(); } return bThis; })
255 Объявляет — FUserFileContents& FileContents = const_cast<FUserFileContents&>(Params.FileContents);
257 Если (!UserCloudInterface->WriteUserFile(*LocalUserId, Params.Filename, FileContents, Config.bCompressBeforeUpload))
259   Вызывает Op.SetError(Errors::Unknown())
260   Возвращает MakeFulfilledPromise<void>().GetFuture()
263 Возвращает Future
```

<a id="sym-549031"></a>

## UE::Online::FUserFileOSSAdapter::WriteFile::__anon9de3cfdc0702::__anon9de3cfdc0802

Plugins/Online/OnlineServicesOSSAdapter/Source/Private/Online/UserFileOSSAdapter.cpp, строка 232 · function

```
UE::Online::FUserFileOSSAdapter::WriteFile::__anon9de3cfdc0702::__anon9de3cfdc0802(bool bSuccess, const FUniqueNetId& UserId, const FString& InFilename)
```

Лямбда AST · строки 232–252

```
231 Захват лямбды — [WeakOp = Op.AsWeak(), Promise = MoveTemp(Promise), LocalUserId, Filename = Params.Filename]
233 Объявляет — const bool bThisUser = *LocalUserId == UserId;
234 Объявляет — const bool bThisFile = Filename == InFilename;
235 Объявляет — const bool bThis = bThisUser && bThisFile;
236 Если (bThis)
238   Если (TOnlineAsyncOpPtr<FUserFileWriteFile> Op = WeakOp.Pin())
240     Если (bSuccess)
242       Вызывает Op->SetResult({})
244     Иначе
246       Вызывает Op->SetError(Errors::Unknown())
249   Вызывает Promise.SetValue()
251 Возвращает bThis
```

<a id="sym-549032"></a>

## UE::Online::FUserFileOSSAdapter::DeleteFile

Plugins/Online/OnlineServicesOSSAdapter/Source/Private/Online/UserFileOSSAdapter.cpp, строка 269 · function

```
TOnlineAsyncOpHandle<FUserFileDeleteFile> UE::Online::FUserFileOSSAdapter::DeleteFile(FUserFileDeleteFile::Params && InParams)
```

AST · строки 269–330

```
271 Объявляет — TOnlineAsyncOpRef<FUserFileDeleteFile> Op = GetOp<FUserFileDeleteFile>(MoveTemp(InParams));
272 Объявляет — const FUserFileDeleteFile::Params& Params = Op->GetParams();
274 Если (Params.Filename.IsEmpty())
276   Вызывает Op->SetError(Errors::InvalidParams())
277   Возвращает Op->GetHandle()
280 Вызывает Op->Then([this](TOnlineAsyncOp<FUserFileDeleteFile>& Op) { const FUserFileDeleteFile::Params& Params = Op.GetParams(); const FUniqueNetIdPtr LocalUserId = Services.Get<FAuthOSSAdapter>()->GetUniqueNetId(Params.LocalAccountId); if (!LocalUserId) { Op.SetError(Errors::InvalidUser()); return MakeFulfilledPromise<void>().GetFuture(); } TPromise<void> Promise; TFuture<void> Future = Promise.GetFuture(); MakeMulticastAdapter(this, UserCloudInterface->OnDeleteUserFileCompleteDelegates, [WeakOp = Op.AsWeak(), Promise = MoveTemp(Promise), LocalUserId, Filename = Params.Filename](bool bSuccess, const FUniqueNetId& UserId, const FString& InFilename) mutable { const bool bThisUser = *LocalUserId == UserId; const bool bThisFile = Filename == InFilename; const bool bThis = bThisUser && bThisFile; if (bThis) { if (TOnlineAsyncOpPtr<FUserFileDeleteFile> Op = WeakOp.Pin()) { if (bSuccess) { Op->SetResult({}); } else { Op->SetError(Errors::Unknown()); } } Promise.SetValue(); } return bThis; }); const bool bShouldCloudDelete = true; const bool bShouldLocallyDelete = true; if (!UserCloudInterface->DeleteUserFile(*LocalUserId, Params.Filename, bShouldCloudDelete, bShouldLocallyDelete)) { Op.SetError(Errors::Unknown()); return MakeFulfilledPromise<void>().GetFuture(); } return Future; }) .Enqueue(GetSerialQueue())
329 Возвращает Op->GetHandle()
```

<a id="sym-549033"></a>

## UE::Online::FUserFileOSSAdapter::DeleteFile::__anon9de3cfdc0902

Plugins/Online/OnlineServicesOSSAdapter/Source/Private/Online/UserFileOSSAdapter.cpp, строка 281 · function

```
UE::Online::FUserFileOSSAdapter::DeleteFile::__anon9de3cfdc0902(TOnlineAsyncOp<FUserFileDeleteFile>& Op)
```

Лямбда AST · строки 281–327

```
280 Захват лямбды — [this]
282 Объявляет — const FUserFileDeleteFile::Params& Params = Op.GetParams();
284 Объявляет — const FUniqueNetIdPtr LocalUserId = Services.Get<FAuthOSSAdapter>()->GetUniqueNetId(Params.LocalAccountId);
285 Если (!LocalUserId)
287   Вызывает Op.SetError(Errors::InvalidUser())
288   Возвращает MakeFulfilledPromise<void>().GetFuture()
291 Объявляет — TPromise<void> Promise;
292 Объявляет — TFuture<void> Future = Promise.GetFuture();
294 Вызывает MakeMulticastAdapter(this, UserCloudInterface->OnDeleteUserFileCompleteDelegates, [WeakOp = Op.AsWeak(), Promise = MoveTemp(Promise), LocalUserId, Filename = Params.Filename](bool bSuccess, const FUniqueNetId& UserId, const FString& InFilename) mutable { const bool bThisUser = *LocalUserId == UserId; const bool bThisFile = Filename == InFilename; const bool bThis = bThisUser && bThisFile; if (bThis) { if (TOnlineAsyncOpPtr<FUserFileDeleteFile> Op = WeakOp.Pin()) { if (bSuccess) { Op->SetResult({}); } else { Op->SetError(Errors::Unknown()); } } Promise.SetValue(); } return bThis; })
318 Объявляет — const bool bShouldCloudDelete = true;
319 Объявляет — const bool bShouldLocallyDelete = true;
320 Если (!UserCloudInterface->DeleteUserFile(*LocalUserId, Params.Filename, bShouldCloudDelete, bShouldLocallyDelete))
322   Вызывает Op.SetError(Errors::Unknown())
323   Возвращает MakeFulfilledPromise<void>().GetFuture()
326 Возвращает Future
```

<a id="sym-549034"></a>

## UE::Online::FUserFileOSSAdapter::DeleteFile::__anon9de3cfdc0902::__anon9de3cfdc0a02

Plugins/Online/OnlineServicesOSSAdapter/Source/Private/Online/UserFileOSSAdapter.cpp, строка 296 · function

```
UE::Online::FUserFileOSSAdapter::DeleteFile::__anon9de3cfdc0902::__anon9de3cfdc0a02(bool bSuccess, const FUniqueNetId& UserId, const FString& InFilename)
```

Лямбда AST · строки 296–316

```
295 Захват лямбды — [WeakOp = Op.AsWeak(), Promise = MoveTemp(Promise), LocalUserId, Filename = Params.Filename]
297 Объявляет — const bool bThisUser = *LocalUserId == UserId;
298 Объявляет — const bool bThisFile = Filename == InFilename;
299 Объявляет — const bool bThis = bThisUser && bThisFile;
300 Если (bThis)
302   Если (TOnlineAsyncOpPtr<FUserFileDeleteFile> Op = WeakOp.Pin())
304     Если (bSuccess)
306       Вызывает Op->SetResult({})
308     Иначе
310       Вызывает Op->SetError(Errors::Unknown())
313   Вызывает Promise.SetValue()
315 Возвращает bThis
```

<a id="sym-549035"></a>

## UE::Online::FUserInfoOSSAdapter::Initialize

Plugins/Online/OnlineServicesOSSAdapter/Source/Private/Online/UserInfoOSSAdapter.cpp, строка 16 · function

```
void UE::Online::FUserInfoOSSAdapter::Initialize()
```

AST · строки 16–24

```
18 Вызывает Super::Initialize()
20 Объявляет — IOnlineSubsystem& Subsystem = static_cast<FOnlineServicesOSSAdapter&>(Services).GetSubsystem();
22 Записывает в UserInterface значение Subsystem.GetUserInterface()
23 Вызывает check(UserInterface)
```

<a id="sym-549036"></a>

## UE::Online::FUserInfoOSSAdapter::QueryUserInfo

Plugins/Online/OnlineServicesOSSAdapter/Source/Private/Online/UserInfoOSSAdapter.cpp, строка 26 · function

```
TOnlineAsyncOpHandle<FQueryUserInfo> UE::Online::FUserInfoOSSAdapter::QueryUserInfo(FQueryUserInfo::Params && InParams)
```

AST · строки 26–94

```
28 Объявляет — TOnlineAsyncOpRef<FQueryUserInfo> Op = GetJoinableOp<FQueryUserInfo>(MoveTemp(InParams));
29 Объявляет — const FQueryUserInfo::Params& Params = Op->GetParams();
31 Если (Params.AccountIds.IsEmpty())
33   Вызывает Op->SetError(Errors::InvalidParams())
34   Возвращает Op->GetHandle()
37 Вызывает Op->Then([this](TOnlineAsyncOp<FQueryUserInfo>& Op) { const FQueryUserInfo::Params& Params = Op.GetParams(); const FAuthOSSAdapter* AuthInterface = Services.Get<FAuthOSSAdapter>(); const int32 LocalUserNum = AuthInterface->GetLocalUserNum(Params.LocalAccountId); if (LocalUserNum == INDEX_NONE) { Op.SetError(Errors::InvalidUser()); return MakeFulfilledPromise<void>().GetFuture(); } TArray<FUniqueNetIdRef> UserIds; UserIds.Reserve(Params.AccountIds.Num()); for(const FAccountId& TargetAccountId : Params.AccountIds) { FUniqueNetIdPtr TargetUserNetId = AuthInterface->GetUniqueNetId(TargetAccountId); if (!TargetUserNetId) { Op.SetError(Errors::InvalidParams()); return MakeFulfilledPromise<void>().GetFuture(); } UserIds.Emplace(TargetUserNetId.ToSharedRef()); } TPromise<void> Promise; TFuture<void> Future = Promise.GetFuture(); MakeMulticastAdapter(this, UserInterface->OnQueryUserInfoCompleteDelegates[LocalUserNum], [WeakOp = Op.AsWeak(), Promise = MoveTemp(Promise), UserIds](int32 LocalUserNum, bool bSuccess, const TArray<FUniqueNetIdRef>& InUserIds, const FString& ErrorStr) mutable { const bool bShouldHandle = InUserIds == UserIds; if (bShouldHandle) { if (TOnlineAsyncOpPtr<FQueryUserInfo> Op = WeakOp.Pin()) { if (bSuccess) { Op->SetResult({}); } else { Op->SetError(Errors::Unknown()); } } Promise.SetValue(); } return bShouldHandle; }); UserInterface->QueryUserInfo(LocalUserNum, UserIds); return Future; })
92 Вызывает Op->Enqueue(GetSerialQueue())
93 Возвращает Op->GetHandle()
```

<a id="sym-549037"></a>

## UE::Online::FUserInfoOSSAdapter::QueryUserInfo::__anon5df306880102

Plugins/Online/OnlineServicesOSSAdapter/Source/Private/Online/UserInfoOSSAdapter.cpp, строка 38 · function

```
UE::Online::FUserInfoOSSAdapter::QueryUserInfo::__anon5df306880102(TOnlineAsyncOp<FQueryUserInfo>& Op)
```

Лямбда AST · строки 38–90

```
37 Захват лямбды — [this]
39 Объявляет — const FQueryUserInfo::Params& Params = Op.GetParams();
40 Объявляет — const FAuthOSSAdapter* AuthInterface = Services.Get<FAuthOSSAdapter>();
42 Объявляет — const int32 LocalUserNum = AuthInterface->GetLocalUserNum(Params.LocalAccountId);
43 Если (LocalUserNum == INDEX_NONE)
45   Вызывает Op.SetError(Errors::InvalidUser())
46   Возвращает MakeFulfilledPromise<void>().GetFuture()
49 Объявляет — TArray<FUniqueNetIdRef> UserIds;
50 Вызывает UserIds.Reserve(Params.AccountIds.Num())
51 Перебор — for(const FAccountId& TargetAccountId : Params.AccountIds)
53   Объявляет — FUniqueNetIdPtr TargetUserNetId = AuthInterface->GetUniqueNetId(TargetAccountId);
54   Если (!TargetUserNetId)
56     Вызывает Op.SetError(Errors::InvalidParams())
57     Возвращает MakeFulfilledPromise<void>().GetFuture()
59   Вызывает UserIds.Emplace(TargetUserNetId.ToSharedRef())
62 Объявляет — TPromise<void> Promise;
63 Объявляет — TFuture<void> Future = Promise.GetFuture();
65 Вызывает MakeMulticastAdapter(this, UserInterface->OnQueryUserInfoCompleteDelegates[LocalUserNum], [WeakOp = Op.AsWeak(), Promise = MoveTemp(Promise), UserIds](int32 LocalUserNum, bool bSuccess, const TArray<FUniqueNetIdRef>& InUserIds, const FString& ErrorStr) mutable { const bool bShouldHandle = InUserIds == UserIds; if (bShouldHandle) { if (TOnlineAsyncOpPtr<FQueryUserInfo> Op = WeakOp.Pin()) { if (bSuccess) { Op->SetResult({}); } else { Op->SetError(Errors::Unknown()); } } Promise.SetValue(); } return bShouldHandle; })
87 Вызывает UserInterface->QueryUserInfo(LocalUserNum, UserIds)
89 Возвращает Future
```

<a id="sym-549038"></a>

## UE::Online::FUserInfoOSSAdapter::QueryUserInfo::__anon5df306880102::__anon5df306880202

Plugins/Online/OnlineServicesOSSAdapter/Source/Private/Online/UserInfoOSSAdapter.cpp, строка 67 · function

```
UE::Online::FUserInfoOSSAdapter::QueryUserInfo::__anon5df306880102::__anon5df306880202(int32 LocalUserNum, bool bSuccess, const TArray<FUniqueNetIdRef>& InUserIds, const FString& ErrorStr)
```

Лямбда AST · строки 67–85

```
66 Захват лямбды — [WeakOp = Op.AsWeak(), Promise = MoveTemp(Promise), UserIds]
68 Объявляет — const bool bShouldHandle = InUserIds == UserIds;
69 Если (bShouldHandle)
71   Если (TOnlineAsyncOpPtr<FQueryUserInfo> Op = WeakOp.Pin())
73     Если (bSuccess)
75       Вызывает Op->SetResult({})
77     Иначе
79       Вызывает Op->SetError(Errors::Unknown())
82   Вызывает Promise.SetValue()
84 Возвращает bShouldHandle
```

<a id="sym-549039"></a>

## UE::Online::FUserInfoOSSAdapter::GetUserInfo

Plugins/Online/OnlineServicesOSSAdapter/Source/Private/Online/UserInfoOSSAdapter.cpp, строка 96 · function

```
TOnlineResult<FGetUserInfo> UE::Online::FUserInfoOSSAdapter::GetUserInfo(FGetUserInfo::Params && Params)
```

AST · строки 96–123

```
98 Объявляет — const FAuthOSSAdapter* AuthInterface = Services.Get<FAuthOSSAdapter>();
100 Объявляет — const int32 LocalUserNum = AuthInterface->GetLocalUserNum(Params.LocalAccountId);
101 Если (LocalUserNum == INDEX_NONE)
103   Возвращает TOnlineResult<FGetUserInfo>(Errors::InvalidUser())
106 Объявляет — const FUniqueNetIdPtr TargetUserNetId = AuthInterface->GetUniqueNetId(Params.AccountId);
107 Если (!TargetUserNetId)
109   Возвращает TOnlineResult<FGetUserInfo>(Errors::InvalidParams())
112 Объявляет — const TSharedPtr<FOnlineUser> OnlineUser = UserInterface->GetUserInfo(LocalUserNum, *TargetUserNetId);
113 Если (!OnlineUser)
115   Возвращает TOnlineResult<FGetUserInfo>(Errors::NotFound())
118 Объявляет — TSharedRef<FUserInfo> UserInfo = MakeShared<FUserInfo>();
119 Записывает в UserInfo->AccountId значение Params.AccountId
120 Записывает в UserInfo->DisplayName значение OnlineUser->GetDisplayName()
122 Возвращает TOnlineResult<FGetUserInfo>({ UserInfo })
```

<a id="sym-549040"></a>

## FSessionsOSSAdapterUpdateSettingsTest::RunTest

Plugins/Online/OnlineServicesOSSAdapter/Source/Private/Tests/SessionsOSSAdapterUpdateTest.cpp, строка 40 · function

```
IMPLEMENT_SIMPLE_AUTOMATION_TEST (FSessionsOSSAdapterUpdateSettingsTest,"System.Engine.Online.OnlineServicesOSSAdapter.Sessions.UpdateSettingsCallback",EAutomationTestFlags::EditorContext|EAutomationTestFlags::EngineFilter)bool FSessionsOSSAdapterUpdateSettingsTest::RunTest(const FString & Parameters)
```

AST · строки 40–243

```
43 Объявляет — constexpr EOnlineServices TestServicesType = EOnlineServices::GameDefined_0;
44 Объявляет — constexpr int32 RegistryPriority = 100;
48 Объявляет — IOnlineSubsystem* NullSubsystem = IOnlineSubsystem::Get(FName(TEXT("NULL")));
49 Если (NullSubsystem == nullptr)
51   Вызывает AddError(TEXT("Failed to get Null OnlineSubsystem. Is OnlineSubsystemNull enabled?"))
52   Возвращает false
56 Объявляет — IOnlineIdentityPtr NullIdentity = NullSubsystem->GetIdentityInterface();
57 Если (!NullIdentity.IsValid())
59   Вызывает AddError(TEXT("Null subsystem has no identity interface."))
60   Возвращает false
63 Вызывает NullIdentity->Login(0, FOnlineAccountCredentials())
65 Объявляет — FUniqueNetIdPtr UserUniqueId = NullIdentity->GetUniquePlayerId(0);
66 Если (!UserUniqueId.IsValid())
68   Вызывает AddError(TEXT("Failed to get UniquePlayerId after login."))
69   Возвращает false
74 Объявляет — FOnlineAccountIdRegistryOSSAdapter* AccountIdRegistry = new FOnlineAccountIdRegistryOSSAdapter(TestServicesType);
75 Объявляет — FOnlineSessionIdRegistryOSSAdapter* SessionIdRegistry = new FOnlineSessionIdRegistryOSSAdapter(TestServicesType);
76 Объявляет — FOnlineSessionInviteIdRegistryOSSAdapter* InviteIdRegistry = new FOnlineSessionInviteIdRegistryOSSAdapter(TestServicesType);
78 Вызывает FOnlineIdRegistryRegistry::Get().RegisterAccountIdRegistry(TestServicesType, AccountIdRegistry, RegistryPriority)
79 Вызывает FOnlineIdRegistryRegistry::Get().RegisterSessionIdRegistry(TestServicesType, SessionIdRegistry, RegistryPriority)
80 Вызывает FOnlineIdRegistryRegistry::Get().RegisterSessionInviteIdRegistry(TestServicesType, InviteIdRegistry, RegistryPriority)
84 Объявляет — IOnlineSessionPtr NullSessionInt = NullSubsystem->GetSessionInterface();
86 Объявляет — TSharedRef<FOnlineServicesOSSAdapter> Adapter = MakeShared<FOnlineServicesOSSAdapter>( TestServicesType, TEXT("OSSAdapter"), FName(TEXT("TestAdapter")), NullSubsystem);
89 Вызывает Adapter->RegisterComponents()
90 Вызывает Adapter->Initialize()
91 Вызывает Adapter->PostInitialize()
94 Объявляет — auto Cleanup = [&Adapter, &NullIdentity, TestServicesType, RegistryPriority]() { Adapter->Shutdown(); FOnlineIdRegistryRegistry::Get().UnregisterAccountIdRegistry(TestServicesType, RegistryPriority); FOnlineIdRegistryRegistry::Get().UnregisterSessionIdRegistry(TestServicesType, RegistryPriority); FOnlineIdRegistryRegistry::Get().UnregisterSessionInviteIdRegistry(TestServicesType, RegistryPriority); NullIdentity.Reset(); };
104 Объявляет — FAccountId TestAccountId = AccountIdRegistry->FindOrAddHandle(UserUniqueId->AsShared());
105 Если (!TestAccountId.IsValid())
107   Вызывает AddError(TEXT("Failed to create FAccountId from user unique ID."))
108   Вызывает Cleanup()
109   Возвращает false
114 Объявляет — TSharedPtr<ISessions> Sessions = Adapter->GetSessionsInterface();
115 Если (!Sessions.IsValid())
117   Вызывает AddError(TEXT("OSSAdapter has no sessions interface."))
118   Вызывает Cleanup()
119   Возвращает false
122 Объявляет — const FName SessionName = FName(TEXT("FORT1059667_TestSession"));
123 Объявляет — constexpr uint32 OriginalMaxConnections = 8;
124 Объявляет — constexpr uint32 UpdatedMaxConnections = 16;
128 Объявляет — bool bCreateComplete = false;
129 Объявляет — bool bCreateSuccess = false;
132 Объявляет — FCreateSession::Params CreateParams;
133 Записывает в CreateParams.LocalAccountId значение TestAccountId
134 Записывает в CreateParams.SessionName значение SessionName
135 Записывает в CreateParams.SessionSettings.NumMaxConnections значение OriginalMaxConnections
136 Записывает в CreateParams.SessionSettings.bAllowNewMembers значение true
137 Записывает в CreateParams.SessionSettings.SchemaName значение FName(TEXT("TestSchema"))
138 Записывает в CreateParams.bIsLANSession значение true
140 Объявляет — TOnlineAsyncOpHandle<FCreateSession> CreateHandle = Sessions->CreateSession(MoveTemp(CreateParams));
141 Вызывает CreateHandle.OnComplete([&bCreateComplete, &bCreateSuccess](const TOnlineResult<FCreateSession>& Result) { bCreateComplete = true; bCreateSuccess = Result.IsOk(); })
149 Вызывает Adapter->Tick(0.016f)
151 Если (!bCreateComplete)
153   Вызывает AddError(TEXT("CreateSession did not complete after tick."))
154   Вызывает Cleanup()
155   Возвращает false
158 Вызывает TestTrue(TEXT("CreateSession succeeded"), bCreateSuccess)
162 Объявляет — TOnlineResult<FGetSessionByName> GetResult = Sessions->GetSessionByName({ SessionName });
163 Вызывает TestTrue(TEXT("V2 session exists after create"), GetResult.IsOk())
168 Объявляет — const FNamedOnlineSession* V1Session = NullSessionInt->GetNamedSession(SessionName);
169 Вызывает TestNotNull(TEXT("V1 session exists after create"), V1Session)
170 Если (V1Session)
172   Вызывает TestEqual(TEXT("Initial V1 NumPublicConnections"), (uint32)V1Session->SessionSettings.NumPublicConnections, OriginalMaxConnections)
173   Вызывает TestEqual(TEXT("Initial V1 NumPrivateConnections"), (uint32)V1Session->SessionSettings.NumPrivateConnections, OriginalMaxConnections)
179 Объявляет — bool bUpdateComplete = false;
180 Объявляет — bool bUpdateSuccess = false;
183 Объявляет — FUpdateSessionSettings::Params UpdateParams;
184 Записывает в UpdateParams.LocalAccountId значение TestAccountId
185 Записывает в UpdateParams.SessionName значение SessionName
186 Записывает в UpdateParams.Mutations.NumMaxConnections значение UpdatedMaxConnections
188 Объявляет — TOnlineAsyncOpHandle<FUpdateSessionSettings> UpdateHandle = Sessions->UpdateSessionSettings(MoveTemp(UpdateParams));
189 Вызывает UpdateHandle.OnComplete([&bUpdateComplete, &bUpdateSuccess](const TOnlineResult<FUpdateSessionSettings>& Result) { bUpdateComplete = true; bUpdateSuccess = Result.IsOk(); })
197 Вызывает Adapter->Tick(0.016f)
199 Вызывает TestTrue(TEXT("UpdateSessionSettings completed (callback fired)"), bUpdateComplete)
200 Вызывает TestTrue(TEXT("UpdateSessionSettings succeeded"), bUpdateSuccess)
205 Объявляет — TOnlineResult<FGetSessionByName> GetResult = Sessions->GetSessionByName({ SessionName });
206 Вызывает TestTrue(TEXT("Session still exists after update"), GetResult.IsOk())
207 Если (GetResult.IsOk())
209   Вызывает TestEqual(TEXT("Updated V2 NumMaxConnections"), GetResult.GetOkValue().Session->GetSessionSettings().NumMaxConnections, UpdatedMaxConnections)
222 Объявляет — const FNamedOnlineSession* V1Session = NullSessionInt->GetNamedSession(SessionName);
223 Вызывает TestNotNull(TEXT("V1 session still exists after update"), V1Session)
224 Если (V1Session)
226   Вызывает TestEqual(TEXT("[FIX] V1 NumPublicConnections after update"), (uint32)V1Session->SessionSettings.NumPublicConnections, UpdatedMaxConnections)
227   Вызывает TestEqual(TEXT("[FIX] V1 NumPrivateConnections after update"), (uint32)V1Session->SessionSettings.NumPrivateConnections, UpdatedMaxConnections)
229   Вызывает UE_LOGF(LogTemp, Log, "[FORT-1059667] V1 NumPublicConnections=%d, NumPrivateConnections=%d (expected %d)", V1Session->SessionSettings.NumPublicConnections, V1Session->SessionSettings.NumPrivateConnections, UpdatedMaxConnections)
239 Вызывает NullSessionInt->DestroySession(SessionName)
240 Вызывает Cleanup()
242 Возвращает true
```

<a id="sym-549041"></a>

## FSessionsOSSAdapterUpdateSettingsTest::RunTest::__anon8bf3d8a50102

Plugins/Online/OnlineServicesOSSAdapter/Source/Private/Tests/SessionsOSSAdapterUpdateTest.cpp, строка 95 · function

```
FSessionsOSSAdapterUpdateSettingsTest::RunTest::__anon8bf3d8a50102()
```

Лямбда AST · строки 95–101

```
94 Захват лямбды — [&Adapter, &NullIdentity, TestServicesType, RegistryPriority]
96 Вызывает Adapter->Shutdown()
97 Вызывает FOnlineIdRegistryRegistry::Get().UnregisterAccountIdRegistry(TestServicesType, RegistryPriority)
98 Вызывает FOnlineIdRegistryRegistry::Get().UnregisterSessionIdRegistry(TestServicesType, RegistryPriority)
99 Вызывает FOnlineIdRegistryRegistry::Get().UnregisterSessionInviteIdRegistry(TestServicesType, RegistryPriority)
100 Вызывает NullIdentity.Reset()
```

<a id="sym-549042"></a>

## FSessionsOSSAdapterUpdateSettingsTest::RunTest::__anon8bf3d8a50202

Plugins/Online/OnlineServicesOSSAdapter/Source/Private/Tests/SessionsOSSAdapterUpdateTest.cpp, строка 142 · function

```
FSessionsOSSAdapterUpdateSettingsTest::RunTest::__anon8bf3d8a50202(const TOnlineResult<FCreateSession>& Result)
```

Лямбда AST · строки 142–145

```
141 Захват лямбды — [&bCreateComplete, &bCreateSuccess]
143 Записывает в bCreateComplete значение true
144 Записывает в bCreateSuccess значение Result.IsOk()
```

<a id="sym-549043"></a>

## FSessionsOSSAdapterUpdateSettingsTest::RunTest::__anon8bf3d8a50302

Plugins/Online/OnlineServicesOSSAdapter/Source/Private/Tests/SessionsOSSAdapterUpdateTest.cpp, строка 190 · function

```
FSessionsOSSAdapterUpdateSettingsTest::RunTest::__anon8bf3d8a50302(const TOnlineResult<FUpdateSessionSettings>& Result)
```

Лямбда AST · строки 190–193

```
189 Захват лямбды — [&bUpdateComplete, &bUpdateSuccess]
191 Записывает в bUpdateComplete значение true
192 Записывает в bUpdateSuccess значение Result.IsOk()
```

<a id="sym-549044"></a>

## UE::Online::FAchievementsOSSAdapter::Initialize

Plugins/Online/OnlineServicesOSSAdapter/Source/Public/Online/AchievementsOSSAdapter.h, строка 22 · prototype

```
void UE::Online::FAchievementsOSSAdapter::Initialize()
```

[Разбор связанной реализации](symbols-0549.md#sym-548735)

Комментарий исходника

```
IOnlineComponent
```

<a id="sym-549045"></a>

## UE::Online::FAchievementsOSSAdapter::PostInitialize

Plugins/Online/OnlineServicesOSSAdapter/Source/Public/Online/AchievementsOSSAdapter.h, строка 23 · prototype

```
void UE::Online::FAchievementsOSSAdapter::PostInitialize()
```

[Разбор связанной реализации](symbols-0549.md#sym-548736)

<a id="sym-549046"></a>

## UE::Online::FAchievementsOSSAdapter::PreShutdown

Plugins/Online/OnlineServicesOSSAdapter/Source/Public/Online/AchievementsOSSAdapter.h, строка 24 · prototype

```
void UE::Online::FAchievementsOSSAdapter::PreShutdown()
```

[Разбор связанной реализации](symbols-0549.md#sym-548738)

<a id="sym-549047"></a>

## UE::Online::FAchievementsOSSAdapter::QueryAchievementDefinitions

Plugins/Online/OnlineServicesOSSAdapter/Source/Public/Online/AchievementsOSSAdapter.h, строка 27 · prototype

```
TOnlineAsyncOpHandle<FQueryAchievementDefinitions> UE::Online::FAchievementsOSSAdapter::QueryAchievementDefinitions(FQueryAchievementDefinitions::Params && Params)
```

[Разбор связанной реализации](symbols-0549.md#sym-548739)

Комментарий исходника

```
IAchievements
```

<a id="sym-549048"></a>

## UE::Online::FAchievementsOSSAdapter::GetAchievementIds

Plugins/Online/OnlineServicesOSSAdapter/Source/Public/Online/AchievementsOSSAdapter.h, строка 28 · prototype

```
TOnlineResult<FGetAchievementIds> UE::Online::FAchievementsOSSAdapter::GetAchievementIds(FGetAchievementIds::Params && Params)
```

[Разбор связанной реализации](symbols-0549.md#sym-548745)

<a id="sym-549049"></a>

## UE::Online::FAchievementsOSSAdapter::GetAchievementDefinition

Plugins/Online/OnlineServicesOSSAdapter/Source/Public/Online/AchievementsOSSAdapter.h, строка 29 · prototype

```
TOnlineResult<FGetAchievementDefinition> UE::Online::FAchievementsOSSAdapter::GetAchievementDefinition(FGetAchievementDefinition::Params && Params)
```

[Разбор связанной реализации](symbols-0549.md#sym-548746)

<a id="sym-549050"></a>

## UE::Online::FAchievementsOSSAdapter::QueryAchievementStates

Plugins/Online/OnlineServicesOSSAdapter/Source/Public/Online/AchievementsOSSAdapter.h, строка 30 · prototype

```
TOnlineAsyncOpHandle<FQueryAchievementStates> UE::Online::FAchievementsOSSAdapter::QueryAchievementStates(FQueryAchievementStates::Params && Params)
```

[Разбор связанной реализации](symbols-0549.md#sym-548747)

<a id="sym-549051"></a>

## UE::Online::FAchievementsOSSAdapter::GetAchievementState

Plugins/Online/OnlineServicesOSSAdapter/Source/Public/Online/AchievementsOSSAdapter.h, строка 31 · prototype

```
TOnlineResult<FGetAchievementState> UE::Online::FAchievementsOSSAdapter::GetAchievementState(FGetAchievementState::Params && Params) const
```

[Разбор связанной реализации](symbols-0549.md#sym-548751)

<a id="sym-549052"></a>

## UE::Online::FAchievementsOSSAdapter::DisplayAchievementUI

Plugins/Online/OnlineServicesOSSAdapter/Source/Public/Online/AchievementsOSSAdapter.h, строка 34 · prototype

```
TOnlineResult<FDisplayAchievementUI> UE::Online::FAchievementsOSSAdapter::DisplayAchievementUI(FDisplayAchievementUI::Params && Params)
```

[Разбор связанной реализации](symbols-0549.md#sym-548752)

Комментарий исходника

```
Intentionally unimplemented, all v1 achis are stats based
virtual TOnlineAsyncOpHandle<FUnlockAchievements> UnlockAchievements(FUnlockAchievements::Params&& Params) override;
```

<a id="sym-549053"></a>

## UE::Online::FAccountInfoRegistryOSSAdapter::~FAccountInfoRegistryOSSAdapter

Plugins/Online/OnlineServicesOSSAdapter/Source/Public/Online/AuthOSSAdapter.h, строка 46 · prototype

```
UE::Online::FAccountInfoRegistryOSSAdapter::~FAccountInfoRegistryOSSAdapter()
```

Явное объявление · строки 46–46

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-549054"></a>

## UE::Online::FAccountInfoRegistryOSSAdapter::Find

Plugins/Online/OnlineServicesOSSAdapter/Source/Public/Online/AuthOSSAdapter.h, строка 48 · prototype

```
TSharedPtr<FAccountInfoOSSAdapter> UE::Online::FAccountInfoRegistryOSSAdapter::Find(FPlatformUserId PlatformUserId) const
```

[Разбор связанной реализации](symbols-0549.md#sym-548758)

<a id="sym-549055"></a>

## UE::Online::FAccountInfoRegistryOSSAdapter::Find

Plugins/Online/OnlineServicesOSSAdapter/Source/Public/Online/AuthOSSAdapter.h, строка 49 · prototype

```
TSharedPtr<FAccountInfoOSSAdapter> UE::Online::FAccountInfoRegistryOSSAdapter::Find(FAccountId AccountId) const
```

[Разбор связанной реализации](symbols-0549.md#sym-548759)

<a id="sym-549056"></a>

## UE::Online::FAccountInfoRegistryOSSAdapter::Register

Plugins/Online/OnlineServicesOSSAdapter/Source/Public/Online/AuthOSSAdapter.h, строка 51 · prototype

```
void UE::Online::FAccountInfoRegistryOSSAdapter::Register(const TSharedRef<FAccountInfoOSSAdapter> & UserAuthData)
```

[Разбор связанной реализации](symbols-0549.md#sym-548760)

<a id="sym-549057"></a>

## UE::Online::FAccountInfoRegistryOSSAdapter::Unregister

Plugins/Online/OnlineServicesOSSAdapter/Source/Public/Online/AuthOSSAdapter.h, строка 52 · prototype

```
void UE::Online::FAccountInfoRegistryOSSAdapter::Unregister(FAccountId AccountId)
```

[Разбор связанной реализации](symbols-0549.md#sym-548761)

<a id="sym-549058"></a>

## UE::Online::FAuthOSSAdapter::PostInitialize

Plugins/Online/OnlineServicesOSSAdapter/Source/Public/Online/AuthOSSAdapter.h, строка 65 · prototype

```
UE_API void UE::Online::FAuthOSSAdapter::PostInitialize()
```

[Разбор связанной реализации](symbols-0549.md#sym-548762)

Комментарий исходника

```
IOnlineComponent
```

<a id="sym-549059"></a>

## UE::Online::FAuthOSSAdapter::PreShutdown

Plugins/Online/OnlineServicesOSSAdapter/Source/Public/Online/AuthOSSAdapter.h, строка 66 · prototype

```
UE_API void UE::Online::FAuthOSSAdapter::PreShutdown()
```

[Разбор связанной реализации](symbols-0549.md#sym-548764)

<a id="sym-549060"></a>

## UE::Online::FAuthOSSAdapter::Login

Plugins/Online/OnlineServicesOSSAdapter/Source/Public/Online/AuthOSSAdapter.h, строка 69 · prototype

```
UE_API TOnlineAsyncOpHandle<FAuthLogin> UE::Online::FAuthOSSAdapter::Login(FAuthLogin::Params && Params)
```

[Разбор связанной реализации](symbols-0549.md#sym-548765)

Комментарий исходника

```
IAuth
```

<a id="sym-549061"></a>

## UE::Online::FAuthOSSAdapter::Logout

Plugins/Online/OnlineServicesOSSAdapter/Source/Public/Online/AuthOSSAdapter.h, строка 70 · prototype

```
UE_API TOnlineAsyncOpHandle<FAuthLogout> UE::Online::FAuthOSSAdapter::Logout(FAuthLogout::Params && Params)
```

[Разбор связанной реализации](symbols-0549.md#sym-548772)

<a id="sym-549062"></a>

## UE::Online::FAuthOSSAdapter::QueryExternalServerAuthTicket

Plugins/Online/OnlineServicesOSSAdapter/Source/Public/Online/AuthOSSAdapter.h, строка 71 · prototype

```
UE_API TOnlineAsyncOpHandle<FAuthQueryExternalServerAuthTicket> UE::Online::FAuthOSSAdapter::QueryExternalServerAuthTicket(FAuthQueryExternalServerAuthTicket::Params && Params)
```

[Разбор связанной реализации](symbols-0549.md#sym-548777)

<a id="sym-549063"></a>

## UE::Online::FAuthOSSAdapter::QueryExternalAuthToken

Plugins/Online/OnlineServicesOSSAdapter/Source/Public/Online/AuthOSSAdapter.h, строка 72 · prototype

```
UE_API TOnlineAsyncOpHandle<FAuthQueryExternalAuthToken> UE::Online::FAuthOSSAdapter::QueryExternalAuthToken(FAuthQueryExternalAuthToken::Params && Params)
```

[Разбор связанной реализации](symbols-0549.md#sym-548780)

<a id="sym-549064"></a>

## UE::Online::FAuthOSSAdapter::GetUniqueNetId

Plugins/Online/OnlineServicesOSSAdapter/Source/Public/Online/AuthOSSAdapter.h, строка 74 · prototype

```
UE_API FUniqueNetIdPtr UE::Online::FAuthOSSAdapter::GetUniqueNetId(FAccountId AccountId) const
```

[Разбор связанной реализации](symbols-0549.md#sym-548785)

<a id="sym-549065"></a>

## UE::Online::FAuthOSSAdapter::GetAccountId

Plugins/Online/OnlineServicesOSSAdapter/Source/Public/Online/AuthOSSAdapter.h, строка 75 · prototype

```
UE_API FAccountId UE::Online::FAuthOSSAdapter::GetAccountId(const FUniqueNetIdRef & UniqueNetId) const
```

[Разбор связанной реализации](symbols-0549.md#sym-548786)

<a id="sym-549066"></a>

## UE::Online::FAuthOSSAdapter::GetLocalUserNum

Plugins/Online/OnlineServicesOSSAdapter/Source/Public/Online/AuthOSSAdapter.h, строка 76 · prototype

```
UE_API int32 UE::Online::FAuthOSSAdapter::GetLocalUserNum(FAccountId AccountId) const
```

[Разбор связанной реализации](symbols-0549.md#sym-548787)

<a id="sym-549067"></a>

## UE::Online::FAuthOSSAdapter::CheckMetadata

Plugins/Online/OnlineServicesOSSAdapter/Source/Public/Online/AuthOSSAdapter.h, строка 80 · prototype

```
UE_API void UE::Online::FAuthOSSAdapter::CheckMetadata()
```

[Разбор связанной реализации](symbols-0549.md#sym-548788)

<a id="sym-549068"></a>

## UE::Online::FAuthOSSAdapter::GetAccountInfoRegistry

Plugins/Online/OnlineServicesOSSAdapter/Source/Public/Online/AuthOSSAdapter.h, строка 83 · prototype

```
UE_API const FAccountInfoRegistry & UE::Online::FAuthOSSAdapter::GetAccountInfoRegistry() const
```

[Разбор связанной реализации](symbols-0549.md#sym-548791)

<a id="sym-549069"></a>

## UE::Online::FAuthOSSAdapter::GetOnlineServicesOSSAdapter

Plugins/Online/OnlineServicesOSSAdapter/Source/Public/Online/AuthOSSAdapter.h, строка 85 · prototype

```
UE_API const FOnlineServicesOSSAdapter & UE::Online::FAuthOSSAdapter::GetOnlineServicesOSSAdapter() const
```

[Разбор связанной реализации](symbols-0549.md#sym-548792)

<a id="sym-549070"></a>

## UE::Online::FAuthOSSAdapter::GetOnlineServicesOSSAdapter

Plugins/Online/OnlineServicesOSSAdapter/Source/Public/Online/AuthOSSAdapter.h, строка 86 · prototype

```
UE_API FOnlineServicesOSSAdapter & UE::Online::FAuthOSSAdapter::GetOnlineServicesOSSAdapter()
```

[Разбор связанной реализации](symbols-0549.md#sym-548793)

<a id="sym-549071"></a>

## UE::Online::FAuthOSSAdapter::GetSubsystem

Plugins/Online/OnlineServicesOSSAdapter/Source/Public/Online/AuthOSSAdapter.h, строка 87 · prototype

```
UE_API const IOnlineSubsystem & UE::Online::FAuthOSSAdapter::GetSubsystem() const
```

[Разбор связанной реализации](symbols-0549.md#sym-548794)

<a id="sym-549072"></a>

## UE::Online::FAuthOSSAdapter::GetIdentityInterface

Plugins/Online/OnlineServicesOSSAdapter/Source/Public/Online/AuthOSSAdapter.h, строка 88 · prototype

```
UE_API IOnlineIdentityPtr UE::Online::FAuthOSSAdapter::GetIdentityInterface() const
```

[Разбор связанной реализации](symbols-0549.md#sym-548795)

<a id="sym-549073"></a>

## UE::Online::FAuthOSSAdapter::HandleLoginStatusChangedImplOp

Plugins/Online/OnlineServicesOSSAdapter/Source/Public/Online/AuthOSSAdapter.h, строка 90 · prototype

```
UE_API TOnlineAsyncOpHandle<FAuthHandleLoginStatusChangedImpl> UE::Online::FAuthOSSAdapter::HandleLoginStatusChangedImplOp(FAuthHandleLoginStatusChangedImpl::Params && Params)
```

[Разбор связанной реализации](symbols-0549.md#sym-548796)

<a id="sym-549074"></a>

## UE::Online::FAuthOSSAdapter::PopulateAttributes

Plugins/Online/OnlineServicesOSSAdapter/Source/Public/Online/AuthOSSAdapter.h, строка 92 · prototype

```
UE_API bool UE::Online::FAuthOSSAdapter::PopulateAttributes(FAccountInfoOSSAdapter & AccountInfoOSSAdapter) const
```

[Разбор связанной реализации](symbols-0549.md#sym-548799)

<a id="sym-549075"></a>

## UE::Online::FCommerceOSSAdapter::PostInitialize

Plugins/Online/OnlineServicesOSSAdapter/Source/Public/Online/CommerceOSSAdapter.h, строка 24 · prototype

```
void UE::Online::FCommerceOSSAdapter::PostInitialize()
```

[Разбор связанной реализации](symbols-0549.md#sym-548802)

Комментарий исходника

```
IOnlineComponent
```

<a id="sym-549076"></a>

## UE::Online::FCommerceOSSAdapter::PreShutdown

Plugins/Online/OnlineServicesOSSAdapter/Source/Public/Online/CommerceOSSAdapter.h, строка 25 · prototype

```
void UE::Online::FCommerceOSSAdapter::PreShutdown()
```

[Разбор связанной реализации](symbols-0549.md#sym-548804)

<a id="sym-549077"></a>

## UE::Online::FCommerceOSSAdapter::QueryOffers

Plugins/Online/OnlineServicesOSSAdapter/Source/Public/Online/CommerceOSSAdapter.h, строка 28 · prototype

```
TOnlineAsyncOpHandle<FCommerceQueryOffers> UE::Online::FCommerceOSSAdapter::QueryOffers(FCommerceQueryOffers::Params && Params)
```

[Разбор связанной реализации](symbols-0549.md#sym-548805)

Комментарий исходника

```
ICommerce
```

<a id="sym-549078"></a>

## UE::Online::FCommerceOSSAdapter::QueryOffersById

Plugins/Online/OnlineServicesOSSAdapter/Source/Public/Online/CommerceOSSAdapter.h, строка 29 · prototype

```
TOnlineAsyncOpHandle<FCommerceQueryOffersById> UE::Online::FCommerceOSSAdapter::QueryOffersById(FCommerceQueryOffersById::Params && Params)
```

[Разбор связанной реализации](symbols-0549.md#sym-548808)

<a id="sym-549079"></a>

## UE::Online::FCommerceOSSAdapter::GetOffers

Plugins/Online/OnlineServicesOSSAdapter/Source/Public/Online/CommerceOSSAdapter.h, строка 30 · prototype

```
TOnlineResult<FCommerceGetOffers> UE::Online::FCommerceOSSAdapter::GetOffers(FCommerceGetOffers::Params && Params)
```

[Разбор связанной реализации](symbols-0549.md#sym-548811)

<a id="sym-549080"></a>

## UE::Online::FCommerceOSSAdapter::GetOffersById

Plugins/Online/OnlineServicesOSSAdapter/Source/Public/Online/CommerceOSSAdapter.h, строка 31 · prototype

```
TOnlineResult<FCommerceGetOffersById> UE::Online::FCommerceOSSAdapter::GetOffersById(FCommerceGetOffersById::Params && Params)
```

[Разбор связанной реализации](symbols-0549.md#sym-548812)

<a id="sym-549081"></a>

## UE::Online::FCommerceOSSAdapter::ShowStoreUI

Plugins/Online/OnlineServicesOSSAdapter/Source/Public/Online/CommerceOSSAdapter.h, строка 32 · prototype

```
TOnlineAsyncOpHandle<FCommerceShowStoreUI> UE::Online::FCommerceOSSAdapter::ShowStoreUI(FCommerceShowStoreUI::Params && Params)
```

[Разбор связанной реализации](symbols-0549.md#sym-548813)

<a id="sym-549082"></a>

## UE::Online::FCommerceOSSAdapter::Checkout

Plugins/Online/OnlineServicesOSSAdapter/Source/Public/Online/CommerceOSSAdapter.h, строка 33 · prototype

```
TOnlineAsyncOpHandle<FCommerceCheckout> UE::Online::FCommerceOSSAdapter::Checkout(FCommerceCheckout::Params && Params)
```

[Разбор связанной реализации](symbols-0549.md#sym-548815)

<a id="sym-549083"></a>

## UE::Online::FCommerceOSSAdapter::QueryTransactionEntitlements

Plugins/Online/OnlineServicesOSSAdapter/Source/Public/Online/CommerceOSSAdapter.h, строка 34 · prototype

```
TOnlineAsyncOpHandle<FCommerceQueryTransactionEntitlements> UE::Online::FCommerceOSSAdapter::QueryTransactionEntitlements(FCommerceQueryTransactionEntitlements::Params && Params)
```

[Разбор связанной реализации](symbols-0549.md#sym-548818)

<a id="sym-549084"></a>

## UE::Online::FCommerceOSSAdapter::QueryEntitlements

Plugins/Online/OnlineServicesOSSAdapter/Source/Public/Online/CommerceOSSAdapter.h, строка 35 · prototype

```
TOnlineAsyncOpHandle<FCommerceQueryEntitlements> UE::Online::FCommerceOSSAdapter::QueryEntitlements(FCommerceQueryEntitlements::Params && Params)
```

[Разбор связанной реализации](symbols-0549.md#sym-548821)

<a id="sym-549085"></a>

## UE::Online::FCommerceOSSAdapter::GetEntitlements

Plugins/Online/OnlineServicesOSSAdapter/Source/Public/Online/CommerceOSSAdapter.h, строка 36 · prototype

```
TOnlineResult<FCommerceGetEntitlements> UE::Online::FCommerceOSSAdapter::GetEntitlements(FCommerceGetEntitlements::Params && Params)
```

[Разбор связанной реализации](symbols-0549.md#sym-548824)

<a id="sym-549086"></a>

## UE::Online::FCommerceOSSAdapter::RedeemEntitlement

Plugins/Online/OnlineServicesOSSAdapter/Source/Public/Online/CommerceOSSAdapter.h, строка 37 · prototype

```
TOnlineAsyncOpHandle<FCommerceRedeemEntitlement> UE::Online::FCommerceOSSAdapter::RedeemEntitlement(FCommerceRedeemEntitlement::Params && Params)
```

[Разбор связанной реализации](symbols-0549.md#sym-548825)

<a id="sym-549087"></a>

## UE::Online::FCommerceOSSAdapter::RetrieveS2SToken

Plugins/Online/OnlineServicesOSSAdapter/Source/Public/Online/CommerceOSSAdapter.h, строка 38 · prototype

```
TOnlineAsyncOpHandle<FCommerceRetrieveS2SToken> UE::Online::FCommerceOSSAdapter::RetrieveS2SToken(FCommerceRetrieveS2SToken::Params && Params)
```

[Разбор связанной реализации](symbols-0549.md#sym-548826)

<a id="sym-549088"></a>

## UE::Online::FCommerceOSSAdapter::GetOnlineServicesOSSAdapter

Plugins/Online/OnlineServicesOSSAdapter/Source/Public/Online/CommerceOSSAdapter.h, строка 42 · prototype

```
const FOnlineServicesOSSAdapter & UE::Online::FCommerceOSSAdapter::GetOnlineServicesOSSAdapter() const
```

[Разбор связанной реализации](symbols-0549.md#sym-548827)

<a id="sym-549089"></a>

## UE::Online::FCommerceOSSAdapter::GetOnlineServicesOSSAdapter

Plugins/Online/OnlineServicesOSSAdapter/Source/Public/Online/CommerceOSSAdapter.h, строка 43 · prototype

```
FOnlineServicesOSSAdapter & UE::Online::FCommerceOSSAdapter::GetOnlineServicesOSSAdapter()
```

[Разбор связанной реализации](symbols-0549.md#sym-548828)

<a id="sym-549090"></a>

## UE::Online::FCommerceOSSAdapter::GetSubsystem

Plugins/Online/OnlineServicesOSSAdapter/Source/Public/Online/CommerceOSSAdapter.h, строка 44 · prototype

```
const IOnlineSubsystem & UE::Online::FCommerceOSSAdapter::GetSubsystem() const
```

[Разбор связанной реализации](symbols-0549.md#sym-548829)

<a id="sym-549091"></a>

## UE::Online::FCommerceOSSAdapter::GetPurchaseInterface

Plugins/Online/OnlineServicesOSSAdapter/Source/Public/Online/CommerceOSSAdapter.h, строка 45 · prototype

```
IOnlinePurchasePtr UE::Online::FCommerceOSSAdapter::GetPurchaseInterface() const
```

[Разбор связанной реализации](symbols-0549.md#sym-548830)

<a id="sym-549092"></a>

## UE::Online::FCommerceOSSAdapter::GetStoreInterface

Plugins/Online/OnlineServicesOSSAdapter/Source/Public/Online/CommerceOSSAdapter.h, строка 46 · prototype

```
IOnlineStoreV2Ptr UE::Online::FCommerceOSSAdapter::GetStoreInterface() const
```

[Разбор связанной реализации](symbols-0549.md#sym-548831)

<a id="sym-549093"></a>

## UE::Online::FCommerceOSSAdapter::GetExternalUIInterface

Plugins/Online/OnlineServicesOSSAdapter/Source/Public/Online/CommerceOSSAdapter.h, строка 47 · prototype

```
IOnlineExternalUIPtr UE::Online::FCommerceOSSAdapter::GetExternalUIInterface() const
```

[Разбор связанной реализации](symbols-0549.md#sym-548832)

<a id="sym-549094"></a>

## UE::Online::FConnectivityOSSAdapter::PostInitialize

Plugins/Online/OnlineServicesOSSAdapter/Source/Public/Online/ConnectivityOSSAdapter.h, строка 17 · prototype

```
void UE::Online::FConnectivityOSSAdapter::PostInitialize()
```

[Разбор связанной реализации](symbols-0549.md#sym-548833)

Комментарий исходника

```
IOnlineComponent
```

<a id="sym-549095"></a>

## UE::Online::FConnectivityOSSAdapter::PreShutdown

Plugins/Online/OnlineServicesOSSAdapter/Source/Public/Online/ConnectivityOSSAdapter.h, строка 18 · prototype

```
void UE::Online::FConnectivityOSSAdapter::PreShutdown()
```

[Разбор связанной реализации](symbols-0549.md#sym-548835)

<a id="sym-549096"></a>

## UE::Online::FConnectivityOSSAdapter::GetConnectionStatus

Plugins/Online/OnlineServicesOSSAdapter/Source/Public/Online/ConnectivityOSSAdapter.h, строка 21 · prototype

```
TOnlineResult<FGetConnectionStatus> UE::Online::FConnectivityOSSAdapter::GetConnectionStatus(FGetConnectionStatus::Params && Params)
```

[Разбор связанной реализации](symbols-0549.md#sym-548836)

Комментарий исходника

```
IConnectivity
```

<a id="sym-549097"></a>

## UE::Online::TDelegateAdapter::TDelegateAdapter

Plugins/Online/OnlineServicesOSSAdapter/Source/Public/Online/DelegateAdapter.h, строка 36 · function

```
UE::Online::TDelegateAdapter::TDelegateAdapter(TSharedRef<ComponentType> & InParent)
```

AST · строки 36–39

```
37 Инициализирует — : Parent(TWeakPtr<ComponentType>(InParent))
38 Пустое тело функции.
```

<a id="sym-549098"></a>

## UE::Online::TDelegateAdapter::SetupDelegate

Plugins/Online/OnlineServicesOSSAdapter/Source/Public/Online/DelegateAdapter.h, строка 41 · function

```
void UE::Online::TDelegateAdapter::SetupDelegate(TUniqueFunction<void (LambdaArgs...)> && InCallback)
```

AST · строки 41–49

```
44 Записывает в Callback значение [this, InCallback = MoveTemp(InCallback)](LambdaArgs... Args) { InCallback(Forward<LambdaArgs>(Args)...); }
```

<a id="sym-549099"></a>

## UE::Online::TDelegateAdapter::SetupDelegate::__anon92b4ea6c0102

Plugins/Online/OnlineServicesOSSAdapter/Source/Public/Online/DelegateAdapter.h, строка 45 · function

```
UE::Online::TDelegateAdapter::SetupDelegate::__anon92b4ea6c0102(LambdaArgs... Args)
```

Лямбда AST · строки 45–47

```
44 Захват лямбды — [this, InCallback = MoveTemp(InCallback)]
46 Вызывает InCallback(Forward<LambdaArgs>(Args)...)
```

<a id="sym-549100"></a>

## UE::Online::TDelegateAdapter::operator TDelegate<void(LambdaArgs...)>

Plugins/Online/OnlineServicesOSSAdapter/Source/Public/Online/DelegateAdapter.h, строка 51 · function

```
UE::Online::TDelegateAdapter::operator TDelegate<void(LambdaArgs...)>()
```

Границы Ctags · строки 51–61

```
53 Объявляет — TSharedPtr<TDelegateAdapter<ComponentType, LambdaArgs...>> SharedAnchor = this->AsShared();
54 Возвращает TDelegate<void(LambdaArgs...)>::CreateLambda([this, SharedAnchor](LambdaArgs... Args) { if(Parent.IsValid()) { Callback(Forward<LambdaArgs>(Args)...); } })
```

<a id="sym-549101"></a>

## UE::Online::TDelegateAdapter::operator TDelegate<void(LambdaArgs...)>::__anon92b4ea6c0202

Plugins/Online/OnlineServicesOSSAdapter/Source/Public/Online/DelegateAdapter.h, строка 55 · function

```
UE::Online::TDelegateAdapter::operator TDelegate<void(LambdaArgs...)>::__anon92b4ea6c0202(LambdaArgs... Args)
```

Лямбда AST · строки 55–60

```
54 Захват лямбды — [this, SharedAnchor]
56 Если (Parent.IsValid())
58   Вызывает Callback(Forward<LambdaArgs>(Args)...)
```

<a id="sym-549102"></a>

## UE::Online::TDelegateAdapter::operator TTSDelegate<void(LambdaArgs...)>

Plugins/Online/OnlineServicesOSSAdapter/Source/Public/Online/DelegateAdapter.h, строка 63 · function

```
UE::Online::TDelegateAdapter::operator TTSDelegate<void(LambdaArgs...)>()
```

Границы Ctags · строки 63–73

```
65 Объявляет — TSharedPtr<TDelegateAdapter<ComponentType, LambdaArgs...>> SharedAnchor = this->AsShared();
66 Возвращает TTSDelegate<void(LambdaArgs...)>::CreateLambda([this, SharedAnchor](LambdaArgs... Args) { if(Parent.IsValid()) { Callback(Forward<LambdaArgs>(Args)...); } })
```

<a id="sym-549103"></a>

## UE::Online::TDelegateAdapter::operator TTSDelegate<void(LambdaArgs...)>::__anon92b4ea6c0302

Plugins/Online/OnlineServicesOSSAdapter/Source/Public/Online/DelegateAdapter.h, строка 67 · function

```
UE::Online::TDelegateAdapter::operator TTSDelegate<void(LambdaArgs...)>::__anon92b4ea6c0302(LambdaArgs... Args)
```

Лямбда AST · строки 67–72

```
66 Захват лямбды — [this, SharedAnchor]
68 Если (Parent.IsValid())
70   Вызывает Callback(Forward<LambdaArgs>(Args)...)
```

<a id="sym-549104"></a>

## UE::Online::Private::TDAConverterHelper2::GetUniqueFn

Plugins/Online/OnlineServicesOSSAdapter/Source/Public/Online/DelegateAdapter.h, строка 95 · function

```
TUniqueFunction<TResultType (ParamTypes...)> UE::Online::Private::TDAConverterHelper2::GetUniqueFn(CallableObject && Callable)
```

AST · строки 95–98

```
97 Возвращает TUniqueFunction<TResultType(ParamTypes...)>(MoveTemp(Callable))
```

<a id="sym-549105"></a>

## UE::Online::Private::TDAConverterHelper2::Construct

Plugins/Online/OnlineServicesOSSAdapter/Source/Public/Online/DelegateAdapter.h, строка 101 · function

```
TSharedPtr<TDelegateAdapter<ComponentType,ParamTypes...>> UE::Online::Private::TDAConverterHelper2::Construct(TSharedRef<ComponentType> Interface,CallableObject && InCallback)
```

AST · строки 101–106

```
103 Объявляет — TSharedPtr<TDelegateAdapter<ComponentType, ParamTypes...>> Adapter = MakeShared<TDelegateAdapter<ComponentType, ParamTypes...>>(Interface);
104 Вызывает Adapter->SetupDelegate(GetUniqueFn(MoveTemp(InCallback)))
105 Возвращает Adapter
```

<a id="sym-549106"></a>

## UE::Online::MakeDelegateAdapter

Plugins/Online/OnlineServicesOSSAdapter/Source/Public/Online/DelegateAdapter.h, строка 142 · function

```
auto UE::Online::MakeDelegateAdapter(TSharedRef<ComponentType> Interface,Callback && InCallback)
```

AST · строки 142–145

```
144 Возвращает Private::TDAConverter<Callback>().Construct(Interface, MoveTemp(InCallback))
```

<a id="sym-549107"></a>

## UE::Online::MakeDelegateAdapter

Plugins/Online/OnlineServicesOSSAdapter/Source/Public/Online/DelegateAdapter.h, строка 148 · function

```
auto UE::Online::MakeDelegateAdapter(TSharedPtr<ComponentType> Interface,Callback && InCallback)
```

AST · строки 148–152

```
150 Вызывает checkf(Interface.IsValid(), TEXT("Must pass in a valid interface to MakeDelegateAdapter!"))
151 Возвращает Private::TDAConverter<Callback>().Construct(Interface.ToSharedRef(), MoveTemp(InCallback))
```

<a id="sym-549108"></a>

## UE::Online::MakeDelegateAdapter

Plugins/Online/OnlineServicesOSSAdapter/Source/Public/Online/DelegateAdapter.h, строка 155 · function

```
auto UE::Online::MakeDelegateAdapter(ComponentType * Interface,Callback && InCallback)
```

AST · строки 155–158

```
157 Возвращает Private::TDAConverter<Callback>().Construct(Interface->AsShared(), MoveTemp(InCallback))
```

<a id="sym-549109"></a>

## UE::Online::MakeDelegateAdapter

Plugins/Online/OnlineServicesOSSAdapter/Source/Public/Online/DelegateAdapter.h, строка 161 · function

```
auto UE::Online::MakeDelegateAdapter(ComponentType & Interface,Callback && InCallback)
```

AST · строки 161–164

```
163 Возвращает Private::TDAConverter<Callback>().Construct(Interface.AsShared(), MoveTemp(InCallback))
```

<a id="sym-549110"></a>

## UE::Online::Errors::FromOssError

Plugins/Online/OnlineServicesOSSAdapter/Source/Public/Online/ErrorsOSSAdapter.h, строка 11 · prototype

```
UE::Online::Errors::FromOssError(const FOnlineErrorOss & Result)
```

Реализация для этой записи пока не установлена.

<a id="sym-549111"></a>

## UE::Online::Errors::FromOssErrorCode

Plugins/Online/OnlineServicesOSSAdapter/Source/Public/Online/ErrorsOSSAdapter.h, строка 12 · prototype

```
FOnlineError UE::Online::Errors::FromOssErrorCode(const FString & ErrorCode)
```

[Разбор связанной реализации](symbols-0549.md#sym-548841)

<a id="sym-549112"></a>

## UE::Online::Errors::AddOssPlatformErrorHandler

Plugins/Online/OnlineServicesOSSAdapter/Source/Public/Online/ErrorsOSSAdapter.h, строка 16 · prototype

```
void UE::Online::Errors::AddOssPlatformErrorHandler(TOssPlatformErrorHandler && InFunction)
```

[Разбор связанной реализации](symbols-0549.md#sym-548837)

<a id="sym-549113"></a>

## operator ==

Plugins/Online/OnlineServicesOSSAdapter/Source/Public/Online/ErrorsOSSAdapter.h, строка 22 · prototype

```
bool operator ==(const UE::Online::FOnlineError & Left,const FOnlineErrorOss & Right)
```

[Разбор связанной реализации](symbols-0549.md#sym-548842)

<a id="sym-549114"></a>

## operator ==

Plugins/Online/OnlineServicesOSSAdapter/Source/Public/Online/ErrorsOSSAdapter.h, строка 23 · prototype

```
bool operator ==(const FOnlineErrorOss & Left,const UE::Online::FOnlineError & Right)
```

[Разбор связанной реализации](symbols-0549.md#sym-548843)

<a id="sym-549115"></a>

## operator !=

Plugins/Online/OnlineServicesOSSAdapter/Source/Public/Online/ErrorsOSSAdapter.h, строка 24 · prototype

```
bool operator !=(const UE::Online::FOnlineError & Left,const FOnlineErrorOss & Right)
```

[Разбор связанной реализации](symbols-0549.md#sym-548844)

<a id="sym-549116"></a>

## operator !=

Plugins/Online/OnlineServicesOSSAdapter/Source/Public/Online/ErrorsOSSAdapter.h, строка 25 · prototype

```
bool operator !=(const FOnlineErrorOss & Left,const UE::Online::FOnlineError & Right)
```

[Разбор связанной реализации](symbols-0549.md#sym-548845)

<a id="sym-549117"></a>

## UE::Online::FExternalUIOSSAdapter::PostInitialize

Plugins/Online/OnlineServicesOSSAdapter/Source/Public/Online/ExternalUIOSSAdapter.h, строка 20 · prototype

```
void UE::Online::FExternalUIOSSAdapter::PostInitialize()
```

[Разбор связанной реализации](symbols-0549.md#sym-548846)

Комментарий исходника

```
TOnlineComponent
```

<a id="sym-549118"></a>

## UE::Online::FExternalUIOSSAdapter::PreShutdown

Plugins/Online/OnlineServicesOSSAdapter/Source/Public/Online/ExternalUIOSSAdapter.h, строка 21 · prototype

```
void UE::Online::FExternalUIOSSAdapter::PreShutdown()
```

[Разбор связанной реализации](symbols-0549.md#sym-548848)

<a id="sym-549119"></a>

## UE::Online::FExternalUIOSSAdapter::ShowLoginUI

Plugins/Online/OnlineServicesOSSAdapter/Source/Public/Online/ExternalUIOSSAdapter.h, строка 24 · prototype

```
TOnlineAsyncOpHandle<FExternalUIShowLoginUI> UE::Online::FExternalUIOSSAdapter::ShowLoginUI(FExternalUIShowLoginUI::Params && Params)
```

[Разбор связанной реализации](symbols-0549.md#sym-548849)

Комментарий исходника

```
IExternalUI
```

<a id="sym-549120"></a>

## UE::Online::FExternalUIOSSAdapter::ShowFriendsUI

Plugins/Online/OnlineServicesOSSAdapter/Source/Public/Online/ExternalUIOSSAdapter.h, строка 25 · prototype

```
TOnlineAsyncOpHandle<FExternalUIShowFriendsUI> UE::Online::FExternalUIOSSAdapter::ShowFriendsUI(FExternalUIShowFriendsUI::Params && Params)
```

[Разбор связанной реализации](symbols-0549.md#sym-548852)

<a id="sym-549121"></a>

## UE::Online::FExternalUIOSSAdapter::GetExternalUIInterface

Plugins/Online/OnlineServicesOSSAdapter/Source/Public/Online/ExternalUIOSSAdapter.h, строка 27 · prototype

```
IOnlineExternalUIPtr UE::Online::FExternalUIOSSAdapter::GetExternalUIInterface() const
```

[Разбор связанной реализации](symbols-0549.md#sym-548854)

<a id="sym-549122"></a>

## UE::Online::FLeaderboardsOSSAdapter::PostInitialize

Plugins/Online/OnlineServicesOSSAdapter/Source/Public/Online/LeaderboardsOSSAdapter.h, строка 23 · prototype

```
void UE::Online::FLeaderboardsOSSAdapter::PostInitialize()
```

[Разбор связанной реализации](symbols-0549.md#sym-548855)

Комментарий исходника

```
IOnlineComponent
```

<a id="sym-549123"></a>

## UE::Online::FLeaderboardsOSSAdapter::ReadEntriesForUsers

Plugins/Online/OnlineServicesOSSAdapter/Source/Public/Online/LeaderboardsOSSAdapter.h, строка 26 · prototype

```
TOnlineAsyncOpHandle<FReadEntriesForUsers> UE::Online::FLeaderboardsOSSAdapter::ReadEntriesForUsers(FReadEntriesForUsers::Params && Params)
```

[Разбор связанной реализации](symbols-0549.md#sym-548856)

Комментарий исходника

```
ILeaderboards
```

<a id="sym-549124"></a>

## UE::Online::FLeaderboardsOSSAdapter::ReadEntriesAroundRank

Plugins/Online/OnlineServicesOSSAdapter/Source/Public/Online/LeaderboardsOSSAdapter.h, строка 27 · prototype

```
TOnlineAsyncOpHandle<FReadEntriesAroundRank> UE::Online::FLeaderboardsOSSAdapter::ReadEntriesAroundRank(FReadEntriesAroundRank::Params && Params)
```

[Разбор связанной реализации](symbols-0549.md#sym-548859)

<a id="sym-549125"></a>

## UE::Online::FLeaderboardsOSSAdapter::ReadEntriesAroundUser

Plugins/Online/OnlineServicesOSSAdapter/Source/Public/Online/LeaderboardsOSSAdapter.h, строка 28 · prototype

```
TOnlineAsyncOpHandle<FReadEntriesAroundUser> UE::Online::FLeaderboardsOSSAdapter::ReadEntriesAroundUser(FReadEntriesAroundUser::Params && Params)
```

[Разбор связанной реализации](symbols-0549.md#sym-548862)

<a id="sym-549126"></a>

## UE::Online::FLeaderboardsOSSAdapter::PrepareLeaderboardReadObject

Plugins/Online/OnlineServicesOSSAdapter/Source/Public/Online/LeaderboardsOSSAdapter.h, строка 31 · prototype

```
TOptional<FOnlineError> UE::Online::FLeaderboardsOSSAdapter::PrepareLeaderboardReadObject(const FString & BoardName)
```

[Разбор связанной реализации](symbols-0549.md#sym-548865)

<a id="sym-549127"></a>

## UE::Online::FLeaderboardsOSSAdapter::ReadLeaderboardsResultFromV1ToV2

Plugins/Online/OnlineServicesOSSAdapter/Source/Public/Online/LeaderboardsOSSAdapter.h, строка 32 · prototype

```
void UE::Online::FLeaderboardsOSSAdapter::ReadLeaderboardsResultFromV1ToV2(const FString & BoardName,TArray<FLeaderboardEntry> & OutEntries)
```

[Разбор связанной реализации](symbols-0549.md#sym-548866)

<a id="sym-549128"></a>

## UE::Online::TMulticastDelegateAdapter::TMulticastDelegateAdapter

Plugins/Online/OnlineServicesOSSAdapter/Source/Public/Online/MulticastAdapter.h, строка 29 · function

```
UE::Online::TMulticastDelegateAdapter::TMulticastDelegateAdapter(TSharedRef<ComponentType> & InParent,DelegateType & InDelegate)
```

AST · строки 29–33

```
30 Инициализирует — : Parent(TWeakPtr<ComponentType>(InParent)) , Delegate(InDelegate)
32 Пустое тело функции.
```

<a id="sym-549129"></a>

## UE::Online::TMulticastDelegateAdapter::SetupDelegate

Plugins/Online/OnlineServicesOSSAdapter/Source/Public/Online/MulticastAdapter.h, строка 35 · function

```
void UE::Online::TMulticastDelegateAdapter::SetupDelegate(TUniqueFunction<LambdaRet (LambdaArgs...)> && InCallback)
```

AST · строки 35–66

```
37 Объявляет — TSharedPtr<TMulticastDelegateAdapter<ComponentType, DelegateType, LambdaRet, LambdaArgs...>> SharedAnchor = this->AsShared();
40 Записывает в Callback значение [this, InCallback = MoveTemp(InCallback)](LambdaArgs... Args) { return InCallback(Forward<LambdaArgs>(Args)...); }
45 Записывает в Handle значение Delegate.AddLambda([this, SharedAnchor](LambdaArgs... Args) mutable { bool bUnbind = true; if(Parent.IsValid()) { if constexpr (std::is_void_v<LambdaRet>) { Callback(Forward<LambdaArgs>(Args)...); } else { bUnbind = Callback(Forward<LambdaArgs>(Args)...); } } if (bUnbind) { // Calling remove will invalidate the closure data and destruct SharedAnchor. Delegate.Remove(Handle); } })
```

<a id="sym-549130"></a>

## UE::Online::TMulticastDelegateAdapter::SetupDelegate::__anone00fa7270102

Plugins/Online/OnlineServicesOSSAdapter/Source/Public/Online/MulticastAdapter.h, строка 41 · function

```
UE::Online::TMulticastDelegateAdapter::SetupDelegate::__anone00fa7270102(LambdaArgs... Args)
```

Лямбда AST · строки 41–43

```
40 Захват лямбды — [this, InCallback = MoveTemp(InCallback)]
42 Возвращает InCallback(Forward<LambdaArgs>(Args)...)
```

<a id="sym-549131"></a>

## UE::Online::TMulticastDelegateAdapter::SetupDelegate::__anone00fa7270202

Plugins/Online/OnlineServicesOSSAdapter/Source/Public/Online/MulticastAdapter.h, строка 46 · function

```
UE::Online::TMulticastDelegateAdapter::SetupDelegate::__anone00fa7270202(LambdaArgs... Args)
```

Лямбда AST · строки 46–65

```
45 Захват лямбды — [this, SharedAnchor]
47 Объявляет — bool bUnbind = true;
48 Если (Parent.IsValid())
50   Если (std::is_void_v<LambdaRet>)
52     Вызывает Callback(Forward<LambdaArgs>(Args)...)
54   Иначе
56     Записывает в bUnbind значение Callback(Forward<LambdaArgs>(Args)...)
60 Если (bUnbind)
63   Вызывает Delegate.Remove(Handle)
```

<a id="sym-549132"></a>

## UE::Online::TMulticastDelegateAdapter::GetHandle

Plugins/Online/OnlineServicesOSSAdapter/Source/Public/Online/MulticastAdapter.h, строка 68 · function

```
FDelegateHandle UE::Online::TMulticastDelegateAdapter::GetHandle()
```

AST · строки 68–71

```
70 Возвращает Handle
```

<a id="sym-549133"></a>

## UE::Online::TMulticastDelegateAdapter::AsWeak

Plugins/Online/OnlineServicesOSSAdapter/Source/Public/Online/MulticastAdapter.h, строка 73 · function

```
TWeakPtr<TMulticastDelegateAdapter<ComponentType,DelegateType,LambdaRet,LambdaArgs...>> UE::Online::TMulticastDelegateAdapter::AsWeak()
```

AST · строки 73–76

```
75 Возвращает TWeakPtr<TMulticastDelegateAdapter<ComponentType, DelegateType, LambdaRet, LambdaArgs...>>(this->AsShared())
```

<a id="sym-549134"></a>

## UE::Online::Private::TMAConverterHelper2::GetUniqueFn

Plugins/Online/OnlineServicesOSSAdapter/Source/Public/Online/MulticastAdapter.h, строка 100 · function

```
TUniqueFunction<TResultType (ParamTypes...)> UE::Online::Private::TMAConverterHelper2::GetUniqueFn(CallableObject && Callable)
```

AST · строки 100–103

```
102 Возвращает TUniqueFunction<TResultType(ParamTypes...)>(MoveTemp(Callable))
```

<a id="sym-549135"></a>

## UE::Online::Private::TMAConverterHelper2::Construct

Plugins/Online/OnlineServicesOSSAdapter/Source/Public/Online/MulticastAdapter.h, строка 106 · function

```
TSharedPtr<TMulticastDelegateAdapter<ComponentType,DelegateType,TResultType,ParamTypes...>> UE::Online::Private::TMAConverterHelper2::Construct(TSharedRef<ComponentType> Interface,DelegateType & InDelegate,CallableObject && InCallback)
```

AST · строки 106–111

```
108 Объявляет — TSharedPtr<TMulticastDelegateAdapter<ComponentType, DelegateType, TResultType, ParamTypes...>> Adapter = MakeShared<TMulticastDelegateAdapter<ComponentType, DelegateType, TResultType, ParamTypes...>>(Interface, InDelegate);
109 Вызывает Adapter->SetupDelegate(GetUniqueFn(MoveTemp(InCallback)))
110 Возвращает Adapter
```

<a id="sym-549136"></a>

## UE::Online::MakeMulticastAdapter

Plugins/Online/OnlineServicesOSSAdapter/Source/Public/Online/MulticastAdapter.h, строка 146 · function

```
auto UE::Online::MakeMulticastAdapter(TSharedRef<ComponentType> Interface,DelegateType & InDelegate,Callback && InCallback)
```

AST · строки 146–149

```
148 Возвращает Private::TMAConverter<Callback>().Construct(Interface, InDelegate, MoveTemp(InCallback))
```

<a id="sym-549137"></a>

## UE::Online::MakeMulticastAdapter

Plugins/Online/OnlineServicesOSSAdapter/Source/Public/Online/MulticastAdapter.h, строка 152 · function

```
auto UE::Online::MakeMulticastAdapter(TSharedPtr<ComponentType> Interface,DelegateType & InDelegate,Callback && InCallback)
```

AST · строки 152–156

```
154 Вызывает checkf(Interface.IsValid(), TEXT("Must pass in a valid interface to MakeDelegateAdapter!"))
155 Возвращает Private::TMAConverter<Callback>().Construct(Interface.ToSharedRef(), InDelegate, MoveTemp(InCallback))
```

<a id="sym-549138"></a>

## UE::Online::MakeMulticastAdapter

Plugins/Online/OnlineServicesOSSAdapter/Source/Public/Online/MulticastAdapter.h, строка 159 · function

```
auto UE::Online::MakeMulticastAdapter(ComponentType * Interface,DelegateType & InDelegate,Callback && InCallback)
```

AST · строки 159–162

```
161 Возвращает Private::TMAConverter<Callback>().Construct(Interface->AsShared(), InDelegate, MoveTemp(InCallback))
```

<a id="sym-549139"></a>

## UE::Online::TOnlineUniqueNetIdRegistry::TOnlineUniqueNetIdRegistry

Plugins/Online/OnlineServicesOSSAdapter/Source/Public/Online/OnlineIdOSSAdapter.h, строка 18 · function

```
UE::Online::TOnlineUniqueNetIdRegistry::TOnlineUniqueNetIdRegistry(EOnlineServices InOnlineServicesType)
```

AST · строки 18–21

```
19 Инициализирует — : OnlineServicesType(InOnlineServicesType)
20 Пустое тело функции.
```

<a id="sym-549140"></a>

## UE::Online::TOnlineUniqueNetIdRegistry::~TOnlineUniqueNetIdRegistry

Plugins/Online/OnlineServicesOSSAdapter/Source/Public/Online/OnlineIdOSSAdapter.h, строка 23 · prototype

```
UE::Online::TOnlineUniqueNetIdRegistry::~TOnlineUniqueNetIdRegistry()
```

Явное объявление · строки 23–23

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-549141"></a>

## UE::Online::TOnlineUniqueNetIdRegistry::FindOrAddHandle

Plugins/Online/OnlineServicesOSSAdapter/Source/Public/Online/OnlineIdOSSAdapter.h, строка 25 · function

```
TOnlineId<IdType> UE::Online::TOnlineUniqueNetIdRegistry::FindOrAddHandle(const FUniqueNetIdRef & IdValue)
```

AST · строки 25–60

```
27 Объявляет — TOnlineId<IdType> OnlineId;
28 Если (!ensure(IdValue->IsValid()))
30   Возвращает OnlineId
35 Объявляет — UE::TReadScopeLock ReadLock(Lock);
36 Если (const uint32* FoundHandle = IdValueToHandleMap.Find(IdValue))
38   Записывает в OnlineId значение TOnlineId<IdType>(OnlineServicesType, *FoundHandle)
42 Если (!OnlineId.IsValid())
45   Объявляет — UE::TWriteScopeLock WriteLock(Lock);
46   Если (const uint32* FoundHandle = IdValueToHandleMap.Find(IdValue))
48     Записывает в OnlineId значение TOnlineId<IdType>(OnlineServicesType, *FoundHandle)
51   Если (!OnlineId.IsValid())
53     Вызывает IdValues.Emplace(IdValue)
54     Записывает в OnlineId значение TOnlineId<IdType>(OnlineServicesType, IdValues.Num())
55     Вызывает IdValueToHandleMap.Emplace(IdValue, OnlineId.GetHandle())
59 Возвращает OnlineId
```

<a id="sym-549142"></a>

## UE::Online::TOnlineUniqueNetIdRegistry::GetIdValue

Plugins/Online/OnlineServicesOSSAdapter/Source/Public/Online/OnlineIdOSSAdapter.h, строка 63 · function

```
FUniqueNetIdPtr UE::Online::TOnlineUniqueNetIdRegistry::GetIdValue(const TOnlineId<IdType> OnlineId) const
```

AST · строки 63–74

```
65 Если (OnlineId.GetOnlineServicesType() == OnlineServicesType && OnlineId.IsValid())
67   Объявляет — UE::TReadScopeLock ReadLock(Lock);
68   Если (IdValues.IsValidIndex(OnlineId.GetHandle() - 1))
70     Возвращает IdValues[OnlineId.GetHandle() - 1]
73 Возвращает FUniqueNetIdPtr()
```

<a id="sym-549143"></a>

## UE::Online::TOnlineUniqueNetIdRegistry::GetIdValueChecked

Plugins/Online/OnlineServicesOSSAdapter/Source/Public/Online/OnlineIdOSSAdapter.h, строка 76 · function

```
FUniqueNetIdRef UE::Online::TOnlineUniqueNetIdRegistry::GetIdValueChecked(const TOnlineId<IdType> OnlineId) const
```

AST · строки 76–79

```
78 Возвращает GetIdValue(OnlineId).ToSharedRef()
```

<a id="sym-549144"></a>

## UE::Online::TOnlineUniqueNetIdRegistry::IsHandleExpired

Plugins/Online/OnlineServicesOSSAdapter/Source/Public/Online/OnlineIdOSSAdapter.h, строка 81 · function

```
bool UE::Online::TOnlineUniqueNetIdRegistry::IsHandleExpired(const FOnlineSessionId & InSessionId) const
```

AST · строки 81–84

```
83 Возвращает GetIdValue(InSessionId).IsValid()
```

<a id="sym-549145"></a>

## UE::Online::TOnlineUniqueNetIdRegistry::ToString

Plugins/Online/OnlineServicesOSSAdapter/Source/Public/Online/OnlineIdOSSAdapter.h, строка 87 · function

```
FString UE::Online::TOnlineUniqueNetIdRegistry::ToString(const TOnlineId<IdType> & OnlineId) const
```

AST · строки 87–91

```
89 Объявляет — FUniqueNetIdPtr IdValue = GetIdValue(OnlineId);
90 Возвращает IdValue ? IdValue->ToString() : TEXT("invalid_id")
```

<a id="sym-549146"></a>

## UE::Online::TOnlineUniqueNetIdRegistry::ToLogString

Plugins/Online/OnlineServicesOSSAdapter/Source/Public/Online/OnlineIdOSSAdapter.h, строка 93 · function

```
FString UE::Online::TOnlineUniqueNetIdRegistry::ToLogString(const TOnlineId<IdType> & OnlineId) const
```

AST · строки 93–97

```
95 Объявляет — FUniqueNetIdPtr IdValue = GetIdValue(OnlineId);
96 Возвращает IdValue ? IdValue->ToDebugString() : TEXT("invalid_id")
```

<a id="sym-549147"></a>

## UE::Online::TOnlineUniqueNetIdRegistry::ToReplicationData

Plugins/Online/OnlineServicesOSSAdapter/Source/Public/Online/OnlineIdOSSAdapter.h, строка 99 · function

```
TArray<uint8> UE::Online::TOnlineUniqueNetIdRegistry::ToReplicationData(const TOnlineId<IdType> & OnlineId) const
```

AST · строки 99–103

```
102 Возвращает TArray<uint8>() = { 0 }
```

<a id="sym-549148"></a>

## UE::Online::TOnlineUniqueNetIdRegistry::FromReplicationData

Plugins/Online/OnlineServicesOSSAdapter/Source/Public/Online/OnlineIdOSSAdapter.h, строка 105 · function

```
TOnlineId<IdType> UE::Online::TOnlineUniqueNetIdRegistry::FromReplicationData(const TArray<uint8> & OnlineId)
```

AST · строки 105–108

```
107 Возвращает TOnlineId<IdType>()
```

<a id="sym-549149"></a>

## UE::Online::TOnlineUniqueNetIdRegistry::FromStringData

Plugins/Online/OnlineServicesOSSAdapter/Source/Public/Online/OnlineIdOSSAdapter.h, строка 110 · function

```
TOnlineId<IdType> UE::Online::TOnlineUniqueNetIdRegistry::FromStringData(const FString & StringData)
```

AST · строки 110–113

```
112 Возвращает TOnlineId<IdType>()
```

<a id="sym-549150"></a>

## UE::Online::FOnlineServicesOSSAdapter::FOnlineServicesOSSAdapter

Plugins/Online/OnlineServicesOSSAdapter/Source/Public/Online/OnlineServicesOSSAdapter.h, строка 20 · prototype

```
UE_API UE::Online::FOnlineServicesOSSAdapter::FOnlineServicesOSSAdapter(EOnlineServices InServicesType,const FString & InServiceConfigName,FName InInstanceName,IOnlineSubsystem * InSubsystem)
```

[Разбор связанной реализации](symbols-0549.md#sym-548867)

<a id="sym-549151"></a>

## UE::Online::FOnlineServicesOSSAdapter::RegisterComponents

Plugins/Online/OnlineServicesOSSAdapter/Source/Public/Online/OnlineServicesOSSAdapter.h, строка 22 · prototype

```
UE_API void UE::Online::FOnlineServicesOSSAdapter::RegisterComponents()
```

[Разбор связанной реализации](symbols-0549.md#sym-548868)

<a id="sym-549152"></a>

## UE::Online::FOnlineServicesOSSAdapter::Initialize

Plugins/Online/OnlineServicesOSSAdapter/Source/Public/Online/OnlineServicesOSSAdapter.h, строка 23 · prototype

```
UE_API void UE::Online::FOnlineServicesOSSAdapter::Initialize()
```

[Разбор связанной реализации](symbols-0549.md#sym-548869)

<a id="sym-549153"></a>

## UE::Online::FOnlineServicesOSSAdapter::GetServicesProvider

Plugins/Online/OnlineServicesOSSAdapter/Source/Public/Online/OnlineServicesOSSAdapter.h, строка 24 · function

```
EOnlineServices UE::Online::FOnlineServicesOSSAdapter::GetServicesProvider() const
```

AST · строки 24–24

```
24 Возвращает ServicesType
```

<a id="sym-549154"></a>

## UE::Online::FOnlineServicesOSSAdapter::GetResolvedConnectString

Plugins/Online/OnlineServicesOSSAdapter/Source/Public/Online/OnlineServicesOSSAdapter.h, строка 25 · prototype

```
UE_API TOnlineResult<FGetResolvedConnectString> UE::Online::FOnlineServicesOSSAdapter::GetResolvedConnectString(FGetResolvedConnectString::Params && Params)
```

[Разбор связанной реализации](symbols-0549.md#sym-548870)

<a id="sym-549155"></a>

## UE::Online::FOnlineServicesOSSAdapter::GetSubsystem

Plugins/Online/OnlineServicesOSSAdapter/Source/Public/Online/OnlineServicesOSSAdapter.h, строка 27 · function

```
IOnlineSubsystem & UE::Online::FOnlineServicesOSSAdapter::GetSubsystem() const
```

Границы Ctags · строки 27–27

```
27 Возвращает *Subsystem
```

<a id="sym-549156"></a>

## UE::Online::FOnlineServicesOSSAdapter::GetAccountIdRegistry

Plugins/Online/OnlineServicesOSSAdapter/Source/Public/Online/OnlineServicesOSSAdapter.h, строка 28 · function

```
FOnlineAccountIdRegistryOSSAdapter & UE::Online::FOnlineServicesOSSAdapter::GetAccountIdRegistry() const
```

Границы Ctags · строки 28–28

```
28 Возвращает *AccountIdRegistry
```

<a id="sym-549157"></a>

## UE::Online::FOnlineServicesOSSAdapter::GetAccountIdRegistry

Plugins/Online/OnlineServicesOSSAdapter/Source/Public/Online/OnlineServicesOSSAdapter.h, строка 29 · function

```
FOnlineAccountIdRegistryOSSAdapter & UE::Online::FOnlineServicesOSSAdapter::GetAccountIdRegistry()
```

Границы Ctags · строки 29–29

```
29 Возвращает *AccountIdRegistry
```

<a id="sym-549158"></a>

## UE::Online::FOnlineServicesOSSAdapterModule::StartupModule

Plugins/Online/OnlineServicesOSSAdapter/Source/Public/Online/OnlineServicesOSSAdapterModule.h, строка 15 · prototype

```
void UE::Online::FOnlineServicesOSSAdapterModule::StartupModule()
```

[Разбор связанной реализации](symbols-0549.md#sym-548874)

<a id="sym-549159"></a>

## UE::Online::FOnlineServicesOSSAdapterModule::ShutdownModule

Plugins/Online/OnlineServicesOSSAdapter/Source/Public/Online/OnlineServicesOSSAdapterModule.h, строка 16 · prototype

```
void UE::Online::FOnlineServicesOSSAdapterModule::ShutdownModule()
```

[Разбор связанной реализации](symbols-0549.md#sym-548875)

<a id="sym-549160"></a>

## UE::Online::FOnlineServicesOSSAdapterModule::GetAllAdapters

Plugins/Online/OnlineServicesOSSAdapter/Source/Public/Online/OnlineServicesOSSAdapterModule.h, строка 23 · prototype

```
void UE::Online::FOnlineServicesOSSAdapterModule::GetAllAdapters(TArray<TSharedPtr<FOnlineServicesOSSAdapter>> & OutOSSAdapters)
```

[Разбор связанной реализации](symbols-0549.md#sym-548876)

Комментарий исходника

```
Get list of all instantiated OnlineServicesAdapter

@param OutOSSAdapters Array of online services adapters to fill
```

<a id="sym-549161"></a>

## UE::Online::FOnlineServicesOSSAdapterModule::RegisterOSSAdapter

Plugins/Online/OnlineServicesOSSAdapter/Source/Public/Online/OnlineServicesOSSAdapterModule.h, строка 30 · prototype

```
void UE::Online::FOnlineServicesOSSAdapterModule::RegisterOSSAdapter(const TSharedPtr<FOnlineServicesOSSAdapter> OnlineServicesOSSAdapter)
```

[Разбор связанной реализации](symbols-0549.md#sym-548877)

Комментарий исходника

```
Register a new OnlineServicesAdapter to keep track of it

@param OnlineServicesOSSAdapter Online service adapter to track
```

<a id="sym-549162"></a>

## UE::Online::FOnlineServicesOSSAdapterModule::OnSubsystemPreReload

Plugins/Online/OnlineServicesOSSAdapter/Source/Public/Online/OnlineServicesOSSAdapterModule.h, строка 33 · prototype

```
void UE::Online::FOnlineServicesOSSAdapterModule::OnSubsystemPreReload(IOnlineSubsystem * OnlineSubsystem)
```

[Разбор связанной реализации](symbols-0549.md#sym-548878)

<a id="sym-549163"></a>

## UE::Online::FPresenceOSSAdapter::PostInitialize

Plugins/Online/OnlineServicesOSSAdapter/Source/Public/Online/PresenceOSSAdapter.h, строка 23 · prototype

```
void UE::Online::FPresenceOSSAdapter::PostInitialize()
```

[Разбор связанной реализации](symbols-0549.md#sym-548887)

Комментарий исходника

```
IOnlineComponent
```

<a id="sym-549164"></a>

## UE::Online::FPresenceOSSAdapter::PreShutdown

Plugins/Online/OnlineServicesOSSAdapter/Source/Public/Online/PresenceOSSAdapter.h, строка 24 · prototype

```
void UE::Online::FPresenceOSSAdapter::PreShutdown()
```

[Разбор связанной реализации](symbols-0549.md#sym-548888)

<a id="sym-549165"></a>

## UE::Online::FPresenceOSSAdapter::QueryPresence

Plugins/Online/OnlineServicesOSSAdapter/Source/Public/Online/PresenceOSSAdapter.h, строка 27 · prototype

```
TOnlineAsyncOpHandle<FQueryPresence> UE::Online::FPresenceOSSAdapter::QueryPresence(FQueryPresence::Params && Params)
```

[Разбор связанной реализации](symbols-0549.md#sym-548889)

Комментарий исходника

```
IPresence
```

<a id="sym-549166"></a>

## UE::Online::FPresenceOSSAdapter::BatchQueryPresence

Plugins/Online/OnlineServicesOSSAdapter/Source/Public/Online/PresenceOSSAdapter.h, строка 28 · prototype

```
TOnlineAsyncOpHandle<FBatchQueryPresence> UE::Online::FPresenceOSSAdapter::BatchQueryPresence(FBatchQueryPresence::Params && Params)
```

[Разбор связанной реализации](symbols-0549.md#sym-548892)

<a id="sym-549167"></a>

## UE::Online::FPresenceOSSAdapter::GetCachedPresence

Plugins/Online/OnlineServicesOSSAdapter/Source/Public/Online/PresenceOSSAdapter.h, строка 29 · prototype

```
TOnlineResult<FGetCachedPresence> UE::Online::FPresenceOSSAdapter::GetCachedPresence(FGetCachedPresence::Params && Params)
```

[Разбор связанной реализации](symbols-0549.md#sym-548895)

<a id="sym-549168"></a>

## UE::Online::FPresenceOSSAdapter::UpdatePresence

Plugins/Online/OnlineServicesOSSAdapter/Source/Public/Online/PresenceOSSAdapter.h, строка 30 · prototype

```
TOnlineAsyncOpHandle<FUpdatePresence> UE::Online::FPresenceOSSAdapter::UpdatePresence(FUpdatePresence::Params && Params)
```

[Разбор связанной реализации](symbols-0549.md#sym-548896)

<a id="sym-549169"></a>

## UE::Online::FPresenceOSSAdapter::PartialUpdatePresence

Plugins/Online/OnlineServicesOSSAdapter/Source/Public/Online/PresenceOSSAdapter.h, строка 31 · prototype

```
TOnlineAsyncOpHandle<FPartialUpdatePresence> UE::Online::FPresenceOSSAdapter::PartialUpdatePresence(FPartialUpdatePresence::Params && Params)
```

[Разбор связанной реализации](symbols-0549.md#sym-548899)

<a id="sym-549170"></a>

## UE::Online::FPresenceOSSAdapter::GetUniqueNetId

Plugins/Online/OnlineServicesOSSAdapter/Source/Public/Online/PresenceOSSAdapter.h, строка 33 · prototype

```
FUniqueNetIdRef UE::Online::FPresenceOSSAdapter::GetUniqueNetId(FAccountId AccountId) const
```

Реализация для этой записи пока не установлена.

<a id="sym-549171"></a>

## UE::Online::FPresenceOSSAdapter::GetLocalUserNum

Plugins/Online/OnlineServicesOSSAdapter/Source/Public/Online/PresenceOSSAdapter.h, строка 34 · prototype

```
int32 UE::Online::FPresenceOSSAdapter::GetLocalUserNum(FAccountId AccountId) const
```

Реализация для этой записи пока не установлена.

<a id="sym-549172"></a>

## UE::Online::FPresenceOSSAdapter::StatusV1toV2

Plugins/Online/OnlineServicesOSSAdapter/Source/Public/Online/PresenceOSSAdapter.h, строка 36 · prototype

```
EUserPresenceStatus UE::Online::FPresenceOSSAdapter::StatusV1toV2(EOnlinePresenceState::Type Status)
```

[Разбор связанной реализации](symbols-0549.md#sym-548880)

<a id="sym-549173"></a>

## UE::Online::FPresenceOSSAdapter::StatusV2toV1

Plugins/Online/OnlineServicesOSSAdapter/Source/Public/Online/PresenceOSSAdapter.h, строка 37 · prototype

```
EOnlinePresenceState::Type UE::Online::FPresenceOSSAdapter::StatusV2toV1(EUserPresenceStatus Status)
```

[Разбор связанной реализации](symbols-0549.md#sym-548881)

<a id="sym-549174"></a>

## UE::Online::FPresenceOSSAdapter::PresenceV1toV2

Plugins/Online/OnlineServicesOSSAdapter/Source/Public/Online/PresenceOSSAdapter.h, строка 43 · prototype

```
TSharedRef<FUserPresence> UE::Online::FPresenceOSSAdapter::PresenceV1toV2(FAccountId Accountid,FOnlineUserPresence & Presence)
```

[Разбор связанной реализации](symbols-0549.md#sym-548885)

<a id="sym-549175"></a>

## UE::Online::FPresenceOSSAdapter::PresenceV2toV1

Plugins/Online/OnlineServicesOSSAdapter/Source/Public/Online/PresenceOSSAdapter.h, строка 44 · prototype

```
TSharedRef<FOnlineUserPresence> UE::Online::FPresenceOSSAdapter::PresenceV2toV1(FUserPresence & Presence)
```

[Разбор связанной реализации](symbols-0549.md#sym-548886)

<a id="sym-549176"></a>

## UE::Online::FPrivilegesOSSAdapter::PostInitialize

Plugins/Online/OnlineServicesOSSAdapter/Source/Public/Online/PrivilegesOSSAdapter.h, строка 20 · prototype

```
void UE::Online::FPrivilegesOSSAdapter::PostInitialize()
```

[Разбор связанной реализации](symbols-0549.md#sym-548902)

Комментарий исходника

```
TOnlineComponent
```

<a id="sym-549177"></a>

## UE::Online::FPrivilegesOSSAdapter::PreShutdown

Plugins/Online/OnlineServicesOSSAdapter/Source/Public/Online/PrivilegesOSSAdapter.h, строка 21 · prototype

```
void UE::Online::FPrivilegesOSSAdapter::PreShutdown()
```

[Разбор связанной реализации](symbols-0549.md#sym-548903)

<a id="sym-549178"></a>

## UE::Online::FPrivilegesOSSAdapter::QueryUserPrivilege

Plugins/Online/OnlineServicesOSSAdapter/Source/Public/Online/PrivilegesOSSAdapter.h, строка 24 · prototype

```
TOnlineAsyncOpHandle<FQueryUserPrivilege> UE::Online::FPrivilegesOSSAdapter::QueryUserPrivilege(FQueryUserPrivilege::Params && Params)
```

[Разбор связанной реализации](symbols-0549.md#sym-548904)

Комментарий исходника

```
IPermission
```

<a id="sym-549179"></a>

## UE::Online::FPrivilegesOSSAdapter::GetIdentityInterface

Plugins/Online/OnlineServicesOSSAdapter/Source/Public/Online/PrivilegesOSSAdapter.h, строка 27 · prototype

```
IOnlineIdentityPtr UE::Online::FPrivilegesOSSAdapter::GetIdentityInterface() const
```

[Разбор связанной реализации](symbols-0549.md#sym-548907)

<a id="sym-549180"></a>

## UE::Online::FSessionOSSAdapter::FSessionOSSAdapter

Plugins/Online/OnlineServicesOSSAdapter/Source/Public/Online/SessionsOSSAdapter.h, строка 39 · prototype

```
UE::Online::FSessionOSSAdapter::FSessionOSSAdapter()
```

Явное объявление · строки 39–39

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-549181"></a>

## UE::Online::FSessionOSSAdapter::FSessionOSSAdapter

Plugins/Online/OnlineServicesOSSAdapter/Source/Public/Online/SessionsOSSAdapter.h, строка 40 · prototype

```
UE::Online::FSessionOSSAdapter::FSessionOSSAdapter(const FSessionOSSAdapter & InSession)
```

Явное объявление · строки 40–40

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-549182"></a>

## UE::Online::FSessionOSSAdapter::FSessionOSSAdapter

Plugins/Online/OnlineServicesOSSAdapter/Source/Public/Online/SessionsOSSAdapter.h, строка 41 · prototype

```
UE::Online::FSessionOSSAdapter::FSessionOSSAdapter(const FOnlineSession & InSession,const FOnlineSessionId & InSessionId)
```

[Разбор связанной реализации](symbols-0549.md#sym-548917)

<a id="sym-549183"></a>

## UE::Online::FSessionOSSAdapter::Cast

Plugins/Online/OnlineServicesOSSAdapter/Source/Public/Online/SessionsOSSAdapter.h, строка 43 · prototype

```
const FSessionOSSAdapter & UE::Online::FSessionOSSAdapter::Cast(const ISession & InSession)
```

[Разбор связанной реализации](symbols-0549.md#sym-548918)

<a id="sym-549184"></a>

## UE::Online::FSessionOSSAdapter::GetV1Session

Plugins/Online/OnlineServicesOSSAdapter/Source/Public/Online/SessionsOSSAdapter.h, строка 45 · prototype

```
const FOnlineSession & UE::Online::FSessionOSSAdapter::GetV1Session() const
```

[Разбор связанной реализации](symbols-0549.md#sym-548919)

<a id="sym-549185"></a>

## UE::Online::FSessionOSSAdapter::DumpState

Plugins/Online/OnlineServicesOSSAdapter/Source/Public/Online/SessionsOSSAdapter.h, строка 47 · prototype

```
void UE::Online::FSessionOSSAdapter::DumpState() const
```

[Разбор связанной реализации](symbols-0549.md#sym-548920)

<a id="sym-549186"></a>

## UE::Online::FSessionsOSSAdapter::FSessionsOSSAdapter

Plugins/Online/OnlineServicesOSSAdapter/Source/Public/Online/SessionsOSSAdapter.h, строка 60 · prototype

```
UE::Online::FSessionsOSSAdapter::FSessionsOSSAdapter(FOnlineServicesOSSAdapter & InOwningSubsystem)
```

[Разбор связанной реализации](symbols-0549.md#sym-548921)

<a id="sym-549187"></a>

## UE::Online::FSessionsOSSAdapter::~FSessionsOSSAdapter

Plugins/Online/OnlineServicesOSSAdapter/Source/Public/Online/SessionsOSSAdapter.h, строка 61 · prototype

```
UE::Online::FSessionsOSSAdapter::~FSessionsOSSAdapter()
```

Явное объявление · строки 61–61

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-549188"></a>

## UE::Online::FSessionsOSSAdapter::Initialize

Plugins/Online/OnlineServicesOSSAdapter/Source/Public/Online/SessionsOSSAdapter.h, строка 64 · prototype

```
void UE::Online::FSessionsOSSAdapter::Initialize()
```

[Разбор связанной реализации](symbols-0549.md#sym-548922)

Комментарий исходника

```
IOnlineComponent
```

<a id="sym-549189"></a>

## UE::Online::FSessionsOSSAdapter::Shutdown

Plugins/Online/OnlineServicesOSSAdapter/Source/Public/Online/SessionsOSSAdapter.h, строка 65 · prototype

```
void UE::Online::FSessionsOSSAdapter::Shutdown()
```

[Разбор связанной реализации](symbols-0549.md#sym-548928)

<a id="sym-549190"></a>

## UE::Online::FSessionsOSSAdapter::CreateSessionImpl

Plugins/Online/OnlineServicesOSSAdapter/Source/Public/Online/SessionsOSSAdapter.h, строка 68 · prototype

```
TFuture<TOnlineResult<FCreateSession>> UE::Online::FSessionsOSSAdapter::CreateSessionImpl(const FCreateSession::Params & Params)
```

[Разбор связанной реализации](symbols-0549.md#sym-548929)

Комментарий исходника

```
FSessionsCommon
```

<a id="sym-549191"></a>

## UE::Online::FSessionsOSSAdapter::UpdateSessionSettingsImpl

Plugins/Online/OnlineServicesOSSAdapter/Source/Public/Online/SessionsOSSAdapter.h, строка 69 · prototype

```
TFuture<TOnlineResult<FUpdateSessionSettings>> UE::Online::FSessionsOSSAdapter::UpdateSessionSettingsImpl(const FUpdateSessionSettings::Params & Params)
```

[Разбор связанной реализации](symbols-0549.md#sym-548931)

<a id="sym-549192"></a>

## UE::Online::FSessionsOSSAdapter::LeaveSessionImpl

Plugins/Online/OnlineServicesOSSAdapter/Source/Public/Online/SessionsOSSAdapter.h, строка 70 · prototype

```
TFuture<TOnlineResult<FLeaveSession>> UE::Online::FSessionsOSSAdapter::LeaveSessionImpl(const FLeaveSession::Params & Params)
```

[Разбор связанной реализации](symbols-0549.md#sym-548933)

<a id="sym-549193"></a>

## UE::Online::FSessionsOSSAdapter::FindSessionsImpl

Plugins/Online/OnlineServicesOSSAdapter/Source/Public/Online/SessionsOSSAdapter.h, строка 71 · prototype

```
TFuture<TOnlineResult<FFindSessions>> UE::Online::FSessionsOSSAdapter::FindSessionsImpl(const FFindSessions::Params & Params)
```

[Разбор связанной реализации](symbols-0549.md#sym-548935)

<a id="sym-549194"></a>

## UE::Online::FSessionsOSSAdapter::StartMatchmakingImpl

Plugins/Online/OnlineServicesOSSAdapter/Source/Public/Online/SessionsOSSAdapter.h, строка 72 · prototype

```
TFuture<TOnlineResult<FStartMatchmaking>> UE::Online::FSessionsOSSAdapter::StartMatchmakingImpl(const FStartMatchmaking::Params & Params)
```

[Разбор связанной реализации](symbols-0549.md#sym-548941)

<a id="sym-549195"></a>

## UE::Online::FSessionsOSSAdapter::JoinSessionImpl

Plugins/Online/OnlineServicesOSSAdapter/Source/Public/Online/SessionsOSSAdapter.h, строка 73 · prototype

```
TFuture<TOnlineResult<FJoinSession>> UE::Online::FSessionsOSSAdapter::JoinSessionImpl(const FJoinSession::Params & Params)
```

[Разбор связанной реализации](symbols-0549.md#sym-548943)

<a id="sym-549196"></a>

## UE::Online::FSessionsOSSAdapter::AddSessionMemberImpl

Plugins/Online/OnlineServicesOSSAdapter/Source/Public/Online/SessionsOSSAdapter.h, строка 74 · prototype

```
TFuture<TOnlineResult<FAddSessionMember>> UE::Online::FSessionsOSSAdapter::AddSessionMemberImpl(const FAddSessionMember::Params & Params)
```

[Разбор связанной реализации](symbols-0549.md#sym-548946)

<a id="sym-549197"></a>

## UE::Online::FSessionsOSSAdapter::RemoveSessionMemberImpl

Plugins/Online/OnlineServicesOSSAdapter/Source/Public/Online/SessionsOSSAdapter.h, строка 75 · prototype

```
TFuture<TOnlineResult<FRemoveSessionMember>> UE::Online::FSessionsOSSAdapter::RemoveSessionMemberImpl(const FRemoveSessionMember::Params & Params)
```

[Разбор связанной реализации](symbols-0549.md#sym-548948)

<a id="sym-549198"></a>

## UE::Online::FSessionsOSSAdapter::SendSessionInviteImpl

Plugins/Online/OnlineServicesOSSAdapter/Source/Public/Online/SessionsOSSAdapter.h, строка 76 · prototype

```
TFuture<TOnlineResult<FSendSessionInvite>> UE::Online::FSessionsOSSAdapter::SendSessionInviteImpl(const FSendSessionInvite::Params & Params)
```

[Разбор связанной реализации](symbols-0549.md#sym-548950)

<a id="sym-549199"></a>

## UE::Online::FSessionsOSSAdapter::GetResolvedConnectString

Plugins/Online/OnlineServicesOSSAdapter/Source/Public/Online/SessionsOSSAdapter.h, строка 78 · prototype

```
TOnlineResult<FGetResolvedConnectString> UE::Online::FSessionsOSSAdapter::GetResolvedConnectString(const FGetResolvedConnectString::Params & Params)
```

[Разбор связанной реализации](symbols-0549.md#sym-548952)

<a id="sym-549200"></a>

## UE::Online::FSessionsOSSAdapter::CheckState

Plugins/Online/OnlineServicesOSSAdapter/Source/Public/Online/SessionsOSSAdapter.h, строка 81 · prototype

```
TOptional<FOnlineError> UE::Online::FSessionsOSSAdapter::CheckState(const FFindSessions::Params & Params) const
```

[Разбор связанной реализации](symbols-0549.md#sym-548940)

<a id="sym-549201"></a>

## UE::Online::FSessionsOSSAdapter::CheckState

Plugins/Online/OnlineServicesOSSAdapter/Source/Public/Online/SessionsOSSAdapter.h, строка 82 · prototype

```
TOptional<FOnlineError> UE::Online::FSessionsOSSAdapter::CheckState(const FJoinSession::Params & Params) const
```

[Разбор связанной реализации](symbols-0549.md#sym-548945)

<a id="sym-549202"></a>

## UE::Online::FSessionsOSSAdapter::CheckState

Plugins/Online/OnlineServicesOSSAdapter/Source/Public/Online/SessionsOSSAdapter.h, строка 83 · prototype

```
TOptional<FOnlineError> UE::Online::FSessionsOSSAdapter::CheckState(const FSendSessionInvite::Params & Params) const
```

[Разбор связанной реализации](symbols-0549.md#sym-548951)

<a id="sym-549203"></a>

## UE::Online::FSessionsOSSAdapter::UpdateV2Session

Plugins/Online/OnlineServicesOSSAdapter/Source/Public/Online/SessionsOSSAdapter.h, строка 87 · prototype

```
bool UE::Online::FSessionsOSSAdapter::UpdateV2Session(const FName & SessionName)
```

[Разбор связанной реализации](symbols-0549.md#sym-548953)

Комментарий исходника

```
Updates a local session's state by retrieving the equivalent from the OSS
```

<a id="sym-549204"></a>

## UE::Online::FSessionsOSSAdapter::BuildV1SettingsForCreate

Plugins/Online/OnlineServicesOSSAdapter/Source/Public/Online/SessionsOSSAdapter.h, строка 90 · prototype

```
FOnlineSessionSettings UE::Online::FSessionsOSSAdapter::BuildV1SettingsForCreate(const FCreateSession::Params & Params) const
```

[Разбор связанной реализации](symbols-0549.md#sym-548954)

Комментарий исходника

```
Builds a V1 Session Settings data type from V2 session creation parameters
```

<a id="sym-549205"></a>

## UE::Online::FSessionsOSSAdapter::BuildV1SettingsForUpdate

Plugins/Online/OnlineServicesOSSAdapter/Source/Public/Online/SessionsOSSAdapter.h, строка 92 · prototype

```
FOnlineSessionSettings UE::Online::FSessionsOSSAdapter::BuildV1SettingsForUpdate(const FAccountId & LocalAccountId,const TSharedRef<ISession> & Session,const FSessionSettings & SessionSettings) const
```

[Разбор связанной реализации](symbols-0549.md#sym-548955)

Комментарий исходника

```
Builds a V1 Session Settings data type from V2 session data
```

<a id="sym-549206"></a>

## UE::Online::FSessionsOSSAdapter::WriteV2SessionSettingsFromV1Session

Plugins/Online/OnlineServicesOSSAdapter/Source/Public/Online/SessionsOSSAdapter.h, строка 94 · prototype

```
void UE::Online::FSessionsOSSAdapter::WriteV2SessionSettingsFromV1Session(const FOnlineSession * InSession,TSharedRef<FSessionOSSAdapter> & OutSession) const
```

[Разбор связанной реализации](symbols-0549.md#sym-548956)

Комментарий исходника

```
Writes V1 Session Settings information into the passed V2 equivalent
```

<a id="sym-549207"></a>

## UE::Online::FSessionsOSSAdapter::WriteV2SessionSettingsFromV1NamedSession

Plugins/Online/OnlineServicesOSSAdapter/Source/Public/Online/SessionsOSSAdapter.h, строка 96 · prototype

```
void UE::Online::FSessionsOSSAdapter::WriteV2SessionSettingsFromV1NamedSession(const FNamedOnlineSession * InSession,TSharedRef<FSessionOSSAdapter> & OutSession) const
```

[Разбор связанной реализации](symbols-0549.md#sym-548957)

Комментарий исходника

```
Writes V1 Session Settings information contained in Named session type into the passed V2 equivalent
```

<a id="sym-549208"></a>

## UE::Online::FSessionsOSSAdapter::BuildV1Session

Plugins/Online/OnlineServicesOSSAdapter/Source/Public/Online/SessionsOSSAdapter.h, строка 98 · prototype

```
FOnlineSession UE::Online::FSessionsOSSAdapter::BuildV1Session(const TSharedRef<const ISession> InSession) const
```

[Разбор связанной реализации](symbols-0549.md#sym-548958)

Комментарий исходника

```
Builds a V1 Session data type from a V2 equivalent
```

<a id="sym-549209"></a>

## UE::Online::FSessionsOSSAdapter::BuildV2Session

Plugins/Online/OnlineServicesOSSAdapter/Source/Public/Online/SessionsOSSAdapter.h, строка 100 · prototype

```
TSharedRef<FSessionCommon> UE::Online::FSessionsOSSAdapter::BuildV2Session(const FNamedOnlineSession * InSession) const
```

[Разбор связанной реализации](symbols-0549.md#sym-548959)

Комментарий исходника

```
Builds a V2 Session data type from a V1 equivalent
```

<a id="sym-549210"></a>

## UE::Online::FSessionsOSSAdapter::BuildV2Session

Plugins/Online/OnlineServicesOSSAdapter/Source/Public/Online/SessionsOSSAdapter.h, строка 101 · prototype

```
TSharedRef<FSessionCommon> UE::Online::FSessionsOSSAdapter::BuildV2Session(const FOnlineSession * InSession) const
```

[Разбор связанной реализации](symbols-0549.md#sym-548960)

<a id="sym-549211"></a>

## UE::Online::FSessionsOSSAdapter::BuildV2SessionSearchResults

Plugins/Online/OnlineServicesOSSAdapter/Source/Public/Online/SessionsOSSAdapter.h, строка 103 · prototype

```
TArray<TSharedRef<FSessionCommon>> UE::Online::FSessionsOSSAdapter::BuildV2SessionSearchResults(const TArray<FOnlineSessionSearchResult> & SessionSearchResults) const
```

[Разбор связанной реализации](symbols-0549.md#sym-548961)

Комментарий исходника

```
Builds a V2 Session Search Results array from the passed V1 equivalent types
```

<a id="sym-549212"></a>

## UE::Online::FSessionsOSSAdapter::GetAccountIdAndSessionIdFromNamedSession

Plugins/Online/OnlineServicesOSSAdapter/Source/Public/Online/SessionsOSSAdapter.h, строка 106 · prototype

```
bool UE::Online::FSessionsOSSAdapter::GetAccountIdAndSessionIdFromNamedSession(const FName & SessionName,FAccountId & AccountId,FOnlineSessionId & OnlineSessionId) const
```

[Разбор связанной реализации](symbols-0549.md#sym-548962)

Комментарий исходника

```
Helper to get access to the account id and session id for V1 named sessions
```

<a id="sym-549213"></a>

## UE::Online::FSessionsOSSAdapter::GetV2SessionIdFromV1NamedSession

Plugins/Online/OnlineServicesOSSAdapter/Source/Public/Online/SessionsOSSAdapter.h, строка 108 · prototype

```
bool UE::Online::FSessionsOSSAdapter::GetV2SessionIdFromV1NamedSession(const FName & SessionName,FOnlineSessionId & OnlineSessionId) const
```

[Разбор связанной реализации](symbols-0549.md#sym-548963)

Комментарий исходника

```
Helper to get the V2 session id from a v1 named session
```

<a id="sym-549214"></a>

## UE::Online::FSessionsOSSAdapter::GetV2SessionCreatorFromV1NamedSession

Plugins/Online/OnlineServicesOSSAdapter/Source/Public/Online/SessionsOSSAdapter.h, строка 110 · prototype

```
bool UE::Online::FSessionsOSSAdapter::GetV2SessionCreatorFromV1NamedSession(const FName & SessionName,FAccountId & AccountId) const
```

[Разбор связанной реализации](symbols-0549.md#sym-548964)

Комментарий исходника

```
Helper to get the V2 session creator account id from a v1 named session
```

<a id="sym-549215"></a>

## UE::Online::FSessionsOSSAdapter::GetSessionIdRegistry

Plugins/Online/OnlineServicesOSSAdapter/Source/Public/Online/SessionsOSSAdapter.h, строка 112 · prototype

```
FOnlineSessionIdRegistryOSSAdapter & UE::Online::FSessionsOSSAdapter::GetSessionIdRegistry() const
```

[Разбор связанной реализации](symbols-0549.md#sym-548965)

<a id="sym-549216"></a>

## UE::Online::FSessionsOSSAdapter::GetSessionInviteIdRegistry

Plugins/Online/OnlineServicesOSSAdapter/Source/Public/Online/SessionsOSSAdapter.h, строка 113 · prototype

```
FOnlineSessionInviteIdRegistryOSSAdapter & UE::Online::FSessionsOSSAdapter::GetSessionInviteIdRegistry() const
```

[Разбор связанной реализации](symbols-0549.md#sym-548966)

<a id="sym-549217"></a>

## UE::Online::FSocialOSSAdapter::PostInitialize

Plugins/Online/OnlineServicesOSSAdapter/Source/Public/Online/SocialOSSAdapter.h, строка 21 · prototype

```
void UE::Online::FSocialOSSAdapter::PostInitialize()
```

[Разбор связанной реализации](symbols-0549.md#sym-548968)

Комментарий исходника

```
IOnlineComponent
```

<a id="sym-549218"></a>

## UE::Online::FSocialOSSAdapter::PreShutdown

Plugins/Online/OnlineServicesOSSAdapter/Source/Public/Online/SocialOSSAdapter.h, строка 22 · prototype

```
void UE::Online::FSocialOSSAdapter::PreShutdown()
```

[Разбор связанной реализации](symbols-0549.md#sym-548969)

<a id="sym-549219"></a>

## UE::Online::FSocialOSSAdapter::QueryFriends

Plugins/Online/OnlineServicesOSSAdapter/Source/Public/Online/SocialOSSAdapter.h, строка 25 · prototype

```
TOnlineAsyncOpHandle<FQueryFriends> UE::Online::FSocialOSSAdapter::QueryFriends(FQueryFriends::Params && Params)
```

[Разбор связанной реализации](symbols-0549.md#sym-548970)

Комментарий исходника

```
ISocial
```

<a id="sym-549220"></a>

## UE::Online::FSocialOSSAdapter::GetFriends

Plugins/Online/OnlineServicesOSSAdapter/Source/Public/Online/SocialOSSAdapter.h, строка 26 · prototype

```
TOnlineResult<FGetFriends> UE::Online::FSocialOSSAdapter::GetFriends(FGetFriends::Params && Params)
```

[Разбор связанной реализации](symbols-0549.md#sym-548973)

<a id="sym-549221"></a>

## UE::Online::FSocialOSSAdapter::SendFriendInvite

Plugins/Online/OnlineServicesOSSAdapter/Source/Public/Online/SocialOSSAdapter.h, строка 27 · prototype

```
TOnlineAsyncOpHandle<FSendFriendInvite> UE::Online::FSocialOSSAdapter::SendFriendInvite(FSendFriendInvite::Params && Params)
```

[Разбор связанной реализации](symbols-0549.md#sym-548974)

<a id="sym-549222"></a>

## UE::Online::FSocialOSSAdapter::AcceptFriendInvite

Plugins/Online/OnlineServicesOSSAdapter/Source/Public/Online/SocialOSSAdapter.h, строка 28 · prototype

```
TOnlineAsyncOpHandle<FAcceptFriendInvite> UE::Online::FSocialOSSAdapter::AcceptFriendInvite(FAcceptFriendInvite::Params && Params)
```

[Разбор связанной реализации](symbols-0549.md#sym-548977)

<a id="sym-549223"></a>

## UE::Online::FSocialOSSAdapter::RejectFriendInvite

Plugins/Online/OnlineServicesOSSAdapter/Source/Public/Online/SocialOSSAdapter.h, строка 29 · prototype

```
TOnlineAsyncOpHandle<FRejectFriendInvite> UE::Online::FSocialOSSAdapter::RejectFriendInvite(FRejectFriendInvite::Params && Params)
```

[Разбор связанной реализации](symbols-0549.md#sym-548980)

<a id="sym-549224"></a>

## UE::Online::FSocialOSSAdapter::QueryBlockedUsers

Plugins/Online/OnlineServicesOSSAdapter/Source/Public/Online/SocialOSSAdapter.h, строка 30 · prototype

```
TOnlineAsyncOpHandle<FQueryBlockedUsers> UE::Online::FSocialOSSAdapter::QueryBlockedUsers(FQueryBlockedUsers::Params && Params)
```

[Разбор связанной реализации](symbols-0549.md#sym-548983)

<a id="sym-549225"></a>

## UE::Online::FSocialOSSAdapter::GetBlockedUsers

Plugins/Online/OnlineServicesOSSAdapter/Source/Public/Online/SocialOSSAdapter.h, строка 31 · prototype

```
TOnlineResult<FGetBlockedUsers> UE::Online::FSocialOSSAdapter::GetBlockedUsers(FGetBlockedUsers::Params && Params)
```

[Разбор связанной реализации](symbols-0549.md#sym-548986)

<a id="sym-549226"></a>

## UE::Online::FSocialOSSAdapter::BlockUser

Plugins/Online/OnlineServicesOSSAdapter/Source/Public/Online/SocialOSSAdapter.h, строка 32 · prototype

```
TOnlineAsyncOpHandle<FBlockUser> UE::Online::FSocialOSSAdapter::BlockUser(FBlockUser::Params && Params)
```

[Разбор связанной реализации](symbols-0549.md#sym-548987)

<a id="sym-549227"></a>

## UE::Online::FSocialOSSAdapter::GetAccountId

Plugins/Online/OnlineServicesOSSAdapter/Source/Public/Online/SocialOSSAdapter.h, строка 35 · prototype

```
FAccountId UE::Online::FSocialOSSAdapter::GetAccountId(int32 LocalUserNum)
```

[Разбор связанной реализации](symbols-0549.md#sym-548990)

<a id="sym-549228"></a>

## UE::Online::FSocialOSSAdapter::OnFriendsChanged

Plugins/Online/OnlineServicesOSSAdapter/Source/Public/Online/SocialOSSAdapter.h, строка 36 · prototype

```
void UE::Online::FSocialOSSAdapter::OnFriendsChanged()
```

[Разбор связанной реализации](symbols-0549.md#sym-548991)

<a id="sym-549229"></a>

## UE::Online::FSocialOSSAdapter::OnBlockListChanged

Plugins/Online/OnlineServicesOSSAdapter/Source/Public/Online/SocialOSSAdapter.h, строка 37 · prototype

```
void UE::Online::FSocialOSSAdapter::OnBlockListChanged(int32 LocalUserNum,const FString & ListName)
```

[Разбор связанной реализации](symbols-0549.md#sym-548992)

<a id="sym-549230"></a>

## UE::Online::FStatsOSSAdapter::PostInitialize

Plugins/Online/OnlineServicesOSSAdapter/Source/Public/Online/StatsOSSAdapter.h, строка 23 · prototype

```
void UE::Online::FStatsOSSAdapter::PostInitialize()
```

[Разбор связанной реализации](symbols-0549.md#sym-548993)

Комментарий исходника

```
IOnlineComponent
```

<a id="sym-549231"></a>

## UE::Online::FStatsOSSAdapter::UpdateStats

Plugins/Online/OnlineServicesOSSAdapter/Source/Public/Online/StatsOSSAdapter.h, строка 26 · prototype

```
TOnlineAsyncOpHandle<FUpdateStats> UE::Online::FStatsOSSAdapter::UpdateStats(FUpdateStats::Params && Params)
```

[Разбор связанной реализации](symbols-0549.md#sym-548997)

Комментарий исходника

```
IStats
```

<a id="sym-549232"></a>

## UE::Online::FStatsOSSAdapter::QueryStats

Plugins/Online/OnlineServicesOSSAdapter/Source/Public/Online/StatsOSSAdapter.h, строка 27 · prototype

```
TOnlineAsyncOpHandle<FQueryStats> UE::Online::FStatsOSSAdapter::QueryStats(FQueryStats::Params && Params)
```

[Разбор связанной реализации](symbols-0549.md#sym-549000)

<a id="sym-549233"></a>

## UE::Online::FStatsOSSAdapter::BatchQueryStats

Plugins/Online/OnlineServicesOSSAdapter/Source/Public/Online/StatsOSSAdapter.h, строка 28 · prototype

```
TOnlineAsyncOpHandle<FBatchQueryStats> UE::Online::FStatsOSSAdapter::BatchQueryStats(FBatchQueryStats::Params && Params)
```

[Разбор связанной реализации](symbols-0550.md#sym-549003)

<a id="sym-549234"></a>

## UE::Online::FStatsOSSAdapter::ResetStats

Plugins/Online/OnlineServicesOSSAdapter/Source/Public/Online/StatsOSSAdapter.h, строка 30 · prototype

```
TOnlineAsyncOpHandle<FResetStats> UE::Online::FStatsOSSAdapter::ResetStats(FResetStats::Params && Params)
```

[Разбор связанной реализации](symbols-0550.md#sym-549006)

<a id="sym-549235"></a>

## UE::Online::FStatsOSSAdapter::ConvertUpdateUsersStatsV2toV1

Plugins/Online/OnlineServicesOSSAdapter/Source/Public/Online/StatsOSSAdapter.h, строка 34 · prototype

```
FOnlineError UE::Online::FStatsOSSAdapter::ConvertUpdateUsersStatsV2toV1(const TArray<FUserStats> & UpdateUsersStats,TArray<FOnlineStatsUserUpdatedStats> & OutUpdateUserStatsV1)
```

[Разбор связанной реализации](symbols-0549.md#sym-548996)

<a id="sym-549236"></a>

## UE::Online::FStatsOSSAdapter::ConvertStatValueV2ToStatUpdateV1

Plugins/Online/OnlineServicesOSSAdapter/Source/Public/Online/StatsOSSAdapter.h, строка 35 · prototype

```
void UE::Online::FStatsOSSAdapter::ConvertStatValueV2ToStatUpdateV1(const FString & StatName,const FStatValue & StatValue,FOnlineStatUpdate & OutOnlineStatUpdate)
```

[Разбор связанной реализации](symbols-0549.md#sym-548994)

<a id="sym-549237"></a>

## UE::Online::FStatsOSSAdapter::ConvertStatValueV1ToStatValueV2

Plugins/Online/OnlineServicesOSSAdapter/Source/Public/Online/StatsOSSAdapter.h, строка 36 · prototype

```
void UE::Online::FStatsOSSAdapter::ConvertStatValueV1ToStatValueV2(const FOnlineStatValue & OnlineStatValue,FStatValue & OutStatValue)
```

[Разбор связанной реализации](symbols-0549.md#sym-548995)

<a id="sym-549238"></a>

## UE::Online::FTitleFileOSSAdapter::PostInitialize

Plugins/Online/OnlineServicesOSSAdapter/Source/Public/Online/TitleFileOSSAdapter.h, строка 21 · prototype

```
void UE::Online::FTitleFileOSSAdapter::PostInitialize()
```

[Разбор связанной реализации](symbols-0550.md#sym-549008)

Комментарий исходника

```
IOnlineComponent
```

<a id="sym-549239"></a>

## UE::Online::FTitleFileOSSAdapter::EnumerateFiles

Plugins/Online/OnlineServicesOSSAdapter/Source/Public/Online/TitleFileOSSAdapter.h, строка 24 · prototype

```
TOnlineAsyncOpHandle<FTitleFileEnumerateFiles> UE::Online::FTitleFileOSSAdapter::EnumerateFiles(FTitleFileEnumerateFiles::Params && Params)
```

[Разбор связанной реализации](symbols-0550.md#sym-549009)

Комментарий исходника

```
ITitleFile
```

<a id="sym-549240"></a>

## UE::Online::FTitleFileOSSAdapter::GetEnumeratedFiles

Plugins/Online/OnlineServicesOSSAdapter/Source/Public/Online/TitleFileOSSAdapter.h, строка 25 · prototype

```
TOnlineResult<FTitleFileGetEnumeratedFiles> UE::Online::FTitleFileOSSAdapter::GetEnumeratedFiles(FTitleFileGetEnumeratedFiles::Params && Params)
```

[Разбор связанной реализации](symbols-0550.md#sym-549013)

<a id="sym-549241"></a>

## UE::Online::FTitleFileOSSAdapter::ReadFile

Plugins/Online/OnlineServicesOSSAdapter/Source/Public/Online/TitleFileOSSAdapter.h, строка 26 · prototype

```
TOnlineAsyncOpHandle<FTitleFileReadFile> UE::Online::FTitleFileOSSAdapter::ReadFile(FTitleFileReadFile::Params && Params)
```

[Разбор связанной реализации](symbols-0550.md#sym-549014)

<a id="sym-549242"></a>

## UE::Online::FUserFileOSSAdapter::PostInitialize

Plugins/Online/OnlineServicesOSSAdapter/Source/Public/Online/UserFileOSSAdapter.h, строка 33 · prototype

```
void UE::Online::FUserFileOSSAdapter::PostInitialize()
```

[Разбор связанной реализации](symbols-0550.md#sym-549018)

Комментарий исходника

```
IOnlineComponent
```

<a id="sym-549243"></a>

## UE::Online::FUserFileOSSAdapter::UpdateConfig

Plugins/Online/OnlineServicesOSSAdapter/Source/Public/Online/UserFileOSSAdapter.h, строка 34 · prototype

```
void UE::Online::FUserFileOSSAdapter::UpdateConfig()
```

[Разбор связанной реализации](symbols-0550.md#sym-549019)

<a id="sym-549244"></a>

## UE::Online::FUserFileOSSAdapter::EnumerateFiles

Plugins/Online/OnlineServicesOSSAdapter/Source/Public/Online/UserFileOSSAdapter.h, строка 37 · prototype

```
TOnlineAsyncOpHandle<FUserFileEnumerateFiles> UE::Online::FUserFileOSSAdapter::EnumerateFiles(FUserFileEnumerateFiles::Params && Params)
```

[Разбор связанной реализации](symbols-0550.md#sym-549020)

Комментарий исходника

```
IUserFile
```

<a id="sym-549245"></a>

## UE::Online::FUserFileOSSAdapter::GetEnumeratedFiles

Plugins/Online/OnlineServicesOSSAdapter/Source/Public/Online/UserFileOSSAdapter.h, строка 38 · prototype

```
TOnlineResult<FUserFileGetEnumeratedFiles> UE::Online::FUserFileOSSAdapter::GetEnumeratedFiles(FUserFileGetEnumeratedFiles::Params && Params)
```

[Разбор связанной реализации](symbols-0550.md#sym-549024)

<a id="sym-549246"></a>

## UE::Online::FUserFileOSSAdapter::ReadFile

Plugins/Online/OnlineServicesOSSAdapter/Source/Public/Online/UserFileOSSAdapter.h, строка 39 · prototype

```
TOnlineAsyncOpHandle<FUserFileReadFile> UE::Online::FUserFileOSSAdapter::ReadFile(FUserFileReadFile::Params && Params)
```

[Разбор связанной реализации](symbols-0550.md#sym-549025)

<a id="sym-549247"></a>

## UE::Online::FUserFileOSSAdapter::WriteFile

Plugins/Online/OnlineServicesOSSAdapter/Source/Public/Online/UserFileOSSAdapter.h, строка 40 · prototype

```
TOnlineAsyncOpHandle<FUserFileWriteFile> UE::Online::FUserFileOSSAdapter::WriteFile(FUserFileWriteFile::Params && Params)
```

[Разбор связанной реализации](symbols-0550.md#sym-549029)

<a id="sym-549248"></a>

## UE::Online::FUserFileOSSAdapter::DeleteFile

Plugins/Online/OnlineServicesOSSAdapter/Source/Public/Online/UserFileOSSAdapter.h, строка 42 · prototype

```
TOnlineAsyncOpHandle<FUserFileDeleteFile> UE::Online::FUserFileOSSAdapter::DeleteFile(FUserFileDeleteFile::Params && Params)
```

[Разбор связанной реализации](symbols-0550.md#sym-549032)

Комментарий исходника

```
virtual TOnlineAsyncOpHandle<FUserFileCopyFile> CopyFile(FUserFileCopyFile::Params&& Params) override; // Unimplemented
```

<a id="sym-549249"></a>

## UE::Online::FUserInfoOSSAdapter::Initialize

Plugins/Online/OnlineServicesOSSAdapter/Source/Public/Online/UserInfoOSSAdapter.h, строка 21 · prototype

```
void UE::Online::FUserInfoOSSAdapter::Initialize()
```

[Разбор связанной реализации](symbols-0550.md#sym-549035)

Комментарий исходника

```
IOnlineComponent
```

<a id="sym-549250"></a>

## UE::Online::FUserInfoOSSAdapter::QueryUserInfo

Plugins/Online/OnlineServicesOSSAdapter/Source/Public/Online/UserInfoOSSAdapter.h, строка 24 · prototype

```
TOnlineAsyncOpHandle<FQueryUserInfo> UE::Online::FUserInfoOSSAdapter::QueryUserInfo(FQueryUserInfo::Params && Params)
```

[Разбор связанной реализации](symbols-0550.md#sym-549036)

Комментарий исходника

```
IUserInfo
```

<a id="sym-549251"></a>

## UE::Online::FUserInfoOSSAdapter::GetUserInfo

Plugins/Online/OnlineServicesOSSAdapter/Source/Public/Online/UserInfoOSSAdapter.h, строка 25 · prototype

```
TOnlineResult<FGetUserInfo> UE::Online::FUserInfoOSSAdapter::GetUserInfo(FGetUserInfo::Params && Params)
```

[Разбор связанной реализации](symbols-0550.md#sym-549039)

<a id="sym-549252"></a>

## UNamedInterfaces::UNamedInterfaces

Plugins/Online/OnlineSubsystem/Source/Private/NamedInterfaces.cpp, строка 9 · function

```
UNamedInterfaces::UNamedInterfaces(const FObjectInitializer & ObjectInitializer)
```

AST · строки 9–12

```
9 Инициализирует — : Super(ObjectInitializer)
11 Пустое тело функции.
```

<a id="sym-549253"></a>

## UNamedInterfaces::BeginDestroy

Plugins/Online/OnlineSubsystem/Source/Private/NamedInterfaces.cpp, строка 14 · function

```
void UNamedInterfaces::BeginDestroy()
```

AST · строки 14–21

```
16 Если (!HasAnyFlags(RF_ClassDefaultObject))
18   Вызывает OnCleanup().Broadcast()
20 Вызывает Super::BeginDestroy()
```

<a id="sym-549254"></a>

## UNamedInterfaces::Initialize

Plugins/Online/OnlineSubsystem/Source/Private/NamedInterfaces.cpp, строка 23 · function

```
void UNamedInterfaces::Initialize()
```

AST · строки 23–51

```
26 Цикл — for (int32 InterfaceIndex = 0; InterfaceIndex < NamedInterfaceDefs.Num(); InterfaceIndex++)
28   Объявляет — const FNamedInterfaceDef& Def = NamedInterfaceDefs[InterfaceIndex];
30   Объявляет — UClass* Class = LoadClass<UObject>(NULL, *Def.InterfaceClassName, NULL, LOAD_None, NULL);
31   Если (Class)
33     Объявляет — int32 AddIndex = NamedInterfaces.AddZeroed();
34     Объявляет — FNamedInterface& Interface = NamedInterfaces[AddIndex];
36     Записывает в Interface.InterfaceName значение Def.InterfaceName
37     Записывает в Interface.InterfaceObject значение NewObject<UObject>(GetTransientPackage(), Class)
38     Вызывает UE_LOG_ONLINE(Display, TEXT("Created named interface (%s) of type (%s)"), *Def.InterfaceName.ToString(), *Def.InterfaceClassName)
43   Иначе
45     Вызывает UE_LOG_ONLINE(Warning, TEXT("Failed to load class (%s) for named interface (%s)"), *Def.InterfaceClassName, *Def.InterfaceName.ToString())
```

<a id="sym-549255"></a>

## UNamedInterfaces::GetNamedInterface

Plugins/Online/OnlineSubsystem/Source/Private/NamedInterfaces.cpp, строка 53 · function

```
UObject * UNamedInterfaces::GetNamedInterface(FName InterfaceName) const
```

AST · строки 53–64

```
55 Перебор — for (const FNamedInterface& Interface : NamedInterfaces)
57   Если (Interface.InterfaceName == InterfaceName)
59     Возвращает Interface.InterfaceObject
63 Возвращает NULL
```

<a id="sym-549256"></a>

## UNamedInterfaces::SetNamedInterface

Plugins/Online/OnlineSubsystem/Source/Private/NamedInterfaces.cpp, строка 66 · function

```
void UNamedInterfaces::SetNamedInterface(FName InterfaceName,UObject * NewInterface)
```

AST · строки 66–90

```
68 Объявляет — int32 InterfaceIdx = 0;
69 Цикл — for (; InterfaceIdx < NamedInterfaces.Num(); InterfaceIdx++)
71   Объявляет — const FNamedInterface& Interface = NamedInterfaces[InterfaceIdx];
72   Если (Interface.InterfaceName == InterfaceName)
74     Выходит из ближайшего цикла или switch — break;
78 Если (InterfaceIdx >= NamedInterfaces.Num())
80   Объявляет — int32 AddIndex = NamedInterfaces.AddZeroed();
81   Объявляет — FNamedInterface& Interface = NamedInterfaces[AddIndex];
83   Записывает в Interface.InterfaceName значение InterfaceName
84   Записывает в Interface.InterfaceObject значение NewInterface
86 Иначе
88   Записывает в NamedInterfaces[InterfaceIdx].InterfaceObject значение NewInterface
```

<a id="sym-549257"></a>

## FOnlineAsyncTaskManager::FOnlineAsyncTaskManager

Plugins/Online/OnlineSubsystem/Source/Private/OnlineAsyncTaskManager.cpp, строка 29 · function

```
FOnlineAsyncTaskManager::FOnlineAsyncTaskManager()
```

AST · строки 29–47

```
29 Инициализирует — : ActiveSerialTask(nullptr), MaxParallelTasks(8), bReloadMaxParallelTasksConfig(false), WorkEvent(FPlatformProcess::GetSynchEventFromPool()), PollingInterval(POLLING_INTERVAL_MS), bRequestingExit(false), OnlineThreadId(0)
38 Объявляет — int32 PollingConfig = POLLING_INTERVAL_MS;
39 Если (GConfig->GetInt(TEXT("OnlineSubsystem"), TEXT("PollingIntervalInMs"), PollingConfig, GEngineIni))
41   Записывает в PollingInterval значение (uint32)PollingConfig
44 Вызывает GConfig->GetInt(TEXT("OnlineSubsystem"), TEXT("MaxParallelTasks"), MaxParallelTasks, GEngineIni)
45 Вызывает GConfig->GetBool(TEXT("OnlineSubsystem"), TEXT("bEnableReportBreach"), bEnableReportBreach, GEngineIni)
46 Вызывает GConfig->GetFloat(TEXT("OnlineSubsystem"), TEXT("BreachTimeSeconds"), ConfigBreachTimeSeconds, GEngineIni)
```

<a id="sym-549258"></a>

## FOnlineAsyncTaskManager::~FOnlineAsyncTaskManager

Plugins/Online/OnlineSubsystem/Source/Private/OnlineAsyncTaskManager.cpp, строка 49 · function

```
FOnlineAsyncTaskManager::~FOnlineAsyncTaskManager()
```

AST · строки 49–86

```
52 Операция — delete ActiveSerialTask
53 Записывает в ActiveSerialTask значение nullptr
56 Перебор — for (FOnlineAsyncTask* Task : QueuedSerialTasks)
58   Операция — delete Task
60 Вызывает QueuedSerialTasks.Reset()
64 Объявляет — FOnlineAsyncTask* Task = nullptr;
65 Цикл с условием — while (QueuedParallelTasks.Dequeue(Task))
67   Операция — delete Task
72 Перебор — for (FOnlineAsyncTask* Task : ParallelTasks)
74   Операция — delete Task
76 Вызывает ParallelTasks.Reset()
79 Перебор — for (FOnlineAsyncItem* Item : OutQueue)
81   Операция — delete Item
83 Вызывает OutQueue.Reset()
85 Вызывает FPlatformProcess::ReturnSynchEventToPool(WorkEvent)
```

<a id="sym-549259"></a>

## FOnlineAsyncTaskManager::Init

Plugins/Online/OnlineSubsystem/Source/Private/OnlineAsyncTaskManager.cpp, строка 88 · function

```
bool FOnlineAsyncTaskManager::Init(void)
```

Результат определяет оператор != для левого операнда WorkEvent и правого операнда nullptr.

AST · строки 88–91

```
90 Возвращает WorkEvent != nullptr
```

<a id="sym-549260"></a>

## FOnlineAsyncTaskManager::Run

Plugins/Online/OnlineSubsystem/Source/Private/OnlineAsyncTaskManager.cpp, строка 93 · function

```
uint32 FOnlineAsyncTaskManager::Run(void)
```

AST · строки 93–114

```
95 Вызывает LLM_SCOPE_BYTAG(OnlineSubsystem)
97 Операция — InvocationCount++
99 Вызывает check(OnlineThreadId == 0)
100 Вызывает FPlatformAtomics::InterlockedExchange((volatile int32*)&OnlineThreadId, FPlatformTLS::GetCurrentThreadId())
102 Тело цикла — do
105   Вызывает WorkEvent->Wait(PollingInterval)
106   Если (!bRequestingExit)
108     Вызывает Tick()
102 Условие продолжения — (!bRequestingExit)
113 Возвращает 0
```

<a id="sym-549261"></a>

## FOnlineAsyncTaskManager::Stop

Plugins/Online/OnlineSubsystem/Source/Private/OnlineAsyncTaskManager.cpp, строка 116 · function

```
void FOnlineAsyncTaskManager::Stop(void)
```

AST · строки 116–135

```
118 Объявляет — int32 NumInTasks = 0;
120 Объявляет — UE::TScopeLock Lock(QueuedSerialTasksLock);
121 Записывает в NumInTasks значение QueuedSerialTasks.Num()
124 Объявляет — int32 NumOutTasks = 0;
126 Объявляет — UE::TScopeLock Lock(OutQueueLock);
127 Записывает в NumOutTasks значение OutQueue.Num()
130 Вызывает UE_LOG_ONLINE(VeryVerbose, TEXT("FOnlineAsyncTaskManager::Stop() ActiveSerialTask:%p Tasks[%d/%d]"), ActiveSerialTask, NumInTasks, NumOutTasks)
133 Записывает в bRequestingExit значение true
134 Вызывает WorkEvent->Trigger()
```

<a id="sym-549262"></a>

## FOnlineAsyncTaskManager::Exit

Plugins/Online/OnlineSubsystem/Source/Private/OnlineAsyncTaskManager.cpp, строка 137 · function

```
void FOnlineAsyncTaskManager::Exit(void)
```

AST · строки 137–145

```
139 Вызывает UE_LOG_ONLINE(VeryVerbose, TEXT("FOnlineAsyncTaskManager::Exit() started"))
141 Записывает в OnlineThreadId значение 0
142 Операция — InvocationCount--
144 Вызывает UE_LOG_ONLINE(VeryVerbose, TEXT("FOnlineAsyncTaskManager::Exit() finished"))
```

<a id="sym-549263"></a>

## FOnlineAsyncTaskManager::AddToInQueue

Plugins/Online/OnlineSubsystem/Source/Private/OnlineAsyncTaskManager.cpp, строка 147 · function

```
void FOnlineAsyncTaskManager::AddToInQueue(FOnlineAsyncTask * NewTask)
```

AST · строки 147–153

```
149 Вызывает UE_LOG_ONLINE(VeryVerbose, TEXT("FOnlineAsyncTaskManager::AddToInQueue [%s]"), *NewTask->ToString())
151 Объявляет — UE::TScopeLock Lock(QueuedSerialTasksLock);
152 Вызывает QueuedSerialTasks.Add(NewTask)
```

<a id="sym-549264"></a>

## FOnlineAsyncTaskManager::AddToOutQueue

Plugins/Online/OnlineSubsystem/Source/Private/OnlineAsyncTaskManager.cpp, строка 155 · function

```
void FOnlineAsyncTaskManager::AddToOutQueue(FOnlineAsyncItem * CompletedItem)
```

AST · строки 155–161

```
157 Вызывает UE_LOG_ONLINE(VeryVerbose, TEXT("FOnlineAsyncTaskManager::AddToOutQueue [%s]"), *CompletedItem->ToString())
159 Объявляет — UE::TScopeLock Lock(OutQueueLock);
160 Вызывает OutQueue.Add(CompletedItem)
```

<a id="sym-549265"></a>

## FOnlineAsyncTaskManager::AddToParallelTasks

Plugins/Online/OnlineSubsystem/Source/Private/OnlineAsyncTaskManager.cpp, строка 163 · function

```
void FOnlineAsyncTaskManager::AddToParallelTasks(FOnlineAsyncTask * NewTask)
```

AST · строки 163–170

```
165 Вызывает UE_LOG_ONLINE(VeryVerbose, TEXT("FOnlineAsyncTaskManager::AddToParallelTasks [%s]"), *NewTask->ToString())
167 Записывает в bReloadMaxParallelTasksConfig значение true
169 Вызывает QueuedParallelTasks.Enqueue(NewTask)
```

<a id="sym-549266"></a>

## FOnlineAsyncTaskManager::RemoveFromParallelTasks

Plugins/Online/OnlineSubsystem/Source/Private/OnlineAsyncTaskManager.cpp, строка 172 · function

```
void FOnlineAsyncTaskManager::RemoveFromParallelTasks(FOnlineAsyncTask * OldTask)
```

AST · строки 172–179

```
174 Вызывает UE_LOG_ONLINE(VeryVerbose, TEXT("FOnlineAsyncTaskManager::RemoveFromParallelTasks [%s]"), *OldTask->ToString())
176 Объявляет — FScopeLock LockParallelTasks(&ParallelTasksLock);
178 Вызывает ParallelTasks.Remove( OldTask )
```

<a id="sym-549267"></a>

## FOnlineAsyncTaskManager::GameTick

Plugins/Online/OnlineSubsystem/Source/Private/OnlineAsyncTaskManager.cpp, строка 181 · function

```
void FOnlineAsyncTaskManager::GameTick()
```

AST · строки 181–346

```
184 Вызывает check(IsInGameThread())
186 Если (bReloadMaxParallelTasksConfig)
188   Записывает в bReloadMaxParallelTasksConfig значение false
189   Вызывает GConfig->GetInt(TEXT("OnlineSubsystem"), TEXT("MaxParallelTasks"), MaxParallelTasks, GEngineIni)
192 Объявляет — int32 NumParallelTasksToStart = 0;
194 Объявляет — FScopeLock LockParallelTasks(&ParallelTasksLock);
195 Записывает в NumParallelTasksToStart значение MaxParallelTasks - ParallelTasks.Num()
198 Объявляет — FOnlineAsyncTask* ParallelTask = nullptr;
199 Цикл с условием — while (NumParallelTasksToStart-- > 0 && QueuedParallelTasks.Dequeue(ParallelTask))
201   Вызывает UE_LOG_ONLINE(VeryVerbose, TEXT("FOnlineAsyncTaskManager::GameTick Starting parallel task [%s]"), *ParallelTask->ToString())
203   Вызывает ParallelTask->Initialize()
205   Объявляет — FScopeLock LockParallelTasks(&ParallelTasksLock);
206   Вызывает ParallelTasks.Add(ParallelTask)
209 Объявляет — FOnlineAsyncItem* Item = nullptr;
210 Объявляет — int32 CurrentQueueSize = 0;
212 Ветка препроцессора — #if !UE_BUILD_SHIPPING
213   Объявляет — const float TimeToWait = OSSConsoleVariables::CVarDelayAsyncTaskOutQueue.GetValueOnGameThread();
216 Тело цикла — do
218   Записывает в Item значение nullptr
221   Объявляет — UE::TScopeLock LockOutQueue(OutQueueLock);
222   Записывает в CurrentQueueSize значение OutQueue.Num()
223   Если (CurrentQueueSize > 0)
225     Записывает в Item значение OutQueue[0]
227     Ветка препроцессора — #if !UE_BUILD_SHIPPING
228       Если (Item && Item->GetElapsedTime() >= TimeToWait)
230         Вызывает OutQueue.RemoveAt(0)
232       Иначе
234         Записывает в Item значение nullptr
235         Выходит из ближайшего цикла или switch — break;
237       Ветка препроцессора — #else
238         Вызывает OutQueue.RemoveAt(0)
243   Если (Item)
245     Ветка препроцессора — #if !UE_BUILD_SHIPPING
246       Если (TimeToWait > 0.0f)
248         Вызывает UE_LOG_ONLINE(Verbose, TEXT("Async task '%s' finalizing after %f seconds"), *Item->ToString(), Item->GetElapsedTime())
255     Вызывает Item->Finalize()
256     Вызывает Item->TriggerDelegates()
257     Операция — delete Item
258     Записывает в Item значение nullptr
216 Условие продолжения — (CurrentQueueSize > 1)
263 Объявляет — const double TimeNowSeconds = FPlatformTime::Seconds();
266 Если (bEnableReportBreach)
268   Объявляет — FOnlineAsyncTask* HungTask = nullptr;
269   Объявляет — bool bReportHungTick = false;
271   Объявляет — FScopeLock Lock(&OnlineThreadTickInfoLock);
272   Объявляет — const double BreachTimeSeconds = OnlineThreadTickInfo.TickStartTime + ConfigBreachTimeSeconds;
273   Записывает в bReportHungTick значение OnlineThreadTickInfo.bIsTicking && !OnlineThreadTickInfo.bBreachReported && TimeNowSeconds > BreachTimeSeconds
274   Если (bReportHungTick)
276     Записывает в OnlineThreadTickInfo.bBreachReported значение true
277     Записывает в HungTask значение OnlineThreadTickInfo.CurrentTask
280   Если (bReportHungTick)
282     Вызывает UE_LOG_ONLINE(Warning, TEXT("OnlineAsyncTaskManager::GameTick online thread tick breached, Task=[%s]"), HungTask ? *HungTask->ToString() : TEXT("nullptr"))
286 Объявляет — int32 QueueSize = 0;
288 Объявляет — UE::TScopeLock LockInQueue(QueuedSerialTasksLock);
289 Записывает в QueueSize значение QueuedSerialTasks.Num()
291 Объявляет — FOnlineAsyncTask* ActiveTask = nullptr;
293 Объявляет — FScopeLock Lock(&ActiveSerialTaskLock);
294 Записывает в ActiveTask значение ActiveSerialTask
296 Если (ActiveTask)
298   Операция — ++QueueSize
299   Если (bEnableReportBreach)
301     Объявляет — const double BreachTimeSeconds = ActiveSerialTaskStartTime + ConfigBreachTimeSeconds;
302     Объявляет — const bool bReportBreach = !bActiveSerialTaskBreachReported && TimeNowSeconds > BreachTimeSeconds;
303     Если (bReportBreach)
305       Записывает в bActiveSerialTaskBreachReported значение true
307       Вызывает UE_LOG_ONLINE(Warning, TEXT("OnlineAsyncTaskManager::GameTick serial task breached, Task=[%s]"), *ActiveTask->ToString())
308       Объявляет — TArray<FOnlineAsyncTask*> SerialTaskQueue;
310       Объявляет — UE::TScopeLock LockInQueue(QueuedSerialTasksLock);
311       Записывает в SerialTaskQueue значение QueuedSerialTasks
313       Перебор — for (const FOnlineAsyncTask* Task : SerialTaskQueue)
315         Вызывает UE_LOG_ONLINE(Warning, TEXT("	blocked task [%s]"), *Task->ToString())
320 Иначе
320   Если (QueueSize > 0)
323     Объявляет — FOnlineAsyncTask* Task = nullptr;
325     Объявляет — UE::TScopeLock LockInQueue(QueuedSerialTasksLock);
326     Записывает в Task значение QueuedSerialTasks[0]
327     Вызывает QueuedSerialTasks.RemoveAt(0)
330     Вызывает UE_LOG_ONLINE(VeryVerbose, TEXT("FOnlineAsyncTaskManager::GameTick Starting serial task [%s]"), *Task->ToString())
333     Вызывает Task->Initialize()
335     Объявляет — FScopeLock LockActiveTask(&ActiveSerialTaskLock);
336     Записывает в ActiveSerialTask значение Task
338     Записывает в ActiveSerialTaskStartTime значение TimeNowSeconds
339     Записывает в bActiveSerialTaskBreachReported значение false
342     Вызывает WorkEvent->Trigger()
345 Вызывает SET_DWORD_STAT(STAT_Online_AsyncTasks, QueueSize)
```

<a id="sym-549268"></a>

## FOnlineAsyncTaskManager::Tick

Plugins/Online/OnlineSubsystem/Source/Private/OnlineAsyncTaskManager.cpp, строка 348 · function

```
void FOnlineAsyncTaskManager::Tick()
```

AST · строки 348–467

```
350 Вызывает SCOPE_CYCLE_COUNTER(STAT_Online_Async)
351 Если (bEnableReportBreach)
353   Объявляет — FScopeLock Lock(&OnlineThreadTickInfoLock);
354   Записывает в OnlineThreadTickInfo.bIsTicking значение true
355   Записывает в OnlineThreadTickInfo.TickStartTime значение FPlatformTime::Seconds()
356   Записывает в OnlineThreadTickInfo.CurrentTask значение nullptr
357   Записывает в OnlineThreadTickInfo.bBreachReported значение false
361 Вызывает OnlineTick()
365 Объявляет — TArray<FOnlineAsyncTask*> CopyParallelTasks;
369 Объявляет — FScopeLock LockParallelTasks(&ParallelTasksLock);
370 Записывает в CopyParallelTasks значение ParallelTasks
373 Объявляет — FOnlineAsyncTask* Task = nullptr;
374 Цикл — for (auto It = CopyParallelTasks.CreateIterator(); It; ++It)
376   Записывает в Task значение *It
378   Если (bEnableReportBreach)
380     Объявляет — FScopeLock Lock(&OnlineThreadTickInfoLock);
381     Записывает в OnlineThreadTickInfo.CurrentTask значение Task
384   Вызывает Task->Tick()
385   Вызывает Task->CancelWhenTimeout()
387   Если (Task->IsDone())
389     Если (Task->WasSuccessful())
391       Вызывает UE_LOG_ONLINE(Verbose, TEXT("Async task '%s' succeeded in %f seconds (Parallel)"), *Task->ToString(), Task->GetElapsedTime())
395     Иначе
397       Вызывает UE_LOG_ONLINE(Warning, TEXT("Async task '%s' failed in %f seconds (Parallel)"), *Task->ToString(), Task->GetElapsedTime())
403     Вызывает RemoveFromParallelTasks(Task)
404     Вызывает AddToOutQueue(Task)
407 Если (bEnableReportBreach)
409   Объявляет — FScopeLock Lock(&OnlineThreadTickInfoLock);
410   Записывает в OnlineThreadTickInfo.CurrentTask значение nullptr
416 Объявляет — FOnlineAsyncTask* Task = nullptr;
418 Объявляет — FScopeLock Lock(&ActiveSerialTaskLock);
419 Записывает в Task значение ActiveSerialTask
422 Если (Task)
424   Если (bEnableReportBreach)
426     Объявляет — FScopeLock Lock(&OnlineThreadTickInfoLock);
427     Записывает в OnlineThreadTickInfo.CurrentTask значение Task
429   Вызывает Task->Tick()
430   Вызывает Task->CancelWhenTimeout()
432   Если (Task->IsDone())
434     Если (Task->WasSuccessful())
436       Вызывает UE_LOG_ONLINE(Verbose, TEXT("Async task '%s' succeeded in %f seconds"), *Task->ToString(), Task->GetElapsedTime())
440     Иначе
442       Вызывает UE_LOG_ONLINE(Warning, TEXT("Async task '%s' failed in %f seconds"), *Task->ToString(), Task->GetElapsedTime())
448     Вызывает AddToOutQueue(Task)
450     Если (bActiveSerialTaskBreachReported)
452       Вызывает UE_LOG_ONLINE(Warning, TEXT("The breached serial task eventually completed, Task=[%s]"), *Task->ToString())
456     Объявляет — FScopeLock Lock(&ActiveSerialTaskLock);
457     Записывает в ActiveSerialTask значение nullptr
462 Если (bEnableReportBreach)
464   Объявляет — FScopeLock Lock(&OnlineThreadTickInfoLock);
465   Записывает в OnlineThreadTickInfo.bIsTicking значение false
```

<a id="sym-549269"></a>

## FOnlineError::Success

Plugins/Online/OnlineSubsystem/Source/Private/OnlineError.cpp, строка 8 · function

```
const FOnlineError & FOnlineError::Success()
```

Границы Ctags · строки 8–8

```
8 Объявляет — static FOnlineError Error(EOnlineErrorResult::Success);
8 Возвращает Error
```

<a id="sym-549270"></a>

## FOnlineError::FOnlineError

Plugins/Online/OnlineSubsystem/Source/Private/OnlineError.cpp, строка 11 · function

```
FOnlineError::FOnlineError(const TCHAR * const ErrorCodeIn)
```

AST · строки 11–14

```
12 Инициализирует — : FOnlineError(FString(ErrorCodeIn))
13 Пустое тело функции.
```

<a id="sym-549271"></a>

## FOnlineError::FOnlineError

Plugins/Online/OnlineSubsystem/Source/Private/OnlineError.cpp, строка 16 · function

```
FOnlineError::FOnlineError(const int32 ErrorCodeIn)
```

AST · строки 16–21

```
17 Инициализирует — : bSucceeded(false) , Result(EOnlineErrorResult::FailExtended)
20 Вызывает SetFromErrorCode(ErrorCodeIn)
```

<a id="sym-549272"></a>

## FOnlineError::SetFromErrorCode

Plugins/Online/OnlineSubsystem/Source/Private/OnlineError.cpp, строка 23 · function

```
void FOnlineError::SetFromErrorCode(const int32 ErrorCodeIn)
```

AST · строки 23–27

```
25 Записывает в ErrorCode значение FString::Printf(TEXT("0x%0.8X"), ErrorCodeIn)
26 Записывает в ErrorRaw значение ErrorCode
```

<a id="sym-549273"></a>

## FOnlineError::SetFromErrorMessage

Plugins/Online/OnlineSubsystem/Source/Private/OnlineError.cpp, строка 29 · function

```
void FOnlineError::SetFromErrorMessage(const FText & InErrorMessage,const int32 InErrorCode)
```

AST · строки 29–33

```
31 Записывает в ErrorMessage значение InErrorMessage
32 Вызывает SetFromErrorCode(InErrorCode)
```

<a id="sym-549274"></a>

## FOnlineError::FOnlineError

Plugins/Online/OnlineSubsystem/Source/Private/OnlineError.cpp, строка 36 · function

```
FOnlineError::FOnlineError(EOnlineErrorResult InResult)
```

AST · строки 36–41

```
37 Инициализирует — : Result(InResult)
40 Вызывает SetFromErrorCode(Result, DefaultErrorCode(Result), DefaultErrorMsg(Result))
```

<a id="sym-549275"></a>

## FOnlineError::FOnlineError

Plugins/Online/OnlineSubsystem/Source/Private/OnlineError.cpp, строка 43 · function

```
FOnlineError::FOnlineError(EOnlineErrorResult InResult,const FString & InErrorCode,const FText & InErrorMessage)
```

AST · строки 43–47

```
44 Инициализирует — : Result(InResult)
46 Вызывает SetFromErrorCode(Result, InErrorCode, InErrorMessage)
```

<a id="sym-549276"></a>

## FOnlineError::SetFromErrorCode

Plugins/Online/OnlineSubsystem/Source/Private/OnlineError.cpp, строка 49 · function

```
void FOnlineError::SetFromErrorCode(EOnlineErrorResult InResult)
```

AST · строки 49–52

```
51 Вызывает SetFromErrorCode(Result, DefaultErrorCode(Result), DefaultErrorMsg(Result))
```

<a id="sym-549277"></a>

## FOnlineError::SetFromErrorCode

Plugins/Online/OnlineSubsystem/Source/Private/OnlineError.cpp, строка 54 · function

```
void FOnlineError::SetFromErrorCode(EOnlineErrorResult InResult,const FString & InErrorCode)
```

AST · строки 54–57

```
56 Вызывает SetFromErrorCode(Result, InErrorCode, FText::GetEmpty())
```

<a id="sym-549278"></a>

## FOnlineError::SetFromErrorCode

Plugins/Online/OnlineSubsystem/Source/Private/OnlineError.cpp, строка 59 · function

```
void FOnlineError::SetFromErrorCode(EOnlineErrorResult InResult,const FString & InErrorCode,const FText & InErrorText)
```

AST · строки 59–93

```
62 Записывает в bSucceeded значение (InResult == EOnlineErrorResult::Success)
64 Если (InResult == EOnlineErrorResult::Unknown || InResult == EOnlineErrorResult::Success)
66   Записывает в Result значение InResult
67   Записывает в ErrorCode значение ErrorRaw = FString()
68   Записывает в ErrorMessage значение FText::GetEmpty()
70 Иначе
72   Записывает в Result значение InResult
73   Записывает в ErrorRaw значение InErrorCode
75   Если (InErrorCode.IsEmpty())
77     Записывает в ErrorCode значение DefaultErrorCode(Result)
79   Иначе
81     Записывает в ErrorCode значение InErrorCode
84   Если (InErrorText.IsEmpty())
86     Записывает в ErrorMessage значение DefaultErrorMsg(Result)
88   Иначе
90     Записывает в ErrorMessage значение InErrorText
```

<a id="sym-549279"></a>

## FOnlineError::FOnlineError

Plugins/Online/OnlineSubsystem/Source/Private/OnlineError.cpp, строка 95 · function

```
FOnlineError::FOnlineError(bool bSucceededIn)
```

AST · строки 95–99

```
96 Инициализирует — : bSucceeded(bSucceededIn) , Result(EOnlineErrorResult::Unknown)
98 Пустое тело функции.
```

<a id="sym-549280"></a>

## FOnlineError::FOnlineError

Plugins/Online/OnlineSubsystem/Source/Private/OnlineError.cpp, строка 101 · function

```
FOnlineError::FOnlineError(const FString & ErrorCodeIn)
```

AST · строки 101–106

```
102 Инициализирует — : bSucceeded(false) , Result(EOnlineErrorResult::FailExtended)
105 Вызывает SetFromErrorCode(ErrorCodeIn)
```

<a id="sym-549281"></a>

## FOnlineError::FOnlineError

Plugins/Online/OnlineSubsystem/Source/Private/OnlineError.cpp, строка 108 · function

```
FOnlineError::FOnlineError(FString && ErrorCodeIn)
```

AST · строки 108–113

```
109 Инициализирует — : bSucceeded(false) , Result(EOnlineErrorResult::FailExtended)
112 Вызывает SetFromErrorCode(MoveTemp(ErrorCodeIn))
```

<a id="sym-549282"></a>

## FOnlineError::FOnlineError

Plugins/Online/OnlineSubsystem/Source/Private/OnlineError.cpp, строка 115 · function

```
FOnlineError::FOnlineError(const FText & ErrorMessageIn)
```

AST · строки 115–120

```
116 Инициализирует — : bSucceeded(false) , Result(EOnlineErrorResult::FailExtended)
119 Вызывает SetFromErrorMessage(ErrorMessageIn)
```

<a id="sym-549283"></a>

## FOnlineError::SetFromErrorCode

Plugins/Online/OnlineSubsystem/Source/Private/OnlineError.cpp, строка 122 · function

```
void FOnlineError::SetFromErrorCode(const FString & ErrorCodeIn)
```

AST · строки 122–127

```
124 Записывает в ErrorCode значение ErrorCodeIn
125 Записывает в ErrorRaw значение ErrorCodeIn
126 Записывает в Result значение EOnlineErrorResult::FailExtended
```

<a id="sym-549284"></a>

## FOnlineError::SetFromErrorCode

Plugins/Online/OnlineSubsystem/Source/Private/OnlineError.cpp, строка 129 · function

```
void FOnlineError::SetFromErrorCode(FString && ErrorCodeIn)
```

AST · строки 129–134

```
131 Записывает в ErrorCode значение MoveTemp(ErrorCodeIn)
132 Записывает в ErrorRaw значение ErrorCode
133 Записывает в Result значение EOnlineErrorResult::FailExtended
```

<a id="sym-549285"></a>

## FOnlineError::SetFromErrorMessage

Plugins/Online/OnlineSubsystem/Source/Private/OnlineError.cpp, строка 136 · function

```
void FOnlineError::SetFromErrorMessage(const FText & ErrorMessageIn)
```

AST · строки 136–142

```
138 Записывает в ErrorMessage значение ErrorMessageIn
139 Записывает в ErrorCode значение FTextInspector::GetKey(ErrorMessageIn).Get(GetGenericErrorCode())
140 Записывает в ErrorRaw значение ErrorMessageIn.ToString()
141 Записывает в Result значение EOnlineErrorResult::FailExtended
```

<a id="sym-549286"></a>

## FOnlineError::GetGenericErrorCode

Plugins/Online/OnlineSubsystem/Source/Private/OnlineError.cpp, строка 144 · function

```
const FString FOnlineError::GetGenericErrorCode()
```

Возвращает результат TEXT с аргументами "GenericError". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 144–147

```
146 Возвращает TEXT("GenericError")
```

<a id="sym-549287"></a>

## FOnlineError::ToLogString

Plugins/Online/OnlineSubsystem/Source/Private/OnlineError.cpp, строка 149 · function

```
FString FOnlineError::ToLogString() const
```

AST · строки 149–160

```
151 Если (bSucceeded)
153   Возвращает TEXT("Succeeded")
155 Иначе
157   Возвращает FString::Printf(TEXT("Failure ErrorCode=%s, Message=%s, Raw=%s"), *ErrorCode, *ErrorMessage.ToString(), *ErrorRaw)
```

<a id="sym-549288"></a>

## FOnlineError::DefaultErrorCode

Plugins/Online/OnlineSubsystem/Source/Private/OnlineError.cpp, строка 162 · function

```
FString FOnlineError::DefaultErrorCode(EOnlineErrorResult Result)
```

AST · строки 162–206

```
164 Выбор ветви — switch (Result)
166   Ветка EOnlineErrorResult::Success
167     Возвращает FString()
168   Ветка EOnlineErrorResult::NoConnection
169     Возвращает FString(TEXT("no_connection"))
170   Ветка EOnlineErrorResult::RequestFailure
171     Возвращает FString(TEXT("request_failure"))
172   Ветка EOnlineErrorResult::InvalidCreds
173     Возвращает FString(TEXT("invalid_creds"))
174   Ветка EOnlineErrorResult::InvalidUser
175     Возвращает FString(TEXT("invalid_user"))
176   Ветка EOnlineErrorResult::InvalidAuth
177     Возвращает FString(TEXT("invalid_auth"))
178   Ветка EOnlineErrorResult::AccessDenied
179     Возвращает FString(TEXT("access_denied"))
180   Ветка EOnlineErrorResult::TooManyRequests
181     Возвращает FString(TEXT("too_many_requests"))
182   Ветка EOnlineErrorResult::AlreadyPending
183     Возвращает FString(TEXT("already_pending"))
184   Ветка EOnlineErrorResult::InvalidParams
185     Возвращает FString(TEXT("invalid_params"))
186   Ветка EOnlineErrorResult::CantParse
187     Возвращает FString(TEXT("cant_parse"))
188   Ветка EOnlineErrorResult::InvalidResults
189     Возвращает FString(TEXT("invalid_results"))
190   Ветка EOnlineErrorResult::IncompatibleVersion
191     Возвращает FString(TEXT("incompatible_version"))
192   Ветка EOnlineErrorResult::NotConfigured
193     Возвращает FString(TEXT("not_configured"))
194   Ветка EOnlineErrorResult::NotImplemented
195     Возвращает FString(TEXT("not_implemented"))
196   Ветка EOnlineErrorResult::MissingInterface
197     Возвращает FString(TEXT("missing_interface"))
198   Ветка EOnlineErrorResult::Canceled
199     Возвращает FString(TEXT("canceled"))
200   Ветка EOnlineErrorResult::FailExtended
201     Возвращает FString(TEXT("fail_extended"))
202   Ветка EOnlineErrorResult::MismatchedUser
203     Возвращает FString(TEXT("mismatched_user"))
204 Операция — ;
205 Возвращает FString(TEXT("unknown_error_result"))
```

<a id="sym-549289"></a>

## FOnlineError::DefaultErrorMsg

Plugins/Online/OnlineSubsystem/Source/Private/OnlineError.cpp, строка 208 · function

```
FText FOnlineError::DefaultErrorMsg(EOnlineErrorResult Result)
```

AST · строки 208–252

```
210 Выбор ветви — switch (Result)
212   Ветка EOnlineErrorResult::Success
213     Возвращает FText::GetEmpty()
214   Ветка EOnlineErrorResult::NoConnection
215     Возвращает LOCTEXT("NotConnected", "No valid connection")
216   Ветка EOnlineErrorResult::RequestFailure
217     Возвращает LOCTEXT("RequestFailure", "Failed to send request")
218   Ветка EOnlineErrorResult::InvalidCreds
219     Возвращает LOCTEXT("InvalidCreds", "Invalid credentials")
220   Ветка EOnlineErrorResult::InvalidUser
221     Возвращает LOCTEXT("InvalidUser", "No valid user")
222   Ветка EOnlineErrorResult::InvalidAuth
223     Возвращает LOCTEXT("InvalidAuth", "No valid auth")
224   Ветка EOnlineErrorResult::AccessDenied
225     Возвращает LOCTEXT("AccessDenied", "Access denied")
226   Ветка EOnlineErrorResult::TooManyRequests
227     Возвращает LOCTEXT("TooManyRequests", "Too many requests")
228   Ветка EOnlineErrorResult::AlreadyPending
229     Возвращает LOCTEXT("AlreadyPending", "Request already pending")
230   Ветка EOnlineErrorResult::InvalidParams
231     Возвращает LOCTEXT("InvalidParams", "Invalid params specified")
232   Ветка EOnlineErrorResult::CantParse
233     Возвращает LOCTEXT("CantParse", "Cannot parse results")
234   Ветка EOnlineErrorResult::InvalidResults
235     Возвращает LOCTEXT("InvalidResults", "Results were invalid")
236   Ветка EOnlineErrorResult::IncompatibleVersion
237     Возвращает LOCTEXT("IncompatibleVersion", "Incompatible client version")
238   Ветка EOnlineErrorResult::NotConfigured
239     Возвращает LOCTEXT("NotConfigured", "No valid configuration")
240   Ветка EOnlineErrorResult::NotImplemented
241     Возвращает LOCTEXT("NotImplemented", "Not implemented")
242   Ветка EOnlineErrorResult::MissingInterface
243     Возвращает LOCTEXT("MissingInterface", "Interface not found")
244   Ветка EOnlineErrorResult::Canceled
245     Возвращает LOCTEXT("Canceled", "Operation was canceled")
246   Ветка EOnlineErrorResult::FailExtended
247     Возвращает LOCTEXT("FailExtended", "Extended error")
248   Ветка EOnlineErrorResult::MismatchedUser
249     Возвращает LOCTEXT("MismatchedUser", "Title/Store ID Mismatch")
250 Операция — ;
251 Возвращает LOCTEXT("Unknown", "Unknown error")
```

<a id="sym-549290"></a>

## FOnlineError::CreateError

Plugins/Online/OnlineSubsystem/Source/Private/OnlineError.cpp, строка 254 · function

```
FOnlineError FOnlineError::CreateError(const FString & ErrorNamespace,EOnlineErrorResult Result)
```

AST · строки 254–257

```
256 Возвращает CreateError(ErrorNamespace, Result, DefaultErrorCode(Result), DefaultErrorMsg(Result))
```

<a id="sym-549291"></a>

## FOnlineError::CreateError

Plugins/Online/OnlineSubsystem/Source/Private/OnlineError.cpp, строка 259 · function

```
FOnlineError FOnlineError::CreateError(const FString & ErrorNamespace,EOnlineErrorResult Result,const FString & ErrorCode,const FText & ErrorMessage)
```

AST · строки 259–272

```
261 Объявляет — FOnlineError Error(Result, ErrorCode, ErrorMessage);
262 Если (!Error.GetErrorCode().IsEmpty() && !Error.GetErrorCode().Contains(TEXT("com.")))
264   Объявляет — FString Namespace(ErrorNamespace.IsEmpty() ? GetDefaultErrorNamespace() : ErrorNamespace);
265   Вызывает Namespace.Append(TEXT("."))
268   Вызывает Error.SetErrorCode(Namespace + Error.GetErrorCode())
271 Возвращает Error
```

<a id="sym-549292"></a>

## FOnlineError::GetDefaultErrorNamespace

Plugins/Online/OnlineSubsystem/Source/Private/OnlineError.cpp, строка 274 · function

```
const FString & FOnlineError::GetDefaultErrorNamespace()
```

Границы Ctags · строки 274–278

```
276 Объявляет — static FString DefaultNamespace(TEXT(ONLINE_ERROR_NAMESPACE));
277 Возвращает DefaultNamespace
```

<a id="sym-549293"></a>

## FOnlineError::GetErrorLegacy

Plugins/Online/OnlineSubsystem/Source/Private/OnlineError.cpp, строка 280 · function

```
FString FOnlineError::GetErrorLegacy()
```

AST · строки 280–283

```
282 Возвращает FString::Printf(TEXT("errorpath=%s errormessage=%s"), *GetErrorCode(), *GetErrorMessage().ToString())
```

<a id="sym-549294"></a>

## ToDebugString

Plugins/Online/OnlineSubsystem/Source/Private/OnlineIdentityInterface.cpp, строка 5 · function

```
FString ToDebugString(IOnlineIdentity::EPrivilegeResults PrivilegeResults)
```

AST · строки 5–29

```
7 Если (PrivilegeResults == IOnlineIdentity::EPrivilegeResults::NoFailures)
9   Возвращает TEXT("NoFailures")
11 Иначе
13   Объявляет — TArray<FString> ResultNames;
14   Если ((uint32)PrivilegeResults & (uint32)IOnlineIdentity::EPrivilegeResults::RequiredPatchAvailable)
14     Вызывает ResultNames.Emplace(TEXT("RequiredPatchAvailable"))
15   Если ((uint32)PrivilegeResults & (uint32)IOnlineIdentity::EPrivilegeResults::RequiredSystemUpdate)
15     Вызывает ResultNames.Emplace(TEXT("RequiredSystemUpdate"))
16   Если ((uint32)PrivilegeResults & (uint32)IOnlineIdentity::EPrivilegeResults::AgeRestrictionFailure)
16     Вызывает ResultNames.Emplace(TEXT("AgeRestrictionFailure"))
17   Если ((uint32)PrivilegeResults & (uint32)IOnlineIdentity::EPrivilegeResults::AccountTypeFailure)
17     Вызывает ResultNames.Emplace(TEXT("AccountTypeFailure"))
18   Если ((uint32)PrivilegeResults & (uint32)IOnlineIdentity::EPrivilegeResults::UserNotFound)
18     Вызывает ResultNames.Emplace(TEXT("UserNotFound"))
19   Если ((uint32)PrivilegeResults & (uint32)IOnlineIdentity::EPrivilegeResults::UserNotLoggedIn)
19     Вызывает ResultNames.Emplace(TEXT("UserNotLoggedIn"))
20   Если ((uint32)PrivilegeResults & (uint32)IOnlineIdentity::EPrivilegeResults::ChatRestriction)
20     Вызывает ResultNames.Emplace(TEXT("ChatRestriction"))
21   Если ((uint32)PrivilegeResults & (uint32)IOnlineIdentity::EPrivilegeResults::UGCRestriction)
21     Вызывает ResultNames.Emplace(TEXT("UGCRestriction"))
22   Если ((uint32)PrivilegeResults & (uint32)IOnlineIdentity::EPrivilegeResults::GenericFailure)
22     Вызывает ResultNames.Emplace(TEXT("GenericFailure"))
23   Если ((uint32)PrivilegeResults & (uint32)IOnlineIdentity::EPrivilegeResults::OnlinePlayRestricted)
23     Вызывает ResultNames.Emplace(TEXT("OnlinePlayRestricted"))
24   Если ((uint32)PrivilegeResults & (uint32)IOnlineIdentity::EPrivilegeResults::NetworkConnectionUnavailable)
24     Вызывает ResultNames.Emplace(TEXT("NetworkConnectionUnavailable"))
25   Вызывает check((uint32)PrivilegeResults < ((uint32)IOnlineIdentity::EPrivilegeResults::NetworkConnectionUnavailable << 1))
27   Возвращает FString::Join(ResultNames, TEXT(" | "))
```

<a id="sym-549295"></a>

## ToDebugString

Plugins/Online/OnlineSubsystem/Source/Private/OnlineIdentityInterface.cpp, строка 31 · function

```
FString ToDebugString(EUserPrivileges::Type UserPrivilege)
```

AST · строки 31–42

```
33 Выбор ветви — switch (UserPrivilege)
35   Ветка EUserPrivileges::CanPlay
35     Возвращает TEXT("CanPlay")
36   Ветка EUserPrivileges::CanPlayOnline
36     Возвращает TEXT("CanPlayOnline")
37   Ветка EUserPrivileges::CanCommunicateOnline
37     Возвращает TEXT("CanCommunicateOnline")
38   Ветка EUserPrivileges::CanUseUserGeneratedContent
38     Возвращает TEXT("CanUseUserGeneratedContent")
39   Ветка EUserPrivileges::CanUserCrossPlay
39     Возвращает TEXT("CanUserCrossPlay")
40   Ветка default
40     Возвращает TEXT("Unknown")
```

<a id="sym-549296"></a>

## ToDebugString

Plugins/Online/OnlineSubsystem/Source/Private/OnlineIdentityInterface.cpp, строка 44 · function

```
FString ToDebugString(const FControllerPairingChangedUserInfo & ControllerPairingChangedUserInfo)
```

AST · строки 44–47

```
46 Возвращает FString::Printf(TEXT("[%s, %d devices]"), *ControllerPairingChangedUserInfo.User.ToDebugString(), ControllerPairingChangedUserInfo.ControllersRemaining)
```

<a id="sym-549297"></a>

## IOnlineIdentity::GetPlatformUserIdFromLocalUserNum

Plugins/Online/OnlineSubsystem/Source/Private/OnlineIdentityInterface.cpp, строка 49 · function

```
FPlatformUserId IOnlineIdentity::GetPlatformUserIdFromLocalUserNum(int32 LocalUserNum) const
```

AST · строки 49–57

```
51 Если (LocalUserNum >= 0 && LocalUserNum < MAX_LOCAL_PLAYERS)
53   Возвращает FPlatformMisc::GetPlatformUserForUserIndex(LocalUserNum)
56 Возвращает PLATFORMUSERID_NONE
```

<a id="sym-549298"></a>

## IOnlineIdentity::GetLocalUserNumFromPlatformUserId

Plugins/Online/OnlineSubsystem/Source/Private/OnlineIdentityInterface.cpp, строка 59 · function

```
int32 IOnlineIdentity::GetLocalUserNumFromPlatformUserId(FPlatformUserId PlatformUserId) const
```

AST · строки 59–69

```
61 Объявляет — int32 Index = FPlatformMisc::GetUserIndexForPlatformUser(PlatformUserId);
63 Если (Index >= 0 && Index < MAX_LOCAL_PLAYERS)
65   Возвращает Index
68 Возвращает INDEX_NONE
```

<a id="sym-549299"></a>

## FVariantData::FVariantData

Plugins/Online/OnlineSubsystem/Source/Private/OnlineKeyValuePair.cpp, строка 17 · function

```
FVariantData::FVariantData(const FVariantData & Other)
```

AST · строки 17–38

```
18 Инициализирует — : Type(EOnlineKeyValuePairDataType::Empty)
21 Если (Other.Type == EOnlineKeyValuePairDataType::String)
23   Вызывает SetValue(Other.Value.AsTCHAR)
25 Иначе
25   Если (Other.Type == EOnlineKeyValuePairDataType::Json)
27     Вызывает SetJsonValueFromString(Other.Value.AsTCHAR)
29   Иначе
29     Если (Other.Type == EOnlineKeyValuePairDataType::Blob)
31       Вызывает SetValue(Other.Value.AsBlob.BlobSize, Other.Value.AsBlob.BlobData)
33     Иначе
36       Вызывает FMemory::Memcpy(this, &Other, sizeof(FVariantData))
```

<a id="sym-549300"></a>

## FVariantData::FVariantData

Plugins/Online/OnlineSubsystem/Source/Private/OnlineKeyValuePair.cpp, строка 40 · function

```
FVariantData::FVariantData(FVariantData && Other)
```

AST · строки 40–50

```
41 Инициализирует — : Type(EOnlineKeyValuePairDataType::Empty)
44 Вызывает FMemory::Memcpy(this, &Other, sizeof(FVariantData))
47 Записывает в Other.Type значение EOnlineKeyValuePairDataType::Empty
49 Вызывает Other.Empty()
```

<a id="sym-549301"></a>

## FVariantData::operator =

Plugins/Online/OnlineSubsystem/Source/Private/OnlineKeyValuePair.cpp, строка 57 · function

```
FVariantData & FVariantData::operator =(const FVariantData & Other)
```

Границы Ctags · строки 57–82

```
59 Если (this != &Other)
62   Если (Other.Type == EOnlineKeyValuePairDataType::String)
64     Вызывает SetValue(Other.Value.AsTCHAR)
66   Иначе
66     Если (Other.Type == EOnlineKeyValuePairDataType::Json)
68       Вызывает SetJsonValueFromString(Other.Value.AsTCHAR)
70     Иначе
70       Если (Other.Type == EOnlineKeyValuePairDataType::Blob)
72         Вызывает SetValue(Other.Value.AsBlob.BlobSize, Other.Value.AsBlob.BlobData)
74       Иначе
76         Вызывает Empty()
78         Вызывает FMemory::Memcpy(this, &Other, sizeof(FVariantData))
81 Возвращает *this
```

<a id="sym-549302"></a>

## FVariantData::operator =

Plugins/Online/OnlineSubsystem/Source/Private/OnlineKeyValuePair.cpp, строка 84 · function

```
FVariantData & FVariantData::operator =(FVariantData && Other)
```

Границы Ctags · строки 84–98

```
86 Если (this != &Other)
89   Вызывает FMemory::Memcpy(this, &Other, sizeof(FVariantData))
92   Записывает в Other.Type значение EOnlineKeyValuePairDataType::Empty
94   Вызывает Other.Empty()
97 Возвращает *this
```

<a id="sym-549303"></a>

## FVariantData::SetValue

Plugins/Online/OnlineSubsystem/Source/Private/OnlineKeyValuePair.cpp, строка 105 · function

```
void FVariantData::SetValue(const TCHAR * InData)
```

AST · строки 105–124

```
107 Вызывает Empty()
108 Записывает в Type значение EOnlineKeyValuePairDataType::String
109 Если (InData != nullptr)
111   Объявляет — int32 StrLen = FCString::Strlen(InData);
113   Записывает в Value.AsTCHAR значение new TCHAR[StrLen + 1]
114   Если (StrLen > 0)
117     Вызывает FCString::Strncpy(Value.AsTCHAR, InData, StrLen + 1)
119   Иначе
121     Записывает в Value.AsTCHAR[0] значение TEXT('\0')
```

<a id="sym-549304"></a>

## FVariantData::SetValue

Plugins/Online/OnlineSubsystem/Source/Private/OnlineKeyValuePair.cpp, строка 131 · function

```
void FVariantData::SetValue(const FString & InData)
```

Передаёт управление SetValue с аргументами *InData. Сам вызов записан как отдельная инструкция.

AST · строки 131–134

```
133 Вызывает SetValue(*InData)
```

<a id="sym-549305"></a>

## FVariantData::SetValue

Plugins/Online/OnlineSubsystem/Source/Private/OnlineKeyValuePair.cpp, строка 141 · function

```
void FVariantData::SetValue(int32 InData)
```

AST · строки 141–146

```
143 Вызывает Empty()
144 Записывает в Type значение EOnlineKeyValuePairDataType::Int32
145 Записывает в Value.AsInt значение InData
```

<a id="sym-549306"></a>

## FVariantData::SetValue

Plugins/Online/OnlineSubsystem/Source/Private/OnlineKeyValuePair.cpp, строка 153 · function

```
void FVariantData::SetValue(uint32 InData)
```

AST · строки 153–158

```
155 Вызывает Empty()
156 Записывает в Type значение EOnlineKeyValuePairDataType::UInt32
157 Записывает в Value.AsUInt значение InData
```

<a id="sym-549307"></a>

## FVariantData::SetValue

Plugins/Online/OnlineSubsystem/Source/Private/OnlineKeyValuePair.cpp, строка 165 · function

```
void FVariantData::SetValue(bool InData)
```

AST · строки 165–170

```
167 Вызывает Empty()
168 Записывает в Type значение EOnlineKeyValuePairDataType::Bool
169 Записывает в Value.AsBool значение InData
```

<a id="sym-549308"></a>

## FVariantData::SetValue

Plugins/Online/OnlineSubsystem/Source/Private/OnlineKeyValuePair.cpp, строка 177 · function

```
void FVariantData::SetValue(double InData)
```

AST · строки 177–182

```
179 Вызывает Empty()
180 Записывает в Type значение EOnlineKeyValuePairDataType::Double
181 Записывает в Value.AsDouble значение InData
```

<a id="sym-549309"></a>

## FVariantData::SetValue

Plugins/Online/OnlineSubsystem/Source/Private/OnlineKeyValuePair.cpp, строка 189 · function

```
void FVariantData::SetValue(float InData)
```

AST · строки 189–194

```
191 Вызывает Empty()
192 Записывает в Type значение EOnlineKeyValuePairDataType::Float
193 Записывает в Value.AsFloat значение InData
```

<a id="sym-549310"></a>

## FVariantData::SetValue

Plugins/Online/OnlineSubsystem/Source/Private/OnlineKeyValuePair.cpp, строка 201 · function

```
void FVariantData::SetValue(const TArray<uint8> & InData)
```

AST · строки 201–204

```
203 Вызывает SetValue((uint32)InData.Num(), (const uint8*)InData.GetData())
```

<a id="sym-549311"></a>

## FVariantData::SetValue

Plugins/Online/OnlineSubsystem/Source/Private/OnlineKeyValuePair.cpp, строка 212 · function

```
void FVariantData::SetValue(uint32 Size,const uint8 * InData)
```

AST · строки 212–223

```
214 Вызывает Empty()
215 Записывает в Type значение EOnlineKeyValuePairDataType::Blob
216 Если (Size > 0)
219   Записывает в Value.AsBlob.BlobSize значение Size
220   Записывает в Value.AsBlob.BlobData значение new uint8[Size]
221   Вызывает FMemory::Memcpy(Value.AsBlob.BlobData, InData, Size)
```

<a id="sym-549312"></a>

## FVariantData::SetValue

Plugins/Online/OnlineSubsystem/Source/Private/OnlineKeyValuePair.cpp, строка 230 · function

```
void FVariantData::SetValue(int64 InData)
```

AST · строки 230–235

```
232 Вызывает Empty()
233 Записывает в Type значение EOnlineKeyValuePairDataType::Int64
234 Записывает в Value.AsInt64 значение InData
```

<a id="sym-549313"></a>

## FVariantData::SetValue

Plugins/Online/OnlineSubsystem/Source/Private/OnlineKeyValuePair.cpp, строка 242 · function

```
void FVariantData::SetValue(uint64 InData)
```

AST · строки 242–247

```
244 Вызывает Empty()
245 Записывает в Type значение EOnlineKeyValuePairDataType::UInt64
246 Записывает в Value.AsUInt64 значение InData
```

<a id="sym-549314"></a>

## FVariantData::SetValue

Plugins/Online/OnlineSubsystem/Source/Private/OnlineKeyValuePair.cpp, строка 254 · function

```
void FVariantData::SetValue(const TSharedRef<FJsonObject> & InData)
```

AST · строки 254–260

```
256 Объявляет — FString SerializedData;
257 Объявляет — auto Writer = TJsonWriterFactory<TCHAR, TCondensedJsonPrintPolicy<TCHAR>>::Create(&SerializedData);
258 Вызывает FJsonSerializer::Serialize(InData, Writer)
259 Вызывает SetJsonValueFromString(SerializedData)
```

<a id="sym-549315"></a>

## FVariantData::SetJsonValueFromString

Plugins/Online/OnlineSubsystem/Source/Private/OnlineKeyValuePair.cpp, строка 267 · function

```
void FVariantData::SetJsonValueFromString(const FString & InData)
```

AST · строки 267–271

```
269 Вызывает SetValue(InData)
270 Записывает в Type значение EOnlineKeyValuePairDataType::Json
```

<a id="sym-549316"></a>

## FVariantData::GetValue

Plugins/Online/OnlineSubsystem/Source/Private/OnlineKeyValuePair.cpp, строка 278 · function

```
void FVariantData::GetValue(FString & OutData) const
```

AST · строки 278–288

```
280 Если ((Type == EOnlineKeyValuePairDataType::String || Type == EOnlineKeyValuePairDataType::Json) && Value.AsTCHAR != nullptr)
282   Записывает в OutData значение Value.AsTCHAR
284 Иначе
286   Вызывает OutData.Reset()
```

<a id="sym-549317"></a>

## FVariantData::GetValue

Plugins/Online/OnlineSubsystem/Source/Private/OnlineKeyValuePair.cpp, строка 295 · function

```
void FVariantData::GetValue(int32 & OutData) const
```

AST · строки 295–305

```
297 Если (Type == EOnlineKeyValuePairDataType::Int32)
299   Записывает в OutData значение Value.AsInt
301 Иначе
303   Записывает в OutData значение 0
```

<a id="sym-549318"></a>

## FVariantData::GetValue

Plugins/Online/OnlineSubsystem/Source/Private/OnlineKeyValuePair.cpp, строка 312 · function

```
void FVariantData::GetValue(uint32 & OutData) const
```

AST · строки 312–322

```
314 Если (Type == EOnlineKeyValuePairDataType::UInt32)
316   Записывает в OutData значение Value.AsUInt
318 Иначе
320   Записывает в OutData значение 0
```

<a id="sym-549319"></a>

## FVariantData::GetValue

Plugins/Online/OnlineSubsystem/Source/Private/OnlineKeyValuePair.cpp, строка 329 · function

```
void FVariantData::GetValue(bool & OutData) const
```

AST · строки 329–339

```
331 Если (Type == EOnlineKeyValuePairDataType::Bool)
333   Записывает в OutData значение Value.AsBool
335 Иначе
337   Записывает в OutData значение false
```

<a id="sym-549320"></a>

## FVariantData::GetValue

Plugins/Online/OnlineSubsystem/Source/Private/OnlineKeyValuePair.cpp, строка 346 · function

```
void FVariantData::GetValue(int64 & OutData) const
```

AST · строки 346–356

```
348 Если (Type == EOnlineKeyValuePairDataType::Int64)
350   Записывает в OutData значение Value.AsInt64
352 Иначе
354   Записывает в OutData значение 0
```

<a id="sym-549321"></a>

## FVariantData::GetValue

Plugins/Online/OnlineSubsystem/Source/Private/OnlineKeyValuePair.cpp, строка 363 · function

```
void FVariantData::GetValue(uint64 & OutData) const
```

AST · строки 363–373

```
365 Если (Type == EOnlineKeyValuePairDataType::UInt64)
367   Записывает в OutData значение Value.AsUInt64
369 Иначе
371   Записывает в OutData значение 0
```

<a id="sym-549322"></a>

## FVariantData::GetValue

Plugins/Online/OnlineSubsystem/Source/Private/OnlineKeyValuePair.cpp, строка 380 · function

```
void FVariantData::GetValue(float & OutData) const
```

AST · строки 380–390

```
382 Если (Type == EOnlineKeyValuePairDataType::Float)
384   Записывает в OutData значение Value.AsFloat
386 Иначе
388   Записывает в OutData значение 0.f
```

<a id="sym-549323"></a>

## FVariantData::GetValue

Plugins/Online/OnlineSubsystem/Source/Private/OnlineKeyValuePair.cpp, строка 399 · function

```
void FVariantData::GetValue(uint32 & OutSize,uint8 ** OutData) const
```

AST · строки 399–413

```
401 Если (Type == EOnlineKeyValuePairDataType::Blob)
403   Записывает в OutSize значение Value.AsBlob.BlobSize
405   Записывает в *OutData значение new uint8[OutSize]
406   Вызывает FMemory::Memcpy(*OutData, Value.AsBlob.BlobData, OutSize)
408 Иначе
410   Записывает в OutSize значение 0
411   Записывает в *OutData значение nullptr
```

<a id="sym-549324"></a>

## FVariantData::GetValue

Plugins/Online/OnlineSubsystem/Source/Private/OnlineKeyValuePair.cpp, строка 420 · function

```
void FVariantData::GetValue(TArray<uint8> & OutData) const
```

AST · строки 420–434

```
422 Если (Type == EOnlineKeyValuePairDataType::Blob)
425   Вызывает OutData.Empty(Value.AsBlob.BlobSize)
426   Вызывает OutData.AddUninitialized(Value.AsBlob.BlobSize)
428   Вызывает FMemory::Memcpy(OutData.GetData(), Value.AsBlob.BlobData, Value.AsBlob.BlobSize)
430 Иначе
432   Вызывает OutData.Empty()
```

<a id="sym-549325"></a>

## FVariantData::GetValue

Plugins/Online/OnlineSubsystem/Source/Private/OnlineKeyValuePair.cpp, строка 441 · function

```
void FVariantData::GetValue(double & OutData) const
```

AST · строки 441–451

```
443 Если (Type == EOnlineKeyValuePairDataType::Double)
445   Записывает в OutData значение Value.AsDouble
447 Иначе
449   Записывает в OutData значение 0.0
```

<a id="sym-549326"></a>

## FVariantData::GetValue

Plugins/Online/OnlineSubsystem/Source/Private/OnlineKeyValuePair.cpp, строка 458 · function

```
void FVariantData::GetValue(TSharedPtr<FJsonObject> & OutData) const
```

AST · строки 458–474

```
460 Если (Type == EOnlineKeyValuePairDataType::Json)
462   Объявляет — FString SerializedData;
463   Объявляет — auto Reader = TJsonReaderFactory<TCHAR>::Create(Value.AsTCHAR);
464   Если (!FJsonSerializer::Deserialize(Reader, OutData))
466     Записывает в OutData значение MakeShared<FJsonObject>()
467     Вызывает UE_LOG_ONLINE(Warning, TEXT("Invalid serialized json in FVariantData: %s"), Value.AsTCHAR)
470 Иначе
472   Записывает в OutData значение MakeShared<FJsonObject>()
```

<a id="sym-549327"></a>

## FVariantData::GetValue

Plugins/Online/OnlineSubsystem/Source/Private/OnlineKeyValuePair.cpp, строка 481 · function

```
void FVariantData::GetValue(TArray<TSharedPtr<FJsonValue>> & OutData) const
```

AST · строки 481–493

```
483 Если (Type == EOnlineKeyValuePairDataType::Json)
485   Объявляет — FString SerializedData;
486   Объявляет — auto Reader = TJsonReaderFactory<TCHAR>::Create(Value.AsTCHAR);
487   Если (!FJsonSerializer::Deserialize(Reader, OutData))
489     Вызывает UE_LOG_ONLINE(Warning, TEXT("Invalid serialized json in FVariantData: %s, Error: %s"), Value.AsTCHAR, *Reader->GetErrorMessage())
```

<a id="sym-549328"></a>

## GetStringDigitCount

Plugins/Online/OnlineSubsystem/Source/Private/OnlineKeyValuePair.cpp, строка 496 · function

```
int GetStringDigitCount(int64 Value)
```

AST · строки 496–507

```
498 Если (Value < 0)
500   Объявляет — const int SignLength = 1;
501   Возвращает int(FMath::CeilToInt64(FMath::LogX(10.f, -Value)) + SignLength)
503 Иначе
505   Возвращает int(FMath::CeilToInt64(FMath::LogX(10.f, Value)))
```

<a id="sym-549329"></a>

## GetStringDigitCount

Plugins/Online/OnlineSubsystem/Source/Private/OnlineKeyValuePair.cpp, строка 509 · function

```
int GetStringDigitCount(uint64 Value)
```

AST · строки 509–512

```
511 Возвращает int(FMath::CeilToInt64(FMath::LogX(10.f, Value)))
```

<a id="sym-549330"></a>

## GetStringDigitCount

Plugins/Online/OnlineSubsystem/Source/Private/OnlineKeyValuePair.cpp, строка 514 · function

```
int GetStringDigitCount(int32 Value)
```

AST · строки 514–517

```
516 Возвращает GetStringDigitCount(static_cast<int64>(Value))
```

<a id="sym-549331"></a>

## GetStringDigitCount

Plugins/Online/OnlineSubsystem/Source/Private/OnlineKeyValuePair.cpp, строка 519 · function

```
int GetStringDigitCount(uint32 Value)
```

AST · строки 519–522

```
521 Возвращает GetStringDigitCount(static_cast<uint64>(Value))
```

<a id="sym-549332"></a>

## FVariantData::GetEstimatedMaxEscapedStringSize

Plugins/Online/OnlineSubsystem/Source/Private/OnlineKeyValuePair.cpp, строка 525 · function

```
int FVariantData::GetEstimatedMaxEscapedStringSize() const
```

AST · строки 525–607

```
527 Если (CachedEstimatedMaxEscapedStringSize != 0)
529   Возвращает CachedEstimatedMaxEscapedStringSize
532 Выбор ветви — switch (Type)
534   Ветка EOnlineKeyValuePairDataType::Bool
537     Записывает в CachedEstimatedMaxEscapedStringSize значение 5
538     Выходит из ближайшего цикла или switch — break;
541   Ветка EOnlineKeyValuePairDataType::Float
544     Объявляет — const int MaxDigits = 3 + FLT_MANT_DIG - FLT_MIN_EXP;
545     Записывает в CachedEstimatedMaxEscapedStringSize значение MaxDigits
546     Выходит из ближайшего цикла или switch — break;
549   Ветка EOnlineKeyValuePairDataType::Double
552     Объявляет — const int MaxDigits = 3 + DBL_MANT_DIG - DBL_MIN_EXP;
553     Записывает в CachedEstimatedMaxEscapedStringSize значение MaxDigits
554     Выходит из ближайшего цикла или switch — break;
557   Ветка EOnlineKeyValuePairDataType::Int32
559     Записывает в CachedEstimatedMaxEscapedStringSize значение GetStringDigitCount(Value.AsInt)
560     Выходит из ближайшего цикла или switch — break;
563   Ветка EOnlineKeyValuePairDataType::UInt32
565     Записывает в CachedEstimatedMaxEscapedStringSize значение GetStringDigitCount(Value.AsUInt)
566     Выходит из ближайшего цикла или switch — break;
569   Ветка EOnlineKeyValuePairDataType::Int64
571     Записывает в CachedEstimatedMaxEscapedStringSize значение GetStringDigitCount(Value.AsInt64)
572     Выходит из ближайшего цикла или switch — break;
575   Ветка EOnlineKeyValuePairDataType::UInt64
577     Записывает в CachedEstimatedMaxEscapedStringSize значение GetStringDigitCount(Value.AsUInt64)
578     Выходит из ближайшего цикла или switch — break;
581   Ветка EOnlineKeyValuePairDataType::Json
582   Ветка EOnlineKeyValuePairDataType::String
584     Вызывает check(Value.AsTCHAR)
587     Цикл — for (TCHAR* CharIt = Value.AsTCHAR; *CharIt; ++CharIt)
589       Объявляет — const int NumQuotes = *CharIt == TEXT('"');
590       Объявляет — const int NumBackSlash = (*CharIt == TEXT('\\')) * 2;
591       Обновляет CachedEstimatedMaxEscapedStringSize операцией += с 1 + NumQuotes + NumBackSlash
593     Выходит из ближайшего цикла или switch — break;
596   Ветка EOnlineKeyValuePairDataType::Empty
597   Ветка EOnlineKeyValuePairDataType::Blob
598   Ветка default
601     Записывает в CachedEstimatedMaxEscapedStringSize значение 0
602     Выходит из ближайшего цикла или switch — break;
606 Возвращает CachedEstimatedMaxEscapedStringSize
```

<a id="sym-549333"></a>

## FVariantData::Increment

Plugins/Online/OnlineSubsystem/Source/Private/OnlineKeyValuePair.cpp, строка 612 · function

```
void FVariantData::Increment()
```

AST · строки 612–636

```
614 Вызывает checkSlow(IsNumeric())
615 Выбор ветви — switch (Type)
617   Ветка EOnlineKeyValuePairDataType::Int32
618     Вызывает Increment<int32, EOnlineKeyValuePairDataType::Int32>(1)
619     Выходит из ближайшего цикла или switch — break;
620   Ветка EOnlineKeyValuePairDataType::UInt32
621     Вызывает Increment<uint32, EOnlineKeyValuePairDataType::UInt32>(1)
622     Выходит из ближайшего цикла или switch — break;
623   Ветка EOnlineKeyValuePairDataType::Int64
624     Вызывает Increment<int64, EOnlineKeyValuePairDataType::Int64>(1)
625     Выходит из ближайшего цикла или switch — break;
626   Ветка EOnlineKeyValuePairDataType::UInt64
627     Вызывает Increment<uint64, EOnlineKeyValuePairDataType::UInt64>(1)
628     Выходит из ближайшего цикла или switch — break;
629   Ветка EOnlineKeyValuePairDataType::Double
630     Вызывает Increment<double, EOnlineKeyValuePairDataType::Double>(1.0)
631     Выходит из ближайшего цикла или switch — break;
632   Ветка EOnlineKeyValuePairDataType::Float
633     Вызывает Increment<float, EOnlineKeyValuePairDataType::Float>(1.0)
634     Выходит из ближайшего цикла или switch — break;
```

<a id="sym-549334"></a>

## FVariantData::Decrement

Plugins/Online/OnlineSubsystem/Source/Private/OnlineKeyValuePair.cpp, строка 641 · function

```
void FVariantData::Decrement()
```

AST · строки 641–665

```
643 Вызывает checkSlow(IsNumeric())
644 Выбор ветви — switch (Type)
646   Ветка EOnlineKeyValuePairDataType::Int32
647     Вызывает Decrement<int32, EOnlineKeyValuePairDataType::Int32>(1)
648     Выходит из ближайшего цикла или switch — break;
649   Ветка EOnlineKeyValuePairDataType::UInt32
650     Вызывает Decrement<uint32, EOnlineKeyValuePairDataType::UInt32>(1)
651     Выходит из ближайшего цикла или switch — break;
652   Ветка EOnlineKeyValuePairDataType::Int64
653     Вызывает Decrement<int64, EOnlineKeyValuePairDataType::Int64>(1)
654     Выходит из ближайшего цикла или switch — break;
655   Ветка EOnlineKeyValuePairDataType::UInt64
656     Вызывает Decrement<uint64, EOnlineKeyValuePairDataType::UInt64>(1)
657     Выходит из ближайшего цикла или switch — break;
658   Ветка EOnlineKeyValuePairDataType::Double
659     Вызывает Decrement<double, EOnlineKeyValuePairDataType::Double>(1.0)
660     Выходит из ближайшего цикла или switch — break;
661   Ветка EOnlineKeyValuePairDataType::Float
662     Вызывает Decrement<float, EOnlineKeyValuePairDataType::Float>(1.0)
663     Выходит из ближайшего цикла или switch — break;
```

<a id="sym-549335"></a>

## FVariantData::Empty

Plugins/Online/OnlineSubsystem/Source/Private/OnlineKeyValuePair.cpp, строка 670 · function

```
void FVariantData::Empty()
```

AST · строки 670–687

```
673 Выбор ветви — switch (Type)
675   Ветка EOnlineKeyValuePairDataType::Json
676   Ветка EOnlineKeyValuePairDataType::String
677     Операция — delete [] Value.AsTCHAR
678     Выходит из ближайшего цикла или switch — break;
679   Ветка EOnlineKeyValuePairDataType::Blob
680     Операция — delete [] Value.AsBlob.BlobData
681     Выходит из ближайшего цикла или switch — break;
684 Записывает в Type значение EOnlineKeyValuePairDataType::Empty
685 Вызывает FMemory::Memset(&Value, 0, sizeof(ValueUnion))
686 Записывает в CachedEstimatedMaxEscapedStringSize значение 0
```

<a id="sym-549336"></a>

## FVariantData::ToString

Plugins/Online/OnlineSubsystem/Source/Private/OnlineKeyValuePair.cpp, строка 692 · function

```
FString FVariantData::ToString() const
```

AST · строки 692–758

```
694 Выбор ветви — switch (Type)
696   Ветка EOnlineKeyValuePairDataType::Bool
698     Объявляет — bool BoolVal;
699     Вызывает GetValue(BoolVal)
700     Возвращает FString::Printf(TEXT("%s"), BoolVal ? TEXT("true") : TEXT("false"))
702   Ветка EOnlineKeyValuePairDataType::Float
705     Объявляет — float FloatVal;
706     Вызывает GetValue(FloatVal)
707     Возвращает FString::Printf(TEXT("%f"), (double)FloatVal)
709   Ветка EOnlineKeyValuePairDataType::Int32
712     Объявляет — int32 Val;
713     Вызывает GetValue(Val)
714     Возвращает FString::Printf(TEXT("%d"), Val)
716   Ветка EOnlineKeyValuePairDataType::UInt32
719     Объявляет — uint32 Val;
720     Вызывает GetValue(Val)
721     Возвращает FString::Printf(TEXT("%d"), Val)
723   Ветка EOnlineKeyValuePairDataType::Int64
726     Объявляет — int64 Val;
727     Вызывает GetValue(Val)
728     Возвращает FString::Printf(TEXT("%lld"),Val)
730   Ветка EOnlineKeyValuePairDataType::UInt64
733     Объявляет — uint64 Val;
734     Вызывает GetValue(Val)
735     Возвращает FString::Printf(TEXT("%lld"), Val)
737   Ветка EOnlineKeyValuePairDataType::Double
740     Объявляет — double Val;
741     Вызывает GetValue(Val)
742     Возвращает FString::Printf(TEXT("%f"),Val)
744   Ветка EOnlineKeyValuePairDataType::Json
745   Ветка EOnlineKeyValuePairDataType::String
748     Объявляет — FString StringVal;
749     Вызывает GetValue(StringVal)
750     Возвращает StringVal
752   Ветка EOnlineKeyValuePairDataType::Blob
754     Возвращает FString::Printf(TEXT("%d byte blob"), Value.AsBlob.BlobSize)
757 Возвращает FString()
```

<a id="sym-549337"></a>

## FVariantData::FromString

Plugins/Online/OnlineSubsystem/Source/Private/OnlineKeyValuePair.cpp, строка 765 · function

```
bool FVariantData::FromString(const FString & NewValue)
```

AST · строки 765–826

```
767 Выбор ветви — switch (Type)
769   Ветка EOnlineKeyValuePairDataType::Float
772     Объявляет — float FloatVal = FCString::Atof(*NewValue);
773     Вызывает SetValue(FloatVal)
774     Возвращает true
776   Ветка EOnlineKeyValuePairDataType::Int32
779     Объявляет — int32 IntVal = FCString::Atoi(*NewValue);
780     Вызывает SetValue(IntVal)
781     Возвращает true
783   Ветка EOnlineKeyValuePairDataType::UInt32
786     Объявляет — uint64 IntVal = FCString::Strtoui64(*NewValue, nullptr, 10);
787     Вызывает SetValue(static_cast<uint32>(IntVal))
788     Возвращает true
790   Ветка EOnlineKeyValuePairDataType::Double
793     Объявляет — double Val = FCString::Atod(*NewValue);
794     Вызывает SetValue(Val)
795     Возвращает true
797   Ветка EOnlineKeyValuePairDataType::Int64
799     Объявляет — int64 Val = FCString::Atoi64(*NewValue);
800     Вызывает SetValue(Val)
801     Возвращает true
803   Ветка EOnlineKeyValuePairDataType::UInt64
805     Объявляет — uint64 Val = FCString::Strtoui64(*NewValue, nullptr, 10);
806     Вызывает SetValue(Val)
807     Возвращает true
809   Ветка EOnlineKeyValuePairDataType::String
812     Вызывает SetValue(NewValue)
813     Возвращает true
815   Ветка EOnlineKeyValuePairDataType::Bool
817     Объявляет — bool Val = NewValue.Equals(TEXT("true"), ESearchCase::IgnoreCase) ? true : false;
818     Вызывает SetValue(Val)
819     Возвращает true
821   Ветка EOnlineKeyValuePairDataType::Blob
822   Ветка EOnlineKeyValuePairDataType::Empty
823     Выходит из ближайшего цикла или switch — break;
825 Возвращает false
```

<a id="sym-549338"></a>

## FVariantData::ToJson

Plugins/Online/OnlineSubsystem/Source/Private/OnlineKeyValuePair.cpp, строка 828 · function

```
TSharedRef<class FJsonObject> FVariantData::ToJson() const
```

AST · строки 828–901

```
830 Объявляет — TSharedRef<FJsonObject> JsonObject(new FJsonObject());
832 Объявляет — const TCHAR* TypeStr = TEXT("Type");
833 Объявляет — const TCHAR* ValueStr = TEXT("Value");
835 Вызывает JsonObject->SetStringField(TypeStr, EOnlineKeyValuePairDataType::ToString(Type))
837 Выбор ветви — switch (Type)
839   Ветка EOnlineKeyValuePairDataType::Int32
841     Объявляет — int32 FieldValue;
842     Вызывает GetValue(FieldValue)
843     Вызывает JsonObject->SetNumberField(ValueStr, (double)FieldValue)
844     Выходит из ближайшего цикла или switch — break;
846   Ветка EOnlineKeyValuePairDataType::UInt32
848     Объявляет — uint32 FieldValue;
849     Вызывает GetValue(FieldValue)
850     Вызывает JsonObject->SetNumberField(ValueStr, (double)FieldValue)
851     Выходит из ближайшего цикла или switch — break;
853   Ветка EOnlineKeyValuePairDataType::Float
855     Объявляет — float FieldValue;
856     Вызывает GetValue(FieldValue)
857     Вызывает JsonObject->SetNumberField(ValueStr, (double)FieldValue)
858     Выходит из ближайшего цикла или switch — break;
860   Ветка EOnlineKeyValuePairDataType::String
862     Объявляет — FString FieldValue;
863     Вызывает GetValue(FieldValue)
864     Вызывает JsonObject->SetStringField(ValueStr, FieldValue)
865     Выходит из ближайшего цикла или switch — break;
867   Ветка EOnlineKeyValuePairDataType::Bool
869     Объявляет — bool FieldValue;
870     Вызывает GetValue(FieldValue)
871     Вызывает JsonObject->SetBoolField(ValueStr, FieldValue)
872     Выходит из ближайшего цикла или switch — break;
874   Ветка EOnlineKeyValuePairDataType::Int64
876     Вызывает JsonObject->SetStringField(ValueStr, ToString())
877     Выходит из ближайшего цикла или switch — break;
879   Ветка EOnlineKeyValuePairDataType::UInt64
881     Вызывает JsonObject->SetStringField(ValueStr, ToString())
882     Выходит из ближайшего цикла или switch — break;
884   Ветка EOnlineKeyValuePairDataType::Double
886     Объявляет — double FieldValue;
887     Вызывает GetValue(FieldValue)
888     Вызывает JsonObject->SetNumberField(ValueStr, (double)FieldValue)
889     Выходит из ближайшего цикла или switch — break;
891   Ветка EOnlineKeyValuePairDataType::Empty
892   Ветка EOnlineKeyValuePairDataType::Blob
893   Ветка default
895     Вызывает JsonObject->SetStringField(ValueStr, FString())
896     Выходит из ближайшего цикла или switch — break;
898 Операция — ;
900 Возвращает JsonObject
```

<a id="sym-549339"></a>

## FVariantData::FromJson

Plugins/Online/OnlineSubsystem/Source/Private/OnlineKeyValuePair.cpp, строка 903 · function

```
bool FVariantData::FromJson(const TSharedRef<FJsonObject> & JsonObject)
```

AST · строки 903–989

```
905 Объявляет — bool bResult = false;
907 Объявляет — const TCHAR* TypeStr = TEXT("Type");
908 Объявляет — const TCHAR* ValueStr = TEXT("Value");
910 Объявляет — FString VariantTypeStr;
911 Если (JsonObject->TryGetStringField(TypeStr, VariantTypeStr) && !VariantTypeStr.IsEmpty())
914   Если (VariantTypeStr.Equals(EOnlineKeyValuePairDataType::ToString(EOnlineKeyValuePairDataType::Int32)))
916     Объявляет — int32 FieldValue;
917     Если (JsonObject->TryGetNumberField(ValueStr, FieldValue))
919       Вызывает SetValue(FieldValue)
920       Записывает в bResult значение true
923   Иначе
923     Если (VariantTypeStr.Equals(EOnlineKeyValuePairDataType::ToString(EOnlineKeyValuePairDataType::UInt32)))
925       Объявляет — uint32 FieldValue;
926       Если (JsonObject->TryGetNumberField(ValueStr, FieldValue))
928         Вызывает SetValue(FieldValue)
929         Записывает в bResult значение true
932     Иначе
932       Если (VariantTypeStr.Equals(EOnlineKeyValuePairDataType::ToString(EOnlineKeyValuePairDataType::Float)))
934         Объявляет — double FieldValue;
935         Если (JsonObject->TryGetNumberField(ValueStr, FieldValue))
937           Вызывает SetValue((float)FieldValue)
938           Записывает в bResult значение true
941       Иначе
941         Если (VariantTypeStr.Equals(EOnlineKeyValuePairDataType::ToString(EOnlineKeyValuePairDataType::String)))
943           Объявляет — FString FieldValue;
944           Если (JsonObject->TryGetStringField(ValueStr, FieldValue))
946             Вызывает SetValue(FieldValue)
947             Записывает в bResult значение true
950         Иначе
950           Если (VariantTypeStr.Equals(EOnlineKeyValuePairDataType::ToString(EOnlineKeyValuePairDataType::Bool)))
952             Объявляет — bool FieldValue;
953             Если (JsonObject->TryGetBoolField(ValueStr, FieldValue))
955               Вызывает SetValue(FieldValue)
956               Записывает в bResult значение true
959           Иначе
959             Если (VariantTypeStr.Equals(EOnlineKeyValuePairDataType::ToString(EOnlineKeyValuePairDataType::Int64)))
961               Объявляет — FString FieldValue;
962               Если (JsonObject->TryGetStringField(ValueStr, FieldValue))
964                 Записывает в Type значение EOnlineKeyValuePairDataType::Int64
965                 Записывает в bResult значение FromString(FieldValue)
968             Иначе
968               Если (VariantTypeStr.Equals(EOnlineKeyValuePairDataType::ToString(EOnlineKeyValuePairDataType::UInt64)))
970                 Объявляет — FString FieldValue;
971                 Если (JsonObject->TryGetStringField(ValueStr, FieldValue))
973                   Записывает в Type значение EOnlineKeyValuePairDataType::UInt64
974                   Записывает в bResult значение FromString(FieldValue)
977               Иначе
977                 Если (VariantTypeStr.Equals(EOnlineKeyValuePairDataType::ToString(EOnlineKeyValuePairDataType::Double)))
979                   Объявляет — double FieldValue;
980                   Если (JsonObject->TryGetNumberField(ValueStr, FieldValue))
982                     Вызывает SetValue(FieldValue)
983                     Записывает в bResult значение true
988 Возвращает bResult
```

<a id="sym-549340"></a>

## FVariantData::GetTypeSuffix

Plugins/Online/OnlineSubsystem/Source/Private/OnlineKeyValuePair.cpp, строка 991 · function

```
FString FVariantData::GetTypeSuffix() const
```

AST · строки 991–1038

```
993 Выбор ветви — switch (Type)
995   Ветка EOnlineKeyValuePairDataType::Int32
997     Возвращает TEXT("_i")
999   Ветка EOnlineKeyValuePairDataType::UInt32
1001     Возвращает TEXT("_u")
1003   Ветка EOnlineKeyValuePairDataType::Float
1005     Возвращает TEXT("_f")
1007   Ветка EOnlineKeyValuePairDataType::String
1009     Возвращает TEXT("_s")
1011   Ветка EOnlineKeyValuePairDataType::Bool
1013     Возвращает TEXT("_b")
1015   Ветка EOnlineKeyValuePairDataType::Int64
1017     Возвращает TEXT("_I")
1019   Ветка EOnlineKeyValuePairDataType::UInt64
1021     Возвращает TEXT("_U")
1023   Ветка EOnlineKeyValuePairDataType::Double
1025     Возвращает TEXT("_d")
1027   Ветка EOnlineKeyValuePairDataType::Json
1029     Возвращает TEXT("_j")
1031   Ветка EOnlineKeyValuePairDataType::Empty
1032   Ветка EOnlineKeyValuePairDataType::Blob
1033   Ветка default
1034     Выходит из ближайшего цикла или switch — break;
1037 Возвращает TEXT("")
```

<a id="sym-549341"></a>

## FVariantData::AddToJsonObject

Plugins/Online/OnlineSubsystem/Source/Private/OnlineKeyValuePair.cpp, строка 1040 · function

```
void FVariantData::AddToJsonObject(const TSharedRef<FJsonObject> & JsonObject,const FString & Name,const bool bWithTypeSuffix) const
```

AST · строки 1040–1107

```
1042 Выбор ветви — switch (Type)
1044   Ветка EOnlineKeyValuePairDataType::Int32
1046     Объявляет — int32 FieldValue;
1047     Вызывает GetValue(FieldValue)
1048     Вызывает JsonObject->SetNumberField(bWithTypeSuffix ? Name + TEXT("_i") : Name, (double)FieldValue)
1049     Выходит из ближайшего цикла или switch — break;
1051   Ветка EOnlineKeyValuePairDataType::UInt32
1053     Объявляет — uint32 FieldValue;
1054     Вызывает GetValue(FieldValue)
1055     Вызывает JsonObject->SetNumberField(bWithTypeSuffix ? Name + TEXT("_u") : Name, (double)FieldValue)
1056     Выходит из ближайшего цикла или switch — break;
1058   Ветка EOnlineKeyValuePairDataType::Float
1060     Объявляет — float FieldValue;
1061     Вызывает GetValue(FieldValue)
1062     Вызывает JsonObject->SetNumberField(bWithTypeSuffix ? Name + TEXT("_f") : Name, (double)FieldValue)
1063     Выходит из ближайшего цикла или switch — break;
1065   Ветка EOnlineKeyValuePairDataType::String
1067     Объявляет — FString FieldValue;
1068     Вызывает GetValue(FieldValue)
1069     Вызывает JsonObject->SetStringField(bWithTypeSuffix ? Name + TEXT("_s") : Name, FieldValue)
1070     Выходит из ближайшего цикла или switch — break;
1072   Ветка EOnlineKeyValuePairDataType::Bool
1074     Объявляет — bool FieldValue;
1075     Вызывает GetValue(FieldValue)
1076     Вызывает JsonObject->SetBoolField(bWithTypeSuffix ? Name + TEXT("_b") : Name, FieldValue)
1077     Выходит из ближайшего цикла или switch — break;
1079   Ветка EOnlineKeyValuePairDataType::Int64
1081     Вызывает JsonObject->SetStringField(bWithTypeSuffix ? Name + TEXT("_I") : Name, ToString())
1082     Выходит из ближайшего цикла или switch — break;
1084   Ветка EOnlineKeyValuePairDataType::UInt64
1086     Вызывает JsonObject->SetStringField(bWithTypeSuffix ? Name + TEXT("_U") : Name, ToString())
1087     Выходит из ближайшего цикла или switch — break;
1089   Ветка EOnlineKeyValuePairDataType::Double
1091     Объявляет — double FieldValue;
1092     Вызывает GetValue(FieldValue)
1093     Вызывает JsonObject->SetNumberField(bWithTypeSuffix ? Name + TEXT("_d") : Name, (double)FieldValue)
1094     Выходит из ближайшего цикла или switch — break;
1096   Ветка EOnlineKeyValuePairDataType::Json
1098     Объявляет — TSharedPtr<FJsonObject> FieldValue;
1099     Вызывает GetValue(FieldValue)
1100     Вызывает JsonObject->SetObjectField(bWithTypeSuffix ? Name + TEXT("_j") : Name, FieldValue)
1102   Ветка EOnlineKeyValuePairDataType::Empty
1103   Ветка EOnlineKeyValuePairDataType::Blob
1104   Ветка default
1105     Выходит из ближайшего цикла или switch — break;
```

<a id="sym-549342"></a>

## FVariantData::FromJsonValue

Plugins/Online/OnlineSubsystem/Source/Private/OnlineKeyValuePair.cpp, строка 1109 · function

```
bool FVariantData::FromJsonValue(FStringView JsonPropertyName,const TSharedRef<class FJsonValue> & JsonValue,FString & OutName)
```

AST · строки 1109–1227

```
1111 Объявляет — bool bResult = false;
1112 Объявляет — int32 Index;
1113 Если (JsonPropertyName.FindLastChar(TEXT('_'), Index) && Index + 1 < JsonPropertyName.Len())
1115   Объявляет — const TCHAR DataType = JsonPropertyName[Index + 1];
1116   Записывает в OutName значение JsonPropertyName.Left(Index)
1117   Выбор ветви — switch (DataType)
1119     Ветка TEXT('i')
1121       Объявляет — int32 FieldValue;
1122       Если (JsonValue->TryGetNumber(FieldValue))
1124         Вызывает SetValue(FieldValue)
1125         Записывает в bResult значение true
1127       Выходит из ближайшего цикла или switch — break;
1129     Ветка TEXT('u')
1131       Объявляет — uint32 FieldValue;
1132       Если (JsonValue->TryGetNumber(FieldValue))
1134         Вызывает SetValue(FieldValue)
1135         Записывает в bResult значение true
1137       Выходит из ближайшего цикла или switch — break;
1139     Ветка TEXT('f')
1141       Объявляет — double FieldValue;
1142       Если (JsonValue->TryGetNumber(FieldValue))
1144         Вызывает SetValue(static_cast<float>(FieldValue))
1145         Записывает в bResult значение true
1147       Выходит из ближайшего цикла или switch — break;
1149     Ветка TEXT('s')
1151       Объявляет — FString FieldValue;
1152       Если (JsonValue->TryGetString(FieldValue))
1154         Вызывает SetValue(FieldValue)
1155         Записывает в bResult значение true
1157       Выходит из ближайшего цикла или switch — break;
1159     Ветка TEXT('b')
1161       Объявляет — bool FieldValue;
1162       Если (JsonValue->TryGetBool(FieldValue))
1164         Вызывает SetValue(FieldValue)
1165         Записывает в bResult значение true
1167       Выходит из ближайшего цикла или switch — break;
1169     Ветка TEXT('I')
1171       Объявляет — FString FieldValue;
1172       Если (JsonValue->TryGetString(FieldValue))
1174         Записывает в Type значение EOnlineKeyValuePairDataType::Int64
1175         Записывает в bResult значение FromString(FieldValue)
1177       Выходит из ближайшего цикла или switch — break;
1179     Ветка TEXT('U')
1181       Объявляет — FString FieldValue;
1182       Если (JsonValue->TryGetString(FieldValue))
1184         Записывает в Type значение EOnlineKeyValuePairDataType::UInt64
1185         Записывает в bResult значение FromString(FieldValue)
1187       Выходит из ближайшего цикла или switch — break;
1189     Ветка TEXT('d')
1191       Объявляет — double FieldValue;
1192       Если (JsonValue->TryGetNumber(FieldValue))
1194         Вызывает SetValue(FieldValue)
1195         Записывает в bResult значение true
1197       Выходит из ближайшего цикла или switch — break;
1199     Ветка TEXT('j')
1201       Объявляет — const TSharedPtr<FJsonObject>* FieldValueObject;
1202       Объявляет — FString FieldValueString;
1203       Если (JsonValue->TryGetObject(FieldValueObject))
1205         Вызывает SetValue((*FieldValueObject).ToSharedRef())
1206         Записывает в bResult значение true
1208       Иначе
1208         Если (JsonValue->TryGetString(FieldValueString))
1210           Вызывает SetJsonValueFromString(FieldValueString)
1211           Ветка препроцессора — #if !UE_BUILD_SHIPPING
1213             Объявляет — TSharedPtr<FJsonObject> ValidJsonObject;
1214             Вызывает GetValue(ValidJsonObject)
1215             Записывает в bResult значение ValidJsonObject.IsValid()
1216             Ветка препроцессора — #else
1217               Записывает в bResult значение true
1221     Ветка default
1222       Выходит из ближайшего цикла или switch — break;
1226 Возвращает bResult
```

<a id="sym-549343"></a>

## FVariantData::operator ==

Plugins/Online/OnlineSubsystem/Source/Private/OnlineKeyValuePair.cpp, строка 1236 · function

```
bool FVariantData::operator ==(const FVariantData & Other) const
```

AST · строки 1236–1283

```
1238 Если (Type == Other.Type)
1240   Выбор ветви — switch (Type)
1242     Ветка EOnlineKeyValuePairDataType::Float
1244       Возвращает Value.AsFloat == Other.Value.AsFloat
1246     Ветка EOnlineKeyValuePairDataType::Int32
1248       Возвращает Value.AsInt == Other.Value.AsInt
1250     Ветка EOnlineKeyValuePairDataType::UInt32
1252       Возвращает Value.AsUInt == Other.Value.AsUInt
1254     Ветка EOnlineKeyValuePairDataType::Int64
1256       Возвращает Value.AsInt64 == Other.Value.AsInt64
1258     Ветка EOnlineKeyValuePairDataType::UInt64
1260       Возвращает Value.AsInt64 == Other.Value.AsUInt64
1262     Ветка EOnlineKeyValuePairDataType::Double
1264       Возвращает Value.AsDouble == Other.Value.AsDouble
1266     Ветка EOnlineKeyValuePairDataType::String
1267     Ветка EOnlineKeyValuePairDataType::Json
1269       Возвращает FCString::Strcmp(Value.AsTCHAR, Other.Value.AsTCHAR) == 0
1271     Ветка EOnlineKeyValuePairDataType::Blob
1273       Возвращает (Value.AsBlob.BlobSize == Other.Value.AsBlob.BlobSize) && (FMemory::Memcmp(Value.AsBlob.BlobData, Other.Value.AsBlob.BlobData, Value.AsBlob.BlobSize) == 0)
1276     Ветка EOnlineKeyValuePairDataType::Bool
1278       Возвращает Value.AsBool == Other.Value.AsBool
1282 Возвращает false
```

<a id="sym-549344"></a>

## FVariantData::operator !=

Plugins/Online/OnlineSubsystem/Source/Private/OnlineKeyValuePair.cpp, строка 1284 · function

```
bool FVariantData::operator !=(const FVariantData & Other) const
```

AST · строки 1284–1287

```
1286 Возвращает !(operator==(Other))
```

<a id="sym-549345"></a>

## FVariantDataConverter::VariantMapToUStruct

Plugins/Online/OnlineSubsystem/Source/Private/OnlineKeyValuePair.cpp, строка 1289 · function

```
bool FVariantDataConverter::VariantMapToUStruct(const FOnlineKeyValuePairs<FString,FVariantData> & VariantMap,const UStruct * StructDefinition,void * OutStruct,int64 CheckFlags,int64 SkipFlags)
```

Возвращает результат ApplyVariantMapToUnchangedProperties с аргументами VariantMap, StructDefinition, OutStruct, nullptr, CheckFlags, SkipFlags. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1289–1292

```
1291 Возвращает ApplyVariantMapToUnchangedProperties(VariantMap, StructDefinition, OutStruct, nullptr, CheckFlags, SkipFlags)
```

<a id="sym-549346"></a>

## FVariantDataConverter::ApplyVariantMapToUnchangedProperties

Plugins/Online/OnlineSubsystem/Source/Private/OnlineKeyValuePair.cpp, строка 1294 · function

```
bool FVariantDataConverter::ApplyVariantMapToUnchangedProperties(const FOnlineKeyValuePairs<FString,FVariantData> & VariantMap,const UStruct * StructDefinition,void * OutStruct,const void * CompareStruct,int64 CheckFlags,int64 SkipFlags)
```

AST · строки 1294–1339

```
1296 Цикл — for (TFieldIterator<FProperty> PropIt(StructDefinition); PropIt; ++PropIt)
1298   Объявляет — FProperty* Property = *PropIt;
1299   Объявляет — FString PropertyName = Property->GetName();
1302   Если (CheckFlags != 0 && !Property->HasAnyPropertyFlags(CheckFlags))
1304     Переходит к следующей итерации — continue;
1306   Если (Property->HasAnyPropertyFlags(SkipFlags))
1308     Переходит к следующей итерации — continue;
1312   Объявляет — const FVariantData* VariantData = VariantMap.Find(PropertyName);
1313   Если (!VariantData)
1316     Переходит к следующей итерации — continue;
1319   Объявляет — void* Value = Property->ContainerPtrToValuePtr<uint8>(OutStruct);
1321   Если (CompareStruct)
1323     Объявляет — const void* CompareValue = Property->ContainerPtrToValuePtr<uint8>(CompareStruct);
1324     Если (!Property->Identical(Value, CompareValue))
1327       Переходит к следующей итерации — continue;
1331   Если (!VariantDataToFProperty(VariantData, Property, Value, CheckFlags, SkipFlags))
1333     Вызывает UE_LOG_ONLINE(Error, TEXT("VariantMapToUStruct - Unable to parse %s.%s from Variant"), *StructDefinition->GetName(), *PropertyName)
1334     Возвращает false
1338 Возвращает true
```

<a id="sym-549347"></a>

## FVariantDataConverter::VariantDataToFProperty

Plugins/Online/OnlineSubsystem/Source/Private/OnlineKeyValuePair.cpp, строка 1341 · function

```
bool FVariantDataConverter::VariantDataToFProperty(const FVariantData * Variant,FProperty * Property,void * OutValue,int64 CheckFlags,int64 SkipFlags)
```

AST · строки 1341–1355

```
1343 Если (!Variant)
1345   Вызывает UE_LOG_ONLINE(Error, TEXT("VariantDataToFProperty - Invalid value"))
1346   Возвращает false
1349 Если (Property->ArrayDim != 1)
1351   Вызывает UE_LOG_ONLINE(Warning, TEXT("Ignoring excess properties when deserializing %s"), *Property->GetName())
1354 Возвращает ConvertScalarVariantToFProperty(Variant, Property, OutValue, CheckFlags, SkipFlags)
```

<a id="sym-549348"></a>

## FVariantDataConverter::ConvertScalarVariantToFProperty

Plugins/Online/OnlineSubsystem/Source/Private/OnlineKeyValuePair.cpp, строка 1357 · function

```
bool FVariantDataConverter::ConvertScalarVariantToFProperty(const FVariantData * Variant,FProperty * Property,void * OutValue,int64 CheckFlags,int64 SkipFlags)
```

AST · строки 1357–1646

```
1359 Если (FEnumProperty* EnumProperty = CastField<FEnumProperty>(Property))
1361   Объявляет — const UEnum* Enum = EnumProperty->GetEnum();
1363   Если (Variant->GetType() == EOnlineKeyValuePairDataType::String)
1365     Объявляет — FString StrValue;
1366     Вызывает Variant->GetValue(StrValue)
1368     Объявляет — int64 IntValue = Enum->GetValueByName(FName(*StrValue));
1369     Если (IntValue != INDEX_NONE)
1371       Вызывает EnumProperty->GetUnderlyingProperty()->SetIntPropertyValue(OutValue, IntValue)
1372       Возвращает true
1375   Иначе
1377     Объявляет — int64 Value = 0;
1378     Если (Variant->GetType() == EOnlineKeyValuePairDataType::Double)
1380       Объявляет — double DoubleValue = 0.0;
1381       Вызывает Variant->GetValue(DoubleValue)
1382       Записывает в Value значение (int64)DoubleValue
1384     Иначе
1384       Если (Variant->GetType() == EOnlineKeyValuePairDataType::Float)
1386         Объявляет — float FloatValue = 0.0f;
1387         Вызывает Variant->GetValue(FloatValue)
1388         Записывает в Value значение (int64)FloatValue
1390       Иначе
1390         Если (Variant->GetType() == EOnlineKeyValuePairDataType::Int32)
1392           Объявляет — int32 IntValue = 0;
1393           Вызывает Variant->GetValue(IntValue)
1394           Записывает в Value значение (int64)IntValue
1396         Иначе
1396           Если (Variant->GetType() == EOnlineKeyValuePairDataType::UInt32)
1398             Объявляет — uint32 IntValue = 0;
1399             Вызывает Variant->GetValue(IntValue)
1400             Записывает в Value значение (int64)IntValue
1402           Иначе
1402             Если (Variant->GetType() == EOnlineKeyValuePairDataType::Int64)
1404               Объявляет — int64 Int64Value;
1405               Вызывает Variant->GetValue(Int64Value)
1406               Записывает в Value значение (int64)Int64Value
1408             Иначе
1408               Если (Variant->GetType() == EOnlineKeyValuePairDataType::UInt64)
1410                 Объявляет — uint64 UInt64Value;
1411                 Вызывает Variant->GetValue(UInt64Value)
1412                 Записывает в Value значение (int64)UInt64Value
1416     Вызывает EnumProperty->GetUnderlyingProperty()->SetIntPropertyValue(OutValue, Value)
1419   Вызывает UE_LOG_ONLINE(Error, TEXT("ConvertScalarVariantToFProperty - Unable to import enum %s from %s value for property %s"), *Enum->CppType, Variant->GetTypeString(), *Property->GetNameCPP())
1420   Возвращает false
1422 Иначе
1422   Если (FNumericProperty* NumericProperty = CastField<FNumericProperty>(Property))
1424     Если (NumericProperty->IsEnum() && Variant->GetType() == EOnlineKeyValuePairDataType::String)
1427       Объявляет — const UEnum* Enum = NumericProperty->GetIntPropertyEnum();
1428       Вызывает check(Enum)
1429       Объявляет — FString StrValue;
1430       Вызывает Variant->GetValue(StrValue)
1432       Объявляет — int32 IntValue = int32(Enum->GetValueByName(FName(*StrValue)));
1433       Если (IntValue == INDEX_NONE)
1435         Вызывает UE_LOG_ONLINE(Error, TEXT("ConvertScalarVariantToFProperty - Unable import enum %s from string value %s for property %s"), *Enum->CppType, *StrValue, *Property->GetNameCPP())
1436         Возвращает false
1438       Вызывает NumericProperty->SetIntPropertyValue(OutValue, (int64)IntValue)
1440     Иначе
1440       Если (NumericProperty->IsFloatingPoint())
1442         Если (Variant->GetType() == EOnlineKeyValuePairDataType::Double)
1444           Объявляет — double DoubleValue;
1445           Вызывает Variant->GetValue(DoubleValue)
1446           Вызывает NumericProperty->SetFloatingPointPropertyValue(OutValue, DoubleValue)
1448         Иначе
1448           Если (Variant->GetType() == EOnlineKeyValuePairDataType::Float)
1450             Объявляет — float FloatValue;
1451             Вызывает Variant->GetValue(FloatValue)
1452             Вызывает NumericProperty->SetFloatingPointPropertyValue(OutValue, FloatValue)
1455       Иначе
1455         Если (NumericProperty->IsInteger())
1457           Если (Variant->GetType() == EOnlineKeyValuePairDataType::String)
1459             Объявляет — FString StrValue;
1460             Вызывает Variant->GetValue(StrValue)
1463             Вызывает NumericProperty->SetIntPropertyValue(OutValue, FCString::Atoi64(*StrValue))
1465           Иначе
1467             Объявляет — int64 Value = 0;
1468             Если (Variant->GetType() == EOnlineKeyValuePairDataType::Double)
1470               Объявляет — double DoubleValue = 0.0;
1471               Вызывает Variant->GetValue(DoubleValue)
1472               Записывает в Value значение (int64)DoubleValue
1474             Иначе
1474               Если (Variant->GetType() == EOnlineKeyValuePairDataType::Float)
1476                 Объявляет — float FloatValue = 0.0f;
1477                 Вызывает Variant->GetValue(FloatValue)
1478                 Записывает в Value значение (int64)FloatValue
1480               Иначе
1480                 Если (Variant->GetType() == EOnlineKeyValuePairDataType::Int32)
1482                   Объявляет — int32 IntValue = 0;
1483                   Вызывает Variant->GetValue(IntValue)
1484                   Записывает в Value значение (int64)IntValue
1486                 Иначе
1486                   Если (Variant->GetType() == EOnlineKeyValuePairDataType::UInt32)
1488                     Объявляет — uint32 IntValue = 0;
1489                     Вызывает Variant->GetValue(IntValue)
1490                     Записывает в Value значение (int64)IntValue
1492                   Иначе
1492                     Если (Variant->GetType() == EOnlineKeyValuePairDataType::Int64)
1494                       Объявляет — int64 Int64Value;
1495                       Вызывает Variant->GetValue(Int64Value)
1496                       Записывает в Value значение (int64)Int64Value
1498                     Иначе
1498                       Если (Variant->GetType() == EOnlineKeyValuePairDataType::UInt64)
1500                         Объявляет — uint64 UInt64Value;
1501                         Вызывает Variant->GetValue(UInt64Value)
1502                         Записывает в Value значение (int64)UInt64Value
1506             Вызывает NumericProperty->SetIntPropertyValue(OutValue, Value)
1509         Иначе
1511           Вызывает UE_LOG_ONLINE(Error, TEXT("ConvertScalarVariantToFProperty - Unable to set numeric property type %s for property %s"), *Property->GetClass()->GetName(), *Property->GetNameCPP())
1512           Возвращает false
1515   Иначе
1515     Если (FBoolProperty *BoolProperty = CastField<FBoolProperty>(Property))
1517       Объявляет — bool BoolValue;
1518       Вызывает Variant->GetValue(BoolValue)
1519       Вызывает BoolProperty->SetPropertyValue(OutValue, BoolValue)
1521     Иначе
1521       Если (FStrProperty *StringProperty = CastField<FStrProperty>(Property))
1523         Объявляет — FString StrValue;
1524         Вызывает Variant->GetValue(StrValue)
1525         Вызывает StringProperty->SetPropertyValue(OutValue, StrValue)
1527       Иначе
1527         Если (FArrayProperty *ArrayProperty = CastField<FArrayProperty>(Property))
1529           Объявляет — FString StrValue;
1530           Вызывает Variant->GetValue(StrValue)
1532           Объявляет — TSharedPtr<FJsonObject> JsonObject;
1533           Объявляет — TSharedRef<TJsonReader<>> JsonReader = TJsonReaderFactory<>::Create(StrValue);
1534           Если (!FJsonSerializer::Deserialize(JsonReader, JsonObject) || !JsonObject.IsValid())
1536             Вызывает UE_LOG_ONLINE(Warning, TEXT("ConvertScalarVariantToFProperty - Unable to parse json=[%s]"), *StrValue)
1537             Возвращает false
1540           Если (!FJsonObjectConverter::JsonValueToUProperty(JsonObject->GetField<EJson::Array>(Property->GetNameCPP()), Property, OutValue, 0, 0))
1542             Вызывает UE_LOG_ONLINE(Warning, TEXT("ConvertScalarVariantToFProperty - Unable to parse %s from JSON"), *Property->GetNameCPP())
1543             Возвращает false
1546         Иначе
1546           Если (FTextProperty *TextProperty = CastField<FTextProperty>(Property))
1548             Если (Variant->GetType() == EOnlineKeyValuePairDataType::String)
1550               Объявляет — FString StrValue;
1551               Вызывает Variant->GetValue(StrValue)
1553               Вызывает TextProperty->SetPropertyValue(OutValue, FText::FromString(StrValue))
1555             Иначе
1557               Вызывает UE_LOG_ONLINE(Error, TEXT("ConvertScalarVariantToFProperty - Attempted to import FText from variant that was not a string for property %s"), *Property->GetNameCPP())
1558               Возвращает false
1561           Иначе
1561             Если (FStructProperty *StructProperty = CastField<FStructProperty>(Property))
1563               Объявляет — static const FName NAME_DateTime(TEXT("DateTime"));
1564               Если (Variant->GetType() == EOnlineKeyValuePairDataType::String && StructProperty->Struct->GetFName() == NAME_DateTime)
1566                 Объявляет — FString DateString;
1567                 Вызывает Variant->GetValue(DateString)
1569                 Объявляет — FDateTime& DateTimeOut = *(FDateTime*)OutValue;
1570                 Если (DateString == TEXT("min"))
1573                   Записывает в DateTimeOut значение FDateTime::MinValue()
1575                 Иначе
1575                   Если (DateString == TEXT("max"))
1578                     Записывает в DateTimeOut значение FDateTime::MaxValue()
1580                   Иначе
1580                     Если (DateString == TEXT("now"))
1583                       Записывает в DateTimeOut значение FDateTime::UtcNow()
1585                     Иначе
1585                       Если (!FDateTime::ParseIso8601(*DateString, DateTimeOut))
1587                         Вызывает UE_LOG_ONLINE(Error, TEXT("ConvertScalarVariantToFProperty - Unable to import FDateTime from Iso8601 String for property %s"), *Property->GetNameCPP())
1588                         Возвращает false
1591               Иначе
1593                 Объявляет — FString StrValue;
1594                 Вызывает Variant->GetValue(StrValue)
1596                 Объявляет — UScriptStruct::ICppStructOps* TheCppStructOps = StructProperty->Struct->GetCppStructOps();
1597                 Если (StructProperty->Struct != FJsonObjectWrapper::StaticStruct() && TheCppStructOps && TheCppStructOps->HasImportTextItem())
1600                   Объявляет — const TCHAR* ImportTextPtr = *StrValue;
1601                   Если (!TheCppStructOps->ImportTextItem(ImportTextPtr, OutValue, PPF_None, nullptr, (FOutputDevice*)GWarn))
1604                     Вызывает Property->ImportText_Direct(ImportTextPtr, OutValue, nullptr, PPF_None)
1607                 Иначе
1610                   Объявляет — TSharedPtr<FJsonObject> JsonObject;
1611                   Объявляет — TSharedRef<TJsonReader<>> JsonReader = TJsonReaderFactory<>::Create(StrValue);
1612                   Если (!FJsonSerializer::Deserialize(JsonReader, JsonObject) || !JsonObject.IsValid())
1614                     Вызывает UE_LOG_ONLINE(Warning, TEXT("ConvertScalarVariantToFProperty - Unable to parse json=[%s]"), *StrValue)
1615                     Возвращает false
1618                   Если (!FJsonObjectConverter::JsonValueToUProperty(JsonObject->GetField<EJson::Object>(Property->GetNameCPP()), Property, OutValue, 0, 0))
1620                     Вызывает UE_LOG_ONLINE(Warning, TEXT("ConvertScalarVariantToFProperty - Unable to parse %s from JSON"), *Property->GetNameCPP())
1621                     Возвращает false
1626             Иначе
1629               Если (Variant->GetType() == EOnlineKeyValuePairDataType::String)
1631                 Объявляет — FString StrValue;
1632                 Вызывает Variant->GetValue(StrValue)
1633                 Если (Property->ImportText_Direct(*StrValue, OutValue, nullptr, 0) == nullptr)
1635                   Вызывает UE_LOG_ONLINE(Error, TEXT("ConvertScalarVariantToFProperty - Unable import property type %s from string value for property %s"), *Property->GetClass()->GetName(), *Property->GetNameCPP())
1636                   Возвращает false
1639               Иначе
1641                 Вызывает UE_LOG_ONLINE(Error, TEXT("ConvertScalarVariantToFProperty - Unable import property type %s from string value for property %s"), *Property->GetClass()->GetName(), *Property->GetNameCPP())
1645 Возвращает true
```

<a id="sym-549349"></a>

## FVariantDataConverter::UStructToVariantMap

Plugins/Online/OnlineSubsystem/Source/Private/OnlineKeyValuePair.cpp, строка 1648 · function

```
bool FVariantDataConverter::UStructToVariantMap(const UStruct * StructDefinition,const void * Struct,FOnlineKeyValuePairs<FString,FVariantData> & OutVariantMap,int64 CheckFlags,int64 SkipFlags)
```

AST · строки 1648–1682

```
1650 Цикл — for (TFieldIterator<FProperty> It(StructDefinition); It; ++It)
1652   Объявляет — FProperty* Property = *It;
1655   Если (CheckFlags != 0 && !Property->HasAnyPropertyFlags(CheckFlags))
1657     Переходит к следующей итерации — continue;
1659   Если (Property->HasAnyPropertyFlags(SkipFlags))
1661     Переходит к следующей итерации — continue;
1664   Объявляет — FString VariableName = Property->GetName();
1666   Объявляет — const void* Value = Property->ContainerPtrToValuePtr<uint8>(Struct);
1669   Объявляет — FVariantData& VariantData = OutVariantMap.Add(VariableName);
1672   Если (!FPropertyToVariantData(Property, Value, CheckFlags, SkipFlags, VariantData))
1674     Вызывает VariantData.Empty()
1675     Объявляет — FFieldClass* PropClass = Property->GetClass();
1676     Вызывает UE_LOG_ONLINE(Error, TEXT("UStructToVariantMap - Unhandled property type '%s': %s"), *PropClass->GetName(), *Property->GetPathName())
1677     Возвращает false
1681 Возвращает true
```

<a id="sym-549350"></a>

## FVariantDataConverter::FPropertyToVariantData

Plugins/Online/OnlineSubsystem/Source/Private/OnlineKeyValuePair.cpp, строка 1684 · function

```
bool FVariantDataConverter::FPropertyToVariantData(FProperty * Property,const void * Value,int64 CheckFlags,int64 SkipFlags,FVariantData & OutVariantData)
```

AST · строки 1684–1697

```
1686 Если (Property->ArrayDim == 1)
1688   Возвращает ConvertScalarFPropertyToVariant(Property, Value, OutVariantData, CheckFlags, SkipFlags)
1690 Иначе
1692   Объявляет — FFieldClass* PropClass = Property->GetClass();
1693   Вызывает UE_LOG_ONLINE(Error, TEXT("FPropertyToVariantData - ArrayDim > 1 for '%s': %s"), *PropClass->GetName(), *Property->GetPathName())
1696 Возвращает false
```

<a id="sym-549351"></a>

## ConvertScalarFPropertyToJsonObject_Helper

Plugins/Online/OnlineSubsystem/Source/Private/OnlineKeyValuePair.cpp, строка 1699 · function

```
void ConvertScalarFPropertyToJsonObject_Helper(FProperty * Property,const void * Value,FVariantData & OutVariantData)
```

AST · строки 1699–1706

```
1701 Объявляет — TSharedPtr<FJsonValue> Json = FJsonObjectConverter::UPropertyToJsonValue(Property, Value, 0, 0);
1703 Объявляет — TSharedRef<FJsonObject> JsonObject = MakeShareable(new FJsonObject());
1704 Вызывает JsonObject->SetField(Property->GetNameCPP(), Json)
1705 Вызывает OutVariantData.SetValue(JsonObject)
```

<a id="sym-549352"></a>

## FVariantDataConverter::ConvertScalarFPropertyToVariant

Plugins/Online/OnlineSubsystem/Source/Private/OnlineKeyValuePair.cpp, строка 1708 · function

```
bool FVariantDataConverter::ConvertScalarFPropertyToVariant(FProperty * Property,const void * Value,FVariantData & OutVariantData,int64 CheckFlags,int64 SkipFlags)
```

AST · строки 1708–1803

```
1710 Вызывает OutVariantData.Empty()
1712 Если (FEnumProperty* EnumProperty = CastField<FEnumProperty>(Property))
1715   Объявляет — UEnum* EnumDef = EnumProperty->GetEnum();
1716   Объявляет — FString StringValue = EnumDef->GetNameStringByValue(EnumProperty->GetUnderlyingProperty()->GetSignedIntPropertyValue(Value));
1717   Вызывает OutVariantData.SetValue(StringValue)
1719 Иначе
1719   Если (FNumericProperty *NumericProperty = CastField<FNumericProperty>(Property))
1722     Объявляет — UEnum* EnumDef = NumericProperty->GetIntPropertyEnum();
1723     Если (EnumDef != nullptr)
1726       Объявляет — FString StringValue = EnumDef->GetNameStringByValue(NumericProperty->GetSignedIntPropertyValue(Value));
1727       Вызывает OutVariantData.SetValue(StringValue)
1730     Иначе
1730       Если (NumericProperty->IsFloatingPoint())
1732         Объявляет — double DoubleValue = NumericProperty->GetFloatingPointPropertyValue(Value);
1733         Вызывает OutVariantData.SetValue(DoubleValue)
1735       Иначе
1735         Если (NumericProperty->IsInteger())
1737           Объявляет — int64 Int64Value = NumericProperty->GetSignedIntPropertyValue(Value);
1738           Вызывает OutVariantData.SetValue((uint64)Int64Value)
1743   Иначе
1743     Если (FBoolProperty *BoolProperty = CastField<FBoolProperty>(Property))
1746       Объявляет — bool bBoolValue = BoolProperty->GetPropertyValue(Value);
1747       Вызывает OutVariantData.SetValue(bBoolValue)
1749     Иначе
1749       Если (FStrProperty *StringProperty = CastField<FStrProperty>(Property))
1751         Объявляет — FString StringValue = StringProperty->GetPropertyValue(Value);
1752         Вызывает OutVariantData.SetValue(StringValue)
1754       Иначе
1754         Если (FTextProperty *TextProperty = CastField<FTextProperty>(Property))
1756           Объявляет — FText TextValue = TextProperty->GetPropertyValue(Value);
1757           Вызывает OutVariantData.SetValue(TextValue.ToString())
1759         Иначе
1759           Если (FArrayProperty *ArrayProperty = CastField<FArrayProperty>(Property))
1761             Вызывает ConvertScalarFPropertyToJsonObject_Helper(Property, Value, OutVariantData)
1763           Иначе
1763             Если (FStructProperty *StructProperty = CastField<FStructProperty>(Property))
1765               Объявляет — static const FName NAME_DateTime(TEXT("DateTime"));
1766               Если (StructProperty->Struct->GetFName() == NAME_DateTime)
1768                 Объявляет — FString Iso8601String;
1769                 Если (Value)
1771                   Объявляет — const FDateTime* Data = reinterpret_cast<const FDateTime*>(Value);
1772                   Записывает в Iso8601String значение Data->ToIso8601()
1774                 Вызывает OutVariantData.SetValue(Iso8601String)
1776               Иначе
1778                 Объявляет — UScriptStruct::ICppStructOps* TheCppStructOps = StructProperty->Struct->GetCppStructOps();
1779                 Если (StructProperty->Struct != FJsonObjectWrapper::StaticStruct() && TheCppStructOps && TheCppStructOps->HasExportTextItem())
1782                   Объявляет — FString OutValueStr;
1783                   Вызывает TheCppStructOps->ExportTextItem(OutValueStr, Value, nullptr, nullptr, PPF_None, nullptr)
1784                   Вызывает OutVariantData.SetValue(OutValueStr)
1786                 Иначе
1789                   Вызывает ConvertScalarFPropertyToJsonObject_Helper(Property, Value, OutVariantData)
1794 Если (OutVariantData.GetType() == EOnlineKeyValuePairDataType::Empty)
1797   Объявляет — FString StringValue;
1798   Вызывает Property->ExportTextItem_Direct(StringValue, Value, nullptr, nullptr, PPF_None)
1799   Вызывает OutVariantData.SetValue(StringValue)
1802 Возвращает OutVariantData.GetType() != EOnlineKeyValuePairDataType::Empty
```

<a id="sym-549353"></a>

## FOnlineMessagePayload::ToBytes

Plugins/Online/OnlineSubsystem/Source/Private/OnlineMessage.cpp, строка 8 · function

```
void FOnlineMessagePayload::ToBytes(TArray<uint8> & OutBytes) const
```

AST · строки 8–14

```
10 Объявляет — FNboSerializeToBufferOSS Ar(MaxPayloadSize);
11 Операция — Ar << KeyValData
12 Вызывает Ar.TrimBuffer()
13 Записывает в OutBytes значение Ar.GetBuffer()
```

<a id="sym-549354"></a>

## FOnlineMessagePayload::FromBytes

Plugins/Online/OnlineSubsystem/Source/Private/OnlineMessage.cpp, строка 16 · function

```
void FOnlineMessagePayload::FromBytes(const TArray<uint8> & InBytes)
```

AST · строки 16–20

```
18 Объявляет — FNboSerializeFromBufferOSS Ar(InBytes.GetData(), InBytes.Num());
19 Операция — Ar >> KeyValData
```

<a id="sym-549355"></a>

## FOnlineMessagePayload::ToJson

Plugins/Online/OnlineSubsystem/Source/Private/OnlineMessage.cpp, строка 22 · function

```
void FOnlineMessagePayload::ToJson(FJsonObject & OutJsonObject) const
```

AST · строки 22–33

```
24 Объявляет — TSharedRef<FJsonObject> JsonProperties = MakeShared<FJsonObject>();
25 Перебор — for (const auto& It : KeyValData)
27   Объявляет — const FString& PropertyName = It.Key;
28   Объявляет — const FVariantData& PropertyValue = It.Value;
30   Вызывает PropertyValue.AddToJsonObject(JsonProperties, PropertyName)
32 Вызывает OutJsonObject.SetObjectField(TEXT("Properties"), JsonProperties)
```

<a id="sym-549356"></a>

## FOnlineMessagePayload::ToJsonStr

Plugins/Online/OnlineSubsystem/Source/Private/OnlineMessage.cpp, строка 35 · function

```
FString FOnlineMessagePayload::ToJsonStr() const
```

AST · строки 35–44

```
37 Объявляет — FString PayloadJsonStr;
38 Объявляет — TSharedRef<FJsonObject> JsonObject(new FJsonObject());
39 Вызывает ToJson(*JsonObject)
40 Объявляет — auto JsonWriter = TJsonWriterFactory<TCHAR, TCondensedJsonPrintPolicy<TCHAR> >::Create(&PayloadJsonStr);
41 Вызывает FJsonSerializer::Serialize(JsonObject, JsonWriter)
42 Вызывает JsonWriter->Close()
43 Возвращает PayloadJsonStr
```

<a id="sym-549357"></a>

## FOnlineMessagePayload::FromJson

Plugins/Online/OnlineSubsystem/Source/Private/OnlineMessage.cpp, строка 46 · function

```
void FOnlineMessagePayload::FromJson(const FJsonObject & JsonObject)
```

AST · строки 46–62

```
48 Если (JsonObject.HasTypedField<EJson::Object>(TEXT("Properties")))
50   Вызывает KeyValData.Empty()
51   Объявляет — const TSharedPtr<FJsonObject>& JsonProperties = JsonObject.GetObjectField(TEXT("Properties"));
52   Перебор — for (auto& JsonProperty : JsonProperties->Values)
54     Объявляет — FString PropertyName;
55     Объявляет — FVariantData PropertyData;
56     Если (PropertyData.FromJsonValue(JsonProperty.Key, JsonProperty.Value.ToSharedRef(), PropertyName))
58       Вызывает KeyValData.Add(PropertyName, PropertyData)
```

<a id="sym-549358"></a>

## FOnlineMessagePayload::FromJsonStr

Plugins/Online/OnlineSubsystem/Source/Private/OnlineMessage.cpp, строка 64 · function

```
void FOnlineMessagePayload::FromJsonStr(const FString & JsonStr)
```

AST · строки 64–73

```
66 Объявляет — TSharedPtr<FJsonObject> JsonObject;
67 Объявляет — TSharedRef<TJsonReader<> > JsonReader = TJsonReaderFactory<>::Create(JsonStr);
68 Если (FJsonSerializer::Deserialize(JsonReader, JsonObject) && JsonObject.IsValid())
71   Вызывает FromJson(*JsonObject)
```

<a id="sym-549359"></a>

## FOnlineMessagePayload::GetAttribute

Plugins/Online/OnlineSubsystem/Source/Private/OnlineMessage.cpp, строка 75 · function

```
bool FOnlineMessagePayload::GetAttribute(const FString & AttrName,FVariantData & OutAttrValue) const
```

AST · строки 75–84

```
77 Объявляет — const FVariantData* Value = KeyValData.Find(AttrName);
78 Если (Value != NULL)
80   Записывает в OutAttrValue значение *Value
81   Возвращает true
83 Возвращает false
```

<a id="sym-549360"></a>

## FOnlineMessagePayload::SetAttribute

Plugins/Online/OnlineSubsystem/Source/Private/OnlineMessage.cpp, строка 86 · function

```
void FOnlineMessagePayload::SetAttribute(const FString & AttrName,const FVariantData & AttrValue)
```

Передаёт управление KeyValData.Add с аргументами AttrName, AttrValue. Сам вызов записан как отдельная инструкция.

AST · строки 86–89

```
88 Вызывает KeyValData.Add(AttrName, AttrValue)
```

<a id="sym-549361"></a>

## FOnlineNotification::FOnlineNotification

Plugins/Online/OnlineSubsystem/Source/Private/OnlineNotification.cpp, строка 7 · function

```
FOnlineNotification::FOnlineNotification(const FString & InTypeStr,const TSharedPtr<FJsonValue> & InPayload,FUniqueNetIdPtr InToUserId,FUniqueNetIdPtr InFromUserId,const FString & InClientRequestIdStr)
```

AST · строки 7–20

```
14 Инициализирует — : TypeStr(InTypeStr) , Payload(InPayload.IsValid() ? InPayload->AsObject() : nullptr) , ToUserId(InToUserId) , FromUserId(InFromUserId) , ClientRequestIdStr(InClientRequestIdStr)
19 Пустое тело функции.
```

<a id="sym-549362"></a>

## FOnlineNotification::ParsePayload

Plugins/Online/OnlineSubsystem/Source/Private/OnlineNotification.cpp, строка 22 · function

```
bool FOnlineNotification::ParsePayload(UStruct * StructType,void * StructPtr) const
```

AST · строки 22–26

```
24 Вызывает check(StructType && StructPtr)
25 Возвращает Payload.IsValid() && FJsonObjectConverter::JsonObjectToUStruct(Payload.ToSharedRef(), StructType, StructPtr, 0, 0)
```

<a id="sym-549363"></a>

## FOnlineNotification::SetTypeFromPayload

Plugins/Online/OnlineSubsystem/Source/Private/OnlineNotification.cpp, строка 28 · function

```
void FOnlineNotification::SetTypeFromPayload()
```

AST · строки 28–39

```
31 Если (Payload.IsValid() && TypeStr.IsEmpty())
33   Если (!Payload->TryGetStringField(TEXT("Type"), TypeStr))
35     Вызывает UE_LOG_ONLINE(Error, TEXT("No type in notification JSON object"))
36     Записывает в TypeStr значение TEXT("<no type>")
```

<a id="sym-549364"></a>

## FOnlineNotification::SetClientRequestIdFromPayload

Plugins/Online/OnlineSubsystem/Source/Private/OnlineNotification.cpp, строка 41 · function

```
void FOnlineNotification::SetClientRequestIdFromPayload()
```

AST · строки 41–51

```
43 Если (Payload.IsValid() && ClientRequestIdStr.IsEmpty())
45   Если (!Payload->TryGetStringField(TEXT("client_request_id"), ClientRequestIdStr))
47     Вызывает UE_LOG_ONLINE(Error, TEXT("No client_request_id in notification JSON object"))
48     Записывает в ClientRequestIdStr значение TEXT("")
```

<a id="sym-549365"></a>

## FOnlineNotificationHandler::AddSystemNotificationBinding_Handle

Plugins/Online/OnlineSubsystem/Source/Private/OnlineNotificationHandler.cpp, строка 9 · function

```
FDelegateHandle FOnlineNotificationHandler::AddSystemNotificationBinding_Handle(FString NotificationType,const FOnlineNotificationBinding & NewBinding)
```

AST · строки 9–20

```
11 Если (!NewBinding.NotificationDelegate.IsBound())
13   Вызывает UE_LOG_ONLINE(Error, TEXT("Adding empty notification binding for type %s"), *NotificationType)
14   Возвращает FDelegateHandle()
17 Объявляет — TArray<FOnlineNotificationBinding>& FoundBindings = SystemBindingMap.FindOrAdd(NotificationType);
18 Вызывает FoundBindings.Add(NewBinding)
19 Возвращает FoundBindings.Last().NotificationDelegate.GetHandle()
```

<a id="sym-549366"></a>

## FOnlineNotificationHandler::RemoveSystemNotificationBinding

Plugins/Online/OnlineSubsystem/Source/Private/OnlineNotificationHandler.cpp, строка 22 · function

```
void FOnlineNotificationHandler::RemoveSystemNotificationBinding(FString NotificationType,FDelegateHandle RemoveHandle)
```

AST · строки 22–36

```
24 Объявляет — TArray<FOnlineNotificationBinding>* FoundBindings = SystemBindingMap.Find(NotificationType);
26 Объявляет — int32 BindingsRemoved = 0;
27 Если (FoundBindings)
29   Записывает в BindingsRemoved значение FoundBindings->RemoveAll([=](const FOnlineNotificationBinding& Binding) { return Binding.NotificationDelegate.GetHandle() == RemoveHandle; })
32 Если (BindingsRemoved == 0)
34   Вызывает UE_LOG_ONLINE(Error, TEXT("Attempted to remove binding that could not be found for type %s"), *NotificationType)
```

<a id="sym-549367"></a>

## FOnlineNotificationHandler::RemoveSystemNotificationBinding::__anonb038a4120102

Plugins/Online/OnlineSubsystem/Source/Private/OnlineNotificationHandler.cpp, строка 29 · function

```
FOnlineNotificationHandler::RemoveSystemNotificationBinding::__anonb038a4120102(const FOnlineNotificationBinding& Binding)
```

Лямбда AST · строки 29–29

```
29 Захват лямбды — [=]
29 Возвращает Binding.NotificationDelegate.GetHandle() == RemoveHandle
```

<a id="sym-549368"></a>

## FOnlineNotificationHandler::ResetSystemNotificationBindings

Plugins/Online/OnlineSubsystem/Source/Private/OnlineNotificationHandler.cpp, строка 39 · function

```
void FOnlineNotificationHandler::ResetSystemNotificationBindings()
```

Передаёт управление SystemBindingMap.Empty без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 39–42

```
41 Вызывает SystemBindingMap.Empty()
```

<a id="sym-549369"></a>

## FOnlineNotificationHandler::AddPlayerNotificationBinding_Handle

Plugins/Online/OnlineSubsystem/Source/Private/OnlineNotificationHandler.cpp, строка 47 · function

```
FDelegateHandle FOnlineNotificationHandler::AddPlayerNotificationBinding_Handle(const FUniqueNetId & PlayerId,FString NotificationType,const FOnlineNotificationBinding & NewBinding)
```

AST · строки 47–59

```
49 Если (!NewBinding.NotificationDelegate.IsBound())
51   Вызывает UE_LOG_ONLINE(Error, TEXT("Adding empty notification binding for type %s"), *NotificationType)
52   Возвращает FDelegateHandle()
55 Объявляет — NotificationTypeBindingsMap& FoundPlayerBindings = PlayerBindingMap.FindOrAdd(PlayerId.ToString());
56 Объявляет — TArray<FOnlineNotificationBinding>& FoundPlayerTypeBindings = FoundPlayerBindings.FindOrAdd(NotificationType);
57 Вызывает FoundPlayerTypeBindings.Add(NewBinding)
58 Возвращает FoundPlayerTypeBindings.Last().NotificationDelegate.GetHandle()
```

<a id="sym-549370"></a>

## FOnlineNotificationHandler::RemovePlayerNotificationBinding

Plugins/Online/OnlineSubsystem/Source/Private/OnlineNotificationHandler.cpp, строка 62 · function

```
void FOnlineNotificationHandler::RemovePlayerNotificationBinding(const FUniqueNetId & PlayerId,FString NotificationType,FDelegateHandle RemoveHandle)
```

AST · строки 62–82

```
64 Объявляет — int32 BindingsRemoved = 0;
66 Объявляет — NotificationTypeBindingsMap* FoundPlayerBindings = PlayerBindingMap.Find(PlayerId.ToString());
68 Если (FoundPlayerBindings)
70   Объявляет — TArray<FOnlineNotificationBinding>* FoundPlayerTypeBindings = FoundPlayerBindings->Find(NotificationType);
72   Если (FoundPlayerTypeBindings)
74     Записывает в BindingsRemoved значение FoundPlayerTypeBindings->RemoveAll([=](const FOnlineNotificationBinding& Binding) { return Binding.NotificationDelegate.GetHandle() == RemoveHandle; })
78 Если (BindingsRemoved == 0)
80   Вызывает UE_LOG_ONLINE(Error, TEXT("Attempted to remove binding that could not be found for player %s type %s"), *PlayerId.ToDebugString(), *NotificationType)
```

<a id="sym-549371"></a>

## FOnlineNotificationHandler::RemovePlayerNotificationBinding::__anonb038a4120202

Plugins/Online/OnlineSubsystem/Source/Private/OnlineNotificationHandler.cpp, строка 74 · function

```
FOnlineNotificationHandler::RemovePlayerNotificationBinding::__anonb038a4120202(const FOnlineNotificationBinding& Binding)
```

Лямбда AST · строки 74–74

```
74 Захват лямбды — [=]
74 Возвращает Binding.NotificationDelegate.GetHandle() == RemoveHandle
```

<a id="sym-549372"></a>

## FOnlineNotificationHandler::ResetPlayerNotificationBindings

Plugins/Online/OnlineSubsystem/Source/Private/OnlineNotificationHandler.cpp, строка 85 · function

```
void FOnlineNotificationHandler::ResetPlayerNotificationBindings(const FUniqueNetId & PlayerId)
```

AST · строки 85–92

```
87 Объявляет — NotificationTypeBindingsMap* FoundPlayerBindings = PlayerBindingMap.Find(PlayerId.ToString());
88 Если (FoundPlayerBindings)
90   Вызывает FoundPlayerBindings->Reset()
```

<a id="sym-549373"></a>

## FOnlineNotificationHandler::ResetAllPlayerNotificationBindings

Plugins/Online/OnlineSubsystem/Source/Private/OnlineNotificationHandler.cpp, строка 95 · function

```
void FOnlineNotificationHandler::ResetAllPlayerNotificationBindings()
```

Передаёт управление PlayerBindingMap.Reset без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 95–98

```
97 Вызывает PlayerBindingMap.Reset()
```

<a id="sym-549374"></a>

## FOnlineNotificationHandler::DeliverNotification

Plugins/Online/OnlineSubsystem/Source/Private/OnlineNotificationHandler.cpp, строка 102 · function

```
void FOnlineNotificationHandler::DeliverNotification(const FOnlineNotification & Notification)
```

AST · строки 102–152

```
104 Объявляет — EOnlineNotificationResult CurrentResult = EOnlineNotificationResult::None;
108 Объявляет — TArray<FOnlineNotificationBinding>* FoundSystemBindings = SystemBindingMap.Find(Notification.TypeStr);
110 Если (FoundSystemBindings)
112   Цикл — for (int32 i = 0; i < FoundSystemBindings->Num(); i++)
114     Объявляет — const FOnlineNotificationBinding& Binding = (*FoundSystemBindings)[i];
116     Если (Binding.NotificationDelegate.IsBound())
118       Записывает в CurrentResult значение Binding.NotificationDelegate.Execute(Notification)
125 Если (Notification.ToUserId.IsValid())
127   Объявляет — NotificationTypeBindingsMap* FoundPlayerBinding = PlayerBindingMap.Find(Notification.ToUserId->ToString());
129   Если (FoundPlayerBinding)
131     Объявляет — TArray<FOnlineNotificationBinding>* FoundPlayerTypeBindings = FoundPlayerBinding->Find(Notification.TypeStr);
132     Если (FoundPlayerTypeBindings)
134       Цикл — for (int32 i = 0; i < FoundPlayerTypeBindings->Num(); i++)
136         Объявляет — const FOnlineNotificationBinding& Binding = (*FoundPlayerTypeBindings)[i];
138         Если (Binding.NotificationDelegate.IsBound())
140           Записывает в CurrentResult значение Binding.NotificationDelegate.Execute(Notification)
147 Если (CurrentResult == EOnlineNotificationResult::None)
150   Вызывает UE_LOG_ONLINE(Error, TEXT("Received an onlinenotification that was not handled. Type %s for %s"), *Notification.TypeStr, Notification.ToUserId.IsValid() ? *Notification.ToUserId->ToString() : TEXT("<system notification>"))
```

<a id="sym-549375"></a>

## FOnlineNotificationTransportManager::~FOnlineNotificationTransportManager

Plugins/Online/OnlineSubsystem/Source/Private/OnlineNotificationTransportManager.cpp, строка 5 · function

```
FOnlineNotificationTransportManager::~FOnlineNotificationTransportManager()
```

AST · строки 5–7

```
6 Пустое тело функции.
```

<a id="sym-549376"></a>

## FOnlineNotificationTransportManager::SendNotification

Plugins/Online/OnlineSubsystem/Source/Private/OnlineNotificationTransportManager.cpp, строка 9 · function

```
bool FOnlineNotificationTransportManager::SendNotification(FNotificationTransportId TransportType,const FOnlineNotification & Notification)
```

AST · строки 9–21

```
11 Объявляет — IOnlineNotificationTransportPtr* TransportPtrPtr = TransportMap.Find(TransportType);
12 Если (TransportPtrPtr != NULL)
14   Объявляет — bool result = (*TransportPtrPtr)->SendNotification(Notification);
15   Возвращает result
17 Иначе
19   Возвращает false
```

<a id="sym-549377"></a>

## FOnlineNotificationTransportManager::ReceiveTransportMessage

Plugins/Online/OnlineSubsystem/Source/Private/OnlineNotificationTransportManager.cpp, строка 23 · function

```
bool FOnlineNotificationTransportManager::ReceiveTransportMessage(FNotificationTransportId TransportType,const IOnlineNotificationTransportMessage & TransportMessage)
```

AST · строки 23–35

```
25 Объявляет — IOnlineNotificationTransportPtr* TransportPtrPtr = TransportMap.Find(TransportType);
26 Если (TransportPtrPtr != NULL)
28   Объявляет — bool result = (*TransportPtrPtr)->ReceiveNotification(TransportMessage);
29   Возвращает result
31 Иначе
33   Возвращает false
```

<a id="sym-549378"></a>

## FOnlineNotificationTransportManager::GetNotificationTransport

Plugins/Online/OnlineSubsystem/Source/Private/OnlineNotificationTransportManager.cpp, строка 37 · function

```
IOnlineNotificationTransportPtr FOnlineNotificationTransportManager::GetNotificationTransport(FNotificationTransportId TransportType)
```

AST · строки 37–49

```
39 Объявляет — IOnlineNotificationTransportPtr* TransportPtrPtr = TransportMap.Find(TransportType);
41 Если (TransportPtrPtr != NULL)
43   Возвращает *TransportPtrPtr
45 Иначе
47   Возвращает NULL
```

<a id="sym-549379"></a>

## FOnlineNotificationTransportManager::AddNotificationTransport

Plugins/Online/OnlineSubsystem/Source/Private/OnlineNotificationTransportManager.cpp, строка 51 · function

```
void FOnlineNotificationTransportManager::AddNotificationTransport(IOnlineNotificationTransportPtr Transport)
```

AST · строки 51–54

```
53 Вызывает TransportMap.Add(Transport->GetNotificationTransportId(), Transport)
```

<a id="sym-549380"></a>

## FOnlineNotificationTransportManager::RemoveNotificationTransport

Plugins/Online/OnlineSubsystem/Source/Private/OnlineNotificationTransportManager.cpp, строка 56 · function

```
void FOnlineNotificationTransportManager::RemoveNotificationTransport(FNotificationTransportId TransportType)
```

Передаёт управление TransportMap.Remove с аргументами TransportType. Сам вызов записан как отдельная инструкция.

AST · строки 56–59

```
58 Вызывает TransportMap.Remove(TransportType)
```

<a id="sym-549381"></a>

## FOnlineNotificationTransportManager::ResetNotificationTransports

Plugins/Online/OnlineSubsystem/Source/Private/OnlineNotificationTransportManager.cpp, строка 61 · function

```
void FOnlineNotificationTransportManager::ResetNotificationTransports()
```

Передаёт управление TransportMap.Empty без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 61–64

```
63 Вызывает TransportMap.Empty()
```

<a id="sym-549382"></a>

## DEFINE_LOG_CATEGORY

Plugins/Online/OnlineSubsystem/Source/Private/OnlinePartyInterface.cpp, строка 8 · prototype

```
DEFINE_LOG_CATEGORY(LogOnlineParty)
```

[Одноимённые определения макроса](macros.md#macro-422)

<a id="sym-549383"></a>

## FOnlinePartyData::operator ==

Plugins/Online/OnlineSubsystem/Source/Private/OnlinePartyInterface.cpp, строка 12 · function

```
bool FOnlinePartyData::operator ==(const FOnlinePartyData & Other) const
```

Возвращает результат KeyValAttrs.OrderIndependentCompareEqual с аргументами Other.KeyValAttrs. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 12–16

```
15 Возвращает KeyValAttrs.OrderIndependentCompareEqual(Other.KeyValAttrs)
```

<a id="sym-549384"></a>

## FOnlinePartyData::operator !=

Plugins/Online/OnlineSubsystem/Source/Private/OnlinePartyInterface.cpp, строка 18 · function

```
bool FOnlinePartyData::operator !=(const FOnlinePartyData & Other) const
```

AST · строки 18–21

```
20 Возвращает !operator==(Other)
```

<a id="sym-549385"></a>

## FOnlinePartyData::GetDirtyKeyValAttrs

Plugins/Online/OnlineSubsystem/Source/Private/OnlinePartyInterface.cpp, строка 23 · function

```
void FOnlinePartyData::GetDirtyKeyValAttrs(FOnlineKeyValuePairs<FString,FVariantData> & OutDirtyAttrs,TArray<FString> & OutRemovedAttrs) const
```

AST · строки 23–37

```
25 Перебор — for (const FString& PropertyName : DirtyKeys)
27   Объявляет — const FVariantData* PropertyValue = KeyValAttrs.Find(PropertyName);
28   Если (PropertyValue)
30     Вызывает OutDirtyAttrs.Emplace(PropertyName, *PropertyValue)
32   Иначе
34     Вызывает OutRemovedAttrs.Emplace(PropertyName)
```

<a id="sym-549386"></a>

## FOnlinePartyData::ToJsonFull

Plugins/Online/OnlineSubsystem/Source/Private/OnlinePartyInterface.cpp, строка 39 · function

```
void FOnlinePartyData::ToJsonFull(FString & JsonString) const
```

AST · строки 39–52

```
41 Вызывает JsonString.Empty()
44 Объявляет — TSharedRef<FJsonObject> JsonObject(new FJsonObject());
45 Объявляет — TSharedRef<FJsonObject> JsonProperties = GetAllAttributesAsJsonObject();
46 Вызывает JsonObject->SetNumberField(TEXT("Rev"), RevisionCount)
47 Вызывает JsonObject->SetObjectField(TEXT("Attrs"), JsonProperties)
49 Объявляет — auto JsonWriter = TJsonWriterFactory<TCHAR, TCondensedJsonPrintPolicy<TCHAR> >::Create(&JsonString);
50 Вызывает FJsonSerializer::Serialize(JsonObject, JsonWriter)
51 Вызывает JsonWriter->Close()
```

<a id="sym-549387"></a>

## FOnlinePartyData::ToJsonDirty

Plugins/Online/OnlineSubsystem/Source/Private/OnlinePartyInterface.cpp, строка 54 · function

```
void FOnlinePartyData::ToJsonDirty(FString & JsonString) const
```

AST · строки 54–74

```
56 Вызывает JsonString.Empty()
59 Объявляет — TSharedRef<FJsonObject> JsonObject(new FJsonObject());
60 Объявляет — TSharedRef<FJsonObject> JsonProperties = MakeShared<FJsonObject>();
61 Перебор — for (const FString& PropertyName : DirtyKeys)
63   Объявляет — const FVariantData* PropertyValue = KeyValAttrs.Find(PropertyName);
64   Вызывает check(PropertyValue)
66   Вызывает PropertyValue->AddToJsonObject(JsonProperties, PropertyName)
68 Вызывает JsonObject->SetNumberField(TEXT("Rev"), RevisionCount)
69 Вызывает JsonObject->SetObjectField(TEXT("Attrs"), JsonProperties)
71 Объявляет — auto JsonWriter = TJsonWriterFactory<TCHAR, TCondensedJsonPrintPolicy<TCHAR> >::Create(&JsonString);
72 Вызывает FJsonSerializer::Serialize(JsonObject, JsonWriter)
73 Вызывает JsonWriter->Close()
```

<a id="sym-549388"></a>

## FOnlinePartyData::GetAllAttributesAsJsonObject

Plugins/Online/OnlineSubsystem/Source/Private/OnlinePartyInterface.cpp, строка 76 · function

```
TSharedRef<FJsonObject> FOnlinePartyData::GetAllAttributesAsJsonObject() const
```

AST · строки 76–87

```
78 Объявляет — TSharedRef<FJsonObject> JsonProperties = MakeShared<FJsonObject>();
79 Перебор — for (const TPair<FString, FVariantData>& Iterator : KeyValAttrs)
81   Объявляет — const FString& PropertyName = Iterator.Key;
82   Объявляет — const FVariantData& PropertyValue = Iterator.Value;
84   Вызывает PropertyValue.AddToJsonObject(JsonProperties, PropertyName)
86 Возвращает JsonProperties
```

<a id="sym-549389"></a>

## FOnlinePartyData::GetAllAttributesAsJsonObjectString

Plugins/Online/OnlineSubsystem/Source/Private/OnlinePartyInterface.cpp, строка 89 · function

```
FString FOnlinePartyData::GetAllAttributesAsJsonObjectString() const
```

AST · строки 89–98

```
91 Объявляет — TSharedRef<FJsonObject> JsonProperties = GetAllAttributesAsJsonObject();
93 Объявляет — FString JsonString;
94 Объявляет — auto JsonWriter = TJsonWriterFactory<TCHAR, TCondensedJsonPrintPolicy<TCHAR> >::Create(&JsonString);
95 Вызывает FJsonSerializer::Serialize(JsonProperties, JsonWriter)
96 Вызывает JsonWriter->Close()
97 Возвращает JsonString
```

<a id="sym-549390"></a>

## FOnlinePartyData::FromJson

Plugins/Online/OnlineSubsystem/Source/Private/OnlinePartyInterface.cpp, строка 100 · function

```
void FOnlinePartyData::FromJson(const FString & JsonString)
```

AST · строки 100–132

```
103 Объявляет — TSharedPtr<FJsonObject> JsonObject;
104 Объявляет — TSharedRef<TJsonReader<> > JsonReader = TJsonReaderFactory<>::Create(JsonString);
105 Если (FJsonSerializer::Deserialize(JsonReader, JsonObject) && JsonObject.IsValid())
108   Если (JsonObject->HasTypedField<EJson::Object>(TEXT("Attrs")))
110     Объявляет — const TSharedPtr<FJsonObject>& JsonProperties = JsonObject->GetObjectField(TEXT("Attrs"));
111     Перебор — for (const TPair<FJsonObject::FStringType, TSharedPtr<FJsonValue>>& JsonProperty : JsonProperties->Values)
113       Объявляет — FString PropertyName;
114       Объявляет — FVariantData PropertyData;
115       Если (PropertyData.FromJsonValue(FString(JsonProperty.Key), JsonProperty.Value.ToSharedRef(), PropertyName))
117         Вызывает KeyValAttrs.Add(PropertyName, PropertyData)
122   Если (JsonObject->HasTypedField<EJson::Number>(TEXT("Rev")))
124     Объявляет — int32 NewRevisionCount = JsonObject->GetIntegerField(TEXT("Rev"));
125     Если ((RevisionCount != 0) && (NewRevisionCount != RevisionCount) && (NewRevisionCount != (RevisionCount + 1)))
127       Вызывает UE_LOG_ONLINE_PARTY(Warning, TEXT("Unexpected revision received.  Current %d, new %d"), RevisionCount, NewRevisionCount)
129     Записывает в RevisionCount значение NewRevisionCount
```

<a id="sym-549391"></a>

## FPartyInvitationRecipient::ToDebugString

Plugins/Online/OnlineSubsystem/Source/Private/OnlinePartyInterface.cpp, строка 134 · function

```
FString FPartyInvitationRecipient::ToDebugString() const
```

AST · строки 134–137

```
136 Возвращает FString::Printf(TEXT("Id=[%s], PlatformData=[%s]"), *Id->ToDebugString(), *PlatformData)
```

<a id="sym-549392"></a>

## FPartyConfiguration::operator ==

Plugins/Online/OnlineSubsystem/Source/Private/OnlinePartyInterface.cpp, строка 139 · function

```
bool FPartyConfiguration::operator ==(const FPartyConfiguration & Other) const
```

AST · строки 139–151

```
141 Возвращает JoinRequestAction == Other.JoinRequestAction && PresencePermissions == Other.PresencePermissions && InvitePermissions == Other.InvitePermissions && bChatEnabled == Other.bChatEnabled && bIsAcceptingMembers == Other.bIsAcceptingMembers && NotAcceptingMembersReason == Other.NotAcceptingMembersReason && MaxMembers == Other.MaxMembers && Nickname == Other.Nickname && Description == Other.Description && Password == Other.Password
```

<a id="sym-549393"></a>

## FPartyConfiguration::operator !=

Plugins/Online/OnlineSubsystem/Source/Private/OnlinePartyInterface.cpp, строка 153 · function

```
bool FPartyConfiguration::operator !=(const FPartyConfiguration & Other) const
```

AST · строки 153–156

```
155 Возвращает !operator==(Other)
```

<a id="sym-549394"></a>

## ToString

Plugins/Online/OnlineSubsystem/Source/Private/OnlinePartyInterface.cpp, строка 158 · function

```
const TCHAR * ToString(const EPartyState Value)
```

AST · строки 158–192

```
160 Выбор ветви — switch (Value)
162   Ветка EPartyState::None
164     Возвращает TEXT("None")
166   Ветка EPartyState::CreatePending
168     Возвращает TEXT("CreatePending")
170   Ветка EPartyState::JoinPending
172     Возвращает TEXT("JoinPending")
174   Ветка EPartyState::LeavePending
176     Возвращает TEXT("LeavePending")
178   Ветка EPartyState::Active
180     Возвращает TEXT("Active")
182   Ветка EPartyState::Disconnected
184     Возвращает TEXT("Disconnected")
186   Ветка EPartyState::CleanUp
188     Возвращает TEXT("CleanUp")
191 Возвращает TEXT("Unknown")
```

<a id="sym-549395"></a>

## EPartyStateFromString

Plugins/Online/OnlineSubsystem/Source/Private/OnlinePartyInterface.cpp, строка 194 · function

```
EPartyState EPartyStateFromString(const TCHAR * Value)
```

AST · строки 194–221

```
196 Если (FCString::Stricmp(Value, TEXT("CreatePending")) == 0)
198   Возвращает EPartyState::CreatePending
200 Иначе
200   Если (FCString::Stricmp(Value, TEXT("JoinPending")) == 0)
202     Возвращает EPartyState::JoinPending
204   Иначе
204     Если (FCString::Stricmp(Value, TEXT("LeavePending")) == 0)
206       Возвращает EPartyState::LeavePending
208     Иначе
208       Если (FCString::Stricmp(Value, TEXT("Active")) == 0)
210         Возвращает EPartyState::Active
212       Иначе
212         Если (FCString::Stricmp(Value, TEXT("Disconnected")) == 0)
214           Возвращает EPartyState::Disconnected
216         Иначе
216           Если (FCString::Stricmp(Value, TEXT("CleanUp")) == 0)
218             Возвращает EPartyState::CleanUp
220 Возвращает EPartyState::None
```

<a id="sym-549396"></a>

## ToString

Plugins/Online/OnlineSubsystem/Source/Private/OnlinePartyInterface.cpp, строка 223 · function

```
const TCHAR * ToString(const EMemberConnectionStatus Value)
```

AST · строки 223–238

```
225 Выбор ветви — switch (Value)
227   Ветка EMemberConnectionStatus::Uninitialized
228     Возвращает TEXT("Uninitialized")
229   Ветка EMemberConnectionStatus::Disconnected
230     Возвращает TEXT("Disconnected")
231   Ветка EMemberConnectionStatus::Initializing
232     Возвращает TEXT("Initializing")
233   Ветка EMemberConnectionStatus::Connected
234     Возвращает TEXT("Connected")
236 Вызывает checkNoEntry()
237 Возвращает TEXT("Uninitialized")
```

<a id="sym-549397"></a>

## ToString

Plugins/Online/OnlineSubsystem/Source/Private/OnlinePartyInterface.cpp, строка 240 · function

```
const TCHAR * ToString(const EMemberExitedReason Value)
```

AST · строки 240–262

```
242 Выбор ветви — switch (Value)
244   Ветка EMemberExitedReason::Unknown
246     Возвращает TEXT("Unknown")
248   Ветка EMemberExitedReason::Left
250     Возвращает TEXT("Left")
252   Ветка EMemberExitedReason::Removed
254     Возвращает TEXT("Removed")
256   Ветка EMemberExitedReason::Kicked
258     Возвращает TEXT("Kicked")
261 Возвращает TEXT("Unknown")
```

<a id="sym-549398"></a>

## ToString

Plugins/Online/OnlineSubsystem/Source/Private/OnlinePartyInterface.cpp, строка 264 · function

```
const TCHAR * ToString(const EPartyInvitationRemovedReason Value)
```

AST · строки 264–294

```
266 Выбор ветви — switch (Value)
268   Ветка EPartyInvitationRemovedReason::Unknown
270     Возвращает TEXT("Unknown")
272   Ветка EPartyInvitationRemovedReason::Accepted
274     Возвращает TEXT("Accepted")
276   Ветка EPartyInvitationRemovedReason::Declined
278     Возвращает TEXT("Declined")
280   Ветка EPartyInvitationRemovedReason::Cleared
282     Возвращает TEXT("Cleared")
284   Ветка EPartyInvitationRemovedReason::Expired
286     Возвращает TEXT("Expired")
288   Ветка EPartyInvitationRemovedReason::Invalidated
290     Возвращает TEXT("Invalidated")
293 Возвращает TEXT("Unknown")
```

<a id="sym-549399"></a>

## ToString

Plugins/Online/OnlineSubsystem/Source/Private/OnlinePartyInterface.cpp, строка 296 · function

```
const TCHAR * ToString(const EPartyRequestToJoinRemovedReason Value)
```

AST · строки 296–322

```
298 Выбор ветви — switch (Value)
300   Ветка EPartyRequestToJoinRemovedReason::Unknown
302     Возвращает TEXT("Unknown")
304   Ветка EPartyRequestToJoinRemovedReason::Cancelled
306     Возвращает TEXT("Cancelled")
308   Ветка EPartyRequestToJoinRemovedReason::Expired
310     Возвращает TEXT("Expired")
312   Ветка EPartyRequestToJoinRemovedReason::Dismissed
314     Возвращает TEXT("Dismissed")
316   Ветка EPartyRequestToJoinRemovedReason::Accepted
318     Возвращает TEXT("Accepted")
321 Возвращает TEXT("Unknown")
```

<a id="sym-549400"></a>

## ToString

Plugins/Online/OnlineSubsystem/Source/Private/OnlinePartyInterface.cpp, строка 324 · function

```
const TCHAR * ToString(const ECreatePartyCompletionResult Value)
```

AST · строки 324–366

```
326 Выбор ветви — switch (Value)
328   Ветка ECreatePartyCompletionResult::UnknownClientFailure
330     Возвращает TEXT("UnknownClientFailure")
332   Ветка ECreatePartyCompletionResult::AlreadyCreatingParty
334     Возвращает TEXT("AlreadyCreatingParty")
336   Ветка ECreatePartyCompletionResult::AlreadyInParty
338     Возвращает TEXT("AlreadyInParty")
340   Ветка ECreatePartyCompletionResult::FailedToCreateMucRoom
342     Возвращает TEXT("FailedToCreateMucRoom")
344   Ветка ECreatePartyCompletionResult::NoResponse
346     Возвращает TEXT("NoResponse")
348   Ветка ECreatePartyCompletionResult::LoggedOut
350     Возвращает TEXT("LoggedOut")
352   Ветка ECreatePartyCompletionResult::NotPrimaryUser
354     Возвращает TEXT("NotPrimaryUser")
356   Ветка ECreatePartyCompletionResult::UnknownInternalFailure
358     Возвращает TEXT("UnknownInternalFailure")
360   Ветка ECreatePartyCompletionResult::Succeeded
362     Возвращает TEXT("Succeeded")
365 Возвращает TEXT("Unknown")
```

<a id="sym-549401"></a>

## ToString

Plugins/Online/OnlineSubsystem/Source/Private/OnlinePartyInterface.cpp, строка 368 · function

```
const TCHAR * ToString(const ESendPartyInvitationCompletionResult Value)
```

AST · строки 368–406

```
370 Выбор ветви — switch (Value)
372   Ветка ESendPartyInvitationCompletionResult::NotLoggedIn
374     Возвращает TEXT("NotLoggedIn")
376   Ветка ESendPartyInvitationCompletionResult::InvitePending
378     Возвращает TEXT("InvitePending")
380   Ветка ESendPartyInvitationCompletionResult::AlreadyInParty
382     Возвращает TEXT("AlreadyInParty")
384   Ветка ESendPartyInvitationCompletionResult::PartyFull
386     Возвращает TEXT("PartyFull")
388   Ветка ESendPartyInvitationCompletionResult::NoPermission
390     Возвращает TEXT("NoPermission")
392   Ветка ESendPartyInvitationCompletionResult::RateLimited
394     Возвращает TEXT("RateLimited")
396   Ветка ESendPartyInvitationCompletionResult::UnknownInternalFailure
398     Возвращает TEXT("UnknownInternalFailure")
400   Ветка ESendPartyInvitationCompletionResult::Succeeded
402     Возвращает TEXT("Succeeded")
405 Возвращает TEXT("Unknown")
```

<a id="sym-549402"></a>

## ToString

Plugins/Online/OnlineSubsystem/Source/Private/OnlinePartyInterface.cpp, строка 408 · function

```
const TCHAR * ToString(const EJoinPartyCompletionResult Value)
```

AST · строки 408–498

```
410 Выбор ветви — switch (Value)
412   Ветка EJoinPartyCompletionResult::UnknownClientFailure
414     Возвращает TEXT("UnknownClientFailure")
416   Ветка EJoinPartyCompletionResult::BadBuild
418     Возвращает TEXT("BadBuild")
420   Ветка EJoinPartyCompletionResult::InvalidAccessKey
422     Возвращает TEXT("InvalidAccessKey")
424   Ветка EJoinPartyCompletionResult::AlreadyInLeadersJoiningList
426     Возвращает TEXT("AlreadyInLeadersJoiningList")
428   Ветка EJoinPartyCompletionResult::AlreadyInLeadersPartyRoster
430     Возвращает TEXT("AlreadyInLeadersPartyRoster")
432   Ветка EJoinPartyCompletionResult::NoSpace
434     Возвращает TEXT("NoSpace")
436   Ветка EJoinPartyCompletionResult::NotApproved
438     Возвращает TEXT("NotApproved")
440   Ветка EJoinPartyCompletionResult::RequesteeNotMember
442     Возвращает TEXT("RequesteeNotMember")
444   Ветка EJoinPartyCompletionResult::RequesteeNotLeader
446     Возвращает TEXT("RequesteeNotLeader")
448   Ветка EJoinPartyCompletionResult::NoResponse
450     Возвращает TEXT("NoResponse")
452   Ветка EJoinPartyCompletionResult::LoggedOut
454     Возвращает TEXT("LoggedOut")
456   Ветка EJoinPartyCompletionResult::IncompatiblePlatform
458     Возвращает TEXT("IncompatiblePlatform")
460   Ветка EJoinPartyCompletionResult::AlreadyJoiningParty
462     Возвращает TEXT("AlreadyJoiningParty")
464   Ветка EJoinPartyCompletionResult::AlreadyInParty
466     Возвращает TEXT("AlreadyInParty")
468   Ветка EJoinPartyCompletionResult::JoinInfoInvalid
470     Возвращает TEXT("JoinInfoInvalid")
472   Ветка EJoinPartyCompletionResult::AlreadyInPartyOfSpecifiedType
474     Возвращает TEXT("AlreadyInPartyOfSpecifiedType")
476   Ветка EJoinPartyCompletionResult::MessagingFailure
478     Возвращает TEXT("MessagingFailure")
480   Ветка EJoinPartyCompletionResult::GameSpecificReason
482     Возвращает TEXT("GameSpecificReason")
484   Ветка EJoinPartyCompletionResult::MismatchedApp
486     Возвращает TEXT("MismatchedApp")
488   Ветка EJoinPartyCompletionResult::Succeeded
490     Возвращает TEXT("Succeeded")
492   Ветка EJoinPartyCompletionResult::UnknownInternalFailure
494     Возвращает TEXT("DeprecatedUnknownInternalFailure")
497 Возвращает TEXT("Unknown")
```

<a id="sym-549403"></a>

## ToString

Plugins/Online/OnlineSubsystem/Source/Private/OnlinePartyInterface.cpp, строка 500 · function

```
const TCHAR * ToString(const ELeavePartyCompletionResult Value)
```

AST · строки 500–550

```
502 Выбор ветви — switch (Value)
504   Ветка ELeavePartyCompletionResult::UnknownClientFailure
506     Возвращает TEXT("UnknownClientFailure")
508   Ветка ELeavePartyCompletionResult::NoResponse
510     Возвращает TEXT("NoResponse")
512   Ветка ELeavePartyCompletionResult::LoggedOut
514     Возвращает TEXT("LoggedOut")
516   Ветка ELeavePartyCompletionResult::UnknownParty
518     Возвращает TEXT("UnknownParty")
520   Ветка ELeavePartyCompletionResult::LeavePending
522     Возвращает TEXT("LeavePending")
524   Ветка ELeavePartyCompletionResult::Succeeded
526     Возвращает TEXT("Succeeded")
528   Ветка ELeavePartyCompletionResult::UnknownLocalUser
530     Возвращает TEXT("DeprecatedUnknownLocalUser")
532   Ветка ELeavePartyCompletionResult::NotMember
534     Возвращает TEXT("DeprecatedNotMember")
536   Ветка ELeavePartyCompletionResult::MessagingFailure
538     Возвращает TEXT("DeprecatedMessagingFailure")
540   Ветка ELeavePartyCompletionResult::UnknownTransportFailure
542     Возвращает TEXT("DeprecatedUnknownTransportFailure")
544   Ветка ELeavePartyCompletionResult::UnknownInternalFailure
546     Возвращает TEXT("DeprecatedUnknownInternalFailure")
549 Возвращает TEXT("Unknown")
```

<a id="sym-549404"></a>

## ToString

Plugins/Online/OnlineSubsystem/Source/Private/OnlinePartyInterface.cpp, строка 552 · function

```
const TCHAR * ToString(const EUpdateConfigCompletionResult Value)
```

AST · строки 552–594

```
554 Выбор ветви — switch (Value)
556   Ветка EUpdateConfigCompletionResult::UnknownClientFailure
558     Возвращает TEXT("UnknownClientFailure")
560   Ветка EUpdateConfigCompletionResult::UnknownParty
562     Возвращает TEXT("UnknownParty")
564   Ветка EUpdateConfigCompletionResult::LocalMemberNotMember
566     Возвращает TEXT("LocalMemberNotMember")
568   Ветка EUpdateConfigCompletionResult::LocalMemberNotLeader
570     Возвращает TEXT("LocalMemberNotLeader")
572   Ветка EUpdateConfigCompletionResult::RemoteMemberNotMember
574     Возвращает TEXT("RemoteMemberNotMember")
576   Ветка EUpdateConfigCompletionResult::MessagingFailure
578     Возвращает TEXT("MessagingFailure")
580   Ветка EUpdateConfigCompletionResult::NoResponse
582     Возвращает TEXT("NoResponse")
584   Ветка EUpdateConfigCompletionResult::UnknownInternalFailure
586     Возвращает TEXT("UnknownInternalFailure")
588   Ветка EUpdateConfigCompletionResult::Succeeded
590     Возвращает TEXT("Succeeded")
593 Возвращает TEXT("Unknown")
```

<a id="sym-549405"></a>

## ToString

Plugins/Online/OnlineSubsystem/Source/Private/OnlinePartyInterface.cpp, строка 596 · function

```
const TCHAR * ToString(const EKickMemberCompletionResult Value)
```

AST · строки 596–642

```
598 Выбор ветви — switch (Value)
600   Ветка EKickMemberCompletionResult::UnknownClientFailure
602     Возвращает TEXT("UnknownClientFailure")
604   Ветка EKickMemberCompletionResult::UnknownParty
606     Возвращает TEXT("UnknownParty")
608   Ветка EKickMemberCompletionResult::LocalMemberNotMember
610     Возвращает TEXT("LocalMemberNotMember")
612   Ветка EKickMemberCompletionResult::LocalMemberNotLeader
614     Возвращает TEXT("LocalMemberNotLeader")
616   Ветка EKickMemberCompletionResult::RemoteMemberNotMember
618     Возвращает TEXT("RemoteMemberNotMember")
620   Ветка EKickMemberCompletionResult::MessagingFailure
622     Возвращает TEXT("MessagingFailure")
624   Ветка EKickMemberCompletionResult::NoResponse
626     Возвращает TEXT("NoResponse")
628   Ветка EKickMemberCompletionResult::LoggedOut
630     Возвращает TEXT("LoggedOut")
632   Ветка EKickMemberCompletionResult::UnknownInternalFailure
634     Возвращает TEXT("UnknownInternalFailure")
636   Ветка EKickMemberCompletionResult::Succeeded
638     Возвращает TEXT("Succeeded")
641 Возвращает TEXT("Unknown")
```

<a id="sym-549406"></a>

## ToString

Plugins/Online/OnlineSubsystem/Source/Private/OnlinePartyInterface.cpp, строка 644 · function

```
const TCHAR * ToString(const EPromoteMemberCompletionResult Value)
```

AST · строки 644–694

```
646 Выбор ветви — switch (Value)
648   Ветка EPromoteMemberCompletionResult::UnknownClientFailure
650     Возвращает TEXT("UnknownClientFailure")
652   Ветка EPromoteMemberCompletionResult::UnknownParty
654     Возвращает TEXT("UnknownParty")
656   Ветка EPromoteMemberCompletionResult::LocalMemberNotMember
658     Возвращает TEXT("LocalMemberNotMember")
660   Ветка EPromoteMemberCompletionResult::LocalMemberNotLeader
662     Возвращает TEXT("LocalMemberNotLeader")
664   Ветка EPromoteMemberCompletionResult::TargetIsSelf
666     Возвращает TEXT("TargetIsSelf")
668   Ветка EPromoteMemberCompletionResult::TargetNotMember
670     Возвращает TEXT("TargetNotMember")
672   Ветка EPromoteMemberCompletionResult::MessagingFailure
674     Возвращает TEXT("MessagingFailure")
676   Ветка EPromoteMemberCompletionResult::NoResponse
678     Возвращает TEXT("NoResponse")
680   Ветка EPromoteMemberCompletionResult::LoggedOut
682     Возвращает TEXT("LoggedOut")
684   Ветка EPromoteMemberCompletionResult::UnknownInternalFailure
686     Возвращает TEXT("UnknownInternalFailure")
688   Ветка EPromoteMemberCompletionResult::Succeeded
690     Возвращает TEXT("Succeeded")
693 Возвращает TEXT("Unknown")
```

<a id="sym-549407"></a>

## ToString

Plugins/Online/OnlineSubsystem/Source/Private/OnlinePartyInterface.cpp, строка 696 · function

```
const TCHAR * ToString(const EInvitationResponse Value)
```

AST · строки 696–718

```
698 Выбор ветви — switch (Value)
700   Ветка EInvitationResponse::UnknownFailure
702     Возвращает TEXT("UnknownFailure")
704   Ветка EInvitationResponse::BadBuild
706     Возвращает TEXT("BadBuild")
708   Ветка EInvitationResponse::Rejected
710     Возвращает TEXT("Rejected")
712   Ветка EInvitationResponse::Accepted
714     Возвращает TEXT("Accepted")
717 Возвращает TEXT("Unknown")
```

<a id="sym-549408"></a>

## ToString

Plugins/Online/OnlineSubsystem/Source/Private/OnlinePartyInterface.cpp, строка 720 · function

```
const TCHAR * ToString(const PartySystemPermissions::EPermissionType Value)
```

AST · строки 720–742

```
722 Выбор ветви — switch (Value)
724   Ветка PartySystemPermissions::EPermissionType::Noone
726     Возвращает TEXT("Noone")
728   Ветка PartySystemPermissions::EPermissionType::Leader
730     Возвращает TEXT("Leader")
732   Ветка PartySystemPermissions::EPermissionType::Friends
734     Возвращает TEXT("Friends")
736   Ветка PartySystemPermissions::EPermissionType::Anyone
738     Возвращает TEXT("Anyone")
741 Возвращает TEXT("Unknown")
```

<a id="sym-549409"></a>

## PartySystemPermissionTypeFromString

Plugins/Online/OnlineSubsystem/Source/Private/OnlinePartyInterface.cpp, строка 744 · function

```
PartySystemPermissions::EPermissionType PartySystemPermissionTypeFromString(const TCHAR * Value)
```

AST · строки 744–759

```
746 Если (FCString::Stricmp(Value, TEXT("Leader")) == 0)
748   Возвращает PartySystemPermissions::EPermissionType::Leader
750 Иначе
750   Если (FCString::Stricmp(Value, TEXT("Friends")) == 0)
752     Возвращает PartySystemPermissions::EPermissionType::Friends
754   Иначе
754     Если (FCString::Stricmp(Value, TEXT("Anyone")) == 0)
756       Возвращает PartySystemPermissions::EPermissionType::Anyone
758 Возвращает PartySystemPermissions::EPermissionType::Noone
```

<a id="sym-549410"></a>

## ToString

Plugins/Online/OnlineSubsystem/Source/Private/OnlinePartyInterface.cpp, строка 761 · function

```
const TCHAR * ToString(const EJoinRequestAction Value)
```

AST · строки 761–779

```
763 Выбор ветви — switch (Value)
765   Ветка EJoinRequestAction::Manual
767     Возвращает TEXT("Manual")
769   Ветка EJoinRequestAction::AutoApprove
771     Возвращает TEXT("AutoApprove")
773   Ветка EJoinRequestAction::AutoReject
775     Возвращает TEXT("AutoReject")
778 Возвращает TEXT("Unknown")
```

<a id="sym-549411"></a>

## ToString

Plugins/Online/OnlineSubsystem/Source/Private/OnlinePartyInterface.cpp, строка 781 · function

```
const TCHAR * ToString(const ERequestToJoinPartyCompletionResult Value)
```

AST · строки 781–819

```
783 Выбор ветви — switch (Value)
785   Ветка ERequestToJoinPartyCompletionResult::ValidationFailure
787     Возвращает TEXT("ValidationFailure")
789   Ветка ERequestToJoinPartyCompletionResult::NotAuthorized
791     Возвращает TEXT("NotAuthorized")
793   Ветка ERequestToJoinPartyCompletionResult::Forbidden
795     Возвращает TEXT("Forbidden")
797   Ветка ERequestToJoinPartyCompletionResult::UserNotFound
799     Возвращает TEXT("UserNotFound")
801   Ветка ERequestToJoinPartyCompletionResult::AlreadyExists
803     Возвращает TEXT("AlreadyExists")
805   Ветка ERequestToJoinPartyCompletionResult::RateLimited
807     Возвращает TEXT("RateLimited")
809   Ветка ERequestToJoinPartyCompletionResult::UnknownInternalFailure
811     Возвращает TEXT("UnknownInternalFailure")
813   Ветка ERequestToJoinPartyCompletionResult::Succeeded
815     Возвращает TEXT("Succeeded")
818 Возвращает TEXT("Unknown")
```

<a id="sym-549412"></a>

## JoinRequestActionFromString

Plugins/Online/OnlineSubsystem/Source/Private/OnlinePartyInterface.cpp, строка 821 · function

```
EJoinRequestAction JoinRequestActionFromString(const TCHAR * Value)
```

AST · строки 821–832

```
823 Если (FCString::Stricmp(Value, TEXT("AutoApprove")) == 0)
825   Возвращает EJoinRequestAction::AutoApprove
827 Иначе
827   Если (FCString::Stricmp(Value, TEXT("AutoReject")) == 0)
829     Возвращает EJoinRequestAction::AutoReject
831 Возвращает EJoinRequestAction::Manual
```

<a id="sym-549413"></a>

## ToDebugString

Plugins/Online/OnlineSubsystem/Source/Private/OnlinePartyInterface.cpp, строка 834 · function

```
FString ToDebugString(const FPartyConfiguration & PartyConfiguration)
```

AST · строки 834–849

```
836 Возвращает FString::Printf(TEXT("JoinRequestAction(%s) RemoveOnDisconnect(%d) Publish(%s) Chat(%d) Invite(%s) Accepting(%d) Not Accepting Reason(%d) MaxMembers: %d Nickname: %s Description: %s Password: %s"), ToString(PartyConfiguration.JoinRequestAction), PartyConfiguration.bShouldRemoveOnDisconnection, ToString(PartyConfiguration.PresencePermissions), PartyConfiguration.bChatEnabled, ToString(PartyConfiguration.InvitePermissions), PartyConfiguration.bIsAcceptingMembers, PartyConfiguration.NotAcceptingMembersReason, PartyConfiguration.MaxMembers, *PartyConfiguration.Nickname, *PartyConfiguration.Description, PartyConfiguration.Password.IsEmpty() ? TEXT("not set") : *PartyConfiguration.Password )
```

<a id="sym-549414"></a>

## ToDebugString

Plugins/Online/OnlineSubsystem/Source/Private/OnlinePartyInterface.cpp, строка 851 · function

```
FString ToDebugString(const IOnlinePartyJoinInfo & JoinInfo)
```

Возвращает результат JoinInfo.ToDebugString без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 851–854

```
853 Возвращает JoinInfo.ToDebugString()
```

<a id="sym-549415"></a>

## ToDebugString

Plugins/Online/OnlineSubsystem/Source/Private/OnlinePartyInterface.cpp, строка 859 · function

```
FString ToDebugString(const FOnlineKeyValuePairs<FString,FVariantData> & KeyValAttrs)
```

AST · строки 859–873

```
861 Объявляет — FString Result;
862 Объявляет — bool bPrintedAny = false;
863 Перебор — for (const TPair<FString, FVariantData>& Iterator : KeyValAttrs)
865   Если (bPrintedAny)
867     Обновляет Result операцией += с TEXT(",")
869   Обновляет Result операцией += с FString::Printf(TEXT("[%s=%s]"), *Iterator.Key, *Iterator.Value.ToString())
870   Записывает в bPrintedAny значение true
872 Возвращает Result
```

<a id="sym-549416"></a>

## ToDebugString

Plugins/Online/OnlineSubsystem/Source/Private/OnlinePartyInterface.cpp, строка 878 · function

```
FString ToDebugString(const FOnlinePartyData & PartyData)
```

AST · строки 878–892

```
880 Объявляет — FString Result;
882 Объявляет — int32 TotalBytesPerSec = PartyData.TotalPackets ? (PartyData.TotalBytes / PartyData.TotalPackets) : 0;
883 Объявляет — int32 TotalEffectiveBytesPerSec = PartyData.TotalPackets ? (PartyData.TotalEffectiveBytes / PartyData.TotalPackets) : 0;
885 Обновляет Result операцией += с FString::Printf(TEXT("%dB [%d B/pkt], %dB [%d B/pkt], Rev: %d,"), PartyData.TotalBytes, TotalBytesPerSec, PartyData.TotalEffectiveBytes, TotalEffectiveBytesPerSec, PartyData.RevisionCount)
890 Обновляет Result операцией += с ToDebugString(PartyData.GetKeyValAttrs())
891 Возвращает Result
```

<a id="sym-549417"></a>

## IOnlinePartyJoinInfo::ToDebugString

Plugins/Online/OnlineSubsystem/Source/Private/OnlinePartyInterface.cpp, строка 894 · function

```
FString IOnlinePartyJoinInfo::ToDebugString() const
```

AST · строки 894–903

```
896 Возвращает FString::Printf(TEXT("SourceUserId(%s) SourceDisplayName(%s) PartyId(%s) HasKey(%d) HasPassword(%d) IsAcceptingMembers(%d) NotAcceptingReason(%d)"), *(GetSourceUserId()->ToDebugString()), *(GetSourceDisplayName()), *(GetPartyId()->ToDebugString()), HasKey() ? 1 : 0, HasPassword() ? 1 : 0, IsAcceptingMembers() ? 1 : 0, GetNotAcceptingReason())
```

<a id="sym-549418"></a>

## EOnlinePresenceState::ToString

Plugins/Online/OnlineSubsystem/Source/Private/OnlinePresenceInterface.cpp, строка 7 · function

```
const TCHAR * EOnlinePresenceState::ToString(EOnlinePresenceState::Type EnumVal)
```

AST · строки 7–25

```
9 Выбор ветви — switch (EnumVal)
11   Ветка Online
12     Возвращает TEXT("Online")
13   Ветка Offline
14     Возвращает TEXT("Offline")
15   Ветка Away
16     Возвращает TEXT("Away")
17   Ветка ExtendedAway
18     Возвращает TEXT("ExtendedAway")
19   Ветка DoNotDisturb
20     Возвращает TEXT("DoNotDisturb")
21   Ветка Chat
22     Возвращает TEXT("Chat")
24 Возвращает TEXT("")
```

<a id="sym-549419"></a>

## EOnlinePresenceState::FromString

Plugins/Online/OnlineSubsystem/Source/Private/OnlinePresenceInterface.cpp, строка 27 · function

```
EOnlinePresenceState::Type EOnlinePresenceState::FromString(const TCHAR * StringVal)
```

AST · строки 27–55

```
29 Если (FCString::Stricmp(StringVal, TEXT("Online")) == 0)
31   Возвращает EOnlinePresenceState::Online
33 Иначе
33   Если (FCString::Stricmp(StringVal, TEXT("Offline")) == 0)
35     Возвращает EOnlinePresenceState::Offline
37   Иначе
37     Если (FCString::Stricmp(StringVal, TEXT("Away")) == 0)
39       Возвращает EOnlinePresenceState::Away
41     Иначе
41       Если (FCString::Stricmp(StringVal, TEXT("ExtendedAway")) == 0)
43         Возвращает EOnlinePresenceState::ExtendedAway
45       Иначе
45         Если (FCString::Stricmp(StringVal, TEXT("DoNotDisturb")) == 0)
47           Возвращает EOnlinePresenceState::DoNotDisturb
49         Иначе
49           Если (FCString::Stricmp(StringVal, TEXT("Chat")) == 0)
51             Возвращает EOnlinePresenceState::Chat
54 Возвращает EOnlinePresenceState::Offline
```

<a id="sym-549420"></a>

## EOnlinePresenceState::ToLocText

Plugins/Online/OnlineSubsystem/Source/Private/OnlinePresenceInterface.cpp, строка 69 · function

```
PRAGMA_ENABLE_DEPRECATION_WARNINGS const FText EOnlinePresenceState::ToLocText(EOnlinePresenceState::Type EnumVal)
```

AST с фрагментами · строки 69–89

```
71 Вложенное определение — PRAGMA_DISABLE_DEPRECATION_WARNINGS
87 Объявляет — PRAGMA_ENABLE_DEPRECATION_WARNINGS return FText::GetEmpty();
```

<a id="sym-549421"></a>

## IOnlinePresence::SetPresence

Plugins/Online/OnlineSubsystem/Source/Private/OnlinePresenceInterface.cpp, строка 93 · function

```
void IOnlinePresence::SetPresence(const FUniqueNetId & User,FOnlinePresenceSetPresenceParameters && Parameters,const FOnPresenceTaskCompleteDelegate & Delegate)
```

AST · строки 93–132

```
95 Объявляет — TSharedPtr<FOnlineUserPresence> ExistingPresence;
96 Объявляет — const bool bNeedsExistingPresence = !Parameters.StatusStr.IsSet() || !Parameters.State.IsSet() || !Parameters.Properties.IsSet();
97 Если (bNeedsExistingPresence)
99   Вызывает GetCachedPresence(User, ExistingPresence)
102 Объявляет — FOnlineUserPresenceStatus LegacyParameters;
104 Если (Parameters.StatusStr.IsSet())
106   Записывает в LegacyParameters.StatusStr значение MoveTemp(Parameters.StatusStr.GetValue())
108 Иначе
108   Если (ExistingPresence)
110     Записывает в LegacyParameters.StatusStr значение ExistingPresence->Status.StatusStr
113 Если (Parameters.State.IsSet())
115   Записывает в LegacyParameters.State значение Parameters.State.GetValue()
117 Иначе
117   Если (ExistingPresence)
119     Записывает в LegacyParameters.State значение ExistingPresence->Status.State
122 Если (Parameters.Properties.IsSet())
124   Записывает в LegacyParameters.Properties значение MoveTemp(Parameters.Properties.GetValue())
126 Иначе
126   Если (ExistingPresence)
128     Записывает в LegacyParameters.Properties значение ExistingPresence->Status.Properties
131 Вызывает SetPresence(User, LegacyParameters, Delegate)
```

<a id="sym-549422"></a>

## ToLogString

Plugins/Online/OnlineSubsystem/Source/Private/OnlineSessionInterface.cpp, строка 8 · function

```
const TCHAR * ToLogString(EOnSessionParticipantLeftReason LeaveReason)
```

AST · строки 8–20

```
10 Выбор ветви — switch (LeaveReason)
12   Ветка EOnSessionParticipantLeftReason::Left
12     Возвращает TEXT("Left")
13   Ветка EOnSessionParticipantLeftReason::Disconnected
13     Возвращает TEXT("Disconnected")
14   Ветка EOnSessionParticipantLeftReason::Kicked
14     Возвращает TEXT("Kicked")
15   Ветка EOnSessionParticipantLeftReason::Closed
15     Возвращает TEXT("Closed")
18 Вызывает checkNoEntry()
19 Возвращает TEXT("Invalid")
```

<a id="sym-549423"></a>

## OnOnlineSessionStartMatchmakingBroadcast

Plugins/Online/OnlineSubsystem/Source/Private/OnlineSessionInterface.cpp, строка 23 · function

```
void OnOnlineSessionStartMatchmakingBroadcast(FName DelegateSessionName,bool bWasSuccessful,IOnlineSession * OnlineSession,FName RequestedSessionName,FDelegateHandle * DelegateHandle,const FOnStartMatchmakingComplete CompletionDelegate)
```

AST · строки 23–33

```
25 Если (DelegateSessionName == RequestedSessionName)
27   Вызывает OnlineSession->ClearOnMatchmakingCompleteDelegate_Handle(*DelegateHandle)
28   Операция — delete DelegateHandle
30   Объявляет — FOnlineError OnlineError(bWasSuccessful);
31   Вызывает CompletionDelegate.ExecuteIfBound(RequestedSessionName, OnlineError, FSessionMatchmakingResults())
```

<a id="sym-549424"></a>

## IOnlineSession::StartMatchmaking

Plugins/Online/OnlineSubsystem/Source/Private/OnlineSessionInterface.cpp, строка 35 · function

```
bool IOnlineSession::StartMatchmaking(const TArray<FSessionMatchmakingUser> & LocalPlayers,FName SessionName,const FOnlineSessionSettings & NewSessionSettings,TSharedRef<FOnlineSessionSearch> & SearchSettings,const FOnStartMatchmakingComplete & CompletionDelegate)
```

AST · строки 35–51

```
38 Объявляет — TArray<FUniqueNetIdRef> LocalPlayerIds;
39 Вызывает LocalPlayerIds.Reserve(LocalPlayers.Num())
40 Перебор — for (const FSessionMatchmakingUser& LocalPlayer : LocalPlayers)
42   Вызывает LocalPlayerIds.Emplace(LocalPlayer.UserId)
44 Объявляет — bool bStartMatchmakingSuccess = StartMatchmaking(LocalPlayerIds, SessionName, NewSessionSettings, SearchSettings);
45 Если (bStartMatchmakingSuccess)
47   Объявляет — FDelegateHandle* DelegateHandle = new FDelegateHandle;
48   Записывает в *DelegateHandle значение AddOnMatchmakingCompleteDelegate_Handle(FOnMatchmakingCompleteDelegate::CreateStatic(OnOnlineSessionStartMatchmakingBroadcast, this, SessionName, DelegateHandle, CompletionDelegate))
50 Возвращает bStartMatchmakingSuccess
```

<a id="sym-549425"></a>

## IOnlineSession::GetVoiceChatRoomName

Plugins/Online/OnlineSubsystem/Source/Private/OnlineSessionInterface.cpp, строка 53 · function

```
FString IOnlineSession::GetVoiceChatRoomName(int32 LocalUserNum,const FName & SessionName)
```

AST · строки 53–58

```
55 Вызывает UE_LOG_ONLINE_SESSION(Warning, TEXT("[IOnlineSession::GetVoiceChatRoomName] This functionality is not implemented on this OSS."))
57 Возвращает FString()
```

<a id="sym-549426"></a>

## IOnlineSession::RemovePlayerFromSession

Plugins/Online/OnlineSubsystem/Source/Private/OnlineSessionInterface.cpp, строка 60 · function

```
void IOnlineSession::RemovePlayerFromSession(int32 LocalUserNum,FName SessionName,const FUniqueNetId & TargetPlayerId)
```

AST · строки 60–63

```
62 Вызывает UE_LOG_ONLINE_SESSION(Warning, TEXT("[IOnlineSession::RemovePlayerFromSession] This functionality is not implemented by default."))
```

<a id="sym-549427"></a>

## DumpNamedSession

Plugins/Online/OnlineSubsystem/Source/Private/OnlineSessionSettings.cpp, строка 8 · function

```
void DumpNamedSession(const FNamedOnlineSession * NamedSession)
```

AST · строки 8–32

```
10 Если (NamedSession != NULL)
12   Вызывает LOG_SCOPE_VERBOSITY_OVERRIDE(LogOnlineSession, ELogVerbosity::VeryVerbose)
13   Вызывает UE_LOG_ONLINE_SESSION(Verbose, TEXT("dumping NamedSession: "))
14   Вызывает UE_LOG_ONLINE_SESSION(Verbose, TEXT("	SessionName: %s"), *NamedSession->SessionName.ToString())
15   Вызывает UE_LOG_ONLINE_SESSION(Verbose, TEXT("	HostingPlayerNum: %d"), NamedSession->HostingPlayerNum)
16   Вызывает UE_LOG_ONLINE_SESSION(Verbose, TEXT("	SessionState: %s"), EOnlineSessionState::ToString(NamedSession->SessionState))
17   Вызывает UE_LOG_ONLINE_SESSION(Verbose, TEXT("	RegisteredPlayers: "))
18   Если (NamedSession->RegisteredPlayers.Num())
20     Цикл — for (int32 UserIdx=0; UserIdx < NamedSession->RegisteredPlayers.Num(); UserIdx++)
22       Вызывает UE_LOG_ONLINE_SESSION(Verbose, TEXT("	    %d: %s"), UserIdx, *NamedSession->RegisteredPlayers[UserIdx]->ToDebugString())
25   Иначе
27     Вызывает UE_LOG_ONLINE_SESSION(Verbose, TEXT("	    0 registered players"))
30   Вызывает DumpSession(NamedSession)
```

<a id="sym-549428"></a>

## DumpSession

Plugins/Online/OnlineSubsystem/Source/Private/OnlineSessionSettings.cpp, строка 34 · function

```
void DumpSession(const FOnlineSession * Session)
```

AST · строки 34–46

```
36 Если (Session != NULL)
38   Вызывает UE_LOG_ONLINE_SESSION(Verbose, TEXT("dumping Session: "))
39   Вызывает UE_LOG_ONLINE_SESSION(Verbose, TEXT("	OwningPlayerName: %s"), *Session->OwningUserName)
40   Вызывает UE_LOG_ONLINE_SESSION(Verbose, TEXT("	OwningPlayerId: %s"), Session->OwningUserId.IsValid() ? *Session->OwningUserId->ToDebugString() : TEXT("") )
41   Вызывает UE_LOG_ONLINE_SESSION(Verbose, TEXT("	NumOpenPrivateConnections: %d"), Session->NumOpenPrivateConnections)
42   Вызывает UE_LOG_ONLINE_SESSION(Verbose, TEXT("	NumOpenPublicConnections: %d"), Session->NumOpenPublicConnections)
43   Вызывает UE_LOG_ONLINE_SESSION(Verbose, TEXT("	SessionInfo: %s"), Session->SessionInfo.IsValid() ? *Session->SessionInfo->ToDebugString() : TEXT("NULL"))
44   Вызывает DumpSessionSettings(&Session->SessionSettings)
```

<a id="sym-549429"></a>

## DumpSessionSettings

Plugins/Online/OnlineSubsystem/Source/Private/OnlineSessionSettings.cpp, строка 48 · function

```
void DumpSessionSettings(const FOnlineSessionSettings * SessionSettings)
```

AST · строки 48–74

```
50 Если (SessionSettings != NULL)
52   Вызывает UE_LOG_ONLINE_SESSION(Verbose, TEXT("dumping SessionSettings: "))
53   Вызывает UE_LOG_ONLINE_SESSION(Verbose, TEXT("\tNumPublicConnections: %d"), SessionSettings->NumPublicConnections)
54   Вызывает UE_LOG_ONLINE_SESSION(Verbose, TEXT("\tNumPrivateConnections: %d"), SessionSettings->NumPrivateConnections)
55   Вызывает UE_LOG_ONLINE_SESSION(Verbose, TEXT("\tbIsLanMatch: %s"), SessionSettings->bIsLANMatch ? TEXT("true") : TEXT("false"))
56   Вызывает UE_LOG_ONLINE_SESSION(Verbose, TEXT("\tbIsDedicated: %s"), SessionSettings->bIsDedicated ? TEXT("true") : TEXT("false"))
57   Вызывает UE_LOG_ONLINE_SESSION(Verbose, TEXT("\tbUsesStats: %s"), SessionSettings->bUsesStats ? TEXT("true") : TEXT("false"))
58   Вызывает UE_LOG_ONLINE_SESSION(Verbose, TEXT("\tbShouldAdvertise: %s"), SessionSettings->bShouldAdvertise ? TEXT("true") : TEXT("false"))
59   Вызывает UE_LOG_ONLINE_SESSION(Verbose, TEXT("\tbAllowJoinInProgress: %s"), SessionSettings->bAllowJoinInProgress ? TEXT("true") : TEXT("false"))
60   Вызывает UE_LOG_ONLINE_SESSION(Verbose, TEXT("\tbAllowInvites: %s"), SessionSettings->bAllowInvites ? TEXT("true") : TEXT("false"))
61   Вызывает UE_LOG_ONLINE_SESSION(Verbose, TEXT("\tbUsesPresence: %s"), SessionSettings->bUsesPresence ? TEXT("true") : TEXT("false"))
62   Вызывает UE_LOG_ONLINE_SESSION(Verbose, TEXT("\tbUseLobbiesIfAvailable: %s"), SessionSettings->bUseLobbiesIfAvailable ? TEXT("true") : TEXT("false"))
63   Вызывает UE_LOG_ONLINE_SESSION(Verbose, TEXT("\tbAllowJoinViaPresence: %s"), SessionSettings->bAllowJoinViaPresence ? TEXT("true") : TEXT("false"))
64   Вызывает UE_LOG_ONLINE_SESSION(Verbose, TEXT("\tbAllowJoinViaPresenceFriendsOnly: %s"), SessionSettings->bAllowJoinViaPresenceFriendsOnly ? TEXT("true") : TEXT("false"))
65   Вызывает UE_LOG_ONLINE_SESSION(Verbose, TEXT("\tBuildUniqueId: 0x%08x"), SessionSettings->BuildUniqueId)
66   Вызывает UE_LOG_ONLINE_SESSION(Verbose, TEXT("\tSettings:"))
67   Цикл — for (FSessionSettings::TConstIterator It(SessionSettings->Settings); It; ++It)
69     Объявляет — FName Key = It.Key();
70     Объявляет — const FOnlineSessionSetting& Setting = It.Value();
71     Вызывает UE_LOG_ONLINE_SESSION(Verbose, TEXT("\t\t%s=%s"), *Key.ToString(), *Setting.ToString())
```

<a id="sym-549430"></a>

## FOnlineSessionSettings::Set

Plugins/Online/OnlineSubsystem/Source/Private/OnlineSessionSettings.cpp, строка 77 · function

```
void FOnlineSessionSettings::Set(FName Key,const ValueType & Value,EOnlineDataAdvertisementType::Type InType,int32 InID)
```

AST · строки 77–90

```
79 Объявляет — FOnlineSessionSetting* Setting = Settings.Find(Key);
80 Если (Setting)
82   Вызывает Setting->Data.SetValue(Value)
83   Записывает в Setting->AdvertisementType значение InType
84   Записывает в Setting->ID значение InID
86 Иначе
88   Вызывает Settings.Add(Key, FOnlineSessionSetting(Value, InType, InID))
```

<a id="sym-549431"></a>

## FOnlineSessionSettings::Set

Plugins/Online/OnlineSubsystem/Source/Private/OnlineSessionSettings.cpp, строка 104 · function

```
void FOnlineSessionSettings::Set(FName Key,const ValueType & Value,EOnlineDataAdvertisementType::Type InType)
```

AST · строки 104–116

```
106 Объявляет — FOnlineSessionSetting* Setting = Settings.Find(Key);
107 Если (Setting)
109   Вызывает Setting->Data.SetValue(Value)
110   Записывает в Setting->AdvertisementType значение InType
112 Иначе
114   Вызывает Settings.Add(Key, FOnlineSessionSetting(Value, InType))
```

<a id="sym-549432"></a>

## FOnlineSessionSettings::Set

Plugins/Online/OnlineSubsystem/Source/Private/OnlineSessionSettings.cpp, строка 129 · function

```
void FOnlineSessionSettings::Set(FName Key,const FOnlineSessionSetting & SrcSetting)
```

AST · строки 129–141

```
131 Объявляет — FOnlineSessionSetting* Setting = Settings.Find(Key);
132 Если (Setting)
134   Записывает в Setting->Data значение SrcSetting.Data
135   Записывает в Setting->AdvertisementType значение SrcSetting.AdvertisementType
137 Иначе
139   Вызывает Settings.Add(Key, SrcSetting)
```

<a id="sym-549433"></a>

## FOnlineSessionSettings::Get

Plugins/Online/OnlineSubsystem/Source/Private/OnlineSessionSettings.cpp, строка 144 · function

```
bool FOnlineSessionSettings::Get(FName Key,ValueType & Value) const
```

AST · строки 144–154

```
146 Объявляет — const FOnlineSessionSetting* Setting = Settings.Find(Key);
147 Если (Setting)
149   Вызывает Setting->Data.GetValue(Value)
150   Возвращает true
153 Возвращает false
```

<a id="sym-549434"></a>

## FOnlineSessionSettings::Remove

Plugins/Online/OnlineSubsystem/Source/Private/OnlineSessionSettings.cpp, строка 165 · function

```
bool FOnlineSessionSettings::Remove(FName Key)
```

AST · строки 165–168

```
167 Возвращает Settings.Remove(Key) > 0
```

<a id="sym-549435"></a>

## FOnlineSessionSettings::GetAdvertisementType

Plugins/Online/OnlineSubsystem/Source/Private/OnlineSessionSettings.cpp, строка 170 · function

```
EOnlineDataAdvertisementType::Type FOnlineSessionSettings::GetAdvertisementType(FName Key) const
```

AST · строки 170–180

```
172 Объявляет — const FOnlineSessionSetting* Setting = Settings.Find(Key);
173 Если (Setting)
175   Возвращает Setting->AdvertisementType
178 Вызывает UE_LOG_ONLINE_SESSION(Warning, TEXT("Unable to find key for advertisement type request: %s"), *Key.ToString())
179 Возвращает EOnlineDataAdvertisementType::DontAdvertise
```

<a id="sym-549436"></a>

## FOnlineSessionSettings::GetID

Plugins/Online/OnlineSubsystem/Source/Private/OnlineSessionSettings.cpp, строка 182 · function

```
int32 FOnlineSessionSettings::GetID(FName Key) const
```

AST · строки 182–192

```
184 Объявляет — const FOnlineSessionSetting* Setting = Settings.Find(Key);
185 Если (Setting)
187   Возвращает Setting->ID
190 Вызывает UE_LOG_ONLINE_SESSION(Warning, TEXT("Unable to find key for ID request: %s"), *Key.ToString())
191 Возвращает INVALID_SESSION_SETTING_ID
```

<a id="sym-549437"></a>

## FOnlineSearchSettings::Set

Plugins/Online/OnlineSubsystem/Source/Private/OnlineSessionSettings.cpp, строка 195 · function

```
void FOnlineSearchSettings::Set(FName Key,const ValueType & Value,EOnlineComparisonOp::Type InType,int32 InID)
```

AST · строки 195–208

```
197 Объявляет — FOnlineSessionSearchParam* SearchParam = SearchParams.Find(Key);
198 Если (SearchParam)
200   Вызывает SearchParam->Data.SetValue(Value)
201   Записывает в SearchParam->ComparisonOp значение InType
202   Записывает в SearchParam->ID значение InID
204 Иначе
206   Вызывает SearchParams.Add(Key, FOnlineSessionSearchParam(Value, InType, InID))
```

<a id="sym-549438"></a>

## FOnlineSearchSettings::Set

Plugins/Online/OnlineSubsystem/Source/Private/OnlineSessionSettings.cpp, строка 213 · prototype

```
void FOnlineSearchSettings::Set(FName Key,const int32 & Value,EOnlineComparisonOp::Type InType,int32 InID)
```

Комментарий исходника

```
Explicit instantiation of supported types to Set template above
```

<a id="sym-549439"></a>

## FOnlineSearchSettings::Set

Plugins/Online/OnlineSubsystem/Source/Private/OnlineSessionSettings.cpp, строка 214 · prototype

```
void FOnlineSearchSettings::Set(FName Key,const float & Value,EOnlineComparisonOp::Type InType,int32 InID)
```

Реализация для этой записи пока не установлена.

<a id="sym-549440"></a>

## FOnlineSearchSettings::Set

Plugins/Online/OnlineSubsystem/Source/Private/OnlineSessionSettings.cpp, строка 215 · prototype

```
void FOnlineSearchSettings::Set(FName Key,const uint64 & Value,EOnlineComparisonOp::Type InType,int32 InID)
```

Реализация для этой записи пока не установлена.

<a id="sym-549441"></a>

## FOnlineSearchSettings::Set

Plugins/Online/OnlineSubsystem/Source/Private/OnlineSessionSettings.cpp, строка 216 · prototype

```
void FOnlineSearchSettings::Set(FName Key,const double & Value,EOnlineComparisonOp::Type InType,int32 InID)
```

Реализация для этой записи пока не установлена.

<a id="sym-549442"></a>

## FOnlineSearchSettings::Set

Plugins/Online/OnlineSubsystem/Source/Private/OnlineSessionSettings.cpp, строка 217 · prototype

```
void FOnlineSearchSettings::Set(FName Key,const FString & Value,EOnlineComparisonOp::Type InType,int32 InID)
```

Реализация для этой записи пока не установлена.

<a id="sym-549443"></a>

## FOnlineSearchSettings::Set

Plugins/Online/OnlineSubsystem/Source/Private/OnlineSessionSettings.cpp, строка 218 · prototype

```
void FOnlineSearchSettings::Set(FName Key,const TArray<uint8> & Value,EOnlineComparisonOp::Type InType,int32 InID)
```

Реализация для этой записи пока не установлена.

<a id="sym-549444"></a>

## FOnlineSearchSettings::Set

Plugins/Online/OnlineSubsystem/Source/Private/OnlineSessionSettings.cpp, строка 219 · prototype

```
void FOnlineSearchSettings::Set(FName Key,const bool & Value,EOnlineComparisonOp::Type InType,int32 InID)
```

Реализация для этой записи пока не установлена.

<a id="sym-549445"></a>

## FOnlineSearchSettings::Set

Plugins/Online/OnlineSubsystem/Source/Private/OnlineSessionSettings.cpp, строка 224 · function

```
void FOnlineSearchSettings::Set(FName Key,const ValueType & Value,EOnlineComparisonOp::Type InType)
```

AST · строки 224–236

```
226 Объявляет — FOnlineSessionSearchParam* SearchParam = SearchParams.Find(Key);
227 Если (SearchParam)
229   Вызывает SearchParam->Data.SetValue(Value)
230   Записывает в SearchParam->ComparisonOp значение InType
232 Иначе
234   Вызывает SearchParams.Add(Key, FOnlineSessionSearchParam(Value, InType))
```

<a id="sym-549446"></a>

## FOnlineSearchSettings::Set

Plugins/Online/OnlineSubsystem/Source/Private/OnlineSessionSettings.cpp, строка 241 · prototype

```
void FOnlineSearchSettings::Set(FName Key,const int32 & Value,EOnlineComparisonOp::Type InType)
```

Комментарий исходника

```
Explicit instantiation of supported types to Set template above
```

<a id="sym-549447"></a>

## FOnlineSearchSettings::Set

Plugins/Online/OnlineSubsystem/Source/Private/OnlineSessionSettings.cpp, строка 242 · prototype

```
void FOnlineSearchSettings::Set(FName Key,const float & Value,EOnlineComparisonOp::Type InType)
```

Реализация для этой записи пока не установлена.

<a id="sym-549448"></a>

## FOnlineSearchSettings::Set

Plugins/Online/OnlineSubsystem/Source/Private/OnlineSessionSettings.cpp, строка 243 · prototype

```
void FOnlineSearchSettings::Set(FName Key,const uint64 & Value,EOnlineComparisonOp::Type InType)
```

Реализация для этой записи пока не установлена.

<a id="sym-549449"></a>

## FOnlineSearchSettings::Set

Plugins/Online/OnlineSubsystem/Source/Private/OnlineSessionSettings.cpp, строка 244 · prototype

```
void FOnlineSearchSettings::Set(FName Key,const double & Value,EOnlineComparisonOp::Type InType)
```

Реализация для этой записи пока не установлена.

<a id="sym-549450"></a>

## FOnlineSearchSettings::Set

Plugins/Online/OnlineSubsystem/Source/Private/OnlineSessionSettings.cpp, строка 245 · prototype

```
void FOnlineSearchSettings::Set(FName Key,const FString & Value,EOnlineComparisonOp::Type InType)
```

Реализация для этой записи пока не установлена.

<a id="sym-549451"></a>

## FOnlineSearchSettings::Set

Plugins/Online/OnlineSubsystem/Source/Private/OnlineSessionSettings.cpp, строка 246 · prototype

```
void FOnlineSearchSettings::Set(FName Key,const TArray<uint8> & Value,EOnlineComparisonOp::Type InType)
```

Реализация для этой записи пока не установлена.

<a id="sym-549452"></a>

## FOnlineSearchSettings::Set

Plugins/Online/OnlineSubsystem/Source/Private/OnlineSessionSettings.cpp, строка 247 · prototype

```
void FOnlineSearchSettings::Set(FName Key,const bool & Value,EOnlineComparisonOp::Type InType)
```

Реализация для этой записи пока не установлена.

<a id="sym-549453"></a>

## FOnlineSearchSettings::Get

Plugins/Online/OnlineSubsystem/Source/Private/OnlineSessionSettings.cpp, строка 252 · function

```
bool FOnlineSearchSettings::Get(FName Key,ValueType & Value) const
```

AST · строки 252–262

```
254 Объявляет — const FOnlineSessionSearchParam* SearchParam = SearchParams.Find(Key);
255 Если (SearchParam)
257   Вызывает SearchParam->Data.GetValue(Value)
258   Возвращает true
261 Возвращает false
```

<a id="sym-549454"></a>

## FOnlineSearchSettings::Get

Plugins/Online/OnlineSubsystem/Source/Private/OnlineSessionSettings.cpp, строка 267 · prototype

```
bool FOnlineSearchSettings::Get(FName Key,int32 & Value) const
```

Комментарий исходника

```
Explicit instantiation of supported types to Get template above
```

<a id="sym-549455"></a>

## FOnlineSearchSettings::Get

Plugins/Online/OnlineSubsystem/Source/Private/OnlineSessionSettings.cpp, строка 268 · prototype

```
bool FOnlineSearchSettings::Get(FName Key,float & Value) const
```

Реализация для этой записи пока не установлена.

<a id="sym-549456"></a>

## FOnlineSearchSettings::Get

Plugins/Online/OnlineSubsystem/Source/Private/OnlineSessionSettings.cpp, строка 269 · prototype

```
bool FOnlineSearchSettings::Get(FName Key,uint64 & Value) const
```

Реализация для этой записи пока не установлена.

<a id="sym-549457"></a>

## FOnlineSearchSettings::Get

Plugins/Online/OnlineSubsystem/Source/Private/OnlineSessionSettings.cpp, строка 270 · prototype

```
bool FOnlineSearchSettings::Get(FName Key,double & Value) const
```

Реализация для этой записи пока не установлена.

<a id="sym-549458"></a>

## FOnlineSearchSettings::Get

Plugins/Online/OnlineSubsystem/Source/Private/OnlineSessionSettings.cpp, строка 271 · prototype

```
bool FOnlineSearchSettings::Get(FName Key,FString & Value) const
```

Реализация для этой записи пока не установлена.

<a id="sym-549459"></a>

## FOnlineSearchSettings::Get

Plugins/Online/OnlineSubsystem/Source/Private/OnlineSessionSettings.cpp, строка 272 · prototype

```
bool FOnlineSearchSettings::Get(FName Key,TArray<uint8> & Value) const
```

Реализация для этой записи пока не установлена.

<a id="sym-549460"></a>

## FOnlineSearchSettings::Get

Plugins/Online/OnlineSubsystem/Source/Private/OnlineSessionSettings.cpp, строка 273 · prototype

```
bool FOnlineSearchSettings::Get(FName Key,bool & Value) const
```

Реализация для этой записи пока не установлена.

<a id="sym-549461"></a>

## FOnlineSearchSettings::GetComparisonOp

Plugins/Online/OnlineSubsystem/Source/Private/OnlineSessionSettings.cpp, строка 277 · function

```
EOnlineComparisonOp::Type FOnlineSearchSettings::GetComparisonOp(FName Key) const
```

AST · строки 277–287

```
279 Объявляет — const FOnlineSessionSearchParam* SearchParam = SearchParams.Find(Key);
280 Если (SearchParam)
282   Возвращает SearchParam->ComparisonOp
285 Вызывает UE_LOG_ONLINE_SESSION(Warning, TEXT("Unable to find key for comparison op request: %s"), *Key.ToString())
286 Возвращает EOnlineComparisonOp::Equals
```

<a id="sym-549462"></a>

## FOnlineStats::FindStatByName

Plugins/Online/OnlineSubsystem/Source/Private/OnlineStats.cpp, строка 10 · function

```
FVariantData * FOnlineStats::FindStatByName(const FString & StatName)
```

Возвращает результат Properties.Find с аргументами StatName. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 10–13

```
12 Возвращает Properties.Find(StatName)
```

<a id="sym-549463"></a>

## FOnlineStats::SetFloatStat

Plugins/Online/OnlineSubsystem/Source/Private/OnlineStats.cpp, строка 22 · function

```
void FOnlineStats::SetFloatStat(const FString & StatName,float Value)
```

AST · строки 22–38

```
24 Объявляет — FVariantData* Stat = FindStatByName(StatName);
25 Если (Stat != NULL)
27   Если (Stat->GetType() == EOnlineKeyValuePairDataType::Float)
30     Вызывает Stat->SetValue(Value)
33 Иначе
35   Объявляет — FVariantData NewValue(Value);
36   Вызывает Properties.Add(StatName, NewValue)
```

<a id="sym-549464"></a>

## FOnlineStats::SetIntStat

Plugins/Online/OnlineSubsystem/Source/Private/OnlineStats.cpp, строка 47 · function

```
void FOnlineStats::SetIntStat(const FString & StatName,int32 Value)
```

AST · строки 47–60

```
49 Объявляет — FVariantData* Stat = FindStatByName(StatName);
50 Если (Stat != NULL && Stat->GetType() == EOnlineKeyValuePairDataType::Int32)
53   Вызывает Stat->SetValue(Value)
55 Иначе
57   Объявляет — FVariantData NewValue(Value);
58   Вызывает Properties.Add(StatName, NewValue)
```

<a id="sym-549465"></a>

## FOnlineStats::IncrementFloatStat

Plugins/Online/OnlineSubsystem/Source/Private/OnlineStats.cpp, строка 69 · function

```
void FOnlineStats::IncrementFloatStat(const FString & StatName,float IncBy)
```

AST · строки 69–82

```
71 Объявляет — FVariantData* Stat = FindStatByName(StatName);
72 Если (Stat != NULL && Stat->GetType() == EOnlineKeyValuePairDataType::Float)
75   Вызывает Stat->Increment<float, EOnlineKeyValuePairDataType::Float>(IncBy)
77 Иначе
79   Объявляет — FVariantData NewValue(IncBy);
80   Вызывает Properties.Add(StatName, NewValue)
```

<a id="sym-549466"></a>

## FOnlineStats::IncrementIntStat

Plugins/Online/OnlineSubsystem/Source/Private/OnlineStats.cpp, строка 91 · function

```
void FOnlineStats::IncrementIntStat(const FString & StatName,int32 IncBy)
```

AST · строки 91–104

```
93 Объявляет — FVariantData* Stat = FindStatByName(StatName);
94 Если (Stat != NULL && Stat->GetType() == EOnlineKeyValuePairDataType::Int32)
97   Вызывает Stat->Increment<int32, EOnlineKeyValuePairDataType::Int32>(IncBy)
99 Иначе
101   Объявляет — FVariantData NewValue(IncBy);
102   Вызывает Properties.Add(StatName, NewValue)
```

<a id="sym-549467"></a>

## FOnlineStats::DecrementFloatStat

Plugins/Online/OnlineSubsystem/Source/Private/OnlineStats.cpp, строка 113 · function

```
void FOnlineStats::DecrementFloatStat(const FString & StatName,float DecBy)
```

AST · строки 113–126

```
115 Объявляет — FVariantData* Stat = FindStatByName(StatName);
116 Если (Stat != NULL && Stat->GetType() == EOnlineKeyValuePairDataType::Float)
119   Вызывает Stat->Decrement<float, EOnlineKeyValuePairDataType::Float>(DecBy)
121 Иначе
123   Объявляет — FVariantData NewValue(-DecBy);
124   Вызывает Properties.Add(StatName, NewValue)
```

<a id="sym-549468"></a>

## FOnlineStats::DecrementIntStat

Plugins/Online/OnlineSubsystem/Source/Private/OnlineStats.cpp, строка 135 · function

```
void FOnlineStats::DecrementIntStat(const FString & StatName,int32 DecBy)
```

AST · строки 135–148

```
137 Объявляет — FVariantData* Stat = FindStatByName(StatName);
138 Если (Stat != NULL && Stat->GetType() == EOnlineKeyValuePairDataType::Int32)
141   Вызывает Stat->Decrement<int32, EOnlineKeyValuePairDataType::Int32>(DecBy)
143 Иначе
145   Объявляет — FVariantData NewValue(-DecBy);
146   Вызывает Properties.Add(StatName, NewValue)
```

<a id="sym-549469"></a>

## FOnlineStatsRow::ToLogString

Plugins/Online/OnlineSubsystem/Source/Private/OnlineStats.cpp, строка 150 · function

```
FString FOnlineStatsRow::ToLogString() const
```

AST · строки 150–160

```
152 Объявляет — FString LogString = FString::Printf(TEXT("%d : %s"), Rank, *NickName);
154 Перебор — for (const TPair<FString, FVariantData>& Column : Columns)
156   Обновляет LogString операцией += с FString::Printf(TEXT("\t\t%s : %s"), *Column.Key, *Column.Value.ToString())
159 Возвращает LogString
```

<a id="sym-549470"></a>

## FOnlineLeaderboardRead::ToLogString

Plugins/Online/OnlineSubsystem/Source/Private/OnlineStats.cpp, строка 162 · function

```
FString FOnlineLeaderboardRead::ToLogString() const
```

AST · строки 162–172

```
164 Объявляет — FString LogString = FString::Printf(TEXT("\nLeaderboardName: %s\nSortedColumn: %s\nRows:\n"), *LeaderboardName, *SortedColumn);
166 Перебор — for (const FOnlineStatsRow& Row : Rows)
168   Обновляет LogString операцией += с FString::Printf(TEXT("\t%s\n"), *Row.ToLogString())
171 Возвращает LogString
```

<a id="sym-549471"></a>

## LLM_DEFINE_TAG

Plugins/Online/OnlineSubsystem/Source/Private/OnlineSubsystem.cpp, строка 32 · prototype

```
LLM_DEFINE_TAG(OnlineSubsystem)
```

[Одноимённые определения макроса](macros.md#macro-1525)

<a id="sym-549472"></a>

## DEFINE_LOG_CATEGORY

Plugins/Online/OnlineSubsystem/Source/Private/OnlineSubsystem.cpp, строка 34 · prototype

```
DEFINE_LOG_CATEGORY(LogOnline)
```

[Одноимённые определения макроса](macros.md#macro-422)

<a id="sym-549473"></a>

## DEFINE_LOG_CATEGORY

Plugins/Online/OnlineSubsystem/Source/Private/OnlineSubsystem.cpp, строка 35 · prototype

```
DEFINE_LOG_CATEGORY(LogOnlineGame)
```

[Одноимённые определения макроса](macros.md#macro-422)

<a id="sym-549474"></a>

## DEFINE_LOG_CATEGORY

Plugins/Online/OnlineSubsystem/Source/Private/OnlineSubsystem.cpp, строка 36 · prototype

```
DEFINE_LOG_CATEGORY(LogOnlineChat)
```

[Одноимённые определения макроса](macros.md#macro-422)

<a id="sym-549475"></a>

## DEFINE_LOG_CATEGORY

Plugins/Online/OnlineSubsystem/Source/Private/OnlineSubsystem.cpp, строка 37 · prototype

```
DEFINE_LOG_CATEGORY(LogVoiceEngine)
```

[Одноимённые определения макроса](macros.md#macro-422)

<a id="sym-549476"></a>

## DEFINE_LOG_CATEGORY

Plugins/Online/OnlineSubsystem/Source/Private/OnlineSubsystem.cpp, строка 38 · prototype

```
DEFINE_LOG_CATEGORY(LogOnlineVoice)
```

[Одноимённые определения макроса](macros.md#macro-422)

<a id="sym-549477"></a>

## DEFINE_LOG_CATEGORY

Plugins/Online/OnlineSubsystem/Source/Private/OnlineSubsystem.cpp, строка 39 · prototype

```
DEFINE_LOG_CATEGORY(LogOnlineSession)
```

[Одноимённые определения макроса](macros.md#macro-422)

<a id="sym-549478"></a>

## DEFINE_LOG_CATEGORY

Plugins/Online/OnlineSubsystem/Source/Private/OnlineSubsystem.cpp, строка 40 · prototype

```
DEFINE_LOG_CATEGORY(LogOnlineUser)
```

[Одноимённые определения макроса](macros.md#macro-422)

<a id="sym-549479"></a>

## DEFINE_LOG_CATEGORY

Plugins/Online/OnlineSubsystem/Source/Private/OnlineSubsystem.cpp, строка 41 · prototype

```
DEFINE_LOG_CATEGORY(LogOnlineFriend)
```

[Одноимённые определения макроса](macros.md#macro-422)

<a id="sym-549480"></a>

## DEFINE_LOG_CATEGORY

Plugins/Online/OnlineSubsystem/Source/Private/OnlineSubsystem.cpp, строка 42 · prototype

```
DEFINE_LOG_CATEGORY(LogOnlineIdentity)
```

[Одноимённые определения макроса](macros.md#macro-422)

<a id="sym-549481"></a>

## DEFINE_LOG_CATEGORY

Plugins/Online/OnlineSubsystem/Source/Private/OnlineSubsystem.cpp, строка 43 · prototype

```
DEFINE_LOG_CATEGORY(LogOnlinePresence)
```

[Одноимённые определения макроса](macros.md#macro-422)

<a id="sym-549482"></a>

## DEFINE_LOG_CATEGORY

Plugins/Online/OnlineSubsystem/Source/Private/OnlineSubsystem.cpp, строка 44 · prototype

```
DEFINE_LOG_CATEGORY(LogOnlineExternalUI)
```

[Одноимённые определения макроса](macros.md#macro-422)

<a id="sym-549483"></a>

## DEFINE_LOG_CATEGORY

Plugins/Online/OnlineSubsystem/Source/Private/OnlineSubsystem.cpp, строка 45 · prototype

```
DEFINE_LOG_CATEGORY(LogOnlineAchievements)
```

[Одноимённые определения макроса](macros.md#macro-422)

<a id="sym-549484"></a>

## DEFINE_LOG_CATEGORY

Plugins/Online/OnlineSubsystem/Source/Private/OnlineSubsystem.cpp, строка 46 · prototype

```
DEFINE_LOG_CATEGORY(LogOnlineLeaderboard)
```

[Одноимённые определения макроса](macros.md#macro-422)

<a id="sym-549485"></a>

## DEFINE_LOG_CATEGORY

Plugins/Online/OnlineSubsystem/Source/Private/OnlineSubsystem.cpp, строка 47 · prototype

```
DEFINE_LOG_CATEGORY(LogOnlineCloud)
```

[Одноимённые определения макроса](macros.md#macro-422)

<a id="sym-549486"></a>

## DEFINE_LOG_CATEGORY

Plugins/Online/OnlineSubsystem/Source/Private/OnlineSubsystem.cpp, строка 48 · prototype

```
DEFINE_LOG_CATEGORY(LogOnlineTitleFile)
```

[Одноимённые определения макроса](macros.md#macro-422)

<a id="sym-549487"></a>

## DEFINE_LOG_CATEGORY

Plugins/Online/OnlineSubsystem/Source/Private/OnlineSubsystem.cpp, строка 49 · prototype

```
DEFINE_LOG_CATEGORY(LogOnlineEntitlement)
```

[Одноимённые определения макроса](macros.md#macro-422)

<a id="sym-549488"></a>

## DEFINE_LOG_CATEGORY

Plugins/Online/OnlineSubsystem/Source/Private/OnlineSubsystem.cpp, строка 50 · prototype

```
DEFINE_LOG_CATEGORY(LogOnlineEvents)
```

[Одноимённые определения макроса](macros.md#macro-422)

<a id="sym-549489"></a>

## DEFINE_LOG_CATEGORY

Plugins/Online/OnlineSubsystem/Source/Private/OnlineSubsystem.cpp, строка 51 · prototype

```
DEFINE_LOG_CATEGORY(LogOnlineSharing)
```

[Одноимённые определения макроса](macros.md#macro-422)

<a id="sym-549490"></a>

## DEFINE_LOG_CATEGORY

Plugins/Online/OnlineSubsystem/Source/Private/OnlineSubsystem.cpp, строка 52 · prototype

```
DEFINE_LOG_CATEGORY(LogOnlineStoreV2)
```

[Одноимённые определения макроса](macros.md#macro-422)

<a id="sym-549491"></a>

## DEFINE_LOG_CATEGORY

Plugins/Online/OnlineSubsystem/Source/Private/OnlineSubsystem.cpp, строка 53 · prototype

```
DEFINE_LOG_CATEGORY(LogOnlinePurchase)
```

[Одноимённые определения макроса](macros.md#macro-422)

<a id="sym-549492"></a>

## DEFINE_LOG_CATEGORY

Plugins/Online/OnlineSubsystem/Source/Private/OnlineSubsystem.cpp, строка 54 · prototype

```
DEFINE_LOG_CATEGORY(LogOnlineTournament)
```

[Одноимённые определения макроса](macros.md#macro-422)

<a id="sym-549493"></a>

## DEFINE_LOG_CATEGORY

Plugins/Online/OnlineSubsystem/Source/Private/OnlineSubsystem.cpp, строка 55 · prototype

```
DEFINE_LOG_CATEGORY(LogOnlineStats)
```

[Одноимённые определения макроса](macros.md#macro-422)

<a id="sym-549494"></a>

## DEFINE_STAT

Plugins/Online/OnlineSubsystem/Source/Private/OnlineSubsystem.cpp, строка 58 · prototype

```
DEFINE_STAT(STAT_Online_Async)
```

[Одноимённые определения макроса](macros.md#macro-451)

<a id="sym-549495"></a>

## DEFINE_STAT

Plugins/Online/OnlineSubsystem/Source/Private/OnlineSubsystem.cpp, строка 59 · prototype

```
DEFINE_STAT(STAT_Online_AsyncTasks)
```

[Одноимённые определения макроса](macros.md#macro-451)

<a id="sym-549496"></a>

## DEFINE_STAT

Plugins/Online/OnlineSubsystem/Source/Private/OnlineSubsystem.cpp, строка 60 · prototype

```
DEFINE_STAT(STAT_Session_Interface)
```

[Одноимённые определения макроса](macros.md#macro-451)

<a id="sym-549497"></a>

## DEFINE_STAT

Plugins/Online/OnlineSubsystem/Source/Private/OnlineSubsystem.cpp, строка 61 · prototype

```
DEFINE_STAT(STAT_Voice_Interface)
```

[Одноимённые определения макроса](macros.md#macro-451)

<a id="sym-549498"></a>

## GetFirstSignedInUser

Plugins/Online/OnlineSubsystem/Source/Private/OnlineSubsystem.cpp, строка 187 · function

```
PRAGMA_ENABLE_DEPRECATION_WARNINGS FUniqueNetIdPtr GetFirstSignedInUser(IOnlineIdentityPtr IdentityInt)
```

AST · строки 187–211

```
189 Если (IdentityInt.IsValid())
192   Цикл — for (int32 i = 0; i < MAX_LOCAL_PLAYERS; i++)
194     Объявляет — FUniqueNetIdPtr UserId = IdentityInt->GetUniquePlayerId(i);
195     Если (UserId.IsValid() && UserId->IsValid() && IdentityInt->GetLoginStatus(*UserId) == ELoginStatus::LoggedIn)
197       Возвращает UserId
201   Цикл — for (int32 i = 0; i < MAX_LOCAL_PLAYERS; i++)
203     Объявляет — FUniqueNetIdPtr UserId = IdentityInt->GetUniquePlayerId(i);
204     Если (UserId.IsValid() && UserId->IsValid())
206       Возвращает UserId
210 Возвращает nullptr
```

<a id="sym-549499"></a>

## GetBuildUniqueId

Plugins/Online/OnlineSubsystem/Source/Private/OnlineSubsystem.cpp, строка 213 · function

```
int32 GetBuildUniqueId()
```

AST · строки 213–268

```
215 Объявляет — static bool bStaticCheck = false;
216 Объявляет — static int32 BuildId = 0;
217 Объявляет — static bool bUseBuildIdOverride = false;
218 Объявляет — static int32 BuildIdOverride = 0;
221 Если (!bStaticCheck)
223   Записывает в bStaticCheck значение true
224   Объявляет — FString BuildIdOverrideCommandLineString;
225   Если (FParse::Value(FCommandLine::Get(), TEXT("BuildIdOverride="), BuildIdOverrideCommandLineString))
227     Записывает в BuildIdOverride значение FCString::Atoi(*BuildIdOverrideCommandLineString)
229   Если (BuildIdOverride != 0)
231     Записывает в bUseBuildIdOverride значение true
233   Иначе
235     Если (!GConfig->GetBool(TEXT("OnlineSubsystem"), TEXT("bUseBuildIdOverride"), bUseBuildIdOverride, GEngineIni))
237       Вызывает UE_LOG_ONLINE(Warning, TEXT("Missing bUseBuildIdOverride= in [OnlineSubsystem] of DefaultEngine.ini"))
240     Если (!GConfig->GetInt(TEXT("OnlineSubsystem"), TEXT("BuildIdOverride"), BuildIdOverride, GEngineIni))
242       Вызывает UE_LOG_ONLINE(Warning, TEXT("Missing BuildIdOverride= in [OnlineSubsystem] of DefaultEngine.ini"))
246   Если (bUseBuildIdOverride == false)
250     Записывает в BuildId значение FNetworkVersion::GetNetworkCompatibleChangelist()
252   Иначе
254     Записывает в BuildId значение BuildIdOverride
258   Объявляет — TAutoConsoleVariable<int32>& CVarBuildIdOverride = GetBuildIdOverrideCVar();
259   Вызывает CVarBuildIdOverride->Set(BuildId)
263   Объявляет — static FTrackedActivity Ta(TEXT("BuildId"), *FString::FromInt(BuildId), FTrackedActivity::ELight::None, FTrackedActivity::EType::Info);
264   Вызывает CVarBuildIdOverride->SetOnChangedCallback(FConsoleVariableDelegate::CreateLambda([](IConsoleVariable* CVar) { Ta.Update(*CVar->GetString()); }))
267 Возвращает GetBuildIdOverrideCVar()->GetInt()
```

<a id="sym-549500"></a>

## GetBuildUniqueId::__anon0b2f51dc0102

Plugins/Online/OnlineSubsystem/Source/Private/OnlineSubsystem.cpp, строка 264 · function

```
GetBuildUniqueId::__anon0b2f51dc0102(IConsoleVariable* CVar)
```

Лямбда AST · строки 264–264

```
264 Захват лямбды — []
264 Вызывает Ta.Update(*CVar->GetString())
```

<a id="sym-549501"></a>

## IOnlineSubsystem::GetLocalPlatformName

Plugins/Online/OnlineSubsystem/Source/Private/OnlineSubsystem.cpp, строка 277 · function

```
FString IOnlineSubsystem::GetLocalPlatformName()
```

AST · строки 277–312

```
279 Объявляет — FString OnlinePlatform;
282 Записывает в OnlinePlatform значение CVarPlatformOverride.GetValueOnAnyThread()
283 Ветка препроцессора — #if !UE_BUILD_SHIPPING
284   Если (OnlinePlatform.IsEmpty())
286     Вызывает FParse::Value(FCommandLine::Get(), TEXT("PLATFORMTEST="), OnlinePlatform)
289 Если (OnlinePlatform.IsEmpty())
292   Объявляет — static bool bReadFromConfig = false;
293   Объявляет — static FString ConfigValue;
294   Если (!bReadFromConfig)
296     Вызывает GConfig->GetString(TEXT("OnlineSubsystem"), TEXT("LocalPlatformName"), ConfigValue, GEngineIni)
298     Записывает в bReadFromConfig значение true
300   Записывает в OnlinePlatform значение ConfigValue
303 Если (!OnlinePlatform.IsEmpty())
305   Вызывает OnlinePlatform.ToUpperInline()
307 Иначе
309   Записывает в OnlinePlatform значение OSS_PLATFORM_NAME_OTHER
311 Возвращает OnlinePlatform
```

<a id="sym-549502"></a>

## IsPlayerInSessionImpl

Plugins/Online/OnlineSubsystem/Source/Private/OnlineSubsystem.cpp, строка 314 · function

```
bool IsPlayerInSessionImpl(IOnlineSession * SessionInt,FName SessionName,const FUniqueNetId & UniqueId)
```

AST · строки 314–330

```
316 Объявляет — bool bFound = false;
317 Объявляет — FNamedOnlineSession* Session = SessionInt->GetNamedSession(SessionName);
318 Если (Session != NULL)
320   Объявляет — const bool bIsSessionOwner = Session->OwningUserId.IsValid() && *Session->OwningUserId == UniqueId;
322   Объявляет — FUniqueNetIdMatcher PlayerMatch(UniqueId);
323   Если (bIsSessionOwner || Session->RegisteredPlayers.IndexOfByPredicate(PlayerMatch) != INDEX_NONE)
326     Записывает в bFound значение true
329 Возвращает bFound
```

<a id="sym-549503"></a>

## IsUniqueIdLocal

Plugins/Online/OnlineSubsystem/Source/Private/OnlineSubsystem.cpp, строка 332 · function

```
bool IsUniqueIdLocal(const FUniqueNetId & UniqueId)
```

AST · строки 332–341

```
334 Если (IOnlineSubsystem::DoesInstanceExist(UniqueId.GetType()))
336   Объявляет — IOnlineSubsystem* OnlineSub = IOnlineSubsystem::Get(UniqueId.GetType());
337   Возвращает OnlineSub ? OnlineSub->IsLocalPlayer(UniqueId) : false
340 Возвращает false
```

<a id="sym-549504"></a>

## GetBeaconPortFromSessionSettings

Plugins/Online/OnlineSubsystem/Source/Private/OnlineSubsystem.cpp, строка 343 · function

```
int32 GetBeaconPortFromSessionSettings(const FOnlineSessionSettings & SessionSettings)
```

AST · строки 343–352

```
345 Объявляет — int32 BeaconListenPort = DEFAULT_BEACON_PORT;
346 Если (!SessionSettings.Get(SETTING_BEACONPORT, BeaconListenPort) || BeaconListenPort <= 0)
349   Записывает в BeaconListenPort значение DEFAULT_BEACON_PORT
351 Возвращает BeaconListenPort
```

<a id="sym-549505"></a>

## ResetAchievements

Plugins/Online/OnlineSubsystem/Source/Private/OnlineSubsystem.cpp, строка 356 · function

```
void ResetAchievements()
```

AST · строки 356–381

```
358 Объявляет — IOnlineSubsystem* OnlineSub = IOnlineSubsystem::Get();
359 Объявляет — IOnlineIdentityPtr IdentityInterface = OnlineSub ? OnlineSub->GetIdentityInterface() : nullptr;
360 Если (!IdentityInterface.IsValid())
362   Вызывает UE_LOG_ONLINE(Warning, TEXT("ResetAchievements command: couldn't get the identity interface"))
363   Завершает вызов без значения
366 Объявляет — FUniqueNetIdPtr UserId = IdentityInterface->GetUniquePlayerId(0);
367 Если (!UserId.IsValid())
369   Вызывает UE_LOG_ONLINE(Warning, TEXT("ResetAchievements command: invalid UserId"))
370   Завершает вызов без значения
373 Объявляет — IOnlineAchievementsPtr AchievementsInterface = OnlineSub ? OnlineSub->GetAchievementsInterface() : nullptr;
374 Если (!AchievementsInterface.IsValid())
376   Вызывает UE_LOG_ONLINE(Warning, TEXT("ResetAchievements command: couldn't get the achievements interface"))
377   Завершает вызов без значения
380 Вызывает AchievementsInterface->ResetAchievements(*UserId)
```

<a id="sym-549506"></a>

## CheckSubsystemDisabledByCommandLine

Plugins/Online/OnlineSubsystem/Source/Private/OnlineSubsystem.cpp, строка 392 · function

```
bool CheckSubsystemDisabledByCommandLine(const FName & SubsystemName)
```

AST · строки 392–423

```
394 Ветка препроцессора — #if (!UE_BUILD_SHIPPING && !UE_BUILD_SHIPPING_WITH_EDITOR) || ENABLE_PGO_PROFILE
397   Объявляет — static TMap<FName, bool> DisableMap;
398   Объявляет — static FRWLock DisableMapLock;
402   Объявляет — UE::TReadScopeLock ReadScope(DisableMapLock);
404   Объявляет — bool* FoundValue = DisableMap.Find(SubsystemName);
405   Если (FoundValue)
407     Возвращает *FoundValue
412   Объявляет — bool bIsDisabledByCommandLine = FParse::Param(FCommandLine::Get(), *FString::Printf(TEXT("no%s"), *SubsystemName.ToString()));
415   Объявляет — UE::TWriteScopeLock WriteScope(DisableMapLock);
416   Вызывает DisableMap.Add(SubsystemName, bIsDisabledByCommandLine)
419   Возвращает bIsDisabledByCommandLine
420   Ветка препроцессора — #else
421     Возвращает false
```

<a id="sym-549507"></a>

## CheckSubsystemEnabledByConfig

Plugins/Online/OnlineSubsystem/Source/Private/OnlineSubsystem.cpp, строка 425 · function

```
bool CheckSubsystemEnabledByConfig(const FName & SubsystemName,const FName & InstanceName,bool & bOutEnabled)
```

AST · строки 425–477

```
429 Объявляет — static TMap<TTuple<FName, FName>, TOptional<bool>> EnableMap;
430 Объявляет — static FRWLock EnableMapLock;
432 Объявляет — TTuple<FName, FName> MapKeyNames = MakeTuple(SubsystemName, InstanceName);
436 Объявляет — UE::TReadScopeLock ReadScope(EnableMapLock);
437 Объявляет — TOptional<bool>* FoundEnableValue = EnableMap.Find(MapKeyNames);
438 Если (FoundEnableValue)
440   Объявляет — bool bFoundValueIsSet = FoundEnableValue->IsSet();
441   Если (bFoundValueIsSet)
443     Записывает в bOutEnabled значение FoundEnableValue->GetValue()
446   Возвращает bFoundValueIsSet
451 Объявляет — FString ConfigSection;
452 Если (InstanceName == NAME_None)
454   Записывает в ConfigSection значение FString::Printf(TEXT("OnlineSubsystem%s"), *SubsystemName.ToString())
456 Иначе
458   Записывает в ConfigSection значение FString::Printf(TEXT("OnlineSubsystem%s %s"), *SubsystemName.ToString(), *InstanceName.ToString())
461 Объявляет — bool bFoundConfigValue = GConfig->GetBool(*ConfigSection, TEXT("bEnabled"), bOutEnabled, GEngineIni);
464 Объявляет — TOptional<bool> MapValue;
465 Если (bFoundConfigValue)
467   Записывает в MapValue значение bOutEnabled
472 Объявляет — UE::TWriteScopeLock WriteScope(EnableMapLock);
473 Вызывает EnableMap.Add(MapKeyNames, MapValue)
476 Возвращает bFoundConfigValue
```

<a id="sym-549508"></a>

## IOnlineSubsystem::IsEnabled

Plugins/Online/OnlineSubsystem/Source/Private/OnlineSubsystem.cpp, строка 479 · function

```
bool IOnlineSubsystem::IsEnabled(const FName & SubsystemName,const FName & InstanceName)
```

AST · строки 479–499

```
481 Объявляет — bool bIsDisabledByCommandLine = CheckSubsystemDisabledByCommandLine(SubsystemName);
482 Если (!bIsDisabledByCommandLine)
485   Объявляет — bool bIsEnabledByConfig = false;
486   Объявляет — bool bConfigOptionExists = CheckSubsystemEnabledByConfig(SubsystemName, NAME_None, bIsEnabledByConfig);
489   Если (InstanceName != NAME_None)
491     Обновляет bConfigOptionExists операцией |= с CheckSubsystemEnabledByConfig(SubsystemName, InstanceName, bIsEnabledByConfig)
494   Вызывает UE_CLOG_ONLINE(!bConfigOptionExists, Verbose, TEXT("[OnlineSubsystem%s].bEnabled is not set, defaulting to true"), *SubsystemName.ToString())
496   Возвращает !bConfigOptionExists || bIsEnabledByConfig
498 Возвращает false
```

<a id="sym-549509"></a>

## FOnlineSubsystemImpl::FOnlineSubsystemImpl

Plugins/Online/OnlineSubsystem/Source/Private/OnlineSubsystemImpl.cpp, строка 34 · function

```
FOnlineSubsystemImpl::FOnlineSubsystemImpl(FName InSubsystemName,FName InInstanceName)
```

AST · строки 34–39

```
34 Инициализирует — : FOnlineSubsystemImpl(InSubsystemName, InInstanceName, FTSTicker::GetCoreTicker())
38 Вызывает GetBuildUniqueId()
```

<a id="sym-549510"></a>

## FOnlineSubsystemImpl::FOnlineSubsystemImpl

Plugins/Online/OnlineSubsystem/Source/Private/OnlineSubsystemImpl.cpp, строка 41 · function

```
FOnlineSubsystemImpl::FOnlineSubsystemImpl(FName InSubsystemName,FName InInstanceName,FTSTicker & Ticker)
```

AST · строки 41–50

```
41 Инициализирует — : FTSTickerObjectBase(0.0f, Ticker), SubsystemName(InSubsystemName), InstanceName(InInstanceName), bForceDedicated(false), NamedInterfaces(nullptr), bTickerStarted(true)
49 Вызывает FCoreDelegates::TSOnConfigSectionsChanged().AddRaw(this, &FOnlineSubsystemImpl::OnConfigSectionsChanged)
```

<a id="sym-549511"></a>

## FOnlineSubsystemImpl::~FOnlineSubsystemImpl

Plugins/Online/OnlineSubsystem/Source/Private/OnlineSubsystemImpl.cpp, строка 52 · function

```
FOnlineSubsystemImpl::~FOnlineSubsystemImpl()
```

AST · строки 52–54

```
53 Пустое тело функции.
```

<a id="sym-549512"></a>

## FOnlineSubsystemImpl::PreUnload

Plugins/Online/OnlineSubsystem/Source/Private/OnlineSubsystemImpl.cpp, строка 56 · function

```
void FOnlineSubsystemImpl::PreUnload()
```

AST · строки 56–58

```
57 Пустое тело функции.
```

<a id="sym-549513"></a>

## FOnlineSubsystemImpl::Shutdown

Plugins/Online/OnlineSubsystem/Source/Private/OnlineSubsystemImpl.cpp, строка 60 · function

```
bool FOnlineSubsystemImpl::Shutdown()
```

AST · строки 60–66

```
62 Вызывает FCoreDelegates::TSOnConfigSectionsChanged().RemoveAll(this)
63 Вызывает OnNamedInterfaceCleanup()
64 Вызывает StopTicker()
65 Возвращает true
```

<a id="sym-549514"></a>

## FOnlineSubsystemImpl::FilterResponseStr

Plugins/Online/OnlineSubsystem/Source/Private/OnlineSubsystemImpl.cpp, строка 68 · function

```
FString FOnlineSubsystemImpl::FilterResponseStr(const FString & ResponseStr,const TArray<FString> & RedactFields)
```

AST · строки 68–98

```
70 Ветка препроцессора — #if UE_BUILD_SHIPPING
71   Объявляет — const FString Redacted = TEXT("[REDACTED]");
72   Если (RedactFields.Num() > 0)
74     Объявляет — TSharedPtr< FJsonObject > JsonObject;
75     Объявляет — TSharedRef< TJsonReader<> > JsonReader = TJsonReaderFactory<>::Create(ResponseStr);
76     Если (FJsonSerializer::Deserialize(JsonReader, JsonObject) && JsonObject.IsValid())
78       Перебор — for (const auto& RedactField : RedactFields)
81         Если (JsonObject->HasTypedField<EJson::String>(RedactField))
83           Вызывает JsonObject->SetStringField(RedactField, Redacted)
86       Объявляет — FString NewResponseStr;
87       Объявляет — TSharedRef< TJsonWriter<> > Writer = TJsonWriterFactory<>::Create(&NewResponseStr);
88       Если (FJsonSerializer::Serialize(JsonObject.ToSharedRef(), Writer))
90         Возвращает NewResponseStr
94   Возвращает Redacted
95   Ветка препроцессора — #else
96     Возвращает ResponseStr
```

<a id="sym-549515"></a>

## FOnlineSubsystemImpl::ExecuteDelegateNextTick

Plugins/Online/OnlineSubsystem/Source/Private/OnlineSubsystemImpl.cpp, строка 100 · function

```
void FOnlineSubsystemImpl::ExecuteDelegateNextTick(const FNextTickDelegate & Callback)
```

AST · строки 100–106

```
102 Вложенное определение — UE_AUTORTFM_ONCOMMIT(this, Callback)
105 Операция — ;
```

<a id="sym-549516"></a>

## FOnlineSubsystemImpl::StartTicker

Plugins/Online/OnlineSubsystem/Source/Private/OnlineSubsystemImpl.cpp, строка 108 · function

```
void FOnlineSubsystemImpl::StartTicker()
```

Выполняет присваивание bTickerStarted из true. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 108–111

```
110 Записывает в bTickerStarted значение true
```

<a id="sym-549517"></a>

## FOnlineSubsystemImpl::StopTicker

Plugins/Online/OnlineSubsystem/Source/Private/OnlineSubsystemImpl.cpp, строка 113 · function

```
void FOnlineSubsystemImpl::StopTicker()
```

Выполняет присваивание bTickerStarted из false. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 113–116

```
115 Записывает в bTickerStarted значение false
```

<a id="sym-549518"></a>

## FOnlineSubsystemImpl::Tick

Plugins/Online/OnlineSubsystem/Source/Private/OnlineSubsystemImpl.cpp, строка 118 · function

```
bool FOnlineSubsystemImpl::Tick(float DeltaTime)
```

AST · строки 118–142

```
120 Если (bTickerStarted)
122   Вызывает QUICK_SCOPE_CYCLE_COUNTER(STAT_FOnlineSubsystemImpl_Tick)
123   Если (!NextTickQueue.IsEmpty())
126     Объявляет — FNextTickDelegate Temp;
127     Цикл с условием — while (NextTickQueue.Dequeue(Temp))
129       Вызывает CurrentTickBuffer.Add(Temp)
133     Перебор — for (const auto& Callback : CurrentTickBuffer)
135       Вызывает QUICK_SCOPE_CYCLE_COUNTER(STAT_FOnlineSubsystemImpl_Tick_ExecuteCallback)
136       Вызывает Callback.ExecuteIfBound()
138     Вызывает CurrentTickBuffer.SetNum(0, EAllowShrinking::No)
141 Возвращает true
```

<a id="sym-549519"></a>

## FOnlineSubsystemImpl::PIEEndCleanup

Plugins/Online/OnlineSubsystem/Source/Private/OnlineSubsystemImpl.cpp, строка 144 · function

```
void FOnlineSubsystemImpl::PIEEndCleanup()
```

Передаёт управление StopTicker без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 144–148

```
147 Вызывает StopTicker()
```

<a id="sym-549520"></a>

## FOnlineSubsystemImpl::InitNamedInterfaces

Plugins/Online/OnlineSubsystem/Source/Private/OnlineSubsystemImpl.cpp, строка 150 · function

```
void FOnlineSubsystemImpl::InitNamedInterfaces()
```

AST · строки 150–159

```
152 Записывает в NamedInterfaces значение NewObject<UNamedInterfaces>()
153 Если (NamedInterfaces)
155   Вызывает NamedInterfaces->Initialize()
156   Вызывает NamedInterfaces->OnCleanup().AddRaw(this, &FOnlineSubsystemImpl::OnNamedInterfaceCleanup)
157   Вызывает NamedInterfaces->AddToRoot()
```

<a id="sym-549521"></a>

## FOnlineSubsystemImpl::OnNamedInterfaceCleanup

Plugins/Online/OnlineSubsystem/Source/Private/OnlineSubsystemImpl.cpp, строка 161 · function

```
void FOnlineSubsystemImpl::OnNamedInterfaceCleanup()
```

AST · строки 161–170

```
163 Если (NamedInterfaces)
165   Вызывает UE_LOG_ONLINE(Display, TEXT("Removing %d named interfaces"), NamedInterfaces->GetNumInterfaces())
166   Вызывает NamedInterfaces->RemoveFromRoot()
167   Вызывает NamedInterfaces->OnCleanup().RemoveAll(this)
168   Записывает в NamedInterfaces значение nullptr
```

<a id="sym-549522"></a>

## FOnlineSubsystemImpl::GetNamedInterface

Plugins/Online/OnlineSubsystem/Source/Private/OnlineSubsystemImpl.cpp, строка 172 · function

```
UObject * FOnlineSubsystemImpl::GetNamedInterface(FName InterfaceName)
```

AST · строки 172–185

```
174 Если (!NamedInterfaces)
176   Вызывает InitNamedInterfaces()
179 Если (NamedInterfaces)
181   Возвращает NamedInterfaces->GetNamedInterface(InterfaceName)
184 Возвращает nullptr
```

<a id="sym-549523"></a>

## FOnlineSubsystemImpl::SetNamedInterface

Plugins/Online/OnlineSubsystem/Source/Private/OnlineSubsystemImpl.cpp, строка 187 · function

```
void FOnlineSubsystemImpl::SetNamedInterface(FName InterfaceName,UObject * NewInterface)
```

AST · строки 187–198

```
189 Если (!NamedInterfaces)
191   Вызывает InitNamedInterfaces()
194 Если (NamedInterfaces)
196   Возвращает NamedInterfaces->SetNamedInterface(InterfaceName, NewInterface)
```

<a id="sym-549524"></a>

## FOnlineSubsystemImpl::IsServer

Plugins/Online/OnlineSubsystem/Source/Private/OnlineSubsystemImpl.cpp, строка 200 · function

```
bool FOnlineSubsystemImpl::IsServer() const
```

AST · строки 200–208

```
202 Ветка препроцессора — #if WITH_EDITOR
203   Объявляет — FName WorldContextHandle = (InstanceName != NAME_None && InstanceName != DefaultInstanceName) ? InstanceName : NAME_None;
204   Возвращает IsServerForOnlineSubsystems(WorldContextHandle)
205   Ветка препроцессора — #else
206     Возвращает IsServerForOnlineSubsystems(NAME_None)
```

<a id="sym-549525"></a>

## FOnlineSubsystemImpl::IsLocalPlayer

Plugins/Online/OnlineSubsystem/Source/Private/OnlineSubsystemImpl.cpp, строка 210 · function

```
bool FOnlineSubsystemImpl::IsLocalPlayer(const FUniqueNetId & UniqueId) const
```

AST · строки 210–229

```
212 Если (!IsDedicated())
214   Объявляет — IOnlineIdentityPtr IdentityInt = GetIdentityInterface();
215   Если (IdentityInt.IsValid())
217     Цикл — for (int32 LocalUserNum = 0; LocalUserNum < MAX_LOCAL_PLAYERS; LocalUserNum++)
219       Объявляет — FUniqueNetIdPtr LocalUniqueId = IdentityInt->GetUniquePlayerId(LocalUserNum);
220       Если (LocalUniqueId.IsValid() && UniqueId == *LocalUniqueId)
222         Возвращает true
228 Возвращает false
```

<a id="sym-549526"></a>

## FOnlineSubsystemImpl::GetMessageSanitizer

Plugins/Online/OnlineSubsystem/Source/Private/OnlineSubsystemImpl.cpp, строка 231 · function

```
IMessageSanitizerPtr FOnlineSubsystemImpl::GetMessageSanitizer(int32 LocalUserNum,FString & OutAuthTypeToExclude) const
```

AST · строки 231–255

```
233 Объявляет — IMessageSanitizerPtr MessageSanitizer;
234 Объявляет — IOnlineSubsystem* SanitizerSubsystem = IOnlineSubsystem::GetByConfig(TEXT("SanitizerPlatformService"));
235 Если (!SanitizerSubsystem)
237   Записывает в SanitizerSubsystem значение IOnlineSubsystem::GetByPlatform()
240 Если (SanitizerSubsystem && SanitizerSubsystem != static_cast<const IOnlineSubsystem*>(this))
242   Записывает в MessageSanitizer значение SanitizerSubsystem->GetMessageSanitizer(LocalUserNum, OutAuthTypeToExclude)
245 Если (!MessageSanitizer && FParse::Param(FCommandLine::Get(), TEXT("testsanitizer")))
247   Записывает в SanitizerSubsystem значение IOnlineSubsystem::Get(NULL_SUBSYSTEM)
248   Если (SanitizerSubsystem)
250     Возвращает SanitizerSubsystem->GetMessageSanitizer(LocalUserNum, OutAuthTypeToExclude)
254 Возвращает MessageSanitizer
```

<a id="sym-549527"></a>

## FOnlineSubsystemImpl::Exec

Plugins/Online/OnlineSubsystem/Source/Private/OnlineSubsystemImpl.cpp, строка 257 · function

```
bool FOnlineSubsystemImpl::Exec(UWorld * InWorld,const TCHAR * Cmd,FOutputDevice & Ar)
```

AST · строки 257–287

```
259 Объявляет — bool bWasHandled = false;
261 Если (FParse::Command(&Cmd, TEXT("FRIEND")))
263   Записывает в bWasHandled значение HandleFriendExecCommands(InWorld, Cmd, Ar)
265 Иначе
265   Если (FParse::Command(&Cmd, TEXT("IDENTITY")))
267     Записывает в bWasHandled значение HandleIdentityExecCommands(InWorld, Cmd, Ar)
269   Иначе
269     Если (FParse::Command(&Cmd, TEXT("SESSION")))
271       Записывает в bWasHandled значение HandleSessionExecCommands(InWorld, Cmd, Ar)
273     Иначе
273       Если (FParse::Command(&Cmd, TEXT("PRESENCE")))
275         Записывает в bWasHandled значение HandlePresenceExecCommands(InWorld, Cmd, Ar)
277       Иначе
277         Если (FParse::Command(&Cmd, TEXT("PURCHASE")))
279           Записывает в bWasHandled значение HandlePurchaseExecCommands(InWorld, Cmd, Ar)
281         Иначе
281           Если (FParse::Command(&Cmd, TEXT("STORE")))
283             Записывает в bWasHandled значение HandleStoreExecCommands(InWorld, Cmd, Ar)
286 Возвращает bWasHandled
```

<a id="sym-549528"></a>

## FOnlineSubsystemImpl::IsEnabled

Plugins/Online/OnlineSubsystem/Source/Private/OnlineSubsystemImpl.cpp, строка 289 · function

```
bool FOnlineSubsystemImpl::IsEnabled() const
```

Возвращает результат IOnlineSubsystem::IsEnabled с аргументами SubsystemName, InstanceName == FOnlineSubsystemImpl::DefaultInstanceName ? NAME_None : InstanceName. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 289–292

```
291 Возвращает IOnlineSubsystem::IsEnabled(SubsystemName, InstanceName == FOnlineSubsystemImpl::DefaultInstanceName ? NAME_None : InstanceName)
```

<a id="sym-549529"></a>

## FOnlineSubsystemImpl::GetSocialPlatformName

Plugins/Online/OnlineSubsystem/Source/Private/OnlineSubsystemImpl.cpp, строка 294 · function

```
FText FOnlineSubsystemImpl::GetSocialPlatformName() const
```

Возвращает результат FText::GetEmpty без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 294–297

```
296 Возвращает FText::GetEmpty()
```

<a id="sym-549530"></a>

## FOnlineSubsystemImpl::DumpReceipts

Plugins/Online/OnlineSubsystem/Source/Private/OnlineSubsystemImpl.cpp, строка 299 · function

```
void FOnlineSubsystemImpl::DumpReceipts(const FUniqueNetId & UserId)
```

AST · строки 299–338

```
301 Объявляет — IOnlinePurchasePtr PurchaseInt = GetPurchaseInterface();
302 Если (PurchaseInt.IsValid())
304   Объявляет — TArray<FPurchaseReceipt> Receipts;
305   Вызывает PurchaseInt->GetReceipts(UserId, Receipts)
306   Если (Receipts.Num() > 0)
308     Перебор — for (const FPurchaseReceipt& Receipt : Receipts)
310       Вызывает UE_LOG_ONLINE(Display, TEXT("Receipt: %s %s"), *Receipt.TransactionId, LexToString(Receipt.TransactionState))
314       Вызывает UE_LOG_ONLINE(Display, TEXT("-Offers:"))
315       Перебор — for (const FPurchaseReceipt::FReceiptOfferEntry& ReceiptOffer : Receipt.ReceiptOffers)
317         Вызывает UE_LOG_ONLINE(Display, TEXT(" -Namespace: %s Id: %s Quantity: %d"), *ReceiptOffer.Namespace, *ReceiptOffer.OfferId, ReceiptOffer.Quantity)
322         Вызывает UE_LOG_ONLINE(Display, TEXT(" -LineItems:"))
323         Перебор — for (const FPurchaseReceipt::FLineItemInfo& LineItem : ReceiptOffer.LineItems)
325           Вызывает UE_LOG_ONLINE(Display, TEXT("  -Name: %s Id: %s ValidationInfo: %d bytes"), *LineItem.ItemName, *LineItem.UniqueId, LineItem.ValidationInfo.Len())
333   Иначе
335     Вызывает UE_LOG_ONLINE(Display, TEXT("No receipts!"))
```

<a id="sym-549531"></a>

## FOnlineSubsystemImpl::FinalizeReceipts

Plugins/Online/OnlineSubsystem/Source/Private/OnlineSubsystemImpl.cpp, строка 340 · function

```
void FOnlineSubsystemImpl::FinalizeReceipts(const FUniqueNetId & UserId)
```

AST · строки 340–391

```
342 Объявляет — IOnlinePurchasePtr PurchaseInt = GetPurchaseInterface();
343 Если (PurchaseInt.IsValid())
345   Объявляет — TArray<FPurchaseReceipt> Receipts;
346   Вызывает PurchaseInt->GetReceipts(UserId, Receipts)
347   Перебор — for (const FPurchaseReceipt& Receipt : Receipts)
349     Вызывает UE_LOG_ONLINE(Display, TEXT("Receipt: %s %s"), *Receipt.TransactionId, LexToString(Receipt.TransactionState))
353     Объявляет — TArray<TTuple<FStringView,FStringView>> AlreadyUsedFinalizeInfo;
355     Перебор — for (const FPurchaseReceipt::FReceiptOfferEntry& ReceiptOffer : Receipt.ReceiptOffers)
357       Вызывает UE_LOG_ONLINE(Display, TEXT(" -Namespace: %s Id: %s Quantity: %d"), *ReceiptOffer.Namespace, *ReceiptOffer.OfferId, ReceiptOffer.Quantity)
362       Вызывает UE_LOG_ONLINE(Display, TEXT(" -LineItems:"))
364       Перебор — for (const FPurchaseReceipt::FLineItemInfo& LineItem : ReceiptOffer.LineItems)
366         Вызывает UE_LOG_ONLINE(Display, TEXT("  -Name: %s Id: %s ValidationInfo: %d bytes"), *LineItem.ItemName, *LineItem.UniqueId, LineItem.ValidationInfo.Len())
371         Объявляет — TTuple<FStringView,FStringView> CurrentFinalizeInfo(LineItem.UniqueId, LineItem.ValidationInfo);
372         Объявляет — bool bAlreadyFinalized = AlreadyUsedFinalizeInfo.Find(CurrentFinalizeInfo) != INDEX_NONE;
373         Если (bAlreadyFinalized)
375           Вызывает UE_LOG_ONLINE(Display, TEXT("Already finalized by sibling LineItem"))
377         Иначе
377           Если (!LineItem.IsRedeemable())
379             Вызывает UE_LOG_ONLINE(Display, TEXT("Not redeemable"))
381           Иначе
383             Вызывает UE_LOG_ONLINE(Display, TEXT("Finalizing %s!"), *Receipt.TransactionId)
384             Вызывает PurchaseInt->FinalizePurchase(UserId, LineItem.UniqueId, LineItem.ValidationInfo)
385             Вызывает AlreadyUsedFinalizeInfo.AddUnique(MoveTemp(CurrentFinalizeInfo))
```

<a id="sym-549532"></a>

## FOnlineSubsystemImpl::OnConfigSectionsChanged

Plugins/Online/OnlineSubsystem/Source/Private/OnlineSubsystemImpl.cpp, строка 393 · function

```
void FOnlineSubsystemImpl::OnConfigSectionsChanged(const FString & IniFilename,const TSet<FString> & SectionNames)
```

AST · строки 393–406

```
395 Если (IniFilename == GEngineIni)
397   Перебор — for (const FString& SectionName : SectionNames)
399     Если (SectionName.StartsWith(TEXT("OnlineSubsystem")))
401       Вызывает ReloadConfigs(SectionNames)
402       Выходит из ближайшего цикла или switch — break;
```

<a id="sym-549533"></a>

## FOnlineSubsystemImpl::OnQueryReceiptsComplete

Plugins/Online/OnlineSubsystem/Source/Private/OnlineSubsystemImpl.cpp, строка 408 · function

```
void FOnlineSubsystemImpl::OnQueryReceiptsComplete(const FOnlineError & Result,FUniqueNetIdPtr UserId)
```

AST · строки 408–412

```
410 Вызывает UE_LOG_ONLINE(Display, TEXT("OnQueryReceiptsComplete %s"), *Result.ToLogString())
411 Вызывает DumpReceipts(*UserId)
```

<a id="sym-549534"></a>

## FOnlineSubsystemImpl::HandlePurchaseExecCommands

Plugins/Online/OnlineSubsystem/Source/Private/OnlineSubsystemImpl.cpp, строка 414 · function

```
bool FOnlineSubsystemImpl::HandlePurchaseExecCommands(UWorld * InWorld,const TCHAR * Cmd,FOutputDevice & Ar)
```

AST · строки 414–502

```
416 Объявляет — bool bWasHandled = false;
418 Объявляет — IOnlinePurchasePtr PurchaseInt = GetPurchaseInterface();
419 Объявляет — IOnlineIdentityPtr IdentityInt = GetIdentityInterface();
420 Если (PurchaseInt.IsValid() && IdentityInt.IsValid())
422   Если (FParse::Command(&Cmd, TEXT("RECEIPTS")))
424     Объявляет — FString CommandStr = FParse::Token(Cmd, false);
425     Если (CommandStr.IsEmpty())
427       Вызывает UE_LOG_ONLINE(Warning, TEXT("usage: PURCHASE RECEIPTS <command> <userid>"))
429     Иначе
431       Объявляет — FString UserIdStr = FParse::Token(Cmd, false);
432       Если (UserIdStr.IsEmpty())
434         Вызывает UE_LOG_ONLINE(Warning, TEXT("usage: PURCHASE RECEIPTS <command> <userid>"))
436       Иначе
438         Объявляет — FUniqueNetIdPtr UserId = IdentityInt->CreateUniquePlayerId(UserIdStr);
439         Если (UserId.IsValid())
441           Если (CommandStr == TEXT("RESTORE"))
443             Объявляет — FOnQueryReceiptsComplete CompletionDelegate;
444             Вызывает CompletionDelegate.BindRaw(this, &FOnlineSubsystemImpl::OnQueryReceiptsComplete, UserId)
445             Вызывает PurchaseInt->QueryReceipts(*UserId, true, CompletionDelegate)
447             Записывает в bWasHandled значение true
449           Иначе
449             Если (CommandStr == TEXT("DUMP"))
451               Вызывает DumpReceipts(*UserId)
452               Записывает в bWasHandled значение true
454             Иначе
454               Если (CommandStr == TEXT("FINALIZE"))
456                 Вызывает FinalizeReceipts(*UserId)
457                 Записывает в bWasHandled значение true
463   Иначе
463     Если (FParse::Command(&Cmd, TEXT("BUY")))
465       Объявляет — FString CommaSeparatedProductIds = FParse::Token(Cmd, false);
466       Объявляет — FString UserIdStr = FParse::Token(Cmd, false);
467       Объявляет — TArray<FString> ProductIds;
468       Вызывает CommaSeparatedProductIds.ParseIntoArray(ProductIds, TEXT(","), true)
469       Если (ProductIds.IsEmpty() || UserIdStr.IsEmpty())
471         Вызывает UE_LOG_ONLINE(Warning, TEXT("usage: PURCHASE BUY <comma_separated_productids> <userid>"))
473       Иначе
475         Записывает в bWasHandled значение true
476         Если (FUniqueNetIdPtr UserId = IdentityInt->CreateUniquePlayerId(UserIdStr))
478           Объявляет — FPurchaseCheckoutRequest Request;
479           Записывает в Request.AccountId значение UserIdStr
480           Перебор — for (const FString& ProductId : ProductIds)
482             Вызывает Request.AddPurchaseOffer(FString(), ProductId, 1)
484           Вызывает PurchaseInt->Checkout(*UserId, Request, FOnPurchaseCheckoutComplete::CreateLambda([](const FOnlineError& Result, const TSharedRef<FPurchaseReceipt>& Receipt) { UE_LOG_ONLINE(Log, TEXT("Checkout Result=%s TransactionId=%s TransactionState=%s"), *Result.ToLogString(), *Receipt->TransactionId, LexToString(Receipt->TransactionState)); for (const FPurchaseReceipt::FReceiptOfferEntry& OfferEntry : Receipt->ReceiptOffers) { UE_LOG_ONLINE(Log, TEXT("  OfferEntry Namespace=%s OfferId=%s Quantity=%d"), *OfferEntry.Namespace, *OfferEntry.OfferId, OfferEntry.Quantity); for (const FPurchaseReceipt::FLineItemInfo& LineItem : OfferEntry.LineItems) { UE_LOG_ONLINE(Log, TEXT("    LineItem Name=%s UniqueId=%s ValidationInfo=%s"), *LineItem.ItemName, *LineItem.UniqueId, *LineItem.ValidationInfo); } } }))
501 Возвращает bWasHandled
```

<a id="sym-549535"></a>

## FOnlineSubsystemImpl::HandlePurchaseExecCommands::__anonc0873e8e0102

Plugins/Online/OnlineSubsystem/Source/Private/OnlineSubsystemImpl.cpp, строка 485 · function

```
FOnlineSubsystemImpl::HandlePurchaseExecCommands::__anonc0873e8e0102(const FOnlineError& Result, const TSharedRef<FPurchaseReceipt>& Receipt)
```

Лямбда AST · строки 485–495

```
484 Захват лямбды — []
486 Вызывает UE_LOG_ONLINE(Log, TEXT("Checkout Result=%s TransactionId=%s TransactionState=%s"), *Result.ToLogString(), *Receipt->TransactionId, LexToString(Receipt->TransactionState))
487 Перебор — for (const FPurchaseReceipt::FReceiptOfferEntry& OfferEntry : Receipt->ReceiptOffers)
489   Вызывает UE_LOG_ONLINE(Log, TEXT("  OfferEntry Namespace=%s OfferId=%s Quantity=%d"), *OfferEntry.Namespace, *OfferEntry.OfferId, OfferEntry.Quantity)
490   Перебор — for (const FPurchaseReceipt::FLineItemInfo& LineItem : OfferEntry.LineItems)
492     Вызывает UE_LOG_ONLINE(Log, TEXT("    LineItem Name=%s UniqueId=%s ValidationInfo=%s"), *LineItem.ItemName, *LineItem.UniqueId, *LineItem.ValidationInfo)
```

<a id="sym-549536"></a>

## FOnlineSubsystemImpl::HandleStoreExecCommands

Plugins/Online/OnlineSubsystem/Source/Private/OnlineSubsystemImpl.cpp, строка 504 · function

```
bool FOnlineSubsystemImpl::HandleStoreExecCommands(UWorld * InWorld,const TCHAR * Cmd,FOutputDevice & Ar)
```

AST · строки 504–548

```
506 Объявляет — bool bWasHandled = false;
508 Объявляет — IOnlineStoreV2Ptr StoreInt = GetStoreV2Interface();
509 Объявляет — IOnlineIdentityPtr IdentityInt = GetIdentityInterface();
510 Если (StoreInt.IsValid() && IdentityInt.IsValid())
512   Если (FParse::Command(&Cmd, TEXT("LIST")))
514     Объявляет — FString ProductStr = FParse::Token(Cmd, false);
515     Объявляет — FString UserIdStr = FParse::Token(Cmd, false);
516     Если (ProductStr.IsEmpty() || UserIdStr.IsEmpty())
518       Вызывает UE_LOG_ONLINE(Warning, TEXT("usage: STORE LIST <product> <userid>"))
520     Иначе
522       Записывает в bWasHandled значение true
523       Если (FUniqueNetIdPtr UserId = IdentityInt->CreateUniquePlayerId(UserIdStr))
525         Объявляет — TArray<FString> ProductIds;
526         Вызывает ProductIds.Add(ProductStr)
527         Вызывает StoreInt->QueryOffersById(*UserId, ProductIds, FOnQueryOnlineStoreOffersComplete::CreateLambda([StoreInt](bool bWasSuccessful, const TArray<FUniqueOfferId>& /*OfferIds*/, const FString& Error) { if(!bWasSuccessful) { UE_LOG_ONLINE(Error, TEXT("QueryOffersById failed: %s"), *Error); } TArray<FOnlineStoreOfferRef> Offers; StoreInt->GetOffers(Offers); for (const FOnlineStoreOfferRef& Product : Offers) { UE_LOG_ONLINE(Log, TEXT("Product Id=%s, Title=%s, Price=%s"), *Product->OfferId, *Product->Title.ToString(), *Product->PriceText.ToString()); } }))
547 Возвращает bWasHandled
```

<a id="sym-549537"></a>

## FOnlineSubsystemImpl::HandleStoreExecCommands::__anonc0873e8e0202

Plugins/Online/OnlineSubsystem/Source/Private/OnlineSubsystemImpl.cpp, строка 528 · function

```
FOnlineSubsystemImpl::HandleStoreExecCommands::__anonc0873e8e0202(bool bWasSuccessful, const TArray<FUniqueOfferId>& , const FString& Error)
```

Лямбда AST · строки 528–542

```
527 Захват лямбды — [StoreInt]
529 Если (!bWasSuccessful)
531   Вызывает UE_LOG_ONLINE(Error, TEXT("QueryOffersById failed: %s"), *Error)
533 Объявляет — TArray<FOnlineStoreOfferRef> Offers;
534 Вызывает StoreInt->GetOffers(Offers)
535 Перебор — for (const FOnlineStoreOfferRef& Product : Offers)
537   Вызывает UE_LOG_ONLINE(Log, TEXT("Product Id=%s, Title=%s, Price=%s"), *Product->OfferId, *Product->Title.ToString(), *Product->PriceText.ToString())
```

<a id="sym-549538"></a>

## FOnlineSubsystemImpl::HandleFriendExecCommands

Plugins/Online/OnlineSubsystem/Source/Private/OnlineSubsystemImpl.cpp, строка 550 · function

```
bool FOnlineSubsystemImpl::HandleFriendExecCommands(UWorld * InWorld,const TCHAR * Cmd,FOutputDevice & Ar)
```

AST · строки 550–711

```
552 Объявляет — bool bWasHandled = false;
554 Если (FParse::Command(&Cmd, TEXT("BLOCK")))
556   Объявляет — FString LocalNumStr = FParse::Token(Cmd, false);
557   Объявляет — int32 LocalNum = FCString::Atoi(*LocalNumStr);
559   Объявляет — FString UserId = FParse::Token(Cmd, false);
560   Если (UserId.IsEmpty() || LocalNum < 0 || LocalNum > MAX_LOCAL_PLAYERS)
562     Вызывает UE_LOG_ONLINE(Warning, TEXT("usage: FRIEND BLOCK <localnum> <userid>"))
564   Иначе
566     Объявляет — IOnlineIdentityPtr IdentityInt = GetIdentityInterface();
567     Если (IdentityInt.IsValid())
569       Объявляет — FUniqueNetIdPtr BlockUserId = IdentityInt->CreateUniquePlayerId(UserId);
570       Объявляет — IOnlineFriendsPtr FriendsInt = GetFriendsInterface();
571       Если (FriendsInt.IsValid())
573         Вызывает FriendsInt->BlockPlayer(0, *BlockUserId)
578 Иначе
578   Если (FParse::Command(&Cmd, TEXT("QUERYRECENT")))
580     Объявляет — IOnlineIdentityPtr IdentityInt = GetIdentityInterface();
581     Если (IdentityInt.IsValid())
583       Объявляет — int32 LocalUserNum = 0;
584       Объявляет — FString LocalUserNumStr = FParse::Token(Cmd, false);
585       Если (!LocalUserNumStr.IsEmpty())
587         Записывает в LocalUserNum значение FCString::Atoi(*LocalUserNumStr)
589       Объявляет — FString Namespace = FParse::Token(Cmd, false);
591       Объявляет — FUniqueNetIdPtr UserId = IdentityInt->GetUniquePlayerId(LocalUserNum);
592       Объявляет — IOnlineFriendsPtr FriendsInt = GetFriendsInterface();
593       Если (FriendsInt.IsValid())
595         Вызывает FriendsInt->QueryRecentPlayers(*UserId, Namespace)
599     Записывает в bWasHandled значение true
601   Иначе
601     Если (FParse::Command(&Cmd, TEXT("DUMPRECENT")))
603       Объявляет — IOnlineFriendsPtr FriendsInt = GetFriendsInterface();
604       Если (FriendsInt.IsValid())
606         Вызывает FriendsInt->DumpRecentPlayers()
608       Записывает в bWasHandled значение true
610     Иначе
610       Если (FParse::Command(&Cmd, TEXT("DUMPBLOCKED")))
612         Объявляет — IOnlineFriendsPtr FriendsInt = GetFriendsInterface();
613         Если (FriendsInt.IsValid())
615           Вызывает FriendsInt->DumpBlockedPlayers()
617         Записывает в bWasHandled значение true
619 Если (FParse::Command(&Cmd, TEXT("READFRIENDSLIST")))
621   Объявляет — IOnlineFriendsPtr FriendsInt = GetFriendsInterface();
622   Если (FriendsInt.IsValid())
624     Объявляет — int LocalUserNum = 0;
625     Вызывает FParse::Value(Cmd, TEXT("LocalUserNum="), LocalUserNum)
627     Объявляет — FString ListName;
628     Вызывает FParse::Value(Cmd, TEXT("ListName="), ListName)
630     Вызывает FriendsInt->ReadFriendsList(LocalUserNum, ListName, FOnReadFriendsListComplete())
632   Записывает в bWasHandled значение true
634 Иначе
634   Если (FParse::Command(&Cmd, TEXT("DUMPFRIENDSLIST")))
636     Объявляет — IOnlineFriendsPtr FriendsInt = GetFriendsInterface();
637     Если (FriendsInt.IsValid())
639       Объявляет — int LocalUserNum = 0;
640       Вызывает FParse::Value(Cmd, TEXT("LocalUserNum="), LocalUserNum)
642       Объявляет — FString ListName;
643       Вызывает FParse::Value(Cmd, TEXT("ListName="), ListName)
645       Объявляет — TArray< TSharedRef<FOnlineFriend> > Friends;
646       Если (FriendsInt->GetFriendsList(LocalUserNum, ListName, Friends))
648         Вызывает UE_LOG_ONLINE_FRIEND(Log, TEXT("GetFriendsList returned %d friends"), Friends.Num())
651         Цикл — for (int32 Index = 0; Index < Friends.Num(); Index++)
653           Объявляет — const FOnlineFriend& Friend = *Friends[Index];
654           Объявляет — const FOnlineUserPresence& Presence = Friend.GetPresence();
655           Вызывает UE_LOG_ONLINE_FRIEND(Log, TEXT("\tIdx %d DisplayName (%s) NetId (%s)"), Index, *Friend.GetDisplayName(), *Friend.GetUserId()->ToDebugString())
656           Вызывает UE_LOG_ONLINE_FRIEND(Log, TEXT("\t\t Invite status (%s)"), EInviteStatus::ToString(Friend.GetInviteStatus()))
657           Вызывает UE_LOG_ONLINE_FRIEND(Log, TEXT("\t\t Presence: %s"), *Presence.Status.StatusStr)
658           Вызывает UE_LOG_ONLINE_FRIEND(Log, TEXT("\t\t State: %s"), EOnlinePresenceState::ToString(Presence.Status.State))
659           Вызывает UE_LOG_ONLINE_FRIEND(Log, TEXT("\t\t bIsOnline (%s)"), *LexToString(Presence.bIsOnline))
660           Вызывает UE_LOG_ONLINE_FRIEND(Log, TEXT("\t\t bIsPlaying (%s)"), *LexToString(Presence.bIsPlaying))
661           Вызывает UE_LOG_ONLINE_FRIEND(Log, TEXT("\t\t bIsPlayingThisGame (%s)"), *LexToString(Presence.bIsPlayingThisGame))
662           Вызывает UE_LOG_ONLINE_FRIEND(Log, TEXT("\t\t bIsJoinable (%s)"), *LexToString(Presence.bIsJoinable))
663           Вызывает UE_LOG_ONLINE_FRIEND(Log, TEXT("\t\t bHasVoiceSupport (%s)"), *LexToString(Presence.bHasVoiceSupport))
666       Иначе
668         Вызывает UE_LOG_ONLINE(Warning, TEXT("[%hs] Friend list with name %s was not found"), __FUNCTION__, *ListName)
671     Записывает в bWasHandled значение true
673   Иначе
673     Если (FParse::Command(&Cmd, TEXT("GETDISPLAYNAME")))
675       Объявляет — IOnlineFriendsPtr FriendsInt = GetFriendsInterface();
676       Если (FriendsInt.IsValid())
678         Объявляет — int LocalUserNum = 0;
679         Вызывает FParse::Value(Cmd, TEXT("LocalUserNum="), LocalUserNum)
681         Объявляет — FString ListName;
682         Вызывает FParse::Value(Cmd, TEXT("ListName="), ListName)
684         Объявляет — int FriendIndex = 0;
685         Вызывает FParse::Value(Cmd, TEXT("FriendIndex="), FriendIndex)
687         Объявляет — TArray<TSharedRef<FOnlineFriend>> FriendList;
688         Вызывает FriendsInt->GetFriendsList(LocalUserNum, ListName, FriendList)
690         Если (FriendList.IsValidIndex(FriendIndex))
692           Объявляет — const TSharedRef<FOnlineFriend>& Friend = FriendList[FriendIndex];
694           Объявляет — FString Platform;
695           Вызывает FParse::Value(Cmd, TEXT("Platform="), Platform)
697           Объявляет — const FString DisplayName = Friend->GetDisplayName(Platform);
699           Вызывает UE_LOG_ONLINE(Log, TEXT("[%hs] GetDisplayName(%s) call for user %s returned with: %s"), __FUNCTION__, *Platform, *Friend->GetUserId()->ToDebugString(), *DisplayName)
701         Иначе
703           Вызывает UE_LOG_ONLINE(Warning, TEXT("[%hs] Index %d not valid for friend list %s"), __FUNCTION__, FriendIndex, *ListName)
707       Записывает в bWasHandled значение true
710 Возвращает bWasHandled
```

<a id="sym-549539"></a>

## FOnlineSubsystemImpl::HandleIdentityExecCommands

Plugins/Online/OnlineSubsystem/Source/Private/OnlineSubsystemImpl.cpp, строка 713 · function

```
bool FOnlineSubsystemImpl::HandleIdentityExecCommands(UWorld * InWorld,const TCHAR * Cmd,FOutputDevice & Ar)
```

AST · строки 713–732

```
715 Объявляет — bool bWasHandled = false;
717 Если (FParse::Command(&Cmd, TEXT("TRIGGERONAUTHABOUTTOEXPIREDELEGATES")))
719   Объявляет — IOnlineIdentityPtr IdentityInt = GetIdentityInterface();
720   Если (IdentityInt.IsValid())
722     Объявляет — int LocalUserNum = 0;
723     Вызывает FParse::Value(Cmd, TEXT("LocalUserNum="), LocalUserNum)
725     Вызывает IdentityInt->TriggerOnAuthAboutToExpireDelegates(LocalUserNum)
728   Записывает в bWasHandled значение true
731 Возвращает bWasHandled
```

<a id="sym-549540"></a>

## FOnlineSubsystemImpl::HandlePresenceExecCommands

Plugins/Online/OnlineSubsystem/Source/Private/OnlineSubsystemImpl.cpp, строка 734 · function

```
bool FOnlineSubsystemImpl::HandlePresenceExecCommands(UWorld * InWorld,const TCHAR * Cmd,FOutputDevice & Ar)
```

AST · строки 734–792

```
736 Объявляет — bool bWasHandled = false;
737 Если (FParse::Command(&Cmd, TEXT("DUMP")))
739   Объявляет — IOnlinePresencePtr PresenceInt = GetPresenceInterface();
740   Если (PresenceInt.IsValid())
742     Объявляет — IOnlinePresence::FOnPresenceTaskCompleteDelegate CompletionDelegate = IOnlinePresence::FOnPresenceTaskCompleteDelegate::CreateLambda([this](const FUniqueNetId& UserId, const bool bWasSuccessful) { UE_LOG_ONLINE(Display, TEXT("Presence [%s]"), *UserId.ToDebugString()); if (bWasSuccessful) { IOnlinePresencePtr LambdaPresenceInt = GetPresenceInterface(); if (LambdaPresenceInt.IsValid()) { TSharedPtr<FOnlineUserPresence> UserPresence; if (LambdaPresenceInt->GetCachedPresence(UserId, UserPresence) == EOnlineCachedResult::Success && UserPresence.IsValid()) { UE_LOG_ONLINE(Display, TEXT("- %s"), *UserPresence->ToDebugString()); } else { UE_LOG_ONLINE(Display, TEXT("Failed to get cached presence")); } } } else { UE_LOG_ONLINE(Display, TEXT("Failed to query presence")); } });
768     Объявляет — TArray<TSharedRef<FOnlineFriend>> FriendsList;
769     Объявляет — IOnlineFriendsPtr FriendsInt = GetFriendsInterface();
770     Если (FriendsInt.IsValid())
772       Вызывает FriendsInt->GetFriendsList(0, EFriendsLists::ToString(EFriendsLists::Default), FriendsList)
776     Перебор — for (const TSharedRef<FOnlineFriend>& Friend : FriendsList)
778       Вызывает PresenceInt->QueryPresence(*Friend->GetUserId(), CompletionDelegate)
782     Объявляет — FUniqueNetIdPtr UserId = GetFirstSignedInUser(GetIdentityInterface());
783     Если (UserId.IsValid())
785       Вызывает PresenceInt->QueryPresence(*UserId, CompletionDelegate)
788   Записывает в bWasHandled значение true
791 Возвращает bWasHandled
```

<a id="sym-549541"></a>

## FOnlineSubsystemImpl::HandlePresenceExecCommands::__anonc0873e8e0302

Plugins/Online/OnlineSubsystem/Source/Private/OnlineSubsystemImpl.cpp, строка 743 · function

```
FOnlineSubsystemImpl::HandlePresenceExecCommands::__anonc0873e8e0302(const FUniqueNetId& UserId, const bool bWasSuccessful)
```

Лямбда AST · строки 743–766

```
742 Захват лямбды — [this]
744 Вызывает UE_LOG_ONLINE(Display, TEXT("Presence [%s]"), *UserId.ToDebugString())
745 Если (bWasSuccessful)
747   Объявляет — IOnlinePresencePtr LambdaPresenceInt = GetPresenceInterface();
748   Если (LambdaPresenceInt.IsValid())
750     Объявляет — TSharedPtr<FOnlineUserPresence> UserPresence;
751     Если (LambdaPresenceInt->GetCachedPresence(UserId, UserPresence) == EOnlineCachedResult::Success && UserPresence.IsValid())
754       Вызывает UE_LOG_ONLINE(Display, TEXT("- %s"), *UserPresence->ToDebugString())
756     Иначе
758       Вызывает UE_LOG_ONLINE(Display, TEXT("Failed to get cached presence"))
762 Иначе
764   Вызывает UE_LOG_ONLINE(Display, TEXT("Failed to query presence"))
```

<a id="sym-549542"></a>

## FOnlineSubsystemImpl::HandleSessionExecCommands

Plugins/Online/OnlineSubsystem/Source/Private/OnlineSubsystemImpl.cpp, строка 794 · function

```
bool FOnlineSubsystemImpl::HandleSessionExecCommands(UWorld * InWorld,const TCHAR * Cmd,FOutputDevice & Ar)
```

AST · строки 794–809

```
796 Объявляет — bool bWasHandled = false;
798 Если (FParse::Command(&Cmd, TEXT("DUMP")))
800   Объявляет — IOnlineSessionPtr SessionsInt = GetSessionInterface();
801   Если (SessionsInt.IsValid())
803     Вызывает SessionsInt->DumpSessionState()
805   Записывает в bWasHandled значение true
808 Возвращает bWasHandled
```

<a id="sym-549543"></a>

## FOnlineSubsystemImpl::GetGroupsInterface

Plugins/Online/OnlineSubsystem/Source/Private/OnlineSubsystemImpl.cpp, строка 811 · function

```
IOnlineGroupsPtr FOnlineSubsystemImpl::GetGroupsInterface() const
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 811–814

```
813 Возвращает nullptr
```

<a id="sym-549544"></a>

## FOnlineSubsystemImpl::GetPartyInterface

Plugins/Online/OnlineSubsystem/Source/Private/OnlineSubsystemImpl.cpp, строка 816 · function

```
IOnlinePartyPtr FOnlineSubsystemImpl::GetPartyInterface() const
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 816–819

```
818 Возвращает nullptr
```

<a id="sym-549545"></a>

## FOnlineSubsystemImpl::GetSharedCloudInterface

Plugins/Online/OnlineSubsystem/Source/Private/OnlineSubsystemImpl.cpp, строка 821 · function

```
IOnlineSharedCloudPtr FOnlineSubsystemImpl::GetSharedCloudInterface() const
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 821–824

```
823 Возвращает nullptr
```

<a id="sym-549546"></a>

## FOnlineSubsystemImpl::GetUserCloudInterface

Plugins/Online/OnlineSubsystem/Source/Private/OnlineSubsystemImpl.cpp, строка 826 · function

```
IOnlineUserCloudPtr FOnlineSubsystemImpl::GetUserCloudInterface() const
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 826–829

```
828 Возвращает nullptr
```

<a id="sym-549547"></a>

## FOnlineSubsystemImpl::GetEntitlementsInterface

Plugins/Online/OnlineSubsystem/Source/Private/OnlineSubsystemImpl.cpp, строка 831 · function

```
IOnlineEntitlementsPtr FOnlineSubsystemImpl::GetEntitlementsInterface() const
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 831–834

```
833 Возвращает nullptr
```

<a id="sym-549548"></a>

## FOnlineSubsystemImpl::GetLeaderboardsInterface

Plugins/Online/OnlineSubsystem/Source/Private/OnlineSubsystemImpl.cpp, строка 836 · function

```
IOnlineLeaderboardsPtr FOnlineSubsystemImpl::GetLeaderboardsInterface() const
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 836–839

```
838 Возвращает nullptr
```

<a id="sym-549549"></a>

## FOnlineSubsystemImpl::GetVoiceInterface

Plugins/Online/OnlineSubsystem/Source/Private/OnlineSubsystemImpl.cpp, строка 841 · function

```
IOnlineVoicePtr FOnlineSubsystemImpl::GetVoiceInterface() const
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 841–844

```
843 Возвращает nullptr
```

<a id="sym-549550"></a>

## FOnlineSubsystemImpl::GetExternalUIInterface

Plugins/Online/OnlineSubsystem/Source/Private/OnlineSubsystemImpl.cpp, строка 846 · function

```
IOnlineExternalUIPtr FOnlineSubsystemImpl::GetExternalUIInterface() const
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 846–849

```
848 Возвращает nullptr
```

<a id="sym-549551"></a>

## FOnlineSubsystemImpl::GetTimeInterface

Plugins/Online/OnlineSubsystem/Source/Private/OnlineSubsystemImpl.cpp, строка 851 · function

```
IOnlineTimePtr FOnlineSubsystemImpl::GetTimeInterface() const
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 851–854

```
853 Возвращает nullptr
```

<a id="sym-549552"></a>

## FOnlineSubsystemImpl::GetIdentityInterface

Plugins/Online/OnlineSubsystem/Source/Private/OnlineSubsystemImpl.cpp, строка 856 · function

```
IOnlineIdentityPtr FOnlineSubsystemImpl::GetIdentityInterface() const
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 856–859

```
858 Возвращает nullptr
```

<a id="sym-549553"></a>

## FOnlineSubsystemImpl::GetTitleFileInterface

Plugins/Online/OnlineSubsystem/Source/Private/OnlineSubsystemImpl.cpp, строка 861 · function

```
IOnlineTitleFilePtr FOnlineSubsystemImpl::GetTitleFileInterface() const
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 861–864

```
863 Возвращает nullptr
```

<a id="sym-549554"></a>

## FOnlineSubsystemImpl::GetStoreV2Interface

Plugins/Online/OnlineSubsystem/Source/Private/OnlineSubsystemImpl.cpp, строка 866 · function

```
IOnlineStoreV2Ptr FOnlineSubsystemImpl::GetStoreV2Interface() const
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 866–869

```
868 Возвращает nullptr
```

<a id="sym-549555"></a>

## FOnlineSubsystemImpl::GetPurchaseInterface

Plugins/Online/OnlineSubsystem/Source/Private/OnlineSubsystemImpl.cpp, строка 871 · function

```
IOnlinePurchasePtr FOnlineSubsystemImpl::GetPurchaseInterface() const
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 871–874

```
873 Возвращает nullptr
```

<a id="sym-549556"></a>

## FOnlineSubsystemImpl::GetEventsInterface

Plugins/Online/OnlineSubsystem/Source/Private/OnlineSubsystemImpl.cpp, строка 876 · function

```
IOnlineEventsPtr FOnlineSubsystemImpl::GetEventsInterface() const
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 876–879

```
878 Возвращает nullptr
```

<a id="sym-549557"></a>

## FOnlineSubsystemImpl::GetAchievementsInterface

Plugins/Online/OnlineSubsystem/Source/Private/OnlineSubsystemImpl.cpp, строка 881 · function

```
IOnlineAchievementsPtr FOnlineSubsystemImpl::GetAchievementsInterface() const
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 881–884

```
883 Возвращает nullptr
```

<a id="sym-549558"></a>

## FOnlineSubsystemImpl::GetSharingInterface

Plugins/Online/OnlineSubsystem/Source/Private/OnlineSubsystemImpl.cpp, строка 886 · function

```
IOnlineSharingPtr FOnlineSubsystemImpl::GetSharingInterface() const
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 886–889

```
888 Возвращает nullptr
```

<a id="sym-549559"></a>

## FOnlineSubsystemImpl::GetUserInterface

Plugins/Online/OnlineSubsystem/Source/Private/OnlineSubsystemImpl.cpp, строка 891 · function

```
IOnlineUserPtr FOnlineSubsystemImpl::GetUserInterface() const
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 891–894

```
893 Возвращает nullptr
```

<a id="sym-549560"></a>

## FOnlineSubsystemImpl::GetMessageInterface

Plugins/Online/OnlineSubsystem/Source/Private/OnlineSubsystemImpl.cpp, строка 896 · function

```
IOnlineMessagePtr FOnlineSubsystemImpl::GetMessageInterface() const
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 896–899

```
898 Возвращает nullptr
```

<a id="sym-549561"></a>

## FOnlineSubsystemImpl::GetPresenceInterface

Plugins/Online/OnlineSubsystem/Source/Private/OnlineSubsystemImpl.cpp, строка 901 · function

```
IOnlinePresencePtr FOnlineSubsystemImpl::GetPresenceInterface() const
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 901–904

```
903 Возвращает nullptr
```

<a id="sym-549562"></a>

## FOnlineSubsystemImpl::GetChatInterface

Plugins/Online/OnlineSubsystem/Source/Private/OnlineSubsystemImpl.cpp, строка 906 · function

```
IOnlineChatPtr FOnlineSubsystemImpl::GetChatInterface() const
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 906–909

```
908 Возвращает nullptr
```

<a id="sym-549563"></a>

## FOnlineSubsystemImpl::GetStatsInterface

Plugins/Online/OnlineSubsystem/Source/Private/OnlineSubsystemImpl.cpp, строка 911 · function

```
IOnlineStatsPtr FOnlineSubsystemImpl::GetStatsInterface() const
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 911–914

```
913 Возвращает nullptr
```

<a id="sym-549564"></a>

## FOnlineSubsystemImpl::GetGameActivityInterface

Plugins/Online/OnlineSubsystem/Source/Private/OnlineSubsystemImpl.cpp, строка 916 · function

```
IOnlineGameActivityPtr FOnlineSubsystemImpl::GetGameActivityInterface() const
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 916–919

```
918 Возвращает nullptr
```

<a id="sym-549565"></a>

## FOnlineSubsystemImpl::GetGameItemStatsInterface

Plugins/Online/OnlineSubsystem/Source/Private/OnlineSubsystemImpl.cpp, строка 921 · function

```
IOnlineGameItemStatsPtr FOnlineSubsystemImpl::GetGameItemStatsInterface() const
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 921–924

```
923 Возвращает nullptr
```

<a id="sym-549566"></a>

## FOnlineSubsystemImpl::GetGameMatchesInterface

Plugins/Online/OnlineSubsystem/Source/Private/OnlineSubsystemImpl.cpp, строка 926 · function

```
IOnlineGameMatchesPtr FOnlineSubsystemImpl::GetGameMatchesInterface() const
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 926–929

```
928 Возвращает nullptr
```

<a id="sym-549567"></a>

## FOnlineSubsystemImpl::GetTurnBasedInterface

Plugins/Online/OnlineSubsystem/Source/Private/OnlineSubsystemImpl.cpp, строка 931 · function

```
IOnlineTurnBasedPtr FOnlineSubsystemImpl::GetTurnBasedInterface() const
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 931–934

```
933 Возвращает nullptr
```

<a id="sym-549568"></a>

## FOnlineSubsystemImpl::GetTournamentInterface

Plugins/Online/OnlineSubsystem/Source/Private/OnlineSubsystemImpl.cpp, строка 936 · function

```
IOnlineTournamentPtr FOnlineSubsystemImpl::GetTournamentInterface() const
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 936–939

```
938 Возвращает nullptr
```

<a id="sym-549569"></a>

## FOnlineSubsystemImpl::GetOnlineContentAgeRestrictionInterface

Plugins/Online/OnlineSubsystem/Source/Private/OnlineSubsystemImpl.cpp, строка 941 · function

```
IOnlineContentAgeRestrictionPtr FOnlineSubsystemImpl::GetOnlineContentAgeRestrictionInterface() const
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 941–944

```
943 Возвращает nullptr
```

<a id="sym-549570"></a>

## IMPLEMENT_MODULE

Plugins/Online/OnlineSubsystem/Source/Private/OnlineSubsystemModule.cpp, строка 9 · prototype

```
IMPLEMENT_MODULE(FOnlineSubsystemModule,OnlineSubsystem)
```

[Одноимённые определения макроса](macros.md#macro-656)

<a id="sym-549571"></a>

## GetOnlineModuleName

Plugins/Online/OnlineSubsystem/Source/Private/OnlineSubsystemModule.cpp, строка 22 · function

```
FName GetOnlineModuleName(const FString & SubsystemName,const TMap<FString,FName> & ModuleRedirects)
```

AST · строки 22–45

```
24 Объявляет — FString ModuleBase(TEXT("OnlineSubsystem"));
26 Объявляет — FName ModuleName;
27 Если (!SubsystemName.StartsWith(ModuleBase, ESearchCase::CaseSensitive))
29   Объявляет — const FName* const ModuleOverride = ModuleRedirects.Find(SubsystemName);
30   Если (ModuleOverride != nullptr)
32     Записывает в ModuleName значение *ModuleOverride
34   Иначе
36     Записывает в ModuleName значение FName(*(ModuleBase + SubsystemName))
39 Иначе
41   Записывает в ModuleName значение FName(*SubsystemName)
44 Возвращает ModuleName
```

<a id="sym-549572"></a>

## LoadSubsystemModule

Plugins/Online/OnlineSubsystem/Source/Private/OnlineSubsystemModule.cpp, строка 53 · function

```
IModuleInterface * LoadSubsystemModule(const FString & SubsystemName,const TMap<FString,FName> & ModuleRedirects)
```

AST · строки 53–72

```
55 Объявляет — const bool bAttemptLoadModule = IOnlineSubsystem::IsEnabled(FName(*SubsystemName));
56 Если (bAttemptLoadModule)
58   Объявляет — const FName ModuleName = GetOnlineModuleName(SubsystemName, ModuleRedirects);
59   Объявляет — FModuleManager& ModuleManager = FModuleManager::Get();
61   Если (!ModuleManager.IsModuleLoaded(ModuleName))
63     Вызывает UE_CLOGF(bPostStartupModule, LogOnline, Warning, "%s attempting to load module \"%ls\" after FOnlineSubsystemModule::StartupModule. This can result in shutdown issues due to the loaded module unloading before OSS itself. Please add the module to the [OnlineSubsystem] AdditionalModulesToLoad config array to fix.", __FUNCTION__, *ModuleName.ToString())
65     Вызывает ModuleManager.LoadModule(ModuleName)
68   Возвращает ModuleManager.GetModule(ModuleName)
71 Возвращает nullptr
```

<a id="sym-549573"></a>

## FOnlineSubsystemModule::StartupModule

Plugins/Online/OnlineSubsystem/Source/Private/OnlineSubsystemModule.cpp, строка 74 · function

```
void FOnlineSubsystemModule::StartupModule()
```

AST · строки 74–115

```
79 Объявляет — TArray<FString> AdditionalModulesToLoad;
80 Вызывает GConfig->GetArray(TEXT("OnlineSubsystem"), TEXT("AdditionalModulesToLoad"), AdditionalModulesToLoad, GEngineIni)
81 Перебор — for (const FString& AdditionalModule : AdditionalModulesToLoad)
83   Если (FModuleManager::Get().ModuleExists(*AdditionalModule))
85     Вызывает FModuleManager::Get().LoadModule(*AdditionalModule)
89 Вызывает ProcessConfigDefinedModuleRedirects()
92 Объявляет — FString InterfaceString;
93 Вызывает GConfig->GetString(TEXT("OnlineSubsystem"), TEXT("NativePlatformService"), InterfaceString, GEngineIni)
94 Записывает в NativePlatformService значение FName(*InterfaceString)
98 Объявляет — bool bLoadNativeOSSBeforeDefault = false;
99 Вызывает GConfig->GetBool(TEXT("OnlineSubsystem"), TEXT("bLoadNativeOSSBeforeDefault"), bLoadNativeOSSBeforeDefault, GEngineIni)
101 Если (bLoadNativeOSSBeforeDefault)
103   Вызывает IOnlineSubsystem::GetByPlatform()
104   Вызывает LoadDefaultSubsystem()
105   Вызывает ProcessConfigDefinedSubsystems()
107 Иначе
109   Вызывает LoadDefaultSubsystem()
110   Вызывает ProcessConfigDefinedSubsystems()
111   Вызывает IOnlineSubsystem::GetByPlatform()
114 Записывает в bPostStartupModule значение true
```

<a id="sym-549574"></a>

## FOnlineSubsystemModule::PreUnloadCallback

Plugins/Online/OnlineSubsystem/Source/Private/OnlineSubsystemModule.cpp, строка 117 · function

```
void FOnlineSubsystemModule::PreUnloadCallback()
```

Передаёт управление PreUnloadOnlineSubsystem без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 117–120

```
119 Вызывает PreUnloadOnlineSubsystem()
```

<a id="sym-549575"></a>

## FOnlineSubsystemModule::ShutdownModule

Plugins/Online/OnlineSubsystem/Source/Private/OnlineSubsystemModule.cpp, строка 122 · function

```
void FOnlineSubsystemModule::ShutdownModule()
```

Передаёт управление ShutdownOnlineSubsystem без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 122–125

```
124 Вызывает ShutdownOnlineSubsystem()
```

<a id="sym-549576"></a>

## ReadOnlineSubsystemConfigPairs

Plugins/Online/OnlineSubsystem/Source/Private/OnlineSubsystemModule.cpp, строка 127 · function

```
void ReadOnlineSubsystemConfigPairs(const TCHAR * Section,const TCHAR * Key,const FString & ConfigFile,TArray<TPair<FString,FString>> & OutPairs)
```

AST · строки 127–134

```
129 Объявляет — TArray<FString> ConfigPairs;
130 Вызывает GConfig->GetArray(Section, Key, ConfigPairs, ConfigFile)
131 Вызывает OutPairs.Reserve(ConfigPairs.Num())
133 Вызывает ParseOnlineSubsystemConfigPairs(ConfigPairs, OutPairs)
```

<a id="sym-549577"></a>

## FOnlineSubsystemModule::ProcessConfigDefinedSubsystems

Plugins/Online/OnlineSubsystem/Source/Private/OnlineSubsystemModule.cpp, строка 136 · function

```
void FOnlineSubsystemModule::ProcessConfigDefinedSubsystems()
```

AST · строки 136–148

```
140 Объявляет — TArray<TPair<FString, FString>> ServicePairs;
141 Вызывает ReadOnlineSubsystemConfigPairs(TEXT("OnlineSubsystem"), TEXT("ConfigDefinedPlatformServices"), GEngineIni, ServicePairs)
143 Перебор — for (TPair<FString, FString>& ServicePair : ServicePairs)
145   Вызывает UE_LOGF(LogOnline, Verbose, "ConfigDefinedPlatformServices: Associating OnlineSubsystem %ls with identifier %ls", *ServicePair.Value, *ServicePair.Key)
146   Вызывает ConfigDefinedSubsystems.Add(MoveTemp(ServicePair.Key), FName(*ServicePair.Value))
```

<a id="sym-549578"></a>

## FOnlineSubsystemModule::ProcessConfigDefinedModuleRedirects

Plugins/Online/OnlineSubsystem/Source/Private/OnlineSubsystemModule.cpp, строка 150 · function

```
void FOnlineSubsystemModule::ProcessConfigDefinedModuleRedirects()
```

AST · строки 150–162

```
154 Объявляет — TArray<TPair<FString, FString>> RedirectPairs;
155 Вызывает ReadOnlineSubsystemConfigPairs(TEXT("OnlineSubsystem"), TEXT("ModuleRedirects"), GEngineIni, RedirectPairs)
157 Перебор — for (TPair<FString, FString>& RedirectPair : RedirectPairs)
159   Вызывает UE_LOGF(LogOnline, Verbose, "ProcessConfigDefinedModuleRedirects: Associating module %ls with OnlineSubsystem %ls", *RedirectPair.Value, *RedirectPair.Key)
160   Вызывает ModuleRedirects.Emplace(MoveTemp(RedirectPair.Key), FName(*RedirectPair.Value))
```

<a id="sym-549579"></a>

## FOnlineSubsystemModule::TryLoadSubsystemAndSetDefault

Plugins/Online/OnlineSubsystem/Source/Private/OnlineSubsystemModule.cpp, строка 164 · function

```
bool FOnlineSubsystemModule::TryLoadSubsystemAndSetDefault(FName SubsystemName)
```

AST · строки 164–203

```
167 Объявляет — bool bLoaded = false;
168 Объявляет — const FString SubsystemNameString = SubsystemName.ToString();
169 Если (IOnlineSubsystem::IsEnabled(SubsystemName))
171   Если (LoadSubsystemModule(SubsystemNameString, ModuleRedirects))
173     Если (OnlineFactories.Contains(SubsystemName))
175       Объявляет — IOnlineSubsystem* OnlineSubsystem = GetOnlineSubsystem(SubsystemName);
176       Если (OnlineSubsystem != nullptr)
178         Вызывает UE_LOG_ONLINE(Log, TEXT("TryLoadSubsystemAndSetDefault: Loaded subsystem for type [%s]"), *SubsystemNameString)
179         Записывает в DefaultPlatformService значение SubsystemName
180         Записывает в bLoaded значение true
182       Иначе
187     Иначе
189       Вызывает UE_LOG_ONLINE(Warning, TEXT("TryLoadSubsystemAndSetDefault: OnlineFactories does not contain [%s]"), *SubsystemNameString)
192   Иначе
194     Вызывает UE_LOG_ONLINE(Warning, TEXT("TryLoadSubsystemAndSetDefault: LoadSubsystemModule([%s]) failed"), *SubsystemNameString)
197 Иначе
199   Вызывает UE_LOG_ONLINE(Log, TEXT("TryLoadSubsystemAndSetDefault: [%s] disabled"), *SubsystemNameString)
202 Возвращает bLoaded
```

<a id="sym-549580"></a>

## FOnlineSubsystemModule::LoadDefaultSubsystem

Plugins/Online/OnlineSubsystem/Source/Private/OnlineSubsystemModule.cpp, строка 205 · function

```
void FOnlineSubsystemModule::LoadDefaultSubsystem()
```

AST · строки 205–227

```
207 Объявляет — FString InterfaceString;
208 Вызывает GConfig->GetString(TEXT("OnlineSubsystem"), TEXT("DefaultPlatformService"), InterfaceString, GEngineIni)
210 Объявляет — bool bHasLoadedModule = false;
211 Если (InterfaceString.Len() > 0)
213   Записывает в bHasLoadedModule значение TryLoadSubsystemAndSetDefault(FName(*InterfaceString))
217 Если (!bHasLoadedModule)
220   Записывает в bHasLoadedModule значение TryLoadSubsystemAndSetDefault(NULL_SUBSYSTEM)
223 Если (!bHasLoadedModule)
225   Вызывает UE_LOG_ONLINE(Log, TEXT("Failed to load any Online Subsystem Modules"))
```

<a id="sym-549581"></a>

## FOnlineSubsystemModule::ReloadDefaultSubsystem

Plugins/Online/OnlineSubsystem/Source/Private/OnlineSubsystemModule.cpp, строка 229 · function

```
void FOnlineSubsystemModule::ReloadDefaultSubsystem()
```

AST · строки 229–239

```
231 Если (IOnlineSubsystem* OSS = GetOnlineSubsystem(DefaultPlatformService))
233   Вызывает FOnlineSubsystemDelegates::OnDefaultOnlineSubsystemPreReloaded.Broadcast(OSS)
235 Вызывает DestroyOnlineSubsystem(DefaultPlatformService)
237 Вызывает InstanceNames.Empty()
238 Вызывает LoadDefaultSubsystem()
```

<a id="sym-549582"></a>

## FOnlineSubsystemModule::PreUnloadOnlineSubsystem

Plugins/Online/OnlineSubsystem/Source/Private/OnlineSubsystemModule.cpp, строка 241 · function

```
void FOnlineSubsystemModule::PreUnloadOnlineSubsystem()
```

AST · строки 241–249

```
244 Объявляет — UE::TScopeLock Lock(OnlineSubsystemsLock);
245 Цикл — for (TMap<FName, IOnlineSubsystemPtr>::TIterator It(OnlineSubsystems); It; ++It)
247   Вызывает It.Value()->PreUnload()
```

<a id="sym-549583"></a>

## FOnlineSubsystemModule::ShutdownOnlineSubsystem

Plugins/Online/OnlineSubsystem/Source/Private/OnlineSubsystemModule.cpp, строка 251 · function

```
void FOnlineSubsystemModule::ShutdownOnlineSubsystem()
```

AST · строки 251–279

```
253 Объявляет — FModuleManager& ModuleManager = FModuleManager::Get();
257 Объявляет — UE::TScopeLock Lock(OnlineSubsystemsLock);
258 Цикл — for (TMap<FName, IOnlineSubsystemPtr>::TIterator It(OnlineSubsystems); It; ++It)
260   Вызывает It.Value()->Shutdown()
262 Вызывает OnlineSubsystems.Empty()
266 Цикл — for (TMap<FName, IOnlineFactory*>::TIterator It(OnlineFactories); It; ++It)
268   Вызывает UE_LOG_ONLINE(Verbose, TEXT("Unloading online subsystem: %s"), *It.Key().ToString())
271   Объявляет — FName ModuleName = GetOnlineModuleName(It.Key().ToString(), ModuleRedirects);
273   Вызывает It.RemoveCurrent()
275   Объявляет — const bool bIsShutdown = true;
276   Вызывает ModuleManager.UnloadModule(ModuleName, bIsShutdown)
```

<a id="sym-549584"></a>

## FOnlineSubsystemModule::RegisterPlatformService

Plugins/Online/OnlineSubsystem/Source/Private/OnlineSubsystemModule.cpp, строка 281 · function

```
void FOnlineSubsystemModule::RegisterPlatformService(const FName FactoryName,IOnlineFactory * Factory)
```

AST · строки 281–287

```
283 Если (!OnlineFactories.Contains(FactoryName))
285   Вызывает OnlineFactories.Add(FactoryName, Factory)
```

<a id="sym-549585"></a>

## FOnlineSubsystemModule::UnregisterPlatformService

Plugins/Online/OnlineSubsystem/Source/Private/OnlineSubsystemModule.cpp, строка 289 · function

```
void FOnlineSubsystemModule::UnregisterPlatformService(const FName FactoryName)
```

AST · строки 289–295

```
291 Если (OnlineFactories.Contains(FactoryName))
293   Вызывает OnlineFactories.Remove(FactoryName)
```

<a id="sym-549586"></a>

## FOnlineSubsystemModule::EnumerateOnlineSubsystems

Plugins/Online/OnlineSubsystem/Source/Private/OnlineSubsystemModule.cpp, строка 297 · function

```
void FOnlineSubsystemModule::EnumerateOnlineSubsystems(FEnumerateOnlineSubsystemCb & EnumCb)
```

AST · строки 297–307

```
299 Объявляет — UE::TScopeLock Lock(OnlineSubsystemsLock);
300 Перебор — for (TPair<FName, IOnlineSubsystemPtr>& OnlineSubsystem : OnlineSubsystems)
302   Если (OnlineSubsystem.Value.IsValid())
304     Вызывает EnumCb(OnlineSubsystem.Value.Get())
```

<a id="sym-549587"></a>

## FOnlineSubsystemModule::ParseOnlineSubsystemName

Plugins/Online/OnlineSubsystem/Source/Private/OnlineSubsystemModule.cpp, строка 309 · function

```
FName FOnlineSubsystemModule::ParseOnlineSubsystemName(const FName & FullName,FName & SubsystemName,FName & InstanceName) const
```

AST · строки 309–352

```
311 Объявляет — FInstanceNameEntry* Entry = InstanceNames.Find(FullName);
312 Если (Entry)
314   Записывает в SubsystemName значение Entry->SubsystemName
315   Записывает в InstanceName значение Entry->InstanceName
317 Иначе
319   Записывает в SubsystemName значение DefaultPlatformService
320   Записывает в InstanceName значение FOnlineSubsystemImpl::DefaultInstanceName
322   Если (!FullName.IsNone())
324     Объявляет — FString FullNameStr = FullName.ToString();
326     Объявляет — int32 DelimIdx = INDEX_NONE;
327     Объявляет — static const TCHAR InstanceDelim = ':';
328     Если (FullNameStr.FindChar(InstanceDelim, DelimIdx))
330       Если (DelimIdx > 0)
332         Записывает в SubsystemName значение FName(*FullNameStr.Left(DelimIdx))
335       Если ((DelimIdx + 1) < FullNameStr.Len())
337         Записывает в InstanceName значение FName(*FullNameStr.RightChop(DelimIdx + 1))
340     Иначе
342       Записывает в SubsystemName значение FName(*FullNameStr)
346   Записывает в Entry значение &InstanceNames.Add(FullName)
347   Записывает в Entry->SubsystemName значение SubsystemName
348   Записывает в Entry->InstanceName значение InstanceName
349   Записывает в Entry->FullPath значение FName(*FString::Printf(TEXT("%s:%s"), *SubsystemName.ToString(), *InstanceName.ToString()))
351 Возвращает Entry->FullPath
```

<a id="sym-549588"></a>

## __anon2aca17620211::FindExistingSubsystem

Plugins/Online/OnlineSubsystem/Source/Private/OnlineSubsystemModule.cpp, строка 356 · function

```
IOnlineSubsystemPtr __anon2aca17620211::FindExistingSubsystem(const TMap<FName,IOnlineSubsystemPtr> & OnlineSubsystems,const FName & KeyName)
```

AST · строки 356–364

```
358 Объявляет — IOnlineSubsystemPtr Result;
359 Если (const IOnlineSubsystemPtr* ExistingOnlineSubsystem = OnlineSubsystems.Find(KeyName))
361   Записывает в Result значение *ExistingOnlineSubsystem
363 Возвращает Result
```

<a id="sym-549589"></a>

## __anon2aca17620211::FindOrLoadOnlineFactory

Plugins/Online/OnlineSubsystem/Source/Private/OnlineSubsystemModule.cpp, строка 366 · function

```
IOnlineFactory * __anon2aca17620211::FindOrLoadOnlineFactory(const TMap<FName,IOnlineFactory * > & OnlineFactories,const TMap<FString,FName> & ModuleRedirects,const FName & SubsystemName)
```

AST · строки 366–379

```
368 Объявляет — IOnlineFactory* const * ExistingFactory = OnlineFactories.Find(SubsystemName);
369 Если (ExistingFactory == nullptr)
372   Если (LoadSubsystemModule(SubsystemName.ToString(), ModuleRedirects))
375     Записывает в ExistingFactory значение OnlineFactories.Find(SubsystemName)
378 Возвращает ExistingFactory ? *ExistingFactory : nullptr
```

<a id="sym-549590"></a>

## FOnlineSubsystemModule::GetOnlineSubsystem

Plugins/Online/OnlineSubsystem/Source/Private/OnlineSubsystemModule.cpp, строка 382 · function

```
IOnlineSubsystem * FOnlineSubsystemModule::GetOnlineSubsystem(const FName InSubsystemName)
```

AST · строки 382–429

```
384 Объявляет — FName SubsystemName, InstanceName;
385 Объявляет — FName KeyName = ParseOnlineSubsystemName(InSubsystemName, SubsystemName, InstanceName);
387 Объявляет — IOnlineSubsystemPtr OnlineSubsystem;
388 Если (!SubsystemName.IsNone())
390   Объявляет — bool bWasNewlyCreated = false;
392   Объявляет — UE::TScopeLock Lock(OnlineSubsystemsLock);
393   Записывает в OnlineSubsystem значение FindExistingSubsystem(OnlineSubsystems, KeyName)
394   Если (!OnlineSubsystem)
396     Если (IOnlineSubsystem::IsEnabled(SubsystemName))
398       Объявляет — IOnlineFactory* OSSFactory = FindOrLoadOnlineFactory(OnlineFactories, ModuleRedirects, SubsystemName);
399       Если (OSSFactory != nullptr)
401         Записывает в OnlineSubsystem значение OSSFactory->CreateSubsystem(InstanceName)
402         Если (OnlineSubsystem.IsValid())
404           Вызывает UE_LOG_ONLINE(Log, TEXT("Created online subsystem instance for: %s"), *InSubsystemName.ToString())
406           Вызывает OnlineSubsystems.Add(KeyName, OnlineSubsystem)
407           Записывает в bWasNewlyCreated значение true
409         Иначе
411           Объявляет — const bool bNotedPreviously = OnlineSubsystemFailureNotes.Contains(KeyName);
412           Если (!bNotedPreviously)
414             Вызывает UE_LOG_ONLINE(Log, TEXT("Unable to create OnlineSubsystem instance %s"), (InstanceName == FOnlineSubsystemImpl::DefaultInstanceName) ? *SubsystemName.ToString() : *KeyName.ToString())
415             Вызывает OnlineSubsystemFailureNotes.Add(KeyName)
422   Если (bWasNewlyCreated)
424     Вызывает FOnlineSubsystemDelegates::OnOnlineSubsystemCreated.Broadcast(OnlineSubsystem.Get())
428 Возвращает OnlineSubsystem.Get()
```

<a id="sym-549591"></a>

## FOnlineSubsystemModule::GetNativeSubsystem

Plugins/Online/OnlineSubsystem/Source/Private/OnlineSubsystemModule.cpp, строка 431 · function

```
IOnlineSubsystem * FOnlineSubsystemModule::GetNativeSubsystem(bool bAutoLoad)
```

AST · строки 431–441

```
433 Если (!NativePlatformService.IsNone())
435   Если (bAutoLoad || IOnlineSubsystem::IsLoaded(NativePlatformService))
437     Возвращает IOnlineSubsystem::Get(NativePlatformService)
440 Возвращает nullptr
```

<a id="sym-549592"></a>

## FOnlineSubsystemModule::GetSubsystemByConfig

Plugins/Online/OnlineSubsystem/Source/Private/OnlineSubsystemModule.cpp, строка 443 · function

```
IOnlineSubsystem * FOnlineSubsystemModule::GetSubsystemByConfig(const FString & ConfigString,bool bAutoLoad)
```

AST · строки 443–455

```
445 Объявляет — const FName* const CachedConfig = ConfigDefinedSubsystems.Find(ConfigString);
446 Если (CachedConfig && !CachedConfig->IsNone())
448   Если (bAutoLoad || IOnlineSubsystem::IsLoaded(*CachedConfig))
450     Возвращает IOnlineSubsystem::Get(*CachedConfig)
454 Возвращает nullptr
```

<a id="sym-549593"></a>

## FOnlineSubsystemModule::DestroyOnlineSubsystem

Plugins/Online/OnlineSubsystem/Source/Private/OnlineSubsystemModule.cpp, строка 458 · function

```
void FOnlineSubsystemModule::DestroyOnlineSubsystem(const FName InSubsystemName)
```

AST · строки 458–480

```
460 Объявляет — FName SubsystemName, InstanceName;
461 Объявляет — FName KeyName = ParseOnlineSubsystemName(InSubsystemName, SubsystemName, InstanceName);
463 Если (!SubsystemName.IsNone())
465   Объявляет — IOnlineSubsystemPtr OnlineSubsystem;
467   Объявляет — UE::TScopeLock Lock(OnlineSubsystemsLock);
468   Вызывает OnlineSubsystems.RemoveAndCopyValue(KeyName, OnlineSubsystem)
470   Если (OnlineSubsystem.IsValid())
472     Вызывает OnlineSubsystem->Shutdown()
473     Вызывает OnlineSubsystemFailureNotes.Remove(KeyName)
475   Иначе
477     Вызывает UE_LOG_ONLINE(Warning, TEXT("OnlineSubsystem instance %s not found, unable to destroy."), *KeyName.ToString())
```

<a id="sym-549594"></a>

## FOnlineSubsystemModule::DoesInstanceExist

Plugins/Online/OnlineSubsystem/Source/Private/OnlineSubsystemModule.cpp, строка 482 · function

```
bool FOnlineSubsystemModule::DoesInstanceExist(const FName InSubsystemName) const
```

AST · строки 482–497

```
484 Объявляет — FName SubsystemName, InstanceName;
485 Объявляет — const FName KeyName = ParseOnlineSubsystemName(InSubsystemName, SubsystemName, InstanceName);
486 Если (!SubsystemName.IsNone())
488   Объявляет — IOnlineSubsystemPtr OnlineSubsystem;
490   Объявляет — UE::TScopeLock Lock(OnlineSubsystemsLock);
491   Записывает в OnlineSubsystem значение FindExistingSubsystem(OnlineSubsystems, KeyName)
493   Возвращает OnlineSubsystem.IsValid()
496 Возвращает false
```

<a id="sym-549595"></a>

## FOnlineSubsystemModule::IsOnlineSubsystemLoaded

Plugins/Online/OnlineSubsystem/Source/Private/OnlineSubsystemModule.cpp, строка 499 · function

```
bool FOnlineSubsystemModule::IsOnlineSubsystemLoaded(const FName InSubsystemName) const
```

AST · строки 499–514

```
501 Объявляет — bool bIsLoaded = false;
503 Объявляет — FName SubsystemName, InstanceName;
504 Вызывает ParseOnlineSubsystemName(InSubsystemName, SubsystemName, InstanceName)
506 Если (!SubsystemName.IsNone())
508   Если (FModuleManager::Get().IsModuleLoaded(GetOnlineModuleName(SubsystemName.ToString(), ModuleRedirects)))
510     Записывает в bIsLoaded значение true
513 Возвращает bIsLoaded
```

<a id="sym-549596"></a>

## EOnlineEnvironment::ToString

Plugins/Online/OnlineSubsystem/Source/Private/OnlineSubsystemTypes.cpp, строка 9 · function

```
const TCHAR * EOnlineEnvironment::ToString(EOnlineEnvironment::Type EnvironmentType)
```

AST · строки 9–18

```
11 Выбор ветви — switch (EnvironmentType)
13   Ветка Development
13     Возвращает TEXT("Development")
14   Ветка Certification
14     Возвращает TEXT("Certification")
15   Ветка Production
15     Возвращает TEXT("Production")
16   Ветка Unknown
16   Ветка default
16     Возвращает TEXT("Unknown")
17 Операция — ;
```

<a id="sym-549597"></a>

## ELoginStatus::ToString

Plugins/Online/OnlineSubsystem/Source/Private/OnlineSubsystemTypes.cpp, строка 23 · function

```
const TCHAR * ELoginStatus::ToString(ELoginStatus::Type EnumVal)
```

AST · строки 23–41

```
25 Выбор ветви — switch (EnumVal)
27   Ветка NotLoggedIn
29     Возвращает TEXT("NotLoggedIn")
31   Ветка UsingLocalProfile
33     Возвращает TEXT("UsingLocalProfile")
35   Ветка LoggedIn
37     Возвращает TEXT("LoggedIn")
40 Возвращает TEXT("")
```

<a id="sym-549598"></a>

## EOnlineServerConnectionStatus::ToString

Plugins/Online/OnlineSubsystem/Source/Private/OnlineSubsystemTypes.cpp, строка 46 · function

```
const TCHAR * EOnlineServerConnectionStatus::ToString(EOnlineServerConnectionStatus::Type EnumVal)
```

AST · строки 46–103

```
48 Выбор ветви — switch (EnumVal)
50   Ветка Normal
52     Возвращает TEXT("Normal")
54   Ветка NotConnected
56     Возвращает TEXT("NotConnected")
58   Ветка Connected
60     Возвращает TEXT("Connected")
62   Ветка ConnectionDropped
64     Возвращает TEXT("ConnectionDropped")
66   Ветка NoNetworkConnection
68     Возвращает TEXT("NoNetworkConnection")
70   Ветка ServiceUnavailable
72     Возвращает TEXT("ServiceUnavailable")
74   Ветка UpdateRequired
76     Возвращает TEXT("UpdateRequired")
78   Ветка ServersTooBusy
80     Возвращает TEXT("ServersTooBusy")
82   Ветка DuplicateLoginDetected
84     Возвращает TEXT("DuplicateLoginDetected")
86   Ветка InvalidUser
88     Возвращает TEXT("InvalidUser")
90   Ветка NotAuthorized
92     Возвращает TEXT("NotAuthorized")
94   Ветка InvalidSession
96     Возвращает TEXT("InvalidSession")
98   Ветка default
100     Возвращает TEXT("Unknown")
```

<a id="sym-549599"></a>

## EFeaturePrivilegeLevel::ToString

Plugins/Online/OnlineSubsystem/Source/Private/OnlineSubsystemTypes.cpp, строка 108 · function

```
const TCHAR * EFeaturePrivilegeLevel::ToString(EFeaturePrivilegeLevel::Type EnumVal)
```

AST · строки 108–130

```
110 Выбор ветви — switch (EnumVal)
112   Ветка Undefined
114     Возвращает TEXT("Undefined")
116   Ветка Disabled
118     Возвращает TEXT("Disabled")
120   Ветка EnabledFriendsOnly
122     Возвращает TEXT("EnabledFriendsOnly")
124   Ветка Enabled
126     Возвращает TEXT("Enabled")
129 Возвращает TEXT("")
```

<a id="sym-549600"></a>

## EOnlineAsyncTaskState::ToString

Plugins/Online/OnlineSubsystem/Source/Private/OnlineSubsystemTypes.cpp, строка 135 · function

```
const TCHAR * EOnlineAsyncTaskState::ToString(EOnlineAsyncTaskState::Type EnumVal)
```

AST · строки 135–157

```
137 Выбор ветви — switch (EnumVal)
139   Ветка NotStarted
141     Возвращает TEXT("NotStarted")
143   Ветка InProgress
145     Возвращает TEXT("InProgress")
147   Ветка Done
149     Возвращает TEXT("Done")
151   Ветка Failed
153     Возвращает TEXT("Failed")
156 Возвращает TEXT("")
```

<a id="sym-549601"></a>

## EOnlineFriendState::ToString

Plugins/Online/OnlineSubsystem/Source/Private/OnlineSubsystemTypes.cpp, строка 162 · function

```
const TCHAR * EOnlineFriendState::ToString(EOnlineFriendState::Type EnumVal)
```

AST · строки 162–184

```
164 Выбор ветви — switch (EnumVal)
166   Ветка Offline
168     Возвращает TEXT("Offline")
170   Ветка Online
172     Возвращает TEXT("Online")
174   Ветка Away
176     Возвращает TEXT("Away")
178   Ветка Busy
180     Возвращает TEXT("Busy")
183 Возвращает TEXT("")
```

<a id="sym-549602"></a>

## ELeaderboardSort::ToString

Plugins/Online/OnlineSubsystem/Source/Private/OnlineSubsystemTypes.cpp, строка 189 · function

```
const TCHAR * ELeaderboardSort::ToString(ELeaderboardSort::Type EnumVal)
```

AST · строки 189–207

```
191 Выбор ветви — switch (EnumVal)
193   Ветка None
195     Возвращает TEXT("None")
197   Ветка Ascending
199     Возвращает TEXT("Ascending")
201   Ветка Descending
203     Возвращает TEXT("Descending")
206 Возвращает TEXT("")
```

<a id="sym-549603"></a>

## ELeaderboardFormat::ToString

Plugins/Online/OnlineSubsystem/Source/Private/OnlineSubsystemTypes.cpp, строка 212 · function

```
const TCHAR * ELeaderboardFormat::ToString(ELeaderboardFormat::Type EnumVal)
```

AST · строки 212–230

```
214 Выбор ветви — switch (EnumVal)
216   Ветка Number
218     Возвращает TEXT("Number")
220   Ветка Seconds
222     Возвращает TEXT("Seconds")
224   Ветка Milliseconds
226     Возвращает TEXT("Milliseconds")
229 Возвращает TEXT("")
```

<a id="sym-549604"></a>

## ELeaderboardUpdateMethod::ToString

Plugins/Online/OnlineSubsystem/Source/Private/OnlineSubsystemTypes.cpp, строка 235 · function

```
const TCHAR * ELeaderboardUpdateMethod::ToString(ELeaderboardUpdateMethod::Type EnumVal)
```

AST · строки 235–249

```
237 Выбор ветви — switch (EnumVal)
239   Ветка KeepBest
241     Возвращает TEXT("KeepBest")
243   Ветка Force
245     Возвращает TEXT("Force")
248 Возвращает TEXT("")
```

<a id="sym-549605"></a>

## EOnlineSessionState::ToString

Plugins/Online/OnlineSubsystem/Source/Private/OnlineSubsystemTypes.cpp, строка 254 · function

```
const TCHAR * EOnlineSessionState::ToString(EOnlineSessionState::Type EnumVal)
```

AST · строки 254–293

```
256 Выбор ветви — switch (EnumVal)
259   Ветка NoSession
261     Возвращает TEXT("NoSession")
263   Ветка Creating
265     Возвращает TEXT("Creating")
267   Ветка Pending
269     Возвращает TEXT("Pending")
271   Ветка Starting
273     Возвращает TEXT("Starting")
275   Ветка InProgress
277     Возвращает TEXT("InProgress")
279   Ветка Ending
281     Возвращает TEXT("Ending")
283   Ветка Ended
285     Возвращает TEXT("Ended")
287   Ветка Destroying
289     Возвращает TEXT("Destroying")
292 Возвращает TEXT("")
```

<a id="sym-549606"></a>

## EOnlineDataAdvertisementType::ToString

Plugins/Online/OnlineSubsystem/Source/Private/OnlineSubsystemTypes.cpp, строка 298 · function

```
const TCHAR * EOnlineDataAdvertisementType::ToString(EOnlineDataAdvertisementType::Type EnumVal)
```

AST · строки 298–320

```
300 Выбор ветви — switch (EnumVal)
302   Ветка DontAdvertise
304     Возвращает TEXT("DontAdvertise")
306   Ветка ViaPingOnly
308     Возвращает TEXT("ViaPingOnly")
310   Ветка ViaOnlineService
312     Возвращает TEXT("OnlineService")
314   Ветка ViaOnlineServiceAndPing
316     Возвращает TEXT("OnlineServiceAndPing")
319 Возвращает TEXT("")
```

<a id="sym-549607"></a>

## EOnlineComparisonOp::ToString

Plugins/Online/OnlineSubsystem/Source/Private/OnlineSubsystemTypes.cpp, строка 325 · function

```
const TCHAR * EOnlineComparisonOp::ToString(EOnlineComparisonOp::Type EnumVal)
```

AST · строки 325–367

```
327 Выбор ветви — switch (EnumVal)
329   Ветка Equals
331     Возвращает TEXT("Equals")
333   Ветка NotEquals
335     Возвращает TEXT("NotEquals")
337   Ветка GreaterThan
339     Возвращает TEXT("GreaterThan")
341   Ветка GreaterThanEquals
343     Возвращает TEXT("GreaterThanEquals")
345   Ветка LessThan
347     Возвращает TEXT("LessThan")
349   Ветка LessThanEquals
351     Возвращает TEXT("LessThanEquals")
353   Ветка Near
355     Возвращает TEXT("Near")
357   Ветка In
359     Возвращает TEXT("In")
361   Ветка NotIn
363     Возвращает TEXT("NotIn")
366 Возвращает TEXT("")
```

<a id="sym-549608"></a>

## EOnlineCachedResult::ToString

Plugins/Online/OnlineSubsystem/Source/Private/OnlineSubsystemTypes.cpp, строка 372 · function

```
const TCHAR * EOnlineCachedResult::ToString(EOnlineCachedResult::Type EnumVal)
```

AST · строки 372–386

```
374 Выбор ветви — switch (EnumVal)
376   Ветка Success
378     Возвращает TEXT("Success")
380   Ветка NotFound
382     Возвращает TEXT("NotFound")
385 Возвращает TEXT("")
```

<a id="sym-549609"></a>

## LexToString

Plugins/Online/OnlineSubsystem/Source/Private/OnlineSubsystemTypes.cpp, строка 389 · function

```
const TCHAR * LexToString(EFriendInvitePolicy EnumVal)
```

AST · строки 389–398

```
391 Выбор ветви — switch (EnumVal)
393   Ветка EFriendInvitePolicy::Public
393     Возвращает TEXT("PUBLIC")
394   Ветка EFriendInvitePolicy::Friends_of_Friends
394     Возвращает TEXT("FRIENDS_OF_FRIENDS")
395   Ветка EFriendInvitePolicy::Private
395     Возвращает TEXT("PRIVATE")
396   Ветка default
396     Возвращает TEXT("Invalid")
```

<a id="sym-549610"></a>

## LexFromString

Plugins/Online/OnlineSubsystem/Source/Private/OnlineSubsystemTypes.cpp, строка 400 · function

```
void LexFromString(EFriendInvitePolicy & Value,const TCHAR * String)
```

AST · строки 400–418

```
402 Если (FCString::Stricmp(String, TEXT("PUBLIC")) == 0)
404   Записывает в Value значение EFriendInvitePolicy::Public
406 Иначе
406   Если (FCString::Stricmp(String, TEXT("FRIENDS_OF_FRIENDS")) == 0)
408     Записывает в Value значение EFriendInvitePolicy::Friends_of_Friends
410   Иначе
410     Если (FCString::Stricmp(String, TEXT("PRIVATE")) == 0)
412       Записывает в Value значение EFriendInvitePolicy::Private
414     Иначе
416       Записывает в Value значение EFriendInvitePolicy::InvalidOrMax
```

<a id="sym-549611"></a>

## IOnlinePlatformData::Compare

Plugins/Online/OnlineSubsystem/Source/Private/OnlineSubsystemTypes.cpp, строка 420 · function

```
bool IOnlinePlatformData::Compare(const IOnlinePlatformData & Other) const
```

AST · строки 420–424

```
422 Возвращает (GetSize() == Other.GetSize()) && (FMemory::Memcmp(GetBytes(), Other.GetBytes(), GetSize()) == 0)
```

<a id="sym-549612"></a>

## EInviteStatus::ToString

Plugins/Online/OnlineSubsystem/Source/Private/OnlineSubsystemTypes.cpp, строка 428 · function

```
const TCHAR * EInviteStatus::ToString(EInviteStatus::Type EnumVal)
```

AST · строки 428–458

```
430 Выбор ветви — switch (EnumVal)
432   Ветка Unknown
434     Возвращает TEXT("Unknown")
436   Ветка Accepted
438     Возвращает TEXT("Accepted")
440   Ветка PendingInbound
442     Возвращает TEXT("PendingInbound")
444   Ветка PendingOutbound
446     Возвращает TEXT("PendingOutbound")
448   Ветка Blocked
450     Возвращает TEXT("Blocked")
452   Ветка Suggested
454     Возвращает TEXT("Suggested")
457 Возвращает TEXT("")
```

<a id="sym-549613"></a>

## ToString

Plugins/Online/OnlineSubsystem/Source/Private/OnlineSubsystemTypes.cpp, строка 461 · function

```
const TCHAR * ToString(EOnlineSharingCategory CategoryType)
```

AST · строки 461–511

```
463 Выбор ветви — switch (CategoryType)
465   Ветка EOnlineSharingCategory::None
467     Возвращает TEXT("Category undefined")
469   Ветка EOnlineSharingCategory::ReadPosts
471     Возвращает TEXT("ReadPosts")
473   Ветка EOnlineSharingCategory::Friends
475     Возвращает TEXT("Friends")
477   Ветка EOnlineSharingCategory::Mailbox
479     Возвращает TEXT("Mailbox")
481   Ветка EOnlineSharingCategory::OnlineStatus
483     Возвращает TEXT("Online Status")
485   Ветка EOnlineSharingCategory::ProfileInfo
487     Возвращает TEXT("Profile Information")
489   Ветка EOnlineSharingCategory::LocationInfo
491     Возвращает TEXT("Location Information")
493   Ветка EOnlineSharingCategory::SubmitPosts
495     Возвращает TEXT("SubmitPosts")
497   Ветка EOnlineSharingCategory::ManageFriends
499     Возвращает TEXT("ManageFriends")
501   Ветка EOnlineSharingCategory::AccountAdmin
503     Возвращает TEXT("Account Admin")
505   Ветка EOnlineSharingCategory::Events
507     Возвращает TEXT("Events")
510 Возвращает TEXT("")
```

<a id="sym-549614"></a>

## ToString

Plugins/Online/OnlineSubsystem/Source/Private/OnlineSubsystemTypes.cpp, строка 513 · function

```
const TCHAR * ToString(EOnlineStatusUpdatePrivacy PrivacyType)
```

AST · строки 513–525

```
515 Выбор ветви — switch (PrivacyType)
517   Ветка EOnlineStatusUpdatePrivacy::OnlyMe
518     Возвращает TEXT("Only Me")
519   Ветка EOnlineStatusUpdatePrivacy::OnlyFriends
520     Возвращает TEXT("Only Friends")
521   Ветка EOnlineStatusUpdatePrivacy::Everyone
522     Возвращает TEXT("Everyone")
524 Возвращает TEXT("")
```

<a id="sym-549615"></a>

## GetTypeHash

Plugins/Online/OnlineSubsystem/Source/Private/OnlineSubsystemTypes.cpp, строка 527 · function

```
uint32 GetTypeHash(const FOnlinePartyId & Value)
```

AST · строки 527–530

```
529 Возвращает CityHash32(reinterpret_cast<const char*>(Value.GetBytes()), Value.GetSize())
```

<a id="sym-549616"></a>

## ParseOnlineSubsystemConfigPairs

Plugins/Online/OnlineSubsystem/Source/Private/OnlineSubsystemTypes.cpp, строка 532 · function

```
void ParseOnlineSubsystemConfigPairs(TArrayView<const FString> InEntries,TArray<TPair<FString,FString>> & OutPairs)
```

AST · строки 532–557

```
534 Вызывает OutPairs.Reserve(InEntries.Num())
536 Перебор — for (const FString& Entry : InEntries)
538   Объявляет — FString TrimmedConfigEntry = Entry.TrimStartAndEnd();
539   Объявляет — FString KeyString;
540   Объявляет — FString ValueString;
542   Если (TrimmedConfigEntry.Left(1) == TEXT("("))
544     Вызывает TrimmedConfigEntry.RightChopInline(1, EAllowShrinking::No)
546   Если (TrimmedConfigEntry.Right(1) == TEXT(")"))
548     Вызывает TrimmedConfigEntry.LeftChopInline(1, EAllowShrinking::No)
550   Если (TrimmedConfigEntry.Split(TEXT("="), &KeyString, &ValueString, ESearchCase::CaseSensitive))
552     Вызывает KeyString.TrimStartAndEndInline()
553     Вызывает ValueString.TrimStartAndEndInline()
555   Вызывает OutPairs.Emplace(MoveTemp(KeyString), MoveTemp(ValueString))
```

<a id="sym-549617"></a>

## __anon0e8856060111::GetModularFeatureName

Plugins/Online/OnlineSubsystem/Source/Private/OnlineTracingInterface.cpp, строка 8 · function

```
FName __anon0e8856060111::GetModularFeatureName()
```

AST · строки 8–12

```
10 Объявляет — static FName FeatureName = FName(TEXT("OnlineTracing"));
11 Возвращает FeatureName
```

<a id="sym-549618"></a>

## IOnlineTracing::GetTracingHelper

Plugins/Online/OnlineSubsystem/Source/Private/OnlineTracingInterface.cpp, строка 20 · function

```
IOnlineTracing * IOnlineTracing::GetTracingHelper()
```

AST · строки 20–27

```
22 Если (IModularFeatures::Get().IsModularFeatureAvailable(GetModularFeatureName()))
24   Возвращает &IModularFeatures::Get().GetModularFeature<IOnlineTracing>(GetModularFeatureName())
26 Возвращает nullptr
```

<a id="sym-549619"></a>

## IOnlineTracing::StartContext

Plugins/Online/OnlineSubsystem/Source/Private/OnlineTracingInterface.cpp, строка 29 · function

```
void IOnlineTracing::StartContext(FName ContextName)
```

AST · строки 29–35

```
31 Если (IOnlineTracing* OnlineTracingSingleton = GetTracingHelper())
33   Вызывает OnlineTracingSingleton->StartContextImpl(ContextName)
```

<a id="sym-549620"></a>

## IOnlineTracing::EndContext

Plugins/Online/OnlineSubsystem/Source/Private/OnlineTracingInterface.cpp, строка 37 · function

```
void IOnlineTracing::EndContext(FName ContextName)
```

AST · строки 37–43

```
39 Если (IOnlineTracing* OnlineTracingSingleton = GetTracingHelper())
41   Вызывает OnlineTracingSingleton->EndContextImpl(ContextName)
```

<a id="sym-549621"></a>

## IOnlineUserCloud::IOnlineUserCloud

Plugins/Online/OnlineSubsystem/Source/Private/OnlineUserCloudInterface.cpp, строка 6 · prototype

```
PRAGMA_DISABLE_DEPRECATION_WARNINGS IOnlineUserCloud::IOnlineUserCloud()
```

Явное объявление · строки 6–6

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-549622"></a>

## IOnlineUserCloud::~IOnlineUserCloud

Plugins/Online/OnlineSubsystem/Source/Private/OnlineUserCloudInterface.cpp, строка 7 · prototype

```
IOnlineUserCloud::~IOnlineUserCloud()
```

Явное объявление · строки 7–7

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-549623"></a>

## UTurnBasedMatchInterface::UTurnBasedMatchInterface

Plugins/Online/OnlineSubsystem/Source/Private/TurnBasedMatchInterface.cpp, строка 7 · function

```
UTurnBasedMatchInterface::UTurnBasedMatchInterface(const FObjectInitializer & ObjectInitializer)
```

AST · строки 7–10

```
8 Инициализирует — : Super(ObjectInitializer)
9 Пустое тело функции.
```

<a id="sym-549624"></a>

## FBlockedQueryResult::FBlockedQueryResult

Plugins/Online/OnlineSubsystem/Source/Public/Interfaces/IMessageSanitizerInterface.h, строка 9 · function

```
FBlockedQueryResult::FBlockedQueryResult(bool InIsBlocked=false,bool InIsBlockedNonFriends=false,const FString & InUserId=FString ())
```

AST · строки 9–13

```
10 Инициализирует — : bIsBlocked(InIsBlocked) , bIsBlockedNonFriends(InIsBlockedNonFriends) , UserId(InUserId)
13 Пустое тело функции.
```

<a id="sym-549625"></a>

## DECLARE_DELEGATE_TwoParams

Plugins/Online/OnlineSubsystem/Source/Public/Interfaces/IMessageSanitizerInterface.h, строка 23 · prototype

```
DECLARE_DELEGATE_TwoParams(FOnMessageProcessed,bool,const FString &)
```

Явное объявление · строки 23–23

```
Объявляет одноадресный делегат. Аргументы объявления — (FOnMessageProcessed,bool,const FString &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:57  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void(Param1Type, Param2Type))
```

<a id="sym-549626"></a>

## DECLARE_DELEGATE_TwoParams

Plugins/Online/OnlineSubsystem/Source/Public/Interfaces/IMessageSanitizerInterface.h, строка 24 · prototype

```
DECLARE_DELEGATE_TwoParams(FOnMessageArrayProcessed,bool,const TArray<FString> &)
```

Явное объявление · строки 24–24

```
Объявляет одноадресный делегат. Аргументы объявления — (FOnMessageArrayProcessed,bool,const TArray<FString> &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:57  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void(Param1Type, Param2Type))
```

<a id="sym-549627"></a>

## DECLARE_DELEGATE_OneParam

Plugins/Online/OnlineSubsystem/Source/Public/Interfaces/IMessageSanitizerInterface.h, строка 25 · prototype

```
DECLARE_DELEGATE_OneParam(FOnQueryUserBlockedResponse,const FBlockedQueryResult &)
```

Явное объявление · строки 25–25

```
Объявляет одноадресный делегат. Аргументы объявления — (FOnQueryUserBlockedResponse,const FBlockedQueryResult &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:48  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-549628"></a>

## IMessageSanitizer::IMessageSanitizer

Plugins/Online/OnlineSubsystem/Source/Public/Interfaces/IMessageSanitizerInterface.h, строка 30 · function

```
IMessageSanitizer::IMessageSanitizer()
```

AST · строки 30–30

```
30 Пустое тело функции.
```

<a id="sym-549629"></a>

## IMessageSanitizer::~IMessageSanitizer

Plugins/Online/OnlineSubsystem/Source/Public/Interfaces/IMessageSanitizerInterface.h, строка 33 · prototype

```
IMessageSanitizer::~IMessageSanitizer()
```

Явное объявление · строки 33–33

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-549630"></a>

## IMessageSanitizer::SanitizeDisplayName

Plugins/Online/OnlineSubsystem/Source/Public/Interfaces/IMessageSanitizerInterface.h, строка 34 · prototype

```
void IMessageSanitizer::SanitizeDisplayName(const FString & DisplayName,const FOnMessageProcessed & CompletionDelegate)
```

Явное объявление · строки 34–34

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-549631"></a>

## IMessageSanitizer::SanitizeDisplayNames

Plugins/Online/OnlineSubsystem/Source/Public/Interfaces/IMessageSanitizerInterface.h, строка 35 · prototype

```
void IMessageSanitizer::SanitizeDisplayNames(const TArray<FString> & DisplayNames,const FOnMessageArrayProcessed & CompletionDelegate)
```

Явное объявление · строки 35–35

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-549632"></a>

## IMessageSanitizer::QueryBlockedUser

Plugins/Online/OnlineSubsystem/Source/Public/Interfaces/IMessageSanitizerInterface.h, строка 45 · prototype

```
void IMessageSanitizer::QueryBlockedUser(int32 LocalUserNum,const FString & FromUserId,const FString & FromPlatform,const FOnQueryUserBlockedResponse & CompletionDelegate)
```

Явное объявление · строки 45–45

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-549633"></a>

## IMessageSanitizer::ResetBlockedUserCache

Plugins/Online/OnlineSubsystem/Source/Public/Interfaces/IMessageSanitizerInterface.h, строка 48 · prototype

```
void IMessageSanitizer::ResetBlockedUserCache()
```

Явное объявление · строки 48–48

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-549634"></a>

## FVoiceChatRoomEntered::FVoiceChatRoomEntered

Plugins/Online/OnlineSubsystem/Source/Public/Interfaces/IVoiceChatRoom.h, строка 21 · function

```
FVoiceChatRoomEntered::FVoiceChatRoomEntered(VoiceChatRoomId InRoomId)
```

AST · строки 21–23

```
22 Инициализирует — : RoomId(InRoomId)
23 Пустое тело функции.
```

<a id="sym-549635"></a>

## FVoiceChatRoomEntered::FVoiceChatRoomEntered

Plugins/Online/OnlineSubsystem/Source/Public/Interfaces/IVoiceChatRoom.h, строка 24 · prototype

```
FVoiceChatRoomEntered::FVoiceChatRoomEntered()
```

Явное объявление · строки 24–24

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-549636"></a>

## FVoiceChatRoomEntered::~FVoiceChatRoomEntered

Plugins/Online/OnlineSubsystem/Source/Public/Interfaces/IVoiceChatRoom.h, строка 25 · prototype

```
FVoiceChatRoomEntered::~FVoiceChatRoomEntered()
```

Явное объявление · строки 25–25

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-549637"></a>

## FVoiceChatRoomExited::FVoiceChatRoomExited

Plugins/Online/OnlineSubsystem/Source/Public/Interfaces/IVoiceChatRoom.h, строка 38 · function

```
FVoiceChatRoomExited::FVoiceChatRoomExited(VoiceChatRoomId InRoomId)
```

AST · строки 38–40

```
39 Инициализирует — : RoomId(InRoomId)
40 Пустое тело функции.
```

<a id="sym-549638"></a>

## FVoiceChatRoomExited::FVoiceChatRoomExited

Plugins/Online/OnlineSubsystem/Source/Public/Interfaces/IVoiceChatRoom.h, строка 41 · prototype

```
FVoiceChatRoomExited::FVoiceChatRoomExited()
```

Явное объявление · строки 41–41

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-549639"></a>

## FVoiceChatRoomExited::~FVoiceChatRoomExited

Plugins/Online/OnlineSubsystem/Source/Public/Interfaces/IVoiceChatRoom.h, строка 42 · prototype

```
FVoiceChatRoomExited::~FVoiceChatRoomExited()
```

Явное объявление · строки 42–42

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-549640"></a>

## DECLARE_DELEGATE_TwoParams

Plugins/Online/OnlineSubsystem/Source/Public/Interfaces/IVoiceChatRoom.h, строка 48 · prototype

```
DECLARE_DELEGATE_TwoParams(FOnVoiceChatRoomEntered,const FVoiceChatRoomEntered &,const FOnlineError &)
```

Явное объявление · строки 48–48

```
Объявляет одноадресный делегат. Аргументы объявления — (FOnVoiceChatRoomEntered,const FVoiceChatRoomEntered &,const FOnlineError &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:57  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void(Param1Type, Param2Type))
```

<a id="sym-549641"></a>

## DECLARE_DELEGATE_TwoParams

Plugins/Online/OnlineSubsystem/Source/Public/Interfaces/IVoiceChatRoom.h, строка 49 · prototype

```
DECLARE_DELEGATE_TwoParams(FOnVoiceChatRoomExited,const FVoiceChatRoomExited &,const FOnlineError &)
```

Явное объявление · строки 49–49

```
Объявляет одноадресный делегат. Аргументы объявления — (FOnVoiceChatRoomExited,const FVoiceChatRoomExited &,const FOnlineError &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:57  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void(Param1Type, Param2Type))
```

<a id="sym-549642"></a>

## DECLARE_DELEGATE_OneParam

Plugins/Online/OnlineSubsystem/Source/Public/Interfaces/IVoiceChatRoom.h, строка 50 · prototype

```
DECLARE_DELEGATE_OneParam(FOnShowVoiceChatUI,const FOnlineError &)
```

Явное объявление · строки 50–50

```
Объявляет одноадресный делегат. Аргументы объявления — (FOnShowVoiceChatUI,const FOnlineError &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:48  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-549643"></a>

## LexToString

Plugins/Online/OnlineSubsystem/Source/Public/Interfaces/IVoiceChatRoom.h, строка 64 · function

```
const TCHAR * LexToString(EVoiceChatRoomState InState)
```

AST · строки 64–83

```
66 Выбор ветви — switch (InState)
68   Ветка EVoiceChatRoomState::Invalid
69     Возвращает TEXT("Invalid")
70     Выходит из ближайшего цикла или switch — break;
71   Ветка EVoiceChatRoomState::Entering
72     Возвращает TEXT("Entering")
73     Выходит из ближайшего цикла или switch — break;
74   Ветка EVoiceChatRoomState::Entered
75     Возвращает TEXT("Entered")
76     Выходит из ближайшего цикла или switch — break;
77   Ветка EVoiceChatRoomState::Leaving
78     Возвращает TEXT("Leaving")
79     Выходит из ближайшего цикла или switch — break;
82 Возвращает TEXT("")
```

<a id="sym-549644"></a>

## FVoiceChatRoomMember::FVoiceChatRoomMember

Plugins/Online/OnlineSubsystem/Source/Public/Interfaces/IVoiceChatRoom.h, строка 93 · prototype

```
FVoiceChatRoomMember::FVoiceChatRoomMember()
```

Явное объявление · строки 93–93

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-549645"></a>

## FVoiceChatRoomMember::~FVoiceChatRoomMember

Plugins/Online/OnlineSubsystem/Source/Public/Interfaces/IVoiceChatRoom.h, строка 94 · prototype

```
FVoiceChatRoomMember::~FVoiceChatRoomMember()
```

Явное объявление · строки 94–94

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-549646"></a>

## FVoiceChatRoomMember::ToDebugString

Plugins/Online/OnlineSubsystem/Source/Public/Interfaces/IVoiceChatRoom.h, строка 97 · prototype

```
FString FVoiceChatRoomMember::ToDebugString() const
```

Явное объявление · строки 97–97

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-549647"></a>

## FVoiceChatRoomInfo::FVoiceChatRoomInfo

Plugins/Online/OnlineSubsystem/Source/Public/Interfaces/IVoiceChatRoom.h, строка 107 · prototype

```
FVoiceChatRoomInfo::FVoiceChatRoomInfo()
```

Явное объявление · строки 107–107

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-549648"></a>

## FVoiceChatRoomInfo::~FVoiceChatRoomInfo

Plugins/Online/OnlineSubsystem/Source/Public/Interfaces/IVoiceChatRoom.h, строка 108 · prototype

```
FVoiceChatRoomInfo::~FVoiceChatRoomInfo()
```

Явное объявление · строки 108–108

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-549649"></a>

## FVoiceChatRoomInfo::GetRoomId

Plugins/Online/OnlineSubsystem/Source/Public/Interfaces/IVoiceChatRoom.h, строка 111 · prototype

```
VoiceChatRoomId FVoiceChatRoomInfo::GetRoomId() const
```

Явное объявление · строки 111–111

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-549650"></a>

## FVoiceChatRoomInfo::GetState

Plugins/Online/OnlineSubsystem/Source/Public/Interfaces/IVoiceChatRoom.h, строка 113 · prototype

```
EVoiceChatRoomState FVoiceChatRoomInfo::GetState() const
```

Явное объявление · строки 113–113

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-549651"></a>

## FVoiceChatRoomInfo::GetMembers

Plugins/Online/OnlineSubsystem/Source/Public/Interfaces/IVoiceChatRoom.h, строка 115 · prototype

```
void FVoiceChatRoomInfo::GetMembers(TArray<TSharedRef<FVoiceChatRoomMember>> & OutMembers) const
```

Явное объявление · строки 115–115

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-549652"></a>

## FVoiceChatRoomInfo::ToDebugString

Plugins/Online/OnlineSubsystem/Source/Public/Interfaces/IVoiceChatRoom.h, строка 117 · prototype

```
FString FVoiceChatRoomInfo::ToDebugString() const
```

Явное объявление · строки 117–117

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-549653"></a>

## IVoiceChatRoom::IVoiceChatRoom

Plugins/Online/OnlineSubsystem/Source/Public/Interfaces/IVoiceChatRoom.h, строка 124 · prototype

```
IVoiceChatRoom::IVoiceChatRoom()
```

Явное объявление · строки 124–124

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-549654"></a>

## IVoiceChatRoom::~IVoiceChatRoom

Plugins/Online/OnlineSubsystem/Source/Public/Interfaces/IVoiceChatRoom.h, строка 125 · prototype

```
IVoiceChatRoom::~IVoiceChatRoom()
```

Явное объявление · строки 125–125

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-549655"></a>

## IVoiceChatRoom::GetModularFeatureName

Plugins/Online/OnlineSubsystem/Source/Public/Interfaces/IVoiceChatRoom.h, строка 127 · function

```
FName IVoiceChatRoom::GetModularFeatureName()
```

AST · строки 127–131

```
129 Объявляет — static FName FeatureName = FName(TEXT("VoiceChatRoom"));
130 Возвращает FeatureName
```

<a id="sym-549656"></a>

## IVoiceChatRoom::EnterRoom

Plugins/Online/OnlineSubsystem/Source/Public/Interfaces/IVoiceChatRoom.h, строка 139 · prototype

```
void IVoiceChatRoom::EnterRoom(VoiceChatRoomId InRoomId,const FOnVoiceChatRoomEntered & OnChatRoomEntered)
```

Явное объявление · строки 139–139

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-549657"></a>

## IVoiceChatRoom::SwitchRoom

Plugins/Online/OnlineSubsystem/Source/Public/Interfaces/IVoiceChatRoom.h, строка 146 · prototype

```
void IVoiceChatRoom::SwitchRoom(VoiceChatRoomId InRoomId,const FOnVoiceChatRoomEntered & OnChatRoomEntered)
```

Явное объявление · строки 146–146

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-549658"></a>

## IVoiceChatRoom::ExitRoom

Plugins/Online/OnlineSubsystem/Source/Public/Interfaces/IVoiceChatRoom.h, строка 153 · prototype

```
void IVoiceChatRoom::ExitRoom(VoiceChatRoomId InRoomId,const FOnVoiceChatRoomExited & OnChatRoomExited)
```

Явное объявление · строки 153–153

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-549659"></a>

## IVoiceChatRoom::ShowUI

Plugins/Online/OnlineSubsystem/Source/Public/Interfaces/IVoiceChatRoom.h, строка 160 · prototype

```
void IVoiceChatRoom::ShowUI(bool bShow,const FOnShowVoiceChatUI & OnShowChatUI)
```

Явное объявление · строки 160–160

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-549660"></a>

## IVoiceChatRoom::GetRooms

Plugins/Online/OnlineSubsystem/Source/Public/Interfaces/IVoiceChatRoom.h, строка 166 · prototype

```
void IVoiceChatRoom::GetRooms(TArray<TSharedRef<FVoiceChatRoomInfo>> & OutRooms) const
```

Явное объявление · строки 166–166

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-549661"></a>

## IVoiceChatRoom::SetDisplayName

Plugins/Online/OnlineSubsystem/Source/Public/Interfaces/IVoiceChatRoom.h, строка 172 · prototype

```
void IVoiceChatRoom::SetDisplayName(const FString & InDisplayName)
```

Явное объявление · строки 172–172

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-549662"></a>

## DECLARE_LOG_CATEGORY_EXTERN

Plugins/Online/OnlineSubsystem/Source/Public/Interfaces/OnlineAchievementsInterface.h, строка 8 · prototype

```
DECLARE_LOG_CATEGORY_EXTERN(LogOnlineAchievements,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-328)

<a id="sym-549663"></a>

## DECLARE_MULTICAST_DELEGATE_TwoParams

Plugins/Online/OnlineSubsystem/Source/Public/Interfaces/OnlineAchievementsInterface.h, строка 23 · prototype

```
DECLARE_MULTICAST_DELEGATE_TwoParams(FOnAchievementsWritten,const FUniqueNetId &,bool)
```

Явное объявление · строки 23–23

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnAchievementsWritten,const FUniqueNetId &,bool). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:58  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type, Param2Type))
```

<a id="sym-549664"></a>

## DECLARE_MULTICAST_DELEGATE_TwoParams

Plugins/Online/OnlineSubsystem/Source/Public/Interfaces/OnlineAchievementsInterface.h, строка 30 · prototype

```
DECLARE_MULTICAST_DELEGATE_TwoParams(FOnAchievementUnlocked,const FUniqueNetId &,const FString &)
```

Явное объявление · строки 30–30

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnAchievementUnlocked,const FUniqueNetId &,const FString &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:58  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type, Param2Type))
```

<a id="sym-549665"></a>

## DECLARE_DELEGATE_TwoParams

Plugins/Online/OnlineSubsystem/Source/Public/Interfaces/OnlineAchievementsInterface.h, строка 37 · prototype

```
DECLARE_DELEGATE_TwoParams(FOnQueryAchievementsCompleteDelegate,const FUniqueNetId &,const bool)
```

Явное объявление · строки 37–37

```
Объявляет одноадресный делегат. Аргументы объявления — (FOnQueryAchievementsCompleteDelegate,const FUniqueNetId &,const bool). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:57  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void(Param1Type, Param2Type))
```

<a id="sym-549666"></a>

## FOnlineAchievement::ToDebugString

Plugins/Online/OnlineSubsystem/Source/Public/Interfaces/OnlineAchievementsInterface.h, строка 51 · function

```
FString FOnlineAchievement::ToDebugString() const
```

AST · строки 51–57

```
53 Возвращает FString::Printf( TEXT("Id='%s', Progress=%f"), *Id, Progress )
```

<a id="sym-549667"></a>

## FOnlineAchievementDesc::ToDebugString

Plugins/Online/OnlineSubsystem/Source/Public/Interfaces/OnlineAchievementsInterface.h, строка 82 · function

```
FString FOnlineAchievementDesc::ToDebugString() const
```

AST · строки 82–91

```
84 Возвращает FString::Printf( TEXT("Title='%s', LockedDesc='%s', UnlockedDesc='%s', bIsHidden=%s, UnlockTime=%s"), *Title.ToString(), *LockedDesc.ToString(), *UnlockedDesc.ToString(), bIsHidden ? TEXT("true") : TEXT("false"), *UnlockTime.ToString() )
```

<a id="sym-549668"></a>

## IOnlineAchievements::~IOnlineAchievements

Plugins/Online/OnlineSubsystem/Source/Public/Interfaces/OnlineAchievementsInterface.h, строка 101 · prototype

```
IOnlineAchievements::~IOnlineAchievements()
```

Явное объявление · строки 101–101

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-549669"></a>

## IOnlineAchievements::WriteAchievements

Plugins/Online/OnlineSubsystem/Source/Public/Interfaces/OnlineAchievementsInterface.h, строка 110 · prototype

```
void IOnlineAchievements::WriteAchievements(const FUniqueNetId & PlayerId,FOnlineAchievementsWriteRef & WriteObject,const FOnAchievementsWrittenDelegate & Delegate=FOnAchievementsWrittenDelegate ())
```

Явное объявление · строки 110–110

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-549670"></a>

## IOnlineAchievements::QueryAchievements

Plugins/Online/OnlineSubsystem/Source/Public/Interfaces/OnlineAchievementsInterface.h, строка 123 · prototype

```
void IOnlineAchievements::QueryAchievements(const FUniqueNetId & PlayerId,const FOnQueryAchievementsCompleteDelegate & Delegate=FOnQueryAchievementsCompleteDelegate ())
```

Явное объявление · строки 123–123

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-549671"></a>

## IOnlineAchievements::QueryAchievementDescriptions

Plugins/Online/OnlineSubsystem/Source/Public/Interfaces/OnlineAchievementsInterface.h, строка 134 · prototype

```
void IOnlineAchievements::QueryAchievementDescriptions(const FUniqueNetId & PlayerId,const FOnQueryAchievementsCompleteDelegate & Delegate=FOnQueryAchievementsCompleteDelegate ())
```

Явное объявление · строки 134–134

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-549672"></a>

## IOnlineAchievements::GetCachedAchievement

Plugins/Online/OnlineSubsystem/Source/Public/Interfaces/OnlineAchievementsInterface.h, строка 145 · prototype

```
EOnlineCachedResult::Type IOnlineAchievements::GetCachedAchievement(const FUniqueNetId & PlayerId,const FString & AchievementId,FOnlineAchievement & OutAchievement)
```

Явное объявление · строки 145–145

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-549673"></a>

## IOnlineAchievements::GetCachedAchievements

Plugins/Online/OnlineSubsystem/Source/Public/Interfaces/OnlineAchievementsInterface.h, строка 155 · prototype

```
EOnlineCachedResult::Type IOnlineAchievements::GetCachedAchievements(const FUniqueNetId & PlayerId,TArray<FOnlineAchievement> & OutAchievements)
```

Явное объявление · строки 155–155

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-549674"></a>

## IOnlineAchievements::GetCachedAchievementDescription

Plugins/Online/OnlineSubsystem/Source/Public/Interfaces/OnlineAchievementsInterface.h, строка 165 · prototype

```
EOnlineCachedResult::Type IOnlineAchievements::GetCachedAchievementDescription(const FString & AchievementId,FOnlineAchievementDesc & OutAchievementDesc)
```

Явное объявление · строки 165–165

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-549675"></a>

## IOnlineAchievements::ResetAchievements

Plugins/Online/OnlineSubsystem/Source/Public/Interfaces/OnlineAchievementsInterface.h, строка 175 · prototype

```
bool IOnlineAchievements::ResetAchievements(const FUniqueNetId & PlayerId)
```

Явное объявление · строки 175–175

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-549676"></a>

## IOnlineAchievements::DEFINE_ONLINE_DELEGATE_TWO_PARAM

Plugins/Online/OnlineSubsystem/Source/Public/Interfaces/OnlineAchievementsInterface.h, строка 181 · prototype

```
IOnlineAchievements::DEFINE_ONLINE_DELEGATE_TWO_PARAM(OnAchievementUnlocked,const FUniqueNetId &,const FString &)
```

[Одноимённые определения макроса](macros.md#macro-437)

Комментарий исходника

```
Delegate fired when an achievement on the server was unlocked
```

<a id="sym-549677"></a>

## DECLARE_LOG_CATEGORY_EXTERN

Plugins/Online/OnlineSubsystem/Source/Public/Interfaces/OnlineChatInterface.h, строка 11 · prototype

```
DECLARE_LOG_CATEGORY_EXTERN(LogOnlineChat,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-328)

<a id="sym-549678"></a>

## FChatRoomInfo::~FChatRoomInfo

Plugins/Online/OnlineSubsystem/Source/Public/Interfaces/OnlineChatInterface.h, строка 34 · prototype

```
FChatRoomInfo::~FChatRoomInfo()
```

Явное объявление · строки 34–34

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-549679"></a>

## FChatRoomInfo::GetRoomId

Plugins/Online/OnlineSubsystem/Source/Public/Interfaces/OnlineChatInterface.h, строка 36 · prototype

```
const FChatRoomId & FChatRoomInfo::GetRoomId() const
```

Явное объявление · строки 36–36

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-549680"></a>

## FChatRoomInfo::GetOwnerId

Plugins/Online/OnlineSubsystem/Source/Public/Interfaces/OnlineChatInterface.h, строка 37 · prototype

```
const FUniqueNetIdRef & FChatRoomInfo::GetOwnerId() const
```

Явное объявление · строки 37–37

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-549681"></a>

## FChatRoomInfo::GetSubject

Plugins/Online/OnlineSubsystem/Source/Public/Interfaces/OnlineChatInterface.h, строка 38 · prototype

```
const FString & FChatRoomInfo::GetSubject() const
```

Явное объявление · строки 38–38

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-549682"></a>

## FChatRoomInfo::IsPrivate

Plugins/Online/OnlineSubsystem/Source/Public/Interfaces/OnlineChatInterface.h, строка 39 · prototype

```
bool FChatRoomInfo::IsPrivate() const
```

Явное объявление · строки 39–39

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-549683"></a>

## FChatRoomInfo::IsJoined

Plugins/Online/OnlineSubsystem/Source/Public/Interfaces/OnlineChatInterface.h, строка 40 · prototype

```
bool FChatRoomInfo::IsJoined() const
```

Явное объявление · строки 40–40

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-549684"></a>

## FChatRoomInfo::GetRoomConfig

Plugins/Online/OnlineSubsystem/Source/Public/Interfaces/OnlineChatInterface.h, строка 41 · prototype

```
const class FChatRoomConfig & FChatRoomInfo::GetRoomConfig() const
```

Явное объявление · строки 41–41

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-549685"></a>

## FChatRoomInfo::ToDebugString

Plugins/Online/OnlineSubsystem/Source/Public/Interfaces/OnlineChatInterface.h, строка 42 · prototype

```
FString FChatRoomInfo::ToDebugString() const
```

Явное объявление · строки 42–42

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-549686"></a>

## FChatRoomInfo::SetChatInfo

Plugins/Online/OnlineSubsystem/Source/Public/Interfaces/OnlineChatInterface.h, строка 43 · prototype

```
void FChatRoomInfo::SetChatInfo(const TSharedRef<class FJsonObject> & JsonInfo)
```

Явное объявление · строки 43–43

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-549687"></a>

## FChatRoomConfig::FChatRoomConfig

Plugins/Online/OnlineSubsystem/Source/Public/Interfaces/OnlineChatInterface.h, строка 52 · function

```
FChatRoomConfig::FChatRoomConfig()
```

AST · строки 52–56

```
53 Инициализирует — : bRejoinOnDisconnect(false) , bPasswordRequired(false) , bAnnounceMembers(true)
56 Пустое тело функции.
```

<a id="sym-549688"></a>

## FChatRoomConfig::ToDebugString

Plugins/Online/OnlineSubsystem/Source/Public/Interfaces/OnlineChatInterface.h, строка 70 · function

```
FString FChatRoomConfig::ToDebugString() const
```

AST · строки 70–73

```
72 Возвращает FString::Printf(TEXT("bRejoin: %d bPassReqd: %d Pass: %s bAnnounceMembers: %d"), bRejoinOnDisconnect, bPasswordRequired, *Password, bAnnounceMembers)
```

<a id="sym-549689"></a>

## FChatRoomMember::~FChatRoomMember

Plugins/Online/OnlineSubsystem/Source/Public/Interfaces/OnlineChatInterface.h, строка 93 · prototype

```
FChatRoomMember::~FChatRoomMember()
```

Явное объявление · строки 93–93

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-549690"></a>

## FChatRoomMember::GetUserId

Plugins/Online/OnlineSubsystem/Source/Public/Interfaces/OnlineChatInterface.h, строка 95 · prototype

```
const FUniqueNetIdRef & FChatRoomMember::GetUserId() const
```

Явное объявление · строки 95–95

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-549691"></a>

## FChatRoomMember::GetNickname

Plugins/Online/OnlineSubsystem/Source/Public/Interfaces/OnlineChatInterface.h, строка 96 · prototype

```
const FString & FChatRoomMember::GetNickname() const
```

Явное объявление · строки 96–96

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-549692"></a>

## FChatMessage::~FChatMessage

Plugins/Online/OnlineSubsystem/Source/Public/Interfaces/OnlineChatInterface.h, строка 105 · prototype

```
FChatMessage::~FChatMessage()
```

Явное объявление · строки 105–105

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-549693"></a>

## FChatMessage::GetUserId

Plugins/Online/OnlineSubsystem/Source/Public/Interfaces/OnlineChatInterface.h, строка 108 · prototype

```
const FUniqueNetIdRef & FChatMessage::GetUserId() const
```

Явное объявление · строки 108–108

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-549694"></a>

## FChatMessage::GetNickname

Plugins/Online/OnlineSubsystem/Source/Public/Interfaces/OnlineChatInterface.h, строка 110 · prototype

```
const FString & FChatMessage::GetNickname() const
```

Явное объявление · строки 110–110

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-549695"></a>

## FChatMessage::GetBody

Plugins/Online/OnlineSubsystem/Source/Public/Interfaces/OnlineChatInterface.h, строка 112 · prototype

```
const FString & FChatMessage::GetBody() const
```

Явное объявление · строки 112–112

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-549696"></a>

## FChatMessage::GetTimestamp

Plugins/Online/OnlineSubsystem/Source/Public/Interfaces/OnlineChatInterface.h, строка 114 · prototype

```
const FDateTime & FChatMessage::GetTimestamp() const
```

Явное объявление · строки 114–114

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-549697"></a>

## DECLARE_MULTICAST_DELEGATE_FourParams

Plugins/Online/OnlineSubsystem/Source/Public/Interfaces/OnlineChatInterface.h, строка 125 · prototype

```
DECLARE_MULTICAST_DELEGATE_FourParams(FOnChatRoomCreated,const FUniqueNetId &,const FChatRoomId &,bool,const FString &)
```

Явное объявление · строки 125–125

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnChatRoomCreated,const FUniqueNetId &,const FChatRoomId &,bool,const FString &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:76  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type, Param2Type, Param3Type, Param4Type))
```

<a id="sym-549698"></a>

## DECLARE_MULTICAST_DELEGATE_FourParams

Plugins/Online/OnlineSubsystem/Source/Public/Interfaces/OnlineChatInterface.h, строка 136 · prototype

```
DECLARE_MULTICAST_DELEGATE_FourParams(FOnChatRoomConfigured,const FUniqueNetId &,const FChatRoomId &,bool,const FString &)
```

Явное объявление · строки 136–136

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnChatRoomConfigured,const FUniqueNetId &,const FChatRoomId &,bool,const FString &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:76  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type, Param2Type, Param3Type, Param4Type))
```

<a id="sym-549699"></a>

## DECLARE_MULTICAST_DELEGATE_FourParams

Plugins/Online/OnlineSubsystem/Source/Public/Interfaces/OnlineChatInterface.h, строка 147 · prototype

```
DECLARE_MULTICAST_DELEGATE_FourParams(FOnChatRoomJoinPublic,const FUniqueNetId &,const FChatRoomId &,bool,const FString &)
```

Явное объявление · строки 147–147

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnChatRoomJoinPublic,const FUniqueNetId &,const FChatRoomId &,bool,const FString &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:76  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type, Param2Type, Param3Type, Param4Type))
```

<a id="sym-549700"></a>

## DECLARE_MULTICAST_DELEGATE_FourParams

Plugins/Online/OnlineSubsystem/Source/Public/Interfaces/OnlineChatInterface.h, строка 158 · prototype

```
DECLARE_MULTICAST_DELEGATE_FourParams(FOnChatRoomJoinPrivate,const FUniqueNetId &,const FChatRoomId &,bool,const FString &)
```

Явное объявление · строки 158–158

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnChatRoomJoinPrivate,const FUniqueNetId &,const FChatRoomId &,bool,const FString &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:76  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type, Param2Type, Param3Type, Param4Type))
```

<a id="sym-549701"></a>

## DECLARE_MULTICAST_DELEGATE_FourParams

Plugins/Online/OnlineSubsystem/Source/Public/Interfaces/OnlineChatInterface.h, строка 169 · prototype

```
DECLARE_MULTICAST_DELEGATE_FourParams(FOnChatRoomExit,const FUniqueNetId &,const FChatRoomId &,bool,const FString &)
```

Явное объявление · строки 169–169

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnChatRoomExit,const FUniqueNetId &,const FChatRoomId &,bool,const FString &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:76  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type, Param2Type, Param3Type, Param4Type))
```

<a id="sym-549702"></a>

## DECLARE_MULTICAST_DELEGATE_ThreeParams

Plugins/Online/OnlineSubsystem/Source/Public/Interfaces/OnlineChatInterface.h, строка 179 · prototype

```
DECLARE_MULTICAST_DELEGATE_ThreeParams(FOnChatRoomMemberJoin,const FUniqueNetId &,const FChatRoomId &,const FUniqueNetId &)
```

Явное объявление · строки 179–179

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnChatRoomMemberJoin,const FUniqueNetId &,const FChatRoomId &,const FUniqueNetId &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:67  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type, Param2Type, Param3Type))
```

<a id="sym-549703"></a>

## DECLARE_MULTICAST_DELEGATE_ThreeParams

Plugins/Online/OnlineSubsystem/Source/Public/Interfaces/OnlineChatInterface.h, строка 189 · prototype

```
DECLARE_MULTICAST_DELEGATE_ThreeParams(FOnChatRoomMemberExit,const FUniqueNetId &,const FChatRoomId &,const FUniqueNetId &)
```

Явное объявление · строки 189–189

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnChatRoomMemberExit,const FUniqueNetId &,const FChatRoomId &,const FUniqueNetId &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:67  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type, Param2Type, Param3Type))
```

<a id="sym-549704"></a>

## DECLARE_MULTICAST_DELEGATE_ThreeParams

Plugins/Online/OnlineSubsystem/Source/Public/Interfaces/OnlineChatInterface.h, строка 199 · prototype

```
DECLARE_MULTICAST_DELEGATE_ThreeParams(FOnChatRoomMemberUpdate,const FUniqueNetId &,const FChatRoomId &,const FUniqueNetId &)
```

Явное объявление · строки 199–199

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnChatRoomMemberUpdate,const FUniqueNetId &,const FChatRoomId &,const FUniqueNetId &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:67  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type, Param2Type, Param3Type))
```

<a id="sym-549705"></a>

## DECLARE_MULTICAST_DELEGATE_FourParams

Plugins/Online/OnlineSubsystem/Source/Public/Interfaces/OnlineChatInterface.h, строка 210 · prototype

```
DECLARE_MULTICAST_DELEGATE_FourParams(FOnChatRoomMessageSent,const FUniqueNetId &,const FChatRoomId &,bool,const FString &)
```

Явное объявление · строки 210–210

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnChatRoomMessageSent,const FUniqueNetId &,const FChatRoomId &,bool,const FString &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:76  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type, Param2Type, Param3Type, Param4Type))
```

<a id="sym-549706"></a>

## DECLARE_MULTICAST_DELEGATE_ThreeParams

Plugins/Online/OnlineSubsystem/Source/Public/Interfaces/OnlineChatInterface.h, строка 220 · prototype

```
DECLARE_MULTICAST_DELEGATE_ThreeParams(FOnChatRoomMessageReceived,const FUniqueNetId &,const FChatRoomId &,const TSharedRef<FChatMessage> &)
```

Явное объявление · строки 220–220

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnChatRoomMessageReceived,const FUniqueNetId &,const FChatRoomId &,const TSharedRef<FChatMessage> &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:67  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type, Param2Type, Param3Type))
```

<a id="sym-549707"></a>

## DECLARE_MULTICAST_DELEGATE_FourParams

Plugins/Online/OnlineSubsystem/Source/Public/Interfaces/OnlineChatInterface.h, строка 231 · prototype

```
DECLARE_MULTICAST_DELEGATE_FourParams(FOnChatPrivateMessageSent,const FUniqueNetId &,const FUniqueNetId &,bool,const FString &)
```

Явное объявление · строки 231–231

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnChatPrivateMessageSent,const FUniqueNetId &,const FUniqueNetId &,bool,const FString &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:76  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type, Param2Type, Param3Type, Param4Type))
```

<a id="sym-549708"></a>

## DECLARE_MULTICAST_DELEGATE_TwoParams

Plugins/Online/OnlineSubsystem/Source/Public/Interfaces/OnlineChatInterface.h, строка 240 · prototype

```
DECLARE_MULTICAST_DELEGATE_TwoParams(FOnChatPrivateMessageReceived,const FUniqueNetId &,const TSharedRef<FChatMessage> &)
```

Явное объявление · строки 240–240

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnChatPrivateMessageReceived,const FUniqueNetId &,const TSharedRef<FChatMessage> &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:58  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type, Param2Type))
```

<a id="sym-549709"></a>

## IOnlineChat::~IOnlineChat

Plugins/Online/OnlineSubsystem/Source/Public/Interfaces/OnlineChatInterface.h, строка 249 · prototype

```
IOnlineChat::~IOnlineChat()
```

Явное объявление · строки 249–249

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-549710"></a>

## IOnlineChat::CreateRoom

Plugins/Online/OnlineSubsystem/Source/Public/Interfaces/OnlineChatInterface.h, строка 261 · prototype

```
bool IOnlineChat::CreateRoom(const FUniqueNetId & UserId,const FChatRoomId & RoomId,const FString & Nickname,const FChatRoomConfig & ChatRoomConfig)
```

Явное объявление · строки 261–261

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-549711"></a>

## IOnlineChat::ConfigureRoom

Plugins/Online/OnlineSubsystem/Source/Public/Interfaces/OnlineChatInterface.h, строка 272 · prototype

```
bool IOnlineChat::ConfigureRoom(const FUniqueNetId & UserId,const FChatRoomId & RoomId,const FChatRoomConfig & ChatRoomConfig)
```

Явное объявление · строки 272–272

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-549712"></a>

## IOnlineChat::JoinPublicRoom

Plugins/Online/OnlineSubsystem/Source/Public/Interfaces/OnlineChatInterface.h, строка 284 · prototype

```
bool IOnlineChat::JoinPublicRoom(const FUniqueNetId & UserId,const FChatRoomId & RoomId,const FString & Nickname,const FChatRoomConfig & ChatRoomConfig)
```

Явное объявление · строки 284–284

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-549713"></a>

## IOnlineChat::JoinPrivateRoom

Plugins/Online/OnlineSubsystem/Source/Public/Interfaces/OnlineChatInterface.h, строка 296 · prototype

```
bool IOnlineChat::JoinPrivateRoom(const FUniqueNetId & UserId,const FChatRoomId & RoomId,const FString & Nickname,const FChatRoomConfig & ChatRoomConfig)
```

Явное объявление · строки 296–296

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-549714"></a>

## IOnlineChat::ExitRoom

Plugins/Online/OnlineSubsystem/Source/Public/Interfaces/OnlineChatInterface.h, строка 306 · prototype

```
bool IOnlineChat::ExitRoom(const FUniqueNetId & UserId,const FChatRoomId & RoomId)
```

Явное объявление · строки 306–306

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-549715"></a>

## IOnlineChat::SendRoomChat

Plugins/Online/OnlineSubsystem/Source/Public/Interfaces/OnlineChatInterface.h, строка 317 · prototype

```
bool IOnlineChat::SendRoomChat(const FUniqueNetId & UserId,const FChatRoomId & RoomId,const FString & MsgBody)
```

Явное объявление · строки 317–317

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-549716"></a>

## IOnlineChat::SendPrivateChat

Plugins/Online/OnlineSubsystem/Source/Public/Interfaces/OnlineChatInterface.h, строка 328 · prototype

```
bool IOnlineChat::SendPrivateChat(const FUniqueNetId & UserId,const FUniqueNetId & RecipientId,const FString & MsgBody)
```

Явное объявление · строки 328–328

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-549717"></a>

## IOnlineChat::IsChatAllowed

Plugins/Online/OnlineSubsystem/Source/Public/Interfaces/OnlineChatInterface.h, строка 338 · prototype

```
bool IOnlineChat::IsChatAllowed(const FUniqueNetId & UserId,const FUniqueNetId & RecipientId) const
```

Явное объявление · строки 338–338

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-549718"></a>

## IOnlineChat::GetJoinedRooms

Plugins/Online/OnlineSubsystem/Source/Public/Interfaces/OnlineChatInterface.h, строка 347 · prototype

```
void IOnlineChat::GetJoinedRooms(const FUniqueNetId & UserId,TArray<FChatRoomId> & OutRooms)
```

Явное объявление · строки 347–347

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-549719"></a>

## IOnlineChat::GetRoomInfo

Plugins/Online/OnlineSubsystem/Source/Public/Interfaces/OnlineChatInterface.h, строка 357 · prototype

```
TSharedPtr<FChatRoomInfo> IOnlineChat::GetRoomInfo(const FUniqueNetId & UserId,const FChatRoomId & RoomId)
```

Явное объявление · строки 357–357

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-549720"></a>

## IOnlineChat::GetMembers

Plugins/Online/OnlineSubsystem/Source/Public/Interfaces/OnlineChatInterface.h, строка 368 · prototype

```
bool IOnlineChat::GetMembers(const FUniqueNetId & UserId,const FChatRoomId & RoomId,TArray<TSharedRef<FChatRoomMember>> & OutMembers)
```

Явное объявление · строки 368–368

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-549721"></a>

## IOnlineChat::GetMember

Plugins/Online/OnlineSubsystem/Source/Public/Interfaces/OnlineChatInterface.h, строка 379 · prototype

```
TSharedPtr<FChatRoomMember> IOnlineChat::GetMember(const FUniqueNetId & UserId,const FChatRoomId & RoomId,const FUniqueNetId & MemberId)
```

Явное объявление · строки 379–379

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-549722"></a>

## IOnlineChat::GetLastMessages

Plugins/Online/OnlineSubsystem/Source/Public/Interfaces/OnlineChatInterface.h, строка 391 · prototype

```
bool IOnlineChat::GetLastMessages(const FUniqueNetId & UserId,const FChatRoomId & RoomId,int32 NumMessages,TArray<TSharedRef<FChatMessage>> & OutMessages)
```

Явное объявление · строки 391–391

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-549723"></a>

## IOnlineChat::IsMessageFromLocalUser

Plugins/Online/OnlineSubsystem/Source/Public/Interfaces/OnlineChatInterface.h, строка 402 · prototype

```
bool IOnlineChat::IsMessageFromLocalUser(const FUniqueNetId & UserId,const FChatMessage & Message,const bool bIncludeExternalInstances)
```

Явное объявление · строки 402–402

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-549724"></a>

## IOnlineChat::DumpChatState

Plugins/Online/OnlineSubsystem/Source/Public/Interfaces/OnlineChatInterface.h, строка 407 · prototype

```
void IOnlineChat::DumpChatState() const
```

Явное объявление · строки 407–407

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-549725"></a>

## IOnlineChat::DEFINE_ONLINE_DELEGATE_FOUR_PARAM

Plugins/Online/OnlineSubsystem/Source/Public/Interfaces/OnlineChatInterface.h, строка 410 · prototype

```
IOnlineChat::DEFINE_ONLINE_DELEGATE_FOUR_PARAM(OnChatRoomCreated,const FUniqueNetId &,const FChatRoomId &,bool,const FString &)
```

[Одноимённые определения макроса](macros.md#macro-434)

Комментарий исходника

```
delegate callbacks (see declarations above)
```

<a id="sym-549726"></a>

## IOnlineChat::DEFINE_ONLINE_DELEGATE_FOUR_PARAM

Plugins/Online/OnlineSubsystem/Source/Public/Interfaces/OnlineChatInterface.h, строка 411 · prototype

```
IOnlineChat::DEFINE_ONLINE_DELEGATE_FOUR_PARAM(OnChatRoomConfigured,const FUniqueNetId &,const FChatRoomId &,bool,const FString &)
```

[Одноимённые определения макроса](macros.md#macro-434)

<a id="sym-549727"></a>

## IOnlineChat::DEFINE_ONLINE_DELEGATE_FOUR_PARAM

Plugins/Online/OnlineSubsystem/Source/Public/Interfaces/OnlineChatInterface.h, строка 412 · prototype

```
IOnlineChat::DEFINE_ONLINE_DELEGATE_FOUR_PARAM(OnChatRoomJoinPublic,const FUniqueNetId &,const FChatRoomId &,bool,const FString &)
```

[Одноимённые определения макроса](macros.md#macro-434)

<a id="sym-549728"></a>

## IOnlineChat::DEFINE_ONLINE_DELEGATE_FOUR_PARAM

Plugins/Online/OnlineSubsystem/Source/Public/Interfaces/OnlineChatInterface.h, строка 413 · prototype

```
IOnlineChat::DEFINE_ONLINE_DELEGATE_FOUR_PARAM(OnChatRoomJoinPrivate,const FUniqueNetId &,const FChatRoomId &,bool,const FString &)
```

[Одноимённые определения макроса](macros.md#macro-434)

<a id="sym-549729"></a>

## IOnlineChat::DEFINE_ONLINE_DELEGATE_FOUR_PARAM

Plugins/Online/OnlineSubsystem/Source/Public/Interfaces/OnlineChatInterface.h, строка 414 · prototype

```
IOnlineChat::DEFINE_ONLINE_DELEGATE_FOUR_PARAM(OnChatRoomExit,const FUniqueNetId &,const FChatRoomId &,bool,const FString &)
```

[Одноимённые определения макроса](macros.md#macro-434)

<a id="sym-549730"></a>

## IOnlineChat::DEFINE_ONLINE_DELEGATE_THREE_PARAM

Plugins/Online/OnlineSubsystem/Source/Public/Interfaces/OnlineChatInterface.h, строка 415 · prototype

```
IOnlineChat::DEFINE_ONLINE_DELEGATE_THREE_PARAM(OnChatRoomMemberJoin,const FUniqueNetId &,const FChatRoomId &,const FUniqueNetId &)
```

[Одноимённые определения макроса](macros.md#macro-436)

<a id="sym-549731"></a>

## IOnlineChat::DEFINE_ONLINE_DELEGATE_THREE_PARAM

Plugins/Online/OnlineSubsystem/Source/Public/Interfaces/OnlineChatInterface.h, строка 416 · prototype

```
IOnlineChat::DEFINE_ONLINE_DELEGATE_THREE_PARAM(OnChatRoomMemberExit,const FUniqueNetId &,const FChatRoomId &,const FUniqueNetId &)
```

[Одноимённые определения макроса](macros.md#macro-436)

<a id="sym-549732"></a>

## IOnlineChat::DEFINE_ONLINE_DELEGATE_THREE_PARAM

Plugins/Online/OnlineSubsystem/Source/Public/Interfaces/OnlineChatInterface.h, строка 417 · prototype

```
IOnlineChat::DEFINE_ONLINE_DELEGATE_THREE_PARAM(OnChatRoomMemberUpdate,const FUniqueNetId &,const FChatRoomId &,const FUniqueNetId &)
```

[Одноимённые определения макроса](macros.md#macro-436)

<a id="sym-549733"></a>

## IOnlineChat::DEFINE_ONLINE_DELEGATE_FOUR_PARAM

Plugins/Online/OnlineSubsystem/Source/Public/Interfaces/OnlineChatInterface.h, строка 418 · prototype

```
IOnlineChat::DEFINE_ONLINE_DELEGATE_FOUR_PARAM(OnChatRoomMessageSent,const FUniqueNetId &,const FChatRoomId &,bool,const FString &)
```

[Одноимённые определения макроса](macros.md#macro-434)

<a id="sym-549734"></a>

## IOnlineChat::DEFINE_ONLINE_DELEGATE_THREE_PARAM

Plugins/Online/OnlineSubsystem/Source/Public/Interfaces/OnlineChatInterface.h, строка 419 · prototype

```
IOnlineChat::DEFINE_ONLINE_DELEGATE_THREE_PARAM(OnChatRoomMessageReceived,const FUniqueNetId &,const FChatRoomId &,const TSharedRef<FChatMessage> &)
```

[Одноимённые определения макроса](macros.md#macro-436)

<a id="sym-549735"></a>

## IOnlineChat::DEFINE_ONLINE_DELEGATE_FOUR_PARAM

Plugins/Online/OnlineSubsystem/Source/Public/Interfaces/OnlineChatInterface.h, строка 420 · prototype

```
IOnlineChat::DEFINE_ONLINE_DELEGATE_FOUR_PARAM(OnChatPrivateMessageSent,const FUniqueNetId &,const FUniqueNetId &,bool,const FString &)
```

[Одноимённые определения макроса](macros.md#macro-434)

<a id="sym-549736"></a>

## IOnlineChat::DEFINE_ONLINE_DELEGATE_TWO_PARAM

Plugins/Online/OnlineSubsystem/Source/Public/Interfaces/OnlineChatInterface.h, строка 421 · prototype

```
IOnlineChat::DEFINE_ONLINE_DELEGATE_TWO_PARAM(OnChatPrivateMessageReceived,const FUniqueNetId &,const TSharedRef<FChatMessage> &)
```

[Одноимённые определения макроса](macros.md#macro-437)

<a id="sym-549737"></a>

## DECLARE_DELEGATE_TwoParams

Plugins/Online/OnlineSubsystem/Source/Public/Interfaces/OnlineCodeRedemptionInterface.h, строка 34 · prototype

```
DECLARE_DELEGATE_TwoParams(FOnProductCodeLockedComplete,const FOnlineError &,const TSharedRef<FCodeLockInfo> &)
```

Явное объявление · строки 34–34

```
Объявляет одноадресный делегат. Аргументы объявления — (FOnProductCodeLockedComplete,const FOnlineError &,const TSharedRef<FCodeLockInfo> &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:57  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void(Param1Type, Param2Type))
```

<a id="sym-549738"></a>

## DECLARE_DELEGATE_OneParam

Plugins/Online/OnlineSubsystem/Source/Public/Interfaces/OnlineCodeRedemptionInterface.h, строка 41 · prototype

```
DECLARE_DELEGATE_OneParam(FOnProductCodeUnlockedComplete,const FOnlineError &)
```

Явное объявление · строки 41–41

```
Объявляет одноадресный делегат. Аргументы объявления — (FOnProductCodeUnlockedComplete,const FOnlineError &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:48  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-549739"></a>

## DECLARE_DELEGATE_TwoParams

Plugins/Online/OnlineSubsystem/Source/Public/Interfaces/OnlineCodeRedemptionInterface.h, строка 49 · prototype

```
DECLARE_DELEGATE_TwoParams(FOnProductCodeEvaluateComplete,const FOnlineError &,const TSharedRef<FCodeEvaluationInfo> &)
```

Явное объявление · строки 49–49

```
Объявляет одноадресный делегат. Аргументы объявления — (FOnProductCodeEvaluateComplete,const FOnlineError &,const TSharedRef<FCodeEvaluationInfo> &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:57  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void(Param1Type, Param2Type))
```

<a id="sym-549740"></a>

## IOnlineCodeRedemption::~IOnlineCodeRedemption

Plugins/Online/OnlineSubsystem/Source/Public/Interfaces/OnlineCodeRedemptionInterface.h, строка 57 · prototype

```
IOnlineCodeRedemption::~IOnlineCodeRedemption()
```

Явное объявление · строки 57–57

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-549741"></a>

## IOnlineCodeRedemption::LockCode

Plugins/Online/OnlineSubsystem/Source/Public/Interfaces/OnlineCodeRedemptionInterface.h, строка 66 · prototype

```
void IOnlineCodeRedemption::LockCode(const FString & CodeId,int32 LockTimeoutSeconds,const FOnProductCodeLockedComplete & Delegate)
```

Явное объявление · строки 66–66

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-549742"></a>

## IOnlineCodeRedemption::UnlockCode

Plugins/Online/OnlineSubsystem/Source/Public/Interfaces/OnlineCodeRedemptionInterface.h, строка 75 · prototype

```
void IOnlineCodeRedemption::UnlockCode(const FString & CodeId,const FString & CodeUseId,const FOnProductCodeUnlockedComplete & Delegate)
```

Явное объявление · строки 75–75

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-549743"></a>

## IOnlineCodeRedemption::EvaluateCode

Plugins/Online/OnlineSubsystem/Source/Public/Interfaces/OnlineCodeRedemptionInterface.h, строка 84 · prototype

```
void IOnlineCodeRedemption::EvaluateCode(const FUniqueNetId & UserId,const FString & CodeId,const FOnProductCodeEvaluateComplete & Delegate)
```

Явное объявление · строки 84–84

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-549744"></a>

## DECLARE_DELEGATE_ThreeParams

Plugins/Online/OnlineSubsystem/Source/Public/Interfaces/OnlineContentRestrictionInterface.h, строка 18 · prototype

```
DECLARE_DELEGATE_ThreeParams(FOnQueryContentAgeRestictionComplete,const FUniqueNetId &,const bool,const FOnlineError &)
```

Явное объявление · строки 18–18

```
Объявляет одноадресный делегат. Аргументы объявления — (FOnQueryContentAgeRestictionComplete,const FUniqueNetId &,const bool,const FOnlineError &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:66  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void(Param1Type, Param2Type, Param3Type))
```

<a id="sym-549745"></a>

## IOnlineContentAgeRestriction::~IOnlineContentAgeRestriction

Plugins/Online/OnlineSubsystem/Source/Public/Interfaces/OnlineContentRestrictionInterface.h, строка 26 · prototype

```
IOnlineContentAgeRestriction::~IOnlineContentAgeRestriction()
```

Явное объявление · строки 26–26

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-549746"></a>

## IOnlineContentAgeRestriction::QueryContentAgeRestriction

Plugins/Online/OnlineSubsystem/Source/Public/Interfaces/OnlineContentRestrictionInterface.h, строка 35 · prototype

```
void IOnlineContentAgeRestriction::QueryContentAgeRestriction(const FUniqueNetId & LocalUserId,const TArray<FString> & RatingBoards,FOnQueryContentAgeRestictionComplete CompletionDelegate)
```

Явное объявление · строки 35–35

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-549747"></a>

## DECLARE_DELEGATE_OneParam

Plugins/Online/OnlineSubsystem/Source/Public/Interfaces/OnlineDeviceNotificationInterface.h, строка 17 · prototype

```
DECLARE_DELEGATE_OneParam(FOnRegisterDeviceComplete,const FOnlineError &)
```

Явное объявление · строки 17–17

```
Объявляет одноадресный делегат. Аргументы объявления — (FOnRegisterDeviceComplete,const FOnlineError &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:48  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-549748"></a>

## DECLARE_DELEGATE_OneParam

Plugins/Online/OnlineSubsystem/Source/Public/Interfaces/OnlineDeviceNotificationInterface.h, строка 24 · prototype

```
DECLARE_DELEGATE_OneParam(FOnUnregisterDeviceByChannelTypeComplete,const FOnlineError &)
```

Явное объявление · строки 24–24

```
Объявляет одноадресный делегат. Аргументы объявления — (FOnUnregisterDeviceByChannelTypeComplete,const FOnlineError &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:48  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-549749"></a>

## IOnlineDeviceNotification::~IOnlineDeviceNotification

Plugins/Online/OnlineSubsystem/Source/Public/Interfaces/OnlineDeviceNotificationInterface.h, строка 32 · prototype

```
IOnlineDeviceNotification::~IOnlineDeviceNotification()
```

Явное объявление · строки 32–32

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-549750"></a>

## IOnlineDeviceNotification::RegisterDevice

Plugins/Online/OnlineSubsystem/Source/Public/Interfaces/OnlineDeviceNotificationInterface.h, строка 42 · prototype

```
void IOnlineDeviceNotification::RegisterDevice(const FUniqueNetId & LocalUserId,const FString & InstanceId,const FString & ChannelType,const FOnRegisterDeviceComplete & Delegate)
```

Явное объявление · строки 42–42

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-549751"></a>

## IOnlineDeviceNotification::UnregisterDeviceByChannelType

Plugins/Online/OnlineSubsystem/Source/Public/Interfaces/OnlineDeviceNotificationInterface.h, строка 52 · prototype

```
void IOnlineDeviceNotification::UnregisterDeviceByChannelType(const FUniqueNetId & LocalUserId,const FString & InstanceId,const FString & ChannelType,const FOnUnregisterDeviceByChannelTypeComplete & Delegate)
```

Явное объявление · строки 52–52

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-549752"></a>

## DECLARE_LOG_CATEGORY_EXTERN

Plugins/Online/OnlineSubsystem/Source/Public/Interfaces/OnlineEntitlementsInterface.h, строка 8 · prototype

```
DECLARE_LOG_CATEGORY_EXTERN(LogOnlineEntitlement,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-328)

<a id="sym-549753"></a>

## FOnlineEntitlement::FOnlineEntitlement

Plugins/Online/OnlineSubsystem/Source/Public/Interfaces/OnlineEntitlementsInterface.h, строка 51 · function

```
FOnlineEntitlement::FOnlineEntitlement()
```

AST · строки 51–55

```
52 Инициализирует — : bIsConsumable(false) , RemainingCount(1) , ConsumedCount(0)
55 Пустое тело функции.
```

<a id="sym-549754"></a>

## FOnlineEntitlement::~FOnlineEntitlement

Plugins/Online/OnlineSubsystem/Source/Public/Interfaces/OnlineEntitlementsInterface.h, строка 57 · prototype

```
FOnlineEntitlement::~FOnlineEntitlement()
```

Явное объявление · строки 57–57

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-549755"></a>

## FOnlineEntitlement::GetAttribute

Plugins/Online/OnlineSubsystem/Source/Public/Interfaces/OnlineEntitlementsInterface.h, строка 62 · function

```
bool FOnlineEntitlement::GetAttribute(const FString & AttrName,FString & OutAttrValue) const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 62–65

```
64 Возвращает false
```

<a id="sym-549756"></a>

## FOnlineEntitlement::operator ==

Plugins/Online/OnlineSubsystem/Source/Public/Interfaces/OnlineEntitlementsInterface.h, строка 70 · function

```
bool FOnlineEntitlement::operator ==(const FOnlineEntitlement & Other) const
```

Результат определяет оператор == для левого операнда Other.Id и правого операнда Id.

AST · строки 70–73

```
72 Возвращает Other.Id == Id
```

<a id="sym-549757"></a>

## DECLARE_MULTICAST_DELEGATE_FourParams

Plugins/Online/OnlineSubsystem/Source/Public/Interfaces/OnlineEntitlementsInterface.h, строка 85 · prototype

```
DECLARE_MULTICAST_DELEGATE_FourParams(FOnQueryEntitlementsComplete,bool,const FUniqueNetId &,const FString &,const FString &)
```

Явное объявление · строки 85–85

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnQueryEntitlementsComplete,bool,const FUniqueNetId &,const FString &,const FString &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:76  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type, Param2Type, Param3Type, Param4Type))
```

<a id="sym-549758"></a>

## IOnlineEntitlements::~IOnlineEntitlements

Plugins/Online/OnlineSubsystem/Source/Public/Interfaces/OnlineEntitlementsInterface.h, строка 94 · prototype

```
IOnlineEntitlements::~IOnlineEntitlements()
```

Явное объявление · строки 94–94

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-549759"></a>

## IOnlineEntitlements::GetEntitlement

Plugins/Online/OnlineSubsystem/Source/Public/Interfaces/OnlineEntitlementsInterface.h, строка 104 · prototype

```
TSharedPtr<FOnlineEntitlement> IOnlineEntitlements::GetEntitlement(const FUniqueNetId & UserId,const FUniqueEntitlementId & EntitlementId)
```

Явное объявление · строки 104–104

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-549760"></a>

## IOnlineEntitlements::GetItemEntitlement

Plugins/Online/OnlineSubsystem/Source/Public/Interfaces/OnlineEntitlementsInterface.h, строка 114 · prototype

```
TSharedPtr<FOnlineEntitlement> IOnlineEntitlements::GetItemEntitlement(const FUniqueNetId & UserId,const FString & ItemId)
```

Явное объявление · строки 114–114

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-549761"></a>

## IOnlineEntitlements::GetAllEntitlements

Plugins/Online/OnlineSubsystem/Source/Public/Interfaces/OnlineEntitlementsInterface.h, строка 123 · prototype

```
void IOnlineEntitlements::GetAllEntitlements(const FUniqueNetId & UserId,const FString & Namespace,TArray<TSharedRef<FOnlineEntitlement>> & OutUserEntitlements)
```

Явное объявление · строки 123–123

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-549762"></a>

## IOnlineEntitlements::QueryEntitlements

Plugins/Online/OnlineSubsystem/Source/Public/Interfaces/OnlineEntitlementsInterface.h, строка 133 · prototype

```
bool IOnlineEntitlements::QueryEntitlements(const FUniqueNetId & UserId,const FString & Namespace,const FPagedQuery & Page=FPagedQuery ())
```

Явное объявление · строки 133–133

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-549763"></a>

## IOnlineEntitlements::DEFINE_ONLINE_DELEGATE_FOUR_PARAM

Plugins/Online/OnlineSubsystem/Source/Public/Interfaces/OnlineEntitlementsInterface.h, строка 143 · prototype

```
IOnlineEntitlements::DEFINE_ONLINE_DELEGATE_FOUR_PARAM(OnQueryEntitlementsComplete,bool,const FUniqueNetId &,const FString &,const FString &)
```

[Одноимённые определения макроса](macros.md#macro-434)

Комментарий исходника

```
Delegate instanced called when enumerating entitlements has completed

@param bWasSuccessful true if server was contacted and a valid result received
@param UserId of the user who was granted entitlements in this callback
@param Namespace optional namespace that was used to query. Empty means all entitlements were queried
@param Error string representing the error condition
```

<a id="sym-549764"></a>

## DECLARE_LOG_CATEGORY_EXTERN

Plugins/Online/OnlineSubsystem/Source/Public/Interfaces/OnlineEventsInterface.h, строка 7 · prototype

```
DECLARE_LOG_CATEGORY_EXTERN(LogOnlineEvents,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-328)

<a id="sym-549765"></a>

## IOnlineEvents::TriggerEvent

Plugins/Online/OnlineSubsystem/Source/Public/Interfaces/OnlineEventsInterface.h, строка 38 · prototype

```
bool IOnlineEvents::TriggerEvent(const FUniqueNetId & PlayerId,const TCHAR * EventName,const FOnlineEventParms & Parms)
```

Явное объявление · строки 38–38

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-549766"></a>

## IOnlineEvents::SetPlayerSessionId

Plugins/Online/OnlineSubsystem/Source/Public/Interfaces/OnlineEventsInterface.h, строка 46 · prototype

```
void IOnlineEvents::SetPlayerSessionId(const FUniqueNetId & PlayerId,const FGuid & PlayerSessionId)
```

Явное объявление · строки 46–46

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-549767"></a>

## DECLARE_LOG_CATEGORY_EXTERN

Plugins/Online/OnlineSubsystem/Source/Public/Interfaces/OnlineExternalUIInterface.h, строка 10 · prototype

```
DECLARE_LOG_CATEGORY_EXTERN(LogOnlineExternalUI,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-328)

<a id="sym-549768"></a>

## DECLARE_MULTICAST_DELEGATE_OneParam

Plugins/Online/OnlineSubsystem/Source/Public/Interfaces/OnlineExternalUIInterface.h, строка 38 · prototype

```
DECLARE_MULTICAST_DELEGATE_OneParam(FOnExternalUIChange,bool)
```

Явное объявление · строки 38–38

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnExternalUIChange,bool). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:49  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-549769"></a>

## FLoginFlowResult::FLoginFlowResult

Plugins/Online/OnlineSubsystem/Source/Public/Interfaces/OnlineExternalUIInterface.h, строка 47 · function

```
FLoginFlowResult::FLoginFlowResult()
```

AST · строки 47–50

```
48 Инициализирует — : Error(EOnlineErrorResult::Unknown) , NumericErrorCode(0)
50 Пустое тело функции.
```

<a id="sym-549770"></a>

## FLoginFlowResult::IsValid

Plugins/Online/OnlineSubsystem/Source/Public/Interfaces/OnlineExternalUIInterface.h, строка 60 · function

```
bool FLoginFlowResult::IsValid() const
```

AST · строки 60–60

```
60 Возвращает !Token.IsEmpty()
```

<a id="sym-549771"></a>

## FLoginFlowResult::IsComplete

Plugins/Online/OnlineSubsystem/Source/Public/Interfaces/OnlineExternalUIInterface.h, строка 63 · function

```
bool FLoginFlowResult::IsComplete() const
```

AST · строки 63–68

```
65 Объявляет — const bool bSuccess = Error.WasSuccessful() && !Token.IsEmpty();
66 Объявляет — const bool bError = !Error.WasSuccessful() && NumericErrorCode;
67 Возвращает bSuccess || bError
```

<a id="sym-549772"></a>

## FLoginFlowResult::ToDebugString

Plugins/Online/OnlineSubsystem/Source/Public/Interfaces/OnlineExternalUIInterface.h, строка 70 · function

```
FString FLoginFlowResult::ToDebugString() const
```

AST · строки 70–77

```
72 Ветка препроцессора — #if UE_BUILD_SHIPPING
73   Возвращает FString::Printf(TEXT("Token: [REDACTED] Code: %d Error: %s"), NumericErrorCode, *Error.ToLogString())
74   Ветка препроцессора — #else
75     Возвращает FString::Printf(TEXT("Token: %s Code: %d Error: %s"), *Token, NumericErrorCode, *Error.ToLogString())
```

<a id="sym-549773"></a>

## DECLARE_DELEGATE_OneParam

Plugins/Online/OnlineSubsystem/Source/Public/Interfaces/OnlineExternalUIInterface.h, строка 85 · prototype

```
DECLARE_DELEGATE_OneParam(FOnLoginFlowComplete,const FLoginFlowResult &)
```

Явное объявление · строки 85–85

```
Объявляет одноадресный делегат. Аргументы объявления — (FOnLoginFlowComplete,const FLoginFlowResult &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:48  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-549774"></a>

## DECLARE_DELEGATE_RetVal_OneParam

Plugins/Online/OnlineSubsystem/Source/Public/Interfaces/OnlineExternalUIInterface.h, строка 94 · prototype

```
DECLARE_DELEGATE_RetVal_OneParam(FLoginFlowResult,FOnLoginRedirectURL,const FString &)
```

Явное объявление · строки 94–94

```
Объявляет одноадресный делегат. Аргументы объявления — (FLoginFlowResult,FOnLoginRedirectURL,const FString &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:54  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, ReturnValueType(Param1Type))
```

<a id="sym-549775"></a>

## DECLARE_MULTICAST_DELEGATE_FourParams

Plugins/Online/OnlineSubsystem/Source/Public/Interfaces/OnlineExternalUIInterface.h, строка 104 · prototype

```
DECLARE_MULTICAST_DELEGATE_FourParams(FOnLoginFlowUIRequired,const FString &,const FOnLoginRedirectURL &,const FOnLoginFlowComplete &,bool &)
```

Явное объявление · строки 104–104

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnLoginFlowUIRequired,const FString &,const FOnLoginRedirectURL &,const FOnLoginFlowComplete &,bool &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:76  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type, Param2Type, Param3Type, Param4Type))
```

<a id="sym-549776"></a>

## DECLARE_MULTICAST_DELEGATE_FourParams

Plugins/Online/OnlineSubsystem/Source/Public/Interfaces/OnlineExternalUIInterface.h, строка 118 · prototype

```
DECLARE_MULTICAST_DELEGATE_FourParams(FOnCreateAccountFlowUIRequired,const FString &,const FOnLoginRedirectURL &,const FOnLoginFlowComplete &,bool &)
```

Явное объявление · строки 118–118

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnCreateAccountFlowUIRequired,const FString &,const FOnLoginRedirectURL &,const FOnLoginFlowComplete &,bool &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:76  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type, Param2Type, Param3Type, Param4Type))
```

<a id="sym-549777"></a>

## DECLARE_DELEGATE_ThreeParams

Plugins/Online/OnlineSubsystem/Source/Public/Interfaces/OnlineExternalUIInterface.h, строка 128 · prototype

```
DECLARE_DELEGATE_ThreeParams(FOnLoginUIClosedDelegate,FUniqueNetIdPtr,const int,const FOnlineError &)
```

Явное объявление · строки 128–128

```
Объявляет одноадресный делегат. Аргументы объявления — (FOnLoginUIClosedDelegate,FUniqueNetIdPtr,const int,const FOnlineError &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:66  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void(Param1Type, Param2Type, Param3Type))
```

<a id="sym-549778"></a>

## DECLARE_DELEGATE_ThreeParams

Plugins/Online/OnlineSubsystem/Source/Public/Interfaces/OnlineExternalUIInterface.h, строка 137 · prototype

```
DECLARE_DELEGATE_ThreeParams(FOnAccountCreationUIClosedDelegate,const int,const FOnlineAccountCredentials &,const FOnlineError &)
```

Явное объявление · строки 137–137

```
Объявляет одноадресный делегат. Аргументы объявления — (FOnAccountCreationUIClosedDelegate,const int,const FOnlineAccountCredentials &,const FOnlineError &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:66  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void(Param1Type, Param2Type, Param3Type))
```

<a id="sym-549779"></a>

## DECLARE_DELEGATE_OneParam

Plugins/Online/OnlineSubsystem/Source/Public/Interfaces/OnlineExternalUIInterface.h, строка 144 · prototype

```
DECLARE_DELEGATE_OneParam(FOnShowWebUrlClosedDelegate,const FString &)
```

Явное объявление · строки 144–144

```
Объявляет одноадресный делегат. Аргументы объявления — (FOnShowWebUrlClosedDelegate,const FString &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:48  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-549780"></a>

## DECLARE_DELEGATE_OneParam

Plugins/Online/OnlineSubsystem/Source/Public/Interfaces/OnlineExternalUIInterface.h, строка 151 · prototype

```
DECLARE_DELEGATE_OneParam(FOnShowStoreUIClosedDelegate,bool)
```

Явное объявление · строки 151–151

```
Объявляет одноадресный делегат. Аргументы объявления — (FOnShowStoreUIClosedDelegate,bool). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:48  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-549781"></a>

## DECLARE_DELEGATE_OneParam

Plugins/Online/OnlineSubsystem/Source/Public/Interfaces/OnlineExternalUIInterface.h, строка 158 · prototype

```
DECLARE_DELEGATE_OneParam(FOnShowSendMessageUIClosedDelegate,bool)
```

Явное объявление · строки 158–158

```
Объявляет одноадресный делегат. Аргументы объявления — (FOnShowSendMessageUIClosedDelegate,bool). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:48  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-549782"></a>

## DECLARE_DELEGATE

Plugins/Online/OnlineSubsystem/Source/Public/Interfaces/OnlineExternalUIInterface.h, строка 163 · prototype

```
DECLARE_DELEGATE(FOnProfileUIClosedDelegate)
```

Явное объявление · строки 163–163

```
Объявляет одноадресный делегат. Аргументы объявления — (FOnProfileUIClosedDelegate). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:20  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void())
```

<a id="sym-549783"></a>

## FShowWebUrlParams::FShowWebUrlParams

Plugins/Online/OnlineSubsystem/Source/Public/Interfaces/OnlineExternalUIInterface.h, строка 194 · function

```
FShowWebUrlParams::FShowWebUrlParams(bool InbEmbedded,int32 InOffsetX,int32 InOffsetY,int32 InSizeX,int32 InSizeY)
```

AST · строки 194–204

```
195 Инициализирует — : bEmbedded(InbEmbedded) , bShowCloseButton(false) , bShowBackground(false) , bHideCursor(false) , bResetCookies(false) , OffsetX(InOffsetX) , OffsetY(InOffsetY) , SizeX(InSizeX) , SizeY(InSizeY)
204 Пустое тело функции.
```

<a id="sym-549784"></a>

## FShowWebUrlParams::FShowWebUrlParams

Plugins/Online/OnlineSubsystem/Source/Public/Interfaces/OnlineExternalUIInterface.h, строка 209 · function

```
FShowWebUrlParams::FShowWebUrlParams()
```

AST · строки 209–219

```
210 Инициализирует — : bEmbedded(false) , bShowCloseButton(false) , bShowBackground(false) , bHideCursor(false) , bResetCookies(false) , OffsetX(0) , OffsetY(0) , SizeX(0) , SizeY(0)
219 Пустое тело функции.
```

<a id="sym-549785"></a>

## FShowStoreParams::FShowStoreParams

Plugins/Online/OnlineSubsystem/Source/Public/Interfaces/OnlineExternalUIInterface.h, строка 238 · function

```
FShowStoreParams::FShowStoreParams(const FString & InCategory=FString ())
```

AST · строки 238–241

```
239 Инициализирует — : Category(InCategory) , bAddToCart(false)
241 Пустое тело функции.
```

<a id="sym-549786"></a>

## FShowSendMessageParams::FShowSendMessageParams

Plugins/Online/OnlineSubsystem/Source/Public/Interfaces/OnlineExternalUIInterface.h, строка 260 · function

```
FShowSendMessageParams::FShowSendMessageParams()
```

AST · строки 260–262

```
261 Инициализирует — : MaxRecipients(1)
262 Пустое тело функции.
```

<a id="sym-549787"></a>

## IOnlineExternalUI::IOnlineExternalUI

Plugins/Online/OnlineSubsystem/Source/Public/Interfaces/OnlineExternalUIInterface.h, строка 290 · function

```
IOnlineExternalUI::IOnlineExternalUI()
```

AST · строки 290–290

```
290 Пустое тело функции.
```

<a id="sym-549788"></a>

## IOnlineExternalUI::~IOnlineExternalUI

Plugins/Online/OnlineSubsystem/Source/Public/Interfaces/OnlineExternalUIInterface.h, строка 293 · prototype

```
IOnlineExternalUI::~IOnlineExternalUI()
```

Явное объявление · строки 293–293

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-549789"></a>

## IOnlineExternalUI::ShowLoginUI

Plugins/Online/OnlineSubsystem/Source/Public/Interfaces/OnlineExternalUIInterface.h, строка 307 · prototype

```
bool IOnlineExternalUI::ShowLoginUI(const int ControllerIndex,bool bShowOnlineOnly,bool bShowSkipButton,const FOnLoginUIClosedDelegate & Delegate=FOnLoginUIClosedDelegate ())
```

Явное объявление · строки 307–307

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-549790"></a>

## IOnlineExternalUI::ShowAccountCreationUI

Plugins/Online/OnlineSubsystem/Source/Public/Interfaces/OnlineExternalUIInterface.h, строка 318 · prototype

```
bool IOnlineExternalUI::ShowAccountCreationUI(const int ControllerIndex,const FOnAccountCreationUIClosedDelegate & Delegate=FOnAccountCreationUIClosedDelegate ())
```

Явное объявление · строки 318–318

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-549791"></a>

## IOnlineExternalUI::ShowFriendsUI

Plugins/Online/OnlineSubsystem/Source/Public/Interfaces/OnlineExternalUIInterface.h, строка 327 · prototype

```
bool IOnlineExternalUI::ShowFriendsUI(int32 LocalUserNum)
```

Явное объявление · строки 327–327

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-549792"></a>

## IOnlineExternalUI::ShowInviteUI

Plugins/Online/OnlineSubsystem/Source/Public/Interfaces/OnlineExternalUIInterface.h, строка 337 · prototype

```
bool IOnlineExternalUI::ShowInviteUI(int32 LocalUserNum,FName SessionName=NAME_GameSession)
```

Явное объявление · строки 337–337

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-549793"></a>

## IOnlineExternalUI::ShowAchievementsUI

Plugins/Online/OnlineSubsystem/Source/Public/Interfaces/OnlineExternalUIInterface.h, строка 346 · prototype

```
bool IOnlineExternalUI::ShowAchievementsUI(int32 LocalUserNum)
```

Явное объявление · строки 346–346

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-549794"></a>

## IOnlineExternalUI::ShowLeaderboardUI

Plugins/Online/OnlineSubsystem/Source/Public/Interfaces/OnlineExternalUIInterface.h, строка 355 · prototype

```
bool IOnlineExternalUI::ShowLeaderboardUI(const FString & LeaderboardName)
```

Явное объявление · строки 355–355

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-549795"></a>

## IOnlineExternalUI::ShowWebURL

Plugins/Online/OnlineSubsystem/Source/Public/Interfaces/OnlineExternalUIInterface.h, строка 365 · prototype

```
bool IOnlineExternalUI::ShowWebURL(const FString & Url,const FShowWebUrlParams & ShowParams,const FOnShowWebUrlClosedDelegate & Delegate=FOnShowWebUrlClosedDelegate ())
```

Явное объявление · строки 365–365

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-549796"></a>

## IOnlineExternalUI::CloseWebURL

Plugins/Online/OnlineSubsystem/Source/Public/Interfaces/OnlineExternalUIInterface.h, строка 372 · prototype

```
bool IOnlineExternalUI::CloseWebURL()
```

Явное объявление · строки 372–372

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-549797"></a>

## IOnlineExternalUI::ShowProfileUI

Plugins/Online/OnlineSubsystem/Source/Public/Interfaces/OnlineExternalUIInterface.h, строка 382 · prototype

```
bool IOnlineExternalUI::ShowProfileUI(const FUniqueNetId & Requestor,const FUniqueNetId & Requestee,const FOnProfileUIClosedDelegate & Delegate=FOnProfileUIClosedDelegate ())
```

Явное объявление · строки 382–382

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-549798"></a>

## IOnlineExternalUI::ShowAccountUpgradeUI

Plugins/Online/OnlineSubsystem/Source/Public/Interfaces/OnlineExternalUIInterface.h, строка 391 · prototype

```
bool IOnlineExternalUI::ShowAccountUpgradeUI(const FUniqueNetId & UniqueId)
```

Явное объявление · строки 391–391

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-549799"></a>

## IOnlineExternalUI::ShowStoreUI

Plugins/Online/OnlineSubsystem/Source/Public/Interfaces/OnlineExternalUIInterface.h, строка 401 · prototype

```
bool IOnlineExternalUI::ShowStoreUI(int32 LocalUserNum,const FShowStoreParams & ShowParams,const FOnShowStoreUIClosedDelegate & Delegate=FOnShowStoreUIClosedDelegate ())
```

Явное объявление · строки 401–401

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-549800"></a>

## IOnlineExternalUI::ShowSendMessageUI

Plugins/Online/OnlineSubsystem/Source/Public/Interfaces/OnlineExternalUIInterface.h, строка 411 · prototype

```
bool IOnlineExternalUI::ShowSendMessageUI(int32 LocalUserNum,const FShowSendMessageParams & ShowParams,const FOnShowSendMessageUIClosedDelegate & Delegate=FOnShowSendMessageUIClosedDelegate ())
```

Явное объявление · строки 411–411

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-549801"></a>

## IOnlineExternalUI::ShowSendMessageToUserUI

Plugins/Online/OnlineSubsystem/Source/Public/Interfaces/OnlineExternalUIInterface.h, строка 423 · function

```
bool IOnlineExternalUI::ShowSendMessageToUserUI(int32 LocalUserNum,const FUniqueNetId & Recipient,const FShowSendMessageParams & ShowParams,const FOnShowSendMessageUIClosedDelegate & Delegate=FOnShowSendMessageUIClosedDelegate ())
```

AST · строки 423–428

```
425 Вызывает UE_LOGF(LogOnlineExternalUI, Warning, "ShowSendMessageToUserUI is not implemented on this platform!")
426 Вызывает Delegate.ExecuteIfBound(false)
427 Возвращает false
```

<a id="sym-549802"></a>

## IOnlineExternalUI::ShowPlatformMessageBox

Plugins/Online/OnlineSubsystem/Source/Public/Interfaces/OnlineExternalUIInterface.h, строка 436 · function

```
bool IOnlineExternalUI::ShowPlatformMessageBox(const FUniqueNetId & UserId,EPlatformMessageType MessageType)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 436–436

```
436 Возвращает false
```

<a id="sym-549803"></a>

## IOnlineExternalUI::ReportEnterInGameStoreUI

Plugins/Online/OnlineSubsystem/Source/Public/Interfaces/OnlineExternalUIInterface.h, строка 441 · function

```
void IOnlineExternalUI::ReportEnterInGameStoreUI()
```

AST · строки 441–441

```
441 Пустое тело функции.
```

<a id="sym-549804"></a>

## IOnlineExternalUI::ReportExitInGameStoreUI

Plugins/Online/OnlineSubsystem/Source/Public/Interfaces/OnlineExternalUIInterface.h, строка 446 · function

```
void IOnlineExternalUI::ReportExitInGameStoreUI()
```

AST · строки 446–446

```
446 Пустое тело функции.
```

<a id="sym-549805"></a>

## IOnlineExternalUI::DEFINE_ONLINE_DELEGATE_ONE_PARAM

Plugins/Online/OnlineSubsystem/Source/Public/Interfaces/OnlineExternalUIInterface.h, строка 453 · prototype

```
IOnlineExternalUI::DEFINE_ONLINE_DELEGATE_ONE_PARAM(OnExternalUIChange,bool)
```

[Одноимённые определения макроса](macros.md#macro-435)

Комментарий исходника

```
Delegate called when the external UI is opened or closed

@param bIsOpening state of the external UI
```

<a id="sym-549806"></a>

## IOnlineExternalUI::DEFINE_ONLINE_DELEGATE_FOUR_PARAM

Plugins/Online/OnlineSubsystem/Source/Public/Interfaces/OnlineExternalUIInterface.h, строка 458 · prototype

```
IOnlineExternalUI::DEFINE_ONLINE_DELEGATE_FOUR_PARAM(OnLoginFlowUIRequired,const FString &,const FOnLoginRedirectURL &,const FOnLoginFlowComplete &,bool &)
```

[Одноимённые определения макроса](macros.md#macro-434)

Комментарий исходника

```
Delegate called when the online subsystem requires an external UI to handle login flow
```

<a id="sym-549807"></a>

## IOnlineExternalUI::DEFINE_ONLINE_DELEGATE_FOUR_PARAM

Plugins/Online/OnlineSubsystem/Source/Public/Interfaces/OnlineExternalUIInterface.h, строка 462 · prototype

```
IOnlineExternalUI::DEFINE_ONLINE_DELEGATE_FOUR_PARAM(OnCreateAccountFlowUIRequired,const FString &,const FOnLoginRedirectURL &,const FOnLoginFlowComplete &,bool &)
```

[Одноимённые определения макроса](macros.md#macro-434)

Комментарий исходника

```
Delegate called when the online subsystem requires an external UI to handle account creation
```

<a id="sym-549808"></a>

## DECLARE_LOG_CATEGORY_EXTERN

Plugins/Online/OnlineSubsystem/Source/Public/Interfaces/OnlineFriendsInterface.h, строка 11 · prototype

```
DECLARE_LOG_CATEGORY_EXTERN(LogOnlineFriend,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-328)

<a id="sym-549809"></a>

## EFriendsLists::ToString

Plugins/Online/OnlineSubsystem/Source/Public/Interfaces/OnlineFriendsInterface.h, строка 39 · function

```
const TCHAR * EFriendsLists::ToString(EFriendsLists::Type EnumVal)
```

AST · строки 39–53

```
41 Выбор ветви — switch (EnumVal)
43   Ветка Default
44     Возвращает TEXT("default")
45   Ветка OnlinePlayers
46     Возвращает TEXT("onlinePlayers")
47   Ветка InGamePlayers
48     Возвращает TEXT("inGamePlayers")
49   Ветка InGameAndSessionPlayers
50     Возвращает TEXT("inGameAndSessionPlayers")
52 Возвращает TEXT("")
```

<a id="sym-549810"></a>

## EFriendsLists::FromString

Plugins/Online/OnlineSubsystem/Source/Public/Interfaces/OnlineFriendsInterface.h, строка 56 · function

```
bool EFriendsLists::FromString(EFriendsLists::Type & OutEnum,const TCHAR * InString)
```

AST · строки 56–81

```
58 Если (FCString::Stricmp(InString, TEXT("default")) == 0)
60   Записывает в OutEnum значение EFriendsLists::Type::Default
62 Иначе
62   Если (FCString::Stricmp(InString, TEXT("onlinePlayers")) == 0)
64     Записывает в OutEnum значение EFriendsLists::Type::OnlinePlayers
66   Иначе
66     Если (FCString::Stricmp(InString, TEXT("inGamePlayers")) == 0)
68       Записывает в OutEnum значение EFriendsLists::Type::InGamePlayers
70     Иначе
70       Если (FCString::Stricmp(InString, TEXT("inGameAndSessionPlayers")) == 0)
72         Записывает в OutEnum значение EFriendsLists::Type::InGameAndSessionPlayers
74       Иначе
76         Вызывает checkNoEntry()
77         Возвращает false
80 Возвращает true
```

<a id="sym-549811"></a>

## FFriendSettings::FFriendSettings

Plugins/Online/OnlineSubsystem/Source/Public/Interfaces/OnlineFriendsInterface.h, строка 89 · function

```
FFriendSettings::FFriendSettings()
```

AST · строки 89–89

```
89 Пустое тело функции.
```

<a id="sym-549812"></a>

## FFriendSettings::~FFriendSettings

Plugins/Online/OnlineSubsystem/Source/Public/Interfaces/OnlineFriendsInterface.h, строка 91 · prototype

```
FFriendSettings::~FFriendSettings()
```

Явное объявление · строки 91–91

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-549813"></a>

## FFriendSettings::GetSettingValue

Plugins/Online/OnlineSubsystem/Source/Public/Interfaces/OnlineFriendsInterface.h, строка 93 · function

```
bool FFriendSettings::GetSettingValue(const FString & SettingName,FString & Value) const
```

AST · строки 93–102

```
95 Если (const FString* Result = SettingsMap.Find(SettingName))
97   Записывает в Value значение *Result
98   Возвращает true
101 Возвращает false
```

<a id="sym-549814"></a>

## FFriendSettings::SetSettingValue

Plugins/Online/OnlineSubsystem/Source/Public/Interfaces/OnlineFriendsInterface.h, строка 104 · function

```
void FFriendSettings::SetSettingValue(const FString & SettingName,const FString & Value)
```

Передаёт управление SettingsMap.Add с аргументами SettingName, Value. Сам вызов записан как отдельная инструкция.

AST · строки 104–107

```
106 Вызывает SettingsMap.Add(SettingName, Value)
```

<a id="sym-549815"></a>

## FReportPlayedWithUser::FReportPlayedWithUser

Plugins/Online/OnlineSubsystem/Source/Public/Interfaces/OnlineFriendsInterface.h, строка 127 · prototype

```
FReportPlayedWithUser::FReportPlayedWithUser()
```

Явное объявление · строки 127–127

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-549816"></a>

## FReportPlayedWithUser::FReportPlayedWithUser

Plugins/Online/OnlineSubsystem/Source/Public/Interfaces/OnlineFriendsInterface.h, строка 128 · function

```
FReportPlayedWithUser::FReportPlayedWithUser(const FUniqueNetIdRef & InUserId,const FString & InPresenceStr,ERecentPlayerEncounterType InEncounterType=ERecentPlayerEncounterType::Default)
```

AST · строки 128–133

```
129 Инициализирует — : UserId(InUserId) , PresenceStr(InPresenceStr) , EncounterType(InEncounterType)
132 Пустое тело функции.
```

<a id="sym-549817"></a>

## DECLARE_MULTICAST_DELEGATE

Plugins/Online/OnlineSubsystem/Source/Public/Interfaces/OnlineFriendsInterface.h, строка 146 · prototype

```
DECLARE_MULTICAST_DELEGATE(FOnFriendsChange)
```

Явное объявление · строки 146–146

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnFriendsChange). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:23  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void())
```

<a id="sym-549818"></a>

## DECLARE_MULTICAST_DELEGATE

Plugins/Online/OnlineSubsystem/Source/Public/Interfaces/OnlineFriendsInterface.h, строка 152 · prototype

```
DECLARE_MULTICAST_DELEGATE(FOnOutgoingInviteSent)
```

Явное объявление · строки 152–152

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnOutgoingInviteSent). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:23  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void())
```

<a id="sym-549819"></a>

## DECLARE_DELEGATE_FourParams

Plugins/Online/OnlineSubsystem/Source/Public/Interfaces/OnlineFriendsInterface.h, строка 163 · prototype

```
DECLARE_DELEGATE_FourParams(FOnReadFriendsListComplete,int32,bool,const FString &,const FString &)
```

Явное объявление · строки 163–163

```
Объявляет одноадресный делегат. Аргументы объявления — (FOnReadFriendsListComplete,int32,bool,const FString &,const FString &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:75  UE_PRIVATE_DECLARE_DELEGATE( DelegateName, void(Param1Type, Param2Type, Param3Type, Param4Type))
```

<a id="sym-549820"></a>

## DECLARE_DELEGATE_FourParams

Plugins/Online/OnlineSubsystem/Source/Public/Interfaces/OnlineFriendsInterface.h, строка 173 · prototype

```
DECLARE_DELEGATE_FourParams(FOnDeleteFriendsListComplete,int32,bool,const FString &,const FString &)
```

Явное объявление · строки 173–173

```
Объявляет одноадресный делегат. Аргументы объявления — (FOnDeleteFriendsListComplete,int32,bool,const FString &,const FString &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:75  UE_PRIVATE_DECLARE_DELEGATE( DelegateName, void(Param1Type, Param2Type, Param3Type, Param4Type))
```

<a id="sym-549821"></a>

## DECLARE_DELEGATE_FiveParams

Plugins/Online/OnlineSubsystem/Source/Public/Interfaces/OnlineFriendsInterface.h, строка 184 · prototype

```
DECLARE_DELEGATE_FiveParams(FOnSendInviteComplete,int32,bool,const FUniqueNetId &,const FString &,const FString &)
```

Явное объявление · строки 184–184

```
Объявляет одноадресный делегат. Аргументы объявления — (FOnSendInviteComplete,int32,bool,const FUniqueNetId &,const FString &,const FString &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:84  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void(Param1Type, Param2Type, Param3Type, Param4Type, Param5Type))
```

<a id="sym-549822"></a>

## DECLARE_DELEGATE_FiveParams

Plugins/Online/OnlineSubsystem/Source/Public/Interfaces/OnlineFriendsInterface.h, строка 195 · prototype

```
DECLARE_DELEGATE_FiveParams(FOnAcceptInviteComplete,int32,bool,const FUniqueNetId &,const FString &,const FString &)
```

Явное объявление · строки 195–195

```
Объявляет одноадресный делегат. Аргументы объявления — (FOnAcceptInviteComplete,int32,bool,const FUniqueNetId &,const FString &,const FString &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:84  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void(Param1Type, Param2Type, Param3Type, Param4Type, Param5Type))
```

<a id="sym-549823"></a>

## DECLARE_MULTICAST_DELEGATE_FiveParams

Plugins/Online/OnlineSubsystem/Source/Public/Interfaces/OnlineFriendsInterface.h, строка 206 · prototype

```
DECLARE_MULTICAST_DELEGATE_FiveParams(FOnRejectInviteComplete,int32,bool,const FUniqueNetId &,const FString &,const FString &)
```

Явное объявление · строки 206–206

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnRejectInviteComplete,int32,bool,const FUniqueNetId &,const FString &,const FString &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:85  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type, Param2Type, Param3Type, Param4Type, Param5Type))
```

<a id="sym-549824"></a>

## DECLARE_DELEGATE_FourParams

Plugins/Online/OnlineSubsystem/Source/Public/Interfaces/OnlineFriendsInterface.h, строка 217 · prototype

```
DECLARE_DELEGATE_FourParams(FOnSetFriendAliasComplete,int32,const FUniqueNetId &,const FString &,const FOnlineError &)
```

Явное объявление · строки 217–217

```
Объявляет одноадресный делегат. Аргументы объявления — (FOnSetFriendAliasComplete,int32,const FUniqueNetId &,const FString &,const FOnlineError &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:75  UE_PRIVATE_DECLARE_DELEGATE( DelegateName, void(Param1Type, Param2Type, Param3Type, Param4Type))
```

<a id="sym-549825"></a>

## DECLARE_DELEGATE_FourParams

Plugins/Online/OnlineSubsystem/Source/Public/Interfaces/OnlineFriendsInterface.h, строка 227 · prototype

```
DECLARE_DELEGATE_FourParams(FOnDeleteFriendAliasComplete,int32,const FUniqueNetId &,const FString &,const FOnlineError &)
```

Явное объявление · строки 227–227

```
Объявляет одноадресный делегат. Аргументы объявления — (FOnDeleteFriendAliasComplete,int32,const FUniqueNetId &,const FString &,const FOnlineError &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:75  UE_PRIVATE_DECLARE_DELEGATE( DelegateName, void(Param1Type, Param2Type, Param3Type, Param4Type))
```

<a id="sym-549826"></a>

## DECLARE_MULTICAST_DELEGATE_FiveParams

Plugins/Online/OnlineSubsystem/Source/Public/Interfaces/OnlineFriendsInterface.h, строка 238 · prototype

```
DECLARE_MULTICAST_DELEGATE_FiveParams(FOnDeleteFriendComplete,int32,bool,const FUniqueNetId &,const FString &,const FString &)
```

Явное объявление · строки 238–238

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnDeleteFriendComplete,int32,bool,const FUniqueNetId &,const FString &,const FString &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:85  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type, Param2Type, Param3Type, Param4Type, Param5Type))
```

<a id="sym-549827"></a>

## DECLARE_MULTICAST_DELEGATE_FiveParams

Plugins/Online/OnlineSubsystem/Source/Public/Interfaces/OnlineFriendsInterface.h, строка 250 · prototype

```
DECLARE_MULTICAST_DELEGATE_FiveParams(FOnBlockedPlayerComplete,int32,bool,const FUniqueNetId &,const FString &,const FString &)
```

Явное объявление · строки 250–250

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnBlockedPlayerComplete,int32,bool,const FUniqueNetId &,const FString &,const FString &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:85  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type, Param2Type, Param3Type, Param4Type, Param5Type))
```

<a id="sym-549828"></a>

## DECLARE_MULTICAST_DELEGATE_FiveParams

Plugins/Online/OnlineSubsystem/Source/Public/Interfaces/OnlineFriendsInterface.h, строка 262 · prototype

```
DECLARE_MULTICAST_DELEGATE_FiveParams(FOnUnblockedPlayerComplete,int32,bool,const FUniqueNetId &,const FString &,const FString &)
```

Явное объявление · строки 262–262

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnUnblockedPlayerComplete,int32,bool,const FUniqueNetId &,const FString &,const FString &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:85  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type, Param2Type, Param3Type, Param4Type, Param5Type))
```

<a id="sym-549829"></a>

## DECLARE_MULTICAST_DELEGATE_TwoParams

Plugins/Online/OnlineSubsystem/Source/Public/Interfaces/OnlineFriendsInterface.h, строка 271 · prototype

```
DECLARE_MULTICAST_DELEGATE_TwoParams(FOnBlockListChange,int32,const FString &)
```

Явное объявление · строки 271–271

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnBlockListChange,int32,const FString &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:58  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type, Param2Type))
```

<a id="sym-549830"></a>

## DECLARE_MULTICAST_DELEGATE_FourParams

Plugins/Online/OnlineSubsystem/Source/Public/Interfaces/OnlineFriendsInterface.h, строка 282 · prototype

```
DECLARE_MULTICAST_DELEGATE_FourParams(FOnQueryRecentPlayersComplete,const FUniqueNetId &,const FString &,bool,const FString &)
```

Явное объявление · строки 282–282

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnQueryRecentPlayersComplete,const FUniqueNetId &,const FString &,bool,const FString &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:76  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type, Param2Type, Param3Type, Param4Type))
```

<a id="sym-549831"></a>

## DECLARE_DELEGATE_TwoParams

Plugins/Online/OnlineSubsystem/Source/Public/Interfaces/OnlineFriendsInterface.h, строка 291 · prototype

```
DECLARE_DELEGATE_TwoParams(FOnAddRecentPlayersComplete,const FUniqueNetId &,const FOnlineError &)
```

Явное объявление · строки 291–291

```
Объявляет одноадресный делегат. Аргументы объявления — (FOnAddRecentPlayersComplete,const FUniqueNetId &,const FOnlineError &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:57  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void(Param1Type, Param2Type))
```

<a id="sym-549832"></a>

## DECLARE_MULTICAST_DELEGATE_TwoParams

Plugins/Online/OnlineSubsystem/Source/Public/Interfaces/OnlineFriendsInterface.h, строка 299 · prototype

```
DECLARE_MULTICAST_DELEGATE_TwoParams(FOnRecentPlayersAdded,const FUniqueNetId &,const TArray<TSharedRef<FOnlineRecentPlayer>> &)
```

Явное объявление · строки 299–299

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnRecentPlayersAdded,const FUniqueNetId &,const TArray<TSharedRef<FOnlineRecentPlayer>> &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:58  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type, Param2Type))
```

<a id="sym-549833"></a>

## DECLARE_MULTICAST_DELEGATE_ThreeParams

Plugins/Online/OnlineSubsystem/Source/Public/Interfaces/OnlineFriendsInterface.h, строка 309 · prototype

```
DECLARE_MULTICAST_DELEGATE_ThreeParams(FOnQueryBlockedPlayersComplete,const FUniqueNetId &,bool,const FString &)
```

Явное объявление · строки 309–309

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnQueryBlockedPlayersComplete,const FUniqueNetId &,bool,const FString &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:67  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type, Param2Type, Param3Type))
```

<a id="sym-549834"></a>

## DECLARE_DELEGATE_ThreeParams

Plugins/Online/OnlineSubsystem/Source/Public/Interfaces/OnlineFriendsInterface.h, строка 319 · prototype

```
DECLARE_DELEGATE_ThreeParams(FOnQueryFriendSettingsComplete,const FUniqueNetId &,bool,const FString &)
```

Явное объявление · строки 319–319

```
Объявляет одноадресный делегат. Аргументы объявления — (FOnQueryFriendSettingsComplete,const FUniqueNetId &,bool,const FString &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:66  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void(Param1Type, Param2Type, Param3Type))
```

<a id="sym-549835"></a>

## DECLARE_DELEGATE_ThreeParams

Plugins/Online/OnlineSubsystem/Source/Public/Interfaces/OnlineFriendsInterface.h, строка 328 · prototype

```
DECLARE_DELEGATE_ThreeParams(FOnSetFriendSettingsComplete,const FUniqueNetId &,bool,const FString &)
```

Явное объявление · строки 328–328

```
Объявляет одноадресный делегат. Аргументы объявления — (FOnSetFriendSettingsComplete,const FUniqueNetId &,bool,const FString &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:66  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void(Param1Type, Param2Type, Param3Type))
```

<a id="sym-549836"></a>

## DECLARE_MULTICAST_DELEGATE_TwoParams

Plugins/Online/OnlineSubsystem/Source/Public/Interfaces/OnlineFriendsInterface.h, строка 336 · prototype

```
DECLARE_MULTICAST_DELEGATE_TwoParams(FOnInviteReceived,const FUniqueNetId &,const FUniqueNetId &)
```

Явное объявление · строки 336–336

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnInviteReceived,const FUniqueNetId &,const FUniqueNetId &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:58  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type, Param2Type))
```

<a id="sym-549837"></a>

## DECLARE_MULTICAST_DELEGATE_TwoParams

Plugins/Online/OnlineSubsystem/Source/Public/Interfaces/OnlineFriendsInterface.h, строка 345 · prototype

```
DECLARE_MULTICAST_DELEGATE_TwoParams(FOnInviteAccepted,const FUniqueNetId &,const FUniqueNetId &)
```

Явное объявление · строки 345–345

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnInviteAccepted,const FUniqueNetId &,const FUniqueNetId &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:58  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type, Param2Type))
```

<a id="sym-549838"></a>

## DECLARE_MULTICAST_DELEGATE_TwoParams

Plugins/Online/OnlineSubsystem/Source/Public/Interfaces/OnlineFriendsInterface.h, строка 354 · prototype

```
DECLARE_MULTICAST_DELEGATE_TwoParams(FOnInviteRejected,const FUniqueNetId &,const FUniqueNetId &)
```

Явное объявление · строки 354–354

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnInviteRejected,const FUniqueNetId &,const FUniqueNetId &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:58  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type, Param2Type))
```

<a id="sym-549839"></a>

## DECLARE_MULTICAST_DELEGATE_TwoParams

Plugins/Online/OnlineSubsystem/Source/Public/Interfaces/OnlineFriendsInterface.h, строка 363 · prototype

```
DECLARE_MULTICAST_DELEGATE_TwoParams(FOnInviteAborted,const FUniqueNetId &,const FUniqueNetId &)
```

Явное объявление · строки 363–363

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnInviteAborted,const FUniqueNetId &,const FUniqueNetId &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:58  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type, Param2Type))
```

<a id="sym-549840"></a>

## DECLARE_MULTICAST_DELEGATE_TwoParams

Plugins/Online/OnlineSubsystem/Source/Public/Interfaces/OnlineFriendsInterface.h, строка 372 · prototype

```
DECLARE_MULTICAST_DELEGATE_TwoParams(FOnFriendRemoved,const FUniqueNetId &,const FUniqueNetId &)
```

Явное объявление · строки 372–372

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnFriendRemoved,const FUniqueNetId &,const FUniqueNetId &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:58  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type, Param2Type))
```

<a id="sym-549841"></a>

## DECLARE_DELEGATE_FiveParams

Plugins/Online/OnlineSubsystem/Source/Public/Interfaces/OnlineFriendsInterface.h, строка 384 · prototype

```
DECLARE_DELEGATE_FiveParams(FOnSettingsOperationComplete,const FUniqueNetId &,bool,bool,const FFriendSettings &,const FString &)
```

Явное объявление · строки 384–384

```
Объявляет одноадресный делегат. Аргументы объявления — (FOnSettingsOperationComplete,const FUniqueNetId &,bool,bool,const FFriendSettings &,const FString &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:84  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void(Param1Type, Param2Type, Param3Type, Param4Type, Param5Type))
```

<a id="sym-549842"></a>

## DECLARE_MULTICAST_DELEGATE_FiveParams

Plugins/Online/OnlineSubsystem/Source/Public/Interfaces/OnlineFriendsInterface.h, строка 395 · prototype

```
DECLARE_MULTICAST_DELEGATE_FiveParams(FOnFriendSettingsUpdated,const FUniqueNetId &,bool,bool,const FFriendSettings &,const FString &)
```

Явное объявление · строки 395–395

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnFriendSettingsUpdated,const FUniqueNetId &,bool,bool,const FFriendSettings &,const FString &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:85  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type, Param2Type, Param3Type, Param4Type, Param5Type))
```

<a id="sym-549843"></a>

## IOnlineFriends::IOnlineFriends

Plugins/Online/OnlineSubsystem/Source/Public/Interfaces/OnlineFriendsInterface.h, строка 405 · function

```
IOnlineFriends::IOnlineFriends()
```

AST · строки 405–405

```
405 Пустое тело функции.
```

<a id="sym-549844"></a>

## IOnlineFriends::~IOnlineFriends

Plugins/Online/OnlineSubsystem/Source/Public/Interfaces/OnlineFriendsInterface.h, строка 408 · prototype

```
IOnlineFriends::~IOnlineFriends()
```

Явное объявление · строки 408–408

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-549845"></a>

## IOnlineFriends::DEFINE_ONLINE_PLAYER_DELEGATE

Plugins/Online/OnlineSubsystem/Source/Public/Interfaces/OnlineFriendsInterface.h, строка 413 · prototype

```
IOnlineFriends::DEFINE_ONLINE_PLAYER_DELEGATE(MAX_LOCAL_PLAYERS,OnFriendsChange)
```

[Одноимённые определения макроса](macros.md#macro-438)

Комментарий исходника

```
Delegate used in friends list change notifications
```

<a id="sym-549846"></a>

## IOnlineFriends::DEFINE_ONLINE_PLAYER_DELEGATE

Plugins/Online/OnlineSubsystem/Source/Public/Interfaces/OnlineFriendsInterface.h, строка 418 · prototype

```
IOnlineFriends::DEFINE_ONLINE_PLAYER_DELEGATE(MAX_LOCAL_PLAYERS,OnOutgoingInviteSent)
```

[Одноимённые определения макроса](macros.md#macro-438)

Комментарий исходника

```
Delegate used in outgoing invite list change notifications
```

<a id="sym-549847"></a>

## IOnlineFriends::DEFINE_ONLINE_DELEGATE_TWO_PARAM

Plugins/Online/OnlineSubsystem/Source/Public/Interfaces/OnlineFriendsInterface.h, строка 426 · prototype

```
IOnlineFriends::DEFINE_ONLINE_DELEGATE_TWO_PARAM(OnInviteReceived,const FUniqueNetId &,const FUniqueNetId &)
```

[Одноимённые определения макроса](macros.md#macro-437)

Комментарий исходника

```
Delegate called when remote friend sends an invite

@param UserId id of the local user that received the invite
@param FriendId remote friend id that sent the invite
```

<a id="sym-549848"></a>

## IOnlineFriends::DEFINE_ONLINE_DELEGATE_TWO_PARAM

Plugins/Online/OnlineSubsystem/Source/Public/Interfaces/OnlineFriendsInterface.h, строка 434 · prototype

```
IOnlineFriends::DEFINE_ONLINE_DELEGATE_TWO_PARAM(OnInviteAccepted,const FUniqueNetId &,const FUniqueNetId &)
```

[Одноимённые определения макроса](macros.md#macro-437)

Комментарий исходника

```
Delegate called when a remote friend accepts an invite

@param UserId id of the local user that had sent the invite
@param FriendId friend id that accepted the invite
```

<a id="sym-549849"></a>

## IOnlineFriends::DEFINE_ONLINE_DELEGATE_TWO_PARAM

Plugins/Online/OnlineSubsystem/Source/Public/Interfaces/OnlineFriendsInterface.h, строка 442 · prototype

```
IOnlineFriends::DEFINE_ONLINE_DELEGATE_TWO_PARAM(OnInviteRejected,const FUniqueNetId &,const FUniqueNetId &)
```

[Одноимённые определения макроса](macros.md#macro-437)

Комментарий исходника

```
Delegate called when a remote friend rejects an invite

@param UserId id of the local user that had sent the invite
@param FriendId friend id that rejected the invite
```

<a id="sym-549850"></a>

## IOnlineFriends::DEFINE_ONLINE_DELEGATE_TWO_PARAM

Plugins/Online/OnlineSubsystem/Source/Public/Interfaces/OnlineFriendsInterface.h, строка 450 · prototype

```
IOnlineFriends::DEFINE_ONLINE_DELEGATE_TWO_PARAM(OnInviteAborted,const FUniqueNetId &,const FUniqueNetId &)
```

[Одноимённые определения макроса](macros.md#macro-437)

Комментарий исходника

```
Delegate called when a remote friend cancels/aborts an sent invite

@param UserId id of the local user that had received the invite
@param FriendId friend id that canceled that invite
```

<a id="sym-549851"></a>

## IOnlineFriends::DEFINE_ONLINE_DELEGATE_TWO_PARAM

Plugins/Online/OnlineSubsystem/Source/Public/Interfaces/OnlineFriendsInterface.h, строка 458 · prototype

```
IOnlineFriends::DEFINE_ONLINE_DELEGATE_TWO_PARAM(OnFriendRemoved,const FUniqueNetId &,const FUniqueNetId &)
```

[Одноимённые определения макроса](macros.md#macro-437)

Комментарий исходника

```
Delegate called when a remote friend removes user from friends list

@param UserId id of the local user that had the friendship
@param FriendId friend id that removed themself from the friendship
```

<a id="sym-549852"></a>

## IOnlineFriends::ReadFriendsList

Plugins/Online/OnlineSubsystem/Source/Public/Interfaces/OnlineFriendsInterface.h, строка 468 · prototype

```
bool IOnlineFriends::ReadFriendsList(int32 LocalUserNum,const FString & ListName,const FOnReadFriendsListComplete & Delegate=FOnReadFriendsListComplete ())
```

Явное объявление · строки 468–468

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-549853"></a>

## IOnlineFriends::DeleteFriendsList

Plugins/Online/OnlineSubsystem/Source/Public/Interfaces/OnlineFriendsInterface.h, строка 478 · prototype

```
bool IOnlineFriends::DeleteFriendsList(int32 LocalUserNum,const FString & ListName,const FOnDeleteFriendsListComplete & Delegate=FOnDeleteFriendsListComplete ())
```

Явное объявление · строки 478–478

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-549854"></a>

## IOnlineFriends::SendInvite

Plugins/Online/OnlineSubsystem/Source/Public/Interfaces/OnlineFriendsInterface.h, строка 489 · prototype

```
bool IOnlineFriends::SendInvite(int32 LocalUserNum,const FUniqueNetId & FriendId,const FString & ListName,const FOnSendInviteComplete & Delegate=FOnSendInviteComplete ())
```

Явное объявление · строки 489–489

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-549855"></a>

## IOnlineFriends::AcceptInvite

Plugins/Online/OnlineSubsystem/Source/Public/Interfaces/OnlineFriendsInterface.h, строка 500 · prototype

```
bool IOnlineFriends::AcceptInvite(int32 LocalUserNum,const FUniqueNetId & FriendId,const FString & ListName,const FOnAcceptInviteComplete & Delegate=FOnAcceptInviteComplete ())
```

Явное объявление · строки 500–500

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-549856"></a>

## IOnlineFriends::RejectInvite

Plugins/Online/OnlineSubsystem/Source/Public/Interfaces/OnlineFriendsInterface.h, строка 511 · prototype

```
bool IOnlineFriends::RejectInvite(int32 LocalUserNum,const FUniqueNetId & FriendId,const FString & ListName)
```

Явное объявление · строки 511–511

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-549857"></a>

## IOnlineFriends::SetFriendAlias

Plugins/Online/OnlineSubsystem/Source/Public/Interfaces/OnlineFriendsInterface.h, строка 522 · prototype

```
void IOnlineFriends::SetFriendAlias(int32 LocalUserNum,const FUniqueNetId & FriendId,const FString & ListName,const FString & Alias,const FOnSetFriendAliasComplete & Delegate=FOnSetFriendAliasComplete ())
```

Явное объявление · строки 522–522

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-549858"></a>

## IOnlineFriends::DeleteFriendAlias

Plugins/Online/OnlineSubsystem/Source/Public/Interfaces/OnlineFriendsInterface.h, строка 532 · prototype

```
void IOnlineFriends::DeleteFriendAlias(int32 LocalUserNum,const FUniqueNetId & FriendId,const FString & ListName,const FOnDeleteFriendAliasComplete & Delegate=FOnDeleteFriendAliasComplete ())
```

Явное объявление · строки 532–532

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-549859"></a>

## IOnlineFriends::DEFINE_ONLINE_PLAYER_DELEGATE_FOUR_PARAM

Plugins/Online/OnlineSubsystem/Source/Public/Interfaces/OnlineFriendsInterface.h, строка 543 · prototype

```
IOnlineFriends::DEFINE_ONLINE_PLAYER_DELEGATE_FOUR_PARAM(MAX_LOCAL_PLAYERS,OnRejectInviteComplete,bool,const FUniqueNetId &,const FString &,const FString &)
```

[Одноимённые определения макроса](macros.md#macro-439)

Комментарий исходника

```
Delegate used when an invite reject request has completed

@param LocalUserNum the controller number of the associated user that made the request
@param bWasSuccessful true if the async action completed without error, false if there was an error
@param FriendId player that invited us
@param ListName name of the friends list that was operated on
@param ErrorStr string representing the error condition
```

<a id="sym-549860"></a>

## IOnlineFriends::DeleteFriend

Plugins/Online/OnlineSubsystem/Source/Public/Interfaces/OnlineFriendsInterface.h, строка 554 · prototype

```
bool IOnlineFriends::DeleteFriend(int32 LocalUserNum,const FUniqueNetId & FriendId,const FString & ListName)
```

Явное объявление · строки 554–554

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-549861"></a>

## IOnlineFriends::DEFINE_ONLINE_PLAYER_DELEGATE_FOUR_PARAM

Plugins/Online/OnlineSubsystem/Source/Public/Interfaces/OnlineFriendsInterface.h, строка 565 · prototype

```
IOnlineFriends::DEFINE_ONLINE_PLAYER_DELEGATE_FOUR_PARAM(MAX_LOCAL_PLAYERS,OnDeleteFriendComplete,bool,const FUniqueNetId &,const FString &,const FString &)
```

[Одноимённые определения макроса](macros.md#macro-439)

Комментарий исходника

```
Delegate used when an friend delete request has completed

@param LocalUserNum the controller number of the associated user that made the request
@param bWasSuccessful true if the async action completed without error, false if there was an error
@param FriendId player that was deleted
@param ListName name of the friends list that was operated on
@param ErrorStr string representing the error condition
```

<a id="sym-549862"></a>

## IOnlineFriends::DEFINE_ONLINE_PLAYER_DELEGATE_FOUR_PARAM

Plugins/Online/OnlineSubsystem/Source/Public/Interfaces/OnlineFriendsInterface.h, строка 576 · prototype

```
IOnlineFriends::DEFINE_ONLINE_PLAYER_DELEGATE_FOUR_PARAM(MAX_LOCAL_PLAYERS,OnBlockedPlayerComplete,bool,const FUniqueNetId &,const FString &,const FString &)
```

[Одноимённые определения макроса](macros.md#macro-439)

Комментарий исходника

```
Delegate used when a block player request has completed

@param LocalUserNum the controller number of the associated user that made the request
@param bWasSuccessful true if the async action completed without error, false if there was an error
@param UniqueId player that was blocked
@param ListName name of the friends list that was operated on
@param ErrorStr string representing the error condition
```

<a id="sym-549863"></a>

## IOnlineFriends::DEFINE_ONLINE_PLAYER_DELEGATE_FOUR_PARAM

Plugins/Online/OnlineSubsystem/Source/Public/Interfaces/OnlineFriendsInterface.h, строка 587 · prototype

```
IOnlineFriends::DEFINE_ONLINE_PLAYER_DELEGATE_FOUR_PARAM(MAX_LOCAL_PLAYERS,OnUnblockedPlayerComplete,bool,const FUniqueNetId &,const FString &,const FString &)
```

[Одноимённые определения макроса](macros.md#macro-439)

Комментарий исходника

```
Delegate used when an unblock player request has completed

@param LocalUserNum the controller number of the associated user that made the request
@param bWasSuccessful true if the async action completed without error, false if there was an error
@param UniqueId player that was unblocked
@param ListName name of the friends list that was operated on
@param ErrorStr string representing the error condition
```

<a id="sym-549864"></a>

## IOnlineFriends::DEFINE_ONLINE_PLAYER_DELEGATE_ONE_PARAM

Plugins/Online/OnlineSubsystem/Source/Public/Interfaces/OnlineFriendsInterface.h, строка 594 · prototype

```
IOnlineFriends::DEFINE_ONLINE_PLAYER_DELEGATE_ONE_PARAM(MAX_LOCAL_PLAYERS,OnBlockListChange,const FString &)
```

[Одноимённые определения макроса](macros.md#macro-440)

Комментарий исходника

```
Delegate used in block list change notifications

@param ListName name of friends list that was operated on
```

<a id="sym-549865"></a>

## IOnlineFriends::GetFriendsList

Plugins/Online/OnlineSubsystem/Source/Public/Interfaces/OnlineFriendsInterface.h, строка 605 · prototype

```
bool IOnlineFriends::GetFriendsList(int32 LocalUserNum,const FString & ListName,TArray<TSharedRef<FOnlineFriend>> & OutFriends)
```

Явное объявление · строки 605–605

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-549866"></a>

## IOnlineFriends::GetFriend

Plugins/Online/OnlineSubsystem/Source/Public/Interfaces/OnlineFriendsInterface.h, строка 616 · prototype

```
TSharedPtr<FOnlineFriend> IOnlineFriends::GetFriend(int32 LocalUserNum,const FUniqueNetId & FriendId,const FString & ListName)
```

Явное объявление · строки 616–616

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-549867"></a>

## IOnlineFriends::IsFriend

Plugins/Online/OnlineSubsystem/Source/Public/Interfaces/OnlineFriendsInterface.h, строка 627 · prototype

```
bool IOnlineFriends::IsFriend(int32 LocalUserNum,const FUniqueNetId & FriendId,const FString & ListName)
```

Явное объявление · строки 627–627

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-549868"></a>

## IOnlineFriends::AddRecentPlayers

Plugins/Online/OnlineSubsystem/Source/Public/Interfaces/OnlineFriendsInterface.h, строка 637 · function

```
void IOnlineFriends::AddRecentPlayers(const FUniqueNetId & UserId,const TArray<FReportPlayedWithUser> & InRecentPlayers,const FString & ListName,const FOnAddRecentPlayersComplete & InCompletionDelegate)
```

Передаёт управление check с аргументами false. Сам вызов записан как отдельная инструкция.

AST · строки 637–637

```
637 Вызывает check(false)
```

<a id="sym-549869"></a>

## IOnlineFriends::QueryRecentPlayers

Plugins/Online/OnlineSubsystem/Source/Public/Interfaces/OnlineFriendsInterface.h, строка 647 · prototype

```
bool IOnlineFriends::QueryRecentPlayers(const FUniqueNetId & UserId,const FString & Namespace)
```

Явное объявление · строки 647–647

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-549870"></a>

## IOnlineFriends::DEFINE_ONLINE_DELEGATE_FOUR_PARAM

Plugins/Online/OnlineSubsystem/Source/Public/Interfaces/OnlineFriendsInterface.h, строка 657 · prototype

```
IOnlineFriends::DEFINE_ONLINE_DELEGATE_FOUR_PARAM(OnQueryRecentPlayersComplete,const FUniqueNetId &,const FString &,bool,const FString &)
```

[Одноимённые определения макроса](macros.md#macro-434)

Комментарий исходника

```
Delegate used when the query for recent players has completed

@param UserId the id of the user that made the request
@param Namespace the recent players namespace 
@param bWasSuccessful true if the async action completed without error, false if there was an error
@param Error string representing the error condition
```

<a id="sym-549871"></a>

## IOnlineFriends::DEFINE_ONLINE_DELEGATE_THREE_PARAM

Plugins/Online/OnlineSubsystem/Source/Public/Interfaces/OnlineFriendsInterface.h, строка 666 · prototype

```
IOnlineFriends::DEFINE_ONLINE_DELEGATE_THREE_PARAM(OnQueryBlockedPlayersComplete,const FUniqueNetId &,bool,const FString &)
```

[Одноимённые определения макроса](macros.md#macro-436)

Комментарий исходника

```
Delegate used when the query for blocked players has completed

@param UserId the id of the user that made the request
@param bWasSuccessful true if the async action completed without error, false if there was an error
@param Error string representing the error condition
```

<a id="sym-549872"></a>

## IOnlineFriends::GetRecentPlayers

Plugins/Online/OnlineSubsystem/Source/Public/Interfaces/OnlineFriendsInterface.h, строка 677 · prototype

```
bool IOnlineFriends::GetRecentPlayers(const FUniqueNetId & UserId,const FString & Namespace,TArray<TSharedRef<FOnlineRecentPlayer>> & OutRecentPlayers)
```

Явное объявление · строки 677–677

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-549873"></a>

## IOnlineFriends::DumpRecentPlayers

Plugins/Online/OnlineSubsystem/Source/Public/Interfaces/OnlineFriendsInterface.h, строка 682 · prototype

```
void IOnlineFriends::DumpRecentPlayers() const
```

Явное объявление · строки 682–682

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-549874"></a>

## IOnlineFriends::DEFINE_ONLINE_DELEGATE_TWO_PARAM

Plugins/Online/OnlineSubsystem/Source/Public/Interfaces/OnlineFriendsInterface.h, строка 690 · prototype

```
IOnlineFriends::DEFINE_ONLINE_DELEGATE_TWO_PARAM(OnRecentPlayersAdded,const FUniqueNetId &,const TArray<TSharedRef<FOnlineRecentPlayer>> &)
```

[Одноимённые определения макроса](macros.md#macro-437)

Комментарий исходника

```
Delegate used when recent players have been added

@param UserId the id of the user recieving new recent players
@param AddedPlayers players that were added to the recent players list
```

<a id="sym-549875"></a>

## IOnlineFriends::BlockPlayer

Plugins/Online/OnlineSubsystem/Source/Public/Interfaces/OnlineFriendsInterface.h, строка 700 · prototype

```
bool IOnlineFriends::BlockPlayer(int32 LocalUserNum,const FUniqueNetId & PlayerId)
```

Явное объявление · строки 700–700

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-549876"></a>

## IOnlineFriends::UnblockPlayer

Plugins/Online/OnlineSubsystem/Source/Public/Interfaces/OnlineFriendsInterface.h, строка 710 · prototype

```
bool IOnlineFriends::UnblockPlayer(int32 LocalUserNum,const FUniqueNetId & PlayerId)
```

Явное объявление · строки 710–710

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-549877"></a>

## IOnlineFriends::QueryBlockedPlayers

Plugins/Online/OnlineSubsystem/Source/Public/Interfaces/OnlineFriendsInterface.h, строка 719 · prototype

```
bool IOnlineFriends::QueryBlockedPlayers(const FUniqueNetId & UserId)
```

Явное объявление · строки 719–719

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-549878"></a>

## IOnlineFriends::GetBlockedPlayers

Plugins/Online/OnlineSubsystem/Source/Public/Interfaces/OnlineFriendsInterface.h, строка 729 · prototype

```
bool IOnlineFriends::GetBlockedPlayers(const FUniqueNetId & UserId,TArray<TSharedRef<FOnlineBlockedPlayer>> & OutBlockedPlayers)
```

Явное объявление · строки 729–729

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-549879"></a>

## IOnlineFriends::DumpBlockedPlayers

Plugins/Online/OnlineSubsystem/Source/Public/Interfaces/OnlineFriendsInterface.h, строка 734 · prototype

```
void IOnlineFriends::DumpBlockedPlayers() const
```

Явное объявление · строки 734–734

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-549880"></a>

## IOnlineFriends::DEFINE_ONLINE_DELEGATE_FIVE_PARAM

Plugins/Online/OnlineSubsystem/Source/Public/Interfaces/OnlineFriendsInterface.h, строка 745 · prototype

```
IOnlineFriends::DEFINE_ONLINE_DELEGATE_FIVE_PARAM(OnFriendSettingsUpdated,const FUniqueNetId &,bool,bool,const FFriendSettings &,const FString &)
```

[Одноимённые определения макроса](macros.md#macro-433)

Комментарий исходника

```
Delegate used when the friends settings are updated

@param UserId id of the local user that had their settings updated
@param bWasSuccessful true if the async action completed without error, false if there was an error
@param bWasUpdate true if the operation was an "update" operation (vs a passive read)
@param Settings settings updated
@param ErrorStr string representing the error condition
```

<a id="sym-549881"></a>

## IOnlineFriends::QueryFriendSettings

Plugins/Online/OnlineSubsystem/Source/Public/Interfaces/OnlineFriendsInterface.h, строка 754 · function

```
void IOnlineFriends::QueryFriendSettings(const FUniqueNetId & LocalUserId,FOnSettingsOperationComplete Delegate)
```

Текст тела в диапазоне Ctags · строки 754–754

```
754 Строка реализации — check(false)
```

<a id="sym-549882"></a>

## IOnlineFriends::UpdateFriendInvitePolicySettings

Plugins/Online/OnlineSubsystem/Source/Public/Interfaces/OnlineFriendsInterface.h, строка 765 · function

```
void IOnlineFriends::UpdateFriendInvitePolicySettings(const FUniqueNetId & LocalUserId,const EFriendInvitePolicy FriendInvitePolicy,const bool bAffectsExistingInvites,FOnSettingsOperationComplete Delegate)
```

Текст тела в диапазоне Ctags · строки 765–765

```
765 Строка реализации — check(false)
```

<a id="sym-549883"></a>

## IOnlineFriends::QueryFriendSettings

Plugins/Online/OnlineSubsystem/Source/Public/Interfaces/OnlineFriendsInterface.h, строка 775 · function

```
bool IOnlineFriends::QueryFriendSettings(const FUniqueNetId & UserId,const FString & Source,const FOnQueryFriendSettingsComplete & Delegate=FOnQueryFriendSettingsComplete ())
```

AST · строки 775–775

```
775 Вызывает check(false)
775 Возвращает false
```

<a id="sym-549884"></a>

## IOnlineFriends::GetFriendSettings

Plugins/Online/OnlineSubsystem/Source/Public/Interfaces/OnlineFriendsInterface.h, строка 785 · function

```
bool IOnlineFriends::GetFriendSettings(const FUniqueNetId & UserId,TMap<FString,TSharedRef<FOnlineFriendSettingsSourceData>> & OutSettings)
```

AST · строки 785–785

```
785 Вызывает check(false)
785 Возвращает false
```

<a id="sym-549885"></a>

## IOnlineFriends::GetFriendInvitePolicy

Plugins/Online/OnlineSubsystem/Source/Public/Interfaces/OnlineFriendsInterface.h, строка 794 · function

```
EFriendInvitePolicy IOnlineFriends::GetFriendInvitePolicy(const FUniqueNetId & UserId) const
```

AST · строки 794–794

```
794 Возвращает EFriendInvitePolicy::InvalidOrMax
```

<a id="sym-549886"></a>

## IOnlineFriends::SetFriendSettings

Plugins/Online/OnlineSubsystem/Source/Public/Interfaces/OnlineFriendsInterface.h, строка 805 · function

```
bool IOnlineFriends::SetFriendSettings(const FUniqueNetId & UserId,const FString & Source,bool bNeverShowAgain,const FOnSetFriendSettingsComplete & Delegate=FOnSetFriendSettingsComplete ())
```

AST · строки 805–805

```
805 Вызывает check(false)
805 Возвращает false
```

<a id="sym-549887"></a>

## IOnlineFulfillment::~IOnlineFulfillment

Plugins/Online/OnlineSubsystem/Source/Public/Interfaces/OnlineFulfillmentInterface.h, строка 13 · prototype

```
IOnlineFulfillment::~IOnlineFulfillment()
```

Явное объявление · строки 13–13

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-549888"></a>

## IOnlineFulfillment::RedeemCode

Plugins/Online/OnlineSubsystem/Source/Public/Interfaces/OnlineFulfillmentInterface.h, строка 22 · prototype

```
void IOnlineFulfillment::RedeemCode(const FUniqueNetId & UserId,const FRedeemCodeRequest & RedeemCodeRequest,const FOnPurchaseRedeemCodeComplete & Delegate)
```

Явное объявление · строки 22–22

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-549889"></a>

## operator ==

Plugins/Online/OnlineSubsystem/Source/Public/Interfaces/OnlineGameActivityInterface.h, строка 29 · function

```
bool operator ==(const FOnlineActivityPlayerLocation & Location1,const FOnlineActivityPlayerLocation & Location2)
```

AST · строки 29–32

```
31 Возвращает Location1.ZoneId == Location2.ZoneId && Location1.Coordinates == Location2.Coordinates
```

<a id="sym-549890"></a>

## DECLARE_MULTICAST_DELEGATE_ThreeParams

Plugins/Online/OnlineSubsystem/Source/Public/Interfaces/OnlineGameActivityInterface.h, строка 90 · prototype

```
DECLARE_MULTICAST_DELEGATE_ThreeParams(FOnGameActivityActivationRequested,const FUniqueNetId &,const FString &,const FOnlineSessionSearchResult *)
```

Явное объявление · строки 90–90

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnGameActivityActivationRequested,const FUniqueNetId &,const FString &,const FOnlineSessionSearchResult *). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:67  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type, Param2Type, Param3Type))
```

<a id="sym-549891"></a>

## DECLARE_DELEGATE_ThreeParams

Plugins/Online/OnlineSubsystem/Source/Public/Interfaces/OnlineGameActivityInterface.h, строка 100 · prototype

```
DECLARE_DELEGATE_ThreeParams(FOnStartActivityComplete,const FUniqueNetId &,const FString &,const FOnlineError &)
```

Явное объявление · строки 100–100

```
Объявляет одноадресный делегат. Аргументы объявления — (FOnStartActivityComplete,const FUniqueNetId &,const FString &,const FOnlineError &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:66  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void(Param1Type, Param2Type, Param3Type))
```

<a id="sym-549892"></a>

## DECLARE_DELEGATE_FourParams

Plugins/Online/OnlineSubsystem/Source/Public/Interfaces/OnlineGameActivityInterface.h, строка 110 · prototype

```
DECLARE_DELEGATE_FourParams(FOnEndActivityComplete,const FUniqueNetId &,const FString &,const EOnlineActivityOutcome &,const FOnlineError &)
```

Явное объявление · строки 110–110

```
Объявляет одноадресный делегат. Аргументы объявления — (FOnEndActivityComplete,const FUniqueNetId &,const FString &,const EOnlineActivityOutcome &,const FOnlineError &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:75  UE_PRIVATE_DECLARE_DELEGATE( DelegateName, void(Param1Type, Param2Type, Param3Type, Param4Type))
```

<a id="sym-549893"></a>

## DECLARE_DELEGATE_TwoParams

Plugins/Online/OnlineSubsystem/Source/Public/Interfaces/OnlineGameActivityInterface.h, строка 118 · prototype

```
DECLARE_DELEGATE_TwoParams(FOnResetAllActiveActivitiesComplete,const FUniqueNetId &,const FOnlineError &)
```

Явное объявление · строки 118–118

```
Объявляет одноадресный делегат. Аргументы объявления — (FOnResetAllActiveActivitiesComplete,const FUniqueNetId &,const FOnlineError &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:57  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void(Param1Type, Param2Type))
```

<a id="sym-549894"></a>

## DECLARE_DELEGATE_ThreeParams

Plugins/Online/OnlineSubsystem/Source/Public/Interfaces/OnlineGameActivityInterface.h, строка 127 · prototype

```
DECLARE_DELEGATE_ThreeParams(FOnResumeActivityComplete,const FUniqueNetId &,const FString &,const FOnlineError &)
```

Явное объявление · строки 127–127

```
Объявляет одноадресный делегат. Аргументы объявления — (FOnResumeActivityComplete,const FUniqueNetId &,const FString &,const FOnlineError &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:66  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void(Param1Type, Param2Type, Param3Type))
```

<a id="sym-549895"></a>

## DECLARE_DELEGATE_TwoParams

Plugins/Online/OnlineSubsystem/Source/Public/Interfaces/OnlineGameActivityInterface.h, строка 135 · prototype

```
DECLARE_DELEGATE_TwoParams(FOnSetActivityAvailabilityComplete,const FUniqueNetId &,const FOnlineError &)
```

Явное объявление · строки 135–135

```
Объявляет одноадресный делегат. Аргументы объявления — (FOnSetActivityAvailabilityComplete,const FUniqueNetId &,const FOnlineError &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:57  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void(Param1Type, Param2Type))
```

<a id="sym-549896"></a>

## DECLARE_DELEGATE_TwoParams

Plugins/Online/OnlineSubsystem/Source/Public/Interfaces/OnlineGameActivityInterface.h, строка 143 · prototype

```
DECLARE_DELEGATE_TwoParams(FOnSetActivityPriorityComplete,const FUniqueNetId &,const FOnlineError &)
```

Явное объявление · строки 143–143

```
Объявляет одноадресный делегат. Аргументы объявления — (FOnSetActivityPriorityComplete,const FUniqueNetId &,const FOnlineError &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:57  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void(Param1Type, Param2Type))
```

<a id="sym-549897"></a>

## DECLARE_DELEGATE_ThreeParams

Plugins/Online/OnlineSubsystem/Source/Public/Interfaces/OnlineGameActivityInterface.h, строка 152 · prototype

```
DECLARE_DELEGATE_ThreeParams(FOnQueryUserActivitiesComplete,const FUniqueNetId &,const TArray<FUsersOnlineActivities> &,const FOnlineError &)
```

Явное объявление · строки 152–152

```
Объявляет одноадресный делегат. Аргументы объявления — (FOnQueryUserActivitiesComplete,const FUniqueNetId &,const TArray<FUsersOnlineActivities> &,const FOnlineError &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:66  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void(Param1Type, Param2Type, Param3Type))
```

<a id="sym-549898"></a>

## IOnlineGameActivity::~IOnlineGameActivity

Plugins/Online/OnlineSubsystem/Source/Public/Interfaces/OnlineGameActivityInterface.h, строка 160 · prototype

```
IOnlineGameActivity::~IOnlineGameActivity()
```

Явное объявление · строки 160–160

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-549899"></a>

## IOnlineGameActivity::StartActivity

Plugins/Online/OnlineSubsystem/Source/Public/Interfaces/OnlineGameActivityInterface.h, строка 170 · prototype

```
void IOnlineGameActivity::StartActivity(const FUniqueNetId & LocalUserId,const FString & ActivityId,const FOnlineEventParms & Parms,FOnStartActivityComplete CompletionDelegate)
```

Явное объявление · строки 170–170

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-549900"></a>

## IOnlineGameActivity::EndActivity

Plugins/Online/OnlineSubsystem/Source/Public/Interfaces/OnlineGameActivityInterface.h, строка 181 · prototype

```
void IOnlineGameActivity::EndActivity(const FUniqueNetId & LocalUserId,const FString & ActivityId,EOnlineActivityOutcome ActivityOutcome,const FOnlineEventParms & Parms,FOnEndActivityComplete CompletionDelegate)
```

Явное объявление · строки 181–181

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-549901"></a>

## IOnlineGameActivity::ResetAllActiveActivities

Plugins/Online/OnlineSubsystem/Source/Public/Interfaces/OnlineGameActivityInterface.h, строка 189 · prototype

```
void IOnlineGameActivity::ResetAllActiveActivities(const FUniqueNetId & LocalUserId,const FOnResetAllActiveActivitiesComplete & CompletionDelegate)
```

Явное объявление · строки 189–189

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-549902"></a>

## IOnlineGameActivity::ResumeActivity

Plugins/Online/OnlineSubsystem/Source/Public/Interfaces/OnlineGameActivityInterface.h, строка 200 · prototype

```
void IOnlineGameActivity::ResumeActivity(const FUniqueNetId & LocalUserId,const FString & ActivityId,const TOptional<FOnlineActivityTasksToReset> & TasksToReset,const FOnResumeActivityComplete & CompletionDelegate)
```

Явное объявление · строки 200–200

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-549903"></a>

## IOnlineGameActivity::SetActivityAvailability

Plugins/Online/OnlineSubsystem/Source/Public/Interfaces/OnlineGameActivityInterface.h, строка 210 · prototype

```
void IOnlineGameActivity::SetActivityAvailability(const FUniqueNetId & LocalUserId,const FString & ActivityId,const bool bEnabled,FOnSetActivityAvailabilityComplete CompletionDelegate)
```

Явное объявление · строки 210–210

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-549904"></a>

## IOnlineGameActivity::SetActivityPriority

Plugins/Online/OnlineSubsystem/Source/Public/Interfaces/OnlineGameActivityInterface.h, строка 219 · prototype

```
void IOnlineGameActivity::SetActivityPriority(const FUniqueNetId & LocalUserId,const TMap<FString,int32> & PrioritizedActivities,FOnSetActivityPriorityComplete CompletionDelegate)
```

Явное объявление · строки 219–219

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-549905"></a>

## IOnlineGameActivity::QueryActivitiesForUsers

Plugins/Online/OnlineSubsystem/Source/Public/Interfaces/OnlineGameActivityInterface.h, строка 229 · prototype

```
bool IOnlineGameActivity::QueryActivitiesForUsers(const FUniqueNetId & LocalUserId,const TArray<FUniqueNetIdRef> & UserAccounts,TOptional<int32> MaxUserActivitiesReturned,const FOnQueryUserActivitiesComplete & CompletionDelegate)
```

Явное объявление · строки 229–229

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-549906"></a>

## IOnlineGameActivity::DEFINE_ONLINE_DELEGATE_THREE_PARAM

Plugins/Online/OnlineSubsystem/Source/Public/Interfaces/OnlineGameActivityInterface.h, строка 238 · prototype

```
IOnlineGameActivity::DEFINE_ONLINE_DELEGATE_THREE_PARAM(OnGameActivityActivationRequested,const FUniqueNetId &,const FString &,const FOnlineSessionSearchResult *)
```

[Одноимённые определения макроса](macros.md#macro-436)

Комментарий исходника

```
Called when an activity is requested

@param LocalUserId the id of the player this callback is for
@param ActivityId the id of the activity for activation
@param SessionInfo the session search results for the the activity
```

<a id="sym-549907"></a>

## IOnlineGameActivity::UpdatePlayerLocation

Plugins/Online/OnlineSubsystem/Source/Public/Interfaces/OnlineGameActivityInterface.h, строка 250 · prototype

```
void IOnlineGameActivity::UpdatePlayerLocation(const FUniqueNetId & LocalUserId,TOptional<FOnlineActivityPlayerLocation> & ActivityPlayerLocation)
```

Явное объявление · строки 250–250

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-549908"></a>

## DECLARE_DELEGATE_TwoParams

Plugins/Online/OnlineSubsystem/Source/Public/Interfaces/OnlineGameItemStatsInterface.h, строка 17 · prototype

```
DECLARE_DELEGATE_TwoParams(FOnItemUsageComplete,const FUniqueNetId &,const FOnlineError &)
```

Явное объявление · строки 17–17

```
Объявляет одноадресный делегат. Аргументы объявления — (FOnItemUsageComplete,const FUniqueNetId &,const FOnlineError &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:57  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void(Param1Type, Param2Type))
```

<a id="sym-549909"></a>

## DECLARE_DELEGATE_TwoParams

Plugins/Online/OnlineSubsystem/Source/Public/Interfaces/OnlineGameItemStatsInterface.h, строка 25 · prototype

```
DECLARE_DELEGATE_TwoParams(FOnItemImpactComplete,const FUniqueNetId &,const FOnlineError &)
```

Явное объявление · строки 25–25

```
Объявляет одноадресный делегат. Аргументы объявления — (FOnItemImpactComplete,const FUniqueNetId &,const FOnlineError &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:57  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void(Param1Type, Param2Type))
```

<a id="sym-549910"></a>

## DECLARE_DELEGATE_TwoParams

Plugins/Online/OnlineSubsystem/Source/Public/Interfaces/OnlineGameItemStatsInterface.h, строка 33 · prototype

```
DECLARE_DELEGATE_TwoParams(FOnItemMitigationComplete,const FUniqueNetId &,const FOnlineError &)
```

Явное объявление · строки 33–33

```
Объявляет одноадресный делегат. Аргументы объявления — (FOnItemMitigationComplete,const FUniqueNetId &,const FOnlineError &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:57  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void(Param1Type, Param2Type))
```

<a id="sym-549911"></a>

## DECLARE_DELEGATE_TwoParams

Plugins/Online/OnlineSubsystem/Source/Public/Interfaces/OnlineGameItemStatsInterface.h, строка 41 · prototype

```
DECLARE_DELEGATE_TwoParams(FOnItemAvailabilityChangeComplete,const FUniqueNetId &,const FOnlineError &)
```

Явное объявление · строки 41–41

```
Объявляет одноадресный делегат. Аргументы объявления — (FOnItemAvailabilityChangeComplete,const FUniqueNetId &,const FOnlineError &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:57  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void(Param1Type, Param2Type))
```

<a id="sym-549912"></a>

## DECLARE_DELEGATE_TwoParams

Plugins/Online/OnlineSubsystem/Source/Public/Interfaces/OnlineGameItemStatsInterface.h, строка 49 · prototype

```
DECLARE_DELEGATE_TwoParams(FOnItemInventoryChangeComplete,const FUniqueNetId &,const FOnlineError &)
```

Явное объявление · строки 49–49

```
Объявляет одноадресный делегат. Аргументы объявления — (FOnItemInventoryChangeComplete,const FUniqueNetId &,const FOnlineError &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:57  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void(Param1Type, Param2Type))
```

<a id="sym-549913"></a>

## DECLARE_DELEGATE_TwoParams

Plugins/Online/OnlineSubsystem/Source/Public/Interfaces/OnlineGameItemStatsInterface.h, строка 57 · prototype

```
DECLARE_DELEGATE_TwoParams(FOnItemLoadoutChangeComplete,const FUniqueNetId &,const FOnlineError &)
```

Явное объявление · строки 57–57

```
Объявляет одноадресный делегат. Аргументы объявления — (FOnItemLoadoutChangeComplete,const FUniqueNetId &,const FOnlineError &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:57  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void(Param1Type, Param2Type))
```

<a id="sym-549914"></a>

## IOnlineGameItemStats::~IOnlineGameItemStats

Plugins/Online/OnlineSubsystem/Source/Public/Interfaces/OnlineGameItemStatsInterface.h, строка 62 · prototype

```
IOnlineGameItemStats::~IOnlineGameItemStats()
```

Явное объявление · строки 62–62

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-549915"></a>

## IOnlineGameItemStats::ItemUsage

Plugins/Online/OnlineSubsystem/Source/Public/Interfaces/OnlineGameItemStatsInterface.h, строка 72 · prototype

```
void IOnlineGameItemStats::ItemUsage(const FUniqueNetId & LocalUserId,const FString & ItemUsedBy,const TArray<FString> & ItemsUsed,FOnItemUsageComplete CompletionDelegate)
```

Явное объявление · строки 72–72

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-549916"></a>

## IOnlineGameItemStats::ItemImpact

Plugins/Online/OnlineSubsystem/Source/Public/Interfaces/OnlineGameItemStatsInterface.h, строка 83 · prototype

```
void IOnlineGameItemStats::ItemImpact(const FUniqueNetId & LocalUserId,const TArray<FString> & TargetActors,const FString & ImpactInitiatedBy,const TArray<FString> & ItemsUsed,FOnItemImpactComplete CompletionDelegate)
```

Явное объявление · строки 83–83

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-549917"></a>

## IOnlineGameItemStats::ItemMitigation

Plugins/Online/OnlineSubsystem/Source/Public/Interfaces/OnlineGameItemStatsInterface.h, строка 94 · prototype

```
void IOnlineGameItemStats::ItemMitigation(const FUniqueNetId & LocalUserId,const TArray<FString> & ItemsUsed,const TArray<FString> & ImpactItemsMitigated,const FString & ItemUsedBy,FOnItemMitigationComplete CompletionDelegate)
```

Явное объявление · строки 94–94

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-549918"></a>

## IOnlineGameItemStats::ItemAvailabilityChange

Plugins/Online/OnlineSubsystem/Source/Public/Interfaces/OnlineGameItemStatsInterface.h, строка 104 · prototype

```
void IOnlineGameItemStats::ItemAvailabilityChange(const FUniqueNetId & LocalUserId,const TArray<FString> & AvailableItems,const TArray<FString> & UnavailableItems,FOnItemAvailabilityChangeComplete CompletionDelegate)
```

Явное объявление · строки 104–104

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-549919"></a>

## IOnlineGameItemStats::ItemInventoryChange

Plugins/Online/OnlineSubsystem/Source/Public/Interfaces/OnlineGameItemStatsInterface.h, строка 114 · prototype

```
void IOnlineGameItemStats::ItemInventoryChange(const FUniqueNetId & LocalUserId,const TArray<FString> & ItemsToAdd,const TArray<FString> & ItemsToRemove,FOnItemInventoryChangeComplete CompletionDelegate)
```

Явное объявление · строки 114–114

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-549920"></a>

## IOnlineGameItemStats::ItemLoadoutChange

Plugins/Online/OnlineSubsystem/Source/Public/Interfaces/OnlineGameItemStatsInterface.h, строка 124 · prototype

```
void IOnlineGameItemStats::ItemLoadoutChange(const FUniqueNetId & LocalUserId,const TArray<FString> & EquippedItems,const TArray<FString> & UnequippedItems,FOnItemLoadoutChangeComplete CompletionDelegate)
```

Явное объявление · строки 124–124

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-549921"></a>

## DECLARE_DELEGATE_ThreeParams

Plugins/Online/OnlineSubsystem/Source/Public/Interfaces/OnlineGameMatchesInterface.h, строка 277 · prototype

```
DECLARE_DELEGATE_ThreeParams(FOnCreateGameMatchComplete,const FUniqueNetId &,const FString &,const FOnlineError &)
```

Явное объявление · строки 277–277

```
Объявляет одноадресный делегат. Аргументы объявления — (FOnCreateGameMatchComplete,const FUniqueNetId &,const FString &,const FOnlineError &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:66  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void(Param1Type, Param2Type, Param3Type))
```

<a id="sym-549922"></a>

## DECLARE_DELEGATE_TwoParams

Plugins/Online/OnlineSubsystem/Source/Public/Interfaces/OnlineGameMatchesInterface.h, строка 285 · prototype

```
DECLARE_DELEGATE_TwoParams(FOnJoinGameMatchComplete,const FUniqueNetId &,const FOnlineError &)
```

Явное объявление · строки 285–285

```
Объявляет одноадресный делегат. Аргументы объявления — (FOnJoinGameMatchComplete,const FUniqueNetId &,const FOnlineError &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:57  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void(Param1Type, Param2Type))
```

<a id="sym-549923"></a>

## DECLARE_DELEGATE_ThreeParams

Plugins/Online/OnlineSubsystem/Source/Public/Interfaces/OnlineGameMatchesInterface.h, строка 294 · prototype

```
DECLARE_DELEGATE_ThreeParams(FOnLeaveGameMatchComplete,const FUniqueNetId &,const TArray<FString> &,const FOnlineError &)
```

Явное объявление · строки 294–294

```
Объявляет одноадресный делегат. Аргументы объявления — (FOnLeaveGameMatchComplete,const FUniqueNetId &,const TArray<FString> &,const FOnlineError &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:66  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void(Param1Type, Param2Type, Param3Type))
```

<a id="sym-549924"></a>

## DECLARE_DELEGATE_ThreeParams

Plugins/Online/OnlineSubsystem/Source/Public/Interfaces/OnlineGameMatchesInterface.h, строка 303 · prototype

```
DECLARE_DELEGATE_ThreeParams(FOnGameMatchStatusUpdateComplete,const FUniqueNetId &,const EUpdateGameMatchStatus &,const FOnlineError &)
```

Явное объявление · строки 303–303

```
Объявляет одноадресный делегат. Аргументы объявления — (FOnGameMatchStatusUpdateComplete,const FUniqueNetId &,const EUpdateGameMatchStatus &,const FOnlineError &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:66  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void(Param1Type, Param2Type, Param3Type))
```

<a id="sym-549925"></a>

## DECLARE_DELEGATE_TwoParams

Plugins/Online/OnlineSubsystem/Source/Public/Interfaces/OnlineGameMatchesInterface.h, строка 311 · prototype

```
DECLARE_DELEGATE_TwoParams(FOnGameMatchReportComplete,const FUniqueNetId &,const FOnlineError &)
```

Явное объявление · строки 311–311

```
Объявляет одноадресный делегат. Аргументы объявления — (FOnGameMatchReportComplete,const FUniqueNetId &,const FOnlineError &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:57  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void(Param1Type, Param2Type))
```

<a id="sym-549926"></a>

## DECLARE_DELEGATE_TwoParams

Plugins/Online/OnlineSubsystem/Source/Public/Interfaces/OnlineGameMatchesInterface.h, строка 319 · prototype

```
DECLARE_DELEGATE_TwoParams(FOnUpdateGameMatchDetailsComplete,const FUniqueNetId &,const FOnlineError &)
```

Явное объявление · строки 319–319

```
Объявляет одноадресный делегат. Аргументы объявления — (FOnUpdateGameMatchDetailsComplete,const FUniqueNetId &,const FOnlineError &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:57  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void(Param1Type, Param2Type))
```

<a id="sym-549927"></a>

## DECLARE_DELEGATE_TwoParams

Plugins/Online/OnlineSubsystem/Source/Public/Interfaces/OnlineGameMatchesInterface.h, строка 327 · prototype

```
DECLARE_DELEGATE_TwoParams(FOnGameMatchFeedbackComplete,const FUniqueNetId &,const FOnlineError &)
```

Явное объявление · строки 327–327

```
Объявляет одноадресный делегат. Аргументы объявления — (FOnGameMatchFeedbackComplete,const FUniqueNetId &,const FOnlineError &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:57  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void(Param1Type, Param2Type))
```

<a id="sym-549928"></a>

## IOnlineGameMatches::~IOnlineGameMatches

Plugins/Online/OnlineSubsystem/Source/Public/Interfaces/OnlineGameMatchesInterface.h, строка 335 · prototype

```
IOnlineGameMatches::~IOnlineGameMatches()
```

Явное объявление · строки 335–335

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-549929"></a>

## IOnlineGameMatches::CreateGameMatch

Plugins/Online/OnlineSubsystem/Source/Public/Interfaces/OnlineGameMatchesInterface.h, строка 344 · prototype

```
void IOnlineGameMatches::CreateGameMatch(const FUniqueNetId & UserId,const FGameMatchesData & MatchesData,const FOnCreateGameMatchComplete & CompletionDelegate)
```

Явное объявление · строки 344–344

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-549930"></a>

## IOnlineGameMatches::JoinGameMatch

Plugins/Online/OnlineSubsystem/Source/Public/Interfaces/OnlineGameMatchesInterface.h, строка 354 · prototype

```
void IOnlineGameMatches::JoinGameMatch(const FUniqueNetId & UserId,const FString & MatchId,const TArray<FJoinGameMatchPlayer> & GameMatchJoinPlayerData,const FOnJoinGameMatchComplete & CompletionDelegate)
```

Явное объявление · строки 354–354

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-549931"></a>

## IOnlineGameMatches::LeaveGameMatch

Plugins/Online/OnlineSubsystem/Source/Public/Interfaces/OnlineGameMatchesInterface.h, строка 364 · prototype

```
void IOnlineGameMatches::LeaveGameMatch(const FUniqueNetId & UserId,const FString & MatchId,const TArray<FLeaveGameMatchPlayer> & GameMatchLeavePlayerData,const FOnLeaveGameMatchComplete & CompletionDelegate)
```

Явное объявление · строки 364–364

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-549932"></a>

## IOnlineGameMatches::UpdateGameMatchStatus

Plugins/Online/OnlineSubsystem/Source/Public/Interfaces/OnlineGameMatchesInterface.h, строка 374 · prototype

```
void IOnlineGameMatches::UpdateGameMatchStatus(const FUniqueNetId & UserId,const FString & MatchId,const EUpdateGameMatchStatus & Status,const FOnGameMatchStatusUpdateComplete & CompletionDelegate)
```

Явное объявление · строки 374–374

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-549933"></a>

## IOnlineGameMatches::UpdateGameMatchDetails

Plugins/Online/OnlineSubsystem/Source/Public/Interfaces/OnlineGameMatchesInterface.h, строка 384 · prototype

```
void IOnlineGameMatches::UpdateGameMatchDetails(const FUniqueNetId & UserId,const FString & MatchId,const FGameMatchRoster & MatchRoster,const FOnUpdateGameMatchDetailsComplete & CompletionDelegate)
```

Явное объявление · строки 384–384

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-549934"></a>

## IOnlineGameMatches::ReportGameMatchResults

Plugins/Online/OnlineSubsystem/Source/Public/Interfaces/OnlineGameMatchesInterface.h, строка 394 · prototype

```
void IOnlineGameMatches::ReportGameMatchResults(const FUniqueNetId & UserId,const FString & MatchId,const FFinalGameMatchReport & FinalReport,const FOnGameMatchReportComplete & CompletionDelegate)
```

Явное объявление · строки 394–394

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-549935"></a>

## FGroupDisplayInfo::FGroupDisplayInfo

Plugins/Online/OnlineSubsystem/Source/Public/Interfaces/OnlineGroupsInterface.h, строка 14 · function

```
FGroupDisplayInfo::FGroupDisplayInfo()
```

AST · строки 14–16

```
15 Пустое тело функции.
```

<a id="sym-549936"></a>

## FGroupDisplayInfo::FGroupDisplayInfo

Plugins/Online/OnlineSubsystem/Source/Public/Interfaces/OnlineGroupsInterface.h, строка 18 · function

```
FGroupDisplayInfo::FGroupDisplayInfo(const FGroupDisplayInfo & Other)
```

AST · строки 18–25

```
19 Инициализирует — : Name(Other.Name) , Description(Other.Description) , Motto(Other.Motto) , Language(Other.Language) , InviteOnly(Other.InviteOnly)
24 Пустое тело функции.
```

<a id="sym-549937"></a>

## IGroupInfo::GetGroupId

Plugins/Online/OnlineSubsystem/Source/Public/Interfaces/OnlineGroupsInterface.h, строка 51 · prototype

```
FUniqueNetIdRef IGroupInfo::GetGroupId() const
```

Явное объявление · строки 51–51

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-549938"></a>

## IGroupInfo::GetNamespace

Plugins/Online/OnlineSubsystem/Source/Public/Interfaces/OnlineGroupsInterface.h, строка 54 · prototype

```
const FString & IGroupInfo::GetNamespace() const
```

Явное объявление · строки 54–54

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-549939"></a>

## IGroupInfo::GetDisplayInfo

Plugins/Online/OnlineSubsystem/Source/Public/Interfaces/OnlineGroupsInterface.h, строка 57 · prototype

```
const FGroupDisplayInfo & IGroupInfo::GetDisplayInfo() const
```

Явное объявление · строки 57–57

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-549940"></a>

## IGroupInfo::GetOwner

Plugins/Online/OnlineSubsystem/Source/Public/Interfaces/OnlineGroupsInterface.h, строка 60 · prototype

```
FUniqueNetIdRef IGroupInfo::GetOwner() const
```

Явное объявление · строки 60–60

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-549941"></a>

## IGroupInfo::GetSize

Plugins/Online/OnlineSubsystem/Source/Public/Interfaces/OnlineGroupsInterface.h, строка 63 · prototype

```
uint32 IGroupInfo::GetSize() const
```

Явное объявление · строки 63–63

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-549942"></a>

## IGroupInfo::GetCreatedAt

Plugins/Online/OnlineSubsystem/Source/Public/Interfaces/OnlineGroupsInterface.h, строка 66 · prototype

```
const FDateTime & IGroupInfo::GetCreatedAt() const
```

Явное объявление · строки 66–66

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-549943"></a>

## IGroupInfo::GetLastUpdated

Plugins/Online/OnlineSubsystem/Source/Public/Interfaces/OnlineGroupsInterface.h, строка 69 · prototype

```
const FDateTime & IGroupInfo::GetLastUpdated() const
```

Явное объявление · строки 69–69

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-549944"></a>

## FGroupMember::GetId

Plugins/Online/OnlineSubsystem/Source/Public/Interfaces/OnlineGroupsInterface.h, строка 77 · function

```
FUniqueNetIdPtr FGroupMember::GetId() const
```

AST · строки 77–77

```
77 Возвращает AccountId
```

<a id="sym-549945"></a>

## FGroupMemberInvite::GetId

Plugins/Online/OnlineSubsystem/Source/Public/Interfaces/OnlineGroupsInterface.h, строка 90 · function

```
FUniqueNetIdPtr FGroupMemberInvite::GetId() const
```

AST · строки 90–90

```
90 Возвращает AccountId
```

<a id="sym-549946"></a>

## FGroupMemberRequest::GetId

Plugins/Online/OnlineSubsystem/Source/Public/Interfaces/OnlineGroupsInterface.h, строка 102 · function

```
FUniqueNetIdPtr FGroupMemberRequest::GetId() const
```

AST · строки 102–102

```
102 Возвращает AccountId
```

<a id="sym-549947"></a>

## FGroupDenylistEntry::GetId

Plugins/Online/OnlineSubsystem/Source/Public/Interfaces/OnlineGroupsInterface.h, строка 113 · function

```
FUniqueNetIdPtr FGroupDenylistEntry::GetId() const
```

AST · строки 113–113

```
113 Возвращает AccountId
```

<a id="sym-549948"></a>

## FUserMembershipEntry::GetId

Plugins/Online/OnlineSubsystem/Source/Public/Interfaces/OnlineGroupsInterface.h, строка 124 · function

```
FUniqueNetIdPtr FUserMembershipEntry::GetId() const
```

AST · строки 124–124

```
124 Возвращает AccountId
```

<a id="sym-549949"></a>

## FApplicationEntry::GetId

Plugins/Online/OnlineSubsystem/Source/Public/Interfaces/OnlineGroupsInterface.h, строка 156 · function

```
FUniqueNetIdPtr FApplicationEntry::GetId() const
```

AST · строки 156–156

```
156 Возвращает AccountId
```

<a id="sym-549950"></a>

## FInvitationEntry::GetId

Plugins/Online/OnlineSubsystem/Source/Public/Interfaces/OnlineGroupsInterface.h, строка 179 · function

```
FUniqueNetIdPtr FInvitationEntry::GetId() const
```

AST · строки 179–179

```
179 Возвращает AccountId
```

<a id="sym-549951"></a>

## TGroupConfigEntry::GetId

Plugins/Online/OnlineSubsystem/Source/Public/Interfaces/OnlineGroupsInterface.h, строка 203 · function

```
FUniqueNetIdPtr TGroupConfigEntry::GetId() const
```

AST · строки 203–203

```
203 Возвращает AccountId
```

<a id="sym-549952"></a>

## IGroupUserCollection::GetEntry

Plugins/Online/OnlineSubsystem/Source/Public/Interfaces/OnlineGroupsInterface.h, строка 221 · prototype

```
const EntryType * IGroupUserCollection::GetEntry(const FUniqueNetId & EntryId) const
```

Явное объявление · строки 221–221

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-549953"></a>

## IGroupUserCollection::GetEntry

Plugins/Online/OnlineSubsystem/Source/Public/Interfaces/OnlineGroupsInterface.h, строка 222 · prototype

```
EntryType * IGroupUserCollection::GetEntry(const FUniqueNetId & EntryId)
```

Явное объявление · строки 222–222

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-549954"></a>

## IGroupUserCollection::GetCollectionId

Plugins/Online/OnlineSubsystem/Source/Public/Interfaces/OnlineGroupsInterface.h, строка 223 · prototype

```
FUniqueNetIdRef IGroupUserCollection::GetCollectionId() const
```

Явное объявление · строки 223–223

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-549955"></a>

## IGroupUserCollection::CopyEntries

Plugins/Online/OnlineSubsystem/Source/Public/Interfaces/OnlineGroupsInterface.h, строка 224 · prototype

```
void IGroupUserCollection::CopyEntries(TArray<EntryType> & Out) const
```

Явное объявление · строки 224–224

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-549956"></a>

## FGroupsResult::DidSucceed

Plugins/Online/OnlineSubsystem/Source/Public/Interfaces/OnlineGroupsInterface.h, строка 310 · function

```
bool FGroupsResult::DidSucceed() const
```

AST · строки 310–310

```
310 Возвращает (HttpStatus / 100) == 2
```

<a id="sym-549957"></a>

## FGroupsResult::FGroupsResult

Plugins/Online/OnlineSubsystem/Source/Public/Interfaces/OnlineGroupsInterface.h, строка 312 · function

```
FGroupsResult::FGroupsResult(int32 InHttpStatus=0,FUniqueNetIdPtr InPrimaryId=nullptr)
```

AST · строки 312–317

```
313 Инициализирует — : HttpStatus(InHttpStatus) , PrimaryId(InPrimaryId) , ErrorContent()
316 Пустое тело функции.
```

<a id="sym-549958"></a>

## FGroupsResult::FGroupsResult

Plugins/Online/OnlineSubsystem/Source/Public/Interfaces/OnlineGroupsInterface.h, строка 319 · function

```
FGroupsResult::FGroupsResult(int32 InHttpStatus,const FString & Error,FUniqueNetIdPtr InPrimaryId=nullptr)
```

AST · строки 319–324

```
320 Инициализирует — : HttpStatus(InHttpStatus) , PrimaryId(InPrimaryId) , ErrorContent(Error)
323 Пустое тело функции.
```

<a id="sym-549959"></a>

## DECLARE_DELEGATE_OneParam

Plugins/Online/OnlineSubsystem/Source/Public/Interfaces/OnlineGroupsInterface.h, строка 333 · prototype

```
DECLARE_DELEGATE_OneParam(FOnGroupsRequestCompleted,FGroupsResult)
```

Явное объявление · строки 333–333

```
Объявляет одноадресный делегат. Аргументы объявления — (FOnGroupsRequestCompleted,FGroupsResult). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:48  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-549960"></a>

## FFindGroupsResult::FFindGroupsResult

Plugins/Online/OnlineSubsystem/Source/Public/Interfaces/OnlineGroupsInterface.h, строка 345 · function

```
FFindGroupsResult::FFindGroupsResult()
```

AST · строки 345–348

```
346 Инициализирует — : bDidSucceed(false)
347 Пустое тело функции.
```

<a id="sym-549961"></a>

## DECLARE_DELEGATE_OneParam

Plugins/Online/OnlineSubsystem/Source/Public/Interfaces/OnlineGroupsInterface.h, строка 350 · prototype

```
DECLARE_DELEGATE_OneParam(FOnFindGroupsCompleted,FFindGroupsResult)
```

Явное объявление · строки 350–350

```
Объявляет одноадресный делегат. Аргументы объявления — (FOnFindGroupsCompleted,FFindGroupsResult). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:48  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-549962"></a>

## IOnlineGroups::DECLARE_MULTICAST_DELEGATE_OneParam

Plugins/Online/OnlineSubsystem/Source/Public/Interfaces/OnlineGroupsInterface.h, строка 366 · prototype

```
IOnlineGroups::DECLARE_MULTICAST_DELEGATE_OneParam(FOnGroupUpdated,const FUniqueNetId &)
```

Явное объявление · строки 366–366

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnGroupUpdated,const FUniqueNetId &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:49  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-549963"></a>

## IOnlineGroups::CreateGroup

Plugins/Online/OnlineSubsystem/Source/Public/Interfaces/OnlineGroupsInterface.h, строка 381 · prototype

```
void IOnlineGroups::CreateGroup(const FUniqueNetId & ContextUserId,const FGroupDisplayInfo & GroupInfo,const FOnGroupsRequestCompleted & OnCompleted)
```

Явное объявление · строки 381–381

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-549964"></a>

## IOnlineGroups::FindGroups

Plugins/Online/OnlineSubsystem/Source/Public/Interfaces/OnlineGroupsInterface.h, строка 391 · prototype

```
void IOnlineGroups::FindGroups(const FUniqueNetId & ContextUserId,const FGroupSearchOptions & SearchOptions,const FOnFindGroupsCompleted & OnCompleted)
```

Явное объявление · строки 391–391

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-549965"></a>

## IOnlineGroups::QueryGroupInfo

Plugins/Online/OnlineSubsystem/Source/Public/Interfaces/OnlineGroupsInterface.h, строка 403 · prototype

```
void IOnlineGroups::QueryGroupInfo(const FUniqueNetId & ContextUserId,const FUniqueNetId & GroupId,const FOnGroupsRequestCompleted & OnCompleted)
```

Явное объявление · строки 403–403

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-549966"></a>

## IOnlineGroups::QueryGroupNameExist

Plugins/Online/OnlineSubsystem/Source/Public/Interfaces/OnlineGroupsInterface.h, строка 415 · prototype

```
void IOnlineGroups::QueryGroupNameExist(const FUniqueNetId & ContextUserId,const FString & GroupName,const FOnGroupsRequestCompleted & OnCompleted)
```

Явное объявление · строки 415–415

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-549967"></a>

## IOnlineGroups::GetCachedGroupInfo

Plugins/Online/OnlineSubsystem/Source/Public/Interfaces/OnlineGroupsInterface.h, строка 427 · prototype

```
TSharedPtr<const IGroupInfo> IOnlineGroups::GetCachedGroupInfo(const FUniqueNetId & ContextUserId,const FUniqueNetId & GroupId)
```

Явное объявление · строки 427–427

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-549968"></a>

## IOnlineGroups::JoinGroup

Plugins/Online/OnlineSubsystem/Source/Public/Interfaces/OnlineGroupsInterface.h, строка 439 · prototype

```
void IOnlineGroups::JoinGroup(const FUniqueNetId & ContextUserId,const FUniqueNetId & GroupId,const FOnGroupsRequestCompleted & OnCompleted)
```

Явное объявление · строки 439–439

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-549969"></a>

## IOnlineGroups::LeaveGroup

Plugins/Online/OnlineSubsystem/Source/Public/Interfaces/OnlineGroupsInterface.h, строка 451 · prototype

```
void IOnlineGroups::LeaveGroup(const FUniqueNetId & ContextUserId,const FUniqueNetId & GroupId,const FOnGroupsRequestCompleted & OnCompleted)
```

Явное объявление · строки 451–451

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-549970"></a>

## IOnlineGroups::CancelRequest

Plugins/Online/OnlineSubsystem/Source/Public/Interfaces/OnlineGroupsInterface.h, строка 461 · prototype

```
void IOnlineGroups::CancelRequest(const FUniqueNetId & ContextUserId,const FUniqueNetId & GroupId,const FOnGroupsRequestCompleted & OnCompleted)
```

Явное объявление · строки 461–461

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-549971"></a>

## IOnlineGroups::AcceptInvite

Plugins/Online/OnlineSubsystem/Source/Public/Interfaces/OnlineGroupsInterface.h, строка 473 · prototype

```
void IOnlineGroups::AcceptInvite(const FUniqueNetId & ContextUserId,const FUniqueNetId & GroupId,const FOnGroupsRequestCompleted & OnCompleted)
```

Явное объявление · строки 473–473

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-549972"></a>

## IOnlineGroups::DeclineInvite

Plugins/Online/OnlineSubsystem/Source/Public/Interfaces/OnlineGroupsInterface.h, строка 485 · prototype

```
void IOnlineGroups::DeclineInvite(const FUniqueNetId & ContextUserId,const FUniqueNetId & GroupId,const FOnGroupsRequestCompleted & OnCompleted)
```

Явное объявление · строки 485–485

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-549973"></a>

## IOnlineGroups::QueryGroupRoster

Plugins/Online/OnlineSubsystem/Source/Public/Interfaces/OnlineGroupsInterface.h, строка 497 · prototype

```
void IOnlineGroups::QueryGroupRoster(const FUniqueNetId & ContextUserId,const FUniqueNetId & GroupId,const FOnGroupsRequestCompleted & OnCompleted)
```

Явное объявление · строки 497–497

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-549974"></a>

## IOnlineGroups::GetCachedGroupRoster

Plugins/Online/OnlineSubsystem/Source/Public/Interfaces/OnlineGroupsInterface.h, строка 508 · prototype

```
TSharedPtr<const IGroupRoster> IOnlineGroups::GetCachedGroupRoster(const FUniqueNetId & ContextUserId,const FUniqueNetId & GroupId)
```

Явное объявление · строки 508–508

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-549975"></a>

## IOnlineGroups::QueryUserMembership

Plugins/Online/OnlineSubsystem/Source/Public/Interfaces/OnlineGroupsInterface.h, строка 519 · prototype

```
void IOnlineGroups::QueryUserMembership(const FUniqueNetId & ContextUserId,const FUniqueNetId & UserId,const FOnGroupsRequestCompleted & OnCompleted)
```

Явное объявление · строки 519–519

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-549976"></a>

## IOnlineGroups::GetCachedUserMembership

Plugins/Online/OnlineSubsystem/Source/Public/Interfaces/OnlineGroupsInterface.h, строка 532 · prototype

```
TSharedPtr<const IUserMembership> IOnlineGroups::GetCachedUserMembership(const FUniqueNetId & ContextUserId,const FUniqueNetId & UserId)
```

Явное объявление · строки 532–532

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-549977"></a>

## IOnlineGroups::QueryOutgoingApplications

Plugins/Online/OnlineSubsystem/Source/Public/Interfaces/OnlineGroupsInterface.h, строка 543 · prototype

```
void IOnlineGroups::QueryOutgoingApplications(const FUniqueNetId & ContextUserId,const FUniqueNetId & UserId,const FOnGroupsRequestCompleted & OnCompleted)
```

Явное объявление · строки 543–543

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-549978"></a>

## IOnlineGroups::GetCachedApplications

Plugins/Online/OnlineSubsystem/Source/Public/Interfaces/OnlineGroupsInterface.h, строка 554 · prototype

```
TSharedPtr<const IApplications> IOnlineGroups::GetCachedApplications(const FUniqueNetId & ContextUserId,const FUniqueNetId & UserId)
```

Явное объявление · строки 554–554

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-549979"></a>

## IOnlineGroups::QueryOutgoingInvitations

Plugins/Online/OnlineSubsystem/Source/Public/Interfaces/OnlineGroupsInterface.h, строка 565 · prototype

```
void IOnlineGroups::QueryOutgoingInvitations(const FUniqueNetId & ContextUserId,const FUniqueNetId & UserId,const FOnGroupsRequestCompleted & OnCompleted)
```

Явное объявление · строки 565–565

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-549980"></a>

## IOnlineGroups::QueryIncomingInvitations

Plugins/Online/OnlineSubsystem/Source/Public/Interfaces/OnlineGroupsInterface.h, строка 576 · prototype

```
void IOnlineGroups::QueryIncomingInvitations(const FUniqueNetId & ContextUserId,const FUniqueNetId & UserId,const FOnGroupsRequestCompleted & OnCompleted)
```

Явное объявление · строки 576–576

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-549981"></a>

## IOnlineGroups::GetCachedInvitations

Plugins/Online/OnlineSubsystem/Source/Public/Interfaces/OnlineGroupsInterface.h, строка 587 · prototype

```
TSharedPtr<const IInvitations> IOnlineGroups::GetCachedInvitations(const FUniqueNetId & ContextUserId,const FUniqueNetId & UserId)
```

Явное объявление · строки 587–587

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-549982"></a>

## IOnlineGroups::UpdateGroupInfo

Plugins/Online/OnlineSubsystem/Source/Public/Interfaces/OnlineGroupsInterface.h, строка 601 · prototype

```
void IOnlineGroups::UpdateGroupInfo(const FUniqueNetId & ContextUserId,const FUniqueNetId & GroupId,const FGroupDisplayInfo & GroupInfo,const FOnGroupsRequestCompleted & OnCompleted)
```

Явное объявление · строки 601–601

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-549983"></a>

## IOnlineGroups::AcceptUser

Plugins/Online/OnlineSubsystem/Source/Public/Interfaces/OnlineGroupsInterface.h, строка 612 · prototype

```
void IOnlineGroups::AcceptUser(const FUniqueNetId & ContextUserId,const FUniqueNetId & GroupId,const FUniqueNetId & UserId,const FOnGroupsRequestCompleted & OnCompleted)
```

Явное объявление · строки 612–612

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-549984"></a>

## IOnlineGroups::DeclineUser

Plugins/Online/OnlineSubsystem/Source/Public/Interfaces/OnlineGroupsInterface.h, строка 623 · prototype

```
void IOnlineGroups::DeclineUser(const FUniqueNetId & ContextUserId,const FUniqueNetId & GroupId,const FUniqueNetId & UserId,const FOnGroupsRequestCompleted & OnCompleted)
```

Явное объявление · строки 623–623

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-549985"></a>

## IOnlineGroups::InviteUser

Plugins/Online/OnlineSubsystem/Source/Public/Interfaces/OnlineGroupsInterface.h, строка 635 · prototype

```
void IOnlineGroups::InviteUser(const FUniqueNetId & ContextUserId,const FUniqueNetId & GroupId,const FUniqueNetId & UserId,bool bAllowBlocked,const FOnGroupsRequestCompleted & OnCompleted)
```

Явное объявление · строки 635–635

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-549986"></a>

## IOnlineGroups::InviteUser

Plugins/Online/OnlineSubsystem/Source/Public/Interfaces/OnlineGroupsInterface.h, строка 646 · function

```
void IOnlineGroups::InviteUser(const FUniqueNetId & ContextUserId,const FUniqueNetId & GroupId,const FUniqueNetId & UserId,const FOnGroupsRequestCompleted & OnCompleted)
```

Передаёт управление InviteUser с аргументами ContextUserId, GroupId, UserId, false, OnCompleted. Сам вызов записан как отдельная инструкция.

AST · строки 646–649

```
648 Вызывает InviteUser(ContextUserId, GroupId, UserId, false, OnCompleted)
```

<a id="sym-549987"></a>

## IOnlineGroups::CancelInvite

Plugins/Online/OnlineSubsystem/Source/Public/Interfaces/OnlineGroupsInterface.h, строка 660 · prototype

```
void IOnlineGroups::CancelInvite(const FUniqueNetId & ContextUserId,const FUniqueNetId & GroupId,const FUniqueNetId & UserId,const FOnGroupsRequestCompleted & OnCompleted)
```

Явное объявление · строки 660–660

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-549988"></a>

## IOnlineGroups::RemoveUser

Plugins/Online/OnlineSubsystem/Source/Public/Interfaces/OnlineGroupsInterface.h, строка 671 · prototype

```
void IOnlineGroups::RemoveUser(const FUniqueNetId & ContextUserId,const FUniqueNetId & GroupId,const FUniqueNetId & UserId,const FOnGroupsRequestCompleted & OnCompleted)
```

Явное объявление · строки 671–671

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-549989"></a>

## IOnlineGroups::PromoteUser

Plugins/Online/OnlineSubsystem/Source/Public/Interfaces/OnlineGroupsInterface.h, строка 682 · prototype

```
void IOnlineGroups::PromoteUser(const FUniqueNetId & ContextUserId,const FUniqueNetId & GroupId,const FUniqueNetId & UserId,const FOnGroupsRequestCompleted & OnCompleted)
```

Явное объявление · строки 682–682

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-549990"></a>

## IOnlineGroups::DemoteUser

Plugins/Online/OnlineSubsystem/Source/Public/Interfaces/OnlineGroupsInterface.h, строка 693 · prototype

```
void IOnlineGroups::DemoteUser(const FUniqueNetId & ContextUserId,const FUniqueNetId & GroupId,const FUniqueNetId & UserId,const FOnGroupsRequestCompleted & OnCompleted)
```

Явное объявление · строки 693–693

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-549991"></a>

## IOnlineGroups::BlockUser

Plugins/Online/OnlineSubsystem/Source/Public/Interfaces/OnlineGroupsInterface.h, строка 708 · prototype

```
void IOnlineGroups::BlockUser(const FUniqueNetId & ContextUserId,const FUniqueNetId & GroupId,const FUniqueNetId & UserId,const FOnGroupsRequestCompleted & OnCompleted)
```

Явное объявление · строки 708–708

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-549992"></a>

## IOnlineGroups::UnblockUser

Plugins/Online/OnlineSubsystem/Source/Public/Interfaces/OnlineGroupsInterface.h, строка 719 · prototype

```
void IOnlineGroups::UnblockUser(const FUniqueNetId & ContextUserId,const FUniqueNetId & GroupId,const FUniqueNetId & UserId,const FOnGroupsRequestCompleted & OnCompleted)
```

Явное объявление · строки 719–719

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-549993"></a>

## IOnlineGroups::QueryGroupInvites

Plugins/Online/OnlineSubsystem/Source/Public/Interfaces/OnlineGroupsInterface.h, строка 731 · prototype

```
void IOnlineGroups::QueryGroupInvites(const FUniqueNetId & ContextUserId,const FUniqueNetId & GroupId,const FOnGroupsRequestCompleted & OnCompleted)
```

Явное объявление · строки 731–731

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-549994"></a>

## IOnlineGroups::GetCachedGroupInvites

Plugins/Online/OnlineSubsystem/Source/Public/Interfaces/OnlineGroupsInterface.h, строка 741 · prototype

```
TSharedPtr<const IGroupInvites> IOnlineGroups::GetCachedGroupInvites(const FUniqueNetId & ContextUserId,const FUniqueNetId & GroupId)
```

Явное объявление · строки 741–741

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-549995"></a>

## IOnlineGroups::QueryGroupRequests

Plugins/Online/OnlineSubsystem/Source/Public/Interfaces/OnlineGroupsInterface.h, строка 753 · prototype

```
void IOnlineGroups::QueryGroupRequests(const FUniqueNetId & ContextUserId,const FUniqueNetId & GroupId,const FOnGroupsRequestCompleted & OnCompleted)
```

Явное объявление · строки 753–753

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-549996"></a>

## IOnlineGroups::GetCachedGroupRequests

Plugins/Online/OnlineSubsystem/Source/Public/Interfaces/OnlineGroupsInterface.h, строка 763 · prototype

```
TSharedPtr<const IGroupRequests> IOnlineGroups::GetCachedGroupRequests(const FUniqueNetId & ContextUserId,const FUniqueNetId & GroupId)
```

Явное объявление · строки 763–763

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-549997"></a>

## IOnlineGroups::QueryGroupDenylist

Plugins/Online/OnlineSubsystem/Source/Public/Interfaces/OnlineGroupsInterface.h, строка 775 · prototype

```
void IOnlineGroups::QueryGroupDenylist(const FUniqueNetId & ContextUserId,const FUniqueNetId & GroupId,const FOnGroupsRequestCompleted & OnCompleted)
```

Явное объявление · строки 775–775

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-549998"></a>

## IOnlineGroups::GetCachedGroupDenylist

Plugins/Online/OnlineSubsystem/Source/Public/Interfaces/OnlineGroupsInterface.h, строка 785 · prototype

```
TSharedPtr<const IGroupDenylist> IOnlineGroups::GetCachedGroupDenylist(const FUniqueNetId & ContextUserId,const FUniqueNetId & GroupId)
```

Явное объявление · строки 785–785

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-549999"></a>

## IOnlineGroups::QueryIncomingApplications

Plugins/Online/OnlineSubsystem/Source/Public/Interfaces/OnlineGroupsInterface.h, строка 796 · prototype

```
void IOnlineGroups::QueryIncomingApplications(const FUniqueNetId & ContextUserId,const FUniqueNetId & UserId,const FOnGroupsRequestCompleted & OnCompleted)
```

Явное объявление · строки 796–796

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-550000"></a>

## IOnlineGroups::QueryConfigHeadcount

Plugins/Online/OnlineSubsystem/Source/Public/Interfaces/OnlineGroupsInterface.h, строка 803 · prototype

```
void IOnlineGroups::QueryConfigHeadcount(const FUniqueNetId & ContextUserId,const FOnGroupsRequestCompleted & OnCompleted)
```

Явное объявление · строки 803–803

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

