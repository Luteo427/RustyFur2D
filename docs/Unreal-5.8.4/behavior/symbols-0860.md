# Записи 859001–860000

[По модулям](README.md) · [Предыдущий том](symbols-0859.md) · [Следующий том](symbols-0861.md)

<a id="sym-859001"></a>

## DEFINE_LOG_CATEGORY_STATIC

Plugins/VirtualProduction/CaptureManager/CaptureManagerEditor/Source/LiveLinkHubWorkerManager/Private/IngestProcess/IngestCaptureDataProcess.cpp, строка 23 · prototype

```
DEFINE_LOG_CATEGORY_STATIC(LogIngestCaptureDataProcess,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-424)

<a id="sym-859002"></a>

## GetIngestDataFileName

Plugins/VirtualProduction/CaptureManager/CaptureManagerEditor/Source/LiveLinkHubWorkerManager/Private/IngestProcess/IngestCaptureDataProcess.cpp, строка 27 · function

```
TOptional<FString> GetIngestDataFileName(FString InTakeStoragePath)
```

AST · строки 27–54

```
29 Объявляет — IFileManager& FileManager = IFileManager::Get();
31 Объявляет — FString FileName = TEXT("");
32 Вызывает FileManager.IterateDirectory(*InTakeStoragePath, [&FileName](const TCHAR* InFileOrDirectoryName, bool bInIsDirectory) { if (bInIsDirectory) { return true; } if (FPaths::GetExtension(InFileOrDirectoryName) == FIngestCaptureData::Extension) { FileName = InFileOrDirectoryName; return false; } return true; })
48 Если (FileName.IsEmpty())
50   Возвращает {}
53 Возвращает FileName
```

<a id="sym-859003"></a>

## GetIngestDataFileName::__anon9fb603810102

Plugins/VirtualProduction/CaptureManager/CaptureManagerEditor/Source/LiveLinkHubWorkerManager/Private/IngestProcess/IngestCaptureDataProcess.cpp, строка 33 · function

```
GetIngestDataFileName::__anon9fb603810102(const TCHAR* InFileOrDirectoryName, bool bInIsDirectory)
```

Лямбда AST · строки 33–46

```
32 Захват лямбды — [&FileName]
34 Если (bInIsDirectory)
36   Возвращает true
39 Если (FPaths::GetExtension(InFileOrDirectoryName) == FIngestCaptureData::Extension)
41   Записывает в FileName значение InFileOrDirectoryName
42   Возвращает false
45 Возвращает true
```

<a id="sym-859004"></a>

## FIngestCaptureDataProcess::StartIngestProcess

Plugins/VirtualProduction/CaptureManager/CaptureManagerEditor/Source/LiveLinkHubWorkerManager/Private/IngestProcess/IngestCaptureDataProcess.cpp, строка 56 · function

```
TValueOrError<FIngestProcessResult,FText> FIngestCaptureDataProcess::StartIngestProcess(const FString & InTakeStoragePath,const FString & InDeviceName,const FGuid & InTakeUploadId)
```

AST · строки 56–98

```
60 Объявляет — using namespace UE::CaptureManager;
62 Объявляет — TOptional<FString> IngestDataFileName = GetIngestDataFileName(InTakeStoragePath);
63 Если (!IngestDataFileName.IsSet())
65   Объявляет — FText Message = FText::Format(LOCTEXT("StartIngestProcess_TakeFileMissing", "Ingest capture data file is not found: {0}"), FText::FromString(*InTakeStoragePath));
67   Вызывает UE_LOGF(LogIngestCaptureDataProcess, Error, "%ls", *Message.ToString())
68   Возвращает MakeError(MoveTemp(Message))
71 Объявляет — const FString IngestCaptureDataFilePath = IngestDataFileName.GetValue();
73 Объявляет — IngestCaptureData::FParseResult IngestCaptureDataParseResult = IngestCaptureData::ParseFile(IngestCaptureDataFilePath);
74 Если (IngestCaptureDataParseResult.HasError())
76   Объявляет — FText Message = FText::Format(LOCTEXT("StartIngestProcess_TakeMetadataFailure", "Failed to read capture data file metadata: {0} - {1}"), IngestCaptureDataParseResult.GetError(), FText::FromString(*InTakeStoragePath));
80   Вызывает UE_LOGF(LogIngestCaptureDataProcess, Error, "%ls", *Message.ToString())
81   Возвращает MakeError(MoveTemp(Message))
84 Объявляет — FIngestCaptureData IngestCaptureData = IngestCaptureDataParseResult.GetValue();
86 Вызывает IngestCaptureData.MakePathsAbsolute(InTakeStoragePath)
88 Объявляет — FCreateAssetsData AssetCreationData = PrepareAssetsData(InTakeUploadId, InDeviceName, IngestCaptureData);
90 Объявляет — FIngestProcessResult IngestProcessResult;
91 Записывает в IngestProcessResult.TakeIngestPackagePath значение AssetCreationData.PackagePath
92 Вызывает IngestProcessResult.AssetsData.Add(AssetCreationData)
94 Записывает в IngestProcessResult.CaptureDataTakeInfo значение BuildTakeInfo(AssetCreationData, IngestCaptureData)
96 Возвращает MakeValue(MoveTemp(IngestProcessResult))
```

<a id="sym-859005"></a>

## FIngestCaptureDataProcess::PrepareAssetsData

Plugins/VirtualProduction/CaptureManager/CaptureManagerEditor/Source/LiveLinkHubWorkerManager/Private/IngestProcess/IngestCaptureDataProcess.cpp, строка 100 · function

```
UE::CaptureManager::FCreateAssetsData FIngestCaptureDataProcess::PrepareAssetsData(const FGuid & InTakeUploadId,const FString & InDeviceName,const FIngestCaptureData & InIngestCaptureData)
```

AST · строки 100–120

```
106 Объявляет — using namespace UE::CaptureManager;
108 Объявляет — FCreateAssetsData CreateAssetsData;
110 Вызывает CallOnGameThread( [&InIngestCaptureData, &InTakeUploadId, &InDeviceName, &CreateAssetsData]() { // Needs to be on the game thread as we're using naming tokens FAssetNamingStrategy AssetNamingStrategy(InIngestCaptureData, InTakeUploadId.ToString(), InDeviceName); CreateAssetsData = BuildAssetData(InIngestCaptureData, AssetNamingStrategy); } )
119 Возвращает CreateAssetsData
```

<a id="sym-859006"></a>

## FIngestCaptureDataProcess::PrepareAssetsData::__anon9fb603810202

Plugins/VirtualProduction/CaptureManager/CaptureManagerEditor/Source/LiveLinkHubWorkerManager/Private/IngestProcess/IngestCaptureDataProcess.cpp, строка 112 · function

```
FIngestCaptureDataProcess::PrepareAssetsData::__anon9fb603810202()
```

Лямбда AST · строки 112–116

```
111 Захват лямбды — [&InIngestCaptureData, &InTakeUploadId, &InDeviceName, &CreateAssetsData]
114 Объявляет — FAssetNamingStrategy AssetNamingStrategy(InIngestCaptureData, InTakeUploadId.ToString(), InDeviceName);
115 Записывает в CreateAssetsData значение BuildAssetData(InIngestCaptureData, AssetNamingStrategy)
```

<a id="sym-859007"></a>

## FIngestCaptureDataProcess::StartIngestProcess

Plugins/VirtualProduction/CaptureManager/CaptureManagerEditor/Source/LiveLinkHubWorkerManager/Private/IngestProcess/IngestCaptureDataProcess.h, строка 16 · prototype

```
TValueOrError<FIngestProcessResult,FText> FIngestCaptureDataProcess::StartIngestProcess(const FString & InTakeStoragePath,const FString & InDeviceName,const FGuid & InTakeUploadId)
```

[Разбор связанной реализации](symbols-0860.md#sym-859004)

<a id="sym-859008"></a>

## FIngestCaptureDataProcess::PrepareAssetsData

Plugins/VirtualProduction/CaptureManager/CaptureManagerEditor/Source/LiveLinkHubWorkerManager/Private/IngestProcess/IngestCaptureDataProcess.h, строка 22 · prototype

```
UE::CaptureManager::FCreateAssetsData FIngestCaptureDataProcess::PrepareAssetsData(const FGuid & InTakeUploadId,const FString & InDeviceName,const FIngestCaptureData & InIngestCaptureData)
```

[Разбор связанной реализации](symbols-0860.md#sym-859005)

<a id="sym-859009"></a>

## DEFINE_LOG_CATEGORY

Plugins/VirtualProduction/CaptureManager/CaptureManagerEditor/Source/LiveLinkHubWorkerManager/Private/LiveLinkHubWorker.cpp, строка 35 · prototype

```
DEFINE_LOG_CATEGORY(LogLiveLinkHubWorker)
```

[Одноимённые определения макроса](macros.md#macro-422)

<a id="sym-859010"></a>

## UE::CaptureManager::Private::PublishProgressEvent

Plugins/VirtualProduction/CaptureManager/CaptureManagerEditor/Source/LiveLinkHubWorkerManager/Private/LiveLinkHubWorker.cpp, строка 39 · function

```
void UE::CaptureManager::Private::PublishProgressEvent(TSharedPtr<FLiveLinkHubImportWorker::FEditorMessenger> InMessenger,const FGuid & InCaptureSourceId,const FGuid & InTakeUploadId,double InProgress)
```

Передаёт управление InMessenger->SendUploadStateMessage с аргументами InCaptureSourceId, InTakeUploadId, InProgress. Сам вызов записан как отдельная инструкция.

AST · строки 39–45

```
44 Вызывает InMessenger->SendUploadStateMessage(InCaptureSourceId, InTakeUploadId, InProgress)
```

<a id="sym-859011"></a>

## UE::CaptureManager::Private::PublishDoneEvent

Plugins/VirtualProduction/CaptureManager/CaptureManagerEditor/Source/LiveLinkHubWorkerManager/Private/LiveLinkHubWorker.cpp, строка 47 · function

```
void UE::CaptureManager::Private::PublishDoneEvent(TSharedPtr<FLiveLinkHubImportWorker::FEditorMessenger> InMessenger,const FGuid & InCaptureSourceId,const FGuid & InTakeUploadId,FString InMessage=TEXT (""),int32 InCode=0)
```

AST · строки 47–54

```
53 Вызывает InMessenger->SendUploadDoneMessage(InCaptureSourceId, InTakeUploadId, MoveTemp(InMessage), InCode)
```

<a id="sym-859012"></a>

## UE::CaptureManager::Private::FLiveLinkHubImportWorker::Create

Plugins/VirtualProduction/CaptureManager/CaptureManagerEditor/Source/LiveLinkHubWorkerManager/Private/LiveLinkHubWorker.cpp, строка 56 · function

```
TSharedPtr<FLiveLinkHubImportWorker> UE::CaptureManager::Private::FLiveLinkHubImportWorker::Create(TWeakPtr<FEditorMessenger> InEditorMessenger)
```

AST · строки 56–68

```
58 Объявляет — TSharedPtr<FLiveLinkHubImportWorker> SharedWorker = MakeShared<FLiveLinkHubImportWorker>(MoveTemp(InEditorMessenger), FPrivateToken());
61 Объявляет — TSharedPtr<FEditorMessenger> SharedMessenger = SharedWorker->Messenger.Pin();
63 Объявляет — FLiveLinkHubExportServerModule& Module = FModuleManager::LoadModuleChecked<FLiveLinkHubExportServerModule>("LiveLinkHubExportServer");
64 Вызывает Module.RegisterExportServerHandler(SharedMessenger->GetAddress().ToString(), FLiveLinkHubExportServer::FFileDataHandler::CreateSP(SharedWorker.ToSharedRef(), &FLiveLinkHubImportWorker::HandleTakeDownload))
67 Возвращает SharedWorker
```

<a id="sym-859013"></a>

## UE::CaptureManager::Private::FLiveLinkHubImportWorker::FLiveLinkHubImportWorker

Plugins/VirtualProduction/CaptureManager/CaptureManagerEditor/Source/LiveLinkHubWorkerManager/Private/LiveLinkHubWorker.cpp, строка 70 · function

```
UE::CaptureManager::Private::FLiveLinkHubImportWorker::FLiveLinkHubImportWorker(TWeakPtr<FEditorMessenger> InEditorMessenger,FPrivateToken)
```

AST · строки 70–73

```
71 Инициализирует — : Messenger(MoveTemp(InEditorMessenger))
72 Пустое тело функции.
```

<a id="sym-859014"></a>

## UE::CaptureManager::Private::FLiveLinkHubImportWorker::~FLiveLinkHubImportWorker

Plugins/VirtualProduction/CaptureManager/CaptureManagerEditor/Source/LiveLinkHubWorkerManager/Private/LiveLinkHubWorker.cpp, строка 75 · function

```
UE::CaptureManager::Private::FLiveLinkHubImportWorker::~FLiveLinkHubImportWorker()
```

AST · строки 75–88

```
77 Объявляет — FLiveLinkHubExportServerModule* Module = FModuleManager::GetModulePtr<FLiveLinkHubExportServerModule>(TEXT("LiveLinkHubExportServer"));
79 Если (Module)
81   Объявляет — TSharedPtr<FEditorMessenger> SharedMessenger = Messenger.Pin();
83   Если (SharedMessenger.IsValid())
85     Вызывает Module->UnregisterExportServerHandler(SharedMessenger->GetAddress().ToString())
```

<a id="sym-859015"></a>

## UE::CaptureManager::Private::FLiveLinkHubImportWorker::EvaluateSettings

Plugins/VirtualProduction/CaptureManager/CaptureManagerEditor/Source/LiveLinkHubWorkerManager/Private/LiveLinkHubWorker.cpp, строка 90 · function

```
FString UE::CaptureManager::Private::FLiveLinkHubImportWorker::EvaluateSettings(const FUploadDataHeader & InHeader)
```

AST · строки 90–125

```
92 Объявляет — const UCaptureManagerEditorSettings* Settings = GetDefault<UCaptureManagerEditorSettings>();
94 Объявляет — FStringFormatNamedArguments GeneralNamedArgs;
96 Объявляет — using namespace UE::CaptureManager;
97 Вызывает GeneralNamedArgs.Add(Settings->GetGeneralNamingTokens()->GetToken(FString(GeneralTokens::IdKey)).Name, InHeader.TakeUploadId.ToString())
98 Вызывает GeneralNamedArgs.Add(Settings->GetGeneralNamingTokens()->GetToken(FString(GeneralTokens::DeviceKey)).Name, InHeader.CaptureSourceName)
99 Вызывает GeneralNamedArgs.Add(Settings->GetGeneralNamingTokens()->GetToken(FString(GeneralTokens::SlateKey)).Name, InHeader.Slate)
100 Вызывает GeneralNamedArgs.Add(Settings->GetGeneralNamingTokens()->GetToken(FString(GeneralTokens::TakeKey)).Name, InHeader.TakeNumber)
103 Объявляет — FString DataStorageOut;
105 Вызывает CallOnGameThread( [&DataStorageOut, &GeneralNamedArgs, Settings]() { UNamingTokensEngineSubsystem* NamingTokensSubsystem = GEngine->GetEngineSubsystem<UNamingTokensEngineSubsystem>(); check(NamingTokensSubsystem); FNamingTokenFilterArgs NamingTokenArgs; if (const TObjectPtr<const UCaptureManagerIngestNamingTokens> Tokens = Settings->GetGeneralNamingTokens()) { NamingTokenArgs.AdditionalNamespacesToInclude.Add(Tokens->GetNamespace()); } // Evaluate Storage Paths FString MediaDirectory = FString::Format(*Settings->MediaDirectory.Path, GeneralNamedArgs); FNamingTokenResultData MediaDirectoryResult = NamingTokensSubsystem->EvaluateTokenString(MediaDirectory, NamingTokenArgs); DataStorageOut = MediaDirectoryResult.EvaluatedText.ToString(); } )
124 Возвращает DataStorageOut
```

<a id="sym-859016"></a>

## UE::CaptureManager::Private::FLiveLinkHubImportWorker::EvaluateSettings::__anon06e866a90102

Plugins/VirtualProduction/CaptureManager/CaptureManagerEditor/Source/LiveLinkHubWorkerManager/Private/LiveLinkHubWorker.cpp, строка 107 · function

```
UE::CaptureManager::Private::FLiveLinkHubImportWorker::EvaluateSettings::__anon06e866a90102()
```

Лямбда AST · строки 107–121

```
106 Захват лямбды — [&DataStorageOut, &GeneralNamedArgs, Settings]
108 Объявляет — UNamingTokensEngineSubsystem* NamingTokensSubsystem = GEngine->GetEngineSubsystem<UNamingTokensEngineSubsystem>();
109 Вызывает check(NamingTokensSubsystem)
111 Объявляет — FNamingTokenFilterArgs NamingTokenArgs;
112 Если (const TObjectPtr<const UCaptureManagerIngestNamingTokens> Tokens = Settings->GetGeneralNamingTokens())
114   Вызывает NamingTokenArgs.AdditionalNamespacesToInclude.Add(Tokens->GetNamespace())
118 Объявляет — FString MediaDirectory = FString::Format(*Settings->MediaDirectory.Path, GeneralNamedArgs);
119 Объявляет — FNamingTokenResultData MediaDirectoryResult = NamingTokensSubsystem->EvaluateTokenString(MediaDirectory, NamingTokenArgs);
120 Записывает в DataStorageOut значение MediaDirectoryResult.EvaluatedText.ToString()
```

<a id="sym-859017"></a>

## UE::CaptureManager::Private::FLiveLinkHubImportWorker::HandleTakeDownload

Plugins/VirtualProduction/CaptureManager/CaptureManagerEditor/Source/LiveLinkHubWorkerManager/Private/LiveLinkHubWorker.cpp, строка 127 · function

```
bool UE::CaptureManager::Private::FLiveLinkHubImportWorker::HandleTakeDownload(FUploadDataHeader InHeader,TSharedPtr<UE::CaptureManager::FTcpClientHandler> InClient)
```

AST · строки 127–212

```
129 Объявляет — using namespace UE::CaptureManager;
131 Объявляет — TSharedPtr<FEditorMessenger> SharedMessenger = Messenger.Pin();
133 Если (!SharedMessenger.IsValid())
135   Возвращает false
138 Объявляет — FString DataStorage = EvaluateSettings(InHeader);
141 Объявляет — IFileManager& FileManager = IFileManager::Get();
142 Вызывает FileManager.MakeDirectory(*DataStorage, true)
144 Объявляет — FGuid ClientId;
145 Вызывает FGuid::Parse(SharedMessenger->GetAddress().ToString(), ClientId)
147 Вызывает check(InHeader.ClientId == ClientId)
149 Объявляет — FTakeFileContext Context;
150 Записывает в Context.TotalLength значение InHeader.TotalLength
151 Записывает в Context.RemainingLength значение InHeader.TotalLength
153 Объявляет — FTcpConnectionReader Reader(*InClient);
155 Объявляет — static constexpr int32 NumberOfTasks = 1;
157 Объявляет — TSharedPtr<FTaskProgress> TaskProgress = MakeShared<FTaskProgress>(NumberOfTasks, FTaskProgress::FProgressReporter::CreateLambda([this, SharedMessenger, CaptureSourceId = InHeader.CaptureSourceId, TakeUploadId = InHeader.TakeUploadId](float InTotalProgress) { PublishProgressEvent(SharedMessenger, CaptureSourceId, TakeUploadId, InTotalProgress); }));
162 Вызывает TaskProgress->SetReportThreshold(3.0)
164 Объявляет — FTaskProgress::FTask Task = TaskProgress->StartTask();
166 Цикл с условием — while (Context.RemainingLength != 0)
168   Объявляет — FUploadResult<FUploadFileDataHeader> FileHeaderResult = FUploadDataMessage::DeserializeFileHeader(Reader);
170   Если (FileHeaderResult.HasError())
172     Вызывает UE_LOGF(LogLiveLinkHubWorker, Error, "Failed to fetch file header: %ls", *FileHeaderResult.GetError().GetText().ToString())
174     Вызывает DeleteDownloadedData(DataStorage)
176     Объявляет — FUploadError Error = FileHeaderResult.StealError();
177     Вызывает PublishDoneEvent(SharedMessenger, InHeader.CaptureSourceId, InHeader.TakeUploadId, Error.GetText().ToString(), Error.GetCode())
180     Возвращает false
183   Объявляет — FUploadFileDataHeader FileHeader = FileHeaderResult.StealValue();
185   Объявляет — FUploadVoidResult Result = HandleFileDownload(DataStorage, FileHeader, Context, InClient, Task);
187   Если (Result.HasError())
189     Вызывает UE_LOGF(LogLiveLinkHubWorker, Error, "Failed to fetch file: %ls", *Result.GetError().GetText().ToString())
191     Вызывает DeleteDownloadedData(DataStorage)
193     Объявляет — FUploadError Error = Result.StealError();
194     Вызывает PublishDoneEvent(SharedMessenger, InHeader.CaptureSourceId, InHeader.TakeUploadId, Error.GetText().ToString(), Error.GetCode())
197     Возвращает false
200   Обновляет Context.RemainingLength операцией -= с FileHeader.Length
203 Вызывает SpawnIngestTask(SharedMessenger, DataStorage, InHeader.CaptureSourceId, InHeader.CaptureSourceName, InHeader.TakeUploadId, MoveTemp(TaskProgress))
211 Возвращает false
```

<a id="sym-859018"></a>

## UE::CaptureManager::Private::FLiveLinkHubImportWorker::HandleTakeDownload::__anon06e866a90202

Plugins/VirtualProduction/CaptureManager/CaptureManagerEditor/Source/LiveLinkHubWorkerManager/Private/LiveLinkHubWorker.cpp, строка 159 · function

```
UE::CaptureManager::Private::FLiveLinkHubImportWorker::HandleTakeDownload::__anon06e866a90202(float InTotalProgress)
```

Лямбда AST · строки 159–161

```
158 Захват лямбды — [this, SharedMessenger, CaptureSourceId = InHeader.CaptureSourceId, TakeUploadId = InHeader.TakeUploadId]
160 Вызывает PublishProgressEvent(SharedMessenger, CaptureSourceId, TakeUploadId, InTotalProgress)
```

<a id="sym-859019"></a>

## UE::CaptureManager::Private::FLiveLinkHubImportWorker::HandleFileDownload

Plugins/VirtualProduction/CaptureManager/CaptureManagerEditor/Source/LiveLinkHubWorkerManager/Private/LiveLinkHubWorker.cpp, строка 214 · function

```
FUploadVoidResult UE::CaptureManager::Private::FLiveLinkHubImportWorker::HandleFileDownload(const FString & InTakeStoragaPath,const FUploadFileDataHeader & InFileHeader,FTakeFileContext & InContext,TSharedPtr<UE::CaptureManager::FTcpClientHandler> InClient,UE::CaptureManager::FTaskProgress::FTask & InTask)
```

AST · строки 214–280

```
216 Объявляет — using namespace UE::CaptureManager;
218 Объявляет — FTcpConnectionReader Reader(*InClient);
220 Объявляет — FString FilePathToBeSaved = FPaths::Combine(InTakeStoragaPath, InFileHeader.FileName);
221 Объявляет — IFileManager& FileManager = IFileManager::Get();
223 Объявляет — TUniquePtr<FArchive> Writer(FileManager.CreateFileWriter(*FilePathToBeSaved, EFileWrite::FILEWRITE_None));
224 Если (!Writer)
226   Объявляет — FText Message = FText::Format(LOCTEXT("HandleFileDownload_FailedToCreateFile", "Failed to create the file: {0}"), FText::FromString(FilePathToBeSaved));
229   Возвращает MakeError(MoveTemp(Message))
232 Объявляет — FMD5 MD5Generator;
234 Объявляет — uint64 BytesLeft = InFileHeader.Length;
235 Объявляет — const uint64 ChunkSize = 64 * 1024;
236 Цикл с условием — while (BytesLeft != 0)
238   Объявляет — const uint64 DataToRead = FMath::Min(BytesLeft, ChunkSize);
239   Объявляет — FUploadResult<TArray<uint8>> DataResult = FUploadDataMessage::DeserializeData(DataToRead, Reader);
241   Если (DataResult.HasError())
243     Вызывает Writer->Close()
245     Возвращает MakeError(DataResult.StealError())
248   Объявляет — TArray<uint8> Data = DataResult.StealValue();
250   Вызывает MD5Generator.Update(Data.GetData(), Data.Num())
252   Вызывает Writer->Serialize(const_cast<uint8*>(Data.GetData()), Data.Num())
253   Обновляет BytesLeft операцией -= с Data.Num()
255   Обновляет InContext.Progress операцией += с static_cast<float>(Data.Num()) / InContext.TotalLength
257   Вызывает InTask.Update(InContext.Progress)
260 Вызывает Writer->Close()
262 Объявляет — FUploadResult<TStaticArray<uint8, FUploadDataMessage::HashSize>> HashResult = FUploadDataMessage::DeserializeHash(Reader);
263 Если (HashResult.HasError())
265   Возвращает MakeError(HashResult.StealError())
268 Объявляет — TStaticArray<uint8, FUploadDataMessage::HashSize> Hash;
269 Вызывает MD5Generator.Final(Hash.GetData())
271 Объявляет — TStaticArray<uint8, FUploadDataMessage::HashSize> ArrivedHash = HashResult.StealValue();
273 Если (FMemory::Memcmp(Hash.GetData(), ArrivedHash.GetData(), Hash.Num()) != 0)
275   Объявляет — static constexpr int64 HashMismatch = -10;
276   Возвращает MakeError(LOCTEXT("HandleFileDownload_HashMismatch", "Hash mismatch detected"), HashMismatch)
279 Возвращает MakeValue()
```

<a id="sym-859020"></a>

## UE::CaptureManager::Private::FLiveLinkHubImportWorker::DeleteDownloadedData

Plugins/VirtualProduction/CaptureManager/CaptureManagerEditor/Source/LiveLinkHubWorkerManager/Private/LiveLinkHubWorker.cpp, строка 282 · function

```
void UE::CaptureManager::Private::FLiveLinkHubImportWorker::DeleteDownloadedData(const FString & InTakeStoragePath)
```

AST · строки 282–286

```
284 Объявляет — IFileManager& FileManager = IFileManager::Get();
285 Вызывает FileManager.DeleteDirectory(*InTakeStoragePath, false, true)
```

<a id="sym-859021"></a>

## UE::CaptureManager::Private::FLiveLinkHubImportWorker::SpawnIngestTask

Plugins/VirtualProduction/CaptureManager/CaptureManagerEditor/Source/LiveLinkHubWorkerManager/Private/LiveLinkHubWorker.cpp, строка 288 · function

```
void UE::CaptureManager::Private::FLiveLinkHubImportWorker::SpawnIngestTask(TSharedPtr<FEditorMessenger> InMessenger,const FString & InDataStorage,const FGuid & InCaptureSourceId,const FString & InCaptureSourceName,const FGuid & InTakeUploadId,TSharedPtr<UE::CaptureManager::FTaskProgress> InTaskProgress)
```

AST · строки 288–356

```
295 Объявляет — using namespace UE::CaptureManager;
297 Вызывает AsyncTask(ENamedThreads::AnyThread, [ SharedMessenger = MoveTemp(InMessenger), DataStorage = InDataStorage, CaptureSourceId = InCaptureSourceId, CaptureSourceName = InCaptureSourceName, TakeUploadId = InTakeUploadId, TaskProgress = MoveTemp(InTaskProgress) ]() { TValueOrError<FIngestProcessResult, FText> ProcessResult = FIngestCaptureDataProcess::StartIngestProcess(DataStorage, CaptureSourceName, TakeUploadId); if (ProcessResult.HasValue()) { FIngestProcessResult IngestProcessResult = ProcessResult.GetValue(); ExecuteOnGameThread(TEXT("IngestAssetCreation"), [SharedMessenger, IngestProcessResult = MoveTemp(IngestProcessResult), CaptureSourceId, CaptureSourceName, TakeUploadId]() { FIngestAssetCreator::FPerTakeCallback Callback = FIngestAssetCreator::FPerTakeCallback( FIngestAssetCreator::FPerTakeCallback::Type::CreateLambda([SharedMessenger, TakeUploadId, CaptureSourceId](TPair<int32, FIngestAssetCreator::FAssetCreationResult> InResult) { if (InResult.Value.HasError()) { FAssetCreationError Error = InResult.Value.StealError(); PublishDoneEvent(SharedMessenger, CaptureSourceId, TakeUploadId, Error.GetMessage().ToString(), static_cast<int64>(Error.GetError())); } }), EDelegateExecutionThread::InternalThread); FIngestAssetCreator Creator; TArray<FCaptureDataAssetInfo> CaptureDataAssetInfos = Creator.CreateAssets_GameThread(IngestProcessResult.AssetsData, MoveTemp(Callback)); if (CaptureDataAssetInfos.IsEmpty()) { // Error handled in per take callback return; } const bool bAutoSave = GetDefault<UCaptureManagerEditorSettings>()->bAutoSaveAssets; UFootageCaptureData* CaptureData = CreateFootageCaptureDataAsset_GameThread( IngestProcessResult.TakeIngestPackagePath, MoveTemp(CaptureDataAssetInfos[0]), IngestProcessResult.CaptureDataTakeInfo, bAutoSave); if (CaptureData) { PublishDoneEvent(SharedMessenger, CaptureSourceId, TakeUploadId); } else { PublishDoneEvent(SharedMessenger, CaptureSourceId, TakeUploadId, TEXT("Failed to create CaptureData asset"), static_cast<int64>(EAssetCreationError::InternalError)); } }); } else { PublishDoneEvent(SharedMessenger, CaptureSourceId, TakeUploadId, TEXT("Failed to create CaptureData asset"), static_cast<int64>(EAssetCreationError::InternalError)); } })
```

<a id="sym-859022"></a>

## UE::CaptureManager::Private::FLiveLinkHubImportWorker::SpawnIngestTask::__anon06e866a90302

Plugins/VirtualProduction/CaptureManager/CaptureManagerEditor/Source/LiveLinkHubWorkerManager/Private/LiveLinkHubWorker.cpp, строка 305 · function

```
UE::CaptureManager::Private::FLiveLinkHubImportWorker::SpawnIngestTask::__anon06e866a90302()
```

Лямбда AST · строки 305–355

```
297 Захват лямбды — [ SharedMessenger = MoveTemp(InMessenger), DataStorage = InDataStorage, CaptureSourceId = InCaptureSourceId, CaptureSourceName = InCaptureSourceName, TakeUploadId = InTakeUploadId, TaskProgress = MoveTemp(InTaskProgress) ]
306 Объявляет — TValueOrError<FIngestProcessResult, FText> ProcessResult = FIngestCaptureDataProcess::StartIngestProcess(DataStorage, CaptureSourceName, TakeUploadId);
309 Если (ProcessResult.HasValue())
311   Объявляет — FIngestProcessResult IngestProcessResult = ProcessResult.GetValue();
313   Вызывает ExecuteOnGameThread(TEXT("IngestAssetCreation"), [SharedMessenger, IngestProcessResult = MoveTemp(IngestProcessResult), CaptureSourceId, CaptureSourceName, TakeUploadId]() { FIngestAssetCreator::FPerTakeCallback Callback = FIngestAssetCreator::FPerTakeCallback( FIngestAssetCreator::FPerTakeCallback::Type::CreateLambda([SharedMessenger, TakeUploadId, CaptureSourceId](TPair<int32, FIngestAssetCreator::FAssetCreationResult> InResult) { if (InResult.Value.HasError()) { FAssetCreationError Error = InResult.Value.StealError(); PublishDoneEvent(SharedMessenger, CaptureSourceId, TakeUploadId, Error.GetMessage().ToString(), static_cast<int64>(Error.GetError())); } }), EDelegateExecutionThread::InternalThread); FIngestAssetCreator Creator; TArray<FCaptureDataAssetInfo> CaptureDataAssetInfos = Creator.CreateAssets_GameThread(IngestProcessResult.AssetsData, MoveTemp(Callback)); if (CaptureDataAssetInfos.IsEmpty()) { // Error handled in per take callback return; } const bool bAutoSave = GetDefault<UCaptureManagerEditorSettings>()->bAutoSaveAssets; UFootageCaptureData* CaptureData = CreateFootageCaptureDataAsset_GameThread( IngestProcessResult.TakeIngestPackagePath, MoveTemp(CaptureDataAssetInfos[0]), IngestProcessResult.CaptureDataTakeInfo, bAutoSave); if (CaptureData) { PublishDoneEvent(SharedMessenger, CaptureSourceId, TakeUploadId); } else { PublishDoneEvent(SharedMessenger, CaptureSourceId, TakeUploadId, TEXT("Failed to create CaptureData asset"), static_cast<int64>(EAssetCreationError::InternalError)); } })
351 Иначе
353   Вызывает PublishDoneEvent(SharedMessenger, CaptureSourceId, TakeUploadId, TEXT("Failed to create CaptureData asset"), static_cast<int64>(EAssetCreationError::InternalError))
```

<a id="sym-859023"></a>

## UE::CaptureManager::Private::FLiveLinkHubImportWorker::SpawnIngestTask::__anon06e866a90302::__anon06e866a90402

Plugins/VirtualProduction/CaptureManager/CaptureManagerEditor/Source/LiveLinkHubWorkerManager/Private/LiveLinkHubWorker.cpp, строка 314 · function

```
UE::CaptureManager::Private::FLiveLinkHubImportWorker::SpawnIngestTask::__anon06e866a90302::__anon06e866a90402()
```

Лямбда AST · строки 314–349

```
313 Захват лямбды — [SharedMessenger, IngestProcessResult = MoveTemp(IngestProcessResult), CaptureSourceId, CaptureSourceName, TakeUploadId]
315 Объявляет — FIngestAssetCreator::FPerTakeCallback Callback = FIngestAssetCreator::FPerTakeCallback( FIngestAssetCreator::FPerTakeCallback::Type::CreateLambda([SharedMessenger, TakeUploadId, CaptureSourceId](TPair<int32, FIngestAssetCreator::FAssetCreationResult> InResult) { if (InResult.Value.HasError()) { FAssetCreationError Error = InResult.Value.StealError(); PublishDoneEvent(SharedMessenger, CaptureSourceId, TakeUploadId, Error.GetMessage().ToString(), static_cast<int64>(Error.GetError())); } }), EDelegateExecutionThread::InternalThread);
326 Объявляет — FIngestAssetCreator Creator;
327 Объявляет — TArray<FCaptureDataAssetInfo> CaptureDataAssetInfos = Creator.CreateAssets_GameThread(IngestProcessResult.AssetsData, MoveTemp(Callback));
328 Если (CaptureDataAssetInfos.IsEmpty())
331   Завершает вызов без значения
334 Объявляет — const bool bAutoSave = GetDefault<UCaptureManagerEditorSettings>()->bAutoSaveAssets;
335 Объявляет — UFootageCaptureData* CaptureData = CreateFootageCaptureDataAsset_GameThread( IngestProcessResult.TakeIngestPackagePath, MoveTemp(CaptureDataAssetInfos[0]), IngestProcessResult.CaptureDataTakeInfo, bAutoSave);
341 Если (CaptureData)
343   Вызывает PublishDoneEvent(SharedMessenger, CaptureSourceId, TakeUploadId)
345 Иначе
347   Вызывает PublishDoneEvent(SharedMessenger, CaptureSourceId, TakeUploadId, TEXT("Failed to create CaptureData asset"), static_cast<int64>(EAssetCreationError::InternalError))
```

<a id="sym-859024"></a>

## UE::CaptureManager::Private::FLiveLinkHubImportWorker::SpawnIngestTask::__anon06e866a90302::__anon06e866a90402::__anon06e866a90502

Plugins/VirtualProduction/CaptureManager/CaptureManagerEditor/Source/LiveLinkHubWorkerManager/Private/LiveLinkHubWorker.cpp, строка 317 · function

```
UE::CaptureManager::Private::FLiveLinkHubImportWorker::SpawnIngestTask::__anon06e866a90302::__anon06e866a90402::__anon06e866a90502(TPair<int32, FIngestAssetCreator::FAssetCreationResult> InResult)
```

Лямбда AST · строки 317–324

```
316 Захват лямбды — [SharedMessenger, TakeUploadId, CaptureSourceId]
318 Если (InResult.Value.HasError())
320   Объявляет — FAssetCreationError Error = InResult.Value.StealError();
322   Вызывает PublishDoneEvent(SharedMessenger, CaptureSourceId, TakeUploadId, Error.GetMessage().ToString(), static_cast<int64>(Error.GetError()))
```

<a id="sym-859025"></a>

## DECLARE_LOG_CATEGORY_EXTERN

Plugins/VirtualProduction/CaptureManager/CaptureManagerEditor/Source/LiveLinkHubWorkerManager/Private/LiveLinkHubWorkerLog.h, строка 7 · prototype

```
DECLARE_LOG_CATEGORY_EXTERN(LogLiveLinkHubWorker,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-328)

<a id="sym-859026"></a>

## DECLARE_LOG_CATEGORY_EXTERN

Plugins/VirtualProduction/CaptureManager/CaptureManagerEditor/Source/LiveLinkHubWorkerManager/Private/LiveLinkHubWorkerLog.h, строка 8 · prototype

```
DECLARE_LOG_CATEGORY_EXTERN(LogLiveLinkHubWorkerManager,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-328)

<a id="sym-859027"></a>

## DEFINE_LOG_CATEGORY

Plugins/VirtualProduction/CaptureManager/CaptureManagerEditor/Source/LiveLinkHubWorkerManager/Private/LiveLinkHubWorkerManager.cpp, строка 9 · prototype

```
DEFINE_LOG_CATEGORY(LogLiveLinkHubWorkerManager)
```

[Одноимённые определения макроса](macros.md#macro-422)

<a id="sym-859028"></a>

## FLiveLinkHubWorkerManager::FLiveLinkHubWorkerManager

Plugins/VirtualProduction/CaptureManager/CaptureManagerEditor/Source/LiveLinkHubWorkerManager/Private/LiveLinkHubWorkerManager.cpp, строка 11 · function

```
FLiveLinkHubWorkerManager::FLiveLinkHubWorkerManager()
```

AST · строки 11–19

```
13 Объявляет — using namespace UE::CaptureManager::Private;
15 Записывает в Messenger значение MakeShared<FLiveLinkHubImportWorker::FEditorMessenger>()
17 Вызывает Messenger->SetConnectionHandler(FConnectAcceptor::FConnectAccepted::CreateRaw(this, &FLiveLinkHubWorkerManager::ConnectAccepted), FConnectAcceptor::FConnectionLostHandler::CreateRaw(this, &FLiveLinkHubWorkerManager::ConnectionLost))
```

<a id="sym-859029"></a>

## FLiveLinkHubWorkerManager::~FLiveLinkHubWorkerManager

Plugins/VirtualProduction/CaptureManager/CaptureManagerEditor/Source/LiveLinkHubWorkerManager/Private/LiveLinkHubWorkerManager.cpp, строка 21 · function

```
FLiveLinkHubWorkerManager::~FLiveLinkHubWorkerManager()
```

AST · строки 21–25

```
23 Объявляет — FScopeLock Lock(&Mutex);
24 Вызывает Workers.Empty()
```

<a id="sym-859030"></a>

## FLiveLinkHubWorkerManager::Disconnect

Plugins/VirtualProduction/CaptureManager/CaptureManagerEditor/Source/LiveLinkHubWorkerManager/Private/LiveLinkHubWorkerManager.cpp, строка 27 · function

```
void FLiveLinkHubWorkerManager::Disconnect()
```

Передаёт управление Messenger->Disconnect без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 27–30

```
29 Вызывает Messenger->Disconnect()
```

<a id="sym-859031"></a>

## FLiveLinkHubWorkerManager::IsConnected

Plugins/VirtualProduction/CaptureManager/CaptureManagerEditor/Source/LiveLinkHubWorkerManager/Private/LiveLinkHubWorkerManager.cpp, строка 32 · function

```
bool FLiveLinkHubWorkerManager::IsConnected() const
```

Возвращает результат Messenger->IsConnected без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 32–35

```
34 Возвращает Messenger->IsConnected()
```

<a id="sym-859032"></a>

## FLiveLinkHubWorkerManager::SendDiscoveryResponse

Plugins/VirtualProduction/CaptureManager/CaptureManagerEditor/Source/LiveLinkHubWorkerManager/Private/LiveLinkHubWorkerManager.cpp, строка 39 · function

```
void FLiveLinkHubWorkerManager::SendDiscoveryResponse(FDiscoveryResponse * Response,FMessageAddress Receiver)
```

Передаёт управление Messenger->SendDiscoveryResponse с аргументами Response, Receiver. Сам вызов записан как отдельная инструкция.

AST · строки 39–42

```
41 Вызывает Messenger->SendDiscoveryResponse(Response, Receiver)
```

<a id="sym-859033"></a>

## FLiveLinkHubWorkerManager::AddWorker

Plugins/VirtualProduction/CaptureManager/CaptureManagerEditor/Source/LiveLinkHubWorkerManager/Private/LiveLinkHubWorkerManager.cpp, строка 44 · function

```
TWeakPtr<UE::CaptureManager::Private::FLiveLinkHubImportWorker> FLiveLinkHubWorkerManager::AddWorker(FMessageAddress InServer)
```

AST · строки 44–53

```
46 Объявляет — using namespace UE::CaptureManager::Private;
48 Объявляет — FScopeLock Lock(&Mutex);
50 Объявляет — TSharedPtr<FLiveLinkHubImportWorker>& AddedWorker = Workers.Add(InServer.ToString(), FLiveLinkHubImportWorker::Create(Messenger));
52 Возвращает AddedWorker
```

<a id="sym-859034"></a>

## FLiveLinkHubWorkerManager::RemoveWorker

Plugins/VirtualProduction/CaptureManager/CaptureManagerEditor/Source/LiveLinkHubWorkerManager/Private/LiveLinkHubWorkerManager.cpp, строка 55 · function

```
void FLiveLinkHubWorkerManager::RemoveWorker(FMessageAddress InServer)
```

AST · строки 55–60

```
57 Объявляет — FScopeLock Lock(&Mutex);
59 Вызывает Workers.Remove(InServer.ToString())
```

<a id="sym-859035"></a>

## FLiveLinkHubWorkerManager::ConnectAccepted

Plugins/VirtualProduction/CaptureManager/CaptureManagerEditor/Source/LiveLinkHubWorkerManager/Private/LiveLinkHubWorkerManager.cpp, строка 62 · function

```
FConnectResponse * FLiveLinkHubWorkerManager::ConnectAccepted(const FConnectRequest & InRequest,const FMessageAddress & InAddress)
```

AST · строки 62–86

```
64 Объявляет — FLiveLinkHubExportServerModule& LiveLinkHubExportServerModule = FModuleManager::LoadModuleChecked<FLiveLinkHubExportServerModule>("LiveLinkHubExportServer");
67 Объявляет — FConnectResponse* Response = FMessageEndpoint::MakeMessage<FConnectResponse>();
69 Если (LiveLinkHubExportServerModule.IsExportServerRunning())
71   Вызывает UE_LOGF(LogLiveLinkHubWorkerManager, Display, "Connection accepted from: %ls", *InAddress.ToString())
73   Вызывает Messenger->SetAddress(InAddress)
75   Вызывает AddWorker(InAddress)
77   Записывает в Response->Status значение EStatus::Ok
79 Иначе
81   Записывает в Response->Status значение EStatus::InternalError
82   Записывает в Response->Message значение TEXT("Export server is offline.")
85 Возвращает Response
```

<a id="sym-859036"></a>

## FLiveLinkHubWorkerManager::ConnectionLost

Plugins/VirtualProduction/CaptureManager/CaptureManagerEditor/Source/LiveLinkHubWorkerManager/Private/LiveLinkHubWorkerManager.cpp, строка 88 · function

```
void FLiveLinkHubWorkerManager::ConnectionLost(const FMessageAddress & InAddress)
```

AST · строки 88–93

```
90 Вызывает UE_LOGF(LogLiveLinkHubWorkerManager, Display, "Connection lost: %ls", *InAddress.ToString())
92 Вызывает RemoveWorker(InAddress)
```

<a id="sym-859037"></a>

## FLiveLinkHubWorkerManagerModule::StartupModule

Plugins/VirtualProduction/CaptureManager/CaptureManagerEditor/Source/LiveLinkHubWorkerManager/Private/LiveLinkHubWorkerManagerModule.cpp, строка 9 · function

```
void FLiveLinkHubWorkerManagerModule::StartupModule()
```

AST · строки 9–18

```
11 Записывает в Manager значение MakeShared<FLiveLinkHubWorkerManager>()
13 Вызывает FCoreDelegates::GetOnPostEngineInit().AddRaw(this, &FLiveLinkHubWorkerManagerModule::PostEngineInit)
15 Объявляет — static constexpr float DisconnectAfterDelaySeconds = 1.0f;
16 Вызывает FTSTicker::GetCoreTicker() .AddTicker(FTickerDelegate::CreateRaw(this, &FLiveLinkHubWorkerManagerModule::CheckExportServerAvailability), DisconnectAfterDelaySeconds)
```

<a id="sym-859038"></a>

## FLiveLinkHubWorkerManagerModule::ShutdownModule

Plugins/VirtualProduction/CaptureManager/CaptureManagerEditor/Source/LiveLinkHubWorkerManager/Private/LiveLinkHubWorkerManagerModule.cpp, строка 20 · function

```
void FLiveLinkHubWorkerManagerModule::ShutdownModule()
```

AST · строки 20–24

```
22 Вызывает Manager->Disconnect()
23 Записывает в Manager значение nullptr
```

<a id="sym-859039"></a>

## FLiveLinkHubWorkerManagerModule::GetManager

Plugins/VirtualProduction/CaptureManager/CaptureManagerEditor/Source/LiveLinkHubWorkerManager/Private/LiveLinkHubWorkerManagerModule.cpp, строка 26 · function

```
TSharedRef<FLiveLinkHubWorkerManager> FLiveLinkHubWorkerManagerModule::GetManager()
```

Возвращает результат Manager.ToSharedRef без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 26–29

```
28 Возвращает Manager.ToSharedRef()
```

<a id="sym-859040"></a>

## FLiveLinkHubWorkerManagerModule::PostEngineInit

Plugins/VirtualProduction/CaptureManager/CaptureManagerEditor/Source/LiveLinkHubWorkerManager/Private/LiveLinkHubWorkerManagerModule.cpp, строка 31 · function

```
void FLiveLinkHubWorkerManagerModule::PostEngineInit()
```

AST · строки 31–33

```
32 Пустое тело функции.
```

<a id="sym-859041"></a>

## FLiveLinkHubWorkerManagerModule::CheckExportServerAvailability

Plugins/VirtualProduction/CaptureManager/CaptureManagerEditor/Source/LiveLinkHubWorkerManager/Private/LiveLinkHubWorkerManagerModule.cpp, строка 35 · function

```
bool FLiveLinkHubWorkerManagerModule::CheckExportServerAvailability(float InDelay)
```

AST · строки 35–49

```
37 Объявляет — FLiveLinkHubExportServerModule& LiveLinkHubExportServerModule = FModuleManager::LoadModuleChecked<FLiveLinkHubExportServerModule>("LiveLinkHubExportServer");
40 Если (!LiveLinkHubExportServerModule.IsExportServerRunning())
42   Если (Manager && Manager->IsConnected())
44     Вызывает Manager->Disconnect()
48 Возвращает true
```

<a id="sym-859042"></a>

## IMPLEMENT_MODULE

Plugins/VirtualProduction/CaptureManager/CaptureManagerEditor/Source/LiveLinkHubWorkerManager/Private/LiveLinkHubWorkerManagerModule.cpp, строка 51 · prototype

```
IMPLEMENT_MODULE(FLiveLinkHubWorkerManagerModule,LiveLinkHubWorkerManager)
```

[Одноимённые определения макроса](macros.md#macro-656)

<a id="sym-859043"></a>

## UE::CaptureManager::Private::FLiveLinkHubImportWorker::Create

Plugins/VirtualProduction/CaptureManager/CaptureManagerEditor/Source/LiveLinkHubWorkerManager/Public/LiveLinkHubWorker.h, строка 32 · prototype

```
TSharedPtr<FLiveLinkHubImportWorker> UE::CaptureManager::Private::FLiveLinkHubImportWorker::Create(TWeakPtr<FEditorMessenger> InEditorMessenger)
```

[Разбор связанной реализации](symbols-0860.md#sym-859012)

<a id="sym-859044"></a>

## UE::CaptureManager::Private::FLiveLinkHubImportWorker::FLiveLinkHubImportWorker

Plugins/VirtualProduction/CaptureManager/CaptureManagerEditor/Source/LiveLinkHubWorkerManager/Public/LiveLinkHubWorker.h, строка 34 · prototype

```
UE::CaptureManager::Private::FLiveLinkHubImportWorker::FLiveLinkHubImportWorker(TWeakPtr<FEditorMessenger> InEditorMessenger,FPrivateToken)
```

[Разбор связанной реализации](symbols-0860.md#sym-859013)

<a id="sym-859045"></a>

## UE::CaptureManager::Private::FLiveLinkHubImportWorker::~FLiveLinkHubImportWorker

Plugins/VirtualProduction/CaptureManager/CaptureManagerEditor/Source/LiveLinkHubWorkerManager/Public/LiveLinkHubWorker.h, строка 35 · prototype

```
UE::CaptureManager::Private::FLiveLinkHubImportWorker::~FLiveLinkHubImportWorker()
```

[Разбор связанной реализации](symbols-0860.md#sym-859014)

<a id="sym-859046"></a>

## UE::CaptureManager::Private::FLiveLinkHubImportWorker::EvaluateSettings

Plugins/VirtualProduction/CaptureManager/CaptureManagerEditor/Source/LiveLinkHubWorkerManager/Public/LiveLinkHubWorker.h, строка 47 · prototype

```
FString UE::CaptureManager::Private::FLiveLinkHubImportWorker::EvaluateSettings(const FUploadDataHeader & InHeader)
```

[Разбор связанной реализации](symbols-0860.md#sym-859015)

<a id="sym-859047"></a>

## UE::CaptureManager::Private::FLiveLinkHubImportWorker::HandleTakeDownload

Plugins/VirtualProduction/CaptureManager/CaptureManagerEditor/Source/LiveLinkHubWorkerManager/Public/LiveLinkHubWorker.h, строка 48 · prototype

```
bool UE::CaptureManager::Private::FLiveLinkHubImportWorker::HandleTakeDownload(FUploadDataHeader InHeader,TSharedPtr<UE::CaptureManager::FTcpClientHandler> InClient)
```

[Разбор связанной реализации](symbols-0860.md#sym-859017)

<a id="sym-859048"></a>

## UE::CaptureManager::Private::FLiveLinkHubImportWorker::HandleFileDownload

Plugins/VirtualProduction/CaptureManager/CaptureManagerEditor/Source/LiveLinkHubWorkerManager/Public/LiveLinkHubWorker.h, строка 49 · prototype

```
FUploadVoidResult UE::CaptureManager::Private::FLiveLinkHubImportWorker::HandleFileDownload(const FString & InTakeStoragePath,const FUploadFileDataHeader & InFileHeader,FTakeFileContext & InContext,TSharedPtr<UE::CaptureManager::FTcpClientHandler> InClient,UE::CaptureManager::FTaskProgress::FTask & InTask)
```

[Разбор связанной реализации](symbols-0860.md#sym-859019)

<a id="sym-859049"></a>

## UE::CaptureManager::Private::FLiveLinkHubImportWorker::DeleteDownloadedData

Plugins/VirtualProduction/CaptureManager/CaptureManagerEditor/Source/LiveLinkHubWorkerManager/Public/LiveLinkHubWorker.h, строка 54 · prototype

```
void UE::CaptureManager::Private::FLiveLinkHubImportWorker::DeleteDownloadedData(const FString & InTakeStoragePath)
```

[Разбор связанной реализации](symbols-0860.md#sym-859020)

<a id="sym-859050"></a>

## UE::CaptureManager::Private::FLiveLinkHubImportWorker::SpawnIngestTask

Plugins/VirtualProduction/CaptureManager/CaptureManagerEditor/Source/LiveLinkHubWorkerManager/Public/LiveLinkHubWorker.h, строка 56 · prototype

```
void UE::CaptureManager::Private::FLiveLinkHubImportWorker::SpawnIngestTask(TSharedPtr<FEditorMessenger> InMessenger,const FString & InDataStorage,const FGuid & InCaptureSourceId,const FString & InCaptureSourceName,const FGuid & InTakeUploadId,TSharedPtr<UE::CaptureManager::FTaskProgress> InTaskProgress)
```

[Разбор связанной реализации](symbols-0860.md#sym-859021)

<a id="sym-859051"></a>

## FLiveLinkHubWorkerManager::FLiveLinkHubWorkerManager

Plugins/VirtualProduction/CaptureManager/CaptureManagerEditor/Source/LiveLinkHubWorkerManager/Public/LiveLinkHubWorkerManager.h, строка 14 · prototype

```
UE_API FLiveLinkHubWorkerManager::FLiveLinkHubWorkerManager()
```

[Разбор связанной реализации](symbols-0860.md#sym-859028)

<a id="sym-859052"></a>

## FLiveLinkHubWorkerManager::~FLiveLinkHubWorkerManager

Plugins/VirtualProduction/CaptureManager/CaptureManagerEditor/Source/LiveLinkHubWorkerManager/Public/LiveLinkHubWorkerManager.h, строка 15 · prototype

```
UE_API FLiveLinkHubWorkerManager::~FLiveLinkHubWorkerManager()
```

[Разбор связанной реализации](symbols-0860.md#sym-859029)

<a id="sym-859053"></a>

## FLiveLinkHubWorkerManager::Disconnect

Plugins/VirtualProduction/CaptureManager/CaptureManagerEditor/Source/LiveLinkHubWorkerManager/Public/LiveLinkHubWorkerManager.h, строка 17 · prototype

```
UE_API void FLiveLinkHubWorkerManager::Disconnect()
```

[Разбор связанной реализации](symbols-0860.md#sym-859030)

<a id="sym-859054"></a>

## FLiveLinkHubWorkerManager::IsConnected

Plugins/VirtualProduction/CaptureManager/CaptureManagerEditor/Source/LiveLinkHubWorkerManager/Public/LiveLinkHubWorkerManager.h, строка 18 · prototype

```
UE_API bool FLiveLinkHubWorkerManager::IsConnected() const
```

[Разбор связанной реализации](symbols-0860.md#sym-859031)

<a id="sym-859055"></a>

## FLiveLinkHubWorkerManager::SendDiscoveryResponse

Plugins/VirtualProduction/CaptureManager/CaptureManagerEditor/Source/LiveLinkHubWorkerManager/Public/LiveLinkHubWorkerManager.h, строка 19 · prototype

```
UE_API void FLiveLinkHubWorkerManager::SendDiscoveryResponse(FDiscoveryResponse * Response,FMessageAddress Receiver)
```

[Разбор связанной реализации](symbols-0860.md#sym-859032)

<a id="sym-859056"></a>

## FLiveLinkHubWorkerManager::AddWorker

Plugins/VirtualProduction/CaptureManager/CaptureManagerEditor/Source/LiveLinkHubWorkerManager/Public/LiveLinkHubWorkerManager.h, строка 23 · prototype

```
UE_API TWeakPtr<UE::CaptureManager::Private::FLiveLinkHubImportWorker> FLiveLinkHubWorkerManager::AddWorker(FMessageAddress InServer)
```

[Разбор связанной реализации](symbols-0860.md#sym-859033)

<a id="sym-859057"></a>

## FLiveLinkHubWorkerManager::RemoveWorker

Plugins/VirtualProduction/CaptureManager/CaptureManagerEditor/Source/LiveLinkHubWorkerManager/Public/LiveLinkHubWorkerManager.h, строка 25 · prototype

```
UE_API void FLiveLinkHubWorkerManager::RemoveWorker(FMessageAddress InServer)
```

[Разбор связанной реализации](symbols-0860.md#sym-859034)

<a id="sym-859058"></a>

## FLiveLinkHubWorkerManager::ConnectAccepted

Plugins/VirtualProduction/CaptureManager/CaptureManagerEditor/Source/LiveLinkHubWorkerManager/Public/LiveLinkHubWorkerManager.h, строка 27 · prototype

```
UE_API FConnectResponse * FLiveLinkHubWorkerManager::ConnectAccepted(const FConnectRequest & InRequest,const FMessageAddress & InAddress)
```

[Разбор связанной реализации](symbols-0860.md#sym-859035)

<a id="sym-859059"></a>

## FLiveLinkHubWorkerManager::ConnectionLost

Plugins/VirtualProduction/CaptureManager/CaptureManagerEditor/Source/LiveLinkHubWorkerManager/Public/LiveLinkHubWorkerManager.h, строка 28 · prototype

```
UE_API void FLiveLinkHubWorkerManager::ConnectionLost(const FMessageAddress & InAddress)
```

[Разбор связанной реализации](symbols-0860.md#sym-859036)

<a id="sym-859060"></a>

## FLiveLinkHubWorkerManagerModule::StartupModule

Plugins/VirtualProduction/CaptureManager/CaptureManagerEditor/Source/LiveLinkHubWorkerManager/Public/LiveLinkHubWorkerManagerModule.h, строка 15 · prototype

```
UE_API void FLiveLinkHubWorkerManagerModule::StartupModule()
```

[Разбор связанной реализации](symbols-0860.md#sym-859037)

<a id="sym-859061"></a>

## FLiveLinkHubWorkerManagerModule::ShutdownModule

Plugins/VirtualProduction/CaptureManager/CaptureManagerEditor/Source/LiveLinkHubWorkerManager/Public/LiveLinkHubWorkerManagerModule.h, строка 16 · prototype

```
UE_API void FLiveLinkHubWorkerManagerModule::ShutdownModule()
```

[Разбор связанной реализации](symbols-0860.md#sym-859038)

<a id="sym-859062"></a>

## FLiveLinkHubWorkerManagerModule::GetManager

Plugins/VirtualProduction/CaptureManager/CaptureManagerEditor/Source/LiveLinkHubWorkerManager/Public/LiveLinkHubWorkerManagerModule.h, строка 18 · prototype

```
UE_API TSharedRef<FLiveLinkHubWorkerManager> FLiveLinkHubWorkerManagerModule::GetManager()
```

[Разбор связанной реализации](symbols-0860.md#sym-859039)

<a id="sym-859063"></a>

## FLiveLinkHubWorkerManagerModule::PostEngineInit

Plugins/VirtualProduction/CaptureManager/CaptureManagerEditor/Source/LiveLinkHubWorkerManager/Public/LiveLinkHubWorkerManagerModule.h, строка 22 · prototype

```
UE_API void FLiveLinkHubWorkerManagerModule::PostEngineInit()
```

[Разбор связанной реализации](symbols-0860.md#sym-859040)

<a id="sym-859064"></a>

## FLiveLinkHubWorkerManagerModule::EnginePreExit

Plugins/VirtualProduction/CaptureManager/CaptureManagerEditor/Source/LiveLinkHubWorkerManager/Public/LiveLinkHubWorkerManagerModule.h, строка 23 · prototype

```
UE_API void FLiveLinkHubWorkerManagerModule::EnginePreExit()
```

Реализация для этой записи пока не установлена.

<a id="sym-859065"></a>

## FLiveLinkHubWorkerManagerModule::CheckExportServerAvailability

Plugins/VirtualProduction/CaptureManager/CaptureManagerEditor/Source/LiveLinkHubWorkerManager/Public/LiveLinkHubWorkerManagerModule.h, строка 25 · prototype

```
UE_API bool FLiveLinkHubWorkerManagerModule::CheckExportServerAvailability(float InDelay)
```

[Разбор связанной реализации](symbols-0860.md#sym-859041)

<a id="sym-859066"></a>

## DEFINE_LOG_CATEGORY_STATIC

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyTools/Private/CineAssembly.cpp, строка 35 · prototype

```
DEFINE_LOG_CATEGORY_STATIC(LogCineAssembly,Log,All) const
```

[Одноимённые определения макроса](macros.md#macro-424)

<a id="sym-859067"></a>

## UCineAssembly::OnAssemblyMetadataChanged

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyTools/Private/CineAssembly.cpp, строка 41 · function

```
FOnCineAssemblyMetadataChanged & UCineAssembly::OnAssemblyMetadataChanged()
```

Границы Ctags · строки 41–45

```
43 Объявляет — static FOnCineAssemblyMetadataChanged Instance;
44 Возвращает Instance
```

<a id="sym-859068"></a>

## UE::CineAssembly::GetLocalTimezone

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyTools/Private/CineAssembly.cpp, строка 49 · function

```
int32 UE::CineAssembly::GetLocalTimezone()
```

AST · строки 49–59

```
51 Объявляет — const FTimespan DifferentLocalToUTC = FDateTime::Now() - FDateTime::UtcNow();
52 Объявляет — const int32 DifferenceMinutes = FMath::RoundToInt(DifferentLocalToUTC.GetTotalMinutes());
54 Объявляет — const int32 Hours = DifferenceMinutes / 60;
55 Объявляет — const int32 Minutes = DifferenceMinutes % 60;
57 Объявляет — const int32 Timezone = (Hours * 100) + Minutes;
58 Возвращает Timezone
```

<a id="sym-859069"></a>

## UE::CineAssembly::ConvertShortTimezone

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyTools/Private/CineAssembly.cpp, строка 62 · function

```
int32 UE::CineAssembly::ConvertShortTimezone(int32 ShortTimezone)
```

AST · строки 62–73

```
66 Если (ShortTimezone >= -12 && ShortTimezone <= 14)
68   Возвращает ShortTimezone * 100
72 Возвращает ShortTimezone
```

<a id="sym-859070"></a>

## UE::CineAssembly::ConvertTime

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyTools/Private/CineAssembly.cpp, строка 76 · function

```
FDateTime UE::CineAssembly::ConvertTime(const FDateTime & InDate,int32 InTimezone,int32 OutTimezone)
```

AST · строки 76–99

```
78 Если (InTimezone == OutTimezone)
80   Возвращает InDate
85 Записывает в InTimezone значение ConvertShortTimezone(InTimezone)
86 Записывает в OutTimezone значение ConvertShortTimezone(OutTimezone)
89 Объявляет — const int32 InTimezoneMinutes = (FMath::Abs(InTimezone) % 100);
90 Объявляет — const int32 OutTimezoneMinutes = (FMath::Abs(OutTimezone) % 100);
93 Объявляет — const int32 MinutesDifference = OutTimezoneMinutes - InTimezoneMinutes;
96 Объявляет — const int32 HoursDifference = (OutTimezone / 100) - (InTimezone / 100);
98 Возвращает FDateTime(InDate + FTimespan(HoursDifference, MinutesDifference, 0))
```

<a id="sym-859071"></a>

## UCineAssembly::UCineAssembly

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyTools/Private/CineAssembly.cpp, строка 102 · function

```
UCineAssembly::UCineAssembly()
```

AST · строки 102–105

```
104 Записывает в MetadataJsonObject значение MakeShared<FJsonObject>()
```

<a id="sym-859072"></a>

## UCineAssembly::PostInitProperties

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyTools/Private/CineAssembly.cpp, строка 107 · function

```
void UCineAssembly::PostInitProperties()
```

AST · строки 107–115

```
109 Вызывает Super::PostInitProperties()
111 Если (!HasAnyFlags(RF_ClassDefaultObject | RF_ArchetypeObject | RF_NeedLoad | RF_WasLoaded) && !AssemblyGuid.IsValid())
113   Записывает в AssemblyGuid значение FGuid::NewGuid()
```

<a id="sym-859073"></a>

## UCineAssembly::PostDuplicate

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyTools/Private/CineAssembly.cpp, строка 117 · function

```
void UCineAssembly::PostDuplicate(bool bDuplicateForPIE)
```

AST · строки 117–125

```
119 Вызывает Super::PostDuplicate(bDuplicateForPIE)
121 Если (!bDuplicateForPIE)
123   Записывает в AssemblyGuid значение FGuid::NewGuid()
```

<a id="sym-859074"></a>

## UCineAssembly::PostLoad

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyTools/Private/CineAssembly.cpp, строка 127 · function

```
void UCineAssembly::PostLoad()
```

AST · строки 127–135

```
129 Вызывает Super::PostLoad()
131 Если (!AssemblyGuid.IsValid())
133   Записывает в AssemblyGuid значение FGuid::NewGuid()
```

<a id="sym-859075"></a>

## UCineAssembly::IsCompatibleAsSubSequence

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyTools/Private/CineAssembly.cpp, строка 137 · function

```
bool UCineAssembly::IsCompatibleAsSubSequence(const UMovieSceneSequence & ParentSequence) const
```

Возвращает результат применения оператора ! к bIsDataOnly.

AST · строки 137–140

```
139 Возвращает !bIsDataOnly
```

<a id="sym-859076"></a>

## UCineAssembly::IsTrackSupportedImpl

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyTools/Private/CineAssembly.cpp, строка 143 · function

```
ETrackSupport UCineAssembly::IsTrackSupportedImpl(TSubclassOf<class UMovieSceneTrack> InTrackClass) const
```

AST · строки 143–157

```
146 Если (GetTypedOuter<UCineAssemblySchema>())
150   Если ((InTrackClass == UMovieSceneEventTrack::StaticClass()) || (InTrackClass == UMovieSceneSubTrack::StaticClass()) || (InTrackClass == UMovieSceneCinematicShotTrack::StaticClass()))
152     Возвращает ETrackSupport::NotSupported
156 Возвращает Super::IsTrackSupportedImpl(InTrackClass)
```

<a id="sym-859077"></a>

## UCineAssembly::Initialize

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyTools/Private/CineAssembly.cpp, строка 160 · function

```
void UCineAssembly::Initialize()
```

AST · строки 160–173

```
162 Вызывает Super::Initialize()
164 Ветка препроцессора — #if WITH_EDITOR
165   Объявляет — const UMovieSceneToolsProjectSettings* MovieSceneToolsProjectSettings = GetDefault<UMovieSceneToolsProjectSettings>();
167   Объявляет — const FFrameRate TickResolution = MovieScene->GetTickResolution();
168   Объявляет — const FFrameNumber DefaultStartFrame = (MovieSceneToolsProjectSettings->DefaultStartTime * TickResolution).FloorToFrame();
169   Объявляет — const int32 DefaultDuration = (MovieSceneToolsProjectSettings->DefaultDuration * TickResolution).FloorToFrame().Value;
171   Вызывает MovieScene->SetPlaybackRange(DefaultStartFrame, DefaultDuration)
```

<a id="sym-859078"></a>

## UCineAssembly::InitializeFromSchema

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyTools/Private/CineAssembly.cpp, строка 175 · function

```
void UCineAssembly::InitializeFromSchema(UCineAssemblySchema * InSchema,bool bDuplicateMovieScene)
```

AST · строки 175–179

```
177 Объявляет — TSet<const UCineAssemblySchema*> SchemaAncestors;
178 Вызывает InitializeFromSchemaInternal(InSchema, SchemaAncestors, bDuplicateMovieScene)
```

<a id="sym-859079"></a>

## UCineAssembly::InitializeFromSchemaInternal

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyTools/Private/CineAssembly.cpp, строка 181 · function

```
void UCineAssembly::InitializeFromSchemaInternal(UCineAssemblySchema * InSchema,TSet<const UCineAssemblySchema * > & SchemaAncestors,bool bDuplicateMovieScene)
```

AST · строки 181–192

```
183 Вызывает ChangeSchema(InSchema)
185 Если (InSchema)
187   Вызывает SchemaAncestors.Add(InSchema)
188   Вызывает InitializeFromTemplate(InSchema->TemplateSequence, bDuplicateMovieScene)
189   Вызывает ConvertSubAssemblyTracksInternal(SchemaAncestors)
190   Вызывает SchemaAncestors.Remove(InSchema)
```

<a id="sym-859080"></a>

## UCineAssembly::InitializeFromTemplate

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyTools/Private/CineAssembly.cpp, строка 194 · function

```
void UCineAssembly::InitializeFromTemplate(ULevelSequence * Template,bool bDuplicateMovieScene)
```

AST · строки 194–254

```
196 Если (!MovieScene)
198   Вызывает Initialize()
201 Если (Template == nullptr)
203   Завершает вызов без значения
206 Если (UCineAssembly* TemplateAssembly = Cast<UCineAssembly>(Template))
208   Записывает в PathRelativeToRoot значение TemplateAssembly->PathRelativeToRoot
209   Записывает в DefaultFolderNames значение TemplateAssembly->DefaultFolderNames
210   Записывает в AssociatedAssets значение TemplateAssembly->AssociatedAssets
211   Записывает в MetadataLinks значение TemplateAssembly->MetadataLinks
214 Если (!bDuplicateMovieScene)
216   Завершает вызов без значения
219 Если (UMovieScene* TemplateMovieScene = Template->GetMovieScene())
223   Объявляет — UMovieScene* DuplicateMovieScene = DuplicateObject(TemplateMovieScene, this);
225   Если (DuplicateMovieScene == nullptr)
227     Завершает вызов без значения
231   Объявляет — const FFrameRate OriginalDisplayRate = MovieScene->GetDisplayRate();
233   Записывает в MovieScene значение DuplicateMovieScene
235   Вызывает MovieScene->SetDisplayRate(OriginalDisplayRate)
238   Если (const FMovieSceneBindingReferences* TemplateBindingReferences = Template->GetBindingReferences())
240     Объявляет — FMovieSceneBindingReferences& ThisBindingReferencesRef = BindingReferences;
242     Перебор — for (const FMovieSceneBindingReference& Reference : TemplateBindingReferences->GetAllReferences())
244       Объявляет — FUniversalObjectLocator NewLocator = Reference.Locator;
246       Объявляет — UMovieSceneCustomBinding* CustomBindingDuplicate = Reference.CustomBinding != nullptr ? Cast<UMovieSceneCustomBinding>(StaticDuplicateObject(Reference.CustomBinding, MovieScene)) : nullptr;
250       Вызывает ThisBindingReferencesRef.AddBinding(Reference.ID, MoveTemp(NewLocator), Reference.ResolveFlags, CustomBindingDuplicate)
```

<a id="sym-859081"></a>

## UCineAssembly::GetAssemblyGuid

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyTools/Private/CineAssembly.cpp, строка 256 · function

```
FGuid UCineAssembly::GetAssemblyGuid() const
```

AST · строки 256–259

```
258 Возвращает AssemblyGuid
```

<a id="sym-859082"></a>

## UCineAssembly::GetSchema

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyTools/Private/CineAssembly.cpp, строка 261 · function

```
const UCineAssemblySchema * UCineAssembly::GetSchema() const
```

Возвращает результат BaseSchema.Get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 261–264

```
263 Возвращает BaseSchema.Get()
```

<a id="sym-859083"></a>

## UCineAssembly::SetSchema

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyTools/Private/CineAssembly.cpp, строка 266 · function

```
void UCineAssembly::SetSchema(UCineAssemblySchema * InSchema)
```

AST · строки 266–273

```
268 Если (BaseSchema == nullptr)
270   Записывает в BaseSchema значение InSchema
271   Вызывает ChangeSchema(InSchema)
```

<a id="sym-859084"></a>

## UCineAssembly::ChangeSchema

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyTools/Private/CineAssembly.cpp, строка 275 · function

```
void UCineAssembly::ChangeSchema(UCineAssemblySchema * InSchema)
```

AST · строки 275–354

```
278 Если (BaseSchema)
280   Перебор — for (const FAssemblyMetadataDesc& MetadataDesc : BaseSchema->AssemblyMetadata)
282     Вызывает MetadataJsonObject->RemoveField(MetadataDesc.Key)
286 Записывает в BaseSchema значение InSchema
289 Если (BaseSchema)
291   Записывает в AssemblyName.Template значение BaseSchema->GetDefaultAssemblyName()
293 Иначе
295   Записывает в AssemblyName.Template значение TEXT("")
299 Если (BaseSchema)
301   Перебор — for (const FAssemblyMetadataDesc& MetadataDesc : BaseSchema->AssemblyMetadata)
303     Если (MetadataDesc.DefaultValue.IsType<FString>())
305       Если (MetadataDesc.bEvaluateTokens)
307         Объявляет — FTemplateString DefaultTemplateString;
308         Записывает в DefaultTemplateString.Template значение MetadataDesc.DefaultValue.Get<FString>()
309         Записывает в DefaultTemplateString.Resolved значение UCineAssemblyNamingTokens::GetResolvedText(DefaultTemplateString.Template, this)
310         Вызывает SetMetadataAsTokenString(MetadataDesc.Key, DefaultTemplateString)
312       Иначе
314         Объявляет — const FString& DefaultValue = MetadataDesc.DefaultValue.Get<FString>();
315         Вызывает SetMetadataAsString(MetadataDesc.Key, DefaultValue)
318     Иначе
318       Если (MetadataDesc.DefaultValue.IsType<bool>())
320         Объявляет — const bool& DefaultValue = MetadataDesc.DefaultValue.Get<bool>();
321         Вызывает SetMetadataAsBool(MetadataDesc.Key, DefaultValue)
323       Иначе
323         Если (MetadataDesc.DefaultValue.IsType<int32>())
325           Объявляет — const int32& DefaultValue = MetadataDesc.DefaultValue.Get<int32>();
326           Вызывает SetMetadataAsInteger(MetadataDesc.Key, DefaultValue)
328         Иначе
328           Если (MetadataDesc.DefaultValue.IsType<float>())
330             Объявляет — const float& DefaultValue = MetadataDesc.DefaultValue.Get<float>();
331             Вызывает SetMetadataAsFloat(MetadataDesc.Key, DefaultValue)
337 Вызывает PathRelativeToRoot.Template.Reset()
338 Записывает в PathRelativeToRoot.Resolved значение FText::GetEmpty()
339 Вызывает DefaultFolderNames.Reset()
341 Вызывает SubAssemblies.Empty()
343 Если (BaseSchema)
346   Записывает в bIsDataOnly значение BaseSchema->bIsDataOnly
349   Если (BaseSchema->bOverrideDefaultLevel)
351     Записывает в Level значение BaseSchema->DefaultLevel
```

<a id="sym-859085"></a>

## UCineAssembly::CreateSubAssemblies

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyTools/Private/CineAssembly.cpp, строка 357 · function

```
void UCineAssembly::CreateSubAssemblies()
```

AST · строки 357–360

```
358 Пустое тело функции.
```

<a id="sym-859086"></a>

## UCineAssembly::CreateSubFolders

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyTools/Private/CineAssembly.cpp, строка 361 · function

```
void UCineAssembly::CreateSubFolders()
```

AST · строки 361–364

```
362 Пустое тело функции.
```

<a id="sym-859087"></a>

## UCineAssembly::CreateSubAssemblyFromTemplate

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyTools/Private/CineAssembly.cpp, строка 367 · function

```
UCineAssembly * UCineAssembly::CreateSubAssemblyFromTemplate(UObject * TemplateObject,TSet<const UCineAssemblySchema * > & SchemaAncestors)
```

AST · строки 367–414

```
371 Объявляет — UCineAssembly* SubAssembly = nullptr;
373 Если (UCineAssemblySchema* SchemaTemplate = Cast<UCineAssemblySchema>(TemplateObject))
376   Если (SchemaAncestors.Contains(SchemaTemplate))
378     Вызывает UE_LOGF(LogCineAssembly, Error, "Skipped SubAssembly from Schema '%ls' because the Schema is already an ancestor in the current assembly creation call stack (this would cause infinite recursion)", *SchemaTemplate->GetPathName())
379     Возвращает nullptr
382   Записывает в SubAssembly значение NewObject<UCineAssembly>(GetTransientPackage())
383   Вызывает SubAssembly->InitializeFromSchemaInternal(SchemaTemplate, SchemaAncestors)
385 Иначе
385   Если (UCineAssembly* AssemblyTemplate = Cast<UCineAssembly>(TemplateObject))
387     Записывает в SubAssembly значение Cast<UCineAssembly>(StaticDuplicateObject(AssemblyTemplate, GetTransientPackage(), NAME_None, RF_Transient))
389     Если (!SubAssembly)
391       Вызывает UE_LOGF(LogCineAssembly, Error, "Failed to duplicate the UCineAssembly template '%ls'", *AssemblyTemplate->GetPathName())
392       Возвращает nullptr
395     Записывает в SubAssembly->SourceAssemblyPath значение FPaths::GetPath(AssemblyTemplate->GetPathName())
396     Вызывает SubAssembly->DuplicateManagedSubAssemblies()
398   Иначе
398     Если (ULevelSequence* SequenceTemplate = Cast<ULevelSequence>(TemplateObject))
400       Записывает в SubAssembly значение NewObject<UCineAssembly>(GetTransientPackage())
401       Вызывает SubAssembly->InitializeFromTemplate(SequenceTemplate)
403       Записывает в SubAssembly->SourceAssemblyPath значение FPaths::GetPath(SequenceTemplate->GetPathName())
405     Иначе
408       Записывает в SubAssembly значение NewObject<UCineAssembly>(GetTransientPackage())
409       Вызывает SubAssembly->Initialize()
412 Записывает в SubAssembly->ParentAssembly значение this
413 Возвращает SubAssembly
```

<a id="sym-859088"></a>

## UCineAssembly::RemoveAssociatedAsset

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyTools/Private/CineAssembly.cpp, строка 416 · function

```
void UCineAssembly::RemoveAssociatedAsset(const FGuid & InAssetID)
```

AST · строки 416–431

```
418 Вызывает Modify()
421 Вызывает AssociatedAssets.RemoveAll([&InAssetID](const FAssemblyAssociatedAssetDesc& AssetDesc) { return AssetDesc.AssetID == InAssetID; })
424 Цикл — for (auto It = MetadataLinks.CreateIterator(); It; ++It)
426   Если (It->Value == InAssetID)
428     Вызывает It.RemoveCurrent()
```

<a id="sym-859089"></a>

## UCineAssembly::RemoveAssociatedAsset::__anon9ed039d90102

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyTools/Private/CineAssembly.cpp, строка 421 · function

```
UCineAssembly::RemoveAssociatedAsset::__anon9ed039d90102(const FAssemblyAssociatedAssetDesc& AssetDesc)
```

Лямбда AST · строки 421–421

```
421 Захват лямбды — [&InAssetID]
421 Возвращает AssetDesc.AssetID == InAssetID
```

<a id="sym-859090"></a>

## UCineAssembly::FindSubAssembly

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyTools/Private/CineAssembly.cpp, строка 433 · function

```
UCineAssembly * UCineAssembly::FindSubAssembly(const FGuid & InAssemblyID) const
```

AST · строки 433–446

```
435 Перебор — for (UMovieSceneSubSection* SubSection : SubAssemblies)
437   Если (UCineAssembly* SubAssembly = Cast<UCineAssembly>(SubSection ? SubSection->GetSequence() : nullptr))
439     Если (SubAssembly->GetAssemblyGuid() == InAssemblyID)
441       Возвращает SubAssembly
445 Возвращает nullptr
```

<a id="sym-859091"></a>

## UCineAssembly::ValidateMetadataLinks

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyTools/Private/CineAssembly.cpp, строка 448 · function

```
void UCineAssembly::ValidateMetadataLinks()
```

AST · строки 448–506

```
450 Если (MetadataLinks.IsEmpty())
452   Завершает вызов без значения
455 Объявляет — const UCineAssemblySchema* Schema = BaseSchema.Get() ? BaseSchema.Get() : GetTypedOuter<UCineAssemblySchema>();
456 Если (!Schema)
458   Завершает вызов без значения
462 Объявляет — TSet<FGuid> ValidGUIDs;
463 Перебор — for (const FAssemblyAssociatedAssetDesc& AssetDesc : AssociatedAssets)
465   Вызывает ValidGUIDs.Add(AssetDesc.AssetID)
469 Если (UMovieScene* InMovieScene = GetMovieScene())
471   Перебор — for (UMovieSceneSection* Section : InMovieScene->GetAllSections())
473     Если (UMovieSceneSubAssemblySection* SubAssemblySection = Cast<UMovieSceneSubAssemblySection>(Section))
475       Вызывает ValidGUIDs.Add(SubAssemblySection->GetSectionID())
481 Перебор — for (UMovieSceneSubSection* SubSection : SubAssemblies)
483   Если (UCineAssembly* SubAssembly = Cast<UCineAssembly>(SubSection ? SubSection->GetSequence() : nullptr))
485     Вызывает ValidGUIDs.Add(SubAssembly->GetAssemblyGuid())
490 Объявляет — TSet<FString> ValidKeys;
491 Вызывает Schema->ForEachMetadataDesc([&ValidKeys](const FAssemblyMetadataDesc& MetadataDesc) { ValidKeys.Add(MetadataDesc.Key); return true; })
498 Цикл — for (auto It = MetadataLinks.CreateIterator(); It; ++It)
500   Если (!ValidKeys.Contains(It->Key) || !ValidGUIDs.Contains(It->Value))
502     Вызывает Modify()
503     Вызывает It.RemoveCurrent()
```

<a id="sym-859092"></a>

## UCineAssembly::ValidateMetadataLinks::__anon9ed039d90202

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyTools/Private/CineAssembly.cpp, строка 492 · function

```
UCineAssembly::ValidateMetadataLinks::__anon9ed039d90202(const FAssemblyMetadataDesc& MetadataDesc)
```

Лямбда AST · строки 492–495

```
491 Захват лямбды — [&ValidKeys]
493 Вызывает ValidKeys.Add(MetadataDesc.Key)
494 Возвращает true
```

<a id="sym-859093"></a>

## UCineAssembly::DuplicateManagedSubAssemblies

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyTools/Private/CineAssembly.cpp, строка 508 · function

```
void UCineAssembly::DuplicateManagedSubAssemblies()
```

AST · строки 508–552

```
510 Если (!MovieScene)
512   Завершает вызов без значения
515 Ветка препроцессора — #if WITH_EDITOR
516   Объявляет — const bool bIsReadOnly = MovieScene->IsReadOnly();
517   Вызывает MovieScene->SetReadOnly(false)
520 Перебор — for (TObjectPtr<UMovieSceneSubSection>& SubSection : SubAssemblies)
522   Если (!SubSection)
524     Переходит к следующей итерации — continue;
527   Объявляет — UCineAssembly* OriginalSubAssembly = Cast<UCineAssembly>(SubSection->GetSequence());
528   Если (!OriginalSubAssembly)
530     Переходит к следующей итерации — continue;
533   Объявляет — UCineAssembly* DuplicateSubAssembly = Cast<UCineAssembly>(StaticDuplicateObject(OriginalSubAssembly, GetTransientPackage(), NAME_None, RF_Transient));
534   Если (DuplicateSubAssembly)
536     Записывает в DuplicateSubAssembly->ParentAssembly значение this
537     Записывает в DuplicateSubAssembly->SourceAssemblyPath значение FPaths::GetPath(OriginalSubAssembly->GetPathName())
538     Записывает в DuplicateSubAssembly->SourceAssembly значение OriginalSubAssembly
540     Объявляет — const bool bIsSectionLocked = SubSection->IsLocked();
541     Вызывает SubSection->SetIsLocked(false)
542     Вызывает SubSection->SetSequence(DuplicateSubAssembly)
543     Вызывает SubSection->SetIsLocked(bIsSectionLocked)
545     Вызывает DuplicateSubAssembly->DuplicateManagedSubAssemblies()
549 Ветка препроцессора — #if WITH_EDITOR
550   Вызывает MovieScene->SetReadOnly(bIsReadOnly)
```

<a id="sym-859094"></a>

## UCineAssembly::ConvertSubAssemblyTracks

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyTools/Private/CineAssembly.cpp, строка 554 · function

```
void UCineAssembly::ConvertSubAssemblyTracks()
```

AST · строки 554–563

```
556 Объявляет — TSet<const UCineAssemblySchema*> SchemaAncestors;
557 Если (BaseSchema)
559   Вызывает SchemaAncestors.Add(BaseSchema)
561 Вызывает ConvertSubAssemblyTracksInternal(SchemaAncestors)
562 Вызывает RenameSubAssemblies()
```

<a id="sym-859095"></a>

## UCineAssembly::ConvertSubAssemblyTracksInternal

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyTools/Private/CineAssembly.cpp, строка 565 · function

```
void UCineAssembly::ConvertSubAssemblyTracksInternal(TSet<const UCineAssemblySchema * > & SchemaAncestors)
```

AST · строки 565–640

```
568 Цикл с условием — while (UMovieSceneSubAssemblyTrack* SubAssemblyTrack = MovieScene->FindTrack<UMovieSceneSubAssemblyTrack>())
571   Объявляет — UClass* TrackClass = SubAssemblyTrack->IsSubsequenceTrack() ? UMovieSceneSubTrack::StaticClass() : UMovieSceneCinematicShotTrack::StaticClass();
572   Объявляет — UMovieSceneNameableTrack* NewTrack = Cast<UMovieSceneNameableTrack>(MovieScene->AddTrack(TrackClass));
574   Ветка препроцессора — #if WITH_EDITOR
575     Вызывает NewTrack->SetDisplayName(SubAssemblyTrack->GetDisplayName())
578   Перебор — for (UMovieSceneSection* Section : SubAssemblyTrack->GetAllSections())
580     Если (UMovieSceneSubAssemblySection* SubAssemblySection = Cast<UMovieSceneSubAssemblySection>(Section))
583       Объявляет — UClass* SectionClass = SubAssemblyTrack->IsSubsequenceTrack() ? UMovieSceneSubSection::StaticClass() : UMovieSceneCinematicShotSection::StaticClass();
584       Объявляет — UMovieSceneSubSection* NewSubSection = NewObject<UMovieSceneSubSection>(NewTrack, SectionClass, NAME_None, SubAssemblySection->GetFlags(), SubAssemblySection);
586       Вызывает NewTrack->AddSection(*NewSubSection)
589       Если (NewSubSection->GetColorTint() == UMovieSceneSubAssemblySection::TemplateSectionColorTint)
591         Вызывает NewSubSection->SetColorTint(UMovieSceneSubAssemblySection::ReferenceSectionColorTint)
594       Если (SubAssemblySection->IsTemplateSection())
596         Объявляет — UCineAssembly* NewSubAssembly = CreateSubAssemblyFromTemplate(SubAssemblySection->GetAssemblyTemplate(), SchemaAncestors);
597         Если (!NewSubAssembly)
599           Переходит к следующей итерации — continue;
603         Записывает в NewSubAssembly->AssemblyName.Template значение SubAssemblySection->GetSequenceName().ToString()
604         Записывает в NewSubAssembly->PathRelativeToParent.Template значение SubAssemblySection->GetSequencePath()
607         Если (!SubAssemblySection->MetadataOverrides.IsEmpty())
609           Вызывает NewSubAssembly->ApplyMetadata(SubAssemblySection->MetadataOverrides)
613         Записывает в NewSubAssembly->Label значение SubAssemblySection->Label
616         Объявляет — const FString& NewPath = NewSubAssembly->PathRelativeToParent.Template;
617         Если (!NewPath.IsEmpty() && !Algo::ContainsBy(DefaultFolderNames, NewPath, &FTemplateString::Template))
619           Вызывает DefaultFolderNames.Add(NewSubAssembly->PathRelativeToParent)
622         Вызывает NewSubSection->SetSequence(NewSubAssembly)
623         Вызывает SubAssemblies.Add(NewSubSection)
626         Перебор — for (TPair<FString, FGuid>& MetadataLink : MetadataLinks)
628           Если (MetadataLink.Value == SubAssemblySection->GetSectionID())
630             Записывает в MetadataLink.Value значение NewSubAssembly->GetAssemblyGuid()
638   Вызывает MovieScene->RemoveTrack(*SubAssemblyTrack)
```

<a id="sym-859096"></a>

## UCineAssembly::RenameSubAssemblies

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyTools/Private/CineAssembly.cpp, строка 642 · function

```
void UCineAssembly::RenameSubAssemblies()
```

AST · строки 642–672

```
644 Перебор — for (UMovieSceneSubSection* SubSection : SubAssemblies)
646   Объявляет — UCineAssembly* SubAssembly = SubSection ? Cast<UCineAssembly>(SubSection->GetSequence()) : nullptr;
647   Если (!SubAssembly || SubAssembly->Label.IsNone())
649     Переходит к следующей итерации — continue;
652   Объявляет — FString DesiredName = SubAssembly->Label.ToString();
655   Объявляет — const bool bUseParentPrefix = !Label.IsNone();
656   Если (bUseParentPrefix)
658     Записывает в DesiredName значение this->GetName() + TEXT("_") + DesiredName
661   Объявляет — FName TargetName(*DesiredName);
662   Если (StaticFindObject(nullptr, GetTransientPackage(), *DesiredName))
664     Записывает в TargetName значение MakeUniqueObjectName(GetTransientPackage(), UCineAssembly::StaticClass(), TargetName)
667   Вызывает SubAssembly->Rename(*TargetName.ToString(), GetTransientPackage(), REN_DontCreateRedirectors | REN_DoNotDirty | REN_NonTransactional)
670   Вызывает SubAssembly->RenameSubAssemblies()
```

<a id="sym-859097"></a>

## UCineAssembly::ResolveMovieSceneTokens

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyTools/Private/CineAssembly.cpp, строка 675 · function

```
void UCineAssembly::ResolveMovieSceneTokens()
```

AST · строки 675–715

```
678 Объявляет — TArray<UMovieSceneFolder*> AllFolders;
679 Перебор — for (UMovieSceneFolder* RootFolder : MovieScene->GetRootFolders())
681   Вызывает AllFolders.Add(RootFolder)
682   Вызывает GetAllMovieSceneFoldersRecursive(RootFolder, AllFolders)
686 Перебор — for (UMovieSceneFolder* Folder : AllFolders)
688   Объявляет — const FText ResolvedFolderName = UCineAssemblyNamingTokens::GetResolvedText(Folder->GetFolderName().ToString(), this);
689   Вызывает Folder->SetFolderName(*ResolvedFolderName.ToString())
693 Перебор — for (UMovieSceneTrack* Track : MovieScene->GetTracks())
695   Если (UMovieSceneNameableTrack* NameableTrack = Cast<UMovieSceneNameableTrack>(Track))
697     Объявляет — const FText ResolvedTrackName = UCineAssemblyNamingTokens::GetResolvedText(NameableTrack->GetDisplayName().ToString(), this);
698     Вызывает NameableTrack->SetDisplayName(ResolvedTrackName)
702 Объявляет — const TArray<FMovieSceneBinding>& Bindings = Cast<const UMovieScene>(MovieScene)->GetBindings();
703 Перебор — for (const FMovieSceneBinding& Binding : Bindings)
705   Объявляет — TArray<UMovieSceneTrack*> Tracks = MovieScene->FindTracks(UMovieSceneNameableTrack::StaticClass(), Binding.GetObjectGuid(), NAME_None);
706   Перебор — for (UMovieSceneTrack* Track : Tracks)
708     Если (UMovieSceneNameableTrack* NameableTrack = Cast<UMovieSceneNameableTrack>(Track))
710       Объявляет — const FText ResolvedTrackName = UCineAssemblyNamingTokens::GetResolvedText(NameableTrack->GetDisplayName().ToString(), this);
711       Вызывает NameableTrack->SetDisplayName(ResolvedTrackName)
```

<a id="sym-859098"></a>

## UCineAssembly::GetAllMovieSceneFoldersRecursive

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyTools/Private/CineAssembly.cpp, строка 717 · function

```
void UCineAssembly::GetAllMovieSceneFoldersRecursive(UMovieSceneFolder * RootFolder,TArray<UMovieSceneFolder * > & OutFolders)
```

AST · строки 717–724

```
719 Перебор — for (UMovieSceneFolder* ChildFolder : RootFolder->GetChildFolders())
721   Вызывает OutFolders.Add(ChildFolder)
722   Вызывает GetAllMovieSceneFoldersRecursive(ChildFolder, OutFolders)
```

<a id="sym-859099"></a>

## UCineAssembly::GetAssetRegistryTags

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyTools/Private/CineAssembly.cpp, строка 727 · function

```
void UCineAssembly::GetAssetRegistryTags(FAssetRegistryTagsContext Context) const
```

AST · строки 727–749

```
729 Вызывает Super::GetAssetRegistryTags(Context)
731 Объявляет — const FString AssemblyType = BaseSchema ? BaseSchema->SchemaName : TEXT("");
732 Вызывает Context.AddTag(FAssetRegistryTag(AssetRegistryTag_AssemblyType, AssemblyType, FAssetRegistryTag::ETagType::TT_Alphabetical, FAssetRegistryTag::TD_None))
734 Объявляет — const FGuid SchemaID = BaseSchema ? BaseSchema->GetSchemaGuid() : FGuid();
735 Вызывает Context.AddTag(FAssetRegistryTag(AssetRegistryTag_SchemaGuid, SchemaID.ToString(), FAssetRegistryTag::TT_Hidden))
738 Перебор — for (const TPair<FJsonObject::FStringType, TSharedPtr<FJsonValue>>& Pair : MetadataJsonObject->Values)
740   Если (!Pair.Key.IsEmpty())
742     Объявляет — FString ValueString;
743     Если (MetadataJsonObject->TryGetStringField(TStringView<TCHAR>(Pair.Key), ValueString))
745       Вызывает Context.AddTag(FAssetRegistryTag(*Pair.Key, ValueString, FAssetRegistryTag::ETagType::TT_Alphabetical, FAssetRegistryTag::TD_None))
```

<a id="sym-859100"></a>

## UCineAssembly::GetAssetRegistryTagMetadata

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyTools/Private/CineAssembly.cpp, строка 753 · function

```
void UCineAssembly::GetAssetRegistryTagMetadata(TMap<FName,FAssetRegistryTagMetadata> & OutMetadata) const
```

AST · строки 753–761

```
755 Вызывает Super::GetAssetRegistryTagMetadata(OutMetadata)
757 Вызывает OutMetadata.Add(AssetRegistryTag_AssemblyType, FAssetRegistryTagMetadata() .SetDisplayName(LOCTEXT("AssemblyType_Label", "AssemblyType")) .SetTooltip(LOCTEXT("AssemblyType_Tooltip", "The assembly type of this instance")) )
```

<a id="sym-859101"></a>

## UCineAssembly::PostEditChangeProperty

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyTools/Private/CineAssembly.cpp, строка 763 · function

```
void UCineAssembly::PostEditChangeProperty(struct FPropertyChangedEvent & PropertyChangedEvent)
```

AST · строки 763–773

```
765 Вызывает Super::PostEditChangeProperty(PropertyChangedEvent)
767 Объявляет — const FName PropertyName = PropertyChangedEvent.GetPropertyName();
769 Если (PropertyName == GET_MEMBER_NAME_CHECKED(UCineAssembly, InstanceMetadata))
771   Вызывает UpdateInstanceMetadata()
```

<a id="sym-859102"></a>

## UCineAssembly::Serialize

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyTools/Private/CineAssembly.cpp, строка 777 · function

```
void UCineAssembly::Serialize(FArchive & Ar)
```

AST · строки 777–802

```
779 Вызывает Super::Serialize(Ar)
781 Объявляет — FString JsonString;
783 Если (Ar.IsSaving())
785   Объявляет — TSharedRef<TJsonWriter<>> JsonWriter = TJsonWriterFactory<>::Create(&JsonString);
786   Вызывает FJsonSerializer::Serialize(MetadataJsonObject.ToSharedRef(), JsonWriter)
789 Операция — Ar << JsonString
791 Если (Ar.IsLoading())
793   Объявляет — TSharedRef<TJsonReader<>> JsonReader = TJsonReaderFactory<>::Create(JsonString);
794   Вызывает FJsonSerializer::Deserialize(JsonReader, MetadataJsonObject)
797   Перебор — for (const TPair<FJsonObject::FStringType, TSharedPtr<FJsonValue>>& Pair : MetadataJsonObject->Values)
799     Вызывает AddMetadataNamingToken(FString(Pair.Key))
```

<a id="sym-859103"></a>

## UCineAssembly::GetLevel

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyTools/Private/CineAssembly.cpp, строка 804 · function

```
TSoftObjectPtr<UWorld> UCineAssembly::GetLevel()
```

AST · строки 804–811

```
806 Если (Level.IsValid())
808   Возвращает TSoftObjectPtr<UWorld>(Level)
810 Возвращает nullptr
```

<a id="sym-859104"></a>

## UCineAssembly::SetLevel

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyTools/Private/CineAssembly.cpp, строка 813 · function

```
void UCineAssembly::SetLevel(TSoftObjectPtr<UWorld> InLevel)
```

AST · строки 813–816

```
815 Записывает в Level значение InLevel.ToSoftObjectPath()
```

<a id="sym-859105"></a>

## UCineAssembly::GetNoteText

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyTools/Private/CineAssembly.cpp, строка 818 · function

```
FString UCineAssembly::GetNoteText()
```

AST · строки 818–821

```
820 Возвращает AssemblyNote
```

<a id="sym-859106"></a>

## UCineAssembly::SetNoteText

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyTools/Private/CineAssembly.cpp, строка 823 · function

```
void UCineAssembly::SetNoteText(FString InNote)
```

Выполняет присваивание AssemblyNote из InNote. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 823–826

```
825 Записывает в AssemblyNote значение InNote
```

<a id="sym-859107"></a>

## UCineAssembly::AppendToNoteText

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyTools/Private/CineAssembly.cpp, строка 828 · function

```
void UCineAssembly::AppendToNoteText(FString InNote)
```

AST · строки 828–832

```
830 Вызывает AssemblyNote.Append(TEXT("\n"))
831 Вызывает AssemblyNote.Append(InNote)
```

<a id="sym-859108"></a>

## UCineAssembly::GetProductionID

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyTools/Private/CineAssembly.cpp, строка 834 · function

```
FGuid UCineAssembly::GetProductionID()
```

AST · строки 834–837

```
836 Возвращает Production
```

<a id="sym-859109"></a>

## UCineAssembly::GetProductionName

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyTools/Private/CineAssembly.cpp, строка 839 · function

```
FString UCineAssembly::GetProductionName()
```

AST · строки 839–842

```
841 Возвращает ProductionName
```

<a id="sym-859110"></a>

## UCineAssembly::GetParentAssembly

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyTools/Private/CineAssembly.cpp, строка 844 · function

```
TSoftObjectPtr<UCineAssembly> UCineAssembly::GetParentAssembly()
```

AST · строки 844–851

```
846 Если (ParentAssembly.IsValid())
848   Возвращает TSoftObjectPtr<UCineAssembly>(ParentAssembly)
850 Возвращает nullptr
```

<a id="sym-859111"></a>

## UCineAssembly::SetParentAssembly

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyTools/Private/CineAssembly.cpp, строка 853 · function

```
void UCineAssembly::SetParentAssembly(TSoftObjectPtr<UCineAssembly> InParent)
```

AST · строки 853–856

```
855 Записывает в ParentAssembly значение InParent.ToSoftObjectPath()
```

<a id="sym-859112"></a>

## UCineAssembly::GetLabel

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyTools/Private/CineAssembly.cpp, строка 858 · function

```
FName UCineAssembly::GetLabel() const
```

AST · строки 858–861

```
860 Возвращает Label
```

<a id="sym-859113"></a>

## UCineAssembly::SetLabel

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyTools/Private/CineAssembly.cpp, строка 863 · function

```
void UCineAssembly::SetLabel(FName InLabel)
```

AST · строки 863–867

```
865 Вызывает Modify()
866 Записывает в Label значение InLabel
```

<a id="sym-859114"></a>

## UCineAssembly::GetSubAssemblies

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyTools/Private/CineAssembly.cpp, строка 869 · function

```
TArray<UCineAssembly * > UCineAssembly::GetSubAssemblies() const
```

AST · строки 869–883

```
871 Объявляет — TArray<UCineAssembly*> Result;
872 Вызывает Result.Reserve(SubAssemblies.Num())
874 Перебор — for (const TObjectPtr<UMovieSceneSubSection>& SubSection : SubAssemblies)
876   Если (UCineAssembly* SubAssembly = Cast<UCineAssembly>(SubSection ? SubSection->GetSequence() : nullptr))
878     Вызывает Result.Add(SubAssembly)
882 Возвращает Result
```

<a id="sym-859115"></a>

## UCineAssembly::GetAssociatedAssets

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyTools/Private/CineAssembly.cpp, строка 885 · function

```
TArray<TSoftObjectPtr<UObject>> UCineAssembly::GetAssociatedAssets() const
```

AST · строки 885–899

```
887 Объявляет — TArray<TSoftObjectPtr<UObject>> Result;
888 Вызывает Result.Reserve(AssociatedAssets.Num())
890 Перебор — for (const FAssemblyAssociatedAssetDesc& Desc : AssociatedAssets)
892   Если (!Desc.CreatedAsset.IsNull())
894     Вызывает Result.Add(Desc.CreatedAsset)
898 Возвращает Result
```

<a id="sym-859116"></a>

## UCineAssembly::FindSubAssembliesByLabel

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyTools/Private/CineAssembly.cpp, строка 901 · function

```
TArray<UCineAssembly * > UCineAssembly::FindSubAssembliesByLabel(FName InLabel) const
```

AST · строки 901–912

```
903 Объявляет — TArray<UCineAssembly*> Result;
904 Перебор — for (UCineAssembly* SubAssembly : GetSubAssemblies())
906   Если (SubAssembly && SubAssembly->GetLabel() == InLabel)
908     Вызывает Result.Add(SubAssembly)
911 Возвращает Result
```

<a id="sym-859117"></a>

## UCineAssembly::FindAssociatedAssetsByLabel

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyTools/Private/CineAssembly.cpp, строка 914 · function

```
TArray<TSoftObjectPtr<UObject>> UCineAssembly::FindAssociatedAssetsByLabel(FName InLabel) const
```

AST · строки 914–925

```
916 Объявляет — TArray<TSoftObjectPtr<UObject>> Result;
917 Перебор — for (const FAssemblyAssociatedAssetDesc& Desc : AssociatedAssets)
919   Если (Desc.Label == InLabel && !Desc.CreatedAsset.IsNull())
921     Вызывает Result.Add(Desc.CreatedAsset)
924 Возвращает Result
```

<a id="sym-859118"></a>

## UCineAssembly::GetAuthor

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyTools/Private/CineAssembly.cpp, строка 929 · function

```
FString UCineAssembly::GetAuthor() const
```

AST · строки 929–933

```
931 Объявляет — UMovieSceneMetaData* MetaData = FindMetaData<UMovieSceneMetaData>();
932 Возвращает MetaData != nullptr ? MetaData->GetAuthor() : FString()
```

<a id="sym-859119"></a>

## UCineAssembly::SetAuthor

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyTools/Private/CineAssembly.cpp, строка 935 · function

```
void UCineAssembly::SetAuthor(const FString & InAuthor)
```

AST · строки 935–940

```
937 Объявляет — UMovieSceneMetaData* MetaData = FindOrAddMetaData<UMovieSceneMetaData>();
938 Вызывает MetaData->Modify()
939 Вызывает MetaData->SetAuthor(InAuthor)
```

<a id="sym-859120"></a>

## UCineAssembly::GetCreatedString

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyTools/Private/CineAssembly.cpp, строка 942 · function

```
FString UCineAssembly::GetCreatedString() const
```

AST · строки 942–950

```
944 Если (TOptional<FDateTime> CreatedLocalTime = TryGetCreatedAsLocalTime(); CreatedLocalTime.IsSet())
946   Возвращает CreatedLocalTime->ToString()
949 Возвращает FString()
```

<a id="sym-859121"></a>

## UCineAssembly::GetDateCreatedString

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyTools/Private/CineAssembly.cpp, строка 952 · function

```
FString UCineAssembly::GetDateCreatedString() const
```

AST · строки 952–960

```
954 Если (TOptional<FDateTime> CreatedLocalTime = TryGetCreatedAsLocalTime(); CreatedLocalTime.IsSet())
956   Возвращает CreatedLocalTime->ToFormattedString(TEXT("%Y-%m-%d"))
959 Возвращает FString()
```

<a id="sym-859122"></a>

## UCineAssembly::GetTimeCreatedString

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyTools/Private/CineAssembly.cpp, строка 962 · function

```
FString UCineAssembly::GetTimeCreatedString() const
```

AST · строки 962–970

```
964 Если (TOptional<FDateTime> CreatedLocalTime = TryGetCreatedAsLocalTime(); CreatedLocalTime.IsSet())
966   Возвращает CreatedLocalTime->ToFormattedString(TEXT("%H:%M:%S"))
969 Возвращает FString()
```

<a id="sym-859123"></a>

## UCineAssembly::GetFullMetadataString

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyTools/Private/CineAssembly.cpp, строка 974 · function

```
FString UCineAssembly::GetFullMetadataString() const
```

AST · строки 974–982

```
976 Объявляет — FString JsonString;
978 Объявляет — TSharedRef<TJsonWriter<>> JsonWriter = TJsonWriterFactory<>::Create(&JsonString);
979 Вызывает FJsonSerializer::Serialize(MetadataJsonObject.ToSharedRef(), JsonWriter)
981 Возвращает JsonString
```

<a id="sym-859124"></a>

## UCineAssembly::GetMetadataKeys

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyTools/Private/CineAssembly.cpp, строка 984 · function

```
TArray<FString> UCineAssembly::GetMetadataKeys() const
```

AST · строки 984–996

```
986 Объявляет — TArray<FJsonObject::FStringType> Keys;
987 Вызывает MetadataJsonObject->Values.GetKeys(Keys)
989 Объявляет — TArray<FString> Result;
990 Вызывает Result.Reserve(Keys.Num())
991 Перебор — for (const FJsonObject::FStringType& Key : Keys)
993   Вызывает Result.Emplace(FString(Key))
995 Возвращает Result
```

<a id="sym-859125"></a>

## UCineAssembly::SetMetadataAsString

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyTools/Private/CineAssembly.cpp, строка 998 · function

```
void UCineAssembly::SetMetadataAsString(FString InKey,FString InValue)
```

AST · строки 998–1004

```
1000 Вызывает Modify()
1001 Вызывает MetadataJsonObject->SetStringField(InKey, InValue)
1002 Вызывает AddMetadataNamingToken(InKey)
1003 Вызывает OnAssemblyMetadataChanged().Broadcast(this, InKey)
```

<a id="sym-859126"></a>

## UCineAssembly::SetMetadataAsTokenString

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyTools/Private/CineAssembly.cpp, строка 1006 · function

```
void UCineAssembly::SetMetadataAsTokenString(FString InKey,FTemplateString InValue)
```

AST · строки 1006–1013

```
1008 Вызывает Modify()
1009 Объявляет — TSharedPtr<FJsonObject> TemplateStringObject = FJsonObjectConverter::UStructToJsonObject<FTemplateString>(InValue);
1010 Вызывает MetadataJsonObject->SetObjectField(InKey, TemplateStringObject)
1011 Вызывает AddMetadataNamingToken(InKey)
1012 Вызывает OnAssemblyMetadataChanged().Broadcast(this, InKey)
```

<a id="sym-859127"></a>

## UCineAssembly::SetMetadataAsBool

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyTools/Private/CineAssembly.cpp, строка 1015 · function

```
void UCineAssembly::SetMetadataAsBool(FString InKey,bool InValue)
```

AST · строки 1015–1021

```
1017 Вызывает Modify()
1018 Вызывает MetadataJsonObject->SetBoolField(InKey, InValue)
1019 Вызывает AddMetadataNamingToken(InKey)
1020 Вызывает OnAssemblyMetadataChanged().Broadcast(this, InKey)
```

<a id="sym-859128"></a>

## UCineAssembly::SetMetadataAsInteger

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyTools/Private/CineAssembly.cpp, строка 1023 · function

```
void UCineAssembly::SetMetadataAsInteger(FString InKey,int32 InValue)
```

AST · строки 1023–1029

```
1025 Вызывает Modify()
1026 Вызывает MetadataJsonObject->SetNumberField(InKey, InValue)
1027 Вызывает AddMetadataNamingToken(InKey)
1028 Вызывает OnAssemblyMetadataChanged().Broadcast(this, InKey)
```

<a id="sym-859129"></a>

## UCineAssembly::SetMetadataAsFloat

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyTools/Private/CineAssembly.cpp, строка 1031 · function

```
void UCineAssembly::SetMetadataAsFloat(FString InKey,float InValue)
```

AST · строки 1031–1037

```
1033 Вызывает Modify()
1034 Вызывает MetadataJsonObject->SetNumberField(InKey, InValue)
1035 Вызывает AddMetadataNamingToken(InKey)
1036 Вызывает OnAssemblyMetadataChanged().Broadcast(this, InKey)
```

<a id="sym-859130"></a>

## UCineAssembly::GetMetadataAsString

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyTools/Private/CineAssembly.cpp, строка 1039 · function

```
bool UCineAssembly::GetMetadataAsString(FString InKey,FString & OutValue) const
```

AST · строки 1039–1053

```
1041 Если (!MetadataJsonObject->TryGetStringField(InKey, OutValue))
1043   Объявляет — FTemplateString TemplateString;
1044   Если (!GetMetadataAsTokenString(InKey, TemplateString))
1046     Записывает в OutValue значение TEXT("")
1047     Возвращает false
1050   Записывает в OutValue значение TemplateString.Resolved.ToString()
1052 Возвращает true
```

<a id="sym-859131"></a>

## UCineAssembly::GetMetadataAsTokenString

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyTools/Private/CineAssembly.cpp, строка 1055 · function

```
bool UCineAssembly::GetMetadataAsTokenString(FString InKey,FTemplateString & OutValue) const
```

AST · строки 1055–1067

```
1057 Объявляет — const TSharedPtr<FJsonObject>* TemplateStringObject;
1058 Если (!MetadataJsonObject->TryGetObjectField(InKey, TemplateStringObject))
1060   Записывает в OutValue.Template значение TEXT("")
1061   Записывает в OutValue.Resolved значение FText::GetEmpty()
1062   Возвращает false
1065 Вызывает FJsonObjectConverter::JsonObjectToUStruct<FTemplateString>(TemplateStringObject->ToSharedRef(), &OutValue)
1066 Возвращает true
```

<a id="sym-859132"></a>

## UCineAssembly::GetMetadataAsBool

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyTools/Private/CineAssembly.cpp, строка 1069 · function

```
bool UCineAssembly::GetMetadataAsBool(FString InKey,bool & OutValue) const
```

AST · строки 1069–1077

```
1071 Если (!MetadataJsonObject->TryGetBoolField(InKey, OutValue))
1073   Записывает в OutValue значение false
1074   Возвращает false
1076 Возвращает true
```

<a id="sym-859133"></a>

## UCineAssembly::GetMetadataAsInteger

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyTools/Private/CineAssembly.cpp, строка 1079 · function

```
bool UCineAssembly::GetMetadataAsInteger(FString InKey,int32 & OutValue) const
```

AST · строки 1079–1087

```
1081 Если (!MetadataJsonObject->TryGetNumberField(InKey, OutValue))
1083   Записывает в OutValue значение 0
1084   Возвращает false
1086 Возвращает true
```

<a id="sym-859134"></a>

## UCineAssembly::GetMetadataAsFloat

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyTools/Private/CineAssembly.cpp, строка 1089 · function

```
bool UCineAssembly::GetMetadataAsFloat(FString InKey,float & OutValue) const
```

AST · строки 1089–1097

```
1091 Если (!MetadataJsonObject->TryGetNumberField(InKey, OutValue))
1093   Записывает в OutValue значение 0
1094   Возвращает false
1096 Возвращает true
```

<a id="sym-859135"></a>

## UCineAssembly::ApplyMetadata

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyTools/Private/CineAssembly.cpp, строка 1099 · function

```
void UCineAssembly::ApplyMetadata(const TMap<FString,FString> & InMetadata)
```

AST · строки 1099–1158

```
1101 Объявляет — const UCineAssemblySchema* Schema = GetSchema();
1103 Перебор — for (const TPair<FString, FString>& Pair : InMetadata)
1105   Если (Pair.Key.IsEmpty())
1107     Переходит к следующей итерации — continue;
1110   Объявляет — const FAssemblyMetadataDesc* MetadataDesc = Schema ? Algo::FindBy(Schema->AssemblyMetadata, Pair.Key, &FAssemblyMetadataDesc::Key) : nullptr;
1111   Если (MetadataDesc)
1113     Выбор ветви — switch (MetadataDesc->Type)
1115       Ветка ECineAssemblyMetadataType::String
1116         Если (MetadataDesc->bEvaluateTokens)
1118           Объявляет — FTemplateString TemplateString;
1119           Записывает в TemplateString.Template значение Pair.Value
1120           Записывает в TemplateString.Resolved значение UCineAssemblyNamingTokens::GetResolvedText(TemplateString.Template, this)
1122           Вызывает SetMetadataAsTokenString(Pair.Key, TemplateString)
1124         Иначе
1126           Вызывает SetMetadataAsString(Pair.Key, Pair.Value)
1128         Выходит из ближайшего цикла или switch — break;
1130       Ветка ECineAssemblyMetadataType::Bool
1131         Вызывает SetMetadataAsBool(Pair.Key, Pair.Value.ToBool())
1132         Выходит из ближайшего цикла или switch — break;
1134       Ветка ECineAssemblyMetadataType::Integer
1135         Вызывает SetMetadataAsInteger(Pair.Key, FCString::Atoi(*Pair.Value))
1136         Выходит из ближайшего цикла или switch — break;
1138       Ветка ECineAssemblyMetadataType::Float
1139         Вызывает SetMetadataAsFloat(Pair.Key, FCString::Atof(*Pair.Value))
1140         Выходит из ближайшего цикла или switch — break;
1142       Ветка ECineAssemblyMetadataType::AssetPath
1143       Ветка ECineAssemblyMetadataType::CineAssembly
1144         Вызывает SetMetadataAsString(Pair.Key, Pair.Value)
1145         Выходит из ближайшего цикла или switch — break;
1147       Ветка default
1148         Вызывает checkNoEntry()
1151   Иначе
1154     Вызывает InstanceMetadata.Add(*Pair.Key, Pair.Value)
1155     Вызывает SetMetadataAsString(Pair.Key, Pair.Value)
```

<a id="sym-859136"></a>

## UCineAssembly::UpdateInstanceMetadata

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyTools/Private/CineAssembly.cpp, строка 1160 · function

```
void UCineAssembly::UpdateInstanceMetadata()
```

AST · строки 1160–1188

```
1163 Объявляет — TArray<FName> InstanceMetadataKeysCopy = InstanceMetadataKeys;
1164 Перебор — for (const TPair<FName, FString>& Pair : InstanceMetadata)
1166   Если (!Pair.Key.IsNone())
1168     Если (InstanceMetadataKeys.Contains(Pair.Key))
1171       Вызывает InstanceMetadataKeysCopy.Remove(Pair.Key)
1173     Иначе
1176       Вызывает InstanceMetadataKeys.Add(Pair.Key)
1179     Вызывает SetMetadataAsString(Pair.Key.ToString(), Pair.Value)
1184 Перебор — for (const FName& Key : InstanceMetadataKeysCopy)
1186   Вызывает MetadataJsonObject->RemoveField(Key.ToString())
```

<a id="sym-859137"></a>

## UCineAssembly::TryGetCreatedAsLocalTime

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyTools/Private/CineAssembly.cpp, строка 1190 · function

```
TOptional<FDateTime> UCineAssembly::TryGetCreatedAsLocalTime() const
```

AST · строки 1190–1201

```
1192 Ветка препроцессора — #if WITH_EDITOR
1194   Если (UMovieSceneMetaData* MetaData = FindMetaData<UMovieSceneMetaData>(); MetaData != nullptr)
1196     Возвращает UE::CineAssembly::ConvertTime(MetaData->GetCreated(), 0 /* UTC */, UE::CineAssembly::GetLocalTimezone())
1200 Возвращает TOptional<FDateTime>()
```

<a id="sym-859138"></a>

## UCineAssembly::AddMetadataNamingToken

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyTools/Private/CineAssembly.cpp, строка 1203 · function

```
void UCineAssembly::AddMetadataNamingToken(const FString & InKey)
```

AST · строки 1203–1209

```
1205 Объявляет — UNamingTokensEngineSubsystem* NamingTokensSubsystem = GEngine->GetEngineSubsystem<UNamingTokensEngineSubsystem>();
1206 Объявляет — UCineAssemblyNamingTokens* CineAssemblyNamingTokens = Cast<UCineAssemblyNamingTokens>(NamingTokensSubsystem->GetNamingTokens(UCineAssemblyNamingTokens::TokenNamespace));
1208 Вызывает CineAssemblyNamingTokens->AddMetadataToken(InKey)
```

<a id="sym-859139"></a>

## UCineAssembly::GetAssetPathAndRootFolder

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyTools/Private/CineAssembly.cpp, строка 1211 · function

```
void UCineAssembly::GetAssetPathAndRootFolder(FString & OutAssetPath,FString & OutRootFolder)
```

AST · строки 1211–1218

```
1213 Объявляет — const FAssetData AssemblyAssetData = FAssetData(this);
1214 Записывает в OutAssetPath значение AssemblyAssetData.PackagePath.ToString()
1216 Объявляет — const FString ResolvedAssemblyPath = UCineAssemblyNamingTokens::GetResolvedText(PathRelativeToRoot.Template, this).ToString();
1217 Записывает в OutRootFolder значение OutAssetPath.Replace(*ResolvedAssemblyPath, TEXT(""))
```

<a id="sym-859140"></a>

## UCineAssemblyNamingTokens::GetResolvedText

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyTools/Private/CineAssemblyNamingTokens.cpp, строка 15 · function

```
FText UCineAssemblyNamingTokens::GetResolvedText(const FString & InStringToEvaluate,UCineAssembly * InAssembly)
```

AST · строки 15–27

```
17 Объявляет — UCineAssemblyNamingTokensContext* NamingTokenContext = NewObject<UCineAssemblyNamingTokensContext>();
18 Записывает в NamingTokenContext->Assembly значение InAssembly
20 Объявляет — FNamingTokenFilterArgs FilterArgs;
21 Вызывает FilterArgs.AdditionalNamespacesToInclude.Add(TokenNamespace)
23 Объявляет — UNamingTokensEngineSubsystem* NamingTokensSubsystem = GEngine->GetEngineSubsystem<UNamingTokensEngineSubsystem>();
24 Объявляет — FNamingTokenResultData Result = NamingTokensSubsystem->EvaluateTokenString(InStringToEvaluate, FilterArgs, { NamingTokenContext });
26 Возвращает Result.EvaluatedText
```

<a id="sym-859141"></a>

## UCineAssemblyNamingTokens::UCineAssemblyNamingTokens

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyTools/Private/CineAssemblyNamingTokens.cpp, строка 29 · function

```
UCineAssemblyNamingTokens::UCineAssemblyNamingTokens()
```

Выполняет присваивание Namespace из TokenNamespace. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 29–32

```
31 Записывает в Namespace значение TokenNamespace
```

<a id="sym-859142"></a>

## UCineAssemblyNamingTokens::OnCreateDefaultTokens

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyTools/Private/CineAssemblyNamingTokens.cpp, строка 34 · function

```
void UCineAssemblyNamingTokens::OnCreateDefaultTokens(TArray<FNamingTokenData> & Tokens)
```

AST · строки 34–194

```
36 Вызывает Super::OnCreateDefaultTokens(Tokens)
38 Объявляет — auto AssemblyNameTokenFunc = [](TWeakObjectPtr<UCineAssembly> InAssembly) -> FText { if (InAssembly.IsValid()) { return InAssembly->AssemblyName.Resolved; } return FText::GetEmpty(); };
47 Объявляет — auto SchemaTokenFunc = [](TWeakObjectPtr<UCineAssembly> InAssembly) -> FText { if (InAssembly.IsValid()) { if (const UCineAssemblySchema* Schema = InAssembly->GetSchema()) { return FText::FromString(Schema->SchemaName); } } return FText::GetEmpty(); };
59 Объявляет — auto LevelTokenFunc = [](TWeakObjectPtr<UCineAssembly> InAssembly) -> FText { if (InAssembly.IsValid() && InAssembly->Level.IsValid()) { return FText::FromString(InAssembly->Level.GetAssetName()); } return FText::GetEmpty(); };
68 Объявляет — auto ParentTokenFunc = [](TWeakObjectPtr<UCineAssembly> InAssembly) -> FText { if (InAssembly.IsValid() && InAssembly->ParentAssembly.IsValid()) { const FString PackageName = InAssembly->ParentAssembly.GetLongPackageName(); if (FPackageName::IsInEngineTransientPackages(PackageName)) { // If the parent assembly is transient, use the resolved AssemblyName value const UCineAssembly* ParentAssembly = Cast<UCineAssembly>(InAssembly->ParentAssembly.ResolveObject()); return ParentAssembly ? ParentAssembly->AssemblyName.Resolved : FText::GetEmpty(); } else { return FText::FromString(InAssembly->ParentAssembly.GetAssetName()); } } return FText::GetEmpty(); };
87 Объявляет — auto ProductionTokenFunc = [](TWeakObjectPtr<UCineAssembly> InAssembly) -> FText { if (InAssembly.IsValid() && InAssembly->Production.IsValid()) { return FText::FromString(InAssembly->ProductionName); } return FText::GetEmpty(); };
96 Объявляет — auto AuthorTokenFunc = [](TWeakObjectPtr<UCineAssembly> InAssembly) -> FText { #if WITH_EDITOR return InAssembly.IsValid() ? FText::FromString(InAssembly->GetAuthor()) : FText::GetEmpty(); #else // WITH_EDITOR return FText::GetEmpty(); #endif // WITH_EDITOR };
107 Объявляет — auto CreatedTokenFunc = [](TWeakObjectPtr<UCineAssembly> InAssembly) -> FText { #if WITH_EDITOR return InAssembly.IsValid() ? FText::FromString(InAssembly->GetCreatedString()) : FText::GetEmpty(); #else // WITH_EDITOR return FText::GetEmpty(); #endif // WITH_EDITOR };
118 Объявляет — auto DateCreatedTokenFunc = [](TWeakObjectPtr<UCineAssembly> InAssembly) -> FText { #if WITH_EDITOR return InAssembly.IsValid() ? FText::FromString(InAssembly->GetDateCreatedString()) : FText::GetEmpty(); #else // WITH_EDITOR return FText::GetEmpty(); #endif // WITH_EDITOR };
129 Объявляет — auto TimeCreatedTokenFunc = [](TWeakObjectPtr<UCineAssembly> InAssembly) -> FText { #if WITH_EDITORONLY_DATA return InAssembly.IsValid() ? FText::FromString(InAssembly->GetTimeCreatedString()) : FText::GetEmpty(); #else // WITH_EDITORONLY_DATA return FText::GetEmpty(); #endif // WITH_EDITORONLY_DATA };
140 Объявляет — FNamingTokenData AssemblyNameToken;
141 Записывает в AssemblyNameToken.TokenKey значение TEXT("assembly")
142 Записывает в AssemblyNameToken.DisplayName значение LOCTEXT("AssemblyNameToken", "Assembly Name")
143 Вызывает AssemblyNameToken.TokenProcessorNative.BindLambda([this, AssemblyNameTokenFunc]() { return ExecuteTokenFunc(AssemblyNameTokenFunc); })
145 Объявляет — FNamingTokenData SchemaToken;
146 Записывает в SchemaToken.TokenKey значение TEXT("schema")
147 Записывает в SchemaToken.DisplayName значение LOCTEXT("SchemaToken", "Base Schema")
148 Вызывает SchemaToken.TokenProcessorNative.BindLambda([this, SchemaTokenFunc]() { return ExecuteTokenFunc(SchemaTokenFunc); })
150 Объявляет — FNamingTokenData LevelToken;
151 Записывает в LevelToken.TokenKey значение TEXT("level")
152 Записывает в LevelToken.DisplayName значение LOCTEXT("TargetLevelTokenName", "Target Level")
153 Вызывает LevelToken.TokenProcessorNative.BindLambda([this, LevelTokenFunc]() { return ExecuteTokenFunc(LevelTokenFunc); })
155 Объявляет — FNamingTokenData ParentToken;
156 Записывает в ParentToken.TokenKey значение TEXT("parent")
157 Записывает в ParentToken.DisplayName значение LOCTEXT("ParentTokenName", "Parent Assembly")
158 Вызывает ParentToken.TokenProcessorNative.BindLambda([this, ParentTokenFunc]() { return ExecuteTokenFunc(ParentTokenFunc); })
160 Объявляет — FNamingTokenData ProductionToken;
161 Записывает в ProductionToken.TokenKey значение TEXT("production")
162 Записывает в ProductionToken.DisplayName значение LOCTEXT("ProductionTokenName", "Production")
163 Вызывает ProductionToken.TokenProcessorNative.BindLambda([this, ProductionTokenFunc]() { return ExecuteTokenFunc(ProductionTokenFunc); })
165 Объявляет — FNamingTokenData AuthorToken;
166 Записывает в AuthorToken.TokenKey значение TEXT("author")
167 Записывает в AuthorToken.DisplayName значение LOCTEXT("AuthorTokenName", "Author")
168 Вызывает AuthorToken.TokenProcessorNative.BindLambda([this, AuthorTokenFunc]() { return ExecuteTokenFunc(AuthorTokenFunc); })
170 Объявляет — FNamingTokenData CreatedToken;
171 Записывает в CreatedToken.TokenKey значение TEXT("created")
172 Записывает в CreatedToken.DisplayName значение LOCTEXT("CreatedTokenName", "Created")
173 Вызывает CreatedToken.TokenProcessorNative.BindLambda([this, CreatedTokenFunc]() { return ExecuteTokenFunc(CreatedTokenFunc); })
175 Объявляет — FNamingTokenData DateCreatedToken;
176 Записывает в DateCreatedToken.TokenKey значение TEXT("dateCreated")
177 Записывает в DateCreatedToken.DisplayName значение LOCTEXT("DateCreatedTokenName", "Date Created")
178 Вызывает DateCreatedToken.TokenProcessorNative.BindLambda([this, DateCreatedTokenFunc]() { return ExecuteTokenFunc(DateCreatedTokenFunc); })
180 Объявляет — FNamingTokenData TimeCreatedToken;
181 Записывает в TimeCreatedToken.TokenKey значение TEXT("timeCreated")
182 Записывает в TimeCreatedToken.DisplayName значение LOCTEXT("TimeCreatedTokenName", "Time Created")
183 Вызывает TimeCreatedToken.TokenProcessorNative.BindLambda([this, TimeCreatedTokenFunc]() { return ExecuteTokenFunc(TimeCreatedTokenFunc); })
185 Вызывает Tokens.Add(AssemblyNameToken)
186 Вызывает Tokens.Add(SchemaToken)
187 Вызывает Tokens.Add(LevelToken)
188 Вызывает Tokens.Add(ParentToken)
189 Вызывает Tokens.Add(ProductionToken)
190 Вызывает Tokens.Add(AuthorToken)
191 Вызывает Tokens.Add(CreatedToken)
192 Вызывает Tokens.Add(DateCreatedToken)
193 Вызывает Tokens.Add(TimeCreatedToken)
```

<a id="sym-859143"></a>

## UCineAssemblyNamingTokens::OnCreateDefaultTokens::__anond795ba670102

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyTools/Private/CineAssemblyNamingTokens.cpp, строка 39 · function

```
FText UCineAssemblyNamingTokens::OnCreateDefaultTokens::__anond795ba670102(TWeakObjectPtr<UCineAssembly> InAssembly)
```

Лямбда AST · строки 39–45

```
38 Захват лямбды — []
40 Если (InAssembly.IsValid())
42   Возвращает InAssembly->AssemblyName.Resolved
44 Возвращает FText::GetEmpty()
```

<a id="sym-859144"></a>

## UCineAssemblyNamingTokens::OnCreateDefaultTokens::__anond795ba670202

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyTools/Private/CineAssemblyNamingTokens.cpp, строка 48 · function

```
FText UCineAssemblyNamingTokens::OnCreateDefaultTokens::__anond795ba670202(TWeakObjectPtr<UCineAssembly> InAssembly)
```

Лямбда AST · строки 48–57

```
47 Захват лямбды — []
49 Если (InAssembly.IsValid())
51   Если (const UCineAssemblySchema* Schema = InAssembly->GetSchema())
53     Возвращает FText::FromString(Schema->SchemaName)
56 Возвращает FText::GetEmpty()
```

<a id="sym-859145"></a>

## UCineAssemblyNamingTokens::OnCreateDefaultTokens::__anond795ba670302

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyTools/Private/CineAssemblyNamingTokens.cpp, строка 60 · function

```
FText UCineAssemblyNamingTokens::OnCreateDefaultTokens::__anond795ba670302(TWeakObjectPtr<UCineAssembly> InAssembly)
```

Лямбда AST · строки 60–66

```
59 Захват лямбды — []
61 Если (InAssembly.IsValid() && InAssembly->Level.IsValid())
63   Возвращает FText::FromString(InAssembly->Level.GetAssetName())
65 Возвращает FText::GetEmpty()
```

<a id="sym-859146"></a>

## UCineAssemblyNamingTokens::OnCreateDefaultTokens::__anond795ba670402

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyTools/Private/CineAssemblyNamingTokens.cpp, строка 69 · function

```
FText UCineAssemblyNamingTokens::OnCreateDefaultTokens::__anond795ba670402(TWeakObjectPtr<UCineAssembly> InAssembly)
```

Лямбда AST · строки 69–85

```
68 Захват лямбды — []
70 Если (InAssembly.IsValid() && InAssembly->ParentAssembly.IsValid())
72   Объявляет — const FString PackageName = InAssembly->ParentAssembly.GetLongPackageName();
73   Если (FPackageName::IsInEngineTransientPackages(PackageName))
76     Объявляет — const UCineAssembly* ParentAssembly = Cast<UCineAssembly>(InAssembly->ParentAssembly.ResolveObject());
77     Возвращает ParentAssembly ? ParentAssembly->AssemblyName.Resolved : FText::GetEmpty()
79   Иначе
81     Возвращает FText::FromString(InAssembly->ParentAssembly.GetAssetName())
84 Возвращает FText::GetEmpty()
```

<a id="sym-859147"></a>

## UCineAssemblyNamingTokens::OnCreateDefaultTokens::__anond795ba670502

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyTools/Private/CineAssemblyNamingTokens.cpp, строка 88 · function

```
FText UCineAssemblyNamingTokens::OnCreateDefaultTokens::__anond795ba670502(TWeakObjectPtr<UCineAssembly> InAssembly)
```

Лямбда AST · строки 88–94

```
87 Захват лямбды — []
89 Если (InAssembly.IsValid() && InAssembly->Production.IsValid())
91   Возвращает FText::FromString(InAssembly->ProductionName)
93 Возвращает FText::GetEmpty()
```

<a id="sym-859148"></a>

## UCineAssemblyNamingTokens::OnCreateDefaultTokens::__anond795ba670602

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyTools/Private/CineAssemblyNamingTokens.cpp, строка 97 · function

```
FText UCineAssemblyNamingTokens::OnCreateDefaultTokens::__anond795ba670602(TWeakObjectPtr<UCineAssembly> InAssembly)
```

Лямбда AST · строки 97–105

```
96 Захват лямбды — []
98 Ветка препроцессора — #if WITH_EDITOR
99   Возвращает InAssembly.IsValid() ? FText::FromString(InAssembly->GetAuthor()) : FText::GetEmpty()
102   Ветка препроцессора — #else // WITH_EDITOR
103     Возвращает FText::GetEmpty()
```

<a id="sym-859149"></a>

## UCineAssemblyNamingTokens::OnCreateDefaultTokens::__anond795ba670702

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyTools/Private/CineAssemblyNamingTokens.cpp, строка 108 · function

```
FText UCineAssemblyNamingTokens::OnCreateDefaultTokens::__anond795ba670702(TWeakObjectPtr<UCineAssembly> InAssembly)
```

Лямбда AST · строки 108–116

```
107 Захват лямбды — []
109 Ветка препроцессора — #if WITH_EDITOR
110   Возвращает InAssembly.IsValid() ? FText::FromString(InAssembly->GetCreatedString()) : FText::GetEmpty()
113   Ветка препроцессора — #else // WITH_EDITOR
114     Возвращает FText::GetEmpty()
```

<a id="sym-859150"></a>

## UCineAssemblyNamingTokens::OnCreateDefaultTokens::__anond795ba670802

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyTools/Private/CineAssemblyNamingTokens.cpp, строка 119 · function

```
FText UCineAssemblyNamingTokens::OnCreateDefaultTokens::__anond795ba670802(TWeakObjectPtr<UCineAssembly> InAssembly)
```

Лямбда AST · строки 119–127

```
118 Захват лямбды — []
120 Ветка препроцессора — #if WITH_EDITOR
121   Возвращает InAssembly.IsValid() ? FText::FromString(InAssembly->GetDateCreatedString()) : FText::GetEmpty()
124   Ветка препроцессора — #else // WITH_EDITOR
125     Возвращает FText::GetEmpty()
```

<a id="sym-859151"></a>

## UCineAssemblyNamingTokens::OnCreateDefaultTokens::__anond795ba670902

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyTools/Private/CineAssemblyNamingTokens.cpp, строка 130 · function

```
FText UCineAssemblyNamingTokens::OnCreateDefaultTokens::__anond795ba670902(TWeakObjectPtr<UCineAssembly> InAssembly)
```

Лямбда AST · строки 130–138

```
129 Захват лямбды — []
131 Ветка препроцессора — #if WITH_EDITORONLY_DATA
132   Возвращает InAssembly.IsValid() ? FText::FromString(InAssembly->GetTimeCreatedString()) : FText::GetEmpty()
135   Ветка препроцессора — #else // WITH_EDITORONLY_DATA
136     Возвращает FText::GetEmpty()
```

<a id="sym-859152"></a>

## UCineAssemblyNamingTokens::OnCreateDefaultTokens::__anond795ba670a02

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyTools/Private/CineAssemblyNamingTokens.cpp, строка 143 · function

```
UCineAssemblyNamingTokens::OnCreateDefaultTokens::__anond795ba670a02()
```

Лямбда AST · строки 143–143

```
143 Захват лямбды — [this, AssemblyNameTokenFunc]
143 Возвращает ExecuteTokenFunc(AssemblyNameTokenFunc)
```

<a id="sym-859153"></a>

## UCineAssemblyNamingTokens::OnCreateDefaultTokens::__anond795ba670b02

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyTools/Private/CineAssemblyNamingTokens.cpp, строка 148 · function

```
UCineAssemblyNamingTokens::OnCreateDefaultTokens::__anond795ba670b02()
```

Лямбда AST · строки 148–148

```
148 Захват лямбды — [this, SchemaTokenFunc]
148 Возвращает ExecuteTokenFunc(SchemaTokenFunc)
```

<a id="sym-859154"></a>

## UCineAssemblyNamingTokens::OnCreateDefaultTokens::__anond795ba670c02

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyTools/Private/CineAssemblyNamingTokens.cpp, строка 153 · function

```
UCineAssemblyNamingTokens::OnCreateDefaultTokens::__anond795ba670c02()
```

Лямбда AST · строки 153–153

```
153 Захват лямбды — [this, LevelTokenFunc]
153 Возвращает ExecuteTokenFunc(LevelTokenFunc)
```

<a id="sym-859155"></a>

## UCineAssemblyNamingTokens::OnCreateDefaultTokens::__anond795ba670d02

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyTools/Private/CineAssemblyNamingTokens.cpp, строка 158 · function

```
UCineAssemblyNamingTokens::OnCreateDefaultTokens::__anond795ba670d02()
```

Лямбда AST · строки 158–158

```
158 Захват лямбды — [this, ParentTokenFunc]
158 Возвращает ExecuteTokenFunc(ParentTokenFunc)
```

<a id="sym-859156"></a>

## UCineAssemblyNamingTokens::OnCreateDefaultTokens::__anond795ba670e02

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyTools/Private/CineAssemblyNamingTokens.cpp, строка 163 · function

```
UCineAssemblyNamingTokens::OnCreateDefaultTokens::__anond795ba670e02()
```

Лямбда AST · строки 163–163

```
163 Захват лямбды — [this, ProductionTokenFunc]
163 Возвращает ExecuteTokenFunc(ProductionTokenFunc)
```

<a id="sym-859157"></a>

## UCineAssemblyNamingTokens::OnCreateDefaultTokens::__anond795ba670f02

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyTools/Private/CineAssemblyNamingTokens.cpp, строка 168 · function

```
UCineAssemblyNamingTokens::OnCreateDefaultTokens::__anond795ba670f02()
```

Лямбда AST · строки 168–168

```
168 Захват лямбды — [this, AuthorTokenFunc]
168 Возвращает ExecuteTokenFunc(AuthorTokenFunc)
```

<a id="sym-859158"></a>

## UCineAssemblyNamingTokens::OnCreateDefaultTokens::__anond795ba671002

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyTools/Private/CineAssemblyNamingTokens.cpp, строка 173 · function

```
UCineAssemblyNamingTokens::OnCreateDefaultTokens::__anond795ba671002()
```

Лямбда AST · строки 173–173

```
173 Захват лямбды — [this, CreatedTokenFunc]
173 Возвращает ExecuteTokenFunc(CreatedTokenFunc)
```

<a id="sym-859159"></a>

## UCineAssemblyNamingTokens::OnCreateDefaultTokens::__anond795ba671102

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyTools/Private/CineAssemblyNamingTokens.cpp, строка 178 · function

```
UCineAssemblyNamingTokens::OnCreateDefaultTokens::__anond795ba671102()
```

Лямбда AST · строки 178–178

```
178 Захват лямбды — [this, DateCreatedTokenFunc]
178 Возвращает ExecuteTokenFunc(DateCreatedTokenFunc)
```

<a id="sym-859160"></a>

## UCineAssemblyNamingTokens::OnCreateDefaultTokens::__anond795ba671202

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyTools/Private/CineAssemblyNamingTokens.cpp, строка 183 · function

```
UCineAssemblyNamingTokens::OnCreateDefaultTokens::__anond795ba671202()
```

Лямбда AST · строки 183–183

```
183 Захват лямбды — [this, TimeCreatedTokenFunc]
183 Возвращает ExecuteTokenFunc(TimeCreatedTokenFunc)
```

<a id="sym-859161"></a>

## UCineAssemblyNamingTokens::OnPreEvaluate_Implementation

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyTools/Private/CineAssemblyNamingTokens.cpp, строка 196 · function

```
void UCineAssemblyNamingTokens::OnPreEvaluate_Implementation(const FNamingTokensEvaluationData & InEvaluationData)
```

AST · строки 196–203

```
198 Вызывает Super::OnPreEvaluate_Implementation(InEvaluationData)
200 Объявляет — UCineAssemblyNamingTokensContext* MatchingContext = nullptr;
201 Вызывает InEvaluationData.Contexts.FindItemByClass<UCineAssemblyNamingTokensContext>(&MatchingContext)
202 Записывает в Context значение MatchingContext
```

<a id="sym-859162"></a>

## UCineAssemblyNamingTokens::OnPostEvaluate_Implementation

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyTools/Private/CineAssemblyNamingTokens.cpp, строка 205 · function

```
void UCineAssemblyNamingTokens::OnPostEvaluate_Implementation()
```

AST · строки 205–209

```
207 Вызывает Super::OnPostEvaluate_Implementation()
208 Записывает в Context значение nullptr
```

<a id="sym-859163"></a>

## UCineAssemblyNamingTokens::AddMetadataToken

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyTools/Private/CineAssemblyNamingTokens.cpp, строка 211 · function

```
void UCineAssemblyNamingTokens::AddMetadataToken(const FString & InTokenKey)
```

AST · строки 211–247

```
214 Объявляет — const int32 TokenIndex = Algo::IndexOfBy(CustomTokens, InTokenKey, &FNamingTokenData::TokenKey);
215 Если (CustomTokens.IsValidIndex(TokenIndex))
217   Вызывает CustomTokens.RemoveAt(TokenIndex)
220 Объявляет — auto MetadataTokenFunc = [InTokenKey](TWeakObjectPtr<UCineAssembly> InAssembly) -> FText { if (InAssembly.IsValid()) { FString ValueString; if (InAssembly->GetMetadataAsString(InTokenKey, ValueString)) { // Test if the value string could be an object path, and if it is, return just the filename instead of the full path FSoftObjectPath ObjectPath = FSoftObjectPath(ValueString); if (ObjectPath.IsValid()) { ValueString = FPaths::GetBaseFilename(ValueString); } return FText::FromString(ValueString); } } return FText::GetEmpty(); };
241 Объявляет — FNamingTokenData NewToken;
242 Записывает в NewToken.TokenKey значение InTokenKey
243 Записывает в NewToken.DisplayName значение FText::Format(LOCTEXT("MetadataTokenDisplayName", "{0} Metadata"), FText::FromString(InTokenKey))
244 Вызывает NewToken.TokenProcessorNative.BindLambda([this, MetadataTokenFunc]() { return ExecuteTokenFunc(MetadataTokenFunc); })
246 Вызывает CustomTokens.Add(NewToken)
```

<a id="sym-859164"></a>

## UCineAssemblyNamingTokens::AddMetadataToken::__anond795ba671302

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyTools/Private/CineAssemblyNamingTokens.cpp, строка 221 · function

```
FText UCineAssemblyNamingTokens::AddMetadataToken::__anond795ba671302(TWeakObjectPtr<UCineAssembly> InAssembly)
```

Лямбда AST · строки 221–239

```
220 Захват лямбды — [InTokenKey]
222 Если (InAssembly.IsValid())
224   Объявляет — FString ValueString;
225   Если (InAssembly->GetMetadataAsString(InTokenKey, ValueString))
228     Объявляет — FSoftObjectPath ObjectPath = FSoftObjectPath(ValueString);
229     Если (ObjectPath.IsValid())
231       Записывает в ValueString значение FPaths::GetBaseFilename(ValueString)
234     Возвращает FText::FromString(ValueString)
238 Возвращает FText::GetEmpty()
```

<a id="sym-859165"></a>

## UCineAssemblyNamingTokens::AddMetadataToken::__anond795ba671402

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyTools/Private/CineAssemblyNamingTokens.cpp, строка 244 · function

```
UCineAssemblyNamingTokens::AddMetadataToken::__anond795ba671402()
```

Лямбда AST · строки 244–244

```
244 Захват лямбды — [this, MetadataTokenFunc]
244 Возвращает ExecuteTokenFunc(MetadataTokenFunc)
```

<a id="sym-859166"></a>

## UCineAssemblyNamingTokens::ExecuteTokenFunc

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyTools/Private/CineAssemblyNamingTokens.cpp, строка 249 · function

```
FText UCineAssemblyNamingTokens::ExecuteTokenFunc(TFunction<FText (TWeakObjectPtr<UCineAssembly>)> TokenFunc)
```

AST · строки 249–267

```
252 Если (Context && Context->Assembly.IsValid())
254   Возвращает TokenFunc(Context->Assembly)
258 Объявляет — UCineAssembly* Assembly = nullptr;
259 Вызывает CurrentEvaluationData.Contexts.FindItemByClass<UCineAssembly>(&Assembly)
260 Если (Assembly)
262   Возвращает TokenFunc(Assembly)
266 Возвращает FText::GetEmpty()
```

<a id="sym-859167"></a>

## UCineAssemblySchema::UCineAssemblySchema

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyTools/Private/CineAssemblySchema.cpp, строка 26 · function

```
UCineAssemblySchema::UCineAssemblySchema()
```

AST · строки 26–28

```
27 Пустое тело функции.
```

<a id="sym-859168"></a>

## UCineAssemblySchema::GetSchemaGuid

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyTools/Private/CineAssemblySchema.cpp, строка 30 · function

```
FGuid UCineAssemblySchema::GetSchemaGuid() const
```

AST · строки 30–33

```
32 Возвращает SchemaGuid
```

<a id="sym-859169"></a>

## UCineAssemblySchema::Serialize

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyTools/Private/CineAssemblySchema.cpp, строка 35 · function

```
void UCineAssemblySchema::Serialize(FArchive & Ar)
```

AST · строки 35–42

```
37 Вызывает Super::Serialize(Ar)
38 Перебор — for (FAssemblyMetadataDesc& Desc : AssemblyMetadata)
40   Операция — Ar << Desc.DefaultValue
```

<a id="sym-859170"></a>

## UCineAssemblySchema::PostInitProperties

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyTools/Private/CineAssemblySchema.cpp, строка 44 · function

```
void UCineAssemblySchema::PostInitProperties()
```

AST · строки 44–67

```
46 Вызывает Super::PostInitProperties()
48 Если (!HasAnyFlags(RF_ClassDefaultObject | RF_ArchetypeObject))
50   Если (!HasAnyFlags(RF_NeedLoad | RF_WasLoaded) && !SchemaGuid.IsValid())
52     Записывает в SchemaGuid значение FGuid::NewGuid()
55   Если (!TemplateSequence)
57     Записывает в TemplateSequence значение NewObject<UCineAssembly>(this)
58     Вызывает TemplateSequence->Initialize()
62   Объявляет — FAssemblyMetadataDesc& LevelPropertyMetadataDesc = AssemblyPropertyMetadata.AddDefaulted_GetRef();
63   Записывает в LevelPropertyMetadataDesc.Key значение UCineAssemblySchema::DefaultLevelMetadataKey
64   Записывает в LevelPropertyMetadataDesc.Type значение ECineAssemblyMetadataType::AssetPath
65   Записывает в LevelPropertyMetadataDesc.AssetClass значение UWorld::StaticClass()
```

<a id="sym-859171"></a>

## UCineAssemblySchema::PostDuplicate

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyTools/Private/CineAssemblySchema.cpp, строка 69 · function

```
void UCineAssemblySchema::PostDuplicate(bool bDuplicateForPIE)
```

AST · строки 69–80

```
71 Вызывает Super::PostDuplicate(bDuplicateForPIE)
73 Если (!bDuplicateForPIE)
75   Записывает в SchemaGuid значение FGuid::NewGuid()
78   Записывает в SchemaName значение this->GetName()
```

<a id="sym-859172"></a>

## UCineAssemblySchema::PostLoad

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyTools/Private/CineAssemblySchema.cpp, строка 82 · function

```
void UCineAssemblySchema::PostLoad()
```

AST с фрагментами · строки 82–187

```
84 Вызывает Super::PostLoad()
86 Если (!SchemaGuid.IsValid())
88   Записывает в SchemaGuid значение FGuid::NewGuid()
91 Ветка препроцессора — #if WITH_EDITOR
92   Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS if (ThumbnailImage_DEPRECATED && ThumbnailTexture.IsNull())
95   Записывает в ThumbnailTexture значение ThumbnailImage_DEPRECATED.Get()
96   Записывает в ThumbnailImage_DEPRECATED значение nullptr
101   Если (TemplateSequence && TemplateSequence->GetMovieScene())
103     Если (ULevelSequence* OldTemplate = Cast<ULevelSequence>(Template_DEPRECATED.TryLoad()))
105       Вызывает TemplateSequence->InitializeFromTemplate(OldTemplate)
107     Вызывает Template_DEPRECATED.Reset()
109     Объявляет — UMovieScene* TemplateSequenceMovieScene = TemplateSequence->GetMovieScene();
110     Объявляет — const TRange<FFrameNumber> TemplateSequencePlaybackRange = TemplateSequenceMovieScene->GetPlaybackRange();
113     Перебор — for (const FString& SubAssemblyName : SubsequencesToCreate_DEPRECATED)
116       Объявляет — UMovieSceneSubAssemblyTrack* SubAssemblyTrack = Cast<UMovieSceneSubAssemblyTrack>(TemplateSequenceMovieScene->AddTrack(UMovieSceneSubAssemblyTrack::StaticClass()));
117       Записывает в SubAssemblyTrack->TrackType значение ESubAssemblyTrackType::SubsequenceTrack
119       Вызывает SubAssemblyTrack->SetLocalEvalDisabled(true)
122       Объявляет — const FFrameNumber StartFrame = TemplateSequencePlaybackRange.GetLowerBoundValue();
123       Объявляет — const int32 Duration = TemplateSequencePlaybackRange.Size<FFrameNumber>().Value;
125       Объявляет — UMovieSceneSubAssemblySection* SubAssemblySection = Cast<UMovieSceneSubAssemblySection>(SubAssemblyTrack->AddSequence(nullptr, StartFrame, Duration));
128       Если (FSoftObjectPath* TemplatePath = SubsequenceTemplates_DEPRECATED.Find(SubAssemblyName))
130         Объявляет — ULevelSequence* SubAssemblyTemplate = Cast<ULevelSequence>(TemplatePath->TryLoad());
131         Вызывает SubAssemblySection->SetAssemblyTemplate(SubAssemblyTemplate)
133       Иначе
135         Вызывает SubAssemblySection->SetAssemblyTemplate(nullptr)
139       Объявляет — FString NewSequenceName = FPaths::GetPathLeaf(SubAssemblyName);
140       Объявляет — FString NewSequencePath = FPaths::GetPath(SubAssemblyName);
146       Записывает в NewSequenceName значение NewSequenceName.Replace(TEXT("{cat:assembly}"), TEXT("{cat:parent}"))
147       Записывает в NewSequenceName значение NewSequenceName.Replace(TEXT("{assembly}"), TEXT("{parent}"))
149       Вызывает SubAssemblySection->SetSequenceName(FText::AsCultureInvariant(NewSequenceName))
150       Вызывает SubAssemblySection->SetSequencePath(NewSequencePath)
151       Вызывает SubAssemblySection->SetDefaultLabel()
154     Вызывает SubsequencesToCreate_DEPRECATED.Empty()
157     Если (!DefaultAssemblyPath_DEPRECATED.IsEmpty())
159       Записывает в TemplateSequence->PathRelativeToRoot.Template значение DefaultAssemblyPath_DEPRECATED
160       Вызывает DefaultAssemblyPath_DEPRECATED.Empty()
164     Если (!FoldersToCreate_DEPRECATED.IsEmpty())
166       Вызывает TemplateSequence->DefaultFolderNames.Reset(FoldersToCreate_DEPRECATED.Num())
167       Вызывает Algo::Transform(FoldersToCreate_DEPRECATED, TemplateSequence->DefaultFolderNames, [](const FString& TemplateString) { return FTemplateString(TemplateString, FText::GetEmpty()); })
168       Вызывает FoldersToCreate_DEPRECATED.Empty()
171   Операция — PRAGMA_ENABLE_DEPRECATION_WARNINGS
175 Объявляет — const UMovieScene* TemplateMovieScene = TemplateSequence ? TemplateSequence->GetMovieScene() : nullptr;
176 Если (TemplateMovieScene)
178   Перебор — for (UMovieSceneSection* Section : TemplateMovieScene->GetAllSections())
180     Объявляет — UMovieSceneSubAssemblySection* SubAssemblySection = Cast<UMovieSceneSubAssemblySection>(Section);
181     Если (SubAssemblySection && SubAssemblySection->IsTemplateSection() && SubAssemblySection->Label.IsNone())
183       Вызывает SubAssemblySection->SetDefaultLabel()
```

<a id="sym-859173"></a>

## UCineAssemblySchema::PostLoad::__anon5c64b1ea0102

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyTools/Private/CineAssemblySchema.cpp, строка 167 · function

```
UCineAssemblySchema::PostLoad::__anon5c64b1ea0102(const FString& TemplateString)
```

Лямбда AST · строки 167–167

```
167 Захват лямбды — []
167 Возвращает FTemplateString(TemplateString, FText::GetEmpty())
```

<a id="sym-859174"></a>

## UCineAssemblySchema::GetAssetRegistryTags

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyTools/Private/CineAssemblySchema.cpp, строка 189 · function

```
void UCineAssemblySchema::GetAssetRegistryTags(FAssetRegistryTagsContext Context) const
```

AST · строки 189–195

```
191 Вызывает Super::GetAssetRegistryTags(Context)
193 Объявляет — const FString TagValue = !ThumbnailTexture.IsNull() ? ThumbnailTexture.ToSoftObjectPath().ToString() : FString();
194 Вызывает Context.AddTag(FAssetRegistryTag(AssetRegistryTag_ThumbnailTexture, TagValue, FAssetRegistryTag::TT_Hidden))
```

<a id="sym-859175"></a>

## UCineAssemblySchema::GetDefaultAssemblyName

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyTools/Private/CineAssemblySchema.cpp, строка 197 · function

```
FString UCineAssemblySchema::GetDefaultAssemblyName() const
```

AST · строки 197–204

```
199 Если (DefaultAssemblyName.IsEmpty())
201   Возвращает TEXT("New") + SchemaName
203 Возвращает DefaultAssemblyName
```

<a id="sym-859176"></a>

## UCineAssemblySchema::GetDefaultAssemblyPath

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyTools/Private/CineAssemblySchema.cpp, строка 206 · function

```
FString UCineAssemblySchema::GetDefaultAssemblyPath() const
```

AST · строки 206–209

```
208 Возвращает TemplateSequence ? TemplateSequence->PathRelativeToRoot.Template : FString()
```

<a id="sym-859177"></a>

## UCineAssemblySchema::SetDefaultAssemblyPath

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyTools/Private/CineAssemblySchema.cpp, строка 211 · function

```
void UCineAssemblySchema::SetDefaultAssemblyPath(const FString & InPath)
```

AST · строки 211–218

```
213 Если (TemplateSequence)
215   Вызывает TemplateSequence->Modify()
216   Записывает в TemplateSequence->PathRelativeToRoot.Template значение InPath
```

<a id="sym-859178"></a>

## UCineAssemblySchema::GetDefaultLevel

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyTools/Private/CineAssemblySchema.cpp, строка 220 · function

```
TSoftObjectPtr<UWorld> UCineAssemblySchema::GetDefaultLevel() const
```

AST · строки 220–227

```
222 Если (bOverrideDefaultLevel)
224   Возвращает TSoftObjectPtr<UWorld>(DefaultLevel)
226 Возвращает nullptr
```

<a id="sym-859179"></a>

## UCineAssemblySchema::SetDefaultLevel

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyTools/Private/CineAssemblySchema.cpp, строка 229 · function

```
void UCineAssemblySchema::SetDefaultLevel(TSoftObjectPtr<UWorld> InLevel)
```

AST · строки 229–233

```
231 Записывает в bOverrideDefaultLevel значение true
232 Записывает в DefaultLevel значение InLevel.ToSoftObjectPath()
```

<a id="sym-859180"></a>

## UCineAssemblySchema::ClearDefaultLevel

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyTools/Private/CineAssemblySchema.cpp, строка 235 · function

```
void UCineAssemblySchema::ClearDefaultLevel()
```

AST · строки 235–239

```
237 Записывает в bOverrideDefaultLevel значение false
238 Вызывает DefaultLevel.Reset()
```

<a id="sym-859181"></a>

## UCineAssemblySchema::GetDefaultFolders

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyTools/Private/CineAssemblySchema.cpp, строка 241 · function

```
TArray<FString> UCineAssemblySchema::GetDefaultFolders() const
```

AST · строки 241–250

```
243 Объявляет — TArray<FString> FolderPaths;
244 Если (TemplateSequence)
246   Вызывает FolderPaths.Reserve(TemplateSequence->DefaultFolderNames.Num())
247   Вызывает Algo::Transform(TemplateSequence->DefaultFolderNames, FolderPaths, [](const FTemplateString& FolderName) { return FolderName.Template; })
249 Возвращает FolderPaths
```

<a id="sym-859182"></a>

## UCineAssemblySchema::GetDefaultFolders::__anon5c64b1ea0202

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyTools/Private/CineAssemblySchema.cpp, строка 247 · function

```
UCineAssemblySchema::GetDefaultFolders::__anon5c64b1ea0202(const FTemplateString& FolderName)
```

Лямбда AST · строки 247–247

```
247 Захват лямбды — []
247 Возвращает FolderName.Template
```

<a id="sym-859183"></a>

## UCineAssemblySchema::AddDefaultFolder

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyTools/Private/CineAssemblySchema.cpp, строка 252 · function

```
void UCineAssemblySchema::AddDefaultFolder(const FString & FolderPath)
```

AST · строки 252–278

```
254 Если (!TemplateSequence)
256   Завершает вызов без значения
259 Вызывает TemplateSequence->Modify()
261 Объявляет — FString NormalizedPath = FolderPath;
262 Вызывает NormalizedPath.RemoveFromEnd(TEXT("/"))
265 Объявляет — TArray<FString> Segments;
266 Вызывает NormalizedPath.ParseIntoArray(Segments, TEXT("/"))
268 Объявляет — FString AccumulatedPath;
269 Перебор — for (const FString& Segment : Segments)
271   Записывает в AccumulatedPath значение AccumulatedPath.IsEmpty() ? Segment : AccumulatedPath / Segment
273   Если (!Algo::ContainsBy(TemplateSequence->DefaultFolderNames, AccumulatedPath, &FTemplateString::Template))
275     Вызывает TemplateSequence->DefaultFolderNames.Add(FTemplateString(AccumulatedPath, FText::GetEmpty()))
```

<a id="sym-859184"></a>

## UCineAssemblySchema::RemoveDefaultFolder

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyTools/Private/CineAssemblySchema.cpp, строка 280 · function

```
bool UCineAssemblySchema::RemoveDefaultFolder(const FString & FolderPath)
```

AST · строки 280–299

```
282 Если (!TemplateSequence)
284   Возвращает false
287 Вызывает TemplateSequence->Modify()
289 Объявляет — FString NormalizedPath = FolderPath;
290 Вызывает NormalizedPath.RemoveFromEnd(TEXT("/"))
293 Объявляет — const int32 NumRemoved = TemplateSequence->DefaultFolderNames.RemoveAll([&NormalizedPath](const FTemplateString& FolderName) { return FolderName.Template.Equals(NormalizedPath) || FolderName.Template.StartsWith(NormalizedPath + TEXT("/")); });
298 Возвращает NumRemoved > 0
```

<a id="sym-859185"></a>

## UCineAssemblySchema::RemoveDefaultFolder::__anon5c64b1ea0302

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyTools/Private/CineAssemblySchema.cpp, строка 294 · function

```
UCineAssemblySchema::RemoveDefaultFolder::__anon5c64b1ea0302(const FTemplateString& FolderName)
```

Лямбда AST · строки 294–296

```
293 Захват лямбды — [&NormalizedPath]
295 Возвращает FolderName.Template.Equals(NormalizedPath) || FolderName.Template.StartsWith(NormalizedPath + TEXT("/"))
```

<a id="sym-859186"></a>

## UCineAssemblySchema::SupportsRename

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyTools/Private/CineAssemblySchema.cpp, строка 301 · function

```
bool UCineAssemblySchema::SupportsRename() const
```

AST · строки 301–304

```
303 Возвращает bSupportsRename
```

<a id="sym-859187"></a>

## UCineAssemblySchema::RenameAsset

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyTools/Private/CineAssemblySchema.cpp, строка 307 · function

```
void UCineAssemblySchema::RenameAsset(const FString & InNewName)
```

AST · строки 307–342

```
310 Если (SchemaName == InNewName)
312   Завершает вызов без значения
316 Если (GetPackage() == GetTransientPackage())
318   Записывает в SchemaName значение InNewName
319   Завершает вызов без значения
324 Записывает в bSupportsRename значение true
326 Объявляет — IAssetTools& AssetTools = FModuleManager::GetModuleChecked<FAssetToolsModule>("AssetTools").Get();
328 Объявляет — const FString PackagePath = FPackageName::GetLongPackagePath(GetOutermost()->GetName());
330 Объявляет — TArray<FAssetRenameData> AssetsAndNames;
331 Объявляет — const bool bSoftReferenceOnly = false;
332 Объявляет — const bool bAlsoRenameLocalizedVariants = true;
333 Вызывает AssetsAndNames.Emplace(FAssetRenameData(this, PackagePath, InNewName, bSoftReferenceOnly, bAlsoRenameLocalizedVariants))
335 Объявляет — EAssetRenameResult Result = AssetTools.RenameAssetsWithDialog(AssetsAndNames);
336 Если (Result != EAssetRenameResult::Failure)
338   Записывает в SchemaName значение InNewName
341 Записывает в bSupportsRename значение false
```

<a id="sym-859188"></a>

## UCineAssemblySchema::GetAssemblyPropertyMetadata

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyTools/Private/CineAssemblySchema.cpp, строка 345 · function

```
const TArray<FAssemblyMetadataDesc> & UCineAssemblySchema::GetAssemblyPropertyMetadata() const
```

Границы Ctags · строки 345–348

```
347 Возвращает AssemblyPropertyMetadata
```

<a id="sym-859189"></a>

## UCineAssemblySchema::FindMetadataDesc

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyTools/Private/CineAssemblySchema.cpp, строка 350 · function

```
const FAssemblyMetadataDesc * UCineAssemblySchema::FindMetadataDesc(const FString & InMetadataKey) const
```

AST · строки 350–357

```
352 Если (const FAssemblyMetadataDesc* Desc = Algo::FindBy(AssemblyMetadata, InMetadataKey, &FAssemblyMetadataDesc::Key))
354   Возвращает Desc
356 Возвращает Algo::FindBy(AssemblyPropertyMetadata, InMetadataKey, &FAssemblyMetadataDesc::Key)
```

<a id="sym-859190"></a>

## UCineAssemblySchema::ForEachMetadataDesc

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyTools/Private/CineAssemblySchema.cpp, строка 359 · function

```
void UCineAssemblySchema::ForEachMetadataDesc(TFunctionRef<bool (const FAssemblyMetadataDesc &)> Visitor) const
```

AST · строки 359–375

```
361 Перебор — for (const FAssemblyMetadataDesc& Desc : AssemblyMetadata)
363   Если (!Visitor(Desc))
365     Завершает вызов без значения
368 Перебор — for (const FAssemblyMetadataDesc& Desc : AssemblyPropertyMetadata)
370   Если (!Visitor(Desc))
372     Завершает вызов без значения
```

<a id="sym-859191"></a>

## UCineAssemblySchema::MakeUniqueAssemblyLabel

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyTools/Private/CineAssemblySchema.cpp, строка 377 · function

```
FName UCineAssemblySchema::MakeUniqueAssemblyLabel(const FString & BaseName) const
```

AST · строки 377–401

```
379 Объявляет — FString NormalizedBase = BaseName;
380 Вызывает NormalizedBase.RemoveSpacesInline()
382 Объявляет — UMovieScene* MovieScene = TemplateSequence ? TemplateSequence->GetMovieScene() : nullptr;
383 Если (NormalizedBase.IsEmpty() || !MovieScene)
385   Возвращает NAME_None
388 Объявляет — int32 Suffix = 1;
389 Объявляет — FName CandidateLabel;
390 Тело цикла — do
392   Записывает в CandidateLabel значение FName(*FString::Printf(TEXT("%s%d"), *NormalizedBase, Suffix))
393   Операция — ++Suffix
390 Условие продолжения — (Algo::AnyOf(MovieScene->GetAllSections(), [CandidateLabel](UMovieSceneSection* Section) { const UMovieSceneSubAssemblySection* SubSection = Cast<UMovieSceneSubAssemblySection>(Section); return SubSection && SubSection->Label == CandidateLabel; }))
400 Возвращает CandidateLabel
```

<a id="sym-859192"></a>

## UCineAssemblySchema::MakeUniqueAssemblyLabel::__anon5c64b1ea0402

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyTools/Private/CineAssemblySchema.cpp, строка 395 · function

```
UCineAssemblySchema::MakeUniqueAssemblyLabel::__anon5c64b1ea0402(UMovieSceneSection* Section)
```

Лямбда AST · строки 395–398

```
394 Захват лямбды — [CandidateLabel]
396 Объявляет — const UMovieSceneSubAssemblySection* SubSection = Cast<UMovieSceneSubAssemblySection>(Section);
397 Возвращает SubSection && SubSection->Label == CandidateLabel
```

<a id="sym-859193"></a>

## UCineAssemblySchema::MakeUniqueAssetLabel

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyTools/Private/CineAssemblySchema.cpp, строка 403 · function

```
FName UCineAssemblySchema::MakeUniqueAssetLabel(const FString & BaseName) const
```

AST · строки 403–424

```
405 Объявляет — FString NormalizedBase = BaseName;
406 Вызывает NormalizedBase.RemoveSpacesInline()
408 Если (NormalizedBase.IsEmpty() || !TemplateSequence)
410   Возвращает NAME_None
413 Объявляет — const TArray<FAssemblyAssociatedAssetDesc>& Assets = TemplateSequence->AssociatedAssets;
415 Объявляет — int32 Suffix = 1;
416 Объявляет — FName CandidateLabel;
417 Тело цикла — do
419   Записывает в CandidateLabel значение FName(*FString::Printf(TEXT("%s%d"), *NormalizedBase, Suffix))
420   Операция — ++Suffix
417 Условие продолжения — (Algo::AnyOf(Assets, [CandidateLabel](const FAssemblyAssociatedAssetDesc& AssetDesc) { return AssetDesc.Label == CandidateLabel; }))
423 Возвращает CandidateLabel
```

<a id="sym-859194"></a>

## UCineAssemblySchema::MakeUniqueAssetLabel::__anon5c64b1ea0502

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyTools/Private/CineAssemblySchema.cpp, строка 421 · function

```
UCineAssemblySchema::MakeUniqueAssetLabel::__anon5c64b1ea0502(const FAssemblyAssociatedAssetDesc& AssetDesc)
```

Лямбда AST · строки 421–421

```
421 Захват лямбды — [CandidateLabel]
421 Возвращает AssetDesc.Label == CandidateLabel
```

<a id="sym-859195"></a>

## FCineAssemblyToolsModule::StartupModule

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyTools/Private/CineAssemblyToolsModule.cpp, строка 19 · function

```
void FCineAssemblyToolsModule::StartupModule()
```

AST · строки 19–34

```
21 Ветка препроцессора — #if WITH_EDITOR
24   Записывает в CineAssemblyCDO значение GetMutableDefault<UCineAssembly>()
26   Если (UCineAssembly* CDO = CineAssemblyCDO.Get())
28     Объявляет — UMovieSceneMetaData* MetaData = CDO->FindOrAddMetaData<UMovieSceneMetaData>();
29     Вызывает MetaData->SetFlags(RF_Transient)
30     Объявляет — UMovieSceneShotMetaData* ShotMetaData = CDO->FindOrAddMetaData<UMovieSceneShotMetaData>();
31     Вызывает ShotMetaData->SetFlags(RF_Transient)
```

<a id="sym-859196"></a>

## FCineAssemblyToolsModule::ShutdownModule

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyTools/Private/CineAssemblyToolsModule.cpp, строка 36 · function

```
void FCineAssemblyToolsModule::ShutdownModule()
```

AST · строки 36–45

```
38 Ветка препроцессора — #if WITH_EDITOR
39   Если (UCineAssembly* CDO = CineAssemblyCDO.Get())
41     Вызывает CDO->RemoveMetaData<UMovieSceneShotMetaData>()
42     Вызывает CDO->RemoveMetaData<UMovieSceneMetaData>()
```

<a id="sym-859197"></a>

## IMPLEMENT_MODULE

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyTools/Private/CineAssemblyToolsModule.cpp, строка 52 · prototype

```
IMPLEMENT_MODULE(FCineAssemblyToolsModule,CineAssemblyTools)
```

[Одноимённые определения макроса](macros.md#macro-656)

<a id="sym-859198"></a>

## UMovieSceneSubAssemblySection::UMovieSceneSubAssemblySection

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyTools/Private/MovieSceneSubAssemblySection.cpp, строка 16 · function

```
UMovieSceneSubAssemblySection::UMovieSceneSubAssemblySection(const FObjectInitializer & ObjectInitializer)
```

AST · строки 16–19

```
17 Инициализирует — : Super(ObjectInitializer)
18 Пустое тело функции.
```

<a id="sym-859199"></a>

## UMovieSceneSubAssemblySection::PostInitProperties

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyTools/Private/MovieSceneSubAssemblySection.cpp, строка 21 · function

```
void UMovieSceneSubAssemblySection::PostInitProperties()
```

AST · строки 21–29

```
23 Вызывает Super::PostInitProperties()
25 Если (!SectionID.IsValid())
27   Записывает в SectionID значение FGuid::NewGuid()
```

<a id="sym-859200"></a>

## UMovieSceneSubAssemblySection::PostDuplicate

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyTools/Private/MovieSceneSubAssemblySection.cpp, строка 31 · function

```
void UMovieSceneSubAssemblySection::PostDuplicate(bool bDuplicateForPIE)
```

AST · строки 31–42

```
33 Вызывает Super::PostDuplicate(bDuplicateForPIE)
38 Если (!bDuplicateForPIE && GetOutermost() != GetTransientPackage())
40   Записывает в SectionID значение FGuid::NewGuid()
```

<a id="sym-859201"></a>

## UMovieSceneSubAssemblySection::Serialize

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyTools/Private/MovieSceneSubAssemblySection.cpp, строка 44 · function

```
void UMovieSceneSubAssemblySection::Serialize(FArchive & Ar)
```

AST · строки 44–52

```
46 Вызывает Super::Serialize(Ar)
48 Если (Ar.IsLoading() && !SectionID.IsValid())
50   Записывает в SectionID значение FGuid::NewGuid()
```

<a id="sym-859202"></a>

## UMovieSceneSubAssemblySection::GetSectionID

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyTools/Private/MovieSceneSubAssemblySection.cpp, строка 54 · function

```
FGuid UMovieSceneSubAssemblySection::GetSectionID() const
```

AST · строки 54–57

```
56 Возвращает SectionID
```

<a id="sym-859203"></a>

## UMovieSceneSubAssemblySection::GetTemplateSchema

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyTools/Private/MovieSceneSubAssemblySection.cpp, строка 59 · function

```
const UCineAssemblySchema * UMovieSceneSubAssemblySection::GetTemplateSchema() const
```

AST · строки 59–70

```
61 Если (const UCineAssemblySchema* Schema = Cast<UCineAssemblySchema>(AssemblyTemplate))
63   Возвращает Schema
65 Если (const UCineAssembly* Assembly = Cast<UCineAssembly>(AssemblyTemplate))
67   Возвращает Assembly->GetSchema()
69 Возвращает nullptr
```

<a id="sym-859204"></a>

## UMovieSceneSubAssemblySection::IsReferenceSection

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyTools/Private/MovieSceneSubAssemblySection.cpp, строка 72 · function

```
bool UMovieSceneSubAssemblySection::IsReferenceSection() const
```

Результат определяет оператор == для левого операнда SectionType и правого операнда ESubAssemblySectionType::Reference.

AST · строки 72–75

```
74 Возвращает SectionType == ESubAssemblySectionType::Reference
```

<a id="sym-859205"></a>

## UMovieSceneSubAssemblySection::IsTemplateSection

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyTools/Private/MovieSceneSubAssemblySection.cpp, строка 77 · function

```
bool UMovieSceneSubAssemblySection::IsTemplateSection() const
```

Результат определяет оператор == для левого операнда SectionType и правого операнда ESubAssemblySectionType::Template.

AST · строки 77–80

```
79 Возвращает SectionType == ESubAssemblySectionType::Template
```

<a id="sym-859206"></a>

## UMovieSceneSubAssemblySection::IsSubsequenceSection

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyTools/Private/MovieSceneSubAssemblySection.cpp, строка 82 · function

```
bool UMovieSceneSubAssemblySection::IsSubsequenceSection() const
```

AST · строки 82–86

```
84 Объявляет — UMovieSceneSubAssemblyTrack* SubAssemblyTrack = GetTypedOuter<UMovieSceneSubAssemblyTrack>();
85 Возвращает (SubAssemblyTrack && SubAssemblyTrack->IsSubsequenceTrack())
```

<a id="sym-859207"></a>

## UMovieSceneSubAssemblySection::IsCinematicShotSection

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyTools/Private/MovieSceneSubAssemblySection.cpp, строка 88 · function

```
bool UMovieSceneSubAssemblySection::IsCinematicShotSection() const
```

AST · строки 88–92

```
90 Объявляет — UMovieSceneSubAssemblyTrack* SubAssemblyTrack = GetTypedOuter<UMovieSceneSubAssemblyTrack>();
91 Возвращает (SubAssemblyTrack && SubAssemblyTrack->IsCinematicShotTrack())
```

<a id="sym-859208"></a>

## UMovieSceneSubAssemblySection::GetAssemblyTemplate

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyTools/Private/MovieSceneSubAssemblySection.cpp, строка 94 · function

```
UObject * UMovieSceneSubAssemblySection::GetAssemblyTemplate() const
```

AST · строки 94–97

```
96 Возвращает AssemblyTemplate
```

<a id="sym-859209"></a>

## UMovieSceneSubAssemblySection::SetAssemblyTemplate

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyTools/Private/MovieSceneSubAssemblySection.cpp, строка 99 · function

```
void UMovieSceneSubAssemblySection::SetAssemblyTemplate(UObject * TemplateObject)
```

AST · строки 99–140

```
101 Вызывает Modify()
103 Записывает в SectionType значение ESubAssemblySectionType::Template
106 Если (GetColorTint() == ReferenceSectionColorTint)
108   Вызывает SetColorTint(TemplateSectionColorTint)
112 Если (TemplateObject && (AssemblyTemplate == TemplateObject))
114   Завершает вызов без значения
117 Записывает в AssemblyTemplate значение TemplateObject
120 Если (UCineAssemblySchema* SchemaTemplate = Cast<UCineAssemblySchema>(TemplateObject))
122   Записывает в NewSequenceName значение FText::FromString(SchemaTemplate->GetDefaultAssemblyName())
124 Иначе
124   Если (UCineAssembly* TemplateAssembly = Cast<UCineAssembly>(TemplateObject))
126     Записывает в NewSequenceName значение FText::FromString(TemplateAssembly->AssemblyName.Template)
128   Иначе
128     Если (ULevelSequence* SequenceTemplate = Cast<ULevelSequence>(TemplateObject))
130       Ветка препроцессора — #if WITH_EDITOR
131         Записывает в NewSequenceName значение SequenceTemplate->GetDisplayName()
132         Ветка препроцессора — #else
133           Записывает в NewSequenceName значение FText::FromString(SequenceTemplate->GetName())
136     Иначе
138       Записывает в NewSequenceName значение LOCTEXT("NewSubSequenceName", "NewSubSequence")
```

<a id="sym-859210"></a>

## UMovieSceneSubAssemblySection::GetSequenceName

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyTools/Private/MovieSceneSubAssemblySection.cpp, строка 142 · function

```
FText UMovieSceneSubAssemblySection::GetSequenceName() const
```

AST · строки 142–145

```
144 Возвращает NewSequenceName
```

<a id="sym-859211"></a>

## UMovieSceneSubAssemblySection::SetSequenceName

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyTools/Private/MovieSceneSubAssemblySection.cpp, строка 147 · function

```
void UMovieSceneSubAssemblySection::SetSequenceName(const FText & InName)
```

AST · строки 147–151

```
149 Вызывает Modify()
150 Записывает в NewSequenceName значение InName
```

<a id="sym-859212"></a>

## UMovieSceneSubAssemblySection::GetSequencePath

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyTools/Private/MovieSceneSubAssemblySection.cpp, строка 153 · function

```
FString UMovieSceneSubAssemblySection::GetSequencePath() const
```

AST · строки 153–156

```
155 Возвращает NewSequencePath
```

<a id="sym-859213"></a>

## UMovieSceneSubAssemblySection::SetSequencePath

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyTools/Private/MovieSceneSubAssemblySection.cpp, строка 158 · function

```
void UMovieSceneSubAssemblySection::SetSequencePath(const FString & InPath)
```

AST · строки 158–162

```
160 Вызывает Modify()
161 Записывает в NewSequencePath значение InPath
```

<a id="sym-859214"></a>

## UMovieSceneSubAssemblySection::SetDefaultLabel

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyTools/Private/MovieSceneSubAssemblySection.cpp, строка 164 · function

```
void UMovieSceneSubAssemblySection::SetDefaultLabel()
```

AST · строки 164–180

```
166 Если (!IsTemplateSection())
168   Завершает вызов без значения
171 Объявляет — const UCineAssemblySchema* TemplateSchema = GetTemplateSchema();
172 Объявляет — const FString SchemaName = TemplateSchema ? TemplateSchema->SchemaName : FString();
173 Объявляет — const FString BaseName = !SchemaName.IsEmpty() ? SchemaName : TEXT("CineAssembly");
175 Если (const UCineAssemblySchema* OwningSchema = GetTypedOuter<UCineAssemblySchema>())
177   Вызывает Modify()
178   Записывает в Label значение OwningSchema->MakeUniqueAssemblyLabel(BaseName)
```

<a id="sym-859215"></a>

## UMovieSceneSubAssemblySection::PostEditChangeProperty

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyTools/Private/MovieSceneSubAssemblySection.cpp, строка 183 · function

```
void UMovieSceneSubAssemblySection::PostEditChangeProperty(FPropertyChangedEvent & PropertyChangedEvent)
```

AST · строки 183–213

```
185 Вызывает Super::PostEditChangeProperty(PropertyChangedEvent)
187 Объявляет — const FName PropertyName = PropertyChangedEvent.GetPropertyName();
189 Если (PropertyName == GET_MEMBER_NAME_CHECKED(UMovieSceneSubAssemblySection, SectionType))
191   Если (SectionType == ESubAssemblySectionType::Template)
194     Вызывает SetAssemblyTemplate(SubSequence)
196   Иначе
201     Если (UMovieSceneSequence* Sequence = Cast<UMovieSceneSequence>(AssemblyTemplate))
203       Вызывает SetSequence(Sequence)
206       Если (GetColorTint() == TemplateSectionColorTint)
208         Вызывает SetColorTint(ReferenceSectionColorTint)
```

<a id="sym-859216"></a>

## UMovieSceneSubAssemblyTrack::UMovieSceneSubAssemblyTrack

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyTools/Private/MovieSceneSubAssemblyTrack.cpp, строка 9 · function

```
UMovieSceneSubAssemblyTrack::UMovieSceneSubAssemblyTrack(const FObjectInitializer & ObjectInitializer)
```

AST · строки 9–12

```
10 Инициализирует — : Super(ObjectInitializer)
11 Пустое тело функции.
```

<a id="sym-859217"></a>

## UMovieSceneSubAssemblyTrack::CreateNewSection

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyTools/Private/MovieSceneSubAssemblyTrack.cpp, строка 14 · function

```
UMovieSceneSection * UMovieSceneSubAssemblyTrack::CreateNewSection()
```

AST · строки 14–17

```
16 Возвращает NewObject<UMovieSceneSubAssemblySection>(this, NAME_None, RF_Transactional)
```

<a id="sym-859218"></a>

## UMovieSceneSubAssemblyTrack::IsSubsequenceTrack

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyTools/Private/MovieSceneSubAssemblyTrack.cpp, строка 19 · function

```
bool UMovieSceneSubAssemblyTrack::IsSubsequenceTrack() const
```

Результат определяет оператор == для левого операнда TrackType и правого операнда ESubAssemblyTrackType::SubsequenceTrack.

AST · строки 19–22

```
21 Возвращает TrackType == ESubAssemblyTrackType::SubsequenceTrack
```

<a id="sym-859219"></a>

## UMovieSceneSubAssemblyTrack::IsCinematicShotTrack

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyTools/Private/MovieSceneSubAssemblyTrack.cpp, строка 24 · function

```
bool UMovieSceneSubAssemblyTrack::IsCinematicShotTrack() const
```

Результат определяет оператор == для левого операнда TrackType и правого операнда ESubAssemblyTrackType::CinematicShotTrack.

AST · строки 24–27

```
26 Возвращает TrackType == ESubAssemblyTrackType::CinematicShotTrack
```

<a id="sym-859220"></a>

## UMovieSceneSubAssemblyTrack::GetDefaultDisplayName

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyTools/Private/MovieSceneSubAssemblyTrack.cpp, строка 30 · function

```
FText UMovieSceneSubAssemblyTrack::GetDefaultDisplayName() const
```

AST · строки 30–33

```
32 Возвращает IsSubsequenceTrack() ? LOCTEXT("SubsequenceTrackName", "Subsequences") : LOCTEXT("ShotTrackName", "Shots")
```

<a id="sym-859221"></a>

## UMovieSceneSubAssemblyTrack::GetTrackIconBrush

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyTools/Private/MovieSceneSubAssemblyTrack.cpp, строка 35 · function

```
FName UMovieSceneSubAssemblyTrack::GetTrackIconBrush() const
```

AST · строки 35–38

```
37 Возвращает IsSubsequenceTrack() ? TEXT("Sequencer.Tracks.Sub") : TEXT("Sequencer.Tracks.CinematicShot")
```

<a id="sym-859222"></a>

## DECLARE_MULTICAST_DELEGATE_TwoParams

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyTools/Public/CineAssembly.h, строка 17 · prototype

```
DECLARE_MULTICAST_DELEGATE_TwoParams(FOnCineAssemblyMetadataChanged,UCineAssembly *,const FString &)
```

Явное объявление · строки 17–17

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnCineAssemblyMetadataChanged,UCineAssembly *,const FString &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:58  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type, Param2Type))
```

<a id="sym-859223"></a>

## UCineAssembly::UCineAssembly

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyTools/Public/CineAssembly.h, строка 69 · prototype

```
UCineAssembly::UCineAssembly()
```

[Разбор связанной реализации](symbols-0860.md#sym-859071)

<a id="sym-859224"></a>

## UCineAssembly::IsCompatibleAsSubSequence

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyTools/Public/CineAssembly.h, строка 74 · prototype

```
bool UCineAssembly::IsCompatibleAsSubSequence(const UMovieSceneSequence & ParentSequence) const
```

[Разбор связанной реализации](symbols-0860.md#sym-859075)

Комментарий исходника

```
~ Begin UMovieSceneSequence Interface
```

<a id="sym-859225"></a>

## UCineAssembly::IsTrackSupportedImpl

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyTools/Public/CineAssembly.h, строка 79 · prototype

```
ETrackSupport UCineAssembly::IsTrackSupportedImpl(TSubclassOf<class UMovieSceneTrack> InTrackClass) const
```

[Разбор связанной реализации](symbols-0860.md#sym-859076)

<a id="sym-859226"></a>

## UCineAssembly::Initialize

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyTools/Public/CineAssembly.h, строка 82 · prototype

```
void UCineAssembly::Initialize()
```

[Разбор связанной реализации](symbols-0860.md#sym-859077)

<a id="sym-859227"></a>

## UCineAssembly::InitializeFromSchema

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyTools/Public/CineAssembly.h, строка 89 · prototype

```
void UCineAssembly::InitializeFromSchema(UCineAssemblySchema * InSchema,bool bDuplicateMovieScene=true)
```

[Разбор связанной реализации](symbols-0860.md#sym-859078)

Комментарий исходника

```
Set the Schema for this Assembly and initialize the MovieScene from the Schema's template sequence.
bDuplicateMovieScene determines whether the MovieScene of this Assembly is replaced with a duplicate of the MovieScene from the Schema's TemplateSequence
```

<a id="sym-859228"></a>

## UCineAssembly::InitializeFromTemplate

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyTools/Public/CineAssembly.h, строка 95 · prototype

```
void UCineAssembly::InitializeFromTemplate(ULevelSequence * Template,bool bDuplicateMovieScene=true)
```

[Разбор связанной реализации](symbols-0860.md#sym-859080)

Комментарий исходника

```
Given a ULevelSequence as a template, initialize this assembly from it.
bDuplicateMovieScene determines whether the MovieScene of this Assembly is replaced with a duplicate of the MovieScene on the input Template LevelSequence
```

<a id="sym-859229"></a>

## UCineAssembly::GetAssetRegistryTags

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyTools/Public/CineAssembly.h, строка 98 · prototype

```
void UCineAssembly::GetAssetRegistryTags(FAssetRegistryTagsContext Context) const
```

[Разбор связанной реализации](symbols-0860.md#sym-859099)

Комментарий исходника

```
~ Begin UObject Interface
```

<a id="sym-859230"></a>

## UCineAssembly::PostInitProperties

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyTools/Public/CineAssembly.h, строка 99 · prototype

```
void UCineAssembly::PostInitProperties()
```

[Разбор связанной реализации](symbols-0860.md#sym-859072)

<a id="sym-859231"></a>

## UCineAssembly::PostDuplicate

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyTools/Public/CineAssembly.h, строка 100 · prototype

```
void UCineAssembly::PostDuplicate(bool bDuplicateForPIE)
```

[Разбор связанной реализации](symbols-0860.md#sym-859073)

<a id="sym-859232"></a>

## UCineAssembly::PostLoad

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyTools/Public/CineAssembly.h, строка 101 · prototype

```
void UCineAssembly::PostLoad()
```

[Разбор связанной реализации](symbols-0860.md#sym-859074)

<a id="sym-859233"></a>

## UCineAssembly::GetAssetRegistryTagMetadata

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyTools/Public/CineAssembly.h, строка 104 · prototype

```
void UCineAssembly::GetAssetRegistryTagMetadata(TMap<FName,FAssetRegistryTagMetadata> & OutMetadata) const
```

[Разбор связанной реализации](symbols-0860.md#sym-859100)

<a id="sym-859234"></a>

## UCineAssembly::PostEditChangeProperty

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyTools/Public/CineAssembly.h, строка 105 · prototype

```
void UCineAssembly::PostEditChangeProperty(struct FPropertyChangedEvent & PropertyChangedEvent)
```

[Разбор связанной реализации](symbols-0860.md#sym-859101)

<a id="sym-859235"></a>

## UCineAssembly::Serialize

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyTools/Public/CineAssembly.h, строка 108 · prototype

```
void UCineAssembly::Serialize(FArchive & Ar)
```

[Разбор связанной реализации](symbols-0860.md#sym-859102)

<a id="sym-859236"></a>

## UCineAssembly::GetAssemblyGuid

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyTools/Public/CineAssembly.h, строка 112 · prototype

```
FGuid UCineAssembly::GetAssemblyGuid() const
```

[Разбор связанной реализации](symbols-0860.md#sym-859081)

Комментарий исходника

```
Get the unique ID of this assembly
```

<a id="sym-859237"></a>

## UCineAssembly::GetSchema

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyTools/Public/CineAssembly.h, строка 116 · prototype

```
const UCineAssemblySchema * UCineAssembly::GetSchema() const
```

[Разбор связанной реализации](symbols-0860.md#sym-859082)

Комментарий исходника

```
Get the base schema for this assembly
```

<a id="sym-859238"></a>

## UCineAssembly::SetSchema

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyTools/Public/CineAssembly.h, строка 119 · prototype

```
void UCineAssembly::SetSchema(UCineAssemblySchema * InSchema)
```

[Разбор связанной реализации](symbols-0860.md#sym-859083)

Комментарий исходника

```
Set the base schema for this assembly, only if one is not already set
```

<a id="sym-859239"></a>

## UCineAssembly::CreateSubAssemblies

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyTools/Public/CineAssembly.h, строка 124 · prototype

```
void UCineAssembly::CreateSubAssemblies()
```

[Разбор связанной реализации](symbols-0860.md#sym-859085)

Комментарий исходника

```
Creates one or more subsequence assets, parented to this assembly, based on the schema
```

<a id="sym-859240"></a>

## UCineAssembly::CreateSubFolders

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyTools/Public/CineAssembly.h, строка 128 · prototype

```
void UCineAssembly::CreateSubFolders()
```

[Разбор связанной реализации](symbols-0860.md#sym-859086)

Комментарий исходника

```
Creates the content folders specified by the schema
```

<a id="sym-859241"></a>

## UCineAssembly::ResolveMovieSceneTokens

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyTools/Public/CineAssembly.h, строка 131 · prototype

```
void UCineAssembly::ResolveMovieSceneTokens()
```

[Разбор связанной реализации](symbols-0860.md#sym-859097)

Комментарий исходника

```
Resolve any tokens in the names of this Assembly's MovieScene folders and tracks
```

<a id="sym-859242"></a>

## UCineAssembly::GetLevel

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyTools/Public/CineAssembly.h, строка 136 · prototype

```
TSoftObjectPtr<UWorld> UCineAssembly::GetLevel()
```

[Разбор связанной реализации](symbols-0860.md#sym-859103)

Комментарий исходника

```
Get the target level associated with this assembly
```

<a id="sym-859243"></a>

## UCineAssembly::SetLevel

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyTools/Public/CineAssembly.h, строка 140 · prototype

```
void UCineAssembly::SetLevel(TSoftObjectPtr<UWorld> InLevel)
```

[Разбор связанной реализации](symbols-0860.md#sym-859104)

Комментарий исходника

```
Set the target level associated with this assembly
```

<a id="sym-859244"></a>

## UCineAssembly::GetNoteText

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyTools/Public/CineAssembly.h, строка 144 · prototype

```
FString UCineAssembly::GetNoteText()
```

[Разбор связанной реализации](symbols-0860.md#sym-859105)

Комментарий исходника

```
Get the note text associated with this assembly
```

<a id="sym-859245"></a>

## UCineAssembly::SetNoteText

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyTools/Public/CineAssembly.h, строка 148 · prototype

```
void UCineAssembly::SetNoteText(FString InNote)
```

[Разбор связанной реализации](symbols-0860.md#sym-859106)

Комментарий исходника

```
Set the note text associated with this assembly
```

<a id="sym-859246"></a>

## UCineAssembly::AppendToNoteText

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyTools/Public/CineAssembly.h, строка 152 · prototype

```
void UCineAssembly::AppendToNoteText(FString InNote)
```

[Разбор связанной реализации](symbols-0860.md#sym-859107)

Комментарий исходника

```
Append to the note text associated with this assembly
```

<a id="sym-859247"></a>

## UCineAssembly::GetProductionID

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyTools/Public/CineAssembly.h, строка 156 · prototype

```
FGuid UCineAssembly::GetProductionID()
```

[Разбор связанной реализации](symbols-0860.md#sym-859108)

Комментарий исходника

```
Get the production ID associated with this assembly
```

<a id="sym-859248"></a>

## UCineAssembly::GetProductionName

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyTools/Public/CineAssembly.h, строка 160 · prototype

```
FString UCineAssembly::GetProductionName()
```

[Разбор связанной реализации](symbols-0860.md#sym-859109)

Комментарий исходника

```
Get the production name associated with this assembly
```

<a id="sym-859249"></a>

## UCineAssembly::GetParentAssembly

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyTools/Public/CineAssembly.h, строка 164 · prototype

```
TSoftObjectPtr<UCineAssembly> UCineAssembly::GetParentAssembly()
```

[Разбор связанной реализации](symbols-0860.md#sym-859110)

Комментарий исходника

```
Get the parent assembly of this assembly
```

<a id="sym-859250"></a>

## UCineAssembly::SetParentAssembly

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyTools/Public/CineAssembly.h, строка 168 · prototype

```
void UCineAssembly::SetParentAssembly(TSoftObjectPtr<UCineAssembly> InParent)
```

[Разбор связанной реализации](symbols-0860.md#sym-859111)

Комментарий исходника

```
Set the parent assembly of this assembly
```

<a id="sym-859251"></a>

## UCineAssembly::GetLabel

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyTools/Public/CineAssembly.h, строка 172 · prototype

```
FName UCineAssembly::GetLabel() const
```

[Разбор связанной реализации](symbols-0860.md#sym-859112)

Комментарий исходника

```
Get the semantic label for this assembly
```

<a id="sym-859252"></a>

## UCineAssembly::SetLabel

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyTools/Public/CineAssembly.h, строка 176 · prototype

```
void UCineAssembly::SetLabel(FName InLabel)
```

[Разбор связанной реализации](symbols-0860.md#sym-859113)

Комментарий исходника

```
Set the semantic label for this assembly
```

<a id="sym-859253"></a>

## UCineAssembly::GetSubAssemblies

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyTools/Public/CineAssembly.h, строка 180 · prototype

```
TArray<UCineAssembly * > UCineAssembly::GetSubAssemblies() const
```

[Разбор связанной реализации](symbols-0860.md#sym-859114)

Комментарий исходника

```
Get the direct child SubAssemblies of this assembly
```

<a id="sym-859254"></a>

## UCineAssembly::GetAssociatedAssets

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyTools/Public/CineAssembly.h, строка 184 · prototype

```
TArray<TSoftObjectPtr<UObject>> UCineAssembly::GetAssociatedAssets() const
```

[Разбор связанной реализации](symbols-0860.md#sym-859115)

Комментарий исходника

```
Get the list of Associated Assets configured on this assembly
```

<a id="sym-859255"></a>

## UCineAssembly::FindSubAssembliesByLabel

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyTools/Public/CineAssembly.h, строка 188 · prototype

```
TArray<UCineAssembly * > UCineAssembly::FindSubAssembliesByLabel(FName InLabel) const
```

[Разбор связанной реализации](symbols-0860.md#sym-859116)

Комментарий исходника

```
Get the direct child SubAssemblies of this assembly whose Label matches the input
```

<a id="sym-859256"></a>

## UCineAssembly::FindAssociatedAssetsByLabel

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyTools/Public/CineAssembly.h, строка 192 · prototype

```
TArray<TSoftObjectPtr<UObject>> UCineAssembly::FindAssociatedAssetsByLabel(FName InLabel) const
```

[Разбор связанной реализации](symbols-0860.md#sym-859117)

Комментарий исходника

```
Get the list of Associated Assets configured on this assembly whose Label matches the input
```

<a id="sym-859257"></a>

## UCineAssembly::GetAuthor

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyTools/Public/CineAssembly.h, строка 197 · prototype

```
FString UCineAssembly::GetAuthor() const
```

[Разбор связанной реализации](symbols-0860.md#sym-859118)

Комментарий исходника

```
Gets the author of this assembly
```

<a id="sym-859258"></a>

## UCineAssembly::SetAuthor

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyTools/Public/CineAssembly.h, строка 201 · prototype

```
void UCineAssembly::SetAuthor(const FString & InAuthor)
```

[Разбор связанной реализации](symbols-0860.md#sym-859119)

Комментарий исходника

```
Set the author of this assembly
```

<a id="sym-859259"></a>

## UCineAssembly::GetCreatedString

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyTools/Public/CineAssembly.h, строка 205 · prototype

```
FString UCineAssembly::GetCreatedString() const
```

[Разбор связанной реализации](symbols-0860.md#sym-859120)

Комментарий исходника

```
Gets the created date-time of this assembly as a localtime formatted string.
```

<a id="sym-859260"></a>

## UCineAssembly::GetDateCreatedString

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyTools/Public/CineAssembly.h, строка 209 · prototype

```
FString UCineAssembly::GetDateCreatedString() const
```

[Разбор связанной реализации](symbols-0860.md#sym-859121)

Комментарий исходника

```
Gets the date this assembly was created as a YYYY-MM-DD string.
```

<a id="sym-859261"></a>

## UCineAssembly::GetTimeCreatedString

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyTools/Public/CineAssembly.h, строка 213 · prototype

```
FString UCineAssembly::GetTimeCreatedString() const
```

[Разбор связанной реализации](symbols-0860.md#sym-859122)

Комментарий исходника

```
Gets the 24-hour time of day this assembly was created as a HH:MM:SS string.
```

<a id="sym-859262"></a>

## UCineAssembly::GetFullMetadataString

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyTools/Public/CineAssembly.h, строка 218 · prototype

```
FString UCineAssembly::GetFullMetadataString() const
```

[Разбор связанной реализации](symbols-0860.md#sym-859123)

Комментарий исходника

```
Get all of the metadata for this assembly as a formatted JSON string
```

<a id="sym-859263"></a>

## UCineAssembly::GetMetadataKeys

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyTools/Public/CineAssembly.h, строка 221 · prototype

```
TArray<FString> UCineAssembly::GetMetadataKeys() const
```

[Разбор связанной реализации](symbols-0860.md#sym-859124)

Комментарий исходника

```
Get all of the metadata keys for this assembly
```

<a id="sym-859264"></a>

## UCineAssembly::SetMetadataAsString

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyTools/Public/CineAssembly.h, строка 225 · prototype

```
void UCineAssembly::SetMetadataAsString(FString InKey,FString InValue)
```

[Разбор связанной реализации](symbols-0860.md#sym-859125)

Комментарий исходника

```
Add a string as metadata to this assembly
```

<a id="sym-859265"></a>

## UCineAssembly::SetMetadataAsTokenString

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyTools/Public/CineAssembly.h, строка 229 · prototype

```
void UCineAssembly::SetMetadataAsTokenString(FString InKey,FTemplateString InValue)
```

[Разбор связанной реализации](symbols-0860.md#sym-859126)

Комментарий исходника

```
Add a tokenized string as metadata to this assembly
```

<a id="sym-859266"></a>

## UCineAssembly::SetMetadataAsBool

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyTools/Public/CineAssembly.h, строка 233 · prototype

```
void UCineAssembly::SetMetadataAsBool(FString InKey,bool InValue)
```

[Разбор связанной реализации](symbols-0860.md#sym-859127)

Комментарий исходника

```
Add a boolean as metadata to this assembly
```

<a id="sym-859267"></a>

## UCineAssembly::SetMetadataAsInteger

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyTools/Public/CineAssembly.h, строка 237 · prototype

```
void UCineAssembly::SetMetadataAsInteger(FString InKey,int32 InValue)
```

[Разбор связанной реализации](symbols-0860.md#sym-859128)

Комментарий исходника

```
Add an integer as metadata to this assembly
```

<a id="sym-859268"></a>

## UCineAssembly::SetMetadataAsFloat

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyTools/Public/CineAssembly.h, строка 241 · prototype

```
void UCineAssembly::SetMetadataAsFloat(FString InKey,float InValue)
```

[Разбор связанной реализации](symbols-0860.md#sym-859129)

Комментарий исходника

```
Add a floating point number as metadata to this assembly
```

<a id="sym-859269"></a>

## UCineAssembly::GetMetadataAsString

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyTools/Public/CineAssembly.h, строка 245 · prototype

```
bool UCineAssembly::GetMetadataAsString(FString InKey,FString & OutValue) const
```

[Разбор связанной реализации](symbols-0860.md#sym-859130)

Комментарий исходника

```
Get the metadata value for the input key as a string (if it exists)
```

<a id="sym-859270"></a>

## UCineAssembly::GetMetadataAsTokenString

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyTools/Public/CineAssembly.h, строка 249 · prototype

```
bool UCineAssembly::GetMetadataAsTokenString(FString InKey,FTemplateString & OutValue) const
```

[Разбор связанной реализации](symbols-0860.md#sym-859131)

Комментарий исходника

```
Get the metadata value for the input key as a token string (if it exists)
```

<a id="sym-859271"></a>

## UCineAssembly::GetMetadataAsBool

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyTools/Public/CineAssembly.h, строка 253 · prototype

```
bool UCineAssembly::GetMetadataAsBool(FString InKey,bool & OutValue) const
```

[Разбор связанной реализации](symbols-0860.md#sym-859132)

Комментарий исходника

```
Get the metadata value for the input key as a boolean (if it exists)
```

<a id="sym-859272"></a>

## UCineAssembly::GetMetadataAsInteger

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyTools/Public/CineAssembly.h, строка 257 · prototype

```
bool UCineAssembly::GetMetadataAsInteger(FString InKey,int32 & OutValue) const
```

[Разбор связанной реализации](symbols-0860.md#sym-859133)

Комментарий исходника

```
Get the metadata value for the input key as an integer (if it exists)
```

<a id="sym-859273"></a>

## UCineAssembly::GetMetadataAsFloat

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyTools/Public/CineAssembly.h, строка 261 · prototype

```
bool UCineAssembly::GetMetadataAsFloat(FString InKey,float & OutValue) const
```

[Разбор связанной реализации](symbols-0860.md#sym-859134)

Комментарий исходника

```
Get the metadata value for the input key as a floating-point number (if it exists)
```

<a id="sym-859274"></a>

## UCineAssembly::ApplyMetadata

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyTools/Public/CineAssembly.h, строка 269 · prototype

```
void UCineAssembly::ApplyMetadata(const TMap<FString,FString> & InMetadata)
```

[Разбор связанной реализации](symbols-0860.md#sym-859135)

Комментарий исходника

```
Apply a map of metadata key-value pairs to this assembly.
Keys matching the schema's AssemblyMetadata are applied with type-awareness based on each field's defined type.
Keys not found in the schema are stored as InstanceMetadata.
```

<a id="sym-859275"></a>

## UCineAssembly::AddMetadataNamingToken

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyTools/Public/CineAssembly.h, строка 272 · prototype

```
void UCineAssembly::AddMetadataNamingToken(const FString & InKey)
```

[Разбор связанной реализации](symbols-0860.md#sym-859138)

Комментарий исходника

```
Adds a new metadata key to the list of supported naming tokens for assemblies
```

<a id="sym-859276"></a>

## UCineAssembly::GetAssetPathAndRootFolder

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyTools/Public/CineAssembly.h, строка 275 · prototype

```
void UCineAssembly::GetAssetPathAndRootFolder(FString & OutAssetPath,FString & OutRootFolder)
```

[Разбор связанной реализации](symbols-0860.md#sym-859139)

Комментарий исходника

```
Returns the asset path and its root folder (which might be different if the schema defines a default assembly path)
```

<a id="sym-859277"></a>

## UCineAssembly::RemoveAssociatedAsset

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyTools/Public/CineAssembly.h, строка 278 · prototype

```
void UCineAssembly::RemoveAssociatedAsset(const FGuid & InAssetID)
```

[Разбор связанной реализации](symbols-0860.md#sym-859088)

Комментарий исходника

```
Removes an associated asset by its AssetID, and cleans up any MetadataLinks that referenced it
```

<a id="sym-859278"></a>

## UCineAssembly::FindSubAssembly

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyTools/Public/CineAssembly.h, строка 281 · prototype

```
UCineAssembly * UCineAssembly::FindSubAssembly(const FGuid & InAssemblyID) const
```

[Разбор связанной реализации](symbols-0860.md#sym-859090)

Комментарий исходника

```
Finds a managed SubAssembly whose AssemblyGuid matches the input ID. Returns nullptr if not found.
```

<a id="sym-859279"></a>

## UCineAssembly::ValidateMetadataLinks

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyTools/Public/CineAssembly.h, строка 284 · prototype

```
void UCineAssembly::ValidateMetadataLinks()
```

[Разбор связанной реализации](symbols-0860.md#sym-859091)

Комментарий исходника

```
Removes stale entries from MetadataLinks whose keys or values no longer match any metadata field, associated asset, or SubAssembly section
```

<a id="sym-859280"></a>

## UCineAssembly::DuplicateManagedSubAssemblies

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyTools/Public/CineAssembly.h, строка 287 · prototype

```
void UCineAssembly::DuplicateManagedSubAssemblies()
```

[Разбор связанной реализации](symbols-0860.md#sym-859093)

Комментарий исходника

```
Recursively duplicates all managed SubAssemblies, replacing each with a new transient copy
```

<a id="sym-859281"></a>

## UCineAssembly::ConvertSubAssemblyTracks

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyTools/Public/CineAssembly.h, строка 293 · prototype

```
void UCineAssembly::ConvertSubAssemblyTracks()
```

[Разбор связанной реализации](symbols-0860.md#sym-859094)

Комментарий исходника

```
Convert all SubAssembly Tracks found in this Assembly's MovieScene into SubTracks and CinematicShotTracks.
A new transient SubAssembly will be created for every template SubAssembly Section that is found.
```

<a id="sym-859282"></a>

## UCineAssembly::ChangeSchema

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyTools/Public/CineAssembly.h, строка 297 · prototype

```
void UCineAssembly::ChangeSchema(UCineAssemblySchema * InSchema)
```

[Разбор связанной реализации](symbols-0860.md#sym-859084)

Комментарий исходника

```
Sets the base schema for this assembly and re-initializes the metadata inherited from the schema
```

<a id="sym-859283"></a>

## UCineAssembly::InitializeFromSchemaInternal

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyTools/Public/CineAssembly.h, строка 304 · prototype

```
void UCineAssembly::InitializeFromSchemaInternal(UCineAssemblySchema * InSchema,TSet<const UCineAssemblySchema * > & SchemaAncestors,bool bDuplicateMovieScene=true)
```

[Разбор связанной реализации](symbols-0860.md#sym-859079)

Комментарий исходника

```
Set the Schema for this Assembly and initialize the MovieScene from the Schema's template sequence.
If that template sequence had SubAssemblies with template schemas, this will be recursive.
Tracks the visited schemas it has seen so far as it goes to detect cycles (A->A, A->B->A) so it can avoid infinite recursion.
```

<a id="sym-859284"></a>

## UCineAssembly::ConvertSubAssemblyTracksInternal

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyTools/Public/CineAssembly.h, строка 311 · prototype

```
void UCineAssembly::ConvertSubAssemblyTracksInternal(TSet<const UCineAssemblySchema * > & SchemaAncestors)
```

[Разбор связанной реализации](symbols-0860.md#sym-859095)

Комментарий исходника

```
Convert all SubAssembly Tracks found in this Assembly's MovieScene into SubTracks and CinematicShotTracks.
A new transient SubAssembly will be created for every template SubAssembly Section that is found.
Tracks the visited schemas it has seen so far as it goes to detect cycles (A->A, A->B->A) so it can avoid infinite recursion.
```

<a id="sym-859285"></a>

## UCineAssembly::RenameSubAssemblies

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyTools/Public/CineAssembly.h, строка 314 · prototype

```
void UCineAssembly::RenameSubAssemblies()
```

[Разбор связанной реализации](symbols-0860.md#sym-859096)

Комментарий исходника

```
Assigns meaningful, semantic names to the managed transient SubAssemblies using each SubAssembly's label
```

<a id="sym-859286"></a>

## UCineAssembly::CreateSubAssemblyFromTemplate

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyTools/Public/CineAssembly.h, строка 317 · prototype

```
UCineAssembly * UCineAssembly::CreateSubAssemblyFromTemplate(UObject * TemplateObject,TSet<const UCineAssemblySchema * > & SchemaAncestors)
```

[Разбор связанной реализации](symbols-0860.md#sym-859087)

Комментарий исходника

```
Creates a transient CineAssembly object using the input object as a template. Threads the visited schemas for cycle detection.
```

<a id="sym-859287"></a>

## UCineAssembly::UpdateInstanceMetadata

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyTools/Public/CineAssembly.h, строка 320 · prototype

```
void UCineAssembly::UpdateInstanceMetadata()
```

[Разбор связанной реализации](symbols-0860.md#sym-859136)

Комментарий исходника

```
Update the underlying json object whenever keys/values in the instance metadata map are added/removed/modified
```

<a id="sym-859288"></a>

## UCineAssembly::TryGetCreatedAsLocalTime

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyTools/Public/CineAssembly.h, строка 323 · prototype

```
TOptional<FDateTime> UCineAssembly::TryGetCreatedAsLocalTime() const
```

[Разбор связанной реализации](symbols-0860.md#sym-859137)

Комментарий исходника

```
Get the created FDateTime in local time. If no metadata found, returns an unset optional.
```

<a id="sym-859289"></a>

## UCineAssembly::GetAllMovieSceneFoldersRecursive

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyTools/Public/CineAssembly.h, строка 327 · prototype

```
void UCineAssembly::GetAllMovieSceneFoldersRecursive(UMovieSceneFolder * RootFolder,TArray<UMovieSceneFolder * > & OutFolders)
```

[Разбор связанной реализации](symbols-0860.md#sym-859098)

Комментарий исходника

```
Recursively gather the movie scene folders within a root folder
```

<a id="sym-859290"></a>

## UCineAssembly::OnAssemblyMetadataChanged

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyTools/Public/CineAssembly.h, строка 415 · prototype

```
FOnCineAssemblyMetadataChanged & UCineAssembly::OnAssemblyMetadataChanged()
```

[Разбор связанной реализации](symbols-0860.md#sym-859067)

Комментарий исходника

```
Native multicast event fired after a metadata field is added or updated on a CineAssembly.
```

<a id="sym-859291"></a>

## UCineAssemblyNamingTokens::OnCreateDefaultTokens

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyTools/Public/CineAssemblyNamingTokens.h, строка 29 · prototype

```
void UCineAssemblyNamingTokens::OnCreateDefaultTokens(TArray<FNamingTokenData> & Tokens)
```

[Разбор связанной реализации](symbols-0860.md#sym-859142)

Комментарий исходника

```
~Begin UNamingTokens
```

<a id="sym-859292"></a>

## UCineAssemblyNamingTokens::OnPreEvaluate_Implementation

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyTools/Public/CineAssemblyNamingTokens.h, строка 30 · prototype

```
void UCineAssemblyNamingTokens::OnPreEvaluate_Implementation(const FNamingTokensEvaluationData & InEvaluationData)
```

[Разбор связанной реализации](symbols-0860.md#sym-859161)

<a id="sym-859293"></a>

## UCineAssemblyNamingTokens::OnPostEvaluate_Implementation

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyTools/Public/CineAssemblyNamingTokens.h, строка 31 · prototype

```
void UCineAssemblyNamingTokens::OnPostEvaluate_Implementation()
```

[Разбор связанной реализации](symbols-0860.md#sym-859162)

<a id="sym-859294"></a>

## UCineAssemblyNamingTokens::UCineAssemblyNamingTokens

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyTools/Public/CineAssemblyNamingTokens.h, строка 36 · prototype

```
UCineAssemblyNamingTokens::UCineAssemblyNamingTokens()
```

[Разбор связанной реализации](symbols-0860.md#sym-859141)

<a id="sym-859295"></a>

## UCineAssemblyNamingTokens::GetResolvedText

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyTools/Public/CineAssemblyNamingTokens.h, строка 41 · prototype

```
FText UCineAssemblyNamingTokens::GetResolvedText(const FString & InStringToEvaluate,UCineAssembly * InAssembly)
```

[Разбор связанной реализации](symbols-0860.md#sym-859140)

Комментарий исходника

```
Utility function that will evaluate the input string with the naming tokens subsystem and return the result evaluated text using the input assembly
```

<a id="sym-859296"></a>

## UCineAssemblyNamingTokens::AddMetadataToken

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyTools/Public/CineAssemblyNamingTokens.h, строка 44 · prototype

```
void UCineAssemblyNamingTokens::AddMetadataToken(const FString & InTokenKey)
```

[Разбор связанной реализации](symbols-0860.md#sym-859163)

Комментарий исходника

```
Adds a metadata token with the same name as the input key which will return the result of value of that metadata if found in the Cine Assembly
```

<a id="sym-859297"></a>

## UCineAssemblyNamingTokens::ExecuteTokenFunc

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyTools/Public/CineAssemblyNamingTokens.h, строка 48 · prototype

```
FText UCineAssemblyNamingTokens::ExecuteTokenFunc(TFunction<FText (TWeakObjectPtr<UCineAssembly>)> TokenFunc)
```

[Разбор связанной реализации](symbols-0860.md#sym-859166)

Комментарий исходника

```
Runs the input Token evaluation function, which takes a Cine Assembly as input and outputs FText
```

<a id="sym-859298"></a>

## UCineAssemblySchema::UCineAssemblySchema

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyTools/Public/CineAssemblySchema.h, строка 64 · prototype

```
UCineAssemblySchema::UCineAssemblySchema()
```

[Разбор связанной реализации](symbols-0860.md#sym-859167)

<a id="sym-859299"></a>

## UCineAssemblySchema::Serialize

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyTools/Public/CineAssemblySchema.h, строка 67 · prototype

```
void UCineAssemblySchema::Serialize(FArchive & Ar)
```

[Разбор связанной реализации](symbols-0860.md#sym-859169)

Комментарий исходника

```
~ Begin UObject overrides
```

<a id="sym-859300"></a>

## UCineAssemblySchema::PostInitProperties

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyTools/Public/CineAssemblySchema.h, строка 68 · prototype

```
void UCineAssemblySchema::PostInitProperties()
```

[Разбор связанной реализации](symbols-0860.md#sym-859170)

<a id="sym-859301"></a>

## UCineAssemblySchema::PostDuplicate

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyTools/Public/CineAssemblySchema.h, строка 69 · prototype

```
void UCineAssemblySchema::PostDuplicate(bool bDuplicateForPIE)
```

[Разбор связанной реализации](symbols-0860.md#sym-859171)

<a id="sym-859302"></a>

## UCineAssemblySchema::PostLoad

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyTools/Public/CineAssemblySchema.h, строка 70 · prototype

```
void UCineAssemblySchema::PostLoad()
```

[Разбор связанной реализации](symbols-0860.md#sym-859172)

<a id="sym-859303"></a>

## UCineAssemblySchema::GetAssetRegistryTags

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyTools/Public/CineAssemblySchema.h, строка 71 · prototype

```
void UCineAssemblySchema::GetAssetRegistryTags(FAssetRegistryTagsContext Context) const
```

[Разбор связанной реализации](symbols-0860.md#sym-859174)

<a id="sym-859304"></a>

## UCineAssemblySchema::GetSchemaGuid

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyTools/Public/CineAssemblySchema.h, строка 75 · prototype

```
FGuid UCineAssemblySchema::GetSchemaGuid() const
```

[Разбор связанной реализации](symbols-0860.md#sym-859168)

Комментарий исходника

```
Get the unique ID of this schema
```

<a id="sym-859305"></a>

## UCineAssemblySchema::GetDefaultAssemblyName

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyTools/Public/CineAssemblySchema.h, строка 78 · prototype

```
FString UCineAssemblySchema::GetDefaultAssemblyName() const
```

[Разбор связанной реализации](symbols-0860.md#sym-859175)

Комментарий исходника

```
Get the default name for a new Assembly made from this schema
```

<a id="sym-859306"></a>

## UCineAssemblySchema::GetDefaultAssemblyPath

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyTools/Public/CineAssemblySchema.h, строка 82 · prototype

```
FString UCineAssemblySchema::GetDefaultAssemblyPath() const
```

[Разбор связанной реализации](symbols-0860.md#sym-859176)

Комментарий исходника

```
Get the default path (relative to the content root) for assemblies created from this schema
```

<a id="sym-859307"></a>

## UCineAssemblySchema::SetDefaultAssemblyPath

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyTools/Public/CineAssemblySchema.h, строка 86 · prototype

```
void UCineAssemblySchema::SetDefaultAssemblyPath(const FString & InPath)
```

[Разбор связанной реализации](symbols-0860.md#sym-859177)

Комментарий исходника

```
Set the default path (relative to the content root) for assemblies created from this schema
```

<a id="sym-859308"></a>

## UCineAssemblySchema::GetDefaultLevel

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyTools/Public/CineAssemblySchema.h, строка 90 · prototype

```
TSoftObjectPtr<UWorld> UCineAssemblySchema::GetDefaultLevel() const
```

[Разбор связанной реализации](symbols-0860.md#sym-859178)

Комментарий исходника

```
Get the default level for assemblies created from this schema
```

<a id="sym-859309"></a>

## UCineAssemblySchema::SetDefaultLevel

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyTools/Public/CineAssemblySchema.h, строка 94 · prototype

```
void UCineAssemblySchema::SetDefaultLevel(TSoftObjectPtr<UWorld> InLevel)
```

[Разбор связанной реализации](symbols-0860.md#sym-859179)

Комментарий исходника

```
Set the default level for assemblies created from this schema
```

<a id="sym-859310"></a>

## UCineAssemblySchema::ClearDefaultLevel

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyTools/Public/CineAssemblySchema.h, строка 98 · prototype

```
void UCineAssemblySchema::ClearDefaultLevel()
```

[Разбор связанной реализации](symbols-0860.md#sym-859180)

Комментарий исходника

```
Clear the default level for assemblies created from this schema
```

<a id="sym-859311"></a>

## UCineAssemblySchema::GetDefaultFolders

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyTools/Public/CineAssemblySchema.h, строка 102 · prototype

```
TArray<FString> UCineAssemblySchema::GetDefaultFolders() const
```

[Разбор связанной реализации](symbols-0860.md#sym-859181)

Комментарий исходника

```
Get the list of default folder paths that will be created for assemblies made from this schema
```

<a id="sym-859312"></a>

## UCineAssemblySchema::AddDefaultFolder

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyTools/Public/CineAssemblySchema.h, строка 109 · prototype

```
void UCineAssemblySchema::AddDefaultFolder(const FString & FolderPath)
```

[Разбор связанной реализации](symbols-0860.md#sym-859183)

Комментарий исходника

```
Add a default folder path that will be created for assemblies made from this schema.
Also adds all intermediate parent paths (e.g. adding "A/B/C" will add "A", "A/B", and "A/B/C").
```

<a id="sym-859313"></a>

## UCineAssemblySchema::RemoveDefaultFolder

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyTools/Public/CineAssemblySchema.h, строка 113 · prototype

```
bool UCineAssemblySchema::RemoveDefaultFolder(const FString & FolderPath)
```

[Разбор связанной реализации](symbols-0860.md#sym-859184)

Комментарий исходника

```
Remove a default folder path and all of its descendant folder paths. Returns true if any folders were found and removed.
```

<a id="sym-859314"></a>

## UCineAssemblySchema::SupportsRename

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyTools/Public/CineAssemblySchema.h, строка 116 · prototype

```
bool UCineAssemblySchema::SupportsRename() const
```

[Разбор связанной реализации](symbols-0860.md#sym-859186)

Комментарий исходника

```
Whether or not this schema can be renamed
```

<a id="sym-859315"></a>

## UCineAssemblySchema::RenameAsset

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyTools/Public/CineAssemblySchema.h, строка 120 · prototype

```
void UCineAssemblySchema::RenameAsset(const FString & InNewName)
```

[Разбор связанной реализации](symbols-0860.md#sym-859187)

Комментарий исходника

```
Renames the underlying schema asset
```

<a id="sym-859316"></a>

## UCineAssemblySchema::GetAssemblyPropertyMetadata

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyTools/Public/CineAssemblySchema.h, строка 124 · prototype

```
const TArray<FAssemblyMetadataDesc> & UCineAssemblySchema::GetAssemblyPropertyMetadata() const
```

[Разбор связанной реализации](symbols-0860.md#sym-859188)

Комментарий исходника

```
Returns the list of metadata descriptors for linkable assembly properties
```

<a id="sym-859317"></a>

## UCineAssemblySchema::FindMetadataDesc

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyTools/Public/CineAssemblySchema.h, строка 127 · prototype

```
const FAssemblyMetadataDesc * UCineAssemblySchema::FindMetadataDesc(const FString & InMetadataKey) const
```

[Разбор связанной реализации](symbols-0860.md#sym-859189)

Комментарий исходника

```
Finds the metadata desc matching the input key, searching AssemblyMetadata and AssemblyPropertyMetadata
```

<a id="sym-859318"></a>

## UCineAssemblySchema::ForEachMetadataDesc

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyTools/Public/CineAssemblySchema.h, строка 130 · prototype

```
void UCineAssemblySchema::ForEachMetadataDesc(TFunctionRef<bool (const FAssemblyMetadataDesc &)> Visitor) const
```

[Разбор связанной реализации](symbols-0860.md#sym-859190)

Комментарий исходника

```
Iterates over each metadata desc in AssemblyMetadata and AssemblyPropertyMetadata
```

<a id="sym-859319"></a>

## UCineAssemblySchema::MakeUniqueAssemblyLabel

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyTools/Public/CineAssemblySchema.h, строка 136 · prototype

```
FName UCineAssemblySchema::MakeUniqueAssemblyLabel(const FString & BaseName) const
```

[Разбор связанной реализации](symbols-0860.md#sym-859191)

Комментарий исходника

```
Returns a unique Label of the form "{BaseName}{N}" for a new SubAssembly template section in this schema's TemplateSequence.
Uniqueness is enforced against existing UMovieSceneSubAssemblySection labels in this schema's TemplateSequence.
```

<a id="sym-859320"></a>

## UCineAssemblySchema::MakeUniqueAssetLabel

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyTools/Public/CineAssemblySchema.h, строка 142 · prototype

```
FName UCineAssemblySchema::MakeUniqueAssetLabel(const FString & BaseName) const
```

[Разбор связанной реализации](symbols-0860.md#sym-859193)

Комментарий исходника

```
Returns a unique Label of the form "{BaseName}{N}" for a new Associated Asset in this schema's TemplateSequence.
Uniqueness is enforced against existing Associated Asset labels in this schema's TemplateSequence.
```

<a id="sym-859321"></a>

## UMovieSceneSubAssemblySection::UMovieSceneSubAssemblySection

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyTools/Public/MovieSceneSubAssemblySection.h, строка 31 · prototype

```
UMovieSceneSubAssemblySection::UMovieSceneSubAssemblySection(const FObjectInitializer & ObjectInitializer)
```

[Разбор связанной реализации](symbols-0860.md#sym-859198)

<a id="sym-859322"></a>

## UMovieSceneSubAssemblySection::PostInitProperties

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyTools/Public/MovieSceneSubAssemblySection.h, строка 34 · prototype

```
void UMovieSceneSubAssemblySection::PostInitProperties()
```

[Разбор связанной реализации](symbols-0860.md#sym-859199)

Комментарий исходника

```
~ Begin UObject interface
```

<a id="sym-859323"></a>

## UMovieSceneSubAssemblySection::PostDuplicate

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyTools/Public/MovieSceneSubAssemblySection.h, строка 35 · prototype

```
void UMovieSceneSubAssemblySection::PostDuplicate(bool bDuplicateForPIE)
```

[Разбор связанной реализации](symbols-0860.md#sym-859200)

<a id="sym-859324"></a>

## UMovieSceneSubAssemblySection::Serialize

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyTools/Public/MovieSceneSubAssemblySection.h, строка 36 · prototype

```
void UMovieSceneSubAssemblySection::Serialize(FArchive & Ar)
```

[Разбор связанной реализации](symbols-0860.md#sym-859201)

<a id="sym-859325"></a>

## UMovieSceneSubAssemblySection::PostEditChangeProperty

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyTools/Public/MovieSceneSubAssemblySection.h, строка 38 · prototype

```
void UMovieSceneSubAssemblySection::PostEditChangeProperty(FPropertyChangedEvent & PropertyChangedEvent)
```

[Разбор связанной реализации](symbols-0860.md#sym-859215)

<a id="sym-859326"></a>

## UMovieSceneSubAssemblySection::GetSectionID

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyTools/Public/MovieSceneSubAssemblySection.h, строка 43 · prototype

```
UE_API FGuid UMovieSceneSubAssemblySection::GetSectionID() const
```

[Разбор связанной реализации](symbols-0860.md#sym-859202)

Комментарий исходника

```
Get the unique identifier for this section
```

<a id="sym-859327"></a>

## UMovieSceneSubAssemblySection::GetTemplateSchema

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyTools/Public/MovieSceneSubAssemblySection.h, строка 46 · prototype

```
UE_API const UCineAssemblySchema * UMovieSceneSubAssemblySection::GetTemplateSchema() const
```

[Разбор связанной реализации](symbols-0860.md#sym-859203)

Комментарий исходника

```
Returns the schema associated with this section's template. Returns nullptr if no schema can be determined.
```

<a id="sym-859328"></a>

## UMovieSceneSubAssemblySection::IsReferenceSection

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyTools/Public/MovieSceneSubAssemblySection.h, строка 49 · prototype

```
UE_API bool UMovieSceneSubAssemblySection::IsReferenceSection() const
```

[Разбор связанной реализации](symbols-0860.md#sym-859204)

Комментарий исходника

```
Returns true if this section is used as a reference to an existing sequence
```

<a id="sym-859329"></a>

## UMovieSceneSubAssemblySection::IsTemplateSection

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyTools/Public/MovieSceneSubAssemblySection.h, строка 52 · prototype

```
UE_API bool UMovieSceneSubAssemblySection::IsTemplateSection() const
```

[Разбор связанной реализации](symbols-0860.md#sym-859205)

Комментарий исходника

```
Returns true if this section is used as a template to create a new sequence
```

<a id="sym-859330"></a>

## UMovieSceneSubAssemblySection::IsSubsequenceSection

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyTools/Public/MovieSceneSubAssemblySection.h, строка 55 · prototype

```
UE_API bool UMovieSceneSubAssemblySection::IsSubsequenceSection() const
```

[Разбор связанной реализации](symbols-0860.md#sym-859206)

Комментарий исходника

```
Returns true if this section is a placeholder for a UMovieSceneSubSection
```

<a id="sym-859331"></a>

## UMovieSceneSubAssemblySection::IsCinematicShotSection

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyTools/Public/MovieSceneSubAssemblySection.h, строка 58 · prototype

```
UE_API bool UMovieSceneSubAssemblySection::IsCinematicShotSection() const
```

[Разбор связанной реализации](symbols-0860.md#sym-859207)

Комментарий исходника

```
Returns true if this section is a placeholder for a UMovieSceneCinematicShotSection
```

<a id="sym-859332"></a>

## UMovieSceneSubAssemblySection::GetAssemblyTemplate

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyTools/Public/MovieSceneSubAssemblySection.h, строка 62 · prototype

```
UE_API UObject * UMovieSceneSubAssemblySection::GetAssemblyTemplate() const
```

[Разбор связанной реализации](symbols-0860.md#sym-859208)

Комментарий исходника

```
Returns the Assembly Template object
```

<a id="sym-859333"></a>

## UMovieSceneSubAssemblySection::SetAssemblyTemplate

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyTools/Public/MovieSceneSubAssemblySection.h, строка 66 · prototype

```
UE_API void UMovieSceneSubAssemblySection::SetAssemblyTemplate(UObject * TemplateObject)
```

[Разбор связанной реализации](symbols-0860.md#sym-859209)

Комментарий исходника

```
Sets the Assembly Template and updates the SequenceName to match the new template
```

<a id="sym-859334"></a>

## UMovieSceneSubAssemblySection::GetSequenceName

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyTools/Public/MovieSceneSubAssemblySection.h, строка 69 · prototype

```
UE_API FText UMovieSceneSubAssemblySection::GetSequenceName() const
```

[Разбор связанной реализации](symbols-0860.md#sym-859210)

Комментарий исходника

```
Get the name to use when creating a new SubAssembly for this section
```

<a id="sym-859335"></a>

## UMovieSceneSubAssemblySection::SetSequenceName

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyTools/Public/MovieSceneSubAssemblySection.h, строка 72 · prototype

```
UE_API void UMovieSceneSubAssemblySection::SetSequenceName(const FText & InName)
```

[Разбор связанной реализации](symbols-0860.md#sym-859211)

Комментарий исходника

```
Set the name to use when creating a new SubAssembly for this section
```

<a id="sym-859336"></a>

## UMovieSceneSubAssemblySection::GetSequencePath

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyTools/Public/MovieSceneSubAssemblySection.h, строка 75 · prototype

```
UE_API FString UMovieSceneSubAssemblySection::GetSequencePath() const
```

[Разбор связанной реализации](symbols-0860.md#sym-859212)

Комментарий исходника

```
Get the relative path to use when creating a new SubAssembly for this section
```

<a id="sym-859337"></a>

## UMovieSceneSubAssemblySection::SetSequencePath

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyTools/Public/MovieSceneSubAssemblySection.h, строка 78 · prototype

```
UE_API void UMovieSceneSubAssemblySection::SetSequencePath(const FString & InPath)
```

[Разбор связанной реализации](symbols-0860.md#sym-859213)

Комментарий исходника

```
Set the relative path to use when creating a new SubAssembly for this section
```

<a id="sym-859338"></a>

## UMovieSceneSubAssemblySection::SetDefaultLabel

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyTools/Public/MovieSceneSubAssemblySection.h, строка 81 · prototype

```
UE_API void UMovieSceneSubAssemblySection::SetDefaultLabel()
```

[Разбор связанной реализации](symbols-0860.md#sym-859214)

Комментарий исходника

```
Sets a unique label based on the template assembly name to use when creating a new SubAssembly for this section
```

<a id="sym-859339"></a>

## UMovieSceneSubAssemblyTrack::UMovieSceneSubAssemblyTrack

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyTools/Public/MovieSceneSubAssemblyTrack.h, строка 31 · prototype

```
UMovieSceneSubAssemblyTrack::UMovieSceneSubAssemblyTrack(const FObjectInitializer & ObjectInitializer)
```

[Разбор связанной реализации](symbols-0860.md#sym-859216)

<a id="sym-859340"></a>

## UMovieSceneSubAssemblyTrack::CreateNewSection

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyTools/Public/MovieSceneSubAssemblyTrack.h, строка 34 · prototype

```
UE_API UMovieSceneSection * UMovieSceneSubAssemblyTrack::CreateNewSection()
```

[Разбор связанной реализации](symbols-0860.md#sym-859217)

Комментарий исходника

```
~ Begin UMovieSceneTrack interface
```

<a id="sym-859341"></a>

## UMovieSceneSubAssemblyTrack::GetDefaultDisplayName

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyTools/Public/MovieSceneSubAssemblyTrack.h, строка 39 · prototype

```
UE_API FText UMovieSceneSubAssemblyTrack::GetDefaultDisplayName() const
```

[Разбор связанной реализации](symbols-0860.md#sym-859220)

<a id="sym-859342"></a>

## UMovieSceneSubAssemblyTrack::IsSubsequenceTrack

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyTools/Public/MovieSceneSubAssemblyTrack.h, строка 44 · prototype

```
UE_API bool UMovieSceneSubAssemblyTrack::IsSubsequenceTrack() const
```

[Разбор связанной реализации](symbols-0860.md#sym-859218)

Комментарий исходника

```
Returns true if this track represents a UMovieSceneSubTrack
```

<a id="sym-859343"></a>

## UMovieSceneSubAssemblyTrack::IsCinematicShotTrack

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyTools/Public/MovieSceneSubAssemblyTrack.h, строка 47 · prototype

```
UE_API bool UMovieSceneSubAssemblyTrack::IsCinematicShotTrack() const
```

[Разбор связанной реализации](symbols-0860.md#sym-859219)

Комментарий исходника

```
Returns true if this track represents a UMovieSceneCinematicShotTrack
```

<a id="sym-859344"></a>

## UMovieSceneSubAssemblyTrack::GetTrackIconBrush

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyTools/Public/MovieSceneSubAssemblyTrack.h, строка 51 · prototype

```
UE_API FName UMovieSceneSubAssemblyTrack::GetTrackIconBrush() const
```

[Разбор связанной реализации](symbols-0860.md#sym-859221)

Комментарий исходника

```
Get the icon brush for this track, determined by the track type
```

<a id="sym-859345"></a>

## UAssetDefinition_CineAssembly::GetAssetDisplayName

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyToolsEditor/Private/AssetDefinition_CineAssembly.cpp, строка 14 · function

```
FText UAssetDefinition_CineAssembly::GetAssetDisplayName() const
```

Возвращает результат LOCTEXT с аргументами "AssetTypeActions_CineAssembly", "Cine Assembly". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 14–17

```
16 Возвращает LOCTEXT("AssetTypeActions_CineAssembly", "Cine Assembly")
```

<a id="sym-859346"></a>

## UAssetDefinition_CineAssembly::GetAssetDisplayName

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyToolsEditor/Private/AssetDefinition_CineAssembly.cpp, строка 19 · function

```
FText UAssetDefinition_CineAssembly::GetAssetDisplayName(const FAssetData & AssetData) const
```

AST · строки 19–35

```
21 Объявляет — const FAssetData SchemaAssetData = UE::CineAssemblyTools::Private::GetSchemaAssetData(AssetData);
22 Если (SchemaAssetData.IsValid())
24   Возвращает FText::FromName(SchemaAssetData.AssetName)
28 Объявляет — const FAssetDataTagMapSharedView::FFindTagResult AssemblyType = AssetData.TagsAndValues.FindTag(UCineAssembly::AssetRegistryTag_AssemblyType);
29 Если (AssemblyType.IsSet())
31   Возвращает FText::FromString(AssemblyType.GetValue())
34 Возвращает GetAssetDisplayName()
```

<a id="sym-859347"></a>

## UAssetDefinition_CineAssembly::GetAssetDescription

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyToolsEditor/Private/AssetDefinition_CineAssembly.cpp, строка 37 · function

```
FText UAssetDefinition_CineAssembly::GetAssetDescription(const FAssetData & AssetData) const
```

AST · строки 37–53

```
39 Если (!AssetData.IsAssetLoaded())
41   Возвращает LOCTEXT("AssetDescription_NotLoaded", "Load this Cine Assembly to preview its notes")
44 Если (const UCineAssembly* const CineAssembly = Cast<UCineAssembly>(AssetData.GetAsset()))
46   Если (!CineAssembly->AssemblyNote.IsEmpty())
48     Возвращает FText::FromString(CineAssembly->AssemblyNote)
52 Возвращает FText::GetEmpty()
```

<a id="sym-859348"></a>

## UAssetDefinition_CineAssembly::GetAssetClass

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyToolsEditor/Private/AssetDefinition_CineAssembly.cpp, строка 55 · function

```
TSoftClassPtr<> UAssetDefinition_CineAssembly::GetAssetClass() const
```

Возвращает результат UCineAssembly::StaticClass без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 55–58

```
57 Возвращает UCineAssembly::StaticClass()
```

<a id="sym-859349"></a>

## UAssetDefinition_CineAssembly::GetAssetColor

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyToolsEditor/Private/AssetDefinition_CineAssembly.cpp, строка 60 · function

```
FLinearColor UAssetDefinition_CineAssembly::GetAssetColor() const
```

Возвращает результат FColor с аргументами 229, 45, 113. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 60–63

```
62 Возвращает FColor(229, 45, 113)
```

<a id="sym-859350"></a>

## UAssetDefinition_CineAssembly::GetAssetCategories

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyToolsEditor/Private/AssetDefinition_CineAssembly.cpp, строка 65 · function

```
TConstArrayView<FAssetCategoryPath> UAssetDefinition_CineAssembly::GetAssetCategories() const
```

AST · строки 65–69

```
67 Объявляет — static const FAssetCategoryPath Categories[] = { UE::CineAssemblyTools::CineAssemblyAssetCategory };
68 Возвращает Categories
```

<a id="sym-859351"></a>

## UAssetDefinition_CineAssembly::GetThumbnailBrush

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyToolsEditor/Private/AssetDefinition_CineAssembly.cpp, строка 71 · function

```
const FSlateBrush * UAssetDefinition_CineAssembly::GetThumbnailBrush(const FAssetData & InAssetData,const FName InClassName) const
```

AST · строки 71–107

```
73 Объявляет — using namespace UE::CineAssemblyTools::Private;
75 Объявляет — FCineAssemblyToolsStyle& Style = FCineAssemblyToolsStyle::Get();
76 Объявляет — const FSlateBrush* DefaultBrush = Style.GetBrush("ClassThumbnail.CineAssembly");
78 Объявляет — const FAssetData SchemaAssetData = GetSchemaAssetData(InAssetData);
79 Если (!SchemaAssetData.IsValid())
81   Возвращает DefaultBrush
84 Объявляет — const FGuid SchemaGuid = GetSchemaID(SchemaAssetData, UCineAssemblySchema::SchemaGuidPropertyName);
85 Если (!SchemaGuid.IsValid())
87   Возвращает DefaultBrush
90 Объявляет — const FName ThumbnailBrushName = Style.GetThumbnailBrushNameForSchema(SchemaGuid);
91 Объявляет — const FSlateBrush* ThumbnailBrush = Style.GetOptionalBrush(ThumbnailBrushName, nullptr, nullptr);
93 Если (!ThumbnailBrush)
95   Объявляет — const FSoftObjectPath ThumbnailPath = GetSchemaThumbnailPath(SchemaAssetData);
96   Если (ThumbnailPath.IsNull())
98     Возвращает DefaultBrush
101   Объявляет — UTexture2D* Texture = Cast<UTexture2D>(ThumbnailPath.TryLoad());
102   Вызывает Style.SetThumbnailBrushTextureForSchema(SchemaGuid, Texture)
103   Записывает в ThumbnailBrush значение Style.GetBrush(ThumbnailBrushName)
106 Возвращает ThumbnailBrush
```

<a id="sym-859352"></a>

## UAssetDefinition_CineAssembly::OpenAssets

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyToolsEditor/Private/AssetDefinition_CineAssembly.cpp, строка 109 · function

```
EAssetCommandResult UAssetDefinition_CineAssembly::OpenAssets(const FAssetOpenArgs & OpenArgs) const
```

AST · строки 109–142

```
111 Объявляет — TArray<FAssetData> DataOnlyAssetData;
112 Объявляет — TArray<FAssetData> FullAssetData;
114 Объявляет — const FName IsDataOnlyAssetRegistrySearchablePropertyName = GET_MEMBER_NAME_CHECKED(UCineAssembly, bIsDataOnly);
116 Перебор — for (const FAssetData& AssetData : OpenArgs.Assets)
118   Объявляет — bool bAssemblyIsDataOnly;
119   Вызывает AssetData.GetTagValue(IsDataOnlyAssetRegistrySearchablePropertyName, bAssemblyIsDataOnly)
121   Если (bAssemblyIsDataOnly)
123     Вызывает DataOnlyAssetData.Add(AssetData)
125   Иначе
127     Вызывает FullAssetData.Add(AssetData)
131 Объявляет — FAssetOpenArgs DataOnlyOpenArgs(OpenArgs);
132 Записывает в DataOnlyOpenArgs.Assets значение TConstArrayView<FAssetData>(DataOnlyAssetData)
133 Объявляет — FAssetOpenArgs FullAssetOpenArgs(OpenArgs);
134 Записывает в FullAssetOpenArgs.Assets значение TConstArrayView<FAssetData>(FullAssetData)
136 Если (!DataOnlyOpenArgs.Assets.IsEmpty())
138   Вызывает UAssetDefinitionDefault::OpenAssets(DataOnlyOpenArgs)
141 Возвращает Super::OpenAssets(FullAssetOpenArgs)
```

<a id="sym-859353"></a>

## UAssetDefinition_CineAssembly::PrepareToActivateAssets

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyToolsEditor/Private/AssetDefinition_CineAssembly.cpp, строка 144 · function

```
TArray<FAssetData> UAssetDefinition_CineAssembly::PrepareToActivateAssets(const FAssetActivateArgs & ActivateArgs) const
```

AST · строки 144–163

```
146 Объявляет — TArray<FAssetData> AssetsToOpen;
149 Если (ActivateArgs.Assets.Num() == 1)
151   Объявляет — const FAssetData& CineAssemblyData = ActivateArgs.Assets[0];
153   Объявляет — UCineAssembly* CineAssembly = Cast<UCineAssembly>(CineAssemblyData.GetAsset());
156   Если (UCineAssemblyEditorFunctionLibrary::OpenAssociatedLevel(CineAssembly))
158     Вызывает AssetsToOpen.Add(CineAssemblyData)
162 Возвращает AssetsToOpen
```

<a id="sym-859354"></a>

## UAssetDefinition_CineAssembly::GetAssetDisplayName

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyToolsEditor/Private/AssetDefinition_CineAssembly.h, строка 17 · prototype

```
FText UAssetDefinition_CineAssembly::GetAssetDisplayName() const
```

[Разбор связанной реализации](symbols-0860.md#sym-859345)

Комментарий исходника

```
Begin UAssetDefinition Interface
```

<a id="sym-859355"></a>

## UAssetDefinition_CineAssembly::GetAssetDisplayName

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyToolsEditor/Private/AssetDefinition_CineAssembly.h, строка 18 · prototype

```
FText UAssetDefinition_CineAssembly::GetAssetDisplayName(const FAssetData & AssetData) const
```

[Разбор связанной реализации](symbols-0860.md#sym-859346)

<a id="sym-859356"></a>

## UAssetDefinition_CineAssembly::GetAssetDescription

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyToolsEditor/Private/AssetDefinition_CineAssembly.h, строка 19 · prototype

```
FText UAssetDefinition_CineAssembly::GetAssetDescription(const FAssetData & AssetData) const
```

[Разбор связанной реализации](symbols-0860.md#sym-859347)

<a id="sym-859357"></a>

## UAssetDefinition_CineAssembly::GetAssetClass

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyToolsEditor/Private/AssetDefinition_CineAssembly.h, строка 20 · prototype

```
TSoftClassPtr<UObject> UAssetDefinition_CineAssembly::GetAssetClass() const
```

Реализация для этой записи пока не установлена.

<a id="sym-859358"></a>

## UAssetDefinition_CineAssembly::GetAssetColor

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyToolsEditor/Private/AssetDefinition_CineAssembly.h, строка 21 · prototype

```
FLinearColor UAssetDefinition_CineAssembly::GetAssetColor() const
```

[Разбор связанной реализации](symbols-0860.md#sym-859349)

<a id="sym-859359"></a>

## UAssetDefinition_CineAssembly::GetAssetCategories

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyToolsEditor/Private/AssetDefinition_CineAssembly.h, строка 22 · prototype

```
TConstArrayView<FAssetCategoryPath> UAssetDefinition_CineAssembly::GetAssetCategories() const
```

[Разбор связанной реализации](symbols-0860.md#sym-859350)

<a id="sym-859360"></a>

## UAssetDefinition_CineAssembly::GetThumbnailBrush

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyToolsEditor/Private/AssetDefinition_CineAssembly.h, строка 23 · prototype

```
const FSlateBrush * UAssetDefinition_CineAssembly::GetThumbnailBrush(const FAssetData & InAssetData,const FName InClassName) const
```

[Разбор связанной реализации](symbols-0860.md#sym-859351)

<a id="sym-859361"></a>

## UAssetDefinition_CineAssembly::PrepareToActivateAssets

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyToolsEditor/Private/AssetDefinition_CineAssembly.h, строка 24 · prototype

```
TArray<FAssetData> UAssetDefinition_CineAssembly::PrepareToActivateAssets(const FAssetActivateArgs & ActivateArgs) const
```

[Разбор связанной реализации](symbols-0860.md#sym-859353)

<a id="sym-859362"></a>

## UAssetDefinition_CineAssembly::OpenAssets

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyToolsEditor/Private/AssetDefinition_CineAssembly.h, строка 25 · prototype

```
EAssetCommandResult UAssetDefinition_CineAssembly::OpenAssets(const FAssetOpenArgs & OpenArgs) const
```

[Разбор связанной реализации](symbols-0860.md#sym-859352)

<a id="sym-859363"></a>

## UAssetDefinition_CineAssemblySchema::GetAssetClass

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyToolsEditor/Private/AssetDefinition_CineAssemblySchema.cpp, строка 13 · function

```
TSoftClassPtr<> UAssetDefinition_CineAssemblySchema::GetAssetClass() const
```

Возвращает результат UCineAssemblySchema::StaticClass без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 13–16

```
15 Возвращает UCineAssemblySchema::StaticClass()
```

<a id="sym-859364"></a>

## UAssetDefinition_CineAssemblySchema::GetAssetDisplayName

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyToolsEditor/Private/AssetDefinition_CineAssemblySchema.cpp, строка 18 · function

```
FText UAssetDefinition_CineAssemblySchema::GetAssetDisplayName() const
```

Возвращает результат LOCTEXT с аргументами "AssetTypeActions_CineAssemblySchema", "Cine Assembly Schema". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 18–21

```
20 Возвращает LOCTEXT("AssetTypeActions_CineAssemblySchema", "Cine Assembly Schema")
```

<a id="sym-859365"></a>

## UAssetDefinition_CineAssemblySchema::GetAssetColor

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyToolsEditor/Private/AssetDefinition_CineAssemblySchema.cpp, строка 23 · function

```
FLinearColor UAssetDefinition_CineAssemblySchema::GetAssetColor() const
```

Возвращает результат FColor с аргументами 176, 58, 104. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 23–26

```
25 Возвращает FColor(176, 58, 104)
```

<a id="sym-859366"></a>

## UAssetDefinition_CineAssemblySchema::GetAssetCategories

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyToolsEditor/Private/AssetDefinition_CineAssemblySchema.cpp, строка 28 · function

```
TConstArrayView<FAssetCategoryPath> UAssetDefinition_CineAssemblySchema::GetAssetCategories() const
```

AST · строки 28–32

```
30 Объявляет — static const FAssetCategoryPath Categories[] = { UE::CineAssemblyTools::CineAssemblyAssetCategory };
31 Возвращает Categories
```

<a id="sym-859367"></a>

## UAssetDefinition_CineAssemblySchema::GetThumbnailBrush

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyToolsEditor/Private/AssetDefinition_CineAssemblySchema.cpp, строка 34 · function

```
const FSlateBrush * UAssetDefinition_CineAssemblySchema::GetThumbnailBrush(const FAssetData & InAssetData,const FName InClassName) const
```

AST · строки 34–64

```
36 Объявляет — using namespace UE::CineAssemblyTools::Private;
38 Объявляет — FCineAssemblyToolsStyle& Style = FCineAssemblyToolsStyle::Get();
39 Объявляет — const FSlateBrush* DefaultBrush = Style.GetBrush("ClassThumbnail.CineAssemblySchema");
41 Объявляет — const FGuid SchemaID = GetSchemaID(InAssetData, UCineAssemblySchema::SchemaGuidPropertyName);
42 Если (!SchemaID.IsValid())
44   Возвращает DefaultBrush
47 Объявляет — const FName ThumbnailBrushName = Style.GetThumbnailBrushNameForSchema(SchemaID);
48 Объявляет — const FSlateBrush* ThumbnailBrush = Style.GetOptionalBrush(ThumbnailBrushName, nullptr, nullptr);
50 Если (!ThumbnailBrush)
52   Объявляет — const FSoftObjectPath ThumbnailPath = GetSchemaThumbnailPath(InAssetData);
53   Если (ThumbnailPath.IsNull())
55     Возвращает DefaultBrush
58   Объявляет — UTexture2D* Texture = Cast<UTexture2D>(ThumbnailPath.TryLoad());
59   Вызывает Style.SetThumbnailBrushTextureForSchema(SchemaID, Texture)
60   Записывает в ThumbnailBrush значение Style.GetBrush(ThumbnailBrushName)
63 Возвращает ThumbnailBrush
```

<a id="sym-859368"></a>

## UAssetDefinition_CineAssemblySchema::CanRename

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyToolsEditor/Private/AssetDefinition_CineAssemblySchema.cpp, строка 66 · function

```
FAssetSupportResponse UAssetDefinition_CineAssemblySchema::CanRename(const FAssetData & InAsset) const
```

AST · строки 66–77

```
68 Если (UCineAssemblySchema* CineAssemblySchema = Cast<UCineAssemblySchema>(InAsset.GetAsset()))
70   Если (!CineAssemblySchema->SupportsRename())
72     Возвращает FAssetSupportResponse::NotSupported()
76 Возвращает FAssetSupportResponse::Supported()
```

<a id="sym-859369"></a>

## UAssetDefinition_CineAssemblySchema::OpenAssets

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyToolsEditor/Private/AssetDefinition_CineAssemblySchema.cpp, строка 79 · function

```
EAssetCommandResult UAssetDefinition_CineAssemblySchema::OpenAssets(const FAssetOpenArgs & OpenArgs) const
```

AST · строки 79–91

```
81 Перебор — for (const FAssetData& SchemaAssetData : OpenArgs.Assets)
83   Если (UCineAssemblySchema* CineAssemblySchema = Cast<UCineAssemblySchema>(SchemaAssetData.GetAsset()))
85     Объявляет — FCineAssemblyToolsEditorModule& CineAssemblyToolsEditorModule = FModuleManager::GetModuleChecked<FCineAssemblyToolsEditorModule>("CineAssemblyToolsEditor");
86     Вызывает CineAssemblyToolsEditorModule.OpenSchemaForEdit(CineAssemblySchema)
90 Возвращает EAssetCommandResult::Handled
```

<a id="sym-859370"></a>

## UAssetDefinition_CineAssemblySchema::GetAssetClass

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyToolsEditor/Private/AssetDefinition_CineAssemblySchema.h, строка 17 · prototype

```
TSoftClassPtr<UObject> UAssetDefinition_CineAssemblySchema::GetAssetClass() const
```

Комментарий исходника

```
Begin UAssetDefinition Interface
```

<a id="sym-859371"></a>

## UAssetDefinition_CineAssemblySchema::GetAssetDisplayName

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyToolsEditor/Private/AssetDefinition_CineAssemblySchema.h, строка 18 · prototype

```
FText UAssetDefinition_CineAssemblySchema::GetAssetDisplayName() const
```

[Разбор связанной реализации](symbols-0860.md#sym-859364)

<a id="sym-859372"></a>

## UAssetDefinition_CineAssemblySchema::GetAssetColor

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyToolsEditor/Private/AssetDefinition_CineAssemblySchema.h, строка 19 · prototype

```
FLinearColor UAssetDefinition_CineAssemblySchema::GetAssetColor() const
```

[Разбор связанной реализации](symbols-0860.md#sym-859365)

<a id="sym-859373"></a>

## UAssetDefinition_CineAssemblySchema::GetAssetCategories

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyToolsEditor/Private/AssetDefinition_CineAssemblySchema.h, строка 20 · prototype

```
TConstArrayView<FAssetCategoryPath> UAssetDefinition_CineAssemblySchema::GetAssetCategories() const
```

[Разбор связанной реализации](symbols-0860.md#sym-859366)

<a id="sym-859374"></a>

## UAssetDefinition_CineAssemblySchema::GetThumbnailBrush

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyToolsEditor/Private/AssetDefinition_CineAssemblySchema.h, строка 21 · prototype

```
const FSlateBrush * UAssetDefinition_CineAssemblySchema::GetThumbnailBrush(const FAssetData & InAssetData,const FName InClassName) const
```

[Разбор связанной реализации](symbols-0860.md#sym-859367)

<a id="sym-859375"></a>

## UAssetDefinition_CineAssemblySchema::OpenAssets

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyToolsEditor/Private/AssetDefinition_CineAssemblySchema.h, строка 22 · prototype

```
EAssetCommandResult UAssetDefinition_CineAssemblySchema::OpenAssets(const FAssetOpenArgs & OpenArgs) const
```

[Разбор связанной реализации](symbols-0860.md#sym-859369)

<a id="sym-859376"></a>

## UAssetDefinition_CineAssemblySchema::CanRename

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyToolsEditor/Private/AssetDefinition_CineAssemblySchema.h, строка 23 · prototype

```
FAssetSupportResponse UAssetDefinition_CineAssemblySchema::CanRename(const FAssetData & InAsset) const
```

[Разбор связанной реализации](symbols-0860.md#sym-859368)

<a id="sym-859377"></a>

## UE::CineAssemblyTools::Private::LogMissingSchemaThumbnailTagOnce

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyToolsEditor/Private/CineAssemblyAssetTags.cpp, строка 19 · function

```
void UE::CineAssemblyTools::Private::LogMissingSchemaThumbnailTagOnce(FName SchemaPackageName)
```

AST · строки 19–36

```
21 Объявляет — const FAssetRegistryModule& AssetRegistryModule = FModuleManager::GetModuleChecked<FAssetRegistryModule>("AssetRegistry");
22 Если (AssetRegistryModule.Get().IsLoadingAssets())
24   Завершает вызов без значения
27 Объявляет — static FCriticalSection Mutex;
28 Объявляет — static TSet<FName> LoggedSchemas;
30 Объявляет — FScopeLock Lock(&Mutex);
31 Если (!LoggedSchemas.Contains(SchemaPackageName))
33   Вызывает LoggedSchemas.Add(SchemaPackageName)
34   Вызывает UE_LOGF(LogCineAssemblyAssetTags, Log, "Schema '%ls' needs to be resaved so that its thumbnail texture can be read without loading the asset.", *SchemaPackageName.ToString())
```

<a id="sym-859378"></a>

## UE::CineAssemblyTools::Private::GetSchemaID

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyToolsEditor/Private/CineAssemblyAssetTags.cpp, строка 38 · function

```
FGuid UE::CineAssemblyTools::Private::GetSchemaID(const FAssetData & AssetData,FName TagName)
```

AST · строки 38–46

```
40 Объявляет — FString SchemaIDTagValue;
41 Вызывает AssetData.GetTagValue(TagName, SchemaIDTagValue)
43 Объявляет — FGuid SchemaID;
44 Вызывает FGuid::Parse(SchemaIDTagValue, SchemaID)
45 Возвращает SchemaID
```

<a id="sym-859379"></a>

## UE::CineAssemblyTools::Private::GetSchemaThumbnailPath

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyToolsEditor/Private/CineAssemblyAssetTags.cpp, строка 48 · function

```
FSoftObjectPath UE::CineAssemblyTools::Private::GetSchemaThumbnailPath(const FAssetData & SchemaAssetData)
```

AST · строки 48–57

```
50 Объявляет — FString ThumbnailTagValue;
51 Объявляет — const bool bTagPresent = SchemaAssetData.GetTagValue(UCineAssemblySchema::AssetRegistryTag_ThumbnailTexture, ThumbnailTagValue);
52 Если (!bTagPresent)
54   Вызывает LogMissingSchemaThumbnailTagOnce(SchemaAssetData.PackageName)
56 Возвращает FSoftObjectPath(ThumbnailTagValue)
```

<a id="sym-859380"></a>

## UE::CineAssemblyTools::Private::GetSchemaAssetData

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyToolsEditor/Private/CineAssemblyAssetTags.cpp, строка 59 · function

```
FAssetData UE::CineAssemblyTools::Private::GetSchemaAssetData(const FAssetData & AssemblyAssetData)
```

AST · строки 59–103

```
61 Объявляет — const FGuid SchemaID = GetSchemaID(AssemblyAssetData, UCineAssembly::AssetRegistryTag_SchemaGuid);
63 Объявляет — FString SchemaName;
64 Вызывает AssemblyAssetData.GetTagValue(UCineAssembly::AssetRegistryTag_AssemblyType, SchemaName)
67 Если (!SchemaID.IsValid() && SchemaName.IsEmpty())
69   Возвращает FAssetData()
74 Объявляет — const FAssetRegistryModule& AssetRegistryModule = FModuleManager::GetModuleChecked<FAssetRegistryModule>("AssetRegistry");
76 Объявляет — TArray<FAssetData> AllSchemas;
77 Вызывает AssetRegistryModule.Get().GetAssetsByClass(UCineAssemblySchema::StaticClass()->GetClassPathName(), AllSchemas)
80 Если (SchemaID.IsValid())
82   Объявляет — const FString SchemaIDString = SchemaID.ToString();
84   Перебор — for (const FAssetData& SchemaAssetData : AllSchemas)
86     Если (SchemaAssetData.TagsAndValues.FindTag(UCineAssemblySchema::SchemaGuidPropertyName).Equals(SchemaIDString))
88       Возвращает SchemaAssetData
94 Если (!SchemaName.IsEmpty())
96   Если (const FAssetData* FoundSchema = Algo::FindBy(AllSchemas, FName(*SchemaName), &FAssetData::AssetName))
98     Возвращает *FoundSchema
102 Возвращает FAssetData()
```

<a id="sym-859381"></a>

## UE::CineAssemblyTools::Private::LogMissingSchemaThumbnailTagOnce

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyToolsEditor/Private/CineAssemblyAssetTags.h, строка 13 · prototype

```
void UE::CineAssemblyTools::Private::LogMissingSchemaThumbnailTagOnce(FName SchemaPackageName)
```

[Разбор связанной реализации](symbols-0860.md#sym-859377)

Комментарий исходника

```
Logs (once per schema asset) a diagnostic when the schema's thumbnail registry tag does not exist.
```

<a id="sym-859382"></a>

## UE::CineAssemblyTools::Private::GetSchemaID

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyToolsEditor/Private/CineAssemblyAssetTags.h, строка 16 · prototype

```
FGuid UE::CineAssemblyTools::Private::GetSchemaID(const FAssetData & AssetData,FName TagName)
```

[Разбор связанной реализации](symbols-0860.md#sym-859378)

Комментарий исходника

```
Reads a schema GUID from the named registry tag on the input asset data.
```

<a id="sym-859383"></a>

## UE::CineAssemblyTools::Private::GetSchemaThumbnailPath

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyToolsEditor/Private/CineAssemblyAssetTags.h, строка 19 · prototype

```
FSoftObjectPath UE::CineAssemblyTools::Private::GetSchemaThumbnailPath(const FAssetData & SchemaAssetData)
```

[Разбор связанной реализации](symbols-0860.md#sym-859379)

Комментарий исходника

```
Reads the thumbnail texture path from a schema's asset registry tags.
```

<a id="sym-859384"></a>

## UE::CineAssemblyTools::Private::GetSchemaAssetData

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyToolsEditor/Private/CineAssemblyAssetTags.h, строка 22 · prototype

```
FAssetData UE::CineAssemblyTools::Private::GetSchemaAssetData(const FAssetData & AssemblyAssetData)
```

[Разбор связанной реализации](symbols-0860.md#sym-859380)

Комментарий исходника

```
Returns the Schema FAssetData referenced by the input Assembly asset
```

<a id="sym-859385"></a>

## UE::CineAssemblyTools::Private::IsAncestryEnabled

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyToolsEditor/Private/CineAssemblyCustomization.cpp, строка 40 · function

```
bool UE::CineAssemblyTools::Private::IsAncestryEnabled(UCineAssembly * ParentAssembly,UCineAssembly * RootAssembly)
```

AST · строки 40–52

```
42 Объявляет — UCineAssembly* CurrentAssembly = ParentAssembly;
43 Цикл с условием — while (CurrentAssembly && CurrentAssembly != RootAssembly)
45   Если (!CurrentAssembly->bShouldCreate)
47     Возвращает false
49   Записывает в CurrentAssembly значение CurrentAssembly->GetParentAssembly().Get()
51 Возвращает true
```

<a id="sym-859386"></a>

## UE::CineAssemblyTools::Private::PushEditContextMenu

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyToolsEditor/Private/CineAssemblyCustomization.cpp, строка 55 · function

```
void UE::CineAssemblyTools::Private::PushEditContextMenu(const FPointerEvent & MouseEvent,TSharedRef<SWidget> EditPanel)
```

AST · строки 55–85

```
57 Если (EditPanel == SNullWidget::NullWidget)
59   Завершает вызов без значения
62 Объявляет — const FWidgetPath* EventPath = MouseEvent.GetEventPath();
63 Если (!EventPath)
65   Завершает вызов без значения
68 Объявляет — constexpr bool bCloseAfterMenuSelection = true;
69 Объявляет — FMenuBuilder MenuBuilder(bCloseAfterMenuSelection, nullptr);
71 Вызывает MenuBuilder.AddSubMenu( LOCTEXT("EditMenuLabel", "Edit"), LOCTEXT("EditMenuTooltip", "Edit this row's Label and per-instance Metadata."), FNewMenuDelegate::CreateLambda([EditPanel](FMenuBuilder& SubMenuBuilder) { SubMenuBuilder.AddWidget(EditPanel, FText::GetEmpty(), true); }), false, FSlateIcon(FAppStyle::GetAppStyleSetName(), "Icons.Edit"))
78 Вызывает FSlateApplication::Get().PushMenu( EventPath->GetLastWidget(), *EventPath, MenuBuilder.MakeWidget(), MouseEvent.GetScreenSpacePosition(), FPopupTransitionEffect(FPopupTransitionEffect::ContextMenu) )
```

<a id="sym-859387"></a>

## UE::CineAssemblyTools::Private::PushEditContextMenu::__anona0e764f90102

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyToolsEditor/Private/CineAssemblyCustomization.cpp, строка 74 · function

```
UE::CineAssemblyTools::Private::PushEditContextMenu::__anona0e764f90102(FMenuBuilder& SubMenuBuilder)
```

Лямбда AST · строки 74–74

```
74 Захват лямбды — [EditPanel]
74 Вызывает SubMenuBuilder.AddWidget(EditPanel, FText::GetEmpty(), true)
```

<a id="sym-859388"></a>

## FCineAssemblyCustomization::MakeInstance

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyToolsEditor/Private/CineAssemblyCustomization.cpp, строка 88 · function

```
TSharedRef<IDetailCustomization> FCineAssemblyCustomization::MakeInstance()
```

AST · строки 88–91

```
90 Возвращает MakeShared<FCineAssemblyCustomization>()
```

<a id="sym-859389"></a>

## FCineAssemblyCustomization::CustomizeDetails

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyToolsEditor/Private/CineAssemblyCustomization.cpp, строка 93 · function

```
void FCineAssemblyCustomization::CustomizeDetails(IDetailLayoutBuilder & DetailBuilder)
```

AST · строки 93–119

```
95 Объявляет — TArray<TWeakObjectPtr<UObject>> CustomizedObjects;
96 Вызывает DetailBuilder.GetObjectsBeingCustomized(CustomizedObjects)
99 Если (CustomizedObjects.Num() != 1)
101   Завершает вызов без значения
104 Записывает в CustomizedCineAssembly значение Cast<UCineAssembly>(CustomizedObjects[0])
107 Записывает в bIsBeingConfigured значение CustomizedCineAssembly->GetPackage() == GetTransientPackage()
109 Записывает в LeadingZeroTypeInterface значение MakeShared<FLeadingZeroNumericTypeInterface>()
111 Записывает в NamingTokenContext значение TStrongObjectPtr<UCineAssemblyNamingTokensContext>(NewObject<UCineAssemblyNamingTokensContext>())
112 Записывает в NamingTokenContext->Assembly значение CustomizedCineAssembly
114 Вызывает FilterArgs.AdditionalNamespacesToInclude.Add(UCineAssemblyNamingTokens::TokenNamespace)
116 Вызывает CustomizeDefaultCategory(DetailBuilder)
117 Вызывает CustomizeMetadataCategory(DetailBuilder)
118 Вызывает CustomizeManagedAssetsCategory(DetailBuilder)
```

<a id="sym-859390"></a>

## FCineAssemblyCustomization::CustomizeDefaultCategory

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyToolsEditor/Private/CineAssemblyCustomization.cpp, строка 121 · function

```
void FCineAssemblyCustomization::CustomizeDefaultCategory(IDetailLayoutBuilder & DetailBuilder)
```

AST · строки 121–218

```
123 Объявляет — IDetailCategoryBuilder& DefaultCategory = DetailBuilder.EditCategory("Default", LOCTEXT("DefaultCategoryName", "Default"));
125 Объявляет — TSharedRef<IPropertyHandle> LevelPropertyHandle = DetailBuilder.GetProperty(GET_MEMBER_NAME_CHECKED(UCineAssembly, Level));
126 Объявляет — IDetailPropertyRow& LevelPropertyRow = DefaultCategory.AddProperty(LevelPropertyHandle);
128 Объявляет — TSharedRef<IPropertyHandle> ParentPropertyHandle = DetailBuilder.GetProperty(GET_MEMBER_NAME_CHECKED(UCineAssembly, ParentAssembly));
129 Объявляет — IDetailPropertyRow& ParentPropertyRow = DefaultCategory.AddProperty(ParentPropertyHandle);
131 Объявляет — TSharedRef<IPropertyHandle> ProdctionPropertyHandle = DetailBuilder.GetProperty(GET_MEMBER_NAME_CHECKED(UCineAssembly, Production));
132 Объявляет — IDetailPropertyRow& ProductionPropertyRow = DefaultCategory.AddProperty(ProdctionPropertyHandle);
134 Объявляет — UMovieSceneMetaData* MetaData = CustomizedCineAssembly->FindOrAddMetaData<UMovieSceneMetaData>();
135 Вызывает DefaultCategory.AddExternalObjectProperty({ MetaData }, FName("Author"))
137 Объявляет — const UCineAssemblySchema* BaseSchema = CustomizedCineAssembly->GetSchema();
138 Объявляет — const FSoftObjectPath ParentSchema = BaseSchema ? BaseSchema->ParentSchema : FSoftObjectPath();
141 Если (bIsBeingConfigured)
143   Объявляет — const FString& LevelKey = UCineAssemblySchema::DefaultLevelMetadataKey;
145   Операция — LevelPropertyRow.CustomWidget() .NameContent() [ LevelPropertyHandle->CreatePropertyNameWidget() ] .ValueContent() .HAlign(HAlign_Fill) [ SNew(SAssemblyMetadataLink, CustomizedCineAssembly, LevelKey) .EvaluateTokens(true) [ SNew(SObjectPropertyEntryBox) .AllowedClass(UWorld::StaticClass()) .ThumbnailPool(DetailBuilder.GetThumbnailPool()) .AllowCreate(false) .ObjectPath_Lambda([this]() { return CustomizedCineAssembly->Level.ToString(); }) .OnObjectChanged_Lambda([this](const FAssetData& InAssetData) { CustomizedCineAssembly->Modify(); CustomizedCineAssembly->Level = InAssetData.GetSoftObjectPath(); }) ] ]
173 Операция — ParentPropertyRow.CustomWidget() .NameContent() [ ParentPropertyHandle->CreatePropertyNameWidget() ] .ValueContent() [ SNew(SObjectPropertyEntryBox) .AllowedClass(UCineAssembly::StaticClass()) .ThumbnailPool(DetailBuilder.GetThumbnailPool()) .AllowCreate(true) .OnShouldFilterAsset_Raw(this, &FCineAssemblyCustomization::ShouldFilterAssetBySchema, ParentSchema) .ObjectPath_Lambda([this]() { return CustomizedCineAssembly->ParentAssembly.ToString(); }) .OnObjectChanged_Lambda([this](const FAssetData& InAssetData) { CustomizedCineAssembly->Modify(); CustomizedCineAssembly->ParentAssembly = InAssetData.GetObjectPathString(); }) ]
196 Операция — ProductionPropertyRow.CustomWidget() .NameContent() [ ProdctionPropertyHandle->CreatePropertyNameWidget() ] .ValueContent() [ SNew(SComboButton) .VAlign(VAlign_Center) .OnGetMenuContent(this, &FCineAssemblyCustomization::BuildProductionNameMenu) .ButtonContent() [ SNew(STextBlock) .Text_Lambda([this]() { const UProductionSettings* const ProductionSettings = GetDefault<UProductionSettings>(); TOptional<const FCinematicProduction> Production = ProductionSettings->GetProduction(CustomizedCineAssembly->Production); return Production.IsSet() ? FText::FromString(Production.GetValue().ProductionName) : FText::FromName(NAME_None); }) .Font(IDetailLayoutBuilder::GetDetailFont()) ] ]
```

<a id="sym-859391"></a>

## FCineAssemblyCustomization::CustomizeDefaultCategory::__anona0e764f90202

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyToolsEditor/Private/CineAssemblyCustomization.cpp, строка 161 · function

```
FCineAssemblyCustomization::CustomizeDefaultCategory::__anona0e764f90202()
```

Лямбда AST · строки 161–163

```
160 Захват лямбды — [this]
162 Возвращает CustomizedCineAssembly->Level.ToString()
```

<a id="sym-859392"></a>

## FCineAssemblyCustomization::CustomizeDefaultCategory::__anona0e764f90302

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyToolsEditor/Private/CineAssemblyCustomization.cpp, строка 165 · function

```
FCineAssemblyCustomization::CustomizeDefaultCategory::__anona0e764f90302(const FAssetData& InAssetData)
```

Лямбда AST · строки 165–168

```
164 Захват лямбды — [this]
166 Вызывает CustomizedCineAssembly->Modify()
167 Записывает в CustomizedCineAssembly->Level значение InAssetData.GetSoftObjectPath()
```

<a id="sym-859393"></a>

## FCineAssemblyCustomization::CustomizeDefaultCategory::__anona0e764f90402

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyToolsEditor/Private/CineAssemblyCustomization.cpp, строка 186 · function

```
FCineAssemblyCustomization::CustomizeDefaultCategory::__anona0e764f90402()
```

Лямбда AST · строки 186–188

```
185 Захват лямбды — [this]
187 Возвращает CustomizedCineAssembly->ParentAssembly.ToString()
```

<a id="sym-859394"></a>

## FCineAssemblyCustomization::CustomizeDefaultCategory::__anona0e764f90502

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyToolsEditor/Private/CineAssemblyCustomization.cpp, строка 190 · function

```
FCineAssemblyCustomization::CustomizeDefaultCategory::__anona0e764f90502(const FAssetData& InAssetData)
```

Лямбда AST · строки 190–193

```
189 Захват лямбды — [this]
191 Вызывает CustomizedCineAssembly->Modify()
192 Записывает в CustomizedCineAssembly->ParentAssembly значение InAssetData.GetObjectPathString()
```

<a id="sym-859395"></a>

## FCineAssemblyCustomization::CustomizeDefaultCategory::__anona0e764f90602

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyToolsEditor/Private/CineAssemblyCustomization.cpp, строка 210 · function

```
FCineAssemblyCustomization::CustomizeDefaultCategory::__anona0e764f90602()
```

Лямбда AST · строки 210–214

```
209 Захват лямбды — [this]
211 Объявляет — const UProductionSettings* const ProductionSettings = GetDefault<UProductionSettings>();
212 Объявляет — TOptional<const FCinematicProduction> Production = ProductionSettings->GetProduction(CustomizedCineAssembly->Production);
213 Возвращает Production.IsSet() ? FText::FromString(Production.GetValue().ProductionName) : FText::FromName(NAME_None)
```

<a id="sym-859396"></a>

## FCineAssemblyCustomization::CustomizeMetadataCategory

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyToolsEditor/Private/CineAssemblyCustomization.cpp, строка 220 · function

```
void FCineAssemblyCustomization::CustomizeMetadataCategory(IDetailLayoutBuilder & DetailBuilder)
```

AST · строки 220–306

```
222 Объявляет — const UCineAssemblySchema* BaseSchema = CustomizedCineAssembly->GetSchema();
223 Если (!BaseSchema)
225   Завершает вызов без значения
230 Записывает в bIsMetadataReadOnly значение !bIsBeingConfigured
233 Объявляет — const FText MetadataCategoryName = FText::Format(LOCTEXT("SchemaMetadataCategoryName", "{0} Metadata"), FText::FromString(BaseSchema->SchemaName));
234 Объявляет — IDetailCategoryBuilder& MetadataCategory = DetailBuilder.EditCategory("SchemaMetadata", MetadataCategoryName);
238 Вызывает MetadataCategory.HeaderContent( SNew(SHorizontalBox) + SHorizontalBox::Slot() .FillWidth(1.0f) .HAlign(HAlign_Right) .VAlign(VAlign_Center) [ SNew(SCheckBox) .Style(&FAppStyle::Get().GetWidgetStyle<FCheckBoxStyle>("ToggleButtonCheckbox")) .Visibility_Lambda([this]() { return bIsBeingConfigured ? EVisibility::Collapsed : EVisibility::Visible; }) .IsChecked_Lambda([this]() { return bIsMetadataReadOnly ? ECheckBoxState::Unchecked : ECheckBoxState::Checked; }) .OnCheckStateChanged_Lambda([this](ECheckBoxState NewState) { bIsMetadataReadOnly = NewState != ECheckBoxState::Checked; }) .ToolTipText_Lambda([this]() { return bIsMetadataReadOnly ? LOCTEXT("UnlockMetadataTooltip", "Unlock metadata for editing") : LOCTEXT("LockMetadataTooltip", "Lock metadata (make read-only)"); }) [ SNew(SImage) .DesiredSizeOverride(FVector2D(16, 16)) .ColorAndOpacity(FSlateColor::UseForeground()) .Image_Lambda([this]() { return bIsMetadataReadOnly ? FAppStyle::Get().GetBrush("PropertyWindow.Locked") : FAppStyle::Get().GetBrush("PropertyWindow.Unlocked"); }) ] ] )
262 Перебор — for (const FAssemblyMetadataDesc& MetadataDesc : BaseSchema->AssemblyMetadata)
264   Если (MetadataDesc.Key.IsEmpty())
266     Переходит к следующей итерации — continue;
269   Вызывает CustomizedCineAssembly->AddMetadataNamingToken(MetadataDesc.Key)
271   Операция — MetadataCategory.AddCustomRow(FText::FromString(MetadataDesc.Key)) .NameContent() [ SNew(STextBlock) .Text(FText::FromString(MetadataDesc.Key)) .Font(IDetailLayoutBuilder::GetDetailFont()) ] .ValueContent() .HAlign(HAlign_Fill) [ SNew(SWidgetSwitcher) .WidgetIndex_Lambda([this]() { constexpr int32 ReadOnlyWidgetIndex = 0; constexpr int32 ReadWriteWidgetIndex = 1; return bIsMetadataReadOnly ? ReadOnlyWidgetIndex : ReadWriteWidgetIndex; }) + SWidgetSwitcher::Slot() [ SNew(STextBlock) .Font(IDetailLayoutBuilder::GetDetailFont()) .ColorAndOpacity(FSlateColor::UseSubduedForeground()) .Text_Lambda([this, MetadataDesc]() { FString Value; CustomizedCineAssembly->GetMetadataAsString(MetadataDesc.Key, Value); return FText::FromString(Value); }) ] + SWidgetSwitcher::Slot() [MakeMetadataWidget(DetailBuilder, MetadataDesc)] ]
```

<a id="sym-859397"></a>

## FCineAssemblyCustomization::CustomizeMetadataCategory::__anona0e764f90702

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyToolsEditor/Private/CineAssemblyCustomization.cpp, строка 248 · function

```
FCineAssemblyCustomization::CustomizeMetadataCategory::__anona0e764f90702()
```

Лямбда AST · строки 248–248

```
248 Захват лямбды — [this]
248 Возвращает bIsBeingConfigured ? EVisibility::Collapsed : EVisibility::Visible
```

<a id="sym-859398"></a>

## FCineAssemblyCustomization::CustomizeMetadataCategory::__anona0e764f90802

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyToolsEditor/Private/CineAssemblyCustomization.cpp, строка 249 · function

```
FCineAssemblyCustomization::CustomizeMetadataCategory::__anona0e764f90802()
```

Лямбда AST · строки 249–249

```
249 Захват лямбды — [this]
249 Возвращает bIsMetadataReadOnly ? ECheckBoxState::Unchecked : ECheckBoxState::Checked
```

<a id="sym-859399"></a>

## FCineAssemblyCustomization::CustomizeMetadataCategory::__anona0e764f90902

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyToolsEditor/Private/CineAssemblyCustomization.cpp, строка 250 · function

```
FCineAssemblyCustomization::CustomizeMetadataCategory::__anona0e764f90902(ECheckBoxState NewState)
```

Лямбда AST · строки 250–250

```
250 Захват лямбды — [this]
250 Записывает в bIsMetadataReadOnly значение NewState != ECheckBoxState::Checked
```

<a id="sym-859400"></a>

## FCineAssemblyCustomization::CustomizeMetadataCategory::__anona0e764f90a02

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyToolsEditor/Private/CineAssemblyCustomization.cpp, строка 251 · function

```
FCineAssemblyCustomization::CustomizeMetadataCategory::__anona0e764f90a02()
```

Лямбда AST · строки 251–251

```
251 Захват лямбды — [this]
251 Возвращает bIsMetadataReadOnly ? LOCTEXT("UnlockMetadataTooltip", "Unlock metadata for editing") : LOCTEXT("LockMetadataTooltip", "Lock metadata (make read-only)")
```

<a id="sym-859401"></a>

## FCineAssemblyCustomization::CustomizeMetadataCategory::__anona0e764f90b02

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyToolsEditor/Private/CineAssemblyCustomization.cpp, строка 256 · function

```
FCineAssemblyCustomization::CustomizeMetadataCategory::__anona0e764f90b02()
```

Лямбда AST · строки 256–256

```
256 Захват лямбды — [this]
256 Возвращает bIsMetadataReadOnly ? FAppStyle::Get().GetBrush("PropertyWindow.Locked") : FAppStyle::Get().GetBrush("PropertyWindow.Unlocked")
```

<a id="sym-859402"></a>

## FCineAssemblyCustomization::CustomizeMetadataCategory::__anona0e764f90c02

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyToolsEditor/Private/CineAssemblyCustomization.cpp, строка 283 · function

```
FCineAssemblyCustomization::CustomizeMetadataCategory::__anona0e764f90c02()
```

Лямбда AST · строки 283–287

```
282 Захват лямбды — [this]
284 Объявляет — constexpr int32 ReadOnlyWidgetIndex = 0;
285 Объявляет — constexpr int32 ReadWriteWidgetIndex = 1;
286 Возвращает bIsMetadataReadOnly ? ReadOnlyWidgetIndex : ReadWriteWidgetIndex
```

<a id="sym-859403"></a>

## FCineAssemblyCustomization::CustomizeMetadataCategory::__anona0e764f90d02

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyToolsEditor/Private/CineAssemblyCustomization.cpp, строка 295 · function

```
FCineAssemblyCustomization::CustomizeMetadataCategory::__anona0e764f90d02()
```

Лямбда AST · строки 295–299

```
294 Захват лямбды — [this, MetadataDesc]
296 Объявляет — FString Value;
297 Вызывает CustomizedCineAssembly->GetMetadataAsString(MetadataDesc.Key, Value)
298 Возвращает FText::FromString(Value)
```

<a id="sym-859404"></a>

## FCineAssemblyCustomization::MakeMetadataWidget

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyToolsEditor/Private/CineAssemblyCustomization.cpp, строка 308 · function

```
TSharedRef<SWidget> FCineAssemblyCustomization::MakeMetadataWidget(IDetailLayoutBuilder & DetailBuilder,const FAssemblyMetadataDesc & MetadataDesc)
```

AST · строки 308–431

```
310 Объявляет — auto WrapWidgetInMetadataLink = [this, &MetadataDesc](TSharedRef<SWidget> WidgetToWrap) -> TSharedRef<SWidget> { if (bIsBeingConfigured) { return SNew(SAssemblyMetadataLink, CustomizedCineAssembly, MetadataDesc.Key) .EvaluateTokens(true) [ WidgetToWrap ]; } return WidgetToWrap; };
323 Выбор ветви — switch (MetadataDesc.Type)
325   Ветка ECineAssemblyMetadataType::String
326     Возвращает WrapWidgetInMetadataLink( SNew(SBox) .MaxDesiredHeight(120.0f) [ MakeStringValueWidget(MetadataDesc) ] )
333   Ветка ECineAssemblyMetadataType::Bool
334     Возвращает SNew(SCheckBox) .IsChecked_Lambda([this, MetadataDesc]() { bool Value; if (!CustomizedCineAssembly->GetMetadataAsBool(MetadataDesc.Key, Value)) { Value = MetadataDesc.DefaultValue.Get<bool>(); } return Value ? ECheckBoxState::Checked : ECheckBoxState::Unchecked; }) .OnCheckStateChanged_Lambda([this, MetadataDesc](ECheckBoxState CheckBoxState) { const bool Value = (CheckBoxState == ECheckBoxState::Checked); CustomizedCineAssembly->SetMetadataAsBool(MetadataDesc.Key, Value); })
349   Ветка ECineAssemblyMetadataType::Integer
350     Возвращает SNew(SNumericEntryBox<int32>) .Font(FAppStyle::GetFontStyle(TEXT("PropertyWindow.NormalFont"))) .TypeInterface(LeadingZeroTypeInterface) .Value_Lambda([this, MetadataDesc]() { int32 Value; if (!CustomizedCineAssembly->GetMetadataAsInteger(MetadataDesc.Key, Value)) { Value = MetadataDesc.DefaultValue.Get<int32>(); } return Value; }) .OnValueChanged_Lambda([this, MetadataDesc](int32 InValue) { // In order to preserve the desired number of leading zeroes, the integer value is converted to a string using the type interface // and then stored in the assembly as string metadata. const FString ValueString = LeadingZeroTypeInterface->ToString(InValue); CustomizedCineAssembly->SetMetadataAsString(MetadataDesc.Key, ValueString); })
369   Ветка ECineAssemblyMetadataType::Float
370     Возвращает SNew(SNumericEntryBox<float>) .Font(FAppStyle::GetFontStyle(TEXT("PropertyWindow.NormalFont"))) .Value_Lambda([this, MetadataDesc]() { float Value; if (!CustomizedCineAssembly->GetMetadataAsFloat(MetadataDesc.Key, Value)) { Value = MetadataDesc.DefaultValue.Get<float>(); } return Value; }) .OnValueChanged_Lambda([this, MetadataDesc](float InValue) { CustomizedCineAssembly->SetMetadataAsFloat(MetadataDesc.Key, InValue); })
385   Ветка ECineAssemblyMetadataType::AssetPath
386     Возвращает WrapWidgetInMetadataLink( SNew(SObjectPropertyEntryBox) .AllowedClass(!MetadataDesc.AssetClass.IsNull() ? MetadataDesc.AssetClass.ResolveClass() : UObject::StaticClass()) .ThumbnailPool(DetailBuilder.GetThumbnailPool()) .AllowCreate(true) .ObjectPath_Lambda([this, MetadataDesc]() { FString Value; if (!CustomizedCineAssembly->GetMetadataAsString(MetadataDesc.Key, Value)) { Value = MetadataDesc.DefaultValue.Get<FString>(); } return Value; }) .OnObjectChanged_Lambda([this, MetadataDesc](const FAssetData& InAssetData) { CustomizedCineAssembly->SetMetadataAsString(MetadataDesc.Key, InAssetData.GetObjectPathString()); }) )
405   Ветка ECineAssemblyMetadataType::CineAssembly
406     Возвращает WrapWidgetInMetadataLink( SNew(SObjectPropertyEntryBox) .AllowedClass(UCineAssembly::StaticClass()) .ThumbnailPool(DetailBuilder.GetThumbnailPool()) .AllowCreate(true) .OnShouldFilterAsset_Raw(this, &FCineAssemblyCustomization::ShouldFilterAssetBySchema, MetadataDesc.SchemaType) .ObjectPath_Lambda([this, MetadataDesc]() { FString Value; if (!CustomizedCineAssembly->GetMetadataAsString(MetadataDesc.Key, Value)) { Value = MetadataDesc.DefaultValue.Get<FString>(); } return Value; }) .OnObjectChanged_Lambda([this, MetadataDesc](const FAssetData& InAssetData) { CustomizedCineAssembly->SetMetadataAsString(MetadataDesc.Key, InAssetData.GetObjectPathString()); }) )
426   Ветка default
427     Вызывает checkNoEntry()
430 Возвращает SNullWidget::NullWidget
```

<a id="sym-859405"></a>

## FCineAssemblyCustomization::MakeMetadataWidget::__anona0e764f90e02

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyToolsEditor/Private/CineAssemblyCustomization.cpp, строка 311 · function

```
TSharedRef<SWidget> FCineAssemblyCustomization::MakeMetadataWidget::__anona0e764f90e02(TSharedRef<SWidget> WidgetToWrap)
```

Лямбда AST · строки 311–321

```
310 Захват лямбды — [this, &MetadataDesc]
312 Если (bIsBeingConfigured)
314   Возвращает SNew(SAssemblyMetadataLink, CustomizedCineAssembly, MetadataDesc.Key) .EvaluateTokens(true) [ WidgetToWrap ]
320 Возвращает WidgetToWrap
```

<a id="sym-859406"></a>

## FCineAssemblyCustomization::MakeMetadataWidget::__anona0e764f90f02

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyToolsEditor/Private/CineAssemblyCustomization.cpp, строка 336 · function

```
FCineAssemblyCustomization::MakeMetadataWidget::__anona0e764f90f02()
```

Лямбда AST · строки 336–343

```
335 Захват лямбды — [this, MetadataDesc]
337 Объявляет — bool Value;
338 Если (!CustomizedCineAssembly->GetMetadataAsBool(MetadataDesc.Key, Value))
340   Записывает в Value значение MetadataDesc.DefaultValue.Get<bool>()
342 Возвращает Value ? ECheckBoxState::Checked : ECheckBoxState::Unchecked
```

<a id="sym-859407"></a>

## FCineAssemblyCustomization::MakeMetadataWidget::__anona0e764f91002

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyToolsEditor/Private/CineAssemblyCustomization.cpp, строка 345 · function

```
FCineAssemblyCustomization::MakeMetadataWidget::__anona0e764f91002(ECheckBoxState CheckBoxState)
```

Лямбда AST · строки 345–348

```
344 Захват лямбды — [this, MetadataDesc]
346 Объявляет — const bool Value = (CheckBoxState == ECheckBoxState::Checked);
347 Вызывает CustomizedCineAssembly->SetMetadataAsBool(MetadataDesc.Key, Value)
```

<a id="sym-859408"></a>

## FCineAssemblyCustomization::MakeMetadataWidget::__anona0e764f91102

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyToolsEditor/Private/CineAssemblyCustomization.cpp, строка 354 · function

```
FCineAssemblyCustomization::MakeMetadataWidget::__anona0e764f91102()
```

Лямбда AST · строки 354–361

```
353 Захват лямбды — [this, MetadataDesc]
355 Объявляет — int32 Value;
356 Если (!CustomizedCineAssembly->GetMetadataAsInteger(MetadataDesc.Key, Value))
358   Записывает в Value значение MetadataDesc.DefaultValue.Get<int32>()
360 Возвращает Value
```

<a id="sym-859409"></a>

## FCineAssemblyCustomization::MakeMetadataWidget::__anona0e764f91202

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyToolsEditor/Private/CineAssemblyCustomization.cpp, строка 363 · function

```
FCineAssemblyCustomization::MakeMetadataWidget::__anona0e764f91202(int32 InValue)
```

Лямбда AST · строки 363–368

```
362 Захват лямбды — [this, MetadataDesc]
366 Объявляет — const FString ValueString = LeadingZeroTypeInterface->ToString(InValue);
367 Вызывает CustomizedCineAssembly->SetMetadataAsString(MetadataDesc.Key, ValueString)
```

<a id="sym-859410"></a>

## FCineAssemblyCustomization::MakeMetadataWidget::__anona0e764f91302

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyToolsEditor/Private/CineAssemblyCustomization.cpp, строка 373 · function

```
FCineAssemblyCustomization::MakeMetadataWidget::__anona0e764f91302()
```

Лямбда AST · строки 373–380

```
372 Захват лямбды — [this, MetadataDesc]
374 Объявляет — float Value;
375 Если (!CustomizedCineAssembly->GetMetadataAsFloat(MetadataDesc.Key, Value))
377   Записывает в Value значение MetadataDesc.DefaultValue.Get<float>()
379 Возвращает Value
```

<a id="sym-859411"></a>

## FCineAssemblyCustomization::MakeMetadataWidget::__anona0e764f91402

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyToolsEditor/Private/CineAssemblyCustomization.cpp, строка 382 · function

```
FCineAssemblyCustomization::MakeMetadataWidget::__anona0e764f91402(float InValue)
```

Лямбда AST · строки 382–384

```
381 Захват лямбды — [this, MetadataDesc]
383 Вызывает CustomizedCineAssembly->SetMetadataAsFloat(MetadataDesc.Key, InValue)
```

<a id="sym-859412"></a>

## FCineAssemblyCustomization::MakeMetadataWidget::__anona0e764f91502

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyToolsEditor/Private/CineAssemblyCustomization.cpp, строка 392 · function

```
FCineAssemblyCustomization::MakeMetadataWidget::__anona0e764f91502()
```

Лямбда AST · строки 392–399

```
391 Захват лямбды — [this, MetadataDesc]
393 Объявляет — FString Value;
394 Если (!CustomizedCineAssembly->GetMetadataAsString(MetadataDesc.Key, Value))
396   Записывает в Value значение MetadataDesc.DefaultValue.Get<FString>()
398 Возвращает Value
```

<a id="sym-859413"></a>

## FCineAssemblyCustomization::MakeMetadataWidget::__anona0e764f91602

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyToolsEditor/Private/CineAssemblyCustomization.cpp, строка 401 · function

```
FCineAssemblyCustomization::MakeMetadataWidget::__anona0e764f91602(const FAssetData& InAssetData)
```

Лямбда AST · строки 401–403

```
400 Захват лямбды — [this, MetadataDesc]
402 Вызывает CustomizedCineAssembly->SetMetadataAsString(MetadataDesc.Key, InAssetData.GetObjectPathString())
```

<a id="sym-859414"></a>

## FCineAssemblyCustomization::MakeMetadataWidget::__anona0e764f91702

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyToolsEditor/Private/CineAssemblyCustomization.cpp, строка 413 · function

```
FCineAssemblyCustomization::MakeMetadataWidget::__anona0e764f91702()
```

Лямбда AST · строки 413–420

```
412 Захват лямбды — [this, MetadataDesc]
414 Объявляет — FString Value;
415 Если (!CustomizedCineAssembly->GetMetadataAsString(MetadataDesc.Key, Value))
417   Записывает в Value значение MetadataDesc.DefaultValue.Get<FString>()
419 Возвращает Value
```

<a id="sym-859415"></a>

## FCineAssemblyCustomization::MakeMetadataWidget::__anona0e764f91802

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyToolsEditor/Private/CineAssemblyCustomization.cpp, строка 422 · function

```
FCineAssemblyCustomization::MakeMetadataWidget::__anona0e764f91802(const FAssetData& InAssetData)
```

Лямбда AST · строки 422–424

```
421 Захват лямбды — [this, MetadataDesc]
423 Вызывает CustomizedCineAssembly->SetMetadataAsString(MetadataDesc.Key, InAssetData.GetObjectPathString())
```

<a id="sym-859416"></a>

## FCineAssemblyCustomization::MakeStringValueWidget

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyToolsEditor/Private/CineAssemblyCustomization.cpp, строка 433 · function

```
TSharedRef<SWidget> FCineAssemblyCustomization::MakeStringValueWidget(const FAssemblyMetadataDesc & MetadataDesc)
```

AST · строки 433–478

```
435 Объявляет — TSharedPtr<SWidget> StringValueWidget;
436 Если (!MetadataDesc.bEvaluateTokens)
438   Записывает в StringValueWidget значение SNew(SMultiLineEditableTextBox) .Font(FAppStyle::GetFontStyle(TEXT("PropertyWindow.NormalFont"))) .AutoWrapText(true) .Text_Lambda([this, MetadataDesc]() { FString Value; if (!CustomizedCineAssembly->GetMetadataAsString(MetadataDesc.Key, Value)) { Value = MetadataDesc.DefaultValue.Get<FString>(); } return FText::FromString(Value); }) .OnTextCommitted_Lambda([this, MetadataDesc](const FText& InText, ETextCommit::Type InCommitType) { CustomizedCineAssembly->SetMetadataAsString(MetadataDesc.Key, InText.ToString()); })
455 Иначе
457   Записывает в StringValueWidget значение SNew(SNamingTokensEditableTextBox) .AllowMultiLine(true) .Contexts({ NamingTokenContext.Get() }) .FilterArgs(FilterArgs) .EvaluationFrequency(1.0f) .ShowUnsetTokenWarning(true) .Text_Lambda([this, &MetadataDesc]() -> FText { return GetMetadataTokenStringValue(MetadataDesc.Key); }) .OnTextCommitted_Lambda([this, &MetadataDesc](const FText& InText, ETextCommit::Type InCommitType) { SetMetadataTokenStringValue(MetadataDesc.Key, InText, ETemplateStringType::Template); }) .OnTokenizedTextEvaluated_Lambda([this, &MetadataDesc](const FText& InText) { SetMetadataTokenStringValue(MetadataDesc.Key, InText, ETemplateStringType::Resolved); })
477 Возвращает StringValueWidget.ToSharedRef()
```

<a id="sym-859417"></a>

## FCineAssemblyCustomization::MakeStringValueWidget::__anona0e764f91902

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyToolsEditor/Private/CineAssemblyCustomization.cpp, строка 442 · function

```
FCineAssemblyCustomization::MakeStringValueWidget::__anona0e764f91902()
```

Лямбда AST · строки 442–449

```
441 Захват лямбды — [this, MetadataDesc]
443 Объявляет — FString Value;
444 Если (!CustomizedCineAssembly->GetMetadataAsString(MetadataDesc.Key, Value))
446   Записывает в Value значение MetadataDesc.DefaultValue.Get<FString>()
448 Возвращает FText::FromString(Value)
```

<a id="sym-859418"></a>

## FCineAssemblyCustomization::MakeStringValueWidget::__anona0e764f91a02

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyToolsEditor/Private/CineAssemblyCustomization.cpp, строка 451 · function

```
FCineAssemblyCustomization::MakeStringValueWidget::__anona0e764f91a02(const FText& InText, ETextCommit::Type InCommitType)
```

Лямбда AST · строки 451–453

```
450 Захват лямбды — [this, MetadataDesc]
452 Вызывает CustomizedCineAssembly->SetMetadataAsString(MetadataDesc.Key, InText.ToString())
```

<a id="sym-859419"></a>

## FCineAssemblyCustomization::MakeStringValueWidget::__anona0e764f91b02

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyToolsEditor/Private/CineAssemblyCustomization.cpp, строка 464 · function

```
FText FCineAssemblyCustomization::MakeStringValueWidget::__anona0e764f91b02()
```

Лямбда AST · строки 464–466

```
463 Захват лямбды — [this, &MetadataDesc]
465 Возвращает GetMetadataTokenStringValue(MetadataDesc.Key)
```

<a id="sym-859420"></a>

## FCineAssemblyCustomization::MakeStringValueWidget::__anona0e764f91c02

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyToolsEditor/Private/CineAssemblyCustomization.cpp, строка 468 · function

```
FCineAssemblyCustomization::MakeStringValueWidget::__anona0e764f91c02(const FText& InText, ETextCommit::Type InCommitType)
```

Лямбда AST · строки 468–470

```
467 Захват лямбды — [this, &MetadataDesc]
469 Вызывает SetMetadataTokenStringValue(MetadataDesc.Key, InText, ETemplateStringType::Template)
```

<a id="sym-859421"></a>

## FCineAssemblyCustomization::MakeStringValueWidget::__anona0e764f91d02

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyToolsEditor/Private/CineAssemblyCustomization.cpp, строка 472 · function

```
FCineAssemblyCustomization::MakeStringValueWidget::__anona0e764f91d02(const FText& InText)
```

Лямбда AST · строки 472–474

```
471 Захват лямбды — [this, &MetadataDesc]
473 Вызывает SetMetadataTokenStringValue(MetadataDesc.Key, InText, ETemplateStringType::Resolved)
```

<a id="sym-859422"></a>

## FCineAssemblyCustomization::ShouldFilterAssetBySchema

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyToolsEditor/Private/CineAssemblyCustomization.cpp, строка 480 · function

```
bool FCineAssemblyCustomization::ShouldFilterAssetBySchema(const FAssetData & InAssetData,FSoftObjectPath Schema)
```

AST · строки 480–492

```
482 Если (Schema.IsValid())
484   Объявляет — const FAssetDataTagMapSharedView::FFindTagResult AssemblyType = InAssetData.TagsAndValues.FindTag(UCineAssembly::AssetRegistryTag_AssemblyType);
485   Если (AssemblyType.IsSet())
487     Возвращает !AssemblyType.GetValue().Equals(Schema.GetAssetName())
489   Возвращает true
491 Возвращает false
```

<a id="sym-859423"></a>

## FCineAssemblyCustomization::BuildProductionNameMenu

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyToolsEditor/Private/CineAssemblyCustomization.cpp, строка 494 · function

```
TSharedRef<SWidget> FCineAssemblyCustomization::BuildProductionNameMenu()
```

AST · строки 494–536

```
496 Объявляет — FMenuBuilder MenuBuilder(true, nullptr);
499 Объявляет — FName NoActiveProductionName = NAME_None;
500 Вызывает MenuBuilder.AddMenuEntry( FText::FromName(NoActiveProductionName), FText::FromName(NoActiveProductionName), FSlateIcon(), FUIAction(FExecuteAction::CreateLambda([this]() { CustomizedCineAssembly->Modify(); CustomizedCineAssembly->Production = FGuid(); CustomizedCineAssembly->ProductionName = TEXT("None"); })), NAME_None, EUserInterfaceActionType::None )
514 Объявляет — const UProductionSettings* const ProductionSettings = GetDefault<UProductionSettings>();
517 Объявляет — const TArray<FCinematicProduction> Productions = ProductionSettings->GetProductions();
518 Перебор — for (const FCinematicProduction& Production : Productions)
520   Вызывает MenuBuilder.AddMenuEntry( FText::FromString(Production.ProductionName), FText::FromString(Production.ProductionName), FSlateIcon(), FUIAction(FExecuteAction::CreateLambda([this, Production]() { CustomizedCineAssembly->Modify(); CustomizedCineAssembly->Production = Production.ProductionID; CustomizedCineAssembly->ProductionName = Production.ProductionName; })), NAME_None, EUserInterfaceActionType::None )
535 Возвращает MenuBuilder.MakeWidget()
```

<a id="sym-859424"></a>

## FCineAssemblyCustomization::BuildProductionNameMenu::__anona0e764f91e02

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyToolsEditor/Private/CineAssemblyCustomization.cpp, строка 505 · function

```
FCineAssemblyCustomization::BuildProductionNameMenu::__anona0e764f91e02()
```

Лямбда AST · строки 505–509

```
504 Захват лямбды — [this]
506 Вызывает CustomizedCineAssembly->Modify()
507 Записывает в CustomizedCineAssembly->Production значение FGuid()
508 Записывает в CustomizedCineAssembly->ProductionName значение TEXT("None")
```

<a id="sym-859425"></a>

## FCineAssemblyCustomization::BuildProductionNameMenu::__anona0e764f91f02

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyToolsEditor/Private/CineAssemblyCustomization.cpp, строка 525 · function

```
FCineAssemblyCustomization::BuildProductionNameMenu::__anona0e764f91f02()
```

Лямбда AST · строки 525–529

```
524 Захват лямбды — [this, Production]
526 Вызывает CustomizedCineAssembly->Modify()
527 Записывает в CustomizedCineAssembly->Production значение Production.ProductionID
528 Записывает в CustomizedCineAssembly->ProductionName значение Production.ProductionName
```

<a id="sym-859426"></a>

## FCineAssemblyCustomization::GetMetadataTokenStringValue

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyToolsEditor/Private/CineAssemblyCustomization.cpp, строка 538 · function

```
FText FCineAssemblyCustomization::GetMetadataTokenStringValue(const FString & InMetadataKey) const
```

AST · строки 538–546

```
540 Объявляет — FTemplateString Value;
541 Если (CustomizedCineAssembly->GetMetadataAsTokenString(InMetadataKey, Value))
543   Возвращает FText::FromString(Value.Template)
545 Возвращает FText::GetEmpty()
```

<a id="sym-859427"></a>

## FCineAssemblyCustomization::SetMetadataTokenStringValue

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyToolsEditor/Private/CineAssemblyCustomization.cpp, строка 548 · function

```
void FCineAssemblyCustomization::SetMetadataTokenStringValue(const FString & InMetadataKey,const FText & InValue,ETemplateStringType InTemplateStringType)
```

AST · строки 548–563

```
550 Объявляет — FTemplateString TemplateString;
551 Вызывает CustomizedCineAssembly->GetMetadataAsTokenString(InMetadataKey, TemplateString)
553 Если (InTemplateStringType == ETemplateStringType::Template)
555   Записывает в TemplateString.Template значение InValue.ToString()
557 Иначе
557   Если (InTemplateStringType == ETemplateStringType::Resolved)
559     Записывает в TemplateString.Resolved значение InValue
562 Вызывает CustomizedCineAssembly->SetMetadataAsTokenString(InMetadataKey, TemplateString)
```

<a id="sym-859428"></a>

## FCineAssemblyCustomization::CustomizeManagedAssetsCategory

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyToolsEditor/Private/CineAssemblyCustomization.cpp, строка 565 · function

```
void FCineAssemblyCustomization::CustomizeManagedAssetsCategory(IDetailLayoutBuilder & DetailBuilder)
```

AST · строки 565–583

```
567 Если (!bIsBeingConfigured)
569   Завершает вызов без значения
572 Если (CustomizedCineAssembly->SubAssemblies.IsEmpty() && CustomizedCineAssembly->AssociatedAssets.IsEmpty())
574   Завершает вызов без значения
577 Объявляет — IDetailCategoryBuilder& Category = DetailBuilder.EditCategory("ManagedAssets", LOCTEXT("ManagedAssetsCategory", "Managed Assets"));
579 Вызывает ManagedAssetRowTokenContexts.Reset()
581 Объявляет — constexpr int32 StartingDepth = 1;
582 Вызывает AddAssetRowsRecursive(Category, CustomizedCineAssembly, StartingDepth)
```

<a id="sym-859429"></a>

## FCineAssemblyCustomization::AddAssetRowsRecursive

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyToolsEditor/Private/CineAssemblyCustomization.cpp, строка 585 · function

```
void FCineAssemblyCustomization::AddAssetRowsRecursive(IDetailCategoryBuilder & Category,UCineAssembly * Assembly,int32 Depth)
```

AST · строки 585–602

```
587 Если (!Assembly)
589   Завершает вызов без значения
592 Перебор — for (UCineAssembly* SubAssembly : Assembly->GetSubAssemblies())
594   Вызывает AddSubAssemblyRow(Category, SubAssembly, Depth)
595   Вызывает AddAssetRowsRecursive(Category, SubAssembly, Depth + 1)
598 Перебор — for (const FAssemblyAssociatedAssetDesc& AssetDesc : Assembly->AssociatedAssets)
600   Вызывает AddAssociatedAssetRow(Category, Assembly, AssetDesc.AssetID, Depth)
```

<a id="sym-859430"></a>

## FCineAssemblyCustomization::AddSubAssemblyRow

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyToolsEditor/Private/CineAssemblyCustomization.cpp, строка 604 · function

```
void FCineAssemblyCustomization::AddSubAssemblyRow(IDetailCategoryBuilder & Category,UCineAssembly * SubAssembly,int32 Depth)
```

AST · строки 604–685

```
606 Объявляет — using namespace UE::CineAssemblyTools::Private;
608 Если (!SubAssembly)
610   Завершает вызов без значения
613 Объявляет — UCineAssembly* RootAssembly = CustomizedCineAssembly;
616 Объявляет — TStrongObjectPtr<UCineAssemblyNamingTokensContext>& RowContext = ManagedAssetRowTokenContexts.Emplace_GetRef(NewObject<UCineAssemblyNamingTokensContext>());
617 Записывает в RowContext->Assembly значение SubAssembly
619 Объявляет — const float IndentAmount = FMath::Max(0, Depth - 1) * AssetRowIndentWidth;
621 Объявляет — TSharedRef<SHorizontalBox> SubAssemblyRow = SNew(SHorizontalBox) .IsEnabled_Lambda([SubAssembly, RootAssembly]() { return IsAncestryEnabled(SubAssembly->GetParentAssembly().Get(), RootAssembly); }) // Checkbox to control the SubAssembly's bShouldCreate property
		+ SHorizontalBox::Slot()
			.AutoWidth()
			.VAlign(VAlign_Center)
			.Padding(FMargin(IndentAmount, 0.0f, 6.0f, 0.0f))
			[
				SNew(SCheckBox)
					.IsChecked_Lambda([SubAssembly]() { return SubAssembly->bShouldCreate ? ECheckBoxState::Checked : ECheckBoxState::Unchecked; })
					.OnCheckStateChanged_Lambda([SubAssembly](ECheckBoxState CheckBoxState) { SubAssembly->bShouldCreate = (CheckBoxState == ECheckBoxState::Checked); })
			]

		// Naming Tokens TextBox to display the SubAssembly's name + SHorizontalBox::Slot() .FillWidth(1.0f) .VAlign(VAlign_Center) [ SNew(SNamingTokensEditableTextBox) .Contexts({ RowContext.Get() }) .FilterArgs(FilterArgs) .EvaluationFrequency(1.0f) .ShowUnsetTokenWarning(true) .Text_Lambda([SubAssembly]() { return FText::FromString(SubAssembly->AssemblyName.Template); }) .OnTextCommitted_Lambda([SubAssembly](const FText& InText, ETextCommit::Type) { SubAssembly->AssemblyName.Template = InText.ToString(); }) .OnTokenizedTextEvaluated_Lambda([SubAssembly](const FText& InText) { SubAssembly->AssemblyName.Resolved = InText; }) ] // TextBlock to display the SubAssembly's label
		+ SHorizontalBox::Slot()
			.AutoWidth()
			.VAlign(VAlign_Center)
			.Padding(FMargin(8.0f, 0.0f, 0.0f, 0.0f))
			[
				// Fixed-width box so every row's label starts at the same x-position, giving a clean column appearance SNew(SBox) .MinDesiredWidth(AssetRowLabelColumnWidth) .HAlign(HAlign_Left) [ SNew(STextBlock) .Font(FCoreStyle::GetDefaultFontStyle("Italic", 10)) .ColorAndOpacity(FLinearColor(1.0f, 1.0f, 1.0f, 0.3f)) .Text_Lambda([SubAssembly]() -> FText { const FName Label = SubAssembly->GetLabel(); return Label.IsNone() ? FText::GetEmpty() : FText::Format(LOCTEXT("LabelOnly", "[{0}]"), FText::FromName(Label)); }) ] ];
672 Операция — Category.AddCustomRow(FText::GetEmpty()) .WholeRowContent() .HAlign(HAlign_Fill) [ // Wrap row content in an SBorder to handle right-click to summon the metadata edit menu SNew(SBorder) .BorderImage(FAppStyle::GetBrush("NoBorder")) .Padding(0.0f) .OnMouseButtonUp(this, &FCineAssemblyCustomization::OnSubAssemblyRowClicked, SubAssembly) [ SubAssemblyRow ] ]
```

<a id="sym-859431"></a>

## FCineAssemblyCustomization::AddSubAssemblyRow::__anona0e764f92002

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyToolsEditor/Private/CineAssemblyCustomization.cpp, строка 622 · function

```
FCineAssemblyCustomization::AddSubAssemblyRow::__anona0e764f92002()
```

Лямбда AST · строки 622–622

```
622 Захват лямбды — [SubAssembly, RootAssembly]
622 Возвращает IsAncestryEnabled(SubAssembly->GetParentAssembly().Get(), RootAssembly)
```

<a id="sym-859432"></a>

## FCineAssemblyCustomization::AddSubAssemblyRow::__anona0e764f92102

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyToolsEditor/Private/CineAssemblyCustomization.cpp, строка 631 · function

```
FCineAssemblyCustomization::AddSubAssemblyRow::__anona0e764f92102()
```

Лямбда AST · строки 631–631

```
631 Захват лямбды — [SubAssembly]
631 Возвращает SubAssembly->bShouldCreate ? ECheckBoxState::Checked : ECheckBoxState::Unchecked
```

<a id="sym-859433"></a>

## FCineAssemblyCustomization::AddSubAssemblyRow::__anona0e764f92202

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyToolsEditor/Private/CineAssemblyCustomization.cpp, строка 632 · function

```
FCineAssemblyCustomization::AddSubAssemblyRow::__anona0e764f92202(ECheckBoxState CheckBoxState)
```

Лямбда AST · строки 632–632

```
632 Захват лямбды — [SubAssembly]
632 Записывает в SubAssembly->bShouldCreate значение (CheckBoxState == ECheckBoxState::Checked)
```

<a id="sym-859434"></a>

## FCineAssemblyCustomization::AddSubAssemblyRow::__anona0e764f92302

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyToolsEditor/Private/CineAssemblyCustomization.cpp, строка 645 · function

```
FCineAssemblyCustomization::AddSubAssemblyRow::__anona0e764f92302()
```

Лямбда AST · строки 645–645

```
645 Захват лямбды — [SubAssembly]
645 Возвращает FText::FromString(SubAssembly->AssemblyName.Template)
```

<a id="sym-859435"></a>

## FCineAssemblyCustomization::AddSubAssemblyRow::__anona0e764f92402

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyToolsEditor/Private/CineAssemblyCustomization.cpp, строка 646 · function

```
FCineAssemblyCustomization::AddSubAssemblyRow::__anona0e764f92402(const FText& InText, ETextCommit::Type)
```

Лямбда AST · строки 646–646

```
646 Захват лямбды — [SubAssembly]
646 Записывает в SubAssembly->AssemblyName.Template значение InText.ToString()
```

<a id="sym-859436"></a>

## FCineAssemblyCustomization::AddSubAssemblyRow::__anona0e764f92502

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyToolsEditor/Private/CineAssemblyCustomization.cpp, строка 647 · function

```
FCineAssemblyCustomization::AddSubAssemblyRow::__anona0e764f92502(const FText& InText)
```

Лямбда AST · строки 647–647

```
647 Захват лямбды — [SubAssembly]
647 Записывает в SubAssembly->AssemblyName.Resolved значение InText
```

<a id="sym-859437"></a>

## FCineAssemblyCustomization::AddSubAssemblyRow::__anona0e764f92602

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyToolsEditor/Private/CineAssemblyCustomization.cpp, строка 665 · function

```
FText FCineAssemblyCustomization::AddSubAssemblyRow::__anona0e764f92602()
```

Лямбда AST · строки 665–668

```
664 Захват лямбды — [SubAssembly]
666 Объявляет — const FName Label = SubAssembly->GetLabel();
667 Возвращает Label.IsNone() ? FText::GetEmpty() : FText::Format(LOCTEXT("LabelOnly", "[{0}]"), FText::FromName(Label))
```

<a id="sym-859438"></a>

## FCineAssemblyCustomization::AddAssociatedAssetRow

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyToolsEditor/Private/CineAssemblyCustomization.cpp, строка 687 · function

```
void FCineAssemblyCustomization::AddAssociatedAssetRow(IDetailCategoryBuilder & Category,UCineAssembly * OwnerAssembly,const FGuid & AssetID,int32 Depth)
```

AST · строки 687–801

```
689 Объявляет — using namespace UE::CineAssemblyTools::Private;
691 Если (!OwnerAssembly)
693   Завершает вызов без значения
696 Объявляет — UCineAssembly* RootAssembly = CustomizedCineAssembly;
699 Объявляет — TStrongObjectPtr<UCineAssemblyNamingTokensContext>& RowContext = ManagedAssetRowTokenContexts.Emplace_GetRef(NewObject<UCineAssemblyNamingTokensContext>());
700 Записывает в RowContext->Assembly значение OwnerAssembly
702 Объявляет — const float IndentAmount = FMath::Max(0, Depth - 1) * AssetRowIndentWidth;
705 Объявляет — auto FindAssetDesc = [OwnerAssembly, AssetID]() { return Algo::FindBy(OwnerAssembly->AssociatedAssets, AssetID, &FAssemblyAssociatedAssetDesc::AssetID); };
710 Объявляет — TSharedRef<SHorizontalBox> AssociatedAssetRow = SNew(SHorizontalBox) .IsEnabled_Lambda([OwnerAssembly, RootAssembly]() { return IsAncestryEnabled(OwnerAssembly, RootAssembly); }) // Checkbox to control the associated asset's bShouldCreate property
		+ SHorizontalBox::Slot()
			.AutoWidth()
			.VAlign(VAlign_Center)
			.Padding(FMargin(IndentAmount, 0.0f, 6.0f, 0.0f))
			[
				SNew(SCheckBox)
					.IsChecked_Lambda([FindAssetDesc]()
						{
							const FAssemblyAssociatedAssetDesc* Desc = FindAssetDesc();
							return (Desc && Desc->bShouldCreate) ? ECheckBoxState::Checked : ECheckBoxState::Unchecked;
						})
					.OnCheckStateChanged_Lambda([FindAssetDesc](ECheckBoxState CheckBoxState)
						{
							if (FAssemblyAssociatedAssetDesc* Desc = FindAssetDesc())
							{
								Desc->bShouldCreate = (CheckBoxState == ECheckBoxState::Checked);
							}
						})
			]

		// Naming Tokens TextBox to display the associated asset's name + SHorizontalBox::Slot() .FillWidth(1.0f) .VAlign(VAlign_Center) [ SNew(SNamingTokensEditableTextBox) .Contexts({ RowContext.Get() }) .FilterArgs(FilterArgs) .EvaluationFrequency(1.0f) .ShowUnsetTokenWarning(true) .Text_Lambda([FindAssetDesc]() { const FAssemblyAssociatedAssetDesc* Desc = FindAssetDesc(); return Desc ? FText::FromString(Desc->AssetName.Template) : FText::GetEmpty(); }) .OnTextCommitted_Lambda([FindAssetDesc](const FText& InText, ETextCommit::Type) { if (FAssemblyAssociatedAssetDesc* Desc = FindAssetDesc()) { Desc->AssetName.Template = InText.ToString(); } }) .OnTokenizedTextEvaluated_Lambda([FindAssetDesc](const FText& InText) { if (FAssemblyAssociatedAssetDesc* Desc = FindAssetDesc()) { Desc->AssetName.Resolved = InText; } }) ] // TextBlock to display the associated asset's label
		+ SHorizontalBox::Slot()
			.AutoWidth()
			.VAlign(VAlign_Center)
			.Padding(FMargin(8.0f, 0.0f, 0.0f, 0.0f))
			[
				// Fixed-width box so every row's label starts at the same x-position, giving a clean column appearance SNew(SBox) .MinDesiredWidth(AssetRowLabelColumnWidth) .HAlign(HAlign_Left) [ SNew(STextBlock) .Font(FCoreStyle::GetDefaultFontStyle("Italic", 10)) .ColorAndOpacity(FLinearColor(1.0f, 1.0f, 1.0f, 0.3f)) .Text_Lambda([FindAssetDesc]() -> FText { const FAssemblyAssociatedAssetDesc* Desc = FindAssetDesc(); const FName Label = Desc ? Desc->Label : NAME_None; return Label.IsNone() ? FText::GetEmpty() : FText::Format(LOCTEXT("LabelOnly", "[{0}]"), FText::FromName(Label)); }) ] ];
788 Операция — Category.AddCustomRow(FText::GetEmpty()) .WholeRowContent() .HAlign(HAlign_Fill) [ // Wrap row content in an SBorder to handle right-click to summon the Edit Label menu SNew(SBorder) .BorderImage(FAppStyle::GetBrush("NoBorder")) .Padding(0.0f) .OnMouseButtonUp(this, &FCineAssemblyCustomization::OnAssociatedAssetRowClicked, OwnerAssembly, AssetID) [ AssociatedAssetRow ] ]
```

<a id="sym-859439"></a>

## FCineAssemblyCustomization::AddAssociatedAssetRow::__anona0e764f92702

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyToolsEditor/Private/CineAssemblyCustomization.cpp, строка 706 · function

```
FCineAssemblyCustomization::AddAssociatedAssetRow::__anona0e764f92702()
```

Лямбда AST · строки 706–708

```
705 Захват лямбды — [OwnerAssembly, AssetID]
707 Возвращает Algo::FindBy(OwnerAssembly->AssociatedAssets, AssetID, &FAssemblyAssociatedAssetDesc::AssetID)
```

<a id="sym-859440"></a>

## FCineAssemblyCustomization::AddAssociatedAssetRow::__anona0e764f92802

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyToolsEditor/Private/CineAssemblyCustomization.cpp, строка 711 · function

```
FCineAssemblyCustomization::AddAssociatedAssetRow::__anona0e764f92802()
```

Лямбда AST · строки 711–711

```
711 Захват лямбды — [OwnerAssembly, RootAssembly]
711 Возвращает IsAncestryEnabled(OwnerAssembly, RootAssembly)
```

<a id="sym-859441"></a>

## FCineAssemblyCustomization::AddAssociatedAssetRow::__anona0e764f92902

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyToolsEditor/Private/CineAssemblyCustomization.cpp, строка 721 · function

```
FCineAssemblyCustomization::AddAssociatedAssetRow::__anona0e764f92902()
```

Лямбда AST · строки 721–724

```
720 Захват лямбды — [FindAssetDesc]
722 Объявляет — const FAssemblyAssociatedAssetDesc* Desc = FindAssetDesc();
723 Возвращает (Desc && Desc->bShouldCreate) ? ECheckBoxState::Checked : ECheckBoxState::Unchecked
```

<a id="sym-859442"></a>

## FCineAssemblyCustomization::AddAssociatedAssetRow::__anona0e764f92a02

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyToolsEditor/Private/CineAssemblyCustomization.cpp, строка 726 · function

```
FCineAssemblyCustomization::AddAssociatedAssetRow::__anona0e764f92a02(ECheckBoxState CheckBoxState)
```

Лямбда AST · строки 726–731

```
725 Захват лямбды — [FindAssetDesc]
727 Если (FAssemblyAssociatedAssetDesc* Desc = FindAssetDesc())
729   Записывает в Desc->bShouldCreate значение (CheckBoxState == ECheckBoxState::Checked)
```

<a id="sym-859443"></a>

## FCineAssemblyCustomization::AddAssociatedAssetRow::__anona0e764f92b02

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyToolsEditor/Private/CineAssemblyCustomization.cpp, строка 745 · function

```
FCineAssemblyCustomization::AddAssociatedAssetRow::__anona0e764f92b02()
```

Лямбда AST · строки 745–748

```
744 Захват лямбды — [FindAssetDesc]
746 Объявляет — const FAssemblyAssociatedAssetDesc* Desc = FindAssetDesc();
747 Возвращает Desc ? FText::FromString(Desc->AssetName.Template) : FText::GetEmpty()
```

<a id="sym-859444"></a>

## FCineAssemblyCustomization::AddAssociatedAssetRow::__anona0e764f92c02

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyToolsEditor/Private/CineAssemblyCustomization.cpp, строка 750 · function

```
FCineAssemblyCustomization::AddAssociatedAssetRow::__anona0e764f92c02(const FText& InText, ETextCommit::Type)
```

Лямбда AST · строки 750–755

```
749 Захват лямбды — [FindAssetDesc]
751 Если (FAssemblyAssociatedAssetDesc* Desc = FindAssetDesc())
753   Записывает в Desc->AssetName.Template значение InText.ToString()
```

<a id="sym-859445"></a>

## FCineAssemblyCustomization::AddAssociatedAssetRow::__anona0e764f92d02

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyToolsEditor/Private/CineAssemblyCustomization.cpp, строка 757 · function

```
FCineAssemblyCustomization::AddAssociatedAssetRow::__anona0e764f92d02(const FText& InText)
```

Лямбда AST · строки 757–762

```
756 Захват лямбды — [FindAssetDesc]
758 Если (FAssemblyAssociatedAssetDesc* Desc = FindAssetDesc())
760   Записывает в Desc->AssetName.Resolved значение InText
```

<a id="sym-859446"></a>

## FCineAssemblyCustomization::AddAssociatedAssetRow::__anona0e764f92e02

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyToolsEditor/Private/CineAssemblyCustomization.cpp, строка 780 · function

```
FText FCineAssemblyCustomization::AddAssociatedAssetRow::__anona0e764f92e02()
```

Лямбда AST · строки 780–784

```
779 Захват лямбды — [FindAssetDesc]
781 Объявляет — const FAssemblyAssociatedAssetDesc* Desc = FindAssetDesc();
782 Объявляет — const FName Label = Desc ? Desc->Label : NAME_None;
783 Возвращает Label.IsNone() ? FText::GetEmpty() : FText::Format(LOCTEXT("LabelOnly", "[{0}]"), FText::FromName(Label))
```

<a id="sym-859447"></a>

## FCineAssemblyCustomization::OnSubAssemblyRowClicked

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyToolsEditor/Private/CineAssemblyCustomization.cpp, строка 803 · function

```
FReply FCineAssemblyCustomization::OnSubAssemblyRowClicked(const FGeometry &,const FPointerEvent & MouseEvent,UCineAssembly * SubAssembly)
```

AST · строки 803–816

```
805 Объявляет — using namespace UE::CineAssemblyTools::Private;
807 Если (MouseEvent.GetEffectingButton() != EKeys::RightMouseButton || !SubAssembly)
809   Возвращает FReply::Unhandled()
812 Объявляет — TSharedRef<SWidget> EditPanel = FCineAssemblyMetadataWidgets::MakeEditMenuForAssembly(SubAssembly);
813 Вызывает PushEditContextMenu(MouseEvent, EditPanel)
815 Возвращает FReply::Handled()
```

<a id="sym-859448"></a>

## FCineAssemblyCustomization::OnAssociatedAssetRowClicked

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyToolsEditor/Private/CineAssemblyCustomization.cpp, строка 818 · function

```
FReply FCineAssemblyCustomization::OnAssociatedAssetRowClicked(const FGeometry &,const FPointerEvent & MouseEvent,UCineAssembly * OwnerAssembly,FGuid AssetID)
```

AST · строки 818–831

```
820 Объявляет — using namespace UE::CineAssemblyTools::Private;
822 Если (MouseEvent.GetEffectingButton() != EKeys::RightMouseButton || !OwnerAssembly)
824   Возвращает FReply::Unhandled()
827 Объявляет — TSharedRef<SWidget> EditPanel = FCineAssemblyMetadataWidgets::MakeEditMenuForAssociatedAsset(OwnerAssembly, AssetID);
828 Вызывает PushEditContextMenu(MouseEvent, EditPanel)
830 Возвращает FReply::Handled()
```

<a id="sym-859449"></a>

## FCineAssemblyCustomization::MakeInstance

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyToolsEditor/Private/CineAssemblyCustomization.h, строка 25 · prototype

```
TSharedRef<IDetailCustomization> FCineAssemblyCustomization::MakeInstance()
```

[Разбор связанной реализации](symbols-0860.md#sym-859388)

Комментарий исходника

```
Makes a new instance of this detail layout class for a specific detail view requesting it
```

<a id="sym-859450"></a>

## FCineAssemblyCustomization::CustomizeDetails

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyToolsEditor/Private/CineAssemblyCustomization.h, строка 28 · prototype

```
void FCineAssemblyCustomization::CustomizeDetails(IDetailLayoutBuilder & DetailBuilder)
```

[Разбор связанной реализации](symbols-0860.md#sym-859389)

Комментарий исходника

```
Makes a new instance of this detail layout class for a specific detail view requesting it */
static TSharedRef<IDetailCustomization> MakeInstance();

//~ Begin IDetailCustomization interface
```

<a id="sym-859451"></a>

## FCineAssemblyCustomization::CustomizeDefaultCategory

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyToolsEditor/Private/CineAssemblyCustomization.h, строка 33 · prototype

```
void FCineAssemblyCustomization::CustomizeDefaultCategory(IDetailLayoutBuilder & DetailBuilder)
```

[Разбор связанной реализации](symbols-0860.md#sym-859390)

Комментарий исходника

```
Utility functions to customize each of the categories
```

<a id="sym-859452"></a>

## FCineAssemblyCustomization::CustomizeMetadataCategory

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyToolsEditor/Private/CineAssemblyCustomization.h, строка 34 · prototype

```
void FCineAssemblyCustomization::CustomizeMetadataCategory(IDetailLayoutBuilder & DetailBuilder)
```

[Разбор связанной реализации](symbols-0860.md#sym-859396)

<a id="sym-859453"></a>

## FCineAssemblyCustomization::CustomizeManagedAssetsCategory

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyToolsEditor/Private/CineAssemblyCustomization.h, строка 35 · prototype

```
void FCineAssemblyCustomization::CustomizeManagedAssetsCategory(IDetailLayoutBuilder & DetailBuilder)
```

[Разбор связанной реализации](symbols-0860.md#sym-859428)

<a id="sym-859454"></a>

## FCineAssemblyCustomization::MakeMetadataWidget

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyToolsEditor/Private/CineAssemblyCustomization.h, строка 38 · prototype

```
TSharedRef<SWidget> FCineAssemblyCustomization::MakeMetadataWidget(IDetailLayoutBuilder & DetailBuilder,const FAssemblyMetadataDesc & MetadataDesc)
```

[Разбор связанной реализации](symbols-0860.md#sym-859404)

Комментарий исходника

```
Creates the appropriate widget for a metadata field based on its type
```

<a id="sym-859455"></a>

## FCineAssemblyCustomization::MakeStringValueWidget

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyToolsEditor/Private/CineAssemblyCustomization.h, строка 44 · prototype

```
TSharedRef<SWidget> FCineAssemblyCustomization::MakeStringValueWidget(const FAssemblyMetadataDesc & MetadataDesc)
```

[Разбор связанной реализации](symbols-0860.md#sym-859416)

Комментарий исходника

```
Given a FAssemblyMetadataDesc, makes a STemplateStringEditableTextBox for a string value that has bEvaluateTokens set to true,
and a SMultiLineEditableTextBox for a string value that has bEvaluateTokens set to false.
```

<a id="sym-859456"></a>

## FCineAssemblyCustomization::BuildProductionNameMenu

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyToolsEditor/Private/CineAssemblyCustomization.h, строка 47 · prototype

```
TSharedRef<SWidget> FCineAssemblyCustomization::BuildProductionNameMenu()
```

[Разбор связанной реализации](symbols-0860.md#sym-859423)

Комментарий исходника

```
Builds the drop-down menu list of productions
```

<a id="sym-859457"></a>

## FCineAssemblyCustomization::ShouldFilterAssetBySchema

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyToolsEditor/Private/CineAssemblyCustomization.h, строка 50 · prototype

```
bool FCineAssemblyCustomization::ShouldFilterAssetBySchema(const FAssetData & InAssetData,FSoftObjectPath Schema)
```

[Разбор связанной реализации](symbols-0860.md#sym-859422)

Комментарий исходника

```
Determines whether the input asset should be filtered out of an object picker widget, based on whether it is of the input schema type
```

<a id="sym-859458"></a>

## FCineAssemblyCustomization::GetMetadataTokenStringValue

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyToolsEditor/Private/CineAssemblyCustomization.h, строка 60 · prototype

```
FText FCineAssemblyCustomization::GetMetadataTokenStringValue(const FString & InMetadataKey) const
```

[Разбор связанной реализации](symbols-0860.md#sym-859426)

Комментарий исходника

```
Returns the template text for a token string metadata property
```

<a id="sym-859459"></a>

## FCineAssemblyCustomization::SetMetadataTokenStringValue

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyToolsEditor/Private/CineAssemblyCustomization.h, строка 63 · prototype

```
void FCineAssemblyCustomization::SetMetadataTokenStringValue(const FString & InMetadataKey,const FText & InValue,ETemplateStringType InTemplateStringType)
```

[Разбор связанной реализации](symbols-0860.md#sym-859427)

Комментарий исходника

```
Updates either the template text or resolved text for a token string metadata property
```

<a id="sym-859460"></a>

## FCineAssemblyCustomization::AddAssetRowsRecursive

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyToolsEditor/Private/CineAssemblyCustomization.h, строка 66 · prototype

```
void FCineAssemblyCustomization::AddAssetRowsRecursive(IDetailCategoryBuilder & Category,UCineAssembly * Assembly,int32 Depth)
```

[Разбор связанной реализации](symbols-0860.md#sym-859429)

Комментарий исходника

```
Recursively adds rows to the input category for the input Assembly's SubAssemblies and AssociatedAssets, using the recursion depth to indent properly
```

<a id="sym-859461"></a>

## FCineAssemblyCustomization::AddSubAssemblyRow

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyToolsEditor/Private/CineAssemblyCustomization.h, строка 69 · prototype

```
void FCineAssemblyCustomization::AddSubAssemblyRow(IDetailCategoryBuilder & Category,UCineAssembly * SubAssembly,int32 Depth)
```

[Разбор связанной реализации](symbols-0860.md#sym-859430)

Комментарий исходника

```
Adds an asset row for a managed SubAssembly
```

<a id="sym-859462"></a>

## FCineAssemblyCustomization::AddAssociatedAssetRow

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyToolsEditor/Private/CineAssemblyCustomization.h, строка 72 · prototype

```
void FCineAssemblyCustomization::AddAssociatedAssetRow(IDetailCategoryBuilder & Category,UCineAssembly * OwnerAssembly,const FGuid & AssetID,int32 Depth)
```

[Разбор связанной реализации](symbols-0860.md#sym-859438)

Комментарий исходника

```
Adds an asset row for a managed Associated Asset
```

<a id="sym-859463"></a>

## FCineAssemblyCustomization::OnSubAssemblyRowClicked

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyToolsEditor/Private/CineAssemblyCustomization.h, строка 75 · prototype

```
FReply FCineAssemblyCustomization::OnSubAssemblyRowClicked(const FGeometry &,const FPointerEvent & MouseEvent,UCineAssembly * SubAssembly)
```

[Разбор связанной реализации](symbols-0860.md#sym-859447)

Комментарий исходника

```
Callback when a SubAssembly asset row is clicked. Right-click shows a menu to edit the SubAssembly's label and metadata
```

<a id="sym-859464"></a>

## FCineAssemblyCustomization::OnAssociatedAssetRowClicked

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyToolsEditor/Private/CineAssemblyCustomization.h, строка 78 · prototype

```
FReply FCineAssemblyCustomization::OnAssociatedAssetRowClicked(const FGeometry &,const FPointerEvent & MouseEvent,UCineAssembly * OwnerAssembly,FGuid AssetID)
```

[Разбор связанной реализации](symbols-0860.md#sym-859448)

Комментарий исходника

```
Callback when an Associated Asset row is clicked. Right-click shows a menu to edit the descriptor's Label
```

<a id="sym-859465"></a>

## UE::CineAssemblyTools::Private::AddSubAssemblyTrackAndSection

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyToolsEditor/Private/CineAssemblyEditorFunctionLibrary.cpp, строка 34 · function

```
UMovieSceneSubAssemblySection * UE::CineAssemblyTools::Private::AddSubAssemblyTrackAndSection(UCineAssemblySchema * Schema,ESubAssemblyTrackType TrackType)
```

AST · строки 34–69

```
36 Если (!Schema)
38   Вызывает UE_LOGF(LogCineAssemblyEditorFunctionLibrary, Error, "Could not add SubAssembly because the Schema is null")
39   Возвращает nullptr
42 Объявляет — UMovieScene* MovieScene = Schema->TemplateSequence ? Schema->TemplateSequence->GetMovieScene() : nullptr;
43 Если (!MovieScene)
45   Вызывает UE_LOGF(LogCineAssemblyEditorFunctionLibrary, Error, "Could not add SubAssembly because the Schema's TemplateSequence is invalid")
46   Возвращает nullptr
49 Объявляет — UMovieSceneSubAssemblyTrack* NewTrack = Cast<UMovieSceneSubAssemblyTrack>(MovieScene->AddTrack(UMovieSceneSubAssemblyTrack::StaticClass()));
50 Если (!NewTrack)
52   Возвращает nullptr
55 Записывает в NewTrack->TrackType значение TrackType
57 Объявляет — const TRange<FFrameNumber> PlaybackRange = MovieScene->GetPlaybackRange();
58 Объявляет — const FFrameNumber StartFrame = PlaybackRange.GetLowerBoundValue();
59 Объявляет — const int32 Duration = PlaybackRange.Size<FFrameNumber>().Value;
61 Объявляет — UMovieSceneSubAssemblySection* NewSection = Cast<UMovieSceneSubAssemblySection>(NewTrack->AddSequence(nullptr, StartFrame, Duration));
62 Если (!NewSection)
64   Вызывает MovieScene->RemoveTrack(*NewTrack)
65   Возвращает nullptr
68 Возвращает NewSection
```

<a id="sym-859466"></a>

## UE::CineAssemblyTools::Private::NormalizeAndValidateContentPath

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyToolsEditor/Private/CineAssemblyEditorFunctionLibrary.cpp, строка 72 · function

```
bool UE::CineAssemblyTools::Private::NormalizeAndValidateContentPath(const FString & InPath,FString & OutPath)
```

AST · строки 72–80

```
74 Записывает в OutPath значение InPath
75 Если (OutPath.StartsWith(TEXT("/All/")))
77   Вызывает OutPath.RemoveFromStart(TEXT("/All"))
79 Возвращает FPackageName::IsValidPath(OutPath)
```

<a id="sym-859467"></a>

## UE::CineAssemblyTools::Private::GetTemplateSequence

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyToolsEditor/Private/CineAssemblyEditorFunctionLibrary.cpp, строка 83 · function

```
UCineAssembly * UE::CineAssemblyTools::Private::GetTemplateSequence(const UCineAssemblySchema * Schema)
```

AST · строки 83–96

```
85 Если (!Schema)
87   Вызывает UE_LOGF(LogCineAssemblyEditorFunctionLibrary, Error, "Schema is null")
88   Возвращает nullptr
90 Если (!Schema->TemplateSequence)
92   Вызывает UE_LOGF(LogCineAssemblyEditorFunctionLibrary, Error, "Schema '%ls' has no valid TemplateSequence", *Schema->GetName())
93   Возвращает nullptr
95 Возвращает Schema->TemplateSequence
```

<a id="sym-859468"></a>

## UE::CineAssemblyTools::Private::FindAssociatedAsset

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyToolsEditor/Private/CineAssemblyEditorFunctionLibrary.cpp, строка 99 · function

```
FAssemblyAssociatedAssetDesc * UE::CineAssemblyTools::Private::FindAssociatedAsset(UCineAssembly * Assembly,const FGuid & AssetID)
```

AST · строки 99–115

```
101 Если (!Assembly)
103   Вызывает UE_LOGF(LogCineAssemblyEditorFunctionLibrary, Error, "Associated Asset lookup failed because the Assembly is null")
104   Возвращает nullptr
107 Объявляет — FAssemblyAssociatedAssetDesc* AssetDesc = Algo::FindBy(Assembly->AssociatedAssets, AssetID, &FAssemblyAssociatedAssetDesc::AssetID);
108 Если (!AssetDesc)
110   Вызывает UE_LOGF(LogCineAssemblyEditorFunctionLibrary, Error, "No Associated Asset with ID '%ls' was found on '%ls'", *AssetID.ToString(), *Assembly->GetName())
111   Возвращает nullptr
114 Возвращает AssetDesc
```

<a id="sym-859469"></a>

## UCineAssemblyEditorFunctionLibrary::OpenAssembly

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyToolsEditor/Private/CineAssemblyEditorFunctionLibrary.cpp, строка 118 · function

```
void UCineAssemblyEditorFunctionLibrary::OpenAssembly(UCineAssembly * CineAssembly,bool bOpenAssociatedLevel,FCineAssemblyLevelSaveOptions SaveOptions)
```

AST · строки 118–131

```
120 Если (!CineAssembly)
122   Завершает вызов без значения
125 Если (bOpenAssociatedLevel)
127   Вызывает OpenAssociatedLevel(CineAssembly, SaveOptions)
130 Вызывает GEditor->GetEditorSubsystem<UAssetEditorSubsystem>()->OpenEditorForAssets({ CineAssembly })
```

<a id="sym-859470"></a>

## UCineAssemblyEditorFunctionLibrary::OpenAssociatedLevel

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyToolsEditor/Private/CineAssemblyEditorFunctionLibrary.cpp, строка 133 · function

```
bool UCineAssemblyEditorFunctionLibrary::OpenAssociatedLevel(UCineAssembly * CineAssembly,FCineAssemblyLevelSaveOptions SaveOptions)
```

AST · строки 133–178

```
135 Если (!CineAssembly)
137   Возвращает false
140 Если (CineAssembly->Level.IsValid() && !CineAssembly->bIsDataOnly)
143   Если (UWorld* WorldToOpen = Cast<UWorld>(CineAssembly->Level.TryLoad()))
145     Объявляет — UWorld* CurrentWorld = GEditor->GetEditorWorldContext().World();
148     Если (WorldToOpen == CurrentWorld)
150       Возвращает true
154     Если (SaveOptions.bSaveCurrentLevel)
156       Объявляет — constexpr bool bSaveMapPackages = true;
157       Объявляет — constexpr bool bSaveContentPackages = false;
158       Если (!FEditorFileUtils::SaveDirtyPackages(SaveOptions.bPromptForUnsavedChanges, bSaveMapPackages, bSaveContentPackages))
161         Возвращает false
166     Если (!WorldToOpen->GetPackage()->HasAnyPackageFlags(PKG_NewlyCreated))
168       Объявляет — const FString FileToOpen = FPackageName::LongPackageNameToFilename(WorldToOpen->GetOutermost()->GetName(), FPackageName::GetMapPackageExtension());
170       Объявляет — const bool bLoadAsTemplate = false;
171       Объявляет — const bool bShowProgress = true;
172       Вызывает FEditorFileUtils::LoadMap(FileToOpen, bLoadAsTemplate, bShowProgress)
177 Возвращает true
```

<a id="sym-859471"></a>

## UCineAssemblyEditorFunctionLibrary::CreateAssembly

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyToolsEditor/Private/CineAssemblyEditorFunctionLibrary.cpp, строка 180 · function

```
UCineAssembly * UCineAssemblyEditorFunctionLibrary::CreateAssembly(UCineAssemblySchema * Schema,TSoftObjectPtr<UWorld> Level,TSoftObjectPtr<UCineAssembly> ParentAssembly,const TMap<FString,FString> & Metadata,const FString & Path,const FString & NameOverride)
```

AST · строки 180–189

```
182 Объявляет — UCineAssembly* NewAssembly = CreateAssemblyToConfigure(Schema, Level, ParentAssembly, Metadata);
183 Если (!NewAssembly)
185   Возвращает nullptr
188 Возвращает FinalizeConfiguredAssembly(NewAssembly, Path, NameOverride)
```

<a id="sym-859472"></a>

## UCineAssemblyEditorFunctionLibrary::CreateAssemblyToConfigure

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyToolsEditor/Private/CineAssemblyEditorFunctionLibrary.cpp, строка 191 · function

```
UCineAssembly * UCineAssemblyEditorFunctionLibrary::CreateAssemblyToConfigure(UCineAssemblySchema * Schema,TSoftObjectPtr<UWorld> Level,TSoftObjectPtr<UCineAssembly> ParentAssembly,const TMap<FString,FString> & Metadata)
```

AST · строки 191–212

```
194 Объявляет — UCineAssembly* NewAssembly = NewObject<UCineAssembly>(GetTransientPackage(), NAME_None, RF_Transient);
195 Вызывает NewAssembly->InitializeFromSchema(Schema)
197 Вызывает NewAssembly->SetLevel(Level)
198 Вызывает NewAssembly->SetParentAssembly(ParentAssembly)
201 Объявляет — const UProductionSettings* const ProductionSettings = GetDefault<UProductionSettings>();
202 Объявляет — TOptional<const FCinematicProduction> ActiveProduction = ProductionSettings->GetActiveProduction();
203 Если (ActiveProduction.IsSet())
205   Записывает в NewAssembly->Production значение ActiveProduction->ProductionID
206   Записывает в NewAssembly->ProductionName значение ActiveProduction->ProductionName
209 Вызывает NewAssembly->ApplyMetadata(Metadata)
211 Возвращает NewAssembly
```

<a id="sym-859473"></a>

## UCineAssemblyEditorFunctionLibrary::FinalizeConfiguredAssembly

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyToolsEditor/Private/CineAssemblyEditorFunctionLibrary.cpp, строка 214 · function

```
UCineAssembly * UCineAssemblyEditorFunctionLibrary::FinalizeConfiguredAssembly(UCineAssembly * ConfiguredAssembly,const FString & Path,const FString & NameOverride)
```

AST · строки 214–257

```
216 Если (!ConfiguredAssembly)
218   Вызывает UE_LOGF(LogCineAssemblyEditorFunctionLibrary, Error, "Could not persist Cine Assembly because the input assembly is null")
219   Возвращает nullptr
222 Если (ConfiguredAssembly->GetPackage() != GetTransientPackage())
224   Вызывает UE_LOGF(LogCineAssemblyEditorFunctionLibrary, Error, "Could not persist Cine Assembly '%ls' because it is not a transient assembly", *ConfiguredAssembly->GetName())
225   Возвращает nullptr
228 Объявляет — FString CreatePath;
229 Объявляет — bool bPathIsValid = UE::CineAssemblyTools::Private::NormalizeAndValidateContentPath(Path, CreatePath);
230 Если (!bPathIsValid)
232   Вызывает UE_LOGF(LogCineAssemblyEditorFunctionLibrary, Error, "Could not create Cine Assembly asset because the path '%ls' is not valid", *Path)
233   Возвращает nullptr
236 Если (!NameOverride.IsEmpty())
238   Записывает в ConfiguredAssembly->AssemblyName.Template значение NameOverride
239   Записывает в ConfiguredAssembly->AssemblyName.Resolved значение FText::FromString(NameOverride)
242 Вызывает UCineAssemblyFactory::CreateConfiguredAssembly(ConfiguredAssembly, CreatePath)
245 Если (ConfiguredAssembly->GetPackage() == GetTransientPackage())
247   Вызывает UE_LOGF(LogCineAssemblyEditorFunctionLibrary, Error, "Factory failed to create a new CineAssembly asset for '%ls' at '%ls'", *ConfiguredAssembly->GetName(), *CreatePath)
248   Возвращает nullptr
253 Вызывает UCineAssemblyFactory::DuplicateSubsequences(ConfiguredAssembly)
254 Вызывает UCineAssemblyFactory::DuplicateAssociatedAssets(ConfiguredAssembly)
256 Возвращает ConfiguredAssembly
```

<a id="sym-859474"></a>

## UCineAssemblyEditorFunctionLibrary::DuplicateAssembly

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyToolsEditor/Private/CineAssemblyEditorFunctionLibrary.cpp, строка 259 · function

```
UCineAssembly * UCineAssemblyEditorFunctionLibrary::DuplicateAssembly(UCineAssembly * SourceAssembly,const FString & DuplicatePath,const TMap<FString,FString> & Metadata,bool bDuplicateSubsequences,bool bDuplicateAssociatedAssets,const FString & NameOverride,EDuplicateExternalAssetPreference ExternalAssetPreference)
```

AST · строки 259–268

```
261 Объявляет — UCineAssembly* DuplicatedAssembly = DuplicateAssemblyToConfigure(SourceAssembly, Metadata, bDuplicateSubsequences);
262 Если (!DuplicatedAssembly)
264   Возвращает nullptr
267 Возвращает FinalizeDuplicateAssembly(DuplicatedAssembly, DuplicatePath, NameOverride, bDuplicateSubsequences, bDuplicateAssociatedAssets, ExternalAssetPreference)
```

<a id="sym-859475"></a>

## UCineAssemblyEditorFunctionLibrary::DuplicateAssemblyToConfigure

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyToolsEditor/Private/CineAssemblyEditorFunctionLibrary.cpp, строка 270 · function

```
UCineAssembly * UCineAssemblyEditorFunctionLibrary::DuplicateAssemblyToConfigure(UCineAssembly * SourceAssembly,const TMap<FString,FString> & Metadata,bool bDuplicateSubsequences)
```

AST · строки 270–298

```
272 Если (!SourceAssembly)
274   Возвращает nullptr
278 Объявляет — UCineAssembly* DuplicatedAssembly = Cast<UCineAssembly>(StaticDuplicateObject(SourceAssembly, GetTransientPackage(), NAME_None, RF_Transient));
279 Если (!DuplicatedAssembly)
281   Возвращает nullptr
284 Записывает в DuplicatedAssembly->SourceAssembly значение SourceAssembly
286 Вызывает DuplicatedAssembly->ApplyMetadata(Metadata)
288 Если (bDuplicateSubsequences)
291   Записывает в DuplicatedAssembly->SourceAssemblyPath значение FPaths::GetPath(SourceAssembly->GetPathName())
294   Вызывает DuplicatedAssembly->DuplicateManagedSubAssemblies()
297 Возвращает DuplicatedAssembly
```

<a id="sym-859476"></a>

## UCineAssemblyEditorFunctionLibrary::FinalizeDuplicateAssembly

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyToolsEditor/Private/CineAssemblyEditorFunctionLibrary.cpp, строка 300 · function

```
UCineAssembly * UCineAssemblyEditorFunctionLibrary::FinalizeDuplicateAssembly(UCineAssembly * ConfiguredDuplicateAssembly,const FString & DuplicatePath,const FString & NameOverride,bool bDuplicateSubsequences,bool bDuplicateAssociatedAssets,EDuplicateExternalAssetPreference ExternalAssetPreference)
```

AST · строки 300–361

```
302 Если (!ConfiguredDuplicateAssembly)
304   Вызывает UE_LOGF(LogCineAssemblyEditorFunctionLibrary, Error, "Could not persist Cine Assembly because the input assembly is null")
305   Возвращает nullptr
308 Если (ConfiguredDuplicateAssembly->GetPackage() != GetTransientPackage())
310   Вызывает UE_LOGF(LogCineAssemblyEditorFunctionLibrary, Error, "Could not persist Cine Assembly '%ls' because it is not a transient assembly", *ConfiguredDuplicateAssembly->GetName())
311   Возвращает nullptr
314 Если (ConfiguredDuplicateAssembly->SourceAssembly.IsNull())
316   Вызывает UE_LOGF(LogCineAssemblyEditorFunctionLibrary, Error, "Could not persist Cine Assembly '%ls' as a duplicate because its SourceAssembly is not set. If this is a fresh assembly rather than a duplicate, call FinalizeConfiguredAssembly instead.", *ConfiguredDuplicateAssembly->GetName())
317   Возвращает nullptr
320 Объявляет — FString CreatePath;
321 Объявляет — bool bPathIsValid = UE::CineAssemblyTools::Private::NormalizeAndValidateContentPath(DuplicatePath, CreatePath);
322 Если (!bPathIsValid)
324   Вызывает UE_LOGF(LogCineAssemblyEditorFunctionLibrary, Error, "Could not create Cine Assembly asset because the path '%ls' is not valid", *DuplicatePath)
325   Возвращает nullptr
328 Если (!NameOverride.IsEmpty())
330   Записывает в ConfiguredDuplicateAssembly->AssemblyName.Template значение NameOverride
331   Записывает в ConfiguredDuplicateAssembly->AssemblyName.Resolved значение FText::FromString(NameOverride)
334 Вызывает UCineAssemblyFactory::CreateConfiguredAssembly(ConfiguredDuplicateAssembly, CreatePath)
337 Если (ConfiguredDuplicateAssembly->GetPackage() == GetTransientPackage())
339   Вызывает UE_LOGF(LogCineAssemblyEditorFunctionLibrary, Error, "Factory failed to create a new CineAssembly asset for '%ls' at '%ls'", *ConfiguredDuplicateAssembly->GetName(), *CreatePath)
340   Возвращает nullptr
343 Если (bDuplicateSubsequences)
345   Вызывает UCineAssemblyFactory::DuplicateSubsequences(ConfiguredDuplicateAssembly, ExternalAssetPreference)
348 Если (bDuplicateAssociatedAssets)
350   Вызывает UCineAssemblyFactory::DuplicateAssociatedAssets(ConfiguredDuplicateAssembly, ExternalAssetPreference)
354 Если (UCineAssemblyEditorSubsystem* EditorSubsystem = GEditor ? GEditor->GetEditorSubsystem<UCineAssemblyEditorSubsystem>() : nullptr)
356   Объявляет — UCineAssembly* Source = ConfiguredDuplicateAssembly->SourceAssembly.LoadSynchronous();
357   Вызывает EditorSubsystem->OnAssemblyDuplicated.Broadcast(ConfiguredDuplicateAssembly, Source)
360 Возвращает ConfiguredDuplicateAssembly
```

<a id="sym-859477"></a>

## UCineAssemblyEditorFunctionLibrary::CreateSchema

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyToolsEditor/Private/CineAssemblyEditorFunctionLibrary.cpp, строка 363 · function

```
UCineAssemblySchema * UCineAssemblyEditorFunctionLibrary::CreateSchema(const FString & SchemaName,const FString & AssetPath,const FString & DefaultAssemblyName,const FString & RelativeAssemblyPath,const FString & Description,UCineAssemblySchema * ParentSchema,UTexture2D * ThumbnailImage,bool bIsDataOnly,bool bIsHidden)
```

AST · строки 363–401

```
365 Если (SchemaName.IsEmpty())
367   Вызывает UE_LOGF(LogCineAssemblyEditorFunctionLibrary, Error, "Could not create Schema because the SchemaName is empty")
368   Возвращает nullptr
371 Объявляет — FString CreatePath;
372 Объявляет — bool bPathIsValid = UE::CineAssemblyTools::Private::NormalizeAndValidateContentPath(AssetPath, CreatePath);
373 Если (!bPathIsValid)
375   Вызывает UE_LOGF(LogCineAssemblyEditorFunctionLibrary, Error, "Could not create Schema because the path '%ls' is not valid", *AssetPath)
376   Возвращает nullptr
380 Объявляет — UCineAssemblySchema* NewSchema = NewObject<UCineAssemblySchema>(GetTransientPackage(), NAME_None, RF_Transient);
381 Записывает в NewSchema->SchemaName значение SchemaName
382 Записывает в NewSchema->DefaultAssemblyName значение DefaultAssemblyName
383 Записывает в NewSchema->Description значение Description
384 Записывает в NewSchema->ThumbnailTexture значение ThumbnailImage
385 Записывает в NewSchema->bIsDataOnly значение bIsDataOnly
386 Записывает в NewSchema->bIsHidden значение bIsHidden
387 Записывает в NewSchema->ParentSchema значение ParentSchema ? FSoftObjectPath(ParentSchema) : FSoftObjectPath()
388 Вызывает NewSchema->SetDefaultAssemblyPath(RelativeAssemblyPath)
391 Вызывает UCineAssemblySchemaFactory::CreateConfiguredSchema(NewSchema, CreatePath)
394 Если (NewSchema->GetPackage() == GetTransientPackage())
396   Вызывает UE_LOGF(LogCineAssemblyEditorFunctionLibrary, Error, "Failed to create Schema '%ls' at path '%ls'", *SchemaName, *AssetPath)
397   Возвращает nullptr
400 Возвращает NewSchema
```

<a id="sym-859478"></a>

## UCineAssemblyEditorFunctionLibrary::AddSubAssemblyTemplate

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyToolsEditor/Private/CineAssemblyEditorFunctionLibrary.cpp, строка 403 · function

```
UMovieSceneSubAssemblySection * UCineAssemblyEditorFunctionLibrary::AddSubAssemblyTemplate(UCineAssemblySchema * Schema,ESubAssemblyTrackType TrackType,const FString & SubAssemblyName,FName Label,const FString & RelativePath,UObject * TemplateObject)
```

AST · строки 403–439

```
405 Если (TemplateObject == Schema)
407   Вызывает UE_LOGF(LogCineAssemblyEditorFunctionLibrary, Error, "Could not add SubAssembly template because the TemplateObject references the owning Schema, which would cause infinite recursion when creating an assembly")
408   Возвращает nullptr
412 Если (TemplateObject && !TemplateObject->IsA<ULevelSequence>() && !TemplateObject->IsA<UCineAssembly>() && !TemplateObject->IsA<UCineAssemblySchema>())
417   Вызывает UE_LOGF(LogCineAssemblyEditorFunctionLibrary, Error, "Could not add SubAssembly template because the TemplateObject '%ls' is not a LevelSequence, CineAssembly, or CineAssemblySchema", *TemplateObject->GetPathName())
418   Возвращает nullptr
421 Объявляет — UMovieSceneSubAssemblySection* NewSection = UE::CineAssemblyTools::Private::AddSubAssemblyTrackAndSection(Schema, TrackType);
422 Если (NewSection)
424   Записывает в NewSection->SectionType значение ESubAssemblySectionType::Template
425   Вызывает NewSection->SetAssemblyTemplate(TemplateObject)
426   Вызывает NewSection->SetSequenceName(FText::AsCultureInvariant(SubAssemblyName))
427   Вызывает NewSection->SetSequencePath(RelativePath)
429   Если (Label.IsNone())
431     Вызывает NewSection->SetDefaultLabel()
433   Иначе
435     Записывает в NewSection->Label значение Label
438 Возвращает NewSection
```

<a id="sym-859479"></a>

## UCineAssemblyEditorFunctionLibrary::AddSubAssemblyReference

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyToolsEditor/Private/CineAssemblyEditorFunctionLibrary.cpp, строка 441 · function

```
UMovieSceneSubAssemblySection * UCineAssemblyEditorFunctionLibrary::AddSubAssemblyReference(UCineAssemblySchema * Schema,ESubAssemblyTrackType TrackType,UMovieSceneSequence * Sequence)
```

AST · строки 441–450

```
443 Объявляет — UMovieSceneSubAssemblySection* NewSection = UE::CineAssemblyTools::Private::AddSubAssemblyTrackAndSection(Schema, TrackType);
444 Если (NewSection)
446   Записывает в NewSection->SectionType значение ESubAssemblySectionType::Reference
447   Вызывает NewSection->SetSequence(Sequence)
449 Возвращает NewSection
```

<a id="sym-859480"></a>

## UCineAssemblyEditorFunctionLibrary::GetDefaultAssetNameForClass

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyToolsEditor/Private/CineAssemblyEditorFunctionLibrary.cpp, строка 452 · function

```
FString UCineAssemblyEditorFunctionLibrary::GetDefaultAssetNameForClass(const UClass * AssetClass)
```

AST · строки 452–474

```
454 Если (!AssetClass)
456   Возвращает FString()
459 Объявляет — const IAssetTools& AssetTools = FModuleManager::LoadModuleChecked<FAssetToolsModule>("AssetTools").Get();
460 Перебор — for (UFactory* Factory : AssetTools.GetNewAssetFactories())
462   Если (Factory->GetSupportedClass() == AssetClass)
464     Объявляет — const FString FactoryDefault = Factory->GetDefaultNewAssetName();
465     Если (!FactoryDefault.IsEmpty())
467       Возвращает FactoryDefault
469     Выходит из ближайшего цикла или switch — break;
473 Возвращает FString::Printf(TEXT("New%s"), *AssetClass->GetName())
```

<a id="sym-859481"></a>

## UCineAssemblyEditorFunctionLibrary::MakeDefaultAssociatedAssetLabel

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyToolsEditor/Private/CineAssemblyEditorFunctionLibrary.cpp, строка 476 · function

```
FName UCineAssemblyEditorFunctionLibrary::MakeDefaultAssociatedAssetLabel(const UCineAssemblySchema * Schema,const UClass * AssetClass)
```

AST · строки 476–486

```
478 Если (!Schema || !AssetClass)
480   Возвращает NAME_None
483 Объявляет — const UAssetDefinition* AssetDefinition = UAssetDefinitionRegistry::Get()->GetAssetDefinitionForClass(AssetClass);
484 Объявляет — const FText DisplayName = AssetDefinition ? AssetDefinition->GetAssetDisplayName() : AssetClass->GetDisplayNameText();
485 Возвращает Schema->MakeUniqueAssetLabel(DisplayName.ToString())
```

<a id="sym-859482"></a>

## UCineAssemblyEditorFunctionLibrary::AddAssociatedAsset

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyToolsEditor/Private/CineAssemblyEditorFunctionLibrary.cpp, строка 488 · function

```
FGuid UCineAssemblyEditorFunctionLibrary::AddAssociatedAsset(UCineAssemblySchema * Schema,TSubclassOf<UObject> AssetClass,const FString & AssetName,FName Label,const FString & RelativePath,UObject * TemplateAsset)
```

AST · строки 488–539

```
490 Объявляет — UCineAssembly* TemplateSequence = UE::CineAssemblyTools::Private::GetTemplateSequence(Schema);
491 Если (!TemplateSequence)
493   Возвращает {}
495 Если (!AssetClass)
497   Вызывает UE_LOGF(LogCineAssemblyEditorFunctionLibrary, Error, "Could not add Associated Asset because the AssetClass is null")
498   Возвращает {}
500 Если (TemplateAsset && !TemplateAsset->IsA(AssetClass))
502   Вызывает UE_LOGF(LogCineAssemblyEditorFunctionLibrary, Warning, "TemplateAsset '%ls' is not a '%ls' and will be ignored for the new associated asset.", *TemplateAsset->GetPathName(), *AssetClass->GetName())
503   Записывает в TemplateAsset значение nullptr
507 Если (AssetClass->IsChildOf(UCineAssembly::StaticClass()))
509   Вызывает UE_LOGF(LogCineAssemblyEditorFunctionLibrary, Log, "Attempted associated asset of type CineAssembly was routed to AddSubAssemblyTemplate instead. Consider calling AddSubAssemblyTemplate directly to suppress this message.")
510   Вызывает AddSubAssemblyTemplate(Schema, ESubAssemblyTrackType::SubsequenceTrack, AssetName, Label, RelativePath, TemplateAsset)
511   Возвращает {}
515 Объявляет — const IAssetTools& AssetTools = FModuleManager::LoadModuleChecked<FAssetToolsModule>("AssetTools").Get();
516 Объявляет — const bool bHasFactory = AssetTools.GetNewAssetFactories().ContainsByPredicate([&AssetClass](const UFactory* Factory) { return Factory && AssetClass->IsChildOf(Factory->GetSupportedClass()); });
521 Если (!bHasFactory)
523   Вызывает UE_LOGF(LogCineAssemblyEditorFunctionLibrary, Error, "Could not add Associated Asset because '%ls' is not a valid asset class (it has no registered asset factory).", *AssetClass->GetName())
524   Возвращает {}
527 Объявляет — FAssemblyAssociatedAssetDesc NewAssetDesc;
528 Записывает в NewAssetDesc.AssetClass значение AssetClass.Get()
529 Записывает в NewAssetDesc.AssetID значение FGuid::NewGuid()
530 Записывает в NewAssetDesc.RelativePath.Template значение RelativePath
531 Записывает в NewAssetDesc.TemplateAsset значение TemplateAsset
532 Записывает в NewAssetDesc.AssetName.Template значение AssetName.IsEmpty() ? GetDefaultAssetNameForClass(AssetClass) : AssetName
533 Записывает в NewAssetDesc.Label значение Label.IsNone() ? MakeDefaultAssociatedAssetLabel(Schema, AssetClass) : Label
535 Вызывает TemplateSequence->Modify()
536 Вызывает TemplateSequence->AssociatedAssets.Add(NewAssetDesc)
538 Возвращает NewAssetDesc.AssetID
```

<a id="sym-859483"></a>

## UCineAssemblyEditorFunctionLibrary::AddAssociatedAsset::__anon40bfcfe20102

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyToolsEditor/Private/CineAssemblyEditorFunctionLibrary.cpp, строка 517 · function

```
UCineAssemblyEditorFunctionLibrary::AddAssociatedAsset::__anon40bfcfe20102(const UFactory* Factory)
```

Лямбда AST · строки 517–519

```
516 Захват лямбды — [&AssetClass]
518 Возвращает Factory && AssetClass->IsChildOf(Factory->GetSupportedClass())
```

<a id="sym-859484"></a>

## UCineAssemblyEditorFunctionLibrary::RemoveAssociatedAsset

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyToolsEditor/Private/CineAssemblyEditorFunctionLibrary.cpp, строка 541 · function

```
void UCineAssemblyEditorFunctionLibrary::RemoveAssociatedAsset(UCineAssemblySchema * Schema,FGuid AssetID)
```

AST · строки 541–556

```
543 Объявляет — UCineAssembly* TemplateSequence = UE::CineAssemblyTools::Private::GetTemplateSequence(Schema);
544 Если (!TemplateSequence)
546   Завершает вызов без значения
549 Объявляет — const int32 RemoveIndex = TemplateSequence->AssociatedAssets.IndexOfByPredicate([&AssetID](const FAssemblyAssociatedAssetDesc& Desc) { return Desc.AssetID == AssetID; });
550 Если (RemoveIndex != INDEX_NONE)
552   Вызывает TemplateSequence->Modify()
553   Вызывает TemplateSequence->AssociatedAssets.RemoveAt(RemoveIndex)
554   Вызывает TemplateSequence->ValidateMetadataLinks()
```

<a id="sym-859485"></a>

## UCineAssemblyEditorFunctionLibrary::RemoveAssociatedAsset::__anon40bfcfe20202

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyToolsEditor/Private/CineAssemblyEditorFunctionLibrary.cpp, строка 549 · function

```
UCineAssemblyEditorFunctionLibrary::RemoveAssociatedAsset::__anon40bfcfe20202(const FAssemblyAssociatedAssetDesc& Desc)
```

Лямбда AST · строки 549–549

```
549 Захват лямбды — [&AssetID]
549 Возвращает Desc.AssetID == AssetID
```

<a id="sym-859486"></a>

## UCineAssemblyEditorFunctionLibrary::GetSchemaAssociatedAssetDesc

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyToolsEditor/Private/CineAssemblyEditorFunctionLibrary.cpp, строка 558 · function

```
FAssemblyAssociatedAssetDesc UCineAssemblyEditorFunctionLibrary::GetSchemaAssociatedAssetDesc(UCineAssemblySchema * Schema,FGuid AssetID)
```

Возвращает результат GetAssemblyAssociatedAssetDesc с аргументами Schema ? Schema->TemplateSequence : nullptr, AssetID. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 558–561

```
560 Возвращает GetAssemblyAssociatedAssetDesc(Schema ? Schema->TemplateSequence : nullptr, AssetID)
```

<a id="sym-859487"></a>

## UCineAssemblyEditorFunctionLibrary::GetAssemblyAssociatedAssetDesc

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyToolsEditor/Private/CineAssemblyEditorFunctionLibrary.cpp, строка 563 · function

```
FAssemblyAssociatedAssetDesc UCineAssemblyEditorFunctionLibrary::GetAssemblyAssociatedAssetDesc(UCineAssembly * Assembly,FGuid AssetID)
```

AST · строки 563–567

```
565 Объявляет — const FAssemblyAssociatedAssetDesc* AssetDesc = UE::CineAssemblyTools::Private::FindAssociatedAsset(Assembly, AssetID);
566 Возвращает AssetDesc ? *AssetDesc : FAssemblyAssociatedAssetDesc{}
```

<a id="sym-859488"></a>

## UCineAssemblyEditorFunctionLibrary::GetSchemaAssociatedAssetDescs

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyToolsEditor/Private/CineAssemblyEditorFunctionLibrary.cpp, строка 569 · function

```
TArray<FAssemblyAssociatedAssetDesc> UCineAssemblyEditorFunctionLibrary::GetSchemaAssociatedAssetDescs(UCineAssemblySchema * Schema)
```

Возвращает результат GetAssemblyAssociatedAssetDescs с аргументами Schema ? Schema->TemplateSequence : nullptr. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 569–572

```
571 Возвращает GetAssemblyAssociatedAssetDescs(Schema ? Schema->TemplateSequence : nullptr)
```

<a id="sym-859489"></a>

## UCineAssemblyEditorFunctionLibrary::GetAssemblyAssociatedAssetDescs

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyToolsEditor/Private/CineAssemblyEditorFunctionLibrary.cpp, строка 574 · function

```
TArray<FAssemblyAssociatedAssetDesc> UCineAssemblyEditorFunctionLibrary::GetAssemblyAssociatedAssetDescs(UCineAssembly * Assembly)
```

AST · строки 574–577

```
576 Возвращает Assembly ? Assembly->AssociatedAssets : TArray<FAssemblyAssociatedAssetDesc>{}
```

<a id="sym-859490"></a>

## UCineAssemblyEditorFunctionLibrary::SetAssociatedAssetClass

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyToolsEditor/Private/CineAssemblyEditorFunctionLibrary.cpp, строка 579 · function

```
void UCineAssemblyEditorFunctionLibrary::SetAssociatedAssetClass(UCineAssemblySchema * Schema,FGuid AssetID,TSubclassOf<UObject> NewAssetClass)
```

AST · строки 579–616

```
581 Объявляет — using namespace UE::CineAssemblyTools::Private;
582 Объявляет — UCineAssembly* TemplateSequence = GetTemplateSequence(Schema);
583 Если (!TemplateSequence)
585   Завершает вызов без значения
587 Если (!NewAssetClass)
589   Вызывает UE_LOGF(LogCineAssemblyEditorFunctionLibrary, Error, "Set Associated Asset Class failed because the NewAssetClass is null")
590   Завершает вызов без значения
593 Объявляет — FAssemblyAssociatedAssetDesc* AssetDesc = FindAssociatedAsset(TemplateSequence, AssetID);
594 Если (!AssetDesc)
596   Завершает вызов без значения
599 Вызывает TemplateSequence->Modify()
600 Записывает в AssetDesc->AssetClass значение NewAssetClass.Get()
603 Если (!AssetDesc->TemplateAsset.IsNull())
605   Объявляет — const IAssetRegistry& AssetRegistry = FModuleManager::LoadModuleChecked<FAssetRegistryModule>("AssetRegistry").Get();
606   Объявляет — const FAssetData TemplateAssetData = AssetRegistry.GetAssetByObjectPath(AssetDesc->TemplateAsset.ToSoftObjectPath());
607   Если (UClass* TemplateClass = TemplateAssetData.GetClass())
609     Если (!TemplateClass->IsChildOf(NewAssetClass))
611       Вызывает UE_LOGF(LogCineAssemblyEditorFunctionLibrary, Warning, "Set Associated Asset Class cleared the TemplateAsset '%ls' on descriptor '%ls' because it is not a '%ls'", *AssetDesc->TemplateAsset.ToString(), *AssetID.ToString(), *NewAssetClass->GetName())
612       Вызывает AssetDesc->TemplateAsset.Reset()
```

<a id="sym-859491"></a>

## UCineAssemblyEditorFunctionLibrary::SetAssociatedAssetRelativePath

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyToolsEditor/Private/CineAssemblyEditorFunctionLibrary.cpp, строка 618 · function

```
void UCineAssemblyEditorFunctionLibrary::SetAssociatedAssetRelativePath(UCineAssemblySchema * Schema,FGuid AssetID,const FString & NewRelativePath)
```

AST · строки 618–635

```
620 Объявляет — UCineAssembly* TemplateSequence = UE::CineAssemblyTools::Private::GetTemplateSequence(Schema);
621 Если (!TemplateSequence)
623   Завершает вызов без значения
626 Объявляет — FAssemblyAssociatedAssetDesc* AssetDesc = UE::CineAssemblyTools::Private::FindAssociatedAsset(TemplateSequence, AssetID);
627 Если (!AssetDesc)
629   Завершает вызов без значения
632 Вызывает TemplateSequence->Modify()
633 Записывает в AssetDesc->RelativePath.Template значение NewRelativePath
634 Записывает в AssetDesc->RelativePath.Resolved значение FText()
```

<a id="sym-859492"></a>

## UCineAssemblyEditorFunctionLibrary::SetAssociatedAssetTemplate

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyToolsEditor/Private/CineAssemblyEditorFunctionLibrary.cpp, строка 637 · function

```
void UCineAssemblyEditorFunctionLibrary::SetAssociatedAssetTemplate(UCineAssemblySchema * Schema,FGuid AssetID,UObject * NewTemplateAsset)
```

AST · строки 637–663

```
639 Объявляет — UCineAssembly* TemplateSequence = UE::CineAssemblyTools::Private::GetTemplateSequence(Schema);
640 Если (!TemplateSequence)
642   Завершает вызов без значения
645 Объявляет — FAssemblyAssociatedAssetDesc* AssetDesc = UE::CineAssemblyTools::Private::FindAssociatedAsset(TemplateSequence, AssetID);
646 Если (!AssetDesc)
648   Завершает вызов без значения
651 Если (NewTemplateAsset)
653   Объявляет — UClass* RequiredClass = AssetDesc->AssetClass.LoadSynchronous();
654   Если (RequiredClass && !NewTemplateAsset->IsA(RequiredClass))
656     Вызывает UE_LOGF(LogCineAssemblyEditorFunctionLibrary, Error, "Set Associated Asset Template failed because the TemplateAsset '%ls' is not a '%ls'", *NewTemplateAsset->GetPathName(), *RequiredClass->GetName())
657     Завершает вызов без значения
661 Вызывает TemplateSequence->Modify()
662 Записывает в AssetDesc->TemplateAsset значение NewTemplateAsset
```

<a id="sym-859493"></a>

## UCineAssemblyEditorFunctionLibrary::SetSchemaAssociatedAssetName

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyToolsEditor/Private/CineAssemblyEditorFunctionLibrary.cpp, строка 665 · function

```
void UCineAssemblyEditorFunctionLibrary::SetSchemaAssociatedAssetName(UCineAssemblySchema * Schema,FGuid AssetID,const FString & NewAssetName)
```

AST · строки 665–671

```
667 Если (UCineAssembly* TemplateSequence = UE::CineAssemblyTools::Private::GetTemplateSequence(Schema))
669   Вызывает SetAssemblyAssociatedAssetName(TemplateSequence, AssetID, NewAssetName)
```

<a id="sym-859494"></a>

## UCineAssemblyEditorFunctionLibrary::SetSchemaAssociatedAssetLabel

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyToolsEditor/Private/CineAssemblyEditorFunctionLibrary.cpp, строка 673 · function

```
void UCineAssemblyEditorFunctionLibrary::SetSchemaAssociatedAssetLabel(UCineAssemblySchema * Schema,FGuid AssetID,FName NewLabel)
```

AST · строки 673–679

```
675 Если (UCineAssembly* TemplateSequence = UE::CineAssemblyTools::Private::GetTemplateSequence(Schema))
677   Вызывает SetAssemblyAssociatedAssetLabel(TemplateSequence, AssetID, NewLabel)
```

<a id="sym-859495"></a>

## UCineAssemblyEditorFunctionLibrary::SetAssemblyAssociatedAssetName

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyToolsEditor/Private/CineAssemblyEditorFunctionLibrary.cpp, строка 681 · function

```
void UCineAssemblyEditorFunctionLibrary::SetAssemblyAssociatedAssetName(UCineAssembly * Assembly,FGuid AssetID,const FString & NewAssetName)
```

AST · строки 681–698

```
683 Объявляет — FAssemblyAssociatedAssetDesc* AssetDesc = UE::CineAssemblyTools::Private::FindAssociatedAsset(Assembly, AssetID);
684 Если (!AssetDesc)
686   Завершает вызов без значения
689 Если (!AssetDesc->CreatedAsset.IsNull())
691   Вызывает UE_LOGF(LogCineAssemblyEditorFunctionLibrary, Error, "Set Associated Asset Name failed because the asset for descriptor '%ls' has already been created at '%ls'; changing the name template would diverge from the on-disk asset", *AssetID.ToString(), *AssetDesc->CreatedAsset.ToString())
692   Завершает вызов без значения
695 Вызывает Assembly->Modify()
696 Записывает в AssetDesc->AssetName.Template значение NewAssetName
697 Записывает в AssetDesc->AssetName.Resolved значение FText()
```

<a id="sym-859496"></a>

## UCineAssemblyEditorFunctionLibrary::SetAssemblyAssociatedAssetLabel

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyToolsEditor/Private/CineAssemblyEditorFunctionLibrary.cpp, строка 700 · function

```
void UCineAssemblyEditorFunctionLibrary::SetAssemblyAssociatedAssetLabel(UCineAssembly * Assembly,FGuid AssetID,FName NewLabel)
```

AST · строки 700–710

```
702 Объявляет — FAssemblyAssociatedAssetDesc* AssetDesc = UE::CineAssemblyTools::Private::FindAssociatedAsset(Assembly, AssetID);
703 Если (!AssetDesc)
705   Завершает вызов без значения
708 Вызывает Assembly->Modify()
709 Записывает в AssetDesc->Label значение NewLabel
```

<a id="sym-859497"></a>

## UCineAssemblyEditorFunctionLibrary::SetAssemblyAssociatedAssetShouldCreate

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyToolsEditor/Private/CineAssemblyEditorFunctionLibrary.cpp, строка 712 · function

```
void UCineAssemblyEditorFunctionLibrary::SetAssemblyAssociatedAssetShouldCreate(UCineAssembly * Assembly,FGuid AssetID,bool bShouldCreate)
```

AST · строки 712–728

```
714 Объявляет — FAssemblyAssociatedAssetDesc* AssetDesc = UE::CineAssemblyTools::Private::FindAssociatedAsset(Assembly, AssetID);
715 Если (!AssetDesc)
717   Завершает вызов без значения
720 Если (!AssetDesc->CreatedAsset.IsNull())
722   Вызывает UE_LOGF(LogCineAssemblyEditorFunctionLibrary, Error, "Set Associated Asset Should Create failed because the asset for descriptor '%ls' has already been created at '%ls'; the flag is meaningless after creation", *AssetID.ToString(), *AssetDesc->CreatedAsset.ToString())
723   Завершает вызов без значения
726 Вызывает Assembly->Modify()
727 Записывает в AssetDesc->bShouldCreate значение bShouldCreate
```

<a id="sym-859498"></a>

## UCineAssemblyEditorFunctionLibrary::EvaluateTokenString

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyToolsEditor/Private/CineAssemblyEditorFunctionLibrary.cpp, строка 730 · function

```
FNamingTokenResultData UCineAssemblyEditorFunctionLibrary::EvaluateTokenString(const FString & TokenString,UCineAssembly * Assembly)
```

AST · строки 730–742

```
732 Объявляет — UNamingTokensEngineSubsystem* NamingTokensSubsystem = GEngine->GetEngineSubsystem<UNamingTokensEngineSubsystem>();
733 Если (!NamingTokensSubsystem)
735   Возвращает FNamingTokenResultData()
738 Объявляет — FNamingTokenFilterArgs FilterArgs;
739 Вызывает FilterArgs.AdditionalNamespacesToInclude.Add(UCineAssemblyNamingTokens::TokenNamespace)
741 Возвращает NamingTokensSubsystem->EvaluateTokenString(TokenString, FilterArgs, { BuildTokenContext(Assembly) })
```

<a id="sym-859499"></a>

## UCineAssemblyEditorFunctionLibrary::BuildTokenContext

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyToolsEditor/Private/CineAssemblyEditorFunctionLibrary.cpp, строка 744 · function

```
UObject * UCineAssemblyEditorFunctionLibrary::BuildTokenContext(UCineAssembly * Assembly)
```

AST · строки 744–749

```
746 Объявляет — UCineAssemblyNamingTokensContext* Context = NewObject<UCineAssemblyNamingTokensContext>();
747 Записывает в Context->Assembly значение Assembly
748 Возвращает Context
```

<a id="sym-859500"></a>

## UCineAssemblyEditorFunctionLibrary::FindAssembliesBySchema

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyToolsEditor/Private/CineAssemblyEditorFunctionLibrary.cpp, строка 751 · function

```
TArray<FAssetData> UCineAssemblyEditorFunctionLibrary::FindAssembliesBySchema(const UCineAssemblySchema * Schema)
```

AST · строки 751–767

```
753 Объявляет — TArray<FAssetData> Results;
755 Объявляет — FARFilter Filter;
756 Вызывает Filter.ClassPaths.Add(UCineAssembly::StaticClass()->GetClassPathName())
757 Записывает в Filter.bRecursiveClasses значение true
760 Объявляет — const FGuid SchemaGuid = Schema ? Schema->GetSchemaGuid() : FGuid();
761 Вызывает Filter.TagsAndValues.Add(UCineAssembly::AssetRegistryTag_SchemaGuid, SchemaGuid.ToString())
763 Объявляет — const IAssetRegistry& AssetRegistry = FModuleManager::LoadModuleChecked<FAssetRegistryModule>("AssetRegistry").Get();
764 Вызывает AssetRegistry.GetAssets(Filter, Results)
766 Возвращает Results
```

<a id="sym-859501"></a>

## UCineAssemblyEditorSubsystem::Initialize

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyToolsEditor/Private/CineAssemblyEditorSubsystem.cpp, строка 7 · function

```
void UCineAssemblyEditorSubsystem::Initialize(FSubsystemCollectionBase & Collection)
```

AST · строки 7–17

```
9 Вызывает Super::Initialize(Collection)
13 Записывает в OnAssemblyMetadataChangedHandle значение UCineAssembly::OnAssemblyMetadataChanged().AddLambda([this](UCineAssembly* Assembly, const FString& Key) { OnAssemblyMetadataChanged.Broadcast(Assembly, Key); })
```

<a id="sym-859502"></a>

## UCineAssemblyEditorSubsystem::Initialize::__anon783e02160102

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyToolsEditor/Private/CineAssemblyEditorSubsystem.cpp, строка 14 · function

```
UCineAssemblyEditorSubsystem::Initialize::__anon783e02160102(UCineAssembly* Assembly, const FString& Key)
```

Лямбда AST · строки 14–16

```
13 Захват лямбды — [this]
15 Вызывает OnAssemblyMetadataChanged.Broadcast(Assembly, Key)
```

<a id="sym-859503"></a>

## UCineAssemblyEditorSubsystem::Deinitialize

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyToolsEditor/Private/CineAssemblyEditorSubsystem.cpp, строка 19 · function

```
void UCineAssemblyEditorSubsystem::Deinitialize()
```

AST · строки 19–24

```
21 Вызывает UCineAssembly::OnAssemblyMetadataChanged().Remove(OnAssemblyMetadataChangedHandle)
23 Вызывает Super::Deinitialize()
```

<a id="sym-859504"></a>

## DEFINE_LOG_CATEGORY_STATIC

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyToolsEditor/Private/CineAssemblyFactory.cpp, строка 35 · prototype

```
DEFINE_LOG_CATEGORY_STATIC(LogCineAssemblyFactory,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-424)

<a id="sym-859505"></a>

## UE::CineAssemblyTools::Private::CreateFactoryForClass

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyToolsEditor/Private/CineAssemblyFactory.cpp, строка 40 · function

```
UFactory * UE::CineAssemblyTools::Private::CreateFactoryForClass(UClass * AssetClass)
```

AST · строки 40–51

```
42 Объявляет — const IAssetTools& AssetTools = FModuleManager::LoadModuleChecked<FAssetToolsModule>("AssetTools").Get();
43 Перебор — for (UFactory* FactoryCDO : AssetTools.GetNewAssetFactories())
45   Если (FactoryCDO->GetSupportedClass() == AssetClass)
47     Возвращает NewObject<UFactory>(GetTransientPackage(), FactoryCDO->GetClass())
50 Возвращает nullptr
```

<a id="sym-859506"></a>

## UE::CineAssemblyTools::Private::PopulateLinkedMetadata

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyToolsEditor/Private/CineAssemblyFactory.cpp, строка 54 · function

```
void UE::CineAssemblyTools::Private::PopulateLinkedMetadata(UCineAssembly * Assembly)
```

AST · строки 54–98

```
56 Объявляет — const UCineAssemblySchema* Schema = Assembly->GetSchema();
58 Перебор — for (const TPair<FString, FGuid>& MetadataLink : Assembly->MetadataLinks)
60   Если (!MetadataLink.Value.IsValid())
62     Переходит к следующей итерации — continue;
66   Объявляет — UObject* LinkedAsset = nullptr;
67   Если (const FAssemblyAssociatedAssetDesc* AssetDesc = Algo::FindBy(Assembly->AssociatedAssets, MetadataLink.Value, &FAssemblyAssociatedAssetDesc::AssetID))
69     Записывает в LinkedAsset значение AssetDesc->CreatedAsset.Get()
71   Иначе
73     Записывает в LinkedAsset значение Assembly->FindSubAssembly(MetadataLink.Value)
76   Если (!LinkedAsset)
78     Переходит к следующей итерации — continue;
82   Если (Schema && Algo::FindBy(Schema->GetAssemblyPropertyMetadata(), MetadataLink.Key, &FAssemblyMetadataDesc::Key))
84     Если (MetadataLink.Key == UCineAssemblySchema::DefaultLevelMetadataKey)
86       Записывает в Assembly->Level значение FSoftObjectPath(LinkedAsset)
88     Иначе
90       Вызывает ensureMsgf(false, TEXT("Unhandled linkable CineAssembly property: %s"), *MetadataLink.Key)
93   Иначе
95     Вызывает Assembly->SetMetadataAsString(MetadataLink.Key, LinkedAsset->GetPathName())
```

<a id="sym-859507"></a>

## UE::CineAssemblyTools::Private::GetDuplicatePath

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyToolsEditor/Private/CineAssemblyFactory.cpp, строка 101 · function

```
FString UE::CineAssemblyTools::Private::GetDuplicatePath(const FString & OriginalAssetPath,const FString & OriginalParentPath,const FString & NewParentPath)
```

AST · строки 101–113

```
104 Объявляет — FString BaseParent = OriginalParentPath;
105 Вызывает BaseParent.AppendChar('/')
107 Объявляет — FString RelativePath = FPaths::GetPath(OriginalAssetPath);
108 Вызывает FPaths::MakePathRelativeTo(RelativePath, *BaseParent)
110 Объявляет — FString Result = NewParentPath / RelativePath / FPaths::GetBaseFilename(OriginalAssetPath);
111 Вызывает FPaths::CollapseRelativeDirectories(Result)
112 Возвращает Result
```

<a id="sym-859508"></a>

## UE::CineAssemblyTools::Private::GetDuplicateSequenceNameAndPath

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyToolsEditor/Private/CineAssemblyFactory.cpp, строка 116 · function

```
FString UE::CineAssemblyTools::Private::GetDuplicateSequenceNameAndPath(UMovieSceneSequence * SequenceToDuplicate,UMovieSceneSequence * ParentSequence,const TMap<UMovieSceneSequence *,FString> & OriginalPaths)
```

AST · строки 116–123

```
119 Объявляет — const FString* OriginalPathPtr = OriginalPaths.Find(ParentSequence);
120 Объявляет — const FString OriginalParentPath = OriginalPathPtr ? *OriginalPathPtr : FPaths::GetPath(ParentSequence->GetPathName());
122 Возвращает GetDuplicatePath(SequenceToDuplicate->GetPathName(), OriginalParentPath, FPaths::GetPath(ParentSequence->GetPathName()))
```

<a id="sym-859509"></a>

## UE::CineAssemblyTools::Private::GetDuplicateSubLevelNameAndPath

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyToolsEditor/Private/CineAssemblyFactory.cpp, строка 126 · function

```
FString UE::CineAssemblyTools::Private::GetDuplicateSubLevelNameAndPath(const UWorld * OriginalSubLevel,const UWorld * OriginalPersistent,const UWorld * NewPersistent)
```

AST · строки 126–129

```
128 Возвращает GetDuplicatePath(OriginalSubLevel->GetPathName(), FPaths::GetPath(OriginalPersistent->GetPathName()), FPaths::GetPath(NewPersistent->GetPathName()))
```

<a id="sym-859510"></a>

## UE::CineAssemblyTools::Private::ApplyExternalAssetPreference

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyToolsEditor/Private/CineAssemblyFactory.cpp, строка 132 · function

```
bool UE::CineAssemblyTools::Private::ApplyExternalAssetPreference(FString & DesiredNameAndPath,const FString & TopLevelAssemblyPath,EDuplicateExternalAssetPreference ExternalAssetPreference)
```

AST · строки 132–151

```
134 Выбор ветви — switch (ExternalAssetPreference)
136   Ветка EDuplicateExternalAssetPreference::DoNotDuplicate
137     Возвращает false
139   Ветка EDuplicateExternalAssetPreference::DuplicateIntoAssemblyFolder
140     Записывает в DesiredNameAndPath значение TopLevelAssemblyPath / FPaths::GetBaseFilename(DesiredNameAndPath)
141     Возвращает true
143   Ветка EDuplicateExternalAssetPreference::DuplicateIntoOriginalFolder
144     Возвращает true
146   Ветка default
147     Вызывает checkNoEntry()
150 Возвращает true
```

<a id="sym-859511"></a>

## UE::CineAssemblyTools::Private::DuplicateSubsequencesImpl

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyToolsEditor/Private/CineAssemblyFactory.cpp, строка 154 · function

```
void UE::CineAssemblyTools::Private::DuplicateSubsequencesImpl(UMovieSceneSequence * ParentSequence,TMap<UMovieSceneSequence *,FString> & OriginalPaths,const FString & TopLevelAssemblyPath,EDuplicateExternalAssetPreference ExternalAssetPreference)
```

AST · строки 154–225

```
157 Если (const UCineAssembly* ParentAssembly = Cast<UCineAssembly>(ParentSequence))
159   Если (!ParentAssembly->SourceAssemblyPath.IsEmpty() && !OriginalPaths.Contains(ParentSequence))
161     Вызывает OriginalPaths.Add(ParentSequence, ParentAssembly->SourceAssemblyPath)
165 Объявляет — UMovieScene* MovieScene = ParentSequence->GetMovieScene();
166 Если (!MovieScene)
168   Завершает вызов без значения
171 Объявляет — const bool bIsReadOnly = MovieScene->IsReadOnly();
172 Вызывает MovieScene->SetReadOnly(false)
174 Перебор — for (UMovieSceneSection* Section : MovieScene->GetAllSections())
176   Если (UMovieSceneSubSection* SubSection = Cast<UMovieSceneSubSection>(Section))
178     Если (UMovieSceneSequence* Subsequence = SubSection->GetSequence())
181       Объявляет — UCineAssembly* ParentAssembly = Cast<UCineAssembly>(ParentSequence);
182       Если (ParentAssembly && ParentAssembly->SubAssemblies.Contains(SubSection))
184         Вызывает DuplicateSubsequencesImpl(Subsequence, OriginalPaths, TopLevelAssemblyPath, ExternalAssetPreference)
185         Переходит к следующей итерации — continue;
188       Объявляет — FString DesiredNameAndPath = GetDuplicateSequenceNameAndPath(Subsequence, ParentSequence, OriginalPaths);
190       Если (!FPaths::IsUnderDirectory(DesiredNameAndPath, TopLevelAssemblyPath))
192         Объявляет — const bool bShouldDuplicate = ApplyExternalAssetPreference(DesiredNameAndPath, TopLevelAssemblyPath, ExternalAssetPreference);
193         Если (!bShouldDuplicate)
196           Вызывает DuplicateSubsequencesImpl(Subsequence, OriginalPaths, TopLevelAssemblyPath, ExternalAssetPreference)
197           Переходит к следующей итерации — continue;
201       Объявляет — IAssetTools& AssetTools = FModuleManager::GetModuleChecked<FAssetToolsModule>("AssetTools").Get();
203       Объявляет — FString UniquePackageName;
204       Объявляет — FString UniqueAssetName;
205       Вызывает AssetTools.CreateUniqueAssetName(DesiredNameAndPath, TEXT(""), UniquePackageName, UniqueAssetName)
207       Объявляет — const FString DestinationFolder = FPaths::GetPath(UniquePackageName);
208       Объявляет — UMovieSceneSequence* DuplicateSubsequence = Cast<UMovieSceneSequence>(AssetTools.DuplicateAsset(UniqueAssetName, DestinationFolder, Subsequence));
209       Если (!DuplicateSubsequence)
211         Вызывает UE_LOGF(LogCineAssemblyFactory, Warning, "Failed to duplicate subsequence '%ls' under parent '%ls'", *Subsequence->GetPathName(), *ParentSequence->GetPathName())
212         Переходит к следующей итерации — continue;
215       Вызывает FCineAssemblySequencerUtilities::ReplaceSubSequence(SubSection, DuplicateSubsequence)
218       Вызывает OriginalPaths.Add(DuplicateSubsequence, FPaths::GetPath(Subsequence->GetPathName()))
219       Вызывает DuplicateSubsequencesImpl(DuplicateSubsequence, OriginalPaths, TopLevelAssemblyPath, ExternalAssetPreference)
224 Вызывает MovieScene->SetReadOnly(bIsReadOnly)
```

<a id="sym-859512"></a>

## UE::CineAssemblyTools::Private::DuplicateSubLevels

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyToolsEditor/Private/CineAssemblyFactory.cpp, строка 228 · function

```
void UE::CineAssemblyTools::Private::DuplicateSubLevels(const UWorld * OriginalWorld,UWorld * DuplicatedWorld,const FString & TopLevelAssemblyPath,EDuplicateExternalAssetPreference ExternalAssetPreference)
```

AST · строки 228–278

```
230 Если (!OriginalWorld || !DuplicatedWorld)
232   Завершает вызов без значения
235 Вызывает DuplicatedWorld->Modify()
237 Объявляет — IAssetTools& AssetTools = FModuleManager::LoadModuleChecked<FAssetToolsModule>("AssetTools").Get();
239 Перебор — for (ULevelStreaming* StreamingLevel : DuplicatedWorld->GetStreamingLevels())
241   Если (!StreamingLevel)
243     Переходит к следующей итерации — continue;
246   Объявляет — UWorld* OriginalSubLevel = StreamingLevel->GetWorldAsset().LoadSynchronous();
247   Если (!OriginalSubLevel)
249     Переходит к следующей итерации — continue;
253   Объявляет — FString DesiredNameAndPath = GetDuplicateSubLevelNameAndPath(OriginalSubLevel, OriginalWorld, DuplicatedWorld);
255   Если (!FPaths::IsUnderDirectory(DesiredNameAndPath, TopLevelAssemblyPath))
257     Объявляет — const bool bShouldDuplicate = ApplyExternalAssetPreference(DesiredNameAndPath, TopLevelAssemblyPath, ExternalAssetPreference);
258     Если (!bShouldDuplicate)
260       Переходит к следующей итерации — continue;
264   Объявляет — FString UniquePackageName;
265   Объявляет — FString UniqueAssetName;
266   Вызывает AssetTools.CreateUniqueAssetName(DesiredNameAndPath, FString(), UniquePackageName, UniqueAssetName)
268   Объявляет — UWorld* NewSubLevel = Cast<UWorld>(AssetTools.DuplicateAsset(UniqueAssetName, FPaths::GetPath(UniquePackageName), OriginalSubLevel));
269   Если (!NewSubLevel)
271     Вызывает UE_LOGF(LogCineAssemblyFactory, Warning, "Failed to duplicate sublevel '%ls' for assembly's persistent level '%ls'", *OriginalSubLevel->GetPathName(), *DuplicatedWorld->GetPathName())
272     Переходит к следующей итерации — continue;
275   Вызывает StreamingLevel->Modify()
276   Вызывает StreamingLevel->SetWorldAsset(TSoftObjectPtr<UWorld>(NewSubLevel))
```

<a id="sym-859513"></a>

## UE::CineAssemblyTools::Private::CreateAssetFromSource

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyToolsEditor/Private/CineAssemblyFactory.cpp, строка 281 · function

```
UObject * UE::CineAssemblyTools::Private::CreateAssetFromSource(UObject * SourceAsset,UCineAssembly * Assembly,FAssemblyAssociatedAssetDesc & AssetDesc,EDuplicateExternalAssetPreference ExternalAssetPreference)
```

AST · строки 281–370

```
283 Если (!Assembly)
285   Возвращает nullptr
288 Объявляет — UClass* AssetClass = AssetDesc.AssetClass.LoadSynchronous();
289 Если (!AssetClass)
291   Возвращает nullptr
295 Если (SourceAsset && !SourceAsset->IsA(AssetClass))
297   Вызывает UE_LOGF(LogCineAssemblyFactory, Warning, "Source asset '%ls' (class %ls) does not match the associated asset class '%ls' for assembly '%ls'; skipping", *SourceAsset->GetPathName(), *SourceAsset->GetClass()->GetName(), *AssetClass->GetName(), *Assembly->GetPathName())
302   Возвращает nullptr
305 Объявляет — FString AssetPath;
306 Объявляет — FString RootFolder;
307 Вызывает Assembly->GetAssetPathAndRootFolder(AssetPath, RootFolder)
309 Объявляет — const FText ResolvedName = UCineAssemblyNamingTokens::GetResolvedText(AssetDesc.AssetName.Template, Assembly);
310 Объявляет — const FText ResolvedPath = UCineAssemblyNamingTokens::GetResolvedText(AssetDesc.RelativePath.Template, Assembly);
311 Объявляет — const FString DestinationPath = RootFolder / ResolvedPath.ToString();
313 Объявляет — IAssetTools& AssetTools = FModuleManager::LoadModuleChecked<FAssetToolsModule>("AssetTools").Get();
315 Объявляет — FString UniquePackageName;
316 Объявляет — FString UniqueAssetName;
317 Вызывает AssetTools.CreateUniqueAssetName(DestinationPath / ResolvedName.ToString(), FString(), UniquePackageName, UniqueAssetName)
320 Объявляет — FText InvalidPackageError;
321 Если (!AssetViewUtils::IsValidPackageForCooking(UniquePackageName, InvalidPackageError))
323   Вызывает UE_LOGF(LogCineAssemblyFactory, Warning, "Cannot create associated asset at '%ls' for assembly '%ls': %ls", *UniquePackageName, *Assembly->GetPathName(), *InvalidPackageError.ToString())
324   Возвращает nullptr
327 Если (!SourceAsset)
329   Объявляет — UFactory* Factory = CreateFactoryForClass(AssetClass);
330   Объявляет — UObject* NewAsset = AssetTools.CreateAsset(UniqueAssetName, FPaths::GetPath(UniquePackageName), AssetClass, Factory);
332   Если (!NewAsset)
334     Вызывает UE_LOGF(LogCineAssemblyFactory, Warning, "Failed to create associated asset at '%ls' for assembly '%ls'", *UniquePackageName, *Assembly->GetPathName())
337   Возвращает NewAsset
342 Объявляет — TArray<FWorldPartitionReference> ActorReferences;
343 Если (UWorld* SourceWorld = Cast<UWorld>(SourceAsset))
345   Если (UWorldPartition* Partition = SourceWorld->GetWorldPartition())
347     Если (!Partition->IsInitialized())
349       Вызывает Partition->Initialize(SourceWorld, FTransform::Identity)
351     Вызывает Partition->LoadAllActors(ActorReferences)
355 Объявляет — UObject* DuplicateAsset = AssetTools.DuplicateAsset(UniqueAssetName, FPaths::GetPath(UniquePackageName), SourceAsset);
356 Если (!DuplicateAsset)
358   Вызывает UE_LOGF(LogCineAssemblyFactory, Warning, "Failed to duplicate associated asset '%ls' for assembly '%ls'", *SourceAsset->GetPathName(), *Assembly->GetPathName())
359   Возвращает nullptr
363 Если (UWorld* DuplicatedWorld = Cast<UWorld>(DuplicateAsset))
365   Объявляет — const UWorld* OriginalWorld = Cast<UWorld>(SourceAsset);
366   Вызывает DuplicateSubLevels(OriginalWorld, DuplicatedWorld, RootFolder, ExternalAssetPreference)
369 Возвращает DuplicateAsset
```

<a id="sym-859514"></a>

## UCineAssemblyFactory::UCineAssemblyFactory

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyToolsEditor/Private/CineAssemblyFactory.cpp, строка 373 · function

```
UCineAssemblyFactory::UCineAssemblyFactory()
```

AST · строки 373–378

```
375 Записывает в SupportedClass значение UCineAssembly::StaticClass()
376 Записывает в bCreateNew значение true
377 Записывает в bEditAfterNew значение true
```

<a id="sym-859515"></a>

## UCineAssemblyFactory::CanCreateNew

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyToolsEditor/Private/CineAssemblyFactory.cpp, строка 380 · function

```
bool UCineAssemblyFactory::CanCreateNew() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 380–383

```
382 Возвращает true
```

<a id="sym-859516"></a>

## UCineAssemblyFactory::ConfigureProperties

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyToolsEditor/Private/CineAssemblyFactory.cpp, строка 385 · function

```
bool UCineAssemblyFactory::ConfigureProperties()
```

AST · строки 385–405

```
387 Объявляет — IContentBrowserSingleton& ContentBrowser = FModuleManager::LoadModuleChecked<FContentBrowserModule>("ContentBrowser").Get();
388 Объявляет — const FString CurrentPath = ContentBrowser.GetCurrentPath().GetInternalPathString();
390 Объявляет — TSharedRef<SCineAssemblyConfigWindow> CineAssemblyConfigWindow = SNew(SCineAssemblyConfigWindow, CurrentPath);
392 Объявляет — const IMainFrameModule& MainFrameModule = FModuleManager::LoadModuleChecked<IMainFrameModule>(TEXT("MainFrame"));
393 Объявляет — const TSharedPtr<SWindow> ParentWindow = MainFrameModule.GetParentWindow();
395 Если (ParentWindow.IsValid())
397   Вызывает FSlateApplication::Get().AddWindowAsNativeChild(CineAssemblyConfigWindow, ParentWindow.ToSharedRef())
399 Иначе
401   Вызывает FSlateApplication::Get().AddWindow(CineAssemblyConfigWindow)
404 Возвращает false
```

<a id="sym-859517"></a>

## UCineAssemblyFactory::FactoryCreateNew

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyToolsEditor/Private/CineAssemblyFactory.cpp, строка 407 · function

```
UObject * UCineAssemblyFactory::FactoryCreateNew(UClass * Class,UObject * InParent,FName Name,EObjectFlags Flags,UObject * Context,FFeedbackContext * Warn)
```

AST · строки 407–414

```
410 Объявляет — UCineAssembly* NewAssembly = NewObject<UCineAssembly>(InParent, Name, Flags);
411 Вызывает NewAssembly->Initialize()
413 Возвращает NewAssembly
```

<a id="sym-859518"></a>

## UCineAssemblyFactory::MakeAssemblyPackageName

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyToolsEditor/Private/CineAssemblyFactory.cpp, строка 416 · function

```
FString UCineAssemblyFactory::MakeAssemblyPackageName(UCineAssembly * ConfiguredAssembly,const FString & CreateAssetPath)
```

AST · строки 416–422

```
419 Записывает в ConfiguredAssembly->PathRelativeToRoot.Resolved значение UCineAssemblyNamingTokens::GetResolvedText(ConfiguredAssembly->PathRelativeToRoot.Template, ConfiguredAssembly)
421 Возвращает CreateAssetPath / ConfiguredAssembly->PathRelativeToRoot.Resolved.ToString() / ConfiguredAssembly->AssemblyName.Resolved.ToString()
```

<a id="sym-859519"></a>

## UCineAssemblyFactory::MakeUniqueNameAndPath

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyToolsEditor/Private/CineAssemblyFactory.cpp, строка 424 · function

```
bool UCineAssemblyFactory::MakeUniqueNameAndPath(UCineAssembly * ConfiguredAssembly,const FString & CreateAssetPath,FString & UniquePackageName,FString & UniqueAssetName)
```

AST · строки 424–457

```
426 Объявляет — const FString DesiredPackageName = MakeAssemblyPackageName(ConfiguredAssembly, CreateAssetPath);
429 Объявляет — FText InvalidPackageError;
430 Если (!AssetViewUtils::IsValidPackageForCooking(DesiredPackageName, InvalidPackageError))
432   Вызывает UE_LOGF(LogCineAssemblyFactory, Warning, "Cannot create assembly at '%ls': %ls", *DesiredPackageName, *InvalidPackageError.ToString())
433   Возвращает false
437 Объявляет — const FString AssemblyName = ConfiguredAssembly->AssemblyName.Resolved.ToString();
438 Объявляет — const FString DesiredSuffix = TEXT("");
440 Объявляет — IAssetTools& AssetTools = FModuleManager::GetModuleChecked<FAssetToolsModule>("AssetTools").Get();
441 Вызывает AssetTools.CreateUniqueAssetName(DesiredPackageName, DesiredSuffix, UniquePackageName, UniqueAssetName)
444 Если (UniqueAssetName != AssemblyName)
446   Записывает в ConfiguredAssembly->AssemblyName.Template значение UniqueAssetName
447   Записывает в ConfiguredAssembly->AssemblyName.Resolved значение FText::FromString(UniqueAssetName)
453   Возвращает MakeUniqueNameAndPath(ConfiguredAssembly, CreateAssetPath, UniquePackageName, UniqueAssetName)
456 Возвращает true
```

<a id="sym-859520"></a>

## UCineAssemblyFactory::CreateConfiguredAssembly

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyToolsEditor/Private/CineAssemblyFactory.cpp, строка 459 · function

```
bool UCineAssemblyFactory::CreateConfiguredAssembly(UCineAssembly * ConfiguredAssembly,const FString & CreateAssetPath)
```

AST · строки 459–539

```
463 Если (ConfiguredAssembly->GetPackage() != GetTransientPackage())
465   Возвращает true
469 Записывает в ConfiguredAssembly->AssemblyName.Resolved значение UCineAssemblyNamingTokens::GetResolvedText(ConfiguredAssembly->AssemblyName.Template, ConfiguredAssembly)
472 Если (ConfiguredAssembly->AssemblyName.Resolved.IsEmpty() || FName(*ConfiguredAssembly->AssemblyName.Resolved.ToString()).IsNone())
474   Записывает в ConfiguredAssembly->AssemblyName.Resolved значение LOCTEXT("NewCineAssemblyName", "NewCineAssembly")
475   Записывает в ConfiguredAssembly->AssemblyName.Template значение ConfiguredAssembly->AssemblyName.Resolved.ToString()
478 Объявляет — FString UniquePackageName;
479 Объявляет — FString UniqueAssetName;
480 Если (!MakeUniqueNameAndPath(ConfiguredAssembly, CreateAssetPath, UniquePackageName, UniqueAssetName))
482   Возвращает false
487 Объявляет — UPackage* Package = CreatePackage(*UniquePackageName);
488 Вызывает ConfiguredAssembly->Rename(*UniqueAssetName, Package)
490 Объявляет — const EObjectFlags Flags = RF_Public | RF_Standalone | RF_Transactional;
491 Вызывает ConfiguredAssembly->SetFlags(Flags)
492 Вызывает ConfiguredAssembly->ClearFlags(RF_Transient)
495 Если (const UCineAssemblySchema* Schema = ConfiguredAssembly->GetSchema())
497   Перебор — for (const FAssemblyMetadataDesc& MetadataDesc : Schema->AssemblyMetadata)
499     Если (MetadataDesc.Type == ECineAssemblyMetadataType::String && MetadataDesc.bEvaluateTokens)
501       Объявляет — FTemplateString TemplateString;
502       Если (ConfiguredAssembly->GetMetadataAsTokenString(MetadataDesc.Key, TemplateString))
504         Записывает в TemplateString.Resolved значение UCineAssemblyNamingTokens::GetResolvedText(TemplateString.Template, ConfiguredAssembly)
505         Вызывает ConfiguredAssembly->SetMetadataAsTokenString(MetadataDesc.Key, TemplateString)
511 Вызывает CreateSubFolders(ConfiguredAssembly)
512 Вызывает ConfiguredAssembly->ResolveMovieSceneTokens()
515 Вызывает CreateConfiguredSubAssemblies(ConfiguredAssembly, CreateAssetPath)
518 Вызывает CreateAssociatedAssets(ConfiguredAssembly)
521 Вызывает UE::CineAssemblyToolsAnalytics::RecordEvent_CreateAssembly(ConfiguredAssembly)
524 Вызывает FAssetRegistryModule::AssetCreated(ConfiguredAssembly)
527 Вызывает Package->MarkPackageDirty()
530 Объявляет — IContentBrowserSingleton& ContentBrowser = FModuleManager::LoadModuleChecked<FContentBrowserModule>("ContentBrowser").Get();
531 Вызывает ContentBrowser.SetSelectedPaths({ CreateAssetPath }, true)
533 Если (UCineAssemblyEditorSubsystem* EditorSubsystem = GEditor ? GEditor->GetEditorSubsystem<UCineAssemblyEditorSubsystem>() : nullptr)
535   Вызывает EditorSubsystem->OnAssemblyCreated.Broadcast(ConfiguredAssembly)
538 Возвращает true
```

<a id="sym-859521"></a>

## UCineAssemblyFactory::CreateConfiguredSubAssemblies

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyToolsEditor/Private/CineAssemblyFactory.cpp, строка 541 · function

```
void UCineAssemblyFactory::CreateConfiguredSubAssemblies(UCineAssembly * ConfiguredAssembly,const FString & CreateAssetPath)
```

AST · строки 541–606

```
544 Объявляет — TArray<UMovieSceneSubSection*> SectionsToRemove;
546 Перебор — for (UMovieSceneTrack* Track : ConfiguredAssembly->GetMovieScene()->GetTracks())
548   Если (UMovieSceneSubTrack* SubTrack = Cast<UMovieSceneSubTrack>(Track))
550     Перебор — for (UMovieSceneSection* Section : SubTrack->GetAllSections())
552       Если (UMovieSceneSubSection* SubSection = Cast<UMovieSceneSubSection>(Section))
555         Объявляет — UCineAssembly* SubAssembly = Cast<UCineAssembly>(SubSection->GetSequence());
556         Если (SubAssembly && SubAssembly->GetPackage() == GetTransientPackage())
558           Если (!SubAssembly->bShouldCreate)
560             Вызывает SectionsToRemove.Add(SubSection)
561             Переходит к следующей итерации — continue;
564           Записывает в SubAssembly->ParentAssembly значение ConfiguredAssembly
565           Записывает в SubAssembly->Level значение ConfiguredAssembly->Level
566           Записывает в SubAssembly->Production значение ConfiguredAssembly->Production
567           Записывает в SubAssembly->ProductionName значение ConfiguredAssembly->ProductionName
569           Записывает в SubAssembly->PathRelativeToParent.Resolved значение UCineAssemblyNamingTokens::GetResolvedText(SubAssembly->PathRelativeToParent.Template, ConfiguredAssembly)
572           Объявляет — const bool bResult = CreateConfiguredAssembly(SubAssembly, CreateAssetPath / SubAssembly->PathRelativeToParent.Resolved.ToString());
573           Если (!bResult)
575             Вызывает UE_LOGF(LogCineAssemblyFactory, Warning, "Failed to create SubAssembly '%ls'. Removing it from parent '%ls'.", *SubAssembly->AssemblyName.Resolved.ToString(), *ConfiguredAssembly->GetPathName())
579             Вызывает SectionsToRemove.Add(SubSection)
588 Перебор — for (UMovieSceneSubSection* SectionToRemove : SectionsToRemove)
590   Если (UMovieSceneTrack* OwningTrack = SectionToRemove->GetTypedOuter<UMovieSceneTrack>())
592     Вызывает OwningTrack->RemoveSection(*SectionToRemove)
593     Если (OwningTrack->GetAllSections().IsEmpty())
595       Вызывает ConfiguredAssembly->GetMovieScene()->RemoveTrack(*OwningTrack)
598   Вызывает ConfiguredAssembly->SubAssemblies.Remove(SectionToRemove)
602 Если (!SectionsToRemove.IsEmpty())
604   Вызывает ConfiguredAssembly->ValidateMetadataLinks()
```

<a id="sym-859522"></a>

## UCineAssemblyFactory::CreateSubFolders

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyToolsEditor/Private/CineAssemblyFactory.cpp, строка 608 · function

```
void UCineAssemblyFactory::CreateSubFolders(UCineAssembly * Assembly)
```

AST · строки 608–662

```
610 Если (!Assembly)
612   Завершает вызов без значения
616 Объявляет — FString AssemblyPath;
617 Объявляет — FString AssemblyRootFolder;
618 Вызывает Assembly->GetAssetPathAndRootFolder(AssemblyPath, AssemblyRootFolder)
621 Перебор — for (FTemplateString& FolderPath : Assembly->DefaultFolderNames)
624   Записывает в FolderPath.Resolved значение UCineAssemblyNamingTokens::GetResolvedText(FolderPath.Template, Assembly)
626   Если (FolderPath.Resolved.IsEmpty())
628     Переходит к следующей итерации — continue;
631   Объявляет — const FString PathToCreate = AssemblyRootFolder / FolderPath.Resolved.ToString();
635   Объявляет — FText InvalidPackageError;
636   Если (!AssetViewUtils::IsValidPackageForCooking(PathToCreate, InvalidPackageError))
638     Вызывает UE_LOGF(LogCineAssemblyFactory, Warning, "Cannot create folder '%ls' for assembly '%ls': %ls", *PathToCreate, *Assembly->GetPathName(), *InvalidPackageError.ToString())
639     Переходит к следующей итерации — continue;
642   Объявляет — const FString RelativeFilePath = FPackageName::LongPackageNameToFilename(PathToCreate);
643   Объявляет — const FString AbsoluteFilePath = FPaths::ConvertRelativePathToFull(RelativeFilePath);
646   Если (IFileManager::Get().DirectoryExists(*AbsoluteFilePath))
648     Переходит к следующей итерации — continue;
651   Объявляет — constexpr bool bCreateParentFoldersIfMissing = true;
652   Если (IFileManager::Get().MakeDirectory(*AbsoluteFilePath, bCreateParentFoldersIfMissing))
654     Объявляет — FAssetRegistryModule& AssetRegistryModule = FModuleManager::GetModuleChecked<FAssetRegistryModule>("AssetRegistry");
655     Вызывает AssetRegistryModule.Get().AddPath(PathToCreate)
657   Иначе
659     Вызывает UE_LOGF(LogCineAssemblyFactory, Warning, "Failed to create folder '%ls' for assembly '%ls'", *AbsoluteFilePath, *Assembly->GetPathName())
```

<a id="sym-859523"></a>

## UCineAssemblyFactory::DuplicateSubsequences

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyToolsEditor/Private/CineAssemblyFactory.cpp, строка 664 · function

```
void UCineAssemblyFactory::DuplicateSubsequences(UCineAssembly * Assembly,EDuplicateExternalAssetPreference ExternalAssetPreference)
```

AST · строки 664–670

```
666 Объявляет — const FString AssemblyPath = FPaths::GetPath(Assembly->GetPathName());
668 Объявляет — TMap<UMovieSceneSequence*, FString> OriginalPaths;
669 Вызывает UE::CineAssemblyTools::Private::DuplicateSubsequencesImpl(Assembly, OriginalPaths, AssemblyPath, ExternalAssetPreference)
```

<a id="sym-859524"></a>

## UCineAssemblyFactory::CreateAssociatedAssets

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyToolsEditor/Private/CineAssemblyFactory.cpp, строка 672 · function

```
void UCineAssemblyFactory::CreateAssociatedAssets(UCineAssembly * ConfiguredAssembly)
```

AST · строки 672–726

```
674 Объявляет — using namespace UE::CineAssemblyTools::Private;
676 Если (!ConfiguredAssembly)
678   Завершает вызов без значения
682 Объявляет — const int32 NumAssociatedAssetsRemoved = ConfiguredAssembly->AssociatedAssets.RemoveAll([](const FAssemblyAssociatedAssetDesc& AssetDesc) { return !AssetDesc.bShouldCreate; });
683 Если (NumAssociatedAssetsRemoved > 0)
685   Вызывает ConfiguredAssembly->ValidateMetadataLinks()
688 Перебор — for (FAssemblyAssociatedAssetDesc& AssetDesc : ConfiguredAssembly->AssociatedAssets)
691   Если (!AssetDesc.CreatedAsset.IsNull())
693     Переходит к следующей итерации — continue;
697   Объявляет — UObject* SourceAsset = nullptr;
698   Если (!AssetDesc.TemplateAsset.IsNull())
700     Записывает в SourceAsset значение AssetDesc.TemplateAsset.LoadSynchronous()
701     Если (!SourceAsset)
703       Вызывает UE_LOGF(LogCineAssemblyFactory, Warning, "Template asset '%ls' could not be loaded for assembly '%ls'. A new asset will be created instead.", *AssetDesc.TemplateAsset.ToString(), *ConfiguredAssembly->GetPathName())
707   Если (UObject* NewAsset = CreateAssetFromSource(SourceAsset, ConfiguredAssembly, AssetDesc, EDuplicateExternalAssetPreference::DuplicateIntoAssemblyFolder))
709     Записывает в AssetDesc.CreatedAsset значение NewAsset
711   Иначе
713     Вызывает UE_LOGF(LogCineAssemblyFactory, Warning, "Failed to create Associated Asset '%ls'. Removing it from assembly '%ls'.", *AssetDesc.AssetName.Template, *ConfiguredAssembly->GetPathName())
718 Объявляет — const int32 NumRemoved = ConfiguredAssembly->AssociatedAssets.RemoveAll([](const FAssemblyAssociatedAssetDesc& AssetDesc) { return AssetDesc.CreatedAsset.IsNull(); });
719 Если (NumRemoved > 0)
721   Вызывает ConfiguredAssembly->ValidateMetadataLinks()
725 Вызывает PopulateLinkedMetadata(ConfiguredAssembly)
```

<a id="sym-859525"></a>

## UCineAssemblyFactory::CreateAssociatedAssets::__anon3ca59d980102

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyToolsEditor/Private/CineAssemblyFactory.cpp, строка 682 · function

```
UCineAssemblyFactory::CreateAssociatedAssets::__anon3ca59d980102(const FAssemblyAssociatedAssetDesc& AssetDesc)
```

Лямбда AST · строки 682–682

```
682 Захват лямбды — []
682 Возвращает !AssetDesc.bShouldCreate
```

<a id="sym-859526"></a>

## UCineAssemblyFactory::CreateAssociatedAssets::__anon3ca59d980202

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyToolsEditor/Private/CineAssemblyFactory.cpp, строка 718 · function

```
UCineAssemblyFactory::CreateAssociatedAssets::__anon3ca59d980202(const FAssemblyAssociatedAssetDesc& AssetDesc)
```

Лямбда AST · строки 718–718

```
718 Захват лямбды — []
718 Возвращает AssetDesc.CreatedAsset.IsNull()
```

<a id="sym-859527"></a>

## UCineAssemblyFactory::DuplicateAssociatedAsset

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyToolsEditor/Private/CineAssemblyFactory.cpp, строка 728 · function

```
void UCineAssemblyFactory::DuplicateAssociatedAsset(UCineAssembly * DuplicatedAssembly,FAssemblyAssociatedAssetDesc & AssetDesc,EDuplicateExternalAssetPreference ExternalAssetPreference)
```

AST · строки 728–741

```
731 Объявляет — UObject* OriginalAsset = AssetDesc.CreatedAsset.LoadSynchronous();
732 Если (!OriginalAsset)
734   Завершает вызов без значения
737 Если (UObject* DuplicateAsset = UE::CineAssemblyTools::Private::CreateAssetFromSource(OriginalAsset, DuplicatedAssembly, AssetDesc, ExternalAssetPreference))
739   Записывает в AssetDesc.CreatedAsset значение DuplicateAsset
```

<a id="sym-859528"></a>

## UCineAssemblyFactory::DuplicateAssociatedAssets

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyToolsEditor/Private/CineAssemblyFactory.cpp, строка 743 · function

```
void UCineAssemblyFactory::DuplicateAssociatedAssets(UCineAssembly * DuplicatedAssembly,EDuplicateExternalAssetPreference ExternalAssetPreference)
```

AST · строки 743–772

```
745 Если (!DuplicatedAssembly)
747   Завершает вызов без значения
752 Если (!DuplicatedAssembly->SourceAssemblyPath.IsEmpty())
754   Перебор — for (FAssemblyAssociatedAssetDesc& AssetDesc : DuplicatedAssembly->AssociatedAssets)
756     Вызывает DuplicateAssociatedAsset(DuplicatedAssembly, AssetDesc, ExternalAssetPreference)
761 Вызывает UE::CineAssemblyTools::Private::PopulateLinkedMetadata(DuplicatedAssembly)
764 Перебор — for (UMovieSceneSubSection* SubSection : DuplicatedAssembly->SubAssemblies)
766   Объявляет — UCineAssembly* SubAssembly = SubSection ? Cast<UCineAssembly>(SubSection->GetSequence()) : nullptr;
767   Если (SubAssembly)
769     Вызывает DuplicateAssociatedAssets(SubAssembly, ExternalAssetPreference)
```

<a id="sym-859529"></a>

## UCineAssemblyFactory::PopulateLinkedMetadataRecursive

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyToolsEditor/Private/CineAssemblyFactory.cpp, строка 774 · function

```
void UCineAssemblyFactory::PopulateLinkedMetadataRecursive(UCineAssembly * Assembly)
```

AST · строки 774–793

```
776 Если (!Assembly)
778   Завершает вызов без значения
781 Вызывает UE::CineAssemblyTools::Private::PopulateLinkedMetadata(Assembly)
783 Перебор — for (UMovieSceneSubSection* SubSection : Assembly->SubAssemblies)
785   Объявляет — UCineAssembly* SubAssembly = SubSection ? Cast<UCineAssembly>(SubSection->GetSequence()) : nullptr;
788   Если (SubAssembly && SubAssembly->ParentAssembly.ResolveObject() == Assembly)
790     Вызывает PopulateLinkedMetadataRecursive(SubAssembly)
```

<a id="sym-859530"></a>

## UCineAssemblyFactory::CreateConfiguredAssembly

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyToolsEditor/Private/CineAssemblyFactory.h, строка 36 · prototype

```
bool UCineAssemblyFactory::CreateConfiguredAssembly(UCineAssembly * ConfiguredAssembly,const FString & CreateAssetPath)
```

[Разбор связанной реализации](symbols-0860.md#sym-859520)

Комментарий исходника

```
Takes a pre-configured, transient assembly, creates a valid package for it, and initializes it.
Returns true on success. Returns false if the assembly could not be persisted (e.g. resulting package path was too long).
When called recursively for a SubAssembly, a false return is the caller's signal to remove the dangling section from the parent.
```

<a id="sym-859531"></a>

## UCineAssemblyFactory::CreateConfiguredSubAssemblies

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyToolsEditor/Private/CineAssemblyFactory.h, строка 39 · prototype

```
void UCineAssemblyFactory::CreateConfiguredSubAssemblies(UCineAssembly * ConfiguredAssembly,const FString & CreateAssetPath)
```

[Разбор связанной реализации](symbols-0860.md#sym-859521)

Комментарий исходника

```
Create a valid package for each SubAssembly found in a SubSequence or Shot Track of the input Assembly's MovieScene
```

<a id="sym-859532"></a>

## UCineAssemblyFactory::CreateSubFolders

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyToolsEditor/Private/CineAssemblyFactory.h, строка 42 · prototype

```
void UCineAssemblyFactory::CreateSubFolders(UCineAssembly * Assembly)
```

[Разбор связанной реализации](symbols-0860.md#sym-859522)

Комментарий исходника

```
Create the content folders specified by the input Assembly's DefaultFolderNames.
```

<a id="sym-859533"></a>

## UCineAssemblyFactory::DuplicateSubsequences

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyToolsEditor/Private/CineAssemblyFactory.h, строка 48 · prototype

```
void UCineAssemblyFactory::DuplicateSubsequences(UCineAssembly * Assembly,EDuplicateExternalAssetPreference ExternalAssetPreference=EDuplicateExternalAssetPreference::DuplicateIntoAssemblyFolder)
```

[Разбор связанной реализации](symbols-0860.md#sym-859523)

Комментарий исходника

```
Recursively duplicate all subsequences of the input Assembly. This will skip over managed SubAssemblies which are handled by CreateConfiguredSubAssemblies.
Note: The input assembly should have its SourceAssemblyPath set before calling this, so that relative paths can be computed correctly for the duplicated subsequences.
```

<a id="sym-859534"></a>

## UCineAssemblyFactory::CreateAssociatedAssets

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyToolsEditor/Private/CineAssemblyFactory.h, строка 51 · prototype

```
void UCineAssemblyFactory::CreateAssociatedAssets(UCineAssembly * ConfiguredAssembly)
```

[Разбор связанной реализации](symbols-0860.md#sym-859524)

Комментарий исходника

```
Create new assets for each associated asset definition on the input Assembly
```

<a id="sym-859535"></a>

## UCineAssemblyFactory::DuplicateAssociatedAsset

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyToolsEditor/Private/CineAssemblyFactory.h, строка 54 · prototype

```
void UCineAssemblyFactory::DuplicateAssociatedAsset(UCineAssembly * DuplicatedAssembly,FAssemblyAssociatedAssetDesc & AssetDesc,EDuplicateExternalAssetPreference ExternalAssetPreference=EDuplicateExternalAssetPreference::DuplicateIntoAssemblyFolder)
```

[Разбор связанной реализации](symbols-0860.md#sym-859527)

Комментарий исходника

```
Duplicate the input asset associated with the duplicated assembly
```

<a id="sym-859536"></a>

## UCineAssemblyFactory::DuplicateAssociatedAssets

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyToolsEditor/Private/CineAssemblyFactory.h, строка 57 · prototype

```
void UCineAssemblyFactory::DuplicateAssociatedAssets(UCineAssembly * DuplicatedAssembly,EDuplicateExternalAssetPreference ExternalAssetPreference=EDuplicateExternalAssetPreference::DuplicateIntoAssemblyFolder)
```

[Разбор связанной реализации](symbols-0860.md#sym-859528)

Комментарий исходника

```
Duplicate the associated assets of a duplicated assembly, updating each definition's CreatedAsset to point to the duplicate
```

<a id="sym-859537"></a>

## UCineAssemblyFactory::PopulateLinkedMetadataRecursive

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyToolsEditor/Private/CineAssemblyFactory.h, строка 60 · prototype

```
void UCineAssemblyFactory::PopulateLinkedMetadataRecursive(UCineAssembly * Assembly)
```

[Разбор связанной реализации](symbols-0860.md#sym-859529)

Комментарий исходника

```
Populate metadata fields of the input assembly (and managed SubAssemblies) that are linked to associated assets
```

<a id="sym-859538"></a>

## UCineAssemblyFactory::MakeAssemblyPackageName

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyToolsEditor/Private/CineAssemblyFactory.h, строка 63 · prototype

```
FString UCineAssemblyFactory::MakeAssemblyPackageName(UCineAssembly * ConfiguredAssembly,const FString & CreateAssetPath)
```

[Разбор связанной реализации](symbols-0860.md#sym-859518)

Комментарий исходника

```
Takes a CineAssembly and a creation path and makes a formatted CineAssembly package name.
```

<a id="sym-859539"></a>

## UCineAssemblyFactory::MakeUniqueNameAndPath

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyToolsEditor/Private/CineAssemblyFactory.h, строка 66 · prototype

```
bool UCineAssemblyFactory::MakeUniqueNameAndPath(UCineAssembly * ConfiguredAssembly,const FString & CreateAssetPath,FString & UniquePackageName,FString & UniqueAssetName)
```

[Разбор связанной реализации](symbols-0860.md#sym-859519)

Комментарий исходника

```
Recursively evaluates the default assembly name and path until a unique combination is found
```

<a id="sym-859540"></a>

## UCineAssemblyFactory::UCineAssemblyFactory

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyToolsEditor/Private/CineAssemblyFactory.h, строка 69 · prototype

```
UCineAssemblyFactory::UCineAssemblyFactory()
```

[Разбор связанной реализации](symbols-0860.md#sym-859514)

<a id="sym-859541"></a>

## UCineAssemblyFactory::FactoryCreateNew

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyToolsEditor/Private/CineAssemblyFactory.h, строка 72 · prototype

```
UObject * UCineAssemblyFactory::FactoryCreateNew(UClass * Class,UObject * InParent,FName Name,EObjectFlags Flags,UObject * Context,FFeedbackContext * Warn)
```

[Разбор связанной реализации](symbols-0860.md#sym-859517)

Комментарий исходника

```
Begin UFactory Interface
```

<a id="sym-859542"></a>

## UCineAssemblyFactory::CanCreateNew

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyToolsEditor/Private/CineAssemblyFactory.h, строка 73 · prototype

```
bool UCineAssemblyFactory::CanCreateNew() const
```

[Разбор связанной реализации](symbols-0860.md#sym-859515)

<a id="sym-859543"></a>

## UCineAssemblyFactory::ConfigureProperties

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyToolsEditor/Private/CineAssemblyFactory.h, строка 74 · prototype

```
bool UCineAssemblyFactory::ConfigureProperties()
```

[Разбор связанной реализации](symbols-0860.md#sym-859516)

<a id="sym-859544"></a>

## FCineAssemblyMetadataCustomization::MakeInstance

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyToolsEditor/Private/CineAssemblyMetadataCustomization.cpp, строка 30 · function

```
TSharedRef<IPropertyTypeCustomization> FCineAssemblyMetadataCustomization::MakeInstance()
```

Возвращает результат MakeShareable с аргументами new FCineAssemblyMetadataCustomization. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 30–33

```
32 Возвращает MakeShareable(new FCineAssemblyMetadataCustomization)
```

<a id="sym-859545"></a>

## FCineAssemblyMetadataCustomization::CustomizeHeader

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyToolsEditor/Private/CineAssemblyMetadataCustomization.cpp, строка 35 · function

```
void FCineAssemblyMetadataCustomization::CustomizeHeader(TSharedRef<IPropertyHandle> InPropertyHandle,FDetailWidgetRow & HeaderRow,IPropertyTypeCustomizationUtils & CustomizationUtils)
```

AST · строки 35–45

```
37 Операция — HeaderRow.NameContent() [ InPropertyHandle->CreatePropertyNameWidget() ] .ValueContent() [ InPropertyHandle->CreatePropertyValueWidget() ]
```

<a id="sym-859546"></a>

## FCineAssemblyMetadataCustomization::MakeStringDefaultValueWidget

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyToolsEditor/Private/CineAssemblyMetadataCustomization.cpp, строка 47 · function

```
TSharedRef<SWidget> FCineAssemblyMetadataCustomization::MakeStringDefaultValueWidget(FAssemblyMetadataDesc & MetadataDesc,TSharedRef<IPropertyHandle> PropertyHandle)
```

AST · строки 47–112

```
49 Объявляет — TSharedPtr<IPropertyHandle> MetadataEvaluateTokensHandle = PropertyHandle->GetChildHandle(GET_MEMBER_NAME_CHECKED(FAssemblyMetadataDesc, bEvaluateTokens));
51 Объявляет — TSharedPtr<SWidgetSwitcher> StringValueWidget = SNew(SWidgetSwitcher) .WidgetIndex_Lambda([MetadataEvaluateTokensHandle]() { bool bValue = false; MetadataEvaluateTokensHandle->GetValue(bValue); return static_cast<int32>(bValue); });
59 Объявляет — const int32 EvalFalseIndex = 0;
60 Объявляет — const int32 EvalTrueIndex = 1;
62 Объявляет — FNamingTokenFilterArgs FilterArgs;
63 Вызывает FilterArgs.AdditionalNamespacesToInclude.Add(UCineAssemblyNamingTokens::TokenNamespace)
65 Операция — StringValueWidget->AddSlot(EvalFalseIndex) [ SNew(SMultiLineEditableTextBox) .Font(FAppStyle::GetFontStyle(TEXT("PropertyWindow.NormalFont"))) .AutoWrapText(true) .Text_Lambda([&MetadataDesc]() -> FText { if (const FString* Value = MetadataDesc.DefaultValue.TryGet<FString>()) { return FText::FromString(*Value); } return FText::GetEmpty(); }) .OnTextCommitted_Lambda([&MetadataDesc](const FText& InText, ETextCommit::Type InCommitType) { MetadataDesc.DefaultValue.Set<FString>(InText.ToString()); }) ]
84 Операция — StringValueWidget->AddSlot(EvalTrueIndex) [ SNew(SNamingTokensEditableTextBox) .AllowMultiLine(true) .Style(FCineAssemblyToolsStyle::Get(), "DetailsEditableTextBox") .ArgumentStyle(FCineAssemblyToolsStyle::Get(), "DetailsEditableTextBoxArguments") .ShouldEvaluateTokens(false) .FilterArgs(FilterArgs) .Text_Lambda([&MetadataDesc]() -> FText { if (const FString* Value = MetadataDesc.DefaultValue.TryGet<FString>()) { return FText::FromString(*Value); } return FText::GetEmpty(); }) .OnTextCommitted_Lambda([&MetadataDesc](const FText& InText, ETextCommit::Type InCommitType) { MetadataDesc.DefaultValue.Set<FString>(InText.ToString()); }) ]
106 Возвращает SNew(SBox) .MaxDesiredHeight(120.0f) .MinDesiredWidth(400) [ StringValueWidget.ToSharedRef() ]
```

<a id="sym-859547"></a>

## FCineAssemblyMetadataCustomization::MakeStringDefaultValueWidget::__anonb83d299a0102

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyToolsEditor/Private/CineAssemblyMetadataCustomization.cpp, строка 53 · function

```
FCineAssemblyMetadataCustomization::MakeStringDefaultValueWidget::__anonb83d299a0102()
```

Лямбда AST · строки 53–57

```
52 Захват лямбды — [MetadataEvaluateTokensHandle]
54 Объявляет — bool bValue = false;
55 Вызывает MetadataEvaluateTokensHandle->GetValue(bValue)
56 Возвращает static_cast<int32>(bValue)
```

<a id="sym-859548"></a>

## FCineAssemblyMetadataCustomization::MakeStringDefaultValueWidget::__anonb83d299a0202

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyToolsEditor/Private/CineAssemblyMetadataCustomization.cpp, строка 71 · function

```
FText FCineAssemblyMetadataCustomization::MakeStringDefaultValueWidget::__anonb83d299a0202()
```

Лямбда AST · строки 71–77

```
70 Захват лямбды — [&MetadataDesc]
72 Если (const FString* Value = MetadataDesc.DefaultValue.TryGet<FString>())
74   Возвращает FText::FromString(*Value)
76 Возвращает FText::GetEmpty()
```

<a id="sym-859549"></a>

## FCineAssemblyMetadataCustomization::MakeStringDefaultValueWidget::__anonb83d299a0302

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyToolsEditor/Private/CineAssemblyMetadataCustomization.cpp, строка 79 · function

```
FCineAssemblyMetadataCustomization::MakeStringDefaultValueWidget::__anonb83d299a0302(const FText& InText, ETextCommit::Type InCommitType)
```

Лямбда AST · строки 79–81

```
78 Захват лямбды — [&MetadataDesc]
80 Вызывает MetadataDesc.DefaultValue.Set<FString>(InText.ToString())
```

<a id="sym-859550"></a>

## FCineAssemblyMetadataCustomization::MakeStringDefaultValueWidget::__anonb83d299a0402

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyToolsEditor/Private/CineAssemblyMetadataCustomization.cpp, строка 93 · function

```
FText FCineAssemblyMetadataCustomization::MakeStringDefaultValueWidget::__anonb83d299a0402()
```

Лямбда AST · строки 93–99

```
92 Захват лямбды — [&MetadataDesc]
94 Если (const FString* Value = MetadataDesc.DefaultValue.TryGet<FString>())
96   Возвращает FText::FromString(*Value)
98 Возвращает FText::GetEmpty()
```

<a id="sym-859551"></a>

## FCineAssemblyMetadataCustomization::MakeStringDefaultValueWidget::__anonb83d299a0502

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyToolsEditor/Private/CineAssemblyMetadataCustomization.cpp, строка 101 · function

```
FCineAssemblyMetadataCustomization::MakeStringDefaultValueWidget::__anonb83d299a0502(const FText& InText, ETextCommit::Type InCommitType)
```

Лямбда AST · строки 101–103

```
100 Захват лямбды — [&MetadataDesc]
102 Вызывает MetadataDesc.DefaultValue.Set<FString>(InText.ToString())
```

<a id="sym-859552"></a>

## FCineAssemblyMetadataCustomization::CustomizeChildren

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyToolsEditor/Private/CineAssemblyMetadataCustomization.cpp, строка 114 · function

```
void FCineAssemblyMetadataCustomization::CustomizeChildren(TSharedRef<IPropertyHandle> PropertyHandle,IDetailChildrenBuilder & ChildBuilder,IPropertyTypeCustomizationUtils & CustomizationUtils)
```

AST · строки 114–352

```
117 Объявляет — TArray<TWeakObjectPtr<UObject>> CustomizedObjects = CustomizationUtils.GetPropertyUtilities()->GetSelectedObjects();
118 Если (CustomizedObjects.Num() != 1)
120   Завершает вызов без значения
123 Записывает в Schema значение Cast<UCineAssemblySchema>(CustomizedObjects[0].Get())
125 Записывает в LeadingZeroTypeInterface значение MakeShared<FLeadingZeroNumericTypeInterface>()
127 Если (!PropertyHandle->IsExpanded())
129   Вызывает PropertyHandle->SetExpanded(true)
132 Записывает в ArrayIndex значение PropertyHandle->GetArrayIndex()
133 Если (Schema->AssemblyMetadata.IsValidIndex(ArrayIndex))
135   Объявляет — FAssemblyMetadataDesc& MetadataDesc = Schema->AssemblyMetadata[ArrayIndex];
138   Объявляет — uint32 NumChildren;
139   Вызывает PropertyHandle->GetNumChildren(NumChildren)
141   Цикл — for (uint32 Index = 0; Index < NumChildren; ++Index)
143     Объявляет — TSharedRef<IPropertyHandle> ChildPropertyHandle = PropertyHandle->GetChildHandle(Index).ToSharedRef();
145     Если (ChildPropertyHandle->GetProperty()->GetFName() == GET_MEMBER_NAME_CHECKED(FAssemblyMetadataDesc, Key))
147       Вызывает CustomizeKeyProperty(ChildPropertyHandle, ChildBuilder, MetadataDesc)
149     Иначе
151       Вызывает ChildBuilder.AddProperty(ChildPropertyHandle).ShowPropertyButtons(false)
155   Объявляет — TSharedPtr<IPropertyHandle> MetadataAssetClassHandle = PropertyHandle->GetChildHandle(GET_MEMBER_NAME_CHECKED(FAssemblyMetadataDesc, AssetClass));
156   Вызывает MetadataAssetClassHandle->SetOnPropertyValueChanged(FSimpleDelegate::CreateRaw(this, &FCineAssemblyMetadataCustomization::ValidateMetadataLink))
158   Объявляет — TSharedPtr<IPropertyHandle> MetadataSchemaTypeHandle = PropertyHandle->GetChildHandle(GET_MEMBER_NAME_CHECKED(FAssemblyMetadataDesc, SchemaType));
159   Вызывает MetadataSchemaTypeHandle->SetOnPropertyValueChanged(FSimpleDelegate::CreateRaw(this, &FCineAssemblyMetadataCustomization::ValidateMetadataLink))
162   Объявляет — TSharedPtr<IPropertyHandle> MetadataTypeHandle = PropertyHandle->GetChildHandle(GET_MEMBER_NAME_CHECKED(FAssemblyMetadataDesc, Type));
164   Вызывает MetadataTypeHandle->SetOnPropertyValueChanged(FSimpleDelegate::CreateLambda([this, &MetadataDesc]() { ValidateMetadataLink(); if ((MetadataDesc.Type == ECineAssemblyMetadataType::String) || (MetadataDesc.Type == ECineAssemblyMetadataType::AssetPath) || (MetadataDesc.Type == ECineAssemblyMetadataType::CineAssembly)) { MetadataDesc.DefaultValue.Set<FString>(TEXT("")); } else if (MetadataDesc.Type == ECineAssemblyMetadataType::Bool) { MetadataDesc.DefaultValue.Set<bool>(false); } else if (MetadataDesc.Type == ECineAssemblyMetadataType::Integer) { MetadataDesc.DefaultValue.Set<int32>(0); } else if (MetadataDesc.Type == ECineAssemblyMetadataType::Float) { MetadataDesc.DefaultValue.Set<float>(0); } else { checkNoEntry(); } }))
193   Объявляет — TSharedPtr<SWidgetSwitcher> DefaultValueWidget = SNew(SWidgetSwitcher) .WidgetIndex_Lambda([MetadataTypeHandle]() { uint8 Value = 0; MetadataTypeHandle->GetValue(Value); return Value; });
202   Объявляет — const TAttribute<FString> MetadataKeyAttribute = TAttribute<FString>::CreateLambda([WeakSchema = TWeakObjectPtr<UCineAssemblySchema>(Schema), Index = ArrayIndex]() -> FString { UCineAssemblySchema* SchemaPtr = WeakSchema.Get(); return (SchemaPtr && SchemaPtr->AssemblyMetadata.IsValidIndex(Index)) ? SchemaPtr->AssemblyMetadata[Index].Key : FString(); });
208   Операция — DefaultValueWidget->AddSlot((uint8)ECineAssemblyMetadataType::String) [ SNew(SAssemblyMetadataLink, Schema->TemplateSequence, MetadataKeyAttribute) [ MakeStringDefaultValueWidget(MetadataDesc, PropertyHandle) ] ]
216   Операция — DefaultValueWidget->AddSlot((uint8)ECineAssemblyMetadataType::Bool) [ SNew(SCheckBox) .IsChecked_Lambda([&MetadataDesc]() -> ECheckBoxState { if (const bool* Value = MetadataDesc.DefaultValue.TryGet<bool>()) { return *Value ? ECheckBoxState::Checked : ECheckBoxState::Unchecked; } return ECheckBoxState::Unchecked; }) .OnCheckStateChanged_Lambda([&MetadataDesc](ECheckBoxState CheckBoxState) { const bool Value = (CheckBoxState == ECheckBoxState::Checked); MetadataDesc.DefaultValue.Set<bool>(Value); }) ]
234   Операция — DefaultValueWidget->AddSlot((uint8)ECineAssemblyMetadataType::Integer) [ SNew(SNumericEntryBox<int32>) .Font(FAppStyle::GetFontStyle(TEXT("PropertyWindow.NormalFont"))) .TypeInterface(LeadingZeroTypeInterface) .Value_Lambda([&MetadataDesc]() -> int32 { if (const int32* Value = MetadataDesc.DefaultValue.TryGet<int32>()) { return *Value; } return 0; }) .OnValueChanged_Lambda([&MetadataDesc](int32 InValue) { MetadataDesc.DefaultValue.Set<int32>(InValue); }) ]
253   Операция — DefaultValueWidget->AddSlot((uint8)ECineAssemblyMetadataType::Float) [ SNew(SNumericEntryBox<float>) .Font(FAppStyle::GetFontStyle(TEXT("PropertyWindow.NormalFont"))) .Value_Lambda([&MetadataDesc]() -> float { if (const float* Value = MetadataDesc.DefaultValue.TryGet<float>()) { return *Value; } return 0; }) .OnValueChanged_Lambda([&MetadataDesc](float InValue) { MetadataDesc.DefaultValue.Set<float>(InValue); }) ]
271   Операция — DefaultValueWidget->AddSlot((uint8)ECineAssemblyMetadataType::AssetPath) [ SNew(SAssemblyMetadataLink, Schema->TemplateSequence, MetadataKeyAttribute) [ SNew(SObjectPropertyEntryBox) .ThumbnailPool(CustomizationUtils.GetThumbnailPool()) .AllowCreate(true) .OnShouldFilterAsset_Lambda([&MetadataDesc](const FAssetData& InAssetData) -> bool { if (MetadataDesc.AssetClass.IsNull()) { return false; } return (InAssetData.AssetClassPath != MetadataDesc.AssetClass.GetAssetPath()); }) .ObjectPath_Lambda([&MetadataDesc]() -> FString { if (const FString* Value = MetadataDesc.DefaultValue.TryGet<FString>()) { return *Value; } return FString(); }) .OnObjectChanged_Lambda([&MetadataDesc](const FAssetData& InAssetData) { MetadataDesc.DefaultValue.Set<FString>(InAssetData.GetObjectPathString()); }) ] ]
301   Операция — DefaultValueWidget->AddSlot((uint8)ECineAssemblyMetadataType::CineAssembly) [ SNew(SAssemblyMetadataLink, Schema->TemplateSequence, MetadataKeyAttribute) [ SNew(SObjectPropertyEntryBox) .AllowedClass(UCineAssembly::StaticClass()) .ThumbnailPool(CustomizationUtils.GetThumbnailPool()) .AllowCreate(true) .OnShouldFilterAsset_Lambda([&MetadataDesc](const FAssetData& InAssetData) -> bool { if (!MetadataDesc.SchemaType.IsValid()) { return false; } // Filter out all Cine Assembly assets that do not match the selected Schema Type for this metadata struct const FAssetDataTagMapSharedView::FFindTagResult AssemblyType = InAssetData.TagsAndValues.FindTag(UCineAssembly::AssetRegistryTag_AssemblyType); if (AssemblyType.IsSet()) { return !AssemblyType.GetValue().Equals(MetadataDesc.SchemaType.GetAssetName()); } return true; }) .ObjectPath_Lambda([&MetadataDesc]() -> FString { if (const FString* Value = MetadataDesc.DefaultValue.TryGet<FString>()) { return *Value; } return FString(); }) .OnObjectChanged_Lambda([&MetadataDesc](const FAssetData& InAssetData) { MetadataDesc.DefaultValue.Set<FString>(InAssetData.GetObjectPathString()); }) ] ]
339   Операция — ChildBuilder.AddCustomRow(FText::GetEmpty()) .NameContent() [ SNew(STextBlock) .Text(NSLOCTEXT("CineAssemblyMetadataCustomization", "DefaultValueText", "Default Value")) .Font(FAppStyle::GetFontStyle(TEXT("PropertyWindow.NormalFont"))) ] .ValueContent() .HAlign(HAlign_Fill) [ DefaultValueWidget.ToSharedRef() ]
```

<a id="sym-859553"></a>

## FCineAssemblyMetadataCustomization::CustomizeChildren::__anonb83d299a0602

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyToolsEditor/Private/CineAssemblyMetadataCustomization.cpp, строка 165 · function

```
FCineAssemblyMetadataCustomization::CustomizeChildren::__anonb83d299a0602()
```

Лямбда AST · строки 165–190

```
164 Захват лямбды — [this, &MetadataDesc]
166 Вызывает ValidateMetadataLink()
168 Если ((MetadataDesc.Type == ECineAssemblyMetadataType::String) || (MetadataDesc.Type == ECineAssemblyMetadataType::AssetPath) || (MetadataDesc.Type == ECineAssemblyMetadataType::CineAssembly))
172   Вызывает MetadataDesc.DefaultValue.Set<FString>(TEXT(""))
174 Иначе
174   Если (MetadataDesc.Type == ECineAssemblyMetadataType::Bool)
176     Вызывает MetadataDesc.DefaultValue.Set<bool>(false)
178   Иначе
178     Если (MetadataDesc.Type == ECineAssemblyMetadataType::Integer)
180       Вызывает MetadataDesc.DefaultValue.Set<int32>(0)
182     Иначе
182       Если (MetadataDesc.Type == ECineAssemblyMetadataType::Float)
184         Вызывает MetadataDesc.DefaultValue.Set<float>(0)
186       Иначе
188         Вызывает checkNoEntry()
```

<a id="sym-859554"></a>

## FCineAssemblyMetadataCustomization::CustomizeChildren::__anonb83d299a0702

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyToolsEditor/Private/CineAssemblyMetadataCustomization.cpp, строка 195 · function

```
FCineAssemblyMetadataCustomization::CustomizeChildren::__anonb83d299a0702()
```

Лямбда AST · строки 195–199

```
194 Захват лямбды — [MetadataTypeHandle]
196 Объявляет — uint8 Value = 0;
197 Вызывает MetadataTypeHandle->GetValue(Value)
198 Возвращает Value
```

<a id="sym-859555"></a>

## FCineAssemblyMetadataCustomization::CustomizeChildren::__anonb83d299a0802

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyToolsEditor/Private/CineAssemblyMetadataCustomization.cpp, строка 203 · function

```
FString FCineAssemblyMetadataCustomization::CustomizeChildren::__anonb83d299a0802()
```

Лямбда AST · строки 203–206

```
202 Захват лямбды — [WeakSchema = TWeakObjectPtr<UCineAssemblySchema>(Schema), Index = ArrayIndex]
204 Объявляет — UCineAssemblySchema* SchemaPtr = WeakSchema.Get();
205 Возвращает (SchemaPtr && SchemaPtr->AssemblyMetadata.IsValidIndex(Index)) ? SchemaPtr->AssemblyMetadata[Index].Key : FString()
```

<a id="sym-859556"></a>

## FCineAssemblyMetadataCustomization::CustomizeChildren::__anonb83d299a0902

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyToolsEditor/Private/CineAssemblyMetadataCustomization.cpp, строка 220 · function

```
ECheckBoxState FCineAssemblyMetadataCustomization::CustomizeChildren::__anonb83d299a0902()
```

Лямбда AST · строки 220–226

```
219 Захват лямбды — [&MetadataDesc]
221 Если (const bool* Value = MetadataDesc.DefaultValue.TryGet<bool>())
223   Возвращает *Value ? ECheckBoxState::Checked : ECheckBoxState::Unchecked
225 Возвращает ECheckBoxState::Unchecked
```

<a id="sym-859557"></a>

## FCineAssemblyMetadataCustomization::CustomizeChildren::__anonb83d299a0a02

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyToolsEditor/Private/CineAssemblyMetadataCustomization.cpp, строка 228 · function

```
FCineAssemblyMetadataCustomization::CustomizeChildren::__anonb83d299a0a02(ECheckBoxState CheckBoxState)
```

Лямбда AST · строки 228–231

```
227 Захват лямбды — [&MetadataDesc]
229 Объявляет — const bool Value = (CheckBoxState == ECheckBoxState::Checked);
230 Вызывает MetadataDesc.DefaultValue.Set<bool>(Value)
```

<a id="sym-859558"></a>

## FCineAssemblyMetadataCustomization::CustomizeChildren::__anonb83d299a0b02

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyToolsEditor/Private/CineAssemblyMetadataCustomization.cpp, строка 240 · function

```
int32 FCineAssemblyMetadataCustomization::CustomizeChildren::__anonb83d299a0b02()
```

Лямбда AST · строки 240–246

```
239 Захват лямбды — [&MetadataDesc]
241 Если (const int32* Value = MetadataDesc.DefaultValue.TryGet<int32>())
243   Возвращает *Value
245 Возвращает 0
```

<a id="sym-859559"></a>

## FCineAssemblyMetadataCustomization::CustomizeChildren::__anonb83d299a0c02

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyToolsEditor/Private/CineAssemblyMetadataCustomization.cpp, строка 248 · function

```
FCineAssemblyMetadataCustomization::CustomizeChildren::__anonb83d299a0c02(int32 InValue)
```

Лямбда AST · строки 248–250

```
247 Захват лямбды — [&MetadataDesc]
249 Вызывает MetadataDesc.DefaultValue.Set<int32>(InValue)
```

<a id="sym-859560"></a>

## FCineAssemblyMetadataCustomization::CustomizeChildren::__anonb83d299a0d02

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyToolsEditor/Private/CineAssemblyMetadataCustomization.cpp, строка 258 · function

```
float FCineAssemblyMetadataCustomization::CustomizeChildren::__anonb83d299a0d02()
```

Лямбда AST · строки 258–264

```
257 Захват лямбды — [&MetadataDesc]
259 Если (const float* Value = MetadataDesc.DefaultValue.TryGet<float>())
261   Возвращает *Value
263 Возвращает 0
```

<a id="sym-859561"></a>

## FCineAssemblyMetadataCustomization::CustomizeChildren::__anonb83d299a0e02

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyToolsEditor/Private/CineAssemblyMetadataCustomization.cpp, строка 266 · function

```
FCineAssemblyMetadataCustomization::CustomizeChildren::__anonb83d299a0e02(float InValue)
```

Лямбда AST · строки 266–268

```
265 Захват лямбды — [&MetadataDesc]
267 Вызывает MetadataDesc.DefaultValue.Set<float>(InValue)
```

<a id="sym-859562"></a>

## FCineAssemblyMetadataCustomization::CustomizeChildren::__anonb83d299a0f02

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyToolsEditor/Private/CineAssemblyMetadataCustomization.cpp, строка 279 · function

```
bool FCineAssemblyMetadataCustomization::CustomizeChildren::__anonb83d299a0f02(const FAssetData& InAssetData)
```

Лямбда AST · строки 279–285

```
278 Захват лямбды — [&MetadataDesc]
280 Если (MetadataDesc.AssetClass.IsNull())
282   Возвращает false
284 Возвращает (InAssetData.AssetClassPath != MetadataDesc.AssetClass.GetAssetPath())
```

<a id="sym-859563"></a>

## FCineAssemblyMetadataCustomization::CustomizeChildren::__anonb83d299a1002

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyToolsEditor/Private/CineAssemblyMetadataCustomization.cpp, строка 287 · function

```
FString FCineAssemblyMetadataCustomization::CustomizeChildren::__anonb83d299a1002()
```

Лямбда AST · строки 287–293

```
286 Захват лямбды — [&MetadataDesc]
288 Если (const FString* Value = MetadataDesc.DefaultValue.TryGet<FString>())
290   Возвращает *Value
292 Возвращает FString()
```

<a id="sym-859564"></a>

## FCineAssemblyMetadataCustomization::CustomizeChildren::__anonb83d299a1102

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyToolsEditor/Private/CineAssemblyMetadataCustomization.cpp, строка 295 · function

```
FCineAssemblyMetadataCustomization::CustomizeChildren::__anonb83d299a1102(const FAssetData& InAssetData)
```

Лямбда AST · строки 295–297

```
294 Захват лямбды — [&MetadataDesc]
296 Вызывает MetadataDesc.DefaultValue.Set<FString>(InAssetData.GetObjectPathString())
```

<a id="sym-859565"></a>

## FCineAssemblyMetadataCustomization::CustomizeChildren::__anonb83d299a1202

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyToolsEditor/Private/CineAssemblyMetadataCustomization.cpp, строка 310 · function

```
bool FCineAssemblyMetadataCustomization::CustomizeChildren::__anonb83d299a1202(const FAssetData& InAssetData)
```

Лямбда AST · строки 310–323

```
309 Захват лямбды — [&MetadataDesc]
311 Если (!MetadataDesc.SchemaType.IsValid())
313   Возвращает false
317 Объявляет — const FAssetDataTagMapSharedView::FFindTagResult AssemblyType = InAssetData.TagsAndValues.FindTag(UCineAssembly::AssetRegistryTag_AssemblyType);
318 Если (AssemblyType.IsSet())
320   Возвращает !AssemblyType.GetValue().Equals(MetadataDesc.SchemaType.GetAssetName())
322 Возвращает true
```

<a id="sym-859566"></a>

## FCineAssemblyMetadataCustomization::CustomizeChildren::__anonb83d299a1302

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyToolsEditor/Private/CineAssemblyMetadataCustomization.cpp, строка 325 · function

```
FString FCineAssemblyMetadataCustomization::CustomizeChildren::__anonb83d299a1302()
```

Лямбда AST · строки 325–331

```
324 Захват лямбды — [&MetadataDesc]
326 Если (const FString* Value = MetadataDesc.DefaultValue.TryGet<FString>())
328   Возвращает *Value
330 Возвращает FString()
```

<a id="sym-859567"></a>

## FCineAssemblyMetadataCustomization::CustomizeChildren::__anonb83d299a1402

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyToolsEditor/Private/CineAssemblyMetadataCustomization.cpp, строка 333 · function

```
FCineAssemblyMetadataCustomization::CustomizeChildren::__anonb83d299a1402(const FAssetData& InAssetData)
```

Лямбда AST · строки 333–335

```
332 Захват лямбды — [&MetadataDesc]
334 Вызывает MetadataDesc.DefaultValue.Set<FString>(InAssetData.GetObjectPathString())
```

<a id="sym-859568"></a>

## FCineAssemblyMetadataCustomization::ValidateMetadataLink

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyToolsEditor/Private/CineAssemblyMetadataCustomization.cpp, строка 354 · function

```
void FCineAssemblyMetadataCustomization::ValidateMetadataLink()
```

AST · строки 354–376

```
356 Если (!Schema || !Schema->TemplateSequence || !Schema->AssemblyMetadata.IsValidIndex(ArrayIndex))
358   Завершает вызов без значения
361 Объявляет — const FAssemblyMetadataDesc& MetadataDesc = Schema->AssemblyMetadata[ArrayIndex];
364 Объявляет — const FGuid* LinkedAssetID = Schema->TemplateSequence->MetadataLinks.Find(MetadataDesc.Key);
365 Если (!LinkedAssetID)
367   Завершает вызов без значения
371 Если (!IsLinkedAssetCompatible(*LinkedAssetID, MetadataDesc))
373   Вызывает Schema->TemplateSequence->Modify()
374   Вызывает Schema->TemplateSequence->MetadataLinks.Remove(MetadataDesc.Key)
```

<a id="sym-859569"></a>

## FCineAssemblyMetadataCustomization::IsLinkedAssetCompatible

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyToolsEditor/Private/CineAssemblyMetadataCustomization.cpp, строка 378 · function

```
bool FCineAssemblyMetadataCustomization::IsLinkedAssetCompatible(const FGuid & InLinkedAssetID,const FAssemblyMetadataDesc & InMetadataDesc) const
```

AST · строки 378–461

```
380 Если (!Schema || !Schema->TemplateSequence)
382   Возвращает false
385 Выбор ветви — switch (InMetadataDesc.Type)
387   Ветка ECineAssemblyMetadataType::String
388     Возвращает true
390   Ветка ECineAssemblyMetadataType::AssetPath
393     Объявляет — const UClass* AllowedClass = InMetadataDesc.AssetClass.ResolveClass();
394     Если (!AllowedClass)
396       Возвращает true
400     Если (const FAssemblyAssociatedAssetDesc* AssetDesc = Algo::FindBy(Schema->TemplateSequence->AssociatedAssets, InLinkedAssetID, &FAssemblyAssociatedAssetDesc::AssetID))
402       Объявляет — UClass* AssetClass = AssetDesc->AssetClass.Get();
403       Возвращает AssetClass && AssetClass->IsChildOf(AllowedClass)
407     Возвращает UCineAssembly::StaticClass()->IsChildOf(AllowedClass)
410   Ветка ECineAssemblyMetadataType::CineAssembly
413     Если (Algo::FindBy(Schema->TemplateSequence->AssociatedAssets, InLinkedAssetID, &FAssemblyAssociatedAssetDesc::AssetID))
415       Возвращает false
419     Если (InMetadataDesc.SchemaType.IsNull())
421       Возвращает true
425     Объявляет — UMovieSceneSubAssemblySection* LinkedSubAssemblySection = nullptr;
426     Если (UMovieScene* MovieScene = Schema->TemplateSequence->GetMovieScene())
428       Перебор — for (UMovieSceneSection* Section : MovieScene->GetAllSections())
430         Если (UMovieSceneSubAssemblySection* SubAssemblySection = Cast<UMovieSceneSubAssemblySection>(Section))
432           Если (SubAssemblySection->GetSectionID() == InLinkedAssetID)
434             Записывает в LinkedSubAssemblySection значение SubAssemblySection
435             Выходит из ближайшего цикла или switch — break;
442     Если (LinkedSubAssemblySection)
444       Объявляет — const UCineAssemblySchema* TemplateSchema = LinkedSubAssemblySection->GetTemplateSchema();
445       Возвращает TemplateSchema && InMetadataDesc.SchemaType == FSoftObjectPath(TemplateSchema)
448     Возвращает false
451   Ветка ECineAssemblyMetadataType::Bool
452   Ветка ECineAssemblyMetadataType::Integer
453   Ветка ECineAssemblyMetadataType::Float
454     Возвращает false
456   Ветка default
457     Вызывает checkNoEntry()
460 Возвращает false
```

<a id="sym-859570"></a>

## FCineAssemblyMetadataCustomization::CustomizeKeyProperty

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyToolsEditor/Private/CineAssemblyMetadataCustomization.cpp, строка 463 · function

```
void FCineAssemblyMetadataCustomization::CustomizeKeyProperty(TSharedRef<IPropertyHandle> PropertyHandle,IDetailChildrenBuilder & ChildBuilder,FAssemblyMetadataDesc & MetadataDesc)
```

AST · строки 463–496

```
465 Объявляет — FString ExistingKeyName;
466 Вызывает PropertyHandle->GetValue(ExistingKeyName)
469 Если (ExistingKeyName.IsEmpty())
471   Вызывает PropertyHandle->SetValue(MakeUniqueKeyName())
474 Объявляет — IDetailPropertyRow& KeyRow = ChildBuilder.AddProperty(PropertyHandle);
475 Операция — KeyRow.CustomWidget() .NameContent() [ PropertyHandle->CreatePropertyNameWidget() ] .ValueContent() [ SNew(SEditableTextBox) .Font(FAppStyle::GetFontStyle(TEXT("PropertyWindow.NormalFont"))) .Text_Lambda([this, PropertyHandle]() -> FText { FString KeyName; PropertyHandle->GetValue(KeyName); return FText::FromString(KeyName); }) .OnTextCommitted_Lambda([this, PropertyHandle](const FText& InText, ETextCommit::Type InCommitType) { RenameMetadataKey(PropertyHandle, InText.ToString()); }) .OnVerifyTextChanged_Raw(this, &FCineAssemblyMetadataCustomization::ValidateKeyName) ]
```

<a id="sym-859571"></a>

## FCineAssemblyMetadataCustomization::CustomizeKeyProperty::__anonb83d299a1502

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyToolsEditor/Private/CineAssemblyMetadataCustomization.cpp, строка 485 · function

```
FText FCineAssemblyMetadataCustomization::CustomizeKeyProperty::__anonb83d299a1502()
```

Лямбда AST · строки 485–489

```
484 Захват лямбды — [this, PropertyHandle]
486 Объявляет — FString KeyName;
487 Вызывает PropertyHandle->GetValue(KeyName)
488 Возвращает FText::FromString(KeyName)
```

<a id="sym-859572"></a>

## FCineAssemblyMetadataCustomization::CustomizeKeyProperty::__anonb83d299a1602

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyToolsEditor/Private/CineAssemblyMetadataCustomization.cpp, строка 491 · function

```
FCineAssemblyMetadataCustomization::CustomizeKeyProperty::__anonb83d299a1602(const FText& InText, ETextCommit::Type InCommitType)
```

Лямбда AST · строки 491–493

```
490 Захват лямбды — [this, PropertyHandle]
492 Вызывает RenameMetadataKey(PropertyHandle, InText.ToString())
```

<a id="sym-859573"></a>

## FCineAssemblyMetadataCustomization::RenameMetadataKey

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyToolsEditor/Private/CineAssemblyMetadataCustomization.cpp, строка 498 · function

```
void FCineAssemblyMetadataCustomization::RenameMetadataKey(TSharedRef<IPropertyHandle> KeyPropertyHandle,const FString & NewKeyName)
```

AST · строки 498–529

```
500 Объявляет — FString OldKeyName;
501 Вызывает KeyPropertyHandle->GetValue(OldKeyName)
503 Если (OldKeyName == NewKeyName)
505   Завершает вызов без значения
508 Объявляет — FScopedTransaction Transaction(LOCTEXT("RenameMetadataKey", "Rename Metadata Key"));
511 Объявляет — FGuid LinkedAssetID;
512 Если (Schema && Schema->TemplateSequence)
514   Если (const FGuid* Found = Schema->TemplateSequence->MetadataLinks.Find(OldKeyName))
516     Записывает в LinkedAssetID значение *Found
520 Вызывает KeyPropertyHandle->SetValue(NewKeyName)
523 Если (LinkedAssetID.IsValid() && Schema && Schema->TemplateSequence)
525   Вызывает Schema->TemplateSequence->Modify()
526   Вызывает Schema->TemplateSequence->MetadataLinks.Remove(OldKeyName)
527   Вызывает Schema->TemplateSequence->MetadataLinks.Add(NewKeyName, LinkedAssetID)
```

<a id="sym-859574"></a>

## FCineAssemblyMetadataCustomization::ValidateKeyName

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyToolsEditor/Private/CineAssemblyMetadataCustomization.cpp, строка 531 · function

```
bool FCineAssemblyMetadataCustomization::ValidateKeyName(const FText & InText,FText & OutErrorMessage) const
```

AST · строки 531–560

```
534 Если (InText.IsEmpty())
536   Записывает в OutErrorMessage значение LOCTEXT("EmptyKeyNameError", "Please provide a key name")
537   Возвращает false
541 Объявляет — const int32 MetadataIndex = Algo::IndexOfBy(Schema->AssemblyMetadata, InText.ToString(), &FAssemblyMetadataDesc::Key);
542 Если ((MetadataIndex != INDEX_NONE) && (MetadataIndex != ArrayIndex))
544   Записывает в OutErrorMessage значение LOCTEXT("DuplicateKeyNameError", "A metadata key with this name already exists in this schema")
545   Возвращает false
549 Объявляет — UNamingTokensEngineSubsystem* NamingTokensSubsystem = GEngine->GetEngineSubsystem<UNamingTokensEngineSubsystem>();
550 Объявляет — UCineAssemblyNamingTokens* CineAssemblyNamingTokens = Cast<UCineAssemblyNamingTokens>(NamingTokensSubsystem->GetNamingTokens(UCineAssemblyNamingTokens::TokenNamespace));
552 Объявляет — TArray<FNamingTokenData> Tokens = CineAssemblyNamingTokens->GetDefaultTokens();
553 Если (Algo::ContainsBy(Tokens, InText.ToString(), &FNamingTokenData::TokenKey))
555   Записывает в OutErrorMessage значение LOCTEXT("ExistingTokenKeyError", "A CAT token key with this name already exists")
556   Возвращает false
559 Возвращает true
```

<a id="sym-859575"></a>

## FCineAssemblyMetadataCustomization::MakeUniqueKeyName

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyToolsEditor/Private/CineAssemblyMetadataCustomization.cpp, строка 562 · function

```
FString FCineAssemblyMetadataCustomization::MakeUniqueKeyName()
```

AST · строки 562–575

```
564 Объявляет — const FString BaseName = TEXT("NewKey");
565 Объявляет — FString WorkingName = BaseName;
567 Объявляет — int32 IntSuffix = 1;
568 Цикл с условием — while (Algo::ContainsBy(Schema->AssemblyMetadata, WorkingName, &FAssemblyMetadataDesc::Key))
570   Записывает в WorkingName значение FString::Printf(TEXT("%s%d"), *BaseName, IntSuffix)
571   Операция — IntSuffix++
574 Возвращает WorkingName
```

<a id="sym-859576"></a>

## FCineAssemblyMetadataCustomization::MakeInstance

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyToolsEditor/Private/CineAssemblyMetadataCustomization.h, строка 15 · prototype

```
TSharedRef<IPropertyTypeCustomization> FCineAssemblyMetadataCustomization::MakeInstance()
```

[Разбор связанной реализации](symbols-0860.md#sym-859544)

<a id="sym-859577"></a>

## FCineAssemblyMetadataCustomization::CustomizeHeader

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyToolsEditor/Private/CineAssemblyMetadataCustomization.h, строка 18 · prototype

```
void FCineAssemblyMetadataCustomization::CustomizeHeader(TSharedRef<IPropertyHandle> PropertyHandle,FDetailWidgetRow & HeaderRow,IPropertyTypeCustomizationUtils & CustomizationUtils)
```

[Разбор связанной реализации](symbols-0860.md#sym-859545)

Комментарий исходника

```
Begin IDetailCustomization interface
```

<a id="sym-859578"></a>

## FCineAssemblyMetadataCustomization::CustomizeChildren

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyToolsEditor/Private/CineAssemblyMetadataCustomization.h, строка 19 · prototype

```
void FCineAssemblyMetadataCustomization::CustomizeChildren(TSharedRef<IPropertyHandle> PropertyHandle,IDetailChildrenBuilder & ChildBuilder,IPropertyTypeCustomizationUtils & CustomizationUtils)
```

[Разбор связанной реализации](symbols-0860.md#sym-859552)

<a id="sym-859579"></a>

## FCineAssemblyMetadataCustomization::MakeStringDefaultValueWidget

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyToolsEditor/Private/CineAssemblyMetadataCustomization.h, строка 27 · prototype

```
TSharedRef<SWidget> FCineAssemblyMetadataCustomization::MakeStringDefaultValueWidget(FAssemblyMetadataDesc & MetadataDesc,TSharedRef<IPropertyHandle> PropertyHandle)
```

[Разбор связанной реализации](symbols-0860.md#sym-859546)

Комментарий исходника

```
Given a FAssemblyMetadataDesc, makes a SNamingTokensEditableTextBox for a string default value that has bEvaluateTokens set to true,
and a SMultiLineEditableTextBox for a string default value that has bEvaluateTokens set to false.
```

<a id="sym-859580"></a>

## FCineAssemblyMetadataCustomization::CustomizeKeyProperty

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyToolsEditor/Private/CineAssemblyMetadataCustomization.h, строка 30 · prototype

```
void FCineAssemblyMetadataCustomization::CustomizeKeyProperty(TSharedRef<IPropertyHandle> PropertyHandle,IDetailChildrenBuilder & ChildBuilder,FAssemblyMetadataDesc & MetadataDesc)
```

[Разбор связанной реализации](symbols-0860.md#sym-859570)

Комментарий исходника

```
Customizes the metadata desc Key property
```

<a id="sym-859581"></a>

## FCineAssemblyMetadataCustomization::RenameMetadataKey

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyToolsEditor/Private/CineAssemblyMetadataCustomization.h, строка 33 · prototype

```
void FCineAssemblyMetadataCustomization::RenameMetadataKey(TSharedRef<IPropertyHandle> KeyPropertyHandle,const FString & NewKeyName)
```

[Разбор связанной реализации](symbols-0860.md#sym-859573)

Комментарий исходника

```
Renames the metadata key via its PropertyHandle and migrates the TemplateSequence's MetadataLinks entry (if any) from the old key to the new one
```

<a id="sym-859582"></a>

## FCineAssemblyMetadataCustomization::ValidateKeyName

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyToolsEditor/Private/CineAssemblyMetadataCustomization.h, строка 36 · prototype

```
bool FCineAssemblyMetadataCustomization::ValidateKeyName(const FText & InText,FText & OutErrorMessage) const
```

[Разбор связанной реализации](symbols-0860.md#sym-859574)

Комментарий исходника

```
Checks whether the proposed key name is valid (not empty, not a duplicate)
```

<a id="sym-859583"></a>

## FCineAssemblyMetadataCustomization::MakeUniqueKeyName

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyToolsEditor/Private/CineAssemblyMetadataCustomization.h, строка 39 · prototype

```
FString FCineAssemblyMetadataCustomization::MakeUniqueKeyName()
```

[Разбор связанной реализации](symbols-0860.md#sym-859575)

Комментарий исходника

```
Returns a unique key name within the context of the schema
```

<a id="sym-859584"></a>

## FCineAssemblyMetadataCustomization::ValidateMetadataLink

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyToolsEditor/Private/CineAssemblyMetadataCustomization.h, строка 42 · prototype

```
void FCineAssemblyMetadataCustomization::ValidateMetadataLink()
```

[Разбор связанной реализации](symbols-0860.md#sym-859568)

Комментарий исходника

```
Validates the active metadata link against the current metadata field properties and removes the link if no longer valid
```

<a id="sym-859585"></a>

## FCineAssemblyMetadataCustomization::IsLinkedAssetCompatible

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyToolsEditor/Private/CineAssemblyMetadataCustomization.h, строка 45 · prototype

```
bool FCineAssemblyMetadataCustomization::IsLinkedAssetCompatible(const FGuid & InLinkedAssetID,const FAssemblyMetadataDesc & InMetadataDesc) const
```

[Разбор связанной реализации](symbols-0860.md#sym-859569)

Комментарий исходника

```
Whether the currently linked asset is compatible with the input metadata field properties
```

<a id="sym-859586"></a>

## FCineAssemblySchemaCustomization::MakeInstance

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyToolsEditor/Private/CineAssemblySchemaCustomization.cpp, строка 21 · function

```
TSharedRef<IDetailCustomization> FCineAssemblySchemaCustomization::MakeInstance()
```

AST · строки 21–24

```
23 Возвращает MakeShared<FCineAssemblySchemaCustomization>()
```

<a id="sym-859587"></a>

## FCineAssemblySchemaCustomization::CustomizeDetails

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyToolsEditor/Private/CineAssemblySchemaCustomization.cpp, строка 26 · function

```
void FCineAssemblySchemaCustomization::CustomizeDetails(IDetailLayoutBuilder & DetailBuilder)
```

AST · строки 26–150

```
28 Объявляет — TArray<TWeakObjectPtr<UObject>> CustomizedObjects;
29 Вызывает DetailBuilder.GetObjectsBeingCustomized(CustomizedObjects)
32 Если (CustomizedObjects.Num() != 1)
34   Завершает вызов без значения
37 Записывает в CustomizedSchema значение Cast<UCineAssemblySchema>(CustomizedObjects[0])
39 Объявляет — IDetailCategoryBuilder& DefaultCategory = DetailBuilder.EditCategory("Default");
40 Объявляет — TSharedRef<IPropertyHandle> SchemaNamePropertyHandle = DetailBuilder.GetProperty(GET_MEMBER_NAME_CHECKED(UCineAssemblySchema, SchemaName));
41 Объявляет — TSharedRef<IPropertyHandle> DescriptionPropertyHandle = DetailBuilder.GetProperty(GET_MEMBER_NAME_CHECKED(UCineAssemblySchema, Description));
42 Объявляет — TSharedRef<IPropertyHandle> DefaultAssemblyNamePropertyHandle = DetailBuilder.GetProperty(GET_MEMBER_NAME_CHECKED(UCineAssemblySchema, DefaultAssemblyName));
45 Объявляет — IDetailPropertyRow& SchemaNamePropertyRow = DefaultCategory.AddProperty(SchemaNamePropertyHandle);
46 Вызывает DefaultCategory.AddProperty(DescriptionPropertyHandle)
47 Объявляет — IDetailPropertyRow& DefaultAssemblyNamePropertyRow = DefaultCategory.AddProperty(DefaultAssemblyNamePropertyHandle);
50 Вызывает SchemaNamePropertyHandle->GetValue(OriginalSchemaName)
53 Если (OriginalSchemaName.IsEmpty())
55   Записывает в OriginalSchemaName значение MakeUniqueSchemaName()
56   Вызывает SchemaNamePropertyHandle->SetValue(OriginalSchemaName)
59 Операция — SchemaNamePropertyRow.CustomWidget() .NameContent() [ SchemaNamePropertyHandle->CreatePropertyNameWidget() ] .ValueContent() [ SNew(SEditableTextBox) .Font(IDetailLayoutBuilder::GetDetailFont()) .Text_Lambda([this]() -> FText { return FText::FromString(CustomizedSchema->SchemaName); }) .OnTextCommitted_Lambda([this](const FText& InText, ETextCommit::Type InCommitType) { if (InCommitType != ETextCommit::Default) { if (!CustomizedSchema->SchemaName.Equals(InText.ToString())) { CustomizedSchema->RenameAsset(InText.ToString()); } } }) .OnVerifyTextChanged_Raw(this, &FCineAssemblySchemaCustomization::ValidateSchemaName) ]
85 Вызывает SchemaNamePropertyRow.OverrideResetToDefault( FResetToDefaultOverride::Create( FIsResetToDefaultVisible::CreateRaw(this, &FCineAssemblySchemaCustomization::IsSchemaNameResetToDefaultVisible), FResetToDefaultHandler::CreateRaw(this, &FCineAssemblySchemaCustomization::OnSchemaNameResetToDefault)))
91 Объявляет — FNamingTokenFilterArgs FilterArgs;
92 Вызывает FilterArgs.AdditionalNamespacesToInclude.Add(UCineAssemblyNamingTokens::TokenNamespace)
94 Операция — DefaultAssemblyNamePropertyRow.CustomWidget() .NameContent() [ DefaultAssemblyNamePropertyHandle->CreatePropertyNameWidget() ] .ValueContent() [ SNew(SNamingTokensEditableTextBox) .Style(FCineAssemblyToolsStyle::Get(), "DetailsEditableTextBox") .ArgumentStyle(FCineAssemblyToolsStyle::Get(), "DetailsEditableTextBoxArguments") .DisplayTokenIcon(false) .ShouldEvaluateTokens(false) .FilterArgs(FilterArgs) .Text_Lambda([this]() -> FText { return FText::FromString(CustomizedSchema->DefaultAssemblyName); }) .OnTextCommitted_Lambda([this](const FText& InText, ETextCommit::Type InCommitType) { CustomizedSchema->DefaultAssemblyName = InText.ToString(); }) .OnValidateTokenizedText_Raw(this, &FCineAssemblySchemaCustomization::ValidateDefaultAssemblyName) ]
119 Объявляет — IDetailCategoryBuilder& AssemblyDefaultsCategory = DetailBuilder.EditCategory("Assembly Defaults");
120 Объявляет — TSharedRef<IPropertyHandle> DefaultLevelHandle = DetailBuilder.GetProperty(GET_MEMBER_NAME_CHECKED(UCineAssemblySchema, DefaultLevel));
121 Объявляет — IDetailPropertyRow& DefaultLevelRow = AssemblyDefaultsCategory.AddProperty(DefaultLevelHandle);
123 Объявляет — const FString& LevelKey = UCineAssemblySchema::DefaultLevelMetadataKey;
125 Операция — DefaultLevelRow.CustomWidget() .NameContent() [ DefaultLevelHandle->CreatePropertyNameWidget() ] .ValueContent() .HAlign(HAlign_Fill) [ SNew(SAssemblyMetadataLink, CustomizedSchema->TemplateSequence, LevelKey) [ SNew(SObjectPropertyEntryBox) .AllowedClass(UWorld::StaticClass()) .ThumbnailPool(DetailBuilder.GetThumbnailPool()) .AllowCreate(false) .ObjectPath_Lambda([this]() { return CustomizedSchema->DefaultLevel.ToString(); }) .OnObjectChanged_Lambda([this](const FAssetData& InAssetData) { CustomizedSchema->Modify(); CustomizedSchema->SetDefaultLevel(TSoftObjectPtr<UWorld>(InAssetData.GetSoftObjectPath())); }) ] ]
```

<a id="sym-859588"></a>

## FCineAssemblySchemaCustomization::CustomizeDetails::__anonc43b99ea0102

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyToolsEditor/Private/CineAssemblySchemaCustomization.cpp, строка 69 · function

```
FText FCineAssemblySchemaCustomization::CustomizeDetails::__anonc43b99ea0102()
```

Лямбда AST · строки 69–71

```
68 Захват лямбды — [this]
70 Возвращает FText::FromString(CustomizedSchema->SchemaName)
```

<a id="sym-859589"></a>

## FCineAssemblySchemaCustomization::CustomizeDetails::__anonc43b99ea0202

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyToolsEditor/Private/CineAssemblySchemaCustomization.cpp, строка 73 · function

```
FCineAssemblySchemaCustomization::CustomizeDetails::__anonc43b99ea0202(const FText& InText, ETextCommit::Type InCommitType)
```

Лямбда AST · строки 73–81

```
72 Захват лямбды — [this]
74 Если (InCommitType != ETextCommit::Default)
76   Если (!CustomizedSchema->SchemaName.Equals(InText.ToString()))
78     Вызывает CustomizedSchema->RenameAsset(InText.ToString())
```

<a id="sym-859590"></a>

## FCineAssemblySchemaCustomization::CustomizeDetails::__anonc43b99ea0302

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyToolsEditor/Private/CineAssemblySchemaCustomization.cpp, строка 108 · function

```
FText FCineAssemblySchemaCustomization::CustomizeDetails::__anonc43b99ea0302()
```

Лямбда AST · строки 108–110

```
107 Захват лямбды — [this]
109 Возвращает FText::FromString(CustomizedSchema->DefaultAssemblyName)
```

<a id="sym-859591"></a>

## FCineAssemblySchemaCustomization::CustomizeDetails::__anonc43b99ea0402

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyToolsEditor/Private/CineAssemblySchemaCustomization.cpp, строка 112 · function

```
FCineAssemblySchemaCustomization::CustomizeDetails::__anonc43b99ea0402(const FText& InText, ETextCommit::Type InCommitType)
```

Лямбда AST · строки 112–114

```
111 Захват лямбды — [this]
113 Записывает в CustomizedSchema->DefaultAssemblyName значение InText.ToString()
```

<a id="sym-859592"></a>

## FCineAssemblySchemaCustomization::CustomizeDetails::__anonc43b99ea0502

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyToolsEditor/Private/CineAssemblySchemaCustomization.cpp, строка 140 · function

```
FCineAssemblySchemaCustomization::CustomizeDetails::__anonc43b99ea0502()
```

Лямбда AST · строки 140–142

```
139 Захват лямбды — [this]
141 Возвращает CustomizedSchema->DefaultLevel.ToString()
```

<a id="sym-859593"></a>

## FCineAssemblySchemaCustomization::CustomizeDetails::__anonc43b99ea0602

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyToolsEditor/Private/CineAssemblySchemaCustomization.cpp, строка 144 · function

```
FCineAssemblySchemaCustomization::CustomizeDetails::__anonc43b99ea0602(const FAssetData& InAssetData)
```

Лямбда AST · строки 144–147

```
143 Захват лямбды — [this]
145 Вызывает CustomizedSchema->Modify()
146 Вызывает CustomizedSchema->SetDefaultLevel(TSoftObjectPtr<UWorld>(InAssetData.GetSoftObjectPath()))
```

<a id="sym-859594"></a>

## FCineAssemblySchemaCustomization::MakeUniqueSchemaName

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyToolsEditor/Private/CineAssemblySchemaCustomization.cpp, строка 152 · function

```
FString FCineAssemblySchemaCustomization::MakeUniqueSchemaName() const
```

AST · строки 152–165

```
154 Объявляет — const FString BaseName = TEXT("NewCineAssemblySchema");
155 Объявляет — FString WorkingName = BaseName;
157 Объявляет — int32 IntSuffix = 1;
158 Цикл с условием — while (DoesSchemaExistWithName(WorkingName))
160   Записывает в WorkingName значение FString::Printf(TEXT("%s%d"), *BaseName, IntSuffix)
161   Операция — IntSuffix++
164 Возвращает WorkingName
```

<a id="sym-859595"></a>

## FCineAssemblySchemaCustomization::DoesSchemaExistWithName

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyToolsEditor/Private/CineAssemblySchemaCustomization.cpp, строка 167 · function

```
bool FCineAssemblySchemaCustomization::DoesSchemaExistWithName(const FString & SchemaName) const
```

AST · строки 167–174

```
169 Объявляет — const FAssetRegistryModule& AssetRegistryModule = FModuleManager::GetModuleChecked<FAssetRegistryModule>("AssetRegistry");
170 Объявляет — TArray<FAssetData> SchemaAssets;
171 Вызывает AssetRegistryModule.Get().GetAssetsByClass(UCineAssemblySchema::StaticClass()->GetClassPathName(), SchemaAssets)
173 Возвращает Algo::ContainsBy(SchemaAssets, *SchemaName, &FAssetData::AssetName)
```

<a id="sym-859596"></a>

## FCineAssemblySchemaCustomization::ValidateSchemaName

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyToolsEditor/Private/CineAssemblySchemaCustomization.cpp, строка 176 · function

```
bool FCineAssemblySchemaCustomization::ValidateSchemaName(const FText & InText,FText & OutErrorMessage) const
```

AST с фрагментами · строки 176–210

```
178 Если (InText.IsEmpty())
180   Записывает в OutErrorMessage значение LOCTEXT("EmptyNameErrorMessage", "Please provide a name for the schema")
181   Возвращает false
185 Если (CustomizedSchema->SchemaName == InText.ToString())
187   Возвращает true
190 Если (DoesSchemaExistWithName(InText.ToString()))
192   Записывает в OutErrorMessage значение LOCTEXT("DuplicateNameErrorMessage", "A schema with that name already exists")
193   Возвращает false
200 Если (CustomizedSchema->GetPackage() != GetTransientPackage())
202   Объявляет — const FString PackageParentName = FPackageName::GetLongPackagePath(CustomizedSchema->GetPackage()->GetPathName());
203   Если (!AssetViewUtils::IsValidPackageForCooking(PackageParentName / InText.ToString(), OutErrorMessage))
205     Возвращает false
209 Возвращает FName::IsValidXName(InText.ToString(), INVALID_OBJECTNAME_CHARACTERS INVALID_LONGPACKAGE_CHARACTERS, &OutErrorMessage)
```

<a id="sym-859597"></a>

## FCineAssemblySchemaCustomization::ValidateDefaultAssemblyName

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyToolsEditor/Private/CineAssemblySchemaCustomization.cpp, строка 212 · function

```
bool FCineAssemblySchemaCustomization::ValidateDefaultAssemblyName(const FText & InText,FText & OutErrorMessage) const
```

AST с фрагментами · строки 212–236

```
216 Объявляет — FString InvalidCharacters = INVALID_OBJECTNAME_CHARACTERS INVALID_LONGPACKAGE_CHARACTERS;
219 Записывает в InvalidCharacters значение InvalidCharacters.Replace(TEXT("{}"), TEXT(""))
220 Записывает в InvalidCharacters значение InvalidCharacters.Replace(TEXT(":"), TEXT(""))
222 Объявляет — const FString PotentialName = InText.ToString();
224 Если (!FName::IsValidXName(PotentialName, InvalidCharacters, &OutErrorMessage))
226   Возвращает false
229 Если (PotentialName.Contains(TEXT("{assembly}")) || PotentialName.Contains(TEXT("{cat:assembly}")))
231   Записывает в OutErrorMessage значение LOCTEXT("RecursiveAssemblyTokenError", "The {assembly} token cannot be used in an assembly name because it is self-referential.")
232   Возвращает false
235 Возвращает true
```

<a id="sym-859598"></a>

## FCineAssemblySchemaCustomization::IsSchemaNameResetToDefaultVisible

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyToolsEditor/Private/CineAssemblySchemaCustomization.cpp, строка 238 · function

```
bool FCineAssemblySchemaCustomization::IsSchemaNameResetToDefaultVisible(TSharedPtr<IPropertyHandle> SchemaNamePropertyHandle) const
```

AST · строки 238–247

```
243 Объявляет — FString CurrentSchemaName;
244 Вызывает SchemaNamePropertyHandle->GetValue(CurrentSchemaName)
246 Возвращает !CurrentSchemaName.Equals(OriginalSchemaName)
```

<a id="sym-859599"></a>

## FCineAssemblySchemaCustomization::OnSchemaNameResetToDefault

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyToolsEditor/Private/CineAssemblySchemaCustomization.cpp, строка 249 · function

```
void FCineAssemblySchemaCustomization::OnSchemaNameResetToDefault(TSharedPtr<IPropertyHandle> SchemaNamePropertyHandle)
```

Передаёт управление CustomizedSchema->RenameAsset с аргументами OriginalSchemaName. Сам вызов записан как отдельная инструкция.

AST · строки 249–252

```
251 Вызывает CustomizedSchema->RenameAsset(OriginalSchemaName)
```

<a id="sym-859600"></a>

## FCineAssemblySchemaCustomization::MakeInstance

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyToolsEditor/Private/CineAssemblySchemaCustomization.h, строка 17 · prototype

```
TSharedRef<IDetailCustomization> FCineAssemblySchemaCustomization::MakeInstance()
```

[Разбор связанной реализации](symbols-0860.md#sym-859586)

Комментарий исходника

```
Makes a new instance of this detail layout class for a specific detail view requesting it
```

<a id="sym-859601"></a>

## FCineAssemblySchemaCustomization::CustomizeDetails

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyToolsEditor/Private/CineAssemblySchemaCustomization.h, строка 20 · prototype

```
void FCineAssemblySchemaCustomization::CustomizeDetails(IDetailLayoutBuilder & DetailBuilder)
```

[Разбор связанной реализации](symbols-0860.md#sym-859587)

Комментарий исходника

```
Makes a new instance of this detail layout class for a specific detail view requesting it */
static TSharedRef<IDetailCustomization> MakeInstance();

//~ Begin IDetailCustomization interface
```

<a id="sym-859602"></a>

## FCineAssemblySchemaCustomization::MakeUniqueSchemaName

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyToolsEditor/Private/CineAssemblySchemaCustomization.h, строка 25 · prototype

```
FString FCineAssemblySchemaCustomization::MakeUniqueSchemaName() const
```

[Разбор связанной реализации](symbols-0860.md#sym-859594)

Комментарий исходника

```
Generate a unique schema name
```

<a id="sym-859603"></a>

## FCineAssemblySchemaCustomization::DoesSchemaExistWithName

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyToolsEditor/Private/CineAssemblySchemaCustomization.h, строка 28 · prototype

```
bool FCineAssemblySchemaCustomization::DoesSchemaExistWithName(const FString & SchemaName) const
```

[Разбор связанной реализации](symbols-0860.md#sym-859595)

Комментарий исходника

```
Returns true if a schema already exists with the input name
```

<a id="sym-859604"></a>

## FCineAssemblySchemaCustomization::ValidateSchemaName

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyToolsEditor/Private/CineAssemblySchemaCustomization.h, строка 31 · prototype

```
bool FCineAssemblySchemaCustomization::ValidateSchemaName(const FText & InText,FText & OutErrorMessage) const
```

[Разбор связанной реализации](symbols-0860.md#sym-859596)

Комментарий исходника

```
Validates the user input text for the associated properties
```

<a id="sym-859605"></a>

## FCineAssemblySchemaCustomization::ValidateDefaultAssemblyName

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyToolsEditor/Private/CineAssemblySchemaCustomization.h, строка 32 · prototype

```
bool FCineAssemblySchemaCustomization::ValidateDefaultAssemblyName(const FText & InText,FText & OutErrorMessage) const
```

[Разбор связанной реализации](symbols-0860.md#sym-859597)

<a id="sym-859606"></a>

## FCineAssemblySchemaCustomization::IsSchemaNameResetToDefaultVisible

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyToolsEditor/Private/CineAssemblySchemaCustomization.h, строка 35 · prototype

```
bool FCineAssemblySchemaCustomization::IsSchemaNameResetToDefaultVisible(TSharedPtr<IPropertyHandle> SchemaNamePropertyHandle) const
```

[Разбор связанной реализации](symbols-0860.md#sym-859598)

Комментарий исходника

```
Implements "reset to default" behavior for the schema name property
```

<a id="sym-859607"></a>

## FCineAssemblySchemaCustomization::OnSchemaNameResetToDefault

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyToolsEditor/Private/CineAssemblySchemaCustomization.h, строка 36 · prototype

```
void FCineAssemblySchemaCustomization::OnSchemaNameResetToDefault(TSharedPtr<IPropertyHandle> SchemaNamePropertyHandle)
```

[Разбор связанной реализации](symbols-0860.md#sym-859599)

<a id="sym-859608"></a>

## UCineAssemblySchemaFactory::UCineAssemblySchemaFactory

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyToolsEditor/Private/CineAssemblySchemaFactory.cpp, строка 19 · function

```
UCineAssemblySchemaFactory::UCineAssemblySchemaFactory()
```

AST · строки 19–24

```
21 Записывает в SupportedClass значение UCineAssemblySchema::StaticClass()
22 Записывает в bCreateNew значение true
23 Записывает в bEditAfterNew значение true
```

<a id="sym-859609"></a>

## UCineAssemblySchemaFactory::CanCreateNew

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyToolsEditor/Private/CineAssemblySchemaFactory.cpp, строка 26 · function

```
bool UCineAssemblySchemaFactory::CanCreateNew() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 26–29

```
28 Возвращает true
```

<a id="sym-859610"></a>

## UCineAssemblySchemaFactory::ConfigureProperties

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyToolsEditor/Private/CineAssemblySchemaFactory.cpp, строка 31 · function

```
bool UCineAssemblySchemaFactory::ConfigureProperties()
```

AST · строки 31–63

```
33 Объявляет — IContentBrowserSingleton& ContentBrowser = FModuleManager::LoadModuleChecked<FContentBrowserModule>("ContentBrowser").Get();
34 Объявляет — const FString CurrentPath = ContentBrowser.GetCurrentPath().GetInternalPathString();
36 Объявляет — TSharedRef<SCineAssemblySchemaWindow> SchemaWidget = SNew(SCineAssemblySchemaWindow, CurrentPath);
38 Объявляет — const FVector2D DefaultWindowSize = FVector2D(1400, 750);
40 Объявляет — TSharedRef<SWindow> NewSchemaWindow = SNew(SWindow) .Title(NSLOCTEXT("CineAssemblySchemaFactory", "WindowTitleCreateNew", "Create Assembly Schema")) .SizingRule(ESizingRule::UserSized) .ClientSize(DefaultWindowSize) .SupportsMaximize(false) .SupportsMinimize(false);
47 Вызывает NewSchemaWindow->SetContent(SchemaWidget)
48 Вызывает NewSchemaWindow->SetOnWindowClosed(FOnWindowClosed::CreateSP(SchemaWidget, &SCineAssemblySchemaWindow::OnWindowClosed))
50 Объявляет — const IMainFrameModule& MainFrameModule = FModuleManager::LoadModuleChecked<IMainFrameModule>(TEXT("MainFrame"));
51 Объявляет — const TSharedPtr<SWindow> ParentWindow = MainFrameModule.GetParentWindow();
53 Если (ParentWindow.IsValid())
55   Вызывает FSlateApplication::Get().AddWindowAsNativeChild(NewSchemaWindow, ParentWindow.ToSharedRef())
57 Иначе
59   Вызывает FSlateApplication::Get().AddWindow(NewSchemaWindow)
62 Возвращает false
```

<a id="sym-859611"></a>

## UCineAssemblySchemaFactory::FactoryCreateNew

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyToolsEditor/Private/CineAssemblySchemaFactory.cpp, строка 65 · function

```
UObject * UCineAssemblySchemaFactory::FactoryCreateNew(UClass * Class,UObject * InParent,FName Name,EObjectFlags Flags,UObject * Context,FFeedbackContext * Warn)
```

AST · строки 65–69

```
67 Объявляет — UCineAssemblySchema* NewSchema = NewObject<UCineAssemblySchema>(InParent, Name, Flags);
68 Возвращает NewSchema
```

<a id="sym-859612"></a>

## UCineAssemblySchemaFactory::CreateConfiguredSchema

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyToolsEditor/Private/CineAssemblySchemaFactory.cpp, строка 71 · function

```
void UCineAssemblySchemaFactory::CreateConfiguredSchema(UCineAssemblySchema * ConfiguredSchema,const FString & CreateAssetPath)
```

AST · строки 71–133

```
74 Если (ConfiguredSchema->GetPackage() != GetTransientPackage())
76   Завершает вызов без значения
80 Если (ConfiguredSchema->SchemaName.IsEmpty())
82   Записывает в ConfiguredSchema->SchemaName значение TEXT("NewCineAssemblySchema")
85 Объявляет — const FString DesiredPackageName = CreateAssetPath / ConfiguredSchema->SchemaName;
88 Объявляет — FText OutErrorMessage;
89 Если (!AssetViewUtils::IsValidPackageForCooking(DesiredPackageName, OutErrorMessage))
91   Завершает вызов без значения
94 Объявляет — const FString DesiredSuffix = TEXT("");
96 Объявляет — IAssetTools& AssetTools = FModuleManager::GetModuleChecked<FAssetToolsModule>("AssetTools").Get();
98 Объявляет — FString UniquePackageName;
99 Объявляет — FString UniqueAssetName;
100 Вызывает AssetTools.CreateUniqueAssetName(DesiredPackageName, DesiredSuffix, UniquePackageName, UniqueAssetName)
103 Если (!AssetViewUtils::IsValidPackageForCooking(UniquePackageName, OutErrorMessage))
105   Завершает вызов без значения
110 Объявляет — UPackage* Package = CreatePackage(*UniquePackageName);
111 Вызывает ConfiguredSchema->Rename(*UniqueAssetName, Package)
113 Объявляет — const EObjectFlags Flags = RF_Public | RF_Standalone | RF_Transactional;
114 Вызывает ConfiguredSchema->SetFlags(Flags)
115 Вызывает ConfiguredSchema->ClearFlags(RF_Transient)
117 Вызывает UE::CineAssemblyToolsAnalytics::RecordEvent_CreateAssemblySchema()
120 Вызывает FAssetRegistryModule::AssetCreated(ConfiguredSchema)
123 Вызывает Package->MarkPackageDirty()
126 Объявляет — IContentBrowserSingleton& ContentBrowser = FModuleManager::LoadModuleChecked<FContentBrowserModule>("ContentBrowser").Get();
127 Вызывает ContentBrowser.SetSelectedPaths({ CreateAssetPath }, true)
129 Если (UCineAssemblyEditorSubsystem* EditorSubsystem = GEditor ? GEditor->GetEditorSubsystem<UCineAssemblyEditorSubsystem>() : nullptr)
131   Вызывает EditorSubsystem->OnSchemaCreated.Broadcast(ConfiguredSchema)
```

<a id="sym-859613"></a>

## UCineAssemblySchemaFactory::CreateConfiguredSchema

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyToolsEditor/Private/CineAssemblySchemaFactory.h, строка 22 · prototype

```
void UCineAssemblySchemaFactory::CreateConfiguredSchema(UCineAssemblySchema * ConfiguredSchema,const FString & CreateAssetPath)
```

[Разбор связанной реализации](symbols-0860.md#sym-859612)

Комментарий исходника

```
Takes a pre-configured, transient schema, creates a valid package for it, and initializes it
```

<a id="sym-859614"></a>

## UCineAssemblySchemaFactory::UCineAssemblySchemaFactory

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyToolsEditor/Private/CineAssemblySchemaFactory.h, строка 25 · prototype

```
UCineAssemblySchemaFactory::UCineAssemblySchemaFactory()
```

[Разбор связанной реализации](symbols-0860.md#sym-859608)

<a id="sym-859615"></a>

## UCineAssemblySchemaFactory::FactoryCreateNew

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyToolsEditor/Private/CineAssemblySchemaFactory.h, строка 28 · prototype

```
UObject * UCineAssemblySchemaFactory::FactoryCreateNew(UClass * Class,UObject * InParent,FName Name,EObjectFlags Flags,UObject * Context,FFeedbackContext * Warn)
```

[Разбор связанной реализации](symbols-0860.md#sym-859611)

Комментарий исходника

```
Begin UFactory Interface
```

<a id="sym-859616"></a>

## UCineAssemblySchemaFactory::CanCreateNew

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyToolsEditor/Private/CineAssemblySchemaFactory.h, строка 29 · prototype

```
bool UCineAssemblySchemaFactory::CanCreateNew() const
```

[Разбор связанной реализации](symbols-0860.md#sym-859609)

<a id="sym-859617"></a>

## UCineAssemblySchemaFactory::ConfigureProperties

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyToolsEditor/Private/CineAssemblySchemaFactory.h, строка 30 · prototype

```
bool UCineAssemblySchemaFactory::ConfigureProperties()
```

[Разбор связанной реализации](symbols-0860.md#sym-859610)

<a id="sym-859618"></a>

## UE::CineAssemblyToolsAnalytics::RecordEvent_CreateAssembly

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyToolsEditor/Private/CineAssemblyToolsAnalytics.cpp, строка 13 · function

```
void UE::CineAssemblyToolsAnalytics::RecordEvent_CreateAssembly(const UCineAssembly * const Assembly)
```

AST · строки 13–36

```
15 Если (FEngineAnalytics::IsAvailable() && Assembly)
17   Объявляет — const UCineAssemblySchema* const Schema = Assembly->GetSchema();
18   Объявляет — const bool bHasSchema = (Schema != nullptr);
19   Объявляет — bool bHasUserSchema = false;
21   Если (bHasSchema && Schema->GetPackage())
24     Объявляет — const FString Name = Schema->GetPackage()->GetName();
25     Объявляет — const FString PluginPackageName = IPluginManager::Get().FindPlugin(UE_PLUGIN_NAME)->GetMountedAssetPath();
27     Записывает в bHasUserSchema значение !(Name.StartsWith(PluginPackageName, ESearchCase::CaseSensitive))
30   Объявляет — TArray<FAnalyticsEventAttribute> EventAttributes;
31   Вызывает EventAttributes.Add(FAnalyticsEventAttribute(TEXT("HasSchema"), bHasSchema))
32   Вызывает EventAttributes.Add(FAnalyticsEventAttribute(TEXT("HasUserSchema"), bHasUserSchema))
34   Вызывает FEngineAnalytics::GetProvider().RecordEvent(TEXT("CinematicAssemblyTools.CreateCineAssembly"), EventAttributes)
```

<a id="sym-859619"></a>

## UE::CineAssemblyToolsAnalytics::RecordEvent_CreateAssemblySchema

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyToolsEditor/Private/CineAssemblyToolsAnalytics.cpp, строка 38 · function

```
void UE::CineAssemblyToolsAnalytics::RecordEvent_CreateAssemblySchema()
```

AST · строки 38–44

```
40 Если (FEngineAnalytics::IsAvailable())
42   Вызывает FEngineAnalytics::GetProvider().RecordEvent(TEXT("CinematicAssemblyTools.CreateCineAssemblySchema"))
```

<a id="sym-859620"></a>

## UE::CineAssemblyToolsAnalytics::RecordEvent_CreateProduction

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyToolsEditor/Private/CineAssemblyToolsAnalytics.cpp, строка 46 · function

```
void UE::CineAssemblyToolsAnalytics::RecordEvent_CreateProduction()
```

AST · строки 46–52

```
48 Если (FEngineAnalytics::IsAvailable())
50   Вызывает FEngineAnalytics::GetProvider().RecordEvent(TEXT("CinematicAssemblyTools.CreateProduction"))
```

<a id="sym-859621"></a>

## UE::CineAssemblyToolsAnalytics::RecordEvent_ProductionAddAssetNaming

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyToolsEditor/Private/CineAssemblyToolsAnalytics.cpp, строка 54 · function

```
void UE::CineAssemblyToolsAnalytics::RecordEvent_ProductionAddAssetNaming()
```

AST · строки 54–60

```
56 Если (FEngineAnalytics::IsAvailable())
58   Вызывает FEngineAnalytics::GetProvider().RecordEvent(TEXT("CinematicAssemblyTools.Productions.AddAssetNaming"))
```

<a id="sym-859622"></a>

## UE::CineAssemblyToolsAnalytics::RecordEvent_ProductionCreateTemplateFolders

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyToolsEditor/Private/CineAssemblyToolsAnalytics.cpp, строка 62 · function

```
void UE::CineAssemblyToolsAnalytics::RecordEvent_ProductionCreateTemplateFolders()
```

AST · строки 62–68

```
64 Если (FEngineAnalytics::IsAvailable())
66   Вызывает FEngineAnalytics::GetProvider().RecordEvent(TEXT("CinematicAssemblyTools.Productions.CreateTemplateFolders"))
```

<a id="sym-859623"></a>

## UE::CineAssemblyToolsAnalytics::RecordEvent_RecordAssembly

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyToolsEditor/Private/CineAssemblyToolsAnalytics.cpp, строка 70 · function

```
void UE::CineAssemblyToolsAnalytics::RecordEvent_RecordAssembly()
```

AST · строки 70–76

```
72 Если (FEngineAnalytics::IsAvailable())
74   Вызывает FEngineAnalytics::GetProvider().RecordEvent(TEXT("CinematicAssemblyTools.TakeRecorder.RecordAssembly"))
```

<a id="sym-859624"></a>

## UE::CineAssemblyToolsAnalytics::RecordEvent_CreateAssembly

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyToolsEditor/Private/CineAssemblyToolsAnalytics.h, строка 11 · prototype

```
void UE::CineAssemblyToolsAnalytics::RecordEvent_CreateAssembly(const UCineAssembly * const Assembly)
```

[Разбор связанной реализации](symbols-0860.md#sym-859618)

<a id="sym-859625"></a>

## UE::CineAssemblyToolsAnalytics::RecordEvent_CreateAssemblySchema

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyToolsEditor/Private/CineAssemblyToolsAnalytics.h, строка 12 · prototype

```
void UE::CineAssemblyToolsAnalytics::RecordEvent_CreateAssemblySchema()
```

[Разбор связанной реализации](symbols-0860.md#sym-859619)

<a id="sym-859626"></a>

## UE::CineAssemblyToolsAnalytics::RecordEvent_CreateProduction

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyToolsEditor/Private/CineAssemblyToolsAnalytics.h, строка 13 · prototype

```
void UE::CineAssemblyToolsAnalytics::RecordEvent_CreateProduction()
```

[Разбор связанной реализации](symbols-0860.md#sym-859620)

<a id="sym-859627"></a>

## UE::CineAssemblyToolsAnalytics::RecordEvent_ProductionAddAssetNaming

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyToolsEditor/Private/CineAssemblyToolsAnalytics.h, строка 14 · prototype

```
void UE::CineAssemblyToolsAnalytics::RecordEvent_ProductionAddAssetNaming()
```

[Разбор связанной реализации](symbols-0860.md#sym-859621)

<a id="sym-859628"></a>

## UE::CineAssemblyToolsAnalytics::RecordEvent_ProductionCreateTemplateFolders

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyToolsEditor/Private/CineAssemblyToolsAnalytics.h, строка 15 · prototype

```
void UE::CineAssemblyToolsAnalytics::RecordEvent_ProductionCreateTemplateFolders()
```

[Разбор связанной реализации](symbols-0860.md#sym-859622)

<a id="sym-859629"></a>

## UE::CineAssemblyToolsAnalytics::RecordEvent_RecordAssembly

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyToolsEditor/Private/CineAssemblyToolsAnalytics.h, строка 16 · prototype

```
void UE::CineAssemblyToolsAnalytics::RecordEvent_RecordAssembly()
```

[Разбор связанной реализации](symbols-0860.md#sym-859623)

<a id="sym-859630"></a>

## FCineAssemblyToolsEditorModule::StartupModule

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyToolsEditor/Private/CineAssemblyToolsEditorModule.cpp, строка 54 · function

```
void FCineAssemblyToolsEditorModule::StartupModule()
```

AST · строки 54–126

```
56 Вызывает FCineAssemblyToolsStyle::Get()
58 Объявляет — FPropertyEditorModule& PropertyEditorModule = FModuleManager::Get().LoadModuleChecked<FPropertyEditorModule>("PropertyEditor");
60 Вызывает PropertyEditorModule.RegisterCustomClassLayout( UProductionSettings::StaticClass()->GetFName(), FOnGetDetailCustomizationInstance::CreateStatic(&FProductionSettingsCustomization::MakeInstance) )
65 Вызывает PropertyEditorModule.RegisterCustomClassLayout( UCineAssembly::StaticClass()->GetFName(), FOnGetDetailCustomizationInstance::CreateStatic(&FCineAssemblyCustomization::MakeInstance) )
70 Вызывает PropertyEditorModule.RegisterCustomClassLayout( UCineAssemblySchema::StaticClass()->GetFName(), FOnGetDetailCustomizationInstance::CreateStatic(&FCineAssemblySchemaCustomization::MakeInstance) )
75 Вызывает PropertyEditorModule.RegisterCustomPropertyTypeLayout( FCinematicProduction::StaticStruct()->GetFName(), FOnGetPropertyTypeCustomizationInstance::CreateStatic(&FCinematicProductionCustomization::MakeInstance) )
80 Вызывает PropertyEditorModule.RegisterCustomPropertyTypeLayout( FAssemblyMetadataDesc::StaticStruct()->GetFName(), FOnGetPropertyTypeCustomizationInstance::CreateStatic(&FCineAssemblyMetadataCustomization::MakeInstance) )
86 Вызывает FGlobalTabmanager::Get()->RegisterNomadTabSpawner(ProductionWizardTabName, FOnSpawnTab::CreateRaw(this, &FCineAssemblyToolsEditorModule::SpawnProductionWizard)) .SetGroup(WorkspaceMenu::GetMenuStructure().GetLevelEditorCinematicsCategory()) .SetTooltipText(LOCTEXT("ProductionWizardTabTooltip", "Open the Production Wizard")) .SetDisplayName(LOCTEXT("ProductionWizardTabTitle", "Production Wizard")) .SetIcon(FSlateIcon(FAppStyle::GetAppStyleSetName(), "ProjectSettings.TabIcon"))
92 Вызывает RegisterMenus()
94 Вызывает FCoreDelegates::GetOnPostEngineInit().AddRaw(this, &FCineAssemblyToolsEditorModule::OnPostEngineInit)
96 Записывает в OnSequenceSetHandle значение UMoviePipelineExecutorJob::OnSequenceSetEvent().AddRaw(this, &FCineAssemblyToolsEditorModule::OnSequenceSet)
99 Объявляет — constexpr int32 MaxAssetTabs = 16;
100 Цикл — for (int32 TabIndex = 0; TabIndex < MaxAssetTabs; ++TabIndex)
102   Объявляет — const FString AssemblyTabName = FString::Printf(TEXT("CineAssemblyTab%d"), TabIndex);
103   Вызывает ManagedAssemblyTabs.Add(FTabId(*AssemblyTabName), FGuid())
105   Объявляет — const FString SchemaTabName = FString::Printf(TEXT("CineAssemblySchemaTab%d"), TabIndex);
106   Вызывает ManagedSchemaTabs.Add(FTabId(*SchemaTabName), FGuid())
110 Объявляет — ISequencerModule& SequencerModule = FModuleManager::Get().LoadModuleChecked<ISequencerModule>("Sequencer");
111 Записывает в RegisterSubTrackEditorHandle значение SequencerModule.RegisterTrackEditor(FOnCreateTrackEditor::CreateStatic(&FSubAssemblyTrackEditor::CreateTrackEditor))
114 Если (TSharedPtr<FSequencerCustomizationManager> CustomizationManager = SequencerModule.GetSequencerCustomizationManager())
116   Вызывает CustomizationManager->RegisterInstancedSequencerCustomization( UCineAssembly::StaticClass(), FOnGetSequencerCustomizationInstance::CreateLambda([]() -> ISequencerCustomization* { return new FCineAssemblySchemaSequencerCustomization(); }))
125 Записывает в SchemaPropertyChangedHandle значение FCoreUObjectDelegates::OnObjectPropertyChanged.AddRaw(this, &FCineAssemblyToolsEditorModule::OnSchemaPropertyChanged)
```

<a id="sym-859631"></a>

## FCineAssemblyToolsEditorModule::StartupModule::__anon47f9961e0102

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyToolsEditor/Private/CineAssemblyToolsEditorModule.cpp, строка 119 · function

```
ISequencerCustomization * FCineAssemblyToolsEditorModule::StartupModule::__anon47f9961e0102()
```

Лямбда AST · строки 119–121

```
118 Захват лямбды — []
120 Возвращает new FCineAssemblySchemaSequencerCustomization()
```

<a id="sym-859632"></a>

## FCineAssemblyToolsEditorModule::RegisterProductionExtension

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyToolsEditor/Private/CineAssemblyToolsEditorModule.cpp, строка 128 · function

```
void FCineAssemblyToolsEditorModule::RegisterProductionExtension(const UScriptStruct & DataScriptStruct)
```

Передаёт управление ProductionExtensions.RegisterProductionExtension с аргументами DataScriptStruct. Сам вызов записан как отдельная инструкция.

AST · строки 128–131

```
130 Вызывает ProductionExtensions.RegisterProductionExtension(DataScriptStruct)
```

<a id="sym-859633"></a>

## FCineAssemblyToolsEditorModule::UnregisterProductionExtension

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyToolsEditor/Private/CineAssemblyToolsEditorModule.cpp, строка 133 · function

```
void FCineAssemblyToolsEditorModule::UnregisterProductionExtension(const UScriptStruct & DataScriptStruct)
```

Передаёт управление ProductionExtensions.UnregisterProductionExtension с аргументами DataScriptStruct. Сам вызов записан как отдельная инструкция.

AST · строки 133–136

```
135 Вызывает ProductionExtensions.UnregisterProductionExtension(DataScriptStruct)
```

<a id="sym-859634"></a>

## FCineAssemblyToolsEditorModule::RegisterProductionWizardCustomization

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyToolsEditor/Private/CineAssemblyToolsEditorModule.cpp, строка 138 · function

```
void FCineAssemblyToolsEditorModule::RegisterProductionWizardCustomization(const UScriptStruct & ForDataScriptStruct,FGetWidget MakeCustomWidget,TAttribute<FText> Label,TAttribute<FSlateIcon> Icon,bool bShowProductionSelection,bool bHideInWizard)
```

Передаёт управление ProductionExtensions.RegisterProductionWizardCustomization с аргументами ForDataScriptStruct, MakeCustomWidget, Label, Icon, bShowProductionSelection, bHideInWizard. Сам вызов записан как отдельная инструкция.

AST · строки 138–142

```
141 Вызывает ProductionExtensions.RegisterProductionWizardCustomization(ForDataScriptStruct, MakeCustomWidget, Label, Icon, bShowProductionSelection, bHideInWizard)
```

<a id="sym-859635"></a>

## FCineAssemblyToolsEditorModule::UnregisterProductionWizardCustomization

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyToolsEditor/Private/CineAssemblyToolsEditorModule.cpp, строка 144 · function

```
void FCineAssemblyToolsEditorModule::UnregisterProductionWizardCustomization(const UScriptStruct & ForDataScriptStruct)
```

Передаёт управление ProductionExtensions.UnregisterProductionWizardCustomization с аргументами ForDataScriptStruct. Сам вызов записан как отдельная инструкция.

AST · строки 144–147

```
146 Вызывает ProductionExtensions.UnregisterProductionWizardCustomization(ForDataScriptStruct)
```

<a id="sym-859636"></a>

## FCineAssemblyToolsEditorModule::RegisterProductionWizardUserSettings

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyToolsEditor/Private/CineAssemblyToolsEditorModule.cpp, строка 149 · function

```
void FCineAssemblyToolsEditorModule::RegisterProductionWizardUserSettings(const FName Name,FGetWidget MakeCustomWidget,TAttribute<FText> Label,TAttribute<FSlateIcon> Icon)
```

Передаёт управление ProductionExtensions.RegisterProductionWizardUserSettings с аргументами Name, MakeCustomWidget, Label, Icon. Сам вызов записан как отдельная инструкция.

AST · строки 149–152

```
151 Вызывает ProductionExtensions.RegisterProductionWizardUserSettings(Name, MakeCustomWidget, Label, Icon)
```

<a id="sym-859637"></a>

## FCineAssemblyToolsEditorModule::UnregisterProductionWizardUserSettings

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyToolsEditor/Private/CineAssemblyToolsEditorModule.cpp, строка 154 · function

```
void FCineAssemblyToolsEditorModule::UnregisterProductionWizardUserSettings(const FName Name)
```

Передаёт управление ProductionExtensions.UnregisterProductionWizardUserSettings с аргументами Name. Сам вызов записан как отдельная инструкция.

AST · строки 154–157

```
156 Вызывает ProductionExtensions.UnregisterProductionWizardUserSettings(Name)
```

<a id="sym-859638"></a>

## FCineAssemblyToolsEditorModule::OnPostEngineInit

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyToolsEditor/Private/CineAssemblyToolsEditorModule.cpp, строка 159 · function

```
void FCineAssemblyToolsEditorModule::OnPostEngineInit()
```

AST · строки 159–212

```
161 Записывает в TakeRecorderIntegration значение MakeUnique<FCineAssemblyTakeRecorderIntegration>()
164 Объявляет — IAssetTools& AssetTools = FModuleManager::GetModuleChecked<FAssetToolsModule>("AssetTools").Get();
165 Вызывает AssetTools.RegisterSanitizeNameDelegate("CineAssemblyToolsEditorModule", FSanitizeName::CreateLambda([](FString& NameToSanitize) { if (UNamingTokensEngineSubsystem* NamingTokensSubsystem = GEngine->GetEngineSubsystem<UNamingTokensEngineSubsystem>()) { FNamingTokenFilterArgs FilterArgs; FilterArgs.AdditionalNamespacesToInclude.Add(UCineAssemblyNamingTokens::TokenNamespace); FNamingTokenResultData Result = NamingTokensSubsystem->EvaluateTokenString(NameToSanitize, FilterArgs); NameToSanitize = Result.EvaluatedText.ToString(); } }))
178 Перебор — for (TPair<FTabId, FGuid>& TabPair : ManagedAssemblyTabs)
180   Объявляет — const FName TabName = TabPair.Key.TabType;
181   Объявляет — const FGuid AssetID = FindTabAssetInConfig(TabName);
183   Если (AssetID.IsValid())
185     Записывает в TabPair.Value значение AssetID
187     Вызывает FGlobalTabmanager::Get()->RegisterNomadTabSpawner(TabName, FOnSpawnTab::CreateRaw(this, &FCineAssemblyToolsEditorModule::SpawnAssemblyTab, AssetID)) .SetMenuType(ETabSpawnerMenuType::Hidden)
193 Перебор — for (TPair<FTabId, FGuid>& TabPair : ManagedSchemaTabs)
195   Объявляет — const FName TabName = TabPair.Key.TabType;
196   Объявляет — const FGuid AssetID = FindTabAssetInConfig(TabName);
198   Если (AssetID.IsValid())
200     Записывает в TabPair.Value значение AssetID
201     Вызывает FGlobalTabmanager::Get()->RegisterNomadTabSpawner(TabName, FOnSpawnTab::CreateRaw(this, &FCineAssemblyToolsEditorModule::SpawnSchemaTab, AssetID)) .SetMenuType(ETabSpawnerMenuType::Hidden)
206 Объявляет — const FAssetRegistryModule& AssetRegistryModule = FModuleManager::GetModuleChecked<FAssetRegistryModule>("AssetRegistry");
207 Вызывает AssetRegistryModule.Get().OnInMemoryAssetDeleted().AddRaw(this, &FCineAssemblyToolsEditorModule::OnAssetDeleted)
209 Вызывает RegisterTokens()
211 Вызывает ExtendLevelEditorToolbar()
```

<a id="sym-859639"></a>

## FCineAssemblyToolsEditorModule::OnPostEngineInit::__anon47f9961e0202

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyToolsEditor/Private/CineAssemblyToolsEditorModule.cpp, строка 166 · function

```
FCineAssemblyToolsEditorModule::OnPostEngineInit::__anon47f9961e0202(FString& NameToSanitize)
```

Лямбда AST · строки 166–175

```
165 Захват лямбды — []
167 Если (UNamingTokensEngineSubsystem* NamingTokensSubsystem = GEngine->GetEngineSubsystem<UNamingTokensEngineSubsystem>())
169   Объявляет — FNamingTokenFilterArgs FilterArgs;
170   Вызывает FilterArgs.AdditionalNamespacesToInclude.Add(UCineAssemblyNamingTokens::TokenNamespace)
172   Объявляет — FNamingTokenResultData Result = NamingTokensSubsystem->EvaluateTokenString(NameToSanitize, FilterArgs);
173   Записывает в NameToSanitize значение Result.EvaluatedText.ToString()
```

<a id="sym-859640"></a>

## FCineAssemblyToolsEditorModule::ShutdownModule

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyToolsEditor/Private/CineAssemblyToolsEditorModule.cpp, строка 214 · function

```
void FCineAssemblyToolsEditorModule::ShutdownModule()
```

AST · строки 214–259

```
216 Вызывает FCoreDelegates::GetOnPostEngineInit().RemoveAll(this)
217 Вызывает FCoreUObjectDelegates::OnObjectPropertyChanged.Remove(SchemaPropertyChangedHandle)
218 Вызывает TakeRecorderIntegration.Reset()
220 Если (UObjectInitialized() && FSlateApplication::IsInitialized())
222   Вызывает UToolMenus::Get()->RemoveSection("LevelEditor.LevelEditorToolBar.User", "Productions")
225 Объявляет — FPropertyEditorModule& PropertyModule = FModuleManager::GetModuleChecked<FPropertyEditorModule>("PropertyEditor");
226 Вызывает PropertyModule.UnregisterCustomClassLayout(UProductionSettings::StaticClass()->GetFName())
227 Вызывает PropertyModule.UnregisterCustomClassLayout(UCineAssembly::StaticClass()->GetFName())
228 Вызывает PropertyModule.UnregisterCustomClassLayout(UCineAssemblySchema::StaticClass()->GetFName())
229 Вызывает PropertyModule.UnregisterCustomPropertyTypeLayout(FCinematicProduction::StaticStruct()->GetFName())
230 Вызывает PropertyModule.UnregisterCustomPropertyTypeLayout(FAssemblyMetadataDesc::StaticStruct()->GetFName())
232 Вызывает FGlobalTabmanager::Get()->UnregisterNomadTabSpawner(ProductionWizardTabName)
234 Вызывает UMoviePipelineExecutorJob::OnSequenceSetEvent().Remove(OnSequenceSetHandle)
236 Если (FAssetToolsModule* AssetToolsModule = FModuleManager::GetModulePtr<FAssetToolsModule>("AssetTools"))
238   Вызывает AssetToolsModule->Get().UnregisterSanitizeNameDelegate("CineAssemblyToolsEditorModule")
241 Если (FAssetRegistryModule* AssetRegistryModule = FModuleManager::GetModulePtr<FAssetRegistryModule>("AssetRegistry"))
243   Вызывает AssetRegistryModule->Get().OnInMemoryAssetDeleted().RemoveAll(this)
246 Если (ISequencerModule* SequencerModule = FModuleManager::GetModulePtr<ISequencerModule>("Sequencer"))
248   Вызывает SequencerModule->UnRegisterTrackEditor(RegisterSubTrackEditorHandle)
250   Если (TSharedPtr<FSequencerCustomizationManager> CustomizationManager = SequencerModule->GetSequencerCustomizationManager())
252     Вызывает CustomizationManager->UnregisterInstancedSequencerCustomization(UCineAssembly::StaticClass())
256 Вызывает GConfig->EmptySection(*OpenTabSection, GEditorPerProjectIni)
257 Вызывает SaveOpenTabs(ManagedAssemblyTabs)
258 Вызывает SaveOpenTabs(ManagedSchemaTabs)
```

<a id="sym-859641"></a>

## FCineAssemblyToolsEditorModule::OnSchemaPropertyChanged

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyToolsEditor/Private/CineAssemblyToolsEditorModule.cpp, строка 261 · function

```
void FCineAssemblyToolsEditorModule::OnSchemaPropertyChanged(UObject * Object,FPropertyChangedEvent & PropertyChangedEvent)
```

AST · строки 261–276

```
263 Объявляет — const UCineAssemblySchema* Schema = Cast<UCineAssemblySchema>(Object);
264 Если (!Schema)
266   Завершает вызов без значения
269 Если (PropertyChangedEvent.GetPropertyName() != GET_MEMBER_NAME_CHECKED(UCineAssemblySchema, ThumbnailTexture))
271   Завершает вызов без значения
274 Объявляет — UTexture2D* Texture = Schema->ThumbnailTexture.LoadSynchronous();
275 Вызывает FCineAssemblyToolsStyle::Get().SetThumbnailBrushTextureForSchema(Schema->GetSchemaGuid(), Texture)
```

<a id="sym-859642"></a>

## FCineAssemblyToolsEditorModule::RegisterTokens

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyToolsEditor/Private/CineAssemblyToolsEditorModule.cpp, строка 278 · function

```
void FCineAssemblyToolsEditorModule::RegisterTokens()
```

AST · строки 278–304

```
280 Если (UNamingTokensEngineSubsystem* NamingTokensSubsystem = GEngine->GetEngineSubsystem<UNamingTokensEngineSubsystem>())
282   Объявляет — UCineAssemblyNamingTokens* CineAssemblyNamingTokens = Cast<UCineAssemblyNamingTokens>(NamingTokensSubsystem->GetNamingTokens(UCineAssemblyNamingTokens::TokenNamespace));
284   Объявляет — FGuid ExternalTokensGuid = FGuid::NewGuid();
285   Объявляет — TArray<FNamingTokenData>& ExternalTokens = CineAssemblyNamingTokens->RegisterExternalTokens(ExternalTokensGuid);
288   Объявляет — FNamingTokenData ActiveProductionToken;
289   Записывает в ActiveProductionToken.TokenKey значение TEXT("activeProduction")
290   Записывает в ActiveProductionToken.DisplayName значение LOCTEXT("ActiveProductionTokenName", "Active Production")
291   Вызывает ActiveProductionToken.TokenProcessorNative.BindLambda([]() { const UProductionSettings* const ProductionSettings = GetDefault<UProductionSettings>(); TOptional<const FCinematicProduction> ActiveProduction = ProductionSettings->GetActiveProduction(); if (ActiveProduction.IsSet()) { return FText::FromString(ActiveProduction.GetValue().ProductionName); } return FText::GetEmpty(); })
302   Вызывает ExternalTokens.Add(ActiveProductionToken)
```

<a id="sym-859643"></a>

## FCineAssemblyToolsEditorModule::RegisterTokens::__anon47f9961e0302

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyToolsEditor/Private/CineAssemblyToolsEditorModule.cpp, строка 292 · function

```
FCineAssemblyToolsEditorModule::RegisterTokens::__anon47f9961e0302()
```

Лямбда AST · строки 292–300

```
291 Захват лямбды — []
293 Объявляет — const UProductionSettings* const ProductionSettings = GetDefault<UProductionSettings>();
294 Объявляет — TOptional<const FCinematicProduction> ActiveProduction = ProductionSettings->GetActiveProduction();
295 Если (ActiveProduction.IsSet())
297   Возвращает FText::FromString(ActiveProduction.GetValue().ProductionName)
299 Возвращает FText::GetEmpty()
```

<a id="sym-859644"></a>

## FCineAssemblyToolsEditorModule::SpawnProductionWizard

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyToolsEditor/Private/CineAssemblyToolsEditorModule.cpp, строка 306 · function

```
TSharedRef<SDockTab> FCineAssemblyToolsEditorModule::SpawnProductionWizard(const FSpawnTabArgs & SpawnTabArgs)
```

AST · строки 306–313

```
308 Возвращает SNew(SDockTab) .TabRole(ETabRole::NomadTab) [ SNew(SProductionWizard) ]
```

<a id="sym-859645"></a>

## FCineAssemblyToolsEditorModule::SpawnAssemblyTab

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyToolsEditor/Private/CineAssemblyToolsEditorModule.cpp, строка 315 · function

```
TSharedRef<SDockTab> FCineAssemblyToolsEditorModule::SpawnAssemblyTab(const FSpawnTabArgs & SpawnTabArgs,FGuid AssemblyGuid)
```

AST · строки 315–319

```
317 Объявляет — TSharedPtr<SCineAssemblyPropertyEditor> Widget = SNew(SCineAssemblyPropertyEditor, AssemblyGuid);
318 Возвращает SpawnAssemblyTab(SpawnTabArgs, Widget)
```

<a id="sym-859646"></a>

## FCineAssemblyToolsEditorModule::SpawnAssemblyTab

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyToolsEditor/Private/CineAssemblyToolsEditorModule.cpp, строка 321 · function

```
TSharedRef<SDockTab> FCineAssemblyToolsEditorModule::SpawnAssemblyTab(const FSpawnTabArgs & SpawnTabArgs,UCineAssembly * Assembly)
```

AST · строки 321–325

```
323 Объявляет — TSharedPtr<SCineAssemblyPropertyEditor> Widget = SNew(SCineAssemblyPropertyEditor, Assembly);
324 Возвращает SpawnAssemblyTab(SpawnTabArgs, Widget)
```

<a id="sym-859647"></a>

## FCineAssemblyToolsEditorModule::SpawnAssemblyTab

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyToolsEditor/Private/CineAssemblyToolsEditorModule.cpp, строка 327 · function

```
TSharedRef<SDockTab> FCineAssemblyToolsEditorModule::SpawnAssemblyTab(const FSpawnTabArgs & SpawnTabArgs,TSharedPtr<SCineAssemblyPropertyEditor> Widget)
```

AST · строки 327–350

```
329 Объявляет — TSharedRef<SDockTab> AssemblyTab = SNew(SDockTab) .TabRole(ETabRole::NomadTab) .Label_Lambda([Widget]() -> FText { return FText::FromString(Widget->GetAssemblyName()); }) [ Widget.ToSharedRef() ];
339 Вызывает AssemblyTab->SetTabIcon(FSlateIcon(FCineAssemblyToolsStyle::StyleName, "Icons.Assembly").GetIcon())
342 Объявляет — const FTabId TabId = SpawnTabArgs.GetTabId();
343 Вызывает AssemblyTab->SetOnTabClosed(SDockTab::FOnTabClosedCallback::CreateLambda([this, TabId](TSharedRef<SDockTab> Tab) { FGlobalTabmanager::Get()->UnregisterNomadTabSpawner(*TabId.ToString()); ManagedAssemblyTabs[TabId].Invalidate(); }))
349 Возвращает AssemblyTab
```

<a id="sym-859648"></a>

## FCineAssemblyToolsEditorModule::SpawnAssemblyTab::__anon47f9961e0402

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyToolsEditor/Private/CineAssemblyToolsEditorModule.cpp, строка 332 · function

```
FText FCineAssemblyToolsEditorModule::SpawnAssemblyTab::__anon47f9961e0402()
```

Лямбда AST · строки 332–334

```
331 Захват лямбды — [Widget]
333 Возвращает FText::FromString(Widget->GetAssemblyName())
```

<a id="sym-859649"></a>

## FCineAssemblyToolsEditorModule::SpawnAssemblyTab::__anon47f9961e0502

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyToolsEditor/Private/CineAssemblyToolsEditorModule.cpp, строка 344 · function

```
FCineAssemblyToolsEditorModule::SpawnAssemblyTab::__anon47f9961e0502(TSharedRef<SDockTab> Tab)
```

Лямбда AST · строки 344–347

```
343 Захват лямбды — [this, TabId]
345 Вызывает FGlobalTabmanager::Get()->UnregisterNomadTabSpawner(*TabId.ToString())
346 Вызывает ManagedAssemblyTabs[TabId].Invalidate()
```

<a id="sym-859650"></a>

## FCineAssemblyToolsEditorModule::SpawnSchemaTab

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyToolsEditor/Private/CineAssemblyToolsEditorModule.cpp, строка 352 · function

```
TSharedRef<SDockTab> FCineAssemblyToolsEditorModule::SpawnSchemaTab(const FSpawnTabArgs & SpawnTabArgs,FGuid SchemaGuid)
```

AST · строки 352–356

```
354 Объявляет — TSharedPtr<SCineAssemblySchemaWindow> Widget = SNew(SCineAssemblySchemaWindow, SchemaGuid);
355 Возвращает SpawnSchemaTab(SpawnTabArgs, Widget)
```

<a id="sym-859651"></a>

## FCineAssemblyToolsEditorModule::SpawnSchemaTab

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyToolsEditor/Private/CineAssemblyToolsEditorModule.cpp, строка 358 · function

```
TSharedRef<SDockTab> FCineAssemblyToolsEditorModule::SpawnSchemaTab(const FSpawnTabArgs & SpawnTabArgs,UCineAssemblySchema * Schema)
```

AST · строки 358–362

```
360 Объявляет — TSharedPtr<SCineAssemblySchemaWindow> Widget = SNew(SCineAssemblySchemaWindow, Schema);
361 Возвращает SpawnSchemaTab(SpawnTabArgs, Widget)
```

<a id="sym-859652"></a>

## FCineAssemblyToolsEditorModule::SpawnSchemaTab

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyToolsEditor/Private/CineAssemblyToolsEditorModule.cpp, строка 364 · function

```
TSharedRef<SDockTab> FCineAssemblyToolsEditorModule::SpawnSchemaTab(const FSpawnTabArgs & SpawnTabArgs,TSharedPtr<SCineAssemblySchemaWindow> Widget)
```

AST · строки 364–387

```
366 Объявляет — TSharedRef<SDockTab> SchemaTab = SNew(SDockTab) .TabRole(ETabRole::NomadTab) .Label_Lambda([Widget]() -> FText { return FText::FromString(Widget->GetSchemaName()); }) [ Widget.ToSharedRef() ];
376 Вызывает SchemaTab->SetTabIcon(FSlateIcon(FCineAssemblyToolsStyle::StyleName, "Icons.Schema").GetIcon())
379 Объявляет — const FTabId TabId = SpawnTabArgs.GetTabId();
380 Вызывает SchemaTab->SetOnTabClosed(SDockTab::FOnTabClosedCallback::CreateLambda([this, TabId](TSharedRef<SDockTab> Tab) { FGlobalTabmanager::Get()->UnregisterNomadTabSpawner(*TabId.ToString()); ManagedSchemaTabs[TabId].Invalidate(); }))
386 Возвращает SchemaTab
```

<a id="sym-859653"></a>

## FCineAssemblyToolsEditorModule::SpawnSchemaTab::__anon47f9961e0602

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyToolsEditor/Private/CineAssemblyToolsEditorModule.cpp, строка 369 · function

```
FText FCineAssemblyToolsEditorModule::SpawnSchemaTab::__anon47f9961e0602()
```

Лямбда AST · строки 369–371

```
368 Захват лямбды — [Widget]
370 Возвращает FText::FromString(Widget->GetSchemaName())
```

<a id="sym-859654"></a>

## FCineAssemblyToolsEditorModule::SpawnSchemaTab::__anon47f9961e0702

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyToolsEditor/Private/CineAssemblyToolsEditorModule.cpp, строка 381 · function

```
FCineAssemblyToolsEditorModule::SpawnSchemaTab::__anon47f9961e0702(TSharedRef<SDockTab> Tab)
```

Лямбда AST · строки 381–384

```
380 Захват лямбды — [this, TabId]
382 Вызывает FGlobalTabmanager::Get()->UnregisterNomadTabSpawner(*TabId.ToString())
383 Вызывает ManagedSchemaTabs[TabId].Invalidate()
```

<a id="sym-859655"></a>

## FCineAssemblyToolsEditorModule::RegisterMenus

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyToolsEditor/Private/CineAssemblyToolsEditorModule.cpp, строка 389 · function

```
void FCineAssemblyToolsEditorModule::RegisterMenus()
```

AST · строки 389–467

```
391 Объявляет — UToolMenus* ToolMenus = UToolMenus::Get();
394 Объявляет — const FName ContextMenuName = TEXT("ContentBrowser.AssetContextMenu.LevelSequence");
395 Если (UToolMenu* Menu = ToolMenus->ExtendMenu(ContextMenuName))
397   Объявляет — const FName AssetActionSectionName = TEXT("GetAssetActions");
398   Объявляет — FToolMenuSection& Section = Menu->FindOrAddSection(AssetActionSectionName);
400   Объявляет — FToolMenuEntry& CineAssemblyActionsEntry = Section.AddDynamicEntry("CineAssemblyActions", FNewToolMenuSectionDelegate::CreateLambda([this](FToolMenuSection& InSection) { if (UContentBrowserAssetContextMenuContext* Context = InSection.FindContext<UContentBrowserAssetContextMenuContext>()) { // Ensure all selected assets are Cine Assemblies const TArray<FAssetData>& SelectedAssets = Context->SelectedAssets; if (Algo::AllOf(SelectedAssets, [](const FAssetData& AssetData) { return AssetData.IsInstanceOf(UCineAssembly::StaticClass()); })) { if (SelectedAssets.Num() == 1) { const FAssetData& CineAssemblyData = SelectedAssets[0]; UCineAssembly* CineAssembly = Cast<UCineAssembly>(CineAssemblyData.GetAsset()); // Add an action to open the Cine Assembly asset in Sequencer without loading its associated map InSection.AddMenuEntry( "OpenInCurrentMapEntry", LOCTEXT("OpenInCurrentMap", "Open in Current Map"), LOCTEXT("OpenInCurrentMapTooltip", "Opens the level sequence in Sequencer but does not automatically load the associated map"), FSlateIcon(FAppStyle::GetAppStyleSetName(), "LevelEditor.OpenCinematic"), FUIAction(FExecuteAction::CreateLambda([CineAssembly]() { // Note: Normally, when a cine assembly is opened in the editor, its associated map is loaded during the PrepareToActiveAssets step. // By directly opening the asset editor (Sequencer) for this asset, we can skip that map loading step. GEditor->GetEditorSubsystem<UAssetEditorSubsystem>()->OpenEditorForAssets({ CineAssembly }); })), EUserInterfaceActionType::None ); // Add an action to open the Duplicate Assembly window InSection.AddMenuEntry( "DuplicateAssemblyAction", LOCTEXT("DuplicateAssembly", "Duplicate Assembly"), LOCTEXT("DuplicateAssemblyTooltip", "Opens the Duplicate Assembly tool"), FSlateIcon(FAppStyle::GetAppStyleSetName(), "Icons.Duplicate"), FUIAction(FExecuteAction::CreateLambda([CineAssembly]() { TSharedRef<SDuplicateAssemblyWindow> DuplicateAssemblyWindow = SNew(SDuplicateAssemblyWindow, CineAssembly); FSlateApplication::Get().AddWindow(DuplicateAssemblyWindow); })), EUserInterfaceActionType::None ); } InSection.AddMenuEntry( "OpenInAssetEditor", LOCTEXT("OpenInAssetEditor", "Edit Properties"), LOCTEXT("OpenInAssetEditorTooltip", "Edit Properties"), FSlateIcon(FAppStyle::GetAppStyleSetName(), "Icons.Edit"), FUIAction(FExecuteAction::CreateLambda([this, SelectedAssets]() { for (const FAssetData& AssetData : SelectedAssets) { UCineAssembly* CineAssembly = CastChecked<UCineAssembly>(AssetData.GetAsset()); OpenAssemblyForEdit(CineAssembly); } })), EUserInterfaceActionType::None ); } } }));
463   Объявляет — const FName RecordIntoTakeRecorderEntry = "RecordIntoTakeRecorder_Label";
464   Записывает в CineAssemblyActionsEntry.InsertPosition.Name значение RecordIntoTakeRecorderEntry
465   Записывает в CineAssemblyActionsEntry.InsertPosition.Position значение EToolMenuInsertType::After
```

<a id="sym-859656"></a>

## FCineAssemblyToolsEditorModule::RegisterMenus::__anon47f9961e0802

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyToolsEditor/Private/CineAssemblyToolsEditorModule.cpp, строка 401 · function

```
FCineAssemblyToolsEditorModule::RegisterMenus::__anon47f9961e0802(FToolMenuSection& InSection)
```

Лямбда AST · строки 401–460

```
400 Захват лямбды — [this]
402 Если (UContentBrowserAssetContextMenuContext* Context = InSection.FindContext<UContentBrowserAssetContextMenuContext>())
405   Объявляет — const TArray<FAssetData>& SelectedAssets = Context->SelectedAssets;
406   Если (Algo::AllOf(SelectedAssets, [](const FAssetData& AssetData) { return AssetData.IsInstanceOf(UCineAssembly::StaticClass()); }))
408     Если (SelectedAssets.Num() == 1)
410       Объявляет — const FAssetData& CineAssemblyData = SelectedAssets[0];
411       Объявляет — UCineAssembly* CineAssembly = Cast<UCineAssembly>(CineAssemblyData.GetAsset());
414       Вызывает InSection.AddMenuEntry( "OpenInCurrentMapEntry", LOCTEXT("OpenInCurrentMap", "Open in Current Map"), LOCTEXT("OpenInCurrentMapTooltip", "Opens the level sequence in Sequencer but does not automatically load the associated map"), FSlateIcon(FAppStyle::GetAppStyleSetName(), "LevelEditor.OpenCinematic"), FUIAction(FExecuteAction::CreateLambda([CineAssembly]() { // Note: Normally, when a cine assembly is opened in the editor, its associated map is loaded during the PrepareToActiveAssets step. // By directly opening the asset editor (Sequencer) for this asset, we can skip that map loading step. GEditor->GetEditorSubsystem<UAssetEditorSubsystem>()->OpenEditorForAssets({ CineAssembly }); })), EUserInterfaceActionType::None )
429       Вызывает InSection.AddMenuEntry( "DuplicateAssemblyAction", LOCTEXT("DuplicateAssembly", "Duplicate Assembly"), LOCTEXT("DuplicateAssemblyTooltip", "Opens the Duplicate Assembly tool"), FSlateIcon(FAppStyle::GetAppStyleSetName(), "Icons.Duplicate"), FUIAction(FExecuteAction::CreateLambda([CineAssembly]() { TSharedRef<SDuplicateAssemblyWindow> DuplicateAssemblyWindow = SNew(SDuplicateAssemblyWindow, CineAssembly); FSlateApplication::Get().AddWindow(DuplicateAssemblyWindow); })), EUserInterfaceActionType::None )
443     Вызывает InSection.AddMenuEntry( "OpenInAssetEditor", LOCTEXT("OpenInAssetEditor", "Edit Properties"), LOCTEXT("OpenInAssetEditorTooltip", "Edit Properties"), FSlateIcon(FAppStyle::GetAppStyleSetName(), "Icons.Edit"), FUIAction(FExecuteAction::CreateLambda([this, SelectedAssets]() { for (const FAssetData& AssetData : SelectedAssets) { UCineAssembly* CineAssembly = CastChecked<UCineAssembly>(AssetData.GetAsset()); OpenAssemblyForEdit(CineAssembly); } })), EUserInterfaceActionType::None )
```

<a id="sym-859657"></a>

## FCineAssemblyToolsEditorModule::RegisterMenus::__anon47f9961e0802::__anon47f9961e0902

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyToolsEditor/Private/CineAssemblyToolsEditorModule.cpp, строка 406 · function

```
FCineAssemblyToolsEditorModule::RegisterMenus::__anon47f9961e0802::__anon47f9961e0902(const FAssetData& AssetData)
```

Лямбда AST · строки 406–406

```
406 Захват лямбды — []
406 Возвращает AssetData.IsInstanceOf(UCineAssembly::StaticClass())
```

<a id="sym-859658"></a>

## FCineAssemblyToolsEditorModule::RegisterMenus::__anon47f9961e0802::__anon47f9961e0a02

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyToolsEditor/Private/CineAssemblyToolsEditorModule.cpp, строка 420 · function

```
FCineAssemblyToolsEditorModule::RegisterMenus::__anon47f9961e0802::__anon47f9961e0a02()
```

Лямбда AST · строки 420–424

```
419 Захват лямбды — [CineAssembly]
423 Вызывает GEditor->GetEditorSubsystem<UAssetEditorSubsystem>()->OpenEditorForAssets({ CineAssembly })
```

<a id="sym-859659"></a>

## FCineAssemblyToolsEditorModule::RegisterMenus::__anon47f9961e0802::__anon47f9961e0b02

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyToolsEditor/Private/CineAssemblyToolsEditorModule.cpp, строка 435 · function

```
FCineAssemblyToolsEditorModule::RegisterMenus::__anon47f9961e0802::__anon47f9961e0b02()
```

Лямбда AST · строки 435–438

```
434 Захват лямбды — [CineAssembly]
436 Объявляет — TSharedRef<SDuplicateAssemblyWindow> DuplicateAssemblyWindow = SNew(SDuplicateAssemblyWindow, CineAssembly);
437 Вызывает FSlateApplication::Get().AddWindow(DuplicateAssemblyWindow)
```

<a id="sym-859660"></a>

## FCineAssemblyToolsEditorModule::RegisterMenus::__anon47f9961e0802::__anon47f9961e0c02

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyToolsEditor/Private/CineAssemblyToolsEditorModule.cpp, строка 449 · function

```
FCineAssemblyToolsEditorModule::RegisterMenus::__anon47f9961e0802::__anon47f9961e0c02()
```

Лямбда AST · строки 449–455

```
448 Захват лямбды — [this, SelectedAssets]
450 Перебор — for (const FAssetData& AssetData : SelectedAssets)
452   Объявляет — UCineAssembly* CineAssembly = CastChecked<UCineAssembly>(AssetData.GetAsset());
453   Вызывает OpenAssemblyForEdit(CineAssembly)
```

<a id="sym-859661"></a>

## FCineAssemblyToolsEditorModule::OpenAssemblyForEdit

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyToolsEditor/Private/CineAssemblyToolsEditorModule.cpp, строка 469 · function

```
void FCineAssemblyToolsEditorModule::OpenAssemblyForEdit(UCineAssembly * Assembly)
```

AST · строки 469–496

```
472 Объявляет — const FGuid AssemblyID = Assembly->GetAssemblyGuid();
473 Объявляет — const FTabId* ExistingTab = ManagedAssemblyTabs.FindKey(AssemblyID);
475 Если (ExistingTab)
477   Вызывает FGlobalTabmanager::Get()->TryInvokeTab(*ExistingTab)
478   Завершает вызов без значения
482 Объявляет — FTabId NewTabId;
483 Если (!TryGetNextTab(ManagedAssemblyTabs, NewTabId))
485   Вызывает UE_LOGF(LogCineAssemblyToolsEditorModule, Warning, "The Cine Assembly tab could not be opened because the maximum number of Assembly tabs are already open.")
486   Завершает вызов без значения
490 Объявляет — FTabSpawnerEntry& Tmp = FGlobalTabmanager::Get()->RegisterNomadTabSpawner(NewTabId.TabType, FOnSpawnTab::CreateRaw(this, &FCineAssemblyToolsEditorModule::SpawnAssemblyTab, Assembly)) .SetMenuType(ETabSpawnerMenuType::Hidden);
493 Вызывает FGlobalTabmanager::Get()->TryInvokeTab(NewTabId)
495 Записывает в ManagedAssemblyTabs[NewTabId] значение AssemblyID
```

<a id="sym-859662"></a>

## FCineAssemblyToolsEditorModule::OpenSchemaForEdit

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyToolsEditor/Private/CineAssemblyToolsEditorModule.cpp, строка 498 · function

```
void FCineAssemblyToolsEditorModule::OpenSchemaForEdit(UCineAssemblySchema * Schema)
```

AST · строки 498–525

```
501 Объявляет — const FGuid SchemaID = Schema->GetSchemaGuid();
502 Объявляет — const FTabId* ExistingTab = ManagedSchemaTabs.FindKey(SchemaID);
504 Если (ExistingTab)
506   Вызывает FGlobalTabmanager::Get()->TryInvokeTab(*ExistingTab)
507   Завершает вызов без значения
511 Объявляет — FTabId NewTabId;
512 Если (!TryGetNextTab(ManagedSchemaTabs, NewTabId))
514   Вызывает UE_LOGF(LogCineAssemblyToolsEditorModule, Warning, "The Cine Assembly Schema tab could not be opened because the maximum number of Schema tabs are already open.")
515   Завершает вызов без значения
519 Объявляет — FTabSpawnerEntry& Tmp = FGlobalTabmanager::Get()->RegisterNomadTabSpawner(NewTabId.TabType, FOnSpawnTab::CreateRaw(this, &FCineAssemblyToolsEditorModule::SpawnSchemaTab, Schema)) .SetMenuType(ETabSpawnerMenuType::Hidden);
522 Вызывает FGlobalTabmanager::Get()->TryInvokeTab(NewTabId)
524 Записывает в ManagedSchemaTabs[NewTabId] значение SchemaID
```

<a id="sym-859663"></a>

## FCineAssemblyToolsEditorModule::TryGetNextTab

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyToolsEditor/Private/CineAssemblyToolsEditorModule.cpp, строка 527 · function

```
bool FCineAssemblyToolsEditorModule::TryGetNextTab(const TMap<FTabId,FGuid> & TabMap,FTabId & OutTabId)
```

AST · строки 527–540

```
530 Перебор — for (const TPair<FTabId, FGuid>& TabPair : TabMap)
532   Если (!TabPair.Value.IsValid())
534     Записывает в OutTabId значение TabPair.Key
535     Возвращает true
539 Возвращает false
```

<a id="sym-859664"></a>

## FCineAssemblyToolsEditorModule::FindTabAssetInConfig

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyToolsEditor/Private/CineAssemblyToolsEditorModule.cpp, строка 542 · function

```
FGuid FCineAssemblyToolsEditorModule::FindTabAssetInConfig(FName TabName)
```

AST · строки 542–550

```
544 Объявляет — FString GuidString;
545 Если (GConfig->GetString(*OpenTabSection, *TabName.ToString(), GuidString, GEditorPerProjectIni))
547   Возвращает FGuid(GuidString)
549 Возвращает FGuid()
```

<a id="sym-859665"></a>

## FCineAssemblyToolsEditorModule::SaveOpenTabs

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyToolsEditor/Private/CineAssemblyToolsEditorModule.cpp, строка 552 · function

```
void FCineAssemblyToolsEditorModule::SaveOpenTabs(const TMap<FTabId,FGuid> & TabMap)
```

AST · строки 552–569

```
555 Перебор — for (const TPair<FTabId, FGuid>& TabPair : TabMap)
557   Объявляет — const FName TabName = TabPair.Key.TabType;
558   Объявляет — const FGuid AssetID = TabPair.Value;
559   Если (AssetID.IsValid())
561     Вызывает GConfig->AddToSection(*OpenTabSection, TabName, AssetID.ToString(), GEditorPerProjectIni)
563     Если (TSharedPtr<FGlobalTabmanager> GlobalTabManager = FGlobalTabmanager::Get())
565       Вызывает GlobalTabManager->UnregisterNomadTabSpawner(TabName)
```

<a id="sym-859666"></a>

## FCineAssemblyToolsEditorModule::ExtendLevelEditorToolbar

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyToolsEditor/Private/CineAssemblyToolsEditorModule.cpp, строка 571 · function

```
void FCineAssemblyToolsEditorModule::ExtendLevelEditorToolbar()
```

AST · строки 571–625

```
573 Если (!FSlateApplication::IsInitialized() || !GetDefault<UProductionSettings>()->IsLevelEditorToolbarEnabled())
575   Завершает вызов без значения
578 Объявляет — UToolMenu* Menu = UToolMenus::Get()->ExtendMenu("LevelEditor.LevelEditorToolBar.User");
581 Объявляет — const FToolMenuEntry ProductionsEntry = FToolMenuEntry::InitWidget( "ProductionsMenu", SNew(SComboButton) .ToolTipText(LOCTEXT("LevelEditorToolbarProductionsButtonTooltip", "Change the active production")) .OnGetMenuContent(FOnGetContent::CreateRaw(this, &FCineAssemblyToolsEditorModule::GenerateProductionLevelEditorToolbarMenu)) .ButtonContent() [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .AutoWidth() .VAlign(VAlign_Center) .Padding(0.f, 0.f, 6.f, 0.f) [ SNew(SBox) .WidthOverride(16.f) .HeightOverride(16.f) [ SNew(SImage) .Image(FSlateIcon(FAppStyle::GetAppStyleSetName(), "ProjectSettings.TabIcon").GetIcon()) ] ] + SHorizontalBox::Slot() .AutoWidth() .VAlign(VAlign_Center) .MaxWidth(200.f) [ SNew(STextBlock) .Text( TAttribute<FText>::Create(TAttribute<FText>::FGetter::CreateLambda([this]() { const UProductionSettings* const ProductionSettings = GetDefault<UProductionSettings>(); TOptional<const FCinematicProduction> ActiveProduction = ProductionSettings->GetActiveProduction(); return ActiveProduction.IsSet() ? FText::FromString(ActiveProduction.GetValue().ProductionName) : LOCTEXT("LevelEditorToolbarProductionsButtonLabel", "Productions"); })) ) .ColorAndOpacity(FSlateColor::UseForeground()) ] ], FText::GetEmpty() );
624 Вызывает Menu->FindOrAddSection("Productions").AddEntry(ProductionsEntry)
```

<a id="sym-859667"></a>

## FCineAssemblyToolsEditorModule::ExtendLevelEditorToolbar::__anon47f9961e0d02

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyToolsEditor/Private/CineAssemblyToolsEditorModule.cpp, строка 610 · function

```
FCineAssemblyToolsEditorModule::ExtendLevelEditorToolbar::__anon47f9961e0d02()
```

Лямбда AST · строки 610–616

```
609 Захват лямбды — [this]
611 Объявляет — const UProductionSettings* const ProductionSettings = GetDefault<UProductionSettings>();
612 Объявляет — TOptional<const FCinematicProduction> ActiveProduction = ProductionSettings->GetActiveProduction();
613 Возвращает ActiveProduction.IsSet() ? FText::FromString(ActiveProduction.GetValue().ProductionName) : LOCTEXT("LevelEditorToolbarProductionsButtonLabel", "Productions")
```

<a id="sym-859668"></a>

## FCineAssemblyToolsEditorModule::GenerateProductionLevelEditorToolbarMenu

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyToolsEditor/Private/CineAssemblyToolsEditorModule.cpp, строка 627 · function

```
TSharedRef<SWidget> FCineAssemblyToolsEditorModule::GenerateProductionLevelEditorToolbarMenu()
```

AST · строки 627–719

```
629 Объявляет — const FLevelEditorModule& LevelEditorModule = FModuleManager::LoadModuleChecked<FLevelEditorModule>("LevelEditor");
630 Объявляет — const TSharedPtr<FUICommandList> CommandBindings = LevelEditorModule.GetGlobalLevelEditorActions();
632 Объявляет — constexpr bool bShouldCloseMenuAfterSelection = false;
633 Объявляет — FMenuBuilder MenuBuilder(bShouldCloseMenuAfterSelection, CommandBindings);
635 Объявляет — static const FName NoExtensionHook = NAME_None;
638 Вызывает MenuBuilder.BeginSection(NoExtensionHook)
640 Объявляет — FUIAction OpenProductionWizardAction;
641 Записывает в OpenProductionWizardAction.ExecuteAction значение FExecuteAction::CreateLambda([this]() { FGlobalTabmanager::Get()->TryInvokeTab(ProductionWizardTabName); })
646 Вызывает MenuBuilder.AddMenuEntry(LOCTEXT("OpenProductionWizard", "Production Wizard"), LOCTEXT("OpenProductionsWizardToolTip", "Open the Productions Wizard"), FSlateIcon(FAppStyle::GetAppStyleSetName(), "ProjectSettings.TabIcon"), OpenProductionWizardAction)
651 Вызывает MenuBuilder.EndSection()
656 Вызывает MenuBuilder.BeginSection(FName("Productions"), LOCTEXT("ProductionsSection", "Productions"))
658 Объявляет — UProductionSettings* ProductionSettings = GetMutableDefault<UProductionSettings>();
659 Объявляет — const TArray<FCinematicProduction> Productions = ProductionSettings->GetProductions();
661 Вызывает ProductionList.Reset(Productions.Num())
665 Объявляет — FUIAction NoProductionAction( FExecuteAction::CreateLambda([this, ProductionSettings]() { return ProductionSettings->SetActiveProduction(FGuid()); }), FCanExecuteAction(), FIsActionChecked::CreateLambda([this, ProductionSettings]() { return !ProductionSettings->GetActiveProduction().IsSet(); }));
676 Вызывает MenuBuilder.AddMenuEntry( LOCTEXT("NoProductionName", "No Production"), LOCTEXT("NoProductionTooltip", "Clear the active production"), FSlateIcon(), NoProductionAction, NAME_None, EUserInterfaceActionType::RadioButton)
686 Перебор — for (const FCinematicProduction& Production : Productions)
688   Объявляет — TSharedRef<FCinematicProduction> ProductionRef = MakeShared<FCinematicProduction>(Production);
689   Вызывает ProductionList.Add(ProductionRef)
691   Объявляет — FUIAction Action( FExecuteAction::CreateLambda([this, ProductionRef, ProductionSettings]() { return ProductionSettings->SetActiveProduction(ProductionRef->ProductionID); }), FCanExecuteAction(), FIsActionChecked::CreateLambda([this, ProductionRef, ProductionSettings]() { return ProductionSettings->IsActiveProduction(ProductionRef->ProductionID); }) );
703   Объявляет — const FText ProductionName = FText::FromString(Production.ProductionName);
705   Вызывает MenuBuilder.AddMenuEntry( ProductionName, ProductionName, FSlateIcon(), Action, NAME_None, EUserInterfaceActionType::RadioButton )
715 Вызывает MenuBuilder.EndSection()
718 Возвращает MenuBuilder.MakeWidget()
```

<a id="sym-859669"></a>

## FCineAssemblyToolsEditorModule::GenerateProductionLevelEditorToolbarMenu::__anon47f9961e0e02

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyToolsEditor/Private/CineAssemblyToolsEditorModule.cpp, строка 642 · function

```
FCineAssemblyToolsEditorModule::GenerateProductionLevelEditorToolbarMenu::__anon47f9961e0e02()
```

Лямбда AST · строки 642–644

```
641 Захват лямбды — [this]
643 Вызывает FGlobalTabmanager::Get()->TryInvokeTab(ProductionWizardTabName)
```

<a id="sym-859670"></a>

## FCineAssemblyToolsEditorModule::GenerateProductionLevelEditorToolbarMenu::__anon47f9961e0f02

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyToolsEditor/Private/CineAssemblyToolsEditorModule.cpp, строка 667 · function

```
FCineAssemblyToolsEditorModule::GenerateProductionLevelEditorToolbarMenu::__anon47f9961e0f02()
```

Лямбда AST · строки 667–669

```
666 Захват лямбды — [this, ProductionSettings]
668 Возвращает ProductionSettings->SetActiveProduction(FGuid())
```

<a id="sym-859671"></a>

## FCineAssemblyToolsEditorModule::GenerateProductionLevelEditorToolbarMenu::__anon47f9961e1002

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyToolsEditor/Private/CineAssemblyToolsEditorModule.cpp, строка 672 · function

```
FCineAssemblyToolsEditorModule::GenerateProductionLevelEditorToolbarMenu::__anon47f9961e1002()
```

Лямбда AST · строки 672–674

```
671 Захват лямбды — [this, ProductionSettings]
673 Возвращает !ProductionSettings->GetActiveProduction().IsSet()
```

<a id="sym-859672"></a>

## FCineAssemblyToolsEditorModule::GenerateProductionLevelEditorToolbarMenu::__anon47f9961e1102

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyToolsEditor/Private/CineAssemblyToolsEditorModule.cpp, строка 693 · function

```
FCineAssemblyToolsEditorModule::GenerateProductionLevelEditorToolbarMenu::__anon47f9961e1102()
```

Лямбда AST · строки 693–695

```
692 Захват лямбды — [this, ProductionRef, ProductionSettings]
694 Возвращает ProductionSettings->SetActiveProduction(ProductionRef->ProductionID)
```

<a id="sym-859673"></a>

## FCineAssemblyToolsEditorModule::GenerateProductionLevelEditorToolbarMenu::__anon47f9961e1202

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyToolsEditor/Private/CineAssemblyToolsEditorModule.cpp, строка 698 · function

```
FCineAssemblyToolsEditorModule::GenerateProductionLevelEditorToolbarMenu::__anon47f9961e1202()
```

Лямбда AST · строки 698–700

```
697 Захват лямбды — [this, ProductionRef, ProductionSettings]
699 Возвращает ProductionSettings->IsActiveProduction(ProductionRef->ProductionID)
```

<a id="sym-859674"></a>

## FCineAssemblyToolsEditorModule::OnAssetDeleted

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyToolsEditor/Private/CineAssemblyToolsEditorModule.cpp, строка 721 · function

```
void FCineAssemblyToolsEditorModule::OnAssetDeleted(UObject * Object)
```

AST · строки 721–755

```
724 Если (!(Object->IsA(UCineAssembly::StaticClass()) || Object->IsA(UCineAssemblySchema::StaticClass())))
726   Завершает вызов без значения
730 Объявляет — FTabId AssetTabId;
731 Если (const UCineAssembly* Assembly = Cast<UCineAssembly>(Object))
733   Если (const FTabId* OpenTabId = ManagedAssemblyTabs.FindKey(Assembly->GetAssemblyGuid()))
735     Записывает в AssetTabId значение *OpenTabId
738 Иначе
738   Если (const UCineAssemblySchema* Schema = Cast<UCineAssemblySchema>(Object))
740     Если (const FTabId* OpenTabId = ManagedSchemaTabs.FindKey(Schema->GetSchemaGuid()))
742       Записывает в AssetTabId значение *OpenTabId
747 Если (!AssetTabId.TabType.IsNone())
749   Объявляет — constexpr bool bInvokeAsInactive = true;
750   Если (TSharedPtr<SDockTab> AssetTab = FGlobalTabmanager::Get()->TryInvokeTab(AssetTabId, bInvokeAsInactive))
752     Вызывает AssetTab->RequestCloseTab()
```

<a id="sym-859675"></a>

## FCineAssemblyToolsEditorModule::OnSequenceSet

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyToolsEditor/Private/CineAssemblyToolsEditorModule.cpp, строка 757 · function

```
void FCineAssemblyToolsEditorModule::OnSequenceSet(UMoviePipelineExecutorJob * Job,ULevelSequence * Sequence)
```

AST · строки 757–770

```
759 Если (Job)
761   Если (const UCineAssembly* CineAssembly = Cast<UCineAssembly>(Sequence))
764     Если (CineAssembly->Level.IsValid())
766       Записывает в Job->Map значение CineAssembly->Level
```

<a id="sym-859676"></a>

## IMPLEMENT_MODULE

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyToolsEditor/Private/CineAssemblyToolsEditorModule.cpp, строка 772 · prototype

```
IMPLEMENT_MODULE(FCineAssemblyToolsEditorModule,CineAssemblyToolsEditor)
```

[Одноимённые определения макроса](macros.md#macro-656)

<a id="sym-859677"></a>

## FCineAssemblyToolsEditorModule::StartupModule

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyToolsEditor/Private/CineAssemblyToolsEditorModule.h, строка 30 · prototype

```
void FCineAssemblyToolsEditorModule::StartupModule()
```

[Разбор связанной реализации](symbols-0860.md#sym-859630)

Комментарий исходника

```
~ Begin IModuleInterface interface
```

<a id="sym-859678"></a>

## FCineAssemblyToolsEditorModule::ShutdownModule

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyToolsEditor/Private/CineAssemblyToolsEditorModule.h, строка 31 · prototype

```
void FCineAssemblyToolsEditorModule::ShutdownModule()
```

[Разбор связанной реализации](symbols-0860.md#sym-859640)

<a id="sym-859679"></a>

## FCineAssemblyToolsEditorModule::OpenSchemaForEdit

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyToolsEditor/Private/CineAssemblyToolsEditorModule.h, строка 35 · prototype

```
void FCineAssemblyToolsEditorModule::OpenSchemaForEdit(UCineAssemblySchema * Schema)
```

[Разбор связанной реализации](symbols-0860.md#sym-859662)

Комментарий исходника

```
Opens a window to edit the properties of the input assembly schema
```

<a id="sym-859680"></a>

## FCineAssemblyToolsEditorModule::GetProductionExtensions

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyToolsEditor/Private/CineAssemblyToolsEditorModule.h, строка 38 · function

```
const FProductionExtensions & FCineAssemblyToolsEditorModule::GetProductionExtensions()
```

Границы Ctags · строки 38–38

```
38 Возвращает ProductionExtensions
```

<a id="sym-859681"></a>

## FCineAssemblyToolsEditorModule::RegisterProductionExtension

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyToolsEditor/Private/CineAssemblyToolsEditorModule.h, строка 41 · prototype

```
void FCineAssemblyToolsEditorModule::RegisterProductionExtension(const UScriptStruct & DataScriptStruct)
```

[Разбор связанной реализации](symbols-0860.md#sym-859632)

Комментарий исходника

```
~ Begin ICineAssemblyToolsEditorModule interface
```

<a id="sym-859682"></a>

## FCineAssemblyToolsEditorModule::UnregisterProductionExtension

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyToolsEditor/Private/CineAssemblyToolsEditorModule.h, строка 42 · prototype

```
void FCineAssemblyToolsEditorModule::UnregisterProductionExtension(const UScriptStruct & DataScriptStruct)
```

[Разбор связанной реализации](symbols-0860.md#sym-859633)

<a id="sym-859683"></a>

## FCineAssemblyToolsEditorModule::RegisterProductionWizardCustomization

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyToolsEditor/Private/CineAssemblyToolsEditorModule.h, строка 43 · prototype

```
void FCineAssemblyToolsEditorModule::RegisterProductionWizardCustomization(const UScriptStruct & ForDataScriptStruct,FGetWidget MakeCustomWidget,TAttribute<FText> Label,TAttribute<FSlateIcon> Icon,bool bShowProductionSelection,bool bHideInWizard)
```

[Разбор связанной реализации](symbols-0860.md#sym-859634)

<a id="sym-859684"></a>

## FCineAssemblyToolsEditorModule::UnregisterProductionWizardCustomization

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyToolsEditor/Private/CineAssemblyToolsEditorModule.h, строка 45 · prototype

```
void FCineAssemblyToolsEditorModule::UnregisterProductionWizardCustomization(const UScriptStruct & ForDataScriptStruct)
```

[Разбор связанной реализации](symbols-0860.md#sym-859635)

<a id="sym-859685"></a>

## FCineAssemblyToolsEditorModule::RegisterProductionWizardUserSettings

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyToolsEditor/Private/CineAssemblyToolsEditorModule.h, строка 46 · prototype

```
void FCineAssemblyToolsEditorModule::RegisterProductionWizardUserSettings(const FName Name,FGetWidget MakeCustomWidget,TAttribute<FText> Label,TAttribute<FSlateIcon> Icon)
```

[Разбор связанной реализации](symbols-0860.md#sym-859636)

<a id="sym-859686"></a>

## FCineAssemblyToolsEditorModule::UnregisterProductionWizardUserSettings

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyToolsEditor/Private/CineAssemblyToolsEditorModule.h, строка 47 · prototype

```
void FCineAssemblyToolsEditorModule::UnregisterProductionWizardUserSettings(const FName Name)
```

[Разбор связанной реализации](symbols-0860.md#sym-859637)

<a id="sym-859687"></a>

## FCineAssemblyToolsEditorModule::OnPostEngineInit

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyToolsEditor/Private/CineAssemblyToolsEditorModule.h, строка 51 · prototype

```
void FCineAssemblyToolsEditorModule::OnPostEngineInit()
```

[Разбор связанной реализации](symbols-0860.md#sym-859638)

<a id="sym-859688"></a>

## FCineAssemblyToolsEditorModule::SpawnProductionWizard

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyToolsEditor/Private/CineAssemblyToolsEditorModule.h, строка 54 · prototype

```
TSharedRef<SDockTab> FCineAssemblyToolsEditorModule::SpawnProductionWizard(const FSpawnTabArgs & SpawnTabArgs)
```

[Разбор связанной реализации](symbols-0860.md#sym-859644)

Комментарий исходника

```
Spawns a nomad tab for the Production Wizard tool
```

<a id="sym-859689"></a>

## FCineAssemblyToolsEditorModule::SpawnAssemblyTab

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyToolsEditor/Private/CineAssemblyToolsEditorModule.h, строка 57 · prototype

```
TSharedRef<SDockTab> FCineAssemblyToolsEditorModule::SpawnAssemblyTab(const FSpawnTabArgs & SpawnTabArgs,UCineAssembly * Assembly)
```

[Разбор связанной реализации](symbols-0860.md#sym-859646)

Комментарий исходника

```
Spawns a nomad tab for an Assembly asset to edit its properties
```

<a id="sym-859690"></a>

## FCineAssemblyToolsEditorModule::SpawnAssemblyTab

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyToolsEditor/Private/CineAssemblyToolsEditorModule.h, строка 58 · prototype

```
TSharedRef<SDockTab> FCineAssemblyToolsEditorModule::SpawnAssemblyTab(const FSpawnTabArgs & SpawnTabArgs,FGuid AssemblyGuid)
```

[Разбор связанной реализации](symbols-0860.md#sym-859645)

<a id="sym-859691"></a>

## FCineAssemblyToolsEditorModule::SpawnAssemblyTab

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyToolsEditor/Private/CineAssemblyToolsEditorModule.h, строка 59 · prototype

```
TSharedRef<SDockTab> FCineAssemblyToolsEditorModule::SpawnAssemblyTab(const FSpawnTabArgs & SpawnTabArgs,TSharedPtr<SCineAssemblyPropertyEditor> Widget)
```

[Разбор связанной реализации](symbols-0860.md#sym-859647)

<a id="sym-859692"></a>

## FCineAssemblyToolsEditorModule::SpawnSchemaTab

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyToolsEditor/Private/CineAssemblyToolsEditorModule.h, строка 62 · prototype

```
TSharedRef<SDockTab> FCineAssemblyToolsEditorModule::SpawnSchemaTab(const FSpawnTabArgs & SpawnTabArgs,UCineAssemblySchema * Schema)
```

[Разбор связанной реализации](symbols-0860.md#sym-859651)

Комментарий исходника

```
Spawns a nomad tab for an Schema asset to edit its properties
```

<a id="sym-859693"></a>

## FCineAssemblyToolsEditorModule::SpawnSchemaTab

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyToolsEditor/Private/CineAssemblyToolsEditorModule.h, строка 63 · prototype

```
TSharedRef<SDockTab> FCineAssemblyToolsEditorModule::SpawnSchemaTab(const FSpawnTabArgs & SpawnTabArgs,FGuid SchemaGuid)
```

[Разбор связанной реализации](symbols-0860.md#sym-859650)

<a id="sym-859694"></a>

## FCineAssemblyToolsEditorModule::SpawnSchemaTab

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyToolsEditor/Private/CineAssemblyToolsEditorModule.h, строка 64 · prototype

```
TSharedRef<SDockTab> FCineAssemblyToolsEditorModule::SpawnSchemaTab(const FSpawnTabArgs & SpawnTabArgs,TSharedPtr<SCineAssemblySchemaWindow> Widget)
```

[Разбор связанной реализации](symbols-0860.md#sym-859652)

<a id="sym-859695"></a>

## FCineAssemblyToolsEditorModule::RegisterMenus

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyToolsEditor/Private/CineAssemblyToolsEditorModule.h, строка 67 · prototype

```
void FCineAssemblyToolsEditorModule::RegisterMenus()
```

[Разбор связанной реализации](symbols-0860.md#sym-859655)

Комментарий исходника

```
Add context menu actions
```

<a id="sym-859696"></a>

## FCineAssemblyToolsEditorModule::RegisterTokens

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyToolsEditor/Private/CineAssemblyToolsEditorModule.h, строка 70 · prototype

```
void FCineAssemblyToolsEditorModule::RegisterTokens()
```

[Разбор связанной реализации](symbols-0860.md#sym-859642)

Комментарий исходника

```
Register additional tokens with the cine assembly tokens
```

<a id="sym-859697"></a>

## FCineAssemblyToolsEditorModule::OnSequenceSet

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyToolsEditor/Private/CineAssemblyToolsEditorModule.h, строка 73 · prototype

```
void FCineAssemblyToolsEditorModule::OnSequenceSet(UMoviePipelineExecutorJob * Job,ULevelSequence * Sequence)
```

[Разбор связанной реализации](symbols-0860.md#sym-859675)

Комментарий исходника

```
Called whenever a job has its sequence set.
```

<a id="sym-859698"></a>

## FCineAssemblyToolsEditorModule::OpenAssemblyForEdit

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyToolsEditor/Private/CineAssemblyToolsEditorModule.h, строка 76 · prototype

```
void FCineAssemblyToolsEditorModule::OpenAssemblyForEdit(UCineAssembly * Assembly)
```

[Разбор связанной реализации](symbols-0860.md#sym-859661)

Комментарий исходника

```
Opens a window to edit the properties of the input assembly
```

<a id="sym-859699"></a>

## FCineAssemblyToolsEditorModule::TryGetNextTab

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyToolsEditor/Private/CineAssemblyToolsEditorModule.h, строка 79 · prototype

```
bool FCineAssemblyToolsEditorModule::TryGetNextTab(const TMap<FTabId,FGuid> & TabMap,FTabId & OutTabId)
```

[Разбор связанной реализации](symbols-0860.md#sym-859663)

Комментарий исходника

```
Returns the next available tab name in the map of managed tabs. If there are no available tabs, returns false
```

<a id="sym-859700"></a>

## FCineAssemblyToolsEditorModule::OnAssetDeleted

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyToolsEditor/Private/CineAssemblyToolsEditorModule.h, строка 82 · prototype

```
void FCineAssemblyToolsEditorModule::OnAssetDeleted(UObject * Object)
```

[Разбор связанной реализации](symbols-0860.md#sym-859674)

Комментарий исходника

```
Callback when an asset is deleted which allows us to check if it was a Cine Assembly and then close the tab for that Assembly (if one was open)
```

<a id="sym-859701"></a>

## FCineAssemblyToolsEditorModule::FindTabAssetInConfig

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyToolsEditor/Private/CineAssemblyToolsEditorModule.h, строка 85 · prototype

```
FGuid FCineAssemblyToolsEditorModule::FindTabAssetInConfig(FName TabName)
```

[Разбор связанной реализации](symbols-0860.md#sym-859664)

Комментарий исходника

```
Look up the tab name in the open tabs config section and return the asset ID associated with that tab (if there is one)
```

<a id="sym-859702"></a>

## FCineAssemblyToolsEditorModule::SaveOpenTabs

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyToolsEditor/Private/CineAssemblyToolsEditorModule.h, строка 88 · prototype

```
void FCineAssemblyToolsEditorModule::SaveOpenTabs(const TMap<FTabId,FGuid> & TabMap)
```

[Разбор связанной реализации](symbols-0860.md#sym-859665)

Комментарий исходника

```
Write out all of the tabs in the input tab map that are currently open (i.e. have a valid asset ID)
```

<a id="sym-859703"></a>

## FCineAssemblyToolsEditorModule::ExtendLevelEditorToolbar

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyToolsEditor/Private/CineAssemblyToolsEditorModule.h, строка 91 · prototype

```
void FCineAssemblyToolsEditorModule::ExtendLevelEditorToolbar()
```

[Разбор связанной реализации](symbols-0860.md#sym-859666)

Комментарий исходника

```
Extend the level editor toolbar with our menu.
```

<a id="sym-859704"></a>

## FCineAssemblyToolsEditorModule::GenerateProductionLevelEditorToolbarMenu

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyToolsEditor/Private/CineAssemblyToolsEditorModule.h, строка 94 · prototype

```
TSharedRef<SWidget> FCineAssemblyToolsEditorModule::GenerateProductionLevelEditorToolbarMenu()
```

[Разбор связанной реализации](symbols-0860.md#sym-859668)

Комментарий исходника

```
Generates the toolbar button widget.
```

<a id="sym-859705"></a>

## FCineAssemblyToolsEditorModule::OnSchemaPropertyChanged

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyToolsEditor/Private/CineAssemblyToolsEditorModule.h, строка 97 · prototype

```
void FCineAssemblyToolsEditorModule::OnSchemaPropertyChanged(UObject * Object,FPropertyChangedEvent & PropertyChangedEvent)
```

[Разбор связанной реализации](symbols-0860.md#sym-859641)

Комментарий исходника

```
Subscribe to CineAssemblySchema property changes in order to refresh Style brushes for Schema thumbnails
```

<a id="sym-859706"></a>

## FCineAssemblyToolsStyle::Get

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyToolsEditor/Private/CineAssemblyToolsStyle.cpp, строка 15 · function

```
FCineAssemblyToolsStyle & FCineAssemblyToolsStyle::Get()
```

Границы Ctags · строки 15–19

```
17 Объявляет — static FCineAssemblyToolsStyle Inst;
18 Возвращает Inst
```

<a id="sym-859707"></a>

## FCineAssemblyToolsStyle::FCineAssemblyToolsStyle

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyToolsEditor/Private/CineAssemblyToolsStyle.cpp, строка 21 · function

```
FCineAssemblyToolsStyle::FCineAssemblyToolsStyle()
```

AST · строки 21–129

```
22 Инициализирует — : FSlateStyleSet(StyleName)
25 Объявляет — const FVector2D Icon16x16(16.0f, 16.0f);
26 Объявляет — const FVector2D Icon64x64(64.0f, 64.0f);
28 Объявляет — const FString ContentDir = IPluginManager::Get().FindPlugin(TEXT("CinematicAssemblyTools"))->GetContentDir();
29 Вызывает SetContentRoot(ContentDir)
30 Вызывает SetCoreContentRoot(FPaths::EngineContentDir() / TEXT("Slate"))
32 Вызывает Set("ClassIcon.CineAssembly", new FSlateVectorImageBrush(RootToContentDir(TEXT("Slate/SMAssembly_16.svg")), Icon16x16))
33 Вызывает Set("ClassThumbnail.CineAssembly", new FSlateVectorImageBrush(RootToContentDir(TEXT("Slate/SMAssembly_64.svg")), Icon64x64))
34 Вызывает Set("ClassIcon.CineAssemblySchema", new FSlateVectorImageBrush(RootToContentDir(TEXT("Slate/SMAssemblySchema_16.svg")), Icon16x16))
35 Вызывает Set("ClassThumbnail.CineAssemblySchema", new FSlateVectorImageBrush(RootToContentDir(TEXT("Slate/SMAssemblySchema_64.svg")), Icon64x64))
37 Вызывает Set("Thumbnails.Schema", new FSlateVectorImageBrush(RootToContentDir(TEXT("Slate/LevelSequenceActor_64.svg")), Icon64x64))
39 Вызывает Set("Icons.Assembly", new FSlateVectorImageBrush(RootToContentDir(TEXT("Slate/SMAssembly_16.svg")), Icon16x16))
40 Вызывает Set("Icons.Schema", new FSlateVectorImageBrush(RootToContentDir(TEXT("Slate/SMAssemblySchema_16.svg")), Icon16x16))
42 Вызывает Set("Icons.RevisionControl", new FSlateVectorImageBrush(RootToContentDir(TEXT("Slate/RevisionControl.svg")), Icon16x16))
43 Вызывает Set("Icons.Productions", new FSlateVectorImageBrush(RootToContentDir(TEXT("Slate/Camera.svg")), Icon16x16))
44 Вызывает Set("Icons.Sequencer", new FSlateVectorImageBrush(RootToContentDir(TEXT("Slate/Sequencer_16.svg")), Icon16x16))
45 Вызывает Set("Icons.NamingTokens", new FSlateVectorImageBrush(RootToContentDir(TEXT("Slate/SMToken_16.svg")), Icon16x16))
46 Вызывает Set("Icons.AssetNaming", new FSlateVectorImageBrush(RootToContentDir(TEXT("Slate/Rename.svg")), Icon16x16))
47 Вызывает Set("Icons.Folder", new FSlateVectorImageBrush(RootToContentDir(TEXT("Slate/folder-closed.svg")), Icon16x16))
48 Вызывает Set("Icons.Export", new FSlateVectorImageBrush(RootToContentDir(TEXT("Slate/ExportAll.svg")), Icon16x16))
49 Вызывает Set("Icons.Initialize", new FSlateVectorImageBrush(RootToContentDir(TEXT("Slate/Initialize_16.svg")), Icon16x16))
50 Вызывает Set("Icons.Animation", new FSlateVectorImageBrush(RootToContentDir(TEXT("Slate/Animation_16.svg")), Icon16x16))
51 Вызывает Set("Icons.Notes", new FSlateVectorImageBrush(RootToContentDir(TEXT("Slate/Note.svg")), Icon16x16))
52 Вызывает Set("Icons.DataAsset", new FSlateVectorImageBrush(RootToContentDir(TEXT("Slate/DataAsset.svg")), Icon16x16))
53 Вызывает Set("Icons.DragHandle", new FSlateVectorImageBrush(RootToContentDir(TEXT("Slate/drag-handle.svg")), Icon16x16))
55 Вызывает Set("Badges.RevisionControlWarning", new FSlateVectorImageBrush(RootToCoreContentDir(TEXT("Starship/SourceControl/Status/RevisionControlBadgeWarning.svg")), Icon16x16, FStyleColors::Warning))
56 Вызывает Set("Badges.RevisionControlConnected", new FSlateVectorImageBrush(RootToCoreContentDir(TEXT("Starship/SourceControl/Status/RevisionControlBadgeConnected.svg")), Icon16x16, FStyleColors::Success))
58 Вызывает Set("Badges.FolderNew", new FSlateVectorImageBrush(RootToContentDir(TEXT("Slate/CircleBadgeDot.svg")), Icon16x16, FStyleColors::Success))
59 Вызывает Set("Badges.FolderRename", new FSlateVectorImageBrush(RootToContentDir(TEXT("Slate/CircleBadgeDot.svg")), Icon16x16, FStyleColors::Warning))
62 Вызывает Set("ProductionWizard.TitleFont", DEFAULT_FONT("Bold", 10))
63 Вызывает Set("ProductionWizard.HeadingFont", DEFAULT_FONT("Bold", 14))
66 Вызывает Set("ProductionWizard.PanelBackground", new FSlateRoundedBoxBrush(FStyleColors::Panel, 0.0f, FStyleColors::Recessed, 2.0f))
67 Вызывает Set("ProductionWizard.RecessedBackground", new FSlateRoundedBoxBrush(FStyleColors::Recessed, 0.0f, FStyleColors::Panel, 2.0f))
69 Вызывает Set("Borders.Background", new FSlateRoundedBoxBrush(FStyleColors::Background, 0.0f, FStyleColors::Panel, 2.0f))
70 Вызывает Set("Borders.PanelNoBorder", new FSlateRoundedBoxBrush(FStyleColors::Panel, 0.0f, FStyleColors::Panel, 0.0f))
71 Вызывает Set("Borders.RecessedNoBorder", new FSlateRoundedBoxBrush(FStyleColors::Recessed, 0.0f, FStyleColors::Recessed, 0.0f))
74 Объявляет — const FButtonStyle RecessedButton = FButtonStyle() .SetNormal(FSlateRoundedBoxBrush(FStyleColors::Recessed, 0.0f, FStyleColors::Recessed, 0.0f)) .SetHovered(FSlateRoundedBoxBrush(FStyleColors::Panel, 0.0f, FStyleColors::Panel, 0.0f)) .SetPressed(FSlateRoundedBoxBrush(FStyleColors::Dropdown, 0.0f, FStyleColors::Dropdown, 0.0f)) .SetDisabled(FSlateRoundedBoxBrush(FStyleColors::Recessed, 0.0f, FStyleColors::Recessed, 0.0f));
80 Вызывает Set("ProductionWizard.RecessedButton", RecessedButton)
82 Объявляет — const FButtonStyle PanelButton = FButtonStyle() .SetNormal(FSlateRoundedBoxBrush(FStyleColors::Panel, 0.0f, FStyleColors::Panel, 0.0f)) .SetHovered(FSlateRoundedBoxBrush(FStyleColors::Header, 0.0f, FStyleColors::Header, 0.0f)) .SetPressed(FSlateRoundedBoxBrush(FStyleColors::Dropdown, 0.0f, FStyleColors::Dropdown, 0.0f)) .SetDisabled(FSlateRoundedBoxBrush(FStyleColors::Panel, 0.0f, FStyleColors::Panel, 0.0f));
88 Вызывает Set("ProductionWizard.PanelButton", PanelButton)
91 Объявляет — FCheckBoxStyle PrimarySegmentedBoxStyle = FCheckBoxStyle() .SetCheckBoxType(ESlateCheckBoxType::ToggleButton) .SetUncheckedImage(FSlateNoResource()) .SetUncheckedHoveredImage(FSlateRoundedBoxBrush(FStyleColors::Hover, 4.0f)) .SetUncheckedPressedImage(FSlateRoundedBoxBrush(FStyleColors::Header, 4.0f)) .SetCheckedImage(FSlateRoundedBoxBrush(FStyleColors::Primary, 4.0f)) .SetCheckedHoveredImage(FSlateRoundedBoxBrush(FStyleColors::PrimaryHover, 4.0f)) .SetCheckedPressedImage(FSlateRoundedBoxBrush(FStyleColors::PrimaryPress, 4.0f)) .SetForegroundColor(FStyleColors::Foreground) .SetHoveredForegroundColor(FStyleColors::ForegroundHover) .SetPressedForegroundColor(FStyleColors::ForegroundHover) .SetCheckedForegroundColor(FStyleColors::ForegroundHover) .SetCheckedHoveredForegroundColor(FStyleColors::ForegroundHover) .SetCheckedPressedForegroundColor(FStyleColors::ForegroundHover) .SetPadding(FMargin(8, 3));
107 Вызывает Set("PrimarySegmentedControl", FSegmentedControlStyle() .SetControlStyle(PrimarySegmentedBoxStyle) .SetFirstControlStyle(PrimarySegmentedBoxStyle) .SetLastControlStyle(PrimarySegmentedBoxStyle) .SetBackgroundBrush(FSlateRoundedBoxBrush(FStyleColors::Recessed, 4.0f)) .SetUniformPadding(FMargin(1)) )
116 Объявляет — FEditableTextBoxStyle DetailsEditableTextBoxStyle = FAppStyle::Get().GetWidgetStyle<FEditableTextBoxStyle>("NormalEditableTextBox");
117 Вызывает DetailsEditableTextBoxStyle.SetFont(DEFAULT_FONT("Regular", 8))
119 Вызывает Set("DetailsEditableTextBox", DetailsEditableTextBoxStyle)
121 Объявляет — FTextBlockStyle DetailsArgumentStyle = FAppStyle::Get().GetWidgetStyle<FTextBlockStyle>(TEXT("NormalText"));
122 Вызывает DetailsArgumentStyle .SetFont(DEFAULT_FONT("Bold", 8)) .SetColorAndOpacity(FLinearColor(1.0f, 1.0f, 1.0f))
126 Вызывает Set("DetailsEditableTextBoxArguments", DetailsArgumentStyle)
128 Вызывает FSlateStyleRegistry::RegisterSlateStyle(*this)
```

<a id="sym-859708"></a>

## FCineAssemblyToolsStyle::~FCineAssemblyToolsStyle

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyToolsEditor/Private/CineAssemblyToolsStyle.cpp, строка 131 · function

```
FCineAssemblyToolsStyle::~FCineAssemblyToolsStyle()
```

Передаёт управление FSlateStyleRegistry::UnRegisterSlateStyle с аргументами *this. Сам вызов записан как отдельная инструкция.

AST · строки 131–134

```
133 Вызывает FSlateStyleRegistry::UnRegisterSlateStyle(*this)
```

<a id="sym-859709"></a>

## FCineAssemblyToolsStyle::GetThumbnailBrushNameForSchema

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyToolsEditor/Private/CineAssemblyToolsStyle.cpp, строка 136 · function

```
FName FCineAssemblyToolsStyle::GetThumbnailBrushNameForSchema(const FGuid & SchemaGuid) const
```

AST · строки 136–140

```
138 Объявляет — const FName BrushName = *FString::Printf(TEXT("SchemaThumbnail.%s"), *SchemaGuid.ToString());
139 Возвращает BrushName
```

<a id="sym-859710"></a>

## FCineAssemblyToolsStyle::SetThumbnailBrushTextureForSchema

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyToolsEditor/Private/CineAssemblyToolsStyle.cpp, строка 142 · function

```
void FCineAssemblyToolsStyle::SetThumbnailBrushTextureForSchema(const FGuid & SchemaGuid,UTexture2D * BrushTexture)
```

AST · строки 142–172

```
144 Если (FSlateBrush* Result = BrushResources.FindRef(GetThumbnailBrushNameForSchema(SchemaGuid)))
147   Если (BrushTexture)
149     Вызывает Result->SetResourceObject(BrushTexture)
150     Записывает в Result->ImageType значение ESlateBrushImageType::FullColor
152   Иначе
154     Вызывает Result->SetResourceObject(nullptr)
155     Записывает в Result->ImageType значение ESlateBrushImageType::Vector
158 Иначе
162   Объявляет — FSlateBrush* NewBrush = new FSlateVectorImageBrush(RootToContentDir(TEXT("Slate/SMAssemblySchema_64.svg")), FVector2D(64.0f, 64.0f));
164   Если (BrushTexture)
166     Вызывает NewBrush->SetResourceObject(BrushTexture)
167     Записывает в NewBrush->ImageType значение ESlateBrushImageType::FullColor
170   Вызывает Set(GetThumbnailBrushNameForSchema(SchemaGuid), NewBrush)
```

<a id="sym-859711"></a>

## FCineAssemblyToolsStyle::Get

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyToolsEditor/Private/CineAssemblyToolsStyle.h, строка 19 · prototype

```
FCineAssemblyToolsStyle & FCineAssemblyToolsStyle::Get()
```

[Разбор связанной реализации](symbols-0860.md#sym-859706)

Комментарий исходника

```
Access the singleton instance for this style set
```

<a id="sym-859712"></a>

## FCineAssemblyToolsStyle::GetThumbnailBrushNameForSchema

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyToolsEditor/Private/CineAssemblyToolsStyle.h, строка 22 · prototype

```
FName FCineAssemblyToolsStyle::GetThumbnailBrushNameForSchema(const FGuid & SchemaGuid) const
```

[Разбор связанной реализации](symbols-0860.md#sym-859709)

Комментарий исходника

```
Returns the name of the thumbnail brush associated with the schema identified by the input GUID
```

<a id="sym-859713"></a>

## FCineAssemblyToolsStyle::SetThumbnailBrushTextureForSchema

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyToolsEditor/Private/CineAssemblyToolsStyle.h, строка 29 · prototype

```
void FCineAssemblyToolsStyle::SetThumbnailBrushTextureForSchema(const FGuid & SchemaGuid,UTexture2D * BrushTexture)
```

[Разбор связанной реализации](symbols-0860.md#sym-859710)

Комментарий исходника

```
Sets the texture resource used by the thumbnail brush associated with the schema identified by the input GUID.
If the schema does not have a thumbnail brush associated with it yet, a new one will be created first.
If the texture resource is null, the brush will fallback to using a predefined icon.
```

<a id="sym-859714"></a>

## FCineAssemblyToolsStyle::FCineAssemblyToolsStyle

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyToolsEditor/Private/CineAssemblyToolsStyle.h, строка 33 · prototype

```
FCineAssemblyToolsStyle::FCineAssemblyToolsStyle()
```

[Разбор связанной реализации](symbols-0860.md#sym-859707)

<a id="sym-859715"></a>

## FCineAssemblyToolsStyle::~FCineAssemblyToolsStyle

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyToolsEditor/Private/CineAssemblyToolsStyle.h, строка 34 · prototype

```
FCineAssemblyToolsStyle::~FCineAssemblyToolsStyle()
```

[Разбор связанной реализации](symbols-0860.md#sym-859708)

<a id="sym-859716"></a>

## FCinematicProductionCustomization::MakeInstance

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyToolsEditor/Private/CinematicProductionCustomization.cpp, строка 10 · function

```
TSharedRef<IPropertyTypeCustomization> FCinematicProductionCustomization::MakeInstance()
```

Возвращает результат MakeShareable с аргументами new FCinematicProductionCustomization. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 10–13

```
12 Возвращает MakeShareable(new FCinematicProductionCustomization)
```

<a id="sym-859717"></a>

## FCinematicProductionCustomization::CustomizeHeader

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyToolsEditor/Private/CinematicProductionCustomization.cpp, строка 15 · function

```
void FCinematicProductionCustomization::CustomizeHeader(TSharedRef<IPropertyHandle> InPropertyHandle,FDetailWidgetRow & HeaderRow,IPropertyTypeCustomizationUtils & CustomizationUtils)
```

AST · строки 15–25

```
17 Операция — HeaderRow.NameContent() [ InPropertyHandle->CreatePropertyNameWidget() ] .ValueContent() [ InPropertyHandle->CreatePropertyValueWidget() ]
```

<a id="sym-859718"></a>

## FCinematicProductionCustomization::CustomizeChildren

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyToolsEditor/Private/CinematicProductionCustomization.cpp, строка 27 · function

```
void FCinematicProductionCustomization::CustomizeChildren(TSharedRef<IPropertyHandle> PropertyHandle,IDetailChildrenBuilder & ChildBuilder,IPropertyTypeCustomizationUtils & CustomizationUtils)
```

AST · строки 27–68

```
29 Объявляет — uint32 NumChildren;
30 Вызывает PropertyHandle->GetNumChildren(NumChildren)
32 Цикл — for (uint32 Index = 0; Index < NumChildren; ++Index)
34   Объявляет — TSharedRef<IPropertyHandle> ChildPropertyHandle = PropertyHandle->GetChildHandle(Index).ToSharedRef();
37   Если (ChildPropertyHandle->GetProperty()->GetFName() == GET_MEMBER_NAME_CHECKED(FCinematicProduction, ProductionName))
39     Объявляет — IDetailPropertyRow& ProductionNameRow = ChildBuilder.AddProperty(ChildPropertyHandle);
40     Операция — ProductionNameRow.CustomWidget() .NameContent() [ ChildPropertyHandle->CreatePropertyNameWidget() ] .ValueContent() [ SNew(SEditableTextBox) .Font(CustomizationUtils.GetRegularFont()) .MaximumLength(UProductionSettings::ProductionNameMaxLength) .Text_Lambda([this, ChildPropertyHandle]() -> FText { FString ProductionName; ChildPropertyHandle->GetValue(ProductionName); return FText::FromString(ProductionName); }) .OnTextCommitted_Lambda([this, ChildPropertyHandle](const FText& InText, ETextCommit::Type InCommitType) { const FString NewProductionName = InText.ToString(); ChildPropertyHandle->SetValue(NewProductionName); }) ]
63   Иначе
65     Вызывает ChildBuilder.AddProperty(ChildPropertyHandle)
```

<a id="sym-859719"></a>

## FCinematicProductionCustomization::CustomizeChildren::__anon8fdeb62e0102

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyToolsEditor/Private/CinematicProductionCustomization.cpp, строка 51 · function

```
FText FCinematicProductionCustomization::CustomizeChildren::__anon8fdeb62e0102()
```

Лямбда AST · строки 51–55

```
50 Захват лямбды — [this, ChildPropertyHandle]
52 Объявляет — FString ProductionName;
53 Вызывает ChildPropertyHandle->GetValue(ProductionName)
54 Возвращает FText::FromString(ProductionName)
```

<a id="sym-859720"></a>

## FCinematicProductionCustomization::CustomizeChildren::__anon8fdeb62e0202

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyToolsEditor/Private/CinematicProductionCustomization.cpp, строка 57 · function

```
FCinematicProductionCustomization::CustomizeChildren::__anon8fdeb62e0202(const FText& InText, ETextCommit::Type InCommitType)
```

Лямбда AST · строки 57–60

```
56 Захват лямбды — [this, ChildPropertyHandle]
58 Объявляет — const FString NewProductionName = InText.ToString();
59 Вызывает ChildPropertyHandle->SetValue(NewProductionName)
```

<a id="sym-859721"></a>

## FCinematicProductionCustomization::MakeInstance

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyToolsEditor/Private/CinematicProductionCustomization.h, строка 13 · prototype

```
TSharedRef<IPropertyTypeCustomization> FCinematicProductionCustomization::MakeInstance()
```

[Разбор связанной реализации](symbols-0860.md#sym-859716)

<a id="sym-859722"></a>

## FCinematicProductionCustomization::CustomizeHeader

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyToolsEditor/Private/CinematicProductionCustomization.h, строка 16 · prototype

```
void FCinematicProductionCustomization::CustomizeHeader(TSharedRef<IPropertyHandle> PropertyHandle,FDetailWidgetRow & HeaderRow,IPropertyTypeCustomizationUtils & CustomizationUtils)
```

[Разбор связанной реализации](symbols-0860.md#sym-859717)

Комментарий исходника

```
Begin IDetailCustomization interface
```

<a id="sym-859723"></a>

## FCinematicProductionCustomization::CustomizeChildren

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyToolsEditor/Private/CinematicProductionCustomization.h, строка 17 · prototype

```
void FCinematicProductionCustomization::CustomizeChildren(TSharedRef<IPropertyHandle> PropertyHandle,IDetailChildrenBuilder & ChildBuilder,IPropertyTypeCustomizationUtils & CustomizationUtils)
```

[Разбор связанной реализации](symbols-0860.md#sym-859718)

<a id="sym-859724"></a>

## FLeadingZeroNumericTypeInterface::ToString

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyToolsEditor/Private/LeadingZeroNumericTypeInterface.cpp, строка 5 · function

```
FString FLeadingZeroNumericTypeInterface::ToString(const int32 & Value) const
```

AST · строки 5–12

```
7 Объявляет — const FNumberFormattingOptions NumberFormattingOptions = FNumberFormattingOptions() .SetUseGrouping(false) .SetMinimumIntegralDigits(MinimumIntegralDigits);
11 Возвращает FastDecimalFormat::NumberToString(Value, ExpressionParser::GetLocalizedNumberFormattingRules(), NumberFormattingOptions)
```

<a id="sym-859725"></a>

## FLeadingZeroNumericTypeInterface::FromString

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyToolsEditor/Private/LeadingZeroNumericTypeInterface.cpp, строка 14 · function

```
TOptional<int32> FLeadingZeroNumericTypeInterface::FromString(const FString & InString,const int32 & InExistingValue)
```

AST · строки 14–26

```
17 Объявляет — const TOptional<int32> Value = TDefaultNumericTypeInterface<int32>::FromString(InString, InExistingValue);
20 Если (Value.IsSet())
22   Записывает в MinimumIntegralDigits значение InString.Len()
25 Возвращает Value
```

<a id="sym-859726"></a>

## FLeadingZeroNumericTypeInterface::FLeadingZeroNumericTypeInterface

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyToolsEditor/Private/LeadingZeroNumericTypeInterface.h, строка 9 · prototype

```
FLeadingZeroNumericTypeInterface::FLeadingZeroNumericTypeInterface()
```

Явное объявление · строки 9–9

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-859727"></a>

## FLeadingZeroNumericTypeInterface::ToString

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyToolsEditor/Private/LeadingZeroNumericTypeInterface.h, строка 12 · prototype

```
FString FLeadingZeroNumericTypeInterface::ToString(const int32 & Value) const
```

[Разбор связанной реализации](symbols-0860.md#sym-859724)

Комментарий исходника

```
~ Begin INumericTypeInterface overrides
```

<a id="sym-859728"></a>

## FLeadingZeroNumericTypeInterface::FromString

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyToolsEditor/Private/LeadingZeroNumericTypeInterface.h, строка 13 · prototype

```
TOptional<int32> FLeadingZeroNumericTypeInterface::FromString(const FString & InString,const int32 & InExistingValue)
```

[Разбор связанной реализации](symbols-0860.md#sym-859725)

<a id="sym-859729"></a>

## DEFINE_LOG_CATEGORY_STATIC

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyToolsEditor/Private/ProductionExtensions.cpp, строка 7 · function

```
DEFINE_LOG_CATEGORY_STATIC(LogProductionExtensions,Log,All)
```

Границы Ctags с фрагментами · строки 7–20

```
11 Если (!DataScriptStruct.IsInBlueprint())
14   Вызывает ProductionExtensions.Add(&DataScriptStruct)
16 Иначе
18   Вызывает UE_LOGF(LogProductionExtensions, Warning, "Blueprint structs are not supported as Production Extended Data types.")
```

<a id="sym-859730"></a>

## FProductionExtensions::UnregisterProductionExtension

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyToolsEditor/Private/ProductionExtensions.cpp, строка 22 · function

```
void FProductionExtensions::UnregisterProductionExtension(const UScriptStruct & DataScriptStruct)
```

Передаёт управление ProductionExtensions.Remove с аргументами &DataScriptStruct. Сам вызов записан как отдельная инструкция.

AST · строки 22–25

```
24 Вызывает ProductionExtensions.Remove(&DataScriptStruct)
```

<a id="sym-859731"></a>

## FProductionExtensions::RegisterProductionWizardCustomization

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyToolsEditor/Private/ProductionExtensions.cpp, строка 27 · function

```
void FProductionExtensions::RegisterProductionWizardCustomization(const UScriptStruct & ForDataScriptStruct,FGetWidget MakeCustomWidget,TAttribute<FText> Label,TAttribute<FSlateIcon> Icon,bool bShowProductionSelection,bool bHideInWizard)
```

AST · строки 27–43

```
31 Если (!ProductionExtensions.Contains(&ForDataScriptStruct))
33   Завершает вызов без значения
36 Объявляет — FProductionWizardCustomizationParameters Customization;
37 Записывает в Customization.Label значение Label
38 Записывает в Customization.Icon значение Icon
39 Записывает в Customization.MakeCustomWidget значение MakeCustomWidget
40 Записывает в Customization.bShowProductionSelection значение bShowProductionSelection
41 Записывает в Customization.bHideInWizard значение bHideInWizard
42 Вызывает ProductionWizardCustomizations.Add(&ForDataScriptStruct, Customization)
```

<a id="sym-859732"></a>

## FProductionExtensions::UnregisterProductionWizardCustomization

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyToolsEditor/Private/ProductionExtensions.cpp, строка 45 · function

```
void FProductionExtensions::UnregisterProductionWizardCustomization(const UScriptStruct & ForDataScriptStruct)
```

Передаёт управление ProductionWizardCustomizations.Remove с аргументами &ForDataScriptStruct. Сам вызов записан как отдельная инструкция.

AST · строки 45–48

```
47 Вызывает ProductionWizardCustomizations.Remove(&ForDataScriptStruct)
```

<a id="sym-859733"></a>

## FProductionExtensions::RegisterProductionWizardUserSettings

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyToolsEditor/Private/ProductionExtensions.cpp, строка 50 · function

```
void FProductionExtensions::RegisterProductionWizardUserSettings(const FName Name,FGetWidget MakeCustomWidget,TAttribute<FText> Label,TAttribute<FSlateIcon> Icon)
```

AST · строки 50–57

```
52 Объявляет — FProductionWizardUserSettingsExtensionParameters Context;
53 Записывает в Context.Label значение Label.IsSet() ? Label.Get() : FText::FromString(Name.ToString())
54 Записывает в Context.MakeCustomWidget значение MakeCustomWidget
55 Записывает в Context.Icon значение Icon
56 Вызывает ProductionWizardExtendedUserSettings.Add(Name, Context)
```

<a id="sym-859734"></a>

## FProductionExtensions::UnregisterProductionWizardUserSettings

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyToolsEditor/Private/ProductionExtensions.cpp, строка 59 · function

```
void FProductionExtensions::UnregisterProductionWizardUserSettings(const FName Name)
```

Передаёт управление ProductionWizardExtendedUserSettings.Remove с аргументами Name. Сам вызов записан как отдельная инструкция.

AST · строки 59–62

```
61 Вызывает ProductionWizardExtendedUserSettings.Remove(Name)
```

<a id="sym-859735"></a>

## FProductionExtensions::RegisterProductionExtension

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyToolsEditor/Private/ProductionExtensions.h, строка 48 · prototype

```
void FProductionExtensions::RegisterProductionExtension(const UScriptStruct & DataScriptStruct)
```

Комментарий исходника

```
Register a new production extension struct type.
```

<a id="sym-859736"></a>

## FProductionExtensions::UnregisterProductionExtension

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyToolsEditor/Private/ProductionExtensions.h, строка 51 · prototype

```
void FProductionExtensions::UnregisterProductionExtension(const UScriptStruct & DataScriptStruct)
```

[Разбор связанной реализации](symbols-0860.md#sym-859730)

Комментарий исходника

```
Unregister a Production extension struct type.
```

<a id="sym-859737"></a>

## FProductionExtensions::RegisterProductionWizardCustomization

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyToolsEditor/Private/ProductionExtensions.h, строка 57 · prototype

```
void FProductionExtensions::RegisterProductionWizardCustomization(const UScriptStruct & ForDataScriptStruct,FGetWidget MakeCustomWidget,TAttribute<FText> Label=TAttribute<FText> (),TAttribute<FSlateIcon> Icon=TAttribute<FSlateIcon> (),bool bShowProductionSelection=true,bool bHideInWizard=false)
```

[Разбор связанной реализации](symbols-0860.md#sym-859731)

Комментарий исходника

```
Register a customization for the Production Wizard for the given extended data struct type.
The extended data struct type must already have been registered as a Production extension using RegisterProductionExtension.
```

<a id="sym-859738"></a>

## FProductionExtensions::UnregisterProductionWizardCustomization

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyToolsEditor/Private/ProductionExtensions.h, строка 62 · prototype

```
void FProductionExtensions::UnregisterProductionWizardCustomization(const UScriptStruct & ForDataScriptStruct)
```

[Разбор связанной реализации](symbols-0860.md#sym-859732)

Комментарий исходника

```
Unregister the registered customization for the given extended data struct type.
```

<a id="sym-859739"></a>

## FProductionExtensions::RegisterProductionWizardUserSettings

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyToolsEditor/Private/ProductionExtensions.h, строка 65 · prototype

```
void FProductionExtensions::RegisterProductionWizardUserSettings(const FName Name,FGetWidget MakeCustomWidget,TAttribute<FText> Label=TAttribute<FText> (),TAttribute<FSlateIcon> Icon=TAttribute<FSlateIcon> ())
```

[Разбор связанной реализации](symbols-0860.md#sym-859733)

Комментарий исходника

```
Register a custom User Setting tab to show in the Production wizard by providing a callback to create the SWidget to show.
```

<a id="sym-859740"></a>

## FProductionExtensions::UnregisterProductionWizardUserSettings

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyToolsEditor/Private/ProductionExtensions.h, строка 69 · prototype

```
void FProductionExtensions::UnregisterProductionWizardUserSettings(const FName Name)
```

[Разбор связанной реализации](symbols-0860.md#sym-859734)

Комментарий исходника

```
Unregister the custom User Settings tab from the Production Wizard with the given name.
```

<a id="sym-859741"></a>

## FProductionExtensions::GetProductionExtensions

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyToolsEditor/Private/ProductionExtensions.h, строка 72 · function

```
const TSet<const UScriptStruct * > & FProductionExtensions::GetProductionExtensions() const
```

Границы Ctags · строки 72–72

```
72 Возвращает ProductionExtensions
```

<a id="sym-859742"></a>

## FProductionExtensions::GetProductionWizardCustomizations

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyToolsEditor/Private/ProductionExtensions.h, строка 75 · function

```
const TMap<const UScriptStruct *,FProductionWizardCustomizationParameters> & FProductionExtensions::GetProductionWizardCustomizations() const
```

Границы Ctags · строки 75–75

```
75 Возвращает ProductionWizardCustomizations
```

<a id="sym-859743"></a>

## FProductionExtensions::GetProductionWizardUserSettingsExtensions

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyToolsEditor/Private/ProductionExtensions.h, строка 78 · function

```
const TMap<FName,FProductionWizardUserSettingsExtensionParameters> & FProductionExtensions::GetProductionWizardUserSettingsExtensions() const
```

Границы Ctags · строки 78–78

```
78 Возвращает ProductionWizardExtendedUserSettings
```

<a id="sym-859744"></a>

## UProductionFunctionLibrary::GetProductionSettings

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyToolsEditor/Private/ProductionFunctionLibrary.cpp, строка 7 · function

```
UProductionSettings * UProductionFunctionLibrary::GetProductionSettings()
```

AST · строки 7–10

```
9 Возвращает GetMutableDefault<UProductionSettings>()
```

<a id="sym-859745"></a>

## UProductionFunctionLibrary::GetAllProductions

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyToolsEditor/Private/ProductionFunctionLibrary.cpp, строка 12 · function

```
TArray<FCinematicProduction> UProductionFunctionLibrary::GetAllProductions()
```

AST · строки 12–16

```
14 Объявляет — const UProductionSettings* const ProductionSettings = GetDefault<UProductionSettings>();
15 Возвращает ProductionSettings->GetProductions()
```

<a id="sym-859746"></a>

## UProductionFunctionLibrary::GetProduction

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyToolsEditor/Private/ProductionFunctionLibrary.cpp, строка 18 · function

```
bool UProductionFunctionLibrary::GetProduction(FGuid ProductionID,FCinematicProduction & Production)
```

AST · строки 18–30

```
20 Объявляет — const UProductionSettings* const ProductionSettings = GetDefault<UProductionSettings>();
21 Объявляет — TOptional<const FCinematicProduction> FoundProduction = ProductionSettings->GetProduction(ProductionID);
22 Если (FoundProduction.IsSet())
24   Записывает в Production значение FoundProduction.GetValue()
25   Возвращает true
28 Вызывает Production.ProductionID.Invalidate()
29 Возвращает false
```

<a id="sym-859747"></a>

## UProductionFunctionLibrary::GetActiveProduction

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyToolsEditor/Private/ProductionFunctionLibrary.cpp, строка 32 · function

```
bool UProductionFunctionLibrary::GetActiveProduction(FCinematicProduction & Production)
```

AST · строки 32–44

```
34 Объявляет — const UProductionSettings* const ProductionSettings = GetDefault<UProductionSettings>();
35 Объявляет — TOptional<const FCinematicProduction> FoundProduction = ProductionSettings->GetActiveProduction();
36 Если (FoundProduction.IsSet())
38   Записывает в Production значение FoundProduction.GetValue()
39   Возвращает true
42 Вызывает Production.ProductionID.Invalidate()
43 Возвращает false
```

<a id="sym-859748"></a>

## UProductionFunctionLibrary::SetActiveProduction

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyToolsEditor/Private/ProductionFunctionLibrary.cpp, строка 46 · function

```
void UProductionFunctionLibrary::SetActiveProduction(FCinematicProduction Production)
```

AST · строки 46–50

```
48 Объявляет — UProductionSettings* ProductionSettings = GetMutableDefault<UProductionSettings>();
49 Вызывает ProductionSettings->SetActiveProduction(Production.ProductionID)
```

<a id="sym-859749"></a>

## UProductionFunctionLibrary::SetActiveProductionByID

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyToolsEditor/Private/ProductionFunctionLibrary.cpp, строка 52 · function

```
void UProductionFunctionLibrary::SetActiveProductionByID(FGuid ProductionID)
```

AST · строки 52–56

```
54 Объявляет — UProductionSettings* ProductionSettings = GetMutableDefault<UProductionSettings>();
55 Вызывает ProductionSettings->SetActiveProduction(ProductionID)
```

<a id="sym-859750"></a>

## UProductionFunctionLibrary::ClearActiveProduction

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyToolsEditor/Private/ProductionFunctionLibrary.cpp, строка 58 · function

```
void UProductionFunctionLibrary::ClearActiveProduction()
```

AST · строки 58–62

```
60 Объявляет — UProductionSettings* ProductionSettings = GetMutableDefault<UProductionSettings>();
61 Вызывает ProductionSettings->SetActiveProduction(FGuid())
```

<a id="sym-859751"></a>

## UProductionFunctionLibrary::IsActiveProduction

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyToolsEditor/Private/ProductionFunctionLibrary.cpp, строка 64 · function

```
bool UProductionFunctionLibrary::IsActiveProduction(FGuid ProductionID)
```

AST · строки 64–68

```
66 Объявляет — const UProductionSettings* const ProductionSettings = GetDefault<UProductionSettings>();
67 Возвращает ProductionSettings->IsActiveProduction(ProductionID)
```

<a id="sym-859752"></a>

## UProductionFunctionLibrary::AddProduction

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyToolsEditor/Private/ProductionFunctionLibrary.cpp, строка 70 · function

```
void UProductionFunctionLibrary::AddProduction(FCinematicProduction Production)
```

AST · строки 70–74

```
72 Объявляет — UProductionSettings* ProductionSettings = GetMutableDefault<UProductionSettings>();
73 Вызывает ProductionSettings->AddProduction(Production)
```

<a id="sym-859753"></a>

## UProductionFunctionLibrary::DeleteProduction

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyToolsEditor/Private/ProductionFunctionLibrary.cpp, строка 76 · function

```
void UProductionFunctionLibrary::DeleteProduction(FGuid ProductionID)
```

AST · строки 76–80

```
78 Объявляет — UProductionSettings* ProductionSettings = GetMutableDefault<UProductionSettings>();
79 Вызывает ProductionSettings->DeleteProduction(ProductionID)
```

<a id="sym-859754"></a>

## UProductionFunctionLibrary::RenameProduction

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyToolsEditor/Private/ProductionFunctionLibrary.cpp, строка 82 · function

```
void UProductionFunctionLibrary::RenameProduction(FGuid ProductionID,FString NewName)
```

AST · строки 82–86

```
84 Объявляет — UProductionSettings* ProductionSettings = GetMutableDefault<UProductionSettings>();
85 Вызывает ProductionSettings->RenameProduction(ProductionID, NewName)
```

<a id="sym-859755"></a>

## UProductionFunctionLibrary::GetProductionExtendedData

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyToolsEditor/Private/ProductionFunctionLibrary.cpp, строка 88 · function

```
bool UProductionFunctionLibrary::GetProductionExtendedData(FGuid ProductionID,const UScriptStruct * DataStruct,FInstancedStruct & OutData)
```

AST · строки 88–103

```
90 Если (DataStruct == nullptr)
92   Возвращает false
95 Объявляет — const UProductionSettings* ProductionSettings = GetDefault<UProductionSettings>();
96 Если (FConstStructView FoundStruct = ProductionSettings->GetProductionExtendedData(ProductionID, *DataStruct); FoundStruct.IsValid())
98   Вызывает OutData.InitializeAs(DataStruct, FoundStruct.GetMemory())
99   Возвращает true
102 Возвращает false
```

<a id="sym-859756"></a>

## UProductionFunctionLibrary::SetProductionExtendedData

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyToolsEditor/Private/ProductionFunctionLibrary.cpp, строка 105 · function

```
bool UProductionFunctionLibrary::SetProductionExtendedData(FGuid ProductionID,const FInstancedStruct & Data)
```

AST · строки 105–109

```
107 Объявляет — UProductionSettings* ProductionSettings = GetMutableDefault<UProductionSettings>();
108 Возвращает ProductionSettings->SetProductionExtendedData(ProductionID, Data)
```

<a id="sym-859757"></a>

## UProductionFunctionLibrary::CreateAssembly

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyToolsEditor/Private/ProductionFunctionLibrary.cpp, строка 111 · function

```
UCineAssembly * UProductionFunctionLibrary::CreateAssembly(UCineAssemblySchema * Schema,TSoftObjectPtr<UWorld> Level,TSoftObjectPtr<UCineAssembly> ParentAssembly,const TMap<FString,FString> & Metadata,const FString & Path,const FString & Name,bool bUseDefaultNameFromSchema)
```

AST · строки 111–115

```
113 Объявляет — const FString NameOverride = (Schema && bUseDefaultNameFromSchema) ? FString() : Name;
114 Возвращает UCineAssemblyEditorFunctionLibrary::CreateAssembly(Schema, Level, ParentAssembly, Metadata, Path, NameOverride)
```

<a id="sym-859758"></a>

## FCinematicProduction::FCinematicProduction

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyToolsEditor/Private/ProductionSettings.cpp, строка 34 · function

```
FCinematicProduction::FCinematicProduction()
```

AST · строки 34–50

```
35 Инициализирует — : ProductionName() , DefaultDisplayRate(FFrameRate(24, 1)) , DefaultStartFrame(0) , SubsequencePriority(ESubsequencePriority::BottomUp)
40 Если (!ProductionID.IsValid())
42   Записывает в ProductionID значение FGuid::NewGuid()
46 Если (GEngine && GEngine->IsInitialized())
48   Вызывает LoadAllExtendedData()
```

<a id="sym-859759"></a>

## FCinematicProduction::LoadExtendedData

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyToolsEditor/Private/ProductionSettings.cpp, строка 52 · function

```
FInstancedStruct * FCinematicProduction::LoadExtendedData(const UScriptStruct & ForStruct)
```

AST · строки 52–83

```
55 Объявляет — FCineAssemblyToolsEditorModule& CatEdModule = FModuleManager::Get().GetModuleChecked<FCineAssemblyToolsEditorModule>("CineAssemblyToolsEditor");
57 Если (!CatEdModule.GetProductionExtensions().GetProductionExtensions().Contains(&ForStruct))
59   Возвращает nullptr
63 Объявляет — FInstancedStruct* Data = nullptr;
64 Если (FString* ConfigData = ExtendedDataConfig.Find(ForStruct.GetPathName()))
66   Если (TOptional<FInstancedStruct*> ImportedData = ImportExtendedData(*ConfigData); ImportedData.IsSet())
68     Записывает в Data значение ImportedData.GetValue()
71 Иначе
73   Записывает в Data значение &AddUniqueExtendedData(ForStruct)
76 Если (Data != nullptr)
79   Вызывает ExportExtendedData(*Data)
82 Возвращает Data
```

<a id="sym-859760"></a>

## FCinematicProduction::FindOrLoadExtendedData

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyToolsEditor/Private/ProductionSettings.cpp, строка 85 · function

```
FInstancedStruct * FCinematicProduction::FindOrLoadExtendedData(const UScriptStruct & ForStruct)
```

AST · строки 85–93

```
87 Если (FInstancedStruct* Existing = ExtendedData.Find(ForStruct.GetPathName()))
89   Вызывает ExportExtendedData(ForStruct)
90   Возвращает Existing
92 Возвращает LoadExtendedData(ForStruct)
```

<a id="sym-859761"></a>

## FCinematicProduction::FindExtendedData

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyToolsEditor/Private/ProductionSettings.cpp, строка 95 · function

```
const FInstancedStruct * FCinematicProduction::FindExtendedData(const UScriptStruct & ForStruct) const
```

AST · строки 95–98

```
97 Возвращает ExtendedData.Find(ForStruct.GetPathName())
```

<a id="sym-859762"></a>

## FCinematicProduction::ExportExtendedData

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyToolsEditor/Private/ProductionSettings.cpp, строка 100 · function

```
void FCinematicProduction::ExportExtendedData(const UScriptStruct & ForData)
```

AST · строки 100–106

```
102 Если (FInstancedStruct* DataStruct = ExtendedData.Find(ForData.GetPathName()))
104   Вызывает ExportExtendedData(*DataStruct)
```

<a id="sym-859763"></a>

## FCinematicProduction::GetExtendedDataMemberName

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyToolsEditor/Private/ProductionSettings.cpp, строка 108 · function

```
const FName FCinematicProduction::GetExtendedDataMemberName()
```

Возвращает результат GET_MEMBER_NAME_CHECKED с аргументами FCinematicProduction, ExtendedData. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 108–111

```
110 Возвращает GET_MEMBER_NAME_CHECKED(FCinematicProduction, ExtendedData)
```

<a id="sym-859764"></a>

## FCinematicProduction::LoadAllExtendedData

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyToolsEditor/Private/ProductionSettings.cpp, строка 113 · function

```
void FCinematicProduction::LoadAllExtendedData()
```

AST · строки 113–125

```
115 Объявляет — FCineAssemblyToolsEditorModule& CatEdModule = FModuleManager::Get().GetModuleChecked<FCineAssemblyToolsEditorModule>("CineAssemblyToolsEditor");
117 Объявляет — FScopedModifyProductionExtendedData ModifyGuard(*this);
118 Перебор — for (const UScriptStruct* ExtendedDataType : CatEdModule.GetProductionExtensions().GetProductionExtensions())
120   Если (ExtendedDataType != nullptr)
122     Вызывает LoadExtendedData(*ExtendedDataType)
```

<a id="sym-859765"></a>

## FCinematicProduction::ImportExtendedData

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyToolsEditor/Private/ProductionSettings.cpp, строка 127 · function

```
TOptional<FInstancedStruct * > FCinematicProduction::ImportExtendedData(const FString & ImportText)
```

AST · строки 127–140

```
129 Объявляет — FInstancedStruct NewStruct;
130 Объявляет — const TCHAR* Buffer = *ImportText;
132 Объявляет — FOutputDeviceNull SilenceErrors;
133 Вызывает NewStruct.ImportTextItem(Buffer, PPF_None, nullptr, &SilenceErrors)
135 Если (NewStruct.IsValid())
137   Возвращает TOptional<FInstancedStruct*>(&ExtendedData.Add(NewStruct.GetScriptStruct()->GetPathName(), NewStruct))
139 Возвращает TOptional<FInstancedStruct*>()
```

<a id="sym-859766"></a>

## FCinematicProduction::ExportExtendedData

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyToolsEditor/Private/ProductionSettings.cpp, строка 142 · function

```
void FCinematicProduction::ExportExtendedData(const FInstancedStruct & InData)
```

AST · строки 142–157

```
144 Объявляет — const FSoftObjectPath ObjectPath = InData.GetScriptStruct()->GetPathName();
145 Если (FString* ExistingConfig = ExtendedDataConfig.Find(ObjectPath))
147   Вызывает ExistingConfig->Empty()
148   Вызывает InData.ExportTextItem(*ExistingConfig, InData, nullptr, PPF_None, nullptr)
150 Иначе
152   Объявляет — FString NewData;
153   Вызывает InData.ExportTextItem(NewData, InData, nullptr, PPF_None, nullptr)
154   Вызывает ExtendedDataConfig.Add(ObjectPath, NewData)
156 Вызывает NotifyExtendedDataExported(InData.GetScriptStruct())
```

<a id="sym-859767"></a>

## FCinematicProduction::AddUniqueExtendedData

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyToolsEditor/Private/ProductionSettings.cpp, строка 159 · function

```
FInstancedStruct & FCinematicProduction::AddUniqueExtendedData(const UScriptStruct & ScriptStruct)
```

Границы Ctags · строки 159–169

```
161 Если (FInstancedStruct* Existing = ExtendedData.Find(ScriptStruct.GetPathName()))
163   Возвращает *Existing
166 Объявляет — FInstancedStruct Data;
167 Вызывает Data.InitializeAs(&ScriptStruct)
168 Возвращает ExtendedData.Add(ScriptStruct.GetPathName(), Data)
```

<a id="sym-859768"></a>

## FCinematicProduction::NotifyExtendedDataExported

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyToolsEditor/Private/ProductionSettings.cpp, строка 171 · function

```
void FCinematicProduction::NotifyExtendedDataExported(const UScriptStruct * ExportedStruct)
```

AST · строки 171–177

```
173 Если (!bBlockNotifyExtendedDataExported)
175   Вызывает ExtendedDataExported.Broadcast(*this, ExportedStruct)
```

<a id="sym-859769"></a>

## UProductionSettings::GetContainerName

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyToolsEditor/Private/ProductionSettings.cpp, строка 179 · function

```
FName UProductionSettings::GetContainerName() const
```

Возвращает результат TEXT с аргументами "Project". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 179–182

```
181 Возвращает TEXT("Project")
```

<a id="sym-859770"></a>

## UProductionSettings::GetCategoryName

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyToolsEditor/Private/ProductionSettings.cpp, строка 184 · function

```
FName UProductionSettings::GetCategoryName() const
```

Возвращает результат TEXT с аргументами "Plugins". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 184–187

```
186 Возвращает TEXT("Plugins")
```

<a id="sym-859771"></a>

## UProductionSettings::GetSectionName

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyToolsEditor/Private/ProductionSettings.cpp, строка 189 · function

```
FName UProductionSettings::GetSectionName() const
```

Возвращает результат TEXT с аргументами "Production Settings". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 189–192

```
191 Возвращает TEXT("Production Settings")
```

<a id="sym-859772"></a>

## UProductionSettings::PostInitProperties

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyToolsEditor/Private/ProductionSettings.cpp, строка 194 · function

```
void UProductionSettings::PostInitProperties()
```

AST · строки 194–234

```
196 Вызывает Super::PostInitProperties()
198 Вызывает CacheProjectDefaults()
201 Объявляет — const ULevelSequenceProjectSettings* const LevelSequenceSettings = GetMutableDefault<ULevelSequenceProjectSettings>();
202 Объявляет — FProperty* DefaultDisplayRateProperty = LevelSequenceSettings->GetClass()->FindPropertyByName(GET_MEMBER_NAME_CHECKED(ULevelSequenceProjectSettings, DefaultDisplayRate));
203 Записывает в OriginalDefaultDisplayRateTooltip значение DefaultDisplayRateProperty->GetMetaData(TEXT("ToolTip"))
205 Объявляет — const UMovieSceneToolsProjectSettings* const MovieSceneToolsSettings = GetDefault<UMovieSceneToolsProjectSettings>();
206 Объявляет — FProperty* DefaultStartTimeProperty = MovieSceneToolsSettings->GetClass()->FindPropertyByName(GET_MEMBER_NAME_CHECKED(UMovieSceneToolsProjectSettings, DefaultStartTime));
207 Записывает в OriginalDefaultStartTimeTooltip значение DefaultStartTimeProperty->GetMetaData(TEXT("ToolTip"))
210 Объявляет — const FString ConfigSection = UProductionSettings::StaticClass()->GetPathName();
211 Объявляет — const FString PropertyName = GET_MEMBER_NAME_CHECKED(UProductionSettings, ActiveProductionName).ToString();
213 Объявляет — FString LoadedProductionName;
214 Если (GConfig->GetString(*ConfigSection, *PropertyName, LoadedProductionName, GEditorPerProjectIni))
216   Записывает в ActiveProductionName значение LoadedProductionName
218 Иначе
220   Записывает в ActiveProductionName значение FString(TEXT(""))
224 Объявляет — const FCinematicProduction* ActiveProduction = Algo::FindBy(Productions, ActiveProductionName, &FCinematicProduction::ProductionName);
225 Записывает в ActiveProductionID значение ActiveProduction ? ActiveProduction->ProductionID : FGuid()
228 Если (ActiveProductionID.IsValid())
230   Вызывает ApplyProjectOverrides()
233 Вызывает FCoreDelegates::GetOnPostEngineInit().AddUObject(this, &UProductionSettings::OnPostEngineInit)
```

<a id="sym-859773"></a>

## UProductionSettings::OnPostEngineInit

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyToolsEditor/Private/ProductionSettings.cpp, строка 236 · function

```
void UProductionSettings::OnPostEngineInit()
```

AST · строки 236–246

```
239 Объявляет — UNamingTokensEngineSubsystem* NamingTokensSubsystem = GEngine->GetEngineSubsystem<UNamingTokensEngineSubsystem>();
240 Вызывает NamingTokensSubsystem->RegisterNamespaceFilter("CinematicProductionSettings", FFilterNamespace::CreateUObject(this, &UProductionSettings::FilterNamingTokenNamespaces))
243 Вызывает ReloadProductionsExtendedData()
244 Вызывает BindToProductions()
245 Вызывает ProductionListChangedDelegate.AddLambda([this]() { BindToProductions(); })
```

<a id="sym-859774"></a>

## UProductionSettings::OnPostEngineInit::__anon860ae0390102

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyToolsEditor/Private/ProductionSettings.cpp, строка 245 · function

```
UProductionSettings::OnPostEngineInit::__anon860ae0390102()
```

Лямбда AST · строки 245–245

```
245 Захват лямбды — [this]
245 Вызывает BindToProductions()
```

<a id="sym-859775"></a>

## UProductionSettings::CacheProjectDefaults

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyToolsEditor/Private/ProductionSettings.cpp, строка 248 · function

```
void UProductionSettings::CacheProjectDefaults()
```

AST · строки 248–256

```
251 Объявляет — const ULevelSequenceProjectSettings* const LevelSequenceSettings = GetMutableDefault<ULevelSequenceProjectSettings>();
252 Записывает в ProjectDefaultDisplayRate значение LevelSequenceSettings->DefaultDisplayRate
254 Объявляет — const UMovieSceneToolsProjectSettings* const MovieSceneToolsSettings = GetDefault<UMovieSceneToolsProjectSettings>();
255 Записывает в ProjectDefaultStartTime значение MovieSceneToolsSettings->DefaultStartTime
```

<a id="sym-859776"></a>

## UProductionSettings::GetMutableProductionExtendedData

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyToolsEditor/Private/ProductionSettings.cpp, строка 258 · function

```
FStructView UProductionSettings::GetMutableProductionExtendedData(FGuid ProductionID,const UScriptStruct & DataStruct)
```

AST · строки 258–269

```
260 Объявляет — FStructView Result;
261 Если (FCinematicProduction* Production = Algo::FindBy(Productions, ProductionID, &FCinematicProduction::ProductionID))
263   Если (FInstancedStruct* Found = Production->FindOrLoadExtendedData(DataStruct))
265     Записывает в Result значение *Found
268 Возвращает Result
```

<a id="sym-859777"></a>

## UProductionSettings::GetProductionExtendedData

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyToolsEditor/Private/ProductionSettings.cpp, строка 271 · function

```
FConstStructView UProductionSettings::GetProductionExtendedData(FGuid ProductionID,const UScriptStruct & DataStruct) const
```

AST · строки 271–282

```
273 Объявляет — FConstStructView Result;
274 Если (const FCinematicProduction* Production = Algo::FindBy(Productions, ProductionID, &FCinematicProduction::ProductionID))
276   Если (const FInstancedStruct* Found = Production->FindExtendedData(DataStruct))
278     Записывает в Result значение *Found
281 Возвращает Result
```

<a id="sym-859778"></a>

## UProductionSettings::SetProductionExtendedData

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyToolsEditor/Private/ProductionSettings.cpp, строка 284 · function

```
bool UProductionSettings::SetProductionExtendedData(FGuid ProductionID,const FConstStructView & DataStructView)
```

AST · строки 284–302

```
286 Если (!DataStructView.IsValid())
288   Возвращает false
291 Если (FCinematicProduction* Production = Algo::FindBy(Productions, ProductionID, &FCinematicProduction::ProductionID))
293   Если (FInstancedStruct* Found = Production->FindOrLoadExtendedData(*DataStructView.GetScriptStruct()))
295     Объявляет — FScopedModifyProductionExtendedData ScopedModify(*Production, *DataStructView.GetScriptStruct());
296     Записывает в *Found значение DataStructView
297     Возвращает true
301 Возвращает false
```

<a id="sym-859779"></a>

## UProductionSettings::ModifyProductionExtendedData

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyToolsEditor/Private/ProductionSettings.cpp, строка 304 · function

```
FScopedModifyProductionExtendedData UProductionSettings::ModifyProductionExtendedData(FGuid ProductionID)
```

AST · строки 304–311

```
306 Если (FCinematicProduction* Production = Algo::FindBy(Productions, ProductionID, &FCinematicProduction::ProductionID))
308   Возвращает FScopedModifyProductionExtendedData(*Production)
310 Возвращает FScopedModifyProductionExtendedData()
```

<a id="sym-859780"></a>

## UProductionSettings::ModifyProductionExtendedData

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyToolsEditor/Private/ProductionSettings.cpp, строка 313 · function

```
FScopedModifyProductionExtendedData UProductionSettings::ModifyProductionExtendedData(FGuid ProductionID,const UScriptStruct & ForStruct)
```

AST · строки 313–320

```
315 Если (FCinematicProduction* Production = Algo::FindBy(Productions, ProductionID, &FCinematicProduction::ProductionID))
317   Возвращает FScopedModifyProductionExtendedData(*Production, ForStruct)
319 Возвращает FScopedModifyProductionExtendedData()
```

<a id="sym-859781"></a>

## UProductionSettings::GetProductionsPropertyMemberName

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyToolsEditor/Private/ProductionSettings.cpp, строка 322 · function

```
FName UProductionSettings::GetProductionsPropertyMemberName()
```

Возвращает результат GET_MEMBER_NAME_CHECKED с аргументами UProductionSettings, Productions. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 322–325

```
324 Возвращает GET_MEMBER_NAME_CHECKED(UProductionSettings, Productions)
```

<a id="sym-859782"></a>

## UProductionSettings::ApplyProjectOverrides

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyToolsEditor/Private/ProductionSettings.cpp, строка 327 · function

```
void UProductionSettings::ApplyProjectOverrides()
```

AST · строки 327–360

```
331 Объявляет — ULevelSequenceProjectSettings* LevelSequenceSettings = GetMutableDefault<ULevelSequenceProjectSettings>();
332 Объявляет — FProperty* DefaultDisplayRateProperty = LevelSequenceSettings->GetClass()->FindPropertyByName(GET_MEMBER_NAME_CHECKED(ULevelSequenceProjectSettings, DefaultDisplayRate));
334 Объявляет — UMovieSceneToolsProjectSettings* MovieSceneToolsSettings = GetMutableDefault<UMovieSceneToolsProjectSettings>();
335 Объявляет — FProperty* DefaultStartTimeProperty = MovieSceneToolsSettings->GetClass()->FindPropertyByName(GET_MEMBER_NAME_CHECKED(UMovieSceneToolsProjectSettings, DefaultStartTime));
337 Если (ActiveProductionID.IsValid())
339   Вызывает DefaultDisplayRateProperty->SetPropertyFlags(EPropertyFlags::CPF_EditConst)
340   Вызывает DefaultStartTimeProperty->SetPropertyFlags(EPropertyFlags::CPF_EditConst)
342   Объявляет — const FText ToolTipAddition = LOCTEXT("ToolTipAddition", "This property is being driven by the active production. To edit this value, change the production settings or set a different active production.");
344   Вызывает DefaultDisplayRateProperty->SetMetaData(TEXT("ToolTip"), *FString::Printf(TEXT("%s\n\n%s"), *OriginalDefaultDisplayRateTooltip, *ToolTipAddition.ToString()))
345   Вызывает DefaultStartTimeProperty->SetMetaData(TEXT("ToolTip"), *FString::Printf(TEXT("%s\n\n%s"), *OriginalDefaultStartTimeTooltip, *ToolTipAddition.ToString()))
347 Иначе
349   Вызывает DefaultDisplayRateProperty->ClearPropertyFlags(EPropertyFlags::CPF_EditConst)
350   Вызывает DefaultStartTimeProperty->ClearPropertyFlags(EPropertyFlags::CPF_EditConst)
352   Вызывает DefaultDisplayRateProperty->SetMetaData(TEXT("ToolTip"), *OriginalDefaultDisplayRateTooltip)
353   Вызывает DefaultStartTimeProperty->SetMetaData(TEXT("ToolTip"), *OriginalDefaultStartTimeTooltip)
356 Вызывает OverrideDefaultDisplayRate()
357 Вызывает OverrideDefaultStartTime()
358 Вызывает OverrideSubsequenceHierarchicalBias()
359 Вызывает OverrideDefaultAssetNames()
```

<a id="sym-859783"></a>

## UProductionSettings::OverrideDefaultDisplayRate

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyToolsEditor/Private/ProductionSettings.cpp, строка 362 · function

```
void UProductionSettings::OverrideDefaultDisplayRate()
```

AST · строки 362–383

```
366 Объявляет — ULevelSequenceProjectSettings* LevelSequenceSettings = GetMutableDefault<ULevelSequenceProjectSettings>();
368 Если (const FCinematicProduction* ActiveProduction = GetActiveProductionPtr())
370   Объявляет — const FText FrameRateText = ActiveProduction->DefaultDisplayRate.ToPrettyText();
371   Записывает в LevelSequenceSettings->DefaultDisplayRate значение FrameRateText.ToString()
373 Иначе
375   Записывает в LevelSequenceSettings->DefaultDisplayRate значение ProjectDefaultDisplayRate
379 Если (IConsoleVariable* ConsoleVariable = IConsoleManager::Get().FindConsoleVariable(TEXT("LevelSequence.DefaultDisplayRate")))
381   Вызывает ConsoleVariable->Set(*LevelSequenceSettings->DefaultDisplayRate, ECVF_SetByProjectSetting)
```

<a id="sym-859784"></a>

## UProductionSettings::OverrideDefaultStartTime

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyToolsEditor/Private/ProductionSettings.cpp, строка 385 · function

```
void UProductionSettings::OverrideDefaultStartTime()
```

AST · строки 385–399

```
389 Объявляет — UMovieSceneToolsProjectSettings* MovieSceneToolsSettings = GetMutableDefault<UMovieSceneToolsProjectSettings>();
391 Если (const FCinematicProduction* ActiveProduction = GetActiveProductionPtr())
393   Записывает в MovieSceneToolsSettings->DefaultStartTime значение ActiveProduction->DefaultDisplayRate.AsSeconds(FFrameNumber(ActiveProduction->DefaultStartFrame))
395 Иначе
397   Записывает в MovieSceneToolsSettings->DefaultStartTime значение ProjectDefaultStartTime
```

<a id="sym-859785"></a>

## UProductionSettings::OverrideSubsequenceHierarchicalBias

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyToolsEditor/Private/ProductionSettings.cpp, строка 401 · function

```
void UProductionSettings::OverrideSubsequenceHierarchicalBias()
```

AST · строки 401–420

```
403 Если (const FCinematicProduction* ActiveProduction = GetActiveProductionPtr())
405   Объявляет — using namespace UE::CineAssemblyTools::ProductionSettings::Private;
406   Объявляет — const int32 HierarchicalBiasValue = (ActiveProduction->SubsequencePriority == ESubsequencePriority::TopDown) ? TopDownHBiasValue : BottomUpHBiasValue;
409   Объявляет — const FString SubSectionClassPath = UMovieSceneSubSection::StaticClass()->GetPathName();
410   Объявляет — const FString ParametersPropertyName = GET_MEMBER_NAME_CHECKED(UMovieSceneSubSection, Parameters).ToString();
411   Объявляет — const FString HBiasPropertyName = GET_MEMBER_NAME_CHECKED(FMovieSceneSectionParameters, HierarchicalBias).ToString();
413   Вызывает GConfig->SetString(*SubSectionClassPath, *ParametersPropertyName, *FString::Printf(TEXT("(%s=%d)"), *HBiasPropertyName, HierarchicalBiasValue), GEditorPerProjectIni)
414   Вызывает GConfig->Flush(false, GEditorPerProjectIni)
417   Объявляет — UMovieSceneSubSection* SubSectionCDO = GetMutableDefault<UMovieSceneSubSection>();
418   Вызывает SubSectionCDO->ReloadConfig()
```

<a id="sym-859786"></a>

## UProductionSettings::OverrideDefaultAssetNames

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyToolsEditor/Private/ProductionSettings.cpp, строка 422 · function

```
void UProductionSettings::OverrideDefaultAssetNames()
```

AST · строки 422–437

```
425 Если (const FCinematicProduction* ActiveProduction = GetActiveProductionPtr())
427   Объявляет — IAssetTools& AssetTools = FModuleManager::GetModuleChecked<FAssetToolsModule>("AssetTools").Get();
428   Перебор — for (const TPair<TObjectPtr<const UClass>, FString>& Naming : ActiveProduction->DefaultAssetNames)
430     Если (Naming.Key)
432       Вызывает AssetTools.RegisterDefaultAssetNameForClass(Naming.Key, Naming.Value)
433       Вызывает RegisteredAssetNameClasses.Add(Naming.Key)
```

<a id="sym-859787"></a>

## UProductionSettings::PostEditChangeProperty

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyToolsEditor/Private/ProductionSettings.cpp, строка 439 · function

```
void UProductionSettings::PostEditChangeProperty(struct FPropertyChangedEvent & PropertyChangedEvent)
```

AST · строки 439–489

```
441 Вызывает Super::PostEditChangeProperty(PropertyChangedEvent)
443 Объявляет — const FName PropertyName = PropertyChangedEvent.GetPropertyName();
445 Если (PropertyName == GET_MEMBER_NAME_CHECKED(UProductionSettings, Productions))
447   Если (PropertyChangedEvent.ChangeType == EPropertyChangeType::ArrayAdd)
450     Объявляет — const int32 ArrayIndex = PropertyChangedEvent.GetArrayIndex(PropertyChangedEvent.MemberProperty->GetFName().ToString());
451     Записывает в Productions[ArrayIndex].ProductionName значение GetUniqueProductionName()
452     Вызывает OnProductionCreatedDynamic.Broadcast(Productions[ArrayIndex])
454   Иначе
459     Объявляет — const FCinematicProduction* StillActiveProduction = Algo::FindBy(Productions, ActiveProductionName, &FCinematicProduction::ProductionName);
460     Объявляет — const FGuid NewActiveProductionID = StillActiveProduction ? StillActiveProduction->ProductionID : FGuid();
462     Если (NewActiveProductionID != ActiveProductionID)
464       Вызывает SetActiveProduction(NewActiveProductionID)
468   Вызывает ProductionListChangedDelegate.Broadcast()
470 Иначе
470   Если (PropertyName == GET_MEMBER_NAME_CHECKED(FCinematicProduction, ProductionName))
474     Вызывает SetActiveProductionName()
476   Иначе
476     Если (PropertyName == GET_MEMBER_NAME_CHECKED(FCinematicProduction, DefaultDisplayRate))
478       Вызывает OverrideDefaultDisplayRate()
479       Вызывает OverrideDefaultStartTime()
481     Иначе
481       Если (PropertyName == GET_MEMBER_NAME_CHECKED(FCinematicProduction, DefaultStartFrame))
483         Вызывает OverrideDefaultStartTime()
485       Иначе
485         Если (PropertyName == GET_MEMBER_NAME_CHECKED(FCinematicProduction, SubsequencePriority))
487           Вызывает OverrideSubsequenceHierarchicalBias()
```

<a id="sym-859788"></a>

## UProductionSettings::PostEditChangeChainProperty

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyToolsEditor/Private/ProductionSettings.cpp, строка 491 · function

```
void UProductionSettings::PostEditChangeChainProperty(FPropertyChangedChainEvent & PropertyChangedEvent)
```

AST · строки 491–505

```
493 Вызывает Super::PostEditChangeChainProperty(PropertyChangedEvent)
495 Если (TDoubleLinkedList<FProperty*>::TDoubleLinkedListNode* HeadNode = PropertyChangedEvent.PropertyChain.GetHead(); HeadNode != nullptr && HeadNode->GetValue() != nullptr)
500   Если (HeadNode->GetValue()->GetFName() == GET_MEMBER_NAME_CHECKED(UProductionSettings, Productions))
502     Вызывает HandleProductionsChangeChainProperty(*HeadNode, PropertyChangedEvent)
```

<a id="sym-859789"></a>

## UProductionSettings::PostReloadConfig

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyToolsEditor/Private/ProductionSettings.cpp, строка 507 · function

```
void UProductionSettings::PostReloadConfig(FProperty * PropertyThatWasLoaded)
```

AST · строки 507–512

```
509 Вызывает Super::PostReloadConfig(PropertyThatWasLoaded)
511 Вызывает ReloadProductionsExtendedData()
```

<a id="sym-859790"></a>

## UProductionSettings::PostEditUndo

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyToolsEditor/Private/ProductionSettings.cpp, строка 514 · function

```
void UProductionSettings::PostEditUndo()
```

AST · строки 514–520

```
516 Вызывает Super::PostEditUndo()
518 Вызывает BindToProductions()
519 Вызывает ReloadProductionsExtendedData()
```

<a id="sym-859791"></a>

## UProductionSettings::IsValidProductionName

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyToolsEditor/Private/ProductionSettings.cpp, строка 522 · function

```
bool UProductionSettings::IsValidProductionName(const FString & ProductionName) const
```

AST · строки 522–525

```
524 Возвращает ProductionName.Len() <= ProductionNameMaxLength
```

<a id="sym-859792"></a>

## UProductionSettings::AddProduction

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyToolsEditor/Private/ProductionSettings.cpp, строка 527 · function

```
void UProductionSettings::AddProduction()
```

AST · строки 527–532

```
529 Объявляет — FCinematicProduction NewProduction;
530 Записывает в NewProduction.ProductionName значение GetUniqueProductionName()
531 Вызывает AddProduction(NewProduction)
```

<a id="sym-859793"></a>

## UProductionSettings::AddProduction

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyToolsEditor/Private/ProductionSettings.cpp, строка 534 · function

```
void UProductionSettings::AddProduction(const FCinematicProduction & ProductionToAdd)
```

AST · строки 534–555

```
536 Если (!IsValidProductionName(ProductionToAdd.ProductionName))
538   Вызывает UE_LOGF(LogProductionSettings, Error, "Failed to add Production named %ls because the name is too long. The maximum production name length is %d", *ProductionToAdd.ProductionName, ProductionNameMaxLength)
539   Завершает вызов без значения
542 Вызывает Productions.Add(ProductionToAdd)
544 Если (Productions.Num() == 1)
546   Вызывает SetActiveProduction(ProductionToAdd.ProductionID)
549 Вызывает UpdateConfig()
551 Вызывает UE::CineAssemblyToolsAnalytics::RecordEvent_CreateProduction()
553 Вызывает ProductionListChangedDelegate.Broadcast()
554 Вызывает OnProductionCreatedDynamic.Broadcast(ProductionToAdd)
```

<a id="sym-859794"></a>

## UProductionSettings::DuplicateProduction

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyToolsEditor/Private/ProductionSettings.cpp, строка 557 · function

```
void UProductionSettings::DuplicateProduction(FGuid ProductionID)
```

AST · строки 557–580

```
559 Если (const FCinematicProduction* ProductionToCopy = Algo::FindBy(Productions, ProductionID, &FCinematicProduction::ProductionID))
561   Объявляет — FCinematicProduction DuplicateProduction = *ProductionToCopy;
564   Записывает в DuplicateProduction.ProductionID значение FGuid::NewGuid()
565   Записывает в DuplicateProduction.ProductionName значение GetUniqueProductionName(ProductionToCopy->ProductionName)
567   Если (!IsValidProductionName(DuplicateProduction.ProductionName))
569     Вызывает UE_LOGF(LogProductionSettings, Error, "Failed to duplicate Production named %ls because the name is too long. The maximum production name length is %d", *ProductionToCopy->ProductionName, ProductionNameMaxLength)
570     Завершает вызов без значения
573   Вызывает Productions.Add(DuplicateProduction)
575   Вызывает UpdateConfig()
577   Вызывает ProductionListChangedDelegate.Broadcast()
578   Вызывает OnProductionCreatedDynamic.Broadcast(DuplicateProduction)
```

<a id="sym-859795"></a>

## UProductionSettings::UpdateConfig

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyToolsEditor/Private/ProductionSettings.cpp, строка 582 · function

```
void UProductionSettings::UpdateConfig()
```

AST · строки 582–599

```
585 Объявляет — bool bUpdateResult = TryUpdateDefaultConfigFile();
586 Если (!bUpdateResult)
588   Объявляет — const FString ConfigFilePath = GetDefaultConfigFilename();
590   Объявляет — bool bMakeWritableResult = SettingsHelpers::CheckOutOrAddFile(ConfigFilePath);
591   Если (!bMakeWritableResult)
593     Записывает в bMakeWritableResult значение SettingsHelpers::MakeWritable(ConfigFilePath)
597   Вызывает TryUpdateDefaultConfigFile()
```

<a id="sym-859796"></a>

## UProductionSettings::NotifySettingsChange

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyToolsEditor/Private/ProductionSettings.cpp, строка 601 · function

```
void UProductionSettings::NotifySettingsChange(const FCinematicProduction & Production)
```

AST · строки 601–605

```
603 Вызывает UpdateConfig()
604 Вызывает OnProductionSettingsChangedDynamic.Broadcast(Production)
```

<a id="sym-859797"></a>

## UProductionSettings::ReloadProductionsExtendedData

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyToolsEditor/Private/ProductionSettings.cpp, строка 607 · function

```
void UProductionSettings::ReloadProductionsExtendedData()
```

AST · строки 607–624

```
610 Объявляет — FCineAssemblyToolsEditorModule& CatEdModule = FModuleManager::Get().GetModuleChecked<FCineAssemblyToolsEditorModule>("CineAssemblyToolsEditor");
611 Объявляет — const TSet<const UScriptStruct*>& Extensions = CatEdModule.GetProductionExtensions().GetProductionExtensions();
613 Перебор — for (FCinematicProduction& Production : Productions)
615   Объявляет — FScopedModifyProductionExtendedData ModifyGuard(Production);
616   Перебор — for (const UScriptStruct* Struct : Extensions)
618     Если (Struct != nullptr)
620       Вызывает Production.LoadExtendedData(*Struct)
```

<a id="sym-859798"></a>

## UProductionSettings::BindToProductions

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyToolsEditor/Private/ProductionSettings.cpp, строка 626 · function

```
void UProductionSettings::BindToProductions()
```

AST · строки 626–635

```
628 Перебор — for (FCinematicProduction& Production : Productions)
630   Если (!Production.OnExtendedDataExported().IsBoundToObject(this))
632     Вызывает Production.OnExtendedDataExported().AddUObject(this, &UProductionSettings::HandleProductionExtendedDataUpdated)
```

<a id="sym-859799"></a>

## UProductionSettings::HandleProductionExtendedDataUpdated

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyToolsEditor/Private/ProductionSettings.cpp, строка 637 · function

```
void UProductionSettings::HandleProductionExtendedDataUpdated(const FCinematicProduction & SenderProduction,const UScriptStruct * ForData)
```

Передаёт управление UpdateConfig без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 637–640

```
639 Вызывает UpdateConfig()
```

<a id="sym-859800"></a>

## UProductionSettings::HandleProductionsChangeChainProperty

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyToolsEditor/Private/ProductionSettings.cpp, строка 642 · function

```
void UProductionSettings::HandleProductionsChangeChainProperty(const TDoubleLinkedList<FProperty * >::TDoubleLinkedListNode & ProductionsChainNode,FPropertyChangedChainEvent & WithinPropertyChangedEvent)
```

AST · строки 642–679

```
644 Вызывает check(ProductionsChainNode.GetValue() != nullptr)
646 Объявляет — const int32 ProductionIndex = WithinPropertyChangedEvent.GetArrayIndex(ProductionsChainNode.GetValue()->GetName());
649 Если (!Productions.IsValidIndex(ProductionIndex))
651   Завершает вызов без значения
655 Если (const TDoubleLinkedList<FProperty*>::TDoubleLinkedListNode* ExtendedDataNode = ProductionsChainNode.GetNextNode(); ExtendedDataNode != nullptr && ExtendedDataNode->GetValue() != nullptr && ExtendedDataNode->GetValue()->GetFName() == FCinematicProduction::GetExtendedDataMemberName())
661   Объявляет — const TDoubleLinkedList<FProperty*>::TDoubleLinkedListNode* ChangedDataPropertyNode = ExtendedDataNode->GetNextNode();
663   Объявляет — const UScriptStruct* ChangedStruct = ChangedDataPropertyNode != nullptr && ChangedDataPropertyNode->GetValue() != nullptr ? ChangedDataPropertyNode->GetValue()->GetTypedOwner<UScriptStruct>() : nullptr;
667   Если (ChangedStruct != nullptr)
669     Вызывает Productions[ProductionIndex].ExportExtendedData(*ChangedStruct)
671   Иначе
674     Объявляет — FScopedModifyProductionExtendedData ModifyGuard(Productions[ProductionIndex]);
678 Вызывает OnProductionSettingsChangedDynamic.Broadcast(Productions[ProductionIndex])
```

<a id="sym-859801"></a>

## UProductionSettings::DeleteProduction

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyToolsEditor/Private/ProductionSettings.cpp, строка 681 · function

```
void UProductionSettings::DeleteProduction(FGuid ProductionID)
```

AST · строки 681–706

```
683 Если (!ProductionID.IsValid())
685   Завершает вызов без значения
688 Объявляет — const int32 IndexToDelete = Algo::IndexOfBy(Productions, ProductionID, &FCinematicProduction::ProductionID);
690 Если (IndexToDelete != INDEX_NONE)
693   Объявляет — const bool bIsActiveProduction = IsActiveProduction(ProductionID);
695   Вызывает Productions.RemoveAt(IndexToDelete)
697   Если (bIsActiveProduction)
699     Вызывает SetActiveProduction(ProductionID)
702   Вызывает UpdateConfig()
704   Вызывает ProductionListChangedDelegate.Broadcast()
```

<a id="sym-859802"></a>

## UProductionSettings::RenameProduction

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyToolsEditor/Private/ProductionSettings.cpp, строка 708 · function

```
void UProductionSettings::RenameProduction(FGuid ProductionID,FString NewName)
```

AST · строки 708–722

```
710 Если (!IsValidProductionName(NewName))
712   Вызывает UE_LOGF(LogProductionSettings, Error, "Failed to rename Production to %ls because the name is too long. The maximum production name length is %d", *NewName, ProductionNameMaxLength)
713   Завершает вызов без значения
716 Если (FCinematicProduction* Production = Algo::FindBy(Productions, ProductionID, &FCinematicProduction::ProductionID))
718   Записывает в Production->ProductionName значение NewName
719   Вызывает SetActiveProductionName()
720   Вызывает NotifySettingsChange(*Production)
```

<a id="sym-859803"></a>

## UProductionSettings::GetProductions

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyToolsEditor/Private/ProductionSettings.cpp, строка 724 · function

```
const TArray<FCinematicProduction> UProductionSettings::GetProductions() const
```

AST · строки 724–727

```
726 Возвращает Productions
```

<a id="sym-859804"></a>

## UProductionSettings::GetProduction

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyToolsEditor/Private/ProductionSettings.cpp, строка 729 · function

```
TOptional<const FCinematicProduction> UProductionSettings::GetProduction(FGuid ProductionID) const
```

AST · строки 729–736

```
731 Если (const FCinematicProduction* Production = Algo::FindBy(Productions, ProductionID, &FCinematicProduction::ProductionID))
733   Возвращает *Production
735 Возвращает TOptional<const FCinematicProduction>()
```

<a id="sym-859805"></a>

## UProductionSettings::GetActiveProduction

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyToolsEditor/Private/ProductionSettings.cpp, строка 738 · function

```
TOptional<const FCinematicProduction> UProductionSettings::GetActiveProduction() const
```

Возвращает результат GetProduction с аргументами ActiveProductionID. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 738–741

```
740 Возвращает GetProduction(ActiveProductionID)
```

<a id="sym-859806"></a>

## UProductionSettings::GetActiveProductionID

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyToolsEditor/Private/ProductionSettings.cpp, строка 743 · function

```
FGuid UProductionSettings::GetActiveProductionID() const
```

AST · строки 743–746

```
745 Возвращает ActiveProductionID
```

<a id="sym-859807"></a>

## UProductionSettings::GetActiveProductionPtr

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyToolsEditor/Private/ProductionSettings.cpp, строка 748 · function

```
const FCinematicProduction * UProductionSettings::GetActiveProductionPtr() const
```

AST · строки 748–755

```
750 Если (ActiveProductionID.IsValid())
752   Возвращает Algo::FindBy(Productions, ActiveProductionID, &FCinematicProduction::ProductionID)
754 Возвращает nullptr
```

<a id="sym-859808"></a>

## UProductionSettings::SetActiveProduction

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyToolsEditor/Private/ProductionSettings.cpp, строка 757 · function

```
void UProductionSettings::SetActiveProduction(FGuid ProductionID)
```

AST · строки 757–800

```
760 Если (!ActiveProductionID.IsValid())
762   Вызывает CacheProjectDefaults()
766 Объявляет — IAssetTools& AssetTools = FModuleManager::GetModuleChecked<FAssetToolsModule>("AssetTools").Get();
767 Перебор — for (const UClass* Class : RegisteredAssetNameClasses)
769   Вызывает AssetTools.UnregisterDefaultAssetNameForClass(Class)
771 Вызывает RegisteredAssetNameClasses.Empty()
774 Если (Algo::ContainsBy(Productions, ProductionID, &FCinematicProduction::ProductionID))
776   Записывает в ActiveProductionID значение ProductionID
778 Иначе
780   Записывает в ActiveProductionID значение FGuid()
783 Вызывает SetActiveProductionName()
786 Вызывает ApplyProjectOverrides()
788 Вызывает ActiveProductionChangedDelegate.Broadcast()
790 Если (const FCinematicProduction* NewActiveProduction = GetActiveProductionPtr())
792   Вызывает OnActiveProductionSetDynamic.Broadcast(*NewActiveProduction, true)
794 Иначе
796   Объявляет — static FCinematicProduction InvalidProduction;
797   Вызывает InvalidProduction.ProductionID.Invalidate()
798   Вызывает OnActiveProductionSetDynamic.Broadcast(InvalidProduction, false)
```

<a id="sym-859809"></a>

## UProductionSettings::IsActiveProduction

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyToolsEditor/Private/ProductionSettings.cpp, строка 802 · function

```
bool UProductionSettings::IsActiveProduction(FGuid ProductionID) const
```

AST · строки 802–809

```
804 Если (ActiveProductionID.IsValid() && ProductionID.IsValid())
806   Возвращает (ProductionID == ActiveProductionID)
808 Возвращает false
```

<a id="sym-859810"></a>

## UProductionSettings::GetActiveDisplayRate

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyToolsEditor/Private/ProductionSettings.cpp, строка 811 · function

```
FFrameRate UProductionSettings::GetActiveDisplayRate() const
```

AST · строки 811–825

```
813 Если (const FCinematicProduction* ActiveProduction = GetActiveProductionPtr())
815   Возвращает ActiveProduction->DefaultDisplayRate
819 Объявляет — const ULevelSequenceProjectSettings* const LevelSequenceSettings = GetDefault<ULevelSequenceProjectSettings>();
821 Объявляет — FFrameRate DefaultSetting;
822 Вызывает TryParseString(DefaultSetting, *LevelSequenceSettings->DefaultDisplayRate)
824 Возвращает DefaultSetting
```

<a id="sym-859811"></a>

## UProductionSettings::GetActiveStartFrame

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyToolsEditor/Private/ProductionSettings.cpp, строка 827 · function

```
int32 UProductionSettings::GetActiveStartFrame() const
```

AST · строки 827–840

```
829 Если (const FCinematicProduction* ActiveProduction = GetActiveProductionPtr())
831   Возвращает ActiveProduction->DefaultStartFrame
835 Объявляет — const UMovieSceneToolsProjectSettings* const MovieSceneToolsSettings = GetDefault<UMovieSceneToolsProjectSettings>();
836 Объявляет — const double StartTimeInSeconds = MovieSceneToolsSettings->DefaultStartTime;
838 Объявляет — FFrameRate DefaultFrameRate = GetActiveDisplayRate();
839 Возвращает DefaultFrameRate.AsFrameNumber(StartTimeInSeconds).Value
```

<a id="sym-859812"></a>

## UProductionSettings::GetActiveSubsequencePriority

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyToolsEditor/Private/ProductionSettings.cpp, строка 842 · function

```
ESubsequencePriority UProductionSettings::GetActiveSubsequencePriority() const
```

AST · строки 842–859

```
844 Объявляет — using namespace UE::CineAssemblyTools::ProductionSettings::Private;
846 Если (const FCinematicProduction* ActiveProduction = GetActiveProductionPtr())
848   Возвращает ActiveProduction->SubsequencePriority
852 Объявляет — const UMovieSceneSubSection* const SubSectionCDO = GetDefault<UMovieSceneSubSection>();
854 Если (SubSectionCDO->Parameters.HierarchicalBias == TopDownHBiasValue)
856   Возвращает ESubsequencePriority::TopDown
858 Возвращает ESubsequencePriority::BottomUp
```

<a id="sym-859813"></a>

## UProductionSettings::SetDisplayRate

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyToolsEditor/Private/ProductionSettings.cpp, строка 861 · function

```
void UProductionSettings::SetDisplayRate(FGuid ProductionID,FFrameRate DisplayRate)
```

AST · строки 861–875

```
863 Если (FCinematicProduction* Production = Algo::FindBy(Productions, ProductionID, &FCinematicProduction::ProductionID))
865   Записывает в Production->DefaultDisplayRate значение DisplayRate
867   Если (IsActiveProduction(ProductionID))
869     Вызывает OverrideDefaultDisplayRate()
870     Вызывает OverrideDefaultStartTime()
873   Вызывает NotifySettingsChange(*Production)
```

<a id="sym-859814"></a>

## UProductionSettings::SetStartFrame

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyToolsEditor/Private/ProductionSettings.cpp, строка 877 · function

```
void UProductionSettings::SetStartFrame(FGuid ProductionID,int32 StartFrame)
```

AST · строки 877–890

```
879 Если (FCinematicProduction* Production = Algo::FindBy(Productions, ProductionID, &FCinematicProduction::ProductionID))
881   Записывает в Production->DefaultStartFrame значение StartFrame
883   Если (IsActiveProduction(ProductionID))
885     Вызывает OverrideDefaultStartTime()
888   Вызывает NotifySettingsChange(*Production)
```

<a id="sym-859815"></a>

## UProductionSettings::SetSubsequencePriority

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyToolsEditor/Private/ProductionSettings.cpp, строка 892 · function

```
void UProductionSettings::SetSubsequencePriority(FGuid ProductionID,ESubsequencePriority Priority)
```

AST · строки 892–905

```
894 Если (FCinematicProduction* Production = Algo::FindBy(Productions, ProductionID, &FCinematicProduction::ProductionID))
896   Записывает в Production->SubsequencePriority значение Priority
898   Если (IsActiveProduction(ProductionID))
900     Вызывает OverrideSubsequenceHierarchicalBias()
903   Вызывает NotifySettingsChange(*Production)
```

<a id="sym-859816"></a>

## UProductionSettings::AddNamespaceToDenyList

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyToolsEditor/Private/ProductionSettings.cpp, строка 907 · function

```
void UProductionSettings::AddNamespaceToDenyList(FGuid ProductionID,const FString & Namespace)
```

AST · строки 907–914

```
909 Если (FCinematicProduction* Production = Algo::FindBy(Productions, ProductionID, &FCinematicProduction::ProductionID))
911   Вызывает Production->NamingTokenNamespaceDenyList.Add(Namespace)
912   Вызывает NotifySettingsChange(*Production)
```

<a id="sym-859817"></a>

## UProductionSettings::RemoveNamespaceFromDenyList

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyToolsEditor/Private/ProductionSettings.cpp, строка 916 · function

```
void UProductionSettings::RemoveNamespaceFromDenyList(FGuid ProductionID,const FString & Namespace)
```

AST · строки 916–923

```
918 Если (FCinematicProduction* Production = Algo::FindBy(Productions, ProductionID, &FCinematicProduction::ProductionID))
920   Вызывает Production->NamingTokenNamespaceDenyList.Remove(Namespace)
921   Вызывает NotifySettingsChange(*Production)
```

<a id="sym-859818"></a>

## UProductionSettings::FilterNamingTokenNamespaces

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyToolsEditor/Private/ProductionSettings.cpp, строка 925 · function

```
void UProductionSettings::FilterNamingTokenNamespaces(TSet<FString> & Namespaces)
```

AST · строки 925–934

```
927 Если (const FCinematicProduction* ActiveProduction = GetActiveProductionPtr())
929   Перебор — for (const FString& Namespace : ActiveProduction->NamingTokenNamespaceDenyList)
931     Вызывает Namespaces.Remove(Namespace)
```

<a id="sym-859819"></a>

## UProductionSettings::AddAssetNaming

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyToolsEditor/Private/ProductionSettings.cpp, строка 936 · function

```
void UProductionSettings::AddAssetNaming(FGuid ProductionID,const UClass * AssetClass,const FString & DefaultName)
```

AST · строки 936–958

```
938 Если (!AssetClass)
940   Завершает вызов без значения
943 Если (FCinematicProduction* Production = Algo::FindBy(Productions, ProductionID, &FCinematicProduction::ProductionID))
945   Вызывает Production->DefaultAssetNames.Add(AssetClass, DefaultName)
947   Если (IsActiveProduction(ProductionID))
949     Объявляет — IAssetTools& AssetTools = FModuleManager::GetModuleChecked<FAssetToolsModule>("AssetTools").Get();
950     Вызывает AssetTools.RegisterDefaultAssetNameForClass(AssetClass, DefaultName)
951     Вызывает RegisteredAssetNameClasses.Add(AssetClass)
954   Вызывает NotifySettingsChange(*Production)
956   Вызывает UE::CineAssemblyToolsAnalytics::RecordEvent_ProductionAddAssetNaming()
```

<a id="sym-859820"></a>

## UProductionSettings::RemoveAssetNaming

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyToolsEditor/Private/ProductionSettings.cpp, строка 960 · function

```
void UProductionSettings::RemoveAssetNaming(FGuid ProductionID,const UClass * AssetClass)
```

AST · строки 960–980

```
962 Если (!AssetClass)
964   Завершает вызов без значения
967 Если (FCinematicProduction* Production = Algo::FindBy(Productions, ProductionID, &FCinematicProduction::ProductionID))
969   Вызывает Production->DefaultAssetNames.Remove(AssetClass)
971   Если (IsActiveProduction(ProductionID))
973     Объявляет — IAssetTools& AssetTools = FModuleManager::GetModuleChecked<FAssetToolsModule>("AssetTools").Get();
974     Вызывает AssetTools.UnregisterDefaultAssetNameForClass(AssetClass)
975     Вызывает RegisteredAssetNameClasses.Remove(AssetClass)
978   Вызывает NotifySettingsChange(*Production)
```

<a id="sym-859821"></a>

## UProductionSettings::AddTemplateFolder

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyToolsEditor/Private/ProductionSettings.cpp, строка 982 · function

```
void UProductionSettings::AddTemplateFolder(FGuid ProductionID,const FString & Path,bool bCreateIfMissing)
```

AST · строки 982–993

```
984 Если (FCinematicProduction* Production = Algo::FindBy(Productions, ProductionID, &FCinematicProduction::ProductionID))
986   Объявляет — FFolderTemplate NewTemplate;
987   Записывает в NewTemplate.InternalPath значение Path
988   Записывает в NewTemplate.bCreateIfMissing значение bCreateIfMissing
990   Вызывает Production->TemplateFolders.Add(MoveTemp(NewTemplate))
991   Вызывает NotifySettingsChange(*Production)
```

<a id="sym-859822"></a>

## UProductionSettings::RemoveTemplateFolder

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyToolsEditor/Private/ProductionSettings.cpp, строка 995 · function

```
void UProductionSettings::RemoveTemplateFolder(FGuid ProductionID,const FString & Path)
```

AST · строки 995–1007

```
997 Если (FCinematicProduction* Production = Algo::FindBy(Productions, ProductionID, &FCinematicProduction::ProductionID))
999   Объявляет — const int32 IndexToDelete = Algo::IndexOfBy(Production->TemplateFolders, Path, &FFolderTemplate::InternalPath);
1000   Если (Production->TemplateFolders.IsValidIndex(IndexToDelete))
1002     Вызывает Production->TemplateFolders.RemoveAt(IndexToDelete)
1005   Вызывает NotifySettingsChange(*Production)
```

<a id="sym-859823"></a>

## UProductionSettings::SetTemplateFolderHierarchy

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyToolsEditor/Private/ProductionSettings.cpp, строка 1009 · function

```
void UProductionSettings::SetTemplateFolderHierarchy(FGuid ProductionID,const TArray<FFolderTemplate> & TemplateHierarchy)
```

AST · строки 1009–1017

```
1011 Если (FCinematicProduction* Production = Algo::FindBy(Productions, ProductionID, &FCinematicProduction::ProductionID))
1013   Записывает в Production->TemplateFolders значение TemplateHierarchy
1015   Вызывает NotifySettingsChange(*Production)
```

<a id="sym-859824"></a>

## UProductionSettings::SetActiveDisplayRate

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyToolsEditor/Private/ProductionSettings.cpp, строка 1019 · function

```
void UProductionSettings::SetActiveDisplayRate(FFrameRate DisplayRate)
```

AST · строки 1019–1025

```
1021 Если (ActiveProductionID.IsValid())
1023   Вызывает SetDisplayRate(ActiveProductionID, DisplayRate)
```

<a id="sym-859825"></a>

## UProductionSettings::SetActiveStartFrame

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyToolsEditor/Private/ProductionSettings.cpp, строка 1027 · function

```
void UProductionSettings::SetActiveStartFrame(int32 StartFrame)
```

AST · строки 1027–1033

```
1029 Если (ActiveProductionID.IsValid())
1031   Вызывает SetStartFrame(ActiveProductionID, StartFrame)
```

<a id="sym-859826"></a>

## UProductionSettings::SetActiveSubsequencePriority

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyToolsEditor/Private/ProductionSettings.cpp, строка 1035 · function

```
void UProductionSettings::SetActiveSubsequencePriority(ESubsequencePriority Priority)
```

AST · строки 1035–1041

```
1037 Если (ActiveProductionID.IsValid())
1039   Вызывает SetSubsequencePriority(ActiveProductionID, Priority)
```

<a id="sym-859827"></a>

## UProductionSettings::SetActiveProductionName

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyToolsEditor/Private/ProductionSettings.cpp, строка 1043 · function

```
void UProductionSettings::SetActiveProductionName()
```

AST · строки 1043–1059

```
1045 Если (const FCinematicProduction* ActiveProduction = GetActiveProductionPtr())
1047   Записывает в ActiveProductionName значение ActiveProduction->ProductionName
1049 Иначе
1051   Записывает в ActiveProductionName значение TEXT("")
1054 Объявляет — const FString ConfigSection = UProductionSettings::StaticClass()->GetPathName();
1055 Объявляет — const FString PropertyName = GET_MEMBER_NAME_CHECKED(UProductionSettings, ActiveProductionName).ToString();
1057 Вызывает GConfig->SetString(*ConfigSection, *PropertyName, *ActiveProductionName, GEditorPerProjectIni)
1058 Вызывает GConfig->Flush(false, GEditorPerProjectIni)
```

<a id="sym-859828"></a>

## UProductionSettings::GetUniqueProductionName

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyToolsEditor/Private/ProductionSettings.cpp, строка 1061 · function

```
FString UProductionSettings::GetUniqueProductionName() const
```

AST · строки 1061–1065

```
1063 Объявляет — const FText BaseName = LOCTEXT("NewProductionBaseName", "NewProduction");
1064 Возвращает GetUniqueProductionName(BaseName.ToString())
```

<a id="sym-859829"></a>

## UProductionSettings::GetUniqueProductionName

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyToolsEditor/Private/ProductionSettings.cpp, строка 1067 · function

```
FString UProductionSettings::GetUniqueProductionName(const FString & BaseName) const
```

AST · строки 1067–1102

```
1076 Объявляет — int32 CharIndex = BaseName.Len() - 1;
1077 Цикл с условием — while (CharIndex >= 0 && BaseName[CharIndex] >= TEXT('0') && BaseName[CharIndex] <= TEXT('9'))
1079   Операция — --CharIndex
1083 Объявляет — int32 IntSuffix = 1;
1084 Объявляет — FString TrimmedBaseName = BaseName;
1085 Если (CharIndex >= 0 && CharIndex < BaseName.Len() - 1)
1087   Записывает в TrimmedBaseName значение BaseName.Left(CharIndex + 1)
1089   Объявляет — const FString TrailingInteger = BaseName.RightChop(CharIndex + 1);
1090   Записывает в IntSuffix значение FCString::Atoi(*TrailingInteger) + 1
1093 Объявляет — FString WorkingName = TrimmedBaseName;
1095 Цикл с условием — while (Algo::ContainsBy(Productions, WorkingName, &FCinematicProduction::ProductionName))
1097   Записывает в WorkingName значение FString::Printf(TEXT("%s%d"), *TrimmedBaseName, IntSuffix)
1098   Операция — IntSuffix++
1101 Возвращает WorkingName
```

<a id="sym-859830"></a>

## FProductionSettingsCustomization::MakeInstance

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyToolsEditor/Private/ProductionSettingsCustomization.cpp, строка 12 · function

```
TSharedRef<IDetailCustomization> FProductionSettingsCustomization::MakeInstance()
```

Возвращает результат MakeShareable с аргументами new FProductionSettingsCustomization. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 12–15

```
14 Возвращает MakeShareable(new FProductionSettingsCustomization)
```

<a id="sym-859831"></a>

## FProductionSettingsCustomization::CustomizeDetails

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyToolsEditor/Private/ProductionSettingsCustomization.cpp, строка 17 · function

```
void FProductionSettingsCustomization::CustomizeDetails(IDetailLayoutBuilder & DetailBuilder)
```

AST · строки 17–57

```
19 Объявляет — TArray<TWeakObjectPtr<UObject>> CustomizedObjects;
20 Вызывает DetailBuilder.GetObjectsBeingCustomized(CustomizedObjects)
22 Записывает в PropertyUtilities значение DetailBuilder.GetPropertyUtilities()
25 Если (CustomizedObjects.Num() != 1)
27   Завершает вызов без значения
31 Объявляет — UProductionSettings* CustomizedProductionSettings = Cast<UProductionSettings>(CustomizedObjects[0]);
32 Если (CustomizedProductionSettings != GetDefault<UProductionSettings>())
34   Завершает вызов без значения
38 Объявляет — TSharedRef<IPropertyHandle> ActiveProductionNameHandle = DetailBuilder.GetProperty(GET_MEMBER_NAME_CHECKED(UProductionSettings, ActiveProductionName));
39 Вызывает DetailBuilder.HideProperty(ActiveProductionNameHandle)
41 Операция — DetailBuilder.AddCustomRowToCategory(ActiveProductionNameHandle, ActiveProductionNameHandle->GetPropertyDisplayName()) .NameContent() [ ActiveProductionNameHandle->CreatePropertyNameWidget() ] .ValueContent() [ SNew(SComboButton) .VAlign(VAlign_Center) .OnGetMenuContent(this, &FProductionSettingsCustomization::BuildProductionNameMenu) .ButtonContent() [ SNew(STextBlock).Text(this, &FProductionSettingsCustomization::GetActiveProductionName) .Font(IDetailLayoutBuilder::GetDetailFont()) ] ]
```

<a id="sym-859832"></a>

## FProductionSettingsCustomization::BuildProductionNameMenu

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyToolsEditor/Private/ProductionSettingsCustomization.cpp, строка 59 · function

```
TSharedRef<SWidget> FProductionSettingsCustomization::BuildProductionNameMenu()
```

AST · строки 59–91

```
61 Объявляет — FMenuBuilder MenuBuilder(true, nullptr);
64 Объявляет — FName NoActiveProductionName = NAME_None;
65 Вызывает MenuBuilder.AddMenuEntry( FText::FromName(NoActiveProductionName), FText::FromName(NoActiveProductionName), FSlateIcon(), FUIAction(FExecuteAction::CreateRaw(this, &FProductionSettingsCustomization::SetActiveProduction, FGuid())), NAME_None, EUserInterfaceActionType::None )
74 Объявляет — const UProductionSettings* const ProductionSettings = GetDefault<UProductionSettings>();
77 Объявляет — const TArray<FCinematicProduction> Productions = ProductionSettings->GetProductions();
78 Перебор — for (const FCinematicProduction& Production : Productions)
80   Вызывает MenuBuilder.AddMenuEntry( FText::FromString(Production.ProductionName), FText::FromString(Production.ProductionName), FSlateIcon(), FUIAction(FExecuteAction::CreateRaw(this, &FProductionSettingsCustomization::SetActiveProduction, Production.ProductionID)), NAME_None, EUserInterfaceActionType::None )
90 Возвращает MenuBuilder.MakeWidget()
```

<a id="sym-859833"></a>

## FProductionSettingsCustomization::GetActiveProductionName

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyToolsEditor/Private/ProductionSettingsCustomization.cpp, строка 93 · function

```
FText FProductionSettingsCustomization::GetActiveProductionName() const
```

AST · строки 93–105

```
95 Объявляет — const UProductionSettings* const ProductionSettings = GetDefault<UProductionSettings>();
97 Объявляет — TOptional<const FCinematicProduction> ActiveProduction = ProductionSettings->GetActiveProduction();
98 Объявляет — const FString ActiveProductionName = ActiveProduction.IsSet() ? ActiveProduction.GetValue().ProductionName : FString();
100 Если (ActiveProductionName.IsEmpty())
102   Возвращает FText::FromName(NAME_None)
104 Возвращает FText::FromString(ActiveProductionName)
```

<a id="sym-859834"></a>

## FProductionSettingsCustomization::SetActiveProduction

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyToolsEditor/Private/ProductionSettingsCustomization.cpp, строка 107 · function

```
void FProductionSettingsCustomization::SetActiveProduction(FGuid ProductionID)
```

AST · строки 107–115

```
109 Объявляет — UProductionSettings* ProductionSettings = GetMutableDefault<UProductionSettings>();
110 Вызывает ProductionSettings->SetActiveProduction(ProductionID)
114 Вызывает PropertyUtilities->RequestForceRefresh()
```

<a id="sym-859835"></a>

## FProductionSettingsCustomization::MakeInstance

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyToolsEditor/Private/ProductionSettingsCustomization.h, строка 19 · prototype

```
TSharedRef<IDetailCustomization> FProductionSettingsCustomization::MakeInstance()
```

[Разбор связанной реализации](symbols-0860.md#sym-859830)

Комментарий исходника

```
Makes a new instance of this detail layout class for a specific detail view requesting it
```

<a id="sym-859836"></a>

## FProductionSettingsCustomization::CustomizeDetails

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyToolsEditor/Private/ProductionSettingsCustomization.h, строка 22 · prototype

```
void FProductionSettingsCustomization::CustomizeDetails(IDetailLayoutBuilder & DetailBuilder)
```

[Разбор связанной реализации](symbols-0860.md#sym-859831)

Комментарий исходника

```
Makes a new instance of this detail layout class for a specific detail view requesting it */
static TSharedRef<IDetailCustomization> MakeInstance();

//~ Begin IDetailCustomization interface
```

<a id="sym-859837"></a>

## FProductionSettingsCustomization::SetActiveProduction

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyToolsEditor/Private/ProductionSettingsCustomization.h, строка 27 · prototype

```
void FProductionSettingsCustomization::SetActiveProduction(FGuid ProductionID)
```

[Разбор связанной реализации](symbols-0860.md#sym-859834)

Комментарий исходника

```
Set the active production of the production project settings
```

<a id="sym-859838"></a>

## FProductionSettingsCustomization::GetActiveProductionName

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyToolsEditor/Private/ProductionSettingsCustomization.h, строка 30 · prototype

```
FText FProductionSettingsCustomization::GetActiveProductionName() const
```

[Разбор связанной реализации](symbols-0860.md#sym-859833)

Комментарий исходника

```
Get the name of the currently active production
```

<a id="sym-859839"></a>

## FProductionSettingsCustomization::BuildProductionNameMenu

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyToolsEditor/Private/ProductionSettingsCustomization.h, строка 33 · prototype

```
TSharedRef<SWidget> FProductionSettingsCustomization::BuildProductionNameMenu()
```

[Разбор связанной реализации](symbols-0860.md#sym-859832)

Комментарий исходника

```
Build the menu widget for the production name combo button
```

<a id="sym-859840"></a>

## FScopedModifyProductionExtendedData::FScopedModifyProductionExtendedData

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyToolsEditor/Private/ScopedModifyProductionExtendedData.cpp, строка 8 · function

```
FScopedModifyProductionExtendedData::FScopedModifyProductionExtendedData(FCinematicProduction & InProduction)
```

AST · строки 8–12

```
8 Инициализирует — : TargetProduction(InProduction)
11 Вызывает Start()
```

<a id="sym-859841"></a>

## FScopedModifyProductionExtendedData::FScopedModifyProductionExtendedData

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyToolsEditor/Private/ScopedModifyProductionExtendedData.cpp, строка 14 · function

```
FScopedModifyProductionExtendedData::FScopedModifyProductionExtendedData(FCinematicProduction & InProduction,const UScriptStruct & InTargetStruct)
```

AST · строки 14–18

```
14 Инициализирует — : TargetProduction(InProduction), TargetStruct(&InTargetStruct)
17 Вызывает Start()
```

<a id="sym-859842"></a>

## FScopedModifyProductionExtendedData::~FScopedModifyProductionExtendedData

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyToolsEditor/Private/ScopedModifyProductionExtendedData.cpp, строка 20 · function

```
FScopedModifyProductionExtendedData::~FScopedModifyProductionExtendedData()
```

Передаёт управление Finish без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 20–23

```
22 Вызывает Finish()
```

<a id="sym-859843"></a>

## FScopedModifyProductionExtendedData::IsActive

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyToolsEditor/Private/ScopedModifyProductionExtendedData.cpp, строка 25 · function

```
bool FScopedModifyProductionExtendedData::IsActive() const
```

AST · строки 25–37

```
27 Если (bHasFinished)
29   Возвращает false
32 Если (!TargetStruct.IsSet())
34   Возвращает TargetProduction.IsValid()
36 Возвращает TargetProduction.IsValid() && TargetProduction->FindExtendedData(*TargetStruct.GetValue())
```

<a id="sym-859844"></a>

## FScopedModifyProductionExtendedData::Finish

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyToolsEditor/Private/ScopedModifyProductionExtendedData.cpp, строка 39 · function

```
void FScopedModifyProductionExtendedData::Finish()
```

AST · строки 39–75

```
41 Объявляет — const UScriptStruct* ExportedStruct = nullptr;
42 Объявляет — bool bExported = false;
44 Если (IsActive())
46   Если (TargetStruct.IsSet())
48     Записывает в ExportedStruct значение TargetStruct.GetValue()
49     Вызывает TargetProduction->ExportExtendedData(*ExportedStruct)
51   Иначе
53     Объявляет — FCineAssemblyToolsEditorModule& CatEdModule = FModuleManager::Get().GetModuleChecked<FCineAssemblyToolsEditorModule>("CineAssemblyToolsEditor");
54     Объявляет — const TSet<const UScriptStruct*>& Extensions = CatEdModule.GetProductionExtensions().GetProductionExtensions();
55     Перебор — for (const UScriptStruct* Struct : Extensions)
57       Если (Struct != nullptr)
59         Вызывает TargetProduction->ExportExtendedData(*Struct)
63   Записывает в bExported значение true
66   Записывает в TargetProduction->bBlockNotifyExtendedDataExported значение bOriginalBlockValue
68   Если (bExported)
70     Вызывает TargetProduction->NotifyExtendedDataExported(ExportedStruct)
74 Записывает в bHasFinished значение true
```

<a id="sym-859845"></a>

## FScopedModifyProductionExtendedData::Start

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyToolsEditor/Private/ScopedModifyProductionExtendedData.cpp, строка 77 · function

```
void FScopedModifyProductionExtendedData::Start()
```

AST · строки 77–85

```
79 Записывает в bHasFinished значение false
80 Если (TargetProduction.IsValid())
82   Записывает в bOriginalBlockValue значение TargetProduction->bBlockNotifyExtendedDataExported
83   Записывает в TargetProduction->bBlockNotifyExtendedDataExported значение true
```

<a id="sym-859846"></a>

## DEFINE_LOG_CATEGORY_STATIC

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyToolsEditor/Private/Sequencer/CineAssemblySchemaSequencerCustomization.cpp, строка 15 · prototype

```
DEFINE_LOG_CATEGORY_STATIC(LogCineAssemblySchemaSequencerCustomization,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-424)

<a id="sym-859847"></a>

## FCineAssemblySchemaSequencerCustomization::FCineAssemblySchemaSequencerCustomization

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyToolsEditor/Private/Sequencer/CineAssemblySchemaSequencerCustomization.cpp, строка 17 · function

```
FCineAssemblySchemaSequencerCustomization::FCineAssemblySchemaSequencerCustomization()
```

AST · строки 17–26

```
21 Объявляет — ISequencerModule& SequencerModule = FModuleManager::LoadModuleChecked<ISequencerModule>("Sequencer");
22 Если (TSharedPtr<FSequencerCustomizationManager> CustomizationManager = SequencerModule.GetSequencerCustomizationManager())
24   Вызывает CustomizationManager->GetSequencerCustomizations(GetMutableDefault<ULevelSequence>(), BaseCustomizations)
```

<a id="sym-859848"></a>

## FCineAssemblySchemaSequencerCustomization::RegisterSequencerCustomization

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyToolsEditor/Private/Sequencer/CineAssemblySchemaSequencerCustomization.cpp, строка 28 · function

```
void FCineAssemblySchemaSequencerCustomization::RegisterSequencerCustomization(FSequencerCustomizationBuilder & Builder)
```

AST · строки 28–50

```
31 Перебор — for (const TUniquePtr<ISequencerCustomization>& BaseCustomization : BaseCustomizations)
33   Если (BaseCustomization.IsValid())
35     Вызывает BaseCustomization->RegisterSequencerCustomization(Builder)
40 Объявляет — UCineAssembly* Assembly = Cast<UCineAssembly>(&Builder.GetFocusedSequence());
41 Если (!Assembly || !Assembly->GetTypedOuter<UCineAssemblySchema>())
43   Завершает вызов без значения
46 Объявляет — FSequencerCustomizationInfo CustomizationInfo;
47 Вызывает CustomizationInfo.OnPaste.BindRaw(this, &FCineAssemblySchemaSequencerCustomization::OnPaste)
49 Вызывает Builder.AddCustomization(CustomizationInfo)
```

<a id="sym-859849"></a>

## FCineAssemblySchemaSequencerCustomization::UnregisterSequencerCustomization

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyToolsEditor/Private/Sequencer/CineAssemblySchemaSequencerCustomization.cpp, строка 52 · function

```
void FCineAssemblySchemaSequencerCustomization::UnregisterSequencerCustomization()
```

AST · строки 52–61

```
54 Перебор — for (const TUniquePtr<ISequencerCustomization>& BaseCustomization : BaseCustomizations)
56   Если (BaseCustomization.IsValid())
58     Вызывает BaseCustomization->UnregisterSequencerCustomization()
```

<a id="sym-859850"></a>

## FCineAssemblySchemaSequencerCustomization::OnPaste

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyToolsEditor/Private/Sequencer/CineAssemblySchemaSequencerCustomization.cpp, строка 63 · function

```
ESequencerPasteSupport FCineAssemblySchemaSequencerCustomization::OnPaste()
```

AST · строки 63–78

```
65 Объявляет — FString ClipboardText;
66 Вызывает FPlatformApplicationMisc::ClipboardPaste(ClipboardText)
69 Если (ClipboardText.Contains(UMovieSceneEventTrack::StaticClass()->GetPathName()) || ClipboardText.Contains(UMovieSceneSubTrack::StaticClass()->GetPathName()) || ClipboardText.Contains(UMovieSceneCinematicShotTrack::StaticClass()->GetPathName()))
73   Вызывает UE_LOGF(LogCineAssemblySchemaSequencerCustomization, Warning, "Paste tracks failed because one or more of the copied tracks are not supported in the Schema Template Sequence.")
74   Возвращает ESequencerPasteSupport::All & ~ESequencerPasteSupport::Tracks
77 Возвращает ESequencerPasteSupport::All
```

<a id="sym-859851"></a>

## FCineAssemblySchemaSequencerCustomization::FCineAssemblySchemaSequencerCustomization

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyToolsEditor/Private/Sequencer/CineAssemblySchemaSequencerCustomization.h, строка 13 · prototype

```
FCineAssemblySchemaSequencerCustomization::FCineAssemblySchemaSequencerCustomization()
```

[Разбор связанной реализации](symbols-0860.md#sym-859847)

<a id="sym-859852"></a>

## FCineAssemblySchemaSequencerCustomization::RegisterSequencerCustomization

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyToolsEditor/Private/Sequencer/CineAssemblySchemaSequencerCustomization.h, строка 15 · prototype

```
void FCineAssemblySchemaSequencerCustomization::RegisterSequencerCustomization(FSequencerCustomizationBuilder & Builder)
```

[Разбор связанной реализации](symbols-0860.md#sym-859848)

<a id="sym-859853"></a>

## FCineAssemblySchemaSequencerCustomization::UnregisterSequencerCustomization

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyToolsEditor/Private/Sequencer/CineAssemblySchemaSequencerCustomization.h, строка 16 · prototype

```
void FCineAssemblySchemaSequencerCustomization::UnregisterSequencerCustomization()
```

[Разбор связанной реализации](symbols-0860.md#sym-859849)

<a id="sym-859854"></a>

## FCineAssemblySchemaSequencerCustomization::OnPaste

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyToolsEditor/Private/Sequencer/CineAssemblySchemaSequencerCustomization.h, строка 19 · prototype

```
ESequencerPasteSupport FCineAssemblySchemaSequencerCustomization::OnPaste()
```

[Разбор связанной реализации](symbols-0860.md#sym-859850)

<a id="sym-859855"></a>

## FCineAssemblySchemaSpawnRegister::FCineAssemblySchemaSpawnRegister

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyToolsEditor/Private/Sequencer/CineAssemblySchemaSpawnRegister.cpp, строка 7 · function

```
FCineAssemblySchemaSpawnRegister::FCineAssemblySchemaSpawnRegister()
```

AST · строки 7–12

```
10 Объявляет — ILevelSequenceModule& LevelSequenceModule = FModuleManager::GetModuleChecked<ILevelSequenceModule>("LevelSequence");
11 Вызывает LevelSequenceModule.GenerateObjectSpawners(MovieSceneObjectSpawners)
```

<a id="sym-859856"></a>

## FCineAssemblySchemaSpawnRegister::SpawnObject

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyToolsEditor/Private/Sequencer/CineAssemblySchemaSpawnRegister.cpp, строка 14 · function

```
UObject * FCineAssemblySchemaSpawnRegister::SpawnObject(const FGuid & BindingId,UMovieScene & MovieScene,FMovieSceneSequenceIDRef Template,TSharedRef<const FSharedPlaybackState> SharedPlaybackState,int32 BindingIndex)
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 14–18

```
17 Возвращает nullptr
```

<a id="sym-859857"></a>

## FCineAssemblySchemaSpawnRegister::SpawnObject

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyToolsEditor/Private/Sequencer/CineAssemblySchemaSpawnRegister.cpp, строка 20 · function

```
UObject * FCineAssemblySchemaSpawnRegister::SpawnObject(FMovieSceneSpawnable & Spawnable,FMovieSceneSequenceIDRef TemplateID,TSharedRef<const FSharedPlaybackState> SharedPlaybackState)
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 20–24

```
23 Возвращает nullptr
```

<a id="sym-859858"></a>

## FCineAssemblySchemaSpawnRegister::DestroySpawnedObject

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyToolsEditor/Private/Sequencer/CineAssemblySchemaSpawnRegister.cpp, строка 26 · function

```
void FCineAssemblySchemaSpawnRegister::DestroySpawnedObject(UObject & Object,UMovieSceneSpawnableBindingBase * CustomSpawnableBinding)
```

AST · строки 26–29

```
27 Пустое тело функции.
```

<a id="sym-859859"></a>

## FCineAssemblySchemaSpawnRegister::CanSpawnObject

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyToolsEditor/Private/Sequencer/CineAssemblySchemaSpawnRegister.cpp, строка 33 · function

```
bool FCineAssemblySchemaSpawnRegister::CanSpawnObject(UClass * InClass) const
```

AST · строки 33–43

```
35 Перебор — for (TSharedRef<IMovieSceneObjectSpawner> MovieSceneObjectSpawner : MovieSceneObjectSpawners)
37   Если (InClass->IsChildOf(MovieSceneObjectSpawner->GetSupportedTemplateType()))
39     Возвращает true
42 Возвращает false
```

<a id="sym-859860"></a>

## FCineAssemblySchemaSpawnRegister::SetupDefaultsForSpawnable

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyToolsEditor/Private/Sequencer/CineAssemblySchemaSpawnRegister.cpp, строка 45 · function

```
void FCineAssemblySchemaSpawnRegister::SetupDefaultsForSpawnable(UObject * SpawnedObject,const FGuid & Guid,const TOptional<FTransformData> & TransformData,TSharedRef<ISequencer> Sequencer,USequencerSettings * Settings)
```

AST · строки 45–55

```
47 Перебор — for (TSharedPtr<IMovieSceneObjectSpawner> MovieSceneObjectSpawner : MovieSceneObjectSpawners)
49   Если (MovieSceneObjectSpawner->CanSetupDefaultsForSpawnable(SpawnedObject))
51     Вызывает MovieSceneObjectSpawner->SetupDefaultsForSpawnable(SpawnedObject, Guid, TransformData, Sequencer, Settings)
52     Завершает вызов без значения
```

<a id="sym-859861"></a>

## FCineAssemblySchemaSpawnRegister::FCineAssemblySchemaSpawnRegister

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyToolsEditor/Private/Sequencer/CineAssemblySchemaSpawnRegister.h, строка 11 · prototype

```
FCineAssemblySchemaSpawnRegister::FCineAssemblySchemaSpawnRegister()
```

[Разбор связанной реализации](symbols-0860.md#sym-859855)

<a id="sym-859862"></a>

## FCineAssemblySchemaSpawnRegister::~FCineAssemblySchemaSpawnRegister

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyToolsEditor/Private/Sequencer/CineAssemblySchemaSpawnRegister.h, строка 12 · prototype

```
FCineAssemblySchemaSpawnRegister::~FCineAssemblySchemaSpawnRegister()
```

Явное объявление · строки 12–12

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-859863"></a>

## FCineAssemblySchemaSpawnRegister::SpawnObject

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyToolsEditor/Private/Sequencer/CineAssemblySchemaSpawnRegister.h, строка 16 · prototype

```
UObject * FCineAssemblySchemaSpawnRegister::SpawnObject(const FGuid & BindingId,UMovieScene & MovieScene,FMovieSceneSequenceIDRef Template,TSharedRef<const FSharedPlaybackState> SharedPlaybackState,int32 BindingIndex)
```

[Разбор связанной реализации](symbols-0860.md#sym-859856)

Комментарий исходника

```
~ Begin FMovieSceneSpawnRegister interface
```

<a id="sym-859864"></a>

## FCineAssemblySchemaSpawnRegister::SpawnObject

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyToolsEditor/Private/Sequencer/CineAssemblySchemaSpawnRegister.h, строка 17 · prototype

```
UObject * FCineAssemblySchemaSpawnRegister::SpawnObject(FMovieSceneSpawnable & Spawnable,FMovieSceneSequenceIDRef TemplateID,TSharedRef<const FSharedPlaybackState> SharedPlaybackState)
```

[Разбор связанной реализации](symbols-0860.md#sym-859857)

<a id="sym-859865"></a>

## FCineAssemblySchemaSpawnRegister::DestroySpawnedObject

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyToolsEditor/Private/Sequencer/CineAssemblySchemaSpawnRegister.h, строка 19 · prototype

```
void FCineAssemblySchemaSpawnRegister::DestroySpawnedObject(UObject & Object,UMovieSceneSpawnableBindingBase * CustomSpawnableBinding)
```

[Разбор связанной реализации](symbols-0860.md#sym-859858)

<a id="sym-859866"></a>

## FCineAssemblySchemaSpawnRegister::CanSpawnObject

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyToolsEditor/Private/Sequencer/CineAssemblySchemaSpawnRegister.h, строка 22 · prototype

```
bool FCineAssemblySchemaSpawnRegister::CanSpawnObject(UClass * InClass) const
```

[Разбор связанной реализации](symbols-0860.md#sym-859859)

<a id="sym-859867"></a>

## FCineAssemblySchemaSpawnRegister::SetupDefaultsForSpawnable

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyToolsEditor/Private/Sequencer/CineAssemblySchemaSpawnRegister.h, строка 23 · prototype

```
void FCineAssemblySchemaSpawnRegister::SetupDefaultsForSpawnable(UObject * SpawnedObject,const FGuid & Guid,const TOptional<FTransformData> & TransformData,TSharedRef<ISequencer> Sequencer,USequencerSettings * Settings)
```

[Разбор связанной реализации](symbols-0860.md#sym-859860)

<a id="sym-859868"></a>

## UE::CineAssemblyTools::Private::DuplicateTracks

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyToolsEditor/Private/Sequencer/CineAssemblySequencerUtilities.cpp, строка 32 · function

```
void UE::CineAssemblyTools::Private::DuplicateTracks(UMovieSceneSequence * InSrcSequence,UMovieSceneSequence * InDstSequence,TArray<UMovieSceneTrack * > & OutPastedTracks)
```

AST · строки 32–63

```
34 Объявляет — UMovieScene* SrcMovieScene = InSrcSequence->GetMovieScene();
35 Объявляет — UMovieScene* DstMovieScene = InDstSequence->GetMovieScene();
36 Если (!SrcMovieScene || !DstMovieScene)
38   Завершает вызов без значения
42 Перебор — for (UMovieSceneTrack* SrcTrack : SrcMovieScene->GetTracks())
44   Если (SrcTrack)
46     Объявляет — UMovieSceneTrack* DstTrack = Cast<UMovieSceneTrack>(StaticDuplicateObject(SrcTrack, DstMovieScene));
47     Если (DstTrack && DstMovieScene->AddGivenTrack(DstTrack))
49       Вызывает OutPastedTracks.Add(DstTrack)
55 Если (UMovieSceneTrack* SrcCameraCutTrack = SrcMovieScene->GetCameraCutTrack())
57   Если (UMovieSceneTrack* DstCameraCutTrack = Cast<UMovieSceneTrack>(StaticDuplicateObject(SrcCameraCutTrack, DstMovieScene)))
59     Вызывает DstMovieScene->SetCameraCutTrack(DstCameraCutTrack)
60     Вызывает OutPastedTracks.Add(DstCameraCutTrack)
```

<a id="sym-859869"></a>

## UE::CineAssemblyTools::Private::DuplicateLegacySpawnable

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyToolsEditor/Private/Sequencer/CineAssemblySequencerUtilities.cpp, строка 68 · function

```
FGuid UE::CineAssemblyTools::Private::DuplicateLegacySpawnable(const FMovieSceneSpawnable & InSrcSpawnable,UMovieScene & InDstMovieScene)
```

AST · строки 68–89

```
71 Объявляет — const UObject* SrcTemplateObj = InSrcSpawnable.GetObjectTemplate();
72 Объявляет — UObject* DstTemplateObj = SrcTemplateObj ? StaticDuplicateObject(SrcTemplateObj, &InDstMovieScene) : nullptr;
73 Если (!DstTemplateObj)
75   Возвращает FGuid()
78 Объявляет — const FGuid DstGuid = InDstMovieScene.AddSpawnable(InSrcSpawnable.GetName(), *DstTemplateObj);
81 Если (FMovieSceneSpawnable* DstSpawnable = InDstMovieScene.FindSpawnable(DstGuid))
83   Вызывает DstSpawnable->SetSpawnOwnership(InSrcSpawnable.GetSpawnOwnership())
84   Записывает в DstSpawnable->bContinuouslyRespawn значение InSrcSpawnable.bContinuouslyRespawn
85   Записывает в DstSpawnable->bNetAddressableName значение InSrcSpawnable.bNetAddressableName
88 Возвращает DstGuid
```

<a id="sym-859870"></a>

## UE::CineAssemblyTools::Private::DuplicateBindings

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyToolsEditor/Private/Sequencer/CineAssemblySequencerUtilities.cpp, строка 92 · function

```
void UE::CineAssemblyTools::Private::DuplicateBindings(UMovieSceneSequence * InSrcSequence,UMovieSceneSequence * InDstSequence,TArray<FMovieSceneBindingProxy> & OutPastedBindings,TMap<FGuid,FGuid> & OutSrcToDstBindingMap)
```

AST · строки 92–190

```
94 Вызывает OutSrcToDstBindingMap.Reset()
96 Объявляет — UMovieScene* SrcMovieScene = InSrcSequence->GetMovieScene();
97 Объявляет — UMovieScene* DstMovieScene = InDstSequence->GetMovieScene();
98 Если (!SrcMovieScene || !DstMovieScene)
100   Завершает вызов без значения
103 Объявляет — const FMovieSceneBindingReferences* SrcBindingRefs = InSrcSequence->GetBindingReferences();
104 Объявляет — FMovieSceneBindingReferences* DstBindingRefs = InDstSequence->GetBindingReferences();
106 Перебор — for (const FMovieSceneBinding& SrcBinding : AsConst(*SrcMovieScene).GetBindings())
108   Объявляет — const FGuid SrcGuid = SrcBinding.GetObjectGuid();
109   Объявляет — FGuid DstGuid;
112   Если (const FMovieScenePossessable* SrcPossessable = SrcMovieScene->FindPossessable(SrcGuid))
114     Объявляет — UClass* SrcClass = const_cast<UClass*>(SrcPossessable->GetPossessedObjectClass());
115     Записывает в DstGuid значение DstMovieScene->AddPossessable(SrcPossessable->GetName(), SrcClass)
117   Иначе
117     Если (const FMovieSceneSpawnable* SrcSpawnable = SrcMovieScene->FindSpawnable(SrcGuid))
119       Записывает в DstGuid значение DuplicateLegacySpawnable(*SrcSpawnable, *DstMovieScene)
121     Иначе
123       Переходит к следующей итерации — continue;
126   Если (!DstGuid.IsValid())
128     Переходит к следующей итерации — continue;
131   Вызывает OutSrcToDstBindingMap.Add(SrcGuid, DstGuid)
134   Перебор — for (UMovieSceneTrack* SrcTrack : SrcBinding.GetTracks())
136     Если (SrcTrack)
138       Если (UMovieSceneTrack* DstTrack = Cast<UMovieSceneTrack>(StaticDuplicateObject(SrcTrack, DstMovieScene)))
140         Вызывает DstMovieScene->AddGivenTrack(DstTrack, DstGuid)
146   Если (SrcBindingRefs && DstBindingRefs)
148     Перебор — for (const FMovieSceneBindingReference& SrcRef : SrcBindingRefs->GetReferences(SrcGuid))
151       Если (SrcRef.CustomBinding)
153         Объявляет — UMovieSceneCustomBinding* DstCustom = Cast<UMovieSceneCustomBinding>(StaticDuplicateObject(SrcRef.CustomBinding.Get(), DstMovieScene));
154         Если (DstCustom)
156           Вызывает DstBindingRefs->AddBinding(DstGuid, DstCustom)
162   Вызывает OutPastedBindings.Emplace(DstGuid, InDstSequence)
166 Перебор — for (const TPair<FGuid, FGuid>& GuidPair : OutSrcToDstBindingMap)
168   Объявляет — const FGuid& SrcGuid = GuidPair.Key;
169   Объявляет — const FGuid& DstGuid = GuidPair.Value;
171   Объявляет — const FMovieScenePossessable* SrcPossessable = SrcMovieScene->FindPossessable(SrcGuid);
172   Если (!SrcPossessable)
174     Переходит к следующей итерации — continue;
177   Объявляет — const FGuid SrcParentGuid = SrcPossessable->GetParent();
178   Объявляет — const FGuid* DstParentGuidPtr = OutSrcToDstBindingMap.Find(SrcParentGuid);
179   Если (!DstParentGuidPtr)
181     Переходит к следующей итерации — continue;
184   Объявляет — FMovieScenePossessable* DstPossessable = DstMovieScene->FindPossessable(DstGuid);
185   Если (DstPossessable && DstGuid != *DstParentGuidPtr)
187     Вызывает DstPossessable->SetParent(*DstParentGuidPtr, DstMovieScene)
```

<a id="sym-859871"></a>

## UE::CineAssemblyTools::Private::RemapActorReferenceChannel

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyToolsEditor/Private/Sequencer/CineAssemblySequencerUtilities.cpp, строка 193 · function

```
bool UE::CineAssemblyTools::Private::RemapActorReferenceChannel(const TMap<FGuid,FGuid> & InSrcToDstBindingMap,FMovieSceneActorReferenceChannel & InChannel)
```

AST · строки 193–217

```
195 Объявляет — bool bModified = false;
198 Объявляет — FMovieSceneActorReferenceKey DefaultKey = InChannel.GetDefault();
199 Если (const FGuid* NewGuid = InSrcToDstBindingMap.Find(DefaultKey.Object.GetGuid()))
201   Записывает в DefaultKey.Object значение UE::MovieScene::FRelativeObjectBindingID(*NewGuid)
202   Вызывает InChannel.SetDefault(DefaultKey)
203   Записывает в bModified значение true
207 Перебор — for (FMovieSceneActorReferenceKey& Key : InChannel.GetData().GetValues())
209   Если (const FGuid* NewGuid = InSrcToDstBindingMap.Find(Key.Object.GetGuid()))
211     Записывает в Key.Object значение UE::MovieScene::FRelativeObjectBindingID(*NewGuid)
212     Записывает в bModified значение true
216 Возвращает bModified
```

<a id="sym-859872"></a>

## UE::CineAssemblyTools::Private::ReassignBindingIDs

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyToolsEditor/Private/Sequencer/CineAssemblySequencerUtilities.cpp, строка 220 · function

```
void UE::CineAssemblyTools::Private::ReassignBindingIDs(const TMap<FGuid,FGuid> & InSrcToDstBindingMap,TConstArrayView<UMovieSceneTrack * > InPastedTracks)
```

AST · строки 220–279

```
222 Если (InSrcToDstBindingMap.IsEmpty())
224   Завершает вызов без значения
227 Перебор — for (UMovieSceneTrack* Track : InPastedTracks)
229   Если (!Track)
231     Переходит к следующей итерации — continue;
234   Перебор — for (UMovieSceneSection* Section : Track->GetAllSections())
236     Если (UMovieSceneCameraCutSection* CameraCutSection = Cast<UMovieSceneCameraCutSection>(Section))
238       Объявляет — const FMovieSceneObjectBindingID& CurrentID = CameraCutSection->GetCameraBindingID();
239       Если (CurrentID.IsValid())
241         Если (const FGuid* NewGuid = InSrcToDstBindingMap.Find(CurrentID.GetGuid()))
243           Вызывает CameraCutSection->Modify()
244           Вызывает CameraCutSection->SetCameraBindingID(UE::MovieScene::FRelativeObjectBindingID(*NewGuid))
248     Иначе
248       Если (UMovieScene3DConstraintSection* ConstraintSection = Cast<UMovieScene3DConstraintSection>(Section))
251         Объявляет — const FMovieSceneObjectBindingID& CurrentID = ConstraintSection->GetConstraintBindingID();
252         Если (CurrentID.IsValid())
254           Если (const FGuid* NewGuid = InSrcToDstBindingMap.Find(CurrentID.GetGuid()))
256             Вызывает ConstraintSection->Modify()
257             Вызывает ConstraintSection->SetConstraintBindingID(UE::MovieScene::FRelativeObjectBindingID(*NewGuid))
261       Иначе
261         Если (UMovieSceneAudioSection* AudioSection = Cast<UMovieSceneAudioSection>(Section))
263           Объявляет — FMovieSceneActorReferenceChannel& ActorRefChannel = const_cast<FMovieSceneActorReferenceChannel&>(AudioSection->GetAttachActorData());
264           Если (RemapActorReferenceChannel(InSrcToDstBindingMap, ActorRefChannel))
266             Вызывает AudioSection->Modify()
269         Иначе
269           Если (UMovieSceneActorReferenceSection* ActorRefSection = Cast<UMovieSceneActorReferenceSection>(Section))
271             Объявляет — FMovieSceneActorReferenceChannel& ActorRefChannel = const_cast<FMovieSceneActorReferenceChannel&>(ActorRefSection->GetActorReferenceData());
272             Если (RemapActorReferenceChannel(InSrcToDstBindingMap, ActorRefChannel))
274               Вызывает ActorRefSection->Modify()
```

<a id="sym-859873"></a>

## FCineAssemblySequencerUtilities::CreateCamera

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyToolsEditor/Private/Sequencer/CineAssemblySequencerUtilities.cpp, строка 282 · function

```
void FCineAssemblySequencerUtilities::CreateCamera(TSharedRef<ISequencer> Sequencer)
```

AST · строки 282–328

```
284 Объявляет — const FScopedTransaction Transaction(LOCTEXT("CreateCameraTransaction", "Create Camera"));
287 Объявляет — ACineCameraActor* NewCamera = NewObject<ACineCameraActor>();
290 Объявляет — UE::Sequencer::FCreateBindingParams Params;
291 Записывает в Params.bAllowCustomBinding значение true
292 Записывает в Params.bSpawnable значение true
293 Записывает в Params.bSetupDefaults значение true
294 Записывает в Params.BindingNameOverride значение TEXT("CineCameraActor")
296 Объявляет — const FGuid NewCameraID = FSequencerUtilities::CreateBinding(Sequencer, *NewCamera, Params);
298 Объявляет — UMovieSceneSequence* Sequence = Sequencer->GetFocusedMovieSceneSequence();
299 Объявляет — UMovieScene* MovieScene = Sequence ? Sequence->GetMovieScene() : nullptr;
300 Если (NewCameraID.IsValid() && MovieScene)
302   Если (ULevelSequenceEditorSubsystem* Subsystem = GEditor->GetEditorSubsystem<ULevelSequenceEditorSubsystem>())
304     Вызывает Subsystem->AddDefaultTracksForActor(Sequencer, *NewCamera, NewCameraID)
310   Объявляет — constexpr bool bCreateHandleIfMissing = false;
311   Объявляет — const FGuid DuplicateCameraID = Sequencer->GetHandleToObject(NewCamera, bCreateHandleIfMissing);
312   Если (DuplicateCameraID.IsValid())
314     Цикл — for (int32 PossessableIndex = 0; PossessableIndex < MovieScene->GetPossessableCount(); ++PossessableIndex)
316       Объявляет — FMovieScenePossessable& Possessable = MovieScene->GetPossessable(PossessableIndex);
317       Если (Possessable.GetParent() == DuplicateCameraID)
319         Вызывает Possessable.SetParent(NewCameraID, MovieScene)
323     Вызывает MovieScene->RemovePossessable(DuplicateCameraID)
326   Вызывает Sequencer->NotifyMovieSceneDataChanged(EMovieSceneDataChangeType::MovieSceneStructureItemAdded)
```

<a id="sym-859874"></a>

## FCineAssemblySequencerUtilities::ReplaceSubSequence

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyToolsEditor/Private/Sequencer/CineAssemblySequencerUtilities.cpp, строка 330 · function

```
void FCineAssemblySequencerUtilities::ReplaceSubSequence(UMovieSceneSubSection * InSubSection,UMovieSceneSequence * InSequence)
```

AST · строки 330–339

```
332 Если (InSubSection)
334   Объявляет — const bool bIsLocked = InSubSection->IsLocked();
335   Вызывает InSubSection->SetIsLocked(false)
336   Вызывает InSubSection->SetSequence(InSequence)
337   Вызывает InSubSection->SetIsLocked(bIsLocked)
```

<a id="sym-859875"></a>

## FCineAssemblySequencerUtilities::DuplicateMovieSceneContents

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyToolsEditor/Private/Sequencer/CineAssemblySequencerUtilities.cpp, строка 341 · function

```
void FCineAssemblySequencerUtilities::DuplicateMovieSceneContents(UMovieSceneSequence * InSrcSequence,UMovieSceneSequence * InDstSequence)
```

AST · строки 341–370

```
343 Объявляет — using namespace UE::CineAssemblyTools::Private;
345 Если (!InSrcSequence || !InDstSequence)
347   Завершает вызов без значения
350 Объявляет — TArray<UMovieSceneTrack*> PastedTracks;
351 Вызывает DuplicateTracks(InSrcSequence, InDstSequence, PastedTracks)
353 Объявляет — TArray<FMovieSceneBindingProxy> PastedBindings;
354 Объявляет — TMap<FGuid, FGuid> SrcToDstBindingMap;
355 Вызывает DuplicateBindings(InSrcSequence, InDstSequence, PastedBindings, SrcToDstBindingMap)
358 Если (UMovieScene* TargetMovieScene = InDstSequence->GetMovieScene())
360   Перебор — for (const FMovieSceneBindingProxy& BindingProxy : PastedBindings)
362     Если (const FMovieSceneBinding* Binding = TargetMovieScene->FindBinding(BindingProxy.BindingID))
364       Вызывает PastedTracks.Append(Binding->GetTracks())
369 Вызывает ReassignBindingIDs(SrcToDstBindingMap, PastedTracks)
```

<a id="sym-859876"></a>

## FCineAssemblySequencerUtilities::CreateCamera

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyToolsEditor/Private/Sequencer/CineAssemblySequencerUtilities.h, строка 16 · prototype

```
void FCineAssemblySequencerUtilities::CreateCamera(TSharedRef<ISequencer> Sequencer)
```

[Разбор связанной реализации](symbols-0860.md#sym-859873)

Комментарий исходника

```
Create a new spawnable camera binding without actually spawning a camera
```

<a id="sym-859877"></a>

## FCineAssemblySequencerUtilities::ReplaceSubSequence

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyToolsEditor/Private/Sequencer/CineAssemblySequencerUtilities.h, строка 22 · prototype

```
void FCineAssemblySequencerUtilities::ReplaceSubSequence(UMovieSceneSubSection * InSubSection,UMovieSceneSequence * InSequence)
```

[Разбор связанной реализации](symbols-0860.md#sym-859874)

Комментарий исходника

```
Replace the Sequence in the input SubSection with the input Sequence
If needed, the SubSection will be first unlocked to ensure the assignment is succesful, and then its original lock status is restored.
```

<a id="sym-859878"></a>

## FCineAssemblySequencerUtilities::DuplicateMovieSceneContents

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyToolsEditor/Private/Sequencer/CineAssemblySequencerUtilities.h, строка 29 · prototype

```
void FCineAssemblySequencerUtilities::DuplicateMovieSceneContents(UMovieSceneSequence * InSrcSequence,UMovieSceneSequence * InDstSequence)
```

[Разбор связанной реализации](symbols-0860.md#sym-859875)

Комментарий исходника

```
Copy every root track and binding from InSrcSequence's MovieScene into InDstSequence's MovieScene.
Tracks are deep-duplicated and Bindings are recreated with fresh GUIDs.
Any relevant binding references are reassigned to the new GUIDs in the InDstSequence.
```

<a id="sym-859879"></a>

## UE::CineAssemblyTools::Private::ApplyOverride

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyToolsEditor/Private/Sequencer/MovieSceneSubAssemblySectionCustomization.cpp, строка 25 · function

```
void UE::CineAssemblyTools::Private::ApplyOverride(UMovieSceneSubAssemblySection * Section,const FString & Key,const FString & NewStringValue,const FString & DefaultStringValue)
```

AST · строки 25–36

```
27 Вызывает Section->Modify()
28 Если (NewStringValue == DefaultStringValue)
30   Вызывает Section->MetadataOverrides.Remove(Key)
32 Иначе
34   Вызывает Section->MetadataOverrides.Add(Key, NewStringValue)
```

<a id="sym-859880"></a>

## UE::CineAssemblyTools::Private::MakeStringValueWidget

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyToolsEditor/Private/Sequencer/MovieSceneSubAssemblySectionCustomization.cpp, строка 39 · function

```
TSharedRef<SWidget> UE::CineAssemblyTools::Private::MakeStringValueWidget(UMovieSceneSubAssemblySection * Section,const FAssemblyMetadataDesc & MetadataDesc)
```

AST · строки 39–83

```
41 Если (!MetadataDesc.bEvaluateTokens)
43   Возвращает SNew(SEditableTextBox) .Font(FAppStyle::GetFontStyle(TEXT("PropertyWindow.NormalFont"))) .Text_Lambda([Section, MetadataDesc]() { const FString DefaultValue = MetadataDesc.DefaultValue.IsType<FString>() ? MetadataDesc.DefaultValue.Get<FString>() : FString(); if (const FString* Override = Section->MetadataOverrides.Find(MetadataDesc.Key)) { return FText::FromString(*Override); } return FText::FromString(DefaultValue); }) .OnTextCommitted_Lambda([Section, MetadataDesc](const FText& InText, ETextCommit::Type) { const FString DefaultValue = MetadataDesc.DefaultValue.IsType<FString>() ? MetadataDesc.DefaultValue.Get<FString>() : FString(); ApplyOverride(Section, MetadataDesc.Key, InText.ToString(), DefaultValue); })
60 Иначе
62   Объявляет — FNamingTokenFilterArgs FilterArgs;
63   Вызывает FilterArgs.AdditionalNamespacesToInclude.Add(UCineAssemblyNamingTokens::TokenNamespace)
65   Возвращает SNew(SNamingTokensEditableTextBox) .ShouldEvaluateTokens(false) .FilterArgs(FilterArgs) .Text_Lambda([Section, MetadataDesc]() { const FString DefaultValue = MetadataDesc.DefaultValue.IsType<FString>() ? MetadataDesc.DefaultValue.Get<FString>() : FString(); if (const FString* Override = Section->MetadataOverrides.Find(MetadataDesc.Key)) { return FText::FromString(*Override); } return FText::FromString(DefaultValue); }) .OnTextCommitted_Lambda([Section, MetadataDesc](const FText& InText, ETextCommit::Type) { const FString DefaultValue = MetadataDesc.DefaultValue.IsType<FString>() ? MetadataDesc.DefaultValue.Get<FString>() : FString(); ApplyOverride(Section, MetadataDesc.Key, InText.ToString(), DefaultValue); })
```

<a id="sym-859881"></a>

## UE::CineAssemblyTools::Private::MakeStringValueWidget::__anona1b6c7610102

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyToolsEditor/Private/Sequencer/MovieSceneSubAssemblySectionCustomization.cpp, строка 46 · function

```
UE::CineAssemblyTools::Private::MakeStringValueWidget::__anona1b6c7610102()
```

Лямбда AST · строки 46–53

```
45 Захват лямбды — [Section, MetadataDesc]
47 Объявляет — const FString DefaultValue = MetadataDesc.DefaultValue.IsType<FString>() ? MetadataDesc.DefaultValue.Get<FString>() : FString();
48 Если (const FString* Override = Section->MetadataOverrides.Find(MetadataDesc.Key))
50   Возвращает FText::FromString(*Override)
52 Возвращает FText::FromString(DefaultValue)
```

<a id="sym-859882"></a>

## UE::CineAssemblyTools::Private::MakeStringValueWidget::__anona1b6c7610202

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyToolsEditor/Private/Sequencer/MovieSceneSubAssemblySectionCustomization.cpp, строка 55 · function

```
UE::CineAssemblyTools::Private::MakeStringValueWidget::__anona1b6c7610202(const FText& InText, ETextCommit::Type)
```

Лямбда AST · строки 55–58

```
54 Захват лямбды — [Section, MetadataDesc]
56 Объявляет — const FString DefaultValue = MetadataDesc.DefaultValue.IsType<FString>() ? MetadataDesc.DefaultValue.Get<FString>() : FString();
57 Вызывает ApplyOverride(Section, MetadataDesc.Key, InText.ToString(), DefaultValue)
```

<a id="sym-859883"></a>

## UE::CineAssemblyTools::Private::MakeStringValueWidget::__anona1b6c7610302

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyToolsEditor/Private/Sequencer/MovieSceneSubAssemblySectionCustomization.cpp, строка 69 · function

```
UE::CineAssemblyTools::Private::MakeStringValueWidget::__anona1b6c7610302()
```

Лямбда AST · строки 69–76

```
68 Захват лямбды — [Section, MetadataDesc]
70 Объявляет — const FString DefaultValue = MetadataDesc.DefaultValue.IsType<FString>() ? MetadataDesc.DefaultValue.Get<FString>() : FString();
71 Если (const FString* Override = Section->MetadataOverrides.Find(MetadataDesc.Key))
73   Возвращает FText::FromString(*Override)
75 Возвращает FText::FromString(DefaultValue)
```

<a id="sym-859884"></a>

## UE::CineAssemblyTools::Private::MakeStringValueWidget::__anona1b6c7610402

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyToolsEditor/Private/Sequencer/MovieSceneSubAssemblySectionCustomization.cpp, строка 78 · function

```
UE::CineAssemblyTools::Private::MakeStringValueWidget::__anona1b6c7610402(const FText& InText, ETextCommit::Type)
```

Лямбда AST · строки 78–81

```
77 Захват лямбды — [Section, MetadataDesc]
79 Объявляет — const FString DefaultValue = MetadataDesc.DefaultValue.IsType<FString>() ? MetadataDesc.DefaultValue.Get<FString>() : FString();
80 Вызывает ApplyOverride(Section, MetadataDesc.Key, InText.ToString(), DefaultValue)
```

<a id="sym-859885"></a>

## FSubAssemblySectionDetailCustomization::MakeInstance

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyToolsEditor/Private/Sequencer/MovieSceneSubAssemblySectionCustomization.cpp, строка 86 · function

```
TSharedRef<IDetailCustomization> FSubAssemblySectionDetailCustomization::MakeInstance()
```

AST · строки 86–89

```
88 Возвращает MakeShared<FSubAssemblySectionDetailCustomization>()
```

<a id="sym-859886"></a>

## FSubAssemblySectionDetailCustomization::CustomizeDetails

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyToolsEditor/Private/Sequencer/MovieSceneSubAssemblySectionCustomization.cpp, строка 91 · function

```
void FSubAssemblySectionDetailCustomization::CustomizeDetails(IDetailLayoutBuilder & DetailBuilder)
```

AST · строки 91–192

```
93 Объявляет — TArray<TWeakObjectPtr<>> CustomizedObjects;
94 Вызывает DetailBuilder.GetObjectsBeingCustomized(CustomizedObjects)
95 Если (CustomizedObjects.Num() != 1)
97   Завершает вызов без значения
100 Объявляет — UMovieSceneSubAssemblySection* SubAssemblySection = Cast<UMovieSceneSubAssemblySection>(CustomizedObjects[0]);
101 Если (!SubAssemblySection)
103   Завершает вызов без значения
107 Объявляет — constexpr int32 SectionSortOrder = 1000;
108 Объявляет — constexpr int32 SequenceSortOrder = 1001;
109 Объявляет — constexpr int32 MetadataSortOrder = 1002;
111 Объявляет — IDetailCategoryBuilder& SectionCategory = DetailBuilder.EditCategory("Section");
112 Объявляет — IDetailCategoryBuilder& SequenceCategory = DetailBuilder.EditCategory("Sequence");
114 Вызывает SectionCategory.SetSortOrder(SectionSortOrder)
115 Вызывает SequenceCategory.SetSortOrder(SequenceSortOrder)
118 Если (SubAssemblySection->IsTemplateSection())
120   Объявляет — IDetailCategoryBuilder& MetadataCategory = DetailBuilder.EditCategory("MetadataOverrides", LOCTEXT("MetadataOverridesCategory", "Metadata Overrides"));
121   Вызывает MetadataCategory.SetSortOrder(MetadataSortOrder)
123   Если (const UCineAssemblySchema* Schema = SubAssemblySection->GetTemplateSchema())
125     Перебор — for (const FAssemblyMetadataDesc& MetadataDesc : Schema->AssemblyMetadata)
127       Вызывает AddMetadataOverrideRow(MetadataCategory, SubAssemblySection, MetadataDesc)
133 Объявляет — TSharedRef<IPropertyHandle> LabelPropertyHandle = DetailBuilder.GetProperty(GET_MEMBER_NAME_CHECKED(UMovieSceneSubAssemblySection, Label));
134 Вызывает SequenceCategory.AddProperty(LabelPropertyHandle)
139 Объявляет — TSharedRef<IPropertyHandle> SectionTypePropertyHandle = DetailBuilder.GetProperty(GET_MEMBER_NAME_CHECKED(UMovieSceneSubAssemblySection, SectionType));
140 Объявляет — IDetailPropertyRow& SectionTypePropertyRow = SequenceCategory.AddProperty(SectionTypePropertyHandle);
141 Вызывает SectionTypePropertyRow.IsEnabled(TAttribute<bool>::CreateLambda([SubAssemblySection]() { UMovieSceneSequence* Sequence = Cast<UMovieSceneSequence>(SubAssemblySection->GetAssemblyTemplate()); return (SubAssemblySection->SectionType == ESubAssemblySectionType::Reference) || (Sequence != nullptr) ? true : false; }))
149 Объявляет — TSharedRef<IPropertyHandle> SubSequencePropertyHandle = DetailBuilder.GetProperty(FName(TEXT("SubSequence")), UMovieSceneSubSection::StaticClass());
150 Объявляет — IDetailPropertyRow& SubSequencePropertyRow = SequenceCategory.AddProperty(SubSequencePropertyHandle);
151 Вызывает SubSequencePropertyRow.Visibility(TAttribute<EVisibility>::CreateLambda([SubAssemblySection]() { return (SubAssemblySection->SectionType != ESubAssemblySectionType::Template) ? EVisibility::Visible : EVisibility::Collapsed; }))
157 Объявляет — TSharedRef<IPropertyHandle> AssemblyTemplatePropertyHandle = DetailBuilder.GetProperty(UMovieSceneSubAssemblySection::AssemblyTemplatePropertyName);
158 Объявляет — IDetailPropertyRow& AssemblyTemplatePropertyRow = SequenceCategory.AddProperty(AssemblyTemplatePropertyHandle);
159 Вызывает AssemblyTemplatePropertyRow.Visibility(TAttribute<EVisibility>::CreateLambda([SubAssemblySection]() { return (SubAssemblySection->SectionType == ESubAssemblySectionType::Template) ? EVisibility::Visible : EVisibility::Collapsed; }))
164 Объявляет — const UCineAssemblySchema* OwningSchema = SubAssemblySection ? SubAssemblySection->GetTypedOuter<UCineAssemblySchema>() : nullptr;
167 Операция — AssemblyTemplatePropertyRow.CustomWidget() .NameContent() [ AssemblyTemplatePropertyHandle->CreatePropertyNameWidget() ] .ValueContent() [ SNew(SObjectPropertyEntryBox) .AllowedClass(UObject::StaticClass()) .ThumbnailPool(DetailBuilder.GetThumbnailPool()) .AllowCreate(true) .OnShouldFilterAsset_Lambda([this, OwningSchema](const FAssetData& InAssetData) { return OnShouldFilterAsset(InAssetData, OwningSchema); }) .ObjectPath_Lambda([SubAssemblySection]() { return (SubAssemblySection->GetAssemblyTemplate()) ? SubAssemblySection->GetAssemblyTemplate()->GetPathName() : TEXT(""); }) .OnObjectChanged_Lambda([SubAssemblySection](const FAssetData& InAssetData) { SubAssemblySection->Modify(); SubAssemblySection->SetAssemblyTemplate(InAssetData.GetAsset()); }) ]
```

<a id="sym-859887"></a>

## FSubAssemblySectionDetailCustomization::CustomizeDetails::__anona1b6c7610502

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyToolsEditor/Private/Sequencer/MovieSceneSubAssemblySectionCustomization.cpp, строка 142 · function

```
FSubAssemblySectionDetailCustomization::CustomizeDetails::__anona1b6c7610502()
```

Лямбда AST · строки 142–145

```
141 Захват лямбды — [SubAssemblySection]
143 Объявляет — UMovieSceneSequence* Sequence = Cast<UMovieSceneSequence>(SubAssemblySection->GetAssemblyTemplate());
144 Возвращает (SubAssemblySection->SectionType == ESubAssemblySectionType::Reference) || (Sequence != nullptr) ? true : false
```

<a id="sym-859888"></a>

## FSubAssemblySectionDetailCustomization::CustomizeDetails::__anona1b6c7610602

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyToolsEditor/Private/Sequencer/MovieSceneSubAssemblySectionCustomization.cpp, строка 152 · function

```
FSubAssemblySectionDetailCustomization::CustomizeDetails::__anona1b6c7610602()
```

Лямбда AST · строки 152–154

```
151 Захват лямбды — [SubAssemblySection]
153 Возвращает (SubAssemblySection->SectionType != ESubAssemblySectionType::Template) ? EVisibility::Visible : EVisibility::Collapsed
```

<a id="sym-859889"></a>

## FSubAssemblySectionDetailCustomization::CustomizeDetails::__anona1b6c7610702

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyToolsEditor/Private/Sequencer/MovieSceneSubAssemblySectionCustomization.cpp, строка 160 · function

```
FSubAssemblySectionDetailCustomization::CustomizeDetails::__anona1b6c7610702()
```

Лямбда AST · строки 160–162

```
159 Захват лямбды — [SubAssemblySection]
161 Возвращает (SubAssemblySection->SectionType == ESubAssemblySectionType::Template) ? EVisibility::Visible : EVisibility::Collapsed
```

<a id="sym-859890"></a>

## FSubAssemblySectionDetailCustomization::CustomizeDetails::__anona1b6c7610802

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyToolsEditor/Private/Sequencer/MovieSceneSubAssemblySectionCustomization.cpp, строка 179 · function

```
FSubAssemblySectionDetailCustomization::CustomizeDetails::__anona1b6c7610802(const FAssetData& InAssetData)
```

Лямбда AST · строки 179–181

```
178 Захват лямбды — [this, OwningSchema]
180 Возвращает OnShouldFilterAsset(InAssetData, OwningSchema)
```

<a id="sym-859891"></a>

## FSubAssemblySectionDetailCustomization::CustomizeDetails::__anona1b6c7610902

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyToolsEditor/Private/Sequencer/MovieSceneSubAssemblySectionCustomization.cpp, строка 183 · function

```
FSubAssemblySectionDetailCustomization::CustomizeDetails::__anona1b6c7610902()
```

Лямбда AST · строки 183–185

```
182 Захват лямбды — [SubAssemblySection]
184 Возвращает (SubAssemblySection->GetAssemblyTemplate()) ? SubAssemblySection->GetAssemblyTemplate()->GetPathName() : TEXT("")
```

<a id="sym-859892"></a>

## FSubAssemblySectionDetailCustomization::CustomizeDetails::__anona1b6c7610a02

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyToolsEditor/Private/Sequencer/MovieSceneSubAssemblySectionCustomization.cpp, строка 187 · function

```
FSubAssemblySectionDetailCustomization::CustomizeDetails::__anona1b6c7610a02(const FAssetData& InAssetData)
```

Лямбда AST · строки 187–190

```
186 Захват лямбды — [SubAssemblySection]
188 Вызывает SubAssemblySection->Modify()
189 Вызывает SubAssemblySection->SetAssemblyTemplate(InAssetData.GetAsset())
```

<a id="sym-859893"></a>

## FSubAssemblySectionDetailCustomization::OnShouldFilterAsset

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyToolsEditor/Private/Sequencer/MovieSceneSubAssemblySectionCustomization.cpp, строка 194 · function

```
bool FSubAssemblySectionDetailCustomization::OnShouldFilterAsset(const FAssetData & InAssetData,const UCineAssemblySchema * OwningSchema)
```

AST · строки 194–211

```
197 Если ((InAssetData.GetClass() != ULevelSequence::StaticClass()) && (InAssetData.GetClass() != UCineAssembly::StaticClass()) && (InAssetData.GetClass() != UCineAssemblySchema::StaticClass()))
201   Возвращает true
205 Если (OwningSchema && InAssetData.GetSoftObjectPath() == FSoftObjectPath(OwningSchema))
207   Возвращает true
210 Возвращает false
```

<a id="sym-859894"></a>

## FSubAssemblySectionDetailCustomization::AddMetadataOverrideRow

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyToolsEditor/Private/Sequencer/MovieSceneSubAssemblySectionCustomization.cpp, строка 213 · function

```
void FSubAssemblySectionDetailCustomization::AddMetadataOverrideRow(IDetailCategoryBuilder & Category,UMovieSceneSubAssemblySection * Section,const FAssemblyMetadataDesc & MetadataDesc)
```

AST · строки 213–346

```
215 Объявляет — using namespace UE::CineAssemblyTools::Private;
217 Если (MetadataDesc.Key.IsEmpty())
219   Завершает вызов без значения
222 Объявляет — TSharedRef<SWidget> ValueWidget = SNullWidget::NullWidget;
224 Выбор ветви — switch (MetadataDesc.Type)
226   Ветка ECineAssemblyMetadataType::String
227     Записывает в ValueWidget значение MakeStringValueWidget(Section, MetadataDesc)
228     Выходит из ближайшего цикла или switch — break;
229   Ветка ECineAssemblyMetadataType::Bool
230     Записывает в ValueWidget значение SNew(SCheckBox) .IsChecked_Lambda([Section, MetadataDesc]() { const bool DefaultValue = MetadataDesc.DefaultValue.IsType<bool>() ? MetadataDesc.DefaultValue.Get<bool>() : false; const bool bValue = Section->MetadataOverrides.Contains(MetadataDesc.Key) ? Section->MetadataOverrides[MetadataDesc.Key].ToBool() : DefaultValue; return bValue ? ECheckBoxState::Checked : ECheckBoxState::Unchecked; }) .OnCheckStateChanged_Lambda([Section, MetadataDesc](ECheckBoxState CheckBoxState) { const bool DefaultValue = MetadataDesc.DefaultValue.IsType<bool>() ? MetadataDesc.DefaultValue.Get<bool>() : false; const bool bNewValue = (CheckBoxState == ECheckBoxState::Checked); ApplyOverride(Section, MetadataDesc.Key, bNewValue ? TEXT("true") : TEXT("false"), DefaultValue ? TEXT("true") : TEXT("false")); })
243     Выходит из ближайшего цикла или switch — break;
244   Ветка ECineAssemblyMetadataType::Integer
245     Записывает в ValueWidget значение SNew(SNumericEntryBox<int32>) .Font(FAppStyle::GetFontStyle(TEXT("PropertyWindow.NormalFont"))) .Value_Lambda([Section, MetadataDesc]() { const int32 DefaultValue = MetadataDesc.DefaultValue.IsType<int32>() ? MetadataDesc.DefaultValue.Get<int32>() : 0; if (const FString* Override = Section->MetadataOverrides.Find(MetadataDesc.Key)) { return FCString::Atoi(**Override); } return DefaultValue; }) .OnValueCommitted_Lambda([Section, MetadataDesc](int32 InValue, ETextCommit::Type) { const int32 DefaultValue = MetadataDesc.DefaultValue.IsType<int32>() ? MetadataDesc.DefaultValue.Get<int32>() : 0; ApplyOverride(Section, MetadataDesc.Key, LexToString(InValue), LexToString(DefaultValue)); })
261     Выходит из ближайшего цикла или switch — break;
262   Ветка ECineAssemblyMetadataType::Float
263     Записывает в ValueWidget значение SNew(SNumericEntryBox<float>) .Font(FAppStyle::GetFontStyle(TEXT("PropertyWindow.NormalFont"))) .Value_Lambda([Section, MetadataDesc]() { const float DefaultValue = MetadataDesc.DefaultValue.IsType<float>() ? MetadataDesc.DefaultValue.Get<float>() : 0.0f; if (const FString* Override = Section->MetadataOverrides.Find(MetadataDesc.Key)) { return FCString::Atof(**Override); } return DefaultValue; }) .OnValueCommitted_Lambda([Section, MetadataDesc](float InValue, ETextCommit::Type) { const float DefaultValue = MetadataDesc.DefaultValue.IsType<float>() ? MetadataDesc.DefaultValue.Get<float>() : 0.0f; ApplyOverride(Section, MetadataDesc.Key, LexToString(InValue), LexToString(DefaultValue)); })
279     Выходит из ближайшего цикла или switch — break;
280   Ветка ECineAssemblyMetadataType::AssetPath
281     Записывает в ValueWidget значение SNew(SObjectPropertyEntryBox) .AllowedClass(!MetadataDesc.AssetClass.IsNull() ? MetadataDesc.AssetClass.ResolveClass() : UObject::StaticClass()) .AllowCreate(false) .ObjectPath_Lambda([Section, MetadataDesc]() { const FString DefaultValue = MetadataDesc.DefaultValue.IsType<FString>() ? MetadataDesc.DefaultValue.Get<FString>() : FString(); if (const FString* Override = Section->MetadataOverrides.Find(MetadataDesc.Key)) { return *Override; } return DefaultValue; }) .OnObjectChanged_Lambda([Section, MetadataDesc](const FAssetData& InAssetData) { const FString DefaultValue = MetadataDesc.DefaultValue.IsType<FString>() ? MetadataDesc.DefaultValue.Get<FString>() : FString(); ApplyOverride(Section, MetadataDesc.Key, InAssetData.GetObjectPathString(), DefaultValue); })
298     Выходит из ближайшего цикла или switch — break;
299   Ветка ECineAssemblyMetadataType::CineAssembly
300     Записывает в ValueWidget значение SNew(SObjectPropertyEntryBox) .AllowedClass(UCineAssembly::StaticClass()) .AllowCreate(false) .OnShouldFilterAsset_Lambda([SchemaType = MetadataDesc.SchemaType](const FAssetData& InAssetData) { if (!SchemaType.IsValid()) { return false; } const FAssetDataTagMapSharedView::FFindTagResult AssemblyType = InAssetData.TagsAndValues.FindTag(UCineAssembly::AssetRegistryTag_AssemblyType); if (AssemblyType.IsSet()) { return !AssemblyType.GetValue().Equals(SchemaType.GetAssetName()); } return true; }) .ObjectPath_Lambda([Section, MetadataDesc]() { const FString DefaultValue = MetadataDesc.DefaultValue.IsType<FString>() ? MetadataDesc.DefaultValue.Get<FString>() : FString(); if (const FString* Override = Section->MetadataOverrides.Find(MetadataDesc.Key)) { return *Override; } return DefaultValue; }) .OnObjectChanged_Lambda([Section, MetadataDesc](const FAssetData& InAssetData) { const FString DefaultValue = MetadataDesc.DefaultValue.IsType<FString>() ? MetadataDesc.DefaultValue.Get<FString>() : FString(); ApplyOverride(Section, MetadataDesc.Key, InAssetData.GetObjectPathString(), DefaultValue); })
330     Выходит из ближайшего цикла или switch — break;
331   Ветка default
332     Вызывает checkNoEntry()
335 Операция — Category.AddCustomRow(FText::FromString(MetadataDesc.Key)) .NameContent() [ SNew(STextBlock) .Font(FAppStyle::GetFontStyle(TEXT("PropertyWindow.NormalFont"))) .Text(FText::FromString(MetadataDesc.Key)) ] .ValueContent() [ ValueWidget ]
```

<a id="sym-859895"></a>

## FSubAssemblySectionDetailCustomization::AddMetadataOverrideRow::__anona1b6c7610b02

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyToolsEditor/Private/Sequencer/MovieSceneSubAssemblySectionCustomization.cpp, строка 232 · function

```
FSubAssemblySectionDetailCustomization::AddMetadataOverrideRow::__anona1b6c7610b02()
```

Лямбда AST · строки 232–236

```
231 Захват лямбды — [Section, MetadataDesc]
233 Объявляет — const bool DefaultValue = MetadataDesc.DefaultValue.IsType<bool>() ? MetadataDesc.DefaultValue.Get<bool>() : false;
234 Объявляет — const bool bValue = Section->MetadataOverrides.Contains(MetadataDesc.Key) ? Section->MetadataOverrides[MetadataDesc.Key].ToBool() : DefaultValue;
235 Возвращает bValue ? ECheckBoxState::Checked : ECheckBoxState::Unchecked
```

<a id="sym-859896"></a>

## FSubAssemblySectionDetailCustomization::AddMetadataOverrideRow::__anona1b6c7610c02

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyToolsEditor/Private/Sequencer/MovieSceneSubAssemblySectionCustomization.cpp, строка 238 · function

```
FSubAssemblySectionDetailCustomization::AddMetadataOverrideRow::__anona1b6c7610c02(ECheckBoxState CheckBoxState)
```

Лямбда AST · строки 238–242

```
237 Захват лямбды — [Section, MetadataDesc]
239 Объявляет — const bool DefaultValue = MetadataDesc.DefaultValue.IsType<bool>() ? MetadataDesc.DefaultValue.Get<bool>() : false;
240 Объявляет — const bool bNewValue = (CheckBoxState == ECheckBoxState::Checked);
241 Вызывает ApplyOverride(Section, MetadataDesc.Key, bNewValue ? TEXT("true") : TEXT("false"), DefaultValue ? TEXT("true") : TEXT("false"))
```

<a id="sym-859897"></a>

## FSubAssemblySectionDetailCustomization::AddMetadataOverrideRow::__anona1b6c7610d02

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyToolsEditor/Private/Sequencer/MovieSceneSubAssemblySectionCustomization.cpp, строка 248 · function

```
FSubAssemblySectionDetailCustomization::AddMetadataOverrideRow::__anona1b6c7610d02()
```

Лямбда AST · строки 248–255

```
247 Захват лямбды — [Section, MetadataDesc]
249 Объявляет — const int32 DefaultValue = MetadataDesc.DefaultValue.IsType<int32>() ? MetadataDesc.DefaultValue.Get<int32>() : 0;
250 Если (const FString* Override = Section->MetadataOverrides.Find(MetadataDesc.Key))
252   Возвращает FCString::Atoi(**Override)
254 Возвращает DefaultValue
```

<a id="sym-859898"></a>

## FSubAssemblySectionDetailCustomization::AddMetadataOverrideRow::__anona1b6c7610e02

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyToolsEditor/Private/Sequencer/MovieSceneSubAssemblySectionCustomization.cpp, строка 257 · function

```
FSubAssemblySectionDetailCustomization::AddMetadataOverrideRow::__anona1b6c7610e02(int32 InValue, ETextCommit::Type)
```

Лямбда AST · строки 257–260

```
256 Захват лямбды — [Section, MetadataDesc]
258 Объявляет — const int32 DefaultValue = MetadataDesc.DefaultValue.IsType<int32>() ? MetadataDesc.DefaultValue.Get<int32>() : 0;
259 Вызывает ApplyOverride(Section, MetadataDesc.Key, LexToString(InValue), LexToString(DefaultValue))
```

<a id="sym-859899"></a>

## FSubAssemblySectionDetailCustomization::AddMetadataOverrideRow::__anona1b6c7610f02

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyToolsEditor/Private/Sequencer/MovieSceneSubAssemblySectionCustomization.cpp, строка 266 · function

```
FSubAssemblySectionDetailCustomization::AddMetadataOverrideRow::__anona1b6c7610f02()
```

Лямбда AST · строки 266–273

```
265 Захват лямбды — [Section, MetadataDesc]
267 Объявляет — const float DefaultValue = MetadataDesc.DefaultValue.IsType<float>() ? MetadataDesc.DefaultValue.Get<float>() : 0.0f;
268 Если (const FString* Override = Section->MetadataOverrides.Find(MetadataDesc.Key))
270   Возвращает FCString::Atof(**Override)
272 Возвращает DefaultValue
```

<a id="sym-859900"></a>

## FSubAssemblySectionDetailCustomization::AddMetadataOverrideRow::__anona1b6c7611002

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyToolsEditor/Private/Sequencer/MovieSceneSubAssemblySectionCustomization.cpp, строка 275 · function

```
FSubAssemblySectionDetailCustomization::AddMetadataOverrideRow::__anona1b6c7611002(float InValue, ETextCommit::Type)
```

Лямбда AST · строки 275–278

```
274 Захват лямбды — [Section, MetadataDesc]
276 Объявляет — const float DefaultValue = MetadataDesc.DefaultValue.IsType<float>() ? MetadataDesc.DefaultValue.Get<float>() : 0.0f;
277 Вызывает ApplyOverride(Section, MetadataDesc.Key, LexToString(InValue), LexToString(DefaultValue))
```

<a id="sym-859901"></a>

## FSubAssemblySectionDetailCustomization::AddMetadataOverrideRow::__anona1b6c7611102

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyToolsEditor/Private/Sequencer/MovieSceneSubAssemblySectionCustomization.cpp, строка 285 · function

```
FSubAssemblySectionDetailCustomization::AddMetadataOverrideRow::__anona1b6c7611102()
```

Лямбда AST · строки 285–292

```
284 Захват лямбды — [Section, MetadataDesc]
286 Объявляет — const FString DefaultValue = MetadataDesc.DefaultValue.IsType<FString>() ? MetadataDesc.DefaultValue.Get<FString>() : FString();
287 Если (const FString* Override = Section->MetadataOverrides.Find(MetadataDesc.Key))
289   Возвращает *Override
291 Возвращает DefaultValue
```

<a id="sym-859902"></a>

## FSubAssemblySectionDetailCustomization::AddMetadataOverrideRow::__anona1b6c7611202

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyToolsEditor/Private/Sequencer/MovieSceneSubAssemblySectionCustomization.cpp, строка 294 · function

```
FSubAssemblySectionDetailCustomization::AddMetadataOverrideRow::__anona1b6c7611202(const FAssetData& InAssetData)
```

Лямбда AST · строки 294–297

```
293 Захват лямбды — [Section, MetadataDesc]
295 Объявляет — const FString DefaultValue = MetadataDesc.DefaultValue.IsType<FString>() ? MetadataDesc.DefaultValue.Get<FString>() : FString();
296 Вызывает ApplyOverride(Section, MetadataDesc.Key, InAssetData.GetObjectPathString(), DefaultValue)
```

<a id="sym-859903"></a>

## FSubAssemblySectionDetailCustomization::AddMetadataOverrideRow::__anona1b6c7611302

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyToolsEditor/Private/Sequencer/MovieSceneSubAssemblySectionCustomization.cpp, строка 304 · function

```
FSubAssemblySectionDetailCustomization::AddMetadataOverrideRow::__anona1b6c7611302(const FAssetData& InAssetData)
```

Лямбда AST · строки 304–315

```
303 Захват лямбды — [SchemaType = MetadataDesc.SchemaType]
305 Если (!SchemaType.IsValid())
307   Возвращает false
309 Объявляет — const FAssetDataTagMapSharedView::FFindTagResult AssemblyType = InAssetData.TagsAndValues.FindTag(UCineAssembly::AssetRegistryTag_AssemblyType);
310 Если (AssemblyType.IsSet())
312   Возвращает !AssemblyType.GetValue().Equals(SchemaType.GetAssetName())
314 Возвращает true
```

<a id="sym-859904"></a>

## FSubAssemblySectionDetailCustomization::AddMetadataOverrideRow::__anona1b6c7611402

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyToolsEditor/Private/Sequencer/MovieSceneSubAssemblySectionCustomization.cpp, строка 317 · function

```
FSubAssemblySectionDetailCustomization::AddMetadataOverrideRow::__anona1b6c7611402()
```

Лямбда AST · строки 317–324

```
316 Захват лямбды — [Section, MetadataDesc]
318 Объявляет — const FString DefaultValue = MetadataDesc.DefaultValue.IsType<FString>() ? MetadataDesc.DefaultValue.Get<FString>() : FString();
319 Если (const FString* Override = Section->MetadataOverrides.Find(MetadataDesc.Key))
321   Возвращает *Override
323 Возвращает DefaultValue
```

<a id="sym-859905"></a>

## FSubAssemblySectionDetailCustomization::AddMetadataOverrideRow::__anona1b6c7611502

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyToolsEditor/Private/Sequencer/MovieSceneSubAssemblySectionCustomization.cpp, строка 326 · function

```
FSubAssemblySectionDetailCustomization::AddMetadataOverrideRow::__anona1b6c7611502(const FAssetData& InAssetData)
```

Лямбда AST · строки 326–329

```
325 Захват лямбды — [Section, MetadataDesc]
327 Объявляет — const FString DefaultValue = MetadataDesc.DefaultValue.IsType<FString>() ? MetadataDesc.DefaultValue.Get<FString>() : FString();
328 Вызывает ApplyOverride(Section, MetadataDesc.Key, InAssetData.GetObjectPathString(), DefaultValue)
```

<a id="sym-859906"></a>

## FSubAssemblySectionDetailCustomization::MakeInstance

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyToolsEditor/Private/Sequencer/MovieSceneSubAssemblySectionCustomization.h, строка 18 · prototype

```
TSharedRef<IDetailCustomization> FSubAssemblySectionDetailCustomization::MakeInstance()
```

[Разбор связанной реализации](symbols-0860.md#sym-859885)

Комментарий исходника

```
Makes a new instance of this customization for a specific detail view requesting it
```

<a id="sym-859907"></a>

## FSubAssemblySectionDetailCustomization::CustomizeDetails

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyToolsEditor/Private/Sequencer/MovieSceneSubAssemblySectionCustomization.h, строка 21 · prototype

```
void FSubAssemblySectionDetailCustomization::CustomizeDetails(IDetailLayoutBuilder & DetailBuilder)
```

[Разбор связанной реализации](symbols-0860.md#sym-859886)

Комментарий исходника

```
Makes a new instance of this customization for a specific detail view requesting it */
static TSharedRef<IDetailCustomization> MakeInstance();

//~ Begin IDetailCustomization interface
```

<a id="sym-859908"></a>

## FSubAssemblySectionDetailCustomization::OnShouldFilterAsset

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyToolsEditor/Private/Sequencer/MovieSceneSubAssemblySectionCustomization.h, строка 26 · prototype

```
bool FSubAssemblySectionDetailCustomization::OnShouldFilterAsset(const FAssetData & InAssetData,const UCineAssemblySchema * OwningSchema)
```

[Разбор связанной реализации](symbols-0860.md#sym-859893)

Комментарий исходника

```
Determines whether the input asset should be filtered out of the Assembly Template asset picker
```

<a id="sym-859909"></a>

## FSubAssemblySectionDetailCustomization::AddMetadataOverrideRow

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyToolsEditor/Private/Sequencer/MovieSceneSubAssemblySectionCustomization.h, строка 29 · prototype

```
void FSubAssemblySectionDetailCustomization::AddMetadataOverrideRow(IDetailCategoryBuilder & Category,UMovieSceneSubAssemblySection * Section,const FAssemblyMetadataDesc & MetadataDesc)
```

[Разбор связанной реализации](symbols-0860.md#sym-859894)

Комментарий исходника

```
Adds a row to the input category to display a metadata override for the input metadata descriptor
```

<a id="sym-859910"></a>

## FSubAssemblySection::FSubAssemblySection

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyToolsEditor/Private/Sequencer/SubAssemblySection.cpp, строка 12 · function

```
FSubAssemblySection::FSubAssemblySection(TSharedPtr<ISequencer> InSequencer,UMovieSceneSubAssemblySection * InSection)
```

AST · строки 12–16

```
13 Инициализирует — : TSubSectionMixin(InSequencer, *CastChecked<UMovieSceneSubSection>(InSection)) , MovieSceneSubAssemblySection(InSection)
15 Пустое тело функции.
```

<a id="sym-859911"></a>

## FSubAssemblySection::GetSectionObject

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyToolsEditor/Private/Sequencer/SubAssemblySection.cpp, строка 18 · function

```
UMovieSceneSection * FSubAssemblySection::GetSectionObject()
```

AST · строки 18–21

```
20 Возвращает MovieSceneSubAssemblySection
```

<a id="sym-859912"></a>

## FSubAssemblySection::GetSectionTitle

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyToolsEditor/Private/Sequencer/SubAssemblySection.cpp, строка 23 · function

```
FText FSubAssemblySection::GetSectionTitle() const
```

Возвращает результат FText::GetEmpty без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 23–27

```
26 Возвращает FText::GetEmpty()
```

<a id="sym-859913"></a>

## FSubAssemblySection::GetSectionHeight

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyToolsEditor/Private/Sequencer/SubAssemblySection.cpp, строка 29 · function

```
float FSubAssemblySection::GetSectionHeight(const UE::Sequencer::FViewDensityInfo & ViewDensity) const
```

AST · строки 29–35

```
31 Объявляет — static constexpr float ShotSectionHeight = 98.0f;
32 Объявляет — static constexpr float SubsequenceSectionHeight = 50.0f;
34 Возвращает MovieSceneSubAssemblySection->IsCinematicShotSection() ? ShotSectionHeight : SubsequenceSectionHeight
```

<a id="sym-859914"></a>

## FSubAssemblySection::GenerateSectionWidget

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyToolsEditor/Private/Sequencer/SubAssemblySection.cpp, строка 37 · function

```
TSharedRef<SWidget> FSubAssemblySection::GenerateSectionWidget()
```

AST · строки 37–100

```
39 Объявляет — const FMargin WarningIconPadding = (MovieSceneSubAssemblySection->IsCinematicShotSection()) ? FMargin(8.0f, 6.0f, 4.0f, 0.0f) : FMargin(8.0f, 2.0f, 4.0f, 0.0f);
40 Объявляет — const FMargin SectionTextPadding = (MovieSceneSubAssemblySection->IsCinematicShotSection()) ? FMargin(0.0f, 12.0f, 0.0f, 0.0f) : FMargin(0.0f, 2.0f, 0.0f, 0.0f);
41 Объявляет — const FMargin OriginTextPadding = (MovieSceneSubAssemblySection->IsCinematicShotSection()) ? FMargin(0.0f, 15.0f, 0.0f, 0.0f) : FMargin(0.0f, 5.0f, 0.0f, 0.0f);
43 Объявляет — FNamingTokenFilterArgs FilterArgs;
44 Вызывает FilterArgs.AdditionalNamespacesToInclude.Add(UCineAssemblyNamingTokens::TokenNamespace)
46 Возвращает SNew(SVerticalBox) + SVerticalBox::Slot() .AutoHeight() [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .AutoWidth() .VAlign(VAlign_Center) .Padding(WarningIconPadding) [ SNew(SImage) .Image(FAppStyle::GetBrush("Icons.Warning")) .ColorAndOpacity(FStyleColors::Warning) .ToolTipText(LOCTEXT("DuplicateNameWarning", "Another SubAssembly section in this schema would resolve to the same name. Set different Metadata Overrides or rename the section to differentiate them.")) .Visibility_Lambda([this]() { return HasDuplicateName() ? EVisibility::Visible : EVisibility::Collapsed; }) ] + SHorizontalBox::Slot() .AutoWidth() .VAlign(VAlign_Top) .Padding(SectionTextPadding) [ SAssignNew(EditableTextBlock, SNamingTokensEditableTextBox) .SupportInlineEdit(true) .ShouldEvaluateTokens(false) .FilterArgs(FilterArgs) .DisplayTokenIcon(false) .DisplayBorderImage(false) .Text(this, &FSubAssemblySection::GetSectionText) .OnTextCommitted(this, &FSubAssemblySection::SetSectionText) .OnValidateTokenizedText(this, &FSubAssemblySection::ValidateSectionText) ] + SHorizontalBox::Slot() .FillWidth(1.0f) .Padding(OriginTextPadding) [ SNew(STextBlock) .Text(this, &FSubAssemblySection::GetOriginText) .Font(FCoreStyle::GetDefaultFontStyle("Italic", 10)) ] ] + SVerticalBox::Slot() .AutoHeight() .Padding(FMargin(8.0f, 2.0f, 0.0f, 0.0f)) [ SNew(STextBlock) .Text(this, &FSubAssemblySection::GetLabelText) .Visibility(this, &FSubAssemblySection::GetLabelVisibility) .Font(FCoreStyle::GetDefaultFontStyle("Italic", 10)) ]
```

<a id="sym-859915"></a>

## FSubAssemblySection::GenerateSectionWidget::__anon9bd6a79a0102

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyToolsEditor/Private/Sequencer/SubAssemblySection.cpp, строка 62 · function

```
FSubAssemblySection::GenerateSectionWidget::__anon9bd6a79a0102()
```

Лямбда AST · строки 62–62

```
62 Захват лямбды — [this]
62 Возвращает HasDuplicateName() ? EVisibility::Visible : EVisibility::Collapsed
```

<a id="sym-859916"></a>

## FSubAssemblySection::OnPaintSection

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyToolsEditor/Private/Sequencer/SubAssemblySection.cpp, строка 102 · function

```
int32 FSubAssemblySection::OnPaintSection(FSequencerSectionPainter & InPainter) const
```

AST · строки 102–131

```
104 Записывает в InPainter.LayerId значение InPainter.PaintSectionBackground()
107 Если (MovieSceneSubAssemblySection->IsCinematicShotSection())
109   Объявляет — static const FSlateBrush* FilmBorder = FAppStyle::GetBrush("Sequencer.Section.FilmBorder");
111   Объявляет — FVector2D LocalHeaderSize = InPainter.HeaderGeometry.GetLocalSize();
113   Вызывает FSlateDrawElement::MakeBox( InPainter.DrawElements, InPainter.LayerId++, InPainter.SectionGeometry.ToPaintGeometry(FVector2D(LocalHeaderSize.X - 2.f, 7.f), FSlateLayoutTransform(FVector2D(1.f, 4.f))), FilmBorder, InPainter.bParentEnabled ? ESlateDrawEffect::None : ESlateDrawEffect::DisabledEffect )
121   Вызывает FSlateDrawElement::MakeBox( InPainter.DrawElements, InPainter.LayerId++, InPainter.SectionGeometry.ToPaintGeometry(FVector2D(LocalHeaderSize.X - 2.f, 7.f), FSlateLayoutTransform(FVector2D(1.f, LocalHeaderSize.Y - 11.f))), FilmBorder, InPainter.bParentEnabled ? ESlateDrawEffect::None : ESlateDrawEffect::DisabledEffect )
130 Возвращает InPainter.LayerId
```

<a id="sym-859917"></a>

## FSubAssemblySection::OnSectionDoubleClicked

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyToolsEditor/Private/Sequencer/SubAssemblySection.cpp, строка 133 · function

```
FReply FSubAssemblySection::OnSectionDoubleClicked(const FGeometry & SectionGeometry,const FPointerEvent & MouseEvent)
```

AST · строки 133–144

```
138 Если (MovieSceneSubAssemblySection->IsTemplateSection())
140   Вызывает EditableTextBlock->EnterEditingMode()
143 Возвращает FReply::Handled()
```

<a id="sym-859918"></a>

## FSubAssemblySection::GetSectionText

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyToolsEditor/Private/Sequencer/SubAssemblySection.cpp, строка 146 · function

```
FText FSubAssemblySection::GetSectionText() const
```

AST · строки 146–154

```
148 Если (MovieSceneSubAssemblySection->IsTemplateSection())
150   Возвращает MovieSceneSubAssemblySection->GetSequenceName()
153 Возвращает MovieSceneSubAssemblySection->GetSequence() ? MovieSceneSubAssemblySection->GetSequence()->GetDisplayName() : FText::GetEmpty()
```

<a id="sym-859919"></a>

## FSubAssemblySection::SetSectionText

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyToolsEditor/Private/Sequencer/SubAssemblySection.cpp, строка 156 · function

```
void FSubAssemblySection::SetSectionText(const FText & InText,ETextCommit::Type InCommitType)
```

AST · строки 156–163

```
158 Вызывает MovieSceneSubAssemblySection->Modify()
159 Если (MovieSceneSubAssemblySection->IsTemplateSection())
161   Вызывает MovieSceneSubAssemblySection->SetSequenceName(InText)
```

<a id="sym-859920"></a>

## FSubAssemblySection::ValidateSectionText

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyToolsEditor/Private/Sequencer/SubAssemblySection.cpp, строка 165 · function

```
bool FSubAssemblySection::ValidateSectionText(const FText & InText,FText & OutErrorMessage) const
```

AST · строки 165–176

```
169 Объявляет — const FString PotentialName = InText.ToString();
170 Если (PotentialName.Contains(TEXT("{assembly}")) || PotentialName.Contains(TEXT("{cat:assembly}")))
172   Записывает в OutErrorMessage значение LOCTEXT("SubAssemblyAssemblyTokenError", "The {assembly} token cannot be used in an assembly name because it is self-referential. Use {parent} instead to reference the top-level assembly name.")
173   Возвращает false
175 Возвращает true
```

<a id="sym-859921"></a>

## FSubAssemblySection::GetOriginText

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyToolsEditor/Private/Sequencer/SubAssemblySection.cpp, строка 178 · function

```
FText FSubAssemblySection::GetOriginText() const
```

AST · строки 178–191

```
180 Если (MovieSceneSubAssemblySection->IsTemplateSection())
182   Если (UObject* TemplateObject = MovieSceneSubAssemblySection->GetAssemblyTemplate())
184     Возвращает FText::Format(LOCTEXT("TemplateOriginText", "from {0}"), FText::FromString(TemplateObject->GetName()))
186   Возвращает FText::GetEmpty()
190 Возвращает LOCTEXT("ReferenceText", "Reference")
```

<a id="sym-859922"></a>

## FSubAssemblySection::GetLabelText

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyToolsEditor/Private/Sequencer/SubAssemblySection.cpp, строка 193 · function

```
FText FSubAssemblySection::GetLabelText() const
```

AST · строки 193–201

```
196 Если (MovieSceneSubAssemblySection && MovieSceneSubAssemblySection->IsTemplateSection() && !MovieSceneSubAssemblySection->Label.IsNone())
198   Возвращает FText::Format(LOCTEXT("LabelText", "[{0}]"), FText::FromName(MovieSceneSubAssemblySection->Label))
200 Возвращает FText::GetEmpty()
```

<a id="sym-859923"></a>

## FSubAssemblySection::GetLabelVisibility

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyToolsEditor/Private/Sequencer/SubAssemblySection.cpp, строка 203 · function

```
EVisibility FSubAssemblySection::GetLabelVisibility() const
```

AST · строки 203–207

```
205 Объявляет — const bool bHasTemplateLabel = MovieSceneSubAssemblySection && MovieSceneSubAssemblySection->IsTemplateSection() && !MovieSceneSubAssemblySection->Label.IsNone();
206 Возвращает bHasTemplateLabel ? EVisibility::Visible : EVisibility::Collapsed
```

<a id="sym-859924"></a>

## FSubAssemblySection::HasDuplicateName

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyToolsEditor/Private/Sequencer/SubAssemblySection.cpp, строка 209 · function

```
bool FSubAssemblySection::HasDuplicateName() const
```

AST · строки 209–249

```
211 Если (!MovieSceneSubAssemblySection || !MovieSceneSubAssemblySection->IsTemplateSection())
213   Возвращает false
216 Объявляет — UMovieScene* MovieScene = MovieSceneSubAssemblySection->GetTypedOuter<UMovieScene>();
217 Если (!MovieScene)
219   Возвращает false
223 Объявляет — const FString TemplateName = MovieSceneSubAssemblySection->GetSequenceName().ToString();
224 Объявляет — const TMap<FString, FString>& MetadataOverrides = MovieSceneSubAssemblySection->MetadataOverrides;
227 Перебор — for (UMovieSceneSection* Section : MovieScene->GetAllSections())
229   Объявляет — UMovieSceneSubAssemblySection* OtherSection = Cast<UMovieSceneSubAssemblySection>(Section);
230   Если (!OtherSection || OtherSection == MovieSceneSubAssemblySection || !OtherSection->IsTemplateSection())
232     Переходит к следующей итерации — continue;
236   Если (OtherSection->GetSequenceName().ToString() != TemplateName)
238     Переходит к следующей итерации — continue;
242   Если (OtherSection->MetadataOverrides.OrderIndependentCompareEqual(MetadataOverrides))
244     Возвращает true
248 Возвращает false
```

<a id="sym-859925"></a>

## FSubAssemblySection::CustomizePropertiesDetailsView

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyToolsEditor/Private/Sequencer/SubAssemblySection.cpp, строка 251 · function

```
void FSubAssemblySection::CustomizePropertiesDetailsView(TSharedRef<IDetailsView> DetailsView,const FSequencerSectionPropertyDetailsViewCustomizationParams & InParams) const
```

AST · строки 251–254

```
253 Вызывает DetailsView->RegisterInstancedCustomPropertyLayout(UMovieSceneSubAssemblySection::StaticClass(), FOnGetDetailCustomizationInstance::CreateStatic(&FSubAssemblySectionDetailCustomization::MakeInstance))
```

<a id="sym-859926"></a>

## FSubAssemblySection::BuildSectionContextMenu

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyToolsEditor/Private/Sequencer/SubAssemblySection.cpp, строка 256 · function

```
void FSubAssemblySection::BuildSectionContextMenu(FMenuBuilder & MenuBuilder,const FGuid & ObjectBinding)
```

AST · строки 256–269

```
258 Вызывает MenuBuilder.AddMenuEntry( LOCTEXT("RenameAction", "Rename"), LOCTEXT("RenameActionTooltip", "Rename the new sequence that will be created from this section"), FSlateIcon(), FUIAction( FExecuteAction::CreateLambda([this]() { EditableTextBlock->EnterEditingMode(); }), FCanExecuteAction::CreateLambda([this]() { return MovieSceneSubAssemblySection->IsTemplateSection(); }) ), NAME_None, EUserInterfaceActionType::None )
```

<a id="sym-859927"></a>

## FSubAssemblySection::BuildSectionContextMenu::__anon9bd6a79a0202

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyToolsEditor/Private/Sequencer/SubAssemblySection.cpp, строка 263 · function

```
FSubAssemblySection::BuildSectionContextMenu::__anon9bd6a79a0202()
```

Лямбда AST · строки 263–263

```
263 Захват лямбды — [this]
263 Вызывает EditableTextBlock->EnterEditingMode()
```

<a id="sym-859928"></a>

## FSubAssemblySection::BuildSectionContextMenu::__anon9bd6a79a0302

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyToolsEditor/Private/Sequencer/SubAssemblySection.cpp, строка 264 · function

```
FSubAssemblySection::BuildSectionContextMenu::__anon9bd6a79a0302()
```

Лямбда AST · строки 264–264

```
264 Захват лямбды — [this]
264 Возвращает MovieSceneSubAssemblySection->IsTemplateSection()
```

<a id="sym-859929"></a>

## FSubAssemblySection::FSubAssemblySection

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyToolsEditor/Private/Sequencer/SubAssemblySection.h, строка 17 · prototype

```
FSubAssemblySection::FSubAssemblySection(TSharedPtr<ISequencer> InSequencer,UMovieSceneSubAssemblySection * InSection)
```

[Разбор связанной реализации](symbols-0860.md#sym-859910)

<a id="sym-859930"></a>

## FSubAssemblySection::GetSectionObject

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyToolsEditor/Private/Sequencer/SubAssemblySection.h, строка 21 · prototype

```
UMovieSceneSection * FSubAssemblySection::GetSectionObject()
```

[Разбор связанной реализации](symbols-0860.md#sym-859911)

Комментарий исходника

```
~ Begin ISequencerSection interface
```

<a id="sym-859931"></a>

## FSubAssemblySection::GetSectionTitle

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyToolsEditor/Private/Sequencer/SubAssemblySection.h, строка 22 · prototype

```
FText FSubAssemblySection::GetSectionTitle() const
```

[Разбор связанной реализации](symbols-0860.md#sym-859912)

<a id="sym-859932"></a>

## FSubAssemblySection::GetSectionHeight

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyToolsEditor/Private/Sequencer/SubAssemblySection.h, строка 23 · prototype

```
float FSubAssemblySection::GetSectionHeight(const UE::Sequencer::FViewDensityInfo & ViewDensity) const
```

[Разбор связанной реализации](symbols-0860.md#sym-859913)

<a id="sym-859933"></a>

## FSubAssemblySection::GenerateSectionWidget

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyToolsEditor/Private/Sequencer/SubAssemblySection.h, строка 24 · prototype

```
TSharedRef<SWidget> FSubAssemblySection::GenerateSectionWidget()
```

[Разбор связанной реализации](symbols-0860.md#sym-859914)

<a id="sym-859934"></a>

## FSubAssemblySection::OnPaintSection

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyToolsEditor/Private/Sequencer/SubAssemblySection.h, строка 25 · prototype

```
int32 FSubAssemblySection::OnPaintSection(FSequencerSectionPainter & InPainter) const
```

[Разбор связанной реализации](symbols-0860.md#sym-859916)

<a id="sym-859935"></a>

## FSubAssemblySection::OnSectionDoubleClicked

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyToolsEditor/Private/Sequencer/SubAssemblySection.h, строка 26 · prototype

```
FReply FSubAssemblySection::OnSectionDoubleClicked(const FGeometry & SectionGeometry,const FPointerEvent & MouseEvent)
```

[Разбор связанной реализации](symbols-0860.md#sym-859917)

<a id="sym-859936"></a>

## FSubAssemblySection::BuildSectionContextMenu

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyToolsEditor/Private/Sequencer/SubAssemblySection.h, строка 27 · prototype

```
void FSubAssemblySection::BuildSectionContextMenu(FMenuBuilder & MenuBuilder,const FGuid & ObjectBinding)
```

[Разбор связанной реализации](symbols-0860.md#sym-859926)

<a id="sym-859937"></a>

## FSubAssemblySection::CustomizePropertiesDetailsView

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyToolsEditor/Private/Sequencer/SubAssemblySection.h, строка 28 · prototype

```
void FSubAssemblySection::CustomizePropertiesDetailsView(TSharedRef<IDetailsView> DetailsView,const FSequencerSectionPropertyDetailsViewCustomizationParams & InParams) const
```

[Разбор связанной реализации](symbols-0860.md#sym-859925)

<a id="sym-859938"></a>

## FSubAssemblySection::GetSectionText

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyToolsEditor/Private/Sequencer/SubAssemblySection.h, строка 33 · prototype

```
FText FSubAssemblySection::GetSectionText() const
```

[Разбор связанной реализации](symbols-0860.md#sym-859918)

Комментарий исходника

```
Get the name of the sequence to display in the Section Widget
```

<a id="sym-859939"></a>

## FSubAssemblySection::SetSectionText

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyToolsEditor/Private/Sequencer/SubAssemblySection.h, строка 36 · prototype

```
void FSubAssemblySection::SetSectionText(const FText & InText,ETextCommit::Type InCommitType)
```

[Разбор связанной реализации](symbols-0860.md#sym-859919)

Комментарий исходника

```
Set the name of the sequence in a template section
```

<a id="sym-859940"></a>

## FSubAssemblySection::ValidateSectionText

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyToolsEditor/Private/Sequencer/SubAssemblySection.h, строка 39 · prototype

```
bool FSubAssemblySection::ValidateSectionText(const FText & InText,FText & OutErrorMessage) const
```

[Разбор связанной реализации](symbols-0860.md#sym-859920)

Комментарий исходника

```
Validate the tokenized Subassembly name
```

<a id="sym-859941"></a>

## FSubAssemblySection::GetOriginText

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyToolsEditor/Private/Sequencer/SubAssemblySection.h, строка 42 · prototype

```
FText FSubAssemblySection::GetOriginText() const
```

[Разбор связанной реализации](symbols-0860.md#sym-859921)

Комментарий исходника

```
If this is a template section, return the name of the template object. Otherwise, return text indicating that this is a reference section.
```

<a id="sym-859942"></a>

## FSubAssemblySection::GetLabelText

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyToolsEditor/Private/Sequencer/SubAssemblySection.h, строка 45 · prototype

```
FText FSubAssemblySection::GetLabelText() const
```

[Разбор связанной реализации](symbols-0860.md#sym-859922)

Комментарий исходника

```
Returns the section's label wrapped in square brackets for display, or empty text if no label is set
```

<a id="sym-859943"></a>

## FSubAssemblySection::GetLabelVisibility

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyToolsEditor/Private/Sequencer/SubAssemblySection.h, строка 48 · prototype

```
EVisibility FSubAssemblySection::GetLabelVisibility() const
```

[Разбор связанной реализации](symbols-0860.md#sym-859923)

Комментарий исходника

```
Visibility for the label line (hidden when no label is set)
```

<a id="sym-859944"></a>

## FSubAssemblySection::HasDuplicateName

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyToolsEditor/Private/Sequencer/SubAssemblySection.h, строка 51 · prototype

```
bool FSubAssemblySection::HasDuplicateName() const
```

[Разбор связанной реализации](symbols-0860.md#sym-859924)

Комментарий исходника

```
Returns true if this template section could produce a SubAssembly with the same resolved name as another template section in the same MovieScene
```

<a id="sym-859945"></a>

## FSubAssemblyTrackEditor::FSubAssemblyTrackEditor

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyToolsEditor/Private/Sequencer/SubAssemblyTrackEditor.cpp, строка 25 · function

```
FSubAssemblyTrackEditor::FSubAssemblyTrackEditor(TSharedRef<ISequencer> InSequencer)
```

AST · строки 25–28

```
26 Инициализирует — : FSubTrackEditor(InSequencer)
27 Пустое тело функции.
```

<a id="sym-859946"></a>

## FSubAssemblyTrackEditor::CreateTrackEditor

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyToolsEditor/Private/Sequencer/SubAssemblyTrackEditor.cpp, строка 30 · function

```
TSharedRef<ISequencerTrackEditor> FSubAssemblyTrackEditor::CreateTrackEditor(TSharedRef<ISequencer> OwningSequencer)
```

AST · строки 30–33

```
32 Возвращает MakeShared<FSubAssemblyTrackEditor>(OwningSequencer)
```

<a id="sym-859947"></a>

## FSubAssemblyTrackEditor::GetSubTrackClass

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyToolsEditor/Private/Sequencer/SubAssemblyTrackEditor.cpp, строка 35 · function

```
TSubclassOf<UMovieSceneSubTrack> FSubAssemblyTrackEditor::GetSubTrackClass() const
```

Возвращает результат UMovieSceneSubAssemblyTrack::StaticClass без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 35–38

```
37 Возвращает UMovieSceneSubAssemblyTrack::StaticClass()
```

<a id="sym-859948"></a>

## FSubAssemblyTrackEditor::SupportsSequence

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyToolsEditor/Private/Sequencer/SubAssemblyTrackEditor.cpp, строка 40 · function

```
bool FSubAssemblyTrackEditor::SupportsSequence(UMovieSceneSequence * InSequence) const
```

AST · строки 40–57

```
44 Если (GetFocusedMovieScene()->GetTypedOuter<UCineAssemblySchema>())
46   Если (InSequence && InSequence->IsA(UCineAssembly::StaticClass()))
48     Возвращает true
51   Объявляет — ETrackSupport TrackSupported = InSequence ? InSequence->IsTrackSupported(UMovieSceneSubTrack::StaticClass()) : ETrackSupport::NotSupported;
52   Возвращает TrackSupported == ETrackSupport::Supported
56 Возвращает false
```

<a id="sym-859949"></a>

## FSubAssemblyTrackEditor::HandleAssetAdded

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyToolsEditor/Private/Sequencer/SubAssemblyTrackEditor.cpp, строка 59 · function

```
bool FSubAssemblyTrackEditor::HandleAssetAdded(UObject * Asset,const FGuid & TargetObjectGuid)
```

AST · строки 59–70

```
61 Если (UMovieScene* FocusedMovieScene = GetFocusedMovieScene())
63   Объявляет — const FFrameNumber FrameNumber = GetSequencer()->GetLocalTime().Time.FrameNumber;
66   Объявляет — UMovieSceneSubAssemblyTrack* NullTrack = nullptr;
67   Возвращает AddDroppedAsset(Asset, NullTrack, FrameNumber)
69 Возвращает false
```

<a id="sym-859950"></a>

## FSubAssemblyTrackEditor::OnDrop

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyToolsEditor/Private/Sequencer/SubAssemblyTrackEditor.cpp, строка 72 · function

```
FReply FSubAssemblyTrackEditor::OnDrop(const FDragDropEvent & DragDropEvent,const FSequencerDragDropParams & DragDropParams)
```

AST · строки 72–100

```
74 Если (!DragDropParams.Track.IsValid())
76   Возвращает FReply::Unhandled()
79 Если (!DragDropParams.Track.Get()->IsA(GetSubTrackClass()))
81   Возвращает FReply::Unhandled()
84 Объявляет — TSharedPtr<FDragDropOperation> Operation = DragDropEvent.GetOperation();
86 Если (!Operation.IsValid() || !Operation->IsOfType<FAssetDragDropOp>())
88   Возвращает FReply::Unhandled()
91 Объявляет — TSharedPtr<FAssetDragDropOp> DragDropOp = StaticCastSharedPtr<FAssetDragDropOp>(Operation);
93 Объявляет — bool bAnyDropped = false;
94 Перебор — for (const FAssetData& AssetData : DragDropOp->GetAssets())
96   Обновляет bAnyDropped операцией |= с AddDroppedAsset(AssetData.GetAsset(), Cast<UMovieSceneSubAssemblyTrack>(DragDropParams.Track), DragDropParams.FrameNumber)
99 Возвращает bAnyDropped ? FReply::Handled() : FReply::Unhandled()
```

<a id="sym-859951"></a>

## FSubAssemblyTrackEditor::AddDroppedAsset

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyToolsEditor/Private/Sequencer/SubAssemblyTrackEditor.cpp, строка 102 · function

```
bool FSubAssemblyTrackEditor::AddDroppedAsset(UObject * Asset,UMovieSceneSubAssemblyTrack * Track,FFrameNumber FrameNumber)
```

AST · строки 102–155

```
105 Если (Asset && Asset->IsA(UCineAssemblySchema::StaticClass()))
107   Вызывает OnDroppedAsTemplate(Asset, Track, FrameNumber)
108   Возвращает true
112 Объявляет — UMovieSceneSequence* Sequence = Cast<UMovieSceneSequence>(Asset);
113 Если (!Sequence)
115   Возвращает false
118 Если (!Sequence->GetMovieScene())
120   Возвращает false
123 Если (!SupportsSequence(Sequence))
125   Возвращает false
129 Объявляет — constexpr bool bShouldCloseAfterMenuSelection = true;
130 Объявляет — FMenuBuilder MenuBuilder(bShouldCloseAfterMenuSelection, nullptr);
132 Вызывает MenuBuilder.AddMenuEntry( LOCTEXT("OnDroppedNewSequence", "Add New Sequence"), LOCTEXT("OnDroppedNewSequenceTooltip", "Add a new Subsequence using the dropped Sequence as the base"), FSlateIcon(), FUIAction(FExecuteAction::CreateRaw(this, &FSubAssemblyTrackEditor::OnDroppedAsTemplate, Asset, Track, FrameNumber)) )
139 Вызывает MenuBuilder.AddMenuEntry( LOCTEXT("OnDroppedReference", "Add Reference to Sequence"), LOCTEXT("OnDroppedReferenceTooltip", "Add a reference to the dropped Sequence"), FSlateIcon(), FUIAction(FExecuteAction::CreateRaw(this, &FSubAssemblyTrackEditor::OnDroppedAsReference, Sequence, Track, FrameNumber)) )
147 Объявляет — UE::Slate::FDeprecateVector2DParameter MousePosition = FSlateApplication::Get().GetCursorPos();
148 Объявляет — FWidgetPath WidgetPath = FSlateApplication::Get().LocateWindowUnderMouse(MousePosition, FSlateApplication::Get().GetInteractiveTopLevelWindows(), false, 0);
149 Если (WidgetPath.IsValid() && WidgetPath.Widgets.Num() > 0)
151   Вызывает FSlateApplication::Get().PushMenu(WidgetPath.GetLastWidget(), WidgetPath, MenuBuilder.MakeWidget(), MousePosition, FPopupTransitionEffect::ContextMenu)
154 Возвращает true
```

<a id="sym-859952"></a>

## FSubAssemblyTrackEditor::MakeSectionInterface

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyToolsEditor/Private/Sequencer/SubAssemblyTrackEditor.cpp, строка 157 · function

```
TSharedRef<ISequencerSection> FSubAssemblyTrackEditor::MakeSectionInterface(UMovieSceneSection & SectionObject,UMovieSceneTrack & Track,FGuid ObjectBinding)
```

AST · строки 157–161

```
159 Объявляет — UMovieSceneSubAssemblySection* SubAssemblySection = Cast<UMovieSceneSubAssemblySection>(&SectionObject);
160 Возвращает MakeShared<FSubAssemblySection>(GetSequencer(), SubAssemblySection)
```

<a id="sym-859953"></a>

## FSubAssemblyTrackEditor::BuildAddTrackMenu

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyToolsEditor/Private/Sequencer/SubAssemblyTrackEditor.cpp, строка 163 · function

```
void FSubAssemblyTrackEditor::BuildAddTrackMenu(FMenuBuilder & MenuBuilder)
```

AST · строки 163–185

```
166 Вызывает MenuBuilder.AddMenuEntry( LOCTEXT("ShotTrackName", "Shot Track"), LOCTEXT("ShotTrackToolTip", "A cinematic shot track."), FSlateIcon(FAppStyle::GetAppStyleSetName(), "Sequencer.Tracks.CinematicShot"), FUIAction(FExecuteAction::CreateLambda([this]() { AddSubAssemblyTrack(ESubAssemblyTrackType::CinematicShotTrack); })) )
176 Вызывает MenuBuilder.AddMenuEntry( LOCTEXT("SubTrackName", "Subsequence Track"), LOCTEXT("SubTrackToolTip", "A track that can contain other sequences."), FSlateIcon(FAppStyle::GetAppStyleSetName(), "Sequencer.Tracks.Sub"), FUIAction(FExecuteAction::CreateLambda([this]() { AddSubAssemblyTrack(ESubAssemblyTrackType::SubsequenceTrack); })) )
```

<a id="sym-859954"></a>

## FSubAssemblyTrackEditor::BuildAddTrackMenu::__anon982d38a10102

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyToolsEditor/Private/Sequencer/SubAssemblyTrackEditor.cpp, строка 171 · function

```
FSubAssemblyTrackEditor::BuildAddTrackMenu::__anon982d38a10102()
```

Лямбда AST · строки 171–173

```
170 Захват лямбды — [this]
172 Вызывает AddSubAssemblyTrack(ESubAssemblyTrackType::CinematicShotTrack)
```

<a id="sym-859955"></a>

## FSubAssemblyTrackEditor::BuildAddTrackMenu::__anon982d38a10202

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyToolsEditor/Private/Sequencer/SubAssemblyTrackEditor.cpp, строка 181 · function

```
FSubAssemblyTrackEditor::BuildAddTrackMenu::__anon982d38a10202()
```

Лямбда AST · строки 181–183

```
180 Захват лямбды — [this]
182 Вызывает AddSubAssemblyTrack(ESubAssemblyTrackType::SubsequenceTrack)
```

<a id="sym-859956"></a>

## FSubAssemblyTrackEditor::AddSubAssemblyTrack

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyToolsEditor/Private/Sequencer/SubAssemblyTrackEditor.cpp, строка 187 · function

```
UMovieSceneSubAssemblyTrack * FSubAssemblyTrackEditor::AddSubAssemblyTrack(ESubAssemblyTrackType TrackType)
```

AST · строки 187–205

```
189 Объявляет — UMovieScene* FocusedMovieScene = GetFocusedMovieScene();
190 Если (!FocusedMovieScene)
192   Возвращает nullptr
196 Объявляет — UMovieSceneSubAssemblyTrack* NewTrack = Cast<UMovieSceneSubAssemblyTrack>(FocusedMovieScene->AddTrack(UMovieSceneSubAssemblyTrack::StaticClass()));
197 Записывает в NewTrack->TrackType значение TrackType
199 Если (GetSequencer().IsValid())
201   Вызывает GetSequencer()->OnAddTrack(NewTrack, FGuid())
204 Возвращает NewTrack
```

<a id="sym-859957"></a>

## FSubAssemblyTrackEditor::BuildOutlinerEditWidget

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyToolsEditor/Private/Sequencer/SubAssemblyTrackEditor.cpp, строка 207 · function

```
TSharedPtr<SWidget> FSubAssemblyTrackEditor::BuildOutlinerEditWidget(const FGuid & ObjectBinding,UMovieSceneTrack * Track,const FBuildEditWidgetParams & Params)
```

AST · строки 207–210

```
209 Возвращает UE::Sequencer::MakeAddButton(GetSubTrackName(), FOnGetContent::CreateRaw(this, &FSubAssemblyTrackEditor::BuildAddSubSequenceComboButtonContent, Params.ViewModel.AsWeak()), Params.ViewModel)
```

<a id="sym-859958"></a>

## FSubAssemblyTrackEditor::BuildOutlinerColumnWidget

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyToolsEditor/Private/Sequencer/SubAssemblyTrackEditor.cpp, строка 212 · function

```
TSharedPtr<SWidget> FSubAssemblyTrackEditor::BuildOutlinerColumnWidget(const FBuildColumnWidgetParams & Params,const FName & ColumnName)
```

AST · строки 212–256

```
215 Если (ColumnName == UE::Sequencer::FCommonOutlinerNames::Label)
217   Объявляет — UE::Sequencer::TViewModelPtr<UE::Sequencer::ITrackExtension> TrackModel = Params.ViewModel->FindAncestorOfType<UE::Sequencer::ITrackExtension>(true);
218   Если (!TrackModel)
220     Возвращает SNullWidget::NullWidget
223   Объявляет — UMovieSceneSubAssemblyTrack* Track = Cast<UMovieSceneSubAssemblyTrack>(TrackModel->GetTrack());
224   Если (!Track)
226     Возвращает SNullWidget::NullWidget
229   Возвращает SNew(SHorizontalBox) + SHorizontalBox::Slot() .AutoWidth() [ SNew(SExpanderArrow, Params.TreeViewRow) .IndentAmount(10.0f) ] + SHorizontalBox::Slot() .AutoWidth() .Padding(4.0f, 0.0f) [ SNew(SImage) .Image(FAppStyle::Get().GetBrush(Track->GetTrackIconBrush())) ] + SHorizontalBox::Slot() .AutoWidth() [ SNew(STextBlock) .Text(Track->GetDefaultDisplayName()) .Font(FAppStyle::GetFontStyle("Sequencer.AnimationOutliner.RegularFont")) ]
255 Возвращает FSubTrackEditor::BuildOutlinerColumnWidget(Params, ColumnName)
```

<a id="sym-859959"></a>

## FSubAssemblyTrackEditor::BuildAddSubSequenceComboButtonContent

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyToolsEditor/Private/Sequencer/SubAssemblyTrackEditor.cpp, строка 258 · function

```
TSharedRef<SWidget> FSubAssemblyTrackEditor::BuildAddSubSequenceComboButtonContent(UE::Sequencer::TWeakViewModelPtr<UE::Sequencer::FViewModel> WeakViewModel)
```

AST · строки 258–296

```
260 Объявляет — using namespace UE::Sequencer;
262 Объявляет — TViewModelPtr<FViewModel> ViewModel = WeakViewModel.Pin();
263 Если (!ViewModel)
265   Возвращает SNullWidget::NullWidget
268 Объявляет — TViewModelPtr<ITrackExtension> TrackModel = ViewModel->FindAncestorOfType<ITrackExtension>(true);
269 Если (!TrackModel)
271   Возвращает SNullWidget::NullWidget
274 Объявляет — UMovieSceneSubAssemblyTrack* Track = Cast<UMovieSceneSubAssemblyTrack>(TrackModel->GetTrack());
275 Если (!Track)
277   Возвращает SNullWidget::NullWidget
280 Объявляет — constexpr bool bShouldCloseAfterMenuSelection = true;
281 Объявляет — FMenuBuilder MenuBuilder(bShouldCloseAfterMenuSelection, nullptr);
283 Вызывает MenuBuilder.AddSubMenu( LOCTEXT("AddNewSequence", "Add New Sequence"), LOCTEXT("AddNewSequenceTooltip", "Add a new Sequence to this track using an existing Schema or Sequence as a base"), FNewMenuDelegate::CreateRaw(this, &FSubAssemblyTrackEditor::AddNewSequenceSubMenu, Track))
288 Вызывает MenuBuilder.AddSubMenu( LOCTEXT("AddReference", "Add Reference to Sequence"), LOCTEXT("AddReferenceTooltip", "Add a reference to an existing Sequence to this track"), FNewMenuDelegate::CreateRaw(this, &FSubAssemblyTrackEditor::AddReferenceSubMenu, Track))
293 Вызывает FSequencerUtilities::MakeTimeWarpMenuEntry(MenuBuilder, WeakViewModel)
295 Возвращает MenuBuilder.MakeWidget()
```

<a id="sym-859960"></a>

## FSubAssemblyTrackEditor::AddNewSequenceSubMenu

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyToolsEditor/Private/Sequencer/SubAssemblyTrackEditor.cpp, строка 298 · function

```
void FSubAssemblyTrackEditor::AddNewSequenceSubMenu(FMenuBuilder & MenuBuilder,UMovieSceneSubAssemblyTrack * Track)
```

AST · строки 298–342

```
300 Вызывает MenuBuilder.AddSubMenu( LOCTEXT("UseSchemaTemplate", "Using Schema Template"), LOCTEXT("UseSchemaTemplateTooltip", "Use an existing Schema as the base for a new Subsequence"), FNewMenuDelegate::CreateLambda([this, Track](FMenuBuilder& InMenuBuilder) { InMenuBuilder.BeginSection(TEXT("SchemaTemplateSection"), LOCTEXT("AddNewSequenceFromSchema", "Add New Sequence Using Schema Template")); { // Only display CineAssemblySchemas in the asset picker TArray<FTopLevelAssetPath> ClassPaths = { UCineAssemblySchema::StaticClass()->GetClassPathName() }; constexpr bool bUseAssetAsTemplate = true; TSharedRef<SWidget> AssetPickerWidget = BuildAssetPicker(Track, ClassPaths, bUseAssetAsTemplate); InMenuBuilder.AddWidget(AssetPickerWidget, FText::GetEmpty()); } InMenuBuilder.EndSection(); }))
318 Вызывает MenuBuilder.AddSubMenu( LOCTEXT("UseSequenceTemplate", "Using Sequence Template"), LOCTEXT("UseSequenceTemplateTooltip", "Use an existing Sequence/Assembly as the base for a new Subsequence"), FNewMenuDelegate::CreateLambda([this, Track](FMenuBuilder& InMenuBuilder) { InMenuBuilder.BeginSection(TEXT("SequenceTemplateSection"), LOCTEXT("AddNewSequenceFromSequence", "Add New Sequence Using Sequence Template")); { // Only display LevelSequences and CineAssemblies in the asset picker TArray<FTopLevelAssetPath> ClassPaths = { UCineAssembly::StaticClass()->GetClassPathName(), ULevelSequence::StaticClass()->GetClassPathName() }; constexpr bool bUseAssetAsTemplate = true; TSharedRef<SWidget> AssetPickerWidget = BuildAssetPicker(Track, ClassPaths, bUseAssetAsTemplate); InMenuBuilder.AddWidget(AssetPickerWidget, FText::GetEmpty()); } InMenuBuilder.EndSection(); }))
336 Вызывает MenuBuilder.AddMenuEntry( LOCTEXT("EmptySequence", "Empty Sequence"), LOCTEXT("EmptySequenceTooltip", "Add a new blank Sequence to this track"), FSlateIcon(), FUIAction(FExecuteAction::CreateRaw(this, &FSubAssemblyTrackEditor::AddNewSequenceToTrack, Track, (UObject*)nullptr)) )
```

<a id="sym-859961"></a>

## FSubAssemblyTrackEditor::AddNewSequenceSubMenu::__anon982d38a10302

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyToolsEditor/Private/Sequencer/SubAssemblyTrackEditor.cpp, строка 304 · function

```
FSubAssemblyTrackEditor::AddNewSequenceSubMenu::__anon982d38a10302(FMenuBuilder& InMenuBuilder)
```

Лямбда AST · строки 304–316

```
303 Захват лямбды — [this, Track]
305 Вызывает InMenuBuilder.BeginSection(TEXT("SchemaTemplateSection"), LOCTEXT("AddNewSequenceFromSchema", "Add New Sequence Using Schema Template"))
308 Объявляет — TArray<FTopLevelAssetPath> ClassPaths = { UCineAssemblySchema::StaticClass()->GetClassPathName() };
310 Объявляет — constexpr bool bUseAssetAsTemplate = true;
311 Объявляет — TSharedRef<SWidget> AssetPickerWidget = BuildAssetPicker(Track, ClassPaths, bUseAssetAsTemplate);
313 Вызывает InMenuBuilder.AddWidget(AssetPickerWidget, FText::GetEmpty())
315 Вызывает InMenuBuilder.EndSection()
```

<a id="sym-859962"></a>

## FSubAssemblyTrackEditor::AddNewSequenceSubMenu::__anon982d38a10402

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyToolsEditor/Private/Sequencer/SubAssemblyTrackEditor.cpp, строка 322 · function

```
FSubAssemblyTrackEditor::AddNewSequenceSubMenu::__anon982d38a10402(FMenuBuilder& InMenuBuilder)
```

Лямбда AST · строки 322–334

```
321 Захват лямбды — [this, Track]
323 Вызывает InMenuBuilder.BeginSection(TEXT("SequenceTemplateSection"), LOCTEXT("AddNewSequenceFromSequence", "Add New Sequence Using Sequence Template"))
326 Объявляет — TArray<FTopLevelAssetPath> ClassPaths = { UCineAssembly::StaticClass()->GetClassPathName(), ULevelSequence::StaticClass()->GetClassPathName() };
328 Объявляет — constexpr bool bUseAssetAsTemplate = true;
329 Объявляет — TSharedRef<SWidget> AssetPickerWidget = BuildAssetPicker(Track, ClassPaths, bUseAssetAsTemplate);
331 Вызывает InMenuBuilder.AddWidget(AssetPickerWidget, FText::GetEmpty())
333 Вызывает InMenuBuilder.EndSection()
```

<a id="sym-859963"></a>

## FSubAssemblyTrackEditor::AddReferenceSubMenu

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyToolsEditor/Private/Sequencer/SubAssemblyTrackEditor.cpp, строка 344 · function

```
void FSubAssemblyTrackEditor::AddReferenceSubMenu(FMenuBuilder & MenuBuilder,UMovieSceneSubAssemblyTrack * Track)
```

AST · строки 344–357

```
346 Вызывает MenuBuilder.BeginSection(TEXT("SequenceReference"), LOCTEXT("AddReferenceToSequence", "Add Reference To Sequence"))
349 Объявляет — TArray<FTopLevelAssetPath> ClassPaths = { ULevelSequence::StaticClass()->GetClassPathName() , UCineAssembly::StaticClass()->GetClassPathName() };
351 Объявляет — constexpr bool bUseAssetAsTemplate = false;
352 Объявляет — TSharedRef<SWidget> AssetPickerWidget = BuildAssetPicker(Track, ClassPaths, bUseAssetAsTemplate);
354 Вызывает MenuBuilder.AddWidget(AssetPickerWidget, FText::GetEmpty())
356 Вызывает MenuBuilder.EndSection()
```

<a id="sym-859964"></a>

## FSubAssemblyTrackEditor::BuildAssetPicker

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyToolsEditor/Private/Sequencer/SubAssemblyTrackEditor.cpp, строка 359 · function

```
TSharedRef<SWidget> FSubAssemblyTrackEditor::BuildAssetPicker(UMovieSceneSubAssemblyTrack * Track,TArray<FTopLevelAssetPath> ClassPaths,bool bUseAssetAsTemplate)
```

AST · строки 359–403

```
361 Объявляет — FAssetPickerConfig AssetPickerConfig;
362 Записывает в AssetPickerConfig.bAllowNullSelection значение false
363 Записывает в AssetPickerConfig.bAddFilterUI значение true
364 Записывает в AssetPickerConfig.bShowTypeInColumnView значение false
365 Записывает в AssetPickerConfig.InitialAssetViewType значение EAssetViewType::List
366 Записывает в AssetPickerConfig.Filter.bRecursiveClasses значение true
367 Записывает в AssetPickerConfig.Filter.ClassPaths значение ClassPaths
368 Записывает в AssetPickerConfig.SaveSettingsName значение TEXT("SubAssemblyTrackAssetPicker")
371 Если (const UCineAssemblySchema* OwningSchema = Track ? Track->GetTypedOuter<UCineAssemblySchema>() : nullptr)
373   Объявляет — const FSoftObjectPath OwningSchemaPath(OwningSchema);
374   Записывает в AssetPickerConfig.OnShouldFilterAsset значение FOnShouldFilterAsset::CreateLambda([OwningSchemaPath](const FAssetData& InAssetData) { return InAssetData.GetSoftObjectPath() == OwningSchemaPath; })
380 Если (bUseAssetAsTemplate)
382   Записывает в AssetPickerConfig.OnAssetSelected значение FOnAssetSelected::CreateRaw(this, &FSubAssemblyTrackEditor::OnAssetSelectedAsTemplate, Track)
383   Записывает в AssetPickerConfig.OnAssetEnterPressed значение FOnAssetEnterPressed::CreateRaw(this, &FSubAssemblyTrackEditor::OnAssetEnterPressedAsTemplate, Track)
385 Иначе
387   Записывает в AssetPickerConfig.OnAssetSelected значение FOnAssetSelected::CreateRaw(this, &FSubAssemblyTrackEditor::OnAssetSelectedAsReference, Track)
388   Записывает в AssetPickerConfig.OnAssetEnterPressed значение FOnAssetEnterPressed::CreateRaw(this, &FSubAssemblyTrackEditor::OnAssetEnterPressedAsReference, Track)
391 Объявляет — TSharedPtr<ISequencer> SequencerPtr = GetSequencer();
392 Объявляет — const float WidthOverride = SequencerPtr.IsValid() ? SequencerPtr->GetSequencerSettings()->GetAssetBrowserWidth() : 500.f;
393 Объявляет — const float HeightOverride = SequencerPtr.IsValid() ? SequencerPtr->GetSequencerSettings()->GetAssetBrowserHeight() : 400.f;
395 Объявляет — FContentBrowserModule& ContentBrowserModule = FModuleManager::Get().LoadModuleChecked<FContentBrowserModule>(TEXT("ContentBrowser"));
397 Возвращает SNew(SBox) .WidthOverride(WidthOverride) .HeightOverride(HeightOverride) [ ContentBrowserModule.Get().CreateAssetPicker(AssetPickerConfig) ]
```

<a id="sym-859965"></a>

## FSubAssemblyTrackEditor::BuildAssetPicker::__anon982d38a10502

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyToolsEditor/Private/Sequencer/SubAssemblyTrackEditor.cpp, строка 375 · function

```
FSubAssemblyTrackEditor::BuildAssetPicker::__anon982d38a10502(const FAssetData& InAssetData)
```

Лямбда AST · строки 375–377

```
374 Захват лямбды — [OwningSchemaPath]
376 Возвращает InAssetData.GetSoftObjectPath() == OwningSchemaPath
```

<a id="sym-859966"></a>

## FSubAssemblyTrackEditor::AddNewSequenceToTrack

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyToolsEditor/Private/Sequencer/SubAssemblyTrackEditor.cpp, строка 405 · function

```
void FSubAssemblyTrackEditor::AddNewSequenceToTrack(UMovieSceneSubAssemblyTrack * Track,UObject * TemplateObject)
```

AST · строки 405–429

```
407 Объявляет — UMovieScene* FocusedMovieScene = GetFocusedMovieScene();
408 Если (!FocusedMovieScene || !Track)
410   Завершает вызов без значения
413 Объявляет — const FFrameNumber StartFrame = GetTimeForKey();
414 Объявляет — int32 Duration = FocusedMovieScene->GetPlaybackRange().Size<FFrameNumber>().Value;
417 Объявляет — UMovieSceneSequence* TemplateSequence = Cast<UMovieSceneSequence>(TemplateObject);
418 Если (TemplateSequence && TemplateSequence->GetMovieScene())
420   Записывает в Duration значение TemplateSequence->GetMovieScene()->GetPlaybackRange().Size<FFrameNumber>().Value
424 Объявляет — UMovieSceneSubAssemblySection* SubAssemblySection = Cast<UMovieSceneSubAssemblySection>(Track->AddSequence(nullptr, StartFrame, Duration));
425 Вызывает SubAssemblySection->SetAssemblyTemplate(TemplateObject)
426 Вызывает SubAssemblySection->SetDefaultLabel()
428 Вызывает GetSequencer()->NotifyMovieSceneDataChanged(EMovieSceneDataChangeType::MovieSceneStructureItemsChanged)
```

<a id="sym-859967"></a>

## FSubAssemblyTrackEditor::OnAssetSelectedAsTemplate

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyToolsEditor/Private/Sequencer/SubAssemblyTrackEditor.cpp, строка 431 · function

```
void FSubAssemblyTrackEditor::OnAssetSelectedAsTemplate(const FAssetData & AssetData,UMovieSceneSubAssemblyTrack * Track)
```

AST · строки 431–434

```
433 Вызывает AddNewSequenceToTrack(Track, AssetData.GetAsset())
```

<a id="sym-859968"></a>

## FSubAssemblyTrackEditor::OnAssetEnterPressedAsTemplate

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyToolsEditor/Private/Sequencer/SubAssemblyTrackEditor.cpp, строка 436 · function

```
void FSubAssemblyTrackEditor::OnAssetEnterPressedAsTemplate(const TArray<FAssetData> & AssetData,UMovieSceneSubAssemblyTrack * Track)
```

AST · строки 436–442

```
438 Если (AssetData.Num() > 0)
440   Вызывает OnAssetSelectedAsTemplate(AssetData[0], Track)
```

<a id="sym-859969"></a>

## FSubAssemblyTrackEditor::OnAssetSelectedAsReference

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyToolsEditor/Private/Sequencer/SubAssemblyTrackEditor.cpp, строка 444 · function

```
void FSubAssemblyTrackEditor::OnAssetSelectedAsReference(const FAssetData & AssetData,UMovieSceneSubAssemblyTrack * Track)
```

AST · строки 444–450

```
446 Если (UMovieSceneSequence* SelectedSequence = Cast<UMovieSceneSequence>(AssetData.GetAsset()))
448   Вызывает FSubTrackEditor::AddSequenceToTrack(SelectedSequence, Track)
```

<a id="sym-859970"></a>

## FSubAssemblyTrackEditor::OnAssetEnterPressedAsReference

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyToolsEditor/Private/Sequencer/SubAssemblyTrackEditor.cpp, строка 452 · function

```
void FSubAssemblyTrackEditor::OnAssetEnterPressedAsReference(const TArray<FAssetData> & AssetData,UMovieSceneSubAssemblyTrack * Track)
```

AST · строки 452–458

```
454 Если (AssetData.Num() > 0)
456   Вызывает OnAssetSelectedAsReference(AssetData[0], Track)
```

<a id="sym-859971"></a>

## FSubAssemblyTrackEditor::OnDroppedAsTemplate

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyToolsEditor/Private/Sequencer/SubAssemblyTrackEditor.cpp, строка 460 · function

```
void FSubAssemblyTrackEditor::OnDroppedAsTemplate(UObject * Asset,UMovieSceneSubAssemblyTrack * Track,FFrameNumber FrameNumber)
```

AST · строки 460–473

```
463 Если (!Track)
465   Объявляет — const ESubAssemblyTrackType TrackType = GetTrackTypeForAsset(Asset);
466   Записывает в Track значение AddSubAssemblyTrack(TrackType)
470 Вызывает FMovieSceneTrackEditor::BeginKeying(FrameNumber)
471 Вызывает AddNewSequenceToTrack(Track, Asset)
472 Вызывает FMovieSceneTrackEditor::EndKeying()
```

<a id="sym-859972"></a>

## FSubAssemblyTrackEditor::OnDroppedAsReference

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyToolsEditor/Private/Sequencer/SubAssemblyTrackEditor.cpp, строка 475 · function

```
void FSubAssemblyTrackEditor::OnDroppedAsReference(UMovieSceneSequence * Sequence,UMovieSceneSubAssemblyTrack * Track,FFrameNumber FrameNumber)
```

AST · строки 475–488

```
478 Если (!Track)
480   Объявляет — const ESubAssemblyTrackType TrackType = GetTrackTypeForAsset(Sequence);
481   Записывает в Track значение AddSubAssemblyTrack(TrackType)
485 Вызывает FMovieSceneTrackEditor::BeginKeying(FrameNumber)
486 Вызывает FSubTrackEditor::AddSequenceToTrack(Sequence, Track)
487 Вызывает FMovieSceneTrackEditor::EndKeying()
```

<a id="sym-859973"></a>

## FSubAssemblyTrackEditor::GetTrackTypeForAsset

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyToolsEditor/Private/Sequencer/SubAssemblyTrackEditor.cpp, строка 490 · function

```
ESubAssemblyTrackType FSubAssemblyTrackEditor::GetTrackTypeForAsset(UObject * Asset)
```

AST · строки 490–504

```
492 Если (UMovieSceneSequence* Sequence = Cast<UMovieSceneSequence>(Asset))
494   Если (UMovieScene* MovieScene = Sequence->GetMovieScene())
496     Если (MovieScene->GetCameraCutTrack())
498       Возвращает ESubAssemblyTrackType::CinematicShotTrack
503 Возвращает ESubAssemblyTrackType::SubsequenceTrack
```

<a id="sym-859974"></a>

## FSubAssemblyTrackEditor::FSubAssemblyTrackEditor

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyToolsEditor/Private/Sequencer/SubAssemblyTrackEditor.h, строка 22 · prototype

```
FSubAssemblyTrackEditor::FSubAssemblyTrackEditor(TSharedRef<ISequencer> InSequencer)
```

[Разбор связанной реализации](symbols-0860.md#sym-859945)

<a id="sym-859975"></a>

## FSubAssemblyTrackEditor::~FSubAssemblyTrackEditor

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyToolsEditor/Private/Sequencer/SubAssemblyTrackEditor.h, строка 23 · prototype

```
FSubAssemblyTrackEditor::~FSubAssemblyTrackEditor()
```

Явное объявление · строки 23–23

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-859976"></a>

## FSubAssemblyTrackEditor::CreateTrackEditor

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyToolsEditor/Private/Sequencer/SubAssemblyTrackEditor.h, строка 25 · prototype

```
TSharedRef<ISequencerTrackEditor> FSubAssemblyTrackEditor::CreateTrackEditor(TSharedRef<ISequencer> OwningSequencer)
```

[Разбор связанной реализации](symbols-0860.md#sym-859946)

<a id="sym-859977"></a>

## FSubAssemblyTrackEditor::BuildAddTrackMenu

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyToolsEditor/Private/Sequencer/SubAssemblyTrackEditor.h, строка 28 · prototype

```
void FSubAssemblyTrackEditor::BuildAddTrackMenu(FMenuBuilder & MenuBuilder)
```

[Разбор связанной реализации](symbols-0860.md#sym-859953)

Комментарий исходника

```
~ Begin ISequencerTrackEditor interface
```

<a id="sym-859978"></a>

## FSubAssemblyTrackEditor::BuildOutlinerEditWidget

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyToolsEditor/Private/Sequencer/SubAssemblyTrackEditor.h, строка 29 · prototype

```
TSharedPtr<SWidget> FSubAssemblyTrackEditor::BuildOutlinerEditWidget(const FGuid & ObjectBinding,UMovieSceneTrack * Track,const FBuildEditWidgetParams & Params)
```

[Разбор связанной реализации](symbols-0860.md#sym-859957)

<a id="sym-859979"></a>

## FSubAssemblyTrackEditor::BuildOutlinerColumnWidget

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyToolsEditor/Private/Sequencer/SubAssemblyTrackEditor.h, строка 30 · prototype

```
TSharedPtr<SWidget> FSubAssemblyTrackEditor::BuildOutlinerColumnWidget(const FBuildColumnWidgetParams & Params,const FName & ColumnName)
```

[Разбор связанной реализации](symbols-0860.md#sym-859958)

<a id="sym-859980"></a>

## FSubAssemblyTrackEditor::HandleAssetAdded

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyToolsEditor/Private/Sequencer/SubAssemblyTrackEditor.h, строка 31 · prototype

```
bool FSubAssemblyTrackEditor::HandleAssetAdded(UObject * Asset,const FGuid & TargetObjectGuid)
```

[Разбор связанной реализации](symbols-0860.md#sym-859949)

<a id="sym-859981"></a>

## FSubAssemblyTrackEditor::OnDrop

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyToolsEditor/Private/Sequencer/SubAssemblyTrackEditor.h, строка 32 · prototype

```
FReply FSubAssemblyTrackEditor::OnDrop(const FDragDropEvent & DragDropEvent,const FSequencerDragDropParams & DragDropParams)
```

[Разбор связанной реализации](symbols-0860.md#sym-859950)

<a id="sym-859982"></a>

## FSubAssemblyTrackEditor::MakeSectionInterface

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyToolsEditor/Private/Sequencer/SubAssemblyTrackEditor.h, строка 33 · prototype

```
TSharedRef<ISequencerSection> FSubAssemblyTrackEditor::MakeSectionInterface(UMovieSceneSection & SectionObject,UMovieSceneTrack & Track,FGuid ObjectBinding)
```

[Разбор связанной реализации](symbols-0860.md#sym-859952)

<a id="sym-859983"></a>

## FSubAssemblyTrackEditor::SupportsSequence

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyToolsEditor/Private/Sequencer/SubAssemblyTrackEditor.h, строка 34 · prototype

```
bool FSubAssemblyTrackEditor::SupportsSequence(UMovieSceneSequence * InSequence) const
```

[Разбор связанной реализации](symbols-0860.md#sym-859948)

<a id="sym-859984"></a>

## FSubAssemblyTrackEditor::GetSubTrackClass

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyToolsEditor/Private/Sequencer/SubAssemblyTrackEditor.h, строка 38 · prototype

```
TSubclassOf<UMovieSceneSubTrack> FSubAssemblyTrackEditor::GetSubTrackClass() const
```

[Разбор связанной реализации](symbols-0860.md#sym-859947)

Комментарий исходника

```
~ Begin FSubTrackEditor interface
```

<a id="sym-859985"></a>

## FSubAssemblyTrackEditor::AddSubAssemblyTrack

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyToolsEditor/Private/Sequencer/SubAssemblyTrackEditor.h, строка 43 · prototype

```
UMovieSceneSubAssemblyTrack * FSubAssemblyTrackEditor::AddSubAssemblyTrack(ESubAssemblyTrackType TrackType)
```

[Разбор связанной реализации](symbols-0860.md#sym-859956)

Комментарий исходника

```
Adds a new SubAssembly Track to the focused movie scene, and sets it Track Type appropriately
```

<a id="sym-859986"></a>

## FSubAssemblyTrackEditor::BuildAddSubSequenceComboButtonContent

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyToolsEditor/Private/Sequencer/SubAssemblyTrackEditor.h, строка 46 · prototype

```
TSharedRef<SWidget> FSubAssemblyTrackEditor::BuildAddSubSequenceComboButtonContent(UE::Sequencer::TWeakViewModelPtr<UE::Sequencer::FViewModel> WeakViewModel)
```

[Разбор связанной реализации](symbols-0860.md#sym-859959)

Комментарий исходника

```
Build the menu to display when clicking the "+" button on a SubAssembly Track
```

<a id="sym-859987"></a>

## FSubAssemblyTrackEditor::BuildAssetPicker

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyToolsEditor/Private/Sequencer/SubAssemblyTrackEditor.h, строка 49 · prototype

```
TSharedRef<SWidget> FSubAssemblyTrackEditor::BuildAssetPicker(UMovieSceneSubAssemblyTrack * Track,TArray<FTopLevelAssetPath> ClassPaths,bool bUseAssetAsTemplate)
```

[Разбор связанной реализации](symbols-0860.md#sym-859964)

Комментарий исходника

```
Build an Asset Picker widget that will only display assets matching one of the input class paths
```

<a id="sym-859988"></a>

## FSubAssemblyTrackEditor::AddNewSequenceSubMenu

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyToolsEditor/Private/Sequencer/SubAssemblyTrackEditor.h, строка 52 · prototype

```
void FSubAssemblyTrackEditor::AddNewSequenceSubMenu(FMenuBuilder & MenuBuilder,UMovieSceneSubAssemblyTrack * Track)
```

[Разбор связанной реализации](symbols-0860.md#sym-859960)

Комментарий исходника

```
Adds the "New Sequence" submenu to the SubAssembly track menu
```

<a id="sym-859989"></a>

## FSubAssemblyTrackEditor::AddReferenceSubMenu

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyToolsEditor/Private/Sequencer/SubAssemblyTrackEditor.h, строка 55 · prototype

```
void FSubAssemblyTrackEditor::AddReferenceSubMenu(FMenuBuilder & MenuBuilder,UMovieSceneSubAssemblyTrack * Track)
```

[Разбор связанной реализации](symbols-0860.md#sym-859963)

Комментарий исходника

```
Adds the "Reference" Sequence submenu to the SubAssembly track menu
```

<a id="sym-859990"></a>

## FSubAssemblyTrackEditor::OnAssetSelectedAsTemplate

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyToolsEditor/Private/Sequencer/SubAssemblyTrackEditor.h, строка 58 · prototype

```
void FSubAssemblyTrackEditor::OnAssetSelectedAsTemplate(const FAssetData & AssetData,UMovieSceneSubAssemblyTrack * Track)
```

[Разбор связанной реализации](symbols-0860.md#sym-859967)

Комментарий исходника

```
Callback when an asset is selected in the asset picker as a template for a new sequence to add to the track
```

<a id="sym-859991"></a>

## FSubAssemblyTrackEditor::OnAssetEnterPressedAsTemplate

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyToolsEditor/Private/Sequencer/SubAssemblyTrackEditor.h, строка 61 · prototype

```
void FSubAssemblyTrackEditor::OnAssetEnterPressedAsTemplate(const TArray<FAssetData> & AssetData,UMovieSceneSubAssemblyTrack * Track)
```

[Разбор связанной реализации](symbols-0860.md#sym-859968)

Комментарий исходника

```
Callback when one or more assets are selected in the asset picker as a template for a new sequence to add to the track
```

<a id="sym-859992"></a>

## FSubAssemblyTrackEditor::OnAssetSelectedAsReference

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyToolsEditor/Private/Sequencer/SubAssemblyTrackEditor.h, строка 64 · prototype

```
void FSubAssemblyTrackEditor::OnAssetSelectedAsReference(const FAssetData & AssetData,UMovieSceneSubAssemblyTrack * Track)
```

[Разбор связанной реализации](symbols-0860.md#sym-859969)

Комментарий исходника

```
Callback when an asset is selected in the asset picker as a reference to add to the track
```

<a id="sym-859993"></a>

## FSubAssemblyTrackEditor::OnAssetEnterPressedAsReference

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyToolsEditor/Private/Sequencer/SubAssemblyTrackEditor.h, строка 67 · prototype

```
void FSubAssemblyTrackEditor::OnAssetEnterPressedAsReference(const TArray<FAssetData> & AssetData,UMovieSceneSubAssemblyTrack * Track)
```

[Разбор связанной реализации](symbols-0860.md#sym-859970)

Комментарий исходника

```
Callback when one or more assets are selected in the asset picker as a reference to add to the track
```

<a id="sym-859994"></a>

## FSubAssemblyTrackEditor::AddNewSequenceToTrack

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyToolsEditor/Private/Sequencer/SubAssemblyTrackEditor.h, строка 70 · prototype

```
void FSubAssemblyTrackEditor::AddNewSequenceToTrack(UMovieSceneSubAssemblyTrack * Track,UObject * TemplateObject)
```

[Разбор связанной реализации](symbols-0860.md#sym-859966)

Комментарий исходника

```
Creates and adds a new sequence to the input Track, then finds the newly created SubAssemblySection and assigns the input TemplateObject to it
```

<a id="sym-859995"></a>

## FSubAssemblyTrackEditor::AddDroppedAsset

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyToolsEditor/Private/Sequencer/SubAssemblyTrackEditor.h, строка 73 · prototype

```
bool FSubAssemblyTrackEditor::AddDroppedAsset(UObject * Asset,UMovieSceneSubAssemblyTrack * Track,FFrameNumber FrameNumber)
```

[Разбор связанной реализации](symbols-0860.md#sym-859951)

Комментарий исходника

```
Adds the input Asset onto the input Track (or a new Track if that is null) at the input FrameNumber
```

<a id="sym-859996"></a>

## FSubAssemblyTrackEditor::OnDroppedAsTemplate

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyToolsEditor/Private/Sequencer/SubAssemblyTrackEditor.h, строка 76 · prototype

```
void FSubAssemblyTrackEditor::OnDroppedAsTemplate(UObject * Asset,UMovieSceneSubAssemblyTrack * Track,FFrameNumber FrameNumber)
```

[Разбор связанной реализации](symbols-0860.md#sym-859971)

Комментарий исходника

```
Callback when an asset is dropped and handled by this track editor to be added as a template for a new sequence
```

<a id="sym-859997"></a>

## FSubAssemblyTrackEditor::OnDroppedAsReference

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyToolsEditor/Private/Sequencer/SubAssemblyTrackEditor.h, строка 79 · prototype

```
void FSubAssemblyTrackEditor::OnDroppedAsReference(UMovieSceneSequence * Sequence,UMovieSceneSubAssemblyTrack * Track,FFrameNumber FrameNumber)
```

[Разбор связанной реализации](symbols-0860.md#sym-859972)

Комментарий исходника

```
Callback when an asset is dropped and handled by this track editor to be added as a reference
```

<a id="sym-859998"></a>

## FSubAssemblyTrackEditor::GetTrackTypeForAsset

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyToolsEditor/Private/Sequencer/SubAssemblyTrackEditor.h, строка 82 · prototype

```
ESubAssemblyTrackType FSubAssemblyTrackEditor::GetTrackTypeForAsset(UObject * Asset)
```

[Разбор связанной реализации](symbols-0860.md#sym-859973)

Комментарий исходника

```
Return the appropriate track type for the input asset
```

<a id="sym-859999"></a>

## UE::CineAssemblyTools::Private::FindSequencer

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyToolsEditor/Private/TakeRecorder/CineAssemblyTakeRecorderIntegration.cpp, строка 37 · function

```
TSharedPtr<ISequencer> UE::CineAssemblyTools::Private::FindSequencer(ULevelSequence * InLevelSequence)
```

AST · строки 37–53

```
39 Если (!GEditor)
41   Возвращает nullptr
44 Объявляет — UAssetEditorSubsystem* EditorSubsystem = GEditor->GetEditorSubsystem<UAssetEditorSubsystem>();
45 Если (!EditorSubsystem)
47   Возвращает nullptr
50 Объявляет — IAssetEditorInstance* AssetEditor = EditorSubsystem->FindEditorForAsset(InLevelSequence, false);
51 Объявляет — ILevelSequenceEditorToolkit* LevelSequenceEditor = static_cast<ILevelSequenceEditorToolkit*>(AssetEditor);
52 Возвращает LevelSequenceEditor ? LevelSequenceEditor->GetSequencer() : nullptr
```

<a id="sym-860000"></a>

## UE::CineAssemblyTools::Private::IsFullRangeSection

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyToolsEditor/Private/TakeRecorder/CineAssemblyTakeRecorderIntegration.cpp, строка 56 · function

```
bool UE::CineAssemblyTools::Private::IsFullRangeSection(const UMovieSceneSubSection * InSubSection)
```

AST · строки 56–59

```
58 Возвращает InSubSection && InSubSection->FindDecoration<UCineAssemblyFullRangeDecoration>() != nullptr
```

