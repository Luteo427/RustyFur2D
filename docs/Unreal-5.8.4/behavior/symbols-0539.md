# Записи 538001–539000

[По модулям](README.md) · [Предыдущий том](symbols-0538.md) · [Следующий том](symbols-0540.md)

<a id="sym-538001"></a>

## FOnlineTurnBasedIOS::RegisterTurnBasedMatchInterfaceObject

Plugins/Online/IOS/OnlineSubsystemIOS/Source/Private/OnlineTurnBasedInterfaceIOS.h, строка 121 · prototype

```
void FOnlineTurnBasedIOS::RegisterTurnBasedMatchInterfaceObject(UObject * Object)
```

[Разбор связанной реализации](symbols-0538.md#sym-537960)

<a id="sym-538002"></a>

## FOnlineTurnBasedIOS::GetTurnBasedMatchInterfaceObject

Plugins/Online/IOS/OnlineSubsystemIOS/Source/Private/OnlineTurnBasedInterfaceIOS.h, строка 122 · function

```
UObject * FOnlineTurnBasedIOS::GetTurnBasedMatchInterfaceObject()
```

AST · строки 122–122

```
122 Возвращает TurnBasedMatchInterfaceObject
```

<a id="sym-538003"></a>

## FOnlineTurnBasedIOS::GetMatchDataSize

Plugins/Online/IOS/OnlineSubsystemIOS/Source/Private/OnlineTurnBasedInterfaceIOS.h, строка 124 · function

```
int32 FOnlineTurnBasedIOS::GetMatchDataSize()
```

AST · строки 124–124

```
124 Возвращает MATCH_DATA_SIZE
```

<a id="sym-538004"></a>

## FOnlineUserCloudInterfaceIOS::~FOnlineUserCloudInterfaceIOS

Plugins/Online/IOS/OnlineSubsystemIOS/Source/Private/OnlineUserCloudInterfaceIOS.cpp, строка 165 · function

```
@end FOnlineUserCloudInterfaceIOS::~FOnlineUserCloudInterfaceIOS()
```

Передаёт управление ClearFiles без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 165–168

```
167 Вызывает ClearFiles()
```

<a id="sym-538005"></a>

## FOnlineUserCloudInterfaceIOS::GetCloudFile

Plugins/Online/IOS/OnlineSubsystemIOS/Source/Private/OnlineUserCloudInterfaceIOS.cpp, строка 170 · function

```
FCloudFile * FOnlineUserCloudInterfaceIOS::GetCloudFile(const FString & FileName,bool bCreateIfMissing)
```

AST · строки 170–192

```
172 Объявляет — FScopeLock ScopeLock(&CloudDataLock);
173 Если (FileName.Len() > 0)
175   Цикл — for (int32 FileIdx = 0; FileIdx < CloudFileData.Num(); FileIdx++)
177     Объявляет — FCloudFile* UserFileData = &CloudFileData[FileIdx];
178     Если (UserFileData && UserFileData->FileName == FileName)
181       Возвращает UserFileData
185   Если (bCreateIfMissing)
187     Возвращает new (CloudFileData)FCloudFile(FileName)
191 Возвращает NULL
```

<a id="sym-538006"></a>

## FOnlineUserCloudInterfaceIOS::GetCloudFileHeader

Plugins/Online/IOS/OnlineSubsystemIOS/Source/Private/OnlineUserCloudInterfaceIOS.cpp, строка 194 · function

```
FCloudFileHeader * FOnlineUserCloudInterfaceIOS::GetCloudFileHeader(const FString & FileName,bool bCreateIfMissing)
```

AST · строки 194–216

```
196 Объявляет — FScopeLock ScopeLock(&CloudDataLock);
197 Если (FileName.Len() > 0)
199   Цикл — for (int32 FileIdx = 0; FileIdx < CloudMetaData.Num(); FileIdx++)
201     Объявляет — FCloudFileHeader* UserFileData = &CloudMetaData[FileIdx];
202     Если (UserFileData && UserFileData->FileName == FileName)
205       Возвращает UserFileData
209   Если (bCreateIfMissing)
211     Операция — new (CloudMetaData)FCloudFileHeader(FileName, FileName, 0)
215 Возвращает NULL
```

<a id="sym-538007"></a>

## FOnlineUserCloudInterfaceIOS::ClearFiles

Plugins/Online/IOS/OnlineSubsystemIOS/Source/Private/OnlineUserCloudInterfaceIOS.cpp, строка 218 · function

```
bool FOnlineUserCloudInterfaceIOS::ClearFiles()
```

AST · строки 218–230

```
220 Объявляет — FScopeLock ScopeLock(&CloudDataLock);
222 Цикл — for (int32 FileIdx = 0; FileIdx < CloudFileData.Num(); FileIdx++)
224   Вызывает CloudFileData[FileIdx].Data.Empty()
228 Вызывает CloudFileData.Empty()
229 Возвращает true
```

<a id="sym-538008"></a>

## FOnlineUserCloudInterfaceIOS::ClearCloudFile

Plugins/Online/IOS/OnlineSubsystemIOS/Source/Private/OnlineUserCloudInterfaceIOS.cpp, строка 232 · function

```
bool FOnlineUserCloudInterfaceIOS::ClearCloudFile(const FString & FileName)
```

AST · строки 232–258

```
234 Объявляет — FScopeLock ScopeLock(&CloudDataLock);
235 Объявляет — int32 FoundIndex = INDEX_NONE;
236 Цикл — for (int32 FileIdx = 0; FileIdx < CloudFileData.Num(); FileIdx++)
238   Объявляет — FCloudFile* UserFileData = &CloudFileData[FileIdx];
239   Если (UserFileData->FileName == FileName)
242     Если (UserFileData->AsyncState == EOnlineAsyncTaskState::InProgress)
244       Возвращает false
247     Вызывает UserFileData->Data.Empty()
248     Записывает в FoundIndex значение FileIdx
249     Выходит из ближайшего цикла или switch — break;
253 Если (FoundIndex != INDEX_NONE)
255   Вызывает CloudFileData.RemoveAtSwap(FoundIndex)
257 Возвращает true
```

<a id="sym-538009"></a>

## FOnlineUserCloudInterfaceIOS::GetFileContents

Plugins/Online/IOS/OnlineSubsystemIOS/Source/Private/OnlineUserCloudInterfaceIOS.cpp, строка 260 · function

```
bool FOnlineUserCloudInterfaceIOS::GetFileContents(const FUniqueNetId & UserId,const FString & FileName,TArray<uint8> & FileContents)
```

AST · строки 260–269

```
262 Объявляет — FCloudFile* CloudFile = GetCloudFile(FileName);
263 Если (CloudFile && CloudFile->AsyncState == EOnlineAsyncTaskState::Done && CloudFile->Data.Num() > 0)
265   Записывает в FileContents значение CloudFile->Data
266   Возвращает true
268 Возвращает false
```

<a id="sym-538010"></a>

## FOnlineUserCloudInterfaceIOS::ClearFiles

Plugins/Online/IOS/OnlineSubsystemIOS/Source/Private/OnlineUserCloudInterfaceIOS.cpp, строка 271 · function

```
bool FOnlineUserCloudInterfaceIOS::ClearFiles(const FUniqueNetId & UserId)
```

AST · строки 271–277

```
275 Вызывает ClearFiles()
276 Возвращает true
```

<a id="sym-538011"></a>

## FOnlineUserCloudInterfaceIOS::ClearFile

Plugins/Online/IOS/OnlineSubsystemIOS/Source/Private/OnlineUserCloudInterfaceIOS.cpp, строка 279 · function

```
bool FOnlineUserCloudInterfaceIOS::ClearFile(const FUniqueNetId & UserId,const FString & FileName)
```

AST · строки 279–285

```
283 Вызывает ClearCloudFile(FileName)
284 Возвращает true
```

<a id="sym-538012"></a>

## FOnlineUserCloudInterfaceIOS::EnumerateUserFiles

Plugins/Online/IOS/OnlineSubsystemIOS/Source/Private/OnlineUserCloudInterfaceIOS.cpp, строка 287 · function

```
void FOnlineUserCloudInterfaceIOS::EnumerateUserFiles(const FUniqueNetId & UserId)
```

AST с фрагментами · строки 287–315

```
289 Записывает в MetaDataState значение EOnlineAsyncTaskState::InProgress
290 Если ([[IOSCloudStorage cloudStorage] query:false fetchHandler:^(CKRecord* record)
292   Объявляет — FString FileName = record.recordID.recordName;
293   Объявляет — FCloudFileHeader* Header = GetCloudFileHeader(FileName, true);
295 Операция — completionHandler:^(CKQueryCursor* cursor, NSError* error)
297 Если (error)
300   Записывает в MetaDataState значение EOnlineAsyncTaskState::Failed
301   Вызывает TriggerOnEnumerateUserFilesCompleteDelegates(false, UserId)
302   Вызывает NSLog(@"Error: %@", error)
304 Иначе
307   Записывает в MetaDataState значение EOnlineAsyncTaskState::Done
308   Вызывает TriggerOnEnumerateUserFilesCompleteDelegates(true, UserId)
309   Вызывает NSLog(@"Enumerated Read!")
311 Фрагмент с неоднозначным синтаксисом — ] == false)
313 Вызывает TriggerOnEnumerateUserFilesCompleteDelegates(false, UserId)
```

<a id="sym-538013"></a>

## FOnlineUserCloudInterfaceIOS::GetUserFileList

Plugins/Online/IOS/OnlineSubsystemIOS/Source/Private/OnlineUserCloudInterfaceIOS.cpp, строка 317 · function

```
void FOnlineUserCloudInterfaceIOS::GetUserFileList(const FUniqueNetId & UserId,TArray<FCloudFileHeader> & UserFiles)
```

AST · строки 317–324

```
319 Цикл с условием — while (MetaDataState == EOnlineAsyncTaskState::InProgress)
321   Вызывает FPlatformProcess::Sleep(0.01f)
323 Записывает в UserFiles значение CloudMetaData
```

<a id="sym-538014"></a>

## FOnlineUserCloudInterfaceIOS::ReadUserFile

Plugins/Online/IOS/OnlineSubsystemIOS/Source/Private/OnlineUserCloudInterfaceIOS.cpp, строка 326 · function

```
bool FOnlineUserCloudInterfaceIOS::ReadUserFile(const FUniqueNetId & UserId,const FString & FileName)
```

AST с фрагментами · строки 326–367

```
328 Объявляет — FCloudFile* CloudFile = GetCloudFile(FileName, true);
329 Если (CloudFile)
331   Объявляет — __block FString NewFile = FileName;
332   Записывает в CloudFile->AsyncState значение EOnlineAsyncTaskState::InProgress
333   Возвращает [[IOSCloudStorage cloudStorage] readFile:FileName.GetNSString()
333   Операция — sharedDB : false completionHandler : ^ (CKRecord *record, NSError *error) { FScopeLock ScopeLock(&CloudDataLock); FCloudFile* File = GetCloudFile(NewFile); if (error) { // TODO: record is potentially not found if (File) { File->AsyncState = EOnlineAsyncTaskState::Failed; } TriggerOnReadUserFileCompleteDelegates(false, UserId, NewFile); NSLog(@"Error: %@", error); } else { // store the contents in the memory record database NSData* data = (NSData*)record[@"contents"]; if (File && data) { File->Data.Empty(); File->Data.Append((uint8*)data.bytes, data.length); File->AsyncState = EOnlineAsyncTaskState::Done; } TriggerOnReadUserFileCompleteDelegates(true, UserId, NewFile); NSLog(@"Record Read!"); } }
360   Фрагмент с неоднозначным синтаксисом — ]
360   Операция — ;
362 Иначе
364   Вызывает TriggerOnReadUserFileCompleteDelegates(false, UserId, FileName)
366 Возвращает false
```

<a id="sym-538015"></a>

## FOnlineUserCloudInterfaceIOS::WriteUserFile

Plugins/Online/IOS/OnlineSubsystemIOS/Source/Private/OnlineUserCloudInterfaceIOS.cpp, строка 369 · function

```
bool FOnlineUserCloudInterfaceIOS::WriteUserFile(const FUniqueNetId & UserId,const FString & FileName,TArray<uint8> & FileContents,bool bCompressBeforeUpload)
```

AST с фрагментами · строки 369–409

```
371 Объявляет — FCloudFile* CloudFile = GetCloudFile(FileName, true);
372 Если (CloudFile)
374   Объявляет — __block TArray<uint8> DataContents = FileContents;
375   Объявляет — __block FString NewFile = FileName;
376   Записывает в CloudFile->AsyncState значение EOnlineAsyncTaskState::InProgress
377   Возвращает [[IOSCloudStorage cloudStorage] writeFile:FileName.GetNSString()
377   Операция — contents : [[NSData alloc] initWithBytes:FileContents.GetData() length : FileContents.Num()] sharedDB : false completionHandler : ^ (CKRecord *record, NSError *error)
379   Объявляет — FScopeLock ScopeLock(&CloudDataLock);
380   Объявляет — FCloudFile* File = GetCloudFile(NewFile);
381   Если (error)
384     Если (File)
386       Записывает в File->AsyncState значение EOnlineAsyncTaskState::Failed
388     Вызывает TriggerOnWriteUserFileCompleteDelegates(false, UserId, NewFile)
389     Вызывает NSLog(@"Error: %@", error)
391   Иначе
393     Объявляет — FCloudFileHeader* Header = GetCloudFileHeader(NewFile, true);
394     Если (File)
396       Записывает в File->Data значение DataContents
397       Записывает в File->AsyncState значение EOnlineAsyncTaskState::Done
399     Вызывает TriggerOnWriteUserFileCompleteDelegates(true, UserId, NewFile)
400     Вызывает NSLog(@"Record Saved!")
402   Фрагмент с неоднозначным синтаксисом — ]
402   Операция — ;
404 Иначе
406   Вызывает TriggerOnWriteUserFileCompleteDelegates(false, UserId, FileName)
408 Возвращает false
```

<a id="sym-538016"></a>

## FOnlineUserCloudInterfaceIOS::CancelWriteUserFile

Plugins/Online/IOS/OnlineSubsystemIOS/Source/Private/OnlineUserCloudInterfaceIOS.cpp, строка 411 · function

```
void FOnlineUserCloudInterfaceIOS::CancelWriteUserFile(const FUniqueNetId & UserId,const FString & FileName)
```

AST · строки 411–414

```
412 Пустое тело функции.
```

<a id="sym-538017"></a>

## FOnlineUserCloudInterfaceIOS::DeleteUserFile

Plugins/Online/IOS/OnlineSubsystemIOS/Source/Private/OnlineUserCloudInterfaceIOS.cpp, строка 417 · function

```
bool FOnlineUserCloudInterfaceIOS::DeleteUserFile(const FUniqueNetId & UserId,const FString & FileName,bool bShouldCloudDelete,bool bShouldLocallyDelete)
```

AST с фрагментами · строки 417–458

```
419 Объявляет — FCloudFile* CloudFile = GetCloudFile(FileName, true);
420 Если (CloudFile)
422   Если (bShouldCloudDelete)
424     Объявляет — __block FString NewFile = FileName;
425     Объявляет — __block bool bDeleteLocal = bShouldLocallyDelete;
426     Возвращает [[IOSCloudStorage cloudStorage] deleteFile:FileName.GetNSString()
426     Операция — sharedDB : false completionHandler : ^ (CKRecordID *record, NSError *error) { if (error) { // TODO: record is potentially not found TriggerOnDeleteUserFileCompleteDelegates(false, UserId, NewFile); NSLog(@"Error: %@", error); } else { // store the contents in the memory record database if (bDeleteLocal) { ClearCloudFile(NewFile); } TriggerOnDeleteUserFileCompleteDelegates(true, UserId, NewFile); NSLog(@"Record Deleted!"); } }
444     Фрагмент с неоднозначным синтаксисом — ]
444     Операция — ;
446   Иначе
446     Если (bShouldLocallyDelete)
448       Вызывает ClearCloudFile(FileName)
449       Вызывает TriggerOnDeleteUserFileCompleteDelegates(true, UserId, FileName)
450       Возвращает true
453 Иначе
455   Вызывает TriggerOnDeleteUserFileCompleteDelegates(false, UserId, FileName)
457 Возвращает false
```

<a id="sym-538018"></a>

## FOnlineUserCloudInterfaceIOS::RequestUsageInfo

Plugins/Online/IOS/OnlineSubsystemIOS/Source/Private/OnlineUserCloudInterfaceIOS.cpp, строка 460 · function

```
bool FOnlineUserCloudInterfaceIOS::RequestUsageInfo(const FUniqueNetId & UserId)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 460–464

```
463 Возвращает false
```

<a id="sym-538019"></a>

## FOnlineUserCloudInterfaceIOS::DumpCloudState

Plugins/Online/IOS/OnlineSubsystemIOS/Source/Private/OnlineUserCloudInterfaceIOS.cpp, строка 466 · function

```
void FOnlineUserCloudInterfaceIOS::DumpCloudState(const FUniqueNetId & UserId)
```

AST · строки 466–469

```
467 Пустое тело функции.
```

<a id="sym-538020"></a>

## FOnlineUserCloudInterfaceIOS::DumpCloudFileState

Plugins/Online/IOS/OnlineSubsystemIOS/Source/Private/OnlineUserCloudInterfaceIOS.cpp, строка 471 · function

```
void FOnlineUserCloudInterfaceIOS::DumpCloudFileState(const FUniqueNetId & UserId,const FString & FileName)
```

AST · строки 471–474

```
472 Пустое тело функции.
```

<a id="sym-538021"></a>

## FOnlineUserCloudInterfaceIOS::InitCloudSave

Plugins/Online/IOS/OnlineSubsystemIOS/Source/Private/OnlineUserCloudInterfaceIOS.cpp, строка 477 · function

```
void FOnlineUserCloudInterfaceIOS::InitCloudSave(bool InIOSAlwaysSyncCloudFiles)
```

AST с фрагментами · строки 477–521

```
479 Записывает в SaveSystem значение (FIOSSaveGameSystem*)IPlatformFeaturesModule::Get().GetSaveGameSystem()
481 Вызывает check(SaveSystem)
483 Записывает в bIOSAlwaysSyncCloudFiles значение InIOSAlwaysSyncCloudFiles
485 Записывает в OnEnumerateUserCloudFilesCompleteDelegate значение FOnEnumerateUserFilesCompleteDelegate::CreateRaw(this, &FOnlineUserCloudInterfaceIOS::OnEnumerateUserFilesComplete)
486 Записывает в OnInitialFetchUserCloudFileCompleteDelegate значение FOnReadUserFileCompleteDelegate::CreateRaw(this, &FOnlineUserCloudInterfaceIOS::OnInitialFetchUserCloudFileComplete)
487 Записывает в OnWriteUserCloudFileCompleteDelegate значение FOnWriteUserFileCompleteDelegate::CreateRaw(this, &FOnlineUserCloudInterfaceIOS::OnWriteUserCloudFileComplete)
488 Записывает в OnReadUserCloudFileCompleteDelegate значение FOnReadUserFileCompleteDelegate::CreateRaw(this, &FOnlineUserCloudInterfaceIOS::OnReadUserCloudFileComplete)
489 Записывает в OnDeleteUserCloudFileCompleteDelegate значение FOnDeleteUserFileCompleteDelegate::CreateRaw(this, &FOnlineUserCloudInterfaceIOS::OnDeleteUserCloudFileComplete)
492 Записывает в SaveSystem->OnUpdateCloudDataFromLocalSave значение FIOSSaveGameSystem::FUpdateCloudDataFromLocalSave::CreateRaw(this, &FOnlineUserCloudInterfaceIOS::OnWriteUserCloudFileBegin)
493 Записывает в SaveSystem->OnUpdateLocalSaveFileFromCloud значение FIOSSaveGameSystem::FUpdateLocalSaveFileFromCloud::CreateRaw(this, &FOnlineUserCloudInterfaceIOS::OnReadUserCloudFileBegin)
494 Записывает в SaveSystem->OnDeleteCloudData значение FIOSSaveGameSystem::FDeleteCloudData::CreateRaw(this, &FOnlineUserCloudInterfaceIOS::OnDeleteUserCloudFileBegin)
496 Записывает в UniqueNetId значение FUniqueNetIdIOS::Create()
498 Обновляет UpdateDictionary операцией = [NSMutableDictionary new]; с OnEnumerateUserCloudFilesCompleteDelegateHandle = AddOnEnumerateUserFilesCompleteDelegate_Handle(OnEnumerateUserCloudFilesCompleteDelegate)
501 Вызывает EnumerateUserFiles(*UniqueNetId)
503 Объявляет — auto RegisterItems = [](auto classToCall) { UGameUserSettings* UserSettings; UserSettings = GEngine->GetGameUserSettings(); check(UserSettings); UserSettings->OnUpdateCloudDataFromGameUserSettings = UGameUserSettings::FUpdateCloudDataFromGameUserSettings::CreateRaw(classToCall, &FOnlineUserCloudInterfaceIOS::OnWriteUserCloudFileBegin); UserSettings->OnUpdateGameUserSettingsFileFromCloud = UGameUserSettings::FUpdateGameUserSettingsFileFromCloud::CreateRaw(classToCall, &FOnlineUserCloudInterfaceIOS::OnReadUserCloudFileBegin); };
513 Если (GEngine)
515   Вызывает RegisterItems(this)
517 Иначе
519   Вызывает FCoreDelegates::GetOnPostEngineInit().AddLambda(RegisterItems, this)
```

<a id="sym-538022"></a>

## FOnlineUserCloudInterfaceIOS::InitCloudSave::__anon59df75240102

Plugins/Online/IOS/OnlineSubsystemIOS/Source/Private/OnlineUserCloudInterfaceIOS.cpp, строка 504 · function

```
FOnlineUserCloudInterfaceIOS::InitCloudSave::__anon59df75240102(auto classToCall)
```

Тело лямбды · строки 504–511

```
505 Объявляет — UGameUserSettings* UserSettings;
506 Записывает в UserSettings значение GEngine->GetGameUserSettings()
507 Вызывает check(UserSettings)
509 Записывает в UserSettings->OnUpdateCloudDataFromGameUserSettings значение UGameUserSettings::FUpdateCloudDataFromGameUserSettings::CreateRaw(classToCall, &FOnlineUserCloudInterfaceIOS::OnWriteUserCloudFileBegin)
510 Записывает в UserSettings->OnUpdateGameUserSettingsFileFromCloud значение UGameUserSettings::FUpdateGameUserSettingsFileFromCloud::CreateRaw(classToCall, &FOnlineUserCloudInterfaceIOS::OnReadUserCloudFileBegin)
```

<a id="sym-538023"></a>

## FOnlineUserCloudInterfaceIOS::OnEnumerateUserFilesComplete

Plugins/Online/IOS/OnlineSubsystemIOS/Source/Private/OnlineUserCloudInterfaceIOS.cpp, строка 523 · function

```
void FOnlineUserCloudInterfaceIOS::OnEnumerateUserFilesComplete(bool bWasSuccessful,const FUniqueNetId & UserId)
```

AST · строки 523–538

```
525 Вызывает ClearOnEnumerateUserFilesCompleteDelegate_Handle(OnEnumerateUserCloudFilesCompleteDelegateHandle)
527 Объявляет — TArray<FCloudFileHeader> UserFiles;
528 Если (bWasSuccessful)
530   Вызывает GetUserFileList(UserId, UserFiles)
532   Цикл — for (int32 Idx = 0; Idx < UserFiles.Num(); Idx++)
534     Записывает в OnReadUserCloudFileCompleteDelegateHandle значение AddOnReadUserFileCompleteDelegate_Handle(OnInitialFetchUserCloudFileCompleteDelegate)
535     Вызывает ReadUserFile(UserId, UserFiles[Idx].FileName)
```

<a id="sym-538024"></a>

## FOnlineUserCloudInterfaceIOS::OnWriteUserCloudFileComplete

Plugins/Online/IOS/OnlineSubsystemIOS/Source/Private/OnlineUserCloudInterfaceIOS.cpp, строка 540 · function

```
void FOnlineUserCloudInterfaceIOS::OnWriteUserCloudFileComplete(bool bWasSuccessful,const FUniqueNetId & UserId,const FString & FileName)
```

AST с фрагментами · строки 540–552

```
542 Вызывает ClearOnWriteUserFileCompleteDelegate_Handle(OnWriteUserCloudFileCompleteDelegateHandle)
544 Если (bWasSuccessful)
547   Фрагмент с неоднозначным синтаксисом — [UpdateDictionary setObject : [NSNumber numberWithBool : false]
547   Операция — forKey : FileName.GetNSString()];
551 Вызывает ClearFile(UserId, FileName)
```

<a id="sym-538025"></a>

## FOnlineUserCloudInterfaceIOS::OnInitialFetchUserCloudFileComplete

Plugins/Online/IOS/OnlineSubsystemIOS/Source/Private/OnlineUserCloudInterfaceIOS.cpp, строка 554 · function

```
void FOnlineUserCloudInterfaceIOS::OnInitialFetchUserCloudFileComplete(bool bWasSuccessful,const FUniqueNetId & UserId,const FString & FileName)
```

AST с фрагментами · строки 554–566

```
556 Вызывает OnReadUserCloudFileComplete(bWasSuccessful, UserId, FileName)
558 Если (bWasSuccessful)
561   Фрагмент с неоднозначным синтаксисом — [UpdateDictionary setObject : [NSNumber numberWithBool : false]
561   Операция — forKey : FileName.GetNSString()];
565 Вызывает ClearFile(UserId, FileName)
```

<a id="sym-538026"></a>

## FOnlineUserCloudInterfaceIOS::OnReadUserCloudFileComplete

Plugins/Online/IOS/OnlineSubsystemIOS/Source/Private/OnlineUserCloudInterfaceIOS.cpp, строка 568 · function

```
void FOnlineUserCloudInterfaceIOS::OnReadUserCloudFileComplete(bool bWasSuccessful,const FUniqueNetId & UserId,const FString & FileName)
```

AST с фрагментами · строки 568–582

```
570 Вызывает ClearOnReadUserFileCompleteDelegate_Handle(OnReadUserCloudFileCompleteDelegateHandle)
572 Если (bWasSuccessful)
575   Объявляет — TArray<uint8> FileContents;
576   Вызывает GetFileContents(UserId, FileName, FileContents)
577   Вызывает FFileHelper::SaveArrayToFile(FileContents, *FileName)
580   Фрагмент с неоднозначным синтаксисом — [UpdateDictionary setObject : [NSNumber numberWithBool : false]
580   Операция — forKey : FileName.GetNSString()];
```

<a id="sym-538027"></a>

## FOnlineUserCloudInterfaceIOS::OnDeleteUserCloudFileComplete

Plugins/Online/IOS/OnlineSubsystemIOS/Source/Private/OnlineUserCloudInterfaceIOS.cpp, строка 584 · function

```
void FOnlineUserCloudInterfaceIOS::OnDeleteUserCloudFileComplete(bool bWasSuccessful,const FUniqueNetId & UserId,const FString & FileName)
```

Передаёт управление ClearOnDeleteUserFileCompleteDelegate_Handle с аргументами OnDeleteUserCloudFileCompleteDelegateHandle. Сам вызов записан как отдельная инструкция.

AST · строки 584–587

```
586 Вызывает ClearOnDeleteUserFileCompleteDelegate_Handle(OnDeleteUserCloudFileCompleteDelegateHandle)
```

<a id="sym-538028"></a>

## FOnlineUserCloudInterfaceIOS::OnWriteUserCloudFileBegin

Plugins/Online/IOS/OnlineSubsystemIOS/Source/Private/OnlineUserCloudInterfaceIOS.cpp, строка 589 · function

```
bool FOnlineUserCloudInterfaceIOS::OnWriteUserCloudFileBegin(const FString & FileName)
```

AST · строки 589–601

```
591 Записывает в OnWriteUserCloudFileCompleteDelegateHandle значение AddOnWriteUserFileCompleteDelegate_Handle(OnWriteUserCloudFileCompleteDelegate)
593 Объявляет — TArray<uint8> FileData;
595 Если (FFileHelper::LoadFileToArray(FileData, *FileName))
597   Возвращает WriteUserFile(*UniqueNetId, FileName, FileData)
600 Возвращает false
```

<a id="sym-538029"></a>

## FOnlineUserCloudInterfaceIOS::ShouldFetchRecordFromCloud

Plugins/Online/IOS/OnlineSubsystemIOS/Source/Private/OnlineUserCloudInterfaceIOS.cpp, строка 603 · function

```
bool FOnlineUserCloudInterfaceIOS::ShouldFetchRecordFromCloud(const FString & FileName)
```

AST с фрагментами · строки 603–616

```
605 Ветка препроцессора — #if !PLATFORM_TVOS
606   Если (!bIOSAlwaysSyncCloudFiles)
608     Операция — NSNumber *value = [UpdateDictionary objectForKey : FileName.GetNSString()
609     Если (value)
611       Возвращает [value boolValue]
615 Возвращает true
```

<a id="sym-538030"></a>

## FOnlineUserCloudInterfaceIOS::OnReadUserCloudFileBegin

Plugins/Online/IOS/OnlineSubsystemIOS/Source/Private/OnlineUserCloudInterfaceIOS.cpp, строка 618 · function

```
bool FOnlineUserCloudInterfaceIOS::OnReadUserCloudFileBegin(const FString & FileName)
```

AST с фрагментами · строки 618–661

```
620 Ветка препроцессора — #if !PLATFORM_TVOS
621   Если (ShouldFetchRecordFromCloud(FileName))
621     Операция — 
624 Записывает в OnReadUserCloudFileCompleteDelegateHandle значение AddOnReadUserFileCompleteDelegate_Handle(OnReadUserCloudFileCompleteDelegate)
627 Цикл с условием — while (MetaDataState == EOnlineAsyncTaskState::InProgress)
629   Вызывает FPlatformProcess::Sleep(0.01f)
631 Если (MetaDataState == EOnlineAsyncTaskState::Failed)
633   Возвращает false
635 Вызывает ensureMsgf(MetaDataState == EOnlineAsyncTaskState::Done, TEXT("CloudKit should be initialized first"))
638 Если (!ReadUserFile(*UniqueNetId, FileName))
640   Возвращает false
642 Объявляет — bool bLoop = true;
643 Цикл с условием — while (bLoop)
647   Объявляет — FScopeLock ScopeLock(&CloudDataLock);
648   Объявляет — FCloudFile* CloudFile = GetCloudFile(FileName, false);
649   Записывает в bLoop значение (CloudFile) ? (CloudFile->AsyncState == EOnlineAsyncTaskState::InProgress) : false
651   Если (bLoop)
653     Вызывает FPlatformProcess::Sleep(0.01f)
658 Вызывает ClearFile(*UniqueNetId, FileName)
660 Возвращает true
```

<a id="sym-538031"></a>

## FOnlineUserCloudInterfaceIOS::OnDeleteUserCloudFileBegin

Plugins/Online/IOS/OnlineSubsystemIOS/Source/Private/OnlineUserCloudInterfaceIOS.cpp, строка 663 · function

```
void FOnlineUserCloudInterfaceIOS::OnDeleteUserCloudFileBegin(const FString & FileName)
```

AST · строки 663–668

```
665 Записывает в OnDeleteUserCloudFileCompleteDelegateHandle значение AddOnDeleteUserFileCompleteDelegate_Handle(OnDeleteUserCloudFileCompleteDelegate)
667 Вызывает DeleteUserFile(*UniqueNetId, FileName, true, true)
```

<a id="sym-538032"></a>

## FOnlineUserCloudInterfaceIOS::GetCloudFile

Plugins/Online/IOS/OnlineSubsystemIOS/Source/Private/OnlineUserCloudInterfaceIOS.h, строка 39 · prototype

```
FCloudFile * FOnlineUserCloudInterfaceIOS::GetCloudFile(const FString & FileName,bool bCreateIfMissing=false)
```

[Разбор связанной реализации](symbols-0539.md#sym-538005)

<a id="sym-538033"></a>

## FOnlineUserCloudInterfaceIOS::GetCloudFileHeader

Plugins/Online/IOS/OnlineSubsystemIOS/Source/Private/OnlineUserCloudInterfaceIOS.h, строка 40 · prototype

```
FCloudFileHeader * FOnlineUserCloudInterfaceIOS::GetCloudFileHeader(const FString & FileName,bool bCreateIfMissing=false)
```

[Разбор связанной реализации](symbols-0539.md#sym-538006)

<a id="sym-538034"></a>

## FOnlineUserCloudInterfaceIOS::ClearFiles

Plugins/Online/IOS/OnlineSubsystemIOS/Source/Private/OnlineUserCloudInterfaceIOS.h, строка 41 · prototype

```
bool FOnlineUserCloudInterfaceIOS::ClearFiles()
```

[Разбор связанной реализации](symbols-0539.md#sym-538007)

<a id="sym-538035"></a>

## FOnlineUserCloudInterfaceIOS::ClearCloudFile

Plugins/Online/IOS/OnlineSubsystemIOS/Source/Private/OnlineUserCloudInterfaceIOS.h, строка 42 · prototype

```
bool FOnlineUserCloudInterfaceIOS::ClearCloudFile(const FString & FileName)
```

[Разбор связанной реализации](symbols-0539.md#sym-538008)

<a id="sym-538036"></a>

## FOnlineUserCloudInterfaceIOS::FOnlineUserCloudInterfaceIOS

Plugins/Online/IOS/OnlineSubsystemIOS/Source/Private/OnlineUserCloudInterfaceIOS.h, строка 45 · function

```
FOnlineUserCloudInterfaceIOS::FOnlineUserCloudInterfaceIOS()
```

AST · строки 45–45

```
45 Инициализирует — : SaveSystem(NULL), UpdateDictionary(NULL)
45 Записывает в MetaDataState значение EOnlineAsyncTaskState::Done
```

<a id="sym-538037"></a>

## FOnlineUserCloudInterfaceIOS::~FOnlineUserCloudInterfaceIOS

Plugins/Online/IOS/OnlineSubsystemIOS/Source/Private/OnlineUserCloudInterfaceIOS.h, строка 46 · prototype

```
FOnlineUserCloudInterfaceIOS::~FOnlineUserCloudInterfaceIOS()
```

Реализация для этой записи пока не установлена.

<a id="sym-538038"></a>

## FOnlineUserCloudInterfaceIOS::GetFileContents

Plugins/Online/IOS/OnlineSubsystemIOS/Source/Private/OnlineUserCloudInterfaceIOS.h, строка 49 · prototype

```
bool FOnlineUserCloudInterfaceIOS::GetFileContents(const FUniqueNetId & UserId,const FString & FileName,TArray<uint8> & FileContents)
```

[Разбор связанной реализации](symbols-0539.md#sym-538009)

Комментарий исходника

```
IOnlineUserCloud
```

<a id="sym-538039"></a>

## FOnlineUserCloudInterfaceIOS::ClearFiles

Plugins/Online/IOS/OnlineSubsystemIOS/Source/Private/OnlineUserCloudInterfaceIOS.h, строка 50 · prototype

```
bool FOnlineUserCloudInterfaceIOS::ClearFiles(const FUniqueNetId & UserId)
```

[Разбор связанной реализации](symbols-0539.md#sym-538010)

<a id="sym-538040"></a>

## FOnlineUserCloudInterfaceIOS::ClearFile

Plugins/Online/IOS/OnlineSubsystemIOS/Source/Private/OnlineUserCloudInterfaceIOS.h, строка 51 · prototype

```
bool FOnlineUserCloudInterfaceIOS::ClearFile(const FUniqueNetId & UserId,const FString & FileName)
```

[Разбор связанной реализации](symbols-0539.md#sym-538011)

<a id="sym-538041"></a>

## FOnlineUserCloudInterfaceIOS::EnumerateUserFiles

Plugins/Online/IOS/OnlineSubsystemIOS/Source/Private/OnlineUserCloudInterfaceIOS.h, строка 52 · prototype

```
void FOnlineUserCloudInterfaceIOS::EnumerateUserFiles(const FUniqueNetId & UserId)
```

[Разбор связанной реализации](symbols-0539.md#sym-538012)

<a id="sym-538042"></a>

## FOnlineUserCloudInterfaceIOS::GetUserFileList

Plugins/Online/IOS/OnlineSubsystemIOS/Source/Private/OnlineUserCloudInterfaceIOS.h, строка 53 · prototype

```
void FOnlineUserCloudInterfaceIOS::GetUserFileList(const FUniqueNetId & UserId,TArray<FCloudFileHeader> & UserFiles)
```

[Разбор связанной реализации](symbols-0539.md#sym-538013)

<a id="sym-538043"></a>

## FOnlineUserCloudInterfaceIOS::ReadUserFile

Plugins/Online/IOS/OnlineSubsystemIOS/Source/Private/OnlineUserCloudInterfaceIOS.h, строка 54 · prototype

```
bool FOnlineUserCloudInterfaceIOS::ReadUserFile(const FUniqueNetId & UserId,const FString & FileName)
```

[Разбор связанной реализации](symbols-0539.md#sym-538014)

<a id="sym-538044"></a>

## FOnlineUserCloudInterfaceIOS::WriteUserFile

Plugins/Online/IOS/OnlineSubsystemIOS/Source/Private/OnlineUserCloudInterfaceIOS.h, строка 55 · prototype

```
bool FOnlineUserCloudInterfaceIOS::WriteUserFile(const FUniqueNetId & UserId,const FString & FileName,TArray<uint8> & FileContents,bool bCompressBeforeUpload=false)
```

[Разбор связанной реализации](symbols-0539.md#sym-538015)

<a id="sym-538045"></a>

## FOnlineUserCloudInterfaceIOS::CancelWriteUserFile

Plugins/Online/IOS/OnlineSubsystemIOS/Source/Private/OnlineUserCloudInterfaceIOS.h, строка 56 · prototype

```
void FOnlineUserCloudInterfaceIOS::CancelWriteUserFile(const FUniqueNetId & UserId,const FString & FileName)
```

[Разбор связанной реализации](symbols-0539.md#sym-538016)

<a id="sym-538046"></a>

## FOnlineUserCloudInterfaceIOS::DeleteUserFile

Plugins/Online/IOS/OnlineSubsystemIOS/Source/Private/OnlineUserCloudInterfaceIOS.h, строка 57 · prototype

```
bool FOnlineUserCloudInterfaceIOS::DeleteUserFile(const FUniqueNetId & UserId,const FString & FileName,bool bShouldCloudDelete,bool bShouldLocallyDelete)
```

[Разбор связанной реализации](symbols-0539.md#sym-538017)

<a id="sym-538047"></a>

## FOnlineUserCloudInterfaceIOS::RequestUsageInfo

Plugins/Online/IOS/OnlineSubsystemIOS/Source/Private/OnlineUserCloudInterfaceIOS.h, строка 58 · prototype

```
bool FOnlineUserCloudInterfaceIOS::RequestUsageInfo(const FUniqueNetId & UserId)
```

[Разбор связанной реализации](symbols-0539.md#sym-538018)

<a id="sym-538048"></a>

## FOnlineUserCloudInterfaceIOS::DumpCloudState

Plugins/Online/IOS/OnlineSubsystemIOS/Source/Private/OnlineUserCloudInterfaceIOS.h, строка 59 · prototype

```
void FOnlineUserCloudInterfaceIOS::DumpCloudState(const FUniqueNetId & UserId)
```

[Разбор связанной реализации](symbols-0539.md#sym-538019)

<a id="sym-538049"></a>

## FOnlineUserCloudInterfaceIOS::DumpCloudFileState

Plugins/Online/IOS/OnlineSubsystemIOS/Source/Private/OnlineUserCloudInterfaceIOS.h, строка 60 · prototype

```
void FOnlineUserCloudInterfaceIOS::DumpCloudFileState(const FUniqueNetId & UserId,const FString & FileName)
```

[Разбор связанной реализации](symbols-0539.md#sym-538020)

<a id="sym-538050"></a>

## FOnlineUserCloudInterfaceIOS::InitCloudSave

Plugins/Online/IOS/OnlineSubsystemIOS/Source/Private/OnlineUserCloudInterfaceIOS.h, строка 63 · prototype

```
void FOnlineUserCloudInterfaceIOS::InitCloudSave(bool InIOSAlwaysSyncCloudFiles)
```

[Разбор связанной реализации](symbols-0539.md#sym-538021)

Комментарий исходника

```
Initialize Cloud saving
```

<a id="sym-538051"></a>

## FOnlineUserCloudInterfaceIOS::OnEnumerateUserFilesComplete

Plugins/Online/IOS/OnlineSubsystemIOS/Source/Private/OnlineUserCloudInterfaceIOS.h, строка 108 · prototype

```
void FOnlineUserCloudInterfaceIOS::OnEnumerateUserFilesComplete(bool bWasSuccessful,const FUniqueNetId & UserId)
```

[Разбор связанной реализации](symbols-0539.md#sym-538023)

Комментарий исходника

```
Delegate triggered when all user files have been enumerated
@param bWasSuccessful did the operation complete successfully
@param UserId user that triggered the operation
```

<a id="sym-538052"></a>

## FOnlineUserCloudInterfaceIOS::OnInitialFetchUserCloudFileComplete

Plugins/Online/IOS/OnlineSubsystemIOS/Source/Private/OnlineUserCloudInterfaceIOS.h, строка 116 · prototype

```
void FOnlineUserCloudInterfaceIOS::OnInitialFetchUserCloudFileComplete(bool bWasSuccessful,const FUniqueNetId & UserId,const FString & FileName)
```

[Разбор связанной реализации](symbols-0539.md#sym-538025)

Комментарий исходника

```
Delegate triggered on the init for each user cloud file read - will overwrite the local files
@param bWasSuccessful did the operation complete successfully
@param UserId user that triggered the operation
@param FileName filename read from cloud
```

<a id="sym-538053"></a>

## FOnlineUserCloudInterfaceIOS::OnWriteUserCloudFileComplete

Plugins/Online/IOS/OnlineSubsystemIOS/Source/Private/OnlineUserCloudInterfaceIOS.h, строка 124 · prototype

```
void FOnlineUserCloudInterfaceIOS::OnWriteUserCloudFileComplete(bool bWasSuccessful,const FUniqueNetId & UserId,const FString & FileName)
```

[Разбор связанной реализации](symbols-0539.md#sym-538024)

Комментарий исходника

```
Delegate triggered for each user cloud file written
@param bWasSuccessful did the operation complete successfully
@param UserId user that triggered the operation
@param FileName filename written to cloud
```

<a id="sym-538054"></a>

## FOnlineUserCloudInterfaceIOS::OnReadUserCloudFileComplete

Plugins/Online/IOS/OnlineSubsystemIOS/Source/Private/OnlineUserCloudInterfaceIOS.h, строка 132 · prototype

```
void FOnlineUserCloudInterfaceIOS::OnReadUserCloudFileComplete(bool bWasSuccessful,const FUniqueNetId & UserId,const FString & FileName)
```

[Разбор связанной реализации](symbols-0539.md#sym-538026)

Комментарий исходника

```
Delegate triggered for each user cloud file read - will overwrite the local files
@param bWasSuccessful did the operation complete successfully
@param UserId user that triggered the operation
@param FileName filename read from cloud
```

<a id="sym-538055"></a>

## FOnlineUserCloudInterfaceIOS::OnDeleteUserCloudFileComplete

Plugins/Online/IOS/OnlineSubsystemIOS/Source/Private/OnlineUserCloudInterfaceIOS.h, строка 140 · prototype

```
void FOnlineUserCloudInterfaceIOS::OnDeleteUserCloudFileComplete(bool bWasSuccessful,const FUniqueNetId & UserId,const FString & FileName)
```

[Разбор связанной реализации](symbols-0539.md#sym-538027)

Комментарий исходника

```
Delegate triggered for each user cloud file deleted
@param bWasSuccessful did the operation complete successfully
@param UserId user that triggered the operation
@param FileName filename deleted from cloud
```

<a id="sym-538056"></a>

## FOnlineUserCloudInterfaceIOS::OnWriteUserCloudFileBegin

Plugins/Online/IOS/OnlineSubsystemIOS/Source/Private/OnlineUserCloudInterfaceIOS.h, строка 146 · prototype

```
bool FOnlineUserCloudInterfaceIOS::OnWriteUserCloudFileBegin(const FString & FileName)
```

[Разбор связанной реализации](symbols-0539.md#sym-538028)

Комментарий исходника

```
Delegate in the iOS file save system
Called in SaveGame
```

<a id="sym-538057"></a>

## FOnlineUserCloudInterfaceIOS::OnReadUserCloudFileBegin

Plugins/Online/IOS/OnlineSubsystemIOS/Source/Private/OnlineUserCloudInterfaceIOS.h, строка 152 · prototype

```
bool FOnlineUserCloudInterfaceIOS::OnReadUserCloudFileBegin(const FString & FileName)
```

[Разбор связанной реализации](symbols-0539.md#sym-538030)

Комментарий исходника

```
Delegate in the iOS file save system
Called in ReadGame
```

<a id="sym-538058"></a>

## FOnlineUserCloudInterfaceIOS::OnDeleteUserCloudFileBegin

Plugins/Online/IOS/OnlineSubsystemIOS/Source/Private/OnlineUserCloudInterfaceIOS.h, строка 158 · prototype

```
void FOnlineUserCloudInterfaceIOS::OnDeleteUserCloudFileBegin(const FString & FileName)
```

[Разбор связанной реализации](symbols-0539.md#sym-538031)

Комментарий исходника

```
Delegate in the iOS file save system
Called in DeleteGame
```

<a id="sym-538059"></a>

## FOnlineUserCloudInterfaceIOS::ShouldFetchRecordFromCloud

Plugins/Online/IOS/OnlineSubsystemIOS/Source/Private/OnlineUserCloudInterfaceIOS.h, строка 163 · prototype

```
bool FOnlineUserCloudInterfaceIOS::ShouldFetchRecordFromCloud(const FString & FileName)
```

[Разбор связанной реализации](symbols-0539.md#sym-538029)

Комментарий исходника

```
Returns true if the record must be fetched from the iCloud
```

<a id="sym-538060"></a>

## FTurnBasedEventListenerIOS

Plugins/Online/IOS/OnlineSubsystemIOS/Source/Private/TurnBasedEventListener.cpp, строка 5 · function

```
@interface FTurnBasedEventListenerIOS()
```

AST · строки 5–8

```
7 Объявляет — FTurnBasedEventDelegate* _owner;
```

<a id="sym-538061"></a>

## FTurnBasedMatchmakerDelegateIOS

Plugins/Online/IOS/OnlineSubsystemIOS/Source/Private/TurnBasedMatchmakerDelegateIOS.cpp, строка 9 · function

```
@interface FTurnBasedMatchmakerDelegateIOS()
```

AST · строки 9–12

```
11 Объявляет — FTurnBasedMatchmakerDelegate* _delegate;
```

<a id="sym-538062"></a>

## DEFINE_LOG_CATEGORY_STATIC

Plugins/Online/IOS/OnlineSubsystemIOS/Source/Private/TurnBasedMatchmakerIOS.cpp, строка 10 · prototype

```
DEFINE_LOG_CATEGORY_STATIC(LogTurnBasedMatchmakerIOS,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-424)

<a id="sym-538063"></a>

## FTurnBasedMatchmakerIOS::FTurnBasedMatchmakerIOS

Plugins/Online/IOS/OnlineSubsystemIOS/Source/Private/TurnBasedMatchmakerIOS.cpp, строка 12 · function

```
FTurnBasedMatchmakerIOS::FTurnBasedMatchmakerIOS(FTurnBasedMatchmakerDelegate & _Delegate)
```

AST · строки 12–17

```
13 Инициализирует — : MatchmakerViewController(nil) , IOSDelegate(nil) , Delegate(&_Delegate)
16 Пустое тело функции.
```

<a id="sym-538064"></a>

## FTurnBasedMatchmakerIOS::~FTurnBasedMatchmakerIOS

Plugins/Online/IOS/OnlineSubsystemIOS/Source/Private/TurnBasedMatchmakerIOS.cpp, строка 19 · function

```
FTurnBasedMatchmakerIOS::~FTurnBasedMatchmakerIOS()
```

AST с фрагментами · строки 19–23

```
21 Фрагмент с неоднозначным синтаксисом — [IOSDelegate release]; [MatchmakerViewController release]
22 Операция — ;
```

<a id="sym-538065"></a>

## FTurnBasedMatchmakerIOS::ShowWithMatchRequest

Plugins/Online/IOS/OnlineSubsystemIOS/Source/Private/TurnBasedMatchmakerIOS.cpp, строка 25 · function

```
void FTurnBasedMatchmakerIOS::ShowWithMatchRequest(const FTurnBasedMatchRequest & Request)
```

AST с фрагментами · строки 25–41

```
27 Записывает в MatchRequest значение Request
29 Обновляет IOSDelegate операцией = [[FTurnBasedMatchmakerDelegateIOS alloc] initWithDelegate:this]; с GKMatchRequest* GKRequest = GetGKMatchRequestFromMPMatchRequest(Request)
32 Операция — MatchmakerViewController
34 Если (MatchmakerViewController)
36   Записывает в MatchmakerViewController.showExistingMatches значение Request.GetShowExistingMatches() ? YES : NO
37   Записывает в MatchmakerViewController.turnBasedMatchmakerDelegate значение IOSDelegate
38   Объявляет — UIViewController* MainViewController = [IOSAppDelegate GetDelegate].IOSController;
39   Фрагмент с неоднозначным синтаксисом — [MainViewController presentViewController:MatchmakerViewController animated:YES completion:nil]
39   Операция — ;
```

<a id="sym-538066"></a>

## FTurnBasedMatchmakerIOS::OnMatchmakerCancelled

Plugins/Online/IOS/OnlineSubsystemIOS/Source/Private/TurnBasedMatchmakerIOS.cpp, строка 43 · function

```
void FTurnBasedMatchmakerIOS::OnMatchmakerCancelled()
```

AST · строки 43–52

```
45 Вызывает UE_LOGF(LogTurnBasedMatchmakerIOS, Log, "Matchmaker cancelled")
47 Если (Delegate)
49   Вызывает Delegate->OnMatchmakerCancelled()
51 Вызывает DismissMatchmaker()
```

<a id="sym-538067"></a>

## FTurnBasedMatchmakerIOS::OnMatchmakerFailed

Plugins/Online/IOS/OnlineSubsystemIOS/Source/Private/TurnBasedMatchmakerIOS.cpp, строка 54 · function

```
void FTurnBasedMatchmakerIOS::OnMatchmakerFailed()
```

AST · строки 54–63

```
56 Вызывает UE_LOGF(LogTurnBasedMatchmakerIOS, Log, "Matchmaker failed")
58 Если (Delegate)
60   Вызывает Delegate->OnMatchmakerFailed()
62 Вызывает DismissMatchmaker()
```

<a id="sym-538068"></a>

## FTurnBasedMatchmakerIOS::OnMatchFound

Plugins/Online/IOS/OnlineSubsystemIOS/Source/Private/TurnBasedMatchmakerIOS.cpp, строка 65 · function

```
void FTurnBasedMatchmakerIOS::OnMatchFound(FTurnBasedMatchRef Match)
```

AST · строки 65–76

```
67 Вызывает UE_LOGF(LogTurnBasedMatchmakerIOS, Log, "Match found")
70 Если (Delegate)
72   Вызывает Delegate->OnMatchFound(Match)
75 Вызывает DismissMatchmaker()
```

<a id="sym-538069"></a>

## FTurnBasedMatchmakerIOS::DismissMatchmaker

Plugins/Online/IOS/OnlineSubsystemIOS/Source/Private/TurnBasedMatchmakerIOS.cpp, строка 78 · function

```
void FTurnBasedMatchmakerIOS::DismissMatchmaker()
```

AST с фрагментами · строки 78–92

```
80 Если (!MatchmakerViewController)
82   Вызывает UE_LOGF(LogTurnBasedMatchmakerIOS, Warning, "No matchmaker was active")
83   Завершает вызов без значения
86 Фрагмент с неоднозначным синтаксисом — [IOSDelegate release]
86 Операция — ;
87 Записывает в IOSDelegate значение nil
89 Фрагмент с неоднозначным синтаксисом — [MatchmakerViewController dismissViewControllerAnimated:YES completion:nil]; [MatchmakerViewController release]
90 Операция — ;
91 Записывает в MatchmakerViewController значение nil
```

<a id="sym-538070"></a>

## FTurnBasedMatchmakerIOS::GetGKMatchRequestFromMPMatchRequest

Plugins/Online/IOS/OnlineSubsystemIOS/Source/Private/TurnBasedMatchmakerIOS.cpp, строка 94 · function

```
GKMatchRequest * FTurnBasedMatchmakerIOS::GetGKMatchRequestFromMPMatchRequest(const FTurnBasedMatchRequest & Request) const
```

AST с фрагментами · строки 94–104

```
96 Объявляет — GKMatchRequest* NewMatchRequest = [[GKMatchRequest alloc] init]; NewMatchRequest.maxPlayers = Request.GetMaxNumberOfPlayers();
99 Записывает в NewMatchRequest.minPlayers значение Request.GetMinNumberOfPlayers()
100 Записывает в NewMatchRequest.defaultNumberOfPlayers значение Request.GetMinNumberOfPlayers()
101 Записывает в NewMatchRequest.playerGroup значение Request.GetPlayerGroup()
103 Возвращает [NewMatchRequest autorelease]
```

<a id="sym-538071"></a>

## FTurnBasedMatchmakerIOS::FTurnBasedMatchmakerIOS

Plugins/Online/IOS/OnlineSubsystemIOS/Source/Private/TurnBasedMatchmakerIOS.h, строка 14 · prototype

```
FTurnBasedMatchmakerIOS::FTurnBasedMatchmakerIOS(FTurnBasedMatchmakerDelegate & _Delegate)
```

[Разбор связанной реализации](symbols-0539.md#sym-538063)

<a id="sym-538072"></a>

## FTurnBasedMatchmakerIOS::~FTurnBasedMatchmakerIOS

Plugins/Online/IOS/OnlineSubsystemIOS/Source/Private/TurnBasedMatchmakerIOS.h, строка 15 · prototype

```
FTurnBasedMatchmakerIOS::~FTurnBasedMatchmakerIOS()
```

[Разбор связанной реализации](symbols-0539.md#sym-538064)

<a id="sym-538073"></a>

## FTurnBasedMatchmakerIOS::ShowWithMatchRequest

Plugins/Online/IOS/OnlineSubsystemIOS/Source/Private/TurnBasedMatchmakerIOS.h, строка 17 · prototype

```
void FTurnBasedMatchmakerIOS::ShowWithMatchRequest(const FTurnBasedMatchRequest & Request)
```

[Разбор связанной реализации](symbols-0539.md#sym-538065)

<a id="sym-538074"></a>

## FTurnBasedMatchmakerIOS::OnMatchmakerCancelled

Plugins/Online/IOS/OnlineSubsystemIOS/Source/Private/TurnBasedMatchmakerIOS.h, строка 19 · prototype

```
void FTurnBasedMatchmakerIOS::OnMatchmakerCancelled()
```

[Разбор связанной реализации](symbols-0539.md#sym-538066)

<a id="sym-538075"></a>

## FTurnBasedMatchmakerIOS::OnMatchmakerFailed

Plugins/Online/IOS/OnlineSubsystemIOS/Source/Private/TurnBasedMatchmakerIOS.h, строка 20 · prototype

```
void FTurnBasedMatchmakerIOS::OnMatchmakerFailed()
```

[Разбор связанной реализации](symbols-0539.md#sym-538067)

<a id="sym-538076"></a>

## FTurnBasedMatchmakerIOS::OnMatchFound

Plugins/Online/IOS/OnlineSubsystemIOS/Source/Private/TurnBasedMatchmakerIOS.h, строка 21 · prototype

```
void FTurnBasedMatchmakerIOS::OnMatchFound(FTurnBasedMatchRef Match)
```

[Разбор связанной реализации](symbols-0539.md#sym-538068)

<a id="sym-538077"></a>

## FTurnBasedMatchmakerIOS::GetGKMatchRequestFromMPMatchRequest

Plugins/Online/IOS/OnlineSubsystemIOS/Source/Private/TurnBasedMatchmakerIOS.h, строка 24 · prototype

```
GKMatchRequest * FTurnBasedMatchmakerIOS::GetGKMatchRequestFromMPMatchRequest(const FTurnBasedMatchRequest & Request) const
```

[Разбор связанной реализации](symbols-0539.md#sym-538070)

<a id="sym-538078"></a>

## FTurnBasedMatchmakerIOS::DismissMatchmaker

Plugins/Online/IOS/OnlineSubsystemIOS/Source/Private/TurnBasedMatchmakerIOS.h, строка 25 · prototype

```
void FTurnBasedMatchmakerIOS::DismissMatchmaker()
```

[Разбор связанной реализации](symbols-0539.md#sym-538069)

<a id="sym-538079"></a>

## FOnlinePurchaseIOS::IsAllowedToPurchase

Plugins/Online/IOS/OnlineSubsystemIOS/Source/Public/OnlinePurchaseIOS.h, строка 28 · prototype

```
bool FOnlinePurchaseIOS::IsAllowedToPurchase(const FUniqueNetId & UserId)
```

[Разбор связанной реализации](symbols-0538.md#sym-537709)

<a id="sym-538080"></a>

## FOnlinePurchaseIOS::IsAllowedToPurchase

Plugins/Online/IOS/OnlineSubsystemIOS/Source/Public/OnlinePurchaseIOS.h, строка 29 · prototype

```
bool FOnlinePurchaseIOS::IsAllowedToPurchase(const FUniqueNetId & UserId,FOnlineError & Error)
```

[Разбор связанной реализации](symbols-0538.md#sym-537710)

<a id="sym-538081"></a>

## FOnlinePurchaseIOS::Checkout

Plugins/Online/IOS/OnlineSubsystemIOS/Source/Public/OnlinePurchaseIOS.h, строка 30 · prototype

```
void FOnlinePurchaseIOS::Checkout(const FUniqueNetId & UserId,const FPurchaseCheckoutRequest & CheckoutRequest,const FOnPurchaseCheckoutComplete & Delegate)
```

[Разбор связанной реализации](symbols-0538.md#sym-537711)

<a id="sym-538082"></a>

## FOnlinePurchaseIOS::Checkout

Plugins/Online/IOS/OnlineSubsystemIOS/Source/Public/OnlinePurchaseIOS.h, строка 31 · prototype

```
void FOnlinePurchaseIOS::Checkout(const FUniqueNetId & UserId,const FPurchaseCheckoutRequest & CheckoutRequest,const FOnPurchaseReceiptlessCheckoutComplete & Delegate)
```

[Разбор связанной реализации](symbols-0538.md#sym-537715)

<a id="sym-538083"></a>

## FOnlinePurchaseIOS::FinalizePurchase

Plugins/Online/IOS/OnlineSubsystemIOS/Source/Public/OnlinePurchaseIOS.h, строка 32 · prototype

```
void FOnlinePurchaseIOS::FinalizePurchase(const FUniqueNetId & UserId,const FString & ReceiptId)
```

[Разбор связанной реализации](symbols-0538.md#sym-537716)

<a id="sym-538084"></a>

## FOnlinePurchaseIOS::RedeemCode

Plugins/Online/IOS/OnlineSubsystemIOS/Source/Public/OnlinePurchaseIOS.h, строка 33 · prototype

```
void FOnlinePurchaseIOS::RedeemCode(const FUniqueNetId & UserId,const FRedeemCodeRequest & RedeemCodeRequest,const FOnPurchaseRedeemCodeComplete & Delegate)
```

[Разбор связанной реализации](symbols-0538.md#sym-537718)

<a id="sym-538085"></a>

## FOnlinePurchaseIOS::QueryReceipts

Plugins/Online/IOS/OnlineSubsystemIOS/Source/Public/OnlinePurchaseIOS.h, строка 34 · prototype

```
void FOnlinePurchaseIOS::QueryReceipts(const FUniqueNetId & UserId,bool bRestoreReceipts,const FOnQueryReceiptsComplete & Delegate)
```

[Разбор связанной реализации](symbols-0538.md#sym-537719)

<a id="sym-538086"></a>

## FOnlinePurchaseIOS::GetReceipts

Plugins/Online/IOS/OnlineSubsystemIOS/Source/Public/OnlinePurchaseIOS.h, строка 35 · prototype

```
void FOnlinePurchaseIOS::GetReceipts(const FUniqueNetId & UserId,TArray<FPurchaseReceipt> & OutReceipts) const
```

[Разбор связанной реализации](symbols-0538.md#sym-537721)

<a id="sym-538087"></a>

## FOnlinePurchaseIOS::FinalizeReceiptValidationInfo

Plugins/Online/IOS/OnlineSubsystemIOS/Source/Public/OnlinePurchaseIOS.h, строка 36 · prototype

```
void FOnlinePurchaseIOS::FinalizeReceiptValidationInfo(const FUniqueNetId & UserId,FString & InReceiptValidationInfo,const FOnFinalizeReceiptValidationInfoComplete & Delegate)
```

[Разбор связанной реализации](symbols-0538.md#sym-537730)

<a id="sym-538088"></a>

## FOnlinePurchaseIOS::RequestExternalPurchaseToken

Plugins/Online/IOS/OnlineSubsystemIOS/Source/Public/OnlinePurchaseIOS.h, строка 39 · prototype

```
void FOnlinePurchaseIOS::RequestExternalPurchaseToken(const FOnRequestExternalPurchaseTokenComplete & Delegate) const
```

[Разбор связанной реализации](symbols-0538.md#sym-537734)

<a id="sym-538089"></a>

## FOnlinePurchaseIOS::FOnlinePurchaseIOS

Plugins/Online/IOS/OnlineSubsystemIOS/Source/Public/OnlinePurchaseIOS.h, строка 50 · prototype

```
FOnlinePurchaseIOS::FOnlinePurchaseIOS(class FOnlineSubsystemIOS * InSubsystem)
```

Комментарий исходника

```
Constructor

@param InSubsystem IOS subsystem being used
```

<a id="sym-538090"></a>

## FOnlinePurchaseIOS::~FOnlinePurchaseIOS

Plugins/Online/IOS/OnlineSubsystemIOS/Source/Public/OnlinePurchaseIOS.h, строка 55 · prototype

```
FOnlinePurchaseIOS::~FOnlinePurchaseIOS()
```

[Разбор связанной реализации](symbols-0538.md#sym-537704)

Комментарий исходника

```
Destructor
```

<a id="sym-538091"></a>

## FOnlinePurchaseIOS::DumpAppReceipt

Plugins/Online/IOS/OnlineSubsystemIOS/Source/Public/OnlinePurchaseIOS.h, строка 60 · prototype

```
void FOnlinePurchaseIOS::DumpAppReceipt()
```

[Разбор связанной реализации](symbols-0538.md#sym-537705)

Комментарий исходника

```
Log App Receipt content
```

<a id="sym-538092"></a>

## FOnlinePurchaseIOS::GetAppReceipt

Plugins/Online/IOS/OnlineSubsystemIOS/Source/Public/OnlinePurchaseIOS.h, строка 65 · prototype

```
void FOnlinePurchaseIOS::GetAppReceipt(TFunction<void (const FString &)> OnComplete)
```

[Разбор связанной реализации](symbols-0538.md#sym-537706)

Комментарий исходника

```
Asynchronously retrieves the App Store receipt data
```

<a id="sym-538093"></a>

## FOnlinePurchaseIOS::OnUpdatedTransactions

Plugins/Online/IOS/OnlineSubsystemIOS/Source/Public/OnlinePurchaseIOS.h, строка 70 · prototype

```
void FOnlinePurchaseIOS::OnUpdatedTransactions(const TArray<FOnlinePurchaseTransactionIOS> & Transactions)
```

[Разбор связанной реализации](symbols-0538.md#sym-537722)

Комментарий исходника

```
Method used internally by FStoreKitPurchaseProxy to handle a known transactions. Not meant to be called by user code
```

<a id="sym-538094"></a>

## FOnlinePurchaseIOS::OnRemovedTransactions

Plugins/Online/IOS/OnlineSubsystemIOS/Source/Public/OnlinePurchaseIOS.h, строка 75 · prototype

```
void FOnlinePurchaseIOS::OnRemovedTransactions(const TArray<FOnlinePurchaseTransactionIOS> & Transactions)
```

[Разбор связанной реализации](symbols-0538.md#sym-537724)

Комментарий исходника

```
Method used internally by FStoreKitPurchaseProxy to handle finalized transactions. Not meant to be called by user code
```

<a id="sym-538095"></a>

## FOnlinePurchaseIOS::OnQueryReceiptsComplete

Plugins/Online/IOS/OnlineSubsystemIOS/Source/Public/OnlinePurchaseIOS.h, строка 80 · prototype

```
void FOnlinePurchaseIOS::OnQueryReceiptsComplete(bool bSuccess,const TSharedPtr<TArray<FOnlinePurchaseTransactionIOS>> & Transactions)
```

[Разбор связанной реализации](symbols-0538.md#sym-537728)

Комментарий исходника

```
Method used internally by FStoreKitPurchaseProxy to notify that transactions were restored. Not meant to be called by user code
```

<a id="sym-538096"></a>

## FOnlinePurchaseIOS::FKnownTransaction::FKnownTransaction

Plugins/Online/IOS/OnlineSubsystemIOS/Source/Public/OnlinePurchaseIOS.h, строка 85 · function

```
FOnlinePurchaseIOS::FKnownTransaction::FKnownTransaction(TSharedRef<FPurchaseReceipt> InReceipt,SKPaymentTransaction * InTransaction)
```

AST · строки 85–89

```
86 Инициализирует — : Receipt(InReceipt) , PaymentTransaction(InTransaction)
88 Пустое тело функции.
```

<a id="sym-538097"></a>

## FOnlinePurchaseIOS::AddReceiptToCache

Plugins/Online/IOS/OnlineSubsystemIOS/Source/Public/OnlinePurchaseIOS.h, строка 98 · prototype

```
void FOnlinePurchaseIOS::AddReceiptToCache(TArray<FKnownTransaction> & Cache,const TSharedRef<FPurchaseReceipt> & Receipt,const FOnlinePurchaseTransactionIOS & Transaction)
```

[Разбор связанной реализации](symbols-0538.md#sym-537726)

Комментарий исходника

```
Add receipt information for transaction data to intermediate cache avoiding duplicates and return stored receipt
```

<a id="sym-538098"></a>

## FOnlinePurchaseIOS::GenerateFailReceipt

Plugins/Online/IOS/OnlineSubsystemIOS/Source/Public/OnlinePurchaseIOS.h, строка 103 · prototype

```
TSharedRef<FPurchaseReceipt> FOnlinePurchaseIOS::GenerateFailReceipt(const FPurchaseCheckoutRequest & CheckoutRequest)
```

[Разбор связанной реализации](symbols-0538.md#sym-537731)

Комментарий исходника

```
Generate a receipt for a failed purchase
```

<a id="sym-538099"></a>

## FOnlinePurchaseIOS::GenerateOfflineReceipt

Plugins/Online/IOS/OnlineSubsystemIOS/Source/Public/OnlinePurchaseIOS.h, строка 108 · prototype

```
TSharedRef<FPurchaseReceipt> FOnlinePurchaseIOS::GenerateOfflineReceipt(const FOnlinePurchaseTransactionIOS & Transaction)
```

[Разбор связанной реализации](symbols-0538.md#sym-537732)

Комментарий исходника

```
Generate a receipt for a successful purchase which was received offline
```

<a id="sym-538100"></a>

## FOnlinePurchaseIOS::GenerateReceipt

Plugins/Online/IOS/OnlineSubsystemIOS/Source/Public/OnlinePurchaseIOS.h, строка 113 · prototype

```
TSharedRef<FPurchaseReceipt> FOnlinePurchaseIOS::GenerateReceipt(const FPurchaseCheckoutRequest & CheckoutRequest,const FOnlinePurchaseTransactionIOS & Transaction)
```

[Разбор связанной реализации](symbols-0538.md#sym-537733)

Комментарий исходника

```
Generate a final receipt for the purchase currently in progress
```

<a id="sym-538101"></a>

## FOnlineStoreIOS::QueryCategories

Plugins/Online/IOS/OnlineSubsystemIOS/Source/Public/OnlineStoreIOS.h, строка 27 · prototype

```
void FOnlineStoreIOS::QueryCategories(const FUniqueNetId & UserId,const FOnQueryOnlineStoreCategoriesComplete & Delegate)
```

[Разбор связанной реализации](symbols-0538.md#sym-537856)

<a id="sym-538102"></a>

## FOnlineStoreIOS::GetCategories

Plugins/Online/IOS/OnlineSubsystemIOS/Source/Public/OnlineStoreIOS.h, строка 28 · prototype

```
void FOnlineStoreIOS::GetCategories(TArray<FOnlineStoreCategory> & OutCategories) const
```

[Разбор связанной реализации](symbols-0538.md#sym-537857)

<a id="sym-538103"></a>

## FOnlineStoreIOS::QueryOffersByFilter

Plugins/Online/IOS/OnlineSubsystemIOS/Source/Public/OnlineStoreIOS.h, строка 29 · prototype

```
void FOnlineStoreIOS::QueryOffersByFilter(const FUniqueNetId & UserId,const FOnlineStoreFilter & Filter,const FOnQueryOnlineStoreOffersComplete & Delegate)
```

[Разбор связанной реализации](symbols-0538.md#sym-537858)

<a id="sym-538104"></a>

## FOnlineStoreIOS::QueryOffersById

Plugins/Online/IOS/OnlineSubsystemIOS/Source/Public/OnlineStoreIOS.h, строка 30 · prototype

```
void FOnlineStoreIOS::QueryOffersById(const FUniqueNetId & UserId,const TArray<FUniqueOfferId> & OfferIds,const FOnQueryOnlineStoreOffersComplete & Delegate)
```

[Разбор связанной реализации](symbols-0538.md#sym-537860)

<a id="sym-538105"></a>

## FOnlineStoreIOS::GetOffers

Plugins/Online/IOS/OnlineSubsystemIOS/Source/Public/OnlineStoreIOS.h, строка 31 · prototype

```
void FOnlineStoreIOS::GetOffers(TArray<FOnlineStoreOfferRef> & OutOffers) const
```

[Разбор связанной реализации](symbols-0538.md#sym-537864)

<a id="sym-538106"></a>

## FOnlineStoreIOS::GetOffer

Plugins/Online/IOS/OnlineSubsystemIOS/Source/Public/OnlineStoreIOS.h, строка 32 · prototype

```
TSharedPtr<FOnlineStoreOffer> FOnlineStoreIOS::GetOffer(const FUniqueOfferId & OfferId) const
```

[Разбор связанной реализации](symbols-0538.md#sym-537865)

<a id="sym-538107"></a>

## FOnlineStoreIOS::GetStoreCountry

Plugins/Online/IOS/OnlineSubsystemIOS/Source/Public/OnlineStoreIOS.h, строка 33 · prototype

```
FString FOnlineStoreIOS::GetStoreCountry() const
```

[Разбор связанной реализации](symbols-0538.md#sym-537868)

<a id="sym-538108"></a>

## FOnlineStoreIOS::FOnlineStoreIOS

Plugins/Online/IOS/OnlineSubsystemIOS/Source/Public/OnlineStoreIOS.h, строка 42 · prototype

```
FOnlineStoreIOS::FOnlineStoreIOS(class FOnlineSubsystemIOS * InSubsystem)
```

Комментарий исходника

```
Constructor

@param InSubsystem Online subsystem being used
```

<a id="sym-538109"></a>

## FOnlineStoreIOS::~FOnlineStoreIOS

Plugins/Online/IOS/OnlineSubsystemIOS/Source/Public/OnlineStoreIOS.h, строка 47 · prototype

```
FOnlineStoreIOS::~FOnlineStoreIOS()
```

[Разбор связанной реализации](symbols-0538.md#sym-537855)

Комментарий исходника

```
Destructor
```

<a id="sym-538110"></a>

## FOnlineStoreIOS::GetSKProductByOfferId

Plugins/Online/IOS/OnlineSubsystemIOS/Source/Public/OnlineStoreIOS.h, строка 55 · prototype

```
SKProduct * FOnlineStoreIOS::GetSKProductByOfferId(const FUniqueOfferId & OfferId)
```

[Разбор связанной реализации](symbols-0538.md#sym-537866)

Комментарий исходника

```
Get the production information for a given offer id
Must have previously been retrieved by QueryOffers*

@return the SKProduct previously queried for product information
```

<a id="sym-538111"></a>

## FOnlineStoreIOS::OnProductsRequestResponse

Plugins/Online/IOS/OnlineSubsystemIOS/Source/Public/OnlineStoreIOS.h, строка 60 · prototype

```
void FOnlineStoreIOS::OnProductsRequestResponse(SKProductsResponse * Response,const FOnQueryOnlineStoreOffersComplete & CompletionDelegate)
```

[Разбор связанной реализации](symbols-0538.md#sym-537862)

Комментарий исходника

```
Method used internally by FOnlineSubsystemIOS to notify that QueryOffers request finished. Not meant to be called by user code
```

<a id="sym-538112"></a>

## FOnlineStoreIOS::QueryStoreCountry

Plugins/Online/IOS/OnlineSubsystemIOS/Source/Public/OnlineStoreIOS.h, строка 65 · prototype

```
void FOnlineStoreIOS::QueryStoreCountry()
```

[Разбор связанной реализации](symbols-0538.md#sym-537867)

Комментарий исходника

```
Starts an async request to get the store kit country
```

<a id="sym-538113"></a>

## FOnlineStoreIOS::FOnlineStoreOfferIOS::FOnlineStoreOfferIOS

Plugins/Online/IOS/OnlineSubsystemIOS/Source/Public/OnlineStoreIOS.h, строка 75 · function

```
FOnlineStoreIOS::FOnlineStoreOfferIOS::FOnlineStoreOfferIOS()
```

AST · строки 75–78

```
76 Инициализирует — : FOnlineStoreOfferIOS(nil, nullptr)
77 Пустое тело функции.
```

<a id="sym-538114"></a>

## FOnlineStoreIOS::FOnlineStoreOfferIOS::FOnlineStoreOfferIOS

Plugins/Online/IOS/OnlineSubsystemIOS/Source/Public/OnlineStoreIOS.h, строка 80 · function

```
FOnlineStoreIOS::FOnlineStoreOfferIOS::FOnlineStoreOfferIOS(SKProduct * InProduct,TSharedPtr<FOnlineStoreOffer> && InOffer)
```

AST · строки 80–84

```
82 Записывает в Product значение InProduct
83 Записывает в Offer значение MoveTemp(InOffer)
```

<a id="sym-538115"></a>

## FOnlineStoreIOS::FOnlineStoreOfferIOS::IsValid

Plugins/Online/IOS/OnlineSubsystemIOS/Source/Public/OnlineStoreIOS.h, строка 87 · function

```
bool FOnlineStoreIOS::FOnlineStoreOfferIOS::IsValid() const
```

AST · строки 87–90

```
89 Возвращает Product != nil && Offer.IsValid()
```

<a id="sym-538116"></a>

## FOnlineStoreIOS::AddOffer

Plugins/Online/IOS/OnlineSubsystemIOS/Source/Public/OnlineStoreIOS.h, строка 98 · prototype

```
void FOnlineStoreIOS::AddOffer(const FOnlineStoreOfferIOS & NewOffer)
```

[Разбор связанной реализации](symbols-0538.md#sym-537863)

<a id="sym-538117"></a>

## FOnlineStoreIOS::OffersNotAllowedInLocale

Plugins/Online/IOS/OnlineSubsystemIOS/Source/Public/OnlineStoreIOS.h, строка 100 · prototype

```
bool FOnlineStoreIOS::OffersNotAllowedInLocale(const FString & Locale)
```

[Разбор связанной реализации](symbols-0538.md#sym-537859)

<a id="sym-538118"></a>

## FOnlineSubsystemIOS::~FOnlineSubsystemIOS

Plugins/Online/IOS/OnlineSubsystemIOS/Source/Public/OnlineSubsystemIOS.h, строка 34 · prototype

```
FOnlineSubsystemIOS::~FOnlineSubsystemIOS()
```

Явное объявление · строки 34–34

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-538119"></a>

## FOnlineSubsystemIOS::GetSessionInterface

Plugins/Online/IOS/OnlineSubsystemIOS/Source/Public/OnlineSubsystemIOS.h, строка 37 · prototype

```
IOnlineSessionPtr FOnlineSubsystemIOS::GetSessionInterface() const
```

[Разбор связанной реализации](symbols-0538.md#sym-537871)

Комментарий исходника

```
~ Begin IOnlineSubsystem Interface
```

<a id="sym-538120"></a>

## FOnlineSubsystemIOS::GetFriendsInterface

Plugins/Online/IOS/OnlineSubsystemIOS/Source/Public/OnlineSubsystemIOS.h, строка 38 · prototype

```
IOnlineFriendsPtr FOnlineSubsystemIOS::GetFriendsInterface() const
```

[Разбор связанной реализации](symbols-0538.md#sym-537872)

<a id="sym-538121"></a>

## FOnlineSubsystemIOS::GetPartyInterface

Plugins/Online/IOS/OnlineSubsystemIOS/Source/Public/OnlineSubsystemIOS.h, строка 39 · prototype

```
IOnlinePartyPtr FOnlineSubsystemIOS::GetPartyInterface() const
```

[Разбор связанной реализации](symbols-0538.md#sym-537873)

<a id="sym-538122"></a>

## FOnlineSubsystemIOS::GetGroupsInterface

Plugins/Online/IOS/OnlineSubsystemIOS/Source/Public/OnlineSubsystemIOS.h, строка 40 · prototype

```
IOnlineGroupsPtr FOnlineSubsystemIOS::GetGroupsInterface() const
```

[Разбор связанной реализации](symbols-0538.md#sym-537874)

<a id="sym-538123"></a>

## FOnlineSubsystemIOS::GetSharedCloudInterface

Plugins/Online/IOS/OnlineSubsystemIOS/Source/Public/OnlineSubsystemIOS.h, строка 41 · prototype

```
IOnlineSharedCloudPtr FOnlineSubsystemIOS::GetSharedCloudInterface() const
```

[Разбор связанной реализации](symbols-0538.md#sym-537875)

<a id="sym-538124"></a>

## FOnlineSubsystemIOS::GetUserCloudInterface

Plugins/Online/IOS/OnlineSubsystemIOS/Source/Public/OnlineSubsystemIOS.h, строка 42 · prototype

```
IOnlineUserCloudPtr FOnlineSubsystemIOS::GetUserCloudInterface() const
```

[Разбор связанной реализации](symbols-0538.md#sym-537876)

<a id="sym-538125"></a>

## FOnlineSubsystemIOS::GetLeaderboardsInterface

Plugins/Online/IOS/OnlineSubsystemIOS/Source/Public/OnlineSubsystemIOS.h, строка 43 · prototype

```
IOnlineLeaderboardsPtr FOnlineSubsystemIOS::GetLeaderboardsInterface() const
```

[Разбор связанной реализации](symbols-0538.md#sym-537877)

<a id="sym-538126"></a>

## FOnlineSubsystemIOS::GetVoiceInterface

Plugins/Online/IOS/OnlineSubsystemIOS/Source/Public/OnlineSubsystemIOS.h, строка 44 · prototype

```
IOnlineVoicePtr FOnlineSubsystemIOS::GetVoiceInterface() const
```

[Разбор связанной реализации](symbols-0538.md#sym-537878)

<a id="sym-538127"></a>

## FOnlineSubsystemIOS::GetExternalUIInterface

Plugins/Online/IOS/OnlineSubsystemIOS/Source/Public/OnlineSubsystemIOS.h, строка 45 · prototype

```
IOnlineExternalUIPtr FOnlineSubsystemIOS::GetExternalUIInterface() const
```

[Разбор связанной реализации](symbols-0538.md#sym-537879)

<a id="sym-538128"></a>

## FOnlineSubsystemIOS::GetTimeInterface

Plugins/Online/IOS/OnlineSubsystemIOS/Source/Public/OnlineSubsystemIOS.h, строка 46 · prototype

```
IOnlineTimePtr FOnlineSubsystemIOS::GetTimeInterface() const
```

[Разбор связанной реализации](symbols-0538.md#sym-537880)

<a id="sym-538129"></a>

## FOnlineSubsystemIOS::GetIdentityInterface

Plugins/Online/IOS/OnlineSubsystemIOS/Source/Public/OnlineSubsystemIOS.h, строка 47 · prototype

```
IOnlineIdentityPtr FOnlineSubsystemIOS::GetIdentityInterface() const
```

[Разбор связанной реализации](symbols-0538.md#sym-537881)

<a id="sym-538130"></a>

## FOnlineSubsystemIOS::GetTitleFileInterface

Plugins/Online/IOS/OnlineSubsystemIOS/Source/Public/OnlineSubsystemIOS.h, строка 48 · prototype

```
IOnlineTitleFilePtr FOnlineSubsystemIOS::GetTitleFileInterface() const
```

[Разбор связанной реализации](symbols-0538.md#sym-537882)

<a id="sym-538131"></a>

## FOnlineSubsystemIOS::GetEntitlementsInterface

Plugins/Online/IOS/OnlineSubsystemIOS/Source/Public/OnlineSubsystemIOS.h, строка 49 · prototype

```
IOnlineEntitlementsPtr FOnlineSubsystemIOS::GetEntitlementsInterface() const
```

[Разбор связанной реализации](symbols-0538.md#sym-537883)

<a id="sym-538132"></a>

## FOnlineSubsystemIOS::GetStoreV2Interface

Plugins/Online/IOS/OnlineSubsystemIOS/Source/Public/OnlineSubsystemIOS.h, строка 50 · prototype

```
IOnlineStoreV2Ptr FOnlineSubsystemIOS::GetStoreV2Interface() const
```

[Разбор связанной реализации](symbols-0538.md#sym-537884)

<a id="sym-538133"></a>

## FOnlineSubsystemIOS::GetPurchaseInterface

Plugins/Online/IOS/OnlineSubsystemIOS/Source/Public/OnlineSubsystemIOS.h, строка 51 · prototype

```
IOnlinePurchasePtr FOnlineSubsystemIOS::GetPurchaseInterface() const
```

[Разбор связанной реализации](symbols-0538.md#sym-537885)

<a id="sym-538134"></a>

## FOnlineSubsystemIOS::GetEventsInterface

Plugins/Online/IOS/OnlineSubsystemIOS/Source/Public/OnlineSubsystemIOS.h, строка 52 · prototype

```
IOnlineEventsPtr FOnlineSubsystemIOS::GetEventsInterface() const
```

[Разбор связанной реализации](symbols-0538.md#sym-537886)

<a id="sym-538135"></a>

## FOnlineSubsystemIOS::GetAchievementsInterface

Plugins/Online/IOS/OnlineSubsystemIOS/Source/Public/OnlineSubsystemIOS.h, строка 53 · prototype

```
IOnlineAchievementsPtr FOnlineSubsystemIOS::GetAchievementsInterface() const
```

[Разбор связанной реализации](symbols-0538.md#sym-537887)

<a id="sym-538136"></a>

## FOnlineSubsystemIOS::GetSharingInterface

Plugins/Online/IOS/OnlineSubsystemIOS/Source/Public/OnlineSubsystemIOS.h, строка 54 · prototype

```
IOnlineSharingPtr FOnlineSubsystemIOS::GetSharingInterface() const
```

[Разбор связанной реализации](symbols-0538.md#sym-537888)

<a id="sym-538137"></a>

## FOnlineSubsystemIOS::GetUserInterface

Plugins/Online/IOS/OnlineSubsystemIOS/Source/Public/OnlineSubsystemIOS.h, строка 55 · prototype

```
IOnlineUserPtr FOnlineSubsystemIOS::GetUserInterface() const
```

[Разбор связанной реализации](symbols-0538.md#sym-537889)

<a id="sym-538138"></a>

## FOnlineSubsystemIOS::GetMessageInterface

Plugins/Online/IOS/OnlineSubsystemIOS/Source/Public/OnlineSubsystemIOS.h, строка 56 · prototype

```
IOnlineMessagePtr FOnlineSubsystemIOS::GetMessageInterface() const
```

[Разбор связанной реализации](symbols-0538.md#sym-537890)

<a id="sym-538139"></a>

## FOnlineSubsystemIOS::GetPresenceInterface

Plugins/Online/IOS/OnlineSubsystemIOS/Source/Public/OnlineSubsystemIOS.h, строка 57 · prototype

```
IOnlinePresencePtr FOnlineSubsystemIOS::GetPresenceInterface() const
```

[Разбор связанной реализации](symbols-0538.md#sym-537891)

<a id="sym-538140"></a>

## FOnlineSubsystemIOS::GetChatInterface

Plugins/Online/IOS/OnlineSubsystemIOS/Source/Public/OnlineSubsystemIOS.h, строка 58 · prototype

```
IOnlineChatPtr FOnlineSubsystemIOS::GetChatInterface() const
```

[Разбор связанной реализации](symbols-0538.md#sym-537892)

<a id="sym-538141"></a>

## FOnlineSubsystemIOS::GetStatsInterface

Plugins/Online/IOS/OnlineSubsystemIOS/Source/Public/OnlineSubsystemIOS.h, строка 59 · prototype

```
IOnlineStatsPtr FOnlineSubsystemIOS::GetStatsInterface() const
```

[Разбор связанной реализации](symbols-0538.md#sym-537893)

<a id="sym-538142"></a>

## FOnlineSubsystemIOS::GetTurnBasedInterface

Plugins/Online/IOS/OnlineSubsystemIOS/Source/Public/OnlineSubsystemIOS.h, строка 60 · prototype

```
IOnlineTurnBasedPtr FOnlineSubsystemIOS::GetTurnBasedInterface() const
```

[Разбор связанной реализации](symbols-0538.md#sym-537894)

<a id="sym-538143"></a>

## FOnlineSubsystemIOS::GetTournamentInterface

Plugins/Online/IOS/OnlineSubsystemIOS/Source/Public/OnlineSubsystemIOS.h, строка 61 · prototype

```
IOnlineTournamentPtr FOnlineSubsystemIOS::GetTournamentInterface() const
```

[Разбор связанной реализации](symbols-0538.md#sym-537895)

<a id="sym-538144"></a>

## FOnlineSubsystemIOS::Init

Plugins/Online/IOS/OnlineSubsystemIOS/Source/Public/OnlineSubsystemIOS.h, строка 62 · prototype

```
bool FOnlineSubsystemIOS::Init()
```

[Разбор связанной реализации](symbols-0538.md#sym-537896)

<a id="sym-538145"></a>

## FOnlineSubsystemIOS::Shutdown

Plugins/Online/IOS/OnlineSubsystemIOS/Source/Public/OnlineSubsystemIOS.h, строка 63 · prototype

```
bool FOnlineSubsystemIOS::Shutdown()
```

[Разбор связанной реализации](symbols-0538.md#sym-537902)

<a id="sym-538146"></a>

## FOnlineSubsystemIOS::GetAppId

Plugins/Online/IOS/OnlineSubsystemIOS/Source/Public/OnlineSubsystemIOS.h, строка 64 · prototype

```
FString FOnlineSubsystemIOS::GetAppId() const
```

[Разбор связанной реализации](symbols-0538.md#sym-537903)

<a id="sym-538147"></a>

## FOnlineSubsystemIOS::Exec

Plugins/Online/IOS/OnlineSubsystemIOS/Source/Public/OnlineSubsystemIOS.h, строка 65 · prototype

```
bool FOnlineSubsystemIOS::Exec(class UWorld * InWorld,const TCHAR * Cmd,FOutputDevice & Ar)
```

[Разбор связанной реализации](symbols-0538.md#sym-537904)

<a id="sym-538148"></a>

## FOnlineSubsystemIOS::Tick

Plugins/Online/IOS/OnlineSubsystemIOS/Source/Public/OnlineSubsystemIOS.h, строка 66 · prototype

```
bool FOnlineSubsystemIOS::Tick(float DeltaTime)
```

[Разбор связанной реализации](symbols-0538.md#sym-537900)

<a id="sym-538149"></a>

## FOnlineSubsystemIOS::GetOnlineServiceName

Plugins/Online/IOS/OnlineSubsystemIOS/Source/Public/OnlineSubsystemIOS.h, строка 67 · prototype

```
FText FOnlineSubsystemIOS::GetOnlineServiceName() const
```

[Разбор связанной реализации](symbols-0538.md#sym-537901)

<a id="sym-538150"></a>

## FOnlineSubsystemIOS::IsEnabled

Plugins/Online/IOS/OnlineSubsystemIOS/Source/Public/OnlineSubsystemIOS.h, строка 68 · prototype

```
bool FOnlineSubsystemIOS::IsEnabled() const
```

[Разбор связанной реализации](symbols-0538.md#sym-537906)

<a id="sym-538151"></a>

## FOnlineSubsystemIOS::FOnlineSubsystemIOS

Plugins/Online/IOS/OnlineSubsystemIOS/Source/Public/OnlineSubsystemIOS.h, строка 75 · prototype

```
FOnlineSubsystemIOS::FOnlineSubsystemIOS(FName InInstanceName)
```

[Разбор связанной реализации](symbols-0538.md#sym-537870)

<a id="sym-538152"></a>

## FOnlineSubsystemIOS::IsInAppPurchasingEnabled

Plugins/Online/IOS/OnlineSubsystemIOS/Source/Public/OnlineSubsystemIOS.h, строка 81 · prototype

```
bool FOnlineSubsystemIOS::IsInAppPurchasingEnabled()
```

[Разбор связанной реализации](symbols-0538.md#sym-537909)

Комментарий исходника

```
Is IAP available for use
@return true if IAP should be available, false otherwise
```

<a id="sym-538153"></a>

## FOnlineSubsystemIOS::IsGameCenterEnabled

Plugins/Online/IOS/OnlineSubsystemIOS/Source/Public/OnlineSubsystemIOS.h, строка 87 · prototype

```
bool FOnlineSubsystemIOS::IsGameCenterEnabled()
```

[Разбор связанной реализации](symbols-0538.md#sym-537907)

Комментарий исходника

```
Is GameCenter enabled
@return true if enabled, false otherwise
```

<a id="sym-538154"></a>

## FOnlineSubsystemIOS::IsCloudKitEnabled

Plugins/Online/IOS/OnlineSubsystemIOS/Source/Public/OnlineSubsystemIOS.h, строка 93 · prototype

```
bool FOnlineSubsystemIOS::IsCloudKitEnabled()
```

[Разбор связанной реализации](symbols-0538.md#sym-537908)

Комментарий исходника

```
Is CloudKit enabled
@return true if enabled, false otherwise
```

<a id="sym-538155"></a>

## FOnlineSubsystemIOS::GetAppStoreUtils

Plugins/Online/IOS/OnlineSubsystemIOS/Source/Public/OnlineSubsystemIOS.h, строка 98 · prototype

```
FAppStoreUtils * FOnlineSubsystemIOS::GetAppStoreUtils()
```

[Разбор связанной реализации](symbols-0538.md#sym-537899)

Комментарий исходника

```
@return access to the app store utility class
```

<a id="sym-538156"></a>

## FOnlineSubsystemIOS::GetPlayerId

Plugins/Online/IOS/OnlineSubsystemIOS/Source/Public/OnlineSubsystemIOS.h, строка 101 · prototype

```
NSString * FOnlineSubsystemIOS::GetPlayerId(GKPlayer * Player)
```

[Разбор связанной реализации](symbols-0538.md#sym-537910)

<a id="sym-538157"></a>

## FOnlineSubsystemIOS::GetPlayerId

Plugins/Online/IOS/OnlineSubsystemIOS/Source/Public/OnlineSubsystemIOS.h, строка 102 · prototype

```
NSString * FOnlineSubsystemIOS::GetPlayerId(GKLocalPlayer * Player)
```

[Разбор связанной реализации](symbols-0538.md#sym-537911)

<a id="sym-538158"></a>

## FOnlineSubsystemIOS::InitAppStoreHelper

Plugins/Online/IOS/OnlineSubsystemIOS/Source/Public/OnlineSubsystemIOS.h, строка 106 · prototype

```
void FOnlineSubsystemIOS::InitAppStoreHelper()
```

[Разбор связанной реализации](symbols-0538.md#sym-537897)

<a id="sym-538159"></a>

## FOnlineSubsystemIOS::CleanupAppStoreHelper

Plugins/Online/IOS/OnlineSubsystemIOS/Source/Public/OnlineSubsystemIOS.h, строка 107 · prototype

```
void FOnlineSubsystemIOS::CleanupAppStoreHelper()
```

[Разбор связанной реализации](symbols-0538.md#sym-537898)

<a id="sym-538160"></a>

## FOnlineSubsystemIOS::HandlePurchaseExecCommands

Plugins/Online/IOS/OnlineSubsystemIOS/Source/Public/OnlineSubsystemIOS.h, строка 110 · prototype

```
bool FOnlineSubsystemIOS::HandlePurchaseExecCommands(UWorld * InWorld,const TCHAR * Cmd,FOutputDevice & Ar)
```

[Разбор связанной реализации](symbols-0538.md#sym-537905)

Комментарий исходника

```
Handle purchase command cheat codes
```

<a id="sym-538161"></a>

## FOnlineSubsystemIOSModule::FOnlineSubsystemIOSModule

Plugins/Online/IOS/OnlineSubsystemIOS/Source/Public/OnlineSubsystemIOSModule.h, строка 21 · function

```
FOnlineSubsystemIOSModule::FOnlineSubsystemIOSModule()
```

AST · строки 21–24

```
21 Инициализирует — : IOSFactory(NULL)
23 Пустое тело функции.
```

<a id="sym-538162"></a>

## FOnlineSubsystemIOSModule::~FOnlineSubsystemIOSModule

Plugins/Online/IOS/OnlineSubsystemIOS/Source/Public/OnlineSubsystemIOSModule.h, строка 26 · function

```
FOnlineSubsystemIOSModule::~FOnlineSubsystemIOSModule()
```

AST · строки 26–26

```
26 Пустое тело функции.
```

<a id="sym-538163"></a>

## FOnlineSubsystemIOSModule::StartupModule

Plugins/Online/IOS/OnlineSubsystemIOS/Source/Public/OnlineSubsystemIOSModule.h, строка 29 · prototype

```
void FOnlineSubsystemIOSModule::StartupModule()
```

[Разбор связанной реализации](symbols-0538.md#sym-537917)

Комментарий исходника

```
~ Begin IModuleInterface Interface
```

<a id="sym-538164"></a>

## FOnlineSubsystemIOSModule::ShutdownModule

Plugins/Online/IOS/OnlineSubsystemIOS/Source/Public/OnlineSubsystemIOSModule.h, строка 30 · prototype

```
void FOnlineSubsystemIOSModule::ShutdownModule()
```

[Разбор связанной реализации](symbols-0538.md#sym-537918)

<a id="sym-538165"></a>

## FOnlineSubsystemIOSModule::SupportsDynamicReloading

Plugins/Online/IOS/OnlineSubsystemIOS/Source/Public/OnlineSubsystemIOSModule.h, строка 32 · function

```
bool FOnlineSubsystemIOSModule::SupportsDynamicReloading()
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 32–35

```
34 Возвращает false
```

<a id="sym-538166"></a>

## FOnlineSubsystemIOSModule::SupportsAutomaticShutdown

Plugins/Online/IOS/OnlineSubsystemIOS/Source/Public/OnlineSubsystemIOSModule.h, строка 37 · function

```
bool FOnlineSubsystemIOSModule::SupportsAutomaticShutdown()
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 37–40

```
39 Возвращает false
```

<a id="sym-538167"></a>

## TRetainedObjCInstance::TRetainedObjCInstance

Plugins/Online/IOS/OnlineSubsystemIOS/Source/Public/RetainedObjCInstance.h, строка 24 · function

```
TRetainedObjCInstance::TRetainedObjCInstance()
```

AST · строки 24–27

```
25 Инициализирует — :Ptr(nil)
26 Пустое тело функции.
```

<a id="sym-538168"></a>

## TRetainedObjCInstance::TRetainedObjCInstance

Plugins/Online/IOS/OnlineSubsystemIOS/Source/Public/RetainedObjCInstance.h, строка 32 · function

```
TRetainedObjCInstance::TRetainedObjCInstance(T InPtr)
```

AST · строки 32–35

```
33 Инициализирует — :Ptr(InPtr?[InPtr retain]:nil)
34 Пустое тело функции.
```

<a id="sym-538169"></a>

## TRetainedObjCInstance::TRetainedObjCInstance

Plugins/Online/IOS/OnlineSubsystemIOS/Source/Public/RetainedObjCInstance.h, строка 42 · function

```
TRetainedObjCInstance::TRetainedObjCInstance(const TRetainedObjCInstance & Other)
```

AST · строки 42–45

```
43 Инициализирует — :TRetainedObjCInstance(Other.Ptr)
44 Пустое тело функции.
```

<a id="sym-538170"></a>

## TRetainedObjCInstance::TRetainedObjCInstance

Plugins/Online/IOS/OnlineSubsystemIOS/Source/Public/RetainedObjCInstance.h, строка 52 · function

```
TRetainedObjCInstance::TRetainedObjCInstance(TRetainedObjCInstance && Other)
```

AST · строки 52–56

```
53 Инициализирует — :Ptr(Other.Ptr)
55 Записывает в Other.Ptr значение nil
```

<a id="sym-538171"></a>

## TRetainedObjCInstance::operator =

Plugins/Online/IOS/OnlineSubsystemIOS/Source/Public/RetainedObjCInstance.h, строка 63 · function

```
TRetainedObjCInstance & TRetainedObjCInstance::operator =(const TRetainedObjCInstance & Other)
```

Границы Ctags с фрагментами · строки 63–71

```
65 Если (this != &Other)
67   Фрагмент с неоднозначным синтаксисом — [Ptr release]
67   Операция — ;
68   Операция — Ptr
70 Возвращает *this
```

<a id="sym-538172"></a>

## TRetainedObjCInstance::operator =

Plugins/Online/IOS/OnlineSubsystemIOS/Source/Public/RetainedObjCInstance.h, строка 78 · function

```
TRetainedObjCInstance TRetainedObjCInstance::operator =(TRetainedObjCInstance && Other)
```

AST с фрагментами · строки 78–87

```
80 Если (this != &Other)
82   Фрагмент с неоднозначным синтаксисом — [Ptr release]
82   Операция — ;
83   Записывает в Ptr значение Other.Ptr
84   Записывает в Other.Ptr значение nil
86 Возвращает *this
```

<a id="sym-538173"></a>

## TRetainedObjCInstance::~TRetainedObjCInstance

Plugins/Online/IOS/OnlineSubsystemIOS/Source/Public/RetainedObjCInstance.h, строка 92 · function

```
TRetainedObjCInstance::~TRetainedObjCInstance()
```

Передаёт управление Reset без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 92–95

```
94 Вызывает Reset()
```

<a id="sym-538174"></a>

## TRetainedObjCInstance::operator T

Plugins/Online/IOS/OnlineSubsystemIOS/Source/Public/RetainedObjCInstance.h, строка 100 · function

```
TRetainedObjCInstance::operator T()
```

Границы Ctags · строки 100–100

```
100 Возвращает Ptr
```

<a id="sym-538175"></a>

## TRetainedObjCInstance::operator T

Plugins/Online/IOS/OnlineSubsystemIOS/Source/Public/RetainedObjCInstance.h, строка 105 · function

```
TRetainedObjCInstance::operator T() const
```

Границы Ctags · строки 105–105

```
105 Возвращает Ptr
```

<a id="sym-538176"></a>

## TRetainedObjCInstance::Reset

Plugins/Online/IOS/OnlineSubsystemIOS/Source/Public/RetainedObjCInstance.h, строка 110 · function

```
void TRetainedObjCInstance::Reset()
```

AST с фрагментами · строки 110–117

```
112 Если (Ptr)
114   Фрагмент с неоднозначным синтаксисом — [Ptr release]
114   Операция — ;
115   Записывает в Ptr значение nil
```

<a id="sym-538177"></a>

## operator ==

Plugins/Online/IOS/OnlineSubsystemIOS/Source/Public/RetainedObjCInstance.h, строка 119 · function

```
bool operator ==(const TRetainedObjCInstance<T> & Lhs,const TRetainedObjCInstance<T> & Rhs)
```

Результат определяет оператор == для левого операнда Lhs.Ptr и правого операнда Rhs.Ptr.

AST · строки 119–122

```
121 Возвращает Lhs.Ptr == Rhs.Ptr
```

<a id="sym-538178"></a>

## operator ==

Plugins/Online/IOS/OnlineSubsystemIOS/Source/Public/RetainedObjCInstance.h, строка 124 · function

```
bool operator ==(const TRetainedObjCInstance<T> & Lhs,T Rhs)
```

Результат определяет оператор == для левого операнда Lhs.Ptr и правого операнда Rhs.

AST · строки 124–127

```
126 Возвращает Lhs.Ptr == Rhs
```

<a id="sym-538179"></a>

## operator ==

Plugins/Online/IOS/OnlineSubsystemIOS/Source/Public/RetainedObjCInstance.h, строка 129 · function

```
bool operator ==(T Lhs,const TRetainedObjCInstance<T> & Rhs)
```

AST · строки 129–132

```
131 Возвращает (Rhs == Lhs)
```

<a id="sym-538180"></a>

## operator !=

Plugins/Online/IOS/OnlineSubsystemIOS/Source/Public/RetainedObjCInstance.h, строка 134 · function

```
bool operator !=(const TRetainedObjCInstance<T> & Lhs,const TRetainedObjCInstance<T> & Rhs)
```

Результат определяет оператор != для левого операнда Lhs.Ptr и правого операнда Rhs.Ptr.

AST · строки 134–137

```
136 Возвращает Lhs.Ptr != Rhs.Ptr
```

<a id="sym-538181"></a>

## operator !=

Plugins/Online/IOS/OnlineSubsystemIOS/Source/Public/RetainedObjCInstance.h, строка 139 · function

```
bool operator !=(const TRetainedObjCInstance<T> & Lhs,T Rhs)
```

Результат определяет оператор != для левого операнда Lhs.Ptr и правого операнда Rhs.

AST · строки 139–142

```
141 Возвращает Lhs.Ptr != Rhs
```

<a id="sym-538182"></a>

## operator !=

Plugins/Online/IOS/OnlineSubsystemIOS/Source/Public/RetainedObjCInstance.h, строка 144 · function

```
bool operator !=(T Lhs,const TRetainedObjCInstance<T> & Rhs)
```

AST · строки 144–147

```
146 Возвращает (Rhs != Lhs)
```

<a id="sym-538183"></a>

## UGDKNetDriver::UGDKNetDriver

Plugins/Online/Microsoft/GDKNetDriver/Source/Private/GDKNetDriver.cpp, строка 6 · function

```
UGDKNetDriver::UGDKNetDriver(const FObjectInitializer & ObjectInitializer)
```

AST · строки 6–8

```
6 Инициализирует — : Super(ObjectInitializer)
7 Пустое тело функции.
```

<a id="sym-538184"></a>

## UGDKNetDriver::GetClientPort

Plugins/Online/Microsoft/GDKNetDriver/Source/Private/GDKNetDriver.cpp, строка 10 · function

```
int UGDKNetDriver::GetClientPort()
```

AST · строки 10–16

```
13 Объявляет — int Port = 0;
14 Вызывает GConfig->GetInt(TEXT("URL"), TEXT("Port"), Port, GEngineIni)
15 Возвращает Port
```

<a id="sym-538185"></a>

## IMPLEMENT_MODULE

Plugins/Online/Microsoft/GDKNetDriver/Source/Private/GDKNetDriverModule.cpp, строка 6 · prototype

```
IMPLEMENT_MODULE(FGDKNetDriverModule,GDKNetDriver)
```

[Одноимённые определения макроса](macros.md#macro-656)

<a id="sym-538186"></a>

## UGDKNetDriver::GetClientPort

Plugins/Online/Microsoft/GDKNetDriver/Source/Public/GDKNetDriver.h, строка 17 · prototype

```
int UGDKNetDriver::GetClientPort()
```

[Разбор связанной реализации](symbols-0539.md#sym-538184)

<a id="sym-538187"></a>

## UE::Online::FAchievementsXbl::Initialize

Plugins/Online/Microsoft/OnlineServicesXbl/Source/Private/Online/AchievementsXbl.cpp, строка 21 · function

```
void UE::Online::FAchievementsXbl::Initialize()
```

AST · строки 21–26

```
23 Вызывает FAchievementsCommon::Initialize()
24 Вызывает TOnlineComponent::LoadConfig(Config)
25 Записывает в AchievementUpdateHandle значение static_cast<FOnlineServicesXbl&>(Services).ContextManager->OnAchievementUpdate().Add(this, &FAchievementsXbl::AchievementUnlockNotificationHandler)
```

<a id="sym-538188"></a>

## UE::Online::FAchievementsXbl::PreShutdown

Plugins/Online/Microsoft/OnlineServicesXbl/Source/Private/Online/AchievementsXbl.cpp, строка 28 · function

```
void UE::Online::FAchievementsXbl::PreShutdown()
```

AST · строки 28–32

```
30 Вызывает AchievementUpdateHandle.Unbind()
31 Вызывает FAchievementsCommon::PreShutdown()
```

<a id="sym-538189"></a>

## UE::Online::LexFromString

Plugins/Online/Microsoft/OnlineServicesXbl/Source/Private/Online/AchievementsXbl.cpp, строка 34 · function

```
void UE::Online::LexFromString(EXblAchievementMode & OutMode,const TCHAR * InStr)
```

AST · строки 34–37

```
36 Записывает в OutMode значение (FCString::Stricmp(InStr, TEXT("Mode2017")) == 0) ? EXblAchievementMode::Mode2017 : EXblAchievementMode::Default
```

<a id="sym-538190"></a>

## UE::Online::FAchievementsXbl::AchievementUnlockNotificationHandler

Plugins/Online/Microsoft/OnlineServicesXbl/Source/Private/Online/AchievementsXbl.cpp, строка 39 · function

```
void UE::Online::FAchievementsXbl::AchievementUnlockNotificationHandler(const FAchievementUpdate & Update)
```

AST · строки 39–63

```
41 Объявляет — FAccountId AccountID = FOnlineAccountIdRegistryXbl::Get().Find(Update.XUID);
42 Если (!AccountID.IsValid())
44   Завершает вызов без значения
46 Объявляет — FAchievementStateMap* UserAchievementStates = AchievementStates.Find(AccountID);
47 Если (!UserAchievementStates)
49   Завершает вызов без значения
51 Объявляет — TArray<FString> UpdatedIDs;
52 Перебор — for (const FAchievementState& State : Update.AchievementUpdates)
54   Объявляет — FString AchievementName = GetAchievementNameFromId(FCString::Atoi(*State.AchievementId));
55   Если (UserAchievementStates->Contains(AchievementName) && !FMath::IsNearlyEqual((*UserAchievementStates)[AchievementName].Progress, State.Progress, UE_KINDA_SMALL_NUMBER))
58     Записывает в (*UserAchievementStates)[AchievementName] значение State
59     Вызывает UpdatedIDs.Emplace(AchievementName)
62 Вызывает OnAchievementStateUpdatedEvent.Broadcast({ AccountID ,MoveTemp(UpdatedIDs) })
```

<a id="sym-538191"></a>

## UE::Online::FAchievementsXbl::UnlockAchievements

Plugins/Online/Microsoft/OnlineServicesXbl/Source/Private/Online/AchievementsXbl.cpp, строка 65 · function

```
TOnlineAsyncOpHandle<FUnlockAchievements> UE::Online::FAchievementsXbl::UnlockAchievements(FUnlockAchievements::Params && Params)
```

AST · строки 65–187

```
67 Объявляет — TOnlineAsyncOpRef<FUnlockAchievements> Op = GetOp<FUnlockAchievements>(MoveTemp(Params));
69 Если (!Services.Get<FAuthXbl>()->IsLoggedIn(Op->GetParams().LocalAccountId))
71   Вызывает Op->SetError(Errors::InvalidUser())
72   Возвращает Op->GetHandle()
74 Если (Op->GetParams().AchievementIds.IsEmpty())
76   Вызывает Op->SetError(Errors::InvalidParams())
77   Возвращает Op->GetHandle()
79 Если (!AchievementDefinitions.IsSet())
82   Вызывает Op->SetError(Errors::InvalidState())
83   Возвращает Op->GetHandle()
85 Если (!Op->IsReady())
87   Если (Config.AchivementMode == EXblAchievementMode::Mode2017)
89     Вызывает Op->Then([this](TOnlineAsyncOp<FUnlockAchievements>& InAsyncOp) { const FUnlockAchievements::Params& Params = InAsyncOp.GetParams(); FAchievementStateMap* LocalUserAchievementStates = AchievementStates.Find(Params.LocalAccountId); FGDKContextHandle GDKContext = static_cast<FOnlineServicesXbl&>(Services).ContextManager->GetGDKContext(FOnlineAccountIdRegistryXbl::Get().Find(Params.LocalAccountId)); if(!GDKContext.IsValid()) { InAsyncOp.SetError(Errors::InvalidUser()); return; } int Unlocks = 0; uint64 XUID = FOnlineAccountIdRegistryXbl::Get().Find(Params.LocalAccountId); for (const FString& AchievementId : Params.AchievementIds) { const FAchievementState* AchievementState = LocalUserAchievementStates->Find(AchievementId); if (!AchievementState) { InAsyncOp.SetError(Errors::NotFound()); UE_LOGF(LogOnlineServices, Verbose, "[%s]: No state found attempting to unlock achievement [%ls]", __FUNCTION__, *AchievementId); continue; } uint32 Percent = AchievementState->Progress * 100; Percent = FMath::Clamp(Percent, 0, 100); HRESULT Result = AsyncGDKTask([GDKContext, XUID, Percent, AchievementId](XAsyncBlock* AsyncBlock) { return XblAchievementsUpdateAchievementAsync(GDKContext, XUID, TCHAR_TO_UTF8(*AchievementId), Percent, AsyncBlock); }); if(FAILED(Result)) { UE_LOGF(LogOnlineServices, Verbose, "[%s]: Error [%ls] from request to update achievement [%ls]", __FUNCTION__, *Errors::FromHRESULT(Result).GetLogString(), *AchievementId); } Unlocks++; } if (Unlocks == 0) { UE_LOGF(LogOnlineServices, Warning, "[%s]: No ahievements updated", __FUNCTION__); InAsyncOp.SetError(Errors::InvalidParams()); } else { InAsyncOp.SetResult({}); } return; }, FOnlineAsyncExecutionPolicy::RunOnThreadPool()).Enqueue(Services.GetParallelQueue())
140   Иначе
142     Вызывает Op->Then([this](TOnlineAsyncOp<FUnlockAchievements>& InAsyncOp) { const FUnlockAchievements::Params& Params = InAsyncOp.GetParams(); FAchievementStateMap* LocalUserAchievementStates = AchievementStates.Find(Params.LocalAccountId); int Unlocks = 0; for (const FString& AchievementName : Params.AchievementIds) { const FAchievementState* AchievementState = LocalUserAchievementStates->Find(AchievementName); if (!AchievementState) { InAsyncOp.SetError(Errors::NotFound()); UE_LOGF(LogOnlineServices, Verbose, "[%s]: No state found attempting to unlock achievement [%ls]", __FUNCTION__, *AchievementName); continue; } if (FMath::IsNearlyEqual(AchievementState->Progress,1.0f,UE_KINDA_SMALL_NUMBER)) { UE_LOGF(LogOnlineServices, Verbose, "[%s]: Attempting to unlock achievement [%ls] already unlocked", __FUNCTION__, *AchievementName); return; } int64 AchievementId = GetAchievementIdFromName(AchievementName); FOnlineEventParams EventParams; EventParams.Add(TEXT("AchievementIndex"), FSchemaVariant(AchievementId)); if (!static_cast<FOnlineServicesXbl&>(Services).EventLauncher->TriggerEvent(Params.LocalAccountId, *GetAchievementEventName(), EventParams)) { continue; } Unlocks++; } if (Unlocks == 0) { UE_LOGF(LogOnlineServices, Warning, "[%s]: No valid ahievements to unlock, requested are either unknown or already unlocked", __FUNCTION__); InAsyncOp.SetError(Errors::InvalidParams()); } else { InAsyncOp.SetResult({}); } }, FOnlineAsyncExecutionPolicy::RunOnThreadPool()).Enqueue(Services.GetParallelQueue())
186 Возвращает Op->GetHandle()
```

<a id="sym-538192"></a>

## UE::Online::FAchievementsXbl::UnlockAchievements::__anon0fe7eede0102

Plugins/Online/Microsoft/OnlineServicesXbl/Source/Private/Online/AchievementsXbl.cpp, строка 90 · function

```
UE::Online::FAchievementsXbl::UnlockAchievements::__anon0fe7eede0102(TOnlineAsyncOp<FUnlockAchievements>& InAsyncOp)
```

Лямбда AST · строки 90–138

```
89 Захват лямбды — [this]
91 Объявляет — const FUnlockAchievements::Params& Params = InAsyncOp.GetParams();
92 Объявляет — FAchievementStateMap* LocalUserAchievementStates = AchievementStates.Find(Params.LocalAccountId);
93 Объявляет — FGDKContextHandle GDKContext = static_cast<FOnlineServicesXbl&>(Services).ContextManager->GetGDKContext(FOnlineAccountIdRegistryXbl::Get().Find(Params.LocalAccountId));
94 Если (!GDKContext.IsValid())
96   Вызывает InAsyncOp.SetError(Errors::InvalidUser())
97   Завершает вызов без значения
100 Объявляет — int Unlocks = 0;
101 Объявляет — uint64 XUID = FOnlineAccountIdRegistryXbl::Get().Find(Params.LocalAccountId);
102 Перебор — for (const FString& AchievementId : Params.AchievementIds)
104   Объявляет — const FAchievementState* AchievementState = LocalUserAchievementStates->Find(AchievementId);
105   Если (!AchievementState)
107     Вызывает InAsyncOp.SetError(Errors::NotFound())
108     Вызывает UE_LOGF(LogOnlineServices, Verbose, "[%s]: No state found attempting to unlock achievement [%ls]", __FUNCTION__, *AchievementId)
109     Переходит к следующей итерации — continue;
112   Объявляет — uint32 Percent = AchievementState->Progress * 100;
113   Записывает в Percent значение FMath::Clamp(Percent, 0, 100)
114   Объявляет — HRESULT Result = AsyncGDKTask([GDKContext, XUID, Percent, AchievementId](XAsyncBlock* AsyncBlock) { return XblAchievementsUpdateAchievementAsync(GDKContext, XUID, TCHAR_TO_UTF8(*AchievementId), Percent, AsyncBlock); });
119   Если (FAILED(Result))
121     Вызывает UE_LOGF(LogOnlineServices, Verbose, "[%s]: Error [%ls] from request to update achievement [%ls]", __FUNCTION__, *Errors::FromHRESULT(Result).GetLogString(), *AchievementId)
125   Операция — Unlocks++
127 Если (Unlocks == 0)
129   Вызывает UE_LOGF(LogOnlineServices, Warning, "[%s]: No ahievements updated", __FUNCTION__)
130   Вызывает InAsyncOp.SetError(Errors::InvalidParams())
132 Иначе
134   Вызывает InAsyncOp.SetResult({})
136 Завершает вызов без значения
```

<a id="sym-538193"></a>

## UE::Online::FAchievementsXbl::UnlockAchievements::__anon0fe7eede0102::__anon0fe7eede0202

Plugins/Online/Microsoft/OnlineServicesXbl/Source/Private/Online/AchievementsXbl.cpp, строка 115 · function

```
UE::Online::FAchievementsXbl::UnlockAchievements::__anon0fe7eede0102::__anon0fe7eede0202(XAsyncBlock* AsyncBlock)
```

Лямбда AST · строки 115–117

```
114 Захват лямбды — [GDKContext, XUID, Percent, AchievementId]
116 Возвращает XblAchievementsUpdateAchievementAsync(GDKContext, XUID, TCHAR_TO_UTF8(*AchievementId), Percent, AsyncBlock)
```

<a id="sym-538194"></a>

## UE::Online::FAchievementsXbl::UnlockAchievements::__anon0fe7eede0302

Plugins/Online/Microsoft/OnlineServicesXbl/Source/Private/Online/AchievementsXbl.cpp, строка 143 · function

```
UE::Online::FAchievementsXbl::UnlockAchievements::__anon0fe7eede0302(TOnlineAsyncOp<FUnlockAchievements>& InAsyncOp)
```

Лямбда AST · строки 143–183

```
142 Захват лямбды — [this]
144 Объявляет — const FUnlockAchievements::Params& Params = InAsyncOp.GetParams();
145 Объявляет — FAchievementStateMap* LocalUserAchievementStates = AchievementStates.Find(Params.LocalAccountId);
146 Объявляет — int Unlocks = 0;
147 Перебор — for (const FString& AchievementName : Params.AchievementIds)
149   Объявляет — const FAchievementState* AchievementState = LocalUserAchievementStates->Find(AchievementName);
150   Если (!AchievementState)
152     Вызывает InAsyncOp.SetError(Errors::NotFound())
153     Вызывает UE_LOGF(LogOnlineServices, Verbose, "[%s]: No state found attempting to unlock achievement [%ls]", __FUNCTION__, *AchievementName)
154     Переходит к следующей итерации — continue;
156   Если (FMath::IsNearlyEqual(AchievementState->Progress,1.0f,UE_KINDA_SMALL_NUMBER))
158     Вызывает UE_LOGF(LogOnlineServices, Verbose, "[%s]: Attempting to unlock achievement [%ls] already unlocked", __FUNCTION__, *AchievementName)
159     Завершает вызов без значения
161   Объявляет — int64 AchievementId = GetAchievementIdFromName(AchievementName);
164   Объявляет — FOnlineEventParams EventParams;
165   Вызывает EventParams.Add(TEXT("AchievementIndex"), FSchemaVariant(AchievementId))
167   Если (!static_cast<FOnlineServicesXbl&>(Services).EventLauncher->TriggerEvent(Params.LocalAccountId, *GetAchievementEventName(), EventParams))
169     Переходит к следующей итерации — continue;
171   Операция — Unlocks++
173 Если (Unlocks == 0)
175   Вызывает UE_LOGF(LogOnlineServices, Warning, "[%s]: No valid ahievements to unlock, requested are either unknown or already unlocked", __FUNCTION__)
176   Вызывает InAsyncOp.SetError(Errors::InvalidParams())
178 Иначе
180   Вызывает InAsyncOp.SetResult({})
```

<a id="sym-538195"></a>

## UE::Online::FAchievementsXbl::QueryAchievementDefinitions

Plugins/Online/Microsoft/OnlineServicesXbl/Source/Private/Online/AchievementsXbl.cpp, строка 190 · function

```
TOnlineAsyncOpHandle<FQueryAchievementDefinitions> UE::Online::FAchievementsXbl::QueryAchievementDefinitions(FQueryAchievementDefinitions::Params && InParams)
```

AST · строки 190–231

```
192 Объявляет — TOnlineAsyncOpRef<FQueryAchievementDefinitions> Op = GetJoinableOp<FQueryAchievementDefinitions>(MoveTemp(InParams));
193 Если (Op->IsReady())
195   Возвращает Op->GetHandle()
198 Вызывает Op->Then([this](TOnlineAsyncOp<FQueryAchievementDefinitions>& Op) { const FQueryAchievementDefinitions::Params& Params = Op.GetParams(); TSharedRef<TPromise<void>> Promise = MakeShared<TPromise<void>>(); TFuture<void> Future = Promise->GetFuture(); // Getting achievement states and details are both done with the same platform service request. // So we just have this details query run a state query internally. FQueryAchievementStates::Params StateParams; StateParams.LocalAccountId = Params.LocalAccountId; TOnlineAsyncOpHandle<FQueryAchievementStates> QueryHandle = QueryAchievementStates(MoveTemp(StateParams)); QueryHandle.OnComplete([WeakOp = Op.AsWeak(),Promise](const TOnlineResult<FQueryAchievementStates>& Result) { if (TOnlineAsyncOpPtr<FQueryAchievementDefinitions> StrongOp = WeakOp.Pin()) { if(Result.IsError()) { FOnlineError Error = Result.GetErrorValue(); StrongOp->SetError(MoveTemp(Error)); } else { StrongOp->SetResult({}); } } Promise->EmplaceValue(); }); return Future; }) .Enqueue(Services.GetParallelQueue())
230 Возвращает Op->GetHandle()
```

<a id="sym-538196"></a>

## UE::Online::FAchievementsXbl::QueryAchievementDefinitions::__anon0fe7eede0402

Plugins/Online/Microsoft/OnlineServicesXbl/Source/Private/Online/AchievementsXbl.cpp, строка 199 · function

```
UE::Online::FAchievementsXbl::QueryAchievementDefinitions::__anon0fe7eede0402(TOnlineAsyncOp<FQueryAchievementDefinitions>& Op)
```

Лямбда AST · строки 199–227

```
198 Захват лямбды — [this]
200 Объявляет — const FQueryAchievementDefinitions::Params& Params = Op.GetParams();
202 Объявляет — TSharedRef<TPromise<void>> Promise = MakeShared<TPromise<void>>();
203 Объявляет — TFuture<void> Future = Promise->GetFuture();
207 Объявляет — FQueryAchievementStates::Params StateParams;
208 Записывает в StateParams.LocalAccountId значение Params.LocalAccountId
209 Объявляет — TOnlineAsyncOpHandle<FQueryAchievementStates> QueryHandle = QueryAchievementStates(MoveTemp(StateParams));
210 Вызывает QueryHandle.OnComplete([WeakOp = Op.AsWeak(),Promise](const TOnlineResult<FQueryAchievementStates>& Result) { if (TOnlineAsyncOpPtr<FQueryAchievementDefinitions> StrongOp = WeakOp.Pin()) { if(Result.IsError()) { FOnlineError Error = Result.GetErrorValue(); StrongOp->SetError(MoveTemp(Error)); } else { StrongOp->SetResult({}); } } Promise->EmplaceValue(); })
226 Возвращает Future
```

<a id="sym-538197"></a>

## UE::Online::FAchievementsXbl::QueryAchievementDefinitions::__anon0fe7eede0402::__anon0fe7eede0502

Plugins/Online/Microsoft/OnlineServicesXbl/Source/Private/Online/AchievementsXbl.cpp, строка 211 · function

```
UE::Online::FAchievementsXbl::QueryAchievementDefinitions::__anon0fe7eede0402::__anon0fe7eede0502(const TOnlineResult<FQueryAchievementStates>& Result)
```

Лямбда AST · строки 211–225

```
210 Захват лямбды — [WeakOp = Op.AsWeak(),Promise]
212 Если (TOnlineAsyncOpPtr<FQueryAchievementDefinitions> StrongOp = WeakOp.Pin())
214   Если (Result.IsError())
216     Объявляет — FOnlineError Error = Result.GetErrorValue();
217     Вызывает StrongOp->SetError(MoveTemp(Error))
219   Иначе
221     Вызывает StrongOp->SetResult({})
224 Вызывает Promise->EmplaceValue()
```

<a id="sym-538198"></a>

## UE::Online::FAchievementsXbl::QueryAchievementStates

Plugins/Online/Microsoft/OnlineServicesXbl/Source/Private/Online/AchievementsXbl.cpp, строка 233 · function

```
TOnlineAsyncOpHandle<FQueryAchievementStates> UE::Online::FAchievementsXbl::QueryAchievementStates(FQueryAchievementStates::Params && InParams)
```

AST · строки 233–352

```
235 Объявляет — TOnlineAsyncOpRef<FQueryAchievementStates> Op = GetJoinableOp<FQueryAchievementStates>(MoveTemp(InParams));
236 Если (Op->IsReady())
238   Возвращает Op->GetHandle()
240 Вызывает Op->Then([this](TOnlineAsyncOp<FQueryAchievementStates>& Op) { TSharedRef<TPromise<void>> Promise = MakeShared<TPromise<void>>(); TFuture<void> Future = Promise->GetFuture(); TSharedRef<FGDKAsyncBlock> AsyncBlock = MakeShared<FGDKAsyncBlock>(nullptr, [Promise](class FGDKAsyncBlock*) { //process results in next step Promise->EmplaceValue(); }); Op.Data.Set<TSharedRef<FGDKAsyncBlock>>(UE_XBL_ASYNC_BLOCK_KEY_NAME, AsyncBlock); const FQueryAchievementStates::Params& Params = Op.GetParams(); if (!Params.LocalAccountId.IsValid()) { Op.SetError(Errors::InvalidParams()); Promise->EmplaceValue(); return Future; } if (!Services.Get<FAuthXbl>()->IsLoggedIn(Params.LocalAccountId)) { Op.SetError(Errors::NotLoggedIn()); Promise->EmplaceValue(); return Future; } FGDKContextHandle GDKContext = static_cast<FOnlineServicesXbl&>(Services).ContextManager->GetGDKContext(FOnlineAccountIdRegistryXbl::Get().Find(Params.LocalAccountId)); uint64 XUID = FOnlineAccountIdRegistryXbl::Get().Find(Params.LocalAccountId); HRESULT Result = XblAchievementsGetAchievementsForTitleIdAsync( GDKContext, XUID, IGDKRuntimeModule::Get().GetTitleId(), XblAchievementType::All, false, XblAchievementOrderBy::DefaultOrder, 0, 0, *AsyncBlock); if (FAILED(Result)) { FOnlineError Error = Errors::FromHRESULT(Result); Op.SetError(MoveTemp(Error)); Promise->EmplaceValue(); UE_LOGF(LogOnlineServices, Warning, "[%s]: Failed to query achievements. Error %ls", __FUNCTION__, *Error.GetLogString()); return Future; } return Future; }) .Then([this](TOnlineAsyncOp<FQueryAchievementStates>& Op) { const TSharedRef<FGDKAsyncBlock>& AsyncBlock = GetOpDataChecked<TSharedRef<FGDKAsyncBlock>>(Op, UE_XBL_ASYNC_BLOCK_KEY_NAME); XblAchievementsResultHandle ResultHandle = nullptr; HRESULT Result = XblAchievementsGetAchievementsForTitleIdResult(*AsyncBlock, &ResultHandle); if (FAILED(Result)) { FOnlineError Error = Errors::FromHRESULT(Result); UE_LOGF(LogOnlineServices, Warning, "[%s]: Failed query achievements. Error %ls", __FUNCTION__, *Error.GetLogString()); Op.SetError(MoveTemp(Error)); return; } const XblAchievement* Achievements = nullptr; size_t ItemCount = 0; Result = XblAchievementsResultGetAchievements(ResultHandle, &Achievements, &ItemCount); if (Result != S_OK) { XblAchievementsResultCloseHandle(ResultHandle); FOnlineError Error = Errors::FromHRESULT(Result); UE_LOGF(LogOnlineServices, Warning, "[%s]: Failed get query achievement result. Error %ls", __FUNCTION__, *Error.GetLogString()); Op.SetError(MoveTemp(Error)); return; } const FQueryAchievementStates::Params& Params = Op.GetParams(); FAchievementStateMap& StateMap = AchievementStates.FindOrAdd(Params.LocalAccountId); FAchievementDefinitionMap NewAchievementDefinitions; for (int32 Index = 0; Index < ItemCount; ++Index) { FString AchievementId = GetAchievementNameFromId(FCString::Atoi(UTF8_TO_TCHAR(Achievements[Index].id))); float Progress = 0; FDateTime UnlockTime; if (Achievements[Index].progressState == XblAchievementProgressState::Achieved) { Progress = 1.0f; UnlockTime = FDateTime::FromUnixTimestamp(Achievements[Index].progression.timeUnlocked); } StateMap.Add(AchievementId, { AchievementId , Progress, UnlockTime }); FAchievementDefinition& AchievementDefinition = NewAchievementDefinitions.Emplace(AchievementId); AchievementDefinition.AchievementId = MoveTemp(AchievementId); AchievementDefinition.UnlockedDisplayName = FText::FromString(UTF8_TO_TCHAR(Achievements[Index].name)); AchievementDefinition.UnlockedDescription = FText::FromString(UTF8_TO_TCHAR(Achievements[Index].unlockedDescription)); AchievementDefinition.LockedDisplayName = FText::FromString(UTF8_TO_TCHAR(Achievements[Index].name)); AchievementDefinition.LockedDescription = FText::FromString(UTF8_TO_TCHAR(Achievements[Index].lockedDescription)); AchievementDefinition.bIsHidden = Achievements[Index].isSecret; for(int i = 0;i< Achievements[Index].mediaAssetsCount;++i) { if(Achievements[Index].mediaAssets[i].mediaAssetType == XblAchievementMediaAssetType::Icon) { AchievementDefinition.UnlockedIconUrl = UTF8_TO_TCHAR(Achievements[Index].mediaAssets[i].url); AchievementDefinition.LockedIconUrl = UTF8_TO_TCHAR(Achievements[Index].mediaAssets[i].url); break; } } } AchievementDefinitions.Emplace(MoveTemp(NewAchievementDefinitions)); XblAchievementsResultCloseHandle(ResultHandle); Op.SetResult({}); return; })
349 Вызывает Op->Enqueue(Services.GetParallelQueue())
351 Возвращает Op->GetHandle()
```

<a id="sym-538199"></a>

## UE::Online::FAchievementsXbl::QueryAchievementStates::__anon0fe7eede0602

Plugins/Online/Microsoft/OnlineServicesXbl/Source/Private/Online/AchievementsXbl.cpp, строка 241 · function

```
UE::Online::FAchievementsXbl::QueryAchievementStates::__anon0fe7eede0602(TOnlineAsyncOp<FQueryAchievementStates>& Op)
```

Лямбда AST · строки 241–282

```
240 Захват лямбды — [this]
242 Объявляет — TSharedRef<TPromise<void>> Promise = MakeShared<TPromise<void>>();
243 Объявляет — TFuture<void> Future = Promise->GetFuture();
244 Объявляет — TSharedRef<FGDKAsyncBlock> AsyncBlock = MakeShared<FGDKAsyncBlock>(nullptr, [Promise](class FGDKAsyncBlock*) { //process results in next step Promise->EmplaceValue(); });
249 Вызывает Op.Data.Set<TSharedRef<FGDKAsyncBlock>>(UE_XBL_ASYNC_BLOCK_KEY_NAME, AsyncBlock)
251 Объявляет — const FQueryAchievementStates::Params& Params = Op.GetParams();
252 Если (!Params.LocalAccountId.IsValid())
254   Вызывает Op.SetError(Errors::InvalidParams())
255   Вызывает Promise->EmplaceValue()
256   Возвращает Future
259 Если (!Services.Get<FAuthXbl>()->IsLoggedIn(Params.LocalAccountId))
261   Вызывает Op.SetError(Errors::NotLoggedIn())
262   Вызывает Promise->EmplaceValue()
263   Возвращает Future
266 Объявляет — FGDKContextHandle GDKContext = static_cast<FOnlineServicesXbl&>(Services).ContextManager->GetGDKContext(FOnlineAccountIdRegistryXbl::Get().Find(Params.LocalAccountId));
267 Объявляет — uint64 XUID = FOnlineAccountIdRegistryXbl::Get().Find(Params.LocalAccountId);
269 Объявляет — HRESULT Result = XblAchievementsGetAchievementsForTitleIdAsync( GDKContext, XUID, IGDKRuntimeModule::Get().GetTitleId(), XblAchievementType::All, false, XblAchievementOrderBy::DefaultOrder, 0, 0, *AsyncBlock);
273 Если (FAILED(Result))
275   Объявляет — FOnlineError Error = Errors::FromHRESULT(Result);
276   Вызывает Op.SetError(MoveTemp(Error))
277   Вызывает Promise->EmplaceValue()
278   Вызывает UE_LOGF(LogOnlineServices, Warning, "[%s]: Failed to query achievements. Error %ls", __FUNCTION__, *Error.GetLogString())
279   Возвращает Future
281 Возвращает Future
```

<a id="sym-538200"></a>

## UE::Online::FAchievementsXbl::QueryAchievementStates::__anon0fe7eede0602::__anon0fe7eede0702

Plugins/Online/Microsoft/OnlineServicesXbl/Source/Private/Online/AchievementsXbl.cpp, строка 245 · function

```
UE::Online::FAchievementsXbl::QueryAchievementStates::__anon0fe7eede0602::__anon0fe7eede0702(class FGDKAsyncBlock*)
```

Лямбда AST · строки 245–248

```
244 Захват лямбды — [Promise]
247 Вызывает Promise->EmplaceValue()
```

<a id="sym-538201"></a>

## UE::Online::FAchievementsXbl::QueryAchievementStates::__anon0fe7eede0802

Plugins/Online/Microsoft/OnlineServicesXbl/Source/Private/Online/AchievementsXbl.cpp, строка 284 · function

```
UE::Online::FAchievementsXbl::QueryAchievementStates::__anon0fe7eede0802(TOnlineAsyncOp<FQueryAchievementStates>& Op)
```

Лямбда AST · строки 284–348

```
283 Захват лямбды — [this]
285 Объявляет — const TSharedRef<FGDKAsyncBlock>& AsyncBlock = GetOpDataChecked<TSharedRef<FGDKAsyncBlock>>(Op, UE_XBL_ASYNC_BLOCK_KEY_NAME);
286 Объявляет — XblAchievementsResultHandle ResultHandle = nullptr;
287 Объявляет — HRESULT Result = XblAchievementsGetAchievementsForTitleIdResult(*AsyncBlock, &ResultHandle);
288 Если (FAILED(Result))
290   Объявляет — FOnlineError Error = Errors::FromHRESULT(Result);
291   Вызывает UE_LOGF(LogOnlineServices, Warning, "[%s]: Failed query achievements. Error %ls", __FUNCTION__, *Error.GetLogString())
292   Вызывает Op.SetError(MoveTemp(Error))
293   Завершает вызов без значения
295 Объявляет — const XblAchievement* Achievements = nullptr;
296 Объявляет — size_t ItemCount = 0;
297 Записывает в Result значение XblAchievementsResultGetAchievements(ResultHandle, &Achievements, &ItemCount)
298 Если (Result != S_OK)
300   Вызывает XblAchievementsResultCloseHandle(ResultHandle)
301   Объявляет — FOnlineError Error = Errors::FromHRESULT(Result);
302   Вызывает UE_LOGF(LogOnlineServices, Warning, "[%s]: Failed get query achievement result. Error %ls", __FUNCTION__, *Error.GetLogString())
303   Вызывает Op.SetError(MoveTemp(Error))
304   Завершает вызов без значения
307 Объявляет — const FQueryAchievementStates::Params& Params = Op.GetParams();
308 Объявляет — FAchievementStateMap& StateMap = AchievementStates.FindOrAdd(Params.LocalAccountId);
309 Объявляет — FAchievementDefinitionMap NewAchievementDefinitions;
310 Цикл — for (int32 Index = 0; Index < ItemCount; ++Index)
312   Объявляет — FString AchievementId = GetAchievementNameFromId(FCString::Atoi(UTF8_TO_TCHAR(Achievements[Index].id)));
313   Объявляет — float Progress = 0;
314   Объявляет — FDateTime UnlockTime;
315   Если (Achievements[Index].progressState == XblAchievementProgressState::Achieved)
317     Записывает в Progress значение 1.0f
318     Записывает в UnlockTime значение FDateTime::FromUnixTimestamp(Achievements[Index].progression.timeUnlocked)
321   Вызывает StateMap.Add(AchievementId, { AchievementId , Progress, UnlockTime })
323   Объявляет — FAchievementDefinition& AchievementDefinition = NewAchievementDefinitions.Emplace(AchievementId);
324   Записывает в AchievementDefinition.AchievementId значение MoveTemp(AchievementId)
325   Записывает в AchievementDefinition.UnlockedDisplayName значение FText::FromString(UTF8_TO_TCHAR(Achievements[Index].name))
326   Записывает в AchievementDefinition.UnlockedDescription значение FText::FromString(UTF8_TO_TCHAR(Achievements[Index].unlockedDescription))
327   Записывает в AchievementDefinition.LockedDisplayName значение FText::FromString(UTF8_TO_TCHAR(Achievements[Index].name))
328   Записывает в AchievementDefinition.LockedDescription значение FText::FromString(UTF8_TO_TCHAR(Achievements[Index].lockedDescription))
330   Записывает в AchievementDefinition.bIsHidden значение Achievements[Index].isSecret
332   Цикл — for(int i = 0;i< Achievements[Index].mediaAssetsCount;++i)
334     Если (Achievements[Index].mediaAssets[i].mediaAssetType == XblAchievementMediaAssetType::Icon)
336       Записывает в AchievementDefinition.UnlockedIconUrl значение UTF8_TO_TCHAR(Achievements[Index].mediaAssets[i].url)
337       Записывает в AchievementDefinition.LockedIconUrl значение UTF8_TO_TCHAR(Achievements[Index].mediaAssets[i].url)
338       Выходит из ближайшего цикла или switch — break;
343 Вызывает AchievementDefinitions.Emplace(MoveTemp(NewAchievementDefinitions))
345 Вызывает XblAchievementsResultCloseHandle(ResultHandle)
346 Вызывает Op.SetResult({})
347 Завершает вызов без значения
```

<a id="sym-538202"></a>

## UE::Online::FAchievementsXbl::GetAchievementNameFromId

Plugins/Online/Microsoft/OnlineServicesXbl/Source/Private/Online/AchievementsXbl.cpp, строка 354 · function

```
const FString & UE::Online::FAchievementsXbl::GetAchievementNameFromId(int32 AchievementId)
```

Границы Ctags · строки 354–364

```
356 Если (AchievementsConfig.AchievementMap.Num() == 0)
358   Вызывает LoadAndInitFromJsonConfig(TEXT("Achievements.json"))
361 Объявляет — static const FString NoAchievment = FString("No Matching achievement");
362 Объявляет — const FString* AchievementName = AchievementsConfig.AchievementMap.FindKey(AchievementId);
363 Возвращает AchievementName ? *AchievementName : NoAchievment
```

<a id="sym-538203"></a>

## UE::Online::FAchievementsXbl::GetAchievementIdFromName

Plugins/Online/Microsoft/OnlineServicesXbl/Source/Private/Online/AchievementsXbl.cpp, строка 366 · function

```
int32 UE::Online::FAchievementsXbl::GetAchievementIdFromName(const FString & AchievementName)
```

AST · строки 366–375

```
368 Если (AchievementsConfig.AchievementMap.Num() == 0)
370   Вызывает LoadAndInitFromJsonConfig(TEXT("Achievements.json"))
373 Объявляет — int32* AchievementId = AchievementsConfig.AchievementMap.Find(AchievementName);
374 Возвращает AchievementId ? *AchievementId : -1
```

<a id="sym-538204"></a>

## UE::Online::FAchievementsXbl::GetAchievementEventName

Plugins/Online/Microsoft/OnlineServicesXbl/Source/Private/Online/AchievementsXbl.cpp, строка 377 · function

```
const FString & UE::Online::FAchievementsXbl::GetAchievementEventName()
```

Границы Ctags · строки 377–384

```
379 Если (AchievementsConfig.AchievementMap.Num() == 0)
381   Вызывает LoadAndInitFromJsonConfig(TEXT("Achievements.json"))
383 Возвращает AchievementsConfig.AchievementEventName
```

<a id="sym-538205"></a>

## UE::Online::FAchievementsXbl::LoadAndInitFromJsonConfig

Plugins/Online/Microsoft/OnlineServicesXbl/Source/Private/Online/AchievementsXbl.cpp, строка 386 · function

```
bool UE::Online::FAchievementsXbl::LoadAndInitFromJsonConfig(const TCHAR * JsonConfigName)
```

AST · строки 386–414

```
389 Объявляет — FString JsonConfigFilename = FPaths::ProjectDir() / TEXT("Platforms/GDK/Config/OSS") / JsonConfigName;
390 Если (!FPaths::FileExists(JsonConfigFilename))
392   Записывает в JsonConfigFilename значение FPaths::ProjectDir() / TEXT("Config/Xbl") / JsonConfigName
394 Иначе
394   Если (ensureMsgf(!FPaths::FileExists(FPaths::ProjectDir() / TEXT("Config/Xbl") / JsonConfigName), TEXT("%s file found in both deprecated Platforms/GDK/Config/OSS and new Config/Xbl paths - remove the deprecated one"), JsonConfigName))
396     Вызывает UE_LOGF(LogOnlineServices, Warning, "[%s]: Platforms/GDK/Config/OSS/ path for %ls is deprecated - move it to Config/Xbl/", __FUNCTION__, JsonConfigName)
399 Объявляет — FString JsonText;
401 Если (!FFileHelper::LoadFileToString(JsonText, *JsonConfigFilename))
403   Вызывает UE_LOGF(LogOnlineServices, Warning, "[%s]: Failed to find json OnlineService achievements config: %ls", __FUNCTION__, *JsonConfigFilename)
404   Возвращает false
407 Если (!AchievementsConfig.FromJson(JsonText))
409   Вызывает UE_LOGF(LogOnlineServices, Warning, "[%s]: Failed to parse json OSS achievements config: %ls", __FUNCTION__, *JsonConfigFilename)
410   Возвращает false
413 Возвращает true
```

<a id="sym-538206"></a>

## UE::Online::FAchievementsXbl::GetAchievementIds

Plugins/Online/Microsoft/OnlineServicesXbl/Source/Private/Online/AchievementsXbl.cpp, строка 416 · function

```
TOnlineResult<FGetAchievementIds> UE::Online::FAchievementsXbl::GetAchievementIds(FGetAchievementIds::Params && Params)
```

AST · строки 416–432

```
418 Если (!Services.Get<FAuthXbl>()->IsLoggedIn(Params.LocalAccountId))
420   Возвращает TOnlineResult<FGetAchievementIds>(Errors::InvalidUser())
423 Если (!AchievementDefinitions.IsSet())
426   Возвращает TOnlineResult<FGetAchievementIds>(Errors::InvalidState())
429 Объявляет — FGetAchievementIds::Result Result;
430 Вызывает AchievementDefinitions->GenerateKeyArray(Result.AchievementIds)
431 Возвращает TOnlineResult<FGetAchievementIds>(MoveTemp(Result))
```

<a id="sym-538207"></a>

## UE::Online::FAchievementsXbl::GetAchievementDefinition

Plugins/Online/Microsoft/OnlineServicesXbl/Source/Private/Online/AchievementsXbl.cpp, строка 434 · function

```
TOnlineResult<FGetAchievementDefinition> UE::Online::FAchievementsXbl::GetAchievementDefinition(FGetAchievementDefinition::Params && Params)
```

AST · строки 434–454

```
436 Если (!Services.Get<FAuthXbl>()->IsLoggedIn(Params.LocalAccountId))
438   Возвращает TOnlineResult<FGetAchievementDefinition>(Errors::InvalidUser())
441 Если (!AchievementDefinitions.IsSet())
444   Возвращает TOnlineResult<FGetAchievementDefinition>(Errors::InvalidState())
447 Объявляет — const FAchievementDefinition* AchievementDefinition = AchievementDefinitions->Find(Params.AchievementId);
448 Если (!AchievementDefinition)
450   Возвращает TOnlineResult<FGetAchievementDefinition>(Errors::NotFound())
453 Возвращает TOnlineResult<FGetAchievementDefinition>({ *AchievementDefinition })
```

<a id="sym-538208"></a>

## UE::Online::FAchievementsXbl::GetAchievementState

Plugins/Online/Microsoft/OnlineServicesXbl/Source/Private/Online/AchievementsXbl.cpp, строка 456 · function

```
TOnlineResult<FGetAchievementState> UE::Online::FAchievementsXbl::GetAchievementState(FGetAchievementState::Params && Params) const
```

AST · строки 456–477

```
458 Если (!Services.Get<FAuthXbl>()->IsLoggedIn(Params.LocalAccountId))
460   Возвращает TOnlineResult<FGetAchievementState>(Errors::InvalidUser())
463 Объявляет — const FAchievementStateMap* LocalUserAchievementStates = AchievementStates.Find(Params.LocalAccountId);
464 Если (!LocalUserAchievementStates)
467   Возвращает TOnlineResult<FGetAchievementState>(Errors::InvalidState())
470 Объявляет — const FAchievementState* AchievementState = LocalUserAchievementStates->Find(Params.AchievementId);
471 Если (!AchievementState)
473   Возвращает TOnlineResult<FGetAchievementState>(Errors::NotFound())
476 Возвращает TOnlineResult<FGetAchievementState>({ *AchievementState })
```

<a id="sym-538209"></a>

## UE::Online::FAccountInfoRegistryXbl::FindOrCreate

Plugins/Online/Microsoft/OnlineServicesXbl/Source/Private/Online/AuthXbl.cpp, строка 45 · function

```
TSharedPtr<FAccountInfoXbl> UE::Online::FAccountInfoRegistryXbl::FindOrCreate(FPlatformUserId PlatformUserId,FOnlineServicesXbl & Service)
```

AST · строки 45–81

```
48 Объявляет — FReadScopeLock ReadLock(IndexLock);
49 Если (TSharedPtr<FAccountInfoXbl> FoundAccountInfo = StaticCastSharedPtr<FAccountInfoXbl>(FindNoLock(PlatformUserId)))
51   Возвращает FoundAccountInfo.ToSharedRef()
56 Объявляет — FWriteScopeLock WriteLock(IndexLock);
57 Если (TSharedPtr<FAccountInfoXbl> FoundAccountInfo = StaticCastSharedPtr<FAccountInfoXbl>(FindNoLock(PlatformUserId)))
59   Возвращает FoundAccountInfo.ToSharedRef()
62 Объявляет — uint64 XUID = 0;
63 Объявляет — FGDKUserHandle UserHandle = IGDKRuntimeModule::Get().GetUserHandleByPlatformId(PlatformUserId);
64 Если ( !UserHandle.IsValid())
67   Вызывает UE_LOGF(LogOnlineServices, Warning, "[%s] No user for platform ID %d", __FUNCTION__, PlatformUserId.GetInternalId())
68   Возвращает nullptr
70 Вызывает verify(SUCCEEDED(XUserGetId(UserHandle, &XUID)))
72 Объявляет — TSharedRef<FAccountInfoXbl> NewAccountInfo = MakeShared<FAccountInfoXbl>();
73 Записывает в NewAccountInfo->AccountId значение FOnlineAccountIdRegistryXbl::Get().FindOrAddAccountId(XUID)
74 Записывает в NewAccountInfo->PlatformUserId значение PlatformUserId
75 Записывает в NewAccountInfo->LoginStatus значение ELoginStatus::LoggedIn
76 Записывает в NewAccountInfo->UserHandle значение UserHandle
77 Вызывает DoRegister(NewAccountInfo)
78 Вызывает Service.ContextManager->CreateGDKContext(UserHandle)
79 Возвращает NewAccountInfo
```

<a id="sym-538210"></a>

## UE::Online::FAccountInfoRegistryXbl::Find

Plugins/Online/Microsoft/OnlineServicesXbl/Source/Private/Online/AuthXbl.cpp, строка 83 · function

```
TSharedPtr<FAccountInfoXbl> UE::Online::FAccountInfoRegistryXbl::Find(FPlatformUserId PlatformUserId) const
```

AST · строки 83–86

```
85 Возвращает StaticCastSharedPtr<FAccountInfoXbl>(Super::Find(PlatformUserId))
```

<a id="sym-538211"></a>

## UE::Online::FAccountInfoRegistryXbl::Find

Plugins/Online/Microsoft/OnlineServicesXbl/Source/Private/Online/AuthXbl.cpp, строка 88 · function

```
TSharedPtr<FAccountInfoXbl> UE::Online::FAccountInfoRegistryXbl::Find(FAccountId AccountId) const
```

AST · строки 88–91

```
90 Возвращает StaticCastSharedPtr<FAccountInfoXbl>(Super::Find(AccountId))
```

<a id="sym-538212"></a>

## UE::Online::FAccountInfoRegistryXbl::Register

Plugins/Online/Microsoft/OnlineServicesXbl/Source/Private/Online/AuthXbl.cpp, строка 93 · function

```
void UE::Online::FAccountInfoRegistryXbl::Register(const TSharedRef<FAccountInfoXbl> & AccountInfo)
```

AST · строки 93–97

```
95 Объявляет — FWriteScopeLock Lock(IndexLock);
96 Вызывает DoRegister(AccountInfo)
```

<a id="sym-538213"></a>

## UE::Online::FAccountInfoRegistryXbl::Unregister

Plugins/Online/Microsoft/OnlineServicesXbl/Source/Private/Online/AuthXbl.cpp, строка 99 · function

```
void UE::Online::FAccountInfoRegistryXbl::Unregister(FAccountId AccountId)
```

AST · строки 99–110

```
101 Если (TSharedPtr<FAccountInfoXbl> AccountInfo = Find(AccountId))
103   Объявляет — FWriteScopeLock Lock(IndexLock);
104   Вызывает DoUnregister(AccountInfo.ToSharedRef())
106 Иначе
108   Вызывает UE_LOGF(LogOnlineServices, Warning, "[%s] Failed to find account [%ls].", __FUNCTION__, *ToLogString(AccountId))
```

<a id="sym-538214"></a>

## UE::Online::FAuthXbl::FAuthXbl

Plugins/Online/Microsoft/OnlineServicesXbl/Source/Private/Online/AuthXbl.cpp, строка 112 · function

```
UE::Online::FAuthXbl::FAuthXbl(FOnlineServicesXbl & InServices)
```

AST · строки 112–115

```
113 Инициализирует — : FAuthCommon(InServices)
114 Пустое тело функции.
```

<a id="sym-538215"></a>

## UE::Online::FAuthXbl::Initialize

Plugins/Online/Microsoft/OnlineServicesXbl/Source/Private/Online/AuthXbl.cpp, строка 117 · function

```
void UE::Online::FAuthXbl::Initialize()
```

AST · строки 117–121

```
119 Вызывает FAuthCommon::Initialize()
120 Вызывает InitializeUsers()
```

<a id="sym-538216"></a>

## UE::Online::FAuthXbl::PreShutdown

Plugins/Online/Microsoft/OnlineServicesXbl/Source/Private/Online/AuthXbl.cpp, строка 123 · function

```
void UE::Online::FAuthXbl::PreShutdown()
```

AST · строки 123–127

```
125 Вызывает FAuthCommon::PreShutdown()
126 Вызывает UninitializeUsers()
```

<a id="sym-538217"></a>

## UE::Online::FAuthXbl::Login

Plugins/Online/Microsoft/OnlineServicesXbl/Source/Private/Online/AuthXbl.cpp, строка 129 · function

```
TOnlineAsyncOpHandle<FAuthLogin> UE::Online::FAuthXbl::Login(FAuthLogin::Params && Params)
```

AST · строки 129–146

```
131 Объявляет — TOnlineAsyncOpRef<FAuthLogin> Operation = GetOp<FAuthLogin>(MoveTemp(Params));
133 Объявляет — FAuthGetLocalOnlineUserByPlatformUserId::Params AuthParams;
134 Записывает в AuthParams.PlatformUserId значение Params.PlatformUserId
135 Объявляет — TOnlineResult<FAuthGetLocalOnlineUserByPlatformUserId> AuthResult = GetLocalOnlineUserByPlatformUserId(MoveTemp(AuthParams));
136 Если (AuthResult.IsOk())
138   Вызывает Operation->SetResult(FAuthLogin::Result{ MoveTemp(AuthResult.GetOkValue().AccountInfo) })
140 Иначе
142   Вызывает Operation->SetError(Errors::InvalidParams())
145 Возвращает Operation->GetHandle()
```

<a id="sym-538218"></a>

## UE::Online::FAuthXbl::QueryExternalAuthToken

Plugins/Online/Microsoft/OnlineServicesXbl/Source/Private/Online/AuthXbl.cpp, строка 148 · function

```
TOnlineAsyncOpHandle<FAuthQueryExternalAuthToken> UE::Online::FAuthXbl::QueryExternalAuthToken(FAuthQueryExternalAuthToken::Params && Params)
```

AST · строки 148–266

```
150 Объявляет — TOnlineAsyncOpRef<FAuthQueryExternalAuthToken> Op = GetJoinableOp<FAuthQueryExternalAuthToken>(MoveTemp(Params));
151 Если (!Op->IsReady())
153   Вызывает Op->Then([this](TOnlineAsyncOp<FAuthQueryExternalAuthToken>& InAsyncOp) { const FAuthQueryExternalAuthToken::Params& Params = InAsyncOp.GetParams(); TSharedPtr<FAccountInfoXbl> AccountInfo = AccountInfoRegistry.Find(Params.LocalAccountId); if (!AccountInfo) { InAsyncOp.SetError(Errors::InvalidParams()); return; } // Store account info on operation. InAsyncOp.Data.Set<TSharedRef<FAccountInfoXbl>>(UE_XBL_ACCOUNT_INFO_KEY_NAME, AccountInfo.ToSharedRef()); // The primary external auth method is the XSTS token configured for the SSO XSTS URL. if (Params.Method != EExternalAuthTokenMethod::Primary) { InAsyncOp.SetError(Errors::InvalidParams()); return; } }) .Then([this](TOnlineAsyncOp<FAuthQueryExternalAuthToken>& InAsyncOp) { const FAuthQueryExternalAuthToken::Params& Params = InAsyncOp.GetParams(); const TSharedRef<FAccountInfoXbl>& AccountInfo = GetOpDataChecked<TSharedRef<FAccountInfoXbl>>(InAsyncOp, UE_XBL_ACCOUNT_INFO_KEY_NAME); TSharedRef<TPromise<void>> Promise = MakeShared<TPromise<void>>(); TFuture<void> Future = Promise->GetFuture(); TSharedRef<FGDKAsyncBlock> AsyncBlock = MakeShared<FGDKAsyncBlock>(nullptr, [Promise](class FGDKAsyncBlock*) { Promise->EmplaceValue(); }); // Capture async block on operation. InAsyncOp.Data.Set<TSharedRef<FGDKAsyncBlock>>(UE_XBL_ASYNC_BLOCK_KEY_NAME, AsyncBlock); FAuthXblQueryExternalAuthTokenConfig QueryExternalAuthTokenConfig; LoadConfig(QueryExternalAuthTokenConfig, TEXT("QueryExternalAuthToken")); FAuthXblRelyingPartyDefinition* RelyingPartyDefinition = Algo::FindByPredicate(QueryExternalAuthTokenConfig.RelyingPartyDefinitions, [&Params](const FAuthXblRelyingPartyDefinition& Definition)->bool { return Definition.RelyingParty == Params.RelyingParty; }); if (RelyingPartyDefinition == nullptr) { UE_LOGF(LogOnlineServices, Warning, "[%s]: Failed to find config for relying party %ls", __FUNCTION__, *Params.RelyingParty); InAsyncOp.SetError(Errors::NotConfigured()); Promise->EmplaceValue(); return Future; } UE_LOGF(LogOnlineServices, VeryVerbose, "[%s]: Using relying party %ls", __FUNCTION__, *Params.RelyingParty); HRESULT Result = XUserGetTokenAndSignatureUtf16Async( AccountInfo->UserHandle, XUserGetTokenAndSignatureOptions::None, TEXT("GET"), *RelyingPartyDefinition->ServerURL, 0, nullptr, 0, nullptr, *AsyncBlock); if (Result != S_OK) { FOnlineError Error = Errors::FromHRESULT(Result); UE_LOGF(LogOnlineServices, Warning, "[%s]: Failed to get token: %ls", __FUNCTION__, *Error.GetLogString()); InAsyncOp.SetError(MoveTemp(Error)); Promise->EmplaceValue(); return Future; } return Future; }) .Then([this](TOnlineAsyncOp<FAuthQueryExternalAuthToken>& InAsyncOp) { const TSharedRef<FGDKAsyncBlock>& AsyncBlock = GetOpDataChecked<TSharedRef<FGDKAsyncBlock>>(InAsyncOp, UE_XBL_ASYNC_BLOCK_KEY_NAME); uint64 ResultSize = 0; HRESULT Result = XUserGetTokenAndSignatureUtf16ResultSize(*AsyncBlock, &ResultSize); if (Result != S_OK) { FOnlineError Error = Errors::FromHRESULT(Result); UE_LOGF(LogOnlineServices, Warning, "[%s]: GetTokenAndSignatureResultSize failed: %ls", __FUNCTION__, *Error.GetLogString()); InAsyncOp.SetError(MoveTemp(Error)); return; } TArray<uint8> BufferArray; BufferArray.Reserve(ResultSize); XUserGetTokenAndSignatureUtf16Data* ResultData = nullptr; Result = XUserGetTokenAndSignatureUtf16Result( *AsyncBlock, ResultSize, BufferArray.GetData(), &ResultData, nullptr); if (Result != S_OK) { FOnlineError Error = Errors::FromHRESULT(Result); UE_LOGF(LogOnlineServices, Warning, "[%s]: GetTokenAndSignatureResult failed: %ls", __FUNCTION__, *Error.GetLogString()); InAsyncOp.SetError(MoveTemp(Error)); return; } FExternalAuthToken ExternalAuthToken; ExternalAuthToken.Type = ExternalLoginType::XblXstsToken; ExternalAuthToken.Data = ResultData->token; InAsyncOp.SetResult(FAuthQueryExternalAuthToken::Result{ MoveTemp(ExternalAuthToken) }); }) .Enqueue(GetSerialQueue())
265 Возвращает Op->GetHandle()
```

<a id="sym-538219"></a>

## UE::Online::FAuthXbl::QueryExternalAuthToken::__anon279a66740102

Plugins/Online/Microsoft/OnlineServicesXbl/Source/Private/Online/AuthXbl.cpp, строка 154 · function

```
UE::Online::FAuthXbl::QueryExternalAuthToken::__anon279a66740102(TOnlineAsyncOp<FAuthQueryExternalAuthToken>& InAsyncOp)
```

Лямбда AST · строки 154–173

```
153 Захват лямбды — [this]
155 Объявляет — const FAuthQueryExternalAuthToken::Params& Params = InAsyncOp.GetParams();
157 Объявляет — TSharedPtr<FAccountInfoXbl> AccountInfo = AccountInfoRegistry.Find(Params.LocalAccountId);
158 Если (!AccountInfo)
160   Вызывает InAsyncOp.SetError(Errors::InvalidParams())
161   Завершает вызов без значения
165 Вызывает InAsyncOp.Data.Set<TSharedRef<FAccountInfoXbl>>(UE_XBL_ACCOUNT_INFO_KEY_NAME, AccountInfo.ToSharedRef())
168 Если (Params.Method != EExternalAuthTokenMethod::Primary)
170   Вызывает InAsyncOp.SetError(Errors::InvalidParams())
171   Завершает вызов без значения
```

<a id="sym-538220"></a>

## UE::Online::FAuthXbl::QueryExternalAuthToken::__anon279a66740202

Plugins/Online/Microsoft/OnlineServicesXbl/Source/Private/Online/AuthXbl.cpp, строка 175 · function

```
UE::Online::FAuthXbl::QueryExternalAuthToken::__anon279a66740202(TOnlineAsyncOp<FAuthQueryExternalAuthToken>& InAsyncOp)
```

Лямбда AST · строки 175–224

```
174 Захват лямбды — [this]
176 Объявляет — const FAuthQueryExternalAuthToken::Params& Params = InAsyncOp.GetParams();
177 Объявляет — const TSharedRef<FAccountInfoXbl>& AccountInfo = GetOpDataChecked<TSharedRef<FAccountInfoXbl>>(InAsyncOp, UE_XBL_ACCOUNT_INFO_KEY_NAME);
179 Объявляет — TSharedRef<TPromise<void>> Promise = MakeShared<TPromise<void>>();
180 Объявляет — TFuture<void> Future = Promise->GetFuture();
182 Объявляет — TSharedRef<FGDKAsyncBlock> AsyncBlock = MakeShared<FGDKAsyncBlock>(nullptr, [Promise](class FGDKAsyncBlock*) { Promise->EmplaceValue(); });
188 Вызывает InAsyncOp.Data.Set<TSharedRef<FGDKAsyncBlock>>(UE_XBL_ASYNC_BLOCK_KEY_NAME, AsyncBlock)
190 Объявляет — FAuthXblQueryExternalAuthTokenConfig QueryExternalAuthTokenConfig;
191 Вызывает LoadConfig(QueryExternalAuthTokenConfig, TEXT("QueryExternalAuthToken"))
193 Объявляет — FAuthXblRelyingPartyDefinition* RelyingPartyDefinition = Algo::FindByPredicate(QueryExternalAuthTokenConfig.RelyingPartyDefinitions, [&Params](const FAuthXblRelyingPartyDefinition& Definition)->bool { return Definition.RelyingParty == Params.RelyingParty; });
194 Если (RelyingPartyDefinition == nullptr)
196   Вызывает UE_LOGF(LogOnlineServices, Warning, "[%s]: Failed to find config for relying party %ls", __FUNCTION__, *Params.RelyingParty)
197   Вызывает InAsyncOp.SetError(Errors::NotConfigured())
198   Вызывает Promise->EmplaceValue()
199   Возвращает Future
202 Вызывает UE_LOGF(LogOnlineServices, VeryVerbose, "[%s]: Using relying party %ls", __FUNCTION__, *Params.RelyingParty)
204 Объявляет — HRESULT Result = XUserGetTokenAndSignatureUtf16Async( AccountInfo->UserHandle, XUserGetTokenAndSignatureOptions::None, TEXT("GET"), *RelyingPartyDefinition->ServerURL, 0, nullptr, 0, nullptr, *AsyncBlock);
214 Если (Result != S_OK)
216   Объявляет — FOnlineError Error = Errors::FromHRESULT(Result);
217   Вызывает UE_LOGF(LogOnlineServices, Warning, "[%s]: Failed to get token: %ls", __FUNCTION__, *Error.GetLogString())
218   Вызывает InAsyncOp.SetError(MoveTemp(Error))
219   Вызывает Promise->EmplaceValue()
220   Возвращает Future
223 Возвращает Future
```

<a id="sym-538221"></a>

## UE::Online::FAuthXbl::QueryExternalAuthToken::__anon279a66740202::__anon279a66740302

Plugins/Online/Microsoft/OnlineServicesXbl/Source/Private/Online/AuthXbl.cpp, строка 183 · function

```
UE::Online::FAuthXbl::QueryExternalAuthToken::__anon279a66740202::__anon279a66740302(class FGDKAsyncBlock*)
```

Лямбда AST · строки 183–185

```
182 Захват лямбды — [Promise]
184 Вызывает Promise->EmplaceValue()
```

<a id="sym-538222"></a>

## UE::Online::FAuthXbl::QueryExternalAuthToken::__anon279a66740202::__anon279a66740402

Plugins/Online/Microsoft/OnlineServicesXbl/Source/Private/Online/AuthXbl.cpp, строка 193 · function

```
bool UE::Online::FAuthXbl::QueryExternalAuthToken::__anon279a66740202::__anon279a66740402(const FAuthXblRelyingPartyDefinition& Definition)
```

Лямбда AST · строки 193–193

```
193 Захват лямбды — [&Params]
193 Возвращает Definition.RelyingParty == Params.RelyingParty
```

<a id="sym-538223"></a>

## UE::Online::FAuthXbl::QueryExternalAuthToken::__anon279a66740502

Plugins/Online/Microsoft/OnlineServicesXbl/Source/Private/Online/AuthXbl.cpp, строка 226 · function

```
UE::Online::FAuthXbl::QueryExternalAuthToken::__anon279a66740502(TOnlineAsyncOp<FAuthQueryExternalAuthToken>& InAsyncOp)
```

Лямбда AST · строки 226–261

```
225 Захват лямбды — [this]
227 Объявляет — const TSharedRef<FGDKAsyncBlock>& AsyncBlock = GetOpDataChecked<TSharedRef<FGDKAsyncBlock>>(InAsyncOp, UE_XBL_ASYNC_BLOCK_KEY_NAME);
229 Объявляет — uint64 ResultSize = 0;
230 Объявляет — HRESULT Result = XUserGetTokenAndSignatureUtf16ResultSize(*AsyncBlock, &ResultSize);
231 Если (Result != S_OK)
233   Объявляет — FOnlineError Error = Errors::FromHRESULT(Result);
234   Вызывает UE_LOGF(LogOnlineServices, Warning, "[%s]: GetTokenAndSignatureResultSize failed: %ls", __FUNCTION__, *Error.GetLogString())
235   Вызывает InAsyncOp.SetError(MoveTemp(Error))
236   Завершает вызов без значения
239 Объявляет — TArray<uint8> BufferArray;
240 Вызывает BufferArray.Reserve(ResultSize)
241 Объявляет — XUserGetTokenAndSignatureUtf16Data* ResultData = nullptr;
243 Записывает в Result значение XUserGetTokenAndSignatureUtf16Result( *AsyncBlock, ResultSize, BufferArray.GetData(), &ResultData, nullptr)
249 Если (Result != S_OK)
251   Объявляет — FOnlineError Error = Errors::FromHRESULT(Result);
252   Вызывает UE_LOGF(LogOnlineServices, Warning, "[%s]: GetTokenAndSignatureResult failed: %ls", __FUNCTION__, *Error.GetLogString())
253   Вызывает InAsyncOp.SetError(MoveTemp(Error))
254   Завершает вызов без значения
257 Объявляет — FExternalAuthToken ExternalAuthToken;
258 Записывает в ExternalAuthToken.Type значение ExternalLoginType::XblXstsToken
259 Записывает в ExternalAuthToken.Data значение ResultData->token
260 Вызывает InAsyncOp.SetResult(FAuthQueryExternalAuthToken::Result{ MoveTemp(ExternalAuthToken) })
```

<a id="sym-538224"></a>

## UE::Online::FAuthXbl::GetAccountInfoRegistry

Plugins/Online/Microsoft/OnlineServicesXbl/Source/Private/Online/AuthXbl.cpp, строка 268 · function

```
const FAccountInfoRegistry & UE::Online::FAuthXbl::GetAccountInfoRegistry() const
```

Границы Ctags · строки 268–271

```
270 Возвращает AccountInfoRegistry
```

<a id="sym-538225"></a>

## UE::Online::FAuthXbl::InitializeUsers

Plugins/Online/Microsoft/OnlineServicesXbl/Source/Private/Online/AuthXbl.cpp, строка 273 · function

```
void UE::Online::FAuthXbl::InitializeUsers()
```

AST · строки 273–285

```
276 Объявляет — TArray<FPlatformUserId> Users;
277 Вызывает IPlatformInputDeviceMapper::Get().GetAllActiveUsers(Users)
278 Вызывает Algo::ForEach(Users, [&](FPlatformUserId PlatformUserId) { AccountInfoRegistry.FindOrCreate(PlatformUserId, static_cast<FOnlineServicesXbl&>(Services)); })
284 Вызывает IPlatformInputDeviceMapper::Get().GetOnInputDeviceConnectionChange().AddRaw(this, &FAuthXbl::OnInputDeviceConnectionChange)
```

<a id="sym-538226"></a>

## UE::Online::FAuthXbl::InitializeUsers::__anon279a66740602

Plugins/Online/Microsoft/OnlineServicesXbl/Source/Private/Online/AuthXbl.cpp, строка 279 · function

```
UE::Online::FAuthXbl::InitializeUsers::__anon279a66740602(FPlatformUserId PlatformUserId)
```

Лямбда AST · строки 279–281

```
278 Захват лямбды — [&]
280 Вызывает AccountInfoRegistry.FindOrCreate(PlatformUserId, static_cast<FOnlineServicesXbl&>(Services))
```

<a id="sym-538227"></a>

## UE::Online::FAuthXbl::UninitializeUsers

Plugins/Online/Microsoft/OnlineServicesXbl/Source/Private/Online/AuthXbl.cpp, строка 287 · function

```
void UE::Online::FAuthXbl::UninitializeUsers()
```

AST · строки 287–290

```
289 Вызывает IPlatformInputDeviceMapper::Get().GetOnInputDeviceConnectionChange().RemoveAll(this)
```

<a id="sym-538228"></a>

## UE::Online::FAuthXbl::OnInputDeviceConnectionChange

Plugins/Online/Microsoft/OnlineServicesXbl/Source/Private/Online/AuthXbl.cpp, строка 292 · function

```
void UE::Online::FAuthXbl::OnInputDeviceConnectionChange(EInputDeviceConnectionState NewConnectionState,FPlatformUserId PlatformUserId,FInputDeviceId InputDeviceId)
```

AST · строки 292–303

```
295 Если (NewConnectionState == EInputDeviceConnectionState::Connected && PlatformUserId != PLATFORMUSERID_NONE && !AccountInfoRegistry.Find(PlatformUserId))
297   Объявляет — TSharedPtr<FAccountInfoXbl> AccountInfo = AccountInfoRegistry.FindOrCreate(PlatformUserId, static_cast<FOnlineServicesXbl&>(Services));
298   Если ( AccountInfo.IsValid())
300     Вызывает OnAuthLoginStatusChangedEvent.Broadcast(FAuthLoginStatusChanged{ AccountInfo.ToSharedRef(), ELoginStatus::LoggedIn })
```

<a id="sym-538229"></a>

## UE::Online::FOnlineAccountIdRegistryXbl::Get

Plugins/Online/Microsoft/OnlineServicesXbl/Source/Private/Online/AuthXbl.cpp, строка 306 · function

```
FOnlineAccountIdRegistryXbl & UE::Online::FOnlineAccountIdRegistryXbl::Get()
```

Границы Ctags · строки 306–310

```
308 Объявляет — static FOnlineAccountIdRegistryXbl Instance;
309 Возвращает Instance
```

<a id="sym-538230"></a>

## UE::Online::FOnlineAccountIdRegistryXbl::Find

Plugins/Online/Microsoft/OnlineServicesXbl/Source/Private/Online/AuthXbl.cpp, строка 312 · function

```
FAccountId UE::Online::FOnlineAccountIdRegistryXbl::Find(const uint64 XUID) const
```

AST · строки 312–317

```
314 Объявляет — const FReadScopeLock ReadLock(Lock);
315 Объявляет — const FOnlineAccountIdXbl* Entry = FindNoLock(XUID);
316 Возвращает Entry ? Entry->AccountId : FAccountId()
```

<a id="sym-538231"></a>

## UE::Online::FOnlineAccountIdRegistryXbl::Find

Plugins/Online/Microsoft/OnlineServicesXbl/Source/Private/Online/AuthXbl.cpp, строка 319 · function

```
uint64 UE::Online::FOnlineAccountIdRegistryXbl::Find(const FAccountId & AccountId) const
```

AST · строки 319–324

```
321 Объявляет — const FReadScopeLock ReadLock(Lock);
322 Объявляет — const FOnlineAccountIdXbl* Entry = FindNoLock(AccountId);
323 Возвращает Entry ? Entry->XUID : 0
```

<a id="sym-538232"></a>

## UE::Online::FOnlineAccountIdRegistryXbl::FindNoLock

Plugins/Online/Microsoft/OnlineServicesXbl/Source/Private/Online/AuthXbl.cpp, строка 326 · function

```
const FOnlineAccountIdXbl * UE::Online::FOnlineAccountIdRegistryXbl::FindNoLock(const FAccountId & AccountId) const
```

AST · строки 326–333

```
328 Если (AccountId.IsValid() && AccountId.GetOnlineServicesType() == EOnlineServices::Xbox && AccountId.GetHandle() <= (uint32)Ids.Num())
330   Возвращает &Ids[AccountId.GetHandle()-1]
332 Возвращает nullptr
```

<a id="sym-538233"></a>

## UE::Online::FOnlineAccountIdRegistryXbl::FindNoLock

Plugins/Online/Microsoft/OnlineServicesXbl/Source/Private/Online/AuthXbl.cpp, строка 335 · function

```
const FOnlineAccountIdXbl * UE::Online::FOnlineAccountIdRegistryXbl::FindNoLock(const uint64 XUID) const
```

AST · строки 335–339

```
337 Объявляет — FOnlineAccountIdXbl* const* Entry = XUIDIndex.Find(XUID);
338 Возвращает Entry ? *Entry : nullptr
```

<a id="sym-538234"></a>

## UE::Online::FOnlineAccountIdRegistryXbl::FindOrAddAccountId

Plugins/Online/Microsoft/OnlineServicesXbl/Source/Private/Online/AuthXbl.cpp, строка 342 · function

```
FAccountId UE::Online::FOnlineAccountIdRegistryXbl::FindOrAddAccountId(const uint64 XUID)
```

AST · строки 342–368

```
346 Объявляет — FReadScopeLock ReadLock(Lock);
347 Если (const FOnlineAccountIdXbl* ExistingAccountId = FindNoLock(XUID))
349   Возвращает ExistingAccountId->AccountId
355 Объявляет — FWriteScopeLock WriteLock(Lock);
356 Если (const FOnlineAccountIdXbl* ExistingAccountId = FindNoLock(XUID))
358   Возвращает ExistingAccountId->AccountId
361 Объявляет — FOnlineAccountIdXbl& Id = Ids.Emplace_GetRef();
362 Записывает в Id.XUID значение XUID
363 Записывает в Id.AccountId значение FAccountId(EOnlineServices::Xbox, Ids.Num())
365 Вызывает XUIDIndex.Add(XUID, &Id)
366 Возвращает Id.AccountId
```

<a id="sym-538235"></a>

## UE::Online::FOnlineAccountIdRegistryXbl::ToString

Plugins/Online/Microsoft/OnlineServicesXbl/Source/Private/Online/AuthXbl.cpp, строка 370 · function

```
FString UE::Online::FOnlineAccountIdRegistryXbl::ToString(const FAccountId & AccountId) const
```

AST · строки 370–380

```
372 Объявляет — const FReadScopeLock ReadLock(Lock);
373 Если (const FOnlineAccountIdXbl* Id = FindNoLock(AccountId))
375   Возвращает FString::Printf(TEXT("%llu"), Id->XUID)
379 Возвращает FString(TEXT("<invalid>"))
```

<a id="sym-538236"></a>

## UE::Online::FOnlineAccountIdRegistryXbl::ToLogString

Plugins/Online/Microsoft/OnlineServicesXbl/Source/Private/Online/AuthXbl.cpp, строка 382 · function

```
FString UE::Online::FOnlineAccountIdRegistryXbl::ToLogString(const FAccountId & AccountId) const
```

Возвращает результат ToString с аргументами AccountId. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 382–385

```
384 Возвращает ToString(AccountId)
```

<a id="sym-538237"></a>

## UE::Online::FOnlineAccountIdRegistryXbl::ToReplicationData

Plugins/Online/Microsoft/OnlineServicesXbl/Source/Private/Online/AuthXbl.cpp, строка 387 · function

```
TArray<uint8> UE::Online::FOnlineAccountIdRegistryXbl::ToReplicationData(const FAccountId & AccountId) const
```

AST · строки 387–399

```
389 Объявляет — const FReadScopeLock ReadLock(Lock);
390 Если (const FOnlineAccountIdXbl* Id = FindNoLock(AccountId))
392   Объявляет — TArray<uint8> ReplicationData;
393   Вызывает ReplicationData.SetNumUninitialized(OnlineIdXblBufferLength)
394   Записывает в *reinterpret_cast<uint64*>(ReplicationData.GetData()) значение Id->XUID
395   Возвращает ReplicationData
398 Возвращает TArray<uint8>()
```

<a id="sym-538238"></a>

## UE::Online::FOnlineAccountIdRegistryXbl::FromReplicationData

Plugins/Online/Microsoft/OnlineServicesXbl/Source/Private/Online/AuthXbl.cpp, строка 401 · function

```
FAccountId UE::Online::FOnlineAccountIdRegistryXbl::FromReplicationData(const TArray<uint8> & ReplicationData)
```

AST · строки 401–410

```
403 Если (ReplicationData.Num() == OnlineIdXblBufferLength)
405   Объявляет — uint64 XUID = *reinterpret_cast<const uint64*>(ReplicationData.GetData());
406   Возвращает FindOrAddAccountId(XUID)
409 Возвращает FAccountId()
```

<a id="sym-538239"></a>

## UE::Online::FOnlineAccountIdRegistryXbl::FromStringData

Plugins/Online/Microsoft/OnlineServicesXbl/Source/Private/Online/AuthXbl.cpp, строка 412 · function

```
FAccountId UE::Online::FOnlineAccountIdRegistryXbl::FromStringData(const FString & StringData)
```

AST · строки 412–421

```
414 Если (!StringData.IsEmpty())
416   Объявляет — uint64 XUID = FCString::Strtoui64(*StringData, NULL, 10);
417   Возвращает FindOrAddAccountId(XUID)
420 Возвращает FAccountId()
```

<a id="sym-538240"></a>

## UE::Online::XStoreProductToFEntitlement

Plugins/Online/Microsoft/OnlineServicesXbl/Source/Private/Online/CommerceXbl.cpp, строка 34 · function

```
FEntitlement UE::Online::XStoreProductToFEntitlement(const XStoreProduct * Product,uint64 XUID)
```

AST · строки 34–83

```
36 Объявляет — FEntitlement NewEntitlement;
38 Ветка препроцессора — #if DEBUG_LOG_GDK_STORE_ITEMS && !UE_BUILD_SHIPPING
39   Вызывает UE_LOGF(LogOnlineServices, Log, "ProductDetails: %ls = %ls", TEXT("storeId"), Product->storeId ? UTF8_TO_TCHAR(Product->storeId) : TEXT(""))
40   Вызывает UE_LOGF(LogOnlineServices, Log, "ProductDetails: %ls = %ls", TEXT("title"), Product->title ? UTF8_TO_TCHAR(Product->title) : TEXT(""))
41   Вызывает UE_LOGF(LogOnlineServices, Log, "ProductDetails: %ls = %ls", TEXT("description"), Product->description ? UTF8_TO_TCHAR(Product->description) : TEXT(""))
42   Вызывает UE_LOGF(LogOnlineServices, Log, "ProductDetails: %ls = %ls", TEXT("language"), Product->language ? UTF8_TO_TCHAR(Product->language) : TEXT(""))
43   Вызывает UE_LOGF(LogOnlineServices, Log, "ProductDetails: %ls = %ls", TEXT("inAppOfferToken"), Product->inAppOfferToken ? UTF8_TO_TCHAR(Product->inAppOfferToken) : TEXT(""))
44   Вызывает UE_LOGF(LogOnlineServices, Log, "ProductDetails: %ls = %ls", TEXT("linkUri"), Product->linkUri ? UTF8_TO_TCHAR(Product->linkUri) : TEXT(""))
45   Вызывает UE_LOGF(LogOnlineServices, Log, "ProductDetails: %ls = %ld", TEXT("productKind"), Product->productKind)
46   Вызывает UE_LOGF(LogOnlineServices, Log, "ProductDetails: %ls = %ls", TEXT("hasDigitalDownload"), *LexToString(Product->hasDigitalDownload))
47   Вызывает UE_LOGF(LogOnlineServices, Log, "ProductDetails: %ls = %ls", TEXT("isInUserCollection"), *LexToString(Product->isInUserCollection))
49 Записывает в NewEntitlement.ProductId значение FString(UTF8_TO_TCHAR(Product->storeId))
52 Объявляет — const XStoreCollectionData* CollectionData = nullptr;
53 Цикл — for (uint32_t SkuIndex = 0; SkuIndex < Product->skusCount; ++SkuIndex)
55   Объявляет — const XStoreSku& Sku = Product->skus[SkuIndex];
56   Если (Sku.isInUserCollection)
58     Записывает в CollectionData значение &Sku.collectionData
59     Выходит из ближайшего цикла или switch — break;
63 Вызывает check(CollectionData)
66 Если (static_cast<uint32>(Product->productKind & XStoreProductKind::Pass) != 0)
69   Записывает в NewEntitlement.EntitlementId значение FString::Printf(TEXT("%lld:%s:%lld"), XUID, *NewEntitlement.ProductId, CollectionData->acquiredDate)
71 Иначе
74   Записывает в NewEntitlement.EntitlementId значение FString::Printf(TEXT("%s:%d:%s"), *NewEntitlement.ProductId, CollectionData->quantity, *FGuid::NewGuid().ToString())
77 Записывает в NewEntitlement.AcquiredDate значение FDateTime::FromUnixTimestamp(CollectionData->acquiredDate)
78 Записывает в NewEntitlement.ExpiryDate значение FDateTime::FromUnixTimestamp(CollectionData->endDate)
79 Записывает в NewEntitlement.Quantity значение CollectionData->quantity
80 Записывает в NewEntitlement.bRedeemed значение false
82 Возвращает NewEntitlement
```

<a id="sym-538241"></a>

## UE::Online::XStoreProductToFOffer

Plugins/Online/Microsoft/OnlineServicesXbl/Source/Private/Online/CommerceXbl.cpp, строка 85 · function

```
FOffer UE::Online::XStoreProductToFOffer(const XStoreProduct * Product)
```

AST · строки 85–129

```
87 Объявляет — FOffer NewOffer;
89 Ветка препроцессора — #if DEBUG_LOG_GDK_STORE_ITEMS && !UE_BUILD_SHIPPING
90   Вызывает UE_LOGF(LogOnlineServices, Log, "ProductDetails: %ls = %ls", TEXT("storeId"), Product->storeId ? UTF8_TO_TCHAR(Product->storeId) : TEXT(""))
91   Вызывает UE_LOGF(LogOnlineServices, Log, "ProductDetails: %ls = %ls", TEXT("title"), Product->title ? UTF8_TO_TCHAR(Product->title) : TEXT(""))
92   Вызывает UE_LOGF(LogOnlineServices, Log, "ProductDetails: %ls = %ls", TEXT("description"), Product->description ? UTF8_TO_TCHAR(Product->description) : TEXT(""))
93   Вызывает UE_LOGF(LogOnlineServices, Log, "ProductDetails: %ls = %ls", TEXT("language"), Product->language ? UTF8_TO_TCHAR(Product->language) : TEXT(""))
94   Вызывает UE_LOGF(LogOnlineServices, Log, "ProductDetails: %ls = %ls", TEXT("inAppOfferToken"), Product->inAppOfferToken ? UTF8_TO_TCHAR(Product->inAppOfferToken) : TEXT(""))
95   Вызывает UE_LOGF(LogOnlineServices, Log, "ProductDetails: %ls = %ls", TEXT("linkUri"), Product->linkUri ? UTF8_TO_TCHAR(Product->linkUri) : TEXT(""))
96   Вызывает UE_LOGF(LogOnlineServices, Log, "ProductDetails: %ls = %ld", TEXT("productKind"), Product->productKind)
97   Вызывает UE_LOGF(LogOnlineServices, Log, "ProductDetails: %ls = %ls", TEXT("hasDigitalDownload"), *LexToString(Product->hasDigitalDownload))
98   Вызывает UE_LOGF(LogOnlineServices, Log, "ProductDetails: %ls = %ls", TEXT("isInUserCollection"), *LexToString(Product->isInUserCollection))
101 Записывает в NewOffer.OfferId значение FString(UTF8_TO_TCHAR(Product->storeId))
103 Записывает в NewOffer.Title значение FText::FromString(FString(UTF8_TO_TCHAR(Product->title)))
104 Записывает в NewOffer.Description значение FText::FromString(FString(UTF8_TO_TCHAR(Product->description)))
105 Записывает в NewOffer.LongDescription значение NewOffer.Description
107 Записывает в NewOffer.FormattedRegularPrice значение FText::FromString(FString(UTF8_TO_TCHAR(Product->price.formattedBasePrice)))
108 Записывает в NewOffer.RegularPrice значение Product->price.basePrice
110 Записывает в NewOffer.FormattedPrice значение FText::FromString(FString(UTF8_TO_TCHAR(Product->price.formattedPrice)))
112 Записывает в NewOffer.CurrencyCode значение FString(FString(UTF8_TO_TCHAR(Product->price.currencyCode)))
114 Объявляет — const FCulture& Culture = *FInternationalization::Get().GetCurrentCulture();
116 Объявляет — const FDecimalNumberFormattingRules& FormattingRules = Culture.GetCurrencyFormattingRules(NewOffer.CurrencyCode);
117 Объявляет — const FNumberFormattingOptions& FormattingOptions = FormattingRules.CultureDefaultFormattingOptions;
119 Объявляет — const double ValueAsDouble = static_cast<double>(Product->price.price) * static_cast<double>(FMath::Pow(10.0f, FormattingOptions.MaximumFractionalDigits));
120 Записывает в NewOffer.Price значение FMath::RoundToInt(ValueAsDouble)
122 Записывает в NewOffer.PriceDecimalPoint значение FormattingOptions.MinimumFractionalDigits
124 Если (Product->price.isOnSale)
126   Записывает в NewOffer.ExpirationDate значение FDateTime::FromUnixTimestamp(Product->price.saleEndDate)
128 Возвращает NewOffer
```

<a id="sym-538242"></a>

## UE::Online::FCommerceXbl::FCommerceXbl

Plugins/Online/Microsoft/OnlineServicesXbl/Source/Private/Online/CommerceXbl.cpp, строка 132 · function

```
UE::Online::FCommerceXbl::FCommerceXbl(FOnlineServicesXbl & InServices)
```

AST · строки 132–135

```
133 Инициализирует — : Super(InServices)
134 Пустое тело функции.
```

<a id="sym-538243"></a>

## UE::Online::FCommerceXbl::Initialize

Plugins/Online/Microsoft/OnlineServicesXbl/Source/Private/Online/CommerceXbl.cpp, строка 137 · function

```
void UE::Online::FCommerceXbl::Initialize()
```

AST · строки 137–141

```
139 Вызывает Super::Initialize()
140 Вызывает FCoreDelegates::ApplicationWillEnterBackgroundDelegate.AddRaw(this, &FCommerceXbl::HandleSuspend)
```

<a id="sym-538244"></a>

## UE::Online::FCommerceXbl::Shutdown

Plugins/Online/Microsoft/OnlineServicesXbl/Source/Private/Online/CommerceXbl.cpp, строка 143 · function

```
void UE::Online::FCommerceXbl::Shutdown()
```

AST · строки 143–147

```
145 Вызывает FCoreDelegates::ApplicationWillEnterBackgroundDelegate.RemoveAll(this)
146 Вызывает Super::Shutdown()
```

<a id="sym-538245"></a>

## UE::Online::FCommerceXbl::ParseProducts

Plugins/Online/Microsoft/OnlineServicesXbl/Source/Private/Online/CommerceXbl.cpp, строка 149 · function

```
bool UE::Online::FCommerceXbl::ParseProducts(FAccountId LocalAccountId,XStoreProductQueryHandle ProductQueryHandle,TArray<FOfferId> * OfferIds)
```

AST · строки 149–178

```
151 Объявляет — TArray<FOffer> FoundOffers;
152 Объявляет — HRESULT Result = XStoreEnumerateProductsQuery(ProductQueryHandle, &FoundOffers, [](const XStoreProduct* Product, void* Context) { TArray<FOffer>* FoundOffers = static_cast<TArray<FOffer>*>(Context); if (Product) { FoundOffers->Emplace(XStoreProductToFOffer(Product)); } return true; });
162 Если (FAILED(Result))
164   Возвращает false
166 Объявляет — FScopeLock ScopeLock(&CachedOffersLock);
168 Перебор — for (FOffer& Found : FoundOffers)
170   Если (OfferIds)
172     Вызывает OfferIds->Add(Found.OfferId)
174   Вызывает CachedOffers.FindOrAdd(LocalAccountId).Emplace(Found.OfferId, Found)
177 Возвращает true
```

<a id="sym-538246"></a>

## UE::Online::FCommerceXbl::ParseProducts::__anon8f52528d0102

Plugins/Online/Microsoft/OnlineServicesXbl/Source/Private/Online/CommerceXbl.cpp, строка 153 · function

```
UE::Online::FCommerceXbl::ParseProducts::__anon8f52528d0102(const XStoreProduct* Product, void* Context)
```

Лямбда AST · строки 153–161

```
152 Захват лямбды — []
154 Объявляет — TArray<FOffer>* FoundOffers = static_cast<TArray<FOffer>*>(Context);
156 Если (Product)
158   Вызывает FoundOffers->Emplace(XStoreProductToFOffer(Product))
160 Возвращает true
```

<a id="sym-538247"></a>

## UE::Online::FCommerceXbl::QueryOffers

Plugins/Online/Microsoft/OnlineServicesXbl/Source/Private/Online/CommerceXbl.cpp, строка 181 · function

```
TOnlineAsyncOpHandle<FCommerceQueryOffers> UE::Online::FCommerceXbl::QueryOffers(FCommerceQueryOffers::Params && InParams)
```

AST · строки 181–336

```
183 Объявляет — TOnlineAsyncOpRef<FCommerceQueryOffers> Op = GetJoinableOp<FCommerceQueryOffers>(MoveTemp(InParams));
184 Если (Op->IsReady())
186   Возвращает Op->GetHandle()
190 Объявляет — const FCommerceQueryOffers::Params& Params = Op->GetParams();
191 Если (!Params.LocalAccountId.IsValid())
193   Вызывает Op->SetError(Errors::InvalidParams())
194   Возвращает Op->GetHandle()
197 Вызывает Op->Then([this](TOnlineAsyncOp<FCommerceQueryOffers>& Op) { TSharedRef<TPromise<void>> Promise = MakeShared<TPromise<void>>(); TFuture<void> Future = Promise->GetFuture(); const FCommerceQueryOffers::Params& Params = Op.GetParams(); uint64 LocalXUID = FOnlineAccountIdRegistryXbl::Get().Find(Params.LocalAccountId); FGDKUserHandle GDKUserHandle = IGDKRuntimeModule::Get().GetUserHandleByXUserId(LocalXUID); XStoreContextHandle StoreContextHandle = GetStoreContextHandle(GDKUserHandle); TSharedRef<FGDKAsyncBlock> AsyncBlock = MakeShared<FGDKAsyncBlock>(nullptr, [Promise, WeakOperation = TWeakPtr<TOnlineAsyncOp<FCommerceQueryOffers>>(Op.AsShared())](class FGDKAsyncBlock* Block) { TSharedPtr<TOnlineAsyncOp<FCommerceQueryOffers>> Op = WeakOperation.Pin(); if (Op) { HRESULT Result = Block->GetStatus(); if (FAILED(Result)) { FOnlineError Error = Errors::FromHRESULT(Result); UE_LOGF(LogOnlineServices, Warning, "[%s]: Failed to query products. Error %ls", __FUNCTION__, *Error.GetLogString()); Op->SetError(MoveTemp(Error)); } } else { UE_LOGF(LogOnlineServices, Warning, "[%s]: Opertion removed before async return.", __FUNCTION__); } Promise->EmplaceValue(); }); Op.Data.Set<TSharedRef<FGDKAsyncBlock>>(UE_XBL_ASYNC_BLOCK_KEY_NAME, AsyncBlock); HRESULT Result = XStoreQueryAssociatedProductsAsync(StoreContextHandle, AllProductKinds, UINT32_MAX, *AsyncBlock); if (FAILED(Result)) { FOnlineError Error = Errors::FromHRESULT(Result); UE_LOGF(LogOnlineServices, Warning, "[%s]: Failed to query products. Error %ls", __FUNCTION__, *Error.GetLogString()); Promise->EmplaceValue(); Op.SetError(MoveTemp(Error)); return Future; } return Future; }, FOnlineAsyncExecutionPolicy::RunOnThreadPool()).Then([this](TOnlineAsyncOp<FCommerceQueryOffers>& Op) { const TSharedRef<FGDKAsyncBlock>& AsyncBlock = GetOpDataChecked<TSharedRef<FGDKAsyncBlock>>(Op, UE_XBL_ASYNC_BLOCK_KEY_NAME); XStoreProductQueryHandle ProductQueryHandle = nullptr; HRESULT Result = XStoreQueryAssociatedProductsResult(*AsyncBlock, &ProductQueryHandle); if (FAILED(Result)) { FOnlineError Error = Errors::FromHRESULT(Result); UE_LOGF(LogOnlineServices, Warning, "[%s]: QueryProducts failed. Error %ls", __FUNCTION__, *Error.GetLogString()); Op.SetError(MoveTemp(Error)); return; } const FCommerceQueryOffers::Params& Params = Op.GetParams(); if (!ParseProducts(Params.LocalAccountId, ProductQueryHandle, nullptr)) { XStoreCloseProductsQueryHandle(ProductQueryHandle); FOnlineError Error = Errors::FromHRESULT(Result); UE_LOGF(LogOnlineServices, Warning, "[%s]: QueryProducts failed to enumerate products. Error %ls", __FUNCTION__, *Error.GetLogString()); Op.SetError(MoveTemp(Error)); return; } if (!XStoreProductsQueryHasMorePages(ProductQueryHandle)) { XStoreCloseProductsQueryHandle(ProductQueryHandle); Op.SetResult({ }); } else { Op.Data.Set<XStoreProductQueryHandle>(UE_XBL_PRODUCT_KEY_NAME, ProductQueryHandle); } }).Then([this](TOnlineAsyncOp<FCommerceQueryOffers>& Op) mutable { XStoreProductQueryHandle ProductQueryHandle = GetOpDataChecked<XStoreProductQueryHandle>(Op, UE_XBL_PRODUCT_KEY_NAME); TSharedRef<TPromise<TContinuationResult<void>>> Promise = MakeShared<TPromise<TContinuationResult<void>>>(); TFuture<TContinuationResult<void>> Future = Promise->GetFuture(); if (!XStoreProductsQueryHasMorePages(ProductQueryHandle)) { XStoreCloseProductsQueryHandle(ProductQueryHandle); Op.SetResult({ }); Promise->EmplaceValue(TContinuationResult<void>::Complete()); return Future; } TSharedRef<FGDKAsyncBlock> AsyncBlock = MakeShared<FGDKAsyncBlock>(nullptr, [this, Promise, WeakOperation = TWeakPtr<TOnlineAsyncOp<FCommerceQueryOffers>>(Op.AsShared())](class FGDKAsyncBlock* Block) { TSharedPtr<TOnlineAsyncOp<FCommerceQueryOffers>> Op = WeakOperation.Pin(); if (Op && Block) { XStoreProductQueryHandle ProductQueryHandle = nullptr; const FCommerceQueryOffers::Params& Params = Op->GetParams(); HRESULT Result = XStoreProductsQueryNextPageResult(*Block, &ProductQueryHandle); if (FAILED(Result) || !ParseProducts(Params.LocalAccountId, ProductQueryHandle, nullptr)) { FOnlineError Error = Errors::FromHRESULT(Result); UE_LOGF(LogOnlineServices, Warning, "[%s]: Failed to query products. Error %ls", __FUNCTION__, *Error.GetLogString()); Promise->EmplaceValue(TContinuationResult<void>::Complete()); Op->SetError(MoveTemp(Error)); } else { Op->Data.Set<XStoreProductQueryHandle>(UE_XBL_PRODUCT_KEY_NAME, ProductQueryHandle); } } else { UE_LOGF(LogOnlineServices, Warning, "[%s]: Opertion removed before async return.", __FUNCTION__); } Promise->EmplaceValue(TContinuationResult<void>::Repeat()); }); Op.Data.Set<TSharedRef<FGDKAsyncBlock>>(UE_XBL_ASYNC_BLOCK_KEY_NAME, AsyncBlock); HRESULT Result = XStoreProductsQueryNextPageAsync(ProductQueryHandle, *AsyncBlock); if (FAILED(Result)) { Promise->EmplaceValue(TContinuationResult<void>::Complete()); FOnlineError Error = Errors::FromHRESULT(Result); UE_LOGF(LogOnlineServices, Warning, "[%s]: QueryProducts failed. Error %ls", __FUNCTION__, *Error.GetLogString()); Op.SetError(MoveTemp(Error)); } XStoreCloseProductsQueryHandle(ProductQueryHandle); return Future; },FOnlineAsyncExecutionPolicy::RunOnThreadPool())
331 Вызывает Op->Enqueue(Services.GetParallelQueue())
335 Возвращает Op->GetHandle()
```

<a id="sym-538248"></a>

## UE::Online::FCommerceXbl::QueryOffers::__anon8f52528d0202

Plugins/Online/Microsoft/OnlineServicesXbl/Source/Private/Online/CommerceXbl.cpp, строка 198 · function

```
UE::Online::FCommerceXbl::QueryOffers::__anon8f52528d0202(TOnlineAsyncOp<FCommerceQueryOffers>& Op)
```

Лямбда AST · строки 198–241

```
197 Захват лямбды — [this]
199 Объявляет — TSharedRef<TPromise<void>> Promise = MakeShared<TPromise<void>>();
200 Объявляет — TFuture<void> Future = Promise->GetFuture();
201 Объявляет — const FCommerceQueryOffers::Params& Params = Op.GetParams();
203 Объявляет — uint64 LocalXUID = FOnlineAccountIdRegistryXbl::Get().Find(Params.LocalAccountId);
204 Объявляет — FGDKUserHandle GDKUserHandle = IGDKRuntimeModule::Get().GetUserHandleByXUserId(LocalXUID);
206 Объявляет — XStoreContextHandle StoreContextHandle = GetStoreContextHandle(GDKUserHandle);
208 Объявляет — TSharedRef<FGDKAsyncBlock> AsyncBlock = MakeShared<FGDKAsyncBlock>(nullptr, [Promise, WeakOperation = TWeakPtr<TOnlineAsyncOp<FCommerceQueryOffers>>(Op.AsShared())](class FGDKAsyncBlock* Block) { TSharedPtr<TOnlineAsyncOp<FCommerceQueryOffers>> Op = WeakOperation.Pin(); if (Op) { HRESULT Result = Block->GetStatus(); if (FAILED(Result)) { FOnlineError Error = Errors::FromHRESULT(Result); UE_LOGF(LogOnlineServices, Warning, "[%s]: Failed to query products. Error %ls", __FUNCTION__, *Error.GetLogString()); Op->SetError(MoveTemp(Error)); } } else { UE_LOGF(LogOnlineServices, Warning, "[%s]: Opertion removed before async return.", __FUNCTION__); } Promise->EmplaceValue(); });
228 Вызывает Op.Data.Set<TSharedRef<FGDKAsyncBlock>>(UE_XBL_ASYNC_BLOCK_KEY_NAME, AsyncBlock)
230 Объявляет — HRESULT Result = XStoreQueryAssociatedProductsAsync(StoreContextHandle, AllProductKinds, UINT32_MAX, *AsyncBlock);
231 Если (FAILED(Result))
233   Объявляет — FOnlineError Error = Errors::FromHRESULT(Result);
234   Вызывает UE_LOGF(LogOnlineServices, Warning, "[%s]: Failed to query products. Error %ls", __FUNCTION__, *Error.GetLogString())
235   Вызывает Promise->EmplaceValue()
236   Вызывает Op.SetError(MoveTemp(Error))
237   Возвращает Future
239 Возвращает Future
```

<a id="sym-538249"></a>

## UE::Online::FCommerceXbl::QueryOffers::__anon8f52528d0202::__anon8f52528d0302

Plugins/Online/Microsoft/OnlineServicesXbl/Source/Private/Online/CommerceXbl.cpp, строка 210 · function

```
UE::Online::FCommerceXbl::QueryOffers::__anon8f52528d0202::__anon8f52528d0302(class FGDKAsyncBlock* Block)
```

Лямбда AST · строки 210–227

```
209 Захват лямбды — [Promise, WeakOperation = TWeakPtr<TOnlineAsyncOp<FCommerceQueryOffers>>(Op.AsShared())]
211 Объявляет — TSharedPtr<TOnlineAsyncOp<FCommerceQueryOffers>> Op = WeakOperation.Pin();
212 Если (Op)
214   Объявляет — HRESULT Result = Block->GetStatus();
215   Если (FAILED(Result))
217     Объявляет — FOnlineError Error = Errors::FromHRESULT(Result);
218     Вызывает UE_LOGF(LogOnlineServices, Warning, "[%s]: Failed to query products. Error %ls", __FUNCTION__, *Error.GetLogString())
219     Вызывает Op->SetError(MoveTemp(Error))
222 Иначе
224   Вызывает UE_LOGF(LogOnlineServices, Warning, "[%s]: Opertion removed before async return.", __FUNCTION__)
226 Вызывает Promise->EmplaceValue()
```

<a id="sym-538250"></a>

## UE::Online::FCommerceXbl::QueryOffers::__anon8f52528d0402

Plugins/Online/Microsoft/OnlineServicesXbl/Source/Private/Online/CommerceXbl.cpp, строка 242 · function

```
UE::Online::FCommerceXbl::QueryOffers::__anon8f52528d0402(TOnlineAsyncOp<FCommerceQueryOffers>& Op)
```

Лямбда AST · строки 242–278

```
241 Захват лямбды — [this]
243 Объявляет — const TSharedRef<FGDKAsyncBlock>& AsyncBlock = GetOpDataChecked<TSharedRef<FGDKAsyncBlock>>(Op, UE_XBL_ASYNC_BLOCK_KEY_NAME);
245 Объявляет — XStoreProductQueryHandle ProductQueryHandle = nullptr;
246 Объявляет — HRESULT Result = XStoreQueryAssociatedProductsResult(*AsyncBlock, &ProductQueryHandle);
248 Если (FAILED(Result))
250   Объявляет — FOnlineError Error = Errors::FromHRESULT(Result);
251   Вызывает UE_LOGF(LogOnlineServices, Warning, "[%s]: QueryProducts failed. Error %ls", __FUNCTION__, *Error.GetLogString())
252   Вызывает Op.SetError(MoveTemp(Error))
253   Завершает вызов без значения
256 Объявляет — const FCommerceQueryOffers::Params& Params = Op.GetParams();
259 Если (!ParseProducts(Params.LocalAccountId, ProductQueryHandle, nullptr))
261   Вызывает XStoreCloseProductsQueryHandle(ProductQueryHandle)
262   Объявляет — FOnlineError Error = Errors::FromHRESULT(Result);
263   Вызывает UE_LOGF(LogOnlineServices, Warning, "[%s]: QueryProducts failed to enumerate products. Error %ls", __FUNCTION__, *Error.GetLogString())
264   Вызывает Op.SetError(MoveTemp(Error))
265   Завершает вызов без значения
268 Если (!XStoreProductsQueryHasMorePages(ProductQueryHandle))
270   Вызывает XStoreCloseProductsQueryHandle(ProductQueryHandle)
271   Вызывает Op.SetResult({ })
273 Иначе
275   Вызывает Op.Data.Set<XStoreProductQueryHandle>(UE_XBL_PRODUCT_KEY_NAME, ProductQueryHandle)
```

<a id="sym-538251"></a>

## UE::Online::FCommerceXbl::QueryOffers::__anon8f52528d0502

Plugins/Online/Microsoft/OnlineServicesXbl/Source/Private/Online/CommerceXbl.cpp, строка 279 · function

```
UE::Online::FCommerceXbl::QueryOffers::__anon8f52528d0502(TOnlineAsyncOp<FCommerceQueryOffers>& Op)
```

Лямбда AST · строки 279–330

```
278 Захват лямбды — [this]
280 Объявляет — XStoreProductQueryHandle ProductQueryHandle = GetOpDataChecked<XStoreProductQueryHandle>(Op, UE_XBL_PRODUCT_KEY_NAME);
281 Объявляет — TSharedRef<TPromise<TContinuationResult<void>>> Promise = MakeShared<TPromise<TContinuationResult<void>>>();
282 Объявляет — TFuture<TContinuationResult<void>> Future = Promise->GetFuture();
283 Если (!XStoreProductsQueryHasMorePages(ProductQueryHandle))
285   Вызывает XStoreCloseProductsQueryHandle(ProductQueryHandle)
286   Вызывает Op.SetResult({ })
287   Вызывает Promise->EmplaceValue(TContinuationResult<void>::Complete())
288   Возвращает Future
291 Объявляет — TSharedRef<FGDKAsyncBlock> AsyncBlock = MakeShared<FGDKAsyncBlock>(nullptr, [this, Promise, WeakOperation = TWeakPtr<TOnlineAsyncOp<FCommerceQueryOffers>>(Op.AsShared())](class FGDKAsyncBlock* Block) { TSharedPtr<TOnlineAsyncOp<FCommerceQueryOffers>> Op = WeakOperation.Pin(); if (Op && Block) { XStoreProductQueryHandle ProductQueryHandle = nullptr; const FCommerceQueryOffers::Params& Params = Op->GetParams(); HRESULT Result = XStoreProductsQueryNextPageResult(*Block, &ProductQueryHandle); if (FAILED(Result) || !ParseProducts(Params.LocalAccountId, ProductQueryHandle, nullptr)) { FOnlineError Error = Errors::FromHRESULT(Result); UE_LOGF(LogOnlineServices, Warning, "[%s]: Failed to query products. Error %ls", __FUNCTION__, *Error.GetLogString()); Promise->EmplaceValue(TContinuationResult<void>::Complete()); Op->SetError(MoveTemp(Error)); } else { Op->Data.Set<XStoreProductQueryHandle>(UE_XBL_PRODUCT_KEY_NAME, ProductQueryHandle); } } else { UE_LOGF(LogOnlineServices, Warning, "[%s]: Opertion removed before async return.", __FUNCTION__); } Promise->EmplaceValue(TContinuationResult<void>::Repeat()); });
319 Вызывает Op.Data.Set<TSharedRef<FGDKAsyncBlock>>(UE_XBL_ASYNC_BLOCK_KEY_NAME, AsyncBlock)
320 Объявляет — HRESULT Result = XStoreProductsQueryNextPageAsync(ProductQueryHandle, *AsyncBlock);
321 Если (FAILED(Result))
323   Вызывает Promise->EmplaceValue(TContinuationResult<void>::Complete())
324   Объявляет — FOnlineError Error = Errors::FromHRESULT(Result);
325   Вызывает UE_LOGF(LogOnlineServices, Warning, "[%s]: QueryProducts failed. Error %ls", __FUNCTION__, *Error.GetLogString())
326   Вызывает Op.SetError(MoveTemp(Error))
328 Вызывает XStoreCloseProductsQueryHandle(ProductQueryHandle)
329 Возвращает Future
```

<a id="sym-538252"></a>

## UE::Online::FCommerceXbl::QueryOffers::__anon8f52528d0502::__anon8f52528d0602

Plugins/Online/Microsoft/OnlineServicesXbl/Source/Private/Online/CommerceXbl.cpp, строка 293 · function

```
UE::Online::FCommerceXbl::QueryOffers::__anon8f52528d0502::__anon8f52528d0602(class FGDKAsyncBlock* Block)
```

Лямбда AST · строки 293–318

```
292 Захват лямбды — [this, Promise, WeakOperation = TWeakPtr<TOnlineAsyncOp<FCommerceQueryOffers>>(Op.AsShared())]
294 Объявляет — TSharedPtr<TOnlineAsyncOp<FCommerceQueryOffers>> Op = WeakOperation.Pin();
295 Если (Op && Block)
297   Объявляет — XStoreProductQueryHandle ProductQueryHandle = nullptr;
298   Объявляет — const FCommerceQueryOffers::Params& Params = Op->GetParams();
299   Объявляет — HRESULT Result = XStoreProductsQueryNextPageResult(*Block, &ProductQueryHandle);
301   Если (FAILED(Result) || !ParseProducts(Params.LocalAccountId, ProductQueryHandle, nullptr))
303     Объявляет — FOnlineError Error = Errors::FromHRESULT(Result);
304     Вызывает UE_LOGF(LogOnlineServices, Warning, "[%s]: Failed to query products. Error %ls", __FUNCTION__, *Error.GetLogString())
305     Вызывает Promise->EmplaceValue(TContinuationResult<void>::Complete())
306     Вызывает Op->SetError(MoveTemp(Error))
308   Иначе
310     Вызывает Op->Data.Set<XStoreProductQueryHandle>(UE_XBL_PRODUCT_KEY_NAME, ProductQueryHandle)
313 Иначе
315   Вызывает UE_LOGF(LogOnlineServices, Warning, "[%s]: Opertion removed before async return.", __FUNCTION__)
317 Вызывает Promise->EmplaceValue(TContinuationResult<void>::Repeat())
```

<a id="sym-538253"></a>

## UE::Online::FCommerceXbl::QueryOffersById

Plugins/Online/Microsoft/OnlineServicesXbl/Source/Private/Online/CommerceXbl.cpp, строка 340 · function

```
TOnlineAsyncOpHandle<FCommerceQueryOffersById> UE::Online::FCommerceXbl::QueryOffersById(FCommerceQueryOffersById::Params && InParams)
```

AST · строки 340–505

```
342 Объявляет — TOnlineAsyncOpRef<FCommerceQueryOffersById> Op = GetOp<FCommerceQueryOffersById>(MoveTemp(InParams));
343 Если (!Op->IsReady())
346   Объявляет — const FCommerceQueryOffersById::Params& Params = Op->GetParams();
347   Если (!Params.LocalAccountId.IsValid())
349     Вызывает Op->SetError(Errors::InvalidParams())
350     Возвращает Op->GetHandle()
353   Вызывает Op->Then([this](TOnlineAsyncOp<FCommerceQueryOffersById>& Op) { TSharedRef<TPromise<void>> Promise = MakeShared<TPromise<void>>(); TFuture<void> Future = Promise->GetFuture(); const FCommerceQueryOffersById::Params& Params = Op.GetParams(); uint64 LocalXUID = FOnlineAccountIdRegistryXbl::Get().Find(Params.LocalAccountId); FGDKUserHandle GDKUserHandle = IGDKRuntimeModule::Get().GetUserHandleByXUserId(LocalXUID); XStoreContextHandle StoreContextHandle = GetStoreContextHandle(GDKUserHandle); TArray<TArray<ANSICHAR>> OfferIdsAnsiChar; TArray<const ANSICHAR*> OfferIdsCharPtr; for (int32 i = 0; i < Params.OfferIds.Num(); ++i) { TArray<ANSICHAR>& AnsiCharArray = OfferIdsAnsiChar.AddDefaulted_GetRef(); AnsiCharArray.Append(TCHAR_TO_ANSI(*(Params.OfferIds[i])), Params.OfferIds[i].Len() + 1); OfferIdsCharPtr.Add(AnsiCharArray.GetData()); } TSharedRef<FGDKAsyncBlock> AsyncBlock = MakeShared<FGDKAsyncBlock>(nullptr, [Promise, WeakOperation = TWeakPtr<TOnlineAsyncOp<FCommerceQueryOffersById>>(Op.AsShared())](class FGDKAsyncBlock* Block) { TSharedPtr<TOnlineAsyncOp<FCommerceQueryOffersById>> Op = WeakOperation.Pin(); if (Op) { HRESULT Result = Block->GetStatus(); if (FAILED(Result)) { FOnlineError Error = Errors::FromHRESULT(Result); UE_LOGF(LogOnlineServices, Warning, "[%s]: Failed to query products. Error %ls", __FUNCTION__, *Error.GetLogString()); Op->SetError(MoveTemp(Error)); } } else { UE_LOGF(LogOnlineServices, Warning, "[%s]: Opertion removed before async return.", __FUNCTION__); } Promise->EmplaceValue(); }); Op.Data.Set<TSharedRef<FGDKAsyncBlock>>(UE_XBL_ASYNC_BLOCK_KEY_NAME, AsyncBlock); HRESULT Result = XStoreQueryProductsAsync(StoreContextHandle, AllProductKinds, OfferIdsCharPtr.GetData(), OfferIdsCharPtr.Num(), nullptr, 0, *AsyncBlock); if (FAILED(Result)) { Promise->EmplaceValue(); FOnlineError Error = Errors::FromHRESULT(Result); UE_LOGF(LogOnlineServices, Warning, "[%s]: Failed to query products. Error %ls", __FUNCTION__, *Error.GetLogString()); Op.SetError(MoveTemp(Error)); return Future; } return Future; }, FOnlineAsyncExecutionPolicy::RunOnThreadPool()).Then([this](TOnlineAsyncOp<FCommerceQueryOffersById>& Op) { const TSharedRef<FGDKAsyncBlock>& AsyncBlock = GetOpDataChecked<TSharedRef<FGDKAsyncBlock>>(Op, UE_XBL_ASYNC_BLOCK_KEY_NAME); XStoreProductQueryHandle ProductQueryHandle = nullptr; HRESULT Result = XStoreQueryProductsResult(*AsyncBlock, &ProductQueryHandle); if (FAILED(Result)) { FOnlineError Error = Errors::FromHRESULT(Result); UE_LOGF(LogOnlineServices, Warning, "[%s]: QueryProducts failed. Error %ls", __FUNCTION__, *Error.GetLogString()); Op.SetError(MoveTemp(Error)); return; } TSharedRef<TArray<FOfferId>> OfferIds = MakeShared<TArray<FOfferId>>(); const FCommerceQueryOffersById::Params& Params = Op.GetParams(); if (!ParseProducts(Params.LocalAccountId,ProductQueryHandle,&*OfferIds)) { FOnlineError Error = Errors::FromHRESULT(Result); UE_LOGF(LogOnlineServices, Warning, "[%s]: QueryProducts failed to enumerate products. Error %ls", __FUNCTION__, *Error.GetLogString()); Op.SetError(MoveTemp(Error)); return; } if (!XStoreProductsQueryHasMorePages(ProductQueryHandle)) { XStoreCloseProductsQueryHandle(ProductQueryHandle); Op.SetResult({ MoveTemp(*OfferIds) }); } else { Op.Data.Set<XStoreProductQueryHandle>(UE_XBL_PRODUCT_KEY_NAME, ProductQueryHandle); Op.Data.Set<TSharedRef<TArray<FOfferId>>>(UE_XBL_OFFERIDS_KEY_NAME, OfferIds); } }).Then([this](TOnlineAsyncOp<FCommerceQueryOffersById>& Op) mutable { XStoreProductQueryHandle ProductQueryHandle = GetOpDataChecked<XStoreProductQueryHandle>(Op, UE_XBL_PRODUCT_KEY_NAME); TSharedRef<TPromise<TContinuationResult<void>>> Promise = MakeShared<TPromise<TContinuationResult<void>>>(); TFuture<TContinuationResult<void>> Future = Promise->GetFuture(); if (!XStoreProductsQueryHasMorePages(ProductQueryHandle)) { TSharedRef<TArray<FOfferId>> OfferIds = GetOpDataChecked<TSharedRef<TArray<FOfferId>>>(Op, UE_XBL_OFFERIDS_KEY_NAME); XStoreCloseProductsQueryHandle(ProductQueryHandle); Op.SetResult({ MoveTemp(*OfferIds) }); Promise->EmplaceValue(TContinuationResult<void>::Complete()); return Future; } TSharedRef<FGDKAsyncBlock> AsyncBlock = MakeShared<FGDKAsyncBlock>(nullptr, [this, Promise, WeakOperation = TWeakPtr<TOnlineAsyncOp<FCommerceQueryOffersById>>(Op.AsShared())](class FGDKAsyncBlock* Block) { TSharedPtr<TOnlineAsyncOp<FCommerceQueryOffersById>> Op = WeakOperation.Pin(); if (Op && Block) { XStoreProductQueryHandle ProductQueryHandle = nullptr; const FCommerceQueryOffersById::Params& Params = Op->GetParams(); HRESULT Result = XStoreProductsQueryNextPageResult(*Block, &ProductQueryHandle); TSharedRef<TArray<FOfferId>> OfferIds = GetOpDataChecked<TSharedRef<TArray<FOfferId>>>(*Op, UE_XBL_OFFERIDS_KEY_NAME); if (FAILED(Result) || !ParseProducts(Params.LocalAccountId, ProductQueryHandle, &*OfferIds)) { FOnlineError Error = Errors::FromHRESULT(Result); UE_LOGF(LogOnlineServices, Warning, "[%s]: Failed to query products. Error %ls", __FUNCTION__, *Error.GetLogString()); Op->SetError(MoveTemp(Error)); Promise->EmplaceValue(TContinuationResult<void>::Complete()); } else { Op->Data.Set<XStoreProductQueryHandle>(UE_XBL_PRODUCT_KEY_NAME, ProductQueryHandle); } } else { UE_LOGF(LogOnlineServices, Warning, "[%s]: Opertion removed before async return.", __FUNCTION__); } Promise->EmplaceValue(TContinuationResult<void>::Repeat()); }); Op.Data.Set<TSharedRef<FGDKAsyncBlock>>(UE_XBL_ASYNC_BLOCK_KEY_NAME, AsyncBlock); HRESULT Result = XStoreProductsQueryNextPageAsync(ProductQueryHandle, *AsyncBlock); if (FAILED(Result)) { Promise->EmplaceValue(TContinuationResult<void>::Complete()); FOnlineError Error = Errors::FromHRESULT(Result); UE_LOGF(LogOnlineServices, Warning, "[%s]: QueryProductsBy failed. Error %ls", __FUNCTION__, *Error.GetLogString()); Op.SetError(MoveTemp(Error)); } XStoreCloseProductsQueryHandle(ProductQueryHandle); return Future; }, FOnlineAsyncExecutionPolicy::RunOnThreadPool())
501   Вызывает Op->Enqueue(Services.GetParallelQueue())
504 Возвращает Op->GetHandle()
```

<a id="sym-538254"></a>

## UE::Online::FCommerceXbl::QueryOffersById::__anon8f52528d0702

Plugins/Online/Microsoft/OnlineServicesXbl/Source/Private/Online/CommerceXbl.cpp, строка 354 · function

```
UE::Online::FCommerceXbl::QueryOffersById::__anon8f52528d0702(TOnlineAsyncOp<FCommerceQueryOffersById>& Op)
```

Лямбда AST · строки 354–407

```
353 Захват лямбды — [this]
355 Объявляет — TSharedRef<TPromise<void>> Promise = MakeShared<TPromise<void>>();
356 Объявляет — TFuture<void> Future = Promise->GetFuture();
357 Объявляет — const FCommerceQueryOffersById::Params& Params = Op.GetParams();
359 Объявляет — uint64 LocalXUID = FOnlineAccountIdRegistryXbl::Get().Find(Params.LocalAccountId);
360 Объявляет — FGDKUserHandle GDKUserHandle = IGDKRuntimeModule::Get().GetUserHandleByXUserId(LocalXUID);
362 Объявляет — XStoreContextHandle StoreContextHandle = GetStoreContextHandle(GDKUserHandle);
364 Объявляет — TArray<TArray<ANSICHAR>> OfferIdsAnsiChar;
365 Объявляет — TArray<const ANSICHAR*> OfferIdsCharPtr;
367 Цикл — for (int32 i = 0; i < Params.OfferIds.Num(); ++i)
369   Объявляет — TArray<ANSICHAR>& AnsiCharArray = OfferIdsAnsiChar.AddDefaulted_GetRef();
370   Вызывает AnsiCharArray.Append(TCHAR_TO_ANSI(*(Params.OfferIds[i])), Params.OfferIds[i].Len() + 1)
371   Вызывает OfferIdsCharPtr.Add(AnsiCharArray.GetData())
374 Объявляет — TSharedRef<FGDKAsyncBlock> AsyncBlock = MakeShared<FGDKAsyncBlock>(nullptr, [Promise, WeakOperation = TWeakPtr<TOnlineAsyncOp<FCommerceQueryOffersById>>(Op.AsShared())](class FGDKAsyncBlock* Block) { TSharedPtr<TOnlineAsyncOp<FCommerceQueryOffersById>> Op = WeakOperation.Pin(); if (Op) { HRESULT Result = Block->GetStatus(); if (FAILED(Result)) { FOnlineError Error = Errors::FromHRESULT(Result); UE_LOGF(LogOnlineServices, Warning, "[%s]: Failed to query products. Error %ls", __FUNCTION__, *Error.GetLogString()); Op->SetError(MoveTemp(Error)); } } else { UE_LOGF(LogOnlineServices, Warning, "[%s]: Opertion removed before async return.", __FUNCTION__); } Promise->EmplaceValue(); });
394 Вызывает Op.Data.Set<TSharedRef<FGDKAsyncBlock>>(UE_XBL_ASYNC_BLOCK_KEY_NAME, AsyncBlock)
396 Объявляет — HRESULT Result = XStoreQueryProductsAsync(StoreContextHandle, AllProductKinds, OfferIdsCharPtr.GetData(), OfferIdsCharPtr.Num(), nullptr, 0, *AsyncBlock);
397 Если (FAILED(Result))
399   Вызывает Promise->EmplaceValue()
400   Объявляет — FOnlineError Error = Errors::FromHRESULT(Result);
401   Вызывает UE_LOGF(LogOnlineServices, Warning, "[%s]: Failed to query products. Error %ls", __FUNCTION__, *Error.GetLogString())
402   Вызывает Op.SetError(MoveTemp(Error))
403   Возвращает Future
405 Возвращает Future
```

<a id="sym-538255"></a>

## UE::Online::FCommerceXbl::QueryOffersById::__anon8f52528d0702::__anon8f52528d0802

Plugins/Online/Microsoft/OnlineServicesXbl/Source/Private/Online/CommerceXbl.cpp, строка 376 · function

```
UE::Online::FCommerceXbl::QueryOffersById::__anon8f52528d0702::__anon8f52528d0802(class FGDKAsyncBlock* Block)
```

Лямбда AST · строки 376–393

```
375 Захват лямбды — [Promise, WeakOperation = TWeakPtr<TOnlineAsyncOp<FCommerceQueryOffersById>>(Op.AsShared())]
377 Объявляет — TSharedPtr<TOnlineAsyncOp<FCommerceQueryOffersById>> Op = WeakOperation.Pin();
378 Если (Op)
380   Объявляет — HRESULT Result = Block->GetStatus();
381   Если (FAILED(Result))
383     Объявляет — FOnlineError Error = Errors::FromHRESULT(Result);
384     Вызывает UE_LOGF(LogOnlineServices, Warning, "[%s]: Failed to query products. Error %ls", __FUNCTION__, *Error.GetLogString())
385     Вызывает Op->SetError(MoveTemp(Error))
388 Иначе
390   Вызывает UE_LOGF(LogOnlineServices, Warning, "[%s]: Opertion removed before async return.", __FUNCTION__)
392 Вызывает Promise->EmplaceValue()
```

<a id="sym-538256"></a>

## UE::Online::FCommerceXbl::QueryOffersById::__anon8f52528d0902

Plugins/Online/Microsoft/OnlineServicesXbl/Source/Private/Online/CommerceXbl.cpp, строка 408 · function

```
UE::Online::FCommerceXbl::QueryOffersById::__anon8f52528d0902(TOnlineAsyncOp<FCommerceQueryOffersById>& Op)
```

Лямбда AST · строки 408–446

```
407 Захват лямбды — [this]
409 Объявляет — const TSharedRef<FGDKAsyncBlock>& AsyncBlock = GetOpDataChecked<TSharedRef<FGDKAsyncBlock>>(Op, UE_XBL_ASYNC_BLOCK_KEY_NAME);
411 Объявляет — XStoreProductQueryHandle ProductQueryHandle = nullptr;
412 Объявляет — HRESULT Result = XStoreQueryProductsResult(*AsyncBlock, &ProductQueryHandle);
414 Если (FAILED(Result))
416   Объявляет — FOnlineError Error = Errors::FromHRESULT(Result);
417   Вызывает UE_LOGF(LogOnlineServices, Warning, "[%s]: QueryProducts failed. Error %ls", __FUNCTION__, *Error.GetLogString())
418   Вызывает Op.SetError(MoveTemp(Error))
419   Завершает вызов без значения
422 Объявляет — TSharedRef<TArray<FOfferId>> OfferIds = MakeShared<TArray<FOfferId>>();
424 Объявляет — const FCommerceQueryOffersById::Params& Params = Op.GetParams();
426 Если (!ParseProducts(Params.LocalAccountId,ProductQueryHandle,&*OfferIds))
428   Объявляет — FOnlineError Error = Errors::FromHRESULT(Result);
429   Вызывает UE_LOGF(LogOnlineServices, Warning, "[%s]: QueryProducts failed to enumerate products. Error %ls", __FUNCTION__, *Error.GetLogString())
430   Вызывает Op.SetError(MoveTemp(Error))
431   Завершает вызов без значения
435 Если (!XStoreProductsQueryHasMorePages(ProductQueryHandle))
437   Вызывает XStoreCloseProductsQueryHandle(ProductQueryHandle)
438   Вызывает Op.SetResult({ MoveTemp(*OfferIds) })
440 Иначе
442   Вызывает Op.Data.Set<XStoreProductQueryHandle>(UE_XBL_PRODUCT_KEY_NAME, ProductQueryHandle)
443   Операция — Op.Data.Set<TSharedRef<TArray<FOfferId>>>(UE_XBL_OFFERIDS_KEY_NAME, OfferIds)
```

<a id="sym-538257"></a>

## UE::Online::FCommerceXbl::QueryOffersById::__anon8f52528d0a02

Plugins/Online/Microsoft/OnlineServicesXbl/Source/Private/Online/CommerceXbl.cpp, строка 447 · function

```
UE::Online::FCommerceXbl::QueryOffersById::__anon8f52528d0a02(TOnlineAsyncOp<FCommerceQueryOffersById>& Op)
```

Лямбда AST · строки 447–500

```
446 Захват лямбды — [this]
448 Объявляет — XStoreProductQueryHandle ProductQueryHandle = GetOpDataChecked<XStoreProductQueryHandle>(Op, UE_XBL_PRODUCT_KEY_NAME);
449 Объявляет — TSharedRef<TPromise<TContinuationResult<void>>> Promise = MakeShared<TPromise<TContinuationResult<void>>>();
450 Объявляет — TFuture<TContinuationResult<void>> Future = Promise->GetFuture();
451 Если (!XStoreProductsQueryHasMorePages(ProductQueryHandle))
453   Объявляет — TSharedRef<TArray<FOfferId>> OfferIds = GetOpDataChecked<TSharedRef<TArray<FOfferId>>>(Op, UE_XBL_OFFERIDS_KEY_NAME);
454   Вызывает XStoreCloseProductsQueryHandle(ProductQueryHandle)
455   Вызывает Op.SetResult({ MoveTemp(*OfferIds) })
456   Вызывает Promise->EmplaceValue(TContinuationResult<void>::Complete())
457   Возвращает Future
460 Объявляет — TSharedRef<FGDKAsyncBlock> AsyncBlock = MakeShared<FGDKAsyncBlock>(nullptr, [this, Promise, WeakOperation = TWeakPtr<TOnlineAsyncOp<FCommerceQueryOffersById>>(Op.AsShared())](class FGDKAsyncBlock* Block) { TSharedPtr<TOnlineAsyncOp<FCommerceQueryOffersById>> Op = WeakOperation.Pin(); if (Op && Block) { XStoreProductQueryHandle ProductQueryHandle = nullptr; const FCommerceQueryOffersById::Params& Params = Op->GetParams(); HRESULT Result = XStoreProductsQueryNextPageResult(*Block, &ProductQueryHandle); TSharedRef<TArray<FOfferId>> OfferIds = GetOpDataChecked<TSharedRef<TArray<FOfferId>>>(*Op, UE_XBL_OFFERIDS_KEY_NAME); if (FAILED(Result) || !ParseProducts(Params.LocalAccountId, ProductQueryHandle, &*OfferIds)) { FOnlineError Error = Errors::FromHRESULT(Result); UE_LOGF(LogOnlineServices, Warning, "[%s]: Failed to query products. Error %ls", __FUNCTION__, *Error.GetLogString()); Op->SetError(MoveTemp(Error)); Promise->EmplaceValue(TContinuationResult<void>::Complete()); } else { Op->Data.Set<XStoreProductQueryHandle>(UE_XBL_PRODUCT_KEY_NAME, ProductQueryHandle); } } else { UE_LOGF(LogOnlineServices, Warning, "[%s]: Opertion removed before async return.", __FUNCTION__); } Promise->EmplaceValue(TContinuationResult<void>::Repeat()); });
489 Вызывает Op.Data.Set<TSharedRef<FGDKAsyncBlock>>(UE_XBL_ASYNC_BLOCK_KEY_NAME, AsyncBlock)
490 Объявляет — HRESULT Result = XStoreProductsQueryNextPageAsync(ProductQueryHandle, *AsyncBlock);
491 Если (FAILED(Result))
493   Вызывает Promise->EmplaceValue(TContinuationResult<void>::Complete())
494   Объявляет — FOnlineError Error = Errors::FromHRESULT(Result);
495   Вызывает UE_LOGF(LogOnlineServices, Warning, "[%s]: QueryProductsBy failed. Error %ls", __FUNCTION__, *Error.GetLogString())
496   Вызывает Op.SetError(MoveTemp(Error))
498 Вызывает XStoreCloseProductsQueryHandle(ProductQueryHandle)
499 Возвращает Future
```

<a id="sym-538258"></a>

## UE::Online::FCommerceXbl::QueryOffersById::__anon8f52528d0a02::__anon8f52528d0b02

Plugins/Online/Microsoft/OnlineServicesXbl/Source/Private/Online/CommerceXbl.cpp, строка 462 · function

```
UE::Online::FCommerceXbl::QueryOffersById::__anon8f52528d0a02::__anon8f52528d0b02(class FGDKAsyncBlock* Block)
```

Лямбда AST · строки 462–488

```
461 Захват лямбды — [this, Promise, WeakOperation = TWeakPtr<TOnlineAsyncOp<FCommerceQueryOffersById>>(Op.AsShared())]
463 Объявляет — TSharedPtr<TOnlineAsyncOp<FCommerceQueryOffersById>> Op = WeakOperation.Pin();
464 Если (Op && Block)
466   Объявляет — XStoreProductQueryHandle ProductQueryHandle = nullptr;
467   Объявляет — const FCommerceQueryOffersById::Params& Params = Op->GetParams();
468   Объявляет — HRESULT Result = XStoreProductsQueryNextPageResult(*Block, &ProductQueryHandle);
469   Объявляет — TSharedRef<TArray<FOfferId>> OfferIds = GetOpDataChecked<TSharedRef<TArray<FOfferId>>>(*Op, UE_XBL_OFFERIDS_KEY_NAME);
471   Если (FAILED(Result) || !ParseProducts(Params.LocalAccountId, ProductQueryHandle, &*OfferIds))
473     Объявляет — FOnlineError Error = Errors::FromHRESULT(Result);
474     Вызывает UE_LOGF(LogOnlineServices, Warning, "[%s]: Failed to query products. Error %ls", __FUNCTION__, *Error.GetLogString())
475     Вызывает Op->SetError(MoveTemp(Error))
476     Вызывает Promise->EmplaceValue(TContinuationResult<void>::Complete())
478   Иначе
480     Вызывает Op->Data.Set<XStoreProductQueryHandle>(UE_XBL_PRODUCT_KEY_NAME, ProductQueryHandle)
483 Иначе
485   Вызывает UE_LOGF(LogOnlineServices, Warning, "[%s]: Opertion removed before async return.", __FUNCTION__)
487 Вызывает Promise->EmplaceValue(TContinuationResult<void>::Repeat())
```

<a id="sym-538259"></a>

## UE::Online::FCommerceXbl::GetOffers

Plugins/Online/Microsoft/OnlineServicesXbl/Source/Private/Online/CommerceXbl.cpp, строка 507 · function

```
TOnlineResult<FCommerceGetOffers> UE::Online::FCommerceXbl::GetOffers(FCommerceGetOffers::Params && Params)
```

AST · строки 507–522

```
509 Если (!Services.Get<FAuthXbl>()->IsLoggedIn(Params.LocalAccountId))
511   Возвращает TOnlineResult<FCommerceGetOffers>(Errors::NotLoggedIn())
513 Объявляет — FScopeLock ScopeLock(&CachedOffersLock);
515 Если (CachedOffers.Contains(Params.LocalAccountId))
517   Объявляет — TArray<FOffer> Offers;
518   Вызывает CachedOffers.FindChecked(Params.LocalAccountId).GenerateValueArray(Offers)
519   Возвращает TOnlineResult<FCommerceGetOffers>({ MoveTemp(Offers) })
521 Возвращает TOnlineResult<FCommerceGetOffers>(Errors::NotFound())
```

<a id="sym-538260"></a>

## UE::Online::FCommerceXbl::GetOffersById

Plugins/Online/Microsoft/OnlineServicesXbl/Source/Private/Online/CommerceXbl.cpp, строка 524 · function

```
TOnlineResult<FCommerceGetOffersById> UE::Online::FCommerceXbl::GetOffersById(FCommerceGetOffersById::Params && Params)
```

AST · строки 524–546

```
526 Если (!Services.Get<FAuthXbl>()->IsLoggedIn(Params.LocalAccountId))
528   Возвращает TOnlineResult<FCommerceGetOffersById>(Errors::NotLoggedIn())
530 Объявляет — FScopeLock ScopeLock(&CachedOffersLock);
532 Если (CachedOffers.Contains(Params.LocalAccountId))
534   Объявляет — TArray<FOffer> Offers;
535   Вызывает CachedOffers.FindChecked(Params.LocalAccountId).GenerateValueArray(Offers)
536   Возвращает TOnlineResult<FCommerceGetOffersById>( { Offers.FilterByPredicate( [&Params](const FOffer& Offer) { return Params.OfferIds.Contains(Offer.OfferId); }) })
545 Возвращает TOnlineResult<FCommerceGetOffersById>(Errors::NotFound())
```

<a id="sym-538261"></a>

## UE::Online::FCommerceXbl::GetOffersById::__anon8f52528d0c02

Plugins/Online/Microsoft/OnlineServicesXbl/Source/Private/Online/CommerceXbl.cpp, строка 540 · function

```
UE::Online::FCommerceXbl::GetOffersById::__anon8f52528d0c02(const FOffer& Offer)
```

Лямбда AST · строки 540–542

```
539 Захват лямбды — [&Params]
541 Возвращает Params.OfferIds.Contains(Offer.OfferId)
```

<a id="sym-538262"></a>

## UE::Online::FCommerceXbl::HandleSuspend

Plugins/Online/Microsoft/OnlineServicesXbl/Source/Private/Online/CommerceXbl.cpp, строка 548 · function

```
void UE::Online::FCommerceXbl::HandleSuspend()
```

Выполняет присваивание bStoreContextHandlesInvalidated из true. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 548–551

```
550 Записывает в bStoreContextHandlesInvalidated значение true
```

<a id="sym-538263"></a>

## UE::Online::FCommerceXbl::ShowStoreUI

Plugins/Online/Microsoft/OnlineServicesXbl/Source/Private/Online/CommerceXbl.cpp, строка 553 · function

```
TOnlineAsyncOpHandle<FCommerceShowStoreUI> UE::Online::FCommerceXbl::ShowStoreUI(FCommerceShowStoreUI::Params && InParams)
```

AST · строки 553–609

```
555 Объявляет — TOnlineAsyncOpRef<FCommerceShowStoreUI> Op = GetOp<FCommerceShowStoreUI>(MoveTemp(InParams));
557 Если (!Op->IsReady())
560   Объявляет — const FCommerceShowStoreUI::Params& Params = Op->GetParams();
561   Если (!Params.LocalAccountId.IsValid())
563     Вызывает Op->SetError(Errors::InvalidParams())
564     Возвращает Op->GetHandle()
567   Вызывает Op->Then([this](TOnlineAsyncOp<FCommerceShowStoreUI>& Op) { const FCommerceShowStoreUI::Params& Params = Op.GetParams(); FString StoreId; GConfig->GetString(IGDKRuntimeModule::Get().GetConfigSectionName(), TEXT("StoreId"), StoreId, GEngineIni); if (StoreId.IsEmpty()) { Op.SetError(Errors::InvalidState()); UE_LOGF(LogOnlineServices, Warning, "[%s]: No storeId found in target settings", __FUNCTION__); return; } uint64 LocalXUID = FOnlineAccountIdRegistryXbl::Get().Find(Params.LocalAccountId); FGDKUserHandle GDKUserHandle = IGDKRuntimeModule::Get().GetUserHandleByXUserId(LocalXUID); XStoreContextHandle StoreContextHandle = GetStoreContextHandle(GDKUserHandle); TUniquePtr<FGDKAsyncBlock> AsyncBlock = MakeUnique<FGDKAsyncBlock>(nullptr, [](FGDKAsyncBlock* AsyncBlock) { delete AsyncBlock; //we don't care about the result. }); HRESULT Result = XStoreShowProductPageUIAsync(StoreContextHandle, TCHAR_TO_UTF8(*StoreId), *AsyncBlock); if (FAILED(Result)) { AsyncBlock.Reset(); FOnlineError Error = Errors::FromHRESULT(Result); UE_LOGF(LogOnlineServices, Warning, "[%s]: Failed to show store UI. Error %ls", __FUNCTION__, *Error.GetLogString()); Op.SetError(MoveTemp(Error)); return; } else { (void)AsyncBlock.Release(); Op.SetResult(FCommerceShowStoreUI::Result{}); } },FOnlineAsyncExecutionPolicy::RunOnThreadPool())
606   Вызывает Op->Enqueue(Services.GetParallelQueue())
608 Возвращает Op->GetHandle()
```

<a id="sym-538264"></a>

## UE::Online::FCommerceXbl::ShowStoreUI::__anon8f52528d0d02

Plugins/Online/Microsoft/OnlineServicesXbl/Source/Private/Online/CommerceXbl.cpp, строка 568 · function

```
UE::Online::FCommerceXbl::ShowStoreUI::__anon8f52528d0d02(TOnlineAsyncOp<FCommerceShowStoreUI>& Op)
```

Лямбда AST · строки 568–605

```
567 Захват лямбды — [this]
569 Объявляет — const FCommerceShowStoreUI::Params& Params = Op.GetParams();
571 Объявляет — FString StoreId;
572 Вызывает GConfig->GetString(IGDKRuntimeModule::Get().GetConfigSectionName(), TEXT("StoreId"), StoreId, GEngineIni)
573 Если (StoreId.IsEmpty())
575   Вызывает Op.SetError(Errors::InvalidState())
576   Вызывает UE_LOGF(LogOnlineServices, Warning, "[%s]: No storeId found in target settings", __FUNCTION__)
577   Завершает вызов без значения
580 Объявляет — uint64 LocalXUID = FOnlineAccountIdRegistryXbl::Get().Find(Params.LocalAccountId);
581 Объявляет — FGDKUserHandle GDKUserHandle = IGDKRuntimeModule::Get().GetUserHandleByXUserId(LocalXUID);
582 Объявляет — XStoreContextHandle StoreContextHandle = GetStoreContextHandle(GDKUserHandle);
584 Объявляет — TUniquePtr<FGDKAsyncBlock> AsyncBlock = MakeUnique<FGDKAsyncBlock>(nullptr, [](FGDKAsyncBlock* AsyncBlock) { delete AsyncBlock; //we don't care about the result. });
591 Объявляет — HRESULT Result = XStoreShowProductPageUIAsync(StoreContextHandle, TCHAR_TO_UTF8(*StoreId), *AsyncBlock);
592 Если (FAILED(Result))
594   Вызывает AsyncBlock.Reset()
595   Объявляет — FOnlineError Error = Errors::FromHRESULT(Result);
596   Вызывает UE_LOGF(LogOnlineServices, Warning, "[%s]: Failed to show store UI. Error %ls", __FUNCTION__, *Error.GetLogString())
597   Вызывает Op.SetError(MoveTemp(Error))
598   Завершает вызов без значения
600 Иначе
602   Операция — (void)AsyncBlock.Release()
603   Вызывает Op.SetResult(FCommerceShowStoreUI::Result{})
```

<a id="sym-538265"></a>

## UE::Online::FCommerceXbl::ShowStoreUI::__anon8f52528d0d02::__anon8f52528d0e02

Plugins/Online/Microsoft/OnlineServicesXbl/Source/Private/Online/CommerceXbl.cpp, строка 585 · function

```
UE::Online::FCommerceXbl::ShowStoreUI::__anon8f52528d0d02::__anon8f52528d0e02(FGDKAsyncBlock* AsyncBlock)
```

Лямбда AST · строки 585–588

```
584 Захват лямбды — []
586 Операция — delete AsyncBlock
```

<a id="sym-538266"></a>

## UE::Online::FCommerceXbl::QueryEntitlements

Plugins/Online/Microsoft/OnlineServicesXbl/Source/Private/Online/CommerceXbl.cpp, строка 611 · function

```
TOnlineAsyncOpHandle<FCommerceQueryEntitlements> UE::Online::FCommerceXbl::QueryEntitlements(FCommerceQueryEntitlements::Params && InParams)
```

AST · строки 611–804

```
613 Объявляет — TOnlineAsyncOpRef<FCommerceQueryEntitlements> Op = GetOp<FCommerceQueryEntitlements>(MoveTemp(InParams));
614 Если (!Op->IsReady())
616   Объявляет — const FCommerceQueryEntitlements::Params& Params = Op->GetParams();
617   Если (!Params.LocalAccountId.IsValid())
619     Вызывает Op->SetError(Errors::InvalidParams())
620     Возвращает Op->GetHandle()
623   Операция — struct EnumerationWrapper { uint64 XUID; TArray<FEntitlement>* Entitlements; }
629   Вызывает Op->Then([this](TOnlineAsyncOp<FCommerceQueryEntitlements>& Op) { TSharedRef<TPromise<void>> Promise = MakeShared<TPromise<void>>(); TFuture<void> Future = Promise->GetFuture(); const FCommerceQueryEntitlements::Params& Params = Op.GetParams(); if (!Services.Get<FAuthXbl>()->IsLoggedIn(Params.LocalAccountId)) { Promise->EmplaceValue(); Op.SetError(Errors::NotLoggedIn()); return Future; } uint64 LocalXUID = FOnlineAccountIdRegistryXbl::Get().Find(Params.LocalAccountId); FGDKUserHandle GDKUserHandle = IGDKRuntimeModule::Get().GetUserHandleByXUserId(LocalXUID); XStoreContextHandle StoreContextHandle = GetStoreContextHandle(GDKUserHandle); TSharedRef<FGDKAsyncBlock> AsyncBlock = MakeShared<FGDKAsyncBlock>(nullptr, [Promise, WeakOperation = TWeakPtr<TOnlineAsyncOp<FCommerceQueryEntitlements>>(Op.AsShared())](class FGDKAsyncBlock* Block) { TSharedPtr<TOnlineAsyncOp<FCommerceQueryEntitlements>> Op = WeakOperation.Pin(); if (Op) { HRESULT Result = Block->GetStatus(); if (FAILED(Result)) { FOnlineError Error = Errors::FromHRESULT(Result); UE_LOGF(LogOnlineServices, Warning, "[%s]: Failed to query entitlements. Error %ls", __FUNCTION__, *Error.GetLogString()); Op->SetError(MoveTemp(Error)); } } else { UE_LOGF(LogOnlineServices, Warning, "[%s]: Opertion removed before async return.", __FUNCTION__); } Promise->EmplaceValue(); }); Op.Data.Set<TSharedRef<FGDKAsyncBlock>>(UE_XBL_ASYNC_BLOCK_KEY_NAME, AsyncBlock); HRESULT Result = XStoreQueryEntitledProductsAsync(StoreContextHandle, AllProductKinds, UINT32_MAX, *AsyncBlock); if(FAILED(Result)) { FOnlineError Error = Errors::FromHRESULT(Result); UE_LOGF(LogOnlineServices, Warning, "[%s]: Failed to query entitlements. Error %ls", __FUNCTION__, *Error.GetLogString()); Op.SetError(MoveTemp(Error)); Promise->EmplaceValue(); return Future; } return Future; }, FOnlineAsyncExecutionPolicy::RunOnThreadPool()).Then([this](TOnlineAsyncOp<FCommerceQueryEntitlements>& Op) { const TSharedRef<FGDKAsyncBlock>& AsyncBlock = GetOpDataChecked<TSharedRef<FGDKAsyncBlock>>(Op, UE_XBL_ASYNC_BLOCK_KEY_NAME); XStoreProductQueryHandle QueryHandle = nullptr; HRESULT Result = XStoreQueryEntitledProductsResult(*AsyncBlock, &QueryHandle); if (FAILED(Result)) { FOnlineError Error = Errors::FromHRESULT(Result); UE_LOGF(LogOnlineServices, Warning, "[%s]: Query entitlements failed. Error %ls", __FUNCTION__, *Error.GetLogString()); Op.SetError(MoveTemp(Error)); return; } const FCommerceQueryEntitlements::Params& Params = Op.GetParams(); TArray<FEntitlement> FoundEntitlements; EnumerationWrapper Wrapper{ FOnlineAccountIdRegistryXbl::Get().Find(Params.LocalAccountId),&FoundEntitlements }; Result = XStoreEnumerateProductsQuery(QueryHandle, &Wrapper, [](const XStoreProduct* Product, void* Context) { EnumerationWrapper* Wrapper = static_cast<EnumerationWrapper*>(Context); if (Product) { Wrapper->Entitlements->Emplace(XStoreProductToFEntitlement(Product, Wrapper->XUID)); } return true; }); if (FAILED(Result)) { FOnlineError Error = Errors::FromHRESULT(Result); UE_LOGF(LogOnlineServices, Warning, "[%s]: Query entitlements failed to enumerate products. Error %ls", __FUNCTION__, *Error.GetLogString()); Op.SetError(MoveTemp(Error)); return; } FScopeLock ScopeLock(&CachedEntitlementsLock); for (FEntitlement& Found : FoundEntitlements) { CachedEntitlements.FindOrAdd(Params.LocalAccountId).Emplace(Found.EntitlementId, MoveTemp(Found)); } if (!XStoreProductsQueryHasMorePages(QueryHandle)) { XStoreCloseProductsQueryHandle(QueryHandle); Op.SetResult(FCommerceQueryEntitlements::Result{}); } else { Op.Data.Set<XStoreProductQueryHandle>(UE_XBL_PRODUCT_KEY_NAME, QueryHandle); } }).Then([this](TOnlineAsyncOp<FCommerceQueryEntitlements>& Op) mutable { XStoreProductQueryHandle ProductQueryHandle = GetOpDataChecked<XStoreProductQueryHandle>(Op, UE_XBL_PRODUCT_KEY_NAME); TSharedRef<TPromise<TContinuationResult<void>>> Promise = MakeShared<TPromise<TContinuationResult<void>>>(); TFuture<TContinuationResult<void>> Future = Promise->GetFuture(); if (!XStoreProductsQueryHasMorePages(ProductQueryHandle)) { Promise->EmplaceValue(TContinuationResult<void>::Complete()); XStoreCloseProductsQueryHandle(ProductQueryHandle); Op.SetResult({ }); return Future; } TSharedRef<FGDKAsyncBlock> AsyncBlock = MakeShared<FGDKAsyncBlock>(nullptr, [this, Promise, WeakOperation = TWeakPtr<TOnlineAsyncOp<FCommerceQueryEntitlements>>(Op.AsShared())](class FGDKAsyncBlock* Block) { TSharedPtr<TOnlineAsyncOp<FCommerceQueryEntitlements>> Op = WeakOperation.Pin(); if (Op && Block) { XStoreProductQueryHandle ProductQueryHandle = nullptr; const FCommerceQueryEntitlements::Params& Params = Op->GetParams(); HRESULT Result = XStoreProductsQueryNextPageResult(*Block, &ProductQueryHandle); TArray<FEntitlement> FoundEntitlements; EnumerationWrapper Wrapper{ FOnlineAccountIdRegistryXbl::Get().Find(Params.LocalAccountId),&FoundEntitlements }; if (FAILED(Result) || FAILED(XStoreEnumerateProductsQuery(ProductQueryHandle, &Wrapper, [](const XStoreProduct* Product, void* Context) { EnumerationWrapper* Wrapper = static_cast<EnumerationWrapper*>(Context); if (Product) { Wrapper->Entitlements->Emplace(XStoreProductToFEntitlement(Product, Wrapper->XUID)); } return true; }))) { FOnlineError Error = Errors::FromHRESULT(Result); UE_LOGF(LogOnlineServices, Warning, "[%s]: Failed to query products. Error %ls", __FUNCTION__, *Error.GetLogString()); Op->SetError(MoveTemp(Error)); Promise->EmplaceValue(TContinuationResult<void>::Complete()); } else { FScopeLock ScopeLock(&CachedEntitlementsLock); for (FEntitlement& Found : FoundEntitlements) { CachedEntitlements.FindOrAdd(Params.LocalAccountId).Emplace(Found.EntitlementId, MoveTemp(Found)); } Op->Data.Set<XStoreProductQueryHandle>(UE_XBL_PRODUCT_KEY_NAME, ProductQueryHandle); } } else { UE_LOGF(LogOnlineServices, Warning, "[%s]: Opertion removed before async return.", __FUNCTION__); } Promise->EmplaceValue(TContinuationResult<void>::Repeat()); }); Op.Data.Set<TSharedRef<FGDKAsyncBlock>>(UE_XBL_ASYNC_BLOCK_KEY_NAME, AsyncBlock); HRESULT Result = XStoreProductsQueryNextPageAsync(ProductQueryHandle, *AsyncBlock); if (FAILED(Result)) { Promise->EmplaceValue(TContinuationResult<void>::Complete()); FOnlineError Error = Errors::FromHRESULT(Result); UE_LOGF(LogOnlineServices, Warning, "[%s]: QueryProducts failed. Error %ls", __FUNCTION__, *Error.GetLogString()); Op.SetError(MoveTemp(Error)); } XStoreCloseProductsQueryHandle(ProductQueryHandle); return Future; }, FOnlineAsyncExecutionPolicy::RunOnThreadPool())
801   Вызывает Op->Enqueue(Services.GetParallelQueue())
803 Возвращает Op->GetHandle()
```

<a id="sym-538267"></a>

## UE::Online::FCommerceXbl::QueryEntitlements::__anon8f52528d0f02

Plugins/Online/Microsoft/OnlineServicesXbl/Source/Private/Online/CommerceXbl.cpp, строка 630 · function

```
UE::Online::FCommerceXbl::QueryEntitlements::__anon8f52528d0f02(TOnlineAsyncOp<FCommerceQueryEntitlements>& Op)
```

Лямбда AST · строки 630–678

```
629 Захват лямбды — [this]
631 Объявляет — TSharedRef<TPromise<void>> Promise = MakeShared<TPromise<void>>();
632 Объявляет — TFuture<void> Future = Promise->GetFuture();
634 Объявляет — const FCommerceQueryEntitlements::Params& Params = Op.GetParams();
635 Если (!Services.Get<FAuthXbl>()->IsLoggedIn(Params.LocalAccountId))
637   Вызывает Promise->EmplaceValue()
638   Вызывает Op.SetError(Errors::NotLoggedIn())
639   Возвращает Future
642 Объявляет — uint64 LocalXUID = FOnlineAccountIdRegistryXbl::Get().Find(Params.LocalAccountId);
643 Объявляет — FGDKUserHandle GDKUserHandle = IGDKRuntimeModule::Get().GetUserHandleByXUserId(LocalXUID);
644 Объявляет — XStoreContextHandle StoreContextHandle = GetStoreContextHandle(GDKUserHandle);
646 Объявляет — TSharedRef<FGDKAsyncBlock> AsyncBlock = MakeShared<FGDKAsyncBlock>(nullptr, [Promise, WeakOperation = TWeakPtr<TOnlineAsyncOp<FCommerceQueryEntitlements>>(Op.AsShared())](class FGDKAsyncBlock* Block) { TSharedPtr<TOnlineAsyncOp<FCommerceQueryEntitlements>> Op = WeakOperation.Pin(); if (Op) { HRESULT Result = Block->GetStatus(); if (FAILED(Result)) { FOnlineError Error = Errors::FromHRESULT(Result); UE_LOGF(LogOnlineServices, Warning, "[%s]: Failed to query entitlements. Error %ls", __FUNCTION__, *Error.GetLogString()); Op->SetError(MoveTemp(Error)); } } else { UE_LOGF(LogOnlineServices, Warning, "[%s]: Opertion removed before async return.", __FUNCTION__); } Promise->EmplaceValue(); });
666 Вызывает Op.Data.Set<TSharedRef<FGDKAsyncBlock>>(UE_XBL_ASYNC_BLOCK_KEY_NAME, AsyncBlock)
668 Объявляет — HRESULT Result = XStoreQueryEntitledProductsAsync(StoreContextHandle, AllProductKinds, UINT32_MAX, *AsyncBlock);
669 Если (FAILED(Result))
671   Объявляет — FOnlineError Error = Errors::FromHRESULT(Result);
672   Вызывает UE_LOGF(LogOnlineServices, Warning, "[%s]: Failed to query entitlements. Error %ls", __FUNCTION__, *Error.GetLogString())
673   Вызывает Op.SetError(MoveTemp(Error))
674   Вызывает Promise->EmplaceValue()
675   Возвращает Future
677 Возвращает Future
```

<a id="sym-538268"></a>

## UE::Online::FCommerceXbl::QueryEntitlements::__anon8f52528d0f02::__anon8f52528d1002

Plugins/Online/Microsoft/OnlineServicesXbl/Source/Private/Online/CommerceXbl.cpp, строка 648 · function

```
UE::Online::FCommerceXbl::QueryEntitlements::__anon8f52528d0f02::__anon8f52528d1002(class FGDKAsyncBlock* Block)
```

Лямбда AST · строки 648–665

```
647 Захват лямбды — [Promise, WeakOperation = TWeakPtr<TOnlineAsyncOp<FCommerceQueryEntitlements>>(Op.AsShared())]
649 Объявляет — TSharedPtr<TOnlineAsyncOp<FCommerceQueryEntitlements>> Op = WeakOperation.Pin();
650 Если (Op)
652   Объявляет — HRESULT Result = Block->GetStatus();
653   Если (FAILED(Result))
655     Объявляет — FOnlineError Error = Errors::FromHRESULT(Result);
656     Вызывает UE_LOGF(LogOnlineServices, Warning, "[%s]: Failed to query entitlements. Error %ls", __FUNCTION__, *Error.GetLogString())
657     Вызывает Op->SetError(MoveTemp(Error))
660 Иначе
662   Вызывает UE_LOGF(LogOnlineServices, Warning, "[%s]: Opertion removed before async return.", __FUNCTION__)
664 Вызывает Promise->EmplaceValue()
```

<a id="sym-538269"></a>

## UE::Online::FCommerceXbl::QueryEntitlements::__anon8f52528d1102

Plugins/Online/Microsoft/OnlineServicesXbl/Source/Private/Online/CommerceXbl.cpp, строка 679 · function

```
UE::Online::FCommerceXbl::QueryEntitlements::__anon8f52528d1102(TOnlineAsyncOp<FCommerceQueryEntitlements>& Op)
```

Лямбда AST · строки 679–732

```
678 Захват лямбды — [this]
680 Объявляет — const TSharedRef<FGDKAsyncBlock>& AsyncBlock = GetOpDataChecked<TSharedRef<FGDKAsyncBlock>>(Op, UE_XBL_ASYNC_BLOCK_KEY_NAME);
682 Объявляет — XStoreProductQueryHandle QueryHandle = nullptr;
683 Объявляет — HRESULT Result = XStoreQueryEntitledProductsResult(*AsyncBlock, &QueryHandle);
685 Если (FAILED(Result))
687   Объявляет — FOnlineError Error = Errors::FromHRESULT(Result);
688   Вызывает UE_LOGF(LogOnlineServices, Warning, "[%s]: Query entitlements failed. Error %ls", __FUNCTION__, *Error.GetLogString())
689   Вызывает Op.SetError(MoveTemp(Error))
690   Завершает вызов без значения
692 Объявляет — const FCommerceQueryEntitlements::Params& Params = Op.GetParams();
695 Объявляет — TArray<FEntitlement> FoundEntitlements;
696 Объявляет — EnumerationWrapper Wrapper{ FOnlineAccountIdRegistryXbl::Get().Find(Params.LocalAccountId),&FoundEntitlements };
698 Записывает в Result значение XStoreEnumerateProductsQuery(QueryHandle, &Wrapper, [](const XStoreProduct* Product, void* Context) { EnumerationWrapper* Wrapper = static_cast<EnumerationWrapper*>(Context); if (Product) { Wrapper->Entitlements->Emplace(XStoreProductToFEntitlement(Product, Wrapper->XUID)); } return true; })
708 Если (FAILED(Result))
710   Объявляет — FOnlineError Error = Errors::FromHRESULT(Result);
711   Вызывает UE_LOGF(LogOnlineServices, Warning, "[%s]: Query entitlements failed to enumerate products. Error %ls", __FUNCTION__, *Error.GetLogString())
712   Вызывает Op.SetError(MoveTemp(Error))
713   Завершает вызов без значения
716 Объявляет — FScopeLock ScopeLock(&CachedEntitlementsLock);
717 Перебор — for (FEntitlement& Found : FoundEntitlements)
719   Вызывает CachedEntitlements.FindOrAdd(Params.LocalAccountId).Emplace(Found.EntitlementId, MoveTemp(Found))
722 Если (!XStoreProductsQueryHasMorePages(QueryHandle))
724   Вызывает XStoreCloseProductsQueryHandle(QueryHandle)
725   Вызывает Op.SetResult(FCommerceQueryEntitlements::Result{})
727 Иначе
729   Вызывает Op.Data.Set<XStoreProductQueryHandle>(UE_XBL_PRODUCT_KEY_NAME, QueryHandle)
```

<a id="sym-538270"></a>

## UE::Online::FCommerceXbl::QueryEntitlements::__anon8f52528d1102::__anon8f52528d1202

Plugins/Online/Microsoft/OnlineServicesXbl/Source/Private/Online/CommerceXbl.cpp, строка 699 · function

```
UE::Online::FCommerceXbl::QueryEntitlements::__anon8f52528d1102::__anon8f52528d1202(const XStoreProduct* Product, void* Context)
```

Лямбда AST · строки 699–706

```
698 Захват лямбды — []
700 Объявляет — EnumerationWrapper* Wrapper = static_cast<EnumerationWrapper*>(Context);
701 Если (Product)
703   Вызывает Wrapper->Entitlements->Emplace(XStoreProductToFEntitlement(Product, Wrapper->XUID))
705 Возвращает true
```

<a id="sym-538271"></a>

## UE::Online::FCommerceXbl::QueryEntitlements::__anon8f52528d1302

Plugins/Online/Microsoft/OnlineServicesXbl/Source/Private/Online/CommerceXbl.cpp, строка 733 · function

```
UE::Online::FCommerceXbl::QueryEntitlements::__anon8f52528d1302(TOnlineAsyncOp<FCommerceQueryEntitlements>& Op)
```

Лямбда AST · строки 733–800

```
732 Захват лямбды — [this]
734 Объявляет — XStoreProductQueryHandle ProductQueryHandle = GetOpDataChecked<XStoreProductQueryHandle>(Op, UE_XBL_PRODUCT_KEY_NAME);
735 Объявляет — TSharedRef<TPromise<TContinuationResult<void>>> Promise = MakeShared<TPromise<TContinuationResult<void>>>();
736 Объявляет — TFuture<TContinuationResult<void>> Future = Promise->GetFuture();
737 Если (!XStoreProductsQueryHasMorePages(ProductQueryHandle))
739   Вызывает Promise->EmplaceValue(TContinuationResult<void>::Complete())
740   Вызывает XStoreCloseProductsQueryHandle(ProductQueryHandle)
741   Вызывает Op.SetResult({ })
742   Возвращает Future
745 Объявляет — TSharedRef<FGDKAsyncBlock> AsyncBlock = MakeShared<FGDKAsyncBlock>(nullptr, [this, Promise, WeakOperation = TWeakPtr<TOnlineAsyncOp<FCommerceQueryEntitlements>>(Op.AsShared())](class FGDKAsyncBlock* Block) { TSharedPtr<TOnlineAsyncOp<FCommerceQueryEntitlements>> Op = WeakOperation.Pin(); if (Op && Block) { XStoreProductQueryHandle ProductQueryHandle = nullptr; const FCommerceQueryEntitlements::Params& Params = Op->GetParams(); HRESULT Result = XStoreProductsQueryNextPageResult(*Block, &ProductQueryHandle); TArray<FEntitlement> FoundEntitlements; EnumerationWrapper Wrapper{ FOnlineAccountIdRegistryXbl::Get().Find(Params.LocalAccountId),&FoundEntitlements }; if (FAILED(Result) || FAILED(XStoreEnumerateProductsQuery(ProductQueryHandle, &Wrapper, [](const XStoreProduct* Product, void* Context) { EnumerationWrapper* Wrapper = static_cast<EnumerationWrapper*>(Context); if (Product) { Wrapper->Entitlements->Emplace(XStoreProductToFEntitlement(Product, Wrapper->XUID)); } return true; }))) { FOnlineError Error = Errors::FromHRESULT(Result); UE_LOGF(LogOnlineServices, Warning, "[%s]: Failed to query products. Error %ls", __FUNCTION__, *Error.GetLogString()); Op->SetError(MoveTemp(Error)); Promise->EmplaceValue(TContinuationResult<void>::Complete()); } else { FScopeLock ScopeLock(&CachedEntitlementsLock); for (FEntitlement& Found : FoundEntitlements) { CachedEntitlements.FindOrAdd(Params.LocalAccountId).Emplace(Found.EntitlementId, MoveTemp(Found)); } Op->Data.Set<XStoreProductQueryHandle>(UE_XBL_PRODUCT_KEY_NAME, ProductQueryHandle); } } else { UE_LOGF(LogOnlineServices, Warning, "[%s]: Opertion removed before async return.", __FUNCTION__); } Promise->EmplaceValue(TContinuationResult<void>::Repeat()); });
789 Вызывает Op.Data.Set<TSharedRef<FGDKAsyncBlock>>(UE_XBL_ASYNC_BLOCK_KEY_NAME, AsyncBlock)
790 Объявляет — HRESULT Result = XStoreProductsQueryNextPageAsync(ProductQueryHandle, *AsyncBlock);
791 Если (FAILED(Result))
793   Вызывает Promise->EmplaceValue(TContinuationResult<void>::Complete())
794   Объявляет — FOnlineError Error = Errors::FromHRESULT(Result);
795   Вызывает UE_LOGF(LogOnlineServices, Warning, "[%s]: QueryProducts failed. Error %ls", __FUNCTION__, *Error.GetLogString())
796   Вызывает Op.SetError(MoveTemp(Error))
798 Вызывает XStoreCloseProductsQueryHandle(ProductQueryHandle)
799 Возвращает Future
```

<a id="sym-538272"></a>

## UE::Online::FCommerceXbl::QueryEntitlements::__anon8f52528d1302::__anon8f52528d1402

Plugins/Online/Microsoft/OnlineServicesXbl/Source/Private/Online/CommerceXbl.cpp, строка 747 · function

```
UE::Online::FCommerceXbl::QueryEntitlements::__anon8f52528d1302::__anon8f52528d1402(class FGDKAsyncBlock* Block)
```

Лямбда AST · строки 747–788

```
746 Захват лямбды — [this, Promise, WeakOperation = TWeakPtr<TOnlineAsyncOp<FCommerceQueryEntitlements>>(Op.AsShared())]
748 Объявляет — TSharedPtr<TOnlineAsyncOp<FCommerceQueryEntitlements>> Op = WeakOperation.Pin();
749 Если (Op && Block)
751   Объявляет — XStoreProductQueryHandle ProductQueryHandle = nullptr;
752   Объявляет — const FCommerceQueryEntitlements::Params& Params = Op->GetParams();
753   Объявляет — HRESULT Result = XStoreProductsQueryNextPageResult(*Block, &ProductQueryHandle);
754   Объявляет — TArray<FEntitlement> FoundEntitlements;
755   Объявляет — EnumerationWrapper Wrapper{ FOnlineAccountIdRegistryXbl::Get().Find(Params.LocalAccountId),&FoundEntitlements };
757   Если (FAILED(Result) || FAILED(XStoreEnumerateProductsQuery(ProductQueryHandle, &Wrapper, [](const XStoreProduct* Product, void* Context) { EnumerationWrapper* Wrapper = static_cast<EnumerationWrapper*>(Context); if (Product) { Wrapper->Entitlements->Emplace(XStoreProductToFEntitlement(Product, Wrapper->XUID)); } return true; })))
767     Объявляет — FOnlineError Error = Errors::FromHRESULT(Result);
768     Вызывает UE_LOGF(LogOnlineServices, Warning, "[%s]: Failed to query products. Error %ls", __FUNCTION__, *Error.GetLogString())
769     Вызывает Op->SetError(MoveTemp(Error))
770     Вызывает Promise->EmplaceValue(TContinuationResult<void>::Complete())
772   Иначе
774     Объявляет — FScopeLock ScopeLock(&CachedEntitlementsLock);
776     Перебор — for (FEntitlement& Found : FoundEntitlements)
778       Вызывает CachedEntitlements.FindOrAdd(Params.LocalAccountId).Emplace(Found.EntitlementId, MoveTemp(Found))
780     Вызывает Op->Data.Set<XStoreProductQueryHandle>(UE_XBL_PRODUCT_KEY_NAME, ProductQueryHandle)
783 Иначе
785   Вызывает UE_LOGF(LogOnlineServices, Warning, "[%s]: Opertion removed before async return.", __FUNCTION__)
787 Вызывает Promise->EmplaceValue(TContinuationResult<void>::Repeat())
```

<a id="sym-538273"></a>

## UE::Online::FCommerceXbl::QueryEntitlements::__anon8f52528d1302::__anon8f52528d1402::__anon8f52528d1502

Plugins/Online/Microsoft/OnlineServicesXbl/Source/Private/Online/CommerceXbl.cpp, строка 758 · function

```
UE::Online::FCommerceXbl::QueryEntitlements::__anon8f52528d1302::__anon8f52528d1402::__anon8f52528d1502(const XStoreProduct* Product, void* Context)
```

Лямбда AST · строки 758–765

```
757 Захват лямбды — []
759 Объявляет — EnumerationWrapper* Wrapper = static_cast<EnumerationWrapper*>(Context);
760 Если (Product)
762   Вызывает Wrapper->Entitlements->Emplace(XStoreProductToFEntitlement(Product, Wrapper->XUID))
764 Возвращает true
```

<a id="sym-538274"></a>

## UE::Online::FCommerceXbl::GetEntitlements

Plugins/Online/Microsoft/OnlineServicesXbl/Source/Private/Online/CommerceXbl.cpp, строка 807 · function

```
TOnlineResult<FCommerceGetEntitlements> UE::Online::FCommerceXbl::GetEntitlements(FCommerceGetEntitlements::Params && Params)
```

AST · строки 807–822

```
809 Если (!Services.Get<FAuthXbl>()->IsLoggedIn(Params.LocalAccountId))
811   Возвращает TOnlineResult<FCommerceGetEntitlements>(Errors::NotLoggedIn())
813 Объявляет — FScopeLock ScopeLock(&CachedEntitlementsLock);
815 Если (CachedEntitlements.Contains(Params.LocalAccountId))
817   Объявляет — TArray<FEntitlement> Entitlements;
818   Вызывает CachedEntitlements.FindChecked(Params.LocalAccountId).GenerateValueArray(Entitlements)
819   Возвращает TOnlineResult<FCommerceGetEntitlements>({ MoveTemp(Entitlements) })
821 Возвращает TOnlineResult<FCommerceGetEntitlements>(Errors::NotFound())
```

<a id="sym-538275"></a>

## UE::Online::FCommerceXbl::Checkout

Plugins/Online/Microsoft/OnlineServicesXbl/Source/Private/Online/CommerceXbl.cpp, строка 825 · function

```
TOnlineAsyncOpHandle<FCommerceCheckout> UE::Online::FCommerceXbl::Checkout(FCommerceCheckout::Params && InParams)
```

AST · строки 825–905

```
827 Объявляет — TOnlineAsyncOpRef<FCommerceCheckout> Op = GetOp<FCommerceCheckout>(MoveTemp(InParams));
829 Если (!Op->IsReady())
831   Объявляет — const FCommerceCheckout::Params& Params = Op->GetParams();
832   Если (!Params.LocalAccountId.IsValid())
834     Вызывает Op->SetError(Errors::InvalidParams())
835     Возвращает Op->GetHandle()
838   Вызывает Op->Then([this](TOnlineAsyncOp<FCommerceCheckout>& Op) { TSharedRef<TPromise<void>> Promise = MakeShared<TPromise<void>>(); TFuture<void> Future = Promise->GetFuture(); const FCommerceCheckout::Params& Params = Op.GetParams(); if (!Services.Get<FAuthXbl>()->IsLoggedIn(Params.LocalAccountId)) { Op.SetError(Errors::NotLoggedIn()); Promise->EmplaceValue(); return Future; } if (Params.Offers.Num()==0) { Op.SetError(Errors::InvalidParams()); Promise->EmplaceValue(); return Future; } UE_CLOGF(Params.Offers.Num() > 1,LogOnlineServices, Warning, "[%s]: Attempting to show purchase UI for more than 1 item. Xbox does not support this", __FUNCTION__); uint64 LocalXUID = FOnlineAccountIdRegistryXbl::Get().Find(Params.LocalAccountId); FGDKUserHandle GDKUserHandle = IGDKRuntimeModule::Get().GetUserHandleByXUserId(LocalXUID); XStoreContextHandle StoreContextHandle = GetStoreContextHandle(GDKUserHandle); TSharedRef<FGDKAsyncBlock> AsyncBlock = MakeShared<FGDKAsyncBlock>(nullptr, [Promise](class FGDKAsyncBlock* Block) { HRESULT Result = Block->GetStatus(); if (FAILED(Result)) { FOnlineError Error = Errors::FromHRESULT(Result); UE_LOGF(LogOnlineServices, Warning, "[%s]: Failed to show store UI. Error %ls", __FUNCTION__, *Error.GetLogString()); } Promise->EmplaceValue(); }); Op.Data.Set<TSharedRef<FGDKAsyncBlock>>(UE_XBL_ASYNC_BLOCK_KEY_NAME, AsyncBlock); // We can only show the UI for one item, so show for the first offer. HRESULT Result = XStoreShowPurchaseUIAsync(StoreContextHandle, TCHAR_TO_UTF8(*Params.Offers[0].OfferId), nullptr, nullptr, *AsyncBlock); if (FAILED(Result)) { FOnlineError Error = Errors::FromHRESULT(Result); UE_LOGF(LogOnlineServices, Warning, "[%s]: Failed to show store UI. Error %ls", __FUNCTION__, *Error.GetLogString()); Promise->EmplaceValue(); Op.SetError(MoveTemp(Error)); return Future; } return Future; }, FOnlineAsyncExecutionPolicy::RunOnThreadPool()).Then([this](TOnlineAsyncOp<FCommerceCheckout>& Op) { const TSharedRef<FGDKAsyncBlock>& AsyncBlock = GetOpDataChecked<TSharedRef<FGDKAsyncBlock>>(Op, UE_XBL_ASYNC_BLOCK_KEY_NAME); HRESULT Result = XStoreShowPurchaseUIResult(*AsyncBlock); if (FAILED(Result)) { FOnlineError Error = Errors::FromHRESULT(Result); UE_LOGF(LogOnlineServices, Warning, "[%s]: Failed to show store UI. Error %ls", __FUNCTION__, *Error.GetLogString()); Op.SetError(MoveTemp(Error)); return; } Op.SetResult(FCommerceCheckout::Result{}); })
902   Вызывает Op->Enqueue(Services.GetParallelQueue())
904 Возвращает Op->GetHandle()
```

<a id="sym-538276"></a>

## UE::Online::FCommerceXbl::Checkout::__anon8f52528d1602

Plugins/Online/Microsoft/OnlineServicesXbl/Source/Private/Online/CommerceXbl.cpp, строка 839 · function

```
UE::Online::FCommerceXbl::Checkout::__anon8f52528d1602(TOnlineAsyncOp<FCommerceCheckout>& Op)
```

Лямбда AST · строки 839–887

```
838 Захват лямбды — [this]
840 Объявляет — TSharedRef<TPromise<void>> Promise = MakeShared<TPromise<void>>();
841 Объявляет — TFuture<void> Future = Promise->GetFuture();
842 Объявляет — const FCommerceCheckout::Params& Params = Op.GetParams();
843 Если (!Services.Get<FAuthXbl>()->IsLoggedIn(Params.LocalAccountId))
845   Вызывает Op.SetError(Errors::NotLoggedIn())
846   Вызывает Promise->EmplaceValue()
847   Возвращает Future
850 Если (Params.Offers.Num()==0)
852   Вызывает Op.SetError(Errors::InvalidParams())
853   Вызывает Promise->EmplaceValue()
854   Возвращает Future
857 Вызывает UE_CLOGF(Params.Offers.Num() > 1,LogOnlineServices, Warning, "[%s]: Attempting to show purchase UI for more than 1 item. Xbox does not support this", __FUNCTION__)
859 Объявляет — uint64 LocalXUID = FOnlineAccountIdRegistryXbl::Get().Find(Params.LocalAccountId);
860 Объявляет — FGDKUserHandle GDKUserHandle = IGDKRuntimeModule::Get().GetUserHandleByXUserId(LocalXUID);
861 Объявляет — XStoreContextHandle StoreContextHandle = GetStoreContextHandle(GDKUserHandle);
863 Объявляет — TSharedRef<FGDKAsyncBlock> AsyncBlock = MakeShared<FGDKAsyncBlock>(nullptr, [Promise](class FGDKAsyncBlock* Block) { HRESULT Result = Block->GetStatus(); if (FAILED(Result)) { FOnlineError Error = Errors::FromHRESULT(Result); UE_LOGF(LogOnlineServices, Warning, "[%s]: Failed to show store UI. Error %ls", __FUNCTION__, *Error.GetLogString()); } Promise->EmplaceValue(); });
873 Вызывает Op.Data.Set<TSharedRef<FGDKAsyncBlock>>(UE_XBL_ASYNC_BLOCK_KEY_NAME, AsyncBlock)
877 Объявляет — HRESULT Result = XStoreShowPurchaseUIAsync(StoreContextHandle, TCHAR_TO_UTF8(*Params.Offers[0].OfferId), nullptr, nullptr, *AsyncBlock);
878 Если (FAILED(Result))
880   Объявляет — FOnlineError Error = Errors::FromHRESULT(Result);
881   Вызывает UE_LOGF(LogOnlineServices, Warning, "[%s]: Failed to show store UI. Error %ls", __FUNCTION__, *Error.GetLogString())
882   Вызывает Promise->EmplaceValue()
883   Вызывает Op.SetError(MoveTemp(Error))
884   Возвращает Future
886 Возвращает Future
```

<a id="sym-538277"></a>

## UE::Online::FCommerceXbl::Checkout::__anon8f52528d1602::__anon8f52528d1702

Plugins/Online/Microsoft/OnlineServicesXbl/Source/Private/Online/CommerceXbl.cpp, строка 864 · function

```
UE::Online::FCommerceXbl::Checkout::__anon8f52528d1602::__anon8f52528d1702(class FGDKAsyncBlock* Block)
```

Лямбда AST · строки 864–872

```
863 Захват лямбды — [Promise]
865 Объявляет — HRESULT Result = Block->GetStatus();
866 Если (FAILED(Result))
868   Объявляет — FOnlineError Error = Errors::FromHRESULT(Result);
869   Вызывает UE_LOGF(LogOnlineServices, Warning, "[%s]: Failed to show store UI. Error %ls", __FUNCTION__, *Error.GetLogString())
871 Вызывает Promise->EmplaceValue()
```

<a id="sym-538278"></a>

## UE::Online::FCommerceXbl::Checkout::__anon8f52528d1802

Plugins/Online/Microsoft/OnlineServicesXbl/Source/Private/Online/CommerceXbl.cpp, строка 889 · function

```
UE::Online::FCommerceXbl::Checkout::__anon8f52528d1802(TOnlineAsyncOp<FCommerceCheckout>& Op)
```

Лямбда AST · строки 889–901

```
888 Захват лямбды — [this]
890 Объявляет — const TSharedRef<FGDKAsyncBlock>& AsyncBlock = GetOpDataChecked<TSharedRef<FGDKAsyncBlock>>(Op, UE_XBL_ASYNC_BLOCK_KEY_NAME);
892 Объявляет — HRESULT Result = XStoreShowPurchaseUIResult(*AsyncBlock);
893 Если (FAILED(Result))
895   Объявляет — FOnlineError Error = Errors::FromHRESULT(Result);
896   Вызывает UE_LOGF(LogOnlineServices, Warning, "[%s]: Failed to show store UI. Error %ls", __FUNCTION__, *Error.GetLogString())
897   Вызывает Op.SetError(MoveTemp(Error))
898   Завершает вызов без значения
900 Вызывает Op.SetResult(FCommerceCheckout::Result{})
```

<a id="sym-538279"></a>

## UE::Online::FCommerceXbl::RedeemEntitlement

Plugins/Online/Microsoft/OnlineServicesXbl/Source/Private/Online/CommerceXbl.cpp, строка 907 · function

```
TOnlineAsyncOpHandle<FCommerceRedeemEntitlement> UE::Online::FCommerceXbl::RedeemEntitlement(FCommerceRedeemEntitlement::Params && InParams)
```

AST · строки 907–993

```
909 Объявляет — TOnlineAsyncOpRef<FCommerceRedeemEntitlement> Op = GetOp<FCommerceRedeemEntitlement>(MoveTemp(InParams));
911 Если (!Op->IsReady())
913   Объявляет — const FCommerceRedeemEntitlement::Params& Params = Op->GetParams();
914   Если (!Params.LocalAccountId.IsValid())
916     Вызывает Op->SetError(Errors::InvalidParams())
917     Возвращает Op->GetHandle()
920   Вызывает Op->Then([this](TOnlineAsyncOp<FCommerceRedeemEntitlement>& Op) { TSharedRef<TPromise<void>> Promise = MakeShared<TPromise<void>>(); TFuture<void> Future = Promise->GetFuture(); const FCommerceRedeemEntitlement::Params& Params = Op.GetParams(); if (!Services.Get<FAuthXbl>()->IsLoggedIn(Params.LocalAccountId)) { Promise->EmplaceValue(); Op.SetError(Errors::NotLoggedIn()); return Future; } FScopeLock ScopeLock(&CachedEntitlementsLock); if (!CachedEntitlements.Contains(Params.LocalAccountId)) { Promise->EmplaceValue(); Op.SetError(Errors::InvalidUser()); return Future; } if (!CachedEntitlements[Params.LocalAccountId].Contains(Params.EntitlementId)) { Promise->EmplaceValue(); Op.SetError(Errors::InvalidParams()); return Future; } TSharedRef<FGDKAsyncBlock> AsyncBlock = MakeShared<FGDKAsyncBlock>(nullptr, [Promise, WeakOperation = TWeakPtr<TOnlineAsyncOp<FCommerceRedeemEntitlement>>(Op.AsShared())](class FGDKAsyncBlock* Block) { TSharedPtr<TOnlineAsyncOp<FCommerceRedeemEntitlement>> Op = WeakOperation.Pin(); if (Op) { HRESULT Result = Block->GetStatus(); if (FAILED(Result)) { FOnlineError Error = Errors::FromHRESULT(Result); UE_LOGF(LogOnlineServices, Warning, "[%s]: Failed redeem entitlement. Error %ls", __FUNCTION__, *Error.GetLogString()); Op->SetError(MoveTemp(Error)); } } else { UE_LOGF(LogOnlineServices, Warning, "[%s]: Opertion removed before async return.", __FUNCTION__); } Promise->EmplaceValue(); delete Block; }); FString ProductId = CachedEntitlements[Params.LocalAccountId][Params.EntitlementId].ProductId; uint64 LocalXUID = FOnlineAccountIdRegistryXbl::Get().Find(Params.LocalAccountId); FGDKUserHandle GDKUserHandle = IGDKRuntimeModule::Get().GetUserHandleByXUserId(LocalXUID); XStoreContextHandle StoreContextHandle = GetStoreContextHandle(GDKUserHandle); GUID TrackingID = {}; //CDA used for tracking redeem events on MS service, should we be retaining this ? HRESULT Result = XStoreReportConsumableFulfillmentAsync( StoreContextHandle, TCHAR_TO_UTF8(*ProductId), Params.Quantity, TrackingID, *AsyncBlock); if (FAILED(Result)) { Promise->EmplaceValue(); FOnlineError Error = Errors::FromHRESULT(Result); UE_LOGF(LogOnlineServices, Warning, "[%s]: Failed redeem entitlement. Error %ls", __FUNCTION__, *Error.GetLogString()); Op.SetError(MoveTemp(Error)); return Future; } return Future; },FOnlineAsyncExecutionPolicy::RunOnThreadPool())
990   Вызывает Op->Enqueue(Services.GetParallelQueue())
992 Возвращает Op->GetHandle()
```

<a id="sym-538280"></a>

## UE::Online::FCommerceXbl::RedeemEntitlement::__anon8f52528d1902

Plugins/Online/Microsoft/OnlineServicesXbl/Source/Private/Online/CommerceXbl.cpp, строка 921 · function

```
UE::Online::FCommerceXbl::RedeemEntitlement::__anon8f52528d1902(TOnlineAsyncOp<FCommerceRedeemEntitlement>& Op)
```

Лямбда AST · строки 921–989

```
920 Захват лямбды — [this]
923 Объявляет — TSharedRef<TPromise<void>> Promise = MakeShared<TPromise<void>>();
924 Объявляет — TFuture<void> Future = Promise->GetFuture();
925 Объявляет — const FCommerceRedeemEntitlement::Params& Params = Op.GetParams();
926 Если (!Services.Get<FAuthXbl>()->IsLoggedIn(Params.LocalAccountId))
928   Вызывает Promise->EmplaceValue()
929   Вызывает Op.SetError(Errors::NotLoggedIn())
930   Возвращает Future
932 Объявляет — FScopeLock ScopeLock(&CachedEntitlementsLock);
934 Если (!CachedEntitlements.Contains(Params.LocalAccountId))
936   Вызывает Promise->EmplaceValue()
937   Вызывает Op.SetError(Errors::InvalidUser())
938   Возвращает Future
940 Если (!CachedEntitlements[Params.LocalAccountId].Contains(Params.EntitlementId))
942   Вызывает Promise->EmplaceValue()
943   Вызывает Op.SetError(Errors::InvalidParams())
944   Возвращает Future
947 Объявляет — TSharedRef<FGDKAsyncBlock> AsyncBlock = MakeShared<FGDKAsyncBlock>(nullptr, [Promise, WeakOperation = TWeakPtr<TOnlineAsyncOp<FCommerceRedeemEntitlement>>(Op.AsShared())](class FGDKAsyncBlock* Block) { TSharedPtr<TOnlineAsyncOp<FCommerceRedeemEntitlement>> Op = WeakOperation.Pin(); if (Op) { HRESULT Result = Block->GetStatus(); if (FAILED(Result)) { FOnlineError Error = Errors::FromHRESULT(Result); UE_LOGF(LogOnlineServices, Warning, "[%s]: Failed redeem entitlement. Error %ls", __FUNCTION__, *Error.GetLogString()); Op->SetError(MoveTemp(Error)); } } else { UE_LOGF(LogOnlineServices, Warning, "[%s]: Opertion removed before async return.", __FUNCTION__); } Promise->EmplaceValue(); delete Block; });
969 Объявляет — FString ProductId = CachedEntitlements[Params.LocalAccountId][Params.EntitlementId].ProductId;
970 Объявляет — uint64 LocalXUID = FOnlineAccountIdRegistryXbl::Get().Find(Params.LocalAccountId);
971 Объявляет — FGDKUserHandle GDKUserHandle = IGDKRuntimeModule::Get().GetUserHandleByXUserId(LocalXUID);
972 Объявляет — XStoreContextHandle StoreContextHandle = GetStoreContextHandle(GDKUserHandle);
973 Объявляет — GUID TrackingID = {};
974 Объявляет — HRESULT Result = XStoreReportConsumableFulfillmentAsync( StoreContextHandle, TCHAR_TO_UTF8(*ProductId), Params.Quantity, TrackingID, *AsyncBlock);
980 Если (FAILED(Result))
982   Вызывает Promise->EmplaceValue()
983   Объявляет — FOnlineError Error = Errors::FromHRESULT(Result);
984   Вызывает UE_LOGF(LogOnlineServices, Warning, "[%s]: Failed redeem entitlement. Error %ls", __FUNCTION__, *Error.GetLogString())
985   Вызывает Op.SetError(MoveTemp(Error))
986   Возвращает Future
988 Возвращает Future
```

<a id="sym-538281"></a>

## UE::Online::FCommerceXbl::RedeemEntitlement::__anon8f52528d1902::__anon8f52528d1a02

Plugins/Online/Microsoft/OnlineServicesXbl/Source/Private/Online/CommerceXbl.cpp, строка 949 · function

```
UE::Online::FCommerceXbl::RedeemEntitlement::__anon8f52528d1902::__anon8f52528d1a02(class FGDKAsyncBlock* Block)
```

Лямбда AST · строки 949–967

```
948 Захват лямбды — [Promise, WeakOperation = TWeakPtr<TOnlineAsyncOp<FCommerceRedeemEntitlement>>(Op.AsShared())]
950 Объявляет — TSharedPtr<TOnlineAsyncOp<FCommerceRedeemEntitlement>> Op = WeakOperation.Pin();
951 Если (Op)
953   Объявляет — HRESULT Result = Block->GetStatus();
954   Если (FAILED(Result))
956     Объявляет — FOnlineError Error = Errors::FromHRESULT(Result);
957     Вызывает UE_LOGF(LogOnlineServices, Warning, "[%s]: Failed redeem entitlement. Error %ls", __FUNCTION__, *Error.GetLogString())
958     Вызывает Op->SetError(MoveTemp(Error))
961 Иначе
963   Вызывает UE_LOGF(LogOnlineServices, Warning, "[%s]: Opertion removed before async return.", __FUNCTION__)
965 Вызывает Promise->EmplaceValue()
966 Операция — delete Block
```

<a id="sym-538282"></a>

## UE::Online::FCommerceXbl::CleanupContextHandles

Plugins/Online/Microsoft/OnlineServicesXbl/Source/Private/Online/CommerceXbl.cpp, строка 995 · function

```
void UE::Online::FCommerceXbl::CleanupContextHandles()
```

AST · строки 995–1012

```
997 Объявляет — FScopeLock ScopeLock(&StoreContextsLock);
999 Вызывает UE_LOGF(LogOnlineServices, Verbose, "[%s]: Closing all context handles", __FUNCTION__)
1001 Перебор — for (TPair<FGDKUserHandle, XStoreContextHandle>& Entry : StoreContexts)
1003   Если (Entry.Value != nullptr)
1006     Вызывает XStoreCloseContextHandle(Entry.Value)
1007     Записывает в Entry.Value значение nullptr
1011 Вызывает StoreContexts.Reset()
```

<a id="sym-538283"></a>

## UE::Online::FCommerceXbl::GetStoreContextHandle

Plugins/Online/Microsoft/OnlineServicesXbl/Source/Private/Online/CommerceXbl.cpp, строка 1014 · function

```
XStoreContextHandle UE::Online::FCommerceXbl::GetStoreContextHandle(FGDKUserHandle GDKUser)
```

AST · строки 1014–1042

```
1016 Если (bStoreContextHandlesInvalidated)
1018   Вызывает CleanupContextHandles()
1019   Записывает в bStoreContextHandlesInvalidated значение false
1022 Объявляет — FScopeLock ScopeLock(&StoreContextsLock);
1025 Вызывает check(!IsInGameThread())
1027 Объявляет — XStoreContextHandle Result = nullptr;
1029 Если (StoreContexts.Contains(GDKUser))
1031   Записывает в Result значение StoreContexts[GDKUser]
1033 Иначе
1035   Если (XStoreCreateContext(GDKUser, &Result) == S_OK && Result != nullptr)
1037     Вызывает StoreContexts.Add(GDKUser, Result)
1041 Возвращает Result
```

<a id="sym-538284"></a>

## UE::Online::FConnectivityXbl::PostInitialize

Plugins/Online/Microsoft/OnlineServicesXbl/Source/Private/Online/ConnectivityXbl.cpp, строка 18 · function

```
void UE::Online::FConnectivityXbl::PostInitialize()
```

AST · строки 18–23

```
21 Вызывает FCoreDelegates::OnNetworkConnectionStatusChanged.AddRaw(this, &FConnectivityXbl::OnNetworkConnectionStatusChanged)
22 Записывает в ConnectionStatus значение FGenericPlatformMisc::GetNetworkConnectionStatus() == ENetworkConnectionStatus::Connected ? EOnlineServicesConnectionStatus::Connected : EOnlineServicesConnectionStatus::NotConnected
```

<a id="sym-538285"></a>

## UE::Online::FConnectivityXbl::PreShutdown

Plugins/Online/Microsoft/OnlineServicesXbl/Source/Private/Online/ConnectivityXbl.cpp, строка 24 · function

```
void UE::Online::FConnectivityXbl::PreShutdown()
```

Передаёт управление FCoreDelegates::OnNetworkConnectionStatusChanged.RemoveAll с аргументами this. Сам вызов записан как отдельная инструкция.

AST · строки 24–27

```
26 Вызывает FCoreDelegates::OnNetworkConnectionStatusChanged.RemoveAll(this)
```

<a id="sym-538286"></a>

## UE::Online::FConnectivityXbl::OnNetworkConnectionStatusChanged

Plugins/Online/Microsoft/OnlineServicesXbl/Source/Private/Online/ConnectivityXbl.cpp, строка 30 · function

```
void UE::Online::FConnectivityXbl::OnNetworkConnectionStatusChanged(ENetworkConnectionStatus LastConnectionState,ENetworkConnectionStatus NewConnectionState)
```

AST · строки 30–46

```
32 Объявляет — EOnlineServicesConnectionStatus OldConnectionStatus = ConnectionStatus;
33 Записывает в ConnectionStatus значение NewConnectionState == ENetworkConnectionStatus::Connected ? EOnlineServicesConnectionStatus::Connected : EOnlineServicesConnectionStatus::NotConnected
34 Вызывает UE_LOGF(LogOnlineServices, Log, "[%s]: %ls", __FUNCTION__, LexToString(ConnectionStatus))
36 Если (ConnectionStatus == OldConnectionStatus)
38   Завершает вызов без значения
41 Объявляет — FConnectionStatusChanged Params;
42 Записывает в Params.ServiceName значение Services.GetServiceConfigName()
43 Записывает в Params.PreviousStatus значение OldConnectionStatus
44 Записывает в Params.CurrentStatus значение ConnectionStatus
45 Вызывает OnConnectionStatusChangedEvent.Broadcast(Params)
```

<a id="sym-538287"></a>

## UE::Online::FEventsXbl::TriggerEvent

Plugins/Online/Microsoft/OnlineServicesXbl/Source/Private/Online/EventsXbl.cpp, строка 19 · function

```
bool UE::Online::FEventsXbl::TriggerEvent(const FAccountId & PlayerId,const TCHAR * EventName,const FOnlineEventParams & EventParams)
```

AST · строки 19–110

```
21 Если (XGameRuntimeIsFeatureAvailable(XGameRuntimeFeature::XGameEvent) == false)
23   Вызывает UE_LOGF(LogOnlineServices, Warning, "[%s]: Event System not Available.", __FUNCTION__)
24   Возвращает false
27 Если (!PlayerId.IsValid())
29   Вызывает UE_LOGF(LogOnlineServices, Warning, "[%s]: Invalid AccountID.", __FUNCTION__)
30   Возвращает false
33 Если (!Service->Get<FAuthXbl>()->IsLoggedIn(PlayerId))
35   Вызывает UE_LOGF(LogOnlineServices, Warning, "[%s]: Account not signed in.", __FUNCTION__)
36   Возвращает false
39 Объявляет — uint64 XUID = FOnlineAccountIdRegistryXbl::Get().Find(PlayerId);
40 Если (XUID == 0)
42   Вызывает UE_LOGF(LogOnlineServices, Warning, "[%s]: Failed to find XUID for user %ls.", __FUNCTION__, *ToString(PlayerId))
43   Возвращает false
46 Если (EventName == nullptr)
48   Вызывает UE_LOGF(LogOnlineServices, Warning, "[%s]: Invalid Event Name.", __FUNCTION__)
49   Возвращает false
52 Объявляет — FGDKContextHandle GDKContext = Service->ContextManager->GetGDKContext(FOnlineAccountIdRegistryXbl::Get().Find(PlayerId));
54 Если (!GDKContext.IsValid())
56   Вызывает UE_LOGF(LogOnlineServices, Warning, "[%s]: Failed to find find GDK context for user %ls.", __FUNCTION__, *ToString(PlayerId))
57   Возвращает false
60 Объявляет — TSharedRef<FJsonObject> JsonObject(new FJsonObject());
62 Перебор — for (const TPair< FString, FSchemaVariant >& Pair : EventParams)
64   Объявляет — ESchemaAttributeType ValueType = Pair.Value.GetType();
65   Объявляет — const FString& FieldName = Pair.Key;
66   Выбор ветви — switch (ValueType)
68     Ветка ESchemaAttributeType::Int64
70       Вызывает JsonObject->SetNumberField(FieldName, static_cast<double>(Pair.Value.GetInt64()))
71       Выходит из ближайшего цикла или switch — break;
73     Ветка ESchemaAttributeType::Double
75       Вызывает JsonObject->SetNumberField(FieldName, Pair.Value.GetDouble())
76       Выходит из ближайшего цикла или switch — break;
78     Ветка ESchemaAttributeType::String
80       Вызывает JsonObject->SetStringField(FieldName, Pair.Value.GetString())
81       Выходит из ближайшего цикла или switch — break;
83     Ветка ESchemaAttributeType::Bool
85       Вызывает JsonObject->SetBoolField(FieldName, Pair.Value.GetBoolean())
86       Выходит из ближайшего цикла или switch — break;
88     Ветка default
90       Вызывает UE_LOGF(LogOnlineServices, Warning, "[%s]: Unsupported argument type in event [%ls] for field [%ls].", __FUNCTION__, EventName, *FieldName)
91       Возвращает false
96 Объявляет — FString DimensionsJson;
97 Объявляет — auto JsonWriter = TJsonWriterFactory<TCHAR, TCondensedJsonPrintPolicy<TCHAR> >::Create(&DimensionsJson);
98 Вызывает FJsonSerializer::Serialize(JsonObject, JsonWriter)
99 Вызывает JsonWriter->Close()
101 Вызывает GDK_SCOPE_NOT_TIME_SENSITIVE()
102 Объявляет — HRESULT Result = XblEventsWriteInGameEvent(GDKContext, TCHAR_TO_UTF8(EventName), TCHAR_TO_UTF8(*DimensionsJson), "{}");
103 Если (Result != S_OK)
105   Вызывает UE_LOGF(LogOnlineServices, VeryVerbose, "[%s]: XblEventsWriteInGameEvent Failed for event: %ls.", __FUNCTION__, EventName)
106   Возвращает false
108 Вызывает UE_LOGF(LogOnlineServices, VeryVerbose, "[%s]: XblEventsWriteInGameEvent Succeeded for event: %ls.", __FUNCTION__, EventName)
109 Возвращает true
```

<a id="sym-538288"></a>

## UE::Online::FEventsXbl::FEventsXbl

Plugins/Online/Microsoft/OnlineServicesXbl/Source/Private/Online/EventsXbl.h, строка 32 · function

```
UE::Online::FEventsXbl::FEventsXbl(FOnlineServicesXbl * InService)
```

Выполняет присваивание Service из InService. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 32–32

```
32 Записывает в Service значение InService
```

<a id="sym-538289"></a>

## UE::Online::FEventsXbl::~FEventsXbl

Plugins/Online/Microsoft/OnlineServicesXbl/Source/Private/Online/EventsXbl.h, строка 34 · prototype

```
UE::Online::FEventsXbl::~FEventsXbl()
```

Явное объявление · строки 34–34

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-538290"></a>

## UE::Online::FEventsXbl::TriggerEvent

Plugins/Online/Microsoft/OnlineServicesXbl/Source/Private/Online/EventsXbl.h, строка 44 · prototype

```
bool UE::Online::FEventsXbl::TriggerEvent(const FAccountId & PlayerId,const TCHAR * EventName,const FOnlineEventParams & EventParams)
```

[Разбор связанной реализации](symbols-0539.md#sym-538287)

Комментарий исходника

```
Calls an event

@param PlayerId	- Id of the player to call the event on
@param Name		- Name of requested event
@param Parms		- Parameters that will be passed directly to the event
```

<a id="sym-538291"></a>

## UE::Online::FOnlineServicesXbl::FOnlineServicesXbl

Plugins/Online/Microsoft/OnlineServicesXbl/Source/Private/Online/OnlineServicesXbl.cpp, строка 46 · function

```
UE::Online::FOnlineServicesXbl::FOnlineServicesXbl(FName InInstanceName,FName InInstanceConfigName)
```

AST · строки 46–51

```
47 Инициализирует — : FOnlineServicesCommon(TEXT("Xbox"), InInstanceName, InInstanceConfigName) , ContextManager(new FUserContextsManagerXbl(this)) , EventLauncher( new FEventsXbl(this))
50 Пустое тело функции.
```

<a id="sym-538292"></a>

## UE::Online::FOnlineServicesXbl::RegisterComponents

Plugins/Online/Microsoft/OnlineServicesXbl/Source/Private/Online/OnlineServicesXbl.cpp, строка 53 · function

```
void UE::Online::FOnlineServicesXbl::RegisterComponents()
```

AST · строки 53–68

```
55 Вызывает Components.Register<FAuthXbl>(*this)
56 Вызывает Components.Register<FConnectivityXbl>(*this)
57 Вызывает Components.Register<FUserInfoXbl>(*this)
58 Вызывает Components.Register<FPresenceXbl>(*this)
59 Вызывает Components.Register<FSocialXbl>(*this)
60 Вызывает Components.Register<FPrivilegesXbl>(*this)
61 Вызывает Components.Register<FCommerceXbl>(*this)
62 Вызывает Components.Register<FTitleFileXbl>(*this)
63 Вызывает Components.Register<FUserFileXbl>(*this)
64 Вызывает Components.Register<FAchievementsXbl>(*this)
65 Вызывает Components.Register<FStatsXbl>(*this)
67 Вызывает FOnlineServicesCommon::RegisterComponents()
```

<a id="sym-538293"></a>

## UE::Online::FOnlineServicesXbl::Initialize

Plugins/Online/Microsoft/OnlineServicesXbl/Source/Private/Online/OnlineServicesXbl.cpp, строка 70 · function

```
void UE::Online::FOnlineServicesXbl::Initialize()
```

AST · строки 70–75

```
73 Вызывает InitializeXblByConfig()
74 Вызывает Super::Initialize()
```

<a id="sym-538294"></a>

## UE::Online::FOnlineServicesXbl::PostInitialize

Plugins/Online/Microsoft/OnlineServicesXbl/Source/Private/Online/OnlineServicesXbl.cpp, строка 76 · function

```
void UE::Online::FOnlineServicesXbl::PostInitialize()
```

AST · строки 76–100

```
78 Вызывает Super::PostInitialize()
80 Записывает в ServiceCallRoutedHandlerContext значение XblAddServiceCallRoutedHandler( [](XblServiceCallRoutedArgs args, void* context) { const char* HttpMethod = nullptr; const char* HttpUrl = nullptr; HCHttpCallRequestGetUrl(args.call, &HttpMethod, &HttpUrl); const char* HttpRequestBody = nullptr; HCHttpCallRequestGetRequestBodyString(args.call, &HttpRequestBody); UE_LOGF(LogOnlineServices, Verbose, "[URL]: %ls %ls", UTF8_TO_TCHAR(HttpMethod), UTF8_TO_TCHAR(HttpUrl)); if (HttpRequestBody) { UE_LOGF(LogOnlineServices, Verbose, "[RequestBody]: %ls", UTF8_TO_TCHAR(HttpRequestBody)); } UE_LOGF(LogOnlineServices, Verbose, ""); UE_LOGF(LogOnlineServices, Verbose, "[Response]: %ls", UTF8_TO_TCHAR(args.fullResponseFormatted)); UE_LOGF(LogOnlineServices, Verbose, ""); } , nullptr)
```

<a id="sym-538295"></a>

## UE::Online::FOnlineServicesXbl::PostInitialize::__anon4b3fc18b0102

Plugins/Online/Microsoft/OnlineServicesXbl/Source/Private/Online/OnlineServicesXbl.cpp, строка 82 · function

```
UE::Online::FOnlineServicesXbl::PostInitialize::__anon4b3fc18b0102(XblServiceCallRoutedArgs args, void* context)
```

Лямбда AST · строки 82–98

```
81 Захват лямбды — []
83 Объявляет — const char* HttpMethod = nullptr;
84 Объявляет — const char* HttpUrl = nullptr;
85 Вызывает HCHttpCallRequestGetUrl(args.call, &HttpMethod, &HttpUrl)
87 Объявляет — const char* HttpRequestBody = nullptr;
88 Вызывает HCHttpCallRequestGetRequestBodyString(args.call, &HttpRequestBody)
90 Вызывает UE_LOGF(LogOnlineServices, Verbose, "[URL]: %ls %ls", UTF8_TO_TCHAR(HttpMethod), UTF8_TO_TCHAR(HttpUrl))
91 Если (HttpRequestBody)
93   Вызывает UE_LOGF(LogOnlineServices, Verbose, "[RequestBody]: %ls", UTF8_TO_TCHAR(HttpRequestBody))
95 Вызывает UE_LOGF(LogOnlineServices, Verbose, "")
96 Вызывает UE_LOGF(LogOnlineServices, Verbose, "[Response]: %ls", UTF8_TO_TCHAR(args.fullResponseFormatted))
97 Вызывает UE_LOGF(LogOnlineServices, Verbose, "")
```

<a id="sym-538296"></a>

## UE::Online::FOnlineServicesXbl::PreShutdown

Plugins/Online/Microsoft/OnlineServicesXbl/Source/Private/Online/OnlineServicesXbl.cpp, строка 101 · function

```
void UE::Online::FOnlineServicesXbl::PreShutdown()
```

AST · строки 101–106

```
103 Вызывает XblRemoveServiceCallRoutedHandler(ServiceCallRoutedHandlerContext)
104 Записывает в ServiceCallRoutedHandlerContext значение 0
105 Вызывает Super::PreShutdown()
```

<a id="sym-538297"></a>

## UE::Online::FOnlineServicesXbl::GetOnlineEnvironment

Plugins/Online/Microsoft/OnlineServicesXbl/Source/Private/Online/OnlineServicesXbl.cpp, строка 108 · function

```
EOnlineEnvironment UE::Online::FOnlineServicesXbl::GetOnlineEnvironment() const
```

AST · строки 108–125

```
110 Объявляет — FOnlineServicesXblConfig Config;
111 Вызывает LoadConfig(Config)
113 Объявляет — FString SandboxIdString(IGDKRuntimeModule::Get().GetXboxSandboxId());
114 Если (SandboxIdString.Equals(TEXT("RETAIL")) || Config.RetailSandboxes.Contains(SandboxIdString))
116   Возвращает EOnlineEnvironment::Production
119 Если (SandboxIdString.StartsWith(TEXT("CERT")) || SandboxIdString.EndsWith(TEXT(".99")) || SandboxIdString.EndsWith(TEXT(".98")) || Config.CertSandboxes.Contains(SandboxIdString))
121   Возвращает EOnlineEnvironment::Certification
124 Возвращает EOnlineEnvironment::Development
```

<a id="sym-538298"></a>

## UE::Online::FOnlineServicesXbl::InitializeXblByConfig

Plugins/Online/Microsoft/OnlineServicesXbl/Source/Private/Online/OnlineServicesXbl.cpp, строка 127 · function

```
void UE::Online::FOnlineServicesXbl::InitializeXblByConfig()
```

AST · строки 127–136

```
129 Объявляет — UTF8CHAR ServiceConfigurationID[XBL_SCID_LENGTH];
130 Вызывает ZeroMemory(ServiceConfigurationID, XBL_SCID_LENGTH)
131 Вызывает FPlatformString::Convert(ServiceConfigurationID, XBL_SCID_LENGTH, *IGDKRuntimeModule::Get().GetPrimaryServiceConfigId())
133 Объявляет — XblInitArgs xblInit = {nullptr, (const char*)ServiceConfigurationID };
134 Объявляет — HRESULT Result = XblInitialize(&xblInit);
135 Вызывает check(SUCCEEDED(Result))
```

<a id="sym-538299"></a>

## UE::Online::FOnlineServicesXblModule::StartupModule

Plugins/Online/Microsoft/OnlineServicesXbl/Source/Private/Online/OnlineServicesXblModule.cpp, строка 17 · prototype

```
void UE::Online::FOnlineServicesXblModule::StartupModule()
```

[Разбор связанной реализации](symbols-0539.md#sym-538303)

<a id="sym-538300"></a>

## UE::Online::FOnlineServicesXblModule::ShutdownModule

Plugins/Online/Microsoft/OnlineServicesXbl/Source/Private/Online/OnlineServicesXblModule.cpp, строка 18 · prototype

```
void UE::Online::FOnlineServicesXblModule::ShutdownModule()
```

[Разбор связанной реализации](symbols-0539.md#sym-538304)

<a id="sym-538301"></a>

## UE::Online::FOnlineServicesFactoryXbl::~FOnlineServicesFactoryXbl

Plugins/Online/Microsoft/OnlineServicesXbl/Source/Private/Online/OnlineServicesXblModule.cpp, строка 25 · function

```
UE::Online::FOnlineServicesFactoryXbl::~FOnlineServicesFactoryXbl()
```

AST · строки 25–25

```
25 Пустое тело функции.
```

<a id="sym-538302"></a>

## UE::Online::FOnlineServicesFactoryXbl::Create

Plugins/Online/Microsoft/OnlineServicesXbl/Source/Private/Online/OnlineServicesXblModule.cpp, строка 26 · function

```
TSharedPtr<IOnlineServices> UE::Online::FOnlineServicesFactoryXbl::Create(FName InInstanceName,FName InInstanceConfigName)
```

AST · строки 26–29

```
28 Возвращает MakeShared<FOnlineServicesXbl>(InInstanceName, InInstanceConfigName)
```

<a id="sym-538303"></a>

## UE::Online::FOnlineServicesXblModule::StartupModule

Plugins/Online/Microsoft/OnlineServicesXbl/Source/Private/Online/OnlineServicesXblModule.cpp, строка 33 · function

```
void UE::Online::FOnlineServicesXblModule::StartupModule()
```

AST · строки 33–44

```
36 Объявляет — const FName OnlineServicesInterfaceModuleName = TEXT("OnlineServicesInterface");
37 Если (!FModuleManager::Get().IsModuleLoaded(OnlineServicesInterfaceModuleName))
39   Вызывает FModuleManager::Get().LoadModuleChecked(OnlineServicesInterfaceModuleName)
42 Вызывает FOnlineServicesRegistry::Get().RegisterServicesFactory(EOnlineServices::Xbox, MakeUnique<FOnlineServicesFactoryXbl>())
43 Вызывает FOnlineIdRegistryRegistry::Get().RegisterAccountIdRegistry(EOnlineServices::Xbox, &FOnlineAccountIdRegistryXbl::Get())
```

<a id="sym-538304"></a>

## UE::Online::FOnlineServicesXblModule::ShutdownModule

Plugins/Online/Microsoft/OnlineServicesXbl/Source/Private/Online/OnlineServicesXblModule.cpp, строка 46 · function

```
void UE::Online::FOnlineServicesXblModule::ShutdownModule()
```

AST · строки 46–50

```
48 Вызывает FOnlineServicesRegistry::Get().UnregisterServicesFactory(EOnlineServices::Xbox)
49 Вызывает FOnlineIdRegistryRegistry::Get().UnregisterAccountIdRegistry(EOnlineServices::Xbox)
```

<a id="sym-538305"></a>

## IMPLEMENT_MODULE

Plugins/Online/Microsoft/OnlineServicesXbl/Source/Private/Online/OnlineServicesXblModule.cpp, строка 54 · prototype

```
IMPLEMENT_MODULE(UE::Online::FOnlineServicesXblModule,OnlineServicesXbl)
```

[Одноимённые определения макроса](macros.md#macro-656)

<a id="sym-538306"></a>

## UE::Online::ToPresenceStatus

Plugins/Online/Microsoft/OnlineServicesXbl/Source/Private/Online/PresenceXbl.cpp, строка 20 · function

```
EUserPresenceStatus UE::Online::ToPresenceStatus(const XblPresenceUserState & OnlineStatus)
```

AST · строки 20–34

```
22 Выбор ветви — switch (OnlineStatus)
24   Ветка XblPresenceUserState::Online
25     Возвращает EUserPresenceStatus::Online
26   Ветка XblPresenceUserState::Away
27     Возвращает EUserPresenceStatus::Away
28   Ветка XblPresenceUserState::Offline
29     Возвращает EUserPresenceStatus::Offline
30   Ветка XblPresenceUserState::Unknown
31   Ветка default
32     Возвращает EUserPresenceStatus::Unknown
33 Операция — ;
```

<a id="sym-538307"></a>

## UE::Online::ParsePresenceFromDeviceRecords

Plugins/Online/Microsoft/OnlineServicesXbl/Source/Private/Online/PresenceXbl.cpp, строка 36 · function

```
void UE::Online::ParsePresenceFromDeviceRecords(TSharedRef<FUserPresence> & Presence,const XblPresenceDeviceRecord * UserDeviceRecords,const uint64 NumDeviceRecords,const uint32 TitleId)
```

AST · строки 36–59

```
38 Записывает в Presence->GameStatus значение EUserPresenceGameStatus::Unknown
39 Записывает в Presence->RichPresenceString значение FString()
42 Цикл — for (uint64 DeviceIndex = 0; DeviceIndex < NumDeviceRecords; ++DeviceIndex)
44   Объявляет — uint64 TitleRecords = UserDeviceRecords[DeviceIndex].titleRecordsCount;
45   Цикл — for (uint64 TitleIndex = 0; TitleIndex < TitleRecords; ++TitleIndex)
47     Объявляет — const XblPresenceTitleRecord& TitleRecord = UserDeviceRecords[DeviceIndex].titleRecords[TitleIndex];
48     Если (TitleId == TitleRecord.titleId)
50       Записывает в Presence->GameStatus значение EUserPresenceGameStatus::PlayingThisGame
51       Записывает в Presence->RichPresenceString значение UTF8_TO_TCHAR(TitleRecord.richPresenceString)
53     Иначе
55       Записывает в Presence->GameStatus значение EUserPresenceGameStatus::PlayingOtherGame
```

<a id="sym-538308"></a>

## UE::Online::FPresenceXbl::FPresenceXbl

Plugins/Online/Microsoft/OnlineServicesXbl/Source/Private/Online/PresenceXbl.cpp, строка 60 · function

```
UE::Online::FPresenceXbl::FPresenceXbl(FOnlineServicesXbl & InServices)
```

AST · строки 60–65

```
61 Инициализирует — : FPresenceCommon(InServices) , Services(InServices)
63 Пустое тело функции.
```

<a id="sym-538309"></a>

## UE::Online::FPresenceXbl::Initialize

Plugins/Online/Microsoft/OnlineServicesXbl/Source/Private/Online/PresenceXbl.cpp, строка 67 · function

```
void UE::Online::FPresenceXbl::Initialize()
```

AST · строки 67–75

```
69 Записывает в TitleId значение IGDKRuntimeModule::Get().GetTitleId()
70 Вызывает FPresenceCommon::Initialize()
72 Записывает в TitleStatusUpdatedHandle значение static_cast<FOnlineServicesXbl&>(Services).ContextManager->OnTitleStatusUpdate().Add(this, &FPresenceXbl::TitleStatusUpdate)
73 Записывает в OnlineStatusUpdateHandle значение static_cast<FOnlineServicesXbl&>(Services).ContextManager->OnOnlineStatusUpdate().Add(this, &FPresenceXbl::OnlineStatusUpdate)
```

<a id="sym-538310"></a>

## UE::Online::FPresenceXbl::PreShutdown

Plugins/Online/Microsoft/OnlineServicesXbl/Source/Private/Online/PresenceXbl.cpp, строка 77 · function

```
void UE::Online::FPresenceXbl::PreShutdown()
```

AST · строки 77–84

```
79 Вызывает FPresenceCommon::PreShutdown()
81 Вызывает TitleStatusUpdatedHandle.Unbind()
82 Вызывает OnlineStatusUpdateHandle.Unbind()
```

<a id="sym-538311"></a>

## UE::Online::FPresenceXbl::Tick

Plugins/Online/Microsoft/OnlineServicesXbl/Source/Private/Online/PresenceXbl.cpp, строка 86 · function

```
void UE::Online::FPresenceXbl::Tick(float DeltaSeconds)
```

AST · строки 86–88

```
87 Пустое тело функции.
```

<a id="sym-538312"></a>

## UE::Online::FPresenceXbl::FindOrCreatePresence

Plugins/Online/Microsoft/OnlineServicesXbl/Source/Private/Online/PresenceXbl.cpp, строка 93 · function

```
TSharedRef<FUserPresence> UE::Online::FPresenceXbl::FindOrCreatePresence(FAccountId LocalAccountId,FAccountId PresenceAccountId)
```

AST · строки 93–105

```
95 Объявляет — TMap<FAccountId, TSharedRef<FUserPresence>>& LocalUserPresenceList = PresenceLists.FindOrAdd(LocalAccountId);
96 Если (const TSharedRef<FUserPresence>* const ExistingPresence = LocalUserPresenceList.Find(PresenceAccountId))
98   Возвращает *ExistingPresence
101 Объявляет — TSharedRef<FUserPresence> UserPresence = MakeShared<FUserPresence>();
102 Записывает в UserPresence->AccountId значение PresenceAccountId
103 Вызывает LocalUserPresenceList.Emplace(PresenceAccountId, UserPresence)
104 Возвращает UserPresence
```

<a id="sym-538313"></a>

## UE::Online::FPresenceXbl::FindPresenceEntriesAndObservingLocalUsers

Plugins/Online/Microsoft/OnlineServicesXbl/Source/Private/Online/PresenceXbl.cpp, строка 107 · function

```
void UE::Online::FPresenceXbl::FindPresenceEntriesAndObservingLocalUsers(FAccountId PresenceAccountId,TArray<TSharedRef<FUserPresence>> & OutEntries,TArray<FAccountId> & OutObservers)
```

AST · строки 107–117

```
109 Перебор — for (TPair<FAccountId, TMap<FAccountId, TSharedRef<FUserPresence>>>& List: PresenceLists)
111   Если (TSharedRef<FUserPresence>* Presence = List.Value.Find(PresenceAccountId))
113     Вызывает OutObservers.Add(List.Key)
114     Вызывает OutEntries.Add(*Presence)
```

<a id="sym-538314"></a>

## UE::Online::FPresenceXbl::QueryPresence

Plugins/Online/Microsoft/OnlineServicesXbl/Source/Private/Online/PresenceXbl.cpp, строка 119 · function

```
TOnlineAsyncOpHandle<FQueryPresence> UE::Online::FPresenceXbl::QueryPresence(FQueryPresence::Params && InParams)
```

AST · строки 119–244

```
121 Объявляет — TOnlineAsyncOpRef<FQueryPresence> Op = GetJoinableOp<FQueryPresence>(MoveTemp(InParams));
122 Если (!Op->IsReady())
124   Объявляет — const FQueryPresence::Params& Params = Op->GetParams();
125   Если (!Params.LocalAccountId.IsValid())
127     Вызывает Op->SetError(Errors::InvalidParams())
128     Возвращает Op->GetHandle()
131   Вызывает Op->Then([this](TOnlineAsyncOp<FQueryPresence>& Op) { TSharedRef<TPromise<void>> Promise = MakeShared<TPromise<void>>(); TFuture<void> Future = Promise->GetFuture(); TSharedRef<FGDKAsyncBlock> AsyncBlock = MakeShared<FGDKAsyncBlock>(nullptr, [Promise](class FGDKAsyncBlock*) { Promise->EmplaceValue(); }); Op.Data.Set<TSharedRef<FGDKAsyncBlock>>(UE_XBL_ASYNC_BLOCK_KEY_NAME, AsyncBlock); const FQueryPresence::Params& Params = Op.GetParams(); uint64 XUID = FOnlineAccountIdRegistryXbl::Get().Find(Params.TargetAccountId ); if (XUID == 0) { Op.SetError(Errors::InvalidUser()); Promise->EmplaceValue(); UE_LOGF(LogOnlineServices, Warning, "[%s]: No XUID for target user.", __FUNCTION__); } FGDKContextHandle GDKContext = static_cast<FOnlineServicesXbl&>(Services).ContextManager->GetGDKContext(FOnlineAccountIdRegistryXbl::Get().Find(Params.LocalAccountId)); if(Params.bListenToChanges) { XblPresenceTrackUsers(GDKContext, &XUID,1); } else { XblPresenceStopTrackingUsers(GDKContext, &XUID, 1); } HRESULT Result = XblPresenceGetPresenceAsync(GDKContext, XUID, *AsyncBlock); if (FAILED(Result)) { FOnlineError Error = Errors::FromHRESULT(Result); Op.SetError(MoveTemp(Error)); Promise->EmplaceValue(); UE_LOGF(LogOnlineServices, Warning, "[%s]: Failed to request presence. Error %ls", __FUNCTION__, *Error.GetLogString()); } return Future; }).Then([this](TOnlineAsyncOp<FQueryPresence>& Op) { const TSharedRef<FGDKAsyncBlock>& AsyncBlock = GetOpDataChecked<TSharedRef<FGDKAsyncBlock>>(Op, UE_XBL_ASYNC_BLOCK_KEY_NAME); XblPresenceRecordHandle PresenceRecordHandle; HRESULT Result = XblPresenceGetPresenceResult(*AsyncBlock, &PresenceRecordHandle); if (FAILED(Result)) { FOnlineError Error = Errors::FromHRESULT(Result); Op.SetError(MoveTemp(Error)); UE_LOGF(LogOnlineServices, Warning, "[%s]: Failed to get presence records. Error %ls", __FUNCTION__, *Error.GetLogString()); return; } uint64 UserXuid = 0; XblPresenceUserState UserOnlineStatus; uint64 NumDeviceRecords = 0; const XblPresenceDeviceRecord* UserDeviceRecords; HRESULT IdResult = XblPresenceRecordGetXuid(PresenceRecordHandle, &UserXuid); HRESULT StatusResult = XblPresenceRecordGetUserState(PresenceRecordHandle, &UserOnlineStatus); HRESULT DeviceResult = XblPresenceRecordGetDeviceRecords(PresenceRecordHandle, &UserDeviceRecords, &NumDeviceRecords); if (FAILED(IdResult)) { FOnlineError Error = Errors::FromHRESULT(IdResult); Op.SetError(MoveTemp(Error)); UE_LOGF(LogOnlineServices, Verbose, "[%s]: Failed to parse presence record. Error %ls", __FUNCTION__, *Error.GetLogString()); return; } if (FAILED(StatusResult)) { FOnlineError Error = Errors::FromHRESULT(StatusResult); Op.SetError(MoveTemp(Error)); UE_LOGF(LogOnlineServices, Verbose, "[%s]: Failed to parse presence record. Error %ls", __FUNCTION__, *Error.GetLogString()); return; } if (FAILED(DeviceResult)) { FOnlineError Error = Errors::FromHRESULT(DeviceResult); Op.SetError(MoveTemp(Error)); UE_LOGF(LogOnlineServices, Verbose, "[%s]: Failed to parse presence record. Error %ls", __FUNCTION__, *Error.GetLogString()); return; } FAccountId UserAccountId = FOnlineAccountIdRegistryXbl::Get().Find(UserXuid); if (!UserAccountId.IsValid()) { Op.SetError(Errors::InvalidUser()); UE_LOGF(LogOnlineServices, Verbose, "[%s]: No local account ID register for returned presence.", __FUNCTION__); } const FQueryPresence::Params& Params = Op.GetParams(); TSharedRef<FUserPresence> Presence = FindOrCreatePresence(Params.LocalAccountId, UserAccountId); Presence->Status = ToPresenceStatus(UserOnlineStatus); Presence->StatusString = LexToString(ToPresenceStatus(UserOnlineStatus)); ParsePresenceFromDeviceRecords(Presence, UserDeviceRecords, NumDeviceRecords, TitleId); ///** Session state */ CDATODO get multiplayer activities //EUserPresenceJoinability Joinability = EUserPresenceJoinability::Unknown; ///** Session keys */ //FPresenceProperties Properties; XblPresenceRecordCloseHandle(PresenceRecordHandle); Op.SetResult(FQueryPresence::Result{ MoveTemp(Presence) }); })
241   Вызывает Op->Enqueue(Services.GetParallelQueue())
243 Возвращает Op->GetHandle()
```

<a id="sym-538315"></a>

## UE::Online::FPresenceXbl::QueryPresence::__anon264531f70102

Plugins/Online/Microsoft/OnlineServicesXbl/Source/Private/Online/PresenceXbl.cpp, строка 132 · function

```
UE::Online::FPresenceXbl::QueryPresence::__anon264531f70102(TOnlineAsyncOp<FQueryPresence>& Op)
```

Лямбда AST · строки 132–173

```
131 Захват лямбды — [this]
133 Объявляет — TSharedRef<TPromise<void>> Promise = MakeShared<TPromise<void>>();
134 Объявляет — TFuture<void> Future = Promise->GetFuture();
136 Объявляет — TSharedRef<FGDKAsyncBlock> AsyncBlock = MakeShared<FGDKAsyncBlock>(nullptr, [Promise](class FGDKAsyncBlock*) { Promise->EmplaceValue(); });
140 Вызывает Op.Data.Set<TSharedRef<FGDKAsyncBlock>>(UE_XBL_ASYNC_BLOCK_KEY_NAME, AsyncBlock)
142 Объявляет — const FQueryPresence::Params& Params = Op.GetParams();
145 Объявляет — uint64 XUID = FOnlineAccountIdRegistryXbl::Get().Find(Params.TargetAccountId );
146 Если (XUID == 0)
148   Вызывает Op.SetError(Errors::InvalidUser())
149   Вызывает Promise->EmplaceValue()
150   Вызывает UE_LOGF(LogOnlineServices, Warning, "[%s]: No XUID for target user.", __FUNCTION__)
153 Объявляет — FGDKContextHandle GDKContext = static_cast<FOnlineServicesXbl&>(Services).ContextManager->GetGDKContext(FOnlineAccountIdRegistryXbl::Get().Find(Params.LocalAccountId));
155 Если (Params.bListenToChanges)
157   Вызывает XblPresenceTrackUsers(GDKContext, &XUID,1)
159 Иначе
161   Вызывает XblPresenceStopTrackingUsers(GDKContext, &XUID, 1)
163 Объявляет — HRESULT Result = XblPresenceGetPresenceAsync(GDKContext, XUID, *AsyncBlock);
164 Если (FAILED(Result))
166   Объявляет — FOnlineError Error = Errors::FromHRESULT(Result);
167   Вызывает Op.SetError(MoveTemp(Error))
168   Вызывает Promise->EmplaceValue()
169   Вызывает UE_LOGF(LogOnlineServices, Warning, "[%s]: Failed to request presence. Error %ls", __FUNCTION__, *Error.GetLogString())
172 Возвращает Future
```

<a id="sym-538316"></a>

## UE::Online::FPresenceXbl::QueryPresence::__anon264531f70102::__anon264531f70202

Plugins/Online/Microsoft/OnlineServicesXbl/Source/Private/Online/PresenceXbl.cpp, строка 137 · function

```
UE::Online::FPresenceXbl::QueryPresence::__anon264531f70102::__anon264531f70202(class FGDKAsyncBlock*)
```

Лямбда AST · строки 137–139

```
136 Захват лямбды — [Promise]
138 Вызывает Promise->EmplaceValue()
```

<a id="sym-538317"></a>

## UE::Online::FPresenceXbl::QueryPresence::__anon264531f70302

Plugins/Online/Microsoft/OnlineServicesXbl/Source/Private/Online/PresenceXbl.cpp, строка 174 · function

```
UE::Online::FPresenceXbl::QueryPresence::__anon264531f70302(TOnlineAsyncOp<FQueryPresence>& Op)
```

Лямбда AST · строки 174–239

```
173 Захват лямбды — [this]
175 Объявляет — const TSharedRef<FGDKAsyncBlock>& AsyncBlock = GetOpDataChecked<TSharedRef<FGDKAsyncBlock>>(Op, UE_XBL_ASYNC_BLOCK_KEY_NAME);
178 Объявляет — XblPresenceRecordHandle PresenceRecordHandle;
179 Объявляет — HRESULT Result = XblPresenceGetPresenceResult(*AsyncBlock, &PresenceRecordHandle);
180 Если (FAILED(Result))
182   Объявляет — FOnlineError Error = Errors::FromHRESULT(Result);
183   Вызывает Op.SetError(MoveTemp(Error))
184   Вызывает UE_LOGF(LogOnlineServices, Warning, "[%s]: Failed to get presence records. Error %ls", __FUNCTION__, *Error.GetLogString())
185   Завершает вызов без значения
188 Объявляет — uint64 UserXuid = 0;
189 Объявляет — XblPresenceUserState UserOnlineStatus;
190 Объявляет — uint64 NumDeviceRecords = 0;
191 Объявляет — const XblPresenceDeviceRecord* UserDeviceRecords;
193 Объявляет — HRESULT IdResult = XblPresenceRecordGetXuid(PresenceRecordHandle, &UserXuid);
194 Объявляет — HRESULT StatusResult = XblPresenceRecordGetUserState(PresenceRecordHandle, &UserOnlineStatus);
195 Объявляет — HRESULT DeviceResult = XblPresenceRecordGetDeviceRecords(PresenceRecordHandle, &UserDeviceRecords, &NumDeviceRecords);
197 Если (FAILED(IdResult))
199   Объявляет — FOnlineError Error = Errors::FromHRESULT(IdResult);
200   Вызывает Op.SetError(MoveTemp(Error))
201   Вызывает UE_LOGF(LogOnlineServices, Verbose, "[%s]: Failed to parse presence record. Error %ls", __FUNCTION__, *Error.GetLogString())
202   Завершает вызов без значения
204 Если (FAILED(StatusResult))
206   Объявляет — FOnlineError Error = Errors::FromHRESULT(StatusResult);
207   Вызывает Op.SetError(MoveTemp(Error))
208   Вызывает UE_LOGF(LogOnlineServices, Verbose, "[%s]: Failed to parse presence record. Error %ls", __FUNCTION__, *Error.GetLogString())
209   Завершает вызов без значения
211 Если (FAILED(DeviceResult))
213   Объявляет — FOnlineError Error = Errors::FromHRESULT(DeviceResult);
214   Вызывает Op.SetError(MoveTemp(Error))
215   Вызывает UE_LOGF(LogOnlineServices, Verbose, "[%s]: Failed to parse presence record. Error %ls", __FUNCTION__, *Error.GetLogString())
216   Завершает вызов без значения
219 Объявляет — FAccountId UserAccountId = FOnlineAccountIdRegistryXbl::Get().Find(UserXuid);
220 Если (!UserAccountId.IsValid())
222   Вызывает Op.SetError(Errors::InvalidUser())
223   Вызывает UE_LOGF(LogOnlineServices, Verbose, "[%s]: No local account ID register for returned presence.", __FUNCTION__)
225 Объявляет — const FQueryPresence::Params& Params = Op.GetParams();
226 Объявляет — TSharedRef<FUserPresence> Presence = FindOrCreatePresence(Params.LocalAccountId, UserAccountId);
227 Записывает в Presence->Status значение ToPresenceStatus(UserOnlineStatus)
228 Записывает в Presence->StatusString значение LexToString(ToPresenceStatus(UserOnlineStatus))
229 Вызывает ParsePresenceFromDeviceRecords(Presence, UserDeviceRecords, NumDeviceRecords, TitleId)
235 Вызывает XblPresenceRecordCloseHandle(PresenceRecordHandle)
238 Вызывает Op.SetResult(FQueryPresence::Result{ MoveTemp(Presence) })
```

<a id="sym-538318"></a>

## UE::Online::FPresenceXbl::BatchQueryPresence

Plugins/Online/Microsoft/OnlineServicesXbl/Source/Private/Online/PresenceXbl.cpp, строка 246 · function

```
TOnlineAsyncOpHandle<FBatchQueryPresence> UE::Online::FPresenceXbl::BatchQueryPresence(FBatchQueryPresence::Params && InParams)
```

AST · строки 246–383

```
248 Объявляет — TOnlineAsyncOpRef<FBatchQueryPresence> Op = GetJoinableOp<FBatchQueryPresence>(MoveTemp(InParams));
249 Если (!Op->IsReady())
251   Объявляет — const FBatchQueryPresence::Params& Params = Op->GetParams();
252   Если (Params.TargetAccountIds.IsEmpty())
254     Вызывает Op->SetError(Errors::InvalidParams())
255     Возвращает Op->GetHandle()
258   Вызывает Op->Then([this](TOnlineAsyncOp<FBatchQueryPresence>& Op) { TSharedRef<TPromise<void>> Promise = MakeShared<TPromise<void>>(); TFuture<void> Future = Promise->GetFuture(); TSharedRef<FGDKAsyncBlock> AsyncBlock = MakeShared<FGDKAsyncBlock>(nullptr, [Promise](class FGDKAsyncBlock*) { Promise->EmplaceValue(); }); Op.Data.Set<TSharedRef<FGDKAsyncBlock>>(UE_XBL_ASYNC_BLOCK_KEY_NAME, AsyncBlock); const FBatchQueryPresence::Params& Params = Op.GetParams(); TArray<uint64> XUIDs; for (const FAccountId& TargetAccountId : Params.TargetAccountIds) { if (uint64 XUID = FOnlineAccountIdRegistryXbl::Get().Find(TargetAccountId)) { XUIDs.Add(XUID); } else { UE_LOGF(LogOnlineServices, Verbose, "[%s]: No XUIDs for target users  %ls", __FUNCTION__, *ToString(TargetAccountId)); } } if (XUIDs.IsEmpty()) { Op.SetError(Errors::InvalidUser()); Promise->EmplaceValue(); UE_LOGF(LogOnlineServices, Warning, "[%s]: No XUIDs for target users.", __FUNCTION__); } FGDKContextHandle GDKContext = static_cast<FOnlineServicesXbl&>(Services).ContextManager->GetGDKContext(FOnlineAccountIdRegistryXbl::Get().Find(Params.LocalAccountId)); XblPresenceQueryFilters Filter{}; Filter.detailLevel = XblPresenceDetailLevel::All; if (Params.bListenToChanges) { XblPresenceTrackUsers(GDKContext, XUIDs.GetData(), XUIDs.Num()); } else { XblPresenceStopTrackingUsers(GDKContext, XUIDs.GetData(), XUIDs.Num()); } HRESULT Result = XblPresenceGetPresenceForMultipleUsersAsync(GDKContext, XUIDs.GetData(), XUIDs.Num(), &Filter, *AsyncBlock); if (FAILED(Result)) { FOnlineError Error = Errors::FromHRESULT(Result); Op.SetError(MoveTemp(Error)); Promise->EmplaceValue(); UE_LOGF(LogOnlineServices, Warning, "[%s]: Failed to request presence. Error %ls", __FUNCTION__, *Error.GetLogString()); } return Future; }).Then([this](TOnlineAsyncOp<FBatchQueryPresence>& Op) { const TSharedRef<FGDKAsyncBlock>& AsyncBlock = GetOpDataChecked<TSharedRef<FGDKAsyncBlock>>(Op, UE_XBL_ASYNC_BLOCK_KEY_NAME); size_t NumResults = 0; HRESULT Result = XblPresenceGetPresenceForMultipleUsersResultCount(*AsyncBlock, &NumResults); if (FAILED(Result)) { FOnlineError Error = Errors::FromHRESULT(Result); Op.SetError(MoveTemp(Error)); UE_LOGF(LogOnlineServices, Warning, "[%s]: Failed to get presence record count. Error %ls", __FUNCTION__, *Error.GetLogString()); return; } XblPresenceRecordHandle* PresenceRecordHandles = new XblPresenceRecordHandle[NumResults]; Result = XblPresenceGetPresenceForMultipleUsersResult(*AsyncBlock, PresenceRecordHandles, NumResults); if (FAILED(Result)) { FOnlineError Error = Errors::FromHRESULT(Result); Op.SetError(MoveTemp(Error)); UE_LOGF(LogOnlineServices, Warning, "[%s]: Failed to get presence records. Error %ls", __FUNCTION__, *Error.GetLogString()); return; } FBatchQueryPresence::Result BatchResult; for (int i = 0; i < NumResults; ++i) { uint64 UserXuid = 0; XblPresenceUserState UserOnlineStatus; uint64 NumDeviceRecords = 0; const XblPresenceDeviceRecord* UserDeviceRecords; HRESULT IdResult = XblPresenceRecordGetXuid(PresenceRecordHandles[i], &UserXuid); HRESULT StatusResult = XblPresenceRecordGetUserState(PresenceRecordHandles[i], &UserOnlineStatus); HRESULT DeviceResult = XblPresenceRecordGetDeviceRecords(PresenceRecordHandles[i], &UserDeviceRecords, &NumDeviceRecords); if (FAILED(IdResult) || FAILED(StatusResult) || FAILED(DeviceResult)) { UE_LOGF(LogOnlineServices, Verbose, "[%s]: Failed to parse presence record.", __FUNCTION__); continue; } const FBatchQueryPresence::Params& Params = Op.GetParams(); FAccountId UserAccountId = FOnlineAccountIdRegistryXbl::Get().Find(UserXuid); if (!UserAccountId.IsValid()) { UE_LOGF(LogOnlineServices, Verbose, "[%s]: No local account ID register for returned presence.", __FUNCTION__); continue; } TSharedRef<FUserPresence> Presence = FindOrCreatePresence(Params.LocalAccountId, UserAccountId); BatchResult.Presences.Emplace(Presence); Presence->Status = ToPresenceStatus(UserOnlineStatus); Presence->StatusString = LexToString(ToPresenceStatus(UserOnlineStatus)); ParsePresenceFromDeviceRecords(Presence, UserDeviceRecords, NumDeviceRecords, TitleId); ///** Session state */ CDATODO get multiplayer activities ? //EUserPresenceJoinability Joinability = EUserPresenceJoinability::Unknown; ///** Session keys */ //FPresenceProperties Properties; } for (int i = 0; i < NumResults; ++i) { XblPresenceRecordCloseHandle(PresenceRecordHandles[i]); } Op.SetResult(MoveTemp(BatchResult)); })
380   Вызывает Op->Enqueue(Services.GetParallelQueue())
382 Возвращает Op->GetHandle()
```

<a id="sym-538319"></a>

## UE::Online::FPresenceXbl::BatchQueryPresence::__anon264531f70402

Plugins/Online/Microsoft/OnlineServicesXbl/Source/Private/Online/PresenceXbl.cpp, строка 259 · function

```
UE::Online::FPresenceXbl::BatchQueryPresence::__anon264531f70402(TOnlineAsyncOp<FBatchQueryPresence>& Op)
```

Лямбда AST · строки 259–313

```
258 Захват лямбды — [this]
260 Объявляет — TSharedRef<TPromise<void>> Promise = MakeShared<TPromise<void>>();
261 Объявляет — TFuture<void> Future = Promise->GetFuture();
263 Объявляет — TSharedRef<FGDKAsyncBlock> AsyncBlock = MakeShared<FGDKAsyncBlock>(nullptr, [Promise](class FGDKAsyncBlock*) { Promise->EmplaceValue(); });
267 Вызывает Op.Data.Set<TSharedRef<FGDKAsyncBlock>>(UE_XBL_ASYNC_BLOCK_KEY_NAME, AsyncBlock)
269 Объявляет — const FBatchQueryPresence::Params& Params = Op.GetParams();
271 Объявляет — TArray<uint64> XUIDs;
272 Перебор — for (const FAccountId& TargetAccountId : Params.TargetAccountIds)
274   Если (uint64 XUID = FOnlineAccountIdRegistryXbl::Get().Find(TargetAccountId))
276     Вызывает XUIDs.Add(XUID)
278   Иначе
280     Вызывает UE_LOGF(LogOnlineServices, Verbose, "[%s]: No XUIDs for target users  %ls", __FUNCTION__, *ToString(TargetAccountId))
284 Если (XUIDs.IsEmpty())
286   Вызывает Op.SetError(Errors::InvalidUser())
287   Вызывает Promise->EmplaceValue()
288   Вызывает UE_LOGF(LogOnlineServices, Warning, "[%s]: No XUIDs for target users.", __FUNCTION__)
291 Объявляет — FGDKContextHandle GDKContext = static_cast<FOnlineServicesXbl&>(Services).ContextManager->GetGDKContext(FOnlineAccountIdRegistryXbl::Get().Find(Params.LocalAccountId));
292 Объявляет — XblPresenceQueryFilters Filter{};
293 Записывает в Filter.detailLevel значение XblPresenceDetailLevel::All
295 Если (Params.bListenToChanges)
297   Вызывает XblPresenceTrackUsers(GDKContext, XUIDs.GetData(), XUIDs.Num())
299 Иначе
301   Вызывает XblPresenceStopTrackingUsers(GDKContext, XUIDs.GetData(), XUIDs.Num())
303 Объявляет — HRESULT Result = XblPresenceGetPresenceForMultipleUsersAsync(GDKContext, XUIDs.GetData(), XUIDs.Num(), &Filter, *AsyncBlock);
304 Если (FAILED(Result))
306   Объявляет — FOnlineError Error = Errors::FromHRESULT(Result);
307   Вызывает Op.SetError(MoveTemp(Error))
308   Вызывает Promise->EmplaceValue()
309   Вызывает UE_LOGF(LogOnlineServices, Warning, "[%s]: Failed to request presence. Error %ls", __FUNCTION__, *Error.GetLogString())
312 Возвращает Future
```

<a id="sym-538320"></a>

## UE::Online::FPresenceXbl::BatchQueryPresence::__anon264531f70402::__anon264531f70502

Plugins/Online/Microsoft/OnlineServicesXbl/Source/Private/Online/PresenceXbl.cpp, строка 264 · function

```
UE::Online::FPresenceXbl::BatchQueryPresence::__anon264531f70402::__anon264531f70502(class FGDKAsyncBlock*)
```

Лямбда AST · строки 264–266

```
263 Захват лямбды — [Promise]
265 Вызывает Promise->EmplaceValue()
```

<a id="sym-538321"></a>

## UE::Online::FPresenceXbl::BatchQueryPresence::__anon264531f70602

Plugins/Online/Microsoft/OnlineServicesXbl/Source/Private/Online/PresenceXbl.cpp, строка 314 · function

```
UE::Online::FPresenceXbl::BatchQueryPresence::__anon264531f70602(TOnlineAsyncOp<FBatchQueryPresence>& Op)
```

Лямбда AST · строки 314–378

```
313 Захват лямбды — [this]
315 Объявляет — const TSharedRef<FGDKAsyncBlock>& AsyncBlock = GetOpDataChecked<TSharedRef<FGDKAsyncBlock>>(Op, UE_XBL_ASYNC_BLOCK_KEY_NAME);
316 Объявляет — size_t NumResults = 0;
317 Объявляет — HRESULT Result = XblPresenceGetPresenceForMultipleUsersResultCount(*AsyncBlock, &NumResults);
318 Если (FAILED(Result))
320   Объявляет — FOnlineError Error = Errors::FromHRESULT(Result);
321   Вызывает Op.SetError(MoveTemp(Error))
322   Вызывает UE_LOGF(LogOnlineServices, Warning, "[%s]: Failed to get presence record count. Error %ls", __FUNCTION__, *Error.GetLogString())
323   Завершает вызов без значения
326 Объявляет — XblPresenceRecordHandle* PresenceRecordHandles = new XblPresenceRecordHandle[NumResults];
327 Записывает в Result значение XblPresenceGetPresenceForMultipleUsersResult(*AsyncBlock, PresenceRecordHandles, NumResults)
328 Если (FAILED(Result))
330   Объявляет — FOnlineError Error = Errors::FromHRESULT(Result);
331   Вызывает Op.SetError(MoveTemp(Error))
332   Вызывает UE_LOGF(LogOnlineServices, Warning, "[%s]: Failed to get presence records. Error %ls", __FUNCTION__, *Error.GetLogString())
333   Завершает вызов без значения
335 Объявляет — FBatchQueryPresence::Result BatchResult;
337 Цикл — for (int i = 0; i < NumResults; ++i)
339   Объявляет — uint64 UserXuid = 0;
340   Объявляет — XblPresenceUserState UserOnlineStatus;
341   Объявляет — uint64 NumDeviceRecords = 0;
342   Объявляет — const XblPresenceDeviceRecord* UserDeviceRecords;
344   Объявляет — HRESULT IdResult = XblPresenceRecordGetXuid(PresenceRecordHandles[i], &UserXuid);
345   Объявляет — HRESULT StatusResult = XblPresenceRecordGetUserState(PresenceRecordHandles[i], &UserOnlineStatus);
346   Объявляет — HRESULT DeviceResult = XblPresenceRecordGetDeviceRecords(PresenceRecordHandles[i], &UserDeviceRecords, &NumDeviceRecords);
348   Если (FAILED(IdResult) || FAILED(StatusResult) || FAILED(DeviceResult))
350     Вызывает UE_LOGF(LogOnlineServices, Verbose, "[%s]: Failed to parse presence record.", __FUNCTION__)
351     Переходит к следующей итерации — continue;
354   Объявляет — const FBatchQueryPresence::Params& Params = Op.GetParams();
355   Объявляет — FAccountId UserAccountId = FOnlineAccountIdRegistryXbl::Get().Find(UserXuid);
356   Если (!UserAccountId.IsValid())
358     Вызывает UE_LOGF(LogOnlineServices, Verbose, "[%s]: No local account ID register for returned presence.", __FUNCTION__)
359     Переходит к следующей итерации — continue;
361   Объявляет — TSharedRef<FUserPresence> Presence = FindOrCreatePresence(Params.LocalAccountId, UserAccountId);
362   Вызывает BatchResult.Presences.Emplace(Presence)
363   Записывает в Presence->Status значение ToPresenceStatus(UserOnlineStatus)
364   Записывает в Presence->StatusString значение LexToString(ToPresenceStatus(UserOnlineStatus))
365   Вызывает ParsePresenceFromDeviceRecords(Presence, UserDeviceRecords, NumDeviceRecords, TitleId)
372 Цикл — for (int i = 0; i < NumResults; ++i)
374   Вызывает XblPresenceRecordCloseHandle(PresenceRecordHandles[i])
377 Вызывает Op.SetResult(MoveTemp(BatchResult))
```

<a id="sym-538322"></a>

## UE::Online::FPresenceXbl::GetCachedPresence

Plugins/Online/Microsoft/OnlineServicesXbl/Source/Private/Online/PresenceXbl.cpp, строка 385 · function

```
TOnlineResult<FGetCachedPresence> UE::Online::FPresenceXbl::GetCachedPresence(FGetCachedPresence::Params && Params)
```

AST · строки 385–397

```
387 Если (TMap<FAccountId, TSharedRef<FUserPresence>>* PresenceList = PresenceLists.Find(Params.LocalAccountId))
389   Объявляет — TSharedRef<FUserPresence>* PresencePtr = PresenceList->Find(Params.TargetAccountId);
390   Если (PresencePtr)
392     Объявляет — FGetCachedPresence::Result Result = { *PresencePtr };
393     Возвращает TOnlineResult<FGetCachedPresence>(MoveTemp(Result))
396 Возвращает TOnlineResult<FGetCachedPresence>(Errors::NotFound())
```

<a id="sym-538323"></a>

## UE::Online::PresenceProperty_To_XBL_Presence_String

Plugins/Online/Microsoft/OnlineServicesXbl/Source/Private/Online/PresenceXbl.cpp, строка 399 · function

```
TValueOrError<FString,UE::Online::FOnlineError> UE::Online::PresenceProperty_To_XBL_Presence_String(const FPresenceProperty & PresenceAttribute)
```

AST · строки 399–431

```
401 Объявляет — FString UpdatedPropertyValueStr;
403 Если (PresenceAttribute.IsType<FPresencePropertiesRef>())
405   Объявляет — FPresencePropertiesRef UpdatedPropertyValueRef = PresenceAttribute.Get<FPresencePropertiesRef>();
407   Записывает в UpdatedPropertyValueStr значение FString::Printf(TEXT("%s"), *NestedVariantToJson(UpdatedPropertyValueRef.ToSharedPtr()))
409 Иначе
409   Если (PresenceAttribute.IsType<bool>())
411     Записывает в UpdatedPropertyValueStr значение FString::Printf(TEXT("%s"), *ToLogString(PresenceAttribute.Get<bool>()))
413   Иначе
413     Если (PresenceAttribute.IsType<int64>())
415       Записывает в UpdatedPropertyValueStr значение FString::Printf(TEXT("%lld"), PresenceAttribute.Get<int64>())
417     Иначе
417       Если (PresenceAttribute.IsType<double>())
419         Записывает в UpdatedPropertyValueStr значение FString::Printf(TEXT("%f"), PresenceAttribute.Get<double>())
421       Иначе
421         Если (PresenceAttribute.IsType<FString>())
423           Записывает в UpdatedPropertyValueStr значение FString::Printf(TEXT("%s"), *PresenceAttribute.Get<FString>())
425         Иначе
427           Возвращает MakeError(Errors::CantParse())
430 Возвращает MakeValue(MoveTemp(UpdatedPropertyValueStr))
```

<a id="sym-538324"></a>

## UE::Online::FPresenceXbl::UpdatePresence

Plugins/Online/Microsoft/OnlineServicesXbl/Source/Private/Online/PresenceXbl.cpp, строка 433 · function

```
TOnlineAsyncOpHandle<FUpdatePresence> UE::Online::FPresenceXbl::UpdatePresence(FUpdatePresence::Params && InParams)
```

AST · строки 433–544

```
439 Объявляет — TOnlineAsyncOpRef<FUpdatePresence> Op = GetOp<FUpdatePresence>(MoveTemp(InParams));
440 Объявляет — const FUpdatePresence::Params& Params = Op->GetParams();
441 Если (!Services.Get<FAuthXbl>()->IsLoggedIn(Params.LocalAccountId))
443   Вызывает Op->SetError(Errors::NotLoggedIn())
444   Возвращает Op->GetHandle()
447 Вызывает Op->Then([this](TOnlineAsyncOp<FUpdatePresence>& Op) { const FUpdatePresence::Params& Params = Op.GetParams(); TSharedRef<TPromise<void>> Promise = MakeShared<TPromise<void>>(); TFuture<void> Future = Promise->GetFuture(); TSharedRef<FGDKAsyncBlock> AsyncBlock = MakeShared<FGDKAsyncBlock>(nullptr, [Promise](class FGDKAsyncBlock*) { Promise->EmplaceValue(); }); Op.Data.Set<TSharedRef<FGDKAsyncBlock>>(UE_XBL_ASYNC_BLOCK_KEY_NAME, AsyncBlock); const ANSICHAR* Scid = nullptr; XblGetScid(&Scid); XblPresenceRichPresenceIds PresenceIds; FMemory::Memcpy(PresenceIds.scid, Scid, XBL_SCID_LENGTH); TArray<ANSICHAR*> PresenceTokens; TArray<TArray<ANSICHAR>> PresenceStringStorage; PresenceStringStorage.AddDefaulted(Params.Presence->Properties.Num()); uint32 Idx = 0; for (const TPair<FPresenceProperties::KeyType, FPresenceProperty>& Property : Params.Presence->Properties) { if (Property.Key.Find(Params.Presence->RichPresenceString) != 0) { continue; } TValueOrError<FString, FOnlineError> PropertyValueResult = PresenceProperty_To_XBL_Presence_String(Property.Value); if (PropertyValueResult.HasValue()) { const FString& ValueString = PropertyValueResult.GetValue(); const FTCHARToUTF8 BufferString(*ValueString); int32 BufferStringLen = BufferString.Length(); TArray<ANSICHAR>& CharBuffer = PresenceStringStorage[Idx]; CharBuffer.Append(BufferString.Get(), BufferStringLen + 1); PresenceTokens.Add(CharBuffer.GetData()); ++Idx; } else { FOnlineError Error = PropertyValueResult.GetError(); Op.SetError(MoveTemp(Error)); Promise->EmplaceValue(); UE_LOGF(LogOnlineServices, Warning, "[%s]: Failed to set presence. Can't parse presence property %ls. Error %ls", __FUNCTION__, *Property.Key, *Error.GetLogString()); return Future; } } if (PresenceTokens.Num() > 0) { PresenceIds.presenceTokenIds = const_cast<const ANSICHAR**>(PresenceTokens.GetData()); PresenceIds.presenceTokenIdsCount = PresenceTokens.Num(); } else { PresenceIds.presenceTokenIds = nullptr; PresenceIds.presenceTokenIdsCount = 0; } const FTCHARToUTF8 BufferString(*Params.Presence->RichPresenceString); PresenceIds.presenceId = BufferString.Get(); FGDKContextHandle GDKContext = static_cast<FOnlineServicesXbl&>(Services).ContextManager->GetGDKContext(FOnlineAccountIdRegistryXbl::Get().Find(Params.LocalAccountId)); HRESULT Result = XblPresenceSetPresenceAsync(GDKContext, true, &PresenceIds, *AsyncBlock); if (FAILED(Result)) { FOnlineError Error = Errors::FromHRESULT(Result); Op.SetError(MoveTemp(Error)); Promise->EmplaceValue(); UE_LOGF(LogOnlineServices, Warning, "[%s]: Failed to set presence. Error %ls", __FUNCTION__, *Error.GetLogString()); } return Future; }) .Then([this](TOnlineAsyncOp<FUpdatePresence>& Op) { const TSharedRef<FGDKAsyncBlock>& AsyncBlock = GetOpDataChecked<TSharedRef<FGDKAsyncBlock>>(Op, UE_XBL_ASYNC_BLOCK_KEY_NAME); if (FAILED(AsyncBlock->GetStatus())) { FOnlineError Error = Errors::FromHRESULT(AsyncBlock->GetStatus()); Op.SetError(MoveTemp(Error)); UE_LOGF(LogOnlineServices, Warning, "[%s]: Failed to set presence. Error %ls", __FUNCTION__, *Error.GetLogString()); return; } Op.SetResult(FUpdatePresence::Result{ }); }) .Enqueue(GetSerialQueue())
543 Возвращает Op->GetHandle()
```

<a id="sym-538325"></a>

## UE::Online::FPresenceXbl::UpdatePresence::__anon264531f70702

Plugins/Online/Microsoft/OnlineServicesXbl/Source/Private/Online/PresenceXbl.cpp, строка 448 · function

```
UE::Online::FPresenceXbl::UpdatePresence::__anon264531f70702(TOnlineAsyncOp<FUpdatePresence>& Op)
```

Лямбда AST · строки 448–526

```
447 Захват лямбды — [this]
449 Объявляет — const FUpdatePresence::Params& Params = Op.GetParams();
450 Объявляет — TSharedRef<TPromise<void>> Promise = MakeShared<TPromise<void>>();
451 Объявляет — TFuture<void> Future = Promise->GetFuture();
452 Объявляет — TSharedRef<FGDKAsyncBlock> AsyncBlock = MakeShared<FGDKAsyncBlock>(nullptr, [Promise](class FGDKAsyncBlock*) { Promise->EmplaceValue(); });
456 Вызывает Op.Data.Set<TSharedRef<FGDKAsyncBlock>>(UE_XBL_ASYNC_BLOCK_KEY_NAME, AsyncBlock)
459 Объявляет — const ANSICHAR* Scid = nullptr;
460 Вызывает XblGetScid(&Scid)
461 Объявляет — XblPresenceRichPresenceIds PresenceIds;
462 Вызывает FMemory::Memcpy(PresenceIds.scid, Scid, XBL_SCID_LENGTH)
463 Объявляет — TArray<ANSICHAR*> PresenceTokens;
464 Объявляет — TArray<TArray<ANSICHAR>> PresenceStringStorage;
466 Вызывает PresenceStringStorage.AddDefaulted(Params.Presence->Properties.Num())
468 Объявляет — uint32 Idx = 0;
469 Перебор — for (const TPair<FPresenceProperties::KeyType, FPresenceProperty>& Property : Params.Presence->Properties)
471   Если (Property.Key.Find(Params.Presence->RichPresenceString) != 0)
473     Переходит к следующей итерации — continue;
476   Объявляет — TValueOrError<FString, FOnlineError> PropertyValueResult = PresenceProperty_To_XBL_Presence_String(Property.Value);
477   Если (PropertyValueResult.HasValue())
479     Объявляет — const FString& ValueString = PropertyValueResult.GetValue();
480     Объявляет — const FTCHARToUTF8 BufferString(*ValueString);
481     Объявляет — int32 BufferStringLen = BufferString.Length();
483     Объявляет — TArray<ANSICHAR>& CharBuffer = PresenceStringStorage[Idx];
484     Вызывает CharBuffer.Append(BufferString.Get(), BufferStringLen + 1)
485     Вызывает PresenceTokens.Add(CharBuffer.GetData())
486     Операция — ++Idx
488   Иначе
490     Объявляет — FOnlineError Error = PropertyValueResult.GetError();
491     Вызывает Op.SetError(MoveTemp(Error))
492     Вызывает Promise->EmplaceValue()
493     Вызывает UE_LOGF(LogOnlineServices, Warning, "[%s]: Failed to set presence. Can't parse presence property %ls. Error %ls", __FUNCTION__, *Property.Key, *Error.GetLogString())
494     Возвращает Future
498 Если (PresenceTokens.Num() > 0)
500   Записывает в PresenceIds.presenceTokenIds значение const_cast<const ANSICHAR**>(PresenceTokens.GetData())
501   Записывает в PresenceIds.presenceTokenIdsCount значение PresenceTokens.Num()
503 Иначе
505   Записывает в PresenceIds.presenceTokenIds значение nullptr
506   Записывает в PresenceIds.presenceTokenIdsCount значение 0
509 Объявляет — const FTCHARToUTF8 BufferString(*Params.Presence->RichPresenceString);
510 Записывает в PresenceIds.presenceId значение BufferString.Get()
512 Объявляет — FGDKContextHandle GDKContext = static_cast<FOnlineServicesXbl&>(Services).ContextManager->GetGDKContext(FOnlineAccountIdRegistryXbl::Get().Find(Params.LocalAccountId));
515 Объявляет — HRESULT Result = XblPresenceSetPresenceAsync(GDKContext, true, &PresenceIds, *AsyncBlock);
517 Если (FAILED(Result))
519   Объявляет — FOnlineError Error = Errors::FromHRESULT(Result);
520   Вызывает Op.SetError(MoveTemp(Error))
521   Вызывает Promise->EmplaceValue()
522   Вызывает UE_LOGF(LogOnlineServices, Warning, "[%s]: Failed to set presence. Error %ls", __FUNCTION__, *Error.GetLogString())
525 Возвращает Future
```

<a id="sym-538326"></a>

## UE::Online::FPresenceXbl::UpdatePresence::__anon264531f70702::__anon264531f70802

Plugins/Online/Microsoft/OnlineServicesXbl/Source/Private/Online/PresenceXbl.cpp, строка 453 · function

```
UE::Online::FPresenceXbl::UpdatePresence::__anon264531f70702::__anon264531f70802(class FGDKAsyncBlock*)
```

Лямбда AST · строки 453–455

```
452 Захват лямбды — [Promise]
454 Вызывает Promise->EmplaceValue()
```

<a id="sym-538327"></a>

## UE::Online::FPresenceXbl::UpdatePresence::__anon264531f70902

Plugins/Online/Microsoft/OnlineServicesXbl/Source/Private/Online/PresenceXbl.cpp, строка 528 · function

```
UE::Online::FPresenceXbl::UpdatePresence::__anon264531f70902(TOnlineAsyncOp<FUpdatePresence>& Op)
```

Лямбда AST · строки 528–540

```
527 Захват лямбды — [this]
529 Объявляет — const TSharedRef<FGDKAsyncBlock>& AsyncBlock = GetOpDataChecked<TSharedRef<FGDKAsyncBlock>>(Op, UE_XBL_ASYNC_BLOCK_KEY_NAME);
531 Если (FAILED(AsyncBlock->GetStatus()))
533   Объявляет — FOnlineError Error = Errors::FromHRESULT(AsyncBlock->GetStatus());
534   Вызывает Op.SetError(MoveTemp(Error))
535   Вызывает UE_LOGF(LogOnlineServices, Warning, "[%s]: Failed to set presence. Error %ls", __FUNCTION__, *Error.GetLogString())
536   Завершает вызов без значения
539 Вызывает Op.SetResult(FUpdatePresence::Result{ })
```

<a id="sym-538328"></a>

## UE::Online::FPresenceXbl::PartialUpdatePresence

Plugins/Online/Microsoft/OnlineServicesXbl/Source/Private/Online/PresenceXbl.cpp, строка 546 · function

```
TOnlineAsyncOpHandle<FPartialUpdatePresence> UE::Online::FPresenceXbl::PartialUpdatePresence(FPartialUpdatePresence::Params && InParams)
```

AST · строки 546–663

```
552 Объявляет — TOnlineAsyncOpRef<FPartialUpdatePresence> Op = GetOp<FPartialUpdatePresence>(MoveTemp(InParams));
553 Объявляет — const FPartialUpdatePresence::Params& Params = Op->GetParams();
554 Если (!Services.Get<FAuthXbl>()->IsLoggedIn(Params.LocalAccountId))
556   Вызывает Op->SetError(Errors::NotLoggedIn())
557   Возвращает Op->GetHandle()
560 Если (!Params.Mutations.RichPresenceString.IsSet())
562   Вызывает Op->SetResult(FPartialUpdatePresence::Result{ })
563   Возвращает Op->GetHandle()
566 Вызывает Op->Then([this](TOnlineAsyncOp<FPartialUpdatePresence>& Op) { const FPartialUpdatePresence::Params& Params = Op.GetParams(); TSharedRef<TPromise<void>> Promise = MakeShared<TPromise<void>>(); TFuture<void> Future = Promise->GetFuture(); TSharedRef<FGDKAsyncBlock> AsyncBlock = MakeShared<FGDKAsyncBlock>(nullptr, [Promise](class FGDKAsyncBlock*) { Promise->EmplaceValue(); }); Op.Data.Set<TSharedRef<FGDKAsyncBlock>>(UE_XBL_ASYNC_BLOCK_KEY_NAME, AsyncBlock); const ANSICHAR* Scid = nullptr; XblGetScid(&Scid); XblPresenceRichPresenceIds PresenceIds; FMemory::Memcpy(PresenceIds.scid, Scid, XBL_SCID_LENGTH); TArray<ANSICHAR*> PresenceTokens; TArray<TArray<ANSICHAR>> PresenceStringStorage; PresenceStringStorage.AddDefaulted(Params.Mutations.UpdatedProperties.Num()); uint32 Idx = 0; for (const TPair<FPresenceProperties::KeyType, FPresenceProperty>& Property : Params.Mutations.UpdatedProperties) { if (Params.Mutations.RichPresenceString.IsSet() && Property.Key.Find(Params.Mutations.RichPresenceString.GetValue()) != 0) { continue; } TValueOrError<FString, FOnlineError> PropertyValueResult = PresenceProperty_To_XBL_Presence_String(Property.Value); if (PropertyValueResult.HasValue()) { const FString& ValueString = PropertyValueResult.GetValue(); const FTCHARToUTF8 BufferString(*ValueString); int32 BufferStringLen = BufferString.Length(); TArray<ANSICHAR>& CharBuffer = PresenceStringStorage[Idx]; CharBuffer.Append(BufferString.Get(), BufferStringLen + 1); PresenceTokens.Add(CharBuffer.GetData()); ++Idx; } else { FOnlineError Error = PropertyValueResult.GetError(); Op.SetError(MoveTemp(Error)); Promise->EmplaceValue(); UE_LOGF(LogOnlineServices, Warning, "[%s]: Failed to set presence. Can't parse presence property %ls. Error %ls", __FUNCTION__, *Property.Key, *Error.GetLogString()); return Future; } } if (PresenceTokens.Num() > 0) { PresenceIds.presenceTokenIds = const_cast<const ANSICHAR**>(PresenceTokens.GetData()); PresenceIds.presenceTokenIdsCount = PresenceTokens.Num(); } else { PresenceIds.presenceTokenIds = nullptr; PresenceIds.presenceTokenIdsCount = 0; } const FTCHARToUTF8 BufferString(*Params.Mutations.RichPresenceString.GetValue()); PresenceIds.presenceId = BufferString.Get(); FGDKContextHandle GDKContext = static_cast<FOnlineServicesXbl&>(Services).ContextManager->GetGDKContext(FOnlineAccountIdRegistryXbl::Get().Find(Params.LocalAccountId)); HRESULT Result = XblPresenceSetPresenceAsync(GDKContext, true, &PresenceIds, *AsyncBlock); if (FAILED(Result)) { FOnlineError Error = Errors::FromHRESULT(Result); Op.SetError(MoveTemp(Error)); Promise->EmplaceValue(); UE_LOGF(LogOnlineServices, Warning, "[%s]: Failed to set presence. Error %ls", __FUNCTION__, *Error.GetLogString()); } return Future; }) .Then([this](TOnlineAsyncOp<FPartialUpdatePresence>& Op) { const TSharedRef<FGDKAsyncBlock>& AsyncBlock = GetOpDataChecked<TSharedRef<FGDKAsyncBlock>>(Op, UE_XBL_ASYNC_BLOCK_KEY_NAME); if (FAILED(AsyncBlock->GetStatus())) { FOnlineError Error = Errors::FromHRESULT(AsyncBlock->GetStatus()); Op.SetError(MoveTemp(Error)); UE_LOGF(LogOnlineServices, Warning, "[%s]: Failed to set presence. Error %ls", __FUNCTION__, *Error.GetLogString()); return; } Op.SetResult(FPartialUpdatePresence::Result{ }); }) .Enqueue(GetSerialQueue())
662 Возвращает Op->GetHandle()
```

<a id="sym-538329"></a>

## UE::Online::FPresenceXbl::PartialUpdatePresence::__anon264531f70a02

Plugins/Online/Microsoft/OnlineServicesXbl/Source/Private/Online/PresenceXbl.cpp, строка 567 · function

```
UE::Online::FPresenceXbl::PartialUpdatePresence::__anon264531f70a02(TOnlineAsyncOp<FPartialUpdatePresence>& Op)
```

Лямбда AST · строки 567–645

```
566 Захват лямбды — [this]
568 Объявляет — const FPartialUpdatePresence::Params& Params = Op.GetParams();
569 Объявляет — TSharedRef<TPromise<void>> Promise = MakeShared<TPromise<void>>();
570 Объявляет — TFuture<void> Future = Promise->GetFuture();
571 Объявляет — TSharedRef<FGDKAsyncBlock> AsyncBlock = MakeShared<FGDKAsyncBlock>(nullptr, [Promise](class FGDKAsyncBlock*) { Promise->EmplaceValue(); });
575 Вызывает Op.Data.Set<TSharedRef<FGDKAsyncBlock>>(UE_XBL_ASYNC_BLOCK_KEY_NAME, AsyncBlock)
578 Объявляет — const ANSICHAR* Scid = nullptr;
579 Вызывает XblGetScid(&Scid)
580 Объявляет — XblPresenceRichPresenceIds PresenceIds;
581 Вызывает FMemory::Memcpy(PresenceIds.scid, Scid, XBL_SCID_LENGTH)
582 Объявляет — TArray<ANSICHAR*> PresenceTokens;
583 Объявляет — TArray<TArray<ANSICHAR>> PresenceStringStorage;
585 Вызывает PresenceStringStorage.AddDefaulted(Params.Mutations.UpdatedProperties.Num())
587 Объявляет — uint32 Idx = 0;
588 Перебор — for (const TPair<FPresenceProperties::KeyType, FPresenceProperty>& Property : Params.Mutations.UpdatedProperties)
590   Если (Params.Mutations.RichPresenceString.IsSet() && Property.Key.Find(Params.Mutations.RichPresenceString.GetValue()) != 0)
592     Переходит к следующей итерации — continue;
595   Объявляет — TValueOrError<FString, FOnlineError> PropertyValueResult = PresenceProperty_To_XBL_Presence_String(Property.Value);
596   Если (PropertyValueResult.HasValue())
598     Объявляет — const FString& ValueString = PropertyValueResult.GetValue();
599     Объявляет — const FTCHARToUTF8 BufferString(*ValueString);
600     Объявляет — int32 BufferStringLen = BufferString.Length();
602     Объявляет — TArray<ANSICHAR>& CharBuffer = PresenceStringStorage[Idx];
603     Вызывает CharBuffer.Append(BufferString.Get(), BufferStringLen + 1)
604     Вызывает PresenceTokens.Add(CharBuffer.GetData())
605     Операция — ++Idx
607   Иначе
609     Объявляет — FOnlineError Error = PropertyValueResult.GetError();
610     Вызывает Op.SetError(MoveTemp(Error))
611     Вызывает Promise->EmplaceValue()
612     Вызывает UE_LOGF(LogOnlineServices, Warning, "[%s]: Failed to set presence. Can't parse presence property %ls. Error %ls", __FUNCTION__, *Property.Key, *Error.GetLogString())
613     Возвращает Future
617 Если (PresenceTokens.Num() > 0)
619   Записывает в PresenceIds.presenceTokenIds значение const_cast<const ANSICHAR**>(PresenceTokens.GetData())
620   Записывает в PresenceIds.presenceTokenIdsCount значение PresenceTokens.Num()
622 Иначе
624   Записывает в PresenceIds.presenceTokenIds значение nullptr
625   Записывает в PresenceIds.presenceTokenIdsCount значение 0
627 Объявляет — const FTCHARToUTF8 BufferString(*Params.Mutations.RichPresenceString.GetValue());
628 Записывает в PresenceIds.presenceId значение BufferString.Get()
630 Объявляет — FGDKContextHandle GDKContext = static_cast<FOnlineServicesXbl&>(Services).ContextManager->GetGDKContext(FOnlineAccountIdRegistryXbl::Get().Find(Params.LocalAccountId));
633 Объявляет — HRESULT Result = XblPresenceSetPresenceAsync(GDKContext, true, &PresenceIds, *AsyncBlock);
635 Если (FAILED(Result))
637   Объявляет — FOnlineError Error = Errors::FromHRESULT(Result);
638   Вызывает Op.SetError(MoveTemp(Error))
639   Вызывает Promise->EmplaceValue()
640   Вызывает UE_LOGF(LogOnlineServices, Warning, "[%s]: Failed to set presence. Error %ls", __FUNCTION__, *Error.GetLogString())
643 Возвращает Future
```

<a id="sym-538330"></a>

## UE::Online::FPresenceXbl::PartialUpdatePresence::__anon264531f70a02::__anon264531f70b02

Plugins/Online/Microsoft/OnlineServicesXbl/Source/Private/Online/PresenceXbl.cpp, строка 572 · function

```
UE::Online::FPresenceXbl::PartialUpdatePresence::__anon264531f70a02::__anon264531f70b02(class FGDKAsyncBlock*)
```

Лямбда AST · строки 572–574

```
571 Захват лямбды — [Promise]
573 Вызывает Promise->EmplaceValue()
```

<a id="sym-538331"></a>

## UE::Online::FPresenceXbl::PartialUpdatePresence::__anon264531f70c02

Plugins/Online/Microsoft/OnlineServicesXbl/Source/Private/Online/PresenceXbl.cpp, строка 647 · function

```
UE::Online::FPresenceXbl::PartialUpdatePresence::__anon264531f70c02(TOnlineAsyncOp<FPartialUpdatePresence>& Op)
```

Лямбда AST · строки 647–659

```
646 Захват лямбды — [this]
648 Объявляет — const TSharedRef<FGDKAsyncBlock>& AsyncBlock = GetOpDataChecked<TSharedRef<FGDKAsyncBlock>>(Op, UE_XBL_ASYNC_BLOCK_KEY_NAME);
650 Если (FAILED(AsyncBlock->GetStatus()))
652   Объявляет — FOnlineError Error = Errors::FromHRESULT(AsyncBlock->GetStatus());
653   Вызывает Op.SetError(MoveTemp(Error))
654   Вызывает UE_LOGF(LogOnlineServices, Warning, "[%s]: Failed to set presence. Error %ls", __FUNCTION__, *Error.GetLogString())
655   Завершает вызов без значения
658 Вызывает Op.SetResult(FPartialUpdatePresence::Result{ })
```

<a id="sym-538332"></a>

## UE::Online::FPresenceXbl::OnlineStatusUpdate

Plugins/Online/Microsoft/OnlineServicesXbl/Source/Private/Online/PresenceXbl.cpp, строка 665 · function

```
void UE::Online::FPresenceXbl::OnlineStatusUpdate(const FOnlineStatusUpdate & Update)
```

AST · строки 665–685

```
667 Объявляет — FAccountId TargetAccount = FOnlineAccountIdRegistryXbl::Get().Find(Update.XUID);
668 Если (TargetAccount.IsValid())
670   Объявляет — TArray<FAccountId> Observers;
671   Объявляет — TArray<TSharedRef<FUserPresence>> Entries;
672   Вызывает FindPresenceEntriesAndObservingLocalUsers(TargetAccount, Entries, Observers)
673   Цикл — for (int i = 0; i < Entries.Num();++i)
675     Объявляет — EUserPresenceStatus OldStatus = Entries[i]->Status;
676     Записывает в Entries[i]->Status значение Update.bOnline ? EUserPresenceStatus::Online : EUserPresenceStatus::Offline
677     Если (Entries[i]->Status != OldStatus)
679       Объявляет — FPresenceUpdated PresenceUpdatedParams = { Observers[i], Entries[i] };
680       Вызывает OnPresenceUpdatedEvent.Broadcast(PresenceUpdatedParams)
```

<a id="sym-538333"></a>

## UE::Online::FPresenceXbl::TitleStatusUpdate

Plugins/Online/Microsoft/OnlineServicesXbl/Source/Private/Online/PresenceXbl.cpp, строка 687 · function

```
void UE::Online::FPresenceXbl::TitleStatusUpdate(const FTitleStatusUpdate & Update)
```

AST · строки 687–733

```
689 Если (TitleId != Update.TitleId)
691   Завершает вызов без значения
694 Объявляет — FAccountId TargetAccount = FOnlineAccountIdRegistryXbl::Get().Find(Update.XUID);
695 Если (TargetAccount.IsValid())
697   Объявляет — TArray<FAccountId> Observers;
698   Объявляет — TArray<TSharedRef<FUserPresence>> Entries;
699   Вызывает FindPresenceEntriesAndObservingLocalUsers(TargetAccount, Entries, Observers)
700   Цикл — for (int i = 0; i < Entries.Num(); ++i)
702     Объявляет — EUserPresenceGameStatus OldStatus = Entries[i]->GameStatus;
703     Выбор ветви — switch(static_cast<XblPresenceTitleState>(Update.TitleState))
705       Ветка XblPresenceTitleState::Started
706         Записывает в Entries[i]->GameStatus значение EUserPresenceGameStatus::PlayingThisGame
707         Выходит из ближайшего цикла или switch — break;
708       Ветка XblPresenceTitleState::Ended
709         Записывает в Entries[i]->GameStatus значение EUserPresenceGameStatus::PlayingOtherGame
710         Выходит из ближайшего цикла или switch — break;
711       Ветка default
712         Записывает в Entries[i]->GameStatus значение EUserPresenceGameStatus::Unknown
713         Выходит из ближайшего цикла или switch — break;
716     Если (Entries[i]->GameStatus != EUserPresenceGameStatus::PlayingThisGame)
719       Записывает в Entries[i]->Joinability значение EUserPresenceJoinability::Unknown
720       Записывает в Entries[i]->StatusString значение FString()
721       Записывает в Entries[i]->RichPresenceString значение FString()
722       Вызывает Entries[i]->Properties.Reset()
725     Если (Entries[i]->GameStatus != OldStatus)
727       Объявляет — FPresenceUpdated PresenceUpdatedParams = { Observers[i], Entries[i] };
728       Вызывает OnPresenceUpdatedEvent.Broadcast(PresenceUpdatedParams)
```

<a id="sym-538334"></a>

## UE::Online::FPrivilegesXbl::FPrivilegesXbl

Plugins/Online/Microsoft/OnlineServicesXbl/Source/Private/Online/PrivilegesXbl.cpp, строка 29 · function

```
UE::Online::FPrivilegesXbl::FPrivilegesXbl(FOnlineServicesXbl & InServices)
```

AST · строки 29–32

```
30 Инициализирует — : FPrivilegesCommon(InServices)
31 Пустое тело функции.
```

<a id="sym-538335"></a>

## UE::Online::FPrivilegesXbl::Initialize

Plugins/Online/Microsoft/OnlineServicesXbl/Source/Private/Online/PrivilegesXbl.cpp, строка 34 · function

```
void UE::Online::FPrivilegesXbl::Initialize()
```

Передаёт управление FPrivilegesCommon::Initialize без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 34–37

```
36 Вызывает FPrivilegesCommon::Initialize()
```

<a id="sym-538336"></a>

## UE::Online::FPrivilegesXbl::PreShutdown

Plugins/Online/Microsoft/OnlineServicesXbl/Source/Private/Online/PrivilegesXbl.cpp, строка 39 · function

```
void UE::Online::FPrivilegesXbl::PreShutdown()
```

Передаёт управление FPrivilegesCommon::PreShutdown без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 39–42

```
41 Вызывает FPrivilegesCommon::PreShutdown()
```

<a id="sym-538337"></a>

## UE::Online::ToXblPrivilege

Plugins/Online/Microsoft/OnlineServicesXbl/Source/Private/Online/PrivilegesXbl.cpp, строка 44 · function

```
bool UE::Online::ToXblPrivilege(EUserPrivileges InPrivilege,XUserPrivilege & OutPrivilege)
```

AST · строки 44–80

```
46 Выбор ветви — switch (InPrivilege)
48   Ветка EUserPrivileges::CanPlayOnline
50     Записывает в OutPrivilege значение XUserPrivilege::Multiplayer
51     Выходит из ближайшего цикла или switch — break;
54   Ветка EUserPrivileges::CanCommunicateViaTextOnline
55   Ветка EUserPrivileges::CanCommunicateViaVoiceOnline
57     Записывает в OutPrivilege значение XUserPrivilege::Communications
58     Выходит из ближайшего цикла или switch — break;
61   Ветка EUserPrivileges::CanUseUserGeneratedContent
63     Записывает в OutPrivilege значение XUserPrivilege::UserGeneratedContent
64     Выходит из ближайшего цикла или switch — break;
67   Ветка EUserPrivileges::CanCrossPlay
69     Записывает в OutPrivilege значение XUserPrivilege::CrossPlay
70     Выходит из ближайшего цикла или switch — break;
73   Ветка default
75     Возвращает false
79 Возвращает true
```

<a id="sym-538338"></a>

## UE::Online::FPrivilegesXbl::QueryUserPrivilege

Plugins/Online/Microsoft/OnlineServicesXbl/Source/Private/Online/PrivilegesXbl.cpp, строка 82 · function

```
TOnlineAsyncOpHandle<FQueryUserPrivilege> UE::Online::FPrivilegesXbl::QueryUserPrivilege(FQueryUserPrivilege::Params && Params)
```

AST · строки 82–338

```
85 Объявляет — TOnlineAsyncOpRef<FQueryUserPrivilege> Op = GetJoinableOp<FQueryUserPrivilege>(MoveTemp(Params));
86 Если (!Op->IsReady())
89   Вызывает Op->Then([this](TOnlineAsyncOp<FQueryUserPrivilege>& InAsyncOp) {// validate input, parse and store members in task. Begin patch check if applicable const FQueryUserPrivilege::Params& Params = InAsyncOp.GetParams(); TSharedRef<TPromise<void>> Promise = MakeShared<TPromise<void>>(); TFuture<void> Future = Promise->GetFuture(); if (Params.Privilege == EUserPrivileges::CanPlay) { // No platform equivalent, return true. InAsyncOp.SetResult(FQueryUserPrivilege::Result{ EPrivilegeResults::NoFailures }); Promise->EmplaceValue(); return Future; } TSharedRef<FGDKAsyncBlock> AsyncBlock = MakeShared<FGDKAsyncBlock>(nullptr, [Promise](class FGDKAsyncBlock*) { Promise->EmplaceValue(); }); // Capture async block on operation. InAsyncOp.Data.Set<TSharedRef<FGDKAsyncBlock>>(UE_XBL_ASYNC_BLOCK_KEY_NAME, AsyncBlock); FAuthGetLocalOnlineUserByOnlineAccountId::Params AuthParams; AuthParams.LocalAccountId = Params.LocalAccountId; TOnlineResult<UE::Online::FAuthGetLocalOnlineUserByOnlineAccountId> GetAccountResult = Services.Get<FAuthXbl>()->GetLocalOnlineUserByOnlineAccountId(MoveTemp(AuthParams)); if (!GetAccountResult.IsOk()) { InAsyncOp.SetError(Errors::InvalidParams()); Promise->EmplaceValue(); UE_LOGF(LogOnlineServices, Error, "[%s]: Failed with rrror %ls", __FUNCTION__, *Errors::InvalidParams().GetLogString()); return Future; } // Store account info on operation. InAsyncOp.Data.Set<TSharedRef<FAccountInfo>>(UE_XBL_ACCOUNT_INFO_KEY_NAME, GetAccountResult.GetOkValue().AccountInfo); XUserPrivilege PrivilegeQuery = XUserPrivilege::Multiplayer; if (!ToXblPrivilege(Params.Privilege, PrivilegeQuery)) { InAsyncOp.SetError(Errors::InvalidParams()); Promise->EmplaceValue(); return Future; } bool bPatchcheck = (Params.Privilege == EUserPrivileges::CanCrossPlay || Params.Privilege == EUserPrivileges::CanPlayOnline); // Store platform privilege type and patch check flagon operation. InAsyncOp.Data.Set<XUserPrivilege>(UE_PRIVILEGE_KEY_NAME, PrivilegeQuery); InAsyncOp.Data.Set<bool>(UE_PATCHCHECK_KEY_NAME, bPatchcheck); if(bPatchcheck && !(FParse::Param(FCommandLine::Get(), TEXT("NoUpdateCheckGDK")) || static_cast<FOnlineServicesXbl&>(Services).GetOnlineEnvironment() == EOnlineEnvironment::Development)) { XStoreContextHandle StoreContextHandle = nullptr; HRESULT Result = XStoreCreateContext(StaticCastSharedRef<FAccountInfoXbl>(GetAccountResult.GetOkValue().AccountInfo)->UserHandle, &StoreContextHandle); if (FAILED(Result) || StoreContextHandle == nullptr) { FOnlineError Error = Errors::FromHRESULT(Result); UE_LOGF(LogOnlineServices, Error, "[%s]: Failed to create store context. Error %ls", __FUNCTION__, *Error.GetLogString()); Promise->EmplaceValue(); InAsyncOp.Data.Set<bool>(UE_PATCHCHECK_KEY_NAME, false); return Future; } Result = XStoreQueryGameAndDlcPackageUpdatesAsync(StoreContextHandle, *AsyncBlock); if (FAILED(Result)) { FOnlineError Error = Errors::FromHRESULT(Result); UE_LOGF(LogOnlineServices, Error, "[%s]: Failed to query packages. Error %ls", __FUNCTION__, *Error.GetLogString()); Promise->EmplaceValue(); InAsyncOp.Data.Set<bool>(UE_PATCHCHECK_KEY_NAME, false); return Future; } return Future; } Promise->EmplaceValue(); return Future; }, FOnlineAsyncExecutionPolicy::RunOnThreadPool()).Then([this](TOnlineAsyncOp<FQueryUserPrivilege>& InAsyncOp) {// Process patch check result if applicable bool bPatchcheck = GetOpDataChecked<bool>(InAsyncOp, UE_PATCHCHECK_KEY_NAME); if (!bPatchcheck) { return; } const TSharedRef<FGDKAsyncBlock>& AsyncBlock = GetOpDataChecked<TSharedRef<FGDKAsyncBlock>>(InAsyncOp, UE_XBL_ASYNC_BLOCK_KEY_NAME); uint32 ResultCount = 0; HRESULT Result = XStoreQueryGameAndDlcPackageUpdatesResultCount(*AsyncBlock, &ResultCount); if (Result == S_OK) { TArray<XStorePackageUpdate> PackageArray; if (ResultCount > 0) { PackageArray.Reserve(ResultCount); Result = XStoreQueryGameAndDlcPackageUpdatesResult(*AsyncBlock, ResultCount, PackageArray.GetData()); PackageArray.SetNum(ResultCount); if (PackageArray[0].isMandatory) { UE_LOGF(LogOnlineServices, Warning, "[%s]: Package update pending", __FUNCTION__); InAsyncOp.SetError(Errors::IncompatibleVersion()); } } } else { FOnlineError Error = Errors::FromHRESULT(Result); UE_LOGF(LogOnlineServices, Warning, "[%s]: Query packages. Error %ls ", __FUNCTION__, *Error.GetLogString()); } }).Then([this](TOnlineAsyncOp<FQueryUserPrivilege>& InAsyncOp) { // preform privilege check and return results. Launching and waiting for platform UI if needed. const FQueryUserPrivilege::Params& Params = InAsyncOp.GetParams(); const TSharedRef<FAccountInfo>& AccountInfo = GetOpDataChecked<TSharedRef<FAccountInfo>>(InAsyncOp, UE_XBL_ACCOUNT_INFO_KEY_NAME); const XUserPrivilege PrivilegeQuery = GetOpDataChecked<XUserPrivilege>(InAsyncOp, UE_PRIVILEGE_KEY_NAME); TSharedRef<TPromise<void>> Promise = MakeShared<TPromise<void>>(); TFuture<void> Future = Promise->GetFuture(); TSharedRef<FGDKAsyncBlock> AsyncBlock = MakeShared<FGDKAsyncBlock>(nullptr, [Promise](class FGDKAsyncBlock*) { Promise->EmplaceValue(); }); // Capture async block on operation. InAsyncOp.Data.Set<TSharedRef<FGDKAsyncBlock>>(UE_XBL_ASYNC_BLOCK_KEY_NAME, AsyncBlock); bool bHasPrivilege = false; XUserPrivilegeDenyReason DenyReason = XUserPrivilegeDenyReason::None; FGDKUserHandle UserHandle = IGDKRuntimeModule::Get().GetUserHandleByPlatformId(AccountInfo->PlatformUserId); if(!UserHandle.IsValid()) { UE_LOGF(LogOnlineServices, Warning, "[%s]:Failed to get user handle", __FUNCTION__); InAsyncOp.SetError(Errors::InvalidUser()); return Future; } HRESULT Result = XUserCheckPrivilege(UserHandle, XUserPrivilegeOptions::None, PrivilegeQuery, &bHasPrivilege, &DenyReason); if(FAILED(Result) && Result != E_GAMEUSER_RESOLVE_USER_ISSUE_REQUIRED) { FOnlineError Error = Errors::FromHRESULT(Result); UE_LOGF(LogOnlineServices, Error, "[%s]: Failed to query packages. Error %ls", __FUNCTION__, *Error.GetLogString()); InAsyncOp.SetError(MoveTemp(Error)); Promise->EmplaceValue(); return Future; } EPrivilegeResults PrivilegeResult = EPrivilegeResults::NoFailures; if(!bHasPrivilege) { if(Result == E_GAMEUSER_RESOLVE_USER_ISSUE_REQUIRED && (Params.ShowExternalUI == EShowPrivilegeResolutionUI::Show || Params.ShowExternalUI == EShowPrivilegeResolutionUI::Default)) { Result = XUserResolvePrivilegeWithUiAsync(UserHandle, XUserPrivilegeOptions::None, PrivilegeQuery, *AsyncBlock); if (FAILED(Result)) { FOnlineError Error = Errors::FromHRESULT(Result); InAsyncOp.SetError(MoveTemp(Error)); Promise->EmplaceValue(); UE_LOGF(LogOnlineServices, Error, "[%s]: Failed to launch external UI. Error %ls", __FUNCTION__, *Error.GetLogString()); return Future; } return Future; } FPrivilegesXblConfig Config; TOnlineComponent::LoadConfig(Config); bool bXBLGoldRequired = Config.bXBLGoldRequired; if (XUserPrivilegeDenyReason::PurchaseRequired == DenyReason) { // If we allow non-premium accounts to play online multiplayer, override the result // of certain failures with success instead. Otherwise, indicate that the account // type was insufficient. if(bXBLGoldRequired) { PrivilegeResult = EPrivilegeResults::AccountTypeFailure; } else { switch (Params.Privilege) { case EUserPrivileges::CanPlayOnline: case EUserPrivileges::CanCommunicateViaTextOnline: case EUserPrivileges::CanCommunicateViaVoiceOnline: case EUserPrivileges::CanCrossPlay: InAsyncOp.SetResult(FQueryUserPrivilege::Result{ PrivilegeResult }); Promise->EmplaceValue(); return Future; }; } } if (XUserPrivilegeDenyReason::Banned == DenyReason) { PrivilegeResult |= EPrivilegeResults::OnlinePlayRestricted; } switch (Params.Privilege) { case EUserPrivileges::CanPlayOnline: PrivilegeResult |= EPrivilegeResults::OnlinePlayRestricted; break; case EUserPrivileges::CanCommunicateViaTextOnline: case EUserPrivileges::CanCommunicateViaVoiceOnline: PrivilegeResult |= EPrivilegeResults::ChatRestriction; break; case EUserPrivileges::CanUseUserGeneratedContent: PrivilegeResult |= EPrivilegeResults::UGCRestriction; break; case EUserPrivileges::CanCrossPlay: PrivilegeResult |= EPrivilegeResults::OnlinePlayRestricted; break; default: break; }; // switch } InAsyncOp.SetResult(FQueryUserPrivilege::Result{ PrivilegeResult }); Promise->EmplaceValue(); return Future; }).Then([this](TOnlineAsyncOp<FQueryUserPrivilege>& InAsyncOp) { const TSharedRef<FGDKAsyncBlock>& AsyncBlock = GetOpDataChecked<TSharedRef<FGDKAsyncBlock>>(InAsyncOp, UE_XBL_ASYNC_BLOCK_KEY_NAME); HRESULT Result = XUserResolvePrivilegeWithUiResult(*AsyncBlock); if (Result == S_OK) { InAsyncOp.SetResult(FQueryUserPrivilege::Result{ EPrivilegeResults::NoFailures }); } else { FOnlineError Error = Errors::FromHRESULT(Result); UE_LOGF(LogOnlineServices, Warning, "[%s]: Failed to resolve privilege with external UI. Error %ls", __FUNCTION__, *Error.GetLogString()); InAsyncOp.SetError(Errors::Cancelled()); } }).Enqueue(GetSerialQueue())
337 Возвращает Op->GetHandle()
```

<a id="sym-538339"></a>

## UE::Online::FPrivilegesXbl::QueryUserPrivilege::__anon0a8acc5c0102

Plugins/Online/Microsoft/OnlineServicesXbl/Source/Private/Online/PrivilegesXbl.cpp, строка 90 · function

```
UE::Online::FPrivilegesXbl::QueryUserPrivilege::__anon0a8acc5c0102(TOnlineAsyncOp<FQueryUserPrivilege>& InAsyncOp)
```

Лямбда AST · строки 90–167

```
89 Захват лямбды — [this]
92 Объявляет — const FQueryUserPrivilege::Params& Params = InAsyncOp.GetParams();
93 Объявляет — TSharedRef<TPromise<void>> Promise = MakeShared<TPromise<void>>();
94 Объявляет — TFuture<void> Future = Promise->GetFuture();
96 Если (Params.Privilege == EUserPrivileges::CanPlay)
98   Вызывает InAsyncOp.SetResult(FQueryUserPrivilege::Result{ EPrivilegeResults::NoFailures })
99   Вызывает Promise->EmplaceValue()
100   Возвращает Future
103 Объявляет — TSharedRef<FGDKAsyncBlock> AsyncBlock = MakeShared<FGDKAsyncBlock>(nullptr, [Promise](class FGDKAsyncBlock*) { Promise->EmplaceValue(); });
109 Вызывает InAsyncOp.Data.Set<TSharedRef<FGDKAsyncBlock>>(UE_XBL_ASYNC_BLOCK_KEY_NAME, AsyncBlock)
111 Объявляет — FAuthGetLocalOnlineUserByOnlineAccountId::Params AuthParams;
112 Записывает в AuthParams.LocalAccountId значение Params.LocalAccountId
113 Объявляет — TOnlineResult<UE::Online::FAuthGetLocalOnlineUserByOnlineAccountId> GetAccountResult = Services.Get<FAuthXbl>()->GetLocalOnlineUserByOnlineAccountId(MoveTemp(AuthParams));
115 Если (!GetAccountResult.IsOk())
117   Вызывает InAsyncOp.SetError(Errors::InvalidParams())
118   Вызывает Promise->EmplaceValue()
119   Вызывает UE_LOGF(LogOnlineServices, Error, "[%s]: Failed with rrror %ls", __FUNCTION__, *Errors::InvalidParams().GetLogString())
120   Возвращает Future
124 Вызывает InAsyncOp.Data.Set<TSharedRef<FAccountInfo>>(UE_XBL_ACCOUNT_INFO_KEY_NAME, GetAccountResult.GetOkValue().AccountInfo)
126 Объявляет — XUserPrivilege PrivilegeQuery = XUserPrivilege::Multiplayer;
127 Если (!ToXblPrivilege(Params.Privilege, PrivilegeQuery))
129   Вызывает InAsyncOp.SetError(Errors::InvalidParams())
130   Вызывает Promise->EmplaceValue()
131   Возвращает Future
134 Объявляет — bool bPatchcheck = (Params.Privilege == EUserPrivileges::CanCrossPlay || Params.Privilege == EUserPrivileges::CanPlayOnline);
137 Вызывает InAsyncOp.Data.Set<XUserPrivilege>(UE_PRIVILEGE_KEY_NAME, PrivilegeQuery)
138 Вызывает InAsyncOp.Data.Set<bool>(UE_PATCHCHECK_KEY_NAME, bPatchcheck)
140 Если (bPatchcheck && !(FParse::Param(FCommandLine::Get(), TEXT("NoUpdateCheckGDK")) || static_cast<FOnlineServicesXbl&>(Services).GetOnlineEnvironment() == EOnlineEnvironment::Development))
142   Объявляет — XStoreContextHandle StoreContextHandle = nullptr;
143   Объявляет — HRESULT Result = XStoreCreateContext(StaticCastSharedRef<FAccountInfoXbl>(GetAccountResult.GetOkValue().AccountInfo)->UserHandle, &StoreContextHandle);
144   Если (FAILED(Result) || StoreContextHandle == nullptr)
146     Объявляет — FOnlineError Error = Errors::FromHRESULT(Result);
147     Вызывает UE_LOGF(LogOnlineServices, Error, "[%s]: Failed to create store context. Error %ls", __FUNCTION__, *Error.GetLogString())
148     Вызывает Promise->EmplaceValue()
149     Вызывает InAsyncOp.Data.Set<bool>(UE_PATCHCHECK_KEY_NAME, false)
150     Возвращает Future
153   Записывает в Result значение XStoreQueryGameAndDlcPackageUpdatesAsync(StoreContextHandle, *AsyncBlock)
154   Если (FAILED(Result))
156     Объявляет — FOnlineError Error = Errors::FromHRESULT(Result);
157     Вызывает UE_LOGF(LogOnlineServices, Error, "[%s]: Failed to query packages. Error %ls", __FUNCTION__, *Error.GetLogString())
158     Вызывает Promise->EmplaceValue()
159     Вызывает InAsyncOp.Data.Set<bool>(UE_PATCHCHECK_KEY_NAME, false)
160     Возвращает Future
162   Возвращает Future
164 Вызывает Promise->EmplaceValue()
165 Возвращает Future
```

<a id="sym-538340"></a>

## UE::Online::FPrivilegesXbl::QueryUserPrivilege::__anon0a8acc5c0102::__anon0a8acc5c0202

Plugins/Online/Microsoft/OnlineServicesXbl/Source/Private/Online/PrivilegesXbl.cpp, строка 104 · function

```
UE::Online::FPrivilegesXbl::QueryUserPrivilege::__anon0a8acc5c0102::__anon0a8acc5c0202(class FGDKAsyncBlock*)
```

Лямбда AST · строки 104–106

```
103 Захват лямбды — [Promise]
105 Вызывает Promise->EmplaceValue()
```

<a id="sym-538341"></a>

## UE::Online::FPrivilegesXbl::QueryUserPrivilege::__anon0a8acc5c0302

Plugins/Online/Microsoft/OnlineServicesXbl/Source/Private/Online/PrivilegesXbl.cpp, строка 168 · function

```
UE::Online::FPrivilegesXbl::QueryUserPrivilege::__anon0a8acc5c0302(TOnlineAsyncOp<FQueryUserPrivilege>& InAsyncOp)
```

Лямбда AST · строки 168–202

```
167 Захват лямбды — [this]
170 Объявляет — bool bPatchcheck = GetOpDataChecked<bool>(InAsyncOp, UE_PATCHCHECK_KEY_NAME);
172 Если (!bPatchcheck)
174   Завершает вызов без значения
177 Объявляет — const TSharedRef<FGDKAsyncBlock>& AsyncBlock = GetOpDataChecked<TSharedRef<FGDKAsyncBlock>>(InAsyncOp, UE_XBL_ASYNC_BLOCK_KEY_NAME);
180 Объявляет — uint32 ResultCount = 0;
181 Объявляет — HRESULT Result = XStoreQueryGameAndDlcPackageUpdatesResultCount(*AsyncBlock, &ResultCount);
182 Если (Result == S_OK)
184   Объявляет — TArray<XStorePackageUpdate> PackageArray;
185   Если (ResultCount > 0)
187     Вызывает PackageArray.Reserve(ResultCount)
188     Записывает в Result значение XStoreQueryGameAndDlcPackageUpdatesResult(*AsyncBlock, ResultCount, PackageArray.GetData())
189     Вызывает PackageArray.SetNum(ResultCount)
190     Если (PackageArray[0].isMandatory)
192       Вызывает UE_LOGF(LogOnlineServices, Warning, "[%s]: Package update pending", __FUNCTION__)
193       Вызывает InAsyncOp.SetError(Errors::IncompatibleVersion())
197 Иначе
199   Объявляет — FOnlineError Error = Errors::FromHRESULT(Result);
200   Вызывает UE_LOGF(LogOnlineServices, Warning, "[%s]: Query packages. Error %ls ", __FUNCTION__, *Error.GetLogString())
```

<a id="sym-538342"></a>

## UE::Online::FPrivilegesXbl::QueryUserPrivilege::__anon0a8acc5c0402

Plugins/Online/Microsoft/OnlineServicesXbl/Source/Private/Online/PrivilegesXbl.cpp, строка 203 · function

```
UE::Online::FPrivilegesXbl::QueryUserPrivilege::__anon0a8acc5c0402(TOnlineAsyncOp<FQueryUserPrivilege>& InAsyncOp)
```

Лямбда AST · строки 203–320

```
202 Захват лямбды — [this]
204 Объявляет — const FQueryUserPrivilege::Params& Params = InAsyncOp.GetParams();
205 Объявляет — const TSharedRef<FAccountInfo>& AccountInfo = GetOpDataChecked<TSharedRef<FAccountInfo>>(InAsyncOp, UE_XBL_ACCOUNT_INFO_KEY_NAME);
206 Объявляет — const XUserPrivilege PrivilegeQuery = GetOpDataChecked<XUserPrivilege>(InAsyncOp, UE_PRIVILEGE_KEY_NAME);
208 Объявляет — TSharedRef<TPromise<void>> Promise = MakeShared<TPromise<void>>();
209 Объявляет — TFuture<void> Future = Promise->GetFuture();
211 Объявляет — TSharedRef<FGDKAsyncBlock> AsyncBlock = MakeShared<FGDKAsyncBlock>(nullptr, [Promise](class FGDKAsyncBlock*) { Promise->EmplaceValue(); });
217 Вызывает InAsyncOp.Data.Set<TSharedRef<FGDKAsyncBlock>>(UE_XBL_ASYNC_BLOCK_KEY_NAME, AsyncBlock)
219 Объявляет — bool bHasPrivilege = false;
220 Объявляет — XUserPrivilegeDenyReason DenyReason = XUserPrivilegeDenyReason::None;
221 Объявляет — FGDKUserHandle UserHandle = IGDKRuntimeModule::Get().GetUserHandleByPlatformId(AccountInfo->PlatformUserId);
222 Если (!UserHandle.IsValid())
224   Вызывает UE_LOGF(LogOnlineServices, Warning, "[%s]:Failed to get user handle", __FUNCTION__)
225   Вызывает InAsyncOp.SetError(Errors::InvalidUser())
226   Возвращает Future
228 Объявляет — HRESULT Result = XUserCheckPrivilege(UserHandle, XUserPrivilegeOptions::None, PrivilegeQuery, &bHasPrivilege, &DenyReason);
229 Если (FAILED(Result) && Result != E_GAMEUSER_RESOLVE_USER_ISSUE_REQUIRED)
232   Объявляет — FOnlineError Error = Errors::FromHRESULT(Result);
233   Вызывает UE_LOGF(LogOnlineServices, Error, "[%s]: Failed to query packages. Error %ls", __FUNCTION__, *Error.GetLogString())
234   Вызывает InAsyncOp.SetError(MoveTemp(Error))
235   Вызывает Promise->EmplaceValue()
236   Возвращает Future
239 Объявляет — EPrivilegeResults PrivilegeResult = EPrivilegeResults::NoFailures;
241 Если (!bHasPrivilege)
243   Если (Result == E_GAMEUSER_RESOLVE_USER_ISSUE_REQUIRED && (Params.ShowExternalUI == EShowPrivilegeResolutionUI::Show || Params.ShowExternalUI == EShowPrivilegeResolutionUI::Default))
246     Записывает в Result значение XUserResolvePrivilegeWithUiAsync(UserHandle, XUserPrivilegeOptions::None, PrivilegeQuery, *AsyncBlock)
247     Если (FAILED(Result))
249       Объявляет — FOnlineError Error = Errors::FromHRESULT(Result);
250       Вызывает InAsyncOp.SetError(MoveTemp(Error))
251       Вызывает Promise->EmplaceValue()
252       Вызывает UE_LOGF(LogOnlineServices, Error, "[%s]: Failed to launch external UI. Error %ls", __FUNCTION__, *Error.GetLogString())
253       Возвращает Future
255     Возвращает Future
258   Объявляет — FPrivilegesXblConfig Config;
259   Вызывает TOnlineComponent::LoadConfig(Config)
261   Объявляет — bool bXBLGoldRequired = Config.bXBLGoldRequired;
263   Если (XUserPrivilegeDenyReason::PurchaseRequired == DenyReason)
268     Если (bXBLGoldRequired)
270       Записывает в PrivilegeResult значение EPrivilegeResults::AccountTypeFailure
272     Иначе
274       Выбор ветви — switch (Params.Privilege)
276         Ветка EUserPrivileges::CanPlayOnline
277         Ветка EUserPrivileges::CanCommunicateViaTextOnline
278         Ветка EUserPrivileges::CanCommunicateViaVoiceOnline
279         Ветка EUserPrivileges::CanCrossPlay
280           Вызывает InAsyncOp.SetResult(FQueryUserPrivilege::Result{ PrivilegeResult })
281           Вызывает Promise->EmplaceValue()
282           Возвращает Future
283       Операция — ;
287   Если (XUserPrivilegeDenyReason::Banned == DenyReason)
289     Обновляет PrivilegeResult операцией |= с EPrivilegeResults::OnlinePlayRestricted
292   Выбор ветви — switch (Params.Privilege)
294     Ветка EUserPrivileges::CanPlayOnline
295       Обновляет PrivilegeResult операцией |= с EPrivilegeResults::OnlinePlayRestricted
296       Выходит из ближайшего цикла или switch — break;
298     Ветка EUserPrivileges::CanCommunicateViaTextOnline
299     Ветка EUserPrivileges::CanCommunicateViaVoiceOnline
300       Обновляет PrivilegeResult операцией |= с EPrivilegeResults::ChatRestriction
301       Выходит из ближайшего цикла или switch — break;
303     Ветка EUserPrivileges::CanUseUserGeneratedContent
304       Обновляет PrivilegeResult операцией |= с EPrivilegeResults::UGCRestriction
305       Выходит из ближайшего цикла или switch — break;
307     Ветка EUserPrivileges::CanCrossPlay
308       Обновляет PrivilegeResult операцией |= с EPrivilegeResults::OnlinePlayRestricted
309       Выходит из ближайшего цикла или switch — break;
311     Ветка default
312       Выходит из ближайшего цикла или switch — break;
313   Операция — ;
316 Вызывает InAsyncOp.SetResult(FQueryUserPrivilege::Result{ PrivilegeResult })
317 Вызывает Promise->EmplaceValue()
318 Возвращает Future
```

<a id="sym-538343"></a>

## UE::Online::FPrivilegesXbl::QueryUserPrivilege::__anon0a8acc5c0402::__anon0a8acc5c0502

Plugins/Online/Microsoft/OnlineServicesXbl/Source/Private/Online/PrivilegesXbl.cpp, строка 212 · function

```
UE::Online::FPrivilegesXbl::QueryUserPrivilege::__anon0a8acc5c0402::__anon0a8acc5c0502(class FGDKAsyncBlock*)
```

Лямбда AST · строки 212–214

```
211 Захват лямбды — [Promise]
213 Вызывает Promise->EmplaceValue()
```

<a id="sym-538344"></a>

## UE::Online::FPrivilegesXbl::QueryUserPrivilege::__anon0a8acc5c0602

Plugins/Online/Microsoft/OnlineServicesXbl/Source/Private/Online/PrivilegesXbl.cpp, строка 321 · function

```
UE::Online::FPrivilegesXbl::QueryUserPrivilege::__anon0a8acc5c0602(TOnlineAsyncOp<FQueryUserPrivilege>& InAsyncOp)
```

Лямбда AST · строки 321–334

```
320 Захват лямбды — [this]
322 Объявляет — const TSharedRef<FGDKAsyncBlock>& AsyncBlock = GetOpDataChecked<TSharedRef<FGDKAsyncBlock>>(InAsyncOp, UE_XBL_ASYNC_BLOCK_KEY_NAME);
323 Объявляет — HRESULT Result = XUserResolvePrivilegeWithUiResult(*AsyncBlock);
324 Если (Result == S_OK)
326   Вызывает InAsyncOp.SetResult(FQueryUserPrivilege::Result{ EPrivilegeResults::NoFailures })
328 Иначе
330   Объявляет — FOnlineError Error = Errors::FromHRESULT(Result);
331   Вызывает UE_LOGF(LogOnlineServices, Warning, "[%s]: Failed to resolve privilege with external UI. Error %ls", __FUNCTION__, *Error.GetLogString())
332   Вызывает InAsyncOp.SetError(Errors::Cancelled())
```

<a id="sym-538345"></a>

## UE::Online::FSocialXbl::FSocialXbl

Plugins/Online/Microsoft/OnlineServicesXbl/Source/Private/Online/SocialXbl.cpp, строка 25 · function

```
UE::Online::FSocialXbl::FSocialXbl(FOnlineServicesXbl & InServices)
```

AST · строки 25–30

```
26 Инициализирует — : FSocialCommon(InServices) , Services(InServices)
28 Пустое тело функции.
```

<a id="sym-538346"></a>

## UE::Online::FSocialXbl::Initialize

Plugins/Online/Microsoft/OnlineServicesXbl/Source/Private/Online/SocialXbl.cpp, строка 32 · function

```
void UE::Online::FSocialXbl::Initialize()
```

Передаёт управление FSocialCommon::Initialize без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 32–35

```
34 Вызывает FSocialCommon::Initialize()
```

<a id="sym-538347"></a>

## UE::Online::FSocialXbl::PreShutdown

Plugins/Online/Microsoft/OnlineServicesXbl/Source/Private/Online/SocialXbl.cpp, строка 37 · function

```
void UE::Online::FSocialXbl::PreShutdown()
```

AST · строки 37–40

```
38 Пустое тело функции.
```

<a id="sym-538348"></a>

## UE::Online::FSocialXbl::Tick

Plugins/Online/Microsoft/OnlineServicesXbl/Source/Private/Online/SocialXbl.cpp, строка 42 · function

```
void UE::Online::FSocialXbl::Tick(float DeltaSeconds)
```

AST · строки 42–44

```
43 Пустое тело функции.
```

<a id="sym-538349"></a>

## UE::Online::FSocialXbl::QueryFriends

Plugins/Online/Microsoft/OnlineServicesXbl/Source/Private/Online/SocialXbl.cpp, строка 46 · function

```
TOnlineAsyncOpHandle<FQueryFriends> UE::Online::FSocialXbl::QueryFriends(FQueryFriends::Params && InParams)
```

AST · строки 46–243

```
48 Объявляет — TOnlineAsyncOpRef<FQueryFriends> Op = GetJoinableOp<FQueryFriends>(MoveTemp(InParams));
49 Если (Op->IsReady())
51   Возвращает Op->GetHandle()
54 Вызывает Op->Then([this](TOnlineAsyncOp<FQueryFriends>& Op) { const FQueryFriends::Params& Params = Op.GetParams(); TSharedRef<TPromise<void>> Promise = MakeShared<TPromise<void>>(); TFuture<void> Future = Promise->GetFuture(); TSharedRef<FGDKAsyncBlock> AsyncBlock = MakeShared<FGDKAsyncBlock>(nullptr, [Promise](class FGDKAsyncBlock*) { Promise->EmplaceValue(); }); // Capture async block on operation. Op.Data.Set<TSharedRef<FGDKAsyncBlock>>(UE_XBL_ASYNC_BLOCK_KEY_NAME, AsyncBlock); if (!Params.LocalAccountId.IsValid()) { Op.SetError(Errors::InvalidParams()); Promise->EmplaceValue(); return Future; } if (!Services.Get<FAuthXbl>()->IsLoggedIn(Params.LocalAccountId)) { Op.SetError(Errors::NotLoggedIn()); Promise->EmplaceValue(); return Future; } uint64 XUID = FOnlineAccountIdRegistryXbl::Get().Find(Params.LocalAccountId); if (XUID == 0) { Op.SetError(Errors::InvalidUser()); Promise->EmplaceValue(); return Future; } FGDKContextHandle GDKContext = static_cast<FOnlineServicesXbl&>(Services).ContextManager->GetGDKContext(XUID); if (!GDKContext.IsValid()) { Op.SetError(Errors::InvalidUser()); Promise->EmplaceValue(); return Future; } HRESULT Result = XblSocialGetSocialRelationshipsAsync(GDKContext, XUID, XblSocialRelationshipFilter::All, 0, 0, *AsyncBlock); if (Result != S_OK) { FOnlineError Error = Errors::FromHRESULT(Result); UE_LOGF(LogOnlineServices, Warning, "[%s]: Failed to make query. Error %ls", __FUNCTION__, *Error.GetLogString()); Op.SetError(MoveTemp(Error)); Promise->EmplaceValue(); return Future; } return Future; }) .Then([this](TOnlineAsyncOp<FQueryFriends>& Op) { const TSharedRef<FGDKAsyncBlock>& AsyncBlock = GetOpDataChecked<TSharedRef<FGDKAsyncBlock>>(Op, UE_XBL_ASYNC_BLOCK_KEY_NAME); XblSocialRelationshipResultHandle RelationshipHandle = nullptr; HRESULT Result = XblSocialGetSocialRelationshipsResult(*AsyncBlock, &RelationshipHandle); if (FAILED(Result)) { FOnlineError Error = Errors::FromHRESULT(Result); UE_LOGF(LogOnlineServices, Warning, "[%s]: Failed query friends. Error %ls", __FUNCTION__, *Error.GetLogString()); Op.SetError(MoveTemp(Error)); return; } const XblSocialRelationship* SocialRelationships = nullptr; size_t ItemCount = 0; Result = XblSocialRelationshipResultGetRelationships(RelationshipHandle, &SocialRelationships, &ItemCount); if (Result != S_OK) { XblSocialRelationshipResultCloseHandle(RelationshipHandle); FOnlineError Error = Errors::FromHRESULT(Result); UE_LOGF(LogOnlineServices, Warning, "[%s]: Failed get query friends result. Error %ls", __FUNCTION__, *Error.GetLogString()); Op.SetError(MoveTemp(Error)); return; } TSharedRef<TArray<uint64>> Friends = MakeShared<TArray<uint64>>(); Op.Data.Set<TSharedRef<TArray<uint64>>>(UE_XBL_FRIEND_ID_KEY_NAME, Friends); for (int32 Index = 0; Index < ItemCount; ++Index) { (*Friends).Add(SocialRelationships[Index].xboxUserId); } Op.Data.Set<XblSocialRelationshipResultHandle>(UE_XBL_RELATIONSHIPS_KEY_NAME, RelationshipHandle); }).Then([this](TOnlineAsyncOp<FQueryFriends>& Op) mutable { XblSocialRelationshipResultHandle RelationshipHandle = GetOpDataChecked<XblSocialRelationshipResultHandle>(Op, UE_XBL_RELATIONSHIPS_KEY_NAME); TSharedRef<TPromise<TContinuationResult<void>>> Promise = MakeShared<TPromise<TContinuationResult<void>>>(); TFuture<TContinuationResult<void>> Future = Promise->GetFuture(); TSharedRef<FGDKAsyncBlock> AsyncBlock = MakeShared<FGDKAsyncBlock>(nullptr, [Promise, WeakOperation = TWeakPtr<TOnlineAsyncOp<FQueryFriends>>(Op.AsShared())](class FGDKAsyncBlock*) mutable { TSharedPtr<TOnlineAsyncOp<FQueryFriends>> Op = WeakOperation.Pin(); if (Op) { XblSocialRelationshipResultHandle RelationshipHandle = GetOpDataChecked<XblSocialRelationshipResultHandle>(*Op, UE_XBL_RELATIONSHIPS_KEY_NAME); const XblSocialRelationship* SocialRelationships = nullptr; size_t ItemCount = 0; HRESULT Result = XblSocialRelationshipResultGetRelationships(RelationshipHandle, &SocialRelationships, &ItemCount); if (Result != S_OK) { XblSocialRelationshipResultCloseHandle(RelationshipHandle); FOnlineError Error = Errors::FromHRESULT(Result); UE_LOGF(LogOnlineServices, Warning, "[%s]: Failed get query friends result. Error %ls", __FUNCTION__, *Error.GetLogString()); Op->SetError(MoveTemp(Error)); return; } const TSharedRef<TArray<uint64>>& Friends = GetOpDataChecked<TSharedRef<TArray<uint64>>>(*Op, UE_XBL_FRIEND_ID_KEY_NAME); for (int32 Index = 0; Index < ItemCount; ++Index) { (*Friends).Add(SocialRelationships[Index].xboxUserId); } } Promise->EmplaceValue(TContinuationResult<void>::Repeat()); }); // Capture async block on operation. Op.Data.Set<TSharedRef<FGDKAsyncBlock>>(UE_XBL_ASYNC_BLOCK_KEY_NAME, AsyncBlock); if(RelationshipHandle == nullptr) { Op.SetError(Errors::InvalidState()); return Future; } bool bHasMore = false; HRESULT Result = XblSocialRelationshipResultHasNext(RelationshipHandle, &bHasMore); if (FAILED(Result)) { XblSocialRelationshipResultCloseHandle(RelationshipHandle); FOnlineError Error = Errors::FromHRESULT(Result); UE_LOGF(LogOnlineServices, Warning, "[%s]: Failed query friends pages. Error %ls", __FUNCTION__, *Error.GetLogString()); Op.SetError(MoveTemp(Error)); return Future; } if(!bHasMore) { XblSocialRelationshipResultCloseHandle(RelationshipHandle); Promise->EmplaceValue(TContinuationResult<void>::Complete()); return Future; } Result = XblSocialRelationshipResultGetNextResult(*AsyncBlock, &RelationshipHandle); if (FAILED(Result)) { XblSocialRelationshipResultCloseHandle(RelationshipHandle); FOnlineError Error = Errors::FromHRESULT(Result); UE_LOGF(LogOnlineServices, Warning, "[%s]: Failed query friends page. Error %ls", __FUNCTION__, *Error.GetLogString()); Op.SetError(MoveTemp(Error)); return Future; } Op.Data.Set<XblSocialRelationshipResultHandle>(UE_XBL_RELATIONSHIPS_KEY_NAME, RelationshipHandle); return Future; }, FOnlineAsyncExecutionPolicy::RunOnThreadPool()) .Then([this](TOnlineAsyncOp<FQueryFriends>& Op) { const TSharedRef<TArray<uint64>>& Friends = GetOpDataChecked<TSharedRef<TArray<uint64>>>(Op, UE_XBL_FRIEND_ID_KEY_NAME); const FQueryFriends::Params& Params = Op.GetParams(); TMap<FAccountId, TSharedRef<FFriend>>& CurrenrFriendsList = FriendsLists.FindOrAdd(Params.LocalAccountId); TMap<FAccountId, TSharedRef<FFriend>> NewFriendsList; TArray<FAccountId>& AvoidList = AvoidLists.FindOrAdd(Params.LocalAccountId); for (uint64 XUID : *Friends) { FAccountId FriendId = FOnlineAccountIdRegistryXbl::Get().FindOrAddAccountId(XUID); if (AvoidList.Contains(FriendId)) { continue; } TSharedRef<FFriend> Friend = MakeShared<FFriend>(); Friend->FriendId = FriendId; Friend->Relationship = ERelationship::Friend; NewFriendsList.Emplace(FriendId, Friend); if (!CurrenrFriendsList.Contains(FriendId)) { BroadcastRelationshipUpdated(Params.LocalAccountId, FriendId, ERelationship::NotFriend, ERelationship::Friend); } } FriendsLists.Emplace(Params.LocalAccountId,MoveTemp(NewFriendsList)); Op.SetResult(FQueryFriends::Result{ }); }, FOnlineAsyncExecutionPolicy::RunOnGameThread()) .Enqueue(Services.GetParallelQueue())
242 Возвращает Op->GetHandle()
```

<a id="sym-538350"></a>

## UE::Online::FSocialXbl::QueryFriends::__anond8db249d0102

Plugins/Online/Microsoft/OnlineServicesXbl/Source/Private/Online/SocialXbl.cpp, строка 55 · function

```
UE::Online::FSocialXbl::QueryFriends::__anond8db249d0102(TOnlineAsyncOp<FQueryFriends>& Op)
```

Лямбда AST · строки 55–107

```
54 Захват лямбды — [this]
56 Объявляет — const FQueryFriends::Params& Params = Op.GetParams();
58 Объявляет — TSharedRef<TPromise<void>> Promise = MakeShared<TPromise<void>>();
59 Объявляет — TFuture<void> Future = Promise->GetFuture();
61 Объявляет — TSharedRef<FGDKAsyncBlock> AsyncBlock = MakeShared<FGDKAsyncBlock>(nullptr, [Promise](class FGDKAsyncBlock*) { Promise->EmplaceValue(); });
66 Вызывает Op.Data.Set<TSharedRef<FGDKAsyncBlock>>(UE_XBL_ASYNC_BLOCK_KEY_NAME, AsyncBlock)
68 Если (!Params.LocalAccountId.IsValid())
70   Вызывает Op.SetError(Errors::InvalidParams())
71   Вызывает Promise->EmplaceValue()
72   Возвращает Future
75 Если (!Services.Get<FAuthXbl>()->IsLoggedIn(Params.LocalAccountId))
77   Вызывает Op.SetError(Errors::NotLoggedIn())
78   Вызывает Promise->EmplaceValue()
79   Возвращает Future
82 Объявляет — uint64 XUID = FOnlineAccountIdRegistryXbl::Get().Find(Params.LocalAccountId);
83 Если (XUID == 0)
85   Вызывает Op.SetError(Errors::InvalidUser())
86   Вызывает Promise->EmplaceValue()
87   Возвращает Future
89 Объявляет — FGDKContextHandle GDKContext = static_cast<FOnlineServicesXbl&>(Services).ContextManager->GetGDKContext(XUID);
90 Если (!GDKContext.IsValid())
92   Вызывает Op.SetError(Errors::InvalidUser())
93   Вызывает Promise->EmplaceValue()
94   Возвращает Future
97 Объявляет — HRESULT Result = XblSocialGetSocialRelationshipsAsync(GDKContext, XUID, XblSocialRelationshipFilter::All, 0, 0, *AsyncBlock);
98 Если (Result != S_OK)
100   Объявляет — FOnlineError Error = Errors::FromHRESULT(Result);
101   Вызывает UE_LOGF(LogOnlineServices, Warning, "[%s]: Failed to make query. Error %ls", __FUNCTION__, *Error.GetLogString())
102   Вызывает Op.SetError(MoveTemp(Error))
103   Вызывает Promise->EmplaceValue()
104   Возвращает Future
106 Возвращает Future
```

<a id="sym-538351"></a>

## UE::Online::FSocialXbl::QueryFriends::__anond8db249d0102::__anond8db249d0202

Plugins/Online/Microsoft/OnlineServicesXbl/Source/Private/Online/SocialXbl.cpp, строка 62 · function

```
UE::Online::FSocialXbl::QueryFriends::__anond8db249d0102::__anond8db249d0202(class FGDKAsyncBlock*)
```

Лямбда AST · строки 62–64

```
61 Захват лямбды — [Promise]
63 Вызывает Promise->EmplaceValue()
```

<a id="sym-538352"></a>

## UE::Online::FSocialXbl::QueryFriends::__anond8db249d0302

Plugins/Online/Microsoft/OnlineServicesXbl/Source/Private/Online/SocialXbl.cpp, строка 109 · function

```
UE::Online::FSocialXbl::QueryFriends::__anond8db249d0302(TOnlineAsyncOp<FQueryFriends>& Op)
```

Лямбда AST · строки 109–141

```
108 Захват лямбды — [this]
110 Объявляет — const TSharedRef<FGDKAsyncBlock>& AsyncBlock = GetOpDataChecked<TSharedRef<FGDKAsyncBlock>>(Op, UE_XBL_ASYNC_BLOCK_KEY_NAME);
111 Объявляет — XblSocialRelationshipResultHandle RelationshipHandle = nullptr;
112 Объявляет — HRESULT Result = XblSocialGetSocialRelationshipsResult(*AsyncBlock, &RelationshipHandle);
113 Если (FAILED(Result))
115   Объявляет — FOnlineError Error = Errors::FromHRESULT(Result);
116   Вызывает UE_LOGF(LogOnlineServices, Warning, "[%s]: Failed query friends. Error %ls", __FUNCTION__, *Error.GetLogString())
117   Вызывает Op.SetError(MoveTemp(Error))
118   Завершает вызов без значения
121 Объявляет — const XblSocialRelationship* SocialRelationships = nullptr;
122 Объявляет — size_t ItemCount = 0;
123 Записывает в Result значение XblSocialRelationshipResultGetRelationships(RelationshipHandle, &SocialRelationships, &ItemCount)
124 Если (Result != S_OK)
126   Вызывает XblSocialRelationshipResultCloseHandle(RelationshipHandle)
127   Объявляет — FOnlineError Error = Errors::FromHRESULT(Result);
128   Вызывает UE_LOGF(LogOnlineServices, Warning, "[%s]: Failed get query friends result. Error %ls", __FUNCTION__, *Error.GetLogString())
129   Вызывает Op.SetError(MoveTemp(Error))
130   Завершает вызов без значения
133 Объявляет — TSharedRef<TArray<uint64>> Friends = MakeShared<TArray<uint64>>();
134 Операция — Op.Data.Set<TSharedRef<TArray<uint64>>>(UE_XBL_FRIEND_ID_KEY_NAME, Friends)
136 Цикл — for (int32 Index = 0; Index < ItemCount; ++Index)
138   Вызывает (*Friends).Add(SocialRelationships[Index].xboxUserId)
140 Вызывает Op.Data.Set<XblSocialRelationshipResultHandle>(UE_XBL_RELATIONSHIPS_KEY_NAME, RelationshipHandle)
```

<a id="sym-538353"></a>

## UE::Online::FSocialXbl::QueryFriends::__anond8db249d0402

Plugins/Online/Microsoft/OnlineServicesXbl/Source/Private/Online/SocialXbl.cpp, строка 142 · function

```
UE::Online::FSocialXbl::QueryFriends::__anond8db249d0402(TOnlineAsyncOp<FQueryFriends>& Op)
```

Лямбда AST · строки 142–210

```
141 Захват лямбды — [this]
143 Объявляет — XblSocialRelationshipResultHandle RelationshipHandle = GetOpDataChecked<XblSocialRelationshipResultHandle>(Op, UE_XBL_RELATIONSHIPS_KEY_NAME);
144 Объявляет — TSharedRef<TPromise<TContinuationResult<void>>> Promise = MakeShared<TPromise<TContinuationResult<void>>>();
145 Объявляет — TFuture<TContinuationResult<void>> Future = Promise->GetFuture();
146 Объявляет — TSharedRef<FGDKAsyncBlock> AsyncBlock = MakeShared<FGDKAsyncBlock>(nullptr, [Promise, WeakOperation = TWeakPtr<TOnlineAsyncOp<FQueryFriends>>(Op.AsShared())](class FGDKAsyncBlock*) mutable { TSharedPtr<TOnlineAsyncOp<FQueryFriends>> Op = WeakOperation.Pin(); if (Op) { XblSocialRelationshipResultHandle RelationshipHandle = GetOpDataChecked<XblSocialRelationshipResultHandle>(*Op, UE_XBL_RELATIONSHIPS_KEY_NAME); const XblSocialRelationship* SocialRelationships = nullptr; size_t ItemCount = 0; HRESULT Result = XblSocialRelationshipResultGetRelationships(RelationshipHandle, &SocialRelationships, &ItemCount); if (Result != S_OK) { XblSocialRelationshipResultCloseHandle(RelationshipHandle); FOnlineError Error = Errors::FromHRESULT(Result); UE_LOGF(LogOnlineServices, Warning, "[%s]: Failed get query friends result. Error %ls", __FUNCTION__, *Error.GetLogString()); Op->SetError(MoveTemp(Error)); return; } const TSharedRef<TArray<uint64>>& Friends = GetOpDataChecked<TSharedRef<TArray<uint64>>>(*Op, UE_XBL_FRIEND_ID_KEY_NAME); for (int32 Index = 0; Index < ItemCount; ++Index) { (*Friends).Add(SocialRelationships[Index].xboxUserId); } } Promise->EmplaceValue(TContinuationResult<void>::Repeat()); });
174 Вызывает Op.Data.Set<TSharedRef<FGDKAsyncBlock>>(UE_XBL_ASYNC_BLOCK_KEY_NAME, AsyncBlock)
176 Если (RelationshipHandle == nullptr)
178   Вызывает Op.SetError(Errors::InvalidState())
179   Возвращает Future
181 Объявляет — bool bHasMore = false;
182 Объявляет — HRESULT Result = XblSocialRelationshipResultHasNext(RelationshipHandle, &bHasMore);
183 Если (FAILED(Result))
185   Вызывает XblSocialRelationshipResultCloseHandle(RelationshipHandle)
186   Объявляет — FOnlineError Error = Errors::FromHRESULT(Result);
187   Вызывает UE_LOGF(LogOnlineServices, Warning, "[%s]: Failed query friends pages. Error %ls", __FUNCTION__, *Error.GetLogString())
188   Вызывает Op.SetError(MoveTemp(Error))
189   Возвращает Future
191 Если (!bHasMore)
193   Вызывает XblSocialRelationshipResultCloseHandle(RelationshipHandle)
194   Вызывает Promise->EmplaceValue(TContinuationResult<void>::Complete())
195   Возвращает Future
198 Записывает в Result значение XblSocialRelationshipResultGetNextResult(*AsyncBlock, &RelationshipHandle)
199 Если (FAILED(Result))
201   Вызывает XblSocialRelationshipResultCloseHandle(RelationshipHandle)
202   Объявляет — FOnlineError Error = Errors::FromHRESULT(Result);
203   Вызывает UE_LOGF(LogOnlineServices, Warning, "[%s]: Failed query friends page. Error %ls", __FUNCTION__, *Error.GetLogString())
204   Вызывает Op.SetError(MoveTemp(Error))
205   Возвращает Future
207 Вызывает Op.Data.Set<XblSocialRelationshipResultHandle>(UE_XBL_RELATIONSHIPS_KEY_NAME, RelationshipHandle)
208 Возвращает Future
```

<a id="sym-538354"></a>

## UE::Online::FSocialXbl::QueryFriends::__anond8db249d0402::__anond8db249d0502

Plugins/Online/Microsoft/OnlineServicesXbl/Source/Private/Online/SocialXbl.cpp, строка 147 · function

```
UE::Online::FSocialXbl::QueryFriends::__anond8db249d0402::__anond8db249d0502(class FGDKAsyncBlock*)
```

Лямбда AST · строки 147–172

```
146 Захват лямбды — [Promise, WeakOperation = TWeakPtr<TOnlineAsyncOp<FQueryFriends>>(Op.AsShared())]
148 Объявляет — TSharedPtr<TOnlineAsyncOp<FQueryFriends>> Op = WeakOperation.Pin();
149 Если (Op)
151   Объявляет — XblSocialRelationshipResultHandle RelationshipHandle = GetOpDataChecked<XblSocialRelationshipResultHandle>(*Op, UE_XBL_RELATIONSHIPS_KEY_NAME);
153   Объявляет — const XblSocialRelationship* SocialRelationships = nullptr;
154   Объявляет — size_t ItemCount = 0;
155   Объявляет — HRESULT Result = XblSocialRelationshipResultGetRelationships(RelationshipHandle, &SocialRelationships, &ItemCount);
156   Если (Result != S_OK)
158     Вызывает XblSocialRelationshipResultCloseHandle(RelationshipHandle)
159     Объявляет — FOnlineError Error = Errors::FromHRESULT(Result);
160     Вызывает UE_LOGF(LogOnlineServices, Warning, "[%s]: Failed get query friends result. Error %ls", __FUNCTION__, *Error.GetLogString())
161     Вызывает Op->SetError(MoveTemp(Error))
162     Завершает вызов без значения
164   Объявляет — const TSharedRef<TArray<uint64>>& Friends = GetOpDataChecked<TSharedRef<TArray<uint64>>>(*Op, UE_XBL_FRIEND_ID_KEY_NAME);
166   Цикл — for (int32 Index = 0; Index < ItemCount; ++Index)
168     Вызывает (*Friends).Add(SocialRelationships[Index].xboxUserId)
171 Вызывает Promise->EmplaceValue(TContinuationResult<void>::Repeat())
```

<a id="sym-538355"></a>

## UE::Online::FSocialXbl::QueryFriends::__anond8db249d0602

Plugins/Online/Microsoft/OnlineServicesXbl/Source/Private/Online/SocialXbl.cpp, строка 212 · function

```
UE::Online::FSocialXbl::QueryFriends::__anond8db249d0602(TOnlineAsyncOp<FQueryFriends>& Op)
```

Лямбда AST · строки 212–239

```
211 Захват лямбды — [this]
213 Объявляет — const TSharedRef<TArray<uint64>>& Friends = GetOpDataChecked<TSharedRef<TArray<uint64>>>(Op, UE_XBL_FRIEND_ID_KEY_NAME);
214 Объявляет — const FQueryFriends::Params& Params = Op.GetParams();
215 Объявляет — TMap<FAccountId, TSharedRef<FFriend>>& CurrenrFriendsList = FriendsLists.FindOrAdd(Params.LocalAccountId);
216 Объявляет — TMap<FAccountId, TSharedRef<FFriend>> NewFriendsList;
217 Объявляет — TArray<FAccountId>& AvoidList = AvoidLists.FindOrAdd(Params.LocalAccountId);
219 Перебор — for (uint64 XUID : *Friends)
221   Объявляет — FAccountId FriendId = FOnlineAccountIdRegistryXbl::Get().FindOrAddAccountId(XUID);
222   Если (AvoidList.Contains(FriendId))
224     Переходит к следующей итерации — continue;
226   Объявляет — TSharedRef<FFriend> Friend = MakeShared<FFriend>();
227   Записывает в Friend->FriendId значение FriendId
228   Записывает в Friend->Relationship значение ERelationship::Friend
229   Вызывает NewFriendsList.Emplace(FriendId, Friend)
230   Если (!CurrenrFriendsList.Contains(FriendId))
232     Вызывает BroadcastRelationshipUpdated(Params.LocalAccountId, FriendId, ERelationship::NotFriend, ERelationship::Friend)
235 Вызывает FriendsLists.Emplace(Params.LocalAccountId,MoveTemp(NewFriendsList))
237 Вызывает Op.SetResult(FQueryFriends::Result{ })
```

<a id="sym-538356"></a>

## UE::Online::FSocialXbl::GetFriends

Plugins/Online/Microsoft/OnlineServicesXbl/Source/Private/Online/SocialXbl.cpp, строка 245 · function

```
TOnlineResult<FGetFriends> UE::Online::FSocialXbl::GetFriends(FGetFriends::Params && Params)
```

AST · строки 245–254

```
247 Если (TMap<FAccountId, TSharedRef<FFriend>>* FriendsList = FriendsLists.Find(Params.LocalAccountId))
249   Объявляет — FGetFriends::Result Result;
250   Вызывает FriendsList->GenerateValueArray(Result.Friends)
251   Возвращает TOnlineResult<FGetFriends>(MoveTemp(Result))
253 Возвращает TOnlineResult<FGetFriends>(Errors::InvalidState())
```

<a id="sym-538357"></a>

## UE::Online::FSocialXbl::SendFriendInvite

Plugins/Online/Microsoft/OnlineServicesXbl/Source/Private/Online/SocialXbl.cpp, строка 256 · function

```
TOnlineAsyncOpHandle<FSendFriendInvite> UE::Online::FSocialXbl::SendFriendInvite(FSendFriendInvite::Params && InParams)
```

AST · строки 256–287

```
258 Объявляет — TOnlineAsyncOpRef<FSendFriendInvite> Op = GetJoinableOp<FSendFriendInvite>(MoveTemp(InParams));
259 Если (Op->IsReady())
261   Возвращает Op->GetHandle()
263 Вызывает Op->Then([this](TOnlineAsyncOp<FSendFriendInvite>& Op) { const FSendFriendInvite::Params& Params = Op.GetParams(); FShowUserProfile::Params CallParams; CallParams.LocalAccountId = Params.LocalAccountId; CallParams.AccountId = Params.TargetAccountId; TOnlineAsyncOpHandle<FShowUserProfile> QueryHandle = Services.Get<FUserInfoXbl>()->ShowUserProfile(MoveTemp(CallParams)); TSharedRef<TPromise<void>> Promise = MakeShared<TPromise<void>>(); TFuture<void> Future = Promise->GetFuture(); QueryHandle.OnComplete([Promise](const TOnlineResult<FShowUserProfile>& Result) { Promise->EmplaceValue(); }); }).Then([this](TOnlineAsyncOp<FSendFriendInvite>& Op) { Op.SetResult(FSendFriendInvite::Result{}); }).Enqueue(Services.GetParallelQueue())
285 Возвращает Op->GetHandle()
```

<a id="sym-538358"></a>

## UE::Online::FSocialXbl::SendFriendInvite::__anond8db249d0702

Plugins/Online/Microsoft/OnlineServicesXbl/Source/Private/Online/SocialXbl.cpp, строка 264 · function

```
UE::Online::FSocialXbl::SendFriendInvite::__anond8db249d0702(TOnlineAsyncOp<FSendFriendInvite>& Op)
```

Лямбда AST · строки 264–279

```
263 Захват лямбды — [this]
265 Объявляет — const FSendFriendInvite::Params& Params = Op.GetParams();
267 Объявляет — FShowUserProfile::Params CallParams;
268 Записывает в CallParams.LocalAccountId значение Params.LocalAccountId
269 Записывает в CallParams.AccountId значение Params.TargetAccountId
270 Объявляет — TOnlineAsyncOpHandle<FShowUserProfile> QueryHandle = Services.Get<FUserInfoXbl>()->ShowUserProfile(MoveTemp(CallParams));
272 Объявляет — TSharedRef<TPromise<void>> Promise = MakeShared<TPromise<void>>();
273 Объявляет — TFuture<void> Future = Promise->GetFuture();
274 Вызывает QueryHandle.OnComplete([Promise](const TOnlineResult<FShowUserProfile>& Result) { Promise->EmplaceValue(); })
```

<a id="sym-538359"></a>

## UE::Online::FSocialXbl::SendFriendInvite::__anond8db249d0702::__anond8db249d0802

Plugins/Online/Microsoft/OnlineServicesXbl/Source/Private/Online/SocialXbl.cpp, строка 275 · function

```
UE::Online::FSocialXbl::SendFriendInvite::__anond8db249d0702::__anond8db249d0802(const TOnlineResult<FShowUserProfile>& Result)
```

Лямбда AST · строки 275–277

```
274 Захват лямбды — [Promise]
276 Вызывает Promise->EmplaceValue()
```

<a id="sym-538360"></a>

## UE::Online::FSocialXbl::SendFriendInvite::__anond8db249d0902

Plugins/Online/Microsoft/OnlineServicesXbl/Source/Private/Online/SocialXbl.cpp, строка 280 · function

```
UE::Online::FSocialXbl::SendFriendInvite::__anond8db249d0902(TOnlineAsyncOp<FSendFriendInvite>& Op)
```

Лямбда AST · строки 280–283

```
279 Захват лямбды — [this]
281 Вызывает Op.SetResult(FSendFriendInvite::Result{})
```

<a id="sym-538361"></a>

## UE::Online::FSocialXbl::QueryBlockedUsers

Plugins/Online/Microsoft/OnlineServicesXbl/Source/Private/Online/SocialXbl.cpp, строка 290 · function

```
TOnlineAsyncOpHandle<FQueryBlockedUsers> UE::Online::FSocialXbl::QueryBlockedUsers(FQueryBlockedUsers::Params && InParams)
```

AST · строки 290–400

```
292 Объявляет — TOnlineAsyncOpRef<FQueryBlockedUsers> Op = GetJoinableOp<FQueryBlockedUsers>(MoveTemp(InParams));
293 Если (Op->IsReady())
295   Возвращает Op->GetHandle()
298 Вызывает Op->Then([this](TOnlineAsyncOp<FQueryBlockedUsers>& Op) { const FQueryBlockedUsers::Params& Params = Op.GetParams(); TSharedRef<TPromise<void>> Promise = MakeShared<TPromise<void>>(); TFuture<void> Future = Promise->GetFuture(); TSharedRef<FGDKAsyncBlock> AsyncBlock = MakeShared<FGDKAsyncBlock>(nullptr, [Promise](class FGDKAsyncBlock*) { Promise->EmplaceValue(); }); // Capture async block on operation. Op.Data.Set<TSharedRef<FGDKAsyncBlock>>(UE_XBL_ASYNC_BLOCK_KEY_NAME, AsyncBlock); if (!Params.LocalAccountId.IsValid()) { Op.SetError(Errors::InvalidParams()); return; } if (!Services.Get<FAuthXbl>()->IsLoggedIn(Params.LocalAccountId)) { Op.SetError(Errors::NotLoggedIn()); return; } uint64 XUID = FOnlineAccountIdRegistryXbl::Get().Find(Params.LocalAccountId); if (XUID == 0) { Op.SetError(Errors::InvalidUser()); return; } FGDKContextHandle GDKContext = static_cast<FOnlineServicesXbl&>(Services).ContextManager->GetGDKContext(XUID); if (!GDKContext.IsValid()) { Op.SetError(Errors::InvalidUser()); return; } HRESULT Result = XblPrivacyGetAvoidListAsync(GDKContext,*AsyncBlock); if (Result != S_OK) { FOnlineError Error = Errors::FromHRESULT(Result); UE_LOGF(LogOnlineServices, Warning, "[%s]: Failed to make query. Error %ls", __FUNCTION__, *Error.GetLogString()); Op.SetError(MoveTemp(Error)); return; } }) .Then([this](TOnlineAsyncOp<FQueryBlockedUsers>& Op) { const TSharedRef<FGDKAsyncBlock>& AsyncBlock = GetOpDataChecked<TSharedRef<FGDKAsyncBlock>>(Op, UE_XBL_ASYNC_BLOCK_KEY_NAME); size_t ItemCount = 0; HRESULT Result = XblPrivacyGetAvoidListResultCount(*AsyncBlock, &ItemCount); if (FAILED(Result)) { FOnlineError Error = Errors::FromHRESULT(Result); UE_LOGF(LogOnlineServices, Warning, "[%s]: Failed query avoid list. Error %ls", __FUNCTION__, *Error.GetLogString()); Op.SetError(MoveTemp(Error)); return; } TArray<uint64> AvoidList; AvoidList.Reserve(ItemCount); Result = XblPrivacyGetAvoidListResult(*AsyncBlock, ItemCount, AvoidList.GetData()); if (Result != S_OK) { FOnlineError Error = Errors::FromHRESULT(Result); UE_LOGF(LogOnlineServices, Warning, "[%s]: Failed get query avoid list result. Error %ls", __FUNCTION__, *Error.GetLogString()); Op.SetError(MoveTemp(Error)); return; } const FQueryBlockedUsers::Params& Params = Op.GetParams(); TArray<FAccountId>& CurrentAvoidList = AvoidLists.FindOrAdd(Params.LocalAccountId); TArray<FAccountId> NewAvoidList; TMap<FAccountId, TSharedRef<FFriend>>& FriendsList = FriendsLists.FindOrAdd(Params.LocalAccountId); for (uint64 XUID : AvoidList) { FAccountId AvoidId = FOnlineAccountIdRegistryXbl::Get().FindOrAddAccountId(XUID); NewAvoidList.Emplace(AvoidId); if (!CurrentAvoidList.Contains(AvoidId)) { if (FriendsList.Contains(AvoidId)) { FriendsList.Remove(AvoidId); BroadcastRelationshipUpdated(Params.LocalAccountId, AvoidId, ERelationship::Friend, ERelationship::Blocked); } else { BroadcastRelationshipUpdated(Params.LocalAccountId, AvoidId, ERelationship::NotFriend, ERelationship::Blocked); } } } AvoidLists.Emplace(Params.LocalAccountId, MoveTemp(NewAvoidList)); Op.SetResult(FQueryBlockedUsers::Result{ }); }, FOnlineAsyncExecutionPolicy::RunOnGameThread()) .Enqueue(Services.GetParallelQueue())
399 Возвращает Op->GetHandle()
```

<a id="sym-538362"></a>

## UE::Online::FSocialXbl::QueryBlockedUsers::__anond8db249d0a02

Plugins/Online/Microsoft/OnlineServicesXbl/Source/Private/Online/SocialXbl.cpp, строка 299 · function

```
UE::Online::FSocialXbl::QueryBlockedUsers::__anond8db249d0a02(TOnlineAsyncOp<FQueryBlockedUsers>& Op)
```

Лямбда AST · строки 299–345

```
298 Захват лямбды — [this]
300 Объявляет — const FQueryBlockedUsers::Params& Params = Op.GetParams();
302 Объявляет — TSharedRef<TPromise<void>> Promise = MakeShared<TPromise<void>>();
303 Объявляет — TFuture<void> Future = Promise->GetFuture();
305 Объявляет — TSharedRef<FGDKAsyncBlock> AsyncBlock = MakeShared<FGDKAsyncBlock>(nullptr, [Promise](class FGDKAsyncBlock*) { Promise->EmplaceValue(); });
310 Вызывает Op.Data.Set<TSharedRef<FGDKAsyncBlock>>(UE_XBL_ASYNC_BLOCK_KEY_NAME, AsyncBlock)
312 Если (!Params.LocalAccountId.IsValid())
314   Вызывает Op.SetError(Errors::InvalidParams())
315   Завершает вызов без значения
318 Если (!Services.Get<FAuthXbl>()->IsLoggedIn(Params.LocalAccountId))
320   Вызывает Op.SetError(Errors::NotLoggedIn())
321   Завершает вызов без значения
324 Объявляет — uint64 XUID = FOnlineAccountIdRegistryXbl::Get().Find(Params.LocalAccountId);
325 Если (XUID == 0)
327   Вызывает Op.SetError(Errors::InvalidUser())
328   Завершает вызов без значения
330 Объявляет — FGDKContextHandle GDKContext = static_cast<FOnlineServicesXbl&>(Services).ContextManager->GetGDKContext(XUID);
331 Если (!GDKContext.IsValid())
333   Вызывает Op.SetError(Errors::InvalidUser())
334   Завершает вызов без значения
337 Объявляет — HRESULT Result = XblPrivacyGetAvoidListAsync(GDKContext,*AsyncBlock);
338 Если (Result != S_OK)
340   Объявляет — FOnlineError Error = Errors::FromHRESULT(Result);
341   Вызывает UE_LOGF(LogOnlineServices, Warning, "[%s]: Failed to make query. Error %ls", __FUNCTION__, *Error.GetLogString())
342   Вызывает Op.SetError(MoveTemp(Error))
343   Завершает вызов без значения
```

<a id="sym-538363"></a>

## UE::Online::FSocialXbl::QueryBlockedUsers::__anond8db249d0a02::__anond8db249d0b02

Plugins/Online/Microsoft/OnlineServicesXbl/Source/Private/Online/SocialXbl.cpp, строка 306 · function

```
UE::Online::FSocialXbl::QueryBlockedUsers::__anond8db249d0a02::__anond8db249d0b02(class FGDKAsyncBlock*)
```

Лямбда AST · строки 306–308

```
305 Захват лямбды — [Promise]
307 Вызывает Promise->EmplaceValue()
```

<a id="sym-538364"></a>

## UE::Online::FSocialXbl::QueryBlockedUsers::__anond8db249d0c02

Plugins/Online/Microsoft/OnlineServicesXbl/Source/Private/Online/SocialXbl.cpp, строка 347 · function

```
UE::Online::FSocialXbl::QueryBlockedUsers::__anond8db249d0c02(TOnlineAsyncOp<FQueryBlockedUsers>& Op)
```

Лямбда AST · строки 347–396

```
346 Захват лямбды — [this]
348 Объявляет — const TSharedRef<FGDKAsyncBlock>& AsyncBlock = GetOpDataChecked<TSharedRef<FGDKAsyncBlock>>(Op, UE_XBL_ASYNC_BLOCK_KEY_NAME);
349 Объявляет — size_t ItemCount = 0;
350 Объявляет — HRESULT Result = XblPrivacyGetAvoidListResultCount(*AsyncBlock, &ItemCount);
351 Если (FAILED(Result))
353   Объявляет — FOnlineError Error = Errors::FromHRESULT(Result);
354   Вызывает UE_LOGF(LogOnlineServices, Warning, "[%s]: Failed query avoid list. Error %ls", __FUNCTION__, *Error.GetLogString())
355   Вызывает Op.SetError(MoveTemp(Error))
356   Завершает вызов без значения
359 Объявляет — TArray<uint64> AvoidList;
360 Вызывает AvoidList.Reserve(ItemCount)
361 Записывает в Result значение XblPrivacyGetAvoidListResult(*AsyncBlock, ItemCount, AvoidList.GetData())
362 Если (Result != S_OK)
364   Объявляет — FOnlineError Error = Errors::FromHRESULT(Result);
365   Вызывает UE_LOGF(LogOnlineServices, Warning, "[%s]: Failed get query avoid list result. Error %ls", __FUNCTION__, *Error.GetLogString())
366   Вызывает Op.SetError(MoveTemp(Error))
367   Завершает вызов без значения
369 Объявляет — const FQueryBlockedUsers::Params& Params = Op.GetParams();
370 Объявляет — TArray<FAccountId>& CurrentAvoidList = AvoidLists.FindOrAdd(Params.LocalAccountId);
371 Объявляет — TArray<FAccountId> NewAvoidList;
372 Объявляет — TMap<FAccountId, TSharedRef<FFriend>>& FriendsList = FriendsLists.FindOrAdd(Params.LocalAccountId);
374 Перебор — for (uint64 XUID : AvoidList)
376   Объявляет — FAccountId AvoidId = FOnlineAccountIdRegistryXbl::Get().FindOrAddAccountId(XUID);
377   Вызывает NewAvoidList.Emplace(AvoidId)
379   Если (!CurrentAvoidList.Contains(AvoidId))
381     Если (FriendsList.Contains(AvoidId))
383       Вызывает FriendsList.Remove(AvoidId)
384       Вызывает BroadcastRelationshipUpdated(Params.LocalAccountId, AvoidId, ERelationship::Friend, ERelationship::Blocked)
386     Иначе
388       Вызывает BroadcastRelationshipUpdated(Params.LocalAccountId, AvoidId, ERelationship::NotFriend, ERelationship::Blocked)
392 Вызывает AvoidLists.Emplace(Params.LocalAccountId, MoveTemp(NewAvoidList))
393 Вызывает Op.SetResult(FQueryBlockedUsers::Result{ })
```

<a id="sym-538365"></a>

## UE::Online::FSocialXbl::GetBlockedUsers

Plugins/Online/Microsoft/OnlineServicesXbl/Source/Private/Online/SocialXbl.cpp, строка 402 · function

```
TOnlineResult<FGetBlockedUsers> UE::Online::FSocialXbl::GetBlockedUsers(FGetBlockedUsers::Params && Params)
```

AST · строки 402–411

```
404 Если (TArray<FAccountId>* AvoidList = AvoidLists.Find(Params.LocalAccountId))
406   Объявляет — FGetBlockedUsers::Result Result;
407   Вызывает Result.BlockedUsers.Append(*AvoidList)
408   Возвращает TOnlineResult<FGetBlockedUsers>(MoveTemp(Result))
410 Возвращает TOnlineResult<FGetBlockedUsers>(Errors::InvalidState())
```

<a id="sym-538366"></a>

## UE::Online::LexFromString

Plugins/Online/Microsoft/OnlineServicesXbl/Source/Private/Online/StatsXbl.cpp, строка 20 · function

```
void UE::Online::LexFromString(EXblStatMode & OutMode,const TCHAR * InStr)
```

AST · строки 20–23

```
22 Записывает в OutMode значение (FCString::Stricmp(InStr, TEXT("Mode2017")) == 0) ? EXblStatMode::Mode2017 : EXblStatMode::Default
```

<a id="sym-538367"></a>

## UE::Online::ParseStatValue

Plugins/Online/Microsoft/OnlineServicesXbl/Source/Private/Online/StatsXbl.cpp, строка 25 · function

```
bool UE::Online::ParseStatValue(FStatValue & TargetUserStat,const char * InStatisticValue,const char * InStatisticType)
```

AST · строки 25–72

```
27 Объявляет — const FString StatisticType = UTF8_TO_TCHAR(InStatisticType);
28 Объявляет — const FString StatisticValue = UTF8_TO_TCHAR(InStatisticValue);
30 Если (FCString::Strcmp(*StatisticType, TEXT("Int32")) == 0)
32   Вызывает TargetUserStat.Set(static_cast<int64>(FCString::Atoi(*StatisticValue)))
33   Возвращает true
35 Если (FCString::Strcmp(*StatisticType, TEXT("UInt32")) == 0)
37   Вызывает TargetUserStat.Set(static_cast<int64>(FCString::Strtoi(*StatisticValue, nullptr, 10)))
38   Возвращает true
40 Если (FCString::Strcmp(*StatisticType, TEXT("Int64")) == 0 || FCString::Strcmp(*StatisticType, TEXT("Integer")) == 0)
43   Вызывает TargetUserStat.Set(FCString::Atoi64(*StatisticValue))
44   Возвращает true
46 Если (FCString::Strcmp(*StatisticType, TEXT("UInt64")) == 0)
48   Вызывает TargetUserStat.Set(static_cast<int64>(FCString::Strtoui64(*StatisticValue, nullptr, 10)))
49   Возвращает true
51 Если (FCString::Strcmp(*StatisticType, TEXT("Float")) == 0)
53   Вызывает TargetUserStat.Set(FCString::Atof(*StatisticValue))
54   Возвращает true
56 Если (FCString::Strcmp(*StatisticType, TEXT("Double")) == 0)
58   Вызывает TargetUserStat.Set(FCString::Atod(*StatisticValue))
59   Возвращает true
61 Если (FCString::Strcmp(*StatisticType, TEXT("Bool")) == 0)
63   Вызывает TargetUserStat.Set(FCString::Strcmp(*StatisticValue, TEXT("False")) != 0)
64   Возвращает true
66 Если (FCString::Strcmp(*StatisticType, TEXT("UnicodeString")) == 0)
68   Вызывает TargetUserStat.Set(*StatisticValue)
69   Возвращает true
71 Возвращает false
```

<a id="sym-538368"></a>

## UE::Online::FStatsXbl::Initialize

Plugins/Online/Microsoft/OnlineServicesXbl/Source/Private/Online/StatsXbl.cpp, строка 74 · function

```
void UE::Online::FStatsXbl::Initialize()
```

AST · строки 74–79

```
76 Вызывает FStatsCommon::Initialize()
77 Вызывает TOnlineComponent::LoadConfig(Config)
78 Записывает в StatUpdateHandle значение static_cast<FOnlineServicesXbl&>(Services).ContextManager->OnStatUpdate().Add(this, &FStatsXbl::OnlineStatUpdate)
```

<a id="sym-538369"></a>

## UE::Online::FStatsXbl::PreShutdown

Plugins/Online/Microsoft/OnlineServicesXbl/Source/Private/Online/StatsXbl.cpp, строка 81 · function

```
void UE::Online::FStatsXbl::PreShutdown()
```

AST · строки 81–85

```
83 Вызывает StatUpdateHandle.Unbind()
84 Вызывает FStatsCommon::PreShutdown()
```

<a id="sym-538370"></a>

## UE::Online::FStatsXbl::OnlineStatUpdate

Plugins/Online/Microsoft/OnlineServicesXbl/Source/Private/Online/StatsXbl.cpp, строка 87 · function

```
void UE::Online::FStatsXbl::OnlineStatUpdate(const FOnlineStatUpdate & Update)
```

AST · строки 87–117

```
89 Объявляет — FAccountId LocalAccountID = FOnlineAccountIdRegistryXbl::Get().Find(Update.XUID);
90 Если (!LocalAccountID.IsValid())
92   Завершает вызов без значения
94 Объявляет — TArray<FUserStats> UpdateUsersStats;
97 Объявляет — FUserStats* LocalUserStats = CachedUsersStats.FindByPredicate([&LocalAccountID](FUserStats& UserStats) { return UserStats.AccountId == LocalAccountID; });
101 Если (!LocalUserStats)
103   Завершает вызов без значения
105 Если (!LocalUserStats->Stats.Contains(Update.StatisticName))
107   Завершает вызов без значения
109 Если (!ParseStatValue(LocalUserStats->Stats[Update.StatisticName], TCHAR_TO_ANSI(*Update.StatisticValue), TCHAR_TO_ANSI(*Update.StatisticType)))
111   Завершает вызов без значения
113 Вызывает UpdateUsersStats.AddDefaulted(1)
114 Записывает в UpdateUsersStats[0].AccountId значение LocalUserStats->AccountId
115 Вызывает UpdateUsersStats[0].Stats.Emplace(Update.StatisticName, LocalUserStats->Stats[Update.StatisticName])
116 Вызывает OnStatsUpdatedEvent.Broadcast({ LocalAccountID ,MoveTemp(UpdateUsersStats) })
```

<a id="sym-538371"></a>

## UE::Online::FStatsXbl::OnlineStatUpdate::__anon05cfbd510102

Plugins/Online/Microsoft/OnlineServicesXbl/Source/Private/Online/StatsXbl.cpp, строка 98 · function

```
UE::Online::FStatsXbl::OnlineStatUpdate::__anon05cfbd510102(FUserStats& UserStats)
```

Лямбда AST · строки 98–100

```
97 Захват лямбды — [&LocalAccountID]
99 Возвращает UserStats.AccountId == LocalAccountID
```

<a id="sym-538372"></a>

## UE::Online::FStatsXbl::TriggerEvent

Plugins/Online/Microsoft/OnlineServicesXbl/Source/Private/Online/StatsXbl.cpp, строка 119 · function

```
TOnlineAsyncOpHandle<FTriggerEvent> UE::Online::FStatsXbl::TriggerEvent(FTriggerEvent::Params && InParams)
```

AST · строки 119–137

```
121 Объявляет — TOnlineAsyncOpRef<FTriggerEvent> Op = GetOp<FTriggerEvent>(MoveTemp(InParams));
123 Если (!Op->IsReady())
125   Вызывает Op->Then([this](TOnlineAsyncOp<FTriggerEvent>& Op) { const FTriggerEvent::Params& Params = Op.GetParams(); if (!static_cast<FOnlineServicesXbl&>(Services).EventLauncher->TriggerEvent(Params.LocalAccountId, *Params.EventName, Params.EventParams)) { Op.SetError(Errors::Unknown()); return; } Op.SetResult({}); }, FOnlineAsyncExecutionPolicy::RunOnThreadPool()).Enqueue(Services.GetParallelQueue())
136 Возвращает Op->GetHandle()
```

<a id="sym-538373"></a>

## UE::Online::FStatsXbl::TriggerEvent::__anon05cfbd510202

Plugins/Online/Microsoft/OnlineServicesXbl/Source/Private/Online/StatsXbl.cpp, строка 126 · function

```
UE::Online::FStatsXbl::TriggerEvent::__anon05cfbd510202(TOnlineAsyncOp<FTriggerEvent>& Op)
```

Лямбда AST · строки 126–134

```
125 Захват лямбды — [this]
127 Объявляет — const FTriggerEvent::Params& Params = Op.GetParams();
128 Если (!static_cast<FOnlineServicesXbl&>(Services).EventLauncher->TriggerEvent(Params.LocalAccountId, *Params.EventName, Params.EventParams))
130   Вызывает Op.SetError(Errors::Unknown())
131   Завершает вызов без значения
133 Вызывает Op.SetResult({})
```

<a id="sym-538374"></a>

## UE::Online::FStatsXbl::QueryStats

Plugins/Online/Microsoft/OnlineServicesXbl/Source/Private/Online/StatsXbl.cpp, строка 139 · function

```
TOnlineAsyncOpHandle<FQueryStats> UE::Online::FStatsXbl::QueryStats(FQueryStats::Params && InParams)
```

AST · строки 139–160

```
142 Объявляет — FBatchQueryStats::Params BatchParams;
143 Записывает в BatchParams.LocalAccountId значение InParams.LocalAccountId
144 Записывает в BatchParams.StatNames значение InParams.StatNames
145 Вызывает BatchParams.TargetAccountIds.Add(InParams.TargetAccountId)
146 Объявляет — TOnlineAsyncOpRef<FBatchQueryStats> Op = BatchQueryStatsImpl(MoveTemp(BatchParams));
148 Возвращает Op->GetWrappedHandle<FQueryStats>([](const TOnlineResult<FBatchQueryStats>& Result) { if (Result.IsOk()) { const FUserStats& TargetUserStats = Result.GetOkValue().UsersStats[0]; return TOnlineResult<FQueryStats>(FQueryStats::Result(TargetUserStats.Stats)); } else { return TOnlineResult<FQueryStats>(Result.GetErrorValue()); } })
```

<a id="sym-538375"></a>

## UE::Online::FStatsXbl::QueryStats::__anon05cfbd510302

Plugins/Online/Microsoft/OnlineServicesXbl/Source/Private/Online/StatsXbl.cpp, строка 149 · function

```
UE::Online::FStatsXbl::QueryStats::__anon05cfbd510302(const TOnlineResult<FBatchQueryStats>& Result)
```

Лямбда AST · строки 149–159

```
148 Захват лямбды — []
150 Если (Result.IsOk())
152   Объявляет — const FUserStats& TargetUserStats = Result.GetOkValue().UsersStats[0];
153   Возвращает TOnlineResult<FQueryStats>(FQueryStats::Result(TargetUserStats.Stats))
155 Иначе
157   Возвращает TOnlineResult<FQueryStats>(Result.GetErrorValue())
```

<a id="sym-538376"></a>

## UE::Online::FStatsXbl::BatchQueryStatsImpl

Plugins/Online/Microsoft/OnlineServicesXbl/Source/Private/Online/StatsXbl.cpp, строка 162 · function

```
TOnlineAsyncOpRef<FBatchQueryStats> UE::Online::FStatsXbl::BatchQueryStatsImpl(FBatchQueryStats::Params && InParams)
```

AST с фрагментами · строки 162–327

```
164 Объявляет — TOnlineAsyncOpRef<FBatchQueryStats> Op = GetJoinableOp<FBatchQueryStats>(MoveTemp(InParams));
165 Если (Op->IsReady())
167   Возвращает Op
169 Вызывает Op->Then([this](TOnlineAsyncOp<FBatchQueryStats>& Op) { TSharedRef<TPromise<void>> Promise = MakeShared<TPromise<void>>(); TFuture<void> Future = Promise->GetFuture(); TSharedRef<FGDKAsyncBlock> AsyncBlock = MakeShared<FGDKAsyncBlock>(nullptr, [Promise](class FGDKAsyncBlock*) { //process results in next step Promise->EmplaceValue(); }); Op.Data.Set<TSharedRef<FGDKAsyncBlock>>(UE_XBL_ASYNC_BLOCK_KEY_NAME, AsyncBlock); const FBatchQueryStats::Params& Params = Op.GetParams(); if (!Params.LocalAccountId.IsValid()) { Op.SetError(Errors::InvalidParams()); Promise->EmplaceValue(); return Future; } if (!Services.Get<FAuthXbl>()->IsLoggedIn(Params.LocalAccountId)) { Op.SetError(Errors::NotLoggedIn()); Promise->EmplaceValue(); return Future; } FGDKContextHandle GDKContext = static_cast<FOnlineServicesXbl&>(Services).ContextManager->GetGDKContext(FOnlineAccountIdRegistryXbl::Get().Find(Params.LocalAccountId)); TArray<uint64> QueryUserIds; for (const FAccountId& Target : Params.TargetAccountIds) { uint64 XUID = FOnlineAccountIdRegistryXbl::Get().Find(Target); if (XUID == 0) { UE_LOGF(LogOnlineServices, Verbose, "[%s]: Failed to find XUID for user %ls", __FUNCTION__, *ToLogString(Target)); continue; } QueryUserIds.Add(XUID); } TArray<TArray<ANSICHAR>> StatisticNamesStore; TArray<const ANSICHAR*> StatNamesCharPtr; for (const FString& StatName : Params.StatNames) { TArray<ANSICHAR>& AnsiCharArray = StatisticNamesStore.AddDefaulted_GetRef(); AnsiCharArray.Append(TCHAR_TO_ANSI(*StatName), StatName.Len() + 1); StatNamesCharPtr.Add(AnsiCharArray.GetData()); } const ANSICHAR* Scid = nullptr; XblGetScid(&Scid); HRESULT Result = XblUserStatisticsGetMultipleUserStatisticsAsync(GDKContext, QueryUserIds.GetData(), QueryUserIds.Num(), Scid, StatNamesCharPtr.GetData(), StatNamesCharPtr.Num(), *AsyncBlock); if (FAILED(Result)) { FOnlineError Error = Errors::FromHRESULT(Result); Op.SetError(MoveTemp(Error)); Promise->EmplaceValue(); UE_LOGF(LogOnlineServices, Warning, "[%s]: Failed to query stats. Error %ls", __FUNCTION__, *Error.GetLogString()); return Future; } Result = XblUserStatisticsTrackStatistics(GDKContext, QueryUserIds.GetData(), QueryUserIds.Num(), Scid, StatNamesCharPtr.GetData(), StatNamesCharPtr.Num()); if (FAILED(Result)) { FOnlineError Error = Errors::FromHRESULT(Result); UE_LOGF(LogOnlineServices, Warning, "[%s]: Failed to register for stat update events stats. Error %ls", __FUNCTION__, *Error.GetLogString()) } return Future; }) .Then([this](TOnlineAsyncOp<FBatchQueryStats>& Op) { const TSharedRef<FGDKAsyncBlock>& AsyncBlock = GetOpDataChecked<TSharedRef<FGDKAsyncBlock>>(Op, UE_XBL_ASYNC_BLOCK_KEY_NAME); uint64 ResultSizeInBytes = 0; HRESULT Result = XblUserStatisticsGetMultipleUserStatisticsResultSize(*AsyncBlock, &ResultSizeInBytes); if (FAILED(Result)) { FOnlineError Error = Errors::FromHRESULT(Result); UE_LOGF(LogOnlineServices, Warning, "[%s]: Failed get statistics query result size. Error %ls", __FUNCTION__, *Error.GetLogString()); Op.SetError(MoveTemp(Error)); return; } TArray<uint8> ResultBuffer; ResultBuffer.SetNumUninitialized(ResultSizeInBytes); XblUserStatisticsResult* StatisticsResultsArray{}; uint64 ResultsCount = 0; uint64 BytesRead = 0; // If a value for this stat has never been set for this user, the query will return no entry for it Result = XblUserStatisticsGetMultipleUserStatisticsResult(*AsyncBlock, ResultSizeInBytes, ResultBuffer.GetData(), &StatisticsResultsArray, &ResultsCount, &BytesRead); if (FAILED(Result)) { FOnlineError Error = Errors::FromHRESULT(Result); UE_LOGF(LogOnlineServices, Warning, "[%s]: Failed get statistics query results. Error %ls", __FUNCTION__, *Error.GetLogString()); Op.SetError(MoveTemp(Error)); return; } const ANSICHAR* Scid = nullptr; XblGetScid(&Scid); TArray<FUserStats> NewStats; for (uint64 ResultsIndex = 0; ResultsIndex < ResultsCount; ++ResultsIndex) // Iterate over returned users { const XblUserStatisticsResult& StatisticsResultForUser = StatisticsResultsArray[ResultsIndex]; FAccountId TargetAccountID = FOnlineAccountIdRegistryXbl::Get().Find(StatisticsResultForUser.xboxUserId); if (!TargetAccountID.IsValid()) { continue; } FUserStats* TargetUserStats = CachedUsersStats.FindByPredicate([&TargetAccountID](FUserStats& UserStats) { return UserStats.AccountId == TargetAccountID; }); if (!TargetUserStats) { int Index = CachedUsersStats.Emplace(TargetAccountID, TMap<FString, FStatValue>{}); TargetUserStats = &CachedUsersStats[Index]; } FUserStats& NewTargetUserStats = NewStats.Emplace_GetRef(); NewTargetUserStats.AccountId = TargetAccountID; for (uint32 i = 0; i < StatisticsResultForUser.serviceConfigStatisticsCount; ++i) //Iterates over titles (we should just get our one) { const XblServiceConfigurationStatistic& ServiceConfigStat = StatisticsResultForUser.serviceConfigStatistics[i]; if (strcmp(ServiceConfigStat.serviceConfigurationId, Scid) != 0) { continue; } for (uint32 j = 0; j < ServiceConfigStat.statisticsCount; ++j) //Iterate on stats { const XblStatistic& Stat = ServiceConfigStat.statistics[j]; FString StatName = UTF8_TO_TCHAR(Stat.statisticName); FStatValue& NewStat = TargetUserStats->Stats.FindOrAdd(StatName); if (ParseStatValue(NewStat, Stat.value, Stat.statisticType)) { NewTargetUserStats.Stats.Add(StatName, NewStat); } } } } FBatchQueryStats::Result OpResult; OpResult.UsersStats = MoveTemp(NewStats); Op.SetResult(MoveTemp(OpResult)); return; })
325 Вызывает Op->Enqueue(Services.GetParallelQueue())
326 Возвращает Op
```

<a id="sym-538377"></a>

## UE::Online::FStatsXbl::BatchQueryStatsImpl::__anon05cfbd510402

Plugins/Online/Microsoft/OnlineServicesXbl/Source/Private/Online/StatsXbl.cpp, строка 170 · function

```
UE::Online::FStatsXbl::BatchQueryStatsImpl::__anon05cfbd510402(TOnlineAsyncOp<FBatchQueryStats>& Op)
```

Лямбда AST с фрагментами · строки 170–242

```
169 Захват лямбды — [this]
171 Объявляет — TSharedRef<TPromise<void>> Promise = MakeShared<TPromise<void>>();
172 Объявляет — TFuture<void> Future = Promise->GetFuture();
173 Объявляет — TSharedRef<FGDKAsyncBlock> AsyncBlock = MakeShared<FGDKAsyncBlock>(nullptr, [Promise](class FGDKAsyncBlock*) { //process results in next step Promise->EmplaceValue(); });
178 Вызывает Op.Data.Set<TSharedRef<FGDKAsyncBlock>>(UE_XBL_ASYNC_BLOCK_KEY_NAME, AsyncBlock)
180 Объявляет — const FBatchQueryStats::Params& Params = Op.GetParams();
181 Если (!Params.LocalAccountId.IsValid())
183   Вызывает Op.SetError(Errors::InvalidParams())
184   Вызывает Promise->EmplaceValue()
185   Возвращает Future
188 Если (!Services.Get<FAuthXbl>()->IsLoggedIn(Params.LocalAccountId))
190   Вызывает Op.SetError(Errors::NotLoggedIn())
191   Вызывает Promise->EmplaceValue()
192   Возвращает Future
195 Объявляет — FGDKContextHandle GDKContext = static_cast<FOnlineServicesXbl&>(Services).ContextManager->GetGDKContext(FOnlineAccountIdRegistryXbl::Get().Find(Params.LocalAccountId));
197 Объявляет — TArray<uint64> QueryUserIds;
198 Перебор — for (const FAccountId& Target : Params.TargetAccountIds)
200   Объявляет — uint64 XUID = FOnlineAccountIdRegistryXbl::Get().Find(Target);
201   Если (XUID == 0)
203     Вызывает UE_LOGF(LogOnlineServices, Verbose, "[%s]: Failed to find XUID for user %ls", __FUNCTION__, *ToLogString(Target))
204     Переходит к следующей итерации — continue;
206   Вызывает QueryUserIds.Add(XUID)
209 Объявляет — TArray<TArray<ANSICHAR>> StatisticNamesStore;
210 Объявляет — TArray<const ANSICHAR*> StatNamesCharPtr;
212 Перебор — for (const FString& StatName : Params.StatNames)
214   Объявляет — TArray<ANSICHAR>& AnsiCharArray = StatisticNamesStore.AddDefaulted_GetRef();
215   Вызывает AnsiCharArray.Append(TCHAR_TO_ANSI(*StatName), StatName.Len() + 1)
216   Вызывает StatNamesCharPtr.Add(AnsiCharArray.GetData())
219 Объявляет — const ANSICHAR* Scid = nullptr;
220 Вызывает XblGetScid(&Scid)
222 Объявляет — HRESULT Result = XblUserStatisticsGetMultipleUserStatisticsAsync(GDKContext, QueryUserIds.GetData(), QueryUserIds.Num(), Scid, StatNamesCharPtr.GetData(), StatNamesCharPtr.Num(), *AsyncBlock);
225 Если (FAILED(Result))
227   Объявляет — FOnlineError Error = Errors::FromHRESULT(Result);
228   Вызывает Op.SetError(MoveTemp(Error))
229   Вызывает Promise->EmplaceValue()
230   Вызывает UE_LOGF(LogOnlineServices, Warning, "[%s]: Failed to query stats. Error %ls", __FUNCTION__, *Error.GetLogString())
231   Возвращает Future
234 Записывает в Result значение XblUserStatisticsTrackStatistics(GDKContext, QueryUserIds.GetData(), QueryUserIds.Num(), Scid, StatNamesCharPtr.GetData(), StatNamesCharPtr.Num())
236 Если (FAILED(Result))
238   Объявляет — FOnlineError Error = Errors::FromHRESULT(Result);
239   Вызывает UE_LOGF(LogOnlineServices, Warning, "[%s]: Failed to register for stat update events stats. Error %ls", __FUNCTION__, *Error.GetLogString())
241 Возвращает Future
```

<a id="sym-538378"></a>

## UE::Online::FStatsXbl::BatchQueryStatsImpl::__anon05cfbd510402::__anon05cfbd510502

Plugins/Online/Microsoft/OnlineServicesXbl/Source/Private/Online/StatsXbl.cpp, строка 174 · function

```
UE::Online::FStatsXbl::BatchQueryStatsImpl::__anon05cfbd510402::__anon05cfbd510502(class FGDKAsyncBlock*)
```

Лямбда AST · строки 174–177

```
173 Захват лямбды — [Promise]
176 Вызывает Promise->EmplaceValue()
```

<a id="sym-538379"></a>

## UE::Online::FStatsXbl::BatchQueryStatsImpl::__anon05cfbd510602

Plugins/Online/Microsoft/OnlineServicesXbl/Source/Private/Online/StatsXbl.cpp, строка 244 · function

```
UE::Online::FStatsXbl::BatchQueryStatsImpl::__anon05cfbd510602(TOnlineAsyncOp<FBatchQueryStats>& Op)
```

Лямбда AST · строки 244–324

```
243 Захват лямбды — [this]
245 Объявляет — const TSharedRef<FGDKAsyncBlock>& AsyncBlock = GetOpDataChecked<TSharedRef<FGDKAsyncBlock>>(Op, UE_XBL_ASYNC_BLOCK_KEY_NAME);
247 Объявляет — uint64 ResultSizeInBytes = 0;
248 Объявляет — HRESULT Result = XblUserStatisticsGetMultipleUserStatisticsResultSize(*AsyncBlock, &ResultSizeInBytes);
249 Если (FAILED(Result))
251   Объявляет — FOnlineError Error = Errors::FromHRESULT(Result);
252   Вызывает UE_LOGF(LogOnlineServices, Warning, "[%s]: Failed get statistics query result size. Error %ls", __FUNCTION__, *Error.GetLogString())
253   Вызывает Op.SetError(MoveTemp(Error))
254   Завершает вызов без значения
256 Объявляет — TArray<uint8> ResultBuffer;
257 Вызывает ResultBuffer.SetNumUninitialized(ResultSizeInBytes)
259 Объявляет — XblUserStatisticsResult* StatisticsResultsArray{};
260 Объявляет — uint64 ResultsCount = 0;
261 Объявляет — uint64 BytesRead = 0;
264 Записывает в Result значение XblUserStatisticsGetMultipleUserStatisticsResult(*AsyncBlock, ResultSizeInBytes, ResultBuffer.GetData(), &StatisticsResultsArray, &ResultsCount, &BytesRead)
265 Если (FAILED(Result))
267   Объявляет — FOnlineError Error = Errors::FromHRESULT(Result);
268   Вызывает UE_LOGF(LogOnlineServices, Warning, "[%s]: Failed get statistics query results. Error %ls", __FUNCTION__, *Error.GetLogString())
269   Вызывает Op.SetError(MoveTemp(Error))
270   Завершает вызов без значения
273 Объявляет — const ANSICHAR* Scid = nullptr;
274 Вызывает XblGetScid(&Scid)
275 Объявляет — TArray<FUserStats> NewStats;
276 Цикл — for (uint64 ResultsIndex = 0; ResultsIndex < ResultsCount; ++ResultsIndex) // Iterate over returned users
278   Объявляет — const XblUserStatisticsResult& StatisticsResultForUser = StatisticsResultsArray[ResultsIndex];
279   Объявляет — FAccountId TargetAccountID = FOnlineAccountIdRegistryXbl::Get().Find(StatisticsResultForUser.xboxUserId);
280   Если (!TargetAccountID.IsValid())
282     Переходит к следующей итерации — continue;
285   Объявляет — FUserStats* TargetUserStats = CachedUsersStats.FindByPredicate([&TargetAccountID](FUserStats& UserStats) { return UserStats.AccountId == TargetAccountID; });
289   Если (!TargetUserStats)
291     Объявляет — int Index = CachedUsersStats.Emplace(TargetAccountID, TMap<FString, FStatValue>{});
292     Записывает в TargetUserStats значение &CachedUsersStats[Index]
295   Объявляет — FUserStats& NewTargetUserStats = NewStats.Emplace_GetRef();
296   Записывает в NewTargetUserStats.AccountId значение TargetAccountID
298   Цикл — for (uint32 i = 0; i < StatisticsResultForUser.serviceConfigStatisticsCount; ++i) //Iterates over titles (we should just get our one)
300     Объявляет — const XblServiceConfigurationStatistic& ServiceConfigStat = StatisticsResultForUser.serviceConfigStatistics[i];
302     Если (strcmp(ServiceConfigStat.serviceConfigurationId, Scid) != 0)
304       Переходит к следующей итерации — continue;
307     Цикл — for (uint32 j = 0; j < ServiceConfigStat.statisticsCount; ++j) //Iterate on stats
309       Объявляет — const XblStatistic& Stat = ServiceConfigStat.statistics[j];
310       Объявляет — FString StatName = UTF8_TO_TCHAR(Stat.statisticName);
311       Объявляет — FStatValue& NewStat = TargetUserStats->Stats.FindOrAdd(StatName);
312       Если (ParseStatValue(NewStat, Stat.value, Stat.statisticType))
314         Вызывает NewTargetUserStats.Stats.Add(StatName, NewStat)
320 Объявляет — FBatchQueryStats::Result OpResult;
321 Записывает в OpResult.UsersStats значение MoveTemp(NewStats)
322 Вызывает Op.SetResult(MoveTemp(OpResult))
323 Завершает вызов без значения
```

<a id="sym-538380"></a>

## UE::Online::FStatsXbl::BatchQueryStatsImpl::__anon05cfbd510602::__anon05cfbd510702

Plugins/Online/Microsoft/OnlineServicesXbl/Source/Private/Online/StatsXbl.cpp, строка 286 · function

```
UE::Online::FStatsXbl::BatchQueryStatsImpl::__anon05cfbd510602::__anon05cfbd510702(FUserStats& UserStats)
```

Лямбда AST · строки 286–288

```
285 Захват лямбды — [&TargetAccountID]
287 Возвращает UserStats.AccountId == TargetAccountID
```

<a id="sym-538381"></a>

## UE::Online::FStatsXbl::BatchQueryStats

Plugins/Online/Microsoft/OnlineServicesXbl/Source/Private/Online/StatsXbl.cpp, строка 329 · function

```
TOnlineAsyncOpHandle<FBatchQueryStats> UE::Online::FStatsXbl::BatchQueryStats(FBatchQueryStats::Params && InParams)
```

AST · строки 329–333

```
331 Объявляет — TOnlineAsyncOpRef<FBatchQueryStats> Op = BatchQueryStatsImpl(MoveTemp(InParams));
332 Возвращает Op->GetHandle()
```

<a id="sym-538382"></a>

## UE::Online::FStatsXbl::UpdateStats

Plugins/Online/Microsoft/OnlineServicesXbl/Source/Private/Online/StatsXbl.cpp, строка 335 · function

```
TOnlineAsyncOpHandle<FUpdateStats> UE::Online::FStatsXbl::UpdateStats(FUpdateStats::Params && Params)
```

AST · строки 335–486

```
337 Объявляет — TOnlineAsyncOpRef<FUpdateStats> Op = GetOp<FUpdateStats>(MoveTemp(Params));
339 Если (!Services.Get<FAuthXbl>()->IsLoggedIn(Op->GetParams().LocalAccountId))
341   Вызывает Op->SetError(Errors::InvalidUser())
342   Возвращает Op->GetHandle()
345 Перебор — for (const FUserStats& UpdateUserStats : Op->GetParams().UpdateUsersStats)
347   Если (Op->GetParams().LocalAccountId != UpdateUserStats.AccountId)
350     Вызывает Op->SetError(Errors::InvalidParams())
351     Возвращает Op->GetHandle()
355 Если (Config.StatMode == EXblStatMode::Mode2017)
357   Вызывает UE_LOGF(LogOnlineServices, Error, "[%s]: Cannot update stats in event driven stats mode. Either reconfigure to Title managed stats or use TriggerEvent interface", __FUNCTION__)
358   Вызывает Op->SetError(Errors::InvalidState())
360 Иначе
362   Вызывает Op->Then([this](TOnlineAsyncOp<FUpdateStats>& InAsyncOp) { TSharedRef<TPromise<void>> Promise = MakeShared<TPromise<void>>(); TFuture<void> Future = Promise->GetFuture(); TSharedRef<TArray<TSharedRef<FGDKAsyncBlock>>> AsyncBlocks = MakeShared<TArray<TSharedRef<FGDKAsyncBlock>>>(); InAsyncOp.Data.Set<TSharedRef<TArray<TSharedRef<FGDKAsyncBlock>>>>(UE_XBL_ASYNC_BLOCK_KEY_NAME, AsyncBlocks); const FUpdateStats::Params& Params = InAsyncOp.GetParams(); for (const FUserStats& UserStats : Params.UpdateUsersStats) { TArray<XblTitleManagedStatistic> StatisticArray; FGDKContextHandle GDKContext = static_cast<FOnlineServicesXbl&>(Services).ContextManager->GetGDKContext(FOnlineAccountIdRegistryXbl::Get().Find(UserStats.AccountId)); uint64 XUID = FOnlineAccountIdRegistryXbl::Get().Find(UserStats.AccountId); if (!GDKContext.IsValid()) { UE_LOGF(LogOnlineServices, Warning, "[%s]: No context for user [%lld], are they local ?", __FUNCTION__, XUID); continue; } TArray<TArray<ANSICHAR>> CharBuffers; for (const TPair<FString, FStatValue>& StatPair : UserStats.Stats) { XblTitleManagedStatistic& CurrentStatistic = StatisticArray.AddZeroed_GetRef(); switch (StatPair.Value.GetType()) { case ESchemaAttributeType::Bool: { CurrentStatistic.statisticType = XblTitleManagedStatType::String; CurrentStatistic.numberValue = 0; TArray<ANSICHAR>& CharBuffer = CharBuffers.AddDefaulted_GetRef(); const auto ConvertedStatName = TStringConversion<FTCHARToUTF8_Convert>(StatPair.Value.GetBoolean() ? TEXT("True") : TEXT("False")); CharBuffer.Append(ConvertedStatName.Get(), FCStringAnsi::Strlen(ConvertedStatName.Get())); CurrentStatistic.stringValue = CharBuffer.GetData(); break; } case ESchemaAttributeType::String: { CurrentStatistic.statisticType = XblTitleManagedStatType::String; CurrentStatistic.numberValue = 0; TArray<ANSICHAR>& CharBuffer = CharBuffers.AddDefaulted_GetRef(); const auto ConvertedStatName = TStringConversion<FTCHARToUTF8_Convert>(*StatPair.Value.GetString()); CharBuffer.Append(ConvertedStatName.Get(), FCStringAnsi::Strlen(ConvertedStatName.Get())); CurrentStatistic.stringValue = CharBuffer.GetData(); break; } case ESchemaAttributeType::Double: { CurrentStatistic.statisticType = XblTitleManagedStatType::Number; CurrentStatistic.numberValue = StatPair.Value.GetDouble(); CurrentStatistic.stringValue = ""; break; } case ESchemaAttributeType::Int64: { CurrentStatistic.statisticType = XblTitleManagedStatType::Number; CurrentStatistic.numberValue = StatPair.Value.GetInt64(); CurrentStatistic.stringValue = ""; break; } default: checkNoEntry(); // Intentional fallthrough } } TSharedRef<FGDKAsyncBlock> AsyncBlock = MakeShared<FGDKAsyncBlock>(nullptr, [AsyncBlocks, Promise](class FGDKAsyncBlock*) { // progress once all tasks have completed bool bAllDone = true; for (TSharedRef<FGDKAsyncBlock>& Block : AsyncBlocks.Get()) { if (Block->GetStatus() == E_PENDING) { bAllDone = false; break; } } Promise->EmplaceValue(); }); AsyncBlocks->Push(AsyncBlock); HRESULT Result = XblTitleManagedStatsUpdateStatsAsync(GDKContext, StatisticArray.GetData(), StatisticArray.Num(), *AsyncBlock); if (FAILED(Result)) { FOnlineError Error = Errors::FromHRESULT(Result); InAsyncOp.SetError(MoveTemp(Error)); Promise->EmplaceValue(); UE_LOGF(LogOnlineServices, Warning, "[%s]: Failed to update stats. Error %ls", __FUNCTION__, *Error.GetLogString()); return Future; } } return Future; }, FOnlineAsyncExecutionPolicy::RunOnThreadPool()) .Then([this](TOnlineAsyncOp<FUpdateStats>& InAsyncOp) { const TSharedRef<TArray<TSharedRef<FGDKAsyncBlock>>>& AsyncBlocks = GetOpDataChecked< TSharedRef<TArray<TSharedRef<FGDKAsyncBlock>>>>(InAsyncOp, UE_XBL_ASYNC_BLOCK_KEY_NAME); int Successes = AsyncBlocks->Num(); FOnlineError Error = Errors::Success(); for (TSharedRef<FGDKAsyncBlock>& Block : AsyncBlocks.Get()) { if (FAILED(Block->GetStatus())) { Error = Errors::FromHRESULT(Block->GetStatus()); Successes--; } } if (Successes != AsyncBlocks->Num()) { InAsyncOp.SetError(MoveTemp(Error)); UE_LOGF(LogOnlineServices, Warning, "[%s]: Stat update failures [%d] of [%d], last error %ls", __FUNCTION__, Successes, AsyncBlocks->Num(), *Error.GetLogString()); } else { InAsyncOp.SetResult({}); } }, FOnlineAsyncExecutionPolicy::RunOnGameThread())
483 Вызывает Op->Enqueue(GetSerialQueue())
485 Возвращает Op->GetHandle()
```

<a id="sym-538383"></a>

## UE::Online::FStatsXbl::UpdateStats::__anon05cfbd510802

Plugins/Online/Microsoft/OnlineServicesXbl/Source/Private/Online/StatsXbl.cpp, строка 363 · function

```
UE::Online::FStatsXbl::UpdateStats::__anon05cfbd510802(TOnlineAsyncOp<FUpdateStats>& InAsyncOp)
```

Лямбда AST · строки 363–456

```
362 Захват лямбды — [this]
364 Объявляет — TSharedRef<TPromise<void>> Promise = MakeShared<TPromise<void>>();
365 Объявляет — TFuture<void> Future = Promise->GetFuture();
367 Объявляет — TSharedRef<TArray<TSharedRef<FGDKAsyncBlock>>> AsyncBlocks = MakeShared<TArray<TSharedRef<FGDKAsyncBlock>>>();
369 Операция — InAsyncOp.Data.Set<TSharedRef<TArray<TSharedRef<FGDKAsyncBlock>>>>(UE_XBL_ASYNC_BLOCK_KEY_NAME, AsyncBlocks)
370 Объявляет — const FUpdateStats::Params& Params = InAsyncOp.GetParams();
371 Перебор — for (const FUserStats& UserStats : Params.UpdateUsersStats)
373   Объявляет — TArray<XblTitleManagedStatistic> StatisticArray;
374   Объявляет — FGDKContextHandle GDKContext = static_cast<FOnlineServicesXbl&>(Services).ContextManager->GetGDKContext(FOnlineAccountIdRegistryXbl::Get().Find(UserStats.AccountId));
375   Объявляет — uint64 XUID = FOnlineAccountIdRegistryXbl::Get().Find(UserStats.AccountId);
376   Если (!GDKContext.IsValid())
378     Вызывает UE_LOGF(LogOnlineServices, Warning, "[%s]: No context for user [%lld], are they local ?", __FUNCTION__, XUID)
379     Переходит к следующей итерации — continue;
381   Объявляет — TArray<TArray<ANSICHAR>> CharBuffers;
382   Перебор — for (const TPair<FString, FStatValue>& StatPair : UserStats.Stats)
384     Объявляет — XblTitleManagedStatistic& CurrentStatistic = StatisticArray.AddZeroed_GetRef();
386     Выбор ветви — switch (StatPair.Value.GetType())
388       Ветка ESchemaAttributeType::Bool
390         Записывает в CurrentStatistic.statisticType значение XblTitleManagedStatType::String
391         Записывает в CurrentStatistic.numberValue значение 0
392         Объявляет — TArray<ANSICHAR>& CharBuffer = CharBuffers.AddDefaulted_GetRef();
393         Объявляет — const auto ConvertedStatName = TStringConversion<FTCHARToUTF8_Convert>(StatPair.Value.GetBoolean() ? TEXT("True") : TEXT("False"));
394         Вызывает CharBuffer.Append(ConvertedStatName.Get(), FCStringAnsi::Strlen(ConvertedStatName.Get()))
395         Записывает в CurrentStatistic.stringValue значение CharBuffer.GetData()
396         Выходит из ближайшего цикла или switch — break;
398       Ветка ESchemaAttributeType::String
400         Записывает в CurrentStatistic.statisticType значение XblTitleManagedStatType::String
401         Записывает в CurrentStatistic.numberValue значение 0
402         Объявляет — TArray<ANSICHAR>& CharBuffer = CharBuffers.AddDefaulted_GetRef();
403         Объявляет — const auto ConvertedStatName = TStringConversion<FTCHARToUTF8_Convert>(*StatPair.Value.GetString());
404         Вызывает CharBuffer.Append(ConvertedStatName.Get(), FCStringAnsi::Strlen(ConvertedStatName.Get()))
405         Записывает в CurrentStatistic.stringValue значение CharBuffer.GetData()
406         Выходит из ближайшего цикла или switch — break;
409       Ветка ESchemaAttributeType::Double
411         Записывает в CurrentStatistic.statisticType значение XblTitleManagedStatType::Number
412         Записывает в CurrentStatistic.numberValue значение StatPair.Value.GetDouble()
413         Записывает в CurrentStatistic.stringValue значение ""
414         Выходит из ближайшего цикла или switch — break;
416       Ветка ESchemaAttributeType::Int64
418         Записывает в CurrentStatistic.statisticType значение XblTitleManagedStatType::Number
419         Записывает в CurrentStatistic.numberValue значение StatPair.Value.GetInt64()
420         Записывает в CurrentStatistic.stringValue значение ""
421         Выходит из ближайшего цикла или switch — break;
423       Ветка default
423         Вызывает checkNoEntry()
427   Объявляет — TSharedRef<FGDKAsyncBlock> AsyncBlock = MakeShared<FGDKAsyncBlock>(nullptr, [AsyncBlocks, Promise](class FGDKAsyncBlock*) { // progress once all tasks have completed bool bAllDone = true; for (TSharedRef<FGDKAsyncBlock>& Block : AsyncBlocks.Get()) { if (Block->GetStatus() == E_PENDING) { bAllDone = false; break; } } Promise->EmplaceValue(); });
441   Вызывает AsyncBlocks->Push(AsyncBlock)
442   Объявляет — HRESULT Result = XblTitleManagedStatsUpdateStatsAsync(GDKContext, StatisticArray.GetData(), StatisticArray.Num(), *AsyncBlock);
444   Если (FAILED(Result))
446     Объявляет — FOnlineError Error = Errors::FromHRESULT(Result);
447     Вызывает InAsyncOp.SetError(MoveTemp(Error))
448     Вызывает Promise->EmplaceValue()
449     Вызывает UE_LOGF(LogOnlineServices, Warning, "[%s]: Failed to update stats. Error %ls", __FUNCTION__, *Error.GetLogString())
450     Возвращает Future
454 Возвращает Future
```

<a id="sym-538384"></a>

## UE::Online::FStatsXbl::UpdateStats::__anon05cfbd510802::__anon05cfbd510902

Plugins/Online/Microsoft/OnlineServicesXbl/Source/Private/Online/StatsXbl.cpp, строка 428 · function

```
UE::Online::FStatsXbl::UpdateStats::__anon05cfbd510802::__anon05cfbd510902(class FGDKAsyncBlock*)
```

Лямбда AST · строки 428–440

```
427 Захват лямбды — [AsyncBlocks, Promise]
430 Объявляет — bool bAllDone = true;
431 Перебор — for (TSharedRef<FGDKAsyncBlock>& Block : AsyncBlocks.Get())
433   Если (Block->GetStatus() == E_PENDING)
435     Записывает в bAllDone значение false
436     Выходит из ближайшего цикла или switch — break;
439 Вызывает Promise->EmplaceValue()
```

<a id="sym-538385"></a>

## UE::Online::FStatsXbl::UpdateStats::__anon05cfbd510a02

Plugins/Online/Microsoft/OnlineServicesXbl/Source/Private/Online/StatsXbl.cpp, строка 458 · function

```
UE::Online::FStatsXbl::UpdateStats::__anon05cfbd510a02(TOnlineAsyncOp<FUpdateStats>& InAsyncOp)
```

Лямбда AST · строки 458–480

```
457 Захват лямбды — [this]
459 Объявляет — const TSharedRef<TArray<TSharedRef<FGDKAsyncBlock>>>& AsyncBlocks = GetOpDataChecked< TSharedRef<TArray<TSharedRef<FGDKAsyncBlock>>>>(InAsyncOp, UE_XBL_ASYNC_BLOCK_KEY_NAME);
460 Объявляет — int Successes = AsyncBlocks->Num();
461 Объявляет — FOnlineError Error = Errors::Success();
462 Перебор — for (TSharedRef<FGDKAsyncBlock>& Block : AsyncBlocks.Get())
464   Если (FAILED(Block->GetStatus()))
466     Записывает в Error значение Errors::FromHRESULT(Block->GetStatus())
467     Операция — Successes--
470 Если (Successes != AsyncBlocks->Num())
472   Вызывает InAsyncOp.SetError(MoveTemp(Error))
473   Вызывает UE_LOGF(LogOnlineServices, Warning, "[%s]: Stat update failures [%d] of [%d], last error %ls", __FUNCTION__, Successes, AsyncBlocks->Num(), *Error.GetLogString())
475 Иначе
477   Вызывает InAsyncOp.SetResult({})
```

<a id="sym-538386"></a>

## UE::Online::FTitleFileXbl::FTitleFileXbl

Plugins/Online/Microsoft/OnlineServicesXbl/Source/Private/Online/TitleFileXbl.cpp, строка 17 · function

```
UE::Online::FTitleFileXbl::FTitleFileXbl(FOnlineServicesXbl & InServices)
```

AST · строки 17–20

```
18 Инициализирует — : Super(InServices)
19 Пустое тело функции.
```

<a id="sym-538387"></a>

## UE::Online::FTitleFileXbl::GetEnumeratedFiles

Plugins/Online/Microsoft/OnlineServicesXbl/Source/Private/Online/TitleFileXbl.cpp, строка 22 · function

```
TOnlineResult<FTitleFileGetEnumeratedFiles> UE::Online::FTitleFileXbl::GetEnumeratedFiles(FTitleFileGetEnumeratedFiles::Params && Params)
```

AST · строки 22–39

```
24 Если (!Services.Get<FAuthXbl>()->IsLoggedIn(Params.LocalAccountId))
26   Возвращает TOnlineResult<FTitleFileGetEnumeratedFiles>(Errors::InvalidUser())
29 Объявляет — TArray<FString> Filenames;
31 Если (EnumeratedFiles.IsSet())
33   Перебор — for (const XblTitleStorageBlobMetadata& FileData : EnumeratedFiles.GetValue())
35     Вызывает Filenames.Emplace(FileData.blobPath)
38 Возвращает TOnlineResult<FTitleFileGetEnumeratedFiles>({ MoveTemp(Filenames) })
```

<a id="sym-538388"></a>

## UE::Online::FTitleFileXbl::EnumerateFiles

Plugins/Online/Microsoft/OnlineServicesXbl/Source/Private/Online/TitleFileXbl.cpp, строка 41 · function

```
TOnlineAsyncOpHandle<FTitleFileEnumerateFiles> UE::Online::FTitleFileXbl::EnumerateFiles(FTitleFileEnumerateFiles::Params && InParams)
```

AST · строки 41–237

```
43 Объявляет — TOnlineAsyncOpRef<FTitleFileEnumerateFiles> Op = GetJoinableOp<FTitleFileEnumerateFiles>(MoveTemp(InParams));
44 Если (!Op->IsReady())
46   Вызывает Op->Then([this](TOnlineAsyncOp<FTitleFileEnumerateFiles>& Op) { const FTitleFileEnumerateFiles::Params& Params = Op.GetParams(); TSharedRef<TPromise<void>> Promise = MakeShared<TPromise<void>>(); TFuture<void> Future = Promise->GetFuture(); if (!Services.Get<FAuthXbl>()->IsLoggedIn(Params.LocalAccountId)) { Op.SetError(Errors::InvalidUser()); return Future; } uint64 XUID = FOnlineAccountIdRegistryXbl::Get().Find(Params.LocalAccountId); if (XUID == 0) { Op.SetError(Errors::InvalidUser()); return Future; } FGDKContextHandle GDKContext = static_cast<FOnlineServicesXbl&>(Services).ContextManager->GetGDKContext(XUID); if (!GDKContext.IsValid()) { Op.SetError(Errors::InvalidUser()); return Future; } TSharedRef<FGDKAsyncBlock> AsyncBlock = MakeShared<FGDKAsyncBlock>(nullptr, [Promise](class FGDKAsyncBlock*) { Promise->EmplaceValue(); }); Op.Data.Set<TSharedRef<FGDKAsyncBlock>>(UE_XBL_ASYNC_BLOCK_KEY_NAME, AsyncBlock); const ANSICHAR* Scid = nullptr; XblGetScid(&Scid); HRESULT Result = XblTitleStorageGetBlobMetadataAsync(GDKContext, Scid, XblTitleStorageType::GlobalStorage, /*path*/"", XUID, /*skipItems*/0, /*maxItems 0 = no limt*/0, *AsyncBlock); if (FAILED(Result)) { FOnlineError Error = Errors::FromHRESULT(Result); Op.SetError(MoveTemp(Error)); UE_LOGF(LogOnlineServices, Warning, "[%s]: Failed to query title files. Error %ls", __FUNCTION__, *Error.GetLogString()); return Future; } return Future; }) .Then([this](TOnlineAsyncOp<FTitleFileEnumerateFiles>& Op) { const FTitleFileEnumerateFiles::Params& Params = Op.GetParams(); const TSharedRef<FGDKAsyncBlock>& AsyncBlock = GetOpDataChecked<TSharedRef<FGDKAsyncBlock>>(Op, UE_XBL_ASYNC_BLOCK_KEY_NAME); XblTitleStorageBlobMetadataResultHandle DataResultHandle; HRESULT Result = XblTitleStorageGetBlobMetadataResult(*AsyncBlock, &DataResultHandle); if (FAILED(Result)) { if (DataResultHandle) { XblTitleStorageBlobMetadataResultCloseHandle(DataResultHandle); } FOnlineError Error = Errors::FromHRESULT(Result); Op.SetError(MoveTemp(Error)); UE_LOGF(LogOnlineServices, Warning, "[%s]: Failed to query title files. Error %ls", __FUNCTION__, *Error.GetLogString()); return; } const XblTitleStorageBlobMetadata* MetaData; size_t FilesNum; Result = XblTitleStorageBlobMetadataResultGetItems(DataResultHandle, &MetaData, &FilesNum); if (FAILED(Result)) { if (DataResultHandle) { XblTitleStorageBlobMetadataResultCloseHandle(DataResultHandle); } FOnlineError Error = Errors::FromHRESULT(Result); Op.SetError(MoveTemp(Error)); UE_LOGF(LogOnlineServices, Warning, "[%s]: Failed to enumerate title files. Error %ls", __FUNCTION__, *Error.GetLogString()); return; } TSharedRef<TArray<XblTitleStorageBlobMetadata>> Files = MakeShared<TArray<XblTitleStorageBlobMetadata>>(); Op.Data.Set<TSharedRef<TArray<XblTitleStorageBlobMetadata>>>(UE_XBL_FILES_ID_KEY_NAME, Files); for (int32 Index = 0; Index < FilesNum; ++Index) { (*Files).Add(MetaData[Index]); } Op.Data.Set<XblTitleStorageBlobMetadataResultHandle>(UE_XBL_FILES_HANDLE_KEY_NAME, DataResultHandle); }) .Then([this](TOnlineAsyncOp<FTitleFileEnumerateFiles>& Op) mutable { XblTitleStorageBlobMetadataResultHandle DataResultHandle = GetOpDataChecked<XblTitleStorageBlobMetadataResultHandle>(Op, UE_XBL_FILES_HANDLE_KEY_NAME); TSharedRef<TPromise<TContinuationResult<void>>> Promise = MakeShared<TPromise<TContinuationResult<void>>>(); TFuture<TContinuationResult<void>> Future = Promise->GetFuture(); TSharedRef<FGDKAsyncBlock> AsyncBlock = MakeShared<FGDKAsyncBlock>(nullptr, [Promise, WeakOperation = TWeakPtr<TOnlineAsyncOp<FTitleFileEnumerateFiles>>(Op.AsShared())](class FGDKAsyncBlock* Block) mutable { TSharedPtr<TOnlineAsyncOp<FTitleFileEnumerateFiles>> Op = WeakOperation.Pin(); if (Op) { XblTitleStorageBlobMetadataResultHandle DataResultHandle = GetOpDataChecked<XblTitleStorageBlobMetadataResultHandle>(*Op, UE_XBL_FILES_HANDLE_KEY_NAME); HRESULT Result = XblTitleStorageBlobMetadataResultGetNextResult(*Block, &DataResultHandle); if (Result != S_OK) { if (DataResultHandle) { XblTitleStorageBlobMetadataResultCloseHandle(DataResultHandle); } FOnlineError Error = Errors::FromHRESULT(Result); UE_LOGF(LogOnlineServices, Warning, "[%s]: Failed get title file query result. Error %ls", __FUNCTION__, *Error.GetLogString()); Op->SetError(MoveTemp(Error)); return; } const XblTitleStorageBlobMetadata* MetaData; size_t FilesNum; Result = XblTitleStorageBlobMetadataResultGetItems(DataResultHandle, &MetaData, &FilesNum); if (FAILED(Result)) { if (DataResultHandle) { XblTitleStorageBlobMetadataResultCloseHandle(DataResultHandle); } FOnlineError Error = Errors::FromHRESULT(Result); Op->SetError(MoveTemp(Error)); UE_LOGF(LogOnlineServices, Warning, "[%s]: Failed to enumerate title files. Error %ls", __FUNCTION__, *Error.GetLogString()); return; } const TSharedRef<TArray<XblTitleStorageBlobMetadata>>& Files = GetOpDataChecked<TSharedRef<TArray<XblTitleStorageBlobMetadata>>>(*Op, UE_XBL_FILES_ID_KEY_NAME); for (size_t Index = 0; Index < FilesNum; ++Index) { (*Files).Add(MetaData[Index]); } Op->Data.Set<XblTitleStorageBlobMetadataResultHandle>(UE_XBL_FILES_HANDLE_KEY_NAME, DataResultHandle); } Promise->EmplaceValue(TContinuationResult<void>::Repeat()); }); // Capture async block on operation. Op.Data.Set<TSharedRef<FGDKAsyncBlock>>(UE_XBL_ASYNC_BLOCK_KEY_NAME, AsyncBlock); if (DataResultHandle == nullptr) { Op.SetError(Errors::InvalidState()); return Future; } bool bHasMore = false; HRESULT Result = XblTitleStorageBlobMetadataResultHasNext(DataResultHandle, &bHasMore); if (FAILED(Result)) { if (DataResultHandle) { XblTitleStorageBlobMetadataResultCloseHandle(DataResultHandle); } FOnlineError Error = Errors::FromHRESULT(Result); UE_LOGF(LogOnlineServices, Warning, "[%s]: Failed query title file pages. Error %ls", __FUNCTION__, *Error.GetLogString()); Op.SetError(MoveTemp(Error)); return Future; } if (!bHasMore) { XblTitleStorageBlobMetadataResultCloseHandle(DataResultHandle); Promise->EmplaceValue(TContinuationResult<void>::Complete()); return Future; } Result = XblTitleStorageBlobMetadataResultGetNextAsync(DataResultHandle,0,*AsyncBlock); if (FAILED(Result)) { if (DataResultHandle) { XblTitleStorageBlobMetadataResultCloseHandle(DataResultHandle); } FOnlineError Error = Errors::FromHRESULT(Result); UE_LOGF(LogOnlineServices, Warning, "[%s]: Failed query title file page. Error %ls", __FUNCTION__, *Error.GetLogString()); Op.SetError(MoveTemp(Error)); return Future; } Op.Data.Set<XblTitleStorageBlobMetadataResultHandle>(UE_XBL_FILES_HANDLE_KEY_NAME, DataResultHandle); return Future; }, FOnlineAsyncExecutionPolicy::RunOnThreadPool()) .Then([this](TOnlineAsyncOp<FTitleFileEnumerateFiles>& Op) { EnumeratedFiles = *GetOpDataChecked<TSharedRef<TArray<XblTitleStorageBlobMetadata>>>(Op, UE_XBL_FILES_ID_KEY_NAME); Op.SetResult({}); }) .Enqueue(GetSerialQueue())
236 Возвращает Op->GetHandle()
```

<a id="sym-538389"></a>

## UE::Online::FTitleFileXbl::EnumerateFiles::__anon0b13f8040102

Plugins/Online/Microsoft/OnlineServicesXbl/Source/Private/Online/TitleFileXbl.cpp, строка 47 · function

```
UE::Online::FTitleFileXbl::EnumerateFiles::__anon0b13f8040102(TOnlineAsyncOp<FTitleFileEnumerateFiles>& Op)
```

Лямбда AST · строки 47–91

```
46 Захват лямбды — [this]
48 Объявляет — const FTitleFileEnumerateFiles::Params& Params = Op.GetParams();
49 Объявляет — TSharedRef<TPromise<void>> Promise = MakeShared<TPromise<void>>();
50 Объявляет — TFuture<void> Future = Promise->GetFuture();
52 Если (!Services.Get<FAuthXbl>()->IsLoggedIn(Params.LocalAccountId))
54   Вызывает Op.SetError(Errors::InvalidUser())
55   Возвращает Future
58 Объявляет — uint64 XUID = FOnlineAccountIdRegistryXbl::Get().Find(Params.LocalAccountId);
59 Если (XUID == 0)
61   Вызывает Op.SetError(Errors::InvalidUser())
62   Возвращает Future
64 Объявляет — FGDKContextHandle GDKContext = static_cast<FOnlineServicesXbl&>(Services).ContextManager->GetGDKContext(XUID);
65 Если (!GDKContext.IsValid())
67   Вызывает Op.SetError(Errors::InvalidUser())
68   Возвращает Future
71 Объявляет — TSharedRef<FGDKAsyncBlock> AsyncBlock = MakeShared<FGDKAsyncBlock>(nullptr, [Promise](class FGDKAsyncBlock*) { Promise->EmplaceValue(); });
75 Вызывает Op.Data.Set<TSharedRef<FGDKAsyncBlock>>(UE_XBL_ASYNC_BLOCK_KEY_NAME, AsyncBlock)
77 Объявляет — const ANSICHAR* Scid = nullptr;
78 Вызывает XblGetScid(&Scid)
80 Объявляет — HRESULT Result = XblTitleStorageGetBlobMetadataAsync(GDKContext, Scid, XblTitleStorageType::GlobalStorage, /*path*/"", XUID, /*skipItems*/0, /*maxItems 0 = no limt*/0, *AsyncBlock);
82 Если (FAILED(Result))
84   Объявляет — FOnlineError Error = Errors::FromHRESULT(Result);
85   Вызывает Op.SetError(MoveTemp(Error))
86   Вызывает UE_LOGF(LogOnlineServices, Warning, "[%s]: Failed to query title files. Error %ls", __FUNCTION__, *Error.GetLogString())
87   Возвращает Future
90 Возвращает Future
```

<a id="sym-538390"></a>

## UE::Online::FTitleFileXbl::EnumerateFiles::__anon0b13f8040102::__anon0b13f8040202

Plugins/Online/Microsoft/OnlineServicesXbl/Source/Private/Online/TitleFileXbl.cpp, строка 72 · function

```
UE::Online::FTitleFileXbl::EnumerateFiles::__anon0b13f8040102::__anon0b13f8040202(class FGDKAsyncBlock*)
```

Лямбда AST · строки 72–74

```
71 Захват лямбды — [Promise]
73 Вызывает Promise->EmplaceValue()
```

<a id="sym-538391"></a>

## UE::Online::FTitleFileXbl::EnumerateFiles::__anon0b13f8040302

Plugins/Online/Microsoft/OnlineServicesXbl/Source/Private/Online/TitleFileXbl.cpp, строка 93 · function

```
UE::Online::FTitleFileXbl::EnumerateFiles::__anon0b13f8040302(TOnlineAsyncOp<FTitleFileEnumerateFiles>& Op)
```

Лямбда AST · строки 93–134

```
92 Захват лямбды — [this]
94 Объявляет — const FTitleFileEnumerateFiles::Params& Params = Op.GetParams();
95 Объявляет — const TSharedRef<FGDKAsyncBlock>& AsyncBlock = GetOpDataChecked<TSharedRef<FGDKAsyncBlock>>(Op, UE_XBL_ASYNC_BLOCK_KEY_NAME);
96 Объявляет — XblTitleStorageBlobMetadataResultHandle DataResultHandle;
97 Объявляет — HRESULT Result = XblTitleStorageGetBlobMetadataResult(*AsyncBlock, &DataResultHandle);
98 Если (FAILED(Result))
100   Если (DataResultHandle)
102     Вызывает XblTitleStorageBlobMetadataResultCloseHandle(DataResultHandle)
104   Объявляет — FOnlineError Error = Errors::FromHRESULT(Result);
105   Вызывает Op.SetError(MoveTemp(Error))
106   Вызывает UE_LOGF(LogOnlineServices, Warning, "[%s]: Failed to query title files. Error %ls", __FUNCTION__, *Error.GetLogString())
107   Завершает вызов без значения
110 Объявляет — const XblTitleStorageBlobMetadata* MetaData;
111 Объявляет — size_t FilesNum;
112 Записывает в Result значение XblTitleStorageBlobMetadataResultGetItems(DataResultHandle, &MetaData, &FilesNum)
113 Если (FAILED(Result))
115   Если (DataResultHandle)
117     Вызывает XblTitleStorageBlobMetadataResultCloseHandle(DataResultHandle)
119   Объявляет — FOnlineError Error = Errors::FromHRESULT(Result);
120   Вызывает Op.SetError(MoveTemp(Error))
121   Вызывает UE_LOGF(LogOnlineServices, Warning, "[%s]: Failed to enumerate title files. Error %ls", __FUNCTION__, *Error.GetLogString())
122   Завершает вызов без значения
125 Объявляет — TSharedRef<TArray<XblTitleStorageBlobMetadata>> Files = MakeShared<TArray<XblTitleStorageBlobMetadata>>();
126 Операция — Op.Data.Set<TSharedRef<TArray<XblTitleStorageBlobMetadata>>>(UE_XBL_FILES_ID_KEY_NAME, Files)
128 Цикл — for (int32 Index = 0; Index < FilesNum; ++Index)
130   Вызывает (*Files).Add(MetaData[Index])
133 Вызывает Op.Data.Set<XblTitleStorageBlobMetadataResultHandle>(UE_XBL_FILES_HANDLE_KEY_NAME, DataResultHandle)
```

<a id="sym-538392"></a>

## UE::Online::FTitleFileXbl::EnumerateFiles::__anon0b13f8040402

Plugins/Online/Microsoft/OnlineServicesXbl/Source/Private/Online/TitleFileXbl.cpp, строка 136 · function

```
UE::Online::FTitleFileXbl::EnumerateFiles::__anon0b13f8040402(TOnlineAsyncOp<FTitleFileEnumerateFiles>& Op)
```

Лямбда AST · строки 136–228

```
135 Захват лямбды — [this]
137 Объявляет — XblTitleStorageBlobMetadataResultHandle DataResultHandle = GetOpDataChecked<XblTitleStorageBlobMetadataResultHandle>(Op, UE_XBL_FILES_HANDLE_KEY_NAME);
138 Объявляет — TSharedRef<TPromise<TContinuationResult<void>>> Promise = MakeShared<TPromise<TContinuationResult<void>>>();
139 Объявляет — TFuture<TContinuationResult<void>> Future = Promise->GetFuture();
140 Объявляет — TSharedRef<FGDKAsyncBlock> AsyncBlock = MakeShared<FGDKAsyncBlock>(nullptr, [Promise, WeakOperation = TWeakPtr<TOnlineAsyncOp<FTitleFileEnumerateFiles>>(Op.AsShared())](class FGDKAsyncBlock* Block) mutable { TSharedPtr<TOnlineAsyncOp<FTitleFileEnumerateFiles>> Op = WeakOperation.Pin(); if (Op) { XblTitleStorageBlobMetadataResultHandle DataResultHandle = GetOpDataChecked<XblTitleStorageBlobMetadataResultHandle>(*Op, UE_XBL_FILES_HANDLE_KEY_NAME); HRESULT Result = XblTitleStorageBlobMetadataResultGetNextResult(*Block, &DataResultHandle); if (Result != S_OK) { if (DataResultHandle) { XblTitleStorageBlobMetadataResultCloseHandle(DataResultHandle); } FOnlineError Error = Errors::FromHRESULT(Result); UE_LOGF(LogOnlineServices, Warning, "[%s]: Failed get title file query result. Error %ls", __FUNCTION__, *Error.GetLogString()); Op->SetError(MoveTemp(Error)); return; } const XblTitleStorageBlobMetadata* MetaData; size_t FilesNum; Result = XblTitleStorageBlobMetadataResultGetItems(DataResultHandle, &MetaData, &FilesNum); if (FAILED(Result)) { if (DataResultHandle) { XblTitleStorageBlobMetadataResultCloseHandle(DataResultHandle); } FOnlineError Error = Errors::FromHRESULT(Result); Op->SetError(MoveTemp(Error)); UE_LOGF(LogOnlineServices, Warning, "[%s]: Failed to enumerate title files. Error %ls", __FUNCTION__, *Error.GetLogString()); return; } const TSharedRef<TArray<XblTitleStorageBlobMetadata>>& Files = GetOpDataChecked<TSharedRef<TArray<XblTitleStorageBlobMetadata>>>(*Op, UE_XBL_FILES_ID_KEY_NAME); for (size_t Index = 0; Index < FilesNum; ++Index) { (*Files).Add(MetaData[Index]); } Op->Data.Set<XblTitleStorageBlobMetadataResultHandle>(UE_XBL_FILES_HANDLE_KEY_NAME, DataResultHandle); } Promise->EmplaceValue(TContinuationResult<void>::Repeat()); });
186 Вызывает Op.Data.Set<TSharedRef<FGDKAsyncBlock>>(UE_XBL_ASYNC_BLOCK_KEY_NAME, AsyncBlock)
188 Если (DataResultHandle == nullptr)
190   Вызывает Op.SetError(Errors::InvalidState())
191   Возвращает Future
193 Объявляет — bool bHasMore = false;
194 Объявляет — HRESULT Result = XblTitleStorageBlobMetadataResultHasNext(DataResultHandle, &bHasMore);
195 Если (FAILED(Result))
197   Если (DataResultHandle)
199     Вызывает XblTitleStorageBlobMetadataResultCloseHandle(DataResultHandle)
201   Объявляет — FOnlineError Error = Errors::FromHRESULT(Result);
202   Вызывает UE_LOGF(LogOnlineServices, Warning, "[%s]: Failed query title file pages. Error %ls", __FUNCTION__, *Error.GetLogString())
203   Вызывает Op.SetError(MoveTemp(Error))
204   Возвращает Future
206 Если (!bHasMore)
208   Вызывает XblTitleStorageBlobMetadataResultCloseHandle(DataResultHandle)
209   Вызывает Promise->EmplaceValue(TContinuationResult<void>::Complete())
210   Возвращает Future
213 Записывает в Result значение XblTitleStorageBlobMetadataResultGetNextAsync(DataResultHandle,0,*AsyncBlock)
214 Если (FAILED(Result))
216   Если (DataResultHandle)
218     Вызывает XblTitleStorageBlobMetadataResultCloseHandle(DataResultHandle)
220   Объявляет — FOnlineError Error = Errors::FromHRESULT(Result);
221   Вызывает UE_LOGF(LogOnlineServices, Warning, "[%s]: Failed query title file page. Error %ls", __FUNCTION__, *Error.GetLogString())
222   Вызывает Op.SetError(MoveTemp(Error))
223   Возвращает Future
225 Вызывает Op.Data.Set<XblTitleStorageBlobMetadataResultHandle>(UE_XBL_FILES_HANDLE_KEY_NAME, DataResultHandle)
226 Возвращает Future
```

<a id="sym-538393"></a>

## UE::Online::FTitleFileXbl::EnumerateFiles::__anon0b13f8040402::__anon0b13f8040502

Plugins/Online/Microsoft/OnlineServicesXbl/Source/Private/Online/TitleFileXbl.cpp, строка 141 · function

```
UE::Online::FTitleFileXbl::EnumerateFiles::__anon0b13f8040402::__anon0b13f8040502(class FGDKAsyncBlock* Block)
```

Лямбда AST · строки 141–184

```
140 Захват лямбды — [Promise, WeakOperation = TWeakPtr<TOnlineAsyncOp<FTitleFileEnumerateFiles>>(Op.AsShared())]
142 Объявляет — TSharedPtr<TOnlineAsyncOp<FTitleFileEnumerateFiles>> Op = WeakOperation.Pin();
143 Если (Op)
145   Объявляет — XblTitleStorageBlobMetadataResultHandle DataResultHandle = GetOpDataChecked<XblTitleStorageBlobMetadataResultHandle>(*Op, UE_XBL_FILES_HANDLE_KEY_NAME);
147   Объявляет — HRESULT Result = XblTitleStorageBlobMetadataResultGetNextResult(*Block, &DataResultHandle);
148   Если (Result != S_OK)
150     Если (DataResultHandle)
152       Вызывает XblTitleStorageBlobMetadataResultCloseHandle(DataResultHandle)
154     Объявляет — FOnlineError Error = Errors::FromHRESULT(Result);
155     Вызывает UE_LOGF(LogOnlineServices, Warning, "[%s]: Failed get title file query result. Error %ls", __FUNCTION__, *Error.GetLogString())
156     Вызывает Op->SetError(MoveTemp(Error))
157     Завершает вызов без значения
160   Объявляет — const XblTitleStorageBlobMetadata* MetaData;
161   Объявляет — size_t FilesNum;
162   Записывает в Result значение XblTitleStorageBlobMetadataResultGetItems(DataResultHandle, &MetaData, &FilesNum)
163   Если (FAILED(Result))
165     Если (DataResultHandle)
167       Вызывает XblTitleStorageBlobMetadataResultCloseHandle(DataResultHandle)
169     Объявляет — FOnlineError Error = Errors::FromHRESULT(Result);
170     Вызывает Op->SetError(MoveTemp(Error))
171     Вызывает UE_LOGF(LogOnlineServices, Warning, "[%s]: Failed to enumerate title files. Error %ls", __FUNCTION__, *Error.GetLogString())
172     Завершает вызов без значения
175   Объявляет — const TSharedRef<TArray<XblTitleStorageBlobMetadata>>& Files = GetOpDataChecked<TSharedRef<TArray<XblTitleStorageBlobMetadata>>>(*Op, UE_XBL_FILES_ID_KEY_NAME);
177   Цикл — for (size_t Index = 0; Index < FilesNum; ++Index)
179     Вызывает (*Files).Add(MetaData[Index])
181   Вызывает Op->Data.Set<XblTitleStorageBlobMetadataResultHandle>(UE_XBL_FILES_HANDLE_KEY_NAME, DataResultHandle)
183 Вызывает Promise->EmplaceValue(TContinuationResult<void>::Repeat())
```

<a id="sym-538394"></a>

## UE::Online::FTitleFileXbl::EnumerateFiles::__anon0b13f8040602

Plugins/Online/Microsoft/OnlineServicesXbl/Source/Private/Online/TitleFileXbl.cpp, строка 230 · function

```
UE::Online::FTitleFileXbl::EnumerateFiles::__anon0b13f8040602(TOnlineAsyncOp<FTitleFileEnumerateFiles>& Op)
```

Лямбда AST · строки 230–233

```
229 Захват лямбды — [this]
231 Записывает в EnumeratedFiles значение *GetOpDataChecked<TSharedRef<TArray<XblTitleStorageBlobMetadata>>>(Op, UE_XBL_FILES_ID_KEY_NAME)
232 Вызывает Op.SetResult({})
```

<a id="sym-538395"></a>

## UE::Online::FTitleFileXbl::ReadFile

Plugins/Online/Microsoft/OnlineServicesXbl/Source/Private/Online/TitleFileXbl.cpp, строка 239 · function

```
TOnlineAsyncOpHandle<FTitleFileReadFile> UE::Online::FTitleFileXbl::ReadFile(FTitleFileReadFile::Params && InParams)
```

AST · строки 239–350

```
241 Объявляет — TOnlineAsyncOpRef<FTitleFileReadFile> Op = GetJoinableOp<FTitleFileReadFile>(MoveTemp(InParams));
242 Если (!Op->IsReady())
244   Объявляет — const FTitleFileReadFile::Params& Params = Op->GetParams();
245   Если (Params.Filename.IsEmpty())
247     Вызывает Op->SetError(Errors::InvalidParams())
248     Возвращает Op->GetHandle()
250   Вызывает Op->Then([this](TOnlineAsyncOp<FTitleFileReadFile>& Op) { const FTitleFileReadFile::Params& Params = Op.GetParams(); if (!Services.Get<FAuthXbl>()->IsLoggedIn(Params.LocalAccountId)) { Op.SetError(Errors::InvalidUser()); } }) .Then([this](TOnlineAsyncOp<FTitleFileReadFile>& Op) { const FTitleFileReadFile::Params& Params = Op.GetParams(); TSharedRef<TPromise<void>> Promise = MakeShared<TPromise<void>>(); TFuture<void> Future = Promise->GetFuture(); TSharedRef<FGDKAsyncBlock> AsyncBlock = MakeShared<FGDKAsyncBlock>(nullptr, [Promise](class FGDKAsyncBlock*) { Promise->EmplaceValue(); }); // Capture async block on operation. Op.Data.Set<TSharedRef<FGDKAsyncBlock>>(UE_XBL_ASYNC_BLOCK_KEY_NAME, AsyncBlock); uint64 XUID = FOnlineAccountIdRegistryXbl::Get().Find(Params.LocalAccountId); if (XUID == 0) { Op.SetError(Errors::InvalidUser()); Promise->EmplaceValue(); return Future; } FGDKContextHandle GDKContext = static_cast<FOnlineServicesXbl&>(Services).ContextManager->GetGDKContext(XUID); if (!GDKContext.IsValid()) { Op.SetError(Errors::InvalidUser()); Promise->EmplaceValue(); return Future; } XblTitleStorageBlobMetadata* TargetMetaData = nullptr; if (EnumeratedFiles.IsSet()) { for (XblTitleStorageBlobMetadata& FileData : EnumeratedFiles.GetValue()) { if(Params.Filename == FileData.blobPath) { TargetMetaData = &FileData; break; } } } else { // call enumerate first. Op.SetError(Errors::InvalidState()); Promise->EmplaceValue(); return Future; } if(TargetMetaData == nullptr) { Op.SetError(Errors::InvalidParams()); Promise->EmplaceValue(); return Future; } TSharedRef<TArray<uint8>> FileBuffer = MakeShared<TArray<uint8>>(); Op.Data.Set<TSharedRef<TArray<uint8>>>(UE_XBL_FILES_BUFFER_KEY_NAME, FileBuffer); FileBuffer->AddUninitialized(TargetMetaData->length); HRESULT Result = XblTitleStorageDownloadBlobAsync(GDKContext, *TargetMetaData, FileBuffer->GetData(), TargetMetaData->length, XblTitleStorageETagMatchCondition::NotUsed, nullptr, 0, *AsyncBlock); if (FAILED(Result)) { FOnlineError Error = Errors::FromHRESULT(Result); UE_LOGF(LogOnlineServices, Warning, "[%s]: Failed download file. Error %ls", __FUNCTION__, *Error.GetLogString()); Op.SetError(MoveTemp(Error)); Promise->EmplaceValue(); return Future; } return Future; }) .Then([this](TOnlineAsyncOp<FTitleFileReadFile>& Op) { const TSharedRef<FGDKAsyncBlock>& AsyncBlock = GetOpDataChecked<TSharedRef<FGDKAsyncBlock>>(Op, UE_XBL_ASYNC_BLOCK_KEY_NAME); if(FAILED(AsyncBlock->GetStatus())) { FOnlineError Error = Errors::FromHRESULT(AsyncBlock->GetStatus()); UE_LOGF(LogOnlineServices, Warning, "[%s]: Failed download file. Error %ls", __FUNCTION__, *Error.GetLogString()); Op.SetError(MoveTemp(Error)); } FTitleFileContentsRef FileContents = GetOpDataChecked<TSharedRef<TArray<uint8>>>(Op, UE_XBL_FILES_BUFFER_KEY_NAME); Op.SetResult({ MoveTemp(FileContents) }); }) .Enqueue(GetSerialQueue())
349 Возвращает Op->GetHandle()
```

<a id="sym-538396"></a>

## UE::Online::FTitleFileXbl::ReadFile::__anon0b13f8040702

Plugins/Online/Microsoft/OnlineServicesXbl/Source/Private/Online/TitleFileXbl.cpp, строка 251 · function

```
UE::Online::FTitleFileXbl::ReadFile::__anon0b13f8040702(TOnlineAsyncOp<FTitleFileReadFile>& Op)
```

Лямбда AST · строки 251–258

```
250 Захват лямбды — [this]
252 Объявляет — const FTitleFileReadFile::Params& Params = Op.GetParams();
254 Если (!Services.Get<FAuthXbl>()->IsLoggedIn(Params.LocalAccountId))
256   Вызывает Op.SetError(Errors::InvalidUser())
```

<a id="sym-538397"></a>

## UE::Online::FTitleFileXbl::ReadFile::__anon0b13f8040802

Plugins/Online/Microsoft/OnlineServicesXbl/Source/Private/Online/TitleFileXbl.cpp, строка 260 · function

```
UE::Online::FTitleFileXbl::ReadFile::__anon0b13f8040802(TOnlineAsyncOp<FTitleFileReadFile>& Op)
```

Лямбда AST · строки 260–331

```
259 Захват лямбды — [this]
261 Объявляет — const FTitleFileReadFile::Params& Params = Op.GetParams();
262 Объявляет — TSharedRef<TPromise<void>> Promise = MakeShared<TPromise<void>>();
263 Объявляет — TFuture<void> Future = Promise->GetFuture();
265 Объявляет — TSharedRef<FGDKAsyncBlock> AsyncBlock = MakeShared<FGDKAsyncBlock>(nullptr, [Promise](class FGDKAsyncBlock*) { Promise->EmplaceValue(); });
271 Вызывает Op.Data.Set<TSharedRef<FGDKAsyncBlock>>(UE_XBL_ASYNC_BLOCK_KEY_NAME, AsyncBlock)
273 Объявляет — uint64 XUID = FOnlineAccountIdRegistryXbl::Get().Find(Params.LocalAccountId);
274 Если (XUID == 0)
276   Вызывает Op.SetError(Errors::InvalidUser())
277   Вызывает Promise->EmplaceValue()
278   Возвращает Future
280 Объявляет — FGDKContextHandle GDKContext = static_cast<FOnlineServicesXbl&>(Services).ContextManager->GetGDKContext(XUID);
281 Если (!GDKContext.IsValid())
283   Вызывает Op.SetError(Errors::InvalidUser())
284   Вызывает Promise->EmplaceValue()
285   Возвращает Future
288 Объявляет — XblTitleStorageBlobMetadata* TargetMetaData = nullptr;
289 Если (EnumeratedFiles.IsSet())
291   Перебор — for (XblTitleStorageBlobMetadata& FileData : EnumeratedFiles.GetValue())
293     Если (Params.Filename == FileData.blobPath)
295       Записывает в TargetMetaData значение &FileData
296       Выходит из ближайшего цикла или switch — break;
300 Иначе
303   Вызывает Op.SetError(Errors::InvalidState())
304   Вызывает Promise->EmplaceValue()
305   Возвращает Future
308 Если (TargetMetaData == nullptr)
310   Вызывает Op.SetError(Errors::InvalidParams())
311   Вызывает Promise->EmplaceValue()
312   Возвращает Future
315 Объявляет — TSharedRef<TArray<uint8>> FileBuffer = MakeShared<TArray<uint8>>();
316 Операция — Op.Data.Set<TSharedRef<TArray<uint8>>>(UE_XBL_FILES_BUFFER_KEY_NAME, FileBuffer)
317 Вызывает FileBuffer->AddUninitialized(TargetMetaData->length)
319 Объявляет — HRESULT Result = XblTitleStorageDownloadBlobAsync(GDKContext, *TargetMetaData, FileBuffer->GetData(), TargetMetaData->length, XblTitleStorageETagMatchCondition::NotUsed, nullptr, 0, *AsyncBlock);
322 Если (FAILED(Result))
324   Объявляет — FOnlineError Error = Errors::FromHRESULT(Result);
325   Вызывает UE_LOGF(LogOnlineServices, Warning, "[%s]: Failed download file. Error %ls", __FUNCTION__, *Error.GetLogString())
326   Вызывает Op.SetError(MoveTemp(Error))
327   Вызывает Promise->EmplaceValue()
328   Возвращает Future
330 Возвращает Future
```

<a id="sym-538398"></a>

## UE::Online::FTitleFileXbl::ReadFile::__anon0b13f8040802::__anon0b13f8040902

Plugins/Online/Microsoft/OnlineServicesXbl/Source/Private/Online/TitleFileXbl.cpp, строка 266 · function

```
UE::Online::FTitleFileXbl::ReadFile::__anon0b13f8040802::__anon0b13f8040902(class FGDKAsyncBlock*)
```

Лямбда AST · строки 266–268

```
265 Захват лямбды — [Promise]
267 Вызывает Promise->EmplaceValue()
```

<a id="sym-538399"></a>

## UE::Online::FTitleFileXbl::ReadFile::__anon0b13f8040a02

Plugins/Online/Microsoft/OnlineServicesXbl/Source/Private/Online/TitleFileXbl.cpp, строка 333 · function

```
UE::Online::FTitleFileXbl::ReadFile::__anon0b13f8040a02(TOnlineAsyncOp<FTitleFileReadFile>& Op)
```

Лямбда AST · строки 333–346

```
332 Захват лямбды — [this]
334 Объявляет — const TSharedRef<FGDKAsyncBlock>& AsyncBlock = GetOpDataChecked<TSharedRef<FGDKAsyncBlock>>(Op, UE_XBL_ASYNC_BLOCK_KEY_NAME);
336 Если (FAILED(AsyncBlock->GetStatus()))
338   Объявляет — FOnlineError Error = Errors::FromHRESULT(AsyncBlock->GetStatus());
339   Вызывает UE_LOGF(LogOnlineServices, Warning, "[%s]: Failed download file. Error %ls", __FUNCTION__, *Error.GetLogString())
340   Вызывает Op.SetError(MoveTemp(Error))
343 Объявляет — FTitleFileContentsRef FileContents = GetOpDataChecked<TSharedRef<TArray<uint8>>>(Op, UE_XBL_FILES_BUFFER_KEY_NAME);
344 Вызывает Op.SetResult({ MoveTemp(FileContents) })
```

<a id="sym-538400"></a>

## UE::Online::FUserContextsManagerXbl::CreateGDKContext

Plugins/Online/Microsoft/OnlineServicesXbl/Source/Private/Online/UserContextsManagerXbl.cpp, строка 20 · function

```
void UE::Online::FUserContextsManagerXbl::CreateGDKContext(FGDKUserHandle GDKUser)
```

AST · строки 20–145

```
22 Объявляет — uint64 XUID = 0;
23 Объявляет — HRESULT Result = XUserGetId(GDKUser, &XUID);
24 Если (Result != S_OK)
26   Вызывает UE_LOGF(LogOnlineServices, Error, "[%s]: Failed with error %ls", __FUNCTION__, *Errors::InvalidParams().GetLogString())
27   Завершает вызов без значения
29 Объявляет — FScopeLock ScopeLock(&GDKContextsLock);
31 Объявляет — FGDKContextInfo* GDKContextInfoPtr = CachedGDKContexts.Find(XUID);
32 Если (ensure(GDKContextInfoPtr == nullptr))
34   Объявляет — FGDKContextHandle GDKContext;
35   Объявляет — TWeakPtr<FUserContextsManagerXbl, ESPMode::ThreadSafe> LambdaWeakThis = AsShared();
37   Записывает в Result значение XblContextCreateHandle(GDKUser, GDKContext.GetInitReference())
38   Если (GDKContext)
40     Объявляет — FGDKContextInfo& ContextInfo = CachedGDKContexts.Emplace(XUID, GDKContext);
43     Объявляет — auto DevicePresenceChangedHandler = [](void* Context, uint64_t XUID, XblPresenceDeviceType deviceType, bool IsUserLoggedOnDevice) { UE_LOGF(LogOnlineServices,Verbose, "Received DevicePresenceChanged Event Player:%lld DeviceType:%d IsUserLoggedIn:%d", XUID, EnumToUnderlyingType(deviceType), IsUserLoggedOnDevice); FOnlineServicesXbl* Service = reinterpret_cast<FOnlineServicesXbl*>(Context); Service->ExecuteOnGameThread([Service, XUID, deviceType, IsUserLoggedOnDevice]() { FOnlineStatusUpdate Update; Update.bOnline = IsUserLoggedOnDevice; Update.XUID = XUID; Service->ContextManager->OnOnlineStatusUpdateEvent.Broadcast(Update); }); };
58     Записывает в ContextInfo.DevicePresenceChangedContext значение XblPresenceAddDevicePresenceChangedHandler(GDKContext, DevicePresenceChangedHandler, Service)
61     Объявляет — auto TitlePresenceChangedHandler = [](void* Context, uint64 XUID, uint32 InTitleId, XblPresenceTitleState InTitleState) { UE_LOGF(LogOnlineServices, Verbose, "Received TitlePresenceChanged Event Player: %lld TitleId: %u TitleState:%d", XUID, InTitleId, EnumToUnderlyingType(InTitleState)); FOnlineServicesXbl* Service = reinterpret_cast<FOnlineServicesXbl*>(Context); Service->ExecuteOnGameThread([Service, XUID, InTitleId, InTitleState]() { FTitleStatusUpdate Update; Update.TitleId = InTitleId; Update.XUID = XUID; Update.TitleState = static_cast<uint32>(InTitleState); Service->ContextManager->OnTitleStatusUpdateEvent.Broadcast(Update); }); };
77     Записывает в ContextInfo.TitlePresenceChangedContext значение XblPresenceAddTitlePresenceChangedHandler(GDKContext, TitlePresenceChangedHandler, Service)
80     Объявляет — int32 Idx = UserContextWrappers.Add(MakeShared<UserContextWrapper, ESPMode::ThreadSafe>(AsWeak(), XUID));
81     Записывает в ContextInfo.StatisticChangedContext значение XblUserStatisticsAddStatisticChangedHandler( GDKContext, [](XblStatisticChangeEventArgs statisticChangeEventArgs, void* Context) { const char* SCID; HRESULT Result = XblGetScid(&SCID); if(strcmp(SCID,statisticChangeEventArgs.serviceConfigurationId)!=0) {// Stat not from this title return; } UserContextWrapper* pThis = reinterpret_cast<UserContextWrapper*>(Context); TWeakPtr<UserContextWrapper, ESPMode::ThreadSafe> WeakThis = pThis->AsShared(); TSharedPtr<UserContextWrapper, ESPMode::ThreadSafe> StrongThis = WeakThis.Pin(); TSharedPtr<FUserContextsManagerXbl, ESPMode::ThreadSafe> StrongManager = StrongThis->Manager.Pin(); if (StrongThis.IsValid() && StrongManager.IsValid()) { FString StatisticName = statisticChangeEventArgs.latestStatistic.statisticName; FString StatisticType = statisticChangeEventArgs.latestStatistic.statisticType; FString StatisticValue = statisticChangeEventArgs.latestStatistic.value; StrongManager->Service->ExecuteOnGameThread([StrongThis,StrongManager, StatisticName, StatisticType, StatisticValue]() { StrongManager->OnStatUpdateEvent.Broadcast({ StrongThis->XUID, StatisticName, StatisticType, StatisticValue }); }); } },UserContextWrappers[Idx].Get())
108     Объявляет — auto AchievementChangedHandler = [](const XblAchievementProgressChangeEventArgs* Event, void* Context) { UserContextWrapper* pThis = reinterpret_cast<UserContextWrapper*>(Context); TWeakPtr<UserContextWrapper, ESPMode::ThreadSafe> WeakThis = pThis->AsShared(); TSharedPtr<UserContextWrapper, ESPMode::ThreadSafe> StrongThis = WeakThis.Pin(); TSharedPtr<FUserContextsManagerXbl, ESPMode::ThreadSafe> StrongManager = StrongThis->Manager.Pin(); if (StrongThis.IsValid() && StrongManager.IsValid()) { FAchievementUpdate Updates; Updates.XUID = StrongThis->XUID; for (int i=0; i<Event->entryCount ;i++) { Updates.AchievementUpdates.Emplace( Event->updatedAchievementEntries[i].achievementId, Event->updatedAchievementEntries[i].progressState == XblAchievementProgressState::Achieved ? 1.0f : 0.0f, FDateTime::FromUnixTimestamp(Event->updatedAchievementEntries[i].progression.timeUnlocked) ); } StrongManager->Service->ExecuteOnGameThread([StrongThis, StrongManager, AchievementUpdates = MoveTemp(Updates)]() mutable { StrongManager->OnAchievementUpdateEvent.Broadcast( MoveTemp(AchievementUpdates)); }); } };
133     Записывает в ContextInfo.AchievementChangedContext значение XblAchievementsAddAchievementProgressChangeHandler(GDKContext, AchievementChangedHandler, UserContextWrappers[Idx].Get())
135   Иначе
137     Объявляет — FOnlineError Error = Errors::FromHRESULT(Result);
138     Вызывает UE_LOGF(LogOnlineServices, Error, "[%s]: Context creation failed %ls", __FUNCTION__, *Error.GetLogString())
141 Иначе
143   Вызывает UE_LOGF(LogOnlineServices, Error, "[%s]: Failed to create context %ls", __FUNCTION__, *Errors::InvalidUser().GetLogString())
```

<a id="sym-538401"></a>

## UE::Online::FUserContextsManagerXbl::CreateGDKContext::__anon17f5c0940102

Plugins/Online/Microsoft/OnlineServicesXbl/Source/Private/Online/UserContextsManagerXbl.cpp, строка 44 · function

```
UE::Online::FUserContextsManagerXbl::CreateGDKContext::__anon17f5c0940102(void* Context, uint64_t XUID, XblPresenceDeviceType deviceType, bool IsUserLoggedOnDevice)
```

Лямбда AST · строки 44–56

```
43 Захват лямбды — []
45 Вызывает UE_LOGF(LogOnlineServices,Verbose, "Received DevicePresenceChanged Event Player:%lld DeviceType:%d IsUserLoggedIn:%d", XUID, EnumToUnderlyingType(deviceType), IsUserLoggedOnDevice)
47 Объявляет — FOnlineServicesXbl* Service = reinterpret_cast<FOnlineServicesXbl*>(Context);
49 Вызывает Service->ExecuteOnGameThread([Service, XUID, deviceType, IsUserLoggedOnDevice]() { FOnlineStatusUpdate Update; Update.bOnline = IsUserLoggedOnDevice; Update.XUID = XUID; Service->ContextManager->OnOnlineStatusUpdateEvent.Broadcast(Update); })
```

<a id="sym-538402"></a>

## UE::Online::FUserContextsManagerXbl::CreateGDKContext::__anon17f5c0940102::__anon17f5c0940202

Plugins/Online/Microsoft/OnlineServicesXbl/Source/Private/Online/UserContextsManagerXbl.cpp, строка 50 · function

```
UE::Online::FUserContextsManagerXbl::CreateGDKContext::__anon17f5c0940102::__anon17f5c0940202()
```

Лямбда AST · строки 50–55

```
49 Захват лямбды — [Service, XUID, deviceType, IsUserLoggedOnDevice]
51 Объявляет — FOnlineStatusUpdate Update;
52 Записывает в Update.bOnline значение IsUserLoggedOnDevice
53 Записывает в Update.XUID значение XUID
54 Вызывает Service->ContextManager->OnOnlineStatusUpdateEvent.Broadcast(Update)
```

<a id="sym-538403"></a>

## UE::Online::FUserContextsManagerXbl::CreateGDKContext::__anon17f5c0940302

Plugins/Online/Microsoft/OnlineServicesXbl/Source/Private/Online/UserContextsManagerXbl.cpp, строка 62 · function

```
UE::Online::FUserContextsManagerXbl::CreateGDKContext::__anon17f5c0940302(void* Context, uint64 XUID, uint32 InTitleId, XblPresenceTitleState InTitleState)
```

Лямбда AST · строки 62–75

```
61 Захват лямбды — []
63 Вызывает UE_LOGF(LogOnlineServices, Verbose, "Received TitlePresenceChanged Event Player: %lld TitleId: %u TitleState:%d", XUID, InTitleId, EnumToUnderlyingType(InTitleState))
65 Объявляет — FOnlineServicesXbl* Service = reinterpret_cast<FOnlineServicesXbl*>(Context);
67 Вызывает Service->ExecuteOnGameThread([Service, XUID, InTitleId, InTitleState]() { FTitleStatusUpdate Update; Update.TitleId = InTitleId; Update.XUID = XUID; Update.TitleState = static_cast<uint32>(InTitleState); Service->ContextManager->OnTitleStatusUpdateEvent.Broadcast(Update); })
```

<a id="sym-538404"></a>

## UE::Online::FUserContextsManagerXbl::CreateGDKContext::__anon17f5c0940302::__anon17f5c0940402

Plugins/Online/Microsoft/OnlineServicesXbl/Source/Private/Online/UserContextsManagerXbl.cpp, строка 68 · function

```
UE::Online::FUserContextsManagerXbl::CreateGDKContext::__anon17f5c0940302::__anon17f5c0940402()
```

Лямбда AST · строки 68–74

```
67 Захват лямбды — [Service, XUID, InTitleId, InTitleState]
69 Объявляет — FTitleStatusUpdate Update;
70 Записывает в Update.TitleId значение InTitleId
71 Записывает в Update.XUID значение XUID
72 Записывает в Update.TitleState значение static_cast<uint32>(InTitleState)
73 Вызывает Service->ContextManager->OnTitleStatusUpdateEvent.Broadcast(Update)
```

<a id="sym-538405"></a>

## UE::Online::FUserContextsManagerXbl::CreateGDKContext::__anon17f5c0940502

Plugins/Online/Microsoft/OnlineServicesXbl/Source/Private/Online/UserContextsManagerXbl.cpp, строка 84 · function

```
UE::Online::FUserContextsManagerXbl::CreateGDKContext::__anon17f5c0940502(XblStatisticChangeEventArgs statisticChangeEventArgs, void* Context)
```

Лямбда AST · строки 84–106

```
83 Захват лямбды — []
85 Объявляет — const char* SCID;
86 Объявляет — HRESULT Result = XblGetScid(&SCID);
87 Если (strcmp(SCID,statisticChangeEventArgs.serviceConfigurationId)!=0)
89   Завершает вызов без значения
91 Объявляет — UserContextWrapper* pThis = reinterpret_cast<UserContextWrapper*>(Context);
92 Объявляет — TWeakPtr<UserContextWrapper, ESPMode::ThreadSafe> WeakThis = pThis->AsShared();
93 Объявляет — TSharedPtr<UserContextWrapper, ESPMode::ThreadSafe> StrongThis = WeakThis.Pin();
94 Объявляет — TSharedPtr<FUserContextsManagerXbl, ESPMode::ThreadSafe> StrongManager = StrongThis->Manager.Pin();
95 Если (StrongThis.IsValid() && StrongManager.IsValid())
97   Объявляет — FString StatisticName = statisticChangeEventArgs.latestStatistic.statisticName;
98   Объявляет — FString StatisticType = statisticChangeEventArgs.latestStatistic.statisticType;
99   Объявляет — FString StatisticValue = statisticChangeEventArgs.latestStatistic.value;
101   Вызывает StrongManager->Service->ExecuteOnGameThread([StrongThis,StrongManager, StatisticName, StatisticType, StatisticValue]() { StrongManager->OnStatUpdateEvent.Broadcast({ StrongThis->XUID, StatisticName, StatisticType, StatisticValue }); })
```

<a id="sym-538406"></a>

## UE::Online::FUserContextsManagerXbl::CreateGDKContext::__anon17f5c0940502::__anon17f5c0940602

Plugins/Online/Microsoft/OnlineServicesXbl/Source/Private/Online/UserContextsManagerXbl.cpp, строка 102 · function

```
UE::Online::FUserContextsManagerXbl::CreateGDKContext::__anon17f5c0940502::__anon17f5c0940602()
```

Лямбда AST · строки 102–104

```
101 Захват лямбды — [StrongThis,StrongManager, StatisticName, StatisticType, StatisticValue]
103 Вызывает StrongManager->OnStatUpdateEvent.Broadcast({ StrongThis->XUID, StatisticName, StatisticType, StatisticValue })
```

<a id="sym-538407"></a>

## UE::Online::FUserContextsManagerXbl::CreateGDKContext::__anon17f5c0940702

Plugins/Online/Microsoft/OnlineServicesXbl/Source/Private/Online/UserContextsManagerXbl.cpp, строка 109 · function

```
UE::Online::FUserContextsManagerXbl::CreateGDKContext::__anon17f5c0940702(const XblAchievementProgressChangeEventArgs* Event, void* Context)
```

Лямбда AST · строки 109–131

```
108 Захват лямбды — []
110 Объявляет — UserContextWrapper* pThis = reinterpret_cast<UserContextWrapper*>(Context);
111 Объявляет — TWeakPtr<UserContextWrapper, ESPMode::ThreadSafe> WeakThis = pThis->AsShared();
112 Объявляет — TSharedPtr<UserContextWrapper, ESPMode::ThreadSafe> StrongThis = WeakThis.Pin();
113 Объявляет — TSharedPtr<FUserContextsManagerXbl, ESPMode::ThreadSafe> StrongManager = StrongThis->Manager.Pin();
114 Если (StrongThis.IsValid() && StrongManager.IsValid())
116   Объявляет — FAchievementUpdate Updates;
117   Записывает в Updates.XUID значение StrongThis->XUID
118   Цикл — for (int i=0; i<Event->entryCount ;i++)
120     Вызывает Updates.AchievementUpdates.Emplace( Event->updatedAchievementEntries[i].achievementId, Event->updatedAchievementEntries[i].progressState == XblAchievementProgressState::Achieved ? 1.0f : 0.0f, FDateTime::FromUnixTimestamp(Event->updatedAchievementEntries[i].progression.timeUnlocked) )
125   Вызывает StrongManager->Service->ExecuteOnGameThread([StrongThis, StrongManager, AchievementUpdates = MoveTemp(Updates)]() mutable { StrongManager->OnAchievementUpdateEvent.Broadcast( MoveTemp(AchievementUpdates)); })
```

<a id="sym-538408"></a>

## UE::Online::FUserContextsManagerXbl::CreateGDKContext::__anon17f5c0940702::__anon17f5c0940802

Plugins/Online/Microsoft/OnlineServicesXbl/Source/Private/Online/UserContextsManagerXbl.cpp, строка 126 · function

```
UE::Online::FUserContextsManagerXbl::CreateGDKContext::__anon17f5c0940702::__anon17f5c0940802()
```

Лямбда AST · строки 126–128

```
125 Захват лямбды — [StrongThis, StrongManager, AchievementUpdates = MoveTemp(Updates)]
127 Вызывает StrongManager->OnAchievementUpdateEvent.Broadcast( MoveTemp(AchievementUpdates))
```

<a id="sym-538409"></a>

## UE::Online::FUserContextsManagerXbl::DeleteGDKContext

Plugins/Online/Microsoft/OnlineServicesXbl/Source/Private/Online/UserContextsManagerXbl.cpp, строка 147 · function

```
void UE::Online::FUserContextsManagerXbl::DeleteGDKContext(FGDKUserHandle GDKUser)
```

AST · строки 147–173

```
149 Объявляет — FScopeLock ScopeLock(&GDKContextsLock);
151 Объявляет — uint64_t XUID;
152 Если (FAILED(XUserGetId(GDKUser, &XUID)))
154   Вызывает UE_LOGF(LogOnlineServices, Error, "[%s]: Error %ls", __FUNCTION__, *Errors::InvalidUser().GetLogString())
155   Завершает вызов без значения
158 Объявляет — FGDKContextInfo* GDKContextInfoPtr = CachedGDKContexts.Find(XUID);
159 Если (ensure(GDKContextInfoPtr))
161   Вызывает UnsubscribeContextHandles(XUID, *GDKContextInfoPtr)
162   Вызывает GDKContextInfoPtr->Handle.Clear()
163   Вызывает CachedGDKContexts.Remove(XUID)
165 Перебор — for (UserContextWrapperPtr UserContextWrapper : UserContextWrappers)
167   Если (UserContextWrapper->XUID == XUID)
169     Вызывает UserContextWrappers.Remove(UserContextWrapper)
170     Выходит из ближайшего цикла или switch — break;
```

<a id="sym-538410"></a>

## UE::Online::FUserContextsManagerXbl::UnsubscribeContextHandles

Plugins/Online/Microsoft/OnlineServicesXbl/Source/Private/Online/UserContextsManagerXbl.cpp, строка 175 · function

```
void UE::Online::FUserContextsManagerXbl::UnsubscribeContextHandles(uint64 XUID,FGDKContextInfo & ContextInfo) const
```

AST · строки 175–181

```
177 Вызывает XblAchievementsRemoveAchievementProgressChangeHandler(ContextInfo.Handle, ContextInfo.AchievementChangedContext)
178 Вызывает XblUserStatisticsRemoveStatisticChangedHandler(ContextInfo.Handle, ContextInfo.StatisticChangedContext)
179 Вызывает XblPresenceRemoveTitlePresenceChangedHandler(ContextInfo.Handle, ContextInfo.TitlePresenceChangedContext)
180 Вызывает XblPresenceRemoveDevicePresenceChangedHandler(ContextInfo.Handle, ContextInfo.DevicePresenceChangedContext)
```

<a id="sym-538411"></a>

## UE::Online::FUserContextsManagerXbl::Shutdown

Plugins/Online/Microsoft/OnlineServicesXbl/Source/Private/Online/UserContextsManagerXbl.cpp, строка 183 · function

```
void UE::Online::FUserContextsManagerXbl::Shutdown()
```

AST · строки 183–190

```
185 Перебор — for (TPair<uint64, FGDKContextInfo>& GDKContextInfo : CachedGDKContexts)
187   Вызывает UnsubscribeContextHandles(GDKContextInfo.Key, GDKContextInfo.Value)
189 Вызывает CachedGDKContexts.Reset()
```

<a id="sym-538412"></a>

## UE::Online::FUserContextsManagerXbl::GetGDKContext

Plugins/Online/Microsoft/OnlineServicesXbl/Source/Private/Online/UserContextsManagerXbl.cpp, строка 192 · function

```
FGDKContextHandle UE::Online::FUserContextsManagerXbl::GetGDKContext(FPlatformUserId UserId)
```

AST · строки 192–201

```
194 Объявляет — FGDKUserHandle UserHandle = IGDKRuntimeModule::Get().GetUserHandleByPlatformId(UserId);
195 Если (!UserHandle)
197   Вызывает UE_LOGF(LogOnlineServices, Error, "[%s]: There is no GDKContext for the user id", __FUNCTION__)
198   Возвращает FGDKContextHandle()
200 Возвращает GetGDKContext(UserHandle)
```

<a id="sym-538413"></a>

## UE::Online::FUserContextsManagerXbl::GetGDKContext

Plugins/Online/Microsoft/OnlineServicesXbl/Source/Private/Online/UserContextsManagerXbl.cpp, строка 203 · function

```
FGDKContextHandle UE::Online::FUserContextsManagerXbl::GetGDKContext(uint64 XUID)
```

AST · строки 203–216

```
205 Объявляет — FScopeLock ScopeLock(&GDKContextsLock);
207 Объявляет — FGDKContextInfo* GDKContextInfoPtr = CachedGDKContexts.Find(XUID);
208 Если (GDKContextInfoPtr)
210   Вызывает check(GDKContextInfoPtr->Handle.IsValid())
211   Возвращает GDKContextInfoPtr->Handle
213 Вызывает UE_LOGF(LogOnlineServices, Warning, "[%s]: There is no GDKContext for user this XUID - maybe user has already signed out", __FUNCTION__)
215 Возвращает FGDKContextHandle()
```

<a id="sym-538414"></a>

## UE::Online::FUserContextsManagerXbl::GetGDKContext

Plugins/Online/Microsoft/OnlineServicesXbl/Source/Private/Online/UserContextsManagerXbl.cpp, строка 219 · function

```
FGDKContextHandle UE::Online::FUserContextsManagerXbl::GetGDKContext(FGDKUserHandle GDKUser)
```

AST · строки 219–236

```
221 Если (!GDKUser.IsValid())
223   Вызывает UE_LOGF(LogOnlineServices, Error, "[%s]: Falied to get GDKContexthandle Error %ls", __FUNCTION__, *Errors::InvalidParams().GetLogString())
224   Возвращает FGDKContextHandle()
227 Объявляет — uint64 UserId = 0;
228 Объявляет — HRESULT Result = XUserGetId(GDKUser, &UserId);
229 Если (Result != S_OK)
231   Вызывает UE_LOGF(LogOnlineServices, Error, "[%s]: There is no GDKContext for user XUID", __FUNCTION__ )
232   Возвращает FGDKContextHandle()
235 Возвращает GetGDKContext(UserId)
```

<a id="sym-538415"></a>

## UE::Online::FUserContextsManagerXbl::OnTitleStatusUpdate

Plugins/Online/Microsoft/OnlineServicesXbl/Source/Private/Online/UserContextsManagerXbl.cpp, строка 238 · function

```
TOnlineEvent<void (const FTitleStatusUpdate &)> UE::Online::FUserContextsManagerXbl::OnTitleStatusUpdate()
```

AST · строки 238–241

```
240 Возвращает OnTitleStatusUpdateEvent
```

<a id="sym-538416"></a>

## UE::Online::FUserContextsManagerXbl::OnOnlineStatusUpdate

Plugins/Online/Microsoft/OnlineServicesXbl/Source/Private/Online/UserContextsManagerXbl.cpp, строка 243 · function

```
TOnlineEvent<void (const FOnlineStatusUpdate &)> UE::Online::FUserContextsManagerXbl::OnOnlineStatusUpdate()
```

AST · строки 243–246

```
245 Возвращает OnOnlineStatusUpdateEvent
```

<a id="sym-538417"></a>

## UE::Online::FUserContextsManagerXbl::OnStatUpdate

Plugins/Online/Microsoft/OnlineServicesXbl/Source/Private/Online/UserContextsManagerXbl.cpp, строка 248 · function

```
TOnlineEvent<void (const FOnlineStatUpdate &)> UE::Online::FUserContextsManagerXbl::OnStatUpdate()
```

AST · строки 248–251

```
250 Возвращает OnStatUpdateEvent
```

<a id="sym-538418"></a>

## UE::Online::FUserContextsManagerXbl::OnAchievementUpdate

Plugins/Online/Microsoft/OnlineServicesXbl/Source/Private/Online/UserContextsManagerXbl.cpp, строка 253 · function

```
TOnlineEvent<void (const FAchievementUpdate &)> UE::Online::FUserContextsManagerXbl::OnAchievementUpdate()
```

AST · строки 253–256

```
255 Возвращает OnAchievementUpdateEvent
```

<a id="sym-538419"></a>

## UE::Online::FUserFileXbl::FUserFileXbl

Plugins/Online/Microsoft/OnlineServicesXbl/Source/Private/Online/UserFileXbl.cpp, строка 17 · function

```
UE::Online::FUserFileXbl::FUserFileXbl(FOnlineServicesXbl & InServices)
```

AST · строки 17–20

```
18 Инициализирует — : Super(InServices)
19 Пустое тело функции.
```

<a id="sym-538420"></a>

## UE::Online::FUserFileXbl::EnumerateFiles

Plugins/Online/Microsoft/OnlineServicesXbl/Source/Private/Online/UserFileXbl.cpp, строка 22 · function

```
TOnlineAsyncOpHandle<FUserFileEnumerateFiles> UE::Online::FUserFileXbl::EnumerateFiles(FUserFileEnumerateFiles::Params && InParams)
```

AST · строки 22–80

```
24 Объявляет — TOnlineAsyncOpRef<FUserFileEnumerateFiles> Op = GetJoinableOp<FUserFileEnumerateFiles>(MoveTemp(InParams));
25 Если (!Op->IsReady())
27   Вызывает Op->Then([this](TOnlineAsyncOp<FUserFileEnumerateFiles>& Op) { const FUserFileEnumerateFiles::Params& Params = Op.GetParams(); if (!Services.Get<FAuthXbl>()->IsLoggedIn(Params.LocalAccountId)) { Op.SetError(Errors::InvalidUser()); } }) .Then([this](TOnlineAsyncOp<FUserFileEnumerateFiles>& Op) { const FUserFileEnumerateFiles::Params& Params = Op.GetParams(); ISaveGameSystem* SaveGameSystem = IPlatformFeaturesModule::Get().GetSaveGameSystem(); TSharedRef<TPromise<void>> Promise = MakeShared<TPromise<void>>(); TFuture<void> Future = Promise->GetFuture(); if(!SaveGameSystem) { Op.SetError(Errors::InvalidState()); Promise->EmplaceValue(); return Future; } auto Callback = [Promise, WeakOperation = TWeakPtr<TOnlineAsyncOp<FUserFileEnumerateFiles>>(Op.AsShared())](FPlatformUserId User,bool bSuccess, const TArray<FString>& Results) { TSharedPtr<TOnlineAsyncOp<FUserFileEnumerateFiles>> Op = WeakOperation.Pin(); if (Op) { if (!bSuccess) { Op->SetError(Errors::Unknown()); } else { Op->Data.Set<TArray<FString>>(UE_XBL_FILENAMES_KEY_NAME, Results); } } Promise->EmplaceValue(); }; SaveGameSystem->GetSaveGameNamesAsync( Services.Get<FAuthXbl>()->GetAccountInfoRegistry().Find(Params.LocalAccountId)->PlatformUserId , Callback); return Future; }) .Then([this](TOnlineAsyncOp<FUserFileEnumerateFiles>& Op) { const FUserFileEnumerateFiles::Params& Params = Op.GetParams(); UserToFiles.Emplace(Params.LocalAccountId, GetOpDataChecked<TArray<FString>>(Op, UE_XBL_FILENAMES_KEY_NAME)); Op.SetResult({}); }) .Enqueue(GetSerialQueue())
79 Возвращает Op->GetHandle()
```

<a id="sym-538421"></a>

## UE::Online::FUserFileXbl::EnumerateFiles::__anon3ee863810102

Plugins/Online/Microsoft/OnlineServicesXbl/Source/Private/Online/UserFileXbl.cpp, строка 28 · function

```
UE::Online::FUserFileXbl::EnumerateFiles::__anon3ee863810102(TOnlineAsyncOp<FUserFileEnumerateFiles>& Op)
```

Лямбда AST · строки 28–35

```
27 Захват лямбды — [this]
29 Объявляет — const FUserFileEnumerateFiles::Params& Params = Op.GetParams();
31 Если (!Services.Get<FAuthXbl>()->IsLoggedIn(Params.LocalAccountId))
33   Вызывает Op.SetError(Errors::InvalidUser())
```

<a id="sym-538422"></a>

## UE::Online::FUserFileXbl::EnumerateFiles::__anon3ee863810202

Plugins/Online/Microsoft/OnlineServicesXbl/Source/Private/Online/UserFileXbl.cpp, строка 37 · function

```
UE::Online::FUserFileXbl::EnumerateFiles::__anon3ee863810202(TOnlineAsyncOp<FUserFileEnumerateFiles>& Op)
```

Лямбда AST · строки 37–70

```
36 Захват лямбды — [this]
38 Объявляет — const FUserFileEnumerateFiles::Params& Params = Op.GetParams();
39 Объявляет — ISaveGameSystem* SaveGameSystem = IPlatformFeaturesModule::Get().GetSaveGameSystem();
40 Объявляет — TSharedRef<TPromise<void>> Promise = MakeShared<TPromise<void>>();
41 Объявляет — TFuture<void> Future = Promise->GetFuture();
43 Если (!SaveGameSystem)
45   Вызывает Op.SetError(Errors::InvalidState())
46   Вызывает Promise->EmplaceValue()
47   Возвращает Future
49 Объявляет — auto Callback = [Promise, WeakOperation = TWeakPtr<TOnlineAsyncOp<FUserFileEnumerateFiles>>(Op.AsShared())](FPlatformUserId User,bool bSuccess, const TArray<FString>& Results) { TSharedPtr<TOnlineAsyncOp<FUserFileEnumerateFiles>> Op = WeakOperation.Pin(); if (Op) { if (!bSuccess) { Op->SetError(Errors::Unknown()); } else { Op->Data.Set<TArray<FString>>(UE_XBL_FILENAMES_KEY_NAME, Results); } } Promise->EmplaceValue(); };
66 Вызывает SaveGameSystem->GetSaveGameNamesAsync( Services.Get<FAuthXbl>()->GetAccountInfoRegistry().Find(Params.LocalAccountId)->PlatformUserId , Callback)
69 Возвращает Future
```

<a id="sym-538423"></a>

## UE::Online::FUserFileXbl::EnumerateFiles::__anon3ee863810202::__anon3ee863810302

Plugins/Online/Microsoft/OnlineServicesXbl/Source/Private/Online/UserFileXbl.cpp, строка 50 · function

```
UE::Online::FUserFileXbl::EnumerateFiles::__anon3ee863810202::__anon3ee863810302(FPlatformUserId User,bool bSuccess, const TArray<FString>& Results)
```

Лямбда AST · строки 50–64

```
49 Захват лямбды — [Promise, WeakOperation = TWeakPtr<TOnlineAsyncOp<FUserFileEnumerateFiles>>(Op.AsShared())]
51 Объявляет — TSharedPtr<TOnlineAsyncOp<FUserFileEnumerateFiles>> Op = WeakOperation.Pin();
52 Если (Op)
54   Если (!bSuccess)
56     Вызывает Op->SetError(Errors::Unknown())
58   Иначе
60     Вызывает Op->Data.Set<TArray<FString>>(UE_XBL_FILENAMES_KEY_NAME, Results)
63 Вызывает Promise->EmplaceValue()
```

<a id="sym-538424"></a>

## UE::Online::FUserFileXbl::EnumerateFiles::__anon3ee863810402

Plugins/Online/Microsoft/OnlineServicesXbl/Source/Private/Online/UserFileXbl.cpp, строка 72 · function

```
UE::Online::FUserFileXbl::EnumerateFiles::__anon3ee863810402(TOnlineAsyncOp<FUserFileEnumerateFiles>& Op)
```

Лямбда AST · строки 72–76

```
71 Захват лямбды — [this]
73 Объявляет — const FUserFileEnumerateFiles::Params& Params = Op.GetParams();
74 Вызывает UserToFiles.Emplace(Params.LocalAccountId, GetOpDataChecked<TArray<FString>>(Op, UE_XBL_FILENAMES_KEY_NAME))
75 Вызывает Op.SetResult({})
```

<a id="sym-538425"></a>

## UE::Online::FUserFileXbl::GetEnumeratedFiles

Plugins/Online/Microsoft/OnlineServicesXbl/Source/Private/Online/UserFileXbl.cpp, строка 82 · function

```
TOnlineResult<FUserFileGetEnumeratedFiles> UE::Online::FUserFileXbl::GetEnumeratedFiles(FUserFileGetEnumeratedFiles::Params && Params)
```

AST · строки 82–97

```
84 Если (!Services.Get<FAuthXbl>()->IsLoggedIn(Params.LocalAccountId))
86   Возвращает TOnlineResult<FUserFileGetEnumeratedFiles>(Errors::InvalidUser())
89 Объявляет — const TArray<FString>* Found = UserToFiles.Find(Params.LocalAccountId);
90 Если (!Found)
93   Возвращает TOnlineResult<FUserFileGetEnumeratedFiles>(Errors::InvalidState())
96 Возвращает TOnlineResult<FUserFileGetEnumeratedFiles>({*Found})
```

<a id="sym-538426"></a>

## UE::Online::FUserFileXbl::ReadFile

Plugins/Online/Microsoft/OnlineServicesXbl/Source/Private/Online/UserFileXbl.cpp, строка 99 · function

```
TOnlineAsyncOpHandle<FUserFileReadFile> UE::Online::FUserFileXbl::ReadFile(FUserFileReadFile::Params && InParams)
```

AST · строки 99–171

```
101 Объявляет — TOnlineAsyncOpRef<FUserFileReadFile> Op = GetJoinableOp<FUserFileReadFile>(MoveTemp(InParams));
102 Если (!Op->IsReady())
104   Объявляет — const FUserFileReadFile::Params& Params = Op->GetParams();
105   Если (Params.Filename.IsEmpty())
107     Вызывает Op->SetError(Errors::InvalidParams())
108     Возвращает Op->GetHandle()
110   Вызывает Op->Then([this](TOnlineAsyncOp<FUserFileReadFile>& Op) { const FUserFileReadFile::Params& Params = Op.GetParams(); if (!Services.Get<FAuthXbl>()->IsLoggedIn(Params.LocalAccountId)) { Op.SetError(Errors::InvalidUser()); } }) .Then([this](TOnlineAsyncOp<FUserFileReadFile>& Op) { const FUserFileReadFile::Params& Params = Op.GetParams(); ISaveGameSystem* SaveGameSystem = IPlatformFeaturesModule::Get().GetSaveGameSystem(); TSharedRef<TPromise<void>> Promise = MakeShared<TPromise<void>>(); TFuture<void> Future = Promise->GetFuture(); if (!SaveGameSystem) { Op.SetError(Errors::InvalidState()); Promise->EmplaceValue(); return Future; } auto Callback = [Promise, WeakOperation = TWeakPtr<TOnlineAsyncOp<FUserFileReadFile>>(Op.AsShared())](const FString& Name, FPlatformUserId User, bool bSuccess, const TArray<uint8>& Data) { TSharedPtr<TOnlineAsyncOp<FUserFileReadFile>> Op = WeakOperation.Pin(); if (Op) { if (!bSuccess) { Op->SetError(Errors::Unknown()); } else { Op->Data.Set<TSharedPtr<TArray<uint8>>>(UE_XBL_DATA_KEY_NAME, MakeShareable(new TArray<uint8>(Data))); } } Promise->EmplaceValue(); }; SaveGameSystem->LoadGameAsync( false , *Params.Filename , Services.Get<FAuthXbl>()->GetAccountInfoRegistry().Find(Params.LocalAccountId)->PlatformUserId , Callback); return Future; }) .Then([this](TOnlineAsyncOp<FUserFileReadFile>& Op) { const FUserFileContentsRef* FileContents = Op.Data.Get<FUserFileContentsRef>(UE_XBL_DATA_KEY_NAME); if (ensure(FileContents)) { Op.SetResult({ *FileContents }); } else { Op.SetError(Errors::Unknown()); } }) .Enqueue(GetSerialQueue())
170 Возвращает Op->GetHandle()
```

<a id="sym-538427"></a>

## UE::Online::FUserFileXbl::ReadFile::__anon3ee863810502

Plugins/Online/Microsoft/OnlineServicesXbl/Source/Private/Online/UserFileXbl.cpp, строка 111 · function

```
UE::Online::FUserFileXbl::ReadFile::__anon3ee863810502(TOnlineAsyncOp<FUserFileReadFile>& Op)
```

Лямбда AST · строки 111–118

```
110 Захват лямбды — [this]
112 Объявляет — const FUserFileReadFile::Params& Params = Op.GetParams();
114 Если (!Services.Get<FAuthXbl>()->IsLoggedIn(Params.LocalAccountId))
116   Вызывает Op.SetError(Errors::InvalidUser())
```

<a id="sym-538428"></a>

## UE::Online::FUserFileXbl::ReadFile::__anon3ee863810602

Plugins/Online/Microsoft/OnlineServicesXbl/Source/Private/Online/UserFileXbl.cpp, строка 120 · function

```
UE::Online::FUserFileXbl::ReadFile::__anon3ee863810602(TOnlineAsyncOp<FUserFileReadFile>& Op)
```

Лямбда AST · строки 120–155

```
119 Захват лямбды — [this]
121 Объявляет — const FUserFileReadFile::Params& Params = Op.GetParams();
122 Объявляет — ISaveGameSystem* SaveGameSystem = IPlatformFeaturesModule::Get().GetSaveGameSystem();
123 Объявляет — TSharedRef<TPromise<void>> Promise = MakeShared<TPromise<void>>();
124 Объявляет — TFuture<void> Future = Promise->GetFuture();
126 Если (!SaveGameSystem)
128   Вызывает Op.SetError(Errors::InvalidState())
129   Вызывает Promise->EmplaceValue()
130   Возвращает Future
132 Объявляет — auto Callback = [Promise, WeakOperation = TWeakPtr<TOnlineAsyncOp<FUserFileReadFile>>(Op.AsShared())](const FString& Name, FPlatformUserId User, bool bSuccess, const TArray<uint8>& Data) { TSharedPtr<TOnlineAsyncOp<FUserFileReadFile>> Op = WeakOperation.Pin(); if (Op) { if (!bSuccess) { Op->SetError(Errors::Unknown()); } else { Op->Data.Set<TSharedPtr<TArray<uint8>>>(UE_XBL_DATA_KEY_NAME, MakeShareable(new TArray<uint8>(Data))); } } Promise->EmplaceValue(); };
149 Вызывает SaveGameSystem->LoadGameAsync( false , *Params.Filename , Services.Get<FAuthXbl>()->GetAccountInfoRegistry().Find(Params.LocalAccountId)->PlatformUserId , Callback)
154 Возвращает Future
```

<a id="sym-538429"></a>

## UE::Online::FUserFileXbl::ReadFile::__anon3ee863810602::__anon3ee863810702

Plugins/Online/Microsoft/OnlineServicesXbl/Source/Private/Online/UserFileXbl.cpp, строка 133 · function

```
UE::Online::FUserFileXbl::ReadFile::__anon3ee863810602::__anon3ee863810702(const FString& Name, FPlatformUserId User, bool bSuccess, const TArray<uint8>& Data)
```

Лямбда AST · строки 133–147

```
132 Захват лямбды — [Promise, WeakOperation = TWeakPtr<TOnlineAsyncOp<FUserFileReadFile>>(Op.AsShared())]
134 Объявляет — TSharedPtr<TOnlineAsyncOp<FUserFileReadFile>> Op = WeakOperation.Pin();
135 Если (Op)
137   Если (!bSuccess)
139     Вызывает Op->SetError(Errors::Unknown())
141   Иначе
143     Операция — Op->Data.Set<TSharedPtr<TArray<uint8>>>(UE_XBL_DATA_KEY_NAME, MakeShareable(new TArray<uint8>(Data)))
146 Вызывает Promise->EmplaceValue()
```

<a id="sym-538430"></a>

## UE::Online::FUserFileXbl::ReadFile::__anon3ee863810802

Plugins/Online/Microsoft/OnlineServicesXbl/Source/Private/Online/UserFileXbl.cpp, строка 157 · function

```
UE::Online::FUserFileXbl::ReadFile::__anon3ee863810802(TOnlineAsyncOp<FUserFileReadFile>& Op)
```

Лямбда AST · строки 157–167

```
156 Захват лямбды — [this]
158 Объявляет — const FUserFileContentsRef* FileContents = Op.Data.Get<FUserFileContentsRef>(UE_XBL_DATA_KEY_NAME);
159 Если (ensure(FileContents))
161   Вызывает Op.SetResult({ *FileContents })
163 Иначе
165   Вызывает Op.SetError(Errors::Unknown())
```

<a id="sym-538431"></a>

## UE::Online::FUserFileXbl::WriteFile

Plugins/Online/Microsoft/OnlineServicesXbl/Source/Private/Online/UserFileXbl.cpp, строка 173 · function

```
TOnlineAsyncOpHandle<FUserFileWriteFile> UE::Online::FUserFileXbl::WriteFile(FUserFileWriteFile::Params && InParams)
```

AST · строки 173–234

```
175 Объявляет — TOnlineAsyncOpRef<FUserFileWriteFile> Op = GetOp<FUserFileWriteFile>(MoveTemp(InParams));
176 Объявляет — const FUserFileWriteFile::Params& Params = Op->GetParams();
178 Если (Params.Filename.IsEmpty())
180   Вызывает Op->SetError(Errors::InvalidParams())
181   Возвращает Op->GetHandle()
184 Вызывает Op->Then([this](TOnlineAsyncOp<FUserFileWriteFile>& Op) { const FUserFileWriteFile::Params& Params = Op.GetParams(); if (!Services.Get<FAuthXbl>()->IsLoggedIn(Params.LocalAccountId)) { Op.SetError(Errors::InvalidUser()); } }) .Then([this](TOnlineAsyncOp<FUserFileWriteFile>& Op) { const FUserFileWriteFile::Params& Params = Op.GetParams(); ISaveGameSystem* SaveGameSystem = IPlatformFeaturesModule::Get().GetSaveGameSystem(); TSharedRef<TPromise<void>> Promise = MakeShared<TPromise<void>>(); TFuture<void> Future = Promise->GetFuture(); if (!SaveGameSystem) { Op.SetError(Errors::InvalidState()); Promise->EmplaceValue(); return Future; } auto Callback = [Promise, WeakOperation = TWeakPtr<TOnlineAsyncOp<FUserFileWriteFile>>(Op.AsShared())](const FString& Name, FPlatformUserId User, bool bSuccess) { TSharedPtr<TOnlineAsyncOp<FUserFileWriteFile>> Op = WeakOperation.Pin(); if (Op) { if (!bSuccess) { Op->SetError(Errors::Unknown()); } } Promise->EmplaceValue(); }; SaveGameSystem->SaveGameAsync( false , *Params.Filename , Services.Get<FAuthXbl>()->GetAccountInfoRegistry().Find(Params.LocalAccountId)->PlatformUserId , MakeShareable(new TArray<uint8>(Params.FileContents)) , Callback); return Future; }) .Then([this](TOnlineAsyncOp<FUserFileWriteFile>& Op) { const FUserFileWriteFile::Params& Params = Op.GetParams(); Op.SetResult({}); }) .Enqueue(GetSerialQueue())
233 Возвращает Op->GetHandle()
```

<a id="sym-538432"></a>

## UE::Online::FUserFileXbl::WriteFile::__anon3ee863810902

Plugins/Online/Microsoft/OnlineServicesXbl/Source/Private/Online/UserFileXbl.cpp, строка 185 · function

```
UE::Online::FUserFileXbl::WriteFile::__anon3ee863810902(TOnlineAsyncOp<FUserFileWriteFile>& Op)
```

Лямбда AST · строки 185–192

```
184 Захват лямбды — [this]
186 Объявляет — const FUserFileWriteFile::Params& Params = Op.GetParams();
188 Если (!Services.Get<FAuthXbl>()->IsLoggedIn(Params.LocalAccountId))
190   Вызывает Op.SetError(Errors::InvalidUser())
```

<a id="sym-538433"></a>

## UE::Online::FUserFileXbl::WriteFile::__anon3ee863810a02

Plugins/Online/Microsoft/OnlineServicesXbl/Source/Private/Online/UserFileXbl.cpp, строка 194 · function

```
UE::Online::FUserFileXbl::WriteFile::__anon3ee863810a02(TOnlineAsyncOp<FUserFileWriteFile>& Op)
```

Лямбда AST · строки 194–226

```
193 Захват лямбды — [this]
195 Объявляет — const FUserFileWriteFile::Params& Params = Op.GetParams();
196 Объявляет — ISaveGameSystem* SaveGameSystem = IPlatformFeaturesModule::Get().GetSaveGameSystem();
197 Объявляет — TSharedRef<TPromise<void>> Promise = MakeShared<TPromise<void>>();
198 Объявляет — TFuture<void> Future = Promise->GetFuture();
200 Если (!SaveGameSystem)
202   Вызывает Op.SetError(Errors::InvalidState())
203   Вызывает Promise->EmplaceValue()
204   Возвращает Future
206 Объявляет — auto Callback = [Promise, WeakOperation = TWeakPtr<TOnlineAsyncOp<FUserFileWriteFile>>(Op.AsShared())](const FString& Name, FPlatformUserId User, bool bSuccess) { TSharedPtr<TOnlineAsyncOp<FUserFileWriteFile>> Op = WeakOperation.Pin(); if (Op) { if (!bSuccess) { Op->SetError(Errors::Unknown()); } } Promise->EmplaceValue(); };
219 Вызывает SaveGameSystem->SaveGameAsync( false , *Params.Filename , Services.Get<FAuthXbl>()->GetAccountInfoRegistry().Find(Params.LocalAccountId)->PlatformUserId , MakeShareable(new TArray<uint8>(Params.FileContents)) , Callback)
225 Возвращает Future
```

<a id="sym-538434"></a>

## UE::Online::FUserFileXbl::WriteFile::__anon3ee863810a02::__anon3ee863810b02

Plugins/Online/Microsoft/OnlineServicesXbl/Source/Private/Online/UserFileXbl.cpp, строка 207 · function

```
UE::Online::FUserFileXbl::WriteFile::__anon3ee863810a02::__anon3ee863810b02(const FString& Name, FPlatformUserId User, bool bSuccess)
```

Лямбда AST · строки 207–217

```
206 Захват лямбды — [Promise, WeakOperation = TWeakPtr<TOnlineAsyncOp<FUserFileWriteFile>>(Op.AsShared())]
208 Объявляет — TSharedPtr<TOnlineAsyncOp<FUserFileWriteFile>> Op = WeakOperation.Pin();
209 Если (Op)
211   Если (!bSuccess)
213     Вызывает Op->SetError(Errors::Unknown())
216 Вызывает Promise->EmplaceValue()
```

<a id="sym-538435"></a>

## UE::Online::FUserFileXbl::WriteFile::__anon3ee863810c02

Plugins/Online/Microsoft/OnlineServicesXbl/Source/Private/Online/UserFileXbl.cpp, строка 228 · function

```
UE::Online::FUserFileXbl::WriteFile::__anon3ee863810c02(TOnlineAsyncOp<FUserFileWriteFile>& Op)
```

Лямбда AST · строки 228–231

```
227 Захват лямбды — [this]
229 Объявляет — const FUserFileWriteFile::Params& Params = Op.GetParams();
230 Вызывает Op.SetResult({})
```

<a id="sym-538436"></a>

## UE::Online::FUserFileXbl::DeleteFile

Plugins/Online/Microsoft/OnlineServicesXbl/Source/Private/Online/UserFileXbl.cpp, строка 237 · function

```
TOnlineAsyncOpHandle<FUserFileDeleteFile> UE::Online::FUserFileXbl::DeleteFile(FUserFileDeleteFile::Params && InParams)
```

AST · строки 237–296

```
239 Объявляет — TOnlineAsyncOpRef<FUserFileDeleteFile> Op = GetOp<FUserFileDeleteFile>(MoveTemp(InParams));
240 Объявляет — const FUserFileDeleteFile::Params& Params = Op->GetParams();
242 Если (Params.Filename.IsEmpty())
244   Вызывает Op->SetError(Errors::InvalidParams())
245   Возвращает Op->GetHandle()
248 Вызывает Op->Then([this](TOnlineAsyncOp<FUserFileDeleteFile>& Op) { const FUserFileDeleteFile::Params& Params = Op.GetParams(); if (!Services.Get<FAuthXbl>()->IsLoggedIn(Params.LocalAccountId)) { Op.SetError(Errors::InvalidUser()); } }) .Then([this](TOnlineAsyncOp<FUserFileDeleteFile>& Op) { const FUserFileDeleteFile::Params& Params = Op.GetParams(); ISaveGameSystem* SaveGameSystem = IPlatformFeaturesModule::Get().GetSaveGameSystem(); TSharedRef<TPromise<void>> Promise = MakeShared<TPromise<void>>(); TFuture<void> Future = Promise->GetFuture(); if (!SaveGameSystem) { Op.SetError(Errors::InvalidState()); Promise->EmplaceValue(); return Future; } auto Callback = [Promise, WeakOperation = TWeakPtr<TOnlineAsyncOp<FUserFileDeleteFile>>(Op.AsShared())](const FString& Name, FPlatformUserId User, bool bSuccess) { TSharedPtr<TOnlineAsyncOp<FUserFileDeleteFile>> Op = WeakOperation.Pin(); if (Op) { if (!bSuccess) { Op->SetError(Errors::Unknown()); } } Promise->EmplaceValue(); }; SaveGameSystem->DeleteGameAsync( false , *Params.Filename , Services.Get<FAuthXbl>()->GetAccountInfoRegistry().Find(Params.LocalAccountId)->PlatformUserId , Callback); return Future; }) .Then([this](TOnlineAsyncOp<FUserFileDeleteFile>& Op) { Op.SetResult({}); }) .Enqueue(GetSerialQueue())
295 Возвращает Op->GetHandle()
```

<a id="sym-538437"></a>

## UE::Online::FUserFileXbl::DeleteFile::__anon3ee863810d02

Plugins/Online/Microsoft/OnlineServicesXbl/Source/Private/Online/UserFileXbl.cpp, строка 249 · function

```
UE::Online::FUserFileXbl::DeleteFile::__anon3ee863810d02(TOnlineAsyncOp<FUserFileDeleteFile>& Op)
```

Лямбда AST · строки 249–256

```
248 Захват лямбды — [this]
250 Объявляет — const FUserFileDeleteFile::Params& Params = Op.GetParams();
252 Если (!Services.Get<FAuthXbl>()->IsLoggedIn(Params.LocalAccountId))
254   Вызывает Op.SetError(Errors::InvalidUser())
```

<a id="sym-538438"></a>

## UE::Online::FUserFileXbl::DeleteFile::__anon3ee863810e02

Plugins/Online/Microsoft/OnlineServicesXbl/Source/Private/Online/UserFileXbl.cpp, строка 258 · function

```
UE::Online::FUserFileXbl::DeleteFile::__anon3ee863810e02(TOnlineAsyncOp<FUserFileDeleteFile>& Op)
```

Лямбда AST · строки 258–289

```
257 Захват лямбды — [this]
259 Объявляет — const FUserFileDeleteFile::Params& Params = Op.GetParams();
260 Объявляет — ISaveGameSystem* SaveGameSystem = IPlatformFeaturesModule::Get().GetSaveGameSystem();
261 Объявляет — TSharedRef<TPromise<void>> Promise = MakeShared<TPromise<void>>();
262 Объявляет — TFuture<void> Future = Promise->GetFuture();
264 Если (!SaveGameSystem)
266   Вызывает Op.SetError(Errors::InvalidState())
267   Вызывает Promise->EmplaceValue()
268   Возвращает Future
270 Объявляет — auto Callback = [Promise, WeakOperation = TWeakPtr<TOnlineAsyncOp<FUserFileDeleteFile>>(Op.AsShared())](const FString& Name, FPlatformUserId User, bool bSuccess) { TSharedPtr<TOnlineAsyncOp<FUserFileDeleteFile>> Op = WeakOperation.Pin(); if (Op) { if (!bSuccess) { Op->SetError(Errors::Unknown()); } } Promise->EmplaceValue(); };
283 Вызывает SaveGameSystem->DeleteGameAsync( false , *Params.Filename , Services.Get<FAuthXbl>()->GetAccountInfoRegistry().Find(Params.LocalAccountId)->PlatformUserId , Callback)
288 Возвращает Future
```

<a id="sym-538439"></a>

## UE::Online::FUserFileXbl::DeleteFile::__anon3ee863810e02::__anon3ee863810f02

Plugins/Online/Microsoft/OnlineServicesXbl/Source/Private/Online/UserFileXbl.cpp, строка 271 · function

```
UE::Online::FUserFileXbl::DeleteFile::__anon3ee863810e02::__anon3ee863810f02(const FString& Name, FPlatformUserId User, bool bSuccess)
```

Лямбда AST · строки 271–281

```
270 Захват лямбды — [Promise, WeakOperation = TWeakPtr<TOnlineAsyncOp<FUserFileDeleteFile>>(Op.AsShared())]
272 Объявляет — TSharedPtr<TOnlineAsyncOp<FUserFileDeleteFile>> Op = WeakOperation.Pin();
273 Если (Op)
275   Если (!bSuccess)
277     Вызывает Op->SetError(Errors::Unknown())
280 Вызывает Promise->EmplaceValue()
```

<a id="sym-538440"></a>

## UE::Online::FUserFileXbl::DeleteFile::__anon3ee863811002

Plugins/Online/Microsoft/OnlineServicesXbl/Source/Private/Online/UserFileXbl.cpp, строка 291 · function

```
UE::Online::FUserFileXbl::DeleteFile::__anon3ee863811002(TOnlineAsyncOp<FUserFileDeleteFile>& Op)
```

Лямбда AST · строки 291–293

```
290 Захват лямбды — [this]
292 Вызывает Op.SetResult({})
```

<a id="sym-538441"></a>

## UE::Online::FUserInfoXbl::QueryUserInfo

Plugins/Online/Microsoft/OnlineServicesXbl/Source/Private/Online/UserInfoXbl.cpp, строка 18 · function

```
TOnlineAsyncOpHandle<FQueryUserInfo> UE::Online::FUserInfoXbl::QueryUserInfo(FQueryUserInfo::Params && InParams)
```

AST · строки 18–111

```
20 Объявляет — TOnlineAsyncOpRef<FQueryUserInfo> Op = GetJoinableOp<FQueryUserInfo>(MoveTemp(InParams));
21 Если (!Op->IsReady())
23   Объявляет — const FQueryUserInfo::Params& Params = Op->GetParams();
24   Если (Params.AccountIds.IsEmpty())
26     Вызывает Op->SetError(Errors::InvalidParams())
27     Возвращает Op->GetHandle()
30   Вызывает Op->Then([this](TOnlineAsyncOp<FQueryUserInfo>& Op) { TSharedRef<TPromise<void>> Promise = MakeShared<TPromise<void>>(); TFuture<void> Future = Promise->GetFuture(); TSharedRef<FGDKAsyncBlock> AsyncBlock = MakeShared<FGDKAsyncBlock>(nullptr, [Promise](class FGDKAsyncBlock*) { Promise->EmplaceValue(); }); // Capture async block on operation. Op.Data.Set<TSharedRef<FGDKAsyncBlock>>(UE_XBL_ASYNC_BLOCK_KEY_NAME, AsyncBlock); const FQueryUserInfo::Params& Params = Op.GetParams(); TArray<uint64> XUIDs; for (const FAccountId& TargetAccountId : Params.AccountIds) { if (uint64 XUID = FOnlineAccountIdRegistryXbl::Get().Find(TargetAccountId)) { XUIDs.Add(XUID); } else { UE_LOGF(LogOnlineServices, Verbose, "[%s]: No XUIDs for local users  %ls", __FUNCTION__, *ToString(TargetAccountId)); } } if (XUIDs.IsEmpty()) { Op.SetError(Errors::NotLoggedIn()); Promise->EmplaceValue(); UE_LOGF(LogOnlineServices, Warning, "[%s]: No XUIDs for local users.", __FUNCTION__); } FGDKContextHandle GDKContext = static_cast<FOnlineServicesXbl&>(Services).ContextManager->GetGDKContext(FOnlineAccountIdRegistryXbl::Get().Find(Params.LocalAccountId)); HRESULT Result = XblProfileGetUserProfilesAsync(GDKContext, XUIDs.GetData(), XUIDs.Num(), *AsyncBlock); if (FAILED(Result)) { FOnlineError Error = Errors::FromHRESULT(Result); Op.SetError(MoveTemp(Error)); Promise->EmplaceValue(); UE_LOGF(LogOnlineServices, Warning, "[%s]: Failed to request user profiles. Error %ls", __FUNCTION__, *Error.GetLogString()); } return Future; }).Then([this](TOnlineAsyncOp<FQueryUserInfo>& Op) { const TSharedRef<FGDKAsyncBlock>& AsyncBlock = GetOpDataChecked<TSharedRef<FGDKAsyncBlock>>(Op, UE_XBL_ASYNC_BLOCK_KEY_NAME); size_t NumProfiles = 0; HRESULT Result = XblProfileGetUserProfilesResultCount(*AsyncBlock, &NumProfiles); if (FAILED(Result)) { FOnlineError Error = Errors::FromHRESULT(Result); Op.SetError(MoveTemp(Error)); UE_LOGF(LogOnlineServices, Warning, "[%s]: Failed to get user profiles count. Error %ls", __FUNCTION__, *Error.GetLogString()); return; } TArray<XblUserProfile> UserProfiles; UserProfiles.Reserve(NumProfiles); Result = XblProfileGetUserProfilesResult(*AsyncBlock, NumProfiles, UserProfiles.GetData()); if (FAILED(Result)) { FOnlineError Error = Errors::FromHRESULT(Result); Op.SetError(MoveTemp(Error)); UE_LOGF(LogOnlineServices, Warning, "[%s]: Failed to get user profiles. Error %ls", __FUNCTION__, *Error.GetLogString()); return; } UserProfiles.SetNum(NumProfiles); for (XblUserProfile& Profile : UserProfiles) { TSharedRef<XblUserProfile> NewUser = MakeShared<XblUserProfile>(MoveTemp(Profile)); UserProfileCache.Add(Profile.xboxUserId, NewUser); } Op.SetResult(FQueryUserInfo::Result{ }); })
108   Вызывает Op->Enqueue(Services.GetParallelQueue())
110 Возвращает Op->GetHandle()
```

<a id="sym-538442"></a>

## UE::Online::FUserInfoXbl::QueryUserInfo::__anon62db03ad0102

Plugins/Online/Microsoft/OnlineServicesXbl/Source/Private/Online/UserInfoXbl.cpp, строка 31 · function

```
UE::Online::FUserInfoXbl::QueryUserInfo::__anon62db03ad0102(TOnlineAsyncOp<FQueryUserInfo>& Op)
```

Лямбда AST · строки 31–75

```
30 Захват лямбды — [this]
32 Объявляет — TSharedRef<TPromise<void>> Promise = MakeShared<TPromise<void>>();
33 Объявляет — TFuture<void> Future = Promise->GetFuture();
35 Объявляет — TSharedRef<FGDKAsyncBlock> AsyncBlock = MakeShared<FGDKAsyncBlock>(nullptr, [Promise](class FGDKAsyncBlock*) { Promise->EmplaceValue(); });
40 Вызывает Op.Data.Set<TSharedRef<FGDKAsyncBlock>>(UE_XBL_ASYNC_BLOCK_KEY_NAME, AsyncBlock)
42 Объявляет — const FQueryUserInfo::Params& Params = Op.GetParams();
44 Объявляет — TArray<uint64> XUIDs;
45 Перебор — for (const FAccountId& TargetAccountId : Params.AccountIds)
47   Если (uint64 XUID = FOnlineAccountIdRegistryXbl::Get().Find(TargetAccountId))
49     Вызывает XUIDs.Add(XUID)
51   Иначе
53     Вызывает UE_LOGF(LogOnlineServices, Verbose, "[%s]: No XUIDs for local users  %ls", __FUNCTION__, *ToString(TargetAccountId))
57 Если (XUIDs.IsEmpty())
59   Вызывает Op.SetError(Errors::NotLoggedIn())
60   Вызывает Promise->EmplaceValue()
61   Вызывает UE_LOGF(LogOnlineServices, Warning, "[%s]: No XUIDs for local users.", __FUNCTION__)
64 Объявляет — FGDKContextHandle GDKContext = static_cast<FOnlineServicesXbl&>(Services).ContextManager->GetGDKContext(FOnlineAccountIdRegistryXbl::Get().Find(Params.LocalAccountId));
65 Объявляет — HRESULT Result = XblProfileGetUserProfilesAsync(GDKContext, XUIDs.GetData(), XUIDs.Num(), *AsyncBlock);
66 Если (FAILED(Result))
68   Объявляет — FOnlineError Error = Errors::FromHRESULT(Result);
69   Вызывает Op.SetError(MoveTemp(Error))
70   Вызывает Promise->EmplaceValue()
71   Вызывает UE_LOGF(LogOnlineServices, Warning, "[%s]: Failed to request user profiles. Error %ls", __FUNCTION__, *Error.GetLogString())
74 Возвращает Future
```

<a id="sym-538443"></a>

## UE::Online::FUserInfoXbl::QueryUserInfo::__anon62db03ad0102::__anon62db03ad0202

Plugins/Online/Microsoft/OnlineServicesXbl/Source/Private/Online/UserInfoXbl.cpp, строка 36 · function

```
UE::Online::FUserInfoXbl::QueryUserInfo::__anon62db03ad0102::__anon62db03ad0202(class FGDKAsyncBlock*)
```

Лямбда AST · строки 36–38

```
35 Захват лямбды — [Promise]
37 Вызывает Promise->EmplaceValue()
```

<a id="sym-538444"></a>

## UE::Online::FUserInfoXbl::QueryUserInfo::__anon62db03ad0302

Plugins/Online/Microsoft/OnlineServicesXbl/Source/Private/Online/UserInfoXbl.cpp, строка 76 · function

```
UE::Online::FUserInfoXbl::QueryUserInfo::__anon62db03ad0302(TOnlineAsyncOp<FQueryUserInfo>& Op)
```

Лямбда AST · строки 76–106

```
75 Захват лямбды — [this]
77 Объявляет — const TSharedRef<FGDKAsyncBlock>& AsyncBlock = GetOpDataChecked<TSharedRef<FGDKAsyncBlock>>(Op, UE_XBL_ASYNC_BLOCK_KEY_NAME);
78 Объявляет — size_t NumProfiles = 0;
79 Объявляет — HRESULT Result = XblProfileGetUserProfilesResultCount(*AsyncBlock, &NumProfiles);
80 Если (FAILED(Result))
82   Объявляет — FOnlineError Error = Errors::FromHRESULT(Result);
83   Вызывает Op.SetError(MoveTemp(Error))
84   Вызывает UE_LOGF(LogOnlineServices, Warning, "[%s]: Failed to get user profiles count. Error %ls", __FUNCTION__, *Error.GetLogString())
85   Завершает вызов без значения
87 Объявляет — TArray<XblUserProfile> UserProfiles;
88 Вызывает UserProfiles.Reserve(NumProfiles)
89 Записывает в Result значение XblProfileGetUserProfilesResult(*AsyncBlock, NumProfiles, UserProfiles.GetData())
90 Если (FAILED(Result))
92   Объявляет — FOnlineError Error = Errors::FromHRESULT(Result);
93   Вызывает Op.SetError(MoveTemp(Error))
94   Вызывает UE_LOGF(LogOnlineServices, Warning, "[%s]: Failed to get user profiles. Error %ls", __FUNCTION__, *Error.GetLogString())
95   Завершает вызов без значения
97 Вызывает UserProfiles.SetNum(NumProfiles)
99 Перебор — for (XblUserProfile& Profile : UserProfiles)
101   Объявляет — TSharedRef<XblUserProfile> NewUser = MakeShared<XblUserProfile>(MoveTemp(Profile));
102   Вызывает UserProfileCache.Add(Profile.xboxUserId, NewUser)
104 Вызывает Op.SetResult(FQueryUserInfo::Result{ })
```

<a id="sym-538445"></a>

## UE::Online::FUserInfoXbl::GetUserInfo

Plugins/Online/Microsoft/OnlineServicesXbl/Source/Private/Online/UserInfoXbl.cpp, строка 113 · function

```
TOnlineResult<FGetUserInfo> UE::Online::FUserInfoXbl::GetUserInfo(FGetUserInfo::Params && Params)
```

AST · строки 113–139

```
115 Если (!Services.Get<FAuthXbl>()->IsLoggedIn(Params.LocalAccountId))
117   Возвращает TOnlineResult<FGetUserInfo>(Errors::NotLoggedIn())
120 Если (uint64 XUID = FOnlineAccountIdRegistryXbl::Get().Find(Params.AccountId))
122   Если (TSharedPtr<XblUserProfile>* Profile = UserProfileCache.Find(XUID))
124     Объявляет — TSharedPtr<FAccountInfoXbl> AccountInfo = static_cast<const FAccountInfoRegistryXbl&>(Services.Get<FAuthXbl>()->GetAccountInfoRegistry()).Find(Params.AccountId);
125     Если (AccountInfo.IsValid())
127       Объявляет — TSharedRef<FUserInfo> UserInfo = MakeShared<FUserInfo>();
128       Записывает в UserInfo->AccountId значение Params.AccountId
129       Записывает в UserInfo->DisplayName значение IGDKRuntimeModule::Get().GetGamertag(AccountInfo->UserHandle)
130       Возвращает TOnlineResult<FGetUserInfo>({ UserInfo })
133   Возвращает TOnlineResult<FGetUserInfo>(Errors::NotFound())
135 Иначе
137   Возвращает TOnlineResult<FGetUserInfo>(Errors::InvalidUser())
```

<a id="sym-538446"></a>

## UE::Online::FUserInfoXbl::QueryUserAvatar

Plugins/Online/Microsoft/OnlineServicesXbl/Source/Private/Online/UserInfoXbl.cpp, строка 141 · function

```
TOnlineAsyncOpHandle<FQueryUserAvatar> UE::Online::FUserInfoXbl::QueryUserAvatar(FQueryUserAvatar::Params && InParams)
```

AST · строки 141–178

```
143 Объявляет — TOnlineAsyncOpRef<FQueryUserAvatar> Op = GetJoinableOp<FQueryUserAvatar>(MoveTemp(InParams));
145 Если (!Op->IsReady())
147   Объявляет — const FQueryUserAvatar::Params& Params = Op->GetParams();
148   Если (Params.AccountIds.IsEmpty())
150     Вызывает Op->SetError(Errors::InvalidParams())
151     Возвращает Op->GetHandle()
154   Вызывает Op->Then([this](TOnlineAsyncOp<FQueryUserAvatar>& Op) { const FQueryUserAvatar::Params& Params = Op.GetParams(); FQueryUserInfo::Params InfoParams; InfoParams.LocalAccountId = Params.LocalAccountId; InfoParams.AccountIds = Params.AccountIds; UE::Online::TOnlineAsyncOpHandle<FQueryUserInfo> Infohandle = QueryUserInfo(MoveTemp(InfoParams)); Infohandle.OnComplete(this,[&Op](const TOnlineResult<FQueryUserInfo>& InfoResult) mutable { if(InfoResult.IsError()) { Op.SetError(FOnlineError(InfoResult.GetErrorValue())); } else { Op.SetResult(FQueryUserAvatar::Result{}); } }); })
174   Вызывает Op->Enqueue(Services.GetParallelQueue())
177 Возвращает Op->GetHandle()
```

<a id="sym-538447"></a>

## UE::Online::FUserInfoXbl::QueryUserAvatar::__anon62db03ad0402

Plugins/Online/Microsoft/OnlineServicesXbl/Source/Private/Online/UserInfoXbl.cpp, строка 155 · function

```
UE::Online::FUserInfoXbl::QueryUserAvatar::__anon62db03ad0402(TOnlineAsyncOp<FQueryUserAvatar>& Op)
```

Лямбда AST · строки 155–173

```
154 Захват лямбды — [this]
156 Объявляет — const FQueryUserAvatar::Params& Params = Op.GetParams();
157 Объявляет — FQueryUserInfo::Params InfoParams;
158 Записывает в InfoParams.LocalAccountId значение Params.LocalAccountId
159 Записывает в InfoParams.AccountIds значение Params.AccountIds
160 Объявляет — UE::Online::TOnlineAsyncOpHandle<FQueryUserInfo> Infohandle = QueryUserInfo(MoveTemp(InfoParams));
162 Вызывает Infohandle.OnComplete(this,[&Op](const TOnlineResult<FQueryUserInfo>& InfoResult) mutable { if(InfoResult.IsError()) { Op.SetError(FOnlineError(InfoResult.GetErrorValue())); } else { Op.SetResult(FQueryUserAvatar::Result{}); } })
```

<a id="sym-538448"></a>

## UE::Online::FUserInfoXbl::QueryUserAvatar::__anon62db03ad0402::__anon62db03ad0502

Plugins/Online/Microsoft/OnlineServicesXbl/Source/Private/Online/UserInfoXbl.cpp, строка 163 · function

```
UE::Online::FUserInfoXbl::QueryUserAvatar::__anon62db03ad0402::__anon62db03ad0502(const TOnlineResult<FQueryUserInfo>& InfoResult)
```

Лямбда AST · строки 163–172

```
162 Захват лямбды — [&Op]
164 Если (InfoResult.IsError())
166   Вызывает Op.SetError(FOnlineError(InfoResult.GetErrorValue()))
168 Иначе
170   Вызывает Op.SetResult(FQueryUserAvatar::Result{})
```

<a id="sym-538449"></a>

## UE::Online::FUserInfoXbl::GetUserAvatar

Plugins/Online/Microsoft/OnlineServicesXbl/Source/Private/Online/UserInfoXbl.cpp, строка 180 · function

```
TOnlineResult<FGetUserAvatar> UE::Online::FUserInfoXbl::GetUserAvatar(FGetUserAvatar::Params && Params)
```

AST · строки 180–199

```
182 Если (!Services.Get<FAuthXbl>()->IsLoggedIn(Params.LocalAccountId))
184   Возвращает TOnlineResult<FGetUserAvatar>(Errors::NotLoggedIn())
187 Если (uint64 XUID = FOnlineAccountIdRegistryXbl::Get().Find(Params.AccountId))
189   Если (TSharedPtr<XblUserProfile>* Profile = UserProfileCache.Find(XUID))
191     Возвращает TOnlineResult<FGetUserAvatar>({ FString(UTF8_TO_TCHAR(Profile->Get()->gameDisplayPictureResizeUri))})
193   Возвращает TOnlineResult<FGetUserAvatar>(Errors::NotFound())
195 Иначе
197   Возвращает TOnlineResult<FGetUserAvatar>(Errors::InvalidUser())
```

<a id="sym-538450"></a>

## UE::Online::FUserInfoXbl::ShowUserProfile

Plugins/Online/Microsoft/OnlineServicesXbl/Source/Private/Online/UserInfoXbl.cpp, строка 201 · function

```
TOnlineAsyncOpHandle<FShowUserProfile> UE::Online::FUserInfoXbl::ShowUserProfile(FShowUserProfile::Params && Params)
```

AST · строки 201–240

```
203 Объявляет — TOnlineAsyncOpRef<FShowUserProfile> Operation = GetOp<FShowUserProfile>(MoveTemp(Params));
205 Объявляет — TUniquePtr<FGDKAsyncBlock> AsyncBlock = MakeUnique<FGDKAsyncBlock>(nullptr, [](FGDKAsyncBlock* AsyncBlock) { delete AsyncBlock; //we don't care about the result. });
211 Объявляет — uint64 TargetXUID = FOnlineAccountIdRegistryXbl::Get().Find(Params.AccountId);
212 Объявляет — uint64 LocalXUID = FOnlineAccountIdRegistryXbl::Get().Find(Params.LocalAccountId);
214 Объявляет — FGDKUserHandle UserHandle = IGDKRuntimeModule::Get().GetUserHandleByXUserId(LocalXUID);
215 Если (!UserHandle.IsValid())
217   Вызывает Operation->SetError(Errors::InvalidUser())
220 Если (TargetXUID==0 || LocalXUID==0)
222   Вызывает Operation->SetError(Errors::InvalidParams())
225 Объявляет — HRESULT Result = XGameUiShowPlayerProfileCardAsync(AsyncBlock->GetInnerBlockForGDKAPI(), UserHandle, TargetXUID);
226 Если (Result != S_OK)
228   Вызывает AsyncBlock.Reset()
229   Объявляет — FOnlineError Error = Errors::FromHRESULT(Result);
230   Вызывает UE_LOGF(LogOnlineServices, Warning, "[%s]: Failed to show UI. Error %ls", __FUNCTION__, *Error.GetLogString())
231   Вызывает Operation->SetError(MoveTemp(Error))
233 Иначе
235   Операция — (void)AsyncBlock.Release()
236   Вызывает Operation->SetResult(FShowUserProfile::Result{})
239 Возвращает Operation->GetHandle()
```

<a id="sym-538451"></a>

## UE::Online::FUserInfoXbl::ShowUserProfile::__anon62db03ad0602

Plugins/Online/Microsoft/OnlineServicesXbl/Source/Private/Online/UserInfoXbl.cpp, строка 206 · function

```
UE::Online::FUserInfoXbl::ShowUserProfile::__anon62db03ad0602(FGDKAsyncBlock* AsyncBlock)
```

Лямбда AST · строки 206–209

```
205 Захват лямбды — []
207 Операция — delete AsyncBlock
```

<a id="sym-538452"></a>

## UE::Online::FAchievementsXbl::Initialize

Plugins/Online/Microsoft/OnlineServicesXbl/Source/Public/Online/AchievementsXbl.h, строка 56 · prototype

```
void UE::Online::FAchievementsXbl::Initialize()
```

[Разбор связанной реализации](symbols-0539.md#sym-538187)

<a id="sym-538453"></a>

## UE::Online::FAchievementsXbl::PreShutdown

Plugins/Online/Microsoft/OnlineServicesXbl/Source/Public/Online/AchievementsXbl.h, строка 57 · prototype

```
void UE::Online::FAchievementsXbl::PreShutdown()
```

[Разбор связанной реализации](symbols-0539.md#sym-538188)

<a id="sym-538454"></a>

## UE::Online::FAchievementsXbl::QueryAchievementDefinitions

Plugins/Online/Microsoft/OnlineServicesXbl/Source/Public/Online/AchievementsXbl.h, строка 60 · prototype

```
TOnlineAsyncOpHandle<FQueryAchievementDefinitions> UE::Online::FAchievementsXbl::QueryAchievementDefinitions(FQueryAchievementDefinitions::Params && Params)
```

[Разбор связанной реализации](symbols-0539.md#sym-538195)

Комментарий исходника

```
IAchievements
```

<a id="sym-538455"></a>

## UE::Online::FAchievementsXbl::GetAchievementIds

Plugins/Online/Microsoft/OnlineServicesXbl/Source/Public/Online/AchievementsXbl.h, строка 61 · prototype

```
TOnlineResult<FGetAchievementIds> UE::Online::FAchievementsXbl::GetAchievementIds(FGetAchievementIds::Params && Params)
```

[Разбор связанной реализации](symbols-0539.md#sym-538206)

<a id="sym-538456"></a>

## UE::Online::FAchievementsXbl::GetAchievementDefinition

Plugins/Online/Microsoft/OnlineServicesXbl/Source/Public/Online/AchievementsXbl.h, строка 62 · prototype

```
TOnlineResult<FGetAchievementDefinition> UE::Online::FAchievementsXbl::GetAchievementDefinition(FGetAchievementDefinition::Params && Params)
```

[Разбор связанной реализации](symbols-0539.md#sym-538207)

<a id="sym-538457"></a>

## UE::Online::FAchievementsXbl::QueryAchievementStates

Plugins/Online/Microsoft/OnlineServicesXbl/Source/Public/Online/AchievementsXbl.h, строка 63 · prototype

```
TOnlineAsyncOpHandle<FQueryAchievementStates> UE::Online::FAchievementsXbl::QueryAchievementStates(FQueryAchievementStates::Params && Params)
```

[Разбор связанной реализации](symbols-0539.md#sym-538198)

<a id="sym-538458"></a>

## UE::Online::FAchievementsXbl::GetAchievementState

Plugins/Online/Microsoft/OnlineServicesXbl/Source/Public/Online/AchievementsXbl.h, строка 64 · prototype

```
TOnlineResult<FGetAchievementState> UE::Online::FAchievementsXbl::GetAchievementState(FGetAchievementState::Params && Params) const
```

[Разбор связанной реализации](symbols-0539.md#sym-538208)

<a id="sym-538459"></a>

## UE::Online::FAchievementsXbl::UnlockAchievements

Plugins/Online/Microsoft/OnlineServicesXbl/Source/Public/Online/AchievementsXbl.h, строка 65 · prototype

```
TOnlineAsyncOpHandle<FUnlockAchievements> UE::Online::FAchievementsXbl::UnlockAchievements(FUnlockAchievements::Params && Params)
```

[Разбор связанной реализации](symbols-0539.md#sym-538191)

<a id="sym-538460"></a>

## UE::Online::FAchievementsXbl::AchievementUnlockNotificationHandler

Plugins/Online/Microsoft/OnlineServicesXbl/Source/Public/Online/AchievementsXbl.h, строка 68 · prototype

```
void UE::Online::FAchievementsXbl::AchievementUnlockNotificationHandler(const FAchievementUpdate & Update)
```

[Разбор связанной реализации](symbols-0539.md#sym-538190)

<a id="sym-538461"></a>

## UE::Online::FAchievementsXbl::GetAchievementNameFromId

Plugins/Online/Microsoft/OnlineServicesXbl/Source/Public/Online/AchievementsXbl.h, строка 72 · prototype

```
const FString & UE::Online::FAchievementsXbl::GetAchievementNameFromId(int32 AchievementId)
```

[Разбор связанной реализации](symbols-0539.md#sym-538202)

<a id="sym-538462"></a>

## UE::Online::FAchievementsXbl::GetAchievementIdFromName

Plugins/Online/Microsoft/OnlineServicesXbl/Source/Public/Online/AchievementsXbl.h, строка 73 · prototype

```
int32 UE::Online::FAchievementsXbl::GetAchievementIdFromName(const FString & AchievementName)
```

[Разбор связанной реализации](symbols-0539.md#sym-538203)

<a id="sym-538463"></a>

## UE::Online::FAchievementsXbl::GetAchievementEventName

Plugins/Online/Microsoft/OnlineServicesXbl/Source/Public/Online/AchievementsXbl.h, строка 74 · prototype

```
const FString & UE::Online::FAchievementsXbl::GetAchievementEventName()
```

[Разбор связанной реализации](symbols-0539.md#sym-538204)

<a id="sym-538464"></a>

## UE::Online::FAchievementsXbl::LoadAndInitFromJsonConfig

Plugins/Online/Microsoft/OnlineServicesXbl/Source/Public/Online/AchievementsXbl.h, строка 75 · prototype

```
bool UE::Online::FAchievementsXbl::LoadAndInitFromJsonConfig(const TCHAR * JsonConfigName)
```

[Разбор связанной реализации](symbols-0539.md#sym-538205)

<a id="sym-538465"></a>

## UE::Online::FOnlineAccountIdRegistryXbl::Get

Plugins/Online/Microsoft/OnlineServicesXbl/Source/Public/Online/AuthXbl.h, строка 29 · prototype

```
FOnlineAccountIdRegistryXbl & UE::Online::FOnlineAccountIdRegistryXbl::Get()
```

[Разбор связанной реализации](symbols-0539.md#sym-538229)

<a id="sym-538466"></a>

## UE::Online::FOnlineAccountIdRegistryXbl::Find

Plugins/Online/Microsoft/OnlineServicesXbl/Source/Public/Online/AuthXbl.h, строка 31 · prototype

```
FAccountId UE::Online::FOnlineAccountIdRegistryXbl::Find(const uint64 XUID) const
```

[Разбор связанной реализации](symbols-0539.md#sym-538230)

<a id="sym-538467"></a>

## UE::Online::FOnlineAccountIdRegistryXbl::FindOrAddAccountId

Plugins/Online/Microsoft/OnlineServicesXbl/Source/Public/Online/AuthXbl.h, строка 32 · prototype

```
FAccountId UE::Online::FOnlineAccountIdRegistryXbl::FindOrAddAccountId(const uint64 XUID)
```

[Разбор связанной реализации](symbols-0539.md#sym-538234)

<a id="sym-538468"></a>

## UE::Online::FOnlineAccountIdRegistryXbl::Find

Plugins/Online/Microsoft/OnlineServicesXbl/Source/Public/Online/AuthXbl.h, строка 34 · prototype

```
uint64 UE::Online::FOnlineAccountIdRegistryXbl::Find(const FAccountId & AccountId) const
```

[Разбор связанной реализации](symbols-0539.md#sym-538231)

<a id="sym-538469"></a>

## UE::Online::FOnlineAccountIdRegistryXbl::ToString

Plugins/Online/Microsoft/OnlineServicesXbl/Source/Public/Online/AuthXbl.h, строка 37 · prototype

```
FString UE::Online::FOnlineAccountIdRegistryXbl::ToString(const FAccountId & AccountId) const
```

[Разбор связанной реализации](symbols-0539.md#sym-538235)

Комментарий исходника

```
Begin IOnlineAccountIdRegistry
```

<a id="sym-538470"></a>

## UE::Online::FOnlineAccountIdRegistryXbl::ToLogString

Plugins/Online/Microsoft/OnlineServicesXbl/Source/Public/Online/AuthXbl.h, строка 38 · prototype

```
FString UE::Online::FOnlineAccountIdRegistryXbl::ToLogString(const FAccountId & AccountId) const
```

[Разбор связанной реализации](symbols-0539.md#sym-538236)

<a id="sym-538471"></a>

## UE::Online::FOnlineAccountIdRegistryXbl::ToReplicationData

Plugins/Online/Microsoft/OnlineServicesXbl/Source/Public/Online/AuthXbl.h, строка 39 · prototype

```
TArray<uint8> UE::Online::FOnlineAccountIdRegistryXbl::ToReplicationData(const FAccountId & AccountId) const
```

[Разбор связанной реализации](symbols-0539.md#sym-538237)

<a id="sym-538472"></a>

## UE::Online::FOnlineAccountIdRegistryXbl::FromReplicationData

Plugins/Online/Microsoft/OnlineServicesXbl/Source/Public/Online/AuthXbl.h, строка 40 · prototype

```
FAccountId UE::Online::FOnlineAccountIdRegistryXbl::FromReplicationData(const TArray<uint8> & ReplicationString)
```

[Разбор связанной реализации](symbols-0539.md#sym-538238)

<a id="sym-538473"></a>

## UE::Online::FOnlineAccountIdRegistryXbl::FromStringData

Plugins/Online/Microsoft/OnlineServicesXbl/Source/Public/Online/AuthXbl.h, строка 41 · prototype

```
FAccountId UE::Online::FOnlineAccountIdRegistryXbl::FromStringData(const FString & StringData)
```

[Разбор связанной реализации](symbols-0539.md#sym-538239)

<a id="sym-538474"></a>

## UE::Online::FOnlineAccountIdRegistryXbl::~FOnlineAccountIdRegistryXbl

Plugins/Online/Microsoft/OnlineServicesXbl/Source/Public/Online/AuthXbl.h, строка 44 · prototype

```
UE::Online::FOnlineAccountIdRegistryXbl::~FOnlineAccountIdRegistryXbl()
```

Явное объявление · строки 44–44

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-538475"></a>

## UE::Online::FOnlineAccountIdRegistryXbl::FindNoLock

Plugins/Online/Microsoft/OnlineServicesXbl/Source/Public/Online/AuthXbl.h, строка 48 · prototype

```
const FOnlineAccountIdXbl * UE::Online::FOnlineAccountIdRegistryXbl::FindNoLock(const FAccountId & AccountId) const
```

[Разбор связанной реализации](symbols-0539.md#sym-538232)

Комментарий исходника

```
Retrieve an entry with no lock. For internal use only.
```

<a id="sym-538476"></a>

## UE::Online::FOnlineAccountIdRegistryXbl::FindNoLock

Plugins/Online/Microsoft/OnlineServicesXbl/Source/Public/Online/AuthXbl.h, строка 49 · prototype

```
const FOnlineAccountIdXbl * UE::Online::FOnlineAccountIdRegistryXbl::FindNoLock(const uint64 XUID) const
```

[Разбор связанной реализации](symbols-0539.md#sym-538233)

<a id="sym-538477"></a>

## UE::Online::FAccountInfoRegistryXbl::~FAccountInfoRegistryXbl

Plugins/Online/Microsoft/OnlineServicesXbl/Source/Public/Online/AuthXbl.h, строка 67 · prototype

```
UE::Online::FAccountInfoRegistryXbl::~FAccountInfoRegistryXbl()
```

Явное объявление · строки 67–67

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-538478"></a>

## UE::Online::FAccountInfoRegistryXbl::FindOrCreate

Plugins/Online/Microsoft/OnlineServicesXbl/Source/Public/Online/AuthXbl.h, строка 69 · prototype

```
TSharedPtr<FAccountInfoXbl> UE::Online::FAccountInfoRegistryXbl::FindOrCreate(FPlatformUserId PlatformUserId,FOnlineServicesXbl & Service)
```

[Разбор связанной реализации](symbols-0539.md#sym-538209)

<a id="sym-538479"></a>

## UE::Online::FAccountInfoRegistryXbl::Find

Plugins/Online/Microsoft/OnlineServicesXbl/Source/Public/Online/AuthXbl.h, строка 70 · prototype

```
TSharedPtr<FAccountInfoXbl> UE::Online::FAccountInfoRegistryXbl::Find(FPlatformUserId PlatformUserId) const
```

[Разбор связанной реализации](symbols-0539.md#sym-538210)

<a id="sym-538480"></a>

## UE::Online::FAccountInfoRegistryXbl::Find

Plugins/Online/Microsoft/OnlineServicesXbl/Source/Public/Online/AuthXbl.h, строка 71 · prototype

```
TSharedPtr<FAccountInfoXbl> UE::Online::FAccountInfoRegistryXbl::Find(FAccountId AccountIdHandle) const
```

[Разбор связанной реализации](symbols-0539.md#sym-538211)

<a id="sym-538481"></a>

## UE::Online::FAccountInfoRegistryXbl::Register

Plugins/Online/Microsoft/OnlineServicesXbl/Source/Public/Online/AuthXbl.h, строка 73 · prototype

```
void UE::Online::FAccountInfoRegistryXbl::Register(const TSharedRef<FAccountInfoXbl> & UserAuthData)
```

[Разбор связанной реализации](symbols-0539.md#sym-538212)

<a id="sym-538482"></a>

## UE::Online::FAccountInfoRegistryXbl::Unregister

Plugins/Online/Microsoft/OnlineServicesXbl/Source/Public/Online/AuthXbl.h, строка 74 · prototype

```
void UE::Online::FAccountInfoRegistryXbl::Unregister(FAccountId AccountId)
```

[Разбор связанной реализации](symbols-0539.md#sym-538213)

<a id="sym-538483"></a>

## UE::Online::FAuthXbl::FAuthXbl

Plugins/Online/Microsoft/OnlineServicesXbl/Source/Public/Online/AuthXbl.h, строка 82 · prototype

```
UE::Online::FAuthXbl::FAuthXbl(FOnlineServicesXbl & InOwningSubsystem)
```

[Разбор связанной реализации](symbols-0539.md#sym-538214)

<a id="sym-538484"></a>

## UE::Online::FAuthXbl::Initialize

Plugins/Online/Microsoft/OnlineServicesXbl/Source/Public/Online/AuthXbl.h, строка 83 · prototype

```
void UE::Online::FAuthXbl::Initialize()
```

[Разбор связанной реализации](symbols-0539.md#sym-538215)

<a id="sym-538485"></a>

## UE::Online::FAuthXbl::PreShutdown

Plugins/Online/Microsoft/OnlineServicesXbl/Source/Public/Online/AuthXbl.h, строка 84 · prototype

```
void UE::Online::FAuthXbl::PreShutdown()
```

[Разбор связанной реализации](symbols-0539.md#sym-538216)

<a id="sym-538486"></a>

## UE::Online::FAuthXbl::Login

Plugins/Online/Microsoft/OnlineServicesXbl/Source/Public/Online/AuthXbl.h, строка 87 · prototype

```
TOnlineAsyncOpHandle<FAuthLogin> UE::Online::FAuthXbl::Login(FAuthLogin::Params && Params)
```

[Разбор связанной реализации](symbols-0539.md#sym-538217)

Комментарий исходника

```
Begin IAuth
```

<a id="sym-538487"></a>

## UE::Online::FAuthXbl::QueryExternalAuthToken

Plugins/Online/Microsoft/OnlineServicesXbl/Source/Public/Online/AuthXbl.h, строка 88 · prototype

```
TOnlineAsyncOpHandle<FAuthQueryExternalAuthToken> UE::Online::FAuthXbl::QueryExternalAuthToken(FAuthQueryExternalAuthToken::Params && Params)
```

[Разбор связанной реализации](symbols-0539.md#sym-538218)

<a id="sym-538488"></a>

## UE::Online::FAuthXbl::GetAccountInfoRegistry

Plugins/Online/Microsoft/OnlineServicesXbl/Source/Public/Online/AuthXbl.h, строка 92 · prototype

```
const FAccountInfoRegistry & UE::Online::FAuthXbl::GetAccountInfoRegistry() const
```

[Разбор связанной реализации](symbols-0539.md#sym-538224)

<a id="sym-538489"></a>

## UE::Online::FAuthXbl::InitializeUsers

Plugins/Online/Microsoft/OnlineServicesXbl/Source/Public/Online/AuthXbl.h, строка 95 · prototype

```
void UE::Online::FAuthXbl::InitializeUsers()
```

[Разбор связанной реализации](symbols-0539.md#sym-538225)

<a id="sym-538490"></a>

## UE::Online::FAuthXbl::UninitializeUsers

Plugins/Online/Microsoft/OnlineServicesXbl/Source/Public/Online/AuthXbl.h, строка 96 · prototype

```
void UE::Online::FAuthXbl::UninitializeUsers()
```

[Разбор связанной реализации](symbols-0539.md#sym-538227)

<a id="sym-538491"></a>

## UE::Online::FAuthXbl::OnInputDeviceConnectionChange

Plugins/Online/Microsoft/OnlineServicesXbl/Source/Public/Online/AuthXbl.h, строка 97 · prototype

```
void UE::Online::FAuthXbl::OnInputDeviceConnectionChange(EInputDeviceConnectionState NewConnectionState,FPlatformUserId PlatformUserId,FInputDeviceId InputDeviceId)
```

[Разбор связанной реализации](symbols-0539.md#sym-538228)

<a id="sym-538492"></a>

## UE::Online::FCommerceXbl::FCommerceXbl

Plugins/Online/Microsoft/OnlineServicesXbl/Source/Public/Online/CommerceXbl.h, строка 27 · prototype

```
UE::Online::FCommerceXbl::FCommerceXbl(FOnlineServicesXbl & InServices)
```

[Разбор связанной реализации](symbols-0539.md#sym-538242)

<a id="sym-538493"></a>

## UE::Online::FCommerceXbl::Initialize

Plugins/Online/Microsoft/OnlineServicesXbl/Source/Public/Online/CommerceXbl.h, строка 30 · prototype

```
void UE::Online::FCommerceXbl::Initialize()
```

[Разбор связанной реализации](symbols-0539.md#sym-538243)

Комментарий исходника

```
TOnlineComponent
```

<a id="sym-538494"></a>

## UE::Online::FCommerceXbl::Shutdown

Plugins/Online/Microsoft/OnlineServicesXbl/Source/Public/Online/CommerceXbl.h, строка 32 · prototype

```
void UE::Online::FCommerceXbl::Shutdown()
```

[Разбор связанной реализации](symbols-0539.md#sym-538244)

Комментарий исходника

```
void Tick(float DeltaSeconds) override;
```

<a id="sym-538495"></a>

## UE::Online::FCommerceXbl::QueryOffers

Plugins/Online/Microsoft/OnlineServicesXbl/Source/Public/Online/CommerceXbl.h, строка 35 · prototype

```
TOnlineAsyncOpHandle<FCommerceQueryOffers> UE::Online::FCommerceXbl::QueryOffers(FCommerceQueryOffers::Params && Params)
```

[Разбор связанной реализации](symbols-0539.md#sym-538247)

<a id="sym-538496"></a>

## UE::Online::FCommerceXbl::QueryOffersById

Plugins/Online/Microsoft/OnlineServicesXbl/Source/Public/Online/CommerceXbl.h, строка 36 · prototype

```
TOnlineAsyncOpHandle<FCommerceQueryOffersById> UE::Online::FCommerceXbl::QueryOffersById(FCommerceQueryOffersById::Params && Params)
```

[Разбор связанной реализации](symbols-0539.md#sym-538253)

<a id="sym-538497"></a>

## UE::Online::FCommerceXbl::GetOffers

Plugins/Online/Microsoft/OnlineServicesXbl/Source/Public/Online/CommerceXbl.h, строка 38 · prototype

```
TOnlineResult<FCommerceGetOffers> UE::Online::FCommerceXbl::GetOffers(FCommerceGetOffers::Params && Params)
```

[Разбор связанной реализации](symbols-0539.md#sym-538259)

<a id="sym-538498"></a>

## UE::Online::FCommerceXbl::GetOffersById

Plugins/Online/Microsoft/OnlineServicesXbl/Source/Public/Online/CommerceXbl.h, строка 39 · prototype

```
TOnlineResult<FCommerceGetOffersById> UE::Online::FCommerceXbl::GetOffersById(FCommerceGetOffersById::Params && Params)
```

[Разбор связанной реализации](symbols-0539.md#sym-538260)

<a id="sym-538499"></a>

## UE::Online::FCommerceXbl::ShowStoreUI

Plugins/Online/Microsoft/OnlineServicesXbl/Source/Public/Online/CommerceXbl.h, строка 41 · prototype

```
TOnlineAsyncOpHandle<FCommerceShowStoreUI> UE::Online::FCommerceXbl::ShowStoreUI(FCommerceShowStoreUI::Params && Params)
```

[Разбор связанной реализации](symbols-0539.md#sym-538263)

<a id="sym-538500"></a>

## UE::Online::FCommerceXbl::QueryEntitlements

Plugins/Online/Microsoft/OnlineServicesXbl/Source/Public/Online/CommerceXbl.h, строка 44 · prototype

```
TOnlineAsyncOpHandle<FCommerceQueryEntitlements> UE::Online::FCommerceXbl::QueryEntitlements(FCommerceQueryEntitlements::Params && Params)
```

[Разбор связанной реализации](symbols-0539.md#sym-538266)

<a id="sym-538501"></a>

## UE::Online::FCommerceXbl::GetEntitlements

Plugins/Online/Microsoft/OnlineServicesXbl/Source/Public/Online/CommerceXbl.h, строка 45 · prototype

```
TOnlineResult<FCommerceGetEntitlements> UE::Online::FCommerceXbl::GetEntitlements(FCommerceGetEntitlements::Params && Params)
```

[Разбор связанной реализации](symbols-0539.md#sym-538274)

<a id="sym-538502"></a>

## UE::Online::FCommerceXbl::RedeemEntitlement

Plugins/Online/Microsoft/OnlineServicesXbl/Source/Public/Online/CommerceXbl.h, строка 47 · prototype

```
TOnlineAsyncOpHandle<FCommerceRedeemEntitlement> UE::Online::FCommerceXbl::RedeemEntitlement(FCommerceRedeemEntitlement::Params && Params)
```

[Разбор связанной реализации](symbols-0539.md#sym-538279)

<a id="sym-538503"></a>

## UE::Online::FCommerceXbl::Checkout

Plugins/Online/Microsoft/OnlineServicesXbl/Source/Public/Online/CommerceXbl.h, строка 49 · prototype

```
TOnlineAsyncOpHandle<FCommerceCheckout> UE::Online::FCommerceXbl::Checkout(FCommerceCheckout::Params && Params)
```

[Разбор связанной реализации](symbols-0539.md#sym-538275)

<a id="sym-538504"></a>

## UE::Online::FCommerceXbl::ParseProducts

Plugins/Online/Microsoft/OnlineServicesXbl/Source/Public/Online/CommerceXbl.h, строка 53 · prototype

```
bool UE::Online::FCommerceXbl::ParseProducts(FAccountId LocalAccountId,XStoreProductQueryHandle ProductQueryHandle,TArray<FOfferId> * OfferIds)
```

[Разбор связанной реализации](symbols-0539.md#sym-538245)

<a id="sym-538505"></a>

## UE::Online::FCommerceXbl::GetStoreContextHandle

Plugins/Online/Microsoft/OnlineServicesXbl/Source/Public/Online/CommerceXbl.h, строка 55 · prototype

```
XStoreContextHandle UE::Online::FCommerceXbl::GetStoreContextHandle(FGDKUserHandle GDKUser)
```

[Разбор связанной реализации](symbols-0539.md#sym-538283)

<a id="sym-538506"></a>

## UE::Online::FCommerceXbl::CleanupContextHandles

Plugins/Online/Microsoft/OnlineServicesXbl/Source/Public/Online/CommerceXbl.h, строка 56 · prototype

```
void UE::Online::FCommerceXbl::CleanupContextHandles()
```

[Разбор связанной реализации](symbols-0539.md#sym-538282)

<a id="sym-538507"></a>

## UE::Online::FCommerceXbl::HandleSuspend

Plugins/Online/Microsoft/OnlineServicesXbl/Source/Public/Online/CommerceXbl.h, строка 57 · prototype

```
void UE::Online::FCommerceXbl::HandleSuspend()
```

[Разбор связанной реализации](symbols-0539.md#sym-538262)

<a id="sym-538508"></a>

## UE::Online::FConnectivityXbl::PostInitialize

Plugins/Online/Microsoft/OnlineServicesXbl/Source/Public/Online/ConnectivityXbl.h, строка 20 · prototype

```
void UE::Online::FConnectivityXbl::PostInitialize()
```

[Разбор связанной реализации](symbols-0539.md#sym-538284)

Комментарий исходника

```
TOnlineComponent
```

<a id="sym-538509"></a>

## UE::Online::FConnectivityXbl::PreShutdown

Plugins/Online/Microsoft/OnlineServicesXbl/Source/Public/Online/ConnectivityXbl.h, строка 21 · prototype

```
void UE::Online::FConnectivityXbl::PreShutdown()
```

[Разбор связанной реализации](symbols-0539.md#sym-538285)

<a id="sym-538510"></a>

## UE::Online::FConnectivityXbl::OnNetworkConnectionStatusChanged

Plugins/Online/Microsoft/OnlineServicesXbl/Source/Public/Online/ConnectivityXbl.h, строка 25 · prototype

```
void UE::Online::FConnectivityXbl::OnNetworkConnectionStatusChanged(ENetworkConnectionStatus LastConnectionState,ENetworkConnectionStatus ConnectionState)
```

[Разбор связанной реализации](symbols-0539.md#sym-538286)

<a id="sym-538511"></a>

## UE::Online::FEventsXbl::FEventsXbl

Plugins/Online/Microsoft/OnlineServicesXbl/Source/Public/Online/EventsXbl.h, строка 32 · function

```
UE::Online::FEventsXbl::FEventsXbl(FOnlineServicesXbl * InService)
```

Выполняет присваивание Service из InService. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 32–32

```
32 Записывает в Service значение InService
```

<a id="sym-538512"></a>

## UE::Online::FEventsXbl::~FEventsXbl

Plugins/Online/Microsoft/OnlineServicesXbl/Source/Public/Online/EventsXbl.h, строка 34 · prototype

```
UE::Online::FEventsXbl::~FEventsXbl()
```

Явное объявление · строки 34–34

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-538513"></a>

## UE::Online::FEventsXbl::TriggerEvent

Plugins/Online/Microsoft/OnlineServicesXbl/Source/Public/Online/EventsXbl.h, строка 44 · prototype

```
bool UE::Online::FEventsXbl::TriggerEvent(const FAccountId & PlayerId,const TCHAR * EventName,const FOnlineEventParams & EventParams)
```

[Разбор связанной реализации](symbols-0539.md#sym-538287)

Комментарий исходника

```
Calls an event

@param PlayerId	- Id of the player to call the event on
@param Name		- Name of requested event
@param Parms		- Parameters that will be passed directly to the event
```

<a id="sym-538514"></a>

## UE::Online::ENUM_CLASS_FLAGS

Plugins/Online/Microsoft/OnlineServicesXbl/Source/Public/Online/OnlineServicesXbl.h, строка 38 · prototype

```
UE::Online::ENUM_CLASS_FLAGS(EOnlineEnvironment)
```

[Одноимённые определения макроса](macros.md#macro-508)

<a id="sym-538515"></a>

## UE::Online::FOnlineServicesXbl::FOnlineServicesXbl

Plugins/Online/Microsoft/OnlineServicesXbl/Source/Public/Online/OnlineServicesXbl.h, строка 45 · prototype

```
UE::Online::FOnlineServicesXbl::FOnlineServicesXbl(FName InInstanceName,FName InInstanceConfigName)
```

[Разбор связанной реализации](symbols-0539.md#sym-538291)

<a id="sym-538516"></a>

## UE::Online::FOnlineServicesXbl::RegisterComponents

Plugins/Online/Microsoft/OnlineServicesXbl/Source/Public/Online/OnlineServicesXbl.h, строка 46 · prototype

```
void UE::Online::FOnlineServicesXbl::RegisterComponents()
```

[Разбор связанной реализации](symbols-0539.md#sym-538292)

<a id="sym-538517"></a>

## UE::Online::FOnlineServicesXbl::GetServicesProvider

Plugins/Online/Microsoft/OnlineServicesXbl/Source/Public/Online/OnlineServicesXbl.h, строка 47 · function

```
EOnlineServices UE::Online::FOnlineServicesXbl::GetServicesProvider() const
```

AST · строки 47–47

```
47 Возвращает EOnlineServices::Xbox
```

<a id="sym-538518"></a>

## UE::Online::FOnlineServicesXbl::Initialize

Plugins/Online/Microsoft/OnlineServicesXbl/Source/Public/Online/OnlineServicesXbl.h, строка 48 · prototype

```
void UE::Online::FOnlineServicesXbl::Initialize()
```

[Разбор связанной реализации](symbols-0539.md#sym-538293)

<a id="sym-538519"></a>

## UE::Online::FOnlineServicesXbl::PostInitialize

Plugins/Online/Microsoft/OnlineServicesXbl/Source/Public/Online/OnlineServicesXbl.h, строка 49 · prototype

```
void UE::Online::FOnlineServicesXbl::PostInitialize()
```

[Разбор связанной реализации](symbols-0539.md#sym-538294)

<a id="sym-538520"></a>

## UE::Online::FOnlineServicesXbl::PreShutdown

Plugins/Online/Microsoft/OnlineServicesXbl/Source/Public/Online/OnlineServicesXbl.h, строка 50 · prototype

```
void UE::Online::FOnlineServicesXbl::PreShutdown()
```

[Разбор связанной реализации](symbols-0539.md#sym-538296)

<a id="sym-538521"></a>

## UE::Online::FOnlineServicesXbl::GetOnlineEnvironment

Plugins/Online/Microsoft/OnlineServicesXbl/Source/Public/Online/OnlineServicesXbl.h, строка 52 · prototype

```
EOnlineEnvironment UE::Online::FOnlineServicesXbl::GetOnlineEnvironment() const
```

[Разбор связанной реализации](symbols-0539.md#sym-538297)

<a id="sym-538522"></a>

## UE::Online::FOnlineServicesXbl::InitializeXblByConfig

Plugins/Online/Microsoft/OnlineServicesXbl/Source/Public/Online/OnlineServicesXbl.h, строка 58 · prototype

```
void UE::Online::FOnlineServicesXbl::InitializeXblByConfig()
```

[Разбор связанной реализации](symbols-0539.md#sym-538298)

<a id="sym-538523"></a>

## UE::Online::FPresenceXbl::FPresenceXbl

Plugins/Online/Microsoft/OnlineServicesXbl/Source/Public/Online/PresenceXbl.h, строка 19 · prototype

```
UE::Online::FPresenceXbl::FPresenceXbl(FOnlineServicesXbl & InServices)
```

[Разбор связанной реализации](symbols-0539.md#sym-538308)

<a id="sym-538524"></a>

## UE::Online::FPresenceXbl::Initialize

Plugins/Online/Microsoft/OnlineServicesXbl/Source/Public/Online/PresenceXbl.h, строка 21 · prototype

```
void UE::Online::FPresenceXbl::Initialize()
```

[Разбор связанной реализации](symbols-0539.md#sym-538309)

<a id="sym-538525"></a>

## UE::Online::FPresenceXbl::PreShutdown

Plugins/Online/Microsoft/OnlineServicesXbl/Source/Public/Online/PresenceXbl.h, строка 22 · prototype

```
void UE::Online::FPresenceXbl::PreShutdown()
```

[Разбор связанной реализации](symbols-0539.md#sym-538310)

<a id="sym-538526"></a>

## UE::Online::FPresenceXbl::Tick

Plugins/Online/Microsoft/OnlineServicesXbl/Source/Public/Online/PresenceXbl.h, строка 23 · prototype

```
void UE::Online::FPresenceXbl::Tick(float DeltaSeconds)
```

[Разбор связанной реализации](symbols-0539.md#sym-538311)

<a id="sym-538527"></a>

## UE::Online::FPresenceXbl::QueryPresence

Plugins/Online/Microsoft/OnlineServicesXbl/Source/Public/Online/PresenceXbl.h, строка 26 · prototype

```
TOnlineAsyncOpHandle<FQueryPresence> UE::Online::FPresenceXbl::QueryPresence(FQueryPresence::Params && Params)
```

[Разбор связанной реализации](symbols-0539.md#sym-538314)

Комментарий исходника

```
IPresence
```

<a id="sym-538528"></a>

## UE::Online::FPresenceXbl::BatchQueryPresence

Plugins/Online/Microsoft/OnlineServicesXbl/Source/Public/Online/PresenceXbl.h, строка 27 · prototype

```
TOnlineAsyncOpHandle<FBatchQueryPresence> UE::Online::FPresenceXbl::BatchQueryPresence(FBatchQueryPresence::Params && Params)
```

[Разбор связанной реализации](symbols-0539.md#sym-538318)

<a id="sym-538529"></a>

## UE::Online::FPresenceXbl::GetCachedPresence

Plugins/Online/Microsoft/OnlineServicesXbl/Source/Public/Online/PresenceXbl.h, строка 28 · prototype

```
TOnlineResult<FGetCachedPresence> UE::Online::FPresenceXbl::GetCachedPresence(FGetCachedPresence::Params && Params)
```

[Разбор связанной реализации](symbols-0539.md#sym-538322)

<a id="sym-538530"></a>

## UE::Online::FPresenceXbl::UpdatePresence

Plugins/Online/Microsoft/OnlineServicesXbl/Source/Public/Online/PresenceXbl.h, строка 29 · prototype

```
TOnlineAsyncOpHandle<FUpdatePresence> UE::Online::FPresenceXbl::UpdatePresence(FUpdatePresence::Params && Params)
```

[Разбор связанной реализации](symbols-0539.md#sym-538324)

<a id="sym-538531"></a>

## UE::Online::FPresenceXbl::PartialUpdatePresence

Plugins/Online/Microsoft/OnlineServicesXbl/Source/Public/Online/PresenceXbl.h, строка 30 · prototype

```
TOnlineAsyncOpHandle<FPartialUpdatePresence> UE::Online::FPresenceXbl::PartialUpdatePresence(FPartialUpdatePresence::Params && Params)
```

[Разбор связанной реализации](symbols-0539.md#sym-538328)

<a id="sym-538532"></a>

## UE::Online::FPresenceXbl::FindOrCreatePresence

Plugins/Online/Microsoft/OnlineServicesXbl/Source/Public/Online/PresenceXbl.h, строка 36 · prototype

```
TSharedRef<FUserPresence> UE::Online::FPresenceXbl::FindOrCreatePresence(FAccountId LocalAccountId,FAccountId PresenceAccountId)
```

[Разбор связанной реализации](symbols-0539.md#sym-538312)

<a id="sym-538533"></a>

## UE::Online::FPresenceXbl::FindPresenceEntriesAndObservingLocalUsers

Plugins/Online/Microsoft/OnlineServicesXbl/Source/Public/Online/PresenceXbl.h, строка 37 · prototype

```
void UE::Online::FPresenceXbl::FindPresenceEntriesAndObservingLocalUsers(FAccountId PresenceAccountId,TArray<TSharedRef<FUserPresence>> & OutEntries,TArray<FAccountId> & OutObservers)
```

[Разбор связанной реализации](symbols-0539.md#sym-538313)

<a id="sym-538534"></a>

## UE::Online::FPresenceXbl::OnlineStatusUpdate

Plugins/Online/Microsoft/OnlineServicesXbl/Source/Public/Online/PresenceXbl.h, строка 41 · prototype

```
void UE::Online::FPresenceXbl::OnlineStatusUpdate(const FOnlineStatusUpdate & Update)
```

[Разбор связанной реализации](symbols-0539.md#sym-538332)

<a id="sym-538535"></a>

## UE::Online::FPresenceXbl::TitleStatusUpdate

Plugins/Online/Microsoft/OnlineServicesXbl/Source/Public/Online/PresenceXbl.h, строка 42 · prototype

```
void UE::Online::FPresenceXbl::TitleStatusUpdate(const FTitleStatusUpdate & Update)
```

[Разбор связанной реализации](symbols-0539.md#sym-538333)

<a id="sym-538536"></a>

## UE::Online::FPrivilegesXbl::FPrivilegesXbl

Plugins/Online/Microsoft/OnlineServicesXbl/Source/Public/Online/PrivilegesXbl.h, строка 39 · prototype

```
UE::Online::FPrivilegesXbl::FPrivilegesXbl(FOnlineServicesXbl & InOwningSubsystem)
```

[Разбор связанной реализации](symbols-0539.md#sym-538334)

<a id="sym-538537"></a>

## UE::Online::FPrivilegesXbl::Initialize

Plugins/Online/Microsoft/OnlineServicesXbl/Source/Public/Online/PrivilegesXbl.h, строка 40 · prototype

```
void UE::Online::FPrivilegesXbl::Initialize()
```

[Разбор связанной реализации](symbols-0539.md#sym-538335)

<a id="sym-538538"></a>

## UE::Online::FPrivilegesXbl::PreShutdown

Plugins/Online/Microsoft/OnlineServicesXbl/Source/Public/Online/PrivilegesXbl.h, строка 41 · prototype

```
void UE::Online::FPrivilegesXbl::PreShutdown()
```

[Разбор связанной реализации](symbols-0539.md#sym-538336)

<a id="sym-538539"></a>

## UE::Online::FPrivilegesXbl::QueryUserPrivilege

Plugins/Online/Microsoft/OnlineServicesXbl/Source/Public/Online/PrivilegesXbl.h, строка 45 · prototype

```
TOnlineAsyncOpHandle<FQueryUserPrivilege> UE::Online::FPrivilegesXbl::QueryUserPrivilege(FQueryUserPrivilege::Params && Params)
```

[Разбор связанной реализации](symbols-0539.md#sym-538338)

<a id="sym-538540"></a>

## UE::Online::FSocialXbl::FSocialXbl

Plugins/Online/Microsoft/OnlineServicesXbl/Source/Public/Online/SocialXbl.h, строка 16 · prototype

```
UE::Online::FSocialXbl::FSocialXbl(FOnlineServicesXbl & InServices)
```

[Разбор связанной реализации](symbols-0539.md#sym-538345)

<a id="sym-538541"></a>

## UE::Online::FSocialXbl::Initialize

Plugins/Online/Microsoft/OnlineServicesXbl/Source/Public/Online/SocialXbl.h, строка 19 · prototype

```
void UE::Online::FSocialXbl::Initialize()
```

[Разбор связанной реализации](symbols-0539.md#sym-538346)

Комментарий исходника

```
TOnlineComponent
```

<a id="sym-538542"></a>

## UE::Online::FSocialXbl::PreShutdown

Plugins/Online/Microsoft/OnlineServicesXbl/Source/Public/Online/SocialXbl.h, строка 20 · prototype

```
void UE::Online::FSocialXbl::PreShutdown()
```

[Разбор связанной реализации](symbols-0539.md#sym-538347)

<a id="sym-538543"></a>

## UE::Online::FSocialXbl::Tick

Plugins/Online/Microsoft/OnlineServicesXbl/Source/Public/Online/SocialXbl.h, строка 21 · prototype

```
void UE::Online::FSocialXbl::Tick(float DeltaSeconds)
```

[Разбор связанной реализации](symbols-0539.md#sym-538348)

<a id="sym-538544"></a>

## UE::Online::FSocialXbl::QueryFriends

Plugins/Online/Microsoft/OnlineServicesXbl/Source/Public/Online/SocialXbl.h, строка 24 · prototype

```
TOnlineAsyncOpHandle<FQueryFriends> UE::Online::FSocialXbl::QueryFriends(FQueryFriends::Params && Params)
```

[Разбор связанной реализации](symbols-0539.md#sym-538349)

Комментарий исходника

```
Begin ISocial
```

<a id="sym-538545"></a>

## UE::Online::FSocialXbl::GetFriends

Plugins/Online/Microsoft/OnlineServicesXbl/Source/Public/Online/SocialXbl.h, строка 25 · prototype

```
TOnlineResult<FGetFriends> UE::Online::FSocialXbl::GetFriends(FGetFriends::Params && Params)
```

[Разбор связанной реализации](symbols-0539.md#sym-538356)

<a id="sym-538546"></a>

## UE::Online::FSocialXbl::SendFriendInvite

Plugins/Online/Microsoft/OnlineServicesXbl/Source/Public/Online/SocialXbl.h, строка 26 · prototype

```
TOnlineAsyncOpHandle<FSendFriendInvite> UE::Online::FSocialXbl::SendFriendInvite(FSendFriendInvite::Params && Params)
```

[Разбор связанной реализации](symbols-0539.md#sym-538357)

<a id="sym-538547"></a>

## UE::Online::FSocialXbl::QueryBlockedUsers

Plugins/Online/Microsoft/OnlineServicesXbl/Source/Public/Online/SocialXbl.h, строка 27 · prototype

```
TOnlineAsyncOpHandle<FQueryBlockedUsers> UE::Online::FSocialXbl::QueryBlockedUsers(FQueryBlockedUsers::Params && Params)
```

[Разбор связанной реализации](symbols-0539.md#sym-538361)

<a id="sym-538548"></a>

## UE::Online::FSocialXbl::GetBlockedUsers

Plugins/Online/Microsoft/OnlineServicesXbl/Source/Public/Online/SocialXbl.h, строка 28 · prototype

```
TOnlineResult<FGetBlockedUsers> UE::Online::FSocialXbl::GetBlockedUsers(FGetBlockedUsers::Params && Params)
```

[Разбор связанной реализации](symbols-0539.md#sym-538365)

<a id="sym-538549"></a>

## UE::Online::FStatsXbl::Initialize

Plugins/Online/Microsoft/OnlineServicesXbl/Source/Public/Online/StatsXbl.h, строка 43 · prototype

```
void UE::Online::FStatsXbl::Initialize()
```

[Разбор связанной реализации](symbols-0539.md#sym-538368)

<a id="sym-538550"></a>

## UE::Online::FStatsXbl::PreShutdown

Plugins/Online/Microsoft/OnlineServicesXbl/Source/Public/Online/StatsXbl.h, строка 44 · prototype

```
void UE::Online::FStatsXbl::PreShutdown()
```

[Разбор связанной реализации](symbols-0539.md#sym-538369)

<a id="sym-538551"></a>

## UE::Online::FStatsXbl::UpdateStats

Plugins/Online/Microsoft/OnlineServicesXbl/Source/Public/Online/StatsXbl.h, строка 47 · prototype

```
TOnlineAsyncOpHandle<FUpdateStats> UE::Online::FStatsXbl::UpdateStats(FUpdateStats::Params && Params)
```

[Разбор связанной реализации](symbols-0539.md#sym-538382)

Комментарий исходника

```
IStats
```

<a id="sym-538552"></a>

## UE::Online::FStatsXbl::QueryStats

Plugins/Online/Microsoft/OnlineServicesXbl/Source/Public/Online/StatsXbl.h, строка 48 · prototype

```
TOnlineAsyncOpHandle<FQueryStats> UE::Online::FStatsXbl::QueryStats(FQueryStats::Params && Params)
```

[Разбор связанной реализации](symbols-0539.md#sym-538374)

<a id="sym-538553"></a>

## UE::Online::FStatsXbl::BatchQueryStats

Plugins/Online/Microsoft/OnlineServicesXbl/Source/Public/Online/StatsXbl.h, строка 49 · prototype

```
TOnlineAsyncOpHandle<FBatchQueryStats> UE::Online::FStatsXbl::BatchQueryStats(FBatchQueryStats::Params && Params)
```

[Разбор связанной реализации](symbols-0539.md#sym-538381)

<a id="sym-538554"></a>

## UE::Online::FStatsXbl::TriggerEvent

Plugins/Online/Microsoft/OnlineServicesXbl/Source/Public/Online/StatsXbl.h, строка 50 · prototype

```
TOnlineAsyncOpHandle<FTriggerEvent> UE::Online::FStatsXbl::TriggerEvent(FTriggerEvent::Params && Params)
```

[Разбор связанной реализации](symbols-0539.md#sym-538372)

<a id="sym-538555"></a>

## UE::Online::FStatsXbl::BatchQueryStatsImpl

Plugins/Online/Microsoft/OnlineServicesXbl/Source/Public/Online/StatsXbl.h, строка 54 · prototype

```
TOnlineAsyncOpRef<FBatchQueryStats> UE::Online::FStatsXbl::BatchQueryStatsImpl(FBatchQueryStats::Params && InParams)
```

[Разбор связанной реализации](symbols-0539.md#sym-538376)

<a id="sym-538556"></a>

## UE::Online::FStatsXbl::OnlineStatUpdate

Plugins/Online/Microsoft/OnlineServicesXbl/Source/Public/Online/StatsXbl.h, строка 58 · prototype

```
void UE::Online::FStatsXbl::OnlineStatUpdate(const FOnlineStatUpdate & Update)
```

[Разбор связанной реализации](symbols-0539.md#sym-538370)

<a id="sym-538557"></a>

## UE::Online::FTitleFileXbl::FTitleFileXbl

Plugins/Online/Microsoft/OnlineServicesXbl/Source/Public/Online/TitleFileXbl.h, строка 25 · prototype

```
UE::Online::FTitleFileXbl::FTitleFileXbl(FOnlineServicesXbl & InOwningSubsystem)
```

[Разбор связанной реализации](symbols-0539.md#sym-538386)

<a id="sym-538558"></a>

## UE::Online::FTitleFileXbl::~FTitleFileXbl

Plugins/Online/Microsoft/OnlineServicesXbl/Source/Public/Online/TitleFileXbl.h, строка 26 · prototype

```
UE::Online::FTitleFileXbl::~FTitleFileXbl()
```

Явное объявление · строки 26–26

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-538559"></a>

## UE::Online::FTitleFileXbl::EnumerateFiles

Plugins/Online/Microsoft/OnlineServicesXbl/Source/Public/Online/TitleFileXbl.h, строка 29 · prototype

```
TOnlineAsyncOpHandle<FTitleFileEnumerateFiles> UE::Online::FTitleFileXbl::EnumerateFiles(FTitleFileEnumerateFiles::Params && Params)
```

[Разбор связанной реализации](symbols-0539.md#sym-538388)

Комментарий исходника

```
ITitleFile
```

<a id="sym-538560"></a>

## UE::Online::FTitleFileXbl::GetEnumeratedFiles

Plugins/Online/Microsoft/OnlineServicesXbl/Source/Public/Online/TitleFileXbl.h, строка 30 · prototype

```
TOnlineResult<FTitleFileGetEnumeratedFiles> UE::Online::FTitleFileXbl::GetEnumeratedFiles(FTitleFileGetEnumeratedFiles::Params && Params)
```

[Разбор связанной реализации](symbols-0539.md#sym-538387)

<a id="sym-538561"></a>

## UE::Online::FTitleFileXbl::ReadFile

Plugins/Online/Microsoft/OnlineServicesXbl/Source/Public/Online/TitleFileXbl.h, строка 31 · prototype

```
TOnlineAsyncOpHandle<FTitleFileReadFile> UE::Online::FTitleFileXbl::ReadFile(FTitleFileReadFile::Params && Params)
```

[Разбор связанной реализации](symbols-0539.md#sym-538395)

<a id="sym-538562"></a>

## SETHANDLETYPETRAITS

Plugins/Online/Microsoft/OnlineServicesXbl/Source/Public/Online/UserContextsManagerXbl.h, строка 21 · prototype

```
THIRD_PARTY_INCLUDES_START THIRD_PARTY_INCLUDES_END SETHANDLETYPETRAITS(XblContextHandle,XblContextDuplicateHandle,XblContextCloseHandle)
```

[Одноимённые определения макроса](macros.md#macro-1777)

<a id="sym-538563"></a>

## UE::Online::UserContextWrapper::UserContextWrapper

Plugins/Online/Microsoft/OnlineServicesXbl/Source/Public/Online/UserContextsManagerXbl.h, строка 37 · function

```
UE::Online::UserContextWrapper::UserContextWrapper(TWeakPtr<FUserContextsManagerXbl,ESPMode::ThreadSafe> InManager,uint64 InXUID)
```

AST · строки 37–41

```
39 Записывает в Manager значение InManager
40 Записывает в XUID значение InXUID
```

<a id="sym-538564"></a>

## UE::Online::FUserContextsManagerXbl::FUserContextsManagerXbl

Plugins/Online/Microsoft/OnlineServicesXbl/Source/Public/Online/UserContextsManagerXbl.h, строка 106 · function

```
UE::Online::FUserContextsManagerXbl::FUserContextsManagerXbl(FOnlineServicesXbl * InService)
```

Выполняет присваивание Service из InService. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 106–106

```
106 Записывает в Service значение InService
```

<a id="sym-538565"></a>

## UE::Online::FUserContextsManagerXbl::~FUserContextsManagerXbl

Plugins/Online/Microsoft/OnlineServicesXbl/Source/Public/Online/UserContextsManagerXbl.h, строка 107 · prototype

```
UE::Online::FUserContextsManagerXbl::~FUserContextsManagerXbl()
```

Явное объявление · строки 107–107

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-538566"></a>

## UE::Online::FUserContextsManagerXbl::CreateGDKContext

Plugins/Online/Microsoft/OnlineServicesXbl/Source/Public/Online/UserContextsManagerXbl.h, строка 109 · prototype

```
void UE::Online::FUserContextsManagerXbl::CreateGDKContext(FGDKUserHandle GDKUser)
```

[Разбор связанной реализации](symbols-0539.md#sym-538400)

<a id="sym-538567"></a>

## UE::Online::FUserContextsManagerXbl::DeleteGDKContext

Plugins/Online/Microsoft/OnlineServicesXbl/Source/Public/Online/UserContextsManagerXbl.h, строка 110 · prototype

```
void UE::Online::FUserContextsManagerXbl::DeleteGDKContext(FGDKUserHandle GDKUser)
```

[Разбор связанной реализации](symbols-0539.md#sym-538409)

<a id="sym-538568"></a>

## UE::Online::FUserContextsManagerXbl::Shutdown

Plugins/Online/Microsoft/OnlineServicesXbl/Source/Public/Online/UserContextsManagerXbl.h, строка 111 · prototype

```
void UE::Online::FUserContextsManagerXbl::Shutdown()
```

[Разбор связанной реализации](symbols-0539.md#sym-538411)

<a id="sym-538569"></a>

## UE::Online::FUserContextsManagerXbl::GetGDKContext

Plugins/Online/Microsoft/OnlineServicesXbl/Source/Public/Online/UserContextsManagerXbl.h, строка 114 · prototype

```
FGDKContextHandle UE::Online::FUserContextsManagerXbl::GetGDKContext(FPlatformUserId UserId)
```

[Разбор связанной реализации](symbols-0539.md#sym-538412)

Комментарий исходника

```
Returns the GDK context for the given user, or null if the input could not be found/was invalid.
```

<a id="sym-538570"></a>

## UE::Online::FUserContextsManagerXbl::GetGDKContext

Plugins/Online/Microsoft/OnlineServicesXbl/Source/Public/Online/UserContextsManagerXbl.h, строка 115 · prototype

```
FGDKContextHandle UE::Online::FUserContextsManagerXbl::GetGDKContext(uint64 XUID)
```

[Разбор связанной реализации](symbols-0539.md#sym-538413)

<a id="sym-538571"></a>

## UE::Online::FUserContextsManagerXbl::GetGDKContext

Plugins/Online/Microsoft/OnlineServicesXbl/Source/Public/Online/UserContextsManagerXbl.h, строка 116 · prototype

```
FGDKContextHandle UE::Online::FUserContextsManagerXbl::GetGDKContext(FGDKUserHandle GDKUser)
```

[Разбор связанной реализации](symbols-0539.md#sym-538414)

<a id="sym-538572"></a>

## UE::Online::FUserContextsManagerXbl::OnTitleStatusUpdate

Plugins/Online/Microsoft/OnlineServicesXbl/Source/Public/Online/UserContextsManagerXbl.h, строка 118 · prototype

```
TOnlineEvent<void (const FTitleStatusUpdate &)> UE::Online::FUserContextsManagerXbl::OnTitleStatusUpdate()
```

[Разбор связанной реализации](symbols-0539.md#sym-538415)

<a id="sym-538573"></a>

## UE::Online::FUserContextsManagerXbl::OnOnlineStatusUpdate

Plugins/Online/Microsoft/OnlineServicesXbl/Source/Public/Online/UserContextsManagerXbl.h, строка 119 · prototype

```
TOnlineEvent<void (const FOnlineStatusUpdate &)> UE::Online::FUserContextsManagerXbl::OnOnlineStatusUpdate()
```

[Разбор связанной реализации](symbols-0539.md#sym-538416)

<a id="sym-538574"></a>

## UE::Online::FUserContextsManagerXbl::OnStatUpdate

Plugins/Online/Microsoft/OnlineServicesXbl/Source/Public/Online/UserContextsManagerXbl.h, строка 120 · prototype

```
TOnlineEvent<void (const FOnlineStatUpdate &)> UE::Online::FUserContextsManagerXbl::OnStatUpdate()
```

[Разбор связанной реализации](symbols-0539.md#sym-538417)

<a id="sym-538575"></a>

## UE::Online::FUserContextsManagerXbl::OnAchievementUpdate

Plugins/Online/Microsoft/OnlineServicesXbl/Source/Public/Online/UserContextsManagerXbl.h, строка 121 · prototype

```
TOnlineEvent<void (const FAchievementUpdate &)> UE::Online::FUserContextsManagerXbl::OnAchievementUpdate()
```

[Разбор связанной реализации](symbols-0539.md#sym-538418)

<a id="sym-538576"></a>

## UE::Online::FUserContextsManagerXbl::UnsubscribeContextHandles

Plugins/Online/Microsoft/OnlineServicesXbl/Source/Public/Online/UserContextsManagerXbl.h, строка 125 · prototype

```
void UE::Online::FUserContextsManagerXbl::UnsubscribeContextHandles(uint64 Xuid,FGDKContextInfo & ContextInfo) const
```

[Разбор связанной реализации](symbols-0539.md#sym-538410)

<a id="sym-538577"></a>

## UE::Online::FUserFileXbl::FUserFileXbl

Plugins/Online/Microsoft/OnlineServicesXbl/Source/Public/Online/UserFileXbl.h, строка 18 · prototype

```
UE::Online::FUserFileXbl::FUserFileXbl(FOnlineServicesXbl & InOwningSubsystem)
```

[Разбор связанной реализации](symbols-0539.md#sym-538419)

<a id="sym-538578"></a>

## UE::Online::FUserFileXbl::EnumerateFiles

Plugins/Online/Microsoft/OnlineServicesXbl/Source/Public/Online/UserFileXbl.h, строка 21 · prototype

```
TOnlineAsyncOpHandle<FUserFileEnumerateFiles> UE::Online::FUserFileXbl::EnumerateFiles(FUserFileEnumerateFiles::Params && Params)
```

[Разбор связанной реализации](symbols-0539.md#sym-538420)

Комментарий исходника

```
IUserFile
```

<a id="sym-538579"></a>

## UE::Online::FUserFileXbl::GetEnumeratedFiles

Plugins/Online/Microsoft/OnlineServicesXbl/Source/Public/Online/UserFileXbl.h, строка 22 · prototype

```
TOnlineResult<FUserFileGetEnumeratedFiles> UE::Online::FUserFileXbl::GetEnumeratedFiles(FUserFileGetEnumeratedFiles::Params && Params)
```

[Разбор связанной реализации](symbols-0539.md#sym-538425)

<a id="sym-538580"></a>

## UE::Online::FUserFileXbl::ReadFile

Plugins/Online/Microsoft/OnlineServicesXbl/Source/Public/Online/UserFileXbl.h, строка 23 · prototype

```
TOnlineAsyncOpHandle<FUserFileReadFile> UE::Online::FUserFileXbl::ReadFile(FUserFileReadFile::Params && Params)
```

[Разбор связанной реализации](symbols-0539.md#sym-538426)

<a id="sym-538581"></a>

## UE::Online::FUserFileXbl::WriteFile

Plugins/Online/Microsoft/OnlineServicesXbl/Source/Public/Online/UserFileXbl.h, строка 24 · prototype

```
TOnlineAsyncOpHandle<FUserFileWriteFile> UE::Online::FUserFileXbl::WriteFile(FUserFileWriteFile::Params && Params)
```

[Разбор связанной реализации](symbols-0539.md#sym-538431)

<a id="sym-538582"></a>

## UE::Online::FUserFileXbl::DeleteFile

Plugins/Online/Microsoft/OnlineServicesXbl/Source/Public/Online/UserFileXbl.h, строка 25 · prototype

```
TOnlineAsyncOpHandle<FUserFileDeleteFile> UE::Online::FUserFileXbl::DeleteFile(FUserFileDeleteFile::Params && Params)
```

[Разбор связанной реализации](symbols-0539.md#sym-538436)

<a id="sym-538583"></a>

## UE::Online::FUserInfoXbl::QueryUserInfo

Plugins/Online/Microsoft/OnlineServicesXbl/Source/Public/Online/UserInfoXbl.h, строка 20 · prototype

```
TOnlineAsyncOpHandle<FQueryUserInfo> UE::Online::FUserInfoXbl::QueryUserInfo(FQueryUserInfo::Params && Params)
```

[Разбор связанной реализации](symbols-0539.md#sym-538441)

Комментарий исходника

```
IUserInfo
```

<a id="sym-538584"></a>

## UE::Online::FUserInfoXbl::GetUserInfo

Plugins/Online/Microsoft/OnlineServicesXbl/Source/Public/Online/UserInfoXbl.h, строка 21 · prototype

```
TOnlineResult<FGetUserInfo> UE::Online::FUserInfoXbl::GetUserInfo(FGetUserInfo::Params && Params)
```

[Разбор связанной реализации](symbols-0539.md#sym-538445)

<a id="sym-538585"></a>

## UE::Online::FUserInfoXbl::QueryUserAvatar

Plugins/Online/Microsoft/OnlineServicesXbl/Source/Public/Online/UserInfoXbl.h, строка 22 · prototype

```
TOnlineAsyncOpHandle<FQueryUserAvatar> UE::Online::FUserInfoXbl::QueryUserAvatar(FQueryUserAvatar::Params && Params)
```

[Разбор связанной реализации](symbols-0539.md#sym-538446)

<a id="sym-538586"></a>

## UE::Online::FUserInfoXbl::GetUserAvatar

Plugins/Online/Microsoft/OnlineServicesXbl/Source/Public/Online/UserInfoXbl.h, строка 23 · prototype

```
TOnlineResult<FGetUserAvatar> UE::Online::FUserInfoXbl::GetUserAvatar(FGetUserAvatar::Params && Params)
```

[Разбор связанной реализации](symbols-0539.md#sym-538449)

<a id="sym-538587"></a>

## UE::Online::FUserInfoXbl::ShowUserProfile

Plugins/Online/Microsoft/OnlineServicesXbl/Source/Public/Online/UserInfoXbl.h, строка 24 · prototype

```
TOnlineAsyncOpHandle<FShowUserProfile> UE::Online::FUserInfoXbl::ShowUserProfile(FShowUserProfile::Params && Params)
```

[Разбор связанной реализации](symbols-0539.md#sym-538450)

<a id="sym-538588"></a>

## FOnlineAsyncTaskGDKSetPresence::FOnlineAsyncTaskGDKSetPresence

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/AsyncTasks/FOnlineAsyncTaskGDKSetPresence.cpp, строка 8 · function

```
FOnlineAsyncTaskGDKSetPresence::FOnlineAsyncTaskGDKSetPresence(FOnlineSubsystemGDK * InGDKInterface,FGDKContextHandle InGDKContext,const FOnlineUserPresenceStatus & InPresenceStatus,const FString & InPresenceIdString,const FOnSetGDKPresenceCompleteDelegate & InTaskCompletionDelegate)
```

AST · строки 8–21

```
15 Инициализирует — : FOnlineAsyncTaskGDK(InGDKInterface, TEXT("FOnlineAsyncTaskGDKSetPresence")) , GDKContext(InGDKContext) , TaskCompletionDelegate(InTaskCompletionDelegate) , PresenceStatus(InPresenceStatus) , PresenceIdString(InPresenceIdString)
20 Пустое тело функции.
```

<a id="sym-538589"></a>

## FOnlineAsyncTaskGDKSetPresence::Initialize

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/AsyncTasks/FOnlineAsyncTaskGDKSetPresence.cpp, строка 23 · function

```
void FOnlineAsyncTaskGDKSetPresence::Initialize()
```

AST · строки 23–84

```
25 Объявляет — const ANSICHAR* Scid = nullptr;
26 Объявляет — HRESULT Result = XblGetScid(&Scid);
27 Если (Result != S_OK || Scid == nullptr)
29   Вызывает UE_LOG_ONLINE_PRESENCE(Warning, TEXT("FOnlineAsyncTaskGDKSetPresence: Failed to get Scid 0x%0.8X"), Result)
30   Записывает в bWasSuccessful значение false
31   Записывает в bIsComplete значение true
32   Завершает вызов без значения
35 Объявляет — XblPresenceRichPresenceIds Data;
36 Вызывает FMemory::Memcpy(Data.scid, Scid, XBL_SCID_LENGTH)
37 Объявляет — TArray<ANSICHAR*> PresenceTokens;
38 Объявляет — TArray<TArray<ANSICHAR>> PresenceStringStorage;
39 Если (PresenceStatus.Properties.Num() > 0)
41   Вызывает PresenceStringStorage.AddDefaulted(PresenceStatus.Properties.Num())
43   Объявляет — uint32 Idx = 0;
44   Перебор — for (const TPair<FPresenceKey, FVariantData>& Properties : PresenceStatus.Properties)
46     Если (Properties.Key == DefaultPresenceKey)
48       Операция — ++Idx
49       Переходит к следующей итерации — continue;
52     Объявляет — FString ValueString = Properties.Value.ToString();
53     Объявляет — const FTCHARToUTF8 BufferString(*ValueString);
54     Объявляет — int32 BufferStringLen = BufferString.Length();
56     Объявляет — TArray<ANSICHAR>& CharBuffer = PresenceStringStorage[Idx];
57     Вызывает CharBuffer.Append(BufferString.Get(), BufferStringLen + 1)
58     Вызывает PresenceTokens.Add(CharBuffer.GetData())
59     Операция — ++Idx
63 Если (PresenceTokens.Num() > 0)
65   Записывает в Data.presenceTokenIds значение const_cast<const ANSICHAR**>(PresenceTokens.GetData())
66   Записывает в Data.presenceTokenIdsCount значение PresenceTokens.Num()
68 Иначе
70   Записывает в Data.presenceTokenIds значение nullptr
71   Записывает в Data.presenceTokenIdsCount значение 0
74 Объявляет — const FTCHARToUTF8 BufferString(*PresenceIdString);
75 Записывает в Data.presenceId значение BufferString.Get()
77 Записывает в Result значение XblPresenceSetPresenceAsync(GDKContext, true, &Data, *AsyncBlock)
78 Если (Result != S_OK)
80   Вызывает UE_LOG_ONLINE_PRESENCE(Warning, TEXT("FOnlineAsyncTaskGDKSetPresence: Failed to set presence with 0x%0.8X"), Result)
81   Записывает в bWasSuccessful значение false
82   Записывает в bIsComplete значение true
```

<a id="sym-538590"></a>

## FOnlineAsyncTaskGDKSetPresence::ProcessResults

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/AsyncTasks/FOnlineAsyncTaskGDKSetPresence.cpp, строка 86 · function

```
void FOnlineAsyncTaskGDKSetPresence::ProcessResults()
```

AST · строки 86–90

```
88 Записывает в bWasSuccessful значение true
89 Записывает в bIsComplete значение true
```

<a id="sym-538591"></a>

## FOnlineAsyncTaskGDKSetPresence::TriggerDelegates

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/AsyncTasks/FOnlineAsyncTaskGDKSetPresence.cpp, строка 92 · function

```
void FOnlineAsyncTaskGDKSetPresence::TriggerDelegates()
```

AST · строки 92–96

```
94 Вызывает QUICK_SCOPE_CYCLE_COUNTER(STAT_FOnlineAsyncTaskGDKSetPresence_TriggerDelegates)
95 Вызывает TaskCompletionDelegate.ExecuteIfBound(bWasSuccessful, PresenceStatus)
```

<a id="sym-538592"></a>

## FOnlineAsyncTaskGDKCancelMatchmaking::FOnlineAsyncTaskGDKCancelMatchmaking

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/AsyncTasks/OnlineAsyncTaskGDKCancelMatchmaking.cpp, строка 17 · function

```
THIRD_PARTY_INCLUDES_START THIRD_PARTY_INCLUDES_END FOnlineAsyncTaskGDKCancelMatchmaking::FOnlineAsyncTaskGDKCancelMatchmaking(class FOnlineSubsystemGDK * InSubsystem,FGDKContextHandle InUserContext,FName InSessionName,FOnlineMatchTicketInfoPtr InTicketInfo)
```

AST · строки 17–27

```
22 Инициализирует — : FOnlineAsyncTaskGDK(InSubsystem, TEXT("FOnlineAsyncTaskGDKCancelMatchmaking"), 0) , SessionName(InSessionName) , GDKContext(InUserContext) , TicketInfo(InTicketInfo)
26 Пустое тело функции.
```

<a id="sym-538593"></a>

## FOnlineAsyncTaskGDKCancelMatchmaking::Initialize

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/AsyncTasks/OnlineAsyncTaskGDKCancelMatchmaking.cpp, строка 29 · function

```
void FOnlineAsyncTaskGDKCancelMatchmaking::Initialize()
```

AST · строки 29–47

```
31 Если (TicketInfo.IsValid() == false)
33   Записывает в bWasSuccessful значение true
34   Записывает в bIsComplete значение true
35   Завершает вызов без значения
38 Объявляет — const ANSICHAR* Scid = nullptr;
39 Вызывает XblGetScid(&Scid)
41 Объявляет — HRESULT Result = XblMatchmakingDeleteMatchTicketAsync(GDKContext, Scid, TCHAR_TO_UTF8(*TicketInfo->HopperName), TCHAR_TO_UTF8(*TicketInfo->TicketId), *AsyncBlock);
42 Если (FAILED(Result))
44   Записывает в bWasSuccessful значение false
45   Записывает в bIsComplete значение true
```

<a id="sym-538594"></a>

## FOnlineAsyncTaskGDKCancelMatchmaking::ProcessResults

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/AsyncTasks/OnlineAsyncTaskGDKCancelMatchmaking.cpp, строка 49 · function

```
void FOnlineAsyncTaskGDKCancelMatchmaking::ProcessResults()
```

AST · строки 49–53

```
51 Записывает в bWasSuccessful значение true
52 Записывает в bIsComplete значение true
```

<a id="sym-538595"></a>

## FOnlineAsyncTaskGDKCancelMatchmaking::TriggerDelegates

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/AsyncTasks/OnlineAsyncTaskGDKCancelMatchmaking.cpp, строка 55 · function

```
void FOnlineAsyncTaskGDKCancelMatchmaking::TriggerDelegates()
```

AST · строки 55–59

```
57 Вызывает QUICK_SCOPE_CYCLE_COUNTER(STAT_FOnlineAsyncTaskGDKCancelMatchmaking_TriggerDelegates)
58 Вызывает Subsystem->GetMatchmakingInterfaceGDK()->TriggerOnCancelMatchmakingCompleteDelegates(SessionName, bWasSuccessful)
```

<a id="sym-538596"></a>

## FOnlineAsyncTaskGDKCancelMatchmaking::FOnlineAsyncTaskGDKCancelMatchmaking

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/AsyncTasks/OnlineAsyncTaskGDKCancelMatchmaking.h, строка 26 · prototype

```
FOnlineAsyncTaskGDKCancelMatchmaking::FOnlineAsyncTaskGDKCancelMatchmaking(class FOnlineSubsystemGDK * InGDKSubsystem,FGDKContextHandle InUserContext,FName InSessionName,FOnlineMatchTicketInfoPtr InTicketInfo)
```

Реализация для этой записи пока не установлена.

<a id="sym-538597"></a>

## FOnlineAsyncTaskGDKCancelMatchmaking::~FOnlineAsyncTaskGDKCancelMatchmaking

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/AsyncTasks/OnlineAsyncTaskGDKCancelMatchmaking.h, строка 32 · prototype

```
FOnlineAsyncTaskGDKCancelMatchmaking::~FOnlineAsyncTaskGDKCancelMatchmaking()
```

Явное объявление · строки 32–32

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-538598"></a>

## FOnlineAsyncTaskGDKCancelMatchmaking::Initialize

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/AsyncTasks/OnlineAsyncTaskGDKCancelMatchmaking.h, строка 34 · prototype

```
void FOnlineAsyncTaskGDKCancelMatchmaking::Initialize()
```

[Разбор связанной реализации](symbols-0539.md#sym-538593)

<a id="sym-538599"></a>

## FOnlineAsyncTaskGDKCancelMatchmaking::ProcessResults

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/AsyncTasks/OnlineAsyncTaskGDKCancelMatchmaking.h, строка 35 · prototype

```
void FOnlineAsyncTaskGDKCancelMatchmaking::ProcessResults()
```

[Разбор связанной реализации](symbols-0539.md#sym-538594)

<a id="sym-538600"></a>

## FOnlineAsyncTaskGDKCancelMatchmaking::ToString

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/AsyncTasks/OnlineAsyncTaskGDKCancelMatchmaking.h, строка 36 · function

```
FString FOnlineAsyncTaskGDKCancelMatchmaking::ToString() const
```

Возвращает результат TEXT с аргументами "FOnlineAsyncTaskGDKCancelMatchmaking". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 36–36

```
36 Возвращает TEXT("FOnlineAsyncTaskGDKCancelMatchmaking")
```

<a id="sym-538601"></a>

## FOnlineAsyncTaskGDKCancelMatchmaking::TriggerDelegates

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/AsyncTasks/OnlineAsyncTaskGDKCancelMatchmaking.h, строка 37 · prototype

```
void FOnlineAsyncTaskGDKCancelMatchmaking::TriggerDelegates()
```

[Разбор связанной реализации](symbols-0539.md#sym-538595)

<a id="sym-538602"></a>

## FOnlineAsyncTaskGDKCheckForPackageUpdate::FOnlineAsyncTaskGDKCheckForPackageUpdate

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/AsyncTasks/OnlineAsyncTaskGDKCheckForPackageUpdate.cpp, строка 20 · function

```
THIRD_PARTY_INCLUDES_START THIRD_PARTY_INCLUDES_END FOnlineAsyncTaskGDKCheckForPackageUpdate::FOnlineAsyncTaskGDKCheckForPackageUpdate(FOnlineSubsystemGDK * const InGDKSubsystem,FGDKUserHandle InLocalUser,const FOnCheckForPackageUpdateCompleteDelegate & CompletionDelegate)
```

AST · строки 20–30

```
25 Инициализирует — : FOnlineAsyncTaskGDK(InGDKSubsystem, TEXT("FOnlineAsyncTaskGDKCheckForPackageUpdate")) , TaskCompletionDelegate(CompletionDelegate) , LocalUser(InLocalUser) , ErrorResult(false)
29 Пустое тело функции.
```

<a id="sym-538603"></a>

## FOnlineAsyncTaskGDKCheckForPackageUpdate::Tick

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/AsyncTasks/OnlineAsyncTaskGDKCheckForPackageUpdate.cpp, строка 32 · function

```
void FOnlineAsyncTaskGDKCheckForPackageUpdate::Tick()
```

AST · строки 32–64

```
34 Если (bTaskStarted)
36   Завершает вызов без значения
38 Записывает в bTaskStarted значение true
39 Если (Subsystem->GetStoreGDK()->BlockMismatchedStoreUser(LocalUser))
41   Записывает в bWasSuccessful значение false
42   Записывает в bIsComplete значение true
43   Записывает в ErrorResult значение ONLINE_ERROR(EOnlineErrorResult::MismatchedUser)
44   Вызывает UE_LOG_ONLINE(Error, TEXT("Title / Store ID Mismatch Attempting to query packages"))
45   Завершает вызов без значения
48 Объявляет — const XStoreContextHandle StoreContextHandle = Subsystem->GetStoreGDK()->GetStoreContextHandle(LocalUser);
49 Если (!StoreContextHandle)
51   Записывает в bWasSuccessful значение false
52   Записывает в bIsComplete значение true
53   Завершает вызов без значения
56 Объявляет — HRESULT Result = XStoreQueryGameAndDlcPackageUpdatesAsync(StoreContextHandle, *AsyncBlock);
57 Если (Result != S_OK)
59   Записывает в bWasSuccessful значение false
60   Записывает в bIsComplete значение true
61   Вызывает UE_LOG_ONLINE(Error, TEXT("Attempting to query packages failed: 0x%08X"), Result)
63 Завершает вызов без значения
```

<a id="sym-538604"></a>

## FOnlineAsyncTaskGDKCheckForPackageUpdate::ProcessResults

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/AsyncTasks/OnlineAsyncTaskGDKCheckForPackageUpdate.cpp, строка 66 · function

```
void FOnlineAsyncTaskGDKCheckForPackageUpdate::ProcessResults()
```

AST · строки 66–121

```
68 Объявляет — uint32 ResultCount = 0;
69 Объявляет — HRESULT Result = XStoreQueryGameAndDlcPackageUpdatesResultCount(*AsyncBlock, &ResultCount);
70 Если (Result == S_OK)
72   Объявляет — TArray<XStorePackageUpdate> PackageArray;
73   Если (ResultCount > 0)
75     Вызывает PackageArray.Reserve(ResultCount)
76     Записывает в Result значение XStoreQueryGameAndDlcPackageUpdatesResult(*AsyncBlock, ResultCount, PackageArray.GetData())
77     Вызывает PackageArray.SetNum(ResultCount)
78     Если (PackageArray[0].isMandatory)
80       Записывает в PackageUpdateResult значение ECheckForPackageUpdateResult::MandatoryUpdateAvailable
82     Иначе
84       Записывает в PackageUpdateResult значение ECheckForPackageUpdateResult::OptionalUpdateAvailable
87   Иначе
89     Записывает в PackageUpdateResult значение ECheckForPackageUpdateResult::NoUpdateAvailable
92   Записывает в ErrorResult.bSucceeded значение true
94 Иначе
96   Объявляет — bool bIgnoreErrorCode = GConfig->GetBoolOrDefault(TEXT("OnlineSubsystemGDK.OnlineAsyncTaskGDKCheckForPackageUpdate"), TEXT("IgnoreAllErrorCodes"), true, GEngineIni);
98   Если (!bIgnoreErrorCode)
100     Объявляет — TArray<FString> IgnoredErrorCodes;
101     Вызывает GConfig->GetArray(TEXT("OnlineSubsystemGDK.OnlineAsyncTaskGDKCheckForPackageUpdate"), TEXT("IgnoredErrorCodes"), IgnoredErrorCodes, GEngineIni)
102     Если (IgnoredErrorCodes.Num() > 0)
104       Записывает в bIgnoreErrorCode значение IgnoredErrorCodes.Contains(FString::Printf(TEXT("0x%0.8X"), Result))
108   Вызывает UE_LOG_ONLINE(Error, TEXT("XStoreQueryGameAndDlcPackageUpdatesResultCount failed with 0x%0.8X%s"), Result, bIgnoreErrorCode ? TEXT(" (ignored)") : TEXT(""))
109   Если (bIgnoreErrorCode)
111     Записывает в PackageUpdateResult значение ECheckForPackageUpdateResult::NoUpdateAvailable
112     Записывает в ErrorResult.bSucceeded значение true
114   Записывает в bWasSuccessful значение bIgnoreErrorCode
115   Записывает в bIsComplete значение true
116   Завершает вызов без значения
119 Записывает в bWasSuccessful значение true
120 Записывает в bIsComplete значение true
```

<a id="sym-538605"></a>

## FOnlineAsyncTaskGDKCheckForPackageUpdate::TriggerDelegates

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/AsyncTasks/OnlineAsyncTaskGDKCheckForPackageUpdate.cpp, строка 123 · function

```
void FOnlineAsyncTaskGDKCheckForPackageUpdate::TriggerDelegates()
```

AST · строки 123–127

```
125 Вызывает QUICK_SCOPE_CYCLE_COUNTER(STAT_FOnlineAsyncTaskGDKCheckForPackageUpdate_TriggerDelegates)
126 Вызывает TaskCompletionDelegate.ExecuteIfBound(ErrorResult, PackageUpdateResult)
```

<a id="sym-538606"></a>

## LexToString

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/AsyncTasks/OnlineAsyncTaskGDKCheckForPackageUpdate.h, строка 16 · function

```
const TCHAR * const LexToString(const TOptional<ECheckForPackageUpdateResult> Value)
```

AST · строки 16–35

```
18 Если (!Value.IsSet())
20   Возвращает TEXT("Unknown")
23 Выбор ветви — switch (Value.GetValue())
25   Ветка ECheckForPackageUpdateResult::NoUpdateAvailable
26     Возвращает TEXT("NoUpdateAvailable")
27   Ветка ECheckForPackageUpdateResult::OptionalUpdateAvailable
28     Возвращает TEXT("OptionalUpdateAvailable")
29   Ветка ECheckForPackageUpdateResult::MandatoryUpdateAvailable
30     Возвращает TEXT("MandatoryUpdateAvailable")
33 Вызывает checkNoEntry()
34 Возвращает TEXT("Unknown")
```

<a id="sym-538607"></a>

## DECLARE_DELEGATE_TwoParams

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/AsyncTasks/OnlineAsyncTaskGDKCheckForPackageUpdate.h, строка 40 · prototype

```
DECLARE_DELEGATE_TwoParams(FOnCheckForPackageUpdateCompleteDelegate,const FOnlineError &,const TOptional<ECheckForPackageUpdateResult>)
```

Явное объявление · строки 40–40

```
Объявляет одноадресный делегат. Аргументы объявления — (FOnCheckForPackageUpdateCompleteDelegate,const FOnlineError &,const TOptional<ECheckForPackageUpdateResult>). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:57  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void(Param1Type, Param2Type))
```

<a id="sym-538608"></a>

## FOnlineAsyncTaskGDKCheckForPackageUpdate::FOnlineAsyncTaskGDKCheckForPackageUpdate

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/AsyncTasks/OnlineAsyncTaskGDKCheckForPackageUpdate.h, строка 46 · prototype

```
FOnlineAsyncTaskGDKCheckForPackageUpdate::FOnlineAsyncTaskGDKCheckForPackageUpdate(class FOnlineSubsystemGDK * const InGDKSubsystem,FGDKUserHandle InLocalUser,const FOnCheckForPackageUpdateCompleteDelegate & CompletionDelegate)
```

Реализация для этой записи пока не установлена.

<a id="sym-538609"></a>

## FOnlineAsyncTaskGDKCheckForPackageUpdate::~FOnlineAsyncTaskGDKCheckForPackageUpdate

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/AsyncTasks/OnlineAsyncTaskGDKCheckForPackageUpdate.h, строка 51 · prototype

```
FOnlineAsyncTaskGDKCheckForPackageUpdate::~FOnlineAsyncTaskGDKCheckForPackageUpdate()
```

Явное объявление · строки 51–51

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-538610"></a>

## FOnlineAsyncTaskGDKCheckForPackageUpdate::ToString

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/AsyncTasks/OnlineAsyncTaskGDKCheckForPackageUpdate.h, строка 53 · function

```
FString FOnlineAsyncTaskGDKCheckForPackageUpdate::ToString() const
```

AST · строки 53–53

```
53 Возвращает FString::Printf(TEXT("FOnlineAsyncTaskGDKCheckForPackageUpdate bWasSuccessful: %d Result: %s"), ErrorResult.bSucceeded, LexToString(PackageUpdateResult))
```

<a id="sym-538611"></a>

## FOnlineAsyncTaskGDKCheckForPackageUpdate::Tick

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/AsyncTasks/OnlineAsyncTaskGDKCheckForPackageUpdate.h, строка 55 · prototype

```
void FOnlineAsyncTaskGDKCheckForPackageUpdate::Tick()
```

[Разбор связанной реализации](symbols-0539.md#sym-538603)

<a id="sym-538612"></a>

## FOnlineAsyncTaskGDKCheckForPackageUpdate::ProcessResults

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/AsyncTasks/OnlineAsyncTaskGDKCheckForPackageUpdate.h, строка 56 · prototype

```
void FOnlineAsyncTaskGDKCheckForPackageUpdate::ProcessResults()
```

[Разбор связанной реализации](symbols-0539.md#sym-538604)

<a id="sym-538613"></a>

## FOnlineAsyncTaskGDKCheckForPackageUpdate::TriggerDelegates

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/AsyncTasks/OnlineAsyncTaskGDKCheckForPackageUpdate.h, строка 57 · prototype

```
void FOnlineAsyncTaskGDKCheckForPackageUpdate::TriggerDelegates()
```

[Разбор связанной реализации](symbols-0539.md#sym-538605)

<a id="sym-538614"></a>

## FOnlineAsyncTaskGDKClearSessionActivity::FOnlineAsyncTaskGDKClearSessionActivity

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/AsyncTasks/OnlineAsyncTaskGDKClearSessionActivity.cpp, строка 10 · function

```
FOnlineAsyncTaskGDKClearSessionActivity::FOnlineAsyncTaskGDKClearSessionActivity(FOnlineSubsystemGDK * InGDKSubsystem,FGDKContextHandle InGDKContext,XblMultiplayerSessionReference * SessionReference)
```

AST · строки 10–29

```
13 Инициализирует — : FOnlineAsyncTaskGDK(InGDKSubsystem, TEXT("FOnlineAsyncTaskGDKClearSessionActivity")) , GDKContext(InGDKContext)
16 Если (SessionReference)
18   Вызывает memcpy(ServiceConfigurationId, SessionReference->Scid, XBL_SCID_LENGTH)
20 Иначе
22   Объявляет — const ANSICHAR* Scid = nullptr;
23   Вызывает XblGetScid(&Scid)
24   Вызывает memcpy(ServiceConfigurationId, Scid, XBL_SCID_LENGTH)
27 Объявляет — FGDKUserHandle GDKUser;
28 Вызывает XblContextGetUser(GDKContext, GDKUser.GetInitReference())
```

<a id="sym-538615"></a>

## FOnlineAsyncTaskGDKClearSessionActivity::Initialize

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/AsyncTasks/OnlineAsyncTaskGDKClearSessionActivity.cpp, строка 31 · function

```
void FOnlineAsyncTaskGDKClearSessionActivity::Initialize()
```

AST · строки 31–41

```
33 Объявляет — HRESULT Result = XblMultiplayerClearActivityAsync(GDKContext, ServiceConfigurationId, *AsyncBlock);
34 Если (Result != S_OK)
36   Вызывает UE_LOG_ONLINE_SESSION(Error, TEXT("Error starting ClearActivityAsync, error: (0x%0.8X)."), Result)
38   Записывает в bWasSuccessful значение false
39   Записывает в bIsComplete значение true
```

<a id="sym-538616"></a>

## FOnlineAsyncTaskGDKClearSessionActivity::ProcessResults

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/AsyncTasks/OnlineAsyncTaskGDKClearSessionActivity.cpp, строка 43 · function

```
void FOnlineAsyncTaskGDKClearSessionActivity::ProcessResults()
```

AST · строки 43–68

```
46 Объявляет — size_t BufferSize = 0;
47 Вызывает XAsyncGetResultSize(*AsyncBlock, &BufferSize)
49 Объявляет — TArray<char> ResultData;
50 Вызывает ResultData.Reserve(BufferSize)
52 Объявляет — HRESULT DeleteResult = XAsyncGetResult(*AsyncBlock, nullptr, BufferSize, ResultData.GetData(), nullptr);
53 Если (DeleteResult == S_OK)
56   Вызывает UE_LOG_ONLINE_SESSION(Verbose, TEXT("Successfully cleared Multiplayer Session Activity for player on ServiceConfigurationId %hs"), ServiceConfigurationId)
58   Записывает в bWasSuccessful значение true
59   Записывает в bIsComplete значение true
61 Иначе
63   Вызывает UE_LOG_ONLINE_SESSION(Error, TEXT("Failed to clear Multiplayer Session Activity for player, error: (0x%0.8X)."), DeleteResult)
65   Записывает в bWasSuccessful значение false
66   Записывает в bIsComplete значение true
```

<a id="sym-538617"></a>

## FOnlineAsyncTaskGDKClearSessionActivity::TriggerDelegates

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/AsyncTasks/OnlineAsyncTaskGDKClearSessionActivity.cpp, строка 70 · function

```
void FOnlineAsyncTaskGDKClearSessionActivity::TriggerDelegates()
```

AST · строки 70–82

```
72 Объявляет — FOnlineSessionGDKPtr SessionInt = Subsystem->GetSessionInterfaceGDK();
73 Вызывает check(SessionInt.IsValid())
75 Вызывает SessionInt->GetMpsdImpl()->ClearSessionActivityInProgress()
77 Объявляет — FGDKUserHandle GDKUser;
78 Вызывает XblContextGetUser(GDKContext, GDKUser.GetInitReference())
80 Объявляет — FUniqueNetIdGDKRef UserNetId = FUniqueNetIdGDK::Create(GDKContext);
81 Вызывает SessionInt->GetMpsdImpl()->OnSetUserActiveSessionActivityComplete(*UserNetId, false)
```

<a id="sym-538618"></a>

## FOnlineAsyncTaskGDKClearSessionActivity::FOnlineAsyncTaskGDKClearSessionActivity

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/AsyncTasks/OnlineAsyncTaskGDKClearSessionActivity.h, строка 17 · prototype

```
FOnlineAsyncTaskGDKClearSessionActivity::FOnlineAsyncTaskGDKClearSessionActivity(FOnlineSubsystemGDK * InGDKSubsystem,FGDKContextHandle InLiveContext,XblMultiplayerSessionReference * InSessionReference)
```

[Разбор связанной реализации](symbols-0539.md#sym-538614)

<a id="sym-538619"></a>

## FOnlineAsyncTaskGDKClearSessionActivity::~FOnlineAsyncTaskGDKClearSessionActivity

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/AsyncTasks/OnlineAsyncTaskGDKClearSessionActivity.h, строка 20 · prototype

```
FOnlineAsyncTaskGDKClearSessionActivity::~FOnlineAsyncTaskGDKClearSessionActivity()
```

Явное объявление · строки 20–20

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-538620"></a>

## FOnlineAsyncTaskGDKClearSessionActivity::ToString

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/AsyncTasks/OnlineAsyncTaskGDKClearSessionActivity.h, строка 23 · function

```
FString FOnlineAsyncTaskGDKClearSessionActivity::ToString() const
```

Возвращает результат TEXT с аргументами "FOnlineAsyncTaskGDKClearSessionActivity". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 23–23

```
23 Возвращает TEXT("FOnlineAsyncTaskGDKClearSessionActivity")
```

<a id="sym-538621"></a>

## FOnlineAsyncTaskGDKClearSessionActivity::Initialize

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/AsyncTasks/OnlineAsyncTaskGDKClearSessionActivity.h, строка 25 · prototype

```
void FOnlineAsyncTaskGDKClearSessionActivity::Initialize()
```

[Разбор связанной реализации](symbols-0539.md#sym-538615)

<a id="sym-538622"></a>

## FOnlineAsyncTaskGDKClearSessionActivity::ProcessResults

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/AsyncTasks/OnlineAsyncTaskGDKClearSessionActivity.h, строка 26 · prototype

```
void FOnlineAsyncTaskGDKClearSessionActivity::ProcessResults()
```

[Разбор связанной реализации](symbols-0539.md#sym-538616)

<a id="sym-538623"></a>

## FOnlineAsyncTaskGDKClearSessionActivity::TriggerDelegates

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/AsyncTasks/OnlineAsyncTaskGDKClearSessionActivity.h, строка 28 · prototype

```
void FOnlineAsyncTaskGDKClearSessionActivity::TriggerDelegates()
```

[Разбор связанной реализации](symbols-0539.md#sym-538617)

<a id="sym-538624"></a>

## FOnlineAsyncTaskGDKCreateMatchSession::FOnlineAsyncTaskGDKCreateMatchSession

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/AsyncTasks/OnlineAsyncTaskGDKCreateMatchSession.cpp, строка 26 · function

```
THIRD_PARTY_INCLUDES_START THIRD_PARTY_INCLUDES_END FOnlineAsyncTaskGDKCreateMatchSession::FOnlineAsyncTaskGDKCreateMatchSession(FOnlineSubsystemGDK * InGDKSubsystem,const TArray<FUniqueNetIdRef> & InSearchingUserIds,const FName InSessionName,const FOnlineSessionSettings & InSessionSettings,const TSharedRef<FOnlineSessionSearch> & InSearchSettings)
```

AST · строки 26–44

```
31 Инициализирует — : FOnlineAsyncTaskGDKSessionBase(InGDKSubsystem, TEXT("FOnlineAsyncTaskGDKCreateMatchSession"), INDEX_NONE, InSessionName, InSessionSettings) , SearchingUserIds(InSearchingUserIds) , CurrentMatchSessionRef(nullptr) , bSessionCreated(false) , NumOtherLocalPlayersToAdd(0)
37 Вызывает check(SearchingUserIds.Num() > 0)
39 Объявляет — FUniqueNetIdGDKRef FirstUserNetId = StaticCastSharedRef<const FUniqueNetIdGDK>(SearchingUserIds[0]);
40 Записывает в UserIndex значение Subsystem->GetIdentityGDK()->GetPlatformUserIdFromUniqueNetId(*FirstUserNetId)
41 Записывает в SearchingUser значение Subsystem->GetIdentityGDK()->GetUserForUniqueNetId(*FirstUserNetId)
43 Вызывает ParseSearchSettings(&InSearchSettings.Get())
```

<a id="sym-538625"></a>

## FOnlineAsyncTaskGDKCreateMatchSession::~FOnlineAsyncTaskGDKCreateMatchSession

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/AsyncTasks/OnlineAsyncTaskGDKCreateMatchSession.cpp, строка 50 · function

```
FOnlineAsyncTaskGDKCreateMatchSession::~FOnlineAsyncTaskGDKCreateMatchSession()
```

AST · строки 50–52

```
51 Пустое тело функции.
```

<a id="sym-538626"></a>

## FOnlineAsyncTaskGDKCreateMatchSession::Initialize

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/AsyncTasks/OnlineAsyncTaskGDKCreateMatchSession.cpp, строка 58 · function

```
void FOnlineAsyncTaskGDKCreateMatchSession::Initialize()
```

AST · строки 58–65

```
60 Объявляет — auto CreateSessionCompleteDelegate = FOnlineAsyncTaskGDKCreateSession::FOnGDKCreateSessionComplete::CreateRaw(this, &FOnlineAsyncTaskGDKCreateMatchSession::ProcessResult);
61 Объявляет — FString Keyword;
62 Вызывает SessionSettings.Get(SETTING_GAMEMODE, Keyword)
63 Вызывает Subsystem->GetSessionInterfaceGDK()->GetMpsdImpl()->StartCreateSession(SearchingUserIds[0].Get(), SessionSettings, Keyword, SessionTemplateName, SessionName, CreateSessionCompleteDelegate)
```

<a id="sym-538627"></a>

## FOnlineAsyncTaskGDKCreateMatchSession::ProcessResult

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/AsyncTasks/OnlineAsyncTaskGDKCreateMatchSession.cpp, строка 67 · function

```
void FOnlineAsyncTaskGDKCreateMatchSession::ProcessResult(bool bSuccess,FName ResultSessionName)
```

AST · строки 67–147

```
69 Если (bSuccess)
71   Объявляет — FNamedOnlineSessionPtr NamedSession = Subsystem->GetSessionInterfaceGDK()->GetNamedSessionPtr(ResultSessionName);
72   Если (NamedSession.IsValid())
74     Объявляет — FOnlineSessionInfoMpsdGDKPtr GDKInfo = StaticCastSharedPtr<FOnlineSessionInfoMpsdGDK>(NamedSession->SessionInfo);
75     Записывает в GDKSession значение GDKInfo->GetGDKMultiplayerSession()
77   Иначе
79     Вызывает UE_LOG_ONLINE_SESSION(Error, TEXT("FOnlineAsyncTaskGDKStartMatchmaking::Start: matching session creation failed"))
80     Записывает в bSessionCreated значение false
81     Записывает в bWasSuccessful значение false
82     Записывает в bIsComplete значение true
85   Записывает в bSessionCreated значение true
86   Если (SearchingUserIds.Num() > 1)
89     Вызывает Subsystem->ExecuteNextTick([this, ResultSessionName]() { // There are other local users that need to be added to the match session before submitting it. FOnlineMatchmakingInterfaceGDKPtr MatchmakingInterface = Subsystem->GetMatchmakingInterfaceGDK(); check(MatchmakingInterface.IsValid()); FOnlineMatchTicketInfoPtr MatchmakingTicket; MatchmakingInterface->GetMatchmakingTicket(ResultSessionName, MatchmakingTicket); check(MatchmakingTicket.IsValid()); MatchmakingTicket->RefreshGDKInfo(GDKSession); // need to do this before running tasks on the session NumOtherLocalPlayersToAdd.Set(SearchingUserIds.Num() - 1); bWasSuccessful = true; // assume success unless a RegisterLocalPlayer delegate changes this XblMultiplayerSessionChangeTypes SessionSubscriptionType = FOnlineSessionMpsdGDK::GetSubscriptionType(SessionSettings); // Start from index 1, since user 0 was already added when the session was created. for (int32 i = 1; i < SearchingUserIds.Num(); ++i) { FUniqueNetIdGDKRef UserNetId(StaticCastSharedRef<const FUniqueNetIdGDK>(SearchingUserIds[i])); auto GDKContext = Subsystem->GetGDKContext(*UserNetId); if (GDKContext) { Subsystem->CreateAndDispatchAsyncTaskParallel<FOnlineAsyncTaskGDKRegisterLocalUser>( Subsystem, GDKContext, ResultSessionName, UserNetId, GDKSession, SessionSubscriptionType, FOnRegisterLocalPlayerCompleteDelegate::CreateRaw(this, &FOnlineAsyncTaskGDKCreateMatchSession::OnAddLocalPlayerComplete), TArray<const XblMultiplayerSessionMember*>()); } else { UE_LOG_ONLINE_SESSION(Error, TEXT("FOnlineAsyncTaskGDKCreateMatchSession::ProcessResult - no GDK context for user %s"), *UserNetId->ToDebugString()); OnAddLocalPlayerComplete( *UserNetId, EOnJoinSessionCompleteResult::UnknownError); } } })
132   Иначе
136     Записывает в bWasSuccessful значение true
137     Записывает в bIsComplete значение true
140 Иначе
142   Вызывает UE_LOG_ONLINE_SESSION(Error, TEXT("FOnlineAsyncTaskGDKStartMatchmaking::Start: matching session creation failed"))
143   Записывает в bSessionCreated значение false
144   Записывает в bWasSuccessful значение false
145   Записывает в bIsComplete значение true
```

<a id="sym-538628"></a>

## FOnlineAsyncTaskGDKCreateMatchSession::ProcessResult::__anon0f18dc870102

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/AsyncTasks/OnlineAsyncTaskGDKCreateMatchSession.cpp, строка 90 · function

```
FOnlineAsyncTaskGDKCreateMatchSession::ProcessResult::__anon0f18dc870102()
```

Лямбда AST · строки 90–130

```
89 Захват лямбды — [this, ResultSessionName]
92 Объявляет — FOnlineMatchmakingInterfaceGDKPtr MatchmakingInterface = Subsystem->GetMatchmakingInterfaceGDK();
93 Вызывает check(MatchmakingInterface.IsValid())
95 Объявляет — FOnlineMatchTicketInfoPtr MatchmakingTicket;
96 Вызывает MatchmakingInterface->GetMatchmakingTicket(ResultSessionName, MatchmakingTicket)
98 Вызывает check(MatchmakingTicket.IsValid())
100 Вызывает MatchmakingTicket->RefreshGDKInfo(GDKSession)
102 Вызывает NumOtherLocalPlayersToAdd.Set(SearchingUserIds.Num() - 1)
103 Записывает в bWasSuccessful значение true
105 Объявляет — XblMultiplayerSessionChangeTypes SessionSubscriptionType = FOnlineSessionMpsdGDK::GetSubscriptionType(SessionSettings);
108 Цикл — for (int32 i = 1; i < SearchingUserIds.Num(); ++i)
110   Объявляет — FUniqueNetIdGDKRef UserNetId(StaticCastSharedRef<const FUniqueNetIdGDK>(SearchingUserIds[i]));
111   Объявляет — auto GDKContext = Subsystem->GetGDKContext(*UserNetId);
112   Если (GDKContext)
114     Вызывает Subsystem->CreateAndDispatchAsyncTaskParallel<FOnlineAsyncTaskGDKRegisterLocalUser>( Subsystem, GDKContext, ResultSessionName, UserNetId, GDKSession, SessionSubscriptionType, FOnRegisterLocalPlayerCompleteDelegate::CreateRaw(this, &FOnlineAsyncTaskGDKCreateMatchSession::OnAddLocalPlayerComplete), TArray<const XblMultiplayerSessionMember*>())
124   Иначе
126     Вызывает UE_LOG_ONLINE_SESSION(Error, TEXT("FOnlineAsyncTaskGDKCreateMatchSession::ProcessResult - no GDK context for user %s"), *UserNetId->ToDebugString())
127     Вызывает OnAddLocalPlayerComplete( *UserNetId, EOnJoinSessionCompleteResult::UnknownError)
```

<a id="sym-538629"></a>

## FOnlineAsyncTaskGDKCreateMatchSession::OnAddLocalPlayerComplete

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/AsyncTasks/OnlineAsyncTaskGDKCreateMatchSession.cpp, строка 149 · function

```
void FOnlineAsyncTaskGDKCreateMatchSession::OnAddLocalPlayerComplete(const FUniqueNetId & PlayerId,EOnJoinSessionCompleteResult::Type Result)
```

AST · строки 149–162

```
151 Если (Result != EOnJoinSessionCompleteResult::Success)
153   Вызывает UE_LOG_ONLINE_SESSION(Error, TEXT("FOnlineAsyncTaskGDKStartMatchmaking::OnAddLocalPlayerComplete: failed to add local player to match session with result %u"), Result)
154   Записывает в bWasSuccessful значение false
157 Объявляет — const int32 PlayersLeftToAdd = NumOtherLocalPlayersToAdd.Decrement();
158 Если (PlayersLeftToAdd <= 0)
160   Записывает в bIsComplete значение true
```

<a id="sym-538630"></a>

## FOnlineAsyncTaskGDKCreateMatchSession::Finalize

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/AsyncTasks/OnlineAsyncTaskGDKCreateMatchSession.cpp, строка 164 · function

```
void FOnlineAsyncTaskGDKCreateMatchSession::Finalize()
```

AST · строки 164–216

```
166 Если (!bWasSuccessful)
169   Если (bSessionCreated)
173     Вызывает CreateDestroyMatchmakingCompleteTask(SessionName, GDKSession, Subsystem, false)
175   Иначе
179     Объявляет — FOnlineMatchmakingInterfaceGDKPtr MatchmakingInterface = Subsystem->GetMatchmakingInterfaceGDK();
180     Вызывает check(MatchmakingInterface.IsValid())
181     Вызывает MatchmakingInterface->RemoveMatchmakingTicket(SessionName)
184   Завершает вызов без значения
188 Вызывает check(GDKSession.IsValid())
190 Объявляет — FOnlineMatchmakingInterfaceGDKPtr MatchmakingInterface = Subsystem->GetMatchmakingInterfaceGDK();
191 Вызывает check(MatchmakingInterface.IsValid())
193 Объявляет — FOnlineMatchTicketInfoPtr MatchmakingTicket;
194 Вызывает MatchmakingInterface->GetMatchmakingTicket(SessionName, MatchmakingTicket)
196 Если (MatchmakingTicket.IsValid() == false || MatchmakingTicket->MatchmakingState == EOnlineGDKMatchmakingState::UserCancelled)
198   Записывает в bWasSuccessful значение false
199   Завершает вызов без значения
202 Записывает в MatchmakingTicket->SessionSettings значение SessionSettings
204 Вызывает MatchmakingTicket->RefreshGDKInfo(GDKSession)
205 Записывает в MatchmakingTicket->MatchmakingState значение EOnlineGDKMatchmakingState::SubmittingInitialTicket
206 Вызывает MatchmakingTicket->SetHostUser(SearchingUser)
209 Вызывает Subsystem->GetSessionInterfaceGDK()->RemoveNamedSession(SessionName)
211 Объявляет — const XblMultiplayerSessionReference* GDKSessionRef = XblMultiplayerSessionSessionReference(GDKSession);
212 Вызывает Subsystem->GetMatchmakingInterfaceGDK()->SubmitMatchingTicket(GDKSession, SessionName, false)
215 Вызывает Subsystem->GetSessionMessageRouter()->SyncInitialSessionState(SessionName, GDKSession)
```

<a id="sym-538631"></a>

## FOnlineAsyncTaskGDKCreateMatchSession::TriggerDelegates

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/AsyncTasks/OnlineAsyncTaskGDKCreateMatchSession.cpp, строка 218 · function

```
void FOnlineAsyncTaskGDKCreateMatchSession::TriggerDelegates()
```

AST · строки 218–233

```
221 Если (!bWasSuccessful && !bSessionCreated)
227   Объявляет — FOnlineMatchmakingInterfaceGDKPtr MatchmakingInterface = Subsystem->GetMatchmakingInterfaceGDK();
228   Вызывает check(MatchmakingInterface.IsValid())
230   Вызывает QUICK_SCOPE_CYCLE_COUNTER(STAT_FOnlineAsyncTaskGDKCreateMatchSession_TriggerDelegates)
231   Вызывает MatchmakingInterface->TriggerOnMatchmakingCompleteDelegates(SessionName, bWasSuccessful)
```

<a id="sym-538632"></a>

## FOnlineAsyncTaskGDKCreateMatchSession::FOnlineAsyncTaskGDKCreateMatchSession

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/AsyncTasks/OnlineAsyncTaskGDKCreateMatchSession.h, строка 19 · prototype

```
FOnlineAsyncTaskGDKCreateMatchSession::FOnlineAsyncTaskGDKCreateMatchSession(FOnlineSubsystemGDK * InLiveSubsystem,const TArray<FUniqueNetIdRef> & InSearchingUserIds,const FName InSessionName,const FOnlineSessionSettings & InSessionSettings,const TSharedRef<FOnlineSessionSearch> & InSearchSettings)
```

Комментарий исходника

```
. Regular Matchmaking should use this constructor
```

<a id="sym-538633"></a>

## FOnlineAsyncTaskGDKCreateMatchSession::~FOnlineAsyncTaskGDKCreateMatchSession

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/AsyncTasks/OnlineAsyncTaskGDKCreateMatchSession.h, строка 27 · prototype

```
FOnlineAsyncTaskGDKCreateMatchSession::~FOnlineAsyncTaskGDKCreateMatchSession()
```

[Разбор связанной реализации](symbols-0539.md#sym-538625)

<a id="sym-538634"></a>

## FOnlineAsyncTaskGDKCreateMatchSession::Initialize

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/AsyncTasks/OnlineAsyncTaskGDKCreateMatchSession.h, строка 29 · prototype

```
void FOnlineAsyncTaskGDKCreateMatchSession::Initialize()
```

[Разбор связанной реализации](symbols-0539.md#sym-538626)

<a id="sym-538635"></a>

## FOnlineAsyncTaskGDKCreateMatchSession::ToString

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/AsyncTasks/OnlineAsyncTaskGDKCreateMatchSession.h, строка 31 · function

```
FString FOnlineAsyncTaskGDKCreateMatchSession::ToString() const
```

Возвращает результат TEXT с аргументами "CreateMatchSession". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 31–31

```
31 Возвращает TEXT("CreateMatchSession")
```

<a id="sym-538636"></a>

## FOnlineAsyncTaskGDKCreateMatchSession::Finalize

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/AsyncTasks/OnlineAsyncTaskGDKCreateMatchSession.h, строка 32 · prototype

```
void FOnlineAsyncTaskGDKCreateMatchSession::Finalize()
```

[Разбор связанной реализации](symbols-0539.md#sym-538630)

<a id="sym-538637"></a>

## FOnlineAsyncTaskGDKCreateMatchSession::TriggerDelegates

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/AsyncTasks/OnlineAsyncTaskGDKCreateMatchSession.h, строка 33 · prototype

```
void FOnlineAsyncTaskGDKCreateMatchSession::TriggerDelegates()
```

[Разбор связанной реализации](symbols-0539.md#sym-538631)

<a id="sym-538638"></a>

## FOnlineAsyncTaskGDKCreateMatchSession::ProcessResult

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/AsyncTasks/OnlineAsyncTaskGDKCreateMatchSession.h, строка 34 · prototype

```
void FOnlineAsyncTaskGDKCreateMatchSession::ProcessResult(bool bWasSuccessful,FName ResultSessionName)
```

[Разбор связанной реализации](symbols-0539.md#sym-538627)

<a id="sym-538639"></a>

## FOnlineAsyncTaskGDKCreateMatchSession::OnAddLocalPlayerComplete

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/AsyncTasks/OnlineAsyncTaskGDKCreateMatchSession.h, строка 49 · prototype

```
void FOnlineAsyncTaskGDKCreateMatchSession::OnAddLocalPlayerComplete(const FUniqueNetId & PlayerId,EOnJoinSessionCompleteResult::Type Result)
```

[Разбор связанной реализации](symbols-0539.md#sym-538629)

<a id="sym-538640"></a>

## FOnlineAsyncTaskGDKCreateSearchHandle::FOnlineAsyncTaskGDKCreateSearchHandle

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/AsyncTasks/OnlineAsyncTaskGDKCreateSearchHandle.cpp, строка 9 · function

```
FOnlineAsyncTaskGDKCreateSearchHandle::FOnlineAsyncTaskGDKCreateSearchHandle(FOnlineSubsystemGDK * InGDKSubsystem,FGDKContextHandle InGDKContext,const XblMultiplayerSessionReference & InSessionReference,const FOnlineSessionSettings & InSessionSettings,const FOnCreateSearchHandleCompleteDelegate & InTaskCompletionDelegate)
```

AST · строки 9–20

```
14 Инициализирует — : FOnlineAsyncTaskGDK(InGDKSubsystem, TEXT("FOnlineAsyncTaskGDKCreateSearchHandle")) , GDKContext(InGDKContext) , SessionReference(InSessionReference) , SessionSettings(InSessionSettings) , TaskCompletionDelegate(InTaskCompletionDelegate)
19 Пустое тело функции.
```

<a id="sym-538641"></a>

## SetNumAttrib

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/AsyncTasks/OnlineAsyncTaskGDKCreateSearchHandle.cpp, строка 23 · function

```
void SetNumAttrib(const FName & SettingName,const FOnlineSessionSetting & InSetting,TArray<XblMultiplayerSessionNumberAttribute> & Attribs)
```

AST · строки 23–30

```
25 Объявляет — T tempValue;
26 Вызывает InSetting.Data.GetValue(tempValue)
27 Объявляет — XblMultiplayerSessionNumberAttribute& Attrib = Attribs.AddZeroed_GetRef();
28 Вызывает FCStringAnsi::Strncpy(Attrib.name, TCHAR_TO_UTF8(*SettingName.ToString().ToLower()), XBL_MULTIPLAYER_SEARCH_HANDLE_MAX_FIELD_LENGTH)
29 Записывает в Attrib.value значение static_cast<double>(tempValue)
```

<a id="sym-538642"></a>

## SetStringAttrib

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/AsyncTasks/OnlineAsyncTaskGDKCreateSearchHandle.cpp, строка 32 · function

```
void SetStringAttrib(const FName & SettingName,const FOnlineSessionSetting & InSetting,TArray<XblMultiplayerSessionStringAttribute> & Attribs)
```

AST · строки 32–37

```
34 Объявляет — XblMultiplayerSessionStringAttribute& Attrib = Attribs.AddZeroed_GetRef();
35 Вызывает FCStringAnsi::Strncpy(Attrib.name, TCHAR_TO_UTF8(*SettingName.ToString().ToLower()), XBL_MULTIPLAYER_SEARCH_HANDLE_MAX_FIELD_LENGTH)
36 Вызывает FCStringAnsi::Strncpy(Attrib.value, TCHAR_TO_UTF8(*FString(InSetting.Data.ToString()).ToLower()), XBL_MULTIPLAYER_SEARCH_HANDLE_MAX_FIELD_LENGTH)
```

<a id="sym-538643"></a>

## FOnlineAsyncTaskGDKCreateSearchHandle::Initialize

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/AsyncTasks/OnlineAsyncTaskGDKCreateSearchHandle.cpp, строка 39 · function

```
void FOnlineAsyncTaskGDKCreateSearchHandle::Initialize()
```

AST · строки 39–126

```
41 Объявляет — TSharedRef<TArray<XblMultiplayerSessionTag>> SearchTags = MakeShared<TArray<XblMultiplayerSessionTag>>();
42 Объявляет — TSharedRef<TArray<XblMultiplayerSessionStringAttribute>> SearchStringAttribs = MakeShared<TArray<XblMultiplayerSessionStringAttribute>>();
43 Объявляет — TSharedRef<TArray<XblMultiplayerSessionNumberAttribute>> SearchNumAttribs = MakeShared<TArray<XblMultiplayerSessionNumberAttribute>>();
45 Цикл — for (FSessionSettings::TConstIterator It(SessionSettings.Settings); It; ++It)
47   Объявляет — const FName& SettingName = It.Key();
48   Объявляет — const FOnlineSessionSetting& SettingValue = It.Value();
51   Если (SettingValue.AdvertisementType >= EOnlineDataAdvertisementType::ViaOnlineService)
53     Выбор ветви — switch (SettingValue.Data.GetType())
55       Ветка EOnlineKeyValuePairDataType::Int32
57         Вызывает SetNumAttrib<int32>(SettingName, SettingValue.Data, *SearchNumAttribs)
58         Выходит из ближайшего цикла или switch — break;
60       Ветка EOnlineKeyValuePairDataType::UInt32
62         Вызывает SetNumAttrib<uint32>(SettingName, SettingValue.Data, *SearchNumAttribs)
63         Выходит из ближайшего цикла или switch — break;
65       Ветка EOnlineKeyValuePairDataType::Int64
67         Вызывает SetNumAttrib<int64>(SettingName, SettingValue.Data, *SearchNumAttribs)
68         Выходит из ближайшего цикла или switch — break;
70       Ветка EOnlineKeyValuePairDataType::UInt64
72         Вызывает SetNumAttrib<uint64>(SettingName, SettingValue.Data, *SearchNumAttribs)
73         Выходит из ближайшего цикла или switch — break;
75       Ветка EOnlineKeyValuePairDataType::Double
77         Вызывает SetNumAttrib<double>(SettingName, SettingValue.Data, *SearchNumAttribs)
78         Выходит из ближайшего цикла или switch — break;
80       Ветка EOnlineKeyValuePairDataType::Float
82         Вызывает SetNumAttrib<float>(SettingName, SettingValue.Data, *SearchNumAttribs)
83         Выходит из ближайшего цикла или switch — break;
85       Ветка EOnlineKeyValuePairDataType::Bool
87         Вызывает SetNumAttrib<bool>(SettingName, SettingValue.Data, *SearchNumAttribs)
88         Выходит из ближайшего цикла или switch — break;
91       Ветка EOnlineKeyValuePairDataType::String
92       Ветка EOnlineKeyValuePairDataType::Json
93       Ветка EOnlineKeyValuePairDataType::Blob
95         Вызывает SetStringAttrib(SettingName, SettingValue.Data, *SearchStringAttribs)
96         Выходит из ближайшего цикла или switch — break;
99       Ветка default
105 Объявляет — XblMultiplayerSessionTag* SearchTagsPtr = (SearchTags->Num() > 0) ? SearchTags->GetData() : nullptr;
107 Объявляет — XblMultiplayerSessionStringAttribute* SearchStringAttribsPtr = (SearchStringAttribs->Num() > 0) ? SearchStringAttribs->GetData() : nullptr;
108 Объявляет — XblMultiplayerSessionNumberAttribute* SearchNumAttribsPtr = (SearchNumAttribs->Num() > 0) ? SearchNumAttribs->GetData() : nullptr;
110 Объявляет — HRESULT Result = XblMultiplayerCreateSearchHandleAsync(GDKContext, &SessionReference, SearchTagsPtr, SearchTags->Num(), SearchNumAttribsPtr, SearchNumAttribs->Num(), SearchStringAttribsPtr, SearchStringAttribs->Num(), *AsyncBlock);
119 Если (Result != S_OK)
121   Вызывает UE_LOG_ONLINE_SESSION(Error, TEXT("Error starting XblMultiplayerCreateSearchHandleAsync, error: (0x%0.8X)."), Result)
123   Записывает в bWasSuccessful значение false
124   Записывает в bIsComplete значение true
```

<a id="sym-538644"></a>

## FOnlineAsyncTaskGDKCreateSearchHandle::ProcessResults

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/AsyncTasks/OnlineAsyncTaskGDKCreateSearchHandle.cpp, строка 128 · function

```
void FOnlineAsyncTaskGDKCreateSearchHandle::ProcessResults()
```

AST · строки 128–144

```
131 Объявляет — HRESULT Result = XblMultiplayerCreateSearchHandleResult(*AsyncBlock, nullptr);
132 Если (Result == S_OK)
134   Вызывает UE_LOG_ONLINE_SESSION(Verbose, TEXT("Created search handle for session."))
135   Записывает в bWasSuccessful значение true
136   Записывает в bIsComplete значение true
138 Иначе
140   Вызывает UE_LOG_ONLINE_SESSION(Error, TEXT("Failed to create search handle, error: (0x%0.8X)."), Result)
141   Записывает в bWasSuccessful значение false
142   Записывает в bIsComplete значение true
```

<a id="sym-538645"></a>

## FOnlineAsyncTaskGDKCreateSearchHandle::TriggerDelegates

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/AsyncTasks/OnlineAsyncTaskGDKCreateSearchHandle.cpp, строка 146 · function

```
void FOnlineAsyncTaskGDKCreateSearchHandle::TriggerDelegates()
```

AST · строки 146–150

```
148 Вызывает QUICK_SCOPE_CYCLE_COUNTER(STAT_FOnlineAsyncTaskGDKCreateSearchHandle_TriggerDelegates)
149 Вызывает TaskCompletionDelegate.ExecuteIfBound(bWasSuccessful)
```

<a id="sym-538646"></a>

## DECLARE_DELEGATE_OneParam

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/AsyncTasks/OnlineAsyncTaskGDKCreateSearchHandle.h, строка 13 · prototype

```
DECLARE_DELEGATE_OneParam(FOnCreateSearchHandleCompleteDelegate,bool)
```

Явное объявление · строки 13–13

```
Объявляет одноадресный делегат. Аргументы объявления — (FOnCreateSearchHandleCompleteDelegate,bool). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:48  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-538647"></a>

## FOnlineAsyncTaskGDKCreateSearchHandle::FOnlineAsyncTaskGDKCreateSearchHandle

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/AsyncTasks/OnlineAsyncTaskGDKCreateSearchHandle.h, строка 22 · prototype

```
FOnlineAsyncTaskGDKCreateSearchHandle::FOnlineAsyncTaskGDKCreateSearchHandle(FOnlineSubsystemGDK * InGDKSubsystem,FGDKContextHandle InLiveContext,const XblMultiplayerSessionReference & InSessionReference,const FOnlineSessionSettings & SessionSettings,const FOnCreateSearchHandleCompleteDelegate & InTaskCompletionDelegate)
```

[Разбор связанной реализации](symbols-0539.md#sym-538640)

<a id="sym-538648"></a>

## FOnlineAsyncTaskGDKCreateSearchHandle::~FOnlineAsyncTaskGDKCreateSearchHandle

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/AsyncTasks/OnlineAsyncTaskGDKCreateSearchHandle.h, строка 27 · prototype

```
FOnlineAsyncTaskGDKCreateSearchHandle::~FOnlineAsyncTaskGDKCreateSearchHandle()
```

Явное объявление · строки 27–27

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-538649"></a>

## FOnlineAsyncTaskGDKCreateSearchHandle::ToString

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/AsyncTasks/OnlineAsyncTaskGDKCreateSearchHandle.h, строка 30 · function

```
FString FOnlineAsyncTaskGDKCreateSearchHandle::ToString() const
```

Возвращает результат TEXT с аргументами "FOnlineAsyncTaskGDKCreateSearchHandle". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 30–30

```
30 Возвращает TEXT("FOnlineAsyncTaskGDKCreateSearchHandle")
```

<a id="sym-538650"></a>

## FOnlineAsyncTaskGDKCreateSearchHandle::Initialize

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/AsyncTasks/OnlineAsyncTaskGDKCreateSearchHandle.h, строка 32 · prototype

```
void FOnlineAsyncTaskGDKCreateSearchHandle::Initialize()
```

[Разбор связанной реализации](symbols-0539.md#sym-538643)

<a id="sym-538651"></a>

## FOnlineAsyncTaskGDKCreateSearchHandle::ProcessResults

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/AsyncTasks/OnlineAsyncTaskGDKCreateSearchHandle.h, строка 33 · prototype

```
void FOnlineAsyncTaskGDKCreateSearchHandle::ProcessResults()
```

[Разбор связанной реализации](symbols-0539.md#sym-538644)

<a id="sym-538652"></a>

## FOnlineAsyncTaskGDKCreateSearchHandle::TriggerDelegates

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/AsyncTasks/OnlineAsyncTaskGDKCreateSearchHandle.h, строка 35 · prototype

```
void FOnlineAsyncTaskGDKCreateSearchHandle::TriggerDelegates()
```

[Разбор связанной реализации](symbols-0539.md#sym-538645)

<a id="sym-538653"></a>

## FOnlineAsyncTaskGDKCreateSession::FOnlineAsyncTaskGDKCreateSession

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/AsyncTasks/OnlineAsyncTaskGDKCreateSession.cpp, строка 11 · function

```
FOnlineAsyncTaskGDKCreateSession::FOnlineAsyncTaskGDKCreateSession(FOnlineSubsystemGDK * const InSubsystem,FGDKContextHandle InGDKContext,const FUniqueNetIdRef InUserId,const FName InSessionName,FGDKMultiplayerSessionHandle InGDKSession,const bool bInWriteSession,const bool bInSetActivity,FOnGDKCreateSessionComplete InTaskCompletionDelegate)
```

AST · строки 11–28

```
20 Инициализирует — : FOnlineAsyncTaskGDKSafeWriteSession(InSubsystem, TEXT("FOnlineAsyncTaskGDKCreateSession"), InGDKContext, InSessionName, InGDKSession) , UserId(InUserId) , bSetActivity(bInSetActivity) , bWriteSession(bInWriteSession) , TaskCompletionDelegate(InTaskCompletionDelegate)
26 Вызывает check(Subsystem)
27 Записывает в SessionWriteMode значение XblMultiplayerSessionWriteMode::CreateNew
```

<a id="sym-538654"></a>

## FOnlineAsyncTaskGDKCreateSession::Initialize

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/AsyncTasks/OnlineAsyncTaskGDKCreateSession.cpp, строка 30 · function

```
void FOnlineAsyncTaskGDKCreateSession::Initialize()
```

AST · строки 30–41

```
33 Если (bWriteSession)
35   Вызывает FOnlineAsyncTaskGDKSafeWriteSession::Initialize()
37 Иначе
39   Записывает в bIsComplete значение true
```

<a id="sym-538655"></a>

## FOnlineAsyncTaskGDKCreateSession::ProcessWriteSessionResult

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/AsyncTasks/OnlineAsyncTaskGDKCreateSession.cpp, строка 43 · function

```
void FOnlineAsyncTaskGDKCreateSession::ProcessWriteSessionResult()
```

AST · строки 43–91

```
47 Объявляет — FGDKMultiplayerSessionHandle NewGDKSession;
48 Объявляет — HRESULT Result = XblMultiplayerWriteSessionByHandleResult(*WriteSessionAsyncBlock, NewGDKSession.GetInitReference());
49 Вызывает UE_LOG_ONLINE_SESSION(Log, TEXT("FOnlineAsyncTaskGDKCreateSession::ProcessWriteSessionResult:  XblMultiplayerWriteSessionByHandleResult, Result: (0x%0.8X)."), Result)
51 Если (Result == S_OK)
53   Если (XAsyncGetStatus(*WriteSessionAsyncBlock, false) == HTTP_E_STATUS_PRECOND_FAILED)
55     Вызывает Retry()
56     Завершает вызов без значения
58   Записывает в GDKSession значение NewGDKSession
59   Записывает в GDKSessionReference значение XblMultiplayerSessionSessionReference(GDKSession)
60   Записывает в bWasSuccessful значение true
62 Иначе
62   Если (Result == HTTP_E_STATUS_PRECOND_FAILED)
64     Вызывает Retry()
65     Завершает вызов без значения
67   Иначе
69     Вызывает OnFailed()
70     Завершает вызов без значения
73 Если (bWasSuccessful && SessionWriteMode == XblMultiplayerSessionWriteMode::CreateNew)
76   Записывает в SessionWriteMode значение XblMultiplayerSessionWriteMode::UpdateExisting
78   Объявляет — FOnlineSessionGDKPtr SessionInterface = Subsystem->GetSessionInterfaceGDK();
79   Вызывает check(SessionInterface)
81   Объявляет — FUniqueNetIdGDKRef GDKUserId = StaticCastSharedRef<const FUniqueNetIdGDK>(UserId);
82   Вызывает SessionInterface->GetMpsdImpl()->SetHostOnCreatedSession(GDKSession, GDKUserId->ToUint64())
85   Вызывает Retry()
87 Иначе
89   Записывает в bIsComplete значение true
```

<a id="sym-538656"></a>

## FOnlineAsyncTaskGDKCreateSession::Finalize

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/AsyncTasks/OnlineAsyncTaskGDKCreateSession.cpp, строка 93 · function

```
void FOnlineAsyncTaskGDKCreateSession::Finalize()
```

AST · строки 93–167

```
95 Объявляет — FOnlineSessionGDKPtr SessionInterface = Subsystem->GetSessionInterfaceGDK();
96 Вызывает check(SessionInterface)
97 Объявляет — const TSharedPtr<FOnlineSessionMpsdGDK>& SessionInterfaceMpsd = SessionInterface->GetMpsdImpl();
99 Если (bWasSuccessful)
101   Объявляет — FUniqueNetIdGDKRef GDKUserId = StaticCastSharedRef<const FUniqueNetIdGDK>(UserId);
102   Объявляет — bool bSetHostSuccessfully = SessionInterfaceMpsd->SetHostOnCreatedSession(GDKSession, GDKUserId->ToUint64());
105   Объявляет — FNamedOnlineSessionPtr NamedSession = SessionInterface->GetNamedSessionPtr(SessionName);
106   Если (!NamedSession.IsValid())
108     Записывает в bWasSuccessful значение false
109     Завершает вызов без значения
112   Если (bSetHostSuccessfully)
114     Записывает в NamedSession->bHosting значение true
115     Записывает в NamedSession->HostingPlayerNum значение SessionInterfaceMpsd->GetHostingPlayerNum(*UserId)
115     Операция — ;
116     Вызывает SessionInterfaceMpsd->DetermineSessionHost(SessionName, GDKSession)
118   Иначе
120     Записывает в NamedSession->HostingPlayerNum значение INDEX_NONE
121     Записывает в NamedSession->OwningUserId значение UserId
124   Объявляет — FOnlineSessionInfoMpsdGDKPtr NewSessionInfo = MakeShared<FOnlineSessionInfoMpsdGDK>(GDKSession);
125   Вызывает NewSessionInfo->SetSessionReady()
126   Записывает в NamedSession->SessionInfo значение NewSessionInfo
127   Записывает в NamedSession->SessionState значение EOnlineSessionState::Pending
129   Вызывает SessionInterfaceMpsd->ReadSettingsFromGDKSessionJson(GDKSession, *NamedSession)
131   Если (bSetActivity && GDKSessionReference)
133     Вызывает SessionInterfaceMpsd->SetUserActiveSessionActivity(*StaticCastSharedRef<const FUniqueNetIdGDK>(UserId), GDKSession)
137 Если (bWriteSession)
139   Вызывает FOnlineAsyncTaskGDKSafeWriteSession::Finalize()
141   Если (!bWasSuccessful)
144     Объявляет — FName LambdaSessionName = SessionName;
145     Объявляет — FGDKMultiplayerSessionHandle LambdaSessionHandle = GDKSession;
147     Вызывает Subsystem->ExecuteNextTick([LambdaSessionName, LambdaSessionHandle, SessionInterface]() { if (LambdaSessionHandle.IsValid()) { XblMultiplayerSessionLeave(LambdaSessionHandle); } SessionInterface->RemoveNamedSession(LambdaSessionName); })
158 Если (bWasSuccessful)
161   Объявляет — FSessionMessageRouterPtr MessageRouter = Subsystem->GetSessionMessageRouter();
162   Если (MessageRouter.IsValid())
164     Вызывает MessageRouter->SyncInitialSessionState(SessionName, GDKSession)
```

<a id="sym-538657"></a>

## FOnlineAsyncTaskGDKCreateSession::Finalize::__anon18a4d15a0102

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/AsyncTasks/OnlineAsyncTaskGDKCreateSession.cpp, строка 148 · function

```
FOnlineAsyncTaskGDKCreateSession::Finalize::__anon18a4d15a0102()
```

Лямбда AST · строки 148–154

```
147 Захват лямбды — [LambdaSessionName, LambdaSessionHandle, SessionInterface]
149 Если (LambdaSessionHandle.IsValid())
151   Вызывает XblMultiplayerSessionLeave(LambdaSessionHandle)
153 Вызывает SessionInterface->RemoveNamedSession(LambdaSessionName)
```

<a id="sym-538658"></a>

## FOnlineAsyncTaskGDKCreateSession::TriggerDelegates

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/AsyncTasks/OnlineAsyncTaskGDKCreateSession.cpp, строка 169 · function

```
void FOnlineAsyncTaskGDKCreateSession::TriggerDelegates()
```

AST · строки 169–173

```
171 Вызывает QUICK_SCOPE_CYCLE_COUNTER(STAT_FOnlineAsyncTaskGDKCreateSession_TriggerDelegates)
172 Вызывает TaskCompletionDelegate.ExecuteIfBound(bWasSuccessful, SessionName)
```

<a id="sym-538659"></a>

## FOnlineAsyncTaskGDKCreateSession::DECLARE_DELEGATE_TwoParams

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/AsyncTasks/OnlineAsyncTaskGDKCreateSession.h, строка 18 · prototype

```
FOnlineAsyncTaskGDKCreateSession::DECLARE_DELEGATE_TwoParams(FOnGDKCreateSessionComplete,bool,FName)
```

Явное объявление · строки 18–18

```
Объявляет одноадресный делегат. Аргументы объявления — (FOnGDKCreateSessionComplete,bool,FName). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:57  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void(Param1Type, Param2Type))
```

<a id="sym-538660"></a>

## FOnlineAsyncTaskGDKCreateSession::FOnlineAsyncTaskGDKCreateSession

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/AsyncTasks/OnlineAsyncTaskGDKCreateSession.h, строка 42 · prototype

```
FOnlineAsyncTaskGDKCreateSession::FOnlineAsyncTaskGDKCreateSession(FOnlineSubsystemGDK * const InSubsystem,FGDKContextHandle InGDKContext,const FUniqueNetIdRef InUserId,const FName InSessionName,FGDKMultiplayerSessionHandle InGDKSession,const bool bInWriteSession,const bool bInSetActivity,FOnGDKCreateSessionComplete InTaskCompletionDelegate)
```

[Разбор связанной реализации](symbols-0539.md#sym-538653)

Комментарий исходника

```
Constructor

@param InSessionInterface The session that created this task
@param InUserIndex Index of the user who created this task
@param InCreator User who created this task
@param InSessionName Name of the session to create
```

<a id="sym-538661"></a>

## FOnlineAsyncTaskGDKCreateSession::Initialize

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/AsyncTasks/OnlineAsyncTaskGDKCreateSession.h, строка 53 · prototype

```
void FOnlineAsyncTaskGDKCreateSession::Initialize()
```

[Разбор связанной реализации](symbols-0539.md#sym-538654)

Комментарий исходника

```
FOnlineAsyncItem
```

<a id="sym-538662"></a>

## FOnlineAsyncTaskGDKCreateSession::ToString

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/AsyncTasks/OnlineAsyncTaskGDKCreateSession.h, строка 54 · function

```
FString FOnlineAsyncTaskGDKCreateSession::ToString() const
```

AST с фрагментами · строки 54–54

```
54 Возвращает FString::Printf(TEXT("FOnlineAsyncTaskGDKCreateSession SessionName: %s bWasSuccessful: %d"), *SessionName.ToString(), bWasSuccessful.operator bool())
```

<a id="sym-538663"></a>

## FOnlineAsyncTaskGDKCreateSession::Finalize

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/AsyncTasks/OnlineAsyncTaskGDKCreateSession.h, строка 55 · prototype

```
void FOnlineAsyncTaskGDKCreateSession::Finalize()
```

[Разбор связанной реализации](symbols-0539.md#sym-538656)

<a id="sym-538664"></a>

## FOnlineAsyncTaskGDKCreateSession::ProcessWriteSessionResult

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/AsyncTasks/OnlineAsyncTaskGDKCreateSession.h, строка 56 · prototype

```
void FOnlineAsyncTaskGDKCreateSession::ProcessWriteSessionResult()
```

[Разбор связанной реализации](symbols-0539.md#sym-538655)

<a id="sym-538665"></a>

## FOnlineAsyncTaskGDKCreateSession::TriggerDelegates

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/AsyncTasks/OnlineAsyncTaskGDKCreateSession.h, строка 57 · prototype

```
void FOnlineAsyncTaskGDKCreateSession::TriggerDelegates()
```

[Разбор связанной реализации](symbols-0539.md#sym-538658)

<a id="sym-538666"></a>

## FOnlineAsyncTaskGDKCreateSession::UpdateSession

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/AsyncTasks/OnlineAsyncTaskGDKCreateSession.h, строка 58 · function

```
bool FOnlineAsyncTaskGDKCreateSession::UpdateSession(FGDKMultiplayerSessionHandle Session)
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 58–58

```
58 Возвращает true
```

<a id="sym-538667"></a>

## CreateDestroyMatchmakingCompleteTask

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/AsyncTasks/OnlineAsyncTaskGDKDestroySession.cpp, строка 20 · function

```
THIRD_PARTY_INCLUDES_START THIRD_PARTY_INCLUDES_END void CreateDestroyMatchmakingCompleteTask(FName SessionName,FGDKMultiplayerSessionHandle Session,FOnlineSubsystemGDK * Subsystem,bool bWasSuccessful)
```

AST · строки 20–76

```
26 Вызывает check(IsInGameThread())
27 Вызывает check(Subsystem)
29 Объявляет — FOnlineMatchmakingInterfaceGDKPtr MatchmakingInt = Subsystem->GetMatchmakingInterfaceGDK();
30 Вызывает check(MatchmakingInt.IsValid())
32 Если (!Session.IsValid())
34   Вызывает UE_LOG_ONLINE_SESSION(Warning, TEXT("Unable to leave session %s, session gone. bWasSuccessful: 0"), *SessionName.ToString())
37   Вызывает FOnlineAsyncTaskGDKDestroySessionBase::RemoveAndCleanupSession(Subsystem, SessionName)
39   Вызывает QUICK_SCOPE_CYCLE_COUNTER(STAT_OnlineAsyncTaskGDKDestroySession_CreateDestroyMatchmakingCompleteTask_Delegate)
40   Вызывает MatchmakingInt->TriggerOnMatchmakingCompleteDelegates(SessionName, false)
41   Завершает вызов без значения
44 Объявляет — const FOnlineIdentityGDKPtr IdentityInt = Subsystem->GetIdentityGDK();
45 Вызывает check(IdentityInt.IsValid())
47 Объявляет — uint64 NumberOfMembers = 0;
48 Объявляет — const XblMultiplayerSessionMember* Members;
50 Вызывает XblMultiplayerSessionMembers(Session, &Members, &NumberOfMembers)
53 Объявляет — const XblMultiplayerSessionMember* Member = Members;
54 Цикл — for (int i = 0; i < NumberOfMembers; ++i, ++Member)
56   Объявляет — FUniqueNetIdGDKRef MemberId = FUniqueNetIdGDK::Create(Member->Xuid);
57   Объявляет — FGDKUserHandle MemberUser = IdentityInt->GetUserForUniqueNetId(*MemberId);
58   Если (MemberUser.IsValid())
61     Объявляет — FGDKContextHandle UserContext = Subsystem->GetGDKContext(MemberUser);
62     Вызывает check(UserContext)
64     Вызывает UE_LOG_ONLINE_SESSION(Log, TEXT("Leaving session %s for user %lld"), *SessionName.ToString(), Member->Xuid)
65     Вызывает Subsystem->CreateAndDispatchAsyncTaskSerial<FOnlineAsyncTaskGDKDestroyMatchmakingSession>(Subsystem, UserContext, SessionName, Session)
66     Завершает вызов без значения
70 Вызывает UE_LOG_ONLINE_SESSION(Log, TEXT("Finished leaving Session %s for all local-members bWasSuccessful: 0"), *SessionName.ToString())
72 Вызывает FOnlineAsyncTaskGDKDestroySessionBase::RemoveAndCleanupSession(Subsystem, SessionName)
74 Вызывает QUICK_SCOPE_CYCLE_COUNTER(STAT_OnlineAsyncTaskGDKDestroySession_CreateDestroyMatchmakingCompleteTask_Delegate)
75 Вызывает MatchmakingInt->TriggerOnMatchmakingCompleteDelegates(SessionName, false)
```

<a id="sym-538668"></a>

## CreateDestroyTask

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/AsyncTasks/OnlineAsyncTaskGDKDestroySession.cpp, строка 78 · function

```
void CreateDestroyTask(FName SessionName,FGDKMultiplayerSessionHandle Session,FOnlineSubsystemGDK * Subsystem,bool bWasSuccessful,const FOnDestroySessionCompleteDelegate & CompletionDelegate)
```

AST · строки 78–146

```
85 Вызывает check(IsInGameThread())
86 Вызывает check(Subsystem)
88 Объявляет — FOnlineSessionGDKPtr SessionInt = Subsystem->GetSessionInterfaceGDK();
89 Вызывает check(SessionInt.IsValid())
91 Если (!Session.IsValid())
94   Вызывает UE_LOG_ONLINE_SESSION(Warning, TEXT("Unable to leave session %s, session gone? bWasSuccessful: %d"), *SessionName.ToString(), bWasSuccessful)
95   Вызывает FOnlineAsyncTaskGDKDestroySessionBase::RemoveAndCleanupSession(Subsystem, SessionName)
97   Вызывает QUICK_SCOPE_CYCLE_COUNTER(STAT_OnlineAsyncTaskGDKDestroySession_CreateDestroyTask_SessionInvalid_CompletionDelegate)
98   Вызывает CompletionDelegate.ExecuteIfBound(SessionName, bWasSuccessful)
101   Вызывает QUICK_SCOPE_CYCLE_COUNTER(STAT_OnlineAsyncTaskGDKDestroySession_CreateDestroyTask_SessionInvalid_OnDestroySessionComplete)
102   Вызывает SessionInt->TriggerOnDestroySessionCompleteDelegates(SessionName, bWasSuccessful)
104   Завершает вызов без значения
107 Объявляет — const FOnlineIdentityGDKPtr IdentityInt = Subsystem->GetIdentityGDK();
108 Вызывает check(IdentityInt.IsValid())
111 Объявляет — uint64 NumberOfMembers = 0;
112 Объявляет — const XblMultiplayerSessionMember* Members;
114 Вызывает XblMultiplayerSessionMembers(Session, &Members, &NumberOfMembers)
117 Объявляет — const XblMultiplayerSessionMember* Member = Members;
118 Цикл — for (int i = 0; i < NumberOfMembers; ++i, ++Member)
120   Объявляет — FUniqueNetIdGDKRef MemberId = FUniqueNetIdGDK::Create(Member->Xuid);
121   Объявляет — FGDKUserHandle MemberUser = IdentityInt->GetUserForUniqueNetId(*MemberId);
122   Если (MemberUser.IsValid())
125     Объявляет — FGDKContextHandle UserContext = Subsystem->GetGDKContext(MemberUser);
126     Если (UserContext.IsValid())
128       Вызывает UE_LOG_ONLINE_SESSION(Log, TEXT("Leaving session %s for user %llu"), *SessionName.ToString(), Member->Xuid)
129       Вызывает Subsystem->CreateAndDispatchAsyncTaskSerial<FOnlineAsyncTaskGDKDestroySession>(Subsystem, UserContext, SessionName, Session, CompletionDelegate)
130       Завершает вызов без значения
135 Вызывает UE_LOG_ONLINE_SESSION(Log, TEXT("Finished leaving Session %s for all local-members bWasSuccessful: %d"), *SessionName.ToString(), bWasSuccessful)
137 Вызывает FOnlineAsyncTaskGDKDestroySessionBase::RemoveAndCleanupSession(Subsystem, SessionName)
139 Вызывает QUICK_SCOPE_CYCLE_COUNTER(STAT_OnlineAsyncTaskGDKDestroySession_CreateDestroyTask_NoLocalUser_CompletionDelegate)
140 Вызывает CompletionDelegate.ExecuteIfBound(SessionName, bWasSuccessful)
143 Вызывает QUICK_SCOPE_CYCLE_COUNTER(STAT_OnlineAsyncTaskGDKDestroySession_CreateDestroyTask_NoLocalUser_OnDestroySessionComplete)
144 Вызывает SessionInt->TriggerOnDestroySessionCompleteDelegates(SessionName, bWasSuccessful)
```

<a id="sym-538669"></a>

## FOnlineAsyncTaskGDKDestroySessionBase::UpdateSession

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/AsyncTasks/OnlineAsyncTaskGDKDestroySession.cpp, строка 148 · function

```
bool FOnlineAsyncTaskGDKDestroySessionBase::UpdateSession(FGDKMultiplayerSessionHandle Session)
```

AST · строки 148–156

```
150 Вызывает UE_LOG_ONLINE(VeryVerbose, TEXT("FOnlineAsyncTaskGDKDestroySessionBase::UpdateSession begin"))
151 Объявляет — HRESULT Result = XblMultiplayerSessionLeave(Session);
152 Записывает в bLeaveSuccessful значение (Result == S_OK)
154 Вызывает UE_LOG_ONLINE(VeryVerbose, TEXT("FOnlineAsyncTaskGDKDestroySessionBase::UpdateSession end Result: (0x%0.8X)."), Result)
155 Возвращает true
```

<a id="sym-538670"></a>

## FOnlineAsyncTaskGDKDestroySessionBase::RemoveAndCleanupSession

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/AsyncTasks/OnlineAsyncTaskGDKDestroySession.cpp, строка 158 · function

```
void FOnlineAsyncTaskGDKDestroySessionBase::RemoveAndCleanupSession(FOnlineSubsystemGDK * const Subsystem,const FName SessionName)
```

AST · строки 158–182

```
160 Объявляет — FOnlineSessionGDKPtr SessionInt = Subsystem->GetSessionInterfaceGDK();
161 Объявляет — FOnlineMatchmakingInterfaceGDKPtr MatchmakingInt = Subsystem->GetMatchmakingInterface();
163 Вызывает SessionInt->RemoveNamedSession(SessionName)
164 Вызывает MatchmakingInt->RemoveMatchmakingTicket(SessionName)
167 Если (SessionInt->GetNumSessions() == 0)
169   Объявляет — IOnlineVoicePtr VoiceInt = Subsystem->GetVoiceInterface();
170   Если (VoiceInt.IsValid())
172     Если (!Subsystem->IsDedicated())
175       Вызывает VoiceInt->UnregisterLocalTalkers()
179     Вызывает VoiceInt->RemoveAllRemoteTalkers()
```

<a id="sym-538671"></a>

## FOnlineAsyncTaskGDKDestroyMatchmakingSession::Finalize

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/AsyncTasks/OnlineAsyncTaskGDKDestroySession.cpp, строка 184 · function

```
void FOnlineAsyncTaskGDKDestroyMatchmakingSession::Finalize()
```

AST · строки 184–190

```
186 Вызывает FOnlineAsyncTaskGDKSafeWriteSession::Finalize()
189 Вызывает CreateDestroyMatchmakingCompleteTask(GetSessionName(), GetLatestGDKSession(), Subsystem, bWasSuccessful)
```

<a id="sym-538672"></a>

## FOnlineAsyncTaskGDKDestroySession::Finalize

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/AsyncTasks/OnlineAsyncTaskGDKDestroySession.cpp, строка 192 · function

```
void FOnlineAsyncTaskGDKDestroySession::Finalize()
```

AST · строки 192–219

```
194 Вызывает FOnlineAsyncTaskGDKSafeWriteSession::Finalize()
196 Если (bLeaveSuccessful)
199   Вызывает CreateDestroyTask(GetSessionName(), GetLatestGDKSession(), Subsystem, bWasSuccessful, CompletionDelegate)
201 Иначе
204   Объявляет — FOnlineSessionGDKPtr SessionInt = Subsystem->GetSessionInterfaceGDK();
205   Вызывает check(SessionInt.IsValid())
207   Вызывает UE_LOG_ONLINE_SESSION(Log, TEXT("User failed to leave Session %s. Destroying session."), *SessionName.ToString())
209   Вызывает FOnlineAsyncTaskGDKDestroySessionBase::RemoveAndCleanupSession(Subsystem, SessionName)
211   Вызывает QUICK_SCOPE_CYCLE_COUNTER(STAT_FOnlineAsyncTaskGDKDestroySession_Finalize_CompletionDelegate)
212   Вызывает CompletionDelegate.ExecuteIfBound(SessionName, bWasSuccessful)
215   Вызывает QUICK_SCOPE_CYCLE_COUNTER(STAT_FOnlineAsyncTaskGDKDestroySession_Finalize_OnDestroySessionComplete)
216   Вызывает SessionInt->TriggerOnDestroySessionCompleteDelegates(SessionName, bWasSuccessful)
```

<a id="sym-538673"></a>

## FOnlineAsyncTaskGDKDestroySessionBase::FOnlineAsyncTaskGDKDestroySessionBase

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/AsyncTasks/OnlineAsyncTaskGDKDestroySession.h, строка 25 · function

```
FOnlineAsyncTaskGDKDestroySessionBase::FOnlineAsyncTaskGDKDestroySessionBase(FOnlineSubsystemGDK * const InSubsystem,const FString & AsyncTaskName,FGDKContextHandle InContext,const FName InSessionName,FGDKMultiplayerSessionHandle InGDKSession)
```

AST · строки 25–34

```
32 Инициализирует — : FOnlineAsyncTaskGDKSafeWriteSession(InSubsystem, AsyncTaskName, InContext, InSessionName, InGDKSession)
33 Пустое тело функции.
```

<a id="sym-538674"></a>

## FOnlineAsyncTaskGDKDestroySessionBase::ToString

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/AsyncTasks/OnlineAsyncTaskGDKDestroySession.h, строка 37 · function

```
FString FOnlineAsyncTaskGDKDestroySessionBase::ToString() const
```

AST · строки 37–37

```
37 Возвращает FString::Printf(TEXT("FOnlineAsyncTaskGDKDestroySessionBase %s"), *GetAsyncSafeWriteTaskInfoString())
```

<a id="sym-538675"></a>

## FOnlineAsyncTaskGDKDestroySessionBase::RemoveAndCleanupSession

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/AsyncTasks/OnlineAsyncTaskGDKDestroySession.h, строка 40 · prototype

```
void FOnlineAsyncTaskGDKDestroySessionBase::RemoveAndCleanupSession(FOnlineSubsystemGDK * const Subsystem,const FName SessionName)
```

[Разбор связанной реализации](symbols-0539.md#sym-538670)

Комментарий исходника

```
Triggers the appropriate delegate based on DelegateType
```

<a id="sym-538676"></a>

## FOnlineAsyncTaskGDKDestroySessionBase::UpdateSession

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/AsyncTasks/OnlineAsyncTaskGDKDestroySession.h, строка 47 · prototype

```
bool FOnlineAsyncTaskGDKDestroySessionBase::UpdateSession(FGDKMultiplayerSessionHandle Session)
```

[Разбор связанной реализации](symbols-0539.md#sym-538669)

Комментарий исходника

```
FOnlineAsyncTaskLiveSafeWriteSession
```

<a id="sym-538677"></a>

## FOnlineAsyncTaskGDKDestroyMatchmakingSession::FOnlineAsyncTaskGDKDestroyMatchmakingSession

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/AsyncTasks/OnlineAsyncTaskGDKDestroySession.h, строка 67 · function

```
FOnlineAsyncTaskGDKDestroyMatchmakingSession::FOnlineAsyncTaskGDKDestroyMatchmakingSession(FOnlineSubsystemGDK * const InSubsystem,FGDKContextHandle InContext,const FName InSessionName,FGDKMultiplayerSessionHandle InGDKSession)
```

AST · строки 67–75

```
73 Инициализирует — : FOnlineAsyncTaskGDKDestroySessionBase(InSubsystem, TEXT("FOnlineAsyncTaskGDKDestroyMatchmakingSession"), InContext, InSessionName, InGDKSession)
74 Пустое тело функции.
```

<a id="sym-538678"></a>

## FOnlineAsyncTaskGDKDestroyMatchmakingSession::ToString

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/AsyncTasks/OnlineAsyncTaskGDKDestroySession.h, строка 78 · function

```
FString FOnlineAsyncTaskGDKDestroyMatchmakingSession::ToString() const
```

AST · строки 78–78

```
78 Возвращает FString::Printf(TEXT("FOnlineAsyncTaskGDKDestroyMatchmakingSession %s"), *GetAsyncSafeWriteTaskInfoString())
```

<a id="sym-538679"></a>

## FOnlineAsyncTaskGDKDestroyMatchmakingSession::Finalize

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/AsyncTasks/OnlineAsyncTaskGDKDestroySession.h, строка 79 · prototype

```
void FOnlineAsyncTaskGDKDestroyMatchmakingSession::Finalize()
```

[Разбор связанной реализации](symbols-0539.md#sym-538671)

<a id="sym-538680"></a>

## FOnlineAsyncTaskGDKDestroySession::FOnlineAsyncTaskGDKDestroySession

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/AsyncTasks/OnlineAsyncTaskGDKDestroySession.h, строка 96 · function

```
FOnlineAsyncTaskGDKDestroySession::FOnlineAsyncTaskGDKDestroySession(FOnlineSubsystemGDK * const InSubsystem,FGDKContextHandle InContext,const FName InSessionName,FGDKMultiplayerSessionHandle InGDKSession,const FOnDestroySessionCompleteDelegate & InCompletionDelegate)
```

AST · строки 96–106

```
103 Инициализирует — : FOnlineAsyncTaskGDKDestroySessionBase(InSubsystem, TEXT("FOnlineAsyncTaskGDKDestroySession"), InContext, InSessionName, InGDKSession) , CompletionDelegate(InCompletionDelegate)
105 Пустое тело функции.
```

<a id="sym-538681"></a>

## FOnlineAsyncTaskGDKDestroySession::ToString

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/AsyncTasks/OnlineAsyncTaskGDKDestroySession.h, строка 109 · function

```
FString FOnlineAsyncTaskGDKDestroySession::ToString() const
```

AST · строки 109–109

```
109 Возвращает FString::Printf(TEXT("FOnlineAsyncTaskGDKDestroySession %s"), *GetAsyncSafeWriteTaskInfoString())
```

<a id="sym-538682"></a>

## FOnlineAsyncTaskGDKDestroySession::Finalize

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/AsyncTasks/OnlineAsyncTaskGDKDestroySession.h, строка 110 · prototype

```
void FOnlineAsyncTaskGDKDestroySession::Finalize()
```

[Разбор связанной реализации](symbols-0539.md#sym-538672)

<a id="sym-538683"></a>

## CreateDestroyMatchmakingCompleteTask

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/AsyncTasks/OnlineAsyncTaskGDKDestroySession.h, строка 116 · prototype

```
void CreateDestroyMatchmakingCompleteTask(FName SessionName,FGDKMultiplayerSessionHandle Session,FOnlineSubsystemGDK * Subsystem,bool bWasSuccessful)
```

Реализация для этой записи пока не установлена.

<a id="sym-538684"></a>

## CreateDestroyTask

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/AsyncTasks/OnlineAsyncTaskGDKDestroySession.h, строка 121 · prototype

```
void CreateDestroyTask(FName SessionName,FGDKMultiplayerSessionHandle Session,FOnlineSubsystemGDK * Subsystem,bool bWasSuccessful,const FOnDestroySessionCompleteDelegate & CompletionDelegate)
```

[Разбор связанной реализации](symbols-0539.md#sym-538668)

<a id="sym-538685"></a>

## FOnlineAsyncTaskGDKFindSessionById::FOnlineAsyncTaskGDKFindSessionById

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/AsyncTasks/OnlineAsyncTaskGDKFindSessionById.cpp, строка 10 · function

```
FOnlineAsyncTaskGDKFindSessionById::FOnlineAsyncTaskGDKFindSessionById(FOnlineSubsystemGDK * InGDKSubsystem,FGDKContextHandle InGDKContext,const int32 InLocalUserNum,FString && InSessionIdString,const FOnSingleSessionResultCompleteDelegate & InDelegate)
```

AST · строки 10–25

```
15 Инициализирует — : FOnlineAsyncTaskGDK(InGDKSubsystem, TEXT("FOnlineAsyncTaskGDKFindSessionById")) , LocalUserNum(InLocalUserNum) , SessionIdString(MoveTemp(InSessionIdString)) , Delegate(InDelegate) , OnlineError(false) , GDKContext(InGDKContext) , SessionReference() , bFindByHandle(false)
24 Вызывает FMemory::Memzero(&InviteHandle, sizeof(InviteHandle))
```

<a id="sym-538686"></a>

## FOnlineAsyncTaskGDKFindSessionById::FOnlineAsyncTaskGDKFindSessionById

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/AsyncTasks/OnlineAsyncTaskGDKFindSessionById.cpp, строка 27 · function

```
FOnlineAsyncTaskGDKFindSessionById::FOnlineAsyncTaskGDKFindSessionById(FOnlineSubsystemGDK * InGDKSubsystem,FGDKContextHandle InGDKContext,const int32 InLocalUserNum,const XblMultiplayerSessionReference * InSessionReference,const FOnSingleSessionResultCompleteDelegate & InDelegate)
```

AST · строки 27–43

```
32 Инициализирует — : FOnlineAsyncTaskGDK(InGDKSubsystem, TEXT("FOnlineAsyncTaskGDKFindSessionById")) , LocalUserNum(InLocalUserNum) , SessionIdString(FString()) , Delegate(InDelegate) , OnlineError(false) , GDKContext(InGDKContext) , SessionReference(*InSessionReference) , bFindByHandle(false)
41 Вызывает check(TCString<ANSICHAR>::Strlen(SessionReference.SessionName) > 0)
42 Вызывает FMemory::Memzero(&InviteHandle, sizeof(InviteHandle))
```

<a id="sym-538687"></a>

## FOnlineAsyncTaskGDKFindSessionById::FOnlineAsyncTaskGDKFindSessionById

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/AsyncTasks/OnlineAsyncTaskGDKFindSessionById.cpp, строка 45 · function

```
FOnlineAsyncTaskGDKFindSessionById::FOnlineAsyncTaskGDKFindSessionById(FOnlineSubsystemGDK * InGDKSubsystem,FGDKContextHandle InGDKContext,const int32 InLocalUserNum,XblMultiplayerInviteHandle InInviteHandle,const FOnSingleSessionResultCompleteDelegate & InDelegate)
```

AST · строки 45–60

```
50 Инициализирует — : FOnlineAsyncTaskGDK(InGDKSubsystem, TEXT("FOnlineAsyncTaskGDKFindSessionById")) , LocalUserNum(InLocalUserNum) , SessionIdString(FString()) , Delegate(InDelegate) , OnlineError(false) , GDKContext(InGDKContext) , SessionReference() , InviteHandle(InInviteHandle) , bFindByHandle(true)
59 Пустое тело функции.
```

<a id="sym-538688"></a>

## FOnlineAsyncTaskGDKFindSessionById::FOnlineAsyncTaskGDKFindSessionById

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/AsyncTasks/OnlineAsyncTaskGDKFindSessionById.cpp, строка 62 · function

```
FOnlineAsyncTaskGDKFindSessionById::FOnlineAsyncTaskGDKFindSessionById(FOnlineSubsystemGDK * InGDKSubsystem,FGDKContextHandle InGDKContext,const int32 InLocalUserNum,const char * InSessionHandleId,const FOnSingleSessionResultCompleteDelegate & InDelegate)
```

AST · строки 62–77

```
67 Инициализирует — : FOnlineAsyncTaskGDK(InGDKSubsystem, TEXT("FOnlineAsyncTaskGDKFindSessionById")) , LocalUserNum(InLocalUserNum) , SessionIdString(FString()) , Delegate(InDelegate) , OnlineError(false) , GDKContext(InGDKContext) , SessionReference() , bFindByHandle(true)
76 Вызывает FMemory::Memcpy(InviteHandle.Data, InSessionHandleId, XBL_GUID_LENGTH)
```

<a id="sym-538689"></a>

## FOnlineAsyncTaskGDKFindSessionById::Initialize

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/AsyncTasks/OnlineAsyncTaskGDKFindSessionById.cpp, строка 79 · function

```
void FOnlineAsyncTaskGDKFindSessionById::Initialize()
```

AST · строки 79–111

```
81 Вызывает UE_LOG_ONLINE_SESSION(Verbose, TEXT("Attempting to find Session by Id %s"), *SessionIdString)
83 Объявляет — HRESULT Result = S_OK;
86 Если (!bFindByHandle && !TCString<ANSICHAR>::Strlen(SessionReference.SessionName))
88   Записывает в Result значение XblMultiplayerSessionReferenceParseFromUriPath(TCHAR_TO_UTF8(*SessionIdString), &SessionReference)
91 Если (Result == S_OK)
93   Если (!bFindByHandle)
95     Записывает в Result значение XblMultiplayerGetSessionAsync(GDKContext, &SessionReference, *AsyncBlock)
97   Иначе
99     Записывает в Result значение XblMultiplayerGetSessionByHandleAsync(GDKContext, InviteHandle.Data, *AsyncBlock)
102 Иначе
104   Вызывает UE_LOG_ONLINE_SESSION(Error, TEXT("Error starting FindSessionById query, error: (0x%08X)."), Result)
106   Записывает в bWasSuccessful значение false
107   Записывает в bIsComplete значение true
110 Завершает вызов без значения
```

<a id="sym-538690"></a>

## FOnlineAsyncTaskGDKFindSessionById::ProcessResults

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/AsyncTasks/OnlineAsyncTaskGDKFindSessionById.cpp, строка 113 · function

```
void FOnlineAsyncTaskGDKFindSessionById::ProcessResults()
```

AST с фрагментами · строки 113–143

```
115 Объявляет — FGDKMultiplayerSessionHandle GDKSession;
116 Объявляет — HRESULT Result = S_OK;
118 Если (bFindByHandle)
120   Записывает в Result значение XblMultiplayerGetSessionByHandleResult(*AsyncBlock, GDKSession.GetInitReference())
122 Иначе
124   Записывает в Result значение XblMultiplayerGetSessionResult(*AsyncBlock, GDKSession.GetInitReference())
127 Если (Result == S_OK && GDKSession.IsValid())
129   Объявляет — FString HostDisplayName;
130   Объявляет — FOnlineSessionGDKPtr SessionInterface = Subsystem->GetSessionInterfaceGDK();
131   Вызывает check(SessionInterface.IsValid())
132   Записывает в SearchResult значение SessionInterface->GetMpsdImpl()->CreateSearchResultFromSession(GDKSession, HostDisplayName, GDKContext)
134   Записывает в bWasSuccessful значение true
135   Записывает в OnlineError.bSucceeded значение true
137 Иначе
139   Вызывает UE_LOG_ONLINE_SESSION(Error, TEXT("Error during FindSessionById, error: (0x%08X). Session isValid= %s "), Result, GDKSession.IsValid()? TEXT("true"): TEXT("false"))
140   Записывает в bWasSuccessful значение false
142 Записывает в bIsComplete значение true
```

<a id="sym-538691"></a>

## FOnlineAsyncTaskGDKFindSessionById::TriggerDelegates

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/AsyncTasks/OnlineAsyncTaskGDKFindSessionById.cpp, строка 145 · function

```
void FOnlineAsyncTaskGDKFindSessionById::TriggerDelegates()
```

AST · строки 145–149

```
147 Вызывает QUICK_SCOPE_CYCLE_COUNTER(STAT_FOnlineAsyncTaskGDKFindSessionById_TriggerDelegates)
148 Вызывает Delegate.ExecuteIfBound(LocalUserNum, OnlineError.bSucceeded, SearchResult)
```

<a id="sym-538692"></a>

## FOnlineAsyncTaskGDKFindSessionById::FOnlineAsyncTaskGDKFindSessionById

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/AsyncTasks/OnlineAsyncTaskGDKFindSessionById.h, строка 19 · prototype

```
FOnlineAsyncTaskGDKFindSessionById::FOnlineAsyncTaskGDKFindSessionById(FOnlineSubsystemGDK * InGDKSubsystem,FGDKContextHandle InGDKContext,const int32 InLocalUserNum,FString && InSessionIdString,const FOnSingleSessionResultCompleteDelegate & InDelegate)
```

[Разбор связанной реализации](symbols-0539.md#sym-538685)

<a id="sym-538693"></a>

## FOnlineAsyncTaskGDKFindSessionById::FOnlineAsyncTaskGDKFindSessionById

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/AsyncTasks/OnlineAsyncTaskGDKFindSessionById.h, строка 25 · prototype

```
FOnlineAsyncTaskGDKFindSessionById::FOnlineAsyncTaskGDKFindSessionById(FOnlineSubsystemGDK * InGDKSubsystem,FGDKContextHandle InGDKContext,const int32 InLocalUserNum,const XblMultiplayerSessionReference * InSessionReference,const FOnSingleSessionResultCompleteDelegate & InDelegate)
```

[Разбор связанной реализации](symbols-0539.md#sym-538686)

<a id="sym-538694"></a>

## FOnlineAsyncTaskGDKFindSessionById::FOnlineAsyncTaskGDKFindSessionById

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/AsyncTasks/OnlineAsyncTaskGDKFindSessionById.h, строка 31 · prototype

```
FOnlineAsyncTaskGDKFindSessionById::FOnlineAsyncTaskGDKFindSessionById(FOnlineSubsystemGDK * InGDKSubsystem,FGDKContextHandle InGDKContext,const int32 InLocalUserNum,XblMultiplayerInviteHandle InInviteHandle,const FOnSingleSessionResultCompleteDelegate & InDelegate)
```

[Разбор связанной реализации](symbols-0539.md#sym-538687)

<a id="sym-538695"></a>

## FOnlineAsyncTaskGDKFindSessionById::FOnlineAsyncTaskGDKFindSessionById

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/AsyncTasks/OnlineAsyncTaskGDKFindSessionById.h, строка 37 · prototype

```
FOnlineAsyncTaskGDKFindSessionById::FOnlineAsyncTaskGDKFindSessionById(FOnlineSubsystemGDK * InGDKSubsystem,FGDKContextHandle InGDKContext,const int32 InLocalUserNum,const char * InSessionHandleId,const FOnSingleSessionResultCompleteDelegate & InDelegate)
```

[Разбор связанной реализации](symbols-0539.md#sym-538688)

<a id="sym-538696"></a>

## FOnlineAsyncTaskGDKFindSessionById::~FOnlineAsyncTaskGDKFindSessionById

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/AsyncTasks/OnlineAsyncTaskGDKFindSessionById.h, строка 43 · prototype

```
FOnlineAsyncTaskGDKFindSessionById::~FOnlineAsyncTaskGDKFindSessionById()
```

Явное объявление · строки 43–43

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-538697"></a>

## FOnlineAsyncTaskGDKFindSessionById::ToString

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/AsyncTasks/OnlineAsyncTaskGDKFindSessionById.h, строка 46 · function

```
FString FOnlineAsyncTaskGDKFindSessionById::ToString() const
```

AST · строки 46–46

```
46 Возвращает FString::Printf(TEXT("FOnlineAsyncTaskGDKFindSessionById bSuccessful: %d LocalUserNum: %d SessionId: %s Error: %s"), OnlineError.bSucceeded, LocalUserNum, *SessionIdString, *OnlineError.ErrorCode)
```

<a id="sym-538698"></a>

## FOnlineAsyncTaskGDKFindSessionById::Initialize

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/AsyncTasks/OnlineAsyncTaskGDKFindSessionById.h, строка 48 · prototype

```
void FOnlineAsyncTaskGDKFindSessionById::Initialize()
```

[Разбор связанной реализации](symbols-0539.md#sym-538689)

<a id="sym-538699"></a>

## FOnlineAsyncTaskGDKFindSessionById::ProcessResults

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/AsyncTasks/OnlineAsyncTaskGDKFindSessionById.h, строка 49 · prototype

```
void FOnlineAsyncTaskGDKFindSessionById::ProcessResults()
```

[Разбор связанной реализации](symbols-0539.md#sym-538690)

<a id="sym-538700"></a>

## FOnlineAsyncTaskGDKFindSessionById::TriggerDelegates

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/AsyncTasks/OnlineAsyncTaskGDKFindSessionById.h, строка 51 · prototype

```
void FOnlineAsyncTaskGDKFindSessionById::TriggerDelegates()
```

[Разбор связанной реализации](symbols-0539.md#sym-538691)

<a id="sym-538701"></a>

## FOnlineAsyncTaskGDKFindSessionsBySearchHandle::FOnlineAsyncTaskGDKFindSessionsBySearchHandle

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/AsyncTasks/OnlineAsyncTaskGDKFindSessionsBySearchHandle.cpp, строка 14 · function

```
FOnlineAsyncTaskGDKFindSessionsBySearchHandle::FOnlineAsyncTaskGDKFindSessionsBySearchHandle(FOnlineSubsystemGDK * InSubsystemGDK,FOnlineSessionGDK * InSessionInterface,FGDKContextHandle InGDKContext,TSharedPtr<FOnlineSessionSearch> InSearchSettings)
```

AST · строки 14–26

```
19 Инициализирует — : FOnlineAsyncTaskGDK(InSubsystemGDK, TEXT("FOnlineAsyncTaskGDKFindSessionsBySearchHandle")) , SearchSettings(InSearchSettings) , SessionInterface(InSessionInterface) , GDKContext(InGDKContext) , NumExpectedResults(0)
25 Вызывает check(SessionInterface)
```

<a id="sym-538702"></a>

## FOnlineAsyncTaskGDKFindSessionsBySearchHandle::Initialize

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/AsyncTasks/OnlineAsyncTaskGDKFindSessionsBySearchHandle.cpp, строка 28 · function

```
void FOnlineAsyncTaskGDKFindSessionsBySearchHandle::Initialize()
```

AST · строки 28–126

```
31 Вызывает SearchSettings->SearchResults.Empty()
35 Объявляет — FString QueryString;
36 Перебор — for (auto SearchParam : SearchSettings->QuerySettings.SearchParams)
38   Объявляет — double NumericValue = 0.0f;
39   Объявляет — const FString& SettingName = SearchParam.Key.ToString();
40   Объявляет — const FVariantData& SettingValue = SearchParam.Value.Data;
41   Если (SettingValue.ToString().IsEmpty() || !SettingName.Equals(SEARCH_KEYWORDS.ToString()))
43     Переходит к следующей итерации — continue;
46   Если (!QueryString.IsEmpty())
48     Вызывает QueryString.Append(TEXT(" and "))
51   Объявляет — EOnlineComparisonOp::Type ComparisonOp = SearchParam.Value.ComparisonOp;
52   Объявляет — FString ComparisonString = TEXT("eq");
53   Выбор ветви — switch (ComparisonOp)
55     Ветка EOnlineComparisonOp::Equals
58       Выходит из ближайшего цикла или switch — break;
61     Ветка EOnlineComparisonOp::NotEquals
63       Записывает в ComparisonString значение TEXT("ne")
64       Выходит из ближайшего цикла или switch — break;
67     Ветка EOnlineComparisonOp::GreaterThanEquals
69       Записывает в ComparisonString значение TEXT("ge")
70       Выходит из ближайшего цикла или switch — break;
73     Ветка EOnlineComparisonOp::GreaterThan
75       Записывает в ComparisonString значение TEXT("gt")
76       Выходит из ближайшего цикла или switch — break;
79     Ветка EOnlineComparisonOp::LessThanEquals
81       Записывает в ComparisonString значение TEXT("le")
82       Выходит из ближайшего цикла или switch — break;
85     Ветка EOnlineComparisonOp::LessThan
87       Записывает в ComparisonString значение TEXT("lt")
88       Выходит из ближайшего цикла или switch — break;
91     Ветка default
93       Вызывает UE_LOG_ONLINE_SESSION(Warning, TEXT("Comparison Operation %s not supported in GDK session queries. Defaulting to EQ"), EOnlineComparisonOp::ToString(ComparisonOp))
97   Если (SettingValue.IsNumeric())
99     Вызывает QueryString.Append(FString::Printf(TEXT("numbers/%s %s %s"), *SettingName.ToLower(), *ComparisonString, *SettingValue.ToString()))
101   Иначе
103     Вызывает QueryString.Append(FString::Printf(TEXT("tolower(strings/%s) %s '%s'"), *SettingName.ToLower(), *ComparisonString, *SettingValue.ToString().ToLower()))
107 Вызывает UE_LOG_ONLINE_SESSION(Log, TEXT("Searching for Search Handles with query string: %s"), *QueryString)
109 Объявляет — const ANSICHAR* Scid = nullptr;
110 Вызывает XblGetScid(&Scid)
112 Объявляет — FString SessionTemplateName;
113 Вызывает SearchSettings->QuerySettings.Get(SETTING_SESSION_TEMPLATE_NAME, SessionTemplateName)
114 Если (SessionTemplateName.IsEmpty())
116   Записывает в SessionTemplateName значение FName(NAME_GameSession).ToString()
119 Объявляет — HRESULT Result = XblMultiplayerGetSearchHandlesAsync(GDKContext, Scid, TCHAR_TO_UTF8(*SessionTemplateName), "", true, TCHAR_TO_UTF8(*QueryString), nullptr, *AsyncBlock);
120 Если (Result != S_OK)
122   Записывает в bWasSuccessful значение false
123   Записывает в bIsComplete значение true
124   Завершает вызов без значения
```

<a id="sym-538703"></a>

## FOnlineAsyncTaskGDKFindSessionsBySearchHandle::ProcessResults

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/AsyncTasks/OnlineAsyncTaskGDKFindSessionsBySearchHandle.cpp, строка 128 · function

```
void FOnlineAsyncTaskGDKFindSessionsBySearchHandle::ProcessResults()
```

AST с фрагментами · строки 128–186

```
130 Объявляет — HRESULT Result = XblMultiplayerGetSearchHandlesResultCount(*AsyncBlock, &NumExpectedResults);
131 Если (Result == S_OK)
133   Если (NumExpectedResults == 0)
135     Записывает в SearchSettings->SearchState значение EOnlineAsyncTaskState::Done
136     Записывает в SessionInterface->GetMpsdImpl()->CurrentSessionSearch значение nullptr
138     Записывает в bWasSuccessful значение true
139     Записывает в bIsComplete значение true
140     Завершает вызов без значения
142   Иначе
144     Объявляет — TArray<XblMultiplayerSearchHandle> QueryResults;
145     Вызывает QueryResults.Reserve(NumExpectedResults)
146     Записывает в Result значение XblMultiplayerGetSearchHandlesResult(*AsyncBlock, QueryResults.GetData(), NumExpectedResults)
147     Если (Result == S_OK)
149       Вызывает QueryResults.SetNumUninitialized(NumExpectedResults)
150       Перебор — for (const XblMultiplayerSearchHandle& QueryResult : QueryResults)
152         Объявляет — const char* SessionId = nullptr;
153         Записывает в Result значение XblMultiplayerSearchHandleGetId(QueryResult, &SessionId)
154         Если (Result == S_OK)
156           Объявляет — FString HostDisplayName;
157           Объявляет — FOnlineSessionGDKPtr SessionInterfaceLocal = Subsystem->GetSessionInterfaceGDK();
158           Вызывает check(SessionInterfaceLocal.IsValid())
159           Объявляет — FGDKMultiplayerSearchHandle SearchHandle(QueryResult);
160           Объявляет — FOnlineSessionSearchResult SearchResult = SessionInterfaceLocal->GetMpsdImpl()->CreateSearchResultFromSearchHandle(SearchHandle, HostDisplayName, GDKContext);
161           Вызывает OnGetSingleSessionComplete(0, true, SearchResult)
163         Иначе
165           Операция — --NumExpectedResults
167           Если (NumExpectedResults == 0)
169             Записывает в bWasSuccessful значение false
170             Записывает в bIsComplete значение true
177 Иначе
179   Вызывает UE_LOG_ONLINE_SESSION(Log, TEXT("MultiplayerService::GetSessionsAsync with 0x%0.8X"), Result)
181   Записывает в SessionInterface->GetMpsdImpl()->CurrentSessionSearch значение nullptr
182   Записывает в SearchSettings->SearchState значение EOnlineAsyncTaskState::Failed
183   Записывает в bWasSuccessful значение false
184   Записывает в bIsComplete значение true
```

<a id="sym-538704"></a>

## FOnlineAsyncTaskGDKFindSessionsBySearchHandle::OnGetSingleSessionComplete

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/AsyncTasks/OnlineAsyncTaskGDKFindSessionsBySearchHandle.cpp, строка 188 · function

```
void FOnlineAsyncTaskGDKFindSessionsBySearchHandle::OnGetSingleSessionComplete(int32 LocalUserNum,bool bSucceeded,const FOnlineSessionSearchResult & SearchResult)
```

AST · строки 188–224

```
191 Объявляет — FScopeLock Lock(&SessionInterface->GetMpsdImpl()->SessionResultLock);
193 Если (bSucceeded)
195   Объявляет — FString HostDisplayName;
196   Объявляет — TSharedPtr<FOnlineSessionInfoMpsdGDK> GDKSessionInfo = StaticCastSharedPtr<FOnlineSessionInfoMpsdGDK>(SearchResult.Session.SessionInfo);
197   Объявляет — const XblMultiplayerSessionMember* HostMember = SessionInterface->GetMpsdImpl()->GetGDKSessionHost(GDKSessionInfo->GetGDKMultiplayerSession());
198   Если (HostMember)
201     Записывает в HostDisplayName значение UTF8_TO_TCHAR(HostMember->Gamertag)
203   Иначе
205     Записывает в HostDisplayName значение TEXT("Unknown Host")
208   Вызывает SearchSettings->SearchResults.Add(SearchResult)
211 Иначе
213   Вызывает UE_LOG_ONLINE_SESSION(Log, TEXT("A MultiplayerService::GetCurrentSessionAsync call failed"))
216 Операция — --NumExpectedResults
218 Если (NumExpectedResults == 0)
220   Записывает в bWasSuccessful значение true
221   Записывает в bIsComplete значение true
```

<a id="sym-538705"></a>

## FOnlineAsyncTaskGDKFindSessionsBySearchHandle::Finalize

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/AsyncTasks/OnlineAsyncTaskGDKFindSessionsBySearchHandle.cpp, строка 227 · function

```
void FOnlineAsyncTaskGDKFindSessionsBySearchHandle::Finalize()
```

AST · строки 227–254

```
229 Если (bWasSuccessful != false)
246   Записывает в SearchSettings->SearchState значение EOnlineAsyncTaskState::Done
248 Иначе
250   Записывает в SearchSettings->SearchState значение EOnlineAsyncTaskState::Failed
253 Записывает в SessionInterface->GetMpsdImpl()->CurrentSessionSearch значение nullptr
```

<a id="sym-538706"></a>

## FOnlineAsyncTaskGDKFindSessionsBySearchHandle::TriggerDelegates

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/AsyncTasks/OnlineAsyncTaskGDKFindSessionsBySearchHandle.cpp, строка 256 · function

```
void FOnlineAsyncTaskGDKFindSessionsBySearchHandle::TriggerDelegates()
```

AST · строки 256–260

```
258 Вызывает QUICK_SCOPE_CYCLE_COUNTER(STAT_FOnlineAsyncTaskGDKFindSessionsBySearchHandle_TriggerDelegates)
259 Вызывает SessionInterface->TriggerOnFindSessionsCompleteDelegates(bWasSuccessful)
```

<a id="sym-538707"></a>

## FOnlineAsyncTaskGDKFindSessionsBySearchHandle::FOnlineAsyncTaskGDKFindSessionsBySearchHandle

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/AsyncTasks/OnlineAsyncTaskGDKFindSessionsBySearchHandle.h, строка 33 · prototype

```
FOnlineAsyncTaskGDKFindSessionsBySearchHandle::FOnlineAsyncTaskGDKFindSessionsBySearchHandle(FOnlineSubsystemGDK * InSubsystemGDK,FOnlineSessionGDK * InSessionInterface,FGDKContextHandle GDKContext,TSharedPtr<FOnlineSessionSearch> InSearchSettings)
```

[Разбор связанной реализации](symbols-0539.md#sym-538701)

<a id="sym-538708"></a>

## FOnlineAsyncTaskGDKFindSessionsBySearchHandle::ToString

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/AsyncTasks/OnlineAsyncTaskGDKFindSessionsBySearchHandle.h, строка 40 · function

```
FString FOnlineAsyncTaskGDKFindSessionsBySearchHandle::ToString() const
```

Возвращает результат TEXT с аргументами "FOnlineAsyncTaskGDKFindSessionsBySearchHandle". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 40–40

```
40 Возвращает TEXT("FOnlineAsyncTaskGDKFindSessionsBySearchHandle")
```

<a id="sym-538709"></a>

## FOnlineAsyncTaskGDKFindSessionsBySearchHandle::Initialize

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/AsyncTasks/OnlineAsyncTaskGDKFindSessionsBySearchHandle.h, строка 41 · prototype

```
void FOnlineAsyncTaskGDKFindSessionsBySearchHandle::Initialize()
```

[Разбор связанной реализации](symbols-0539.md#sym-538702)

<a id="sym-538710"></a>

## FOnlineAsyncTaskGDKFindSessionsBySearchHandle::ProcessResults

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/AsyncTasks/OnlineAsyncTaskGDKFindSessionsBySearchHandle.h, строка 42 · prototype

```
void FOnlineAsyncTaskGDKFindSessionsBySearchHandle::ProcessResults()
```

[Разбор связанной реализации](symbols-0539.md#sym-538703)

<a id="sym-538711"></a>

## FOnlineAsyncTaskGDKFindSessionsBySearchHandle::Finalize

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/AsyncTasks/OnlineAsyncTaskGDKFindSessionsBySearchHandle.h, строка 43 · prototype

```
void FOnlineAsyncTaskGDKFindSessionsBySearchHandle::Finalize()
```

[Разбор связанной реализации](symbols-0539.md#sym-538705)

<a id="sym-538712"></a>

## FOnlineAsyncTaskGDKFindSessionsBySearchHandle::TriggerDelegates

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/AsyncTasks/OnlineAsyncTaskGDKFindSessionsBySearchHandle.h, строка 44 · prototype

```
void FOnlineAsyncTaskGDKFindSessionsBySearchHandle::TriggerDelegates()
```

[Разбор связанной реализации](symbols-0539.md#sym-538706)

<a id="sym-538713"></a>

## FOnlineAsyncTaskGDKFindSessionsBySearchHandle::OnGetSingleSessionComplete

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/AsyncTasks/OnlineAsyncTaskGDKFindSessionsBySearchHandle.h, строка 45 · prototype

```
void FOnlineAsyncTaskGDKFindSessionsBySearchHandle::OnGetSingleSessionComplete(int32 LocalUserNum,bool bSucceeded,const FOnlineSessionSearchResult & SearchResult)
```

[Разбор связанной реализации](symbols-0539.md#sym-538704)

<a id="sym-538714"></a>

## FOnlineAsyncTaskGDKGameSessionReady::FOnlineAsyncTaskGDKGameSessionReady

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/AsyncTasks/OnlineAsyncTaskGDKGameSessionReady.cpp, строка 20 · function

```
THIRD_PARTY_INCLUDES_START THIRD_PARTY_INCLUDES_END FOnlineAsyncTaskGDKGameSessionReady::FOnlineAsyncTaskGDKGameSessionReady(FOnlineSubsystemGDK * InSubsystem,FGDKContextHandle InContext,FName InSessionName,const XblMultiplayerSessionReference * InGameSessionRef)
```

AST · строки 20–30

```
25 Инициализирует — : FOnlineAsyncTaskGDK(InSubsystem, TEXT("FOnlineAsyncTaskGDKGameSessionReady"), 0) , SessionName(InSessionName) , GameSessionRef(InGameSessionRef) , GDKContext(InContext)
29 Пустое тело функции.
```

<a id="sym-538715"></a>

## FOnlineAsyncTaskGDKGameSessionReady::Initialize

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/AsyncTasks/OnlineAsyncTaskGDKGameSessionReady.cpp, строка 32 · function

```
void FOnlineAsyncTaskGDKGameSessionReady::Initialize()
```

AST · строки 32–67

```
35 Вызывает check(GDKContext.IsValid())
37 Объявляет — HRESULT Result = S_OK;
38 Объявляет — FNamedOnlineSession* const NamedSession = Subsystem->GetSessionInterfaceGDK()->GetNamedSession(SessionName);
39 Если (NamedSession->SessionInfo.IsValid())
41   Если (StaticCastSharedPtr<FOnlineSessionInfoMpsdGDK>(NamedSession->SessionInfo)->GetGDKMultiplayerSearchHandle().IsValid())
43     Объявляет — const char* HandleID = nullptr;
44     Записывает в Result значение XblMultiplayerSearchHandleGetId(StaticCastSharedPtr<FOnlineSessionInfoMpsdGDK>(NamedSession->SessionInfo)->GetGDKMultiplayerSearchHandle(), &HandleID)
45     Если (Result == S_OK)
47       Записывает в Result значение XblMultiplayerGetSessionByHandleAsync(GDKContext, HandleID, *AsyncBlock)
48       Если (Result != S_OK)
50         Вызывает UE_LOG_ONLINE_SESSION(Warning, L"Failed to find session with result 0x%0.8X", Result)
53     Иначе
55       Вызывает UE_LOG_ONLINE_SESSION(Warning, L"Failed get search handleID with result 0x%0.8X", Result)
58   Иначе
60     Записывает в Result значение XblMultiplayerGetSessionAsync(GDKContext, StaticCastSharedPtr<FOnlineSessionInfoMpsdGDK>(NamedSession->SessionInfo)->GetGDKMultiplayerSessionRef(), *AsyncBlock)
63 Иначе
65   Записывает в Result значение XblMultiplayerGetSessionAsync(GDKContext, GameSessionRef, *AsyncBlock)
```

<a id="sym-538716"></a>

## FOnlineAsyncTaskGDKGameSessionReady::ProcessResults

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/AsyncTasks/OnlineAsyncTaskGDKGameSessionReady.cpp, строка 69 · function

```
void FOnlineAsyncTaskGDKGameSessionReady::ProcessResults()
```

AST · строки 69–253

```
71 Объявляет — HRESULT Result = XblMultiplayerGetSessionResult(*AsyncBlock, GDKSession.GetInitReference());
73 Если (Result == S_OK)
75   Если (GDKSession.IsValid())
77     Вызывает UE_LOG_ONLINE_SESSION(Log, L"FOnlineAsyncTaskGDKGameSessionReady::ProcessResults - Session ready!")
79     Объявляет — auto SessionInterface = StaticCastSharedPtr<FOnlineSessionGDK>(Subsystem->GetSessionInterface());
82     Вызывает SessionInterface->GetMpsdImpl()->SetCurrentUserActive(GDKSession, true)
84     Объявляет — FNamedOnlineSession* const NamedSession = SessionInterface->GetNamedSession(SessionName);
86     Если (NamedSession->SessionSettings.bIsDedicated)
88       Объявляет — const XblMultiplayerSessionProperties* SessionProperties = XblMultiplayerSessionSessionProperties(GDKSession);
89       Если (SessionProperties && SessionProperties->ServerConnectionStringCandidatesCount)
91         Объявляет — const FUTF8ToTCHAR HostAddress(SessionProperties->ServerConnectionStringCandidates[0]);
92         Объявляет — FString HostAddressString(HostAddress.Get());
93         Записывает в HostAddr значение FOnlineSessionMpsdGDK::GetAddrFromSecureDeviceAddressBase64(HostAddressString)
95       Иначе
97         Вызывает UE_LOG_ONLINE_SESSION(Warning, L"FOnlineAsyncTaskGDKGameSessionReady::ProcessResults - No server candidate for dedicated session")
98         Записывает в HostAddr значение TSharedPtr<FInternetAddr>()
100       Записывает в bWasSuccessful значение true
101       Записывает в bIsComplete значение true
103     Иначе
105       Объявляет — const XblMultiplayerSessionMember* CurrentHost = FOnlineSessionMpsdGDK::GetGDKSessionHost(GDKSession);
111       Если (!CurrentHost || (TCString<ANSICHAR>::Strlen(CurrentHost->DeviceToken.Value) <= 0))
113         Объявляет — const XblDeviceToken* deviceTokens = nullptr;
114         Объявляет — size_t deviceTokensCount = 0;
115         Записывает в Result значение XblMultiplayerSessionHostCandidates( GDKSession, &deviceTokens, &deviceTokensCount )
120         Вызывает UE_LOG_ONLINE_SESSION(Log, L"FOnlineAsyncTaskGDKGameSessionReady::ProcessResults - No Current host")
121         Если (FAILED(Result) || deviceTokensCount == 0)
123           Объявляет — const XblMultiplayerSessionMember* AssumedHost = nullptr;
124           Объявляет — const XblMultiplayerSessionMember* Members = nullptr;
125           Объявляет — uint64 NumMembers = 0;
126           Записывает в Result значение XblMultiplayerSessionMembers(GDKSession, &Members, &NumMembers)
127           Если (SUCCEEDED(Result) && NumMembers > 0)
129             Записывает в AssumedHost значение &Members[0]
131           Если (AssumedHost != nullptr)
133             Вызывает UE_LOG_ONLINE_SESSION(Warning, L"FOnlineAsyncTaskGDKGameSessionReady::ProcessResults - Player 0 id = %hs", AssumedHost->DeviceToken.Value)
135             Если (AssumedHost->IsCurrentUser)
137               Вызывает XblMultiplayerSessionSetHostDeviceToken(GDKSession, AssumedHost->DeviceToken)
138               Вызывает UE_LOG_ONLINE_SESSION(Warning, L"FOnlineAsyncTaskGDKGameSessionReady::ProcessResults - I am first player become host %hs", AssumedHost->DeviceToken.Value)
140             Иначе
143               Вызывает UE_LOG_ONLINE_SESSION(Warning, L"FOnlineAsyncTaskGDKGameSessionReady::ProcessResults - I wasn't first player, assuming someone else is going to host")
145               Объявляет — FSessionSettings* HostMemberSettings = NamedSession->SessionSettings.MemberSettings.Find(FUniqueNetIdGDK::Create(AssumedHost->Xuid));
147               Если (!HostMemberSettings || !HostMemberSettings->Find(FName("Registered")))
149                 Вызывает UE_LOG_ONLINE_SESSION(Warning, L"FOnlineAsyncTaskGDKGameSessionReady::ProcessResults - I wasn't first player, waiting to see if someone else becomes host")
150                 Вызывает Sleep(2500)
151                 Записывает в bWaitAndTryAgain значение true
152                 Записывает в bWasSuccessful значение false
153                 Записывает в bIsComplete значение true
154                 Завершает вызов без значения
156               Иначе
158                 Вызывает UE_LOG_ONLINE_SESSION(Warning, L"FOnlineAsyncTaskGDKGameSessionReady::ProcessResults - I wasn't first player, but the first player is ready to host")
159                 Вызывает XblMultiplayerSessionSetHostDeviceToken(GDKSession, AssumedHost->DeviceToken)
160                 Записывает в CurrentHost значение AssumedHost
164           Иначе
166             Вызывает UE_LOG_ONLINE_SESSION(Log, L"FOnlineAsyncTaskGDKGameSessionReady::ProcessResults - No host candidates. We will not try and host")
169         Иначе
169           Если (const XblMultiplayerSessionMember* CurrentUser = XblMultiplayerSessionCurrentUser(GDKSession))
171             Цикл — for (size_t i = 0; i < deviceTokensCount; ++i)
173               Вызывает UE_LOG_ONLINE_SESSION(Log, L"FOnlineAsyncTaskGDKGameSessionReady::ProcessResults - Host candidate %lld = %hs", i, deviceTokens[i].Value)
174               Если (strcmp(deviceTokens[i].Value, CurrentUser->DeviceToken.Value) == 0)
176                 Вызывает UE_LOG_ONLINE_SESSION(Log, L"FOnlineAsyncTaskGDKGameSessionReady::ProcessResults - This candidate is us")
177                 Если (i == 0)
179                   Вызывает UE_LOG_ONLINE_SESSION(Log, L"FOnlineAsyncTaskGDKGameSessionReady::ProcessResults - We are the first candidate, become host")
180                   Вызывает XblMultiplayerSessionSetHostDeviceToken(GDKSession, CurrentUser->DeviceToken)
182                 Иначе
184                   Вызывает UE_LOG_ONLINE_SESSION(Log, L"FOnlineAsyncTaskGDKGameSessionReady::ProcessResults - We are not the first candidate, we will not host")
189           Иначе
191             Вызывает UE_LOG_ONLINE_SESSION(Log, L"FOnlineAsyncTaskGDKGameSessionReady::ProcessResults - Couldn't get local session member, won't try and host")
196       Иначе
198         Вызывает UE_LOG_ONLINE_SESSION(Log, L"FOnlineAsyncTaskGDKGameSessionReady::ProcessResults - Session already has host!")
200       Объявляет — const XblMultiplayerSessionMember* NewHostMember = FOnlineSessionMpsdGDK::GetGDKSessionHost(GDKSession);
203       Объявляет — uint64 NumberOfMembers = 0;
204       Объявляет — const XblMultiplayerSessionMember* Members;
206       Вызывает XblMultiplayerSessionMembers(GDKSession, &Members, &NumberOfMembers)
209       Объявляет — const XblMultiplayerSessionMember* Member = Members;
210       Цикл — for (int i = 0; i < NumberOfMembers; ++i, ++Member)
212         Объявляет — const XblMultiplayerSessionProperties* SessionProperties = XblMultiplayerSessionSessionProperties(GDKSession);
214         Если (Member->IsCurrentUser && (FCStringAnsi::Strncmp(Member->DeviceToken.Value, SessionProperties->HostDeviceToken.Value, XBL_MULTIPLAYER_DEVICE_TOKEN_MAX_LENGTH) == 0))
218           Вызывает UE_LOG_ONLINE_SESSION(Log, TEXT("This console is the session host."))
220           Записывает в bWasSuccessful значение GDKSession.IsValid()
221           Записывает в bIsComplete значение true
222           Завершает вызов без значения
227       Если (NewHostMember && NewHostMember->SecureDeviceBaseAddress64)
229         Объявляет — const FUTF8ToTCHAR HostAddress(NewHostMember->SecureDeviceBaseAddress64);
230         Объявляет — FString HostAddressString(HostAddress.Get());
231         Записывает в HostAddr значение FOnlineSessionMpsdGDK::GetAddrFromSecureDeviceAddressBase64(HostAddressString)
233       Иначе
235         Записывает в HostAddr значение TSharedPtr<FInternetAddr>()
237       Записывает в bWasSuccessful значение true
238       Записывает в bIsComplete значение true
241   Иначе
243     Записывает в bWasSuccessful значение false
244     Записывает в bIsComplete значение true
247 Иначе
249   Вызывает UE_LOG_ONLINE_SESSION(Log, L"OnGameSessionReady: GetCurrentSessionAsync failed with 0x%0.8X", Result)
250   Записывает в bWasSuccessful значение false
251   Записывает в bIsComplete значение true
```

<a id="sym-538717"></a>

## FOnlineAsyncTaskGDKGameSessionReady::Finalize

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/AsyncTasks/OnlineAsyncTaskGDKGameSessionReady.cpp, строка 256 · function

```
void FOnlineAsyncTaskGDKGameSessionReady::Finalize()
```

AST · строки 256–317

```
258 Если (bWaitAndTryAgain)
260   Вызывает Subsystem->CreateAndDispatchAsyncTaskParallel<FOnlineAsyncTaskGDKGameSessionReady>(Subsystem, GDKContext, SessionName, GameSessionRef)
261   Завершает вызов без значения
264 Объявляет — FOnlineSessionGDKPtr SessionInt = Subsystem->GetSessionInterfaceGDK();
265 Вызывает check(SessionInt.IsValid())
266 Объявляет — const TSharedPtr<FOnlineSessionMpsdGDK>& SessionIntMpsd = SessionInt->GetMpsdImpl();
268 Если (!bWasSuccessful)
271   Вызывает SessionInt->RemoveNamedSession(SessionName)
272   Завершает вызов без значения
276 Объявляет — FNamedOnlineSession* const NamedSession = SessionInt->GetNamedSession(SessionName);
277 Вызывает check(NamedSession != nullptr)
280 Объявляет — bool bUpdateUserActiveSessionActivity = true;
281 Если (const FOnlineSessionSetting* ActivitySessionSetting = NamedSession->SessionSettings.Settings.Find(SETTING_ACTIVITY_SESSION))
283   Вызывает ActivitySessionSetting->Data.GetValue(bUpdateUserActiveSessionActivity)
285 Если (bUpdateUserActiveSessionActivity)
287   Объявляет — FGDKUserHandle GDKUser;
288   Вызывает XblContextGetUser(GDKContext, GDKUser.GetInitReference())
289   Если (GDKUser)
291     Объявляет — uint64 GDKUserId;
292     Если (SUCCEEDED(XUserGetId(GDKUser, &GDKUserId)))
294       Объявляет — FUniqueNetIdGDKRef UserNetId = FUniqueNetIdGDK::Create(GDKUserId);
295       Вызывает SessionIntMpsd->SetUserActiveSessionActivity(*UserNetId, GDKSession)
300 Вызывает SessionIntMpsd->ReadSettingsFromGDKSessionJson(GDKSession, *NamedSession)
301 Записывает в NamedSession->SessionState значение EOnlineSessionState::Pending
303 Объявляет — FOnlineSessionInfoMpsdGDKPtr GDKInfo = StaticCastSharedPtr<FOnlineSessionInfoMpsdGDK>(NamedSession->SessionInfo);
304 Вызывает check(GDKInfo.IsValid())
306 Вызывает Subsystem->CacheGDKSession(SessionName, GDKSession)
307 Вызывает GDKInfo->SetHostAddr(HostAddr)
309 Вызывает SessionIntMpsd->DetermineSessionHost(SessionName, GDKSession)
312 Объявляет — FOnlineMatchmakingInterfaceGDKPtr MatchmakingInterface = Subsystem->GetMatchmakingInterfaceGDK();
313 Вызывает MatchmakingInterface->SetTicketState(SessionName, EOnlineGDKMatchmakingState::Active)
314 Вызывает GDKInfo->SetSessionReady()
316 Вызывает Subsystem->GetMatchmakingInterfaceGDK()->SubmitMatchingTicket(GDKInfo->GetGDKMultiplayerSession(), SessionName, false)
```

<a id="sym-538718"></a>

## FOnlineAsyncTaskGDKGameSessionReady::TriggerDelegates

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/AsyncTasks/OnlineAsyncTaskGDKGameSessionReady.cpp, строка 319 · function

```
void FOnlineAsyncTaskGDKGameSessionReady::TriggerDelegates()
```

AST · строки 319–333

```
321 Если (bWaitAndTryAgain)
323   Завершает вызов без значения
326 Вызывает QUICK_SCOPE_CYCLE_COUNTER(STAT_FOnlineAsyncTaskGDKGameSessionReady_TriggerDelegates)
327 Вызывает Subsystem->GetMatchmakingInterfaceGDK()->TriggerOnMatchmakingCompleteDelegates(SessionName, bWasSuccessful)
329 Если (GDKSession.IsValid())
331   Вызывает Subsystem->CreateAndDispatchAsyncTaskSerial<FOnlineAsyncTaskGDKSafeWriteSession>(Subsystem, TEXT("FOnlineAsyncTaskGDKSafeWriteSession"), GDKContext, SessionName, GDKSession)
```

<a id="sym-538719"></a>

## FOnlineAsyncTaskGDKGameSessionReady::FOnlineAsyncTaskGDKGameSessionReady

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/AsyncTasks/OnlineAsyncTaskGDKGameSessionReady.h, строка 18 · prototype

```
FOnlineAsyncTaskGDKGameSessionReady::FOnlineAsyncTaskGDKGameSessionReady(FOnlineSubsystemGDK * InSubsystem,FGDKContextHandle InContext,FName InSessionName,const XblMultiplayerSessionReference * InGameSessionRef)
```

Реализация для этой записи пока не установлена.

<a id="sym-538720"></a>

## FOnlineAsyncTaskGDKGameSessionReady::Initialize

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/AsyncTasks/OnlineAsyncTaskGDKGameSessionReady.h, строка 24 · prototype

```
void FOnlineAsyncTaskGDKGameSessionReady::Initialize()
```

[Разбор связанной реализации](symbols-0539.md#sym-538715)

<a id="sym-538721"></a>

## FOnlineAsyncTaskGDKGameSessionReady::ProcessResults

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/AsyncTasks/OnlineAsyncTaskGDKGameSessionReady.h, строка 25 · prototype

```
void FOnlineAsyncTaskGDKGameSessionReady::ProcessResults()
```

[Разбор связанной реализации](symbols-0539.md#sym-538716)

<a id="sym-538722"></a>

## FOnlineAsyncTaskGDKGameSessionReady::ToString

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/AsyncTasks/OnlineAsyncTaskGDKGameSessionReady.h, строка 26 · function

```
FString FOnlineAsyncTaskGDKGameSessionReady::ToString() const
```

Возвращает результат TEXT с аргументами "GameSessionReady". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 26–26

```
26 Возвращает TEXT("GameSessionReady")
```

<a id="sym-538723"></a>

## FOnlineAsyncTaskGDKGameSessionReady::Finalize

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/AsyncTasks/OnlineAsyncTaskGDKGameSessionReady.h, строка 27 · prototype

```
void FOnlineAsyncTaskGDKGameSessionReady::Finalize()
```

[Разбор связанной реализации](symbols-0539.md#sym-538717)

<a id="sym-538724"></a>

## FOnlineAsyncTaskGDKGameSessionReady::TriggerDelegates

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/AsyncTasks/OnlineAsyncTaskGDKGameSessionReady.h, строка 28 · prototype

```
void FOnlineAsyncTaskGDKGameSessionReady::TriggerDelegates()
```

[Разбор связанной реализации](symbols-0539.md#sym-538718)

<a id="sym-538725"></a>

## FOnlineAsyncTaskGDKGetActivitiesForUsers::FOnlineAsyncTaskGDKGetActivitiesForUsers

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/AsyncTasks/OnlineAsyncTaskGDKGetActivitiesForUsers.cpp, строка 8 · function

```
FOnlineAsyncTaskGDKGetActivitiesForUsers::FOnlineAsyncTaskGDKGetActivitiesForUsers(FOnlineSubsystemGDK * InGDKInterface,FGDKContextHandle InGDKContext,const TArray<uint64> & InUserArray,const FOnGetActivitiesForUsersCompleteDelegate & InTaskCompletionDelegate)
```

AST · строки 8–19

```
14 Инициализирует — : FOnlineAsyncTaskGDK(InGDKInterface, TEXT("FOnlineAsyncTaskGDKGetActivitiesForUsers")) , GDKContext(InGDKContext) , TaskCompletionDelegate(InTaskCompletionDelegate) , UserArray(InUserArray)
18 Пустое тело функции.
```

<a id="sym-538726"></a>

## FOnlineAsyncTaskGDKGetActivitiesForUsers::Initialize

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/AsyncTasks/OnlineAsyncTaskGDKGetActivitiesForUsers.cpp, строка 21 · function

```
void FOnlineAsyncTaskGDKGetActivitiesForUsers::Initialize()
```

AST · строки 21–40

```
24 Объявляет — const ANSICHAR* Scid = nullptr;
25 Вызывает XblGetScid(&Scid)
27 Объявляет — HRESULT Result = XblMultiplayerGetActivitiesForUsersAsync(GDKContext, Scid, UserArray.GetData(), UserArray.Num(), *AsyncBlock);
33 Если (Result != S_OK)
35   Вызывает UE_LOG_ONLINE(Error, TEXT("Error getting activities for users, error: (0x%0.8X)."), Result)
37   Записывает в bWasSuccessful значение false
38   Записывает в bIsComplete значение true
```

<a id="sym-538727"></a>

## FOnlineAsyncTaskGDKGetActivitiesForUsers::ProcessResults

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/AsyncTasks/OnlineAsyncTaskGDKGetActivitiesForUsers.cpp, строка 42 · function

```
void FOnlineAsyncTaskGDKGetActivitiesForUsers::ProcessResults()
```

AST · строки 42–70

```
44 Объявляет — uint64 NumActivityResults = 0;
45 Объявляет — HRESULT Result = XblMultiplayerGetActivitiesForUsersResultCount(*AsyncBlock, &NumActivityResults);
46 Если (Result == S_OK)
49   Вызывает ActivityDetails.Reserve(NumActivityResults)
50   Записывает в Result значение XblMultiplayerGetActivitiesForUsersResult(*AsyncBlock, NumActivityResults, ActivityDetails.GetData())
51   Если (Result == S_OK)
53     Вызывает ActivityDetails.SetNum(NumActivityResults)
54     Записывает в bWasSuccessful значение true
55     Записывает в bIsComplete значение true
57   Иначе
59     Вызывает UE_LOG_ONLINE_EXTERNALUI(Warning, TEXT("Error getting activities for users, error: (0x%0.8X)."), Result)
60     Записывает в bWasSuccessful значение false
61     Записывает в bIsComplete значение true
64 Иначе
66   Вызывает UE_LOG_ONLINE_EXTERNALUI(Warning, TEXT("Error getting number of activities for users, error: (0x%0.8X)."), Result)
67   Записывает в bWasSuccessful значение false
68   Записывает в bIsComplete значение true
```

<a id="sym-538728"></a>

## FOnlineAsyncTaskGDKGetActivitiesForUsers::TriggerDelegates

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/AsyncTasks/OnlineAsyncTaskGDKGetActivitiesForUsers.cpp, строка 72 · function

```
void FOnlineAsyncTaskGDKGetActivitiesForUsers::TriggerDelegates()
```

AST · строки 72–76

```
74 Вызывает QUICK_SCOPE_CYCLE_COUNTER(STAT_FOnlineAsyncTaskGDKGetActivitiesForUsers_TriggerDelegates)
75 Вызывает TaskCompletionDelegate.ExecuteIfBound(ActivityDetails, bWasSuccessful)
```

<a id="sym-538729"></a>

## FOnlineAsyncTaskGDKGetActivitiesForUsers::FOnlineAsyncTaskGDKGetActivitiesForUsers

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/AsyncTasks/OnlineAsyncTaskGDKGetActivitiesForUsers.h, строка 18 · prototype

```
FOnlineAsyncTaskGDKGetActivitiesForUsers::FOnlineAsyncTaskGDKGetActivitiesForUsers(FOnlineSubsystemGDK * InGDKInterface,FGDKContextHandle InGDKContext,const TArray<uint64> & InUserArray,const FOnGetActivitiesForUsersCompleteDelegate & InTaskCompletionDelegate)
```

[Разбор связанной реализации](symbols-0539.md#sym-538725)

<a id="sym-538730"></a>

## FOnlineAsyncTaskGDKGetActivitiesForUsers::~FOnlineAsyncTaskGDKGetActivitiesForUsers

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/AsyncTasks/OnlineAsyncTaskGDKGetActivitiesForUsers.h, строка 25 · prototype

```
FOnlineAsyncTaskGDKGetActivitiesForUsers::~FOnlineAsyncTaskGDKGetActivitiesForUsers()
```

Явное объявление · строки 25–25

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-538731"></a>

## FOnlineAsyncTaskGDKGetActivitiesForUsers::ToString

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/AsyncTasks/OnlineAsyncTaskGDKGetActivitiesForUsers.h, строка 28 · function

```
FString FOnlineAsyncTaskGDKGetActivitiesForUsers::ToString() const
```

Возвращает результат TEXT с аргументами "FOnlineAsyncTaskGDKGetActivitiesForUsers". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 28–28

```
28 Возвращает TEXT("FOnlineAsyncTaskGDKGetActivitiesForUsers")
```

<a id="sym-538732"></a>

## FOnlineAsyncTaskGDKGetActivitiesForUsers::Initialize

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/AsyncTasks/OnlineAsyncTaskGDKGetActivitiesForUsers.h, строка 31 · prototype

```
void FOnlineAsyncTaskGDKGetActivitiesForUsers::Initialize()
```

[Разбор связанной реализации](symbols-0539.md#sym-538726)

Комментарий исходника

```
Starts in Game Thread
```

<a id="sym-538733"></a>

## FOnlineAsyncTaskGDKGetActivitiesForUsers::ProcessResults

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/AsyncTasks/OnlineAsyncTaskGDKGetActivitiesForUsers.h, строка 33 · prototype

```
void FOnlineAsyncTaskGDKGetActivitiesForUsers::ProcessResults()
```

[Разбор связанной реализации](symbols-0539.md#sym-538727)

Комментарий исходника

```
Process in Online Thread
```

<a id="sym-538734"></a>

## FOnlineAsyncTaskGDKGetActivitiesForUsers::TriggerDelegates

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/AsyncTasks/OnlineAsyncTaskGDKGetActivitiesForUsers.h, строка 36 · prototype

```
void FOnlineAsyncTaskGDKGetActivitiesForUsers::TriggerDelegates()
```

[Разбор связанной реализации](symbols-0539.md#sym-538728)

Комментарий исходника

```
Move results and trigger delegates in Game Thread
```

<a id="sym-538735"></a>

## FOnlineAsyncTaskGDKGetLeaderboard::FOnlineAsyncTaskGDKGetLeaderboard

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/AsyncTasks/OnlineAsyncTaskGDKGetLeaderboard.cpp, строка 10 · function

```
FOnlineAsyncTaskGDKGetLeaderboard::FOnlineAsyncTaskGDKGetLeaderboard(FOnlineSubsystemGDK * InGDKSubsystem,const FGDKContextHandle InGDKContext,const FString & InLeaderboardName,const uint64 InPlayerId,XblSocialGroupType InSocialGroupType,const FOnlineLeaderboardReadRef & InReadObject,bool InSkipToUser,FString InStatName,bool InFireDelegates,const FOnGetLeaderboardCompleteDelegate & InDelegate)
```

AST · строки 10–34

```
22 Инициализирует — : FOnlineAsyncTaskGDK(InGDKSubsystem, TEXT("FOnlineAsyncTaskGDKGetLeaderboard")), GDKContext(InGDKContext), //Results(InResults), ReadObject(InReadObject), LeaderboardName(InLeaderboardName), PlayerId(InPlayerId), SocialGroupType(InSocialGroupType), bFireDelegates(InFireDelegates), bSkipToUser(InSkipToUser), StatName(InStatName), Delegate(InDelegate)
33 Пустое тело функции.
```

<a id="sym-538736"></a>

## FOnlineAsyncTaskGDKGetLeaderboard::Initialize

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/AsyncTasks/OnlineAsyncTaskGDKGetLeaderboard.cpp, строка 36 · function

```
void FOnlineAsyncTaskGDKGetLeaderboard::Initialize()
```

AST · строки 36–106

```
38 Объявляет — FTCHARToUTF8 StatNameUTF8(*StatName);
39 Объявляет — FTCHARToUTF8 LeaderboardNameUTF8(*LeaderboardName);
41 Объявляет — XblLeaderboardQuery Query = {0};
42 Объявляет — FString StatsModeString;
43 Вызывает GConfig->GetString(TEXT("OnlineSubsystemGDK"), TEXT("StatsMode"), StatsModeString, GEngineIni)
44 Если (StatsModeString.Contains(TEXT("2017")))
46   Записывает в Query.queryType значение SocialGroupType == XblSocialGroupType::None ? XblLeaderboardQueryType::TitleManagedStatBackedGlobal : XblLeaderboardQueryType::TitleManagedStatBackedSocial
50 Иначе
52   Записывает в Query.queryType значение XblLeaderboardQueryType::UserStatBacked
54 Записывает в Query.xboxUserId значение PlayerId
55 Объявляет — const ANSICHAR* Scid = nullptr;
56 Вызывает XblGetScid(&Scid)
57 Вызывает FMemory::Memcpy(Query.scid, Scid, XBL_SCID_LENGTH)
58 Записывает в Query.leaderboardName значение LeaderboardNameUTF8.Get()
59 Записывает в Query.statName значение StatName.IsEmpty() ? nullptr : StatNameUTF8.Get()
60 Записывает в Query.socialGroup значение SocialGroupType
62 Объявляет — TArray<FTCHARToUTF8> ConverterArr;
63 Объявляет — TArray<const ANSICHAR*> CStrPointerArr;
64 Вызывает ConverterArr.Reserve(ReadObject->ColumnMetadata.Num())
65 Вызывает CStrPointerArr.Reserve(ReadObject->ColumnMetadata.Num())
66 Перебор — for (const FColumnMetaData& Column : ReadObject->ColumnMetadata)
69   Если (Column.ColumnName != Query.statName)
72     Объявляет — FTCHARToUTF8& Converter = ConverterArr.Emplace_GetRef(*Column.ColumnName);
73     Вызывает CStrPointerArr.Emplace(Converter.Get())
77 Записывает в Query.additionalColumnleaderboardNames значение CStrPointerArr.GetData()
78 Записывает в Query.additionalColumnleaderboardNamesCount значение CStrPointerArr.Num()
80 Записывает в Query.order значение XblLeaderboardSortOrder::Descending
81 Записывает в Query.maxItems значение 0
82 Если (bSkipToUser)
84   Записывает в Query.skipToXboxUserId значение PlayerId
86 Иначе
88   Записывает в Query.skipToXboxUserId значение 0
90 Записывает в Query.skipResultToRank значение 0
91 Записывает в Query.continuationToken значение nullptr
93 Объявляет — HRESULT Result = XblLeaderboardGetLeaderboardAsync(GDKContext, Query, *AsyncBlock);
95 Если (Result != S_OK)
97   Вызывает UE_LOG_ONLINE_LEADERBOARD(Warning, TEXT("Failed to create leaderboard request operation"))
98   Записывает в ReadObject->ReadState значение EOnlineAsyncTaskState::Failed
99   Записывает в bWasSuccessful значение false
100   Записывает в bIsComplete значение true
101   Завершает вызов без значения
105 Записывает в ReadObject->ReadState значение EOnlineAsyncTaskState::InProgress
```

<a id="sym-538737"></a>

## FOnlineAsyncTaskGDKGetLeaderboard::ProcessResults

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/AsyncTasks/OnlineAsyncTaskGDKGetLeaderboard.cpp, строка 108 · function

```
void FOnlineAsyncTaskGDKGetLeaderboard::ProcessResults()
```

AST · строки 108–137

```
110 Объявляет — uint64 ResultSize = 0;
111 Объявляет — HRESULT Result = XblLeaderboardGetLeaderboardResultSize(*AsyncBlock, &ResultSize);
112 Если (Result == S_OK)
114   Вызывает BufferArray.Reserve(ResultSize)
115   Записывает в Result значение XblLeaderboardGetLeaderboardResult(*AsyncBlock, ResultSize, BufferArray.GetData(), &LeaderboardResult, nullptr)
117   Если (Result == S_OK)
119     Записывает в bWasSuccessful значение true
120     Записывает в bIsComplete значение true
122   Иначе
124     Вызывает UE_LOG_ONLINE_LEADERBOARD(Warning, TEXT("Leaderboard serivce request failed. Error: 0x%0.8X."), Result)
125     Записывает в ReadObject->ReadState значение EOnlineAsyncTaskState::Failed
126     Записывает в bWasSuccessful значение false
127     Записывает в bIsComplete значение true
130 Иначе
132   Вызывает UE_LOG_ONLINE_LEADERBOARD(Warning, TEXT("Leaderboard serivce request failed. Error: 0x%0.8X."), Result)
133   Записывает в ReadObject->ReadState значение EOnlineAsyncTaskState::Failed
134   Записывает в bWasSuccessful значение false
135   Записывает в bIsComplete значение true
```

<a id="sym-538738"></a>

## FOnlineAsyncTaskGDKGetLeaderboard::Finalize

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/AsyncTasks/OnlineAsyncTaskGDKGetLeaderboard.cpp, строка 139 · function

```
void FOnlineAsyncTaskGDKGetLeaderboard::Finalize()
```

AST · строки 139–172

```
142 Если (bWasSuccessful)
144   Цикл — for (uint32 i = 0; i < LeaderboardResult->rowsCount; ++i)
146     Объявляет — const XblLeaderboardRow& GDKRow = LeaderboardResult->rows[i];
148     Объявляет — FOnlineStatsRow NewStatsRow = FOnlineStatsRow(GDKRow.gamertag, FUniqueNetIdGDK::Create(GDKRow.xboxUserId));
149     Записывает в NewStatsRow.Rank значение GDKRow.rank
152     Цикл — for (int32 j = 0; j < LeaderboardResult->columnsCount; ++j)
154       Объявляет — const XblLeaderboardColumn& GDKColumn = LeaderboardResult->columns[j];
156       Объявляет — FVariantData StatValue = ConvertLeaderboardRowDataToRequestedType(UTF8_TO_TCHAR(GDKRow.columnValues[j]), GDKColumn.statType, ReadObject->ColumnMetadata[j].DataType);
158       Вызывает UE_LOG_ONLINE_LEADERBOARD(Log, TEXT("Stat %s for user %s has value %s"), UTF8_TO_TCHAR(GDKColumn.statName), UTF8_TO_TCHAR(GDKRow.gamertag), *StatValue.ToString())
160       Вызывает NewStatsRow.Columns.Add(FString(LeaderboardResult->columns[j].statName), StatValue)
163     Вызывает ReadObject->Rows.Add(NewStatsRow)
166   Записывает в ReadObject->ReadState значение EOnlineAsyncTaskState::Done
168 Иначе
170   Записывает в ReadObject->ReadState значение EOnlineAsyncTaskState::Failed
```

<a id="sym-538739"></a>

## FOnlineAsyncTaskGDKGetLeaderboard::TriggerDelegates

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/AsyncTasks/OnlineAsyncTaskGDKGetLeaderboard.cpp, строка 174 · function

```
void FOnlineAsyncTaskGDKGetLeaderboard::TriggerDelegates()
```

AST · строки 174–178

```
176 Вызывает QUICK_SCOPE_CYCLE_COUNTER(STAT_FOnlineAsyncTaskGDKGetLeaderboard_TriggerDelegates)
177 Вызывает Delegate.ExecuteIfBound(bWasSuccessful)
```

<a id="sym-538740"></a>

## FOnlineAsyncTaskGDKGetLeaderboard::ConvertLeaderboardRowDataToRequestedType

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/AsyncTasks/OnlineAsyncTaskGDKGetLeaderboard.cpp, строка 180 · function

```
FVariantData FOnlineAsyncTaskGDKGetLeaderboard::ConvertLeaderboardRowDataToRequestedType(const TCHAR * RowData,XblLeaderboardStatType FromType,EOnlineKeyValuePairDataType::Type ToType)
```

AST · строки 180–231

```
182 Объявляет — FString DataString(RowData);
184 Выбор ветви — switch (ToType)
186   Ветка EOnlineKeyValuePairDataType::Int32
188     Объявляет — int32 Value = FCString::Strtoi(*DataString, NULL, 10);
189     Возвращает FVariantData(Value)
191   Ветка EOnlineKeyValuePairDataType::Int64
193     Объявляет — int64 Value = FCString::Strtoi64(*DataString, NULL, 10);
194     Возвращает FVariantData(Value)
196   Ветка EOnlineKeyValuePairDataType::UInt64
198     Объявляет — uint64 Value = FCString::Strtoui64(*DataString, NULL, 10);
199     Возвращает FVariantData(Value)
201   Ветка EOnlineKeyValuePairDataType::Float
203     Вызывает UE_LOG_ONLINE_LEADERBOARD(Warning, TEXT("GDK leaderboard data only supports Double floats, processing as Double."))
205   Ветка EOnlineKeyValuePairDataType::Double
207     Если (FromType != XblLeaderboardStatType::Double)
209       Вызывает ReportTypeMismatchWarning(FromType, ToType)
211     Объявляет — double Value = FCString::Atod(*DataString);
212     Возвращает FVariantData(Value)
214   Ветка EOnlineKeyValuePairDataType::String
216     Возвращает FVariantData(DataString)
218   Ветка EOnlineKeyValuePairDataType::Bool
220     Если (FromType != XblLeaderboardStatType::Boolean)
222       Вызывает ReportTypeMismatchWarning(FromType, ToType)
224     Объявляет — bool Value = FCString::ToBool(*DataString);
225     Возвращает FVariantData(Value)
227   Ветка default
228     Вызывает UE_LOG_ONLINE_LEADERBOARD(Warning, TEXT("Unsupported leaderboard result conversion."))
229     Возвращает FVariantData()
```

<a id="sym-538741"></a>

## FOnlineAsyncTaskGDKGetLeaderboard::ReportTypeMismatchWarning

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/AsyncTasks/OnlineAsyncTaskGDKGetLeaderboard.cpp, строка 233 · function

```
void FOnlineAsyncTaskGDKGetLeaderboard::ReportTypeMismatchWarning(XblLeaderboardStatType FromType,EOnlineKeyValuePairDataType::Type ToType)
```

AST · строки 233–284

```
235 Объявляет — FString FromTypeString;
236 Объявляет — FString ToTypeString;
238 Выбор ветви — switch (FromType)
240   Ветка XblLeaderboardStatType::Uint64
241     Записывает в FromTypeString значение "uint64"
242     Выходит из ближайшего цикла или switch — break;
243   Ветка XblLeaderboardStatType::Double
244     Записывает в FromTypeString значение "double"
245     Выходит из ближайшего цикла или switch — break;
246   Ветка XblLeaderboardStatType::String
247     Записывает в FromTypeString значение "string"
248     Выходит из ближайшего цикла или switch — break;
249   Ветка XblLeaderboardStatType::Boolean
250     Записывает в FromTypeString значение "bool"
251     Выходит из ближайшего цикла или switch — break;
252   Ветка XblLeaderboardStatType::Other
253     Записывает в FromTypeString значение "other"
254     Выходит из ближайшего цикла или switch — break;
255   Ветка default
256     Записывает в FromTypeString значение "Unknown"
259 Выбор ветви — switch (ToType)
261   Ветка EOnlineKeyValuePairDataType::Int32
262     Записывает в ToTypeString значение "int32"
263     Выходит из ближайшего цикла или switch — break;
264   Ветка EOnlineKeyValuePairDataType::Int64
265     Записывает в ToTypeString значение "int64"
266     Выходит из ближайшего цикла или switch — break;
267   Ветка EOnlineKeyValuePairDataType::Double
268     Записывает в ToTypeString значение "double"
269     Выходит из ближайшего цикла или switch — break;
270   Ветка EOnlineKeyValuePairDataType::String
271     Записывает в ToTypeString значение "string"
272     Выходит из ближайшего цикла или switch — break;
273   Ветка EOnlineKeyValuePairDataType::Float
274     Записывает в ToTypeString значение "float"
275     Выходит из ближайшего цикла или switch — break;
276   Ветка EOnlineKeyValuePairDataType::Bool
277     Записывает в ToTypeString значение "bool"
278     Выходит из ближайшего цикла или switch — break;
279   Ветка default
280     Записывает в ToTypeString значение "Unknown"
283 Вызывает UE_LOG_ONLINE_LEADERBOARD(Warning, TEXT("Converting leaderboard result data from '%s' to '%s'"), *FromTypeString, *ToTypeString)
```

<a id="sym-538742"></a>

## FOnlineAsyncTaskGDKGetLeaderboard::FOnlineAsyncTaskGDKGetLeaderboard

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/AsyncTasks/OnlineAsyncTaskGDKGetLeaderboard.h, строка 28 · prototype

```
FOnlineAsyncTaskGDKGetLeaderboard::FOnlineAsyncTaskGDKGetLeaderboard(FOnlineSubsystemGDK * InGDKSubsystem,const FGDKContextHandle InGDKContext,const FString & InLeaderboardName,uint64 InPlayerId,XblSocialGroupType InSocialGroupType,const FOnlineLeaderboardReadRef & InReadObject,bool InSkipToUser,FString InStatName,bool InFireDelegates,const FOnGetLeaderboardCompleteDelegate & InDelegate)
```

[Разбор связанной реализации](symbols-0539.md#sym-538735)

Комментарий исходника

```
Constructor

@param InGDKSubsystem - The GDKOnlineSubsystem used to retrieve the leaderboards interface
@param InResults - The leaderboard data returned from Live
@param InReadObject - The storage location for the returned leaderboard data
@param InFireDelegates - Whether or not to fire the OnLeaderboardReadComplete delegate
```

<a id="sym-538743"></a>

## FOnlineAsyncTaskGDKGetLeaderboard::Initialize

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/AsyncTasks/OnlineAsyncTaskGDKGetLeaderboard.h, строка 44 · prototype

```
void FOnlineAsyncTaskGDKGetLeaderboard::Initialize()
```

[Разбор связанной реализации](symbols-0539.md#sym-538736)

Комментарий исходника

```
Get a human readable description of task
```

<a id="sym-538744"></a>

## FOnlineAsyncTaskGDKGetLeaderboard::ProcessResults

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/AsyncTasks/OnlineAsyncTaskGDKGetLeaderboard.h, строка 45 · prototype

```
void FOnlineAsyncTaskGDKGetLeaderboard::ProcessResults()
```

[Разбор связанной реализации](symbols-0539.md#sym-538737)

<a id="sym-538745"></a>

## FOnlineAsyncTaskGDKGetLeaderboard::ToString

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/AsyncTasks/OnlineAsyncTaskGDKGetLeaderboard.h, строка 46 · function

```
FString FOnlineAsyncTaskGDKGetLeaderboard::ToString() const
```

Возвращает результат TEXT с аргументами "FOnlineAsyncTaskGDKGetLeaderboard". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 46–46

```
46 Возвращает TEXT("FOnlineAsyncTaskGDKGetLeaderboard")
```

<a id="sym-538746"></a>

## FOnlineAsyncTaskGDKGetLeaderboard::Finalize

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/AsyncTasks/OnlineAsyncTaskGDKGetLeaderboard.h, строка 47 · prototype

```
void FOnlineAsyncTaskGDKGetLeaderboard::Finalize()
```

[Разбор связанной реализации](symbols-0539.md#sym-538738)

<a id="sym-538747"></a>

## FOnlineAsyncTaskGDKGetLeaderboard::TriggerDelegates

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/AsyncTasks/OnlineAsyncTaskGDKGetLeaderboard.h, строка 48 · prototype

```
void FOnlineAsyncTaskGDKGetLeaderboard::TriggerDelegates()
```

[Разбор связанной реализации](symbols-0539.md#sym-538739)

<a id="sym-538748"></a>

## FOnlineAsyncTaskGDKGetLeaderboard::ConvertLeaderboardRowDataToRequestedType

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/AsyncTasks/OnlineAsyncTaskGDKGetLeaderboard.h, строка 84 · prototype

```
FVariantData FOnlineAsyncTaskGDKGetLeaderboard::ConvertLeaderboardRowDataToRequestedType(const TCHAR * RowData,XblLeaderboardStatType FromType,EOnlineKeyValuePairDataType::Type ToType)
```

[Разбор связанной реализации](symbols-0539.md#sym-538740)

Комментарий исходника

```
Converts the LeaderboardResult string data to the type requested in the LeaderboardRead metadata

@param RowData - The string containing the value to be parsed
@param FromType - The value type of the column in the leaderboard result. This is compared to the ToType to verify the conversion is appropriate.
@param ToType - The type of data to parse from the string and return
@return An FVariantData containing the requested datatype parsed from the RowData string
```

<a id="sym-538749"></a>

## FOnlineAsyncTaskGDKGetLeaderboard::ReportTypeMismatchWarning

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/AsyncTasks/OnlineAsyncTaskGDKGetLeaderboard.h, строка 92 · prototype

```
void FOnlineAsyncTaskGDKGetLeaderboard::ReportTypeMismatchWarning(XblLeaderboardStatType FromType,EOnlineKeyValuePairDataType::Type ToType)
```

[Разбор связанной реализации](symbols-0539.md#sym-538741)

Комментарий исходника

```
Reports a warning that the FromType and the ToType are mismatched and the conversion from one to the other may not be accurate

@param FromType - The GDK Leaderboard PropertyType that is being converted from
@param ToType - The EOnlineKeyValuePairDataType that is being converted to
```

<a id="sym-538750"></a>

## FOnlineAsyncTaskGDKGetLeaderboardForUsers::FOnlineAsyncTaskGDKGetLeaderboardForUsers

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/AsyncTasks/OnlineAsyncTaskGDKGetLeaderboardForUsers.cpp, строка 9 · function

```
FOnlineAsyncTaskGDKGetLeaderboardForUsers::FOnlineAsyncTaskGDKGetLeaderboardForUsers(FOnlineSubsystemGDK * InGDKSubsystem,TArray<FOnlineLeaderboardReadRef> InLeaderboardReads,const FOnlineLeaderboardReadRef & InReadObject)
```

AST · строки 9–17

```
13 Инициализирует — : FOnlineAsyncTaskBasic(InGDKSubsystem), LeaderboardReads(InLeaderboardReads), ReadObject(InReadObject)
16 Пустое тело функции.
```

<a id="sym-538751"></a>

## FOnlineAsyncTaskGDKGetLeaderboardForUsers::Tick

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/AsyncTasks/OnlineAsyncTaskGDKGetLeaderboardForUsers.cpp, строка 19 · function

```
void FOnlineAsyncTaskGDKGetLeaderboardForUsers::Tick()
```

AST · строки 19–47

```
22 Объявляет — bool bComplete = true;
23 Цикл — for(int i = 0; i < LeaderboardReads.Num(); i++)
25   Если (LeaderboardReads[i]->ReadState == EOnlineAsyncTaskState::NotStarted || LeaderboardReads[i]->ReadState == EOnlineAsyncTaskState::InProgress)
27     Записывает в bComplete значение false
28     Выходит из ближайшего цикла или switch — break;
33 Если (bComplete)
35   Объявляет — bool bSuccessful = true;
36   Цикл — for(int i = 0; i < LeaderboardReads.Num(); i++)
38     Если (LeaderboardReads[i]->ReadState != EOnlineAsyncTaskState::Done)
40       Записывает в bSuccessful значение false
41       Выходит из ближайшего цикла или switch — break;
44   Записывает в bWasSuccessful значение bSuccessful
45   Записывает в bIsComplete значение true
```

<a id="sym-538752"></a>

## FOnlineAsyncTaskGDKGetLeaderboardForUsers::Finalize

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/AsyncTasks/OnlineAsyncTaskGDKGetLeaderboardForUsers.cpp, строка 49 · function

```
void FOnlineAsyncTaskGDKGetLeaderboardForUsers::Finalize()
```

AST · строки 49–75

```
51 Вызывает FOnlineAsyncTaskBasic::Finalize()
52 Если (bWasSuccessful && LeaderboardReads.Num() > 0)
55   Цикл — for(int ResultIndex = 0; ResultIndex < LeaderboardReads.Num(); ResultIndex++)
58     Цикл — for(int ResultRow = 0; ResultRow < LeaderboardReads[ResultIndex]->Rows.Num(); ResultRow++)
61       Объявляет — int InsertIndex = 0;
62       Цикл — for(; InsertIndex < ReadObject->Rows.Num(); InsertIndex++)
64         Если (ReadObject->Rows[InsertIndex].Rank >= LeaderboardReads[ResultIndex]->Rows[ResultRow].Rank)
66           Выходит из ближайшего цикла или switch — break;
69       Вызывает ReadObject->Rows.Insert(LeaderboardReads[ResultIndex]->Rows[ResultRow], InsertIndex)
74 Записывает в ReadObject->ReadState значение bWasSuccessful ? EOnlineAsyncTaskState::Done : EOnlineAsyncTaskState::Failed
```

<a id="sym-538753"></a>

## FOnlineAsyncTaskGDKGetLeaderboardForUsers::TriggerDelegates

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/AsyncTasks/OnlineAsyncTaskGDKGetLeaderboardForUsers.cpp, строка 77 · function

```
void FOnlineAsyncTaskGDKGetLeaderboardForUsers::TriggerDelegates()
```

AST · строки 77–84

```
79 Вызывает FOnlineAsyncTaskBasic::TriggerDelegates()
80 Объявляет — FOnlineLeaderboardsGDKPtr Leaderboards = Subsystem->GetLeaderboardsInterfaceGDK();
82 Вызывает QUICK_SCOPE_CYCLE_COUNTER(STAT_FOnlineAsyncTaskGDKGetLeaderboardForUsers_TriggerDelegates)
83 Вызывает Leaderboards->TriggerOnLeaderboardReadCompleteDelegates(bWasSuccessful)
```

<a id="sym-538754"></a>

## FOnlineAsyncTaskGDKGetLeaderboardForUsers::FOnlineAsyncTaskGDKGetLeaderboardForUsers

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/AsyncTasks/OnlineAsyncTaskGDKGetLeaderboardForUsers.h, строка 22 · prototype

```
FOnlineAsyncTaskGDKGetLeaderboardForUsers::FOnlineAsyncTaskGDKGetLeaderboardForUsers(FOnlineSubsystemGDK * InGDKSubsystem,TArray<FOnlineLeaderboardReadRef> InLeaderboardReads,const FOnlineLeaderboardReadRef & InReadObject)
```

[Разбор связанной реализации](symbols-0539.md#sym-538750)

Комментарий исходника

```
Constructor

@param InGDKSubsystem - The GDKOnlineSubsystem used to retrieve the leaderboards interface
@param InLeaderboardReads - The array of LeaderboardReads to consolidate into the ReadObject
@param InReadObject - The storage location for the returned leaderboard data
```

<a id="sym-538755"></a>

## FOnlineAsyncTaskGDKGetLeaderboardForUsers::ToString

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/AsyncTasks/OnlineAsyncTaskGDKGetLeaderboardForUsers.h, строка 30 · function

```
FString FOnlineAsyncTaskGDKGetLeaderboardForUsers::ToString() const
```

AST · строки 30–30

```
30 Возвращает FString::Printf(TEXT("FOnlineAsyncTaskGDKGetLeaderboardForUsers bWasSuccessful: %d"), WasSuccessful())
```

<a id="sym-538756"></a>

## FOnlineAsyncTaskGDKGetLeaderboardForUsers::Tick

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/AsyncTasks/OnlineAsyncTaskGDKGetLeaderboardForUsers.h, строка 31 · prototype

```
void FOnlineAsyncTaskGDKGetLeaderboardForUsers::Tick()
```

[Разбор связанной реализации](symbols-0539.md#sym-538751)

<a id="sym-538757"></a>

## FOnlineAsyncTaskGDKGetLeaderboardForUsers::Finalize

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/AsyncTasks/OnlineAsyncTaskGDKGetLeaderboardForUsers.h, строка 32 · prototype

```
void FOnlineAsyncTaskGDKGetLeaderboardForUsers::Finalize()
```

[Разбор связанной реализации](symbols-0539.md#sym-538752)

<a id="sym-538758"></a>

## FOnlineAsyncTaskGDKGetLeaderboardForUsers::TriggerDelegates

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/AsyncTasks/OnlineAsyncTaskGDKGetLeaderboardForUsers.h, строка 33 · prototype

```
void FOnlineAsyncTaskGDKGetLeaderboardForUsers::TriggerDelegates()
```

[Разбор связанной реализации](symbols-0539.md#sym-538753)

<a id="sym-538759"></a>

## FOnlineAsyncTaskGDKGetOverallReputation::FOnlineAsyncTaskGDKGetOverallReputation

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/AsyncTasks/OnlineAsyncTaskGDKGetOverallReputation.cpp, строка 9 · function

```
FOnlineAsyncTaskGDKGetOverallReputation::FOnlineAsyncTaskGDKGetOverallReputation(FOnlineSubsystemGDK * const InGDKSubsystem,FGDKContextHandle InGDKContext,TArray<FUniqueNetIdGDKRef> && InUserIDs,const FOnGetOverallReputationCompleteDelegate & InCompletionDelegate)
```

AST · строки 9–21

```
15 Инициализирует — : FOnlineAsyncTaskGDK(InGDKSubsystem, TEXT("FOnlineAsyncTaskGDKGetOverallReputation")) , GDKContext(InGDKContext) , CompletionDelegate(InCompletionDelegate) , UserIds(MoveTemp(InUserIDs))
19 Пустое тело функции.
```

<a id="sym-538760"></a>

## FOnlineAsyncTaskGDKGetOverallReputation::FOnlineAsyncTaskGDKGetOverallReputation

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/AsyncTasks/OnlineAsyncTaskGDKGetOverallReputation.cpp, строка 23 · function

```
FOnlineAsyncTaskGDKGetOverallReputation::FOnlineAsyncTaskGDKGetOverallReputation(FOnlineSubsystemGDK * const InGDKSubsystem,FGDKContextHandle InGDKContext,const FUniqueNetIdGDKRef & InUserID,const FOnGetOverallReputationCompleteDelegate & InCompletionDelegate)
```

AST · строки 23–34

```
29 Инициализирует — : FOnlineAsyncTaskGDK(InGDKSubsystem, TEXT("FOnlineAsyncTaskGDKGetOverallReputation")) , GDKContext(InGDKContext) , CompletionDelegate(InCompletionDelegate)
33 Вызывает UserIds.Add(InUserID)
```

<a id="sym-538761"></a>

## FOnlineAsyncTaskGDKGetOverallReputation::ToString

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/AsyncTasks/OnlineAsyncTaskGDKGetOverallReputation.cpp, строка 36 · function

```
FString FOnlineAsyncTaskGDKGetOverallReputation::ToString() const
```

Возвращает результат TEXT с аргументами "GetOverallReputation task". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 36–39

```
38 Возвращает TEXT("GetOverallReputation task")
```

<a id="sym-538762"></a>

## FOnlineAsyncTaskGDKGetOverallReputation::Initialize

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/AsyncTasks/OnlineAsyncTaskGDKGetOverallReputation.cpp, строка 41 · function

```
void FOnlineAsyncTaskGDKGetOverallReputation::Initialize()
```

AST · строки 41–68

```
43 Объявляет — TArray<uint64> UserIDsToSend;
45 Перебор — for (const FUniqueNetIdGDKRef& UserId : UserIds)
47   Вызывает UserIDsToSend.Add(UserId->ToUint64())
50 Объявляет — TArray<const char*> StatisticsToSearchFor;
51 Вызывает StatisticsToSearchFor.Add("OverallReputationIsBad")
53 Объявляет — HRESULT Result = XblUserStatisticsGetMultipleUserStatisticsAsync( GDKContext, UserIDsToSend.GetData(), UserIDsToSend.Num(), TCHAR_TO_UTF8(GDK_GLOBAL_SCID), const_cast<const char**>(StatisticsToSearchFor.GetData()), StatisticsToSearchFor.Num(), *AsyncBlock);
62 Если (Result != S_OK)
64   Вызывает UE_LOG_ONLINE(Warning, TEXT("FOnlineAsyncTaskLiveGetOverallReputation: GetMultipleUserStatisticsAsync: Failed to get statistics. HResult = 0x%0.8X"), Result)
65   Записывает в bWasSuccessful значение false
66   Записывает в bIsComplete значение true
```

<a id="sym-538763"></a>

## FOnlineAsyncTaskGDKGetOverallReputation::ProcessResults

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/AsyncTasks/OnlineAsyncTaskGDKGetOverallReputation.cpp, строка 70 · function

```
void FOnlineAsyncTaskGDKGetOverallReputation::ProcessResults()
```

AST с фрагментами · строки 70–139

```
72 Объявляет — uint64 resultSize = 0;
73 Объявляет — HRESULT Result = XblUserStatisticsGetMultipleUserStatisticsResultSize(*AsyncBlock, &resultSize);
74 Если (Result == S_OK)
76   Объявляет — TArray<char> CharBuffer;
77   Вызывает CharBuffer.Reserve(static_cast<int32>(resultSize))
79   Объявляет — XblUserStatisticsResult* StatisticsResult = nullptr;
80   Объявляет — uint64 NumberOfResults = 0;
81   Записывает в Result значение XblUserStatisticsGetMultipleUserStatisticsResult( *AsyncBlock, resultSize, CharBuffer.GetData(), &StatisticsResult, &NumberOfResults, nullptr)
89   Если (Result == S_OK)
91     Цикл — for (uint64 UserStatIndex = 0; UserStatIndex < NumberOfResults; ++UserStatIndex)
93       Объявляет — XblUserStatisticsResult& Stats = StatisticsResult[UserStatIndex];
94       Объявляет — XblServiceConfigurationStatistic* ServiceStats = Stats.serviceConfigStatistics;
96       Вызывает UE_LOG_ONLINE(Verbose, TEXT("Reputation: Found %d statistics for user %" UINT64_FMT), Stats.serviceConfigStatisticsCount, Stats.xboxUserId)
98       Объявляет — bool bOverallReputationIsBad = false;
100       Цикл — for (uint32 ConfigStatIndex = 0; ConfigStatIndex < Stats.serviceConfigStatisticsCount; ++ConfigStatIndex)
102         Объявляет — XblServiceConfigurationStatistic& ConfigStat = ServiceStats[ConfigStatIndex];
105         Вызывает UE_LOG_ONLINE(Verbose, TEXT("Reputation: Found %d config statistics in stat %d"), ConfigStat.statisticsCount, ConfigStatIndex)
107         Цикл — for (uint32 StatIndex = 0; StatIndex < ConfigStat.statisticsCount; ++StatIndex)
109           Объявляет — XblStatistic& Stat = ConfigStat.statistics[StatIndex];
111           Объявляет — FString StatName(UTF8_TO_TCHAR(Stat.statisticName));
112           Если (StatName.Equals(TEXT("OverallReputationIsBad")))
115             Объявляет — FString StatValue(UTF8_TO_TCHAR(Stat.value));
116             Записывает в bOverallReputationIsBad значение StatValue.ToBool()
120       Объявляет — FUniqueNetIdGDKRef UserId = FUniqueNetIdGDK::Create(Stats.xboxUserId);
121       Вызывает UsersWithBadReputations.Add(UserId, bOverallReputationIsBad)
123     Записывает в bWasSuccessful значение true
124     Записывает в bIsComplete значение true
126   Иначе
128     Вызывает UE_LOG_ONLINE(Error, TEXT("GetMultipleUserStatisticsAsync failed with 0x%0.8X"), Result)
129     Записывает в bWasSuccessful значение false
130     Записывает в bIsComplete значение true
133 Иначе
135   Вызывает UE_LOG_ONLINE(Error, TEXT("GetMultipleUserStatisticsAsyncSize failed with 0x%0.8X"), Result)
136   Записывает в bWasSuccessful значение false
137   Записывает в bIsComplete значение true
```

<a id="sym-538764"></a>

## FOnlineAsyncTaskGDKGetOverallReputation::TriggerDelegates

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/AsyncTasks/OnlineAsyncTaskGDKGetOverallReputation.cpp, строка 141 · function

```
void FOnlineAsyncTaskGDKGetOverallReputation::TriggerDelegates()
```

AST · строки 141–145

```
143 Вызывает QUICK_SCOPE_CYCLE_COUNTER(STAT_FOnlineAsyncTaskGDKGetOverallReputation_TriggerDelegates)
144 Вызывает CompletionDelegate.ExecuteIfBound(UsersWithBadReputations)
```

<a id="sym-538765"></a>

## DECLARE_DELEGATE_OneParam

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/AsyncTasks/OnlineAsyncTaskGDKGetOverallReputation.h, строка 14 · prototype

```
DECLARE_DELEGATE_OneParam(FOnGetOverallReputationCompleteDelegate,const UserReputationMap &)
```

Явное объявление · строки 14–14

```
Объявляет одноадресный делегат. Аргументы объявления — (FOnGetOverallReputationCompleteDelegate,const UserReputationMap &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:48  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-538766"></a>

## FOnlineAsyncTaskGDKGetOverallReputation::FOnlineAsyncTaskGDKGetOverallReputation

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/AsyncTasks/OnlineAsyncTaskGDKGetOverallReputation.h, строка 21 · prototype

```
FOnlineAsyncTaskGDKGetOverallReputation::FOnlineAsyncTaskGDKGetOverallReputation(FOnlineSubsystemGDK * const InGDKSubsystem,FGDKContextHandle InGDKContext,TArray<FUniqueNetIdGDKRef> && InUserIDs,const FOnGetOverallReputationCompleteDelegate & InCompletionDelegate)
```

[Разбор связанной реализации](symbols-0539.md#sym-538759)

<a id="sym-538767"></a>

## FOnlineAsyncTaskGDKGetOverallReputation::FOnlineAsyncTaskGDKGetOverallReputation

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/AsyncTasks/OnlineAsyncTaskGDKGetOverallReputation.h, строка 27 · prototype

```
FOnlineAsyncTaskGDKGetOverallReputation::FOnlineAsyncTaskGDKGetOverallReputation(FOnlineSubsystemGDK * const InGDKSubsystem,FGDKContextHandle InLiveContext,const FUniqueNetIdGDKRef & InUserID,const FOnGetOverallReputationCompleteDelegate & InCompletionDelegate)
```

[Разбор связанной реализации](symbols-0539.md#sym-538760)

<a id="sym-538768"></a>

## FOnlineAsyncTaskGDKGetOverallReputation::ToString

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/AsyncTasks/OnlineAsyncTaskGDKGetOverallReputation.h, строка 33 · prototype

```
FString FOnlineAsyncTaskGDKGetOverallReputation::ToString() const
```

[Разбор связанной реализации](symbols-0539.md#sym-538761)

<a id="sym-538769"></a>

## FOnlineAsyncTaskGDKGetOverallReputation::Initialize

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/AsyncTasks/OnlineAsyncTaskGDKGetOverallReputation.h, строка 41 · prototype

```
void FOnlineAsyncTaskGDKGetOverallReputation::Initialize()
```

[Разбор связанной реализации](symbols-0539.md#sym-538762)

Комментарий исходника

```
Handles creating an AsyncOperation.  The task should be created and returned in this method

@Return The AsyncOperation to run, or nullptr if there was a failure
```

<a id="sym-538770"></a>

## FOnlineAsyncTaskGDKGetOverallReputation::ProcessResults

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/AsyncTasks/OnlineAsyncTaskGDKGetOverallReputation.h, строка 49 · prototype

```
void FOnlineAsyncTaskGDKGetOverallReputation::ProcessResults()
```

[Разбор связанной реализации](symbols-0539.md#sym-538763)

Комментарий исходника

```
Handles processing of an async result.  Any processed data should be stored on the task until Finalize is called on the Game thread.

@Param CompletedTask The finished task to call get() on
@Return Whether or not our task was successful and is stored in bWasSuccessful
```

<a id="sym-538771"></a>

## FOnlineAsyncTaskGDKGetOverallReputation::TriggerDelegates

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/AsyncTasks/OnlineAsyncTaskGDKGetOverallReputation.h, строка 51 · prototype

```
void FOnlineAsyncTaskGDKGetOverallReputation::TriggerDelegates()
```

[Разбор связанной реализации](symbols-0539.md#sym-538764)

<a id="sym-538772"></a>

## FOnlineAsyncTaskGDKGetLeaderboardForUsers::FOnlineAsyncTaskGDKGetLeaderboardForUsers

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/AsyncTasks/OnlineAsyncTaskGDKGetReadLeaderboards.h, строка 22 · prototype

```
FOnlineAsyncTaskGDKGetLeaderboardForUsers::FOnlineAsyncTaskGDKGetLeaderboardForUsers(FOnlineSubsystemGDK * InGDKSubsystem,TArray<FOnlineLeaderboardReadRef> InLeaderboardReads,const FOnlineLeaderboardReadRef & InReadObject)
```

[Разбор связанной реализации](symbols-0539.md#sym-538750)

Комментарий исходника

```
Constructor

@param InGDKSubsystem - The GDKOnlineSubsystem used to retrieve the leaderboards interface
@param InLeaderboardReads - The array of LeaderboardReads to consolidate into the ReadObject
@param InReadObject - The storage location for the returned leaderboard data
```

<a id="sym-538773"></a>

## FOnlineAsyncTaskGDKGetLeaderboardForUsers::ToString

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/AsyncTasks/OnlineAsyncTaskGDKGetReadLeaderboards.h, строка 30 · function

```
FString FOnlineAsyncTaskGDKGetLeaderboardForUsers::ToString() const
```

AST · строки 30–30

```
30 Возвращает FString::Printf(TEXT("FOnlineAsyncTaskGDKGetLeaderboardForUsers bWasSuccessful: %d"), WasSuccessful())
```

<a id="sym-538774"></a>

## FOnlineAsyncTaskGDKGetLeaderboardForUsers::Tick

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/AsyncTasks/OnlineAsyncTaskGDKGetReadLeaderboards.h, строка 31 · prototype

```
void FOnlineAsyncTaskGDKGetLeaderboardForUsers::Tick()
```

[Разбор связанной реализации](symbols-0539.md#sym-538751)

<a id="sym-538775"></a>

## FOnlineAsyncTaskGDKGetLeaderboardForUsers::Finalize

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/AsyncTasks/OnlineAsyncTaskGDKGetReadLeaderboards.h, строка 32 · prototype

```
void FOnlineAsyncTaskGDKGetLeaderboardForUsers::Finalize()
```

[Разбор связанной реализации](symbols-0539.md#sym-538752)

<a id="sym-538776"></a>

## FOnlineAsyncTaskGDKGetLeaderboardForUsers::TriggerDelegates

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/AsyncTasks/OnlineAsyncTaskGDKGetReadLeaderboards.h, строка 33 · prototype

```
void FOnlineAsyncTaskGDKGetLeaderboardForUsers::TriggerDelegates()
```

[Разбор связанной реализации](symbols-0539.md#sym-538753)

<a id="sym-538777"></a>

## FOnlineAsyncTaskGetUserCollectionsId::FOnlineAsyncTaskGetUserCollectionsId

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/AsyncTasks/OnlineAsyncTaskGDKGetUserCollectionsId.cpp, строка 9 · function

```
FOnlineAsyncTaskGetUserCollectionsId::FOnlineAsyncTaskGetUserCollectionsId(FOnlineSubsystemGDK * InGDKSubsystem,FGDKContextHandle InGDKContext,const FString & InServiceTicket,const FString & InPublisherUserId,const FOnCompleteDelegate & InDelegate)
```

AST · строки 9–17

```
10 Инициализирует — : FOnlineAsyncTaskGDK(InGDKSubsystem, TEXT("FOnlineAsyncTaskGetUserCollectionsId")) , ServiceTicket(InServiceTicket) , PublisherUserId(InPublisherUserId) , Delegate(InDelegate) , GDKContext(InGDKContext)
16 Вызывает check(Subsystem)
```

<a id="sym-538778"></a>

## FOnlineAsyncTaskGetUserCollectionsId::~FOnlineAsyncTaskGetUserCollectionsId

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/AsyncTasks/OnlineAsyncTaskGDKGetUserCollectionsId.cpp, строка 19 · function

```
FOnlineAsyncTaskGetUserCollectionsId::~FOnlineAsyncTaskGetUserCollectionsId()
```

AST · строки 19–21

```
20 Пустое тело функции.
```

<a id="sym-538779"></a>

## FOnlineAsyncTaskGetUserCollectionsId::Tick

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/AsyncTasks/OnlineAsyncTaskGDKGetUserCollectionsId.cpp, строка 23 · function

```
void FOnlineAsyncTaskGetUserCollectionsId::Tick()
```

AST · строки 23–62

```
25 Если (bTaskStarted)
27   Завершает вызов без значения
29 Записывает в bTaskStarted значение true
31 Объявляет — FGDKUserHandle GDKUserHandle;
32 Объявляет — HRESULT Result = XblContextGetUser(GDKContext, GDKUserHandle.GetInitReference());
33 Если (Result == S_OK)
35   Объявляет — XStoreContextHandle StoreContextHandle = Subsystem->GetStoreGDK()->GetStoreContextHandle(GDKUserHandle);
36   Если (StoreContextHandle != nullptr)
38     Записывает в Result значение XStoreGetUserCollectionsIdAsync(StoreContextHandle, TCHAR_TO_UTF8(*ServiceTicket), TCHAR_TO_UTF8(*PublisherUserId), *AsyncBlock)
39     Если (Result != S_OK)
41       Записывает в ErrorResponse.bSucceeded значение false
42       Вызывает ErrorResponse.SetFromErrorMessage(FText::FromString(FString::Printf(TEXT("Error getting user collections id, error: (0x%0.8X)."), Result)))
43       Записывает в bWasSuccessful значение false
44       Записывает в bIsComplete значение true
47   Иначе
49     Записывает в ErrorResponse.bSucceeded значение false
50     Вызывает ErrorResponse.SetFromErrorMessage(FText::FromString(FString::Printf(TEXT("Error getting user collections id (store context), error: (0x%0.8X)."), Result)))
51     Записывает в bWasSuccessful значение false
52     Записывает в bIsComplete значение true
55 Иначе
57   Записывает в ErrorResponse.bSucceeded значение false
58   Вызывает ErrorResponse.SetFromErrorMessage(FText::FromString(FString::Printf(TEXT("Error getting user collections id (user handle), error: (0x%0.8X)."), Result)))
59   Записывает в bWasSuccessful значение false
60   Записывает в bIsComplete значение true
```

<a id="sym-538780"></a>

## FOnlineAsyncTaskGetUserCollectionsId::ProcessResults

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/AsyncTasks/OnlineAsyncTaskGDKGetUserCollectionsId.cpp, строка 64 · function

```
void FOnlineAsyncTaskGetUserCollectionsId::ProcessResults()
```

AST · строки 64–98

```
66 Объявляет — size_t Size;
67 Объявляет — HRESULT Result = XStoreGetUserCollectionsIdResultSize(*AsyncBlock, &Size);
68 Если (Result == S_OK)
70   Объявляет — TArray<char> CollectionsIdUtf8;
71   Вызывает CollectionsIdUtf8.SetNum(Size)
72   Записывает в Result значение XStoreGetUserCollectionsIdResult(*AsyncBlock, Size, CollectionsIdUtf8.GetData())
73   Если (Result == S_OK)
75     Записывает в ErrorResponse.bSucceeded значение true
76     Объявляет — FUTF8ToTCHAR Converter(CollectionsIdUtf8.GetData(), CollectionsIdUtf8.Num());
77     Записывает в CollectionsId значение FString::ConstructFromPtrSize(Converter.Get(), Converter.Length())
78     Записывает в bWasSuccessful значение true
79     Записывает в bIsComplete значение true
81   Иначе
83     Объявляет — FString ErrorMessage = FString::Printf(TEXT("Error getting user collections id (result), error: (0x%0.8X)."), Result);
84     Вызывает ErrorResponse.SetFromErrorMessage(FText::FromString(ErrorMessage))
85     Записывает в ErrorResponse.bSucceeded значение false
86     Записывает в bWasSuccessful значение false
87     Записывает в bIsComplete значение true
90 Иначе
92   Объявляет — FString ErrorMessage = FString::Printf(TEXT("Error getting user collections id (result size), error: (0x%0.8X)."), Result);
93   Вызывает ErrorResponse.SetFromErrorMessage(FText::FromString(ErrorMessage))
94   Записывает в ErrorResponse.bSucceeded значение false
95   Записывает в bWasSuccessful значение false
96   Записывает в bIsComplete значение true
```

<a id="sym-538781"></a>

## FOnlineAsyncTaskGetUserCollectionsId::Finalize

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/AsyncTasks/OnlineAsyncTaskGDKGetUserCollectionsId.cpp, строка 100 · function

```
void FOnlineAsyncTaskGetUserCollectionsId::Finalize()
```

AST · строки 100–102

```
101 Пустое тело функции.
```

<a id="sym-538782"></a>

## FOnlineAsyncTaskGetUserCollectionsId::TriggerDelegates

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/AsyncTasks/OnlineAsyncTaskGDKGetUserCollectionsId.cpp, строка 104 · function

```
void FOnlineAsyncTaskGetUserCollectionsId::TriggerDelegates()
```

AST · строки 104–108

```
106 Вызывает QUICK_SCOPE_CYCLE_COUNTER(STAT_FOnlineAsyncTaskGetUserCollectionsId_TriggerDelegates)
107 Вызывает Delegate.ExecuteIfBound(CollectionsId, ErrorResponse)
```

<a id="sym-538783"></a>

## FOnlineAsyncTaskGetUserCollectionsId::DECLARE_DELEGATE_TwoParams

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/AsyncTasks/OnlineAsyncTaskGDKGetUserCollectionsId.h, строка 22 · prototype

```
FOnlineAsyncTaskGetUserCollectionsId::DECLARE_DELEGATE_TwoParams(FOnCompleteDelegate,const FString &,const FOnlineError &)
```

Явное объявление · строки 22–22

```
Объявляет одноадресный делегат. Аргументы объявления — (FOnCompleteDelegate,const FString &,const FOnlineError &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:57  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void(Param1Type, Param2Type))
```

<a id="sym-538784"></a>

## FOnlineAsyncTaskGetUserCollectionsId::FOnlineAsyncTaskGetUserCollectionsId

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/AsyncTasks/OnlineAsyncTaskGDKGetUserCollectionsId.h, строка 24 · prototype

```
FOnlineAsyncTaskGetUserCollectionsId::FOnlineAsyncTaskGetUserCollectionsId(FOnlineSubsystemGDK * InGDKSubsystem,FGDKContextHandle InGDKContext,const FString & InServiceTicket,const FString & InPublisherUserId,const FOnCompleteDelegate & InDelegate)
```

[Разбор связанной реализации](symbols-0539.md#sym-538777)

<a id="sym-538785"></a>

## FOnlineAsyncTaskGetUserCollectionsId::~FOnlineAsyncTaskGetUserCollectionsId

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/AsyncTasks/OnlineAsyncTaskGDKGetUserCollectionsId.h, строка 25 · prototype

```
FOnlineAsyncTaskGetUserCollectionsId::~FOnlineAsyncTaskGetUserCollectionsId()
```

[Разбор связанной реализации](symbols-0539.md#sym-538778)

<a id="sym-538786"></a>

## FOnlineAsyncTaskGetUserCollectionsId::Tick

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/AsyncTasks/OnlineAsyncTaskGDKGetUserCollectionsId.h, строка 27 · prototype

```
void FOnlineAsyncTaskGetUserCollectionsId::Tick()
```

[Разбор связанной реализации](symbols-0539.md#sym-538779)

<a id="sym-538787"></a>

## FOnlineAsyncTaskGetUserCollectionsId::ProcessResults

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/AsyncTasks/OnlineAsyncTaskGDKGetUserCollectionsId.h, строка 28 · prototype

```
void FOnlineAsyncTaskGetUserCollectionsId::ProcessResults()
```

[Разбор связанной реализации](symbols-0539.md#sym-538780)

<a id="sym-538788"></a>

## FOnlineAsyncTaskGetUserCollectionsId::ToString

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/AsyncTasks/OnlineAsyncTaskGDKGetUserCollectionsId.h, строка 30 · function

```
FString FOnlineAsyncTaskGetUserCollectionsId::ToString() const
```

Возвращает результат TEXT с аргументами "FOnlineAsyncTaskGetUserCollectionsId". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 30–30

```
30 Возвращает TEXT("FOnlineAsyncTaskGetUserCollectionsId")
```

<a id="sym-538789"></a>

## FOnlineAsyncTaskGetUserCollectionsId::Finalize

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/AsyncTasks/OnlineAsyncTaskGDKGetUserCollectionsId.h, строка 31 · prototype

```
void FOnlineAsyncTaskGetUserCollectionsId::Finalize()
```

[Разбор связанной реализации](symbols-0539.md#sym-538781)

<a id="sym-538790"></a>

## FOnlineAsyncTaskGetUserCollectionsId::TriggerDelegates

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/AsyncTasks/OnlineAsyncTaskGDKGetUserCollectionsId.h, строка 32 · prototype

```
void FOnlineAsyncTaskGetUserCollectionsId::TriggerDelegates()
```

[Разбор связанной реализации](symbols-0539.md#sym-538782)

<a id="sym-538791"></a>

## FOnlineAsyncTaskGDKGetUserPrivilege::FOnlineAsyncTaskGDKGetUserPrivilege

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/AsyncTasks/OnlineAsyncTaskGDKGetUserPrivilege.cpp, строка 19 · function

```
FOnlineAsyncTaskGDKGetUserPrivilege::FOnlineAsyncTaskGDKGetUserPrivilege(FOnlineSubsystemGDK * InGDKInterface,FGDKContextHandle InGDKContext,const FUniqueNetIdGDKRef & InUserId,EUserPrivileges::Type InPrivilege,const IOnlineIdentity::FOnGetUserPrivilegeCompleteDelegate & InTaskCompletionDelegate,EShowPrivilegeResolveUI InShowResolveUI)
```

AST · строки 19–34

```
27 Инициализирует — : FOnlineAsyncTaskGDK(InGDKInterface, TEXT("FOnlineAsyncTaskGDKGetUserPrivilege")) , GDKContext(InGDKContext) , TaskCompletionDelegate(InTaskCompletionDelegate) , GDKUserId(InUserId) , Privilege(InPrivilege) , ShowResolveUI(InShowResolveUI)
33 Пустое тело функции.
```

<a id="sym-538792"></a>

## FOnlineAsyncTaskGDKGetUserPrivilege::Initialize

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/AsyncTasks/OnlineAsyncTaskGDKGetUserPrivilege.cpp, строка 36 · function

```
void FOnlineAsyncTaskGDKGetUserPrivilege::Initialize()
```

AST · строки 36–49

```
38 Объявляет — const FOnlineIdentityGDKPtr IdentityInterface = Subsystem->GetIdentityGDK();
39 Вызывает check(IdentityInterface.IsValid())
41 Если (IdentityInterface->GetPrivilegeCheckDelay() > 0)
43   Вызывает FTSTicker::GetCoreTicker().AddTicker(FTickerDelegate::CreateLambda( [this](float) {InitializeInternal(); return false; }), IdentityInterface->GetPrivilegeCheckDelay())
45   Завершает вызов без значения
47 Вызывает InitializeInternal()
```

<a id="sym-538793"></a>

## FOnlineAsyncTaskGDKGetUserPrivilege::Initialize::__anon2a084aa80102

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/AsyncTasks/OnlineAsyncTaskGDKGetUserPrivilege.cpp, строка 44 · function

```
FOnlineAsyncTaskGDKGetUserPrivilege::Initialize::__anon2a084aa80102(float)
```

Лямбда AST · строки 44–44

```
44 Захват лямбды — [this]
44 Вызывает InitializeInternal()
44 Возвращает false
```

<a id="sym-538794"></a>

## FOnlineAsyncTaskGDKGetUserPrivilege::InitializeInternal

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/AsyncTasks/OnlineAsyncTaskGDKGetUserPrivilege.cpp, строка 50 · function

```
void FOnlineAsyncTaskGDKGetUserPrivilege::InitializeInternal()
```

AST · строки 50–139

```
52 Объявляет — const FOnlineIdentityGDKPtr IdentityInterface = Subsystem->GetIdentityGDK();
53 Вызывает check(IdentityInterface.IsValid())
55 Записывает в GDKUser значение IdentityInterface->GetUserForUniqueNetId(*GDKUserId)
57 Если (!GDKUser.IsValid())
59   Вызывает UE_LOG_ONLINE_IDENTITY(Log, TEXT("FOnlineAsyncTaskGDKGetUserPrivilege::Initialize couldn't find GDK user for unique id %s."), *GDKUserId->ToString())
61   Записывает в PrivilegeResult значение EPrivilegeResults::UserNotFound
62   Записывает в bWasSuccessful значение false
63   Записывает в bIsComplete значение true
64   Завершает вызов без значения
67 Объявляет — XUserState UserState = XUserState::SignedOut;
68 Вызывает XUserGetState(GDKUser, &UserState)
71 Если (UserState != XUserState::SignedIn)
73   Вызывает UE_LOG_ONLINE_IDENTITY(Log, TEXT("FOnlineIdentityGDK::GetUserPrivilege GDK user %s is not signed in."), *IdentityInterface->GetPlayerNickname(GDKUser))
74   Записывает в PrivilegeResult значение EPrivilegeResults::UserNotLoggedIn
75   Записывает в bWasSuccessful значение false
76   Записывает в bIsComplete значение true
77   Завершает вызов без значения
80 Объявляет — bool bShowResolveUI = (ShowResolveUI == EShowPrivilegeResolveUI::Show);
82 Записывает в KnownPrivilege значение XUserPrivilege::Multiplayer
83 Выбор ветви — switch (Privilege)
85   Ветка EUserPrivileges::CanPlayOnline
87     Записывает в KnownPrivilege значение XUserPrivilege::Multiplayer
88     Обновляет bShowResolveUI операцией |= с (ShowResolveUI == EShowPrivilegeResolveUI::Default)
89     Выходит из ближайшего цикла или switch — break;
92   Ветка EUserPrivileges::CanCommunicateOnline
94     Записывает в KnownPrivilege значение XUserPrivilege::Communications
95     Выходит из ближайшего цикла или switch — break;
98   Ветка EUserPrivileges::CanUseUserGeneratedContent
100     Записывает в KnownPrivilege значение XUserPrivilege::UserGeneratedContent
101     Выходит из ближайшего цикла или switch — break;
104   Ветка EUserPrivileges::CanUserCrossPlay
106     Записывает в KnownPrivilege значение XUserPrivilege::CrossPlay
107     Выходит из ближайшего цикла или switch — break;
110   Ветка default
113     Записывает в PrivilegeResult значение EPrivilegeResults::NoFailures
114     Записывает в bWasSuccessful значение false
115     Записывает в bIsComplete значение true
116     Завершает вызов без значения
120 Записывает в bHasPrivilege значение false
121 Записывает в DenyReason значение XUserPrivilegeDenyReason::None
122 Объявляет — HRESULT Result = XUserCheckPrivilege(GDKUser, XUserPrivilegeOptions::None, KnownPrivilege, &bHasPrivilege, &DenyReason);
124 Если (!bHasPrivilege && bShowResolveUI)
126   Объявляет — auto CompletionDelegate = FOnQueryGDKResolvePrivilegeWithUICompleteDelegate::CreateRaw(this, &FOnlineAsyncTaskGDKGetUserPrivilege::ResolvePrivilegeWithUIComplete);
127   Вызывает Subsystem->CreateAndDispatchAsyncTaskParallel<FOnlineAsyncTaskGDKResolvePrivilegeWithUI>(Subsystem, GDKContext, GDKUser, XUserPrivilegeOptions::None, KnownPrivilege, CompletionDelegate)
128   Завершает вызов без значения
130 Иначе
130   Если (Result != S_OK)
132     Вызывает UE_LOG_ONLINE_IDENTITY(Log, TEXT("FOnlineIdentityGDK::GetUserPrivilege failed code 0x%0.8X."), Result)
133     Записывает в PrivilegeResult значение EPrivilegeResults::GenericFailure
134     Записывает в bWasSuccessful значение false
135     Записывает в bIsComplete значение true
136     Завершает вызов без значения
138 Вызывает CheckForGDKPackageUpdate()
```

<a id="sym-538795"></a>

## FOnlineAsyncTaskGDKGetUserPrivilege::ResolvePrivilegeWithUIComplete

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/AsyncTasks/OnlineAsyncTaskGDKGetUserPrivilege.cpp, строка 141 · function

```
void FOnlineAsyncTaskGDKGetUserPrivilege::ResolvePrivilegeWithUIComplete(bool bSuccess)
```

AST · строки 141–156

```
143 Записывает в bHasPrivilege значение bSuccess
145 Если (bHasPrivilege)
147   Вызывает CheckForGDKPackageUpdate()
149 Иначе
151   Записывает в PrivilegeResult значение EPrivilegeResults::GenericFailure
152   Записывает в bWasSuccessful значение false
153   Записывает в bIsComplete значение true
154   Завершает вызов без значения
```

<a id="sym-538796"></a>

## FOnlineAsyncTaskGDKGetUserPrivilege::CheckForGDKPackageUpdate

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/AsyncTasks/OnlineAsyncTaskGDKGetUserPrivilege.cpp, строка 158 · function

```
void FOnlineAsyncTaskGDKGetUserPrivilege::CheckForGDKPackageUpdate()
```

AST · строки 158–178

```
161 Если (CVarXboxForceMandatoryUpdateAvailable.GetValueOnAnyThread())
163   Вызывает UE_LOG_ONLINE_IDENTITY(Log, TEXT("Forcing mandatory update available"))
164   Вызывает PatchCheckCompletion(FOnlineError::Success(), ECheckForPackageUpdateResult::MandatoryUpdateAvailable)
167 Иначе
167   Если (FParse::Param(FCommandLine::Get(), TEXT("NoUpdateCheckGDK")) || Subsystem->GetOnlineEnvironment() == EOnlineEnvironment::Development)
170     Вызывает UE_LOG_ONLINE_IDENTITY(Log, TEXT("Skipping patch check in development environment"))
171     Вызывает PatchCheckCompletion(FOnlineError::Success(), ECheckForPackageUpdateResult::NoUpdateAvailable)
173   Иначе
175     Вызывает Subsystem->CreateAndDispatchAsyncTaskParallel<FOnlineAsyncTaskGDKCheckForPackageUpdate>(Subsystem, GDKUser, FOnCheckForPackageUpdateCompleteDelegate::CreateRaw(this, &FOnlineAsyncTaskGDKGetUserPrivilege::PatchCheckCompletion))
```

<a id="sym-538797"></a>

## FOnlineAsyncTaskGDKGetUserPrivilege::PatchCheckCompletion

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/AsyncTasks/OnlineAsyncTaskGDKGetUserPrivilege.cpp, строка 180 · function

```
void FOnlineAsyncTaskGDKGetUserPrivilege::PatchCheckCompletion(const FOnlineError & ErrorResult,const TOptional<ECheckForPackageUpdateResult> OptionalPatchCheckResult)
```

AST · строки 180–287

```
182 Если (!ErrorResult.bSucceeded)
185   Записывает в PrivilegeResult значение EPrivilegeResults::GenericFailure
186   Записывает в bWasSuccessful значение false
187   Записывает в bIsComplete значение true
188   Завершает вызов без значения
191 Если (OptionalPatchCheckResult.IsSet())
193   Объявляет — const ECheckForPackageUpdateResult PatchCheckResult = OptionalPatchCheckResult.GetValue();
194   Если (PatchCheckResult == ECheckForPackageUpdateResult::MandatoryUpdateAvailable)
196     Записывает в PrivilegeResult значение EPrivilegeResults::RequiredPatchAvailable
197     Записывает в bWasSuccessful значение false
198     Записывает в bIsComplete значение true
199     Завершает вызов без значения
203 Объявляет — const uint32 ResultInt = static_cast<uint32>(DenyReason);
204 Вызывает UE_LOG_ONLINE_IDENTITY(Log, TEXT("CheckPrivilegeAsync User=[%s] Privilege=[%d] Result=[%d] AllowNonPremium=[%s]"), *GDKUserId->ToString(), static_cast<uint32>(Privilege), ResultInt, *LexToString(Subsystem && !Subsystem->IsXBLGoldRequired()))
211 Если (bHasPrivilege)
213   Записывает в PrivilegeResult значение EPrivilegeResults::NoFailures
214   Записывает в bWasSuccessful значение true
216 Иначе
218   Объявляет — const EPrivilegeResults DefaultFailure = (XUserPrivilegeDenyReason::PurchaseRequired == DenyReason) ? EPrivilegeResults::AccountTypeFailure : EPrivilegeResults::GenericFailure;
221   Записывает в PrivilegeResult значение DefaultFailure
223   Объявляет — const bool bBannedAccount = (XUserPrivilegeDenyReason::Banned == DenyReason) || (XUserPrivilegeDenyReason::Restricted == DenyReason);
227   Если (!bBannedAccount && (XUserPrivilege::Multiplayer == KnownPrivilege) && ensure(Subsystem))
232     Выбор ветви — switch (Privilege)
234       Ветка EUserPrivileges::CanPlayOnline
235       Ветка EUserPrivileges::CanCommunicateOnline
236       Ветка EUserPrivileges::CanUserCrossPlay
237         Если (Subsystem->IsXBLGoldRequired())
239           Записывает в PrivilegeResult значение EPrivilegeResults::AccountTypeFailure
241         Иначе
243           Записывает в PrivilegeResult значение EPrivilegeResults::NoFailures
244           Записывает в bWasSuccessful значение true
246         Выходит из ближайшего цикла или switch — break;
248       Ветка EUserPrivileges::CanUseUserGeneratedContent
249         Записывает в PrivilegeResult значение Subsystem->IsXBLGoldRequired() ? EPrivilegeResults::AccountTypeFailure : EPrivilegeResults::UGCRestriction
251         Выходит из ближайшего цикла или switch — break;
253       Ветка default
254         Записывает в PrivilegeResult значение DefaultFailure
255         Выходит из ближайшего цикла или switch — break;
256     Операция — ;
258   Иначе
261     Выбор ветви — switch (Privilege)
263       Ветка EUserPrivileges::CanPlayOnline
264         Записывает в PrivilegeResult значение EPrivilegeResults::OnlinePlayRestricted
265         Выходит из ближайшего цикла или switch — break;
267       Ветка EUserPrivileges::CanCommunicateOnline
268         Записывает в PrivilegeResult значение EPrivilegeResults::ChatRestriction
269         Выходит из ближайшего цикла или switch — break;
271       Ветка EUserPrivileges::CanUseUserGeneratedContent
272         Записывает в PrivilegeResult значение EPrivilegeResults::UGCRestriction
273         Выходит из ближайшего цикла или switch — break;
275       Ветка EUserPrivileges::CanUserCrossPlay
276         Записывает в PrivilegeResult значение EPrivilegeResults::OnlinePlayRestricted
277         Выходит из ближайшего цикла или switch — break;
279       Ветка default
280         Записывает в PrivilegeResult значение DefaultFailure
281         Выходит из ближайшего цикла или switch — break;
282     Операция — ;
286 Записывает в bIsComplete значение true
```

<a id="sym-538798"></a>

## FOnlineAsyncTaskGDKGetUserPrivilege::TriggerDelegates

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/AsyncTasks/OnlineAsyncTaskGDKGetUserPrivilege.cpp, строка 289 · function

```
void FOnlineAsyncTaskGDKGetUserPrivilege::TriggerDelegates()
```

AST · строки 289–293

```
291 Вызывает QUICK_SCOPE_CYCLE_COUNTER(STAT_FOnlineAsyncTaskGDKGetUserPrivilege_TriggerDelegates)
292 Вызывает TaskCompletionDelegate.ExecuteIfBound(*GDKUserId, Privilege, static_cast<uint32>(PrivilegeResult))
```

<a id="sym-538799"></a>

## FOnlineAsyncTaskGDKGetUserPrivilege::FOnlineAsyncTaskGDKGetUserPrivilege

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/AsyncTasks/OnlineAsyncTaskGDKGetUserPrivilege.h, строка 18 · prototype

```
FOnlineAsyncTaskGDKGetUserPrivilege::FOnlineAsyncTaskGDKGetUserPrivilege(FOnlineSubsystemGDK * InGDKInterface,FGDKContextHandle InGDKContext,const FUniqueNetIdGDKRef & InUserId,EUserPrivileges::Type InPrivilege,const IOnlineIdentity::FOnGetUserPrivilegeCompleteDelegate & InTaskCompleteionDelegate,EShowPrivilegeResolveUI InShowResolveUI)
```

[Разбор связанной реализации](symbols-0539.md#sym-538791)

<a id="sym-538800"></a>

## FOnlineAsyncTaskGDKGetUserPrivilege::~FOnlineAsyncTaskGDKGetUserPrivilege

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/AsyncTasks/OnlineAsyncTaskGDKGetUserPrivilege.h, строка 26 · prototype

```
FOnlineAsyncTaskGDKGetUserPrivilege::~FOnlineAsyncTaskGDKGetUserPrivilege()
```

Явное объявление · строки 26–26

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-538801"></a>

## FOnlineAsyncTaskGDKGetUserPrivilege::ToString

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/AsyncTasks/OnlineAsyncTaskGDKGetUserPrivilege.h, строка 29 · function

```
FString FOnlineAsyncTaskGDKGetUserPrivilege::ToString() const
```

Возвращает результат TEXT с аргументами "FOnlineAsyncTaskGDKGetUserPrivilege". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 29–29

```
29 Возвращает TEXT("FOnlineAsyncTaskGDKGetUserPrivilege")
```

<a id="sym-538802"></a>

## FOnlineAsyncTaskGDKGetUserPrivilege::Initialize

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/AsyncTasks/OnlineAsyncTaskGDKGetUserPrivilege.h, строка 32 · prototype

```
void FOnlineAsyncTaskGDKGetUserPrivilege::Initialize()
```

[Разбор связанной реализации](symbols-0539.md#sym-538792)

Комментарий исходника

```
Starts in Game Thread
```

<a id="sym-538803"></a>

## FOnlineAsyncTaskGDKGetUserPrivilege::InitializeInternal

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/AsyncTasks/OnlineAsyncTaskGDKGetUserPrivilege.h, строка 34 · prototype

```
void FOnlineAsyncTaskGDKGetUserPrivilege::InitializeInternal()
```

[Разбор связанной реализации](symbols-0539.md#sym-538794)

<a id="sym-538804"></a>

## FOnlineAsyncTaskGDKGetUserPrivilege::ResolvePrivilegeWithUIComplete

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/AsyncTasks/OnlineAsyncTaskGDKGetUserPrivilege.h, строка 37 · prototype

```
void FOnlineAsyncTaskGDKGetUserPrivilege::ResolvePrivilegeWithUIComplete(bool bWasSuccessful)
```

[Разбор связанной реализации](symbols-0539.md#sym-538795)

<a id="sym-538805"></a>

## FOnlineAsyncTaskGDKGetUserPrivilege::CheckForGDKPackageUpdate

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/AsyncTasks/OnlineAsyncTaskGDKGetUserPrivilege.h, строка 38 · prototype

```
void FOnlineAsyncTaskGDKGetUserPrivilege::CheckForGDKPackageUpdate()
```

[Разбор связанной реализации](symbols-0539.md#sym-538796)

<a id="sym-538806"></a>

## FOnlineAsyncTaskGDKGetUserPrivilege::PatchCheckCompletion

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/AsyncTasks/OnlineAsyncTaskGDKGetUserPrivilege.h, строка 39 · prototype

```
void FOnlineAsyncTaskGDKGetUserPrivilege::PatchCheckCompletion(const FOnlineError & ErrorResult,const TOptional<ECheckForPackageUpdateResult> OptionalPatchCheckResult)
```

[Разбор связанной реализации](symbols-0539.md#sym-538797)

<a id="sym-538807"></a>

## FOnlineAsyncTaskGDKGetUserPrivilege::TriggerDelegates

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/AsyncTasks/OnlineAsyncTaskGDKGetUserPrivilege.h, строка 42 · prototype

```
void FOnlineAsyncTaskGDKGetUserPrivilege::TriggerDelegates()
```

[Разбор связанной реализации](symbols-0539.md#sym-538798)

Комментарий исходника

```
Move results and trigger delegates in Game Thread
```

<a id="sym-538808"></a>

## FOnlineAsyncTaskGDKGetUserProfile::FOnlineAsyncTaskGDKGetUserProfile

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/AsyncTasks/OnlineAsyncTaskGDKGetUserProfile.cpp, строка 8 · function

```
FOnlineAsyncTaskGDKGetUserProfile::FOnlineAsyncTaskGDKGetUserProfile(FOnlineSubsystemGDK * InGDKInterface,FGDKContextHandle InGDKContext,uint64 InUserId,const FOnGetUserProfileCompleteDelegate & InTaskCompletionDelegate)
```

AST · строки 8–21

```
14 Инициализирует — : FOnlineAsyncTaskGDK(InGDKInterface, TEXT("FOnlineAsyncTaskGDKGetUserProfile")) , GDKContext(InGDKContext) , TaskCompletionDelegate(InTaskCompletionDelegate) , GDKUserId(InUserId)
19 Вызывает FMemory::Memzero(&Profile, sizeof(Profile))
```

<a id="sym-538809"></a>

## FOnlineAsyncTaskGDKGetUserProfile::Initialize

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/AsyncTasks/OnlineAsyncTaskGDKGetUserProfile.cpp, строка 23 · function

```
void FOnlineAsyncTaskGDKGetUserProfile::Initialize()
```

AST · строки 23–33

```
25 Объявляет — HRESULT Result = XblProfileGetUserProfileAsync(GDKContext, GDKUserId, *AsyncBlock);
26 Если (Result != S_OK)
28   Вызывает UE_LOG_ONLINE_IDENTITY(Log, TEXT("FOnlineAsyncTaskGDKGetUserProfile::Initialize unable to resolve with code 0x%0.8X."), Result)
29   Записывает в bWasSuccessful значение false
30   Записывает в bIsComplete значение true
```

<a id="sym-538810"></a>

## FOnlineAsyncTaskGDKGetUserProfile::ProcessResults

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/AsyncTasks/OnlineAsyncTaskGDKGetUserProfile.cpp, строка 35 · function

```
void FOnlineAsyncTaskGDKGetUserProfile::ProcessResults()
```

AST · строки 35–50

```
37 Объявляет — HRESULT Result = XblProfileGetUserProfileResult(*AsyncBlock, &Profile);
39 Если (Result != S_OK)
41   Вызывает UE_LOG_ONLINE_IDENTITY(Log, TEXT("FOnlineAsyncTaskGDKGetUserProfile::ProcessResults unable to resolve with code 0x%0.8X."), Result)
42   Записывает в bWasSuccessful значение false
43   Записывает в bIsComplete значение true
45 Иначе
47   Записывает в bWasSuccessful значение true
48   Записывает в bIsComplete значение true
```

<a id="sym-538811"></a>

## FOnlineAsyncTaskGDKGetUserProfile::TriggerDelegates

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/AsyncTasks/OnlineAsyncTaskGDKGetUserProfile.cpp, строка 52 · function

```
void FOnlineAsyncTaskGDKGetUserProfile::TriggerDelegates()
```

AST · строки 52–56

```
54 Вызывает QUICK_SCOPE_CYCLE_COUNTER(STAT_FOnlineAsyncTaskGDKGetUserProfile_TriggerDelegates)
55 Вызывает TaskCompletionDelegate.ExecuteIfBound(bWasSuccessful, Profile)
```

<a id="sym-538812"></a>

## FOnlineAsyncTaskGDKGetUserProfile::DECLARE_DELEGATE_TwoParams

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/AsyncTasks/OnlineAsyncTaskGDKGetUserProfile.h, строка 21 · prototype

```
FOnlineAsyncTaskGDKGetUserProfile::DECLARE_DELEGATE_TwoParams(FOnGetUserProfileCompleteDelegate,bool,const XblUserProfile &)
```

Явное объявление · строки 21–21

```
Объявляет одноадресный делегат. Аргументы объявления — (FOnGetUserProfileCompleteDelegate,bool,const XblUserProfile &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:57  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void(Param1Type, Param2Type))
```

<a id="sym-538813"></a>

## FOnlineAsyncTaskGDKGetUserProfile::FOnlineAsyncTaskGDKGetUserProfile

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/AsyncTasks/OnlineAsyncTaskGDKGetUserProfile.h, строка 23 · prototype

```
FOnlineAsyncTaskGDKGetUserProfile::FOnlineAsyncTaskGDKGetUserProfile(FOnlineSubsystemGDK * InGDKInterface,FGDKContextHandle InGDKContext,uint64 InUserId,const FOnGetUserProfileCompleteDelegate & InTaskCompletionDelegate)
```

[Разбор связанной реализации](symbols-0539.md#sym-538808)

<a id="sym-538814"></a>

## FOnlineAsyncTaskGDKGetUserProfile::~FOnlineAsyncTaskGDKGetUserProfile

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/AsyncTasks/OnlineAsyncTaskGDKGetUserProfile.h, строка 29 · prototype

```
FOnlineAsyncTaskGDKGetUserProfile::~FOnlineAsyncTaskGDKGetUserProfile()
```

Явное объявление · строки 29–29

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-538815"></a>

## FOnlineAsyncTaskGDKGetUserProfile::ToString

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/AsyncTasks/OnlineAsyncTaskGDKGetUserProfile.h, строка 32 · function

```
FString FOnlineAsyncTaskGDKGetUserProfile::ToString() const
```

Возвращает результат TEXT с аргументами "FOnlineAsyncTaskGDKGetUserProfile". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 32–32

```
32 Возвращает TEXT("FOnlineAsyncTaskGDKGetUserProfile")
```

<a id="sym-538816"></a>

## FOnlineAsyncTaskGDKGetUserProfile::Initialize

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/AsyncTasks/OnlineAsyncTaskGDKGetUserProfile.h, строка 35 · prototype

```
void FOnlineAsyncTaskGDKGetUserProfile::Initialize()
```

[Разбор связанной реализации](symbols-0539.md#sym-538809)

Комментарий исходника

```
Starts in Game Thread
```

<a id="sym-538817"></a>

## FOnlineAsyncTaskGDKGetUserProfile::ProcessResults

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/AsyncTasks/OnlineAsyncTaskGDKGetUserProfile.h, строка 37 · prototype

```
void FOnlineAsyncTaskGDKGetUserProfile::ProcessResults()
```

[Разбор связанной реализации](symbols-0539.md#sym-538810)

<a id="sym-538818"></a>

## FOnlineAsyncTaskGDKGetUserProfile::TriggerDelegates

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/AsyncTasks/OnlineAsyncTaskGDKGetUserProfile.h, строка 40 · prototype

```
void FOnlineAsyncTaskGDKGetUserProfile::TriggerDelegates()
```

[Разбор связанной реализации](symbols-0539.md#sym-538811)

Комментарий исходника

```
Move results and trigger delegates in Game Thread
```

<a id="sym-538819"></a>

## FOnlineAsyncTaskGetUserPurchaseId::FOnlineAsyncTaskGetUserPurchaseId

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/AsyncTasks/OnlineAsyncTaskGDKGetUserPurchaseId.cpp, строка 9 · function

```
FOnlineAsyncTaskGetUserPurchaseId::FOnlineAsyncTaskGetUserPurchaseId(FOnlineSubsystemGDK * InGDKSubsystem,FGDKContextHandle InGDKContext,const FString & InServiceTicket,const FString & InPublisherUserId,const FOnCompleteDelegate & InDelegate)
```

AST · строки 9–17

```
10 Инициализирует — : FOnlineAsyncTaskGDK(InGDKSubsystem, TEXT("FOnlineAsyncTaskGetUserPurchaseId")) , ServiceTicket(InServiceTicket) , PublisherUserId(InPublisherUserId) , Delegate(InDelegate) , GDKContext(InGDKContext)
16 Вызывает check(Subsystem)
```

<a id="sym-538820"></a>

## FOnlineAsyncTaskGetUserPurchaseId::~FOnlineAsyncTaskGetUserPurchaseId

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/AsyncTasks/OnlineAsyncTaskGDKGetUserPurchaseId.cpp, строка 19 · function

```
FOnlineAsyncTaskGetUserPurchaseId::~FOnlineAsyncTaskGetUserPurchaseId()
```

AST · строки 19–21

```
20 Пустое тело функции.
```

<a id="sym-538821"></a>

## FOnlineAsyncTaskGetUserPurchaseId::Tick

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/AsyncTasks/OnlineAsyncTaskGDKGetUserPurchaseId.cpp, строка 23 · function

```
void FOnlineAsyncTaskGetUserPurchaseId::Tick()
```

AST · строки 23–62

```
25 Если (bTaskStarted)
27   Завершает вызов без значения
29 Записывает в bTaskStarted значение true
31 Объявляет — FGDKUserHandle GDKUserHandle;
32 Объявляет — HRESULT Result = XblContextGetUser(GDKContext, GDKUserHandle.GetInitReference());
33 Если (Result == S_OK)
35   Объявляет — XStoreContextHandle StoreContextHandle = Subsystem->GetStoreGDK()->GetStoreContextHandle(GDKUserHandle);
36   Если (StoreContextHandle != nullptr)
38     Записывает в Result значение XStoreGetUserPurchaseIdAsync(StoreContextHandle, TCHAR_TO_UTF8(*ServiceTicket), TCHAR_TO_UTF8(*PublisherUserId), *AsyncBlock)
39     Если (Result != S_OK)
41       Записывает в ErrorResponse.bSucceeded значение false
42       Вызывает ErrorResponse.SetFromErrorMessage(FText::FromString(FString::Printf(TEXT("Error getting user purchase id, error: (0x%0.8X)."), Result)))
43       Записывает в bWasSuccessful значение false
44       Записывает в bIsComplete значение true
47   Иначе
49     Записывает в ErrorResponse.bSucceeded значение false
50     Вызывает ErrorResponse.SetFromErrorMessage(FText::FromString(FString::Printf(TEXT("Error getting user purchase id (store context), error: (0x%0.8X)."), Result)))
51     Записывает в bWasSuccessful значение false
52     Записывает в bIsComplete значение true
55 Иначе
57   Записывает в ErrorResponse.bSucceeded значение false
58   Вызывает ErrorResponse.SetFromErrorMessage(FText::FromString(FString::Printf(TEXT("Error getting user purchase id (user handle), error: (0x%0.8X)."), Result)))
59   Записывает в bWasSuccessful значение false
60   Записывает в bIsComplete значение true
```

<a id="sym-538822"></a>

## FOnlineAsyncTaskGetUserPurchaseId::ProcessResults

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/AsyncTasks/OnlineAsyncTaskGDKGetUserPurchaseId.cpp, строка 64 · function

```
void FOnlineAsyncTaskGetUserPurchaseId::ProcessResults()
```

AST · строки 64–98

```
66 Объявляет — size_t Size;
67 Объявляет — HRESULT Result = XStoreGetUserPurchaseIdResultSize(*AsyncBlock, &Size);
68 Если (Result == S_OK)
70   Объявляет — TArray<char> PurchaseIdUtf8;
71   Вызывает PurchaseIdUtf8.SetNum(Size)
72   Записывает в Result значение XStoreGetUserPurchaseIdResult(*AsyncBlock, Size, PurchaseIdUtf8.GetData())
73   Если (Result == S_OK)
75     Записывает в ErrorResponse.bSucceeded значение true
76     Объявляет — FUTF8ToTCHAR Converter(PurchaseIdUtf8.GetData(), PurchaseIdUtf8.Num());
77     Записывает в PurchaseId значение FString::ConstructFromPtrSize(Converter.Get(), Converter.Length())
78     Записывает в bWasSuccessful значение true
79     Записывает в bIsComplete значение true
81   Иначе
83     Объявляет — FString ErrorMessage = FString::Printf(TEXT("Error getting user purchase id (result), error: (0x%0.8X)."), Result);
84     Вызывает ErrorResponse.SetFromErrorMessage(FText::FromString(ErrorMessage))
85     Записывает в ErrorResponse.bSucceeded значение false
86     Записывает в bWasSuccessful значение false
87     Записывает в bIsComplete значение true
90 Иначе
92   Объявляет — FString ErrorMessage = FString::Printf(TEXT("Error getting user purchase id (result size), error: (0x%0.8X)."), Result);
93   Вызывает ErrorResponse.SetFromErrorMessage(FText::FromString(ErrorMessage))
94   Записывает в ErrorResponse.bSucceeded значение false
95   Записывает в bWasSuccessful значение false
96   Записывает в bIsComplete значение true
```

<a id="sym-538823"></a>

## FOnlineAsyncTaskGetUserPurchaseId::Finalize

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/AsyncTasks/OnlineAsyncTaskGDKGetUserPurchaseId.cpp, строка 100 · function

```
void FOnlineAsyncTaskGetUserPurchaseId::Finalize()
```

AST · строки 100–102

```
101 Пустое тело функции.
```

<a id="sym-538824"></a>

## FOnlineAsyncTaskGetUserPurchaseId::TriggerDelegates

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/AsyncTasks/OnlineAsyncTaskGDKGetUserPurchaseId.cpp, строка 104 · function

```
void FOnlineAsyncTaskGetUserPurchaseId::TriggerDelegates()
```

AST · строки 104–108

```
106 Вызывает QUICK_SCOPE_CYCLE_COUNTER(STAT_FOnlineAsyncTaskGetUserPurchaseId_TriggerDelegates)
107 Вызывает Delegate.ExecuteIfBound(PurchaseId, ErrorResponse)
```

<a id="sym-538825"></a>

## FOnlineAsyncTaskGetUserPurchaseId::DECLARE_DELEGATE_TwoParams

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/AsyncTasks/OnlineAsyncTaskGDKGetUserPurchaseId.h, строка 22 · prototype

```
FOnlineAsyncTaskGetUserPurchaseId::DECLARE_DELEGATE_TwoParams(FOnCompleteDelegate,const FString &,const FOnlineError &)
```

Явное объявление · строки 22–22

```
Объявляет одноадресный делегат. Аргументы объявления — (FOnCompleteDelegate,const FString &,const FOnlineError &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:57  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void(Param1Type, Param2Type))
```

<a id="sym-538826"></a>

## FOnlineAsyncTaskGetUserPurchaseId::FOnlineAsyncTaskGetUserPurchaseId

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/AsyncTasks/OnlineAsyncTaskGDKGetUserPurchaseId.h, строка 24 · prototype

```
FOnlineAsyncTaskGetUserPurchaseId::FOnlineAsyncTaskGetUserPurchaseId(FOnlineSubsystemGDK * InGDKSubsystem,FGDKContextHandle InGDKContext,const FString & InServiceTicket,const FString & InPublisherUserId,const FOnCompleteDelegate & InDelegate)
```

[Разбор связанной реализации](symbols-0539.md#sym-538819)

<a id="sym-538827"></a>

## FOnlineAsyncTaskGetUserPurchaseId::~FOnlineAsyncTaskGetUserPurchaseId

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/AsyncTasks/OnlineAsyncTaskGDKGetUserPurchaseId.h, строка 25 · prototype

```
FOnlineAsyncTaskGetUserPurchaseId::~FOnlineAsyncTaskGetUserPurchaseId()
```

[Разбор связанной реализации](symbols-0539.md#sym-538820)

<a id="sym-538828"></a>

## FOnlineAsyncTaskGetUserPurchaseId::Tick

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/AsyncTasks/OnlineAsyncTaskGDKGetUserPurchaseId.h, строка 27 · prototype

```
void FOnlineAsyncTaskGetUserPurchaseId::Tick()
```

[Разбор связанной реализации](symbols-0539.md#sym-538821)

<a id="sym-538829"></a>

## FOnlineAsyncTaskGetUserPurchaseId::ProcessResults

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/AsyncTasks/OnlineAsyncTaskGDKGetUserPurchaseId.h, строка 28 · prototype

```
void FOnlineAsyncTaskGetUserPurchaseId::ProcessResults()
```

[Разбор связанной реализации](symbols-0539.md#sym-538822)

<a id="sym-538830"></a>

## FOnlineAsyncTaskGetUserPurchaseId::ToString

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/AsyncTasks/OnlineAsyncTaskGDKGetUserPurchaseId.h, строка 30 · function

```
FString FOnlineAsyncTaskGetUserPurchaseId::ToString() const
```

Возвращает результат TEXT с аргументами "FOnlineAsyncTaskGetUserPurchaseId". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 30–30

```
30 Возвращает TEXT("FOnlineAsyncTaskGetUserPurchaseId")
```

<a id="sym-538831"></a>

## FOnlineAsyncTaskGetUserPurchaseId::Finalize

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/AsyncTasks/OnlineAsyncTaskGDKGetUserPurchaseId.h, строка 31 · prototype

```
void FOnlineAsyncTaskGetUserPurchaseId::Finalize()
```

[Разбор связанной реализации](symbols-0539.md#sym-538823)

<a id="sym-538832"></a>

## FOnlineAsyncTaskGetUserPurchaseId::TriggerDelegates

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/AsyncTasks/OnlineAsyncTaskGDKGetUserPurchaseId.h, строка 32 · prototype

```
void FOnlineAsyncTaskGetUserPurchaseId::TriggerDelegates()
```

[Разбор связанной реализации](symbols-0539.md#sym-538824)

<a id="sym-538833"></a>

## FOnlineAsyncTaskGDKGetXSTSToken::FOnlineAsyncTaskGDKGetXSTSToken

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/AsyncTasks/OnlineAsyncTaskGDKGetXSTSToken.cpp, строка 9 · function

```
FOnlineAsyncTaskGDKGetXSTSToken::FOnlineAsyncTaskGDKGetXSTSToken(FOnlineSubsystemGDK * const InGDKSubsystem,FGDKUserHandle InLocalUser,int32 InLocalUserNum,const FString & InEndPointURL,const FOnXSTSTokenCompleteDelegate & CompletionDelegate)
```

AST · строки 9–23

```
16 Инициализирует — : FOnlineAsyncTaskGDK(InGDKSubsystem, TEXT("FOnlineAsyncTaskGDKGetXSTSToken")) , LocalUserNum(InLocalUserNum) , LocalUser(InLocalUser) , RequestEndPointURL(InEndPointURL) , TaskCompletionDelegate(CompletionDelegate)
22 Записывает в GDKUserId значение FUniqueNetIdGDK::Create(InLocalUser)
```

<a id="sym-538834"></a>

## FOnlineAsyncTaskGDKGetXSTSToken::Initialize

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/AsyncTasks/OnlineAsyncTaskGDKGetXSTSToken.cpp, строка 25 · function

```
void FOnlineAsyncTaskGDKGetXSTSToken::Initialize()
```

AST · строки 25–45

```
28 Объявляет — HRESULT Result = XUserGetTokenAndSignatureUtf16Async( LocalUser, XUserGetTokenAndSignatureOptions::None, TEXT("GET"), *RequestEndPointURL, 0, nullptr, 0, nullptr, *AsyncBlock);
39 Если (Result != S_OK)
41   Вызывает UE_LOG_ONLINE(Warning, TEXT("FOnlineAsyncTaskGDKGetXSTSToken::GetTokenAndSignatureAsync: Failed to get token. Result = 0x%0.8X"), Result)
42   Записывает в bWasSuccessful значение false
43   Записывает в bIsComplete значение true
```

<a id="sym-538835"></a>

## FOnlineAsyncTaskGDKGetXSTSToken::ProcessResults

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/AsyncTasks/OnlineAsyncTaskGDKGetXSTSToken.cpp, строка 47 · function

```
void FOnlineAsyncTaskGDKGetXSTSToken::ProcessResults()
```

AST · строки 47–87

```
49 Объявляет — uint64 ResultSize = 0;
50 Объявляет — HRESULT Result = XUserGetTokenAndSignatureUtf16ResultSize(*AsyncBlock, &ResultSize);
51 Если (Result == S_OK)
53   Вызывает BufferArray.Reserve(ResultSize)
54   Объявляет — XUserGetTokenAndSignatureUtf16Data* ResultData = nullptr;
56   Записывает в Result значение XUserGetTokenAndSignatureUtf16Result( *AsyncBlock, ResultSize, BufferArray.GetData(), &ResultData, nullptr)
63   Если (Result == S_OK)
66     Записывает в ResultToken значение ResultData->token
67     Записывает в ResultSignature значение ResultData->signature
69     Записывает в bWasSuccessful значение true
70     Записывает в bIsComplete значение true
72   Иначе
74     Вызывает UE_LOG_ONLINE(Error, TEXT("GetTokenAndSignatureResult failed with 0x%0.8X"), Result)
75     Записывает в bWasSuccessful значение false
76     Записывает в bIsComplete значение true
77     Завершает вызов без значения
80 Иначе
82   Вызывает UE_LOG_ONLINE(Error, TEXT("GetTokenAndSignatureResultSize failed with 0x%0.8X"), Result)
83   Записывает в bWasSuccessful значение false
84   Записывает в bIsComplete значение true
85   Завершает вызов без значения
```

<a id="sym-538836"></a>

## FOnlineAsyncTaskGDKGetXSTSToken::Finalize

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/AsyncTasks/OnlineAsyncTaskGDKGetXSTSToken.cpp, строка 89 · function

```
void FOnlineAsyncTaskGDKGetXSTSToken::Finalize()
```

AST · строки 89–96

```
91 Если (bWasSuccessful)
93   Объявляет — FOnlineIdentityGDKPtr GDKIdentity = Subsystem->GetIdentityGDK();
94   Вызывает GDKIdentity->SetUserXSTSToken(LocalUser, ResultToken)
```

<a id="sym-538837"></a>

## FOnlineAsyncTaskGDKGetXSTSToken::TriggerDelegates

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/AsyncTasks/OnlineAsyncTaskGDKGetXSTSToken.cpp, строка 98 · function

```
void FOnlineAsyncTaskGDKGetXSTSToken::TriggerDelegates()
```

AST · строки 98–102

```
100 Вызывает QUICK_SCOPE_CYCLE_COUNTER(STAT_FOnlineAsyncTaskGDKGetXSTSToken_TriggerDelegates)
101 Вызывает TaskCompletionDelegate.ExecuteIfBound(FOnlineError(bWasSuccessful), LocalUserNum, GDKUserId.ToSharedRef(), ResultSignature, ResultToken)
```

<a id="sym-538838"></a>

## DECLARE_DELEGATE_FiveParams

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/AsyncTasks/OnlineAsyncTaskGDKGetXSTSToken.h, строка 12 · prototype

```
DECLARE_DELEGATE_FiveParams(FOnXSTSTokenCompleteDelegate,const FOnlineError &,int32,const FUniqueNetIdGDKRef &,const FString &,const FString &)
```

Явное объявление · строки 12–12

```
Объявляет одноадресный делегат. Аргументы объявления — (FOnXSTSTokenCompleteDelegate,const FOnlineError &,int32,const FUniqueNetIdGDKRef &,const FString &,const FString &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:84  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void(Param1Type, Param2Type, Param3Type, Param4Type, Param5Type))
```

<a id="sym-538839"></a>

## FOnlineAsyncTaskGDKGetXSTSToken::FOnlineAsyncTaskGDKGetXSTSToken

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/AsyncTasks/OnlineAsyncTaskGDKGetXSTSToken.h, строка 18 · prototype

```
FOnlineAsyncTaskGDKGetXSTSToken::FOnlineAsyncTaskGDKGetXSTSToken(class FOnlineSubsystemGDK * const InGDKSubsystem,FGDKUserHandle InLocalUser,int32 InLocalUserNum,const FString & InEndPointURL,const FOnXSTSTokenCompleteDelegate & CompletionDelegate)
```

[Разбор связанной реализации](symbols-0539.md#sym-538833)

<a id="sym-538840"></a>

## FOnlineAsyncTaskGDKGetXSTSToken::~FOnlineAsyncTaskGDKGetXSTSToken

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/AsyncTasks/OnlineAsyncTaskGDKGetXSTSToken.h, строка 25 · prototype

```
FOnlineAsyncTaskGDKGetXSTSToken::~FOnlineAsyncTaskGDKGetXSTSToken()
```

Явное объявление · строки 25–25

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-538841"></a>

## FOnlineAsyncTaskGDKGetXSTSToken::ToString

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/AsyncTasks/OnlineAsyncTaskGDKGetXSTSToken.h, строка 27 · function

```
FString FOnlineAsyncTaskGDKGetXSTSToken::ToString() const
```

Возвращает результат TEXT с аргументами "FOnlineAsyncTaskGDKGetXSTSToken". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 27–27

```
27 Возвращает TEXT("FOnlineAsyncTaskGDKGetXSTSToken")
```

<a id="sym-538842"></a>

## FOnlineAsyncTaskGDKGetXSTSToken::Initialize

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/AsyncTasks/OnlineAsyncTaskGDKGetXSTSToken.h, строка 29 · prototype

```
void FOnlineAsyncTaskGDKGetXSTSToken::Initialize()
```

[Разбор связанной реализации](symbols-0539.md#sym-538834)

<a id="sym-538843"></a>

## FOnlineAsyncTaskGDKGetXSTSToken::ProcessResults

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/AsyncTasks/OnlineAsyncTaskGDKGetXSTSToken.h, строка 30 · prototype

```
void FOnlineAsyncTaskGDKGetXSTSToken::ProcessResults()
```

[Разбор связанной реализации](symbols-0539.md#sym-538835)

<a id="sym-538844"></a>

## FOnlineAsyncTaskGDKGetXSTSToken::Finalize

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/AsyncTasks/OnlineAsyncTaskGDKGetXSTSToken.h, строка 32 · prototype

```
void FOnlineAsyncTaskGDKGetXSTSToken::Finalize()
```

[Разбор связанной реализации](symbols-0539.md#sym-538836)

<a id="sym-538845"></a>

## FOnlineAsyncTaskGDKGetXSTSToken::TriggerDelegates

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/AsyncTasks/OnlineAsyncTaskGDKGetXSTSToken.h, строка 33 · prototype

```
void FOnlineAsyncTaskGDKGetXSTSToken::TriggerDelegates()
```

[Разбор связанной реализации](symbols-0539.md#sym-538837)

<a id="sym-538846"></a>

## FOnlineAsyncTaskGDKJoinSession::FOnlineAsyncTaskGDKJoinSession

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/AsyncTasks/OnlineAsyncTaskGDKJoinSession.cpp, строка 33 · function

```
THIRD_PARTY_INCLUDES_START THIRD_PARTY_INCLUDES_END FOnlineAsyncTaskGDKJoinSession::FOnlineAsyncTaskGDKJoinSession(FOnlineSubsystemGDK * const InSubsystem,FGDKContextHandle InContext,FGDKMultiplayerSessionHandle InSession,FNamedOnlineSessionRef InNamedSession,const int32 InMaxRetryCount,const bool bInSessionIsMatchmakingResult,const bool bInSetActivity,const TOptional<FString> & InSessionInviteHandle)
```

AST · строки 33–63

```
42 Инициализирует — : FOnlineAsyncTaskBasic(InSubsystem) , NamedSession(InNamedSession) , GDKSession(InSession) , GDKSessionReference(nullptr) , GDKContext(InContext) , JoinResult(EOnJoinSessionCompleteResult::Success) , MaxRetryCount(InMaxRetryCount) , TotalRetryAttempts(0) , TotalSessionWrites(0) , TotalSessionReads(0) , bSessionIsMatchmakingResult(bInSessionIsMatchmakingResult) , OtherLocalPlayersToAdd(0) , bSetActivity(bInSetActivity) , SessionInviteHandle(InSessionInviteHandle)
57 Вызывает check(Subsystem)
58 Вызывает check(GDKSession)
59 Записывает в GDKSessionReference значение XblMultiplayerSessionSessionReference(GDKSession)
60 Вызывает check(GDKSessionReference)
61 Вызывает check(GDKContext)
62 Вызывает check(MaxRetryCount > 0)
```

<a id="sym-538847"></a>

## FOnlineAsyncTaskGDKJoinSession::FOnlineAsyncTaskGDKJoinSession

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/AsyncTasks/OnlineAsyncTaskGDKJoinSession.cpp, строка 65 · function

```
FOnlineAsyncTaskGDKJoinSession::FOnlineAsyncTaskGDKJoinSession(FOnlineSubsystemGDK * const InSubsystem,FGDKContextHandle InContext,const XblMultiplayerSessionReference * InReference,FNamedOnlineSessionRef InNamedSession,const int32 InMaxRetryCount,const bool bInSessionIsMatchmakingResult,const bool bInSetActivity,const TOptional<FString> & InSessionInviteHandle)
```

AST · строки 65–96

```
74 Инициализирует — : FOnlineAsyncTaskBasic(InSubsystem) , NamedSession(InNamedSession) , GDKSession(nullptr) , GDKContext(InContext) , JoinResult(EOnJoinSessionCompleteResult::Success) , MaxRetryCount(InMaxRetryCount) , TotalRetryAttempts(0) , TotalSessionWrites(0) , TotalSessionReads(0) , bSessionIsMatchmakingResult(bInSessionIsMatchmakingResult) , OtherLocalPlayersToAdd(0) , bSetActivity(bInSetActivity) , SessionInviteHandle(InSessionInviteHandle)
88 Вызывает check(Subsystem)
89 Вызывает check(GDKSessionReference)
90 Вызывает check(GDKContext)
91 Вызывает check(MaxRetryCount > 0)
92 Вызывает FMemory::Memzero(&AsyncBlock, sizeof(AsyncBlock))
94 Записывает в GDKSessionReferenceInternal значение *InReference
95 Записывает в GDKSessionReference значение &GDKSessionReferenceInternal
```

<a id="sym-538848"></a>

## FOnlineAsyncTaskGDKJoinSession::Initialize

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/AsyncTasks/OnlineAsyncTaskGDKJoinSession.cpp, строка 98 · function

```
void FOnlineAsyncTaskGDKJoinSession::Initialize()
```

AST · строки 98–106

```
100 Вызывает FOnlineAsyncTaskBasic<FOnlineSubsystemGDK>::Initialize()
102 Если (!bIsComplete)
104   Вызывает Retry()
```

<a id="sym-538849"></a>

## FOnlineAsyncTaskGDKJoinSession::Finalize

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/AsyncTasks/OnlineAsyncTaskGDKJoinSession.cpp, строка 108 · function

```
void FOnlineAsyncTaskGDKJoinSession::Finalize()
```

AST · строки 108–164

```
110 Вызывает UE_LOG_ONLINE_SESSION(Verbose, TEXT("FOnlineAsyncTaskGDKJoinSession::Finalize JoinSessionGDK Complete bWasSuccessful=[%d]"), WasSuccessful())
112 Объявляет — FOnlineSessionGDKPtr SessionInterface = Subsystem->GetSessionInterfaceGDK();
113 Вызывает check(SessionInterface.IsValid())
115 Если (!bWasSuccessful)
118   Вызывает SessionInterface->RemoveNamedSession(NamedSession->SessionName)
119   Завершает вызов без значения
123 Вызывает Subsystem->CacheGDKSession(NamedSession->SessionName, GDKSession)
125 Записывает в NamedSession->SessionState значение EOnlineSessionState::Pending
128 Если (bSetActivity)
130   Объявляет — FGDKUserHandle GDKUser;
131   Объявляет — HRESULT Result = XblContextGetUser(GDKContext, GDKUser.GetInitReference());
132   Если (GDKUser)
134     Объявляет — uint64 GDKUserId;
135     Если (SUCCEEDED(XUserGetId(GDKUser, &GDKUserId)))
137       Объявляет — FUniqueNetIdGDKRef UserNetId = FUniqueNetIdGDK::Create(GDKUserId);
139       Вызывает SessionInterface->GetMpsdImpl()->SetUserActiveSessionActivity(*UserNetId, GDKSession)
144 Если (NamedSession->SessionInfo.IsValid() && !bSessionIsMatchmakingResult)
147   Объявляет — FOnlineSessionInfoMpsdGDKPtr GDKInfo = StaticCastSharedPtr<FOnlineSessionInfoMpsdGDK>(NamedSession->SessionInfo);
148   Объявляет — const XblMultiplayerSessionMember* NewHostMember = FOnlineSessionMpsdGDK::GetGDKSessionHost(GDKSession);
149   Если (NewHostMember != nullptr && NewHostMember->SecureDeviceBaseAddress64)
151     Объявляет — TSharedPtr<FInternetAddr> HostAddr = FOnlineSessionMpsdGDK::GetAddrFromSecureDeviceAddressBase64(UTF8_TO_TCHAR(NewHostMember->SecureDeviceBaseAddress64));
152     Вызывает GDKInfo->SetHostAddr(HostAddr)
153     Вызывает UE_CLOG_ONLINE_SESSION(HostAddr.IsValid(),Verbose, TEXT("FOnlineAsyncTaskGDKJoinSession::Finalize Getting host address as %s"), *HostAddr->ToString(true))
155   Иначе
157     Вызывает UE_LOG_ONLINE_SESSION(Warning, TEXT("FOnlineAsyncTaskGDKJoinSession::Finalize No host address for session joined") )
163 Вызывает Subsystem->GetSessionMessageRouter()->SyncInitialSessionState(NamedSession->SessionName, GDKSession)
```

<a id="sym-538850"></a>

## FOnlineAsyncTaskGDKJoinSession::TriggerDelegates

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/AsyncTasks/OnlineAsyncTaskGDKJoinSession.cpp, строка 166 · function

```
void FOnlineAsyncTaskGDKJoinSession::TriggerDelegates()
```

AST · строки 166–185

```
168 Если (!bWasSuccessful && bSessionIsMatchmakingResult)
172   Вызывает QUICK_SCOPE_CYCLE_COUNTER(STAT_FOnlineAsyncTaskGDKJoinSession_TriggerDelegates_Matchmaking)
173   Вызывает Subsystem->GetMatchmakingInterfaceGDK()->TriggerOnMatchmakingCompleteDelegates(NamedSession->SessionName, bWasSuccessful)
177 Если (!bSessionIsMatchmakingResult)
179   Объявляет — FOnlineSessionGDKPtr SessionInterface = Subsystem->GetSessionInterfaceGDK();
180   Вызывает check(SessionInterface.IsValid())
182   Вызывает QUICK_SCOPE_CYCLE_COUNTER(STAT_FOnlineAsyncTaskGDKJoinSession_TriggerDelegates_JoinSession)
183   Вызывает SessionInterface->TriggerOnJoinSessionCompleteDelegates(NamedSession->SessionName, JoinResult)
```

<a id="sym-538851"></a>

## FOnlineAsyncTaskGDKJoinSession::OnSuccess

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/AsyncTasks/OnlineAsyncTaskGDKJoinSession.cpp, строка 187 · function

```
void FOnlineAsyncTaskGDKJoinSession::OnSuccess()
```

AST · строки 187–192

```
189 Записывает в JoinResult значение EOnJoinSessionCompleteResult::Success
190 Записывает в bWasSuccessful значение true
191 Записывает в bIsComplete значение true
```

<a id="sym-538852"></a>

## FOnlineAsyncTaskGDKJoinSession::OnFailed

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/AsyncTasks/OnlineAsyncTaskGDKJoinSession.cpp, строка 194 · function

```
void FOnlineAsyncTaskGDKJoinSession::OnFailed(EOnJoinSessionCompleteResult::Type Result)
```

AST · строки 194–199

```
196 Записывает в JoinResult значение Result
197 Записывает в bWasSuccessful значение false
198 Записывает в bIsComplete значение true
```

<a id="sym-538853"></a>

## FOnlineAsyncTaskGDKJoinSession::Retry

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/AsyncTasks/OnlineAsyncTaskGDKJoinSession.cpp, строка 201 · function

```
void FOnlineAsyncTaskGDKJoinSession::Retry()
```

AST · строки 201–291

```
203 Если (TotalRetryAttempts >= MaxRetryCount)
205   Вызывает UE_LOG_ONLINE_SESSION(Warning, TEXT("Failed to start session join; ran out of join attempts"))
206   Если (TotalSessionReads > 0 && TotalSessionWrites == 0)
208     Вызывает OnFailed(EOnJoinSessionCompleteResult::SessionDoesNotExist)
210   Иначе
212     Вызывает OnFailed(EOnJoinSessionCompleteResult::UnknownError)
214   Завершает вызов без значения
217 Операция — ++TotalRetryAttempts
219 Объявляет — const bool bGetSession = !GDKSession.IsValid();
220 Если (bGetSession)
222   Операция — ++TotalSessionReads
224   Вызывает FMemory::Memzero(&AsyncBlock, sizeof(AsyncBlock))
225   Записывает в AsyncBlock.context значение this
227   Если (SessionInviteHandle.IsSet())
229     Вызывает UE_LOG_ONLINE_SESSION(Verbose, TEXT("Attempting to find session by invite handle %s"), *SessionInviteHandle.GetValue())
231     Записывает в AsyncBlock.callback значение [](XAsyncBlock* LambdaAsyncBlock) { FOnlineAsyncTaskGDKJoinSession* Owner = static_cast<FOnlineAsyncTaskGDKJoinSession*>(LambdaAsyncBlock->context); Owner->ProcessGetSessionByHandleResult(); }
237     Объявляет — HRESULT Result = XblMultiplayerGetSessionByHandleAsync(GDKContext, TCHAR_TO_UTF8(*SessionInviteHandle.GetValue()), &AsyncBlock);
238     Если (Result != S_OK)
240       Вызывает UE_LOG_ONLINE_SESSION(Warning, TEXT("Failed to find session."))
241       Вызывает OnFailed(EOnJoinSessionCompleteResult::SessionDoesNotExist)
244   Иначе
244     Если (NamedSession->SessionInfo.IsValid() && StaticCastSharedPtr<FOnlineSessionInfoMpsdGDK>(NamedSession->SessionInfo)->GetGDKMultiplayerSearchHandle().IsValid())
246       Объявляет — const char* HandleID = nullptr;
247       Объявляет — HRESULT Result = XblMultiplayerSearchHandleGetId(StaticCastSharedPtr<FOnlineSessionInfoMpsdGDK>(NamedSession->SessionInfo)->GetGDKMultiplayerSearchHandle(), &HandleID);
248       Если (Result == S_OK)
250         Вызывает UE_LOG_ONLINE_SESSION(Warning, TEXT("Attempting to find session by search handle %s"), UTF8_TO_TCHAR(HandleID))
251         Записывает в AsyncBlock.callback значение [](XAsyncBlock* LambdaAsyncBlock) { FOnlineAsyncTaskGDKJoinSession* Owner = static_cast<FOnlineAsyncTaskGDKJoinSession*>(LambdaAsyncBlock->context); Owner->ProcessGetSessionByHandleResult(); }
257         Записывает в Result значение XblMultiplayerGetSessionByHandleAsync(GDKContext, HandleID, &AsyncBlock)
258         Если (Result != S_OK)
260           Вызывает UE_LOG_ONLINE_SESSION(Warning, TEXT("Failed to find session."))
261           Вызывает OnFailed(EOnJoinSessionCompleteResult::SessionDoesNotExist)
264       Иначе
266         Вызывает UE_LOG_ONLINE_SESSION(Warning, TEXT("Failed get search handleID"))
267         Вызывает OnFailed(EOnJoinSessionCompleteResult::SessionDoesNotExist)
270     Иначе
272       Вызывает UE_LOG_ONLINE_SESSION(Verbose, TEXT("Attempting to find session by reference"))
274       Записывает в AsyncBlock.callback значение [](XAsyncBlock* LambdaAsyncBlock) { FOnlineAsyncTaskGDKJoinSession* Owner = static_cast<FOnlineAsyncTaskGDKJoinSession*>(LambdaAsyncBlock->context); Owner->ProcessGetSessionResult(); }
279       Объявляет — HRESULT Result = XblMultiplayerGetSessionAsync(GDKContext, GDKSessionReference, &AsyncBlock);
280       Если (Result != S_OK)
282         Вызывает UE_LOG_ONLINE_SESSION(Warning, TEXT("Failed to find session."))
283         Вызывает OnFailed(EOnJoinSessionCompleteResult::SessionDoesNotExist)
287 Иначе
289   Вызывает TryJoinSession()
```

<a id="sym-538854"></a>

## FOnlineAsyncTaskGDKJoinSession::Retry::__anon701927f60102

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/AsyncTasks/OnlineAsyncTaskGDKJoinSession.cpp, строка 232 · function

```
FOnlineAsyncTaskGDKJoinSession::Retry::__anon701927f60102(XAsyncBlock* LambdaAsyncBlock)
```

Лямбда AST · строки 232–235

```
231 Захват лямбды — []
233 Объявляет — FOnlineAsyncTaskGDKJoinSession* Owner = static_cast<FOnlineAsyncTaskGDKJoinSession*>(LambdaAsyncBlock->context);
234 Вызывает Owner->ProcessGetSessionByHandleResult()
```

<a id="sym-538855"></a>

## FOnlineAsyncTaskGDKJoinSession::Retry::__anon701927f60202

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/AsyncTasks/OnlineAsyncTaskGDKJoinSession.cpp, строка 252 · function

```
FOnlineAsyncTaskGDKJoinSession::Retry::__anon701927f60202(XAsyncBlock* LambdaAsyncBlock)
```

Лямбда AST · строки 252–255

```
251 Захват лямбды — []
253 Объявляет — FOnlineAsyncTaskGDKJoinSession* Owner = static_cast<FOnlineAsyncTaskGDKJoinSession*>(LambdaAsyncBlock->context);
254 Вызывает Owner->ProcessGetSessionByHandleResult()
```

<a id="sym-538856"></a>

## FOnlineAsyncTaskGDKJoinSession::Retry::__anon701927f60302

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/AsyncTasks/OnlineAsyncTaskGDKJoinSession.cpp, строка 275 · function

```
FOnlineAsyncTaskGDKJoinSession::Retry::__anon701927f60302(XAsyncBlock* LambdaAsyncBlock)
```

Лямбда AST · строки 275–278

```
274 Захват лямбды — []
276 Объявляет — FOnlineAsyncTaskGDKJoinSession* Owner = static_cast<FOnlineAsyncTaskGDKJoinSession*>(LambdaAsyncBlock->context);
277 Вызывает Owner->ProcessGetSessionResult()
```

<a id="sym-538857"></a>

## FOnlineAsyncTaskGDKJoinSession::ProcessGetSessionResultCommon

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/AsyncTasks/OnlineAsyncTaskGDKJoinSession.cpp, строка 293 · function

```
void FOnlineAsyncTaskGDKJoinSession::ProcessGetSessionResultCommon(HRESULT Result)
```

AST · строки 293–311

```
295 Если (Result != S_OK)
297   Если (Result == HTTP_E_STATUS_NOT_FOUND)
299     Вызывает GDKSession.Clear()
300     Вызывает Retry()
302   Иначе
304     Вызывает UE_LOG_ONLINE_SESSION(Warning, TEXT("Failed to find get session."))
305     Вызывает OnFailed(EOnJoinSessionCompleteResult::SessionDoesNotExist)
307   Завершает вызов без значения
310 Вызывает TryJoinSession()
```

<a id="sym-538858"></a>

## FOnlineAsyncTaskGDKJoinSession::ProcessGetSessionResult

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/AsyncTasks/OnlineAsyncTaskGDKJoinSession.cpp, строка 313 · function

```
void FOnlineAsyncTaskGDKJoinSession::ProcessGetSessionResult()
```

AST · строки 313–316

```
315 Вызывает ProcessGetSessionResultCommon(XblMultiplayerGetSessionResult(&AsyncBlock, GDKSession.GetInitReference()))
```

<a id="sym-538859"></a>

## FOnlineAsyncTaskGDKJoinSession::ProcessGetSessionByHandleResult

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/AsyncTasks/OnlineAsyncTaskGDKJoinSession.cpp, строка 318 · function

```
void FOnlineAsyncTaskGDKJoinSession::ProcessGetSessionByHandleResult()
```

AST · строки 318–321

```
320 Вызывает ProcessGetSessionResultCommon(XblMultiplayerGetSessionByHandleResult(&AsyncBlock, GDKSession.GetInitReference()))
```

<a id="sym-538860"></a>

## FOnlineAsyncTaskGDKJoinSession::TryJoinSession

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/AsyncTasks/OnlineAsyncTaskGDKJoinSession.cpp, строка 323 · function

```
void FOnlineAsyncTaskGDKJoinSession::TryJoinSession()
```

AST · строки 323–484

```
326 Если (!GDKSession.IsValid())
328   Вызывает UE_LOG_ONLINE_SESSION(Warning, TEXT("Failed to start session join; GDKSession invalid"))
329   Вызывает OnFailed(EOnJoinSessionCompleteResult::SessionDoesNotExist)
330   Завершает вызов без значения
334 Объявляет — FGDKUserHandle GDKUser;
335 Вызывает XblContextGetUser(GDKContext, GDKUser.GetInitReference())
337 Если (!FOnlineSessionMpsdGDK::CanUserJoinSession(GDKUser, GDKSession))
339   Вызывает UE_LOG_ONLINE_SESSION(Warning, TEXT("Failed to start session join; CanUserJoinSession returned false"))
340   Вызывает OnFailed(EOnJoinSessionCompleteResult::SessionIsFull)
341   Завершает вызов без значения
345 Вызывает LocalMembers.Empty()
346 Объявляет — TArray<uint32> LocalMemberIds;
348 Если (bSessionIsMatchmakingResult)
350   Объявляет — FOnlineIdentityGDKPtr IdentityInt(Subsystem->GetIdentityGDK());
351   Вызывает check(IdentityInt.IsValid())
353   Объявляет — TArray<FGDKUserHandle>& CachedUsers = IdentityInt->GetCachedUsers();
355   Объявляет — const XblMultiplayerSessionMember* Members;
356   Объявляет — uint64 MembersCount = 0;
357   Вызывает XblMultiplayerSessionMembers(GDKSession, &Members, &MembersCount)
359   Цикл — for (int i=0; i<MembersCount; ++i)
361     Объявляет — const XblMultiplayerSessionMember& Member = Members[i];
362     Перебор — for (FGDKUserHandle& User : CachedUsers)
364       Объявляет — uint64 UserId = 0;
365       Если (SUCCEEDED(XUserGetId(User, &UserId)) && Member.Xuid == UserId)
368         Вызывает LocalMembers.Add(&Member)
369         Вызывает LocalMemberIds.Add(Member.MemberId)
370         Выходит из ближайшего цикла или switch — break;
378   Вызывает XblMultiplayerSessionCurrentUserSetMembersInGroup(GDKSession, LocalMemberIds.GetData(), LocalMemberIds.Num())
382 Иначе
385   Объявляет — bool bInitialize = false;
387   Объявляет — const XblMultiplayerSessionConstants* SesessionContants = XblMultiplayerSessionSessionConstants(GDKSession);
389   Если (SesessionContants !=nullptr && SesessionContants->MemberInitialization != nullptr)
391     Записывает в bInitialize значение !(SesessionContants->MemberInitialization->JoinTimeout == 0 && SesessionContants->MemberInitialization->MeasurementTimeout == 0 && SesessionContants->MemberInitialization->EvaluationTimeout == 0 && SesessionContants->MemberInitialization->MembersNeededToStart == 0 && SesessionContants->MemberInitialization->ExternalEvaluation == false)
398   Объявляет — HRESULT Result = XblMultiplayerSessionJoin(GDKSession, nullptr, bInitialize, true);
399   Если (FAILED(Result))
401     Вызывает UE_LOG_ONLINE_SESSION(Warning, TEXT("Failed to join session"))
405 Объявляет — HRESULT Result = XblMultiplayerSessionCurrentUserSetStatus(GDKSession, XblMultiplayerSessionMemberStatus::Active);
406 Если (FAILED(Result))
408   Вызывает UE_LOG_ONLINE_SESSION(Warning, TEXT("Failed to activate user"))
414 Объявляет — bool BindAll = false;
415 Объявляет — TSharedRef<FInternetAddr> LocalIp = ISocketSubsystem::Get(PLATFORM_SOCKETSUBSYSTEM)->GetLocalHostAddr(*GLog, BindAll);
416 Ветка препроцессора — #if WITH_ENGINE
417   Вызывает LocalIp->SetPort(FURL::UrlConfig.DefaultPort)
418   Ветка препроцессора — #else
419     Объявляет — FString Port;
421     Если (FParse::Value(FCommandLine::Get(),TEXT("Port="),Port) == false)
423       Записывает в Port значение GConfig->GetStr( TEXT("URL"), TEXT("Port"), GEngineIni )
425     Вызывает LocalIp->SetPort(FCString::Atoi( *Port ))
427 Если (LocalIp->IsValid())
429   Вызывает XblMultiplayerSessionCurrentUserSetSecureDeviceAddressBase64(GDKSession, TCHAR_TO_UTF8(*FBase64::Encode(LocalIp->ToString(true))))
434 Объявляет — XblMultiplayerSessionChangeTypes SubscriptionType = FOnlineSessionMpsdGDK::GetSubscriptionType(NamedSession->SessionSettings);
435 Вызывает XblMultiplayerSessionSetSessionChangeSubscription(GDKSession, SubscriptionType)
438 Если (!NamedSession->SessionInfo.IsValid())
440   Записывает в NamedSession->SessionInfo значение MakeShared<FOnlineSessionInfoMpsdGDK>(GDKSession)
443 Операция — ++TotalSessionWrites
445 Вызывает FMemory::Memzero(&AsyncBlock, sizeof(AsyncBlock))
446 Записывает в AsyncBlock.context значение this
448 Если (SessionInviteHandle.IsSet())
450   Вызывает UE_LOG_ONLINE_SESSION(Verbose, TEXT("Attempting to join session by session handle %s"), *SessionInviteHandle.GetValue())
451   Записывает в AsyncBlock.callback значение [](XAsyncBlock* LambdaAsyncBlock) { FOnlineAsyncTaskGDKJoinSession* Owner = static_cast<FOnlineAsyncTaskGDKJoinSession*>(LambdaAsyncBlock->context); Owner->ProcessJoinSessionByHandleResult(); }
457   Записывает в Result значение XblMultiplayerWriteSessionByHandleAsync(GDKContext, GDKSession, XblMultiplayerSessionWriteMode::UpdateExisting, TCHAR_TO_UTF8(*SessionInviteHandle.GetValue()), &AsyncBlock)
458   Если (Result != S_OK)
460     Вызывает UE_LOG_ONLINE_SESSION(Warning, TEXT("Failed to start session join write with error 0x%0.8X"), Result)
461     Вызывает OnFailed(EOnJoinSessionCompleteResult::UnknownError)
462     Завершает вызов без значения
465 Иначе
467   Вызывает UE_LOG_ONLINE_SESSION(Verbose, TEXT("Attempting to join session by session object"))
468   Записывает в AsyncBlock.callback значение [](XAsyncBlock* LambdaAsyncBlock) { FOnlineAsyncTaskGDKJoinSession* Owner = static_cast<FOnlineAsyncTaskGDKJoinSession*>(LambdaAsyncBlock->context); Owner->ProcessJoinSessionByHandleResult(); }
474   Объявляет — const XblMultiplayerSessionInfo* SessionInfo = XblMultiplayerSessionGetInfo(GDKSession);
476   Записывает в Result значение XblMultiplayerWriteSessionByHandleAsync(GDKContext, GDKSession, XblMultiplayerSessionWriteMode::UpdateExisting, SessionInfo->SearchHandleId, &AsyncBlock)
477   Если (Result != S_OK)
479     Вызывает UE_LOG_ONLINE_SESSION(Warning, TEXT("Failed to start session join write with error 0x%0.8X"), Result)
480     Вызывает OnFailed(EOnJoinSessionCompleteResult::UnknownError)
481     Завершает вызов без значения
```

<a id="sym-538861"></a>

## FOnlineAsyncTaskGDKJoinSession::TryJoinSession::__anon701927f60402

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/AsyncTasks/OnlineAsyncTaskGDKJoinSession.cpp, строка 452 · function

```
FOnlineAsyncTaskGDKJoinSession::TryJoinSession::__anon701927f60402(XAsyncBlock* LambdaAsyncBlock)
```

Лямбда AST · строки 452–455

```
451 Захват лямбды — []
453 Объявляет — FOnlineAsyncTaskGDKJoinSession* Owner = static_cast<FOnlineAsyncTaskGDKJoinSession*>(LambdaAsyncBlock->context);
454 Вызывает Owner->ProcessJoinSessionByHandleResult()
```

<a id="sym-538862"></a>

## FOnlineAsyncTaskGDKJoinSession::TryJoinSession::__anon701927f60502

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/AsyncTasks/OnlineAsyncTaskGDKJoinSession.cpp, строка 469 · function

```
FOnlineAsyncTaskGDKJoinSession::TryJoinSession::__anon701927f60502(XAsyncBlock* LambdaAsyncBlock)
```

Лямбда AST · строки 469–472

```
468 Захват лямбды — []
470 Объявляет — FOnlineAsyncTaskGDKJoinSession* Owner = static_cast<FOnlineAsyncTaskGDKJoinSession*>(LambdaAsyncBlock->context);
471 Вызывает Owner->ProcessJoinSessionByHandleResult()
```

<a id="sym-538863"></a>

## FOnlineAsyncTaskGDKJoinSession::ProcessJoinSessionByHandleResult

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/AsyncTasks/OnlineAsyncTaskGDKJoinSession.cpp, строка 486 · function

```
void FOnlineAsyncTaskGDKJoinSession::ProcessJoinSessionByHandleResult()
```

AST · строки 486–492

```
488 Объявляет — FGDKMultiplayerSessionHandle NewSessionHandle;
489 Объявляет — HRESULT Result = XblMultiplayerWriteSessionByHandleResult(&AsyncBlock, NewSessionHandle.GetInitReference());
490 Вызывает ProcessJoinSessionResultCommon(NewSessionHandle, Result)
491 Вызывает UE_LOG_ONLINE_SESSION(Log, TEXT("FOnlineAsyncTaskGDKJoinSession::ProcessJoinSessionByHandleResult: XblMultiplayerWriteSessionResult, Result: (0x%0.8X)."), Result)
```

<a id="sym-538864"></a>

## FOnlineAsyncTaskGDKJoinSession::ProcessJoinSessionResultCommon

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/AsyncTasks/OnlineAsyncTaskGDKJoinSession.cpp, строка 494 · function

```
void FOnlineAsyncTaskGDKJoinSession::ProcessJoinSessionResultCommon(FGDKMultiplayerSessionHandle NewSessionHandle,HRESULT Result)
```

AST · строки 494–532

```
496 Если (Result == S_OK)
498   Записывает в GDKSession значение NewSessionHandle
500   Вызывает check(GDKSessionReference)
502   Вызывает Subsystem->GetSessionMessageRouter()->AddOnSessionChangedDelegate(Subsystem->GetSessionInterfaceGDK()->GetMpsdImpl()->OnSessionChangedDelegate, GDKSessionReference)
504   Если (bSessionIsMatchmakingResult)
506     Вызывает TryJoinSessionFromMatchmaking(LocalMembers)
508   Иначе
508     Если (NamedSession->SessionSettings.bIsDedicated)
510       Вызывает TryJoinSessionFromDedicated()
512     Иначе
512       Если (const XblMultiplayerSessionMember* Host = FOnlineSessionMpsdGDK::GetGDKSessionHost(GDKSession))
514         Вызывает TryJoinSessionFromPeer(Host)
516       Иначе
518         Вызывает UE_LOG_ONLINE_SESSION(Warning, TEXT("Failed to join session: no host player and session not dedicated."))
519         Вызывает OnFailed(EOnJoinSessionCompleteResult::CouldNotRetrieveAddress)
520         Завершает вызов без значения
527 Иначе
529   Вызывает UE_LOG_ONLINE_SESSION(Warning, TEXT("Failed to write to session with error 0x%0.8X"), Result)
530   Вызывает OnFailed(EOnJoinSessionCompleteResult::UnknownError)
```

<a id="sym-538865"></a>

## FOnlineAsyncTaskGDKJoinSession::TryJoinSessionFromMatchmaking

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/AsyncTasks/OnlineAsyncTaskGDKJoinSession.cpp, строка 534 · function

```
void FOnlineAsyncTaskGDKJoinSession::TryJoinSessionFromMatchmaking(const TArray<const XblMultiplayerSessionMember * > & InLocalMembers)
```

AST · строки 534–580

```
539 Вызывает OtherLocalPlayersToAdd.Set(0)
540 Записывает в bWasSuccessful значение true
542 Объявляет — XblMultiplayerSessionChangeTypes SubscriptionType = FOnlineSessionMpsdGDK::GetSubscriptionType(NamedSession->SessionSettings);
544 Перебор — for (const XblMultiplayerSessionMember* Member : InLocalMembers)
546   Объявляет — const XblMultiplayerSessionMember* GDKSessionMember = XblMultiplayerSessionCurrentUser(GDKSession);
547   Если (GDKSessionMember != nullptr)
549     Если (Member->Xuid != GDKSessionMember->Xuid)
551       Вызывает OtherLocalPlayersToAdd.Increment()
553       Объявляет — FUniqueNetIdGDKRef MemberId = FUniqueNetIdGDK::Create(Member->Xuid);
554       Объявляет — FGDKContextHandle MemberContext = Subsystem->GetGDKContext(*MemberId);
555       Если (MemberContext)
557         Вызывает Subsystem->CreateAndDispatchAsyncTaskParallel<FOnlineAsyncTaskGDKRegisterLocalUser>( Subsystem, MemberContext, NamedSession->SessionName, MemberId, GDKSession, SubscriptionType, FOnRegisterLocalPlayerCompleteDelegate::CreateRaw(this, &FOnlineAsyncTaskGDKJoinSession::OnAddLocalPlayerComplete), InLocalMembers)
567       Иначе
569         Вызывает UE_LOG_ONLINE_SESSION(Error, TEXT("FOnlineAsyncTaskGDKJoinSession::TryJoinSessionFromMatchmaking - no GDK context for user %s"), *MemberId->ToDebugString())
570         Вызывает OnAddLocalPlayerComplete( *MemberId, EOnJoinSessionCompleteResult::UnknownError )
576 Записывает в bIsComplete значение (OtherLocalPlayersToAdd.GetValue() == 0)
```

<a id="sym-538866"></a>

## FOnlineAsyncTaskGDKJoinSession::TryJoinSessionFromDedicated

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/AsyncTasks/OnlineAsyncTaskGDKJoinSession.cpp, строка 582 · function

```
void FOnlineAsyncTaskGDKJoinSession::TryJoinSessionFromDedicated()
```

Передаёт управление OnSuccess без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 582–586

```
585 Вызывает OnSuccess()
```

<a id="sym-538867"></a>

## FOnlineAsyncTaskGDKJoinSession::TryJoinSessionFromPeer

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/AsyncTasks/OnlineAsyncTaskGDKJoinSession.cpp, строка 588 · function

```
void FOnlineAsyncTaskGDKJoinSession::TryJoinSessionFromPeer(const XblMultiplayerSessionMember * Host)
```

Передаёт управление OnSuccess без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 588–591

```
590 Вызывает OnSuccess()
```

<a id="sym-538868"></a>

## FOnlineAsyncTaskGDKJoinSession::OnAddLocalPlayerComplete

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/AsyncTasks/OnlineAsyncTaskGDKJoinSession.cpp, строка 593 · function

```
void FOnlineAsyncTaskGDKJoinSession::OnAddLocalPlayerComplete(const FUniqueNetId & PlayerId,EOnJoinSessionCompleteResult::Type Result)
```

AST · строки 593–607

```
595 Вызывает OtherLocalPlayersToAdd.Decrement()
597 Если (Result != EOnJoinSessionCompleteResult::Success)
599   Вызывает UE_LOG_ONLINE_SESSION(Error, TEXT("FOnlineAsyncTaskGDKJoinSession::OnAddLocalPlayerComplete: failed to add local player to game session with result %u"), Result)
600   Записывает в bWasSuccessful значение false
603 Если (OtherLocalPlayersToAdd.GetValue() <= 0)
605   Записывает в bIsComplete значение true
```

<a id="sym-538869"></a>

## FOnlineAsyncTaskGDKJoinSession::FOnlineAsyncTaskGDKJoinSession

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/AsyncTasks/OnlineAsyncTaskGDKJoinSession.h, строка 30 · prototype

```
FOnlineAsyncTaskGDKJoinSession::FOnlineAsyncTaskGDKJoinSession(FOnlineSubsystemGDK * const InSubsystem,FGDKContextHandle InContext,FGDKMultiplayerSessionHandle InSession,FNamedOnlineSessionRef InNamedSession,const int32 InMaxRetryCount,const bool bInSessionIsMatchmakingResult,const bool bInSetActivity,const TOptional<FString> & InSessionInviteHandle)
```

Комментарий исходника

```
This constructor takes the GDK Session directly and is safe to call
in non-game threads.

@param InSubsystem the owning GDK online subsystem
@param InContext the GDK context of the user who's updating the session
@param InSession the session we're writing to
@param InNamedSession The named session to join
@param InMaxRetryCount number of times to retry the session write
@param bInSessionIsMatchmakingResult Is this a matchmaking result?
@param bInSetActivity Should we set this as our presence session?
@param InSessionInviteHandle Secret session key in case of invites to private parties
```

<a id="sym-538870"></a>

## FOnlineAsyncTaskGDKJoinSession::FOnlineAsyncTaskGDKJoinSession

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/AsyncTasks/OnlineAsyncTaskGDKJoinSession.h, строка 55 · prototype

```
FOnlineAsyncTaskGDKJoinSession::FOnlineAsyncTaskGDKJoinSession(FOnlineSubsystemGDK * const InSubsystem,FGDKContextHandle InContext,const XblMultiplayerSessionReference * InGDKSessionReference,FNamedOnlineSessionRef InNamedSession,const int32 InMaxRetryCount,const bool bInSessionIsMatchmakingResult,const bool bInSetActivity,const TOptional<FString> & InSessionInviteHandle)
```

[Разбор связанной реализации](symbols-0539.md#sym-538847)

Комментарий исходника

```
This constructor takes a GDK Session Reference and is safe to call
in non-game threads.  We will download the current session object from
the provided reference.

@param InSubsystem the owning GDK online subsystem
@param InContext the GDK context of the user who's updating the session
@param InSessionReference the session reference we need to read to get the session we need to join

@param InNamedSession The named session to join
@param InMaxRetryCount number of times to retry the session write
@param bInSessionIsMatchmakingResult Is this a matchmaking result?
@param bInSetActivity Should we set this as our presence session?
@param InSessionInviteHandle Secret session key in case of invites to private parties
```

<a id="sym-538871"></a>

## FOnlineAsyncTaskGDKJoinSession::ToString

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/AsyncTasks/OnlineAsyncTaskGDKJoinSession.h, строка 66 · function

```
FString FOnlineAsyncTaskGDKJoinSession::ToString() const
```

AST · строки 66–70

```
68 Возвращает FString::Printf(TEXT("FOnlineAsyncTaskGDKJoinSession SessionName=[%s] bWasSuccessful=[%d] JoinResult=[%s] UpdateAttempts=[%d/%d] SessionWrites=[%d] SessionReads=[%d]"), *NamedSession->SessionName.ToString(), WasSuccessful(), LexToString(JoinResult), TotalRetryAttempts, MaxRetryCount, TotalSessionWrites, TotalSessionReads)
```

<a id="sym-538872"></a>

## FOnlineAsyncTaskGDKJoinSession::Initialize

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/AsyncTasks/OnlineAsyncTaskGDKJoinSession.h, строка 72 · prototype

```
void FOnlineAsyncTaskGDKJoinSession::Initialize()
```

[Разбор связанной реализации](symbols-0539.md#sym-538848)

<a id="sym-538873"></a>

## FOnlineAsyncTaskGDKJoinSession::Finalize

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/AsyncTasks/OnlineAsyncTaskGDKJoinSession.h, строка 73 · prototype

```
void FOnlineAsyncTaskGDKJoinSession::Finalize()
```

[Разбор связанной реализации](symbols-0539.md#sym-538849)

<a id="sym-538874"></a>

## FOnlineAsyncTaskGDKJoinSession::TriggerDelegates

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/AsyncTasks/OnlineAsyncTaskGDKJoinSession.h, строка 74 · prototype

```
void FOnlineAsyncTaskGDKJoinSession::TriggerDelegates()
```

[Разбор связанной реализации](symbols-0539.md#sym-538850)

<a id="sym-538875"></a>

## FOnlineAsyncTaskGDKJoinSession::ProcessGetSessionResultCommon

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/AsyncTasks/OnlineAsyncTaskGDKJoinSession.h, строка 76 · prototype

```
void FOnlineAsyncTaskGDKJoinSession::ProcessGetSessionResultCommon(HRESULT Result)
```

[Разбор связанной реализации](symbols-0539.md#sym-538857)

<a id="sym-538876"></a>

## FOnlineAsyncTaskGDKJoinSession::ProcessGetSessionResult

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/AsyncTasks/OnlineAsyncTaskGDKJoinSession.h, строка 77 · prototype

```
void FOnlineAsyncTaskGDKJoinSession::ProcessGetSessionResult()
```

[Разбор связанной реализации](symbols-0539.md#sym-538858)

<a id="sym-538877"></a>

## FOnlineAsyncTaskGDKJoinSession::ProcessGetSessionByHandleResult

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/AsyncTasks/OnlineAsyncTaskGDKJoinSession.h, строка 78 · prototype

```
void FOnlineAsyncTaskGDKJoinSession::ProcessGetSessionByHandleResult()
```

[Разбор связанной реализации](symbols-0539.md#sym-538859)

<a id="sym-538878"></a>

## FOnlineAsyncTaskGDKJoinSession::ProcessJoinSessionResultCommon

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/AsyncTasks/OnlineAsyncTaskGDKJoinSession.h, строка 79 · prototype

```
void FOnlineAsyncTaskGDKJoinSession::ProcessJoinSessionResultCommon(FGDKMultiplayerSessionHandle NewSessionHandle,HRESULT Result)
```

[Разбор связанной реализации](symbols-0539.md#sym-538864)

<a id="sym-538879"></a>

## FOnlineAsyncTaskGDKJoinSession::ProcessJoinSessionByHandleResult

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/AsyncTasks/OnlineAsyncTaskGDKJoinSession.h, строка 80 · prototype

```
void FOnlineAsyncTaskGDKJoinSession::ProcessJoinSessionByHandleResult()
```

[Разбор связанной реализации](symbols-0539.md#sym-538863)

<a id="sym-538880"></a>

## FOnlineAsyncTaskGDKJoinSession::OnSuccess

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/AsyncTasks/OnlineAsyncTaskGDKJoinSession.h, строка 82 · prototype

```
void FOnlineAsyncTaskGDKJoinSession::OnSuccess()
```

[Разбор связанной реализации](symbols-0539.md#sym-538851)

<a id="sym-538881"></a>

## FOnlineAsyncTaskGDKJoinSession::OnFailed

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/AsyncTasks/OnlineAsyncTaskGDKJoinSession.h, строка 83 · prototype

```
void FOnlineAsyncTaskGDKJoinSession::OnFailed(EOnJoinSessionCompleteResult::Type Result)
```

[Разбор связанной реализации](symbols-0539.md#sym-538852)

<a id="sym-538882"></a>

## FOnlineAsyncTaskGDKJoinSession::Retry

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/AsyncTasks/OnlineAsyncTaskGDKJoinSession.h, строка 84 · prototype

```
void FOnlineAsyncTaskGDKJoinSession::Retry()
```

[Разбор связанной реализации](symbols-0539.md#sym-538853)

<a id="sym-538883"></a>

## FOnlineAsyncTaskGDKJoinSession::TryJoinSession

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/AsyncTasks/OnlineAsyncTaskGDKJoinSession.h, строка 85 · prototype

```
void FOnlineAsyncTaskGDKJoinSession::TryJoinSession()
```

[Разбор связанной реализации](symbols-0539.md#sym-538860)

<a id="sym-538884"></a>

## FOnlineAsyncTaskGDKJoinSession::TryJoinSessionFromMatchmaking

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/AsyncTasks/OnlineAsyncTaskGDKJoinSession.h, строка 86 · prototype

```
void FOnlineAsyncTaskGDKJoinSession::TryJoinSessionFromMatchmaking(const TArray<const XblMultiplayerSessionMember * > & LocalMembers)
```

[Разбор связанной реализации](symbols-0539.md#sym-538865)

<a id="sym-538885"></a>

## FOnlineAsyncTaskGDKJoinSession::TryJoinSessionFromDedicated

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/AsyncTasks/OnlineAsyncTaskGDKJoinSession.h, строка 87 · prototype

```
void FOnlineAsyncTaskGDKJoinSession::TryJoinSessionFromDedicated()
```

[Разбор связанной реализации](symbols-0539.md#sym-538866)

<a id="sym-538886"></a>

## FOnlineAsyncTaskGDKJoinSession::TryJoinSessionFromPeer

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/AsyncTasks/OnlineAsyncTaskGDKJoinSession.h, строка 88 · prototype

```
void FOnlineAsyncTaskGDKJoinSession::TryJoinSessionFromPeer(const XblMultiplayerSessionMember * Host)
```

[Разбор связанной реализации](symbols-0539.md#sym-538867)

<a id="sym-538887"></a>

## FOnlineAsyncTaskGDKJoinSession::OnAddLocalPlayerComplete

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/AsyncTasks/OnlineAsyncTaskGDKJoinSession.h, строка 91 · prototype

```
void FOnlineAsyncTaskGDKJoinSession::OnAddLocalPlayerComplete(const FUniqueNetId & PlayerId,EOnJoinSessionCompleteResult::Type Result)
```

[Разбор связанной реализации](symbols-0539.md#sym-538868)

Комментарий исходника

```
Callback when other local players are added to session in matchmaking case
```

<a id="sym-538888"></a>

## FOnlineAsyncTaskGDKMeasureAndUploadQos::FOnlineAsyncTaskGDKMeasureAndUploadQos

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/AsyncTasks/OnlineAsyncTaskGDKMeasureAndUploadQos.cpp, строка 16 · function

```
FOnlineAsyncTaskGDKMeasureAndUploadQos::FOnlineAsyncTaskGDKMeasureAndUploadQos(FOnlineSubsystemGDK * InSubsystem,FGDKContextHandle InContext,FNamedOnlineSessionRef InNamedSession,FGDKMultiplayerSessionHandle InGDKSession,int RetryCount,int32 InQosTimeoutMs,int32 InQosProbeCount)
```

AST · строки 16–29

```
24 Инициализирует — : FOnlineAsyncTaskGDK(InSubsystem, TEXT("FOnlineAsyncTaskGDKMeasureAndUploadQos"), 0) , NamedSession(InNamedSession) , GDKSession(InGDKSession) , GDKContext(InContext)
28 Пустое тело функции.
```

<a id="sym-538889"></a>

## FOnlineAsyncTaskGDKMeasureAndUploadQos::Tick

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/AsyncTasks/OnlineAsyncTaskGDKMeasureAndUploadQos.cpp, строка 31 · function

```
void FOnlineAsyncTaskGDKMeasureAndUploadQos::Tick()
```

AST · строки 31–56

```
33 Объявляет — FOnlineSessionSetting * QOSSetting = NamedSession->SessionSettings.Settings.Find(SETTING_QOS);
34 Объявляет — FString QOSString;
35 Если (QOSSetting != nullptr)
37   Записывает в bWasSuccessful значение false
38   Записывает в QOSString значение QOSSetting->Data.ToString()
39   Если (QOSString.IsEmpty())
41     Вызывает UE_LOG_ONLINE(Error, TEXT("FOnlineAsyncTaskGDKMeasureAndUploadQos- failed retrieve QOS measurements"))
42     Записывает в bIsComplete значение true
43     Завершает вызов без значения
45   Объявляет — HRESULT Result = XblMultiplayerSessionCurrentUserSetServerQosMeasurements(GDKSession, TCHAR_TO_UTF8(*QOSString));
46   Если (SUCCEEDED(Result))
48     Записывает в bWasSuccessful значение true
50   Иначе
52     Вызывает UE_LOG_ONLINE(Error, TEXT("FOnlineAsyncTaskGDKMeasureAndUploadQos- failed to write QOS to session: 0x%08X"), Result)
54   Записывает в bIsComplete значение true
```

<a id="sym-538890"></a>

## FOnlineAsyncTaskGDKMeasureAndUploadQos::Initialize

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/AsyncTasks/OnlineAsyncTaskGDKMeasureAndUploadQos.cpp, строка 58 · function

```
void FOnlineAsyncTaskGDKMeasureAndUploadQos::Initialize()
```

AST · строки 58–62

```
60 Вызывает QUICK_SCOPE_CYCLE_COUNTER(STAT_FOnlineAsyncTaskGDKMeasureAndUploadQos_Initialize_Delegate)
61 Вызывает Subsystem->GetSessionInterface()->TriggerOnQosDataRequestedDelegates(NamedSession->SessionName)
```

<a id="sym-538891"></a>

## FOnlineAsyncTaskGDKMeasureAndUploadQos::TriggerDelegates

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/AsyncTasks/OnlineAsyncTaskGDKMeasureAndUploadQos.cpp, строка 64 · function

```
void FOnlineAsyncTaskGDKMeasureAndUploadQos::TriggerDelegates()
```

AST · строки 64–75

```
66 Если (!bWasSuccessful)
68   Объявляет — FOnlineMatchmakingInterfaceGDKPtr MatchmakingInterface = Subsystem->GetMatchmakingInterfaceGDK();
69   Вызывает MatchmakingInterface->SetTicketState(NamedSession->SessionName, EOnlineGDKMatchmakingState::None)
70   Вызывает QUICK_SCOPE_CYCLE_COUNTER(STAT_FOnlineAsyncTaskGDKMeasureAndUploadQos_TriggerDelegates)
71   Вызывает MatchmakingInterface->TriggerOnMatchmakingCompleteDelegates(NamedSession->SessionName, false)
```

<a id="sym-538892"></a>

## FOnlineAsyncTaskGDKMeasureAndUploadQos::FOnlineAsyncTaskGDKMeasureAndUploadQos

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/AsyncTasks/OnlineAsyncTaskGDKMeasureAndUploadQos.h, строка 20 · prototype

```
FOnlineAsyncTaskGDKMeasureAndUploadQos::FOnlineAsyncTaskGDKMeasureAndUploadQos(FOnlineSubsystemGDK * InSubsystem,FGDKContextHandle InContext,FNamedOnlineSessionRef InNamedSession,FGDKMultiplayerSessionHandle InSession,int32 RetryCount,int32 InQosTimeoutMs,int32 InQosProbeCount)
```

Реализация для этой записи пока не установлена.

<a id="sym-538893"></a>

## FOnlineAsyncTaskGDKMeasureAndUploadQos::Initialize

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/AsyncTasks/OnlineAsyncTaskGDKMeasureAndUploadQos.h, строка 29 · prototype

```
void FOnlineAsyncTaskGDKMeasureAndUploadQos::Initialize()
```

[Разбор связанной реализации](symbols-0539.md#sym-538890)

<a id="sym-538894"></a>

## FOnlineAsyncTaskGDKMeasureAndUploadQos::ToString

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/AsyncTasks/OnlineAsyncTaskGDKMeasureAndUploadQos.h, строка 30 · function

```
FString FOnlineAsyncTaskGDKMeasureAndUploadQos::ToString() const
```

Возвращает результат TEXT с аргументами "MeasureAndUploadQosAsync". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 30–30

```
30 Возвращает TEXT("MeasureAndUploadQosAsync")
```

<a id="sym-538895"></a>

## FOnlineAsyncTaskGDKMeasureAndUploadQos::TriggerDelegates

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/AsyncTasks/OnlineAsyncTaskGDKMeasureAndUploadQos.h, строка 31 · prototype

```
void FOnlineAsyncTaskGDKMeasureAndUploadQos::TriggerDelegates()
```

[Разбор связанной реализации](symbols-0539.md#sym-538891)

<a id="sym-538896"></a>

## FOnlineAsyncTaskGDKMeasureAndUploadQos::Tick

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/AsyncTasks/OnlineAsyncTaskGDKMeasureAndUploadQos.h, строка 32 · prototype

```
void FOnlineAsyncTaskGDKMeasureAndUploadQos::Tick()
```

[Разбор связанной реализации](symbols-0539.md#sym-538889)

<a id="sym-538897"></a>

## FOnlineAsyncTaskGDKMpaDeleteActivity::FOnlineAsyncTaskGDKMpaDeleteActivity

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/AsyncTasks/OnlineAsyncTaskGDKMpaDeleteActivity.cpp, строка 14 · function

```
THIRD_PARTY_INCLUDES_START THIRD_PARTY_INCLUDES_END FOnlineAsyncTaskGDKMpaDeleteActivity::FOnlineAsyncTaskGDKMpaDeleteActivity(FOnlineSubsystemGDK * InGDKInterface,FGDKContextHandle InGDKContext,const FUniqueNetIdGDKRef & InUserIdGDK,FOnlineAsyncTaskGDKMpaDeleteActivity::FOnComplete InTaskCompletionDelegate)
```

AST · строки 14–25

```
20 Инициализирует — : FOnlineAsyncTaskGDK(InGDKInterface, TEXT("FOnlineAsyncTaskGDKMpaDeleteActivity")) , GDKContext(InGDKContext) , UserIdGDK(InUserIdGDK) , TaskCompletionDelegate(InTaskCompletionDelegate)
24 Пустое тело функции.
```

<a id="sym-538898"></a>

## FOnlineAsyncTaskGDKMpaDeleteActivity::Initialize

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/AsyncTasks/OnlineAsyncTaskGDKMpaDeleteActivity.cpp, строка 27 · function

```
void FOnlineAsyncTaskGDKMpaDeleteActivity::Initialize()
```

AST · строки 27–40

```
29 Объявляет — FOnlineSessionMpaGDKPtr SessionInterfaceMpa = Subsystem->GetSessionInterfaceGDK()->GetMpaImpl();
30 Объявляет — HRESULT Result = XblMultiplayerActivityDeleteActivityAsync(GDKContext, *AsyncBlock);
31 Вызывает SessionInterfaceMpa->ClearMpaActivity(UserIdGDK)
33 Если (Result != S_OK)
35   Вызывает UE_LOG_ONLINE(Error, TEXT("Error deleting MPA activity when start, error: (0x%0.8X)."), Result)
37   Записывает в bWasSuccessful значение false
38   Записывает в bIsComplete значение true
```

<a id="sym-538899"></a>

## FOnlineAsyncTaskGDKMpaDeleteActivity::ProcessResults

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/AsyncTasks/OnlineAsyncTaskGDKMpaDeleteActivity.cpp, строка 42 · function

```
void FOnlineAsyncTaskGDKMpaDeleteActivity::ProcessResults()
```

AST · строки 42–56

```
44 Объявляет — HRESULT Result = XAsyncGetStatus(*AsyncBlock, false);
45 Если (FAILED(Result))
47   Вызывает UE_LOG_ONLINE(Error, TEXT("Error deleting MPA activity, error: (0x%0.8X)."), Result)
49   Записывает в bWasSuccessful значение false
51 Иначе
53   Записывает в bWasSuccessful значение true
55 Записывает в bIsComplete значение true
```

<a id="sym-538900"></a>

## FOnlineAsyncTaskGDKMpaDeleteActivity::TriggerDelegates

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/AsyncTasks/OnlineAsyncTaskGDKMpaDeleteActivity.cpp, строка 58 · function

```
void FOnlineAsyncTaskGDKMpaDeleteActivity::TriggerDelegates()
```

AST · строки 58–62

```
60 Вызывает QUICK_SCOPE_CYCLE_COUNTER(STAT_FOnlineAsyncTaskGDKMpaDeleteActivity_TriggerDelegates)
61 Вызывает TaskCompletionDelegate.ExecuteIfBound(bWasSuccessful)
```

<a id="sym-538901"></a>

## FOnlineAsyncTaskGDKMpaDeleteActivity::DECLARE_DELEGATE_OneParam

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/AsyncTasks/OnlineAsyncTaskGDKMpaDeleteActivity.h, строка 14 · prototype

```
FOnlineAsyncTaskGDKMpaDeleteActivity::DECLARE_DELEGATE_OneParam(FOnComplete,bool)
```

Явное объявление · строки 14–14

```
Объявляет одноадресный делегат. Аргументы объявления — (FOnComplete,bool). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:48  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-538902"></a>

## FOnlineAsyncTaskGDKMpaDeleteActivity::FOnlineAsyncTaskGDKMpaDeleteActivity

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/AsyncTasks/OnlineAsyncTaskGDKMpaDeleteActivity.h, строка 16 · prototype

```
FOnlineAsyncTaskGDKMpaDeleteActivity::FOnlineAsyncTaskGDKMpaDeleteActivity(FOnlineSubsystemGDK * InGDKInterface,FGDKContextHandle InGDKContext,const FUniqueNetIdGDKRef & InUserIdGDK,FOnComplete InTaskCompletionDelegate)
```

Реализация для этой записи пока не установлена.

<a id="sym-538903"></a>

## FOnlineAsyncTaskGDKMpaDeleteActivity::ToString

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/AsyncTasks/OnlineAsyncTaskGDKMpaDeleteActivity.h, строка 23 · function

```
FString FOnlineAsyncTaskGDKMpaDeleteActivity::ToString() const
```

Возвращает результат TEXT с аргументами "FOnlineAsyncTaskGDKMpaDeleteActivity". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 23–23

```
23 Возвращает TEXT("FOnlineAsyncTaskGDKMpaDeleteActivity")
```

<a id="sym-538904"></a>

## FOnlineAsyncTaskGDKMpaDeleteActivity::Initialize

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/AsyncTasks/OnlineAsyncTaskGDKMpaDeleteActivity.h, строка 25 · prototype

```
void FOnlineAsyncTaskGDKMpaDeleteActivity::Initialize()
```

[Разбор связанной реализации](symbols-0539.md#sym-538898)

<a id="sym-538905"></a>

## FOnlineAsyncTaskGDKMpaDeleteActivity::ProcessResults

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/AsyncTasks/OnlineAsyncTaskGDKMpaDeleteActivity.h, строка 26 · prototype

```
void FOnlineAsyncTaskGDKMpaDeleteActivity::ProcessResults()
```

[Разбор связанной реализации](symbols-0539.md#sym-538899)

<a id="sym-538906"></a>

## FOnlineAsyncTaskGDKMpaDeleteActivity::TriggerDelegates

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/AsyncTasks/OnlineAsyncTaskGDKMpaDeleteActivity.h, строка 27 · prototype

```
void FOnlineAsyncTaskGDKMpaDeleteActivity::TriggerDelegates()
```

[Разбор связанной реализации](symbols-0539.md#sym-538900)

<a id="sym-538907"></a>

## FOnlineAsyncTaskGDKMpaGetActivities::FOnlineAsyncTaskGDKMpaGetActivities

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/AsyncTasks/OnlineAsyncTaskGDKMpaGetActivities.cpp, строка 14 · function

```
THIRD_PARTY_INCLUDES_START THIRD_PARTY_INCLUDES_END FOnlineAsyncTaskGDKMpaGetActivities::FOnlineAsyncTaskGDKMpaGetActivities(FOnlineSubsystemGDK * InGDKInterface,FGDKContextHandle InGDKContext,const TArray<uint64> & InGDKUserIds,FOnlineAsyncTaskGDKMpaGetActivities::FOnComplete InTaskCompletionDelegate)
```

AST · строки 14–25

```
20 Инициализирует — : FOnlineAsyncTaskGDK(InGDKInterface, TEXT("FOnlineAsyncTaskGDKMpaGetActivities")) , GDKContext(InGDKContext) , GDKUserIds(InGDKUserIds) , TaskCompletionDelegate(InTaskCompletionDelegate)
24 Пустое тело функции.
```

<a id="sym-538908"></a>

## FOnlineAsyncTaskGDKMpaGetActivities::Initialize

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/AsyncTasks/OnlineAsyncTaskGDKMpaGetActivities.cpp, строка 27 · function

```
void FOnlineAsyncTaskGDKMpaGetActivities::Initialize()
```

AST · строки 27–50

```
29 Если (GDKUserIds.IsEmpty())
31   Вызывает UE_LOG_ONLINE(Error, TEXT("Error getting MPA activities, GDKUserIds can't be empty."))
32   Записывает в bWasSuccessful значение false
33   Записывает в bIsComplete значение true
34   Завершает вызов без значения
37 Объявляет — HRESULT Result = XblMultiplayerActivityGetActivityAsync( GDKContext, GDKUserIds.GetData(), GDKUserIds.Num(), *AsyncBlock);
43 Если (Result != S_OK)
45   Вызывает UE_LOG_ONLINE(Error, TEXT("Error getting MPA activities when start, error: (0x%0.8X)."), Result)
47   Записывает в bWasSuccessful значение false
48   Записывает в bIsComplete значение true
```

<a id="sym-538909"></a>

## FOnlineAsyncTaskGDKMpaGetActivities::ProcessResults

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/AsyncTasks/OnlineAsyncTaskGDKMpaGetActivities.cpp, строка 52 · function

```
void FOnlineAsyncTaskGDKMpaGetActivities::ProcessResults()
```

AST · строки 52–89

```
54 Объявляет — size_t ResultSize = 0;
55 Объявляет — HRESULT Result = XblMultiplayerActivityGetActivityResultSize(*AsyncBlock, &ResultSize);
57 Если (Result == S_OK)
59   Объявляет — TArray<uint8> Buffer;
60   Вызывает Buffer.Reserve(ResultSize)
61   Объявляет — XblMultiplayerActivityInfo* ActivityInfoArray = nullptr;
62   Объявляет — size_t ResultCount = 0;
64   Записывает в Result значение XblMultiplayerActivityGetActivityResult(*AsyncBlock, ResultSize, Buffer.GetData(), &ActivityInfoArray, &ResultCount, nullptr/*bufferUsed*/)
65   Если (Result == S_OK)
67     Записывает в bWasSuccessful значение true
68     Вызывает OnlineSessions.Reserve(ResultCount)
69     Цикл — for (size_t i = 0; i < ResultCount; ++i)
71       Объявляет — const XblMultiplayerActivityInfo& ActivityInfo = ActivityInfoArray[i];
72       Объявляет — FOnlineSession OnlineSession;
73       Записывает в OnlineSession.OwningUserId значение FUniqueNetIdGDK::Create(ActivityInfo.xuid)
74       Объявляет — FOnlineSessionGDKPtr SessionInterface = Subsystem->GetSessionInterfaceGDK();
75       Вызывает OnlineSession.SessionSettings.Set(SETTING_CUSTOM_JOIN_INFO, FString(ActivityInfo.connectionString))
76       Записывает в OnlineSession.SessionSettings.bAllowJoinViaPresence значение ActivityInfo.joinRestriction == XblMultiplayerActivityJoinRestriction::Followed
78       Вызывает OnlineSessions.Add(OnlineSession)
82 Иначе
84   Вызывает UE_LOG_ONLINE(Error, TEXT("Error getting MPA activities, error: (0x%0.8X)."), Result)
85   Записывает в bWasSuccessful значение false
88 Записывает в bIsComplete значение true
```

<a id="sym-538910"></a>

## FOnlineAsyncTaskGDKMpaGetActivities::TriggerDelegates

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/AsyncTasks/OnlineAsyncTaskGDKMpaGetActivities.cpp, строка 91 · function

```
void FOnlineAsyncTaskGDKMpaGetActivities::TriggerDelegates()
```

AST · строки 91–95

```
93 Вызывает QUICK_SCOPE_CYCLE_COUNTER(STAT_FOnlineAsyncTaskGDKMpaGetActivities_TriggerDelegates)
94 Вызывает TaskCompletionDelegate.ExecuteIfBound(bWasSuccessful, MoveTemp(OnlineSessions))
```

<a id="sym-538911"></a>

## FOnlineAsyncTaskGDKMpaGetActivities::DECLARE_DELEGATE_TwoParams

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/AsyncTasks/OnlineAsyncTaskGDKMpaGetActivities.h, строка 14 · prototype

```
FOnlineAsyncTaskGDKMpaGetActivities::DECLARE_DELEGATE_TwoParams(FOnComplete,bool,TArray<FOnlineSession>)
```

Явное объявление · строки 14–14

```
Объявляет одноадресный делегат. Аргументы объявления — (FOnComplete,bool,TArray<FOnlineSession>). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:57  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void(Param1Type, Param2Type))
```

<a id="sym-538912"></a>

## FOnlineAsyncTaskGDKMpaGetActivities::FOnlineAsyncTaskGDKMpaGetActivities

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/AsyncTasks/OnlineAsyncTaskGDKMpaGetActivities.h, строка 16 · prototype

```
FOnlineAsyncTaskGDKMpaGetActivities::FOnlineAsyncTaskGDKMpaGetActivities(FOnlineSubsystemGDK * InGDKInterface,FGDKContextHandle InGDKContext,const TArray<uint64> & InGDKUserIds,FOnComplete InTaskCompletionDelegate)
```

Реализация для этой записи пока не установлена.

<a id="sym-538913"></a>

## FOnlineAsyncTaskGDKMpaGetActivities::ToString

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/AsyncTasks/OnlineAsyncTaskGDKMpaGetActivities.h, строка 23 · function

```
FString FOnlineAsyncTaskGDKMpaGetActivities::ToString() const
```

Возвращает результат TEXT с аргументами "FOnlineAsyncTaskGDKMpaGetActivities". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 23–23

```
23 Возвращает TEXT("FOnlineAsyncTaskGDKMpaGetActivities")
```

<a id="sym-538914"></a>

## FOnlineAsyncTaskGDKMpaGetActivities::Initialize

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/AsyncTasks/OnlineAsyncTaskGDKMpaGetActivities.h, строка 25 · prototype

```
void FOnlineAsyncTaskGDKMpaGetActivities::Initialize()
```

[Разбор связанной реализации](symbols-0539.md#sym-538908)

<a id="sym-538915"></a>

## FOnlineAsyncTaskGDKMpaGetActivities::ProcessResults

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/AsyncTasks/OnlineAsyncTaskGDKMpaGetActivities.h, строка 26 · prototype

```
void FOnlineAsyncTaskGDKMpaGetActivities::ProcessResults()
```

[Разбор связанной реализации](symbols-0539.md#sym-538909)

<a id="sym-538916"></a>

## FOnlineAsyncTaskGDKMpaGetActivities::TriggerDelegates

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/AsyncTasks/OnlineAsyncTaskGDKMpaGetActivities.h, строка 27 · prototype

```
void FOnlineAsyncTaskGDKMpaGetActivities::TriggerDelegates()
```

[Разбор связанной реализации](symbols-0539.md#sym-538910)

<a id="sym-538917"></a>

## FOnlineAsyncTaskGDKMpaSendInvites::FOnlineAsyncTaskGDKMpaSendInvites

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/AsyncTasks/OnlineAsyncTaskGDKMpaSendInvites.cpp, строка 10 · function

```
THIRD_PARTY_INCLUDES_START THIRD_PARTY_INCLUDES_END FOnlineAsyncTaskGDKMpaSendInvites::FOnlineAsyncTaskGDKMpaSendInvites(FOnlineSubsystemGDK * InGDKInterface,FGDKContextHandle InGDKContext,const TArray<uint64> & InGDKUserIds,bool InAllowCrossPlatformJoin,const FString & InConnectionString)
```

AST · строки 10–23

```
17 Инициализирует — : FOnlineAsyncTaskGDK(InGDKInterface, TEXT("FOnlineAsyncTaskGDKMpaSendInvites")) , GDKContext(InGDKContext) , GDKUserIds(InGDKUserIds) , AllowCrossPlatformJoin(InAllowCrossPlatformJoin) , ConnectionString(InConnectionString)
22 Пустое тело функции.
```

<a id="sym-538918"></a>

## FOnlineAsyncTaskGDKMpaSendInvites::Initialize

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/AsyncTasks/OnlineAsyncTaskGDKMpaSendInvites.cpp, строка 25 · function

```
void FOnlineAsyncTaskGDKMpaSendInvites::Initialize()
```

AST · строки 25–50

```
27 Если (GDKUserIds.IsEmpty())
29   Вызывает UE_LOG_ONLINE(Error, TEXT("Error sending MPA invites, GDKUserIds can't be empty."))
30   Записывает в bWasSuccessful значение false
31   Записывает в bIsComplete значение true
32   Завершает вызов без значения
35 Объявляет — HRESULT Result = XblMultiplayerActivitySendInvitesAsync( GDKContext, GDKUserIds.GetData(), GDKUserIds.Num(), AllowCrossPlatformJoin, TCHAR_TO_ANSI(*ConnectionString), *AsyncBlock);
43 Если (Result != S_OK)
45   Вызывает UE_LOG_ONLINE(Error, TEXT("Error sending MPA invites when start, error: (0x%0.8X)."), Result)
47   Записывает в bWasSuccessful значение false
48   Записывает в bIsComplete значение true
```

<a id="sym-538919"></a>

## FOnlineAsyncTaskGDKMpaSendInvites::ProcessResults

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/AsyncTasks/OnlineAsyncTaskGDKMpaSendInvites.cpp, строка 52 · function

```
void FOnlineAsyncTaskGDKMpaSendInvites::ProcessResults()
```

AST · строки 52–65

```
54 Объявляет — HRESULT Result = XAsyncGetStatus(*AsyncBlock, false);
55 Если (FAILED(Result))
57   Вызывает UE_LOG_ONLINE(Error, TEXT("Error sending MPA invites, error: (0x%0.8X)."), Result)
58   Записывает в bWasSuccessful значение false
60 Иначе
62   Записывает в bWasSuccessful значение true
64 Записывает в bIsComplete значение true
```

<a id="sym-538920"></a>

## FOnlineAsyncTaskGDKMpaSendInvites::FOnlineAsyncTaskGDKMpaSendInvites

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/AsyncTasks/OnlineAsyncTaskGDKMpaSendInvites.h, строка 14 · prototype

```
FOnlineAsyncTaskGDKMpaSendInvites::FOnlineAsyncTaskGDKMpaSendInvites(FOnlineSubsystemGDK * InGDKInterface,FGDKContextHandle InGDKContext,const TArray<uint64> & InGDKUserIds,bool InAllowCrossPlatformJoin,const FString & InConnectionString)
```

Реализация для этой записи пока не установлена.

<a id="sym-538921"></a>

## FOnlineAsyncTaskGDKMpaSendInvites::ToString

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/AsyncTasks/OnlineAsyncTaskGDKMpaSendInvites.h, строка 22 · function

```
FString FOnlineAsyncTaskGDKMpaSendInvites::ToString() const
```

Возвращает результат TEXT с аргументами "FOnlineAsyncTaskGDKMpaSendInvites". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 22–22

```
22 Возвращает TEXT("FOnlineAsyncTaskGDKMpaSendInvites")
```

<a id="sym-538922"></a>

## FOnlineAsyncTaskGDKMpaSendInvites::Initialize

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/AsyncTasks/OnlineAsyncTaskGDKMpaSendInvites.h, строка 24 · prototype

```
void FOnlineAsyncTaskGDKMpaSendInvites::Initialize()
```

[Разбор связанной реализации](symbols-0539.md#sym-538918)

<a id="sym-538923"></a>

## FOnlineAsyncTaskGDKMpaSendInvites::ProcessResults

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/AsyncTasks/OnlineAsyncTaskGDKMpaSendInvites.h, строка 25 · prototype

```
void FOnlineAsyncTaskGDKMpaSendInvites::ProcessResults()
```

[Разбор связанной реализации](symbols-0539.md#sym-538919)

<a id="sym-538924"></a>

## FOnlineAsyncTaskGDKMpaSendInvitesWithUI::FOnlineAsyncTaskGDKMpaSendInvitesWithUI

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/AsyncTasks/OnlineAsyncTaskGDKMpaSendInvitesWithUI.cpp, строка 10 · function

```
THIRD_PARTY_INCLUDES_START THIRD_PARTY_INCLUDES_END FOnlineAsyncTaskGDKMpaSendInvitesWithUI::FOnlineAsyncTaskGDKMpaSendInvitesWithUI(FOnlineSubsystemGDK * InGDKInterface,FGDKContextHandle InGDKContext,FGDKUserHandle InGDKUser)
```

AST · строки 10–19

```
15 Инициализирует — : FOnlineAsyncTaskGDK(InGDKInterface, TEXT("FOnlineAsyncTaskGDKMpaSendInvitesWithUI")) , GDKContext(InGDKContext) , GDKUser(InGDKUser)
18 Пустое тело функции.
```

<a id="sym-538925"></a>

## FOnlineAsyncTaskGDKMpaSendInvitesWithUI::Initialize

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/AsyncTasks/OnlineAsyncTaskGDKMpaSendInvitesWithUI.cpp, строка 21 · function

```
void FOnlineAsyncTaskGDKMpaSendInvitesWithUI::Initialize()
```

AST · строки 21–32

```
23 Объявляет — HRESULT Result = XGameUiShowMultiplayerActivityGameInviteAsync(*AsyncBlock, GDKUser);
25 Если (Result != S_OK)
27   Вызывает UE_LOG_ONLINE(Error, TEXT("Error sending MPA invites with UI when start, error: (0x%0.8X)."), Result)
29   Записывает в bWasSuccessful значение false
30   Записывает в bIsComplete значение true
```

<a id="sym-538926"></a>

## FOnlineAsyncTaskGDKMpaSendInvitesWithUI::ProcessResults

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/AsyncTasks/OnlineAsyncTaskGDKMpaSendInvitesWithUI.cpp, строка 34 · function

```
void FOnlineAsyncTaskGDKMpaSendInvitesWithUI::ProcessResults()
```

AST · строки 34–47

```
36 Объявляет — HRESULT Result = XAsyncGetStatus(*AsyncBlock, false);
37 Если (FAILED(Result))
39   Вызывает UE_LOG_ONLINE(Error, TEXT("Error sending MPA invites, error: (0x%0.8X)."), Result)
40   Записывает в bWasSuccessful значение false
42 Иначе
44   Записывает в bWasSuccessful значение true
46 Записывает в bIsComplete значение true
```

<a id="sym-538927"></a>

## FOnlineAsyncTaskGDKMpaSendInvitesWithUI::FOnlineAsyncTaskGDKMpaSendInvitesWithUI

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/AsyncTasks/OnlineAsyncTaskGDKMpaSendInvitesWithUI.h, строка 14 · prototype

```
FOnlineAsyncTaskGDKMpaSendInvitesWithUI::FOnlineAsyncTaskGDKMpaSendInvitesWithUI(FOnlineSubsystemGDK * InGDKInterface,FGDKContextHandle InGDKContext,FGDKUserHandle InGDKUser)
```

Реализация для этой записи пока не установлена.

<a id="sym-538928"></a>

## FOnlineAsyncTaskGDKMpaSendInvitesWithUI::ToString

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/AsyncTasks/OnlineAsyncTaskGDKMpaSendInvitesWithUI.h, строка 20 · function

```
FString FOnlineAsyncTaskGDKMpaSendInvitesWithUI::ToString() const
```

Возвращает результат TEXT с аргументами "FOnlineAsyncTaskGDKMpaSendInvitesWithUI". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 20–20

```
20 Возвращает TEXT("FOnlineAsyncTaskGDKMpaSendInvitesWithUI")
```

<a id="sym-538929"></a>

## FOnlineAsyncTaskGDKMpaSendInvitesWithUI::Initialize

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/AsyncTasks/OnlineAsyncTaskGDKMpaSendInvitesWithUI.h, строка 22 · prototype

```
void FOnlineAsyncTaskGDKMpaSendInvitesWithUI::Initialize()
```

[Разбор связанной реализации](symbols-0539.md#sym-538925)

<a id="sym-538930"></a>

## FOnlineAsyncTaskGDKMpaSendInvitesWithUI::ProcessResults

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/AsyncTasks/OnlineAsyncTaskGDKMpaSendInvitesWithUI.h, строка 23 · prototype

```
void FOnlineAsyncTaskGDKMpaSendInvitesWithUI::ProcessResults()
```

[Разбор связанной реализации](symbols-0539.md#sym-538926)

<a id="sym-538931"></a>

## FOnlineAsyncTaskGDKMpaSetActivity::FOnlineAsyncTaskGDKMpaSetActivity

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/AsyncTasks/OnlineAsyncTaskGDKMpaSetActivity.cpp, строка 21 · function

```
FOnlineAsyncTaskGDKMpaSetActivity::FOnlineAsyncTaskGDKMpaSetActivity(FOnlineSubsystemGDK * InGDKInterface,FGDKContextHandle InGDKContext,const FUniqueNetIdGDKRef & InUserIdGDK,const FName & InSessionName,const FString & InConnectionString,const FString & InGroupId,uint32 InCurrentPlayers,bool InAllowCrossPlatformJoin,const FOnlineSessionSettings & InOnlineSessionSettings,FOnlineAsyncTaskGDKMpaSetActivity::FOnComplete InTaskCompletionDelegate)
```

AST · строки 21–44

```
33 Инициализирует — : FOnlineAsyncTaskGDK(InGDKInterface, TEXT("FOnlineAsyncTaskGDKMpaSetActivity")) , GDKContext(InGDKContext) , UserIdGDK(InUserIdGDK) , SessionName(InSessionName) , ConnectionString(TCHAR_TO_ANSI(*InConnectionString)) , GroupId(TCHAR_TO_ANSI(*InGroupId)) , CurrentPlayers(InCurrentPlayers) , AllowCrossPlatformJoin(InAllowCrossPlatformJoin) , OnlineSessionSettings(InOnlineSessionSettings) , TaskCompletionDelegate(InTaskCompletionDelegate)
43 Пустое тело функции.
```

<a id="sym-538932"></a>

## UE::Online::Private::GetMaxPlayers

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/AsyncTasks/OnlineAsyncTaskGDKMpaSetActivity.cpp, строка 53 · function

```
uint32 UE::Online::Private::GetMaxPlayers(const FOnlineSessionSettings & OnlineSessionSettings)
```

AST · строки 53–67

```
55 Если (OnlineSessionSettings.bShouldAdvertise)
57   Возвращает OnlineSessionSettings.NumPublicConnections
59 Иначе
59   Если (OnlineSessionSettings.bAllowJoinViaPresence)
61     Возвращает OnlineSessionSettings.NumPrivateConnections
63   Иначе
65     Возвращает OnlineSessionSettings.NumPrivateConnections
```

<a id="sym-538933"></a>

## UE::Online::Private::GetJoinRestriction

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/AsyncTasks/OnlineAsyncTaskGDKMpaSetActivity.cpp, строка 69 · function

```
XblMultiplayerActivityJoinRestriction UE::Online::Private::GetJoinRestriction(const FOnlineSessionSettings & OnlineSessionSettings)
```

AST · строки 69–79

```
73 Если (OnlineSessionSettings.bAllowJoinViaPresence)
75   Возвращает XblMultiplayerActivityJoinRestriction::Followed
78 Возвращает XblMultiplayerActivityJoinRestriction::InviteOnly
```

<a id="sym-538934"></a>

## UE::Online::Private::GetJoinRestrictionAsString

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/AsyncTasks/OnlineAsyncTaskGDKMpaSetActivity.cpp, строка 81 · function

```
FString UE::Online::Private::GetJoinRestrictionAsString(const FOnlineSessionSettings & OnlineSessionSettings)
```

AST · строки 81–90

```
83 Выбор ветви — switch (GetJoinRestriction(OnlineSessionSettings))
85   Ветка XblMultiplayerActivityJoinRestriction::Followed
85     Возвращает TEXT("Followed")
86   Ветка XblMultiplayerActivityJoinRestriction::Public
86     Возвращает TEXT("Public")
87   Ветка XblMultiplayerActivityJoinRestriction::InviteOnly
87     Возвращает TEXT("InviteOnly")
88   Ветка default
88     Вызывает checkNoEntry()
88     Возвращает "Unknown"
```

<a id="sym-538935"></a>

## UE::Online::Private::GetLocalUserId

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/AsyncTasks/OnlineAsyncTaskGDKMpaSetActivity.cpp, строка 92 · function

```
uint64 UE::Online::Private::GetLocalUserId(const FGDKContextHandle & GDKContext)
```

AST · строки 92–97

```
94 Объявляет — uint64 Xuid{0};
95 Вызывает XblContextGetXboxUserId(GDKContext, &Xuid)
96 Возвращает Xuid
```

<a id="sym-538936"></a>

## FOnlineAsyncTaskGDKMpaSetActivity::Initialize

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/AsyncTasks/OnlineAsyncTaskGDKMpaSetActivity.cpp, строка 103 · function

```
void FOnlineAsyncTaskGDKMpaSetActivity::Initialize()
```

AST · строки 103–189

```
105 Объявляет — FOnlineSessionMpaGDKPtr SessionInterfaceMpa = Subsystem->GetSessionInterfaceGDK()->GetMpaImpl();
107 Объявляет — XblMultiplayerActivityJoinRestriction JoinRestriction = UE::Online::Private::GetJoinRestriction(OnlineSessionSettings);
108 Объявляет — bool bShouldSetActivityOverride = CVarXboxSetMpaActivityInPrivateSession.GetValueOnAnyThread();
110 Если (JoinRestriction != XblMultiplayerActivityJoinRestriction::InviteOnly || bShouldSetActivityOverride)
112   Объявляет — uint32 MaxPlayers = UE::Online::Private::GetMaxPlayers(OnlineSessionSettings);
114   Ветка препроцессора — #ifdef UE_PLAYFAB_MATCHMAKING
115     Если (ConnectionString.empty())
117       Записывает в ConnectionString значение "PLACEHOLDER"
121   Объявляет — FMpaActivity MpaActivity;
122   Записывает в MpaActivity.ConnectionString значение ConnectionString
123   Записывает в MpaActivity.GroupId значение GroupId
124   Записывает в MpaActivity.CurrentPlayers значение CurrentPlayers
125   Записывает в MpaActivity.MaxPlayers значение MaxPlayers
126   Записывает в MpaActivity.JoinRestriction значение JoinRestriction
127   Записывает в MpaActivity.AllowCrossPlatformJoin значение AllowCrossPlatformJoin
129   Если (const FMpaActivity* ExistingMpaActivity = SessionInterfaceMpa->GetMpaActivity(UserIdGDK))
131     Если (MpaActivity == *ExistingMpaActivity)
133       Записывает в bWasSuccessful значение true
134       Записывает в bIsComplete значение true
135       Завершает вызов без значения
139   Объявляет — XblMultiplayerActivityInfo ActivityInfo;
141   Записывает в ActivityInfo.connectionString значение ConnectionString.c_str()
142   Записывает в ActivityInfo.groupId значение GroupId.c_str()
143   Записывает в ActivityInfo.currentPlayers значение CurrentPlayers
144   Записывает в ActivityInfo.maxPlayers значение MaxPlayers
145   Записывает в ActivityInfo.joinRestriction значение JoinRestriction
147   Объявляет — HRESULT Result = XblMultiplayerActivitySetActivityAsync( GDKContext, &ActivityInfo, AllowCrossPlatformJoin, *AsyncBlock);
153   Если (Result == S_OK)
155     Вызывает SessionInterfaceMpa->SetMpaActivity(UserIdGDK, MpaActivity)
156     Записывает в bSetLocalActivty значение true
158   Иначе
160     Вызывает UE_LOG_ONLINE(Error, TEXT("Error setting MPA activity when start, error: (0x%0.8X)."), Result)
162     Записывает в bWasSuccessful значение false
163     Записывает в bIsComplete значение true
166 Иначе
168   Если (SessionInterfaceMpa->GetMpaActivity(UserIdGDK))
170     Объявляет — HRESULT Result = XblMultiplayerActivityDeleteActivityAsync(GDKContext, *AsyncBlock);
172     Если (Result == S_OK)
174       Вызывает SessionInterfaceMpa->ClearMpaActivity(UserIdGDK)
176     Иначе
178       Вызывает UE_LOG_ONLINE(Error, TEXT("Error unsetting MPA activity when start, error: (0x%0.8X)."), Result)
179       Записывает в bWasSuccessful значение false
180       Записывает в bIsComplete значение true
183   Иначе
185     Записывает в bWasSuccessful значение true
186     Записывает в bIsComplete значение true
```

<a id="sym-538937"></a>

## FOnlineAsyncTaskGDKMpaSetActivity::ProcessResults

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/AsyncTasks/OnlineAsyncTaskGDKMpaSetActivity.cpp, строка 191 · function

```
void FOnlineAsyncTaskGDKMpaSetActivity::ProcessResults()
```

AST · строки 191–215

```
193 Объявляет — HRESULT Result = XAsyncGetStatus(*AsyncBlock, false);
194 Если (FAILED(Result))
196   Вызывает UE_LOG_ONLINE(Error, TEXT("Error setting MPA activity, error: (0x%0.8X)."), Result)
197   Записывает в bWasSuccessful значение false
199 Иначе
201   Записывает в bWasSuccessful значение true
204 Вызывает UE_LOG_ONLINE(Verbose, TEXT("Setting MPA activity %s for user %lld, groupId: %s, currentPLayers: %d, maxPlayers: %d, joinRestriction: %s, allowCrossPlatformJoin: %s, connectionString: %s"), bWasSuccessful ? TEXT("succeed") : TEXT("failed"), UE::Online::Private::GetLocalUserId(GDKContext), UTF8_TO_TCHAR(GroupId.c_str()), CurrentPlayers, UE::Online::Private::GetMaxPlayers(OnlineSessionSettings), *UE::Online::Private::GetJoinRestrictionAsString(OnlineSessionSettings), *LexToString(AllowCrossPlatformJoin), UTF8_TO_TCHAR(ConnectionString.c_str()))
214 Записывает в bIsComplete значение true
```

<a id="sym-538938"></a>

## FOnlineAsyncTaskGDKMpaSetActivity::TriggerDelegates

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/AsyncTasks/OnlineAsyncTaskGDKMpaSetActivity.cpp, строка 217 · function

```
void FOnlineAsyncTaskGDKMpaSetActivity::TriggerDelegates()
```

AST · строки 217–221

```
219 Вызывает QUICK_SCOPE_CYCLE_COUNTER(STAT_FOnlineAsyncTaskGDKMpaSetActivity_TriggerDelegates)
220 Вызывает TaskCompletionDelegate.ExecuteIfBound(bWasSuccessful, SessionName)
```

<a id="sym-538939"></a>

## FOnlineAsyncTaskGDKMpaSetActivity::Finalize

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/AsyncTasks/OnlineAsyncTaskGDKMpaSetActivity.cpp, строка 223 · function

```
void FOnlineAsyncTaskGDKMpaSetActivity::Finalize()
```

AST · строки 223–242

```
226 Если (!bWasSuccessful)
228   Объявляет — FOnlineSessionMpaGDKPtr SessionInterfaceMpa = Subsystem->GetSessionInterfaceGDK()->GetMpaImpl();
229   Вызывает check(SessionInterfaceMpa)
231   Объявляет — FName LambdaSessionName = SessionName;
232   Если (bSetLocalActivty)
234     Вызывает SessionInterfaceMpa->ClearMpaActivity(UserIdGDK)
237   Вызывает Subsystem->ExecuteNextTick([LambdaSessionName, SessionInterfaceMpa]() { SessionInterfaceMpa->RemoveNamedSession(LambdaSessionName); })
```

<a id="sym-538940"></a>

## FOnlineAsyncTaskGDKMpaSetActivity::Finalize::__anona37b8d390102

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/AsyncTasks/OnlineAsyncTaskGDKMpaSetActivity.cpp, строка 238 · function

```
FOnlineAsyncTaskGDKMpaSetActivity::Finalize::__anona37b8d390102()
```

Лямбда AST · строки 238–240

```
237 Захват лямбды — [LambdaSessionName, SessionInterfaceMpa]
239 Вызывает SessionInterfaceMpa->RemoveNamedSession(LambdaSessionName)
```

<a id="sym-538941"></a>

## FOnlineAsyncTaskGDKMpaSetActivity::DECLARE_DELEGATE_TwoParams

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/AsyncTasks/OnlineAsyncTaskGDKMpaSetActivity.h, строка 15 · prototype

```
FOnlineAsyncTaskGDKMpaSetActivity::DECLARE_DELEGATE_TwoParams(FOnComplete,bool,FName)
```

Явное объявление · строки 15–15

```
Объявляет одноадресный делегат. Аргументы объявления — (FOnComplete,bool,FName). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:57  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void(Param1Type, Param2Type))
```

<a id="sym-538942"></a>

## FOnlineAsyncTaskGDKMpaSetActivity::FOnlineAsyncTaskGDKMpaSetActivity

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/AsyncTasks/OnlineAsyncTaskGDKMpaSetActivity.h, строка 17 · prototype

```
FOnlineAsyncTaskGDKMpaSetActivity::FOnlineAsyncTaskGDKMpaSetActivity(FOnlineSubsystemGDK * InGDKInterface,FGDKContextHandle InGDKContext,const FUniqueNetIdGDKRef & InUserIdGDK,const FName & InSessionName,const FString & InConnectionString,const FString & InGroupId,uint32 InCurrentPlayers,bool InAllowCrossPlatformJoin,const FOnlineSessionSettings & InOnlineSessionSettings,FOnComplete InTaskCompletionDelegate)
```

Реализация для этой записи пока не установлена.

<a id="sym-538943"></a>

## FOnlineAsyncTaskGDKMpaSetActivity::ToString

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/AsyncTasks/OnlineAsyncTaskGDKMpaSetActivity.h, строка 30 · function

```
FString FOnlineAsyncTaskGDKMpaSetActivity::ToString() const
```

Возвращает результат TEXT с аргументами "FOnlineAsyncTaskGDKMpaSetActivity". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 30–30

```
30 Возвращает TEXT("FOnlineAsyncTaskGDKMpaSetActivity")
```

<a id="sym-538944"></a>

## FOnlineAsyncTaskGDKMpaSetActivity::Initialize

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/AsyncTasks/OnlineAsyncTaskGDKMpaSetActivity.h, строка 32 · prototype

```
void FOnlineAsyncTaskGDKMpaSetActivity::Initialize()
```

[Разбор связанной реализации](symbols-0539.md#sym-538936)

<a id="sym-538945"></a>

## FOnlineAsyncTaskGDKMpaSetActivity::ProcessResults

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/AsyncTasks/OnlineAsyncTaskGDKMpaSetActivity.h, строка 33 · prototype

```
void FOnlineAsyncTaskGDKMpaSetActivity::ProcessResults()
```

[Разбор связанной реализации](symbols-0539.md#sym-538937)

<a id="sym-538946"></a>

## FOnlineAsyncTaskGDKMpaSetActivity::TriggerDelegates

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/AsyncTasks/OnlineAsyncTaskGDKMpaSetActivity.h, строка 34 · prototype

```
void FOnlineAsyncTaskGDKMpaSetActivity::TriggerDelegates()
```

[Разбор связанной реализации](symbols-0539.md#sym-538938)

<a id="sym-538947"></a>

## FOnlineAsyncTaskGDKMpaSetActivity::Finalize

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/AsyncTasks/OnlineAsyncTaskGDKMpaSetActivity.h, строка 35 · prototype

```
void FOnlineAsyncTaskGDKMpaSetActivity::Finalize()
```

[Разбор связанной реализации](symbols-0539.md#sym-538939)

<a id="sym-538948"></a>

## FOnlineAsyncTaskGDKMpaUpdateRecentPlayers::FOnlineAsyncTaskGDKMpaUpdateRecentPlayers

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/AsyncTasks/OnlineAsyncTaskGDKMpaUpdateRecentPlayers.cpp, строка 10 · function

```
THIRD_PARTY_INCLUDES_START THIRD_PARTY_INCLUDES_END FOnlineAsyncTaskGDKMpaUpdateRecentPlayers::FOnlineAsyncTaskGDKMpaUpdateRecentPlayers(FOnlineSubsystemGDK * InGDKInterface,FGDKContextHandle InGDKContext,const TArray<FReportPlayedWithUser> & InRecentPlayers,FOnlineAsyncTaskGDKMpaUpdateRecentPlayers::FOnComplete InTaskCompletionDelegate)
```

AST · строки 10–21

```
16 Инициализирует — : FOnlineAsyncTaskGDK(InGDKInterface, TEXT("FOnlineAsyncTaskGDKMpaUpdateRecentPlayers")) , GDKContext(InGDKContext) , RecentPlayers(InRecentPlayers) , TaskCompletionDelegate(InTaskCompletionDelegate)
20 Пустое тело функции.
```

<a id="sym-538949"></a>

## UE::Online::Private::ToXblEncounterType

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/AsyncTasks/OnlineAsyncTaskGDKMpaUpdateRecentPlayers.cpp, строка 29 · function

```
XblMultiplayerActivityEncounterType UE::Online::Private::ToXblEncounterType(ERecentPlayerEncounterType EncounterType)
```

AST · строки 29–38

```
31 Выбор ветви — switch (EncounterType)
33   Ветка ERecentPlayerEncounterType::Teammate
33     Возвращает XblMultiplayerActivityEncounterType::Teammate
34   Ветка ERecentPlayerEncounterType::Opponent
34     Возвращает XblMultiplayerActivityEncounterType::Opponent
35   Ветка ERecentPlayerEncounterType::Default
35     Возвращает XblMultiplayerActivityEncounterType::Default
36   Ветка default
36     Возвращает XblMultiplayerActivityEncounterType::Default
```

<a id="sym-538950"></a>

## FOnlineAsyncTaskGDKMpaUpdateRecentPlayers::Initialize

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/AsyncTasks/OnlineAsyncTaskGDKMpaUpdateRecentPlayers.cpp, строка 43 · function

```
void FOnlineAsyncTaskGDKMpaUpdateRecentPlayers::Initialize()
```

AST · строки 43–86

```
45 Если (RecentPlayers.IsEmpty())
47   Вызывает UE_LOG_ONLINE(Error, TEXT("Error updating MPA recent players, RecentPlayers can't be empty."))
48   Записывает в bWasSuccessful значение false
49   Записывает в bIsComplete значение true
50   Завершает вызов без значения
53 Объявляет — TArray<XblMultiplayerActivityRecentPlayerUpdate> RecentPlayerUpdates;
54 Вызывает RecentPlayerUpdates.Reserve(RecentPlayers.Num())
55 Перебор — for (const FReportPlayedWithUser& RecentPlayer : RecentPlayers)
57   Объявляет — XblMultiplayerActivityRecentPlayerUpdate RecentPlayerUpdate{};
58   Объявляет — FUniqueNetIdGDKRef GDKPlayer = FUniqueNetIdGDK::Cast(*RecentPlayer.UserId);
59   Если (GDKPlayer->IsValid())
61     Записывает в RecentPlayerUpdate.xuid значение GDKPlayer->ToUint64()
62     Записывает в RecentPlayerUpdate.encounterType значение UE::Online::Private::ToXblEncounterType(RecentPlayer.EncounterType)
63     Вызывает RecentPlayerUpdates.Add(RecentPlayerUpdate)
67 Если (RecentPlayerUpdates.IsEmpty())
69   Записывает в bWasSuccessful значение true
70   Записывает в bIsComplete значение true
71   Завершает вызов без значения
74 Объявляет — HRESULT Result = XblMultiplayerActivityUpdateRecentPlayers( GDKContext, RecentPlayerUpdates.GetData(), RecentPlayerUpdates.Num());
79 Если (Result != S_OK)
81   Вызывает UE_LOG_ONLINE(Error, TEXT("Error updating MPA recent players when start, error: (0x%0.8X)."), Result)
84 Записывает в bWasSuccessful значение (Result == S_OK)
85 Записывает в bIsComplete значение true
```

<a id="sym-538951"></a>

## FOnlineAsyncTaskGDKMpaUpdateRecentPlayers::TriggerDelegates

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/AsyncTasks/OnlineAsyncTaskGDKMpaUpdateRecentPlayers.cpp, строка 88 · function

```
void FOnlineAsyncTaskGDKMpaUpdateRecentPlayers::TriggerDelegates()
```

AST · строки 88–92

```
90 Вызывает QUICK_SCOPE_CYCLE_COUNTER(STAT_FOnlineAsyncTaskGDKMpaUpdateRecentPlayers_TriggerDelegates)
91 Вызывает TaskCompletionDelegate.ExecuteIfBound(bWasSuccessful)
```

<a id="sym-538952"></a>

## FOnlineAsyncTaskGDKMpaUpdateRecentPlayers::DECLARE_DELEGATE_OneParam

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/AsyncTasks/OnlineAsyncTaskGDKMpaUpdateRecentPlayers.h, строка 15 · prototype

```
FOnlineAsyncTaskGDKMpaUpdateRecentPlayers::DECLARE_DELEGATE_OneParam(FOnComplete,bool)
```

Явное объявление · строки 15–15

```
Объявляет одноадресный делегат. Аргументы объявления — (FOnComplete,bool). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:48  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-538953"></a>

## FOnlineAsyncTaskGDKMpaUpdateRecentPlayers::FOnlineAsyncTaskGDKMpaUpdateRecentPlayers

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/AsyncTasks/OnlineAsyncTaskGDKMpaUpdateRecentPlayers.h, строка 17 · prototype

```
FOnlineAsyncTaskGDKMpaUpdateRecentPlayers::FOnlineAsyncTaskGDKMpaUpdateRecentPlayers(FOnlineSubsystemGDK * InGDKInterface,FGDKContextHandle InGDKContext,const TArray<FReportPlayedWithUser> & InRecentPlayers,FOnComplete InDelegate)
```

Реализация для этой записи пока не установлена.

<a id="sym-538954"></a>

## FOnlineAsyncTaskGDKMpaUpdateRecentPlayers::ToString

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/AsyncTasks/OnlineAsyncTaskGDKMpaUpdateRecentPlayers.h, строка 24 · function

```
FString FOnlineAsyncTaskGDKMpaUpdateRecentPlayers::ToString() const
```

Возвращает результат TEXT с аргументами "FOnlineAsyncTaskGDKMpaUpdateRecentPlayers". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 24–24

```
24 Возвращает TEXT("FOnlineAsyncTaskGDKMpaUpdateRecentPlayers")
```

<a id="sym-538955"></a>

## FOnlineAsyncTaskGDKMpaUpdateRecentPlayers::Initialize

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/AsyncTasks/OnlineAsyncTaskGDKMpaUpdateRecentPlayers.h, строка 26 · prototype

```
void FOnlineAsyncTaskGDKMpaUpdateRecentPlayers::Initialize()
```

[Разбор связанной реализации](symbols-0539.md#sym-538950)

<a id="sym-538956"></a>

## FOnlineAsyncTaskGDKMpaUpdateRecentPlayers::TriggerDelegates

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/AsyncTasks/OnlineAsyncTaskGDKMpaUpdateRecentPlayers.h, строка 27 · prototype

```
void FOnlineAsyncTaskGDKMpaUpdateRecentPlayers::TriggerDelegates()
```

[Разбор связанной реализации](symbols-0539.md#sym-538951)

<a id="sym-538957"></a>

## FOnlineAsyncTaskGDKPurchaseOfferBase::FOnlineAsyncTaskGDKPurchaseOfferBase

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/AsyncTasks/OnlineAsyncTaskGDKPurchaseOffer.cpp, строка 10 · function

```
FOnlineAsyncTaskGDKPurchaseOfferBase::FOnlineAsyncTaskGDKPurchaseOfferBase(FOnlineSubsystemGDK * const InGDKInterface,const FString & InStoreId,FGDKUserHandle InGDKUser,FGDKContextHandle InGDKContext,const FUniqueNetIdGDKRef & InNetIdGDK,const FString & InSubClassName)
```

AST · строки 10–18

```
11 Инициализирует — : FOnlineAsyncTaskGDK(InGDKInterface, InSubClassName) , StoreId(InStoreId) , NetIdGDK(InNetIdGDK) , GDKContext(InGDKContext) , GDKUser(InGDKUser)
17 Вызывает check(!StoreId.IsEmpty())
```

<a id="sym-538958"></a>

## FOnlineAsyncTaskGDKPurchaseOfferBase::Tick

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/AsyncTasks/OnlineAsyncTaskGDKPurchaseOffer.cpp, строка 20 · function

```
void FOnlineAsyncTaskGDKPurchaseOfferBase::Tick()
```

AST · строки 20–48

```
22 Если (bTaskStarted)
24   Завершает вызов без значения
26 Записывает в bTaskStarted значение true
28 Объявляет — XStoreContextHandle GDKStoreContext = Subsystem->GetStoreGDK()->GetStoreContextHandle(GDKUser);
30 Если (!GDKStoreContext)
32   Записывает в ErrorResult значение OnlinePurchaseGDK::Errors::PurchaseCanceled()
33   Записывает в bWasSuccessful значение false
34   Записывает в bIsComplete значение true
35   Завершает вызов без значения
38 Объявляет — HRESULT Result = XStoreShowPurchaseUIAsync(GDKStoreContext, TCHAR_TO_UTF8(*StoreId), nullptr, nullptr, *AsyncBlock);
40 Если (Result != S_OK)
42   Вызывает UE_LOG_ONLINE(Warning, TEXT("Error starting GDK purchase, StoreId: %s error: (0x%0.8X)."), *StoreId, Result)
43   Записывает в ErrorResult значение OnlinePurchaseGDK::Errors::PurchaseFailureStart(Result)
45   Записывает в bWasSuccessful значение false
46   Записывает в bIsComplete значение true
```

<a id="sym-538959"></a>

## FOnlineAsyncTaskGDKPurchaseOfferBase::ProcessResults

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/AsyncTasks/OnlineAsyncTaskGDKPurchaseOffer.cpp, строка 50 · function

```
void FOnlineAsyncTaskGDKPurchaseOfferBase::ProcessResults()
```

AST · строки 50–67

```
52 Объявляет — HRESULT Result = XStoreShowPurchaseUIResult(*AsyncBlock);
54 Если (Result == S_OK)
56   Записывает в ErrorResult.bSucceeded значение true
57   Записывает в bWasSuccessful значение true
58   Записывает в bIsComplete значение true
60 Иначе
62   Записывает в ErrorResult значение Result == E_ABORT ? OnlinePurchaseGDK::Errors::PurchaseCanceled() : OnlinePurchaseGDK::Errors::PurchaseFailure(Result)
63   Вызывает UE_LOG_ONLINE(Warning, TEXT("FOnlinePurchaseGDK::Checkout failed with code 0x%0.8X."), Result)
64   Записывает в bWasSuccessful значение false
65   Записывает в bIsComplete значение true
```

<a id="sym-538960"></a>

## FOnlineAsyncTaskGDKPurchaseOfferBase::ToString

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/AsyncTasks/OnlineAsyncTaskGDKPurchaseOffer.cpp, строка 69 · function

```
FString FOnlineAsyncTaskGDKPurchaseOfferBase::ToString() const
```

AST · строки 69–72

```
71 Возвращает FString::Printf(TEXT("Shouldn't have hit here! FOnlineAsyncTaskGDKPurchaseOfferBase: %s"), *ErrorResult.ToLogString())
```

<a id="sym-538961"></a>

## FOnlineAsyncTaskGDKPurchaseOffer::FOnlineAsyncTaskGDKPurchaseOffer

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/AsyncTasks/OnlineAsyncTaskGDKPurchaseOffer.cpp, строка 74 · function

```
FOnlineAsyncTaskGDKPurchaseOffer::FOnlineAsyncTaskGDKPurchaseOffer(FOnlineSubsystemGDK * const InGDKInterface,const FString & InStoreId,FGDKUserHandle InGDKUser,FGDKContextHandle InGDKContext,const FUniqueNetIdGDKRef & InNetIdGDK,const FOnPurchaseCheckoutComplete & InDelegate)
```

AST · строки 74–78

```
75 Инициализирует — : FOnlineAsyncTaskGDKPurchaseOfferBase(InGDKInterface, InStoreId, InGDKUser, InGDKContext, InNetIdGDK, TEXT("FOnlineAsyncTaskGDKPurchaseOffer")) , Delegate(InDelegate)
77 Пустое тело функции.
```

<a id="sym-538962"></a>

## FOnlineAsyncTaskGDKPurchaseOffer::ToString

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/AsyncTasks/OnlineAsyncTaskGDKPurchaseOffer.cpp, строка 80 · function

```
FString FOnlineAsyncTaskGDKPurchaseOffer::ToString() const
```

AST · строки 80–83

```
82 Возвращает FString::Printf(TEXT("FOnlineAsyncTaskGDKPurchaseOffer: %s"), *ErrorResult.ToLogString())
```

<a id="sym-538963"></a>

## FOnlineAsyncTaskGDKPurchaseOffer::Finalize

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/AsyncTasks/OnlineAsyncTaskGDKPurchaseOffer.cpp, строка 85 · function

```
void FOnlineAsyncTaskGDKPurchaseOffer::Finalize()
```

AST · строки 85–98

```
87 Объявляет — FOnlinePurchaseGDKPtr PurchaseInt = Subsystem->GetPurchaseGDK();
88 Если (PurchaseInt.IsValid())
90   Записывает в PurchaseInt->bIsCurrentlyInCheckout значение false
94 Если (ErrorResult.bSucceeded)
96   Вызывает Subsystem->CreateAndDispatchAsyncTaskParallel<FOnlineAsyncTaskGDKQueryReceipts>(Subsystem, NetIdGDK, GDKContext, Delegate)
```

<a id="sym-538964"></a>

## FOnlineAsyncTaskGDKPurchaseOffer::TriggerDelegates

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/AsyncTasks/OnlineAsyncTaskGDKPurchaseOffer.cpp, строка 100 · function

```
void FOnlineAsyncTaskGDKPurchaseOffer::TriggerDelegates()
```

AST · строки 100–108

```
103 Если (!ErrorResult.bSucceeded)
105   Вызывает QUICK_SCOPE_CYCLE_COUNTER(STAT_FOnlineAsyncTaskGDKPurchaseOffer_TriggerDelegates)
106   Вызывает Delegate.ExecuteIfBound(ErrorResult, MakeShared<FPurchaseReceipt>())
```

<a id="sym-538965"></a>

## FOnlineAsyncTaskGDKPurchaseOfferNoEntitlements::FOnlineAsyncTaskGDKPurchaseOfferNoEntitlements

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/AsyncTasks/OnlineAsyncTaskGDKPurchaseOffer.cpp, строка 110 · function

```
FOnlineAsyncTaskGDKPurchaseOfferNoEntitlements::FOnlineAsyncTaskGDKPurchaseOfferNoEntitlements(FOnlineSubsystemGDK * const InGDKInterface,const FString & InStoreId,FGDKUserHandle InGDKUser,FGDKContextHandle InGDKContext,const FUniqueNetIdGDKRef & InNetIdGDK,const FOnPurchaseReceiptlessCheckoutComplete & InDelegate)
```

AST · строки 110–114

```
111 Инициализирует — : FOnlineAsyncTaskGDKPurchaseOfferBase(InGDKInterface, InStoreId, InGDKUser, InGDKContext, InNetIdGDK, TEXT("FOnlineAsyncTaskGDKPurchaseOfferNoEntitlements")) , Delegate(InDelegate)
113 Пустое тело функции.
```

<a id="sym-538966"></a>

## FOnlineAsyncTaskGDKPurchaseOfferNoEntitlements::ToString

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/AsyncTasks/OnlineAsyncTaskGDKPurchaseOffer.cpp, строка 116 · function

```
FString FOnlineAsyncTaskGDKPurchaseOfferNoEntitlements::ToString() const
```

AST · строки 116–119

```
118 Возвращает FString::Printf(TEXT("FOnlineAsyncTaskGDKPurchaseOfferNoEntitlements: %s"), *ErrorResult.ToLogString())
```

<a id="sym-538967"></a>

## FOnlineAsyncTaskGDKPurchaseOfferNoEntitlements::Finalize

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/AsyncTasks/OnlineAsyncTaskGDKPurchaseOffer.cpp, строка 121 · function

```
void FOnlineAsyncTaskGDKPurchaseOfferNoEntitlements::Finalize()
```

AST · строки 121–128

```
123 Объявляет — FOnlinePurchaseGDKPtr PurchaseInt = Subsystem->GetPurchaseGDK();
124 Если (PurchaseInt.IsValid())
126   Записывает в PurchaseInt->bIsCurrentlyInCheckout значение false
```

<a id="sym-538968"></a>

## FOnlineAsyncTaskGDKPurchaseOfferNoEntitlements::TriggerDelegates

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/AsyncTasks/OnlineAsyncTaskGDKPurchaseOffer.cpp, строка 130 · function

```
void FOnlineAsyncTaskGDKPurchaseOfferNoEntitlements::TriggerDelegates()
```

AST · строки 130–134

```
132 Вызывает QUICK_SCOPE_CYCLE_COUNTER(STAT_FOnlineAsyncTaskGDKPurchaseOffer_TriggerDelegates)
133 Вызывает Delegate.ExecuteIfBound(ErrorResult)
```

<a id="sym-538969"></a>

## FOnlineAsyncTaskGDKPurchaseOfferBase::FOnlineAsyncTaskGDKPurchaseOfferBase

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/AsyncTasks/OnlineAsyncTaskGDKPurchaseOffer.h, строка 17 · prototype

```
FOnlineAsyncTaskGDKPurchaseOfferBase::FOnlineAsyncTaskGDKPurchaseOfferBase(FOnlineSubsystemGDK * const InLiveInterface,const FString & InStoreId,FGDKUserHandle InGDKUser,FGDKContextHandle InGDKContext,const FUniqueNetIdGDKRef & InNetIdLive,const FString & SubClassName)
```

[Разбор связанной реализации](symbols-0539.md#sym-538957)

<a id="sym-538970"></a>

## FOnlineAsyncTaskGDKPurchaseOfferBase::~FOnlineAsyncTaskGDKPurchaseOfferBase

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/AsyncTasks/OnlineAsyncTaskGDKPurchaseOffer.h, строка 18 · prototype

```
FOnlineAsyncTaskGDKPurchaseOfferBase::~FOnlineAsyncTaskGDKPurchaseOfferBase()
```

Явное объявление · строки 18–18

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-538971"></a>

## FOnlineAsyncTaskGDKPurchaseOfferBase::ProcessResults

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/AsyncTasks/OnlineAsyncTaskGDKPurchaseOffer.h, строка 20 · prototype

```
void FOnlineAsyncTaskGDKPurchaseOfferBase::ProcessResults()
```

[Разбор связанной реализации](symbols-0539.md#sym-538959)

<a id="sym-538972"></a>

## FOnlineAsyncTaskGDKPurchaseOfferBase::ToString

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/AsyncTasks/OnlineAsyncTaskGDKPurchaseOffer.h, строка 23 · prototype

```
FString FOnlineAsyncTaskGDKPurchaseOfferBase::ToString() const
```

[Разбор связанной реализации](symbols-0539.md#sym-538960)

Комментарий исходника

```
FOnlineAsyncItem Interface
```

<a id="sym-538973"></a>

## FOnlineAsyncTaskGDKPurchaseOfferBase::Tick

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/AsyncTasks/OnlineAsyncTaskGDKPurchaseOffer.h, строка 26 · prototype

```
void FOnlineAsyncTaskGDKPurchaseOfferBase::Tick()
```

[Разбор связанной реализации](symbols-0539.md#sym-538958)

Комментарий исходника

```
FOnlineAsyncTask Interface
```

<a id="sym-538974"></a>

## FOnlineAsyncTaskGDKPurchaseOffer::FOnlineAsyncTaskGDKPurchaseOffer

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/AsyncTasks/OnlineAsyncTaskGDKPurchaseOffer.h, строка 45 · prototype

```
FOnlineAsyncTaskGDKPurchaseOffer::FOnlineAsyncTaskGDKPurchaseOffer(FOnlineSubsystemGDK * const InLiveInterface,const FString & InStoreId,FGDKUserHandle InGDKUser,FGDKContextHandle InGDKContext,const FUniqueNetIdGDKRef & InNetIdLive,const FOnPurchaseCheckoutComplete & InDelegate)
```

[Разбор связанной реализации](symbols-0539.md#sym-538961)

<a id="sym-538975"></a>

## FOnlineAsyncTaskGDKPurchaseOffer::~FOnlineAsyncTaskGDKPurchaseOffer

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/AsyncTasks/OnlineAsyncTaskGDKPurchaseOffer.h, строка 46 · prototype

```
FOnlineAsyncTaskGDKPurchaseOffer::~FOnlineAsyncTaskGDKPurchaseOffer()
```

Явное объявление · строки 46–46

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-538976"></a>

## FOnlineAsyncTaskGDKPurchaseOffer::ToString

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/AsyncTasks/OnlineAsyncTaskGDKPurchaseOffer.h, строка 49 · prototype

```
FString FOnlineAsyncTaskGDKPurchaseOffer::ToString() const
```

[Разбор связанной реализации](symbols-0539.md#sym-538962)

Комментарий исходника

```
FOnlineAsyncItem Interface
```

<a id="sym-538977"></a>

## FOnlineAsyncTaskGDKPurchaseOffer::Finalize

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/AsyncTasks/OnlineAsyncTaskGDKPurchaseOffer.h, строка 52 · prototype

```
void FOnlineAsyncTaskGDKPurchaseOffer::Finalize()
```

[Разбор связанной реализации](symbols-0539.md#sym-538963)

Комментарий исходника

```
Move results and trigger delegates in Game Thread
```

<a id="sym-538978"></a>

## FOnlineAsyncTaskGDKPurchaseOffer::TriggerDelegates

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/AsyncTasks/OnlineAsyncTaskGDKPurchaseOffer.h, строка 53 · prototype

```
void FOnlineAsyncTaskGDKPurchaseOffer::TriggerDelegates()
```

[Разбор связанной реализации](symbols-0539.md#sym-538964)

<a id="sym-538979"></a>

## FOnlineAsyncTaskGDKPurchaseOfferNoEntitlements::FOnlineAsyncTaskGDKPurchaseOfferNoEntitlements

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/AsyncTasks/OnlineAsyncTaskGDKPurchaseOffer.h, строка 66 · prototype

```
FOnlineAsyncTaskGDKPurchaseOfferNoEntitlements::FOnlineAsyncTaskGDKPurchaseOfferNoEntitlements(FOnlineSubsystemGDK * const InLiveInterface,const FString & InStoreId,FGDKUserHandle InGDKUser,FGDKContextHandle InGDKContext,const FUniqueNetIdGDKRef & InNetIdLive,const FOnPurchaseReceiptlessCheckoutComplete & InDelegate)
```

[Разбор связанной реализации](symbols-0539.md#sym-538965)

<a id="sym-538980"></a>

## FOnlineAsyncTaskGDKPurchaseOfferNoEntitlements::~FOnlineAsyncTaskGDKPurchaseOfferNoEntitlements

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/AsyncTasks/OnlineAsyncTaskGDKPurchaseOffer.h, строка 67 · prototype

```
FOnlineAsyncTaskGDKPurchaseOfferNoEntitlements::~FOnlineAsyncTaskGDKPurchaseOfferNoEntitlements()
```

Явное объявление · строки 67–67

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-538981"></a>

## FOnlineAsyncTaskGDKPurchaseOfferNoEntitlements::ToString

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/AsyncTasks/OnlineAsyncTaskGDKPurchaseOffer.h, строка 70 · prototype

```
FString FOnlineAsyncTaskGDKPurchaseOfferNoEntitlements::ToString() const
```

[Разбор связанной реализации](symbols-0539.md#sym-538966)

Комментарий исходника

```
FOnlineAsyncItem Interface
```

<a id="sym-538982"></a>

## FOnlineAsyncTaskGDKPurchaseOfferNoEntitlements::Finalize

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/AsyncTasks/OnlineAsyncTaskGDKPurchaseOffer.h, строка 73 · prototype

```
void FOnlineAsyncTaskGDKPurchaseOfferNoEntitlements::Finalize()
```

[Разбор связанной реализации](symbols-0539.md#sym-538967)

Комментарий исходника

```
Move results and trigger delegates in Game Thread
```

<a id="sym-538983"></a>

## FOnlineAsyncTaskGDKPurchaseOfferNoEntitlements::TriggerDelegates

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/AsyncTasks/OnlineAsyncTaskGDKPurchaseOffer.h, строка 74 · prototype

```
void FOnlineAsyncTaskGDKPurchaseOfferNoEntitlements::TriggerDelegates()
```

[Разбор связанной реализации](symbols-0539.md#sym-538968)

<a id="sym-538984"></a>

## FOnlineAsyncTaskGDKQueryAchievements::FOnlineAsyncTaskGDKQueryAchievements

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/AsyncTasks/OnlineAsyncTaskGDKQueryAchievements.cpp, строка 14 · function

```
THIRD_PARTY_INCLUDES_START THIRD_PARTY_INCLUDES_END FOnlineAsyncTaskGDKQueryAchievements::FOnlineAsyncTaskGDKQueryAchievements(FOnlineSubsystemGDK * InGDKInterface,FGDKContextHandle InGDKContext,const FUniqueNetIdGDKRef & InUserIdGDK,const FOnQueryGDKAchievementCompleteDelegate & InTaskCompletionDelegate)
```

AST · строки 14–24

```
19 Инициализирует — : FOnlineAsyncTaskGDK(InGDKInterface, TEXT("FOnlineAsyncTaskGDKQueryAchievements")) , UserIdGDK(InUserIdGDK) , GDKContext(InGDKContext) , TaskCompletionDelegate(InTaskCompletionDelegate)
23 Пустое тело функции.
```

<a id="sym-538985"></a>

## FOnlineAsyncTaskGDKQueryAchievements::Initialize

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/AsyncTasks/OnlineAsyncTaskGDKQueryAchievements.cpp, строка 26 · function

```
void FOnlineAsyncTaskGDKQueryAchievements::Initialize()
```

AST · строки 26–46

```
28 Объявляет — HRESULT Result = XblAchievementsGetAchievementsForTitleIdAsync( GDKContext, UserIdGDK->ToUint64(), // GDK user Id Subsystem->TitleId, // Title Id to get achievement data for XblAchievementType::All, // AchievementType filter: All mean to get Persistent and Challenge achievements false, // All possible achievements including accurate unlocked data XblAchievementOrderBy::TitleId, // AchievementOrderBy filter: Default means no particular order 0, // The number of achievement items to skip 0, // The maximum number of achievement items to return in the response *AsyncBlock);
39 Если (Result != S_OK)
41   Вызывает UE_LOG_ONLINE(Error, TEXT("Error getting achievements, error: (0x%0.8X)."), Result)
43   Записывает в bWasSuccessful значение false
44   Записывает в bIsComplete значение true
```

<a id="sym-538986"></a>

## FOnlineAsyncTaskGDKQueryAchievements::ProcessResults

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/AsyncTasks/OnlineAsyncTaskGDKQueryAchievements.cpp, строка 48 · function

```
void FOnlineAsyncTaskGDKQueryAchievements::ProcessResults()
```

AST · строки 48–62

```
50 Объявляет — XblAchievementsResultHandle ResultHandle = nullptr;
51 Объявляет — HRESULT Result = XblAchievementsGetAchievementsForTitleIdResult(*AsyncBlock, &ResultHandle);
52 Если (Result == S_OK)
54   Вызывает ProcessResultInternal(ResultHandle)
56 Иначе
58   Вызывает UE_LOG_ONLINE(Error, TEXT("Error getting achievement results, error: (0x%0.8X)."), Result)
59   Записывает в bWasSuccessful значение false
60   Записывает в bIsComplete значение true
```

<a id="sym-538987"></a>

## FOnlineAsyncTaskGDKQueryAchievements::ProcessNextResult

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/AsyncTasks/OnlineAsyncTaskGDKQueryAchievements.cpp, строка 64 · function

```
void FOnlineAsyncTaskGDKQueryAchievements::ProcessNextResult()
```

AST · строки 64–78

```
66 Объявляет — XblAchievementsResultHandle ResultHandle = nullptr;
67 Объявляет — HRESULT Result = XblAchievementsResultGetNextResult(*NextResultAsyncBlock, &ResultHandle);
68 Если (Result == S_OK)
70   Вызывает ProcessResultInternal(ResultHandle)
72 Иначе
74   Вызывает UE_LOG_ONLINE(Error, TEXT("Error getting achievement results, error: (0x%0.8X)."), Result)
75   Записывает в bWasSuccessful значение false
76   Записывает в bIsComplete значение true
```

<a id="sym-538988"></a>

## FOnlineAsyncTaskGDKQueryAchievements::ProcessResultInternal

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/AsyncTasks/OnlineAsyncTaskGDKQueryAchievements.cpp, строка 80 · function

```
void FOnlineAsyncTaskGDKQueryAchievements::ProcessResultInternal(XblAchievementsResultHandle ResultHandle)
```

AST · строки 80–117

```
82 Объявляет — const XblAchievement* AchievementArrayRaw = nullptr;
83 Объявляет — uint64 NumResults = 0;
84 Объявляет — HRESULT Result = XblAchievementsResultGetAchievements(ResultHandle, &AchievementArrayRaw, &NumResults);
85 Если (SUCCEEDED(Result))
87   Цикл — for (uint32 i = 0; i < NumResults; ++i)
89     Объявляет — const XblAchievement& Achievement = AchievementArrayRaw[i];
90     Вызывает AchievementArray.Add(Achievement)
94 Объявляет — bool bHasMoreResults = false;
95 Вызывает XblAchievementsResultHasNext(ResultHandle, &bHasMoreResults)
96 Если (bHasMoreResults)
98   Вызывает RemoveAsyncBlock(NextResultAsyncBlock)
99   Записывает в NextResultAsyncBlock значение CreateAsyncBlock(nullptr, [this](FGDKAsyncBlock*) { ProcessNextResult(); })
104   Записывает в Result значение XblAchievementsResultGetNextAsync(ResultHandle, 0, *NextResultAsyncBlock)
105   Если (Result != S_OK)
107     Вызывает UE_LOG_ONLINE(Error, TEXT("Error getting achievement results, error: (0x%0.8X)."), Result)
108     Записывает в bWasSuccessful значение false
109     Записывает в bIsComplete значение true
112 Иначе
114   Записывает в bWasSuccessful значение true
115   Записывает в bIsComplete значение true
```

<a id="sym-538989"></a>

## FOnlineAsyncTaskGDKQueryAchievements::ProcessResultInternal::__anonc2f9dfd40102

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/AsyncTasks/OnlineAsyncTaskGDKQueryAchievements.cpp, строка 100 · function

```
FOnlineAsyncTaskGDKQueryAchievements::ProcessResultInternal::__anonc2f9dfd40102(FGDKAsyncBlock*)
```

Лямбда AST · строки 100–102

```
99 Захват лямбды — [this]
101 Вызывает ProcessNextResult()
```

<a id="sym-538990"></a>

## FOnlineAsyncTaskGDKQueryAchievements::TriggerDelegates

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/AsyncTasks/OnlineAsyncTaskGDKQueryAchievements.cpp, строка 119 · function

```
void FOnlineAsyncTaskGDKQueryAchievements::TriggerDelegates()
```

AST · строки 119–124

```
122 Вызывает QUICK_SCOPE_CYCLE_COUNTER(STAT_FOnlineAsyncTaskGDKQueryAchievements_TriggerDelegates)
123 Вызывает TaskCompletionDelegate.ExecuteIfBound(*UserIdGDK, bWasSuccessful, AchievementArray)
```

<a id="sym-538991"></a>

## FOnlineAsyncTaskGDKQueryAchievements::FOnlineAsyncTaskGDKQueryAchievements

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/AsyncTasks/OnlineAsyncTaskGDKQueryAchievements.h, строка 18 · prototype

```
FOnlineAsyncTaskGDKQueryAchievements::FOnlineAsyncTaskGDKQueryAchievements(FOnlineSubsystemGDK * InGDKInterface,FGDKContextHandle InGDKContext,const FUniqueNetIdGDKRef & InUserIdGDK,const FOnQueryGDKAchievementCompleteDelegate & InDelegate)
```

Реализация для этой записи пока не установлена.

<a id="sym-538992"></a>

## FOnlineAsyncTaskGDKQueryAchievements::~FOnlineAsyncTaskGDKQueryAchievements

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/AsyncTasks/OnlineAsyncTaskGDKQueryAchievements.h, строка 25 · prototype

```
FOnlineAsyncTaskGDKQueryAchievements::~FOnlineAsyncTaskGDKQueryAchievements()
```

Явное объявление · строки 25–25

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-538993"></a>

## FOnlineAsyncTaskGDKQueryAchievements::ToString

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/AsyncTasks/OnlineAsyncTaskGDKQueryAchievements.h, строка 28 · function

```
FString FOnlineAsyncTaskGDKQueryAchievements::ToString() const
```

Возвращает результат TEXT с аргументами "FOnlineAsyncTaskGDKQueryAchievements". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 28–28

```
28 Возвращает TEXT("FOnlineAsyncTaskGDKQueryAchievements")
```

<a id="sym-538994"></a>

## FOnlineAsyncTaskGDKQueryAchievements::Initialize

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/AsyncTasks/OnlineAsyncTaskGDKQueryAchievements.h, строка 31 · prototype

```
void FOnlineAsyncTaskGDKQueryAchievements::Initialize()
```

[Разбор связанной реализации](symbols-0539.md#sym-538985)

Комментарий исходника

```
Starts in Game Thread
```

<a id="sym-538995"></a>

## FOnlineAsyncTaskGDKQueryAchievements::ProcessResults

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/AsyncTasks/OnlineAsyncTaskGDKQueryAchievements.h, строка 34 · prototype

```
void FOnlineAsyncTaskGDKQueryAchievements::ProcessResults()
```

[Разбор связанной реализации](symbols-0539.md#sym-538986)

Комментарий исходника

```
Processes in Online Thread
```

<a id="sym-538996"></a>

## FOnlineAsyncTaskGDKQueryAchievements::ProcessNextResult

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/AsyncTasks/OnlineAsyncTaskGDKQueryAchievements.h, строка 37 · prototype

```
void FOnlineAsyncTaskGDKQueryAchievements::ProcessNextResult()
```

[Разбор связанной реализации](symbols-0539.md#sym-538987)

Комментарий исходника

```
Processes in Online Thread
```

<a id="sym-538997"></a>

## FOnlineAsyncTaskGDKQueryAchievements::ProcessResultInternal

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/AsyncTasks/OnlineAsyncTaskGDKQueryAchievements.h, строка 40 · prototype

```
void FOnlineAsyncTaskGDKQueryAchievements::ProcessResultInternal(XblAchievementsResultHandle ResultHandle)
```

[Разбор связанной реализации](symbols-0539.md#sym-538988)

Комментарий исходника

```
Processes in Online Thread
```

<a id="sym-538998"></a>

## FOnlineAsyncTaskGDKQueryAchievements::TriggerDelegates

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/AsyncTasks/OnlineAsyncTaskGDKQueryAchievements.h, строка 43 · prototype

```
void FOnlineAsyncTaskGDKQueryAchievements::TriggerDelegates()
```

[Разбор связанной реализации](symbols-0539.md#sym-538990)

Комментарий исходника

```
Trigger delegates in Game Thread
```

<a id="sym-538999"></a>

## FOnlineAsyncTaskGDKQueryActivitiesForUsers::FOnlineAsyncTaskGDKQueryActivitiesForUsers

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/AsyncTasks/OnlineAsyncTaskGDKQueryActivitiesForUsers.cpp, строка 12 · function

```
FOnlineAsyncTaskGDKQueryActivitiesForUsers::FOnlineAsyncTaskGDKQueryActivitiesForUsers(FOnlineSubsystemGDK * const InGDKInterface,FGDKContextHandle InGDKContext,const TArray<uint64> & InXUIDs,const FOnGDKQueryActivitiesForUsersComplete & InCompletionDelegate)
```

AST · строки 12–19

```
13 Инициализирует — : FOnlineAsyncTaskGDK(InGDKInterface, TEXT("FOnlineAsyncTaskGDKQueryActivitiesForUsers")) , XUIDs(InXUIDs) , CompletionDelegate(InCompletionDelegate) , ErrorResponse(false) , GDKContext(InGDKContext)
18 Пустое тело функции.
```

<a id="sym-539000"></a>

## FOnlineAsyncTaskGDKQueryActivitiesForUsers::Initialize

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/AsyncTasks/OnlineAsyncTaskGDKQueryActivitiesForUsers.cpp, строка 21 · function

```
void FOnlineAsyncTaskGDKQueryActivitiesForUsers::Initialize()
```

AST · строки 21–35

```
23 Объявляет — const char* PrimaryServiceConfigId = nullptr;
24 Вызывает XblGetScid(&PrimaryServiceConfigId)
26 Объявляет — HRESULT Result = XblMultiplayerGetActivitiesForUsersAsync(GDKContext, PrimaryServiceConfigId, XUIDs.GetData(), XUIDs.Num(), *AsyncBlock);
28 Если (Result != S_OK)
30   Вызывает UE_LOG_ONLINE(Error, TEXT("Error querying activity session details for users, error: (0x%0.8X)."), Result)
31   Записывает в ErrorResponse значение OnlinePresenceGDK::Errors::HResultError(Result)
32   Записывает в bWasSuccessful значение ErrorResponse.bSucceeded
33   Записывает в bIsComplete значение true
```

