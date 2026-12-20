# Записи 1495001–1496000

[По модулям](README.md) · [Предыдущий том](symbols-1495.md) · [Следующий том](symbols-1497.md)

<a id="sym-1495001"></a>

## FNetworkPlatformFile::GetVersionInfo

Source/Runtime/NetworkFile/Private/NetworkPlatformFile.cpp, строка 890 · function

```
FString FNetworkPlatformFile::GetVersionInfo() const
```

Возвращает результат FString без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 890–893

```
892 Возвращает FString()
```

<a id="sym-1495002"></a>

## FNetworkPlatformFile::SendReadMessage

Source/Runtime/NetworkFile/Private/NetworkPlatformFile.cpp, строка 895 · function

```
bool FNetworkPlatformFile::SendReadMessage(uint8 * Destination,int64 BytesToRead)
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 895–900

```
899 Возвращает true
```

<a id="sym-1495003"></a>

## FNetworkPlatformFile::SendWriteMessage

Source/Runtime/NetworkFile/Private/NetworkPlatformFile.cpp, строка 902 · function

```
bool FNetworkPlatformFile::SendWriteMessage(const uint8 * Source,int64 BytesToWrite)
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 902–907

```
906 Возвращает true
```

<a id="sym-1495004"></a>

## FNetworkPlatformFile::SendMessageToServer

Source/Runtime/NetworkFile/Private/NetworkPlatformFile.cpp, строка 909 · function

```
bool FNetworkPlatformFile::SendMessageToServer(const TCHAR * Message,IPlatformFile::IFileServerMessageHandler * Handler)
```

AST · строки 909–935

```
911 Ветка препроцессора — #if WITH_COTF
912   Если (!Connection->IsConnected())
914     Возвращает false
916   Если (FCString::Stricmp(Message, TEXT("RecompileShaders")) == 0)
918     Объявляет — UE::Cook::FCookOnTheFlyRequest Request(UE::Cook::ECookOnTheFlyMessage::RecompileShaders);
920     Объявляет — TUniquePtr<FArchive> Ar = Request.WriteBody();
921     Вызывает Handler->FillPayload(*Ar)
924     Объявляет — UE::Cook::FCookOnTheFlyResponse Response = Connection->SendRequest(Request).Get();
925     Если (Response.IsOk())
927       Объявляет — TUniquePtr<FArchive> Ar = Response.ReadBody();
928       Вызывает Handler->ProcessResponse(*Ar)
931     Возвращает Response.IsOk()
934 Возвращает false
```

<a id="sym-1495005"></a>

## FAsyncNetworkWriteWorker::FAsyncNetworkWriteWorker

Source/Runtime/NetworkFile/Private/NetworkPlatformFile.cpp, строка 954 · function

```
FAsyncNetworkWriteWorker::FAsyncNetworkWriteWorker(const TCHAR * InFilename,FArrayReader & InArchive,FDateTime InServerTimeStamp,IPlatformFile & InInnerPlatformFile)
```

AST · строки 954–961

```
955 Инициализирует — : Filename(InFilename) , FileArchive(&InArchive) , ServerTimeStamp(InServerTimeStamp) , InnerPlatformFile(InInnerPlatformFile) , Event(nullptr)
960 Пустое тело функции.
```

<a id="sym-1495006"></a>

## FAsyncNetworkWriteWorker::FAsyncNetworkWriteWorker

Source/Runtime/NetworkFile/Private/NetworkPlatformFile.cpp, строка 963 · function

```
FAsyncNetworkWriteWorker::FAsyncNetworkWriteWorker(const TCHAR * InFilename,TUniquePtr<FArrayReader> InArchive,FDateTime InServerTimeStamp,IPlatformFile & InInnerPlatformFile,FScopedEvent * InEvent)
```

AST · строки 963–971

```
964 Инициализирует — : Filename(InFilename) , FileArchive(InArchive.Get()) , FileArchiveOwner(MoveTemp(InArchive)) , ServerTimeStamp(InServerTimeStamp) , InnerPlatformFile(InInnerPlatformFile) , Event(InEvent)
970 Пустое тело функции.
```

<a id="sym-1495007"></a>

## FAsyncNetworkWriteWorker::DoWork

Source/Runtime/NetworkFile/Private/NetworkPlatformFile.cpp, строка 974 · function

```
void FAsyncNetworkWriteWorker::DoWork()
```

AST · строки 974–1047

```
978 Объявляет — uint64 FileSize = 0;
979 Операция — *FileArchive << FileSize
981 Объявляет — bool bCopiedExternally = (FileSize == MAX_uint64);
983 Если (!bCopiedExternally && InnerPlatformFile.FileExists(*Filename) )
985   Вызывает InnerPlatformFile.SetReadOnly(*Filename, false)
986   Вызывает InnerPlatformFile.DeleteFile(*Filename)
989 Если (ServerTimeStamp != FDateTime::MinValue())
991   Если (!bCopiedExternally)
993     Объявляет — FString TempFilename = Filename + TEXT(".tmp");
994     Вызывает InnerPlatformFile.CreateDirectoryTree(*FPaths::GetPath(Filename))
996     Объявляет — TUniquePtr<IFileHandle> FileHandle;
997     Вызывает FileHandle.Reset(InnerPlatformFile.OpenWrite(*TempFilename))
999     Если (!FileHandle)
1001       Вызывает UE_LOGF(LogNetworkPlatformFile, Fatal, "Could not open file for writing '%ls'.", *TempFilename)
1006     Объявляет — uint64 RemainingData = FileSize;
1007     Если (!FileHandle->Write(FileArchive->GetData() + FileArchive->Tell(), FileSize))
1009       Вызывает UE_LOGF(LogNetworkPlatformFile, Fatal, "Could not write '%ls'.", *TempFilename)
1011     Вызывает FileArchive->Seek(FileArchive->Tell() + FileSize)
1014     Если (Event)
1016       Записывает в FileArchive значение nullptr
1017       Вызывает FileArchiveOwner.Reset()
1020     Если (InnerPlatformFile.FileSize(*TempFilename) != FileSize)
1022       Вызывает UE_LOGF(LogNetworkPlatformFile, Fatal, "Did not write '%ls'.", *TempFilename)
1027     Вызывает InnerPlatformFile.MoveFile(*Filename, *TempFilename)
1030     Вызывает InnerPlatformFile.SetTimeStamp(*Filename, ServerTimeStamp)
1032     Объявляет — FDateTime CheckTime = InnerPlatformFile.GetTimeStamp(*Filename);
1033     Если (CheckTime < ServerTimeStamp)
1035       Вызывает UE_LOGF(LogNetworkPlatformFile, Fatal, "Could Not Set Timestamp '%ls'  %ls < %ls.", *Filename, *CheckTime.ToString(), *ServerTimeStamp.ToString())
1040 Если (Event)
1042   Если (OutstandingAsyncWrites.Decrement() == 0)
1044     Вызывает Event->Trigger()
```

<a id="sym-1495008"></a>

## FAsyncNetworkWriteWorker::GetStatId

Source/Runtime/NetworkFile/Private/NetworkPlatformFile.cpp, строка 1049 · function

```
TStatId FAsyncNetworkWriteWorker::GetStatId() const
```

Возвращает результат TStatId без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1049–1053

```
1051 Возвращает TStatId()
```

<a id="sym-1495009"></a>

## SyncWriteFile

Source/Runtime/NetworkFile/Private/NetworkPlatformFile.cpp, строка 1059 · function

```
void SyncWriteFile(FArrayReader * Archive,const FString & Filename,FDateTime ServerTimeStamp,IPlatformFile & InnerPlatformFile)
```

AST · строки 1059–1062

```
1061 Вызывает (new FAutoDeleteAsyncTask<FAsyncNetworkWriteWorker>(*Filename, *Archive, ServerTimeStamp, InnerPlatformFile))->StartSynchronousTask()
```

<a id="sym-1495010"></a>

## AsyncWriteFile

Source/Runtime/NetworkFile/Private/NetworkPlatformFile.cpp, строка 1064 · function

```
void AsyncWriteFile(TUniquePtr<FArrayReader> Archive,const FString & Filename,FDateTime ServerTimeStamp,IPlatformFile & InnerPlatformFile,FScopedEvent * Event)
```

AST · строки 1064–1067

```
1066 Вызывает (new FAutoDeleteAsyncTask<FAsyncNetworkWriteWorker>(*Filename, MoveTemp(Archive), ServerTimeStamp, InnerPlatformFile, Event))->StartBackgroundTask()
```

<a id="sym-1495011"></a>

## AsyncReadUnsolicitedFiles

Source/Runtime/NetworkFile/Private/NetworkPlatformFile.cpp, строка 1069 · function

```
void AsyncReadUnsolicitedFiles(int32 InNumUnsolictedFiles,FNetworkPlatformFile & InNetworkFile,IPlatformFile & InInnerPlatformFile,FString & InServerEngineDir,FString & InServerProjectDir,FString & InServerEnginePlatformExtensionsDir,FString & InServerProjectPlatformExtensionsDir,FScopedEvent * InNetworkDoneEvent,FScopedEvent * InWritingDoneEvent)
```

AST с фрагментами · строки 1069–1133

```
1071 Операция — class FAsyncReadUnsolicitedFile : public FNonAbandonableTask { public: int32 NumUnsolictedFiles; FNetworkPlatformFile& NetworkFile; IPlatformFile& InnerPlatformFile; FString ServerEngineDir; FString ServerProjectDir; FString ServerEnginePlatformExtensionsDir; FString ServerProjectPlatformExtensionsDir; FScopedEvent* NetworkDoneEvent; // finished using the network FScopedEvent* WritingDoneEvent; // finished writing the files to disk FAsyncReadUnsolicitedFile(int32 In_NumUnsolictedFiles, FNetworkPlatformFile* In_NetworkFile, IPlatformFile* In_InnerPlatformFile, FString& In_ServerEngineDir, FString& In_ServerProjectDir, FString In_ServerEnginePlatformExtensionsDir, FString In_ServerProjectPlatformExtensionsDir, FScopedEvent *In_NetworkDoneEvent, FScopedEvent *In_WritingDoneEvent) : NumUnsolictedFiles(In_NumUnsolictedFiles) , NetworkFile(*In_NetworkFile) , InnerPlatformFile(*In_InnerPlatformFile) , ServerEngineDir(In_ServerEngineDir) , ServerProjectDir(In_ServerProjectDir) , ServerEnginePlatformExtensionsDir(In_ServerEnginePlatformExtensionsDir) , ServerProjectPlatformExtensionsDir(In_ServerProjectPlatformExtensionsDir) , NetworkDoneEvent(In_NetworkDoneEvent) , WritingDoneEvent(In_WritingDoneEvent) { } /** Write the file */ void DoWork() { OutstandingAsyncWrites.Add( NumUnsolictedFiles ); for (int32 Index = 0; Index < NumUnsolictedFiles; Index++) { TUniquePtr<FArrayReader> UnsolictedResponse(new FArrayReader); if (!NetworkFile.ReceiveResponse(*UnsolictedResponse)) { UE_LOGF(LogNetworkPlatformFile, Fatal, "Receive failure!"); return; } FString UnsolictedReplyFile; *UnsolictedResponse << UnsolictedReplyFile; if (!UnsolictedReplyFile.IsEmpty()) { FNetworkPlatformFile::ConvertServerFilenameToClientFilename(UnsolictedReplyFile, ServerEngineDir, ServerProjectDir, ServerEnginePlatformExtensionsDir, ServerProjectPlatformExtensionsDir); // get the server file timestamp FDateTime UnsolictedServerTimeStamp; *UnsolictedResponse << UnsolictedServerTimeStamp; // write the file by pulling out of the FArrayReader AsyncWriteFile(MoveTemp(UnsolictedResponse), UnsolictedReplyFile, UnsolictedServerTimeStamp, InnerPlatformFile, WritingDoneEvent); } } NetworkDoneEvent->Trigger(); } FORCEINLINE TStatId GetStatId() const { RETURN_QUICK_DECLARE_CYCLE_STAT(FAsyncReadUnsolicitedFile, STATGROUP_ThreadPoolAsyncTasks); } }
1132 Вызывает (new FAutoDeleteAsyncTask<FAsyncReadUnsolicitedFile>(InNumUnsolictedFiles, &InNetworkFile, &InInnerPlatformFile, InServerEngineDir, InServerProjectDir, InServerEnginePlatformExtensionsDir, InServerProjectPlatformExtensionsDir, InNetworkDoneEvent, InWritingDoneEvent))->StartSynchronousTask()
```

<a id="sym-1495012"></a>

## AsyncReadUnsolicitedFiles::FAsyncReadUnsolicitedFile::FAsyncReadUnsolicitedFile

Source/Runtime/NetworkFile/Private/NetworkPlatformFile.cpp, строка 1084 · function

```
AsyncReadUnsolicitedFiles::FAsyncReadUnsolicitedFile::FAsyncReadUnsolicitedFile(int32 In_NumUnsolictedFiles,FNetworkPlatformFile * In_NetworkFile,IPlatformFile * In_InnerPlatformFile,FString & In_ServerEngineDir,FString & In_ServerProjectDir,FString In_ServerEnginePlatformExtensionsDir,FString In_ServerProjectPlatformExtensionsDir,FScopedEvent * In_NetworkDoneEvent,FScopedEvent * In_WritingDoneEvent)
```

AST · строки 1084–1095

```
1085 Инициализирует — : NumUnsolictedFiles(In_NumUnsolictedFiles) , NetworkFile(*In_NetworkFile) , InnerPlatformFile(*In_InnerPlatformFile) , ServerEngineDir(In_ServerEngineDir) , ServerProjectDir(In_ServerProjectDir) , ServerEnginePlatformExtensionsDir(In_ServerEnginePlatformExtensionsDir) , ServerProjectPlatformExtensionsDir(In_ServerProjectPlatformExtensionsDir) , NetworkDoneEvent(In_NetworkDoneEvent) , WritingDoneEvent(In_WritingDoneEvent)
1094 Пустое тело функции.
```

<a id="sym-1495013"></a>

## AsyncReadUnsolicitedFiles::FAsyncReadUnsolicitedFile::DoWork

Source/Runtime/NetworkFile/Private/NetworkPlatformFile.cpp, строка 1098 · function

```
void AsyncReadUnsolicitedFiles::FAsyncReadUnsolicitedFile::DoWork()
```

AST · строки 1098–1124

```
1100 Вызывает OutstandingAsyncWrites.Add( NumUnsolictedFiles )
1101 Цикл — for (int32 Index = 0; Index < NumUnsolictedFiles; Index++)
1103   Объявляет — TUniquePtr<FArrayReader> UnsolictedResponse(new FArrayReader);
1104   Если (!NetworkFile.ReceiveResponse(*UnsolictedResponse))
1106     Вызывает UE_LOGF(LogNetworkPlatformFile, Fatal, "Receive failure!")
1107     Завершает вызов без значения
1109   Объявляет — FString UnsolictedReplyFile;
1110   Операция — *UnsolictedResponse << UnsolictedReplyFile
1112   Если (!UnsolictedReplyFile.IsEmpty())
1114     Вызывает FNetworkPlatformFile::ConvertServerFilenameToClientFilename(UnsolictedReplyFile, ServerEngineDir, ServerProjectDir, ServerEnginePlatformExtensionsDir, ServerProjectPlatformExtensionsDir)
1116     Объявляет — FDateTime UnsolictedServerTimeStamp;
1117     Операция — *UnsolictedResponse << UnsolictedServerTimeStamp
1120     Вызывает AsyncWriteFile(MoveTemp(UnsolictedResponse), UnsolictedReplyFile, UnsolictedServerTimeStamp, InnerPlatformFile, WritingDoneEvent)
1123 Вызывает NetworkDoneEvent->Trigger()
```

<a id="sym-1495014"></a>

## AsyncReadUnsolicitedFiles::FAsyncReadUnsolicitedFile::GetStatId

Source/Runtime/NetworkFile/Private/NetworkPlatformFile.cpp, строка 1126 · function

```
TStatId AsyncReadUnsolicitedFiles::FAsyncReadUnsolicitedFile::GetStatId() const
```

Передаёт управление RETURN_QUICK_DECLARE_CYCLE_STAT с аргументами FAsyncReadUnsolicitedFile, STATGROUP_ThreadPoolAsyncTasks. Сам вызов записан как отдельная инструкция.

AST · строки 1126–1129

```
1128 Вызывает RETURN_QUICK_DECLARE_CYCLE_STAT(FAsyncReadUnsolicitedFile, STATGROUP_ThreadPoolAsyncTasks)
```

<a id="sym-1495015"></a>

## FNetworkPlatformFile::IsMediaExtension

Source/Runtime/NetworkFile/Private/NetworkPlatformFile.cpp, строка 1135 · function

```
bool FNetworkPlatformFile::IsMediaExtension(const TCHAR * Ext)
```

AST · строки 1135–1145

```
1137 Если (*Ext != TEXT('.'))
1139   Возвращает MP4Extension.EndsWith(Ext)
1141 Иначе
1143   Возвращает MP4Extension == Ext
```

<a id="sym-1495016"></a>

## FNetworkPlatformFile::IsAdditionalCookedFileExtension

Source/Runtime/NetworkFile/Private/NetworkPlatformFile.cpp, строка 1147 · function

```
bool FNetworkPlatformFile::IsAdditionalCookedFileExtension(const TCHAR * Ext)
```

AST · строки 1147–1157

```
1149 Если (*Ext != TEXT('.'))
1151   Возвращает BulkFileExtension.EndsWith(Ext) || FontFileExtension.EndsWith(Ext) || ExpFileExtension.EndsWith(Ext)
1153 Иначе
1155   Возвращает BulkFileExtension == Ext || FontFileExtension == Ext || ExpFileExtension == Ext
```

<a id="sym-1495017"></a>

## FNetworkPlatformFile::EnsureFileIsLocal

Source/Runtime/NetworkFile/Private/NetworkPlatformFile.cpp, строка 1163 · function

```
void FNetworkPlatformFile::EnsureFileIsLocal(const FString & Filename)
```

AST · строки 1163–1373

```
1165 Объявляет — double StartTime;
1166 Объявляет — float ThisTime;
1167 Записывает в StartTime значение FPlatformTime::Seconds()
1169 Вызывает UE_LOGF(LogNetworkPlatformFile, Verbose, "Searching for %ls locally ", *Filename)
1172 Объявляет — FScopeLock ScopeLock(&SynchronizationObject);
1174 Если (CachedLocalFiles.Find(Filename) != NULL)
1176   Завершает вызов без значения
1179 Объявляет — bool bIncrementedPackageWaits = false;
1180 Если (FinishedAsyncNetworkReadUnsolicitedFiles)
1182   Если (FinishedAsyncNetworkReadUnsolicitedFiles->Get() == 0)
1184     Операция — ++UnsolicitedPackageWaits
1185     Записывает в bIncrementedPackageWaits значение true
1187   Операция — delete FinishedAsyncNetworkReadUnsolicitedFiles
1188   Записывает в FinishedAsyncNetworkReadUnsolicitedFiles значение NULL
1190 Если (FinishedAsyncWriteUnsolicitedFiles)
1192   Если (bIncrementedPackageWaits == false && FinishedAsyncWriteUnsolicitedFiles->Get() == 0)
1194     Операция — ++UnsolicitedPackageWaits
1196   Операция — delete FinishedAsyncWriteUnsolicitedFiles
1197   Записывает в FinishedAsyncWriteUnsolicitedFiles значение NULL
1201 Объявляет — FScopeLock ScopeLock(&SynchronizationObject);
1202 Записывает в ThisTime значение 1000.0f * float(FPlatformTime::Seconds() - StartTime)
1203 Обновляет TotalWaitForAsyncUnsolicitedPackages операцией += с ThisTime
1206 Если (CachedLocalFiles.Find(Filename) != NULL)
1208   Операция — ++UnsolicitedPackagesHits
1209   Завершает вызов без значения
1212 Вызывает UE_LOGF(LogNetworkPlatformFile, Verbose, "Attempting to get %ls from server", *Filename)
1215 Вызывает CachedLocalFiles.Add(Filename)
1216 Записывает в StartTime значение FPlatformTime::Seconds()
1220 Если (InnerPlatformFile->FileExists(*Filename))
1222   Операция — ++TotalFilesFoundLocally
1223   Вызывает UE_LOGF(LogNetworkPlatformFile, Verbose, "File %ls exists locally but wasn't in cache", *Filename)
1224   Завершает вызов без значения
1227 Операция — ++TotalFilesSynced
1231 Записывает в ThisTime значение 1000.0f * float(FPlatformTime::Seconds() - StartTime)
1235 Объявляет — FString Extension = FPaths::GetExtension(Filename, true);
1236 Объявляет — bool bIsCookable = GConfig && GConfig->IsReadyForUse() && (FPackageName::IsPackageExtension(*Extension) || IsMediaExtension(*Extension) || IsAdditionalCookedFileExtension(*Extension));
1240 Если (!bIsCookable && (ServerFiles.FindFile(Filename) == NULL))
1245   Вызывает UE_LOGF(LogNetworkPlatformFile, Verbose, "Didn't find %ls in server files list", *Filename)
1247   Ветка препроцессора — #if 0
1248     Объявляет — static bool sb_DumpedServer = false;
1249     Если (sb_DumpedServer == false)
1251       Вызывает FPlatformMisc::LowLevelOutputDebugStringf(TEXT("Dumping server files... %s not found\n"), *Filename)
1252       Цикл — for (TMap<FString, FServerTOC::FDirectory*>::TIterator ServerDumpIt(ServerFiles.Directories); ServerDumpIt; ++ServerDumpIt)
1254         Объявляет — FServerTOC::FDirectory& Directory = *ServerDumpIt.Value();
1255         Цикл — for (FServerTOC::FDirectory::TIterator DirDumpIt(Directory); DirDumpIt; ++DirDumpIt)
1257           Вызывает FPlatformMisc::LowLevelOutputDebugStringf(TEXT("%10s - %s\n"), *(DirDumpIt.Value().ToString()), *(DirDumpIt.Key()))
1260       Записывает в sb_DumpedServer значение true
1263   Завершает вызов без значения
1266 Если (bIsCookable && (FPackageName::GetAssetPackageExtension() == Extension))
1271   Объявляет — FString AlternatePackageName = FPaths::ChangeExtension(Filename, FPackageName::GetMapPackageExtension());
1272   Если (InnerPlatformFile->FileExists(*AlternatePackageName))
1274     Завершает вызов без значения
1279 Объявляет — FNetworkFileArchive Payload(NFS_Messages::SyncFile);
1280 Операция — Payload << (FString&)Filename
1282 Вызывает UE_LOGF(LogNetworkPlatformFile, Log, "Requesting file %ls", *Filename)
1284 Записывает в StartTime значение FPlatformTime::Seconds()
1287 Объявляет — FArrayReader Response;
1288 Если (!SendPayloadAndReceiveResponse(Payload, Response))
1290   Вызывает UE_LOGF(LogNetworkPlatformFile, Fatal, "Receive failure!")
1291   Завершает вызов без значения
1293 Записывает в ThisTime значение 1000.0f * float(FPlatformTime::Seconds() - StartTime)
1294 Обновляет TotalNetworkSyncTime операцией += с ThisTime
1297 Записывает в StartTime значение FPlatformTime::Seconds()
1299 Объявляет — FString ReplyFile;
1300 Операция — Response << ReplyFile
1301 Вызывает ConvertServerFilenameToClientFilename(ReplyFile)
1302 Вызывает check((ReplyFile == Filename) || (FPackageName::IsPackageFilename(Filename) && (FPathViews::GetBaseFilename(Filename) == FPathViews::GetBaseFilename(ReplyFile))) )
1305 Объявляет — FDateTime ServerTimeStamp;
1306 Операция — Response << ServerTimeStamp
1308 Если (ServerTimeStamp != FDateTime::MinValue())
1310   Вызывает UE_LOGF(LogNetworkPlatformFile, Verbose, "Succeeded in getting %ls from server", *Filename)
1312 Иначе
1314   Вызывает UE_LOGF(LogNetworkPlatformFile, Verbose, "File not found %ls from server", *Filename)
1318 Вызывает SyncWriteFile(&Response, ReplyFile, ServerTimeStamp, *InnerPlatformFile)
1320 Объявляет — int32 NumUnsolictedFiles;
1321 Операция — Response << NumUnsolictedFiles
1323 Если (NumUnsolictedFiles)
1325   Вызывает check( FinishedAsyncNetworkReadUnsolicitedFiles == NULL )
1326   Вызывает check( FinishedAsyncWriteUnsolicitedFiles == NULL )
1327   Обновляет TotalUnsolicitedPackages операцией += с NumUnsolictedFiles
1335   Объявляет — constexpr bool bWriteUnsolicitedAsync = false;
1337   Если (bWriteUnsolicitedAsync)
1339     Записывает в FinishedAsyncNetworkReadUnsolicitedFiles значение new FScopedEvent
1340     Записывает в FinishedAsyncWriteUnsolicitedFiles значение new FScopedEvent
1341     Вызывает AsyncReadUnsolicitedFiles(NumUnsolictedFiles, *this, *InnerPlatformFile, ServerEngineDir, ServerProjectDir, ServerEnginePlatformExtensionsDir, ServerProjectPlatformExtensionsDir, FinishedAsyncNetworkReadUnsolicitedFiles, FinishedAsyncWriteUnsolicitedFiles)
1343   Иначе
1345     Цикл — for (int32 Index = 0; Index < NumUnsolictedFiles; Index++)
1347       Объявляет — FArrayReader UnsolictedResponse;
1348       Если (!ReceiveResponse(UnsolictedResponse))
1350         Вызывает UE_LOGF(LogNetworkPlatformFile, Fatal, "Receive failure!")
1351         Завершает вызов без значения
1353       Объявляет — FString UnsolictedReplyFile;
1354       Операция — UnsolictedResponse << UnsolictedReplyFile
1356       Если (!UnsolictedReplyFile.IsEmpty())
1358         Вызывает ConvertServerFilenameToClientFilename(UnsolictedReplyFile)
1360         Объявляет — FDateTime UnsolictedServerTimeStamp;
1361         Операция — UnsolictedResponse << UnsolictedServerTimeStamp
1364         Вызывает SyncWriteFile(&UnsolictedResponse, UnsolictedReplyFile, UnsolictedServerTimeStamp, *InnerPlatformFile)
1370 Записывает в ThisTime значение 1000.0f * float(FPlatformTime::Seconds() - StartTime)
1371 Обновляет TotalWriteTime операцией += с ThisTime
```

<a id="sym-1495018"></a>

## FNetworkPlatformFile::MakeStandardNetworkFilename

Source/Runtime/NetworkFile/Private/NetworkPlatformFile.cpp, строка 1376 · function

```
void FNetworkPlatformFile::MakeStandardNetworkFilename(FString & Filename)
```

AST · строки 1376–1380

```
1378 Вызывает FPaths::MakeStandardFilename(Filename)
1379 Вызывает Filename.RemoveFromEnd(NetworkPlatformFileEndChop, ESearchCase::CaseSensitive)
```

<a id="sym-1495019"></a>

## FNetworkPlatformFile::IsInLocalDirectory

Source/Runtime/NetworkFile/Private/NetworkPlatformFile.cpp, строка 1382 · function

```
bool FNetworkPlatformFile::IsInLocalDirectory(const FString & Filename)
```

AST · строки 1382–1398

```
1385 Объявляет — FString Directory = FPaths::GetPath(Filename);
1388 Цикл — for (int32 DirIndex = 0; DirIndex < LocalDirectories.Num(); DirIndex++)
1390   Если (Directory.StartsWith(LocalDirectories[DirIndex]))
1392     Возвращает true
1397 Возвращает false
```

<a id="sym-1495020"></a>

## FNetworkPlatformFile::PerformHeartbeat

Source/Runtime/NetworkFile/Private/NetworkPlatformFile.cpp, строка 1400 · function

```
void FNetworkPlatformFile::PerformHeartbeat()
```

AST · строки 1400–1451

```
1403 Объявляет — FNetworkFileArchive Payload(NFS_Messages::Heartbeat);
1408 Объявляет — FArrayReader Response;
1410 Объявляет — FScopeLock ScopeLock(&SynchronizationObject);
1411 Если (!SendPayloadAndReceiveResponse(Payload, Response))
1413   Завершает вызов без значения
1418 Объявляет — TArray<FString> UpdatedFiles;
1419 Операция — Response << UpdatedFiles
1425 Объявляет — TArray<FString> PackageNames;
1426 Цикл — for (int32 FileIndex = 0; FileIndex < UpdatedFiles.Num(); FileIndex++)
1429   Объявляет — FString LocalFileName = UpdatedFiles[FileIndex];
1430   Вызывает ConvertServerFilenameToClientFilename( LocalFileName )
1432   Вызывает UE_LOGF(LogNetworkPlatformFile, Log, "Server updated file '%ls', deleting local copy %ls", *UpdatedFiles[FileIndex], *LocalFileName)
1434   Объявляет — FString PackageName;
1435   Если (FPackageName::TryConvertFilenameToLongPackageName(LocalFileName, PackageName))
1437     Вызывает PackageNames.Add(PackageName)
1439   Иначе
1441     Вызывает UE_LOGF(LogNetworkPlatformFile, Log, "Unable to convert filename to package name %ls", *LocalFileName)
1444   Вызывает OnFileUpdated(LocalFileName)
1447 Если ( PackageNames.Num() > 0 )
1449   Вызывает FCoreUObjectDelegates::NetworkFileRequestPackageReload.ExecuteIfBound(PackageNames)
```

<a id="sym-1495021"></a>

## FNetworkPlatformFile::OnFileUpdated

Source/Runtime/NetworkFile/Private/NetworkPlatformFile.cpp, строка 1453 · function

```
void FNetworkPlatformFile::OnFileUpdated(const FString & LocalFileName)
```

AST · строки 1453–1461

```
1455 Если (InnerPlatformFile->FileExists(*LocalFileName) && InnerPlatformFile->DeleteFile(*LocalFileName) == false)
1457   Вызывает UE_LOGF(LogNetworkPlatformFile, Error, "Failed to delete %ls, someone is probably accessing without FNetworkPlatformFile, or we need better thread protection", *LocalFileName)
1459 Вызывает CachedLocalFiles.Remove(LocalFileName)
1460 Вызывает ServerFiles.AddFileOrDirectory(LocalFileName, FDateTime::UtcNow())
```

<a id="sym-1495022"></a>

## FNetworkPlatformFile::ConvertServerFilenameToClientFilename

Source/Runtime/NetworkFile/Private/NetworkPlatformFile.cpp, строка 1463 · function

```
void FNetworkPlatformFile::ConvertServerFilenameToClientFilename(FString & FilenameToConvert,const FString & InServerEngineDir,const FString & InServerProjectDir,const FString & InServerEnginePlatformExtensionsDir,const FString & InServerProjectPlatformExtensionsDir)
```

AST · строки 1463–1481

```
1465 Если (FilenameToConvert.StartsWith(InServerEngineDir))
1467   Записывает в FilenameToConvert значение FilenameToConvert.Replace(*InServerEngineDir, *(FPaths::EngineDir()))
1469 Иначе
1469   Если (FilenameToConvert.StartsWith(InServerProjectDir))
1471     Записывает в FilenameToConvert значение FilenameToConvert.Replace(*InServerProjectDir, *(FPaths::ProjectDir()))
1473   Иначе
1473     Если (FilenameToConvert.StartsWith(InServerEnginePlatformExtensionsDir))
1475       Записывает в FilenameToConvert значение FilenameToConvert.Replace(*InServerEnginePlatformExtensionsDir, *(UnsafeEnginePlatformExtensionDir()))
1477     Иначе
1477       Если (FilenameToConvert.StartsWith(InServerProjectPlatformExtensionsDir))
1479         Записывает в FilenameToConvert значение FilenameToConvert.Replace(*InServerProjectPlatformExtensionsDir, *(UnsafeProjectPlatformExtensionDir()))
```

<a id="sym-1495023"></a>

## FNetworkPlatformFile::Tick

Source/Runtime/NetworkFile/Private/NetworkPlatformFile.cpp, строка 1483 · function

```
void FNetworkPlatformFile::Tick()
```

AST · строки 1483–1522

```
1486 Объявляет — static double StartTime = FPlatformTime::Seconds();
1488 Объявляет — bool bShouldPerformHeartbeat = true;
1489 Если ((FPlatformTime::Seconds() - StartTime) > HeartbeatFrequency && HeartbeatFrequency >= 0 )
1493   Если (IsAsyncLoading() && bShouldPerformHeartbeat)
1495     Записывает в bShouldPerformHeartbeat значение false
1499   Объявляет — FScopeLock S(&SynchronizationObject);
1500   Если (FinishedAsyncNetworkReadUnsolicitedFiles && bShouldPerformHeartbeat)
1502     Если ( FinishedAsyncNetworkReadUnsolicitedFiles->IsReady() )
1504       Операция — delete FinishedAsyncNetworkReadUnsolicitedFiles
1505       Записывает в FinishedAsyncNetworkReadUnsolicitedFiles значение nullptr
1507     Иначе
1509       Записывает в bShouldPerformHeartbeat значение false
1514   Если ( bShouldPerformHeartbeat )
1516     Записывает в StartTime значение FPlatformTime::Seconds()
1519     Вызывает PerformHeartbeat()
```

<a id="sym-1495024"></a>

## FNetworkPlatformFile::Exec_Runtime

Source/Runtime/NetworkFile/Private/NetworkPlatformFile.cpp, строка 1524 · function

```
bool FNetworkPlatformFile::Exec_Runtime(class UWorld * InWorld,const TCHAR * Cmd,FOutputDevice & Ar)
```

AST · строки 1524–1557

```
1526 Если (FParse::Command(&Cmd, TEXT("networkfile")))
1528   Если ( FParse::Command(&Cmd, TEXT("stats")))
1531     Вызывает Ar.Logf(TEXT("Network platform file %s stats\n" "TotalWriteTime \t%fms \n" "TotalNetworkSyncTime \t%fms \n" "TotalTimeSpentInUnsolicitedPackages \t%fms \n" "TotalWaitForAsyncUnsolicitedPackages \t%fms \n" "TotalFilesSynced \t%d \n" "TotalFilesFoundLocally \t%d\n" "TotalUnsolicitedPackages \t%d \n" "UnsolicitedPackagesHits \t%d \n" "UnsolicitedPackageWaits \t%d \n"), GetTypeName(), TotalWriteTime, TotalNetworkSyncTime, TotalTimeSpentInUnsolicitedPackages, TotalWaitForAsyncUnsolicitedPackages, TotalFilesSynced, TotalFilesFoundLocally, TotalUnsolicitedPackages, UnsolicitedPackagesHits, UnsolicitedPackageWaits)
1553     Возвращает false
1556 Возвращает false
```

<a id="sym-1495025"></a>

## FNetworkFileModule::GetPlatformFile

Source/Runtime/NetworkFile/Private/NetworkPlatformFile.cpp, строка 1565 · function

```
IPlatformFile * FNetworkFileModule::GetPlatformFile()
```

AST · строки 1565–1569

```
1567 Объявляет — static TUniquePtr<IPlatformFile> AutoDestroySingleton = MakeUnique<FNetworkPlatformFile>();
1568 Возвращает AutoDestroySingleton.Get()
```

<a id="sym-1495026"></a>

## IMPLEMENT_MODULE

Source/Runtime/NetworkFile/Private/NetworkPlatformFile.cpp, строка 1571 · prototype

```
IMPLEMENT_MODULE(FNetworkFileModule,NetworkFile)
```

[Одноимённые определения макроса](macros.md#macro-656)

<a id="sym-1495027"></a>

## DECLARE_LOG_CATEGORY_EXTERN

Source/Runtime/NetworkFile/Public/NetworkPlatformFile.h, строка 32 · prototype

```
DECLARE_LOG_CATEGORY_EXTERN(LogNetworkPlatformFile,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-328)

<a id="sym-1495028"></a>

## FNetworkPlatformFile::InitializeInternal

Source/Runtime/NetworkFile/Public/NetworkPlatformFile.h, строка 51 · prototype

```
bool FNetworkPlatformFile::InitializeInternal(IPlatformFile * Inner,const TCHAR * HostIP)
```

[Разбор связанной реализации](symbols-1495.md#sym-1494971)

Комментарий исходника

```
Initialize network platform file give the specified host IP

@param Inner Inner platform file
@param HostIP host IP address
@return true if the initialization succeeded, false otherwise
```

<a id="sym-1495029"></a>

## FNetworkPlatformFile::OnFileUpdated

Source/Runtime/NetworkFile/Public/NetworkPlatformFile.h, строка 53 · prototype

```
void FNetworkPlatformFile::OnFileUpdated(const FString & LocalFilename)
```

[Разбор связанной реализации](symbols-1496.md#sym-1495021)

<a id="sym-1495030"></a>

## FNetworkPlatformFile::GetTypeName

Source/Runtime/NetworkFile/Public/NetworkPlatformFile.h, строка 58 · function

```
const TCHAR * FNetworkPlatformFile::GetTypeName()
```

Возвращает результат TEXT с аргументами "NetworkFile". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 58–61

```
60 Возвращает TEXT("NetworkFile")
```

<a id="sym-1495031"></a>

## FNetworkPlatformFile::FNetworkPlatformFile

Source/Runtime/NetworkFile/Public/NetworkPlatformFile.h, строка 64 · prototype

```
FNetworkPlatformFile::FNetworkPlatformFile()
```

[Разбор связанной реализации](symbols-1495.md#sym-1494968)

Комментарий исходника

```
Constructor
```

<a id="sym-1495032"></a>

## FNetworkPlatformFile::~FNetworkPlatformFile

Source/Runtime/NetworkFile/Public/NetworkPlatformFile.h, строка 67 · prototype

```
FNetworkPlatformFile::~FNetworkPlatformFile()
```

[Разбор связанной реализации](symbols-1495.md#sym-1494977)

Комментарий исходника

```
Destructor
```

<a id="sym-1495033"></a>

## FNetworkPlatformFile::ShouldBeUsed

Source/Runtime/NetworkFile/Public/NetworkPlatformFile.h, строка 69 · prototype

```
bool FNetworkPlatformFile::ShouldBeUsed(IPlatformFile * Inner,const TCHAR * CmdLine) const
```

[Разбор связанной реализации](symbols-1495.md#sym-1494969)

<a id="sym-1495034"></a>

## FNetworkPlatformFile::Initialize

Source/Runtime/NetworkFile/Public/NetworkPlatformFile.h, строка 70 · prototype

```
bool FNetworkPlatformFile::Initialize(IPlatformFile * Inner,const TCHAR * CmdLine)
```

[Разбор связанной реализации](symbols-1495.md#sym-1494970)

<a id="sym-1495035"></a>

## FNetworkPlatformFile::InitializeAfterSetActive

Source/Runtime/NetworkFile/Public/NetworkPlatformFile.h, строка 71 · prototype

```
void FNetworkPlatformFile::InitializeAfterSetActive()
```

[Разбор связанной реализации](symbols-1495.md#sym-1494975)

<a id="sym-1495036"></a>

## FNetworkPlatformFile::GetLowerLevel

Source/Runtime/NetworkFile/Public/NetworkPlatformFile.h, строка 73 · function

```
IPlatformFile * FNetworkPlatformFile::GetLowerLevel()
```

AST · строки 73–76

```
75 Возвращает InnerPlatformFile
```

<a id="sym-1495037"></a>

## FNetworkPlatformFile::SetLowerLevel

Source/Runtime/NetworkFile/Public/NetworkPlatformFile.h, строка 77 · function

```
void FNetworkPlatformFile::SetLowerLevel(IPlatformFile * NewLowerLevel)
```

Выполняет присваивание InnerPlatformFile из NewLowerLevel. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 77–80

```
79 Записывает в InnerPlatformFile значение NewLowerLevel
```

<a id="sym-1495038"></a>

## FNetworkPlatformFile::GetTimeStampPair

Source/Runtime/NetworkFile/Public/NetworkPlatformFile.h, строка 81 · function

```
void FNetworkPlatformFile::GetTimeStampPair(const TCHAR * PathA,const TCHAR * PathB,FDateTime & OutTimeStampA,FDateTime & OutTimeStampB)
```

AST · строки 81–90

```
83 Записывает в OutTimeStampA значение GetTimeStamp(PathA)
84 Записывает в OutTimeStampB значение GetTimeStamp(PathB)
86 Если (GetLowerLevel() && OutTimeStampA == FDateTime::MinValue() && OutTimeStampB == FDateTime::MinValue())
88   Вызывает GetLowerLevel()->GetTimeStampPair(PathA, PathB, OutTimeStampA, OutTimeStampB)
```

<a id="sym-1495039"></a>

## FNetworkPlatformFile::GetName

Source/Runtime/NetworkFile/Public/NetworkPlatformFile.h, строка 92 · function

```
const TCHAR * FNetworkPlatformFile::GetName() const
```

Возвращает результат FNetworkPlatformFile::GetTypeName без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 92–95

```
94 Возвращает FNetworkPlatformFile::GetTypeName()
```

<a id="sym-1495040"></a>

## FNetworkPlatformFile::IsUsable

Source/Runtime/NetworkFile/Public/NetworkPlatformFile.h, строка 97 · function

```
bool FNetworkPlatformFile::IsUsable()
```

AST · строки 97–100

```
99 Возвращает bIsUsable
```

<a id="sym-1495041"></a>

## FNetworkPlatformFile::FileExists

Source/Runtime/NetworkFile/Public/NetworkPlatformFile.h, строка 102 · function

```
bool FNetworkPlatformFile::FileExists(const TCHAR * Filename)
```

AST · строки 102–107

```
104 Объявляет — FFileInfo Info;
105 Вызывает GetFileInfo(Filename, Info)
106 Возвращает Info.FileExists
```

<a id="sym-1495042"></a>

## FNetworkPlatformFile::FileSize

Source/Runtime/NetworkFile/Public/NetworkPlatformFile.h, строка 108 · function

```
int64 FNetworkPlatformFile::FileSize(const TCHAR * Filename)
```

AST · строки 108–113

```
110 Объявляет — FFileInfo Info;
111 Вызывает GetFileInfo(Filename, Info)
112 Возвращает Info.Size
```

<a id="sym-1495043"></a>

## FNetworkPlatformFile::DeleteFile

Source/Runtime/NetworkFile/Public/NetworkPlatformFile.h, строка 114 · prototype

```
bool FNetworkPlatformFile::DeleteFile(const TCHAR * Filename)
```

[Разбор связанной реализации](symbols-1495.md#sym-1494978)

<a id="sym-1495044"></a>

## FNetworkPlatformFile::IsReadOnly

Source/Runtime/NetworkFile/Public/NetworkPlatformFile.h, строка 115 · function

```
bool FNetworkPlatformFile::IsReadOnly(const TCHAR * Filename)
```

AST · строки 115–120

```
117 Объявляет — FFileInfo Info;
118 Вызывает GetFileInfo(Filename, Info)
119 Возвращает Info.ReadOnly
```

<a id="sym-1495045"></a>

## FNetworkPlatformFile::MoveFile

Source/Runtime/NetworkFile/Public/NetworkPlatformFile.h, строка 121 · prototype

```
bool FNetworkPlatformFile::MoveFile(const TCHAR * To,const TCHAR * From)
```

[Разбор связанной реализации](symbols-1495.md#sym-1494979)

<a id="sym-1495046"></a>

## FNetworkPlatformFile::SetReadOnly

Source/Runtime/NetworkFile/Public/NetworkPlatformFile.h, строка 122 · prototype

```
bool FNetworkPlatformFile::SetReadOnly(const TCHAR * Filename,bool bNewReadOnlyValue)
```

[Разбор связанной реализации](symbols-1495.md#sym-1494980)

<a id="sym-1495047"></a>

## FNetworkPlatformFile::GetTimeStamp

Source/Runtime/NetworkFile/Public/NetworkPlatformFile.h, строка 123 · function

```
FDateTime FNetworkPlatformFile::GetTimeStamp(const TCHAR * Filename)
```

AST · строки 123–128

```
125 Объявляет — FFileInfo Info;
126 Вызывает GetFileInfo(Filename, Info)
127 Возвращает Info.TimeStamp
```

<a id="sym-1495048"></a>

## FNetworkPlatformFile::SetTimeStamp

Source/Runtime/NetworkFile/Public/NetworkPlatformFile.h, строка 129 · prototype

```
void FNetworkPlatformFile::SetTimeStamp(const TCHAR * Filename,FDateTime DateTime)
```

[Разбор связанной реализации](symbols-1495.md#sym-1494981)

<a id="sym-1495049"></a>

## FNetworkPlatformFile::GetAccessTimeStamp

Source/Runtime/NetworkFile/Public/NetworkPlatformFile.h, строка 130 · function

```
FDateTime FNetworkPlatformFile::GetAccessTimeStamp(const TCHAR * Filename)
```

AST · строки 130–135

```
132 Объявляет — FFileInfo Info;
133 Вызывает GetFileInfo(Filename, Info)
134 Возвращает Info.AccessTimeStamp
```

<a id="sym-1495050"></a>

## FNetworkPlatformFile::GetFilenameOnDisk

Source/Runtime/NetworkFile/Public/NetworkPlatformFile.h, строка 136 · function

```
FString FNetworkPlatformFile::GetFilenameOnDisk(const TCHAR * Filename)
```

AST · строки 136–139

```
138 Возвращает Filename
```

<a id="sym-1495051"></a>

## FNetworkPlatformFile::OpenRead

Source/Runtime/NetworkFile/Public/NetworkPlatformFile.h, строка 140 · prototype

```
IFileHandle * FNetworkPlatformFile::OpenRead(const TCHAR * Filename,bool bAllowWrite=false)
```

[Разбор связанной реализации](symbols-1495.md#sym-1494982)

<a id="sym-1495052"></a>

## FNetworkPlatformFile::OpenWrite

Source/Runtime/NetworkFile/Public/NetworkPlatformFile.h, строка 141 · prototype

```
IFileHandle * FNetworkPlatformFile::OpenWrite(const TCHAR * Filename,bool bAppend=false,bool bAllowRead=false)
```

[Разбор связанной реализации](symbols-1495.md#sym-1494983)

<a id="sym-1495053"></a>

## FNetworkPlatformFile::DirectoryExists

Source/Runtime/NetworkFile/Public/NetworkPlatformFile.h, строка 142 · prototype

```
bool FNetworkPlatformFile::DirectoryExists(const TCHAR * Directory)
```

[Разбор связанной реализации](symbols-1495.md#sym-1494996)

<a id="sym-1495054"></a>

## FNetworkPlatformFile::CreateDirectoryTree

Source/Runtime/NetworkFile/Public/NetworkPlatformFile.h, строка 143 · prototype

```
bool FNetworkPlatformFile::CreateDirectoryTree(const TCHAR * Directory)
```

[Разбор связанной реализации](symbols-1495.md#sym-1494984)

<a id="sym-1495055"></a>

## FNetworkPlatformFile::CreateDirectory

Source/Runtime/NetworkFile/Public/NetworkPlatformFile.h, строка 144 · prototype

```
bool FNetworkPlatformFile::CreateDirectory(const TCHAR * Directory)
```

[Разбор связанной реализации](symbols-1495.md#sym-1494985)

<a id="sym-1495056"></a>

## FNetworkPlatformFile::DeleteDirectory

Source/Runtime/NetworkFile/Public/NetworkPlatformFile.h, строка 145 · prototype

```
bool FNetworkPlatformFile::DeleteDirectory(const TCHAR * Directory)
```

[Разбор связанной реализации](symbols-1495.md#sym-1494986)

<a id="sym-1495057"></a>

## FNetworkPlatformFile::GetStatData

Source/Runtime/NetworkFile/Public/NetworkPlatformFile.h, строка 147 · prototype

```
FFileStatData FNetworkPlatformFile::GetStatData(const TCHAR * FilenameOrDirectory)
```

[Разбор связанной реализации](symbols-1495.md#sym-1494987)

<a id="sym-1495058"></a>

## FNetworkPlatformFile::IterateDirectory

Source/Runtime/NetworkFile/Public/NetworkPlatformFile.h, строка 149 · prototype

```
bool FNetworkPlatformFile::IterateDirectory(const TCHAR * Directory,IPlatformFile::FDirectoryVisitor & Visitor)
```

[Разбор связанной реализации](symbols-1495.md#sym-1494988)

<a id="sym-1495059"></a>

## FNetworkPlatformFile::IterateDirectoryRecursively

Source/Runtime/NetworkFile/Public/NetworkPlatformFile.h, строка 150 · prototype

```
bool FNetworkPlatformFile::IterateDirectoryRecursively(const TCHAR * Directory,IPlatformFile::FDirectoryVisitor & Visitor)
```

[Разбор связанной реализации](symbols-1495.md#sym-1494989)

<a id="sym-1495060"></a>

## FNetworkPlatformFile::IterateDirectoryStat

Source/Runtime/NetworkFile/Public/NetworkPlatformFile.h, строка 152 · prototype

```
bool FNetworkPlatformFile::IterateDirectoryStat(const TCHAR * Directory,IPlatformFile::FDirectoryStatVisitor & Visitor)
```

[Разбор связанной реализации](symbols-1495.md#sym-1494990)

<a id="sym-1495061"></a>

## FNetworkPlatformFile::IterateDirectoryStatRecursively

Source/Runtime/NetworkFile/Public/NetworkPlatformFile.h, строка 153 · prototype

```
bool FNetworkPlatformFile::IterateDirectoryStatRecursively(const TCHAR * Directory,IPlatformFile::FDirectoryStatVisitor & Visitor)
```

[Разбор связанной реализации](symbols-1495.md#sym-1494991)

<a id="sym-1495062"></a>

## FNetworkPlatformFile::DeleteDirectoryRecursively

Source/Runtime/NetworkFile/Public/NetworkPlatformFile.h, строка 155 · prototype

```
bool FNetworkPlatformFile::DeleteDirectoryRecursively(const TCHAR * Directory)
```

[Разбор связанной реализации](symbols-1495.md#sym-1494992)

<a id="sym-1495063"></a>

## FNetworkPlatformFile::CopyFile

Source/Runtime/NetworkFile/Public/NetworkPlatformFile.h, строка 156 · prototype

```
bool FNetworkPlatformFile::CopyFile(const TCHAR * To,const TCHAR * From,EPlatformFileRead ReadFlags=EPlatformFileRead::None,EPlatformFileWrite WriteFlags=EPlatformFileWrite::None)
```

[Разбор связанной реализации](symbols-1495.md#sym-1494993)

<a id="sym-1495064"></a>

## FNetworkPlatformFile::ConvertToAbsolutePathForExternalAppForRead

Source/Runtime/NetworkFile/Public/NetworkPlatformFile.h, строка 158 · prototype

```
FString FNetworkPlatformFile::ConvertToAbsolutePathForExternalAppForRead(const TCHAR * Filename)
```

[Разбор связанной реализации](symbols-1495.md#sym-1494994)

<a id="sym-1495065"></a>

## FNetworkPlatformFile::ConvertToAbsolutePathForExternalAppForWrite

Source/Runtime/NetworkFile/Public/NetworkPlatformFile.h, строка 159 · prototype

```
FString FNetworkPlatformFile::ConvertToAbsolutePathForExternalAppForWrite(const TCHAR * Filename)
```

[Разбор связанной реализации](symbols-1495.md#sym-1494995)

<a id="sym-1495066"></a>

## FNetworkPlatformFile::SendMessageToServer

Source/Runtime/NetworkFile/Public/NetworkPlatformFile.h, строка 161 · prototype

```
bool FNetworkPlatformFile::SendMessageToServer(const TCHAR * Message,IPlatformFile::IFileServerMessageHandler * Handler)
```

[Разбор связанной реализации](symbols-1496.md#sym-1495004)

<a id="sym-1495067"></a>

## FNetworkPlatformFile::Tick

Source/Runtime/NetworkFile/Public/NetworkPlatformFile.h, строка 164 · prototype

```
void FNetworkPlatformFile::Tick()
```

[Разбор связанной реализации](symbols-1496.md#sym-1495023)

<a id="sym-1495068"></a>

## FNetworkPlatformFile::SendPayloadAndReceiveResponse

Source/Runtime/NetworkFile/Public/NetworkPlatformFile.h, строка 168 · prototype

```
bool FNetworkPlatformFile::SendPayloadAndReceiveResponse(TArray<uint8> & In,TArray<uint8> & Out)
```

[Разбор связанной реализации](symbols-1495.md#sym-1494972)

<a id="sym-1495069"></a>

## FNetworkPlatformFile::ReceiveResponse

Source/Runtime/NetworkFile/Public/NetworkPlatformFile.h, строка 169 · prototype

```
bool FNetworkPlatformFile::ReceiveResponse(TArray<uint8> & Out)
```

[Разбор связанной реализации](symbols-1495.md#sym-1494974)

<a id="sym-1495070"></a>

## FNetworkPlatformFile::SendReadMessage

Source/Runtime/NetworkFile/Public/NetworkPlatformFile.h, строка 171 · prototype

```
bool FNetworkPlatformFile::SendReadMessage(uint8 * Destination,int64 BytesToRead)
```

[Разбор связанной реализации](symbols-1496.md#sym-1495002)

<a id="sym-1495071"></a>

## FNetworkPlatformFile::SendWriteMessage

Source/Runtime/NetworkFile/Public/NetworkPlatformFile.h, строка 172 · prototype

```
bool FNetworkPlatformFile::SendWriteMessage(const uint8 * Source,int64 BytesToWrite)
```

[Разбор связанной реализации](symbols-1496.md#sym-1495003)

<a id="sym-1495072"></a>

## FNetworkPlatformFile::ConvertServerFilenameToClientFilename

Source/Runtime/NetworkFile/Public/NetworkPlatformFile.h, строка 174 · prototype

```
void FNetworkPlatformFile::ConvertServerFilenameToClientFilename(FString & FilenameToConvert,const FString & InServerEngineDir,const FString & InServerProjectDir,const FString & InServerEnginePlatformExtensionsDir,const FString & InServerProjectPlatformExtensionsDir)
```

[Разбор связанной реализации](symbols-1496.md#sym-1495022)

<a id="sym-1495073"></a>

## FNetworkPlatformFile::GetVersionInfo

Source/Runtime/NetworkFile/Public/NetworkPlatformFile.h, строка 177 · prototype

```
FString FNetworkPlatformFile::GetVersionInfo() const
```

[Разбор связанной реализации](symbols-1496.md#sym-1495001)

<a id="sym-1495074"></a>

## FNetworkPlatformFile::Exec_Runtime

Source/Runtime/NetworkFile/Public/NetworkPlatformFile.h, строка 183 · prototype

```
bool FNetworkPlatformFile::Exec_Runtime(class UWorld * InWorld,const TCHAR * Cmd,FOutputDevice & Ar)
```

[Разбор связанной реализации](symbols-1496.md#sym-1495024)

Комментарий исходника

```

FSelfRegisteringExec interface
```

<a id="sym-1495075"></a>

## FNetworkPlatformFile::PerformHeartbeat

Source/Runtime/NetworkFile/Public/NetworkPlatformFile.h, строка 190 · prototype

```
void FNetworkPlatformFile::PerformHeartbeat()
```

[Разбор связанной реализации](symbols-1496.md#sym-1495020)

Комментарий исходника

```
Send a heartbeat message to the file server. This will tell it we are alive, as well as
get back a list of files that have been updated on the server (so we can toss our copy)
```

<a id="sym-1495076"></a>

## FNetworkPlatformFile::GetFileInfo

Source/Runtime/NetworkFile/Public/NetworkPlatformFile.h, строка 192 · prototype

```
void FNetworkPlatformFile::GetFileInfo(const TCHAR * Filename,FFileInfo & Info)
```

[Разбор связанной реализации](symbols-1495.md#sym-1494997)

<a id="sym-1495077"></a>

## FNetworkPlatformFile::ConvertServerFilenameToClientFilename

Source/Runtime/NetworkFile/Public/NetworkPlatformFile.h, строка 200 · prototype

```
void FNetworkPlatformFile::ConvertServerFilenameToClientFilename(FString & FilenameToConvert)
```

[Разбор связанной реализации](symbols-1495.md#sym-1494998)

Комментарий исходника

```
Convert the given filename from the server to the client version of it
NOTE: Potentially modifies the input FString!!!!

@param	FilenameToConvert		Upon input, the server version of the filename. After the call, the client version
```

<a id="sym-1495078"></a>

## FNetworkPlatformFile::FillGetFileList

Source/Runtime/NetworkFile/Public/NetworkPlatformFile.h, строка 202 · prototype

```
void FNetworkPlatformFile::FillGetFileList(FNetworkFileArchive & Payload)
```

[Разбор связанной реализации](symbols-1495.md#sym-1494999)

<a id="sym-1495079"></a>

## FNetworkPlatformFile::ProcessServerInitialResponse

Source/Runtime/NetworkFile/Public/NetworkPlatformFile.h, строка 204 · prototype

```
void FNetworkPlatformFile::ProcessServerInitialResponse(FArrayReader & InResponse,FPackageFileVersion & OutServerPackageVersion,int32 & OutServerPackageLicenseeVersion)
```

[Разбор связанной реализации](symbols-1495.md#sym-1495000)

<a id="sym-1495080"></a>

## FNetworkPlatformFile::ProcessServerCachedFilesResponse

Source/Runtime/NetworkFile/Public/NetworkPlatformFile.h, строка 205 · prototype

```
void FNetworkPlatformFile::ProcessServerCachedFilesResponse(FArrayReader & InReponse,const FPackageFileVersion & ServerPackageVersion,const int32 ServerPackageLicenseeVersion)
```

[Разбор связанной реализации](symbols-1495.md#sym-1494976)

<a id="sym-1495081"></a>

## FNetworkPlatformFile::IsMediaExtension

Source/Runtime/NetworkFile/Public/NetworkPlatformFile.h, строка 216 · prototype

```
bool FNetworkPlatformFile::IsMediaExtension(const TCHAR * Ext)
```

[Разбор связанной реализации](symbols-1496.md#sym-1495015)

Комментарий исходника

```
Returns whether the passed in extension is a video
extension. Extensions with and without trailing dots are supported.

@param	Extension to test.
@return	True if Ext is a video extension.  e.g. .mp4
```

<a id="sym-1495082"></a>

## FNetworkPlatformFile::IsAdditionalCookedFileExtension

Source/Runtime/NetworkFile/Public/NetworkPlatformFile.h, строка 224 · prototype

```
bool FNetworkPlatformFile::IsAdditionalCookedFileExtension(const TCHAR * Ext)
```

[Разбор связанной реализации](symbols-1496.md#sym-1495016)

Комментарий исходника

```
Returns whether the passed in extension is a an additional (but non asset) cooked file.

@param	Extension to test.
@return	True if Ext is a additional cooked file.  e.g. .ubulk, .ufont
```

<a id="sym-1495083"></a>

## FNetworkPlatformFile::IsInLocalDirectory

Source/Runtime/NetworkFile/Public/NetworkPlatformFile.h, строка 229 · prototype

```
bool FNetworkPlatformFile::IsInLocalDirectory(const FString & Filename)
```

[Разбор связанной реализации](symbols-1496.md#sym-1495019)

Комментарий исходника

```
@return true if the path exists in a directory that should always use the local filesystem
```

<a id="sym-1495084"></a>

## FNetworkPlatformFile::EnsureFileIsLocal

Source/Runtime/NetworkFile/Public/NetworkPlatformFile.h, строка 234 · prototype

```
void FNetworkPlatformFile::EnsureFileIsLocal(const FString & Filename)
```

[Разбор связанной реализации](symbols-1496.md#sym-1495017)

Комментарий исходника

```
Given a filename, make sure the file exists on the local filesystem
```

<a id="sym-1495085"></a>

## FNetworkPlatformFile::OnCookOnTheFlyMessage

Source/Runtime/NetworkFile/Public/NetworkPlatformFile.h, строка 236 · prototype

```
void FNetworkPlatformFile::OnCookOnTheFlyMessage(const UE::Cook::FCookOnTheFlyMessage & Message)
```

[Разбор связанной реализации](symbols-1495.md#sym-1494973)

<a id="sym-1495086"></a>

## FNetworkPlatformFile::MakeStandardNetworkFilename

Source/Runtime/NetworkFile/Public/NetworkPlatformFile.h, строка 243 · prototype

```
void FNetworkPlatformFile::MakeStandardNetworkFilename(FString & Filename)
```

[Разбор связанной реализации](symbols-1496.md#sym-1495018)

Комментарий исходника

```
Does normal path standardization, and also any extra modifications to make string comparisons against
the internal directory list work properly.
```

<a id="sym-1495087"></a>

## FNetworkFileHandle::FNetworkFileHandle

Source/Runtime/NetworkFile/Public/NetworkPlatformFile.h, строка 321 · function

```
FNetworkFileHandle::FNetworkFileHandle(FNetworkPlatformFile & InNetwork,const TCHAR * InFilename,int64 InFilePos,int64 InFileSize,bool bWriting)
```

AST · строки 321–329

```
322 Инициализирует — : Network(InNetwork) , Filename(InFilename) , FilePos(InFilePos) , Size(InFileSize) , bWritable(bWriting) , bReadable(!bWriting)
328 Пустое тело функции.
```

<a id="sym-1495088"></a>

## FNetworkFileHandle::Tell

Source/Runtime/NetworkFile/Public/NetworkPlatformFile.h, строка 331 · function

```
int64 FNetworkFileHandle::Tell()
```

AST · строки 331–334

```
333 Возвращает FilePos
```

<a id="sym-1495089"></a>

## FNetworkFileHandle::Seek

Source/Runtime/NetworkFile/Public/NetworkPlatformFile.h, строка 335 · function

```
bool FNetworkFileHandle::Seek(int64 NewPosition)
```

AST · строки 335–343

```
337 Если (NewPosition >= 0 && NewPosition <= Size)
339   Записывает в FilePos значение NewPosition
340   Возвращает true
342 Возвращает false
```

<a id="sym-1495090"></a>

## FNetworkFileHandle::SeekFromEnd

Source/Runtime/NetworkFile/Public/NetworkPlatformFile.h, строка 344 · function

```
bool FNetworkFileHandle::SeekFromEnd(int64 NewPositionRelativeToEnd=0)
```

Возвращает результат Seek с аргументами Size + NewPositionRelativeToEnd. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 344–347

```
346 Возвращает Seek(Size + NewPositionRelativeToEnd)
```

<a id="sym-1495091"></a>

## FNetworkFileHandle::Read

Source/Runtime/NetworkFile/Public/NetworkPlatformFile.h, строка 348 · function

```
bool FNetworkFileHandle::Read(uint8 * Destination,int64 BytesToRead)
```

AST · строки 348–367

```
350 Объявляет — bool Result = false;
351 Если (bReadable && BytesToRead >= 0 && BytesToRead + FilePos <= Size)
353   Если (BytesToRead == 0)
355     Записывает в Result значение true
357   Иначе
359     Записывает в Result значение Network.SendReadMessage(Destination, BytesToRead)
360     Если (Result)
362       Обновляет FilePos операцией += с BytesToRead
366 Возвращает Result
```

<a id="sym-1495092"></a>

## FNetworkFileHandle::Write

Source/Runtime/NetworkFile/Public/NetworkPlatformFile.h, строка 368 · function

```
bool FNetworkFileHandle::Write(const uint8 * Source,int64 BytesToWrite)
```

AST · строки 368–388

```
370 Объявляет — bool Result = false;
371 Если (bWritable && BytesToWrite >= 0)
373   Если (BytesToWrite == 0)
375     Записывает в Result значение true
377   Иначе
379     Записывает в Result значение Network.SendWriteMessage(Source, BytesToWrite)
380     Если (Result)
382       Обновляет FilePos операцией += с BytesToWrite
383       Записывает в Size значение FMath::Max<int64>(FilePos, Size)
387 Возвращает Result
```

<a id="sym-1495093"></a>

## FNetworkFileHandle::Flush

Source/Runtime/NetworkFile/Public/NetworkPlatformFile.h, строка 389 · function

```
bool FNetworkFileHandle::Flush(const bool bFullFlush=false)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 389–392

```
391 Возвращает false
```

<a id="sym-1495094"></a>

## FNetworkFileHandle::Truncate

Source/Runtime/NetworkFile/Public/NetworkPlatformFile.h, строка 393 · function

```
bool FNetworkFileHandle::Truncate(int64 NewSize)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 393–396

```
395 Возвращает false
```

<a id="sym-1495095"></a>

## FCookOnTheFlyNetworkFileServerConnection::FCookOnTheFlyNetworkFileServerConnection

Source/Runtime/NetworkFileSystem/Private/NetworkFileServer.cpp, строка 19 · function

```
FCookOnTheFlyNetworkFileServerConnection::FCookOnTheFlyNetworkFileServerConnection(UE::Cook::ICookOnTheFlyClientConnection & InConnection,const FNetworkFileServerOptions & InFileServerOptions)
```

AST · строки 19–23

```
20 Инициализирует — : FNetworkFileServerClientConnection(InFileServerOptions) , Connection(InConnection)
22 Пустое тело функции.
```

<a id="sym-1495096"></a>

## FCookOnTheFlyNetworkFileServerConnection::ProcessRequest

Source/Runtime/NetworkFileSystem/Private/NetworkFileServer.cpp, строка 25 · function

```
bool FCookOnTheFlyNetworkFileServerConnection::ProcessRequest(const UE::Cook::FCookOnTheFlyRequest & Request)
```

AST · строки 25–33

```
27 Объявляет — using namespace UE::Cook;
28 Объявляет — using namespace UE::ZenCookOnTheFly::Messaging;
30 Записывает в RequestToRespondTo значение &Request
31 Объявляет — TUniquePtr<FArchive> RequestBody = Request.ReadBody();
32 Возвращает ProcessPayload(*RequestBody)
```

<a id="sym-1495097"></a>

## FCookOnTheFlyNetworkFileServerConnection::SendPayload

Source/Runtime/NetworkFileSystem/Private/NetworkFileServer.cpp, строка 35 · function

```
bool FCookOnTheFlyNetworkFileServerConnection::SendPayload(TArray<uint8> & Out)
```

AST · строки 35–55

```
37 Объявляет — using namespace UE::Cook;
38 Объявляет — using namespace UE::ZenCookOnTheFly::Messaging;
40 Если (RequestToRespondTo)
42   Объявляет — FCookOnTheFlyResponse Response(*RequestToRespondTo);
43   Записывает в RequestToRespondTo значение nullptr
44   Объявляет — TUniquePtr<FArchive> PayloadWriter = Response.WriteBody();
45   Вызывает PayloadWriter->Serialize(Out.GetData(), Out.Num())
46   Возвращает Connection.SendMessage(Response)
48 Иначе
50   Объявляет — FCookOnTheFlyMessage Message(ECookOnTheFlyMessage::NetworkPlatformFile);
51   Объявляет — TUniquePtr<FArchive> PayloadWriter = Message.WriteBody();
52   Вызывает PayloadWriter->Serialize(Out.GetData(), Out.Num())
53   Возвращает Connection.SendMessage(Message)
```

<a id="sym-1495098"></a>

## FNetworkFileServer::FNetworkFileServer

Source/Runtime/NetworkFileSystem/Private/NetworkFileServer.cpp, строка 65 · function

```
FNetworkFileServer::FNetworkFileServer(FNetworkFileServerOptions InFileServerOptions,TSharedRef<UE::Cook::ICookOnTheFlyNetworkServer> InCookOnTheFlyNetworkServer)
```

AST · строки 65–74

```
66 Инициализирует — : FileServerOptions(MoveTemp(InFileServerOptions)) , CookOnTheFlyServer(InCookOnTheFlyNetworkServer)
69 Объявляет — using namespace UE::Cook;
71 Вызывает CookOnTheFlyServer->OnClientConnected().AddRaw(this, &FNetworkFileServer::OnClientConnected)
72 Вызывает CookOnTheFlyServer->OnClientDisconnected().AddRaw(this, &FNetworkFileServer::OnClientDisconnected)
73 Вызывает CookOnTheFlyServer->OnRequest(ECookOnTheFlyMessage::NetworkPlatformFile).BindRaw(this, &FNetworkFileServer::HandleRequest)
```

<a id="sym-1495099"></a>

## FNetworkFileServer::~FNetworkFileServer

Source/Runtime/NetworkFileSystem/Private/NetworkFileServer.cpp, строка 76 · function

```
FNetworkFileServer::~FNetworkFileServer()
```

Передаёт управление Shutdown без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 76–79

```
78 Вызывает Shutdown()
```

<a id="sym-1495100"></a>

## FNetworkFileServer::OnClientConnected

Source/Runtime/NetworkFileSystem/Private/NetworkFileServer.cpp, строка 81 · function

```
void FNetworkFileServer::OnClientConnected(UE::Cook::ICookOnTheFlyClientConnection & Connection)
```

AST · строки 81–86

```
83 Объявляет — FCookOnTheFlyNetworkFileServerConnection* InternalConnection = new FCookOnTheFlyNetworkFileServerConnection(Connection, FileServerOptions);
84 Объявляет — FScopeLock _(&ConnectionsCritical);
85 Вызывает Connections.Add(&Connection, InternalConnection)
```

<a id="sym-1495101"></a>

## FNetworkFileServer::OnClientDisconnected

Source/Runtime/NetworkFileSystem/Private/NetworkFileServer.cpp, строка 88 · function

```
void FNetworkFileServer::OnClientDisconnected(UE::Cook::ICookOnTheFlyClientConnection & Connection)
```

AST · строки 88–97

```
90 Объявляет — FNetworkFileServerClientConnection* InternalConnection;
92 Объявляет — FScopeLock _(&ConnectionsCritical);
93 Записывает в InternalConnection значение Connections.FindRef(&Connection)
94 Вызывает Connections.Remove(&Connection)
96 Операция — delete InternalConnection
```

<a id="sym-1495102"></a>

## FNetworkFileServer::HandleRequest

Source/Runtime/NetworkFileSystem/Private/NetworkFileServer.cpp, строка 99 · function

```
bool FNetworkFileServer::HandleRequest(UE::Cook::ICookOnTheFlyClientConnection & Connection,const UE::Cook::FCookOnTheFlyRequest & Request)
```

AST · строки 99–111

```
101 Объявляет — FCookOnTheFlyNetworkFileServerConnection* InternalConnection;
103 Объявляет — FScopeLock _(&ConnectionsCritical);
104 Записывает в InternalConnection значение Connections.FindRef(&Connection)
106 Если (!InternalConnection)
108   Возвращает false
110 Возвращает InternalConnection->ProcessRequest(Request)
```

<a id="sym-1495103"></a>

## FNetworkFileServer::GetSupportedProtocol

Source/Runtime/NetworkFileSystem/Private/NetworkFileServer.cpp, строка 117 · function

```
FString FNetworkFileServer::GetSupportedProtocol() const
```

Возвращает результат CookOnTheFlyServer->GetSupportedProtocol без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 117–120

```
119 Возвращает CookOnTheFlyServer->GetSupportedProtocol()
```

<a id="sym-1495104"></a>

## FNetworkFileServer::GetAddressList

Source/Runtime/NetworkFileSystem/Private/NetworkFileServer.cpp, строка 123 · function

```
bool FNetworkFileServer::GetAddressList(TArray<TSharedPtr<FInternetAddr>> & OutAddresses) const
```

Возвращает результат CookOnTheFlyServer->GetAddressList с аргументами OutAddresses. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 123–126

```
125 Возвращает CookOnTheFlyServer->GetAddressList(OutAddresses)
```

<a id="sym-1495105"></a>

## FNetworkFileServer::IsItReadyToAcceptConnections

Source/Runtime/NetworkFileSystem/Private/NetworkFileServer.cpp, строка 129 · function

```
bool FNetworkFileServer::IsItReadyToAcceptConnections(void) const
```

Возвращает результат CookOnTheFlyServer->IsReadyToAcceptConnections без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 129–132

```
131 Возвращает CookOnTheFlyServer->IsReadyToAcceptConnections()
```

<a id="sym-1495106"></a>

## FNetworkFileServer::NumConnections

Source/Runtime/NetworkFileSystem/Private/NetworkFileServer.cpp, строка 134 · function

```
int32 FNetworkFileServer::NumConnections(void) const
```

Возвращает результат CookOnTheFlyServer->NumConnections без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 134–137

```
136 Возвращает CookOnTheFlyServer->NumConnections()
```

<a id="sym-1495107"></a>

## FNetworkFileServer::Shutdown

Source/Runtime/NetworkFileSystem/Private/NetworkFileServer.cpp, строка 139 · function

```
void FNetworkFileServer::Shutdown(void)
```

AST · строки 139–149

```
141 Если (!CookOnTheFlyServer)
143   Завершает вызов без значения
145 Вызывает CookOnTheFlyServer->OnClientConnected().RemoveAll(this)
146 Вызывает CookOnTheFlyServer->OnClientDisconnected().RemoveAll(this)
147 Вызывает CookOnTheFlyServer->OnRequest(UE::Cook::ECookOnTheFlyMessage::NetworkPlatformFile).Unbind()
148 Вызывает CookOnTheFlyServer.Reset()
```

<a id="sym-1495108"></a>

## FNetworkFileServer::FNetworkFileServer

Source/Runtime/NetworkFileSystem/Private/NetworkFileServer.h, строка 34 · prototype

```
FNetworkFileServer::FNetworkFileServer(FNetworkFileServerOptions InFileServerOptions,TSharedRef<UE::Cook::ICookOnTheFlyNetworkServer> InCookOnTheFlyNetworkServer)
```

[Разбор связанной реализации](symbols-1496.md#sym-1495098)

Комментарий исходника

```
Creates and initializes a new instance.

@param InFileServerOptions Network file server options
```

<a id="sym-1495109"></a>

## FNetworkFileServer::~FNetworkFileServer

Source/Runtime/NetworkFileSystem/Private/NetworkFileServer.h, строка 39 · prototype

```
FNetworkFileServer::~FNetworkFileServer()
```

[Разбор связанной реализации](symbols-1496.md#sym-1495099)

Комментарий исходника

```
Destructor.
```

<a id="sym-1495110"></a>

## FNetworkFileServer::IsItReadyToAcceptConnections

Source/Runtime/NetworkFileSystem/Private/NetworkFileServer.h, строка 43 · prototype

```
bool FNetworkFileServer::IsItReadyToAcceptConnections(void) const
```

[Разбор связанной реализации](symbols-1496.md#sym-1495105)

<a id="sym-1495111"></a>

## FNetworkFileServer::GetAddressList

Source/Runtime/NetworkFileSystem/Private/NetworkFileServer.h, строка 44 · prototype

```
bool FNetworkFileServer::GetAddressList(TArray<TSharedPtr<FInternetAddr>> & OutAddresses) const
```

[Разбор связанной реализации](symbols-1496.md#sym-1495104)

<a id="sym-1495112"></a>

## FNetworkFileServer::GetSupportedProtocol

Source/Runtime/NetworkFileSystem/Private/NetworkFileServer.h, строка 45 · prototype

```
FString FNetworkFileServer::GetSupportedProtocol() const
```

[Разбор связанной реализации](symbols-1496.md#sym-1495103)

<a id="sym-1495113"></a>

## FNetworkFileServer::NumConnections

Source/Runtime/NetworkFileSystem/Private/NetworkFileServer.h, строка 46 · prototype

```
int32 FNetworkFileServer::NumConnections() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1495114"></a>

## FNetworkFileServer::Shutdown

Source/Runtime/NetworkFileSystem/Private/NetworkFileServer.h, строка 47 · prototype

```
void FNetworkFileServer::Shutdown()
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 78](symbols-1496.md#sym-1495099)

<a id="sym-1495115"></a>

## FNetworkFileServer::OnClientConnected

Source/Runtime/NetworkFileSystem/Private/NetworkFileServer.h, строка 49 · prototype

```
void FNetworkFileServer::OnClientConnected(UE::Cook::ICookOnTheFlyClientConnection & Connection)
```

[Разбор связанной реализации](symbols-1496.md#sym-1495100)

<a id="sym-1495116"></a>

## FNetworkFileServer::OnClientDisconnected

Source/Runtime/NetworkFileSystem/Private/NetworkFileServer.h, строка 50 · prototype

```
void FNetworkFileServer::OnClientDisconnected(UE::Cook::ICookOnTheFlyClientConnection & Connection)
```

[Разбор связанной реализации](symbols-1496.md#sym-1495101)

<a id="sym-1495117"></a>

## FNetworkFileServer::HandleRequest

Source/Runtime/NetworkFileSystem/Private/NetworkFileServer.h, строка 51 · prototype

```
bool FNetworkFileServer::HandleRequest(UE::Cook::ICookOnTheFlyClientConnection & Connection,const UE::Cook::FCookOnTheFlyRequest & Request)
```

[Разбор связанной реализации](symbols-1496.md#sym-1495102)

<a id="sym-1495118"></a>

## GetSandboxRootDirectories

Source/Runtime/NetworkFileSystem/Private/NetworkFileServerConnection.cpp, строка 25 · function

```
void GetSandboxRootDirectories(FSandboxPlatformFile * Sandbox,FString & SandboxEngine,FString & SandboxProject,FString & SandboxEnginePlatformExtensions,FString & SandboxProjectPlatformExtensions,const FString & LocalEngineDir,const FString & LocalProjectDir,const FString & LocalEnginePlatformExtensionsDir,const FString & LocalProjectPlatformExtensionsDir)
```

AST · строки 25–38

```
27 Записывает в SandboxEngine значение Sandbox->ConvertToSandboxPath(*LocalEngineDir)
28 Если (SandboxEngine.EndsWith(TEXT("/"), ESearchCase::CaseSensitive) == false)
30   Обновляет SandboxEngine операцией += с TEXT("/")
35 Записывает в SandboxProject значение Sandbox->ConvertToSandboxPath(*(LocalProjectDir + TEXT("a.txt"))).Replace(TEXT("a.txt"), TEXT(""))
36 Записывает в SandboxEnginePlatformExtensions значение Sandbox->ConvertToSandboxPath(*(LocalEnginePlatformExtensionsDir + TEXT("a.txt"))).Replace(TEXT("a.txt"), TEXT(""))
37 Записывает в SandboxProjectPlatformExtensions значение Sandbox->ConvertToSandboxPath(*(LocalProjectPlatformExtensionsDir + TEXT("a.txt"))).Replace(TEXT("a.txt"), TEXT(""))
```

<a id="sym-1495119"></a>

## MakeAbsoluteNormalizedDir

Source/Runtime/NetworkFileSystem/Private/NetworkFileServerConnection.cpp, строка 40 · function

```
FString MakeAbsoluteNormalizedDir(const FString & InPath)
```

AST · строки 40–48

```
42 Объявляет — FString Out = FPaths::ConvertRelativePathToFull(InPath);
43 Если (Out.EndsWith(TEXT("/")))
45   Вызывает Out.RemoveAt(Out.Len() - 1, EAllowShrinking::No)
47 Возвращает Out
```

<a id="sym-1495120"></a>

## FSandboxOnlyScope::FSandboxOnlyScope

Source/Runtime/NetworkFileSystem/Private/NetworkFileServerConnection.cpp, строка 52 · function

```
FSandboxOnlyScope::FSandboxOnlyScope(FSandboxPlatformFile & InSandbox,bool bInSandboxOnly)
```

AST · строки 52–56

```
53 Инициализирует — : Sandbox(InSandbox)
55 Вызывает Sandbox.SetSandboxOnly(bInSandboxOnly)
```

<a id="sym-1495121"></a>

## FSandboxOnlyScope::~FSandboxOnlyScope

Source/Runtime/NetworkFileSystem/Private/NetworkFileServerConnection.cpp, строка 58 · function

```
FSandboxOnlyScope::~FSandboxOnlyScope()
```

Передаёт управление Sandbox.SetSandboxOnly с аргументами false. Сам вызов записан как отдельная инструкция.

AST · строки 58–61

```
60 Вызывает Sandbox.SetSandboxOnly(false)
```

<a id="sym-1495122"></a>

## UnsafeEnginePlatformExtensionDir

Source/Runtime/NetworkFileSystem/Private/NetworkFileServerConnection.cpp, строка 68 · function

```
FString UnsafeEnginePlatformExtensionDir()
```

AST · строки 68–71

```
70 Возвращает FPaths::EnginePlatformExtensionDir(TEXT("")).TrimChar('/')
```

<a id="sym-1495123"></a>

## UnsafeProjectPlatformExtensionDir

Source/Runtime/NetworkFileSystem/Private/NetworkFileServerConnection.cpp, строка 73 · function

```
FString UnsafeProjectPlatformExtensionDir()
```

AST · строки 73–76

```
75 Возвращает FPaths::ProjectPlatformExtensionDir(TEXT("")).TrimChar('/')
```

<a id="sym-1495124"></a>

## FNetworkFileServerClientConnection::FNetworkFileServerClientConnection

Source/Runtime/NetworkFileSystem/Private/NetworkFileServerConnection.cpp, строка 81 · function

```
FNetworkFileServerClientConnection::FNetworkFileServerClientConnection(const FNetworkFileServerOptions & Options)
```

AST · строки 81–119

```
82 Инициализирует — : LastHandleId(0) , Sandbox(NULL) , NetworkFileDelegates(&Options.Delegates) , ActiveTargetPlatforms(Options.TargetPlatforms) , bRestrictPackageAssetsToSandbox(Options.bRestrictPackageAssetsToSandbox)
89 Записывает в FileRequestDelegateTime значение 0.0
90 Записывает в PackageFileTime значение 0.0
91 Записывает в UnsolicitedFilesTime значение 0.0
93 Записывает в FileRequestCount значение 0
94 Записывает в UnsolicitedFilesCount значение 0
95 Записывает в PackageRequestsSucceeded значение 0
96 Записывает в PackageRequestsFailed значение 0
97 Записывает в FileBytesSent значение 0
99 Если ( NetworkFileDelegates && NetworkFileDelegates->OnFileModifiedCallback )
101   Вызывает NetworkFileDelegates->OnFileModifiedCallback->AddRaw(this, &FNetworkFileServerClientConnection::FileModifiedCallback)
104 Записывает в LocalEngineDir значение FPaths::EngineDir()
105 Записывает в LocalProjectDir значение FPaths::ProjectDir()
106 Записывает в LocalEnginePlatformExtensionsDir значение UnsafeEnginePlatformExtensionDir()
107 Записывает в LocalProjectPlatformExtensionsDir значение UnsafeProjectPlatformExtensionDir()
109 Если (FPaths::IsProjectFilePathSet())
111   Записывает в LocalProjectDir значение FPaths::GetPath(FPaths::GetProjectFilePath()) + TEXT("/")
112   Вызывает FPaths::MakeStandardFilename(LocalProjectDir)
115 Записывает в LocalEngineDirAbs значение MakeAbsoluteNormalizedDir(LocalEngineDir)
116 Записывает в LocalProjectDirAbs значение MakeAbsoluteNormalizedDir(LocalProjectDir)
117 Записывает в LocalEnginePlatformExtensionsDirAbs значение MakeAbsoluteNormalizedDir(LocalEnginePlatformExtensionsDir)
118 Записывает в LocalProjectPlatformExtensionsDirAbs значение MakeAbsoluteNormalizedDir(LocalEnginePlatformExtensionsDir)
```

<a id="sym-1495125"></a>

## FNetworkFileServerClientConnection::~FNetworkFileServerClientConnection

Source/Runtime/NetworkFileSystem/Private/NetworkFileServerConnection.cpp, строка 122 · function

```
FNetworkFileServerClientConnection::~FNetworkFileServerClientConnection()
```

AST · строки 122–134

```
124 Если (NetworkFileDelegates && NetworkFileDelegates->OnFileModifiedCallback)
126   Вызывает NetworkFileDelegates->OnFileModifiedCallback->RemoveAll(this)
130 Цикл — for (TMap<uint64, IFileHandle*>::TIterator It(OpenFiles); It; ++It)
132   Операция — delete It.Value()
```

<a id="sym-1495126"></a>

## TrySubstituteDirectory

Source/Runtime/NetworkFileSystem/Private/NetworkFileServerConnection.cpp, строка 136 · function

```
bool TrySubstituteDirectory(FString & FilenameToConvert,const FString & Directory,const FString & DirectoryToReplace)
```

AST · строки 136–155

```
138 Объявляет — FString NormalizedFilenameToConvert = FilenameToConvert;
139 Вызывает FPaths::NormalizeFilename(NormalizedFilenameToConvert)
140 Объявляет — FString NormalizedDirectoryToReplace = DirectoryToReplace;
141 Вызывает FPaths::NormalizeDirectoryName(NormalizedDirectoryToReplace)
142 Если (NormalizedFilenameToConvert.StartsWith(NormalizedDirectoryToReplace) && (NormalizedFilenameToConvert.Len() == NormalizedDirectoryToReplace.Len() || NormalizedFilenameToConvert[NormalizedDirectoryToReplace.Len()] == '/'))
144   Если (NormalizedFilenameToConvert.Len() > NormalizedDirectoryToReplace.Len())
146     Записывает в FilenameToConvert значение Directory / NormalizedFilenameToConvert.RightChop(NormalizedDirectoryToReplace.Len() + 1)
148   Иначе
150     Записывает в FilenameToConvert значение Directory
152   Возвращает true
154 Возвращает false
```

<a id="sym-1495127"></a>

## FNetworkFileServerClientConnection::ConvertClientFilenameToServerFilename

Source/Runtime/NetworkFileSystem/Private/NetworkFileServerConnection.cpp, строка 159 · function

```
void FNetworkFileServerClientConnection::ConvertClientFilenameToServerFilename(FString & FilenameToConvert)
```

AST · строки 159–180

```
161 Если (TrySubstituteDirectory(FilenameToConvert, FPaths::EngineDir(), ConnectedEngineDir))
163   Завершает вызов без значения
165 Если (TrySubstituteDirectory(FilenameToConvert, FPaths::IsProjectFilePathSet() ? LocalProjectDir : (IS_PROGRAM ? ConnectedProjectDir : FPaths::ProjectDir()), ConnectedProjectDir))
170   Завершает вызов без значения
172 Если (TrySubstituteDirectory(FilenameToConvert, UnsafeEnginePlatformExtensionDir(), ConnectedEnginePlatformExtensionsDir))
174   Завершает вызов без значения
176 Если (TrySubstituteDirectory(FilenameToConvert, UnsafeProjectPlatformExtensionDir(), ConnectedProjectPlatformExtensionsDir))
178   Завершает вызов без значения
```

<a id="sym-1495128"></a>

## FNetworkFileServerClientConnection::ConvertLocalFilenameToServerFilename

Source/Runtime/NetworkFileSystem/Private/NetworkFileServerConnection.cpp, строка 182 · function

```
void FNetworkFileServerClientConnection::ConvertLocalFilenameToServerFilename(FString & FilenameToConvert)
```

AST · строки 182–205

```
184 Объявляет — FString FilenameToConvertAbs = FPaths::ConvertRelativePathToFull(FilenameToConvert);
185 Если (TrySubstituteDirectory(FilenameToConvertAbs, LocalEngineDir, LocalEngineDirAbs))
187   Записывает в FilenameToConvert значение FilenameToConvertAbs
188   Завершает вызов без значения
190 Если (TrySubstituteDirectory(FilenameToConvertAbs, LocalProjectDir, LocalProjectDirAbs))
192   Записывает в FilenameToConvert значение FilenameToConvertAbs
193   Завершает вызов без значения
195 Если (TrySubstituteDirectory(FilenameToConvertAbs, LocalEnginePlatformExtensionsDir, LocalEnginePlatformExtensionsDirAbs))
197   Записывает в FilenameToConvert значение FilenameToConvertAbs
198   Завершает вызов без значения
200 Если (TrySubstituteDirectory(FilenameToConvertAbs, LocalProjectPlatformExtensionsDir, LocalProjectPlatformExtensionsDirAbs))
202   Записывает в FilenameToConvert значение FilenameToConvertAbs
203   Завершает вызов без значения
```

<a id="sym-1495129"></a>

## FNetworkFileServerClientConnection::FixupSandboxPathsForClient

Source/Runtime/NetworkFileSystem/Private/NetworkFileServerConnection.cpp, строка 214 · function

```
TMap<FString,FDateTime> FNetworkFileServerClientConnection::FixupSandboxPathsForClient(const TMap<FString,FDateTime> & SandboxPaths)
```

AST · строки 214–225

```
216 Объявляет — TMap<FString,FDateTime> FixedFiletimes;
220 Цикл — for (TMap<FString, FDateTime>::TConstIterator It(SandboxPaths); It; ++It)
222   Вызывает FixedFiletimes.Add(FixupSandboxPathForClient(It.Key()), It.Value())
224 Возвращает FixedFiletimes
```

<a id="sym-1495130"></a>

## FNetworkFileServerClientConnection::FixupSandboxPathForClient

Source/Runtime/NetworkFileSystem/Private/NetworkFileServerConnection.cpp, строка 233 · function

```
FString FNetworkFileServerClientConnection::FixupSandboxPathForClient(const FString & Filename)
```

AST · строки 233–246

```
235 Объявляет — FString Fixed = Sandbox->ConvertToSandboxPath(*Filename);
236 Записывает в Fixed значение Fixed.Replace(*SandboxEngine, *LocalEngineDir)
237 Записывает в Fixed значение Fixed.Replace(*SandboxProject, *LocalProjectDir)
238 Записывает в Fixed значение Fixed.Replace(*SandboxEnginePlatformExtensions, *LocalEnginePlatformExtensionsDir)
239 Записывает в Fixed значение Fixed.Replace(*SandboxProjectPlatformExtensions, *LocalProjectPlatformExtensionsDir)
241 Если (bSendLowerCase)
243   Записывает в Fixed значение Fixed.ToLower()
245 Возвращает Fixed
```

<a id="sym-1495131"></a>

## ConvertServerFilenameToClientFilename

Source/Runtime/NetworkFileSystem/Private/NetworkFileServerConnection.cpp, строка 248 · function

```
void ConvertServerFilenameToClientFilename(FString & FilenameToConvert,const FString & ConnectedEngineDir,const FString & ConnectedProjectDir)
```

AST с фрагментами · строки 248–270

```
251 Если (FilenameToConvert.StartsWith(FPaths::EngineDir()))
253   Записывает в FilenameToConvert значение FilenameToConvert.Replace(*(FPaths::EngineDir()), *ConnectedEngineDir)
255 Иначе
255   Если (FPaths::IsProjectFilePathSet())
257     Если (FilenameToConvert.StartsWith(FPaths::GetPath(FPaths::GetProjectFilePath())))
259       Записывает в FilenameToConvert значение FilenameToConvert.Replace(*(FPaths::GetPath(FPaths::GetProjectFilePath()) + TEXT("/")), *ConnectedProjectDir)
262 Ветка препроцессора — #if !IS_PROGRAM
263   Объявляет — else if (FilenameToConvert.StartsWith(FPaths::ProjectDir()))
267   Записывает в FilenameToConvert значение FilenameToConvert.Replace(*(FPaths::ProjectDir()), *ConnectedProjectDir)
```

<a id="sym-1495132"></a>

## FNetworkFileServerClientConnection::ProcessPayload

Source/Runtime/NetworkFileSystem/Private/NetworkFileServerConnection.cpp, строка 274 · function

```
bool FNetworkFileServerClientConnection::ProcessPayload(FArchive & Ar)
```

AST с фрагментами · строки 274–453

```
276 Объявляет — FBufferArchive Out;
277 Объявляет — bool Result = true;
280 Объявляет — uint32 Cmd;
281 Операция — Ar << Cmd
283 Вызывает UE_LOGF(LogFileServer, Verbose, "Processing payload with Cmd %d", Cmd)
286 Объявляет — NFS_Messages::Type Msg = NFS_Messages::Type(Cmd);
289 Вызывает checkf(Msg == NFS_Messages::GetFileList || Msg == NFS_Messages::Heartbeat || Sandbox != NULL, TEXT("The first client message MUST be GetFileList, not %d"), (int32)Msg)
292 Объявляет — bool bSendUnsolicitedFiles = false;
295 Объявляет — FScopeLock SocketLock(&SocketCriticalSection);
297 Выбор ветви — switch (Msg)
299   Ветка NFS_Messages::OpenRead
300     Вызывает ProcessOpenFile(Ar, Out, false)
301     Выходит из ближайшего цикла или switch — break;
303   Ветка NFS_Messages::OpenWrite
304     Вызывает ProcessOpenFile(Ar, Out, true)
305     Выходит из ближайшего цикла или switch — break;
307   Ветка NFS_Messages::Read
308     Вызывает ProcessReadFile(Ar, Out)
309     Выходит из ближайшего цикла или switch — break;
311   Ветка NFS_Messages::Write
312     Вызывает ProcessWriteFile(Ar, Out)
313     Выходит из ближайшего цикла или switch — break;
315   Ветка NFS_Messages::Seek
316     Вызывает ProcessSeekFile(Ar, Out)
317     Выходит из ближайшего цикла или switch — break;
319   Ветка NFS_Messages::Close
320     Вызывает ProcessCloseFile(Ar, Out)
321     Выходит из ближайшего цикла или switch — break;
323   Ветка NFS_Messages::MoveFile
324     Вызывает ProcessMoveFile(Ar, Out)
325     Выходит из ближайшего цикла или switch — break;
327   Ветка NFS_Messages::DeleteFile
328     Вызывает ProcessDeleteFile(Ar, Out)
329     Выходит из ближайшего цикла или switch — break;
331   Ветка NFS_Messages::GetFileInfo
332     Вызывает ProcessGetFileInfo(Ar, Out)
333     Выходит из ближайшего цикла или switch — break;
335   Ветка NFS_Messages::CopyFile
336     Вызывает ProcessCopyFile(Ar, Out)
337     Выходит из ближайшего цикла или switch — break;
339   Ветка NFS_Messages::SetTimeStamp
340     Вызывает ProcessSetTimeStamp(Ar, Out)
341     Выходит из ближайшего цикла или switch — break;
343   Ветка NFS_Messages::SetReadOnly
344     Вызывает ProcessSetReadOnly(Ar, Out)
345     Выходит из ближайшего цикла или switch — break;
347   Ветка NFS_Messages::CreateDirectory
348     Вызывает ProcessCreateDirectory(Ar, Out)
349     Выходит из ближайшего цикла или switch — break;
351   Ветка NFS_Messages::DeleteDirectory
352     Вызывает ProcessDeleteDirectory(Ar, Out)
353     Выходит из ближайшего цикла или switch — break;
355   Ветка NFS_Messages::DeleteDirectoryRecursively
356     Вызывает ProcessDeleteDirectoryRecursively(Ar, Out)
357     Выходит из ближайшего цикла или switch — break;
359   Ветка NFS_Messages::ToAbsolutePathForRead
360     Вызывает ProcessToAbsolutePathForRead(Ar, Out)
361     Выходит из ближайшего цикла или switch — break;
363   Ветка NFS_Messages::ToAbsolutePathForWrite
364     Вызывает ProcessToAbsolutePathForWrite(Ar, Out)
365     Выходит из ближайшего цикла или switch — break;
367   Ветка NFS_Messages::ReportLocalFiles
368     Вызывает ProcessReportLocalFiles(Ar, Out)
369     Выходит из ближайшего цикла или switch — break;
371   Ветка NFS_Messages::GetFileList
372     Записывает в Result значение ProcessGetFileList(Ar, Out)
373     Выходит из ближайшего цикла или switch — break;
375   Ветка NFS_Messages::Heartbeat
376     Вызывает ProcessHeartbeat(Ar, Out)
377     Выходит из ближайшего цикла или switch — break;
379   Ветка NFS_Messages::SyncFile
380     Вызывает ProcessSyncFile(Ar, Out)
381     Записывает в bSendUnsolicitedFiles значение true
382     Выходит из ближайшего цикла или switch — break;
384   Ветка default
386     Вызывает UE_LOGF(LogFileServer, Error, "Bad incomming message tag (%d).", (int32)Msg)
392 Если (Out.Num() && Result )
394   Объявляет — int32 NumUnsolictedFiles = 0;
397   Если (bSendUnsolicitedFiles)
399     Объявляет — int64 MaxMemoryAllowed = 50 * 1024 * 1024;
400     Перебор — for (const auto& Filename : UnsolictedFiles)
403       Объявляет — FDateTime ServerTimeStamp = Sandbox->GetTimeStamp(*Filename);
405       Объявляет — TArray<uint8> Contents;
407       Объявляет — int64 FileSize = Sandbox->FileSize(*Filename);
409       Если (MaxMemoryAllowed > FileSize)
411         Обновляет MaxMemoryAllowed операцией -= с FileSize
412         Операция — ++NumUnsolictedFiles
415     Операция — Out << NumUnsolictedFiles
418   Вызывает UE_LOGF(LogFileServer, Verbose, "Returning payload with %d bytes", Out.Num())
421   Обновляет Result операцией &= с SendPayload( Out )
423   Объявляет — TArray<FString> UnprocessedUnsolictedFiles;
424   Вызывает UnprocessedUnsolictedFiles.Empty(NumUnsolictedFiles)
426   Если (bSendUnsolicitedFiles && Result )
428     Объявляет — double StartTime;
429     Записывает в StartTime значение FPlatformTime::Seconds()
430     Цикл — for (int32 Index = 0; Index < NumUnsolictedFiles; Index++)
432       Объявляет — FBufferArchive OutUnsolicitedFile;
433       Вызывает ConvertLocalFilenameToServerFilename(UnsolictedFiles[Index])
434       Объявляет — FString TargetFilename = UnsolictedFiles[Index];
435       Вызывает ConvertServerFilenameToClientFilename(TargetFilename, ConnectedEngineDir, ConnectedProjectDir)
436       Вызывает PackageFile(UnsolictedFiles[Index], TargetFilename, OutUnsolicitedFile)
438       Вызывает UE_LOGF(LogFileServer, Display, "Returning unsolicited file %ls with %d bytes", *UnsolictedFiles[Index], OutUnsolicitedFile.Num())
440       Обновляет Result операцией &= с SendPayload(OutUnsolicitedFile)
441       Операция — ++UnsolicitedFilesCount
443     Вызывает UnsolictedFiles.RemoveAt(0, NumUnsolictedFiles)
446     Обновляет UnsolicitedFilesTime операцией += с 1000.0f * float(FPlatformTime::Seconds() - StartTime)
450 Вызывает UE_LOG(LogFileServer, Verbose, TEXT("Done Processing payload with Cmd %d Total Size sending %" INT64_FMT " "), Cmd,Out.TotalSize())
452 Возвращает Result
```

<a id="sym-1495133"></a>

## FNetworkFileServerClientConnection::ProcessOpenFile

Source/Runtime/NetworkFileSystem/Private/NetworkFileServerConnection.cpp, строка 456 · function

```
void FNetworkFileServerClientConnection::ProcessOpenFile(FArchive & In,FArchive & Out,bool bIsWriting)
```

AST · строки 456–509

```
459 Объявляет — FString Filename;
460 Операция — In << Filename
462 Объявляет — bool bAppend = false;
463 Объявляет — bool bAllowRead = false;
465 Если (bIsWriting)
467   Операция — In << bAppend
468   Операция — In << bAllowRead
475 Вызывает ConvertClientFilenameToServerFilename(Filename)
477 Если (bIsWriting)
480   Вызывает Sandbox->CreateDirectoryTree(*(FPaths::GetPath(Filename)))
483 Объявляет — TArray<FString> NewUnsolictedFiles;
484 Вызывает NetworkFileDelegates->FileRequestDelegate.ExecuteIfBound(Filename, ConnectedPlatformName, NewUnsolictedFiles)
487 Объявляет — const bool bSandboxOnly = bRestrictPackageAssetsToSandbox && !bIsWriting && FPackageName::IsPackageExtension(*FPaths::GetExtension(Filename, true));
488 Объявляет — FSandboxOnlyScope _(*Sandbox, bSandboxOnly);
490 Объявляет — FDateTime ServerTimeStamp = Sandbox->GetTimeStamp(*Filename);
491 Объявляет — int64 ServerFileSize = 0;
492 Объявляет — IFileHandle* File = bIsWriting ? Sandbox->OpenWrite(*Filename, bAppend, bAllowRead) : Sandbox->OpenRead(*Filename);
493 Если (!File)
495   Вызывает UE_LOGF(LogFileServer, Display, "Open request for %ls failed for file %ls.", bIsWriting ? TEXT("Writing") : TEXT("Reading"), *Filename)
496   Записывает в ServerTimeStamp значение FDateTime::MinValue()
498 Иначе
500   Записывает в ServerFileSize значение File->Size()
503 Объявляет — uint64 HandleId = ++LastHandleId;
504 Вызывает OpenFiles.Add( HandleId, File )
506 Операция — Out << HandleId
507 Операция — Out << ServerTimeStamp
508 Операция — Out << ServerFileSize
```

<a id="sym-1495134"></a>

## FNetworkFileServerClientConnection::ProcessReadFile

Source/Runtime/NetworkFileSystem/Private/NetworkFileServerConnection.cpp, строка 512 · function

```
void FNetworkFileServerClientConnection::ProcessReadFile(FArchive & In,FArchive & Out)
```

AST · строки 512–558

```
515 Объявляет — uint64 HandleId = 0;
516 Операция — In << HandleId
518 Объявляет — int64 BytesToRead = 0;
519 Операция — In << BytesToRead
521 Объявляет — IFileHandle* File = FindOpenFile(HandleId);
523 Если (File)
525   Объявляет — constexpr int64 BufferSize = 4 << 20;
526   Объявляет — uint8* Buffer = (uint8*)FMemory::Malloc(BufferSize);
527   Объявляет — bool bIsFirstRead = true;
528   Цикл с условием — while (BytesToRead > 0)
530     Объявляет — int64 CappedBytesToRead = FMath::Min(BufferSize, BytesToRead);
531     Если (!File->Read(Buffer, CappedBytesToRead))
533       Если (bIsFirstRead)
535         Объявляет — int64 BytesRead = 0;
536         Операция — Out << BytesRead
537         Выходит из ближайшего цикла или switch — break;
540       Вызывает FMemory::Memset(Buffer, 0, CappedBytesToRead)
542     Иначе
542       Если (bIsFirstRead)
544         Операция — Out << BytesToRead
546     Вызывает Out.Serialize(Buffer, CappedBytesToRead)
547     Обновляет BytesToRead операцией -= с CappedBytesToRead
548     Записывает в bIsFirstRead значение false
551   Вызывает FMemory::Free(Buffer)
553 Иначе
555   Объявляет — int64 BytesRead = 0;
556   Операция — Out << BytesRead
```

<a id="sym-1495135"></a>

## FNetworkFileServerClientConnection::ProcessWriteFile

Source/Runtime/NetworkFileSystem/Private/NetworkFileServerConnection.cpp, строка 561 · function

```
void FNetworkFileServerClientConnection::ProcessWriteFile(FArchive & In,FArchive & Out)
```

AST · строки 561–592

```
564 Объявляет — uint64 HandleId = 0;
565 Операция — In << HandleId
567 Объявляет — int64 BytesWritten = 0;
568 Объявляет — IFileHandle* File = FindOpenFile(HandleId);
570 Если (File)
572   Объявляет — int64 BytesToWrite = 0;
573   Операция — In << BytesToWrite
575   Объявляет — constexpr int64 BufferSize = 4 << 20;
576   Объявляет — uint8* Buffer = (uint8*)FMemory::Malloc(BufferSize);
577   Цикл с условием — while (BytesToWrite > 0)
579     Объявляет — int64 CappedBytesToWrite = FMath::Min(BufferSize, BytesToWrite);
580     Вызывает In.Serialize(Buffer, CappedBytesToWrite)
581     Если (!File->Write(Buffer, CappedBytesToWrite))
583       Выходит из ближайшего цикла или switch — break;
585     Обновляет BytesWritten операцией += с CappedBytesToWrite
586     Обновляет BytesToWrite операцией -= с CappedBytesToWrite
588   Вызывает FMemory::Free(Buffer)
591 Операция — Out << BytesWritten
```

<a id="sym-1495136"></a>

## FNetworkFileServerClientConnection::ProcessSeekFile

Source/Runtime/NetworkFileSystem/Private/NetworkFileServerConnection.cpp, строка 595 · function

```
void FNetworkFileServerClientConnection::ProcessSeekFile(FArchive & In,FArchive & Out)
```

AST · строки 595–613

```
598 Объявляет — uint64 HandleId = 0;
599 Операция — In << HandleId
601 Объявляет — int64 NewPosition;
602 Операция — In << NewPosition
604 Объявляет — int64 SetPosition = -1;
605 Объявляет — IFileHandle* File = FindOpenFile(HandleId);
607 Если (File && File->Seek(NewPosition))
609   Записывает в SetPosition значение File->Tell()
612 Операция — Out << SetPosition
```

<a id="sym-1495137"></a>

## FNetworkFileServerClientConnection::ProcessCloseFile

Source/Runtime/NetworkFileSystem/Private/NetworkFileServerConnection.cpp, строка 616 · function

```
void FNetworkFileServerClientConnection::ProcessCloseFile(FArchive & In,FArchive & Out)
```

AST · строки 616–634

```
619 Объявляет — uint64 HandleId = 0;
620 Операция — In << HandleId
622 Объявляет — uint32 Closed = 0;
623 Объявляет — IFileHandle* File = FindOpenFile(HandleId);
625 Если (File)
627   Записывает в Closed значение 1
628   Вызывает OpenFiles.Remove(HandleId)
630   Операция — delete File
633 Операция — Out << Closed
```

<a id="sym-1495138"></a>

## FNetworkFileServerClientConnection::ProcessGetFileInfo

Source/Runtime/NetworkFileSystem/Private/NetworkFileServerConnection.cpp, строка 637 · function

```
void FNetworkFileServerClientConnection::ProcessGetFileInfo(FArchive & In,FArchive & Out)
```

AST · строки 637–667

```
640 Объявляет — FString Filename;
641 Операция — In << Filename
643 Вызывает ConvertClientFilenameToServerFilename(Filename)
645 Объявляет — FFileInfo Info;
646 Записывает в Info.FileExists значение Sandbox->FileExists(*Filename)
650 Если (Info.FileExists)
652   Объявляет — TArray<FString> NewUnsolictedFiles;
653   Вызывает NetworkFileDelegates->FileRequestDelegate.ExecuteIfBound(Filename, ConnectedPlatformName, NewUnsolictedFiles)
657 Записывает в Info.ReadOnly значение Sandbox->IsReadOnly(*Filename)
658 Записывает в Info.Size значение Sandbox->FileSize(*Filename)
659 Записывает в Info.TimeStamp значение Sandbox->GetTimeStamp(*Filename)
660 Записывает в Info.AccessTimeStamp значение Sandbox->GetAccessTimeStamp(*Filename)
662 Операция — Out << Info.FileExists
663 Операция — Out << Info.ReadOnly
664 Операция — Out << Info.Size
665 Операция — Out << Info.TimeStamp
666 Операция — Out << Info.AccessTimeStamp
```

<a id="sym-1495139"></a>

## FNetworkFileServerClientConnection::ProcessMoveFile

Source/Runtime/NetworkFileSystem/Private/NetworkFileServerConnection.cpp, строка 670 · function

```
void FNetworkFileServerClientConnection::ProcessMoveFile(FArchive & In,FArchive & Out)
```

AST · строки 670–682

```
672 Объявляет — FString From;
673 Операция — In << From
674 Объявляет — FString To;
675 Операция — In << To
677 Вызывает ConvertClientFilenameToServerFilename(From)
678 Вызывает ConvertClientFilenameToServerFilename(To)
680 Объявляет — uint32 Success = Sandbox->MoveFile(*To, *From);
681 Операция — Out << Success
```

<a id="sym-1495140"></a>

## FNetworkFileServerClientConnection::ProcessDeleteFile

Source/Runtime/NetworkFileSystem/Private/NetworkFileServerConnection.cpp, строка 685 · function

```
void FNetworkFileServerClientConnection::ProcessDeleteFile(FArchive & In,FArchive & Out)
```

AST · строки 685–694

```
687 Объявляет — FString Filename;
688 Операция — In << Filename
690 Вызывает ConvertClientFilenameToServerFilename(Filename)
692 Объявляет — uint32 Success = Sandbox->DeleteFile(*Filename);
693 Операция — Out << Success
```

<a id="sym-1495141"></a>

## FNetworkFileServerClientConnection::ProcessReportLocalFiles

Source/Runtime/NetworkFileSystem/Private/NetworkFileServerConnection.cpp, строка 697 · function

```
void FNetworkFileServerClientConnection::ProcessReportLocalFiles(FArchive & In,FArchive & Out)
```

AST · строки 697–721

```
700 Объявляет — TMap<FString, FDateTime> ClientFileTimes;
701 Операция — In << ClientFileTimes
704 Объявляет — TArray<FString> OutOfDateFiles;
706 Цикл — for (TMap<FString, FDateTime>::TIterator It(ClientFileTimes); It; ++It)
708   Объявляет — FString ClientFile = It.Key();
709   Вызывает ConvertClientFilenameToServerFilename(ClientFile)
711   Объявляет — FDateTime Timestamp = Sandbox->GetTimeStamp(*ClientFile);
714   Если (Timestamp > It.Value())
716     Вызывает OutOfDateFiles.Add(ClientFile)
720 Вызывает UE_LOGF(LogFileServer, Display, "There were %d out of date files", OutOfDateFiles.Num())
```

<a id="sym-1495142"></a>

## FNetworkFileServerClientConnection::ProcessCopyFile

Source/Runtime/NetworkFileSystem/Private/NetworkFileServerConnection.cpp, строка 725 · function

```
void FNetworkFileServerClientConnection::ProcessCopyFile(FArchive & In,FArchive & Out)
```

AST · строки 725–737

```
727 Объявляет — FString To;
728 Объявляет — FString From;
729 Операция — In << To
730 Операция — In << From
732 Вызывает ConvertClientFilenameToServerFilename(To)
733 Вызывает ConvertClientFilenameToServerFilename(From)
735 Объявляет — bool Success = Sandbox->CopyFile(*To, *From);
736 Операция — Out << Success
```

<a id="sym-1495143"></a>

## FNetworkFileServerClientConnection::ProcessSetTimeStamp

Source/Runtime/NetworkFileSystem/Private/NetworkFileServerConnection.cpp, строка 740 · function

```
void FNetworkFileServerClientConnection::ProcessSetTimeStamp(FArchive & In,FArchive & Out)
```

AST · строки 740–754

```
742 Объявляет — FString Filename;
743 Объявляет — FDateTime Timestamp;
744 Операция — In << Filename
745 Операция — In << Timestamp
747 Вызывает ConvertClientFilenameToServerFilename(Filename)
749 Вызывает Sandbox->SetTimeStamp(*Filename, Timestamp)
752 Объявляет — bool Success = true;
753 Операция — Out << Success
```

<a id="sym-1495144"></a>

## FNetworkFileServerClientConnection::ProcessSetReadOnly

Source/Runtime/NetworkFileSystem/Private/NetworkFileServerConnection.cpp, строка 757 · function

```
void FNetworkFileServerClientConnection::ProcessSetReadOnly(FArchive & In,FArchive & Out)
```

AST · строки 757–768

```
759 Объявляет — FString Filename;
760 Объявляет — bool bReadOnly;
761 Операция — In << Filename
762 Операция — In << bReadOnly
764 Вызывает ConvertClientFilenameToServerFilename(Filename)
766 Объявляет — bool Success = Sandbox->SetReadOnly(*Filename, bReadOnly);
767 Операция — Out << Success
```

<a id="sym-1495145"></a>

## FNetworkFileServerClientConnection::ProcessCreateDirectory

Source/Runtime/NetworkFileSystem/Private/NetworkFileServerConnection.cpp, строка 771 · function

```
void FNetworkFileServerClientConnection::ProcessCreateDirectory(FArchive & In,FArchive & Out)
```

AST · строки 771–780

```
773 Объявляет — FString Directory;
774 Операция — In << Directory
776 Вызывает ConvertClientFilenameToServerFilename(Directory)
778 Объявляет — bool bSuccess = Sandbox->CreateDirectory(*Directory);
779 Операция — Out << bSuccess
```

<a id="sym-1495146"></a>

## FNetworkFileServerClientConnection::ProcessDeleteDirectory

Source/Runtime/NetworkFileSystem/Private/NetworkFileServerConnection.cpp, строка 783 · function

```
void FNetworkFileServerClientConnection::ProcessDeleteDirectory(FArchive & In,FArchive & Out)
```

AST · строки 783–792

```
785 Объявляет — FString Directory;
786 Операция — In << Directory
788 Вызывает ConvertClientFilenameToServerFilename(Directory)
790 Объявляет — bool bSuccess = Sandbox->DeleteDirectory(*Directory);
791 Операция — Out << bSuccess
```

<a id="sym-1495147"></a>

## FNetworkFileServerClientConnection::ProcessDeleteDirectoryRecursively

Source/Runtime/NetworkFileSystem/Private/NetworkFileServerConnection.cpp, строка 795 · function

```
void FNetworkFileServerClientConnection::ProcessDeleteDirectoryRecursively(FArchive & In,FArchive & Out)
```

AST · строки 795–804

```
797 Объявляет — FString Directory;
798 Операция — In << Directory
800 Вызывает ConvertClientFilenameToServerFilename(Directory)
802 Объявляет — bool bSuccess = Sandbox->DeleteDirectoryRecursively(*Directory);
803 Операция — Out << bSuccess
```

<a id="sym-1495148"></a>

## FNetworkFileServerClientConnection::ProcessToAbsolutePathForRead

Source/Runtime/NetworkFileSystem/Private/NetworkFileServerConnection.cpp, строка 807 · function

```
void FNetworkFileServerClientConnection::ProcessToAbsolutePathForRead(FArchive & In,FArchive & Out)
```

AST · строки 807–816

```
809 Объявляет — FString Filename;
810 Операция — In << Filename
812 Вызывает ConvertClientFilenameToServerFilename(Filename)
814 Записывает в Filename значение Sandbox->ConvertToAbsolutePathForExternalAppForRead(*Filename)
815 Операция — Out << Filename
```

<a id="sym-1495149"></a>

## FNetworkFileServerClientConnection::ProcessToAbsolutePathForWrite

Source/Runtime/NetworkFileSystem/Private/NetworkFileServerConnection.cpp, строка 819 · function

```
void FNetworkFileServerClientConnection::ProcessToAbsolutePathForWrite(FArchive & In,FArchive & Out)
```

AST · строки 819–828

```
821 Объявляет — FString Filename;
822 Операция — In << Filename
824 Вызывает ConvertClientFilenameToServerFilename(Filename)
826 Записывает в Filename значение Sandbox->ConvertToAbsolutePathForExternalAppForWrite(*Filename)
827 Операция — Out << Filename
```

<a id="sym-1495150"></a>

## AddDirectoriesToIgnore

Source/Runtime/NetworkFileSystem/Private/NetworkFileServerConnection.cpp, строка 830 · function

```
void AddDirectoriesToIgnore(const FString & RootDir,TArray<FString> & OutDirectoriesToSkip,TArray<FString> & OutDirectoriesToNotRecurse)
```

AST · строки 830–844

```
832 Вызывает OutDirectoriesToSkip.Add(FString(RootDir / TEXT("Intermediate")))
833 Вызывает OutDirectoriesToSkip.Add(FString(RootDir / TEXT("Documentation")))
834 Вызывает OutDirectoriesToSkip.Add(FString(RootDir / TEXT("Extras")))
835 Вызывает OutDirectoriesToSkip.Add(FString(RootDir / TEXT("Binaries")))
836 Вызывает OutDirectoriesToSkip.Add(FString(RootDir / TEXT("Source")))
837 Вызывает OutDirectoriesToSkip.Add(FString(RootDir / TEXT("Saved")))
838 Вызывает OutDirectoriesToSkip.Add(FString(RootDir / TEXT("Plugins")))
839 Вызывает OutDirectoriesToSkip.Add(FString(RootDir / TEXT("Programs")))
840 Вызывает OutDirectoriesToSkip.Add(FString(RootDir / TEXT("Platforms")))
841 Вызывает OutDirectoriesToSkip.Add(FString(RootDir / TEXT("Build")))
842 Вызывает OutDirectoriesToSkip.Add(FString(RootDir / TEXT("Restricted")))
843 Вызывает OutDirectoriesToNotRecurse.Add(FString(RootDir / TEXT("DerivedDataCache")))
```

<a id="sym-1495151"></a>

## ScanExtensionRootDirectory

Source/Runtime/NetworkFileSystem/Private/NetworkFileServerConnection.cpp, строка 846 · function

```
void ScanExtensionRootDirectory(FSandboxPlatformFile * Sandbox,const FString & RootDir,const TArray<FString> & RootDirectories,TMap<FString,FDateTime> & OutFileTimes)
```

AST · строки 846–869

```
849 Цикл — for (int32 DirIndex = 0; DirIndex < RootDirectories.Num(); DirIndex++)
851   Если (FPaths::IsUnderDirectory(RootDir, RootDirectories[DirIndex]))
853     Объявляет — FString PathUpwardSegment = RootDir;
854     Тело цикла — do
856       Вызывает OutFileTimes.Add(PathUpwardSegment, 0)
857       Записывает в PathUpwardSegment значение FPaths::GetPath(PathUpwardSegment)
854     Условие продолжения — (FPaths::IsUnderDirectory(PathUpwardSegment, RootDirectories[DirIndex]))
859     Выходит из ближайшего цикла или switch — break;
863 Объявляет — TArray<FString> ExtensionDirectoriesToSkip;
864 Объявляет — TArray<FString> ExtensionDirectoriesToNotRecurse;
865 Вызывает AddDirectoriesToIgnore(RootDir, ExtensionDirectoriesToSkip, ExtensionDirectoriesToNotRecurse)
866 Объявляет — FLocalTimestampDirectoryVisitor ExtensionVisitor(*Sandbox, ExtensionDirectoriesToSkip, ExtensionDirectoriesToNotRecurse, true);
867 Вызывает Sandbox->IterateDirectory(*RootDir, ExtensionVisitor)
868 Вызывает OutFileTimes.Append(ExtensionVisitor.FileTimes)
```

<a id="sym-1495152"></a>

## FNetworkFileServerClientConnection::ProcessGetFileList

Source/Runtime/NetworkFileSystem/Private/NetworkFileServerConnection.cpp, строка 871 · function

```
bool FNetworkFileServerClientConnection::ProcessGetFileList(FArchive & In,FArchive & Out)
```

AST · строки 871–1248

```
874 Объявляет — TArray<FString> TargetPlatformNames;
875 Объявляет — FString GameName;
876 Объявляет — FString EngineRelativePath;
877 Объявляет — FString GameRelativePath;
878 Объявляет — FString EnginePlatformExtensionsRelativePath;
879 Объявляет — FString ProjectPlatformExtensionsRelativePath;
880 Объявляет — FString EnginePluginsRelativePath;
881 Объявляет — FString ProjectPluginsRelativePath;
882 Объявляет — TArray<FString> RootDirectories;
883 Объявляет — TMap<FString,FString> CustomPlatformData;
886 Объявляет — EConnectionFlags ConnectionFlags;
888 Объявляет — FString ClientVersionInfo;
889 Объявляет — FString TargetAddress;
891 Операция — In << TargetPlatformNames
892 Операция — In << GameName
893 Операция — In << EngineRelativePath
894 Операция — In << GameRelativePath
895 Операция — In << EnginePlatformExtensionsRelativePath
896 Операция — In << ProjectPlatformExtensionsRelativePath
897 Операция — In << EnginePluginsRelativePath
898 Операция — In << ProjectPluginsRelativePath
899 Операция — In << RootDirectories
900 Операция — In << ConnectionFlags
901 Операция — In << ClientVersionInfo
902 Операция — In << TargetAddress
903 Операция — In << CustomPlatformData
905 Если ( NetworkFileDelegates->NewConnectionDelegate.IsBound() )
907   Объявляет — bool bIsValidVersion = true;
908   Перебор — for ( const FString& TargetPlatform : TargetPlatformNames )
910     Обновляет bIsValidVersion операцией &= с NetworkFileDelegates->NewConnectionDelegate.Execute(ClientVersionInfo, TargetPlatform )
912   Если ( bIsValidVersion == false )
914     Возвращает false
918 Объявляет — const bool bIsStreamingRequest = (ConnectionFlags & EConnectionFlags::Streaming) == EConnectionFlags::Streaming;
920 Записывает в ConnectedPlatformName значение TEXT("")
921 Записывает в ConnectedTargetPlatform значение nullptr
922 Записывает в ConnectedIPAddress значение TEXT("")
923 Вызывает ConnectedTargetCustomData.Reset()
927 Если (ActiveTargetPlatforms.Num() == 0)
929   Записывает в ConnectedPlatformName значение TargetPlatformNames[0]
932 Иначе
935   Цикл — for (int32 TPIndex = 0; TPIndex < TargetPlatformNames.Num() && ConnectedPlatformName == TEXT(""); TPIndex++)
937     Вызывает UE_LOGF(LogFileServer, Display, "    Possible Target Platform from client: %ls", *TargetPlatformNames[TPIndex])
940     Цикл — for (int32 ActiveTPIndex = 0; ActiveTPIndex < ActiveTargetPlatforms.Num(); ActiveTPIndex++)
942       Вызывает UE_LOGF(LogFileServer, Display, "   Checking against: %ls", *ActiveTargetPlatforms[ActiveTPIndex]->PlatformName())
943       Если (ActiveTargetPlatforms[ActiveTPIndex]->PlatformName() == TargetPlatformNames[TPIndex])
945         Записывает в bSendLowerCase значение ActiveTargetPlatforms[ActiveTPIndex]->SendLowerCaseFilePaths()
946         Записывает в ConnectedPlatformName значение ActiveTargetPlatforms[ActiveTPIndex]->PlatformName()
947         Записывает в ConnectedTargetPlatform значение ActiveTargetPlatforms[ActiveTPIndex]
948         Записывает в ConnectedIPAddress значение TargetAddress
949         Записывает в ConnectedTargetCustomData значение MoveTemp(CustomPlatformData)
950         Выходит из ближайшего цикла или switch — break;
956   Если (ConnectedPlatformName == TEXT(""))
959     Вызывает UE_LOGF(LogFileServer, Warning, "Unable to find target platform for client, terminating client connection!")
961     Цикл — for (int32 TPIndex = 0; TPIndex < TargetPlatformNames.Num() && ConnectedPlatformName == TEXT(""); TPIndex++)
963       Вызывает UE_LOGF(LogFileServer, Warning, "    Target platforms from client: %ls", *TargetPlatformNames[TPIndex])
965     Цикл — for (int32 ActiveTPIndex = 0; ActiveTPIndex < ActiveTargetPlatforms.Num(); ActiveTPIndex++)
967       Вызывает UE_LOGF(LogFileServer, Warning, "    Active target platforms on server: %ls", *ActiveTargetPlatforms[ActiveTPIndex]->PlatformName())
969     Возвращает false
973 Записывает в ConnectedEngineDir значение EngineRelativePath
974 Записывает в ConnectedProjectDir значение GameRelativePath
975 Записывает в ConnectedEnginePlatformExtensionsDir значение EnginePlatformExtensionsRelativePath
976 Записывает в ConnectedProjectPlatformExtensionsDir значение ProjectPlatformExtensionsRelativePath
978 Вызывает UE_LOGF(LogFileServer, Display, "    Connected EngineDir      = %ls", *ConnectedEngineDir)
979 Вызывает UE_LOGF(LogFileServer, Display, "        Local EngineDir      = %ls", *LocalEngineDir)
980 Вызывает UE_LOGF(LogFileServer, Display, "    Connected ProjectDir     = %ls", *ConnectedProjectDir)
981 Вызывает UE_LOGF(LogFileServer, Display, "        Local ProjectDir     = %ls", *LocalProjectDir)
982 Вызывает UE_LOGF(LogFileServer, Display, "    Connected EnginePlatformExtDir = %ls", *ConnectedEnginePlatformExtensionsDir)
983 Вызывает UE_LOGF(LogFileServer, Display, "        Local EnginePlatformExtDir = %ls", *LocalEnginePlatformExtensionsDir)
984 Вызывает UE_LOGF(LogFileServer, Display, "    Connected ProjectPlatformExtDir = %ls", *ConnectedProjectPlatformExtensionsDir)
985 Вызывает UE_LOGF(LogFileServer, Display, "        Local ProjectPlatformExtDir = %ls", *LocalProjectPlatformExtensionsDir)
988 Цикл — for (int32 RootDirIdx = 0; RootDirIdx < RootDirectories.Num(); RootDirIdx++)
990   Объявляет — FString CheckRootDir = RootDirectories[RootDirIdx];
991   Вызывает ConvertClientFilenameToServerFilename(CheckRootDir)
992   Записывает в RootDirectories[RootDirIdx] значение CheckRootDir
997 Объявляет — FString SandboxDirectory;
998 Если (NetworkFileDelegates->SandboxPathOverrideDelegate.IsBound() )
1000   Записывает в SandboxDirectory значение NetworkFileDelegates->SandboxPathOverrideDelegate.Execute()
1002   Вызывает SandboxDirectory.ReplaceInline(TEXT("[Platform]"), *ConnectedPlatformName)
1004 Иначе
1004   Если ( FPaths::IsProjectFilePathSet() )
1006     Объявляет — FString ProjectDir = FPaths::GetPath(FPaths::GetProjectFilePath());
1007     Записывает в SandboxDirectory значение FPaths::Combine(*ProjectDir, TEXT("Saved"), TEXT("Cooked"), *ConnectedPlatformName)
1011     Если ( GIsEditor && !IsRunningCommandlet())
1013       Записывает в SandboxDirectory значение FPaths::Combine(*ProjectDir, TEXT("Saved"), TEXT("EditorCooked"), *ConnectedPlatformName)
1015     Если ( bIsStreamingRequest )
1017       Вызывает RootDirectories.Add(ProjectDir)
1020   Иначе
1022     Если (FPaths::GetExtension(GameName) == FProjectDescriptor::GetExtension())
1024       Записывает в SandboxDirectory значение FPaths::Combine(*FPaths::GetPath(GameName), TEXT("Saved"), TEXT("Cooked"), *ConnectedPlatformName)
1026     Иначе
1029       Записывает в SandboxDirectory значение FPaths::Combine(*FPaths::GetRelativePathToRoot(), *GameName, TEXT("Saved"), TEXT("Cooked"), *ConnectedPlatformName)
1033 Записывает в SandboxDirectory значение FPaths::ConvertRelativePathToFull(SandboxDirectory)
1036 Вызывает Sandbox.Reset()
1037 Записывает в Sandbox значение FSandboxPlatformFile::Create(false)
1038 Вызывает Sandbox->Initialize(&FPlatformFileManager::Get().GetPlatformFile(), *FString::Printf(TEXT("-sandbox=\"%s\""), *SandboxDirectory))
1040 Вызывает GetSandboxRootDirectories(Sandbox.Get(), SandboxEngine, SandboxProject, SandboxEnginePlatformExtensions, SandboxProjectPlatformExtensions, LocalEngineDir, LocalProjectDir, LocalEnginePlatformExtensionsDir, LocalProjectPlatformExtensionsDir)
1042 Вызывает UE_LOGF(LogFileServer, Display, "Getting files for %d directories, game = %ls, platform = %ls", RootDirectories.Num(), *GameName, *ConnectedPlatformName)
1043 Вызывает UE_LOGF(LogFileServer, Display, "    Sandbox dir = %ls", *SandboxDirectory)
1045 Цикл — for (int32 DumpIdx = 0; DumpIdx < RootDirectories.Num(); DumpIdx++)
1047   Вызывает UE_LOGF(LogFileServer, Display, "\t%ls", *(RootDirectories[DumpIdx]))
1050 Объявляет — TArray<FString> DirectoriesToAlwaysStageAsUFS;
1051 Если ( GConfig->GetArray(TEXT("/Script/UnrealEd.ProjectPackagingSettings"), TEXT("DirectoriesToAlwaysStageAsUFS"), DirectoriesToAlwaysStageAsUFS, GGameIni) )
1053   Перебор — for ( const auto& DirectoryToAlwaysStage : DirectoriesToAlwaysStageAsUFS )
1055     Вызывает RootDirectories.Add( DirectoryToAlwaysStage )
1060 Объявляет — TArray<FString> DirectoriesToSkip;
1061 Объявляет — TArray<FString> DirectoriesToNotRecurse;
1063 Перебор — for (const FString& RootDir : RootDirectories)
1065   Вызывает AddDirectoriesToIgnore(RootDir, DirectoriesToSkip, DirectoriesToNotRecurse)
1068 Вызывает UE_LOGF(LogFileServer, Display, "Scanning server files for timestamps...")
1070 Объявляет — double FileScanStartTime = FPlatformTime::Seconds();
1073 Объявляет — FLocalTimestampDirectoryVisitor Visitor(*Sandbox, DirectoriesToSkip, DirectoriesToNotRecurse, true);
1074 Цикл — for (int32 DirIndex = 0; DirIndex < RootDirectories.Num(); DirIndex++)
1076   Объявляет — bool bIsSubDirOfOtherRootDir = false;
1077   Цикл — for (int32 OtherDirIndex = 0; OtherDirIndex < DirIndex; OtherDirIndex++)
1079     Если (OtherDirIndex == DirIndex)
1080       Переходит к следующей итерации — continue;
1082     Если (FPaths::IsUnderDirectory(RootDirectories[DirIndex], RootDirectories[OtherDirIndex]))
1084       Записывает в bIsSubDirOfOtherRootDir значение true
1085       Выходит из ближайшего цикла или switch — break;
1089   Если (!bIsSubDirOfOtherRootDir)
1090     Вызывает Sandbox->IterateDirectory(*RootDirectories[DirIndex], Visitor)
1094 Объявляет — FString ServerEnginePlatformExtensionsRelativePath = EnginePlatformExtensionsRelativePath;
1095 Вызывает ConvertClientFilenameToServerFilename(ServerEnginePlatformExtensionsRelativePath)
1096 Объявляет — FString ServerProjectPlatformExtensionsRelativePath = ProjectPlatformExtensionsRelativePath;
1097 Вызывает ConvertClientFilenameToServerFilename(ServerProjectPlatformExtensionsRelativePath)
1099 Объявляет — TArray<FString> PlatformDirectoryNames;
1100 Перебор — for (const FString& TargetPlatform : TargetPlatformNames)
1102   Объявляет — FName IniPlatformName = PlatformInfo::FindPlatformInfo(*TargetPlatform)->IniPlatformName;
1103   Объявляет — const FDataDrivenPlatformInfo& PlatformInfo = FDataDrivenPlatformInfoRegistry::GetPlatformInfo(IniPlatformName);
1104   Вызывает PlatformDirectoryNames.Reserve(PlatformInfo.IniParentChain.Num() + PlatformInfo.AdditionalRestrictedFolders.Num() + 1)
1105   Вызывает PlatformDirectoryNames.Add(IniPlatformName.ToString())
1106   Перебор — for (const FString& PlatformName : PlatformInfo.AdditionalRestrictedFolders)
1108     Вызывает PlatformDirectoryNames.AddUnique(PlatformName)
1110   Перебор — for (const FString& PlatformName : PlatformInfo.IniParentChain)
1112     Вызывает PlatformDirectoryNames.AddUnique(PlatformName)
1117 Объявляет — TSet<FString> PlatformDirectoryNameSet;
1118 Вызывает PlatformDirectoryNameSet.Append(PlatformDirectoryNames)
1119 Объявляет — TArray<TSharedRef<IPlugin>> AllPlugins = IPluginManager::Get().GetDiscoveredPlugins();
1120 Перебор — for (TSharedRef<IPlugin> Plugin : AllPlugins)
1123   Вызывает ScanExtensionRootDirectory(Sandbox.Get(), Plugin->GetBaseDir(), RootDirectories, Visitor.FileTimes)
1126   Объявляет — TArray<FString> PluginExtensionDirs = Plugin->GetExtensionBaseDirs();
1127   Перебор — for (const FString& ExtensionDir : PluginExtensionDirs)
1131     Объявляет — bool bFoundPlatforms = false;
1132     Объявляет — bool bDone = false;
1133     Объявляет — bool bWrongPlatform = false;
1134     Вызывает FPathViews::IterateComponents( ExtensionDir, [&bFoundPlatforms, &bDone, &bWrongPlatform, &PlatformDirectoryNameSet](FStringView CurrentPathComponent) { if (!bFoundPlatforms) { if (CurrentPathComponent == FString("Platforms")) { bFoundPlatforms = true; } } else if (!bDone) { bWrongPlatform = !PlatformDirectoryNameSet.Contains(FString(CurrentPathComponent)); bDone = true; } else { // Do nothing. } } )
1157     Если (!bWrongPlatform)
1159       Вызывает ScanExtensionRootDirectory(Sandbox.Get(), ExtensionDir, RootDirectories, Visitor.FileTimes)
1165 Перебор — for (const FString& PlatformDirectoryName : PlatformDirectoryNames)
1167   Вызывает ScanExtensionRootDirectory(Sandbox.Get(), ServerEnginePlatformExtensionsRelativePath / PlatformDirectoryName, RootDirectories, Visitor.FileTimes)
1168   Вызывает ScanExtensionRootDirectory(Sandbox.Get(), ServerProjectPlatformExtensionsRelativePath / PlatformDirectoryName, RootDirectories, Visitor.FileTimes)
1171 Вызывает UE_LOGF(LogFileServer, Display, "Scanned server files, found %d files in %.2f seconds", Visitor.FileTimes.Num(), FPlatformTime::Seconds() - FileScanStartTime)
1175 Объявляет — FPackageFileVersion PackageFileUnrealVersion = GPackageFileUEVersion;
1176 Операция — Out << PackageFileUnrealVersion
1177 Объявляет — int32 PackageFileLicenseeUnrealVersion = GPackageFileLicenseeUEVersion;
1178 Операция — Out << PackageFileLicenseeUnrealVersion
1181 Операция — Out << LocalEngineDir
1182 Операция — Out << LocalProjectDir
1183 Операция — Out << LocalEnginePlatformExtensionsDir
1184 Операция — Out << LocalProjectPlatformExtensionsDir
1187 Объявляет — TMap<FString, FDateTime> FixedTimes = FixupSandboxPathsForClient(Visitor.FileTimes);
1188 Операция — Out << FixedTimes
1190 Ветка препроцессора — #if 0 // dump the list of files
1191   Перебор — for ( const auto& FileTime : Visitor.FileTimes)
1193     Вызывает UE_LOGF(LogFileServer, Display, "Server list of files  %ls time %d", *FileTime.Key, *FileTime.Value.ToString() )
1197 Если ( bIsStreamingRequest == false )
1199   Объявляет — TArray<FString> RootContentPaths;
1200   Вызывает FPackageName::QueryRootContentPaths(RootContentPaths)
1201   Объявляет — TArray<FString> ContentFolders;
1202   Перебор — for (const auto& RootPath : RootContentPaths)
1204     Объявляет — const FString& ContentFolder = FPackageName::LongPackageNameToFilename(RootPath);
1206     Объявляет — FString ConnectedContentFolder = ContentFolder;
1207     Вызывает ConnectedContentFolder.ReplaceInline(*LocalEngineDir, *ConnectedEngineDir)
1208     Вызывает ConnectedContentFolder.ReplaceInline(*LocalEnginePlatformExtensionsDir, *ConnectedEnginePlatformExtensionsDir)
1209     Вызывает ConnectedContentFolder.ReplaceInline(*LocalProjectPlatformExtensionsDir, *ConnectedProjectPlatformExtensionsDir)
1211     Объявляет — int32 ReplaceCount = 0;
1214     Если (FPaths::IsRelative(LocalProjectDir) != FPaths::IsRelative(ConnectedContentFolder))
1216       Объявляет — FString AbsoluteLocalGameDir = FPaths::ConvertRelativePathToFull(LocalProjectDir);
1217       Объявляет — FString AbsoluteConnectedContentFolder = FPaths::ConvertRelativePathToFull(ConnectedContentFolder);
1218       Записывает в ReplaceCount значение AbsoluteConnectedContentFolder.ReplaceInline(*AbsoluteLocalGameDir, *ConnectedProjectDir)
1219       Если (ReplaceCount > 0)
1221         Записывает в ConnectedContentFolder значение AbsoluteConnectedContentFolder
1224     Иначе
1226       Записывает в ReplaceCount значение ConnectedContentFolder.ReplaceInline(*LocalProjectDir, *ConnectedProjectDir)
1229     Если (ReplaceCount == 0)
1231       Объявляет — int32 GameDirOffset = ConnectedContentFolder.Find(ConnectedProjectDir, ESearchCase::IgnoreCase, ESearchDir::FromEnd);
1232       Если (GameDirOffset != INDEX_NONE)
1234         Вызывает ConnectedContentFolder.RightChopInline(GameDirOffset, EAllowShrinking::No)
1238     Вызывает ContentFolders.Add(ConnectedContentFolder)
1240   Операция — Out << ContentFolders
1244   Операция — Out << FixedTimes
1247 Возвращает true
```

<a id="sym-1495153"></a>

## FNetworkFileServerClientConnection::ProcessGetFileList::__anon51c25f620102

Source/Runtime/NetworkFileSystem/Private/NetworkFileServerConnection.cpp, строка 1137 · function

```
FNetworkFileServerClientConnection::ProcessGetFileList::__anon51c25f620102(FStringView CurrentPathComponent)
```

Лямбда AST · строки 1137–1154

```
1136 Захват лямбды — [&bFoundPlatforms, &bDone, &bWrongPlatform, &PlatformDirectoryNameSet]
1138 Если (!bFoundPlatforms)
1140   Если (CurrentPathComponent == FString("Platforms"))
1142     Записывает в bFoundPlatforms значение true
1145 Иначе
1145   Если (!bDone)
1147     Записывает в bWrongPlatform значение !PlatformDirectoryNameSet.Contains(FString(CurrentPathComponent))
1148     Записывает в bDone значение true
1150   Иначе
```

<a id="sym-1495154"></a>

## FNetworkFileServerClientConnection::FileModifiedCallback

Source/Runtime/NetworkFileSystem/Private/NetworkFileServerConnection.cpp, строка 1250 · function

```
void FNetworkFileServerClientConnection::FileModifiedCallback(const FString & Filename)
```

AST · строки 1250–1258

```
1252 Объявляет — FScopeLock Lock(&ModifiedFilesSection);
1257 Вызывает ModifiedFiles.AddUnique(Filename)
```

<a id="sym-1495155"></a>

## FNetworkFileServerClientConnection::ProcessHeartbeat

Source/Runtime/NetworkFileSystem/Private/NetworkFileServerConnection.cpp, строка 1260 · function

```
void FNetworkFileServerClientConnection::ProcessHeartbeat(FArchive & In,FArchive & Out)
```

AST · строки 1260–1284

```
1262 Объявляет — TArray<FString> FixedupModifiedFiles;
1264 Если (Sandbox)
1266   Объявляет — FScopeLock Lock(&ModifiedFilesSection);
1268   Перебор — for (const auto& ModifiedFile : ModifiedFiles)
1270     Вызывает FixedupModifiedFiles.Add(FixupSandboxPathForClient(ModifiedFile))
1272   Вызывает ModifiedFiles.Empty()
1275 Операция — Out << FixedupModifiedFiles
```

<a id="sym-1495156"></a>

## FNetworkFileServerClientConnection::PackageFile

Source/Runtime/NetworkFileSystem/Private/NetworkFileServerConnection.cpp, строка 1290 · function

```
bool FNetworkFileServerClientConnection::PackageFile(FString & Filename,FString & TargetFilename,FArchive & Out)
```

AST · строки 1290–1362

```
1293 Объявляет — FDateTime ServerTimeStamp = Sandbox->GetTimeStamp(*Filename);
1296 Объявляет — const bool bSandboxOnly = bRestrictPackageAssetsToSandbox && FPackageName::IsPackageExtension(*FPaths::GetExtension(Filename, true));
1297 Объявляет — FSandboxOnlyScope _(*Sandbox, bSandboxOnly);
1299 Объявляет — FString AbsHostFile = Sandbox->ConvertToAbsolutePathForExternalAppForRead(*Filename);
1300 Если (ConnectedTargetPlatform != nullptr && ConnectedTargetPlatform->CopyFileToTarget(ConnectedIPAddress, AbsHostFile, TargetFilename, ConnectedTargetCustomData))
1302   Операция — Out << Filename
1303   Операция — Out << ServerTimeStamp
1305   Объявляет — uint64 FileSize = MAX_uint64;
1306   Операция — Out << FileSize
1308   Возвращает true
1311 Объявляет — TArray<uint8> Contents;
1313 Объявляет — IFileHandle* File = Sandbox->OpenRead(*Filename);
1314 Объявляет — bool bRetVal = true;
1316 Если (!File)
1318   Операция — ++PackageRequestsFailed
1320   Вызывает UE_LOGF(LogFileServer, Warning, "Opening file %ls failed", *Filename)
1321   Записывает в ServerTimeStamp значение FDateTime::MinValue()
1322   Записывает в bRetVal значение false
1324 Иначе
1326   Операция — ++PackageRequestsSucceeded
1328   Если (!File->Size())
1330     Вызывает UE_LOGF(LogFileServer, Warning, "Sending empty file %ls....", *Filename)
1332   Иначе
1334     Если (IntFitsIn<int32, int64>(File->Size()))
1336       Объявляет — int32 FileSize32 = static_cast<int32>(File->Size());
1338       Обновляет FileBytesSent операцией += с FileSize32
1340       Вызывает Contents.AddUninitialized(FileSize32)
1341       Вызывает File->Read(Contents.GetData(), Contents.Num())
1343     Иначе
1345       Вызывает UE_LOGF(LogFileServer, Warning, "Unable to open %ls because it is too large", *Filename)
1346       Записывает в bRetVal значение false
1351   Операция — delete File
1353   Вызывает UE_LOGF(LogFileServer, Display, "Read %ls, %d bytes", *Filename, Contents.Num())
1356 Операция — Out << Filename
1357 Операция — Out << ServerTimeStamp
1358 Объявляет — uint64 FileSize = Contents.Num();
1359 Операция — Out << FileSize
1360 Вызывает Out.Serialize(Contents.GetData(), FileSize)
1361 Возвращает bRetVal
```

<a id="sym-1495157"></a>

## FNetworkFileServerClientConnection::ProcessSyncFile

Source/Runtime/NetworkFileSystem/Private/NetworkFileServerConnection.cpp, строка 1364 · function

```
bool FNetworkFileServerClientConnection::ProcessSyncFile(FArchive & In,FArchive & Out)
```

AST · строки 1364–1403

```
1367 Объявляет — double StartTime;
1368 Записывает в StartTime значение FPlatformTime::Seconds()
1371 Объявляет — FString Filename;
1372 Операция — In << Filename
1374 Вызывает UE_LOGF(LogFileServer, Verbose, "Try sync file %ls", *Filename)
1376 Объявляет — FString ClientFilename = Filename;
1377 Вызывает ConvertClientFilenameToServerFilename(Filename)
1382 Объявляет — TArray<FString> NewUnsolictedFiles;
1384 Вызывает NetworkFileDelegates->FileRequestDelegate.ExecuteIfBound(Filename, ConnectedPlatformName, NewUnsolictedFiles)
1386 Обновляет FileRequestDelegateTime операцией += с 1000.0f * float(FPlatformTime::Seconds() - StartTime)
1387 Записывает в StartTime значение FPlatformTime::Seconds()
1390 Цикл — for (int32 Index = 0; Index < NewUnsolictedFiles.Num(); Index++)
1392   Если (NewUnsolictedFiles[Index] != Filename)
1394     Вызывает UnsolictedFiles.AddUnique(NewUnsolictedFiles[Index])
1398 Объявляет — bool bRetVal = PackageFile(Filename, ClientFilename, Out);
1400 Обновляет PackageFileTime операцией += с 1000.0f * float(FPlatformTime::Seconds() - StartTime)
1402 Возвращает bRetVal
```

<a id="sym-1495158"></a>

## FNetworkFileServerClientConnection::GetDescription

Source/Runtime/NetworkFileSystem/Private/NetworkFileServerConnection.cpp, строка 1405 · function

```
FString FNetworkFileServerClientConnection::GetDescription() const
```

AST · строки 1405–1408

```
1407 Возвращает FString("Client For " ) + ConnectedPlatformName
```

<a id="sym-1495159"></a>

## FNetworkFileServerClientConnection::Exec_Runtime

Source/Runtime/NetworkFileSystem/Private/NetworkFileServerConnection.cpp, строка 1411 · function

```
bool FNetworkFileServerClientConnection::Exec_Runtime(class UWorld * InWorld,const TCHAR * Cmd,FOutputDevice & Ar)
```

AST · строки 1411–1442

```
1413 Если (FParse::Command(&Cmd, TEXT("networkserverconnection")))
1415   Если (FParse::Command(&Cmd, TEXT("stats")))
1418     Вызывает Ar.Logf(TEXT("Network server connection %s stats\n" "FileRequestDelegateTime \t%fms \n" "PackageFileTime \t%fms \n" "UnsolicitedFilesTime \t%fms \n" "FileRequestCount \t%d \n" "UnsolicitedFilesCount \t%d \n" "PackageRequestsSucceeded \t%d \n" "PackageRequestsFailed \t%d \n" "FileBytesSent \t%d \n"), *GetDescription(), FileRequestDelegateTime, PackageFileTime, UnsolicitedFilesTime, FileRequestCount, UnsolicitedFilesCount, PackageRequestsSucceeded, PackageRequestsFailed, FileBytesSent)
1438     Возвращает false
1441 Возвращает false
```

<a id="sym-1495160"></a>

## FNetworkFileServerClientConnection::FNetworkFileServerClientConnection

Source/Runtime/NetworkFileSystem/Private/NetworkFileServerConnection.h, строка 26 · prototype

```
FNetworkFileServerClientConnection::FNetworkFileServerClientConnection(const FNetworkFileServerOptions & InFileServerOptions)
```

[Разбор связанной реализации](symbols-1496.md#sym-1495124)

Комментарий исходника

```
Creates and initializes a new instance.

@param InSocket - The client socket to use.
@param NetworkFileDelegates- delegates the client calls when events from the client happen
```

<a id="sym-1495161"></a>

## FNetworkFileServerClientConnection::~FNetworkFileServerClientConnection

Source/Runtime/NetworkFileSystem/Private/NetworkFileServerConnection.h, строка 31 · prototype

```
FNetworkFileServerClientConnection::~FNetworkFileServerClientConnection()
```

[Разбор связанной реализации](symbols-1496.md#sym-1495125)

Комментарий исходника

```
Destructor.
```

<a id="sym-1495162"></a>

## FNetworkFileServerClientConnection::ProcessPayload

Source/Runtime/NetworkFileSystem/Private/NetworkFileServerConnection.h, строка 41 · prototype

```
bool FNetworkFileServerClientConnection::ProcessPayload(FArchive & Ar)
```

[Разбор связанной реализации](symbols-1496.md#sym-1495132)

Комментарий исходника

```
Processes the given payload.

@param Ar An archive containing the payload data.
@param Out An archive that will contain the processed data.
```

<a id="sym-1495163"></a>

## FNetworkFileServerClientConnection::GetDescription

Source/Runtime/NetworkFileSystem/Private/NetworkFileServerConnection.h, строка 48 · prototype

```
FString FNetworkFileServerClientConnection::GetDescription() const
```

[Разбор связанной реализации](symbols-1496.md#sym-1495158)

Комментарий исходника

```
Gets the client connection's description.

@return Description string.
```

<a id="sym-1495164"></a>

## FNetworkFileServerClientConnection::ConvertClientFilenameToServerFilename

Source/Runtime/NetworkFileSystem/Private/NetworkFileServerConnection.h, строка 58 · prototype

```
void FNetworkFileServerClientConnection::ConvertClientFilenameToServerFilename(FString & FilenameToConvert)
```

[Разбор связанной реализации](symbols-1496.md#sym-1495127)

Комментарий исходника

```
Convert the given filename from the client to the server version of it
NOTE: Potentially modifies the input FString!!!!

@param	FilenameToConvert		Upon input, the client version of the filename. After the call, the server version
```

<a id="sym-1495165"></a>

## FNetworkFileServerClientConnection::ConvertLocalFilenameToServerFilename

Source/Runtime/NetworkFileSystem/Private/NetworkFileServerConnection.h, строка 66 · prototype

```
void FNetworkFileServerClientConnection::ConvertLocalFilenameToServerFilename(FString & FilenameToConvert)
```

[Разбор связанной реализации](symbols-1496.md#sym-1495128)

Комментарий исходника

```
Convert the given filename from the an arbitrary local representation to the normalized server version of it
NOTE: Potentially modifies the input FString!!!!

@param	FilenameToConvert		Upon input, the filename. After the call, the server version
```

<a id="sym-1495166"></a>

## FNetworkFileServerClientConnection::ProcessOpenFile

Source/Runtime/NetworkFileSystem/Private/NetworkFileServerConnection.h, строка 77 · prototype

```
void FNetworkFileServerClientConnection::ProcessOpenFile(FArchive & In,FArchive & Out,bool bIsWriting)
```

[Разбор связанной реализации](symbols-1496.md#sym-1495133)

Комментарий исходника

```
Opens a file for reading or writing.
```

<a id="sym-1495167"></a>

## FNetworkFileServerClientConnection::ProcessReadFile

Source/Runtime/NetworkFileSystem/Private/NetworkFileServerConnection.h, строка 80 · prototype

```
void FNetworkFileServerClientConnection::ProcessReadFile(FArchive & In,FArchive & Out)
```

[Разбор связанной реализации](symbols-1496.md#sym-1495134)

Комментарий исходника

```
Reads from file.
```

<a id="sym-1495168"></a>

## FNetworkFileServerClientConnection::ProcessWriteFile

Source/Runtime/NetworkFileSystem/Private/NetworkFileServerConnection.h, строка 83 · prototype

```
void FNetworkFileServerClientConnection::ProcessWriteFile(FArchive & In,FArchive & Out)
```

[Разбор связанной реализации](symbols-1496.md#sym-1495135)

Комментарий исходника

```
Writes to file.
```

<a id="sym-1495169"></a>

## FNetworkFileServerClientConnection::ProcessSeekFile

Source/Runtime/NetworkFileSystem/Private/NetworkFileServerConnection.h, строка 86 · prototype

```
void FNetworkFileServerClientConnection::ProcessSeekFile(FArchive & In,FArchive & Out)
```

[Разбор связанной реализации](symbols-1496.md#sym-1495136)

Комментарий исходника

```
Seeks in file.
```

<a id="sym-1495170"></a>

## FNetworkFileServerClientConnection::ProcessCloseFile

Source/Runtime/NetworkFileSystem/Private/NetworkFileServerConnection.h, строка 89 · prototype

```
void FNetworkFileServerClientConnection::ProcessCloseFile(FArchive & In,FArchive & Out)
```

[Разбор связанной реализации](symbols-1496.md#sym-1495137)

Комментарий исходника

```
Closes file handle and removes it from the open handles list.
```

<a id="sym-1495171"></a>

## FNetworkFileServerClientConnection::ProcessGetFileInfo

Source/Runtime/NetworkFileSystem/Private/NetworkFileServerConnection.h, строка 92 · prototype

```
void FNetworkFileServerClientConnection::ProcessGetFileInfo(FArchive & In,FArchive & Out)
```

[Разбор связанной реализации](symbols-1496.md#sym-1495138)

Комментарий исходника

```
Gets info on the specified file.
```

<a id="sym-1495172"></a>

## FNetworkFileServerClientConnection::ProcessMoveFile

Source/Runtime/NetworkFileSystem/Private/NetworkFileServerConnection.h, строка 95 · prototype

```
void FNetworkFileServerClientConnection::ProcessMoveFile(FArchive & In,FArchive & Out)
```

[Разбор связанной реализации](symbols-1496.md#sym-1495139)

Комментарий исходника

```
Moves file.
```

<a id="sym-1495173"></a>

## FNetworkFileServerClientConnection::ProcessDeleteFile

Source/Runtime/NetworkFileSystem/Private/NetworkFileServerConnection.h, строка 98 · prototype

```
void FNetworkFileServerClientConnection::ProcessDeleteFile(FArchive & In,FArchive & Out)
```

[Разбор связанной реализации](symbols-1496.md#sym-1495140)

Комментарий исходника

```
Deletes file.
```

<a id="sym-1495174"></a>

## FNetworkFileServerClientConnection::ProcessCopyFile

Source/Runtime/NetworkFileSystem/Private/NetworkFileServerConnection.h, строка 101 · prototype

```
void FNetworkFileServerClientConnection::ProcessCopyFile(FArchive & In,FArchive & Out)
```

[Разбор связанной реализации](symbols-1496.md#sym-1495142)

Комментарий исходника

```
Copies file.
```

<a id="sym-1495175"></a>

## FNetworkFileServerClientConnection::ProcessSetTimeStamp

Source/Runtime/NetworkFileSystem/Private/NetworkFileServerConnection.h, строка 104 · prototype

```
void FNetworkFileServerClientConnection::ProcessSetTimeStamp(FArchive & In,FArchive & Out)
```

[Разбор связанной реализации](symbols-1496.md#sym-1495143)

Комментарий исходника

```
Sets file timestamp.
```

<a id="sym-1495176"></a>

## FNetworkFileServerClientConnection::ProcessSetReadOnly

Source/Runtime/NetworkFileSystem/Private/NetworkFileServerConnection.h, строка 107 · prototype

```
void FNetworkFileServerClientConnection::ProcessSetReadOnly(FArchive & In,FArchive & Out)
```

[Разбор связанной реализации](symbols-1496.md#sym-1495144)

Комментарий исходника

```
Sets read only flag.
```

<a id="sym-1495177"></a>

## FNetworkFileServerClientConnection::ProcessCreateDirectory

Source/Runtime/NetworkFileSystem/Private/NetworkFileServerConnection.h, строка 110 · prototype

```
void FNetworkFileServerClientConnection::ProcessCreateDirectory(FArchive & In,FArchive & Out)
```

[Разбор связанной реализации](symbols-1496.md#sym-1495145)

Комментарий исходника

```
Creates directory.
```

<a id="sym-1495178"></a>

## FNetworkFileServerClientConnection::ProcessDeleteDirectory

Source/Runtime/NetworkFileSystem/Private/NetworkFileServerConnection.h, строка 113 · prototype

```
void FNetworkFileServerClientConnection::ProcessDeleteDirectory(FArchive & In,FArchive & Out)
```

[Разбор связанной реализации](symbols-1496.md#sym-1495146)

Комментарий исходника

```
Deletes directory.
```

<a id="sym-1495179"></a>

## FNetworkFileServerClientConnection::ProcessDeleteDirectoryRecursively

Source/Runtime/NetworkFileSystem/Private/NetworkFileServerConnection.h, строка 116 · prototype

```
void FNetworkFileServerClientConnection::ProcessDeleteDirectoryRecursively(FArchive & In,FArchive & Out)
```

[Разбор связанной реализации](symbols-1496.md#sym-1495147)

Комментарий исходника

```
Deletes directory recursively.
```

<a id="sym-1495180"></a>

## FNetworkFileServerClientConnection::ProcessToAbsolutePathForRead

Source/Runtime/NetworkFileSystem/Private/NetworkFileServerConnection.h, строка 119 · prototype

```
void FNetworkFileServerClientConnection::ProcessToAbsolutePathForRead(FArchive & In,FArchive & Out)
```

[Разбор связанной реализации](symbols-1496.md#sym-1495148)

Комментарий исходника

```
ConvertToAbsolutePathForExternalAppForRead.
```

<a id="sym-1495181"></a>

## FNetworkFileServerClientConnection::ProcessToAbsolutePathForWrite

Source/Runtime/NetworkFileSystem/Private/NetworkFileServerConnection.h, строка 122 · prototype

```
void FNetworkFileServerClientConnection::ProcessToAbsolutePathForWrite(FArchive & In,FArchive & Out)
```

[Разбор связанной реализации](symbols-1496.md#sym-1495149)

Комментарий исходника

```
ConvertToAbsolutePathForExternalAppForWrite.
```

<a id="sym-1495182"></a>

## FNetworkFileServerClientConnection::ProcessReportLocalFiles

Source/Runtime/NetworkFileSystem/Private/NetworkFileServerConnection.h, строка 125 · prototype

```
void FNetworkFileServerClientConnection::ProcessReportLocalFiles(FArchive & In,FArchive & Out)
```

[Разбор связанной реализации](symbols-1496.md#sym-1495141)

Комментарий исходника

```
Reposts local files.
```

<a id="sym-1495183"></a>

## FNetworkFileServerClientConnection::ProcessGetFileList

Source/Runtime/NetworkFileSystem/Private/NetworkFileServerConnection.h, строка 128 · prototype

```
bool FNetworkFileServerClientConnection::ProcessGetFileList(FArchive & In,FArchive & Out)
```

[Разбор связанной реализации](symbols-1496.md#sym-1495152)

Комментарий исходника

```
Walk over a set of directories, and get all files (recursively) in them, along with their timestamps.
```

<a id="sym-1495184"></a>

## FNetworkFileServerClientConnection::ProcessHeartbeat

Source/Runtime/NetworkFileSystem/Private/NetworkFileServerConnection.h, строка 131 · prototype

```
void FNetworkFileServerClientConnection::ProcessHeartbeat(FArchive & In,FArchive & Out)
```

[Разбор связанной реализации](symbols-1496.md#sym-1495155)

Комментарий исходника

```
Heartbeat.
```

<a id="sym-1495185"></a>

## FNetworkFileServerClientConnection::FindOpenFile

Source/Runtime/NetworkFileSystem/Private/NetworkFileServerConnection.h, строка 139 · function

```
IFileHandle * FNetworkFileServerClientConnection::FindOpenFile(uint64 HandleId)
```

Границы Ctags · строки 139–144

```
141 Объявляет — IFileHandle** OpenFile = OpenFiles.Find(HandleId);
143 Возвращает OpenFile ? *OpenFile : NULL
```

<a id="sym-1495186"></a>

## FNetworkFileServerClientConnection::PackageFile

Source/Runtime/NetworkFileSystem/Private/NetworkFileServerConnection.h, строка 146 · prototype

```
bool FNetworkFileServerClientConnection::PackageFile(FString & Filename,FString & TargetFilename,FArchive & Out)
```

[Разбор связанной реализации](symbols-1496.md#sym-1495156)

<a id="sym-1495187"></a>

## FNetworkFileServerClientConnection::ProcessSyncFile

Source/Runtime/NetworkFileSystem/Private/NetworkFileServerConnection.h, строка 154 · prototype

```
bool FNetworkFileServerClientConnection::ProcessSyncFile(FArchive & In,FArchive & Out)
```

[Разбор связанной реализации](symbols-1496.md#sym-1495157)

Комментарий исходника

```
Processes a heartbeat message.

@param In -
@param Out -
```

<a id="sym-1495188"></a>

## FNetworkFileServerClientConnection::SendPayload

Source/Runtime/NetworkFileSystem/Private/NetworkFileServerConnection.h, строка 157 · prototype

```
bool FNetworkFileServerClientConnection::SendPayload(TArray<uint8> & Out)
```

Явное объявление · строки 157–157

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1495189"></a>

## FNetworkFileServerClientConnection::FileModifiedCallback

Source/Runtime/NetworkFileSystem/Private/NetworkFileServerConnection.h, строка 165 · prototype

```
void FNetworkFileServerClientConnection::FileModifiedCallback(const FString & Filename)
```

[Разбор связанной реализации](symbols-1496.md#sym-1495154)

Комментарий исходника

```
When a file is modified this callback is triggered
 cleans up any cached information about the file and notifies client

@param Filename of the file which has been modified
```

<a id="sym-1495190"></a>

## FNetworkFileServerClientConnection::Exec_Runtime

Source/Runtime/NetworkFileSystem/Private/NetworkFileServerConnection.h, строка 168 · prototype

```
bool FNetworkFileServerClientConnection::Exec_Runtime(class UWorld * InWorld,const TCHAR * Cmd,FOutputDevice & Ar)
```

[Разбор связанной реализации](symbols-1496.md#sym-1495159)

<a id="sym-1495191"></a>

## FNetworkFileServerClientConnection::FixupSandboxPathForClient

Source/Runtime/NetworkFileSystem/Private/NetworkFileServerConnection.h, строка 178 · prototype

```
FString FNetworkFileServerClientConnection::FixupSandboxPathForClient(const FString & Filename)
```

[Разбор связанной реализации](symbols-1496.md#sym-1495130)

Комментарий исходника

```
Convert a path to a sandbox path and translate so the client can understand it 

@param Filename to convert
@param bLowerCaseFiles conver the file name to all lower case
@return Resulting fixed up path
```

<a id="sym-1495192"></a>

## FNetworkFileServerClientConnection::FixupSandboxPathsForClient

Source/Runtime/NetworkFileSystem/Private/NetworkFileServerConnection.h, строка 187 · prototype

```
TMap<FString,FDateTime> FNetworkFileServerClientConnection::FixupSandboxPathsForClient(const TMap<FString,FDateTime> & SandboxPaths)
```

[Разбор связанной реализации](symbols-1496.md#sym-1495129)

Комментарий исходника

```
Convert a path to a sandbox path and translate so the client can understand it

@param Filename to convert
@param bLowerCaseFiles conver the file name to all lower case
@return Resulting fixed up path
```

<a id="sym-1495193"></a>

## DECLARE_LOG_CATEGORY_EXTERN

Source/Runtime/NetworkFileSystem/Private/NetworkFileSystemLog.h, строка 7 · prototype

```
DECLARE_LOG_CATEGORY_EXTERN(LogFileServer,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-328)

<a id="sym-1495194"></a>

## DEFINE_LOG_CATEGORY

Source/Runtime/NetworkFileSystem/Private/NetworkFileSystemModule.cpp, строка 13 · prototype

```
DEFINE_LOG_CATEGORY(LogFileServer)
```

[Одноимённые определения макроса](macros.md#macro-422)

<a id="sym-1495195"></a>

## FNetworkFileSystemModule::CreateNetworkFileServer

Source/Runtime/NetworkFileSystem/Private/NetworkFileSystemModule.cpp, строка 26 · function

```
INetworkFileServer * FNetworkFileSystemModule::CreateNetworkFileServer(bool bLoadTargetPlatforms,int32 Port,FNetworkFileDelegateContainer NetworkFileDelegateContainer,const ENetworkFileServerProtocol Protocol) const
```

AST · строки 26–35

```
28 Объявляет — FNetworkFileServerOptions FileServerOptions;
29 Записывает в FileServerOptions.Protocol значение Protocol
30 Записывает в FileServerOptions.Port значение Port
31 Записывает в FileServerOptions.Delegates значение MoveTemp(NetworkFileDelegateContainer)
32 Записывает в FileServerOptions.bRestrictPackageAssetsToSandbox значение false
34 Возвращает CreateNetworkFileServer(MoveTemp(FileServerOptions), bLoadTargetPlatforms)
```

<a id="sym-1495196"></a>

## FNetworkFileSystemModule::CreateNetworkFileServer

Source/Runtime/NetworkFileSystem/Private/NetworkFileSystemModule.cpp, строка 37 · function

```
INetworkFileServer * FNetworkFileSystemModule::CreateNetworkFileServer(FNetworkFileServerOptions FileServerOptions,bool bLoadTargetPlatforms) const
```

AST · строки 37–90

```
39 Если (bLoadTargetPlatforms)
41   Объявляет — ITargetPlatformManagerModule& TPM = GetTargetPlatformManagerRef();
44   Объявляет — FString Platforms;
45   Если (FParse::Value(FCommandLine::Get(), TEXT("TARGETPLATFORM="), Platforms))
47     Записывает в FileServerOptions.TargetPlatforms значение TPM.GetActiveTargetPlatforms()
49   Иначе
51     Записывает в FileServerOptions.TargetPlatforms значение TPM.GetTargetPlatforms()
55 Выбор ветви — switch (FileServerOptions.Protocol)
57   Ветка NFSP_Tcp
58   Ветка NFSP_Platform
59     Объявляет — UE::Cook::FCookOnTheFlyNetworkServerOptions CookOnTheFlyServerOptions;
60     Если (FileServerOptions.Protocol == NFSP_Tcp)
62       Записывает в CookOnTheFlyServerOptions.Protocol значение UE::Cook::ECookOnTheFlyNetworkServerProtocol::Tcp
64     Иначе
66       Записывает в CookOnTheFlyServerOptions.Protocol значение UE::Cook::ECookOnTheFlyNetworkServerProtocol::Platform
68     Записывает в CookOnTheFlyServerOptions.TargetPlatforms значение FileServerOptions.TargetPlatforms
69     Записывает в CookOnTheFlyServerOptions.Port значение FileServerOptions.Port
70     Объявляет — UE::Cook::ICookOnTheFlyNetworkServerModule& CookOnTheFlyNetworkServerModule = FModuleManager::LoadModuleChecked<UE::Cook::ICookOnTheFlyNetworkServerModule>(TEXT("CookOnTheFlyNetServer"));
71     Объявляет — TSharedPtr<UE::Cook::ICookOnTheFlyNetworkServer> CookOnTheFlyNetworkServer = CookOnTheFlyNetworkServerModule.CreateServer(CookOnTheFlyServerOptions);
72     Если (!CookOnTheFlyNetworkServer)
74       Возвращает nullptr
76     Вызывает UE_LOGF(LogFileServer, Display, "Unreal Network File Server starting up...")
77     Если (CookOnTheFlyNetworkServer->Start())
79       Объявляет — TArray<TSharedPtr<FInternetAddr>> ListenAddresses;
80       Если (CookOnTheFlyNetworkServer->GetAddressList(ListenAddresses))
82         Вызывает UE_LOGF(LogFileServer, Display, "Unreal Network File Server is ready for client connections on %ls!", *ListenAddresses[0]->ToString(true))
84       Возвращает new FNetworkFileServer(MoveTemp(FileServerOptions), CookOnTheFlyNetworkServer.ToSharedRef())
86     Выходит из ближайшего цикла или switch — break;
89 Возвращает nullptr
```

<a id="sym-1495197"></a>

## FNetworkFileSystemModule::CreateNetworkFileServer

Source/Runtime/NetworkFileSystem/Private/NetworkFileSystemModule.cpp, строка 92 · function

```
INetworkFileServer * FNetworkFileSystemModule::CreateNetworkFileServer(TSharedRef<UE::Cook::ICookOnTheFlyNetworkServer> CookOnTheFlyNetworkServer,FNetworkFileDelegateContainer Delegates) const
```

AST · строки 92–108

```
94 Объявляет — FNetworkFileServerOptions FileServerOptions;
95 Записывает в FileServerOptions.Delegates значение MoveTemp(Delegates)
96 Записывает в FileServerOptions.bRestrictPackageAssetsToSandbox значение true
97 Объявляет — ITargetPlatformManagerModule& TPM = GetTargetPlatformManagerRef();
98 Объявляет — FString Platforms;
99 Если (FParse::Value(FCommandLine::Get(), TEXT("TARGETPLATFORM="), Platforms))
101   Записывает в FileServerOptions.TargetPlatforms значение TPM.GetActiveTargetPlatforms()
103 Иначе
105   Записывает в FileServerOptions.TargetPlatforms значение TPM.GetTargetPlatforms()
107 Возвращает new FNetworkFileServer(MoveTemp(FileServerOptions), CookOnTheFlyNetworkServer)
```

<a id="sym-1495198"></a>

## IMPLEMENT_MODULE

Source/Runtime/NetworkFileSystem/Private/NetworkFileSystemModule.cpp, строка 112 · prototype

```
IMPLEMENT_MODULE(FNetworkFileSystemModule,NetworkFileSystem)
```

[Одноимённые определения макроса](macros.md#macro-656)

<a id="sym-1495199"></a>

## INetworkFileServer::IsItReadyToAcceptConnections

Source/Runtime/NetworkFileSystem/Public/INetworkFileServer.h, строка 21 · prototype

```
bool INetworkFileServer::IsItReadyToAcceptConnections(void) const
```

Явное объявление · строки 21–21

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1495200"></a>

## INetworkFileServer::GetAddressList

Source/Runtime/NetworkFileSystem/Public/INetworkFileServer.h, строка 30 · prototype

```
bool INetworkFileServer::GetAddressList(TArray<TSharedPtr<FInternetAddr>> & OutAddresses) const
```

Явное объявление · строки 30–30

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1495201"></a>

## INetworkFileServer::GetSupportedProtocol

Source/Runtime/NetworkFileSystem/Public/INetworkFileServer.h, строка 40 · prototype

```
FString INetworkFileServer::GetSupportedProtocol() const
```

Явное объявление · строки 40–40

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1495202"></a>

## INetworkFileServer::NumConnections

Source/Runtime/NetworkFileSystem/Public/INetworkFileServer.h, строка 47 · prototype

```
int32 INetworkFileServer::NumConnections(void) const
```

Явное объявление · строки 47–47

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1495203"></a>

## INetworkFileServer::Shutdown

Source/Runtime/NetworkFileSystem/Public/INetworkFileServer.h, строка 52 · prototype

```
void INetworkFileServer::Shutdown(void)
```

Явное объявление · строки 52–52

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1495204"></a>

## INetworkFileServer::~INetworkFileServer

Source/Runtime/NetworkFileSystem/Public/INetworkFileServer.h, строка 59 · prototype

```
INetworkFileServer::~INetworkFileServer(void)
```

Явное объявление · строки 59–59

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1495205"></a>

## DECLARE_DELEGATE_ThreeParams

Source/Runtime/NetworkFileSystem/Public/INetworkFileSystemModule.h, строка 21 · prototype

```
DECLARE_DELEGATE_ThreeParams(FFileRequestDelegate,FString &,const FString &,TArray<FString> &)
```

Явное объявление · строки 21–21

```
Объявляет одноадресный делегат. Аргументы объявления — (FFileRequestDelegate,FString &,const FString &,TArray<FString> &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:66  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void(Param1Type, Param2Type, Param3Type))
```

<a id="sym-1495206"></a>

## DECLARE_DELEGATE_OneParam

Source/Runtime/NetworkFileSystem/Public/INetworkFileSystemModule.h, строка 26 · prototype

```
DECLARE_DELEGATE_OneParam(FRecompileShadersDelegate,const FShaderRecompileData &)
```

Явное объявление · строки 26–26

```
Объявляет одноадресный делегат. Аргументы объявления — (FRecompileShadersDelegate,const FShaderRecompileData &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:48  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-1495207"></a>

## DECLARE_DELEGATE_RetVal

Source/Runtime/NetworkFileSystem/Public/INetworkFileSystemModule.h, строка 31 · prototype

```
DECLARE_DELEGATE_RetVal(FString,FSandboxPathDelegate)
```

Явное объявление · строки 31–31

```
Объявляет одноадресный делегат. Аргументы объявления — (FString,FSandboxPathDelegate). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:41  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, ReturnValueType())
```

<a id="sym-1495208"></a>

## DECLARE_MULTICAST_DELEGATE_OneParam

Source/Runtime/NetworkFileSystem/Public/INetworkFileSystemModule.h, строка 36 · prototype

```
DECLARE_MULTICAST_DELEGATE_OneParam(FOnFileModifiedDelegate,const FString &)
```

Явное объявление · строки 36–36

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnFileModifiedDelegate,const FString &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:49  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-1495209"></a>

## DECLARE_DELEGATE_RetVal_TwoParams

Source/Runtime/NetworkFileSystem/Public/INetworkFileSystemModule.h, строка 46 · prototype

```
DECLARE_DELEGATE_RetVal_TwoParams(bool,FNewConnectionDelegate,const FString &,const FString &)
```

Явное объявление · строки 46–46

```
Объявляет одноадресный делегат. Аргументы объявления — (bool,FNewConnectionDelegate,const FString &,const FString &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:63  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, ReturnValueType(Param1Type, Param2Type))
```

<a id="sym-1495210"></a>

## FNetworkFileDelegateContainer::FNetworkFileDelegateContainer

Source/Runtime/NetworkFileSystem/Public/INetworkFileSystemModule.h, строка 53 · function

```
FNetworkFileDelegateContainer::FNetworkFileDelegateContainer()
```

AST · строки 53–59

```
53 Инициализирует — : NewConnectionDelegate(nullptr), SandboxPathOverrideDelegate(nullptr), FileRequestDelegate(nullptr), RecompileShadersDelegate(nullptr), OnFileModifiedCallback(nullptr)
59 Пустое тело функции.
```

<a id="sym-1495211"></a>

## INetworkFileSystemModule::CreateNetworkFileServer

Source/Runtime/NetworkFileSystem/Public/INetworkFileSystemModule.h, строка 119 · prototype

```
INetworkFileServer * INetworkFileSystemModule::CreateNetworkFileServer(bool bLoadTargetPlatforms,int32 Port=-1,FNetworkFileDelegateContainer InNetworkFileDelegateContainer=FNetworkFileDelegateContainer (),const ENetworkFileServerProtocol Protocol=NFSP_Tcp) const
```

Явное объявление · строки 119–119

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1495212"></a>

## INetworkFileSystemModule::CreateNetworkFileServer

Source/Runtime/NetworkFileSystem/Public/INetworkFileSystemModule.h, строка 129 · prototype

```
INetworkFileServer * INetworkFileSystemModule::CreateNetworkFileServer(FNetworkFileServerOptions FileServerOptions,bool bLoadTargetPlatforms) const
```

Явное объявление · строки 129–129

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1495213"></a>

## INetworkFileSystemModule::CreateNetworkFileServer

Source/Runtime/NetworkFileSystem/Public/INetworkFileSystemModule.h, строка 139 · function

```
INetworkFileServer * INetworkFileSystemModule::CreateNetworkFileServer(TSharedRef<UE::Cook::ICookOnTheFlyNetworkServer> CookOnTheFlyNetworkServer,FNetworkFileDelegateContainer Delegates) const
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 139–142

```
141 Возвращает nullptr
```

<a id="sym-1495214"></a>

## INetworkFileSystemModule::~INetworkFileSystemModule

Source/Runtime/NetworkFileSystem/Public/INetworkFileSystemModule.h, строка 149 · prototype

```
INetworkFileSystemModule::~INetworkFileSystemModule()
```

Явное объявление · строки 149–149

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1495215"></a>

## DEFINE_LOG_CATEGORY_STATIC

Source/Runtime/NetworkReplayStreaming/HttpNetworkReplayStreaming/Private/HttpNetworkReplayStreaming.cpp, строка 23 · prototype

```
DEFINE_LOG_CATEGORY_STATIC(LogHttpReplay,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-424)

<a id="sym-1495216"></a>

## GetUserStringFromUserIndex

Source/Runtime/NetworkReplayStreaming/HttpNetworkReplayStreaming/Private/HttpNetworkReplayStreaming.cpp, строка 36 · function

```
const FString GetUserStringFromUserIndex(const int32 UserIndex)
```

AST · строки 36–53

```
38 Если (UserIndex != INDEX_NONE)
40   Если (UWorld* World = GWorld.GetReference())
42     Если (GEngine != nullptr)
44       Если (ULocalPlayer* LocalPlayer = GEngine->GetLocalPlayerFromControllerId(World, UserIndex))
46         Возвращает LocalPlayer->GetPreferredUniqueNetId().ToString()
52 Возвращает FString()
```

<a id="sym-1495217"></a>

## FNetworkReplayListItem::FNetworkReplayListItem

Source/Runtime/NetworkReplayStreaming/HttpNetworkReplayStreaming/Private/HttpNetworkReplayStreaming.cpp, строка 58 · function

```
FNetworkReplayListItem::FNetworkReplayListItem()
```

AST · строки 58–58

```
58 Инициализирует — : SizeInBytes( 0 ), DemoTimeInMs( 0 ), NumViewers( 0 ), bIsLive( false ), Changelist( 0 ), bShouldKeep( false )
58 Пустое тело функции.
```

<a id="sym-1495218"></a>

## FNetworkReplayListItem::~FNetworkReplayListItem

Source/Runtime/NetworkReplayStreaming/HttpNetworkReplayStreaming/Private/HttpNetworkReplayStreaming.cpp, строка 59 · function

```
FNetworkReplayListItem::~FNetworkReplayListItem()
```

AST · строки 59–59

```
59 Пустое тело функции.
```

<a id="sym-1495219"></a>

## FNetworkReplayList::FNetworkReplayList

Source/Runtime/NetworkReplayStreaming/HttpNetworkReplayStreaming/Private/HttpNetworkReplayStreaming.cpp, строка 90 · function

```
FNetworkReplayList::FNetworkReplayList()
```

AST · строки 90–91

```
91 Пустое тело функции.
```

<a id="sym-1495220"></a>

## FNetworkReplayList::~FNetworkReplayList

Source/Runtime/NetworkReplayStreaming/HttpNetworkReplayStreaming/Private/HttpNetworkReplayStreaming.cpp, строка 92 · function

```
FNetworkReplayList::~FNetworkReplayList()
```

AST · строки 92–92

```
92 Пустое тело функции.
```

<a id="sym-1495221"></a>

## FNetworkReplayUserList::FNetworkReplayUserList

Source/Runtime/NetworkReplayStreaming/HttpNetworkReplayStreaming/Private/HttpNetworkReplayStreaming.cpp, строка 105 · function

```
FNetworkReplayUserList::FNetworkReplayUserList()
```

AST · строки 105–107

```
106 Пустое тело функции.
```

<a id="sym-1495222"></a>

## FNetworkReplayUserList::~FNetworkReplayUserList

Source/Runtime/NetworkReplayStreaming/HttpNetworkReplayStreaming/Private/HttpNetworkReplayStreaming.cpp, строка 108 · function

```
FNetworkReplayUserList::~FNetworkReplayUserList()
```

AST · строки 108–110

```
109 Пустое тело функции.
```

<a id="sym-1495223"></a>

## FNetworkReplayStartUploadingResponse::FNetworkReplayStartUploadingResponse

Source/Runtime/NetworkReplayStreaming/HttpNetworkReplayStreaming/Private/HttpNetworkReplayStreaming.cpp, строка 123 · function

```
FNetworkReplayStartUploadingResponse::FNetworkReplayStartUploadingResponse()
```

AST · строки 123–124

```
124 Пустое тело функции.
```

<a id="sym-1495224"></a>

## FNetworkReplayStartUploadingResponse::~FNetworkReplayStartUploadingResponse

Source/Runtime/NetworkReplayStreaming/HttpNetworkReplayStreaming/Private/HttpNetworkReplayStreaming.cpp, строка 125 · function

```
FNetworkReplayStartUploadingResponse::~FNetworkReplayStartUploadingResponse()
```

AST · строки 125–125

```
125 Пустое тело функции.
```

<a id="sym-1495225"></a>

## FNetworkReplayStartDownloadingResponse::FNetworkReplayStartDownloadingResponse

Source/Runtime/NetworkReplayStreaming/HttpNetworkReplayStreaming/Private/HttpNetworkReplayStreaming.cpp, строка 138 · function

```
FNetworkReplayStartDownloadingResponse::FNetworkReplayStartDownloadingResponse()
```

AST · строки 138–139

```
139 Пустое тело функции.
```

<a id="sym-1495226"></a>

## FNetworkReplayStartDownloadingResponse::~FNetworkReplayStartDownloadingResponse

Source/Runtime/NetworkReplayStreaming/HttpNetworkReplayStreaming/Private/HttpNetworkReplayStreaming.cpp, строка 140 · function

```
FNetworkReplayStartDownloadingResponse::~FNetworkReplayStartDownloadingResponse()
```

AST · строки 140–140

```
140 Пустое тело функции.
```

<a id="sym-1495227"></a>

## FHttpStreamFArchive::Serialize

Source/Runtime/NetworkReplayStreaming/HttpNetworkReplayStreaming/Private/HttpNetworkReplayStreaming.cpp, строка 158 · function

```
void FHttpStreamFArchive::Serialize(void * V,int64 Length)
```

AST · строки 158–188

```
160 Если (IsLoading())
162   Если ((Pos + Length) > Buffer.Num())
164     Вызывает SetError()
165     Завершает вызов без значения
168   Вызывает FMemory::Memcpy(V, Buffer.GetData() + Pos, Length)
170   Обновляет Pos операцией += с IntCastChecked<int32>(Length)
172 Иначе
174   Вызывает check(Pos <= Buffer.Num())
176   Объявляет — const int32 LocalLength = IntCastChecked<int32>(Length);
177   Объявляет — const int32 SpaceNeeded = LocalLength - (Buffer.Num() - Pos);
179   Если (SpaceNeeded > 0)
181     Вызывает Buffer.AddZeroed(SpaceNeeded)
184   Вызывает FMemory::Memcpy(Buffer.GetData() + Pos, V, LocalLength)
186   Обновляет Pos операцией += с LocalLength
```

<a id="sym-1495228"></a>

## FHttpStreamFArchive::Tell

Source/Runtime/NetworkReplayStreaming/HttpNetworkReplayStreaming/Private/HttpNetworkReplayStreaming.cpp, строка 190 · function

```
int64 FHttpStreamFArchive::Tell()
```

AST · строки 190–193

```
192 Возвращает Pos
```

<a id="sym-1495229"></a>

## FHttpStreamFArchive::TotalSize

Source/Runtime/NetworkReplayStreaming/HttpNetworkReplayStreaming/Private/HttpNetworkReplayStreaming.cpp, строка 195 · function

```
int64 FHttpStreamFArchive::TotalSize()
```

Возвращает результат Buffer.Num без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 195–198

```
197 Возвращает Buffer.Num()
```

<a id="sym-1495230"></a>

## FHttpStreamFArchive::Seek

Source/Runtime/NetworkReplayStreaming/HttpNetworkReplayStreaming/Private/HttpNetworkReplayStreaming.cpp, строка 200 · function

```
void FHttpStreamFArchive::Seek(int64 InPos)
```

AST с фрагментами · строки 200–204

```
202 Вызывает ensureMsgf( InPos >= 0 && InPos <= Buffer.Num(), TEXT("FHttpStreamFArchive::Seek invalid InPos %" INT64_FMT " Buffer Length %i"), InPos, Buffer.Num() )
203 Записывает в Pos значение FMath::Clamp( static_cast<int32>(InPos), 0, Buffer.Num() )
```

<a id="sym-1495231"></a>

## FHttpStreamFArchive::AtEnd

Source/Runtime/NetworkReplayStreaming/HttpNetworkReplayStreaming/Private/HttpNetworkReplayStreaming.cpp, строка 206 · function

```
bool FHttpStreamFArchive::AtEnd()
```

AST · строки 206–209

```
208 Возвращает Pos >= Buffer.Num() && bAtEndOfReplay
```

<a id="sym-1495232"></a>

## FHttpNetworkReplayStreamer::FHttpNetworkReplayStreamer

Source/Runtime/NetworkReplayStreaming/HttpNetworkReplayStreaming/Private/HttpNetworkReplayStreaming.cpp, строка 211 · function

```
FHttpNetworkReplayStreamer::FHttpNetworkReplayStreamer()
```

AST · строки 211–232

```
211 Инициализирует — : StreamChunkIndex( 0 ), LastChunkTime( 0 ), LastRefreshViewerTime( 0 ), LastRefreshCheckpointTime( 0 ), StreamerState(EReplayStreamerState::Idle), bStopStreamingCalled( false ), bStreamIsLive( false ), NumTotalStreamChunks( 0 ), TotalDemoTimeInMS( 0 ), StreamTimeRangeStart( 0 ), StreamTimeRangeEnd( 0 ), HighPriorityEndTime( 0 ), DownloadCheckpointIndex( -1 ), DeltaDownloadCheckpointIndex( -1 ), LastGotoTimeInMS( -1 ), TotalUploadBytes( 0 ), RefreshViewerFails( 0 )
231 Вызывает GConfig->GetString( TEXT( "HttpNetworkReplayStreaming" ), TEXT( "ServerURL" ), ServerURL, GEngineIni )
```

<a id="sym-1495233"></a>

## FHttpNetworkReplayStreamer::GetRecordingMetadata

Source/Runtime/NetworkReplayStreaming/HttpNetworkReplayStreaming/Private/HttpNetworkReplayStreaming.cpp, строка 234 · function

```
FString FHttpNetworkReplayStreamer::GetRecordingMetadata() const
```

AST · строки 234–239

```
236 Объявляет — FString MetaString;
237 Вызывает FParse::Value( FCommandLine::Get(), TEXT( "ReplayMeta=" ), MetaString )
238 Возвращает MetaString
```

<a id="sym-1495234"></a>

## FHttpNetworkReplayStreamer::StartStreaming

Source/Runtime/NetworkReplayStreaming/HttpNetworkReplayStreaming/Private/HttpNetworkReplayStreaming.cpp, строка 241 · function

```
void FHttpNetworkReplayStreamer::StartStreaming(const FStartStreamingParameters & Params,const FStartStreamingCallback & Delegate)
```

AST · строки 241–391

```
243 Объявляет — FStartStreamingResult StreamingResult;
244 Записывает в StreamingResult.bRecording значение Params.bRecord
246 Если ( !SessionName.IsEmpty() )
248   Вызывает UE_LOGF( LogHttpReplay, Warning, "FHttpNetworkReplayStreamer::StartStreaming. SessionName already set." )
249   Вызывает Delegate.ExecuteIfBound(StreamingResult)
250   Завершает вызов без значения
253 Если ( IsStreaming() )
255   Вызывает UE_LOGF( LogHttpReplay, Warning, "FHttpNetworkReplayStreamer::StartStreaming. IsStreaming == true." )
256   Вызывает Delegate.ExecuteIfBound(StreamingResult)
257   Завершает вызов без значения
260 Если ( ServerURL.IsEmpty() )
262   Вызывает UE_LOGF( LogHttpReplay, Warning, "FHttpNetworkReplayStreamer::StartStreaming. ServerURL is empty, aborting." )
263   Вызывает Delegate.ExecuteIfBound(StreamingResult)
264   Завершает вызов без значения
267 Если ( IsHttpRequestInFlight() )
269   Вызывает UE_LOGF( LogHttpReplay, Warning, "FHttpNetworkReplayStreamer::StartStreaming. IsHttpRequestInFlight == true." )
270   Вызывает Delegate.ExecuteIfBound(StreamingResult)
271   Завершает вызов без значения
274 Записывает в ReplayVersion значение Params.ReplayVersion
277 Записывает в StartStreamingDelegate значение Delegate
280 Вызывает StreamArchive.SetIsLoading(!Params.bRecord)
281 Вызывает StreamArchive.SetIsSaving(Params.bRecord)
282 Записывает в StreamArchive.bAtEndOfReplay значение false
284 Вызывает HeaderArchive.SetIsLoading(!Params.bRecord)
285 Вызывает HeaderArchive.SetIsSaving(Params.bRecord)
287 Вызывает CheckpointArchive.SetIsLoading(!Params.bRecord)
288 Вызывает CheckpointArchive.SetIsSaving(Params.bRecord)
290 Записывает в TotalDemoTimeInMS значение 0
292 Записывает в StreamTimeRangeStart значение 0
293 Записывает в StreamTimeRangeEnd значение 0
295 Вызывает EventGroupSet.Empty()
298 Объявляет — TSharedRef<IHttpRequest, ESPMode::ThreadSafe> HttpRequest = FHttpModule::Get().CreateRequest();
300 Записывает в StreamChunkIndex значение 0
302 Записывает в TotalUploadBytes значение 0
304 Записывает в RefreshViewerFails значение 0
306 Если ( !Params.bRecord )
309   Записывает в StreamerState значение EReplayStreamerState::Playback
311   Записывает в SessionName значение Params.CustomName
313   Объявляет — FString UserName;
315   Если (Params.UserIndices.Num() == 1)
317     Записывает в UserName значение GetUserStringFromUserIndex(Params.UserIndices[0])
321   Объявляет — const FString URL = FString::Printf( TEXT( "%sreplay/%s/startDownloading?user=%s" ), *ServerURL, *SessionName, *UserName );
323   Вызывает UE_LOGF( LogHttpReplay, Log, "FHttpNetworkReplayStreamer::StartStreaming. URL: %ls", *URL )
325   Вызывает HttpRequest->SetURL( URL )
326   Вызывает HttpRequest->SetVerb( TEXT( "POST" ) )
328   Вызывает HttpRequest->OnProcessRequestComplete().BindRaw( this, &FHttpNetworkReplayStreamer::HttpStartDownloadingFinished )
331   Вызывает AddRequestToQueue( EQueuedHttpRequestType::StartDownloading, HttpRequest )
334   Вызывает DownloadHeader(FDownloadHeaderCallback())
337   Вызывает EnumerateCheckpoints()
339 Иначе
342   Записывает в StreamerState значение EReplayStreamerState::Recording
344   Вызывает SessionName.Empty()
346   Объявляет — FString URL;
348   Если ( !Params.CustomName.IsEmpty() )
350     Объявляет — const FString SessionIDOverride = Params.CustomName.ToLower();
352     Записывает в URL значение FString::Printf( TEXT( "%sreplay/%s?app=%s&version=%u&cl=%u&friendlyName=%s" ), *ServerURL, *SessionIDOverride, *ReplayVersion.AppString, ReplayVersion.NetworkVersion, ReplayVersion.Changelist, *FGenericPlatformHttp::UrlEncode( Params.FriendlyName ) )
354   Иначе
356     Записывает в URL значение FString::Printf( TEXT( "%sreplay?app=%s&version=%u&cl=%u&friendlyName=%s" ), *ServerURL, *ReplayVersion.AppString, ReplayVersion.NetworkVersion, ReplayVersion.Changelist, *FGenericPlatformHttp::UrlEncode( Params.FriendlyName ) )
359   Объявляет — FString MetaString = GetRecordingMetadata();
360   Если ( !MetaString.IsEmpty() )
362     Обновляет URL операцией += с FString::Printf( TEXT( "&meta=%s" ), *FGenericPlatformHttp::UrlEncode( MetaString ) )
366   Вызывает HttpRequest->SetURL( URL )
368   Вызывает HttpRequest->SetVerb( TEXT( "POST" ) )
370   Вызывает HttpRequest->OnProcessRequestComplete().BindRaw( this, &FHttpNetworkReplayStreamer::HttpStartUploadingFinished )
372   Вызывает HttpRequest->SetHeader( TEXT( "Content-Type" ), TEXT( "application/json" ) )
374   Если (Params.UserIndices.Num() > 0)
376     Объявляет — FNetworkReplayUserList UserList;
378     Перебор — for (int32 UserIdx : Params.UserIndices)
380       Вызывает UserList.Users.Add(GetUserStringFromUserIndex(UserIdx))
383     Вызывает HttpRequest->SetContentAsString( UserList.ToJson() )
386   Вызывает AddRequestToQueue( EQueuedHttpRequestType::StartUploading, HttpRequest, 3, 2.0f )
389   Вызывает RefreshHeader()
```

<a id="sym-1495235"></a>

## FHttpNetworkReplayStreamer::RefreshHeader

Source/Runtime/NetworkReplayStreaming/HttpNetworkReplayStreaming/Private/HttpNetworkReplayStreaming.cpp, строка 393 · function

```
void FHttpNetworkReplayStreamer::RefreshHeader()
```

Передаёт управление AddRequestToQueue с аргументами EQueuedHttpRequestType::UploadHeader, nullptr. Сам вызов записан как отдельная инструкция.

AST · строки 393–396

```
395 Вызывает AddRequestToQueue(EQueuedHttpRequestType::UploadHeader, nullptr)
```

<a id="sym-1495236"></a>

## FHttpNetworkReplayStreamer::AddRequestToQueue

Source/Runtime/NetworkReplayStreaming/HttpNetworkReplayStreaming/Private/HttpNetworkReplayStreaming.cpp, строка 398 · function

```
void FHttpNetworkReplayStreamer::AddRequestToQueue(const EQueuedHttpRequestType::Type Type,TSharedPtr<class IHttpRequest,ESPMode::ThreadSafe> Request,const int32 InMaxRetries,const float InRetryDelay)
```

AST · строки 398–403

```
400 Вызывает UE_LOGF( LogHttpReplay, Verbose, "FHttpNetworkReplayStreamer::AddRequestToQueue. Type: %ls", EQueuedHttpRequestType::ToString( Type ) )
402 Вызывает QueuedHttpRequests.Add( TSharedPtr< FQueuedHttpRequest >( new FQueuedHttpRequest( Type, Request, InMaxRetries, InRetryDelay ) ) )
```

<a id="sym-1495237"></a>

## FHttpNetworkReplayStreamer::AddCustomRequestToQueue

Source/Runtime/NetworkReplayStreaming/HttpNetworkReplayStreaming/Private/HttpNetworkReplayStreaming.cpp, строка 405 · function

```
void FHttpNetworkReplayStreamer::AddCustomRequestToQueue(TSharedPtr<FQueuedHttpRequest> Request)
```

AST · строки 405–410

```
407 Вызывает UE_LOGF( LogHttpReplay, Verbose, "FHttpNetworkReplayStreamer::AddCustomRequestToQueue. Type: %ls", EQueuedHttpRequestType::ToString( Request->Type ) )
409 Вызывает QueuedHttpRequests.Add( Request )
```

<a id="sym-1495238"></a>

## FHttpNetworkReplayStreamer::AddResponseToCache

Source/Runtime/NetworkReplayStreaming/HttpNetworkReplayStreaming/Private/HttpNetworkReplayStreaming.cpp, строка 412 · function

```
void FHttpNetworkReplayStreamer::AddResponseToCache(FHttpRequestPtr HttpRequest,FHttpResponsePtr HttpResponse)
```

AST · строки 412–429

```
414 Если ( !HttpRequest.IsValid() )
416   Завершает вызов без значения
419 Если ( !HttpResponse.IsValid() )
421   Завершает вызов без значения
425 Вызывает ResponseCache.Add( HttpRequest->GetURL(), FCachedResponse( HttpResponse, FPlatformTime::Seconds() ) )
428 Вызывает CleanupResponseCache()
```

<a id="sym-1495239"></a>

## FHttpNetworkReplayStreamer::CleanupResponseCache

Source/Runtime/NetworkReplayStreaming/HttpNetworkReplayStreaming/Private/HttpNetworkReplayStreaming.cpp, строка 431 · function

```
void FHttpNetworkReplayStreamer::CleanupResponseCache()
```

AST · строки 431–463

```
434 Цикл с условием — while ( ResponseCache.Num() )
436   Объявляет — double OldestTime = 0.0;
437   Объявляет — FString OldestKey;
438   Объявляет — uint32 TotalSize = 0;
440   Цикл — for ( auto It = ResponseCache.CreateIterator(); It; ++It )
442     Если ( OldestKey.IsEmpty() || It.Value().LastAccessTime < OldestTime )
444       Записывает в OldestTime значение It.Value().LastAccessTime
445       Записывает в OldestKey значение It.Key()
449     Обновляет TotalSize операцией += с It.Value().Response->GetContent().Num()
452   Вызывает check( !OldestKey.IsEmpty() )
454   Объявляет — const uint32 MaxCacheSize = CVarMaxCacheSize.GetValueOnGameThread();
456   Если ( TotalSize <= MaxCacheSize )
458     Выходит из ближайшего цикла или switch — break;
461   Вызывает ResponseCache.Remove( OldestKey )
```

<a id="sym-1495240"></a>

## BuildRequestErrorString

Source/Runtime/NetworkReplayStreaming/HttpNetworkReplayStreaming/Private/HttpNetworkReplayStreaming.cpp, строка 465 · function

```
FString BuildRequestErrorString(FHttpRequestPtr HttpRequest,FHttpResponsePtr HttpResponse)
```

AST · строки 465–488

```
467 Объявляет — FString ExtraInfo;
469 Если ( HttpRequest.IsValid() )
471   Обновляет ExtraInfo операцией += с FString::Printf( TEXT( "URL: %s" ), *HttpRequest->GetURL() )
472   Обновляет ExtraInfo операцией += с FString::Printf( TEXT( ", Verb: %s" ), *HttpRequest->GetVerb() )
474   Объявляет — const TArray< FString > AllHeaders = HttpRequest->GetAllHeaders();
476   Цикл — for ( int i = 0; i < AllHeaders.Num(); i++ )
478     Обновляет ExtraInfo операцией += с TEXT( ", " )
479     Обновляет ExtraInfo операцией += с AllHeaders[i]
482 Иначе
484   Записывает в ExtraInfo значение TEXT( "HttpRequest NULL." )
487 Возвращает FString::Printf( TEXT( "Response code: %d, Extra info: %s" ), HttpResponse.IsValid() ? HttpResponse->GetResponseCode() : 0, *ExtraInfo )
```

<a id="sym-1495241"></a>

## FHttpNetworkReplayStreamer::RetryRequest

Source/Runtime/NetworkReplayStreaming/HttpNetworkReplayStreaming/Private/HttpNetworkReplayStreaming.cpp, строка 490 · function

```
bool FHttpNetworkReplayStreamer::RetryRequest(TSharedPtr<FQueuedHttpRequest> Request,FHttpResponsePtr HttpResponse,const bool bIgnoreResponseCode)
```

AST · строки 490–533

```
492 Если ( !Request.IsValid() )
494   Возвращает false
497 Если ( Request->MaxRetries == 0 || Request->RetryProgress >= Request->MaxRetries )
499   Возвращает false
502 Если ( !HttpResponse.IsValid() )
504   Возвращает false
507 Если ( !bIgnoreResponseCode )
509   Если ( HttpResponse->GetResponseCode() < 500 || HttpResponse->GetResponseCode() >= 600 )
511     Возвращает false
515 Операция — Request->RetryProgress++
517 Если ( Request->RetryDelay == 0.0f )
520   Вызывает Request->Request->ProcessRequest()
522 Иначе
524   Записывает в Request->NextRetryTime значение FPlatformTime::Seconds() + Request->RetryDelay
528 Записывает в InFlightHttpRequest значение Request
530 Вызывает UE_LOGF( LogHttpReplay, Warning, "FHttpNetworkReplayStreamer::RetryRequest. Retrying: %i, %ls", Request->RetryProgress, *BuildRequestErrorString( Request->Request, HttpResponse ) )
532 Возвращает true
```

<a id="sym-1495242"></a>

## FHttpNetworkReplayStreamer::StopStreaming

Source/Runtime/NetworkReplayStreaming/HttpNetworkReplayStreaming/Private/HttpNetworkReplayStreaming.cpp, строка 535 · function

```
void FHttpNetworkReplayStreamer::StopStreaming()
```

AST · строки 535–575

```
537 Если ( StartStreamingDelegate.IsBound() )
539   Вызывает UE_LOGF( LogHttpReplay, Warning, "FHttpNetworkReplayStreamer::StopStreaming. Called while existing StartStreaming request wasn't finished" )
540   Вызывает CancelStreamingRequests()
541   Вызывает check( !IsStreaming() )
542   Завершает вызов без значения
545 Если ( !IsStreaming() )
547   Вызывает UE_LOGF( LogHttpReplay, Warning, "FHttpNetworkReplayStreamer::StopStreaming. Not currently streaming." )
548   Вызывает check( bStopStreamingCalled == false )
549   Завершает вызов без значения
552 Если ( bStopStreamingCalled )
554   Вызывает UE_LOGF( LogHttpReplay, Warning, "FHttpNetworkReplayStreamer::StopStreaming. Already called" )
555   Завершает вызов без значения
558 Записывает в bStopStreamingCalled значение true
560 Если ( StreamerState == EReplayStreamerState::Playback )
563   Вызывает RefreshViewer( true )
565 Иначе
565   Если ( StreamerState == EReplayStreamerState::Recording )
568     Вызывает FlushStream()
570     Вызывает StopUploading()
574 Вызывает AddRequestToQueue( EQueuedHttpRequestType::StopStreaming, nullptr )
```

<a id="sym-1495243"></a>

## FHttpNetworkReplayStreamer::UploadHeader

Source/Runtime/NetworkReplayStreaming/HttpNetworkReplayStreaming/Private/HttpNetworkReplayStreaming.cpp, строка 577 · function

```
void FHttpNetworkReplayStreamer::UploadHeader()
```

AST · строки 577–621

```
579 Вызывает check( StreamArchive.IsSaving() )
581 Если ( SessionName.IsEmpty() )
584   Вызывает UE_LOGF( LogHttpReplay, Warning, "FHttpNetworkReplayStreamer::UploadHeader. No session name!" )
585   Завершает вызов без значения
588 Если ( HeaderArchive.Buffer.Num() == 0 )
591   Вызывает UE_LOGF( LogHttpReplay, Warning, "FHttpNetworkReplayStreamer::UploadHeader. No header to upload" )
592   Завершает вызов без значения
595 Если ( !IsStreaming() )
597   Вызывает UE_LOGF(LogHttpReplay, Warning, "FHttpNetworkReplayStreamer::UploadHeader. Not currently streaming")
598   Завершает вызов без значения
602 Вызывает UE_LOGF( LogHttpReplay, Log, "FHttpNetworkReplayStreamer::UploadHeader. Header. StreamChunkIndex: %i, Size: %i", StreamChunkIndex, HeaderArchive.Buffer.Num() )
605 Объявляет — TSharedRef<IHttpRequest, ESPMode::ThreadSafe> HttpRequest = FHttpModule::Get().CreateRequest();
607 Вызывает HttpRequest->OnProcessRequestComplete().BindRaw( this, &FHttpNetworkReplayStreamer::HttpHeaderUploadFinished )
609 Вызывает HttpRequest->SetURL( FString::Printf( TEXT( "%sreplay/%s/file/replay.header?numChunks=%i&time=%i" ), *ServerURL, *SessionName, StreamChunkIndex, TotalDemoTimeInMS ) )
610 Вызывает HttpRequest->SetVerb( TEXT( "POST" ) )
611 Вызывает HttpRequest->SetHeader( TEXT( "Content-Type" ), TEXT( "application/octet-stream" ) )
612 Вызывает HttpRequest->SetContent( HeaderArchive.Buffer )
615 Вызывает HeaderArchive.Buffer.Empty()
616 Записывает в HeaderArchive.Pos значение 0
618 Вызывает AddRequestToQueue( EQueuedHttpRequestType::UploadingHeader, HttpRequest, 3, 2.0f )
620 Записывает в LastChunkTime значение FPlatformTime::Seconds()
```

<a id="sym-1495244"></a>

## FHttpNetworkReplayStreamer::CompressRequest

Source/Runtime/NetworkReplayStreaming/HttpNetworkReplayStreaming/Private/HttpNetworkReplayStreaming.cpp, строка 623 · function

```
bool FHttpNetworkReplayStreamer::CompressRequest(FHttpRequestPtr HttpRequest,const TArray<uint8> & RequestBuffer) const
```

AST · строки 623–649

```
625 Если ( SupportsCompression() )
627   Вызывает SCOPE_CYCLE_COUNTER( STAT_HttpReplay_CompressTime )
629   Объявляет — const double StartTime = FPlatformTime::Seconds();
630   Объявляет — FHttpStreamFArchive Compressed;
632   Если ( !CompressBuffer( RequestBuffer, Compressed ) )
634     Возвращает false
637   Объявляет — const double EndTime = FPlatformTime::Seconds();
639   Вызывает UE_LOGF( LogHttpReplay, VeryVerbose, "Compressed request. Original: %i, Compressed: %i, Time: %2.2f MS", StreamArchive.Buffer.Num(), Compressed.Buffer.Num(), ( EndTime - StartTime ) * 1000.0f )
641   Вызывает HttpRequest->SetContent( Compressed.Buffer )
643 Иначе
645   Вызывает HttpRequest->SetContent( RequestBuffer )
648 Возвращает true
```

<a id="sym-1495245"></a>

## FHttpNetworkReplayStreamer::FlushStream

Source/Runtime/NetworkReplayStreaming/HttpNetworkReplayStreaming/Private/HttpNetworkReplayStreaming.cpp, строка 651 · function

```
void FHttpNetworkReplayStreamer::FlushStream()
```

AST · строки 651–699

```
653 Вызывает check( StreamArchive.IsSaving() )
655 Если ( SessionName.IsEmpty() )
658   Вызывает UE_LOGF( LogHttpReplay, Warning, "FHttpNetworkReplayStreamer::FlushStream. Waiting on header upload." )
659   Завершает вызов без значения
662 Если ( StreamArchive.Buffer.Num() == 0 )
665   Завершает вызов без значения
669 Вызывает UE_LOGF( LogHttpReplay, Verbose, "FHttpNetworkReplayStreamer::FlushStream. StreamChunkIndex: %i, Size: %i", StreamChunkIndex, StreamArchive.Buffer.Num() )
672 Объявляет — TSharedRef<IHttpRequest, ESPMode::ThreadSafe> HttpRequest = FHttpModule::Get().CreateRequest();
674 Вызывает HttpRequest->OnProcessRequestComplete().BindRaw( this, &FHttpNetworkReplayStreamer::HttpUploadStreamFinished )
676 Если (!CompressRequest(HttpRequest, StreamArchive.Buffer))
678   Вызывает SetLastError(EHttpReplayResult::CompressionFailed)
679   Завершает вызов без значения
682 Обновляет TotalUploadBytes операцией += с HttpRequest->GetContentLength()
684 Вызывает HttpRequest->SetURL( FString::Printf( TEXT( "%sreplay/%s/file/stream.%i?numChunks=%i&time=%i&mTime1=%i&mTime2=%i&absSize=%llu" ), *ServerURL, *SessionName, StreamChunkIndex, StreamChunkIndex + 1, TotalDemoTimeInMS, StreamTimeRangeStart, StreamTimeRangeEnd, TotalUploadBytes ) )
685 Вызывает HttpRequest->SetVerb( TEXT( "POST" ) )
686 Вызывает HttpRequest->SetHeader( TEXT( "Content-Type" ), TEXT( "application/octet-stream" ) )
688 Вызывает StreamArchive.Buffer.Empty()
689 Записывает в StreamArchive.Pos значение 0
692 Записывает в StreamTimeRangeStart значение StreamTimeRangeEnd
694 Операция — StreamChunkIndex++
696 Вызывает AddRequestToQueue( EQueuedHttpRequestType::UploadingStream, HttpRequest, 2, 2.0f )
698 Записывает в LastChunkTime значение FPlatformTime::Seconds()
```

<a id="sym-1495246"></a>

## FHttpNetworkReplayStreamer::ConditionallyFlushStream

Source/Runtime/NetworkReplayStreaming/HttpNetworkReplayStreaming/Private/HttpNetworkReplayStreaming.cpp, строка 701 · function

```
void FHttpNetworkReplayStreamer::ConditionallyFlushStream()
```

AST · строки 701–714

```
703 Если ( IsHttpRequestInFlight() || HasPendingHttpRequests() )
705   Завершает вызов без значения
708 Объявляет — const float FLUSH_TIME_IN_SECONDS = CVarChunkUploadDelayInSeconds.GetValueOnGameThread();
710 Если ( FPlatformTime::Seconds() - LastChunkTime > FLUSH_TIME_IN_SECONDS )
712   Вызывает FlushStream()
```

<a id="sym-1495247"></a>

## FHttpNetworkReplayStreamer::StopUploading

Source/Runtime/NetworkReplayStreaming/HttpNetworkReplayStreaming/Private/HttpNetworkReplayStreaming.cpp, строка 716 · function

```
void FHttpNetworkReplayStreamer::StopUploading()
```

AST · строки 716–728

```
719 Объявляет — TSharedRef<IHttpRequest, ESPMode::ThreadSafe> HttpRequest = FHttpModule::Get().CreateRequest();
721 Вызывает HttpRequest->OnProcessRequestComplete().BindRaw( this, &FHttpNetworkReplayStreamer::HttpStopUploadingFinished )
723 Вызывает HttpRequest->SetURL( FString::Printf( TEXT( "%sreplay/%s/stopUploading?numChunks=%i&time=%i&absSize=%llu" ), *ServerURL, *SessionName, StreamChunkIndex, TotalDemoTimeInMS, TotalUploadBytes ) )
724 Вызывает HttpRequest->SetVerb( TEXT( "POST" ) )
725 Вызывает HttpRequest->SetHeader( TEXT( "Content-Type" ), TEXT( "application/octet-stream" ) )
727 Вызывает AddRequestToQueue( EQueuedHttpRequestType::StopUploading, HttpRequest, 3, 2.0f )
```

<a id="sym-1495248"></a>

## FHttpNetworkReplayStreamer::FlushCheckpoint

Source/Runtime/NetworkReplayStreaming/HttpNetworkReplayStreaming/Private/HttpNetworkReplayStreaming.cpp, строка 730 · function

```
void FHttpNetworkReplayStreamer::FlushCheckpoint(const uint32 TimeInMS)
```

AST · строки 730–743

```
732 Если ( CheckpointArchive.Buffer.Num() == 0 )
734   Вызывает UE_LOGF( LogHttpReplay, Warning, "FHttpNetworkReplayStreamer::FlushCheckpoint. Checkpoint is empty." )
735   Завершает вызов без значения
739 Вызывает FlushStream()
742 Вызывает FlushCheckpointInternal( TimeInMS )
```

<a id="sym-1495249"></a>

## FQueuedGotoFakeCheckpoint::FQueuedGotoFakeCheckpoint

Source/Runtime/NetworkReplayStreaming/HttpNetworkReplayStreaming/Private/HttpNetworkReplayStreaming.cpp, строка 745 · function

```
FQueuedGotoFakeCheckpoint::FQueuedGotoFakeCheckpoint()
```

AST · строки 745–747

```
745 Инициализирует — : FQueuedHttpRequest( EQueuedHttpRequestType::UploadingCustomEvent, nullptr )
746 Пустое тело функции.
```

<a id="sym-1495250"></a>

## FQueuedGotoFakeCheckpoint::PreProcess

Source/Runtime/NetworkReplayStreaming/HttpNetworkReplayStreaming/Private/HttpNetworkReplayStreaming.cpp, строка 749 · function

```
bool FQueuedGotoFakeCheckpoint::PreProcess(FHttpNetworkReplayStreamer * Streamer,const FString & ServerURL,const FString & SessionName)
```

AST · строки 749–787

```
752 Вызывает Streamer->CheckpointArchive.Buffer.Empty()
753 Записывает в Streamer->CheckpointArchive.Pos значение 0
755 Если (!Streamer->IsDataAvailableForTimeRange(0, IntCastChecked<uint32>(Streamer->LastGotoTimeInMS)))
758   Вызывает Streamer->StreamArchive.Buffer.Empty()
761   Записывает в Streamer->StreamTimeRangeStart значение 0
762   Записывает в Streamer->StreamTimeRangeEnd значение 0
765   Записывает в Streamer->StreamChunkIndex значение 0
768 Записывает в Streamer->StreamArchive.Pos значение 0
769 Записывает в Streamer->StreamArchive.bAtEndOfReplay значение false
771 Объявляет — FGotoCallback& GotoCheckpointDelegate = Streamer->GotoCheckpointDelegate;
772 Если (GotoCheckpointDelegate.IsBound())
774   Объявляет — FGotoResult Result;
775   Записывает в Result.Result значение EStreamingOperationResult::Success
776   Записывает в Result.ExtraTimeMS значение Streamer->LastGotoTimeInMS
777   Записывает в Result.CheckpointInfo.CheckpointIndex значение FReplayCheckpointInfo::NO_CHECKPOINT
778   Записывает в Result.CheckpointInfo.CheckpointStartTime значение FReplayCheckpointInfo::NO_CHECKPOINT
780   Вызывает GotoCheckpointDelegate.Execute( Result )
781   Записывает в GotoCheckpointDelegate значение FGotoCallback()
784 Записывает в Streamer->LastGotoTimeInMS значение -1
786 Возвращает true
```

<a id="sym-1495251"></a>

## FHttpNetworkReplayStreamer::GotoCheckpointIndex

Source/Runtime/NetworkReplayStreaming/HttpNetworkReplayStreaming/Private/HttpNetworkReplayStreaming.cpp, строка 789 · function

```
void FHttpNetworkReplayStreamer::GotoCheckpointIndex(const int32 CheckpointIndex,const FGotoCallback & Delegate,EReplayCheckpointType CheckpointType)
```

AST · строки 789–853

```
791 Если ( !IsCheckpointTypeSupported(CheckpointType) )
793   Вызывает UE_LOGF( LogHttpReplay, Warning, "FHttpNetworkReplayStreamer::GotoCheckpointIndex. Unsupported checkpoint type." )
794   Вызывает Delegate.ExecuteIfBound(FGotoResult())
795   Завершает вызов без значения
798 Если ( GotoCheckpointDelegate.IsBound() || DownloadCheckpointIndex != -1 || DeltaDownloadCheckpointIndex != -1 )
801   Вызывает UE_LOGF( LogHttpReplay, Warning, "FHttpNetworkReplayStreamer::GotoCheckpointIndex. Busy processing another checkpoint." )
802   Вызывает Delegate.ExecuteIfBound(FGotoResult())
803   Завершает вызов без значения
806 Если ( ServerURL.IsEmpty() )
808   Вызывает UE_LOGF( LogHttpReplay, Warning, "FHttpNetworkReplayStreamer::GotoCheckpointIndex. ServerURL is empty, aborting." )
809   Вызывает Delegate.ExecuteIfBound(FGotoResult())
810   Завершает вызов без значения
813 Если ( CheckpointIndex == -1 )
815   Записывает в GotoCheckpointDelegate значение Delegate
816   Вызывает SetHighPriorityTimeRange(0, IntCastChecked<uint32>(LastGotoTimeInMS))
817   Записывает в LastChunkTime значение 0
818   Вызывает AddCustomRequestToQueue( TSharedPtr< FQueuedHttpRequest >( new FQueuedGotoFakeCheckpoint() ) )
819   Завершает вызов без значения
822 Если ( !CheckpointList.ReplayEvents.IsValidIndex( CheckpointIndex ) )
824   Вызывает UE_LOGF( LogHttpReplay, Warning, "FHttpNetworkReplayStreamer::GotoCheckpointIndex. Invalid checkpoint index." )
825   Вызывает Delegate.ExecuteIfBound(FGotoResult())
826   Завершает вызов без значения
829 Объявляет — TSharedRef<IHttpRequest, ESPMode::ThreadSafe> HttpRequest = FHttpModule::Get().CreateRequest();
832 Вызывает HttpRequest->SetVerb( TEXT( "GET" ) )
834 Если (CheckpointType == EReplayCheckpointType::Delta)
836   Записывает в DeltaDownloadCheckpointIndex значение 0
838   Вызывает HttpRequest->SetURL( FString::Printf( TEXT( "%sevent/%s" ), *ServerURL, *CheckpointList.ReplayEvents[DeltaDownloadCheckpointIndex].ID ) )
840   Вызывает HttpRequest->OnProcessRequestComplete().BindRaw( this, &FHttpNetworkReplayStreamer::HttpDownloadCheckpointDeltaFinished )
842 Иначе
844   Вызывает HttpRequest->SetURL( FString::Printf( TEXT( "%sevent/%s" ), *ServerURL, *CheckpointList.ReplayEvents[CheckpointIndex].ID ) )
846   Вызывает HttpRequest->OnProcessRequestComplete().BindRaw( this, &FHttpNetworkReplayStreamer::HttpDownloadCheckpointFinished )
849 Записывает в GotoCheckpointDelegate значение Delegate
850 Записывает в DownloadCheckpointIndex значение CheckpointIndex
852 Вызывает AddRequestToQueue( EQueuedHttpRequestType::DownloadingCheckpoint, HttpRequest )
```

<a id="sym-1495252"></a>

## FHttpNetworkReplayStreamer::SearchEvents

Source/Runtime/NetworkReplayStreaming/HttpNetworkReplayStreaming/Private/HttpNetworkReplayStreaming.cpp, строка 855 · function

```
void FHttpNetworkReplayStreamer::SearchEvents(const FString & EventGroup,const FSearchEventsCallback & Delegate)
```

AST · строки 855–884

```
857 Если ( ServerURL.IsEmpty() )
859   Вызывает UE_LOGF( LogHttpReplay, Warning, "FHttpNetworkReplayStreamer::SearchEvents. ServerURL is empty, aborting." )
860   Вызывает Delegate.Execute(FSearchEventsResult())
861   Завершает вызов без значения
864 Объявляет — TSharedRef<IHttpRequest, ESPMode::ThreadSafe> HttpRequest = FHttpModule::Get().CreateRequest();
866 Вызывает HttpRequest->SetURL(FString::Printf(TEXT("%sevent?group=%s"), *ServerURL, *EventGroup))
867 Вызывает HttpRequest->SetVerb(TEXT("GET"))
869 Объявляет — FEnumerateStreamsCallback WrappedDelegate = FEnumerateStreamsCallback::CreateLambda([Delegate](const FEnumerateStreamsResult& Result) { if (Delegate.IsBound()) { FSearchEventsResult NewResult; NewResult.Result = Result.Result; NewResult.CorruptedStreams = Result.CorruptedStreams; NewResult.FoundStreams = Result.FoundStreams; Delegate.Execute(NewResult); } });
881 Вызывает HttpRequest->OnProcessRequestComplete().BindRaw(this, &FHttpNetworkReplayStreamer::HttpEnumerateSessionsFinished, WrappedDelegate)
883 Вызывает AddRequestToQueue(EQueuedHttpRequestType::EnumeratingSessions, HttpRequest)
```

<a id="sym-1495253"></a>

## FHttpNetworkReplayStreamer::SearchEvents::__anonebcbdd540102

Source/Runtime/NetworkReplayStreaming/HttpNetworkReplayStreaming/Private/HttpNetworkReplayStreaming.cpp, строка 870 · function

```
FHttpNetworkReplayStreamer::SearchEvents::__anonebcbdd540102(const FEnumerateStreamsResult& Result)
```

Лямбда AST · строки 870–879

```
869 Захват лямбды — [Delegate]
871 Если (Delegate.IsBound())
873   Объявляет — FSearchEventsResult NewResult;
874   Записывает в NewResult.Result значение Result.Result
875   Записывает в NewResult.CorruptedStreams значение Result.CorruptedStreams
876   Записывает в NewResult.FoundStreams значение Result.FoundStreams
877   Вызывает Delegate.Execute(NewResult)
```

<a id="sym-1495254"></a>

## FHttpNetworkReplayStreamer::RequestEventData

Source/Runtime/NetworkReplayStreaming/HttpNetworkReplayStreaming/Private/HttpNetworkReplayStreaming.cpp, строка 886 · function

```
void FHttpNetworkReplayStreamer::RequestEventData(const FString & ReplayName,const FString & EventID,const int32 UserIndex,const FRequestEventDataCallback & Delegate)
```

Передаёт управление RequestEventData с аргументами ReplayName, EventID, Delegate. Сам вызов записан как отдельная инструкция.

AST · строки 886–889

```
888 Вызывает RequestEventData(ReplayName, EventID, Delegate)
```

<a id="sym-1495255"></a>

## FHttpNetworkReplayStreamer::RequestEventData

Source/Runtime/NetworkReplayStreaming/HttpNetworkReplayStreaming/Private/HttpNetworkReplayStreaming.cpp, строка 891 · function

```
void FHttpNetworkReplayStreamer::RequestEventData(const FString & ReplayName,const FString & EventID,const FRequestEventDataCallback & Delegate)
```

AST · строки 891–895

```
893 Вызывает UE_LOGF(LogHttpReplay, Verbose, "FHttpNetworkReplayStreamer::RequestEventData: Ignoring explicit ReplayName.")
894 Вызывает RequestEventData(EventID, Delegate)
```

<a id="sym-1495256"></a>

## FHttpNetworkReplayStreamer::RequestEventData

Source/Runtime/NetworkReplayStreaming/HttpNetworkReplayStreaming/Private/HttpNetworkReplayStreaming.cpp, строка 897 · function

```
void FHttpNetworkReplayStreamer::RequestEventData(const FString & EventID,const FRequestEventDataCallback & Delegate)
```

AST · строки 897–915

```
899 Если ( ServerURL.IsEmpty() )
901   Вызывает UE_LOGF( LogHttpReplay, Warning, "FHttpNetworkReplayStreamer::RequestEventData. ServerURL is empty, aborting." )
902   Вызывает Delegate.Execute(FRequestEventDataResult())
903   Завершает вызов без значения
906 Объявляет — TSharedRef<IHttpRequest, ESPMode::ThreadSafe> HttpRequest = FHttpModule::Get().CreateRequest();
909 Вызывает HttpRequest->SetURL(FString::Printf(TEXT("%sevent/%s"), *ServerURL, *EventID))
910 Вызывает HttpRequest->SetVerb(TEXT("GET"))
912 Вызывает HttpRequest->OnProcessRequestComplete().BindRaw(this, &FHttpNetworkReplayStreamer::HttpRequestEventDataFinished, Delegate)
914 Вызывает AddRequestToQueue(EQueuedHttpRequestType::RequestEventData, HttpRequest)
```

<a id="sym-1495257"></a>

## FHttpNetworkReplayStreamer::HttpRequestEventDataFinished

Source/Runtime/NetworkReplayStreaming/HttpNetworkReplayStreaming/Private/HttpNetworkReplayStreaming.cpp, строка 917 · function

```
void FHttpNetworkReplayStreamer::HttpRequestEventDataFinished(FHttpRequestPtr HttpRequest,FHttpResponsePtr HttpResponse,bool bSucceeded,FRequestEventDataCallback RequestEventDataCompleteDelegate)
```

AST · строки 917–936

```
919 Вызывает RequestFinished(StreamerState, EQueuedHttpRequestType::RequestEventData, HttpRequest)
921 Объявляет — FRequestEventDataResult Result;
922 Если (bSucceeded && HttpResponse->GetResponseCode() == EHttpResponseCodes::Ok)
924   Вызывает UE_LOGF(LogHttpReplay, Verbose, "FHttpNetworkReplayStreamer::HttpRequestEventDataFinished.")
926   Записывает в Result.ReplayEventListItem значение HttpResponse->GetContent()
927   Записывает в Result.Result значение EStreamingOperationResult::Success
929 Иначе
932   Вызывает UE_LOGF(LogHttpReplay, Error, "FHttpNetworkReplayStreamer::HttpRequestEventDataFinished. FAILED, Response code: %d", HttpResponse.IsValid() ? HttpResponse->GetResponseCode() : 0)
935 Вызывает RequestEventDataCompleteDelegate.ExecuteIfBound(Result)
```

<a id="sym-1495258"></a>

## FHttpNetworkReplayStreamer::RequestEventGroupData

Source/Runtime/NetworkReplayStreaming/HttpNetworkReplayStreaming/Private/HttpNetworkReplayStreaming.cpp, строка 938 · function

```
void FHttpNetworkReplayStreamer::RequestEventGroupData(const FString & Group,const FRequestEventGroupDataCallback & Delegate)
```

AST · строки 938–944

```
940 Вызывает UE_LOGF(LogHttpReplay, Log, "FHttpNetworkReplayStreamer::RequestEventGroupData is currently unsupported.")
941 Объявляет — FRequestEventGroupDataResult Result;
942 Записывает в Result.Result значение EStreamingOperationResult::Unsupported
943 Вызывает Delegate.Execute(Result)
```

<a id="sym-1495259"></a>

## FHttpNetworkReplayStreamer::RequestEventGroupData

Source/Runtime/NetworkReplayStreaming/HttpNetworkReplayStreaming/Private/HttpNetworkReplayStreaming.cpp, строка 946 · function

```
void FHttpNetworkReplayStreamer::RequestEventGroupData(const FString & ReplayName,const FString & Group,const FRequestEventGroupDataCallback & Delegate)
```

Передаёт управление RequestEventGroupData с аргументами Group, Delegate. Сам вызов записан как отдельная инструкция.

AST · строки 946–949

```
948 Вызывает RequestEventGroupData(Group, Delegate)
```

<a id="sym-1495260"></a>

## FHttpNetworkReplayStreamer::RequestEventGroupData

Source/Runtime/NetworkReplayStreaming/HttpNetworkReplayStreaming/Private/HttpNetworkReplayStreaming.cpp, строка 951 · function

```
void FHttpNetworkReplayStreamer::RequestEventGroupData(const FString & ReplayName,const FString & Group,const int32 UserIndex,const FRequestEventGroupDataCallback & Delegate)
```

Передаёт управление RequestEventGroupData с аргументами Group, Delegate. Сам вызов записан как отдельная инструкция.

AST · строки 951–954

```
953 Вызывает RequestEventGroupData(Group, Delegate)
```

<a id="sym-1495261"></a>

## FHttpNetworkReplayStreamer::GotoTimeInMS

Source/Runtime/NetworkReplayStreaming/HttpNetworkReplayStreaming/Private/HttpNetworkReplayStreaming.cpp, строка 956 · function

```
void FHttpNetworkReplayStreamer::GotoTimeInMS(const uint32 TimeInMS,const FGotoCallback & Delegate,EReplayCheckpointType CheckpointType)
```

AST · строки 956–1012

```
958 Если ( !IsCheckpointTypeSupported(CheckpointType) )
960   Вызывает UE_LOGF( LogHttpReplay, Log, "FHttpNetworkReplayStreamer::GotoTimeInMS. Unsupported checkpoint type." )
961   Вызывает Delegate.ExecuteIfBound( FGotoResult() )
962   Завершает вызов без значения
965 Если ( LastGotoTimeInMS != -1 || DownloadCheckpointIndex != -1 )
969   Вызывает UE_LOGF( LogHttpReplay, Log, "FHttpNetworkReplayStreamer::GotoTimeInMS. Busy processing pending requests." )
970   Вызывает Delegate.ExecuteIfBound( FGotoResult() )
971   Завершает вызов без значения
974 Если ( GotoCheckpointDelegate.IsBound() )
977   Вызывает UE_LOGF( LogHttpReplay, Warning, "FHttpNetworkReplayStreamer::GotoTimeInMS. Busy processing another checkpoint." )
978   Вызывает Delegate.ExecuteIfBound( FGotoResult() )
979   Завершает вызов без значения
982 Вызывает UE_LOGF( LogHttpReplay, Verbose, "FHttpNetworkReplayStreamer::GotoTimeInMS. TimeInMS: %i", (int)TimeInMS )
984 Вызывает check( DownloadCheckpointIndex == -1 )
985 Вызывает check( LastGotoTimeInMS == -1 )
987 Объявляет — int32 CheckpointIndex = -1;
989 Записывает в LastGotoTimeInMS значение FMath::Min( TimeInMS, TotalDemoTimeInMS )
991 Если ( CheckpointList.ReplayEvents.Num() > 0 && TimeInMS >= CheckpointList.ReplayEvents[ CheckpointList.ReplayEvents.Num() - 1 ].Time1 )
994   Записывает в CheckpointIndex значение CheckpointList.ReplayEvents.Num() - 1
996 Иначе
1001   Цикл — for ( int i = 0; i < CheckpointList.ReplayEvents.Num(); i++ )
1003     Если ( TimeInMS < CheckpointList.ReplayEvents[i].Time1 )
1005       Записывает в CheckpointIndex значение i - 1
1006       Выходит из ближайшего цикла или switch — break;
1011 Вызывает GotoCheckpointIndex(CheckpointIndex, Delegate, CheckpointType)
```

<a id="sym-1495262"></a>

## FHttpNetworkReplayStreamer::FlushCheckpointInternal

Source/Runtime/NetworkReplayStreaming/HttpNetworkReplayStreaming/Private/HttpNetworkReplayStreaming.cpp, строка 1014 · function

```
void FHttpNetworkReplayStreamer::FlushCheckpointInternal(uint32 TimeInMS)
```

AST · строки 1014–1055

```
1016 Если ( SessionName.IsEmpty() || StreamerState != EReplayStreamerState::Recording || CheckpointArchive.Buffer.Num() == 0 )
1019   Вызывает CheckpointArchive.Buffer.Empty()
1020   Записывает в CheckpointArchive.Pos значение 0
1021   Завершает вызов без значения
1024 Объявляет — double Duration = 0;
1027 Объявляет — FScopedDurationTimer Timer(Duration);
1030 Объявляет — TSharedRef<IHttpRequest, ESPMode::ThreadSafe> HttpRequest = FHttpModule::Get().CreateRequest();
1032 Вызывает HttpRequest->OnProcessRequestComplete().BindRaw(this, &FHttpNetworkReplayStreamer::HttpUploadCheckpointFinished)
1034 Вызывает HttpRequest->SetURL(FString::Printf(TEXT("%sreplay/%s/event?group=checkpoint&time1=%i&time2=%i&meta=%i&incrementSize=false"), *ServerURL, *SessionName, StreamTimeRangeEnd, StreamTimeRangeEnd, StreamChunkIndex))
1035 Вызывает HttpRequest->SetVerb(TEXT("POST"))
1036 Вызывает HttpRequest->SetHeader(TEXT("Content-Type"), TEXT("application/octet-stream"))
1038 Если (!CompressRequest(HttpRequest, CheckpointArchive.Buffer))
1040   Вызывает SetLastError(EHttpReplayResult::CompressionFailed)
1041   Завершает вызов без значения
1044 Вызывает AddRequestToQueue(EQueuedHttpRequestType::UploadingCheckpoint, HttpRequest, 2, 2.0f)
1048 Вызывает UE_LOGF(LogHttpReplay, Log, "FHttpNetworkReplayStreamer::FlushCheckpointInternal. Size: %i, StreamChunkIndex: %i, Time: %2.2f MS", CheckpointArchive.Buffer.Num(), StreamChunkIndex, Duration * 1000.0f)
1053 Вызывает CheckpointArchive.Buffer.Empty()
1054 Записывает в CheckpointArchive.Pos значение 0
```

<a id="sym-1495263"></a>

## FQueuedHttpRequestAddEvent::FQueuedHttpRequestAddEvent

Source/Runtime/NetworkReplayStreaming/HttpNetworkReplayStreaming/Private/HttpNetworkReplayStreaming.cpp, строка 1057 · function

```
FQueuedHttpRequestAddEvent::FQueuedHttpRequestAddEvent(const FString & InName,const uint32 InTimeInMS,const FString & InGroup,const FString & InMeta,const TArray<uint8> & InData,TSharedRef<class IHttpRequest,ESPMode::ThreadSafe> InHttpRequest)
```

AST · строки 1057–1067

```
1057 Инициализирует — : FQueuedHttpRequest( EQueuedHttpRequestType::UploadingCustomEvent, InHttpRequest )
1059 Вызывает Request->SetVerb( TEXT( "POST" ) )
1060 Вызывает Request->SetHeader( TEXT( "Content-Type" ), TEXT( "application/octet-stream" ) )
1061 Вызывает Request->SetContent( InData )
1063 Записывает в Name значение InName
1064 Записывает в TimeInMS значение InTimeInMS
1065 Записывает в Group значение InGroup
1066 Записывает в Meta значение InMeta
```

<a id="sym-1495264"></a>

## FQueuedHttpRequestAddEvent::PreProcess

Source/Runtime/NetworkReplayStreaming/HttpNetworkReplayStreaming/Private/HttpNetworkReplayStreaming.cpp, строка 1069 · function

```
bool FQueuedHttpRequestAddEvent::PreProcess(FHttpNetworkReplayStreamer * Streamer,const FString & ServerURL,const FString & SessionName)
```

AST · строки 1069–1093

```
1071 Если ( SessionName.IsEmpty() )
1073   Вызывает UE_LOGF( LogHttpReplay, Warning, "FQueuedHttpRequestAddEvent::PreProcess. SessionName is empty." )
1074   Возвращает false
1081 Если ( !Name.IsEmpty() )
1084   Объявляет — const FString EventName = SessionName + TEXT( "_" ) + Name;
1085   Вызывает Request->SetURL( FString::Printf( TEXT( "%sreplay/%s/event/%s?group=%s&time1=%i&time2=%i&meta=%s&incrementSize=false" ), *ServerURL, *SessionName, *EventName, *Group, TimeInMS, TimeInMS, *FGenericPlatformHttp::UrlEncode( Meta ) ) )
1087 Иначе
1089   Вызывает Request->SetURL( FString::Printf( TEXT( "%sreplay/%s/event?group=%s&time1=%i&time2=%i&meta=%s&incrementSize=false" ), *ServerURL, *SessionName, *Group, TimeInMS, TimeInMS, *FGenericPlatformHttp::UrlEncode( Meta ) ) )
1092 Возвращает true
```

<a id="sym-1495265"></a>

## FHttpNetworkReplayStreamer::AddOrUpdateEvent

Source/Runtime/NetworkReplayStreaming/HttpNetworkReplayStreaming/Private/HttpNetworkReplayStreaming.cpp, строка 1095 · function

```
void FHttpNetworkReplayStreamer::AddOrUpdateEvent(const FString & Name,const uint32 TimeInMS,const FString & Group,const FString & Meta,const TArray<uint8> & Data)
```

AST · строки 1095–1113

```
1097 Если ( StreamerState != EReplayStreamerState::Recording && StreamerState != EReplayStreamerState::Playback )
1099   Вызывает UE_LOGF( LogHttpReplay, Warning, "FHttpNetworkReplayStreamer::AddOrUpdateEvent. Not streaming." )
1100   Завершает вызов без значения
1104 Вызывает UE_LOGF( LogHttpReplay, Verbose, "FHttpNetworkReplayStreamer::AddEvent. Size: %i, StreamChunkIndex: %i", Data.Num(), StreamChunkIndex )
1107 Объявляет — TSharedRef<class IHttpRequest, ESPMode::ThreadSafe> HttpRequest = FHttpModule::Get().CreateRequest();
1109 Вызывает HttpRequest->OnProcessRequestComplete().BindRaw( this, &FHttpNetworkReplayStreamer::HttpUploadCustomEventFinished )
1112 Вызывает AddCustomRequestToQueue( TSharedPtr< FQueuedHttpRequest >( new FQueuedHttpRequestAddEvent( Name, TimeInMS, Group, Meta, Data, HttpRequest ) ) )
```

<a id="sym-1495266"></a>

## FHttpNetworkReplayStreamer::AddEvent

Source/Runtime/NetworkReplayStreaming/HttpNetworkReplayStreaming/Private/HttpNetworkReplayStreaming.cpp, строка 1115 · function

```
void FHttpNetworkReplayStreamer::AddEvent(const uint32 TimeInMS,const FString & Group,const FString & Meta,const TArray<uint8> & Data)
```

AST · строки 1115–1131

```
1117 Если (StreamerState != EReplayStreamerState::Recording && StreamerState != EReplayStreamerState::Playback)
1119   Вызывает UE_LOGF( LogHttpReplay, Warning, "FHttpNetworkReplayStreamer::AddEvent. Not streaming." )
1120   Завершает вызов без значения
1123 Если ( StreamerState == EReplayStreamerState::Recording && !EventGroupSet.Contains( Group ) )
1126   Вызывает EventGroupSet.Add( Group )
1127   Вызывает AddUserToReplay( Group )
1130 Вызывает AddOrUpdateEvent( TEXT( "" ), TimeInMS, Group, Meta, Data )
```

<a id="sym-1495267"></a>

## FHttpNetworkReplayStreamer::DownloadHeader

Source/Runtime/NetworkReplayStreaming/HttpNetworkReplayStreaming/Private/HttpNetworkReplayStreaming.cpp, строка 1133 · function

```
void FHttpNetworkReplayStreamer::DownloadHeader(const FDownloadHeaderCallback & Delegate)
```

AST · строки 1133–1144

```
1136 Объявляет — TSharedRef<IHttpRequest, ESPMode::ThreadSafe> HttpRequest = FHttpModule::Get().CreateRequest();
1138 Вызывает HttpRequest->SetURL( FString::Printf( TEXT( "%sreplay/%s/file/replay.header" ), *ServerURL, *SessionName ) )
1139 Вызывает HttpRequest->SetVerb( TEXT( "GET" ) )
1141 Вызывает HttpRequest->OnProcessRequestComplete().BindRaw( this, &FHttpNetworkReplayStreamer::HttpDownloadHeaderFinished, Delegate )
1143 Вызывает AddRequestToQueue( EQueuedHttpRequestType::DownloadingHeader, HttpRequest )
```

<a id="sym-1495268"></a>

## FHttpNetworkReplayStreamer::IsTaskPendingOrInFlight

Source/Runtime/NetworkReplayStreaming/HttpNetworkReplayStreaming/Private/HttpNetworkReplayStreaming.cpp, строка 1146 · function

```
bool FHttpNetworkReplayStreamer::IsTaskPendingOrInFlight(const EQueuedHttpRequestType::Type Type) const
```

AST · строки 1146–1165

```
1148 Перебор — for ( const TSharedPtr< FQueuedHttpRequest >& Request : QueuedHttpRequests )
1150   Если ( Request->Type == Type )
1152     Возвращает true
1156 Если ( InFlightHttpRequest.IsValid() )
1158   Если ( InFlightHttpRequest->Type == Type )
1160     Возвращает true
1164 Возвращает false
```

<a id="sym-1495269"></a>

## FHttpNetworkReplayStreamer::CancelInFlightOrPendingTask

Source/Runtime/NetworkReplayStreaming/HttpNetworkReplayStreaming/Private/HttpNetworkReplayStreaming.cpp, строка 1167 · function

```
void FHttpNetworkReplayStreamer::CancelInFlightOrPendingTask(const EQueuedHttpRequestType::Type Type)
```

AST · строки 1167–1187

```
1169 Цикл — for ( int i = QueuedHttpRequests.Num() - 1; i >= 0; i-- )
1171   Если ( QueuedHttpRequests[i]->Type == Type )
1173     Вызывает QueuedHttpRequests.RemoveAt( i )
1177 Если ( InFlightHttpRequest.IsValid() && InFlightHttpRequest->Type == Type )
1179   Если ( InFlightHttpRequest->Request->OnProcessRequestComplete().IsBound() )
1181     Вызывает InFlightHttpRequest->Request->OnProcessRequestComplete().Unbind()
1184   Вызывает InFlightHttpRequest->Request->CancelRequest()
1185   Записывает в InFlightHttpRequest значение NULL
```

<a id="sym-1495270"></a>

## FHttpNetworkReplayStreamer::ConditionallyDownloadNextChunk

Source/Runtime/NetworkReplayStreaming/HttpNetworkReplayStreaming/Private/HttpNetworkReplayStreaming.cpp, строка 1189 · function

```
void FHttpNetworkReplayStreamer::ConditionallyDownloadNextChunk()
```

AST · строки 1189–1265

```
1191 Если ( GotoCheckpointDelegate.IsBound() )
1194   Завершает вызов без значения
1197 Если ( IsTaskPendingOrInFlight( EQueuedHttpRequestType::DownloadingStream ) )
1200   Завершает вызов без значения
1203 Объявляет — const bool bMoreChunksDefinitelyAvailable = StreamChunkIndex < NumTotalStreamChunks;
1205 Если ( !bMoreChunksDefinitelyAvailable && !bStreamIsLive )
1208   Завершает вызов без значения
1212 Объявляет — const bool bHighPriorityMode = ( HighPriorityEndTime > 0 && StreamTimeRangeEnd < HighPriorityEndTime );
1213 Объявляет — const bool bReallyNeedToDownloadChunk = bHighPriorityMode && bMoreChunksDefinitelyAvailable;
1216 Если ( !bReallyNeedToDownloadChunk )
1218   Объявляет — const double MIN_WAIT_FOR_NEXT_CHUNK_IN_SECONDS = 5;
1219   Объявляет — const double MAX_WAIT_FOR_NEXT_CHUNK_IN_SECONDS = 30;
1221   Объявляет — const double DownloadElapsedTime = FPlatformTime::Seconds() - LastChunkTime;
1223   Если ( DownloadElapsedTime < MIN_WAIT_FOR_NEXT_CHUNK_IN_SECONDS )
1225     Завершает вызов без значения
1228   Если ( DownloadElapsedTime < MAX_WAIT_FOR_NEXT_CHUNK_IN_SECONDS && StreamTimeRangeEnd > StreamTimeRangeStart && StreamArchive.Buffer.Num() > 0 )
1231     Объявляет — const float PercentIn = StreamArchive.Buffer.Num() > 0 ? ( float )StreamArchive.Pos / ( float )StreamArchive.Buffer.Num() : 0.0f;
1232     Объявляет — const float TotalStreamTime = ( float )( StreamTimeRangeEnd - StreamTimeRangeStart ) / 1000.0f;
1233     Объявляет — const float CurrentTime = TotalStreamTime * PercentIn;
1234     Объявляет — const float TimeLeft = TotalStreamTime - CurrentTime;
1237     Объявляет — const float MAX_BUFFERED_TIME = CVarChunkUploadDelayInSeconds.GetValueOnGameThread() * 0.5f;
1239     Если ( TimeLeft > MAX_BUFFERED_TIME )
1242       Вызывает UE_LOGF( LogHttpReplay, VeryVerbose, "FHttpNetworkReplayStreamer::ConditionallyDownloadNextChunk. Cancelling due buffer being large enough. TotalStreamTime: %2.2f, PercentIn: %2.2f, TimeLeft: %2.2f", TotalStreamTime, PercentIn, TimeLeft )
1243       Завершает вызов без значения
1248 Вызывает check( bMoreChunksDefinitelyAvailable || bStreamIsLive )
1250 Объявляет — TSharedRef<IHttpRequest, ESPMode::ThreadSafe> HttpRequest = FHttpModule::Get().CreateRequest();
1253 Объявляет — const FString URL = FString::Printf( TEXT( "%sreplay/%s/file/stream.%i" ), *ServerURL, *SessionName, StreamChunkIndex );
1255 Вызывает UE_LOGF( LogHttpReplay, Verbose, "FHttpNetworkReplayStreamer::ConditionallyDownloadNextChunk. URL: %ls", *URL )
1257 Вызывает HttpRequest->SetURL( URL )
1258 Вызывает HttpRequest->SetVerb( TEXT( "GET" ) )
1260 Вызывает HttpRequest->OnProcessRequestComplete().BindRaw( this, &FHttpNetworkReplayStreamer::HttpDownloadFinished, StreamChunkIndex, bStreamIsLive )
1262 Вызывает AddRequestToQueue( EQueuedHttpRequestType::DownloadingStream, HttpRequest )
1264 Записывает в LastChunkTime значение FPlatformTime::Seconds()
```

<a id="sym-1495271"></a>

## FHttpNetworkReplayStreamer::KeepReplay

Source/Runtime/NetworkReplayStreaming/HttpNetworkReplayStreaming/Private/HttpNetworkReplayStreaming.cpp, строка 1267 · function

```
void FHttpNetworkReplayStreamer::KeepReplay(const FString & ReplayName,const bool bKeep,const int32 UserIndex,const FKeepReplayCallback & Delegate)
```

Передаёт управление KeepReplay с аргументами ReplayName, bKeep, Delegate. Сам вызов записан как отдельная инструкция.

AST · строки 1267–1270

```
1269 Вызывает KeepReplay(ReplayName, bKeep, Delegate)
```

<a id="sym-1495272"></a>

## FHttpNetworkReplayStreamer::KeepReplay

Source/Runtime/NetworkReplayStreaming/HttpNetworkReplayStreaming/Private/HttpNetworkReplayStreaming.cpp, строка 1272 · function

```
void FHttpNetworkReplayStreamer::KeepReplay(const FString & ReplayName,const bool bKeep,const FKeepReplayCallback & Delegate)
```

AST · строки 1272–1299

```
1274 Если ( ServerURL.IsEmpty() )
1276   Вызывает UE_LOGF( LogHttpReplay, Warning, "FHttpNetworkReplayStreamer::KeepReplay. ServerURL is empty, aborting." )
1277   Вызывает Delegate.ExecuteIfBound(FKeepReplayResult())
1278   Завершает вызов без значения
1281 Объявляет — TSharedRef<IHttpRequest, ESPMode::ThreadSafe> HttpRequest = FHttpModule::Get().CreateRequest();
1284 Если ( bKeep )
1286   Вызывает HttpRequest->SetURL( FString::Printf( TEXT( "%sreplay/%s?shouldKeep=true" ), *ServerURL, *ReplayName ) )
1288 Иначе
1290   Вызывает HttpRequest->SetURL( FString::Printf( TEXT( "%sreplay/%s?shouldKeep=false" ), *ServerURL, *ReplayName ) )
1293 Вызывает HttpRequest->SetVerb( TEXT( "POST" ) )
1294 Вызывает HttpRequest->SetHeader( TEXT( "Content-Type" ), TEXT( "application/json" ) )
1296 Вызывает HttpRequest->OnProcessRequestComplete().BindRaw( this, &FHttpNetworkReplayStreamer::KeepReplayFinished, Delegate, ReplayName )
1298 Вызывает AddRequestToQueue( EQueuedHttpRequestType::KeepReplay, HttpRequest )
```

<a id="sym-1495273"></a>

## FHttpNetworkReplayStreamer::RenameReplayFriendlyName

Source/Runtime/NetworkReplayStreaming/HttpNetworkReplayStreaming/Private/HttpNetworkReplayStreaming.cpp, строка 1301 · function

```
void FHttpNetworkReplayStreamer::RenameReplayFriendlyName(const FString & ReplayName,const FString & NewFriendlyName,const int32 UserIndex,const FRenameReplayCallback & Delegate)
```

Передаёт управление RenameReplayFriendlyName с аргументами ReplayName, NewFriendlyName, Delegate. Сам вызов записан как отдельная инструкция.

AST · строки 1301–1304

```
1303 Вызывает RenameReplayFriendlyName(ReplayName, NewFriendlyName, Delegate)
```

<a id="sym-1495274"></a>

## FHttpNetworkReplayStreamer::RenameReplayFriendlyName

Source/Runtime/NetworkReplayStreaming/HttpNetworkReplayStreaming/Private/HttpNetworkReplayStreaming.cpp, строка 1306 · function

```
void FHttpNetworkReplayStreamer::RenameReplayFriendlyName(const FString & ReplayName,const FString & NewFriendlyName,const FRenameReplayCallback & Delegate)
```

AST · строки 1306–1312

```
1308 Вызывает UE_LOGF(LogHttpReplay, Log, "FHttpNetworkReplayStreamer::RenameReplayFriendlyName is currently unsupported.")
1309 Объявляет — FRenameReplayResult Result;
1310 Записывает в Result.Result значение EStreamingOperationResult::Unsupported
1311 Вызывает Delegate.Execute(Result)
```

<a id="sym-1495275"></a>

## FHttpNetworkReplayStreamer::RenameReplay

Source/Runtime/NetworkReplayStreaming/HttpNetworkReplayStreaming/Private/HttpNetworkReplayStreaming.cpp, строка 1314 · function

```
void FHttpNetworkReplayStreamer::RenameReplay(const FString & ReplayName,const FString & NewReplayName,const int32 UserIndex,const FRenameReplayCallback & Delegate)
```

Передаёт управление RenameReplay с аргументами ReplayName, NewReplayName, Delegate. Сам вызов записан как отдельная инструкция.

AST · строки 1314–1317

```
1316 Вызывает RenameReplay(ReplayName, NewReplayName, Delegate)
```

<a id="sym-1495276"></a>

## FHttpNetworkReplayStreamer::RenameReplay

Source/Runtime/NetworkReplayStreaming/HttpNetworkReplayStreaming/Private/HttpNetworkReplayStreaming.cpp, строка 1319 · function

```
void FHttpNetworkReplayStreamer::RenameReplay(const FString & ReplayName,const FString & NewReplayName,const FRenameReplayCallback & Delegate)
```

AST · строки 1319–1325

```
1321 Вызывает UE_LOGF(LogHttpReplay, Log, "FHttpNetworkReplayStreamer::RenameReplay is currently unsupported.")
1322 Объявляет — FRenameReplayResult Result;
1323 Записывает в Result.Result значение EStreamingOperationResult::Unsupported
1324 Вызывает Delegate.Execute(Result)
```

<a id="sym-1495277"></a>

## FHttpNetworkReplayStreamer::KeepReplayFinished

Source/Runtime/NetworkReplayStreaming/HttpNetworkReplayStreaming/Private/HttpNetworkReplayStreaming.cpp, строка 1327 · function

```
void FHttpNetworkReplayStreamer::KeepReplayFinished(FHttpRequestPtr HttpRequest,FHttpResponsePtr HttpResponse,bool bSucceeded,FKeepReplayCallback Delegate,FString ReplayName)
```

AST · строки 1327–1343

```
1329 Вызывает RequestFinished( StreamerState, EQueuedHttpRequestType::KeepReplay, HttpRequest )
1331 Объявляет — FKeepReplayResult Result;
1332 Если ( !bSucceeded || HttpResponse->GetResponseCode() != EHttpResponseCodes::NoContent )
1334   Вызывает UE_LOGF( LogHttpReplay, Error, "FHttpNetworkReplayStreamer::KeepReplayFinished. FAILED, Response code: %d", HttpResponse.IsValid() ? HttpResponse->GetResponseCode() : 0 )
1336 Иначе
1338   Записывает в Result.Result значение EStreamingOperationResult::Success
1339   Записывает в Result.NewReplayName значение ReplayName
1342 Вызывает Delegate.Execute(Result)
```

<a id="sym-1495278"></a>

## FHttpNetworkReplayStreamer::RefreshViewer

Source/Runtime/NetworkReplayStreaming/HttpNetworkReplayStreaming/Private/HttpNetworkReplayStreaming.cpp, строка 1345 · function

```
void FHttpNetworkReplayStreamer::RefreshViewer(const bool bFinal)
```

AST · строки 1345–1372

```
1347 Если ( ServerURL.IsEmpty() )
1349   Вызывает UE_LOGF( LogHttpReplay, Warning, "FHttpNetworkReplayStreamer::RefreshViewer. ServerURL is empty, aborting." )
1350   Завершает вызов без значения
1353 Объявляет — TSharedRef<IHttpRequest, ESPMode::ThreadSafe> HttpRequest = FHttpModule::Get().CreateRequest();
1356 Если ( bFinal )
1358   Вызывает HttpRequest->SetURL( FString::Printf( TEXT( "%sreplay/%s/viewer/%s?final=true" ), *ServerURL, *SessionName, *ViewerName ) )
1360 Иначе
1362   Вызывает HttpRequest->SetURL( FString::Printf( TEXT( "%sreplay/%s/viewer/%s" ), *ServerURL, *SessionName, *ViewerName ) )
1365 Вызывает HttpRequest->SetVerb( TEXT( "POST" ) )
1367 Вызывает HttpRequest->OnProcessRequestComplete().BindRaw( this, &FHttpNetworkReplayStreamer::HttpRefreshViewerFinished )
1369 Вызывает AddRequestToQueue( EQueuedHttpRequestType::RefreshingViewer, HttpRequest )
1371 Записывает в LastRefreshViewerTime значение FPlatformTime::Seconds()
```

<a id="sym-1495279"></a>

## FHttpNetworkReplayStreamer::ConditionallyRefreshViewer

Source/Runtime/NetworkReplayStreaming/HttpNetworkReplayStreaming/Private/HttpNetworkReplayStreaming.cpp, строка 1374 · function

```
void FHttpNetworkReplayStreamer::ConditionallyRefreshViewer()
```

AST · строки 1374–1387

```
1376 Если ( IsHttpRequestInFlight() || HasPendingHttpRequests() )
1378   Завершает вызов без значения
1381 Объявляет — const double REFRESH_VIEWER_IN_SECONDS = 10;
1383 Если ( FPlatformTime::Seconds() - LastRefreshViewerTime > REFRESH_VIEWER_IN_SECONDS )
1385   Вызывает RefreshViewer( false )
```

<a id="sym-1495280"></a>

## FHttpNetworkReplayStreamer::SetLastError

Source/Runtime/NetworkReplayStreaming/HttpNetworkReplayStreaming/Private/HttpNetworkReplayStreaming.cpp, строка 1389 · function

```
void FHttpNetworkReplayStreamer::SetLastError(FHttpReplayResult && Result)
```

AST · строки 1389–1394

```
1391 Вызывает CancelStreamingRequests()
1393 Вызывает SetExtendedError(MoveTemp(Result))
```

<a id="sym-1495281"></a>

## FHttpNetworkReplayStreamer::CancelStreamingRequests

Source/Runtime/NetworkReplayStreaming/HttpNetworkReplayStreaming/Private/HttpNetworkReplayStreaming.cpp, строка 1396 · function

```
void FHttpNetworkReplayStreamer::CancelStreamingRequests()
```

AST · строки 1396–1415

```
1399 Если ( InFlightHttpRequest.IsValid() )
1401   Если ( InFlightHttpRequest->Request->OnProcessRequestComplete().IsBound() )
1403     Вызывает InFlightHttpRequest->Request->OnProcessRequestComplete().Unbind()
1406   Вызывает InFlightHttpRequest->Request->CancelRequest()
1407   Записывает в InFlightHttpRequest значение NULL
1411 Вызывает QueuedHttpRequests.Empty()
1413 Записывает в StreamerState значение EReplayStreamerState::Idle
1414 Записывает в bStopStreamingCalled значение false
```

<a id="sym-1495282"></a>

## FHttpNetworkReplayStreamer::GetHeaderArchive

Source/Runtime/NetworkReplayStreaming/HttpNetworkReplayStreaming/Private/HttpNetworkReplayStreaming.cpp, строка 1417 · function

```
FArchive * FHttpNetworkReplayStreamer::GetHeaderArchive()
```

Применяет унарный оператор & к HeaderArchive и возвращает результат.

AST · строки 1417–1420

```
1419 Возвращает &HeaderArchive
```

<a id="sym-1495283"></a>

## FHttpNetworkReplayStreamer::GetStreamingArchive

Source/Runtime/NetworkReplayStreaming/HttpNetworkReplayStreaming/Private/HttpNetworkReplayStreaming.cpp, строка 1422 · function

```
FArchive * FHttpNetworkReplayStreamer::GetStreamingArchive()
```

Применяет унарный оператор & к StreamArchive и возвращает результат.

AST · строки 1422–1425

```
1424 Возвращает &StreamArchive
```

<a id="sym-1495284"></a>

## FHttpNetworkReplayStreamer::GetCheckpointArchive

Source/Runtime/NetworkReplayStreaming/HttpNetworkReplayStreaming/Private/HttpNetworkReplayStreaming.cpp, строка 1427 · function

```
FArchive * FHttpNetworkReplayStreamer::GetCheckpointArchive()
```

AST · строки 1427–1437

```
1429 Если ( SessionName.IsEmpty() )
1433   Возвращает NULL
1436 Возвращает &CheckpointArchive
```

<a id="sym-1495285"></a>

## FHttpNetworkReplayStreamer::UpdateTotalDemoTime

Source/Runtime/NetworkReplayStreaming/HttpNetworkReplayStreaming/Private/HttpNetworkReplayStreaming.cpp, строка 1439 · function

```
void FHttpNetworkReplayStreamer::UpdateTotalDemoTime(uint32 TimeInMS)
```

AST · строки 1439–1443

```
1441 Записывает в TotalDemoTimeInMS значение TimeInMS
1442 Записывает в StreamTimeRangeEnd значение TimeInMS
```

<a id="sym-1495286"></a>

## FHttpNetworkReplayStreamer::IsDataAvailable

Source/Runtime/NetworkReplayStreaming/HttpNetworkReplayStreaming/Private/HttpNetworkReplayStreaming.cpp, строка 1445 · function

```
bool FHttpNetworkReplayStreamer::IsDataAvailable() const
```

AST · строки 1445–1472

```
1447 Если (HasError())
1449   Возвращает false
1452 Если ( GotoCheckpointDelegate.IsBound() )
1454   Возвращает false
1457 Если ( HighPriorityEndTime > 0 )
1462   Возвращает false
1466 Если ( StreamArchive.IsLoading() && StreamArchive.Pos < StreamArchive.Buffer.Num() && NumTotalStreamChunks > 0 )
1468   Возвращает true
1471 Возвращает false
```

<a id="sym-1495287"></a>

## FHttpNetworkReplayStreamer::SetHighPriorityTimeRange

Source/Runtime/NetworkReplayStreaming/HttpNetworkReplayStreaming/Private/HttpNetworkReplayStreaming.cpp, строка 1474 · function

```
void FHttpNetworkReplayStreamer::SetHighPriorityTimeRange(const uint32 StartTimeInMS,const uint32 EndTimeInMS)
```

Выполняет присваивание HighPriorityEndTime из EndTimeInMS. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 1474–1479

```
1478 Записывает в HighPriorityEndTime значение EndTimeInMS
```

<a id="sym-1495288"></a>

## FHttpNetworkReplayStreamer::IsDataAvailableForTimeRange

Source/Runtime/NetworkReplayStreaming/HttpNetworkReplayStreaming/Private/HttpNetworkReplayStreaming.cpp, строка 1481 · function

```
bool FHttpNetworkReplayStreamer::IsDataAvailableForTimeRange(const uint32 StartTimeInMS,const uint32 EndTimeInMS)
```

AST · строки 1481–1490

```
1483 Если (HasError())
1485   Возвращает false
1489 Возвращает ( StartTimeInMS >= StreamTimeRangeStart && EndTimeInMS <= StreamTimeRangeEnd )
```

<a id="sym-1495289"></a>

## FHttpNetworkReplayStreamer::IsLive

Source/Runtime/NetworkReplayStreaming/HttpNetworkReplayStreaming/Private/HttpNetworkReplayStreaming.cpp, строка 1492 · function

```
bool FHttpNetworkReplayStreamer::IsLive() const
```

AST · строки 1492–1495

```
1494 Возвращает bStreamIsLive
```

<a id="sym-1495290"></a>

## FHttpNetworkReplayStreamer::IsLoadingCheckpoint

Source/Runtime/NetworkReplayStreaming/HttpNetworkReplayStreaming/Private/HttpNetworkReplayStreaming.cpp, строка 1497 · function

```
bool FHttpNetworkReplayStreamer::IsLoadingCheckpoint() const
```

Возвращает результат GotoCheckpointDelegate.IsBound без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1497–1500

```
1499 Возвращает GotoCheckpointDelegate.IsBound()
```

<a id="sym-1495291"></a>

## FHttpNetworkReplayStreamer::DeleteFinishedStream

Source/Runtime/NetworkReplayStreaming/HttpNetworkReplayStreaming/Private/HttpNetworkReplayStreaming.cpp, строка 1502 · function

```
void FHttpNetworkReplayStreamer::DeleteFinishedStream(const FString & StreamName,const int32 UserIndex,const FDeleteFinishedStreamCallback & Delegate)
```

Передаёт управление DeleteFinishedStream с аргументами StreamName, Delegate. Сам вызов записан как отдельная инструкция.

AST · строки 1502–1505

```
1504 Вызывает DeleteFinishedStream(StreamName, Delegate)
```

<a id="sym-1495292"></a>

## FHttpNetworkReplayStreamer::DeleteFinishedStream

Source/Runtime/NetworkReplayStreaming/HttpNetworkReplayStreaming/Private/HttpNetworkReplayStreaming.cpp, строка 1507 · function

```
void FHttpNetworkReplayStreamer::DeleteFinishedStream(const FString & StreamName,const FDeleteFinishedStreamCallback & Delegate)
```

AST · строки 1507–1513

```
1509 Вызывает UE_LOGF(LogHttpReplay, Log, "FHttpNetworkReplayStreamer::DeleteFinishedStream is currently unsupported.")
1510 Объявляет — FDeleteFinishedStreamResult Result;
1511 Записывает в Result.Result значение EStreamingOperationResult::Unsupported
1512 Вызывает Delegate.ExecuteIfBound(Result)
```

<a id="sym-1495293"></a>

## FHttpNetworkReplayStreamer::EnumerateStreams

Source/Runtime/NetworkReplayStreaming/HttpNetworkReplayStreaming/Private/HttpNetworkReplayStreaming.cpp, строка 1515 · function

```
void FHttpNetworkReplayStreamer::EnumerateStreams(const FNetworkReplayVersion & InReplayVersion,const int32 UserIndex,const FString & MetaString,const TArray<FString> & ExtraParms,const FEnumerateStreamsCallback & Delegate)
```

AST · строки 1515–1569

```
1517 Если ( ServerURL.IsEmpty() )
1519   Вызывает UE_LOGF( LogHttpReplay, Warning, "FHttpNetworkReplayStreamer::EnumerateStreams. ServerURL is empty, aborting." )
1520   Вызывает Delegate.ExecuteIfBound( FEnumerateStreamsResult() )
1521   Завершает вызов без значения
1524 Объявляет — TSharedRef<IHttpRequest, ESPMode::ThreadSafe> HttpRequest = FHttpModule::Get().CreateRequest();
1527 Объявляет — FString URL = FString::Printf( TEXT( "%sreplay?app=%s" ), *ServerURL, *InReplayVersion.AppString );
1530 Если ( InReplayVersion.Changelist != 0 )
1532   Обновляет URL операцией += с FString::Printf( TEXT( "&cl=%u" ), InReplayVersion.Changelist )
1535 Если ( InReplayVersion.NetworkVersion != 0 )
1537   Обновляет URL операцией += с FString::Printf( TEXT( "&version=%u" ), InReplayVersion.NetworkVersion )
1540 Объявляет — const FString MetaStringToUse = !CVarMetaFilterOverride.GetValueOnGameThread().IsEmpty() ? CVarMetaFilterOverride.GetValueOnGameThread() : MetaString;
1543 Если ( !MetaStringToUse.IsEmpty() )
1545   Обновляет URL операцией += с FString::Printf( TEXT( "&meta=%s" ), *MetaStringToUse )
1548 Объявляет — FString UserString = GetUserStringFromUserIndex(UserIndex);
1551 Если ( !UserString.IsEmpty() )
1553   Обновляет URL операцией += с FString::Printf( TEXT( "&user=%s" ), *FGenericPlatformHttp::UrlEncode( UserString ) )
1557 Цикл — for ( int i = 0; i < ExtraParms.Num(); i++ )
1559   Обновляет URL операцией += с FString::Printf( TEXT( "&%s" ), *ExtraParms[i] )
1562 Вызывает HttpRequest->SetURL( URL )
1564 Вызывает HttpRequest->SetVerb( TEXT( "GET" ) )
1566 Вызывает HttpRequest->OnProcessRequestComplete().BindRaw( this, &FHttpNetworkReplayStreamer::HttpEnumerateSessionsFinished, Delegate )
1568 Вызывает AddRequestToQueue( EQueuedHttpRequestType::EnumeratingSessions, HttpRequest )
```

<a id="sym-1495294"></a>

## FHttpNetworkReplayStreamer::EnumerateRecentStreams

Source/Runtime/NetworkReplayStreaming/HttpNetworkReplayStreaming/Private/HttpNetworkReplayStreaming.cpp, строка 1571 · function

```
void FHttpNetworkReplayStreamer::EnumerateRecentStreams(const FNetworkReplayVersion & InReplayVersion,const int32 UserIndex,const FEnumerateStreamsCallback & Delegate)
```

AST · строки 1571–1589

```
1573 Если ( ServerURL.IsEmpty() )
1575   Вызывает UE_LOGF( LogHttpReplay, Warning, "FHttpNetworkReplayStreamer::EnumerateRecentStreams. ServerURL is empty, aborting." )
1576   Вызывает Delegate.ExecuteIfBound( FEnumerateStreamsResult() )
1577   Завершает вызов без значения
1580 Объявляет — TSharedRef<IHttpRequest, ESPMode::ThreadSafe> HttpRequest = FHttpModule::Get().CreateRequest();
1583 Вызывает HttpRequest->SetURL( FString::Printf( TEXT( "%sreplay?app=%s&version=%u&cl=%u&recent=%s" ), *ServerURL, *InReplayVersion.AppString, InReplayVersion.NetworkVersion, InReplayVersion.Changelist, *GetUserStringFromUserIndex(UserIndex) ) )
1584 Вызывает HttpRequest->SetVerb( TEXT( "GET" ) )
1586 Вызывает HttpRequest->OnProcessRequestComplete().BindRaw( this, &FHttpNetworkReplayStreamer::HttpEnumerateSessionsFinished, Delegate )
1588 Вызывает AddRequestToQueue( EQueuedHttpRequestType::EnumeratingSessions, HttpRequest )
```

<a id="sym-1495295"></a>

## FQueuedHttpRequestAddUser::FQueuedHttpRequestAddUser

Source/Runtime/NetworkReplayStreaming/HttpNetworkReplayStreaming/Private/HttpNetworkReplayStreaming.cpp, строка 1591 · function

```
FQueuedHttpRequestAddUser::FQueuedHttpRequestAddUser(const FString & InUserName,TSharedRef<class IHttpRequest,ESPMode::ThreadSafe> InHttpRequest)
```

AST · строки 1591–1601

```
1591 Инициализирует — : FQueuedHttpRequest( EQueuedHttpRequestType::AddingUser, InHttpRequest )
1593 Объявляет — FNetworkReplayUserList UserList;
1595 Вызывает UserList.Users.Add( InUserName )
1596 Объявляет — FString JsonString = UserList.ToJson();
1598 Вызывает Request->SetVerb( TEXT( "POST" ) )
1599 Вызывает Request->SetContentAsString( JsonString )
1600 Вызывает Request->SetHeader( TEXT( "Content-Type" ), TEXT( "application/json" ) )
```

<a id="sym-1495296"></a>

## FQueuedHttpRequestAddUser::PreProcess

Source/Runtime/NetworkReplayStreaming/HttpNetworkReplayStreaming/Private/HttpNetworkReplayStreaming.cpp, строка 1603 · function

```
bool FQueuedHttpRequestAddUser::PreProcess(FHttpNetworkReplayStreamer * Streamer,const FString & ServerURL,const FString & SessionName)
```

AST · строки 1603–1618

```
1605 Если ( SessionName.IsEmpty() )
1607   Вызывает UE_LOGF( LogHttpReplay, Warning, "FQueuedHttpRequestAddUser::PreProcess. SessionName is empty." )
1608   Возвращает false
1615 Вызывает Request->SetURL( FString::Printf( TEXT( "%sreplay/%s/users" ), *ServerURL, *SessionName ) )
1617 Возвращает true
```

<a id="sym-1495297"></a>

## FHttpNetworkReplayStreamer::AddUserToReplay

Source/Runtime/NetworkReplayStreaming/HttpNetworkReplayStreaming/Private/HttpNetworkReplayStreaming.cpp, строка 1620 · function

```
void FHttpNetworkReplayStreamer::AddUserToReplay(const FString & UserString)
```

AST · строки 1620–1640

```
1622 Если ( StreamerState != EReplayStreamerState::Recording )
1624   Завершает вызов без значения
1627 Если ( UserString.IsEmpty() )
1629   Вызывает UE_LOGF(LogHttpReplay, Log, "FHttpNetworkReplayStreamer::AddUserToReplay: can't add a user with an empty UserString.")
1630   Завершает вызов без значения
1634 Объявляет — TSharedRef<class IHttpRequest, ESPMode::ThreadSafe> HttpRequest = FHttpModule::Get().CreateRequest();
1636 Вызывает HttpRequest->OnProcessRequestComplete().BindRaw( this, &FHttpNetworkReplayStreamer::HttpAddUserFinished )
1639 Вызывает AddCustomRequestToQueue( TSharedPtr< FQueuedHttpRequest >( new FQueuedHttpRequestAddUser( UserString, HttpRequest ) ) )
```

<a id="sym-1495298"></a>

## FHttpNetworkReplayStreamer::EnumerateCheckpoints

Source/Runtime/NetworkReplayStreaming/HttpNetworkReplayStreaming/Private/HttpNetworkReplayStreaming.cpp, строка 1642 · function

```
void FHttpNetworkReplayStreamer::EnumerateCheckpoints()
```

AST · строки 1642–1655

```
1644 Объявляет — TSharedRef<IHttpRequest, ESPMode::ThreadSafe> HttpRequest = FHttpModule::Get().CreateRequest();
1647 Вызывает HttpRequest->SetURL( FString::Printf( TEXT( "%sreplay/%s/event?group=checkpoint" ), *ServerURL, *SessionName ) )
1648 Вызывает HttpRequest->SetVerb( TEXT( "GET" ) )
1650 Вызывает HttpRequest->OnProcessRequestComplete().BindRaw( this, &FHttpNetworkReplayStreamer::HttpEnumerateCheckpointsFinished )
1652 Вызывает AddRequestToQueue( EQueuedHttpRequestType::EnumeratingCheckpoints, HttpRequest )
1654 Записывает в LastRefreshCheckpointTime значение FPlatformTime::Seconds()
```

<a id="sym-1495299"></a>

## FHttpNetworkReplayStreamer::ConditionallyEnumerateCheckpoints

Source/Runtime/NetworkReplayStreaming/HttpNetworkReplayStreaming/Private/HttpNetworkReplayStreaming.cpp, строка 1657 · function

```
void FHttpNetworkReplayStreamer::ConditionallyEnumerateCheckpoints()
```

AST · строки 1657–1677

```
1659 Если ( IsHttpRequestInFlight() || HasPendingHttpRequests() )
1661   Завершает вызов без значения
1664 Если ( !bStreamIsLive )
1667   Завершает вызов без значения
1671 Объявляет — const double REFRESH_CHECKPOINTS_IN_SECONDS = 30;
1673 Если ( FPlatformTime::Seconds() - LastRefreshCheckpointTime > REFRESH_CHECKPOINTS_IN_SECONDS )
1675   Вызывает EnumerateCheckpoints()
```

<a id="sym-1495300"></a>

## FHttpNetworkReplayStreamer::EnumerateEvents

Source/Runtime/NetworkReplayStreaming/HttpNetworkReplayStreaming/Private/HttpNetworkReplayStreaming.cpp, строка 1679 · function

```
void FHttpNetworkReplayStreamer::EnumerateEvents(const FString & ReplayName,const FString & Group,const int32 UserIndex,const FEnumerateEventsCallback & Delegate)
```

Передаёт управление EnumerateEvents с аргументами ReplayName, Group, Delegate. Сам вызов записан как отдельная инструкция.

AST · строки 1679–1682

```
1681 Вызывает EnumerateEvents(ReplayName, Group, Delegate)
```

<a id="sym-1495301"></a>

## FHttpNetworkReplayStreamer::EnumerateEvents

Source/Runtime/NetworkReplayStreaming/HttpNetworkReplayStreaming/Private/HttpNetworkReplayStreaming.cpp, строка 1684 · function

```
void FHttpNetworkReplayStreamer::EnumerateEvents(const FString & Group,const FEnumerateEventsCallback & Delegate)
```

Передаёт управление EnumerateEvents с аргументами SessionName, Group, Delegate. Сам вызов записан как отдельная инструкция.

AST · строки 1684–1687

```
1686 Вызывает EnumerateEvents(SessionName, Group, Delegate)
```

<a id="sym-1495302"></a>

## FHttpNetworkReplayStreamer::EnumerateEvents

Source/Runtime/NetworkReplayStreaming/HttpNetworkReplayStreaming/Private/HttpNetworkReplayStreaming.cpp, строка 1689 · function

```
void FHttpNetworkReplayStreamer::EnumerateEvents(const FString & ReplayName,const FString & Group,const FEnumerateEventsCallback & EnumerationCompleteDelegate)
```

AST · строки 1689–1707

```
1691 Если ( ServerURL.IsEmpty() )
1693   Вызывает UE_LOGF( LogHttpReplay, Warning, "FHttpNetworkReplayStreamer::EnumerateRecentStreams. ServerURL is empty, aborting." )
1694   Вызывает EnumerationCompleteDelegate.ExecuteIfBound(FEnumerateEventsResult())
1695   Завершает вызов без значения
1698 Объявляет — TSharedRef<IHttpRequest, ESPMode::ThreadSafe> HttpRequest = FHttpModule::Get().CreateRequest();
1701 Вызывает HttpRequest->SetURL( FString::Printf( TEXT( "%sreplay/%s/event?group=%s" ), *ServerURL, *ReplayName, *Group ) )
1702 Вызывает HttpRequest->SetVerb( TEXT( "GET" ) )
1704 Вызывает HttpRequest->OnProcessRequestComplete().BindRaw( this, &FHttpNetworkReplayStreamer::HttpEnumerateEventsFinished, EnumerationCompleteDelegate )
1706 Вызывает AddRequestToQueue( EQueuedHttpRequestType::EnumeratingCustomEvent, HttpRequest )
```

<a id="sym-1495303"></a>

## FHttpNetworkReplayStreamer::RequestFinished

Source/Runtime/NetworkReplayStreaming/HttpNetworkReplayStreaming/Private/HttpNetworkReplayStreaming.cpp, строка 1709 · function

```
void FHttpNetworkReplayStreamer::RequestFinished(EReplayStreamerState ExpectedStreamerState,EQueuedHttpRequestType::Type ExpectedType,FHttpRequestPtr HttpRequest)
```

AST · строки 1709–1717

```
1711 Вызывает check( StreamerState == ExpectedStreamerState )
1712 Вызывает check( InFlightHttpRequest.IsValid() )
1713 Вызывает check( InFlightHttpRequest->Request == HttpRequest )
1714 Вызывает check( InFlightHttpRequest->Type == ExpectedType )
1716 Записывает в InFlightHttpRequest значение NULL
```

<a id="sym-1495304"></a>

## FHttpNetworkReplayStreamer::HttpStartUploadingFinished

Source/Runtime/NetworkReplayStreaming/HttpNetworkReplayStreaming/Private/HttpNetworkReplayStreaming.cpp, строка 1719 · function

```
void FHttpNetworkReplayStreamer::HttpStartUploadingFinished(FHttpRequestPtr HttpRequest,FHttpResponsePtr HttpResponse,bool bSucceeded)
```

AST · строки 1719–1755

```
1721 Объявляет — TSharedPtr< FQueuedHttpRequest > SavedFlightHttpRequest = InFlightHttpRequest;
1723 Вызывает RequestFinished(EReplayStreamerState::Recording, EQueuedHttpRequestType::StartUploading, HttpRequest )
1725 Если ( bSucceeded && HttpResponse->GetResponseCode() == EHttpResponseCodes::Ok )
1727   Объявляет — FString JsonString = HttpResponse->GetContentAsString();
1729   Объявляет — FNetworkReplayStartUploadingResponse StartUploadingResponse;
1731   Если (!StartUploadingResponse.FromJson(JsonString))
1733     Вызывает UE_LOGF(LogHttpReplay, Warning, "FHttpNetworkReplayStreamer::HttpStartUploadingFinished. FromJson FAILED")
1735     Завершает вызов без значения
1738   Записывает в SessionName значение StartUploadingResponse.SessionId
1740   Вызывает UE_LOGF( LogHttpReplay, Log, "FHttpNetworkReplayStreamer::HttpStartUploadingFinished. SessionName: %ls", *SessionName )
1743   Вызывает AddUserToReplay( SessionName )
1745 Иначе
1747   Если ( RetryRequest( SavedFlightHttpRequest, HttpResponse ) )
1749     Завершает вызов без значения
1752   Вызывает UE_LOGF( LogHttpReplay, Error, "FHttpNetworkReplayStreamer::HttpStartUploadingFinished. FAILED, %ls", *BuildRequestErrorString( HttpRequest, HttpResponse ) )
1753   Вызывает SetLastError(EHttpReplayResult::InvalidHttpResponse)
```

<a id="sym-1495305"></a>

## FHttpNetworkReplayStreamer::HttpStopUploadingFinished

Source/Runtime/NetworkReplayStreaming/HttpNetworkReplayStreaming/Private/HttpNetworkReplayStreaming.cpp, строка 1757 · function

```
void FHttpNetworkReplayStreamer::HttpStopUploadingFinished(FHttpRequestPtr HttpRequest,FHttpResponsePtr HttpResponse,bool bSucceeded)
```

AST · строки 1757–1784

```
1759 Объявляет — TSharedPtr< FQueuedHttpRequest > SavedFlightHttpRequest = InFlightHttpRequest;
1761 Вызывает RequestFinished(EReplayStreamerState::Recording, EQueuedHttpRequestType::StopUploading, HttpRequest )
1763 Если ( bSucceeded && HttpResponse->GetResponseCode() == EHttpResponseCodes::NoContent )
1765   Вызывает UE_LOGF( LogHttpReplay, Log, "FHttpNetworkReplayStreamer::HttpStopUploadingFinished. SessionName: %ls", *SessionName )
1767 Иначе
1769   Если ( RetryRequest( SavedFlightHttpRequest, HttpResponse ) )
1771     Завершает вызов без значения
1774   Вызывает UE_LOGF( LogHttpReplay, Error, "FHttpNetworkReplayStreamer::HttpStopUploadingFinished. FAILED, %ls", *BuildRequestErrorString( HttpRequest, HttpResponse ) )
1775   Вызывает SetLastError(EHttpReplayResult::InvalidHttpResponse)
1778 Вызывает StreamArchive.SetIsLoading(false)
1779 Вызывает StreamArchive.SetIsSaving(false)
1780 Вызывает StreamArchive.Buffer.Empty()
1781 Записывает в StreamArchive.Pos значение 0
1782 Записывает в StreamChunkIndex значение 0
1783 Вызывает SessionName.Empty()
```

<a id="sym-1495306"></a>

## FHttpNetworkReplayStreamer::HttpHeaderUploadFinished

Source/Runtime/NetworkReplayStreaming/HttpNetworkReplayStreaming/Private/HttpNetworkReplayStreaming.cpp, строка 1786 · function

```
void FHttpNetworkReplayStreamer::HttpHeaderUploadFinished(FHttpRequestPtr HttpRequest,FHttpResponsePtr HttpResponse,bool bSucceeded)
```

AST · строки 1786–1818

```
1788 Объявляет — TSharedPtr< FQueuedHttpRequest > SavedFlightHttpRequest = InFlightHttpRequest;
1790 Вызывает RequestFinished(EReplayStreamerState::Recording, EQueuedHttpRequestType::UploadingHeader, HttpRequest )
1792 Объявляет — FStartStreamingResult Result;
1793 Записывает в Result.bRecording значение true
1795 Если ( bSucceeded && HttpResponse->GetResponseCode() == EHttpResponseCodes::NoContent )
1797   Если ( HttpRequest.IsValid() )
1799     Обновляет TotalUploadBytes операцией += с HttpRequest->GetContentLength()
1802   Вызывает UE_LOGF( LogHttpReplay, Verbose, "FHttpNetworkReplayStreamer::HttpHeaderUploadFinished. TotalUploadBytes: %llu", TotalUploadBytes )
1803   Записывает в Result.Result значение EStreamingOperationResult::Success
1805 Иначе
1807   Если ( RetryRequest( SavedFlightHttpRequest, HttpResponse ) )
1809     Завершает вызов без значения
1812   Вызывает UE_LOGF( LogHttpReplay, Error, "FHttpNetworkReplayStreamer::HttpHeaderUploadFinished. FAILED, %ls", *BuildRequestErrorString( HttpRequest, HttpResponse ) )
1813   Вызывает SetLastError(EHttpReplayResult::InvalidHttpResponse)
1816 Вызывает StartStreamingDelegate.ExecuteIfBound(Result)
1817 Записывает в StartStreamingDelegate значение FStartStreamingCallback()
```

<a id="sym-1495307"></a>

## FHttpNetworkReplayStreamer::HttpUploadStreamFinished

Source/Runtime/NetworkReplayStreaming/HttpNetworkReplayStreaming/Private/HttpNetworkReplayStreaming.cpp, строка 1820 · function

```
void FHttpNetworkReplayStreamer::HttpUploadStreamFinished(FHttpRequestPtr HttpRequest,FHttpResponsePtr HttpResponse,bool bSucceeded)
```

AST · строки 1820–1840

```
1822 Объявляет — TSharedPtr< FQueuedHttpRequest > SavedFlightHttpRequest = InFlightHttpRequest;
1824 Вызывает RequestFinished(EReplayStreamerState::Recording, EQueuedHttpRequestType::UploadingStream, HttpRequest )
1826 Если ( bSucceeded && HttpResponse->GetResponseCode() == EHttpResponseCodes::NoContent )
1828   Вызывает UE_LOGF( LogHttpReplay, Verbose, "FHttpNetworkReplayStreamer::HttpUploadStreamFinished." )
1830 Иначе
1832   Если ( RetryRequest( SavedFlightHttpRequest, HttpResponse ) )
1834     Завершает вызов без значения
1837   Вызывает UE_LOGF( LogHttpReplay, Error, "FHttpNetworkReplayStreamer::HttpUploadStreamFinished. FAILED, %ls", *BuildRequestErrorString( HttpRequest, HttpResponse ) )
1838   Вызывает SetLastError(EHttpReplayResult::InvalidHttpResponse)
```

<a id="sym-1495308"></a>

## FHttpNetworkReplayStreamer::HttpUploadCheckpointFinished

Source/Runtime/NetworkReplayStreaming/HttpNetworkReplayStreaming/Private/HttpNetworkReplayStreaming.cpp, строка 1842 · function

```
void FHttpNetworkReplayStreamer::HttpUploadCheckpointFinished(FHttpRequestPtr HttpRequest,FHttpResponsePtr HttpResponse,bool bSucceeded)
```

AST · строки 1842–1867

```
1844 Объявляет — TSharedPtr< FQueuedHttpRequest > SavedFlightHttpRequest = InFlightHttpRequest;
1846 Вызывает RequestFinished(EReplayStreamerState::Recording, EQueuedHttpRequestType::UploadingCheckpoint, HttpRequest )
1848 Если ( bSucceeded && ( HttpResponse->GetResponseCode() == EHttpResponseCodes::Ok || HttpResponse->GetResponseCode() == EHttpResponseCodes::NoContent ) )
1850   Если ( HttpRequest.IsValid() )
1852     Обновляет TotalUploadBytes операцией += с HttpRequest->GetContentLength()
1855   Вызывает UE_LOGF( LogHttpReplay, Verbose, "FHttpNetworkReplayStreamer::HttpUploadCheckpointFinished. TotalUploadBytes: %llu", TotalUploadBytes )
1857 Иначе
1859   Если ( RetryRequest( SavedFlightHttpRequest, HttpResponse ) )
1861     Завершает вызов без значения
1864   Вызывает UE_LOGF( LogHttpReplay, Warning, "FHttpNetworkReplayStreamer::HttpUploadCheckpointFinished. FAILED, %ls", *BuildRequestErrorString( HttpRequest, HttpResponse ) )
1865   Вызывает SetLastError(EHttpReplayResult::InvalidHttpResponse)
```

<a id="sym-1495309"></a>

## FHttpNetworkReplayStreamer::HttpUploadCustomEventFinished

Source/Runtime/NetworkReplayStreaming/HttpNetworkReplayStreaming/Private/HttpNetworkReplayStreaming.cpp, строка 1869 · function

```
void FHttpNetworkReplayStreamer::HttpUploadCustomEventFinished(FHttpRequestPtr HttpRequest,FHttpResponsePtr HttpResponse,bool bSucceeded)
```

AST · строки 1869–1886

```
1871 Вызывает RequestFinished(StreamerState, EQueuedHttpRequestType::UploadingCustomEvent, HttpRequest)
1873 Если ( bSucceeded && ( HttpResponse->GetResponseCode() == EHttpResponseCodes::Ok || HttpResponse->GetResponseCode() == EHttpResponseCodes::NoContent ) )
1875   Если ( HttpRequest.IsValid() )
1877     Обновляет TotalUploadBytes операцией += с HttpRequest->GetContentLength()
1880   Вызывает UE_LOGF( LogHttpReplay, Verbose, "FHttpNetworkReplayStreamer::HttpUploadCustomEventFinished. TotalUploadBytes: %llu", TotalUploadBytes )
1882 Иначе
1884   Вызывает UE_LOGF( LogHttpReplay, Warning, "FHttpNetworkReplayStreamer::HttpUploadCustomEventFinished. FAILED. Extra info: %ls", *BuildRequestErrorString( HttpRequest, HttpResponse ) )
```

<a id="sym-1495310"></a>

## FHttpNetworkReplayStreamer::HttpStartDownloadingFinished

Source/Runtime/NetworkReplayStreaming/HttpNetworkReplayStreaming/Private/HttpNetworkReplayStreaming.cpp, строка 1888 · function

```
void FHttpNetworkReplayStreamer::HttpStartDownloadingFinished(FHttpRequestPtr HttpRequest,FHttpResponsePtr HttpResponse,bool bSucceeded)
```

AST · строки 1888–1940

```
1890 Вызывает RequestFinished(EReplayStreamerState::Playback, EQueuedHttpRequestType::StartDownloading, HttpRequest )
1892 Если ( bSucceeded && HttpResponse->GetResponseCode() == EHttpResponseCodes::Ok )
1895   Объявляет — FString JsonString = HttpResponse->GetContentAsString();
1897   Объявляет — FNetworkReplayStartDownloadingResponse StartDownloadingResponse;
1899   Если (!StartDownloadingResponse.FromJson(JsonString))
1901     Вызывает UE_LOGF(LogHttpReplay, Warning, "FHttpNetworkReplayStreamer::HttpStartDownloadingFinished. FromJson FAILED")
1903     Завершает вызов без значения
1906   Объявляет — FString State = StartDownloadingResponse.State;
1907   Записывает в ViewerName значение StartDownloadingResponse.Viewer
1909   Записывает в bStreamIsLive значение State == TEXT( "Live" )
1910   Записывает в StreamMetadata значение StartDownloadingResponse.Metadata
1912   Записывает в NumTotalStreamChunks значение StartDownloadingResponse.NumChunks
1913   Записывает в TotalDemoTimeInMS значение StartDownloadingResponse.Time
1915   Вызывает UE_LOGF( LogHttpReplay, Log, "FHttpNetworkReplayStreamer::HttpStartDownloadingFinished. Viewer: %ls, State: %ls, NumChunks: %i, DemoTime: %2.2f", *ViewerName, *State, NumTotalStreamChunks, (float)TotalDemoTimeInMS / 1000 )
1917   Если ( NumTotalStreamChunks == 0 )
1919     Вызывает UE_LOGF( LogHttpReplay, Warning, "FHttpNetworkReplayStreamer::HttpStartDownloadingFinished. NO CHUNKS" )
1921     Вызывает StartStreamingDelegate.ExecuteIfBound(FStartStreamingResult())
1924     Записывает в StartStreamingDelegate значение FStartStreamingCallback()
1926     Вызывает SetLastError(EHttpReplayResult::InvalidPayload)
1929 Иначе
1931   Вызывает UE_LOGF( LogHttpReplay, Error, "FHttpNetworkReplayStreamer::HttpStartDownloadingFinished. FAILED, %ls", *BuildRequestErrorString( HttpRequest, HttpResponse ) )
1933   Вызывает StartStreamingDelegate.ExecuteIfBound(FStartStreamingResult())
1936   Записывает в StartStreamingDelegate значение FStartStreamingCallback()
1938   Вызывает SetLastError(EHttpReplayResult::InvalidHttpResponse)
```

<a id="sym-1495311"></a>

## FHttpNetworkReplayStreamer::HttpDownloadHeaderFinished

Source/Runtime/NetworkReplayStreaming/HttpNetworkReplayStreaming/Private/HttpNetworkReplayStreaming.cpp, строка 1942 · function

```
void FHttpNetworkReplayStreamer::HttpDownloadHeaderFinished(FHttpRequestPtr HttpRequest,FHttpResponsePtr HttpResponse,bool bSucceeded,FDownloadHeaderCallback Delegate)
```

AST · строки 1942–1971

```
1944 Вызывает RequestFinished(EReplayStreamerState::Playback, EQueuedHttpRequestType::DownloadingHeader, HttpRequest )
1946 Вызывает check( StreamArchive.IsLoading() )
1948 Объявляет — FDownloadHeaderResult Result;
1949 Если ( bSucceeded && HttpResponse->GetResponseCode() == EHttpResponseCodes::Ok )
1951   Записывает в Result.Result значение EStreamingOperationResult::Success
1952   Вызывает HeaderArchive.Buffer.Append( HttpResponse->GetContent() )
1954   Вызывает UE_LOGF( LogHttpReplay, Log, "FHttpNetworkReplayStreamer::HttpDownloadHeaderFinished. Size: %i", HeaderArchive.Buffer.Num() )
1956 Иначе
1959   Вызывает UE_LOGF( LogHttpReplay, Error, "FHttpNetworkReplayStreamer::HttpDownloadHeaderFinished. FAILED, %ls", *BuildRequestErrorString( HttpRequest, HttpResponse ) )
1961   Вызывает StreamArchive.Buffer.Empty()
1962   Вызывает StartStreamingDelegate.ExecuteIfBound(FStartStreamingResult())
1965   Записывает в StartStreamingDelegate значение FStartStreamingCallback()
1967   Вызывает SetLastError(EHttpReplayResult::InvalidHttpResponse)
1970 Вызывает Delegate.ExecuteIfBound(Result)
```

<a id="sym-1495312"></a>

## FHttpNetworkReplayStreamer::DecompressResponse

Source/Runtime/NetworkReplayStreaming/HttpNetworkReplayStreaming/Private/HttpNetworkReplayStreaming.cpp, строка 1973 · function

```
bool FHttpNetworkReplayStreamer::DecompressResponse(FHttpResponsePtr HttpResponse,TArray<uint8> & ResultBuffer) const
```

AST · строки 1973–1998

```
1975 Если ( SupportsCompression() )
1977   Вызывает SCOPE_CYCLE_COUNTER( STAT_HttpReplay_DecompressTime )
1979   Объявляет — FHttpStreamFArchive Compressed;
1980   Записывает в Compressed.Buffer значение HttpResponse->GetContent()
1982   Объявляет — TArray< uint8 > Uncompressed;
1983   Если ( !DecompressBuffer( Compressed, Uncompressed ) )
1985     Вызывает ResultBuffer.Empty()
1986     Вызывает UE_LOGF( LogHttpReplay, Error, "FHttpNetworkReplayStreamer::DecompressResponse. DecompressBuffer FAILED." )
1987     Возвращает false
1990   Вызывает ResultBuffer.Append(Uncompressed)
1992 Иначе
1994   Вызывает ResultBuffer.Append(HttpResponse->GetContent())
1997 Возвращает true
```

<a id="sym-1495313"></a>

## FHttpNetworkReplayStreamer::HttpDownloadFinished

Source/Runtime/NetworkReplayStreaming/HttpNetworkReplayStreaming/Private/HttpNetworkReplayStreaming.cpp, строка 2000 · function

```
void FHttpNetworkReplayStreamer::HttpDownloadFinished(FHttpRequestPtr HttpRequest,FHttpResponsePtr HttpResponse,bool bSucceeded,int32 RequestedStreamChunkIndex,bool bStreamWasLive)
```

AST · строки 2000–2108

```
2002 Вызывает LLM_SCOPE(ELLMTag::Replays)
2004 Вызывает RequestFinished(EReplayStreamerState::Playback, EQueuedHttpRequestType::DownloadingStream, HttpRequest )
2006 Вызывает check( StreamArchive.IsLoading() )
2008 Если ( bSucceeded && HttpResponse->GetResponseCode() == EHttpResponseCodes::Ok )
2011   Если ( RequestedStreamChunkIndex != StreamChunkIndex )
2013     Вызывает UE_LOGF( LogHttpReplay, Error, "FHttpNetworkReplayStreamer::HttpDownloadFinished. StreamChunkIndex changed while request was in flight" )
2014     Вызывает StreamArchive.Buffer.Empty()
2015     Вызывает SetLastError(EHttpReplayResult::DataUnavailable)
2016     Завершает вызов без значения
2019   Если ( HttpResponse->GetHeader( TEXT( "NumChunks" ) ) == TEXT( "" ) )
2022     Вызывает UE_LOGF( LogHttpReplay, Log, "FHttpNetworkReplayStreamer::HttpDownloadFinished. NO HEADER FIELDS. Live: %i, Progress: %i / %i, Start: %i, End: %i, DemoTime: %2.2f", ( int )bStreamIsLive, StreamChunkIndex, NumTotalStreamChunks, ( int )StreamTimeRangeStart, ( int )StreamTimeRangeEnd, ( float )TotalDemoTimeInMS / 1000 )
2023     Завершает вызов без значения
2026   Объявляет — const int32 NewNumTotalStreamChunks = FCString::Atoi( *HttpResponse->GetHeader( TEXT( "NumChunks" ) ) );
2027   Объявляет — const uint32 NewTotalDemoTimeInMS = FCString::Atoi( *HttpResponse->GetHeader( TEXT( "Time" ) ) );
2030   Если ( NewNumTotalStreamChunks > NumTotalStreamChunks )
2032     Записывает в NumTotalStreamChunks значение NewNumTotalStreamChunks
2035   Если ( NewTotalDemoTimeInMS > TotalDemoTimeInMS )
2037     Записывает в TotalDemoTimeInMS значение NewTotalDemoTimeInMS
2040   Объявляет — const bool bNewStreamIsLive = HttpResponse->GetHeader( TEXT( "State" ) ) == TEXT( "Live" );
2042   Если ( bStreamIsLive && !bNewStreamIsLive )
2044     Записывает в bStreamIsLive значение bNewStreamIsLive
2047   Если ( HttpResponse->GetContent().Num() > 0 || bStreamIsLive )
2049     Если ( HttpResponse->GetContent().Num() > 0 )
2051       Если ( StreamArchive.Buffer.Num() == 0 )
2054         Записывает в StreamTimeRangeStart значение FCString::Atoi( *HttpResponse->GetHeader( TEXT( "MTime1" ) ) )
2058       Записывает в StreamTimeRangeEnd значение FCString::Atoi( *HttpResponse->GetHeader( TEXT( "MTime2" ) ) )
2061       Вызывает AddResponseToCache( HttpRequest, HttpResponse )
2063       Если (!DecompressResponse(HttpResponse, StreamArchive.Buffer))
2065         Вызывает SetLastError(EHttpReplayResult::DecompressionFailed)
2066         Завершает вызов без значения
2069       Операция — StreamChunkIndex++
2071     Иначе
2071       Если ( HighPriorityEndTime != 0 )
2075         Вызывает UE_LOGF( LogHttpReplay, Warning, "FHttpNetworkReplayStreamer::HttpDownloadFinished. HighPriorityEndTime != 0. Live: %i, Progress: %i / %i, Start: %i, End: %i, DemoTime: %2.2f", ( int )bStreamIsLive, StreamChunkIndex, NumTotalStreamChunks, ( int )StreamTimeRangeStart, ( int )StreamTimeRangeEnd, ( float )TotalDemoTimeInMS / 1000 )
2076         Записывает в HighPriorityEndTime значение 0
2079     Вызывает UE_LOGF( LogHttpReplay, Verbose, "FHttpNetworkReplayStreamer::HttpDownloadFinished. Live: %i, Progress: %i / %i, Start: %i, End: %i, DemoTime: %2.2f", (int)bStreamIsLive, StreamChunkIndex, NumTotalStreamChunks, (int)StreamTimeRangeStart, (int)StreamTimeRangeEnd, (float)TotalDemoTimeInMS / 1000 )
2081   Иначе
2085     Если ( !bStreamWasLive )
2087       Вызывает UE_LOGF( LogHttpReplay, Error, "FHttpNetworkReplayStreamer::HttpDownloadFinished. FAILED (no content when not live). Live: %i, Progress: %i / %i, Start: %i, End: %i, DemoTime: %2.2f. %ls", ( int )bStreamIsLive, StreamChunkIndex, NumTotalStreamChunks, ( int )StreamTimeRangeStart, ( int )StreamTimeRangeEnd, ( float )TotalDemoTimeInMS / 1000, *BuildRequestErrorString( HttpRequest, HttpResponse ) )
2088       Вызывает StreamArchive.Buffer.Empty()
2089       Вызывает SetLastError(EHttpReplayResult::InvalidHttpResponse)
2093 Иначе
2095   Если ( bStreamIsLive )
2097     Записывает в bStreamIsLive значение false
2099     Вызывает UE_LOGF( LogHttpReplay, Warning, "FHttpNetworkReplayStreamer::HttpDownloadFinished. Failed live, turning off live flag. Response code: %d, Live: %i, Progress: %i / %i, Start: %i, End: %i, DemoTime: %2.2f", HttpResponse.IsValid() ? HttpResponse->GetResponseCode() : 0, ( int )bStreamIsLive, StreamChunkIndex, NumTotalStreamChunks, ( int )StreamTimeRangeStart, ( int )StreamTimeRangeEnd, ( float )TotalDemoTimeInMS / 1000 )
2101   Иначе
2103     Вызывает UE_LOGF( LogHttpReplay, Error, "FHttpNetworkReplayStreamer::HttpDownloadFinished. FAILED, %ls", *BuildRequestErrorString( HttpRequest, HttpResponse ) )
2104     Вызывает StreamArchive.Buffer.Empty()
2105     Вызывает SetLastError(EHttpReplayResult::InvalidHttpResponse)
```

<a id="sym-1495314"></a>

## FHttpNetworkReplayStreamer::HttpDownloadCheckpointFinished

Source/Runtime/NetworkReplayStreaming/HttpNetworkReplayStreaming/Private/HttpNetworkReplayStreaming.cpp, строка 2110 · function

```
void FHttpNetworkReplayStreamer::HttpDownloadCheckpointFinished(FHttpRequestPtr HttpRequest,FHttpResponsePtr HttpResponse,bool bSucceeded)
```

AST с фрагментами · строки 2110–2218

```
2112 Вызывает UE_LOGF( LogHttpReplay, Verbose, "FHttpNetworkReplayStreamer::HttpDownloadCheckpointFinished." )
2114 Вызывает RequestFinished(EReplayStreamerState::Playback, EQueuedHttpRequestType::DownloadingCheckpoint, HttpRequest )
2116 Вызывает check( StreamArchive.IsLoading() )
2117 Вызывает check( GotoCheckpointDelegate.IsBound() )
2118 Вызывает check( DownloadCheckpointIndex >= 0 )
2123 Если ( bStopStreamingCalled )
2125   Вызывает GotoCheckpointDelegate.ExecuteIfBound(FGotoResult())
2126   Записывает в GotoCheckpointDelegate значение FGotoCallback()
2127   Записывает в DownloadCheckpointIndex значение -1
2128   Записывает в LastGotoTimeInMS значение -1
2129   Завершает вызов без значения
2132 Если ( bSucceeded && HttpResponse->GetResponseCode() == EHttpResponseCodes::Ok )
2134   Если ( HttpResponse->GetContent().Num() == 0 )
2136     Вызывает UE_LOGF( LogHttpReplay, Warning, "FHttpNetworkReplayStreamer::HttpDownloadCheckpointFinished. Checkpoint empty." )
2137     Вызывает GotoCheckpointDelegate.ExecuteIfBound(FGotoResult())
2138     Записывает в GotoCheckpointDelegate значение FGotoCallback()
2139     Завершает вызов без значения
2143   Вызывает AddResponseToCache( HttpRequest, HttpResponse )
2145   Вызывает CheckpointArchive.Buffer.Empty()
2148   Если (!DecompressResponse(HttpResponse, CheckpointArchive.Buffer))
2150     Вызывает GotoCheckpointDelegate.ExecuteIfBound(FGotoResult())
2151     Записывает в GotoCheckpointDelegate значение FGotoCallback()
2152     Записывает в DownloadCheckpointIndex значение -1
2153     Записывает в LastGotoTimeInMS значение -1
2154     Завершает вызов без значения
2157   Записывает в CheckpointArchive.Pos значение 0
2160   Вызывает StreamArchive.Buffer.Empty()
2161   Записывает в StreamArchive.Pos значение 0
2162   Записывает в StreamArchive.bAtEndOfReplay значение false
2165   Записывает в HighPriorityEndTime значение 0
2168   Записывает в StreamTimeRangeStart значение 0
2169   Записывает в StreamTimeRangeEnd значение 0
2172   Объявляет — const FReplayEventListItem& Checkpoint = CheckpointList.ReplayEvents[DownloadCheckpointIndex];
2173   Записывает в StreamChunkIndex значение FCString::Atoi( *Checkpoint.Metadata )
2175   Записывает в LastChunkTime значение 0
2178   Если ( LastGotoTimeInMS >= 0 && StreamChunkIndex >= NumTotalStreamChunks )
2180     Вызывает UE_LOG( LogHttpReplay, Warning, TEXT( "FHttpNetworkReplayStreamer::HttpDownloadCheckpointFinished. Clamped to checkpoint: %" INT64_FMT ), LastGotoTimeInMS )
2182     Записывает в StreamTimeRangeStart значение Checkpoint.Time1
2183     Записывает в StreamTimeRangeEnd значение Checkpoint.Time1
2184     Записывает в LastGotoTimeInMS значение -1
2187   Если ( LastGotoTimeInMS >= 0 )
2190     Вызывает SetHighPriorityTimeRange(Checkpoint.Time1, IntCastChecked<uint32>(LastGotoTimeInMS))
2193     Обновляет LastGotoTimeInMS операцией -= с Checkpoint.Time1
2197   Объявляет — FGotoResult Result;
2198   Записывает в Result.Result значение EStreamingOperationResult::Success
2199   Записывает в Result.ExtraTimeMS значение LastGotoTimeInMS
2200   Записывает в Result.CheckpointInfo.CheckpointIndex значение DownloadCheckpointIndex
2201   Записывает в Result.CheckpointInfo.CheckpointStartTime значение Checkpoint.Time1
2203   Вызывает GotoCheckpointDelegate.ExecuteIfBound(Result)
2205   Вызывает UE_LOGF( LogHttpReplay, Verbose, "FHttpNetworkReplayStreamer::HttpDownloadCheckpointFinished. SUCCESS. StreamChunkIndex: %i", StreamChunkIndex )
2207 Иначе
2210   Вызывает UE_LOGF( LogHttpReplay, Error, "FHttpNetworkReplayStreamer::HttpDownloadCheckpointFinished. FAILED, %ls", *BuildRequestErrorString( HttpRequest, HttpResponse ) )
2211   Вызывает GotoCheckpointDelegate.ExecuteIfBound(FGotoResult())
2215 Записывает в GotoCheckpointDelegate значение FGotoCallback()
2216 Записывает в DownloadCheckpointIndex значение -1
2217 Записывает в LastGotoTimeInMS значение -1
```

<a id="sym-1495315"></a>

## FHttpNetworkReplayStreamer::HttpRefreshViewerFinished

Source/Runtime/NetworkReplayStreaming/HttpNetworkReplayStreaming/Private/HttpNetworkReplayStreaming.cpp, строка 2220 · function

```
void FHttpNetworkReplayStreamer::HttpRefreshViewerFinished(FHttpRequestPtr HttpRequest,FHttpResponsePtr HttpResponse,bool bSucceeded)
```

AST · строки 2220–2245

```
2222 Объявляет — TSharedPtr< FQueuedHttpRequest > SavedFlightHttpRequest = InFlightHttpRequest;
2224 Вызывает RequestFinished(EReplayStreamerState::Playback, EQueuedHttpRequestType::RefreshingViewer, HttpRequest )
2226 Если ( !bSucceeded || HttpResponse->GetResponseCode() != EHttpResponseCodes::NoContent )
2228   Объявляет — static const int32 MaxViewerRefreshFails = 6;
2230   Если ( ++RefreshViewerFails > MaxViewerRefreshFails )
2232     Вызывает UE_LOGF( LogHttpReplay, Error, "FHttpNetworkReplayStreamer::HttpRefreshViewerFinished. FAILED, %ls", *BuildRequestErrorString( HttpRequest, HttpResponse ) )
2233     Вызывает SetLastError(EHttpReplayResult::InvalidHttpResponse)
2235   Иначе
2237     Объявляет — const int32 RetriesLeft = MaxViewerRefreshFails - RefreshViewerFails;
2238     Вызывает UE_LOGF( LogHttpReplay, Warning, "FHttpNetworkReplayStreamer::HttpRefreshViewerFinished. Failed. Retries left: %i, %ls", RetriesLeft, *BuildRequestErrorString( HttpRequest, HttpResponse ) )
2241 Иначе
2243   Записывает в RefreshViewerFails значение 0
```

<a id="sym-1495316"></a>

## FHttpNetworkReplayStreamer::HttpEnumerateSessionsFinished

Source/Runtime/NetworkReplayStreaming/HttpNetworkReplayStreaming/Private/HttpNetworkReplayStreaming.cpp, строка 2247 · function

```
void FHttpNetworkReplayStreamer::HttpEnumerateSessionsFinished(FHttpRequestPtr HttpRequest,FHttpResponsePtr HttpResponse,bool bSucceeded,FEnumerateStreamsCallback Delegate)
```

AST · строки 2247–2296

```
2249 Вызывает check( InFlightHttpRequest.IsValid() )
2250 Вызывает check( InFlightHttpRequest->Request == HttpRequest )
2251 Вызывает check( InFlightHttpRequest->Type == EQueuedHttpRequestType::EnumeratingSessions )
2253 Записывает в InFlightHttpRequest значение NULL
2255 Объявляет — FEnumerateStreamsResult Result;
2256 Если ( bSucceeded && HttpResponse->GetResponseCode() == EHttpResponseCodes::Ok )
2258   Вызывает UE_LOGF( LogHttpReplay, Verbose, "FHttpNetworkReplayStreamer::HttpEnumerateSessionsFinished." )
2260   Объявляет — TArray<FNetworkReplayStreamInfo> Streams;
2261   Объявляет — FString JsonString = HttpResponse->GetContentAsString();
2263   Объявляет — FNetworkReplayList ReplayList;
2265   Если ( !ReplayList.FromJson( JsonString ) )
2267     Вызывает UE_LOGF( LogHttpReplay, Warning, "FHttpNetworkReplayStreamer::HttpEnumerateSessionsFinished. FromJson FAILED" )
2269   Иначе
2271     Записывает в Result.Result значение EStreamingOperationResult::Success
2272     Цикл — for (int32 i = 0; i < ReplayList.Replays.Num(); i++)
2274       Объявляет — FNetworkReplayStreamInfo NewStream;
2276       Записывает в NewStream.Name значение ReplayList.Replays[i].SessionName
2277       Записывает в NewStream.FriendlyName значение ReplayList.Replays[i].FriendlyName
2278       Записывает в NewStream.Timestamp значение ReplayList.Replays[i].Timestamp
2279       Записывает в NewStream.SizeInBytes значение ReplayList.Replays[i].SizeInBytes
2280       Записывает в NewStream.LengthInMS значение ReplayList.Replays[i].DemoTimeInMs
2281       Записывает в NewStream.NumViewers значение ReplayList.Replays[i].NumViewers
2282       Записывает в NewStream.bIsLive значение ReplayList.Replays[i].bIsLive
2283       Записывает в NewStream.Changelist значение ReplayList.Replays[i].Changelist
2284       Записывает в NewStream.bShouldKeep значение ReplayList.Replays[i].bShouldKeep
2286       Вызывает Result.FoundStreams.Add(NewStream)
2290 Иначе
2292   Вызывает UE_LOGF( LogHttpReplay, Warning, "FHttpNetworkReplayStreamer::HttpEnumerateSessionsFinished. FAILED, %ls", *BuildRequestErrorString( HttpRequest, HttpResponse ) )
2295 Вызывает Delegate.Execute(Result)
```

<a id="sym-1495317"></a>

## FHttpNetworkReplayStreamer::HttpEnumerateCheckpointsFinished

Source/Runtime/NetworkReplayStreaming/HttpNetworkReplayStreaming/Private/HttpNetworkReplayStreaming.cpp, строка 2298 · function

```
void FHttpNetworkReplayStreamer::HttpEnumerateCheckpointsFinished(FHttpRequestPtr HttpRequest,FHttpResponsePtr HttpResponse,bool bSucceeded)
```

AST · строки 2298–2334

```
2300 Вызывает RequestFinished(EReplayStreamerState::Playback, EQueuedHttpRequestType::EnumeratingCheckpoints, HttpRequest )
2302 Объявляет — FStartStreamingResult Result;
2303 Записывает в Result.bRecording значение false
2305 Если ( bSucceeded && HttpResponse->GetResponseCode() == EHttpResponseCodes::Ok )
2307   Вызывает UE_LOGF( LogHttpReplay, Verbose, "FHttpNetworkReplayStreamer::HttpEnumerateCheckpointsFinished." )
2309   Объявляет — FString JsonString = HttpResponse->GetContentAsString();
2311   Вызывает CheckpointList.ReplayEvents.Empty()
2313   Если ( !CheckpointList.FromJson( JsonString ) )
2315     Вызывает UE_LOGF( LogHttpReplay, Warning, "FHttpNetworkReplayStreamer::HttpEnumerateCheckpointsFinished. FromJson FAILED" )
2316     Вызывает SetLastError(EHttpReplayResult::FailedJsonParse)
2318   Иначе
2321     Вызывает Algo::SortBy(CheckpointList.ReplayEvents, &FReplayEventListItem::Time1)
2323     Записывает в Result.Result значение EStreamingOperationResult::Success
2326 Иначе
2328   Вызывает UE_LOGF( LogHttpReplay, Warning, "FHttpNetworkReplayStreamer::HttpEnumerateCheckpointsFinished. FAILED, %ls", *BuildRequestErrorString( HttpRequest, HttpResponse ) )
2329   Вызывает SetLastError(EHttpReplayResult::InvalidHttpResponse)
2332 Вызывает StartStreamingDelegate.ExecuteIfBound(Result)
2333 Записывает в StartStreamingDelegate значение FStartStreamingCallback()
```

<a id="sym-1495318"></a>

## FHttpNetworkReplayStreamer::HttpEnumerateEventsFinished

Source/Runtime/NetworkReplayStreaming/HttpNetworkReplayStreaming/Private/HttpNetworkReplayStreaming.cpp, строка 2336 · function

```
void FHttpNetworkReplayStreamer::HttpEnumerateEventsFinished(FHttpRequestPtr HttpRequest,FHttpResponsePtr HttpResponse,bool bSucceeded,FEnumerateEventsCallback Delegate)
```

AST · строки 2336–2364

```
2338 Вызывает RequestFinished(StreamerState, EQueuedHttpRequestType::EnumeratingCustomEvent, HttpRequest)
2340 Объявляет — FEnumerateEventsResult Result;
2342 Если (bSucceeded && HttpResponse->GetResponseCode() == EHttpResponseCodes::Ok)
2344   Объявляет — FReplayEventList EventList;
2345   Объявляет — FString JsonString = HttpResponse->GetContentAsString();
2346   Если (Result.ReplayEventList.FromJson(JsonString))
2348     Вызывает UE_LOGF(LogHttpReplay, Verbose, "FHttpNetworkReplayStreamer::HttpEnumerateEventsFinished. %ls", *JsonString)
2349     Записывает в Result.Result значение EStreamingOperationResult::Success
2351   Иначе
2353     Вызывает UE_LOGF(LogHttpReplay, Warning, "FHttpNetworkReplayStreamer::HttpEnumerateEventsFinished. FromJson FAILED")
2354     Вызывает SetLastError(EHttpReplayResult::FailedJsonParse)
2357 Иначе
2359   Вызывает UE_LOGF( LogHttpReplay, Warning, "FHttpNetworkReplayStreamer::HttpEnumerateEventsFinished. FAILED, %ls", *BuildRequestErrorString( HttpRequest, HttpResponse ) )
2360   Вызывает SetLastError(EHttpReplayResult::InvalidHttpResponse)
2363 Вызывает Delegate.ExecuteIfBound(Result)
```

<a id="sym-1495319"></a>

## FHttpNetworkReplayStreamer::HttpAddUserFinished

Source/Runtime/NetworkReplayStreaming/HttpNetworkReplayStreaming/Private/HttpNetworkReplayStreaming.cpp, строка 2366 · function

```
void FHttpNetworkReplayStreamer::HttpAddUserFinished(FHttpRequestPtr HttpRequest,FHttpResponsePtr HttpResponse,bool bSucceeded)
```

AST · строки 2366–2379

```
2368 Вызывает RequestFinished(EReplayStreamerState::Recording, EQueuedHttpRequestType::AddingUser, HttpRequest )
2370 Если ( bSucceeded && HttpResponse->GetResponseCode() == EHttpResponseCodes::NoContent )
2372   Вызывает UE_LOGF( LogHttpReplay, Verbose, "FHttpNetworkReplayStreamer::HttpAddUserFinished." )
2374 Иначе
2377   Вызывает UE_LOGF( LogHttpReplay, Warning, "FHttpNetworkReplayStreamer::HttpAddUserFinished. FAILED, %ls", *BuildRequestErrorString( HttpRequest, HttpResponse ) )
```

<a id="sym-1495320"></a>

## FHttpNetworkReplayStreamer::ProcessNextHttpRequest

Source/Runtime/NetworkReplayStreaming/HttpNetworkReplayStreaming/Private/HttpNetworkReplayStreaming.cpp, строка 2381 · function

```
bool FHttpNetworkReplayStreamer::ProcessNextHttpRequest()
```

AST · строки 2381–2465

```
2383 Если ( IsHttpRequestInFlight() )
2385   Если ( InFlightHttpRequest->NextRetryTime > 0.0f )
2387     Если ( FPlatformTime::Seconds() > InFlightHttpRequest->NextRetryTime )
2389       Записывает в InFlightHttpRequest->NextRetryTime значение 0.0f
2390       Вызывает InFlightHttpRequest->Request->ProcessRequest()
2395   Возвращает false
2398 Если ( QueuedHttpRequests.Num() > 0 )
2400   Объявляет — TSharedPtr< FQueuedHttpRequest > QueuedRequest = QueuedHttpRequests[0];
2402   Вызывает QueuedHttpRequests.RemoveAt( 0 )
2404   Вызывает UE_LOGF( LogHttpReplay, Verbose, "FHttpNetworkReplayStreamer::ProcessNextHttpRequest. Dequeue Type: %ls", EQueuedHttpRequestType::ToString( QueuedRequest->Type ) )
2406   Вызывает check( !InFlightHttpRequest.IsValid() )
2409   Если ( QueuedRequest->Type == EQueuedHttpRequestType::UploadHeader )
2411     Вызывает check( !SessionName.IsEmpty() )
2412     Вызывает UploadHeader()
2413     Возвращает ProcessNextHttpRequest()
2415   Иначе
2415     Если ( QueuedRequest->Type == EQueuedHttpRequestType::StopStreaming )
2417       Вызывает check( IsStreaming() )
2418       Записывает в StreamerState значение EReplayStreamerState::Idle
2419       Записывает в bStopStreamingCalled значение false
2420       Вызывает ensure( QueuedHttpRequests.Num() == 0 )
2421       Возвращает ProcessNextHttpRequest()
2424   Если ( !QueuedRequest->PreProcess( this, ServerURL, SessionName ) )
2427     Возвращает ProcessNextHttpRequest()
2431   Если ( !QueuedRequest->Request.IsValid() )
2433     Возвращает ProcessNextHttpRequest()
2436   Записывает в InFlightHttpRequest значение QueuedRequest
2438   Объявляет — FCachedResponse* CachedResponse = ResponseCache.Find( InFlightHttpRequest->Request->GetURL() );
2440   Если ( CachedResponse != nullptr )
2442     Если ( InFlightHttpRequest->Request->OnProcessRequestComplete().IsBound() )
2445       Записывает в CachedResponse->LastAccessTime значение FPlatformTime::Seconds()
2446       Вызывает InFlightHttpRequest->Request->OnProcessRequestComplete().ExecuteIfBound( InFlightHttpRequest->Request, CachedResponse->Response, true )
2449       Возвращает ProcessNextHttpRequest()
2451     Иначе
2454       Вызывает ResponseCache.Remove( InFlightHttpRequest->Request->GetURL() )
2458   Вызывает ProcessRequestInternal( InFlightHttpRequest->Request )
2461   Возвращает true
2464 Возвращает false
```

<a id="sym-1495321"></a>

## FHttpNetworkReplayStreamer::ProcessRequestInternal

Source/Runtime/NetworkReplayStreaming/HttpNetworkReplayStreaming/Private/HttpNetworkReplayStreaming.cpp, строка 2467 · function

```
void FHttpNetworkReplayStreamer::ProcessRequestInternal(TSharedPtr<class IHttpRequest,ESPMode::ThreadSafe> Request)
```

Передаёт управление Request->ProcessRequest без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 2467–2470

```
2469 Вызывает Request->ProcessRequest()
```

<a id="sym-1495322"></a>

## FHttpNetworkReplayStreamer::Tick

Source/Runtime/NetworkReplayStreaming/HttpNetworkReplayStreaming/Private/HttpNetworkReplayStreaming.cpp, строка 2472 · function

```
void FHttpNetworkReplayStreamer::Tick(const float DeltaTime)
```

AST · строки 2472–2517

```
2474 Вызывает LLM_SCOPE(ELLMTag::Replays)
2477 Если ( ProcessNextHttpRequest() )
2479   Вызывает check( IsHttpRequestInFlight() )
2482 Если ( bStopStreamingCalled )
2484   Завершает вызов без значения
2487 Если ( StreamerState == EReplayStreamerState::Recording )
2489   Вызывает ConditionallyFlushStream()
2491 Иначе
2491   Если ( StreamerState == EReplayStreamerState::Playback )
2493     Если ( IsTaskPendingOrInFlight( EQueuedHttpRequestType::StartDownloading ) )
2496       Завершает вызов без значения
2501     Если ( HighPriorityEndTime > 0 && StreamTimeRangeEnd >= HighPriorityEndTime )
2503       Записывает в HighPriorityEndTime значение 0
2507     Если ( StreamChunkIndex >= NumTotalStreamChunks && !bStreamIsLive )
2510       Записывает в StreamArchive.bAtEndOfReplay значение true
2513     Вызывает ConditionallyRefreshViewer()
2514     Вызывает ConditionallyDownloadNextChunk()
2515     Вызывает ConditionallyEnumerateCheckpoints()
```

<a id="sym-1495323"></a>

## FHttpNetworkReplayStreamer::IsHttpRequestInFlight

Source/Runtime/NetworkReplayStreaming/HttpNetworkReplayStreaming/Private/HttpNetworkReplayStreaming.cpp, строка 2519 · function

```
bool FHttpNetworkReplayStreamer::IsHttpRequestInFlight() const
```

Возвращает результат InFlightHttpRequest.IsValid без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 2519–2522

```
2521 Возвращает InFlightHttpRequest.IsValid()
```

<a id="sym-1495324"></a>

## FHttpNetworkReplayStreamer::HasPendingHttpRequests

Source/Runtime/NetworkReplayStreaming/HttpNetworkReplayStreaming/Private/HttpNetworkReplayStreaming.cpp, строка 2524 · function

```
bool FHttpNetworkReplayStreamer::HasPendingHttpRequests() const
```

AST · строки 2524–2528

```
2527 Возвращает IsHttpRequestInFlight() || QueuedHttpRequests.Num() > 0
```

<a id="sym-1495325"></a>

## FHttpNetworkReplayStreamer::IsStreaming

Source/Runtime/NetworkReplayStreaming/HttpNetworkReplayStreaming/Private/HttpNetworkReplayStreaming.cpp, строка 2530 · function

```
bool FHttpNetworkReplayStreamer::IsStreaming() const
```

Результат определяет оператор != для левого операнда StreamerState и правого операнда EReplayStreamerState::Idle.

AST · строки 2530–2533

```
2532 Возвращает StreamerState != EReplayStreamerState::Idle
```

<a id="sym-1495326"></a>

## FHttpNetworkReplayStreamer::HttpDownloadCheckpointDeltaFinished

Source/Runtime/NetworkReplayStreaming/HttpNetworkReplayStreaming/Private/HttpNetworkReplayStreaming.cpp, строка 2535 · function

```
void FHttpNetworkReplayStreamer::HttpDownloadCheckpointDeltaFinished(FHttpRequestPtr HttpRequest,FHttpResponsePtr HttpResponse,bool bSucceeded)
```

AST с фрагментами · строки 2535–2678

```
2537 Вызывает UE_LOGF( LogHttpReplay, Verbose, "FHttpNetworkReplayStreamer::HttpDownloadCheckpointDeltaFinished." )
2539 Вызывает RequestFinished(EReplayStreamerState::Playback, EQueuedHttpRequestType::DownloadingCheckpoint, HttpRequest )
2541 Вызывает check( StreamArchive.IsLoading() )
2542 Вызывает check( GotoCheckpointDelegate.IsBound() )
2543 Вызывает check( DownloadCheckpointIndex >= 0 )
2544 Вызывает check( DeltaDownloadCheckpointIndex >= 0)
2549 Если ( bStopStreamingCalled )
2551   Вызывает GotoCheckpointDelegate.ExecuteIfBound(FGotoResult())
2552   Записывает в GotoCheckpointDelegate значение FGotoCallback()
2553   Записывает в DownloadCheckpointIndex значение -1
2554   Записывает в DeltaDownloadCheckpointIndex значение -1
2555   Записывает в LastGotoTimeInMS значение -1
2556   Завершает вызов без значения
2559 Если ( bSucceeded && HttpResponse->GetResponseCode() == EHttpResponseCodes::Ok )
2561   Если ( HttpResponse->GetContent().Num() == 0 )
2563     Вызывает UE_LOGF( LogHttpReplay, Warning, "FHttpNetworkReplayStreamer::HttpDownloadCheckpointDeltaFinished. Checkpoint empty." )
2564     Вызывает GotoCheckpointDelegate.ExecuteIfBound(FGotoResult())
2565     Записывает в GotoCheckpointDelegate значение FGotoCallback()
2566     Записывает в DownloadCheckpointIndex значение -1
2567     Записывает в DeltaDownloadCheckpointIndex значение -1
2568     Записывает в LastGotoTimeInMS значение -1
2569     Завершает вызов без значения
2573   Вызывает AddResponseToCache( HttpRequest, HttpResponse )
2576   Если (DeltaDownloadCheckpointIndex == 0)
2578     Вызывает CheckpointArchive.Buffer.Empty()
2581   Объявляет — uint32 CheckpointSize = 0;
2583   Объявляет — FMemoryReader ContentAr(HttpResponse->GetContent(), true);
2584   Операция — ContentAr << CheckpointSize
2586   Объявляет — FMemoryWriter CheckpointAr(CheckpointArchive.Buffer, true);
2587   Вызывает CheckpointAr.Seek(CheckpointAr.TotalSize())
2588   Операция — CheckpointAr << CheckpointSize
2591   Если (!DecompressResponse(HttpResponse, CheckpointArchive.Buffer))
2593     Вызывает GotoCheckpointDelegate.ExecuteIfBound(FGotoResult())
2594     Записывает в GotoCheckpointDelegate значение FGotoCallback()
2595     Записывает в DownloadCheckpointIndex значение -1
2596     Записывает в DeltaDownloadCheckpointIndex значение -1
2597     Записывает в LastGotoTimeInMS значение -1
2598     Завершает вызов без значения
2601   Если (DeltaDownloadCheckpointIndex < DownloadCheckpointIndex)
2603     Операция — DeltaDownloadCheckpointIndex++
2604     Вызывает check(CheckpointList.ReplayEvents.IsValidIndex(DeltaDownloadCheckpointIndex))
2606     Объявляет — TSharedRef<IHttpRequest, ESPMode::ThreadSafe> NextHttpRequest = FHttpModule::Get().CreateRequest();
2609     Вызывает NextHttpRequest->SetURL( FString::Printf( TEXT( "%sevent/%s" ), *ServerURL, *CheckpointList.ReplayEvents[DeltaDownloadCheckpointIndex].ID ) )
2610     Вызывает NextHttpRequest->SetVerb( TEXT( "GET" ) )
2612     Вызывает NextHttpRequest->OnProcessRequestComplete().BindRaw( this, &FHttpNetworkReplayStreamer::HttpDownloadCheckpointDeltaFinished )
2614     Вызывает AddRequestToQueue( EQueuedHttpRequestType::DownloadingCheckpoint, NextHttpRequest )
2615     Завершает вызов без значения
2617   Иначе
2619     Записывает в CheckpointArchive.Pos значение 0
2622     Вызывает StreamArchive.Buffer.Empty()
2623     Записывает в StreamArchive.Pos значение 0
2624     Записывает в StreamArchive.bAtEndOfReplay значение false
2627     Записывает в HighPriorityEndTime значение 0
2630     Записывает в StreamTimeRangeStart значение 0
2631     Записывает в StreamTimeRangeEnd значение 0
2634     Записывает в StreamChunkIndex значение FCString::Atoi( *CheckpointList.ReplayEvents[ DownloadCheckpointIndex ].Metadata )
2636     Записывает в LastChunkTime значение 0
2639     Если ( LastGotoTimeInMS >= 0 && StreamChunkIndex >= NumTotalStreamChunks )
2641       Вызывает UE_LOG( LogHttpReplay, Warning, TEXT( "FHttpNetworkReplayStreamer::HttpDownloadCheckpointFinished. Clamped to checkpoint: %" INT64_FMT ), LastGotoTimeInMS )
2643       Записывает в StreamTimeRangeStart значение CheckpointList.ReplayEvents[DownloadCheckpointIndex].Time1
2644       Записывает в StreamTimeRangeEnd значение CheckpointList.ReplayEvents[DownloadCheckpointIndex].Time1
2645       Записывает в LastGotoTimeInMS значение -1
2648     Если ( LastGotoTimeInMS >= 0 )
2651       Вызывает SetHighPriorityTimeRange(CheckpointList.ReplayEvents[ DownloadCheckpointIndex ].Time1, IntCastChecked<uint32>(LastGotoTimeInMS))
2654       Обновляет LastGotoTimeInMS операцией -= с CheckpointList.ReplayEvents[ DownloadCheckpointIndex ].Time1
2658     Объявляет — FGotoResult Result;
2659     Записывает в Result.Result значение EStreamingOperationResult::Success
2660     Записывает в Result.ExtraTimeMS значение LastGotoTimeInMS
2661     Вызывает GotoCheckpointDelegate.ExecuteIfBound(Result)
2663     Вызывает UE_LOGF( LogHttpReplay, Verbose, "FHttpNetworkReplayStreamer::HttpDownloadCheckpointDeltaFinished. SUCCESS. StreamChunkIndex: %i", StreamChunkIndex )
2666 Иначе
2669   Вызывает UE_LOGF( LogHttpReplay, Error, "FHttpNetworkReplayStreamer::HttpDownloadCheckpointDeltaFinished. FAILED, %ls", *BuildRequestErrorString( HttpRequest, HttpResponse ) )
2670   Вызывает GotoCheckpointDelegate.ExecuteIfBound(FGotoResult())
2674 Записывает в GotoCheckpointDelegate значение FGotoCallback()
2675 Записывает в DownloadCheckpointIndex значение -1
2676 Записывает в DeltaDownloadCheckpointIndex значение -1
2677 Записывает в LastGotoTimeInMS значение -1
```

<a id="sym-1495327"></a>

## FHttpNetworkReplayStreamer::IsCheckpointTypeSupported

Source/Runtime/NetworkReplayStreaming/HttpNetworkReplayStreaming/Private/HttpNetworkReplayStreaming.cpp, строка 2680 · function

```
bool FHttpNetworkReplayStreamer::IsCheckpointTypeSupported(EReplayCheckpointType CheckpointType) const
```

AST · строки 2680–2693

```
2682 Объявляет — bool bSupported = false;
2684 Выбор ветви — switch (CheckpointType)
2686   Ветка EReplayCheckpointType::Full
2687   Ветка EReplayCheckpointType::Delta
2688     Записывает в bSupported значение true
2689     Выходит из ближайшего цикла или switch — break;
2692 Возвращает bSupported
```

<a id="sym-1495328"></a>

## IMPLEMENT_MODULE

Source/Runtime/NetworkReplayStreaming/HttpNetworkReplayStreaming/Private/HttpNetworkReplayStreaming.cpp, строка 2695 · function

```
IMPLEMENT_MODULE(FHttpNetworkReplayStreamingFactory,HttpNetworkReplayStreaming)
```

Границы Ctags · строки 2695–2704

```
2699 Объявляет — TSharedPtr< FHttpNetworkReplayStreamer > Streamer( new FHttpNetworkReplayStreamer );
2701 Вызывает HttpStreamers.Add( Streamer )
2703 Возвращает Streamer
```

<a id="sym-1495329"></a>

## FHttpNetworkReplayStreamingFactory::Tick

Source/Runtime/NetworkReplayStreaming/HttpNetworkReplayStreaming/Private/HttpNetworkReplayStreaming.cpp, строка 2706 · function

```
void FHttpNetworkReplayStreamingFactory::Tick(float DeltaTime)
```

AST · строки 2706–2725

```
2708 Цикл — for ( int i = HttpStreamers.Num() - 1; i >= 0; i-- )
2710   Вызывает check( HttpStreamers[i].IsValid() )
2712   Вызывает HttpStreamers[i]->Tick( DeltaTime )
2715   Если ( HttpStreamers[i].IsUnique() && !HttpStreamers[i]->HasPendingHttpRequests() )
2717     Если ( HttpStreamers[i]->IsStreaming() )
2719       Вызывает UE_LOGF( LogHttpReplay, Warning, "FHttpNetworkReplayStreamingFactory::Tick. Stream was stopped early." )
2722     Вызывает HttpStreamers.RemoveAt( i )
```

<a id="sym-1495330"></a>

## FHttpNetworkReplayStreamingFactory::GetStatId

Source/Runtime/NetworkReplayStreaming/HttpNetworkReplayStreaming/Private/HttpNetworkReplayStreaming.cpp, строка 2727 · function

```
TStatId FHttpNetworkReplayStreamingFactory::GetStatId() const
```

Передаёт управление RETURN_QUICK_DECLARE_CYCLE_STAT с аргументами  FHttpNetworkReplayStreamingFactory, STATGROUP_Tickables . Сам вызов записан как отдельная инструкция.

AST · строки 2727–2730

```
2729 Вызывает RETURN_QUICK_DECLARE_CYCLE_STAT( FHttpNetworkReplayStreamingFactory, STATGROUP_Tickables )
```

<a id="sym-1495331"></a>

## FHttpNetworkReplayStreamingFactory::HasPendingHttpRequests

Source/Runtime/NetworkReplayStreaming/HttpNetworkReplayStreaming/Private/HttpNetworkReplayStreaming.cpp, строка 2732 · function

```
bool FHttpNetworkReplayStreamingFactory::HasPendingHttpRequests() const
```

AST · строки 2732–2746

```
2734 Объявляет — bool bPendingRequests = false;
2736 Перебор — for (const TSharedPtr<FHttpNetworkReplayStreamer>& Streamer : HttpStreamers)
2738   Если (Streamer.IsValid() && Streamer->HasPendingHttpRequests())
2740     Записывает в bPendingRequests значение true
2741     Выходит из ближайшего цикла или switch — break;
2745 Возвращает bPendingRequests
```

<a id="sym-1495332"></a>

## FHttpNetworkReplayStreamingFactory::Flush

Source/Runtime/NetworkReplayStreaming/HttpNetworkReplayStreaming/Private/HttpNetworkReplayStreaming.cpp, строка 2748 · function

```
void FHttpNetworkReplayStreamingFactory::Flush()
```

AST · строки 2748–2793

```
2751 Объявляет — bool bFlushStreamersOnShutdown = false;
2752 Вызывает GConfig->GetBool(TEXT("HttpNetworkReplayStreamingFactory"), TEXT("bFlushStreamersOnShutdown"), bFlushStreamersOnShutdown, GEngineIni)
2754 Если (bFlushStreamersOnShutdown)
2756   Объявляет — double MaxFlushTimeSeconds = -1.0;
2757   Вызывает GConfig->GetDouble(TEXT("HttpNetworkReplayStreamingFactory"), TEXT("MaxFlushTimeSeconds"), MaxFlushTimeSeconds, GEngineIni)
2759   Объявляет — const double BeginWaitTime = FPlatformTime::Seconds();
2760   Объявляет — double LastTime = BeginWaitTime;
2761   Цикл с условием — while (HasPendingHttpRequests())
2763     Объявляет — const double AppTime = FPlatformTime::Seconds();
2764     Объявляет — const double TotalWait = AppTime - BeginWaitTime;
2766     Если ((MaxFlushTimeSeconds > 0) && (TotalWait > MaxFlushTimeSeconds))
2768       Вызывает UE_LOGF(LogHttpReplay, Display, "Abandoning streamer flush after waiting %0.2f seconds", TotalWait)
2769       Выходит из ближайшего цикла или switch — break;
2772     Объявляет — const float DeltaTime = FloatCastChecked<float>(AppTime - LastTime, UE::LWC::DefaultFloatPrecision);
2773     Вызывает Tick(DeltaTime)
2775     Записывает в LastTime значение AppTime
2777     Если (HasPendingHttpRequests())
2779       Объявляет — const float SleepInterval = 0.05f;
2781       Вызывает FHttpModule::Get().GetHttpManager().Flush(EHttpFlushReason::Default)
2783       Вызывает FTaskGraphInterface::Get().ProcessThreadUntilIdle(ENamedThreads::GameThread)
2785       Если (FPlatformProcess::SupportsMultithreading() || FForkProcessHelper::SupportsMultithreadingPostFork())
2787         Вызывает UE_LOGF(LogHttpReplay, Display, "Sleeping to wait for outstanding requests.")
2788         Вызывает FPlatformProcess::Sleep(SleepInterval)
```

<a id="sym-1495333"></a>

## FHttpNetworkReplayStreamingFactory::ShutdownModule

Source/Runtime/NetworkReplayStreaming/HttpNetworkReplayStreaming/Private/HttpNetworkReplayStreaming.cpp, строка 2795 · function

```
void FHttpNetworkReplayStreamingFactory::ShutdownModule()
```

Передаёт управление Flush без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 2795–2798

```
2797 Вызывает Flush()
```

<a id="sym-1495334"></a>

## LexToString

Source/Runtime/NetworkReplayStreaming/HttpNetworkReplayStreaming/Private/HttpNetworkReplayStreaming.cpp, строка 2802 · function

```
const TCHAR * LexToString(EHttpReplayResult Enum)
```

AST с фрагментами · строки 2802–2819

```
2804 Объявляет — const TCHAR* ReturnVal = TEXT("::Invalid");
2806 Выбор ветви — switch (Enum)
2808   Вызывает FOREACH_ENUM_EHTTPREPLAYRESULT(CASE_EHTTPREPLAYRESULT_TO_TEXT_RET)
2811 Цикл с условием — while (*ReturnVal != ':')
2813   Операция — ReturnVal++
2816 Обновляет ReturnVal операцией += с 2
2818 Возвращает ReturnVal
```

<a id="sym-1495335"></a>

## FHttpStreamFArchive::FHttpStreamFArchive

Source/Runtime/NetworkReplayStreaming/HttpNetworkReplayStreaming/Public/HttpNetworkReplayStreaming.h, строка 21 · function

```
FHttpStreamFArchive::FHttpStreamFArchive()
```

AST · строки 21–21

```
21 Инициализирует — : Pos( 0 ), bAtEndOfReplay( false )
21 Пустое тело функции.
```

<a id="sym-1495336"></a>

## FHttpStreamFArchive::Serialize

Source/Runtime/NetworkReplayStreaming/HttpNetworkReplayStreaming/Public/HttpNetworkReplayStreaming.h, строка 23 · prototype

```
UE_API void FHttpStreamFArchive::Serialize(void * V,int64 Length)
```

[Разбор связанной реализации](symbols-1496.md#sym-1495227)

<a id="sym-1495337"></a>

## FHttpStreamFArchive::Tell

Source/Runtime/NetworkReplayStreaming/HttpNetworkReplayStreaming/Public/HttpNetworkReplayStreaming.h, строка 24 · prototype

```
UE_API int64 FHttpStreamFArchive::Tell()
```

[Разбор связанной реализации](symbols-1496.md#sym-1495228)

<a id="sym-1495338"></a>

## FHttpStreamFArchive::TotalSize

Source/Runtime/NetworkReplayStreaming/HttpNetworkReplayStreaming/Public/HttpNetworkReplayStreaming.h, строка 25 · prototype

```
UE_API int64 FHttpStreamFArchive::TotalSize()
```

[Разбор связанной реализации](symbols-1496.md#sym-1495229)

<a id="sym-1495339"></a>

## FHttpStreamFArchive::Seek

Source/Runtime/NetworkReplayStreaming/HttpNetworkReplayStreaming/Public/HttpNetworkReplayStreaming.h, строка 26 · prototype

```
UE_API void FHttpStreamFArchive::Seek(int64 InPos)
```

[Разбор связанной реализации](symbols-1496.md#sym-1495230)

<a id="sym-1495340"></a>

## FHttpStreamFArchive::AtEnd

Source/Runtime/NetworkReplayStreaming/HttpNetworkReplayStreaming/Public/HttpNetworkReplayStreaming.h, строка 27 · prototype

```
UE_API bool FHttpStreamFArchive::AtEnd()
```

[Разбор связанной реализации](symbols-1496.md#sym-1495231)

<a id="sym-1495341"></a>

## EQueuedHttpRequestType::ToString

Source/Runtime/NetworkReplayStreaming/HttpNetworkReplayStreaming/Public/HttpNetworkReplayStreaming.h, строка 59 · function

```
const TCHAR * EQueuedHttpRequestType::ToString(EQueuedHttpRequestType::Type Type)
```

AST · строки 59–104

```
61 Выбор ветви — switch ( Type )
63   Ветка StartUploading
64     Возвращает TEXT( "StartUploading" )
65   Ветка UploadingHeader
66     Возвращает TEXT( "UploadingHeader" )
67   Ветка UploadingStream
68     Возвращает TEXT( "UploadingStream" )
69   Ветка StopUploading
70     Возвращает TEXT( "StopUploading" )
71   Ветка StartDownloading
72     Возвращает TEXT( "StartDownloading" )
73   Ветка DownloadingHeader
74     Возвращает TEXT( "DownloadingHeader" )
75   Ветка DownloadingStream
76     Возвращает TEXT( "DownloadingStream" )
77   Ветка RefreshingViewer
78     Возвращает TEXT( "RefreshingViewer" )
79   Ветка EnumeratingSessions
80     Возвращает TEXT( "EnumeratingSessions" )
81   Ветка EnumeratingCheckpoints
82     Возвращает TEXT( "EnumeratingCheckpoints" )
83   Ветка UploadingCheckpoint
84     Возвращает TEXT( "UploadingCheckpoint" )
85   Ветка DownloadingCheckpoint
86     Возвращает TEXT( "DownloadingCheckpoint" )
87   Ветка AddingUser
88     Возвращает TEXT( "AddingUser" )
89   Ветка UploadingCustomEvent
90     Возвращает TEXT( "UploadingCustomEvent" )
91   Ветка EnumeratingCustomEvent
92     Возвращает TEXT( "EnumeratingCustomEvent" )
93   Ветка RequestEventData
94     Возвращает TEXT("RequestEventData")
95   Ветка UploadHeader
96     Возвращает TEXT( "UploadHeader" )
97   Ветка StopStreaming
98     Возвращает TEXT( "StopStreaming" )
99   Ветка KeepReplay
100     Возвращает TEXT( "KeepReplay" )
103 Возвращает TEXT( "Unknown EQueuedHttpRequestType type." )
```

<a id="sym-1495342"></a>

## FQueuedHttpRequest::FQueuedHttpRequest

Source/Runtime/NetworkReplayStreaming/HttpNetworkReplayStreaming/Public/HttpNetworkReplayStreaming.h, строка 112 · function

```
FQueuedHttpRequest::FQueuedHttpRequest(const EQueuedHttpRequestType::Type InType,TSharedPtr<class IHttpRequest,ESPMode::ThreadSafe> InRequest)
```

AST · строки 112–114

```
112 Инициализирует — : Type( InType ), Request( InRequest ), RetryProgress( 0 ), MaxRetries( 0 ), RetryDelay( 0.0f ), NextRetryTime( 0.0 )
113 Пустое тело функции.
```

<a id="sym-1495343"></a>

## FQueuedHttpRequest::FQueuedHttpRequest

Source/Runtime/NetworkReplayStreaming/HttpNetworkReplayStreaming/Public/HttpNetworkReplayStreaming.h, строка 116 · function

```
FQueuedHttpRequest::FQueuedHttpRequest(const EQueuedHttpRequestType::Type InType,TSharedPtr<class IHttpRequest,ESPMode::ThreadSafe> InRequest,const int32 InMaxRetries,const float InRetryDelay)
```

AST · строки 116–118

```
116 Инициализирует — : Type( InType ), Request( InRequest ), RetryProgress( 0 ), MaxRetries( InMaxRetries ), RetryDelay( InRetryDelay ), NextRetryTime( 0.0 )
117 Пустое тело функции.
```

<a id="sym-1495344"></a>

## FQueuedHttpRequest::~FQueuedHttpRequest

Source/Runtime/NetworkReplayStreaming/HttpNetworkReplayStreaming/Public/HttpNetworkReplayStreaming.h, строка 120 · prototype

```
FQueuedHttpRequest::~FQueuedHttpRequest()
```

Явное объявление · строки 120–120

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1495345"></a>

## FQueuedHttpRequest::PreProcess

Source/Runtime/NetworkReplayStreaming/HttpNetworkReplayStreaming/Public/HttpNetworkReplayStreaming.h, строка 130 · function

```
bool FQueuedHttpRequest::PreProcess(FHttpNetworkReplayStreamer * Streamer,const FString & ServerURL,const FString & SessionName)
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 130–133

```
132 Возвращает true
```

<a id="sym-1495346"></a>

## FQueuedHttpRequestAddEvent::FQueuedHttpRequestAddEvent

Source/Runtime/NetworkReplayStreaming/HttpNetworkReplayStreaming/Public/HttpNetworkReplayStreaming.h, строка 143 · prototype

```
FQueuedHttpRequestAddEvent::FQueuedHttpRequestAddEvent(const FString & InName,const uint32 InTimeInMS,const FString & InGroup,const FString & InMeta,const TArray<uint8> & InData,TSharedRef<class IHttpRequest,ESPMode::ThreadSafe> InHttpRequest)
```

[Разбор связанной реализации](symbols-1496.md#sym-1495263)

<a id="sym-1495347"></a>

## FQueuedHttpRequestAddEvent::~FQueuedHttpRequestAddEvent

Source/Runtime/NetworkReplayStreaming/HttpNetworkReplayStreaming/Public/HttpNetworkReplayStreaming.h, строка 145 · prototype

```
FQueuedHttpRequestAddEvent::~FQueuedHttpRequestAddEvent()
```

Явное объявление · строки 145–145

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1495348"></a>

## FQueuedHttpRequestAddEvent::PreProcess

Source/Runtime/NetworkReplayStreaming/HttpNetworkReplayStreaming/Public/HttpNetworkReplayStreaming.h, строка 147 · prototype

```
bool FQueuedHttpRequestAddEvent::PreProcess(FHttpNetworkReplayStreamer * Streamer,const FString & ServerURL,const FString & SessionName)
```

[Разбор связанной реализации](symbols-1496.md#sym-1495264)

<a id="sym-1495349"></a>

## FQueuedHttpRequestAddUser::FQueuedHttpRequestAddUser

Source/Runtime/NetworkReplayStreaming/HttpNetworkReplayStreaming/Public/HttpNetworkReplayStreaming.h, строка 162 · prototype

```
FQueuedHttpRequestAddUser::FQueuedHttpRequestAddUser(const FString & InUser,TSharedRef<class IHttpRequest,ESPMode::ThreadSafe> InHttpRequest)
```

[Разбор связанной реализации](symbols-1496.md#sym-1495295)

<a id="sym-1495350"></a>

## FQueuedHttpRequestAddUser::~FQueuedHttpRequestAddUser

Source/Runtime/NetworkReplayStreaming/HttpNetworkReplayStreaming/Public/HttpNetworkReplayStreaming.h, строка 164 · prototype

```
FQueuedHttpRequestAddUser::~FQueuedHttpRequestAddUser()
```

Явное объявление · строки 164–164

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1495351"></a>

## FQueuedHttpRequestAddUser::PreProcess

Source/Runtime/NetworkReplayStreaming/HttpNetworkReplayStreaming/Public/HttpNetworkReplayStreaming.h, строка 166 · prototype

```
bool FQueuedHttpRequestAddUser::PreProcess(FHttpNetworkReplayStreamer * Streamer,const FString & ServerURL,const FString & SessionName)
```

[Разбор связанной реализации](symbols-1496.md#sym-1495296)

<a id="sym-1495352"></a>

## FQueuedGotoFakeCheckpoint::FQueuedGotoFakeCheckpoint

Source/Runtime/NetworkReplayStreaming/HttpNetworkReplayStreaming/Public/HttpNetworkReplayStreaming.h, строка 175 · prototype

```
FQueuedGotoFakeCheckpoint::FQueuedGotoFakeCheckpoint()
```

[Разбор связанной реализации](symbols-1496.md#sym-1495249)

<a id="sym-1495353"></a>

## FQueuedGotoFakeCheckpoint::~FQueuedGotoFakeCheckpoint

Source/Runtime/NetworkReplayStreaming/HttpNetworkReplayStreaming/Public/HttpNetworkReplayStreaming.h, строка 177 · prototype

```
FQueuedGotoFakeCheckpoint::~FQueuedGotoFakeCheckpoint()
```

Явное объявление · строки 177–177

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1495354"></a>

## FQueuedGotoFakeCheckpoint::PreProcess

Source/Runtime/NetworkReplayStreaming/HttpNetworkReplayStreaming/Public/HttpNetworkReplayStreaming.h, строка 179 · prototype

```
bool FQueuedGotoFakeCheckpoint::PreProcess(FHttpNetworkReplayStreamer * Streamer,const FString & ServerURL,const FString & SessionName)
```

[Разбор связанной реализации](symbols-1496.md#sym-1495250)

<a id="sym-1495355"></a>

## FCachedResponse::FCachedResponse

Source/Runtime/NetworkReplayStreaming/HttpNetworkReplayStreaming/Public/HttpNetworkReplayStreaming.h, строка 185 · function

```
FCachedResponse::FCachedResponse(FHttpResponsePtr InResponse,const double InLastAccessTime)
```

AST · строки 185–187

```
185 Инициализирует — : Response( InResponse ), LastAccessTime( InLastAccessTime )
186 Пустое тело функции.
```

<a id="sym-1495356"></a>

## DECLARE_NETRESULT_ENUM

Source/Runtime/NetworkReplayStreaming/HttpNetworkReplayStreaming/Public/HttpNetworkReplayStreaming.h, строка 208 · prototype

```
DECLARE_NETRESULT_ENUM(EHttpReplayResult)
```

[Одноимённые определения макроса](macros.md#macro-344)

<a id="sym-1495357"></a>

## LexToString

Source/Runtime/NetworkReplayStreaming/HttpNetworkReplayStreaming/Public/HttpNetworkReplayStreaming.h, строка 210 · prototype

```
const TCHAR * LexToString(EHttpReplayResult Enum)
```

[Разбор связанной реализации](symbols-1496.md#sym-1495334)

<a id="sym-1495358"></a>

## FHttpNetworkReplayStreamer::FHttpNetworkReplayStreamer

Source/Runtime/NetworkReplayStreaming/HttpNetworkReplayStreaming/Public/HttpNetworkReplayStreaming.h, строка 220 · prototype

```
FHttpNetworkReplayStreamer::FHttpNetworkReplayStreamer()
```

[Разбор связанной реализации](symbols-1496.md#sym-1495232)

<a id="sym-1495359"></a>

## FHttpNetworkReplayStreamer::StartStreaming

Source/Runtime/NetworkReplayStreaming/HttpNetworkReplayStreaming/Public/HttpNetworkReplayStreaming.h, строка 223 · prototype

```
void FHttpNetworkReplayStreamer::StartStreaming(const FStartStreamingParameters & Params,const FStartStreamingCallback & Delegate)
```

[Разбор связанной реализации](symbols-1496.md#sym-1495234)

Комментарий исходника

```
INetworkReplayStreamer implementation
```

<a id="sym-1495360"></a>

## FHttpNetworkReplayStreamer::StopStreaming

Source/Runtime/NetworkReplayStreaming/HttpNetworkReplayStreaming/Public/HttpNetworkReplayStreaming.h, строка 224 · prototype

```
void FHttpNetworkReplayStreamer::StopStreaming()
```

[Разбор связанной реализации](symbols-1496.md#sym-1495242)

<a id="sym-1495361"></a>

## FHttpNetworkReplayStreamer::GetHeaderArchive

Source/Runtime/NetworkReplayStreaming/HttpNetworkReplayStreaming/Public/HttpNetworkReplayStreaming.h, строка 225 · prototype

```
FArchive * FHttpNetworkReplayStreamer::GetHeaderArchive()
```

[Разбор связанной реализации](symbols-1496.md#sym-1495282)

<a id="sym-1495362"></a>

## FHttpNetworkReplayStreamer::GetStreamingArchive

Source/Runtime/NetworkReplayStreaming/HttpNetworkReplayStreaming/Public/HttpNetworkReplayStreaming.h, строка 226 · prototype

```
FArchive * FHttpNetworkReplayStreamer::GetStreamingArchive()
```

[Разбор связанной реализации](symbols-1496.md#sym-1495283)

<a id="sym-1495363"></a>

## FHttpNetworkReplayStreamer::GetCheckpointArchive

Source/Runtime/NetworkReplayStreaming/HttpNetworkReplayStreaming/Public/HttpNetworkReplayStreaming.h, строка 227 · prototype

```
FArchive * FHttpNetworkReplayStreamer::GetCheckpointArchive()
```

[Разбор связанной реализации](symbols-1496.md#sym-1495284)

<a id="sym-1495364"></a>

## FHttpNetworkReplayStreamer::FlushCheckpoint

Source/Runtime/NetworkReplayStreaming/HttpNetworkReplayStreaming/Public/HttpNetworkReplayStreaming.h, строка 228 · prototype

```
void FHttpNetworkReplayStreamer::FlushCheckpoint(const uint32 TimeInMS)
```

[Разбор связанной реализации](symbols-1496.md#sym-1495248)

<a id="sym-1495365"></a>

## FHttpNetworkReplayStreamer::GotoCheckpointIndex

Source/Runtime/NetworkReplayStreaming/HttpNetworkReplayStreaming/Public/HttpNetworkReplayStreaming.h, строка 229 · prototype

```
void FHttpNetworkReplayStreamer::GotoCheckpointIndex(const int32 CheckpointIndex,const FGotoCallback & Delegate,EReplayCheckpointType CheckpointType)
```

[Разбор связанной реализации](symbols-1496.md#sym-1495251)

<a id="sym-1495366"></a>

## FHttpNetworkReplayStreamer::GotoTimeInMS

Source/Runtime/NetworkReplayStreaming/HttpNetworkReplayStreaming/Public/HttpNetworkReplayStreaming.h, строка 230 · prototype

```
void FHttpNetworkReplayStreamer::GotoTimeInMS(const uint32 TimeInMS,const FGotoCallback & Delegate,EReplayCheckpointType CheckpointType)
```

[Разбор связанной реализации](symbols-1496.md#sym-1495261)

<a id="sym-1495367"></a>

## FHttpNetworkReplayStreamer::UpdateTotalDemoTime

Source/Runtime/NetworkReplayStreaming/HttpNetworkReplayStreaming/Public/HttpNetworkReplayStreaming.h, строка 231 · prototype

```
void FHttpNetworkReplayStreamer::UpdateTotalDemoTime(uint32 TimeInMS)
```

[Разбор связанной реализации](symbols-1496.md#sym-1495285)

<a id="sym-1495368"></a>

## FHttpNetworkReplayStreamer::UpdatePlaybackTime

Source/Runtime/NetworkReplayStreaming/HttpNetworkReplayStreaming/Public/HttpNetworkReplayStreaming.h, строка 232 · function

```
void FHttpNetworkReplayStreamer::UpdatePlaybackTime(uint32 TimeInMS)
```

AST · строки 232–232

```
232 Пустое тело функции.
```

<a id="sym-1495369"></a>

## FHttpNetworkReplayStreamer::GetTotalDemoTime

Source/Runtime/NetworkReplayStreaming/HttpNetworkReplayStreaming/Public/HttpNetworkReplayStreaming.h, строка 233 · function

```
uint32 FHttpNetworkReplayStreamer::GetTotalDemoTime() const
```

AST · строки 233–233

```
233 Возвращает TotalDemoTimeInMS
```

<a id="sym-1495370"></a>

## FHttpNetworkReplayStreamer::IsDataAvailable

Source/Runtime/NetworkReplayStreaming/HttpNetworkReplayStreaming/Public/HttpNetworkReplayStreaming.h, строка 234 · prototype

```
bool FHttpNetworkReplayStreamer::IsDataAvailable() const
```

[Разбор связанной реализации](symbols-1496.md#sym-1495286)

<a id="sym-1495371"></a>

## FHttpNetworkReplayStreamer::SetHighPriorityTimeRange

Source/Runtime/NetworkReplayStreaming/HttpNetworkReplayStreaming/Public/HttpNetworkReplayStreaming.h, строка 235 · prototype

```
void FHttpNetworkReplayStreamer::SetHighPriorityTimeRange(const uint32 StartTimeInMS,const uint32 EndTimeInMS)
```

[Разбор связанной реализации](symbols-1496.md#sym-1495287)

<a id="sym-1495372"></a>

## FHttpNetworkReplayStreamer::IsDataAvailableForTimeRange

Source/Runtime/NetworkReplayStreaming/HttpNetworkReplayStreaming/Public/HttpNetworkReplayStreaming.h, строка 236 · prototype

```
bool FHttpNetworkReplayStreamer::IsDataAvailableForTimeRange(const uint32 StartTimeInMS,const uint32 EndTimeInMS)
```

[Разбор связанной реализации](symbols-1496.md#sym-1495288)

<a id="sym-1495373"></a>

## FHttpNetworkReplayStreamer::IsLoadingCheckpoint

Source/Runtime/NetworkReplayStreaming/HttpNetworkReplayStreaming/Public/HttpNetworkReplayStreaming.h, строка 237 · prototype

```
bool FHttpNetworkReplayStreamer::IsLoadingCheckpoint() const
```

[Разбор связанной реализации](symbols-1496.md#sym-1495290)

<a id="sym-1495374"></a>

## FHttpNetworkReplayStreamer::IsLive

Source/Runtime/NetworkReplayStreaming/HttpNetworkReplayStreaming/Public/HttpNetworkReplayStreaming.h, строка 238 · prototype

```
bool FHttpNetworkReplayStreamer::IsLive() const
```

[Разбор связанной реализации](symbols-1496.md#sym-1495289)

<a id="sym-1495375"></a>

## FHttpNetworkReplayStreamer::DeleteFinishedStream

Source/Runtime/NetworkReplayStreaming/HttpNetworkReplayStreaming/Public/HttpNetworkReplayStreaming.h, строка 239 · prototype

```
void FHttpNetworkReplayStreamer::DeleteFinishedStream(const FString & StreamName,const FDeleteFinishedStreamCallback & Delegate)
```

[Разбор связанной реализации](symbols-1496.md#sym-1495292)

<a id="sym-1495376"></a>

## FHttpNetworkReplayStreamer::DeleteFinishedStream

Source/Runtime/NetworkReplayStreaming/HttpNetworkReplayStreaming/Public/HttpNetworkReplayStreaming.h, строка 240 · prototype

```
void FHttpNetworkReplayStreamer::DeleteFinishedStream(const FString & StreamName,const int32 UserIndex,const FDeleteFinishedStreamCallback & Delegate)
```

[Разбор связанной реализации](symbols-1496.md#sym-1495291)

<a id="sym-1495377"></a>

## FHttpNetworkReplayStreamer::EnumerateStreams

Source/Runtime/NetworkReplayStreaming/HttpNetworkReplayStreaming/Public/HttpNetworkReplayStreaming.h, строка 241 · prototype

```
void FHttpNetworkReplayStreamer::EnumerateStreams(const FNetworkReplayVersion & InReplayVersion,const int32 UserIndex,const FString & MetaString,const TArray<FString> & ExtraParms,const FEnumerateStreamsCallback & Delegate)
```

[Разбор связанной реализации](symbols-1496.md#sym-1495293)

<a id="sym-1495378"></a>

## FHttpNetworkReplayStreamer::EnumerateEvents

Source/Runtime/NetworkReplayStreaming/HttpNetworkReplayStreaming/Public/HttpNetworkReplayStreaming.h, строка 242 · prototype

```
void FHttpNetworkReplayStreamer::EnumerateEvents(const FString & Group,const FEnumerateEventsCallback & Delegate)
```

[Разбор связанной реализации](symbols-1496.md#sym-1495301)

<a id="sym-1495379"></a>

## FHttpNetworkReplayStreamer::EnumerateEvents

Source/Runtime/NetworkReplayStreaming/HttpNetworkReplayStreaming/Public/HttpNetworkReplayStreaming.h, строка 243 · prototype

```
void FHttpNetworkReplayStreamer::EnumerateEvents(const FString & ReplayName,const FString & Group,const FEnumerateEventsCallback & Delegate)
```

[Разбор связанной реализации](symbols-1496.md#sym-1495302)

<a id="sym-1495380"></a>

## FHttpNetworkReplayStreamer::EnumerateEvents

Source/Runtime/NetworkReplayStreaming/HttpNetworkReplayStreaming/Public/HttpNetworkReplayStreaming.h, строка 244 · prototype

```
void FHttpNetworkReplayStreamer::EnumerateEvents(const FString & ReplayName,const FString & Group,const int32 UserIndex,const FEnumerateEventsCallback & Delegate)
```

[Разбор связанной реализации](symbols-1496.md#sym-1495300)

<a id="sym-1495381"></a>

## FHttpNetworkReplayStreamer::EnumerateRecentStreams

Source/Runtime/NetworkReplayStreaming/HttpNetworkReplayStreaming/Public/HttpNetworkReplayStreaming.h, строка 245 · prototype

```
void FHttpNetworkReplayStreamer::EnumerateRecentStreams(const FNetworkReplayVersion & ReplayVersion,const int32 UserIndex,const FEnumerateStreamsCallback & Delegate)
```

[Разбор связанной реализации](symbols-1496.md#sym-1495294)

<a id="sym-1495382"></a>

## FHttpNetworkReplayStreamer::AddUserToReplay

Source/Runtime/NetworkReplayStreaming/HttpNetworkReplayStreaming/Public/HttpNetworkReplayStreaming.h, строка 246 · prototype

```
void FHttpNetworkReplayStreamer::AddUserToReplay(const FString & UserString)
```

[Разбор связанной реализации](symbols-1496.md#sym-1495297)

<a id="sym-1495383"></a>

## FHttpNetworkReplayStreamer::RequestEventData

Source/Runtime/NetworkReplayStreaming/HttpNetworkReplayStreaming/Public/HttpNetworkReplayStreaming.h, строка 247 · prototype

```
void FHttpNetworkReplayStreamer::RequestEventData(const FString & EventId,const FRequestEventDataCallback & Delegate)
```

[Разбор связанной реализации](symbols-1496.md#sym-1495256)

<a id="sym-1495384"></a>

## FHttpNetworkReplayStreamer::RequestEventData

Source/Runtime/NetworkReplayStreaming/HttpNetworkReplayStreaming/Public/HttpNetworkReplayStreaming.h, строка 248 · prototype

```
void FHttpNetworkReplayStreamer::RequestEventData(const FString & ReplayName,const FString & EventId,const FRequestEventDataCallback & Delegate)
```

[Разбор связанной реализации](symbols-1496.md#sym-1495255)

<a id="sym-1495385"></a>

## FHttpNetworkReplayStreamer::RequestEventData

Source/Runtime/NetworkReplayStreaming/HttpNetworkReplayStreaming/Public/HttpNetworkReplayStreaming.h, строка 249 · prototype

```
void FHttpNetworkReplayStreamer::RequestEventData(const FString & ReplayName,const FString & EventId,const int32 UserIndex,const FRequestEventDataCallback & Delegate)
```

[Разбор связанной реализации](symbols-1496.md#sym-1495254)

<a id="sym-1495386"></a>

## FHttpNetworkReplayStreamer::RequestEventGroupData

Source/Runtime/NetworkReplayStreaming/HttpNetworkReplayStreaming/Public/HttpNetworkReplayStreaming.h, строка 250 · prototype

```
void FHttpNetworkReplayStreamer::RequestEventGroupData(const FString & Group,const FRequestEventGroupDataCallback & Delegate)
```

[Разбор связанной реализации](symbols-1496.md#sym-1495258)

<a id="sym-1495387"></a>

## FHttpNetworkReplayStreamer::RequestEventGroupData

Source/Runtime/NetworkReplayStreaming/HttpNetworkReplayStreaming/Public/HttpNetworkReplayStreaming.h, строка 251 · prototype

```
void FHttpNetworkReplayStreamer::RequestEventGroupData(const FString & ReplayName,const FString & Group,const FRequestEventGroupDataCallback & Delegate)
```

[Разбор связанной реализации](symbols-1496.md#sym-1495259)

<a id="sym-1495388"></a>

## FHttpNetworkReplayStreamer::RequestEventGroupData

Source/Runtime/NetworkReplayStreaming/HttpNetworkReplayStreaming/Public/HttpNetworkReplayStreaming.h, строка 252 · prototype

```
void FHttpNetworkReplayStreamer::RequestEventGroupData(const FString & ReplayName,const FString & Group,const int32 UserIndex,const FRequestEventGroupDataCallback & Delegate)
```

[Разбор связанной реализации](symbols-1496.md#sym-1495260)

<a id="sym-1495389"></a>

## FHttpNetworkReplayStreamer::SearchEvents

Source/Runtime/NetworkReplayStreaming/HttpNetworkReplayStreaming/Public/HttpNetworkReplayStreaming.h, строка 253 · prototype

```
void FHttpNetworkReplayStreamer::SearchEvents(const FString & EventGroup,const FSearchEventsCallback & Delegate)
```

[Разбор связанной реализации](symbols-1496.md#sym-1495252)

<a id="sym-1495390"></a>

## FHttpNetworkReplayStreamer::KeepReplay

Source/Runtime/NetworkReplayStreaming/HttpNetworkReplayStreaming/Public/HttpNetworkReplayStreaming.h, строка 254 · prototype

```
void FHttpNetworkReplayStreamer::KeepReplay(const FString & ReplayName,const bool bKeep,const FKeepReplayCallback & Delegate)
```

[Разбор связанной реализации](symbols-1496.md#sym-1495272)

<a id="sym-1495391"></a>

## FHttpNetworkReplayStreamer::KeepReplay

Source/Runtime/NetworkReplayStreaming/HttpNetworkReplayStreaming/Public/HttpNetworkReplayStreaming.h, строка 255 · prototype

```
void FHttpNetworkReplayStreamer::KeepReplay(const FString & ReplayName,const bool bKeep,const int32 UserIndex,const FKeepReplayCallback & Delegate)
```

[Разбор связанной реализации](symbols-1496.md#sym-1495271)

<a id="sym-1495392"></a>

## FHttpNetworkReplayStreamer::RenameReplayFriendlyName

Source/Runtime/NetworkReplayStreaming/HttpNetworkReplayStreaming/Public/HttpNetworkReplayStreaming.h, строка 256 · prototype

```
void FHttpNetworkReplayStreamer::RenameReplayFriendlyName(const FString & ReplayName,const FString & NewFriendlyName,const FRenameReplayCallback & Delegate)
```

[Разбор связанной реализации](symbols-1496.md#sym-1495274)

<a id="sym-1495393"></a>

## FHttpNetworkReplayStreamer::RenameReplayFriendlyName

Source/Runtime/NetworkReplayStreaming/HttpNetworkReplayStreaming/Public/HttpNetworkReplayStreaming.h, строка 257 · prototype

```
void FHttpNetworkReplayStreamer::RenameReplayFriendlyName(const FString & ReplayName,const FString & NewFriendlyName,const int32 UserIndex,const FRenameReplayCallback & Delegate)
```

[Разбор связанной реализации](symbols-1496.md#sym-1495273)

<a id="sym-1495394"></a>

## FHttpNetworkReplayStreamer::RenameReplay

Source/Runtime/NetworkReplayStreaming/HttpNetworkReplayStreaming/Public/HttpNetworkReplayStreaming.h, строка 258 · prototype

```
void FHttpNetworkReplayStreamer::RenameReplay(const FString & ReplayName,const FString & NewName,const FRenameReplayCallback & Delegate)
```

[Разбор связанной реализации](symbols-1496.md#sym-1495276)

<a id="sym-1495395"></a>

## FHttpNetworkReplayStreamer::RenameReplay

Source/Runtime/NetworkReplayStreaming/HttpNetworkReplayStreaming/Public/HttpNetworkReplayStreaming.h, строка 259 · prototype

```
void FHttpNetworkReplayStreamer::RenameReplay(const FString & ReplayName,const FString & NewName,const int32 UserIndex,const FRenameReplayCallback & Delegate)
```

[Разбор связанной реализации](symbols-1496.md#sym-1495275)

<a id="sym-1495396"></a>

## FHttpNetworkReplayStreamer::GetReplayID

Source/Runtime/NetworkReplayStreaming/HttpNetworkReplayStreaming/Public/HttpNetworkReplayStreaming.h, строка 261 · function

```
FString FHttpNetworkReplayStreamer::GetReplayID() const
```

AST · строки 261–261

```
261 Возвращает SessionName
```

<a id="sym-1495397"></a>

## FHttpNetworkReplayStreamer::GetReplayStreamerState

Source/Runtime/NetworkReplayStreaming/HttpNetworkReplayStreaming/Public/HttpNetworkReplayStreaming.h, строка 262 · function

```
EReplayStreamerState FHttpNetworkReplayStreamer::GetReplayStreamerState() const
```

AST · строки 262–262

```
262 Возвращает StreamerState
```

<a id="sym-1495398"></a>

## FHttpNetworkReplayStreamer::SetTimeBufferHintSeconds

Source/Runtime/NetworkReplayStreaming/HttpNetworkReplayStreaming/Public/HttpNetworkReplayStreaming.h, строка 263 · function

```
void FHttpNetworkReplayStreamer::SetTimeBufferHintSeconds(const float InTimeBufferHintSeconds)
```

AST · строки 263–263

```
263 Пустое тело функции.
```

<a id="sym-1495399"></a>

## FHttpNetworkReplayStreamer::RefreshHeader

Source/Runtime/NetworkReplayStreaming/HttpNetworkReplayStreaming/Public/HttpNetworkReplayStreaming.h, строка 264 · prototype

```
void FHttpNetworkReplayStreamer::RefreshHeader()
```

[Разбор связанной реализации](symbols-1496.md#sym-1495235)

<a id="sym-1495400"></a>

## FHttpNetworkReplayStreamer::DownloadHeader

Source/Runtime/NetworkReplayStreaming/HttpNetworkReplayStreaming/Public/HttpNetworkReplayStreaming.h, строка 265 · prototype

```
void FHttpNetworkReplayStreamer::DownloadHeader(const FDownloadHeaderCallback & Delegate)
```

[Разбор связанной реализации](symbols-1496.md#sym-1495267)

<a id="sym-1495401"></a>

## FHttpNetworkReplayStreamer::GetMaxFriendlyNameSize

Source/Runtime/NetworkReplayStreaming/HttpNetworkReplayStreaming/Public/HttpNetworkReplayStreaming.h, строка 266 · function

```
uint32 FHttpNetworkReplayStreamer::GetMaxFriendlyNameSize() const
```

AST · строки 266–266

```
266 Возвращает 0
```

<a id="sym-1495402"></a>

## FHttpNetworkReplayStreamer::SetDemoPath

Source/Runtime/NetworkReplayStreaming/HttpNetworkReplayStreaming/Public/HttpNetworkReplayStreaming.h, строка 268 · function

```
EStreamingOperationResult FHttpNetworkReplayStreamer::SetDemoPath(const FString & DemoPath)
```

AST · строки 268–271

```
270 Возвращает EStreamingOperationResult::Unsupported
```

<a id="sym-1495403"></a>

## FHttpNetworkReplayStreamer::GetDemoPath

Source/Runtime/NetworkReplayStreaming/HttpNetworkReplayStreaming/Public/HttpNetworkReplayStreaming.h, строка 273 · function

```
EStreamingOperationResult FHttpNetworkReplayStreamer::GetDemoPath(FString & DemoPath) const
```

AST · строки 273–276

```
275 Возвращает EStreamingOperationResult::Unsupported
```

<a id="sym-1495404"></a>

## FHttpNetworkReplayStreamer::IsCheckpointTypeSupported

Source/Runtime/NetworkReplayStreaming/HttpNetworkReplayStreaming/Public/HttpNetworkReplayStreaming.h, строка 278 · prototype

```
bool FHttpNetworkReplayStreamer::IsCheckpointTypeSupported(EReplayCheckpointType CheckpointType) const
```

[Разбор связанной реализации](symbols-1496.md#sym-1495327)

<a id="sym-1495405"></a>

## FHttpNetworkReplayStreamer::UploadHeader

Source/Runtime/NetworkReplayStreaming/HttpNetworkReplayStreaming/Public/HttpNetworkReplayStreaming.h, строка 281 · prototype

```
void FHttpNetworkReplayStreamer::UploadHeader()
```

[Разбор связанной реализации](symbols-1496.md#sym-1495243)

Комментарий исходника

```
FHttpNetworkReplayStreamer
```

<a id="sym-1495406"></a>

## FHttpNetworkReplayStreamer::FlushStream

Source/Runtime/NetworkReplayStreaming/HttpNetworkReplayStreaming/Public/HttpNetworkReplayStreaming.h, строка 282 · prototype

```
void FHttpNetworkReplayStreamer::FlushStream()
```

[Разбор связанной реализации](symbols-1496.md#sym-1495245)

<a id="sym-1495407"></a>

## FHttpNetworkReplayStreamer::ConditionallyFlushStream

Source/Runtime/NetworkReplayStreaming/HttpNetworkReplayStreaming/Public/HttpNetworkReplayStreaming.h, строка 283 · prototype

```
void FHttpNetworkReplayStreamer::ConditionallyFlushStream()
```

[Разбор связанной реализации](symbols-1496.md#sym-1495246)

<a id="sym-1495408"></a>

## FHttpNetworkReplayStreamer::StopUploading

Source/Runtime/NetworkReplayStreaming/HttpNetworkReplayStreaming/Public/HttpNetworkReplayStreaming.h, строка 284 · prototype

```
void FHttpNetworkReplayStreamer::StopUploading()
```

[Разбор связанной реализации](symbols-1496.md#sym-1495247)

<a id="sym-1495409"></a>

## FHttpNetworkReplayStreamer::IsTaskPendingOrInFlight

Source/Runtime/NetworkReplayStreaming/HttpNetworkReplayStreaming/Public/HttpNetworkReplayStreaming.h, строка 285 · prototype

```
bool FHttpNetworkReplayStreamer::IsTaskPendingOrInFlight(const EQueuedHttpRequestType::Type Type) const
```

[Разбор связанной реализации](symbols-1496.md#sym-1495268)

<a id="sym-1495410"></a>

## FHttpNetworkReplayStreamer::CancelInFlightOrPendingTask

Source/Runtime/NetworkReplayStreaming/HttpNetworkReplayStreaming/Public/HttpNetworkReplayStreaming.h, строка 286 · prototype

```
void FHttpNetworkReplayStreamer::CancelInFlightOrPendingTask(const EQueuedHttpRequestType::Type Type)
```

[Разбор связанной реализации](symbols-1496.md#sym-1495269)

<a id="sym-1495411"></a>

## FHttpNetworkReplayStreamer::ConditionallyDownloadNextChunk

Source/Runtime/NetworkReplayStreaming/HttpNetworkReplayStreaming/Public/HttpNetworkReplayStreaming.h, строка 287 · prototype

```
void FHttpNetworkReplayStreamer::ConditionallyDownloadNextChunk()
```

[Разбор связанной реализации](symbols-1496.md#sym-1495270)

<a id="sym-1495412"></a>

## FHttpNetworkReplayStreamer::RefreshViewer

Source/Runtime/NetworkReplayStreaming/HttpNetworkReplayStreaming/Public/HttpNetworkReplayStreaming.h, строка 288 · prototype

```
void FHttpNetworkReplayStreamer::RefreshViewer(const bool bFinal)
```

[Разбор связанной реализации](symbols-1496.md#sym-1495278)

<a id="sym-1495413"></a>

## FHttpNetworkReplayStreamer::ConditionallyRefreshViewer

Source/Runtime/NetworkReplayStreaming/HttpNetworkReplayStreaming/Public/HttpNetworkReplayStreaming.h, строка 289 · prototype

```
void FHttpNetworkReplayStreamer::ConditionallyRefreshViewer()
```

[Разбор связанной реализации](symbols-1496.md#sym-1495279)

<a id="sym-1495414"></a>

## FHttpNetworkReplayStreamer::SetLastError

Source/Runtime/NetworkReplayStreaming/HttpNetworkReplayStreaming/Public/HttpNetworkReplayStreaming.h, строка 292 · function

```
void FHttpNetworkReplayStreamer::SetLastError(const ENetworkReplayError::Type InLastError)
```

Передаёт управление SetLastError с аргументами EHttpReplayResult::Unknown. Сам вызов записан как отдельная инструкция.

AST · строки 292–292

```
292 Вызывает SetLastError(EHttpReplayResult::Unknown)
```

<a id="sym-1495415"></a>

## FHttpNetworkReplayStreamer::SetLastError

Source/Runtime/NetworkReplayStreaming/HttpNetworkReplayStreaming/Public/HttpNetworkReplayStreaming.h, строка 293 · prototype

```
void FHttpNetworkReplayStreamer::SetLastError(FHttpReplayResult && Result)
```

[Разбор связанной реализации](symbols-1496.md#sym-1495280)

<a id="sym-1495416"></a>

## FHttpNetworkReplayStreamer::CancelStreamingRequests

Source/Runtime/NetworkReplayStreaming/HttpNetworkReplayStreaming/Public/HttpNetworkReplayStreaming.h, строка 295 · prototype

```
void FHttpNetworkReplayStreamer::CancelStreamingRequests()
```

[Разбор связанной реализации](symbols-1496.md#sym-1495281)

<a id="sym-1495417"></a>

## FHttpNetworkReplayStreamer::FlushCheckpointInternal

Source/Runtime/NetworkReplayStreaming/HttpNetworkReplayStreaming/Public/HttpNetworkReplayStreaming.h, строка 296 · prototype

```
void FHttpNetworkReplayStreamer::FlushCheckpointInternal(uint32 TimeInMS)
```

[Разбор связанной реализации](symbols-1496.md#sym-1495262)

<a id="sym-1495418"></a>

## FHttpNetworkReplayStreamer::AddEvent

Source/Runtime/NetworkReplayStreaming/HttpNetworkReplayStreaming/Public/HttpNetworkReplayStreaming.h, строка 297 · prototype

```
void FHttpNetworkReplayStreamer::AddEvent(const uint32 TimeInMS,const FString & Group,const FString & Meta,const TArray<uint8> & Data)
```

[Разбор связанной реализации](symbols-1496.md#sym-1495266)

<a id="sym-1495419"></a>

## FHttpNetworkReplayStreamer::AddOrUpdateEvent

Source/Runtime/NetworkReplayStreaming/HttpNetworkReplayStreaming/Public/HttpNetworkReplayStreaming.h, строка 298 · prototype

```
void FHttpNetworkReplayStreamer::AddOrUpdateEvent(const FString & Name,const uint32 TimeInMS,const FString & Group,const FString & Meta,const TArray<uint8> & Data)
```

[Разбор связанной реализации](symbols-1496.md#sym-1495265)

<a id="sym-1495420"></a>

## FHttpNetworkReplayStreamer::AddRequestToQueue

Source/Runtime/NetworkReplayStreaming/HttpNetworkReplayStreaming/Public/HttpNetworkReplayStreaming.h, строка 299 · prototype

```
void FHttpNetworkReplayStreamer::AddRequestToQueue(const EQueuedHttpRequestType::Type Type,TSharedPtr<class IHttpRequest,ESPMode::ThreadSafe> Request,const int32 InMaxRetries=0,const float InRetryDelay=0.0f)
```

[Разбор связанной реализации](symbols-1496.md#sym-1495236)

<a id="sym-1495421"></a>

## FHttpNetworkReplayStreamer::AddCustomRequestToQueue

Source/Runtime/NetworkReplayStreaming/HttpNetworkReplayStreaming/Public/HttpNetworkReplayStreaming.h, строка 300 · prototype

```
void FHttpNetworkReplayStreamer::AddCustomRequestToQueue(TSharedPtr<FQueuedHttpRequest> Request)
```

[Разбор связанной реализации](symbols-1496.md#sym-1495237)

<a id="sym-1495422"></a>

## FHttpNetworkReplayStreamer::AddResponseToCache

Source/Runtime/NetworkReplayStreaming/HttpNetworkReplayStreaming/Public/HttpNetworkReplayStreaming.h, строка 301 · prototype

```
void FHttpNetworkReplayStreamer::AddResponseToCache(FHttpRequestPtr HttpRequest,FHttpResponsePtr HttpResponse)
```

[Разбор связанной реализации](symbols-1496.md#sym-1495238)

<a id="sym-1495423"></a>

## FHttpNetworkReplayStreamer::CleanupResponseCache

Source/Runtime/NetworkReplayStreaming/HttpNetworkReplayStreaming/Public/HttpNetworkReplayStreaming.h, строка 302 · prototype

```
void FHttpNetworkReplayStreamer::CleanupResponseCache()
```

[Разбор связанной реализации](symbols-1496.md#sym-1495239)

<a id="sym-1495424"></a>

## FHttpNetworkReplayStreamer::RetryRequest

Source/Runtime/NetworkReplayStreaming/HttpNetworkReplayStreaming/Public/HttpNetworkReplayStreaming.h, строка 303 · prototype

```
bool FHttpNetworkReplayStreamer::RetryRequest(TSharedPtr<FQueuedHttpRequest> Request,FHttpResponsePtr HttpResponse,const bool bIgnoreResponseCode=false)
```

[Разбор связанной реализации](symbols-1496.md#sym-1495241)

<a id="sym-1495425"></a>

## FHttpNetworkReplayStreamer::EnumerateCheckpoints

Source/Runtime/NetworkReplayStreaming/HttpNetworkReplayStreaming/Public/HttpNetworkReplayStreaming.h, строка 304 · prototype

```
void FHttpNetworkReplayStreamer::EnumerateCheckpoints()
```

[Разбор связанной реализации](symbols-1496.md#sym-1495298)

<a id="sym-1495426"></a>

## FHttpNetworkReplayStreamer::ConditionallyEnumerateCheckpoints

Source/Runtime/NetworkReplayStreaming/HttpNetworkReplayStreaming/Public/HttpNetworkReplayStreaming.h, строка 305 · prototype

```
void FHttpNetworkReplayStreamer::ConditionallyEnumerateCheckpoints()
```

[Разбор связанной реализации](symbols-1496.md#sym-1495299)

<a id="sym-1495427"></a>

## FHttpNetworkReplayStreamer::ProcessRequestInternal

Source/Runtime/NetworkReplayStreaming/HttpNetworkReplayStreaming/Public/HttpNetworkReplayStreaming.h, строка 307 · prototype

```
void FHttpNetworkReplayStreamer::ProcessRequestInternal(TSharedPtr<class IHttpRequest,ESPMode::ThreadSafe> Request)
```

[Разбор связанной реализации](symbols-1496.md#sym-1495321)

<a id="sym-1495428"></a>

## FHttpNetworkReplayStreamer::SupportsCompression

Source/Runtime/NetworkReplayStreaming/HttpNetworkReplayStreaming/Public/HttpNetworkReplayStreaming.h, строка 308 · function

```
bool FHttpNetworkReplayStreamer::SupportsCompression() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 308–308

```
308 Возвращает false
```

<a id="sym-1495429"></a>

## FHttpNetworkReplayStreamer::CompressBuffer

Source/Runtime/NetworkReplayStreaming/HttpNetworkReplayStreaming/Public/HttpNetworkReplayStreaming.h, строка 309 · function

```
bool FHttpNetworkReplayStreamer::CompressBuffer(const TArray<uint8> & InBuffer,FHttpStreamFArchive & OutCompressed) const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 309–309

```
309 Возвращает false
```

<a id="sym-1495430"></a>

## FHttpNetworkReplayStreamer::DecompressBuffer

Source/Runtime/NetworkReplayStreaming/HttpNetworkReplayStreaming/Public/HttpNetworkReplayStreaming.h, строка 310 · function

```
bool FHttpNetworkReplayStreamer::DecompressBuffer(FHttpStreamFArchive & InCompressed,TArray<uint8> & OutBuffer) const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 310–310

```
310 Возвращает false
```

<a id="sym-1495431"></a>

## FHttpNetworkReplayStreamer::GetRecordingMetadata

Source/Runtime/NetworkReplayStreaming/HttpNetworkReplayStreaming/Public/HttpNetworkReplayStreaming.h, строка 312 · prototype

```
FString FHttpNetworkReplayStreamer::GetRecordingMetadata() const
```

[Разбор связанной реализации](symbols-1496.md#sym-1495233)

<a id="sym-1495432"></a>

## FHttpNetworkReplayStreamer::DecompressResponse

Source/Runtime/NetworkReplayStreaming/HttpNetworkReplayStreaming/Public/HttpNetworkReplayStreaming.h, строка 313 · prototype

```
bool FHttpNetworkReplayStreamer::DecompressResponse(FHttpResponsePtr HttpResponse,TArray<uint8> & ResultBuffer) const
```

[Разбор связанной реализации](symbols-1496.md#sym-1495312)

<a id="sym-1495433"></a>

## FHttpNetworkReplayStreamer::CompressRequest

Source/Runtime/NetworkReplayStreaming/HttpNetworkReplayStreaming/Public/HttpNetworkReplayStreaming.h, строка 314 · prototype

```
bool FHttpNetworkReplayStreamer::CompressRequest(FHttpRequestPtr HttpRequest,const TArray<uint8> & RequestBuffer) const
```

[Разбор связанной реализации](symbols-1496.md#sym-1495244)

<a id="sym-1495434"></a>

## FHttpNetworkReplayStreamer::InternalGotoTimeInMS

Source/Runtime/NetworkReplayStreaming/HttpNetworkReplayStreaming/Public/HttpNetworkReplayStreaming.h, строка 316 · prototype

```
void FHttpNetworkReplayStreamer::InternalGotoTimeInMS(const uint32 TimeInMS,const FGotoCallback & Delegate,bool bDelta)
```

Реализация для этой записи пока не установлена.

<a id="sym-1495435"></a>

## FHttpNetworkReplayStreamer::InternalGotoCheckpointIndex

Source/Runtime/NetworkReplayStreaming/HttpNetworkReplayStreaming/Public/HttpNetworkReplayStreaming.h, строка 317 · prototype

```
void FHttpNetworkReplayStreamer::InternalGotoCheckpointIndex(const int32 CheckpointIndex,const FGotoCallback & Delegate,const FHttpRequestCompleteDelegate & RequestDelegate)
```

Реализация для этой записи пока не установлена.

<a id="sym-1495436"></a>

## FHttpNetworkReplayStreamer::RequestFinished

Source/Runtime/NetworkReplayStreaming/HttpNetworkReplayStreaming/Public/HttpNetworkReplayStreaming.h, строка 320 · prototype

```
void FHttpNetworkReplayStreamer::RequestFinished(EReplayStreamerState ExpectedStreamerState,EQueuedHttpRequestType::Type ExpectedType,FHttpRequestPtr HttpRequest)
```

[Разбор связанной реализации](symbols-1496.md#sym-1495303)

Комментарий исходника

```
Delegates
```

<a id="sym-1495437"></a>

## FHttpNetworkReplayStreamer::HttpStartDownloadingFinished

Source/Runtime/NetworkReplayStreaming/HttpNetworkReplayStreaming/Public/HttpNetworkReplayStreaming.h, строка 322 · prototype

```
void FHttpNetworkReplayStreamer::HttpStartDownloadingFinished(FHttpRequestPtr HttpRequest,FHttpResponsePtr HttpResponse,bool bSucceeded)
```

[Разбор связанной реализации](symbols-1496.md#sym-1495310)

<a id="sym-1495438"></a>

## FHttpNetworkReplayStreamer::HttpDownloadHeaderFinished

Source/Runtime/NetworkReplayStreaming/HttpNetworkReplayStreaming/Public/HttpNetworkReplayStreaming.h, строка 323 · prototype

```
void FHttpNetworkReplayStreamer::HttpDownloadHeaderFinished(FHttpRequestPtr HttpRequest,FHttpResponsePtr HttpResponse,bool bSucceeded,FDownloadHeaderCallback Delegate)
```

[Разбор связанной реализации](symbols-1496.md#sym-1495311)

<a id="sym-1495439"></a>

## FHttpNetworkReplayStreamer::HttpDownloadFinished

Source/Runtime/NetworkReplayStreaming/HttpNetworkReplayStreaming/Public/HttpNetworkReplayStreaming.h, строка 324 · prototype

```
void FHttpNetworkReplayStreamer::HttpDownloadFinished(FHttpRequestPtr HttpRequest,FHttpResponsePtr HttpResponse,bool bSucceeded,int32 RequestedStreamChunkIndex,bool bStreamWasLive)
```

[Разбор связанной реализации](symbols-1496.md#sym-1495313)

<a id="sym-1495440"></a>

## FHttpNetworkReplayStreamer::HttpDownloadCheckpointFinished

Source/Runtime/NetworkReplayStreaming/HttpNetworkReplayStreaming/Public/HttpNetworkReplayStreaming.h, строка 325 · prototype

```
void FHttpNetworkReplayStreamer::HttpDownloadCheckpointFinished(FHttpRequestPtr HttpRequest,FHttpResponsePtr HttpResponse,bool bSucceeded)
```

[Разбор связанной реализации](symbols-1496.md#sym-1495314)

<a id="sym-1495441"></a>

## FHttpNetworkReplayStreamer::HttpDownloadCheckpointDeltaFinished

Source/Runtime/NetworkReplayStreaming/HttpNetworkReplayStreaming/Public/HttpNetworkReplayStreaming.h, строка 326 · prototype

```
void FHttpNetworkReplayStreamer::HttpDownloadCheckpointDeltaFinished(FHttpRequestPtr HttpRequest,FHttpResponsePtr HttpResponse,bool bSucceeded)
```

[Разбор связанной реализации](symbols-1496.md#sym-1495326)

<a id="sym-1495442"></a>

## FHttpNetworkReplayStreamer::HttpRefreshViewerFinished

Source/Runtime/NetworkReplayStreaming/HttpNetworkReplayStreaming/Public/HttpNetworkReplayStreaming.h, строка 327 · prototype

```
void FHttpNetworkReplayStreamer::HttpRefreshViewerFinished(FHttpRequestPtr HttpRequest,FHttpResponsePtr HttpResponse,bool bSucceeded)
```

[Разбор связанной реализации](symbols-1496.md#sym-1495315)

<a id="sym-1495443"></a>

## FHttpNetworkReplayStreamer::HttpStartUploadingFinished

Source/Runtime/NetworkReplayStreaming/HttpNetworkReplayStreaming/Public/HttpNetworkReplayStreaming.h, строка 328 · prototype

```
void FHttpNetworkReplayStreamer::HttpStartUploadingFinished(FHttpRequestPtr HttpRequest,FHttpResponsePtr HttpResponse,bool bSucceeded)
```

[Разбор связанной реализации](symbols-1496.md#sym-1495304)

<a id="sym-1495444"></a>

## FHttpNetworkReplayStreamer::HttpStopUploadingFinished

Source/Runtime/NetworkReplayStreaming/HttpNetworkReplayStreaming/Public/HttpNetworkReplayStreaming.h, строка 329 · prototype

```
void FHttpNetworkReplayStreamer::HttpStopUploadingFinished(FHttpRequestPtr HttpRequest,FHttpResponsePtr HttpResponse,bool bSucceeded)
```

[Разбор связанной реализации](symbols-1496.md#sym-1495305)

<a id="sym-1495445"></a>

## FHttpNetworkReplayStreamer::HttpHeaderUploadFinished

Source/Runtime/NetworkReplayStreaming/HttpNetworkReplayStreaming/Public/HttpNetworkReplayStreaming.h, строка 330 · prototype

```
void FHttpNetworkReplayStreamer::HttpHeaderUploadFinished(FHttpRequestPtr HttpRequest,FHttpResponsePtr HttpResponse,bool bSucceeded)
```

[Разбор связанной реализации](symbols-1496.md#sym-1495306)

<a id="sym-1495446"></a>

## FHttpNetworkReplayStreamer::HttpUploadStreamFinished

Source/Runtime/NetworkReplayStreaming/HttpNetworkReplayStreaming/Public/HttpNetworkReplayStreaming.h, строка 331 · prototype

```
void FHttpNetworkReplayStreamer::HttpUploadStreamFinished(FHttpRequestPtr HttpRequest,FHttpResponsePtr HttpResponse,bool bSucceeded)
```

[Разбор связанной реализации](symbols-1496.md#sym-1495307)

<a id="sym-1495447"></a>

## FHttpNetworkReplayStreamer::HttpUploadCheckpointFinished

Source/Runtime/NetworkReplayStreaming/HttpNetworkReplayStreaming/Public/HttpNetworkReplayStreaming.h, строка 332 · prototype

```
void FHttpNetworkReplayStreamer::HttpUploadCheckpointFinished(FHttpRequestPtr HttpRequest,FHttpResponsePtr HttpResponse,bool bSucceeded)
```

[Разбор связанной реализации](symbols-1496.md#sym-1495308)

<a id="sym-1495448"></a>

## FHttpNetworkReplayStreamer::HttpUploadCustomEventFinished

Source/Runtime/NetworkReplayStreaming/HttpNetworkReplayStreaming/Public/HttpNetworkReplayStreaming.h, строка 333 · prototype

```
void FHttpNetworkReplayStreamer::HttpUploadCustomEventFinished(FHttpRequestPtr HttpRequest,FHttpResponsePtr HttpResponse,bool bSucceeded)
```

[Разбор связанной реализации](symbols-1496.md#sym-1495309)

<a id="sym-1495449"></a>

## FHttpNetworkReplayStreamer::HttpEnumerateSessionsFinished

Source/Runtime/NetworkReplayStreaming/HttpNetworkReplayStreaming/Public/HttpNetworkReplayStreaming.h, строка 334 · prototype

```
void FHttpNetworkReplayStreamer::HttpEnumerateSessionsFinished(FHttpRequestPtr HttpRequest,FHttpResponsePtr HttpResponse,bool bSucceeded,FEnumerateStreamsCallback Delegate)
```

[Разбор связанной реализации](symbols-1496.md#sym-1495316)

<a id="sym-1495450"></a>

## FHttpNetworkReplayStreamer::HttpEnumerateCheckpointsFinished

Source/Runtime/NetworkReplayStreaming/HttpNetworkReplayStreaming/Public/HttpNetworkReplayStreaming.h, строка 335 · prototype

```
void FHttpNetworkReplayStreamer::HttpEnumerateCheckpointsFinished(FHttpRequestPtr HttpRequest,FHttpResponsePtr HttpResponse,bool bSucceeded)
```

[Разбор связанной реализации](symbols-1496.md#sym-1495317)

<a id="sym-1495451"></a>

## FHttpNetworkReplayStreamer::HttpEnumerateEventsFinished

Source/Runtime/NetworkReplayStreaming/HttpNetworkReplayStreaming/Public/HttpNetworkReplayStreaming.h, строка 336 · prototype

```
void FHttpNetworkReplayStreamer::HttpEnumerateEventsFinished(FHttpRequestPtr HttpRequest,FHttpResponsePtr HttpResponse,bool bSucceeded,FEnumerateEventsCallback EnumerateEventsDelegate)
```

[Разбор связанной реализации](symbols-1496.md#sym-1495318)

<a id="sym-1495452"></a>

## FHttpNetworkReplayStreamer::HttpAddUserFinished

Source/Runtime/NetworkReplayStreaming/HttpNetworkReplayStreaming/Public/HttpNetworkReplayStreaming.h, строка 337 · prototype

```
void FHttpNetworkReplayStreamer::HttpAddUserFinished(FHttpRequestPtr HttpRequest,FHttpResponsePtr HttpResponse,bool bSucceeded)
```

[Разбор связанной реализации](symbols-1496.md#sym-1495319)

<a id="sym-1495453"></a>

## FHttpNetworkReplayStreamer::HttpRequestEventDataFinished

Source/Runtime/NetworkReplayStreaming/HttpNetworkReplayStreaming/Public/HttpNetworkReplayStreaming.h, строка 338 · prototype

```
void FHttpNetworkReplayStreamer::HttpRequestEventDataFinished(FHttpRequestPtr HttpRequest,FHttpResponsePtr HttpResponse,bool bSucceeded,FRequestEventDataCallback RequestEventDataCompleteDelegate)
```

[Разбор связанной реализации](symbols-1496.md#sym-1495257)

<a id="sym-1495454"></a>

## FHttpNetworkReplayStreamer::KeepReplayFinished

Source/Runtime/NetworkReplayStreaming/HttpNetworkReplayStreaming/Public/HttpNetworkReplayStreaming.h, строка 342 · prototype

```
void FHttpNetworkReplayStreamer::KeepReplayFinished(FHttpRequestPtr HttpRequest,FHttpResponsePtr HttpResponse,bool bSucceeded,FKeepReplayCallback KeepReplayDelegate,FString ReplayName)
```

[Разбор связанной реализации](symbols-1496.md#sym-1495277)

Комментарий исходника

```
Purposefully passing a copy of a string here, as we call this from a delegate and don't want
to inadvertently capture a reference which may go out of scope.
```

<a id="sym-1495455"></a>

## FHttpNetworkReplayStreamer::ProcessNextHttpRequest

Source/Runtime/NetworkReplayStreaming/HttpNetworkReplayStreaming/Public/HttpNetworkReplayStreaming.h, строка 344 · prototype

```
bool FHttpNetworkReplayStreamer::ProcessNextHttpRequest()
```

[Разбор связанной реализации](symbols-1496.md#sym-1495320)

<a id="sym-1495456"></a>

## FHttpNetworkReplayStreamer::Tick

Source/Runtime/NetworkReplayStreaming/HttpNetworkReplayStreaming/Public/HttpNetworkReplayStreaming.h, строка 345 · prototype

```
void FHttpNetworkReplayStreamer::Tick(const float DeltaTime)
```

[Разбор связанной реализации](symbols-1496.md#sym-1495322)

<a id="sym-1495457"></a>

## FHttpNetworkReplayStreamer::IsHttpRequestInFlight

Source/Runtime/NetworkReplayStreaming/HttpNetworkReplayStreaming/Public/HttpNetworkReplayStreaming.h, строка 346 · prototype

```
bool FHttpNetworkReplayStreamer::IsHttpRequestInFlight() const
```

[Разбор связанной реализации](symbols-1496.md#sym-1495323)

<a id="sym-1495458"></a>

## FHttpNetworkReplayStreamer::HasPendingHttpRequests

Source/Runtime/NetworkReplayStreaming/HttpNetworkReplayStreaming/Public/HttpNetworkReplayStreaming.h, строка 347 · prototype

```
bool FHttpNetworkReplayStreamer::HasPendingHttpRequests() const
```

[Разбор связанной реализации](symbols-1496.md#sym-1495324)

<a id="sym-1495459"></a>

## FHttpNetworkReplayStreamer::IsStreaming

Source/Runtime/NetworkReplayStreaming/HttpNetworkReplayStreaming/Public/HttpNetworkReplayStreaming.h, строка 348 · prototype

```
bool FHttpNetworkReplayStreamer::IsStreaming() const
```

[Разбор связанной реализации](symbols-1496.md#sym-1495325)

<a id="sym-1495460"></a>

## FHttpNetworkReplayStreamingFactory::CreateReplayStreamer

Source/Runtime/NetworkReplayStreaming/HttpNetworkReplayStreaming/Public/HttpNetworkReplayStreaming.h, строка 398 · prototype

```
UE_API TSharedPtr<INetworkReplayStreamer> FHttpNetworkReplayStreamingFactory::CreateReplayStreamer()
```

Комментарий исходника

```
INetworkReplayStreamingFactory
```

<a id="sym-1495461"></a>

## FHttpNetworkReplayStreamingFactory::Tick

Source/Runtime/NetworkReplayStreaming/HttpNetworkReplayStreaming/Public/HttpNetworkReplayStreaming.h, строка 401 · prototype

```
UE_API void FHttpNetworkReplayStreamingFactory::Tick(float DeltaTime)
```

[Разбор связанной реализации](symbols-1496.md#sym-1495329)

Комментарий исходника

```
FTickableGameObject
```

<a id="sym-1495462"></a>

## FHttpNetworkReplayStreamingFactory::GetTickableTickType

Source/Runtime/NetworkReplayStreaming/HttpNetworkReplayStreaming/Public/HttpNetworkReplayStreaming.h, строка 402 · function

```
ETickableTickType FHttpNetworkReplayStreamingFactory::GetTickableTickType() const
```

AST · строки 402–402

```
402 Возвращает ETickableTickType::Always
```

<a id="sym-1495463"></a>

## FHttpNetworkReplayStreamingFactory::GetStatId

Source/Runtime/NetworkReplayStreaming/HttpNetworkReplayStreaming/Public/HttpNetworkReplayStreaming.h, строка 403 · prototype

```
UE_API TStatId FHttpNetworkReplayStreamingFactory::GetStatId() const
```

[Разбор связанной реализации](symbols-1496.md#sym-1495330)

<a id="sym-1495464"></a>

## FHttpNetworkReplayStreamingFactory::IsTickableWhenPaused

Source/Runtime/NetworkReplayStreaming/HttpNetworkReplayStreaming/Public/HttpNetworkReplayStreaming.h, строка 404 · function

```
bool FHttpNetworkReplayStreamingFactory::IsTickableWhenPaused() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 404–404

```
404 Возвращает true
```

<a id="sym-1495465"></a>

## FHttpNetworkReplayStreamingFactory::Flush

Source/Runtime/NetworkReplayStreaming/HttpNetworkReplayStreaming/Public/HttpNetworkReplayStreaming.h, строка 405 · prototype

```
UE_API void FHttpNetworkReplayStreamingFactory::Flush()
```

[Разбор связанной реализации](symbols-1496.md#sym-1495332)

<a id="sym-1495466"></a>

## FHttpNetworkReplayStreamingFactory::ShutdownModule

Source/Runtime/NetworkReplayStreaming/HttpNetworkReplayStreaming/Public/HttpNetworkReplayStreaming.h, строка 407 · prototype

```
UE_API void FHttpNetworkReplayStreamingFactory::ShutdownModule()
```

[Разбор связанной реализации](symbols-1496.md#sym-1495333)

<a id="sym-1495467"></a>

## FHttpNetworkReplayStreamingFactory::HasPendingHttpRequests

Source/Runtime/NetworkReplayStreaming/HttpNetworkReplayStreaming/Public/HttpNetworkReplayStreaming.h, строка 409 · prototype

```
UE_API bool FHttpNetworkReplayStreamingFactory::HasPendingHttpRequests() const
```

[Разбор связанной реализации](symbols-1496.md#sym-1495331)

<a id="sym-1495468"></a>

## DEFINE_LOG_CATEGORY_STATIC

Source/Runtime/NetworkReplayStreaming/InMemoryNetworkReplayStreaming/Private/InMemoryNetworkReplayStreaming.cpp, строка 12 · prototype

```
DEFINE_LOG_CATEGORY_STATIC(LogMemoryReplay,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-424)

<a id="sym-1495469"></a>

## GetAutomaticDemoName

Source/Runtime/NetworkReplayStreaming/InMemoryNetworkReplayStreaming/Private/InMemoryNetworkReplayStreaming.cpp, строка 14 · function

```
FString GetAutomaticDemoName()
```

AST · строки 14–17

```
16 Возвращает FGuid::NewGuid().ToString()
```

<a id="sym-1495470"></a>

## FInMemoryNetworkReplayStreamer::StartStreaming

Source/Runtime/NetworkReplayStreaming/InMemoryNetworkReplayStreaming/Private/InMemoryNetworkReplayStreaming.cpp, строка 19 · function

```
void FInMemoryNetworkReplayStreamer::StartStreaming(const FStartStreamingParameters & Params,const FStartStreamingCallback & Delegate)
```

AST · строки 19–90

```
21 Объявляет — FStartStreamingResult Result;
22 Записывает в Result.bRecording значение Params.bRecord
24 Если ( Params.CustomName.IsEmpty() )
26   Если ( Params.bRecord )
29     Записывает в CurrentStreamName значение GetAutomaticDemoName()
31   Иначе
34     Записывает в Result.Result значение EStreamingOperationResult::ReplayNotFound
35     Вызывает Delegate.ExecuteIfBound(Result)
36     Завершает вызов без значения
39 Иначе
41   Записывает в CurrentStreamName значение Params.CustomName
44 Если ( !Params.bRecord )
46   Объявляет — FInMemoryReplay* FoundReplay = GetCurrentReplay();
47   Если (FoundReplay == nullptr)
49     Записывает в Result.Result значение EStreamingOperationResult::ReplayNotFound
50     Вызывает Delegate.ExecuteIfBound(Result)
51     Завершает вызов без значения
54   Вызывает FileAr.Reset(new FInMemoryReplayStreamArchive(FoundReplay->StreamChunks))
55   Вызывает FileAr->SetIsSaving(Params.bRecord)
56   Вызывает FileAr->SetIsLoading(!Params.bRecord)
57   Вызывает HeaderAr.Reset(new FMemoryReader(FoundReplay->Header))
58   Записывает в StreamerState значение EReplayStreamerState::Playback
60 Иначе
63   Объявляет — TUniquePtr<FInMemoryReplay> NewReplay(new FInMemoryReplay);
65   Записывает в NewReplay->StreamInfo.Name значение CurrentStreamName
66   Записывает в NewReplay->StreamInfo.FriendlyName значение Params.FriendlyName
67   Записывает в NewReplay->StreamInfo.Timestamp значение FDateTime::Now()
68   Записывает в NewReplay->StreamInfo.bIsLive значение true
69   Записывает в NewReplay->StreamInfo.Changelist значение Params.ReplayVersion.Changelist
70   Записывает в NewReplay->NetworkVersion значение Params.ReplayVersion.NetworkVersion
73   Вызывает FileAr.Reset(new FInMemoryReplayStreamArchive(NewReplay->StreamChunks))
74   Вызывает FileAr->SetIsSaving(Params.bRecord)
75   Вызывает FileAr->SetIsLoading(!Params.bRecord)
76   Вызывает HeaderAr.Reset(new FMemoryWriter(NewReplay->Header))
78   Вызывает OwningFactory->Replays.Add(CurrentStreamName, MoveTemp(NewReplay))
80   Записывает в StreamerState значение EReplayStreamerState::Recording
84 Если (FileAr.Get() != nullptr && HeaderAr.Get() != nullptr)
86   Записывает в Result.Result значение EStreamingOperationResult::Success
89 Вызывает Delegate.ExecuteIfBound(Result)
```

<a id="sym-1495471"></a>

## FInMemoryNetworkReplayStreamer::StopStreaming

Source/Runtime/NetworkReplayStreaming/InMemoryNetworkReplayStreaming/Private/InMemoryNetworkReplayStreaming.cpp, строка 92 · function

```
void FInMemoryNetworkReplayStreamer::StopStreaming()
```

AST · строки 92–112

```
94 Если (StreamerState == EReplayStreamerState::Recording)
96   Объявляет — FInMemoryReplay* FoundReplay = GetCurrentReplayChecked();
98   Записывает в FoundReplay->StreamInfo.SizeInBytes значение FoundReplay->Header.Num() + FoundReplay->TotalStreamSize() + FoundReplay->Metadata.Num()
99   Перебор — for(const auto& Checkpoint : FoundReplay->Checkpoints)
101     Обновляет FoundReplay->StreamInfo.SizeInBytes операцией += с Checkpoint.Data.Num()
104   Записывает в FoundReplay->StreamInfo.bIsLive значение false
107 Вызывает HeaderAr.Reset()
108 Вызывает FileAr.Reset()
110 Вызывает CurrentStreamName.Empty()
111 Записывает в StreamerState значение EReplayStreamerState::Idle
```

<a id="sym-1495472"></a>

## FInMemoryNetworkReplayStreamer::GetHeaderArchive

Source/Runtime/NetworkReplayStreaming/InMemoryNetworkReplayStreaming/Private/InMemoryNetworkReplayStreaming.cpp, строка 114 · function

```
FArchive * FInMemoryNetworkReplayStreamer::GetHeaderArchive()
```

Возвращает результат HeaderAr.Get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 114–117

```
116 Возвращает HeaderAr.Get()
```

<a id="sym-1495473"></a>

## FInMemoryNetworkReplayStreamer::GetStreamingArchive

Source/Runtime/NetworkReplayStreaming/InMemoryNetworkReplayStreaming/Private/InMemoryNetworkReplayStreaming.cpp, строка 119 · function

```
FArchive * FInMemoryNetworkReplayStreamer::GetStreamingArchive()
```

Возвращает результат FileAr.Get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 119–122

```
121 Возвращает FileAr.Get()
```

<a id="sym-1495474"></a>

## FInMemoryNetworkReplayStreamer::UpdateTotalDemoTime

Source/Runtime/NetworkReplayStreaming/InMemoryNetworkReplayStreaming/Private/InMemoryNetworkReplayStreaming.cpp, строка 124 · function

```
void FInMemoryNetworkReplayStreamer::UpdateTotalDemoTime(uint32 TimeInMS)
```

AST · строки 124–131

```
126 Вызывает check(StreamerState == EReplayStreamerState::Recording)
128 Объявляет — FInMemoryReplay* FoundReplay = GetCurrentReplayChecked();
130 Записывает в FoundReplay->StreamInfo.LengthInMS значение TimeInMS
```

<a id="sym-1495475"></a>

## FInMemoryNetworkReplayStreamer::GetTotalDemoTime

Source/Runtime/NetworkReplayStreaming/InMemoryNetworkReplayStreaming/Private/InMemoryNetworkReplayStreaming.cpp, строка 133 · function

```
uint32 FInMemoryNetworkReplayStreamer::GetTotalDemoTime() const
```

AST · строки 133–140

```
135 Вызывает check(StreamerState != EReplayStreamerState::Idle)
137 Объявляет — const FInMemoryReplay* FoundReplay = GetCurrentReplayChecked();
139 Возвращает FoundReplay->StreamInfo.LengthInMS
```

<a id="sym-1495476"></a>

## FInMemoryNetworkReplayStreamer::IsDataAvailable

Source/Runtime/NetworkReplayStreaming/InMemoryNetworkReplayStreaming/Private/InMemoryNetworkReplayStreaming.cpp, строка 142 · function

```
bool FInMemoryNetworkReplayStreamer::IsDataAvailable() const
```

AST · строки 142–148

```
147 Возвращает StreamerState == EReplayStreamerState::Playback && FileAr.IsValid() && FileAr->Tell() < FileAr->TotalSize()
```

<a id="sym-1495477"></a>

## FInMemoryNetworkReplayStreamer::IsLive

Source/Runtime/NetworkReplayStreaming/InMemoryNetworkReplayStreaming/Private/InMemoryNetworkReplayStreaming.cpp, строка 150 · function

```
bool FInMemoryNetworkReplayStreamer::IsLive() const
```

Возвращает результат IsNamedStreamLive с аргументами CurrentStreamName. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 150–153

```
152 Возвращает IsNamedStreamLive(CurrentStreamName)
```

<a id="sym-1495478"></a>

## FInMemoryNetworkReplayStreamer::IsNamedStreamLive

Source/Runtime/NetworkReplayStreaming/InMemoryNetworkReplayStreaming/Private/InMemoryNetworkReplayStreaming.cpp, строка 155 · function

```
bool FInMemoryNetworkReplayStreamer::IsNamedStreamLive(const FString & StreamName) const
```

AST · строки 155–164

```
157 Объявляет — TUniquePtr<FInMemoryReplay>* FoundReplay = OwningFactory->Replays.Find(StreamName);
158 Если (FoundReplay != nullptr)
160   Возвращает (*FoundReplay)->StreamInfo.bIsLive
163 Возвращает false
```

<a id="sym-1495479"></a>

## FInMemoryNetworkReplayStreamer::DeleteFinishedStream

Source/Runtime/NetworkReplayStreaming/InMemoryNetworkReplayStreaming/Private/InMemoryNetworkReplayStreaming.cpp, строка 166 · function

```
void FInMemoryNetworkReplayStreamer::DeleteFinishedStream(const FString & StreamName,const int32 UserIndex,const FDeleteFinishedStreamCallback & Delegate)
```

Передаёт управление DeleteFinishedStream с аргументами StreamName, Delegate. Сам вызов записан как отдельная инструкция.

AST · строки 166–169

```
168 Вызывает DeleteFinishedStream(StreamName, Delegate)
```

<a id="sym-1495480"></a>

## FInMemoryNetworkReplayStreamer::DeleteFinishedStream

Source/Runtime/NetworkReplayStreaming/InMemoryNetworkReplayStreaming/Private/InMemoryNetworkReplayStreaming.cpp, строка 171 · function

```
void FInMemoryNetworkReplayStreamer::DeleteFinishedStream(const FString & StreamName,const FDeleteFinishedStreamCallback & Delegate)
```

AST · строки 171–191

```
174 Объявляет — FDeleteFinishedStreamResult Result;
177 Если (IsNamedStreamLive(StreamName))
179   Вызывает UE_LOGF(LogMemoryReplay, Log, "Can't delete network replay stream %ls because it is live!", *StreamName)
181 Иначе
183   Если (OwningFactory->Replays.Remove(StreamName) > 0)
185     Записывает в Result.Result значение EStreamingOperationResult::Success
190 Вызывает Delegate.ExecuteIfBound(Result)
```

<a id="sym-1495481"></a>

## FInMemoryNetworkReplayStreamer::EnumerateRecentStreams

Source/Runtime/NetworkReplayStreaming/InMemoryNetworkReplayStreaming/Private/InMemoryNetworkReplayStreaming.cpp, строка 193 · function

```
void FInMemoryNetworkReplayStreamer::EnumerateRecentStreams(const FNetworkReplayVersion & ReplayVersion,const int32 UserIndex,const FEnumerateStreamsCallback & Delegate)
```

AST · строки 193–199

```
195 Вызывает UE_LOGF(LogMemoryReplay, Log, "FInMemoryNetworkReplayStreamer::EnumerateRecentStreams is currently unsupported.")
196 Объявляет — FEnumerateStreamsResult Result;
197 Записывает в Result.Result значение EStreamingOperationResult::Unsupported
198 Вызывает Delegate.Execute(Result)
```

<a id="sym-1495482"></a>

## FInMemoryNetworkReplayStreamer::EnumerateStreams

Source/Runtime/NetworkReplayStreaming/InMemoryNetworkReplayStreaming/Private/InMemoryNetworkReplayStreaming.cpp, строка 201 · function

```
void FInMemoryNetworkReplayStreamer::EnumerateStreams(const FNetworkReplayVersion & ReplayVersion,const int32 UserIndex,const FString & MetaString,const TArray<FString> & ExtraParms,const FEnumerateStreamsCallback & Delegate)
```

AST · строки 201–222

```
203 Объявляет — FEnumerateStreamsResult Result;
204 Записывает в Result.Result значение EStreamingOperationResult::Success
206 Перебор — for ( const auto& StreamPair : OwningFactory->Replays )
209   Объявляет — const bool NetworkVersionMatches = ReplayVersion.NetworkVersion == StreamPair.Value->NetworkVersion;
210   Объявляет — const bool ChangelistMatches = ReplayVersion.Changelist == StreamPair.Value->StreamInfo.Changelist;
212   Объявляет — const bool NetworkVersionPasses = ReplayVersion.NetworkVersion == 0 || NetworkVersionMatches;
213   Объявляет — const bool ChangelistPasses = ReplayVersion.Changelist == 0 || ChangelistMatches;
215   Если ( NetworkVersionPasses && ChangelistPasses )
217     Вызывает Result.FoundStreams.Add( StreamPair.Value->StreamInfo )
221 Вызывает Delegate.ExecuteIfBound( Result )
```

<a id="sym-1495483"></a>

## FInMemoryNetworkReplayStreamer::AddUserToReplay

Source/Runtime/NetworkReplayStreaming/InMemoryNetworkReplayStreaming/Private/InMemoryNetworkReplayStreaming.cpp, строка 224 · function

```
void FInMemoryNetworkReplayStreamer::AddUserToReplay(const FString & UserString)
```

Передаёт управление UE_LOGF с аргументами LogMemoryReplay, Log, "FInMemoryNetworkReplayStreamer::AddUserToReplay is currently unsupported.". Сам вызов записан как отдельная инструкция.

AST · строки 224–227

```
226 Вызывает UE_LOGF(LogMemoryReplay, Log, "FInMemoryNetworkReplayStreamer::AddUserToReplay is currently unsupported.")
```

<a id="sym-1495484"></a>

## FInMemoryNetworkReplayStreamer::AddEvent

Source/Runtime/NetworkReplayStreaming/InMemoryNetworkReplayStreaming/Private/InMemoryNetworkReplayStreaming.cpp, строка 229 · function

```
void FInMemoryNetworkReplayStreamer::AddEvent(const uint32 TimeInMS,const FString & Group,const FString & Meta,const TArray<uint8> & Data)
```

Передаёт управление UE_LOGF с аргументами LogMemoryReplay, Log, "FInMemoryNetworkReplayStreamer::AddEvent is currently unsupported.". Сам вызов записан как отдельная инструкция.

AST · строки 229–232

```
231 Вызывает UE_LOGF(LogMemoryReplay, Log, "FInMemoryNetworkReplayStreamer::AddEvent is currently unsupported.")
```

<a id="sym-1495485"></a>

## FInMemoryNetworkReplayStreamer::EnumerateEvents

Source/Runtime/NetworkReplayStreaming/InMemoryNetworkReplayStreaming/Private/InMemoryNetworkReplayStreaming.cpp, строка 234 · function

```
void FInMemoryNetworkReplayStreamer::EnumerateEvents(const FString & ReplayName,const FString & Group,const int32 UserIndex,const FEnumerateEventsCallback & Delegate)
```

Передаёт управление EnumerateEvents с аргументами Group, Delegate. Сам вызов записан как отдельная инструкция.

AST · строки 234–237

```
236 Вызывает EnumerateEvents(Group, Delegate)
```

<a id="sym-1495486"></a>

## FInMemoryNetworkReplayStreamer::EnumerateEvents

Source/Runtime/NetworkReplayStreaming/InMemoryNetworkReplayStreaming/Private/InMemoryNetworkReplayStreaming.cpp, строка 239 · function

```
void FInMemoryNetworkReplayStreamer::EnumerateEvents(const FString & ReplayName,const FString & Group,const FEnumerateEventsCallback & Delegate)
```

Передаёт управление EnumerateEvents с аргументами Group, Delegate. Сам вызов записан как отдельная инструкция.

AST · строки 239–242

```
241 Вызывает EnumerateEvents(Group, Delegate)
```

<a id="sym-1495487"></a>

## FInMemoryNetworkReplayStreamer::EnumerateEvents

Source/Runtime/NetworkReplayStreaming/InMemoryNetworkReplayStreaming/Private/InMemoryNetworkReplayStreaming.cpp, строка 244 · function

```
void FInMemoryNetworkReplayStreamer::EnumerateEvents(const FString & Group,const FEnumerateEventsCallback & Delegate)
```

AST · строки 244–250

```
246 Вызывает UE_LOGF(LogMemoryReplay, Log, "FInMemoryNetworkReplayStreamer::EnumerateEvents is currently unsupported.")
247 Объявляет — FEnumerateEventsResult Result;
248 Записывает в Result.Result значение EStreamingOperationResult::Unsupported
249 Вызывает Delegate.Execute(Result)
```

<a id="sym-1495488"></a>

## FInMemoryNetworkReplayStreamer::RequestEventData

Source/Runtime/NetworkReplayStreaming/InMemoryNetworkReplayStreaming/Private/InMemoryNetworkReplayStreaming.cpp, строка 252 · function

```
void FInMemoryNetworkReplayStreamer::RequestEventData(const FString & EventID,const FRequestEventDataCallback & Delegate)
```

AST · строки 252–258

```
254 Вызывает UE_LOGF(LogMemoryReplay, Log, "FInMemoryNetworkReplayStreamer::RequestEventData is currently unsupported.")
255 Объявляет — FRequestEventDataResult Result;
256 Записывает в Result.Result значение EStreamingOperationResult::Unsupported
257 Вызывает Delegate.Execute(Result)
```

<a id="sym-1495489"></a>

## FInMemoryNetworkReplayStreamer::RequestEventData

Source/Runtime/NetworkReplayStreaming/InMemoryNetworkReplayStreaming/Private/InMemoryNetworkReplayStreaming.cpp, строка 260 · function

```
void FInMemoryNetworkReplayStreamer::RequestEventData(const FString & ReplayName,const FString & EventID,const FRequestEventDataCallback & Delegate)
```

Передаёт управление RequestEventData с аргументами EventID, Delegate. Сам вызов записан как отдельная инструкция.

AST · строки 260–263

```
262 Вызывает RequestEventData(EventID, Delegate)
```

<a id="sym-1495490"></a>

## FInMemoryNetworkReplayStreamer::RequestEventData

Source/Runtime/NetworkReplayStreaming/InMemoryNetworkReplayStreaming/Private/InMemoryNetworkReplayStreaming.cpp, строка 265 · function

```
void FInMemoryNetworkReplayStreamer::RequestEventData(const FString & ReplayName,const FString & EventID,const int32 UserIndex,const FRequestEventDataCallback & Delegate)
```

Передаёт управление RequestEventData с аргументами EventID, Delegate. Сам вызов записан как отдельная инструкция.

AST · строки 265–268

```
267 Вызывает RequestEventData(EventID, Delegate)
```

<a id="sym-1495491"></a>

## FInMemoryNetworkReplayStreamer::RequestEventGroupData

Source/Runtime/NetworkReplayStreaming/InMemoryNetworkReplayStreaming/Private/InMemoryNetworkReplayStreaming.cpp, строка 270 · function

```
void FInMemoryNetworkReplayStreamer::RequestEventGroupData(const FString & Group,const FRequestEventGroupDataCallback & Delegate)
```

AST · строки 270–276

```
272 Вызывает UE_LOGF(LogMemoryReplay, Log, "FInMemoryNetworkReplayStreamer::RequestEventGroupData is currently unsupported.")
273 Объявляет — FRequestEventGroupDataResult Result;
274 Записывает в Result.Result значение EStreamingOperationResult::Unsupported
275 Вызывает Delegate.Execute(Result)
```

<a id="sym-1495492"></a>

## FInMemoryNetworkReplayStreamer::RequestEventGroupData

Source/Runtime/NetworkReplayStreaming/InMemoryNetworkReplayStreaming/Private/InMemoryNetworkReplayStreaming.cpp, строка 278 · function

```
void FInMemoryNetworkReplayStreamer::RequestEventGroupData(const FString & ReplayName,const FString & Group,const FRequestEventGroupDataCallback & Delegate)
```

Передаёт управление RequestEventGroupData с аргументами Group, Delegate. Сам вызов записан как отдельная инструкция.

AST · строки 278–281

```
280 Вызывает RequestEventGroupData(Group, Delegate)
```

<a id="sym-1495493"></a>

## FInMemoryNetworkReplayStreamer::RequestEventGroupData

Source/Runtime/NetworkReplayStreaming/InMemoryNetworkReplayStreaming/Private/InMemoryNetworkReplayStreaming.cpp, строка 283 · function

```
void FInMemoryNetworkReplayStreamer::RequestEventGroupData(const FString & ReplayName,const FString & Group,const int32 UserIndex,const FRequestEventGroupDataCallback & Delegate)
```

Передаёт управление RequestEventGroupData с аргументами Group, Delegate. Сам вызов записан как отдельная инструкция.

AST · строки 283–286

```
285 Вызывает RequestEventGroupData(Group, Delegate)
```

<a id="sym-1495494"></a>

## FInMemoryNetworkReplayStreamer::SearchEvents

Source/Runtime/NetworkReplayStreaming/InMemoryNetworkReplayStreaming/Private/InMemoryNetworkReplayStreaming.cpp, строка 288 · function

```
void FInMemoryNetworkReplayStreamer::SearchEvents(const FString & EventGroup,const FSearchEventsCallback & Delegate)
```

AST · строки 288–294

```
290 Вызывает UE_LOGF(LogMemoryReplay, Log, "FInMemoryNetworkReplayStreamer::SearchEvents is currently unsupported.")
291 Объявляет — FSearchEventsResult Result;
292 Записывает в Result.Result значение EStreamingOperationResult::Unsupported
293 Вызывает Delegate.Execute(Result)
```

<a id="sym-1495495"></a>

## FInMemoryNetworkReplayStreamer::KeepReplay

Source/Runtime/NetworkReplayStreaming/InMemoryNetworkReplayStreaming/Private/InMemoryNetworkReplayStreaming.cpp, строка 296 · function

```
void FInMemoryNetworkReplayStreamer::KeepReplay(const FString & ReplayName,const bool bKeep,const int32 UserIndex,const FKeepReplayCallback & Delegate)
```

Передаёт управление KeepReplay с аргументами ReplayName, bKeep, Delegate. Сам вызов записан как отдельная инструкция.

AST · строки 296–299

```
298 Вызывает KeepReplay(ReplayName, bKeep, Delegate)
```

<a id="sym-1495496"></a>

## FInMemoryNetworkReplayStreamer::KeepReplay

Source/Runtime/NetworkReplayStreaming/InMemoryNetworkReplayStreaming/Private/InMemoryNetworkReplayStreaming.cpp, строка 301 · function

```
void FInMemoryNetworkReplayStreamer::KeepReplay(const FString & ReplayName,const bool bKeep,const FKeepReplayCallback & Delegate)
```

AST · строки 301–307

```
303 Вызывает UE_LOGF(LogMemoryReplay, Log, "FInMemoryNetworkReplayStreamer::KeepReplay is currently unsupported.")
304 Объявляет — FKeepReplayResult Result;
305 Записывает в Result.Result значение EStreamingOperationResult::Unsupported
306 Вызывает Delegate.Execute(Result)
```

<a id="sym-1495497"></a>

## FInMemoryNetworkReplayStreamer::RenameReplayFriendlyName

Source/Runtime/NetworkReplayStreaming/InMemoryNetworkReplayStreaming/Private/InMemoryNetworkReplayStreaming.cpp, строка 309 · function

```
void FInMemoryNetworkReplayStreamer::RenameReplayFriendlyName(const FString & ReplayName,const FString & NewFriendlyName,const int32 UserIndex,const FRenameReplayCallback & Delegate)
```

Передаёт управление RenameReplayFriendlyName с аргументами ReplayName, NewFriendlyName, Delegate. Сам вызов записан как отдельная инструкция.

AST · строки 309–312

```
311 Вызывает RenameReplayFriendlyName(ReplayName, NewFriendlyName, Delegate)
```

<a id="sym-1495498"></a>

## FInMemoryNetworkReplayStreamer::RenameReplayFriendlyName

Source/Runtime/NetworkReplayStreaming/InMemoryNetworkReplayStreaming/Private/InMemoryNetworkReplayStreaming.cpp, строка 314 · function

```
void FInMemoryNetworkReplayStreamer::RenameReplayFriendlyName(const FString & ReplayName,const FString & NewFriendlyName,const FRenameReplayCallback & Delegate)
```

AST · строки 314–320

```
316 Вызывает UE_LOGF(LogMemoryReplay, Log, "FInMemoryNetworkReplayStreamer::RenameReplayFriendlyName is currently unsupported.")
317 Объявляет — FRenameReplayResult Result;
318 Записывает в Result.Result значение EStreamingOperationResult::Unsupported
319 Вызывает Delegate.Execute(Result)
```

<a id="sym-1495499"></a>

## FInMemoryNetworkReplayStreamer::RenameReplay

Source/Runtime/NetworkReplayStreaming/InMemoryNetworkReplayStreaming/Private/InMemoryNetworkReplayStreaming.cpp, строка 322 · function

```
void FInMemoryNetworkReplayStreamer::RenameReplay(const FString & ReplayName,const FString & NewName,const int32 UserIndex,const FRenameReplayCallback & Delegate)
```

Передаёт управление RenameReplay с аргументами ReplayName, NewName, Delegate. Сам вызов записан как отдельная инструкция.

AST · строки 322–325

```
324 Вызывает RenameReplay(ReplayName, NewName, Delegate)
```

<a id="sym-1495500"></a>

## FInMemoryNetworkReplayStreamer::RenameReplay

Source/Runtime/NetworkReplayStreaming/InMemoryNetworkReplayStreaming/Private/InMemoryNetworkReplayStreaming.cpp, строка 327 · function

```
void FInMemoryNetworkReplayStreamer::RenameReplay(const FString & ReplayName,const FString & NewName,const FRenameReplayCallback & Delegate)
```

AST · строки 327–333

```
329 Вызывает UE_LOGF(LogMemoryReplay, Log, "FInMemoryNetworkReplayStreamer::RenameReplay is currently unsupported.")
330 Объявляет — FRenameReplayResult Result;
331 Записывает в Result.Result значение EStreamingOperationResult::Unsupported
332 Вызывает Delegate.Execute(Result)
```

<a id="sym-1495501"></a>

## FInMemoryNetworkReplayStreamer::GetCheckpointArchive

Source/Runtime/NetworkReplayStreaming/InMemoryNetworkReplayStreaming/Private/InMemoryNetworkReplayStreaming.cpp, строка 335 · function

```
FArchive * FInMemoryNetworkReplayStreamer::GetCheckpointArchive()
```

AST · строки 335–399

```
338 Если ( CheckpointAr.Get() == nullptr )
340   Вызывает check(StreamerState != EReplayStreamerState::Playback)
342   Вызывает UE_LOGF(LogMemoryReplay, Log, "FInMemoryNetworkReplayStreamer::GetCheckpointArchive. Creating new checkpoint.")
344   Объявляет — FInMemoryReplay* FoundReplay = GetCurrentReplayChecked();
347   Если (TimeBufferHintSeconds > 0.0f)
350     Объявляет — const uint32 BufferStartTimeMS = UE::LWC::FloatToIntCastChecked<uint32>(FoundReplay->StreamInfo.LengthInMS - (TimeBufferHintSeconds * 1000.0));
353     Объявляет — uint32 FoundCheckpointTime = 0;
356     Объявляет — int32 FirstCheckpointIndexToKeep = 0;
359     Цикл — for (int32 i = FoundReplay->Checkpoints.Num() - 1; i >= 0; --i)
361       Объявляет — const FInMemoryReplay::FCheckpoint& Checkpoint = FoundReplay->Checkpoints[i];
362       Если (Checkpoint.TimeInMS <= BufferStartTimeMS)
364         Записывает в FirstCheckpointIndexToKeep значение i
365         Записывает в FoundCheckpointTime значение Checkpoint.TimeInMS
366         Выходит из ближайшего цикла или switch — break;
371     Объявляет — const int32 NumCheckpointsToRemove = FirstCheckpointIndexToKeep;
372     Вызывает FoundReplay->Checkpoints.RemoveAt(0, NumCheckpointsToRemove, EAllowShrinking::No)
375     Объявляет — int32 FirstChunkIndexToKeep = 0;
378     Цикл — for (int32 i = FoundReplay->StreamChunks.Num() - 1; i >= 0; --i)
380       Объявляет — const FInMemoryReplay::FStreamChunk& Chunk = FoundReplay->StreamChunks[i];
381       Если (Chunk.TimeInMS <= FoundCheckpointTime)
383         Записывает в FirstChunkIndexToKeep значение i
384         Выходит из ближайшего цикла или switch — break;
389     Объявляет — const int32 NumChunksToRemove = FirstChunkIndexToKeep;
390     Вызывает FoundReplay->StreamChunks.RemoveAt(0, NumChunksToRemove, EAllowShrinking::No)
394   Вызывает CheckpointCurrentlyBeingSaved.Reset()
395   Вызывает CheckpointAr.Reset(new FMemoryWriter(CheckpointCurrentlyBeingSaved.Data))
398 Возвращает CheckpointAr.Get()
```

<a id="sym-1495502"></a>

## FInMemoryNetworkReplayStreamer::FlushCheckpoint

Source/Runtime/NetworkReplayStreaming/InMemoryNetworkReplayStreaming/Private/InMemoryNetworkReplayStreaming.cpp, строка 401 · function

```
void FInMemoryNetworkReplayStreamer::FlushCheckpoint(const uint32 TimeInMS)
```

AST · строки 401–426

```
403 Вызывает UE_LOGF(LogMemoryReplay, Log, "FInMemoryNetworkReplayStreamer::FlushCheckpoint. TimeInMS: %u", TimeInMS)
405 Вызывает check(FileAr.Get() != nullptr)
406 Вызывает check(CheckpointCurrentlyBeingSaved.Data.Num() != 0)
409 Вызывает CheckpointAr.Reset()
411 Записывает в CheckpointCurrentlyBeingSaved.TimeInMS значение TimeInMS
412 Записывает в CheckpointCurrentlyBeingSaved.StreamByteOffset значение IntCastChecked<uint32>(FileAr->Tell())
414 Объявляет — FInMemoryReplay* const FoundReplay = GetCurrentReplayChecked();
416 Объявляет — const int32 NewCheckpointIndex = FoundReplay->Checkpoints.Add(MoveTemp(CheckpointCurrentlyBeingSaved));
419 Объявляет — FInMemoryReplay::FStreamChunk NewChunk;
420 Если (FoundReplay->StreamChunks.Num() > 0)
422   Записывает в NewChunk.StartIndex значение FoundReplay->StreamChunks.Last().StartIndex + FoundReplay->StreamChunks.Last().Data.Num()
423   Записывает в NewChunk.TimeInMS значение FoundReplay->StreamInfo.LengthInMS
425 Вызывает FoundReplay->StreamChunks.Add(NewChunk)
```

<a id="sym-1495503"></a>

## FInMemoryNetworkReplayStreamer::GotoCheckpointIndex

Source/Runtime/NetworkReplayStreaming/InMemoryNetworkReplayStreaming/Private/InMemoryNetworkReplayStreaming.cpp, строка 428 · function

```
void FInMemoryNetworkReplayStreamer::GotoCheckpointIndex(const int32 CheckpointIndex,const FGotoCallback & Delegate,EReplayCheckpointType CheckpointType)
```

Передаёт управление GotoCheckpointIndexInternal с аргументами CheckpointIndex, Delegate, -1. Сам вызов записан как отдельная инструкция.

AST · строки 428–431

```
430 Вызывает GotoCheckpointIndexInternal(CheckpointIndex, Delegate, -1)
```

<a id="sym-1495504"></a>

## FInMemoryNetworkReplayStreamer::GotoCheckpointIndexInternal

Source/Runtime/NetworkReplayStreaming/InMemoryNetworkReplayStreaming/Private/InMemoryNetworkReplayStreaming.cpp, строка 433 · function

```
void FInMemoryNetworkReplayStreamer::GotoCheckpointIndexInternal(int32 CheckpointIndex,const FGotoCallback & Delegate,int32 ExtraSkipTimeInMS)
```

AST · строки 433–472

```
435 Вызывает check( FileAr.Get() != nullptr)
437 Объявляет — FGotoResult Result;
439 Если ( CheckpointIndex == -1 )
442   Вызывает CheckpointAr.Reset(new FArchive)
444   Вызывает FileAr->Seek(0)
445   Записывает в Result.ExtraTimeMS значение ExtraSkipTimeInMS
446   Записывает в Result.Result значение EStreamingOperationResult::Success
447   Записывает в Result.CheckpointInfo.CheckpointIndex значение FReplayCheckpointInfo::NO_CHECKPOINT
448   Записывает в Result.CheckpointInfo.CheckpointStartTime значение FReplayCheckpointInfo::NO_CHECKPOINT
450 Иначе
452   Объявляет — FInMemoryReplay* FoundReplay = GetCurrentReplayChecked();
454   Если (!FoundReplay->Checkpoints.IsValidIndex(CheckpointIndex))
456     Вызывает UE_LOGF(LogMemoryReplay, Log, "FNullNetworkReplayStreamer::GotoCheckpointIndex. Index %i is out of bounds.", CheckpointIndex)
458   Иначе
460     Объявляет — const FInMemoryReplay::FCheckpoint& Checkpoint = FoundReplay->Checkpoints[CheckpointIndex];
461     Вызывает CheckpointAr.Reset(new FMemoryReader(Checkpoint.Data))
463     Вызывает FileAr->Seek(Checkpoint.StreamByteOffset)
464     Записывает в Result.ExtraTimeMS значение ExtraSkipTimeInMS
465     Записывает в Result.Result значение EStreamingOperationResult::Success
466     Записывает в Result.CheckpointInfo.CheckpointIndex значение CheckpointIndex
467     Записывает в Result.CheckpointInfo.CheckpointStartTime значение Checkpoint.TimeInMS
471 Вызывает Delegate.ExecuteIfBound( Result )
```

<a id="sym-1495505"></a>

## FInMemoryNetworkReplayStreamer::GetCurrentReplay

Source/Runtime/NetworkReplayStreaming/InMemoryNetworkReplayStreaming/Private/InMemoryNetworkReplayStreaming.cpp, строка 474 · function

```
FInMemoryReplay * FInMemoryNetworkReplayStreamer::GetCurrentReplay()
```

AST · строки 474–483

```
476 Объявляет — TUniquePtr<FInMemoryReplay>* FoundReplay = OwningFactory->Replays.Find(CurrentStreamName);
477 Если (FoundReplay != nullptr)
479   Возвращает FoundReplay->Get()
482 Возвращает nullptr
```

<a id="sym-1495506"></a>

## FInMemoryNetworkReplayStreamer::GetCurrentReplay

Source/Runtime/NetworkReplayStreaming/InMemoryNetworkReplayStreaming/Private/InMemoryNetworkReplayStreaming.cpp, строка 485 · function

```
FInMemoryReplay * FInMemoryNetworkReplayStreamer::GetCurrentReplay() const
```

AST · строки 485–494

```
487 Объявляет — TUniquePtr<FInMemoryReplay>* FoundReplay = OwningFactory->Replays.Find(CurrentStreamName);
488 Если (FoundReplay != nullptr)
490   Возвращает FoundReplay->Get()
493 Возвращает nullptr
```

<a id="sym-1495507"></a>

## FInMemoryNetworkReplayStreamer::GetCurrentReplayChecked

Source/Runtime/NetworkReplayStreaming/InMemoryNetworkReplayStreaming/Private/InMemoryNetworkReplayStreaming.cpp, строка 496 · function

```
FInMemoryReplay * FInMemoryNetworkReplayStreamer::GetCurrentReplayChecked()
```

AST · строки 496–502

```
498 Объявляет — FInMemoryReplay* FoundReplay = GetCurrentReplay();
499 Вызывает check(FoundReplay != nullptr)
501 Возвращает FoundReplay
```

<a id="sym-1495508"></a>

## FInMemoryNetworkReplayStreamer::GetCurrentReplayChecked

Source/Runtime/NetworkReplayStreaming/InMemoryNetworkReplayStreaming/Private/InMemoryNetworkReplayStreaming.cpp, строка 504 · function

```
FInMemoryReplay * FInMemoryNetworkReplayStreamer::GetCurrentReplayChecked() const
```

AST · строки 504–510

```
506 Объявляет — FInMemoryReplay* FoundReplay = GetCurrentReplay();
507 Вызывает check(FoundReplay != nullptr)
509 Возвращает FoundReplay
```

<a id="sym-1495509"></a>

## FInMemoryNetworkReplayStreamer::GotoTimeInMS

Source/Runtime/NetworkReplayStreaming/InMemoryNetworkReplayStreaming/Private/InMemoryNetworkReplayStreaming.cpp, строка 512 · function

```
void FInMemoryNetworkReplayStreamer::GotoTimeInMS(const uint32 TimeInMS,const FGotoCallback & Delegate,EReplayCheckpointType CheckpointType)
```

AST · строки 512–551

```
514 Объявляет — int32 CheckpointIndex = -1;
516 Объявляет — FInMemoryReplay* FoundReplay = GetCurrentReplayChecked();
520 Цикл — for (int32 i = FoundReplay->Checkpoints.Num() - 1; i >= 0; --i)
522   Если (FoundReplay->Checkpoints[i].TimeInMS <= TimeInMS)
524     Записывает в CheckpointIndex значение i
525     Выходит из ближайшего цикла или switch — break;
529 Если (CheckpointIndex == -1)
535   Если (FoundReplay->StreamChunks.Num() == 0 || FoundReplay->StreamChunks[0].TimeInMS > TimeInMS)
537     Вызывает Delegate.ExecuteIfBound(FGotoResult())
538     Завершает вызов без значения
542 Объявляет — int32 ExtraSkipTimeInMS = TimeInMS;
544 Если ( CheckpointIndex >= 0 )
547   Записывает в ExtraSkipTimeInMS значение TimeInMS - FoundReplay->Checkpoints[ CheckpointIndex ].TimeInMS
550 Вызывает GotoCheckpointIndexInternal( CheckpointIndex, Delegate, ExtraSkipTimeInMS )
```

<a id="sym-1495510"></a>

## FInMemoryNetworkReplayStreamer::Tick

Source/Runtime/NetworkReplayStreaming/InMemoryNetworkReplayStreaming/Private/InMemoryNetworkReplayStreaming.cpp, строка 553 · function

```
void FInMemoryNetworkReplayStreamer::Tick(float DeltaSeconds)
```

AST · строки 553–556

```
554 Пустое тело функции.
```

<a id="sym-1495511"></a>

## FInMemoryNetworkReplayStreamer::GetStatId

Source/Runtime/NetworkReplayStreaming/InMemoryNetworkReplayStreaming/Private/InMemoryNetworkReplayStreaming.cpp, строка 558 · function

```
TStatId FInMemoryNetworkReplayStreamer::GetStatId() const
```

Передаёт управление RETURN_QUICK_DECLARE_CYCLE_STAT с аргументами FInMemoryNetworkReplayStreamer, STATGROUP_Tickables. Сам вызов записан как отдельная инструкция.

AST · строки 558–561

```
560 Вызывает RETURN_QUICK_DECLARE_CYCLE_STAT(FInMemoryNetworkReplayStreamer, STATGROUP_Tickables)
```

<a id="sym-1495512"></a>

## FInMemoryReplayStreamArchive::Serialize

Source/Runtime/NetworkReplayStreaming/InMemoryNetworkReplayStreaming/Private/InMemoryNetworkReplayStreaming.cpp, строка 563 · function

```
void FInMemoryReplayStreamArchive::Serialize(void * V,int64 Length)
```

AST · строки 563–609

```
565 Если (IsLoading() )
567   Если (Pos + Length > TotalSize())
569     Вызывает SetError()
570     Завершает вызов без значения
573   Объявляет — FInMemoryReplay::FStreamChunk* CurrentChunk = GetCurrentChunk();
575   Если (CurrentChunk == nullptr)
577     Вызывает SetError()
578     Завершает вызов без значения
581   Объявляет — const int64 OffsetIntoChunk = Pos - CurrentChunk->StartIndex;
582   Вызывает FMemory::Memcpy(V, CurrentChunk->Data.GetData() + OffsetIntoChunk, Length)
584   Обновляет Pos операцией += с Length
586 Иначе
588   Вызывает check(Pos <= TotalSize())
590   Объявляет — FInMemoryReplay::FStreamChunk* CurrentChunk = GetCurrentChunk();
592   Если (CurrentChunk == nullptr)
594     Вызывает SetError()
595     Завершает вызов без значения
598   Объявляет — const int64 OffsetIntoChunk = Pos - CurrentChunk->StartIndex;
599   Объявляет — const int32 SpaceNeeded = IntCastChecked<int32>(Length - (CurrentChunk->Data.Num() - OffsetIntoChunk));
600   Если (SpaceNeeded > 0)
602     Вызывает CurrentChunk->Data.AddZeroed(SpaceNeeded)
605   Вызывает FMemory::Memcpy(CurrentChunk->Data.GetData() + OffsetIntoChunk, V, Length)
607   Обновляет Pos операцией += с Length
```

<a id="sym-1495513"></a>

## FInMemoryReplayStreamArchive::Tell

Source/Runtime/NetworkReplayStreaming/InMemoryNetworkReplayStreaming/Private/InMemoryNetworkReplayStreaming.cpp, строка 611 · function

```
int64 FInMemoryReplayStreamArchive::Tell()
```

AST · строки 611–614

```
613 Возвращает Pos
```

<a id="sym-1495514"></a>

## FInMemoryReplayStreamArchive::TotalSize

Source/Runtime/NetworkReplayStreaming/InMemoryNetworkReplayStreaming/Private/InMemoryNetworkReplayStreaming.cpp, строка 616 · function

```
int64 FInMemoryReplayStreamArchive::TotalSize()
```

AST · строки 616–624

```
618 Если (Chunks.Num() == 0)
620   Возвращает 0
623 Возвращает Chunks.Last().StartIndex + Chunks.Last().Data.Num()
```

<a id="sym-1495515"></a>

## FInMemoryReplayStreamArchive::Seek

Source/Runtime/NetworkReplayStreaming/InMemoryNetworkReplayStreaming/Private/InMemoryNetworkReplayStreaming.cpp, строка 626 · function

```
void FInMemoryReplayStreamArchive::Seek(int64 InPos)
```

AST · строки 626–631

```
628 Вызывает check(InPos <= TotalSize())
630 Записывает в Pos значение InPos
```

<a id="sym-1495516"></a>

## FInMemoryReplayStreamArchive::AtEnd

Source/Runtime/NetworkReplayStreaming/InMemoryNetworkReplayStreaming/Private/InMemoryNetworkReplayStreaming.cpp, строка 633 · function

```
bool FInMemoryReplayStreamArchive::AtEnd()
```

AST · строки 633–636

```
635 Возвращает Pos >= TotalSize()
```

<a id="sym-1495517"></a>

## FInMemoryReplayStreamArchive::GetCurrentChunk

Source/Runtime/NetworkReplayStreaming/InMemoryNetworkReplayStreaming/Private/InMemoryNetworkReplayStreaming.cpp, строка 638 · function

```
FInMemoryReplay::FStreamChunk * FInMemoryReplayStreamArchive::GetCurrentChunk() const
```

AST · строки 638–651

```
641 Цикл — for (int i = Chunks.Num() - 1; i >= 0; --i)
643   Если (Chunks[i].StartIndex <= Pos)
645     Вызывает check(Chunks[i].StartIndex + Chunks[i].Data.Num() >= Pos)
646     Возвращает &Chunks[i]
650 Возвращает nullptr
```

<a id="sym-1495518"></a>

## IMPLEMENT_MODULE

Source/Runtime/NetworkReplayStreaming/InMemoryNetworkReplayStreaming/Private/InMemoryNetworkReplayStreaming.cpp, строка 653 · function

```
IMPLEMENT_MODULE(FInMemoryNetworkReplayStreamingFactory,InMemoryNetworkReplayStreaming)
```

Границы Ctags · строки 653–658

```
657 Возвращает TSharedPtr<INetworkReplayStreamer>(new FInMemoryNetworkReplayStreamer(this))
```

<a id="sym-1495519"></a>

## FInMemoryReplay::FCheckpoint::FCheckpoint

Source/Runtime/NetworkReplayStreaming/InMemoryNetworkReplayStreaming/Public/InMemoryNetworkReplayStreaming.h, строка 23 · function

```
FInMemoryReplay::FCheckpoint::FCheckpoint()
```

AST · строки 23–25

```
23 Инициализирует — : TimeInMS(0), StreamByteOffset(0)
25 Пустое тело функции.
```

<a id="sym-1495520"></a>

## FInMemoryReplay::FCheckpoint::Reset

Source/Runtime/NetworkReplayStreaming/InMemoryNetworkReplayStreaming/Public/InMemoryNetworkReplayStreaming.h, строка 31 · function

```
void FInMemoryReplay::FCheckpoint::Reset()
```

AST · строки 31–36

```
33 Вызывает Data.Reset()
34 Записывает в TimeInMS значение 0
35 Записывает в StreamByteOffset значение 0
```

<a id="sym-1495521"></a>

## FInMemoryReplay::FStreamChunk::FStreamChunk

Source/Runtime/NetworkReplayStreaming/InMemoryNetworkReplayStreaming/Public/InMemoryNetworkReplayStreaming.h, строка 42 · function

```
FInMemoryReplay::FStreamChunk::FStreamChunk()
```

AST · строки 42–42

```
42 Инициализирует — : StartIndex(0), TimeInMS(0)
42 Пустое тело функции.
```

<a id="sym-1495522"></a>

## FInMemoryReplay::FInMemoryReplay

Source/Runtime/NetworkReplayStreaming/InMemoryNetworkReplayStreaming/Public/InMemoryNetworkReplayStreaming.h, строка 49 · function

```
FInMemoryReplay::FInMemoryReplay()
```

AST · строки 49–54

```
49 Инициализирует — : NetworkVersion(0)
53 Вызывает StreamChunks.Emplace()
```

<a id="sym-1495523"></a>

## FInMemoryReplay::TotalStreamSize

Source/Runtime/NetworkReplayStreaming/InMemoryNetworkReplayStreaming/Public/InMemoryNetworkReplayStreaming.h, строка 63 · function

```
int64 FInMemoryReplay::TotalStreamSize() const
```

AST · строки 63–84

```
65 Объявляет — int64 TotalSize = sizeof(FInMemoryReplay);
67 Обновляет TotalSize операцией += с Header.GetAllocatedSize()
68 Обновляет TotalSize операцией += с StreamChunks.GetAllocatedSize()
70 Перебор — for (const FStreamChunk& Chunk : StreamChunks)
72   Обновляет TotalSize операцией += с Chunk.Data.GetAllocatedSize()
75 Обновляет TotalSize операцией += с Metadata.GetAllocatedSize()
76 Обновляет TotalSize операцией += с Checkpoints.GetAllocatedSize()
78 Перебор — for (const FCheckpoint& Checkpoint : Checkpoints)
80   Обновляет TotalSize операцией += с Checkpoint.Data.GetAllocatedSize()
83 Возвращает TotalSize
```

<a id="sym-1495524"></a>

## FInMemoryReplayStreamArchive::FInMemoryReplayStreamArchive

Source/Runtime/NetworkReplayStreaming/InMemoryNetworkReplayStreaming/Public/InMemoryNetworkReplayStreaming.h, строка 95 · function

```
FInMemoryReplayStreamArchive::FInMemoryReplayStreamArchive(TArray<FInMemoryReplay::FStreamChunk> & InChunks)
```

AST · строки 95–98

```
96 Инициализирует — : Pos(0) , Chunks(InChunks)
98 Пустое тело функции.
```

<a id="sym-1495525"></a>

## FInMemoryReplayStreamArchive::Serialize

Source/Runtime/NetworkReplayStreaming/InMemoryNetworkReplayStreaming/Public/InMemoryNetworkReplayStreaming.h, строка 100 · prototype

```
void FInMemoryReplayStreamArchive::Serialize(void * V,int64 Length)
```

[Разбор связанной реализации](symbols-1496.md#sym-1495512)

<a id="sym-1495526"></a>

## FInMemoryReplayStreamArchive::Tell

Source/Runtime/NetworkReplayStreaming/InMemoryNetworkReplayStreaming/Public/InMemoryNetworkReplayStreaming.h, строка 101 · prototype

```
int64 FInMemoryReplayStreamArchive::Tell()
```

[Разбор связанной реализации](symbols-1496.md#sym-1495513)

<a id="sym-1495527"></a>

## FInMemoryReplayStreamArchive::TotalSize

Source/Runtime/NetworkReplayStreaming/InMemoryNetworkReplayStreaming/Public/InMemoryNetworkReplayStreaming.h, строка 102 · prototype

```
int64 FInMemoryReplayStreamArchive::TotalSize()
```

[Разбор связанной реализации](symbols-1496.md#sym-1495514)

<a id="sym-1495528"></a>

## FInMemoryReplayStreamArchive::Seek

Source/Runtime/NetworkReplayStreaming/InMemoryNetworkReplayStreaming/Public/InMemoryNetworkReplayStreaming.h, строка 103 · prototype

```
void FInMemoryReplayStreamArchive::Seek(int64 InPos)
```

[Разбор связанной реализации](symbols-1496.md#sym-1495515)

<a id="sym-1495529"></a>

## FInMemoryReplayStreamArchive::AtEnd

Source/Runtime/NetworkReplayStreaming/InMemoryNetworkReplayStreaming/Public/InMemoryNetworkReplayStreaming.h, строка 104 · prototype

```
bool FInMemoryReplayStreamArchive::AtEnd()
```

[Разбор связанной реализации](symbols-1496.md#sym-1495516)

<a id="sym-1495530"></a>

## FInMemoryReplayStreamArchive::GetCurrentChunk

Source/Runtime/NetworkReplayStreaming/InMemoryNetworkReplayStreaming/Public/InMemoryNetworkReplayStreaming.h, строка 107 · prototype

```
FInMemoryReplay::FStreamChunk * FInMemoryReplayStreamArchive::GetCurrentChunk() const
```

[Разбор связанной реализации](symbols-1496.md#sym-1495517)

<a id="sym-1495531"></a>

## FInMemoryNetworkReplayStreamer::FInMemoryNetworkReplayStreamer

Source/Runtime/NetworkReplayStreaming/InMemoryNetworkReplayStreaming/Public/InMemoryNetworkReplayStreaming.h, строка 117 · function

```
FInMemoryNetworkReplayStreamer::FInMemoryNetworkReplayStreamer(FInMemoryNetworkReplayStreamingFactory * InFactory)
```

AST · строки 117–123

```
117 Инициализирует — : OwningFactory(InFactory), StreamerState(EReplayStreamerState::Idle), TimeBufferHintSeconds(-1.0f)
122 Вызывает check(OwningFactory != nullptr)
```

<a id="sym-1495532"></a>

## FInMemoryNetworkReplayStreamer::StartStreaming

Source/Runtime/NetworkReplayStreaming/InMemoryNetworkReplayStreaming/Public/InMemoryNetworkReplayStreaming.h, строка 126 · prototype

```
void FInMemoryNetworkReplayStreamer::StartStreaming(const FStartStreamingParameters & Params,const FStartStreamingCallback & Delegate)
```

[Разбор связанной реализации](symbols-1496.md#sym-1495470)

Комментарий исходника

```
INetworkReplayStreamer implementation
```

<a id="sym-1495533"></a>

## FInMemoryNetworkReplayStreamer::StopStreaming

Source/Runtime/NetworkReplayStreaming/InMemoryNetworkReplayStreaming/Public/InMemoryNetworkReplayStreaming.h, строка 127 · prototype

```
void FInMemoryNetworkReplayStreamer::StopStreaming()
```

[Разбор связанной реализации](symbols-1496.md#sym-1495471)

<a id="sym-1495534"></a>

## FInMemoryNetworkReplayStreamer::GetHeaderArchive

Source/Runtime/NetworkReplayStreaming/InMemoryNetworkReplayStreaming/Public/InMemoryNetworkReplayStreaming.h, строка 128 · prototype

```
FArchive * FInMemoryNetworkReplayStreamer::GetHeaderArchive()
```

[Разбор связанной реализации](symbols-1496.md#sym-1495472)

<a id="sym-1495535"></a>

## FInMemoryNetworkReplayStreamer::GetStreamingArchive

Source/Runtime/NetworkReplayStreaming/InMemoryNetworkReplayStreaming/Public/InMemoryNetworkReplayStreaming.h, строка 129 · prototype

```
FArchive * FInMemoryNetworkReplayStreamer::GetStreamingArchive()
```

[Разбор связанной реализации](symbols-1496.md#sym-1495473)

<a id="sym-1495536"></a>

## FInMemoryNetworkReplayStreamer::GetCheckpointArchive

Source/Runtime/NetworkReplayStreaming/InMemoryNetworkReplayStreaming/Public/InMemoryNetworkReplayStreaming.h, строка 130 · prototype

```
FArchive * FInMemoryNetworkReplayStreamer::GetCheckpointArchive()
```

[Разбор связанной реализации](symbols-1496.md#sym-1495501)

<a id="sym-1495537"></a>

## FInMemoryNetworkReplayStreamer::FlushCheckpoint

Source/Runtime/NetworkReplayStreaming/InMemoryNetworkReplayStreaming/Public/InMemoryNetworkReplayStreaming.h, строка 131 · prototype

```
void FInMemoryNetworkReplayStreamer::FlushCheckpoint(const uint32 TimeInMS)
```

[Разбор связанной реализации](symbols-1496.md#sym-1495502)

<a id="sym-1495538"></a>

## FInMemoryNetworkReplayStreamer::GotoCheckpointIndex

Source/Runtime/NetworkReplayStreaming/InMemoryNetworkReplayStreaming/Public/InMemoryNetworkReplayStreaming.h, строка 132 · prototype

```
void FInMemoryNetworkReplayStreamer::GotoCheckpointIndex(const int32 CheckpointIndex,const FGotoCallback & Delegate,EReplayCheckpointType CheckpointType)
```

[Разбор связанной реализации](symbols-1496.md#sym-1495503)

<a id="sym-1495539"></a>

## FInMemoryNetworkReplayStreamer::GotoTimeInMS

Source/Runtime/NetworkReplayStreaming/InMemoryNetworkReplayStreaming/Public/InMemoryNetworkReplayStreaming.h, строка 133 · prototype

```
void FInMemoryNetworkReplayStreamer::GotoTimeInMS(const uint32 TimeInMS,const FGotoCallback & Delegate,EReplayCheckpointType CheckpointType)
```

[Разбор связанной реализации](symbols-1496.md#sym-1495509)

<a id="sym-1495540"></a>

## FInMemoryNetworkReplayStreamer::UpdateTotalDemoTime

Source/Runtime/NetworkReplayStreaming/InMemoryNetworkReplayStreaming/Public/InMemoryNetworkReplayStreaming.h, строка 134 · prototype

```
void FInMemoryNetworkReplayStreamer::UpdateTotalDemoTime(uint32 TimeInMS)
```

[Разбор связанной реализации](symbols-1496.md#sym-1495474)

<a id="sym-1495541"></a>

## FInMemoryNetworkReplayStreamer::UpdatePlaybackTime

Source/Runtime/NetworkReplayStreaming/InMemoryNetworkReplayStreaming/Public/InMemoryNetworkReplayStreaming.h, строка 135 · function

```
void FInMemoryNetworkReplayStreamer::UpdatePlaybackTime(uint32 TimeInMS)
```

AST · строки 135–135

```
135 Пустое тело функции.
```

<a id="sym-1495542"></a>

## FInMemoryNetworkReplayStreamer::GetTotalDemoTime

Source/Runtime/NetworkReplayStreaming/InMemoryNetworkReplayStreaming/Public/InMemoryNetworkReplayStreaming.h, строка 136 · prototype

```
uint32 FInMemoryNetworkReplayStreamer::GetTotalDemoTime() const
```

[Разбор связанной реализации](symbols-1496.md#sym-1495475)

<a id="sym-1495543"></a>

## FInMemoryNetworkReplayStreamer::IsDataAvailable

Source/Runtime/NetworkReplayStreaming/InMemoryNetworkReplayStreaming/Public/InMemoryNetworkReplayStreaming.h, строка 137 · prototype

```
bool FInMemoryNetworkReplayStreamer::IsDataAvailable() const
```

[Разбор связанной реализации](symbols-1496.md#sym-1495476)

<a id="sym-1495544"></a>

## FInMemoryNetworkReplayStreamer::SetHighPriorityTimeRange

Source/Runtime/NetworkReplayStreaming/InMemoryNetworkReplayStreaming/Public/InMemoryNetworkReplayStreaming.h, строка 138 · function

```
void FInMemoryNetworkReplayStreamer::SetHighPriorityTimeRange(const uint32 StartTimeInMS,const uint32 EndTimeInMS)
```

AST · строки 138–138

```
138 Пустое тело функции.
```

<a id="sym-1495545"></a>

## FInMemoryNetworkReplayStreamer::IsDataAvailableForTimeRange

Source/Runtime/NetworkReplayStreaming/InMemoryNetworkReplayStreaming/Public/InMemoryNetworkReplayStreaming.h, строка 139 · function

```
bool FInMemoryNetworkReplayStreamer::IsDataAvailableForTimeRange(const uint32 StartTimeInMS,const uint32 EndTimeInMS)
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 139–139

```
139 Возвращает true
```

<a id="sym-1495546"></a>

## FInMemoryNetworkReplayStreamer::IsLoadingCheckpoint

Source/Runtime/NetworkReplayStreaming/InMemoryNetworkReplayStreaming/Public/InMemoryNetworkReplayStreaming.h, строка 140 · function

```
bool FInMemoryNetworkReplayStreamer::IsLoadingCheckpoint() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 140–140

```
140 Возвращает false
```

<a id="sym-1495547"></a>

## FInMemoryNetworkReplayStreamer::IsLive

Source/Runtime/NetworkReplayStreaming/InMemoryNetworkReplayStreaming/Public/InMemoryNetworkReplayStreaming.h, строка 141 · prototype

```
bool FInMemoryNetworkReplayStreamer::IsLive() const
```

[Разбор связанной реализации](symbols-1496.md#sym-1495477)

<a id="sym-1495548"></a>

## FInMemoryNetworkReplayStreamer::DeleteFinishedStream

Source/Runtime/NetworkReplayStreaming/InMemoryNetworkReplayStreaming/Public/InMemoryNetworkReplayStreaming.h, строка 142 · prototype

```
void FInMemoryNetworkReplayStreamer::DeleteFinishedStream(const FString & StreamName,const FDeleteFinishedStreamCallback & Delegate)
```

[Разбор связанной реализации](symbols-1496.md#sym-1495480)

<a id="sym-1495549"></a>

## FInMemoryNetworkReplayStreamer::DeleteFinishedStream

Source/Runtime/NetworkReplayStreaming/InMemoryNetworkReplayStreaming/Public/InMemoryNetworkReplayStreaming.h, строка 143 · prototype

```
void FInMemoryNetworkReplayStreamer::DeleteFinishedStream(const FString & StreamName,const int32 UserIndex,const FDeleteFinishedStreamCallback & Delegate)
```

[Разбор связанной реализации](symbols-1496.md#sym-1495479)

<a id="sym-1495550"></a>

## FInMemoryNetworkReplayStreamer::EnumerateStreams

Source/Runtime/NetworkReplayStreaming/InMemoryNetworkReplayStreaming/Public/InMemoryNetworkReplayStreaming.h, строка 144 · prototype

```
void FInMemoryNetworkReplayStreamer::EnumerateStreams(const FNetworkReplayVersion & ReplayVersion,const int32 UserIndex,const FString & MetaString,const TArray<FString> & ExtraParms,const FEnumerateStreamsCallback & Delegate)
```

[Разбор связанной реализации](symbols-1496.md#sym-1495482)

<a id="sym-1495551"></a>

## FInMemoryNetworkReplayStreamer::EnumerateRecentStreams

Source/Runtime/NetworkReplayStreaming/InMemoryNetworkReplayStreaming/Public/InMemoryNetworkReplayStreaming.h, строка 145 · prototype

```
void FInMemoryNetworkReplayStreamer::EnumerateRecentStreams(const FNetworkReplayVersion & ReplayVersion,const int32 UserIndex,const FEnumerateStreamsCallback & Delegate)
```

[Разбор связанной реализации](symbols-1496.md#sym-1495481)

<a id="sym-1495552"></a>

## FInMemoryNetworkReplayStreamer::AddUserToReplay

Source/Runtime/NetworkReplayStreaming/InMemoryNetworkReplayStreaming/Public/InMemoryNetworkReplayStreaming.h, строка 146 · prototype

```
void FInMemoryNetworkReplayStreamer::AddUserToReplay(const FString & UserString)
```

[Разбор связанной реализации](symbols-1496.md#sym-1495483)

<a id="sym-1495553"></a>

## FInMemoryNetworkReplayStreamer::AddEvent

Source/Runtime/NetworkReplayStreaming/InMemoryNetworkReplayStreaming/Public/InMemoryNetworkReplayStreaming.h, строка 147 · prototype

```
void FInMemoryNetworkReplayStreamer::AddEvent(const uint32 TimeInMS,const FString & Group,const FString & Meta,const TArray<uint8> & Data)
```

[Разбор связанной реализации](symbols-1496.md#sym-1495484)

<a id="sym-1495554"></a>

## FInMemoryNetworkReplayStreamer::AddOrUpdateEvent

Source/Runtime/NetworkReplayStreaming/InMemoryNetworkReplayStreaming/Public/InMemoryNetworkReplayStreaming.h, строка 148 · function

```
void FInMemoryNetworkReplayStreamer::AddOrUpdateEvent(const FString & Name,const uint32 TimeInMS,const FString & Group,const FString & Meta,const TArray<uint8> & Data)
```

AST · строки 148–148

```
148 Пустое тело функции.
```

<a id="sym-1495555"></a>

## FInMemoryNetworkReplayStreamer::EnumerateEvents

Source/Runtime/NetworkReplayStreaming/InMemoryNetworkReplayStreaming/Public/InMemoryNetworkReplayStreaming.h, строка 149 · prototype

```
void FInMemoryNetworkReplayStreamer::EnumerateEvents(const FString & Group,const FEnumerateEventsCallback & Delegate)
```

[Разбор связанной реализации](symbols-1496.md#sym-1495487)

<a id="sym-1495556"></a>

## FInMemoryNetworkReplayStreamer::EnumerateEvents

Source/Runtime/NetworkReplayStreaming/InMemoryNetworkReplayStreaming/Public/InMemoryNetworkReplayStreaming.h, строка 150 · prototype

```
void FInMemoryNetworkReplayStreamer::EnumerateEvents(const FString & ReplayName,const FString & Group,const FEnumerateEventsCallback & Delegate)
```

[Разбор связанной реализации](symbols-1496.md#sym-1495486)

<a id="sym-1495557"></a>

## FInMemoryNetworkReplayStreamer::EnumerateEvents

Source/Runtime/NetworkReplayStreaming/InMemoryNetworkReplayStreaming/Public/InMemoryNetworkReplayStreaming.h, строка 151 · prototype

```
void FInMemoryNetworkReplayStreamer::EnumerateEvents(const FString & ReplayName,const FString & Group,const int32 UserIndex,const FEnumerateEventsCallback & Delegate)
```

[Разбор связанной реализации](symbols-1496.md#sym-1495485)

<a id="sym-1495558"></a>

## FInMemoryNetworkReplayStreamer::RequestEventData

Source/Runtime/NetworkReplayStreaming/InMemoryNetworkReplayStreaming/Public/InMemoryNetworkReplayStreaming.h, строка 152 · prototype

```
void FInMemoryNetworkReplayStreamer::RequestEventData(const FString & EventID,const FRequestEventDataCallback & Delegate)
```

[Разбор связанной реализации](symbols-1496.md#sym-1495488)

<a id="sym-1495559"></a>

## FInMemoryNetworkReplayStreamer::RequestEventData

Source/Runtime/NetworkReplayStreaming/InMemoryNetworkReplayStreaming/Public/InMemoryNetworkReplayStreaming.h, строка 153 · prototype

```
void FInMemoryNetworkReplayStreamer::RequestEventData(const FString & ReplayName,const FString & EventID,const FRequestEventDataCallback & Delegate)
```

[Разбор связанной реализации](symbols-1496.md#sym-1495489)

<a id="sym-1495560"></a>

## FInMemoryNetworkReplayStreamer::RequestEventData

Source/Runtime/NetworkReplayStreaming/InMemoryNetworkReplayStreaming/Public/InMemoryNetworkReplayStreaming.h, строка 154 · prototype

```
void FInMemoryNetworkReplayStreamer::RequestEventData(const FString & ReplayName,const FString & EventId,const int32 UserIndex,const FRequestEventDataCallback & Delegate)
```

[Разбор связанной реализации](symbols-1496.md#sym-1495490)

<a id="sym-1495561"></a>

## FInMemoryNetworkReplayStreamer::RequestEventGroupData

Source/Runtime/NetworkReplayStreaming/InMemoryNetworkReplayStreaming/Public/InMemoryNetworkReplayStreaming.h, строка 155 · prototype

```
void FInMemoryNetworkReplayStreamer::RequestEventGroupData(const FString & Group,const FRequestEventGroupDataCallback & Delegate)
```

[Разбор связанной реализации](symbols-1496.md#sym-1495491)

<a id="sym-1495562"></a>

## FInMemoryNetworkReplayStreamer::RequestEventGroupData

Source/Runtime/NetworkReplayStreaming/InMemoryNetworkReplayStreaming/Public/InMemoryNetworkReplayStreaming.h, строка 156 · prototype

```
void FInMemoryNetworkReplayStreamer::RequestEventGroupData(const FString & ReplayName,const FString & Group,const FRequestEventGroupDataCallback & Delegate)
```

[Разбор связанной реализации](symbols-1496.md#sym-1495492)

<a id="sym-1495563"></a>

## FInMemoryNetworkReplayStreamer::RequestEventGroupData

Source/Runtime/NetworkReplayStreaming/InMemoryNetworkReplayStreaming/Public/InMemoryNetworkReplayStreaming.h, строка 157 · prototype

```
void FInMemoryNetworkReplayStreamer::RequestEventGroupData(const FString & ReplayName,const FString & Group,const int32 UserIndex,const FRequestEventGroupDataCallback & Delegate)
```

[Разбор связанной реализации](symbols-1496.md#sym-1495493)

<a id="sym-1495564"></a>

## FInMemoryNetworkReplayStreamer::SearchEvents

Source/Runtime/NetworkReplayStreaming/InMemoryNetworkReplayStreaming/Public/InMemoryNetworkReplayStreaming.h, строка 158 · prototype

```
void FInMemoryNetworkReplayStreamer::SearchEvents(const FString & EventGroup,const FSearchEventsCallback & Delegate)
```

[Разбор связанной реализации](symbols-1496.md#sym-1495494)

<a id="sym-1495565"></a>

## FInMemoryNetworkReplayStreamer::KeepReplay

Source/Runtime/NetworkReplayStreaming/InMemoryNetworkReplayStreaming/Public/InMemoryNetworkReplayStreaming.h, строка 159 · prototype

```
void FInMemoryNetworkReplayStreamer::KeepReplay(const FString & ReplayName,const bool bKeep,const int32 UserIndex,const FKeepReplayCallback & Delegate)
```

[Разбор связанной реализации](symbols-1496.md#sym-1495495)

<a id="sym-1495566"></a>

## FInMemoryNetworkReplayStreamer::KeepReplay

Source/Runtime/NetworkReplayStreaming/InMemoryNetworkReplayStreaming/Public/InMemoryNetworkReplayStreaming.h, строка 160 · prototype

```
void FInMemoryNetworkReplayStreamer::KeepReplay(const FString & ReplayName,const bool bKeep,const FKeepReplayCallback & Delegate)
```

[Разбор связанной реализации](symbols-1496.md#sym-1495496)

<a id="sym-1495567"></a>

## FInMemoryNetworkReplayStreamer::RenameReplayFriendlyName

Source/Runtime/NetworkReplayStreaming/InMemoryNetworkReplayStreaming/Public/InMemoryNetworkReplayStreaming.h, строка 161 · prototype

```
void FInMemoryNetworkReplayStreamer::RenameReplayFriendlyName(const FString & ReplayName,const FString & NewFriendlyName,const FRenameReplayCallback & Delegate)
```

[Разбор связанной реализации](symbols-1496.md#sym-1495498)

<a id="sym-1495568"></a>

## FInMemoryNetworkReplayStreamer::RenameReplayFriendlyName

Source/Runtime/NetworkReplayStreaming/InMemoryNetworkReplayStreaming/Public/InMemoryNetworkReplayStreaming.h, строка 162 · prototype

```
void FInMemoryNetworkReplayStreamer::RenameReplayFriendlyName(const FString & ReplayName,const FString & NewFriendlyName,const int32 UserIndex,const FRenameReplayCallback & Delegate)
```

[Разбор связанной реализации](symbols-1496.md#sym-1495497)

<a id="sym-1495569"></a>

## FInMemoryNetworkReplayStreamer::RenameReplay

Source/Runtime/NetworkReplayStreaming/InMemoryNetworkReplayStreaming/Public/InMemoryNetworkReplayStreaming.h, строка 163 · prototype

```
void FInMemoryNetworkReplayStreamer::RenameReplay(const FString & ReplayName,const FString & NewName,const FRenameReplayCallback & Delegate)
```

[Разбор связанной реализации](symbols-1496.md#sym-1495500)

<a id="sym-1495570"></a>

## FInMemoryNetworkReplayStreamer::RenameReplay

Source/Runtime/NetworkReplayStreaming/InMemoryNetworkReplayStreaming/Public/InMemoryNetworkReplayStreaming.h, строка 164 · prototype

```
void FInMemoryNetworkReplayStreamer::RenameReplay(const FString & ReplayName,const FString & NewName,const int32 UserIndex,const FRenameReplayCallback & Delegate)
```

[Разбор связанной реализации](symbols-1496.md#sym-1495499)

<a id="sym-1495571"></a>

## FInMemoryNetworkReplayStreamer::GetReplayID

Source/Runtime/NetworkReplayStreaming/InMemoryNetworkReplayStreaming/Public/InMemoryNetworkReplayStreaming.h, строка 165 · function

```
FString FInMemoryNetworkReplayStreamer::GetReplayID() const
```

AST · строки 165–165

```
165 Возвращает CurrentStreamName
```

<a id="sym-1495572"></a>

## FInMemoryNetworkReplayStreamer::GetReplayStreamerState

Source/Runtime/NetworkReplayStreaming/InMemoryNetworkReplayStreaming/Public/InMemoryNetworkReplayStreaming.h, строка 166 · function

```
EReplayStreamerState FInMemoryNetworkReplayStreamer::GetReplayStreamerState() const
```

AST · строки 166–166

```
166 Возвращает StreamerState
```

<a id="sym-1495573"></a>

## FInMemoryNetworkReplayStreamer::SetTimeBufferHintSeconds

Source/Runtime/NetworkReplayStreaming/InMemoryNetworkReplayStreaming/Public/InMemoryNetworkReplayStreaming.h, строка 167 · function

```
void FInMemoryNetworkReplayStreamer::SetTimeBufferHintSeconds(const float InTimeBufferHintSeconds)
```

Выполняет присваивание TimeBufferHintSeconds из InTimeBufferHintSeconds. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 167–167

```
167 Записывает в TimeBufferHintSeconds значение InTimeBufferHintSeconds
```

<a id="sym-1495574"></a>

## FInMemoryNetworkReplayStreamer::RefreshHeader

Source/Runtime/NetworkReplayStreaming/InMemoryNetworkReplayStreaming/Public/InMemoryNetworkReplayStreaming.h, строка 168 · function

```
void FInMemoryNetworkReplayStreamer::RefreshHeader()
```

Границы Ctags · строки 168–168

```
168 Пустое тело функции.
```

<a id="sym-1495575"></a>

## FInMemoryNetworkReplayStreamer::DownloadHeader

Source/Runtime/NetworkReplayStreaming/InMemoryNetworkReplayStreaming/Public/InMemoryNetworkReplayStreaming.h, строка 169 · function

```
void FInMemoryNetworkReplayStreamer::DownloadHeader(const FDownloadHeaderCallback & Delegate)
```

AST · строки 169–174

```
171 Объявляет — FDownloadHeaderResult Result;
172 Записывает в Result.Result значение EStreamingOperationResult::Success
173 Вызывает Delegate.Execute(Result)
```

<a id="sym-1495576"></a>

## FInMemoryNetworkReplayStreamer::Tick

Source/Runtime/NetworkReplayStreaming/InMemoryNetworkReplayStreaming/Public/InMemoryNetworkReplayStreaming.h, строка 176 · prototype

```
void FInMemoryNetworkReplayStreamer::Tick(float DeltaSeconds)
```

[Разбор связанной реализации](symbols-1496.md#sym-1495510)

Комментарий исходника

```
FTickableObjectBase implementation
```

<a id="sym-1495577"></a>

## FInMemoryNetworkReplayStreamer::GetTickableTickType

Source/Runtime/NetworkReplayStreaming/InMemoryNetworkReplayStreaming/Public/InMemoryNetworkReplayStreaming.h, строка 177 · function

```
ETickableTickType FInMemoryNetworkReplayStreamer::GetTickableTickType() const
```

AST · строки 177–177

```
177 Возвращает ETickableTickType::Always
```

<a id="sym-1495578"></a>

## FInMemoryNetworkReplayStreamer::GetStatId

Source/Runtime/NetworkReplayStreaming/InMemoryNetworkReplayStreaming/Public/InMemoryNetworkReplayStreaming.h, строка 178 · prototype

```
TStatId FInMemoryNetworkReplayStreamer::GetStatId() const
```

[Разбор связанной реализации](symbols-1496.md#sym-1495511)

<a id="sym-1495579"></a>

## FInMemoryNetworkReplayStreamer::IsTickableWhenPaused

Source/Runtime/NetworkReplayStreaming/InMemoryNetworkReplayStreaming/Public/InMemoryNetworkReplayStreaming.h, строка 181 · function

```
bool FInMemoryNetworkReplayStreamer::IsTickableWhenPaused() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 181–181

```
181 Возвращает true
```

<a id="sym-1495580"></a>

## FInMemoryNetworkReplayStreamer::GetMaxFriendlyNameSize

Source/Runtime/NetworkReplayStreaming/InMemoryNetworkReplayStreaming/Public/InMemoryNetworkReplayStreaming.h, строка 183 · function

```
uint32 FInMemoryNetworkReplayStreamer::GetMaxFriendlyNameSize() const
```

AST · строки 183–183

```
183 Возвращает 0
```

<a id="sym-1495581"></a>

## FInMemoryNetworkReplayStreamer::SetDemoPath

Source/Runtime/NetworkReplayStreaming/InMemoryNetworkReplayStreaming/Public/InMemoryNetworkReplayStreaming.h, строка 185 · function

```
EStreamingOperationResult FInMemoryNetworkReplayStreamer::SetDemoPath(const FString & DemoPath)
```

AST · строки 185–188

```
187 Возвращает EStreamingOperationResult::Unsupported
```

<a id="sym-1495582"></a>

## FInMemoryNetworkReplayStreamer::GetDemoPath

Source/Runtime/NetworkReplayStreaming/InMemoryNetworkReplayStreaming/Public/InMemoryNetworkReplayStreaming.h, строка 190 · function

```
EStreamingOperationResult FInMemoryNetworkReplayStreamer::GetDemoPath(FString & DemoPath) const
```

AST · строки 190–193

```
192 Возвращает EStreamingOperationResult::Unsupported
```

<a id="sym-1495583"></a>

## FInMemoryNetworkReplayStreamer::IsCheckpointTypeSupported

Source/Runtime/NetworkReplayStreaming/InMemoryNetworkReplayStreaming/Public/InMemoryNetworkReplayStreaming.h, строка 195 · function

```
bool FInMemoryNetworkReplayStreamer::IsCheckpointTypeSupported(EReplayCheckpointType CheckpointType) const
```

AST · строки 195–195

```
195 Возвращает (CheckpointType == EReplayCheckpointType::Full)
```

<a id="sym-1495584"></a>

## FInMemoryNetworkReplayStreamer::IsNamedStreamLive

Source/Runtime/NetworkReplayStreaming/InMemoryNetworkReplayStreaming/Public/InMemoryNetworkReplayStreaming.h, строка 198 · prototype

```
bool FInMemoryNetworkReplayStreamer::IsNamedStreamLive(const FString & StreamName) const
```

[Разбор связанной реализации](symbols-1496.md#sym-1495478)

<a id="sym-1495585"></a>

## FInMemoryNetworkReplayStreamer::GotoCheckpointIndexInternal

Source/Runtime/NetworkReplayStreaming/InMemoryNetworkReplayStreaming/Public/InMemoryNetworkReplayStreaming.h, строка 201 · prototype

```
void FInMemoryNetworkReplayStreamer::GotoCheckpointIndexInternal(int32 CheckpointIndex,const FGotoCallback & Delegate,int32 TimeInMS)
```

[Разбор связанной реализации](symbols-1496.md#sym-1495504)

Комментарий исходника

```
Handles the details of loading a checkpoint
```

<a id="sym-1495586"></a>

## FInMemoryNetworkReplayStreamer::GetCurrentReplay

Source/Runtime/NetworkReplayStreaming/InMemoryNetworkReplayStreaming/Public/InMemoryNetworkReplayStreaming.h, строка 207 · prototype

```
FInMemoryReplay * FInMemoryNetworkReplayStreamer::GetCurrentReplay()
```

[Разбор связанной реализации](symbols-1496.md#sym-1495505)

Комментарий исходника

```
Returns a pointer to the currently active (recording or playback) replay in the owning factory's map.
May return null if if the streamer state is idle.
```

<a id="sym-1495587"></a>

## FInMemoryNetworkReplayStreamer::GetCurrentReplay

Source/Runtime/NetworkReplayStreaming/InMemoryNetworkReplayStreaming/Public/InMemoryNetworkReplayStreaming.h, строка 213 · prototype

```
FInMemoryReplay * FInMemoryNetworkReplayStreamer::GetCurrentReplay() const
```

[Разбор связанной реализации](symbols-1496.md#sym-1495506)

Комментарий исходника

```
Returns a pointer to the currently active (recording or playback) replay in the owning factory's map.
May return null if if the streamer state is idle.
```

<a id="sym-1495588"></a>

## FInMemoryNetworkReplayStreamer::GetCurrentReplayChecked

Source/Runtime/NetworkReplayStreaming/InMemoryNetworkReplayStreaming/Public/InMemoryNetworkReplayStreaming.h, строка 219 · prototype

```
FInMemoryReplay * FInMemoryNetworkReplayStreamer::GetCurrentReplayChecked()
```

[Разбор связанной реализации](symbols-1496.md#sym-1495507)

Комментарий исходника

```
Returns a pointer to the currently active (recording or playback) replay in the owning factory's map.
Asserts if the returned replay pointer would be null.
```

<a id="sym-1495589"></a>

## FInMemoryNetworkReplayStreamer::GetCurrentReplayChecked

Source/Runtime/NetworkReplayStreaming/InMemoryNetworkReplayStreaming/Public/InMemoryNetworkReplayStreaming.h, строка 225 · prototype

```
FInMemoryReplay * FInMemoryNetworkReplayStreamer::GetCurrentReplayChecked() const
```

[Разбор связанной реализации](symbols-1496.md#sym-1495508)

Комментарий исходника

```
Returns a pointer to the currently active (recording or playback) replay in the owning factory's map.
Asserts if the returned replay pointer would be null.
```

<a id="sym-1495590"></a>

## FInMemoryNetworkReplayStreamingFactory::CreateReplayStreamer

Source/Runtime/NetworkReplayStreaming/InMemoryNetworkReplayStreaming/Public/InMemoryNetworkReplayStreaming.h, строка 261 · prototype

```
TSharedPtr<INetworkReplayStreamer> FInMemoryNetworkReplayStreamingFactory::CreateReplayStreamer()
```

Реализация для этой записи пока не установлена.

<a id="sym-1495591"></a>

## DEFINE_LOG_CATEGORY_STATIC

Source/Runtime/NetworkReplayStreaming/LocalFileNetworkReplayStreaming/Private/LocalFileNetworkReplayStreaming.cpp, строка 23 · prototype

```
DEFINE_LOG_CATEGORY_STATIC(LogLocalFileReplay,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-424)

<a id="sym-1495592"></a>

## FLocalFileNetworkReplayStreamer::FLocalFileSerializationInfo::FLocalFileSerializationInfo

Source/Runtime/NetworkReplayStreaming/LocalFileNetworkReplayStreaming/Private/LocalFileNetworkReplayStreaming.cpp, строка 95 · function

```
FLocalFileNetworkReplayStreamer::FLocalFileSerializationInfo::FLocalFileSerializationInfo()
```

Границы Ctags · строки 95–99

```
98 Вызывает FileCustomVersions.SetVersion(FLocalFileReplayCustomVersion::Guid, FLocalFileReplayCustomVersion::LatestVersion, TEXT("LocalFileReplay"))
```

<a id="sym-1495593"></a>

## FLocalFileNetworkReplayStreamer::FLocalFileSerializationInfo::GetLocalFileReplayVersion

Source/Runtime/NetworkReplayStreaming/LocalFileNetworkReplayStreaming/Private/LocalFileNetworkReplayStreaming.cpp, строка 101 · function

```
FLocalFileReplayCustomVersion::Type FLocalFileNetworkReplayStreamer::FLocalFileSerializationInfo::GetLocalFileReplayVersion() const
```

Границы Ctags с фрагментами · строки 101–111

```
103 Если (const FCustomVersion* CustomVer = FileCustomVersions.GetVersion(FLocalFileReplayCustomVersion::Guid))
105   Возвращает (FLocalFileReplayCustomVersion::Type)CustomVer->Version
108 Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS return (FLocalFileReplayCustomVersion::Type)
109 Операция — FileVersion
110 Операция — PRAGMA_ENABLE_DEPRECATION_WARNINGS
```

<a id="sym-1495594"></a>

## FLocalFileEventInfo::CountBytes

Source/Runtime/NetworkReplayStreaming/LocalFileNetworkReplayStreaming/Private/LocalFileNetworkReplayStreaming.cpp, строка 113 · function

```
void FLocalFileEventInfo::CountBytes(FArchive & Ar) const
```

AST · строки 113–118

```
115 Вызывает Id.CountBytes(Ar)
116 Вызывает Group.CountBytes(Ar)
117 Вызывает Metadata.CountBytes(Ar)
```

<a id="sym-1495595"></a>

## FLocalFileReplayInfo::CountBytes

Source/Runtime/NetworkReplayStreaming/LocalFileNetworkReplayStreaming/Private/LocalFileNetworkReplayStreaming.cpp, строка 120 · function

```
void FLocalFileReplayInfo::CountBytes(FArchive & Ar) const
```

AST · строки 120–139

```
122 Вызывает FriendlyName.CountBytes(Ar)
123 Вызывает EncryptionKey.CountBytes(Ar)
125 Вызывает Chunks.CountBytes(Ar)
126 Вызывает DataChunks.CountBytes(Ar)
128 Вызывает Checkpoints.CountBytes(Ar)
129 Перебор — for (const FLocalFileEventInfo& Info : Checkpoints)
131   Вызывает Info.CountBytes(Ar)
134 Вызывает Events.CountBytes(Ar)
135 Перебор — for (const FLocalFileEventInfo& Info : Events)
137   Вызывает Info.CountBytes(Ar)
```

<a id="sym-1495596"></a>

## FLocalFileStreamFArchive::Serialize

Source/Runtime/NetworkReplayStreaming/LocalFileNetworkReplayStreaming/Private/LocalFileNetworkReplayStreaming.cpp, строка 141 · function

```
void FLocalFileStreamFArchive::Serialize(void * V,int64 Length)
```

AST с фрагментами · строки 141–174

```
143 Если (IsLoading())
145   Если ((Length < 0) || (ArchivePos + Length) > Buffer.Num())
147     Вызывает UE_LOG(LogLocalFileReplay, Error, TEXT("FLocalFileStreamFArchive::Serialize: Attempted to serialize past end of archive: Position = %" INT64_FMT ", Size=%i, Requested = %" INT64_FMT), ArchivePos, Buffer.Num(), Length)
148     Вызывает SetError()
149     Завершает вызов без значения
152   Вызывает FMemory::Memcpy(V, Buffer.GetData() + ArchivePos, Length)
154   Обновляет ArchivePos операцией += с Length
156 Иначе
158   Вызывает check(ArchivePos <= Buffer.Num())
160   Объявляет — const int32 SpaceNeeded = IntCastChecked<int32>(Length - (Buffer.Num() - ArchivePos));
161   Если (SpaceNeeded > 0)
163     Вызывает Buffer.AddUninitialized(SpaceNeeded)
166   Вызывает FMemory::Memcpy(Buffer.GetData() + ArchivePos, V, Length)
168   Обновляет ArchivePos операцией += с Length
171 Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS Pos = static_cast<int32>(ArchivePos);
173 Операция — PRAGMA_ENABLE_DEPRECATION_WARNINGS
```

<a id="sym-1495597"></a>

## FLocalFileStreamFArchive::Tell

Source/Runtime/NetworkReplayStreaming/LocalFileNetworkReplayStreaming/Private/LocalFileNetworkReplayStreaming.cpp, строка 176 · function

```
int64 FLocalFileStreamFArchive::Tell() const
```

AST · строки 176–179

```
178 Возвращает ArchivePos
```

<a id="sym-1495598"></a>

## FLocalFileStreamFArchive::Tell

Source/Runtime/NetworkReplayStreaming/LocalFileNetworkReplayStreaming/Private/LocalFileNetworkReplayStreaming.cpp, строка 181 · function

```
int64 FLocalFileStreamFArchive::Tell()
```

AST · строки 181–184

```
183 Возвращает ArchivePos
```

<a id="sym-1495599"></a>

## FLocalFileStreamFArchive::TotalSize

Source/Runtime/NetworkReplayStreaming/LocalFileNetworkReplayStreaming/Private/LocalFileNetworkReplayStreaming.cpp, строка 187 · function

```
int64 FLocalFileStreamFArchive::TotalSize() const
```

Возвращает результат Buffer.Num без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 187–190

```
189 Возвращает Buffer.Num()
```

<a id="sym-1495600"></a>

## FLocalFileStreamFArchive::TotalSize

Source/Runtime/NetworkReplayStreaming/LocalFileNetworkReplayStreaming/Private/LocalFileNetworkReplayStreaming.cpp, строка 192 · function

```
int64 FLocalFileStreamFArchive::TotalSize()
```

Возвращает результат Buffer.Num без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 192–195

```
194 Возвращает Buffer.Num()
```

<a id="sym-1495601"></a>

## FLocalFileStreamFArchive::Seek

Source/Runtime/NetworkReplayStreaming/LocalFileNetworkReplayStreaming/Private/LocalFileNetworkReplayStreaming.cpp, строка 197 · function

```
void FLocalFileStreamFArchive::Seek(int64 InPos)
```

AST · строки 197–202

```
199 Вызывает check(InPos <= Buffer.Num())
201 Записывает в ArchivePos значение InPos
```

<a id="sym-1495602"></a>

## FLocalFileStreamFArchive::AtEnd

Source/Runtime/NetworkReplayStreaming/LocalFileNetworkReplayStreaming/Private/LocalFileNetworkReplayStreaming.cpp, строка 204 · function

```
bool FLocalFileStreamFArchive::AtEnd()
```

AST · строки 204–207

```
206 Возвращает ArchivePos >= Buffer.Num() && bAtEndOfReplay
```

<a id="sym-1495603"></a>

## FLocalFileNetworkReplayStreamer::FLocalFileNetworkReplayStreamer

Source/Runtime/NetworkReplayStreaming/LocalFileNetworkReplayStreaming/Private/LocalFileNetworkReplayStreaming.cpp, строка 209 · function

```
FLocalFileNetworkReplayStreamer::FLocalFileNetworkReplayStreamer()
```

AST · строки 209–222

```
210 Инициализирует — : StreamTimeRange(0, 0) , StreamDataOffset(0) , StreamChunkIndex(0) , LastChunkTime(0) , LastRefreshTime(0) , bStopStreamingCalled(false) , HighPriorityEndTime(0) , LastGotoTimeInMS(-1) , StreamerState(EReplayStreamerState::Idle) , DemoSavePath(GetDefaultDemoSavePath()) , bCacheFileReadsInMemory(false)
221 Пустое тело функции.
```

<a id="sym-1495604"></a>

## FLocalFileNetworkReplayStreamer::FLocalFileNetworkReplayStreamer

Source/Runtime/NetworkReplayStreaming/LocalFileNetworkReplayStreaming/Private/LocalFileNetworkReplayStreaming.cpp, строка 224 · function

```
FLocalFileNetworkReplayStreamer::FLocalFileNetworkReplayStreamer(const FString & InDemoSavePath)
```

AST · строки 224–237

```
225 Инициализирует — : StreamTimeRange(0, 0) , StreamDataOffset(0) , StreamChunkIndex(0) , LastChunkTime(0) , LastRefreshTime(0) , bStopStreamingCalled(false) , HighPriorityEndTime(0) , LastGotoTimeInMS(-1) , StreamerState(EReplayStreamerState::Idle) , DemoSavePath(InDemoSavePath.EndsWith(TEXT("/")) ? InDemoSavePath : InDemoSavePath + FString("/")) , bCacheFileReadsInMemory(false)
236 Пустое тело функции.
```

<a id="sym-1495605"></a>

## FLocalFileNetworkReplayStreamer::~FLocalFileNetworkReplayStreamer

Source/Runtime/NetworkReplayStreaming/LocalFileNetworkReplayStreaming/Private/LocalFileNetworkReplayStreaming.cpp, строка 239 · function

```
FLocalFileNetworkReplayStreamer::~FLocalFileNetworkReplayStreamer()
```

AST · строки 239–242

```
240 Пустое тело функции.
```

<a id="sym-1495606"></a>

## FLocalFileNetworkReplayStreamer::ReadReplayInfo

Source/Runtime/NetworkReplayStreaming/LocalFileNetworkReplayStreaming/Private/LocalFileNetworkReplayStreaming.cpp, строка 244 · function

```
bool FLocalFileNetworkReplayStreamer::ReadReplayInfo(const FString & StreamName,FLocalFileReplayInfo & Info,EReadReplayInfoFlags Flags) const
```

AST · строки 244–255

```
246 Вызывает SCOPE_CYCLE_COUNTER(STAT_LocalReplay_ReadReplayInfo)
248 Объявляет — TSharedPtr<FArchive> LocalFileReader = CreateLocalFileReader(GetDemoFullFilename(StreamName));
249 Если (LocalFileReader.IsValid())
251   Возвращает ReadReplayInfo(*LocalFileReader.Get(), Info, Flags)
254 Возвращает false
```

<a id="sym-1495607"></a>

## FLocalFileNetworkReplayStreamer::ReadReplayInfo

Source/Runtime/NetworkReplayStreaming/LocalFileNetworkReplayStreaming/Private/LocalFileNetworkReplayStreaming.cpp, строка 257 · function

```
bool FLocalFileNetworkReplayStreamer::ReadReplayInfo(FArchive & Archive,FLocalFileReplayInfo & Info,EReadReplayInfoFlags Flags) const
```

AST · строки 257–261

```
259 Объявляет — FLocalFileSerializationInfo DefaultSerializationInfo;
260 Возвращает ReadReplayInfo(Archive, Info, DefaultSerializationInfo, Flags)
```

<a id="sym-1495608"></a>

## FLocalFileNetworkReplayStreamer::ReadReplayInfo

Source/Runtime/NetworkReplayStreaming/LocalFileNetworkReplayStreaming/Private/LocalFileNetworkReplayStreaming.cpp, строка 263 · function

```
bool FLocalFileNetworkReplayStreamer::ReadReplayInfo(FArchive & Archive,FLocalFileReplayInfo & Info,FLocalFileSerializationInfo & SerializationInfo,EReadReplayInfoFlags Flags) const
```

AST с фрагментами · строки 263–644

```
266 Записывает в Info значение FLocalFileReplayInfo()
268 Если (Archive.TotalSize() != 0)
270   Объявляет — uint32 MagicNumber;
271   Операция — Archive << MagicNumber
273   Объявляет — uint32 DoNotUse_FileVersion;
274   Операция — Archive << DoNotUse_FileVersion
276   Если (MagicNumber == FLocalFileNetworkReplayStreamer::FileMagic)
278     Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS FCustomVersionContainer FileCustomVersions;
281     Если (DoNotUse_FileVersion >= FLocalFileReplayCustomVersion::CustomVersions)
283       Вызывает FileCustomVersions.Serialize(Archive)
285       Объявляет — TArray<FCustomVersionDifference> VersionDiffs = FCurrentCustomVersions::Compare(FileCustomVersions.GetAllVersions(), TEXT("LocalFileReplay"));
286       Перебор — for (const FCustomVersionDifference& Diff : VersionDiffs)
288         Если (Diff.Type == ECustomVersionDifference::Missing)
290           Вызывает UE_LOGF(LogLocalFileReplay, Error, "Replay was saved with a custom version that is not present. Tag %ls Version %d", *Diff.Version->Key.ToString(), Diff.Version->Version)
291           Вызывает Archive.SetError()
292           Возвращает false
294         Иначе
294           Если (Diff.Type == ECustomVersionDifference::Invalid)
296             Вызывает UE_LOGF(LogLocalFileReplay, Error, "Replay was saved with an invalid custom version. Tag %ls Version %d", *Diff.Version->Key.ToString(), Diff.Version->Version)
297             Вызывает Archive.SetError()
298             Возвращает false
300           Иначе
300             Если (Diff.Type == ECustomVersionDifference::Newer)
302               Объявляет — const FCustomVersion MaxExpectedVersion = FCurrentCustomVersions::Get(Diff.Version->Key).GetValue();
304               Вызывает UE_LOGF(LogLocalFileReplay, Error, "Replay was saved with a newer custom version than the current. Tag %ls Name '%ls' ReplayVersion %d  MaxExpected %d", *Diff.Version->Key.ToString(), *MaxExpectedVersion.GetFriendlyName().ToString(), Diff.Version->Version, MaxExpectedVersion.Version)
306               Вызывает Archive.SetError()
307               Возвращает false
311       Вызывает Archive.SetCustomVersions(FileCustomVersions)
313     Иначе
315       Вызывает Archive.SetCustomVersion(FLocalFileReplayCustomVersion::Guid, DoNotUse_FileVersion, TEXT("LocalFileReplay"))
316       Вызывает FileCustomVersions.SetVersion(FLocalFileReplayCustomVersion::Guid, DoNotUse_FileVersion, TEXT("LocalFileReplay"))
319     Записывает в SerializationInfo.FileVersion значение DoNotUse_FileVersion
320     Записывает в SerializationInfo.FileCustomVersions значение FileCustomVersions
321     Объявляет — PRAGMA_ENABLE_DEPRECATION_WARNINGS // read summary info Archive << Info.LengthInMS;
325     Операция — Archive << Info.NetworkVersion
326     Операция — Archive << Info.Changelist
328     Объявляет — FString FriendlyName;
330     Объявляет — TGuardValue<int64> MaxSerialize(Archive.ArMaxSerializeSize, UE::Net::LocalFileReplay::CVarMaxFriendlySerializeBytes.GetValueOnAnyThread());
331     Операция — Archive << FriendlyName
334     Если (Archive.IsError())
336       Вызывает UE_LOGF(LogLocalFileReplay, Error, "ReadReplayInfo: Failed to serialize replay friendly name.")
337       Возвращает false
340     Записывает в SerializationInfo.FileFriendlyName значение FriendlyName
342     Если (SerializationInfo.GetLocalFileReplayVersion() >= FLocalFileReplayCustomVersion::FixedSizeFriendlyName)
345       Записывает в Info.FriendlyName значение FriendlyName.TrimEnd()
347     Иначе
351       Вызывает UE_LOGF(LogLocalFileReplay, Warning, "ReadReplayInfo - Loading an old replay, friendly name length **must not** be changed.")
354     Объявляет — uint32 IsLive;
355     Операция — Archive << IsLive
357     Записывает в Info.bIsLive значение (IsLive != 0)
359     Если (SerializationInfo.GetLocalFileReplayVersion() >= FLocalFileReplayCustomVersion::RecordingTimestamp)
361       Операция — Archive << Info.Timestamp
364     Если (SerializationInfo.GetLocalFileReplayVersion() >= FLocalFileReplayCustomVersion::CompressionSupport)
366       Объявляет — uint32 Compressed;
367       Операция — Archive << Compressed
369       Записывает в Info.bCompressed значение (Compressed != 0)
372     Если (SerializationInfo.GetLocalFileReplayVersion() >= FLocalFileReplayCustomVersion::EncryptionSupport)
374       Объявляет — uint32 Encrypted;
375       Операция — Archive << Encrypted
377       Записывает в Info.bEncrypted значение (Encrypted != 0)
379       Объявляет — const int64 KeyPos = Archive.Tell();
381       Объявляет — int32 KeySize;
382       Операция — Archive << KeySize
384       Если (KeySize >= 0 && KeySize <= UE::Net::LocalFileReplay::MaxEncryptionKeySizeBytes)
386         Вызывает Archive.Seek(KeyPos)
388         Операция — Archive << Info.EncryptionKey
390       Иначе
392         Вызывает UE_LOGF(LogLocalFileReplay, Error, "ReadReplayInfo: Serialized an invalid encryption key size: %d", KeySize)
393         Вызывает Archive.SetError()
394         Возвращает false
398     Если (!Info.bIsLive && Info.bEncrypted && (Info.EncryptionKey.Num() == 0))
400       Вызывает UE_LOGF(LogLocalFileReplay, Error, "ReadReplayInfo: Completed replay is marked encrypted but has no key!")
401       Вызывает Archive.SetError()
402       Возвращает false
405     Объявляет — int64 TotalSize = Archive.TotalSize();
408     Цикл с условием — while (!Archive.AtEnd())
410       Объявляет — int64 TypeOffset = Archive.Tell();
412       Объявляет — ELocalFileChunkType ChunkType;
413       Операция — Archive << ChunkType
415       Объявляет — int32 Idx = Info.Chunks.AddDefaulted();
416       Объявляет — FLocalFileChunkInfo& Chunk = Info.Chunks[Idx];
417       Записывает в Chunk.ChunkType значение ChunkType
419       Операция — Archive << Chunk.SizeInBytes
421       Записывает в Chunk.TypeOffset значение TypeOffset
422       Записывает в Chunk.DataOffset значение Archive.Tell()
424       Если ((Chunk.SizeInBytes < 0) || ((Chunk.DataOffset + Chunk.SizeInBytes) > TotalSize))
426         Вызывает UE_LOGF(LogLocalFileReplay, Error, "ReadReplayInfo: Invalid chunk size: %d", Chunk.SizeInBytes)
427         Вызывает Archive.SetError()
428         Возвращает false
431       Выбор ветви — switch(ChunkType)
433         Ветка ELocalFileChunkType::Header
435           Если (Info.HeaderChunkIndex == INDEX_NONE)
437             Записывает в Info.HeaderChunkIndex значение Idx
439           Иначе
441             Вызывает UE_LOGF(LogLocalFileReplay, Error, "ReadReplayInfo: Found multiple header chunks")
442             Вызывает Archive.SetError()
443             Возвращает false
446           Выходит из ближайшего цикла или switch — break;
447         Ветка ELocalFileChunkType::Checkpoint
449           Объявляет — int32 CheckpointIdx = Info.Checkpoints.AddDefaulted();
450           Объявляет — FLocalFileEventInfo& Checkpoint = Info.Checkpoints[CheckpointIdx];
452           Записывает в Checkpoint.ChunkIndex значение Idx
454           Операция — Archive << Checkpoint.Id
455           Операция — Archive << Checkpoint.Group
456           Операция — Archive << Checkpoint.Metadata
457           Операция — Archive << Checkpoint.Time1
458           Операция — Archive << Checkpoint.Time2
460           Операция — Archive << Checkpoint.SizeInBytes
462           Записывает в Checkpoint.EventDataOffset значение Archive.Tell()
464           Если ((Checkpoint.SizeInBytes < 0) || ((Checkpoint.EventDataOffset + Checkpoint.SizeInBytes) > TotalSize))
466             Вызывает UE_LOGF(LogLocalFileReplay, Error, "ReadReplayInfo: Invalid checkpoint disk size: %d", Checkpoint.SizeInBytes)
467             Вызывает Archive.SetError()
468             Возвращает false
471           Выходит из ближайшего цикла или switch — break;
472         Ветка ELocalFileChunkType::ReplayData
474           Объявляет — int32 DataIdx = Info.DataChunks.AddDefaulted();
475           Объявляет — FLocalFileReplayDataInfo& DataChunk = Info.DataChunks[DataIdx];
476           Записывает в DataChunk.ChunkIndex значение Idx
477           Записывает в DataChunk.StreamOffset значение Info.TotalDataSizeInBytes
479           Если (SerializationInfo.GetLocalFileReplayVersion() >= FLocalFileReplayCustomVersion::StreamChunkTimes)
481             Операция — Archive << DataChunk.Time1
482             Операция — Archive << DataChunk.Time2
483             Операция — Archive << DataChunk.SizeInBytes
485           Иначе
487             Записывает в DataChunk.SizeInBytes значение Chunk.SizeInBytes
490           Если (SerializationInfo.GetLocalFileReplayVersion() < FLocalFileReplayCustomVersion::EncryptionSupport)
492             Записывает в DataChunk.ReplayDataOffset значение Archive.Tell()
494             Если (Info.bCompressed)
496               Записывает в DataChunk.MemorySizeInBytes значение GetDecompressedSizeBackCompat(Archive)
498             Иначе
500               Записывает в DataChunk.MemorySizeInBytes значение DataChunk.SizeInBytes
503           Иначе
505             Операция — Archive << DataChunk.MemorySizeInBytes
507             Записывает в DataChunk.ReplayDataOffset значение Archive.Tell()
510           Если ((DataChunk.SizeInBytes < 0) || ((DataChunk.ReplayDataOffset + DataChunk.SizeInBytes) > TotalSize))
512             Вызывает UE_LOGF(LogLocalFileReplay, Error, "ReadReplayInfo: Invalid stream chunk disk size: %d", DataChunk.SizeInBytes)
513             Вызывает Archive.SetError()
514             Возвращает false
517           Если (DataChunk.MemorySizeInBytes < 0)
519             Вызывает UE_LOGF(LogLocalFileReplay, Error, "ReadReplayInfo: Invalid stream chunk memory size: %d", DataChunk.MemorySizeInBytes)
520             Вызывает Archive.SetError()
521             Возвращает false
524           Обновляет Info.TotalDataSizeInBytes операцией += с DataChunk.MemorySizeInBytes
526           Выходит из ближайшего цикла или switch — break;
527         Ветка ELocalFileChunkType::Event
529           Объявляет — int32 EventIdx = Info.Events.AddDefaulted();
530           Объявляет — FLocalFileEventInfo& Event = Info.Events[EventIdx];
531           Записывает в Event.ChunkIndex значение Idx
533           Операция — Archive << Event.Id
534           Операция — Archive << Event.Group
535           Операция — Archive << Event.Metadata
536           Операция — Archive << Event.Time1
537           Операция — Archive << Event.Time2
539           Операция — Archive << Event.SizeInBytes
541           Записывает в Event.EventDataOffset значение Archive.Tell()
543           Если ((Event.SizeInBytes < 0) || ((Event.EventDataOffset + Event.SizeInBytes) > TotalSize))
545             Вызывает UE_LOGF(LogLocalFileReplay, Error, "ReadReplayInfo: Invalid event disk size: %d", Event.SizeInBytes)
546             Вызывает Archive.SetError()
547             Возвращает false
550           Выходит из ближайшего цикла или switch — break;
551         Ветка ELocalFileChunkType::Unknown
552           Вызывает UE_LOGF(LogLocalFileReplay, Verbose, "ReadReplayInfo: Skipping unknown (cleared) chunk")
553           Выходит из ближайшего цикла или switch — break;
554         Ветка default
555           Вызывает UE_LOGF(LogLocalFileReplay, Warning, "ReadReplayInfo: Unhandled file chunk type: %d", (uint32)ChunkType)
556           Выходит из ближайшего цикла или switch — break;
559       Если (Archive.IsError())
561         Вызывает UE_LOGF(LogLocalFileReplay, Error, "ReadReplayInfo: Archive error after parsing chunk")
562         Возвращает false
565       Вызывает Archive.Seek(Chunk.DataOffset + Chunk.SizeInBytes)
569   Если (SerializationInfo.GetLocalFileReplayVersion() < FLocalFileReplayCustomVersion::StreamChunkTimes)
571     Цикл — for(int i=0; i < Info.DataChunks.Num(); ++i)
573       Объявляет — const int32 CheckpointStartIdx = i - 1;
575       Если (Info.Checkpoints.IsValidIndex(CheckpointStartIdx))
577         Записывает в Info.DataChunks[i].Time1 значение Info.Checkpoints[CheckpointStartIdx].Time1
579       Иначе
581         Записывает в Info.DataChunks[i].Time1 значение 0
584       Если (Info.Checkpoints.IsValidIndex(i))
586         Записывает в Info.DataChunks[i].Time2 значение Info.Checkpoints[i].Time1
588       Иначе
590         Записывает в Info.DataChunks[i].Time2 значение Info.LengthInMS
596   Перебор — for(const FLocalFileReplayDataInfo& DataInfo : Info.DataChunks)
598     Объявляет — TInterval<uint32> Range1(DataInfo.Time1, DataInfo.Time2);
600     Перебор — for(const FLocalFileReplayDataInfo& DataInfoCompare : Info.DataChunks)
602       Если (DataInfo.ChunkIndex != DataInfoCompare.ChunkIndex)
604         Объявляет — const TInterval<uint32> Range2(DataInfoCompare.Time1, DataInfoCompare.Time2);
605         Объявляет — const TInterval<uint32> Overlap = Intersect(Range1, Range2);
607         Если (Overlap.IsValid() && Overlap.Size() > 0)
609           Вызывает UE_LOGF(LogLocalFileReplay, Error, "ReadReplayInfo: Found overlapping data chunks")
610           Вызывает Archive.SetError()
611           Возвращает false
618   Объявляет — TSet<FString> CheckpointIds;
620   Перебор — for (const FLocalFileEventInfo& Checkpoint : Info.Checkpoints)
622     Если (CheckpointIds.Contains(Checkpoint.Id))
624       Вызывает UE_LOGF(LogLocalFileReplay, Error, "ReadReplayInfo: Found duplicate checkpoint id: %ls", *Checkpoint.Id)
625       Вызывает Archive.SetError()
626       Возвращает false
629     Вызывает CheckpointIds.Add(Checkpoint.Id)
632   Записывает в Info.bIsValid значение EnumHasAnyFlags(Flags, EReadReplayInfoFlags::SkipHeaderChunkTest) || Info.Chunks.IsValidIndex(Info.HeaderChunkIndex)
634   Объявляет — FArchiveCountMem CountMemAr(nullptr);
635   Вызывает Info.CountBytes(CountMemAr)
636   Объявляет — const int64 InfoSize = sizeof(FLocalFileReplayInfo) + CountMemAr.GetNum();
638   Вызывает UE_LOGF(LogLocalFileReplay, Verbose, "ReadReplayInfo: IsValid: %ls MemSize: %lld bytes", *LexToString(Info.bIsValid), InfoSize)
640   Возвращает Info.bIsValid && !Archive.IsError()
643 Возвращает false
```

<a id="sym-1495609"></a>

## FLocalFileNetworkReplayStreamer::WriteReplayInfo

Source/Runtime/NetworkReplayStreaming/LocalFileNetworkReplayStreaming/Private/LocalFileNetworkReplayStreaming.cpp, строка 646 · function

```
bool FLocalFileNetworkReplayStreamer::WriteReplayInfo(FArchive & Archive,const FLocalFileReplayInfo & InReplayInfo)
```

AST · строки 646–650

```
648 Объявляет — FLocalFileSerializationInfo DefaultSerializationInfo;
649 Возвращает WriteReplayInfo(Archive, InReplayInfo, DefaultSerializationInfo)
```

<a id="sym-1495610"></a>

## FLocalFileNetworkReplayStreamer::AllowEncryptedWrite

Source/Runtime/NetworkReplayStreaming/LocalFileNetworkReplayStreaming/Private/LocalFileNetworkReplayStreaming.cpp, строка 652 · function

```
bool FLocalFileNetworkReplayStreamer::AllowEncryptedWrite() const
```

AST · строки 652–663

```
654 Объявляет — bool bAllowWrite = SupportsEncryption();
656 Ветка препроцессора — #if !UE_BUILD_SHIPPING
657   Записывает в bAllowWrite значение bAllowWrite && (UE::Net::LocalFileReplay::CVarAllowEncryptedRecording.GetValueOnAnyThread() != 0)
659   Вызывает UE_LOGF(LogLocalFileReplay, VeryVerbose, "FLocalFileNetworkReplayStreamer::AllowEncryptedWrite: %ls", *LexToString(bAllowWrite))
662 Возвращает bAllowWrite
```

<a id="sym-1495611"></a>

## FLocalFileNetworkReplayStreamer::WriteReplayInfo

Source/Runtime/NetworkReplayStreaming/LocalFileNetworkReplayStreaming/Private/LocalFileNetworkReplayStreaming.cpp, строка 665 · function

```
bool FLocalFileNetworkReplayStreamer::WriteReplayInfo(FArchive & Archive,const FLocalFileReplayInfo & InReplayInfo,FLocalFileSerializationInfo & SerializationInfo)
```

AST с фрагментами · строки 665–764

```
667 Если (SerializationInfo.GetLocalFileReplayVersion() < FLocalFileReplayCustomVersion::FixedSizeFriendlyName)
669   Вызывает UE_LOGF(LogLocalFileReplay, Warning, "FLocalFileNetworkRepalyStreamer::WriteReplayInfo: Unable to safely rewrite old replay info")
670   Возвращает false
673 Вызывает Archive.Seek(0)
675 Объявляет — uint32 MagicNumber = FLocalFileNetworkReplayStreamer::FileMagic;
676 Операция — Archive << MagicNumber
678 Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS Archive << SerializationInfo.FileVersion;
681 Если (SerializationInfo.GetLocalFileReplayVersion() >= FLocalFileReplayCustomVersion::CustomVersions)
683   Вызывает SerializationInfo.FileCustomVersions.Serialize(Archive)
685   Вызывает Archive.SetCustomVersions(SerializationInfo.FileCustomVersions)
687 Объявляет — PRAGMA_ENABLE_DEPRECATION_WARNINGS Archive << const_cast<int32&>(InReplayInfo.LengthInMS);
690 Операция — Archive << const_cast<uint32&>(InReplayInfo.NetworkVersion)
691 Операция — Archive << const_cast<uint32&>(InReplayInfo.Changelist)
693 Объявляет — FString FixedSizeName;
694 Вызывает FixupFriendlyNameLength(InReplayInfo.FriendlyName, FixedSizeName)
696 Если (SerializationInfo.GetLocalFileReplayVersion() < FLocalFileReplayCustomVersion::FriendlyNameCharEncoding)
699   Если (!FCString::IsPureAnsi(*FixedSizeName) && FCString::IsPureAnsi(*SerializationInfo.FileFriendlyName))
701     Вызывает UE_LOGF(LogLocalFileReplay, Warning, "FLocalFileNetworkRepalyStreamer::WriteReplayInfo: Forcing friendly name to ANSI to avoid corrupting file")
703     Объявляет — FString ConvertedName = TCHAR_TO_ANSI(*FixedSizeName);
704     Операция — Archive << ConvertedName
707   Иначе
707     Если (!FCString::IsPureAnsi(*SerializationInfo.FileFriendlyName))
709       Объявляет — bool bForceUnicode = Archive.IsForcingUnicode();
710       Вызывает Archive.SetForceUnicode(true)
711       Операция — Archive << FixedSizeName
712       Вызывает Archive.SetForceUnicode(bForceUnicode)
714     Иначе
716       Операция — Archive << FixedSizeName
719 Иначе
722   Объявляет — bool bForceUnicode = Archive.IsForcingUnicode();
723   Вызывает Archive.SetForceUnicode(true)
724   Операция — Archive << FixedSizeName
725   Вызывает Archive.SetForceUnicode(bForceUnicode)
728 Объявляет — uint32 IsLive = InReplayInfo.bIsLive ? 1 : 0;
729 Операция — Archive << IsLive
733 Если (SerializationInfo.GetLocalFileReplayVersion() >= FLocalFileReplayCustomVersion::RecordingTimestamp)
735   Операция — Archive << const_cast<FDateTime&>(InReplayInfo.Timestamp)
738 Если (SerializationInfo.GetLocalFileReplayVersion() >= FLocalFileReplayCustomVersion::CompressionSupport)
740   Объявляет — uint32 Compressed = SupportsCompression() ? 1 : 0;
741   Операция — Archive << Compressed
744 Если (SerializationInfo.GetLocalFileReplayVersion() >= FLocalFileReplayCustomVersion::EncryptionSupport)
746   Объявляет — uint32 Encrypted = AllowEncryptedWrite() ? 1 : 0;
747   Операция — Archive << Encrypted
749   Объявляет — TArray<uint8> KeyToWrite;
751   Если (InReplayInfo.bIsLive)
753     Вызывает KeyToWrite.AddZeroed(InReplayInfo.EncryptionKey.Num())
755   Иначе
757     Записывает в KeyToWrite значение InReplayInfo.EncryptionKey
760   Операция — Archive << KeyToWrite
763 Возвращает !Archive.IsError()
```

<a id="sym-1495612"></a>

## FLocalFileNetworkReplayStreamer::FixupFriendlyNameLength

Source/Runtime/NetworkReplayStreaming/LocalFileNetworkReplayStreaming/Private/LocalFileNetworkReplayStreaming.cpp, строка 766 · function

```
void FLocalFileNetworkReplayStreamer::FixupFriendlyNameLength(const FString & UnfixedName,FString & FixedName) const
```

AST · строки 766–778

```
768 Объявляет — const uint32 DesiredLength = GetMaxFriendlyNameSize();
769 Объявляет — const uint32 NameLen = UnfixedName.Len();
770 Если (NameLen < DesiredLength)
772   Записывает в FixedName значение UnfixedName.RightPad(DesiredLength)
774 Иначе
776   Записывает в FixedName значение UnfixedName.Left(DesiredLength)
```

<a id="sym-1495613"></a>

## FLocalFileNetworkReplayStreamer::StartStreaming

Source/Runtime/NetworkReplayStreaming/LocalFileNetworkReplayStreaming/Private/LocalFileNetworkReplayStreaming.cpp, строка 780 · function

```
void FLocalFileNetworkReplayStreamer::StartStreaming(const FStartStreamingParameters & Params,const FStartStreamingCallback & Delegate)
```

AST · строки 780–1005

```
782 Объявляет — FStartStreamingResult Result;
783 Записывает в Result.bRecording значение Params.bRecord
785 Если (IsStreaming())
787   Вызывает UE_LOGF( LogLocalFileReplay, Warning, "FLocalFileNetworkReplayStreamer::StartStreaming. IsStreaming == true." )
788   Вызывает Delegate.ExecuteIfBound(Result)
789   Завершает вызов без значения
792 Если (IsFileRequestInProgress())
794   Вызывает UE_LOGF( LogLocalFileReplay, Warning, "FLocalFileNetworkReplayStreamer::StartStreaming. IsFileRequestInProgress == true." )
795   Вызывает Delegate.ExecuteIfBound(Result)
796   Завершает вызов без значения
799 Если (Params.CustomName.IsEmpty() && !Params.bRecord)
802   Записывает в Result.Result значение EStreamingOperationResult::ReplayNotFound
803   Вызывает Delegate.ExecuteIfBound(Result)
804   Завершает вызов без значения
808 Вызывает StreamAr.SetIsLoading(!Params.bRecord)
809 Вызывает StreamAr.SetIsSaving(!StreamAr.IsLoading())
810 Записывает в StreamAr.bAtEndOfReplay значение false
812 Вызывает HeaderAr.SetIsLoading(StreamAr.IsLoading())
813 Вызывает HeaderAr.SetIsSaving(StreamAr.IsSaving())
815 Вызывает CheckpointAr.SetIsLoading(StreamAr.IsLoading())
816 Вызывает CheckpointAr.SetIsSaving(StreamAr.IsSaving())
818 Записывает в CurrentReplayInfo.LengthInMS значение 0
820 Записывает в StreamTimeRange значение TInterval<uint32>(0, 0)
822 Записывает в StreamDataOffset значение 0
823 Записывает в StreamChunkIndex значение 0
825 Если (!Params.bRecord)
828   Записывает в StreamerState значение EReplayStreamerState::Playback
831   Вызывает AddDelegateFileRequestToQueue<FStartStreamingResult>(EQueuedLocalFileRequestType::StartPlayback, [this, Params](TLocalFileRequestCommonData<FStartStreamingResult>& RequestData) { CurrentStreamName = Params.CustomName; const FString FullDemoFilename = GetDemoFullFilename(Params.CustomName); RequestData.DelegateResult.bRecording = false; if (!FPaths::FileExists(FullDemoFilename)) { RequestData.DelegateResult.Result = EStreamingOperationResult::ReplayNotFound; } else { // Load metadata if it exists ReadReplayInfo(CurrentStreamName, TaskReplayInfo); } }, [this, Delegate](TLocalFileRequestCommonData<FStartStreamingResult>& RequestData) { if (RequestData.DelegateResult.Result == EStreamingOperationResult::ReplayNotFound) { Delegate.ExecuteIfBound(RequestData.DelegateResult); } else { UpdateCurrentReplayInfo(TaskReplayInfo, EUpdateReplayInfoFlags::FullUpdate); if (!CurrentReplayInfo.bIsValid) { RequestData.DelegateResult.Result = EStreamingOperationResult::ReplayCorrupt; Delegate.ExecuteIfBound(RequestData.DelegateResult); } else { DownloadHeader(FDownloadHeaderCallback()); AddDelegateFileRequestToQueue<FStartStreamingCallback, FStartStreamingResult>(EQueuedLocalFileRequestType::StartPlayback, FStartStreamingCallback(), [this, Delegate](TLocalFileRequestCommonData<FStartStreamingResult>& PlaybackRequestData) { PostHeaderDownloaded([this, Delegate]() { if (StreamerState == EReplayStreamerState::Idle || bStopStreamingCalled) { // we were cancelled during operation. return; } AddDelegateFileRequestToQueue<FStartStreamingCallback, FStartStreamingResult>(EQueuedLocalFileRequestType::StartPlayback, Delegate, [this](TLocalFileRequestCommonData<FStartStreamingResult>& PlaybackRequestData) { PlaybackRequestData.DelegateResult.bRecording = false; if (CurrentReplayInfo.bIsValid) { PlaybackRequestData.DelegateResult.Result = EStreamingOperationResult::Success; } }); } ); }); } } })
896 Иначе
899   Записывает в StreamerState значение EReplayStreamerState::Recording
901   Объявляет — uint64 TotalDiskFreeSpace = 0;
902   Если (GetDemoFreeStorageSpace(TotalDiskFreeSpace, GetDemoPath()))
904     Вызывает UE_LOGF(LogLocalFileReplay, Log, "Writing replay to '%ls' with %.2fMB free", *GetDemoPath(), (double)TotalDiskFreeSpace / 1024 / 1024)
907   Вызывает CurrentReplayInfo.EncryptionKey.Reset()
910   Если (AllowEncryptedWrite())
912     Вызывает GenerateEncryptionKey(CurrentReplayInfo.EncryptionKey)
916   Вызывает check(LocalFileAr == nullptr)
918   Вызывает AddDelegateFileRequestToQueue<FStartStreamingResult>(EQueuedLocalFileRequestType::StartRecording, [this, Params, EncryptionKey=CurrentReplayInfo.EncryptionKey](TLocalFileRequestCommonData<FStartStreamingResult>& RequestData) { SCOPE_CYCLE_COUNTER(STAT_LocalReplay_StartRecording); FString FinalDemoName = Params.CustomName; if (Params.CustomName.IsEmpty()) { // If we're recording and the caller didn't provide a name, generate one automatically FinalDemoName = GetAutomaticDemoName(); } CurrentStreamName = FinalDemoName; UE_LOGF(LogLocalFileReplay, Verbose, "FLocalFileNetworkReplayStreamer::StartStreaming. Filename: %ls.", *FinalDemoName); const FString FullDemoFilename = GetDemoFullFilename(FinalDemoName); // only record to valid replay file names if ((FinalDemoName.IsEmpty() || !FullDemoFilename.EndsWith(FNetworkReplayStreaming::GetReplayFileExtension()))) { UE_LOGF(LogLocalFileReplay, Warning, "FLocalFileNetworkReplayStreamer::StartStreaming. Invalid replay file name for recording: %ls.", *FullDemoFilename); RequestData.AsyncError = ELocalFileReplayResult::InvalidName; return; } // Delete any existing demo with this name if it exists if (IFileManager::Get().FileExists(*FullDemoFilename)) { FLocalFileReplayInfo ExistingInfo; if (ReadReplayInfo(FinalDemoName, ExistingInfo)) { if (ExistingInfo.bIsLive) { UE_LOGF(LogLocalFileReplay, Warning, "StartStreaming is overwriting an existing live replay file."); } } IFileManager::Get().Delete(*FullDemoFilename); } LocalFileAr = CreateLocalFileWriter(FullDemoFilename); if (!LocalFileAr.IsValid()) { UE_LOGF(LogLocalFileReplay, Warning, "FLocalFileNetworkReplayStreamer::StartStreaming. Invalid LocalFileAr. You may need to enable localReplay.UsePlayerAccountIdPostfix."); RequestData.AsyncError = ELocalFileReplayResult::FileWriter; TaskReplayInfo.bIsValid = false; return; } RequestData.DelegateResult.bRecording = true; TaskReplayInfo.NetworkVersion = Params.ReplayVersion.NetworkVersion; TaskReplayInfo.Changelist = Params.ReplayVersion.Changelist; TaskReplayInfo.FriendlyName = Params.FriendlyName; TaskReplayInfo.bIsLive = true; TaskReplayInfo.Timestamp = FDateTime::Now(); TaskReplayInfo.EncryptionKey = EncryptionKey; TaskReplayInfo.bIsValid = WriteReplayInfo(*LocalFileAr.Get(), TaskReplayInfo); if (!TaskReplayInfo.bIsValid) { UE_LOGF(LogLocalFileReplay, Warning, "StartStreaming was unable to write to the replay file: %ls", *FullDemoFilename); RequestData.AsyncError = ELocalFileReplayResult::FileWriter; } else { RequestData.DelegateResult.Result = EStreamingOperationResult::Success; } }, [this, Delegate](TLocalFileRequestCommonData<FStartStreamingResult>& RequestData) { if (RequestData.AsyncError == ELocalFileReplayResult::Success) { UpdateCurrentReplayInfo(TaskReplayInfo, EUpdateReplayInfoFlags::FullUpdate); } else { UE_LOGF(LogLocalFileReplay, Verbose, "FLocalFileNetworkReplayStreamer::StartStreaming. AsyncError: %d.", static_cast<uint32>(RequestData.AsyncError)); } Delegate.ExecuteIfBound(RequestData.DelegateResult); })
1003   Вызывает RefreshHeader()
```

<a id="sym-1495614"></a>

## FLocalFileNetworkReplayStreamer::StartStreaming::__anon41bfecaa0102

Source/Runtime/NetworkReplayStreaming/LocalFileNetworkReplayStreaming/Private/LocalFileNetworkReplayStreaming.cpp, строка 833 · function

```
FLocalFileNetworkReplayStreamer::StartStreaming::__anon41bfecaa0102(TLocalFileRequestCommonData<FStartStreamingResult>& RequestData)
```

Лямбда AST · строки 833–849

```
832 Захват лямбды — [this, Params]
834 Записывает в CurrentStreamName значение Params.CustomName
836 Объявляет — const FString FullDemoFilename = GetDemoFullFilename(Params.CustomName);
838 Записывает в RequestData.DelegateResult.bRecording значение false
840 Если (!FPaths::FileExists(FullDemoFilename))
842   Записывает в RequestData.DelegateResult.Result значение EStreamingOperationResult::ReplayNotFound
844 Иначе
847   Вызывает ReadReplayInfo(CurrentStreamName, TaskReplayInfo)
```

<a id="sym-1495615"></a>

## FLocalFileNetworkReplayStreamer::StartStreaming::__anon41bfecaa0202

Source/Runtime/NetworkReplayStreaming/LocalFileNetworkReplayStreaming/Private/LocalFileNetworkReplayStreaming.cpp, строка 851 · function

```
FLocalFileNetworkReplayStreamer::StartStreaming::__anon41bfecaa0202(TLocalFileRequestCommonData<FStartStreamingResult>& RequestData)
```

Лямбда AST · строки 851–894

```
850 Захват лямбды — [this, Delegate]
852 Если (RequestData.DelegateResult.Result == EStreamingOperationResult::ReplayNotFound)
854   Вызывает Delegate.ExecuteIfBound(RequestData.DelegateResult)
856 Иначе
858   Вызывает UpdateCurrentReplayInfo(TaskReplayInfo, EUpdateReplayInfoFlags::FullUpdate)
860   Если (!CurrentReplayInfo.bIsValid)
862     Записывает в RequestData.DelegateResult.Result значение EStreamingOperationResult::ReplayCorrupt
864     Вызывает Delegate.ExecuteIfBound(RequestData.DelegateResult)
866   Иначе
868     Вызывает DownloadHeader(FDownloadHeaderCallback())
869     Вызывает AddDelegateFileRequestToQueue<FStartStreamingCallback, FStartStreamingResult>(EQueuedLocalFileRequestType::StartPlayback, FStartStreamingCallback(), [this, Delegate](TLocalFileRequestCommonData<FStartStreamingResult>& PlaybackRequestData) { PostHeaderDownloaded([this, Delegate]() { if (StreamerState == EReplayStreamerState::Idle || bStopStreamingCalled) { // we were cancelled during operation. return; } AddDelegateFileRequestToQueue<FStartStreamingCallback, FStartStreamingResult>(EQueuedLocalFileRequestType::StartPlayback, Delegate, [this](TLocalFileRequestCommonData<FStartStreamingResult>& PlaybackRequestData) { PlaybackRequestData.DelegateResult.bRecording = false; if (CurrentReplayInfo.bIsValid) { PlaybackRequestData.DelegateResult.Result = EStreamingOperationResult::Success; } }); } ); })
```

<a id="sym-1495616"></a>

## FLocalFileNetworkReplayStreamer::StartStreaming::__anon41bfecaa0202::__anon41bfecaa0302

Source/Runtime/NetworkReplayStreaming/LocalFileNetworkReplayStreaming/Private/LocalFileNetworkReplayStreaming.cpp, строка 871 · function

```
FLocalFileNetworkReplayStreamer::StartStreaming::__anon41bfecaa0202::__anon41bfecaa0302(TLocalFileRequestCommonData<FStartStreamingResult>& PlaybackRequestData)
```

Лямбда AST · строки 871–891

```
870 Захват лямбды — [this, Delegate]
872 Вызывает PostHeaderDownloaded([this, Delegate]() { if (StreamerState == EReplayStreamerState::Idle || bStopStreamingCalled) { // we were cancelled during operation. return; } AddDelegateFileRequestToQueue<FStartStreamingCallback, FStartStreamingResult>(EQueuedLocalFileRequestType::StartPlayback, Delegate, [this](TLocalFileRequestCommonData<FStartStreamingResult>& PlaybackRequestData) { PlaybackRequestData.DelegateResult.bRecording = false; if (CurrentReplayInfo.bIsValid) { PlaybackRequestData.DelegateResult.Result = EStreamingOperationResult::Success; } }); } )
```

<a id="sym-1495617"></a>

## FLocalFileNetworkReplayStreamer::StartStreaming::__anon41bfecaa0202::__anon41bfecaa0302::__anon41bfecaa0402

Source/Runtime/NetworkReplayStreaming/LocalFileNetworkReplayStreaming/Private/LocalFileNetworkReplayStreaming.cpp, строка 873 · function

```
FLocalFileNetworkReplayStreamer::StartStreaming::__anon41bfecaa0202::__anon41bfecaa0302::__anon41bfecaa0402()
```

Лямбда AST · строки 873–889

```
872 Захват лямбды — [this, Delegate]
874 Если (StreamerState == EReplayStreamerState::Idle || bStopStreamingCalled)
877   Завершает вызов без значения
879 Вызывает AddDelegateFileRequestToQueue<FStartStreamingCallback, FStartStreamingResult>(EQueuedLocalFileRequestType::StartPlayback, Delegate, [this](TLocalFileRequestCommonData<FStartStreamingResult>& PlaybackRequestData) { PlaybackRequestData.DelegateResult.bRecording = false; if (CurrentReplayInfo.bIsValid) { PlaybackRequestData.DelegateResult.Result = EStreamingOperationResult::Success; } })
```

<a id="sym-1495618"></a>

## FLocalFileNetworkReplayStreamer::StartStreaming::__anon41bfecaa0202::__anon41bfecaa0302::__anon41bfecaa0402::__anon41bfecaa0502

Source/Runtime/NetworkReplayStreaming/LocalFileNetworkReplayStreaming/Private/LocalFileNetworkReplayStreaming.cpp, строка 881 · function

```
FLocalFileNetworkReplayStreamer::StartStreaming::__anon41bfecaa0202::__anon41bfecaa0302::__anon41bfecaa0402::__anon41bfecaa0502(TLocalFileRequestCommonData<FStartStreamingResult>& PlaybackRequestData)
```

Лямбда AST · строки 881–888

```
880 Захват лямбды — [this]
882 Записывает в PlaybackRequestData.DelegateResult.bRecording значение false
884 Если (CurrentReplayInfo.bIsValid)
886   Записывает в PlaybackRequestData.DelegateResult.Result значение EStreamingOperationResult::Success
```

<a id="sym-1495619"></a>

## FLocalFileNetworkReplayStreamer::StartStreaming::__anon41bfecaa0602

Source/Runtime/NetworkReplayStreaming/LocalFileNetworkReplayStreaming/Private/LocalFileNetworkReplayStreaming.cpp, строка 920 · function

```
FLocalFileNetworkReplayStreamer::StartStreaming::__anon41bfecaa0602(TLocalFileRequestCommonData<FStartStreamingResult>& RequestData)
```

Лямбда AST · строки 920–988

```
919 Захват лямбды — [this, Params, EncryptionKey=CurrentReplayInfo.EncryptionKey]
921 Вызывает SCOPE_CYCLE_COUNTER(STAT_LocalReplay_StartRecording)
923 Объявляет — FString FinalDemoName = Params.CustomName;
925 Если (Params.CustomName.IsEmpty())
928   Записывает в FinalDemoName значение GetAutomaticDemoName()
931 Записывает в CurrentStreamName значение FinalDemoName
933 Вызывает UE_LOGF(LogLocalFileReplay, Verbose, "FLocalFileNetworkReplayStreamer::StartStreaming. Filename: %ls.", *FinalDemoName)
935 Объявляет — const FString FullDemoFilename = GetDemoFullFilename(FinalDemoName);
938 Если ((FinalDemoName.IsEmpty() || !FullDemoFilename.EndsWith(FNetworkReplayStreaming::GetReplayFileExtension())))
940   Вызывает UE_LOGF(LogLocalFileReplay, Warning, "FLocalFileNetworkReplayStreamer::StartStreaming. Invalid replay file name for recording: %ls.", *FullDemoFilename)
941   Записывает в RequestData.AsyncError значение ELocalFileReplayResult::InvalidName
942   Завершает вызов без значения
946 Если (IFileManager::Get().FileExists(*FullDemoFilename))
948   Объявляет — FLocalFileReplayInfo ExistingInfo;
949   Если (ReadReplayInfo(FinalDemoName, ExistingInfo))
951     Если (ExistingInfo.bIsLive)
953       Вызывает UE_LOGF(LogLocalFileReplay, Warning, "StartStreaming is overwriting an existing live replay file.")
956   Вызывает IFileManager::Get().Delete(*FullDemoFilename)
959 Записывает в LocalFileAr значение CreateLocalFileWriter(FullDemoFilename)
960 Если (!LocalFileAr.IsValid())
962   Вызывает UE_LOGF(LogLocalFileReplay, Warning, "FLocalFileNetworkReplayStreamer::StartStreaming. Invalid LocalFileAr. You may need to enable localReplay.UsePlayerAccountIdPostfix.")
963   Записывает в RequestData.AsyncError значение ELocalFileReplayResult::FileWriter
964   Записывает в TaskReplayInfo.bIsValid значение false
965   Завершает вызов без значения
968 Записывает в RequestData.DelegateResult.bRecording значение true
970 Записывает в TaskReplayInfo.NetworkVersion значение Params.ReplayVersion.NetworkVersion
971 Записывает в TaskReplayInfo.Changelist значение Params.ReplayVersion.Changelist
972 Записывает в TaskReplayInfo.FriendlyName значение Params.FriendlyName
973 Записывает в TaskReplayInfo.bIsLive значение true
974 Записывает в TaskReplayInfo.Timestamp значение FDateTime::Now()
975 Записывает в TaskReplayInfo.EncryptionKey значение EncryptionKey
977 Записывает в TaskReplayInfo.bIsValid значение WriteReplayInfo(*LocalFileAr.Get(), TaskReplayInfo)
979 Если (!TaskReplayInfo.bIsValid)
981   Вызывает UE_LOGF(LogLocalFileReplay, Warning, "StartStreaming was unable to write to the replay file: %ls", *FullDemoFilename)
982   Записывает в RequestData.AsyncError значение ELocalFileReplayResult::FileWriter
984 Иначе
986   Записывает в RequestData.DelegateResult.Result значение EStreamingOperationResult::Success
```

<a id="sym-1495620"></a>

## FLocalFileNetworkReplayStreamer::StartStreaming::__anon41bfecaa0702

Source/Runtime/NetworkReplayStreaming/LocalFileNetworkReplayStreaming/Private/LocalFileNetworkReplayStreaming.cpp, строка 990 · function

```
FLocalFileNetworkReplayStreamer::StartStreaming::__anon41bfecaa0702(TLocalFileRequestCommonData<FStartStreamingResult>& RequestData)
```

Лямбда AST · строки 990–1001

```
989 Захват лямбды — [this, Delegate]
991 Если (RequestData.AsyncError == ELocalFileReplayResult::Success)
993   Вызывает UpdateCurrentReplayInfo(TaskReplayInfo, EUpdateReplayInfoFlags::FullUpdate)
995 Иначе
997   Вызывает UE_LOGF(LogLocalFileReplay, Verbose, "FLocalFileNetworkReplayStreamer::StartStreaming. AsyncError: %d.", static_cast<uint32>(RequestData.AsyncError))
1000 Вызывает Delegate.ExecuteIfBound(RequestData.DelegateResult)
```

<a id="sym-1495621"></a>

## FLocalFileNetworkReplayStreamer::CancelStreamingRequests

Source/Runtime/NetworkReplayStreaming/LocalFileNetworkReplayStreaming/Private/LocalFileNetworkReplayStreaming.cpp, строка 1007 · function

```
void FLocalFileNetworkReplayStreamer::CancelStreamingRequests()
```

AST · строки 1007–1021

```
1010 Если (ActiveRequest.IsValid())
1012   Вызывает ActiveRequest->CancelRequest()
1013   Записывает в ActiveRequest значение nullptr
1017 Вызывает QueuedRequests.Empty()
1019 Записывает в StreamerState значение EReplayStreamerState::Idle
1020 Записывает в bStopStreamingCalled значение false
```

<a id="sym-1495622"></a>

## FLocalFileNetworkReplayStreamer::SetLastError

Source/Runtime/NetworkReplayStreaming/LocalFileNetworkReplayStreaming/Private/LocalFileNetworkReplayStreaming.cpp, строка 1023 · function

```
void FLocalFileNetworkReplayStreamer::SetLastError(FLocalFileReplayResult && Result)
```

AST · строки 1023–1028

```
1025 Вызывает SetExtendedError(MoveTemp(Result))
1027 Вызывает CancelStreamingRequests()
```

<a id="sym-1495623"></a>

## FLocalFileNetworkReplayStreamer::StopStreaming

Source/Runtime/NetworkReplayStreaming/LocalFileNetworkReplayStreaming/Private/LocalFileNetworkReplayStreaming.cpp, строка 1030 · function

```
void FLocalFileNetworkReplayStreamer::StopStreaming()
```

AST · строки 1030–1105

```
1032 Если (IsFileRequestPendingOrInProgress(EQueuedLocalFileRequestType::StartPlayback) || IsFileRequestPendingOrInProgress(EQueuedLocalFileRequestType::StartRecording))
1034   Вызывает UE_LOGF( LogLocalFileReplay, Warning, "FLocalFileNetworkReplayStreamer::StopStreaming. Called while existing StartStreaming request wasn't finished" )
1035   Вызывает CancelStreamingRequests()
1036   Вызывает check( !IsStreaming() )
1037   Завершает вызов без значения
1040 Если (!IsStreaming())
1042   Вызывает UE_LOGF(LogLocalFileReplay, Log, "FLocalFileNetworkReplayStreamer::StopStreaming. Not currently streaming.")
1043   Вызывает check( bStopStreamingCalled == false )
1044   Завершает вызов без значения
1047 Если (bStopStreamingCalled)
1049   Вызывает UE_LOGF(LogLocalFileReplay, Log, "FLocalFileNetworkReplayStreamer::StopStreaming. Already called")
1050   Завершает вызов без значения
1053 Записывает в bStopStreamingCalled значение true
1055 Если (StreamerState == EReplayStreamerState::Recording)
1058   Объявляет — int32 TotalLengthInMS = CurrentReplayInfo.LengthInMS;
1060   Вызывает FlushStream(TotalLengthInMS)
1062   Вызывает AddGenericRequestToQueue<ELocalFileReplayResult>(EQueuedLocalFileRequestType::StopRecording, [this, TotalLengthInMS](ELocalFileReplayResult& ReplayResult) { if (LocalFileAr.IsValid()) { // Set the final values of these header properties TaskReplayInfo.bIsLive = false; TaskReplayInfo.LengthInMS = TotalLengthInMS; TaskReplayInfo.EncryptionKey = CurrentReplayInfo.EncryptionKey; WriteReplayInfo(*LocalFileAr.Get(), TaskReplayInfo); } LocalFileAr = nullptr; }, [this](ELocalFileReplayResult& ReplayResult) { UpdateCurrentReplayInfo(TaskReplayInfo, EUpdateReplayInfoFlags::FullUpdate); })
1083 Вызывает AddSimpleRequestToQueue(EQueuedLocalFileRequestType::StopStreaming, []() { UE_LOGF(LogLocalFileReplay, Verbose, "FLocalFileNetworkReplayStreamer::StopStreaming"); }, [this]() { bStopStreamingCalled = false; StreamAr.SetIsLoading(false); StreamAr.SetIsSaving(false); StreamAr.Reset(); StreamDataOffset = 0; StreamChunkIndex = 0; StreamerState = EReplayStreamerState::Idle; FString StreamName = MoveTemp(CurrentStreamName); const FString FullFileName = GetDemoFullFilename(StreamName); CurrentStreamName.Empty(); OnReplayFinishedWriting.Broadcast(StreamName, FullFileName); })
```

<a id="sym-1495624"></a>

## FLocalFileNetworkReplayStreamer::StopStreaming::__anon41bfecaa0802

Source/Runtime/NetworkReplayStreaming/LocalFileNetworkReplayStreaming/Private/LocalFileNetworkReplayStreaming.cpp, строка 1064 · function

```
FLocalFileNetworkReplayStreamer::StopStreaming::__anon41bfecaa0802(ELocalFileReplayResult& ReplayResult)
```

Лямбда AST · строки 1064–1075

```
1063 Захват лямбды — [this, TotalLengthInMS]
1065 Если (LocalFileAr.IsValid())
1068   Записывает в TaskReplayInfo.bIsLive значение false
1069   Записывает в TaskReplayInfo.LengthInMS значение TotalLengthInMS
1070   Записывает в TaskReplayInfo.EncryptionKey значение CurrentReplayInfo.EncryptionKey
1072   Вызывает WriteReplayInfo(*LocalFileAr.Get(), TaskReplayInfo)
1074 Записывает в LocalFileAr значение nullptr
```

<a id="sym-1495625"></a>

## FLocalFileNetworkReplayStreamer::StopStreaming::__anon41bfecaa0902

Source/Runtime/NetworkReplayStreaming/LocalFileNetworkReplayStreaming/Private/LocalFileNetworkReplayStreaming.cpp, строка 1077 · function

```
FLocalFileNetworkReplayStreamer::StopStreaming::__anon41bfecaa0902(ELocalFileReplayResult& ReplayResult)
```

Лямбда AST · строки 1077–1079

```
1076 Захват лямбды — [this]
1078 Вызывает UpdateCurrentReplayInfo(TaskReplayInfo, EUpdateReplayInfoFlags::FullUpdate)
```

<a id="sym-1495626"></a>

## FLocalFileNetworkReplayStreamer::StopStreaming::__anon41bfecaa0a02

Source/Runtime/NetworkReplayStreaming/LocalFileNetworkReplayStreaming/Private/LocalFileNetworkReplayStreaming.cpp, строка 1085 · function

```
FLocalFileNetworkReplayStreamer::StopStreaming::__anon41bfecaa0a02()
```

Лямбда AST · строки 1085–1087

```
1084 Захват лямбды — []
1086 Вызывает UE_LOGF(LogLocalFileReplay, Verbose, "FLocalFileNetworkReplayStreamer::StopStreaming")
```

<a id="sym-1495627"></a>

## FLocalFileNetworkReplayStreamer::StopStreaming::__anon41bfecaa0b02

Source/Runtime/NetworkReplayStreaming/LocalFileNetworkReplayStreaming/Private/LocalFileNetworkReplayStreaming.cpp, строка 1089 · function

```
FLocalFileNetworkReplayStreamer::StopStreaming::__anon41bfecaa0b02()
```

Лямбда AST · строки 1089–1104

```
1088 Захват лямбды — [this]
1090 Записывает в bStopStreamingCalled значение false
1091 Вызывает StreamAr.SetIsLoading(false)
1092 Вызывает StreamAr.SetIsSaving(false)
1093 Вызывает StreamAr.Reset()
1094 Записывает в StreamDataOffset значение 0
1095 Записывает в StreamChunkIndex значение 0
1096 Записывает в StreamerState значение EReplayStreamerState::Idle
1098 Объявляет — FString StreamName = MoveTemp(CurrentStreamName);
1099 Объявляет — const FString FullFileName = GetDemoFullFilename(StreamName);
1101 Вызывает CurrentStreamName.Empty()
1103 Вызывает OnReplayFinishedWriting.Broadcast(StreamName, FullFileName)
```

<a id="sym-1495628"></a>

## FLocalFileNetworkReplayStreamer::GetHeaderArchive

Source/Runtime/NetworkReplayStreaming/LocalFileNetworkReplayStreaming/Private/LocalFileNetworkReplayStreaming.cpp, строка 1107 · function

```
FArchive * FLocalFileNetworkReplayStreamer::GetHeaderArchive()
```

Применяет унарный оператор & к HeaderAr и возвращает результат.

AST · строки 1107–1110

```
1109 Возвращает &HeaderAr
```

<a id="sym-1495629"></a>

## FLocalFileNetworkReplayStreamer::GetStreamingArchive

Source/Runtime/NetworkReplayStreaming/LocalFileNetworkReplayStreaming/Private/LocalFileNetworkReplayStreaming.cpp, строка 1112 · function

```
FArchive * FLocalFileNetworkReplayStreamer::GetStreamingArchive()
```

Применяет унарный оператор & к StreamAr и возвращает результат.

AST · строки 1112–1115

```
1114 Возвращает &StreamAr
```

<a id="sym-1495630"></a>

## FLocalFileNetworkReplayStreamer::UpdateTotalDemoTime

Source/Runtime/NetworkReplayStreaming/LocalFileNetworkReplayStreaming/Private/LocalFileNetworkReplayStreaming.cpp, строка 1117 · function

```
void FLocalFileNetworkReplayStreamer::UpdateTotalDemoTime(uint32 TimeInMS)
```

AST · строки 1117–1122

```
1119 Вызывает check(StreamerState == EReplayStreamerState::Recording)
1121 Записывает в CurrentReplayInfo.LengthInMS значение TimeInMS
```

<a id="sym-1495631"></a>

## FLocalFileNetworkReplayStreamer::IsDataAvailable

Source/Runtime/NetworkReplayStreaming/LocalFileNetworkReplayStreaming/Private/LocalFileNetworkReplayStreaming.cpp, строка 1124 · function

```
bool FLocalFileNetworkReplayStreamer::IsDataAvailable() const
```

AST · строки 1124–1151

```
1126 Если (HasError())
1128   Возвращает false
1131 Если (IsFileRequestPendingOrInProgress(EQueuedLocalFileRequestType::ReadingCheckpoint))
1133   Возвращает false
1136 Если (HighPriorityEndTime > 0)
1141   Возвращает false
1145 Если (StreamAr.IsLoading() && StreamAr.Tell() < StreamAr.TotalSize() && CurrentReplayInfo.DataChunks.Num() > 0)
1147   Возвращает true
1150 Возвращает false
```

<a id="sym-1495632"></a>

## FLocalFileNetworkReplayStreamer::IsLive

Source/Runtime/NetworkReplayStreaming/LocalFileNetworkReplayStreaming/Private/LocalFileNetworkReplayStreaming.cpp, строка 1153 · function

```
bool FLocalFileNetworkReplayStreamer::IsLive() const
```

AST · строки 1153–1156

```
1155 Возвращает CurrentReplayInfo.bIsLive
```

<a id="sym-1495633"></a>

## FLocalFileNetworkReplayStreamer::IsNamedStreamLive

Source/Runtime/NetworkReplayStreaming/LocalFileNetworkReplayStreaming/Private/LocalFileNetworkReplayStreaming.cpp, строка 1158 · function

```
bool FLocalFileNetworkReplayStreamer::IsNamedStreamLive(const FString & StreamName) const
```

AST · строки 1158–1164

```
1160 Вызывает check(!IsInGameThread())
1162 Объявляет — FLocalFileReplayInfo Info;
1163 Возвращает ReadReplayInfo(StreamName, Info) && Info.bIsLive
```

<a id="sym-1495634"></a>

## FLocalFileNetworkReplayStreamer::DeleteFinishedStream

Source/Runtime/NetworkReplayStreaming/LocalFileNetworkReplayStreaming/Private/LocalFileNetworkReplayStreaming.cpp, строка 1166 · function

```
void FLocalFileNetworkReplayStreamer::DeleteFinishedStream(const FString & StreamName,const int32 UserIndex,const FDeleteFinishedStreamCallback & Delegate)
```

Передаёт управление DeleteFinishedStream_Internal с аргументами StreamName, UserIndex, Delegate. Сам вызов записан как отдельная инструкция.

AST · строки 1166–1169

```
1168 Вызывает DeleteFinishedStream_Internal(StreamName, UserIndex, Delegate)
```

<a id="sym-1495635"></a>

## FLocalFileNetworkReplayStreamer::DeleteFinishedStream

Source/Runtime/NetworkReplayStreaming/LocalFileNetworkReplayStreaming/Private/LocalFileNetworkReplayStreaming.cpp, строка 1171 · function

```
void FLocalFileNetworkReplayStreamer::DeleteFinishedStream(const FString & StreamName,const FDeleteFinishedStreamCallback & Delegate)
```

Передаёт управление DeleteFinishedStream_Internal с аргументами StreamName, INDEX_NONE, Delegate. Сам вызов записан как отдельная инструкция.

AST · строки 1171–1174

```
1173 Вызывает DeleteFinishedStream_Internal(StreamName, INDEX_NONE, Delegate)
```

<a id="sym-1495636"></a>

## FLocalFileNetworkReplayStreamer::DeleteFinishedStream_Internal

Source/Runtime/NetworkReplayStreaming/LocalFileNetworkReplayStreaming/Private/LocalFileNetworkReplayStreaming.cpp, строка 1176 · function

```
void FLocalFileNetworkReplayStreamer::DeleteFinishedStream_Internal(const FString & StreamName,const int32 UserIndex,const FDeleteFinishedStreamCallback & Delegate)
```

AST · строки 1176–1205

```
1178 Вызывает AddDelegateFileRequestToQueue<FDeleteFinishedStreamCallback, FDeleteFinishedStreamResult>(EQueuedLocalFileRequestType::DeletingFinishedStream, Delegate, [this, StreamName](TLocalFileRequestCommonData<FDeleteFinishedStreamResult>& RequestData) { SCOPE_CYCLE_COUNTER(STAT_LocalReplay_Delete); const bool bIsLive = IsNamedStreamLive(StreamName); if (UE::Net::LocalFileReplay::CVarAllowLiveStreamDelete.GetValueOnAnyThread() || !bIsLive) { UE_CLOGF(bIsLive, LogLocalFileReplay, Warning, "Deleting network replay stream %ls that is currently live!", *StreamName); const FString FullDemoFilename = GetDemoFullFilename(StreamName); if (!FPaths::FileExists(FullDemoFilename)) { RequestData.DelegateResult.Result = EStreamingOperationResult::ReplayNotFound; } else if (IFileManager::Get().Delete(*FullDemoFilename)) { RequestData.DelegateResult.Result = EStreamingOperationResult::Success; } } else { UE_LOGF(LogLocalFileReplay, Warning, "Can't delete network replay stream %ls because it is live!", *StreamName); } })
```

<a id="sym-1495637"></a>

## FLocalFileNetworkReplayStreamer::DeleteFinishedStream_Internal::__anon41bfecaa0c02

Source/Runtime/NetworkReplayStreaming/LocalFileNetworkReplayStreaming/Private/LocalFileNetworkReplayStreaming.cpp, строка 1180 · function

```
FLocalFileNetworkReplayStreamer::DeleteFinishedStream_Internal::__anon41bfecaa0c02(TLocalFileRequestCommonData<FDeleteFinishedStreamResult>& RequestData)
```

Лямбда AST · строки 1180–1204

```
1179 Захват лямбды — [this, StreamName]
1181 Вызывает SCOPE_CYCLE_COUNTER(STAT_LocalReplay_Delete)
1183 Объявляет — const bool bIsLive = IsNamedStreamLive(StreamName);
1185 Если (UE::Net::LocalFileReplay::CVarAllowLiveStreamDelete.GetValueOnAnyThread() || !bIsLive)
1187   Вызывает UE_CLOGF(bIsLive, LogLocalFileReplay, Warning, "Deleting network replay stream %ls that is currently live!", *StreamName)
1189   Объявляет — const FString FullDemoFilename = GetDemoFullFilename(StreamName);
1191   Если (!FPaths::FileExists(FullDemoFilename))
1193     Записывает в RequestData.DelegateResult.Result значение EStreamingOperationResult::ReplayNotFound
1195   Иначе
1195     Если (IFileManager::Get().Delete(*FullDemoFilename))
1197       Записывает в RequestData.DelegateResult.Result значение EStreamingOperationResult::Success
1200 Иначе
1202   Вызывает UE_LOGF(LogLocalFileReplay, Warning, "Can't delete network replay stream %ls because it is live!", *StreamName)
```

<a id="sym-1495638"></a>

## FLocalFileNetworkReplayStreamer::EnumerateStreams

Source/Runtime/NetworkReplayStreaming/LocalFileNetworkReplayStreaming/Private/LocalFileNetworkReplayStreaming.cpp, строка 1207 · function

```
void FLocalFileNetworkReplayStreamer::EnumerateStreams(const FNetworkReplayVersion & ReplayVersion,const int32 UserIndex,const FString & MetaString,const TArray<FString> & ExtraParms,const FEnumerateStreamsCallback & Delegate)
```

AST · строки 1207–1259

```
1209 Вызывает AddDelegateFileRequestToQueue<FEnumerateStreamsCallback, FEnumerateStreamsResult>(EQueuedLocalFileRequestType::EnumeratingStreams, Delegate, [this, ReplayVersion](TLocalFileRequestCommonData<FEnumerateStreamsResult>& RequestData) { SCOPE_CYCLE_COUNTER(STAT_LocalReplay_Enumerate); const FString WildCardPath = GetDemoPath() + TEXT("*") + FNetworkReplayStreaming::GetReplayFileExtension(); TArray<FString> ReplayFileNames; IFileManager::Get().FindFiles(ReplayFileNames, *WildCardPath, true, false); for (const FString& ReplayFileName : ReplayFileNames) { // Read stored info for this replay FLocalFileReplayInfo StoredReplayInfo; if (!ReadReplayInfo(FPaths::GetBaseFilename(ReplayFileName), StoredReplayInfo)) { continue; } // Check version. NetworkVersion and changelist of 0 will ignore version check. const bool bNetworkVersionMatches = ReplayVersion.NetworkVersion == StoredReplayInfo.NetworkVersion; const bool bChangelistMatches = ReplayVersion.Changelist == StoredReplayInfo.Changelist; const bool bNetworkVersionPasses = ReplayVersion.NetworkVersion == 0 || bNetworkVersionMatches; const bool bChangelistPasses = ReplayVersion.Changelist == 0 || bChangelistMatches; if (bNetworkVersionPasses && bChangelistPasses) { FNetworkReplayStreamInfo Info; Info.Name = FPaths::GetBaseFilename(ReplayFileName); Info.bIsLive = StoredReplayInfo.bIsLive; Info.Changelist = StoredReplayInfo.Changelist; Info.LengthInMS = StoredReplayInfo.LengthInMS; Info.FriendlyName = StoredReplayInfo.FriendlyName; Info.SizeInBytes = StoredReplayInfo.TotalDataSizeInBytes; Info.Timestamp = StoredReplayInfo.Timestamp; // If we don't have a valid timestamp, assume it's the file's timestamp. if (Info.Timestamp == FDateTime::MinValue()) { Info.Timestamp = IFileManager::Get().GetTimeStamp(*GetDemoFullFilename(Info.Name)); } RequestData.DelegateResult.FoundStreams.Add(Info); } } RequestData.DelegateResult.Result = EStreamingOperationResult::Success; })
```

<a id="sym-1495639"></a>

## FLocalFileNetworkReplayStreamer::EnumerateStreams::__anon41bfecaa0d02

Source/Runtime/NetworkReplayStreaming/LocalFileNetworkReplayStreaming/Private/LocalFileNetworkReplayStreaming.cpp, строка 1211 · function

```
FLocalFileNetworkReplayStreamer::EnumerateStreams::__anon41bfecaa0d02(TLocalFileRequestCommonData<FEnumerateStreamsResult>& RequestData)
```

Лямбда AST · строки 1211–1258

```
1210 Захват лямбды — [this, ReplayVersion]
1212 Вызывает SCOPE_CYCLE_COUNTER(STAT_LocalReplay_Enumerate)
1214 Объявляет — const FString WildCardPath = GetDemoPath() + TEXT("*") + FNetworkReplayStreaming::GetReplayFileExtension();
1216 Объявляет — TArray<FString> ReplayFileNames;
1217 Вызывает IFileManager::Get().FindFiles(ReplayFileNames, *WildCardPath, true, false)
1219 Перебор — for (const FString& ReplayFileName : ReplayFileNames)
1222   Объявляет — FLocalFileReplayInfo StoredReplayInfo;
1223   Если (!ReadReplayInfo(FPaths::GetBaseFilename(ReplayFileName), StoredReplayInfo))
1225     Переходит к следующей итерации — continue;
1229   Объявляет — const bool bNetworkVersionMatches = ReplayVersion.NetworkVersion == StoredReplayInfo.NetworkVersion;
1230   Объявляет — const bool bChangelistMatches = ReplayVersion.Changelist == StoredReplayInfo.Changelist;
1232   Объявляет — const bool bNetworkVersionPasses = ReplayVersion.NetworkVersion == 0 || bNetworkVersionMatches;
1233   Объявляет — const bool bChangelistPasses = ReplayVersion.Changelist == 0 || bChangelistMatches;
1235   Если (bNetworkVersionPasses && bChangelistPasses)
1237     Объявляет — FNetworkReplayStreamInfo Info;
1239     Записывает в Info.Name значение FPaths::GetBaseFilename(ReplayFileName)
1240     Записывает в Info.bIsLive значение StoredReplayInfo.bIsLive
1241     Записывает в Info.Changelist значение StoredReplayInfo.Changelist
1242     Записывает в Info.LengthInMS значение StoredReplayInfo.LengthInMS
1243     Записывает в Info.FriendlyName значение StoredReplayInfo.FriendlyName
1244     Записывает в Info.SizeInBytes значение StoredReplayInfo.TotalDataSizeInBytes
1245     Записывает в Info.Timestamp значение StoredReplayInfo.Timestamp
1248     Если (Info.Timestamp == FDateTime::MinValue())
1250       Записывает в Info.Timestamp значение IFileManager::Get().GetTimeStamp(*GetDemoFullFilename(Info.Name))
1253     Вызывает RequestData.DelegateResult.FoundStreams.Add(Info)
1257 Записывает в RequestData.DelegateResult.Result значение EStreamingOperationResult::Success
```

<a id="sym-1495640"></a>

## FLocalFileNetworkReplayStreamer::EnumerateRecentStreams

Source/Runtime/NetworkReplayStreaming/LocalFileNetworkReplayStreaming/Private/LocalFileNetworkReplayStreaming.cpp, строка 1261 · function

```
void FLocalFileNetworkReplayStreamer::EnumerateRecentStreams(const FNetworkReplayVersion & ReplayVersion,const int32 UserIndex,const FEnumerateStreamsCallback & Delegate)
```

AST · строки 1261–1267

```
1263 Вызывает UE_LOGF(LogLocalFileReplay, Log, "FLocalFileNetworkReplayStreamer::EnumerateRecentStreamsEnumerateRecentStreams is currently unsupported.")
1264 Объявляет — FEnumerateStreamsResult Result;
1265 Записывает в Result.Result значение EStreamingOperationResult::Unsupported
1266 Вызывает Delegate.ExecuteIfBound(Result)
```

<a id="sym-1495641"></a>

## FLocalFileNetworkReplayStreamer::AddUserToReplay

Source/Runtime/NetworkReplayStreaming/LocalFileNetworkReplayStreaming/Private/LocalFileNetworkReplayStreaming.cpp, строка 1269 · function

```
void FLocalFileNetworkReplayStreamer::AddUserToReplay(const FString & UserString)
```

Передаёт управление UE_LOGF с аргументами LogLocalFileReplay, Log, "FLocalFileNetworkReplayStreamer::AddUserToReplay is currently unsupported.". Сам вызов записан как отдельная инструкция.

AST · строки 1269–1272

```
1271 Вызывает UE_LOGF(LogLocalFileReplay, Log, "FLocalFileNetworkReplayStreamer::AddUserToReplay is currently unsupported.")
```

<a id="sym-1495642"></a>

## FLocalFileNetworkReplayStreamer::AddEvent

Source/Runtime/NetworkReplayStreaming/LocalFileNetworkReplayStreaming/Private/LocalFileNetworkReplayStreaming.cpp, строка 1274 · function

```
void FLocalFileNetworkReplayStreamer::AddEvent(const uint32 TimeInMS,const FString & Group,const FString & Meta,const TArray<uint8> & Data)
```

AST · строки 1274–1283

```
1276 Если (StreamerState != EReplayStreamerState::Recording)
1278   Вызывает UE_LOGF(LogLocalFileReplay, Warning, "FLocalFileNetworkReplayStreamer::AddEvent. Not recording.")
1279   Завершает вызов без значения
1282 Вызывает AddOrUpdateEvent(TEXT(""), TimeInMS, Group, Meta, Data)
```

<a id="sym-1495643"></a>

## FLocalFileNetworkReplayStreamer::AddOrUpdateEvent

Source/Runtime/NetworkReplayStreaming/LocalFileNetworkReplayStreaming/Private/LocalFileNetworkReplayStreaming.cpp, строка 1285 · function

```
void FLocalFileNetworkReplayStreamer::AddOrUpdateEvent(const FString & Name,const uint32 TimeInMS,const FString & Group,const FString & Meta,const TArray<uint8> & Data)
```

AST · строки 1285–1459

```
1287 Если (StreamerState != EReplayStreamerState::Recording)
1289   Вызывает UE_LOGF(LogLocalFileReplay, Warning, "FLocalFileNetworkReplayStreamer::AddOrUpdateEvent. Not recording.")
1290   Завершает вызов без значения
1293 Вызывает UE_LOGF(LogLocalFileReplay, Verbose, "FLocalFileNetworkReplayStreamer::AddOrUpdateEvent. Size: %i", Data.Num())
1295 Вызывает AddGenericRequestToQueue<ELocalFileReplayResult>(EQueuedLocalFileRequestType::UpdatingEvent, [this, Name, Group, TimeInMS, Meta, Data](ELocalFileReplayResult& ReplayResult) { SCOPE_CYCLE_COUNTER(STAT_LocalReplay_FlushEvent); FString EventName = Name; // if name is empty, assign one if (EventName.IsEmpty()) { EventName = FGuid::NewGuid().ToString(EGuidFormats::Digits); } // prefix with stream name to be consistent with http streamer EventName = CurrentStreamName + TEXT("_") + EventName; if (LocalFileAr.IsValid()) { int32 EventIndex = INDEX_NONE; // see if this event already exists for (int32 i=0; i < TaskReplayInfo.Events.Num(); ++i) { if (TaskReplayInfo.Events[i].Id == EventName) { EventIndex = i; break; } } TArray<uint8> EncryptedData; if (AllowEncryptedWrite()) { SCOPE_CYCLE_COUNTER(STAT_LocalReplay_EncryptTime); if (!EncryptBuffer(Data, EncryptedData, TaskReplayInfo.EncryptionKey)) { UE_LOGF(LogLocalFileReplay, Warning, "FLocalFileNetworkReplayStreamer::AddOrUpdateEvent - EncryptBuffer failed"); ReplayResult = ELocalFileReplayResult::EncryptBuffer; return; } } else { EncryptedData = Data; } // serialize event to temporary location FArrayWriter Writer; ELocalFileChunkType ChunkType = ELocalFileChunkType::Event; Writer << ChunkType; const int64 SavedPos = Writer.Tell(); int32 PlaceholderSize = 0; Writer << PlaceholderSize; const int64 MetadataPos = Writer.Tell(); FString TempId = EventName; Writer << TempId; FString GroupValue = Group; Writer << GroupValue; FString MetaValue = Meta; Writer << MetaValue; uint32 Time1 = TimeInMS; Writer << Time1; uint32 Time2 = TimeInMS; Writer << Time2; int32 EventSize = EncryptedData.Num(); Writer << EventSize; const int64 InternalDataOffset = Writer.Tell(); Writer.Serialize((void*)EncryptedData.GetData(), EncryptedData.Num()); int32 ChunkSize = IntCastChecked<int32>(Writer.Tell() - MetadataPos); bool bNewChunk = true; if (EventIndex == INDEX_NONE) { // append new event chunk LocalFileAr->Seek(LocalFileAr->TotalSize()); } else { if (ChunkSize > TaskReplayInfo.Chunks[TaskReplayInfo.Events[EventIndex].ChunkIndex].SizeInBytes) { LocalFileAr->Seek(TaskReplayInfo.Chunks[TaskReplayInfo.Events[EventIndex].ChunkIndex].TypeOffset); // clear chunk type so it will be skipped later ChunkType = ELocalFileChunkType::Unknown; *LocalFileAr << ChunkType; TaskReplayInfo.Chunks[TaskReplayInfo.Events[EventIndex].ChunkIndex].ChunkType = ELocalFileChunkType::Unknown; LocalFileAr->Seek(LocalFileAr->TotalSize()); } else { bNewChunk = false; // reuse existing chunk LocalFileAr->Seek(TaskReplayInfo.Chunks[TaskReplayInfo.Events[EventIndex].ChunkIndex].TypeOffset); // maintain the original chunk size to avoid corrupting the file ChunkSize = TaskReplayInfo.Chunks[TaskReplayInfo.Events[EventIndex].ChunkIndex].SizeInBytes; } } Writer.Seek(SavedPos); Writer << ChunkSize; const int64 TypeOffset = LocalFileAr->Tell(); if (bNewChunk) { FLocalFileChunkInfo& ChunkInfo = TaskReplayInfo.Chunks.AddDefaulted_GetRef(); ChunkInfo.ChunkType = ChunkType; ChunkInfo.TypeOffset = TypeOffset; ChunkInfo.DataOffset = TypeOffset + MetadataPos; ChunkInfo.SizeInBytes = ChunkSize; FLocalFileEventInfo& NewEventInfo = TaskReplayInfo.Events.AddDefaulted_GetRef(); NewEventInfo.ChunkIndex = TaskReplayInfo.Chunks.Num() - 1; NewEventInfo.Id = MoveTemp(TempId); EventIndex = TaskReplayInfo.Events.Num() - 1; } FLocalFileEventInfo& EventInfo = TaskReplayInfo.Events[EventIndex]; EventInfo.Group = MoveTemp(GroupValue); EventInfo.Metadata = MoveTemp(MetaValue); EventInfo.Time1 = Time1; EventInfo.Time2 = Time2; EventInfo.SizeInBytes = EventSize; EventInfo.EventDataOffset = TypeOffset + InternalDataOffset; LocalFileAr->Serialize(Writer.GetData(), Writer.TotalSize()); } else { ReplayResult = ELocalFileReplayResult::FileWriter; } }, [this](ELocalFileReplayResult& ReplayResult) { if (ReplayResult == ELocalFileReplayResult::Success) { UpdateCurrentReplayInfo(TaskReplayInfo, EUpdateReplayInfoFlags::None); } else { SetLastError(ReplayResult); } })
```

<a id="sym-1495644"></a>

## FLocalFileNetworkReplayStreamer::AddOrUpdateEvent::__anon41bfecaa0e02

Source/Runtime/NetworkReplayStreaming/LocalFileNetworkReplayStreaming/Private/LocalFileNetworkReplayStreaming.cpp, строка 1297 · function

```
FLocalFileNetworkReplayStreamer::AddOrUpdateEvent::__anon41bfecaa0e02(ELocalFileReplayResult& ReplayResult)
```

Лямбда AST · строки 1297–1447

```
1296 Захват лямбды — [this, Name, Group, TimeInMS, Meta, Data]
1298 Вызывает SCOPE_CYCLE_COUNTER(STAT_LocalReplay_FlushEvent)
1300 Объявляет — FString EventName = Name;
1303 Если (EventName.IsEmpty())
1305   Записывает в EventName значение FGuid::NewGuid().ToString(EGuidFormats::Digits)
1309 Записывает в EventName значение CurrentStreamName + TEXT("_") + EventName
1311 Если (LocalFileAr.IsValid())
1313   Объявляет — int32 EventIndex = INDEX_NONE;
1316   Цикл — for (int32 i=0; i < TaskReplayInfo.Events.Num(); ++i)
1318     Если (TaskReplayInfo.Events[i].Id == EventName)
1320       Записывает в EventIndex значение i
1321       Выходит из ближайшего цикла или switch — break;
1325   Объявляет — TArray<uint8> EncryptedData;
1327   Если (AllowEncryptedWrite())
1329     Вызывает SCOPE_CYCLE_COUNTER(STAT_LocalReplay_EncryptTime)
1331     Если (!EncryptBuffer(Data, EncryptedData, TaskReplayInfo.EncryptionKey))
1333       Вызывает UE_LOGF(LogLocalFileReplay, Warning, "FLocalFileNetworkReplayStreamer::AddOrUpdateEvent - EncryptBuffer failed")
1334       Записывает в ReplayResult значение ELocalFileReplayResult::EncryptBuffer
1335       Завершает вызов без значения
1338   Иначе
1340     Записывает в EncryptedData значение Data
1344   Объявляет — FArrayWriter Writer;
1346   Объявляет — ELocalFileChunkType ChunkType = ELocalFileChunkType::Event;
1347   Операция — Writer << ChunkType
1349   Объявляет — const int64 SavedPos = Writer.Tell();
1351   Объявляет — int32 PlaceholderSize = 0;
1352   Операция — Writer << PlaceholderSize
1354   Объявляет — const int64 MetadataPos = Writer.Tell();
1356   Объявляет — FString TempId = EventName;
1357   Операция — Writer << TempId
1359   Объявляет — FString GroupValue = Group;
1360   Операция — Writer << GroupValue
1362   Объявляет — FString MetaValue = Meta;
1363   Операция — Writer << MetaValue
1365   Объявляет — uint32 Time1 = TimeInMS;
1366   Операция — Writer << Time1
1368   Объявляет — uint32 Time2 = TimeInMS;
1369   Операция — Writer << Time2
1371   Объявляет — int32 EventSize = EncryptedData.Num();
1372   Операция — Writer << EventSize
1374   Объявляет — const int64 InternalDataOffset = Writer.Tell();
1376   Вызывает Writer.Serialize((void*)EncryptedData.GetData(), EncryptedData.Num())
1378   Объявляет — int32 ChunkSize = IntCastChecked<int32>(Writer.Tell() - MetadataPos);
1380   Объявляет — bool bNewChunk = true;
1382   Если (EventIndex == INDEX_NONE)
1385     Вызывает LocalFileAr->Seek(LocalFileAr->TotalSize())
1387   Иначе
1389     Если (ChunkSize > TaskReplayInfo.Chunks[TaskReplayInfo.Events[EventIndex].ChunkIndex].SizeInBytes)
1391       Вызывает LocalFileAr->Seek(TaskReplayInfo.Chunks[TaskReplayInfo.Events[EventIndex].ChunkIndex].TypeOffset)
1394       Записывает в ChunkType значение ELocalFileChunkType::Unknown
1395       Операция — *LocalFileAr << ChunkType
1397       Записывает в TaskReplayInfo.Chunks[TaskReplayInfo.Events[EventIndex].ChunkIndex].ChunkType значение ELocalFileChunkType::Unknown
1399       Вызывает LocalFileAr->Seek(LocalFileAr->TotalSize())
1401     Иначе
1403       Записывает в bNewChunk значение false
1406       Вызывает LocalFileAr->Seek(TaskReplayInfo.Chunks[TaskReplayInfo.Events[EventIndex].ChunkIndex].TypeOffset)
1409       Записывает в ChunkSize значение TaskReplayInfo.Chunks[TaskReplayInfo.Events[EventIndex].ChunkIndex].SizeInBytes
1413   Вызывает Writer.Seek(SavedPos)
1414   Операция — Writer << ChunkSize
1416   Объявляет — const int64 TypeOffset = LocalFileAr->Tell();
1418   Если (bNewChunk)
1420     Объявляет — FLocalFileChunkInfo& ChunkInfo = TaskReplayInfo.Chunks.AddDefaulted_GetRef();
1421     Записывает в ChunkInfo.ChunkType значение ChunkType
1422     Записывает в ChunkInfo.TypeOffset значение TypeOffset
1423     Записывает в ChunkInfo.DataOffset значение TypeOffset + MetadataPos
1424     Записывает в ChunkInfo.SizeInBytes значение ChunkSize
1426     Объявляет — FLocalFileEventInfo& NewEventInfo = TaskReplayInfo.Events.AddDefaulted_GetRef();
1427     Записывает в NewEventInfo.ChunkIndex значение TaskReplayInfo.Chunks.Num() - 1
1428     Записывает в NewEventInfo.Id значение MoveTemp(TempId)
1430     Записывает в EventIndex значение TaskReplayInfo.Events.Num() - 1
1433   Объявляет — FLocalFileEventInfo& EventInfo = TaskReplayInfo.Events[EventIndex];
1434   Записывает в EventInfo.Group значение MoveTemp(GroupValue)
1435   Записывает в EventInfo.Metadata значение MoveTemp(MetaValue)
1436   Записывает в EventInfo.Time1 значение Time1
1437   Записывает в EventInfo.Time2 значение Time2
1438   Записывает в EventInfo.SizeInBytes значение EventSize
1439   Записывает в EventInfo.EventDataOffset значение TypeOffset + InternalDataOffset
1441   Вызывает LocalFileAr->Serialize(Writer.GetData(), Writer.TotalSize())
1443 Иначе
1445   Записывает в ReplayResult значение ELocalFileReplayResult::FileWriter
```

<a id="sym-1495645"></a>

## FLocalFileNetworkReplayStreamer::AddOrUpdateEvent::__anon41bfecaa0f02

Source/Runtime/NetworkReplayStreaming/LocalFileNetworkReplayStreaming/Private/LocalFileNetworkReplayStreaming.cpp, строка 1449 · function

```
FLocalFileNetworkReplayStreamer::AddOrUpdateEvent::__anon41bfecaa0f02(ELocalFileReplayResult& ReplayResult)
```

Лямбда AST · строки 1449–1458

```
1448 Захват лямбды — [this]
1450 Если (ReplayResult == ELocalFileReplayResult::Success)
1452   Вызывает UpdateCurrentReplayInfo(TaskReplayInfo, EUpdateReplayInfoFlags::None)
1454 Иначе
1456   Вызывает SetLastError(ReplayResult)
```

<a id="sym-1495646"></a>

## FLocalFileNetworkReplayStreamer::EnumerateEvents

Source/Runtime/NetworkReplayStreaming/LocalFileNetworkReplayStreaming/Private/LocalFileNetworkReplayStreaming.cpp, строка 1461 · function

```
void FLocalFileNetworkReplayStreamer::EnumerateEvents(const FString & ReplayName,const FString & Group,const int32 UserIndex,const FEnumerateEventsCallback & Delegate)
```

Передаёт управление EnumerateEvents_Internal с аргументами ReplayName, Group, UserIndex, Delegate. Сам вызов записан как отдельная инструкция.

AST · строки 1461–1464

```
1463 Вызывает EnumerateEvents_Internal(ReplayName, Group, UserIndex, Delegate)
```

<a id="sym-1495647"></a>

## FLocalFileNetworkReplayStreamer::EnumerateEvents

Source/Runtime/NetworkReplayStreaming/LocalFileNetworkReplayStreaming/Private/LocalFileNetworkReplayStreaming.cpp, строка 1466 · function

```
void FLocalFileNetworkReplayStreamer::EnumerateEvents(const FString & ReplayName,const FString & Group,const FEnumerateEventsCallback & Delegate)
```

Передаёт управление EnumerateEvents_Internal с аргументами ReplayName, Group, INDEX_NONE, Delegate. Сам вызов записан как отдельная инструкция.

AST · строки 1466–1469

```
1468 Вызывает EnumerateEvents_Internal(ReplayName, Group, INDEX_NONE, Delegate)
```

<a id="sym-1495648"></a>

## FLocalFileNetworkReplayStreamer::EnumerateEvents

Source/Runtime/NetworkReplayStreaming/LocalFileNetworkReplayStreaming/Private/LocalFileNetworkReplayStreaming.cpp, строка 1471 · function

```
void FLocalFileNetworkReplayStreamer::EnumerateEvents(const FString & Group,const FEnumerateEventsCallback & Delegate)
```

AST · строки 1471–1474

```
1473 Вызывает EnumerateEvents_Internal(FString(), Group, INDEX_NONE, Delegate)
```

<a id="sym-1495649"></a>

## FLocalFileNetworkReplayStreamer::EnumerateEvents_Internal

Source/Runtime/NetworkReplayStreaming/LocalFileNetworkReplayStreaming/Private/LocalFileNetworkReplayStreaming.cpp, строка 1476 · function

```
void FLocalFileNetworkReplayStreamer::EnumerateEvents_Internal(const FString & ReplayName,const FString & Group,const int32 UserIndex,const FEnumerateEventsCallback & Delegate)
```

AST · строки 1476–1516

```
1478 Вызывает AddDelegateFileRequestToQueue<FEnumerateEventsCallback, FEnumerateEventsResult>(EQueuedLocalFileRequestType::EnumeratingEvents, Delegate, [this, ReplayName, Group](TLocalFileRequestCommonData<FEnumerateEventsResult>& RequestData) { FString FileName = ReplayName; if (FileName.IsEmpty()) { FileName = CurrentStreamName; } if (!FPaths::FileExists(GetDemoFullFilename(FileName))) { RequestData.DelegateResult.Result = EStreamingOperationResult::ReplayNotFound; } else { // Read stored info for this replay FLocalFileReplayInfo StoredReplayInfo; if (ReadReplayInfo(FileName, StoredReplayInfo)) { for (const FLocalFileEventInfo& EventInfo : StoredReplayInfo.Events) { if (Group.IsEmpty() || (EventInfo.Group == Group)) { int Idx = RequestData.DelegateResult.ReplayEventList.ReplayEvents.AddDefaulted(); FReplayEventListItem& Event = RequestData.DelegateResult.ReplayEventList.ReplayEvents[Idx]; Event.ID = EventInfo.Id; Event.Group = EventInfo.Group; Event.Metadata = EventInfo.Metadata; Event.Time1 = EventInfo.Time1; Event.Time2 = EventInfo.Time2; } } RequestData.DelegateResult.Result = EStreamingOperationResult::Success; } } })
```

<a id="sym-1495650"></a>

## FLocalFileNetworkReplayStreamer::EnumerateEvents_Internal::__anon41bfecaa1002

Source/Runtime/NetworkReplayStreaming/LocalFileNetworkReplayStreaming/Private/LocalFileNetworkReplayStreaming.cpp, строка 1480 · function

```
FLocalFileNetworkReplayStreamer::EnumerateEvents_Internal::__anon41bfecaa1002(TLocalFileRequestCommonData<FEnumerateEventsResult>& RequestData)
```

Лямбда AST · строки 1480–1515

```
1479 Захват лямбды — [this, ReplayName, Group]
1481 Объявляет — FString FileName = ReplayName;
1482 Если (FileName.IsEmpty())
1484   Записывает в FileName значение CurrentStreamName
1487 Если (!FPaths::FileExists(GetDemoFullFilename(FileName)))
1489   Записывает в RequestData.DelegateResult.Result значение EStreamingOperationResult::ReplayNotFound
1491 Иначе
1494   Объявляет — FLocalFileReplayInfo StoredReplayInfo;
1495   Если (ReadReplayInfo(FileName, StoredReplayInfo))
1497     Перебор — for (const FLocalFileEventInfo& EventInfo : StoredReplayInfo.Events)
1499       Если (Group.IsEmpty() || (EventInfo.Group == Group))
1501         Объявляет — int Idx = RequestData.DelegateResult.ReplayEventList.ReplayEvents.AddDefaulted();
1503         Объявляет — FReplayEventListItem& Event = RequestData.DelegateResult.ReplayEventList.ReplayEvents[Idx];
1504         Записывает в Event.ID значение EventInfo.Id
1505         Записывает в Event.Group значение EventInfo.Group
1506         Записывает в Event.Metadata значение EventInfo.Metadata
1507         Записывает в Event.Time1 значение EventInfo.Time1
1508         Записывает в Event.Time2 значение EventInfo.Time2
1512     Записывает в RequestData.DelegateResult.Result значение EStreamingOperationResult::Success
```

<a id="sym-1495651"></a>

## FLocalFileNetworkReplayStreamer::RequestEventData

Source/Runtime/NetworkReplayStreaming/LocalFileNetworkReplayStreaming/Private/LocalFileNetworkReplayStreaming.cpp, строка 1518 · function

```
void FLocalFileNetworkReplayStreamer::RequestEventData(const FString & ReplayName,const FString & EventID,const int32 UserIndex,const FRequestEventDataCallback & Delegate)
```

Передаёт управление RequestEventData_Internal с аргументами ReplayName, EventID, UserIndex, Delegate. Сам вызов записан как отдельная инструкция.

AST · строки 1518–1521

```
1520 Вызывает RequestEventData_Internal(ReplayName, EventID, UserIndex, Delegate)
```

<a id="sym-1495652"></a>

## FLocalFileNetworkReplayStreamer::RequestEventData

Source/Runtime/NetworkReplayStreaming/LocalFileNetworkReplayStreaming/Private/LocalFileNetworkReplayStreaming.cpp, строка 1523 · function

```
void FLocalFileNetworkReplayStreamer::RequestEventData(const FString & ReplayName,const FString & EventID,const FRequestEventDataCallback & Delegate)
```

Передаёт управление RequestEventData_Internal с аргументами ReplayName, EventID, INDEX_NONE, Delegate. Сам вызов записан как отдельная инструкция.

AST · строки 1523–1526

```
1525 Вызывает RequestEventData_Internal(ReplayName, EventID, INDEX_NONE, Delegate)
```

<a id="sym-1495653"></a>

## FLocalFileNetworkReplayStreamer::RequestEventData

Source/Runtime/NetworkReplayStreaming/LocalFileNetworkReplayStreaming/Private/LocalFileNetworkReplayStreaming.cpp, строка 1528 · function

```
void FLocalFileNetworkReplayStreamer::RequestEventData(const FString & EventID,const FRequestEventDataCallback & Delegate)
```

AST · строки 1528–1531

```
1530 Вызывает RequestEventData_Internal(FString(), EventID, INDEX_NONE, Delegate)
```

<a id="sym-1495654"></a>

## FLocalFileNetworkReplayStreamer::RequestEventData_Internal

Source/Runtime/NetworkReplayStreaming/LocalFileNetworkReplayStreaming/Private/LocalFileNetworkReplayStreaming.cpp, строка 1533 · function

```
void FLocalFileNetworkReplayStreamer::RequestEventData_Internal(const FString & ReplayName,const FString & EventID,const int32 UserIndex,const FRequestEventDataCallback & RequestEventDataComplete)
```

AST · строки 1533–1635

```
1535 Вызывает AddDelegateFileRequestToQueue<FRequestEventDataCallback, FRequestEventDataResult>(EQueuedLocalFileRequestType::RequestingEvent, RequestEventDataComplete, [this, ReplayName, EventID](TLocalFileRequestCommonData<FRequestEventDataResult>& RequestData) { SCOPE_CYCLE_COUNTER(STAT_LocalReplay_ReadEvent); FString FileName = ReplayName; if (FileName.IsEmpty()) { // Assume current stream FileName = CurrentStreamName; // But look for name prefix, http streamer expects to pull details from arbitrary streams int32 Idx = INDEX_NONE; if (EventID.FindChar(TEXT('_'), Idx)) { FileName = EventID.Left(Idx); } } const FString FullDemoFilename = GetDemoFullFilename(FileName); if (!FPaths::FileExists(FullDemoFilename)) { RequestData.DelegateResult.Result = EStreamingOperationResult::ReplayNotFound; } else { // Read stored info for this replay FLocalFileReplayInfo StoredReplayInfo; if (ReadReplayInfo(FileName, StoredReplayInfo)) { TSharedPtr<FArchive> LocalFileReader = CreateLocalFileReader(FullDemoFilename); if (LocalFileReader.IsValid()) { bool bEventFound = false; for (const FLocalFileEventInfo& EventInfo : StoredReplayInfo.Events) { if (EventInfo.Id == EventID) { bEventFound = true; LocalFileReader->Seek(EventInfo.EventDataOffset); TArray<uint8> EventData; EventData.AddUninitialized(EventInfo.SizeInBytes); LocalFileReader->Serialize(EventData.GetData(), EventData.Num()); if (StoredReplayInfo.bEncrypted) { if (SupportsEncryption()) { SCOPE_CYCLE_COUNTER(STAT_LocalReplay_DecryptTime); TArray<uint8> PlaintextData; if (!DecryptBuffer(EventData, PlaintextData, StoredReplayInfo.EncryptionKey)) { UE_LOGF(LogLocalFileReplay, Error, "FLocalFileNetworkReplayStreamer::RequestEventData_Internal. DecryptBuffer failed."); RequestData.DelegateResult.Result = EStreamingOperationResult::DecryptFailure; break; } EventData = MoveTemp(PlaintextData); } else { UE_LOGF(LogLocalFileReplay, Error, "FLocalFileNetworkReplayStreamer::RequestEventData_Internal. Encrypted event but streamer does not support encryption."); RequestData.DelegateResult.Result = EStreamingOperationResult::Unsupported; break; } } RequestData.DelegateResult.Result = EStreamingOperationResult::Success; RequestData.DelegateResult.ReplayEventListItem = MoveTemp(EventData); break; } } LocalFileReader = nullptr; // we didn't find the event if (!bEventFound) { RequestData.DelegateResult.Result = EStreamingOperationResult::EventNotFound; } } else { UE_LOGF(LogLocalFileReplay, Error, "FLocalFileNetworkReplayStreamer::RequestEventData_Internal. Unable to read replay file: %ls", *FullDemoFilename); RequestData.DelegateResult.Result = EStreamingOperationResult::Unspecified; } } else { UE_LOGF(LogLocalFileReplay, Error, "FLocalFileNetworkReplayStreamer::RequestEventData_Internal. Failed to read the replay info: %ls", *FileName); RequestData.DelegateResult.Result = EStreamingOperationResult::Unspecified; } } })
```

<a id="sym-1495655"></a>

## FLocalFileNetworkReplayStreamer::RequestEventData_Internal::__anon41bfecaa1102

Source/Runtime/NetworkReplayStreaming/LocalFileNetworkReplayStreaming/Private/LocalFileNetworkReplayStreaming.cpp, строка 1537 · function

```
FLocalFileNetworkReplayStreamer::RequestEventData_Internal::__anon41bfecaa1102(TLocalFileRequestCommonData<FRequestEventDataResult>& RequestData)
```

Лямбда AST · строки 1537–1634

```
1536 Захват лямбды — [this, ReplayName, EventID]
1538 Вызывает SCOPE_CYCLE_COUNTER(STAT_LocalReplay_ReadEvent)
1540 Объявляет — FString FileName = ReplayName;
1541 Если (FileName.IsEmpty())
1544   Записывает в FileName значение CurrentStreamName
1547   Объявляет — int32 Idx = INDEX_NONE;
1548   Если (EventID.FindChar(TEXT('_'), Idx))
1550     Записывает в FileName значение EventID.Left(Idx)
1553 Объявляет — const FString FullDemoFilename = GetDemoFullFilename(FileName);
1554 Если (!FPaths::FileExists(FullDemoFilename))
1556   Записывает в RequestData.DelegateResult.Result значение EStreamingOperationResult::ReplayNotFound
1558 Иначе
1561   Объявляет — FLocalFileReplayInfo StoredReplayInfo;
1562   Если (ReadReplayInfo(FileName, StoredReplayInfo))
1564     Объявляет — TSharedPtr<FArchive> LocalFileReader = CreateLocalFileReader(FullDemoFilename);
1565     Если (LocalFileReader.IsValid())
1567       Объявляет — bool bEventFound = false;
1569       Перебор — for (const FLocalFileEventInfo& EventInfo : StoredReplayInfo.Events)
1571         Если (EventInfo.Id == EventID)
1573           Записывает в bEventFound значение true
1575           Вызывает LocalFileReader->Seek(EventInfo.EventDataOffset)
1577           Объявляет — TArray<uint8> EventData;
1579           Вызывает EventData.AddUninitialized(EventInfo.SizeInBytes)
1580           Вызывает LocalFileReader->Serialize(EventData.GetData(), EventData.Num())
1582           Если (StoredReplayInfo.bEncrypted)
1584             Если (SupportsEncryption())
1586               Вызывает SCOPE_CYCLE_COUNTER(STAT_LocalReplay_DecryptTime)
1588               Объявляет — TArray<uint8> PlaintextData;
1590               Если (!DecryptBuffer(EventData, PlaintextData, StoredReplayInfo.EncryptionKey))
1592                 Вызывает UE_LOGF(LogLocalFileReplay, Error, "FLocalFileNetworkReplayStreamer::RequestEventData_Internal. DecryptBuffer failed.")
1593                 Записывает в RequestData.DelegateResult.Result значение EStreamingOperationResult::DecryptFailure
1594                 Выходит из ближайшего цикла или switch — break;
1597               Записывает в EventData значение MoveTemp(PlaintextData)
1599             Иначе
1601               Вызывает UE_LOGF(LogLocalFileReplay, Error, "FLocalFileNetworkReplayStreamer::RequestEventData_Internal. Encrypted event but streamer does not support encryption.")
1602               Записывает в RequestData.DelegateResult.Result значение EStreamingOperationResult::Unsupported
1603               Выходит из ближайшего цикла или switch — break;
1607           Записывает в RequestData.DelegateResult.Result значение EStreamingOperationResult::Success
1608           Записывает в RequestData.DelegateResult.ReplayEventListItem значение MoveTemp(EventData)
1610           Выходит из ближайшего цикла или switch — break;
1614       Записывает в LocalFileReader значение nullptr
1617       Если (!bEventFound)
1619         Записывает в RequestData.DelegateResult.Result значение EStreamingOperationResult::EventNotFound
1622     Иначе
1624       Вызывает UE_LOGF(LogLocalFileReplay, Error, "FLocalFileNetworkReplayStreamer::RequestEventData_Internal. Unable to read replay file: %ls", *FullDemoFilename)
1625       Записывает в RequestData.DelegateResult.Result значение EStreamingOperationResult::Unspecified
1628   Иначе
1630     Вызывает UE_LOGF(LogLocalFileReplay, Error, "FLocalFileNetworkReplayStreamer::RequestEventData_Internal. Failed to read the replay info: %ls", *FileName)
1631     Записывает в RequestData.DelegateResult.Result значение EStreamingOperationResult::Unspecified
```

<a id="sym-1495656"></a>

## FLocalFileNetworkReplayStreamer::RequestEventGroupData

Source/Runtime/NetworkReplayStreaming/LocalFileNetworkReplayStreaming/Private/LocalFileNetworkReplayStreaming.cpp, строка 1637 · function

```
void FLocalFileNetworkReplayStreamer::RequestEventGroupData(const FString & Group,const FRequestEventGroupDataCallback & Delegate)
```

AST · строки 1637–1640

```
1639 Вызывает RequestEventGroupData(FString(), Group, Delegate)
```

<a id="sym-1495657"></a>

## FLocalFileNetworkReplayStreamer::RequestEventGroupData

Source/Runtime/NetworkReplayStreaming/LocalFileNetworkReplayStreaming/Private/LocalFileNetworkReplayStreaming.cpp, строка 1642 · function

```
void FLocalFileNetworkReplayStreamer::RequestEventGroupData(const FString & ReplayName,const FString & Group,const FRequestEventGroupDataCallback & Delegate)
```

Передаёт управление RequestEventGroupData с аргументами ReplayName, Group, INDEX_NONE, Delegate. Сам вызов записан как отдельная инструкция.

AST · строки 1642–1645

```
1644 Вызывает RequestEventGroupData(ReplayName, Group, INDEX_NONE, Delegate)
```

<a id="sym-1495658"></a>

## FLocalFileNetworkReplayStreamer::RequestEventGroupData

Source/Runtime/NetworkReplayStreaming/LocalFileNetworkReplayStreaming/Private/LocalFileNetworkReplayStreaming.cpp, строка 1647 · function

```
void FLocalFileNetworkReplayStreamer::RequestEventGroupData(const FString & ReplayName,const FString & Group,const int32 UserIndex,const FRequestEventGroupDataCallback & Delegate)
```

AST · строки 1647–1750

```
1649 Вызывает AddDelegateFileRequestToQueue<FRequestEventGroupDataCallback, FRequestEventGroupDataResult>(EQueuedLocalFileRequestType::RequestingEvent, Delegate, [this, ReplayName, Group](TLocalFileRequestCommonData<FRequestEventGroupDataResult>& RequestData) { SCOPE_CYCLE_COUNTER(STAT_LocalReplay_ReadEvent); FString FileName = ReplayName; if (FileName.IsEmpty()) { FileName = CurrentStreamName; } const FString FullDemoFilename = GetDemoFullFilename(FileName); if (!FPaths::FileExists(FullDemoFilename)) { RequestData.DelegateResult.Result = EStreamingOperationResult::ReplayNotFound; } else { // Read stored info for this replay FLocalFileReplayInfo StoredReplayInfo; if (ReadReplayInfo(FileName, StoredReplayInfo)) { TSharedPtr<FArchive> LocalFileReader = CreateLocalFileReader(FullDemoFilename); if (LocalFileReader.IsValid()) { bool bGroupFound = false; for (const FLocalFileEventInfo& EventInfo : StoredReplayInfo.Events) { if (EventInfo.Group == Group) { bGroupFound = true; LocalFileReader->Seek(EventInfo.EventDataOffset); RequestData.DelegateResult.Result = EStreamingOperationResult::Success; FReplayEventListItem& EventItem = RequestData.DelegateResult.ReplayEventListItems.AddDefaulted_GetRef(); EventItem.ID = EventInfo.Id; EventItem.Group = EventInfo.Group; EventItem.Metadata = EventInfo.Metadata; EventItem.Time1 = EventInfo.Time1; EventItem.Time2 = EventInfo.Time2; TArray<uint8> EventData; EventData.AddUninitialized(EventInfo.SizeInBytes); LocalFileReader->Serialize(EventData.GetData(), EventData.Num()); if (StoredReplayInfo.bEncrypted) { if (SupportsEncryption()) { SCOPE_CYCLE_COUNTER(STAT_LocalReplay_DecryptTime); TArray<uint8> PlaintextData; if (!DecryptBuffer(EventData, PlaintextData, StoredReplayInfo.EncryptionKey)) { UE_LOGF(LogLocalFileReplay, Error, "FLocalFileNetworkReplayStreamer::RequestEventData_Internal. DecryptBuffer failed."); RequestData.DelegateResult.Result = EStreamingOperationResult::DecryptFailure; break; } EventData = MoveTemp(PlaintextData); } else { UE_LOGF(LogLocalFileReplay, Error, "FLocalFileNetworkReplayStreamer::RequestEventData_Internal. Encrypted event but streamer does not support encryption."); RequestData.DelegateResult.Result = EStreamingOperationResult::Unsupported; break; } } FRequestEventDataResult& EventDataResult = RequestData.DelegateResult.ReplayEventListResults.AddDefaulted_GetRef(); EventDataResult.Result = EStreamingOperationResult::Success; EventDataResult.ReplayEventListItem = MoveTemp(EventData); } } // we didn't find the group if (!bGroupFound) { RequestData.DelegateResult.Result = EStreamingOperationResult::EventNotFound; } LocalFileReader = nullptr; } else { UE_LOGF(LogLocalFileReplay, Error, "FLocalFileNetworkReplayStreamer::RequestEventData_Internal. Failed to read the replay file: %ls", *FullDemoFilename); RequestData.DelegateResult.Result = EStreamingOperationResult::Unspecified; } } else { UE_LOGF(LogLocalFileReplay, Error, "FLocalFileNetworkReplayStreamer::RequestEventData_Internal. Failed to read the replay info: %ls", *FileName); RequestData.DelegateResult.Result = EStreamingOperationResult::Unspecified; } } })
```

<a id="sym-1495659"></a>

## FLocalFileNetworkReplayStreamer::RequestEventGroupData::__anon41bfecaa1202

Source/Runtime/NetworkReplayStreaming/LocalFileNetworkReplayStreaming/Private/LocalFileNetworkReplayStreaming.cpp, строка 1651 · function

```
FLocalFileNetworkReplayStreamer::RequestEventGroupData::__anon41bfecaa1202(TLocalFileRequestCommonData<FRequestEventGroupDataResult>& RequestData)
```

Лямбда AST · строки 1651–1749

```
1650 Захват лямбды — [this, ReplayName, Group]
1652 Вызывает SCOPE_CYCLE_COUNTER(STAT_LocalReplay_ReadEvent)
1654 Объявляет — FString FileName = ReplayName;
1655 Если (FileName.IsEmpty())
1657   Записывает в FileName значение CurrentStreamName
1660 Объявляет — const FString FullDemoFilename = GetDemoFullFilename(FileName);
1661 Если (!FPaths::FileExists(FullDemoFilename))
1663   Записывает в RequestData.DelegateResult.Result значение EStreamingOperationResult::ReplayNotFound
1665 Иначе
1668   Объявляет — FLocalFileReplayInfo StoredReplayInfo;
1669   Если (ReadReplayInfo(FileName, StoredReplayInfo))
1671     Объявляет — TSharedPtr<FArchive> LocalFileReader = CreateLocalFileReader(FullDemoFilename);
1672     Если (LocalFileReader.IsValid())
1674       Объявляет — bool bGroupFound = false;
1676       Перебор — for (const FLocalFileEventInfo& EventInfo : StoredReplayInfo.Events)
1678         Если (EventInfo.Group == Group)
1680           Записывает в bGroupFound значение true
1682           Вызывает LocalFileReader->Seek(EventInfo.EventDataOffset)
1684           Записывает в RequestData.DelegateResult.Result значение EStreamingOperationResult::Success
1686           Объявляет — FReplayEventListItem& EventItem = RequestData.DelegateResult.ReplayEventListItems.AddDefaulted_GetRef();
1687           Записывает в EventItem.ID значение EventInfo.Id
1688           Записывает в EventItem.Group значение EventInfo.Group
1689           Записывает в EventItem.Metadata значение EventInfo.Metadata
1690           Записывает в EventItem.Time1 значение EventInfo.Time1
1691           Записывает в EventItem.Time2 значение EventInfo.Time2
1693           Объявляет — TArray<uint8> EventData;
1695           Вызывает EventData.AddUninitialized(EventInfo.SizeInBytes)
1696           Вызывает LocalFileReader->Serialize(EventData.GetData(), EventData.Num())
1698           Если (StoredReplayInfo.bEncrypted)
1700             Если (SupportsEncryption())
1702               Вызывает SCOPE_CYCLE_COUNTER(STAT_LocalReplay_DecryptTime)
1704               Объявляет — TArray<uint8> PlaintextData;
1706               Если (!DecryptBuffer(EventData, PlaintextData, StoredReplayInfo.EncryptionKey))
1708                 Вызывает UE_LOGF(LogLocalFileReplay, Error, "FLocalFileNetworkReplayStreamer::RequestEventData_Internal. DecryptBuffer failed.")
1709                 Записывает в RequestData.DelegateResult.Result значение EStreamingOperationResult::DecryptFailure
1710                 Выходит из ближайшего цикла или switch — break;
1713               Записывает в EventData значение MoveTemp(PlaintextData)
1715             Иначе
1717               Вызывает UE_LOGF(LogLocalFileReplay, Error, "FLocalFileNetworkReplayStreamer::RequestEventData_Internal. Encrypted event but streamer does not support encryption.")
1718               Записывает в RequestData.DelegateResult.Result значение EStreamingOperationResult::Unsupported
1719               Выходит из ближайшего цикла или switch — break;
1723           Объявляет — FRequestEventDataResult& EventDataResult = RequestData.DelegateResult.ReplayEventListResults.AddDefaulted_GetRef();
1724           Записывает в EventDataResult.Result значение EStreamingOperationResult::Success
1725           Записывает в EventDataResult.ReplayEventListItem значение MoveTemp(EventData)
1730       Если (!bGroupFound)
1732         Записывает в RequestData.DelegateResult.Result значение EStreamingOperationResult::EventNotFound
1735       Записывает в LocalFileReader значение nullptr
1737     Иначе
1739       Вызывает UE_LOGF(LogLocalFileReplay, Error, "FLocalFileNetworkReplayStreamer::RequestEventData_Internal. Failed to read the replay file: %ls", *FullDemoFilename)
1740       Записывает в RequestData.DelegateResult.Result значение EStreamingOperationResult::Unspecified
1743   Иначе
1745     Вызывает UE_LOGF(LogLocalFileReplay, Error, "FLocalFileNetworkReplayStreamer::RequestEventData_Internal. Failed to read the replay info: %ls", *FileName)
1746     Записывает в RequestData.DelegateResult.Result значение EStreamingOperationResult::Unspecified
```

<a id="sym-1495660"></a>

## FLocalFileNetworkReplayStreamer::SearchEvents

Source/Runtime/NetworkReplayStreaming/LocalFileNetworkReplayStreaming/Private/LocalFileNetworkReplayStreaming.cpp, строка 1752 · function

```
void FLocalFileNetworkReplayStreamer::SearchEvents(const FString & EventGroup,const FSearchEventsCallback & Delegate)
```

AST · строки 1752–1758

```
1754 Вызывает UE_LOGF(LogLocalFileReplay, Log, "FLocalFileNetworkReplayStreamer::SearchEvents is currently unsupported.")
1755 Объявляет — FSearchEventsResult Result;
1756 Записывает в Result.Result значение EStreamingOperationResult::Unsupported
1757 Вызывает Delegate.ExecuteIfBound(Result)
```

<a id="sym-1495661"></a>

## FLocalFileNetworkReplayStreamer::KeepReplay

Source/Runtime/NetworkReplayStreaming/LocalFileNetworkReplayStreaming/Private/LocalFileNetworkReplayStreaming.cpp, строка 1760 · function

```
void FLocalFileNetworkReplayStreamer::KeepReplay(const FString & ReplayName,const bool bKeep,const int32 UserIndex,const FKeepReplayCallback & Delegate)
```

Передаёт управление KeepReplay_Internal с аргументами ReplayName, bKeep, UserIndex, Delegate. Сам вызов записан как отдельная инструкция.

AST · строки 1760–1763

```
1762 Вызывает KeepReplay_Internal(ReplayName, bKeep, UserIndex, Delegate)
```

<a id="sym-1495662"></a>

## FLocalFileNetworkReplayStreamer::KeepReplay

Source/Runtime/NetworkReplayStreaming/LocalFileNetworkReplayStreaming/Private/LocalFileNetworkReplayStreaming.cpp, строка 1765 · function

```
void FLocalFileNetworkReplayStreamer::KeepReplay(const FString & ReplayName,const bool bKeep,const FKeepReplayCallback & Delegate)
```

Передаёт управление KeepReplay_Internal с аргументами ReplayName, bKeep, INDEX_NONE, Delegate. Сам вызов записан как отдельная инструкция.

AST · строки 1765–1768

```
1767 Вызывает KeepReplay_Internal(ReplayName, bKeep, INDEX_NONE, Delegate)
```

<a id="sym-1495663"></a>

## FLocalFileNetworkReplayStreamer::KeepReplay_Internal

Source/Runtime/NetworkReplayStreaming/LocalFileNetworkReplayStreaming/Private/LocalFileNetworkReplayStreaming.cpp, строка 1770 · function

```
void FLocalFileNetworkReplayStreamer::KeepReplay_Internal(const FString & ReplayName,const bool bKeep,const int32 UserIndex,const FKeepReplayCallback & Delegate)
```

AST · строки 1770–1787

```
1772 Вызывает AddDelegateFileRequestToQueue<FKeepReplayCallback, FKeepReplayResult>(EQueuedLocalFileRequestType::KeepReplay, Delegate, [this, ReplayName](TLocalFileRequestCommonData<FKeepReplayResult>& RequestData) { // Replays are kept during streaming so there's no need to explicitly save them. // However, sanity check that what was passed in still exists. if (!FPaths::FileExists(GetDemoFullFilename(ReplayName))) { RequestData.DelegateResult.Result = EStreamingOperationResult::ReplayNotFound; } else { RequestData.DelegateResult.Result = EStreamingOperationResult::Success; RequestData.DelegateResult.NewReplayName = ReplayName; } })
```

<a id="sym-1495664"></a>

## FLocalFileNetworkReplayStreamer::KeepReplay_Internal::__anon41bfecaa1302

Source/Runtime/NetworkReplayStreaming/LocalFileNetworkReplayStreaming/Private/LocalFileNetworkReplayStreaming.cpp, строка 1774 · function

```
FLocalFileNetworkReplayStreamer::KeepReplay_Internal::__anon41bfecaa1302(TLocalFileRequestCommonData<FKeepReplayResult>& RequestData)
```

Лямбда AST · строки 1774–1786

```
1773 Захват лямбды — [this, ReplayName]
1777 Если (!FPaths::FileExists(GetDemoFullFilename(ReplayName)))
1779   Записывает в RequestData.DelegateResult.Result значение EStreamingOperationResult::ReplayNotFound
1781 Иначе
1783   Записывает в RequestData.DelegateResult.Result значение EStreamingOperationResult::Success
1784   Записывает в RequestData.DelegateResult.NewReplayName значение ReplayName
```

<a id="sym-1495665"></a>

## FLocalFileNetworkReplayStreamer::RenameReplayFriendlyName

Source/Runtime/NetworkReplayStreaming/LocalFileNetworkReplayStreaming/Private/LocalFileNetworkReplayStreaming.cpp, строка 1789 · function

```
void FLocalFileNetworkReplayStreamer::RenameReplayFriendlyName(const FString & ReplayName,const FString & NewFriendlyName,const int32 UserIndex,const FRenameReplayCallback & Delegate)
```

Передаёт управление RenameReplayFriendlyName_Internal с аргументами ReplayName, NewFriendlyName, UserIndex, Delegate. Сам вызов записан как отдельная инструкция.

AST · строки 1789–1792

```
1791 Вызывает RenameReplayFriendlyName_Internal(ReplayName, NewFriendlyName, UserIndex, Delegate)
```

<a id="sym-1495666"></a>

## FLocalFileNetworkReplayStreamer::RenameReplayFriendlyName

Source/Runtime/NetworkReplayStreaming/LocalFileNetworkReplayStreaming/Private/LocalFileNetworkReplayStreaming.cpp, строка 1794 · function

```
void FLocalFileNetworkReplayStreamer::RenameReplayFriendlyName(const FString & ReplayName,const FString & NewFriendlyName,const FRenameReplayCallback & Delegate)
```

Передаёт управление RenameReplayFriendlyName_Internal с аргументами ReplayName, NewFriendlyName, INDEX_NONE, Delegate. Сам вызов записан как отдельная инструкция.

AST · строки 1794–1797

```
1796 Вызывает RenameReplayFriendlyName_Internal(ReplayName, NewFriendlyName, INDEX_NONE, Delegate)
```

<a id="sym-1495667"></a>

## FLocalFileNetworkReplayStreamer::RenameReplayFriendlyName_Internal

Source/Runtime/NetworkReplayStreaming/LocalFileNetworkReplayStreaming/Private/LocalFileNetworkReplayStreaming.cpp, строка 1799 · function

```
void FLocalFileNetworkReplayStreamer::RenameReplayFriendlyName_Internal(const FString & ReplayName,const FString & NewFriendlyName,const int32 UserIndex,const FRenameReplayCallback & Delegate)
```

AST · строки 1799–1850

```
1801 Вызывает AddDelegateFileRequestToQueue<FRenameReplayCallback, FRenameReplayResult>(EQueuedLocalFileRequestType::RenameReplayFriendlyName, Delegate, [this, ReplayName, NewFriendlyName](TLocalFileRequestCommonData<FRenameReplayResult>& RequestData) { SCOPE_CYCLE_COUNTER(STAT_LocalReplay_RenameFriendly); const FString& FullReplayName = GetDemoFullFilename(ReplayName); if (!FPaths::FileExists(FullReplayName)) { UE_LOGF(LogLocalFileReplay, Warning, "FLocalFileNetworkReplayStreamer::RenameReplayFriendlyName: Replay does not exist %ls", *ReplayName); RequestData.DelegateResult.Result = EStreamingOperationResult::ReplayNotFound; return; } FLocalFileSerializationInfo SerializationInfo; FLocalFileReplayInfo TempReplayInfo; // Do this inside a scope, to make sure the file archive is closed before continuing. { TSharedPtr<FArchive> LocalFileReader = CreateLocalFileReader(FullReplayName); if (!LocalFileReader.IsValid() || LocalFileReader->TotalSize() <= 0 || !ReadReplayInfo(*LocalFileReader.Get(), TempReplayInfo, SerializationInfo, EReadReplayInfoFlags::None)) { UE_LOGF(LogLocalFileReplay, Warning, "FLocalFileNetworkReplayStreamer::RenameReplayFriendlyName: Failed to read replay info %ls", *ReplayName); return; } if (SerializationInfo.GetLocalFileReplayVersion() < FLocalFileReplayCustomVersion::FixedSizeFriendlyName) { UE_LOGF(LogLocalFileReplay, Warning, "FLocalFileNetworkReplayStreamer::RenameReplayFriendlyName: Replay too old to rename safely %ls", *ReplayName); return; } } TempReplayInfo.FriendlyName = NewFriendlyName; // Do this inside a scope, to make sure the file archive is closed before continuing. { // ensure existing replay is flushed and closed LocalFileAr = nullptr; TSharedPtr<FArchive> LocalFileWriter = CreateLocalFileWriter(FullReplayName); if (!LocalFileWriter.IsValid() || LocalFileWriter->TotalSize() <= 0 || !WriteReplayInfo(*LocalFileWriter.Get(), TempReplayInfo, SerializationInfo)) { UE_LOGF(LogLocalFileReplay, Warning, "FLocalFileNetworkReplayStreamer::RenameReplayFriendlyName: Failed to write replay info %ls", *ReplayName); return; } } RequestData.DelegateResult.Result = EStreamingOperationResult::Success; })
```

<a id="sym-1495668"></a>

## FLocalFileNetworkReplayStreamer::RenameReplayFriendlyName_Internal::__anon41bfecaa1402

Source/Runtime/NetworkReplayStreaming/LocalFileNetworkReplayStreaming/Private/LocalFileNetworkReplayStreaming.cpp, строка 1803 · function

```
FLocalFileNetworkReplayStreamer::RenameReplayFriendlyName_Internal::__anon41bfecaa1402(TLocalFileRequestCommonData<FRenameReplayResult>& RequestData)
```

Лямбда AST · строки 1803–1849

```
1802 Захват лямбды — [this, ReplayName, NewFriendlyName]
1804 Вызывает SCOPE_CYCLE_COUNTER(STAT_LocalReplay_RenameFriendly)
1806 Объявляет — const FString& FullReplayName = GetDemoFullFilename(ReplayName);
1807 Если (!FPaths::FileExists(FullReplayName))
1809   Вызывает UE_LOGF(LogLocalFileReplay, Warning, "FLocalFileNetworkReplayStreamer::RenameReplayFriendlyName: Replay does not exist %ls", *ReplayName)
1810   Записывает в RequestData.DelegateResult.Result значение EStreamingOperationResult::ReplayNotFound
1811   Завершает вызов без значения
1814 Объявляет — FLocalFileSerializationInfo SerializationInfo;
1815 Объявляет — FLocalFileReplayInfo TempReplayInfo;
1819 Объявляет — TSharedPtr<FArchive> LocalFileReader = CreateLocalFileReader(FullReplayName);
1820 Если (!LocalFileReader.IsValid() || LocalFileReader->TotalSize() <= 0 || !ReadReplayInfo(*LocalFileReader.Get(), TempReplayInfo, SerializationInfo, EReadReplayInfoFlags::None))
1822   Вызывает UE_LOGF(LogLocalFileReplay, Warning, "FLocalFileNetworkReplayStreamer::RenameReplayFriendlyName: Failed to read replay info %ls", *ReplayName)
1823   Завершает вызов без значения
1826 Если (SerializationInfo.GetLocalFileReplayVersion() < FLocalFileReplayCustomVersion::FixedSizeFriendlyName)
1828   Вызывает UE_LOGF(LogLocalFileReplay, Warning, "FLocalFileNetworkReplayStreamer::RenameReplayFriendlyName: Replay too old to rename safely %ls", *ReplayName)
1829   Завершает вызов без значения
1833 Записывает в TempReplayInfo.FriendlyName значение NewFriendlyName
1838 Записывает в LocalFileAr значение nullptr
1840 Объявляет — TSharedPtr<FArchive> LocalFileWriter = CreateLocalFileWriter(FullReplayName);
1841 Если (!LocalFileWriter.IsValid() || LocalFileWriter->TotalSize() <= 0 || !WriteReplayInfo(*LocalFileWriter.Get(), TempReplayInfo, SerializationInfo))
1843   Вызывает UE_LOGF(LogLocalFileReplay, Warning, "FLocalFileNetworkReplayStreamer::RenameReplayFriendlyName: Failed to write replay info %ls", *ReplayName)
1844   Завершает вызов без значения
1848 Записывает в RequestData.DelegateResult.Result значение EStreamingOperationResult::Success
```

<a id="sym-1495669"></a>

## FLocalFileNetworkReplayStreamer::RenameReplay

Source/Runtime/NetworkReplayStreaming/LocalFileNetworkReplayStreaming/Private/LocalFileNetworkReplayStreaming.cpp, строка 1852 · function

```
void FLocalFileNetworkReplayStreamer::RenameReplay(const FString & ReplayName,const FString & NewName,const int32 UserIndex,const FRenameReplayCallback & Delegate)
```

Передаёт управление RenameReplay_Internal с аргументами ReplayName, NewName, UserIndex, Delegate. Сам вызов записан как отдельная инструкция.

AST · строки 1852–1855

```
1854 Вызывает RenameReplay_Internal(ReplayName, NewName, UserIndex, Delegate)
```

<a id="sym-1495670"></a>

## FLocalFileNetworkReplayStreamer::RenameReplay

Source/Runtime/NetworkReplayStreaming/LocalFileNetworkReplayStreaming/Private/LocalFileNetworkReplayStreaming.cpp, строка 1857 · function

```
void FLocalFileNetworkReplayStreamer::RenameReplay(const FString & ReplayName,const FString & NewName,const FRenameReplayCallback & Delegate)
```

Передаёт управление RenameReplay_Internal с аргументами ReplayName, NewName, INDEX_NONE, Delegate. Сам вызов записан как отдельная инструкция.

AST · строки 1857–1860

```
1859 Вызывает RenameReplay_Internal(ReplayName, NewName, INDEX_NONE, Delegate)
```

<a id="sym-1495671"></a>

## FLocalFileNetworkReplayStreamer::RenameReplay_Internal

Source/Runtime/NetworkReplayStreaming/LocalFileNetworkReplayStreaming/Private/LocalFileNetworkReplayStreaming.cpp, строка 1862 · function

```
void FLocalFileNetworkReplayStreamer::RenameReplay_Internal(const FString & ReplayName,const FString & NewName,const int32 UserIndex,const FRenameReplayCallback & Delegate)
```

AST · строки 1862–1897

```
1864 Вызывает AddDelegateFileRequestToQueue<FRenameReplayCallback, FRenameReplayResult>(EQueuedLocalFileRequestType::RenameReplay, Delegate, [this, ReplayName, NewName](TLocalFileRequestCommonData<FRenameReplayResult>& RequestData) { SCOPE_CYCLE_COUNTER(STAT_LocalReplay_Rename); const FString& FullReplayName = GetDemoFullFilename(ReplayName); if (!FPaths::FileExists(FullReplayName)) { UE_LOGF(LogLocalFileReplay, Warning, "FLocalFileNetworkReplayStreamer::RenameReplay: Replay does not exist (old %ls new %ls)", *ReplayName, *NewName); RequestData.DelegateResult.Result = EStreamingOperationResult::ReplayNotFound; return; } const FString& NewReplayName = GetDemoFullFilename(NewName); FString NewReplayBaseName = FPaths::GetBaseFilename(NewReplayName); NewReplayBaseName.RemoveFromEnd(FNetworkReplayStreaming::GetReplayFileExtension()); // Sanity check to make sure the input name isn't changing directories. if (NewName != NewReplayBaseName) { UE_LOGF(LogLocalFileReplay, Warning, "FLocalFileNetworkReplayStreamer::RenameReplay: Path separator characters present in replay (old %ls new %ls)", *ReplayName, *NewName); return; } if (!IFileManager::Get().Move(*NewReplayName, *FullReplayName, /* bReplace= */ false)) { UE_LOGF(LogLocalFileReplay, Warning, "FLocalFileNetworkReplayStreamer::RenameReplay: Failed to rename replay (old %ls new %ls)", *ReplayName, *NewName); return; } RequestData.DelegateResult.Result = EStreamingOperationResult::Success; })
```

<a id="sym-1495672"></a>

## FLocalFileNetworkReplayStreamer::RenameReplay_Internal::__anon41bfecaa1502

Source/Runtime/NetworkReplayStreaming/LocalFileNetworkReplayStreaming/Private/LocalFileNetworkReplayStreaming.cpp, строка 1866 · function

```
FLocalFileNetworkReplayStreamer::RenameReplay_Internal::__anon41bfecaa1502(TLocalFileRequestCommonData<FRenameReplayResult>& RequestData)
```

Лямбда AST · строки 1866–1896

```
1865 Захват лямбды — [this, ReplayName, NewName]
1867 Вызывает SCOPE_CYCLE_COUNTER(STAT_LocalReplay_Rename)
1869 Объявляет — const FString& FullReplayName = GetDemoFullFilename(ReplayName);
1870 Если (!FPaths::FileExists(FullReplayName))
1872   Вызывает UE_LOGF(LogLocalFileReplay, Warning, "FLocalFileNetworkReplayStreamer::RenameReplay: Replay does not exist (old %ls new %ls)", *ReplayName, *NewName)
1873   Записывает в RequestData.DelegateResult.Result значение EStreamingOperationResult::ReplayNotFound
1874   Завершает вызов без значения
1877 Объявляет — const FString& NewReplayName = GetDemoFullFilename(NewName);
1879 Объявляет — FString NewReplayBaseName = FPaths::GetBaseFilename(NewReplayName);
1880 Вызывает NewReplayBaseName.RemoveFromEnd(FNetworkReplayStreaming::GetReplayFileExtension())
1883 Если (NewName != NewReplayBaseName)
1885   Вызывает UE_LOGF(LogLocalFileReplay, Warning, "FLocalFileNetworkReplayStreamer::RenameReplay: Path separator characters present in replay (old %ls new %ls)", *ReplayName, *NewName)
1886   Завершает вызов без значения
1889 Если (!IFileManager::Get().Move(*NewReplayName, *FullReplayName, /* bReplace= */ false))
1891   Вызывает UE_LOGF(LogLocalFileReplay, Warning, "FLocalFileNetworkReplayStreamer::RenameReplay: Failed to rename replay (old %ls new %ls)", *ReplayName, *NewName)
1892   Завершает вызов без значения
1895 Записывает в RequestData.DelegateResult.Result значение EStreamingOperationResult::Success
```

<a id="sym-1495673"></a>

## FLocalFileNetworkReplayStreamer::GetCheckpointArchive

Source/Runtime/NetworkReplayStreaming/LocalFileNetworkReplayStreaming/Private/LocalFileNetworkReplayStreaming.cpp, строка 1899 · function

```
FArchive * FLocalFileNetworkReplayStreamer::GetCheckpointArchive()
```

Применяет унарный оператор & к CheckpointAr и возвращает результат.

AST · строки 1899–1902

```
1901 Возвращает &CheckpointAr
```

<a id="sym-1495674"></a>

## FLocalFileNetworkReplayStreamer::FlushStream

Source/Runtime/NetworkReplayStreaming/LocalFileNetworkReplayStreaming/Private/LocalFileNetworkReplayStreaming.cpp, строка 1904 · function

```
void FLocalFileNetworkReplayStreamer::FlushStream(const uint32 TimeInMS)
```

AST с фрагментами · строки 1904–2063

```
1906 Вызывает check( StreamAr.IsSaving() )
1908 Если (IsFileRequestPendingOrInProgress(EQueuedLocalFileRequestType::WriteHeader))
1911   Вызывает UE_LOGF( LogLocalFileReplay, Warning, "FLocalFileNetworkReplayStreamer::FlushStream. Waiting on header upload." )
1912   Завершает вызов без значения
1915 Если (StreamAr.TotalSize() == 0)
1918   Завершает вызов без значения
1921 Записывает в StreamTimeRange.Max значение TimeInMS
1923 Объявляет — const uint32 StreamChunkStartMS = StreamTimeRange.Min;
1924 Объявляет — const uint32 StreamChunkEndMS = StreamTimeRange.Max;
1926 Записывает в StreamTimeRange.Min значение StreamTimeRange.Max
1928 Объявляет — const int32 TotalLengthInMS = CurrentReplayInfo.LengthInMS;
1931 Вызывает UE_LOG(LogLocalFileReplay, Verbose, TEXT("FLocalFileNetworkReplayStreamer::FlushStream. StreamChunkIndex: %i, Size: %" INT64_FMT), StreamChunkIndex, StreamAr.TotalSize())
1933 Вызывает AddGenericRequestToQueue<ELocalFileReplayResult>(EQueuedLocalFileRequestType::WritingStream, [this, StreamChunkStartMS, StreamChunkEndMS, TotalLengthInMS, StreamData = MoveTemp(StreamAr.Buffer)](ELocalFileReplayResult& ReplayResult) mutable { SCOPE_CYCLE_COUNTER(STAT_LocalReplay_FlushStream); if (LocalFileAr.IsValid()) { LocalFileAr->Seek(LocalFileAr->TotalSize()); int32 SizeInMemory = StreamData.Num(); TArray<uint8> CompressedData; if (SupportsCompression()) { SCOPE_CYCLE_COUNTER(STAT_LocalReplay_CompressTime); if (!CompressBuffer(StreamData, CompressedData)) { UE_LOGF(LogLocalFileReplay, Warning, "FLocalFileNetworkReplayStreamer::FlushStream - CompressBuffer failed"); ReplayResult = ELocalFileReplayResult::CompressBuffer; return; } } else { CompressedData = MoveTemp(StreamData); } TArray<uint8> EncryptedData; if (AllowEncryptedWrite()) { SCOPE_CYCLE_COUNTER(STAT_LocalReplay_EncryptTime); if (!EncryptBuffer(CompressedData, EncryptedData, TaskReplayInfo.EncryptionKey)) { UE_LOGF(LogLocalFileReplay, Warning, "FLocalFileNetworkReplayStreamer::FlushStream - EncryptBuffer failed"); ReplayResult = ELocalFileReplayResult::EncryptBuffer; return; } } else { EncryptedData = MoveTemp(CompressedData); } // flush chunk to disk if (EncryptedData.Num() > 0) { const int64 TypeOffset = LocalFileAr->Tell(); ELocalFileChunkType ChunkType = ELocalFileChunkType::ReplayData; *LocalFileAr << ChunkType; const int64 SavedPos = LocalFileAr->Tell(); int32 PlaceholderSize = 0; *LocalFileAr << PlaceholderSize; const int64 MetadataPos = LocalFileAr->Tell(); uint32 Time1 = StreamChunkStartMS; *LocalFileAr << Time1; uint32 Time2 = StreamChunkEndMS; *LocalFileAr << Time2; int32 SizeOnDisk = EncryptedData.Num(); *LocalFileAr << SizeOnDisk; *LocalFileAr << SizeInMemory; const int64 ReplayDataOffset = LocalFileAr->Tell(); LocalFileAr->Serialize((void*)EncryptedData.GetData(), EncryptedData.Num()); int32 ChunkSize = IntCastChecked<int32>(LocalFileAr->Tell() - MetadataPos); LocalFileAr->Seek(SavedPos); *LocalFileAr << ChunkSize; FLocalFileChunkInfo& ChunkInfo = TaskReplayInfo.Chunks.AddDefaulted_GetRef(); ChunkInfo.ChunkType = ChunkType; ChunkInfo.TypeOffset = TypeOffset; ChunkInfo.DataOffset = MetadataPos; ChunkInfo.SizeInBytes = ChunkSize; FLocalFileReplayDataInfo& DataInfo = TaskReplayInfo.DataChunks.AddDefaulted_GetRef(); DataInfo.ChunkIndex = TaskReplayInfo.Chunks.Num() - 1; DataInfo.Time1 = Time1; DataInfo.Time2 = Time2; DataInfo.SizeInBytes = SizeOnDisk; DataInfo.MemorySizeInBytes = SizeInMemory; DataInfo.ReplayDataOffset = ReplayDataOffset; DataInfo.StreamOffset = TaskReplayInfo.TotalDataSizeInBytes; TaskReplayInfo.TotalDataSizeInBytes += DataInfo.MemorySizeInBytes; } TaskReplayInfo.LengthInMS = TotalLengthInMS; WriteReplayInfo(*LocalFileAr.Get(), TaskReplayInfo); } else { ReplayResult = ELocalFileReplayResult::FileWriter; } }, [this](ELocalFileReplayResult& ReplayResult) { if (ReplayResult == ELocalFileReplayResult::Success) { UpdateCurrentReplayInfo(TaskReplayInfo, EUpdateReplayInfoFlags::None); } else { UE_LOGF(LogLocalFileReplay, Error, "FLocalFileNetworkReplayStreamer::FlushStream failed."); SetLastError(ReplayResult); } })
2055 Вызывает StreamAr.Reset()
2058 Записывает в StreamTimeRange.Min значение StreamTimeRange.Max
2060 Операция — StreamChunkIndex++
2062 Записывает в LastChunkTime значение FPlatformTime::Seconds()
```

<a id="sym-1495675"></a>

## FLocalFileNetworkReplayStreamer::FlushStream::__anon41bfecaa1602

Source/Runtime/NetworkReplayStreaming/LocalFileNetworkReplayStreaming/Private/LocalFileNetworkReplayStreaming.cpp, строка 1935 · function

```
FLocalFileNetworkReplayStreamer::FlushStream::__anon41bfecaa1602(ELocalFileReplayResult& ReplayResult)
```

Лямбда AST · строки 1935–2041

```
1934 Захват лямбды — [this, StreamChunkStartMS, StreamChunkEndMS, TotalLengthInMS, StreamData = MoveTemp(StreamAr.Buffer)]
1936 Вызывает SCOPE_CYCLE_COUNTER(STAT_LocalReplay_FlushStream)
1938 Если (LocalFileAr.IsValid())
1940   Вызывает LocalFileAr->Seek(LocalFileAr->TotalSize())
1942   Объявляет — int32 SizeInMemory = StreamData.Num();
1944   Объявляет — TArray<uint8> CompressedData;
1946   Если (SupportsCompression())
1948     Вызывает SCOPE_CYCLE_COUNTER(STAT_LocalReplay_CompressTime)
1950     Если (!CompressBuffer(StreamData, CompressedData))
1952       Вызывает UE_LOGF(LogLocalFileReplay, Warning, "FLocalFileNetworkReplayStreamer::FlushStream - CompressBuffer failed")
1953       Записывает в ReplayResult значение ELocalFileReplayResult::CompressBuffer
1954       Завершает вызов без значения
1957   Иначе
1959     Записывает в CompressedData значение MoveTemp(StreamData)
1962   Объявляет — TArray<uint8> EncryptedData;
1964   Если (AllowEncryptedWrite())
1966     Вызывает SCOPE_CYCLE_COUNTER(STAT_LocalReplay_EncryptTime)
1968     Если (!EncryptBuffer(CompressedData, EncryptedData, TaskReplayInfo.EncryptionKey))
1970       Вызывает UE_LOGF(LogLocalFileReplay, Warning, "FLocalFileNetworkReplayStreamer::FlushStream - EncryptBuffer failed")
1971       Записывает в ReplayResult значение ELocalFileReplayResult::EncryptBuffer
1972       Завершает вызов без значения
1975   Иначе
1977     Записывает в EncryptedData значение MoveTemp(CompressedData)
1981   Если (EncryptedData.Num() > 0)
1983     Объявляет — const int64 TypeOffset = LocalFileAr->Tell();
1985     Объявляет — ELocalFileChunkType ChunkType = ELocalFileChunkType::ReplayData;
1986     Операция — *LocalFileAr << ChunkType
1988     Объявляет — const int64 SavedPos = LocalFileAr->Tell();
1990     Объявляет — int32 PlaceholderSize = 0;
1991     Операция — *LocalFileAr << PlaceholderSize
1993     Объявляет — const int64 MetadataPos = LocalFileAr->Tell();
1995     Объявляет — uint32 Time1 = StreamChunkStartMS;
1996     Операция — *LocalFileAr << Time1
1998     Объявляет — uint32 Time2 = StreamChunkEndMS;
1999     Операция — *LocalFileAr << Time2
2001     Объявляет — int32 SizeOnDisk = EncryptedData.Num();
2002     Операция — *LocalFileAr << SizeOnDisk
2004     Операция — *LocalFileAr << SizeInMemory
2006     Объявляет — const int64 ReplayDataOffset = LocalFileAr->Tell();
2008     Вызывает LocalFileAr->Serialize((void*)EncryptedData.GetData(), EncryptedData.Num())
2010     Объявляет — int32 ChunkSize = IntCastChecked<int32>(LocalFileAr->Tell() - MetadataPos);
2012     Вызывает LocalFileAr->Seek(SavedPos)
2013     Операция — *LocalFileAr << ChunkSize
2015     Объявляет — FLocalFileChunkInfo& ChunkInfo = TaskReplayInfo.Chunks.AddDefaulted_GetRef();
2016     Записывает в ChunkInfo.ChunkType значение ChunkType
2017     Записывает в ChunkInfo.TypeOffset значение TypeOffset
2018     Записывает в ChunkInfo.DataOffset значение MetadataPos
2019     Записывает в ChunkInfo.SizeInBytes значение ChunkSize
2021     Объявляет — FLocalFileReplayDataInfo& DataInfo = TaskReplayInfo.DataChunks.AddDefaulted_GetRef();
2022     Записывает в DataInfo.ChunkIndex значение TaskReplayInfo.Chunks.Num() - 1
2023     Записывает в DataInfo.Time1 значение Time1
2024     Записывает в DataInfo.Time2 значение Time2
2025     Записывает в DataInfo.SizeInBytes значение SizeOnDisk
2026     Записывает в DataInfo.MemorySizeInBytes значение SizeInMemory
2027     Записывает в DataInfo.ReplayDataOffset значение ReplayDataOffset
2028     Записывает в DataInfo.StreamOffset значение TaskReplayInfo.TotalDataSizeInBytes
2030     Обновляет TaskReplayInfo.TotalDataSizeInBytes операцией += с DataInfo.MemorySizeInBytes
2033   Записывает в TaskReplayInfo.LengthInMS значение TotalLengthInMS
2035   Вызывает WriteReplayInfo(*LocalFileAr.Get(), TaskReplayInfo)
2037 Иначе
2039   Записывает в ReplayResult значение ELocalFileReplayResult::FileWriter
```

<a id="sym-1495676"></a>

## FLocalFileNetworkReplayStreamer::FlushStream::__anon41bfecaa1702

Source/Runtime/NetworkReplayStreaming/LocalFileNetworkReplayStreaming/Private/LocalFileNetworkReplayStreaming.cpp, строка 2043 · function

```
FLocalFileNetworkReplayStreamer::FlushStream::__anon41bfecaa1702(ELocalFileReplayResult& ReplayResult)
```

Лямбда AST · строки 2043–2053

```
2042 Захват лямбды — [this]
2044 Если (ReplayResult == ELocalFileReplayResult::Success)
2046   Вызывает UpdateCurrentReplayInfo(TaskReplayInfo, EUpdateReplayInfoFlags::None)
2048 Иначе
2050   Вызывает UE_LOGF(LogLocalFileReplay, Error, "FLocalFileNetworkReplayStreamer::FlushStream failed.")
2051   Вызывает SetLastError(ReplayResult)
```

<a id="sym-1495677"></a>

## FLocalFileNetworkReplayStreamer::FlushCheckpoint

Source/Runtime/NetworkReplayStreaming/LocalFileNetworkReplayStreaming/Private/LocalFileNetworkReplayStreaming.cpp, строка 2065 · function

```
void FLocalFileNetworkReplayStreamer::FlushCheckpoint(const uint32 TimeInMS)
```

AST · строки 2065–2078

```
2067 Если (CheckpointAr.TotalSize() == 0)
2069   Вызывает UE_LOGF( LogLocalFileReplay, Warning, "FLocalFileNetworkReplayStreamer::FlushCheckpoint. Checkpoint is empty." )
2070   Завершает вызов без значения
2074 Вызывает FlushStream(TimeInMS)
2077 Вызывает FlushCheckpointInternal(TimeInMS)
```

<a id="sym-1495678"></a>

## FLocalFileNetworkReplayStreamer::FlushCheckpointInternal

Source/Runtime/NetworkReplayStreaming/LocalFileNetworkReplayStreaming/Private/LocalFileNetworkReplayStreaming.cpp, строка 2080 · function

```
void FLocalFileNetworkReplayStreamer::FlushCheckpointInternal(const uint32 TimeInMS)
```

AST · строки 2080–2226

```
2082 Если (StreamerState != EReplayStreamerState::Recording || CheckpointAr.TotalSize() == 0)
2085   Вызывает CheckpointAr.Buffer.Empty()
2086   Вызывает CheckpointAr.Seek(0)
2087   Завершает вызов без значения
2090 Объявляет — const int32 TotalLengthInMS = CurrentReplayInfo.LengthInMS;
2091 Объявляет — const uint32 CheckpointTimeInMS = StreamTimeRange.Max;
2093 Вызывает AddGenericRequestToQueue<ELocalFileReplayResult>(EQueuedLocalFileRequestType::WritingCheckpoint, [this, CheckpointTimeInMS, TotalLengthInMS, CheckpointData=MoveTemp(CheckpointAr.Buffer)](ELocalFileReplayResult& ReplayResult) mutable { SCOPE_CYCLE_COUNTER(STAT_LocalReplay_FlushCheckpoint); const int32 DataChunkIndex = TaskReplayInfo.DataChunks.Num(); const int32 CheckpointIndex = TaskReplayInfo.Checkpoints.Num(); if (LocalFileAr.IsValid()) { LocalFileAr->Seek(LocalFileAr->TotalSize()); TArray<uint8> CompressedData; if (SupportsCompression()) { SCOPE_CYCLE_COUNTER(STAT_LocalReplay_CompressTime); if (!CompressBuffer(CheckpointData, CompressedData)) { UE_LOGF(LogLocalFileReplay, Warning, "FLocalFileNetworkReplayStreamer::FlushStream - CompressBuffer failed"); ReplayResult = ELocalFileReplayResult::CompressBuffer; return; } } else { CompressedData = MoveTemp(CheckpointData); } TArray<uint8> EncryptedData; if (AllowEncryptedWrite()) { SCOPE_CYCLE_COUNTER(STAT_LocalReplay_EncryptTime); if (!EncryptBuffer(CompressedData, EncryptedData, TaskReplayInfo.EncryptionKey)) { UE_LOGF(LogLocalFileReplay, Warning, "FLocalFileNetworkReplayStreamer::FlushStream - EncryptBuffer failed"); ReplayResult = ELocalFileReplayResult::EncryptBuffer; return; } } else { EncryptedData = MoveTemp(CompressedData); } // flush checkpoint if (EncryptedData.Num() > 0) { const int64 TypeOffset = LocalFileAr->Tell(); ELocalFileChunkType ChunkType = ELocalFileChunkType::Checkpoint; *LocalFileAr << ChunkType; const int64 SavedPos = LocalFileAr->Tell(); int32 PlaceholderSize = 0; *LocalFileAr << PlaceholderSize; const int64 MetadataPos = LocalFileAr->Tell(); FString Id = FString::Printf(TEXT("checkpoint%ld"), CheckpointIndex); *LocalFileAr << Id; FString Group = "checkpoint"; *LocalFileAr << Group; FString Metadata = FString::Printf(TEXT("%ld"), DataChunkIndex); *LocalFileAr << Metadata; uint32 Time1 = CheckpointTimeInMS; *LocalFileAr << Time1; uint32 Time2 = CheckpointTimeInMS; *LocalFileAr << Time2; int32 CheckpointSize = EncryptedData.Num(); *LocalFileAr << CheckpointSize; const int64 EventDataOffset = LocalFileAr->Tell(); LocalFileAr->Serialize((void*)EncryptedData.GetData(), EncryptedData.Num()); int32 ChunkSize = IntCastChecked<int32>(LocalFileAr->Tell() - MetadataPos); LocalFileAr->Seek(SavedPos); *LocalFileAr << ChunkSize; FLocalFileChunkInfo& ChunkInfo = TaskReplayInfo.Chunks.AddDefaulted_GetRef(); ChunkInfo.ChunkType = ChunkType; ChunkInfo.TypeOffset = TypeOffset; ChunkInfo.DataOffset = MetadataPos; ChunkInfo.SizeInBytes = ChunkSize; FLocalFileEventInfo& CheckpointInfo = TaskReplayInfo.Checkpoints.AddDefaulted_GetRef(); CheckpointInfo.ChunkIndex = TaskReplayInfo.Chunks.Num() - 1; CheckpointInfo.Id = MoveTemp(Id); CheckpointInfo.Group = MoveTemp(Group); CheckpointInfo.Metadata = MoveTemp(Metadata); CheckpointInfo.Time1 = Time1; CheckpointInfo.Time2 = Time2; CheckpointInfo.SizeInBytes = CheckpointSize; CheckpointInfo.EventDataOffset = EventDataOffset; } } else { ReplayResult = ELocalFileReplayResult::FileWriter; return; } TaskReplayInfo.LengthInMS = TotalLengthInMS; WriteReplayInfo(*LocalFileAr.Get(), TaskReplayInfo); }, [this](ELocalFileReplayResult& ReplayResult) { if (ReplayResult == ELocalFileReplayResult::Success) { UpdateCurrentReplayInfo(TaskReplayInfo, EUpdateReplayInfoFlags::None); } else { UE_LOGF(LogLocalFileReplay, Error, "FLocalFileNetworkReplayStreamer::FlushCheckpointInternal failed."); SetLastError(ReplayResult); } })
2224 Вызывает CheckpointAr.Buffer.Reset()
2225 Вызывает CheckpointAr.Seek(0)
```

<a id="sym-1495679"></a>

## FLocalFileNetworkReplayStreamer::FlushCheckpointInternal::__anon41bfecaa1802

Source/Runtime/NetworkReplayStreaming/LocalFileNetworkReplayStreaming/Private/LocalFileNetworkReplayStreaming.cpp, строка 2095 · function

```
FLocalFileNetworkReplayStreamer::FlushCheckpointInternal::__anon41bfecaa1802(ELocalFileReplayResult& ReplayResult)
```

Лямбда AST · строки 2095–2210

```
2094 Захват лямбды — [this, CheckpointTimeInMS, TotalLengthInMS, CheckpointData=MoveTemp(CheckpointAr.Buffer)]
2096 Вызывает SCOPE_CYCLE_COUNTER(STAT_LocalReplay_FlushCheckpoint)
2098 Объявляет — const int32 DataChunkIndex = TaskReplayInfo.DataChunks.Num();
2099 Объявляет — const int32 CheckpointIndex = TaskReplayInfo.Checkpoints.Num();
2101 Если (LocalFileAr.IsValid())
2103   Вызывает LocalFileAr->Seek(LocalFileAr->TotalSize())
2105   Объявляет — TArray<uint8> CompressedData;
2107   Если (SupportsCompression())
2109     Вызывает SCOPE_CYCLE_COUNTER(STAT_LocalReplay_CompressTime)
2111     Если (!CompressBuffer(CheckpointData, CompressedData))
2113       Вызывает UE_LOGF(LogLocalFileReplay, Warning, "FLocalFileNetworkReplayStreamer::FlushStream - CompressBuffer failed")
2114       Записывает в ReplayResult значение ELocalFileReplayResult::CompressBuffer
2115       Завершает вызов без значения
2118   Иначе
2120     Записывает в CompressedData значение MoveTemp(CheckpointData)
2123   Объявляет — TArray<uint8> EncryptedData;
2125   Если (AllowEncryptedWrite())
2127     Вызывает SCOPE_CYCLE_COUNTER(STAT_LocalReplay_EncryptTime)
2129     Если (!EncryptBuffer(CompressedData, EncryptedData, TaskReplayInfo.EncryptionKey))
2131       Вызывает UE_LOGF(LogLocalFileReplay, Warning, "FLocalFileNetworkReplayStreamer::FlushStream - EncryptBuffer failed")
2132       Записывает в ReplayResult значение ELocalFileReplayResult::EncryptBuffer
2133       Завершает вызов без значения
2136   Иначе
2138     Записывает в EncryptedData значение MoveTemp(CompressedData)
2142   Если (EncryptedData.Num() > 0)
2144     Объявляет — const int64 TypeOffset = LocalFileAr->Tell();
2146     Объявляет — ELocalFileChunkType ChunkType = ELocalFileChunkType::Checkpoint;
2147     Операция — *LocalFileAr << ChunkType
2149     Объявляет — const int64 SavedPos = LocalFileAr->Tell();
2151     Объявляет — int32 PlaceholderSize = 0;
2152     Операция — *LocalFileAr << PlaceholderSize
2154     Объявляет — const int64 MetadataPos = LocalFileAr->Tell();
2156     Объявляет — FString Id = FString::Printf(TEXT("checkpoint%ld"), CheckpointIndex);
2157     Операция — *LocalFileAr << Id
2159     Объявляет — FString Group = "checkpoint";
2160     Операция — *LocalFileAr << Group
2162     Объявляет — FString Metadata = FString::Printf(TEXT("%ld"), DataChunkIndex);
2163     Операция — *LocalFileAr << Metadata
2165     Объявляет — uint32 Time1 = CheckpointTimeInMS;
2166     Операция — *LocalFileAr << Time1
2168     Объявляет — uint32 Time2 = CheckpointTimeInMS;
2169     Операция — *LocalFileAr << Time2
2171     Объявляет — int32 CheckpointSize = EncryptedData.Num();
2172     Операция — *LocalFileAr << CheckpointSize
2174     Объявляет — const int64 EventDataOffset = LocalFileAr->Tell();
2176     Вызывает LocalFileAr->Serialize((void*)EncryptedData.GetData(), EncryptedData.Num())
2178     Объявляет — int32 ChunkSize = IntCastChecked<int32>(LocalFileAr->Tell() - MetadataPos);
2180     Вызывает LocalFileAr->Seek(SavedPos)
2181     Операция — *LocalFileAr << ChunkSize
2183     Объявляет — FLocalFileChunkInfo& ChunkInfo = TaskReplayInfo.Chunks.AddDefaulted_GetRef();
2184     Записывает в ChunkInfo.ChunkType значение ChunkType
2185     Записывает в ChunkInfo.TypeOffset значение TypeOffset
2186     Записывает в ChunkInfo.DataOffset значение MetadataPos
2187     Записывает в ChunkInfo.SizeInBytes значение ChunkSize
2189     Объявляет — FLocalFileEventInfo& CheckpointInfo = TaskReplayInfo.Checkpoints.AddDefaulted_GetRef();
2190     Записывает в CheckpointInfo.ChunkIndex значение TaskReplayInfo.Chunks.Num() - 1
2191     Записывает в CheckpointInfo.Id значение MoveTemp(Id)
2192     Записывает в CheckpointInfo.Group значение MoveTemp(Group)
2193     Записывает в CheckpointInfo.Metadata значение MoveTemp(Metadata)
2194     Записывает в CheckpointInfo.Time1 значение Time1
2195     Записывает в CheckpointInfo.Time2 значение Time2
2196     Записывает в CheckpointInfo.SizeInBytes значение CheckpointSize
2197     Записывает в CheckpointInfo.EventDataOffset значение EventDataOffset
2201 Иначе
2203   Записывает в ReplayResult значение ELocalFileReplayResult::FileWriter
2204   Завершает вызов без значения
2207 Записывает в TaskReplayInfo.LengthInMS значение TotalLengthInMS
2209 Вызывает WriteReplayInfo(*LocalFileAr.Get(), TaskReplayInfo)
```

<a id="sym-1495680"></a>

## FLocalFileNetworkReplayStreamer::FlushCheckpointInternal::__anon41bfecaa1902

Source/Runtime/NetworkReplayStreaming/LocalFileNetworkReplayStreaming/Private/LocalFileNetworkReplayStreaming.cpp, строка 2212 · function

```
FLocalFileNetworkReplayStreamer::FlushCheckpointInternal::__anon41bfecaa1902(ELocalFileReplayResult& ReplayResult)
```

Лямбда AST · строки 2212–2222

```
2211 Захват лямбды — [this]
2213 Если (ReplayResult == ELocalFileReplayResult::Success)
2215   Вызывает UpdateCurrentReplayInfo(TaskReplayInfo, EUpdateReplayInfoFlags::None)
2217 Иначе
2219   Вызывает UE_LOGF(LogLocalFileReplay, Error, "FLocalFileNetworkReplayStreamer::FlushCheckpointInternal failed.")
2220   Вызывает SetLastError(ReplayResult)
```

<a id="sym-1495681"></a>

## FLocalFileNetworkReplayStreamer::GotoCheckpointIndex

Source/Runtime/NetworkReplayStreaming/LocalFileNetworkReplayStreaming/Private/LocalFileNetworkReplayStreaming.cpp, строка 2228 · function

```
void FLocalFileNetworkReplayStreamer::GotoCheckpointIndex(const int32 CheckpointIndex,const FGotoCallback & Delegate,EReplayCheckpointType CheckpointType)
```

AST с фрагментами · строки 2228–2662

```
2230 Если (IsFileRequestPendingOrInProgress(EQueuedLocalFileRequestType::ReadingCheckpoint))
2233   Вызывает UE_LOGF(LogLocalFileReplay, Warning, "FLocalFileNetworkReplayStreamer::GotoCheckpointIndex. Busy processing another checkpoint.")
2234   Вызывает Delegate.ExecuteIfBound(FGotoResult())
2235   Завершает вызов без значения
2238 Если (CheckpointIndex == INDEX_NONE)
2240   Вызывает AddSimpleRequestToQueue(EQueuedLocalFileRequestType::ReadingCheckpoint, []() { UE_LOGF(LogLocalFileReplay, Verbose, "FLocalFileNetworkReplayStreamer::GotoCheckpointIndex"); }, [this, Delegate]() { // Make sure to reset the checkpoint archive (this is how we signify that the engine should start from the beginning of the stream (we don't need a checkpoint for that))
				CheckpointAr.Reset();

				if (!IsDataAvailableForTimeRange(0, IntCastChecked<uint32>(LastGotoTimeInMS)))
				{
					// Completely reset our stream (we're going to start loading from the start of the checkpoint) StreamAr.Buffer.Reset(); StreamDataOffset = 0; // Reset our stream range StreamTimeRange = TInterval<uint32>(0, 0); // Reset chunk index StreamChunkIndex = 0; LastChunkTime = 0; // Force the next chunk to start loading immediately in case LastGotoTimeInMS is 0 (which would effectively disable high priority mode immediately) SetHighPriorityTimeRange(0, IntCastChecked<uint32>(LastGotoTimeInMS)); } StreamAr.Seek(0); StreamAr.bAtEndOfReplay = false; FGotoResult Result; Result.ExtraTimeMS = LastGotoTimeInMS; Result.Result = EStreamingOperationResult::Success; Result.CheckpointInfo.CheckpointIndex = FReplayCheckpointInfo::NO_CHECKPOINT; Result.CheckpointInfo.CheckpointStartTime = FReplayCheckpointInfo::NO_CHECKPOINT; Delegate.ExecuteIfBound( Result ); LastGotoTimeInMS = -1; })
2282   Завершает вызов без значения
2285 Если (!CurrentReplayInfo.Checkpoints.IsValidIndex(CheckpointIndex))
2287   Вызывает UE_LOGF(LogLocalFileReplay, Warning, "FLocalFileNetworkReplayStreamer::GotoCheckpointIndex. Invalid checkpoint index.")
2288   Вызывает Delegate.ExecuteIfBound(FGotoResult())
2289   Завершает вызов без значения
2292 Если (CheckpointType == EReplayCheckpointType::Delta)
2294   Вызывает AddDelegateFileRequestToQueue<FGotoResult>(EQueuedLocalFileRequestType::ReadingCheckpoint, [this, CheckpointIndex](TLocalFileRequestCommonData<FGotoResult>& RequestData) { // If we get here after StopStreaming was called, then assume this operation should be cancelled // A more correct fix would be to actually cancel this in-flight request when StopStreaming is called // But for now, this is a safe change, and can co-exist with the more proper fix if (bStopStreamingCalled) { return; } RequestData.DataBuffer.Empty(); const FString FullDemoFilename = GetDemoFullFilename(CurrentStreamName); TSharedPtr<FArchive> LocalFileReader = CreateLocalFileReader(FullDemoFilename); if (LocalFileReader.IsValid()) { TArray<uint8> CheckpointData; // read all the checkpoints for (int32 i = 0; i <= CheckpointIndex; ++i) { if (DeltaCheckpointCache.Contains(i)) { FMemoryWriter Writer(RequestData.DataBuffer, true, true); uint32 CheckpointSize = DeltaCheckpointCache[i]->RequestData.Num(); Writer << CheckpointSize; RequestData.DataBuffer.Append(DeltaCheckpointCache[i]->RequestData); } else { LocalFileReader->Seek(TaskReplayInfo.Checkpoints[i].EventDataOffset); CheckpointData.Reset(); CheckpointData.AddUninitialized(TaskReplayInfo.Checkpoints[i].SizeInBytes); LocalFileReader->Serialize(CheckpointData.GetData(), CheckpointData.Num()); TArray<uint8> PlaintextData; // Get the checkpoint data if (TaskReplayInfo.bEncrypted) { if (SupportsEncryption()) { SCOPE_CYCLE_COUNTER(STAT_LocalReplay_DecryptTime); if (!DecryptBuffer(CheckpointData, PlaintextData, TaskReplayInfo.EncryptionKey)) { UE_LOGF(LogLocalFileReplay, Error, "FLocalFileNetworkReplayStreamer::GotoCheckpointIndexDelta. DecryptBuffer FAILED."); RequestData.DataBuffer.Empty(); return; } } else { UE_LOGF(LogLocalFileReplay, Error, "FLocalFileNetworkReplayStreamer::GotoCheckpointIndexDelta. Encrypted checkpoint but streamer does not support encryption."); RequestData.DataBuffer.Empty(); return; } } else { PlaintextData = MoveTemp(CheckpointData); } TArray<uint8> UncompressedData; if (TaskReplayInfo.bCompressed) { if (SupportsCompression()) { SCOPE_CYCLE_COUNTER(STAT_LocalReplay_DecompressTime); if (!DecompressBuffer(PlaintextData, UncompressedData)) { UE_LOGF(LogLocalFileReplay, Error, "FLocalFileNetworkReplayStreamer::GotoCheckpointIndexDelta. DecompressBuffer FAILED."); RequestData.DataBuffer.Empty(); return; } } else { UE_LOGF(LogLocalFileReplay, Error, "FLocalFileNetworkReplayStreamer::GotoCheckpointIndexDelta. Compressed checkpoint but streamer does not support compression."); RequestData.DataBuffer.Empty(); return; } } else { UncompressedData = MoveTemp(PlaintextData); } FMemoryWriter Writer(RequestData.DataBuffer, true, true); uint32 CheckpointSize = UncompressedData.Num(); Writer << CheckpointSize; RequestData.DataBuffer.Append(UncompressedData); DeltaCheckpointCache.Add(i, MakeShareable(new FCachedFileRequest(UncompressedData, 0))); } } LocalFileAr = nullptr; } }, [this, CheckpointIndex, Delegate](TLocalFileRequestCommonData<FGotoResult>& RequestData) { if (bStopStreamingCalled) { Delegate.ExecuteIfBound(RequestData.DelegateResult); LastGotoTimeInMS = -1; return; } if (RequestData.DataBuffer.Num() == 0) { UE_LOGF(LogLocalFileReplay, Warning, "FLocalFileNetworkReplayStreamer::GotoCheckpointIndexDelta. Checkpoint empty."); Delegate.ExecuteIfBound(RequestData.DelegateResult); LastGotoTimeInMS = -1; return; } CheckpointAr.Buffer = MoveTemp(RequestData.DataBuffer); CheckpointAr.Seek(0); const bool bIsDataAvailableForTimeRange = IsDataAvailableForTimeRange(CurrentReplayInfo.Checkpoints[CheckpointIndex].Time1, IntCastChecked<uint32>(LastGotoTimeInMS)); const int32 DataChunkIndex = FCString::Atoi(*CurrentReplayInfo.Checkpoints[CheckpointIndex].Metadata); if (CurrentReplayInfo.DataChunks.IsValidIndex(DataChunkIndex)) { if (!bIsDataAvailableForTimeRange) { // Completely reset our stream (we're going to start loading from the start of the checkpoint) StreamAr.Reset(); // Reset any time we were waiting on in the past HighPriorityEndTime = 0; StreamDataOffset = CurrentReplayInfo.DataChunks[DataChunkIndex].StreamOffset; // Reset our stream range StreamTimeRange = TInterval<uint32>(0, 0); // Set the next chunk to be right after this checkpoint (which was stored in the metadata) StreamChunkIndex = DataChunkIndex; LastChunkTime = 0; // Force the next chunk to start loading immediately in case LastGotoTimeInMS is 0 (which would effectively disable high priority mode immediately) } else { // set stream position back to the correct location StreamAr.Seek(CurrentReplayInfo.DataChunks[DataChunkIndex].StreamOffset - StreamDataOffset); check(StreamAr.Tell() >= 0 && StreamAr.Tell() <= StreamAr.TotalSize()); StreamAr.bAtEndOfReplay = false; } } else { UE_LOGF(LogLocalFileReplay, Error, "FLocalFileNetworkReplayStreamer::GotoCheckpointIndexDelta. Checkpoint data chunk index invalid: %d", DataChunkIndex); Delegate.ExecuteIfBound(RequestData.DelegateResult); LastGotoTimeInMS = -1; return; } // If we want to fast forward past the end of a stream (and we set a new chunk to stream), clamp to the checkpoint if (LastGotoTimeInMS >= 0 && StreamChunkIndex >= CurrentReplayInfo.DataChunks.Num() && !bIsDataAvailableForTimeRange) { UE_LOG(LogLocalFileReplay, Warning, TEXT("FLocalFileNetworkReplayStreamer::GotoCheckpointIndexDelta. Clamped to checkpoint: %" INT64_FMT), LastGotoTimeInMS); StreamTimeRange = TInterval<uint32>(CurrentReplayInfo.Checkpoints[CheckpointIndex].Time1, CurrentReplayInfo.Checkpoints[CheckpointIndex].Time1); LastGotoTimeInMS = -1; } if (LastGotoTimeInMS >= 0) { // If we are fine scrubbing, make sure to wait on the part of the stream that is needed to do this in one frame SetHighPriorityTimeRange(CurrentReplayInfo.Checkpoints[CheckpointIndex].Time1, IntCastChecked<uint32>(LastGotoTimeInMS)); // Subtract off starting time so we pass in the leftover to the engine to fast forward through for the fine scrubbing part LastGotoTimeInMS -= CurrentReplayInfo.Checkpoints[CheckpointIndex].Time1; } // Notify game code of success RequestData.DelegateResult.Result = EStreamingOperationResult::Success; RequestData.DelegateResult.ExtraTimeMS = LastGotoTimeInMS; Delegate.ExecuteIfBound(RequestData.DelegateResult); UE_LOGF(LogLocalFileReplay, Verbose, "FLocalFileNetworkReplayStreamer::GotoCheckpointIndexDelta. SUCCESS. StreamChunkIndex: %i", StreamChunkIndex); // Reset things LastGotoTimeInMS = -1; })
2492 Иначе
2494   Вызывает AddCachedFileRequestToQueue<FGotoResult>(EQueuedLocalFileRequestType::ReadingCheckpoint, CurrentReplayInfo.Checkpoints[CheckpointIndex].ChunkIndex, [this, CheckpointIndex](TLocalFileRequestCommonData<FGotoResult>& RequestData) { // If we get here after StopStreaming was called, then assume this operation should be cancelled // A more correct fix would be to actually cancel this in-flight request when StopStreaming is called // But for now, this is a safe change, and can co-exist with the more proper fix if (bStopStreamingCalled) { return; } SCOPE_CYCLE_COUNTER(STAT_LocalReplay_ReadCheckpoint); RequestData.DataBuffer.Empty(); const FString FullDemoFilename = GetDemoFullFilename(CurrentStreamName); TSharedPtr<FArchive> LocalFileReader = CreateLocalFileReader(FullDemoFilename); if (LocalFileReader.IsValid()) { LocalFileReader->Seek(TaskReplayInfo.Checkpoints[CheckpointIndex].EventDataOffset); RequestData.DataBuffer.AddUninitialized(TaskReplayInfo.Checkpoints[CheckpointIndex].SizeInBytes); LocalFileReader->Serialize(RequestData.DataBuffer.GetData(), RequestData.DataBuffer.Num()); // Get the checkpoint data if (TaskReplayInfo.bEncrypted) { if (SupportsEncryption()) { SCOPE_CYCLE_COUNTER(STAT_LocalReplay_DecryptTime); TArray<uint8> DecryptedData; if (!DecryptBuffer(RequestData.DataBuffer, DecryptedData, TaskReplayInfo.EncryptionKey)) { UE_LOGF(LogLocalFileReplay, Error, "FLocalFileNetworkReplayStreamer::GotoCheckpointIndex. DecryptBuffer FAILED."); RequestData.DataBuffer.Empty(); return; } RequestData.DataBuffer = MoveTemp(DecryptedData); } else { UE_LOGF(LogLocalFileReplay, Error, "FLocalFileNetworkReplayStreamer::GotoCheckpointIndex. Encrypted checkpoint but streamer does not support encryption."); RequestData.DataBuffer.Empty(); return; } } if (TaskReplayInfo.bCompressed) { if (SupportsCompression()) { SCOPE_CYCLE_COUNTER(STAT_LocalReplay_DecompressTime); TArray<uint8> UncompressedData; if (!DecompressBuffer(RequestData.DataBuffer, UncompressedData)) { UE_LOGF(LogLocalFileReplay, Error, "FLocalFileNetworkReplayStreamer::GotoCheckpointIndex. DecompressBuffer FAILED."); RequestData.DataBuffer.Empty(); return; } RequestData.DataBuffer = MoveTemp(UncompressedData); } else { UE_LOGF(LogLocalFileReplay, Error, "FLocalFileNetworkReplayStreamer::GotoCheckpointIndex. Compressed checkpoint but streamer does not support compression."); RequestData.DataBuffer.Empty(); return; } } LocalFileReader = nullptr; } }, [this, CheckpointIndex, Delegate](TLocalFileRequestCommonData<FGotoResult>& RequestData) { if (bStopStreamingCalled) { Delegate.ExecuteIfBound(RequestData.DelegateResult); LastGotoTimeInMS = -1; return; } if (RequestData.DataBuffer.Num() == 0) { UE_LOGF(LogLocalFileReplay, Warning, "FLocalFileNetworkReplayStreamer::GotoCheckpointIndex. Checkpoint empty."); Delegate.ExecuteIfBound(RequestData.DelegateResult); LastGotoTimeInMS = -1; return; } AddRequestToCache(CurrentReplayInfo.Checkpoints[CheckpointIndex].ChunkIndex, RequestData.DataBuffer); CheckpointAr.Buffer = MoveTemp(RequestData.DataBuffer); CheckpointAr.Seek(0); const FLocalFileEventInfo& Checkpoint = CurrentReplayInfo.Checkpoints[CheckpointIndex]; const int32 DataChunkIndex = FCString::Atoi(*Checkpoint.Metadata); if (CurrentReplayInfo.DataChunks.IsValidIndex(DataChunkIndex)) { bool bIsDataAvailableForTimeRange = IsDataAvailableForTimeRange(Checkpoint.Time1, IntCastChecked<uint32>(LastGotoTimeInMS)); if (!bIsDataAvailableForTimeRange) { // Completely reset our stream (we're going to start loading from the start of the checkpoint) StreamAr.Reset(); // Reset any time we were waiting on in the past HighPriorityEndTime = 0; StreamDataOffset = CurrentReplayInfo.DataChunks[DataChunkIndex].StreamOffset; // Reset our stream range StreamTimeRange = TInterval<uint32>(0, 0); // Set the next chunk to be right after this checkpoint (which was stored in the metadata) StreamChunkIndex = DataChunkIndex; LastChunkTime = 0; // Force the next chunk to start loading immediately in case LastGotoTimeInMS is 0 (which would effectively disable high priority mode immediately) } else { // set stream position back to the correct location StreamAr.Seek(CurrentReplayInfo.DataChunks[DataChunkIndex].StreamOffset - StreamDataOffset); check(StreamAr.Tell() >= 0 && StreamAr.Tell() <= StreamAr.TotalSize()); StreamAr.bAtEndOfReplay = false; } } else if (LastGotoTimeInMS >= 0) { UE_LOG(LogLocalFileReplay, Warning, TEXT("FLocalFileNetworkReplayStreamer::GotoCheckpointIndex. Clamped to checkpoint: %" INT64_FMT), LastGotoTimeInMS); // If we want to fast forward past the end of a stream, clamp to the checkpoint StreamTimeRange = TInterval<uint32>(Checkpoint.Time1, Checkpoint.Time1); LastGotoTimeInMS = -1; } if (LastGotoTimeInMS >= 0) { // If we are fine scrubbing, make sure to wait on the part of the stream that is needed to do this in one frame SetHighPriorityTimeRange(Checkpoint.Time1, IntCastChecked<uint32>(LastGotoTimeInMS)); // Subtract off starting time so we pass in the leftover to the engine to fast forward through for the fine scrubbing part LastGotoTimeInMS -= Checkpoint.Time1; } // Notify game code of success RequestData.DelegateResult.Result = EStreamingOperationResult::Success; RequestData.DelegateResult.ExtraTimeMS = LastGotoTimeInMS; RequestData.DelegateResult.CheckpointInfo.CheckpointIndex = CheckpointIndex; RequestData.DelegateResult.CheckpointInfo.CheckpointStartTime = Checkpoint.Time1; Delegate.ExecuteIfBound(RequestData.DelegateResult); UE_LOGF(LogLocalFileReplay, Verbose, "FLocalFileNetworkReplayStreamer::GotoCheckpointIndex. SUCCESS. StreamChunkIndex: %i", StreamChunkIndex); // Reset things LastGotoTimeInMS = -1; })
```

<a id="sym-1495682"></a>

## FLocalFileNetworkReplayStreamer::GotoCheckpointIndex::__anon41bfecaa1a02

Source/Runtime/NetworkReplayStreaming/LocalFileNetworkReplayStreaming/Private/LocalFileNetworkReplayStreaming.cpp, строка 2242 · function

```
FLocalFileNetworkReplayStreamer::GotoCheckpointIndex::__anon41bfecaa1a02()
```

Лямбда AST · строки 2242–2244

```
2241 Захват лямбды — []
2243 Вызывает UE_LOGF(LogLocalFileReplay, Verbose, "FLocalFileNetworkReplayStreamer::GotoCheckpointIndex")
```

<a id="sym-1495683"></a>

## FLocalFileNetworkReplayStreamer::GotoCheckpointIndex::__anon41bfecaa1b02

Source/Runtime/NetworkReplayStreaming/LocalFileNetworkReplayStreaming/Private/LocalFileNetworkReplayStreaming.cpp, строка 2246 · function

```
FLocalFileNetworkReplayStreamer::GotoCheckpointIndex::__anon41bfecaa1b02()
```

Лямбда AST · строки 2246–2280

```
2245 Захват лямбды — [this, Delegate]
2248 Вызывает CheckpointAr.Reset()
2250 Если (!IsDataAvailableForTimeRange(0, IntCastChecked<uint32>(LastGotoTimeInMS)))
2253   Вызывает StreamAr.Buffer.Reset()
2255   Записывает в StreamDataOffset значение 0
2258   Записывает в StreamTimeRange значение TInterval<uint32>(0, 0)
2261   Записывает в StreamChunkIndex значение 0
2263   Записывает в LastChunkTime значение 0
2265   Вызывает SetHighPriorityTimeRange(0, IntCastChecked<uint32>(LastGotoTimeInMS))
2268 Вызывает StreamAr.Seek(0)
2269 Записывает в StreamAr.bAtEndOfReplay значение false
2271 Объявляет — FGotoResult Result;
2272 Записывает в Result.ExtraTimeMS значение LastGotoTimeInMS
2273 Записывает в Result.Result значение EStreamingOperationResult::Success
2274 Записывает в Result.CheckpointInfo.CheckpointIndex значение FReplayCheckpointInfo::NO_CHECKPOINT
2275 Записывает в Result.CheckpointInfo.CheckpointStartTime значение FReplayCheckpointInfo::NO_CHECKPOINT
2277 Вызывает Delegate.ExecuteIfBound( Result )
2279 Записывает в LastGotoTimeInMS значение -1
```

<a id="sym-1495684"></a>

## FLocalFileNetworkReplayStreamer::GotoCheckpointIndex::__anon41bfecaa1c02

Source/Runtime/NetworkReplayStreaming/LocalFileNetworkReplayStreaming/Private/LocalFileNetworkReplayStreaming.cpp, строка 2296 · function

```
FLocalFileNetworkReplayStreamer::GotoCheckpointIndex::__anon41bfecaa1c02(TLocalFileRequestCommonData<FGotoResult>& RequestData)
```

Лямбда AST · строки 2296–2401

```
2295 Захват лямбды — [this, CheckpointIndex]
2300 Если (bStopStreamingCalled)
2302   Завершает вызов без значения
2305 Вызывает RequestData.DataBuffer.Empty()
2307 Объявляет — const FString FullDemoFilename = GetDemoFullFilename(CurrentStreamName);
2309 Объявляет — TSharedPtr<FArchive> LocalFileReader = CreateLocalFileReader(FullDemoFilename);
2310 Если (LocalFileReader.IsValid())
2312   Объявляет — TArray<uint8> CheckpointData;
2315   Цикл — for (int32 i = 0; i <= CheckpointIndex; ++i)
2317     Если (DeltaCheckpointCache.Contains(i))
2319       Объявляет — FMemoryWriter Writer(RequestData.DataBuffer, true, true);
2320       Объявляет — uint32 CheckpointSize = DeltaCheckpointCache[i]->RequestData.Num();
2321       Операция — Writer << CheckpointSize
2323       Вызывает RequestData.DataBuffer.Append(DeltaCheckpointCache[i]->RequestData)
2325     Иначе
2327       Вызывает LocalFileReader->Seek(TaskReplayInfo.Checkpoints[i].EventDataOffset)
2329       Вызывает CheckpointData.Reset()
2330       Вызывает CheckpointData.AddUninitialized(TaskReplayInfo.Checkpoints[i].SizeInBytes)
2332       Вызывает LocalFileReader->Serialize(CheckpointData.GetData(), CheckpointData.Num())
2334       Объявляет — TArray<uint8> PlaintextData;
2337       Если (TaskReplayInfo.bEncrypted)
2339         Если (SupportsEncryption())
2341           Вызывает SCOPE_CYCLE_COUNTER(STAT_LocalReplay_DecryptTime)
2343           Если (!DecryptBuffer(CheckpointData, PlaintextData, TaskReplayInfo.EncryptionKey))
2345             Вызывает UE_LOGF(LogLocalFileReplay, Error, "FLocalFileNetworkReplayStreamer::GotoCheckpointIndexDelta. DecryptBuffer FAILED.")
2346             Вызывает RequestData.DataBuffer.Empty()
2347             Завершает вызов без значения
2350         Иначе
2352           Вызывает UE_LOGF(LogLocalFileReplay, Error, "FLocalFileNetworkReplayStreamer::GotoCheckpointIndexDelta. Encrypted checkpoint but streamer does not support encryption.")
2353           Вызывает RequestData.DataBuffer.Empty()
2354           Завершает вызов без значения
2357       Иначе
2359         Записывает в PlaintextData значение MoveTemp(CheckpointData)
2362       Объявляет — TArray<uint8> UncompressedData;
2364       Если (TaskReplayInfo.bCompressed)
2366         Если (SupportsCompression())
2368           Вызывает SCOPE_CYCLE_COUNTER(STAT_LocalReplay_DecompressTime)
2370           Если (!DecompressBuffer(PlaintextData, UncompressedData))
2372             Вызывает UE_LOGF(LogLocalFileReplay, Error, "FLocalFileNetworkReplayStreamer::GotoCheckpointIndexDelta. DecompressBuffer FAILED.")
2373             Вызывает RequestData.DataBuffer.Empty()
2374             Завершает вызов без значения
2377         Иначе
2379           Вызывает UE_LOGF(LogLocalFileReplay, Error, "FLocalFileNetworkReplayStreamer::GotoCheckpointIndexDelta. Compressed checkpoint but streamer does not support compression.")
2380           Вызывает RequestData.DataBuffer.Empty()
2381           Завершает вызов без значения
2384       Иначе
2386         Записывает в UncompressedData значение MoveTemp(PlaintextData)
2389       Объявляет — FMemoryWriter Writer(RequestData.DataBuffer, true, true);
2390       Объявляет — uint32 CheckpointSize = UncompressedData.Num();
2391       Операция — Writer << CheckpointSize
2393       Вызывает RequestData.DataBuffer.Append(UncompressedData)
2395       Вызывает DeltaCheckpointCache.Add(i, MakeShareable(new FCachedFileRequest(UncompressedData, 0)))
2399   Записывает в LocalFileAr значение nullptr
```

<a id="sym-1495685"></a>

## FLocalFileNetworkReplayStreamer::GotoCheckpointIndex::__anon41bfecaa1d02

Source/Runtime/NetworkReplayStreaming/LocalFileNetworkReplayStreaming/Private/LocalFileNetworkReplayStreaming.cpp, строка 2403 · function

```
FLocalFileNetworkReplayStreamer::GotoCheckpointIndex::__anon41bfecaa1d02(TLocalFileRequestCommonData<FGotoResult>& RequestData)
```

Лямбда AST с фрагментами · строки 2403–2490

```
2402 Захват лямбды — [this, CheckpointIndex, Delegate]
2404 Если (bStopStreamingCalled)
2406   Вызывает Delegate.ExecuteIfBound(RequestData.DelegateResult)
2407   Записывает в LastGotoTimeInMS значение -1
2408   Завершает вызов без значения
2411 Если (RequestData.DataBuffer.Num() == 0)
2413   Вызывает UE_LOGF(LogLocalFileReplay, Warning, "FLocalFileNetworkReplayStreamer::GotoCheckpointIndexDelta. Checkpoint empty.")
2414   Вызывает Delegate.ExecuteIfBound(RequestData.DelegateResult)
2415   Записывает в LastGotoTimeInMS значение -1
2416   Завершает вызов без значения
2419 Записывает в CheckpointAr.Buffer значение MoveTemp(RequestData.DataBuffer)
2420 Вызывает CheckpointAr.Seek(0)
2422 Объявляет — const bool bIsDataAvailableForTimeRange = IsDataAvailableForTimeRange(CurrentReplayInfo.Checkpoints[CheckpointIndex].Time1, IntCastChecked<uint32>(LastGotoTimeInMS));
2424 Объявляет — const int32 DataChunkIndex = FCString::Atoi(*CurrentReplayInfo.Checkpoints[CheckpointIndex].Metadata);
2426 Если (CurrentReplayInfo.DataChunks.IsValidIndex(DataChunkIndex))
2428   Если (!bIsDataAvailableForTimeRange)
2431     Вызывает StreamAr.Reset()
2434     Записывает в HighPriorityEndTime значение 0
2436     Записывает в StreamDataOffset значение CurrentReplayInfo.DataChunks[DataChunkIndex].StreamOffset
2439     Записывает в StreamTimeRange значение TInterval<uint32>(0, 0)
2442     Записывает в StreamChunkIndex значение DataChunkIndex
2444     Записывает в LastChunkTime значение 0
2446   Иначе
2449     Вызывает StreamAr.Seek(CurrentReplayInfo.DataChunks[DataChunkIndex].StreamOffset - StreamDataOffset)
2450     Вызывает check(StreamAr.Tell() >= 0 && StreamAr.Tell() <= StreamAr.TotalSize())
2451     Записывает в StreamAr.bAtEndOfReplay значение false
2454 Иначе
2456   Вызывает UE_LOGF(LogLocalFileReplay, Error, "FLocalFileNetworkReplayStreamer::GotoCheckpointIndexDelta. Checkpoint data chunk index invalid: %d", DataChunkIndex)
2457   Вызывает Delegate.ExecuteIfBound(RequestData.DelegateResult)
2458   Записывает в LastGotoTimeInMS значение -1
2459   Завершает вызов без значения
2463 Если (LastGotoTimeInMS >= 0 && StreamChunkIndex >= CurrentReplayInfo.DataChunks.Num() && !bIsDataAvailableForTimeRange)
2465   Вызывает UE_LOG(LogLocalFileReplay, Warning, TEXT("FLocalFileNetworkReplayStreamer::GotoCheckpointIndexDelta. Clamped to checkpoint: %" INT64_FMT), LastGotoTimeInMS)
2467   Записывает в StreamTimeRange значение TInterval<uint32>(CurrentReplayInfo.Checkpoints[CheckpointIndex].Time1, CurrentReplayInfo.Checkpoints[CheckpointIndex].Time1)
2468   Записывает в LastGotoTimeInMS значение -1
2471 Если (LastGotoTimeInMS >= 0)
2474   Вызывает SetHighPriorityTimeRange(CurrentReplayInfo.Checkpoints[CheckpointIndex].Time1, IntCastChecked<uint32>(LastGotoTimeInMS))
2477   Обновляет LastGotoTimeInMS операцией -= с CurrentReplayInfo.Checkpoints[CheckpointIndex].Time1
2481 Записывает в RequestData.DelegateResult.Result значение EStreamingOperationResult::Success
2482 Записывает в RequestData.DelegateResult.ExtraTimeMS значение LastGotoTimeInMS
2484 Вызывает Delegate.ExecuteIfBound(RequestData.DelegateResult)
2486 Вызывает UE_LOGF(LogLocalFileReplay, Verbose, "FLocalFileNetworkReplayStreamer::GotoCheckpointIndexDelta. SUCCESS. StreamChunkIndex: %i", StreamChunkIndex)
2489 Записывает в LastGotoTimeInMS значение -1
```

<a id="sym-1495686"></a>

## FLocalFileNetworkReplayStreamer::GotoCheckpointIndex::__anon41bfecaa1e02

Source/Runtime/NetworkReplayStreaming/LocalFileNetworkReplayStreaming/Private/LocalFileNetworkReplayStreaming.cpp, строка 2496 · function

```
FLocalFileNetworkReplayStreamer::GotoCheckpointIndex::__anon41bfecaa1e02(TLocalFileRequestCommonData<FGotoResult>& RequestData)
```

Лямбда AST · строки 2496–2574

```
2495 Захват лямбды — [this, CheckpointIndex]
2500 Если (bStopStreamingCalled)
2502   Завершает вызов без значения
2505 Вызывает SCOPE_CYCLE_COUNTER(STAT_LocalReplay_ReadCheckpoint)
2507 Вызывает RequestData.DataBuffer.Empty()
2509 Объявляет — const FString FullDemoFilename = GetDemoFullFilename(CurrentStreamName);
2511 Объявляет — TSharedPtr<FArchive> LocalFileReader = CreateLocalFileReader(FullDemoFilename);
2512 Если (LocalFileReader.IsValid())
2514   Вызывает LocalFileReader->Seek(TaskReplayInfo.Checkpoints[CheckpointIndex].EventDataOffset)
2516   Вызывает RequestData.DataBuffer.AddUninitialized(TaskReplayInfo.Checkpoints[CheckpointIndex].SizeInBytes)
2518   Вызывает LocalFileReader->Serialize(RequestData.DataBuffer.GetData(), RequestData.DataBuffer.Num())
2522   Если (TaskReplayInfo.bEncrypted)
2524     Если (SupportsEncryption())
2526       Вызывает SCOPE_CYCLE_COUNTER(STAT_LocalReplay_DecryptTime)
2528       Объявляет — TArray<uint8> DecryptedData;
2530       Если (!DecryptBuffer(RequestData.DataBuffer, DecryptedData, TaskReplayInfo.EncryptionKey))
2532         Вызывает UE_LOGF(LogLocalFileReplay, Error, "FLocalFileNetworkReplayStreamer::GotoCheckpointIndex. DecryptBuffer FAILED.")
2533         Вызывает RequestData.DataBuffer.Empty()
2534         Завершает вызов без значения
2537       Записывает в RequestData.DataBuffer значение MoveTemp(DecryptedData)
2539     Иначе
2541       Вызывает UE_LOGF(LogLocalFileReplay, Error, "FLocalFileNetworkReplayStreamer::GotoCheckpointIndex. Encrypted checkpoint but streamer does not support encryption.")
2542       Вызывает RequestData.DataBuffer.Empty()
2543       Завершает вызов без значения
2547   Если (TaskReplayInfo.bCompressed)
2549     Если (SupportsCompression())
2551       Вызывает SCOPE_CYCLE_COUNTER(STAT_LocalReplay_DecompressTime)
2553       Объявляет — TArray<uint8> UncompressedData;
2555       Если (!DecompressBuffer(RequestData.DataBuffer, UncompressedData))
2557         Вызывает UE_LOGF(LogLocalFileReplay, Error, "FLocalFileNetworkReplayStreamer::GotoCheckpointIndex. DecompressBuffer FAILED.")
2558         Вызывает RequestData.DataBuffer.Empty()
2559         Завершает вызов без значения
2562       Записывает в RequestData.DataBuffer значение MoveTemp(UncompressedData)
2564     Иначе
2566       Вызывает UE_LOGF(LogLocalFileReplay, Error, "FLocalFileNetworkReplayStreamer::GotoCheckpointIndex. Compressed checkpoint but streamer does not support compression.")
2567       Вызывает RequestData.DataBuffer.Empty()
2568       Завершает вызов без значения
2572   Записывает в LocalFileReader значение nullptr
```

<a id="sym-1495687"></a>

## FLocalFileNetworkReplayStreamer::GotoCheckpointIndex::__anon41bfecaa1f02

Source/Runtime/NetworkReplayStreaming/LocalFileNetworkReplayStreaming/Private/LocalFileNetworkReplayStreaming.cpp, строка 2576 · function

```
FLocalFileNetworkReplayStreamer::GotoCheckpointIndex::__anon41bfecaa1f02(TLocalFileRequestCommonData<FGotoResult>& RequestData)
```

Лямбда AST с фрагментами · строки 2576–2660

```
2575 Захват лямбды — [this, CheckpointIndex, Delegate]
2577 Если (bStopStreamingCalled)
2579   Вызывает Delegate.ExecuteIfBound(RequestData.DelegateResult)
2580   Записывает в LastGotoTimeInMS значение -1
2581   Завершает вызов без значения
2584 Если (RequestData.DataBuffer.Num() == 0)
2586   Вызывает UE_LOGF(LogLocalFileReplay, Warning, "FLocalFileNetworkReplayStreamer::GotoCheckpointIndex. Checkpoint empty.")
2587   Вызывает Delegate.ExecuteIfBound(RequestData.DelegateResult)
2588   Записывает в LastGotoTimeInMS значение -1
2589   Завершает вызов без значения
2592 Вызывает AddRequestToCache(CurrentReplayInfo.Checkpoints[CheckpointIndex].ChunkIndex, RequestData.DataBuffer)
2594 Записывает в CheckpointAr.Buffer значение MoveTemp(RequestData.DataBuffer)
2595 Вызывает CheckpointAr.Seek(0)
2597 Объявляет — const FLocalFileEventInfo& Checkpoint = CurrentReplayInfo.Checkpoints[CheckpointIndex];
2598 Объявляет — const int32 DataChunkIndex = FCString::Atoi(*Checkpoint.Metadata);
2600 Если (CurrentReplayInfo.DataChunks.IsValidIndex(DataChunkIndex))
2602   Объявляет — bool bIsDataAvailableForTimeRange = IsDataAvailableForTimeRange(Checkpoint.Time1, IntCastChecked<uint32>(LastGotoTimeInMS));
2604   Если (!bIsDataAvailableForTimeRange)
2607     Вызывает StreamAr.Reset()
2610     Записывает в HighPriorityEndTime значение 0
2612     Записывает в StreamDataOffset значение CurrentReplayInfo.DataChunks[DataChunkIndex].StreamOffset
2615     Записывает в StreamTimeRange значение TInterval<uint32>(0, 0)
2618     Записывает в StreamChunkIndex значение DataChunkIndex
2620     Записывает в LastChunkTime значение 0
2622   Иначе
2625     Вызывает StreamAr.Seek(CurrentReplayInfo.DataChunks[DataChunkIndex].StreamOffset - StreamDataOffset)
2626     Вызывает check(StreamAr.Tell() >= 0 && StreamAr.Tell() <= StreamAr.TotalSize())
2627     Записывает в StreamAr.bAtEndOfReplay значение false
2630 Иначе
2630   Если (LastGotoTimeInMS >= 0)
2632     Вызывает UE_LOG(LogLocalFileReplay, Warning, TEXT("FLocalFileNetworkReplayStreamer::GotoCheckpointIndex. Clamped to checkpoint: %" INT64_FMT), LastGotoTimeInMS)
2635     Записывает в StreamTimeRange значение TInterval<uint32>(Checkpoint.Time1, Checkpoint.Time1)
2636     Записывает в LastGotoTimeInMS значение -1
2639 Если (LastGotoTimeInMS >= 0)
2642   Вызывает SetHighPriorityTimeRange(Checkpoint.Time1, IntCastChecked<uint32>(LastGotoTimeInMS))
2645   Обновляет LastGotoTimeInMS операцией -= с Checkpoint.Time1
2649 Записывает в RequestData.DelegateResult.Result значение EStreamingOperationResult::Success
2650 Записывает в RequestData.DelegateResult.ExtraTimeMS значение LastGotoTimeInMS
2651 Записывает в RequestData.DelegateResult.CheckpointInfo.CheckpointIndex значение CheckpointIndex
2652 Записывает в RequestData.DelegateResult.CheckpointInfo.CheckpointStartTime значение Checkpoint.Time1
2654 Вызывает Delegate.ExecuteIfBound(RequestData.DelegateResult)
2656 Вызывает UE_LOGF(LogLocalFileReplay, Verbose, "FLocalFileNetworkReplayStreamer::GotoCheckpointIndex. SUCCESS. StreamChunkIndex: %i", StreamChunkIndex)
2659 Записывает в LastGotoTimeInMS значение -1
```

<a id="sym-1495688"></a>

## FLocalFileNetworkReplayStreamer::GotoTimeInMS

Source/Runtime/NetworkReplayStreaming/LocalFileNetworkReplayStreaming/Private/LocalFileNetworkReplayStreaming.cpp, строка 2664 · function

```
void FLocalFileNetworkReplayStreamer::GotoTimeInMS(const uint32 TimeInMS,const FGotoCallback & Delegate,EReplayCheckpointType CheckpointType)
```

AST · строки 2664–2704

```
2666 Если (IsFileRequestPendingOrInProgress(EQueuedLocalFileRequestType::ReadingCheckpoint) || LastGotoTimeInMS != -1)
2670   Вызывает UE_LOGF(LogLocalFileReplay, Log, "FLocalFileNetworkReplayStreamer::GotoTimeInMS. Busy processing pending requests.")
2671   Вызывает Delegate.ExecuteIfBound( FGotoResult() )
2672   Завершает вызов без значения
2675 Вызывает UE_LOGF(LogLocalFileReplay, Verbose, "FLocalFileNetworkReplayStreamer::GotoTimeInMS. TimeInMS: %i", (int)TimeInMS )
2677 Вызывает check(LastGotoTimeInMS == -1)
2679 Объявляет — int32 CheckpointIndex = -1;
2681 Записывает в LastGotoTimeInMS значение FMath::Min( TimeInMS, (uint32)CurrentReplayInfo.LengthInMS )
2683 Если (CurrentReplayInfo.Checkpoints.Num() > 0 && TimeInMS >= CurrentReplayInfo.Checkpoints[CurrentReplayInfo.Checkpoints.Num() - 1].Time1)
2686   Записывает в CheckpointIndex значение CurrentReplayInfo.Checkpoints.Num() - 1
2688 Иначе
2693   Цикл — for (int32 i = 0; i < CurrentReplayInfo.Checkpoints.Num(); i++)
2695     Если (TimeInMS < CurrentReplayInfo.Checkpoints[i].Time1)
2697       Записывает в CheckpointIndex значение i - 1
2698       Выходит из ближайшего цикла или switch — break;
2703 Вызывает GotoCheckpointIndex(CheckpointIndex, Delegate, CheckpointType)
```

<a id="sym-1495689"></a>

## FLocalFileNetworkReplayStreamer::HasPendingFileRequests

Source/Runtime/NetworkReplayStreaming/LocalFileNetworkReplayStreaming/Private/LocalFileNetworkReplayStreaming.cpp, строка 2706 · function

```
bool FLocalFileNetworkReplayStreamer::HasPendingFileRequests() const
```

AST · строки 2706–2710

```
2709 Возвращает IsFileRequestInProgress() || QueuedRequests.Num() > 0
```

<a id="sym-1495690"></a>

## FLocalFileNetworkReplayStreamer::IsFileRequestInProgress

Source/Runtime/NetworkReplayStreaming/LocalFileNetworkReplayStreaming/Private/LocalFileNetworkReplayStreaming.cpp, строка 2712 · function

```
bool FLocalFileNetworkReplayStreamer::IsFileRequestInProgress() const
```

Возвращает результат ActiveRequest.IsValid без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 2712–2715

```
2714 Возвращает ActiveRequest.IsValid()
```

<a id="sym-1495691"></a>

## FLocalFileNetworkReplayStreamer::IsFileRequestPendingOrInProgress

Source/Runtime/NetworkReplayStreaming/LocalFileNetworkReplayStreaming/Private/LocalFileNetworkReplayStreaming.cpp, строка 2717 · function

```
bool FLocalFileNetworkReplayStreamer::IsFileRequestPendingOrInProgress(const EQueuedLocalFileRequestType::Type RequestType) const
```

AST · строки 2717–2736

```
2719 Перебор — for (const TSharedPtr<FQueuedLocalFileRequest, ESPMode::ThreadSafe>& Request : QueuedRequests)
2721   Если (Request->GetRequestType() == RequestType)
2723     Возвращает true
2727 Если (ActiveRequest.IsValid())
2729   Если (ActiveRequest->GetRequestType() == RequestType)
2731     Возвращает true
2735 Возвращает false
```

<a id="sym-1495692"></a>

## FLocalFileNetworkReplayStreamer::ProcessNextFileRequest

Source/Runtime/NetworkReplayStreaming/LocalFileNetworkReplayStreaming/Private/LocalFileNetworkReplayStreaming.cpp, строка 2739 · function

```
bool FLocalFileNetworkReplayStreamer::ProcessNextFileRequest()
```

AST · строки 2739–2774

```
2741 Вызывает LLM_SCOPE(ELLMTag::Replays)
2743 Если (IsFileRequestInProgress())
2745   Возвращает false
2748 Если (QueuedRequests.Num() > 0)
2750   Объявляет — TSharedPtr<FQueuedLocalFileRequest, ESPMode::ThreadSafe> QueuedRequest = QueuedRequests[0];
2751   Вызывает QueuedRequests.RemoveAt( 0 )
2753   Вызывает UE_LOGF(LogLocalFileReplay, Verbose, "FLocalFileNetworkReplayStreamer::ProcessNextFileRequest. Dequeue Type: %ls", EQueuedLocalFileRequestType::ToString(QueuedRequest->GetRequestType()))
2755   Вызывает check( !ActiveRequest.IsValid() )
2757   Записывает в ActiveRequest значение QueuedRequest
2759   Если (ActiveRequest->GetCachedRequest())
2761     Вызывает ActiveRequest->FinishRequest()
2763     Возвращает ProcessNextFileRequest()
2765   Иначе
2767     Вызывает ActiveRequest->IssueRequest()
2770   Возвращает true
2773 Возвращает false
```

<a id="sym-1495693"></a>

## FLocalFileNetworkReplayStreamer::Tick

Source/Runtime/NetworkReplayStreaming/LocalFileNetworkReplayStreaming/Private/LocalFileNetworkReplayStreaming.cpp, строка 2776 · function

```
void FLocalFileNetworkReplayStreamer::Tick(float DeltaSeconds)
```

AST · строки 2776–2818

```
2779 Если (ProcessNextFileRequest())
2781   Вызывает check(IsFileRequestInProgress())
2784 Если (bStopStreamingCalled)
2786   Завершает вызов без значения
2789 Если (StreamerState == EReplayStreamerState::Recording)
2791   Вызывает ConditionallyFlushStream()
2793 Иначе
2793   Если (StreamerState == EReplayStreamerState::Playback)
2795     Если (IsFileRequestPendingOrInProgress(EQueuedLocalFileRequestType::StartPlayback))
2798       Завершает вызов без значения
2803     Если (HighPriorityEndTime > 0 && StreamTimeRange.Contains(HighPriorityEndTime))
2805       Записывает в HighPriorityEndTime значение 0
2809     Если (StreamChunkIndex >= CurrentReplayInfo.DataChunks.Num() && !CurrentReplayInfo.bIsLive)
2812       Записывает в StreamAr.bAtEndOfReplay значение true
2815     Вызывает ConditionallyLoadNextChunk()
2816     Вызывает ConditionallyRefreshReplayInfo()
```

<a id="sym-1495694"></a>

## FLocalFileNetworkReplayStreamer::GetCachedFileContents

Source/Runtime/NetworkReplayStreaming/LocalFileNetworkReplayStreaming/Private/LocalFileNetworkReplayStreaming.cpp, строка 2820 · function

```
const TArray<uint8> & FLocalFileNetworkReplayStreamer::GetCachedFileContents(const FString & Filename) const
```

Границы Ctags · строки 2820–2836

```
2822 Объявляет — TArray<uint8>& Data = FileContentsCache.FindOrAdd(Filename);
2823 Если (Data.Num() == 0)
2826   Объявляет — FArchive* Ar = IFileManager::Get().CreateFileReader(*Filename, FILEREAD_AllowWrite);
2827   Если (Ar)
2829     Вызывает Data.AddUninitialized(IntCastChecked<int32>(Ar->TotalSize()))
2830     Вызывает Ar->Serialize(Data.GetData(), Data.Num())
2831     Операция — delete Ar
2835 Возвращает Data
```

<a id="sym-1495695"></a>

## FLocalFileNetworkReplayStreamer::CreateLocalFileReader

Source/Runtime/NetworkReplayStreaming/LocalFileNetworkReplayStreaming/Private/LocalFileNetworkReplayStreaming.cpp, строка 2838 · function

```
TSharedPtr<FArchive> FLocalFileNetworkReplayStreamer::CreateLocalFileReader(const FString & InFilename) const
```

AST · строки 2838–2851

```
2840 Вызывает LLM_SCOPE(ELLMTag::Replays)
2842 Если (bCacheFileReadsInMemory)
2844   Объявляет — const TArray<uint8>& Data = GetCachedFileContents(InFilename);
2845   Возвращает (Data.Num() > 0) ? MakeShareable(new FLargeMemoryReader((uint8*)Data.GetData(), Data.Num())) : nullptr
2847 Иначе
2849   Возвращает MakeShareable(IFileManager::Get().CreateFileReader(*InFilename, FILEREAD_AllowWrite))
```

<a id="sym-1495696"></a>

## FLocalFileNetworkReplayStreamer::CreateLocalFileWriter

Source/Runtime/NetworkReplayStreaming/LocalFileNetworkReplayStreaming/Private/LocalFileNetworkReplayStreaming.cpp, строка 2853 · function

```
TSharedPtr<FArchive> FLocalFileNetworkReplayStreamer::CreateLocalFileWriter(const FString & InFilename) const
```

AST · строки 2853–2856

```
2855 Возвращает MakeShareable(IFileManager::Get().CreateFileWriter(*InFilename, FILEWRITE_Append | FILEWRITE_AllowRead))
```

<a id="sym-1495697"></a>

## FLocalFileNetworkReplayStreamer::CreateLocalFileWriterForOverwrite

Source/Runtime/NetworkReplayStreaming/LocalFileNetworkReplayStreaming/Private/LocalFileNetworkReplayStreaming.cpp, строка 2858 · function

```
TSharedPtr<FArchive> FLocalFileNetworkReplayStreamer::CreateLocalFileWriterForOverwrite(const FString & InFilename) const
```

AST · строки 2858–2861

```
2860 Возвращает MakeShareable(IFileManager::Get().CreateFileWriter(*InFilename, FILEWRITE_AllowRead))
```

<a id="sym-1495698"></a>

## FLocalFileNetworkReplayStreamer::GetDemoPath

Source/Runtime/NetworkReplayStreaming/LocalFileNetworkReplayStreaming/Private/LocalFileNetworkReplayStreaming.cpp, строка 2863 · function

```
FString FLocalFileNetworkReplayStreamer::GetDemoPath() const
```

AST · строки 2863–2866

```
2865 Возвращает DemoSavePath
```

<a id="sym-1495699"></a>

## FLocalFileNetworkReplayStreamer::GetDemoFullFilename

Source/Runtime/NetworkReplayStreaming/LocalFileNetworkReplayStreaming/Private/LocalFileNetworkReplayStreaming.cpp, строка 2868 · function

```
FString FLocalFileNetworkReplayStreamer::GetDemoFullFilename(const FString & StreamName) const
```

AST · строки 2868–2872

```
2871 Возвращает GetDemoFullFilename(GetDemoPath(), StreamName)
```

<a id="sym-1495700"></a>

## FLocalFileNetworkReplayStreamer::GetDemoFullFilename

Source/Runtime/NetworkReplayStreaming/LocalFileNetworkReplayStreaming/Private/LocalFileNetworkReplayStreaming.cpp, строка 2874 · function

```
FString FLocalFileNetworkReplayStreamer::GetDemoFullFilename(const FString & DemoPath,const FString & StreamName)
```

AST · строки 2874–2886

```
2876 Если (FPaths::IsRelative(StreamName))
2879   Возвращает FPaths::Combine(*DemoPath, *StreamName) + FNetworkReplayStreaming::GetReplayFileExtension()
2881 Иначе
2884   Возвращает StreamName
```

<a id="sym-1495701"></a>

## FLocalFileNetworkReplayStreamer::GetDemoFreeStorageSpace

Source/Runtime/NetworkReplayStreaming/LocalFileNetworkReplayStreaming/Private/LocalFileNetworkReplayStreaming.cpp, строка 2888 · function

```
bool FLocalFileNetworkReplayStreamer::GetDemoFreeStorageSpace(uint64 & DiskFreeSpace,const FString & DemoPath)
```

AST · строки 2888–2939

```
2890 Ветка препроцессора — #if PLATFORM_USE_PLATFORM_FILE_MANAGED_STORAGE_WRAPPER
2891   Объявляет — int64 AllocatedUsed = 0;
2892   Объявляет — int64 AllocatedFree = 0;
2893   Объявляет — int64 AllocatedTotal = 0;
2894   Объявляет — bool bManagedStorageQueryResult = FPersistentStorageManager::Get().GetPersistentStorageUsage(DemoPath, AllocatedUsed, AllocatedFree, AllocatedTotal);
2896   Если (bManagedStorageQueryResult)
2898     Если (AllocatedTotal >= 0)
2900       Записывает в DiskFreeSpace значение 0
2901       Если (ensure(AllocatedFree >= 0))
2903         Записывает в DiskFreeSpace значение (uint64)AllocatedFree
2905       Возвращает true
2908   Иначе
2910     Вызывает UE_LOGF(LogLocalFileReplay, Log, "Failed to get persistent storage useage for %ls from the FPeristentStorageManager, falling back to global total disk size", *DemoPath)
2914 Объявляет — uint64 TotalDiskSpace = 0;
2915 Объявляет — uint64 TotalDiskFreeSpace = 0;
2916 Объявляет — bool bActualStorageQueryResult = FPlatformMisc::GetDiskTotalAndFreeSpace(DemoPath, TotalDiskSpace, TotalDiskFreeSpace);
2918 Если (!bActualStorageQueryResult)
2922   Объявляет — IFileManager& FileManager = IFileManager::Get();
2923   Если (!FileManager.DirectoryExists(*DemoPath) && FileManager.MakeDirectory(*DemoPath, true))
2925     Записывает в TotalDiskSpace значение 0
2926     Записывает в TotalDiskFreeSpace значение 0
2927     Записывает в bActualStorageQueryResult значение FPlatformMisc::GetDiskTotalAndFreeSpace(DemoPath, TotalDiskSpace, TotalDiskFreeSpace)
2930   Если (!bActualStorageQueryResult)
2932     Вызывает UE_LOGF(LogLocalFileReplay, Log, "FLocalFileNetworkReplayStreamer::GetDemoFreeStorageSpace. Unable to determine free space in %ls.", *DemoPath)
2933     Возвращает false
2937 Записывает в DiskFreeSpace значение TotalDiskFreeSpace
2938 Возвращает true
```

<a id="sym-1495702"></a>

## FLocalFileNetworkReplayStreamer::CleanUpOldReplays

Source/Runtime/NetworkReplayStreaming/LocalFileNetworkReplayStreaming/Private/LocalFileNetworkReplayStreaming.cpp, строка 2941 · function

```
bool FLocalFileNetworkReplayStreamer::CleanUpOldReplays(const FString & DemoPath,TArrayView<const FString> AdditionalRelativeDemoPaths)
```

AST · строки 2941–3064

```
2943 Объявляет — const int32 MaxDemos = FNetworkReplayStreaming::GetMaxNumberOfAutomaticReplays();
2944 Объявляет — const bool bUnlimitedDemos = (MaxDemos <= 0);
2945 Объявляет — const bool bUseDatePostfix = FNetworkReplayStreaming::UseDateTimeAsAutomaticReplayPostfix();
2946 Объявляет — const FString AutoPrefix = FNetworkReplayStreaming::GetAutomaticReplayPrefix();
2948 Объявляет — IFileManager& FileManager = IFileManager::Get();
2950 Если (!bUnlimitedDemos)
2952   Объявляет — uint64 TotalDiskFreeSpace = 0;
2954   Если (!GetDemoFreeStorageSpace(TotalDiskFreeSpace, DemoPath))
2957     Возвращает true
2960   Объявляет — uint64 MinFreeSpace = UE::Net::LocalFileReplay::CVarReplayRecordingMinSpace.GetValueOnAnyThread();
2963   Операция — struct FAutoReplayInfo { FString Path; FDateTime TimeStamp; // sort by timestamp (reverse order to get newest->oldest) bool operator<(const FAutoReplayInfo& Other) const { return Other.TimeStamp < TimeStamp; } }
2976   Объявляет — TArray<FAutoReplayInfo> SortedAutoReplays;
2978   Объявляет — const FString WildCardPath = GetDemoFullFilename(DemoPath, AutoPrefix + FString("*"));
2980   Объявляет — TArray<FString> FoundAutoReplays;
2981   Вызывает FileManager.FindFiles(FoundAutoReplays, *WildCardPath, /* bFiles= */ true, /* bDirectories= */ false)
2983   Вызывает SortedAutoReplays.Reserve(SortedAutoReplays.Num() + FoundAutoReplays.Num())
2984   Перебор — for (const FString& AutoReplay : FoundAutoReplays)
2987     Объявляет — FString AutoReplayPath = FPaths::Combine(DemoPath, AutoReplay);
2988     Объявляет — FDateTime Timestamp = FileManager.GetTimeStamp(*AutoReplayPath);
2989     Вызывает SortedAutoReplays.Add({ MoveTemp(AutoReplayPath), Timestamp })
2992   Вызывает SortedAutoReplays.Sort()
2995   Цикл с условием — while (SortedAutoReplays.Num() && ((TotalDiskFreeSpace < MinFreeSpace) || (SortedAutoReplays.Num() >= MaxDemos)))
2999     Объявляет — const FAutoReplayInfo OldestReplay = SortedAutoReplays.Pop(EAllowShrinking::No);
3002     Если (!ensureMsgf(FileManager.Delete(*OldestReplay.Path, /*bRequireExists=*/ true, /*bEvenIfReadOnly=*/ true), TEXT("FLocalFileNetworkReplayStreamer::CleanUpOldReplays: Failed to delete old replay %s"), *OldestReplay.Path))
3004       Вызывает UE_LOGF(LogLocalFileReplay, Warning, "FLocalFileNetworkReplayStreamer::CleanUpOldReplays. Unable to delete old replay %ls.", *OldestReplay.Path)
3005       Возвращает false
3008     Если (!GetDemoFreeStorageSpace(TotalDiskFreeSpace, DemoPath))
3010       Вызывает UE_LOGF(LogLocalFileReplay, Warning, "FLocalFileNetworkReplayStreamer::CleanUpOldReplays. Unable to refresh free space in %ls.", *DemoPath)
3011       Возвращает false
3015   Если (TotalDiskFreeSpace >= MinFreeSpace)
3017     Возвращает true
3021   Объявляет — TArray<FAutoReplayInfo> SortedAdditionalAutoReplays;
3022   Перебор — for (const FString& RelPath : AdditionalRelativeDemoPaths)
3024     Объявляет — const FString Path = FPaths::Combine(DemoPath, RelPath);
3025     Объявляет — const FString AdditionalWildCardPath = GetDemoFullFilename(Path, TEXT("*"));
3027     Объявляет — TArray<FString> FoundAdditionalReplays;
3028     Вызывает FileManager.FindFiles(FoundAdditionalReplays, *AdditionalWildCardPath, /* bFiles= */ true, /* bDirectories= */ false)
3030     Вызывает SortedAdditionalAutoReplays.Reserve(SortedAdditionalAutoReplays.Num() + FoundAdditionalReplays.Num())
3031     Перебор — for (const FString& AutoReplay : FoundAdditionalReplays)
3034       Объявляет — FString AutoReplayPath = FPaths::Combine(Path, AutoReplay);
3035       Объявляет — FDateTime Timestamp = FileManager.GetTimeStamp(*AutoReplayPath);
3036       Вызывает SortedAdditionalAutoReplays.Add({ MoveTemp(AutoReplayPath), Timestamp })
3039   Вызывает SortedAdditionalAutoReplays.Sort()
3042   Цикл с условием — while (SortedAdditionalAutoReplays.Num() && (TotalDiskFreeSpace < MinFreeSpace))
3045     Объявляет — const FAutoReplayInfo OldestReplay = SortedAdditionalAutoReplays.Pop(EAllowShrinking::No);
3048     Если (!ensureMsgf(FileManager.Delete(*OldestReplay.Path, /*bRequireExists=*/ true, /*bEvenIfReadOnly=*/ true), TEXT("FLocalFileNetworkReplayStreamer::CleanUpOldReplays: Failed to delete old replay %s"), *OldestReplay.Path))
3050       Вызывает UE_LOGF(LogLocalFileReplay, Warning, "FLocalFileNetworkReplayStreamer::CleanUpOldReplays. Unable to delete old replay %ls.", *OldestReplay.Path)
3051       Возвращает false
3054     Если (!GetDemoFreeStorageSpace(TotalDiskFreeSpace, DemoPath))
3056       Вызывает UE_LOGF(LogLocalFileReplay, Warning, "FLocalFileNetworkReplayStreamer::CleanUpOldReplays. Unable to refresh free space in %ls.", *DemoPath)
3057       Возвращает false
3061   Возвращает TotalDiskFreeSpace >= MinFreeSpace
3063 Возвращает true
```

<a id="sym-1495703"></a>

## FLocalFileNetworkReplayStreamer::CleanUpOldReplays::FAutoReplayInfo::operator <

Source/Runtime/NetworkReplayStreaming/LocalFileNetworkReplayStreaming/Private/LocalFileNetworkReplayStreaming.cpp, строка 2969 · function

```
bool FLocalFileNetworkReplayStreamer::CleanUpOldReplays::FAutoReplayInfo::operator <(const FAutoReplayInfo & Other) const
```

Результат определяет оператор < для левого операнда Other.TimeStamp и правого операнда TimeStamp.

AST · строки 2969–2972

```
2971 Возвращает Other.TimeStamp < TimeStamp
```

<a id="sym-1495704"></a>

## FLocalFileNetworkReplayStreamer::GetAutomaticDemoName

Source/Runtime/NetworkReplayStreaming/LocalFileNetworkReplayStreaming/Private/LocalFileNetworkReplayStreaming.cpp, строка 3066 · function

```
FString FLocalFileNetworkReplayStreamer::GetAutomaticDemoName() const
```

AST · строки 3066–3125

```
3068 Вызывает SCOPE_CYCLE_COUNTER(STAT_LocalReplay_AutomaticName)
3070 Объявляет — const int32 MaxDemos = FNetworkReplayStreaming::GetMaxNumberOfAutomaticReplays();
3071 Объявляет — const bool bUnlimitedDemos = (MaxDemos <= 0);
3072 Объявляет — const bool bUseDatePostfix = FNetworkReplayStreaming::UseDateTimeAsAutomaticReplayPostfix();
3073 Объявляет — const FString AutoPrefix = FNetworkReplayStreaming::GetAutomaticReplayPrefix();
3075 Объявляет — IFileManager& FileManager = IFileManager::Get();
3077 Если (bUseDatePostfix)
3079   Если (CleanUpOldReplays(GetDemoPath(), GetAdditionalRelativeDemoPaths()) == false)
3081     Возвращает FString()
3084   Объявляет — const FString FinalDemoName = UE::Net::LocalFileReplay::CVarbUsePlayerAccountIdPostfix->GetBool() ? AutoPrefix + GetLocalPlayerUniqueNetId() + "-" + FDateTime::Now().ToString() : AutoPrefix + FDateTime::Now().ToString();
3089   Вызывает UE_LOGF(LogLocalFileReplay, Verbose, "FLocalFileNetworkReplayStreamer::CleanUpOldReplays. FinalDemoName: %ls.", *FinalDemoName)
3091   Возвращает FinalDemoName
3093 Иначе
3095   Объявляет — FString FinalDemoName;
3096   Объявляет — FDateTime BestDateTime = FDateTime::MaxValue();
3098   Объявляет — int32 i = 1;
3099   Цикл с условием — while (bUnlimitedDemos || i <= MaxDemos)
3101     Объявляет — const FString DemoName = FString::Printf(TEXT("%s%i"), *AutoPrefix, i);
3102     Объявляет — const FString FullDemoName = GetDemoFullFilename(DemoName);
3104     Объявляет — FDateTime DateTime = FileManager.GetTimeStamp(*FullDemoName);
3105     Если (DateTime == FDateTime::MinValue())
3108       Записывает в FinalDemoName значение DemoName
3109       Выходит из ближайшего цикла или switch — break;
3111     Иначе
3111       Если (!bUnlimitedDemos && DateTime < BestDateTime)
3114         Записывает в FinalDemoName значение DemoName
3115         Записывает в BestDateTime значение DateTime
3118     Операция — ++i
3121   Вызывает UE_LOGF(LogLocalFileReplay, Verbose, "FLocalFileNetworkReplayStreamer::CleanUpOldReplays. FinalDemoName: %ls.", *FinalDemoName)
3123   Возвращает FinalDemoName
```

<a id="sym-1495705"></a>

## FLocalFileNetworkReplayStreamer::GetDefaultDemoSavePath

Source/Runtime/NetworkReplayStreaming/LocalFileNetworkReplayStreaming/Private/LocalFileNetworkReplayStreaming.cpp, строка 3127 · function

```
const FString & FLocalFileNetworkReplayStreamer::GetDefaultDemoSavePath()
```

Границы Ctags · строки 3127–3131

```
3129 Объявляет — static const FString DefaultDemoSavePath = FPaths::Combine(*FPaths::ProjectSavedDir(), TEXT("Demos/"));
3130 Возвращает DefaultDemoSavePath
```

<a id="sym-1495706"></a>

## FLocalFileNetworkReplayStreamer::GetLocalPlayerUniqueNetId

Source/Runtime/NetworkReplayStreaming/LocalFileNetworkReplayStreaming/Private/LocalFileNetworkReplayStreaming.cpp, строка 3133 · function

```
FString FLocalFileNetworkReplayStreamer::GetLocalPlayerUniqueNetId() const
```

AST · строки 3133–3154

```
3135 Если (GEngine)
3137   Если (UWorld* World = GWorld.GetReference())
3139     Если (const APlayerController* LocalPC = GEngine->GetFirstLocalPlayerController(World))
3141       Если (const ULocalPlayer* LocalPlayer = LocalPC->GetLocalPlayer())
3143         Объявляет — const FUniqueNetIdRepl LocalPlayerNetId = LocalPlayer->GetPreferredUniqueNetId();
3144         Если (LocalPlayerNetId.IsValid())
3146           Возвращает LocalPlayerNetId->ToString()
3153 Возвращает FString()
```

<a id="sym-1495707"></a>

## FLocalFileNetworkReplayStreamer::GetMaxFriendlyNameSize

Source/Runtime/NetworkReplayStreaming/LocalFileNetworkReplayStreaming/Private/LocalFileNetworkReplayStreaming.cpp, строка 3156 · function

```
uint32 FLocalFileNetworkReplayStreamer::GetMaxFriendlyNameSize() const
```

AST · строки 3156–3159

```
3158 Возвращает FLocalFileNetworkReplayStreamer::MaxFriendlyNameLen
```

<a id="sym-1495708"></a>

## FLocalFileNetworkReplayStreamer::DownloadHeader

Source/Runtime/NetworkReplayStreaming/LocalFileNetworkReplayStreaming/Private/LocalFileNetworkReplayStreaming.cpp, строка 3161 · function

```
void FLocalFileNetworkReplayStreamer::DownloadHeader(const FDownloadHeaderCallback & Delegate)
```

AST · строки 3161–3204

```
3163 Если (CurrentReplayInfo.bIsValid && CurrentReplayInfo.Chunks.IsValidIndex(CurrentReplayInfo.HeaderChunkIndex))
3165   Объявляет — const FLocalFileChunkInfo& ChunkInfo = CurrentReplayInfo.Chunks[CurrentReplayInfo.HeaderChunkIndex];
3167   Объявляет — int64 HeaderOffset = ChunkInfo.DataOffset;
3168   Объявляет — int32 HeaderSize = ChunkInfo.SizeInBytes;
3170   Вызывает AddDelegateFileRequestToQueue<FDownloadHeaderResult>(EQueuedLocalFileRequestType::ReadingHeader, [this, HeaderSize, HeaderOffset](TLocalFileRequestCommonData<FDownloadHeaderResult>& RequestData) { SCOPE_CYCLE_COUNTER(STAT_LocalReplay_ReadHeader); TArray<uint8>& HeaderData = RequestData.DataBuffer; const FString FullDemoFilename = GetDemoFullFilename(CurrentStreamName); TSharedPtr<FArchive> LocalFileReader = CreateLocalFileReader(FullDemoFilename); if (LocalFileReader.IsValid()) { HeaderData.AddUninitialized(HeaderSize); LocalFileReader->Seek(HeaderOffset); LocalFileReader->Serialize((void*)HeaderData.GetData(), HeaderData.Num()); RequestData.DelegateResult.Result = EStreamingOperationResult::Success; LocalFileReader = nullptr; } }, [this, Delegate](TLocalFileRequestCommonData<FDownloadHeaderResult>& RequestData) { HeaderAr.Buffer = MoveTemp(RequestData.DataBuffer); HeaderAr.Seek(0); Delegate.ExecuteIfBound(RequestData.DelegateResult); })
3200 Иначе
3202   Вызывает Delegate.ExecuteIfBound(FDownloadHeaderResult())
```

<a id="sym-1495709"></a>

## FLocalFileNetworkReplayStreamer::DownloadHeader::__anon41bfecaa2002

Source/Runtime/NetworkReplayStreaming/LocalFileNetworkReplayStreaming/Private/LocalFileNetworkReplayStreaming.cpp, строка 3172 · function

```
FLocalFileNetworkReplayStreamer::DownloadHeader::__anon41bfecaa2002(TLocalFileRequestCommonData<FDownloadHeaderResult>& RequestData)
```

Лямбда AST · строки 3172–3191

```
3171 Захват лямбды — [this, HeaderSize, HeaderOffset]
3173 Вызывает SCOPE_CYCLE_COUNTER(STAT_LocalReplay_ReadHeader)
3175 Объявляет — TArray<uint8>& HeaderData = RequestData.DataBuffer;
3177 Объявляет — const FString FullDemoFilename = GetDemoFullFilename(CurrentStreamName);
3179 Объявляет — TSharedPtr<FArchive> LocalFileReader = CreateLocalFileReader(FullDemoFilename);
3180 Если (LocalFileReader.IsValid())
3182   Вызывает HeaderData.AddUninitialized(HeaderSize)
3184   Вызывает LocalFileReader->Seek(HeaderOffset)
3185   Вызывает LocalFileReader->Serialize((void*)HeaderData.GetData(), HeaderData.Num())
3187   Записывает в RequestData.DelegateResult.Result значение EStreamingOperationResult::Success
3189   Записывает в LocalFileReader значение nullptr
```

<a id="sym-1495710"></a>

## FLocalFileNetworkReplayStreamer::DownloadHeader::__anon41bfecaa2102

Source/Runtime/NetworkReplayStreaming/LocalFileNetworkReplayStreaming/Private/LocalFileNetworkReplayStreaming.cpp, строка 3193 · function

```
FLocalFileNetworkReplayStreamer::DownloadHeader::__anon41bfecaa2102(TLocalFileRequestCommonData<FDownloadHeaderResult>& RequestData)
```

Лямбда AST · строки 3193–3198

```
3192 Захват лямбды — [this, Delegate]
3194 Записывает в HeaderAr.Buffer значение MoveTemp(RequestData.DataBuffer)
3195 Вызывает HeaderAr.Seek(0)
3197 Вызывает Delegate.ExecuteIfBound(RequestData.DelegateResult)
```

<a id="sym-1495711"></a>

## FLocalFileNetworkReplayStreamer::WriteHeader

Source/Runtime/NetworkReplayStreaming/LocalFileNetworkReplayStreaming/Private/LocalFileNetworkReplayStreaming.cpp, строка 3206 · function

```
void FLocalFileNetworkReplayStreamer::WriteHeader()
```

AST · строки 3206–3317

```
3208 Вызывает check(StreamAr.IsSaving())
3210 Если (CurrentStreamName.IsEmpty())
3213   Вызывает UE_LOGF(LogLocalFileReplay, Warning, "FLocalFileNetworkReplayStreamer::WriteHeader. No session name!")
3214   Завершает вызов без значения
3217 Если (HeaderAr.TotalSize() == 0)
3220   Вызывает UE_LOGF(LogLocalFileReplay, Warning, "FLocalFileNetworkReplayStreamer::WriteHeader. No header to upload")
3221   Завершает вызов без значения
3224 Если (!IsStreaming())
3226   Вызывает UE_LOGF(LogLocalFileReplay, Warning, "FLocalFileNetworkReplayStreamer::WriteHeader. Not currently streaming")
3227   Завершает вызов без значения
3230 Вызывает AddGenericRequestToQueue<ELocalFileReplayResult>(EQueuedLocalFileRequestType::WritingHeader, [this, HeaderData=MoveTemp(HeaderAr.Buffer)](ELocalFileReplayResult& ReplayResult) { SCOPE_CYCLE_COUNTER(STAT_LocalReplay_FlushHeader); if (LocalFileAr.IsValid()) { if (TaskReplayInfo.HeaderChunkIndex == INDEX_NONE) { // not expecting an existing header on disk, so check for it having been written by another process/client FLocalFileReplayInfo TestInfo; if (ReadReplayInfo(CurrentStreamName, TestInfo)) { UE_LOGF(LogLocalFileReplay, Error, "FLocalFileNetworkReplayStreamer::WriteHeader - Current file already has unexpected header"); ReplayResult = ELocalFileReplayResult::InvalidReplayInfo; return; } // append new chunk LocalFileAr->Seek(LocalFileAr->TotalSize()); } else { const int32 HeaderSize = TaskReplayInfo.Chunks[TaskReplayInfo.HeaderChunkIndex].SizeInBytes; LocalFileAr->Seek(TaskReplayInfo.Chunks[TaskReplayInfo.HeaderChunkIndex].TypeOffset); // reuse existing chunk if the size hasn't changed, otherwise, add a new one //@todo: add header data size, so we can differentiate and put a smaller header into the existing chunk space if (HeaderData.Num() != HeaderSize) { // clear chunk type so it will be skipped later ELocalFileChunkType ChunkType = ELocalFileChunkType::Unknown; *LocalFileAr << ChunkType; LocalFileAr->Seek(LocalFileAr->TotalSize()); TaskReplayInfo.Chunks[TaskReplayInfo.HeaderChunkIndex].ChunkType = ChunkType; TaskReplayInfo.HeaderChunkIndex = INDEX_NONE; } } const int32 TypeOffset = IntCastChecked<int32>(LocalFileAr->Tell()); ELocalFileChunkType ChunkType = ELocalFileChunkType::Header; *LocalFileAr << ChunkType; int32 ChunkSize = HeaderData.Num(); *LocalFileAr << ChunkSize; const int32 DataOffset = IntCastChecked<int32>(LocalFileAr->Tell()); LocalFileAr->Serialize((void*)HeaderData.GetData(), HeaderData.Num()); if (TaskReplayInfo.HeaderChunkIndex == INDEX_NONE) { FLocalFileChunkInfo& ChunkInfo = TaskReplayInfo.Chunks.AddDefaulted_GetRef(); ChunkInfo.ChunkType = ChunkType; ChunkInfo.TypeOffset = TypeOffset; ChunkInfo.DataOffset = DataOffset; ChunkInfo.SizeInBytes = ChunkSize; TaskReplayInfo.HeaderChunkIndex = TaskReplayInfo.Chunks.Num() - 1; } } else { ReplayResult = ELocalFileReplayResult::FileWriter; } }, [this](ELocalFileReplayResult& ReplayResult) { if (ReplayResult == ELocalFileReplayResult::Success) { UpdateCurrentReplayInfo(TaskReplayInfo, EUpdateReplayInfoFlags::None); } else { UE_LOGF(LogLocalFileReplay, Error, "FLocalFileNetworkReplayStreamer::WriteHeader failed."); SetLastError(ReplayResult); } })
3314 Вызывает HeaderAr.Reset()
3316 Записывает в LastChunkTime значение FPlatformTime::Seconds()
```

<a id="sym-1495712"></a>

## FLocalFileNetworkReplayStreamer::WriteHeader::__anon41bfecaa2202

Source/Runtime/NetworkReplayStreaming/LocalFileNetworkReplayStreaming/Private/LocalFileNetworkReplayStreaming.cpp, строка 3232 · function

```
FLocalFileNetworkReplayStreamer::WriteHeader::__anon41bfecaa2202(ELocalFileReplayResult& ReplayResult)
```

Лямбда AST · строки 3232–3299

```
3231 Захват лямбды — [this, HeaderData=MoveTemp(HeaderAr.Buffer)]
3233 Вызывает SCOPE_CYCLE_COUNTER(STAT_LocalReplay_FlushHeader)
3235 Если (LocalFileAr.IsValid())
3237   Если (TaskReplayInfo.HeaderChunkIndex == INDEX_NONE)
3240     Объявляет — FLocalFileReplayInfo TestInfo;
3241     Если (ReadReplayInfo(CurrentStreamName, TestInfo))
3243       Вызывает UE_LOGF(LogLocalFileReplay, Error, "FLocalFileNetworkReplayStreamer::WriteHeader - Current file already has unexpected header")
3244       Записывает в ReplayResult значение ELocalFileReplayResult::InvalidReplayInfo
3245       Завершает вызов без значения
3249     Вызывает LocalFileAr->Seek(LocalFileAr->TotalSize())
3251   Иначе
3253     Объявляет — const int32 HeaderSize = TaskReplayInfo.Chunks[TaskReplayInfo.HeaderChunkIndex].SizeInBytes;
3255     Вызывает LocalFileAr->Seek(TaskReplayInfo.Chunks[TaskReplayInfo.HeaderChunkIndex].TypeOffset)
3259     Если (HeaderData.Num() != HeaderSize)
3262       Объявляет — ELocalFileChunkType ChunkType = ELocalFileChunkType::Unknown;
3263       Операция — *LocalFileAr << ChunkType
3265       Вызывает LocalFileAr->Seek(LocalFileAr->TotalSize())
3267       Записывает в TaskReplayInfo.Chunks[TaskReplayInfo.HeaderChunkIndex].ChunkType значение ChunkType
3268       Записывает в TaskReplayInfo.HeaderChunkIndex значение INDEX_NONE
3272   Объявляет — const int32 TypeOffset = IntCastChecked<int32>(LocalFileAr->Tell());
3274   Объявляет — ELocalFileChunkType ChunkType = ELocalFileChunkType::Header;
3275   Операция — *LocalFileAr << ChunkType
3277   Объявляет — int32 ChunkSize = HeaderData.Num();
3278   Операция — *LocalFileAr << ChunkSize
3280   Объявляет — const int32 DataOffset = IntCastChecked<int32>(LocalFileAr->Tell());
3282   Вызывает LocalFileAr->Serialize((void*)HeaderData.GetData(), HeaderData.Num())
3284   Если (TaskReplayInfo.HeaderChunkIndex == INDEX_NONE)
3286     Объявляет — FLocalFileChunkInfo& ChunkInfo = TaskReplayInfo.Chunks.AddDefaulted_GetRef();
3287     Записывает в ChunkInfo.ChunkType значение ChunkType
3288     Записывает в ChunkInfo.TypeOffset значение TypeOffset
3289     Записывает в ChunkInfo.DataOffset значение DataOffset
3290     Записывает в ChunkInfo.SizeInBytes значение ChunkSize
3292     Записывает в TaskReplayInfo.HeaderChunkIndex значение TaskReplayInfo.Chunks.Num() - 1
3295 Иначе
3297   Записывает в ReplayResult значение ELocalFileReplayResult::FileWriter
```

<a id="sym-1495713"></a>

## FLocalFileNetworkReplayStreamer::WriteHeader::__anon41bfecaa2302

Source/Runtime/NetworkReplayStreaming/LocalFileNetworkReplayStreaming/Private/LocalFileNetworkReplayStreaming.cpp, строка 3301 · function

```
FLocalFileNetworkReplayStreamer::WriteHeader::__anon41bfecaa2302(ELocalFileReplayResult& ReplayResult)
```

Лямбда AST · строки 3301–3311

```
3300 Захват лямбды — [this]
3302 Если (ReplayResult == ELocalFileReplayResult::Success)
3304   Вызывает UpdateCurrentReplayInfo(TaskReplayInfo, EUpdateReplayInfoFlags::None)
3306 Иначе
3308   Вызывает UE_LOGF(LogLocalFileReplay, Error, "FLocalFileNetworkReplayStreamer::WriteHeader failed.")
3309   Вызывает SetLastError(ReplayResult)
```

<a id="sym-1495714"></a>

## FLocalFileNetworkReplayStreamer::RefreshHeader

Source/Runtime/NetworkReplayStreaming/LocalFileNetworkReplayStreaming/Private/LocalFileNetworkReplayStreaming.cpp, строка 3319 · function

```
void FLocalFileNetworkReplayStreamer::RefreshHeader()
```

AST · строки 3319–3330

```
3321 Вызывает AddSimpleRequestToQueue(EQueuedLocalFileRequestType::WriteHeader, []() { UE_LOGF(LogLocalFileReplay, Verbose, "FLocalFileNetworkReplayStreamer::RefreshHeader"); }, [this]() { WriteHeader(); })
```

<a id="sym-1495715"></a>

## FLocalFileNetworkReplayStreamer::RefreshHeader::__anon41bfecaa2402

Source/Runtime/NetworkReplayStreaming/LocalFileNetworkReplayStreaming/Private/LocalFileNetworkReplayStreaming.cpp, строка 3323 · function

```
FLocalFileNetworkReplayStreamer::RefreshHeader::__anon41bfecaa2402()
```

Лямбда AST · строки 3323–3325

```
3322 Захват лямбды — []
3324 Вызывает UE_LOGF(LogLocalFileReplay, Verbose, "FLocalFileNetworkReplayStreamer::RefreshHeader")
```

<a id="sym-1495716"></a>

## FLocalFileNetworkReplayStreamer::RefreshHeader::__anon41bfecaa2502

Source/Runtime/NetworkReplayStreaming/LocalFileNetworkReplayStreaming/Private/LocalFileNetworkReplayStreaming.cpp, строка 3327 · function

```
FLocalFileNetworkReplayStreamer::RefreshHeader::__anon41bfecaa2502()
```

Лямбда AST · строки 3327–3329

```
3326 Захват лямбды — [this]
3328 Вызывает WriteHeader()
```

<a id="sym-1495717"></a>

## FLocalFileNetworkReplayStreamer::SetHighPriorityTimeRange

Source/Runtime/NetworkReplayStreaming/LocalFileNetworkReplayStreaming/Private/LocalFileNetworkReplayStreaming.cpp, строка 3332 · function

```
void FLocalFileNetworkReplayStreamer::SetHighPriorityTimeRange(const uint32 StartTimeInMS,const uint32 EndTimeInMS)
```

Выполняет присваивание HighPriorityEndTime из EndTimeInMS. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 3332–3335

```
3334 Записывает в HighPriorityEndTime значение EndTimeInMS
```

<a id="sym-1495718"></a>

## FLocalFileNetworkReplayStreamer::IsDataAvailableForTimeRange

Source/Runtime/NetworkReplayStreaming/LocalFileNetworkReplayStreaming/Private/LocalFileNetworkReplayStreaming.cpp, строка 3337 · function

```
bool FLocalFileNetworkReplayStreamer::IsDataAvailableForTimeRange(const uint32 StartTimeInMS,const uint32 EndTimeInMS)
```

AST · строки 3337–3346

```
3339 Если (HasError())
3341   Возвращает false
3345 Возвращает (StreamTimeRange.Contains(StartTimeInMS) && StreamTimeRange.Contains(EndTimeInMS))
```

<a id="sym-1495719"></a>

## FLocalFileNetworkReplayStreamer::IsLoadingCheckpoint

Source/Runtime/NetworkReplayStreaming/LocalFileNetworkReplayStreaming/Private/LocalFileNetworkReplayStreaming.cpp, строка 3348 · function

```
bool FLocalFileNetworkReplayStreamer::IsLoadingCheckpoint() const
```

Возвращает результат IsFileRequestPendingOrInProgress с аргументами EQueuedLocalFileRequestType::ReadingCheckpoint. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 3348–3351

```
3350 Возвращает IsFileRequestPendingOrInProgress(EQueuedLocalFileRequestType::ReadingCheckpoint)
```

<a id="sym-1495720"></a>

## FLocalFileNetworkReplayStreamer::OnFileRequestComplete

Source/Runtime/NetworkReplayStreaming/LocalFileNetworkReplayStreaming/Private/LocalFileNetworkReplayStreaming.cpp, строка 3353 · function

```
void FLocalFileNetworkReplayStreamer::OnFileRequestComplete(const TSharedPtr<FQueuedLocalFileRequest,ESPMode::ThreadSafe> & Request)
```

AST · строки 3353–3361

```
3355 Если (Request.IsValid() && ActiveRequest.IsValid())
3357   Вызывает UE_LOGF(LogLocalFileReplay, Verbose, "FLocalFileNetworkReplayStreamer::OnFileRequestComplete. Type: %ls", EQueuedLocalFileRequestType::ToString(Request->GetRequestType()))
3359   Записывает в ActiveRequest значение nullptr
```

<a id="sym-1495721"></a>

## FLocalFileNetworkReplayStreamer::IsStreaming

Source/Runtime/NetworkReplayStreaming/LocalFileNetworkReplayStreaming/Private/LocalFileNetworkReplayStreaming.cpp, строка 3363 · function

```
bool FLocalFileNetworkReplayStreamer::IsStreaming() const
```

AST · строки 3363–3366

```
3365 Возвращает (StreamerState != EReplayStreamerState::Idle)
```

<a id="sym-1495722"></a>

## FLocalFileNetworkReplayStreamer::ConditionallyFlushStream

Source/Runtime/NetworkReplayStreaming/LocalFileNetworkReplayStreaming/Private/LocalFileNetworkReplayStreaming.cpp, строка 3368 · function

```
void FLocalFileNetworkReplayStreamer::ConditionallyFlushStream()
```

AST · строки 3368–3381

```
3370 Если ( IsFileRequestInProgress() || HasPendingFileRequests() )
3372   Завершает вызов без значения
3375 Объявляет — const float FLUSH_TIME_IN_SECONDS = UE::Net::LocalFileReplay::CVarChunkUploadDelayInSeconds.GetValueOnGameThread();
3377 Если ( FPlatformTime::Seconds() - LastChunkTime > FLUSH_TIME_IN_SECONDS )
3379   Вызывает FlushStream(CurrentReplayInfo.LengthInMS)
```

<a id="sym-1495723"></a>

## FLocalFileNetworkReplayStreamer::ConditionallyLoadNextChunk

Source/Runtime/NetworkReplayStreaming/LocalFileNetworkReplayStreaming/Private/LocalFileNetworkReplayStreaming.cpp, строка 3383 · function

```
void FLocalFileNetworkReplayStreamer::ConditionallyLoadNextChunk()
```

AST · строки 3383–3596

```
3385 Если (IsFileRequestPendingOrInProgress(EQueuedLocalFileRequestType::ReadingCheckpoint))
3388   Завершает вызов без значения
3391 Если (IsFileRequestPendingOrInProgress(EQueuedLocalFileRequestType::ReadingStream))
3394   Завершает вызов без значения
3397 Объявляет — const bool bMoreChunksDefinitelyAvailable = CurrentReplayInfo.DataChunks.IsValidIndex(StreamChunkIndex);
3398 Если (!bMoreChunksDefinitelyAvailable)
3401   Завершает вызов без значения
3405 Объявляет — const bool bHighPriorityMode = (HighPriorityEndTime > 0 && StreamTimeRange.Max < HighPriorityEndTime);
3406 Объявляет — const bool bReallyNeedToLoadChunk = bHighPriorityMode && bMoreChunksDefinitelyAvailable;
3409 Если (!bReallyNeedToLoadChunk)
3411   Объявляет — const double LoadElapsedTime = FPlatformTime::Seconds() - LastChunkTime;
3414   Если (LoadElapsedTime < UE::Net::LocalFileReplay::CVarMinLoadNextChunkDelaySeconds.GetValueOnAnyThread())
3416     Завершает вызов без значения
3419   Если ((StreamTimeRange.Max > StreamTimeRange.Min) && (StreamAr.TotalSize() > 0))
3422     Объявляет — const float PercentIn = StreamAr.TotalSize() > 0 ? (float)StreamAr.Tell() / (float)StreamAr.TotalSize() : 0.0f;
3423     Объявляет — const float TotalStreamTimeSeconds = (float)(StreamTimeRange.Size()) / 1000.0f;
3424     Объявляет — const float CurrentTime = TotalStreamTimeSeconds * PercentIn;
3425     Объявляет — const float TimeLeft = TotalStreamTimeSeconds - CurrentTime;
3428     Объявляет — const float MaxBufferedTimeSeconds = UE::Net::LocalFileReplay::CVarChunkUploadDelayInSeconds.GetValueOnAnyThread() * 0.5f;
3430     Если (TimeLeft > MaxBufferedTimeSeconds)
3433       Вызывает UE_LOGF(LogLocalFileReplay, VeryVerbose, "ConditionallyLoadNextChunk. Cancelling due buffer being large enough. TotalStreamTime: %2.2f, PercentIn: %2.2f, TimeLeft: %2.2f", TotalStreamTimeSeconds, PercentIn, TimeLeft)
3434       Завершает вызов без значения
3439 Вызывает UE_LOGF(LogLocalFileReplay, Log, "FLocalFileNetworkReplayStreamer::ConditionallyLoadNextChunk. Index: %d", StreamChunkIndex)
3441 Объявляет — int32 RequestedStreamChunkIndex = StreamChunkIndex;
3443 Вызывает AddCachedFileRequestToQueue<FStreamingResultBase>(EQueuedLocalFileRequestType::ReadingStream, CurrentReplayInfo.DataChunks[StreamChunkIndex].ChunkIndex, [this, RequestedStreamChunkIndex](TLocalFileRequestCommonData<FStreamingResultBase>& RequestData) { SCOPE_CYCLE_COUNTER(STAT_LocalReplay_ReadStream); LLM_SCOPE(ELLMTag::Replays); check(TaskReplayInfo.DataChunks.IsValidIndex(RequestedStreamChunkIndex)); RequestData.DataBuffer.Empty(); const FString FullDemoFilename = GetDemoFullFilename(CurrentStreamName); TSharedPtr<FArchive> LocalFileReader = CreateLocalFileReader(FullDemoFilename); if (LocalFileReader.IsValid()) { LocalFileReader->Seek(TaskReplayInfo.DataChunks[RequestedStreamChunkIndex].ReplayDataOffset); RequestData.DataBuffer.AddUninitialized(TaskReplayInfo.DataChunks[RequestedStreamChunkIndex].SizeInBytes); LocalFileReader->Serialize(RequestData.DataBuffer.GetData(), RequestData.DataBuffer.Num()); if (TaskReplayInfo.bEncrypted) { if (SupportsEncryption()) { SCOPE_CYCLE_COUNTER(STAT_LocalReplay_DecryptTime); TArray<uint8> DecryptedData; if (DecryptBuffer(RequestData.DataBuffer, DecryptedData, TaskReplayInfo.EncryptionKey)) { RequestData.DataBuffer = MoveTemp(DecryptedData); } else { UE_LOGF(LogLocalFileReplay, Error, "ConditionallyLoadNextChunk failed to decrypt data."); RequestData.DataBuffer.Empty(); RequestData.AsyncError = ELocalFileReplayResult::DecryptBuffer; return; } } else { UE_LOGF(LogLocalFileReplay, Error, "ConditionallyLoadNextChunk: Replay is marked encrypted but streamer does not support it."); RequestData.DataBuffer.Empty(); RequestData.AsyncError = ELocalFileReplayResult::EncryptionNotSupported; return; } } if (TaskReplayInfo.bCompressed) { if (SupportsCompression()) { SCOPE_CYCLE_COUNTER(STAT_LocalReplay_DecompressTime); TArray<uint8> UncompressedData; if (DecompressBuffer(RequestData.DataBuffer, UncompressedData)) { RequestData.DataBuffer = MoveTemp(UncompressedData); } else { UE_LOGF(LogLocalFileReplay, Error, "ConditionallyLoadNextChunk failed to uncompresss data."); RequestData.DataBuffer.Empty(); RequestData.AsyncError = ELocalFileReplayResult::DecompressBuffer; return; } } else { UE_LOGF(LogLocalFileReplay, Error, "ConditionallyLoadNextChunk: Replay is marked compressed but streamer does not support it."); RequestData.DataBuffer.Empty(); RequestData.AsyncError = ELocalFileReplayResult::CompressionNotSupported; return; } } LocalFileReader = nullptr; } }, [this, RequestedStreamChunkIndex](TLocalFileRequestCommonData<FStreamingResultBase>& RequestData) { LLM_SCOPE(ELLMTag::Replays); // Hijacking this error code to indicate a failure in encryption/compression if (RequestData.AsyncError != ELocalFileReplayResult::Success) { SetLastError(FLocalFileReplayResult(RequestData.AsyncError)); return; } // Make sure our stream chunk index didn't change under our feet
			if (RequestedStreamChunkIndex != StreamChunkIndex)
			{
				UE_LOGF(LogLocalFileReplay, Warning, "FLocalFileNetworkReplayStreamer::ConditionallyLoadNextChunk failed with requested chunk index mismatch.");

				StreamAr.Reset();
				SetLastError(ELocalFileReplayResult::StreamChunkIndexMismatch);
				return;
			}

			if (RequestData.DataBuffer.Num() > 0)
			{
				if (StreamAr.TotalSize() == 0)
				{
					StreamTimeRange.Min = CurrentReplayInfo.DataChunks[RequestedStreamChunkIndex].Time1;
				}

				// This is the new end of the stream
				StreamTimeRange.Max = CurrentReplayInfo.DataChunks[RequestedStreamChunkIndex].Time2;

				check(StreamTimeRange.IsValid());

				// make space before appending
				const int32 MaxBufferedChunks = UE::Net::LocalFileReplay::CVarMaxBufferedStreamChunks.GetValueOnAnyThread();
				if (MaxBufferedChunks > 0)
				{
					const int32 MinChunkIndex = FMath::Max(0, (RequestedStreamChunkIndex + 1) - MaxBufferedChunks);
					if (MinChunkIndex > 0)
					{
						const int32 TrimBytes = IntCastChecked<int32>(CurrentReplayInfo.DataChunks[MinChunkIndex].StreamOffset - StreamDataOffset);
						if (TrimBytes > 0)
						{
							// can't remove chunks if we're actively seeking within that data
							if (StreamAr.Tell() >= TrimBytes)
							{
								// don't realloc, we're about to append anyway StreamAr.Buffer.RemoveAt(0, TrimBytes, EAllowShrinking::No); StreamAr.Seek(StreamAr.Tell() - TrimBytes); StreamTimeRange.Min = CurrentReplayInfo.DataChunks[MinChunkIndex].Time1; StreamDataOffset += TrimBytes; check(StreamTimeRange.IsValid()); } } } } StreamAr.Buffer.Append(RequestData.DataBuffer); AddRequestToCache(CurrentReplayInfo.DataChunks[RequestedStreamChunkIndex].ChunkIndex, MoveTemp(RequestData.DataBuffer)); StreamChunkIndex++; } else if (HighPriorityEndTime != 0) { // We failed to load live content during fast forward HighPriorityEndTime = 0; } })
3595 Записывает в LastChunkTime значение FPlatformTime::Seconds()
```

<a id="sym-1495724"></a>

## FLocalFileNetworkReplayStreamer::ConditionallyLoadNextChunk::__anon41bfecaa2602

Source/Runtime/NetworkReplayStreaming/LocalFileNetworkReplayStreaming/Private/LocalFileNetworkReplayStreaming.cpp, строка 3445 · function

```
FLocalFileNetworkReplayStreamer::ConditionallyLoadNextChunk::__anon41bfecaa2602(TLocalFileRequestCommonData<FStreamingResultBase>& RequestData)
```

Лямбда AST · строки 3445–3522

```
3444 Захват лямбды — [this, RequestedStreamChunkIndex]
3446 Вызывает SCOPE_CYCLE_COUNTER(STAT_LocalReplay_ReadStream)
3447 Вызывает LLM_SCOPE(ELLMTag::Replays)
3449 Вызывает check(TaskReplayInfo.DataChunks.IsValidIndex(RequestedStreamChunkIndex))
3451 Вызывает RequestData.DataBuffer.Empty()
3453 Объявляет — const FString FullDemoFilename = GetDemoFullFilename(CurrentStreamName);
3455 Объявляет — TSharedPtr<FArchive> LocalFileReader = CreateLocalFileReader(FullDemoFilename);
3456 Если (LocalFileReader.IsValid())
3458   Вызывает LocalFileReader->Seek(TaskReplayInfo.DataChunks[RequestedStreamChunkIndex].ReplayDataOffset)
3460   Вызывает RequestData.DataBuffer.AddUninitialized(TaskReplayInfo.DataChunks[RequestedStreamChunkIndex].SizeInBytes)
3462   Вызывает LocalFileReader->Serialize(RequestData.DataBuffer.GetData(), RequestData.DataBuffer.Num())
3464   Если (TaskReplayInfo.bEncrypted)
3466     Если (SupportsEncryption())
3468       Вызывает SCOPE_CYCLE_COUNTER(STAT_LocalReplay_DecryptTime)
3470       Объявляет — TArray<uint8> DecryptedData;
3471       Если (DecryptBuffer(RequestData.DataBuffer, DecryptedData, TaskReplayInfo.EncryptionKey))
3473         Записывает в RequestData.DataBuffer значение MoveTemp(DecryptedData)
3475       Иначе
3477         Вызывает UE_LOGF(LogLocalFileReplay, Error, "ConditionallyLoadNextChunk failed to decrypt data.")
3478         Вызывает RequestData.DataBuffer.Empty()
3479         Записывает в RequestData.AsyncError значение ELocalFileReplayResult::DecryptBuffer
3480         Завершает вызов без значения
3483     Иначе
3485       Вызывает UE_LOGF(LogLocalFileReplay, Error, "ConditionallyLoadNextChunk: Replay is marked encrypted but streamer does not support it.")
3486       Вызывает RequestData.DataBuffer.Empty()
3487       Записывает в RequestData.AsyncError значение ELocalFileReplayResult::EncryptionNotSupported
3488       Завершает вызов без значения
3492   Если (TaskReplayInfo.bCompressed)
3494     Если (SupportsCompression())
3496       Вызывает SCOPE_CYCLE_COUNTER(STAT_LocalReplay_DecompressTime)
3498       Объявляет — TArray<uint8> UncompressedData;
3499       Если (DecompressBuffer(RequestData.DataBuffer, UncompressedData))
3501         Записывает в RequestData.DataBuffer значение MoveTemp(UncompressedData)
3503       Иначе
3505         Вызывает UE_LOGF(LogLocalFileReplay, Error, "ConditionallyLoadNextChunk failed to uncompresss data.")
3506         Вызывает RequestData.DataBuffer.Empty()
3507         Записывает в RequestData.AsyncError значение ELocalFileReplayResult::DecompressBuffer
3508         Завершает вызов без значения
3511     Иначе
3513       Вызывает UE_LOGF(LogLocalFileReplay, Error, "ConditionallyLoadNextChunk: Replay is marked compressed but streamer does not support it.")
3514       Вызывает RequestData.DataBuffer.Empty()
3515       Записывает в RequestData.AsyncError значение ELocalFileReplayResult::CompressionNotSupported
3516       Завершает вызов без значения
3520   Записывает в LocalFileReader значение nullptr
```

<a id="sym-1495725"></a>

## FLocalFileNetworkReplayStreamer::ConditionallyLoadNextChunk::__anon41bfecaa2702

Source/Runtime/NetworkReplayStreaming/LocalFileNetworkReplayStreaming/Private/LocalFileNetworkReplayStreaming.cpp, строка 3524 · function

```
FLocalFileNetworkReplayStreamer::ConditionallyLoadNextChunk::__anon41bfecaa2702(TLocalFileRequestCommonData<FStreamingResultBase>& RequestData)
```

Лямбда AST · строки 3524–3593

```
3523 Захват лямбды — [this, RequestedStreamChunkIndex]
3525 Вызывает LLM_SCOPE(ELLMTag::Replays)
3528 Если (RequestData.AsyncError != ELocalFileReplayResult::Success)
3530   Вызывает SetLastError(FLocalFileReplayResult(RequestData.AsyncError))
3531   Завершает вызов без значения
3535 Если (RequestedStreamChunkIndex != StreamChunkIndex)
3537   Вызывает UE_LOGF(LogLocalFileReplay, Warning, "FLocalFileNetworkReplayStreamer::ConditionallyLoadNextChunk failed with requested chunk index mismatch.")
3539   Вызывает StreamAr.Reset()
3540   Вызывает SetLastError(ELocalFileReplayResult::StreamChunkIndexMismatch)
3541   Завершает вызов без значения
3544 Если (RequestData.DataBuffer.Num() > 0)
3546   Если (StreamAr.TotalSize() == 0)
3548     Записывает в StreamTimeRange.Min значение CurrentReplayInfo.DataChunks[RequestedStreamChunkIndex].Time1
3552   Записывает в StreamTimeRange.Max значение CurrentReplayInfo.DataChunks[RequestedStreamChunkIndex].Time2
3554   Вызывает check(StreamTimeRange.IsValid())
3557   Объявляет — const int32 MaxBufferedChunks = UE::Net::LocalFileReplay::CVarMaxBufferedStreamChunks.GetValueOnAnyThread();
3558   Если (MaxBufferedChunks > 0)
3560     Объявляет — const int32 MinChunkIndex = FMath::Max(0, (RequestedStreamChunkIndex + 1) - MaxBufferedChunks);
3561     Если (MinChunkIndex > 0)
3563       Объявляет — const int32 TrimBytes = IntCastChecked<int32>(CurrentReplayInfo.DataChunks[MinChunkIndex].StreamOffset - StreamDataOffset);
3564       Если (TrimBytes > 0)
3567         Если (StreamAr.Tell() >= TrimBytes)
3570           Вызывает StreamAr.Buffer.RemoveAt(0, TrimBytes, EAllowShrinking::No)
3571           Вызывает StreamAr.Seek(StreamAr.Tell() - TrimBytes)
3573           Записывает в StreamTimeRange.Min значение CurrentReplayInfo.DataChunks[MinChunkIndex].Time1
3574           Обновляет StreamDataOffset операцией += с TrimBytes
3576           Вызывает check(StreamTimeRange.IsValid())
3582   Вызывает StreamAr.Buffer.Append(RequestData.DataBuffer)
3584   Вызывает AddRequestToCache(CurrentReplayInfo.DataChunks[RequestedStreamChunkIndex].ChunkIndex, MoveTemp(RequestData.DataBuffer))
3586   Операция — StreamChunkIndex++
3588 Иначе
3588   Если (HighPriorityEndTime != 0)
3591     Записывает в HighPriorityEndTime значение 0
```

<a id="sym-1495726"></a>

## FLocalFileNetworkReplayStreamer::ConditionallyRefreshReplayInfo

Source/Runtime/NetworkReplayStreaming/LocalFileNetworkReplayStreaming/Private/LocalFileNetworkReplayStreaming.cpp, строка 3598 · function

```
void FLocalFileNetworkReplayStreamer::ConditionallyRefreshReplayInfo()
```

AST · строки 3598–3630

```
3600 Если (IsFileRequestInProgress() || HasPendingFileRequests())
3602   Завершает вызов без значения
3605 Если (CurrentReplayInfo.bIsLive)
3607   Объявляет — const double REFRESH_REPLAYINFO_IN_SECONDS = 10.0;
3609   Если (FPlatformTime::Seconds() - LastRefreshTime > REFRESH_REPLAYINFO_IN_SECONDS)
3611     Объявляет — const int64 LastDataSize = CurrentReplayInfo.TotalDataSizeInBytes;
3612     Объявляет — const FString FullDemoFilename = GetDemoFullFilename(CurrentStreamName);
3614     Вызывает AddGenericRequestToQueue<ELocalFileReplayResult>(EQueuedLocalFileRequestType::RefreshingLiveStream, [this](ELocalFileReplayResult& ReplayResult) { ReadReplayInfo(CurrentStreamName, TaskReplayInfo); }, [this, LastDataSize](ELocalFileReplayResult& ReplayResult) { if (TaskReplayInfo.bIsValid && (TaskReplayInfo.TotalDataSizeInBytes != LastDataSize)) { UpdateCurrentReplayInfo(TaskReplayInfo, EUpdateReplayInfoFlags::FullUpdate); } })
3627     Записывает в LastRefreshTime значение FPlatformTime::Seconds()
```

<a id="sym-1495727"></a>

## FLocalFileNetworkReplayStreamer::ConditionallyRefreshReplayInfo::__anon41bfecaa2802

Source/Runtime/NetworkReplayStreaming/LocalFileNetworkReplayStreaming/Private/LocalFileNetworkReplayStreaming.cpp, строка 3616 · function

```
FLocalFileNetworkReplayStreamer::ConditionallyRefreshReplayInfo::__anon41bfecaa2802(ELocalFileReplayResult& ReplayResult)
```

Лямбда AST · строки 3616–3618

```
3615 Захват лямбды — [this]
3617 Вызывает ReadReplayInfo(CurrentStreamName, TaskReplayInfo)
```

<a id="sym-1495728"></a>

## FLocalFileNetworkReplayStreamer::ConditionallyRefreshReplayInfo::__anon41bfecaa2902

Source/Runtime/NetworkReplayStreaming/LocalFileNetworkReplayStreaming/Private/LocalFileNetworkReplayStreaming.cpp, строка 3620 · function

```
FLocalFileNetworkReplayStreamer::ConditionallyRefreshReplayInfo::__anon41bfecaa2902(ELocalFileReplayResult& ReplayResult)
```

Лямбда AST · строки 3620–3625

```
3619 Захват лямбды — [this, LastDataSize]
3621 Если (TaskReplayInfo.bIsValid && (TaskReplayInfo.TotalDataSizeInBytes != LastDataSize))
3623   Вызывает UpdateCurrentReplayInfo(TaskReplayInfo, EUpdateReplayInfoFlags::FullUpdate)
```

<a id="sym-1495729"></a>

## FLocalFileNetworkReplayStreamer::AddRequestToCache

Source/Runtime/NetworkReplayStreaming/LocalFileNetworkReplayStreaming/Private/LocalFileNetworkReplayStreaming.cpp, строка 3632 · function

```
void FLocalFileNetworkReplayStreamer::AddRequestToCache(int32 ChunkIndex,const TArray<uint8> & RequestData)
```

AST · строки 3632–3637

```
3634 Вызывает LLM_SCOPE(ELLMTag::Replays)
3635 Объявляет — TArray<uint8> DataCopy = RequestData;
3636 Вызывает AddRequestToCache(ChunkIndex, MoveTemp(DataCopy))
```

<a id="sym-1495730"></a>

## FLocalFileNetworkReplayStreamer::AddRequestToCache

Source/Runtime/NetworkReplayStreaming/LocalFileNetworkReplayStreaming/Private/LocalFileNetworkReplayStreaming.cpp, строка 3639 · function

```
void FLocalFileNetworkReplayStreamer::AddRequestToCache(int32 ChunkIndex,TArray<uint8> && RequestData)
```

AST · строки 3639–3662

```
3641 Если (!CurrentReplayInfo.bIsValid)
3643   Завершает вызов без значения
3646 Если (!CurrentReplayInfo.Chunks.IsValidIndex(ChunkIndex))
3648   Завершает вызов без значения
3651 Если (RequestData.Num() == 0)
3653   Завершает вызов без значения
3657 Вызывает LLM_SCOPE(ELLMTag::Replays)
3658 Вызывает RequestCache.Add(ChunkIndex, MakeShareable(new FCachedFileRequest(MoveTemp(RequestData), FPlatformTime::Seconds())))
3661 Вызывает CleanupRequestCache()
```

<a id="sym-1495731"></a>

## FLocalFileNetworkReplayStreamer::CleanupRequestCache

Source/Runtime/NetworkReplayStreaming/LocalFileNetworkReplayStreaming/Private/LocalFileNetworkReplayStreaming.cpp, строка 3664 · function

```
void FLocalFileNetworkReplayStreamer::CleanupRequestCache()
```

AST · строки 3664–3700

```
3667 Цикл с условием — while (RequestCache.Num())
3669   Объявляет — double OldestTime = 0.0;
3670   Объявляет — int32 OldestKey = INDEX_NONE;
3671   Объявляет — uint32 TotalSize = 0;
3673   Перебор — for (const auto& RequestPair : RequestCache)
3675     Объявляет — const TSharedPtr<FCachedFileRequest>& Request = RequestPair.Value;
3676     Если (Request.IsValid())
3678       Если ((OldestKey == INDEX_NONE) || Request->LastAccessTime < OldestTime)
3680         Записывает в OldestTime значение Request->LastAccessTime
3681         Записывает в OldestKey значение RequestPair.Key
3685       Обновляет TotalSize операцией += с Request->RequestData.Num()
3689   Вызывает check(OldestKey != INDEX_NONE)
3691   Объявляет — const uint32 MaxCacheSize = UE::Net::LocalFileReplay::CVarMaxCacheSize.GetValueOnAnyThread();
3693   Если (TotalSize <= MaxCacheSize)
3695     Выходит из ближайшего цикла или switch — break;
3698   Вызывает RequestCache.Remove(OldestKey)
```

<a id="sym-1495732"></a>

## FQueuedLocalFileRequest::CancelRequest

Source/Runtime/NetworkReplayStreaming/LocalFileNetworkReplayStreaming/Private/LocalFileNetworkReplayStreaming.cpp, строка 3702 · function

```
void FQueuedLocalFileRequest::CancelRequest()
```

Выполняет присваивание bCancelled из true. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 3702–3705

```
3704 Записывает в bCancelled значение true
```

<a id="sym-1495733"></a>

## FGenericQueuedLocalFileRequest::IssueRequest

Source/Runtime/NetworkReplayStreaming/LocalFileNetworkReplayStreaming/Private/LocalFileNetworkReplayStreaming.cpp, строка 3707 · function

```
void FGenericQueuedLocalFileRequest::IssueRequest()
```

AST · строки 3707–3727

```
3709 Объявляет — auto SharedRef = AsShared();
3711 Вызывает TGraphTask<TLocalFileAsyncGraphTask<void>>::CreateTask().ConstructAndDispatchWhenReady( [SharedRef]() { SharedRef->RequestFunction(); }, TPromise<void>([SharedRef]() { if (!SharedRef->bCancelled) { AsyncTask(ENamedThreads::GameThread, [SharedRef]() { SharedRef->FinishRequest(); }); } }) )
```

<a id="sym-1495734"></a>

## FGenericQueuedLocalFileRequest::IssueRequest::__anon41bfecaa2a02

Source/Runtime/NetworkReplayStreaming/LocalFileNetworkReplayStreaming/Private/LocalFileNetworkReplayStreaming.cpp, строка 3713 · function

```
FGenericQueuedLocalFileRequest::IssueRequest::__anon41bfecaa2a02()
```

Лямбда AST · строки 3713–3715

```
3712 Захват лямбды — [SharedRef]
3714 Вызывает SharedRef->RequestFunction()
```

<a id="sym-1495735"></a>

## FGenericQueuedLocalFileRequest::IssueRequest::__anon41bfecaa2b02

Source/Runtime/NetworkReplayStreaming/LocalFileNetworkReplayStreaming/Private/LocalFileNetworkReplayStreaming.cpp, строка 3717 · function

```
FGenericQueuedLocalFileRequest::IssueRequest::__anon41bfecaa2b02()
```

Лямбда AST · строки 3717–3725

```
3716 Захват лямбды — [SharedRef]
3718 Если (!SharedRef->bCancelled)
3720   Вызывает AsyncTask(ENamedThreads::GameThread, [SharedRef]() { SharedRef->FinishRequest(); })
```

<a id="sym-1495736"></a>

## FGenericQueuedLocalFileRequest::IssueRequest::__anon41bfecaa2b02::__anon41bfecaa2c02

Source/Runtime/NetworkReplayStreaming/LocalFileNetworkReplayStreaming/Private/LocalFileNetworkReplayStreaming.cpp, строка 3721 · function

```
FGenericQueuedLocalFileRequest::IssueRequest::__anon41bfecaa2b02::__anon41bfecaa2c02()
```

Лямбда AST · строки 3721–3723

```
3720 Захват лямбды — [SharedRef]
3722 Вызывает SharedRef->FinishRequest()
```

<a id="sym-1495737"></a>

## FGenericQueuedLocalFileRequest::FinishRequest

Source/Runtime/NetworkReplayStreaming/LocalFileNetworkReplayStreaming/Private/LocalFileNetworkReplayStreaming.cpp, строка 3729 · function

```
void FGenericQueuedLocalFileRequest::FinishRequest()
```

AST · строки 3729–3740

```
3731 Если (!bCancelled && Streamer.IsValid())
3733   Если (CompletionCallback)
3735     Вызывает CompletionCallback()
3738   Вызывает Streamer->OnFileRequestComplete(AsShared())
```

<a id="sym-1495738"></a>

## FLocalFileNetworkReplayStreamer::IsCheckpointTypeSupported

Source/Runtime/NetworkReplayStreaming/LocalFileNetworkReplayStreaming/Private/LocalFileNetworkReplayStreaming.cpp, строка 3742 · function

```
bool FLocalFileNetworkReplayStreamer::IsCheckpointTypeSupported(EReplayCheckpointType CheckpointType) const
```

AST · строки 3742–3755

```
3744 Объявляет — bool bSupported = false;
3746 Выбор ветви — switch (CheckpointType)
3748   Ветка EReplayCheckpointType::Full
3749   Ветка EReplayCheckpointType::Delta
3750     Записывает в bSupported значение true
3751     Выходит из ближайшего цикла или switch — break;
3754 Возвращает bSupported
```

<a id="sym-1495739"></a>

## FLocalFileNetworkReplayStreamer::UpdateCurrentReplayInfo

Source/Runtime/NetworkReplayStreaming/LocalFileNetworkReplayStreaming/Private/LocalFileNetworkReplayStreaming.cpp, строка 3757 · function

```
void FLocalFileNetworkReplayStreamer::UpdateCurrentReplayInfo(FLocalFileReplayInfo & ReplayInfo,EUpdateReplayInfoFlags UpdateFlags)
```

AST · строки 3757–3773

```
3759 Если (ensure(ReplayInfo.bIsValid))
3762   Объявляет — TArray<uint8> CurrentKey = CurrentReplayInfo.EncryptionKey;
3763   Объявляет — const int32 TotalLengthInMS = CurrentReplayInfo.LengthInMS;
3765   Записывает в CurrentReplayInfo значение ReplayInfo
3767   Если (!EnumHasAnyFlags(UpdateFlags, EUpdateReplayInfoFlags::FullUpdate))
3769     Записывает в CurrentReplayInfo.LengthInMS значение TotalLengthInMS
3770     Записывает в CurrentReplayInfo.EncryptionKey значение MoveTemp(CurrentKey)
```

<a id="sym-1495740"></a>

## FLocalFileNetworkReplayStreamer::GetDecompressedSizeBackCompat

Source/Runtime/NetworkReplayStreaming/LocalFileNetworkReplayStreaming/Private/LocalFileNetworkReplayStreaming.cpp, строка 3775 · function

```
int32 FLocalFileNetworkReplayStreamer::GetDecompressedSizeBackCompat(FArchive & InCompressed) const
```

AST · строки 3775–3778

```
3777 Возвращает 0
```

<a id="sym-1495741"></a>

## LexToString

Source/Runtime/NetworkReplayStreaming/LocalFileNetworkReplayStreaming/Private/LocalFileNetworkReplayStreaming.cpp, строка 3782 · function

```
const TCHAR * LexToString(ELocalFileReplayResult Enum)
```

AST с фрагментами · строки 3782–3799

```
3784 Объявляет — const TCHAR* ReturnVal = TEXT("::Invalid");
3786 Выбор ветви — switch (Enum)
3788   Вызывает FOREACH_ENUM_ELOCALFILEREPLAYRESULT(CASE_ELOCALFILEREPLAYRESULT_TO_TEXT_RET)
3791 Цикл с условием — while (*ReturnVal != ':')
3793   Операция — ReturnVal++
3796 Обновляет ReturnVal операцией += с 2
3798 Возвращает ReturnVal
```

<a id="sym-1495742"></a>

## IMPLEMENT_MODULE

Source/Runtime/NetworkReplayStreaming/LocalFileNetworkReplayStreaming/Private/LocalFileNetworkReplayStreaming.cpp, строка 3803 · function

```
IMPLEMENT_MODULE(FLocalFileNetworkReplayStreamingFactory,LocalFileNetworkReplayStreaming)
```

Границы Ctags · строки 3803–3810

```
3807 Объявляет — TSharedPtr<FLocalFileNetworkReplayStreamer> Streamer = MakeShared<FLocalFileNetworkReplayStreamer>();
3808 Вызывает LocalFileStreamers.Add(Streamer)
3809 Возвращает Streamer
```

<a id="sym-1495743"></a>

## FLocalFileNetworkReplayStreamingFactory::Tick

Source/Runtime/NetworkReplayStreaming/LocalFileNetworkReplayStreaming/Private/LocalFileNetworkReplayStreaming.cpp, строка 3812 · function

```
void FLocalFileNetworkReplayStreamingFactory::Tick(float DeltaTime)
```

AST · строки 3812–3831

```
3814 Цикл — for (int i = LocalFileStreamers.Num() - 1; i >= 0; i--)
3816   Вызывает check(LocalFileStreamers[i].IsValid())
3818   Вызывает LocalFileStreamers[i]->Tick(DeltaTime)
3821   Если (LocalFileStreamers[i].IsUnique() && !LocalFileStreamers[i]->HasPendingFileRequests())
3823     Если (LocalFileStreamers[i]->IsStreaming())
3825       Вызывает UE_LOGF(LogLocalFileReplay, Warning, "FLocalFileNetworkReplayStreamingFactory::Tick. Stream was stopped early.")
3828     Вызывает LocalFileStreamers.RemoveAt(i)
```

<a id="sym-1495744"></a>

## FLocalFileNetworkReplayStreamingFactory::HasAnyPendingRequests

Source/Runtime/NetworkReplayStreaming/LocalFileNetworkReplayStreaming/Private/LocalFileNetworkReplayStreaming.cpp, строка 3833 · function

```
bool FLocalFileNetworkReplayStreamingFactory::HasAnyPendingRequests() const
```

AST · строки 3833–3847

```
3835 Объявляет — bool bPendingRequests = false;
3837 Перебор — for (const TSharedPtr<FLocalFileNetworkReplayStreamer>& Streamer : LocalFileStreamers)
3839   Если (Streamer.IsValid() && Streamer->HasPendingFileRequests())
3841     Записывает в bPendingRequests значение true
3842     Выходит из ближайшего цикла или switch — break;
3846 Возвращает bPendingRequests
```

<a id="sym-1495745"></a>

## FLocalFileNetworkReplayStreamingFactory::Flush

Source/Runtime/NetworkReplayStreaming/LocalFileNetworkReplayStreaming/Private/LocalFileNetworkReplayStreaming.cpp, строка 3849 · function

```
void FLocalFileNetworkReplayStreamingFactory::Flush()
```

AST · строки 3849–3889

```
3851 Объявляет — bool bFlushStreamersOnShutdown = true;
3852 Вызывает GConfig->GetBool(TEXT("LocalFileNetworkReplayStreamingFactory"), TEXT("bFlushStreamersOnShutdown"), bFlushStreamersOnShutdown, GEngineIni)
3854 Если (bFlushStreamersOnShutdown)
3856   Объявляет — double MaxFlushTimeSeconds = -1.0;
3857   Вызывает GConfig->GetDouble(TEXT("LocalFileNetworkReplayStreamingFactory"), TEXT("MaxFlushTimeSeconds"), MaxFlushTimeSeconds, GEngineIni)
3859   Объявляет — double BeginWaitTime = FPlatformTime::Seconds();
3860   Объявляет — double LastTime = BeginWaitTime;
3861   Цикл с условием — while (HasAnyPendingRequests())
3863     Объявляет — const double AppTime = FPlatformTime::Seconds();
3864     Объявляет — const double TotalWait = AppTime - BeginWaitTime;
3866     Если ((MaxFlushTimeSeconds > 0) && (TotalWait > MaxFlushTimeSeconds))
3868       Вызывает UE_LOGF(LogLocalFileReplay, Display, "Abandoning streamer flush after waiting %0.2f seconds", TotalWait)
3869       Выходит из ближайшего цикла или switch — break;
3872     Объявляет — const float DeltaTime = FloatCastChecked<float>(AppTime - LastTime, UE::LWC::DefaultFloatPrecision);
3873     Вызывает Tick(DeltaTime)
3875     Записывает в LastTime значение AppTime
3877     Если (HasAnyPendingRequests())
3879       Вызывает FTaskGraphInterface::Get().ProcessThreadUntilIdle(ENamedThreads::GameThread)
3881       Если (FPlatformProcess::SupportsMultithreading())
3883         Вызывает UE_LOGF(LogLocalFileReplay, Display, "Sleeping 0.1s to wait for outstanding requests.")
3884         Вызывает FPlatformProcess::Sleep(0.1f)
```

<a id="sym-1495746"></a>

## FLocalFileNetworkReplayStreamingFactory::StartupModule

Source/Runtime/NetworkReplayStreaming/LocalFileNetworkReplayStreaming/Private/LocalFileNetworkReplayStreaming.cpp, строка 3891 · function

```
void FLocalFileNetworkReplayStreamingFactory::StartupModule()
```

AST · строки 3891–3894

```
3893 Вызывает FLocalFileNetworkReplayStreamer::CleanUpOldReplays(FLocalFileNetworkReplayStreamer::GetDefaultDemoSavePath())
```

<a id="sym-1495747"></a>

## FLocalFileNetworkReplayStreamingFactory::ShutdownModule

Source/Runtime/NetworkReplayStreaming/LocalFileNetworkReplayStreaming/Private/LocalFileNetworkReplayStreaming.cpp, строка 3896 · function

```
void FLocalFileNetworkReplayStreamingFactory::ShutdownModule()
```

Передаёт управление Flush без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 3896–3899

```
3898 Вызывает Flush()
```

<a id="sym-1495748"></a>

## FLocalFileNetworkReplayStreamingFactory::GetStatId

Source/Runtime/NetworkReplayStreaming/LocalFileNetworkReplayStreaming/Private/LocalFileNetworkReplayStreaming.cpp, строка 3901 · function

```
TStatId FLocalFileNetworkReplayStreamingFactory::GetStatId() const
```

Передаёт управление RETURN_QUICK_DECLARE_CYCLE_STAT с аргументами FLocalFileNetworkReplayStreamingFactory, STATGROUP_Tickables. Сам вызов записан как отдельная инструкция.

AST · строки 3901–3904

```
3903 Вызывает RETURN_QUICK_DECLARE_CYCLE_STAT(FLocalFileNetworkReplayStreamingFactory, STATGROUP_Tickables)
```

<a id="sym-1495749"></a>

## FLocalFileReplayCustomVersion::FLocalFileReplayCustomVersion

Source/Runtime/NetworkReplayStreaming/LocalFileNetworkReplayStreaming/Public/LocalFileNetworkReplayStreaming.h, строка 44 · prototype

```
FLocalFileReplayCustomVersion::FLocalFileReplayCustomVersion()
```

Явное объявление · строки 44–44

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1495750"></a>

## ENUM_CLASS_FLAGS

Source/Runtime/NetworkReplayStreaming/LocalFileNetworkReplayStreaming/Public/LocalFileNetworkReplayStreaming.h, строка 62 · prototype

```
ENUM_CLASS_FLAGS(EReadReplayInfoFlags)
```

[Одноимённые определения макроса](macros.md#macro-508)

<a id="sym-1495751"></a>

## ENUM_CLASS_FLAGS

Source/Runtime/NetworkReplayStreaming/LocalFileNetworkReplayStreaming/Public/LocalFileNetworkReplayStreaming.h, строка 70 · prototype

```
ENUM_CLASS_FLAGS(EUpdateReplayInfoFlags)
```

[Одноимённые определения макроса](macros.md#macro-508)

<a id="sym-1495752"></a>

## FLocalFileChunkInfo::FLocalFileChunkInfo

Source/Runtime/NetworkReplayStreaming/LocalFileNetworkReplayStreaming/Public/LocalFileNetworkReplayStreaming.h, строка 75 · function

```
FLocalFileChunkInfo::FLocalFileChunkInfo()
```

AST · строки 75–80

```
75 Инициализирует — : ChunkType(ELocalFileChunkType::Unknown), SizeInBytes(0), TypeOffset(0), DataOffset(0)
80 Пустое тело функции.
```

<a id="sym-1495753"></a>

## FLocalFileReplayDataInfo::FLocalFileReplayDataInfo

Source/Runtime/NetworkReplayStreaming/LocalFileNetworkReplayStreaming/Public/LocalFileNetworkReplayStreaming.h, строка 91 · function

```
FLocalFileReplayDataInfo::FLocalFileReplayDataInfo()
```

AST · строки 91–99

```
91 Инициализирует — : ChunkIndex(INDEX_NONE), Time1(0), Time2(0), SizeInBytes(0), MemorySizeInBytes(0), ReplayDataOffset(0), StreamOffset(0)
99 Пустое тело функции.
```

<a id="sym-1495754"></a>

## FLocalFileEventInfo::FLocalFileEventInfo

Source/Runtime/NetworkReplayStreaming/LocalFileNetworkReplayStreaming/Public/LocalFileNetworkReplayStreaming.h, строка 113 · function

```
FLocalFileEventInfo::FLocalFileEventInfo()
```

AST · строки 113–119

```
113 Инициализирует — : ChunkIndex(INDEX_NONE), Time1(0), Time2(0), SizeInBytes(0), EventDataOffset(0)
119 Пустое тело функции.
```

<a id="sym-1495755"></a>

## FLocalFileEventInfo::CountBytes

Source/Runtime/NetworkReplayStreaming/LocalFileNetworkReplayStreaming/Public/LocalFileNetworkReplayStreaming.h, строка 132 · prototype

```
void FLocalFileEventInfo::CountBytes(FArchive & Ar) const
```

[Разбор связанной реализации](symbols-1496.md#sym-1495594)

<a id="sym-1495756"></a>

## FLocalFileReplayInfo::FLocalFileReplayInfo

Source/Runtime/NetworkReplayStreaming/LocalFileNetworkReplayStreaming/Public/LocalFileNetworkReplayStreaming.h, строка 138 · function

```
FLocalFileReplayInfo::FLocalFileReplayInfo()
```

AST · строки 138–149

```
138 Инициализирует — : LengthInMS(0), NetworkVersion(0), Changelist(0), Timestamp(0), TotalDataSizeInBytes(0), bIsLive(false), bIsValid(false), bCompressed(false), bEncrypted(false), HeaderChunkIndex(INDEX_NONE)
149 Пустое тело функции.
```

<a id="sym-1495757"></a>

## FLocalFileReplayInfo::CountBytes

Source/Runtime/NetworkReplayStreaming/LocalFileNetworkReplayStreaming/Public/LocalFileNetworkReplayStreaming.h, строка 171 · prototype

```
void FLocalFileReplayInfo::CountBytes(FArchive & Ar) const
```

[Разбор связанной реализации](symbols-1496.md#sym-1495595)

<a id="sym-1495758"></a>

## FLocalFileStreamFArchive::FLocalFileStreamFArchive

Source/Runtime/NetworkReplayStreaming/LocalFileNetworkReplayStreaming/Public/LocalFileNetworkReplayStreaming.h, строка 179 · function

```
PRAGMA_DISABLE_DEPRECATION_WARNINGS FLocalFileStreamFArchive::FLocalFileStreamFArchive()
```

AST · строки 179–179

```
179 Инициализирует — : Pos(0), bAtEndOfReplay(false)
179 Пустое тело функции.
```

<a id="sym-1495759"></a>

## FLocalFileStreamFArchive::FLocalFileStreamFArchive

Source/Runtime/NetworkReplayStreaming/LocalFileNetworkReplayStreaming/Public/LocalFileNetworkReplayStreaming.h, строка 180 · prototype

```
FLocalFileStreamFArchive::FLocalFileStreamFArchive(const FLocalFileStreamFArchive &)
```

Явное объявление · строки 180–180

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1495760"></a>

## FLocalFileStreamFArchive::operator =

Source/Runtime/NetworkReplayStreaming/LocalFileNetworkReplayStreaming/Public/LocalFileNetworkReplayStreaming.h, строка 181 · prototype

```
FLocalFileStreamFArchive & FLocalFileStreamFArchive::operator =(const FLocalFileStreamFArchive &)
```

Явное объявление · строки 181–181

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1495761"></a>

## FLocalFileStreamFArchive::Serialize

Source/Runtime/NetworkReplayStreaming/LocalFileNetworkReplayStreaming/Public/LocalFileNetworkReplayStreaming.h, строка 184 · prototype

```
PRAGMA_ENABLE_DEPRECATION_WARNINGS void FLocalFileStreamFArchive::Serialize(void * V,int64 Length)
```

[Разбор связанной реализации](symbols-1496.md#sym-1495596)

<a id="sym-1495762"></a>

## FLocalFileStreamFArchive::Tell

Source/Runtime/NetworkReplayStreaming/LocalFileNetworkReplayStreaming/Public/LocalFileNetworkReplayStreaming.h, строка 185 · prototype

```
int64 FLocalFileStreamFArchive::Tell()
```

[Разбор связанной реализации](symbols-1496.md#sym-1495598)

<a id="sym-1495763"></a>

## FLocalFileStreamFArchive::TotalSize

Source/Runtime/NetworkReplayStreaming/LocalFileNetworkReplayStreaming/Public/LocalFileNetworkReplayStreaming.h, строка 186 · prototype

```
int64 FLocalFileStreamFArchive::TotalSize()
```

[Разбор связанной реализации](symbols-1496.md#sym-1495600)

<a id="sym-1495764"></a>

## FLocalFileStreamFArchive::Seek

Source/Runtime/NetworkReplayStreaming/LocalFileNetworkReplayStreaming/Public/LocalFileNetworkReplayStreaming.h, строка 187 · prototype

```
void FLocalFileStreamFArchive::Seek(int64 InPos)
```

[Разбор связанной реализации](symbols-1496.md#sym-1495601)

<a id="sym-1495765"></a>

## FLocalFileStreamFArchive::AtEnd

Source/Runtime/NetworkReplayStreaming/LocalFileNetworkReplayStreaming/Public/LocalFileNetworkReplayStreaming.h, строка 188 · prototype

```
bool FLocalFileStreamFArchive::AtEnd()
```

[Разбор связанной реализации](symbols-1496.md#sym-1495602)

<a id="sym-1495766"></a>

## FLocalFileStreamFArchive::Tell

Source/Runtime/NetworkReplayStreaming/LocalFileNetworkReplayStreaming/Public/LocalFileNetworkReplayStreaming.h, строка 190 · prototype

```
int64 FLocalFileStreamFArchive::Tell() const
```

[Разбор связанной реализации](symbols-1496.md#sym-1495597)

<a id="sym-1495767"></a>

## FLocalFileStreamFArchive::TotalSize

Source/Runtime/NetworkReplayStreaming/LocalFileNetworkReplayStreaming/Public/LocalFileNetworkReplayStreaming.h, строка 191 · prototype

```
int64 FLocalFileStreamFArchive::TotalSize() const
```

[Разбор связанной реализации](symbols-1496.md#sym-1495599)

<a id="sym-1495768"></a>

## FLocalFileStreamFArchive::Reset

Source/Runtime/NetworkReplayStreaming/LocalFileNetworkReplayStreaming/Public/LocalFileNetworkReplayStreaming.h, строка 193 · function

```
void FLocalFileStreamFArchive::Reset()
```

AST · строки 193–201

```
195 Вызывает Buffer.Reset()
196 Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS Pos = 0;
198 Объявляет — PRAGMA_ENABLE_DEPRECATION_WARNINGS bAtEndOfReplay = false;
200 Записывает в ArchivePos значение 0
```

<a id="sym-1495769"></a>

## EQueuedLocalFileRequestType::ToString

Source/Runtime/NetworkReplayStreaming/LocalFileNetworkReplayStreaming/Public/LocalFileNetworkReplayStreaming.h, строка 238 · function

```
const TCHAR * EQueuedLocalFileRequestType::ToString(EQueuedLocalFileRequestType::Type Type)
```

AST · строки 238–285

```
240 Выбор ветви — switch ( Type )
242   Ветка StartRecording
243     Возвращает TEXT( "StartRecording" )
244   Ветка WriteHeader
245     Возвращает TEXT( "WriteHeader" )
246   Ветка WritingHeader
247     Возвращает TEXT( "WritingHeader" )
248   Ветка WritingStream
249     Возвращает TEXT( "WritingStream" )
250   Ветка StopRecording
251     Возвращает TEXT( "StopRecording" )
252   Ветка StartPlayback
253     Возвращает TEXT( "StartPlayback" )
254   Ветка ReadingHeader
255     Возвращает TEXT( "ReadingHeader" )
256   Ветка ReadingStream
257     Возвращает TEXT( "ReadingStream" )
258   Ветка EnumeratingStreams
259     Возвращает TEXT( "EnumeratingStreams" )
260   Ветка WritingCheckpoint
261     Возвращает TEXT( "WritingCheckpoint" )
262   Ветка ReadingCheckpoint
263     Возвращает TEXT( "ReadingCheckpoint" )
264   Ветка UpdatingEvent
265     Возвращает TEXT( "UpdatingEvent" )
266   Ветка EnumeratingEvents
267     Возвращает TEXT( "EnumeratingEvents" )
268   Ветка RequestingEvent
269     Возвращает TEXT("RequestingEvent")
270   Ветка StopStreaming
271     Возвращает TEXT( "StopStreaming" )
272   Ветка DeletingFinishedStream
273     Возвращает TEXT( "DeletingFinishedStream" )
274   Ветка RefreshingLiveStream
275     Возвращает TEXT( "RefreshingLiveStream" )
276   Ветка KeepReplay
277     Возвращает TEXT( "KeepReplay" )
278   Ветка RenameReplay
279     Возвращает TEXT( "RenameReplay" )
280   Ветка RenameReplayFriendlyName
281     Возвращает TEXT( "RenameReplayFriendlyName" )
284 Возвращает TEXT( "Unknown EQueuedLocalFileRequestType type." )
```

<a id="sym-1495770"></a>

## DECLARE_NETRESULT_ENUM

Source/Runtime/NetworkReplayStreaming/LocalFileNetworkReplayStreaming/Public/LocalFileNetworkReplayStreaming.h, строка 305 · prototype

```
DECLARE_NETRESULT_ENUM(ELocalFileReplayResult)
```

[Одноимённые определения макроса](macros.md#macro-344)

<a id="sym-1495771"></a>

## LexToString

Source/Runtime/NetworkReplayStreaming/LocalFileNetworkReplayStreaming/Public/LocalFileNetworkReplayStreaming.h, строка 307 · prototype

```
const TCHAR * LexToString(ELocalFileReplayResult Enum)
```

[Разбор связанной реализации](symbols-1496.md#sym-1495741)

<a id="sym-1495772"></a>

## FCachedFileRequest::FCachedFileRequest

Source/Runtime/NetworkReplayStreaming/LocalFileNetworkReplayStreaming/Public/LocalFileNetworkReplayStreaming.h, строка 312 · function

```
FCachedFileRequest::FCachedFileRequest(const TArray<uint8> & InRequestData,const double InLastAccessTime)
```

AST · строки 312–316

```
313 Инициализирует — : RequestData(InRequestData) , LastAccessTime(InLastAccessTime)
315 Пустое тело функции.
```

<a id="sym-1495773"></a>

## FCachedFileRequest::FCachedFileRequest

Source/Runtime/NetworkReplayStreaming/LocalFileNetworkReplayStreaming/Public/LocalFileNetworkReplayStreaming.h, строка 318 · function

```
FCachedFileRequest::FCachedFileRequest(TArray<uint8> && InRequestData,const double InLastAccessTime)
```

AST · строки 318–322

```
319 Инициализирует — : RequestData(MoveTemp(InRequestData)) , LastAccessTime(InLastAccessTime)
321 Пустое тело функции.
```

<a id="sym-1495774"></a>

## FQueuedLocalFileRequest::FQueuedLocalFileRequest

Source/Runtime/NetworkReplayStreaming/LocalFileNetworkReplayStreaming/Public/LocalFileNetworkReplayStreaming.h, строка 331 · function

```
FQueuedLocalFileRequest::FQueuedLocalFileRequest(const TSharedPtr<FLocalFileNetworkReplayStreamer> & InStreamer,EQueuedLocalFileRequestType::Type InType)
```

AST · строки 331–336

```
332 Инициализирует — : Streamer(InStreamer) , RequestType(InType) , bCancelled(false)
335 Пустое тело функции.
```

<a id="sym-1495775"></a>

## FQueuedLocalFileRequest::~FQueuedLocalFileRequest

Source/Runtime/NetworkReplayStreaming/LocalFileNetworkReplayStreaming/Public/LocalFileNetworkReplayStreaming.h, строка 338 · prototype

```
FQueuedLocalFileRequest::~FQueuedLocalFileRequest()
```

Явное объявление · строки 338–338

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1495776"></a>

## FQueuedLocalFileRequest::GetRequestType

Source/Runtime/NetworkReplayStreaming/LocalFileNetworkReplayStreaming/Public/LocalFileNetworkReplayStreaming.h, строка 340 · function

```
EQueuedLocalFileRequestType::Type FQueuedLocalFileRequest::GetRequestType() const
```

AST · строки 340–340

```
340 Возвращает RequestType
```

<a id="sym-1495777"></a>

## FQueuedLocalFileRequest::GetCachedRequest

Source/Runtime/NetworkReplayStreaming/LocalFileNetworkReplayStreaming/Public/LocalFileNetworkReplayStreaming.h, строка 342 · function

```
bool FQueuedLocalFileRequest::GetCachedRequest()
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 342–342

```
342 Возвращает false
```

<a id="sym-1495778"></a>

## FQueuedLocalFileRequest::IssueRequest

Source/Runtime/NetworkReplayStreaming/LocalFileNetworkReplayStreaming/Public/LocalFileNetworkReplayStreaming.h, строка 343 · prototype

```
void FQueuedLocalFileRequest::IssueRequest()
```

Явное объявление · строки 343–343

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1495779"></a>

## FQueuedLocalFileRequest::FinishRequest

Source/Runtime/NetworkReplayStreaming/LocalFileNetworkReplayStreaming/Public/LocalFileNetworkReplayStreaming.h, строка 344 · prototype

```
void FQueuedLocalFileRequest::FinishRequest()
```

Явное объявление · строки 344–344

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1495780"></a>

## FQueuedLocalFileRequest::CancelRequest

Source/Runtime/NetworkReplayStreaming/LocalFileNetworkReplayStreaming/Public/LocalFileNetworkReplayStreaming.h, строка 346 · prototype

```
void FQueuedLocalFileRequest::CancelRequest()
```

[Разбор связанной реализации](symbols-1496.md#sym-1495732)

<a id="sym-1495781"></a>

## FGenericQueuedLocalFileRequest::FGenericQueuedLocalFileRequest

Source/Runtime/NetworkReplayStreaming/LocalFileNetworkReplayStreaming/Public/LocalFileNetworkReplayStreaming.h, строка 357 · function

```
FGenericQueuedLocalFileRequest::FGenericQueuedLocalFileRequest(const TSharedPtr<FLocalFileNetworkReplayStreamer> & InStreamer,EQueuedLocalFileRequestType::Type InType,TFunction<void ()> && InFunction,TFunction<void ()> && InCompletionCallback)
```

AST · строки 357–362

```
358 Инициализирует — : FQueuedLocalFileRequest(InStreamer, InType) , RequestFunction(MoveTemp(InFunction)) , CompletionCallback(MoveTemp(InCompletionCallback))
361 Пустое тело функции.
```

<a id="sym-1495782"></a>

## FGenericQueuedLocalFileRequest::IssueRequest

Source/Runtime/NetworkReplayStreaming/LocalFileNetworkReplayStreaming/Public/LocalFileNetworkReplayStreaming.h, строка 364 · prototype

```
void FGenericQueuedLocalFileRequest::IssueRequest()
```

[Разбор связанной реализации](symbols-1496.md#sym-1495733)

<a id="sym-1495783"></a>

## FGenericQueuedLocalFileRequest::FinishRequest

Source/Runtime/NetworkReplayStreaming/LocalFileNetworkReplayStreaming/Public/LocalFileNetworkReplayStreaming.h, строка 365 · prototype

```
void FGenericQueuedLocalFileRequest::FinishRequest()
```

[Разбор связанной реализации](symbols-1496.md#sym-1495737)

<a id="sym-1495784"></a>

## TLocalFileAsyncGraphTask::TLocalFileAsyncGraphTask

Source/Runtime/NetworkReplayStreaming/LocalFileNetworkReplayStreaming/Public/LocalFileNetworkReplayStreaming.h, строка 376 · function

```
TLocalFileAsyncGraphTask::TLocalFileAsyncGraphTask(TFunction<ResultType ()> && InFunction,TPromise<ResultType> && InPromise)
```

AST · строки 376–379

```
377 Инициализирует — : Function(MoveTemp(InFunction)) , Promise(MoveTemp(InPromise))
379 Пустое тело функции.
```

<a id="sym-1495785"></a>

## TLocalFileAsyncGraphTask::DoTask

Source/Runtime/NetworkReplayStreaming/LocalFileNetworkReplayStreaming/Public/LocalFileNetworkReplayStreaming.h, строка 383 · function

```
void TLocalFileAsyncGraphTask::DoTask(ENamedThreads::Type CurrentThread,const FGraphEventRef & MyCompletionGraphEvent)
```

Передаёт управление SetPromise с аргументами Promise, Function. Сам вызов записан как отдельная инструкция.

AST · строки 383–386

```
385 Вызывает SetPromise(Promise, Function)
```

<a id="sym-1495786"></a>

## TLocalFileAsyncGraphTask::GetDesiredThread

Source/Runtime/NetworkReplayStreaming/LocalFileNetworkReplayStreaming/Public/LocalFileNetworkReplayStreaming.h, строка 388 · function

```
ENamedThreads::Type TLocalFileAsyncGraphTask::GetDesiredThread()
```

AST · строки 388–391

```
390 Возвращает ENamedThreads::AnyBackgroundThreadNormalTask
```

<a id="sym-1495787"></a>

## TLocalFileAsyncGraphTask::GetStatId

Source/Runtime/NetworkReplayStreaming/LocalFileNetworkReplayStreaming/Public/LocalFileNetworkReplayStreaming.h, строка 393 · function

```
TStatId TLocalFileAsyncGraphTask::GetStatId() const
```

Передаёт управление RETURN_QUICK_DECLARE_CYCLE_STAT с аргументами TLocalFileAsyncGraphTask, STATGROUP_TaskGraphTasks. Сам вызов записан как отдельная инструкция.

AST · строки 393–396

```
395 Вызывает RETURN_QUICK_DECLARE_CYCLE_STAT(TLocalFileAsyncGraphTask, STATGROUP_TaskGraphTasks)
```

<a id="sym-1495788"></a>

## TLocalFileAsyncGraphTask::GetFuture

Source/Runtime/NetworkReplayStreaming/LocalFileNetworkReplayStreaming/Public/LocalFileNetworkReplayStreaming.h, строка 398 · function

```
TFuture<ResultType> TLocalFileAsyncGraphTask::GetFuture()
```

Возвращает результат Promise.GetFuture без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 398–401

```
400 Возвращает Promise.GetFuture()
```

<a id="sym-1495789"></a>

## TGenericQueuedLocalFileRequest::TGenericQueuedLocalFileRequest

Source/Runtime/NetworkReplayStreaming/LocalFileNetworkReplayStreaming/Public/LocalFileNetworkReplayStreaming.h, строка 412 · function

```
TGenericQueuedLocalFileRequest::TGenericQueuedLocalFileRequest(const TSharedPtr<FLocalFileNetworkReplayStreamer> & InStreamer,EQueuedLocalFileRequestType::Type InType,TFunction<void (StorageType &)> && InFunction,TFunction<void (StorageType &)> && InCompletionCallback)
```

AST · строки 412–418

```
413 Инициализирует — : FQueuedLocalFileRequest(InStreamer, InType) , Storage() , RequestFunction(MoveTemp(InFunction)) , CompletionCallback(MoveTemp(InCompletionCallback))
417 Пустое тело функции.
```

<a id="sym-1495790"></a>

## TGenericQueuedLocalFileRequest::IssueRequest

Source/Runtime/NetworkReplayStreaming/LocalFileNetworkReplayStreaming/Public/LocalFileNetworkReplayStreaming.h, строка 420 · function

```
void TGenericQueuedLocalFileRequest::IssueRequest()
```

AST · строки 420–439

```
422 Объявляет — auto SharedRef = this->AsShared();
424 Вызывает TGraphTask<TLocalFileAsyncGraphTask<void>>::CreateTask().ConstructAndDispatchWhenReady( [SharedRef]() { SharedRef->RequestFunction(SharedRef->Storage); }, TPromise<void>([SharedRef]() { if (!SharedRef->bCancelled) { AsyncTask(ENamedThreads::GameThread, [SharedRef]() { SharedRef->FinishRequest(); }); } }))
```

<a id="sym-1495791"></a>

## TGenericQueuedLocalFileRequest::IssueRequest::__anon606716130102

Source/Runtime/NetworkReplayStreaming/LocalFileNetworkReplayStreaming/Public/LocalFileNetworkReplayStreaming.h, строка 426 · function

```
TGenericQueuedLocalFileRequest::IssueRequest::__anon606716130102()
```

Лямбда AST · строки 426–428

```
425 Захват лямбды — [SharedRef]
427 Вызывает SharedRef->RequestFunction(SharedRef->Storage)
```

<a id="sym-1495792"></a>

## TGenericQueuedLocalFileRequest::IssueRequest::__anon606716130202

Source/Runtime/NetworkReplayStreaming/LocalFileNetworkReplayStreaming/Public/LocalFileNetworkReplayStreaming.h, строка 430 · function

```
TGenericQueuedLocalFileRequest::IssueRequest::__anon606716130202()
```

Лямбда AST · строки 430–438

```
429 Захват лямбды — [SharedRef]
431 Если (!SharedRef->bCancelled)
433   Вызывает AsyncTask(ENamedThreads::GameThread, [SharedRef]() { SharedRef->FinishRequest(); })
```

<a id="sym-1495793"></a>

## TGenericQueuedLocalFileRequest::IssueRequest::__anon606716130202::__anon606716130302

Source/Runtime/NetworkReplayStreaming/LocalFileNetworkReplayStreaming/Public/LocalFileNetworkReplayStreaming.h, строка 434 · function

```
TGenericQueuedLocalFileRequest::IssueRequest::__anon606716130202::__anon606716130302()
```

Лямбда AST · строки 434–436

```
433 Захват лямбды — [SharedRef]
435 Вызывает SharedRef->FinishRequest()
```

<a id="sym-1495794"></a>

## TGenericQueuedLocalFileRequest::FinishRequest

Source/Runtime/NetworkReplayStreaming/LocalFileNetworkReplayStreaming/Public/LocalFileNetworkReplayStreaming.h, строка 441 · function

```
void TGenericQueuedLocalFileRequest::FinishRequest()
```

AST · строки 441–452

```
443 Если (!bCancelled && this->Streamer.IsValid())
445   Если (CompletionCallback)
447     Вызывает CompletionCallback(Storage)
450   Вызывает this->Streamer->OnFileRequestComplete(this->AsShared())
```

<a id="sym-1495795"></a>

## TGenericCachedLocalFileRequest::TGenericCachedLocalFileRequest

Source/Runtime/NetworkReplayStreaming/LocalFileNetworkReplayStreaming/Public/LocalFileNetworkReplayStreaming.h, строка 482 · function

```
TGenericCachedLocalFileRequest::TGenericCachedLocalFileRequest(int32 InCacheKey,const TSharedPtr<FLocalFileNetworkReplayStreamer> & InStreamer,EQueuedLocalFileRequestType::Type InType,TFunction<void (TLocalFileRequestCommonData<DelegateResultType> &)> && InFunction,TFunction<void (TLocalFileRequestCommonData<DelegateResultType> &)> && InCompletionCallback)
```

AST · строки 482–485

```
483 Инициализирует — : TGenericQueuedLocalFileRequest<TLocalFileRequestCommonData<DelegateResultType>>(InStreamer, InType, MoveTemp(InFunction), MoveTemp(InCompletionCallback)) , CacheKey(InCacheKey)
485 Пустое тело функции.
```

<a id="sym-1495796"></a>

## TGenericCachedLocalFileRequest::GetCachedRequest

Source/Runtime/NetworkReplayStreaming/LocalFileNetworkReplayStreaming/Public/LocalFileNetworkReplayStreaming.h, строка 487 · function

```
bool TGenericCachedLocalFileRequest::GetCachedRequest()
```

AST · строки 487–499

```
489 Объявляет — TSharedPtr<FCachedFileRequest> CachedRequest = this->Streamer->RequestCache.FindRef(CacheKey);
490 Если (CachedRequest.IsValid())
493   Записывает в CachedRequest->LastAccessTime значение FPlatformTime::Seconds()
494   Записывает в this->Storage.DataBuffer значение CachedRequest->RequestData
495   Возвращает true
498 Возвращает false
```

<a id="sym-1495797"></a>

## DECLARE_MULTICAST_DELEGATE_TwoParams

Source/Runtime/NetworkReplayStreaming/LocalFileNetworkReplayStreaming/Public/LocalFileNetworkReplayStreaming.h, строка 505 · prototype

```
DECLARE_MULTICAST_DELEGATE_TwoParams(FOnLocalFileReplayFinishedWriting,const FString &,const FString &)
```

Явное объявление · строки 505–505

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnLocalFileReplayFinishedWriting,const FString &,const FString &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:58  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type, Param2Type))
```

<a id="sym-1495798"></a>

## FLocalFileNetworkReplayStreamer::FLocalFileNetworkReplayStreamer

Source/Runtime/NetworkReplayStreaming/LocalFileNetworkReplayStreaming/Public/LocalFileNetworkReplayStreaming.h, строка 513 · prototype

```
FLocalFileNetworkReplayStreamer::FLocalFileNetworkReplayStreamer()
```

[Разбор связанной реализации](symbols-1496.md#sym-1495603)

<a id="sym-1495799"></a>

## FLocalFileNetworkReplayStreamer::FLocalFileNetworkReplayStreamer

Source/Runtime/NetworkReplayStreaming/LocalFileNetworkReplayStreaming/Public/LocalFileNetworkReplayStreaming.h, строка 514 · prototype

```
FLocalFileNetworkReplayStreamer::FLocalFileNetworkReplayStreamer(const FString & InDemoSavePath)
```

[Разбор связанной реализации](symbols-1496.md#sym-1495604)

<a id="sym-1495800"></a>

## FLocalFileNetworkReplayStreamer::~FLocalFileNetworkReplayStreamer

Source/Runtime/NetworkReplayStreaming/LocalFileNetworkReplayStreaming/Public/LocalFileNetworkReplayStreaming.h, строка 515 · prototype

```
FLocalFileNetworkReplayStreamer::~FLocalFileNetworkReplayStreamer()
```

[Разбор связанной реализации](symbols-1496.md#sym-1495605)

<a id="sym-1495801"></a>

## FLocalFileNetworkReplayStreamer::StartStreaming

Source/Runtime/NetworkReplayStreaming/LocalFileNetworkReplayStreaming/Public/LocalFileNetworkReplayStreaming.h, строка 518 · prototype

```
void FLocalFileNetworkReplayStreamer::StartStreaming(const FStartStreamingParameters & Params,const FStartStreamingCallback & Delegate)
```

[Разбор связанной реализации](symbols-1496.md#sym-1495613)

Комментарий исходника

```
INetworkReplayStreamer implementation
```

<a id="sym-1495802"></a>

## FLocalFileNetworkReplayStreamer::StopStreaming

Source/Runtime/NetworkReplayStreaming/LocalFileNetworkReplayStreaming/Public/LocalFileNetworkReplayStreaming.h, строка 519 · prototype

```
void FLocalFileNetworkReplayStreamer::StopStreaming()
```

[Разбор связанной реализации](symbols-1496.md#sym-1495623)

<a id="sym-1495803"></a>

## FLocalFileNetworkReplayStreamer::GetHeaderArchive

Source/Runtime/NetworkReplayStreaming/LocalFileNetworkReplayStreaming/Public/LocalFileNetworkReplayStreaming.h, строка 520 · prototype

```
FArchive * FLocalFileNetworkReplayStreamer::GetHeaderArchive()
```

[Разбор связанной реализации](symbols-1496.md#sym-1495628)

<a id="sym-1495804"></a>

## FLocalFileNetworkReplayStreamer::GetStreamingArchive

Source/Runtime/NetworkReplayStreaming/LocalFileNetworkReplayStreaming/Public/LocalFileNetworkReplayStreaming.h, строка 521 · prototype

```
FArchive * FLocalFileNetworkReplayStreamer::GetStreamingArchive()
```

[Разбор связанной реализации](symbols-1496.md#sym-1495629)

<a id="sym-1495805"></a>

## FLocalFileNetworkReplayStreamer::GetCheckpointArchive

Source/Runtime/NetworkReplayStreaming/LocalFileNetworkReplayStreaming/Public/LocalFileNetworkReplayStreaming.h, строка 522 · prototype

```
FArchive * FLocalFileNetworkReplayStreamer::GetCheckpointArchive()
```

[Разбор связанной реализации](symbols-1496.md#sym-1495673)

<a id="sym-1495806"></a>

## FLocalFileNetworkReplayStreamer::FlushCheckpoint

Source/Runtime/NetworkReplayStreaming/LocalFileNetworkReplayStreaming/Public/LocalFileNetworkReplayStreaming.h, строка 523 · prototype

```
void FLocalFileNetworkReplayStreamer::FlushCheckpoint(const uint32 TimeInMS)
```

[Разбор связанной реализации](symbols-1496.md#sym-1495677)

<a id="sym-1495807"></a>

## FLocalFileNetworkReplayStreamer::GotoCheckpointIndex

Source/Runtime/NetworkReplayStreaming/LocalFileNetworkReplayStreaming/Public/LocalFileNetworkReplayStreaming.h, строка 524 · prototype

```
void FLocalFileNetworkReplayStreamer::GotoCheckpointIndex(const int32 CheckpointIndex,const FGotoCallback & Delegate,EReplayCheckpointType CheckpointType)
```

[Разбор связанной реализации](symbols-1496.md#sym-1495681)

<a id="sym-1495808"></a>

## FLocalFileNetworkReplayStreamer::GotoTimeInMS

Source/Runtime/NetworkReplayStreaming/LocalFileNetworkReplayStreaming/Public/LocalFileNetworkReplayStreaming.h, строка 525 · prototype

```
void FLocalFileNetworkReplayStreamer::GotoTimeInMS(const uint32 TimeInMS,const FGotoCallback & Delegate,EReplayCheckpointType CheckpointType)
```

[Разбор связанной реализации](symbols-1496.md#sym-1495688)

<a id="sym-1495809"></a>

## FLocalFileNetworkReplayStreamer::UpdateTotalDemoTime

Source/Runtime/NetworkReplayStreaming/LocalFileNetworkReplayStreaming/Public/LocalFileNetworkReplayStreaming.h, строка 526 · prototype

```
void FLocalFileNetworkReplayStreamer::UpdateTotalDemoTime(uint32 TimeInMS)
```

[Разбор связанной реализации](symbols-1496.md#sym-1495630)

<a id="sym-1495810"></a>

## FLocalFileNetworkReplayStreamer::UpdatePlaybackTime

Source/Runtime/NetworkReplayStreaming/LocalFileNetworkReplayStreaming/Public/LocalFileNetworkReplayStreaming.h, строка 527 · function

```
void FLocalFileNetworkReplayStreamer::UpdatePlaybackTime(uint32 TimeInMS)
```

AST · строки 527–527

```
527 Пустое тело функции.
```

<a id="sym-1495811"></a>

## FLocalFileNetworkReplayStreamer::GetTotalDemoTime

Source/Runtime/NetworkReplayStreaming/LocalFileNetworkReplayStreaming/Public/LocalFileNetworkReplayStreaming.h, строка 528 · function

```
uint32 FLocalFileNetworkReplayStreamer::GetTotalDemoTime() const
```

AST · строки 528–528

```
528 Возвращает CurrentReplayInfo.LengthInMS
```

<a id="sym-1495812"></a>

## FLocalFileNetworkReplayStreamer::IsDataAvailable

Source/Runtime/NetworkReplayStreaming/LocalFileNetworkReplayStreaming/Public/LocalFileNetworkReplayStreaming.h, строка 529 · prototype

```
bool FLocalFileNetworkReplayStreamer::IsDataAvailable() const
```

[Разбор связанной реализации](symbols-1496.md#sym-1495631)

<a id="sym-1495813"></a>

## FLocalFileNetworkReplayStreamer::SetHighPriorityTimeRange

Source/Runtime/NetworkReplayStreaming/LocalFileNetworkReplayStreaming/Public/LocalFileNetworkReplayStreaming.h, строка 530 · prototype

```
void FLocalFileNetworkReplayStreamer::SetHighPriorityTimeRange(const uint32 StartTimeInMS,const uint32 EndTimeInMS)
```

[Разбор связанной реализации](symbols-1496.md#sym-1495717)

<a id="sym-1495814"></a>

## FLocalFileNetworkReplayStreamer::IsDataAvailableForTimeRange

Source/Runtime/NetworkReplayStreaming/LocalFileNetworkReplayStreaming/Public/LocalFileNetworkReplayStreaming.h, строка 531 · prototype

```
bool FLocalFileNetworkReplayStreamer::IsDataAvailableForTimeRange(const uint32 StartTimeInMS,const uint32 EndTimeInMS)
```

[Разбор связанной реализации](symbols-1496.md#sym-1495718)

<a id="sym-1495815"></a>

## FLocalFileNetworkReplayStreamer::IsLoadingCheckpoint

Source/Runtime/NetworkReplayStreaming/LocalFileNetworkReplayStreaming/Public/LocalFileNetworkReplayStreaming.h, строка 532 · prototype

```
bool FLocalFileNetworkReplayStreamer::IsLoadingCheckpoint() const
```

[Разбор связанной реализации](symbols-1496.md#sym-1495719)

<a id="sym-1495816"></a>

## FLocalFileNetworkReplayStreamer::IsLive

Source/Runtime/NetworkReplayStreaming/LocalFileNetworkReplayStreaming/Public/LocalFileNetworkReplayStreaming.h, строка 533 · prototype

```
bool FLocalFileNetworkReplayStreamer::IsLive() const
```

[Разбор связанной реализации](symbols-1496.md#sym-1495632)

<a id="sym-1495817"></a>

## FLocalFileNetworkReplayStreamer::DeleteFinishedStream

Source/Runtime/NetworkReplayStreaming/LocalFileNetworkReplayStreaming/Public/LocalFileNetworkReplayStreaming.h, строка 534 · prototype

```
void FLocalFileNetworkReplayStreamer::DeleteFinishedStream(const FString & StreamName,const FDeleteFinishedStreamCallback & Delegate)
```

[Разбор связанной реализации](symbols-1496.md#sym-1495635)

<a id="sym-1495818"></a>

## FLocalFileNetworkReplayStreamer::DeleteFinishedStream

Source/Runtime/NetworkReplayStreaming/LocalFileNetworkReplayStreaming/Public/LocalFileNetworkReplayStreaming.h, строка 535 · prototype

```
void FLocalFileNetworkReplayStreamer::DeleteFinishedStream(const FString & StreamName,const int32 UserIndex,const FDeleteFinishedStreamCallback & Delegate)
```

[Разбор связанной реализации](symbols-1496.md#sym-1495634)

<a id="sym-1495819"></a>

## FLocalFileNetworkReplayStreamer::EnumerateStreams

Source/Runtime/NetworkReplayStreaming/LocalFileNetworkReplayStreaming/Public/LocalFileNetworkReplayStreaming.h, строка 536 · prototype

```
void FLocalFileNetworkReplayStreamer::EnumerateStreams(const FNetworkReplayVersion & InReplayVersion,const int32 UserIndex,const FString & MetaString,const TArray<FString> & ExtraParms,const FEnumerateStreamsCallback & Delegate)
```

[Разбор связанной реализации](symbols-1496.md#sym-1495638)

<a id="sym-1495820"></a>

## FLocalFileNetworkReplayStreamer::EnumerateRecentStreams

Source/Runtime/NetworkReplayStreaming/LocalFileNetworkReplayStreaming/Public/LocalFileNetworkReplayStreaming.h, строка 537 · prototype

```
void FLocalFileNetworkReplayStreamer::EnumerateRecentStreams(const FNetworkReplayVersion & ReplayVersion,const int32 UserIndex,const FEnumerateStreamsCallback & Delegate)
```

[Разбор связанной реализации](symbols-1496.md#sym-1495640)

<a id="sym-1495821"></a>

## FLocalFileNetworkReplayStreamer::AddUserToReplay

Source/Runtime/NetworkReplayStreaming/LocalFileNetworkReplayStreaming/Public/LocalFileNetworkReplayStreaming.h, строка 538 · prototype

```
void FLocalFileNetworkReplayStreamer::AddUserToReplay(const FString & UserString)
```

[Разбор связанной реализации](symbols-1496.md#sym-1495641)

<a id="sym-1495822"></a>

## FLocalFileNetworkReplayStreamer::AddEvent

Source/Runtime/NetworkReplayStreaming/LocalFileNetworkReplayStreaming/Public/LocalFileNetworkReplayStreaming.h, строка 539 · prototype

```
void FLocalFileNetworkReplayStreamer::AddEvent(const uint32 TimeInMS,const FString & Group,const FString & Meta,const TArray<uint8> & Data)
```

[Разбор связанной реализации](symbols-1496.md#sym-1495642)

<a id="sym-1495823"></a>

## FLocalFileNetworkReplayStreamer::AddOrUpdateEvent

Source/Runtime/NetworkReplayStreaming/LocalFileNetworkReplayStreaming/Public/LocalFileNetworkReplayStreaming.h, строка 540 · prototype

```
void FLocalFileNetworkReplayStreamer::AddOrUpdateEvent(const FString & Name,const uint32 TimeInMS,const FString & Group,const FString & Meta,const TArray<uint8> & Data)
```

[Разбор связанной реализации](symbols-1496.md#sym-1495643)

<a id="sym-1495824"></a>

## FLocalFileNetworkReplayStreamer::EnumerateEvents

Source/Runtime/NetworkReplayStreaming/LocalFileNetworkReplayStreaming/Public/LocalFileNetworkReplayStreaming.h, строка 541 · prototype

```
void FLocalFileNetworkReplayStreamer::EnumerateEvents(const FString & Group,const FEnumerateEventsCallback & Delegate)
```

[Разбор связанной реализации](symbols-1496.md#sym-1495648)

<a id="sym-1495825"></a>

## FLocalFileNetworkReplayStreamer::EnumerateEvents

Source/Runtime/NetworkReplayStreaming/LocalFileNetworkReplayStreaming/Public/LocalFileNetworkReplayStreaming.h, строка 542 · prototype

```
void FLocalFileNetworkReplayStreamer::EnumerateEvents(const FString & ReplayName,const FString & Group,const FEnumerateEventsCallback & Delegate)
```

[Разбор связанной реализации](symbols-1496.md#sym-1495647)

<a id="sym-1495826"></a>

## FLocalFileNetworkReplayStreamer::EnumerateEvents

Source/Runtime/NetworkReplayStreaming/LocalFileNetworkReplayStreaming/Public/LocalFileNetworkReplayStreaming.h, строка 543 · prototype

```
void FLocalFileNetworkReplayStreamer::EnumerateEvents(const FString & ReplayName,const FString & Group,const int32 UserIndex,const FEnumerateEventsCallback & Delegate)
```

[Разбор связанной реализации](symbols-1496.md#sym-1495646)

<a id="sym-1495827"></a>

## FLocalFileNetworkReplayStreamer::RequestEventData

Source/Runtime/NetworkReplayStreaming/LocalFileNetworkReplayStreaming/Public/LocalFileNetworkReplayStreaming.h, строка 544 · prototype

```
void FLocalFileNetworkReplayStreamer::RequestEventData(const FString & EventID,const FRequestEventDataCallback & Delegate)
```

[Разбор связанной реализации](symbols-1496.md#sym-1495653)

<a id="sym-1495828"></a>

## FLocalFileNetworkReplayStreamer::RequestEventData

Source/Runtime/NetworkReplayStreaming/LocalFileNetworkReplayStreaming/Public/LocalFileNetworkReplayStreaming.h, строка 545 · prototype

```
void FLocalFileNetworkReplayStreamer::RequestEventData(const FString & ReplayName,const FString & EventID,const FRequestEventDataCallback & Delegate)
```

[Разбор связанной реализации](symbols-1496.md#sym-1495652)

<a id="sym-1495829"></a>

## FLocalFileNetworkReplayStreamer::RequestEventData

Source/Runtime/NetworkReplayStreaming/LocalFileNetworkReplayStreaming/Public/LocalFileNetworkReplayStreaming.h, строка 546 · prototype

```
void FLocalFileNetworkReplayStreamer::RequestEventData(const FString & ReplayName,const FString & EventId,const int32 UserIndex,const FRequestEventDataCallback & Delegate)
```

[Разбор связанной реализации](symbols-1496.md#sym-1495651)

<a id="sym-1495830"></a>

## FLocalFileNetworkReplayStreamer::RequestEventGroupData

Source/Runtime/NetworkReplayStreaming/LocalFileNetworkReplayStreaming/Public/LocalFileNetworkReplayStreaming.h, строка 547 · prototype

```
void FLocalFileNetworkReplayStreamer::RequestEventGroupData(const FString & Group,const FRequestEventGroupDataCallback & Delegate)
```

[Разбор связанной реализации](symbols-1496.md#sym-1495656)

<a id="sym-1495831"></a>

## FLocalFileNetworkReplayStreamer::RequestEventGroupData

Source/Runtime/NetworkReplayStreaming/LocalFileNetworkReplayStreaming/Public/LocalFileNetworkReplayStreaming.h, строка 548 · prototype

```
void FLocalFileNetworkReplayStreamer::RequestEventGroupData(const FString & ReplayName,const FString & Group,const FRequestEventGroupDataCallback & Delegate)
```

[Разбор связанной реализации](symbols-1496.md#sym-1495657)

<a id="sym-1495832"></a>

## FLocalFileNetworkReplayStreamer::RequestEventGroupData

Source/Runtime/NetworkReplayStreaming/LocalFileNetworkReplayStreaming/Public/LocalFileNetworkReplayStreaming.h, строка 549 · prototype

```
void FLocalFileNetworkReplayStreamer::RequestEventGroupData(const FString & ReplayName,const FString & Group,const int32 UserIndex,const FRequestEventGroupDataCallback & Delegate)
```

[Разбор связанной реализации](symbols-1496.md#sym-1495658)

<a id="sym-1495833"></a>

## FLocalFileNetworkReplayStreamer::SearchEvents

Source/Runtime/NetworkReplayStreaming/LocalFileNetworkReplayStreaming/Public/LocalFileNetworkReplayStreaming.h, строка 550 · prototype

```
void FLocalFileNetworkReplayStreamer::SearchEvents(const FString & EventGroup,const FSearchEventsCallback & Delegate)
```

[Разбор связанной реализации](symbols-1496.md#sym-1495660)

<a id="sym-1495834"></a>

## FLocalFileNetworkReplayStreamer::KeepReplay

Source/Runtime/NetworkReplayStreaming/LocalFileNetworkReplayStreaming/Public/LocalFileNetworkReplayStreaming.h, строка 551 · prototype

```
void FLocalFileNetworkReplayStreamer::KeepReplay(const FString & ReplayName,const bool bKeep,const FKeepReplayCallback & Delegate)
```

[Разбор связанной реализации](symbols-1496.md#sym-1495662)

<a id="sym-1495835"></a>

## FLocalFileNetworkReplayStreamer::KeepReplay

Source/Runtime/NetworkReplayStreaming/LocalFileNetworkReplayStreaming/Public/LocalFileNetworkReplayStreaming.h, строка 552 · prototype

```
void FLocalFileNetworkReplayStreamer::KeepReplay(const FString & ReplayName,const bool bKeep,const int32 UserIndex,const FKeepReplayCallback & Delegate)
```

[Разбор связанной реализации](symbols-1496.md#sym-1495661)

<a id="sym-1495836"></a>

## FLocalFileNetworkReplayStreamer::RenameReplayFriendlyName

Source/Runtime/NetworkReplayStreaming/LocalFileNetworkReplayStreaming/Public/LocalFileNetworkReplayStreaming.h, строка 553 · prototype

```
void FLocalFileNetworkReplayStreamer::RenameReplayFriendlyName(const FString & ReplayName,const FString & NewFriendlyName,const FRenameReplayCallback & Delegate)
```

[Разбор связанной реализации](symbols-1496.md#sym-1495666)

<a id="sym-1495837"></a>

## FLocalFileNetworkReplayStreamer::RenameReplayFriendlyName

Source/Runtime/NetworkReplayStreaming/LocalFileNetworkReplayStreaming/Public/LocalFileNetworkReplayStreaming.h, строка 554 · prototype

```
void FLocalFileNetworkReplayStreamer::RenameReplayFriendlyName(const FString & ReplayName,const FString & NewFriendlyName,const int32 UserIndex,const FRenameReplayCallback & Delegate)
```

[Разбор связанной реализации](symbols-1496.md#sym-1495665)

<a id="sym-1495838"></a>

## FLocalFileNetworkReplayStreamer::RenameReplay

Source/Runtime/NetworkReplayStreaming/LocalFileNetworkReplayStreaming/Public/LocalFileNetworkReplayStreaming.h, строка 555 · prototype

```
void FLocalFileNetworkReplayStreamer::RenameReplay(const FString & ReplayName,const FString & NewName,const FRenameReplayCallback & Delegate)
```

[Разбор связанной реализации](symbols-1496.md#sym-1495670)

<a id="sym-1495839"></a>

## FLocalFileNetworkReplayStreamer::RenameReplay

Source/Runtime/NetworkReplayStreaming/LocalFileNetworkReplayStreaming/Public/LocalFileNetworkReplayStreaming.h, строка 556 · prototype

```
void FLocalFileNetworkReplayStreamer::RenameReplay(const FString & ReplayName,const FString & NewName,const int32 UserIndex,const FRenameReplayCallback & Delegate)
```

[Разбор связанной реализации](symbols-1496.md#sym-1495669)

<a id="sym-1495840"></a>

## FLocalFileNetworkReplayStreamer::GetReplayID

Source/Runtime/NetworkReplayStreaming/LocalFileNetworkReplayStreaming/Public/LocalFileNetworkReplayStreaming.h, строка 557 · function

```
FString FLocalFileNetworkReplayStreamer::GetReplayID() const
```

AST · строки 557–557

```
557 Возвращает CurrentStreamName
```

<a id="sym-1495841"></a>

## FLocalFileNetworkReplayStreamer::GetReplayStreamerState

Source/Runtime/NetworkReplayStreaming/LocalFileNetworkReplayStreaming/Public/LocalFileNetworkReplayStreaming.h, строка 558 · function

```
EReplayStreamerState FLocalFileNetworkReplayStreamer::GetReplayStreamerState() const
```

AST · строки 558–558

```
558 Возвращает StreamerState
```

<a id="sym-1495842"></a>

## FLocalFileNetworkReplayStreamer::SetTimeBufferHintSeconds

Source/Runtime/NetworkReplayStreaming/LocalFileNetworkReplayStreaming/Public/LocalFileNetworkReplayStreaming.h, строка 559 · function

```
void FLocalFileNetworkReplayStreamer::SetTimeBufferHintSeconds(const float InTimeBufferHintSeconds)
```

AST · строки 559–559

```
559 Пустое тело функции.
```

<a id="sym-1495843"></a>

## FLocalFileNetworkReplayStreamer::RefreshHeader

Source/Runtime/NetworkReplayStreaming/LocalFileNetworkReplayStreaming/Public/LocalFileNetworkReplayStreaming.h, строка 560 · prototype

```
void FLocalFileNetworkReplayStreamer::RefreshHeader()
```

[Разбор связанной реализации](symbols-1496.md#sym-1495714)

<a id="sym-1495844"></a>

## FLocalFileNetworkReplayStreamer::DownloadHeader

Source/Runtime/NetworkReplayStreaming/LocalFileNetworkReplayStreaming/Public/LocalFileNetworkReplayStreaming.h, строка 561 · prototype

```
void FLocalFileNetworkReplayStreamer::DownloadHeader(const FDownloadHeaderCallback & Delegate)
```

[Разбор связанной реализации](symbols-1496.md#sym-1495708)

<a id="sym-1495845"></a>

## FLocalFileNetworkReplayStreamer::IsCheckpointTypeSupported

Source/Runtime/NetworkReplayStreaming/LocalFileNetworkReplayStreaming/Public/LocalFileNetworkReplayStreaming.h, строка 563 · prototype

```
bool FLocalFileNetworkReplayStreamer::IsCheckpointTypeSupported(EReplayCheckpointType CheckpointType) const
```

[Разбор связанной реализации](symbols-1496.md#sym-1495738)

<a id="sym-1495846"></a>

## FLocalFileNetworkReplayStreamer::SupportsCompression

Source/Runtime/NetworkReplayStreaming/LocalFileNetworkReplayStreaming/Public/LocalFileNetworkReplayStreaming.h, строка 565 · function

```
bool FLocalFileNetworkReplayStreamer::SupportsCompression() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 565–565

```
565 Возвращает false
```

<a id="sym-1495847"></a>

## FLocalFileNetworkReplayStreamer::DecompressBuffer

Source/Runtime/NetworkReplayStreaming/LocalFileNetworkReplayStreaming/Public/LocalFileNetworkReplayStreaming.h, строка 567 · function

```
bool FLocalFileNetworkReplayStreamer::DecompressBuffer(const TArray<uint8> & InCompressed,TArray<uint8> & OutBuffer) const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 567–567

```
567 Возвращает false
```

<a id="sym-1495848"></a>

## FLocalFileNetworkReplayStreamer::CompressBuffer

Source/Runtime/NetworkReplayStreaming/LocalFileNetworkReplayStreaming/Public/LocalFileNetworkReplayStreaming.h, строка 568 · function

```
bool FLocalFileNetworkReplayStreamer::CompressBuffer(const TArray<uint8> & InBuffer,TArray<uint8> & OutCompressed) const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 568–568

```
568 Возвращает false
```

<a id="sym-1495849"></a>

## FLocalFileNetworkReplayStreamer::SupportsEncryption

Source/Runtime/NetworkReplayStreaming/LocalFileNetworkReplayStreaming/Public/LocalFileNetworkReplayStreaming.h, строка 570 · function

```
bool FLocalFileNetworkReplayStreamer::SupportsEncryption() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 570–570

```
570 Возвращает false
```

<a id="sym-1495850"></a>

## FLocalFileNetworkReplayStreamer::GenerateEncryptionKey

Source/Runtime/NetworkReplayStreaming/LocalFileNetworkReplayStreaming/Public/LocalFileNetworkReplayStreaming.h, строка 571 · function

```
void FLocalFileNetworkReplayStreamer::GenerateEncryptionKey(TArray<uint8> & EncryptionKey)
```

AST · строки 571–571

```
571 Пустое тело функции.
```

<a id="sym-1495851"></a>

## FLocalFileNetworkReplayStreamer::EncryptBuffer

Source/Runtime/NetworkReplayStreaming/LocalFileNetworkReplayStreaming/Public/LocalFileNetworkReplayStreaming.h, строка 572 · function

```
bool FLocalFileNetworkReplayStreamer::EncryptBuffer(TArrayView<const uint8> Plaintext,TArray<uint8> & Ciphertext,TArrayView<const uint8> EncryptionKey) const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 572–572

```
572 Возвращает false
```

<a id="sym-1495852"></a>

## FLocalFileNetworkReplayStreamer::DecryptBuffer

Source/Runtime/NetworkReplayStreaming/LocalFileNetworkReplayStreaming/Public/LocalFileNetworkReplayStreaming.h, строка 573 · function

```
bool FLocalFileNetworkReplayStreamer::DecryptBuffer(TArrayView<const uint8> Ciphertext,TArray<uint8> & Plaintext,TArrayView<const uint8> EncryptionKey) const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 573–573

```
573 Возвращает false
```

<a id="sym-1495853"></a>

## FLocalFileNetworkReplayStreamer::AllowEncryptedWrite

Source/Runtime/NetworkReplayStreaming/LocalFileNetworkReplayStreaming/Public/LocalFileNetworkReplayStreaming.h, строка 575 · prototype

```
bool FLocalFileNetworkReplayStreamer::AllowEncryptedWrite() const
```

[Разбор связанной реализации](symbols-1496.md#sym-1495610)

<a id="sym-1495854"></a>

## FLocalFileNetworkReplayStreamer::Tick

Source/Runtime/NetworkReplayStreaming/LocalFileNetworkReplayStreaming/Public/LocalFileNetworkReplayStreaming.h, строка 577 · prototype

```
void FLocalFileNetworkReplayStreamer::Tick(float DeltaSeconds)
```

[Разбор связанной реализации](symbols-1496.md#sym-1495693)

<a id="sym-1495855"></a>

## FLocalFileNetworkReplayStreamer::GetMaxFriendlyNameSize

Source/Runtime/NetworkReplayStreaming/LocalFileNetworkReplayStreaming/Public/LocalFileNetworkReplayStreaming.h, строка 579 · prototype

```
uint32 FLocalFileNetworkReplayStreamer::GetMaxFriendlyNameSize() const
```

[Разбор связанной реализации](symbols-1496.md#sym-1495707)

<a id="sym-1495856"></a>

## FLocalFileNetworkReplayStreamer::SetDemoPath

Source/Runtime/NetworkReplayStreaming/LocalFileNetworkReplayStreaming/Public/LocalFileNetworkReplayStreaming.h, строка 581 · function

```
EStreamingOperationResult FLocalFileNetworkReplayStreamer::SetDemoPath(const FString & DemoPath)
```

AST · строки 581–592

```
583 Если (CurrentStreamName.IsEmpty())
585   Записывает в DemoSavePath значение DemoPath
586   Возвращает EStreamingOperationResult::Success
588 Иначе
590   Возвращает EStreamingOperationResult::Unspecified
```

<a id="sym-1495857"></a>

## FLocalFileNetworkReplayStreamer::GetDemoPath

Source/Runtime/NetworkReplayStreaming/LocalFileNetworkReplayStreaming/Public/LocalFileNetworkReplayStreaming.h, строка 594 · function

```
EStreamingOperationResult FLocalFileNetworkReplayStreamer::GetDemoPath(FString & DemoPath) const
```

AST · строки 594–598

```
596 Записывает в DemoPath значение DemoSavePath
597 Возвращает EStreamingOperationResult::Success
```

<a id="sym-1495858"></a>

## FLocalFileNetworkReplayStreamer::OnFileRequestComplete

Source/Runtime/NetworkReplayStreaming/LocalFileNetworkReplayStreaming/Public/LocalFileNetworkReplayStreaming.h, строка 600 · prototype

```
void FLocalFileNetworkReplayStreamer::OnFileRequestComplete(const TSharedPtr<FQueuedLocalFileRequest,ESPMode::ThreadSafe> & Request)
```

[Разбор связанной реализации](symbols-1496.md#sym-1495720)

<a id="sym-1495859"></a>

## FLocalFileNetworkReplayStreamer::IsStreaming

Source/Runtime/NetworkReplayStreaming/LocalFileNetworkReplayStreaming/Public/LocalFileNetworkReplayStreaming.h, строка 602 · prototype

```
bool FLocalFileNetworkReplayStreamer::IsStreaming() const
```

[Разбор связанной реализации](symbols-1496.md#sym-1495721)

<a id="sym-1495860"></a>

## FLocalFileNetworkReplayStreamer::HasPendingFileRequests

Source/Runtime/NetworkReplayStreaming/LocalFileNetworkReplayStreaming/Public/LocalFileNetworkReplayStreaming.h, строка 604 · prototype

```
bool FLocalFileNetworkReplayStreamer::HasPendingFileRequests() const
```

[Разбор связанной реализации](symbols-1496.md#sym-1495689)

<a id="sym-1495861"></a>

## FLocalFileNetworkReplayStreamer::AddSimpleRequestToQueue

Source/Runtime/NetworkReplayStreaming/LocalFileNetworkReplayStreaming/Public/LocalFileNetworkReplayStreaming.h, строка 606 · function

```
void FLocalFileNetworkReplayStreamer::AddSimpleRequestToQueue(EQueuedLocalFileRequestType::Type RequestType,TFunction<void ()> && InFunction,TFunction<void ()> && InCompletionCallback)
```

AST · строки 606–609

```
608 Вызывает QueuedRequests.Add(MakeShared<FGenericQueuedLocalFileRequest, ESPMode::ThreadSafe>(AsShared(), RequestType, MoveTemp(InFunction), MoveTemp(InCompletionCallback)))
```

<a id="sym-1495862"></a>

## FLocalFileNetworkReplayStreamer::AddGenericRequestToQueue

Source/Runtime/NetworkReplayStreaming/LocalFileNetworkReplayStreaming/Public/LocalFileNetworkReplayStreaming.h, строка 612 · function

```
void FLocalFileNetworkReplayStreamer::AddGenericRequestToQueue(EQueuedLocalFileRequestType::Type RequestType,TFunction<void (StorageType &)> && InFunction,TFunction<void (StorageType &)> && InCompletionCallback)
```

AST · строки 612–615

```
614 Вызывает QueuedRequests.Add(MakeShared<TGenericQueuedLocalFileRequest<StorageType>, ESPMode::ThreadSafe>(AsShared(), RequestType, MoveTemp(InFunction), MoveTemp(InCompletionCallback)))
```

<a id="sym-1495863"></a>

## FLocalFileNetworkReplayStreamer::AddDelegateFileRequestToQueue

Source/Runtime/NetworkReplayStreaming/LocalFileNetworkReplayStreaming/Public/LocalFileNetworkReplayStreaming.h, строка 618 · function

```
void FLocalFileNetworkReplayStreamer::AddDelegateFileRequestToQueue(EQueuedLocalFileRequestType::Type RequestType,TFunction<void (TLocalFileRequestCommonData<DelegateResultType> &)> && InFunction,TFunction<void (TLocalFileRequestCommonData<DelegateResultType> &)> && InCompletionCallback)
```

AST · строки 618–621

```
620 Вызывает AddGenericRequestToQueue<TLocalFileRequestCommonData<DelegateResultType>>(RequestType, MoveTemp(InFunction), MoveTemp(InCompletionCallback))
```

<a id="sym-1495864"></a>

## FLocalFileNetworkReplayStreamer::AddDelegateFileRequestToQueue

Source/Runtime/NetworkReplayStreaming/LocalFileNetworkReplayStreaming/Public/LocalFileNetworkReplayStreaming.h, строка 624 · function

```
void FLocalFileNetworkReplayStreamer::AddDelegateFileRequestToQueue(EQueuedLocalFileRequestType::Type RequestType,const DelegateType & Delegate,TFunction<void (TLocalFileRequestCommonData<DelegateResultType> &)> && InFunction)
```

AST · строки 624–631

```
626 Вызывает AddGenericRequestToQueue<TLocalFileRequestCommonData<DelegateResultType>>(RequestType, MoveTemp(InFunction), [Delegate](TLocalFileRequestCommonData<DelegateResultType>& Storage) { Delegate.ExecuteIfBound(Storage.DelegateResult); })
```

<a id="sym-1495865"></a>

## FLocalFileNetworkReplayStreamer::AddDelegateFileRequestToQueue::__anon606716130402

Source/Runtime/NetworkReplayStreaming/LocalFileNetworkReplayStreaming/Public/LocalFileNetworkReplayStreaming.h, строка 628 · function

```
FLocalFileNetworkReplayStreamer::AddDelegateFileRequestToQueue::__anon606716130402(TLocalFileRequestCommonData<DelegateResultType>& Storage)
```

Лямбда AST · строки 628–630

```
627 Захват лямбды — [Delegate]
629 Вызывает Delegate.ExecuteIfBound(Storage.DelegateResult)
```

<a id="sym-1495866"></a>

## FLocalFileNetworkReplayStreamer::AddCachedFileRequestToQueue

Source/Runtime/NetworkReplayStreaming/LocalFileNetworkReplayStreaming/Public/LocalFileNetworkReplayStreaming.h, строка 634 · function

```
void FLocalFileNetworkReplayStreamer::AddCachedFileRequestToQueue(EQueuedLocalFileRequestType::Type RequestType,int32 InCacheKey,TFunction<void (TLocalFileRequestCommonData<DelegateResultType> &)> && InFunction,TFunction<void (TLocalFileRequestCommonData<DelegateResultType> &)> && InCompletionCallback)
```

AST · строки 634–637

```
636 Вызывает QueuedRequests.Add(MakeShared<TGenericCachedLocalFileRequest<DelegateResultType>, ESPMode::ThreadSafe>(InCacheKey, AsShared(), RequestType, MoveTemp(InFunction), MoveTemp(InCompletionCallback)))
```

<a id="sym-1495867"></a>

## FLocalFileNetworkReplayStreamer::__anon606716130502

Source/Runtime/NetworkReplayStreaming/LocalFileNetworkReplayStreaming/Public/LocalFileNetworkReplayStreaming.h, строка 650 · function

```
FLocalFileNetworkReplayStreamer::__anon606716130502(TFunction<void()> Complete)
```

Лямбда AST · строки 650–650

```
650 Захват лямбды — []
650 Вызывает Complete()
```

<a id="sym-1495868"></a>

## FLocalFileNetworkReplayStreamer::DeleteFinishedStream_Internal

Source/Runtime/NetworkReplayStreaming/LocalFileNetworkReplayStreaming/Public/LocalFileNetworkReplayStreaming.h, строка 654 · prototype

```
void FLocalFileNetworkReplayStreamer::DeleteFinishedStream_Internal(const FString & StreamName,const int32 UserIndex,const FDeleteFinishedStreamCallback & Delegate)
```

[Разбор связанной реализации](symbols-1496.md#sym-1495636)

<a id="sym-1495869"></a>

## FLocalFileNetworkReplayStreamer::EnumerateEvents_Internal

Source/Runtime/NetworkReplayStreaming/LocalFileNetworkReplayStreaming/Public/LocalFileNetworkReplayStreaming.h, строка 655 · prototype

```
void FLocalFileNetworkReplayStreamer::EnumerateEvents_Internal(const FString & ReplayName,const FString & Group,const int32 UserIndex,const FEnumerateEventsCallback & Delegate)
```

[Разбор связанной реализации](symbols-1496.md#sym-1495649)

<a id="sym-1495870"></a>

## FLocalFileNetworkReplayStreamer::RequestEventData_Internal

Source/Runtime/NetworkReplayStreaming/LocalFileNetworkReplayStreaming/Public/LocalFileNetworkReplayStreaming.h, строка 656 · prototype

```
void FLocalFileNetworkReplayStreamer::RequestEventData_Internal(const FString & ReplayName,const FString & EventId,const int32 UserIndex,const FRequestEventDataCallback & Delegate)
```

[Разбор связанной реализации](symbols-1496.md#sym-1495654)

<a id="sym-1495871"></a>

## FLocalFileNetworkReplayStreamer::KeepReplay_Internal

Source/Runtime/NetworkReplayStreaming/LocalFileNetworkReplayStreaming/Public/LocalFileNetworkReplayStreaming.h, строка 657 · prototype

```
void FLocalFileNetworkReplayStreamer::KeepReplay_Internal(const FString & ReplayName,const bool bKeep,const int32 UserIndex,const FKeepReplayCallback & Delegate)
```

[Разбор связанной реализации](symbols-1496.md#sym-1495663)

<a id="sym-1495872"></a>

## FLocalFileNetworkReplayStreamer::RenameReplayFriendlyName_Internal

Source/Runtime/NetworkReplayStreaming/LocalFileNetworkReplayStreaming/Public/LocalFileNetworkReplayStreaming.h, строка 658 · prototype

```
void FLocalFileNetworkReplayStreamer::RenameReplayFriendlyName_Internal(const FString & ReplayName,const FString & NewFriendlyName,const int32 UserIndex,const FRenameReplayCallback & Delegate)
```

[Разбор связанной реализации](symbols-1496.md#sym-1495667)

<a id="sym-1495873"></a>

## FLocalFileNetworkReplayStreamer::RenameReplay_Internal

Source/Runtime/NetworkReplayStreaming/LocalFileNetworkReplayStreaming/Public/LocalFileNetworkReplayStreaming.h, строка 659 · prototype

```
void FLocalFileNetworkReplayStreamer::RenameReplay_Internal(const FString & ReplayName,const FString & NewName,const int32 UserIndex,const FRenameReplayCallback & Delegate)
```

[Разбор связанной реализации](symbols-1496.md#sym-1495671)

<a id="sym-1495874"></a>

## FLocalFileNetworkReplayStreamer::ProcessNextFileRequest

Source/Runtime/NetworkReplayStreaming/LocalFileNetworkReplayStreaming/Public/LocalFileNetworkReplayStreaming.h, строка 683 · prototype

```
bool FLocalFileNetworkReplayStreamer::ProcessNextFileRequest()
```

[Разбор связанной реализации](symbols-1496.md#sym-1495692)

<a id="sym-1495875"></a>

## FLocalFileNetworkReplayStreamer::IsFileRequestInProgress

Source/Runtime/NetworkReplayStreaming/LocalFileNetworkReplayStreaming/Public/LocalFileNetworkReplayStreaming.h, строка 684 · prototype

```
bool FLocalFileNetworkReplayStreamer::IsFileRequestInProgress() const
```

[Разбор связанной реализации](symbols-1496.md#sym-1495690)

<a id="sym-1495876"></a>

## FLocalFileNetworkReplayStreamer::IsFileRequestPendingOrInProgress

Source/Runtime/NetworkReplayStreaming/LocalFileNetworkReplayStreaming/Public/LocalFileNetworkReplayStreaming.h, строка 685 · prototype

```
bool FLocalFileNetworkReplayStreamer::IsFileRequestPendingOrInProgress(const EQueuedLocalFileRequestType::Type RequestType) const
```

[Разбор связанной реализации](symbols-1496.md#sym-1495691)

<a id="sym-1495877"></a>

## FLocalFileNetworkReplayStreamer::CancelStreamingRequests

Source/Runtime/NetworkReplayStreaming/LocalFileNetworkReplayStreaming/Public/LocalFileNetworkReplayStreaming.h, строка 686 · prototype

```
void FLocalFileNetworkReplayStreamer::CancelStreamingRequests()
```

[Разбор связанной реализации](symbols-1496.md#sym-1495621)

<a id="sym-1495878"></a>

## FLocalFileNetworkReplayStreamer::SetLastError

Source/Runtime/NetworkReplayStreaming/LocalFileNetworkReplayStreaming/Public/LocalFileNetworkReplayStreaming.h, строка 690 · function

```
PRAGMA_DISABLE_DEPRECATION_WARNINGS void FLocalFileNetworkReplayStreamer::SetLastError(const ENetworkReplayError::Type InLastError)
```

Передаёт управление SetLastError с аргументами ELocalFileReplayResult::Unknown. Сам вызов записан как отдельная инструкция.

AST · строки 690–693

```
692 Вызывает SetLastError(ELocalFileReplayResult::Unknown)
```

<a id="sym-1495879"></a>

## FLocalFileNetworkReplayStreamer::SetLastError

Source/Runtime/NetworkReplayStreaming/LocalFileNetworkReplayStreaming/Public/LocalFileNetworkReplayStreaming.h, строка 696 · prototype

```
PRAGMA_ENABLE_DEPRECATION_WARNINGS void FLocalFileNetworkReplayStreamer::SetLastError(FLocalFileReplayResult && Result)
```

[Разбор связанной реализации](symbols-1496.md#sym-1495622)

<a id="sym-1495880"></a>

## FLocalFileNetworkReplayStreamer::ConditionallyFlushStream

Source/Runtime/NetworkReplayStreaming/LocalFileNetworkReplayStreaming/Public/LocalFileNetworkReplayStreaming.h, строка 698 · prototype

```
void FLocalFileNetworkReplayStreamer::ConditionallyFlushStream()
```

[Разбор связанной реализации](symbols-1496.md#sym-1495722)

<a id="sym-1495881"></a>

## FLocalFileNetworkReplayStreamer::ConditionallyLoadNextChunk

Source/Runtime/NetworkReplayStreaming/LocalFileNetworkReplayStreaming/Public/LocalFileNetworkReplayStreaming.h, строка 699 · prototype

```
void FLocalFileNetworkReplayStreamer::ConditionallyLoadNextChunk()
```

[Разбор связанной реализации](symbols-1496.md#sym-1495723)

<a id="sym-1495882"></a>

## FLocalFileNetworkReplayStreamer::ConditionallyRefreshReplayInfo

Source/Runtime/NetworkReplayStreaming/LocalFileNetworkReplayStreaming/Public/LocalFileNetworkReplayStreaming.h, строка 700 · prototype

```
void FLocalFileNetworkReplayStreamer::ConditionallyRefreshReplayInfo()
```

[Разбор связанной реализации](symbols-1496.md#sym-1495726)

<a id="sym-1495883"></a>

## FLocalFileNetworkReplayStreamer::FlushCheckpointInternal

Source/Runtime/NetworkReplayStreaming/LocalFileNetworkReplayStreaming/Public/LocalFileNetworkReplayStreaming.h, строка 702 · prototype

```
void FLocalFileNetworkReplayStreamer::FlushCheckpointInternal(const uint32 TimeInMS)
```

[Разбор связанной реализации](symbols-1496.md#sym-1495678)

<a id="sym-1495884"></a>

## FLocalFileNetworkReplayStreamer::FLocalFileSerializationInfo::FLocalFileSerializationInfo

Source/Runtime/NetworkReplayStreaming/LocalFileNetworkReplayStreaming/Public/LocalFileNetworkReplayStreaming.h, строка 706 · prototype

```
FLocalFileNetworkReplayStreamer::FLocalFileSerializationInfo::FLocalFileSerializationInfo()
```

[Разбор связанной реализации](symbols-1496.md#sym-1495592)

<a id="sym-1495885"></a>

## FLocalFileNetworkReplayStreamer::FLocalFileSerializationInfo::GetLocalFileReplayVersion

Source/Runtime/NetworkReplayStreaming/LocalFileNetworkReplayStreaming/Public/LocalFileNetworkReplayStreaming.h, строка 708 · prototype

```
FLocalFileReplayCustomVersion::Type FLocalFileNetworkReplayStreamer::FLocalFileSerializationInfo::GetLocalFileReplayVersion() const
```

[Разбор связанной реализации](symbols-1496.md#sym-1495593)

<a id="sym-1495886"></a>

## FLocalFileNetworkReplayStreamer::ReadReplayInfo

Source/Runtime/NetworkReplayStreaming/LocalFileNetworkReplayStreaming/Public/LocalFileNetworkReplayStreaming.h, строка 717 · function

```
bool FLocalFileNetworkReplayStreamer::ReadReplayInfo(const FString & StreamName,FLocalFileReplayInfo & OutReplayInfo) const
```

Возвращает результат ReadReplayInfo с аргументами StreamName, OutReplayInfo, EReadReplayInfoFlags::None. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 717–720

```
719 Возвращает ReadReplayInfo(StreamName, OutReplayInfo, EReadReplayInfoFlags::None)
```

<a id="sym-1495887"></a>

## FLocalFileNetworkReplayStreamer::ReadReplayInfo

Source/Runtime/NetworkReplayStreaming/LocalFileNetworkReplayStreaming/Public/LocalFileNetworkReplayStreaming.h, строка 722 · prototype

```
bool FLocalFileNetworkReplayStreamer::ReadReplayInfo(const FString & StreamName,FLocalFileReplayInfo & OutReplayInfo,EReadReplayInfoFlags Flags) const
```

[Разбор связанной реализации](symbols-1496.md#sym-1495606)

<a id="sym-1495888"></a>

## FLocalFileNetworkReplayStreamer::ReadReplayInfo

Source/Runtime/NetworkReplayStreaming/LocalFileNetworkReplayStreaming/Public/LocalFileNetworkReplayStreaming.h, строка 723 · prototype

```
bool FLocalFileNetworkReplayStreamer::ReadReplayInfo(FArchive & Archive,FLocalFileReplayInfo & OutReplayInfo,EReadReplayInfoFlags Flags) const
```

[Разбор связанной реализации](symbols-1496.md#sym-1495607)

<a id="sym-1495889"></a>

## FLocalFileNetworkReplayStreamer::ReadReplayInfo

Source/Runtime/NetworkReplayStreaming/LocalFileNetworkReplayStreaming/Public/LocalFileNetworkReplayStreaming.h, строка 724 · prototype

```
bool FLocalFileNetworkReplayStreamer::ReadReplayInfo(FArchive & Archive,FLocalFileReplayInfo & OutReplayInfo,struct FLocalFileSerializationInfo & SerializationInfo,EReadReplayInfoFlags Flags) const
```

[Разбор связанной реализации](symbols-1496.md#sym-1495608)

<a id="sym-1495890"></a>

## FLocalFileNetworkReplayStreamer::WriteReplayInfo

Source/Runtime/NetworkReplayStreaming/LocalFileNetworkReplayStreaming/Public/LocalFileNetworkReplayStreaming.h, строка 726 · prototype

```
bool FLocalFileNetworkReplayStreamer::WriteReplayInfo(FArchive & Archive,const FLocalFileReplayInfo & ReplayInfo)
```

[Разбор связанной реализации](symbols-1496.md#sym-1495609)

<a id="sym-1495891"></a>

## FLocalFileNetworkReplayStreamer::WriteReplayInfo

Source/Runtime/NetworkReplayStreaming/LocalFileNetworkReplayStreaming/Public/LocalFileNetworkReplayStreaming.h, строка 727 · prototype

```
bool FLocalFileNetworkReplayStreamer::WriteReplayInfo(FArchive & Archive,const FLocalFileReplayInfo & InReplayInfo,struct FLocalFileSerializationInfo & SerializationInfo)
```

[Разбор связанной реализации](symbols-1496.md#sym-1495611)

<a id="sym-1495892"></a>

## FLocalFileNetworkReplayStreamer::FixupFriendlyNameLength

Source/Runtime/NetworkReplayStreaming/LocalFileNetworkReplayStreaming/Public/LocalFileNetworkReplayStreaming.h, строка 729 · prototype

```
void FLocalFileNetworkReplayStreamer::FixupFriendlyNameLength(const FString & UnfixedName,FString & FixedName) const
```

[Разбор связанной реализации](symbols-1496.md#sym-1495612)

<a id="sym-1495893"></a>

## FLocalFileNetworkReplayStreamer::IsNamedStreamLive

Source/Runtime/NetworkReplayStreaming/LocalFileNetworkReplayStreaming/Public/LocalFileNetworkReplayStreaming.h, строка 731 · prototype

```
bool FLocalFileNetworkReplayStreamer::IsNamedStreamLive(const FString & StreamName) const
```

[Разбор связанной реализации](symbols-1496.md#sym-1495633)

<a id="sym-1495894"></a>

## FLocalFileNetworkReplayStreamer::FlushStream

Source/Runtime/NetworkReplayStreaming/LocalFileNetworkReplayStreaming/Public/LocalFileNetworkReplayStreaming.h, строка 733 · prototype

```
void FLocalFileNetworkReplayStreamer::FlushStream(const uint32 TimeInMS)
```

[Разбор связанной реализации](symbols-1496.md#sym-1495674)

<a id="sym-1495895"></a>

## FLocalFileNetworkReplayStreamer::WriteHeader

Source/Runtime/NetworkReplayStreaming/LocalFileNetworkReplayStreaming/Public/LocalFileNetworkReplayStreaming.h, строка 735 · prototype

```
void FLocalFileNetworkReplayStreamer::WriteHeader()
```

[Разбор связанной реализации](symbols-1496.md#sym-1495711)

<a id="sym-1495896"></a>

## FLocalFileNetworkReplayStreamer::CreateLocalFileReader

Source/Runtime/NetworkReplayStreaming/LocalFileNetworkReplayStreaming/Public/LocalFileNetworkReplayStreaming.h, строка 737 · prototype

```
TSharedPtr<FArchive> FLocalFileNetworkReplayStreamer::CreateLocalFileReader(const FString & InFilename) const
```

[Разбор связанной реализации](symbols-1496.md#sym-1495695)

<a id="sym-1495897"></a>

## FLocalFileNetworkReplayStreamer::CreateLocalFileWriter

Source/Runtime/NetworkReplayStreaming/LocalFileNetworkReplayStreaming/Public/LocalFileNetworkReplayStreaming.h, строка 738 · prototype

```
TSharedPtr<FArchive> FLocalFileNetworkReplayStreamer::CreateLocalFileWriter(const FString & InFilename) const
```

[Разбор связанной реализации](symbols-1496.md#sym-1495696)

<a id="sym-1495898"></a>

## FLocalFileNetworkReplayStreamer::CreateLocalFileWriterForOverwrite

Source/Runtime/NetworkReplayStreaming/LocalFileNetworkReplayStreaming/Public/LocalFileNetworkReplayStreaming.h, строка 739 · prototype

```
TSharedPtr<FArchive> FLocalFileNetworkReplayStreamer::CreateLocalFileWriterForOverwrite(const FString & InFilename) const
```

[Разбор связанной реализации](symbols-1496.md#sym-1495697)

<a id="sym-1495899"></a>

## FLocalFileNetworkReplayStreamer::GetDemoPath

Source/Runtime/NetworkReplayStreaming/LocalFileNetworkReplayStreaming/Public/LocalFileNetworkReplayStreaming.h, строка 741 · prototype

```
FString FLocalFileNetworkReplayStreamer::GetDemoPath() const
```

[Разбор связанной реализации](symbols-1496.md#sym-1495698)

<a id="sym-1495900"></a>

## FLocalFileNetworkReplayStreamer::GetAdditionalRelativeDemoPaths

Source/Runtime/NetworkReplayStreaming/LocalFileNetworkReplayStreaming/Public/LocalFileNetworkReplayStreaming.h, строка 743 · function

```
TArrayView<const FString> FLocalFileNetworkReplayStreamer::GetAdditionalRelativeDemoPaths() const
```

AST · строки 743–743

```
743 Возвращает {}
```

<a id="sym-1495901"></a>

## FLocalFileNetworkReplayStreamer::GetDemoFullFilename

Source/Runtime/NetworkReplayStreaming/LocalFileNetworkReplayStreaming/Public/LocalFileNetworkReplayStreaming.h, строка 744 · prototype

```
FString FLocalFileNetworkReplayStreamer::GetDemoFullFilename(const FString & FileName) const
```

[Разбор связанной реализации](symbols-1496.md#sym-1495699)

<a id="sym-1495902"></a>

## FLocalFileNetworkReplayStreamer::GetAutomaticDemoName

Source/Runtime/NetworkReplayStreaming/LocalFileNetworkReplayStreaming/Public/LocalFileNetworkReplayStreaming.h, строка 749 · prototype

```
FString FLocalFileNetworkReplayStreamer::GetAutomaticDemoName() const
```

[Разбор связанной реализации](symbols-1496.md#sym-1495704)

Комментарий исходника

```
Returns a name formatted as "demoX", where X is between 1 and MAX_DEMOS, inclusive.
Returns the first value that doesn't yet exist, or if they all exist, returns the oldest one
(it will be overwritten).
```

<a id="sym-1495903"></a>

## FLocalFileNetworkReplayStreamer::GetLocalPlayerUniqueNetId

Source/Runtime/NetworkReplayStreaming/LocalFileNetworkReplayStreaming/Public/LocalFileNetworkReplayStreaming.h, строка 751 · prototype

```
FString FLocalFileNetworkReplayStreamer::GetLocalPlayerUniqueNetId() const
```

[Разбор связанной реализации](symbols-1496.md#sym-1495706)

<a id="sym-1495904"></a>

## FLocalFileNetworkReplayStreamer::AddRequestToCache

Source/Runtime/NetworkReplayStreaming/LocalFileNetworkReplayStreaming/Public/LocalFileNetworkReplayStreaming.h, строка 770 · prototype

```
void FLocalFileNetworkReplayStreamer::AddRequestToCache(int32 ChunkIndex,const TArray<uint8> & RequestData)
```

[Разбор связанной реализации](symbols-1496.md#sym-1495729)

<a id="sym-1495905"></a>

## FLocalFileNetworkReplayStreamer::AddRequestToCache

Source/Runtime/NetworkReplayStreaming/LocalFileNetworkReplayStreaming/Public/LocalFileNetworkReplayStreaming.h, строка 771 · prototype

```
void FLocalFileNetworkReplayStreamer::AddRequestToCache(int32 ChunkIndex,TArray<uint8> && RequestData)
```

[Разбор связанной реализации](symbols-1496.md#sym-1495730)

<a id="sym-1495906"></a>

## FLocalFileNetworkReplayStreamer::CleanupRequestCache

Source/Runtime/NetworkReplayStreaming/LocalFileNetworkReplayStreaming/Public/LocalFileNetworkReplayStreaming.h, строка 772 · prototype

```
void FLocalFileNetworkReplayStreamer::CleanupRequestCache()
```

[Разбор связанной реализации](symbols-1496.md#sym-1495731)

<a id="sym-1495907"></a>

## FLocalFileNetworkReplayStreamer::GetCachedFileContents

Source/Runtime/NetworkReplayStreaming/LocalFileNetworkReplayStreaming/Public/LocalFileNetworkReplayStreaming.h, строка 776 · prototype

```
const TArray<uint8> & FLocalFileNetworkReplayStreamer::GetCachedFileContents(const FString & Filename) const
```

[Разбор связанной реализации](symbols-1496.md#sym-1495694)

<a id="sym-1495908"></a>

## FLocalFileNetworkReplayStreamer::UpdateCurrentReplayInfo

Source/Runtime/NetworkReplayStreaming/LocalFileNetworkReplayStreaming/Public/LocalFileNetworkReplayStreaming.h, строка 778 · prototype

```
void FLocalFileNetworkReplayStreamer::UpdateCurrentReplayInfo(FLocalFileReplayInfo & ReplayInfo,EUpdateReplayInfoFlags UpdateFlags=EUpdateReplayInfoFlags::None)
```

[Разбор связанной реализации](symbols-1496.md#sym-1495739)

<a id="sym-1495909"></a>

## FLocalFileNetworkReplayStreamer::GetDecompressedSizeBackCompat

Source/Runtime/NetworkReplayStreaming/LocalFileNetworkReplayStreaming/Public/LocalFileNetworkReplayStreaming.h, строка 780 · prototype

```
int32 FLocalFileNetworkReplayStreamer::GetDecompressedSizeBackCompat(FArchive & InCompressed) const
```

[Разбор связанной реализации](symbols-1496.md#sym-1495740)

<a id="sym-1495910"></a>

## FLocalFileNetworkReplayStreamer::GetDefaultDemoSavePath

Source/Runtime/NetworkReplayStreaming/LocalFileNetworkReplayStreaming/Public/LocalFileNetworkReplayStreaming.h, строка 783 · prototype

```
const FString & FLocalFileNetworkReplayStreamer::GetDefaultDemoSavePath()
```

[Разбор связанной реализации](symbols-1496.md#sym-1495705)

<a id="sym-1495911"></a>

## FLocalFileNetworkReplayStreamer::GetDemoFullFilename

Source/Runtime/NetworkReplayStreaming/LocalFileNetworkReplayStreaming/Public/LocalFileNetworkReplayStreaming.h, строка 784 · prototype

```
FString FLocalFileNetworkReplayStreamer::GetDemoFullFilename(const FString & DemoPath,const FString & FileName)
```

[Разбор связанной реализации](symbols-1496.md#sym-1495700)

<a id="sym-1495912"></a>

## FLocalFileNetworkReplayStreamer::CleanUpOldReplays

Source/Runtime/NetworkReplayStreaming/LocalFileNetworkReplayStreaming/Public/LocalFileNetworkReplayStreaming.h, строка 785 · prototype

```
bool FLocalFileNetworkReplayStreamer::CleanUpOldReplays(const FString & DemoPath=GetDefaultDemoSavePath (),TArrayView<const FString> AdditionalRelativeDemoPaths={})
```

[Разбор связанной реализации](symbols-1496.md#sym-1495702)

<a id="sym-1495913"></a>

## FLocalFileNetworkReplayStreamer::GetDemoFreeStorageSpace

Source/Runtime/NetworkReplayStreaming/LocalFileNetworkReplayStreaming/Public/LocalFileNetworkReplayStreaming.h, строка 786 · prototype

```
bool FLocalFileNetworkReplayStreamer::GetDemoFreeStorageSpace(uint64 & DiskFreeSpace,const FString & DemoPath)
```

[Разбор связанной реализации](symbols-1496.md#sym-1495701)

<a id="sym-1495914"></a>

## FLocalFileNetworkReplayStreamingFactory::StartupModule

Source/Runtime/NetworkReplayStreaming/LocalFileNetworkReplayStreaming/Public/LocalFileNetworkReplayStreaming.h, строка 802 · prototype

```
void FLocalFileNetworkReplayStreamingFactory::StartupModule()
```

[Разбор связанной реализации](symbols-1496.md#sym-1495746)

<a id="sym-1495915"></a>

## FLocalFileNetworkReplayStreamingFactory::ShutdownModule

Source/Runtime/NetworkReplayStreaming/LocalFileNetworkReplayStreaming/Public/LocalFileNetworkReplayStreaming.h, строка 803 · prototype

```
void FLocalFileNetworkReplayStreamingFactory::ShutdownModule()
```

[Разбор связанной реализации](symbols-1496.md#sym-1495747)

<a id="sym-1495916"></a>

## FLocalFileNetworkReplayStreamingFactory::CreateReplayStreamer

Source/Runtime/NetworkReplayStreaming/LocalFileNetworkReplayStreaming/Public/LocalFileNetworkReplayStreaming.h, строка 805 · prototype

```
TSharedPtr<INetworkReplayStreamer> FLocalFileNetworkReplayStreamingFactory::CreateReplayStreamer()
```

Реализация для этой записи пока не установлена.

<a id="sym-1495917"></a>

## FLocalFileNetworkReplayStreamingFactory::Flush

Source/Runtime/NetworkReplayStreaming/LocalFileNetworkReplayStreaming/Public/LocalFileNetworkReplayStreaming.h, строка 806 · prototype

```
void FLocalFileNetworkReplayStreamingFactory::Flush()
```

[Разбор связанной реализации](symbols-1496.md#sym-1495745)

<a id="sym-1495918"></a>

## FLocalFileNetworkReplayStreamingFactory::Tick

Source/Runtime/NetworkReplayStreaming/LocalFileNetworkReplayStreaming/Public/LocalFileNetworkReplayStreaming.h, строка 809 · prototype

```
void FLocalFileNetworkReplayStreamingFactory::Tick(float DeltaTime)
```

[Разбор связанной реализации](symbols-1496.md#sym-1495743)

Комментарий исходника

```
FTickableGameObject
```

<a id="sym-1495919"></a>

## FLocalFileNetworkReplayStreamingFactory::GetTickableTickType

Source/Runtime/NetworkReplayStreaming/LocalFileNetworkReplayStreaming/Public/LocalFileNetworkReplayStreaming.h, строка 810 · function

```
ETickableTickType FLocalFileNetworkReplayStreamingFactory::GetTickableTickType() const
```

AST · строки 810–810

```
810 Возвращает ETickableTickType::Always
```

<a id="sym-1495920"></a>

## FLocalFileNetworkReplayStreamingFactory::GetStatId

Source/Runtime/NetworkReplayStreaming/LocalFileNetworkReplayStreaming/Public/LocalFileNetworkReplayStreaming.h, строка 811 · prototype

```
TStatId FLocalFileNetworkReplayStreamingFactory::GetStatId() const
```

[Разбор связанной реализации](symbols-1496.md#sym-1495748)

<a id="sym-1495921"></a>

## FLocalFileNetworkReplayStreamingFactory::IsTickableWhenPaused

Source/Runtime/NetworkReplayStreaming/LocalFileNetworkReplayStreaming/Public/LocalFileNetworkReplayStreaming.h, строка 812 · function

```
bool FLocalFileNetworkReplayStreamingFactory::IsTickableWhenPaused() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 812–812

```
812 Возвращает true
```

<a id="sym-1495922"></a>

## FLocalFileNetworkReplayStreamingFactory::HasAnyPendingRequests

Source/Runtime/NetworkReplayStreaming/LocalFileNetworkReplayStreaming/Public/LocalFileNetworkReplayStreaming.h, строка 815 · prototype

```
bool FLocalFileNetworkReplayStreamingFactory::HasAnyPendingRequests() const
```

[Разбор связанной реализации](symbols-1496.md#sym-1495744)

<a id="sym-1495923"></a>

## IMPLEMENT_MODULE

Source/Runtime/NetworkReplayStreaming/NetworkReplayStreaming/Private/NetworkReplayStreaming.cpp, строка 8 · prototype

```
IMPLEMENT_MODULE(FNetworkReplayStreaming,NetworkReplayStreaming)
```

[Одноимённые определения макроса](macros.md#macro-656)

<a id="sym-1495924"></a>

## FNetworkReplayStreaming::GetFactory

Source/Runtime/NetworkReplayStreaming/NetworkReplayStreaming/Private/NetworkReplayStreaming.cpp, строка 12 · function

```
INetworkReplayStreamingFactory & FNetworkReplayStreaming::GetFactory(const TCHAR * FactoryNameOverride)
```

Границы Ctags · строки 12–47

```
14 Объявляет — static const FString DefaultFactoryName = "LocalFileNetworkReplayStreaming";
16 Объявляет — FString FactoryName = DefaultFactoryName;
18 Если (FactoryNameOverride == nullptr)
20   Вызывает GConfig->GetString(TEXT("NetworkReplayStreaming"), TEXT("DefaultFactoryName"), FactoryName, GEngineIni)
22 Иначе
24   Записывает в FactoryName значение FactoryNameOverride
27 Объявляет — FString CmdlineFactoryName;
28 Если (FParse::Value(FCommandLine::Get(), TEXT("-REPLAYSTREAMER="), CmdlineFactoryName) || FParse::Value(FCommandLine::Get(), TEXT("-REPLAYSTREAMEROVERRIDE="), CmdlineFactoryName))
30   Записывает в FactoryName значение CmdlineFactoryName
34 Если (!FModuleManager::Get().IsModuleLoaded(*FactoryName))
36   Вызывает FModuleManager::Get().LoadModule(*FactoryName)
38   Если (!FModuleManager::Get().IsModuleLoaded(*FactoryName))
40     Записывает в FactoryName значение DefaultFactoryName
44 Вызывает LoadedFactories.Add(*FactoryName)
46 Возвращает FModuleManager::Get().LoadModuleChecked<INetworkReplayStreamingFactory>(*FactoryName)
```

<a id="sym-1495925"></a>

## FNetworkReplayStreaming::GetMaxNumberOfAutomaticReplays

Source/Runtime/NetworkReplayStreaming/NetworkReplayStreaming/Private/NetworkReplayStreaming.cpp, строка 49 · function

```
int32 FNetworkReplayStreaming::GetMaxNumberOfAutomaticReplays()
```

AST · строки 49–62

```
51 Объявляет — static const int32 DefaultMax = 10;
53 Объявляет — int32 MaxAutomaticReplays = DefaultMax;
54 Вызывает GConfig->GetInt(TEXT("NetworkReplayStreaming"), TEXT("MaxNumberAutomaticReplays"), MaxAutomaticReplays, GEngineIni)
56 Если (!ensureMsgf(MaxAutomaticReplays >= 0, TEXT("INetworkReplayStreamer::GetMaxNumberOfAutomaticReplays: Invalid configured value, using default. %d"), MaxAutomaticReplays))
58   Записывает в MaxAutomaticReplays значение DefaultMax
61 Возвращает MaxAutomaticReplays
```

<a id="sym-1495926"></a>

## FNetworkReplayStreaming::GetAutomaticReplayPrefix

Source/Runtime/NetworkReplayStreaming/NetworkReplayStreaming/Private/NetworkReplayStreaming.cpp, строка 76 · function

```
FString FNetworkReplayStreaming::GetAutomaticReplayPrefix()
```

Возвращает результат CVarReplayStreamerAutoDemoPrefix.GetValueOnAnyThread без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 76–79

```
78 Возвращает CVarReplayStreamerAutoDemoPrefix.GetValueOnAnyThread()
```

<a id="sym-1495927"></a>

## FNetworkReplayStreaming::GetReplayFileExtension

Source/Runtime/NetworkReplayStreaming/NetworkReplayStreaming/Private/NetworkReplayStreaming.cpp, строка 81 · function

```
FString FNetworkReplayStreaming::GetReplayFileExtension()
```

Возвращает результат TEXT с аргументами ".replay". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 81–84

```
83 Возвращает TEXT(".replay")
```

<a id="sym-1495928"></a>

## FNetworkReplayStreaming::UseDateTimeAsAutomaticReplayPostfix

Source/Runtime/NetworkReplayStreaming/NetworkReplayStreaming/Private/NetworkReplayStreaming.cpp, строка 86 · function

```
bool FNetworkReplayStreaming::UseDateTimeAsAutomaticReplayPostfix()
```

AST · строки 86–89

```
88 Возвращает !!CVarReplayStreamerAutoDemoUseDateTimePostfix.GetValueOnAnyThread()
```

<a id="sym-1495929"></a>

## FNetworkReplayStreaming::GetAutomaticReplayPrefixExtern

Source/Runtime/NetworkReplayStreaming/NetworkReplayStreaming/Private/NetworkReplayStreaming.cpp, строка 91 · function

```
const FString FNetworkReplayStreaming::GetAutomaticReplayPrefixExtern() const
```

Возвращает результат GetAutomaticReplayPrefix без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 91–94

```
93 Возвращает GetAutomaticReplayPrefix()
```

<a id="sym-1495930"></a>

## FNetworkReplayStreaming::GetMaxNumberOfAutomaticReplaysExtern

Source/Runtime/NetworkReplayStreaming/NetworkReplayStreaming/Private/NetworkReplayStreaming.cpp, строка 96 · function

```
const int32 FNetworkReplayStreaming::GetMaxNumberOfAutomaticReplaysExtern() const
```

Возвращает результат GetMaxNumberOfAutomaticReplays без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 96–99

```
98 Возвращает GetMaxNumberOfAutomaticReplays()
```

<a id="sym-1495931"></a>

## FNetworkReplayStreaming::Flush

Source/Runtime/NetworkReplayStreaming/NetworkReplayStreaming/Private/NetworkReplayStreaming.cpp, строка 101 · function

```
void FNetworkReplayStreaming::Flush()
```

AST · строки 101–111

```
103 Перебор — for (const FName& FactoryName : LoadedFactories)
105   Если (FModuleManager::Get().IsModuleLoaded(FactoryName))
107     Объявляет — INetworkReplayStreamingFactory& ReplayFactory = FModuleManager::Get().LoadModuleChecked<INetworkReplayStreamingFactory>(FactoryName);
108     Вызывает ReplayFactory.Flush()
```

<a id="sym-1495932"></a>

## FNetworkReplayStreaming::Exec

Source/Runtime/NetworkReplayStreaming/NetworkReplayStreaming/Private/NetworkReplayStreaming.cpp, строка 114 · function

```
bool FNetworkReplayStreaming::Exec(UWorld * InWorld,const TCHAR * Cmd,FOutputDevice & Ar)
```

AST · строки 114–133

```
117 Если (FParse::Command(&Cmd, TEXT("REPLAYSTREAMER")))
119   Объявляет — FString FactoryName = FParse::Token(Cmd, false);
120   Если (!FactoryName.IsEmpty())
122     Объявляет — TSharedPtr<INetworkReplayStreamer> Streamer = GetFactory(*FactoryName).CreateReplayStreamer();
123     Если (Streamer.IsValid())
125       Вызывает Streamer->Exec(Cmd, Ar)
129   Возвращает true
132 Возвращает false
```

<a id="sym-1495933"></a>

## LexToString

Source/Runtime/NetworkReplayStreaming/NetworkReplayStreaming/Private/NetworkReplayStreaming.cpp, строка 136 · function

```
FString LexToString(const EReplayStreamerState State)
```

AST · строки 136–157

```
138 Объявляет — FString Str;
140 Выбор ветви — switch (State)
142   Ветка EReplayStreamerState::Idle
143     Записывает в Str значение TEXT("Idle")
144     Выходит из ближайшего цикла или switch — break;
145   Ветка EReplayStreamerState::Recording
146     Записывает в Str значение TEXT("Recording")
147     Выходит из ближайшего цикла или switch — break;
148   Ветка EReplayStreamerState::Playback
149     Записывает в Str значение TEXT("Playback")
150     Выходит из ближайшего цикла или switch — break;
151   Ветка default
152     Записывает в Str значение TEXT("Unknown")
153     Выходит из ближайшего цикла или switch — break;
156 Возвращает Str
```

<a id="sym-1495934"></a>

## INetworkReplayStreamer::AppendCommonReplayAttributes

Source/Runtime/NetworkReplayStreaming/NetworkReplayStreaming/Private/NetworkReplayStreaming.cpp, строка 159 · function

```
TArray<FAnalyticsEventAttribute> INetworkReplayStreamer::AppendCommonReplayAttributes(TArray<FAnalyticsEventAttribute> && Attrs) const
```

AST · строки 159–176

```
161 Объявляет — static const FString Attrib_StreamerState = "StreamerState";
162 Объявляет — static const FString Attrib_ReplayName = "ReplayName";
163 Объявляет — static const FString Attrib_LengthInMS = "LengthInMS";
165 Объявляет — TArray<FAnalyticsEventAttribute> CommonAttributes = MoveTemp(Attrs);
167 Вызывает AppendAnalyticsEventAttributeArray(CommonAttributes, Attrib_StreamerState, LexToString(GetReplayStreamerState()), Attrib_ReplayName, GetReplayID(), Attrib_LengthInMS, GetTotalDemoTime() )
173 Вызывает INetworkReplayStreamer::OnReplayGetAnalyticsAttributes.Broadcast(this, CommonAttributes)
175 Возвращает CommonAttributes
```

<a id="sym-1495935"></a>

## INetworkReplayStreamer::GetLastError

Source/Runtime/NetworkReplayStreaming/NetworkReplayStreaming/Private/NetworkReplayStreaming.cpp, строка 179 · function

```
PRAGMA_DISABLE_DEPRECATION_WARNINGS ENetworkReplayError::Type INetworkReplayStreamer::GetLastError() const
```

AST · строки 179–182

```
181 Возвращает HasError() ? ENetworkReplayError::ServiceUnavailable : ENetworkReplayError::None
```

<a id="sym-1495936"></a>

## INetworkReplayStreamer::INetworkReplayStreamer

Source/Runtime/NetworkReplayStreaming/NetworkReplayStreaming/Private/NetworkReplayStreaming.cpp, строка 185 · prototype

```
PRAGMA_ENABLE_DEPRECATION_WARNINGS INetworkReplayStreamer::INetworkReplayStreamer()
```

Явное объявление · строки 185–185

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1495937"></a>

## INetworkReplayStreamer::~INetworkReplayStreamer

Source/Runtime/NetworkReplayStreaming/NetworkReplayStreaming/Private/NetworkReplayStreaming.cpp, строка 186 · prototype

```
INetworkReplayStreamer::~INetworkReplayStreamer()
```

Явное объявление · строки 186–186

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1495938"></a>

## INetworkReplayStreamer::HasError

Source/Runtime/NetworkReplayStreaming/NetworkReplayStreaming/Private/NetworkReplayStreaming.cpp, строка 188 · function

```
bool INetworkReplayStreamer::HasError() const
```

Возвращает результат ExtendedError.IsValid без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 188–191

```
190 Возвращает ExtendedError.IsValid()
```

<a id="sym-1495939"></a>

## INetworkReplayStreamer::SetExtendedError

Source/Runtime/NetworkReplayStreaming/NetworkReplayStreaming/Private/NetworkReplayStreaming.cpp, строка 193 · function

```
void INetworkReplayStreamer::SetExtendedError(UE::Net::FNetResult && Result)
```

AST · строки 193–196

```
195 Вызывает AddToChainResultPtr(ExtendedError, MoveTemp(Result))
```

<a id="sym-1495940"></a>

## INetworkReplayStreamer::HandleLastError

Source/Runtime/NetworkReplayStreaming/NetworkReplayStreaming/Private/NetworkReplayStreaming.cpp, строка 198 · function

```
UE::Net::EHandleNetResult INetworkReplayStreamer::HandleLastError(UE::Net::FNetResultManager & ResultManager)
```

AST · строки 198–208

```
200 Объявляет — UE::Net::EHandleNetResult ReturnVal = UE::Net::EHandleNetResult::NotHandled;
202 Если (ExtendedError.IsValid())
204   Записывает в ReturnVal значение ResultManager.HandleNetResult(MoveTemp(*ExtendedError))
207 Возвращает ReturnVal
```

<a id="sym-1495941"></a>

## FReplayEventListItem::FReplayEventListItem

Source/Runtime/NetworkReplayStreaming/NetworkReplayStreaming/Public/NetworkReplayStreaming.h, строка 35 · function

```
FReplayEventListItem::FReplayEventListItem()
```

AST · строки 35–35

```
35 Инициализирует — : Time1(0), Time2(0)
35 Пустое тело функции.
```

<a id="sym-1495942"></a>

## FReplayEventListItem::~FReplayEventListItem

Source/Runtime/NetworkReplayStreaming/NetworkReplayStreaming/Public/NetworkReplayStreaming.h, строка 36 · prototype

```
FReplayEventListItem::~FReplayEventListItem()
```

Явное объявление · строки 36–36

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1495943"></a>

## FReplayEventList::FReplayEventList

Source/Runtime/NetworkReplayStreaming/NetworkReplayStreaming/Public/NetworkReplayStreaming.h, строка 57 · function

```
FReplayEventList::FReplayEventList()
```

AST · строки 57–58

```
58 Пустое тело функции.
```

<a id="sym-1495944"></a>

## FReplayEventList::~FReplayEventList

Source/Runtime/NetworkReplayStreaming/NetworkReplayStreaming/Public/NetworkReplayStreaming.h, строка 59 · prototype

```
FReplayEventList::~FReplayEventList()
```

Явное объявление · строки 59–59

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1495945"></a>

## FNetworkReplayStreamInfo::FNetworkReplayStreamInfo

Source/Runtime/NetworkReplayStreaming/NetworkReplayStreaming/Public/NetworkReplayStreaming.h, строка 72 · function

```
FNetworkReplayStreamInfo::FNetworkReplayStreamInfo()
```

AST · строки 72–72

```
72 Инициализирует — : Timestamp( 0 ), SizeInBytes( 0 ), LengthInMS( 0 ), NumViewers( 0 ), Changelist( 0 ), bIsLive(false), bShouldKeep( false )
72 Пустое тело функции.
```

<a id="sym-1495946"></a>

## ENetworkReplayError::ToString

Source/Runtime/NetworkReplayStreaming/NetworkReplayStreaming/Public/NetworkReplayStreaming.h, строка 114 · function

```
PRAGMA_DISABLE_DEPRECATION_WARNINGS const TCHAR * ENetworkReplayError::ToString(const ENetworkReplayError::Type FailureType)
```

AST · строки 114–124

```
116 Выбор ветви — switch ( FailureType )
118   Ветка None
119     Возвращает TEXT( "None" )
120   Ветка ServiceUnavailable
121     Возвращает TEXT( "ServiceUnavailable" )
123 Возвращает TEXT( "Unknown ENetworkReplayError error" )
```

<a id="sym-1495947"></a>

## DECLARE_DELEGATE_TwoParams

Source/Runtime/NetworkReplayStreaming/NetworkReplayStreaming/Public/NetworkReplayStreaming.h, строка 134 · prototype

```
DECLARE_DELEGATE_TwoParams(FOnStreamReadyDelegate,const bool,const bool)
```

Явное объявление · строки 134–134

```
Объявляет одноадресный делегат. Аргументы объявления — (FOnStreamReadyDelegate,const bool,const bool). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:57  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void(Param1Type, Param2Type))
```

<a id="sym-1495948"></a>

## DECLARE_DELEGATE_TwoParams

Source/Runtime/NetworkReplayStreaming/NetworkReplayStreaming/Public/NetworkReplayStreaming.h, строка 141 · prototype

```
DECLARE_DELEGATE_TwoParams(FOnCheckpointReadyDelegate,const bool,const int64)
```

Явное объявление · строки 141–141

```
Объявляет одноадресный делегат. Аргументы объявления — (FOnCheckpointReadyDelegate,const bool,const int64). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:57  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void(Param1Type, Param2Type))
```

<a id="sym-1495949"></a>

## DECLARE_DELEGATE_OneParam

Source/Runtime/NetworkReplayStreaming/NetworkReplayStreaming/Public/NetworkReplayStreaming.h, строка 148 · prototype

```
DECLARE_DELEGATE_OneParam(FOnDeleteFinishedStreamComplete,const bool)
```

Явное объявление · строки 148–148

```
Объявляет одноадресный делегат. Аргументы объявления — (FOnDeleteFinishedStreamComplete,const bool). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:48  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-1495950"></a>

## DECLARE_DELEGATE_OneParam

Source/Runtime/NetworkReplayStreaming/NetworkReplayStreaming/Public/NetworkReplayStreaming.h, строка 155 · prototype

```
DECLARE_DELEGATE_OneParam(FOnEnumerateStreamsComplete,const TArray<FNetworkReplayStreamInfo> &)
```

Явное объявление · строки 155–155

```
Объявляет одноадресный делегат. Аргументы объявления — (FOnEnumerateStreamsComplete,const TArray<FNetworkReplayStreamInfo> &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:48  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-1495951"></a>

## DECLARE_DELEGATE_TwoParams

Source/Runtime/NetworkReplayStreaming/NetworkReplayStreaming/Public/NetworkReplayStreaming.h, строка 163 · prototype

```
DECLARE_DELEGATE_TwoParams(FEnumerateEventsCompleteDelegate,const FReplayEventList &,bool)
```

Явное объявление · строки 163–163

```
Объявляет одноадресный делегат. Аргументы объявления — (FEnumerateEventsCompleteDelegate,const FReplayEventList &,bool). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:57  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void(Param1Type, Param2Type))
```

<a id="sym-1495952"></a>

## DECLARE_DELEGATE_TwoParams

Source/Runtime/NetworkReplayStreaming/NetworkReplayStreaming/Public/NetworkReplayStreaming.h, строка 171 · prototype

```
DECLARE_DELEGATE_TwoParams(FOnRequestEventDataComplete,const TArray<uint8> &,bool)
```

Явное объявление · строки 171–171

```
Объявляет одноадресный делегат. Аргументы объявления — (FOnRequestEventDataComplete,const TArray<uint8> &,bool). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:57  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void(Param1Type, Param2Type))
```

<a id="sym-1495953"></a>

## FStreamingResultBase::~FStreamingResultBase

Source/Runtime/NetworkReplayStreaming/NetworkReplayStreaming/Public/NetworkReplayStreaming.h, строка 218 · prototype

```
FStreamingResultBase::~FStreamingResultBase()
```

Явное объявление · строки 218–218

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1495954"></a>

## FStreamingResultBase::WasSuccessful

Source/Runtime/NetworkReplayStreaming/NetworkReplayStreaming/Public/NetworkReplayStreaming.h, строка 220 · function

```
bool FStreamingResultBase::WasSuccessful() const
```

Результат определяет оператор == для левого операнда EStreamingOperationResult::Success и правого операнда Result.

AST · строки 220–223

```
222 Возвращает EStreamingOperationResult::Success == Result
```

<a id="sym-1495955"></a>

## DECLARE_DELEGATE_OneParam

Source/Runtime/NetworkReplayStreaming/NetworkReplayStreaming/Public/NetworkReplayStreaming.h, строка 233 · prototype

```
DECLARE_DELEGATE_OneParam(FStartStreamingCallback,const FStartStreamingResult &)
```

Явное объявление · строки 233–233

```
Объявляет одноадресный делегат. Аргументы объявления — (FStartStreamingCallback,const FStartStreamingResult &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:48  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-1495956"></a>

## UpgradeStartStreamingDelegate

Source/Runtime/NetworkReplayStreaming/NetworkReplayStreaming/Public/NetworkReplayStreaming.h, строка 235 · function

```
FStartStreamingCallback UpgradeStartStreamingDelegate(const FOnStreamReadyDelegate & OldDelegate)
```

AST · строки 235–248

```
237 Если (OldDelegate.IsBound())
239   Возвращает FStartStreamingCallback::CreateLambda([OldDelegate](const FStartStreamingResult& Result) { OldDelegate.ExecuteIfBound(Result.WasSuccessful(), Result.bRecording); })
244 Иначе
246   Возвращает FStartStreamingCallback()
```

<a id="sym-1495957"></a>

## UpgradeStartStreamingDelegate::__anonc33dcbdd0102

Source/Runtime/NetworkReplayStreaming/NetworkReplayStreaming/Public/NetworkReplayStreaming.h, строка 240 · function

```
UpgradeStartStreamingDelegate::__anonc33dcbdd0102(const FStartStreamingResult& Result)
```

Лямбда AST · строки 240–242

```
239 Захват лямбды — [OldDelegate]
241 Вызывает OldDelegate.ExecuteIfBound(Result.WasSuccessful(), Result.bRecording)
```

<a id="sym-1495958"></a>

## DECLARE_DELEGATE_OneParam

Source/Runtime/NetworkReplayStreaming/NetworkReplayStreaming/Public/NetworkReplayStreaming.h, строка 277 · prototype

```
DECLARE_DELEGATE_OneParam(FGotoCallback,const FGotoResult &)
```

Явное объявление · строки 277–277

```
Объявляет одноадресный делегат. Аргументы объявления — (FGotoCallback,const FGotoResult &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:48  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-1495959"></a>

## UpgradeGotoDelegate

Source/Runtime/NetworkReplayStreaming/NetworkReplayStreaming/Public/NetworkReplayStreaming.h, строка 279 · function

```
FGotoCallback UpgradeGotoDelegate(const FOnCheckpointReadyDelegate & OldDelegate)
```

AST · строки 279–292

```
281 Если (OldDelegate.IsBound())
283   Возвращает FGotoCallback::CreateLambda([OldDelegate](const FGotoResult& Result) { OldDelegate.ExecuteIfBound(Result.WasSuccessful(), Result.ExtraTimeMS); })
288 Иначе
290   Возвращает FGotoCallback()
```

<a id="sym-1495960"></a>

## UpgradeGotoDelegate::__anonc33dcbdd0202

Source/Runtime/NetworkReplayStreaming/NetworkReplayStreaming/Public/NetworkReplayStreaming.h, строка 284 · function

```
UpgradeGotoDelegate::__anonc33dcbdd0202(const FGotoResult& Result)
```

Лямбда AST · строки 284–286

```
283 Захват лямбды — [OldDelegate]
285 Вызывает OldDelegate.ExecuteIfBound(Result.WasSuccessful(), Result.ExtraTimeMS)
```

<a id="sym-1495961"></a>

## DECLARE_DELEGATE_OneParam

Source/Runtime/NetworkReplayStreaming/NetworkReplayStreaming/Public/NetworkReplayStreaming.h, строка 300 · prototype

```
DECLARE_DELEGATE_OneParam(FDeleteFinishedStreamCallback,const FDeleteFinishedStreamResult &)
```

Явное объявление · строки 300–300

```
Объявляет одноадресный делегат. Аргументы объявления — (FDeleteFinishedStreamCallback,const FDeleteFinishedStreamResult &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:48  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-1495962"></a>

## UpgradeDeleteFinishedStreamDelegate

Source/Runtime/NetworkReplayStreaming/NetworkReplayStreaming/Public/NetworkReplayStreaming.h, строка 302 · function

```
FDeleteFinishedStreamCallback UpgradeDeleteFinishedStreamDelegate(const FOnDeleteFinishedStreamComplete & OldDelegate)
```

AST · строки 302–315

```
304 Если (OldDelegate.IsBound())
306   Возвращает FDeleteFinishedStreamCallback::CreateLambda([OldDelegate](const FDeleteFinishedStreamResult& Result) { OldDelegate.ExecuteIfBound(Result.WasSuccessful()); })
311 Иначе
313   Возвращает FDeleteFinishedStreamCallback()
```

<a id="sym-1495963"></a>

## UpgradeDeleteFinishedStreamDelegate::__anonc33dcbdd0302

Source/Runtime/NetworkReplayStreaming/NetworkReplayStreaming/Public/NetworkReplayStreaming.h, строка 307 · function

```
UpgradeDeleteFinishedStreamDelegate::__anonc33dcbdd0302(const FDeleteFinishedStreamResult& Result)
```

Лямбда AST · строки 307–309

```
306 Захват лямбды — [OldDelegate]
308 Вызывает OldDelegate.ExecuteIfBound(Result.WasSuccessful())
```

<a id="sym-1495964"></a>

## DECLARE_DELEGATE_OneParam

Source/Runtime/NetworkReplayStreaming/NetworkReplayStreaming/Public/NetworkReplayStreaming.h, строка 328 · prototype

```
DECLARE_DELEGATE_OneParam(FEnumerateStreamsCallback,const FEnumerateStreamsResult &)
```

Явное объявление · строки 328–328

```
Объявляет одноадресный делегат. Аргументы объявления — (FEnumerateStreamsCallback,const FEnumerateStreamsResult &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:48  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-1495965"></a>

## UpgradeEnumerateStreamsDelegate

Source/Runtime/NetworkReplayStreaming/NetworkReplayStreaming/Public/NetworkReplayStreaming.h, строка 330 · function

```
FEnumerateStreamsCallback UpgradeEnumerateStreamsDelegate(const FOnEnumerateStreamsComplete & OldDelegate)
```

AST · строки 330–343

```
332 Если (OldDelegate.IsBound())
334   Возвращает FEnumerateStreamsCallback::CreateLambda([OldDelegate](const FEnumerateStreamsResult& Result) { OldDelegate.ExecuteIfBound(Result.FoundStreams); })
339 Иначе
341   Возвращает FEnumerateStreamsCallback()
```

<a id="sym-1495966"></a>

## UpgradeEnumerateStreamsDelegate::__anonc33dcbdd0402

Source/Runtime/NetworkReplayStreaming/NetworkReplayStreaming/Public/NetworkReplayStreaming.h, строка 335 · function

```
UpgradeEnumerateStreamsDelegate::__anonc33dcbdd0402(const FEnumerateStreamsResult& Result)
```

Лямбда AST · строки 335–337

```
334 Захват лямбды — [OldDelegate]
336 Вызывает OldDelegate.ExecuteIfBound(Result.FoundStreams)
```

<a id="sym-1495967"></a>

## DECLARE_DELEGATE_OneParam

Source/Runtime/NetworkReplayStreaming/NetworkReplayStreaming/Public/NetworkReplayStreaming.h, строка 353 · prototype

```
DECLARE_DELEGATE_OneParam(FEnumerateEventsCallback,const FEnumerateEventsResult &)
```

Явное объявление · строки 353–353

```
Объявляет одноадресный делегат. Аргументы объявления — (FEnumerateEventsCallback,const FEnumerateEventsResult &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:48  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-1495968"></a>

## UpgradeEnumerateEventsDelegate

Source/Runtime/NetworkReplayStreaming/NetworkReplayStreaming/Public/NetworkReplayStreaming.h, строка 355 · function

```
FEnumerateEventsCallback UpgradeEnumerateEventsDelegate(const FEnumerateEventsCompleteDelegate & OldDelegate)
```

AST · строки 355–368

```
357 Если (OldDelegate.IsBound())
359   Возвращает FEnumerateEventsCallback::CreateLambda([OldDelegate](const FEnumerateEventsResult& Result) { OldDelegate.ExecuteIfBound(Result.ReplayEventList, Result.WasSuccessful()); })
364 Иначе
366   Возвращает FEnumerateEventsCallback()
```

<a id="sym-1495969"></a>

## UpgradeEnumerateEventsDelegate::__anonc33dcbdd0502

Source/Runtime/NetworkReplayStreaming/NetworkReplayStreaming/Public/NetworkReplayStreaming.h, строка 360 · function

```
UpgradeEnumerateEventsDelegate::__anonc33dcbdd0502(const FEnumerateEventsResult& Result)
```

Лямбда AST · строки 360–362

```
359 Захват лямбды — [OldDelegate]
361 Вызывает OldDelegate.ExecuteIfBound(Result.ReplayEventList, Result.WasSuccessful())
```

<a id="sym-1495970"></a>

## DECLARE_DELEGATE_OneParam

Source/Runtime/NetworkReplayStreaming/NetworkReplayStreaming/Public/NetworkReplayStreaming.h, строка 378 · prototype

```
DECLARE_DELEGATE_OneParam(FRequestEventDataCallback,const FRequestEventDataResult &)
```

Явное объявление · строки 378–378

```
Объявляет одноадресный делегат. Аргументы объявления — (FRequestEventDataCallback,const FRequestEventDataResult &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:48  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-1495971"></a>

## UpgradeRequestEventDelegate

Source/Runtime/NetworkReplayStreaming/NetworkReplayStreaming/Public/NetworkReplayStreaming.h, строка 380 · function

```
FRequestEventDataCallback UpgradeRequestEventDelegate(const FOnRequestEventDataComplete & OldDelegate)
```

AST · строки 380–393

```
382 Если (OldDelegate.IsBound())
384   Возвращает FRequestEventDataCallback::CreateLambda([OldDelegate](const FRequestEventDataResult& Result) { OldDelegate.ExecuteIfBound(Result.ReplayEventListItem, Result.WasSuccessful()); })
389 Иначе
391   Возвращает FRequestEventDataCallback()
```

<a id="sym-1495972"></a>

## UpgradeRequestEventDelegate::__anonc33dcbdd0602

Source/Runtime/NetworkReplayStreaming/NetworkReplayStreaming/Public/NetworkReplayStreaming.h, строка 385 · function

```
UpgradeRequestEventDelegate::__anonc33dcbdd0602(const FRequestEventDataResult& Result)
```

Лямбда AST · строки 385–387

```
384 Захват лямбды — [OldDelegate]
386 Вызывает OldDelegate.ExecuteIfBound(Result.ReplayEventListItem, Result.WasSuccessful())
```

<a id="sym-1495973"></a>

## DECLARE_DELEGATE_OneParam

Source/Runtime/NetworkReplayStreaming/NetworkReplayStreaming/Public/NetworkReplayStreaming.h, строка 403 · prototype

```
DECLARE_DELEGATE_OneParam(FRequestEventGroupDataCallback,const FRequestEventGroupDataResult &)
```

Явное объявление · строки 403–403

```
Объявляет одноадресный делегат. Аргументы объявления — (FRequestEventGroupDataCallback,const FRequestEventGroupDataResult &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:48  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-1495974"></a>

## DECLARE_DELEGATE_OneParam

Source/Runtime/NetworkReplayStreaming/NetworkReplayStreaming/Public/NetworkReplayStreaming.h, строка 411 · prototype

```
DECLARE_DELEGATE_OneParam(FDownloadHeaderCallback,const FDownloadHeaderResult &)
```

Явное объявление · строки 411–411

```
Объявляет одноадресный делегат. Аргументы объявления — (FDownloadHeaderCallback,const FDownloadHeaderResult &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:48  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-1495975"></a>

## UpgradeDownloadHeaderDelegate

Source/Runtime/NetworkReplayStreaming/NetworkReplayStreaming/Public/NetworkReplayStreaming.h, строка 413 · function

```
FDownloadHeaderCallback UpgradeDownloadHeaderDelegate(const FOnDownloadHeaderComplete & OldDelegate)
```

AST · строки 413–426

```
415 Если (OldDelegate.IsBound())
417   Возвращает FDownloadHeaderCallback::CreateLambda([OldDelegate](const FDownloadHeaderResult& Result) { OldDelegate.ExecuteIfBound(Result.WasSuccessful()); })
422 Иначе
424   Возвращает FDownloadHeaderCallback()
```

<a id="sym-1495976"></a>

## UpgradeDownloadHeaderDelegate::__anonc33dcbdd0702

Source/Runtime/NetworkReplayStreaming/NetworkReplayStreaming/Public/NetworkReplayStreaming.h, строка 418 · function

```
UpgradeDownloadHeaderDelegate::__anonc33dcbdd0702(const FDownloadHeaderResult& Result)
```

Лямбда AST · строки 418–420

```
417 Захват лямбды — [OldDelegate]
419 Вызывает OldDelegate.ExecuteIfBound(Result.WasSuccessful())
```

<a id="sym-1495977"></a>

## DECLARE_DELEGATE_OneParam

Source/Runtime/NetworkReplayStreaming/NetworkReplayStreaming/Public/NetworkReplayStreaming.h, строка 439 · prototype

```
DECLARE_DELEGATE_OneParam(FSearchEventsCallback,const FSearchEventsResult &)
```

Явное объявление · строки 439–439

```
Объявляет одноадресный делегат. Аргументы объявления — (FSearchEventsCallback,const FSearchEventsResult &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:48  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-1495978"></a>

## UpgradeSearchEventsDelegate

Source/Runtime/NetworkReplayStreaming/NetworkReplayStreaming/Public/NetworkReplayStreaming.h, строка 441 · function

```
FSearchEventsCallback UpgradeSearchEventsDelegate(const FOnEnumerateStreamsComplete & OldDelegate)
```

AST · строки 441–454

```
443 Если (OldDelegate.IsBound())
445   Возвращает FSearchEventsCallback::CreateLambda([OldDelegate](const FSearchEventsResult& Result) { OldDelegate.ExecuteIfBound(Result.FoundStreams); })
450 Иначе
452   Возвращает FSearchEventsCallback()
```

<a id="sym-1495979"></a>

## UpgradeSearchEventsDelegate::__anonc33dcbdd0802

Source/Runtime/NetworkReplayStreaming/NetworkReplayStreaming/Public/NetworkReplayStreaming.h, строка 446 · function

```
UpgradeSearchEventsDelegate::__anonc33dcbdd0802(const FSearchEventsResult& Result)
```

Лямбда AST · строки 446–448

```
445 Захват лямбды — [OldDelegate]
447 Вызывает OldDelegate.ExecuteIfBound(Result.FoundStreams)
```

<a id="sym-1495980"></a>

## DECLARE_DELEGATE_OneParam

Source/Runtime/NetworkReplayStreaming/NetworkReplayStreaming/Public/NetworkReplayStreaming.h, строка 470 · prototype

```
DECLARE_DELEGATE_OneParam(FKeepReplayCallback,const FKeepReplayResult &)
```

Явное объявление · строки 470–470

```
Объявляет одноадресный делегат. Аргументы объявления — (FKeepReplayCallback,const FKeepReplayResult &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:48  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-1495981"></a>

## DECLARE_DELEGATE_OneParam

Source/Runtime/NetworkReplayStreaming/NetworkReplayStreaming/Public/NetworkReplayStreaming.h, строка 478 · prototype

```
DECLARE_DELEGATE_OneParam(FRenameReplayCallback,const FRenameReplayResult &)
```

Явное объявление · строки 478–478

```
Объявляет одноадресный делегат. Аргументы объявления — (FRenameReplayCallback,const FRenameReplayResult &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:48  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-1495982"></a>

## LexToString

Source/Runtime/NetworkReplayStreaming/NetworkReplayStreaming/Public/NetworkReplayStreaming.h, строка 504 · prototype

```
FString LexToString(const EReplayStreamerState State)
```

[Разбор связанной реализации](symbols-1496.md#sym-1495933)

<a id="sym-1495983"></a>

## DECLARE_MULTICAST_DELEGATE_TwoParams

Source/Runtime/NetworkReplayStreaming/NetworkReplayStreaming/Public/NetworkReplayStreaming.h, строка 506 · prototype

```
DECLARE_MULTICAST_DELEGATE_TwoParams(FOnReplayGetAnalyticsAttributes,const class INetworkReplayStreamer *,TArray<FAnalyticsEventAttribute> &)
```

Явное объявление · строки 506–506

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnReplayGetAnalyticsAttributes,const class INetworkReplayStreamer *,TArray<FAnalyticsEventAttribute> &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:58  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type, Param2Type))
```

<a id="sym-1495984"></a>

## INetworkReplayStreamer::INetworkReplayStreamer

Source/Runtime/NetworkReplayStreaming/NetworkReplayStreaming/Public/NetworkReplayStreaming.h, строка 518 · prototype

```
INetworkReplayStreamer::INetworkReplayStreamer()
```

[Разбор связанной реализации](symbols-1496.md#sym-1495936)

<a id="sym-1495985"></a>

## INetworkReplayStreamer::~INetworkReplayStreamer

Source/Runtime/NetworkReplayStreaming/NetworkReplayStreaming/Public/NetworkReplayStreaming.h, строка 519 · prototype

```
INetworkReplayStreamer::~INetworkReplayStreamer()
```

[Разбор связанной реализации](symbols-1496.md#sym-1495937)

<a id="sym-1495986"></a>

## INetworkReplayStreamer::StartStreaming

Source/Runtime/NetworkReplayStreaming/NetworkReplayStreaming/Public/NetworkReplayStreaming.h, строка 521 · prototype

```
void INetworkReplayStreamer::StartStreaming(const FStartStreamingParameters & Params,const FStartStreamingCallback & Delegate)
```

Явное объявление · строки 521–521

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1495987"></a>

## INetworkReplayStreamer::StopStreaming

Source/Runtime/NetworkReplayStreaming/NetworkReplayStreaming/Public/NetworkReplayStreaming.h, строка 523 · prototype

```
void INetworkReplayStreamer::StopStreaming()
```

Явное объявление · строки 523–523

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1495988"></a>

## INetworkReplayStreamer::GetHeaderArchive

Source/Runtime/NetworkReplayStreaming/NetworkReplayStreaming/Public/NetworkReplayStreaming.h, строка 524 · prototype

```
FArchive * INetworkReplayStreamer::GetHeaderArchive()
```

Явное объявление · строки 524–524

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1495989"></a>

## INetworkReplayStreamer::GetStreamingArchive

Source/Runtime/NetworkReplayStreaming/NetworkReplayStreaming/Public/NetworkReplayStreaming.h, строка 525 · prototype

```
FArchive * INetworkReplayStreamer::GetStreamingArchive()
```

Явное объявление · строки 525–525

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1495990"></a>

## INetworkReplayStreamer::GetCheckpointArchive

Source/Runtime/NetworkReplayStreaming/NetworkReplayStreaming/Public/NetworkReplayStreaming.h, строка 526 · prototype

```
FArchive * INetworkReplayStreamer::GetCheckpointArchive()
```

Явное объявление · строки 526–526

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1495991"></a>

## INetworkReplayStreamer::FlushCheckpoint

Source/Runtime/NetworkReplayStreaming/NetworkReplayStreaming/Public/NetworkReplayStreaming.h, строка 527 · prototype

```
void INetworkReplayStreamer::FlushCheckpoint(const uint32 TimeInMS)
```

Явное объявление · строки 527–527

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1495992"></a>

## INetworkReplayStreamer::GotoCheckpointIndex

Source/Runtime/NetworkReplayStreaming/NetworkReplayStreaming/Public/NetworkReplayStreaming.h, строка 529 · prototype

```
void INetworkReplayStreamer::GotoCheckpointIndex(const int32 CheckpointIndex,const FGotoCallback & Delegate,EReplayCheckpointType CheckpointType)
```

Явное объявление · строки 529–529

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1495993"></a>

## INetworkReplayStreamer::GotoTimeInMS

Source/Runtime/NetworkReplayStreaming/NetworkReplayStreaming/Public/NetworkReplayStreaming.h, строка 531 · prototype

```
void INetworkReplayStreamer::GotoTimeInMS(const uint32 TimeInMS,const FGotoCallback & Delegate,EReplayCheckpointType CheckpointType)
```

Явное объявление · строки 531–531

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1495994"></a>

## INetworkReplayStreamer::IsCheckpointTypeSupported

Source/Runtime/NetworkReplayStreaming/NetworkReplayStreaming/Public/NetworkReplayStreaming.h, строка 533 · prototype

```
bool INetworkReplayStreamer::IsCheckpointTypeSupported(EReplayCheckpointType CheckpointType) const
```

Явное объявление · строки 533–533

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1495995"></a>

## INetworkReplayStreamer::UpdateTotalDemoTime

Source/Runtime/NetworkReplayStreaming/NetworkReplayStreaming/Public/NetworkReplayStreaming.h, строка 535 · prototype

```
void INetworkReplayStreamer::UpdateTotalDemoTime(uint32 TimeInMS)
```

Явное объявление · строки 535–535

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1495996"></a>

## INetworkReplayStreamer::UpdatePlaybackTime

Source/Runtime/NetworkReplayStreaming/NetworkReplayStreaming/Public/NetworkReplayStreaming.h, строка 536 · prototype

```
void INetworkReplayStreamer::UpdatePlaybackTime(uint32 TimeInMS)
```

Явное объявление · строки 536–536

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1495997"></a>

## INetworkReplayStreamer::GetTotalDemoTime

Source/Runtime/NetworkReplayStreaming/NetworkReplayStreaming/Public/NetworkReplayStreaming.h, строка 539 · prototype

```
uint32 INetworkReplayStreamer::GetTotalDemoTime() const
```

Явное объявление · строки 539–539

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1495998"></a>

## INetworkReplayStreamer::IsDataAvailable

Source/Runtime/NetworkReplayStreaming/NetworkReplayStreaming/Public/NetworkReplayStreaming.h, строка 541 · prototype

```
bool INetworkReplayStreamer::IsDataAvailable() const
```

Явное объявление · строки 541–541

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1495999"></a>

## INetworkReplayStreamer::SetHighPriorityTimeRange

Source/Runtime/NetworkReplayStreaming/NetworkReplayStreaming/Public/NetworkReplayStreaming.h, строка 542 · prototype

```
void INetworkReplayStreamer::SetHighPriorityTimeRange(const uint32 StartTimeInMS,const uint32 EndTimeInMS)
```

Явное объявление · строки 542–542

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1496000"></a>

## INetworkReplayStreamer::IsDataAvailableForTimeRange

Source/Runtime/NetworkReplayStreaming/NetworkReplayStreaming/Public/NetworkReplayStreaming.h, строка 543 · prototype

```
bool INetworkReplayStreamer::IsDataAvailableForTimeRange(const uint32 StartTimeInMS,const uint32 EndTimeInMS)
```

Явное объявление · строки 543–543

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

