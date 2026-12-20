# Записи 536001–537000

[По модулям](README.md) · [Предыдущий том](symbols-0536.md) · [Следующий том](symbols-0538.md)

<a id="sym-536001"></a>

## IMPLEMENT_GET_PRIVATE_VAR

Plugins/NetcodeUnitTest/NetcodeUnitTest/Source/NetcodeUnitTest/Private/UnitTestManager.cpp, строка 42 · prototype

```
IMPLEMENT_GET_PRIVATE_VAR(FTimerManager,CurrentlyExecutingTimer,FTimerHandle)
```

[Одноимённые определения макроса](macros.md#macro-646)

<a id="sym-536002"></a>

## IMPLEMENT_GET_PROTECTED_FUNC

Plugins/NetcodeUnitTest/NetcodeUnitTest/Source/NetcodeUnitTest/Private/UnitTestManager.cpp, строка 43 · prototype

```
IMPLEMENT_GET_PROTECTED_FUNC(FTimerManager,FindTimer,FTimerData *,FTimerHandle InHandle,InHandle)
```

[Одноимённые определения макроса](macros.md#macro-647)

<a id="sym-536003"></a>

## UUnitTestManager::UUnitTestManager

Plugins/NetcodeUnitTest/NetcodeUnitTest/Source/NetcodeUnitTest/Private/UnitTestManager.cpp, строка 59 · function

```
UUnitTestManager::UUnitTestManager(const FObjectInitializer & ObjectInitializer)
```

AST · строки 59–84

```
60 Инициализирует — : Super(ObjectInitializer) , bCapUnitTestCount(false) , MaxUnitTestCount(0) , bCapUnitTestMemory(false) , MaxMemoryPercent(0) , AutoCloseMemoryPercent(0) , MaxAutoCloseCount(0) , PendingUnitTests() , ActiveUnitTests() , FinishedUnitTests() , bAbortedFirstRunUnitTest(false) , bAllowRequeuingUnitTests(true) , LogWindowManager(NULL) , bStatusLog(false) , StatusColor(FSlateColor::UseForeground()) , DialogWindows() , StatusWindow() , AbortAllDialog() , StatusLog() , BaseUnitLogDir() , LastMemoryLimitHit(0.0) , MemoryTickCountdown(0) , MemoryUsageUponCountdown(0)
83 Пустое тело функции.
```

<a id="sym-536004"></a>

## UUnitTestManager::Get

Plugins/NetcodeUnitTest/NetcodeUnitTest/Source/NetcodeUnitTest/Private/UnitTestManager.cpp, строка 86 · function

```
UUnitTestManager * UUnitTestManager::Get()
```

AST · строки 86–99

```
88 Если (GUnitTestManager == NULL)
90   Записывает в GUnitTestManager значение NewObject<UUnitTestManager>()
92   Если (GUnitTestManager != NULL)
94     Вызывает GUnitTestManager->Initialize()
98 Возвращает GUnitTestManager
```

<a id="sym-536005"></a>

## UUnitTestManager::Initialize

Plugins/NetcodeUnitTest/NetcodeUnitTest/Source/NetcodeUnitTest/Private/UnitTestManager.cpp, строка 101 · function

```
void UUnitTestManager::Initialize()
```

AST · строки 101–137

```
104 Если (MaxUnitTestCount == 0)
106   Записывает в bCapUnitTestCount значение false
107   Записывает в MaxUnitTestCount значение 4
108   Записывает в bCapUnitTestMemory значение true
111   Записывает в MaxMemoryPercent значение 75
114   Записывает в AutoCloseMemoryPercent значение 90
116   Записывает в MaxAutoCloseCount значение 4
118   Вызывает UE_LOGF(LogUnitTest, Log, "Creating initial unit test config file")
120   Вызывает SaveConfig()
124 Вызывает AddToRoot()
127 Если (!GLog->IsRedirectingTo(this))
129   Вызывает GLog->AddOutputDevice(this)
132 Если (LogWindowManager == NULL)
134   Записывает в LogWindowManager значение new FLogWindowManager()
135   Вызывает LogWindowManager->Initialize(800, 400)
```

<a id="sym-536006"></a>

## UUnitTestManager::~UUnitTestManager

Plugins/NetcodeUnitTest/NetcodeUnitTest/Source/NetcodeUnitTest/Private/UnitTestManager.cpp, строка 139 · function

```
UUnitTestManager::~UUnitTestManager()
```

AST · строки 139–151

```
141 Если (LogWindowManager != NULL)
143   Операция — delete LogWindowManager
144   Записывает в LogWindowManager значение NULL
147 Если (GLog != nullptr)
149   Вызывает GLog->RemoveOutputDevice(this)
```

<a id="sym-536007"></a>

## UUnitTestManager::InitializeLogs

Plugins/NetcodeUnitTest/NetcodeUnitTest/Source/NetcodeUnitTest/Private/UnitTestManager.cpp, строка 153 · function

```
void UUnitTestManager::InitializeLogs()
```

AST · строки 153–275

```
155 Объявляет — static bool bInitializedLogs = false;
157 Если (!bInitializedLogs)
159   Записывает в bInitializedLogs значение true
162   Операция — class FUnitLogPurger : public IPlatformFile::FDirectoryVisitor { int32 PurgeLogsDays; int32 MaxLogFilesOnDisk; IFileManager& FM; TMap<FString, FDateTime> DirList; public: FUnitLogPurger() : PurgeLogsDays(INDEX_NONE) , MaxLogFilesOnDisk(INDEX_NONE) , FM(IFileManager::Get()) { GConfig->GetInt(TEXT("LogFiles"), TEXT("PurgeLogsDays"), PurgeLogsDays, GEngineIni); GConfig->GetInt(TEXT("LogFiles"), TEXT("MaxLogFilesOnDisk"), MaxLogFilesOnDisk, GEngineIni); } void ScanAndPurge() { if (PurgeLogsDays != INDEX_NONE || MaxLogFilesOnDisk != INDEX_NONE) { FM.IterateDirectory(*FPaths::ProjectLogDir(), *this); DirList.ValueSort(TLess<FDateTime>()); // First purge directories older than a certain date if (PurgeLogsDays != INDEX_NONE) { for (TMap<FString, FDateTime>::TIterator It(DirList); It; ++It) { if ((FDateTime::Now() - It.Value()).GetDays() > PurgeLogsDays) { UE_LOGF(LogUnitTest, Log, "Deleting old unit test log directory: %ls", *It.Key()); FM.DeleteDirectory(*It.Key(), true, true); It.RemoveCurrent(); } } } // Now see how many directories are remaining, and if over the log file limit, purge the oldest ones first if (MaxLogFilesOnDisk != INDEX_NONE && DirList.Num() > MaxLogFilesOnDisk) { int32 RemoveCount = DirList.Num() - MaxLogFilesOnDisk; for (TMap<FString, FDateTime>::TIterator It(DirList); It && RemoveCount > 0; ++It, RemoveCount--) { UE_LOGF(LogUnitTest, Log, "Deleting old unit test log directory: %ls", *It.Key()); FM.DeleteDirectory(*It.Key(), true, true); } } } } virtual bool Visit(const TCHAR* FilenameOrDirectory, bool bIsDirectory) override { if (bIsDirectory) { FString DirName = FilenameOrDirectory; int32 UnitDirIdx = DirName.Find(TEXT("/UnitTests"), ESearchCase::IgnoreCase, ESearchDir::FromEnd); FString UnitDirName = (UnitDirIdx != INDEX_NONE ? DirName.Mid(UnitDirIdx+1) : TEXT("")); bool bValidUnitDir = !UnitDirName.Contains(TEXT("/")) && (UnitDirName.EndsWith(TEXT("UnitTests")) || UnitDirName.Contains(TEXT("UnitTests_"))); if (bValidUnitDir) { FFileStatData DirStats = FM.GetStatData(*DirName); if (DirStats.bIsValid) { DirList.Add(DirName, DirStats.CreationTime); } } } return true; } }
244   Объявляет — FUnitLogPurger Purger;
246   Вызывает Purger.ScanAndPurge()
250   Записывает в BaseUnitLogDir значение FPaths::ProjectLogDir() + TEXT("UnitTests")
252   Цикл — for (int32 DirCount=0; FPaths::DirectoryExists(BaseUnitLogDir + FString::Printf(TEXT("_%i"), UnitTestSessionCount)); DirCount++)
254     Вызывает UNIT_ASSERT(DirCount < 16384)
255     Операция — UnitTestSessionCount++
258   Если (UnitTestSessionCount > 0 || FPaths::DirectoryExists(BaseUnitLogDir))
260     Обновляет BaseUnitLogDir операцией += с FString::Printf(TEXT("_%i"), UnitTestSessionCount)
263   Обновляет BaseUnitLogDir операцией += с TEXT("/")
267   Вызывает IFileManager::Get().MakeDirectory(*BaseUnitLogDir)
269   Записывает в StatusLog значение MakeUnique<FOutputDeviceFile>(*(BaseUnitLogDir + TEXT("UnitTestStatus.log")))
272   Операция — UnitTestSessionCount++
273   Вызывает SaveConfig()
```

<a id="sym-536008"></a>

## UUnitTestManager::InitializeLogs::FUnitLogPurger::FUnitLogPurger

Plugins/NetcodeUnitTest/NetcodeUnitTest/Source/NetcodeUnitTest/Private/UnitTestManager.cpp, строка 171 · function

```
UUnitTestManager::InitializeLogs::FUnitLogPurger::FUnitLogPurger()
```

AST · строки 171–178

```
172 Инициализирует — : PurgeLogsDays(INDEX_NONE) , MaxLogFilesOnDisk(INDEX_NONE) , FM(IFileManager::Get())
176 Вызывает GConfig->GetInt(TEXT("LogFiles"), TEXT("PurgeLogsDays"), PurgeLogsDays, GEngineIni)
177 Вызывает GConfig->GetInt(TEXT("LogFiles"), TEXT("MaxLogFilesOnDisk"), MaxLogFilesOnDisk, GEngineIni)
```

<a id="sym-536009"></a>

## UUnitTestManager::InitializeLogs::FUnitLogPurger::ScanAndPurge

Plugins/NetcodeUnitTest/NetcodeUnitTest/Source/NetcodeUnitTest/Private/UnitTestManager.cpp, строка 180 · function

```
void UUnitTestManager::InitializeLogs::FUnitLogPurger::ScanAndPurge()
```

AST · строки 180–217

```
182 Если (PurgeLogsDays != INDEX_NONE || MaxLogFilesOnDisk != INDEX_NONE)
184   Вызывает FM.IterateDirectory(*FPaths::ProjectLogDir(), *this)
186   Вызывает DirList.ValueSort(TLess<FDateTime>())
189   Если (PurgeLogsDays != INDEX_NONE)
191     Цикл — for (TMap<FString, FDateTime>::TIterator It(DirList); It; ++It)
193       Если ((FDateTime::Now() - It.Value()).GetDays() > PurgeLogsDays)
195         Вызывает UE_LOGF(LogUnitTest, Log, "Deleting old unit test log directory: %ls", *It.Key())
197         Вызывает FM.DeleteDirectory(*It.Key(), true, true)
199         Вызывает It.RemoveCurrent()
205   Если (MaxLogFilesOnDisk != INDEX_NONE && DirList.Num() > MaxLogFilesOnDisk)
207     Объявляет — int32 RemoveCount = DirList.Num() - MaxLogFilesOnDisk;
209     Цикл — for (TMap<FString, FDateTime>::TIterator It(DirList); It && RemoveCount > 0; ++It, RemoveCount--)
211       Вызывает UE_LOGF(LogUnitTest, Log, "Deleting old unit test log directory: %ls", *It.Key())
213       Вызывает FM.DeleteDirectory(*It.Key(), true, true)
```

<a id="sym-536010"></a>

## UUnitTestManager::InitializeLogs::FUnitLogPurger::Visit

Plugins/NetcodeUnitTest/NetcodeUnitTest/Source/NetcodeUnitTest/Private/UnitTestManager.cpp, строка 219 · function

```
bool UUnitTestManager::InitializeLogs::FUnitLogPurger::Visit(const TCHAR * FilenameOrDirectory,bool bIsDirectory)
```

AST · строки 219–241

```
221 Если (bIsDirectory)
223   Объявляет — FString DirName = FilenameOrDirectory;
224   Объявляет — int32 UnitDirIdx = DirName.Find(TEXT("/UnitTests"), ESearchCase::IgnoreCase, ESearchDir::FromEnd);
225   Объявляет — FString UnitDirName = (UnitDirIdx != INDEX_NONE ? DirName.Mid(UnitDirIdx+1) : TEXT(""));
226   Объявляет — bool bValidUnitDir = !UnitDirName.Contains(TEXT("/")) && (UnitDirName.EndsWith(TEXT("UnitTests")) || UnitDirName.Contains(TEXT("UnitTests_")));
229   Если (bValidUnitDir)
231     Объявляет — FFileStatData DirStats = FM.GetStatData(*DirName);
233     Если (DirStats.bIsValid)
235       Вызывает DirList.Add(DirName, DirStats.CreationTime)
240 Возвращает true
```

<a id="sym-536011"></a>

## UUnitTestManager::QueueUnitTest

Plugins/NetcodeUnitTest/NetcodeUnitTest/Source/NetcodeUnitTest/Private/UnitTestManager.cpp, строка 277 · function

```
bool UUnitTestManager::QueueUnitTest(UClass * UnitTestClass,bool bRequeued)
```

AST с фрагментами · строки 277–396

```
279 Объявляет — bool bSuccess = false;
281 Вызывает InitializeLogs()
285 Если (!bRequeued && !FApp::IsUnattended())
287   Вызывает OpenStatusWindow()
291 Объявляет — bool bValidUnitTestClass = UnitTestClass->IsChildOf(UUnitTest::StaticClass()) && UnitTestClass != UUnitTest::StaticClass() && UnitTestClass != UClientUnitTest::StaticClass() && UnitTestClass != UProcessUnitTest::StaticClass();
294 Объявляет — UUnitTest* UnitTestDefault = (bValidUnitTestClass ? Cast<UUnitTest>(UnitTestClass->GetDefaultObject()) : nullptr);
295 Объявляет — bool bSupportsAllGames = (bValidUnitTestClass ? UnitTestDefault->GetSupportedGames().Contains("NullUnitEnv") : false);
297 Записывает в bValidUnitTestClass значение UnitTestDefault != nullptr
300 Если (bValidUnitTestClass && (UUnitTest::UnitEnv != nullptr || bSupportsAllGames))
302   Объявляет — FString UnitTestName = UnitTestDefault->GetUnitTestName();
303   Объявляет — bool bCurrentGameSupported = bSupportsAllGames || UnitTestDefault->GetSupportedGames().Contains(FApp::GetProjectName());
305   Если (bCurrentGameSupported)
308     Объявляет — bool bActiveOrQueued = PendingUnitTests.Contains(UnitTestClass) || ActiveUnitTests.ContainsByPredicate( [&](UUnitTest* Element) { return Element->GetClass() == UnitTestClass; });
315     Если (!bActiveOrQueued)
317       Если (UUnitTest::UnitEnv != nullptr)
319         Записывает в UUnitTest::UnitEnv->UnitTest значение UnitTestDefault
323       Вызывает UnitTestDefault->InitializeEnvironmentSettings()
325       Если (UUnitTest::UnitEnv != nullptr)
327         Записывает в UUnitTest::UnitEnv->UnitTest значение nullptr
331       Если (UnitTestDefault->ValidateUnitTestSettings(true))
333         Вызывает PendingUnitTests.Add(UnitTestClass)
334         Записывает в bSuccess значение true
336         Вызывает STATUS_LOG(ELogType::StatusImportant, TEXT("Successfully queued unit test '%s' for execution."), *UnitTestName)
338       Иначе
340         Вызывает STATUS_LOG(ELogType::StatusError, TEXT("Failed to validate unit test '%s' for execution."), *UnitTestName)
343     Иначе
345       Вызывает STATUS_LOG(, TEXT("Unit test '%s' is already queued or active"), *UnitTestName)
348   Иначе
350     Объявляет — TArray<FString> SupportedGamesList = UnitTestDefault->GetSupportedGames();
351     Объявляет — FString SupportedGames = TEXT("");
353     Перебор — for (auto CurGame : SupportedGamesList)
355       Обновляет SupportedGames операцией += с (SupportedGames.Len() == 0 ? CurGame : FString(TEXT(", ")) + CurGame)
359     Объявляет — FString LogMsg = FString::Printf(TEXT("Unit test '%s' doesn't support the current game ('%s'). Supported games: %s"), *UnitTestName, FApp::GetProjectName(), *SupportedGames);
362     Вызывает UnsupportedUnitTests.Add(UnitTestName, LogMsg)
365     Вызывает STATUS_SET_COLOR(FLinearColor(1.f, 1.f, 0.f))
367     Вызывает STATUS_LOG(ELogType::StatusWarning | ELogType::StyleBold, TEXT("%s"), *LogMsg)
369     Вызывает STATUS_RESET_COLOR()
372 Иначе
372   Если (!bValidUnitTestClass)
374     Вызывает STATUS_LOG(ELogType::StatusError | ELogType::StyleBold, TEXT("Class '%s' is not a valid unit test class"), (UnitTestClass != nullptr ? *UnitTestClass->GetName() : TEXT("")))
377   Иначе
377     Если (UUnitTest::UnitEnv == nullptr)
379       Объявляет — ELogType StatusType = ELogType::StyleBold;
385       Если (!GIsAutomationTesting)
387         Обновляет StatusType операцией |= с ELogType::StatusError
390       Вызывает STATUS_LOG(StatusType, TEXT("No unit test environment found (need to load unit test environment module for this game '%s', or create it)."), FApp::GetProjectName())
395 Возвращает bSuccess
```

<a id="sym-536012"></a>

## UUnitTestManager::QueueUnitTest::__anon4a57a0ff0102

Plugins/NetcodeUnitTest/NetcodeUnitTest/Source/NetcodeUnitTest/Private/UnitTestManager.cpp, строка 311 · function

```
UUnitTestManager::QueueUnitTest::__anon4a57a0ff0102(UUnitTest* Element)
```

Лямбда AST · строки 311–313

```
310 Захват лямбды — [&]
312 Возвращает Element->GetClass() == UnitTestClass
```

<a id="sym-536013"></a>

## UUnitTestManager::PollUnitTestQueue

Plugins/NetcodeUnitTest/NetcodeUnitTest/Source/NetcodeUnitTest/Private/UnitTestManager.cpp, строка 398 · function

```
void UUnitTestManager::PollUnitTestQueue()
```

AST · строки 398–487

```
405 Если (PendingUnitTests.Num() > 0 && (FPlatformTime::Seconds() - LastMemoryLimitHit) > 4.0)
408   Цикл — for (int32 i=0; i<PendingUnitTests.Num(); i++)
410     Объявляет — bool bAlreadyRemoved = false;
413     Объявляет — auto RemoveCurrent = [&]() { if (!bAlreadyRemoved) { bAlreadyRemoved = true; PendingUnitTests.RemoveAt(i); i--; } };
424     Объявляет — UClass* CurUnitTestClass = PendingUnitTests[i];
425     Объявляет — bool bWithinUnitTestLimits = ActiveUnitTests.Num() == 0 || WithinUnitTestLimits(CurUnitTestClass);
428     Если (!bWithinUnitTestLimits)
430       Переходит к следующей итерации — continue;
434     Объявляет — UUnitTest* CurUnitTestDefault = Cast<UUnitTest>(CurUnitTestClass->GetDefaultObject());
436     Если (CurUnitTestDefault != nullptr)
438       Объявляет — auto CurUnitTest = NewObject<UUnitTest>(GetTransientPackage(), CurUnitTestClass);
440       Если (CurUnitTest != nullptr)
442         Если (UUnitTest::UnitEnv != nullptr)
444           Записывает в UUnitTest::UnitEnv->UnitTest значение CurUnitTest
446           Вызывает CurUnitTest->InitializeEnvironmentSettings()
448           Записывает в UUnitTest::UnitEnv->UnitTest значение nullptr
452         Вызывает RemoveCurrent()
453         Вызывает ActiveUnitTests.Add(CurUnitTest)
456         Если (!FApp::IsUnattended())
458           Вызывает OpenUnitTestLogWindow(CurUnitTest)
462         Если (CurUnitTest->StartUnitTest())
464           Вызывает STATUS_LOG(ELogType::StatusImportant, TEXT("Started unit test '%s'"), *CurUnitTest->GetUnitTestName())
466         Иначе
468           Вызывает STATUS_LOG(ELogType::StatusError | ELogType::StyleBold, TEXT("Failed to kickoff unit test '%s'"), *CurUnitTestDefault->GetUnitTestName())
472       Иначе
474         Вызывает STATUS_LOG(ELogType::StatusError | ELogType::StyleBold, TEXT("Failed to construct unit test: %s"), *CurUnitTestDefault->GetUnitTestName())
478     Иначе
480       Вызывает STATUS_LOG(ELogType::StatusError | ELogType::StyleBold, TEXT("Failed to find default object for unit test class '%s'"), *CurUnitTestClass->GetName())
484     Вызывает RemoveCurrent()
```

<a id="sym-536014"></a>

## UUnitTestManager::PollUnitTestQueue::__anon4a57a0ff0202

Plugins/NetcodeUnitTest/NetcodeUnitTest/Source/NetcodeUnitTest/Private/UnitTestManager.cpp, строка 414 · function

```
UUnitTestManager::PollUnitTestQueue::__anon4a57a0ff0202()
```

Лямбда AST · строки 414–421

```
413 Захват лямбды — [&]
415 Если (!bAlreadyRemoved)
417   Записывает в bAlreadyRemoved значение true
418   Вызывает PendingUnitTests.RemoveAt(i)
419   Операция — i--
```

<a id="sym-536015"></a>

## UUnitTestManager::WithinUnitTestLimits

Plugins/NetcodeUnitTest/NetcodeUnitTest/Source/NetcodeUnitTest/Private/UnitTestManager.cpp, строка 489 · function

```
bool UUnitTestManager::WithinUnitTestLimits(UClass * PendingUnitTest)
```

AST · строки 489–653

```
491 Объявляет — bool bReturnVal = false;
496 Записывает в bReturnVal значение !bCapUnitTestCount || ActiveUnitTests.Num() < MaxUnitTestCount
498 Объявляет — int32 CommandlineCap = 0;
500 Если (bReturnVal && FParse::Value(FCommandLine::Get(), TEXT("UnitTestCap="), CommandlineCap) && CommandlineCap > 0)
502   Записывает в bReturnVal значение ActiveUnitTests.Num() < CommandlineCap
507 Объявляет — uint8 FirstRunCap = (bAbortedFirstRunUnitTest ? 2 : MaxUnitTestCount);
509 Если (bReturnVal && !bCapUnitTestCount && ActiveUnitTests.Num() >= FirstRunCap)
513   Объявляет — uint32 FirstRunCount = 0;
515   Перебор — for (UUnitTest* CurUnitTest : ActiveUnitTests)
517     Если (CurUnitTest->IsFirstTimeStats())
519       Операция — FirstRunCount++
523   Записывает в bReturnVal значение FirstRunCount < FirstRunCap
528 Объявляет — SIZE_T TotalPhysicalMem = 0;
529 Объявляет — SIZE_T UsedPhysicalMem = 0;
530 Объявляет — SIZE_T MaxPhysicalMem = 0;
532 Если (bReturnVal)
534   Записывает в TotalPhysicalMem значение FPlatformMemory::GetConstants().TotalPhysical
535   Записывает в UsedPhysicalMem значение TotalPhysicalMem - FPlatformMemory::GetStats().AvailablePhysical
536   Записывает в MaxPhysicalMem значение ((TotalPhysicalMem / (SIZE_T)100) * (SIZE_T)MaxMemoryPercent)
538   Записывает в bReturnVal значение MaxPhysicalMem > UsedPhysicalMem
547 Если (bReturnVal)
549   Объявляет — UUnitTest* PendingUnitTestDefObj = (PendingUnitTest != NULL ? Cast<UUnitTest>(PendingUnitTest->GetDefaultObject()) : NULL);
550   Объявляет — double CurrentTime = FPlatformTime::Seconds();
553   Объявляет — auto UnitMemUsageForTime = [&](UUnitTest* InUnitTest, double TargetTime) { SIZE_T ReturnVal = 0; // The calculation is based on previously collected stats for the unit test - peak mem usage and time it took to reach float UnitTimeToPeakMem = InUnitTest->TimeToPeakMem; double UnitStartTime = InUnitTest->StartTime; double PeakMemTime = UnitStartTime + (double)UnitTimeToPeakMem; if (UnitTimeToPeakMem > 0.5f && PeakMemTime >= CurrentTime) { // Only return a value, if we expect the unit test to still be running at TargetTime if (PeakMemTime > TargetTime) { // Simple/dumb memory usage estimate, calculating linearly from 0 to PeakMem, based on unit test execution time float RunningTime = (float)(CurrentTime - UnitStartTime); SIZE_T PercentComplete = (SIZE_T)((RunningTime * 100.f) / UnitTimeToPeakMem); ReturnVal = (InUnitTest->PeakMemoryUsage / (SIZE_T)100) * PercentComplete; } } // If the unit test is running past TimeToPeakMem (or if that time is unknown), return worst case peak mem else { ReturnVal = InUnitTest->PeakMemoryUsage; } return ReturnVal; };
584   Объявляет — auto TotalUnitMemUsageForUnitPeak = [&](UUnitTest* InUnitTest) { SIZE_T ReturnVal = 0; double PeakMemTime = InUnitTest->StartTime + (double)InUnitTest->TimeToPeakMem; for (UUnitTest* CurUnitTest : ActiveUnitTests) { if (CurUnitTest == InUnitTest) { ReturnVal += InUnitTest->PeakMemoryUsage; } else { ReturnVal += UnitMemUsageForTime(CurUnitTest, PeakMemTime); } } // Duplicate of above if (PendingUnitTestDefObj != NULL) { if (PendingUnitTestDefObj == InUnitTest) { ReturnVal += PendingUnitTestDefObj->PeakMemoryUsage; } else { ReturnVal += UnitMemUsageForTime(PendingUnitTestDefObj, PeakMemTime); } } return ReturnVal; };
620   Объявляет — SIZE_T WorstCaseTotalUnitMemUsage = 0;
621   Объявляет — SIZE_T CurrentTotalUnitMemUsage = 0;
623   Перебор — for (auto CurUnitTest : ActiveUnitTests)
625     Обновляет CurrentTotalUnitMemUsage операцией += с CurUnitTest->CurrentMemoryUsage
627     Объявляет — SIZE_T EstTotalUnitMemUsage = TotalUnitMemUsageForUnitPeak(CurUnitTest);
629     Если (EstTotalUnitMemUsage > WorstCaseTotalUnitMemUsage)
631       Записывает в WorstCaseTotalUnitMemUsage значение EstTotalUnitMemUsage
636   Если (PendingUnitTestDefObj != NULL)
638     Объявляет — SIZE_T EstTotalUnitMemUsage = TotalUnitMemUsageForUnitPeak(PendingUnitTestDefObj);
640     Если (EstTotalUnitMemUsage > WorstCaseTotalUnitMemUsage)
642       Записывает в WorstCaseTotalUnitMemUsage значение EstTotalUnitMemUsage
647   Объявляет — SIZE_T EstimatedPeakPhysicalMem = (UsedPhysicalMem - CurrentTotalUnitMemUsage) + WorstCaseTotalUnitMemUsage;
649   Записывает в bReturnVal значение MaxPhysicalMem > EstimatedPeakPhysicalMem
652 Возвращает bReturnVal
```

<a id="sym-536016"></a>

## UUnitTestManager::WithinUnitTestLimits::__anon4a57a0ff0302

Plugins/NetcodeUnitTest/NetcodeUnitTest/Source/NetcodeUnitTest/Private/UnitTestManager.cpp, строка 554 · function

```
UUnitTestManager::WithinUnitTestLimits::__anon4a57a0ff0302(UUnitTest* InUnitTest, double TargetTime)
```

Лямбда AST · строки 554–581

```
553 Захват лямбды — [&]
555 Объявляет — SIZE_T ReturnVal = 0;
558 Объявляет — float UnitTimeToPeakMem = InUnitTest->TimeToPeakMem;
559 Объявляет — double UnitStartTime = InUnitTest->StartTime;
560 Объявляет — double PeakMemTime = UnitStartTime + (double)UnitTimeToPeakMem;
562 Если (UnitTimeToPeakMem > 0.5f && PeakMemTime >= CurrentTime)
565   Если (PeakMemTime > TargetTime)
568     Объявляет — float RunningTime = (float)(CurrentTime - UnitStartTime);
569     Объявляет — SIZE_T PercentComplete = (SIZE_T)((RunningTime * 100.f) / UnitTimeToPeakMem);
571     Записывает в ReturnVal значение (InUnitTest->PeakMemoryUsage / (SIZE_T)100) * PercentComplete
575 Иначе
577   Записывает в ReturnVal значение InUnitTest->PeakMemoryUsage
580 Возвращает ReturnVal
```

<a id="sym-536017"></a>

## UUnitTestManager::WithinUnitTestLimits::__anon4a57a0ff0402

Plugins/NetcodeUnitTest/NetcodeUnitTest/Source/NetcodeUnitTest/Private/UnitTestManager.cpp, строка 585 · function

```
UUnitTestManager::WithinUnitTestLimits::__anon4a57a0ff0402(UUnitTest* InUnitTest)
```

Лямбда AST · строки 585–615

```
584 Захват лямбды — [&]
586 Объявляет — SIZE_T ReturnVal = 0;
587 Объявляет — double PeakMemTime = InUnitTest->StartTime + (double)InUnitTest->TimeToPeakMem;
589 Перебор — for (UUnitTest* CurUnitTest : ActiveUnitTests)
591   Если (CurUnitTest == InUnitTest)
593     Обновляет ReturnVal операцией += с InUnitTest->PeakMemoryUsage
595   Иначе
597     Обновляет ReturnVal операцией += с UnitMemUsageForTime(CurUnitTest, PeakMemTime)
602 Если (PendingUnitTestDefObj != NULL)
604   Если (PendingUnitTestDefObj == InUnitTest)
606     Обновляет ReturnVal операцией += с PendingUnitTestDefObj->PeakMemoryUsage
608   Иначе
610     Обновляет ReturnVal операцией += с UnitMemUsageForTime(PendingUnitTestDefObj, PeakMemTime)
614 Возвращает ReturnVal
```

<a id="sym-536018"></a>

## UUnitTestManager::NotifyUnitTestComplete

Plugins/NetcodeUnitTest/NetcodeUnitTest/Source/NetcodeUnitTest/Private/UnitTestManager.cpp, строка 655 · function

```
void UUnitTestManager::NotifyUnitTestComplete(UUnitTest * InUnitTest,bool bAborted)
```

AST · строки 655–675

```
657 Если (bAborted)
659   Вызывает STATUS_LOG(ELogType::StatusWarning, TEXT("Aborted unit test '%s'"), *InUnitTest->GetUnitTestName())
661   Если (InUnitTest->IsFirstTimeStats())
663     Записывает в bAbortedFirstRunUnitTest значение true
666 Иначе
668   Вызывает PrintUnitTestResult(InUnitTest)
671 Вызывает FinishedUnitTests.Add(InUnitTest)
674 Вызывает PollUnitTestQueue()
```

<a id="sym-536019"></a>

## UUnitTestManager::NotifyUnitTestCleanup

Plugins/NetcodeUnitTest/NetcodeUnitTest/Source/NetcodeUnitTest/Private/UnitTestManager.cpp, строка 677 · function

```
void UUnitTestManager::NotifyUnitTestCleanup(UUnitTest * InUnitTest)
```

AST · строки 677–724

```
679 Вызывает ActiveUnitTests.Remove(InUnitTest)
681 Объявляет — UProcessUnitTest* CurProcUnitTest = Cast<UProcessUnitTest>(InUnitTest);
683 Если (CurProcUnitTest != NULL)
685   Вызывает CurProcUnitTest->OnSuspendStateChange.Unbind()
689 Объявляет — TSharedPtr<SLogWindow>& LogWindow = InUnitTest->LogWindow;
691 Если (LogWindow.IsValid())
693   Объявляет — TSharedPtr<SLogWidget>& LogWidget = LogWindow->LogWidget;
695   Если (LogWidget.IsValid())
697     Вызывает LogWidget->OnSuspendClicked.Unbind()
698     Вызывает LogWidget->OnDeveloperClicked.Unbind()
699     Вызывает LogWidget->OnConsoleCommand.Unbind()
701     Если (LogWidget->bAutoClose)
703       Вызывает LogWindow->RequestDestroyWindow()
707   Вызывает LogWindow.Reset()
711 Цикл — for (auto It = DialogWindows.CreateIterator(); It; ++It)
713   Если (It.Value() == InUnitTest)
716     Вызывает It.Key()->SetOnWindowClosed(FOnWindowClosed())
718     Вызывает It.Key()->RequestDestroyWindow()
719     Вызывает It.RemoveCurrent()
721     Выходит из ближайшего цикла или switch — break;
```

<a id="sym-536020"></a>

## UUnitTestManager::NotifyLogWindowClosed

Plugins/NetcodeUnitTest/NetcodeUnitTest/Source/NetcodeUnitTest/Private/UnitTestManager.cpp, строка 726 · function

```
void UUnitTestManager::NotifyLogWindowClosed(const TSharedRef<SWindow> & ClosedWindow)
```

AST · строки 726–783

```
728 Если (ClosedWindow == StatusWindow)
730   Если (!AbortAllDialog.IsValid() && IsRunningUnitTests())
732     Объявляет — FText CloseAllMsg = FText::FromString(FString::Printf(TEXT("Abort all active unit tests?")));
733     Объявляет — FText ClostAllTitle = FText::FromString(FString::Printf(TEXT("Abort unit tests?")));
735     Объявляет — TSharedRef<SWindow> CurDialogWindow = OpenLogDialog_NonModal(EAppMsgType::YesNo, CloseAllMsg, ClostAllTitle, FOnLogDialogResult::CreateUObject(this, &UUnitTestManager::NotifyCloseAllDialogResult));
738     Записывает в AbortAllDialog значение CurDialogWindow
741   Вызывает StatusWindow.Reset()
743 Иначе
746   Объявляет — TObjectPtr<UUnitTest>* CurUnitTestRef = ActiveUnitTests.FindByPredicate( [&](const UUnitTest* Element) { return Element->LogWindow == ClosedWindow; });
752   Объявляет — UUnitTest* CurUnitTest = (CurUnitTestRef ? CurUnitTestRef->Get() : nullptr);
754   Если (CurUnitTest != NULL)
756     Объявляет — UProcessUnitTest* CurProcUnitTest = Cast<UProcessUnitTest>(CurUnitTest);
758     Если (CurProcUnitTest != NULL)
760       Вызывает CurProcUnitTest->OnSuspendStateChange.Unbind()
764     Если (!CurUnitTest->bCompleted && !CurUnitTest->bAborted)
767       Объявляет — FString UnitTestName = CurUnitTest->GetUnitTestName();
769       Объявляет — FText CloseMsg = FText::FromString(FString::Printf(TEXT("Abort unit test '%s'? (currently running in background)"), *UnitTestName));
772       Объявляет — FText CloseTitle = FText::FromString(FString::Printf(TEXT("Abort '%s'?"), *UnitTestName));
774       Объявляет — TSharedRef<SWindow> CurDialogWindow = OpenLogDialog_NonModal(EAppMsgType::YesNoCancel, CloseMsg, CloseTitle, FOnLogDialogResult::CreateUObject(this, &UUnitTestManager::NotifyCloseDialogResult));
777       Вызывает DialogWindows.Add(CurDialogWindow, CurUnitTest)
780     Вызывает CurUnitTest->LogWindow.Reset()
```

<a id="sym-536021"></a>

## UUnitTestManager::NotifyLogWindowClosed::__anon4a57a0ff0502

Plugins/NetcodeUnitTest/NetcodeUnitTest/Source/NetcodeUnitTest/Private/UnitTestManager.cpp, строка 748 · function

```
UUnitTestManager::NotifyLogWindowClosed::__anon4a57a0ff0502(const UUnitTest* Element)
```

Лямбда AST · строки 748–750

```
747 Захват лямбды — [&]
749 Возвращает Element->LogWindow == ClosedWindow
```

<a id="sym-536022"></a>

## UUnitTestManager::NotifyCloseDialogResult

Plugins/NetcodeUnitTest/NetcodeUnitTest/Source/NetcodeUnitTest/Private/UnitTestManager.cpp, строка 785 · function

```
void UUnitTestManager::NotifyCloseDialogResult(const TSharedRef<SWindow> & DialogWindow,EAppReturnType::Type Result,bool bNoResult)
```

AST · строки 785–804

```
787 Объявляет — UUnitTest* CurUnitTest = DialogWindows.FindAndRemoveChecked(DialogWindow);
789 Если (CurUnitTest != NULL && ActiveUnitTests.Contains(CurUnitTest))
791   Если (!bNoResult && Result == EAppReturnType::Yes)
793     Вызывает CurUnitTest->AbortUnitTest()
796   Иначе
796     Если (bNoResult || Result == EAppReturnType::Cancel)
798       Если (ActiveUnitTests.Contains(CurUnitTest))
800         Вызывает OpenUnitTestLogWindow(CurUnitTest)
```

<a id="sym-536023"></a>

## UUnitTestManager::NotifyCloseAllDialogResult

Plugins/NetcodeUnitTest/NetcodeUnitTest/Source/NetcodeUnitTest/Private/UnitTestManager.cpp, строка 806 · function

```
void UUnitTestManager::NotifyCloseAllDialogResult(const TSharedRef<SWindow> & DialogWindow,EAppReturnType::Type Result,bool bNoResult)
```

AST · строки 806–831

```
808 Если (!bNoResult && Result == EAppReturnType::Yes)
811   Вызывает PendingUnitTests.Empty()
814   Объявляет — TArray<UUnitTest*> ActiveUnitTestsCopy(ActiveUnitTests);
816   Перебор — for (UUnitTest* CurUnitTest : ActiveUnitTestsCopy)
818     Вызывает CurUnitTest->AbortUnitTest()
821 Иначе
824   Если (IsRunningUnitTests())
826     Вызывает OpenStatusWindow()
830 Вызывает AbortAllDialog.Reset()
```

<a id="sym-536024"></a>

## UUnitTestManager::DumpStatus

Plugins/NetcodeUnitTest/NetcodeUnitTest/Source/NetcodeUnitTest/Private/UnitTestManager.cpp, строка 834 · function

```
void UUnitTestManager::DumpStatus(bool bForce)
```

AST с фрагментами · строки 834–887

```
836 Объявляет — static bool bLastDumpWasBlank = false;
838 Объявляет — bool bCurDumpIsBlank = ActiveUnitTests.Num() == 0 && PendingUnitTests.Num() == 0;
841 Если (bForce || !bLastDumpWasBlank || !bCurDumpIsBlank)
843   Записывает в bLastDumpWasBlank значение bCurDumpIsBlank
847   Вызывает STATUS_SET_COLOR(FLinearColor(0.f, 1.f, 1.f))
854   Объявляет — SIZE_T TotalMemoryUsage = 0;
856   Вызывает STATUS_LOG(, TEXT(""))
857   Вызывает STATUS_LOG(ELogType::StyleUnderline, TEXT("Unit test status:"))
858   Вызывает STATUS_LOG(, TEXT("- Number of active unit tests: %i"), ActiveUnitTests.Num())
860   Перебор — for (UUnitTest* CurUnitTest : ActiveUnitTests)
862     Обновляет TotalMemoryUsage операцией += с CurUnitTest->CurrentMemoryUsage
864     Вызывает STATUS_LOG(, TEXT("     - (%s) %s (Memory usage: %lluMB)"), *CurUnitTest->GetUnitTestType(), *CurUnitTest->GetUnitTestName(), (CurUnitTest->CurrentMemoryUsage / 1048576))
868   Вызывает STATUS_LOG(, TEXT("- Total unit test memory usage: %zuMB"), (TotalMemoryUsage / 1048576))
870   Вызывает STATUS_LOG(, TEXT("- Number of pending unit tests: %i"), PendingUnitTests.Num())
872   Перебор — for (UClass* CurClass : PendingUnitTests)
874     Объявляет — UUnitTest* CurUnitTest = Cast<UUnitTest>(CurClass->GetDefaultObject());
876     Если (CurUnitTest != NULL)
878       Вызывает STATUS_LOG(, TEXT("     - (%s) %s"), *CurUnitTest->GetUnitTestType(), *CurUnitTest->GetUnitTestName())
882   Вызывает STATUS_LOG(, TEXT(""))
885   Вызывает STATUS_RESET_COLOR()
```

<a id="sym-536025"></a>

## UUnitTestManager::PrintUnitTestResult

Plugins/NetcodeUnitTest/NetcodeUnitTest/Source/NetcodeUnitTest/Private/UnitTestManager.cpp, строка 895 · function

```
UUnitTestManager::PrintUnitTestResult(UUnitTest * InUnitTest,bool bFinalSummary,bool bUnfinished)
```

AST с фрагментами · строки 895–1042

```
897 Объявляет — static const UEnum* VerificationStateEnum = StaticEnum<EUnitTestVerification>();
899 Объявляет — EUnitTestVerification UnitTestResult = InUnitTest->VerificationState;
902 Объявляет — ELogType StatusAutomationFlag = (bFinalSummary ? ELogType::StatusAutomation : ELogType::None);
904 Если (!bFinalSummary)
906   Вызывает STATUS_LOG_OBJ(InUnitTest, ELogType::StatusImportant, TEXT("Unit test '%s' completed:"), *InUnitTest->GetUnitTestName())
909 Вызывает STATUS_LOG_OBJ(InUnitTest, ELogType::StatusImportant, TEXT("  - Result: %s"), (bUnfinished ? TEXT("Aborted/Unfinished") : *VerificationStateEnum->GetNameStringByValue((int64)UnitTestResult)))
911 Вызывает STATUS_LOG_OBJ(InUnitTest, ELogType::StatusVerbose, TEXT("  - Execution Time: %f"), InUnitTest->LastExecutionTime)
914 Объявляет — auto PrintShortList = [&](TArray<FString>& ListSource, FString ListDesc) { FString ListStr; bool bMultiLineList = false; for (int32 i=0; i<ListSource.Num(); i++) { // If any list entry look like a lengthy description, have a line for each entry, instead of a one-line summary if (ListSource[i].Len() > 32) { bMultiLineList = true; break; } ListStr += ListSource[i]; if (i+1 < ListSource.Num()) { ListStr += TEXT(", "); } } if (bMultiLineList) { STATUS_LOG_OBJ(InUnitTest, ELogType::StatusVerbose, TEXT("  - %s:"), *ListDesc); for (auto CurEntry : ListSource) { STATUS_LOG_OBJ(InUnitTest, ELogType::StatusVerbose, TEXT("    - %s"), *CurEntry); } } else { STATUS_LOG_OBJ(InUnitTest, ELogType::StatusVerbose, TEXT("  - %s: %s"), *ListDesc, *ListStr); } };
953 Если (InUnitTest->UnitTestBugTrackIDs.Num() > 0)
955   Вызывает PrintShortList(InUnitTest->UnitTestBugTrackIDs, TEXT("Bug tracking"))
959 Если (InUnitTest->UnitTestCLs.Num() > 0)
961   Вызывает PrintShortList(InUnitTest->UnitTestCLs, TEXT("Changelists"))
965 Объявляет — EUnitTestVerification ExpectedResult = InUnitTest->GetExpectedResult();
967 Если (bUnfinished)
969   Вызывает STATUS_LOG_OBJ(InUnitTest, ELogType::StatusWarning | StatusAutomationFlag | ELogType::StyleBold, TEXT("  - WARNING: Unit test was aborted and could not be successfully run."))
972 Иначе
972   Если (ExpectedResult == EUnitTestVerification::Unverified)
974     Вызывает STATUS_LOG_OBJ(InUnitTest, ELogType::StatusError | StatusAutomationFlag | ELogType::StyleBold, TEXT("  - Unit test does not have 'ExpectedResult' set"))
977   Иначе
979     Если (UnitTestResult == EUnitTestVerification::VerifiedFixed && ExpectedResult == UnitTestResult)
981       Вызывает STATUS_SET_COLOR(FLinearColor(0.f, 1.f, 0.f))
983       Вызывает STATUS_LOG_OBJ(InUnitTest, ELogType::StatusSuccess | StatusAutomationFlag, TEXT("  - Unit test issue has been fixed."))
986       Вызывает STATUS_RESET_COLOR()
988     Иначе
990       Объявляет — bool bExpectedResult = ExpectedResult == UnitTestResult;
992       Если (!bExpectedResult)
994         Если (UnitTestResult == EUnitTestVerification::VerifiedNeedsUpdate)
996           Вызывает STATUS_LOG_OBJ(InUnitTest, ELogType::StatusWarning | StatusAutomationFlag | ELogType::StyleBold, TEXT("  - WARNING: Unit test returned 'needs update' as its result."))
999         Иначе
1001           Вызывает STATUS_LOG_OBJ(InUnitTest, ELogType::StatusWarning | StatusAutomationFlag | ELogType::StyleBold, TEXT("  - Unit test did not return expected result - unit test needs an update."))
1005         Если (InUnitTest->bUnreliable || UnitTestResult == EUnitTestVerification::VerifiedUnreliable)
1007           Вызывает STATUS_LOG_OBJ(InUnitTest, ELogType::StatusWarning | StatusAutomationFlag, TEXT("  - NOTE: Unit test marked 'unreliable' - may need multiple runs to get expected result."))
1012       Иначе
1012         Если (bExpectedResult && UnitTestResult == EUnitTestVerification::VerifiedUnreliable)
1014           Вызывает STATUS_SET_COLOR(FLinearColor(1.f, 1.f, 0.f))
1016           Вызывает STATUS_LOG_OBJ(InUnitTest, StatusAutomationFlag, TEXT("  - NOTE: Unit test expected to be unreliable - multiple runs may not change result/outcome."))
1019           Вызывает STATUS_RESET_COLOR()
1023       Если (UnitTestResult != EUnitTestVerification::VerifiedFixed)
1025         Если (ExpectedResult == EUnitTestVerification::VerifiedFixed)
1027           Вызывает STATUS_LOG_OBJ(InUnitTest, ELogType::StatusError | StatusAutomationFlag | ELogType::StyleBold, TEXT("  - Unit test issue is no longer fixed."))
1030         Иначе
1032           Вызывает STATUS_SET_COLOR(FLinearColor(1.f, 0.f, 0.f))
1034           Вызывает STATUS_LOG_OBJ(InUnitTest, StatusAutomationFlag, TEXT("  - Unit test issue has NOT been fixed."))
1037           Вызывает STATUS_RESET_COLOR()
```

<a id="sym-536026"></a>

## UUnitTestManager::PrintUnitTestResult::__anon4a57a0ff0602

Plugins/NetcodeUnitTest/NetcodeUnitTest/Source/NetcodeUnitTest/Private/UnitTestManager.cpp, строка 916 · function

```
UUnitTestManager::PrintUnitTestResult::__anon4a57a0ff0602(TArray<FString>& ListSource, FString ListDesc)
```

Лямбда AST · строки 916–950

```
915 Захват лямбды — [&]
917 Объявляет — FString ListStr;
918 Объявляет — bool bMultiLineList = false;
920 Цикл — for (int32 i=0; i<ListSource.Num(); i++)
923   Если (ListSource[i].Len() > 32)
925     Записывает в bMultiLineList значение true
926     Выходит из ближайшего цикла или switch — break;
929   Обновляет ListStr операцией += с ListSource[i]
931   Если (i+1 < ListSource.Num())
933     Обновляет ListStr операцией += с TEXT(", ")
937 Если (bMultiLineList)
939   Вызывает STATUS_LOG_OBJ(InUnitTest, ELogType::StatusVerbose, TEXT("  - %s:"), *ListDesc)
941   Перебор — for (auto CurEntry : ListSource)
943     Вызывает STATUS_LOG_OBJ(InUnitTest, ELogType::StatusVerbose, TEXT("    - %s"), *CurEntry)
946 Иначе
948   Вызывает STATUS_LOG_OBJ(InUnitTest, ELogType::StatusVerbose, TEXT("  - %s: %s"), *ListDesc, *ListStr)
```

<a id="sym-536027"></a>

## MSVC_PRAGMA

Plugins/NetcodeUnitTest/NetcodeUnitTest/Source/NetcodeUnitTest/Private/UnitTestManager.cpp, строка 1044 · function

```
MSVC_PRAGMA(warning (pop))
```

Границы Ctags с фрагментами · строки 1044–1213

```
1051 Вызывает STATUS_LOG(ELogType::StatusImportant, TEXT(""))
1052 Вызывает STATUS_LOG(ELogType::StatusImportant, TEXT(""))
1053 Вызывает STATUS_LOG(ELogType::StatusImportant | ELogType::StatusAutomation | ELogType::StyleBold, TEXT("----------------------------------------------------------------FINAL UNIT TEST SUMMARY") TEXT("----------------------------------------------------------------"))
1056 Вызывает STATUS_LOG(ELogType::StatusImportant, TEXT(""))
1057 Вызывает STATUS_LOG(ELogType::StatusImportant, TEXT(""))
1061 Цикл — for (auto It = UnsupportedUnitTests.CreateConstIterator(); It; ++It)
1063   Вызывает STATUS_LOG(ELogType::StatusWarning | ELogType::StatusAutomation | ELogType::StyleBold, TEXT("%s: %s"), *It.Key(), *It.Value())
1066 Если (UnsupportedUnitTests.Num() > 0)
1068   Вызывает STATUS_LOG(ELogType::StatusImportant, TEXT(""))
1071 Вызывает UnsupportedUnitTests.Empty()
1075 Объявляет — TArray<FString> AbortList;
1076 Объявляет — TArray<UUnitTest*> UnfinishedUnitTests;
1078 Перебор — for (UUnitTest* CurUnitTest : FinishedUnitTests)
1080   Если (CurUnitTest->bAborted)
1082     Вызывает AbortList.Add(CurUnitTest->GetUnitTestName())
1086 Цикл — for (int32 AbortIdx=0; AbortIdx<AbortList.Num(); AbortIdx++)
1088   Объявляет — FString CurAbort = AbortList[AbortIdx];
1089   Объявляет — uint8 NumberOfAborts = 1;
1092   Цикл — for (int32 DupeIdx=AbortList.Num()-1; DupeIdx>AbortIdx; DupeIdx--)
1094     Если (CurAbort == AbortList[DupeIdx])
1096       Операция — NumberOfAborts++
1097       Вызывает AbortList.RemoveAt(DupeIdx)
1105   Объявляет — UUnitTest* UnfinishedTest = NULL;
1107   Объявляет — bool bUnitTestCompleted = false;
1109   Перебор — for (UUnitTest* CurUnitTest : FinishedUnitTests)
1111     Если (CurUnitTest->GetUnitTestName() == CurAbort)
1113       Записывает в UnfinishedTest значение CurUnitTest
1115       Если (!CurUnitTest->bAborted)
1117         Записывает в bUnitTestCompleted значение true
1118         Выходит из ближайшего цикла или switch — break;
1123   Если (!bUnitTestCompleted)
1125     Вызывает UnfinishedUnitTests.Add(UnfinishedTest)
1129   Объявляет — FString AbortMsg;
1131   Если (NumberOfAborts == 1)
1133     Записывает в AbortMsg значение FString::Printf(TEXT("%s: Aborted."), *CurAbort)
1135   Иначе
1137     Записывает в AbortMsg значение FString::Printf(TEXT("%s: Aborted ('%i' times)."), *CurAbort, NumberOfAborts)
1140   Если (bUnitTestCompleted)
1142     Вызывает STATUS_LOG(ELogType::StatusWarning | ELogType::StyleBold, TEXT("%s"), *AbortMsg)
1144   Иначе
1146     Обновляет AbortMsg операцией += с TEXT(" Failed to successfully retry unit test after aborting.")
1148     Вызывает STATUS_LOG(ELogType::StatusWarning | ELogType::StyleBold | ELogType::StyleItalic, TEXT("%s"), *AbortMsg)
1153 Если (AbortList.Num() > 0 || UnfinishedUnitTests.Num() > 0)
1155   Вызывает STATUS_LOG(ELogType::StatusImportant, TEXT(""))
1156   Вызывает STATUS_LOG(ELogType::StatusImportant, TEXT(""))
1160 Объявляет — auto StatusPrintResult = [&](UUnitTest* CurUnitTest, bool bUnfinished) { if (!CurUnitTest->bAborted || bUnfinished) { STATUS_SET_COLOR(FLinearColor(0.25f, 0.25f, 0.25f)); STATUS_LOG(ELogType::StatusImportant | ELogType::StatusAutomation | ELogType::StyleBold | ELogType::StyleUnderline, TEXT("%s:"), *CurUnitTest->GetUnitTestName()); STATUS_RESET_COLOR(); // Print out the main result header PrintUnitTestResult(CurUnitTest, true, bUnfinished); // Now print out the full event history bool bHistoryContainsImportant = CurUnitTest->StatusLogSummary.ContainsByPredicate( [](const TSharedPtr<FUnitStatusLog>& CurEntry) { return ((CurEntry->LogType & ELogType::StatusImportant) == ELogType::StatusImportant); }); if (bHistoryContainsImportant) { STATUS_LOG(ELogType::StatusImportant, TEXT("  - Log summary:")); } else { STATUS_LOG(ELogType::StatusVerbose, TEXT("  - Log summary:")); } for (auto CurStatusLog : CurUnitTest->StatusLogSummary) { STATUS_LOG(CurStatusLog->LogType, TEXT("      %s"), *CurStatusLog->LogLine); } STATUS_LOG(ELogType::StatusImportant, TEXT("")); } };
1204 Перебор — for (UUnitTest* CurUnitTest : FinishedUnitTests)
1206   Вызывает StatusPrintResult(CurUnitTest, false)
1209 Перебор — for (UUnitTest* CurUnitTest : UnfinishedUnitTests)
1211   Вызывает StatusPrintResult(CurUnitTest, true)
```

<a id="sym-536028"></a>

## MSVC_PRAGMA::__anon4a57a0ff0702

Plugins/NetcodeUnitTest/NetcodeUnitTest/Source/NetcodeUnitTest/Private/UnitTestManager.cpp, строка 1162 · function

```
MSVC_PRAGMA::__anon4a57a0ff0702(UUnitTest* CurUnitTest, bool bUnfinished)
```

Лямбда AST · строки 1162–1202

```
1161 Захват лямбды — [&]
1163 Если (!CurUnitTest->bAborted || bUnfinished)
1165   Вызывает STATUS_SET_COLOR(FLinearColor(0.25f, 0.25f, 0.25f))
1167   Вызывает STATUS_LOG(ELogType::StatusImportant | ELogType::StatusAutomation | ELogType::StyleBold | ELogType::StyleUnderline, TEXT("%s:"), *CurUnitTest->GetUnitTestName())
1170   Вызывает STATUS_RESET_COLOR()
1174   Вызывает PrintUnitTestResult(CurUnitTest, true, bUnfinished)
1178   Объявляет — bool bHistoryContainsImportant = CurUnitTest->StatusLogSummary.ContainsByPredicate( [](const TSharedPtr<FUnitStatusLog>& CurEntry) { return ((CurEntry->LogType & ELogType::StatusImportant) == ELogType::StatusImportant); });
1185   Если (bHistoryContainsImportant)
1187     Вызывает STATUS_LOG(ELogType::StatusImportant, TEXT("  - Log summary:"))
1189   Иначе
1191     Вызывает STATUS_LOG(ELogType::StatusVerbose, TEXT("  - Log summary:"))
1194   Перебор — for (auto CurStatusLog : CurUnitTest->StatusLogSummary)
1196     Вызывает STATUS_LOG(CurStatusLog->LogType, TEXT("      %s"), *CurStatusLog->LogLine)
1200   Вызывает STATUS_LOG(ELogType::StatusImportant, TEXT(""))
```

<a id="sym-536029"></a>

## MSVC_PRAGMA::__anon4a57a0ff0702::__anon4a57a0ff0802

Plugins/NetcodeUnitTest/NetcodeUnitTest/Source/NetcodeUnitTest/Private/UnitTestManager.cpp, строка 1180 · function

```
MSVC_PRAGMA::__anon4a57a0ff0702::__anon4a57a0ff0802(const TSharedPtr<FUnitStatusLog>& CurEntry)
```

Лямбда AST · строки 1180–1182

```
1179 Захват лямбды — []
1181 Возвращает ((CurEntry->LogType & ELogType::StatusImportant) == ELogType::StatusImportant)
```

<a id="sym-536030"></a>

## UUnitTestManager::OpenUnitTestLogWindow

Plugins/NetcodeUnitTest/NetcodeUnitTest/Source/NetcodeUnitTest/Private/UnitTestManager.cpp, строка 1216 · function

```
void UUnitTestManager::OpenUnitTestLogWindow(UUnitTest * InUnitTest)
```

AST · строки 1216–1241

```
1218 Если (LogWindowManager != NULL)
1220   Записывает в InUnitTest->LogWindow значение LogWindowManager->CreateLogWindow(InUnitTest->GetUnitTestName(), InUnitTest->GetExpectedLogTypes())
1221   Объявляет — TSharedPtr<SLogWidget> CurLogWidget = (InUnitTest->LogWindow.IsValid() ? InUnitTest->LogWindow->LogWidget : NULL);
1223   Если (CurLogWidget.IsValid())
1226     Вызывает InUnitTest->GetCommandContextList(CurLogWidget->ConsoleContextList, CurLogWidget->DefaultConsoleContext)
1228     Вызывает CurLogWidget->OnConsoleCommand.BindUObject(InUnitTest, &UUnitTest::NotifyConsoleCommandRequest)
1229     Вызывает CurLogWidget->OnDeveloperClicked.BindUObject(InUnitTest, &UUnitTest::NotifyDeveloperModeRequest)
1232     Объявляет — UProcessUnitTest* CurProcUnitTest = Cast<UProcessUnitTest>(InUnitTest);
1234     Если (CurProcUnitTest != NULL)
1236       Вызывает CurLogWidget->OnSuspendClicked.BindUObject(CurProcUnitTest, &UProcessUnitTest::NotifySuspendRequest)
1237       Вызывает CurProcUnitTest->OnSuspendStateChange.BindSP(CurLogWidget.Get(), &SLogWidget::OnSuspendStateChanged)
```

<a id="sym-536031"></a>

## UUnitTestManager::OpenStatusWindow

Plugins/NetcodeUnitTest/NetcodeUnitTest/Source/NetcodeUnitTest/Private/UnitTestManager.cpp, строка 1243 · function

```
void UUnitTestManager::OpenStatusWindow()
```

AST · строки 1243–1285

```
1245 Если (!StatusWindow.IsValid() && LogWindowManager != NULL)
1247   Записывает в StatusWindow значение LogWindowManager->CreateLogWindow(TEXT("Unit Test Status"), ELogType::None, true)
1249   Объявляет — TSharedPtr<SLogWidget> CurLogWidget = (StatusWindow.IsValid() ? StatusWindow->LogWidget : NULL);
1251   Если (CurLogWidget.IsValid())
1254     Вызывает CurLogWidget->OnConsoleCommand.BindLambda( [&](FString CommandContext, FString Command) { bool bSuccess = false; // @todo #JohnBReview: Revisit this - doesn't STATUS_LOG on its own (>not< STATUS_LOG_BASE),
					//				already output to log? Don't think the extra code here is needed. // Need an output device redirector, to send console command log output to both GLog and unit test status log, // and need the 'dynamic' device, to implement a custom output device, which does the unit test status log output FOutputDeviceRedirector LogSplitter; FDynamicOutputDevice StatusLogOutput; StatusLogOutput.OnSerialize.AddStatic( [](const TCHAR* V, ELogVerbosity::Type Verbosity, const FName& Category) { FString LogLine = FOutputDeviceHelper::FormatLogLine(Verbosity, Category, V); STATUS_LOG_BASE(ELogType::OriginConsole, TEXT("%s"), *LogLine); }); LogSplitter.AddOutputDevice(GLog); LogSplitter.AddOutputDevice(&StatusLogOutput); bSuccess = GEngine->Exec(NULL, *Command, LogSplitter); return bSuccess; })
```

<a id="sym-536032"></a>

## UUnitTestManager::OpenStatusWindow::__anon4a57a0ff0902

Plugins/NetcodeUnitTest/NetcodeUnitTest/Source/NetcodeUnitTest/Private/UnitTestManager.cpp, строка 1256 · function

```
UUnitTestManager::OpenStatusWindow::__anon4a57a0ff0902(FString CommandContext, FString Command)
```

Лямбда AST · строки 1256–1282

```
1255 Захват лямбды — [&]
1257 Объявляет — bool bSuccess = false;
1264 Объявляет — FOutputDeviceRedirector LogSplitter;
1265 Объявляет — FDynamicOutputDevice StatusLogOutput;
1267 Вызывает StatusLogOutput.OnSerialize.AddStatic( [](const TCHAR* V, ELogVerbosity::Type Verbosity, const FName& Category) { FString LogLine = FOutputDeviceHelper::FormatLogLine(Verbosity, Category, V); STATUS_LOG_BASE(ELogType::OriginConsole, TEXT("%s"), *LogLine); })
1276 Вызывает LogSplitter.AddOutputDevice(GLog)
1277 Вызывает LogSplitter.AddOutputDevice(&StatusLogOutput)
1279 Записывает в bSuccess значение GEngine->Exec(NULL, *Command, LogSplitter)
1281 Возвращает bSuccess
```

<a id="sym-536033"></a>

## UUnitTestManager::OpenStatusWindow::__anon4a57a0ff0902::__anon4a57a0ff0a02

Plugins/NetcodeUnitTest/NetcodeUnitTest/Source/NetcodeUnitTest/Private/UnitTestManager.cpp, строка 1269 · function

```
UUnitTestManager::OpenStatusWindow::__anon4a57a0ff0902::__anon4a57a0ff0a02(const TCHAR* V, ELogVerbosity::Type Verbosity, const FName& Category)
```

Лямбда AST · строки 1269–1273

```
1268 Захват лямбды — []
1270 Объявляет — FString LogLine = FOutputDeviceHelper::FormatLogLine(Verbosity, Category, V);
1272 Вызывает STATUS_LOG_BASE(ELogType::OriginConsole, TEXT("%s"), *LogLine)
```

<a id="sym-536034"></a>

## UUnitTestManager::Tick

Plugins/NetcodeUnitTest/NetcodeUnitTest/Source/NetcodeUnitTest/Private/UnitTestManager.cpp, строка 1288 · function

```
void UUnitTestManager::Tick(float DeltaTime)
```

AST · строки 1288–1469

```
1292 Объявляет — TArray<UUnitTest*> ActiveUnitTestsCopy(ActiveUnitTests);
1294 Объявляет — double CurTime = FPlatformTime::Seconds();
1295 Объявляет — const double NetTickInterval = 1.0 / 60.0;
1297 Перебор — for (UUnitTest* CurUnitTest : ActiveUnitTestsCopy)
1299   Если (IsValid(CurUnitTest))
1301     Если (CurUnitTest->IsTickable())
1303       Вызывает UNIT_EVENT_BEGIN(CurUnitTest)
1305       Вызывает CurUnitTest->UnitTick(DeltaTime)
1307       Если ((CurTime - CurUnitTest->LastNetTick) > NetTickInterval)
1309         Вызывает CurUnitTest->NetTick()
1310         Записывает в CurUnitTest->LastNetTick значение CurTime
1313       Вызывает CurUnitTest->PostUnitTick(DeltaTime)
1315       Операция — UNIT_EVENT_END
1318     Вызывает CurUnitTest->TickIsComplete(DeltaTime)
1322 Вызывает ActiveUnitTestsCopy.Empty()
1327 Вызывает PollUnitTestQueue()
1331 Если (FinishedUnitTests.Num() > 0 && ActiveUnitTests.Num() == 0 && PendingUnitTests.Num() == 0)
1333   Вызывает PrintFinalSummary()
1337   Перебор — for (UUnitTest* CurUnitTest : FinishedUnitTests)
1339     Вызывает CurUnitTest->MarkAsGarbage()
1342   Вызывает FinishedUnitTests.Empty()
1347 Объявляет — SIZE_T TotalPhysicalMem = 0;
1348 Объявляет — SIZE_T UsedPhysicalMem = 0;
1349 Объявляет — SIZE_T MaxPhysicalMem = 0;
1351 Записывает в TotalPhysicalMem значение FPlatformMemory::GetConstants().TotalPhysical
1352 Записывает в UsedPhysicalMem значение TotalPhysicalMem - FPlatformMemory::GetStats().AvailablePhysical
1353 Записывает в MaxPhysicalMem значение ((TotalPhysicalMem / (SIZE_T)100) * (SIZE_T)AutoCloseMemoryPercent)
1358 Если (MemoryTickCountdown > 0)
1360   Операция — --MemoryTickCountdown
1362   Если (UsedPhysicalMem > MemoryUsageUponCountdown)
1364     Записывает в MemoryTickCountdown значение 0
1368 Если (ActiveUnitTests.Num() > 0 && MemoryTickCountdown <= 0 && UsedPhysicalMem > MaxPhysicalMem)
1370   Объявляет — SIZE_T MemOvershoot = UsedPhysicalMem - MaxPhysicalMem;
1372   Вызывает STATUS_LOG(ELogType::StatusImportant | ELogType::StyleBold | ELogType::StyleItalic, TEXT("Unit test system memory limit exceeded (Used: %lluMB, Limit: %lluMB), closing some unit tests"), (UsedPhysicalMem / 1048576), (MaxPhysicalMem / 1048576))
1378   Записывает в MemoryTickCountdown значение 10
1379   Записывает в MemoryUsageUponCountdown значение UsedPhysicalMem
1381   Записывает в LastMemoryLimitHit значение FPlatformTime::Seconds()
1384   Цикл — for (int32 i=ActiveUnitTests.Num()-1; i>=0; i--)
1386     Объявляет — UUnitTest* CurUnitTest = ActiveUnitTests[i].Get();
1387     Объявляет — SIZE_T CurMemUsage = CurUnitTest->CurrentMemoryUsage;
1391     Объявляет — UClass* UnitTestClass = CurUnitTest->GetClass();
1393     Вызывает CurUnitTest->AbortUnitTest()
1394     Записывает в CurUnitTest значение NULL
1397     Если (bAllowRequeuingUnitTests)
1399       Объявляет — bool bAllowRequeue = true;
1402       Если (MaxAutoCloseCount > 0)
1404         Объявляет — uint8 CloseCount = 0;
1406         Перебор — for (UUnitTest* CurFinished : FinishedUnitTests)
1408           Если (CurFinished->bAborted && CurFinished->GetClass() == UnitTestClass)
1410             Операция — CloseCount++
1414         Если (CloseCount >= MaxAutoCloseCount)
1416           Вызывает STATUS_LOG(ELogType::StatusWarning | ELogType::StyleBold, TEXT("Unit Test '%s' was aborted more than the maximum of '%i' times, and can't be re-queued."), *GetDefault<UUnitTest>(UnitTestClass)->GetUnitTestName(), MaxAutoCloseCount)
1420           Записывает в bAllowRequeue значение false
1424       Если (bAllowRequeue)
1426         Вызывает QueueUnitTest(UnitTestClass, true)
1432     Если (CurMemUsage < MemOvershoot)
1434       Обновляет MemOvershoot операцией -= с CurMemUsage
1436     Иначе
1438       Выходит из ближайшего цикла или switch — break;
1445 Объявляет — static double LastStatusDump = 0.0;
1446 Объявляет — static bool bResetTimer = true;
1448 Если (ActiveUnitTests.Num() > 0 || PendingUnitTests.Num() > 0)
1450   Объявляет — double CurSeconds = FPlatformTime::Seconds();
1452   Если (bResetTimer)
1454     Записывает в bResetTimer значение false
1455     Записывает в LastStatusDump значение CurSeconds
1457   Иначе
1457     Если (CurSeconds - LastStatusDump > 10.0)
1459       Записывает в LastStatusDump значение CurSeconds
1461       Вызывает DumpStatus()
1465 Иначе
1467   Записывает в bResetTimer значение true
```

<a id="sym-536035"></a>

## UUnitTestManager::Exec

Plugins/NetcodeUnitTest/NetcodeUnitTest/Source/NetcodeUnitTest/Private/UnitTestManager.cpp, строка 1472 · function

```
bool UUnitTestManager::Exec(UWorld * InWorld,const TCHAR * Cmd,FOutputDevice & Ar)
```

AST с фрагментами · строки 1472–1830

```
1474 Объявляет — bool bReturnVal = true;
1480 Объявляет — FString UnitTestName = FParse::Token(Cmd, false);
1481 Объявляет — bool bValidUnitTestName = false;
1489 Объявляет — TArray<UUnitTest*> UnitTestClassDefaults;
1491 Вызывает NUTUtil::GetUnitTestClassDefList(UnitTestClassDefaults)
1495 Цикл — for (int i=0; i<UnitTestClassDefaults.Num(); i++)
1497   Если (UnitTestClassDefaults[i]->GetUnitTestDate() == FDateTime::MinValue())
1499     Вызывает Ar.Logf(TEXT("ERROR: Unit Test '%s' (%s) does not have a date set!!!! A date must be added to every unit test!"), *UnitTestClassDefaults[i]->GetUnitTestName(), *UnitTestClassDefaults[i]->GetClass()->GetName())
1506 Объявляет — TArray<UPackage*> PackageList;
1507 Объявляет — UNUTGlobals& NUTGlobals = UNUTGlobals::Get();
1509 Перебор — for (UUnitTest* CurUnitTest : UnitTestClassDefaults)
1511   Вызывает PackageList.AddUnique(CurUnitTest->GetClass()->GetOutermost())
1514 Перебор — for (UPackage* CurPackage : PackageList)
1516   Объявляет — FString CurModuleName = NUTUtil::GetPackageModule(CurPackage);
1518   Если (!NUTGlobals.UnitTestModules.Contains(CurModuleName))
1520     Вызывает STATUS_LOG(ELogType::StatusWarning, TEXT("Unit Test Package '%s' does not implement FNUTModuleInterface! This is required for Hot Reload support."), *CurModuleName)
1527 Объявляет — auto FindUnitTestByWorld = [&InWorld](const UUnitTest* InElement) { const UClientUnitTest* CurUnitTest = Cast<UClientUnitTest>(InElement); UMinimalClient* CurMinClient = (CurUnitTest != nullptr ? CurUnitTest->MinClient.Get() : nullptr); return InWorld != nullptr && CurMinClient != nullptr && CurMinClient->GetUnitWorld() == InWorld; };
1536 Объявляет — auto FindUnitTestByLog = [](const UUnitTest* InElement) { return InElement == GActiveLogInterface; };
1543 Если (UnitTestName == TEXT("status"))
1545   Вызывает DumpStatus(true)
1547   Записывает в bValidUnitTestName значение true
1549 Иначе
1549   Если (UnitTestName == TEXT("detector"))
1551     Объявляет — FString DetectorClass = FParse::Token(Cmd, false);
1553     Если (DetectorClass == TEXT("FFrameProfiler"))
1555       Ветка препроцессора — #if STATS
1556         Объявляет — FString TargetEvent = FParse::Token(Cmd, false);
1557         Объявляет — int32 FramePercentThreshold = FCString::Atoi(*FParse::Token(Cmd, false));
1559         Если (!TargetEvent.IsEmpty() && FramePercentThreshold > 0)
1561           Объявляет — FFrameProfiler* NewProfiler = new FFrameProfiler(FName(*TargetEvent), FramePercentThreshold);
1562           Вызывает NewProfiler->Start()
1566         Иначе
1568           Вызывает UE_LOGF(LogUnitTest, Log, "TargetEvent (%ls) must be set and FramePercentThreshold (%u) must be non-zero", *TargetEvent, FramePercentThreshold)
1571         Ветка препроцессора — #else
1572           Вызывает UE_LOGF(LogUnitTest, Log, "Can't use FFrameProfiler, stats not enable during compile.")
1575     Иначе
1577       Вызывает UE_LOGF(LogUnitTest, Log, "Unknown detector class '%ls'", *DetectorClass)
1580     Записывает в bValidUnitTestName значение true
1583   Иначе
1583     Если (UnitTestName == TEXT("abort"))
1585       Объявляет — TObjectPtr<UUnitTest>* UnitTestRef = (InWorld != nullptr ? ActiveUnitTests.FindByPredicate(FindUnitTestByWorld) : ActiveUnitTests.FindByPredicate(FindUnitTestByLog));
1588       Объявляет — UUnitTest* AbortUnitTest = (UnitTestRef ? UnitTestRef->Get() : nullptr);
1590       Если (AbortUnitTest != nullptr)
1592         Вызывает AbortUnitTest->AbortUnitTest()
1594       Иначе
1596         Вызывает UE_LOGF(LogUnitTest, Log, "Unit test abort command, must be called within a specific unit test window.")
1599       Записывает в bValidUnitTestName значение true
1602     Иначе
1602       Если (UnitTestName == TEXT("restart"))
1604         Объявляет — TObjectPtr<UUnitTest>* UnitTestRef = (InWorld != nullptr ? ActiveUnitTests.FindByPredicate(FindUnitTestByWorld) : ActiveUnitTests.FindByPredicate(FindUnitTestByLog));
1607         Объявляет — UUnitTest* RestartUnitTest = (UnitTestRef ? UnitTestRef->Get() : nullptr);
1609         Если (RestartUnitTest != nullptr)
1611           Если (RestartUnitTest->CanResetUnitTest())
1614             Вызывает RestartUnitTest->ResetUnitTest()
1616             Если (UUnitTest::UnitEnv != nullptr)
1618               Записывает в UUnitTest::UnitEnv->UnitTest значение RestartUnitTest
1620               Объявляет — double OldStartTime = RestartUnitTest->StartTime;
1623               Записывает в RestartUnitTest->StartTime значение 0.0
1625               Вызывает RestartUnitTest->InitializeEnvironmentSettings()
1627               Записывает в RestartUnitTest->StartTime значение OldStartTime
1629               Записывает в UUnitTest::UnitEnv->UnitTest значение nullptr
1632             Если (RestartUnitTest->StartUnitTest())
1634               Вызывает STATUS_LOG(ELogType::StatusImportant, TEXT("Started unit test '%s'"), *RestartUnitTest->GetUnitTestName())
1636             Иначе
1638               Вызывает STATUS_LOG(ELogType::StatusError | ELogType::StyleBold, TEXT("Failed to kickoff unit test '%s'"), *RestartUnitTest->GetUnitTestName())
1642           Иначе
1644             Вызывает UE_LOGF(LogUnitTest, Log, "Unit test does not support resetting, can't restart unit test.")
1647         Иначе
1649           Вызывает UE_LOGF(LogUnitTest, Log, "Unit test restart command, must be called within a specific unit test window.")
1652         Записывает в bValidUnitTestName значение true
1655       Иначе
1655         Если (UnitTestName == TEXT("debug"))
1657           Объявляет — TObjectPtr<UUnitTest>* TargetUnitTestRef = (InWorld != nullptr ? ActiveUnitTests.FindByPredicate( [&InWorld](const UUnitTest* InElement) { auto CurUnitTest = Cast<UClientUnitTest>(InElement); UMinimalClient* CurMinClient = (CurUnitTest != nullptr ? CurUnitTest->MinClient : nullptr); return CurMinClient != nullptr && CurMinClient->GetUnitWorld() == InWorld; }) : nullptr);
1667           Объявляет — UClientUnitTest* TargetUnitTest = (TargetUnitTestRef ? Cast<UClientUnitTest>(TargetUnitTestRef->Get()) : nullptr);
1671           Если (TargetUnitTest == nullptr && GActiveLogInterface != nullptr)
1673             Записывает в TargetUnitTest значение Cast<UClientUnitTest>(GActiveLogInterface->GetUnitTest())
1676           Если (TargetUnitTest != nullptr)
1678             Если (FParse::Command(&Cmd, TEXT("Requirements")))
1680               Объявляет — EUnitTestFlags RequirementsFlags = (TargetUnitTest->UnitTestFlags & EUnitTestFlags::RequirementsMask);
1681               Объявляет — EUnitTestFlags MetRequirements = TargetUnitTest->GetMetRequirements();
1684               Объявляет — FString RequiredBits = TEXT("");
1685               Объявляет — FString MetBits = TEXT("");
1686               Объявляет — FString FailBits = TEXT("");
1687               Объявляет — TArray<FString> FlagResults;
1688               Объявляет — EUnitTestFlags FirstFlag = (EUnitTestFlags)(1UL << (31 - FMath::CountLeadingZeros((uint32)EUnitTestFlags::RequirementsMask)));
1691               Цикл — for (EUnitTestFlags CurFlag=FirstFlag; !!(CurFlag & EUnitTestFlags::RequirementsMask); CurFlag = (EUnitTestFlags)((uint32)CurFlag >> 1))
1694                 Объявляет — bool bCurFlagReq = !!(CurFlag & RequirementsFlags);
1695                 Объявляет — bool bCurFlagSet = !!(CurFlag & MetRequirements);
1697                 Обновляет RequiredBits операцией += с (bCurFlagReq ? TEXT("1") : TEXT("0"))
1698                 Обновляет MetBits операцией += с (bCurFlagSet ? TEXT("1") : TEXT("0"))
1699                 Обновляет FailBits операцией += с ((bCurFlagReq && !bCurFlagSet) ? TEXT("1") : TEXT("0"))
1701                 Вызывает FlagResults.Add(FString::Printf(TEXT(" - %s: Required: %i, Set: %i, Failed: %i"), *GetUnitTestFlagName(CurFlag), (uint32)bCurFlagReq, (uint32)bCurFlagSet, (uint32)(bCurFlagReq && !bCurFlagSet)))
1705               Вызывает Ar.Logf(TEXT("Requirements flags for unit test '%s': Required: %s, Set: %s, Failed: %s"), *TargetUnitTest->GetUnitTestName(), *RequiredBits, *MetBits, *FailBits)
1708               Перебор — for (auto CurResult : FlagResults)
1710                 Вызывает Ar.Log(*CurResult)
1713             Иначе
1713               Если (FParse::Command(&Cmd, TEXT("ForceReady")))
1715                 Если (TargetUnitTest != nullptr && !!(TargetUnitTest->UnitTestFlags & EUnitTestFlags::LaunchServer) && TargetUnitTest->ServerHandle.IsValid() && TargetUnitTest->UnitPC == nullptr)
1718                   Вызывает Ar.Logf(TEXT("Forcing unit test '%s' as ready to connect client."), *TargetUnitTest->GetUnitTestName())
1720                   Вызывает TargetUnitTest->ConnectMinimalClient()
1723               Иначе
1723                 Если (FParse::Command(&Cmd, TEXT("Disconnect")))
1725                   Объявляет — UNetConnection* UnitConn = (TargetUnitTest != nullptr && TargetUnitTest->MinClient != nullptr ? TargetUnitTest->MinClient->GetConn() : nullptr);
1728                   Если (UnitConn != nullptr)
1730                     Вызывает Ar.Logf(TEXT("Forcing unit test '%s' to disconnect."), *TargetUnitTest->GetUnitTestName())
1732                     Вызывает UnitConn->Close()
1736           Иначе
1738             Вызывает UE_LOGF(LogUnitTest, Log, "Unit test 'debug' command, must be called from within a specific unit test window.")
1741           Записывает в bValidUnitTestName значение true
1743         Иначе
1743           Если (UnitTestName == TEXT("all"))
1746             Если (FParse::Param(FCommandLine::Get(), TEXT("ForceLogFlush")))
1748               Вызывает UE_LOGF(LogUnitTest, Warning, "DO NOT USE -FORCELOGFLUSH ALONGSIDE 'UnitTest All' - IT KILLS PERFORMANCE.")
1752             Записывает в bAllowRequeuingUnitTests значение true
1754             Цикл — for (int i=0; i<UnitTestClassDefaults.Num(); i++)
1756               Если (!UnitTestClassDefaults[i]->bWorkInProgress && !UnitTestClassDefaults[i]->bObsolete)
1758                 Если (!QueueUnitTest(UnitTestClassDefaults[i]->GetClass()))
1760                   Вызывает Ar.Logf(TEXT("Failed to add unit test '%s' to queue"), *UnitTestClassDefaults[i]->GetUnitTestName())
1766             Вызывает PollUnitTestQueue()
1768             Записывает в bValidUnitTestName значение true
1770           Иначе
1770             Если (UnitTestName.Len() > 0)
1772               Объявляет — UClass* CurUnitTestClass = NULL;
1774               Цикл — for (int i=0; i<UnitTestClassDefaults.Num(); i++)
1776                 Объявляет — UUnitTest* CurDefault = UnitTestClassDefaults[i];
1778                 Если (CurDefault->GetUnitTestName() == UnitTestName)
1780                   Записывает в CurUnitTestClass значение UnitTestClassDefaults[i]->GetClass()
1781                   Выходит из ближайшего цикла или switch — break;
1785               Записывает в bValidUnitTestName значение CurUnitTestClass != NULL
1787               Если (bValidUnitTestName && QueueUnitTest(CurUnitTestClass))
1790                 Записывает в bAllowRequeuingUnitTests значение false
1793                 Вызывает PollUnitTestQueue()
1795               Иначе
1797                 Вызывает Ar.Logf(TEXT("Failed to add unit test '%s' to queue"), *UnitTestName)
1802 Если (!bValidUnitTestName)
1804   Вызывает Ar.Logf(TEXT("Could not find unit test '%s', listing all unit tests:"), *UnitTestName)
1805   Вызывает Ar.Logf(TEXT("- 'status': Lists status of all currently running unit tests"))
1806   Вызывает Ar.Logf(TEXT("- 'all': Executes all unit tests at once"))
1809   Вызывает NUTUtil::SortUnitTestClassDefList(UnitTestClassDefaults)
1812   Объявляет — FString LastType;
1814   Цикл — for (int i=0; i<UnitTestClassDefaults.Num(); i++)
1816     Объявляет — FString CurType = UnitTestClassDefaults[i]->GetUnitTestType();
1818     Если (LastType != CurType)
1820       Вызывает Ar.Logf(TEXT("- '%s' unit tests:"), *CurType)
1822       Записывает в LastType значение CurType
1825     Вызывает Ar.Logf(TEXT("     - %s"), *UnitTestClassDefaults[i]->GetUnitTestName())
1829 Возвращает bReturnVal
```

<a id="sym-536036"></a>

## UUnitTestManager::Exec::__anon4a57a0ff0b02

Plugins/NetcodeUnitTest/NetcodeUnitTest/Source/NetcodeUnitTest/Private/UnitTestManager.cpp, строка 1529 · function

```
UUnitTestManager::Exec::__anon4a57a0ff0b02(const UUnitTest* InElement)
```

Лямбда AST · строки 1529–1534

```
1528 Захват лямбды — [&InWorld]
1530 Объявляет — const UClientUnitTest* CurUnitTest = Cast<UClientUnitTest>(InElement);
1531 Объявляет — UMinimalClient* CurMinClient = (CurUnitTest != nullptr ? CurUnitTest->MinClient.Get() : nullptr);
1533 Возвращает InWorld != nullptr && CurMinClient != nullptr && CurMinClient->GetUnitWorld() == InWorld
```

<a id="sym-536037"></a>

## UUnitTestManager::Exec::__anon4a57a0ff0c02

Plugins/NetcodeUnitTest/NetcodeUnitTest/Source/NetcodeUnitTest/Private/UnitTestManager.cpp, строка 1538 · function

```
UUnitTestManager::Exec::__anon4a57a0ff0c02(const UUnitTest* InElement)
```

Лямбда AST · строки 1538–1540

```
1537 Захват лямбды — []
1539 Возвращает InElement == GActiveLogInterface
```

<a id="sym-536038"></a>

## UUnitTestManager::Exec::__anon4a57a0ff0d02

Plugins/NetcodeUnitTest/NetcodeUnitTest/Source/NetcodeUnitTest/Private/UnitTestManager.cpp, строка 1659 · function

```
UUnitTestManager::Exec::__anon4a57a0ff0d02(const UUnitTest* InElement)
```

Лямбда AST · строки 1659–1664

```
1658 Захват лямбды — [&InWorld]
1660 Объявляет — auto CurUnitTest = Cast<UClientUnitTest>(InElement);
1661 Объявляет — UMinimalClient* CurMinClient = (CurUnitTest != nullptr ? CurUnitTest->MinClient : nullptr);
1663 Возвращает CurMinClient != nullptr && CurMinClient->GetUnitWorld() == InWorld
```

<a id="sym-536039"></a>

## UUnitTestManager::Serialize

Plugins/NetcodeUnitTest/NetcodeUnitTest/Source/NetcodeUnitTest/Private/UnitTestManager.cpp, строка 1833 · function

```
void UUnitTestManager::Serialize(const TCHAR * Data,ELogVerbosity::Type Verbosity,const class FName & Category)
```

AST · строки 1833–2067

```
1835 Если (bStatusLog)
1837   Если (StatusLog.IsValid())
1839     Вызывает StatusLog.Get()->Serialize(Data, Verbosity, NAME_None)
1842   Если (StatusWindow.IsValid())
1844     Объявляет — TSharedPtr<SLogWidget>& LogWidget = StatusWindow->LogWidget;
1846     Если (LogWidget.IsValid())
1848       Объявляет — ELogType CurLogType = ELogType::Local | GActiveLogTypeFlags;
1849       Объявляет — bool bSetTypeColor = false;
1853       Если (!StatusColor.IsColorSpecified())
1855         Записывает в bSetTypeColor значение true
1857         Если ((CurLogType & ELogType::StatusError) == ELogType::StatusError)
1859           Вызывает SetStatusColor(FLinearColor(1.f, 0.f, 0.f))
1861         Иначе
1861           Если ((CurLogType & ELogType::StatusWarning) == ELogType::StatusWarning)
1863             Вызывает SetStatusColor(FLinearColor(1.f, 1.f, 0.f))
1865           Иначе
1865             Если ((CurLogType & ELogType::StatusAdvanced) == ELogType::StatusAdvanced || (CurLogType & ELogType::StatusVerbose) == ELogType::StatusVerbose)
1868               Вызывает SetStatusColor(FLinearColor(0.25f, 0.25f, 0.25f))
1870             Иначе
1872               Записывает в bSetTypeColor значение false
1877       Объявляет — FString* LogLine = nullptr;
1878       Объявляет — UUnitTest* CurLogUnitTest = nullptr;
1880       Если (GActiveLogInterface != nullptr)
1883         Вызывает GActiveLogInterface->NotifyStatusLog(CurLogType, Data)
1885         Записывает в CurLogUnitTest значение GActiveLogInterface->GetUnitTest()
1888       Если (CurLogUnitTest != nullptr)
1890         Записывает в LogLine значение new FString(FString::Printf(TEXT("%s: %s"), *CurLogUnitTest->GetUnitTestName(), Data))
1892       Иначе
1894         Записывает в LogLine значение new FString(Data)
1897       Объявляет — TSharedRef<FString> LogLineRef = MakeShareable(LogLine);
1898       Объявляет — bool bRequestFocus = !!(CurLogType & ELogType::FocusMask);
1900       Вызывает LogWidget->AddLine(CurLogType, LogLineRef, StatusColor, bRequestFocus)
1903       Если (bSetTypeColor)
1905         Вызывает SetStatusColor()
1911 Иначе
1911   Если (!(GActiveLogTypeFlags & (ELogType::GlobalStatus | ELogType::OriginVoid)))
1914     Объявляет — static bool bLogSingularCheck = false;
1916     Если (!bLogSingularCheck)
1918       Записывает в bLogSingularCheck значение true
1921       Объявляет — ELogType CurLogType = ELogType::Local | GActiveLogTypeFlags;
1922       Объявляет — FUnitLogInterface* SourceInterface = nullptr;
1925       Если (GActiveReceiveUnitConnection != nullptr)
1927         Обновляет CurLogType операцией |= с ELogType::OriginNet
1929         Если (SourceInterface == nullptr)
1931           Перебор — for (UUnitTest* CurUnitTest : ActiveUnitTests)
1933             Если (CurUnitTest->IsConnectionLogSource(GActiveReceiveUnitConnection))
1935               Записывает в SourceInterface значение CurUnitTest
1936               Выходит из ближайшего цикла или switch — break;
1943       Если (GActiveLogInterface != nullptr)
1945         Обновляет CurLogType операцией |= с ELogType::OriginUnitTest
1947         Если (SourceInterface == nullptr)
1949           Записывает в SourceInterface значение GActiveLogInterface
1954       Если (GActiveLogEngineEvent != nullptr)
1956         Обновляет CurLogType операцией |= с ELogType::OriginEngine
1958         Если (SourceInterface == nullptr)
1960           Записывает в SourceInterface значение GActiveLogEngineEvent
1965       Если (GActiveLogWorld != nullptr)
1967         Обновляет CurLogType операцией |= с ELogType::OriginEngine
1969         Если (SourceInterface == nullptr)
1971           Перебор — for (UUnitTest* CurUnitTest : ActiveUnitTests)
1973             Объявляет — UClientUnitTest* CurClientUnitTest = Cast<UClientUnitTest>(CurUnitTest);
1974             Объявляет — UMinimalClient* CurMinClient = (CurClientUnitTest != nullptr ? CurClientUnitTest->MinClient.Get() : nullptr);
1976             Если (CurMinClient != nullptr && CurMinClient->GetUnitWorld() == GActiveLogWorld)
1978               Записывает в SourceInterface значение CurUnitTest
1979               Выходит из ближайшего цикла или switch — break;
1987       Если (SourceInterface == nullptr)
1990         Объявляет — UGameEngine* GameEngine = Cast<UGameEngine>(GEngine);
1991         Объявляет — UGameInstance* GameInstance = GameEngine != nullptr ? ToRawPtr(GameEngine->GameInstance) : nullptr;
1992         Объявляет — UGameViewportClient* GameViewport = GameInstance != nullptr ? GameInstance->GetGameViewportClient() : nullptr;
1993         Объявляет — UWorld* BaseWorld = GameViewport != nullptr ? GameViewport->GetWorld() : nullptr;
1995         Если (BaseWorld != nullptr)
1997           Объявляет — FTimerManager& TimerMan = BaseWorld->GetTimerManager();
1998           Объявляет — FTimerHandle CurrentlyExecutingTimer = GET_PRIVATE_REF(FTimerManager, &TimerMan, CurrentlyExecutingTimer);
1999           Объявляет — FTimerData* TimerData = CALL_PROTECTED(FTimerManager, &TimerMan, FindTimer)(CurrentlyExecutingTimer);
2005           Если (TimerData != nullptr)
2007             Объявляет — UObject* TimerObj = nullptr;
2008             Если (FTimerDelegate* TimerDelegate = TimerData->TimerDelegate.VariantDelegate.TryGet<FTimerDelegate>())
2010               Если (TimerDelegate->IsBound())
2012                 Записывает в TimerObj значение TimerDelegate->GetUObject()
2015             Иначе
2015               Если (FTimerDynamicDelegate* TimerDynDelegate = TimerData->TimerDelegate.VariantDelegate.TryGet<FTimerDynamicDelegate>())
2017                 Если (TimerDynDelegate->IsBound())
2019                   Записывает в TimerObj значение TimerDynDelegate->GetUObject()
2023             Если (TimerObj != nullptr)
2025               Перебор — for (UUnitTest* CurUnitTest : ActiveUnitTests)
2027                 Если (CurUnitTest->IsTimerLogSource(TimerObj))
2029                   Записывает в SourceInterface значение CurUnitTest
2030                   Выходит из ближайшего цикла или switch — break;
2039       Если (SourceInterface != nullptr && (CurLogType & ELogType::OriginMask) != ELogType::None)
2042         Объявляет — bool bModuleUnloaded = false;
2043         Объявляет — UNUTGlobals& NUTGlobals = UNUTGlobals::Get();
2045         Если (NUTGlobals.UnloadedModules.Num() > 0)
2047           Объявляет — UUnitTest* CurUnitTest = (ActiveUnitTests.Contains(SourceInterface) ? (UUnitTest*)SourceInterface : nullptr);
2049           Если (CurUnitTest != nullptr)
2051             Объявляет — FString CurModuleName = NUTUtil::GetPackageModule(CurUnitTest->GetClass()->GetOutermost(), false);
2053             Записывает в bModuleUnloaded значение NUTGlobals.UnloadedModules.Contains(CurModuleName)
2057         Если (!bModuleUnloaded)
2059           Вызывает SourceInterface->NotifyLocalLog(CurLogType, Data, Verbosity, Category)
2064       Записывает в bLogSingularCheck значение false
```

<a id="sym-536040"></a>

## UnitTestExec

Plugins/NetcodeUnitTest/NetcodeUnitTest/Source/NetcodeUnitTest/Private/UnitTestManager.cpp, строка 2074 · function

```
bool UnitTestExec(UWorld * InWorld,const TCHAR * Cmd,FOutputDevice & Ar)
```

AST · строки 2074–2445

```
2076 Объявляет — using namespace UE::NUT;
2078 Объявляет — bool bReturnVal = false;
2080 Если (FParse::Command(&Cmd, TEXT("UnitTest")))
2083   Если (GUnitTestManager == NULL)
2085     Вызывает UUnitTestManager::Get()
2088   Если (GUnitTestManager != NULL)
2090     Записывает в bReturnVal значение GUnitTestManager->Exec(InWorld, Cmd, Ar)
2092   Иначе
2094     Вызывает Ar.Logf(TEXT("Failed to execute unit test command '%s', GUnitTestManager == NULL"), Cmd)
2097   Записывает в bReturnVal значение true
2104 Иначе
2104   Если (FParse::Command(&Cmd, TEXT("CleanupUnitTestWorlds")))
2106     Вызывает NUTNet::CleanupUnitTestWorlds()
2108     Записывает в bReturnVal значение true
2144   Иначе
2144     Если (FParse::Command(&Cmd, TEXT("StackTrace")))
2146       Объявляет — FString TraceName;
2148       Если (FParse::Command(&Cmd, TEXT("DumpAll")))
2150         Объявляет — bool bKeepTraceHistory = FParse::Param(Cmd, TEXT("KEEPHISTORY"));
2151         Объявляет — bool bStopTracking = FParse::Param(Cmd, TEXT("STOP"));
2153         Вызывает GTraceManager->DumpAll(bKeepTraceHistory, !bStopTracking)
2155       Иначе
2155         Если (FParse::Token(Cmd, TraceName, true))
2157           Если (FParse::Command(&Cmd, TEXT("Enable")))
2159             Вызывает GTraceManager->Enable(TraceName)
2161           Иначе
2161             Если (FParse::Command(&Cmd, TEXT("Disable")))
2163               Вызывает GTraceManager->Disable(TraceName)
2165             Иначе
2165               Если (FParse::Command(&Cmd, TEXT("Add")))
2167                 Объявляет — bool bLogAdd = FParse::Param(Cmd, TEXT("LOG"));
2168                 Объявляет — bool bDump = FParse::Param(Cmd, TEXT("DUMP"));
2169                 Объявляет — bool bStartDisabled = FParse::Param(Cmd, TEXT("STARTDISABLED"));
2171                 Вызывает GTraceManager->AddTrace(TraceName, bLogAdd, bDump, bStartDisabled)
2173               Иначе
2173                 Если (FParse::Command(&Cmd, TEXT("Dump")))
2175                   Вызывает GTraceManager->Dump(TraceName)
2179                 Иначе
2181                   Вызывает GTraceManager->TraceAndDump(TraceName)
2184         Иначе
2186           Вызывает Ar.Logf(TEXT("Need to specify TraceName, i.e. 'StackTrace TraceName'"))
2189       Записывает в bReturnVal значение true
2218     Иначе
2218       Если (FParse::Command(&Cmd, TEXT("LogTrace")))
2220         Объявляет — FString LogLine = TEXT("NotSet");
2222         Если (FParse::Command(&Cmd, TEXT("Add")) && (LogLine = Cmd).Len() > 0)
2224           Вызывает GLogTrace->AddLogTrace(LogLine, ELogTraceFlags::Full)
2226         Иначе
2226           Если (FParse::Command(&Cmd, TEXT("AddPartial")) && (LogLine = Cmd).Len() > 0)
2228             Вызывает GLogTrace->AddLogTrace(LogLine, ELogTraceFlags::Partial)
2230           Иначе
2230             Если (FParse::Command(&Cmd, TEXT("AddDebug")) && (LogLine = Cmd).Len() > 0)
2232               Вызывает GLogTrace->AddLogTrace(LogLine, ELogTraceFlags::Partial | ELogTraceFlags::Debug)
2234             Иначе
2234               Если (FParse::Command(&Cmd, TEXT("Dump")) && (LogLine = Cmd).Len() > 0)
2236                 Вызывает GLogTrace->ClearLogTrace(LogLine, true)
2238               Иначе
2238                 Если (FParse::Command(&Cmd, TEXT("Clear")) && (LogLine = Cmd).Len() > 0)
2240                   Вызывает GLogTrace->ClearLogTrace(LogLine, false)
2242                 Иначе
2242                   Если (FParse::Command(&Cmd, TEXT("ClearAll")))
2244                     Объявляет — bool bDump = FParse::Param(Cmd, TEXT("DUMP"));
2246                     Вызывает GLogTrace->ClearAll(bDump)
2249                   Иначе
2249                     Если (LogLine.Len() == 0)
2251                       Вызывает Ar.Logf(TEXT("Need to specify a log line for tracing."))
2254         Записывает в bReturnVal значение true
2261       Иначе
2261         Если (FParse::Command(&Cmd, TEXT("LogCommand")))
2263           Объявляет — FString Params;
2265           Если (FParse::Command(&Cmd, TEXT("Add")) && (Params = Cmd).Len() > 0)
2267             Объявляет — FString LogLine;
2268             Объявляет — FString Command;
2270             Если (Params.Split(TEXT("="), &LogLine, &Command))
2272               Вызывает GLogCommandManager->AddLogCommand(LogLine, Command)
2274             Иначе
2276               Вызывает Ar.Logf(TEXT("LogCommand requires the format: LogCommand LogLine=Command"))
2279           Иначе
2279             Если (FParse::Command(&Cmd, TEXT("Remove")) && (Params = Cmd).Len() > 0)
2281               Вызывает GLogCommandManager->RemoveByLog(Params)
2283             Иначе
2283               Если (FParse::Command(&Cmd, TEXT("RemoveCommand")) && (Params = Cmd).Len() > 0)
2285                 Вызывает GLogCommandManager->RemoveByCommand(Params)
2287               Иначе
2287                 Если (Params.Len() == 0)
2289                   Вызывает Ar.Logf(TEXT("Not enough parameters for command."))
2292           Записывает в bReturnVal значение true
2301         Иначе
2301           Если (FParse::Command(&Cmd, TEXT("LogHex")))
2303             Объявляет — uint64 PointerVal = 0;
2304             Объявляет — uint32 DataLen = 0;
2306             Если (FParse::Value(Cmd, TEXT("Data="), PointerVal) && FParse::Value(Cmd, TEXT("DataLen="), DataLen))
2308               Объявляет — uint8* Data = (uint8*)PointerVal;
2311               Если (Data != nullptr || DataLen == 0)
2313                 Вызывает NUTDebug::LogHexDump(Data, DataLen)
2315               Иначе
2317                 Вызывает Ar.Logf(TEXT("Invalid Data parameter."))
2320             Иначе
2322               Вызывает Ar.Logf(TEXT("Need to specify '-Data=DataAddress' and '-DataLen=Len'."))
2325             Записывает в bReturnVal значение true
2333           Иначе
2333             Если (FParse::Command(&Cmd, TEXT("LogBits")))
2335               Объявляет — uint64 PointerVal = 0;
2336               Объявляет — uint32 DataLen = 0;
2338               Если (FParse::Value(Cmd, TEXT("Data="), PointerVal) && FParse::Value(Cmd, TEXT("DataLen="), DataLen))
2340                 Объявляет — uint8* Data = (uint8*)PointerVal;
2343                 Если (Data != nullptr || DataLen == 0)
2345                   Вызывает NUTDebug::LogBitDump(Data, DataLen)
2347                 Иначе
2349                   Вызывает Ar.Logf(TEXT("Invalid Data parameter."))
2352               Иначе
2354                 Вызывает Ar.Logf(TEXT("Need to specify '-Data=DatAddress' and '-DataLen=Len'."))
2361             Иначе
2361               Если (FParse::Command(&Cmd, TEXT("AssertDisable")))
2363                 Объявляет — FString Assert = Cmd;
2365                 Если (Assert.Len() > 0)
2367                   Вызывает FAssertHookDevice::AddAssertHook(Assert)
2369                   Вызывает Ar.Logf(TEXT("Blocking asserts matching '%s'."), *Assert)
2371                 Иначе
2373                   Вызывает Ar.Logf(TEXT("Need to specify the log string that should be matched, for detecting the assert."))
2376                 Записывает в bReturnVal значение true
2426               Иначе
2426                 Если (FParse::Command(&Cmd, TEXT("Reflect")))
2428                   Объявляет — FVMReflectionParser Parser;
2430                   Объявляет — TValueOrError<FString, FExpressionError> Result = Parser.EvaluateString(Cmd);
2432                   Если (Result.IsValid())
2434                     Вызывает Ar.Logf(TEXT("%s"), *Result.GetValue())
2436                   Иначе
2438                     Вызывает Ar.Logf(TEXT("Reflect: Error parsing: %s"), *Result.GetError().Text.ToString())
2441                   Записывает в bReturnVal значение true
2444 Возвращает bReturnVal
```

<a id="sym-536041"></a>

## UnitTestExecRegistration

Plugins/NetcodeUnitTest/NetcodeUnitTest/Source/NetcodeUnitTest/Private/UnitTestManager.cpp, строка 2448 · prototype

```
FStaticSelfRegisteringExec UnitTestExecRegistration(UnitTestExec)
```

Комментарий исходника

```
Register the above static exec function
```

<a id="sym-536042"></a>

## UIPClient::UIPClient

Plugins/NetcodeUnitTest/NetcodeUnitTest/Source/NetcodeUnitTest/Private/UnitTests/Engine/IPClient.cpp, строка 13 · function

```
UIPClient::UIPClient(const FObjectInitializer & ObjectInitializer)
```

AST · строки 13–31

```
14 Инициализирует — : Super(ObjectInitializer) , NetDriverLog(TEXT("LogNet: GameNetDriver IpNetDriver")) , ConnectSuccessMsg(TEXT("Unit test connect success.")) , bDetectedNetDriver(false)
19 Записывает в UnitTestName значение TEXT("IPClient")
20 Записывает в UnitTestType значение TEXT("EngineTest")
22 Записывает в UnitTestDate значение FDateTime(2017, 7, 19)
24 Вызывает ExpectedResult.Add(TEXT("ShooterGame"), EUnitTestVerification::VerifiedFixed)
25 Вызывает ExpectedResult.Add(TEXT("FortniteGame"), EUnitTestVerification::VerifiedFixed)
27 Записывает в UnitTestTimeout значение 60
29 Вызывает SetFlags<EUnitTestFlags::LaunchServer | EUnitTestFlags::AcceptPlayerController | EUnitTestFlags::RequireNUTActor, EMinClientFlags::AcceptActors | EMinClientFlags::NotifyNetActors>()
```

<a id="sym-536043"></a>

## UIPClient::InitializeEnvironmentSettings

Plugins/NetcodeUnitTest/NetcodeUnitTest/Source/NetcodeUnitTest/Private/UnitTests/Engine/IPClient.cpp, строка 33 · function

```
void UIPClient::InitializeEnvironmentSettings()
```

AST · строки 33–39

```
35 Записывает в BaseServerURL значение UnitEnv->GetDefaultMap(UnitTestFlags)
36 Записывает в BaseServerParameters значение UnitEnv->GetDefaultServerParameters()
38 Вызывает UnitEnv->InitializeUnitTasks()
```

<a id="sym-536044"></a>

## UIPClient::ExecuteClientUnitTest

Plugins/NetcodeUnitTest/NetcodeUnitTest/Source/NetcodeUnitTest/Private/UnitTests/Engine/IPClient.cpp, строка 41 · function

```
void UIPClient::ExecuteClientUnitTest()
```

AST · строки 41–56

```
43 Если (bDetectedNetDriver)
45   Вызывает UNIT_LOG(ELogType::StatusImportant, TEXT("Unit test ready - sending connection test log."))
48   Вызывает SendNUTControl(ENUTControlCommand::Command_NoResult, ConnectSuccessMsg)
50 Иначе
52   Вызывает UNIT_LOG(ELogType::StatusImportant, TEXT("Failed to detect correct net driver."))
54   Записывает в VerificationState значение EUnitTestVerification::VerifiedNeedsUpdate
```

<a id="sym-536045"></a>

## UIPClient::NotifyProcessLog

Plugins/NetcodeUnitTest/NetcodeUnitTest/Source/NetcodeUnitTest/Private/UnitTests/Engine/IPClient.cpp, строка 58 · function

```
void UIPClient::NotifyProcessLog(TWeakPtr<FUnitTestProcess> InProcess,const TArray<FString> & InLogLines)
```

AST · строки 58–78

```
60 Вызывает Super::NotifyProcessLog(InProcess, InLogLines)
62 Если (InProcess.HasSameObject(ServerHandle.Pin().Get()))
64   Перебор — for (auto CurLine : InLogLines)
66     Если (!bDetectedNetDriver && CurLine.Contains(NetDriverLog))
68       Записывает в bDetectedNetDriver значение true
71     Если (CurLine.Contains(ConnectSuccessMsg))
73       Записывает в VerificationState значение EUnitTestVerification::VerifiedFixed
74       Выходит из ближайшего цикла или switch — break;
```

<a id="sym-536046"></a>

## PackedVectorTest::AlmostEqualUlps

Plugins/NetcodeUnitTest/NetcodeUnitTest/Source/NetcodeUnitTest/Private/UnitTests/Engine/PackedVectorTest.cpp, строка 13 · function

```
bool PackedVectorTest::AlmostEqualUlps(const float A,const float B,const int MaxUlps)
```

AST · строки 13–30

```
15 Операция — union FFloatToInt { float F; int32 I; }
16 Объявляет — FFloatToInt IntA;
17 Объявляет — FFloatToInt IntB;
19 Записывает в IntA.F значение A
20 Записывает в IntB.F значение B
22 Если ((IntA.I ^ IntB.I) < 0)
25   Возвращает ((IntA.I | IntB.I) & 0x7FFFFFFF) == 0
28 Объявляет — const int Ulps = FMath::Abs(IntA.I - IntB.I);
29 Возвращает Ulps <= MaxUlps
```

<a id="sym-536047"></a>

## UPackedVectorTest::UPackedVectorTest

Plugins/NetcodeUnitTest/NetcodeUnitTest/Source/NetcodeUnitTest/Private/UnitTests/Engine/PackedVectorTest.cpp, строка 34 · function

```
UPackedVectorTest::UPackedVectorTest(const FObjectInitializer & ObjectInitializer)
```

AST · строки 34–45

```
35 Инициализирует — : Super(ObjectInitializer)
37 Записывает в UnitTestName значение TEXT("PackedVector")
38 Записывает в UnitTestType значение TEXT("Test")
40 Записывает в UnitTestDate значение FDateTime(2018, 9, 19)
42 Вызывает ExpectedResult.Add(TEXT("NullUnitEnv"), EUnitTestVerification::VerifiedFixed)
44 Записывает в UnitTestTimeout значение 5
```

<a id="sym-536048"></a>

## UPackedVectorTest::ExecuteUnitTest

Plugins/NetcodeUnitTest/NetcodeUnitTest/Source/NetcodeUnitTest/Private/UnitTests/Engine/PackedVectorTest.cpp, строка 47 · function

```
bool UPackedVectorTest::ExecuteUnitTest()
```

AST · строки 47–60

```
49 Объявляет — TMap<FString, bool> TestResults;
51 Вызывает TestResults.Add(TEXT("Commencing Read/WritePackedVector tests. Only fails will be shown in log."), "Success" && true)
53 Объявляет — const bool bFloatTestSuccess = ExecuteFloatTest(TestResults);
54 Объявляет — const bool bDoubleTestSuccess = ExecuteDoubleTest(TestResults);
55 Объявляет — const bool bWriteDoubleReadFloatTestSuccess = ExecuteWriteDoubleReadFloatTest(TestResults);
57 Вызывает VerifyTestResults(TestResults)
59 Возвращает bFloatTestSuccess && bDoubleTestSuccess
```

<a id="sym-536049"></a>

## UPackedVectorTest::ExecuteFloatTest

Plugins/NetcodeUnitTest/NetcodeUnitTest/Source/NetcodeUnitTest/Private/UnitTests/Engine/PackedVectorTest.cpp, строка 62 · function

```
bool UPackedVectorTest::ExecuteFloatTest(TMap<FString,bool> & TestResults)
```

AST · строки 62–167

```
64 Объявляет — static const float Quantize10_Values[] = { 0.0f, -180817.42f, 47.11f, -FMath::Exp2(25.0f), std::numeric_limits<float>::infinity(), // non-finite };
73 Объявляет — static const float Quantize100_Values[] = { 0.0f, +180720.42f, -19751216.0f, FMath::Exp2(31.0f), -std::numeric_limits<float>::infinity(), };
82 Операция — struct TestCase { int ScaleFactor; const float* TestValues; int TestValueCount; TFunction<bool(FVector3f&, FArchive&)> Reader; TFunction<bool(FVector3f, FArchive&)> Writer; }
94 Объявляет — TestCase TestCases[] = { { 10, Quantize10_Values, sizeof(Quantize10_Values) / sizeof(Quantize10_Values[0]), [](FVector3f& Value, FArchive& Ar) { return ReadPackedVector<10, 24>(Value, Ar); }, [](FVector3f Value, FArchive& Ar) { return WritePackedVector<10, 24>(Value, Ar); }, }, { 100, Quantize100_Values, sizeof(Quantize100_Values) / sizeof(Quantize100_Values[0]), [](FVector3f& Value, FArchive& Ar) { return ReadPackedVector<100, 30>(Value, Ar); }, [](FVector3f Value, FArchive& Ar) { return WritePackedVector<100, 30>(Value, Ar); }, }, };
113 Объявляет — constexpr bool bAllowResize = false;
114 Объявляет — FBitWriter Writer(128, bAllowResize);
116 Цикл — for (size_t TestCaseIt = 0, TestCaseEndIt = sizeof(TestCases)/sizeof(TestCases[0]); TestCaseIt != TestCaseEndIt; ++TestCaseIt)
118   Объявляет — const TestCase& Test = TestCases[TestCaseIt];
119   Цикл — for (size_t ValueIt = 0, ValueEndIt = Test.TestValueCount; ValueIt != ValueEndIt; ++ValueIt)
121     Вызывает Writer.Reset()
123     Объявляет — const float ScalarValue = Test.TestValues[ValueIt];
124     Объявляет — const FVector3f WriteValue(ScalarValue);
125     Объявляет — FVector3f ReadValue = FVector3f::ZeroVector;
127     Объявляет — const bool bOverflowOrNan = !Test.Writer(WriteValue, Writer);
128     Объявляет — bool LocalSuccess = !Writer.GetError();
130     Если (LocalSuccess)
132       Объявляет — FBitReader Reader(Writer.GetData(), Writer.GetNumBits());
134       Вызывает Test.Reader(ReadValue, Reader)
135       Обновляет LocalSuccess операцией &= с !Reader.GetError()
136       Записывает в LocalSuccess значение (ReadValue.X == ReadValue.Y) && (ReadValue.X == ReadValue.Z)
137       Если (LocalSuccess)
140         Если (bOverflowOrNan)
142           Если (WriteValue.ContainsNaN())
144             Обновляет LocalSuccess операцией &= с (ReadValue == FVector3f::ZeroVector)
146           Иначе
148             Записывает в LocalSuccess значение false
151         Иначе
153           Объявляет — const float ValueDiff = FMath::Abs(ReadValue.X - WriteValue.X);
154           Обновляет LocalSuccess операцией &= с ValueDiff < 2.0f/static_cast<float>(Test.ScaleFactor)
159     Если (!LocalSuccess)
161       Вызывает TestResults.Add(FString::Printf(TEXT("Read/WritePackedVector failed with scale %d and value %f. Got %f"), Test.ScaleFactor, ScalarValue, ReadValue.X), LocalSuccess)
166 Возвращает true
```

<a id="sym-536050"></a>

## UPackedVectorTest::ExecuteFloatTest::__anon5ea8d9660102

Plugins/NetcodeUnitTest/NetcodeUnitTest/Source/NetcodeUnitTest/Private/UnitTests/Engine/PackedVectorTest.cpp, строка 100 · function

```
UPackedVectorTest::ExecuteFloatTest::__anon5ea8d9660102()
```

Лямбда AST · строки 100–100

```
100 Захват лямбды — []
100 Возвращает ReadPackedVector<10, 24>(Value, Ar)
```

<a id="sym-536051"></a>

## UPackedVectorTest::ExecuteFloatTest::__anon5ea8d9660202

Plugins/NetcodeUnitTest/NetcodeUnitTest/Source/NetcodeUnitTest/Private/UnitTests/Engine/PackedVectorTest.cpp, строка 101 · function

```
UPackedVectorTest::ExecuteFloatTest::__anon5ea8d9660202()
```

Лямбда AST · строки 101–101

```
101 Захват лямбды — []
101 Возвращает WritePackedVector<10, 24>(Value, Ar)
```

<a id="sym-536052"></a>

## UPackedVectorTest::ExecuteFloatTest::__anon5ea8d9660302

Plugins/NetcodeUnitTest/NetcodeUnitTest/Source/NetcodeUnitTest/Private/UnitTests/Engine/PackedVectorTest.cpp, строка 108 · function

```
UPackedVectorTest::ExecuteFloatTest::__anon5ea8d9660302()
```

Лямбда AST · строки 108–108

```
108 Захват лямбды — []
108 Возвращает ReadPackedVector<100, 30>(Value, Ar)
```

<a id="sym-536053"></a>

## UPackedVectorTest::ExecuteFloatTest::__anon5ea8d9660402

Plugins/NetcodeUnitTest/NetcodeUnitTest/Source/NetcodeUnitTest/Private/UnitTests/Engine/PackedVectorTest.cpp, строка 109 · function

```
UPackedVectorTest::ExecuteFloatTest::__anon5ea8d9660402()
```

Лямбда AST · строки 109–109

```
109 Захват лямбды — []
109 Возвращает WritePackedVector<100, 30>(Value, Ar)
```

<a id="sym-536054"></a>

## UPackedVectorTest::ExecuteDoubleTest

Plugins/NetcodeUnitTest/NetcodeUnitTest/Source/NetcodeUnitTest/Private/UnitTests/Engine/PackedVectorTest.cpp, строка 169 · function

```
bool UPackedVectorTest::ExecuteDoubleTest(TMap<FString,bool> & TestResults)
```

AST · строки 169–275

```
171 Объявляет — static const double Quantize10_Values[] = { 0.0f, -180817.42, 47.11f, -FMath::Exp2(25.0), std::numeric_limits<double>::infinity(), // non-finite };
180 Объявляет — static const double Quantize100_Values[] = { 0.0f, +180720.42, -19751216.0, FMath::Exp2(40.0), FMath::Exp2(59.0), -std::numeric_limits<double>::infinity(), };
190 Операция — struct TestCase { int ScaleFactor; const double* TestValues; int TestValueCount; TFunction<bool(FVector3d&, FArchive&)> Reader; TFunction<bool(FVector3d, FArchive&)> Writer; }
202 Объявляет — TestCase TestCases[] = { { 10, Quantize10_Values, sizeof(Quantize10_Values) / sizeof(Quantize10_Values[0]), [](FVector3d& Value, FArchive& Ar) { return ReadPackedVector<10, 24>(Value, Ar); }, [](FVector3d Value, FArchive& Ar) { return WritePackedVector<10, 24>(Value, Ar); }, }, { 100, Quantize100_Values, sizeof(Quantize100_Values) / sizeof(Quantize100_Values[0]), [](FVector3d& Value, FArchive& Ar) { return ReadPackedVector<100, 30>(Value, Ar); }, [](FVector3d Value, FArchive& Ar) { return WritePackedVector<100, 30>(Value, Ar); }, }, };
221 Объявляет — constexpr bool bAllowResize = false;
222 Объявляет — FBitWriter Writer(512, bAllowResize);
224 Цикл — for (size_t TestCaseIt = 0, TestCaseEndIt = sizeof(TestCases)/sizeof(TestCases[0]); TestCaseIt != TestCaseEndIt; ++TestCaseIt)
226   Объявляет — const TestCase& Test = TestCases[TestCaseIt];
227   Цикл — for (size_t ValueIt = 0, ValueEndIt = Test.TestValueCount; ValueIt != ValueEndIt; ++ValueIt)
229     Вызывает Writer.Reset()
231     Объявляет — const double ScalarValue = Test.TestValues[ValueIt];
232     Объявляет — const FVector3d WriteValue(ScalarValue);
233     Объявляет — FVector3d ReadValue = FVector3d::ZeroVector;
235     Объявляет — const bool bOverflowOrNan = !Test.Writer(WriteValue, Writer);
236     Объявляет — bool LocalSuccess = !Writer.GetError();
238     Если (LocalSuccess)
240       Объявляет — FBitReader Reader(Writer.GetData(), Writer.GetNumBits());
242       Вызывает Test.Reader(ReadValue, Reader)
243       Обновляет LocalSuccess операцией &= с !Reader.GetError()
244       Записывает в LocalSuccess значение (ReadValue.X == ReadValue.Y) && (ReadValue.X == ReadValue.Z)
245       Если (LocalSuccess)
248         Если (bOverflowOrNan)
250           Если (WriteValue.ContainsNaN())
252             Обновляет LocalSuccess операцией &= с (ReadValue == FVector3d::ZeroVector)
254           Иначе
256             Записывает в LocalSuccess значение false
259         Иначе
261           Объявляет — const double ValueDiff = FMath::Abs(ReadValue.X - WriteValue.X);
262           Обновляет LocalSuccess операцией &= с ValueDiff < 2.0/Test.ScaleFactor
267     Если (!LocalSuccess)
269       Вызывает TestResults.Add(FString::Printf(TEXT("Read/WritePackedVector failed with scale %d and value %f. Got %f"), Test.ScaleFactor, ScalarValue, ReadValue.X), LocalSuccess)
274 Возвращает true
```

<a id="sym-536055"></a>

## UPackedVectorTest::ExecuteDoubleTest::__anon5ea8d9660502

Plugins/NetcodeUnitTest/NetcodeUnitTest/Source/NetcodeUnitTest/Private/UnitTests/Engine/PackedVectorTest.cpp, строка 208 · function

```
UPackedVectorTest::ExecuteDoubleTest::__anon5ea8d9660502()
```

Лямбда AST · строки 208–208

```
208 Захват лямбды — []
208 Возвращает ReadPackedVector<10, 24>(Value, Ar)
```

<a id="sym-536056"></a>

## UPackedVectorTest::ExecuteDoubleTest::__anon5ea8d9660602

Plugins/NetcodeUnitTest/NetcodeUnitTest/Source/NetcodeUnitTest/Private/UnitTests/Engine/PackedVectorTest.cpp, строка 209 · function

```
UPackedVectorTest::ExecuteDoubleTest::__anon5ea8d9660602()
```

Лямбда AST · строки 209–209

```
209 Захват лямбды — []
209 Возвращает WritePackedVector<10, 24>(Value, Ar)
```

<a id="sym-536057"></a>

## UPackedVectorTest::ExecuteDoubleTest::__anon5ea8d9660702

Plugins/NetcodeUnitTest/NetcodeUnitTest/Source/NetcodeUnitTest/Private/UnitTests/Engine/PackedVectorTest.cpp, строка 216 · function

```
UPackedVectorTest::ExecuteDoubleTest::__anon5ea8d9660702()
```

Лямбда AST · строки 216–216

```
216 Захват лямбды — []
216 Возвращает ReadPackedVector<100, 30>(Value, Ar)
```

<a id="sym-536058"></a>

## UPackedVectorTest::ExecuteDoubleTest::__anon5ea8d9660802

Plugins/NetcodeUnitTest/NetcodeUnitTest/Source/NetcodeUnitTest/Private/UnitTests/Engine/PackedVectorTest.cpp, строка 217 · function

```
UPackedVectorTest::ExecuteDoubleTest::__anon5ea8d9660802()
```

Лямбда AST · строки 217–217

```
217 Захват лямбды — []
217 Возвращает WritePackedVector<100, 30>(Value, Ar)
```

<a id="sym-536059"></a>

## UPackedVectorTest::ExecuteWriteDoubleReadFloatTest

Plugins/NetcodeUnitTest/NetcodeUnitTest/Source/NetcodeUnitTest/Private/UnitTests/Engine/PackedVectorTest.cpp, строка 277 · function

```
bool UPackedVectorTest::ExecuteWriteDoubleReadFloatTest(TMap<FString,bool> & TestResults)
```

AST · строки 277–366

```
279 Объявляет — static const double Quantize100_Values[] = { 0.0f, +180720.42, -19751216.0, FMath::Exp2(40.0), FMath::Exp2(59.0), -std::numeric_limits<double>::infinity(), };
289 Операция — struct TestCase { int ScaleFactor; const double* TestValues; int TestValueCount; TFunction<bool(FVector3f&, FArchive&)> Reader; TFunction<bool(FVector3d, FArchive&)> Writer; }
301 Объявляет — TestCase TestCases[] = { { 100, Quantize100_Values, sizeof(Quantize100_Values) / sizeof(Quantize100_Values[0]), [](FVector3f& Value, FArchive& Ar) { return ReadPackedVector<100, 30>(Value, Ar); }, [](FVector3d Value, FArchive& Ar) { return WritePackedVector<100, 30>(Value, Ar); }, }, };
312 Объявляет — constexpr bool bAllowResize = false;
313 Объявляет — FBitWriter Writer(512, bAllowResize);
315 Цикл — for (size_t TestCaseIt = 0, TestCaseEndIt = sizeof(TestCases)/sizeof(TestCases[0]); TestCaseIt != TestCaseEndIt; ++TestCaseIt)
317   Объявляет — const TestCase& Test = TestCases[TestCaseIt];
318   Цикл — for (size_t ValueIt = 0, ValueEndIt = Test.TestValueCount; ValueIt != ValueEndIt; ++ValueIt)
320     Вызывает Writer.Reset()
322     Объявляет — const double ScalarValue = Test.TestValues[ValueIt];
323     Объявляет — const FVector3d WriteValue(ScalarValue);
324     Объявляет — FVector3f ReadValue = FVector3f::ZeroVector;
326     Объявляет — const bool bOverflowOrNan = !Test.Writer(WriteValue, Writer);
327     Объявляет — bool LocalSuccess = !Writer.GetError();
329     Если (LocalSuccess)
331       Объявляет — FBitReader Reader(Writer.GetData(), Writer.GetNumBits());
333       Вызывает Test.Reader(ReadValue, Reader)
334       Обновляет LocalSuccess операцией &= с !Reader.GetError()
335       Записывает в LocalSuccess значение (ReadValue.X == ReadValue.Y) && (ReadValue.X == ReadValue.Z)
336       Если (LocalSuccess)
339         Если (bOverflowOrNan)
341           Если (WriteValue.ContainsNaN())
343             Обновляет LocalSuccess операцией &= с (ReadValue == FVector3f::ZeroVector)
345           Иначе
347             Записывает в LocalSuccess значение false
350         Иначе
352           Объявляет — const double ValueDiff = FMath::Abs(ReadValue.X - WriteValue.X);
353           Обновляет LocalSuccess операцией &= с ValueDiff < 2.0/Test.ScaleFactor
358     Если (!LocalSuccess)
360       Вызывает TestResults.Add(FString::Printf(TEXT("Read/WritePackedVector failed with scale %d and value %f. Got %f"), Test.ScaleFactor, ScalarValue, ReadValue.X), LocalSuccess)
365 Возвращает true
```

<a id="sym-536060"></a>

## UPackedVectorTest::ExecuteWriteDoubleReadFloatTest::__anon5ea8d9660902

Plugins/NetcodeUnitTest/NetcodeUnitTest/Source/NetcodeUnitTest/Private/UnitTests/Engine/PackedVectorTest.cpp, строка 307 · function

```
UPackedVectorTest::ExecuteWriteDoubleReadFloatTest::__anon5ea8d9660902()
```

Лямбда AST · строки 307–307

```
307 Захват лямбды — []
307 Возвращает ReadPackedVector<100, 30>(Value, Ar)
```

<a id="sym-536061"></a>

## UPackedVectorTest::ExecuteWriteDoubleReadFloatTest::__anon5ea8d9660a02

Plugins/NetcodeUnitTest/NetcodeUnitTest/Source/NetcodeUnitTest/Private/UnitTests/Engine/PackedVectorTest.cpp, строка 308 · function

```
UPackedVectorTest::ExecuteWriteDoubleReadFloatTest::__anon5ea8d9660a02()
```

Лямбда AST · строки 308–308

```
308 Захват лямбды — []
308 Возвращает WritePackedVector<100, 30>(Value, Ar)
```

<a id="sym-536062"></a>

## UPackedVectorTest::VerifyTestResults

Plugins/NetcodeUnitTest/NetcodeUnitTest/Source/NetcodeUnitTest/Private/UnitTests/Engine/PackedVectorTest.cpp, строка 368 · function

```
void UPackedVectorTest::VerifyTestResults(const TMap<FString,bool> & TestResults)
```

AST · строки 368–385

```
371 Цикл — for (TMap<FString, bool>::TConstIterator It(TestResults); It; ++It)
373   Вызывает UNIT_LOG(ELogType::StatusImportant, TEXT("Test '%s' returned: %s"), *It.Key(), (It.Value() ? TEXT("Success") : TEXT("FAIL")))
375   Если (!It.Value())
377     Записывает в VerificationState значение EUnitTestVerification::VerifiedNeedsUpdate
381 Если (VerificationState == EUnitTestVerification::Unverified)
383   Записывает в VerificationState значение EUnitTestVerification::VerifiedFixed
```

<a id="sym-536063"></a>

## USteamClient::USteamClient

Plugins/NetcodeUnitTest/NetcodeUnitTest/Source/NetcodeUnitTest/Private/UnitTests/Engine/SteamClient.cpp, строка 15 · function

```
USteamClient::USteamClient(const FObjectInitializer & ObjectInitializer)
```

AST · строки 15–31

```
16 Инициализирует — : Super(ObjectInitializer) , bPendingConnect(false)
19 Записывает в UnitTestName значение TEXT("SteamClient")
21 Записывает в UnitTestDate значение FDateTime(2017, 10, 5)
23 Вызывает UnitTestBugTrackIDs.Empty()
25 Вызывает ExpectedResult.Add(TEXT("ShooterGame"), EUnitTestVerification::VerifiedFixed)
30 Записывает в NetDriverLog значение TEXT("LogNet: GameNetDriver SteamNetDriver")
```

<a id="sym-536064"></a>

## USteamClient::ValidateUnitTestSettings

Plugins/NetcodeUnitTest/NetcodeUnitTest/Source/NetcodeUnitTest/Private/UnitTests/Engine/SteamClient.cpp, строка 33 · function

```
bool USteamClient::ValidateUnitTestSettings(bool bCDOCheck)
```

AST · строки 33–45

```
35 Объявляет — bool bSuccess = Super::ValidateUnitTestSettings(bCDOCheck);
37 Если (bSuccess && FParse::Param(FCommandLine::Get(), TEXT("-NoSteam")))
39   Вызывает UNIT_LOG(ELogType::StatusFailure | ELogType::StyleBold, TEXT("Unit test can't run with Steam disabled."))
41   Записывает в bSuccess значение false
44 Возвращает bSuccess
```

<a id="sym-536065"></a>

## USteamClient::InitializeEnvironmentSettings

Plugins/NetcodeUnitTest/NetcodeUnitTest/Source/NetcodeUnitTest/Private/UnitTests/Engine/SteamClient.cpp, строка 47 · function

```
void USteamClient::InitializeEnvironmentSettings()
```

AST · строки 47–59

```
49 Вызывает Super::InitializeEnvironmentSettings()
51 Обновляет BaseServerParameters операцией += с TEXT(" -NetDriverOverrides=OnlineSubsystemSteam.SteamNetDriver")
54 Записывает в BaseServerParameters значение BaseServerParameters.Replace(TEXT("-NoSteam"), TEXT(""))
57 Вызывает GEngine->Exec(nullptr, TEXT("OSS.SteamUnitTest 1"))
58 Вызывает GEngine->Exec(nullptr, TEXT("OSS.SteamInitServerOnClient 0"))
```

<a id="sym-536066"></a>

## USteamClient::ConstructServerParameters

Plugins/NetcodeUnitTest/NetcodeUnitTest/Source/NetcodeUnitTest/Private/UnitTests/Engine/SteamClient.cpp, строка 61 · function

```
FString USteamClient::ConstructServerParameters()
```

AST · строки 61–69

```
63 Объявляет — FString ReturnVal = Super::ConstructServerParameters();
66 Записывает в ReturnVal значение ReturnVal.Replace(TEXT("?bIsLanMatch"), TEXT(""))
68 Возвращает ReturnVal
```

<a id="sym-536067"></a>

## USteamClient::ConnectMinimalClient

Plugins/NetcodeUnitTest/NetcodeUnitTest/Source/NetcodeUnitTest/Private/UnitTests/Engine/SteamClient.cpp, строка 71 · function

```
bool USteamClient::ConnectMinimalClient(const TCHAR * InNetID)
```

AST · строки 71–85

```
73 Объявляет — bool bReturnVal = true;
75 Если (ServerSteamAddress.Len() > 0)
77   Записывает в bReturnVal значение Super::ConnectMinimalClient(InNetID)
79 Иначе
81   Записывает в bPendingConnect значение true
84 Возвращает bReturnVal
```

<a id="sym-536068"></a>

## USteamClient::NotifyAlterMinClient

Plugins/NetcodeUnitTest/NetcodeUnitTest/Source/NetcodeUnitTest/Private/UnitTests/Engine/SteamClient.cpp, строка 87 · function

```
void USteamClient::NotifyAlterMinClient(FMinClientParms & Parms)
```

AST · строки 87–93

```
89 Вызывает Super::NotifyAlterMinClient(Parms)
91 Записывает в Parms.NetDriverClass значение TEXT("OnlineSubsystemSteam.SteamNetDriver")
92 Записывает в Parms.ServerAddress значение FString(TEXT("Steam.")) + ServerSteamAddress + Parms.ServerAddress.Mid(Parms.ServerAddress.Find(TEXT(":")))
```

<a id="sym-536069"></a>

## USteamClient::NotifyProcessLog

Plugins/NetcodeUnitTest/NetcodeUnitTest/Source/NetcodeUnitTest/Private/UnitTests/Engine/SteamClient.cpp, строка 95 · function

```
void USteamClient::NotifyProcessLog(TWeakPtr<FUnitTestProcess> InProcess,const TArray<FString> & InLogLines)
```

AST · строки 95–126

```
97 Вызывает Super::NotifyProcessLog(InProcess, InLogLines)
99 Объявляет — const TCHAR* ServerAddrLog = TEXT(" Data (P2PADDR, ");
101 Если (InProcess.HasSameObject(ServerHandle.Pin().Get()))
103   Перебор — for (const FString& CurLine : InLogLines)
105     Объявляет — int32 AddrIdx = CurLine.Find(ServerAddrLog);
107     Если (AddrIdx != INDEX_NONE)
109       Записывает в ServerSteamAddress значение FString::Printf(TEXT("%llu"), FCString::Atoi64(*CurLine.Mid(AddrIdx + FCString::Strlen(ServerAddrLog))))
112       Вызывает UE_LOGF(LogUnitTest, Log, "Parsed server Steam address: %ls", *ServerSteamAddress)
114       Если (bPendingConnect)
116         Записывает в bPendingConnect значение false
118         Вызывает ResetTimeout(TEXT("ServerSteamAddress"))
119         Вызывает ConnectMinimalClient()
122       Выходит из ближайшего цикла или switch — break;
```

<a id="sym-536070"></a>

## UWebSocketClient::UWebSocketClient

Plugins/NetcodeUnitTest/NetcodeUnitTest/Source/NetcodeUnitTest/Private/UnitTests/Engine/WebSocketClient.cpp, строка 12 · function

```
UWebSocketClient::UWebSocketClient(const FObjectInitializer & ObjectInitializer)
```

AST · строки 12–25

```
13 Инициализирует — : Super(ObjectInitializer)
15 Записывает в UnitTestName значение TEXT("WebSocketClient")
17 Записывает в UnitTestDate значение FDateTime(2017, 10, 5)
19 Вызывает UnitTestBugTrackIDs.Empty()
21 Вызывает ExpectedResult.Add(TEXT("ShooterGame"), EUnitTestVerification::VerifiedFixed)
22 Вызывает ExpectedResult.Add(TEXT("FortniteGame"), EUnitTestVerification::VerifiedFixed)
24 Записывает в NetDriverLog значение TEXT("LogWebSocketNetworking: GameNetDriver WebSocketNetDriver")
```

<a id="sym-536071"></a>

## UWebSocketClient::InitializeEnvironmentSettings

Plugins/NetcodeUnitTest/NetcodeUnitTest/Source/NetcodeUnitTest/Private/UnitTests/Engine/WebSocketClient.cpp, строка 27 · function

```
void UWebSocketClient::InitializeEnvironmentSettings()
```

AST · строки 27–33

```
29 Вызывает Super::InitializeEnvironmentSettings()
31 Записывает в BaseServerParameters значение UnitEnv->GetDefaultServerParameters(TEXT("LogWebSocketNetworking log")) + TEXT(" -NetDriverOverrides=/Script/WebSocketNetworking.WebSocketNetDriver")
```

<a id="sym-536072"></a>

## UWebSocketClient::NotifyAlterMinClient

Plugins/NetcodeUnitTest/NetcodeUnitTest/Source/NetcodeUnitTest/Private/UnitTests/Engine/WebSocketClient.cpp, строка 35 · function

```
void UWebSocketClient::NotifyAlterMinClient(FMinClientParms & Parms)
```

AST · строки 35–40

```
37 Вызывает Super::NotifyAlterMinClient(Parms)
39 Записывает в Parms.NetDriverClass значение TEXT("/Script/WebSocketNetworking.WebSocketNetDriver")
```

<a id="sym-536073"></a>

## UVMReflection::UVMReflection

Plugins/NetcodeUnitTest/NetcodeUnitTest/Source/NetcodeUnitTest/Private/UnitTests/VMReflection.cpp, строка 15 · function

```
UVMReflection::UVMReflection(const FObjectInitializer & ObjectInitializer)
```

AST · строки 15–26

```
16 Инициализирует — : Super(ObjectInitializer)
18 Записывает в UnitTestName значение TEXT("VMReflection")
19 Записывает в UnitTestType значение TEXT("Test")
21 Записывает в UnitTestDate значение FDateTime(2015, 3, 23)
23 Вызывает ExpectedResult.Add(TEXT("NullUnitEnv"), EUnitTestVerification::VerifiedFixed)
25 Записывает в UnitTestTimeout значение 60
```

<a id="sym-536074"></a>

## UVMReflection::ExecuteUnitTest

Plugins/NetcodeUnitTest/NetcodeUnitTest/Source/NetcodeUnitTest/Private/UnitTests/VMReflection.cpp, строка 28 · function

```
bool UVMReflection::ExecuteUnitTest()
```

AST с фрагментами · строки 28–1677

```
30 Объявляет — bool bSuccess = true;
32 Объявляет — TMap<FString, bool> TestResults;
41 Объявляет — UVMTestClassA* TestObjA = NewObject<UVMTestClassA>();
42 Объявляет — UVMTestClassB* TestObjB = NewObject<UVMTestClassB>();
44 Записывает в TestObjA->AObjectRef значение TestObjB
46 Объявляет — bool bOriginalError = false;
47 Операция — (void)(UObject*)(FVMReflection(TestObjA)->*"AObjectRef", &bOriginalError)
49 Объявляет — bool bError = false;
50 Операция — (void)(FString)(FVMReflection(TestObjA)->*"AObjectRef", &bError)
53 Вызывает TestResults.Add(TEXT("Reflection casting error"), (!bOriginalError && bError))
63 Объявляет — UObject* TargetResult = AActor::StaticClass();
64 Объявляет — UVMTestClassA* TestObjA = NewObject<UVMTestClassA>();
65 Объявляет — UVMTestClassB* TestObjB = NewObject<UVMTestClassB>();
67 Записывает в TestObjA->AObjectRef значение TestObjB
68 Записывает в TestObjB->BObjectRef значение TargetResult
70 Объявляет — bool bError = false;
71 Объявляет — UObject* Result = (UObject*)(FVMReflection(TestObjA)->*"AObjectRef"->*"BObjectRef", &bError);
73 Вызывает TestResults.Add(TEXT("UObject Reflection"), (!bError && Result != NULL && Result == TargetResult))
78 Объявляет — UObject* TargetResult = AActor::StaticClass();
79 Объявляет — UVMTestClassA* TestObjA = NewObject<UVMTestClassA>();
80 Объявляет — UVMTestClassB* TestObjB = NewObject<UVMTestClassB>();
82 Записывает в TestObjA->AObjectRef значение TestObjB
84 Объявляет — bool bError = false;
85 Объявляет — UObject** Result = (UObject**)(FVMReflection(TestObjA)->*"AObjectRef", &bError);
87 Если (!bError && Result != NULL)
89   Записывает в *Result значение TargetResult
92 Вызывает TestResults.Add(TEXT("UObject Writing"), (!bError && TestObjA->AObjectRef == TargetResult))
101 Объявляет — uint8 TargetResult = 128;
102 Объявляет — UVMTestClassA* TestObj = NewObject<UVMTestClassA>();
104 Если (TestObj != NULL)
106   Записывает в TestObj->ByteProp значение TargetResult
109 Объявляет — bool bError = false;
110 Объявляет — uint8 Result = (uint8)(FVMReflection(TestObj)->*"ByteProp", &bError);
112 Вызывает TestResults.Add(TEXT("Byte Reading"), (!bError && Result == TargetResult))
117 Объявляет — uint8 TargetResult = 64;
118 Объявляет — UVMTestClassA* TestObj = NewObject<UVMTestClassA>();
120 Записывает в TestObj->ByteProp значение 128
122 Объявляет — bool bError = false;
123 Объявляет — uint8* Result = (uint8*)(FVMReflection(TestObj)->*"ByteProp", &bError);
125 Если (!bError && Result != NULL)
127   Записывает в *Result значение TargetResult
130 Вызывает TestResults.Add(TEXT("Byte Writing"), (!bError && TestObj->ByteProp == TargetResult))
137 Объявляет — uint16 TargetResult = 512;
138 Объявляет — UVMTestClassA* TestObj = NewObject<UVMTestClassA>();
140 Если (TestObj != NULL)
142   Записывает в TestObj->UInt16Prop значение TargetResult
145 Объявляет — bool bError = false;
146 Объявляет — uint16 Result = (uint16)(FVMReflection(TestObj)->*"UInt16Prop", &bError);
148 Вызывает TestResults.Add(TEXT("uint16 Reading"), (!bError && Result == TargetResult))
153 Объявляет — uint16 TargetResult = 1024;
154 Объявляет — UVMTestClassA* TestObj = NewObject<UVMTestClassA>();
156 Записывает в TestObj->UInt16Prop значение 128
158 Объявляет — bool bError = false;
159 Объявляет — uint16* Result = (uint16*)(FVMReflection(TestObj)->*"UInt16Prop", &bError);
161 Если (!bError && Result != NULL)
163   Записывает в *Result значение TargetResult
166 Вызывает TestResults.Add(TEXT("uint16 Writing"), (!bError && TestObj->UInt16Prop == TargetResult))
171 Объявляет — uint16 TargetResult = 128;
172 Объявляет — UVMTestClassA* TestObj = NewObject<UVMTestClassA>();
174 Если (TestObj != NULL)
176   Записывает в TestObj->ByteProp значение (uint8)TargetResult
179 Объявляет — bool bError = false;
180 Объявляет — uint16 Result = (uint16)(FVMReflection(TestObj)->*"ByteProp", &bError);
182 Вызывает TestResults.Add(TEXT("uint16 Byte upcast Reading"), (!bError && Result == TargetResult))
189 Объявляет — uint32 TargetResult = 131070;
190 Объявляет — UVMTestClassA* TestObj = NewObject<UVMTestClassA>();
192 Если (TestObj != NULL)
194   Записывает в TestObj->UInt32Prop значение TargetResult
197 Объявляет — bool bError = false;
198 Объявляет — uint32 Result = (uint32)(FVMReflection(TestObj)->*"UInt32Prop", &bError);
200 Вызывает TestResults.Add(TEXT("uint32 Reading"), (!bError && Result == TargetResult))
205 Объявляет — uint32 TargetResult = 262140;
206 Объявляет — UVMTestClassA* TestObj = NewObject<UVMTestClassA>();
208 Записывает в TestObj->UInt32Prop значение 128
210 Объявляет — bool bError = false;
211 Объявляет — uint32* Result = (uint32*)(FVMReflection(TestObj)->*"UInt32Prop", &bError);
213 Если (!bError && Result != NULL)
215   Записывает в *Result значение TargetResult
218 Вызывает TestResults.Add(TEXT("uint32 Writing"), (!bError && TestObj->UInt32Prop == TargetResult))
223 Объявляет — uint32 TargetResult = 128;
224 Объявляет — UVMTestClassA* TestObj = NewObject<UVMTestClassA>();
226 Если (TestObj != NULL)
228   Записывает в TestObj->ByteProp значение (uint8)TargetResult
231 Объявляет — bool bError = false;
232 Объявляет — uint32 Result = (uint32)(FVMReflection(TestObj)->*"ByteProp", &bError);
234 Вызывает TestResults.Add(TEXT("uint32 Byte upcast Reading"), (!bError && Result == TargetResult))
239 Объявляет — uint32 TargetResult = 1024;
240 Объявляет — UVMTestClassA* TestObj = NewObject<UVMTestClassA>();
242 Если (TestObj != NULL)
244   Записывает в TestObj->UInt16Prop значение (uint16)TargetResult
247 Объявляет — bool bError = false;
248 Объявляет — uint32 Result = (uint32)(FVMReflection(TestObj)->*"UInt16Prop", &bError);
250 Вызывает TestResults.Add(TEXT("uint32 uint16 upcast Reading"), (!bError && Result == TargetResult))
256 Объявляет — uint64 TargetResult = 8589934591ull;
257 Объявляет — UVMTestClassA* TestObj = NewObject<UVMTestClassA>();
259 Если (TestObj != NULL)
261   Записывает в TestObj->UInt64Prop значение TargetResult
264 Объявляет — bool bError = false;
265 Объявляет — uint64 Result = (uint64)(FVMReflection(TestObj)->*"UInt64Prop", &bError);
267 Вызывает TestResults.Add(TEXT("uint64 Reading"), (!bError && Result == TargetResult))
272 Объявляет — uint64 TargetResult = 17179869182ull;
273 Объявляет — UVMTestClassA* TestObj = NewObject<UVMTestClassA>();
275 Записывает в TestObj->UInt64Prop значение 128
277 Объявляет — bool bError = false;
278 Объявляет — uint64* Result = (uint64*)(FVMReflection(TestObj)->*"UInt64Prop", &bError);
280 Если (!bError && Result != NULL)
282   Записывает в *Result значение TargetResult
285 Вызывает TestResults.Add(TEXT("uint64 Writing"), (!bError && TestObj->UInt64Prop == TargetResult))
290 Объявляет — uint64 TargetResult = 128;
291 Объявляет — UVMTestClassA* TestObj = NewObject<UVMTestClassA>();
293 Если (TestObj != NULL)
295   Записывает в TestObj->ByteProp значение (uint8)TargetResult
298 Объявляет — bool bError = false;
299 Объявляет — uint64 Result = (uint64)(FVMReflection(TestObj)->*"ByteProp", &bError);
301 Вызывает TestResults.Add(TEXT("uint64 Byte upcast Reading"), (!bError && Result == TargetResult))
306 Объявляет — uint64 TargetResult = 1024;
307 Объявляет — UVMTestClassA* TestObj = NewObject<UVMTestClassA>();
309 Если (TestObj != NULL)
311   Записывает в TestObj->UInt16Prop значение (uint16)TargetResult
314 Объявляет — bool bError = false;
315 Объявляет — uint64 Result = (uint64)(FVMReflection(TestObj)->*"UInt16Prop", &bError);
317 Вызывает TestResults.Add(TEXT("uint64 uint16 upcast Reading"), (!bError && Result == TargetResult))
322 Объявляет — uint64 TargetResult = 2147483647;
323 Объявляет — UVMTestClassA* TestObj = NewObject<UVMTestClassA>();
325 Если (TestObj != NULL)
327   Записывает в TestObj->UInt32Prop значение (uint32)TargetResult
330 Объявляет — bool bError = false;
331 Объявляет — uint64 Result = (uint64)(FVMReflection(TestObj)->*"UInt32Prop", &bError);
333 Вызывает TestResults.Add(TEXT("uint64 uint32 upcast Reading"), (!bError && Result == TargetResult))
340 Объявляет — int8 TargetResult = -128;
341 Объявляет — UVMTestClassA* TestObj = NewObject<UVMTestClassA>();
343 Если (TestObj != NULL)
345   Записывает в TestObj->Int8Prop значение TargetResult
348 Объявляет — bool bError = false;
349 Объявляет — int8 Result = (int8)(FVMReflection(TestObj)->*"Int8Prop", &bError);
351 Вызывает TestResults.Add(TEXT("int8 Reading"), (!bError && Result == TargetResult))
356 Объявляет — int8 TargetResult = -64;
357 Объявляет — UVMTestClassA* TestObj = NewObject<UVMTestClassA>();
359 Записывает в TestObj->Int8Prop значение 127
361 Объявляет — bool bError = false;
362 Объявляет — int8* Result = (int8*)(FVMReflection(TestObj)->*"Int8Prop", &bError);
364 Если (!bError && Result != NULL)
366   Записывает в *Result значение TargetResult
369 Вызывает TestResults.Add(TEXT("int8 Writing"), (!bError && TestObj->Int8Prop == TargetResult))
376 Объявляет — int16 TargetResult = -512;
377 Объявляет — UVMTestClassA* TestObj = NewObject<UVMTestClassA>();
379 Если (TestObj != NULL)
381   Записывает в TestObj->Int16Prop значение TargetResult
384 Объявляет — bool bError = false;
385 Объявляет — int16 Result = (int16)(FVMReflection(TestObj)->*"Int16Prop", &bError);
387 Вызывает TestResults.Add(TEXT("int16 Reading"), (!bError && Result == TargetResult))
392 Объявляет — int16 TargetResult = -1024;
393 Объявляет — UVMTestClassA* TestObj = NewObject<UVMTestClassA>();
395 Записывает в TestObj->Int16Prop значение 128
397 Объявляет — bool bError = false;
398 Объявляет — int16* Result = (int16*)(FVMReflection(TestObj)->*"Int16Prop", &bError);
400 Если (!bError && Result != NULL)
402   Записывает в *Result значение TargetResult
405 Вызывает TestResults.Add(TEXT("int16 Writing"), (!bError && TestObj->Int16Prop == TargetResult))
410 Объявляет — int16 TargetResult = -64;
411 Объявляет — UVMTestClassA* TestObj = NewObject<UVMTestClassA>();
413 Если (TestObj != NULL)
415   Записывает в TestObj->Int8Prop значение (int8)TargetResult
418 Объявляет — bool bError = false;
419 Объявляет — int16 Result = (int16)(FVMReflection(TestObj)->*"Int8Prop", &bError);
421 Вызывает TestResults.Add(TEXT("int16 int8 upcast Reading"), (!bError && Result == TargetResult))
428 Объявляет — int32 TargetResult = -131070;
429 Объявляет — UVMTestClassA* TestObj = NewObject<UVMTestClassA>();
431 Если (TestObj != NULL)
433   Записывает в TestObj->Int32Prop значение TargetResult
436 Объявляет — bool bError = false;
437 Объявляет — int32 Result = (int32)(FVMReflection(TestObj)->*"Int32Prop", &bError);
439 Вызывает TestResults.Add(TEXT("int32 Reading"), (!bError && Result == TargetResult))
444 Объявляет — int32 TargetResult = -131070;
445 Объявляет — UVMTestClassA* TestObj = NewObject<UVMTestClassA>();
447 Записывает в TestObj->Int32Prop значение 128
449 Объявляет — bool bError = false;
450 Объявляет — int32* Result = (int32*)(FVMReflection(TestObj)->*"Int32Prop", &bError);
452 Если (!bError && Result != NULL)
454   Записывает в *Result значение TargetResult
457 Вызывает TestResults.Add(TEXT("int32 Writing"), (!bError && TestObj->Int32Prop == TargetResult))
462 Объявляет — int32 TargetResult = -64;
463 Объявляет — UVMTestClassA* TestObj = NewObject<UVMTestClassA>();
465 Если (TestObj != NULL)
467   Записывает в TestObj->Int8Prop значение (int8)TargetResult
470 Объявляет — bool bError = false;
471 Объявляет — int32 Result = (int32)(FVMReflection(TestObj)->*"Int8Prop", &bError);
473 Вызывает TestResults.Add(TEXT("int32 int8 upcast Reading"), (!bError && Result == TargetResult))
478 Объявляет — int32 TargetResult = -1024;
479 Объявляет — UVMTestClassA* TestObj = NewObject<UVMTestClassA>();
481 Если (TestObj != NULL)
483   Записывает в TestObj->Int16Prop значение (int16)TargetResult
486 Объявляет — bool bError = false;
487 Объявляет — int32 Result = (int32)(FVMReflection(TestObj)->*"Int16Prop", &bError);
489 Вызывает TestResults.Add(TEXT("int32 int16 upcast Reading"), (!bError && Result == TargetResult))
496 Объявляет — int64 TargetResult = -8589934591ll;
497 Объявляет — UVMTestClassA* TestObj = NewObject<UVMTestClassA>();
499 Если (TestObj != NULL)
501   Записывает в TestObj->Int64Prop значение TargetResult
504 Объявляет — bool bError = false;
505 Объявляет — int64 Result = (int64)(FVMReflection(TestObj)->*"Int64Prop", &bError);
507 Вызывает TestResults.Add(TEXT("int64 Reading"), (!bError && Result == TargetResult))
512 Объявляет — int64 TargetResult = -8589934591ll;
513 Объявляет — UVMTestClassA* TestObj = NewObject<UVMTestClassA>();
515 Записывает в TestObj->Int64Prop значение 128
517 Объявляет — bool bError = false;
518 Объявляет — int64* Result = (int64*)(FVMReflection(TestObj)->*"Int64Prop", &bError);
520 Если (!bError && Result != NULL)
522   Записывает в *Result значение TargetResult
525 Вызывает TestResults.Add(TEXT("int64 Writing"), (!bError && TestObj->Int64Prop == TargetResult))
530 Объявляет — int64 TargetResult = -64;
531 Объявляет — UVMTestClassA* TestObj = NewObject<UVMTestClassA>();
533 Если (TestObj != NULL)
535   Записывает в TestObj->Int8Prop значение (int8)TargetResult
538 Объявляет — bool bError = false;
539 Объявляет — int64 Result = (int64)(FVMReflection(TestObj)->*"Int8Prop", &bError);
541 Вызывает TestResults.Add(TEXT("int64 int8 upcast Reading"), (!bError && Result == TargetResult))
546 Объявляет — int64 TargetResult = -1024;
547 Объявляет — UVMTestClassA* TestObj = NewObject<UVMTestClassA>();
549 Если (TestObj != NULL)
551   Записывает в TestObj->Int16Prop значение (int16)TargetResult
554 Объявляет — bool bError = false;
555 Объявляет — int64 Result = (int64)(FVMReflection(TestObj)->*"Int16Prop", &bError);
557 Вызывает TestResults.Add(TEXT("int64 int16 upcast Reading"), (!bError && Result == TargetResult))
562 Объявляет — int64 TargetResult = -1073741823;
563 Объявляет — UVMTestClassA* TestObj = NewObject<UVMTestClassA>();
565 Если (TestObj != NULL)
567   Записывает в TestObj->Int32Prop значение (int32)TargetResult
570 Объявляет — bool bError = false;
571 Объявляет — int64 Result = (int64)(FVMReflection(TestObj)->*"Int32Prop", &bError);
573 Вызывает TestResults.Add(TEXT("int64 int32 upcast Reading"), (!bError && Result == TargetResult))
580 Объявляет — float TargetResult = 12.8f;
581 Объявляет — UVMTestClassA* TestObj = NewObject<UVMTestClassA>();
583 Если (TestObj != NULL)
585   Записывает в TestObj->FloatProp значение TargetResult
588 Объявляет — bool bError = false;
589 Объявляет — float Result = (float)(FVMReflection(TestObj)->*"FloatProp", &bError);
591 Вызывает TestResults.Add(TEXT("Float Reading"), (!bError && Result == TargetResult))
596 Объявляет — float TargetResult = 6.4f;
597 Объявляет — UVMTestClassA* TestObj = NewObject<UVMTestClassA>();
599 Записывает в TestObj->FloatProp значение 12.8f
601 Объявляет — bool bError = false;
602 Объявляет — float* Result = (float*)(FVMReflection(TestObj)->*"FloatProp", &bError);
604 Если (!bError && Result != NULL)
606   Записывает в *Result значение TargetResult
609 Вызывает TestResults.Add(TEXT("Float Writing"), (!bError && TestObj->FloatProp == TargetResult))
616 Объявляет — double TargetResult = 12.8;
617 Объявляет — UVMTestClassA* TestObj = NewObject<UVMTestClassA>();
619 Если (TestObj != NULL)
621   Записывает в TestObj->DoubleProp значение TargetResult
624 Объявляет — bool bError = false;
625 Объявляет — double Result = (double)(FVMReflection(TestObj)->*"DoubleProp", &bError);
627 Вызывает TestResults.Add(TEXT("Double Reading"), (!bError && Result == TargetResult))
632 Объявляет — double TargetResult = 6.4;
633 Объявляет — UVMTestClassA* TestObj = NewObject<UVMTestClassA>();
635 Записывает в TestObj->DoubleProp значение 12.8
637 Объявляет — bool bError = false;
638 Объявляет — double* Result = (double*)(FVMReflection(TestObj)->*"DoubleProp", &bError);
640 Если (!bError && Result != NULL)
642   Записывает в *Result значение TargetResult
645 Вызывает TestResults.Add(TEXT("Double Writing"), (!bError && TestObj->DoubleProp == TargetResult))
650 Объявляет — double TargetResult = (double)12.8f;
651 Объявляет — UVMTestClassA* TestObj = NewObject<UVMTestClassA>();
653 Если (TestObj != NULL)
655   Записывает в TestObj->FloatProp значение (float)TargetResult
658 Объявляет — bool bError = false;
659 Объявляет — double Result = (double)(FVMReflection(TestObj)->*"FloatProp", &bError);
661 Вызывает TestResults.Add(TEXT("Double Float upcast Reading"), (!bError && Result == TargetResult))
668 Объявляет — bool TargetResults[5] = {false, true, false, false, true};
669 Объявляет — UVMTestClassA* TestObj = NewObject<UVMTestClassA>();
671 Если (TestObj != NULL)
673   Записывает в TestObj->bBoolPropA значение TargetResults[0]
674   Записывает в TestObj->bBoolPropB значение TargetResults[1]
675   Записывает в TestObj->bBoolPropC значение TargetResults[2]
676   Записывает в TestObj->bBoolPropD значение TargetResults[3]
677   Записывает в TestObj->bBoolPropE значение TargetResults[4]
680 Объявляет — bool bError = false;
681 Объявляет — bool Results[5];
683 Записывает в Results[0] значение (bool)(FVMReflection(TestObj)->*"bBoolPropA", &bError)
684 Записывает в Results[1] значение !(bError || !((bool)(FVMReflection(TestObj)->*"bBoolPropB", &bError)))
685 Записывает в Results[2] значение !(bError || !((bool)(FVMReflection(TestObj)->*"bBoolPropC", &bError)))
686 Записывает в Results[3] значение !(bError || !((bool)(FVMReflection(TestObj)->*"bBoolPropD", &bError)))
687 Записывает в Results[4] значение !(bError || !((bool)(FVMReflection(TestObj)->*"bBoolPropE", &bError)))
689 Вызывает TestResults.Add(TEXT("Bool reading"), (!bError && Results[0] == TargetResults[0] && Results[1] == TargetResults[1] && Results[2] == TargetResults[2] && Results[3] == TargetResults[3] && Results[4] == TargetResults[4]))
697 Объявляет — FName TargetResult = NAME_BeaconNetDriver;
698 Объявляет — UVMTestClassA* TestObj = NewObject<UVMTestClassA>();
700 Если (TestObj != NULL)
702   Записывает в TestObj->NameProp значение TargetResult
705 Объявляет — bool bError = false;
706 Объявляет — FName Result = (FName)(FVMReflection(TestObj)->*"NameProp", &bError);
708 Вызывает TestResults.Add(TEXT("Name Reading"), (!bError && Result == TargetResult))
713 Объявляет — FName TargetResult = NAME_Camera;
714 Объявляет — UVMTestClassA* TestObj = NewObject<UVMTestClassA>();
716 Записывает в TestObj->NameProp значение NAME_Cylinder
718 Объявляет — bool bError = false;
719 Объявляет — FName* Result = (FName*)(FVMReflection(TestObj)->*"NameProp", &bError);
721 Если (!bError && Result != NULL)
723   Записывает в *Result значение TargetResult
726 Вызывает TestResults.Add(TEXT("Name Writing"), (!bError && TestObj->NameProp == TargetResult))
733 Объявляет — FString TargetResult = TEXT("TargetResult");
734 Объявляет — UVMTestClassA* TestObj = NewObject<UVMTestClassA>();
736 Если (TestObj != NULL)
738   Записывает в TestObj->StringProp значение TargetResult
741 Объявляет — bool bError = false;
742 Объявляет — FString Result = (FString)(FVMReflection(TestObj)->*"StringProp", &bError);
744 Вызывает TestResults.Add(TEXT("FString Reading"), (!bError && Result == TargetResult))
749 Объявляет — FString TargetResult = TEXT("Expected");
750 Объявляет — UVMTestClassA* TestObj = NewObject<UVMTestClassA>();
752 Записывает в TestObj->StringProp значение TEXT("NotExpected")
754 Объявляет — bool bError = false;
755 Объявляет — FString* Result = (FString*)(FVMReflection(TestObj)->*"StringProp", &bError);
757 Если (!bError && Result != NULL)
759   Записывает в *Result значение TargetResult
762 Вызывает TestResults.Add(TEXT("FString Writing"), (!bError && TestObj->StringProp == TargetResult))
769 Объявляет — FText TargetResult = FText::FromString(TEXT("TargetResult"));
770 Объявляет — UVMTestClassA* TestObj = NewObject<UVMTestClassA>();
772 Если (TestObj != NULL)
774   Записывает в TestObj->TextProp значение TargetResult
777 Объявляет — bool bError = false;
778 Объявляет — FText Result = (FText)(FVMReflection(TestObj)->*"TextProp", &bError);
780 Вызывает TestResults.Add(TEXT("FText Reading"), (!bError && Result.EqualTo(TargetResult)))
785 Объявляет — FText TargetResult = FText::FromString(TEXT("Expected"));
786 Объявляет — UVMTestClassA* TestObj = NewObject<UVMTestClassA>();
788 Записывает в TestObj->TextProp значение FText::FromString(TEXT("NotExpected"))
790 Объявляет — bool bError = false;
791 Объявляет — FText* Result = (FText*)(FVMReflection(TestObj)->*"TextProp", &bError);
793 Если (!bError && Result != NULL)
795   Записывает в *Result значение TargetResult
798 Вызывает TestResults.Add(TEXT("FText Writing"), (!bError && TestObj->TextProp.EqualTo(TargetResult)))
809 Объявляет — UVMTestClassA* TestObj = NewObject<UVMTestClassA>();
810 Объявляет — bool bError = false;
812 Операция — (void)(uint8)((FVMReflection(TestObj)->*"BytePropArray")["uint8"], &bError)
814 Вызывает TestResults.Add(TEXT("Bad static array access (no element)"), bError)
819 Объявляет — UVMTestClassA* TestObj = NewObject<UVMTestClassA>();
820 Объявляет — bool bError = false;
822 Операция — (void)(uint8)(FVMReflection(TestObj)->*"BytePropArray", &bError)
824 Вызывает TestResults.Add(TEXT("Bad static array access (no type verification)"), bError)
830 Объявляет — uint8 TargetResults[4] = {128, 64, 32, 16};
831 Объявляет — UVMTestClassA* TestObj = NewObject<UVMTestClassA>();
833 Если (TestObj != NULL)
835   Записывает в TestObj->BytePropArray[0] значение TargetResults[0]
836   Записывает в TestObj->BytePropArray[1] значение TargetResults[1]
837   Записывает в TestObj->BytePropArray[2] значение TargetResults[2]
838   Записывает в TestObj->BytePropArray[3] значение TargetResults[3]
841 Объявляет — bool bError[4] = {false, false, false, false};
842 Объявляет — uint8 Results[4];
844 Записывает в Results[0] значение (uint8)((FVMReflection(TestObj)->*"BytePropArray")["uint8"][0], &bError[0])
845 Записывает в Results[1] значение (uint8)((FVMReflection(TestObj)->*"BytePropArray")["uint8"][1], &bError[1])
846 Записывает в Results[2] значение (uint8)((FVMReflection(TestObj)->*"BytePropArray")["uint8"][2], &bError[2])
847 Записывает в Results[3] значение (uint8)((FVMReflection(TestObj)->*"BytePropArray")["uint8"][3], &bError[3])
849 Вызывает TestResults.Add(TEXT("Static Array Reading"), (!bError[0] && Results[0] == TargetResults[0]) && (!bError[1] && Results[1] == TargetResults[1]) && (!bError[2] && Results[2] == TargetResults[2]) && (!bError[3] && Results[3] == TargetResults[3]))
856 Объявляет — uint8 TargetResults[4] = {31, 15, 24, 47};
857 Объявляет — UVMTestClassA* TestObj = NewObject<UVMTestClassA>();
859 Записывает в TestObj->BytePropArray[0] значение 128
860 Записывает в TestObj->BytePropArray[1] значение 128
861 Записывает в TestObj->BytePropArray[2] значение 128
862 Записывает в TestObj->BytePropArray[3] значение 128
864 Объявляет — bool bError[4] = {false, false, false, false};
865 Объявляет — uint8* Results[4];
867 Записывает в Results[0] значение (uint8*)((FVMReflection(TestObj)->*"BytePropArray")["uint8"][0], &bError[0])
868 Записывает в Results[1] значение (uint8*)((FVMReflection(TestObj)->*"BytePropArray")["uint8"][1], &bError[1])
869 Записывает в Results[2] значение (uint8*)((FVMReflection(TestObj)->*"BytePropArray")["uint8"][2], &bError[2])
870 Записывает в Results[3] значение (uint8*)((FVMReflection(TestObj)->*"BytePropArray")["uint8"][3], &bError[3])
872 Цикл — for (int32 i=0; i<UE_ARRAY_COUNT(Results); i++)
874   Если (!bError[i] && Results[i] != NULL)
876     Записывает в *Results[i] значение TargetResults[i]
880 Вызывает TestResults.Add(TEXT("Static Array Writing"), (!bError[0] && TestObj->BytePropArray[0] == TargetResults[0]) && (!bError[1] && TestObj->BytePropArray[1] == TargetResults[1]) && (!bError[2] && TestObj->BytePropArray[2] == TargetResults[2]) && (!bError[3] && TestObj->BytePropArray[3] == TargetResults[3]))
889 Объявляет — UObject* TargetResults[2] = {UObject::StaticClass(), AActor::StaticClass()};
890 Объявляет — UVMTestClassA* TestObjA = NewObject<UVMTestClassA>();
891 Объявляет — UVMTestClassB* TestObjB[2] = {NewObject<UVMTestClassB>(), NewObject<UVMTestClassB>()};
893 Если (TestObjA != NULL)
895   Записывает в TestObjA->ObjectPropArray[0] значение TestObjB[0]
896   Записывает в TestObjA->ObjectPropArray[1] значение TestObjB[1]
898   Записывает в TestObjB[0]->BObjectRef значение TargetResults[0]
899   Записывает в TestObjB[1]->BObjectRef значение TargetResults[1]
902 Объявляет — bool bError[2] = {false, false};
903 Объявляет — UObject* Results[2];
905 Записывает в Results[0] значение (UObject*)((FVMReflection(TestObjA)->*"ObjectPropArray")["UObject*"][0]->*"BObjectRef", &bError[0]); Results[1] = (UObject*)((FVMReflection(TestObjA)->*"ObjectPropArray")["UObject*"][1]->*"BObjectRef", &bError[1]); TestResults.Add(TEXT("Static Object Array Reflection"), (!bError[0] && Results[0] == TargetResults[0]) && (!bError[1] && Results[1] == TargetResults[1])); } // Bad dynamic array access (no element selected) { UVMTestClassA* TestObj = NewObject<UVMTestClassA>(); bool bError = false; (void)(uint8)((FVMReflection(TestObj)->*"DynBytePropArray")["uint8"], &bError); TestResults.Add(TEXT("Bad dynamic array access (no element)"), bError); } // Bad dynamic array access (no type verification) { UVMTestClassA* TestObj = NewObject<UVMTestClassA>(); bool bError = false; (void)(uint8)(FVMReflection(TestObj)->*"DynBytePropArray", &bError); TestResults.Add(TEXT("Bad dynamic array access (no type verification)"), bError); } // Dynamic array reading { uint8 TargetResults[4] = {128, 64, 32, 16}; UVMTestClassA* TestObj = NewObject<UVMTestClassA>(); if (TestObj != NULL) { TestObj->DynBytePropArray.Empty(); TestObj->DynBytePropArray.AddZeroed(4); TestObj->DynBytePropArray[0] = TargetResults[0]; TestObj->DynBytePropArray[1] = TargetResults[1]; TestObj->DynBytePropArray[2] = TargetResults[2]; TestObj->DynBytePropArray[3] = TargetResults[3]; } bool bError[4] = {false, false, false, false}; uint8 Results[4]; Results[0] = (uint8)((FVMReflection(TestObj)->*"DynBytePropArray")["uint8"][0], &bError[0]); Results[1] = (uint8)((FVMReflection(TestObj)->*"DynBytePropArray")["uint8"][1], &bError[1]); Results[2] = (uint8)((FVMReflection(TestObj)->*"DynBytePropArray")["uint8"][2], &bError[2]); Results[3] = (uint8)((FVMReflection(TestObj)->*"DynBytePropArray")["uint8"][3], &bError[3]); TestResults.Add(TEXT("Dynamic Array Reading"), (!bError[0] && Results[0] == TargetResults[0]) && (!bError[1] && Results[1] == TargetResults[1]) && (!bError[2] && Results[2] == TargetResults[2]) && (!bError[3] && Results[3] == TargetResults[3])); } // Dynamic array writing { uint8 TargetResults[4] = {31, 15, 24, 47}; UVMTestClassA* TestObj = NewObject<UVMTestClassA>(); TestObj->DynBytePropArray.Empty(); TestObj->DynBytePropArray.AddZeroed(4); TestObj->DynBytePropArray[0] = 128; TestObj->DynBytePropArray[1] = 128; TestObj->DynBytePropArray[2] = 128; TestObj->DynBytePropArray[3] = 128; bool bError[4] = {false, false, false, false}; uint8* Results[4]; Results[0] = (uint8*)((FVMReflection(TestObj)->*"DynBytePropArray")["uint8"][0], &bError[0]); Results[1] = (uint8*)((FVMReflection(TestObj)->*"DynBytePropArray")["uint8"][1], &bError[1]); Results[2] = (uint8*)((FVMReflection(TestObj)->*"DynBytePropArray")["uint8"][2], &bError[2]); Results[3] = (uint8*)((FVMReflection(TestObj)->*"DynBytePropArray")["uint8"][3], &bError[3]); for (int32 i=0; i<UE_ARRAY_COUNT(Results); i++) { if (!bError[i] && Results[i] != NULL) { *Results[i] = TargetResults[i]; } } TestResults.Add(TEXT("Dynamic Array Writing"), (!bError[0] && TestObj->DynBytePropArray[0] == TargetResults[0]) && (!bError[1] && TestObj->DynBytePropArray[1] == TargetResults[1]) && (!bError[2] && TestObj->DynBytePropArray[2] == TargetResults[2]) && (!bError[3] && TestObj->DynBytePropArray[3] == TargetResults[3])); } // Dynamic bool array reading { bool TargetResults[4] = {true, false, false, true}; UVMTestClassA* TestObj = NewObject<UVMTestClassA>(); if (TestObj != NULL) { TestObj->DynBoolPropArray.Empty(); TestObj->DynBoolPropArray.AddZeroed(4); TestObj->DynBoolPropArray[0] = TargetResults[0]; TestObj->DynBoolPropArray[1] = TargetResults[1]; TestObj->DynBoolPropArray[2] = TargetResults[2]; TestObj->DynBoolPropArray[3] = TargetResults[3]; } bool bError[4] = {false, false, false, false}; bool Results[4]; Results[0] = (bool)((FVMReflection(TestObj)->*"DynBoolPropArray")["bool"][0], &bError[0]); Results[1] = (bool)((FVMReflection(TestObj)->*"DynBoolPropArray")["bool"][1], &bError[1]); Results[2] = (bool)((FVMReflection(TestObj)->*"DynBoolPropArray")["bool"][2], &bError[2]); Results[3] = (bool)((FVMReflection(TestObj)->*"DynBoolPropArray")["bool"][3], &bError[3]); TestResults.Add(TEXT("Dynamic Bool Array Reading"), (!bError[0] && Results[0] == TargetResults[0]) && (!bError[1] && Results[1] == TargetResults[1]) && (!bError[2] && Results[2] == TargetResults[2]) && (!bError[3] && Results[3] == TargetResults[3])); } // Dynamic object array reflection { UObject* TargetResults[2] = {UObject::StaticClass(), AActor::StaticClass()}; UVMTestClassA* TestObjA = NewObject<UVMTestClassA>(); UVMTestClassB* TestObjB[2] = {NewObject<UVMTestClassB>(), NewObject<UVMTestClassB>()}; if (TestObjA != NULL) { TestObjA->DynObjectPropArray.Empty()
1038 Вызывает TestObjA->DynObjectPropArray.AddZeroed(2)
1040 Записывает в TestObjA->DynObjectPropArray[0] значение TestObjB[0]
1041 Записывает в TestObjA->DynObjectPropArray[1] значение TestObjB[1]
1043 Записывает в TestObjB[0]->BObjectRef значение TargetResults[0]
1044 Записывает в TestObjB[1]->BObjectRef значение TargetResults[1]
1047 Объявляет — bool bError[2] = {false, false};
1048 Объявляет — UObject* Results[2];
1050 Записывает в Results[0] значение (UObject*)((FVMReflection(TestObjA)->*"DynObjectPropArray")["UObject*"][0]->*"BObjectRef", &bError[0]); Results[1] = (UObject*)((FVMReflection(TestObjA)->*"DynObjectPropArray")["UObject*"][1]->*"BObjectRef", &bError[1]); TestResults.Add(TEXT("Dynamic Object Array Reflection"), (!bError[0] && Results[0] == TargetResults[0]) && (!bError[1] && Results[1] == TargetResults[1])); } // Dynamic array type verification (bool) { bool TargetResult = true; UVMTestClassA* TestObj = NewObject<UVMTestClassA>(); if (TestObj != NULL) { TestObj->DynBoolPropArray.Empty(); TestObj->DynBoolPropArray.AddZeroed(1); TestObj->DynBoolPropArray[0] = TargetResult; } bool bError = false; bool Result; Result = (bool)((FVMReflection(TestObj)->*"DynBoolPropArray")["bool"][0], &bError); TestResults.Add(TEXT("Dynamic Array Type Verify (bool)"), (!bError && Result == TargetResult)); } // Dynamic array type verification (FName) { FName TargetResult = NAME_Camera; UVMTestClassA* TestObj = NewObject<UVMTestClassA>(); if (TestObj != NULL) { TestObj->DynNamePropArray.Empty(); TestObj->DynNamePropArray.AddZeroed(1); TestObj->DynNamePropArray[0] = TargetResult; } bool bError = false; FName Result; Result = (FName)((FVMReflection(TestObj)->*"DynNamePropArray")["FName"][0], &bError); TestResults.Add(TEXT("Dynamic Array Type Verify (FName)"), (!bError && Result == TargetResult)); } // Dynamic array type verification (byte) { uint8 TargetResult = 92; UVMTestClassA* TestObj = NewObject<UVMTestClassA>(); if (TestObj != NULL) { TestObj->DynBytePropArray.Empty(); TestObj->DynBytePropArray.AddZeroed(1); TestObj->DynBytePropArray[0] = TargetResult; } bool bError = false; uint8 Result; Result = (uint8)((FVMReflection(TestObj)->*"DynBytePropArray")["uint8"][0], &bError); TestResults.Add(TEXT("Dynamic Array Type Verify (byte)"), (!bError && Result == TargetResult)); } // Dynamic array type verification (double) { double TargetResult = 9.2; UVMTestClassA* TestObj = NewObject<UVMTestClassA>(); if (TestObj != NULL) { TestObj->DynDoublePropArray.Empty(); TestObj->DynDoublePropArray.AddZeroed(1); TestObj->DynDoublePropArray[0] = TargetResult; } bool bError = false; double Result; Result = (double)((FVMReflection(TestObj)->*"DynDoublePropArray")["double"][0], &bError); TestResults.Add(TEXT("Dynamic Array Type Verify (double)"), (!bError && Result == TargetResult)); } // Dynamic array type verification (float) { float TargetResult = 8.4f; UVMTestClassA* TestObj = NewObject<UVMTestClassA>(); if (TestObj != NULL) { TestObj->DynFloatPropArray.Empty(); TestObj->DynFloatPropArray.AddZeroed(1); TestObj->DynFloatPropArray[0] = TargetResult; } bool bError = false; float Result; Result = (float)((FVMReflection(TestObj)->*"DynFloatPropArray")["float"][0], &bError); TestResults.Add(TEXT("Dynamic Array Type Verify (float)"), (!bError && Result == TargetResult)); } // Dynamic array type verification (int16) { int16 TargetResult = 512; UVMTestClassA* TestObj = NewObject<UVMTestClassA>(); if (TestObj != NULL) { TestObj->DynInt16PropArray.Empty(); TestObj->DynInt16PropArray.AddZeroed(1); TestObj->DynInt16PropArray[0] = TargetResult; } bool bError = false; int16 Result; Result = (int16)((FVMReflection(TestObj)->*"DynInt16PropArray")["int16"][0], &bError); TestResults.Add(TEXT("Dynamic Array Type Verify (int16)"), (!bError && Result == TargetResult)); } // Dynamic array type verification (int64) { int64 TargetResult = 982987423; UVMTestClassA* TestObj = NewObject<UVMTestClassA>(); if (TestObj != NULL) { TestObj->DynInt64PropArray.Empty(); TestObj->DynInt64PropArray.AddZeroed(1); TestObj->DynInt64PropArray[0] = TargetResult; } bool bError = false; int64 Result; Result = (int64)((FVMReflection(TestObj)->*"DynInt64PropArray")["int64"][0], &bError); TestResults.Add(TEXT("Dynamic Array Type Verify (int64)"), (!bError && Result == TargetResult)); } // Dynamic array type verification (int8) { int8 TargetResult = 42; UVMTestClassA* TestObj = NewObject<UVMTestClassA>(); if (TestObj != NULL) { TestObj->DynInt8PropArray.Empty(); TestObj->DynInt8PropArray.AddZeroed(1); TestObj->DynInt8PropArray[0] = TargetResult; } bool bError = false; int8 Result; Result = (int8)((FVMReflection(TestObj)->*"DynInt8PropArray")["int8"][0], &bError); TestResults.Add(TEXT("Dynamic Array Type Verify (int8)"), (!bError && Result == TargetResult)); } // Dynamic array type verification (int32) { int32 TargetResult = 65538; UVMTestClassA* TestObj = NewObject<UVMTestClassA>(); if (TestObj != NULL) { TestObj->DynIntPropArray.Empty(); TestObj->DynIntPropArray.AddZeroed(1); TestObj->DynIntPropArray[0] = TargetResult; } bool bError = false; int32 Result; Result = (int32)((FVMReflection(TestObj)->*"DynIntPropArray")["int32"][0], &bError); TestResults.Add(TEXT("Dynamic Array Type Verify (int32)"), (!bError && Result == TargetResult)); } // Dynamic array type verification (uint16) { uint16 TargetResult = 1024; UVMTestClassA* TestObj = NewObject<UVMTestClassA>(); if (TestObj != NULL) { TestObj->DynUInt16PropArray.Empty(); TestObj->DynUInt16PropArray.AddZeroed(1); TestObj->DynUInt16PropArray[0] = TargetResult; } bool bError = false; uint16 Result; Result = (uint16)((FVMReflection(TestObj)->*"DynUInt16PropArray")["uint16"][0], &bError); TestResults.Add(TEXT("Dynamic Array Type Verify (uint16)"), (!bError && Result == TargetResult)); } // Dynamic array type verification (uint32) { uint32 TargetResult = 65539; UVMTestClassA* TestObj = NewObject<UVMTestClassA>(); if (TestObj != NULL) { TestObj->DynUIntPropArray.Empty(); TestObj->DynUIntPropArray.AddZeroed(1); TestObj->DynUIntPropArray[0] = TargetResult; } bool bError = false; uint32 Result; Result = (uint32)((FVMReflection(TestObj)->*"DynUIntPropArray")["uint32"][0], &bError); TestResults.Add(TEXT("Dynamic Array Type Verify (uint32)"), (!bError && Result == TargetResult)); } // Dynamic array type verification (uint64) { uint64 TargetResult = 89389732783ULL; UVMTestClassA* TestObj = NewObject<UVMTestClassA>(); if (TestObj != NULL) { TestObj->DynUInt64PropArray.Empty(); TestObj->DynUInt64PropArray.AddZeroed(1); TestObj->DynUInt64PropArray[0] = TargetResult; } bool bError = false; uint64 Result; Result = (uint64)((FVMReflection(TestObj)->*"DynUInt64PropArray")["uint64"][0], &bError); TestResults.Add(TEXT("Dynamic Array Type Verify (uint64)"), (!bError && Result == TargetResult)); } // Dynamic array type verification (UObject*) { UObject* TargetResult = AActor::StaticClass(); UVMTestClassA* TestObj = NewObject<UVMTestClassA>(); if (TestObj != NULL) { TestObj->DynObjectPropArray.Empty(); TestObj->DynObjectPropArray.AddZeroed(1); TestObj->DynObjectPropArray[0] = TargetResult; } bool bError = false; UObject* Result; Result = (UObject*)((FVMReflection(TestObj)->*"DynObjectPropArray")["UObject*"][0], &bError); TestResults.Add(TEXT("Dynamic Array Type Verify (UObject*)"), (!bError && Result == TargetResult)); } // Dynamic array type verification (FString) { FString TargetResult = TEXT("blah")
1334 Объявляет — UVMTestClassA* TestObj = NewObject<UVMTestClassA>();
1336 Если (TestObj != NULL)
1338   Вызывает TestObj->DynStringPropArray.Empty()
1339   Вызывает TestObj->DynStringPropArray.AddZeroed(1)
1341   Записывает в TestObj->DynStringPropArray[0] значение TargetResult
1344 Объявляет — bool bError = false;
1345 Объявляет — FString Result;
1347 Записывает в Result значение (FString)((FVMReflection(TestObj)->*"DynStringPropArray")["FString"][0], &bError)
1349 Вызывает TestResults.Add(TEXT("Dynamic Array Type Verify (FString)"), (!bError && Result == TargetResult))
```

<a id="sym-536075"></a>

## UVMTestClassA::UVMTestClassA

Plugins/NetcodeUnitTest/NetcodeUnitTest/Source/NetcodeUnitTest/Private/UnitTests/VMReflection.cpp, строка 1680 · function

```
UVMTestClassA::UVMTestClassA(const FObjectInitializer & ObjectInitializer)
```

AST · строки 1680–1683

```
1681 Инициализирует — : Super(ObjectInitializer)
1682 Пустое тело функции.
```

<a id="sym-536076"></a>

## UVMTestClassB::UVMTestClassB

Plugins/NetcodeUnitTest/NetcodeUnitTest/Source/NetcodeUnitTest/Private/UnitTests/VMReflection.cpp, строка 1685 · function

```
UVMTestClassB::UVMTestClassB(const FObjectInitializer & ObjectInitializer)
```

AST · строки 1685–1688

```
1686 Инициализирует — : Super(ObjectInitializer)
1687 Пустое тело функции.
```

<a id="sym-536077"></a>

## FNUTModuleInterface::FNUTModuleInterface

Plugins/NetcodeUnitTest/NetcodeUnitTest/Source/NetcodeUnitTest/Public/INetcodeUnitTest.h, строка 19 · function

```
FNUTModuleInterface::FNUTModuleInterface()
```

AST · строки 19–22

```
20 Инициализирует — : ModuleName(nullptr)
21 Пустое тело функции.
```

<a id="sym-536078"></a>

## FNUTModuleInterface::FNUTModuleInterface

Plugins/NetcodeUnitTest/NetcodeUnitTest/Source/NetcodeUnitTest/Public/INetcodeUnitTest.h, строка 28 · function

```
FNUTModuleInterface::FNUTModuleInterface(const TCHAR * InModuleName)
```

AST · строки 28–31

```
29 Инициализирует — : ModuleName(InModuleName)
30 Пустое тело функции.
```

<a id="sym-536079"></a>

## FNUTModuleInterface::StartupModule

Plugins/NetcodeUnitTest/NetcodeUnitTest/Source/NetcodeUnitTest/Public/INetcodeUnitTest.h, строка 33 · prototype

```
void FNUTModuleInterface::StartupModule()
```

[Разбор связанной реализации](symbols-0536.md#sym-535863)

<a id="sym-536080"></a>

## FNUTModuleInterface::ShutdownModule

Plugins/NetcodeUnitTest/NetcodeUnitTest/Source/NetcodeUnitTest/Public/INetcodeUnitTest.h, строка 35 · prototype

```
void FNUTModuleInterface::ShutdownModule()
```

[Разбор связанной реализации](symbols-0536.md#sym-535864)

<a id="sym-536081"></a>

## INetcodeUnitTest::INetcodeUnitTest

Plugins/NetcodeUnitTest/NetcodeUnitTest/Source/NetcodeUnitTest/Public/INetcodeUnitTest.h, строка 50 · function

```
INetcodeUnitTest::INetcodeUnitTest()
```

AST · строки 50–53

```
51 Инициализирует — : FNUTModuleInterface(TEXT("NetcodeUnitTest"))
52 Пустое тело функции.
```

<a id="sym-536082"></a>

## INetcodeUnitTest::Get

Plugins/NetcodeUnitTest/NetcodeUnitTest/Source/NetcodeUnitTest/Public/INetcodeUnitTest.h, строка 55 · function

```
INetcodeUnitTest & INetcodeUnitTest::Get()
```

Границы Ctags · строки 55–58

```
57 Возвращает FModuleManager::LoadModuleChecked<INetcodeUnitTest>("NetcodeUnitTest")
```

<a id="sym-536083"></a>

## INetcodeUnitTest::IsAvailable

Plugins/NetcodeUnitTest/NetcodeUnitTest/Source/NetcodeUnitTest/Public/INetcodeUnitTest.h, строка 60 · function

```
bool INetcodeUnitTest::IsAvailable()
```

AST · строки 60–63

```
62 Возвращает FModuleManager::Get().IsModuleLoaded("NetcodeUnitTest")
```

<a id="sym-536084"></a>

## ENUM_CLASS_FLAGS

Plugins/NetcodeUnitTest/NetcodeUnitTest/Source/NetcodeUnitTest/Public/NUTEnum.h, строка 39 · prototype

```
ENUM_CLASS_FLAGS(EMinClientFlags)
```

[Одноимённые определения макроса](macros.md#macro-508)

Комментарий исходника

```
Required for bitwise operations with the above enum
```

<a id="sym-536085"></a>

## ENUM_CLASS_FLAGS

Plugins/NetcodeUnitTest/NetcodeUnitTest/Source/NetcodeUnitTest/Public/NUTEnum.h, строка 101 · prototype

```
ENUM_CLASS_FLAGS(EUnitTestFlags)
```

[Одноимённые определения макроса](macros.md#macro-508)

Комментарий исходника

```
Required for bitwise operations with the above enum
```

<a id="sym-536086"></a>

## GetUnitTestFlagName

Plugins/NetcodeUnitTest/NetcodeUnitTest/Source/NetcodeUnitTest/Public/NUTEnum.h, строка 107 · prototype

```
FString GetUnitTestFlagName(EUnitTestFlags Flag)
```

[Разбор связанной реализации](symbols-0536.md#sym-535661)

Комментарий исходника

```
Used to get name values for the above enum
```

<a id="sym-536087"></a>

## FromUnitTestFlags

Plugins/NetcodeUnitTest/NetcodeUnitTest/Source/NetcodeUnitTest/Public/NUTEnum.h, строка 112 · prototype

```
EMinClientFlags FromUnitTestFlags(EUnitTestFlags Flags)
```

[Разбор связанной реализации](symbols-0536.md#sym-535660)

Комментарий исходника

```
Converts any EUnitTestFlags values, to their EMinClientFlags equivalent
```

<a id="sym-536088"></a>

## ValidateMinFlags

Plugins/NetcodeUnitTest/NetcodeUnitTest/Source/NetcodeUnitTest/Public/NUTEnum.h, строка 126 · function

```
EMinClientFlags ValidateMinFlags(EMinClientFlags RuntimeFlags=EMinClientFlags::None)
```

AST · строки 126–160

```
129 Операция — #define FLAG_ASSERT(Condition, Message) \ { \ struct CompileTimeAssert \ { \ void NeverCalled() \ { \ constexpr EMinClientFlags MinClientFlags = CompileTimeFlags; \ static_assert(CompileTimeFlags == EMinClientFlags::None || (Condition), Message); \ } \ }; \ \ if (RuntimeFlags != EMinClientFlags::None) \ { \ EMinClientFlags MinClientFlags = RuntimeFlags; \ UNIT_ASSERT(Condition); \ } \ }
148 Вызывает FLAG_ASSERT(!(MinClientFlags & EMinClientFlags::DumpReceivedRPC) || !!(MinClientFlags & EMinClientFlags::NotifyProcessNetEvent), "If you want to dump received RPC's, you need to hook NotifyProcessEvent")
151 Вызывает FLAG_ASSERT(!(MinClientFlags & EMinClientFlags::AcceptRPCs) || !!(MinClientFlags & EMinClientFlags::AcceptActors), "You can't accept RPC's, without accepting actors")
154 Вызывает FLAG_ASSERT(!(MinClientFlags & EMinClientFlags::NotifyNetActors) || !!(MinClientFlags & EMinClientFlags::AcceptActors), "You can't get net actor notifications, unless you accept actors")
157 Операция — #undef FLAG_ASSERT
159 Возвращает CompileTimeFlags | RuntimeFlags
```

<a id="sym-536089"></a>

## FDynamicOutputDevice::FDynamicOutputDevice

Plugins/NetcodeUnitTest/NetcodeUnitTest/Source/NetcodeUnitTest/Public/NUTUtil.h, строка 29 · function

```
FDynamicOutputDevice::FDynamicOutputDevice()
```

AST · строки 29–31

```
30 Пустое тело функции.
```

<a id="sym-536090"></a>

## FDynamicOutputDevice::Serialize

Plugins/NetcodeUnitTest/NetcodeUnitTest/Source/NetcodeUnitTest/Public/NUTUtil.h, строка 33 · function

```
void FDynamicOutputDevice::Serialize(const TCHAR * V,ELogVerbosity::Type Verbosity,const FName & Category)
```

Передаёт управление OnSerialize.Broadcast с аргументами V, Verbosity, Category. Сам вызов записан как отдельная инструкция.

AST · строки 33–36

```
35 Вызывает OnSerialize.Broadcast(V, Verbosity, Category)
```

<a id="sym-536091"></a>

## FDynamicOutputDevice::Flush

Plugins/NetcodeUnitTest/NetcodeUnitTest/Source/NetcodeUnitTest/Public/NUTUtil.h, строка 38 · function

```
void FDynamicOutputDevice::Flush()
```

Передаёт управление OnFlush.Broadcast без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 38–41

```
40 Вызывает OnFlush.Broadcast()
```

<a id="sym-536092"></a>

## FDynamicOutputDevice::TearDown

Plugins/NetcodeUnitTest/NetcodeUnitTest/Source/NetcodeUnitTest/Public/NUTUtil.h, строка 43 · function

```
void FDynamicOutputDevice::TearDown()
```

Передаёт управление OnTearDown.Broadcast без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 43–46

```
45 Вызывает OnTearDown.Broadcast()
```

<a id="sym-536093"></a>

## FDynamicOutputDevice::DECLARE_MULTICAST_DELEGATE_ThreeParams

Plugins/NetcodeUnitTest/NetcodeUnitTest/Source/NetcodeUnitTest/Public/NUTUtil.h, строка 49 · prototype

```
FDynamicOutputDevice::DECLARE_MULTICAST_DELEGATE_ThreeParams(FOnSerialize,const TCHAR *,ELogVerbosity::Type,const FName &)
```

Явное объявление · строки 49–49

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnSerialize,const TCHAR *,ELogVerbosity::Type,const FName &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:67  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type, Param2Type, Param3Type))
```

<a id="sym-536094"></a>

## FDynamicOutputDevice::DECLARE_MULTICAST_DELEGATE

Plugins/NetcodeUnitTest/NetcodeUnitTest/Source/NetcodeUnitTest/Public/NUTUtil.h, строка 51 · prototype

```
FDynamicOutputDevice::DECLARE_MULTICAST_DELEGATE(FOnFlushOrTearDown)
```

Явное объявление · строки 51–51

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnFlushOrTearDown). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:23  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void())
```

<a id="sym-536095"></a>

## FHookOutputDevice::FHookOutputDevice

Plugins/NetcodeUnitTest/NetcodeUnitTest/Source/NetcodeUnitTest/Public/NUTUtil.h, строка 68 · function

```
FHookOutputDevice::FHookOutputDevice()
```

AST · строки 68–71

```
69 Инициализирует — : OriginalDevice(nullptr)
70 Пустое тело функции.
```

<a id="sym-536096"></a>

## FHookOutputDevice::HookDevice

Plugins/NetcodeUnitTest/NetcodeUnitTest/Source/NetcodeUnitTest/Public/NUTUtil.h, строка 73 · function

```
void FHookOutputDevice::HookDevice(FOutputDeviceError * OldDevice)
```

AST · строки 73–78

```
75 Вызывает check(OriginalDevice == nullptr)
77 Записывает в OriginalDevice значение OldDevice
```

<a id="sym-536097"></a>

## FHookOutputDevice::Serialize

Plugins/NetcodeUnitTest/NetcodeUnitTest/Source/NetcodeUnitTest/Public/NUTUtil.h, строка 80 · function

```
void FHookOutputDevice::Serialize(const TCHAR * V,ELogVerbosity::Type Verbosity,const class FName & Category)
```

AST · строки 80–86

```
82 Если (OriginalDevice != nullptr)
84   Вызывает OriginalDevice->Serialize(V, Verbosity, Category)
```

<a id="sym-536098"></a>

## FHookOutputDevice::Serialize

Plugins/NetcodeUnitTest/NetcodeUnitTest/Source/NetcodeUnitTest/Public/NUTUtil.h, строка 88 · function

```
void FHookOutputDevice::Serialize(const TCHAR * V,ELogVerbosity::Type Verbosity,const class FName & Category,const double Time)
```

AST · строки 88–94

```
90 Если (OriginalDevice != nullptr)
92   Вызывает OriginalDevice->Serialize(V, Verbosity, Category, Time)
```

<a id="sym-536099"></a>

## FHookOutputDevice::Flush

Plugins/NetcodeUnitTest/NetcodeUnitTest/Source/NetcodeUnitTest/Public/NUTUtil.h, строка 96 · function

```
void FHookOutputDevice::Flush()
```

AST · строки 96–102

```
98 Если (OriginalDevice != nullptr)
100   Вызывает OriginalDevice->Flush()
```

<a id="sym-536100"></a>

## FHookOutputDevice::TearDown

Plugins/NetcodeUnitTest/NetcodeUnitTest/Source/NetcodeUnitTest/Public/NUTUtil.h, строка 104 · function

```
void FHookOutputDevice::TearDown()
```

AST · строки 104–110

```
106 Если (OriginalDevice != nullptr)
108   Вызывает OriginalDevice->TearDown()
```

<a id="sym-536101"></a>

## FHookOutputDevice::Dump

Plugins/NetcodeUnitTest/NetcodeUnitTest/Source/NetcodeUnitTest/Public/NUTUtil.h, строка 112 · function

```
void FHookOutputDevice::Dump(class FArchive & Ar)
```

AST · строки 112–118

```
114 Если (OriginalDevice != nullptr)
116   Вызывает OriginalDevice->Dump(Ar)
```

<a id="sym-536102"></a>

## FHookOutputDevice::IsMemoryOnly

Plugins/NetcodeUnitTest/NetcodeUnitTest/Source/NetcodeUnitTest/Public/NUTUtil.h, строка 120 · function

```
bool FHookOutputDevice::IsMemoryOnly() const
```

AST · строки 120–130

```
122 Объявляет — bool bReturnVal = false;
124 Если (OriginalDevice != nullptr)
126   Записывает в bReturnVal значение OriginalDevice->IsMemoryOnly()
129 Возвращает bReturnVal
```

<a id="sym-536103"></a>

## FHookOutputDevice::CanBeUsedOnAnyThread

Plugins/NetcodeUnitTest/NetcodeUnitTest/Source/NetcodeUnitTest/Public/NUTUtil.h, строка 132 · function

```
bool FHookOutputDevice::CanBeUsedOnAnyThread() const
```

AST · строки 132–142

```
134 Объявляет — bool bReturnVal = false;
136 Если (OriginalDevice != nullptr)
138   Записывает в bReturnVal значение OriginalDevice->CanBeUsedOnAnyThread()
141 Возвращает bReturnVal
```

<a id="sym-536104"></a>

## FHookOutputDevice::HandleError

Plugins/NetcodeUnitTest/NetcodeUnitTest/Source/NetcodeUnitTest/Public/NUTUtil.h, строка 144 · function

```
void FHookOutputDevice::HandleError()
```

AST · строки 144–150

```
146 Если (OriginalDevice != nullptr)
148   Вызывает OriginalDevice->HandleError()
```

<a id="sym-536105"></a>

## FAssertHookDevice::FAssertHookDevice

Plugins/NetcodeUnitTest/NetcodeUnitTest/Source/NetcodeUnitTest/Public/NUTUtil.h, строка 165 · function

```
FAssertHookDevice::FAssertHookDevice()
```

AST · строки 165–167

```
166 Пустое тело функции.
```

<a id="sym-536106"></a>

## FAssertHookDevice::AddAssertHook

Plugins/NetcodeUnitTest/NetcodeUnitTest/Source/NetcodeUnitTest/Public/NUTUtil.h, строка 172 · prototype

```
void FAssertHookDevice::AddAssertHook(FString Assert)
```

[Разбор связанной реализации](symbols-0536.md#sym-535663)

Комментарий исходника

```
Adds a string to the list of disabled asserts - does a partial match when watching for the disabled assert
```

<a id="sym-536107"></a>

## FAssertHookDevice::IsAssertDisabled

Plugins/NetcodeUnitTest/NetcodeUnitTest/Source/NetcodeUnitTest/Public/NUTUtil.h, строка 174 · function

```
bool FAssertHookDevice::IsAssertDisabled(const TCHAR * V)
```

AST · строки 174–193

```
176 Объявляет — bool bReturnVal = false;
178 Перебор — for (auto CurEntry : DisabledAsserts)
180   Если (FCString::Stristr(V, *CurEntry) != nullptr)
182     Записывает в bReturnVal значение true
183     Выходит из ближайшего цикла или switch — break;
187 Если (bReturnVal)
189   Вызывает UE_LOGF(LogUnitTest, Log, "Blocking disabled assert: %ls", V)
192 Возвращает bReturnVal
```

<a id="sym-536108"></a>

## FAssertHookDevice::Serialize

Plugins/NetcodeUnitTest/NetcodeUnitTest/Source/NetcodeUnitTest/Public/NUTUtil.h, строка 195 · function

```
void FAssertHookDevice::Serialize(const TCHAR * V,ELogVerbosity::Type Verbosity,const class FName & Category)
```

AST · строки 195–201

```
197 Если (!IsAssertDisabled(V))
199   Вызывает FHookOutputDevice::Serialize(V, Verbosity, Category)
```

<a id="sym-536109"></a>

## FAssertHookDevice::Serialize

Plugins/NetcodeUnitTest/NetcodeUnitTest/Source/NetcodeUnitTest/Public/NUTUtil.h, строка 203 · function

```
void FAssertHookDevice::Serialize(const TCHAR * V,ELogVerbosity::Type Verbosity,const class FName & Category,const double Time)
```

AST · строки 203–209

```
205 Если (!IsAssertDisabled(V))
207   Вызывает FHookOutputDevice::Serialize(V, Verbosity, Category, Time)
```

<a id="sym-536110"></a>

## GetPrivate

Plugins/NetcodeUnitTest/NetcodeUnitTest/Source/NetcodeUnitTest/Public/NUTUtil.h, строка 222 · function

```
Accessor::Member GetPrivate(Accessor InAccessor)
```

AST · строки 222–225

```
224 Возвращает Member
```

<a id="sym-536111"></a>

## NUTUtil::GetActiveNetDriver

Plugins/NetcodeUnitTest/NetcodeUnitTest/Source/NetcodeUnitTest/Public/NUTUtil.h, строка 365 · function

```
UNetDriver * NUTUtil::GetActiveNetDriver(UWorld * InWorld)
```

AST · строки 365–380

```
367 Объявляет — UNetDriver* ReturnVal = NULL;
368 Объявляет — FWorldContext* WorldContext = GEngine->GetWorldContextFromWorld(InWorld);
370 Если (WorldContext != NULL && WorldContext->PendingNetGame != NULL && WorldContext->PendingNetGame->NetDriver != NULL)
372   Записывает в ReturnVal значение WorldContext->PendingNetGame->NetDriver
374 Иначе
374   Если (InWorld != NULL)
376     Записывает в ReturnVal значение InWorld->NetDriver
379 Возвращает ReturnVal
```

<a id="sym-536112"></a>

## NUTUtil::GetPrimaryWorld

Plugins/NetcodeUnitTest/NetcodeUnitTest/Source/NetcodeUnitTest/Public/NUTUtil.h, строка 382 · function

```
UWorld * NUTUtil::GetPrimaryWorld()
```

AST · строки 382–401

```
384 Объявляет — UWorld* ReturnVal = NULL;
386 Если (GEngine != NULL)
388   Цикл — for (auto It=GEngine->GetWorldContexts().CreateConstIterator(); It; ++It)
390     Объявляет — const FWorldContext& Context = *It;
392     Если ((Context.WorldType == EWorldType::Game || Context.WorldType == EWorldType::PIE) && Context.World())
394       Записывает в ReturnVal значение Context.World()
395       Выходит из ближайшего цикла или switch — break;
400 Возвращает ReturnVal
```

<a id="sym-536113"></a>

## NUTUtil::GetUnitTestClassDefList

Plugins/NetcodeUnitTest/NetcodeUnitTest/Source/NetcodeUnitTest/Public/NUTUtil.h, строка 408 · prototype

```
void NUTUtil::GetUnitTestClassDefList(TArray<UUnitTest * > & OutUnitTestClassDefaults)
```

[Разбор связанной реализации](symbols-0536.md#sym-535664)

Комментарий исходника

```
Outputs a full list of valid unit test class defaults, representing all unit tests which can be executed

@param OutUnitTestClassDefaults	The array that unit test class defaults should be output to
```

<a id="sym-536114"></a>

## NUTUtil::SortUnitTestClassDefList

Plugins/NetcodeUnitTest/NetcodeUnitTest/Source/NetcodeUnitTest/Public/NUTUtil.h, строка 415 · prototype

```
void NUTUtil::SortUnitTestClassDefList(TArray<UUnitTest * > & InUnitTestClassDefaults)
```

[Разбор связанной реализации](symbols-0536.md#sym-535665)

Комментарий исходника

```
Takes a list of unit test class defaults, and reorders them in a more readable way, based on type and implementation date

@param InUnitTestClassDefaults	The array of unit test class defaults to reorder
```

<a id="sym-536115"></a>

## NUTUtil::ParseValue

Plugins/NetcodeUnitTest/NetcodeUnitTest/Source/NetcodeUnitTest/Public/NUTUtil.h, строка 421 · function

```
bool NUTUtil::ParseValue(const TCHAR * Stream,const TCHAR * Match,TCHAR * Value,int32 MaxLen,bool bShouldStopOnComma=true)
```

AST · строки 421–547

```
423 Объявляет — bool bReturnVal = false;
424 Объявляет — const TCHAR* Found = FCString::Strifind(Stream, Match);
426 Если (Found != NULL)
428   Объявляет — const TCHAR* Start = Found + FCString::Strlen(Match);
433   Объявляет — bool bArgumentsQuoted = *Start == '"';
436   Объявляет — uint64 AllowedBacktraceCharactersCount = Found - Stream;
439   Объявляет — bool bFullyQuoted = // "Option=Value1 Value2" // ^~~~Found (AllowedBacktraceCharactersCount > 0 && (*(Found - 1) == '"')) // "-Option=Value1 Value2" // ^~~~Found || (AllowedBacktraceCharactersCount > 1 && ((*(Found - 1) == '-') && (*(Found - 2) == '"')));
447   Если (bArgumentsQuoted || bFullyQuoted)
450     Объявляет — int32 QuoteCharactersToSkip = bArgumentsQuoted ? 1 : 0;
451     Вызывает FCString::Strncpy(Value, Start + QuoteCharactersToSkip, MaxLen)
453     Записывает в Value[MaxLen-1] значение 0
455     Объявляет — TCHAR* EndQuote = FCString::Strstr(Value, TEXT("\x22"));
456     Объявляет — TCHAR* EscapedQuote = FCString::Strstr(Value, TEXT("\\\x22"));
457     Объявляет — bool bContainsEscapedQuotes = EscapedQuote != NULL;
460     Цикл с условием — while (EndQuote != NULL && EscapedQuote != NULL && EscapedQuote < EndQuote)
462       Объявляет — TCHAR* Temp = EscapedQuote + 2;
464       Записывает в EndQuote значение FCString::Strstr(Temp, TEXT("\x22"))
465       Записывает в EscapedQuote значение FCString::Strstr(Temp, TEXT("\\\x22"))
468     Если (EndQuote != NULL)
470       Записывает в *EndQuote значение 0
474     Если (bContainsEscapedQuotes)
476       Записывает в EscapedQuote значение FCString::Strstr(Value, TEXT("\\\x22"))
478       Цикл с условием — while (EscapedQuote != NULL)
480         Объявляет — TCHAR* Temp = EscapedQuote;
482         Цикл с условием — while (true)
484           Записывает в Temp[0] значение Temp[1]
486           Если (*(++Temp) == '\0')
488             Выходит из ближайшего цикла или switch — break;
492         Записывает в EscapedQuote значение FCString::Strstr(Value, TEXT("\\\x22"))
496   Иначе
499     Вызывает FCString::Strncpy(Value, Start, MaxLen)
501     Записывает в Value[MaxLen-1] значение 0
503     Объявляет — TCHAR* Temp = FCString::Strstr(Value, TEXT(" "));
505     Если (Temp != NULL)
507       Записывает в *Temp значение 0
510     Записывает в Temp значение FCString::Strstr(Value, TEXT("\r"))
512     Если (Temp != NULL)
514       Записывает в *Temp значение 0
517     Записывает в Temp значение FCString::Strstr(Value, TEXT("\n"))
519     Если (Temp != NULL)
521       Записывает в *Temp значение 0
524     Записывает в Temp значение FCString::Strstr(Value, TEXT("\t"))
526     Если (Temp != NULL)
528       Записывает в *Temp значение 0
532     Если (bShouldStopOnComma)
534       Записывает в Temp значение FCString::Strstr(Value, TEXT(","))
536       Если (Temp != NULL)
538         Записывает в *Temp значение 0
543   Записывает в bReturnVal значение true
546 Возвращает bReturnVal
```

<a id="sym-536116"></a>

## NUTUtil::ParseValue

Plugins/NetcodeUnitTest/NetcodeUnitTest/Source/NetcodeUnitTest/Public/NUTUtil.h, строка 552 · function

```
bool NUTUtil::ParseValue(const TCHAR * Stream,const TCHAR * Match,FString & Value,bool bShouldStopOnComma=true)
```

AST · строки 552–564

```
554 Объявляет — bool bReturnVal = false;
555 Объявляет — TCHAR Temp[4096] = TEXT("");
557 Если (ParseValue(Stream, Match, Temp, UE_ARRAY_COUNT(Temp), bShouldStopOnComma))
559   Записывает в Value значение Temp
560   Записывает в bReturnVal значение true
563 Возвращает bReturnVal
```

<a id="sym-536117"></a>

## NUTUtil::ParseEnum

Plugins/NetcodeUnitTest/NetcodeUnitTest/Source/NetcodeUnitTest/Public/NUTUtil.h, строка 575 · prototype

```
bool NUTUtil::ParseEnum(const TCHAR * Stream,const TCHAR * Match,const TCHAR * EnumName,uint64 & Value)
```

[Разбор связанной реализации](symbols-0536.md#sym-535669)

Комментарий исходника

```
Parses the value of specific enum, from the specified commandline stream

@param Stream	The stream to parse from (typically FCommandline::Get())
@param Match		The commandline option to match as the key specifying the value
@param EnumName	The name of the enum type
@param Value		Outputs the integer value of the enum, as specified on the commandline
@return			Whether or not an enum value was parsed successfully
```

<a id="sym-536118"></a>

## NUTUtil::SpecialLog

Plugins/NetcodeUnitTest/NetcodeUnitTest/Source/NetcodeUnitTest/Public/NUTUtil.h, строка 590 · prototype

```
void NUTUtil::SpecialLog(FOutputDeviceFile * Ar,const TCHAR * SpecialCategory,const TCHAR * Data,ELogVerbosity::Type Verbosity,const FName & Category)
```

[Разбор связанной реализации](symbols-0536.md#sym-535670)

Комментарий исходника

```
Puts out a log message to FOutputDeviceFile, with a special category prefix added.

For example:
[2017.02.27-15.09.15:999][  0][SpecialCategory]LogUnitTest: LogMessage

@param Ar				The FOutputDeviceFile archive to write to
@param SpecialCategory	The special category prefix to be added to the log message
@param Data				The log message
@param Verbosity			The verbosity of the log message
@param Category			The category of the log message
```

<a id="sym-536119"></a>

## NUTUtil::GetPackageModule

Plugins/NetcodeUnitTest/NetcodeUnitTest/Source/NetcodeUnitTest/Public/NUTUtil.h, строка 600 · prototype

```
FString NUTUtil::GetPackageModule(UPackage * Package,bool bVerifyModule=true)
```

[Разбор связанной реализации](symbols-0536.md#sym-535671)

Комментарий исходника

```
Get a module name from any UPackage - if it has one

@param Package			The package to be linked to a module
@param bVerifyModule		Whether or not to verify that the module is loaded (specify false, when using with Hot Reload code)
@return					The name of the module
```

<a id="sym-536120"></a>

## IMPLEMENT_GET_PRIVATE_VAR

Plugins/NetcodeUnitTest/NetcodeUnitTest/Source/NetcodeUnitTest/Public/NUTUtilDebug.h, строка 50 · prototype

```
IMPLEMENT_GET_PRIVATE_VAR(FStackTracker,bIsEnabled,bool)
```

[Одноимённые определения макроса](macros.md#macro-646)

Комментарий исходника

```
Enable access to FStackTracker.bIsEnabled
```

<a id="sym-536121"></a>

## GGlobalExec

Plugins/NetcodeUnitTest/NetcodeUnitTest/Source/NetcodeUnitTest/Public/NUTUtilDebug.h, строка 61 · prototype

```
DLLEXPORT bool GGlobalExec(UWorld * InWorld,const TCHAR * Cmd,FOutputDevice & Ar)
```

Реализация для этой записи пока не установлена.

<a id="sym-536122"></a>

## FScopedLog::FScopedLog

Plugins/NetcodeUnitTest/NetcodeUnitTest/Source/NetcodeUnitTest/Public/NUTUtilDebug.h, строка 90 · function

```
FScopedLog::FScopedLog()
```

AST · строки 90–96

```
91 Инициализирует — : LogCategories() , UnitTest(nullptr) , bRemoteLogging(false) , bSuppressLogging(false)
95 Пустое тело функции.
```

<a id="sym-536123"></a>

## FScopedLog::FScopedLog

Plugins/NetcodeUnitTest/NetcodeUnitTest/Source/NetcodeUnitTest/Public/NUTUtilDebug.h, строка 106 · function

```
FScopedLog::FScopedLog(const TArray<FString> & InLogCategories,UClientUnitTest * InUnitTest=nullptr,bool bInRemoteLogging=false)
```

Передаёт управление InternalConstruct с аргументами InLogCategories, InUnitTest, bInRemoteLogging. Сам вызов записан как отдельная инструкция.

AST · строки 106–110

```
109 Вызывает InternalConstruct(InLogCategories, InUnitTest, bInRemoteLogging)
```

<a id="sym-536124"></a>

## FScopedLog::FScopedLog

Plugins/NetcodeUnitTest/NetcodeUnitTest/Source/NetcodeUnitTest/Public/NUTUtilDebug.h, строка 113 · function

```
FScopedLog::FScopedLog(const FString InLogCategory,UClientUnitTest * InUnitTest=nullptr,bool bInRemoteLogging=false)
```

AST · строки 113–120

```
116 Объявляет — TArray<FString> TempLogCategories;
117 Вызывает TempLogCategories.Add(InLogCategory)
119 Вызывает InternalConstruct(TempLogCategories, InUnitTest, bInRemoteLogging)
```

<a id="sym-536125"></a>

## FScopedLog::InternalConstruct

Plugins/NetcodeUnitTest/NetcodeUnitTest/Source/NetcodeUnitTest/Public/NUTUtilDebug.h, строка 123 · prototype

```
void FScopedLog::InternalConstruct(const TArray<FString> & InLogCategories,UClientUnitTest * InUnitTest,bool bInRemoteLogging)
```

[Разбор связанной реализации](symbols-0536.md#sym-535673)

<a id="sym-536126"></a>

## FScopedLog::~FScopedLog

Plugins/NetcodeUnitTest/NetcodeUnitTest/Source/NetcodeUnitTest/Public/NUTUtilDebug.h, строка 126 · prototype

```
FScopedLog::~FScopedLog()
```

[Разбор связанной реализации](symbols-0536.md#sym-535674)

<a id="sym-536127"></a>

## FScopedLogSuppress::FScopedLogSuppress

Plugins/NetcodeUnitTest/NetcodeUnitTest/Source/NetcodeUnitTest/Public/NUTUtilDebug.h, строка 149 · function

```
FScopedLogSuppress::FScopedLogSuppress(const TArray<FString> & InLogCategories,UClientUnitTest * InUnitTest=nullptr,bool bInRemoteLogging=false)
```

Границы Ctags · строки 149–156

```
153 Записывает в bSuppressLogging значение true
155 Вызывает InternalConstruct(InLogCategories, InUnitTest, bInRemoteLogging)
```

<a id="sym-536128"></a>

## FScopedLogSuppress::FScopedLogSuppress

Plugins/NetcodeUnitTest/NetcodeUnitTest/Source/NetcodeUnitTest/Public/NUTUtilDebug.h, строка 158 · function

```
FScopedLogSuppress::FScopedLogSuppress(const FString InLogCategory,UClientUnitTest * InUnitTest=nullptr,bool bInRemoteLogging=false)
```

Границы Ctags · строки 158–167

```
161 Объявляет — TArray<FString> TempLogCategories;
162 Вызывает TempLogCategories.Add(InLogCategory)
164 Записывает в bSuppressLogging значение true
166 Вызывает InternalConstruct(TempLogCategories, InUnitTest, bInRemoteLogging)
```

<a id="sym-536129"></a>

## FScopedLogNet::FScopedLogNet

Plugins/NetcodeUnitTest/NetcodeUnitTest/Source/NetcodeUnitTest/Public/NUTUtilDebug.h, строка 176 · function

```
FScopedLogNet::FScopedLogNet(UClientUnitTest * InUnitTest,bool bInRemoteLogging=false)
```

AST · строки 176–192

```
178 Объявляет — TArray<FString> TempLogCategories;
181 Вызывает TempLogCategories.Add(TEXT("LogNet"))
182 Вызывает TempLogCategories.Add(TEXT("LogRep"))
183 Вызывает TempLogCategories.Add(TEXT("LogNetTraffic"))
184 Вызывает TempLogCategories.Add(TEXT("LogRepTraffic"))
185 Вызывает TempLogCategories.Add(TEXT("LogNetSerialization"))
186 Вызывает TempLogCategories.Add(TEXT("LogNetPackageMap"))
187 Вызывает TempLogCategories.Add(TEXT("LogNetPlayerMovement"))
188 Вызывает TempLogCategories.Add(TEXT("LogNetDormancy"))
189 Вызывает TempLogCategories.Add(TEXT("LogProperty"))
191 Вызывает InternalConstruct(TempLogCategories, InUnitTest, bInRemoteLogging)
```

<a id="sym-536130"></a>

## FNUTStackTrace::FNUTStackTrace

Plugins/NetcodeUnitTest/NetcodeUnitTest/Source/NetcodeUnitTest/Public/NUTUtilDebug.h, строка 266 · prototype

```
FNUTStackTrace::FNUTStackTrace(FString InTraceName)
```

[Разбор связанной реализации](symbols-0536.md#sym-535675)

Комментарий исходника

```
Constructs the debug stack trace

@param InTraceName	A human readable trace name for logging/debugging/tracking
```

<a id="sym-536131"></a>

## FNUTStackTrace::~FNUTStackTrace

Plugins/NetcodeUnitTest/NetcodeUnitTest/Source/NetcodeUnitTest/Public/NUTUtilDebug.h, строка 271 · prototype

```
FNUTStackTrace::~FNUTStackTrace()
```

[Разбор связанной реализации](symbols-0536.md#sym-535676)

Комментарий исходника

```
Destructor
```

<a id="sym-536132"></a>

## FNUTStackTrace::Enable

Plugins/NetcodeUnitTest/NetcodeUnitTest/Source/NetcodeUnitTest/Public/NUTUtilDebug.h, строка 277 · prototype

```
void FNUTStackTrace::Enable()
```

[Разбор связанной реализации](symbols-0536.md#sym-535677)

Комментарий исходника

```
Enable stack tracking
```

<a id="sym-536133"></a>

## FNUTStackTrace::Disable

Plugins/NetcodeUnitTest/NetcodeUnitTest/Source/NetcodeUnitTest/Public/NUTUtilDebug.h, строка 282 · prototype

```
void FNUTStackTrace::Disable()
```

[Разбор связанной реализации](symbols-0536.md#sym-535678)

Комментарий исходника

```
Disable stack tracking (past traces are still kept in tracking, but no new ones are added until re-enabled)
```

<a id="sym-536134"></a>

## FNUTStackTrace::AddTrace

Plugins/NetcodeUnitTest/NetcodeUnitTest/Source/NetcodeUnitTest/Public/NUTUtilDebug.h, строка 289 · prototype

```
void FNUTStackTrace::AddTrace(bool bLogAdd=false)
```

[Разбор связанной реализации](symbols-0536.md#sym-535679)

Комментарий исходника

```
Adds a new trace to the stack tracker (optionally dumping to log at the same time)

@param bLogAdd	Whether or not to also log this new trace being added
```

<a id="sym-536135"></a>

## FNUTStackTrace::Dump

Plugins/NetcodeUnitTest/NetcodeUnitTest/Source/NetcodeUnitTest/Public/NUTUtilDebug.h, строка 296 · prototype

```
void FNUTStackTrace::Dump(bool bKeepTraceHistory=false)
```

[Разбор связанной реализации](symbols-0536.md#sym-535680)

Комментарий исходника

```
Dumps accumulated stack traces

@param bKeepTraceHistory		Whether or not to keep the trace history after dumping it (defaults to false)
```

<a id="sym-536136"></a>

## FNUTStackTrace::IsTrackingEnabled

Plugins/NetcodeUnitTest/NetcodeUnitTest/Source/NetcodeUnitTest/Public/NUTUtilDebug.h, строка 302 · function

```
bool FNUTStackTrace::IsTrackingEnabled()
```

Возвращает результат GET_PRIVATE с аргументами FStackTracker, &Tracker, bIsEnabled. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 302–305

```
304 Возвращает GET_PRIVATE(FStackTracker, &Tracker, bIsEnabled)
```

<a id="sym-536137"></a>

## FStackTraceManager::FStackTraceManager

Plugins/NetcodeUnitTest/NetcodeUnitTest/Source/NetcodeUnitTest/Public/NUTUtilDebug.h, строка 341 · prototype

```
FStackTraceManager::FStackTraceManager()
```

[Разбор связанной реализации](symbols-0536.md#sym-535681)

Комментарий исходника

```
Base constructor
```

<a id="sym-536138"></a>

## FStackTraceManager::~FStackTraceManager

Plugins/NetcodeUnitTest/NetcodeUnitTest/Source/NetcodeUnitTest/Public/NUTUtilDebug.h, строка 346 · prototype

```
FStackTraceManager::~FStackTraceManager()
```

[Разбор связанной реализации](symbols-0536.md#sym-535682)

Комментарий исходника

```
Destructor
```

<a id="sym-536139"></a>

## FStackTraceManager::Enable

Plugins/NetcodeUnitTest/NetcodeUnitTest/Source/NetcodeUnitTest/Public/NUTUtilDebug.h, строка 354 · prototype

```
void FStackTraceManager::Enable(FString TraceName)
```

[Разбор связанной реализации](symbols-0536.md#sym-535683)

Комментарий исходника

```
Passes on an 'Enable' call, to the specified stack trace

@param TraceName		The name of the trace
```

<a id="sym-536140"></a>

## FStackTraceManager::Disable

Plugins/NetcodeUnitTest/NetcodeUnitTest/Source/NetcodeUnitTest/Public/NUTUtilDebug.h, строка 361 · prototype

```
void FStackTraceManager::Disable(FString TraceName)
```

[Разбор связанной реализации](symbols-0536.md#sym-535684)

Комментарий исходника

```
Passes on a 'Disable' call, to the specified stack trace (if it exists)

@param TraceName		The name of the trace
```

<a id="sym-536141"></a>

## FStackTraceManager::AddTrace

Plugins/NetcodeUnitTest/NetcodeUnitTest/Source/NetcodeUnitTest/Public/NUTUtilDebug.h, строка 370 · prototype

```
void FStackTraceManager::AddTrace(FString TraceName,bool bLogAdd=false,bool bDump=false,bool bStartDisabled=false)
```

[Разбор связанной реализации](symbols-0536.md#sym-535685)

Комментарий исходника

```
Adds a new stack trace, to the specified trace, optionally logging/dumping in the process

@param TraceName			The name of the trace
@param bDump				Whether or not to dump the trace as well (does not remove trace from tracking, unlike 'Dump' function)
@param bStartDisabled	Whether or not this trace should start as disabled, until 'Enable' is called for it
```

<a id="sym-536142"></a>

## FStackTraceManager::Dump

Plugins/NetcodeUnitTest/NetcodeUnitTest/Source/NetcodeUnitTest/Public/NUTUtilDebug.h, строка 379 · prototype

```
void FStackTraceManager::Dump(FString TraceName,bool bKeepTraceHistory=false,bool bKeepTracking=true)
```

[Разбор связанной реализации](symbols-0536.md#sym-535686)

Комментарий исходника

```
Dumps accumulated stack traces, and removes from tracking (unless otherwise specified)

@param TraceName				The name of the trace
@param bKeepTraceHistory		Whether or not to keep the trace history after dumping it (defaults to false)
@param bKeepTracking			Whether or not to keep on tracking this particular trace name (defaults to true)
```

<a id="sym-536143"></a>

## FStackTraceManager::Clear

Plugins/NetcodeUnitTest/NetcodeUnitTest/Source/NetcodeUnitTest/Public/NUTUtilDebug.h, строка 386 · prototype

```
void FStackTraceManager::Clear(FString TraceName)
```

[Разбор связанной реализации](symbols-0536.md#sym-535687)

Комментарий исходника

```
Clears the specified trace from tracking

@param TraceName		The name of the trace
```

<a id="sym-536144"></a>

## FStackTraceManager::DumpAll

Plugins/NetcodeUnitTest/NetcodeUnitTest/Source/NetcodeUnitTest/Public/NUTUtilDebug.h, строка 394 · prototype

```
void FStackTraceManager::DumpAll(bool bKeepTraceHistory=false,bool bKeepTracking=true)
```

[Разбор связанной реализации](symbols-0536.md#sym-535688)

Комментарий исходника

```
Dumps accumulated stack traces, for all tracked traces

@param bKeepTraceHistory		Whether or not to keep the trace history after dumping (defaults to false)
@param bKeepTracking			Whether or not to keep on tracking dumped traces (defaults to true)
```

<a id="sym-536145"></a>

## FStackTraceManager::TraceAndDump

Plugins/NetcodeUnitTest/NetcodeUnitTest/Source/NetcodeUnitTest/Public/NUTUtilDebug.h, строка 403 · prototype

```
void FStackTraceManager::TraceAndDump(FString TraceName)
```

[Разбор связанной реализации](symbols-0536.md#sym-535689)

Комментарий исходника

```
Performs a once-off stack trace, with no tracking (but if there is already a trace active with this name,
respect its 'enabled' status)

@param TraceName		The name of the trace
```

<a id="sym-536146"></a>

## FStackTraceManager::ContainsTrace

Plugins/NetcodeUnitTest/NetcodeUnitTest/Source/NetcodeUnitTest/Public/NUTUtilDebug.h, строка 411 · function

```
bool FStackTraceManager::ContainsTrace(FString TraceName)
```

Возвращает результат Traces.Contains с аргументами TraceName. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 411–414

```
413 Возвращает Traces.Contains(TraceName)
```

<a id="sym-536147"></a>

## FStackTraceManager::GetTrace

Plugins/NetcodeUnitTest/NetcodeUnitTest/Source/NetcodeUnitTest/Public/NUTUtilDebug.h, строка 423 · function

```
FNUTStackTrace * FStackTraceManager::GetTrace(FString TraceName)
```

Границы Ctags · строки 423–428

```
425 Объявляет — FNUTStackTrace** MapPtr = Traces.Find(TraceName);
427 Возвращает (MapPtr != NULL ? *MapPtr : NULL)
```

<a id="sym-536148"></a>

## FStackTraceManager::GetOrCreateTrace

Plugins/NetcodeUnitTest/NetcodeUnitTest/Source/NetcodeUnitTest/Public/NUTUtilDebug.h, строка 436 · function

```
FNUTStackTrace * FStackTraceManager::GetOrCreateTrace(FString TraceName,bool * bOutNewTrace=NULL)
```

Границы Ctags · строки 436–459

```
438 Объявляет — FNUTStackTrace* ReturnVal = GetTrace(TraceName);
440 Если (bOutNewTrace != NULL)
442   Записывает в *bOutNewTrace значение false
445 Если (ReturnVal == NULL)
447   Объявляет — FNUTStackTrace* NewTrace = new FNUTStackTrace(TraceName);
449   Записывает в NewTrace->IgnoreDepthOffset значение IgnoreDepthOffset
450   Записывает в ReturnVal значение Traces.Add(TraceName, NewTrace)
452   Если (bOutNewTrace)
454     Записывает в *bOutNewTrace значение true
458 Возвращает ReturnVal
```

<a id="sym-536149"></a>

## UE::NUT::FScopedIncrementTraceIgnoreDepth::FScopedIncrementTraceIgnoreDepth

Plugins/NetcodeUnitTest/NetcodeUnitTest/Source/NetcodeUnitTest/Public/NUTUtilDebug.h, строка 486 · prototype

```
UE::NUT::FScopedIncrementTraceIgnoreDepth::FScopedIncrementTraceIgnoreDepth(FStackTraceManager * InManager,int32 InIgnoreIncrement)
```

[Разбор связанной реализации](symbols-0536.md#sym-535690)

Комментарий исходника

```
Base constructor

@param InManager				The stack trace manager whose ignore depth is being adjusted
@param InIgnoreIncrement		The amount by which the stack trace managers ignore deoth should be incremented
```

<a id="sym-536150"></a>

## UE::NUT::FScopedIncrementTraceIgnoreDepth::~FScopedIncrementTraceIgnoreDepth

Plugins/NetcodeUnitTest/NetcodeUnitTest/Source/NetcodeUnitTest/Public/NUTUtilDebug.h, строка 488 · prototype

```
UE::NUT::FScopedIncrementTraceIgnoreDepth::~FScopedIncrementTraceIgnoreDepth()
```

[Разбор связанной реализации](symbols-0536.md#sym-535691)

<a id="sym-536151"></a>

## UE::NUT::FLogHookManager::FLogHookManager

Plugins/NetcodeUnitTest/NetcodeUnitTest/Source/NetcodeUnitTest/Public/NUTUtilDebug.h, строка 533 · prototype

```
UE::NUT::FLogHookManager::FLogHookManager()
```

Явное объявление · строки 533–533

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-536152"></a>

## UE::NUT::FLogHookManager::AddLogHook

Plugins/NetcodeUnitTest/NetcodeUnitTest/Source/NetcodeUnitTest/Public/NUTUtilDebug.h, строка 545 · prototype

```
FLogHookID UE::NUT::FLogHookManager::AddLogHook(FLogHook && InHookFunc,FString InMatchStr,ELogHookType InHookType=ELogHookType::Partial)
```

[Разбор связанной реализации](symbols-0536.md#sym-535693)

Комментарий исходника

```
Adds a log hook, with the specified matching

@param InHookFunc	The log hook function to call upon match
@param InMatchStr	The string to use for matching against log entries
@param InHookType	The type of matching to use for the match string
@return				Returns a unique id for the newly added log hook entry, which should be used to remove it later
```

<a id="sym-536153"></a>

## UE::NUT::FLogHookManager::RemoveLogHook

Plugins/NetcodeUnitTest/NetcodeUnitTest/Source/NetcodeUnitTest/Public/NUTUtilDebug.h, строка 552 · prototype

```
void UE::NUT::FLogHookManager::RemoveLogHook(FLogHookID InHookID)
```

[Разбор связанной реализации](symbols-0536.md#sym-535694)

Комментарий исходника

```
Removes a log hook using its unique id

@param InHookID		The unique id for the log hook entry
```

<a id="sym-536154"></a>

## UE::NUT::FLogHookManager::Serialize

Plugins/NetcodeUnitTest/NetcodeUnitTest/Source/NetcodeUnitTest/Public/NUTUtilDebug.h, строка 566 · prototype

```
void UE::NUT::FLogHookManager::Serialize(const TCHAR * Data,ELogVerbosity::Type Verbosity,const class FName & Category)
```

[Разбор связанной реализации](symbols-0536.md#sym-535695)

Комментарий исходника

```
Detects log entries

@param Data		The text to write
@param Verbosity	The log level verbosity for the message
@param Category	The log category for the message
```

<a id="sym-536155"></a>

## UE::NUT::FLogHookManager::EnableLogHook

Plugins/NetcodeUnitTest/NetcodeUnitTest/Source/NetcodeUnitTest/Public/NUTUtilDebug.h, строка 571 · prototype

```
void UE::NUT::FLogHookManager::EnableLogHook()
```

[Разбор связанной реализации](symbols-0536.md#sym-535696)

<a id="sym-536156"></a>

## UE::NUT::FLogHookManager::DisableLogHook

Plugins/NetcodeUnitTest/NetcodeUnitTest/Source/NetcodeUnitTest/Public/NUTUtilDebug.h, строка 573 · prototype

```
void UE::NUT::FLogHookManager::DisableLogHook()
```

[Разбор связанной реализации](symbols-0536.md#sym-535697)

<a id="sym-536157"></a>

## UE::NUT::FLogTraceManager::FLogTraceManager

Plugins/NetcodeUnitTest/NetcodeUnitTest/Source/NetcodeUnitTest/Public/NUTUtilDebug.h, строка 594 · prototype

```
UE::NUT::FLogTraceManager::FLogTraceManager()
```

Явное объявление · строки 594–594

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-536158"></a>

## UE::NUT::FLogTraceManager::~FLogTraceManager

Plugins/NetcodeUnitTest/NetcodeUnitTest/Source/NetcodeUnitTest/Public/NUTUtilDebug.h, строка 596 · prototype

```
UE::NUT::FLogTraceManager::~FLogTraceManager()
```

[Разбор связанной реализации](symbols-0536.md#sym-535698)

<a id="sym-536159"></a>

## UE::NUT::FLogTraceManager::AddLogTrace

Plugins/NetcodeUnitTest/NetcodeUnitTest/Source/NetcodeUnitTest/Public/NUTUtilDebug.h, строка 606 · prototype

```
void UE::NUT::FLogTraceManager::AddLogTrace(FString LogLine,ELogTraceFlags TraceFlags)
```

[Разбор связанной реализации](symbols-0536.md#sym-535699)

Комментарий исходника

```
Adds a log line for log trace tracking
NOTE: The LogLine does NOT match the category or verbosity (e.g. LogNet or Warning/Verbose) of logs
NOTE: Partial matches, will output to log when encountered, so matched logs can be identified

@param LogLine		The line to be tracked
@param TraceFlags	Flags for the type of trace to perform
```

<a id="sym-536160"></a>

## UE::NUT::FLogTraceManager::ClearLogTrace

Plugins/NetcodeUnitTest/NetcodeUnitTest/Source/NetcodeUnitTest/Public/NUTUtilDebug.h, строка 614 · prototype

```
void UE::NUT::FLogTraceManager::ClearLogTrace(FString LogLine,bool bDump=true)
```

[Разбор связанной реализации](symbols-0536.md#sym-535701)

Комментарий исходника

```
Removes a log line from trace tracking

@param LogLine	The log line that was being tracked
@param bDump		Whether or not to dump from the trace manager as well (defaults to true); cleared from trace manager either way
```

<a id="sym-536161"></a>

## UE::NUT::FLogTraceManager::ClearAll

Plugins/NetcodeUnitTest/NetcodeUnitTest/Source/NetcodeUnitTest/Public/NUTUtilDebug.h, строка 621 · prototype

```
void UE::NUT::FLogTraceManager::ClearAll(bool bDump=false)
```

[Разбор связанной реализации](symbols-0536.md#sym-535702)

Комментарий исходника

```
Clears all log tracing

@param bDump		Whether or not to dump all cleared log trace entries
```

<a id="sym-536162"></a>

## UE::NUT::FLogTraceManager::ClearHooks

Plugins/NetcodeUnitTest/NetcodeUnitTest/Source/NetcodeUnitTest/Public/NUTUtilDebug.h, строка 624 · prototype

```
void UE::NUT::FLogTraceManager::ClearHooks()
```

[Разбор связанной реализации](symbols-0536.md#sym-535703)

<a id="sym-536163"></a>

## UE::NUT::FLogCommandManager::FLogCommandManager

Plugins/NetcodeUnitTest/NetcodeUnitTest/Source/NetcodeUnitTest/Public/NUTUtilDebug.h, строка 642 · prototype

```
UE::NUT::FLogCommandManager::FLogCommandManager()
```

Явное объявление · строки 642–642

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-536164"></a>

## UE::NUT::FLogCommandManager::~FLogCommandManager

Plugins/NetcodeUnitTest/NetcodeUnitTest/Source/NetcodeUnitTest/Public/NUTUtilDebug.h, строка 644 · prototype

```
UE::NUT::FLogCommandManager::~FLogCommandManager()
```

[Разбор связанной реализации](symbols-0536.md#sym-535704)

<a id="sym-536165"></a>

## UE::NUT::FLogCommandManager::AddLogCommand

Plugins/NetcodeUnitTest/NetcodeUnitTest/Source/NetcodeUnitTest/Public/NUTUtilDebug.h, строка 652 · prototype

```
void UE::NUT::FLogCommandManager::AddLogCommand(FString LogLine,FString Command)
```

[Разбор связанной реализации](symbols-0536.md#sym-535705)

Комментарий исходника

```
Adds a new log command

@param LogLine	The log line to do a partial match on
@param Command	The console command to execute
```

<a id="sym-536166"></a>

## UE::NUT::FLogCommandManager::RemoveByLog

Plugins/NetcodeUnitTest/NetcodeUnitTest/Source/NetcodeUnitTest/Public/NUTUtilDebug.h, строка 659 · prototype

```
void UE::NUT::FLogCommandManager::RemoveByLog(FString LogLine)
```

[Разбор связанной реализации](symbols-0536.md#sym-535707)

Комментарий исходника

```
Removes a log command based on the log line used for matching

@param LogLine	The log line used for matching
```

<a id="sym-536167"></a>

## UE::NUT::FLogCommandManager::RemoveByCommand

Plugins/NetcodeUnitTest/NetcodeUnitTest/Source/NetcodeUnitTest/Public/NUTUtilDebug.h, строка 664 · prototype

```
void UE::NUT::FLogCommandManager::RemoveByCommand(FString Command)
```

[Разбор связанной реализации](symbols-0536.md#sym-535708)

Комментарий исходника

```
Removes a log command based on the console command it executes
```

<a id="sym-536168"></a>

## UE::NUT::FLogCommandManager::ClearHooks

Plugins/NetcodeUnitTest/NetcodeUnitTest/Source/NetcodeUnitTest/Public/NUTUtilDebug.h, строка 667 · prototype

```
void UE::NUT::FLogCommandManager::ClearHooks()
```

[Разбор связанной реализации](symbols-0536.md#sym-535709)

<a id="sym-536169"></a>

## ENUM_CLASS_FLAGS

Plugins/NetcodeUnitTest/NetcodeUnitTest/Source/NetcodeUnitTest/Public/NUTUtilDebug.h, строка 695 · prototype

```
ENUM_CLASS_FLAGS(ELogTraceFlags)
```

[Одноимённые определения макроса](macros.md#macro-508)

<a id="sym-536170"></a>

## FLogStackTraceManager::FLogStackTraceManager

Plugins/NetcodeUnitTest/NetcodeUnitTest/Source/NetcodeUnitTest/Public/NUTUtilDebug.h, строка 720 · prototype

```
FLogStackTraceManager::FLogStackTraceManager()
```

Явное объявление · строки 720–720

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-536171"></a>

## FLogStackTraceManager::AddLogTrace

Plugins/NetcodeUnitTest/NetcodeUnitTest/Source/NetcodeUnitTest/Public/NUTUtilDebug.h, строка 734 · function

```
void FLogStackTraceManager::AddLogTrace(FString LogLine,bool bPartial=true,bool bDump=true)
```

AST · строки 734–744

```
736 Объявляет — ELogTraceFlags TraceFlags = (bPartial ? ELogTraceFlags::Partial : ELogTraceFlags::Full);
738 Если (bDump)
740   Обновляет TraceFlags операцией |= с ELogTraceFlags::DumpTrace
743 Вызывает AddLogTrace(LogLine, TraceFlags)
```

<a id="sym-536172"></a>

## FLogStackTraceManager::AddLogTrace

Plugins/NetcodeUnitTest/NetcodeUnitTest/Source/NetcodeUnitTest/Public/NUTUtilDebug.h, строка 754 · prototype

```
void FLogStackTraceManager::AddLogTrace(FString LogLine,ELogTraceFlags TraceFlags)
```

[Разбор связанной реализации](symbols-0536.md#sym-535711)

Комментарий исходника

```
Adds a log line for log trace tracking
NOTE: The LogLine does NOT match the category or verbosity (e.g. LogNet or Warning/Verbose) of logs
NOTE: Partial matches, will output to log when encountered, so matched logs can be identified

@param LogLine		The line to be tracked
@param TraceFlags	Flags for the type of trace to perform
```

<a id="sym-536173"></a>

## FLogStackTraceManager::ClearLogTrace

Plugins/NetcodeUnitTest/NetcodeUnitTest/Source/NetcodeUnitTest/Public/NUTUtilDebug.h, строка 762 · prototype

```
void FLogStackTraceManager::ClearLogTrace(FString LogLine,bool bDump=true)
```

[Разбор связанной реализации](symbols-0536.md#sym-535713)

Комментарий исходника

```
Removes a log line from trace tracking

@param LogLine	The log line that was being tracked
@param bDump		Whether or not to dump from the trace manager as well (defaults to true); cleared from trace manager either way
```

<a id="sym-536174"></a>

## FLogStackTraceManager::ClearAll

Plugins/NetcodeUnitTest/NetcodeUnitTest/Source/NetcodeUnitTest/Public/NUTUtilDebug.h, строка 769 · prototype

```
void FLogStackTraceManager::ClearAll(bool bDump=false)
```

[Разбор связанной реализации](symbols-0536.md#sym-535715)

Комментарий исходника

```
Clears all log tracing

@param bDump		Whether or not to dump all cleared log trace entries
```

<a id="sym-536175"></a>

## FLogStackTraceManager::Serialize

Plugins/NetcodeUnitTest/NetcodeUnitTest/Source/NetcodeUnitTest/Public/NUTUtilDebug.h, строка 784 · prototype

```
void FLogStackTraceManager::Serialize(const TCHAR * Data,ELogVerbosity::Type Verbosity,const class FName & Category)
```

[Разбор связанной реализации](symbols-0536.md#sym-535716)

Комментарий исходника

```
Detects log entries

@param Data		The text to write
@param Verbosity	The log level verbosity for the message
@param Category	The log category for the message
```

<a id="sym-536176"></a>

## NUTDebug::StringToBytes

Plugins/NetcodeUnitTest/NetcodeUnitTest/Source/NetcodeUnitTest/Public/NUTUtilDebug.h, строка 841 · function

```
void NUTDebug::StringToBytes(const FString & InString,TArray<uint8> & OutBytes)
```

AST · строки 841–855

```
843 Объявляет — TArray<TCHAR, FString::AllocatorType> InStrCharArray = InString.GetCharArray();
845 Цикл — for (int i=0; i<InString.Len(); i++)
847   Объявляет — uint8 CharBytes[sizeof(TCHAR)];
848   Вызывает FMemory::Memcpy(&CharBytes[0], &InStrCharArray[i], sizeof(TCHAR))
850   Цикл — for (int CharIdx=0; CharIdx<sizeof(TCHAR); CharIdx++)
852     Вызывает OutBytes.Add(CharBytes[CharIdx])
```

<a id="sym-536177"></a>

## NUTDebug::HexDump

Plugins/NetcodeUnitTest/NetcodeUnitTest/Source/NetcodeUnitTest/Public/NUTUtilDebug.h, строка 866 · prototype

```
FString NUTDebug::HexDump(const TArray<uint8> & InBytes,bool bDumpASCII=true,bool bDumpOffset=true)
```

[Разбор связанной реализации](symbols-0536.md#sym-535718)

Комментарий исходника

```
Takes an array of bytes, and generates a hex dump string out of them, optionally including
an ASCII dump and dumping byte offsets also (intended for debugging in the log window)

@param InBytes		The array of bytes to be dumped
@param bDumpASCII	Whether or not to dump ASCII along with the hex
@param bDumpOffset	Whether or not to dump offset margins for hex rows/columns
@return				Returns the hex dump, including line terminators
```

<a id="sym-536178"></a>

## NUTDebug::HexDump

Plugins/NetcodeUnitTest/NetcodeUnitTest/Source/NetcodeUnitTest/Public/NUTUtilDebug.h, строка 871 · function

```
FString NUTDebug::HexDump(const uint8 * InBytes,const uint32 InBytesLen,bool bDumpASCII=true,bool bDumpOffset=true)
```

AST · строки 871–879

```
873 Объявляет — TArray<uint8> InBytesArray;
875 Вызывает InBytesArray.AddUninitialized(InBytesLen)
876 Вызывает FMemory::Memcpy(InBytesArray.GetData(), InBytes, InBytesLen)
878 Возвращает HexDump(InBytesArray, bDumpASCII, bDumpOffset)
```

<a id="sym-536179"></a>

## NUTDebug::HexDump

Plugins/NetcodeUnitTest/NetcodeUnitTest/Source/NetcodeUnitTest/Public/NUTUtilDebug.h, строка 884 · function

```
FString NUTDebug::HexDump(const FString & InString,bool bDumpASCII=true,bool bDumpOffset=false)
```

AST · строки 884–891

```
886 Объявляет — TArray<uint8> InStrBytes;
888 Вызывает StringToBytes(InString, InStrBytes)
890 Возвращает HexDump(InStrBytes, bDumpASCII, bDumpOffset)
```

<a id="sym-536180"></a>

## NUTDebug::LogHexDump

Plugins/NetcodeUnitTest/NetcodeUnitTest/Source/NetcodeUnitTest/Public/NUTUtilDebug.h, строка 897 · function

```
void NUTDebug::LogHexDump(const TArray<uint8> & InBytes,bool bDumpASCII=true,bool bDumpOffset=false,FOutputDevice * OutLog=GLog)
```

AST · строки 897–909

```
899 Объявляет — FString HexDumpStr = HexDump(InBytes, bDumpASCII, bDumpOffset);
900 Объявляет — TArray<FString> LogLines;
902 Вызывает HexDumpStr.ParseIntoArray(LogLines, LINE_TERMINATOR, false)
904 Цикл — for (int32 i=0; i<LogLines.Num(); i++)
907   Вызывает OutLog->Logf(TEXT(" %s"), *LogLines[i])
```

<a id="sym-536181"></a>

## NUTDebug::LogHexDump

Plugins/NetcodeUnitTest/NetcodeUnitTest/Source/NetcodeUnitTest/Public/NUTUtilDebug.h, строка 914 · function

```
void NUTDebug::LogHexDump(const uint8 * InBytes,const uint32 InBytesLen,bool bDumpASCII=true,bool bDumpOffset=false,FOutputDevice * OutLog=GLog)
```

AST · строки 914–923

```
917 Объявляет — TArray<uint8> InBytesArray;
919 Вызывает InBytesArray.AddUninitialized(InBytesLen)
920 Вызывает FMemory::Memcpy(InBytesArray.GetData(), InBytes, InBytesLen)
922 Вызывает LogHexDump(InBytesArray, bDumpASCII, bDumpOffset, OutLog)
```

<a id="sym-536182"></a>

## NUTDebug::LogHexDump

Plugins/NetcodeUnitTest/NetcodeUnitTest/Source/NetcodeUnitTest/Public/NUTUtilDebug.h, строка 928 · function

```
void NUTDebug::LogHexDump(const FString & InString,bool bDumpASCII=true,bool bDumpOffset=false,FOutputDevice * OutLog=GLog)
```

AST · строки 928–934

```
930 Объявляет — TArray<uint8> InStrBytes;
932 Вызывает StringToBytes(InString, InStrBytes)
933 Вызывает LogHexDump(InStrBytes, bDumpASCII, bDumpOffset, OutLog)
```

<a id="sym-536183"></a>

## NUTDebug::BitDump

Plugins/NetcodeUnitTest/NetcodeUnitTest/Source/NetcodeUnitTest/Public/NUTUtilDebug.h, строка 946 · prototype

```
FString NUTDebug::BitDump(const TArray<uint8> & InBytes,bool bDumpOffset=true,bool bLSBFirst=false)
```

[Разбор связанной реализации](symbols-0536.md#sym-535719)

Комментарий исходника

```
Takes an array of bytes, and generates a bit-based/binary dump string out of them, optionally including
byte offsets also (intended for debugging in the log window)

@param InBytes		The array of bytes to be dumped
@param bDumpOffset	Whether or not to dump offset margins for bit rows/columns
@param bLSBFirst		Whether or not the Least Significant Bit should be printed first, instead of last
@return				Returns the hex dump, including line terminators
```

<a id="sym-536184"></a>

## NUTDebug::BitDump

Plugins/NetcodeUnitTest/NetcodeUnitTest/Source/NetcodeUnitTest/Public/NUTUtilDebug.h, строка 952 · function

```
FString NUTDebug::BitDump(const uint8 * InBytes,const uint32 InBytesLen,bool bDumpOffset=true,bool bLSBFirst=false)
```

AST · строки 952–960

```
954 Объявляет — TArray<uint8> InBytesArray;
956 Вызывает InBytesArray.AddUninitialized(InBytesLen)
957 Вызывает FMemory::Memcpy(InBytesArray.GetData(), InBytes, InBytesLen)
959 Возвращает BitDump(InBytesArray, bDumpOffset, bLSBFirst)
```

<a id="sym-536185"></a>

## NUTDebug::BitDump

Plugins/NetcodeUnitTest/NetcodeUnitTest/Source/NetcodeUnitTest/Public/NUTUtilDebug.h, строка 965 · function

```
FString NUTDebug::BitDump(const FString & InString,bool bDumpOffset=false,bool bLSBFirst=false)
```

AST · строки 965–972

```
967 Объявляет — TArray<uint8> InStrBytes;
969 Вызывает StringToBytes(InString, InStrBytes)
971 Возвращает BitDump(InStrBytes, bDumpOffset, bLSBFirst)
```

<a id="sym-536186"></a>

## NUTDebug::LogBitDump

Plugins/NetcodeUnitTest/NetcodeUnitTest/Source/NetcodeUnitTest/Public/NUTUtilDebug.h, строка 978 · function

```
void NUTDebug::LogBitDump(const TArray<uint8> & InBytes,bool bDumpOffset=false,bool bLSBFirst=false,FOutputDevice * OutLog=GLog)
```

AST · строки 978–990

```
980 Объявляет — FString BitDumpStr = BitDump(InBytes, bDumpOffset, bLSBFirst);
981 Объявляет — TArray<FString> LogLines;
983 Вызывает BitDumpStr.ParseIntoArray(LogLines, LINE_TERMINATOR, false)
985 Цикл — for (int32 i=0; i<LogLines.Num(); i++)
988   Вызывает OutLog->Logf(TEXT(" %s"), *LogLines[i])
```

<a id="sym-536187"></a>

## NUTDebug::LogBitDump

Plugins/NetcodeUnitTest/NetcodeUnitTest/Source/NetcodeUnitTest/Public/NUTUtilDebug.h, строка 995 · function

```
void NUTDebug::LogBitDump(const uint8 * InBytes,const uint32 InBytesLen,bool bDumpOffset=false,bool bLSBFirst=false,FOutputDevice * OutLog=GLog)
```

AST · строки 995–1004

```
998 Объявляет — TArray<uint8> InBytesArray;
1000 Вызывает InBytesArray.AddUninitialized(InBytesLen)
1001 Вызывает FMemory::Memcpy(InBytesArray.GetData(), InBytes, InBytesLen)
1003 Вызывает LogBitDump(InBytesArray, bDumpOffset, bLSBFirst, OutLog)
```

<a id="sym-536188"></a>

## NUTDebug::LogBitDump

Plugins/NetcodeUnitTest/NetcodeUnitTest/Source/NetcodeUnitTest/Public/NUTUtilDebug.h, строка 1009 · function

```
void NUTDebug::LogBitDump(const FString & InString,bool bDumpOffset=false,bool bLSBFirst=false,FOutputDevice * OutLog=GLog)
```

AST · строки 1009–1015

```
1011 Объявляет — TArray<uint8> InStrBytes;
1013 Вызывает StringToBytes(InString, InStrBytes)
1014 Вызывает LogBitDump(InStrBytes, bDumpOffset, bLSBFirst, OutLog)
```

<a id="sym-536189"></a>

## FFrameProfiler::FFrameProfiler

Plugins/NetcodeUnitTest/NetcodeUnitTest/Source/NetcodeUnitTest/Public/NUTUtilProfiler.h, строка 28 · function

```
FFrameProfiler::FFrameProfiler(FName InTargetEvent,int32 InFramePercentThreshold)
```

AST · строки 28–33

```
29 Инициализирует — : TargetEvent(InTargetEvent) , FramePercentThreshold(InFramePercentThreshold) , bActive(false)
32 Пустое тело функции.
```

<a id="sym-536190"></a>

## FFrameProfiler::~FFrameProfiler

Plugins/NetcodeUnitTest/NetcodeUnitTest/Source/NetcodeUnitTest/Public/NUTUtilProfiler.h, строка 38 · function

```
FFrameProfiler::~FFrameProfiler()
```

AST · строки 38–44

```
40 Если (bActive)
42   Вызывает Stop()
```

<a id="sym-536191"></a>

## FFrameProfiler::Start

Plugins/NetcodeUnitTest/NetcodeUnitTest/Source/NetcodeUnitTest/Public/NUTUtilProfiler.h, строка 50 · prototype

```
void FFrameProfiler::Start()
```

[Разбор связанной реализации](symbols-0536.md#sym-535720)

Комментарий исходника

```
Begins profiling/detection
```

<a id="sym-536192"></a>

## FFrameProfiler::Stop

Plugins/NetcodeUnitTest/NetcodeUnitTest/Source/NetcodeUnitTest/Public/NUTUtilProfiler.h, строка 55 · prototype

```
void FFrameProfiler::Stop()
```

[Разбор связанной реализации](symbols-0536.md#sym-535721)

Комментарий исходника

```
Ends profiling/detection
```

<a id="sym-536193"></a>

## FFrameProfiler::OnNewFrame

Plugins/NetcodeUnitTest/NetcodeUnitTest/Source/NetcodeUnitTest/Public/NUTUtilProfiler.h, строка 62 · prototype

```
void FFrameProfiler::OnNewFrame(int64 Frame)
```

[Разбор связанной реализации](symbols-0536.md#sym-535722)

Комментарий исходника

```
Profiler hook for notification of new frame data

@param Frame		The new frame number
```

<a id="sym-536194"></a>

## FFrameProfiler::IsActive

Plugins/NetcodeUnitTest/NetcodeUnitTest/Source/NetcodeUnitTest/Public/NUTUtilProfiler.h, строка 65 · function

```
bool FFrameProfiler::IsActive() const
```

AST · строки 65–68

```
67 Возвращает bActive
```

<a id="sym-536195"></a>

## FVMReflection::FVMReflection

Plugins/NetcodeUnitTest/NetcodeUnitTest/Source/NetcodeUnitTest/Public/NUTUtilReflection.h, строка 215 · prototype

```
FVMReflection::FVMReflection()
```

[Разбор связанной реализации](symbols-0536.md#sym-535724)

Комментарий исходника

```
Private base constructor - should never be used externally
```

<a id="sym-536196"></a>

## FVMReflection::FVMReflection

Plugins/NetcodeUnitTest/NetcodeUnitTest/Source/NetcodeUnitTest/Public/NUTUtilReflection.h, строка 224 · prototype

```
FVMReflection::FVMReflection(UObject * InBaseObject,EVMRefWarning InWarnLevel=EVMRefWarning::Warn)
```

[Разбор связанной реализации](symbols-0536.md#sym-535725)

Комментарий исходника

```
UObject constructor - Initializing from a UObject

@param InBaseObject	The object the reflection helper should be initialized with
@param InWarnLevel	Whether or not reflection failures (e.g. something major like missing properties) should be logged
```

<a id="sym-536197"></a>

## FVMReflection::FVMReflection

Plugins/NetcodeUnitTest/NetcodeUnitTest/Source/NetcodeUnitTest/Public/NUTUtilReflection.h, строка 232 · prototype

```
FVMReflection::FVMReflection(FStructOnScope & InStruct,EVMRefWarning InWarnLevel=EVMRefWarning::Warn)
```

[Разбор связанной реализации](symbols-0536.md#sym-535726)

Комментарий исходника

```
Struct constructor - initializing from a scoped struct (allows you to use reflection, to work with unknown structs)

@param InStruct		The scoped struct the reflection helper should be initialized with
@param InWarnLevel	Whether or not reflection failures (e.g. something major like missing properties) should be logged
```

<a id="sym-536198"></a>

## FVMReflection::FVMReflection

Plugins/NetcodeUnitTest/NetcodeUnitTest/Source/NetcodeUnitTest/Public/NUTUtilReflection.h, строка 241 · prototype

```
FVMReflection::FVMReflection(const FVMReflection & ToCopy)
```

[Разбор связанной реализации](symbols-0536.md#sym-535727)

Комментарий исходника

```
Copy constructor - used regularly to copy reflection states, but without passing on history or temporary variables
(such as error return)

@param ToCopy		The reflection helper to copy
```

<a id="sym-536199"></a>

## FVMReflection::FVMReflection

Plugins/NetcodeUnitTest/NetcodeUnitTest/Source/NetcodeUnitTest/Public/NUTUtilReflection.h, строка 249 · prototype

```
FVMReflection::FVMReflection(FFuncReflection & InFuncRefl,EVMRefWarning InWarnLevel=EVMRefWarning::Warn)
```

[Разбор связанной реализации](symbols-0536.md#sym-535728)

Комментарий исходника

```
FFuncReflection copy constructor - initializing from a function reflection struct instance (shortcut to reference its parameters)

@param InFuncRefl	The function reflection struct to initialize from
@param InWarnLevel	Whether or not reflection failures (e.g. something major like missing properties) should be logged
```

<a id="sym-536200"></a>

## FVMReflection::operator =

Plugins/NetcodeUnitTest/NetcodeUnitTest/Source/NetcodeUnitTest/Public/NUTUtilReflection.h, строка 256 · prototype

```
FVMReflection & FVMReflection::operator =(const FVMReflection & ToCopy)
```

[Разбор связанной реализации](symbols-0536.md#sym-535729)

Комментарий исходника

```
Copy assignment operator - not supported
```

<a id="sym-536201"></a>

## FVMReflection::operator ->

Plugins/NetcodeUnitTest/NetcodeUnitTest/Source/NetcodeUnitTest/Public/NUTUtilReflection.h, строка 261 · function

```
FVMReflection * FVMReflection::operator ->()
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 261–264

```
263 Возвращает nullptr
```

<a id="sym-536202"></a>

## FVMReflection::operator ->*

Plugins/NetcodeUnitTest/NetcodeUnitTest/Source/NetcodeUnitTest/Public/NUTUtilReflection.h, строка 273 · prototype

```
FVMReflection & FVMReflection::operator ->*(FString PropertyName)
```

[Разбор связанной реализации](symbols-0536.md#sym-535730)

Комментарий исходника

```
Member access operator. Used to access object/struct properties.

@param PropertyName	The name of the property being accessed
@return				Returns this VM reflector, for operator chaining
```

<a id="sym-536203"></a>

## FVMReflection::operator ->*

Plugins/NetcodeUnitTest/NetcodeUnitTest/Source/NetcodeUnitTest/Public/NUTUtilReflection.h, строка 275 · function

```
FVMReflection & FVMReflection::operator ->*(const ANSICHAR * PropertyName)
```

Границы Ctags с фрагментами · строки 275–280

```
277 Объявляет — FString PropertyStr(ANSI_TO_TCHAR(PropertyName));
279 Возвращает (*this)->*PropertyStr
```

<a id="sym-536204"></a>

## FVMReflection::operator []

Plugins/NetcodeUnitTest/NetcodeUnitTest/Source/NetcodeUnitTest/Public/NUTUtilReflection.h, строка 291 · prototype

```
FVMReflection & FVMReflection::operator [](int32 ArrayElement)
```

[Разбор связанной реализации](symbols-0536.md#sym-535733)

Комментарий исходника

```
Array subscript operator, used to access static/dynamic array elements

NOTE: Due to operator precedence, you MUST wrap the accessed property in brackets, like so
(FVMReflectior(blah)->*"ArrayProp")["Type"][Element]->*"etc"

@param ArrayElement	The array element to access
@return				Returns this VM reflector, for operator chaining
```

<a id="sym-536205"></a>

## FVMReflection::operator []

Plugins/NetcodeUnitTest/NetcodeUnitTest/Source/NetcodeUnitTest/Public/NUTUtilReflection.h, строка 311 · prototype

```
FVMReflection & FVMReflection::operator [](const ANSICHAR * InFieldType)
```

[Разбор связанной реализации](symbols-0536.md#sym-535734)

Комментарий исходника

```
Array subscript operator, which takes a string for verifying that an array is of a particular type, e.g. ["uint8"].
This is mandatory, and must be specified before the array element subscript, like so: ByteArray["uint8"][0].

NOTE: This also works for structs, but should only be used when using (void*) to cast a struct to a pointer.

The primary purpose of this, is for casting arrays to an (FScriptArray*), and then to (TArray<Type>*);
without type verification with this operator, casting like this would be unsafe,
as you would be assuming a type which may have later changed as the codebase evolves.

Object arrays should be specified in the format ["U?*"], e.g. ["UObject*"],
Actor arrays should be specified in the format ["A?*"], e.g. ["APawn*"], and
Struct and struct arrays should be specified in the format ["F?"], e.g. ["FVector"].

@param InFieldType	The expected field type
@return				Returns this VM reflector, for operator chaining
```

<a id="sym-536206"></a>

## FVMReflection::ProcessObjectProperty

Plugins/NetcodeUnitTest/NetcodeUnitTest/Source/NetcodeUnitTest/Public/NUTUtilReflection.h, строка 318 · prototype

```
void FVMReflection::ProcessObjectProperty()
```

[Разбор связанной реализации](symbols-0536.md#sym-535735)

Комментарий исходника

```
When an operator finishes, and is pointing to an object property, this changes the VM reflector context to that object
```

<a id="sym-536207"></a>

## FVMReflection::ProcessStructProperty

Plugins/NetcodeUnitTest/NetcodeUnitTest/Source/NetcodeUnitTest/Public/NUTUtilReflection.h, строка 323 · prototype

```
void FVMReflection::ProcessStructProperty()
```

[Разбор связанной реализации](symbols-0536.md#sym-535736)

Комментарий исходника

```
As above, but for struct properties
```

<a id="sym-536208"></a>

## FVMReflection::GetWritableCast

Plugins/NetcodeUnitTest/NetcodeUnitTest/Source/NetcodeUnitTest/Public/NUTUtilReflection.h, строка 330 · prototype

```
InType * FVMReflection::GetWritableCast(const TCHAR * InTypeStr,bool bDoingUpCast=false)
```

[Разбор связанной реализации](symbols-0536.md#sym-535737)

Комментарий исходника

```
Internal template for defining simple pointer cast operators, for basic (e.g. numeric) types
```

<a id="sym-536209"></a>

## FVMReflection::GetNumericTypeCast

Plugins/NetcodeUnitTest/NetcodeUnitTest/Source/NetcodeUnitTest/Public/NUTUtilReflection.h, строка 338 · prototype

```
InType FVMReflection::GetNumericTypeCast(const TCHAR * InTypeStr,const TArray<FFieldClass * > & SupportedUpCasts)
```

[Разбор связанной реализации](symbols-0536.md#sym-535738)

Комментарий исходника

```
Internal template for defining a readonly cast operator, for basic (e.g. numeric) types, with support for casting between types

@param SupportedUpCasts		Types which support upcasting to InType
```

<a id="sym-536210"></a>

## FVMReflection::GetTypeCast

Plugins/NetcodeUnitTest/NetcodeUnitTest/Source/NetcodeUnitTest/Public/NUTUtilReflection.h, строка 344 · prototype

```
InType FVMReflection::GetTypeCast(const TCHAR * InTypeStr)
```

[Разбор связанной реализации](symbols-0536.md#sym-535739)

Комментарий исходника

```
Base version of above, for types with no upcasts
```

<a id="sym-536211"></a>

## FVMReflection::NUMERIC_POINTER_CAST_ASSIGN

Plugins/NetcodeUnitTest/NetcodeUnitTest/Source/NetcodeUnitTest/Public/NUTUtilReflection.h, строка 378 · prototype

```
FVMReflection::NUMERIC_POINTER_CAST_ASSIGN(uint8)
```

[Одноимённые определения макроса](macros.md#macro-1596)

Комментарий исходника

```
Declare numeric pointer casts
```

<a id="sym-536212"></a>

## FVMReflection::NUMERIC_POINTER_CAST_ASSIGN

Plugins/NetcodeUnitTest/NetcodeUnitTest/Source/NetcodeUnitTest/Public/NUTUtilReflection.h, строка 379 · prototype

```
FVMReflection::NUMERIC_POINTER_CAST_ASSIGN(uint16)
```

[Одноимённые определения макроса](macros.md#macro-1596)

<a id="sym-536213"></a>

## FVMReflection::NUMERIC_POINTER_CAST_ASSIGN

Plugins/NetcodeUnitTest/NetcodeUnitTest/Source/NetcodeUnitTest/Public/NUTUtilReflection.h, строка 380 · prototype

```
FVMReflection::NUMERIC_POINTER_CAST_ASSIGN(uint32)
```

[Одноимённые определения макроса](macros.md#macro-1596)

<a id="sym-536214"></a>

## FVMReflection::NUMERIC_POINTER_CAST_ASSIGN

Plugins/NetcodeUnitTest/NetcodeUnitTest/Source/NetcodeUnitTest/Public/NUTUtilReflection.h, строка 381 · prototype

```
FVMReflection::NUMERIC_POINTER_CAST_ASSIGN(uint64)
```

[Одноимённые определения макроса](macros.md#macro-1596)

<a id="sym-536215"></a>

## FVMReflection::NUMERIC_POINTER_CAST_ASSIGN

Plugins/NetcodeUnitTest/NetcodeUnitTest/Source/NetcodeUnitTest/Public/NUTUtilReflection.h, строка 382 · prototype

```
FVMReflection::NUMERIC_POINTER_CAST_ASSIGN(int8)
```

[Одноимённые определения макроса](macros.md#macro-1596)

<a id="sym-536216"></a>

## FVMReflection::NUMERIC_POINTER_CAST_ASSIGN

Plugins/NetcodeUnitTest/NetcodeUnitTest/Source/NetcodeUnitTest/Public/NUTUtilReflection.h, строка 383 · prototype

```
FVMReflection::NUMERIC_POINTER_CAST_ASSIGN(int16)
```

[Одноимённые определения макроса](macros.md#macro-1596)

<a id="sym-536217"></a>

## FVMReflection::NUMERIC_POINTER_CAST_ASSIGN

Plugins/NetcodeUnitTest/NetcodeUnitTest/Source/NetcodeUnitTest/Public/NUTUtilReflection.h, строка 384 · prototype

```
FVMReflection::NUMERIC_POINTER_CAST_ASSIGN(int32)
```

[Одноимённые определения макроса](macros.md#macro-1596)

<a id="sym-536218"></a>

## FVMReflection::NUMERIC_POINTER_CAST_ASSIGN

Plugins/NetcodeUnitTest/NetcodeUnitTest/Source/NetcodeUnitTest/Public/NUTUtilReflection.h, строка 385 · prototype

```
FVMReflection::NUMERIC_POINTER_CAST_ASSIGN(int64)
```

[Одноимённые определения макроса](macros.md#macro-1596)

<a id="sym-536219"></a>

## FVMReflection::NUMERIC_POINTER_CAST_ASSIGN

Plugins/NetcodeUnitTest/NetcodeUnitTest/Source/NetcodeUnitTest/Public/NUTUtilReflection.h, строка 386 · prototype

```
FVMReflection::NUMERIC_POINTER_CAST_ASSIGN(float)
```

[Одноимённые определения макроса](macros.md#macro-1596)

<a id="sym-536220"></a>

## FVMReflection::NUMERIC_POINTER_CAST_ASSIGN

Plugins/NetcodeUnitTest/NetcodeUnitTest/Source/NetcodeUnitTest/Public/NUTUtilReflection.h, строка 387 · prototype

```
FVMReflection::NUMERIC_POINTER_CAST_ASSIGN(double)
```

[Одноимённые определения макроса](macros.md#macro-1596)

<a id="sym-536221"></a>

## FVMReflection::NUMERIC_CAST_ASSIGN_BASIC

Plugins/NetcodeUnitTest/NetcodeUnitTest/Source/NetcodeUnitTest/Public/NUTUtilReflection.h, строка 390 · prototype

```
FVMReflection::NUMERIC_CAST_ASSIGN_BASIC(uint8)
```

[Одноимённые определения макроса](macros.md#macro-1595)

Комментарий исходника

```
Declare readonly numeric casts
```

<a id="sym-536222"></a>

## FVMReflection::NUMERIC_CAST_ASSIGN

Plugins/NetcodeUnitTest/NetcodeUnitTest/Source/NetcodeUnitTest/Public/NUTUtilReflection.h, строка 391 · prototype

```
FVMReflection::NUMERIC_CAST_ASSIGN(uint16)
```

[Одноимённые определения макроса](macros.md#macro-1594)

<a id="sym-536223"></a>

## FVMReflection::NUMERIC_CAST_ASSIGN

Plugins/NetcodeUnitTest/NetcodeUnitTest/Source/NetcodeUnitTest/Public/NUTUtilReflection.h, строка 392 · prototype

```
FVMReflection::NUMERIC_CAST_ASSIGN(uint32)
```

[Одноимённые определения макроса](macros.md#macro-1594)

<a id="sym-536224"></a>

## FVMReflection::NUMERIC_CAST_ASSIGN

Plugins/NetcodeUnitTest/NetcodeUnitTest/Source/NetcodeUnitTest/Public/NUTUtilReflection.h, строка 393 · prototype

```
FVMReflection::NUMERIC_CAST_ASSIGN(uint64)
```

[Одноимённые определения макроса](macros.md#macro-1594)

<a id="sym-536225"></a>

## FVMReflection::NUMERIC_CAST_ASSIGN_BASIC

Plugins/NetcodeUnitTest/NetcodeUnitTest/Source/NetcodeUnitTest/Public/NUTUtilReflection.h, строка 394 · prototype

```
FVMReflection::NUMERIC_CAST_ASSIGN_BASIC(int8)
```

[Одноимённые определения макроса](macros.md#macro-1595)

<a id="sym-536226"></a>

## FVMReflection::NUMERIC_CAST_ASSIGN

Plugins/NetcodeUnitTest/NetcodeUnitTest/Source/NetcodeUnitTest/Public/NUTUtilReflection.h, строка 395 · prototype

```
FVMReflection::NUMERIC_CAST_ASSIGN(int16)
```

[Одноимённые определения макроса](macros.md#macro-1594)

<a id="sym-536227"></a>

## FVMReflection::NUMERIC_CAST_ASSIGN

Plugins/NetcodeUnitTest/NetcodeUnitTest/Source/NetcodeUnitTest/Public/NUTUtilReflection.h, строка 396 · prototype

```
FVMReflection::NUMERIC_CAST_ASSIGN(int32)
```

[Одноимённые определения макроса](macros.md#macro-1594)

<a id="sym-536228"></a>

## FVMReflection::NUMERIC_CAST_ASSIGN

Plugins/NetcodeUnitTest/NetcodeUnitTest/Source/NetcodeUnitTest/Public/NUTUtilReflection.h, строка 397 · prototype

```
FVMReflection::NUMERIC_CAST_ASSIGN(int64)
```

[Одноимённые определения макроса](macros.md#macro-1594)

<a id="sym-536229"></a>

## FVMReflection::NUMERIC_CAST_ASSIGN_BASIC

Plugins/NetcodeUnitTest/NetcodeUnitTest/Source/NetcodeUnitTest/Public/NUTUtilReflection.h, строка 398 · prototype

```
FVMReflection::NUMERIC_CAST_ASSIGN_BASIC(float)
```

[Одноимённые определения макроса](macros.md#macro-1595)

<a id="sym-536230"></a>

## FVMReflection::NUMERIC_CAST_ASSIGN

Plugins/NetcodeUnitTest/NetcodeUnitTest/Source/NetcodeUnitTest/Public/NUTUtilReflection.h, строка 399 · prototype

```
FVMReflection::NUMERIC_CAST_ASSIGN(double)
```

[Одноимённые определения макроса](macros.md#macro-1594)

<a id="sym-536231"></a>

## FVMReflection::GENERIC_POINTER_CAST_ASSIGN

Plugins/NetcodeUnitTest/NetcodeUnitTest/Source/NetcodeUnitTest/Public/NUTUtilReflection.h, строка 403 · prototype

```
FVMReflection::GENERIC_POINTER_CAST_ASSIGN(FName)
```

[Одноимённые определения макроса](macros.md#macro-579)

Комментарий исходника

```
Declare generic pointer casts
```

<a id="sym-536232"></a>

## FVMReflection::GENERIC_POINTER_CAST_ASSIGN

Plugins/NetcodeUnitTest/NetcodeUnitTest/Source/NetcodeUnitTest/Public/NUTUtilReflection.h, строка 404 · prototype

```
FVMReflection::GENERIC_POINTER_CAST_ASSIGN(FString)
```

[Одноимённые определения макроса](macros.md#macro-579)

<a id="sym-536233"></a>

## FVMReflection::GENERIC_POINTER_CAST_ASSIGN

Plugins/NetcodeUnitTest/NetcodeUnitTest/Source/NetcodeUnitTest/Public/NUTUtilReflection.h, строка 405 · prototype

```
FVMReflection::GENERIC_POINTER_CAST_ASSIGN(FText)
```

[Одноимённые определения макроса](macros.md#macro-579)

<a id="sym-536234"></a>

## FVMReflection::operator bool

Plugins/NetcodeUnitTest/NetcodeUnitTest/Source/NetcodeUnitTest/Public/NUTUtilReflection.h, строка 414 · prototype

```
FVMReflection::operator bool()
```

[Разбор связанной реализации](symbols-0536.md#sym-535756)

Комментарий исходника

```
Cast to bool
```

<a id="sym-536235"></a>

## FVMReflection::operator FName

Plugins/NetcodeUnitTest/NetcodeUnitTest/Source/NetcodeUnitTest/Public/NUTUtilReflection.h, строка 419 · prototype

```
FVMReflection::operator FName()
```

[Разбор связанной реализации](symbols-0536.md#sym-535757)

Комментарий исходника

```
Cast to FName
```

<a id="sym-536236"></a>

## FVMReflection::operator FString

Plugins/NetcodeUnitTest/NetcodeUnitTest/Source/NetcodeUnitTest/Public/NUTUtilReflection.h, строка 424 · prototype

```
FVMReflection::operator FString()
```

[Разбор связанной реализации](symbols-0536.md#sym-535758)

Комментарий исходника

```
Cast to FString
```

<a id="sym-536237"></a>

## FVMReflection::operator FText

Plugins/NetcodeUnitTest/NetcodeUnitTest/Source/NetcodeUnitTest/Public/NUTUtilReflection.h, строка 429 · prototype

```
FVMReflection::operator FText()
```

[Разбор связанной реализации](symbols-0536.md#sym-535759)

Комментарий исходника

```
Cast to FText
```

<a id="sym-536238"></a>

## FVMReflection::operator UObject**

Plugins/NetcodeUnitTest/NetcodeUnitTest/Source/NetcodeUnitTest/Public/NUTUtilReflection.h, строка 434 · prototype

```
FVMReflection::operator UObject**()
```

[Разбор связанной реализации](symbols-0536.md#sym-535760)

Комментарий исходника

```
Cast to writable UObject* pointer (only valid for object properties)
```

<a id="sym-536239"></a>

## FVMReflection::operator UObject*

Plugins/NetcodeUnitTest/NetcodeUnitTest/Source/NetcodeUnitTest/Public/NUTUtilReflection.h, строка 439 · prototype

```
FVMReflection::operator UObject*()
```

[Разбор связанной реализации](symbols-0536.md#sym-535761)

Комментарий исходника

```
Cast to UObject*
```

<a id="sym-536240"></a>

## FVMReflection::operator FSoftObjectPtr*

Plugins/NetcodeUnitTest/NetcodeUnitTest/Source/NetcodeUnitTest/Public/NUTUtilReflection.h, строка 445 · prototype

```
FVMReflection::operator FSoftObjectPtr*()
```

[Разбор связанной реализации](symbols-0536.md#sym-535762)

Комментарий исходника

```
Cast to writable FSoftObjectPtr* (where write actions should be performed through FSoftObjectPrr methods, not by pointer assignment).
For FSoftObjectProperty
```

<a id="sym-536241"></a>

## FVMReflection::operator FScriptArray*

Plugins/NetcodeUnitTest/NetcodeUnitTest/Source/NetcodeUnitTest/Public/NUTUtilReflection.h, строка 453 · prototype

```
FVMReflection::operator FScriptArray*()
```

[Разбор связанной реализации](symbols-0536.md#sym-535763)

Комментарий исходника

```
Cast to FScriptArray* pointer (only valid for dynamic arrays), then cast to TArray<Type*>
NOTE: There is no FScriptArray** operator, as that should never be writable
NOTE: Use the TSharedPtr<FScriptArrayHelper> operator, if you need to modify an array of uncertain/undefined type
```

<a id="sym-536242"></a>

## FVMReflection::operator TSharedPtr<FScriptArrayHelper>

Plugins/NetcodeUnitTest/NetcodeUnitTest/Source/NetcodeUnitTest/Public/NUTUtilReflection.h, строка 459 · prototype

```
FVMReflection::operator TSharedPtr<FScriptArrayHelper>()
```

[Разбор связанной реализации](symbols-0536.md#sym-535764)

Комментарий исходника

```
Cast to an FScriptArrayHelper, which is useful for performing operations on arrays of an uncertain/undefined type
NOTE: Useful specifically in cases where you need to add to an array, less so for array iteration.
```

<a id="sym-536243"></a>

## FVMReflection::operator void*

Plugins/NetcodeUnitTest/NetcodeUnitTest/Source/NetcodeUnitTest/Public/NUTUtilReflection.h, строка 468 · prototype

```
FVMReflection::operator void*()
```

[Разбор связанной реализации](symbols-0536.md#sym-535765)

Комментарий исходника

```
Cast operator for structs in general - cast to void*, then cast to StructType*
```

<a id="sym-536244"></a>

## FVMReflection::GetStructRef

Plugins/NetcodeUnitTest/NetcodeUnitTest/Source/NetcodeUnitTest/Public/NUTUtilReflection.h, строка 475 · function

```
T * FVMReflection::GetStructRef()
```

AST · строки 475–480

```
477 Операция — static_assert(TModels_V<CStaticStructProvider, T>, "Only USTRUCT types can be passed to GetStructRef");
479 Возвращает (T*)(void*)(FVMReflection(*this)[TCHAR_TO_ANSI(*FString::Printf(TEXT("F%s"), *T::StaticStruct()->GetName()))])
```

<a id="sym-536245"></a>

## FVMReflection::operator =

Plugins/NetcodeUnitTest/NetcodeUnitTest/Source/NetcodeUnitTest/Public/NUTUtilReflection.h, строка 490 · prototype

```
FVMReflection & FVMReflection::operator =(bool Value)
```

[Разбор связанной реализации](symbols-0536.md#sym-535766)

Комментарий исходника

```
Assign a value to a bool property
```

<a id="sym-536246"></a>

## FVMReflection::operator =

Plugins/NetcodeUnitTest/NetcodeUnitTest/Source/NetcodeUnitTest/Public/NUTUtilReflection.h, строка 495 · prototype

```
FVMReflection & FVMReflection::operator =(UObject * Value)
```

[Разбор связанной реализации](symbols-0536.md#sym-535767)

Комментарий исходника

```
Assign a value to an object property
```

<a id="sym-536247"></a>

## FVMReflection::operator =

Plugins/NetcodeUnitTest/NetcodeUnitTest/Source/NetcodeUnitTest/Public/NUTUtilReflection.h, строка 501 · prototype

```
FVMReflection & FVMReflection::operator =(TCHAR * Value)
```

[Разбор связанной реализации](symbols-0536.md#sym-535768)

Комментарий исходника

```
Assign a value to either a string or an enum property (autodetects enums)
NOTE: Enums must be specified in format: EEnumName::EnumValueName
```

<a id="sym-536248"></a>

## FVMReflection::GetValueAsString

Plugins/NetcodeUnitTest/NetcodeUnitTest/Source/NetcodeUnitTest/Public/NUTUtilReflection.h, строка 515 · prototype

```
TValueOrError<FString,FString> FVMReflection::GetValueAsString()
```

[Разбор связанной реализации](symbols-0536.md#sym-535769)

Комментарий исходника

```
Converts the value of whatever the reflection helper is pointing to, into a human readable string.

@return	A human readable representation of what the reflection helper is pointing to
```

<a id="sym-536249"></a>

## FVMReflection::GetArrayNum

Plugins/NetcodeUnitTest/NetcodeUnitTest/Source/NetcodeUnitTest/Public/NUTUtilReflection.h, строка 522 · function

```
int32 FVMReflection::GetArrayNum() const
```

AST · строки 522–525

```
524 Возвращает (CanCastArray() ? (((FScriptArray*)FieldAddress)->Num()) : 0)
```

<a id="sym-536250"></a>

## FVMReflection::operator ,

Plugins/NetcodeUnitTest/NetcodeUnitTest/Source/NetcodeUnitTest/Public/NUTUtilReflection.h, строка 546 · prototype

```
FVMReflection & FVMReflection::operator ,(bool * bErrorPointer)
```

[Разбор связанной реализации](symbols-0536.md#sym-535770)

Комментарий исходника

```
Allows an inline method of returning the error status - the comma operator has the lowest precedence, so is executed last.

This also allows you to test for errors at every stage of reflection (although it's a bit ugly if done this way), e.g:
UObject* Result = (UObject*)(((FVMReflection(TestObjA), &bError)->*"AObjectRef", &bErrorA)->*"BObjectRef", &bErrorB);


Since the operator specifies a bool pointer though, we don't want to hold onto this pointer longer than necessary
(in case it becomes a dangling pointer), so it is unset every time an operator returns (with the exception of this operator).

This means both, that you can use error bools to catch errors from within specific parts of a statement,
while also avoiding invalid memory access:
(Cast)((->*"Blah", &bError)->*"Boo"):	Returns errors accessing 'Blah', but not 'Boo' or 'Cast'

It also means, that if you specify a bool right at the end of a reflection statement, before casting to a return type,
that you can use this last reflection statement to detect casting errors too:
(Cast)(->*"Blah"->*"Boo", &bError):		Returns errors accessing Blah, Boo, or with Cast
```

<a id="sym-536251"></a>

## FVMReflection::operator ,

Plugins/NetcodeUnitTest/NetcodeUnitTest/Source/NetcodeUnitTest/Public/NUTUtilReflection.h, строка 553 · prototype

```
FVMReflection & FVMReflection::operator ,(FString * OutHistory)
```

[Разбор связанной реализации](symbols-0536.md#sym-535771)

Комментарий исходника

```
As above, but returns the complete reflection history so far, including any errors

@param OutHistory	Takes and stores a temporary reference, to the a string for outputting the reflection history
```

<a id="sym-536252"></a>

## FVMReflection::IsError

Plugins/NetcodeUnitTest/NetcodeUnitTest/Source/NetcodeUnitTest/Public/NUTUtilReflection.h, строка 561 · function

```
bool FVMReflection::IsError() const
```

AST · строки 561–564

```
563 Возвращает bIsError
```

<a id="sym-536253"></a>

## FVMReflection::DisableFieldVerification

Plugins/NetcodeUnitTest/NetcodeUnitTest/Source/NetcodeUnitTest/Public/NUTUtilReflection.h, строка 569 · function

```
void FVMReflection::DisableFieldVerification()
```

AST · строки 569–573

```
571 Записывает в bSkipFieldVerification значение true
572 Записывает в bVerifiedFieldType значение true
```

<a id="sym-536254"></a>

## FVMReflection::GetHistory

Plugins/NetcodeUnitTest/NetcodeUnitTest/Source/NetcodeUnitTest/Public/NUTUtilReflection.h, строка 580 · function

```
FString FVMReflection::GetHistory() const
```

AST · строки 580–590

```
582 Объявляет — FString Result;
584 Перебор — for (FString CurString : History)
586   Обновляет Result операцией += с CurString
589 Возвращает Result
```

<a id="sym-536255"></a>

## FVMReflection::DebugDump

Plugins/NetcodeUnitTest/NetcodeUnitTest/Source/NetcodeUnitTest/Public/NUTUtilReflection.h, строка 596 · prototype

```
void FVMReflection::DebugDump()
```

[Разбор связанной реализации](symbols-0536.md#sym-535772)

Комментарий исходника

```
Does a complete debug dump of the state of this reflection instance, and disables further use
```

<a id="sym-536256"></a>

## FVMReflection::IsPropertyArray

Plugins/NetcodeUnitTest/NetcodeUnitTest/Source/NetcodeUnitTest/Public/NUTUtilReflection.h, строка 608 · function

```
bool FVMReflection::IsPropertyArray() const
```

AST · строки 608–613

```
610 Объявляет — const FProperty* CurProp = FieldInstance.Get<FProperty>();
612 Возвращает CurProp != nullptr && (CurProp->ArrayDim > 1 || CastField<FArrayProperty>(CurProp) != nullptr)
```

<a id="sym-536257"></a>

## FVMReflection::IsPropertyObject

Plugins/NetcodeUnitTest/NetcodeUnitTest/Source/NetcodeUnitTest/Public/NUTUtilReflection.h, строка 620 · function

```
bool FVMReflection::IsPropertyObject() const
```

AST · строки 620–624

```
622 Возвращает FieldInstance.IsValid() && (FieldInstance.IsA(FObjectProperty::StaticClass()) || FieldInstance.IsA(FWeakObjectProperty::StaticClass()) || FieldInstance.IsA(FSoftObjectProperty::StaticClass()))
```

<a id="sym-536258"></a>

## FVMReflection::CanCastProperty

Plugins/NetcodeUnitTest/NetcodeUnitTest/Source/NetcodeUnitTest/Public/NUTUtilReflection.h, строка 631 · function

```
bool FVMReflection::CanCastProperty() const
```

AST · строки 631–635

```
633 Возвращает !bIsError && BaseAddress != nullptr && FieldInstance.IsValid() && FieldAddress != nullptr && FieldInstance.IsA(FProperty::StaticClass()) && (!IsPropertyArray() || (bVerifiedFieldType && bSetArrayElement))
```

<a id="sym-536259"></a>

## FVMReflection::CanCastObject

Plugins/NetcodeUnitTest/NetcodeUnitTest/Source/NetcodeUnitTest/Public/NUTUtilReflection.h, строка 644 · function

```
bool FVMReflection::CanCastObject() const
```

AST · строки 644–664

```
646 Операция — static_assert(TPointerIsConvertibleFromTo<PropertyClass, FObjectPropertyBase>::Value, "PropertyClass must derive from FObjectPropertyBase");
649 Объявляет — bool bReturnVal = false;
651 Если (!bIsError && FieldInstance.IsValid() && (!IsPropertyArray() || (bVerifiedFieldType && bSetArrayElement)))
653   Объявляет — bool bBaseAddressIsObject = BaseAddress != nullptr && FieldInstance.IsA(UClass::StaticClass());
657   Объявляет — bool bFieldAddressIsObject = !bBaseAddressIsObject && bNextActionMustBeCast && FieldAddress != nullptr && FieldInstance.IsA(PropertyClass::StaticClass());
660   Записывает в bReturnVal значение bBaseAddressIsObject || bFieldAddressIsObject
663 Возвращает bReturnVal
```

<a id="sym-536260"></a>

## FVMReflection::CanCastArray

Plugins/NetcodeUnitTest/NetcodeUnitTest/Source/NetcodeUnitTest/Public/NUTUtilReflection.h, строка 671 · function

```
bool FVMReflection::CanCastArray() const
```

AST · строки 671–675

```
673 Возвращает !bIsError && BaseAddress != NULL && FieldInstance.IsValid() && FieldInstance.IsA(FArrayProperty::StaticClass()) && FieldAddress != NULL && bVerifiedFieldType && !bSetArrayElement
```

<a id="sym-536261"></a>

## FVMReflection::CanCastStruct

Plugins/NetcodeUnitTest/NetcodeUnitTest/Source/NetcodeUnitTest/Public/NUTUtilReflection.h, строка 682 · function

```
bool FVMReflection::CanCastStruct() const
```

AST · строки 682–686

```
684 Возвращает !bIsError && BaseAddress != NULL && FieldInstance.IsValid() && FieldInstance.IsA(UStruct::StaticClass()) && FieldAddress != NULL && bVerifiedFieldType
```

<a id="sym-536262"></a>

## FVMReflection::NotifyOperator

Plugins/NetcodeUnitTest/NetcodeUnitTest/Source/NetcodeUnitTest/Public/NUTUtilReflection.h, строка 696 · function

```
void FVMReflection::NotifyOperator(FString Operation)
```

AST · строки 696–706

```
699 Если (bNextActionMustBeCast)
701   Вызывает SetError(NextActionError + FString::Printf(TEXT(" Failed operation: %s"), *Operation))
704 Записывает в bOutError значение NULL
705 Записывает в OutHistoryPtr значение NULL
```

<a id="sym-536263"></a>

## FVMReflection::NotifyCastReturn

Plugins/NetcodeUnitTest/NetcodeUnitTest/Source/NetcodeUnitTest/Public/NUTUtilReflection.h, строка 711 · function

```
void FVMReflection::NotifyCastReturn()
```

AST · строки 711–715

```
713 Записывает в bOutError значение NULL
714 Записывает в OutHistoryPtr значение NULL
```

<a id="sym-536264"></a>

## FVMReflection::SetFieldAddress

Plugins/NetcodeUnitTest/NetcodeUnitTest/Source/NetcodeUnitTest/Public/NUTUtilReflection.h, строка 725 · prototype

```
void FVMReflection::SetFieldAddress(void * InFieldAddress,bool bSettingArrayElement=false)
```

[Разбор связанной реализации](symbols-0536.md#sym-535773)

Комментарий исходника

```
Encapsulates code that sets the field address

@param InFieldAddress		The new field address
@param bSettingArrayElement	Whether or not the new field address is for an array element
```

<a id="sym-536265"></a>

## FVMReflection::AddHistory

Plugins/NetcodeUnitTest/NetcodeUnitTest/Source/NetcodeUnitTest/Public/NUTUtilReflection.h, строка 732 · function

```
void FVMReflection::AddHistory(FString InHistory)
```

AST · строки 732–745

```
734 Вызывает History.Add(InHistory)
736 Если (OutHistoryPtr != NULL)
738   Записывает в *OutHistoryPtr значение TEXT("")
740   Перебор — for (auto CurStr : History)
742     Обновляет *OutHistoryPtr операцией += с CurStr
```

<a id="sym-536266"></a>

## FVMReflection::AddCastHistory

Plugins/NetcodeUnitTest/NetcodeUnitTest/Source/NetcodeUnitTest/Public/NUTUtilReflection.h, строка 752 · function

```
void FVMReflection::AddCastHistory(FString InHistory)
```

AST · строки 752–765

```
754 Вызывает History.Insert(InHistory, 0)
756 Если (OutHistoryPtr != NULL)
758   Записывает в *OutHistoryPtr значение TEXT("")
760   Перебор — for (auto CurStr : History)
762     Обновляет *OutHistoryPtr операцией += с CurStr
```

<a id="sym-536267"></a>

## FVMReflection::SetError

Plugins/NetcodeUnitTest/NetcodeUnitTest/Source/NetcodeUnitTest/Public/NUTUtilReflection.h, строка 773 · prototype

```
void FVMReflection::SetError(FString InError,bool bCastError=false)
```

[Разбор связанной реализации](symbols-0536.md#sym-535774)

Комментарий исходника

```
Sets the error status, and relays it to the error/history output pointers, if set

@param InError		The error description
@param bCastError	Whether or not this was a casting error
```

<a id="sym-536268"></a>

## FVMReflection::SetCastError

Plugins/NetcodeUnitTest/NetcodeUnitTest/Source/NetcodeUnitTest/Public/NUTUtilReflection.h, строка 775 · function

```
void FVMReflection::SetCastError(FString InHistory)
```

Передаёт управление SetError с аргументами InHistory, true. Сам вызов записан как отдельная инструкция.

AST · строки 775–778

```
777 Вызывает SetError(InHistory, true)
```

<a id="sym-536269"></a>

## FFuncReflection::FFuncReflection

Plugins/NetcodeUnitTest/NetcodeUnitTest/Source/NetcodeUnitTest/Public/NUTUtilReflection.h, строка 835 · function

```
FFuncReflection::FFuncReflection(UFunction * InFunction,const TCHAR * InFuncName)
```

AST · строки 835–841

```
836 Инициализирует — : FunctionName(InFuncName) , Function(InFunction) , ParmsMemory(Function) , ParmsRefl(ParmsMemory)
840 Пустое тело функции.
```

<a id="sym-536270"></a>

## FFuncReflection::FFuncReflection

Plugins/NetcodeUnitTest/NetcodeUnitTest/Source/NetcodeUnitTest/Public/NUTUtilReflection.h, строка 843 · function

```
FFuncReflection::FFuncReflection(UFunction * InFunction,const TCHAR * InFuncName,void * InParmsMemory)
```

AST · строки 843–849

```
844 Инициализирует — : FunctionName(InFuncName) , Function(InFunction) , ParmsMemory(Function, (uint8*)InParmsMemory) , ParmsRefl(ParmsMemory)
848 Пустое тело функции.
```

<a id="sym-536271"></a>

## FFuncReflection::FFuncReflection

Plugins/NetcodeUnitTest/NetcodeUnitTest/Source/NetcodeUnitTest/Public/NUTUtilReflection.h, строка 858 · function

```
FFuncReflection::FFuncReflection(const TCHAR * InClassName,const TCHAR * InFuncName)
```

AST · строки 858–861

```
859 Инициализирует — : FFuncReflection(FindUField<UFunction>(UClass::TryFindTypeSlow<UClass>(InClassName), InFuncName), InFuncName)
860 Пустое тело функции.
```

<a id="sym-536272"></a>

## FFuncReflection::FFuncReflection

Plugins/NetcodeUnitTest/NetcodeUnitTest/Source/NetcodeUnitTest/Public/NUTUtilReflection.h, строка 869 · function

```
FFuncReflection::FFuncReflection(UObject * TargetObj,const TCHAR * InFuncName)
```

AST · строки 869–872

```
870 Инициализирует — : FFuncReflection((TargetObj != nullptr ? TargetObj->FindFunction(InFuncName) : nullptr), InFuncName)
871 Пустое тело функции.
```

<a id="sym-536273"></a>

## FFuncReflection::FFuncReflection

Plugins/NetcodeUnitTest/NetcodeUnitTest/Source/NetcodeUnitTest/Public/NUTUtilReflection.h, строка 880 · function

```
FFuncReflection::FFuncReflection(UFunction * InFunction,void * InParms)
```

AST · строки 880–883

```
881 Инициализирует — : FFuncReflection(InFunction, *InFunction->GetName(), InParms)
882 Пустое тело функции.
```

<a id="sym-536274"></a>

## FFuncReflection::IsValid

Plugins/NetcodeUnitTest/NetcodeUnitTest/Source/NetcodeUnitTest/Public/NUTUtilReflection.h, строка 885 · function

```
bool FFuncReflection::IsValid() const
```

AST · строки 885–888

```
887 Возвращает Function != nullptr && ParmsMemory.IsValid() && !ParmsRefl.IsError()
```

<a id="sym-536275"></a>

## FFuncReflection::GetFunc

Plugins/NetcodeUnitTest/NetcodeUnitTest/Source/NetcodeUnitTest/Public/NUTUtilReflection.h, строка 890 · function

```
UFunction * FFuncReflection::GetFunc()
```

AST · строки 890–893

```
892 Возвращает Function
```

<a id="sym-536276"></a>

## FFuncReflection::GetParms

Plugins/NetcodeUnitTest/NetcodeUnitTest/Source/NetcodeUnitTest/Public/NUTUtilReflection.h, строка 895 · function

```
void * FFuncReflection::GetParms() const
```

AST · строки 895–898

```
897 Возвращает (void*)ParmsMemory.GetStructMemory()
```

<a id="sym-536277"></a>

## NUTUtilRefl::FunctionParmsToString

Plugins/NetcodeUnitTest/NetcodeUnitTest/Source/NetcodeUnitTest/Public/NUTUtilReflection.h, строка 931 · prototype

```
FString NUTUtilRefl::FunctionParmsToString(UFunction * InFunction,void * Parms)
```

[Разбор связанной реализации](symbols-0536.md#sym-535775)

Комментарий исходника

```
Iterates a functions parameters, and converts them to a human readable string
NOTE: Can not be passed back to functions that read parameters from a string, e.g. 'CallFunctionByNameWithArguments'
		@todo #JohnB: This would be a good goal though

@param InFunction	The function template whose parameters are being parsed
@param Parms			The parameter data to be parsed
@return				Returns the parsed parameter data
```

<a id="sym-536278"></a>

## FReflEvaluationContext::FReflEvaluationContext

Plugins/NetcodeUnitTest/NetcodeUnitTest/Source/NetcodeUnitTest/Public/NUTUtilReflectionParser.h, строка 31 · function

```
FReflEvaluationContext::FReflEvaluationContext()
```

AST · строки 31–34

```
32 Инициализирует — : Refl(nullptr)
33 Пустое тело функции.
```

<a id="sym-536279"></a>

## FContextPointer::FContextPointer

Plugins/NetcodeUnitTest/NetcodeUnitTest/Source/NetcodeUnitTest/Public/NUTUtilReflectionParser.h, строка 48 · function

```
FContextPointer::FContextPointer(FReflEvaluationContext * InContext)
```

AST · строки 48–51

```
49 Инициализирует — : Context(InContext)
50 Пустое тело функции.
```

<a id="sym-536280"></a>

## FTestResultPointer::FTestResultPointer

Plugins/NetcodeUnitTest/NetcodeUnitTest/Source/NetcodeUnitTest/Public/NUTUtilReflectionParser.h, строка 59 · function

```
FTestResultPointer::FTestResultPointer(FTestResult * InResult)
```

AST · строки 59–62

```
60 Инициализирует — : Result(InResult)
61 Пустое тело функции.
```

<a id="sym-536281"></a>

## FVMReflectionParser::FVMReflectionParser

Plugins/NetcodeUnitTest/NetcodeUnitTest/Source/NetcodeUnitTest/Public/NUTUtilReflectionParser.h, строка 76 · prototype

```
FVMReflectionParser::FVMReflectionParser()
```

[Разбор связанной реализации](symbols-0536.md#sym-535778)

Комментарий исходника

```
Base constructor
```

<a id="sym-536282"></a>

## FVMReflectionParser::Evaluate

Plugins/NetcodeUnitTest/NetcodeUnitTest/Source/NetcodeUnitTest/Public/NUTUtilReflectionParser.h, строка 86 · prototype

```
TValueOrError<TSharedPtr<FVMReflection>,FExpressionError> FVMReflectionParser::Evaluate(const TCHAR * InExpression,UObject * InTargetObj=nullptr) const
```

[Разбор связанной реализации](symbols-0536.md#sym-535787)

Комментарий исходника

```
Evaluate the given reflection expression, into an FVMReflection instance

@param InExpression	The expression to evaluate
@param InTargetObj	Optionally, the target object to perform reflection on
@return				Returns either a shared pointer to an FVMReflection instance, or an error
```

<a id="sym-536283"></a>

## FVMReflectionParser::EvaluateString

Plugins/NetcodeUnitTest/NetcodeUnitTest/Source/NetcodeUnitTest/Public/NUTUtilReflectionParser.h, строка 95 · prototype

```
TValueOrError<FString,FExpressionError> FVMReflectionParser::EvaluateString(const TCHAR * InExpression,UObject * InTargetObj=nullptr) const
```

[Разбор связанной реализации](symbols-0536.md#sym-535788)

Комментарий исходника

```
As above, except converts whatever the final reflection state points to, into a human readable string

@param InExpression	The expression to evaluate
@param InTargetObj	Optionally, the target object to perform reflection on
@return				Returns either a string representing the final reflection state, or an error
```

<a id="sym-536284"></a>

## FVMReflectionParser::ParseIdentifier

Plugins/NetcodeUnitTest/NetcodeUnitTest/Source/NetcodeUnitTest/Public/NUTUtilReflectionParser.h, строка 105 · prototype

```
TOptional<FStringToken> FVMReflectionParser::ParseIdentifier(const FTokenStream & InStream,FStringToken * Accumulate=nullptr)
```

[Разбор связанной реализации](symbols-0536.md#sym-535789)

Комментарий исходника

```
Attempts to parse an identifier token (variable/function name) from the stream

@param InStream		The stream to attempt token parsing on
@param Accumulate	Optionally specify an existing string token, to append the parsed token to
@return				If successful, returns the parsed string token, if false, returns nothing and IsSet will be false.
```

<a id="sym-536285"></a>

## FVMReflectionParser::ParseArraySubscript

Plugins/NetcodeUnitTest/NetcodeUnitTest/Source/NetcodeUnitTest/Public/NUTUtilReflectionParser.h, строка 114 · prototype

```
TOptional<FStringToken> FVMReflectionParser::ParseArraySubscript(const FTokenStream & InStream,FStringToken * Accumulate=nullptr)
```

[Разбор связанной реализации](symbols-0536.md#sym-535791)

Комментарий исходника

```
Attempts to parse an array subscript operator, Array[Num], from the stream

@param InStream		The stream to attempt token parsing on
@param Accumulate	Optionally specify an existing string token, to append the parsed token to
@return				If successful, returns the parsed string token, if false, returns nothing and IsSet will be false.
```

<a id="sym-536286"></a>

## FVMReflectionParser::TestConstruct

Plugins/NetcodeUnitTest/NetcodeUnitTest/Source/NetcodeUnitTest/Public/NUTUtilReflectionParser.h, строка 122 · prototype

```
void FVMReflectionParser::TestConstruct()
```

[Разбор связанной реализации](symbols-0536.md#sym-535793)

Комментарий исходника

```
Initializes automated testing parser parameters.
```

<a id="sym-536287"></a>

## FVMReflectionParser::TestEvaluate

Plugins/NetcodeUnitTest/NetcodeUnitTest/Source/NetcodeUnitTest/Public/NUTUtilReflectionParser.h, строка 130 · prototype

```
TValueOrError<FString,FExpressionError> FVMReflectionParser::TestEvaluate(const TCHAR * InExpression) const
```

[Разбор связанной реализации](symbols-0536.md#sym-535798)

Комментарий исходника

```
Evaluates a test expression

@param InExpression	The expression to evaluate
@return				Returns the result of the test
```

<a id="sym-536288"></a>

## DECLARE_DELEGATE_FourParams

Plugins/NetcodeUnitTest/NetcodeUnitTest/Source/NetcodeUnitTest/Public/Net/NUTUtilNet.h, строка 42 · prototype

```
DECLARE_DELEGATE_FourParams(FOnProcessNetEvent,AActor *,UFunction *,void *,bool &)
```

Явное объявление · строки 42–42

```
Объявляет одноадресный делегат. Аргументы объявления — (FOnProcessNetEvent,AActor *,UFunction *,void *,bool &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:75  UE_PRIVATE_DECLARE_DELEGATE( DelegateName, void(Param1Type, Param2Type, Param3Type, Param4Type))
```

<a id="sym-536289"></a>

## DECLARE_DELEGATE_RetVal_FourParams

Plugins/NetcodeUnitTest/NetcodeUnitTest/Source/NetcodeUnitTest/Public/Net/NUTUtilNet.h, строка 52 · prototype

```
DECLARE_DELEGATE_RetVal_FourParams(bool,FOnNetSerializeItem,FArchive &,UPackageMap *,void *,TArray<uint8> *)
```

Явное объявление · строки 52–52

```
Объявляет одноадресный делегат. Аргументы объявления — (bool,FOnNetSerializeItem,FArchive &,UPackageMap *,void *,TArray<uint8> *). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:81  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, ReturnValueType(Param1Type, Param2Type, Param3Type, Param4Type))
```

<a id="sym-536290"></a>

## FProcessEventHook::Get

Plugins/NetcodeUnitTest/NetcodeUnitTest/Source/NetcodeUnitTest/Public/Net/NUTUtilNet.h, строка 66 · function

```
FProcessEventHook & FProcessEventHook::Get()
```

Границы Ctags · строки 66–76

```
68 Объявляет — static FProcessEventHook* HookSingular = nullptr;
70 Если (HookSingular == nullptr)
72   Записывает в HookSingular значение new FProcessEventHook()
75 Возвращает *HookSingular
```

<a id="sym-536291"></a>

## FProcessEventHook::FProcessEventHook

Plugins/NetcodeUnitTest/NetcodeUnitTest/Source/NetcodeUnitTest/Public/Net/NUTUtilNet.h, строка 82 · function

```
FProcessEventHook::FProcessEventHook()
```

AST · строки 82–88

```
83 Инициализирует — : NetEventHooks() , EventHooks() , GlobalNetEventHooks() , GlobalEventHooks()
87 Пустое тело функции.
```

<a id="sym-536292"></a>

## FProcessEventHook::AddRPCHook

Plugins/NetcodeUnitTest/NetcodeUnitTest/Source/NetcodeUnitTest/Public/Net/NUTUtilNet.h, строка 96 · prototype

```
void FProcessEventHook::AddRPCHook(UWorld * InWorld,FOnProcessNetEvent InHook)
```

[Разбор связанной реализации](symbols-0536.md#sym-535804)

Комментарий исходника

```
Adds an RPC hook for the specified UWorld.

@param InWorld	The UWorld whose RPC's should be hooked
@param InHook	The delegate for handling the hooked RPC's
```

<a id="sym-536293"></a>

## FProcessEventHook::RemoveRPCHook

Plugins/NetcodeUnitTest/NetcodeUnitTest/Source/NetcodeUnitTest/Public/Net/NUTUtilNet.h, строка 103 · prototype

```
void FProcessEventHook::RemoveRPCHook(UWorld * InWorld)
```

[Разбор связанной реализации](symbols-0536.md#sym-535805)

Комментарий исходника

```
Removes the RPC hook for the specified UWorld.

@param InWorld	The UWorld whose RPC hook should be cleared.
```

<a id="sym-536294"></a>

## FProcessEventHook::AddEventHook

Plugins/NetcodeUnitTest/NetcodeUnitTest/Source/NetcodeUnitTest/Public/Net/NUTUtilNet.h, строка 111 · prototype

```
void FProcessEventHook::AddEventHook(UWorld * InWorld,FOnProcessNetEvent InHook)
```

[Разбор связанной реализации](symbols-0536.md#sym-535806)

Комментарий исходника

```
Adds a non-RPC hook for the specified UWorld.

@param InWorld	The UWorld whose RPC's should be hooked
@param InHook	The delegate for handling the hooked events
```

<a id="sym-536295"></a>

## FProcessEventHook::RemoveEventHook

Plugins/NetcodeUnitTest/NetcodeUnitTest/Source/NetcodeUnitTest/Public/Net/NUTUtilNet.h, строка 118 · prototype

```
void FProcessEventHook::RemoveEventHook(UWorld * InWorld)
```

[Разбор связанной реализации](symbols-0536.md#sym-535807)

Комментарий исходника

```
Removes the hook for the specified UWorld.

@param InWorld	The UWorld whose RPC hook should be cleared.
```

<a id="sym-536296"></a>

## FProcessEventHook::AddGlobalRPCHook

Plugins/NetcodeUnitTest/NetcodeUnitTest/Source/NetcodeUnitTest/Public/Net/NUTUtilNet.h, строка 126 · prototype

```
FDelegateHandle FProcessEventHook::AddGlobalRPCHook(FOnProcessNetEvent InHook)
```

[Разбор связанной реализации](symbols-0536.md#sym-535808)

Комментарий исходника

```
Adds a global RPC hook.

@param InHook	The delegate for handling the hooked RPC's
@return			Returns a delegate handle, used for removing the hook later
```

<a id="sym-536297"></a>

## FProcessEventHook::RemoveGlobalRPCHook

Plugins/NetcodeUnitTest/NetcodeUnitTest/Source/NetcodeUnitTest/Public/Net/NUTUtilNet.h, строка 133 · prototype

```
void FProcessEventHook::RemoveGlobalRPCHook(FDelegateHandle InHandle)
```

[Разбор связанной реализации](symbols-0536.md#sym-535809)

Комментарий исходника

```
Removes the specified global RPC hook

@param InHandle	The handle to the global RPC hook to remove
```

<a id="sym-536298"></a>

## FProcessEventHook::AddGlobalEventHook

Plugins/NetcodeUnitTest/NetcodeUnitTest/Source/NetcodeUnitTest/Public/Net/NUTUtilNet.h, строка 141 · prototype

```
FDelegateHandle FProcessEventHook::AddGlobalEventHook(FOnProcessNetEvent InHook)
```

[Разбор связанной реализации](symbols-0536.md#sym-535811)

Комментарий исходника

```
Adds a global non-RPC hook.

@param InHook	The delegate for handling the hooked events
@return			Returns a delegate handle, used for removing the hook later
```

<a id="sym-536299"></a>

## FProcessEventHook::RemoveGlobalEventHook

Plugins/NetcodeUnitTest/NetcodeUnitTest/Source/NetcodeUnitTest/Public/Net/NUTUtilNet.h, строка 148 · prototype

```
void FProcessEventHook::RemoveGlobalEventHook(FDelegateHandle InHandle)
```

[Разбор связанной реализации](symbols-0536.md#sym-535812)

Комментарий исходника

```
Removes the specified global non-RPC hook

@param InHandle	The handle to the global non-RPC hook to remove
```

<a id="sym-536300"></a>

## FProcessEventHook::PreAddHook

Plugins/NetcodeUnitTest/NetcodeUnitTest/Source/NetcodeUnitTest/Public/Net/NUTUtilNet.h, строка 155 · prototype

```
void FProcessEventHook::PreAddHook()
```

[Разбор связанной реализации](symbols-0536.md#sym-535814)

Комментарий исходника

```
Checks performed prior to adding any hooks
```

<a id="sym-536301"></a>

## FProcessEventHook::PostRemoveHook

Plugins/NetcodeUnitTest/NetcodeUnitTest/Source/NetcodeUnitTest/Public/Net/NUTUtilNet.h, строка 160 · prototype

```
void FProcessEventHook::PostRemoveHook()
```

[Разбор связанной реализации](symbols-0536.md#sym-535815)

Комментарий исходника

```
Checks performed after removing any hooks
```

<a id="sym-536302"></a>

## FProcessEventHook::HandleProcessEvent

Plugins/NetcodeUnitTest/NetcodeUnitTest/Source/NetcodeUnitTest/Public/Net/NUTUtilNet.h, строка 165 · prototype

```
bool FProcessEventHook::HandleProcessEvent(AActor * Actor,UFunction * Function,void * Parameters)
```

[Разбор связанной реализации](symbols-0536.md#sym-535816)

Комментарий исходника

```
Base hook for AActor::ProcessEventDelegate - responsible for filtering based on RPC events and Actor UWorld
```

<a id="sym-536303"></a>

## FNetworkNotifyHook::FNetworkNotifyHook

Plugins/NetcodeUnitTest/NetcodeUnitTest/Source/NetcodeUnitTest/Public/Net/NUTUtilNet.h, строка 194 · function

```
FNetworkNotifyHook::FNetworkNotifyHook()
```

AST · строки 194–202

```
195 Инициализирует — : FNetworkNotify() , NotifyAcceptingConnectionDelegate() , NotifyAcceptedConnectionDelegate() , NotifyAcceptingChannelDelegate() , NotifyControlMessageDelegate() , HookedNotify(NULL)
201 Пустое тело функции.
```

<a id="sym-536304"></a>

## FNetworkNotifyHook::FNetworkNotifyHook

Plugins/NetcodeUnitTest/NetcodeUnitTest/Source/NetcodeUnitTest/Public/Net/NUTUtilNet.h, строка 207 · function

```
FNetworkNotifyHook::FNetworkNotifyHook(FNetworkNotify * InHookNotify)
```

AST · строки 207–211

```
208 Инициализирует — : FNetworkNotify() , HookedNotify(InHookNotify)
210 Пустое тело функции.
```

<a id="sym-536305"></a>

## FNetworkNotifyHook::~FNetworkNotifyHook

Plugins/NetcodeUnitTest/NetcodeUnitTest/Source/NetcodeUnitTest/Public/Net/NUTUtilNet.h, строка 216 · function

```
FNetworkNotifyHook::~FNetworkNotifyHook()
```

AST · строки 216–218

```
217 Пустое тело функции.
```

<a id="sym-536306"></a>

## FNetworkNotifyHook::NotifyAcceptingConnection

Plugins/NetcodeUnitTest/NetcodeUnitTest/Source/NetcodeUnitTest/Public/Net/NUTUtilNet.h, строка 226 · prototype

```
EAcceptConnection::Type FNetworkNotifyHook::NotifyAcceptingConnection()
```

[Разбор связанной реализации](symbols-0536.md#sym-535817)

<a id="sym-536307"></a>

## FNetworkNotifyHook::NotifyAcceptedConnection

Plugins/NetcodeUnitTest/NetcodeUnitTest/Source/NetcodeUnitTest/Public/Net/NUTUtilNet.h, строка 228 · prototype

```
void FNetworkNotifyHook::NotifyAcceptedConnection(UNetConnection * Connection)
```

[Разбор связанной реализации](symbols-0536.md#sym-535818)

<a id="sym-536308"></a>

## FNetworkNotifyHook::NotifyAcceptingChannel

Plugins/NetcodeUnitTest/NetcodeUnitTest/Source/NetcodeUnitTest/Public/Net/NUTUtilNet.h, строка 230 · prototype

```
bool FNetworkNotifyHook::NotifyAcceptingChannel(UChannel * Channel)
```

[Разбор связанной реализации](symbols-0536.md#sym-535819)

<a id="sym-536309"></a>

## FNetworkNotifyHook::NotifyControlMessage

Plugins/NetcodeUnitTest/NetcodeUnitTest/Source/NetcodeUnitTest/Public/Net/NUTUtilNet.h, строка 232 · prototype

```
void FNetworkNotifyHook::NotifyControlMessage(UNetConnection * Connection,uint8 MessageType,FInBunch & Bunch)
```

[Разбор связанной реализации](symbols-0536.md#sym-535820)

<a id="sym-536310"></a>

## FNetworkNotifyHook::DECLARE_DELEGATE_RetVal

Plugins/NetcodeUnitTest/NetcodeUnitTest/Source/NetcodeUnitTest/Public/Net/NUTUtilNet.h, строка 235 · prototype

```
FNetworkNotifyHook::DECLARE_DELEGATE_RetVal(EAcceptConnection::Type,FNotifyAcceptingConnectionDelegate)
```

Явное объявление · строки 235–235

```
Объявляет одноадресный делегат. Аргументы объявления — (EAcceptConnection::Type,FNotifyAcceptingConnectionDelegate). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:41  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, ReturnValueType())
```

<a id="sym-536311"></a>

## FNetworkNotifyHook::DECLARE_DELEGATE_OneParam

Plugins/NetcodeUnitTest/NetcodeUnitTest/Source/NetcodeUnitTest/Public/Net/NUTUtilNet.h, строка 236 · prototype

```
FNetworkNotifyHook::DECLARE_DELEGATE_OneParam(FNotifyAcceptedConnectionDelegate,UNetConnection *)
```

Явное объявление · строки 236–236

```
Объявляет одноадресный делегат. Аргументы объявления — (FNotifyAcceptedConnectionDelegate,UNetConnection *). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:48  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-536312"></a>

## FNetworkNotifyHook::DECLARE_DELEGATE_RetVal_OneParam

Plugins/NetcodeUnitTest/NetcodeUnitTest/Source/NetcodeUnitTest/Public/Net/NUTUtilNet.h, строка 237 · prototype

```
FNetworkNotifyHook::DECLARE_DELEGATE_RetVal_OneParam(bool,FNotifyAcceptingChannelDelegate,UChannel *)
```

Явное объявление · строки 237–237

```
Объявляет одноадресный делегат. Аргументы объявления — (bool,FNotifyAcceptingChannelDelegate,UChannel *). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:54  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, ReturnValueType(Param1Type))
```

<a id="sym-536313"></a>

## FNetworkNotifyHook::DECLARE_DELEGATE_RetVal_ThreeParams

Plugins/NetcodeUnitTest/NetcodeUnitTest/Source/NetcodeUnitTest/Public/Net/NUTUtilNet.h, строка 238 · prototype

```
FNetworkNotifyHook::DECLARE_DELEGATE_RetVal_ThreeParams(bool,FNotifyControlMessageDelegate,UNetConnection *,uint8,FInBunch &)
```

Явное объявление · строки 238–238

```
Объявляет одноадресный делегат. Аргументы объявления — (bool,FNotifyControlMessageDelegate,UNetConnection *,uint8,FInBunch &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:72  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, ReturnValueType(Param1Type, Param2Type, Param3Type))
```

<a id="sym-536314"></a>

## FWorldTickHook::FInternalGCObject::FInternalGCObject

Plugins/NetcodeUnitTest/NetcodeUnitTest/Source/NetcodeUnitTest/Public/Net/NUTUtilNet.h, строка 262 · prototype

```
FWorldTickHook::FInternalGCObject::FInternalGCObject()
```

Явное объявление · строки 262–262

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-536315"></a>

## FWorldTickHook::FInternalGCObject::FInternalGCObject

Plugins/NetcodeUnitTest/NetcodeUnitTest/Source/NetcodeUnitTest/Public/Net/NUTUtilNet.h, строка 264 · function

```
FWorldTickHook::FInternalGCObject::FInternalGCObject(FWorldTickHook * InOwner)
```

AST · строки 264–267

```
265 Инициализирует — : Owner(InOwner)
266 Пустое тело функции.
```

<a id="sym-536316"></a>

## FWorldTickHook::FInternalGCObject::AddReferencedObjects

Plugins/NetcodeUnitTest/NetcodeUnitTest/Source/NetcodeUnitTest/Public/Net/NUTUtilNet.h, строка 269 · prototype

```
void FWorldTickHook::FInternalGCObject::AddReferencedObjects(FReferenceCollector & Collector)
```

[Разбор связанной реализации](symbols-0536.md#sym-535821)

<a id="sym-536317"></a>

## FWorldTickHook::FInternalGCObject::GetReferencerName

Plugins/NetcodeUnitTest/NetcodeUnitTest/Source/NetcodeUnitTest/Public/Net/NUTUtilNet.h, строка 270 · prototype

```
FString FWorldTickHook::FInternalGCObject::GetReferencerName() const
```

[Разбор связанной реализации](symbols-0536.md#sym-535822)

<a id="sym-536318"></a>

## FWorldTickHook::FWorldTickHook

Plugins/NetcodeUnitTest/NetcodeUnitTest/Source/NetcodeUnitTest/Public/Net/NUTUtilNet.h, строка 277 · function

```
FWorldTickHook::FWorldTickHook(UWorld * InWorld)
```

AST · строки 277–281

```
278 Инициализирует — : AttachedWorld(InWorld) , InternalGC(this)
280 Пустое тело функции.
```

<a id="sym-536319"></a>

## FWorldTickHook::Init

Plugins/NetcodeUnitTest/NetcodeUnitTest/Source/NetcodeUnitTest/Public/Net/NUTUtilNet.h, строка 283 · prototype

```
void FWorldTickHook::Init()
```

[Разбор связанной реализации](symbols-0536.md#sym-535823)

<a id="sym-536320"></a>

## FWorldTickHook::Cleanup

Plugins/NetcodeUnitTest/NetcodeUnitTest/Source/NetcodeUnitTest/Public/Net/NUTUtilNet.h, строка 285 · prototype

```
void FWorldTickHook::Cleanup()
```

[Разбор связанной реализации](symbols-0536.md#sym-535824)

<a id="sym-536321"></a>

## FWorldTickHook::TickDispatch

Plugins/NetcodeUnitTest/NetcodeUnitTest/Source/NetcodeUnitTest/Public/Net/NUTUtilNet.h, строка 288 · prototype

```
void FWorldTickHook::TickDispatch(float DeltaTime)
```

[Разбор связанной реализации](symbols-0536.md#sym-535825)

<a id="sym-536322"></a>

## FWorldTickHook::PostTickFlush

Plugins/NetcodeUnitTest/NetcodeUnitTest/Source/NetcodeUnitTest/Public/Net/NUTUtilNet.h, строка 290 · prototype

```
void FWorldTickHook::PostTickFlush()
```

[Разбор связанной реализации](symbols-0536.md#sym-535826)

<a id="sym-536323"></a>

## FScopedNetObjectReplace::FScopedNetObjectReplace

Plugins/NetcodeUnitTest/NetcodeUnitTest/Source/NetcodeUnitTest/Public/Net/NUTUtilNet.h, строка 316 · prototype

```
FScopedNetObjectReplace::FScopedNetObjectReplace(UClientUnitTest * InUnitTest,UObject * InObjToReplace,UObject * InObjReplacement)
```

[Разбор связанной реализации](symbols-0536.md#sym-535827)

<a id="sym-536324"></a>

## FScopedNetObjectReplace::~FScopedNetObjectReplace

Plugins/NetcodeUnitTest/NetcodeUnitTest/Source/NetcodeUnitTest/Public/Net/NUTUtilNet.h, строка 318 · prototype

```
FScopedNetObjectReplace::~FScopedNetObjectReplace()
```

[Разбор связанной реализации](symbols-0536.md#sym-535828)

<a id="sym-536325"></a>

## FScopedNetNameReplace::FScopedNetNameReplace

Plugins/NetcodeUnitTest/NetcodeUnitTest/Source/NetcodeUnitTest/Public/Net/NUTUtilNet.h, строка 334 · prototype

```
FScopedNetNameReplace::FScopedNetNameReplace(UMinimalClient * InMinClient,const FOnSerializeName::FDelegate & InDelegate)
```

[Разбор связанной реализации](symbols-0536.md#sym-535829)

<a id="sym-536326"></a>

## FScopedNetNameReplace::FScopedNetNameReplace

Plugins/NetcodeUnitTest/NetcodeUnitTest/Source/NetcodeUnitTest/Public/Net/NUTUtilNet.h, строка 337 · prototype

```
FScopedNetNameReplace::FScopedNetNameReplace(UMinimalClient * InMinClient,FName InNameToReplace,FName InNameReplacement)
```

[Разбор связанной реализации](symbols-0536.md#sym-535831)

Комментарий исходника

```
@todo #JohnB: This variation is not tested
```

<a id="sym-536327"></a>

## FScopedNetNameReplace::~FScopedNetNameReplace

Plugins/NetcodeUnitTest/NetcodeUnitTest/Source/NetcodeUnitTest/Public/Net/NUTUtilNet.h, строка 339 · prototype

```
FScopedNetNameReplace::~FScopedNetNameReplace()
```

[Разбор связанной реализации](symbols-0536.md#sym-535832)

<a id="sym-536328"></a>

## FScopedRPCParamReplace::FScopedRPCParamReplace

Plugins/NetcodeUnitTest/NetcodeUnitTest/Source/NetcodeUnitTest/Public/Net/NUTUtilNet.h, строка 353 · prototype

```
FScopedRPCParamReplace::FScopedRPCParamReplace(UMinimalClient * InMinClient,UFunction * InTargetRPC,FString InParamName,const FOnNetSerializeItem & InSerializeHook)
```

[Разбор связанной реализации](symbols-0536.md#sym-535833)

<a id="sym-536329"></a>

## FScopedRPCParamReplace::~FScopedRPCParamReplace

Plugins/NetcodeUnitTest/NetcodeUnitTest/Source/NetcodeUnitTest/Public/Net/NUTUtilNet.h, строка 356 · prototype

```
FScopedRPCParamReplace::~FScopedRPCParamReplace()
```

[Разбор связанной реализации](symbols-0536.md#sym-535834)

<a id="sym-536330"></a>

## FNetPropertyHook::NetSerializeItem

Plugins/NetcodeUnitTest/NetcodeUnitTest/Source/NetcodeUnitTest/Public/Net/NUTUtilNet.h, строка 372 · prototype

```
bool FNetPropertyHook::NetSerializeItem(FArchive & Ar,UPackageMap * Map,TNotNull<void * > Data,TArray<uint8> * MetaData) const
```

[Разбор связанной реализации](symbols-0536.md#sym-535835)

<a id="sym-536331"></a>

## FNetPropertyHook::FNetPropertyHook

Plugins/NetcodeUnitTest/NetcodeUnitTest/Source/NetcodeUnitTest/Public/Net/NUTUtilNet.h, строка 376 · function

```
FNetPropertyHook::FNetPropertyHook(FFieldVariant InOwner,const FName & InName)
```

AST · строки 376–378

```
377 Инициализирует — : FProperty(InOwner, InName)
378 Пустое тело функции.
```

<a id="sym-536332"></a>

## NUTNet::HandleBeaconReplicate

Plugins/NetcodeUnitTest/NetcodeUnitTest/Source/NetcodeUnitTest/Public/Net/NUTUtilNet.h, строка 397 · prototype

```
void NUTNet::HandleBeaconReplicate(AActor * InBeacon,UNetConnection * InConnection)
```

[Разбор связанной реализации](symbols-0536.md#sym-535836)

Комментарий исходника

```
Handles setting up the client beacon once it is replicated, so that it can properly send RPC's
(normally the serverside client beacon links up with the pre-existing beacon on the clientside,
but with unit tests there is no pre-existing clientside beacon)

@param InBeacon		The beacon that should be setup
@param InConnection	The connection associated with the beacon
```

<a id="sym-536333"></a>

## NUTNet::CreateUnitTestWorld

Plugins/NetcodeUnitTest/NetcodeUnitTest/Source/NetcodeUnitTest/Public/Net/NUTUtilNet.h, строка 406 · prototype

```
UWorld * NUTNet::CreateUnitTestWorld(bool bHookTick=true)
```

[Разбор связанной реализации](symbols-0536.md#sym-535837)

Комментарий исходника

```
Creates a barebones/minimal UWorld, for setting up minimal client connections,
and as a container for objects in the unit test commandlet

@return	Returns the created UWorld object
```

<a id="sym-536334"></a>

## NUTNet::MarkUnitTestWorldForCleanup

Plugins/NetcodeUnitTest/NetcodeUnitTest/Source/NetcodeUnitTest/Public/Net/NUTUtilNet.h, строка 414 · prototype

```
void NUTNet::MarkUnitTestWorldForCleanup(UWorld * CleanupWorld,bool bImmediate=false)
```

[Разбор связанной реализации](symbols-0536.md#sym-535838)

Комментарий исходника

```
Marks the specified unit test world for cleanup

@param CleanupWorld	The unit test world to be marked for cleanup
@param bImmediate	If true, all unit test worlds pending cleanup, are immediately cleaned up
```

<a id="sym-536335"></a>

## NUTNet::CleanupUnitTestWorlds

Plugins/NetcodeUnitTest/NetcodeUnitTest/Source/NetcodeUnitTest/Public/Net/NUTUtilNet.h, строка 419 · prototype

```
void NUTNet::CleanupUnitTestWorlds()
```

[Разбор связанной реализации](symbols-0536.md#sym-535839)

Комментарий исходника

```
Cleans up unit test worlds queued for cleanup
```

<a id="sym-536336"></a>

## NUTNet::IsUnitTestWorld

Plugins/NetcodeUnitTest/NetcodeUnitTest/Source/NetcodeUnitTest/Public/Net/NUTUtilNet.h, строка 424 · prototype

```
bool NUTNet::IsUnitTestWorld(UWorld * InWorld)
```

[Разбор связанной реализации](symbols-0536.md#sym-535841)

Комментарий исходника

```
Returns true, if the specified world is a unit test world
```

<a id="sym-536337"></a>

## DECLARE_LOG_CATEGORY_EXTERN

Plugins/NetcodeUnitTest/NetcodeUnitTest/Source/NetcodeUnitTest/Public/NetcodeUnitTest.h, строка 29 · prototype

```
DECLARE_LOG_CATEGORY_EXTERN(LogUnitTest,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-328)

<a id="sym-536338"></a>

## DECLARE_LOG_CATEGORY_EXTERN

Plugins/NetcodeUnitTest/NetcodeUnitTest/Source/NetcodeUnitTest/Public/NetcodeUnitTest.h, строка 32 · prototype

```
DECLARE_LOG_CATEGORY_EXTERN(NetCodeTestNone,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-328)

Комментарий исходника

```
Hack to allow log entries to print without the category (specify log type of 'none')
```

<a id="sym-536339"></a>

## FLogWidgetCommands::FLogWidgetCommands

Plugins/NetcodeUnitTest/NetcodeUnitTest/Source/NetcodeUnitTest/Public/UI/LogWidgetCommands.h, строка 15 · function

```
FLogWidgetCommands::FLogWidgetCommands()
```

AST · строки 15–21

```
16 Инициализирует — : TCommands<FLogWidgetCommands>("NUTLogWidget", FText::FromString(TEXT("Unit Test Log")), NAME_None, FCoreStyle::Get().GetStyleSetName()) , CopyLogLines(NULL) , FindLogText(NULL)
20 Пустое тело функции.
```

<a id="sym-536340"></a>

## FLogWidgetCommands::RegisterCommands

Plugins/NetcodeUnitTest/NetcodeUnitTest/Source/NetcodeUnitTest/Public/UI/LogWidgetCommands.h, строка 26 · prototype

```
void FLogWidgetCommands::RegisterCommands()
```

[Разбор связанной реализации](symbols-0536.md#sym-535889)

Комментарий исходника

```
Register commands
```

<a id="sym-536341"></a>

## FLogGridEntry::FLogGridEntry

Plugins/NetcodeUnitTest/NetcodeUnitTest/Source/NetcodeUnitTest/Public/UI/LogWindowManager.h, строка 50 · function

```
FLogGridEntry::FLogGridEntry()
```

AST · строки 50–57

```
51 Инициализирует — : LogWindow(NULL) , Top(0.f) , Bottom(0.f) , Left(0.f) , Right(0.f)
56 Пустое тело функции.
```

<a id="sym-536342"></a>

## FLogWindowManager::FLogWindowManager

Plugins/NetcodeUnitTest/NetcodeUnitTest/Source/NetcodeUnitTest/Public/UI/LogWindowManager.h, строка 80 · function

```
FLogWindowManager::FLogWindowManager()
```

AST · строки 80–88

```
81 Инициализирует — : bInitialized(false) , GridSpaces() , LastLogWindowPos(-1) , OverflowWindows() , LogWidth(0) , LogHeight(0)
87 Пустое тело функции.
```

<a id="sym-536343"></a>

## FLogWindowManager::~FLogWindowManager

Plugins/NetcodeUnitTest/NetcodeUnitTest/Source/NetcodeUnitTest/Public/UI/LogWindowManager.h, строка 93 · prototype

```
FLogWindowManager::~FLogWindowManager()
```

[Разбор связанной реализации](symbols-0536.md#sym-535890)

Комментарий исходника

```
Base destructor
```

<a id="sym-536344"></a>

## FLogWindowManager::Initialize

Plugins/NetcodeUnitTest/NetcodeUnitTest/Source/NetcodeUnitTest/Public/UI/LogWindowManager.h, строка 101 · prototype

```
void FLogWindowManager::Initialize(int InLogWidth,int InLogHeight)
```

[Разбор связанной реализации](symbols-0536.md#sym-535891)

Комментарий исходника

```
Initializes the log window manager

@param InLogWidth	The width that log windows will have
@param InLogHeight	The height that log windows will have
```

<a id="sym-536345"></a>

## FLogWindowManager::CreateLogWindow

Plugins/NetcodeUnitTest/NetcodeUnitTest/Source/NetcodeUnitTest/Public/UI/LogWindowManager.h, строка 111 · prototype

```
TSharedPtr<SLogWindow> FLogWindowManager::CreateLogWindow(FString Title=TEXT (""),ELogType ExpectedFilters=ELogType::None,bool bStatusWindow=false)
```

[Разбор связанной реализации](symbols-0536.md#sym-535892)

Комментарий исходника

```
Creates a new log window, and returns a reference

@param Title				The title to give the long window
@param ExpectedFilters	The type of log output that is expected - used for setting up tabs
@param bStatusWindow		Whether or not the window being created is the status window
@return					A reference to the created log window
```

<a id="sym-536346"></a>

## FLogWindowManager::OnWindowClosed

Plugins/NetcodeUnitTest/NetcodeUnitTest/Source/NetcodeUnitTest/Public/UI/LogWindowManager.h, строка 119 · prototype

```
void FLogWindowManager::OnWindowClosed(const TSharedRef<SWindow> & ClosedWindow)
```

[Разбор связанной реализации](symbols-0536.md#sym-535893)

Комментарий исходника

```
Monitor for closed log windows

@param ClosedWindow	The window that was closed
```

<a id="sym-536347"></a>

## FLogWindowManager::FindFreeGridPos

Plugins/NetcodeUnitTest/NetcodeUnitTest/Source/NetcodeUnitTest/Public/UI/LogWindowManager.h, строка 127 · prototype

```
int FLogWindowManager::FindFreeGridPos()
```

[Разбор связанной реализации](symbols-0536.md#sym-535894)

Комментарий исходника

```
Finds the next free grid position for the log window
NOTE: Instead of searching for the first empty space, tries to create log windows in a row pattern based upon the grid
```

<a id="sym-536348"></a>

## DECLARE_DELEGATE_ThreeParams

Plugins/NetcodeUnitTest/NetcodeUnitTest/Source/NetcodeUnitTest/Public/UI/SLogDialog.h, строка 26 · prototype

```
DECLARE_DELEGATE_ThreeParams(FOnLogDialogResult,const TSharedRef<SWindow> &,EAppReturnType::Type,bool)
```

Явное объявление · строки 26–26

```
Объявляет одноадресный делегат. Аргументы объявления — (FOnLogDialogResult,const TSharedRef<SWindow> &,EAppReturnType::Type,bool). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:66  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void(Param1Type, Param2Type, Param3Type))
```

<a id="sym-536349"></a>

## OpenLogDialog_NonModal

Plugins/NetcodeUnitTest/NetcodeUnitTest/Source/NetcodeUnitTest/Public/UI/SLogDialog.h, строка 39 · prototype

```
TSharedRef<SWindow> OpenLogDialog_NonModal(EAppMsgType::Type InMessageType,const FText & InMessage,const FText & InTitle,FOnLogDialogResult ResultCallback=NULL)
```

[Разбор связанной реализации](symbols-0536.md#sym-535904)

Комментарий исходника

```
Opens a non-modal/non-blocking message box, which returns its result through a delegate/callback,
using a reference to the created window, to identify which dialog has returned a result (in case there are multiple dialog windows)

@param InMessageType		The type of message box to display (e.g. 'ok', or 'yes'/'no' etc.)
@param InMessage			The message to display in the message box
@param InTitle			The title to display for the message box
@param ResultCallback	Optionally, specify a delegate/callback instance, where results should be returned
@return					Returns the dialog window reference, which the calling code should store, to identify which dialog returned
```

<a id="sym-536350"></a>

## OpenLogDialog_NonModal

Plugins/NetcodeUnitTest/NetcodeUnitTest/Source/NetcodeUnitTest/Public/UI/SLogDialog.h, строка 42 · function

```
TSharedRef<SWindow> OpenLogDialog_NonModal(EAppMsgType::Type InMessageType,const FString & InMessage,const FString & InTitle,FOnLogDialogResult ResultCallback=NULL)
```

AST · строки 42–46

```
45 Возвращает OpenLogDialog_NonModal(InMessageType, FText::FromString(InMessage), FText::FromString(InTitle), ResultCallback)
```

<a id="sym-536351"></a>

## DECLARE_DELEGATE

Plugins/NetcodeUnitTest/NetcodeUnitTest/Source/NetcodeUnitTest/Public/UI/SLogWidget.h, строка 28 · prototype

```
DECLARE_DELEGATE(FOnSuspendClicked)
```

Явное объявление · строки 28–28

```
Объявляет одноадресный делегат. Аргументы объявления — (FOnSuspendClicked). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:20  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void())
```

<a id="sym-536352"></a>

## DECLARE_DELEGATE_OneParam

Plugins/NetcodeUnitTest/NetcodeUnitTest/Source/NetcodeUnitTest/Public/UI/SLogWidget.h, строка 35 · prototype

```
DECLARE_DELEGATE_OneParam(FOnDeveloperClicked,bool)
```

Явное объявление · строки 35–35

```
Объявляет одноадресный делегат. Аргументы объявления — (FOnDeveloperClicked,bool). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:48  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-536353"></a>

## FLogLine::FLogLine

Plugins/NetcodeUnitTest/NetcodeUnitTest/Source/NetcodeUnitTest/Public/UI/SLogWidget.h, строка 67 · function

```
FLogLine::FLogLine(ELogType InLogType,TSharedRef<FString> InLogLine,FSlateColor InLogColor)
```

AST · строки 67–73

```
68 Инициализирует — : LogType(InLogType) , LogLine(InLogLine) , LogColor(InLogColor) , LogHighlight()
72 Пустое тело функции.
```

<a id="sym-536354"></a>

## FLogTabInfo::FLogTabInfo

Plugins/NetcodeUnitTest/NetcodeUnitTest/Source/NetcodeUnitTest/Public/UI/SLogWidget.h, строка 138 · function

```
FLogTabInfo::FLogTabInfo(FString InLabel,FString InToolTip,ELogType InFilter=ELogType::All,uint8 InPriority=255,bool bInTabOpen=true)
```

AST · строки 138–159

```
139 Инициализирует — : Label(InLabel) , ToolTip(InToolTip) , Filter(InFilter) , Priority(InPriority) , bTabOpen(bInTabOpen) , TabLogLines() , LogListView() , FindWidgets() , FindBox() , FindErrorLabel() , FindErrorText() , LastFind() , bLastFindWasUp(false) , bHighlightFind(true) , TabWidget()
155 Объявляет — static uint8 TabNameCounter = 0;
158 Записывает в TabIdName значение FName(*FString::Printf(TEXT("Tab%i"), TabNameCounter++))
```

<a id="sym-536355"></a>

## SLogWidget::SLATE_BEGIN_ARGS

Plugins/NetcodeUnitTest/NetcodeUnitTest/Source/NetcodeUnitTest/Public/UI/SLogWidget.h, строка 166 · function

```
SLogWidget::SLATE_BEGIN_ARGS(SLogWidget)
```

AST · строки 166–170

```
167 Инициализирует — : _bStatusWidget(false) , _ExpectedFilters(ELogType::None)
169 Пустое тело функции.
```

<a id="sym-536356"></a>

## SLogWidget::SLATE_ARGUMENT

Plugins/NetcodeUnitTest/NetcodeUnitTest/Source/NetcodeUnitTest/Public/UI/SLogWidget.h, строка 172 · function

```
SLogWidget::SLATE_ARGUMENT(bool,bStatusWidget)
```

Границы Ctags · строки 172–194

```
193 Записывает в bAutoClose значение !FParse::Param(FCommandLine::Get(), TEXT("UnitTestNoAutoClose"))
```

<a id="sym-536357"></a>

## SLogWidget::Construct

Plugins/NetcodeUnitTest/NetcodeUnitTest/Source/NetcodeUnitTest/Public/UI/SLogWidget.h, строка 199 · prototype

```
void SLogWidget::Construct(const FArguments & Args)
```

[Разбор связанной реализации](symbols-0536.md#sym-535911)

Комментарий исходника

```
Widget constructor
```

<a id="sym-536358"></a>

## SLogWidget::InitializeTabLayout

Plugins/NetcodeUnitTest/NetcodeUnitTest/Source/NetcodeUnitTest/Public/UI/SLogWidget.h, строка 208 · prototype

```
TSharedRef<FTabManager::FLayout> SLogWidget::InitializeTabLayout(const FArguments & Args)
```

[Разбор связанной реализации](symbols-0536.md#sym-535923)

Комментарий исходника

```
Initializes the LogTabInfo array and tab formatting, and returns the log tab formatting layout

@param Args	The widget constructions args
@return		The layout to be used for initializing the tab widgets
```

<a id="sym-536359"></a>

## SLogWidget::SpawnLogTab

Plugins/NetcodeUnitTest/NetcodeUnitTest/Source/NetcodeUnitTest/Public/UI/SLogWidget.h, строка 213 · prototype

```
TSharedRef<SDockTab> SLogWidget::SpawnLogTab(const FSpawnTabArgs & InSpawnTabArgs)
```

[Разбор связанной реализации](symbols-0536.md#sym-535924)

Комментарий исходника

```
Spawns an individual tab for the log list view
```

<a id="sym-536360"></a>

## SLogWidget::GetActiveTabInfo

Plugins/NetcodeUnitTest/NetcodeUnitTest/Source/NetcodeUnitTest/Public/UI/SLogWidget.h, строка 220 · prototype

```
TSharedPtr<FLogTabInfo> SLogWidget::GetActiveTabInfo() const
```

[Разбор связанной реализации](symbols-0536.md#sym-535936)

Комментарий исходника

```
Returns a reference to the LogTabs entry, for the currently active tab

@return		The LogTabs entry, for the currently active tab
```

<a id="sym-536361"></a>

## SLogWidget::AddLine

Plugins/NetcodeUnitTest/NetcodeUnitTest/Source/NetcodeUnitTest/Public/UI/SLogWidget.h, строка 231 · prototype

```
void SLogWidget::AddLine(ELogType InLogType,TSharedRef<FString> LogLine,FSlateColor LogColor=FSlateColor::UseForeground (),bool bTakeTabFocus=false)
```

[Разбор связанной реализации](symbols-0536.md#sym-535937)

Комментарий исходника

```
Adds a log line to the log window

@param InLogType			The type of log output this is (for filtering)
@param LogLine			The log line
@param LogColor			The colour to apply to the log line
@param bTakeTabFocus		If this log line isn't displayed on the currently focused tab, switch focus to a tab that does show it
```

<a id="sym-536362"></a>

## SLogWidget::OnSuspendStateChanged

Plugins/NetcodeUnitTest/NetcodeUnitTest/Source/NetcodeUnitTest/Public/UI/SLogWidget.h, строка 240 · prototype

```
void SLogWidget::OnSuspendStateChanged(ESuspendState InSuspendState)
```

[Разбор связанной реализации](symbols-0536.md#sym-535939)

Комментарий исходника

```
Notification from the unit test (through a delegate), that the server suspend state has changed (for the button text)

@param InSuspendState	The new server suspend state
```

<a id="sym-536363"></a>

## SLogWidget::OnKeyDown

Plugins/NetcodeUnitTest/NetcodeUnitTest/Source/NetcodeUnitTest/Public/UI/SLogWidget.h, строка 251 · prototype

```
FReply SLogWidget::OnKeyDown(const FGeometry & MyGeometry,const FKeyEvent & InKeyboardEvent)
```

[Разбор связанной реализации](symbols-0536.md#sym-535940)

Комментарий исходника

```
Called after a key is pressed when this widget has keyboard focus

@param	MyGeometry The Geometry of the widget receiving the event
@param	InKeyboardEvent  Keyboard event
@return  Returns whether the event was handled, along with other possible actions
```

<a id="sym-536364"></a>

## SLogWidget::OnCopy

Plugins/NetcodeUnitTest/NetcodeUnitTest/Source/NetcodeUnitTest/Public/UI/SLogWidget.h, строка 256 · prototype

```
void SLogWidget::OnCopy()
```

[Разбор связанной реализации](symbols-0536.md#sym-535941)

Комментарий исходника

```
Called when the 'Copy' context button is clicked
```

<a id="sym-536365"></a>

## SLogWidget::CanCopy

Plugins/NetcodeUnitTest/NetcodeUnitTest/Source/NetcodeUnitTest/Public/UI/SLogWidget.h, строка 263 · prototype

```
bool SLogWidget::CanCopy() const
```

[Разбор связанной реализации](symbols-0536.md#sym-535943)

Комментарий исходника

```
Used to determine whether 'Copy' is currently a valid action

@return	Whether or not a copy can be performed right now
```

<a id="sym-536366"></a>

## SLogWidget::OnFind

Plugins/NetcodeUnitTest/NetcodeUnitTest/Source/NetcodeUnitTest/Public/UI/SLogWidget.h, строка 268 · prototype

```
void SLogWidget::OnFind()
```

[Разбор связанной реализации](symbols-0536.md#sym-535944)

Комментарий исходника

```
Called when the 'Find' context button is clicked
```

<a id="sym-536367"></a>

## SLogWidget::CanFind

Plugins/NetcodeUnitTest/NetcodeUnitTest/Source/NetcodeUnitTest/Public/UI/SLogWidget.h, строка 275 · prototype

```
bool SLogWidget::CanFind() const
```

[Разбор связанной реализации](symbols-0536.md#sym-535945)

Комментарий исходника

```
Used to determine whether 'Find' is currently a valid action

@return	Whether or not find can be performed right now
```

<a id="sym-536368"></a>

## SLogWidget::ScrollToEnd

Plugins/NetcodeUnitTest/NetcodeUnitTest/Source/NetcodeUnitTest/Public/UI/SLogWidget.h, строка 283 · prototype

```
void SLogWidget::ScrollToEnd(TSharedRef<FLogTabInfo> InTab)
```

[Разбор связанной реализации](symbols-0536.md#sym-535946)

Комментарий исходника

```
Scrolls the specified tab to the last entry

@param InTab		The tab which should scroll to the end
```

<a id="sym-536369"></a>

## SLogWidget::ScrollToText

Plugins/NetcodeUnitTest/NetcodeUnitTest/Source/NetcodeUnitTest/Public/UI/SLogWidget.h, строка 292 · prototype

```
void SLogWidget::ScrollToText(TSharedRef<FLogTabInfo> InTab,FString FindText,bool bSearchUp=false)
```

[Разбор связанной реализации](symbols-0536.md#sym-535947)

Комментарий исходника

```
Scrolls to the specified text, in the specified tab (starting from the currently selected line)

@param InTab			The tab that the search is being performed in
@param FindText		The text to find
@param bSearchUp		Whether or not to search up instead of down
```

<a id="sym-536370"></a>

## SLogWidget::CanAutoScroll

Plugins/NetcodeUnitTest/NetcodeUnitTest/Source/NetcodeUnitTest/Public/UI/SLogWidget.h, строка 301 · prototype

```
bool SLogWidget::CanAutoScroll(TSharedPtr<FLogTabInfo> InTab)
```

[Разбор связанной реализации](symbols-0536.md#sym-535948)

Комментарий исходника

```
Whether or not auto-scrolling is presently possible for the specified tab
NOTE: Does NOT determine whether or not it is presently enabled though

@param InTab		The tab to check
@return			Whether or not auto-scrolling is possible
```

<a id="sym-536371"></a>

## SLogWidget::UpdateFindHighlight

Plugins/NetcodeUnitTest/NetcodeUnitTest/Source/NetcodeUnitTest/Public/UI/SLogWidget.h, строка 310 · prototype

```
void SLogWidget::UpdateFindHighlight(TSharedPtr<FLogTabInfo> InTab,bool bHighlight,FString HighlightText=TEXT (""))
```

[Разбор связанной реализации](symbols-0536.md#sym-535949)

Комментарий исходника

```
Updates the find text highlighting for a tab

@param InTab				The tab to update
@param bHighlight		Whether or not highlighting has been enabled (NOTE: This often differs from the tabs bHighlightFind value)
@param HighlightText		The text to highlight, if any
```

<a id="sym-536372"></a>

## SLogWidget::Tick

Plugins/NetcodeUnitTest/NetcodeUnitTest/Source/NetcodeUnitTest/Public/UI/SLogWidget.h, строка 313 · prototype

```
void SLogWidget::Tick(const FGeometry & AllottedGeometry,const double InCurrentTime,const float InDeltaTime)
```

[Разбор связанной реализации](symbols-0536.md#sym-535950)

<a id="sym-536373"></a>

## DECLARE_MULTICAST_DELEGATE_OneParam

Plugins/NetcodeUnitTest/NetcodeUnitTest/Source/NetcodeUnitTest/Public/UI/SLogWindow.h, строка 22 · prototype

```
DECLARE_MULTICAST_DELEGATE_OneParam(FMultiOnWindowClosed,const TSharedRef<SWindow> &)
```

Явное объявление · строки 22–22

```
Объявляет многоадресный делегат. Аргументы объявления — (FMultiOnWindowClosed,const TSharedRef<SWindow> &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:49  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-536374"></a>

## SLogWindow::SLATE_BEGIN_ARGS

Plugins/NetcodeUnitTest/NetcodeUnitTest/Source/NetcodeUnitTest/Public/UI/SLogWindow.h, строка 28 · function

```
SLogWindow::SLATE_BEGIN_ARGS(SLogWindow)
```

AST · строки 28–32

```
29 Инициализирует — : _bStatusWindow(false) , _ExpectedFilters(ELogType::None)
31 Пустое тело функции.
```

<a id="sym-536375"></a>

## SLogWindow::SLATE_ARGUMENT

Plugins/NetcodeUnitTest/NetcodeUnitTest/Source/NetcodeUnitTest/Public/UI/SLogWindow.h, строка 33 · function

```
SLogWindow::SLATE_ARGUMENT(bool,bStatusWindow)
```

Границы Ctags · строки 33–42

```
41 Пустое тело функции.
```

<a id="sym-536376"></a>

## SLogWindow::Construct

Plugins/NetcodeUnitTest/NetcodeUnitTest/Source/NetcodeUnitTest/Public/UI/SLogWindow.h, строка 45 · prototype

```
void SLogWindow::Construct(const FArguments & InArgs,FString InTitle,float WindowPosX,float WindowPosY,float WindowWidth,float WindowHeight)
```

[Разбор связанной реализации](symbols-0536.md#sym-535951)

<a id="sym-536377"></a>

## SLogWindow::NotifyWindowClosed

Plugins/NetcodeUnitTest/NetcodeUnitTest/Source/NetcodeUnitTest/Public/UI/SLogWindow.h, строка 48 · prototype

```
void SLogWindow::NotifyWindowClosed(const TSharedRef<SWindow> & ClosedWindow)
```

[Разбор связанной реализации](symbols-0536.md#sym-535952)

<a id="sym-536378"></a>

## SLogWindow::NotifyWindowMoved

Plugins/NetcodeUnitTest/NetcodeUnitTest/Source/NetcodeUnitTest/Public/UI/SLogWindow.h, строка 50 · prototype

```
void SLogWindow::NotifyWindowMoved(const TSharedRef<SWindow> & MovedWindow)
```

[Разбор связанной реализации](symbols-0536.md#sym-535953)

<a id="sym-536379"></a>

## SLogWindow::NotifySuspendClicked

Plugins/NetcodeUnitTest/NetcodeUnitTest/Source/NetcodeUnitTest/Public/UI/SLogWindow.h, строка 58 · prototype

```
FReply SLogWindow::NotifySuspendClicked()
```

Комментарий исходника

```
Event notification for the 'SUSPEND/RESUME' button

@return	Returns whether the event was handled or not
```

<a id="sym-536380"></a>

## SMultiSelectTableRow::SMultiSelectTableRow

Plugins/NetcodeUnitTest/NetcodeUnitTest/Source/NetcodeUnitTest/Public/UI/SMultiSelectTableRow.h, строка 22 · function

```
SMultiSelectTableRow::SMultiSelectTableRow()
```

AST · строки 22–25

```
23 Инициализирует — : STableRow<ItemType>()
24 Пустое тело функции.
```

<a id="sym-536381"></a>

## SMultiSelectTableRow::OnDragDetected

Plugins/NetcodeUnitTest/NetcodeUnitTest/Source/NetcodeUnitTest/Public/UI/SMultiSelectTableRow.h, строка 27 · function

```
FReply SMultiSelectTableRow::OnDragDetected(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

AST · строки 27–49

```
29 Объявляет — FReply Reply = STableRow<ItemType>::OnDragDetected(MyGeometry, MouseEvent);
31 Объявляет — auto OwnerWidget = this->OwnerTablePtr.Pin();
34 Если (this->GetSelectionMode() == ESelectionMode::Multi)
36   Объявляет — const ItemType* MyItem = OwnerWidget->Private_ItemFromWidget(this);
39   Если (!MouseEvent.IsShiftDown() || !OwnerWidget->Private_IsItemSelected(*MyItem))
41     Вызывает OwnerWidget->Private_SetItemSelection(*MyItem, true, true)
42     Вызывает OwnerWidget->Private_SignalSelectionChanged(ESelectInfo::OnMouseClick)
45   Записывает в Reply значение FReply::Handled().BeginDragDrop(MakeShareable(new FDragDropOperation()))
48 Возвращает Reply
```

<a id="sym-536382"></a>

## SMultiSelectTableRow::OnDragEnter

Plugins/NetcodeUnitTest/NetcodeUnitTest/Source/NetcodeUnitTest/Public/UI/SMultiSelectTableRow.h, строка 51 · function

```
void SMultiSelectTableRow::OnDragEnter(FGeometry const & MyGeometry,FDragDropEvent const & DragDropEvent)
```

AST · строки 51–65

```
53 Вызывает STableRow<ItemType>::OnDragEnter(MyGeometry, DragDropEvent)
55 Объявляет — auto OwnerWidget = this->OwnerTablePtr.Pin();
58 Если (this->GetSelectionMode() == ESelectionMode::Multi && OwnerWidget->Private_GetNumSelectedItems() > 0)
60   Объявляет — const ItemType* MyItem = OwnerWidget->Private_ItemFromWidget(this);
62   Вызывает OwnerWidget->Private_ClearSelection()
63   Вызывает OwnerWidget->Private_SelectRangeFromCurrentTo(*MyItem)
```

<a id="sym-536383"></a>

## ENUM_CLASS_FLAGS

Plugins/NetcodeUnitTest/NetcodeUnitTest/Source/NetcodeUnitTest/Public/UnitLogging.h, строка 80 · prototype

```
ENUM_CLASS_FLAGS(ELogType)
```

[Одноимённые определения макроса](macros.md#macro-508)

<a id="sym-536384"></a>

## OptionalFlags

Plugins/NetcodeUnitTest/NetcodeUnitTest/Source/NetcodeUnitTest/Public/UnitLogging.h, строка 112 · function

```
ELogType OptionalFlags(ELogType InFlags=ELogType::None)
```

AST · строки 112–115

```
114 Возвращает InFlags
```

<a id="sym-536385"></a>

## FUnitLogInterface::FUnitLogInterface

Plugins/NetcodeUnitTest/NetcodeUnitTest/Source/NetcodeUnitTest/Public/UnitLogging.h, строка 310 · function

```
FUnitLogInterface::FUnitLogInterface()
```

AST · строки 310–313

```
311 Инициализирует — : LogColor(FSlateColor::UseForeground())
312 Пустое тело функции.
```

<a id="sym-536386"></a>

## FUnitLogInterface::~FUnitLogInterface

Plugins/NetcodeUnitTest/NetcodeUnitTest/Source/NetcodeUnitTest/Public/UnitLogging.h, строка 315 · function

```
FUnitLogInterface::~FUnitLogInterface()
```

AST · строки 315–317

```
316 Пустое тело функции.
```

<a id="sym-536387"></a>

## FUnitLogInterface::IsConnectionLogSource

Plugins/NetcodeUnitTest/NetcodeUnitTest/Source/NetcodeUnitTest/Public/UnitLogging.h, строка 326 · function

```
bool FUnitLogInterface::IsConnectionLogSource(UNetConnection * InConnection)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 326–329

```
328 Возвращает false
```

<a id="sym-536388"></a>

## FUnitLogInterface::IsTimerLogSource

Plugins/NetcodeUnitTest/NetcodeUnitTest/Source/NetcodeUnitTest/Public/UnitLogging.h, строка 338 · function

```
bool FUnitLogInterface::IsTimerLogSource(UObject * InTimerDelegateObject)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 338–341

```
340 Возвращает false
```

<a id="sym-536389"></a>

## FUnitLogInterface::NotifyLocalLog

Plugins/NetcodeUnitTest/NetcodeUnitTest/Source/NetcodeUnitTest/Public/UnitLogging.h, строка 357 · function

```
void FUnitLogInterface::NotifyLocalLog(ELogType InLogType,const TCHAR * Data,ELogVerbosity::Type Verbosity,const class FName & Category)
```

AST · строки 357–359

```
358 Пустое тело функции.
```

<a id="sym-536390"></a>

## FUnitLogInterface::NotifyStatusLog

Plugins/NetcodeUnitTest/NetcodeUnitTest/Source/NetcodeUnitTest/Public/UnitLogging.h, строка 367 · function

```
void FUnitLogInterface::NotifyStatusLog(ELogType InLogType,const TCHAR * Data)
```

AST · строки 367–369

```
368 Пустое тело функции.
```

<a id="sym-536391"></a>

## FUnitLogInterface::SetLogColor

Plugins/NetcodeUnitTest/NetcodeUnitTest/Source/NetcodeUnitTest/Public/UnitLogging.h, строка 377 · function

```
void FUnitLogInterface::SetLogColor(FSlateColor InLogColor)
```

Выполняет присваивание LogColor из InLogColor. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 377–380

```
379 Записывает в LogColor значение InLogColor
```

<a id="sym-536392"></a>

## FUnitLogInterface::ClearLogColor

Plugins/NetcodeUnitTest/NetcodeUnitTest/Source/NetcodeUnitTest/Public/UnitLogging.h, строка 385 · function

```
void FUnitLogInterface::ClearLogColor()
```

AST · строки 385–388

```
387 Вызывает SetLogColor(FSlateColor::UseForeground())
```

<a id="sym-536393"></a>

## FUnitLogInterface::GetUnitTest

Plugins/NetcodeUnitTest/NetcodeUnitTest/Source/NetcodeUnitTest/Public/UnitLogging.h, строка 396 · prototype

```
UUnitTest * FUnitLogInterface::GetUnitTest()
```

[Разбор связанной реализации](symbols-0536.md#sym-535954)

Комментарий исходника

```
If the log interface is tied to a unit test, this matches it up to an active unit test

@return	Returns the unit test pointer, or nullptr if this isn't a unit test
```

<a id="sym-536394"></a>

## FUnitLogRedirect::FUnitLogRedirect

Plugins/NetcodeUnitTest/NetcodeUnitTest/Source/NetcodeUnitTest/Public/UnitLogging.h, строка 414 · function

```
FUnitLogRedirect::FUnitLogRedirect()
```

AST · строки 414–418

```
415 Инициализирует — : FUnitLogInterface() , TargetInterface(nullptr)
417 Пустое тело функции.
```

<a id="sym-536395"></a>

## FUnitLogRedirect::SetInterface

Plugins/NetcodeUnitTest/NetcodeUnitTest/Source/NetcodeUnitTest/Public/UnitLogging.h, строка 425 · function

```
void FUnitLogRedirect::SetInterface(FUnitLogInterface * InInterface)
```

Выполняет присваивание TargetInterface из InInterface. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 425–428

```
427 Записывает в TargetInterface значение InInterface
```

<a id="sym-536396"></a>

## FUnitLogRedirect::NotifyLocalLog

Plugins/NetcodeUnitTest/NetcodeUnitTest/Source/NetcodeUnitTest/Public/UnitLogging.h, строка 439 · function

```
void FUnitLogRedirect::NotifyLocalLog(ELogType InLogType,const TCHAR * Data,ELogVerbosity::Type Verbosity,const class FName & Category)
```

AST · строки 439–446

```
442 Если (TargetInterface != nullptr)
444   Вызывает TargetInterface->NotifyLocalLog(InLogType, Data, Verbosity, Category)
```

<a id="sym-536397"></a>

## FUnitLogRedirect::NotifyStatusLog

Plugins/NetcodeUnitTest/NetcodeUnitTest/Source/NetcodeUnitTest/Public/UnitLogging.h, строка 448 · function

```
void FUnitLogRedirect::NotifyStatusLog(ELogType InLogType,const TCHAR * Data)
```

AST · строки 448–454

```
450 Если (TargetInterface != nullptr)
452   Вызывает TargetInterface->NotifyStatusLog(InLogType, Data)
```

<a id="sym-536398"></a>

## FUnitLogRedirect::GetUnitTest

Plugins/NetcodeUnitTest/NetcodeUnitTest/Source/NetcodeUnitTest/Public/UnitLogging.h, строка 456 · function

```
UUnitTest * FUnitLogRedirect::GetUnitTest()
```

AST · строки 456–459

```
458 Возвращает (TargetInterface != nullptr ? TargetInterface->GetUnitTest() : nullptr)
```

<a id="sym-536399"></a>

## FUnitLogRedirect::SetLogColor

Plugins/NetcodeUnitTest/NetcodeUnitTest/Source/NetcodeUnitTest/Public/UnitLogging.h, строка 461 · function

```
void FUnitLogRedirect::SetLogColor(FSlateColor InLogColor)
```

AST · строки 461–467

```
463 Если (TargetInterface != nullptr)
465   Вызывает TargetInterface->SetLogColor(InLogColor)
```

<a id="sym-536400"></a>

## FUnitTestEnvironment::FUnitTestEnvironment

Plugins/NetcodeUnitTest/NetcodeUnitTest/Source/NetcodeUnitTest/Public/UnitTestEnvironment.h, строка 34 · function

```
FUnitTestEnvironment::FUnitTestEnvironment()
```

AST · строки 34–37

```
35 Инициализирует — : UnitTest(nullptr)
36 Пустое тело функции.
```

<a id="sym-536401"></a>

## FUnitTestEnvironment::Register

Plugins/NetcodeUnitTest/NetcodeUnitTest/Source/NetcodeUnitTest/Public/UnitTestEnvironment.h, строка 43 · function

```
void FUnitTestEnvironment::Register()
```

AST · строки 43–47

```
46 Вызывает AddUnitTestEnvironment(TEXT("NullUnitEnv"), new FUnitTestEnvironment())
```

<a id="sym-536402"></a>

## FUnitTestEnvironment::AddUnitTestEnvironment

Plugins/NetcodeUnitTest/NetcodeUnitTest/Source/NetcodeUnitTest/Public/UnitTestEnvironment.h, строка 55 · prototype

```
void FUnitTestEnvironment::AddUnitTestEnvironment(FString Game,FUnitTestEnvironment * Env)
```

[Разбор связанной реализации](symbols-0536.md#sym-535992)

Комментарий исходника

```
Adds a new environment to the unit test environment list

@param Game	The game the unit test environment is for
@param Env	The environment being added
```

<a id="sym-536403"></a>

## FUnitTestEnvironment::~FUnitTestEnvironment

Plugins/NetcodeUnitTest/NetcodeUnitTest/Source/NetcodeUnitTest/Public/UnitTestEnvironment.h, строка 57 · function

```
FUnitTestEnvironment::~FUnitTestEnvironment()
```

AST · строки 57–59

```
58 Пустое тело функции.
```

<a id="sym-536404"></a>

## FUnitTestEnvironment::Unregister

Plugins/NetcodeUnitTest/NetcodeUnitTest/Source/NetcodeUnitTest/Public/UnitTestEnvironment.h, строка 65 · function

```
void FUnitTestEnvironment::Unregister()
```

AST · строки 65–80

```
67 Объявляет — TArray<FUnitTestEnvironment*> EnvList;
69 Вызывает UnitTestEnvironments.GenerateValueArray(EnvList)
71 Перебор — for (auto CurEntry : EnvList)
73   Если (CurEntry != NULL)
75     Операция — delete CurEntry
79 Вызывает UnitTestEnvironments.Empty()
```

<a id="sym-536405"></a>

## FUnitTestEnvironment::GetDefaultUnitTestTimeout

Plugins/NetcodeUnitTest/NetcodeUnitTest/Source/NetcodeUnitTest/Public/UnitTestEnvironment.h, строка 88 · function

```
uint32 FUnitTestEnvironment::GetDefaultUnitTestTimeout()
```

AST · строки 88–91

```
90 Возвращает 60
```

<a id="sym-536406"></a>

## FUnitTestEnvironment::GetDefaultMap

Plugins/NetcodeUnitTest/NetcodeUnitTest/Source/NetcodeUnitTest/Public/UnitTestEnvironment.h, строка 99 · prototype

```
FString FUnitTestEnvironment::GetDefaultMap(EUnitTestFlags UnitTestFlags)
```

[Разбор связанной реализации](symbols-0536.md#sym-535993)

Комментарий исходника

```
Returns the default map name, that should be used with unit tests, for the current game

@param UnitTestFlags		The flags for the current unit test - affects chosen map in some games
@return					Returns the default map name
```

<a id="sym-536407"></a>

## FUnitTestEnvironment::GetDefaultServerParameters

Plugins/NetcodeUnitTest/NetcodeUnitTest/Source/NetcodeUnitTest/Public/UnitTestEnvironment.h, строка 108 · prototype

```
FString FUnitTestEnvironment::GetDefaultServerParameters(FString InLogCmds=TEXT (""),FString InExecCmds=TEXT (""))
```

[Разбор связанной реализации](symbols-0536.md#sym-535994)

Комментарий исходника

```
Returns the default parameters for launched servers

@param InLogCmds		Used to pass in -LogCmds= entries, which need special parsing (don't specify the -LogCmds= part)
@param InExecCmds	Used to pass in -ExecCmds= entries, which need special parsing (don't specify the -ExecCmds= part)
@return				Returns the default parameters
```

<a id="sym-536408"></a>

## FUnitTestEnvironment::SetupDefaultServerParameters

Plugins/NetcodeUnitTest/NetcodeUnitTest/Source/NetcodeUnitTest/Public/UnitTestEnvironment.h, строка 117 · function

```
void FUnitTestEnvironment::SetupDefaultServerParameters(FString & OutCommandline,FString & OutLogCmds,FString & OutExecCmds)
```

AST · строки 117–119

```
118 Пустое тело функции.
```

<a id="sym-536409"></a>

## FUnitTestEnvironment::GetDefaultClientParameters

Plugins/NetcodeUnitTest/NetcodeUnitTest/Source/NetcodeUnitTest/Public/UnitTestEnvironment.h, строка 126 · prototype

```
FString FUnitTestEnvironment::GetDefaultClientParameters()
```

[Разбор связанной реализации](symbols-0536.md#sym-535996)

Комментарий исходника

```
Returns the default parameters for launched clients

@return	Returns the default parameters
```

<a id="sym-536410"></a>

## FUnitTestEnvironment::SetupDefaultClientParameters

Plugins/NetcodeUnitTest/NetcodeUnitTest/Source/NetcodeUnitTest/Public/UnitTestEnvironment.h, строка 133 · function

```
void FUnitTestEnvironment::SetupDefaultClientParameters(FString & OutCommandline)
```

AST · строки 133–135

```
134 Пустое тело функции.
```

<a id="sym-536411"></a>

## FUnitTestEnvironment::GetDefaultClientConnectURL

Plugins/NetcodeUnitTest/NetcodeUnitTest/Source/NetcodeUnitTest/Public/UnitTestEnvironment.h, строка 142 · prototype

```
FString FUnitTestEnvironment::GetDefaultClientConnectURL()
```

[Разбор связанной реализации](symbols-0536.md#sym-535997)

Комментарий исходника

```
Returns the default URL that minimal clients should use, when connecting to a server, for the current game

@return	Returns the default URL
```

<a id="sym-536412"></a>

## FUnitTestEnvironment::GetServerProgressLogs

Plugins/NetcodeUnitTest/NetcodeUnitTest/Source/NetcodeUnitTest/Public/UnitTestEnvironment.h, строка 151 · prototype

```
void FUnitTestEnvironment::GetServerProgressLogs(const TArray<FString> * & OutStartProgressLogs,const TArray<FString> * & OutReadyLogs,const TArray<FString> * & OutTimeoutResetLogs)
```

[Разбор связанной реализации](symbols-0536.md#sym-535998)

Комментарий исходника

```
Returns server log messages, for the current game, that indicate progress in starting up

@param OutStartProgressLogs	Outputs partial server log messages that indicate progress starting up
@param OutReadyLogs			Outputs partial server log messages that indicate startup is complete
@param OutTimeoutResetLogs	Outputs partial server log messages that indicate resetting unit-test/connection timeout is required
```

<a id="sym-536413"></a>

## FUnitTestEnvironment::InitializeServerProgressLogs

Plugins/NetcodeUnitTest/NetcodeUnitTest/Source/NetcodeUnitTest/Public/UnitTestEnvironment.h, строка 161 · function

```
void FUnitTestEnvironment::InitializeServerProgressLogs(TArray<FString> & StartProgressLogs,TArray<FString> & ReadyLogs,TArray<FString> & TimeoutResetLogs)
```

AST · строки 161–164

```
163 Пустое тело функции.
```

<a id="sym-536414"></a>

## FUnitTestEnvironment::GetClientProgressLogs

Plugins/NetcodeUnitTest/NetcodeUnitTest/Source/NetcodeUnitTest/Public/UnitTestEnvironment.h, строка 172 · prototype

```
void FUnitTestEnvironment::GetClientProgressLogs(const TArray<FString> * & OutTimeoutResetLogs)
```

[Разбор связанной реализации](symbols-0536.md#sym-535999)

Комментарий исходника

```
Returns client log messages, for the current game, that indicate progress logs for resetting unit test timeout

@param OutTimeoutResetLogs	Outputs partial client log messages that indicate resetting unit-test/connection timeout is required
```

<a id="sym-536415"></a>

## FUnitTestEnvironment::InitializeClientProgressLogs

Plugins/NetcodeUnitTest/NetcodeUnitTest/Source/NetcodeUnitTest/Public/UnitTestEnvironment.h, строка 179 · function

```
void FUnitTestEnvironment::InitializeClientProgressLogs(TArray<FString> & TimeoutResetLogs)
```

AST · строки 179–181

```
180 Пустое тело функции.
```

<a id="sym-536416"></a>

## FUnitTestEnvironment::GetProgressBlockingProcesses

Plugins/NetcodeUnitTest/NetcodeUnitTest/Source/NetcodeUnitTest/Public/UnitTestEnvironment.h, строка 190 · prototype

```
void FUnitTestEnvironment::GetProgressBlockingProcesses(const TArray<FString> * & OutBlockingProcesses)
```

[Разбор связанной реализации](symbols-0536.md#sym-536000)

Комментарий исходника

```
Returns child process names, that indicate progress blockers in starting up (e.g. shader compiler)
All child processes, including server/client child processes (and their children) are checked.

@param OutBlockingProcesses	Outputs process names, for processes which indicate a blocking task, which is blocking progression
```

<a id="sym-536417"></a>

## FUnitTestEnvironment::InitializeProgressBlockingProcesses

Plugins/NetcodeUnitTest/NetcodeUnitTest/Source/NetcodeUnitTest/Public/UnitTestEnvironment.h, строка 197 · function

```
void FUnitTestEnvironment::InitializeProgressBlockingProcesses(TArray<FString> & BlockingProcesses)
```

AST · строки 197–199

```
198 Пустое тело функции.
```

<a id="sym-536418"></a>

## FUnitTestEnvironment::HandleClientPlayer

Plugins/NetcodeUnitTest/NetcodeUnitTest/Source/NetcodeUnitTest/Public/UnitTestEnvironment.h, строка 208 · function

```
void FUnitTestEnvironment::HandleClientPlayer(EUnitTestFlags UnitTestFlags,APlayerController * PC)
```

AST · строки 208–210

```
209 Пустое тело функции.
```

<a id="sym-536419"></a>

## FUnitTestEnvironment::InitializeUnitTasks

Plugins/NetcodeUnitTest/NetcodeUnitTest/Source/NetcodeUnitTest/Public/UnitTestEnvironment.h, строка 216 · function

```
void FUnitTestEnvironment::InitializeUnitTasks()
```

AST · строки 216–218

```
217 Пустое тело функции.
```

<a id="sym-536420"></a>

## UE::Jni::Download::FDownloadManager::OnStart

Plugins/Online/Android/AndroidFetchBackgroundDownload/Source/AndroidFetchBackgroundDownload/Private/AndroidDownloadManager.cpp, строка 52 · function

```
void JNICALL UE::Jni::Download::FDownloadManager::OnStart(JNIEnv * env,Java::Lang::TClass<FDownloadManager> * clazz,Java::Lang::FString * DestinationLocation,Java::Lang::FString * DebugString,jlong StartTimeUTC)
```

AST · строки 52–61

```
54 Вызывает AsyncTask(ENamedThreads::GameThread, [DestinationLocation = Env.Marshal(DestinationLocation), DebugString = Env.Marshal(DebugString), StartTimeUTC] { if (TSharedPtr<Online::Download::Android::FDownloadManager> Manager = StaticCastSharedPtr<Online::Download::Android::FDownloadManager>(FBackgroundHttpModule::Get().GetBackgroundHttpManager())) { Manager->OnStart(DestinationLocation, DebugString, StartTimeUTC); } })
```

<a id="sym-536421"></a>

## UE::Jni::Download::FDownloadManager::OnStart::__anonca2257ad0102

Plugins/Online/Android/AndroidFetchBackgroundDownload/Source/AndroidFetchBackgroundDownload/Private/AndroidDownloadManager.cpp, строка 55 · function

```
UE::Jni::Download::FDownloadManager::OnStart::__anonca2257ad0102
```

Лямбда AST · строки 55–60

```
54 Захват лямбды — [DestinationLocation = Env.Marshal(DestinationLocation), DebugString = Env.Marshal(DebugString), StartTimeUTC]
56 Если (TSharedPtr<Online::Download::Android::FDownloadManager> Manager = StaticCastSharedPtr<Online::Download::Android::FDownloadManager>(FBackgroundHttpModule::Get().GetBackgroundHttpManager()))
58   Вызывает Manager->OnStart(DestinationLocation, DebugString, StartTimeUTC)
```

<a id="sym-536422"></a>

## UE::Jni::Download::FDownloadManager::OnProgress

Plugins/Online/Android/AndroidFetchBackgroundDownload/Source/AndroidFetchBackgroundDownload/Private/AndroidDownloadManager.cpp, строка 63 · function

```
void JNICALL UE::Jni::Download::FDownloadManager::OnProgress(JNIEnv * env,Java::Lang::TClass<FDownloadManager> * clazz,Java::Lang::FString * DestinationLocation,jlong TotalBytesWritten,jlong BytesWrittenSinceLastCall)
```

AST · строки 63–72

```
65 Вызывает AsyncTask(ENamedThreads::GameThread, [DestinationLocation = Env.Marshal(DestinationLocation), TotalBytesWritten, BytesWrittenSinceLastCall] { if (TSharedPtr<Online::Download::Android::FDownloadManager> Manager = StaticCastSharedPtr<Online::Download::Android::FDownloadManager>(FBackgroundHttpModule::Get().GetBackgroundHttpManager())) { Manager->OnProgress(DestinationLocation, TotalBytesWritten, BytesWrittenSinceLastCall); } })
```

<a id="sym-536423"></a>

## UE::Jni::Download::FDownloadManager::OnProgress::__anonca2257ad0202

Plugins/Online/Android/AndroidFetchBackgroundDownload/Source/AndroidFetchBackgroundDownload/Private/AndroidDownloadManager.cpp, строка 66 · function

```
UE::Jni::Download::FDownloadManager::OnProgress::__anonca2257ad0202
```

Лямбда AST · строки 66–71

```
65 Захват лямбды — [DestinationLocation = Env.Marshal(DestinationLocation), TotalBytesWritten, BytesWrittenSinceLastCall]
67 Если (TSharedPtr<Online::Download::Android::FDownloadManager> Manager = StaticCastSharedPtr<Online::Download::Android::FDownloadManager>(FBackgroundHttpModule::Get().GetBackgroundHttpManager()))
69   Вызывает Manager->OnProgress(DestinationLocation, TotalBytesWritten, BytesWrittenSinceLastCall)
```

<a id="sym-536424"></a>

## UE::Jni::Download::FDownloadManager::OnComplete

Plugins/Online/Android/AndroidFetchBackgroundDownload/Source/AndroidFetchBackgroundDownload/Private/AndroidDownloadManager.cpp, строка 74 · function

```
void JNICALL UE::Jni::Download::FDownloadManager::OnComplete(JNIEnv * env,Java::Lang::TClass<FDownloadManager> * clazz,Java::Lang::FString * DestinationLocation,jboolean bDidSucceed,jlong TotalBytesDownloaded,jlong DownloadDuration,jlong DownloadStartTimeUTC,jlong DownloadEndTimeUTC)
```

AST · строки 74–83

```
76 Вызывает AsyncTask(ENamedThreads::GameThread, [DestinationLocation = Env.Marshal(DestinationLocation), bDidSucceed, TotalBytesDownloaded, DownloadDuration, DownloadStartTimeUTC, DownloadEndTimeUTC] { if (TSharedPtr<Online::Download::Android::FDownloadManager> Manager = StaticCastSharedPtr<Online::Download::Android::FDownloadManager>(FBackgroundHttpModule::Get().GetBackgroundHttpManager())) { Manager->OnComplete(DestinationLocation, bDidSucceed, TotalBytesDownloaded, DownloadDuration, DownloadStartTimeUTC, DownloadEndTimeUTC); } })
```

<a id="sym-536425"></a>

## UE::Jni::Download::FDownloadManager::OnComplete::__anonca2257ad0302

Plugins/Online/Android/AndroidFetchBackgroundDownload/Source/AndroidFetchBackgroundDownload/Private/AndroidDownloadManager.cpp, строка 77 · function

```
UE::Jni::Download::FDownloadManager::OnComplete::__anonca2257ad0302
```

Лямбда AST · строки 77–82

```
76 Захват лямбды — [DestinationLocation = Env.Marshal(DestinationLocation), bDidSucceed, TotalBytesDownloaded, DownloadDuration, DownloadStartTimeUTC, DownloadEndTimeUTC]
78 Если (TSharedPtr<Online::Download::Android::FDownloadManager> Manager = StaticCastSharedPtr<Online::Download::Android::FDownloadManager>(FBackgroundHttpModule::Get().GetBackgroundHttpManager()))
80   Вызывает Manager->OnComplete(DestinationLocation, bDidSucceed, TotalBytesDownloaded, DownloadDuration, DownloadStartTimeUTC, DownloadEndTimeUTC)
```

<a id="sym-536426"></a>

## AndroidThunkCpp_SetSharedPreferenceString

Plugins/Online/Android/AndroidFetchBackgroundDownload/Source/AndroidFetchBackgroundDownload/Private/AndroidDownloadManager.cpp, строка 106 · prototype

```
void AndroidThunkCpp_SetSharedPreferenceString(const FString & Group,const FString & Key,const FString & Value)
```

Реализация для этой записи пока не установлена.

<a id="sym-536427"></a>

## UE::Online::Download::Android::FDownloadManager::FRequest::ProcessRequest

Plugins/Online/Android/AndroidFetchBackgroundDownload/Source/AndroidFetchBackgroundDownload/Private/AndroidDownloadManager.cpp, строка 111 · function

```
bool UE::Online::Download::Android::FDownloadManager::FRequest::ProcessRequest()
```

Границы Ctags · строки 111–120

```
113 Если (!ensureAlwaysMsgf(IsInGameThread(), TEXT("Should only ever call ProcessRequest from GameThread! Cannot Process!")))
115   Возвращает false
118 Вызывает StaticCastSharedPtr<FDownloadManager>(FBackgroundHttpModule::Get().GetBackgroundHttpManager())->EnqueueRequest(*this)
119 Возвращает true
```

<a id="sym-536428"></a>

## UE::Online::Download::Android::FDownloadManager::FRequest::CancelRequest

Plugins/Online/Android/AndroidFetchBackgroundDownload/Source/AndroidFetchBackgroundDownload/Private/AndroidDownloadManager.cpp, строка 122 · function

```
void UE::Online::Download::Android::FDownloadManager::FRequest::CancelRequest()
```

Границы Ctags · строки 122–133

```
124 Если (!ensureAlwaysMsgf(IsInGameThread(), TEXT("Should only ever call CancelRequest from GameThread! Cannot Cancel!")))
126   Завершает вызов без значения
129 Если (TSharedPtr<FDownloadManager> Manager = Parent.Pin())
131   Вызывает Manager->CancelRequest(*this)
```

<a id="sym-536429"></a>

## UE::Online::Download::Android::FDownloadManager::FRequest::PauseRequest

Plugins/Online/Android/AndroidFetchBackgroundDownload/Source/AndroidFetchBackgroundDownload/Private/AndroidDownloadManager.cpp, строка 135 · function

```
void UE::Online::Download::Android::FDownloadManager::FRequest::PauseRequest()
```

Границы Ctags · строки 135–150

```
137 Если (!ensureAlwaysMsgf(IsInGameThread(), TEXT("Should only ever call PauseRequest from GameThread! Cannot Pause!")))
139   Завершает вызов без значения
142 Вызывает UE_LOGF(LogBackgroundHttpManager, Verbose, "PauseRequest called on %ls", *GetRequestID())
144 Записывает в bIsPaused значение true
146 Если (Parent.IsValid())
148   Вызывает Jni::Download::FDownloadManager::Pause(Jni::Class<Jni::Download::FDownloadManager>, *Jni::Env.Marshal(DestinationLocation))
```

<a id="sym-536430"></a>

## UE::Online::Download::Android::FDownloadManager::FRequest::ResumeRequest

Plugins/Online/Android/AndroidFetchBackgroundDownload/Source/AndroidFetchBackgroundDownload/Private/AndroidDownloadManager.cpp, строка 152 · function

```
void UE::Online::Download::Android::FDownloadManager::FRequest::ResumeRequest()
```

Границы Ctags · строки 152–167

```
154 Если (!ensureAlwaysMsgf(IsInGameThread(), TEXT("Should only ever call ResumeRequest from GameThread! Cannot Resume!")))
156   Завершает вызов без значения
159 Вызывает UE_LOGF(LogBackgroundHttpManager, Verbose, "ResumeRequest called on %ls", *GetRequestID())
161 Записывает в bIsPaused значение false
163 Если (Parent.IsValid())
165   Вызывает Jni::Download::FDownloadManager::Resume(Jni::Class<Jni::Download::FDownloadManager>, *Jni::Env.Marshal(DestinationLocation))
```

<a id="sym-536431"></a>

## UE::Online::Download::Android::FDownloadManager::FRequest::GetDebugText

Plugins/Online/Android/AndroidFetchBackgroundDownload/Source/AndroidFetchBackgroundDownload/Private/AndroidDownloadManager.cpp, строка 170 · function

```
void UE::Online::Download::Android::FDownloadManager::FRequest::GetDebugText(TArray<FString> & Output)
```

Границы Ctags · строки 170–199

```
172 Объявляет — const FString CurrentURL = URLList.Num() > 0 ? URLList[0] : TEXT("no url");
174 Объявляет — const double DownloadedSizeMB = (double)DownloadedBytes / (1024.0 * 1024.0);
175 Объявляет — const FString DownloadedString = FString::Printf(TEXT(" %.2fMB"), DownloadedSizeMB);
177 Объявляет — const double ExpectedSizeMB = (double)GetExpectedResultSize() / (1024.0 * 1024.0);
178 Объявляет — const FString ExpectedString = (ExpectedSizeMB > 0.0) ? FString::Printf(TEXT("/%.2fMB"), ExpectedSizeMB) : TEXT("");
180 Объявляет — FString DetailSpeed;
181 Если (DownloadStartTime > 0.0 && DownloadedBytes > 0)
183   Объявляет — const double Elapsed = FPlatformTime::Seconds() - DownloadStartTime;
184   Если (Elapsed > 0.0)
186     Объявляет — const double MBps = DownloadedSizeMB / Elapsed;
187     Записывает в DetailSpeed значение FString::Printf(TEXT(" %.2fMB/s"), MBps)
191 Вызывает Output.Add(FString::Printf(TEXT("%s\n%s p%d%s%s%s %s"), *CurrentURL, bIsPaused ? TEXT("P") : TEXT("R"), GetPriorityAsAndroidPriority(), *DownloadedString, *ExpectedString, *DetailSpeed, *DebugString))
```

<a id="sym-536432"></a>

## UE::Online::Download::Android::FDownloadManager::FRequest::GetPriorityAsAndroidPriority

Plugins/Online/Android/AndroidFetchBackgroundDownload/Source/AndroidFetchBackgroundDownload/Private/AndroidDownloadManager.cpp, строка 202 · function

```
int UE::Online::Download::Android::FDownloadManager::FRequest::GetPriorityAsAndroidPriority() const
```

Границы Ctags · строки 202–216

```
204 Выбор ветви — switch (RequestPriority)
206   Ветка EBackgroundHTTPPriority::High
207     Возвращает 1
208   Ветка EBackgroundHTTPPriority::Low
209     Возвращает -1
210   Ветка EBackgroundHTTPPriority::Normal
211     Возвращает 0
212   Ветка default
213     Вызывает ensureAlwaysMsgf(false, TEXT("Missing EBackgroundHTTPPriority in GetPriorityAsAndroidPriority!"))
214     Возвращает 0
```

<a id="sym-536433"></a>

## UE::Online::Download::Android::FDownloadManager::FDownloadManager

Plugins/Online/Android/AndroidFetchBackgroundDownload/Source/AndroidFetchBackgroundDownload/Private/AndroidDownloadManager.cpp, строка 218 · function

```
UE::Online::Download::Android::FDownloadManager::FDownloadManager()
```

AST · строки 218–224

```
219 Инициализирует — : MaxActiveDownloads{4} , FileHashHelper{MakeShared<FBackgroundHttpFileHashHelper, ESPMode::ThreadSafe>()}
222 Вызывает Jni::Env.Initialize<Jni::Download::DataStructs::FDownloadDescription>()
223 Вызывает Jni::Env.Initialize<Jni::Download::FDownloadManager>()
```

<a id="sym-536434"></a>

## UE::Online::Download::Android::FDownloadManager::Initialize

Plugins/Online/Android/AndroidFetchBackgroundDownload/Source/AndroidFetchBackgroundDownload/Private/AndroidDownloadManager.cpp, строка 226 · function

```
void UE::Online::Download::Android::FDownloadManager::Initialize(bool bClearPreExistingRequestsAtStartup)
```

AST · строки 226–295

```
228 Вызывает AndroidThunkCpp_SetSharedPreferenceString(TEXT("BackgroundPreferences"), TEXT("TempDownloadRootPath"), FBackgroundHttpFileHashHelper().GetTemporaryRootPath())
230 Вызывает ensureAlwaysMsgf(GConfig->GetInt(TEXT("BackgroundHttp"), TEXT("MaxActiveDownloads"), MaxActiveDownloads, GEngineIni), TEXT("No value found for MaxActiveDownloads! Defaulting to 4!"))
232 Вызывает AndroidBackgroundHTTPManagerDefaultLocalizedText.InitFromIniSettings("AndroidFetchBackgroundDownload")
235 Объявляет — using namespace Jni;
237 Объявляет — FScopedJavaObject<Java::Util::FHashMap*> Params = Java::Util::FHashMap::New(Class<Java::Util::FHashMap>);
240 Вызывает Java::Util::FHashMap::put(*Params, *Env.Marshal(FAndroidNativeDownloadWorkerParameterKeys::DOWNLOAD_MAX_CONCURRENT_REQUESTS_KEY), *Java::Lang::FInteger::New(Class<Java::Lang::FInteger>, MaxActiveDownloads))
243 Вызывает Java::Util::FHashMap::put(*Params, *Env.Marshal(FAndroidNativeDownloadWorkerParameterKeys::NOTIFICATION_CONTENT_TITLE_KEY), *Env.Marshal(AndroidBackgroundHTTPManagerDefaultLocalizedText.DefaultNotificationText_Title.GetText().ToString()))
244 Вызывает Java::Util::FHashMap::put(*Params, *Env.Marshal(FAndroidNativeDownloadWorkerParameterKeys::NOTIFICATION_CONTENT_COMPLETE_TEXT_KEY), *Env.Marshal(AndroidBackgroundHTTPManagerDefaultLocalizedText.DefaultNotificationText_Complete.GetText().ToString()))
245 Вызывает Java::Util::FHashMap::put(*Params, *Env.Marshal(FAndroidNativeDownloadWorkerParameterKeys::NOTIFICATION_CONTENT_CANCEL_DOWNLOAD_TEXT_KEY), *Env.Marshal(AndroidBackgroundHTTPManagerDefaultLocalizedText.DefaultNotificationText_Cancel.GetText().ToString()))
246 Вызывает Java::Util::FHashMap::put(*Params, *Env.Marshal(FAndroidNativeDownloadWorkerParameterKeys::NOTIFICATION_CONTENT_NO_INTERNET_TEXT_KEY), *Env.Marshal(AndroidBackgroundHTTPManagerDefaultLocalizedText.DefaultNotificationText_NoInternet.GetText().ToString()))
247 Вызывает Java::Util::FHashMap::put(*Params, *Env.Marshal(FAndroidNativeDownloadWorkerParameterKeys::NOTIFICATION_CONTENT_AIRPLANE_MODE_TEXT_KEY), *Env.Marshal(AndroidBackgroundHTTPManagerDefaultLocalizedText.DefaultNotificationText_AirplaneMode.GetText().ToString()))
248 Вызывает Java::Util::FHashMap::put(*Params, *Env.Marshal(FAndroidNativeDownloadWorkerParameterKeys::NOTIFICATION_CONTENT_DATA_SAVER_ENABLED_TEXT_KEY), *Env.Marshal(AndroidBackgroundHTTPManagerDefaultLocalizedText.DefaultNotificationText_DataSaverEnabled.GetText().ToString()))
249 Вызывает Java::Util::FHashMap::put(*Params, *Env.Marshal(FAndroidNativeDownloadWorkerParameterKeys::NOTIFICATION_CONTENT_WAITING_FOR_CELLULAR_TEXT_KEY), *Env.Marshal(AndroidBackgroundHTTPManagerDefaultLocalizedText.DefaultNotificationText_WaitingForCellular.GetText().ToString()))
250 Вызывает Java::Util::FHashMap::put(*Params, *Env.Marshal(FAndroidNativeDownloadWorkerParameterKeys::NOTIFICATION_CONTENT_APPROVE_TEXT_KEY), *Env.Marshal(AndroidBackgroundHTTPManagerDefaultLocalizedText.DefaultNotificationText_Approve.GetText().ToString()))
253 Объявляет — FFormatNamedArguments Arguments;
254 Вызывает Arguments.Emplace(TEXT("DownloadPercent"), FText::FromString(TEXT("%3d%%")))
255 Объявляет — FText UpdatedContentText = FText::Format(AndroidBackgroundHTTPManagerDefaultLocalizedText.DefaultNotificationText_Content.GetText(), Arguments);
256 Вызывает Java::Util::FHashMap::put(*Params, *Env.Marshal(FAndroidNativeDownloadWorkerParameterKeys::NOTIFICATION_CONTENT_TEXT_KEY), *Env.Marshal(UpdatedContentText.ToString()))
258 Вызывает Jni::Download::FDownloadManager::Initialize(Class<Jni::Download::FDownloadManager>, *Params, bClearPreExistingRequestsAtStartup)
261 Вызывает FileHashHelper->LoadData()
263 Если (bClearPreExistingRequestsAtStartup)
265   Объявляет — TArray<FString> FilesToDelete;
268   Объявляет — IPlatformFile& PlatformFile = FPlatformFileManager::Get().GetPlatformFile();
269   Вызывает PlatformFile.FindFiles(FilesToDelete, *FBackgroundHttpFileHashHelper::GetTemporaryDownloadPath(), nullptr)
271   Перебор — for (const FString& File : FilesToDelete)
273     Вызывает UE_LOGF(LogBackgroundHttpManager, Log, "Deleting File:%ls", *File)
274     Объявляет — const bool bDidDelete = PlatformFile.DeleteFile(*File);
276     Если (!bDidDelete)
278       Вызывает UE_LOGF(LogBackgroundHttpManager, Warning, "Failure to Delete Temp File:%ls", *File)
283 Вызывает DeleteStaleTempFiles()
287 Если (IAndroidPlatformFile::GetPlatformPhysical().CreateDirectory(*FBackgroundHttpFileHashHelper::GetTemporaryRootPath()))
289   Объявляет — const FString BuildDownloadPath = FPaths::Combine(FBackgroundHttpFileHashHelper::GetTemporaryRootPath(), BuildSettings::GetBranchName());
290   Если (!IAndroidPlatformFile::GetPlatformPhysical().CreateDirectory(*BuildDownloadPath))
292     Вызывает UE_LOGF(LogBackgroundHttpManager, Display, "Failed to create build temp download path: %ls", *BuildDownloadPath)
```

<a id="sym-536435"></a>

## UE::Online::Download::Android::FDownloadManager::Shutdown

Plugins/Online/Android/AndroidFetchBackgroundDownload/Source/AndroidFetchBackgroundDownload/Private/AndroidDownloadManager.cpp, строка 297 · function

```
void UE::Online::Download::Android::FDownloadManager::Shutdown()
```

AST · строки 297–302

```
299 Вызывает ensureAlwaysMsgf(IsInGameThread(), TEXT("Called from un-expected thread! Potential error in an implementation of background downloads!"))
301 Вызывает Requests.Empty()
```

<a id="sym-536436"></a>

## UE::Online::Download::Android::FDownloadManager::AddRequest

Plugins/Online/Android/AndroidFetchBackgroundDownload/Source/AndroidFetchBackgroundDownload/Private/AndroidDownloadManager.cpp, строка 304 · function

```
void UE::Online::Download::Android::FDownloadManager::AddRequest(const FBackgroundHttpRequestPtr Request)
```

AST · строки 304–309

```
306 Вызывает ensureAlwaysMsgf(IsInGameThread(), TEXT("Called from un-expected thread! Potential error in an implementation of background downloads!"))
308 Вызывает EnqueueRequest(static_cast<FRequest&>(*Request))
```

<a id="sym-536437"></a>

## UE::Online::Download::Android::FDownloadManager::RemoveRequest

Plugins/Online/Android/AndroidFetchBackgroundDownload/Source/AndroidFetchBackgroundDownload/Private/AndroidDownloadManager.cpp, строка 311 · function

```
void UE::Online::Download::Android::FDownloadManager::RemoveRequest(const FBackgroundHttpRequestPtr Request)
```

AST · строки 311–316

```
313 Вызывает ensureAlwaysMsgf(IsInGameThread(), TEXT("Called from un-expected thread! Potential error in an implementation of background downloads!"))
315 Вызывает CancelRequest(static_cast<FRequest&>(*Request))
```

<a id="sym-536438"></a>

## UE::Online::Download::Android::FDownloadManager::DeleteAllTemporaryFiles

Plugins/Online/Android/AndroidFetchBackgroundDownload/Source/AndroidFetchBackgroundDownload/Private/AndroidDownloadManager.cpp, строка 318 · function

```
void UE::Online::Download::Android::FDownloadManager::DeleteAllTemporaryFiles()
```

AST · строки 318–338

```
320 Вызывает UE_LOGF(LogBackgroundHttpManager, Log, "Cleaning Up Temporary Files")
322 Объявляет — TArray<FString> FilesToDelete;
325 Объявляет — IPlatformFile& PlatformFile = FPlatformFileManager::Get().GetPlatformFile();
326 Вызывает PlatformFile.FindFiles(FilesToDelete, *FBackgroundHttpFileHashHelper::GetTemporaryDownloadPath(), *FBackgroundHttpFileHashHelper::GetTempFileExtension())
328 Перебор — for (const FString& File : FilesToDelete)
330   Вызывает UE_LOGF(LogBackgroundHttpManager, Log, "Deleting File:%ls", *File)
331   Объявляет — const bool bDidDelete = PlatformFile.DeleteFile(*File);
333   Если (!bDidDelete)
335     Вызывает UE_LOGF(LogBackgroundHttpManager, Warning, "Failure to Delete Temp File:%ls", *File)
```

<a id="sym-536439"></a>

## UE::Online::Download::Android::FDownloadManager::SetCellularPreference

Plugins/Online/Android/AndroidFetchBackgroundDownload/Source/AndroidFetchBackgroundDownload/Private/AndroidDownloadManager.cpp, строка 340 · function

```
void UE::Online::Download::Android::FDownloadManager::SetCellularPreference(int32 Value)
```

Передаёт управление FPlatformMisc::SetCellularPreference с аргументами Value. Сам вызов записан как отдельная инструкция.

AST · строки 340–343

```
342 Вызывает FPlatformMisc::SetCellularPreference(Value)
```

<a id="sym-536440"></a>

## UE::Online::Download::Android::FDownloadManager::SetLimitedDataPreference

Plugins/Online/Android/AndroidFetchBackgroundDownload/Source/AndroidFetchBackgroundDownload/Private/AndroidDownloadManager.cpp, строка 345 · function

```
void UE::Online::Download::Android::FDownloadManager::SetLimitedDataPreference(int32 Value)
```

AST · строки 345–347

```
346 Пустое тело функции.
```

<a id="sym-536441"></a>

## UE::Online::Download::Android::FDownloadManager::SetMaxActiveDownloads

Plugins/Online/Android/AndroidFetchBackgroundDownload/Source/AndroidFetchBackgroundDownload/Private/AndroidDownloadManager.cpp, строка 349 · function

```
void UE::Online::Download::Android::FDownloadManager::SetMaxActiveDownloads(int32 Value)
```

AST · строки 349–358

```
351 Вызывает check(Value > 0)
352 Если (MaxActiveDownloads != Value)
354   Записывает в MaxActiveDownloads значение Value
356   Вызывает Jni::Download::FDownloadManager::SetMaxConcurrentDownloads(Jni::Class<Jni::Download::FDownloadManager>, MaxActiveDownloads)
```

<a id="sym-536442"></a>

## UE::Online::Download::Android::FDownloadManager::CleanUpDataAfterCompletingRequest

Plugins/Online/Android/AndroidFetchBackgroundDownload/Source/AndroidFetchBackgroundDownload/Private/AndroidDownloadManager.cpp, строка 360 · function

```
void UE::Online::Download::Android::FDownloadManager::CleanUpDataAfterCompletingRequest(const FBackgroundHttpRequestPtr Request)
```

AST · строки 360–369

```
363 Перебор — for (const FString& URL : Request->GetURLList())
365   Вызывает FileHashHelper->RemoveURLMapping(URL, Request->GetRequestID())
368 Вызывает FileHashHelper->SaveData()
```

<a id="sym-536443"></a>

## UE::Online::Download::Android::FDownloadManager::FRequest::RotateURLList

Plugins/Online/Android/AndroidFetchBackgroundDownload/Source/AndroidFetchBackgroundDownload/Private/AndroidDownloadManager.cpp, строка 371 · function

```
void UE::Online::Download::Android::FDownloadManager::FRequest::RotateURLList()
```

Границы Ctags · строки 371–379

```
373 Если (URLList.Num() > 1)
375   Объявляет — FString First = MoveTemp(URLList[0]);
376   Вызывает URLList.RemoveAt(0, EAllowShrinking::No)
377   Вызывает URLList.Add(MoveTemp(First))
```

<a id="sym-536444"></a>

## UE::Online::Download::Android::FDownloadManager::EnqueueRequest

Plugins/Online/Android/AndroidFetchBackgroundDownload/Source/AndroidFetchBackgroundDownload/Private/AndroidDownloadManager.cpp, строка 381 · function

```
void UE::Online::Download::Android::FDownloadManager::EnqueueRequest(FRequest & _Request)
```

AST · строки 381–437

```
383 Объявляет — TSharedPtr<FRequest> Request = SharedThis(&_Request);
385 Вызывает UE_LOGF(LogBackgroundHttpRequest, Verbose, "Processing Request - RequestID:%ls", *Request->RequestID)
387 Если (!ensure(!Request->URLList.IsEmpty()))
389   Вызывает Request->CompleteWithExistingResponseData(FPlatformBackgroundHttp::ConstructBackgroundResponse(EHttpResponseCodes::Unknown, {}))
390   Завершает вызов без значения
393 Перебор — for (const FString& URL : Request->GetURLList())
395   Если (FileHashHelper->FindTempFilenameMappingForURL(URL, Request->GetRequestID(), Request->DestinationLocation))
397     Записывает в Request->DestinationLocation значение FBackgroundHttpFileHashHelper::GetFullPathOfTempFilename(Request->DestinationLocation)
399     Если (IPlatformFile& PlatformFile = FPlatformFileManager::Get().GetPlatformFile(); PlatformFile.FileExists(*Request->DestinationLocation))
401       Объявляет — int64 ExistingFileSize = PlatformFile.FileSize(*Request->DestinationLocation);
402       Вызывает UE_LOGF(LogBackgroundHttpManager, Display, "Found existing background task to associate with! RequestID:%ls | ExistingFileSize:%lld | ExistingFilePath:%ls", *Request->GetRequestID(), ExistingFileSize, *Request->DestinationLocation)
404       Вызывает Request->OnProgressUpdated().ExecuteIfBound(Request, ExistingFileSize, ExistingFileSize)
405       Вызывает Request->SetMetricsExtended( { .TotalBytesDownloaded = int32(ExistingFileSize), .DownloadDuration = 0.0f, .FetchStartTimeUTC = FDateTime::FromUnixTimestamp(0), .FetchEndTimeUTC = FDateTime::FromUnixTimestamp(0) })
412       Вызывает Request->CompleteWithExistingResponseData(FPlatformBackgroundHttp::ConstructBackgroundResponse(EHttpResponseCodes::Ok, Request->DestinationLocation))
413       Завершает вызов без значения
416     Выходит из ближайшего цикла или switch — break;
420 Если (Request->DestinationLocation.IsEmpty())
422   Записывает в Request->DestinationLocation значение FBackgroundHttpFileHashHelper::GetFullPathOfTempFilename(FileHashHelper->FindOrAddTempFilenameMappingForURL(Request->URLList[0], Request->RequestID))
423   Вызывает FileHashHelper->SaveData()
426 Если (!ensure(Requests.FindOrAdd(Request->DestinationLocation, Request) == Request))
428   Вызывает Request->CompleteWithExistingResponseData(FPlatformBackgroundHttp::ConstructBackgroundResponse(EHttpResponseCodes::Unknown, {}))
429   Завершает вызов без значения
432 Записывает в Request->Parent значение StaticCastWeakPtr<FDownloadManager>(AsWeak())
434 Объявляет — static constexpr int DefaultIndividualURLRetryCount = 3;
436 Вызывает Jni::Download::FDownloadManager::Enqueue(Jni::Class<Jni::Download::FDownloadManager>, *Jni::Download::DataStructs::FDownloadDescription::New(Jni::Class<Jni::Download::DataStructs::FDownloadDescription>, *Jni::Env.Marshal(Request->RequestID), *Jni::Env.Marshal(Request->DestinationLocation), Request->NumberOfTotalRetries, DefaultIndividualURLRetryCount, Request->GetPriorityAsAndroidPriority(), 0, *Jni::Env.Marshal(Request->GetURLList()), Request->bIsPaused, Request->GetExpectedResultSize()))
```

<a id="sym-536445"></a>

## UE::Online::Download::Android::FDownloadManager::CancelRequest

Plugins/Online/Android/AndroidFetchBackgroundDownload/Source/AndroidFetchBackgroundDownload/Private/AndroidDownloadManager.cpp, строка 439 · function

```
void UE::Online::Download::Android::FDownloadManager::CancelRequest(FRequest & _Request)
```

AST · строки 439–449

```
441 Если (TSharedPtr<FRequest> Request; Requests.RemoveAndCopyValue(_Request.DestinationLocation, Request))
443   Вызывает UE_LOGF(LogBackgroundHttpManager, Verbose, "CancelRequest called on %ls", *Request->RequestID)
445   Записывает в Request->Parent значение nullptr
447   Вызывает Jni::Download::FDownloadManager::Cancel(Jni::Class<Jni::Download::FDownloadManager>, *Jni::Env.Marshal(Request->DestinationLocation))
```

<a id="sym-536446"></a>

## UE::Online::Download::Android::FDownloadManager::RequeueRequest

Plugins/Online/Android/AndroidFetchBackgroundDownload/Source/AndroidFetchBackgroundDownload/Private/AndroidDownloadManager.cpp, строка 451 · function

```
void UE::Online::Download::Android::FDownloadManager::RequeueRequest(const FBackgroundHttpRequestPtr GenericRequest)
```

AST · строки 451–467

```
453 Вызывает ensureAlwaysMsgf(IsInGameThread(), TEXT("RequeueRequest called from unexpected thread!"))
455 Объявляет — FRequest& Request = static_cast<FRequest&>(*GenericRequest);
457 Вызывает UE_LOGF(LogBackgroundHttpManager, Display, "RequeueRequest - RequestID:%ls", *Request.RequestID)
460 Вызывает CancelRequest(Request)
463 Вызывает Request.RotateURLList()
466 Вызывает EnqueueRequest(Request)
```

<a id="sym-536447"></a>

## UE::Online::Download::Android::FDownloadManager::RestartAllDownloads

Plugins/Online/Android/AndroidFetchBackgroundDownload/Source/AndroidFetchBackgroundDownload/Private/AndroidDownloadManager.cpp, строка 470 · function

```
void UE::Online::Download::Android::FDownloadManager::RestartAllDownloads()
```

AST · строки 470–488

```
472 Вызывает ensureAlwaysMsgf(IsInGameThread(), TEXT("RestartAllDownloads called from unexpected thread!"))
474 Вызывает UE_LOGF(LogBackgroundHttpManager, Display, "RestartAllDownloads: cycling %d active request(s)", Requests.Num())
477 Объявляет — TArray<TSharedPtr<FRequest>> Snapshot;
478 Вызывает Snapshot.Reserve(Requests.Num())
479 Перебор — for (const TPair<FStringView, TSharedPtr<FRequest>>& Pair : Requests)
481   Вызывает Snapshot.Add(Pair.Value)
484 Перебор — for (const TSharedPtr<FRequest>& Request : Snapshot)
486   Вызывает RequeueRequest(Request)
```

<a id="sym-536448"></a>

## UE::Online::Download::Android::FDownloadManager::GetActiveDownloadRequestIDs

Plugins/Online/Android/AndroidFetchBackgroundDownload/Source/AndroidFetchBackgroundDownload/Private/AndroidDownloadManager.cpp, строка 491 · function

```
void UE::Online::Download::Android::FDownloadManager::GetActiveDownloadRequestIDs(TSet<FString> & OutActiveIDs) const
```

AST · строки 491–516

```
493 Вызывает OutActiveIDs.Reset()
495 Ветка препроцессора — #if USE_ANDROID_JNI
496   Объявляет — using namespace UE;
497   Объявляет — FScopedJavaObject<Jni::Java::Lang::FString*> ActiveDestinations = Jni::Download::FDownloadManager::GetActiveDestinations(Jni::Class<Jni::Download::FDownloadManager>);
498   Если (ActiveDestinations)
500     Объявляет — FString DestinationList = Jni::Env.Marshal(*ActiveDestinations);
501     Если (!DestinationList.IsEmpty())
503       Объявляет — TArray<FString> Destinations;
504       Вызывает DestinationList.ParseIntoArray(Destinations, TEXT("\n"))
506       Перебор — for (const FString& Destination : Destinations)
508         Если (TSharedPtr<FRequest> Request = Requests.FindRef(Destination))
510           Вызывает OutActiveIDs.Add(Request->GetRequestID())
```

<a id="sym-536449"></a>

## UE::Online::Download::Android::FDownloadManager::OnStart

Plugins/Online/Android/AndroidFetchBackgroundDownload/Source/AndroidFetchBackgroundDownload/Private/AndroidDownloadManager.cpp, строка 518 · function

```
void UE::Online::Download::Android::FDownloadManager::OnStart(const FString & DestinationLocation,const FString & InDebugString,int64 InStartTimeUTC) const
```

AST · строки 518–527

```
520 Если (TSharedPtr<FRequest> Request = Requests.FindRef(DestinationLocation))
522   Ветка препроцессора — #if !UE_BUILD_SHIPPING
523     Записывает в Request->DebugString значение InDebugString
525   Записывает в Request->StartTimeUTC значение InStartTimeUTC
```

<a id="sym-536450"></a>

## UE::Online::Download::Android::FDownloadManager::OnProgress

Plugins/Online/Android/AndroidFetchBackgroundDownload/Source/AndroidFetchBackgroundDownload/Private/AndroidDownloadManager.cpp, строка 529 · function

```
void UE::Online::Download::Android::FDownloadManager::OnProgress(const FString & DestinationLocation,int64 TotalBytesWritten,int64 BytesWrittenSinceLastCall) const
```

AST · строки 529–544

```
531 Вызывает UE_LOGF(LogBackgroundHttpManager, VeryVerbose, "Download Progress... DestinationLocation:%ls BytesWrittenSinceLastCall:%lld TotalBytesWritten:%lld", *DestinationLocation, BytesWrittenSinceLastCall, TotalBytesWritten)
533 Если (TSharedPtr<FRequest> Request = Requests.FindRef(DestinationLocation))
535   Записывает в Request->DownloadedBytes значение TotalBytesWritten
537   Если (Request->DownloadStartTime == 0.0)
539     Записывает в Request->DownloadStartTime значение FPlatformTime::Seconds()
542   Вызывает Request->OnProgressUpdated().ExecuteIfBound(Request, TotalBytesWritten, BytesWrittenSinceLastCall)
```

<a id="sym-536451"></a>

## UE::Online::Download::Android::FDownloadManager::OnComplete

Plugins/Online/Android/AndroidFetchBackgroundDownload/Source/AndroidFetchBackgroundDownload/Private/AndroidDownloadManager.cpp, строка 546 · function

```
void UE::Online::Download::Android::FDownloadManager::OnComplete(const FString & DestinationLocation,bool bDidSucceed,int64 TotalBytesDownloaded,int64 DownloadDuration,int64 DownloadStartTimeUTC,int64 DownloadEndTimeUTC)
```

AST · строки 546–570

```
548 Вызывает UE_LOGF(LogBackgroundHttpManager, Log, "DownloadMetrics... DestinationLocation:%ls TotalBytesDownloaded:%ld DownloadDuration:%ld", *DestinationLocation, TotalBytesDownloaded, DownloadDuration)
549 Вызывает UE_LOGF(LogBackgroundHttpManager, Log, "DownloadComplete... DestinationLocation:%ls bWasSuccess:%d", *DestinationLocation, int(bDidSucceed))
551 Если (TSharedPtr<FRequest> Request; Requests.RemoveAndCopyValue(DestinationLocation, Request))
553   Записывает в Request->Parent значение nullptr
555   Объявляет — EHttpResponseCodes::Type ResponseCodeToUse = bDidSucceed && FPlatformFileManager::Get().GetPlatformFile().FileExists(*Request->DestinationLocation) ? EHttpResponseCodes::Ok : EHttpResponseCodes::Unknown;
557   Вызывает Request->NotifyRequestMetricsExtendedAvailable( { .TotalBytesDownloaded = (int32)TotalBytesDownloaded, .DownloadDuration = (float)((double)DownloadDuration / 1000.0f), .FetchStartTimeUTC = FDateTime::FromUnixTimestampDecimal((double)DownloadStartTimeUTC / 1000.0f), .FetchEndTimeUTC = FDateTime::FromUnixTimestampDecimal((double)DownloadEndTimeUTC / 1000.0f) })
564   Вызывает Request->CompleteWithExistingResponseData(FPlatformBackgroundHttp::ConstructBackgroundResponse(ResponseCodeToUse, Request->DestinationLocation))
566 Иначе
568   Вызывает UE_LOGF(LogBackgroundHttpManager, Log, "Taking no action as DestinationLocation:%ls did not have a corresponding active Request", *DestinationLocation)
```

<a id="sym-536452"></a>

## UE::Online::Download::Android::FDownloadManager::DeleteStaleTempFiles

Plugins/Online/Android/AndroidFetchBackgroundDownload/Source/AndroidFetchBackgroundDownload/Private/AndroidDownloadManager.cpp, строка 572 · function

```
void UE::Online::Download::Android::FDownloadManager::DeleteStaleTempFiles() const
```

AST · строки 572–668

```
575 Объявляет — double FileAgeTimeOutSettings = -1;
576 Объявляет — bool bDeleteTimedOutFiles;
577 Объявляет — bool bDeleteTempFilesWithoutURLMappings = false;
578 Объявляет — bool bRemoveURLMappingEntriesWithoutPhysicalTempFiles = false;
580 Вызывает GConfig->GetDouble(TEXT("BackgroundHttp"), TEXT("TempFileTimeOutSeconds"), FileAgeTimeOutSettings, GEngineIni)
581 Записывает в bDeleteTimedOutFiles значение (FileAgeTimeOutSettings >= 0)
583 Вызывает GConfig->GetBool(TEXT("BackgroundHttp"), TEXT("DeleteTempFilesWithoutURLMappingEntries"), bDeleteTempFilesWithoutURLMappings, GEngineIni)
585 Вызывает GConfig->GetBool(TEXT("BackgroundHttp"), TEXT("RemoveURLMappingEntriesWithoutPhysicalTempFiles"), bRemoveURLMappingEntriesWithoutPhysicalTempFiles, GEngineIni)
587 Вызывает UE_LOGF(LogBackgroundHttpManager, Log, "Stale Settings -- TempFileTimeOutSeconds:%f DeleteTempFilesWithoutURLMappingEntries:%d RemoveURLMappingEntriesWithoutPhysicalTempFiles:%d", static_cast<float>(FileAgeTimeOutSettings),static_cast<int>(bDeleteTempFilesWithoutURLMappings),static_cast<int>(bRemoveURLMappingEntriesWithoutPhysicalTempFiles))
589 Объявляет — const bool bWillDoAnyWork = bDeleteTimedOutFiles || bDeleteTempFilesWithoutURLMappings || bRemoveURLMappingEntriesWithoutPhysicalTempFiles;
592 Объявляет — TArray<FString> AllTempFilesToCheck;
593 Если (bWillDoAnyWork)
595   Вызывает GatherAllTempFilenames(AllTempFilesToCheck)
596   Вызывает UE_LOGF(LogBackgroundHttpManager, Display, "Found %d temp download files.", AllTempFilesToCheck.Num())
601 Если (bDeleteTimedOutFiles)
603   Объявляет — TArray<FString> TimedOutFiles;
604   Вызывает GatherTempFilesOlderThen(TimedOutFiles, FileAgeTimeOutSettings, &AllTempFilesToCheck)
606   Объявляет — TArray<FString> TimeOutDeleteFullPaths;
607   Вызывает ConvertAllTempFilenamesToFullPaths(TimeOutDeleteFullPaths, TimedOutFiles)
609   Перебор — for (const FString& FullFilePath : TimeOutDeleteFullPaths)
611     Если (IFileManager::Get().Delete(*FullFilePath))
613       Вызывает UE_LOGF(LogBackgroundHttpManager, Log, "Successfully deleted %ls due to time out settings", *FullFilePath)
615     Иначе
617       Вызывает UE_LOGF(LogBackgroundHttpManager, Error, "Failed to delete timed out file %ls", *FullFilePath)
622   Перебор — for(const FString& RemovedFile : TimedOutFiles)
624     Вызывает AllTempFilesToCheck.Remove(RemovedFile)
629 Если (bDeleteTempFilesWithoutURLMappings)
631   Объявляет — TArray<FString> MissingURLMappingFiles;
632   Вызывает GatherTempFilesWithoutURLMappings(MissingURLMappingFiles, &AllTempFilesToCheck)
634   Объявляет — TArray<FString> MissingURLDeleteFullPaths;
635   Вызывает ConvertAllTempFilenamesToFullPaths(MissingURLDeleteFullPaths, MissingURLMappingFiles)
637   Перебор — for (const FString& FullFilePath : MissingURLDeleteFullPaths)
639     Если (IFileManager::Get().Delete(*FullFilePath))
641       Вызывает UE_LOGF(LogBackgroundHttpManager, Log, "Successfully deleted %ls due to missing a URL mapping for this temp data", *FullFilePath)
643     Иначе
645       Вызывает UE_LOGF(LogBackgroundHttpManager, Error, "Failed to delete file %ls that was being deleted due to a missing URL mapping", *FullFilePath)
650   Перебор — for(const FString& RemovedFile : MissingURLMappingFiles)
652     Вызывает AllTempFilesToCheck.Remove(RemovedFile)
656 Если (bRemoveURLMappingEntriesWithoutPhysicalTempFiles)
659   Вызывает FileHashHelper->DeleteURLMappingsWithoutTempFiles()
660   Вызывает FileHashHelper->SaveData()
663 Вызывает UE_LOGF(LogBackgroundHttpManager, Log, "Kept %d temp download files:", AllTempFilesToCheck.Num())
664 Перебор — for (const FString& ValidFile : AllTempFilesToCheck)
666   Вызывает UE_LOGF(LogBackgroundHttpManager, Verbose, "Kept: %ls", *ValidFile)
```

<a id="sym-536453"></a>

## UE::Online::Download::Android::FDownloadManager::GatherTempFilesOlderThen

Plugins/Online/Android/AndroidFetchBackgroundDownload/Source/AndroidFetchBackgroundDownload/Private/AndroidDownloadManager.cpp, строка 670 · function

```
void UE::Online::Download::Android::FDownloadManager::GatherTempFilesOlderThen(TArray<FString> & OutTimedOutTempFilenames,double SecondsToConsiderOld,const TArray<FString> * OptionalFileList)
```

AST · строки 670–707

```
672 Вызывает OutTimedOutTempFilenames.Empty()
674 Объявляет — TArray<FString> GatheredFullFilePathFiles;
677 Если (nullptr == OptionalFileList)
679   Вызывает GatherAllTempFilenames(GatheredFullFilePathFiles, true)
682 Иначе
684   Вызывает ConvertAllTempFilenamesToFullPaths(GatheredFullFilePathFiles, *OptionalFileList)
687 Если (SecondsToConsiderOld >= 0)
689   Вызывает UE_LOGF(LogBackgroundHttpManager, Verbose, "Checking for BackgroundHTTP temp files that are older then: %lf", SecondsToConsiderOld)
691   Перебор — for (const FString& FullFilePath : GatheredFullFilePathFiles)
693     Объявляет — FFileStatData FileData = IFileManager::Get().GetStatData(*FullFilePath);
694     Объявляет — FTimespan TimeSinceCreate = FDateTime::UtcNow() - FileData.CreationTime;
696     Объявляет — const double FileAge = TimeSinceCreate.GetTotalSeconds();
697     Объявляет — const bool bShouldReturn = (FileAge > SecondsToConsiderOld);
698     Если (bShouldReturn)
700       Вызывает UE_LOGF(LogBackgroundHttpManager, Verbose, "FoundTempFile: %ls with age %lf", *FullFilePath, FileAge)
703       Вызывает OutTimedOutTempFilenames.Add(FPaths::GetCleanFilename(FullFilePath))
```

<a id="sym-536454"></a>

## UE::Online::Download::Android::FDownloadManager::GatherTempFilesWithoutURLMappings

Plugins/Online/Android/AndroidFetchBackgroundDownload/Source/AndroidFetchBackgroundDownload/Private/AndroidDownloadManager.cpp, строка 709 · function

```
void UE::Online::Download::Android::FDownloadManager::GatherTempFilesWithoutURLMappings(TArray<FString> & OutTempFilesMissingURLMappings,TArray<FString> * OptionalFileList) const
```

AST · строки 709–732

```
711 Вызывает OutTempFilesMissingURLMappings.Empty()
713 Объявляет — TArray<FString>* FileListToCheckPtr = OptionalFileList;
716 Объявляет — TArray<FString> GatheredFiles;
717 Если (nullptr == FileListToCheckPtr)
719   Вызывает GatherAllTempFilenames(GatheredFiles, false)
720   Записывает в FileListToCheckPtr значение &GatheredFiles
723 Объявляет — TArray<FString>& FilesToCheckRef = *FileListToCheckPtr;
724 Перебор — for (const FString& File : FilesToCheckRef)
726   Объявляет — FString FoundURL = {};
727   Если (!FileHashHelper->FindMappedURLForTempFilename(File, FoundURL))
729     Вызывает OutTempFilesMissingURLMappings.Add(File)
```

<a id="sym-536455"></a>

## UE::Online::Download::Android::FDownloadManager::GatherAllTempFilenames

Plugins/Online/Android/AndroidFetchBackgroundDownload/Source/AndroidFetchBackgroundDownload/Private/AndroidDownloadManager.cpp, строка 734 · function

```
void UE::Online::Download::Android::FDownloadManager::GatherAllTempFilenames(TArray<FString> & OutAllTempFilenames,bool bOutputAsFullPaths)
```

AST · строки 734–755

```
736 Вызывает OutAllTempFilenames.Empty()
738 Объявляет — const FString& DirectoryToCheck = FBackgroundHttpFileHashHelper::GetTemporaryDownloadPath();
740 Объявляет — TArray<FString> AllFilenames;
741 Вызывает IFileManager::Get().FindFiles(AllFilenames, *DirectoryToCheck, *FBackgroundHttpFileHashHelper::GetTempFileExtension())
744 Перебор — for (const FString& Filename : AllFilenames)
746   Если (bOutputAsFullPaths)
748     Вызывает OutAllTempFilenames.Add(FPaths::Combine(DirectoryToCheck, Filename))
750   Иначе
752     Вызывает OutAllTempFilenames.Add(Filename)
```

<a id="sym-536456"></a>

## UE::Online::Download::Android::FDownloadManager::ConvertAllTempFilenamesToFullPaths

Plugins/Online/Android/AndroidFetchBackgroundDownload/Source/AndroidFetchBackgroundDownload/Private/AndroidDownloadManager.cpp, строка 757 · function

```
void UE::Online::Download::Android::FDownloadManager::ConvertAllTempFilenamesToFullPaths(TArray<FString> & OutFilenamesAsFullPaths,const TArray<FString> & FilenamesToConvertToFullPaths)
```

AST · строки 757–768

```
760 Объявляет — TArray<FString> FilenamesToOutput;
762 Перебор — for(const FString& ExistingFilename : FilenamesToConvertToFullPaths)
764   Вызывает FilenamesToOutput.Add(FBackgroundHttpFileHashHelper::GetFullPathOfTempFilename(ExistingFilename))
767 Записывает в OutFilenamesAsFullPaths значение FilenamesToOutput
```

<a id="sym-536457"></a>

## BackgroundFetchDownload_RestartAllDownloads

Plugins/Online/Android/AndroidFetchBackgroundDownload/Source/AndroidFetchBackgroundDownload/Private/AndroidDownloadManager.cpp, строка 772 · function

```
void BackgroundFetchDownload_RestartAllDownloads()
```

AST · строки 772–779

```
774 Объявляет — using namespace UE::Online::Download::Android;
775 Если (TSharedPtr<FDownloadManager> Manager = StaticCastSharedPtr<FDownloadManager>(FBackgroundHttpModule::Get().GetBackgroundHttpManager()))
777   Вызывает Manager->RestartAllDownloads()
```

<a id="sym-536458"></a>

## FAndroidFetchBackgroundDownloadModule::StartupModule

Plugins/Online/Android/AndroidFetchBackgroundDownload/Source/AndroidFetchBackgroundDownload/Private/AndroidFetchBackgroundDownloadModule.cpp, строка 6 · function

```
void FAndroidFetchBackgroundDownloadModule::StartupModule()
```

AST · строки 6–10

```
8 Записывает в FeatureWrapper значение MakeShared<FAndroidPlatformBackgroundHttpModularFeatureWrapper>()
9 Вызывает FeatureWrapper->RegisterAsModularFeature()
```

<a id="sym-536459"></a>

## FAndroidFetchBackgroundDownloadModule::ShutdownModule

Plugins/Online/Android/AndroidFetchBackgroundDownload/Source/AndroidFetchBackgroundDownload/Private/AndroidFetchBackgroundDownloadModule.cpp, строка 12 · function

```
void FAndroidFetchBackgroundDownloadModule::ShutdownModule()
```

AST · строки 12–20

```
14 Если (FeatureWrapper.IsValid())
16   Вызывает FeatureWrapper->UnregisterAsModularFeature()
19 Вызывает FeatureWrapper.Reset()
```

<a id="sym-536460"></a>

## IMPLEMENT_MODULE

Plugins/Online/Android/AndroidFetchBackgroundDownload/Source/AndroidFetchBackgroundDownload/Private/AndroidFetchBackgroundDownloadModule.cpp, строка 22 · prototype

```
IMPLEMENT_MODULE(FAndroidFetchBackgroundDownloadModule,AndroidFetchBackgroundDownload)
```

[Одноимённые определения макроса](macros.md#macro-656)

<a id="sym-536461"></a>

## AndroidThunkCpp_GetSharedPreferenceBool

Plugins/Online/Android/AndroidFetchBackgroundDownload/Source/AndroidFetchBackgroundDownload/Private/AndroidFetchPlatformBackgroundHttp.cpp, строка 11 · prototype

```
bool AndroidThunkCpp_GetSharedPreferenceBool(const FString & Group,const FString & Key,bool DefaultValue)
```

Реализация для этой записи пока не установлена.

<a id="sym-536462"></a>

## UseNewDownloadManager

Plugins/Online/Android/AndroidFetchBackgroundDownload/Source/AndroidFetchBackgroundDownload/Private/AndroidFetchPlatformBackgroundHttp.cpp, строка 14 · function

```
bool UseNewDownloadManager()
```

AST · строки 14–18

```
16 Объявляет — static bool Value = AndroidThunkCpp_GetSharedPreferenceBool("BackgroundPreferences", "UseNewDownloadManager", false);
17 Возвращает Value
```

<a id="sym-536463"></a>

## FAndroidFetchPlatformBackgroundHttp::Initialize

Plugins/Online/Android/AndroidFetchBackgroundDownload/Source/AndroidFetchBackgroundDownload/Private/AndroidFetchPlatformBackgroundHttp.cpp, строка 20 · function

```
void FAndroidFetchPlatformBackgroundHttp::Initialize()
```

AST · строки 20–22

```
21 Пустое тело функции.
```

<a id="sym-536464"></a>

## FAndroidFetchPlatformBackgroundHttp::Shutdown

Plugins/Online/Android/AndroidFetchBackgroundDownload/Source/AndroidFetchBackgroundDownload/Private/AndroidFetchPlatformBackgroundHttp.cpp, строка 24 · function

```
void FAndroidFetchPlatformBackgroundHttp::Shutdown()
```

AST · строки 24–26

```
25 Пустое тело функции.
```

<a id="sym-536465"></a>

## FAndroidFetchPlatformBackgroundHttp::CreatePlatformBackgroundHttpManager

Plugins/Online/Android/AndroidFetchBackgroundDownload/Source/AndroidFetchBackgroundDownload/Private/AndroidFetchPlatformBackgroundHttp.cpp, строка 28 · function

```
FBackgroundHttpManagerPtr FAndroidFetchPlatformBackgroundHttp::CreatePlatformBackgroundHttpManager()
```

AST · строки 28–36

```
30 Если (UseNewDownloadManager())
32   Возвращает MakeShared<UE::Online::Download::Android::FDownloadManager, ESPMode::ThreadSafe>()
35 Возвращает MakeShared<FAndroidPlatformBackgroundHttpManager, ESPMode::ThreadSafe>()
```

<a id="sym-536466"></a>

## FAndroidFetchPlatformBackgroundHttp::ConstructBackgroundRequest

Plugins/Online/Android/AndroidFetchBackgroundDownload/Source/AndroidFetchBackgroundDownload/Private/AndroidFetchPlatformBackgroundHttp.cpp, строка 38 · function

```
FBackgroundHttpRequestPtr FAndroidFetchPlatformBackgroundHttp::ConstructBackgroundRequest()
```

AST · строки 38–46

```
40 Если (UseNewDownloadManager())
42   Возвращает MakeShared<UE::Online::Download::Android::FDownloadManager::FRequest, ESPMode::ThreadSafe>()
45 Возвращает MakeShared<FAndroidPlatformBackgroundHttpRequest, ESPMode::ThreadSafe>()
```

<a id="sym-536467"></a>

## FAndroidFetchPlatformBackgroundHttp::ConstructBackgroundResponse

Plugins/Online/Android/AndroidFetchBackgroundDownload/Source/AndroidFetchBackgroundDownload/Private/AndroidFetchPlatformBackgroundHttp.cpp, строка 48 · function

```
FBackgroundHttpResponsePtr FAndroidFetchPlatformBackgroundHttp::ConstructBackgroundResponse(int32 ResponseCode,const FString & TempFilePath)
```

AST · строки 48–56

```
50 Если (UseNewDownloadManager())
52   Возвращает MakeShared<FBackgroundHttpResponseImpl, ESPMode::ThreadSafe>(TempFilePath, ResponseCode)
55 Возвращает MakeShared<FAndroidPlatformBackgroundHttpResponse, ESPMode::ThreadSafe>(ResponseCode, TempFilePath)
```

<a id="sym-536468"></a>

## FAndroidFetchPlatformBackgroundHttp::CheckRequirementsSupported

Plugins/Online/Android/AndroidFetchBackgroundDownload/Source/AndroidFetchBackgroundDownload/Private/AndroidFetchPlatformBackgroundHttp.cpp, строка 58 · function

```
bool FAndroidFetchPlatformBackgroundHttp::CheckRequirementsSupported()
```

Возвращает результат FAndroidPlatformBackgroundHttpManager::HandleRequirementsCheck без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 58–61

```
60 Возвращает FAndroidPlatformBackgroundHttpManager::HandleRequirementsCheck()
```

<a id="sym-536469"></a>

## UE::Jni::Download::FUEDownloadWorker::nativeAndroidBackgroundDownloadOnWorkerStart

Plugins/Online/Android/AndroidFetchBackgroundDownload/Source/AndroidFetchBackgroundDownload/Private/AndroidJniDownloadUEDownloadWorker.h, строка 15 · prototype

```
void JNICALL UE::Jni::Download::FUEDownloadWorker::nativeAndroidBackgroundDownloadOnWorkerStart(JNIEnv * env,jobject thiz,jstring WorkID)
```

[Разбор связанной реализации](symbols-0537.md#sym-536524)

<a id="sym-536470"></a>

## UE::Jni::Download::FUEDownloadWorker::nativeAndroidBackgroundDownloadOnWorkerStop

Plugins/Online/Android/AndroidFetchBackgroundDownload/Source/AndroidFetchBackgroundDownload/Private/AndroidJniDownloadUEDownloadWorker.h, строка 16 · prototype

```
void JNICALL UE::Jni::Download::FUEDownloadWorker::nativeAndroidBackgroundDownloadOnWorkerStop(JNIEnv * env,jobject thiz,jstring WorkID)
```

[Разбор связанной реализации](symbols-0537.md#sym-536525)

<a id="sym-536471"></a>

## UE::Jni::Download::FUEDownloadWorker::nativeAndroidBackgroundDownloadOnProgress

Plugins/Online/Android/AndroidFetchBackgroundDownload/Source/AndroidFetchBackgroundDownload/Private/AndroidJniDownloadUEDownloadWorker.h, строка 17 · prototype

```
void JNICALL UE::Jni::Download::FUEDownloadWorker::nativeAndroidBackgroundDownloadOnProgress(JNIEnv * env,jobject thiz,jstring TaskID,jlong TotalBytesWritten,jlong BytesWrittenSinceLastCall)
```

[Разбор связанной реализации](symbols-0537.md#sym-536526)

<a id="sym-536472"></a>

## UE::Jni::Download::FUEDownloadWorker::nativeAndroidBackgroundDownloadOnComplete

Plugins/Online/Android/AndroidFetchBackgroundDownload/Source/AndroidFetchBackgroundDownload/Private/AndroidJniDownloadUEDownloadWorker.h, строка 18 · prototype

```
void JNICALL UE::Jni::Download::FUEDownloadWorker::nativeAndroidBackgroundDownloadOnComplete(JNIEnv * env,jobject thiz,jstring TaskID,jboolean bWasSuccess)
```

[Разбор связанной реализации](symbols-0537.md#sym-536527)

<a id="sym-536473"></a>

## UE::Jni::Download::FUEDownloadWorker::nativeAndroidBackgroundDownloadOnMetrics

Plugins/Online/Android/AndroidFetchBackgroundDownload/Source/AndroidFetchBackgroundDownload/Private/AndroidJniDownloadUEDownloadWorker.h, строка 19 · prototype

```
void JNICALL UE::Jni::Download::FUEDownloadWorker::nativeAndroidBackgroundDownloadOnMetrics(JNIEnv * env,jobject thiz,jstring TaskID,jlong TotalBytesDownloaded,jlong DownloadDuration,jlong DownloadStartTimeUTC,jlong DownloadEndTimeUTC)
```

[Разбор связанной реализации](symbols-0537.md#sym-536528)

<a id="sym-536474"></a>

## UE::Jni::Download::FUEDownloadWorker::nativeAndroidBackgroundDownloadOnAllComplete

Plugins/Online/Android/AndroidFetchBackgroundDownload/Source/AndroidFetchBackgroundDownload/Private/AndroidJniDownloadUEDownloadWorker.h, строка 20 · prototype

```
void JNICALL UE::Jni::Download::FUEDownloadWorker::nativeAndroidBackgroundDownloadOnAllComplete(JNIEnv * env,jobject thiz,jboolean bDidAllRequestsSucceed)
```

[Разбор связанной реализации](symbols-0537.md#sym-536529)

<a id="sym-536475"></a>

## UE::Jni::Download::FUEDownloadWorker::nativeAndroidBackgroundDownloadOnTick

Plugins/Online/Android/AndroidFetchBackgroundDownload/Source/AndroidFetchBackgroundDownload/Private/AndroidJniDownloadUEDownloadWorker.h, строка 21 · prototype

```
void JNICALL UE::Jni::Download::FUEDownloadWorker::nativeAndroidBackgroundDownloadOnTick(JNIEnv * env,jobject thiz)
```

[Разбор связанной реализации](symbols-0537.md#sym-536530)

<a id="sym-536476"></a>

## AndroidThunkCpp_SetSharedPreferenceString

Plugins/Online/Android/AndroidFetchBackgroundDownload/Source/AndroidFetchBackgroundDownload/Private/AndroidPlatformBackgroundHttpManager.cpp, строка 33 · prototype

```
void AndroidThunkCpp_SetSharedPreferenceString(const FString & Group,const FString & Key,const FString & Value)
```

Реализация для этой записи пока не установлена.

<a id="sym-536477"></a>

## FAndroidBackgroundDownloadDelegates::DECLARE_DELEGATE_TwoParams

Plugins/Online/Android/AndroidFetchBackgroundDownload/Source/AndroidFetchBackgroundDownload/Private/AndroidPlatformBackgroundHttpManager.cpp, строка 68 · prototype

```
FAndroidBackgroundDownloadDelegates::DECLARE_DELEGATE_TwoParams(FAndroidBackgroundDownload_OnWorkerStart,FString,jobject)
```

Явное объявление · строки 68–68

```
Объявляет одноадресный делегат. Аргументы объявления — (FAndroidBackgroundDownload_OnWorkerStart,FString,jobject). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:57  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void(Param1Type, Param2Type))
```

<a id="sym-536478"></a>

## FAndroidBackgroundDownloadDelegates::DECLARE_DELEGATE_TwoParams

Plugins/Online/Android/AndroidFetchBackgroundDownload/Source/AndroidFetchBackgroundDownload/Private/AndroidPlatformBackgroundHttpManager.cpp, строка 69 · prototype

```
FAndroidBackgroundDownloadDelegates::DECLARE_DELEGATE_TwoParams(FAndroidBackgroundDownload_OnWorkerStop,FString,jobject)
```

Явное объявление · строки 69–69

```
Объявляет одноадресный делегат. Аргументы объявления — (FAndroidBackgroundDownload_OnWorkerStop,FString,jobject). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:57  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void(Param1Type, Param2Type))
```

<a id="sym-536479"></a>

## FAndroidBackgroundDownloadDelegates::DECLARE_DELEGATE_FourParams

Plugins/Online/Android/AndroidFetchBackgroundDownload/Source/AndroidFetchBackgroundDownload/Private/AndroidPlatformBackgroundHttpManager.cpp, строка 70 · prototype

```
FAndroidBackgroundDownloadDelegates::DECLARE_DELEGATE_FourParams(FAndroidBackgroundDownload_OnProgress,jobject,FString,int64_t,int64_t)
```

Явное объявление · строки 70–70

```
Объявляет одноадресный делегат. Аргументы объявления — (FAndroidBackgroundDownload_OnProgress,jobject,FString,int64_t,int64_t). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:75  UE_PRIVATE_DECLARE_DELEGATE( DelegateName, void(Param1Type, Param2Type, Param3Type, Param4Type))
```

<a id="sym-536480"></a>

## FAndroidBackgroundDownloadDelegates::DECLARE_DELEGATE_ThreeParams

Plugins/Online/Android/AndroidFetchBackgroundDownload/Source/AndroidFetchBackgroundDownload/Private/AndroidPlatformBackgroundHttpManager.cpp, строка 71 · prototype

```
FAndroidBackgroundDownloadDelegates::DECLARE_DELEGATE_ThreeParams(FAndroidBackgroundDownload_OnComplete,jobject,FString,bool)
```

Явное объявление · строки 71–71

```
Объявляет одноадресный делегат. Аргументы объявления — (FAndroidBackgroundDownload_OnComplete,jobject,FString,bool). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:66  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void(Param1Type, Param2Type, Param3Type))
```

<a id="sym-536481"></a>

## FAndroidBackgroundDownloadDelegates::DECLARE_DELEGATE_SixParams

Plugins/Online/Android/AndroidFetchBackgroundDownload/Source/AndroidFetchBackgroundDownload/Private/AndroidPlatformBackgroundHttpManager.cpp, строка 72 · prototype

```
FAndroidBackgroundDownloadDelegates::DECLARE_DELEGATE_SixParams(FAndroidBackgroundDownload_OnMetrics,jobject,FString,int64_t,int64_t,int64_t,int64_t)
```

Явное объявление · строки 72–72

```
Объявляет одноадресный делегат. Аргументы объявления — (FAndroidBackgroundDownload_OnMetrics,jobject,FString,int64_t,int64_t,int64_t,int64_t). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:93  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void(Param1Type, Param2Type, Param3Type, Param4Type, Param5Type, Param6Type))
```

<a id="sym-536482"></a>

## FAndroidBackgroundDownloadDelegates::DECLARE_DELEGATE_TwoParams

Plugins/Online/Android/AndroidFetchBackgroundDownload/Source/AndroidFetchBackgroundDownload/Private/AndroidPlatformBackgroundHttpManager.cpp, строка 73 · prototype

```
FAndroidBackgroundDownloadDelegates::DECLARE_DELEGATE_TwoParams(FAndroidBackgroundDownload_OnAllComplete,jobject,bool)
```

Явное объявление · строки 73–73

```
Объявляет одноадресный делегат. Аргументы объявления — (FAndroidBackgroundDownload_OnAllComplete,jobject,bool). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:57  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void(Param1Type, Param2Type))
```

<a id="sym-536483"></a>

## FAndroidBackgroundDownloadDelegates::DECLARE_DELEGATE_TwoParams

Plugins/Online/Android/AndroidFetchBackgroundDownload/Source/AndroidFetchBackgroundDownload/Private/AndroidPlatformBackgroundHttpManager.cpp, строка 74 · prototype

```
FAndroidBackgroundDownloadDelegates::DECLARE_DELEGATE_TwoParams(FAndroidBackgroundDownload_OnTickWorkerThread,JNIEnv *,jobject)
```

Явное объявление · строки 74–74

```
Объявляет одноадресный делегат. Аргументы объявления — (FAndroidBackgroundDownload_OnTickWorkerThread,JNIEnv *,jobject). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:57  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void(Param1Type, Param2Type))
```

<a id="sym-536484"></a>

## GetNetworkConnected

Plugins/Online/Android/AndroidFetchBackgroundDownload/Source/AndroidFetchBackgroundDownload/Private/AndroidPlatformBackgroundHttpManager.cpp, строка 126 · function

```
bool GetNetworkConnected()
```

AST · строки 126–137

```
128 Выбор ветви — switch (FPlatformMisc::GetNetworkConnectionType())
130   Ветка ENetworkConnectionType::Ethernet
131   Ветка ENetworkConnectionType::Cell
132   Ветка ENetworkConnectionType::WiFi
133   Ветка ENetworkConnectionType::WiMAX
134     Возвращает true
136 Возвращает false
```

<a id="sym-536485"></a>

## FAndroidPlatformBackgroundHttpManager::FAndroidPlatformBackgroundHttpManager

Plugins/Online/Android/AndroidFetchBackgroundDownload/Source/AndroidFetchBackgroundDownload/Private/AndroidPlatformBackgroundHttpManager.cpp, строка 139 · function

```
FAndroidPlatformBackgroundHttpManager::FAndroidPlatformBackgroundHttpManager()
```

AST · строки 139–156

```
140 Инициализирует — : bHasPendingCompletes(false) , bIsModifyingPauseList(false) , bIsModifyingResumeList(false) , bIsModifyingCancelList(false) , bHasPendingExpectedWorkStart(false) , bShouldForceWorkerRequeue(false) , bWorkerHadTerminalFinish(false) , AndroidBackgroundHTTPManagerDefaultLocalizedText()
149 Если (!OnNetworkConnectionChangedDelegateHandle.IsValid())
151   Записывает в OnNetworkConnectionChangedDelegateHandle значение FPlatformMisc::AddNetworkListener( FCoreDelegates::FOnNetworkConnectionChanged::FDelegate::CreateRaw(this, &FAndroidPlatformBackgroundHttpManager::OnNetworkConnectionChanged))
155 Записывает в bNetworkConnected значение GetNetworkConnected()
```

<a id="sym-536486"></a>

## FAndroidPlatformBackgroundHttpManager::HandleRequirementsCheck

Plugins/Online/Android/AndroidFetchBackgroundDownload/Source/AndroidFetchBackgroundDownload/Private/AndroidPlatformBackgroundHttpManager.cpp, строка 158 · function

```
bool FAndroidPlatformBackgroundHttpManager::HandleRequirementsCheck()
```

AST · строки 158–167

```
160 Объявляет — const bool bSupportsJNI = static_cast<bool>(USE_ANDROID_JNI);
161 Объявляет — const bool bEnabledInConfigRules = HandleConfigRulesSettings();
163 Объявляет — const bool bAreRequirementsSupported = bSupportsJNI && bEnabledInConfigRules;
165 Вызывает UE_LOGF(LogBackgroundHttpManager, Display, "HandleRequirementsCheck results bAreRequirementsSupported:%d | bSupportsJNI:%d | bEnabledInConfigRules:%d", static_cast<int>(bAreRequirementsSupported), static_cast<int>(bSupportsJNI), static_cast<int>(bEnabledInConfigRules))
166 Возвращает bAreRequirementsSupported
```

<a id="sym-536487"></a>

## FAndroidPlatformBackgroundHttpManager::HandleConfigRulesSettings

Plugins/Online/Android/AndroidFetchBackgroundDownload/Source/AndroidFetchBackgroundDownload/Private/AndroidPlatformBackgroundHttpManager.cpp, строка 169 · function

```
bool FAndroidPlatformBackgroundHttpManager::HandleConfigRulesSettings()
```

AST · строки 169–184

```
171 Объявляет — EAndroidBackgroundDownloadConfigRulesSetting ConfigRuleSetting = GetAndroidBackgroundDownloadConfigRulesSetting();
173 Вызывает UE_LOGF(LogBackgroundHttpManager, Display, "HandleConfigRulesSettings result: %ls", *LexToString(ConfigRuleSetting))
176 Если (ConfigRuleSetting == EAndroidBackgroundDownloadConfigRulesSetting::Disabled)
179   Вызывает FUEWorkManagerNativeWrapper::CancelBackgroundWork(BackgroundHTTPWorkID)
180   Возвращает false
183 Возвращает true
```

<a id="sym-536488"></a>

## FAndroidPlatformBackgroundHttpManager::Initialize

Plugins/Online/Android/AndroidFetchBackgroundDownload/Source/AndroidFetchBackgroundDownload/Private/AndroidPlatformBackgroundHttpManager.cpp, строка 186 · function

```
void FAndroidPlatformBackgroundHttpManager::Initialize(bool bClearPreExistingRequestsAtStartup)
```

AST · строки 186–237

```
190 Вызывает FUEWorkManagerNativeWrapper::CancelBackgroundWork(BackgroundHTTPWorkID)
195 Если (bClearPreExistingRequestsAtStartup)
197   Объявляет — int AttemptsLeft = 4;
198   Цикл с условием — while (AttemptsLeft > 0)
200     Объявляет — const int NumDeleted = DeleteAllTemporaryFiles(true, nullptr);
201     Если (NumDeleted == 0)
202       Выходит из ближайшего цикла или switch — break;
203     Иначе
205       Вызывает FPlatformProcess::Sleep(0.25f)
206       Операция — --AttemptsLeft
212 Записывает в CellularPreference значение FPlatformMisc::GetCellularPreference()
214 Вызывает FAndroidBackgroundDownloadDelegates::AndroidBackgroundDownload_OnWorkerStart.BindSP(this, &FAndroidPlatformBackgroundHttpManager::Java_OnWorkerStart)
215 Вызывает FAndroidBackgroundDownloadDelegates::AndroidBackgroundDownload_OnWorkerStop.BindSP(this, &FAndroidPlatformBackgroundHttpManager::Java_OnWorkerStop)
216 Вызывает FAndroidBackgroundDownloadDelegates::AndroidBackgroundDownload_OnProgress.BindSP(this, &FAndroidPlatformBackgroundHttpManager::Java_OnDownloadProgress)
217 Вызывает FAndroidBackgroundDownloadDelegates::AndroidBackgroundDownload_OnComplete.BindSP(this, &FAndroidPlatformBackgroundHttpManager::Java_OnDownloadComplete)
218 Вызывает FAndroidBackgroundDownloadDelegates::AndroidBackgroundDownload_OnMetrics.BindSP(this, &FAndroidPlatformBackgroundHttpManager::Java_OnDownloadMetrics)
219 Вызывает FAndroidBackgroundDownloadDelegates::AndroidBackgroundDownload_OnAllComplete.BindSP(this, &FAndroidPlatformBackgroundHttpManager::Java_OnAllDownloadsComplete)
220 Вызывает FAndroidBackgroundDownloadDelegates::AndroidBackgroundDownload_OnTickWorkerThread.BindSP(this, &FAndroidPlatformBackgroundHttpManager::Java_OnTick)
222 Вызывает AndroidThunkCpp_SetSharedPreferenceString(TEXT("BackgroundPreferences"), TEXT("TempDownloadRootPath"), FBackgroundHttpFileHashHelper().GetTemporaryRootPath())
224 Вызывает AndroidBackgroundHTTPManagerDefaultLocalizedText.InitFromIniSettings("AndroidFetchBackgroundDownload")
225 Вызывает FBackgroundHttpManagerImpl::Initialize(bClearPreExistingRequestsAtStartup)
229 Объявляет — bool bSuccess = false;
230 Объявляет — const FString BuildDownloadPath = FPaths::Combine(FBackgroundHttpFileHashHelper::GetTemporaryRootPath(), BuildSettings::GetBranchName());
231 Если (IAndroidPlatformFile::GetPlatformPhysical().CreateDirectory(*FBackgroundHttpFileHashHelper::GetTemporaryRootPath()))
232   Записывает в bSuccess значение IAndroidPlatformFile::GetPlatformPhysical().CreateDirectory(*BuildDownloadPath)
234 Если (!bSuccess)
235   Вызывает UE_LOGF(LogBackgroundHttpManager, Display, "Failed to create build temp download path: %ls", *BuildDownloadPath)
```

<a id="sym-536489"></a>

## FAndroidPlatformBackgroundHttpManager::Shutdown

Plugins/Online/Android/AndroidFetchBackgroundDownload/Source/AndroidFetchBackgroundDownload/Private/AndroidPlatformBackgroundHttpManager.cpp, строка 239 · function

```
void FAndroidPlatformBackgroundHttpManager::Shutdown()
```

AST · строки 239–245

```
241 Вызывает FPlatformMisc::RemoveNetworkListener(OnNetworkConnectionChangedDelegateHandle)
242 Вызывает OnNetworkConnectionChangedDelegateHandle.Reset()
244 Вызывает FBackgroundHttpManagerImpl::Shutdown()
```

<a id="sym-536490"></a>

## FAndroidPlatformBackgroundHttpManager::Tick

Plugins/Online/Android/AndroidFetchBackgroundDownload/Source/AndroidFetchBackgroundDownload/Private/AndroidPlatformBackgroundHttpManager.cpp, строка 247 · function

```
bool FAndroidPlatformBackgroundHttpManager::Tick(float DeltaTime)
```

AST · строки 247–258

```
249 Вызывает FBackgroundHttpManagerImpl::Tick(DeltaTime)
251 Вызывает HandleJavaWorkerReconciliation()
253 Вызывает HandlePendingCompletes()
254 Вызывает HandleRequestsWaitingOnJavaThreadsafety()
255 Вызывает UpdateRequestProgress()
257 Возвращает true
```

<a id="sym-536491"></a>

## FAndroidPlatformBackgroundHttpManager::SetCellularPreference

Plugins/Online/Android/AndroidFetchBackgroundDownload/Source/AndroidFetchBackgroundDownload/Private/AndroidPlatformBackgroundHttpManager.cpp, строка 260 · function

```
void FAndroidPlatformBackgroundHttpManager::SetCellularPreference(int32 Value)
```

AST · строки 260–264

```
262 Записывает в CellularPreference значение Value
263 Вызывает FPlatformMisc::SetCellularPreference(Value)
```

<a id="sym-536492"></a>

## FAndroidPlatformBackgroundHttpManager::SetLimitedDataPreference

Plugins/Online/Android/AndroidFetchBackgroundDownload/Source/AndroidFetchBackgroundDownload/Private/AndroidPlatformBackgroundHttpManager.cpp, строка 266 · function

```
void FAndroidPlatformBackgroundHttpManager::SetLimitedDataPreference(int32 Value)
```

AST · строки 266–269

```
267 Пустое тело функции.
```

<a id="sym-536493"></a>

## FAndroidPlatformBackgroundHttpManager::ActivatePendingRequests

Plugins/Online/Android/AndroidFetchBackgroundDownload/Source/AndroidFetchBackgroundDownload/Private/AndroidPlatformBackgroundHttpManager.cpp, строка 271 · function

```
void FAndroidPlatformBackgroundHttpManager::ActivatePendingRequests()
```

AST · строки 271–522

```
273 Вызывает UE_LOGF(LogBackgroundHttpManager, VeryVerbose, "ActivatePendingRequests called")
275 Объявляет — const bool bForceRequeueFlagged = FPlatformAtomics::InterlockedExchange(&bShouldForceWorkerRequeue, false);
276 Объявляет — bool bForceActiveRequestsToRequeue = false;
277 Если (bForceRequeueFlagged)
279   Объявляет — FRWScopeLock ScopeLock(ActiveRequestLock, SLT_ReadOnly);
281   Объявляет — int32 ActiveRequestCount = ActiveRequests.Num();
282   Записывает в bForceActiveRequestsToRequeue значение (ActiveRequestCount > 0)
283   Вызывает UE_LOGF(LogBackgroundHttpManager, Display, "Found %d active requests to force requeue.", ActiveRequestCount)
287 Объявляет — bool bHasPendingRequests = false;
289 Объявляет — FRWScopeLock ScopeLock(PendingRequestLock, SLT_ReadOnly);
290 Записывает в bHasPendingRequests значение (PendingStartRequests.Num() > 0)
292 Вызывает UE_LOGF(LogBackgroundHttpManager, VeryVerbose, "bHasPendingRequests: %d", static_cast<int>(bHasPendingRequests))
297 Если (bHasPendingRequests || bForceActiveRequestsToRequeue)
299   Вызывает UE_CLOGF(bHasPendingRequests, LogBackgroundHttpManager, Display, "Found PendingRequests to activate")
300   Вызывает UE_CLOGF(bForceActiveRequestsToRequeue, LogBackgroundHttpManager, Display, "Forcing Found ActiveRequests to requeue")
303   Если (CVarStopOldJobBeforeStartingNew.GetValueOnAnyThread())
305     Объявляет — const auto IsRunningOpt = FUEWorkManagerNativeWrapper::CheckIfBackgroundWorkerIsRunning(BackgroundHTTPWorkID);
306     Если (!IsRunningOpt.IsSet())
308       Объявляет — static bool HasReportedCheckIfBackgroundWorkIsRunningFailing = false;
309       Если (!HasReportedCheckIfBackgroundWorkIsRunningFailing)
311         Записывает в HasReportedCheckIfBackgroundWorkIsRunningFailing значение true
312         Вызывает UE_LOGF(LogBackgroundHttpManager, Display, "Failed to check if background work ID is already, acting as if it returned false")
315     Иначе
315       Если (IsRunningOpt.GetValue())
317         Если (!JobStopData.IsSet())
320           Вызывает UE_LOGF(LogBackgroundHttpManager, Display, "Job with background workID %ls is already running, stopping it now.", *BackgroundHTTPWorkID)
321           Вызывает FUEWorkManagerNativeWrapper::CancelBackgroundWork(BackgroundHTTPWorkID)
322           Записывает в JobStopData значение FJobStopData{}
323           Завершает вызов без значения
325         Иначе
327           Объявляет — constexpr int MaxStopWaitTime = 30;
328           Объявляет — const float StoppedSecsAgo = JobStopData->GetWaitTimeInSeconds();
329           Если (StoppedSecsAgo < MaxStopWaitTime)
332             Объявляет — const int32 StoppedSecsAgoInt = static_cast<int32>(StoppedSecsAgo);
333             Если (JobStopData->LastReportedSecs != StoppedSecsAgoInt)
335               Записывает в JobStopData->LastReportedSecs значение StoppedSecsAgoInt
336               Вызывает UE_LOGF(LogBackgroundHttpManager, Display, "Job with background workID %ls has been stopping for %d secs now", *BackgroundHTTPWorkID, StoppedSecsAgoInt)
338             Завершает вызов без значения
340           Иначе
343             Вызывает UE_LOGF(LogBackgroundHttpManager, Warning, "Job with background workID %ls still not stopped after %d secs, continuing", *BackgroundHTTPWorkID, MaxStopWaitTime)
344             Вызывает JobStopData.Reset()
348       Иначе
348         Если (JobStopData.IsSet())
351           Вызывает UE_LOGF(LogBackgroundHttpManager, Display, "Job with background workID %ls stopped in %d secs", *BackgroundHTTPWorkID, static_cast<int32>(JobStopData->GetWaitTimeInSeconds()))
352           Вызывает JobStopData.Reset()
357   Вызывает FPlatformMisc::SetCellularPreference(CellularPreference)
359   Объявляет — const bool bIsOptional = false;
361   Объявляет — JNIEnv* Env = FAndroidApplication::GetJavaEnv();
363   Вызывает FAndroidPlatformBackgroundHttpManager::JavaInfo.Initialize()
365   Если (ensureAlwaysMsgf(Env, TEXT("Invalid JavaEnv! Can not activate any pending requests!")))
367     Объявляет — FScopedJavaObject<jobject> DescriptionArray = NewScopedJavaObject(Env, Env->CallStaticObjectMethod(FAndroidPlatformBackgroundHttpManager::JavaInfo.DownloadDescriptionClass, FAndroidPlatformBackgroundHttpManager::JavaInfo.CreateArrayStaticMethod));
368     Вызывает check(DescriptionArray)
370     Объявляет — jclass ArrayClass = Env->GetObjectClass(*DescriptionArray);
371     Вызывает CHECK_JNI_RESULT(ArrayClass)
373     Объявляет — jmethodID ArrayPutMethod = Env->GetMethodID(ArrayClass, "add", "(Ljava/lang/Object;)Z");
374     Вызывает CHECK_JNI_RESULT(ArrayPutMethod)
377     Объявляет — TArray<FAndroidBackgroundHttpRequestPtr> RequestsToSendToJavaLayer;
381     Объявляет — FRWScopeLock ScopeLock(PendingRequestLock, SLT_Write);
382     Перебор — for (FBackgroundHttpRequestPtr& Request : PendingStartRequests)
384       Объявляет — FAndroidBackgroundHttpRequestPtr AndroidRequest = StaticCastSharedPtr<FAndroidPlatformBackgroundHttpRequest>(Request);
385       Если (ensureAlwaysMsgf(AndroidRequest.IsValid(), TEXT("Unexpected illegal non-Android request in PendingStartRequests!")))
387         Вызывает RequestsToSendToJavaLayer.Add(AndroidRequest)
392     Вызывает PendingStartRequests.Empty()
394     Вызывает UE_LOGF(LogBackgroundHttpManager, Display, "Adding %d PendingStartRequests to RequestsToSendToJavaLayer", RequestsToSendToJavaLayer.Num())
401     Объявляет — FRWScopeLock ScopeLock(ActiveRequestLock, SLT_Write);
403     Вызывает UE_LOGF(LogBackgroundHttpManager, Display, "Adding %d currently ActiveRequests back to RequestsToSendToJavaLayer", ActiveRequests.Num())
405     Перебор — for (const FBackgroundHttpRequestPtr& Request : ActiveRequests)
407       Объявляет — FAndroidBackgroundHttpRequestPtr AndroidRequest = StaticCastSharedPtr<FAndroidPlatformBackgroundHttpRequest>(Request);
408       Если (ensureAlwaysMsgf(AndroidRequest.IsValid(), TEXT("Unexpected illegal non-Android request in ActiveRequests!")))
410         Вызывает RequestsToSendToJavaLayer.Add(AndroidRequest)
416     Вызывает ActiveRequests.Empty()
418     Перебор — for (FAndroidBackgroundHttpRequestPtr& AndroidRequest : RequestsToSendToJavaLayer)
420       Вызывает ActiveRequests.Add(AndroidRequest)
425     Записывает в NumCurrentlyActiveRequests значение ActiveRequests.Num()
426     Вызывает UE_LOGF(LogBackgroundHttpManager, VeryVerbose, "New ActiveRequests list size: %d", NumCurrentlyActiveRequests)
431     Вызывает UE_LOGF(LogBackgroundHttpManager, Display, "Adding %d requests to UEDownloadableWorker's DownloadDescription list for active work to be done.", RequestsToSendToJavaLayer.Num())
432     Перебор — for (FAndroidBackgroundHttpRequestPtr& Request : RequestsToSendToJavaLayer)
434       Объявляет — const FString RequestJSONString = Request->ToJSon();
435       Объявляет — FScopedJavaObject<jstring> JavaJSONString = FJavaHelper::ToJavaString(Env, RequestJSONString);
436       Объявляет — FScopedJavaObject<jobject> Description = NewScopedJavaObject(Env, Env->CallStaticObjectMethod(FAndroidPlatformBackgroundHttpManager::JavaInfo.DownloadDescriptionClass, FAndroidPlatformBackgroundHttpManager::JavaInfo.CreateDownloadDescriptionFromJsonMethod, *JavaJSONString));
437       Вызывает UE_LOGF(LogBackgroundHttpManager, VeryVerbose, "Generated JSON for request %ls. || %ls", *Request->GetRequestID(), *RequestJSONString)
439       Объявляет — bool bAddedRequestAsDescription = FJavaWrapper::CallBooleanMethod(Env, *DescriptionArray, ArrayPutMethod, *Description);
440       Если (!bAddedRequestAsDescription)
442         Вызывает ensureAlwaysMsgf(false, TEXT("Failed to create and add valid DownloadDescription for request %s"), *Request->GetRequestID())
444         Вызывает MarkUnderlyingJavaRequestAsCompleted(Request, false)
449     Объявляет — const FString FileNameForDownloadDescList = GetFullFileNameForDownloadDescriptionList();
450     Объявляет — FScopedJavaObject<jstring> JavaFileNameString = FJavaHelper::ToJavaString(Env, FileNameForDownloadDescList);
451     Объявляет — bool bDidWriteSucceed = Env->CallStaticBooleanMethod(FAndroidPlatformBackgroundHttpManager::JavaInfo.DownloadDescriptionClass, FAndroidPlatformBackgroundHttpManager::JavaInfo.WriteDownloadDescriptionListToFileMethod, *JavaFileNameString, *DescriptionArray);
453     Вызывает Env->CallStaticVoidMethod(FAndroidPlatformBackgroundHttpManager::JavaInfo.UEDownloadWorkerClass, FAndroidPlatformBackgroundHttpManager::JavaInfo.GameThreadIsActive)
455     Объявляет — bool bDidSuccessfullyScheduleWork = false;
459     Если (ensureAlwaysMsgf((bDidWriteSucceed), TEXT("Failed to create download description manifest for the WorkManager UEDownloadWorker. Can not schedule download work without the file as nothing will be downloaded!")))
461       Объявляет — FUEWorkManagerNativeWrapper::FWorkRequestParametersNative WorkParams;
462       Записывает в WorkParams.WorkerJavaClass значение FAndroidPlatformBackgroundHttpManager::JavaInfo.UEDownloadWorkerClass
464       Записывает в WorkParams.bRequireAnyInternet значение false
465       Записывает в WorkParams.bStartAsForegroundService значение true
468       Вызывает WorkParams.AddDataToWorkerParameters(FAndroidNativeDownloadWorkerParameterKeys::DOWNLOAD_DESCRIPTION_LIST_KEY, FileNameForDownloadDescList)
471       Вызывает WorkParams.AddDataToWorkerParameters(FAndroidNativeDownloadWorkerParameterKeys::DOWNLOAD_MAX_CONCURRENT_REQUESTS_KEY, MaxActiveDownloads)
473       Вызывает WorkParams.AddDataToWorkerParameters(FAndroidNativeDownloadWorkerParameterKeys::CELLULAR_HANDLE_KEY, CVarEnableCellularHandling.GetValueOnGameThread())
476       Вызывает WorkParams.AddDataToWorkerParameters(FAndroidNativeDownloadWorkerParameterKeys::NOTIFICATION_CONTENT_TITLE_KEY, AndroidBackgroundHTTPManagerDefaultLocalizedText.DefaultNotificationText_Title.GetText())
477       Вызывает WorkParams.AddDataToWorkerParameters(FAndroidNativeDownloadWorkerParameterKeys::NOTIFICATION_CONTENT_COMPLETE_TEXT_KEY, AndroidBackgroundHTTPManagerDefaultLocalizedText.DefaultNotificationText_Complete.GetText())
478       Вызывает WorkParams.AddDataToWorkerParameters(FAndroidNativeDownloadWorkerParameterKeys::NOTIFICATION_CONTENT_CANCEL_DOWNLOAD_TEXT_KEY, AndroidBackgroundHTTPManagerDefaultLocalizedText.DefaultNotificationText_Cancel.GetText())
479       Вызывает WorkParams.AddDataToWorkerParameters(FAndroidNativeDownloadWorkerParameterKeys::NOTIFICATION_CONTENT_NO_INTERNET_TEXT_KEY, AndroidBackgroundHTTPManagerDefaultLocalizedText.DefaultNotificationText_NoInternet.GetText())
480       Вызывает WorkParams.AddDataToWorkerParameters(FAndroidNativeDownloadWorkerParameterKeys::NOTIFICATION_CONTENT_AIRPLANE_MODE_TEXT_KEY, AndroidBackgroundHTTPManagerDefaultLocalizedText.DefaultNotificationText_AirplaneMode.GetText())
481       Вызывает WorkParams.AddDataToWorkerParameters(FAndroidNativeDownloadWorkerParameterKeys::NOTIFICATION_CONTENT_DATA_SAVER_ENABLED_TEXT_KEY, AndroidBackgroundHTTPManagerDefaultLocalizedText.DefaultNotificationText_DataSaverEnabled.GetText())
482       Вызывает WorkParams.AddDataToWorkerParameters(FAndroidNativeDownloadWorkerParameterKeys::NOTIFICATION_CONTENT_WAITING_FOR_CELLULAR_TEXT_KEY, AndroidBackgroundHTTPManagerDefaultLocalizedText.DefaultNotificationText_WaitingForCellular.GetText())
483       Вызывает WorkParams.AddDataToWorkerParameters(FAndroidNativeDownloadWorkerParameterKeys::NOTIFICATION_CONTENT_APPROVE_TEXT_KEY, AndroidBackgroundHTTPManagerDefaultLocalizedText.DefaultNotificationText_Approve.GetText())
486       Объявляет — FFormatNamedArguments Arguments;
487       Вызывает Arguments.Emplace(TEXT("DownloadPercent"), FText::FromString(TEXT("%3d%%")))
488       Объявляет — FText UpdatedContentText = FText::Format(AndroidBackgroundHTTPManagerDefaultLocalizedText.DefaultNotificationText_Content.GetText(), Arguments);
489       Вызывает WorkParams.AddDataToWorkerParameters(FAndroidNativeDownloadWorkerParameterKeys::NOTIFICATION_CONTENT_TEXT_KEY, UpdatedContentText)
491       Вызывает UE_LOGF(LogBackgroundHttpManager, Display, "Attempting to schedule UEDownloadableWorker for background work. DownloadDescriptionList FileName:%ls", *FileNameForDownloadDescList)
492       Записывает в bDidSuccessfullyScheduleWork значение FUEWorkManagerNativeWrapper::ScheduleBackgroundWork(BackgroundHTTPWorkID, WorkParams)
494     Иначе
496       Вызывает UE_LOGF(LogBackgroundHttpManager, Error, "Failed to write DownloadDescriptionList FileName:%ls", *FileNameForDownloadDescList)
499     Если (ensureAlwaysMsgf(bDidSuccessfullyScheduleWork, TEXT("Failure to schedule background download worker!")))
502       Вызывает FPlatformAtomics::InterlockedExchange(&bHasManagerScheduledBGWork, true)
505       Вызывает FPlatformAtomics::InterlockedExchange(&bHasPendingExpectedWorkStart, true)
508     Иначе
510       Вызывает UE_LOGF(LogBackgroundHttpManager, Error, "Failed to schedule background download worker!")
513       Перебор — for (FAndroidBackgroundHttpRequestPtr& Request : RequestsToSendToJavaLayer)
515         Вызывает MarkUnderlyingJavaRequestAsCompleted(Request, false)
521 Вызывает UE_LOGF(LogBackgroundHttpManager, VeryVerbose, "ActivatePendingRequests complete")
```

<a id="sym-536494"></a>

## FAndroidPlatformBackgroundHttpManager::HandleJavaWorkerReconciliation

Plugins/Online/Android/AndroidFetchBackgroundDownload/Source/AndroidFetchBackgroundDownload/Private/AndroidPlatformBackgroundHttpManager.cpp, строка 524 · function

```
void FAndroidPlatformBackgroundHttpManager::HandleJavaWorkerReconciliation()
```

AST · строки 524–548

```
528 Объявляет — const bool bWorkerHadTerminalFinishCopy = FPlatformAtomics::InterlockedExchange(&bWorkerHadTerminalFinish, false);
529 Объявляет — const bool bNewWorkerQueued = FPlatformAtomics::AtomicRead(&bHasPendingExpectedWorkStart);
530 Если (bWorkerHadTerminalFinishCopy && !bNewWorkerQueued)
533   Объявляет — const bool bShouldForceWorkerRequeueCopy = FPlatformAtomics::AtomicRead(&bShouldForceWorkerRequeue);
534   Если (!bShouldForceWorkerRequeueCopy)
536     Вызывает UE_LOGF(LogBackgroundHttpManager, Display, "Completing all still active requests with an error as our worker ended with a terminal state while it was still downloading...")
537     Вызывает ForceCompleteAllUnderlyingJavaActiveRequestsWithError()
539   Иначе
541     Вызывает UE_LOGF(LogBackgroundHttpManager, Display, "bWorkerHadTerminalFinish set but ignored as Worker is pending forced requeue")
544 Иначе
544   Если (bWorkerHadTerminalFinishCopy)
546     Вызывает UE_LOGF(LogBackgroundHttpManager, Display, "bWorkerHadTerminalFinish set but ignored as Worker is pending a new worker start")
```

<a id="sym-536495"></a>

## FAndroidPlatformBackgroundHttpManager::HandlePendingCompletes

Plugins/Online/Android/AndroidFetchBackgroundDownload/Source/AndroidFetchBackgroundDownload/Private/AndroidPlatformBackgroundHttpManager.cpp, строка 550 · function

```
void FAndroidPlatformBackgroundHttpManager::HandlePendingCompletes()
```

AST · строки 550–584

```
552 Объявляет — const bool bShouldProcessCompletes = FPlatformAtomics::InterlockedExchange(&bHasPendingCompletes, false);
553 Если (bShouldProcessCompletes)
555   Объявляет — TArray<FAndroidBackgroundHttpRequestPtr> RequestsToComplete;
558   Объявляет — FRWScopeLock ScopeLock(ActiveRequestLock, SLT_ReadOnly);
560   Перебор — for (const FBackgroundHttpRequestPtr& Request : ActiveRequests)
562     Объявляет — FAndroidBackgroundHttpRequestPtr AndroidRequest = StaticCastSharedPtr<FAndroidPlatformBackgroundHttpRequest>(Request);
563     Если (HasUnderlyingJavaCompletedRequest(AndroidRequest))
565       Вызывает RequestsToComplete.Add(MoveTemp(AndroidRequest))
571   Перебор — for (const FAndroidBackgroundHttpRequestPtr& Request : RequestsToComplete)
573     Вызывает Request->SendDownloadProgressUpdate()
575     Объявляет — FString ExistingFilePath;
576     Объявляет — int64 ExistingFileSize;
577     Объявляет — const bool bDoesCompleteFileExist = CheckForExistingCompletedDownload(Request, ExistingFilePath, ExistingFileSize);
579     Объявляет — EHttpResponseCodes::Type ResponseCodeToUse = bDoesCompleteFileExist ? EHttpResponseCodes::Ok : EHttpResponseCodes::Unknown;
580     Объявляет — FBackgroundHttpResponsePtr NewResponseWithExistingFile = FPlatformBackgroundHttp::ConstructBackgroundResponse(ResponseCodeToUse, ExistingFilePath);
581     Вызывает Request->CompleteWithExistingResponseData(NewResponseWithExistingFile)
```

<a id="sym-536496"></a>

## FAndroidPlatformBackgroundHttpManager::UpdateRequestProgress

Plugins/Online/Android/AndroidFetchBackgroundDownload/Source/AndroidFetchBackgroundDownload/Private/AndroidPlatformBackgroundHttpManager.cpp, строка 586 · function

```
void FAndroidPlatformBackgroundHttpManager::UpdateRequestProgress()
```

AST · строки 586–597

```
588 Объявляет — FRWScopeLock ScopeLock(ActiveRequestLock, SLT_ReadOnly);
589 Перебор — for (const FBackgroundHttpRequestPtr& Request : ActiveRequests)
591   Объявляет — FAndroidBackgroundHttpRequestPtr AndroidRequest = StaticCastSharedPtr<FAndroidPlatformBackgroundHttpRequest>(Request);
592   Если (ensureAlwaysMsgf(AndroidRequest.IsValid(), TEXT("Invalid request in Active Requests!")))
594     Вызывает AndroidRequest->SendDownloadProgressUpdate()
```

<a id="sym-536497"></a>

## FAndroidPlatformBackgroundHttpManager::FindRequestByDestinationLocation

Plugins/Online/Android/AndroidFetchBackgroundDownload/Source/AndroidFetchBackgroundDownload/Private/AndroidPlatformBackgroundHttpManager.cpp, строка 599 · function

```
FAndroidBackgroundHttpRequestPtr FAndroidPlatformBackgroundHttpManager::FindRequestByDestinationLocation(const FString & DestinationLocation)
```

AST · строки 599–612

```
601 Объявляет — FRWScopeLock ScopeLock(ActiveRequestLock, SLT_ReadOnly);
602 Перебор — for (const FBackgroundHttpRequestPtr& Request : ActiveRequests)
604   Объявляет — FAndroidBackgroundHttpRequestPtr AndroidRequest = StaticCastSharedPtr<FAndroidPlatformBackgroundHttpRequest>(Request);
605   Если (AndroidRequest->DestinationLocation.Equals(DestinationLocation))
607     Возвращает AndroidRequest
611 Возвращает nullptr
```

<a id="sym-536498"></a>

## FAndroidPlatformBackgroundHttpManager::PauseRequest

Plugins/Online/Android/AndroidFetchBackgroundDownload/Source/AndroidFetchBackgroundDownload/Private/AndroidPlatformBackgroundHttpManager.cpp, строка 614 · function

```
void FAndroidPlatformBackgroundHttpManager::PauseRequest(FBackgroundHttpRequestPtr Request)
```

AST · строки 614–642

```
616 Если (ensureAlwaysMsgf(IsInGameThread(), TEXT("Should only ever call PauseRequest from GameThread! Can not pause!")))
618   Вызывает UE_LOGF(LogBackgroundHttpManager, Verbose, "PauseRequest called on %ls", *Request->GetRequestID())
621   Объявляет — FAndroidBackgroundHttpRequestPtr AndroidRequest = StaticCastSharedPtr<FAndroidPlatformBackgroundHttpRequest>(Request);
622   Если (ensureAlwaysMsgf(AndroidRequest.IsValid(), TEXT("Invalid request in Active Requests!")))
624     Вызывает FPlatformAtomics::InterlockedExchange(&(AndroidRequest->bIsPaused), true)
628   Объявляет — const bool bIsThreadsafeToHandle = !FPlatformAtomics::InterlockedExchange(&bIsModifyingPauseList, true);
629   Если (bIsThreadsafeToHandle)
631     Вызывает RequestsToPauseByID_Java.Add(AndroidRequest->DestinationLocation)
633     Объявляет — const bool bSanityCheck = FPlatformAtomics::InterlockedExchange(&bIsModifyingPauseList, false);
634     Вызывает ensureAlwaysMsgf(bSanityCheck, TEXT("Error in bIsModifyingPauseList! Was false when we expected it to still be true from our lock!"))
637   Иначе
639     Вызывает RequestsToPauseByID_GT.Add(AndroidRequest->DestinationLocation)
```

<a id="sym-536499"></a>

## FAndroidPlatformBackgroundHttpManager::ResumeRequest

Plugins/Online/Android/AndroidFetchBackgroundDownload/Source/AndroidFetchBackgroundDownload/Private/AndroidPlatformBackgroundHttpManager.cpp, строка 644 · function

```
void FAndroidPlatformBackgroundHttpManager::ResumeRequest(FBackgroundHttpRequestPtr Request)
```

AST · строки 644–672

```
646 Если (ensureAlwaysMsgf(IsInGameThread(), TEXT("Should only ever call ResumeRequest from GameThread! Can not Resume!")))
648   Вызывает UE_LOGF(LogBackgroundHttpManager, Verbose, "ResumeRequest called on %ls", *Request->GetRequestID())
651   Объявляет — FAndroidBackgroundHttpRequestPtr AndroidRequest = StaticCastSharedPtr<FAndroidPlatformBackgroundHttpRequest>(Request);
652   Если (ensureAlwaysMsgf(AndroidRequest.IsValid(), TEXT("Invalid request in Active Requests!")))
654     Вызывает FPlatformAtomics::InterlockedExchange(&(AndroidRequest->bIsPaused), false)
658   Объявляет — const bool bIsThreadsafeToHandle = !FPlatformAtomics::InterlockedExchange(&bIsModifyingResumeList, true);
659   Если (bIsThreadsafeToHandle)
661     Вызывает RequestsToResumeByID_Java.Add(AndroidRequest->DestinationLocation)
663     Объявляет — const bool bSanityCheck = FPlatformAtomics::InterlockedExchange(&bIsModifyingResumeList, false);
664     Вызывает ensureAlwaysMsgf(bSanityCheck, TEXT("Error in bIsModifyingResumeList! Was false when we expected it to still be true from our lock!"))
667   Иначе
669     Вызывает RequestsToResumeByID_GT.Add(AndroidRequest->DestinationLocation)
```

<a id="sym-536500"></a>

## FAndroidPlatformBackgroundHttpManager::CancelRequest

Plugins/Online/Android/AndroidFetchBackgroundDownload/Source/AndroidFetchBackgroundDownload/Private/AndroidPlatformBackgroundHttpManager.cpp, строка 674 · function

```
void FAndroidPlatformBackgroundHttpManager::CancelRequest(FBackgroundHttpRequestPtr Request)
```

AST · строки 674–699

```
676 Если (ensureAlwaysMsgf(IsInGameThread(), TEXT("Should only ever call CancelRequest from GameThread! Can not Cancel!")))
678   Вызывает UE_LOGF(LogBackgroundHttpManager, Verbose, "CancelRequest called on %ls", *Request->GetRequestID())
681   Объявляет — FAndroidBackgroundHttpRequestPtr AndroidRequest = StaticCastSharedPtr<FAndroidPlatformBackgroundHttpRequest>(Request);
682   Вызывает RemoveRequest(AndroidRequest)
685   Объявляет — const bool bIsThreadsafeToHandle = !FPlatformAtomics::InterlockedExchange(&bIsModifyingCancelList, true);
686   Если (bIsThreadsafeToHandle)
688     Вызывает RequestsToCancelByID_Java.Add(AndroidRequest->DestinationLocation)
690     Объявляет — const bool bSanityCheck = FPlatformAtomics::InterlockedExchange(&bIsModifyingCancelList, false);
691     Вызывает ensureAlwaysMsgf(bSanityCheck, TEXT("Error in bIsModifyingCancelList! Was false when we expected it to still be true from our lock!"))
694   Иначе
696     Вызывает RequestsToCancelByID_GT.Add(AndroidRequest->DestinationLocation)
```

<a id="sym-536501"></a>

## FAndroidPlatformBackgroundHttpManager::HandleRequestsWaitingOnJavaThreadsafety

Plugins/Online/Android/AndroidFetchBackgroundDownload/Source/AndroidFetchBackgroundDownload/Private/AndroidPlatformBackgroundHttpManager.cpp, строка 701 · function

```
void FAndroidPlatformBackgroundHttpManager::HandleRequestsWaitingOnJavaThreadsafety()
```

AST · строки 701–756

```
704 Если (RequestsToPauseByID_GT.Num() > 0)
706   Объявляет — const bool bIsThreadsafeToHandle = !FPlatformAtomics::InterlockedExchange(&bIsModifyingPauseList, true);
707   Если (bIsThreadsafeToHandle)
709     Перебор — for (FString& DestinationLocation : RequestsToPauseByID_GT)
711       Вызывает RequestsToPauseByID_Java.Add(MoveTemp(DestinationLocation))
714     Вызывает RequestsToPauseByID_GT.Empty()
716     Объявляет — const bool bSanityCheck = FPlatformAtomics::InterlockedExchange(&bIsModifyingPauseList, false);
717     Вызывает ensureAlwaysMsgf(bSanityCheck, TEXT("Error in bIsModifyingPauseList! Was false when we expected it to still be true from our lock!"))
722 Если (RequestsToResumeByID_GT.Num() > 0)
724   Объявляет — const bool bIsThreadsafeToHandle = !FPlatformAtomics::InterlockedExchange(&bIsModifyingResumeList, true);
725   Если (bIsThreadsafeToHandle)
727     Перебор — for (FString& DestinationLocation : RequestsToResumeByID_GT)
729       Вызывает RequestsToResumeByID_Java.Add(MoveTemp(DestinationLocation))
732     Вызывает RequestsToResumeByID_GT.Empty()
734     Объявляет — const bool bSanityCheck = FPlatformAtomics::InterlockedExchange(&bIsModifyingResumeList, false);
735     Вызывает ensureAlwaysMsgf(bSanityCheck, TEXT("Error in bIsModifyingResumeList! Was false when we expected it to still be true from our lock!"))
740 Если (RequestsToCancelByID_GT.Num() > 0)
742   Объявляет — const bool bIsThreadsafeToHandle = !FPlatformAtomics::InterlockedExchange(&bIsModifyingCancelList, true);
743   Если (bIsThreadsafeToHandle)
745     Перебор — for (FString& DestinationLocation : RequestsToCancelByID_GT)
747       Вызывает RequestsToCancelByID_Java.Add(MoveTemp(DestinationLocation))
750     Вызывает RequestsToCancelByID_GT.Empty()
752     Объявляет — const bool bSanityCheck = FPlatformAtomics::InterlockedExchange(&bIsModifyingCancelList, false);
753     Вызывает ensureAlwaysMsgf(bSanityCheck, TEXT("Error in bIsModifyingCancelList! Was false when we expected it to still be true from our lock!"))
```

<a id="sym-536502"></a>

## FAndroidPlatformBackgroundHttpManager::GetFullFileNameForDownloadDescriptionList

Plugins/Online/Android/AndroidFetchBackgroundDownload/Source/AndroidFetchBackgroundDownload/Private/AndroidPlatformBackgroundHttpManager.cpp, строка 758 · function

```
const FString FAndroidPlatformBackgroundHttpManager::GetFullFileNameForDownloadDescriptionList() const
```

AST · строки 758–768

```
760 Объявляет — static const FString BASE_FILE_NAME = TEXT("DownloadDescriptionListJSON");
761 Объявляет — static const FString FILE_EXTENSION = TEXT(".ini");
763 Объявляет — static const FString RootBGTempDir = GetFileHashHelper()->GetTemporaryRootPath();
764 Объявляет — static const FString BGDownloadDescriptionFolder = FPaths::Combine(RootBGTempDir, TEXT("DownloadDescriptionJSONs"));
766 Объявляет — FString FileName = FString::Printf(TEXT("%s%s%s"), *BASE_FILE_NAME, *FGuid::NewGuid().ToString(), *FILE_EXTENSION);
767 Возвращает FPaths::Combine(BGDownloadDescriptionFolder, FileName)
```

<a id="sym-536503"></a>

## FAndroidPlatformBackgroundHttpManager::Java_OnDownloadProgress

Plugins/Online/Android/AndroidFetchBackgroundDownload/Source/AndroidFetchBackgroundDownload/Private/AndroidPlatformBackgroundHttpManager.cpp, строка 770 · function

```
void FAndroidPlatformBackgroundHttpManager::Java_OnDownloadProgress(jobject UnderlyingWorker,FString DestinationLocation,int64_t TotalBytesWritten,int64_t BytesWrittenSinceLastCall)
```

AST · строки 770–779

```
772 Вызывает UE_LOGF(LogBackgroundHttpManager, VeryVerbose, "Download Progress... DestinationLocation:%ls BytesWrittenSinceLastCall:%lld TotalBytesWritten:%lld", *DestinationLocation, BytesWrittenSinceLastCall, TotalBytesWritten)
774 Объявляет — FAndroidBackgroundHttpRequestPtr FoundRequest = FindRequestByDestinationLocation(DestinationLocation);
775 Если (FoundRequest.IsValid())
777   Вызывает FoundRequest->UpdateDownloadProgress(TotalBytesWritten, BytesWrittenSinceLastCall)
```

<a id="sym-536504"></a>

## FAndroidPlatformBackgroundHttpManager::Java_OnDownloadComplete

Plugins/Online/Android/AndroidFetchBackgroundDownload/Source/AndroidFetchBackgroundDownload/Private/AndroidPlatformBackgroundHttpManager.cpp, строка 781 · function

```
void FAndroidPlatformBackgroundHttpManager::Java_OnDownloadComplete(jobject UnderlyingWorker,FString DestinationLocation,bool bWasSuccess)
```

AST · строки 781–795

```
783 Вызывает UE_LOGF(LogBackgroundHttpManager, Log, "DownloadComplete... DestinationLocation:%ls bWasSuccess:%d", *DestinationLocation, (int)bWasSuccess)
786 Объявляет — FAndroidBackgroundHttpRequestPtr CompletedRequest = FindRequestByDestinationLocation(DestinationLocation);
787 Если (CompletedRequest.IsValid())
789   Вызывает MarkUnderlyingJavaRequestAsCompleted(CompletedRequest, bWasSuccess)
791 Иначе
793   Вызывает UE_LOGF(LogBackgroundHttpManager, Log, "Taking no action as DestinationLocation:%ls did not have a corresponding ActiveRequest", *DestinationLocation)
```

<a id="sym-536505"></a>

## FAndroidPlatformBackgroundHttpManager::Java_OnDownloadMetrics

Plugins/Online/Android/AndroidFetchBackgroundDownload/Source/AndroidFetchBackgroundDownload/Private/AndroidPlatformBackgroundHttpManager.cpp, строка 797 · function

```
void FAndroidPlatformBackgroundHttpManager::Java_OnDownloadMetrics(jobject UnderlyingWorker,FString DestinationLocation,int64_t TotalBytesDownloaded,int64_t DownloadDuration,int64_t DownloadStartTimeUTC,int64_t DownloadEndTimeUTC)
```

AST · строки 797–813

```
799 Вызывает UE_LOGF(LogBackgroundHttpManager, Log, "DownloadMetrics... DestinationLocation:%ls TotalBytesDownloaded:%ld DownloadDuration:%ld", *DestinationLocation, TotalBytesDownloaded, DownloadDuration)
801 Объявляет — FAndroidBackgroundHttpRequestPtr CompletedRequest = FindRequestByDestinationLocation(DestinationLocation);
802 Если (CompletedRequest.IsValid())
804   Объявляет — FBackgroundHttpRequestMetricsExtended MetricsExtended;
806   Записывает в MetricsExtended.TotalBytesDownloaded значение TotalBytesDownloaded
807   Записывает в MetricsExtended.DownloadDuration значение (float)((double)DownloadDuration / 1000.0f)
808   Записывает в MetricsExtended.FetchStartTimeUTC значение FDateTime::FromUnixTimestampDecimal((double)DownloadStartTimeUTC / 1000.0f)
809   Записывает в MetricsExtended.FetchEndTimeUTC значение FDateTime::FromUnixTimestampDecimal((double)DownloadEndTimeUTC / 1000.0f)
811   Вызывает CompletedRequest->NotifyRequestMetricsExtendedAvailable(MetricsExtended)
```

<a id="sym-536506"></a>

## FAndroidPlatformBackgroundHttpManager::MarkUnderlyingJavaRequestAsCompleted

Plugins/Online/Android/AndroidFetchBackgroundDownload/Source/AndroidFetchBackgroundDownload/Private/AndroidPlatformBackgroundHttpManager.cpp, строка 815 · function

```
void FAndroidPlatformBackgroundHttpManager::MarkUnderlyingJavaRequestAsCompleted(FBackgroundHttpRequestPtr Request,bool bSuccess)
```

AST · строки 815–822

```
817 Объявляет — FAndroidBackgroundHttpRequestPtr AndroidRequest = StaticCastSharedPtr<FAndroidPlatformBackgroundHttpRequest>(Request);
818 Если (ensureAlwaysMsgf((AndroidRequest.IsValid()), TEXT("Invalid Non-Android request!")))
820   Возвращает MarkUnderlyingJavaRequestAsCompleted(AndroidRequest, bSuccess)
```

<a id="sym-536507"></a>

## FAndroidPlatformBackgroundHttpManager::MarkUnderlyingJavaRequestAsCompleted

Plugins/Online/Android/AndroidFetchBackgroundDownload/Source/AndroidFetchBackgroundDownload/Private/AndroidPlatformBackgroundHttpManager.cpp, строка 824 · function

```
void FAndroidPlatformBackgroundHttpManager::MarkUnderlyingJavaRequestAsCompleted(FAndroidBackgroundHttpRequestPtr Request,bool bSuccess)
```

AST · строки 824–837

```
826 Если (Request.IsValid())
829   Вызывает FPlatformAtomics::InterlockedExchange(&(Request->bIsCompleted), true)
832   Вызывает FPlatformAtomics::InterlockedExchange(&bHasPendingCompletes, true)
835   Вызывает Request->NotifyNotificationObjectOfComplete(bSuccess ? EBackgroundHttpRequestCompletionResult::Success : EBackgroundHttpRequestCompletionResult::GenericError)
```

<a id="sym-536508"></a>

## FAndroidPlatformBackgroundHttpManager::HasUnderlyingJavaCompletedRequest

Plugins/Online/Android/AndroidFetchBackgroundDownload/Source/AndroidFetchBackgroundDownload/Private/AndroidPlatformBackgroundHttpManager.cpp, строка 839 · function

```
bool FAndroidPlatformBackgroundHttpManager::HasUnderlyingJavaCompletedRequest(FBackgroundHttpRequestPtr Request)
```

AST · строки 839–848

```
841 Объявляет — FAndroidBackgroundHttpRequestPtr AndroidRequest = StaticCastSharedPtr<FAndroidPlatformBackgroundHttpRequest>(Request);
842 Если (ensureAlwaysMsgf((AndroidRequest.IsValid()), TEXT("Invalid Non-Android request checked for completion! Returning false")))
844   Возвращает HasUnderlyingJavaCompletedRequest(AndroidRequest)
847 Возвращает false
```

<a id="sym-536509"></a>

## FAndroidPlatformBackgroundHttpManager::HasUnderlyingJavaCompletedRequest

Plugins/Online/Android/AndroidFetchBackgroundDownload/Source/AndroidFetchBackgroundDownload/Private/AndroidPlatformBackgroundHttpManager.cpp, строка 850 · function

```
bool FAndroidPlatformBackgroundHttpManager::HasUnderlyingJavaCompletedRequest(FAndroidBackgroundHttpRequestPtr Request)
```

AST · строки 850–858

```
852 Если (ensureAlwaysMsgf(Request.IsValid(), TEXT("Invalid request checked for completion! Returning false")))
854   Возвращает FPlatformAtomics::AtomicRead(&(Request->bIsCompleted))
857 Возвращает false
```

<a id="sym-536510"></a>

## FAndroidPlatformBackgroundHttpManager::Java_OnWorkerStart

Plugins/Online/Android/AndroidFetchBackgroundDownload/Source/AndroidFetchBackgroundDownload/Private/AndroidPlatformBackgroundHttpManager.cpp, строка 860 · function

```
void FAndroidPlatformBackgroundHttpManager::Java_OnWorkerStart(FString WorkID,jobject UnderlyingWorker)
```

AST · строки 860–877

```
862 Объявляет — const bool bShouldRespondToDelegate = FPlatformAtomics::AtomicRead(&bHasManagerScheduledBGWork);
863 Если (bShouldRespondToDelegate)
865   Вызывает UE_LOGF(LogBackgroundHttpManager, Log, "OnWorkerStart for %ls", *WorkID)
868   Вызывает FPlatformAtomics::InterlockedExchange(&bWorkerHadTerminalFinish, false)
871   Вызывает FPlatformAtomics::InterlockedExchange(&bHasPendingExpectedWorkStart, false)
875   Вызывает FPlatformAtomics::InterlockedExchange(&bShouldForceWorkerRequeue, false)
```

<a id="sym-536511"></a>

## FAndroidPlatformBackgroundHttpManager::Java_OnWorkerStop

Plugins/Online/Android/AndroidFetchBackgroundDownload/Source/AndroidFetchBackgroundDownload/Private/AndroidPlatformBackgroundHttpManager.cpp, строка 879 · function

```
void FAndroidPlatformBackgroundHttpManager::Java_OnWorkerStop(FString WorkID,jobject UnderlyingWorker)
```

AST · строки 879–906

```
881 Объявляет — const bool bShouldRespondToDelegate = FPlatformAtomics::AtomicRead(&bHasManagerScheduledBGWork);
882 Если (bShouldRespondToDelegate)
884   Вызывает UE_LOGF(LogBackgroundHttpManager, Log, "OnWorkerStop for %ls", *WorkID)
886   Объявляет — FUEWorkManagerNativeWrapper::EAndroidBackgroundWorkResult WorkResult = FUEWorkManagerNativeWrapper::GetWorkResultOnWorker(UnderlyingWorker);
887   Если (WorkResult == FUEWorkManagerNativeWrapper::EAndroidBackgroundWorkResult::NotSet)
891     Объявляет — bool bHasPendingStart = FPlatformAtomics::AtomicRead(&bHasPendingExpectedWorkStart);
892     Если (!bHasPendingStart)
894       Вызывает UE_LOGF(LogBackgroundHttpManager, Warning, "Worker forced to end unexpectidly. Setting bShouldForceWorkerRequeue to force a new worker with all existing and pending work")
895       Вызывает FPlatformAtomics::InterlockedExchange(&bShouldForceWorkerRequeue, true)
898   Иначе
898     Если (WorkResult != FUEWorkManagerNativeWrapper::EAndroidBackgroundWorkResult::Retry)
902       Вызывает UE_LOGF(LogBackgroundHttpManager, Log, "Worker Ended with Terminal Result for %ls", *WorkID)
903       Вызывает FPlatformAtomics::InterlockedExchange(&bWorkerHadTerminalFinish, true)
```

<a id="sym-536512"></a>

## FAndroidPlatformBackgroundHttpManager::Java_OnAllDownloadsComplete

Plugins/Online/Android/AndroidFetchBackgroundDownload/Source/AndroidFetchBackgroundDownload/Private/AndroidPlatformBackgroundHttpManager.cpp, строка 908 · function

```
void FAndroidPlatformBackgroundHttpManager::Java_OnAllDownloadsComplete(jobject UnderlyingWorker,bool bDidAllRequestsSucceed)
```

AST · строки 908–932

```
911 Объявляет — const bool bShouldRespondToDelegate = FPlatformAtomics::AtomicRead(&bHasManagerScheduledBGWork);
912 Если (bShouldRespondToDelegate)
914   Вызывает UE_LOGF(LogBackgroundHttpManager, Log, "OnAllDownloadComplete... bWasSuccess:%d", (int)bDidAllRequestsSucceed)
920   Если (bDidAllRequestsSucceed)
922     Вызывает FUEWorkManagerNativeWrapper::SetWorkResultOnWorker(UnderlyingWorker, FUEWorkManagerNativeWrapper::EAndroidBackgroundWorkResult::Success)
924   Иначе
926     Вызывает FUEWorkManagerNativeWrapper::SetWorkResultOnWorker(UnderlyingWorker, FUEWorkManagerNativeWrapper::EAndroidBackgroundWorkResult::Failure)
930   Вызывает FPlatformAtomics::InterlockedExchange(&bWorkerHadTerminalFinish, true)
```

<a id="sym-536513"></a>

## FAndroidPlatformBackgroundHttpManager::Java_OnTick

Plugins/Online/Android/AndroidFetchBackgroundDownload/Source/AndroidFetchBackgroundDownload/Private/AndroidPlatformBackgroundHttpManager.cpp, строка 936 · function

```
void FAndroidPlatformBackgroundHttpManager::Java_OnTick(JNIEnv * Env,jobject UnderlyingWorker)
```

AST · строки 936–1017

```
940 Объявляет — const bool bShouldRespondToDelegate = FPlatformAtomics::AtomicRead(&bHasManagerScheduledBGWork);
941 Если (bShouldRespondToDelegate)
944   Объявляет — const bool bIsOptional = false;
946   Если (ensureAlwaysMsgf((nullptr != Env), TEXT("Invalid JNIEnv for Java_OnTick!")))
948     Вызывает check(UnderlyingWorker)
951     Объявляет — jclass UnderlyingWorkerClass = Env->GetObjectClass(UnderlyingWorker);
952     Вызывает CHECK_JNI_RESULT(UnderlyingWorkerClass)
956     Объявляет — const bool bIsThreadsafeToHandle = !FPlatformAtomics::InterlockedExchange(&bIsModifyingPauseList, true);
957     Если (bIsThreadsafeToHandle)
960       Объявляет — jmethodID PauseMethod = Env->GetMethodID(UnderlyingWorkerClass, "PauseRequest", "(Ljava/lang/String;)V");
961       Вызывает CHECK_JNI_RESULT(PauseMethod)
963       Перебор — for (const FString& DestinationLocation : RequestsToPauseByID_Java)
965         Вызывает FJavaWrapper::CallVoidMethod(Env, UnderlyingWorker, PauseMethod, *FJavaHelper::ToJavaString(Env, DestinationLocation))
968       Вызывает RequestsToPauseByID_Java.Empty()
970       Объявляет — const bool bSanityCheck = FPlatformAtomics::InterlockedExchange(&bIsModifyingPauseList, false);
971       Вызывает ensureAlwaysMsgf(bSanityCheck, TEXT("Error in bIsModifyingPauseList! Was false when we expected it to still be true from our lock!"))
977     Объявляет — const bool bIsThreadsafeToHandle = !FPlatformAtomics::InterlockedExchange(&bIsModifyingResumeList, true);
978     Если (bIsThreadsafeToHandle)
981       Объявляет — jmethodID ResumeMethod = Env->GetMethodID(UnderlyingWorkerClass, "ResumeRequest", "(Ljava/lang/String;)V");
982       Вызывает CHECK_JNI_RESULT(ResumeMethod)
984       Перебор — for (const FString& DestinationLocation : RequestsToResumeByID_Java)
986         Вызывает FJavaWrapper::CallVoidMethod(Env, UnderlyingWorker, ResumeMethod, *FJavaHelper::ToJavaString(Env, DestinationLocation))
989       Вызывает RequestsToResumeByID_Java.Empty()
991       Объявляет — const bool bSanityCheck = FPlatformAtomics::InterlockedExchange(&bIsModifyingResumeList, false);
992       Вызывает ensureAlwaysMsgf(bSanityCheck, TEXT("Error in bIsModifyingResumeList! Was false when we expected it to still be true from our lock!"))
998     Объявляет — const bool bIsThreadsafeToHandle = !FPlatformAtomics::InterlockedExchange(&bIsModifyingCancelList, true);
999     Если (bIsThreadsafeToHandle)
1001       Объявляет — jmethodID CancelMethod = Env->GetMethodID(UnderlyingWorkerClass, "CancelRequest", "(Ljava/lang/String;)V");
1002       Вызывает CHECK_JNI_RESULT(CancelMethod)
1004       Перебор — for (const FString& DestinationLocation : RequestsToCancelByID_Java)
1006         Вызывает FJavaWrapper::CallVoidMethod(Env, UnderlyingWorker, CancelMethod, *FJavaHelper::ToJavaString(Env, DestinationLocation))
1009       Вызывает RequestsToCancelByID_Java.Empty()
1011       Объявляет — const bool bSanityCheck = FPlatformAtomics::InterlockedExchange(&bIsModifyingCancelList, false);
1012       Вызывает ensureAlwaysMsgf(bSanityCheck, TEXT("Error in bIsModifyingCancelList! Was false when we expected it to still be true from our lock!"))
```

<a id="sym-536514"></a>

## FAndroidPlatformBackgroundHttpManager::ForceCompleteAllUnderlyingJavaActiveRequestsWithError

Plugins/Online/Android/AndroidFetchBackgroundDownload/Source/AndroidFetchBackgroundDownload/Private/AndroidPlatformBackgroundHttpManager.cpp, строка 1019 · function

```
void FAndroidPlatformBackgroundHttpManager::ForceCompleteAllUnderlyingJavaActiveRequestsWithError()
```

AST · строки 1019–1032

```
1021 Объявляет — FRWScopeLock ScopeLock(ActiveRequestLock, SLT_ReadOnly);
1022 Перебор — for (const FBackgroundHttpRequestPtr& Request : ActiveRequests)
1024   Если (!HasUnderlyingJavaCompletedRequest(Request))
1026     Вызывает ensureAlwaysMsgf(false, TEXT("Request Still Active during forced error complete: %s"), *(Request->GetRequestID()))
1029     Вызывает MarkUnderlyingJavaRequestAsCompleted(Request, false)
```

<a id="sym-536515"></a>

## FAndroidPlatformBackgroundHttpManager::FJavaClassInfo::Initialize

Plugins/Online/Android/AndroidFetchBackgroundDownload/Source/AndroidFetchBackgroundDownload/Private/AndroidPlatformBackgroundHttpManager.cpp, строка 1034 · function

```
void FAndroidPlatformBackgroundHttpManager::FJavaClassInfo::Initialize()
```

Границы Ctags · строки 1034–1073

```
1037 Вызывает ensureAlwaysMsgf(IsInGameThread(), TEXT("Called from un-expected thread! Potential error in an implementation of background downloads!"))
1039 Если (!bHasInitialized)
1041   Объявляет — JNIEnv* Env = FAndroidApplication::GetJavaEnv();
1042   Если (ensureAlwaysMsgf(Env, TEXT("Invalid JNIEnv! Skipping Initialize!")))
1044     Записывает в bHasInitialized значение true
1046     Объявляет — const bool bIsOptional = false;
1050     Записывает в UEDownloadWorkerClass значение UE::Jni::Class<UE::Jni::Download::FUEDownloadWorker>
1051     Вызывает check(UEDownloadWorkerClass)
1053     Записывает в DownloadDescriptionClass значение FAndroidApplication::FindJavaClassGlobalRef("com/epicgames/unreal/download/datastructs/DownloadDescription")
1054     Вызывает check(DownloadDescriptionClass)
1059     Записывает в GameThreadIsActive значение FJavaWrapper::FindStaticMethod(Env, UEDownloadWorkerClass, "AndroidThunkJava_GameThreadIsActive", "()V", bIsOptional)
1065     Записывает в CreateArrayStaticMethod значение FJavaWrapper::FindStaticMethod(Env, DownloadDescriptionClass, "BuildDescriptionArray", "()Ljava/util/ArrayList;", bIsOptional)
1067     Записывает в WriteDownloadDescriptionListToFileMethod значение FJavaWrapper::FindStaticMethod(Env, DownloadDescriptionClass, "WriteDownloadDescriptionListToFile", "(Ljava/lang/String;Ljava/util/ArrayList;)Z", bIsOptional)
1069     Записывает в CreateDownloadDescriptionFromJsonMethod значение FJavaWrapper::FindStaticMethod(Env, DownloadDescriptionClass, "FromJSON", "(Ljava/lang/String;)Lcom/epicgames/unreal/download/datastructs/DownloadDescription;", bIsOptional)
```

<a id="sym-536516"></a>

## FAndroidPlatformBackgroundHttpManager::GetAndroidBackgroundDownloadConfigRulesSetting

Plugins/Online/Android/AndroidFetchBackgroundDownload/Source/AndroidFetchBackgroundDownload/Private/AndroidPlatformBackgroundHttpManager.cpp, строка 1075 · function

```
FAndroidPlatformBackgroundHttpManager::EAndroidBackgroundDownloadConfigRulesSetting FAndroidPlatformBackgroundHttpManager::GetAndroidBackgroundDownloadConfigRulesSetting()
```

AST · строки 1075–1084

```
1077 Объявляет — const FString* SettingStringValue = FPlatformMisc::GetConfigRulesVariable(AndroidBackgroundDownloadConfigRulesSettingKey);
1078 Если (nullptr == SettingStringValue)
1080   Возвращает EAndroidBackgroundDownloadConfigRulesSetting::Unknown
1083 Возвращает LexParseString(SettingStringValue)
```

<a id="sym-536517"></a>

## FAndroidPlatformBackgroundHttpManager::LexToString

Plugins/Online/Android/AndroidFetchBackgroundDownload/Source/AndroidFetchBackgroundDownload/Private/AndroidPlatformBackgroundHttpManager.cpp, строка 1086 · function

```
const FString FAndroidPlatformBackgroundHttpManager::LexToString(EAndroidBackgroundDownloadConfigRulesSetting Setting)
```

AST · строки 1086–1104

```
1088 Выбор ветви — switch (Setting)
1090   Ветка EAndroidBackgroundDownloadConfigRulesSetting::Unknown
1091     Возвращает TEXT("Unknown")
1092   Ветка EAndroidBackgroundDownloadConfigRulesSetting::Enabled
1093     Возвращает TEXT("Enabled")
1094   Ветка EAndroidBackgroundDownloadConfigRulesSetting::Disabled
1095     Возвращает TEXT("Disabled")
1096   Ветка EAndroidBackgroundDownloadConfigRulesSetting::Count
1097     Возвращает TEXT("Count")
1100 Операция — static_assert(int(EAndroidBackgroundDownloadConfigRulesSetting::Count) == 3, "Added value to EAndroidBackgroundDownloadConfigRulesSetting without updating LexToString");
1102 Вызывает ensureAlwaysMsgf(false, TEXT("Missing implementation in EAndroidBackgroundDownloadConfigRulesSetting LexToString!"))
1103 Возвращает TEXT("Unknown")
```

<a id="sym-536518"></a>

## FAndroidPlatformBackgroundHttpManager::LexParseString

Plugins/Online/Android/AndroidFetchBackgroundDownload/Source/AndroidFetchBackgroundDownload/Private/AndroidPlatformBackgroundHttpManager.cpp, строка 1106 · function

```
FAndroidPlatformBackgroundHttpManager::EAndroidBackgroundDownloadConfigRulesSetting FAndroidPlatformBackgroundHttpManager::LexParseString(const FString * Setting)
```

AST · строки 1106–1129

```
1108 Если ((nullptr == Setting) || (Setting->IsEmpty()) || (Setting->Equals(LexToString(EAndroidBackgroundDownloadConfigRulesSetting::Unknown), ESearchCase::IgnoreCase)))
1110   Возвращает EAndroidBackgroundDownloadConfigRulesSetting::Unknown
1112 Иначе
1112   Если (Setting->Equals(LexToString(EAndroidBackgroundDownloadConfigRulesSetting::Enabled), ESearchCase::IgnoreCase))
1114     Возвращает EAndroidBackgroundDownloadConfigRulesSetting::Enabled
1116   Иначе
1116     Если (Setting->Equals(LexToString(EAndroidBackgroundDownloadConfigRulesSetting::Disabled), ESearchCase::IgnoreCase))
1118       Возвращает EAndroidBackgroundDownloadConfigRulesSetting::Disabled
1120     Иначе
1120       Если (Setting->Equals(LexToString(EAndroidBackgroundDownloadConfigRulesSetting::Count), ESearchCase::IgnoreCase))
1122         Возвращает EAndroidBackgroundDownloadConfigRulesSetting::Count
1125 Операция — static_assert(int(EAndroidBackgroundDownloadConfigRulesSetting::Count) == 3, "Added value to EAndroidBackgroundDownloadConfigRulesSetting without updating LexParseString");
1127 Вызывает ensureAlwaysMsgf(false, TEXT("Missing implementation in EAndroidBackgroundDownloadConfigRulesSetting LexParseString!"))
1128 Возвращает EAndroidBackgroundDownloadConfigRulesSetting::Unknown
```

<a id="sym-536519"></a>

## FAndroidPlatformBackgroundHttpManager::FAndroidBackgroundHTTPManagerDefaultLocalizedText::FAndroidBackgroundHTTPManagerDefaultLocalizedText::FAndroidBackgroundHTTPManagerDefaultLocalizedText

Plugins/Online/Android/AndroidFetchBackgroundDownload/Source/AndroidFetchBackgroundDownload/Private/AndroidPlatformBackgroundHttpManager.cpp, строка 1131 · function

```
FAndroidPlatformBackgroundHttpManager::FAndroidBackgroundHTTPManagerDefaultLocalizedText::FAndroidBackgroundHTTPManagerDefaultLocalizedText::FAndroidBackgroundHTTPManagerDefaultLocalizedText()
```

Границы Ctags · строки 1131–1142

```
1141 Пустое тело функции.
```

<a id="sym-536520"></a>

## FAndroidPlatformBackgroundHttpManager::FAndroidBackgroundHTTPManagerDefaultLocalizedText::InitFromIniSettings

Plugins/Online/Android/AndroidFetchBackgroundDownload/Source/AndroidFetchBackgroundDownload/Private/AndroidPlatformBackgroundHttpManager.cpp, строка 1144 · function

```
void FAndroidPlatformBackgroundHttpManager::FAndroidBackgroundHTTPManagerDefaultLocalizedText::InitFromIniSettings(const FString & ConfigFileName)
```

Границы Ctags · строки 1144–1227

```
1146 Если (ensureAlwaysMsgf(GConfig, TEXT("Invalid GConfig, can not load default localization strings for this manager!")))
1148   Объявляет — FConfigFile* Config = GConfig->FindConfigFileWithBaseName(*ConfigFileName);
1149   Если (ensureAlwaysMsgf(Config, TEXT("Unable to find .ini file for %s. Can not load localized text for this manager!"), *ConfigFileName))
1151     Объявляет — const FString TextConfigSection = TEXT("AndroidBackgroundHTTP.DefaultTextLoc");
1155     Объявляет — TArray<FString> TitleTextStrings;
1156     Вызывает Config->GetArray(*TextConfigSection, TEXT("DefaultNotificationText_Title"), TitleTextStrings)
1157     Вызывает ParsePolyglotTextItem(DefaultNotificationText_Title, TEXT("Notification.Title"),TitleTextStrings)
1162     Объявляет — TArray<FString> ContentTextStrings;
1163     Вызывает Config->GetArray(*TextConfigSection, TEXT("DefaultNotificationText_Content"), ContentTextStrings)
1164     Вызывает ParsePolyglotTextItem(DefaultNotificationText_Content, TEXT("Notification.ContentText"), ContentTextStrings)
1169     Объявляет — TArray<FString> CompleteTextStrings;
1170     Вызывает Config->GetArray(*TextConfigSection, TEXT("DefaultNotificationText_Complete"), CompleteTextStrings)
1171     Вызывает ParsePolyglotTextItem(DefaultNotificationText_Complete, TEXT("Notification.CompletedContentText"), CompleteTextStrings)
1176     Объявляет — TArray<FString> CancelTextStrings;
1177     Вызывает Config->GetArray(*TextConfigSection, TEXT("DefaultNotificationText_Cancel"), CancelTextStrings)
1178     Вызывает ParsePolyglotTextItem(DefaultNotificationText_Cancel, TEXT("Notification.CancelText"), CancelTextStrings)
1183     Объявляет — TArray<FString> NoInternetTextStrings;
1184     Вызывает Config->GetArray(*TextConfigSection, TEXT("DefaultNotificationText_NoInternet"), NoInternetTextStrings)
1185     Вызывает ParsePolyglotTextItem(DefaultNotificationText_NoInternet, TEXT("Notification.NoInternetText"), NoInternetTextStrings)
1190     Объявляет — TArray<FString> AirplaneModeTextStrings;
1191     Вызывает Config->GetArray(*TextConfigSection, TEXT("DefaultNotificationText_AirplaneMode"), AirplaneModeTextStrings)
1192     Вызывает ParsePolyglotTextItem(DefaultNotificationText_AirplaneMode, TEXT("Notification.AirplaneModeText"), AirplaneModeTextStrings)
1197     Объявляет — TArray<FString> DataSaverEnabledTextStrings;
1198     Вызывает Config->GetArray(*TextConfigSection, TEXT("DefaultNotificationText_DataSaverEnabled"), DataSaverEnabledTextStrings)
1199     Вызывает ParsePolyglotTextItem(DefaultNotificationText_DataSaverEnabled, TEXT("Notification.DataSaverEnabledText"), DataSaverEnabledTextStrings)
1204     Объявляет — TArray<FString> WaitingForCellularTextStrings;
1205     Вызывает Config->GetArray(*TextConfigSection, TEXT("DefaultNotificationText_WaitingForCellular"), WaitingForCellularTextStrings)
1206     Вызывает ParsePolyglotTextItem(DefaultNotificationText_WaitingForCellular, TEXT("Notification.WaitingForCellularText"), WaitingForCellularTextStrings)
1211     Объявляет — TArray<FString> ApproveTextStrings;
1212     Вызывает Config->GetArray(*TextConfigSection, TEXT("DefaultNotificationText_Approve"), ApproveTextStrings)
1213     Вызывает ParsePolyglotTextItem(DefaultNotificationText_Approve, TEXT("Notification.ApproveText"), ApproveTextStrings)
1220 Вызывает ForceValidPolyglotText(DefaultNotificationText_Title, TEXT("DefaultNotificationText_Title"))
1221 Вызывает ForceValidPolyglotText(DefaultNotificationText_Content, TEXT("DefaultNotificationText_Content"))
1222 Вызывает ForceValidPolyglotText(DefaultNotificationText_Complete, TEXT("DefaultNotificationText_Complete"))
1223 Вызывает ForceValidPolyglotText(DefaultNotificationText_Cancel, TEXT("DefaultNotificationText_Cancel"))
1224 Вызывает ForceValidPolyglotText(DefaultNotificationText_NoInternet, TEXT("DefaultNotificationText_NoInternet"))
1225 Вызывает ForceValidPolyglotText(DefaultNotificationText_WaitingForCellular, TEXT("DefaultNotificationText_WaitingForCellular"))
1226 Вызывает ForceValidPolyglotText(DefaultNotificationText_Approve, TEXT("DefaultNotificationText_Approve"))
```

<a id="sym-536521"></a>

## FAndroidPlatformBackgroundHttpManager::FAndroidBackgroundHTTPManagerDefaultLocalizedText::ForceValidPolyglotText

Plugins/Online/Android/AndroidFetchBackgroundDownload/Source/AndroidFetchBackgroundDownload/Private/AndroidPlatformBackgroundHttpManager.cpp, строка 1229 · function

```
void FAndroidPlatformBackgroundHttpManager::FAndroidBackgroundHTTPManagerDefaultLocalizedText::ForceValidPolyglotText(FPolyglotTextData & TextDataOut,const FString & DebugPolyglotTextName)
```

Границы Ctags · строки 1229–1236

```
1231 Объявляет — FText FailureReason;
1232 Если (!ensureAlwaysMsgf(TextDataOut.IsValid(&FailureReason), TEXT("Invalid .ini settings for %s! Invalid localization found! FailureReason: %s"), *DebugPolyglotTextName, *(FailureReason.ToString())))
1234   Записывает в TextDataOut значение FPolyglotTextData(ELocalizedTextSourceCategory::Engine, TEXT("AndroidBackgroundHttpManager"), TEXT("InvalidPolyglotLocString"), TEXT("InvalidParse"), TEXT("en"))
```

<a id="sym-536522"></a>

## FAndroidPlatformBackgroundHttpManager::FAndroidBackgroundHTTPManagerDefaultLocalizedText::ParsePolyglotTextItem

Plugins/Online/Android/AndroidFetchBackgroundDownload/Source/AndroidFetchBackgroundDownload/Private/AndroidPlatformBackgroundHttpManager.cpp, строка 1238 · function

```
void FAndroidPlatformBackgroundHttpManager::FAndroidBackgroundHTTPManagerDefaultLocalizedText::ParsePolyglotTextItem(FPolyglotTextData & TextDataOut,const FString & LocKey,TArray<FString> & TextEntryList)
```

Границы Ctags · строки 1238–1283

```
1240 Вызывает TextDataOut.ClearLocalizedStrings()
1243 Вызывает TextDataOut.SetCategory(ELocalizedTextSourceCategory::Engine)
1244 Вызывает TextDataOut.SetIdentity(TEXT("AndroidBackgroundHttpManager"), LocKey)
1245 Вызывает TextDataOut.SetNativeCulture(TEXT("en"))
1250 Перебор — for (FString& Entry : TextEntryList)
1253   Вызывает Entry.TrimStartAndEndInline()
1254   Вызывает Entry.RemoveFromStart("(")
1255   Вызывает Entry.RemoveFromEnd(")")
1258   Объявляет — TArray<FString> TextCompontents;
1259   Вызывает Entry.ParseIntoArray(TextCompontents, TEXT(","), true)
1262   Если (ensureAlwaysMsgf((TextCompontents.Num() == 2), TEXT("Invalid entry in .ini file for %s! Expected Format is (\"CultureString\",\"TranslatedString\") . Found: %s"), *LocKey, *Entry))
1264     Объявляет — FString CultureString;
1265     Объявляет — FString TranslatedString;
1266     Вызывает FParse::QuotedString(*TextCompontents[0], CultureString)
1267     Вызывает FParse::QuotedString(*TextCompontents[1], TranslatedString)
1269     Объявляет — const bool bParsedSuccessfully = (!CultureString.IsEmpty() && !TranslatedString.IsEmpty());
1270     Если (ensureAlwaysMsgf(bParsedSuccessfully, TEXT("Invalid entry for %s. Entry: %s"), *LocKey, *Entry))
1272       Если (CultureString.Equals("native"))
1274         Вызывает TextDataOut.SetNativeString(TranslatedString)
1276       Иначе
1278         Вызывает TextDataOut.AddLocalizedString(CultureString, TranslatedString)
```

<a id="sym-536523"></a>

## FAndroidPlatformBackgroundHttpManager::OnNetworkConnectionChanged

Plugins/Online/Android/AndroidFetchBackgroundDownload/Source/AndroidFetchBackgroundDownload/Private/AndroidPlatformBackgroundHttpManager.cpp, строка 1285 · function

```
void FAndroidPlatformBackgroundHttpManager::OnNetworkConnectionChanged(ENetworkConnectionType ConnectionType)
```

AST · строки 1285–1301

```
1287 Объявляет — bool bNewNetworkConnected = GetNetworkConnected();
1289 Если (bNewNetworkConnected != bNetworkConnected)
1291   Записывает в bNetworkConnected значение bNewNetworkConnected
1293   Вызывает UE_LOGF(LogBackgroundHttpManager, Display, "Flagging worker for requeue due to network connection re-establishing.")
1296   Если (ConnectionType != ENetworkConnectionType::None)
1298     Вызывает FPlatformAtomics::InterlockedExchange(&bShouldForceWorkerRequeue, true)
```

<a id="sym-536524"></a>

## UE::Jni::Download::FUEDownloadWorker::nativeAndroidBackgroundDownloadOnWorkerStart

Plugins/Online/Android/AndroidFetchBackgroundDownload/Source/AndroidFetchBackgroundDownload/Private/AndroidPlatformBackgroundHttpManager.cpp, строка 1307 · function

```
void JNICALL UE::Jni::Download::FUEDownloadWorker::nativeAndroidBackgroundDownloadOnWorkerStart(JNIEnv * jenv,jobject thiz,jstring WorkID)
```

Границы Ctags · строки 1307–1317

```
1309 Объявляет — const FString UEWorkID = FJavaHelper::FStringFromParam(jenv, WorkID);
1311 Объявляет — const bool bIsMatchingWorkID = UEWorkID.Equals(FAndroidPlatformBackgroundHttpManager::BackgroundHTTPWorkID, ESearchCase::IgnoreCase);
1312 Если (ensureAlwaysMsgf(bIsMatchingWorkID, TEXT("Unexpected WorkID %s sent back in OnWorkerStart! Ignoring un-related worker!"), *UEWorkID))
1314   Вызывает UE_LOGF(LogBackgroundHttpManager, Display, "Called OnWorkerStart for %ls", *UEWorkID)
1315   Вызывает FAndroidBackgroundDownloadDelegates::AndroidBackgroundDownload_OnWorkerStart.ExecuteIfBound(UEWorkID, thiz)
```

<a id="sym-536525"></a>

## UE::Jni::Download::FUEDownloadWorker::nativeAndroidBackgroundDownloadOnWorkerStop

Plugins/Online/Android/AndroidFetchBackgroundDownload/Source/AndroidFetchBackgroundDownload/Private/AndroidPlatformBackgroundHttpManager.cpp, строка 1319 · function

```
void JNICALL UE::Jni::Download::FUEDownloadWorker::nativeAndroidBackgroundDownloadOnWorkerStop(JNIEnv * jenv,jobject thiz,jstring WorkID)
```

Границы Ctags · строки 1319–1329

```
1321 Объявляет — FString UEWorkID = FJavaHelper::FStringFromParam(jenv, WorkID);
1323 Объявляет — const bool bIsMatchingWorkID = UEWorkID.Equals(FAndroidPlatformBackgroundHttpManager::BackgroundHTTPWorkID, ESearchCase::IgnoreCase);
1324 Если (ensureAlwaysMsgf(bIsMatchingWorkID, TEXT("Unexpected WorkID %s sent back in OnWorkerStop! Ignoring un-related worker!"), *UEWorkID))
1326   Вызывает UE_LOGF(LogBackgroundHttpManager, Display, "Called OnWorkerStop for %ls", *UEWorkID)
1327   Вызывает FAndroidBackgroundDownloadDelegates::AndroidBackgroundDownload_OnWorkerStop.ExecuteIfBound(UEWorkID, thiz)
```

<a id="sym-536526"></a>

## UE::Jni::Download::FUEDownloadWorker::nativeAndroidBackgroundDownloadOnProgress

Plugins/Online/Android/AndroidFetchBackgroundDownload/Source/AndroidFetchBackgroundDownload/Private/AndroidPlatformBackgroundHttpManager.cpp, строка 1331 · function

```
void JNICALL UE::Jni::Download::FUEDownloadWorker::nativeAndroidBackgroundDownloadOnProgress(JNIEnv * jenv,jobject thiz,jstring TaskID,jlong TotalBytesWritten,jlong BytesWrittenSinceLastCall)
```

Границы Ctags · строки 1331–1338

```
1333 Объявляет — FString DestinationLocation = FJavaHelper::FStringFromParam(jenv, TaskID);
1334 Объявляет — int64_t ConvertedTotalBytesWritten = static_cast<uint64_t>(TotalBytesWritten);
1335 Объявляет — int64_t ConvertedBytesWrittenSinceLastCall = static_cast<uint64_t>(BytesWrittenSinceLastCall);
1337 Вызывает FAndroidBackgroundDownloadDelegates::AndroidBackgroundDownload_OnProgress.ExecuteIfBound(thiz, MoveTemp(DestinationLocation), ConvertedTotalBytesWritten, ConvertedBytesWrittenSinceLastCall)
```

<a id="sym-536527"></a>

## UE::Jni::Download::FUEDownloadWorker::nativeAndroidBackgroundDownloadOnComplete

Plugins/Online/Android/AndroidFetchBackgroundDownload/Source/AndroidFetchBackgroundDownload/Private/AndroidPlatformBackgroundHttpManager.cpp, строка 1340 · function

```
void JNICALL UE::Jni::Download::FUEDownloadWorker::nativeAndroidBackgroundDownloadOnComplete(JNIEnv * jenv,jobject thiz,jstring TaskID,jboolean bWasSuccess)
```

Границы Ctags · строки 1340–1346

```
1342 Объявляет — FString DestinationLocation = FJavaHelper::FStringFromParam(jenv, TaskID);
1343 Объявляет — bool ConvertedbWasSuccess = static_cast<bool>(bWasSuccess);
1345 Вызывает FAndroidBackgroundDownloadDelegates::AndroidBackgroundDownload_OnComplete.ExecuteIfBound(thiz, MoveTemp(DestinationLocation), ConvertedbWasSuccess)
```

<a id="sym-536528"></a>

## UE::Jni::Download::FUEDownloadWorker::nativeAndroidBackgroundDownloadOnMetrics

Plugins/Online/Android/AndroidFetchBackgroundDownload/Source/AndroidFetchBackgroundDownload/Private/AndroidPlatformBackgroundHttpManager.cpp, строка 1348 · function

```
void JNICALL UE::Jni::Download::FUEDownloadWorker::nativeAndroidBackgroundDownloadOnMetrics(JNIEnv * jenv,jobject thiz,jstring TaskID,jlong TotalBytesDownloaded,jlong DownloadDuration,jlong DownloadStartTimeUTC,jlong DownloadEndTimeUTC)
```

Границы Ctags · строки 1348–1357

```
1350 Объявляет — FString DestinationLocation = FJavaHelper::FStringFromParam(jenv, TaskID);
1351 Объявляет — int64_t ConvertedTotalBytesDownloaded = static_cast<uint64_t>(TotalBytesDownloaded);
1352 Объявляет — int64_t ConvertedDownloadDuration = static_cast<uint64_t>(DownloadDuration);
1353 Объявляет — int64_t ConvertedDownloadStartTimeUTC = static_cast<uint64_t>(DownloadStartTimeUTC);
1354 Объявляет — int64_t ConvertedDownloadEndTimeUTC = static_cast<uint64_t>(DownloadEndTimeUTC);
1356 Вызывает FAndroidBackgroundDownloadDelegates::AndroidBackgroundDownload_OnMetrics.ExecuteIfBound(thiz, MoveTemp(DestinationLocation), ConvertedTotalBytesDownloaded, ConvertedDownloadDuration, ConvertedDownloadStartTimeUTC, ConvertedDownloadEndTimeUTC)
```

<a id="sym-536529"></a>

## UE::Jni::Download::FUEDownloadWorker::nativeAndroidBackgroundDownloadOnAllComplete

Plugins/Online/Android/AndroidFetchBackgroundDownload/Source/AndroidFetchBackgroundDownload/Private/AndroidPlatformBackgroundHttpManager.cpp, строка 1359 · function

```
void JNICALL UE::Jni::Download::FUEDownloadWorker::nativeAndroidBackgroundDownloadOnAllComplete(JNIEnv * jenv,jobject thiz,jboolean bDidAllRequestsSucceed)
```

Границы Ctags · строки 1359–1363

```
1361 Объявляет — bool ConvertedbDidAllRequestsSucceed = static_cast<bool>(bDidAllRequestsSucceed);
1362 Вызывает FAndroidBackgroundDownloadDelegates::AndroidBackgroundDownload_OnAllComplete.ExecuteIfBound(thiz, bDidAllRequestsSucceed)
```

<a id="sym-536530"></a>

## UE::Jni::Download::FUEDownloadWorker::nativeAndroidBackgroundDownloadOnTick

Plugins/Online/Android/AndroidFetchBackgroundDownload/Source/AndroidFetchBackgroundDownload/Private/AndroidPlatformBackgroundHttpManager.cpp, строка 1365 · function

```
void JNICALL UE::Jni::Download::FUEDownloadWorker::nativeAndroidBackgroundDownloadOnTick(JNIEnv * jenv,jobject thiz)
```

Передаёт управление FAndroidBackgroundDownloadDelegates::AndroidBackgroundDownload_OnTickWorkerThread.ExecuteIfBound с аргументами jenv, thiz. Сам вызов записан как отдельная инструкция.

Границы Ctags · строки 1365–1368

```
1367 Вызывает FAndroidBackgroundDownloadDelegates::AndroidBackgroundDownload_OnTickWorkerThread.ExecuteIfBound(jenv, thiz)
```

<a id="sym-536531"></a>

## FAndroidPlatformBackgroundHttpModularFeatureWrapper::Initialize

Plugins/Online/Android/AndroidFetchBackgroundDownload/Source/AndroidFetchBackgroundDownload/Private/AndroidPlatformBackgroundHttpModularFeatureWrapper.cpp, строка 11 · function

```
void FAndroidPlatformBackgroundHttpModularFeatureWrapper::Initialize()
```

Передаёт управление FAndroidFetchPlatformBackgroundHttp::Initialize без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 11–14

```
13 Вызывает FAndroidFetchPlatformBackgroundHttp::Initialize()
```

<a id="sym-536532"></a>

## FAndroidPlatformBackgroundHttpModularFeatureWrapper::Shutdown

Plugins/Online/Android/AndroidFetchBackgroundDownload/Source/AndroidFetchBackgroundDownload/Private/AndroidPlatformBackgroundHttpModularFeatureWrapper.cpp, строка 16 · function

```
void FAndroidPlatformBackgroundHttpModularFeatureWrapper::Shutdown()
```

Передаёт управление FAndroidFetchPlatformBackgroundHttp::Shutdown без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 16–19

```
18 Вызывает FAndroidFetchPlatformBackgroundHttp::Shutdown()
```

<a id="sym-536533"></a>

## FAndroidPlatformBackgroundHttpModularFeatureWrapper::CreatePlatformBackgroundHttpManager

Plugins/Online/Android/AndroidFetchBackgroundDownload/Source/AndroidFetchBackgroundDownload/Private/AndroidPlatformBackgroundHttpModularFeatureWrapper.cpp, строка 21 · function

```
FBackgroundHttpManagerPtr FAndroidPlatformBackgroundHttpModularFeatureWrapper::CreatePlatformBackgroundHttpManager()
```

Возвращает результат FAndroidFetchPlatformBackgroundHttp::CreatePlatformBackgroundHttpManager без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 21–24

```
23 Возвращает FAndroidFetchPlatformBackgroundHttp::CreatePlatformBackgroundHttpManager()
```

<a id="sym-536534"></a>

## FAndroidPlatformBackgroundHttpModularFeatureWrapper::ConstructBackgroundRequest

Plugins/Online/Android/AndroidFetchBackgroundDownload/Source/AndroidFetchBackgroundDownload/Private/AndroidPlatformBackgroundHttpModularFeatureWrapper.cpp, строка 26 · function

```
FBackgroundHttpRequestPtr FAndroidPlatformBackgroundHttpModularFeatureWrapper::ConstructBackgroundRequest()
```

Возвращает результат FAndroidFetchPlatformBackgroundHttp::ConstructBackgroundRequest без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 26–29

```
28 Возвращает FAndroidFetchPlatformBackgroundHttp::ConstructBackgroundRequest()
```

<a id="sym-536535"></a>

## FAndroidPlatformBackgroundHttpModularFeatureWrapper::ConstructBackgroundResponse

Plugins/Online/Android/AndroidFetchBackgroundDownload/Source/AndroidFetchBackgroundDownload/Private/AndroidPlatformBackgroundHttpModularFeatureWrapper.cpp, строка 31 · function

```
FBackgroundHttpResponsePtr FAndroidPlatformBackgroundHttpModularFeatureWrapper::ConstructBackgroundResponse(int32 ResponseCode,const FString & TempFilePath)
```

Возвращает результат FAndroidFetchPlatformBackgroundHttp::ConstructBackgroundResponse с аргументами ResponseCode, TempFilePath. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 31–34

```
33 Возвращает FAndroidFetchPlatformBackgroundHttp::ConstructBackgroundResponse(ResponseCode, TempFilePath)
```

<a id="sym-536536"></a>

## FAndroidPlatformBackgroundHttpModularFeatureWrapper::RegisterAsModularFeature

Plugins/Online/Android/AndroidFetchBackgroundDownload/Source/AndroidFetchBackgroundDownload/Private/AndroidPlatformBackgroundHttpModularFeatureWrapper.cpp, строка 36 · function

```
void FAndroidPlatformBackgroundHttpModularFeatureWrapper::RegisterAsModularFeature()
```

AST · строки 36–42

```
38 Если (AreRequirementsSupported())
40   Вызывает IModularFeatures::Get().RegisterModularFeature(FModularFeaturePlatformBackgroundHttp::GetModularFeatureName(), this)
```

<a id="sym-536537"></a>

## FAndroidPlatformBackgroundHttpModularFeatureWrapper::UnregisterAsModularFeature

Plugins/Online/Android/AndroidFetchBackgroundDownload/Source/AndroidFetchBackgroundDownload/Private/AndroidPlatformBackgroundHttpModularFeatureWrapper.cpp, строка 44 · function

```
void FAndroidPlatformBackgroundHttpModularFeatureWrapper::UnregisterAsModularFeature()
```

AST · строки 44–50

```
46 Если (AreRequirementsSupported())
48   Вызывает IModularFeatures::Get().UnregisterModularFeature(FModularFeaturePlatformBackgroundHttp::GetModularFeatureName(), this)
```

<a id="sym-536538"></a>

## FAndroidPlatformBackgroundHttpModularFeatureWrapper::GetDebugModuleName

Plugins/Online/Android/AndroidFetchBackgroundDownload/Source/AndroidFetchBackgroundDownload/Private/AndroidPlatformBackgroundHttpModularFeatureWrapper.cpp, строка 52 · function

```
FString FAndroidPlatformBackgroundHttpModularFeatureWrapper::GetDebugModuleName() const
```

Возвращает результат TEXT с аргументами "FAndroidPlatformBackgroundHttp". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 52–55

```
54 Возвращает TEXT("FAndroidPlatformBackgroundHttp")
```

<a id="sym-536539"></a>

## FAndroidPlatformBackgroundHttpModularFeatureWrapper::AreRequirementsSupported

Plugins/Online/Android/AndroidFetchBackgroundDownload/Source/AndroidFetchBackgroundDownload/Private/AndroidPlatformBackgroundHttpModularFeatureWrapper.cpp, строка 57 · function

```
bool FAndroidPlatformBackgroundHttpModularFeatureWrapper::AreRequirementsSupported()
```

Возвращает результат FAndroidFetchPlatformBackgroundHttp::CheckRequirementsSupported без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 57–60

```
59 Возвращает FAndroidFetchPlatformBackgroundHttp::CheckRequirementsSupported()
```

<a id="sym-536540"></a>

## FAndroidPlatformBackgroundHttpRequest::FAndroidPlatformBackgroundHttpRequest

Plugins/Online/Android/AndroidFetchBackgroundDownload/Source/AndroidFetchBackgroundDownload/Private/AndroidPlatformBackgroundHttpRequest.cpp, строка 25 · function

```
FAndroidPlatformBackgroundHttpRequest::FAndroidPlatformBackgroundHttpRequest()
```

AST · строки 25–31

```
26 Инициализирует — : bIsPaused(false) , bIsCompleted(false) , DownloadProgress(0) , DownloadProgressSinceLastUpdateSent(0)
30 Пустое тело функции.
```

<a id="sym-536541"></a>

## FAndroidPlatformBackgroundHttpRequest::CancelRequest

Plugins/Online/Android/AndroidFetchBackgroundDownload/Source/AndroidFetchBackgroundDownload/Private/AndroidPlatformBackgroundHttpRequest.cpp, строка 33 · function

```
void FAndroidPlatformBackgroundHttpRequest::CancelRequest()
```

AST · строки 33–40

```
35 Объявляет — FAndroidPlatformBackgroundHttpManagerPtr AndroidBGManagerPtr = StaticCastSharedPtr<FAndroidPlatformBackgroundHttpManager>(FBackgroundHttpModule::Get().GetBackgroundHttpManager());
36 Если (ensureAlwaysMsgf(AndroidBGManagerPtr.IsValid(), TEXT("Found a BackgroundHttpManager that wasn't the AndroidBackgroundHttpManager! This is not supported or expected!")))
38   Вызывает AndroidBGManagerPtr->CancelRequest(SharedThis(this))
```

<a id="sym-536542"></a>

## FAndroidPlatformBackgroundHttpRequest::PauseRequest

Plugins/Online/Android/AndroidFetchBackgroundDownload/Source/AndroidFetchBackgroundDownload/Private/AndroidPlatformBackgroundHttpRequest.cpp, строка 42 · function

```
void FAndroidPlatformBackgroundHttpRequest::PauseRequest()
```

AST · строки 42–49

```
44 Объявляет — FAndroidPlatformBackgroundHttpManagerPtr AndroidBGManagerPtr = StaticCastSharedPtr<FAndroidPlatformBackgroundHttpManager>(FBackgroundHttpModule::Get().GetBackgroundHttpManager());
45 Если (ensureAlwaysMsgf(AndroidBGManagerPtr.IsValid(), TEXT("Found a BackgroundHttpManager that wasn't the AndroidBackgroundHttpManager! This is not supported or expected!")))
47   Вызывает AndroidBGManagerPtr->PauseRequest(SharedThis(this))
```

<a id="sym-536543"></a>

## FAndroidPlatformBackgroundHttpRequest::ResumeRequest

Plugins/Online/Android/AndroidFetchBackgroundDownload/Source/AndroidFetchBackgroundDownload/Private/AndroidPlatformBackgroundHttpRequest.cpp, строка 51 · function

```
void FAndroidPlatformBackgroundHttpRequest::ResumeRequest()
```

AST · строки 51–58

```
53 Объявляет — FAndroidPlatformBackgroundHttpManagerPtr AndroidBGManagerPtr = StaticCastSharedPtr<FAndroidPlatformBackgroundHttpManager>(FBackgroundHttpModule::Get().GetBackgroundHttpManager());
54 Если (ensureAlwaysMsgf(AndroidBGManagerPtr.IsValid(), TEXT("Found a BackgroundHttpManager that wasn't the AndroidBackgroundHttpManager! This is not supported or expected!")))
56   Вызывает AndroidBGManagerPtr->ResumeRequest(SharedThis(this))
```

<a id="sym-536544"></a>

## FAndroidPlatformBackgroundHttpRequest::ToJSon

Plugins/Online/Android/AndroidFetchBackgroundDownload/Source/AndroidFetchBackgroundDownload/Private/AndroidPlatformBackgroundHttpRequest.cpp, строка 60 · function

```
FString FAndroidPlatformBackgroundHttpRequest::ToJSon() const
```

AST · строки 60–106

```
62 Записывает в DestinationLocation значение GetDestinationLocation()
64 Объявляет — FString JsonOutput;
65 Объявляет — TSharedRef<FAndroidHttpRequestJsonWriter> Writer = FAndroidHttpRequestJsonWriterFactory::Create(&JsonOutput);
66 Вызывает Writer->WriteObjectStart()
68 Вызывает Writer->WriteValue(RequestIDKey, RequestID)
69 Вызывает Writer->WriteValue(RequestPriorityKey, GetPriorityAsAndroidPriority())
70 Вызывает Writer->WriteValue(MaxRetryCountKey, NumberOfTotalRetries)
71 Вызывает Writer->WriteValue(DestinationLocationKey, DestinationLocation)
74 Объявляет — const bool bIsCompletedCopy = FPlatformAtomics::AtomicRead(&bIsCompleted);
75 Объявляет — const FString HasCompletedString = bIsCompletedCopy ? TEXT("true") : TEXT("false");
76 Вызывает Writer->WriteValue(bHasCompletedKey, HasCompletedString)
79 Объявляет — const bool bIsPausedCopy = FPlatformAtomics::AtomicRead(&bIsPaused);
80 Объявляет — const FString IsPausedString = bIsPausedCopy ? TEXT("true") : TEXT("false");
81 Вызывает Writer->WriteValue(bIsPausedKey, bIsPausedCopy)
85 Вызывает Writer->WriteValue(GroupIDKey, 0)
88 Объявляет — static const int DefaultIndividualURLRetryCount = 3;
89 Вызывает Writer->WriteValue(IndividualURLRetryCountKey, DefaultIndividualURLRetryCount)
91 Вызывает Writer->WriteValue(TotalBytesNeededKey, GetExpectedResultSize())
93 Вызывает Writer->WriteArrayStart(URLKey)
95 Перебор — for (const FString& URL : URLList)
97   Вызывает Writer->WriteValue(URL)
100 Вызывает Writer->WriteArrayEnd()
102 Вызывает Writer->WriteObjectEnd()
103 Вызывает Writer->Close()
105 Возвращает MoveTemp(JsonOutput)
```

<a id="sym-536545"></a>

## FAndroidPlatformBackgroundHttpRequest::GetDestinationLocation

Plugins/Online/Android/AndroidFetchBackgroundDownload/Source/AndroidFetchBackgroundDownload/Private/AndroidPlatformBackgroundHttpRequest.cpp, строка 108 · function

```
FString FAndroidPlatformBackgroundHttpRequest::GetDestinationLocation() const
```

AST · строки 108–118

```
111 Если (URLList.Num() > 0)
113   Объявляет — const FString FirstURL = URLList[0];
114   Возвращает FBackgroundHttpModule::Get().GetBackgroundHttpManager()->GetTempFileLocationForURL(FirstURL, GetRequestID())
117 Возвращает TEXT("")
```

<a id="sym-536546"></a>

## FAndroidPlatformBackgroundHttpRequest::GetPriorityAsAndroidPriority

Plugins/Online/Android/AndroidFetchBackgroundDownload/Source/AndroidFetchBackgroundDownload/Private/AndroidPlatformBackgroundHttpRequest.cpp, строка 120 · function

```
int FAndroidPlatformBackgroundHttpRequest::GetPriorityAsAndroidPriority() const
```

AST · строки 120–137

```
122 Выбор ветви — switch (RequestPriority)
124   Ветка EBackgroundHTTPPriority::High
125     Возвращает 1
127   Ветка EBackgroundHTTPPriority::Low
128     Возвращает -1
130   Ветка EBackgroundHTTPPriority::Normal
131     Возвращает 0
133   Ветка default
134     Вызывает ensureAlwaysMsgf(false, TEXT("Missing EBackgroundHTTPPriority in GetPriorityAsAndroidPriority!"))
135     Возвращает 0
```

<a id="sym-536547"></a>

## FAndroidPlatformBackgroundHttpRequest::UpdateDownloadProgress

Plugins/Online/Android/AndroidFetchBackgroundDownload/Source/AndroidFetchBackgroundDownload/Private/AndroidPlatformBackgroundHttpRequest.cpp, строка 139 · function

```
void FAndroidPlatformBackgroundHttpRequest::UpdateDownloadProgress(int64_t TotalDownloaded,int64_t DownloadedSinceLastUpdate)
```

AST · строки 139–145

```
141 Вызывает UE_LOGF(LogBackgroundHttpRequest, VeryVerbose, "Request Update Progress -- RequestDebugID:%ls | OldProgress:%lld | NewProgress:%lld | ProgressSinceLastUpdate:%lld", *GetRequestID(), DownloadProgress, TotalDownloaded, DownloadedSinceLastUpdate)
143 Вызывает FPlatformAtomics::AtomicStore(&DownloadProgress, TotalDownloaded)
144 Вызывает FPlatformAtomics::InterlockedAdd(&DownloadProgressSinceLastUpdateSent, DownloadedSinceLastUpdate)
```

<a id="sym-536548"></a>

## FAndroidPlatformBackgroundHttpRequest::SendDownloadProgressUpdate

Plugins/Online/Android/AndroidFetchBackgroundDownload/Source/AndroidFetchBackgroundDownload/Private/AndroidPlatformBackgroundHttpRequest.cpp, строка 147 · function

```
void FAndroidPlatformBackgroundHttpRequest::SendDownloadProgressUpdate()
```

AST · строки 147–163

```
151 Вызывает ensureAlwaysMsgf(IsInGameThread(), TEXT("Called from un-expected thread! Potential error in an implementation of background downloads!"))
154 Объявляет — int64 DownloadProgressSinceLastUpdateSentCopy = FPlatformAtomics::InterlockedExchange(&DownloadProgressSinceLastUpdateSent, 0);
157 Если (DownloadProgressSinceLastUpdateSentCopy > 0)
159   Объявляет — int64 DownloadProgressCopy = FPlatformAtomics::AtomicRead(&DownloadProgress);
161   Вызывает OnProgressUpdated().ExecuteIfBound(SharedThis(this), DownloadProgressCopy, DownloadProgressSinceLastUpdateSentCopy)
```

<a id="sym-536549"></a>

## FAndroidPlatformBackgroundHttpResponse::FAndroidPlatformBackgroundHttpResponse

Plugins/Online/Android/AndroidFetchBackgroundDownload/Source/AndroidFetchBackgroundDownload/Private/AndroidPlatformBackgroundHttpResponse.cpp, строка 5 · function

```
FAndroidPlatformBackgroundHttpResponse::FAndroidPlatformBackgroundHttpResponse(int32 ResponseCodeIn,const FString & TempContentFilePathIn)
```

AST · строки 5–9

```
7 Записывает в TempContentFilePath значение TempContentFilePathIn
8 Записывает в ResponseCode значение ResponseCodeIn
```

<a id="sym-536550"></a>

## UE::Online::Download::Android::FDownloadManager::FRequest::ProcessRequest

Plugins/Online/Android/AndroidFetchBackgroundDownload/Source/AndroidFetchBackgroundDownload/Public/AndroidDownloadManager.h, строка 20 · prototype

```
bool UE::Online::Download::Android::FDownloadManager::FRequest::ProcessRequest()
```

[Разбор связанной реализации](symbols-0537.md#sym-536427)

<a id="sym-536551"></a>

## UE::Online::Download::Android::FDownloadManager::FRequest::CancelRequest

Plugins/Online/Android/AndroidFetchBackgroundDownload/Source/AndroidFetchBackgroundDownload/Public/AndroidDownloadManager.h, строка 21 · prototype

```
void UE::Online::Download::Android::FDownloadManager::FRequest::CancelRequest()
```

[Разбор связанной реализации](symbols-0537.md#sym-536428)

<a id="sym-536552"></a>

## UE::Online::Download::Android::FDownloadManager::FRequest::PauseRequest

Plugins/Online/Android/AndroidFetchBackgroundDownload/Source/AndroidFetchBackgroundDownload/Public/AndroidDownloadManager.h, строка 22 · prototype

```
void UE::Online::Download::Android::FDownloadManager::FRequest::PauseRequest()
```

[Разбор связанной реализации](symbols-0537.md#sym-536429)

<a id="sym-536553"></a>

## UE::Online::Download::Android::FDownloadManager::FRequest::ResumeRequest

Plugins/Online/Android/AndroidFetchBackgroundDownload/Source/AndroidFetchBackgroundDownload/Public/AndroidDownloadManager.h, строка 23 · prototype

```
void UE::Online::Download::Android::FDownloadManager::FRequest::ResumeRequest()
```

[Разбор связанной реализации](symbols-0537.md#sym-536430)

<a id="sym-536554"></a>

## UE::Online::Download::Android::FDownloadManager::FRequest::GetDebugText

Plugins/Online/Android/AndroidFetchBackgroundDownload/Source/AndroidFetchBackgroundDownload/Public/AndroidDownloadManager.h, строка 26 · prototype

```
void UE::Online::Download::Android::FDownloadManager::FRequest::GetDebugText(TArray<FString> & Output)
```

[Разбор связанной реализации](symbols-0537.md#sym-536431)

<a id="sym-536555"></a>

## UE::Online::Download::Android::FDownloadManager::FRequest::RotateURLList

Plugins/Online/Android/AndroidFetchBackgroundDownload/Source/AndroidFetchBackgroundDownload/Public/AndroidDownloadManager.h, строка 29 · prototype

```
void UE::Online::Download::Android::FDownloadManager::FRequest::RotateURLList()
```

[Разбор связанной реализации](symbols-0537.md#sym-536443)

<a id="sym-536556"></a>

## UE::Online::Download::Android::FDownloadManager::FRequest::GetPriorityAsAndroidPriority

Plugins/Online/Android/AndroidFetchBackgroundDownload/Source/AndroidFetchBackgroundDownload/Public/AndroidDownloadManager.h, строка 32 · prototype

```
int UE::Online::Download::Android::FDownloadManager::FRequest::GetPriorityAsAndroidPriority() const
```

[Разбор связанной реализации](symbols-0537.md#sym-536432)

<a id="sym-536557"></a>

## UE::Online::Download::Android::FDownloadManager::FDownloadManager

Plugins/Online/Android/AndroidFetchBackgroundDownload/Source/AndroidFetchBackgroundDownload/Public/AndroidDownloadManager.h, строка 50 · prototype

```
UE::Online::Download::Android::FDownloadManager::FDownloadManager()
```

[Разбор связанной реализации](symbols-0537.md#sym-536433)

<a id="sym-536558"></a>

## UE::Online::Download::Android::FDownloadManager::Initialize

Plugins/Online/Android/AndroidFetchBackgroundDownload/Source/AndroidFetchBackgroundDownload/Public/AndroidDownloadManager.h, строка 52 · prototype

```
void UE::Online::Download::Android::FDownloadManager::Initialize(bool bClearPreExistingRequestsAtStartup)
```

[Разбор связанной реализации](symbols-0537.md#sym-536434)

<a id="sym-536559"></a>

## UE::Online::Download::Android::FDownloadManager::Shutdown

Plugins/Online/Android/AndroidFetchBackgroundDownload/Source/AndroidFetchBackgroundDownload/Public/AndroidDownloadManager.h, строка 53 · prototype

```
void UE::Online::Download::Android::FDownloadManager::Shutdown()
```

[Разбор связанной реализации](symbols-0537.md#sym-536435)

<a id="sym-536560"></a>

## UE::Online::Download::Android::FDownloadManager::AddRequest

Plugins/Online/Android/AndroidFetchBackgroundDownload/Source/AndroidFetchBackgroundDownload/Public/AndroidDownloadManager.h, строка 55 · prototype

```
void UE::Online::Download::Android::FDownloadManager::AddRequest(const FBackgroundHttpRequestPtr Request)
```

[Разбор связанной реализации](symbols-0537.md#sym-536436)

<a id="sym-536561"></a>

## UE::Online::Download::Android::FDownloadManager::RemoveRequest

Plugins/Online/Android/AndroidFetchBackgroundDownload/Source/AndroidFetchBackgroundDownload/Public/AndroidDownloadManager.h, строка 56 · prototype

```
void UE::Online::Download::Android::FDownloadManager::RemoveRequest(const FBackgroundHttpRequestPtr Request)
```

[Разбор связанной реализации](symbols-0537.md#sym-536437)

<a id="sym-536562"></a>

## UE::Online::Download::Android::FDownloadManager::RequeueRequest

Plugins/Online/Android/AndroidFetchBackgroundDownload/Source/AndroidFetchBackgroundDownload/Public/AndroidDownloadManager.h, строка 57 · prototype

```
void UE::Online::Download::Android::FDownloadManager::RequeueRequest(const FBackgroundHttpRequestPtr Request)
```

[Разбор связанной реализации](symbols-0537.md#sym-536446)

<a id="sym-536563"></a>

## UE::Online::Download::Android::FDownloadManager::GetActiveDownloadRequestIDs

Plugins/Online/Android/AndroidFetchBackgroundDownload/Source/AndroidFetchBackgroundDownload/Public/AndroidDownloadManager.h, строка 58 · prototype

```
void UE::Online::Download::Android::FDownloadManager::GetActiveDownloadRequestIDs(TSet<FString> & OutActiveIDs) const
```

[Разбор связанной реализации](symbols-0537.md#sym-536448)

<a id="sym-536564"></a>

## UE::Online::Download::Android::FDownloadManager::DeleteAllTemporaryFiles

Plugins/Online/Android/AndroidFetchBackgroundDownload/Source/AndroidFetchBackgroundDownload/Public/AndroidDownloadManager.h, строка 60 · prototype

```
void UE::Online::Download::Android::FDownloadManager::DeleteAllTemporaryFiles()
```

[Разбор связанной реализации](symbols-0537.md#sym-536438)

<a id="sym-536565"></a>

## UE::Online::Download::Android::FDownloadManager::IsGenericImplementation

Plugins/Online/Android/AndroidFetchBackgroundDownload/Source/AndroidFetchBackgroundDownload/Public/AndroidDownloadManager.h, строка 61 · function

```
bool UE::Online::Download::Android::FDownloadManager::IsGenericImplementation() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 61–61

```
61 Возвращает false
```

<a id="sym-536566"></a>

## UE::Online::Download::Android::FDownloadManager::SetCellularPreference

Plugins/Online/Android/AndroidFetchBackgroundDownload/Source/AndroidFetchBackgroundDownload/Public/AndroidDownloadManager.h, строка 63 · prototype

```
void UE::Online::Download::Android::FDownloadManager::SetCellularPreference(int32 Value)
```

[Разбор связанной реализации](symbols-0537.md#sym-536439)

<a id="sym-536567"></a>

## UE::Online::Download::Android::FDownloadManager::SetLimitedDataPreference

Plugins/Online/Android/AndroidFetchBackgroundDownload/Source/AndroidFetchBackgroundDownload/Public/AndroidDownloadManager.h, строка 64 · prototype

```
void UE::Online::Download::Android::FDownloadManager::SetLimitedDataPreference(int32 Value)
```

[Разбор связанной реализации](symbols-0537.md#sym-536440)

<a id="sym-536568"></a>

## UE::Online::Download::Android::FDownloadManager::GetMaxActiveDownloads

Plugins/Online/Android/AndroidFetchBackgroundDownload/Source/AndroidFetchBackgroundDownload/Public/AndroidDownloadManager.h, строка 66 · function

```
int UE::Online::Download::Android::FDownloadManager::GetMaxActiveDownloads() const
```

AST · строки 66–66

```
66 Возвращает MaxActiveDownloads
```

<a id="sym-536569"></a>

## UE::Online::Download::Android::FDownloadManager::SetMaxActiveDownloads

Plugins/Online/Android/AndroidFetchBackgroundDownload/Source/AndroidFetchBackgroundDownload/Public/AndroidDownloadManager.h, строка 67 · prototype

```
void UE::Online::Download::Android::FDownloadManager::SetMaxActiveDownloads(int32 MaxActiveDownloads)
```

[Разбор связанной реализации](symbols-0537.md#sym-536441)

<a id="sym-536570"></a>

## UE::Online::Download::Android::FDownloadManager::GetTempFileLocationForURL

Plugins/Online/Android/AndroidFetchBackgroundDownload/Source/AndroidFetchBackgroundDownload/Public/AndroidDownloadManager.h, строка 69 · function

```
FString UE::Online::Download::Android::FDownloadManager::GetTempFileLocationForURL(const FString & URL,const FString & RequestID)
```

AST · строки 69–69

```
69 Возвращает {}
```

<a id="sym-536571"></a>

## UE::Online::Download::Android::FDownloadManager::CleanUpDataAfterCompletingRequest

Plugins/Online/Android/AndroidFetchBackgroundDownload/Source/AndroidFetchBackgroundDownload/Public/AndroidDownloadManager.h, строка 71 · prototype

```
void UE::Online::Download::Android::FDownloadManager::CleanUpDataAfterCompletingRequest(const FBackgroundHttpRequestPtr Request)
```

[Разбор связанной реализации](symbols-0537.md#sym-536442)

<a id="sym-536572"></a>

## UE::Online::Download::Android::FDownloadManager::RestartAllDownloads

Plugins/Online/Android/AndroidFetchBackgroundDownload/Source/AndroidFetchBackgroundDownload/Public/AndroidDownloadManager.h, строка 74 · prototype

```
void UE::Online::Download::Android::FDownloadManager::RestartAllDownloads()
```

[Разбор связанной реализации](symbols-0537.md#sym-536447)

<a id="sym-536573"></a>

## UE::Online::Download::Android::FDownloadManager::AssociateWithAnyExistingRequest

Plugins/Online/Android/AndroidFetchBackgroundDownload/Source/AndroidFetchBackgroundDownload/Public/AndroidDownloadManager.h, строка 78 · function

```
bool UE::Online::Download::Android::FDownloadManager::AssociateWithAnyExistingRequest(const FBackgroundHttpRequestPtr Request)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 78–78

```
78 Возвращает false
```

<a id="sym-536574"></a>

## UE::Online::Download::Android::FDownloadManager::EnqueueRequest

Plugins/Online/Android/AndroidFetchBackgroundDownload/Source/AndroidFetchBackgroundDownload/Public/AndroidDownloadManager.h, строка 81 · prototype

```
void UE::Online::Download::Android::FDownloadManager::EnqueueRequest(FRequest & Request)
```

[Разбор связанной реализации](symbols-0537.md#sym-536444)

<a id="sym-536575"></a>

## UE::Online::Download::Android::FDownloadManager::CancelRequest

Plugins/Online/Android/AndroidFetchBackgroundDownload/Source/AndroidFetchBackgroundDownload/Public/AndroidDownloadManager.h, строка 82 · prototype

```
void UE::Online::Download::Android::FDownloadManager::CancelRequest(FRequest & Request)
```

[Разбор связанной реализации](symbols-0537.md#sym-536445)

<a id="sym-536576"></a>

## UE::Online::Download::Android::FDownloadManager::OnProgress

Plugins/Online/Android/AndroidFetchBackgroundDownload/Source/AndroidFetchBackgroundDownload/Public/AndroidDownloadManager.h, строка 84 · prototype

```
void UE::Online::Download::Android::FDownloadManager::OnProgress(const FString & DestinationLocation,int64 TotalBytesWritten,int64 BytesWrittenSinceLastCall) const
```

[Разбор связанной реализации](symbols-0537.md#sym-536450)

<a id="sym-536577"></a>

## UE::Online::Download::Android::FDownloadManager::OnComplete

Plugins/Online/Android/AndroidFetchBackgroundDownload/Source/AndroidFetchBackgroundDownload/Public/AndroidDownloadManager.h, строка 85 · prototype

```
void UE::Online::Download::Android::FDownloadManager::OnComplete(const FString & DestinationLocation,bool bDidSucceed,int64 TotalBytesDownloaded,int64 DownloadDuration,int64 DownloadStartTimeUTC,int64 DownloadEndTimeUTC)
```

[Разбор связанной реализации](symbols-0537.md#sym-536451)

<a id="sym-536578"></a>

## UE::Online::Download::Android::FDownloadManager::OnStart

Plugins/Online/Android/AndroidFetchBackgroundDownload/Source/AndroidFetchBackgroundDownload/Public/AndroidDownloadManager.h, строка 86 · prototype

```
void UE::Online::Download::Android::FDownloadManager::OnStart(const FString & DestinationLocation,const FString & DebugString,int64 StartTimeUTC) const
```

[Разбор связанной реализации](symbols-0537.md#sym-536449)

<a id="sym-536579"></a>

## UE::Online::Download::Android::FDownloadManager::DeleteStaleTempFiles

Plugins/Online/Android/AndroidFetchBackgroundDownload/Source/AndroidFetchBackgroundDownload/Public/AndroidDownloadManager.h, строка 89 · prototype

```
void UE::Online::Download::Android::FDownloadManager::DeleteStaleTempFiles() const
```

[Разбор связанной реализации](symbols-0537.md#sym-536452)

<a id="sym-536580"></a>

## UE::Online::Download::Android::FDownloadManager::GatherTempFilesOlderThen

Plugins/Online/Android/AndroidFetchBackgroundDownload/Source/AndroidFetchBackgroundDownload/Public/AndroidDownloadManager.h, строка 90 · prototype

```
void UE::Online::Download::Android::FDownloadManager::GatherTempFilesOlderThen(TArray<FString> & OutTimedOutTempFilenames,double SecondsToConsiderOld,const TArray<FString> * OptionalFileList=nullptr)
```

[Разбор связанной реализации](symbols-0537.md#sym-536453)

<a id="sym-536581"></a>

## UE::Online::Download::Android::FDownloadManager::GatherTempFilesWithoutURLMappings

Plugins/Online/Android/AndroidFetchBackgroundDownload/Source/AndroidFetchBackgroundDownload/Public/AndroidDownloadManager.h, строка 91 · prototype

```
void UE::Online::Download::Android::FDownloadManager::GatherTempFilesWithoutURLMappings(TArray<FString> & OutTempFilesMissingURLMappings,TArray<FString> * OptionalFileList=nullptr) const
```

[Разбор связанной реализации](symbols-0537.md#sym-536454)

<a id="sym-536582"></a>

## UE::Online::Download::Android::FDownloadManager::GatherAllTempFilenames

Plugins/Online/Android/AndroidFetchBackgroundDownload/Source/AndroidFetchBackgroundDownload/Public/AndroidDownloadManager.h, строка 92 · prototype

```
void UE::Online::Download::Android::FDownloadManager::GatherAllTempFilenames(TArray<FString> & OutAllTempFilenames,bool bOutputAsFullPaths=false)
```

[Разбор связанной реализации](symbols-0537.md#sym-536455)

<a id="sym-536583"></a>

## UE::Online::Download::Android::FDownloadManager::ConvertAllTempFilenamesToFullPaths

Plugins/Online/Android/AndroidFetchBackgroundDownload/Source/AndroidFetchBackgroundDownload/Public/AndroidDownloadManager.h, строка 93 · prototype

```
void UE::Online::Download::Android::FDownloadManager::ConvertAllTempFilenamesToFullPaths(TArray<FString> & OutFilenamesAsFullPaths,const TArray<FString> & FilenamesToConvertToFullPaths)
```

[Разбор связанной реализации](symbols-0537.md#sym-536456)

<a id="sym-536584"></a>

## DECLARE_LOG_CATEGORY_EXTERN

Plugins/Online/Android/AndroidFetchBackgroundDownload/Source/AndroidFetchBackgroundDownload/Public/AndroidFetchBackgroundDownloadModule.h, строка 10 · prototype

```
DECLARE_LOG_CATEGORY_EXTERN(LogAndroidBackgroundService,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-328)

<a id="sym-536585"></a>

## FAndroidFetchBackgroundDownloadModule::StartupModule

Plugins/Online/Android/AndroidFetchBackgroundDownload/Source/AndroidFetchBackgroundDownload/Public/AndroidFetchBackgroundDownloadModule.h, строка 20 · prototype

```
void FAndroidFetchBackgroundDownloadModule::StartupModule()
```

[Разбор связанной реализации](symbols-0537.md#sym-536458)

Комментарий исходника

```
IModuleInterface implementation
```

<a id="sym-536586"></a>

## FAndroidFetchBackgroundDownloadModule::ShutdownModule

Plugins/Online/Android/AndroidFetchBackgroundDownload/Source/AndroidFetchBackgroundDownload/Public/AndroidFetchBackgroundDownloadModule.h, строка 21 · prototype

```
void FAndroidFetchBackgroundDownloadModule::ShutdownModule()
```

[Разбор связанной реализации](symbols-0537.md#sym-536459)

<a id="sym-536587"></a>

## FAndroidFetchPlatformBackgroundHttp::Initialize

Plugins/Online/Android/AndroidFetchBackgroundDownload/Source/AndroidFetchBackgroundDownload/Public/AndroidFetchPlatformBackgroundHttp.h, строка 23 · prototype

```
void FAndroidFetchPlatformBackgroundHttp::Initialize()
```

[Разбор связанной реализации](symbols-0537.md#sym-536463)

Комментарий исходника

```
Platform initialization step
```

<a id="sym-536588"></a>

## FAndroidFetchPlatformBackgroundHttp::Shutdown

Plugins/Online/Android/AndroidFetchBackgroundDownload/Source/AndroidFetchBackgroundDownload/Public/AndroidFetchPlatformBackgroundHttp.h, строка 28 · prototype

```
void FAndroidFetchPlatformBackgroundHttp::Shutdown()
```

[Разбор связанной реализации](symbols-0537.md#sym-536464)

Комментарий исходника

```
Platform shutdown step
```

<a id="sym-536589"></a>

## FAndroidFetchPlatformBackgroundHttp::CreatePlatformBackgroundHttpManager

Plugins/Online/Android/AndroidFetchBackgroundDownload/Source/AndroidFetchBackgroundDownload/Public/AndroidFetchPlatformBackgroundHttp.h, строка 34 · prototype

```
FBackgroundHttpManagerPtr FAndroidFetchPlatformBackgroundHttp::CreatePlatformBackgroundHttpManager()
```

[Разбор связанной реализации](symbols-0537.md#sym-536465)

Комментарий исходника

```
Creates a platform-specific Background HTTP manager.
Un-implemented platforms should create a FGenericPlatformBackgroundHttpManager
```

<a id="sym-536590"></a>

## FAndroidFetchPlatformBackgroundHttp::ConstructBackgroundRequest

Plugins/Online/Android/AndroidFetchBackgroundDownload/Source/AndroidFetchBackgroundDownload/Public/AndroidFetchPlatformBackgroundHttp.h, строка 42 · prototype

```
FBackgroundHttpRequestPtr FAndroidFetchPlatformBackgroundHttp::ConstructBackgroundRequest()
```

[Разбор связанной реализации](symbols-0537.md#sym-536466)

Комментарий исходника

```
Creates a new Background Http request instance for the current platform
that will continue to download when the application is in the background

@return request object
```

<a id="sym-536591"></a>

## FAndroidFetchPlatformBackgroundHttp::ConstructBackgroundResponse

Plugins/Online/Android/AndroidFetchBackgroundDownload/Source/AndroidFetchBackgroundDownload/Public/AndroidFetchPlatformBackgroundHttp.h, строка 50 · prototype

```
FBackgroundHttpResponsePtr FAndroidFetchPlatformBackgroundHttp::ConstructBackgroundResponse(int32 ResponseCode,const FString & TempFilePath)
```

[Разбор связанной реализации](symbols-0537.md#sym-536467)

Комментарий исходника

```
Creates a new Background Http Response instance for the current platform
This normally is called by the request and associated with itself.

@return response object
```

<a id="sym-536592"></a>

## FAndroidFetchPlatformBackgroundHttp::CheckRequirementsSupported

Plugins/Online/Android/AndroidFetchBackgroundDownload/Source/AndroidFetchBackgroundDownload/Public/AndroidFetchPlatformBackgroundHttp.h, строка 57 · prototype

```
bool FAndroidFetchPlatformBackgroundHttp::CheckRequirementsSupported()
```

[Разбор связанной реализации](symbols-0537.md#sym-536468)

Комментарий исходника

```
Allows our underlying Android Background HTTP implementation to check for requirements before we utilize this modular feature

@return true if our requirements check succeeded
```

<a id="sym-536593"></a>

## FAndroidPlatformBackgroundHttpManager::FAndroidPlatformBackgroundHttpManager

Plugins/Online/Android/AndroidFetchBackgroundDownload/Source/AndroidFetchBackgroundDownload/Public/AndroidPlatformBackgroundHttpManager.h, строка 38 · prototype

```
FAndroidPlatformBackgroundHttpManager::FAndroidPlatformBackgroundHttpManager()
```

[Разбор связанной реализации](symbols-0537.md#sym-536485)

<a id="sym-536594"></a>

## FAndroidPlatformBackgroundHttpManager::~FAndroidPlatformBackgroundHttpManager

Plugins/Online/Android/AndroidFetchBackgroundDownload/Source/AndroidFetchBackgroundDownload/Public/AndroidPlatformBackgroundHttpManager.h, строка 39 · function

```
FAndroidPlatformBackgroundHttpManager::~FAndroidPlatformBackgroundHttpManager()
```

AST · строки 39–39

```
39 Пустое тело функции.
```

<a id="sym-536595"></a>

## FAndroidPlatformBackgroundHttpManager::Initialize

Plugins/Online/Android/AndroidFetchBackgroundDownload/Source/AndroidFetchBackgroundDownload/Public/AndroidPlatformBackgroundHttpManager.h, строка 45 · prototype

```
void FAndroidPlatformBackgroundHttpManager::Initialize(bool bClearPreExistingRequestsAtStartup)
```

[Разбор связанной реализации](symbols-0537.md#sym-536488)

<a id="sym-536596"></a>

## FAndroidPlatformBackgroundHttpManager::Shutdown

Plugins/Online/Android/AndroidFetchBackgroundDownload/Source/AndroidFetchBackgroundDownload/Public/AndroidPlatformBackgroundHttpManager.h, строка 46 · prototype

```
void FAndroidPlatformBackgroundHttpManager::Shutdown()
```

[Разбор связанной реализации](symbols-0537.md#sym-536489)

<a id="sym-536597"></a>

## FAndroidPlatformBackgroundHttpManager::SetCellularPreference

Plugins/Online/Android/AndroidFetchBackgroundDownload/Source/AndroidFetchBackgroundDownload/Public/AndroidPlatformBackgroundHttpManager.h, строка 47 · prototype

```
void FAndroidPlatformBackgroundHttpManager::SetCellularPreference(int32 Value)
```

[Разбор связанной реализации](symbols-0537.md#sym-536491)

<a id="sym-536598"></a>

## FAndroidPlatformBackgroundHttpManager::SetLimitedDataPreference

Plugins/Online/Android/AndroidFetchBackgroundDownload/Source/AndroidFetchBackgroundDownload/Public/AndroidPlatformBackgroundHttpManager.h, строка 48 · prototype

```
void FAndroidPlatformBackgroundHttpManager::SetLimitedDataPreference(int32 Value)
```

[Разбор связанной реализации](symbols-0537.md#sym-536492)

<a id="sym-536599"></a>

## FAndroidPlatformBackgroundHttpManager::IsGenericImplementation

Plugins/Online/Android/AndroidFetchBackgroundDownload/Source/AndroidFetchBackgroundDownload/Public/AndroidPlatformBackgroundHttpManager.h, строка 49 · function

```
bool FAndroidPlatformBackgroundHttpManager::IsGenericImplementation() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 49–49

```
49 Возвращает false
```

<a id="sym-536600"></a>

## FAndroidPlatformBackgroundHttpManager::Tick

Plugins/Online/Android/AndroidFetchBackgroundDownload/Source/AndroidFetchBackgroundDownload/Public/AndroidPlatformBackgroundHttpManager.h, строка 50 · prototype

```
bool FAndroidPlatformBackgroundHttpManager::Tick(float DeltaTime)
```

[Разбор связанной реализации](symbols-0537.md#sym-536490)

<a id="sym-536601"></a>

## FAndroidPlatformBackgroundHttpManager::ActivatePendingRequests

Plugins/Online/Android/AndroidFetchBackgroundDownload/Source/AndroidFetchBackgroundDownload/Public/AndroidPlatformBackgroundHttpManager.h, строка 53 · prototype

```
void FAndroidPlatformBackgroundHttpManager::ActivatePendingRequests()
```

[Разбор связанной реализации](symbols-0537.md#sym-536493)

<a id="sym-536602"></a>

## FAndroidPlatformBackgroundHttpManager::PauseRequest

Plugins/Online/Android/AndroidFetchBackgroundDownload/Source/AndroidFetchBackgroundDownload/Public/AndroidPlatformBackgroundHttpManager.h, строка 56 · prototype

```
void FAndroidPlatformBackgroundHttpManager::PauseRequest(FBackgroundHttpRequestPtr Request)
```

[Разбор связанной реализации](symbols-0537.md#sym-536498)

<a id="sym-536603"></a>

## FAndroidPlatformBackgroundHttpManager::ResumeRequest

Plugins/Online/Android/AndroidFetchBackgroundDownload/Source/AndroidFetchBackgroundDownload/Public/AndroidPlatformBackgroundHttpManager.h, строка 57 · prototype

```
void FAndroidPlatformBackgroundHttpManager::ResumeRequest(FBackgroundHttpRequestPtr Request)
```

[Разбор связанной реализации](symbols-0537.md#sym-536499)

<a id="sym-536604"></a>

## FAndroidPlatformBackgroundHttpManager::CancelRequest

Plugins/Online/Android/AndroidFetchBackgroundDownload/Source/AndroidFetchBackgroundDownload/Public/AndroidPlatformBackgroundHttpManager.h, строка 58 · prototype

```
void FAndroidPlatformBackgroundHttpManager::CancelRequest(FBackgroundHttpRequestPtr Request)
```

[Разбор связанной реализации](symbols-0537.md#sym-536500)

<a id="sym-536605"></a>

## FAndroidPlatformBackgroundHttpManager::HandleRequirementsCheck

Plugins/Online/Android/AndroidFetchBackgroundDownload/Source/AndroidFetchBackgroundDownload/Public/AndroidPlatformBackgroundHttpManager.h, строка 61 · prototype

```
bool FAndroidPlatformBackgroundHttpManager::HandleRequirementsCheck()
```

[Разбор связанной реализации](symbols-0537.md#sym-536486)

<a id="sym-536606"></a>

## FAndroidPlatformBackgroundHttpManager::HandleConfigRulesSettings

Plugins/Online/Android/AndroidFetchBackgroundDownload/Source/AndroidFetchBackgroundDownload/Public/AndroidPlatformBackgroundHttpManager.h, строка 65 · prototype

```
bool FAndroidPlatformBackgroundHttpManager::HandleConfigRulesSettings()
```

[Разбор связанной реализации](symbols-0537.md#sym-536487)

Комментарий исходника

```
Returns true if the ConfigRules settings allow us to use this feature or false if it should be disabled based on those settings.
Also cleans up work if appropriate based on settings.
```

<a id="sym-536607"></a>

## FAndroidPlatformBackgroundHttpManager::UpdateRequestProgress

Plugins/Online/Android/AndroidFetchBackgroundDownload/Source/AndroidFetchBackgroundDownload/Public/AndroidPlatformBackgroundHttpManager.h, строка 71 · prototype

```
void FAndroidPlatformBackgroundHttpManager::UpdateRequestProgress()
```

[Разбор связанной реализации](symbols-0537.md#sym-536496)

<a id="sym-536608"></a>

## FAndroidPlatformBackgroundHttpManager::FindRequestByDestinationLocation

Plugins/Online/Android/AndroidFetchBackgroundDownload/Source/AndroidFetchBackgroundDownload/Public/AndroidPlatformBackgroundHttpManager.h, строка 73 · prototype

```
FAndroidBackgroundHttpRequestPtr FAndroidPlatformBackgroundHttpManager::FindRequestByDestinationLocation(const FString & DestinationLocation)
```

[Разбор связанной реализации](symbols-0537.md#sym-536497)

<a id="sym-536609"></a>

## FAndroidPlatformBackgroundHttpManager::HandlePendingCompletes

Plugins/Online/Android/AndroidFetchBackgroundDownload/Source/AndroidFetchBackgroundDownload/Public/AndroidPlatformBackgroundHttpManager.h, строка 74 · prototype

```
void FAndroidPlatformBackgroundHttpManager::HandlePendingCompletes()
```

[Разбор связанной реализации](symbols-0537.md#sym-536495)

<a id="sym-536610"></a>

## FAndroidPlatformBackgroundHttpManager::HandleJavaWorkerReconciliation

Plugins/Online/Android/AndroidFetchBackgroundDownload/Source/AndroidFetchBackgroundDownload/Public/AndroidPlatformBackgroundHttpManager.h, строка 76 · prototype

```
void FAndroidPlatformBackgroundHttpManager::HandleJavaWorkerReconciliation()
```

[Разбор связанной реализации](symbols-0537.md#sym-536494)

<a id="sym-536611"></a>

## FAndroidPlatformBackgroundHttpManager::GetFullFileNameForDownloadDescriptionList

Plugins/Online/Android/AndroidFetchBackgroundDownload/Source/AndroidFetchBackgroundDownload/Public/AndroidPlatformBackgroundHttpManager.h, строка 78 · prototype

```
const FString FAndroidPlatformBackgroundHttpManager::GetFullFileNameForDownloadDescriptionList() const
```

[Разбор связанной реализации](symbols-0537.md#sym-536502)

<a id="sym-536612"></a>

## FAndroidPlatformBackgroundHttpManager::Java_OnWorkerStart

Plugins/Online/Android/AndroidFetchBackgroundDownload/Source/AndroidFetchBackgroundDownload/Public/AndroidPlatformBackgroundHttpManager.h, строка 81 · prototype

```
void FAndroidPlatformBackgroundHttpManager::Java_OnWorkerStart(FString WorkID,jobject UnderlyingWorker)
```

[Разбор связанной реализации](symbols-0537.md#sym-536510)

Комментарий исходника

```
Handlers for our download progressing in the underlying java implementation so that we can bubble it up to UE code.
```

<a id="sym-536613"></a>

## FAndroidPlatformBackgroundHttpManager::Java_OnWorkerStop

Plugins/Online/Android/AndroidFetchBackgroundDownload/Source/AndroidFetchBackgroundDownload/Public/AndroidPlatformBackgroundHttpManager.h, строка 82 · prototype

```
void FAndroidPlatformBackgroundHttpManager::Java_OnWorkerStop(FString WorkID,jobject UnderlyingWorker)
```

[Разбор связанной реализации](symbols-0537.md#sym-536511)

<a id="sym-536614"></a>

## FAndroidPlatformBackgroundHttpManager::Java_OnDownloadProgress

Plugins/Online/Android/AndroidFetchBackgroundDownload/Source/AndroidFetchBackgroundDownload/Public/AndroidPlatformBackgroundHttpManager.h, строка 83 · prototype

```
void FAndroidPlatformBackgroundHttpManager::Java_OnDownloadProgress(jobject UnderlyingWorker,FString DestinationLocation,int64_t TotalBytesWritten,int64_t BytesWrittenSinceLastCall)
```

[Разбор связанной реализации](symbols-0537.md#sym-536503)

<a id="sym-536615"></a>

## FAndroidPlatformBackgroundHttpManager::Java_OnDownloadComplete

Plugins/Online/Android/AndroidFetchBackgroundDownload/Source/AndroidFetchBackgroundDownload/Public/AndroidPlatformBackgroundHttpManager.h, строка 84 · prototype

```
void FAndroidPlatformBackgroundHttpManager::Java_OnDownloadComplete(jobject UnderlyingWorker,FString DestinationLocation,bool bWasSuccess)
```

[Разбор связанной реализации](symbols-0537.md#sym-536504)

<a id="sym-536616"></a>

## FAndroidPlatformBackgroundHttpManager::Java_OnDownloadMetrics

Plugins/Online/Android/AndroidFetchBackgroundDownload/Source/AndroidFetchBackgroundDownload/Public/AndroidPlatformBackgroundHttpManager.h, строка 85 · prototype

```
void FAndroidPlatformBackgroundHttpManager::Java_OnDownloadMetrics(jobject UnderlyingWorker,FString DestinationLocation,int64_t TotalBytesDownloaded,int64_t DownloadDuration,int64_t DownloadStartTimeUTC,int64_t DownloadEndTimeUTC)
```

[Разбор связанной реализации](symbols-0537.md#sym-536505)

<a id="sym-536617"></a>

## FAndroidPlatformBackgroundHttpManager::Java_OnAllDownloadsComplete

Plugins/Online/Android/AndroidFetchBackgroundDownload/Source/AndroidFetchBackgroundDownload/Public/AndroidPlatformBackgroundHttpManager.h, строка 86 · prototype

```
void FAndroidPlatformBackgroundHttpManager::Java_OnAllDownloadsComplete(jobject UnderlyingWorker,bool bDidAllRequestsSucceed)
```

[Разбор связанной реализации](symbols-0537.md#sym-536512)

<a id="sym-536618"></a>

## FAndroidPlatformBackgroundHttpManager::Java_OnTick

Plugins/Online/Android/AndroidFetchBackgroundDownload/Source/AndroidFetchBackgroundDownload/Public/AndroidPlatformBackgroundHttpManager.h, строка 87 · prototype

```
void FAndroidPlatformBackgroundHttpManager::Java_OnTick(JNIEnv * Env,jobject UnderlyingWorker)
```

[Разбор связанной реализации](symbols-0537.md#sym-536513)

<a id="sym-536619"></a>

## FAndroidPlatformBackgroundHttpManager::ForceCompleteAllUnderlyingJavaActiveRequestsWithError

Plugins/Online/Android/AndroidFetchBackgroundDownload/Source/AndroidFetchBackgroundDownload/Public/AndroidPlatformBackgroundHttpManager.h, строка 92 · prototype

```
void FAndroidPlatformBackgroundHttpManager::ForceCompleteAllUnderlyingJavaActiveRequestsWithError()
```

[Разбор связанной реализации](symbols-0537.md#sym-536514)

Комментарий исходника

```
Helper function that completes any un-completed requests in the underlying java tracking layer so that they will
complete on the next Tick. Mostly used to help when the underlying java error hits a failure. Ensures when any
request isn't actually completed when called
```

<a id="sym-536620"></a>

## FAndroidPlatformBackgroundHttpManager::HasUnderlyingJavaCompletedRequest

Plugins/Online/Android/AndroidFetchBackgroundDownload/Source/AndroidFetchBackgroundDownload/Public/AndroidPlatformBackgroundHttpManager.h, строка 96 · prototype

```
bool FAndroidPlatformBackgroundHttpManager::HasUnderlyingJavaCompletedRequest(FBackgroundHttpRequestPtr Request)
```

[Разбор связанной реализации](symbols-0537.md#sym-536508)

Комментарий исходника

```
Helper function to determine if a background http request was completed in the underlying layer
but is still in our ActiveRequests lists as its pending being a complete being sent on our game thread tick
```

<a id="sym-536621"></a>

## FAndroidPlatformBackgroundHttpManager::HasUnderlyingJavaCompletedRequest

Plugins/Online/Android/AndroidFetchBackgroundDownload/Source/AndroidFetchBackgroundDownload/Public/AndroidPlatformBackgroundHttpManager.h, строка 97 · prototype

```
bool FAndroidPlatformBackgroundHttpManager::HasUnderlyingJavaCompletedRequest(FAndroidBackgroundHttpRequestPtr Request)
```

[Разбор связанной реализации](symbols-0537.md#sym-536509)

<a id="sym-536622"></a>

## FAndroidPlatformBackgroundHttpManager::MarkUnderlyingJavaRequestAsCompleted

Plugins/Online/Android/AndroidFetchBackgroundDownload/Source/AndroidFetchBackgroundDownload/Public/AndroidPlatformBackgroundHttpManager.h, строка 100 · prototype

```
void FAndroidPlatformBackgroundHttpManager::MarkUnderlyingJavaRequestAsCompleted(FBackgroundHttpRequestPtr Request,bool bSuccess=true)
```

[Разбор связанной реализации](symbols-0537.md#sym-536506)

Комментарий исходника

```
Flag our underlying request as completed in a thread-safe way as this needs to be able to called on the background worker thread or game thread
```

<a id="sym-536623"></a>

## FAndroidPlatformBackgroundHttpManager::MarkUnderlyingJavaRequestAsCompleted

Plugins/Online/Android/AndroidFetchBackgroundDownload/Source/AndroidFetchBackgroundDownload/Public/AndroidPlatformBackgroundHttpManager.h, строка 101 · prototype

```
void FAndroidPlatformBackgroundHttpManager::MarkUnderlyingJavaRequestAsCompleted(FAndroidBackgroundHttpRequestPtr Request,bool bSuccess=true)
```

[Разбор связанной реализации](symbols-0537.md#sym-536507)

<a id="sym-536624"></a>

## FAndroidPlatformBackgroundHttpManager::HandleRequestsWaitingOnJavaThreadsafety

Plugins/Online/Android/AndroidFetchBackgroundDownload/Source/AndroidFetchBackgroundDownload/Public/AndroidPlatformBackgroundHttpManager.h, строка 134 · prototype

```
void FAndroidPlatformBackgroundHttpManager::HandleRequestsWaitingOnJavaThreadsafety()
```

[Разбор связанной реализации](symbols-0537.md#sym-536501)

Комментарий исходника

```
Rechecks any _GT lists to try and move them to _Java lists if its safe to do so
```

<a id="sym-536625"></a>

## FAndroidPlatformBackgroundHttpManager::OnNetworkConnectionChanged

Plugins/Online/Android/AndroidFetchBackgroundDownload/Source/AndroidFetchBackgroundDownload/Public/AndroidPlatformBackgroundHttpManager.h, строка 136 · prototype

```
void FAndroidPlatformBackgroundHttpManager::OnNetworkConnectionChanged(ENetworkConnectionType ConnectionType)
```

[Разбор связанной реализации](symbols-0537.md#sym-536523)

<a id="sym-536626"></a>

## FAndroidPlatformBackgroundHttpManager::LexToString

Plugins/Online/Android/AndroidFetchBackgroundDownload/Source/AndroidFetchBackgroundDownload/Public/AndroidPlatformBackgroundHttpManager.h, строка 150 · prototype

```
const FString FAndroidPlatformBackgroundHttpManager::LexToString(EAndroidBackgroundDownloadConfigRulesSetting Setting)
```

[Разбор связанной реализации](symbols-0537.md#sym-536517)

<a id="sym-536627"></a>

## FAndroidPlatformBackgroundHttpManager::LexParseString

Plugins/Online/Android/AndroidFetchBackgroundDownload/Source/AndroidFetchBackgroundDownload/Public/AndroidPlatformBackgroundHttpManager.h, строка 151 · prototype

```
EAndroidBackgroundDownloadConfigRulesSetting FAndroidPlatformBackgroundHttpManager::LexParseString(const FString * Setting)
```

[Разбор связанной реализации](symbols-0537.md#sym-536518)

<a id="sym-536628"></a>

## FAndroidPlatformBackgroundHttpManager::GetAndroidBackgroundDownloadConfigRulesSetting

Plugins/Online/Android/AndroidFetchBackgroundDownload/Source/AndroidFetchBackgroundDownload/Public/AndroidPlatformBackgroundHttpManager.h, строка 153 · prototype

```
EAndroidBackgroundDownloadConfigRulesSetting FAndroidPlatformBackgroundHttpManager::GetAndroidBackgroundDownloadConfigRulesSetting()
```

[Разбор связанной реализации](symbols-0537.md#sym-536516)

<a id="sym-536629"></a>

## FAndroidPlatformBackgroundHttpManager::FAndroidBackgroundHTTPManagerDefaultLocalizedText::FAndroidBackgroundHTTPManagerDefaultLocalizedText

Plugins/Online/Android/AndroidFetchBackgroundDownload/Source/AndroidFetchBackgroundDownload/Public/AndroidPlatformBackgroundHttpManager.h, строка 163 · prototype

```
FAndroidPlatformBackgroundHttpManager::FAndroidBackgroundHTTPManagerDefaultLocalizedText::FAndroidBackgroundHTTPManagerDefaultLocalizedText()
```

Реализация для этой записи пока не установлена.

<a id="sym-536630"></a>

## FAndroidPlatformBackgroundHttpManager::FAndroidBackgroundHTTPManagerDefaultLocalizedText::InitFromIniSettings

Plugins/Online/Android/AndroidFetchBackgroundDownload/Source/AndroidFetchBackgroundDownload/Public/AndroidPlatformBackgroundHttpManager.h, строка 176 · prototype

```
void FAndroidPlatformBackgroundHttpManager::FAndroidBackgroundHTTPManagerDefaultLocalizedText::InitFromIniSettings(const FString & ConfigFileName)
```

[Разбор связанной реализации](symbols-0537.md#sym-536520)

<a id="sym-536631"></a>

## FAndroidPlatformBackgroundHttpManager::FAndroidBackgroundHTTPManagerDefaultLocalizedText::ParsePolyglotTextItem

Plugins/Online/Android/AndroidFetchBackgroundDownload/Source/AndroidFetchBackgroundDownload/Public/AndroidPlatformBackgroundHttpManager.h, строка 180 · prototype

```
void FAndroidPlatformBackgroundHttpManager::FAndroidBackgroundHTTPManagerDefaultLocalizedText::ParsePolyglotTextItem(FPolyglotTextData & TextDataOut,const FString & LocTextKey,TArray<FString> & TextEntryList)
```

[Разбор связанной реализации](symbols-0537.md#sym-536522)

Комментарий исходника

```
Fills out a FPolyglotTextData with data from the supplied text entry parsed from the config.ini
```

<a id="sym-536632"></a>

## FAndroidPlatformBackgroundHttpManager::FAndroidBackgroundHTTPManagerDefaultLocalizedText::ForceValidPolyglotText

Plugins/Online/Android/AndroidFetchBackgroundDownload/Source/AndroidFetchBackgroundDownload/Public/AndroidPlatformBackgroundHttpManager.h, строка 183 · prototype

```
void FAndroidPlatformBackgroundHttpManager::FAndroidBackgroundHTTPManagerDefaultLocalizedText::ForceValidPolyglotText(FPolyglotTextData & TextDataOut,const FString & DebugPolyglotTextName)
```

[Разбор связанной реализации](symbols-0537.md#sym-536521)

Комментарий исходника

```
Helper that Checks for valid Polyglot text, and if it fails sets up a PolyglotText item that will pass IsValid() but represents a failed parse.
```

<a id="sym-536633"></a>

## FAndroidPlatformBackgroundHttpManager::FJavaClassInfo::Initialize

Plugins/Online/Android/AndroidFetchBackgroundDownload/Source/AndroidFetchBackgroundDownload/Public/AndroidPlatformBackgroundHttpManager.h, строка 204 · prototype

```
void FAndroidPlatformBackgroundHttpManager::FJavaClassInfo::Initialize()
```

[Разбор связанной реализации](symbols-0537.md#sym-536515)

<a id="sym-536634"></a>

## FAndroidPlatformBackgroundHttpManager::FJavaClassInfo::FJavaClassInfo

Plugins/Online/Android/AndroidFetchBackgroundDownload/Source/AndroidFetchBackgroundDownload/Public/AndroidPlatformBackgroundHttpManager.h, строка 206 · function

```
FAndroidPlatformBackgroundHttpManager::FJavaClassInfo::FJavaClassInfo()
```

AST · строки 206–212

```
207 Инициализирует — : UEDownloadWorkerClass(0) , DownloadDescriptionClass(0) , GameThreadIsActive(0) , CreateArrayStaticMethod(0) , WriteDownloadDescriptionListToFileMethod(0)
212 Пустое тело функции.
```

<a id="sym-536635"></a>

## FAndroidPlatformBackgroundHttpManager::FJobStopData::GetWaitTimeInSeconds

Plugins/Online/Android/AndroidFetchBackgroundDownload/Source/AndroidFetchBackgroundDownload/Public/AndroidPlatformBackgroundHttpManager.h, строка 221 · function

```
double FAndroidPlatformBackgroundHttpManager::FJobStopData::GetWaitTimeInSeconds() const
```

AST · строки 221–223

```
222 Возвращает (FDateTime::UtcNow() - StartTime).GetTotalSeconds()
```

<a id="sym-536636"></a>

## FAndroidPlatformBackgroundHttpModularFeatureWrapper::Initialize

Plugins/Online/Android/AndroidFetchBackgroundDownload/Source/AndroidFetchBackgroundDownload/Public/AndroidPlatformBackgroundHttpModularFeatureWrapper.h, строка 24 · prototype

```
void FAndroidPlatformBackgroundHttpModularFeatureWrapper::Initialize()
```

[Разбор связанной реализации](symbols-0537.md#sym-536531)

<a id="sym-536637"></a>

## FAndroidPlatformBackgroundHttpModularFeatureWrapper::Shutdown

Plugins/Online/Android/AndroidFetchBackgroundDownload/Source/AndroidFetchBackgroundDownload/Public/AndroidPlatformBackgroundHttpModularFeatureWrapper.h, строка 25 · prototype

```
void FAndroidPlatformBackgroundHttpModularFeatureWrapper::Shutdown()
```

[Разбор связанной реализации](symbols-0537.md#sym-536532)

<a id="sym-536638"></a>

## FAndroidPlatformBackgroundHttpModularFeatureWrapper::CreatePlatformBackgroundHttpManager

Plugins/Online/Android/AndroidFetchBackgroundDownload/Source/AndroidFetchBackgroundDownload/Public/AndroidPlatformBackgroundHttpModularFeatureWrapper.h, строка 26 · prototype

```
FBackgroundHttpManagerPtr FAndroidPlatformBackgroundHttpModularFeatureWrapper::CreatePlatformBackgroundHttpManager()
```

[Разбор связанной реализации](symbols-0537.md#sym-536533)

<a id="sym-536639"></a>

## FAndroidPlatformBackgroundHttpModularFeatureWrapper::ConstructBackgroundRequest

Plugins/Online/Android/AndroidFetchBackgroundDownload/Source/AndroidFetchBackgroundDownload/Public/AndroidPlatformBackgroundHttpModularFeatureWrapper.h, строка 27 · prototype

```
FBackgroundHttpRequestPtr FAndroidPlatformBackgroundHttpModularFeatureWrapper::ConstructBackgroundRequest()
```

[Разбор связанной реализации](symbols-0537.md#sym-536534)

<a id="sym-536640"></a>

## FAndroidPlatformBackgroundHttpModularFeatureWrapper::ConstructBackgroundResponse

Plugins/Online/Android/AndroidFetchBackgroundDownload/Source/AndroidFetchBackgroundDownload/Public/AndroidPlatformBackgroundHttpModularFeatureWrapper.h, строка 28 · prototype

```
FBackgroundHttpResponsePtr FAndroidPlatformBackgroundHttpModularFeatureWrapper::ConstructBackgroundResponse(int32 ResponseCode,const FString & TempFilePath)
```

[Разбор связанной реализации](symbols-0537.md#sym-536535)

<a id="sym-536641"></a>

## FAndroidPlatformBackgroundHttpModularFeatureWrapper::GetDebugModuleName

Plugins/Online/Android/AndroidFetchBackgroundDownload/Source/AndroidFetchBackgroundDownload/Public/AndroidPlatformBackgroundHttpModularFeatureWrapper.h, строка 29 · prototype

```
FString FAndroidPlatformBackgroundHttpModularFeatureWrapper::GetDebugModuleName() const
```

[Разбор связанной реализации](symbols-0537.md#sym-536538)

<a id="sym-536642"></a>

## FAndroidPlatformBackgroundHttpModularFeatureWrapper::RegisterAsModularFeature

Plugins/Online/Android/AndroidFetchBackgroundDownload/Source/AndroidFetchBackgroundDownload/Public/AndroidPlatformBackgroundHttpModularFeatureWrapper.h, строка 34 · prototype

```
void FAndroidPlatformBackgroundHttpModularFeatureWrapper::RegisterAsModularFeature()
```

[Разбор связанной реализации](symbols-0537.md#sym-536536)

Комментарий исходника

```
Handles registering / unregistering as a modular feature when appropriate
If requirements are not supported we will fail to register and thus fallthrough to generic behaviour
```

<a id="sym-536643"></a>

## FAndroidPlatformBackgroundHttpModularFeatureWrapper::UnregisterAsModularFeature

Plugins/Online/Android/AndroidFetchBackgroundDownload/Source/AndroidFetchBackgroundDownload/Public/AndroidPlatformBackgroundHttpModularFeatureWrapper.h, строка 35 · prototype

```
void FAndroidPlatformBackgroundHttpModularFeatureWrapper::UnregisterAsModularFeature()
```

[Разбор связанной реализации](symbols-0537.md#sym-536537)

<a id="sym-536644"></a>

## FAndroidPlatformBackgroundHttpModularFeatureWrapper::AreRequirementsSupported

Plugins/Online/Android/AndroidFetchBackgroundDownload/Source/AndroidFetchBackgroundDownload/Public/AndroidPlatformBackgroundHttpModularFeatureWrapper.h, строка 38 · prototype

```
bool FAndroidPlatformBackgroundHttpModularFeatureWrapper::AreRequirementsSupported()
```

[Разбор связанной реализации](symbols-0537.md#sym-536539)

Комментарий исходника

```
If we actually support everything needed to use this feature
```

<a id="sym-536645"></a>

## FAndroidPlatformBackgroundHttpRequest::FAndroidPlatformBackgroundHttpRequest

Plugins/Online/Android/AndroidFetchBackgroundDownload/Source/AndroidFetchBackgroundDownload/Public/AndroidPlatformBackgroundHttpRequest.h, строка 17 · prototype

```
FAndroidPlatformBackgroundHttpRequest::FAndroidPlatformBackgroundHttpRequest()
```

[Разбор связанной реализации](symbols-0537.md#sym-536540)

<a id="sym-536646"></a>

## FAndroidPlatformBackgroundHttpRequest::~FAndroidPlatformBackgroundHttpRequest

Plugins/Online/Android/AndroidFetchBackgroundDownload/Source/AndroidFetchBackgroundDownload/Public/AndroidPlatformBackgroundHttpRequest.h, строка 18 · function

```
FAndroidPlatformBackgroundHttpRequest::~FAndroidPlatformBackgroundHttpRequest()
```

AST · строки 18–18

```
18 Пустое тело функции.
```

<a id="sym-536647"></a>

## FAndroidPlatformBackgroundHttpRequest::PauseRequest

Plugins/Online/Android/AndroidFetchBackgroundDownload/Source/AndroidFetchBackgroundDownload/Public/AndroidPlatformBackgroundHttpRequest.h, строка 20 · prototype

```
void FAndroidPlatformBackgroundHttpRequest::PauseRequest()
```

[Разбор связанной реализации](symbols-0537.md#sym-536542)

<a id="sym-536648"></a>

## FAndroidPlatformBackgroundHttpRequest::ResumeRequest

Plugins/Online/Android/AndroidFetchBackgroundDownload/Source/AndroidFetchBackgroundDownload/Public/AndroidPlatformBackgroundHttpRequest.h, строка 21 · prototype

```
void FAndroidPlatformBackgroundHttpRequest::ResumeRequest()
```

[Разбор связанной реализации](symbols-0537.md#sym-536543)

<a id="sym-536649"></a>

## FAndroidPlatformBackgroundHttpRequest::CancelRequest

Plugins/Online/Android/AndroidFetchBackgroundDownload/Source/AndroidFetchBackgroundDownload/Public/AndroidPlatformBackgroundHttpRequest.h, строка 22 · prototype

```
void FAndroidPlatformBackgroundHttpRequest::CancelRequest()
```

[Разбор связанной реализации](symbols-0537.md#sym-536541)

<a id="sym-536650"></a>

## FAndroidPlatformBackgroundHttpRequest::ToJSon

Plugins/Online/Android/AndroidFetchBackgroundDownload/Source/AndroidFetchBackgroundDownload/Public/AndroidPlatformBackgroundHttpRequest.h, строка 24 · prototype

```
FString FAndroidPlatformBackgroundHttpRequest::ToJSon() const
```

[Разбор связанной реализации](symbols-0537.md#sym-536544)

<a id="sym-536651"></a>

## FAndroidPlatformBackgroundHttpRequest::GetDestinationLocation

Plugins/Online/Android/AndroidFetchBackgroundDownload/Source/AndroidFetchBackgroundDownload/Public/AndroidPlatformBackgroundHttpRequest.h, строка 26 · prototype

```
FString FAndroidPlatformBackgroundHttpRequest::GetDestinationLocation() const
```

[Разбор связанной реализации](symbols-0537.md#sym-536545)

<a id="sym-536652"></a>

## FAndroidPlatformBackgroundHttpRequest::UpdateDownloadProgress

Plugins/Online/Android/AndroidFetchBackgroundDownload/Source/AndroidFetchBackgroundDownload/Public/AndroidPlatformBackgroundHttpRequest.h, строка 28 · prototype

```
void FAndroidPlatformBackgroundHttpRequest::UpdateDownloadProgress(int64_t TotalDownloaded,int64_t DownloadedSinceLastUpdate)
```

[Разбор связанной реализации](symbols-0537.md#sym-536547)

<a id="sym-536653"></a>

## FAndroidPlatformBackgroundHttpRequest::SendDownloadProgressUpdate

Plugins/Online/Android/AndroidFetchBackgroundDownload/Source/AndroidFetchBackgroundDownload/Public/AndroidPlatformBackgroundHttpRequest.h, строка 29 · prototype

```
void FAndroidPlatformBackgroundHttpRequest::SendDownloadProgressUpdate()
```

[Разбор связанной реализации](symbols-0537.md#sym-536548)

<a id="sym-536654"></a>

## FAndroidPlatformBackgroundHttpRequest::GetPriorityAsAndroidPriority

Plugins/Online/Android/AndroidFetchBackgroundDownload/Source/AndroidFetchBackgroundDownload/Public/AndroidPlatformBackgroundHttpRequest.h, строка 32 · prototype

```
int FAndroidPlatformBackgroundHttpRequest::GetPriorityAsAndroidPriority() const
```

[Разбор связанной реализации](symbols-0537.md#sym-536546)

<a id="sym-536655"></a>

## FAndroidPlatformBackgroundHttpResponse::FAndroidPlatformBackgroundHttpResponse

Plugins/Online/Android/AndroidFetchBackgroundDownload/Source/AndroidFetchBackgroundDownload/Public/AndroidPlatformBackgroundHttpResponse.h, строка 16 · prototype

```
FAndroidPlatformBackgroundHttpResponse::FAndroidPlatformBackgroundHttpResponse(int32 ResponseCode,const FString & TempContentFilePath)
```

[Разбор связанной реализации](symbols-0537.md#sym-536549)

Комментарий исходника

```
Provide constructor to create an already
```

<a id="sym-536656"></a>

## FGooglePlayGamesWrapper::~FGooglePlayGamesWrapper

Plugins/Online/Android/OnlineSubsystemGooglePlay/Source/Private/GooglePlayGamesWrapper.cpp, строка 17 · function

```
FGooglePlayGamesWrapper::~FGooglePlayGamesWrapper()
```

Передаёт управление Reset без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 17–20

```
19 Вызывает Reset()
```

<a id="sym-536657"></a>

## FGooglePlayGamesWrapper::Init

Plugins/Online/Android/OnlineSubsystemGooglePlay/Source/Private/GooglePlayGamesWrapper.cpp, строка 22 · function

```
void FGooglePlayGamesWrapper::Init()
```

AST · строки 22–57

```
24 Если (JNIEnv* Env = FAndroidApplication::GetJavaEnv())
26   Записывает в PlayGamesWrapperClass значение UE::Jni::Class<UE::Jni::FGooglePlayGamesWrapper>
27   Вызывает UE_CLOG_ONLINE(PlayGamesWrapperClass == nullptr, Error, TEXT("Could not find com.epicgames.unreal.GooglePlayGamesWrapper class to interface with Java side"))
29   Если (PlayGamesWrapperClass)
31     Записывает в LoginMethodId значение FJavaWrapper::FindStaticMethod(Env, PlayGamesWrapperClass, "Login", "(JLandroid/app/Activity;Ljava/lang/String;Z)V", false)
32     Вызывает UE_CLOG_ONLINE(LoginMethodId == nullptr, Error, TEXT("Could not find \"Login\" Java method to interface with Java side"))
34     Записывает в RequestLeaderboardScoreId значение FJavaWrapper::FindStaticMethod(Env, PlayGamesWrapperClass, "RequestPlayerLeaderboardScore", "(JLandroid/app/Activity;Ljava/lang/String;)V", false)
35     Вызывает UE_CLOG_ONLINE(RequestLeaderboardScoreId == nullptr, Error, TEXT("Could not find \"RequestPlayerLeaderboardScore\" Java method to interface with Java side"))
37     Записывает в SubmitLeaderboardsScoresId значение FJavaWrapper::FindStaticMethod(Env, PlayGamesWrapperClass, "SubmitLeaderboardsScores", "(JLandroid/app/Activity;[Ljava/lang/String;[J)V", false)
38     Вызывает UE_CLOG_ONLINE(SubmitLeaderboardsScoresId == nullptr, Error, TEXT("Could not find \"SubmitLeaderboardsScores\" Java method to interface with Java side"))
40     Записывает в QueryAchievementsId значение FJavaWrapper::FindStaticMethod(Env, PlayGamesWrapperClass, "QueryAchievements", "(JLandroid/app/Activity;)V", false)
41     Вызывает UE_CLOG_ONLINE(QueryAchievementsId == nullptr, Error, TEXT("Could not find \"QueryAchievements\" Java method to interface with Java side"))
43     Записывает в WriteAchievementsId значение FJavaWrapper::FindStaticMethod(Env, PlayGamesWrapperClass, "WriteAchievements", "(JLandroid/app/Activity;[Ljava/lang/String;[I[I)V", false)
44     Вызывает UE_CLOG_ONLINE(WriteAchievementsId == nullptr, Error, TEXT("Could not find \"WriteAchievements\" Java method to interface with Java side"))
46     Записывает в ShowAchievementsUIId значение FJavaWrapper::FindStaticMethod(Env, PlayGamesWrapperClass, "ShowAchievementsUI", "(Landroid/app/Activity;)V", false)
47     Вызывает UE_CLOG_ONLINE(ShowAchievementsUIId == nullptr, Error, TEXT("Could not find \"ShowAchievementsUI\" Java method to interface with Java side"))
49     Записывает в ShowLeaderboardUIId значение FJavaWrapper::FindStaticMethod(Env, PlayGamesWrapperClass, "ShowLeaderboardUI", "(Landroid/app/Activity;Ljava/lang/String;)V", false)
50     Вызывает UE_CLOG_ONLINE(ShowLeaderboardUIId == nullptr, Error, TEXT("Could not find \"ShowLeaderboardUI\" Java method to interface with Java side"))
53 Иначе
55   Вызывает UE_LOG_ONLINE(Error, TEXT("Missing Java environment"))
```

<a id="sym-536658"></a>

## FGooglePlayGamesWrapper::Reset

Plugins/Online/Android/OnlineSubsystemGooglePlay/Source/Private/GooglePlayGamesWrapper.cpp, строка 59 · function

```
void FGooglePlayGamesWrapper::Reset()
```

AST · строки 59–69

```
61 Записывает в PlayGamesWrapperClass значение nullptr
62 Записывает в LoginMethodId значение nullptr
63 Записывает в RequestLeaderboardScoreId значение nullptr
64 Записывает в SubmitLeaderboardsScoresId значение nullptr
65 Записывает в QueryAchievementsId значение nullptr
66 Записывает в WriteAchievementsId значение nullptr
67 Записывает в ShowAchievementsUIId значение nullptr
68 Записывает в ShowLeaderboardUIId значение nullptr
```

<a id="sym-536659"></a>

## FGooglePlayGamesWrapper::Login

Plugins/Online/Android/OnlineSubsystemGooglePlay/Source/Private/GooglePlayGamesWrapper.cpp, строка 71 · function

```
bool FGooglePlayGamesWrapper::Login(FOnlineAsyncTaskGooglePlayLogin * Task,const FString & InAuthCodeClientId,bool InForceRefreshToken)
```

AST · строки 71–86

```
73 Если (PlayGamesWrapperClass != nullptr && LoginMethodId != nullptr)
75   Если (JNIEnv* Env = FAndroidApplication::GetJavaEnv())
77     Объявляет — FScopedJavaObject<jstring> AuthCodeClientId = FJavaHelper::ToJavaString(Env, InAuthCodeClientId);
78     Объявляет — jboolean ForceRefreshToken = InForceRefreshToken ? JNI_TRUE : JNI_FALSE;
80     Вызывает FJavaWrapper::CallStaticVoidMethod(Env, PlayGamesWrapperClass, LoginMethodId, reinterpret_cast<jlong>(Task), AndroidJavaEnv::GetGameActivityThis(), *AuthCodeClientId, ForceRefreshToken)
81     Возвращает true
84 Вызывает UE_LOG_ONLINE(Error, TEXT("Could not invoke Login Java method"))
85 Возвращает false
```

<a id="sym-536660"></a>

## FGooglePlayGamesWrapper::RequestLeaderboardScore

Plugins/Online/Android/OnlineSubsystemGooglePlay/Source/Private/GooglePlayGamesWrapper.cpp, строка 88 · function

```
bool FGooglePlayGamesWrapper::RequestLeaderboardScore(FOnlineAsyncTaskGooglePlayReadLeaderboard * Task,const FString & InLeaderboardId)
```

AST · строки 88–102

```
90 Если (PlayGamesWrapperClass != nullptr && RequestLeaderboardScoreId != nullptr)
92   Если (JNIEnv* Env = FAndroidApplication::GetJavaEnv())
94     Объявляет — FScopedJavaObject<jstring> LeaderboardId = FJavaHelper::ToJavaString(Env, InLeaderboardId);
96     Вызывает FJavaWrapper::CallStaticVoidMethod(Env, PlayGamesWrapperClass, RequestLeaderboardScoreId, reinterpret_cast<jlong>(Task), AndroidJavaEnv::GetGameActivityThis(), *LeaderboardId)
97     Возвращает true
100 Вызывает UE_LOG_ONLINE(Error, TEXT("Could not invoke RequestLeaderboardScore Java method"))
101 Возвращает false
```

<a id="sym-536661"></a>

## FGooglePlayGamesWrapper::FlushLeaderboardsScores

Plugins/Online/Android/OnlineSubsystemGooglePlay/Source/Private/GooglePlayGamesWrapper.cpp, строка 104 · function

```
bool FGooglePlayGamesWrapper::FlushLeaderboardsScores(FOnlineAsyncTaskGooglePlayFlushLeaderboards * Task,const TArray<FGooglePlayLeaderboardScore> & Scores)
```

AST · строки 104–133

```
106 Если (PlayGamesWrapperClass != nullptr && SubmitLeaderboardsScoresId != nullptr)
108   Если (JNIEnv* Env = FAndroidApplication::GetJavaEnv())
110     Объявляет — TArray<FStringView> LeaderboardIds;
111     Объявляет — auto UpdatedScores = NewScopedJavaObject(Env,Env->NewLongArray(Scores.Num()));
112     Вызывает LeaderboardIds.Reserve(Scores.Num())
114     Объявляет — jlong* UpdatedScoresArray = Env->GetLongArrayElements(*UpdatedScores, NULL);
116     Цикл — for (int32 Idx = 0; Idx < Scores.Num(); ++Idx)
118       Объявляет — const FGooglePlayLeaderboardScore& Score = Scores[Idx];
119       Вызывает LeaderboardIds.Add(Score.GooglePlayLeaderboardId)
120       Записывает в UpdatedScoresArray[Idx] значение (jlong)Score.Score
123     Вызывает Env->ReleaseLongArrayElements(*UpdatedScores, UpdatedScoresArray, 0)
125     Объявляет — FScopedJavaObject<jobjectArray> LeaderboardIdsArray = FJavaHelper::ToJavaStringArray(Env, LeaderboardIds);
127     Вызывает FJavaWrapper::CallStaticVoidMethod(Env, PlayGamesWrapperClass, SubmitLeaderboardsScoresId, reinterpret_cast<jlong>(Task), AndroidJavaEnv::GetGameActivityThis(), *LeaderboardIdsArray, *UpdatedScores)
128     Возвращает true
131 Вызывает UE_LOG_ONLINE(Error, TEXT("Could not invoke SubmitLeaderboardsScores Java method"))
132 Возвращает false
```

<a id="sym-536662"></a>

## FGooglePlayGamesWrapper::ShowLeaderboardUI

Plugins/Online/Android/OnlineSubsystemGooglePlay/Source/Private/GooglePlayGamesWrapper.cpp, строка 135 · function

```
bool FGooglePlayGamesWrapper::ShowLeaderboardUI(const FString & InLeaderboardId)
```

AST · строки 135–149

```
137 Если (PlayGamesWrapperClass != nullptr && ShowLeaderboardUIId != nullptr)
139   Если (JNIEnv* Env = FAndroidApplication::GetJavaEnv())
141     Объявляет — FScopedJavaObject<jstring> LeaderboardId = FJavaHelper::ToJavaString(Env, InLeaderboardId);
143     Вызывает FJavaWrapper::CallStaticVoidMethod(Env, PlayGamesWrapperClass, ShowLeaderboardUIId, AndroidJavaEnv::GetGameActivityThis(), *LeaderboardId)
144     Возвращает true
147 Вызывает UE_LOG_ONLINE(Error, TEXT("Could not invoke ShowLeaderboardUI Java method"))
148 Возвращает false
```

<a id="sym-536663"></a>

## FGooglePlayGamesWrapper::QueryAchievements

Plugins/Online/Android/OnlineSubsystemGooglePlay/Source/Private/GooglePlayGamesWrapper.cpp, строка 151 · function

```
bool FGooglePlayGamesWrapper::QueryAchievements(FOnlineAsyncTaskGooglePlayQueryAchievements * Task)
```

AST · строки 151–163

```
153 Если (PlayGamesWrapperClass != nullptr && QueryAchievementsId != nullptr)
155   Если (JNIEnv* Env = FAndroidApplication::GetJavaEnv())
157     Вызывает FJavaWrapper::CallStaticVoidMethod(Env, PlayGamesWrapperClass, QueryAchievementsId, reinterpret_cast<jlong>(Task), AndroidJavaEnv::GetGameActivityThis())
158     Возвращает true
161 Вызывает UE_LOG_ONLINE(Error, TEXT("Could not invoke QueryAchievements Java method"))
162 Возвращает false
```

<a id="sym-536664"></a>

## FGooglePlayGamesWrapper::WriteAchievements

Plugins/Online/Android/OnlineSubsystemGooglePlay/Source/Private/GooglePlayGamesWrapper.cpp, строка 165 · function

```
bool FGooglePlayGamesWrapper::WriteAchievements(FOnlineAsyncTaskGooglePlayWriteAchievements * Task,const TArray<FGooglePlayAchievementWriteData> & WriteAchievementsData)
```

AST · строки 165–203

```
167 Если (PlayGamesWrapperClass != nullptr && WriteAchievementsId != nullptr)
169   Если (JNIEnv* Env = FAndroidApplication::GetJavaEnv())
171     Объявляет — FScopedJavaObject<jobjectArray> AchievementIds = NewScopedJavaObject(Env, Env->NewObjectArray(WriteAchievementsData.Num(), FJavaWrapper::JavaStringClass, NULL));
172     Объявляет — FScopedJavaObject<jintArray> Actions = NewScopedJavaObject(Env, Env->NewIntArray(WriteAchievementsData.Num()));
173     Объявляет — FScopedJavaObject<jintArray> Steps = NewScopedJavaObject(Env, Env->NewIntArray(WriteAchievementsData.Num()));
175     Объявляет — jint* ActionsData = Env->GetIntArrayElements(*Actions, NULL);
176     Объявляет — jint* StepsData = Env->GetIntArrayElements(*Steps, NULL);
178     Цикл — for (int32 Idx = 0; Idx < WriteAchievementsData.Num(); ++Idx)
180       Объявляет — const FGooglePlayAchievementWriteData& Entry = WriteAchievementsData[Idx];
182       Объявляет — jstring Id = Env->NewStringUTF((const char*)StringCast<UTF8CHAR>(*Entry.GooglePlayAchievementId).Get());
183       Вызывает Env->SetObjectArrayElement(*AchievementIds, Idx, Id)
184       Вызывает Env->DeleteLocalRef(Id)
186       Записывает в ActionsData[Idx] значение static_cast<jint>(Entry.Action)
187       Записывает в StepsData[Idx] значение static_cast<jint>(Entry.Steps)
190     Вызывает Env->ReleaseIntArrayElements(*Actions, ActionsData, JNI_COMMIT)
191     Вызывает Env->ReleaseIntArrayElements(*Steps, StepsData, JNI_COMMIT)
193     Вызывает FJavaWrapper::CallStaticVoidMethod(Env, PlayGamesWrapperClass, WriteAchievementsId, reinterpret_cast<jlong>(Task), AndroidJavaEnv::GetGameActivityThis(), *AchievementIds, *Actions, *Steps)
195     Вызывает Env->ReleaseIntArrayElements(*Actions, ActionsData, JNI_ABORT)
196     Вызывает Env->ReleaseIntArrayElements(*Steps, StepsData, JNI_ABORT)
198     Возвращает true
201 Вызывает UE_LOG_ONLINE(Error, TEXT("Could not invoke WriteAchievements Java method"))
202 Возвращает false
```

<a id="sym-536665"></a>

## FGooglePlayGamesWrapper::ShowAchievementsUI

Plugins/Online/Android/OnlineSubsystemGooglePlay/Source/Private/GooglePlayGamesWrapper.cpp, строка 205 · function

```
bool FGooglePlayGamesWrapper::ShowAchievementsUI()
```

AST · строки 205–217

```
207 Если (PlayGamesWrapperClass != nullptr && ShowAchievementsUIId != nullptr)
209   Если (JNIEnv* Env = FAndroidApplication::GetJavaEnv())
211     Вызывает FJavaWrapper::CallStaticVoidMethod(Env, PlayGamesWrapperClass, ShowAchievementsUIId, AndroidJavaEnv::GetGameActivityThis())
212     Возвращает true
215 Вызывает UE_LOG_ONLINE(Error, TEXT("Could not invoke ShowAchievementsUI Java method"))
216 Возвращает false
```

<a id="sym-536666"></a>

## UE::Jni::FGooglePlayGamesWrapper::nativeLoginSuccess

Plugins/Online/Android/OnlineSubsystemGooglePlay/Source/Private/GooglePlayGamesWrapper.cpp, строка 219 · function

```
void JNICALL UE::Jni::FGooglePlayGamesWrapper::nativeLoginSuccess(JNIEnv * jEnv,jclass,jlong TaskPtr,jstring InPlayerId,jstring InPlayerDisplayName,jstring InAuthCode)
```

Границы Ctags · строки 219–234

```
221 Объявляет — FOnlineAsyncTaskGooglePlayLogin* Task = reinterpret_cast<FOnlineAsyncTaskGooglePlayLogin*>(TaskPtr);
223 Объявляет — FString PlayerId = FJavaHelper::FStringFromParam(jEnv, InPlayerId);
224 Объявляет — FString PlayerDisplayName = FJavaHelper::FStringFromParam(jEnv, InPlayerDisplayName);
225 Объявляет — FString AuthCode = FJavaHelper::FStringFromParam(jEnv, InAuthCode);
227 Вызывает checkf(!PlayerId.IsEmpty(), TEXT("PlayerId cannot be empty after a successful login"))
229 Вызывает UE_LOG_ONLINE(Verbose, TEXT("nativeLoginSuccess PlayerId: %s Alias: %s Token: %s"), *PlayerId, *PlayerDisplayName , *AuthCode)
231 Вызывает Task->SetLoginData(MoveTemp(PlayerId), MoveTemp(PlayerDisplayName), MoveTemp(AuthCode))
232 Записывает в Task->bWasSuccessful значение true
233 Записывает в Task->bIsComplete значение true
```

<a id="sym-536667"></a>

## UE::Jni::FGooglePlayGamesWrapper::nativeLoginFailed

Plugins/Online/Android/OnlineSubsystemGooglePlay/Source/Private/GooglePlayGamesWrapper.cpp, строка 236 · function

```
void JNICALL UE::Jni::FGooglePlayGamesWrapper::nativeLoginFailed(JNIEnv * jEnv,jclass,jlong TaskPtr)
```

Границы Ctags · строки 236–244

```
238 Объявляет — FOnlineAsyncTaskGooglePlayLogin* Task = reinterpret_cast<FOnlineAsyncTaskGooglePlayLogin*>(TaskPtr);
240 Вызывает UE_LOG_ONLINE(Verbose, TEXT("nativeLoginFailed"))
242 Записывает в Task->bWasSuccessful значение false
243 Записывает в Task->bIsComplete значение true
```

<a id="sym-536668"></a>

## UE::Jni::FGooglePlayGamesWrapper::nativeLeaderboardRequestSuccess

Plugins/Online/Android/OnlineSubsystemGooglePlay/Source/Private/GooglePlayGamesWrapper.cpp, строка 246 · function

```
void JNICALL UE::Jni::FGooglePlayGamesWrapper::nativeLeaderboardRequestSuccess(JNIEnv * jEnv,jclass,jlong TaskPtr,jstring InDisplayName,jstring InPlayerId,jlong InRank,jlong InRawScore)
```

Границы Ctags · строки 246–260

```
248 Объявляет — FOnlineAsyncTaskGooglePlayReadLeaderboard* Task = reinterpret_cast<FOnlineAsyncTaskGooglePlayReadLeaderboard*>(TaskPtr);
250 Объявляет — FString DisplayName = FJavaHelper::FStringFromParam(jEnv, InDisplayName);
251 Объявляет — FString PlayerId = FJavaHelper::FStringFromParam(jEnv, InPlayerId);
252 Объявляет — int64 Rank = (int64)InRank;
253 Объявляет — int64 RawScore = (int64)InRawScore;
255 Вызывает UE_LOG_ONLINE(Verbose, TEXT("nativeLeaderboardRequestSuccess Alias: %s PlayerId: %s Rank: %lld RawScore: %lld"), *DisplayName, *PlayerId, Rank, RawScore)
257 Вызывает Task->AddScore(DisplayName, PlayerId, Rank, RawScore)
258 Записывает в Task->bWasSuccessful значение true
259 Записывает в Task->bIsComplete значение true
```

<a id="sym-536669"></a>

## UE::Jni::FGooglePlayGamesWrapper::nativeLeaderboardRequestFailed

Plugins/Online/Android/OnlineSubsystemGooglePlay/Source/Private/GooglePlayGamesWrapper.cpp, строка 262 · function

```
void JNICALL UE::Jni::FGooglePlayGamesWrapper::nativeLeaderboardRequestFailed(JNIEnv * jEnv,jclass,jlong TaskPtr)
```

Границы Ctags · строки 262–270

```
264 Объявляет — FOnlineAsyncTaskGooglePlayReadLeaderboard* Task = reinterpret_cast<FOnlineAsyncTaskGooglePlayReadLeaderboard*>(TaskPtr);
266 Вызывает UE_LOG_ONLINE(Verbose, TEXT("nativeLeaderboardRequestFailed"))
268 Записывает в Task->bWasSuccessful значение false
269 Записывает в Task->bIsComplete значение true
```

<a id="sym-536670"></a>

## UE::Jni::FGooglePlayGamesWrapper::nativeFlushLeaderboardsCompleted

Plugins/Online/Android/OnlineSubsystemGooglePlay/Source/Private/GooglePlayGamesWrapper.cpp, строка 272 · function

```
void JNICALL UE::Jni::FGooglePlayGamesWrapper::nativeFlushLeaderboardsCompleted(JNIEnv * jEnv,jclass,jlong TaskPtr,jboolean InSuccess)
```

Границы Ctags · строки 272–281

```
274 Объявляет — bool Success = (InSuccess != JNI_FALSE);
275 Объявляет — FOnlineAsyncTaskGooglePlayFlushLeaderboards* Task = reinterpret_cast<FOnlineAsyncTaskGooglePlayFlushLeaderboards*>(TaskPtr);
277 Вызывает UE_LOG_ONLINE(Verbose, TEXT("nativeFlushLeaderboardsCompleted %s"), *LexToString(Success))
279 Записывает в Task->bWasSuccessful значение Success
280 Записывает в Task->bIsComplete значение true
```

<a id="sym-536671"></a>

## UE::Jni::FGooglePlayGamesWrapper::nativeQueryAchievementsSuccess

Plugins/Online/Android/OnlineSubsystemGooglePlay/Source/Private/GooglePlayGamesWrapper.cpp, строка 284 · function

```
void JNICALL UE::Jni::FGooglePlayGamesWrapper::nativeQueryAchievementsSuccess(JNIEnv * jEnv,jclass,jlong TaskPtr,Java::Lang::TArray<jstring> * InAchievementIds,Java::Lang::TArray<jint> * InTypes,Java::Lang::TArray<jint> * InSteps,Java::Lang::TArray<jint> * InTotalSteps,Java::Lang::TArray<jstring> * InTitles,Java::Lang::TArray<jstring> * InDescriptions,Java::Lang::TArray<jboolean> * InIsHidden,Java::Lang::TArray<jlong> * InLastUpdatedTimestamps)
```

Границы Ctags · строки 284–358

```
286 Объявляет — FOnlineAsyncTaskGooglePlayQueryAchievements* Task = reinterpret_cast<FOnlineAsyncTaskGooglePlayQueryAchievements*>(TaskPtr);
288 Вызывает UE_LOG_ONLINE(Verbose, TEXT("nativeQueryAchievementsSuccess"))
290 Объявляет — jsize AchievementIdsCount = jEnv->GetArrayLength(InAchievementIds);
291 Объявляет — jsize TypesCount = jEnv->GetArrayLength(InTypes);
292 Объявляет — jsize StepsCount = jEnv->GetArrayLength(InSteps);
293 Объявляет — jsize TotalStepsCount = jEnv->GetArrayLength(InTotalSteps);
294 Объявляет — jsize TitlesCount = jEnv->GetArrayLength(InTitles);
295 Объявляет — jsize DescriptionsCount = jEnv->GetArrayLength(InDescriptions);
296 Объявляет — jsize IsHiddenCount = jEnv->GetArrayLength(InIsHidden);
297 Объявляет — jsize LastUpdatedTimestampsCount = jEnv->GetArrayLength(InLastUpdatedTimestamps);
299 Вызывает ensure( (AchievementIdsCount == TypesCount) && (AchievementIdsCount == StepsCount) && (AchievementIdsCount == TotalStepsCount) && (AchievementIdsCount == TitlesCount) && (AchievementIdsCount == DescriptionsCount) && (AchievementIdsCount == IsHiddenCount) && (AchievementIdsCount == LastUpdatedTimestampsCount) )
307 Объявляет — jint* Types = jEnv->GetIntArrayElements(InTypes, NULL);
308 Объявляет — jint* Steps = jEnv->GetIntArrayElements(InSteps, NULL);
309 Объявляет — jint* TotalSteps = jEnv->GetIntArrayElements(InTotalSteps, NULL);
310 Объявляет — jboolean* IsHidden = jEnv->GetBooleanArrayElements(InIsHidden, NULL);
311 Объявляет — jlong* LastUpdatedTimestamps = jEnv->GetLongArrayElements(InLastUpdatedTimestamps, NULL);
313 Объявляет — TArray<FOnlineAchievementGooglePlay> AchievementData;
314 Вызывает AchievementData.Reserve(AchievementIdsCount)
316 Объявляет — TArray<FOnlineAchievementDesc> AchievementDesc;
317 Вызывает AchievementDesc.Reserve(AchievementIdsCount)
319 Цикл — for (jsize Idx = 0; Idx < AchievementIdsCount; Idx++)
321   Объявляет — FOnlineAchievementGooglePlay Achievement;
322   Выбор ветви — switch(Types[Idx])
324     Ветка 0
325       Записывает в Achievement.Type значение EGooglePlayAchievementType::Standard
326       Записывает в Achievement.Progress значение Steps[Idx] == 1? 100.f : 0.f
327       Выходит из ближайшего цикла или switch — break;
328     Ветка 1
329       Записывает в Achievement.Type значение EGooglePlayAchievementType::Incremental
330       Записывает в Achievement.Progress значение (float)(100. * Steps[Idx] / TotalSteps[Idx])
331       Выходит из ближайшего цикла или switch — break;
332     Ветка default
333       Вызывает UE_LOG_ONLINE(Warning, TEXT("Unexpected achievement type"))
334       Переходит к следующей итерации — continue;
336   Записывает в Achievement.Id значение FJavaHelper::FStringFromLocalRef(jEnv, (jstring)jEnv->GetObjectArrayElement(InAchievementIds, Idx))
337   Записывает в Achievement.TotalSteps значение (int32)TotalSteps[Idx]
338   Вызывает AchievementData.Add(MoveTemp(Achievement))
340   Объявляет — FOnlineAchievementDesc& Desc = AchievementDesc.AddDefaulted_GetRef();
341   Записывает в Desc.Title значение FText::FromString(FJavaHelper::FStringFromLocalRef(jEnv, (jstring)jEnv->GetObjectArrayElement(InTitles, Idx)))
342   Записывает в Desc.LockedDesc значение FText::FromString(FJavaHelper::FStringFromLocalRef(jEnv, (jstring)jEnv->GetObjectArrayElement(InDescriptions, Idx)))
343   Записывает в Desc.UnlockedDesc значение Desc.LockedDesc
344   Записывает в Desc.bIsHidden значение IsHidden[Idx] != JNI_FALSE
345   Записывает в Desc.UnlockTime значение FDateTime::FromUnixTimestamp(LastUpdatedTimestamps[Idx])
348 Вызывает jEnv->ReleaseIntArrayElements(InTypes, Types, JNI_ABORT)
349 Вызывает jEnv->ReleaseIntArrayElements(InSteps, Steps, JNI_ABORT)
350 Вызывает jEnv->ReleaseIntArrayElements(InTotalSteps, TotalSteps, JNI_ABORT)
351 Вызывает jEnv->ReleaseBooleanArrayElements(InIsHidden, IsHidden, JNI_ABORT)
352 Вызывает jEnv->ReleaseLongArrayElements(InLastUpdatedTimestamps, LastUpdatedTimestamps, JNI_ABORT)
354 Вызывает Task->SetAchievementsData(MoveTemp(AchievementData), MoveTemp(AchievementDesc))
356 Записывает в Task->bWasSuccessful значение true
357 Записывает в Task->bIsComplete значение true
```

<a id="sym-536672"></a>

## UE::Jni::FGooglePlayGamesWrapper::nativeQueryAchievementsFailed

Plugins/Online/Android/OnlineSubsystemGooglePlay/Source/Private/GooglePlayGamesWrapper.cpp, строка 361 · function

```
void JNICALL UE::Jni::FGooglePlayGamesWrapper::nativeQueryAchievementsFailed(JNIEnv * jEnv,jclass,jlong TaskPtr)
```

Границы Ctags · строки 361–369

```
363 Объявляет — FOnlineAsyncTaskGooglePlayQueryAchievements* Task = reinterpret_cast<FOnlineAsyncTaskGooglePlayQueryAchievements*>(TaskPtr);
365 Вызывает UE_LOG_ONLINE(Verbose, TEXT("nativeQueryAchievementsFailed"))
367 Записывает в Task->bWasSuccessful значение false
368 Записывает в Task->bIsComplete значение true
```

<a id="sym-536673"></a>

## UE::Jni::FGooglePlayGamesWrapper::nativeWriteAchievementsCompleted

Plugins/Online/Android/OnlineSubsystemGooglePlay/Source/Private/GooglePlayGamesWrapper.cpp, строка 371 · function

```
void JNICALL UE::Jni::FGooglePlayGamesWrapper::nativeWriteAchievementsCompleted(JNIEnv * jEnv,jclass,jlong TaskPtr,Java::Lang::TArray<jstring> * InSucceeded)
```

Границы Ctags · строки 371–380

```
373 Объявляет — FOnlineAsyncTaskGooglePlayWriteAchievements* Task = reinterpret_cast<FOnlineAsyncTaskGooglePlayWriteAchievements*>(TaskPtr);
375 Объявляет — TArray<FString> Succeeded = FJavaHelper::ObjectArrayToFStringTArray(jEnv, InSucceeded);
376 Вызывает UE_LOG_ONLINE(Verbose, TEXT("nativeWriteAchievementsCompleted Succeeded: %s"), *FString::Join(Succeeded, TEXT(", ")))
378 Записывает в Task->bWasSuccessful значение Task->SetSucceeded(Succeeded)
379 Записывает в Task->bIsComplete значение true
```

<a id="sym-536674"></a>

## FGooglePlayGamesWrapper::FGooglePlayGamesWrapper

Plugins/Online/Android/OnlineSubsystemGooglePlay/Source/Private/GooglePlayGamesWrapper.h, строка 23 · prototype

```
FGooglePlayGamesWrapper::FGooglePlayGamesWrapper()
```

Явное объявление · строки 23–23

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-536675"></a>

## FGooglePlayGamesWrapper::FGooglePlayGamesWrapper

Plugins/Online/Android/OnlineSubsystemGooglePlay/Source/Private/GooglePlayGamesWrapper.h, строка 24 · prototype

```
FGooglePlayGamesWrapper::FGooglePlayGamesWrapper(const FGooglePlayGamesWrapper & Other)
```

Явное объявление · строки 24–24

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-536676"></a>

## FGooglePlayGamesWrapper::operator =

Plugins/Online/Android/OnlineSubsystemGooglePlay/Source/Private/GooglePlayGamesWrapper.h, строка 25 · prototype

```
FGooglePlayGamesWrapper & FGooglePlayGamesWrapper::operator =(const FGooglePlayGamesWrapper & Other)
```

Явное объявление · строки 25–25

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-536677"></a>

## FGooglePlayGamesWrapper::~FGooglePlayGamesWrapper

Plugins/Online/Android/OnlineSubsystemGooglePlay/Source/Private/GooglePlayGamesWrapper.h, строка 26 · prototype

```
FGooglePlayGamesWrapper::~FGooglePlayGamesWrapper()
```

[Разбор связанной реализации](symbols-0537.md#sym-536656)

<a id="sym-536678"></a>

## FGooglePlayGamesWrapper::Init

Plugins/Online/Android/OnlineSubsystemGooglePlay/Source/Private/GooglePlayGamesWrapper.h, строка 28 · prototype

```
void FGooglePlayGamesWrapper::Init()
```

[Разбор связанной реализации](symbols-0537.md#sym-536657)

<a id="sym-536679"></a>

## FGooglePlayGamesWrapper::Reset

Plugins/Online/Android/OnlineSubsystemGooglePlay/Source/Private/GooglePlayGamesWrapper.h, строка 29 · prototype

```
void FGooglePlayGamesWrapper::Reset()
```

[Разбор связанной реализации](symbols-0537.md#sym-536658)

<a id="sym-536680"></a>

## FGooglePlayGamesWrapper::Login

Plugins/Online/Android/OnlineSubsystemGooglePlay/Source/Private/GooglePlayGamesWrapper.h, строка 31 · prototype

```
bool FGooglePlayGamesWrapper::Login(FOnlineAsyncTaskGooglePlayLogin * Task,const FString & InAuthCodeClientId,bool InForceRefreshToken)
```

[Разбор связанной реализации](symbols-0537.md#sym-536659)

<a id="sym-536681"></a>

## FGooglePlayGamesWrapper::RequestLeaderboardScore

Plugins/Online/Android/OnlineSubsystemGooglePlay/Source/Private/GooglePlayGamesWrapper.h, строка 32 · prototype

```
bool FGooglePlayGamesWrapper::RequestLeaderboardScore(FOnlineAsyncTaskGooglePlayReadLeaderboard * Task,const FString & LeaderboardId)
```

[Разбор связанной реализации](symbols-0537.md#sym-536660)

<a id="sym-536682"></a>

## FGooglePlayGamesWrapper::FlushLeaderboardsScores

Plugins/Online/Android/OnlineSubsystemGooglePlay/Source/Private/GooglePlayGamesWrapper.h, строка 33 · prototype

```
bool FGooglePlayGamesWrapper::FlushLeaderboardsScores(FOnlineAsyncTaskGooglePlayFlushLeaderboards * Task,const TArray<FGooglePlayLeaderboardScore> & Scores)
```

[Разбор связанной реализации](symbols-0537.md#sym-536661)

<a id="sym-536683"></a>

## FGooglePlayGamesWrapper::QueryAchievements

Plugins/Online/Android/OnlineSubsystemGooglePlay/Source/Private/GooglePlayGamesWrapper.h, строка 34 · prototype

```
bool FGooglePlayGamesWrapper::QueryAchievements(FOnlineAsyncTaskGooglePlayQueryAchievements * Task)
```

[Разбор связанной реализации](symbols-0537.md#sym-536663)

<a id="sym-536684"></a>

## FGooglePlayGamesWrapper::WriteAchievements

Plugins/Online/Android/OnlineSubsystemGooglePlay/Source/Private/GooglePlayGamesWrapper.h, строка 35 · prototype

```
bool FGooglePlayGamesWrapper::WriteAchievements(FOnlineAsyncTaskGooglePlayWriteAchievements * Task,const TArray<FGooglePlayAchievementWriteData> & WriteAchievementsData)
```

[Разбор связанной реализации](symbols-0537.md#sym-536664)

<a id="sym-536685"></a>

## FGooglePlayGamesWrapper::ShowAchievementsUI

Plugins/Online/Android/OnlineSubsystemGooglePlay/Source/Private/GooglePlayGamesWrapper.h, строка 36 · prototype

```
bool FGooglePlayGamesWrapper::ShowAchievementsUI()
```

[Разбор связанной реализации](symbols-0537.md#sym-536665)

<a id="sym-536686"></a>

## FGooglePlayGamesWrapper::ShowLeaderboardUI

Plugins/Online/Android/OnlineSubsystemGooglePlay/Source/Private/GooglePlayGamesWrapper.h, строка 37 · prototype

```
bool FGooglePlayGamesWrapper::ShowLeaderboardUI(const FString & LeaderboardName)
```

[Разбор связанной реализации](symbols-0537.md#sym-536662)

<a id="sym-536687"></a>

## FOnlineAchievementsGooglePlay::FOnlineAchievementsGooglePlay

Plugins/Online/Android/OnlineSubsystemGooglePlay/Source/Private/OnlineAchievementsInterfaceGooglePlay.cpp, строка 10 · function

```
FOnlineAchievementsGooglePlay::FOnlineAchievementsGooglePlay(FOnlineSubsystemGooglePlay * InSubsystem)
```

AST · строки 10–14

```
11 Инициализирует — : Subsystem(InSubsystem)
12 Пустое тело функции.
```

<a id="sym-536688"></a>

## FOnlineAchievementsGooglePlay::GetUnrealAchievementIdFromGoogleAchievementId

Plugins/Online/Android/OnlineSubsystemGooglePlay/Source/Private/OnlineAchievementsInterfaceGooglePlay.cpp, строка 16 · function

```
TOptional<FString> FOnlineAchievementsGooglePlay::GetUnrealAchievementIdFromGoogleAchievementId(const UAndroidRuntimeSettings * Settings,const FString & GoogleId)
```

AST · строки 16–26

```
18 Перебор — for(const auto& Mapping : Settings->AchievementMap)
20   Если (Mapping.AchievementID == GoogleId)
22     Возвращает Mapping.Name
25 Возвращает NullOpt
```

<a id="sym-536689"></a>

## FOnlineAchievementsGooglePlay::GetGoogleAchievementIdFromUnrealAchievementId

Plugins/Online/Android/OnlineSubsystemGooglePlay/Source/Private/OnlineAchievementsInterfaceGooglePlay.cpp, строка 28 · function

```
TOptional<FString> FOnlineAchievementsGooglePlay::GetGoogleAchievementIdFromUnrealAchievementId(const UAndroidRuntimeSettings * Settings,const FString & UnrealId)
```

AST · строки 28–38

```
30 Перебор — for(const auto& Mapping : Settings->AchievementMap)
32   Если (Mapping.Name == UnrealId)
34     Возвращает Mapping.AchievementID
37 Возвращает NullOpt
```

<a id="sym-536690"></a>

## FOnlineAchievementsGooglePlay::QueryAchievements

Plugins/Online/Android/OnlineSubsystemGooglePlay/Source/Private/OnlineAchievementsInterfaceGooglePlay.cpp, строка 40 · function

```
void FOnlineAchievementsGooglePlay::QueryAchievements(const FUniqueNetId & PlayerId,const FOnQueryAchievementsCompleteDelegate & Delegate)
```

AST · строки 40–50

```
42 Если (!IsLocalPlayer(PlayerId))
44   Вызывает UE_LOG_ONLINE_ACHIEVEMENTS(Warning, TEXT("QueryAchievements failed because was called using non local player or local player is not logged in"))
45   Вызывает Delegate.ExecuteIfBound(PlayerId, false)
46   Завершает вызов без значения
49 Вызывает Subsystem->QueueAsyncTask(new FOnlineAsyncTaskGooglePlayQueryAchievements(Subsystem, PlayerId.AsShared(), Delegate))
```

<a id="sym-536691"></a>

## FOnlineAchievementsGooglePlay::IsLocalPlayer

Plugins/Online/Android/OnlineSubsystemGooglePlay/Source/Private/OnlineAchievementsInterfaceGooglePlay.cpp, строка 52 · function

```
bool FOnlineAchievementsGooglePlay::IsLocalPlayer(const FUniqueNetId & PlayerId) const
```

AST · строки 52–61

```
54 Если (!PlayerId.IsValid())
56   Возвращает false
58 Объявляет — FOnlineIdentityGooglePlayPtr IdentityInt = Subsystem->GetIdentityGooglePlay();
59 Объявляет — FUniqueNetIdPtr LocalPlayerNetId = IdentityInt->GetUniquePlayerId(0);
60 Возвращает LocalPlayerNetId? *LocalPlayerNetId == PlayerId : false
```

<a id="sym-536692"></a>

## FOnlineAchievementsGooglePlay::QueryAchievementDescriptions

Plugins/Online/Android/OnlineSubsystemGooglePlay/Source/Private/OnlineAchievementsInterfaceGooglePlay.cpp, строка 63 · function

```
void FOnlineAchievementsGooglePlay::QueryAchievementDescriptions(const FUniqueNetId & PlayerId,const FOnQueryAchievementsCompleteDelegate & Delegate)
```

Передаёт управление QueryAchievements с аргументами  PlayerId, Delegate . Сам вызов записан как отдельная инструкция.

AST · строки 63–67

```
66 Вызывает QueryAchievements( PlayerId, Delegate )
```

<a id="sym-536693"></a>

## FOnlineAchievementsGooglePlay::FinishAchievementWrite

Plugins/Online/Android/OnlineSubsystemGooglePlay/Source/Private/OnlineAchievementsInterfaceGooglePlay.cpp, строка 69 · function

```
void FOnlineAchievementsGooglePlay::FinishAchievementWrite(const FUniqueNetId & PlayerId,const bool bWasSuccessful,FOnlineAchievementsWriteRef WriteObject,FOnAchievementsWrittenDelegate Delegate)
```

AST · строки 69–182

```
77 Если (Achievements.IsEmpty())
79   Вызывает Delegate.ExecuteIfBound(PlayerId, false)
80   Завершает вызов без значения
83 Объявляет — TArray<FGooglePlayAchievementWriteData> AchievementData;
85 Объявляет — auto Settings = GetDefault<UAndroidRuntimeSettings>();
86 Объявляет — bool bAllSucceeded = true;
88 Перебор — for (auto& [Key, Stat] : WriteObject->Properties)
91   Объявляет — const FOnlineAchievementGooglePlay* Achievement = Achievements.FindByPredicate([KeyTemp = Key](const FOnlineAchievement& Achievement) { return Achievement.Id == KeyTemp;} );
93   Если (!Achievement)
95     Вызывает UE_LOG_ONLINE_ACHIEVEMENTS(Error, TEXT("Unknown achievement id: %s"), *Key)
96     Записывает в bAllSucceeded значение false
97     Переходит к следующей итерации — continue;
100   Объявляет — TOptional<FString> GoogleAchievementId = GetGoogleAchievementIdFromUnrealAchievementId(Settings, Achievement->Id);
101   Если (!GoogleAchievementId)
103     Вызывает UE_LOG_ONLINE_ACHIEVEMENTS(Error, TEXT("No Google achievement Id for achievement id: %s"), *Key)
104     Записывает в bAllSucceeded значение false
105     Переходит к следующей итерации — continue;
108   Объявляет — float PercentComplete = 0.0f;
111   Выбор ветви — switch (Stat.GetType())
113     Ветка EOnlineKeyValuePairDataType::Int32
115       Объявляет — int32 Value;
116       Вызывает Stat.GetValue(Value)
117       Записывает в PercentComplete значение (float)Value
118       Выходит из ближайшего цикла или switch — break;
120     Ветка EOnlineKeyValuePairDataType::Float
122       Объявляет — float Value;
123       Вызывает Stat.GetValue(Value)
124       Записывает в PercentComplete значение Value
125       Выходит из ближайшего цикла или switch — break;
127     Ветка default
129       Записывает в bAllSucceeded значение true
130       Вызывает UE_LOG_ONLINE_ACHIEVEMENTS(Error, TEXT("FOnlineAchievementsGooglePlay Trying to write an achievement with incompatible format. Not a float or int"))
131       Переходит к следующей итерации — continue;
136   Выбор ветви — switch(Achievement->Type)
138     Ветка EGooglePlayAchievementType::Incremental
140       Объявляет — float StepFraction = (PercentComplete / 100.0f) * Achievement->TotalSteps;
141       Объявляет — int RoundedSteps = FMath::RoundToInt(StepFraction);
143       Если (RoundedSteps > 0)
145         Вызывает UE_LOG_ONLINE_ACHIEVEMENTS(Log, TEXT("  Incremental: setting progress to %d"), RoundedSteps)
146         Объявляет — FGooglePlayAchievementWriteData& Entry = AchievementData.Emplace_GetRef();
147         Записывает в Entry.GooglePlayAchievementId значение *GoogleAchievementId
148         Записывает в Entry.Action значение FGooglePlayAchievementWriteAction::WriteSteps
149         Записывает в Entry.Steps значение RoundedSteps
151       Иначе
153         Вызывает UE_LOG_ONLINE_ACHIEVEMENTS(Log, TEXT("  Incremental: not setting progress to %d"), RoundedSteps)
155       Выходит из ближайшего цикла или switch — break;
158     Ветка EGooglePlayAchievementType::Standard
161       Если (PercentComplete >= 100.0f)
163         Вызывает UE_LOG_ONLINE_ACHIEVEMENTS(Log, TEXT("  Standard: unlocking"))
164         Объявляет — FGooglePlayAchievementWriteData& Entry = AchievementData.Emplace_GetRef();
165         Записывает в Entry.GooglePlayAchievementId значение *GoogleAchievementId
166         Записывает в Entry.Action значение FGooglePlayAchievementWriteAction::Unlock
168       Выходит из ближайшего цикла или switch — break;
173 Если (AchievementData.IsEmpty())
175   Вызывает Delegate.ExecuteIfBound(PlayerId, bAllSucceeded)
177 Иначе
179   Объявляет — auto QueryTask = new FOnlineAsyncTaskGooglePlayWriteAchievements(Subsystem, PlayerId.AsShared(), MoveTemp(AchievementData), Delegate);
180   Вызывает Subsystem->QueueAsyncTask(QueryTask)
```

<a id="sym-536694"></a>

## FOnlineAchievementsGooglePlay::FinishAchievementWrite::__anonf841fa300102

Plugins/Online/Android/OnlineSubsystemGooglePlay/Source/Private/OnlineAchievementsInterfaceGooglePlay.cpp, строка 91 · function

```
FOnlineAchievementsGooglePlay::FinishAchievementWrite::__anonf841fa300102(const FOnlineAchievement& Achievement)
```

Лямбда AST · строки 91–91

```
91 Захват лямбды — [KeyTemp = Key]
91 Возвращает Achievement.Id == KeyTemp
```

<a id="sym-536695"></a>

## FOnlineAchievementsGooglePlay::WriteAchievements

Plugins/Online/Android/OnlineSubsystemGooglePlay/Source/Private/OnlineAchievementsInterfaceGooglePlay.cpp, строка 184 · function

```
void FOnlineAchievementsGooglePlay::WriteAchievements(const FUniqueNetId & PlayerId,FOnlineAchievementsWriteRef & WriteObject,const FOnAchievementsWrittenDelegate & Delegate)
```

AST · строки 184–208

```
186 Если (!IsLocalPlayer(PlayerId))
188   Вызывает UE_LOG_ONLINE_ACHIEVEMENTS(Warning, TEXT("WriteAchievements failed because was called using non local player or local player is not logged in"))
189   Вызывает Delegate.ExecuteIfBound(PlayerId, false)
190   Завершает вызов без значения
193 Если (Achievements.IsEmpty())
195   Объявляет — auto QueryTask = new FOnlineAsyncTaskGooglePlayQueryAchievements(Subsystem, PlayerId.AsShared(), FOnQueryAchievementsCompleteDelegate::CreateRaw( this, &FOnlineAchievementsGooglePlay::FinishAchievementWrite, WriteObject, Delegate));
202   Вызывает Subsystem->QueueAsyncTask(QueryTask)
204 Иначе
206   Вызывает FinishAchievementWrite(PlayerId, true, WriteObject, Delegate)
```

<a id="sym-536696"></a>

## FOnlineAchievementsGooglePlay::GetCachedAchievements

Plugins/Online/Android/OnlineSubsystemGooglePlay/Source/Private/OnlineAchievementsInterfaceGooglePlay.cpp, строка 210 · function

```
EOnlineCachedResult::Type FOnlineAchievementsGooglePlay::GetCachedAchievements(const FUniqueNetId & PlayerId,TArray<FOnlineAchievement> & OutAchievements)
```

AST · строки 210–231

```
212 Если (!IsLocalPlayer(PlayerId))
214   Вызывает UE_LOG_ONLINE_ACHIEVEMENTS(Warning, TEXT("GetCachedAchievements failed because was called using non local player or local player is not logged in"))
215   Возвращает EOnlineCachedResult::NotFound
218 Вызывает OutAchievements.Empty()
220 Если (Achievements.IsEmpty())
222   Возвращает EOnlineCachedResult::NotFound
225 Перебор — for (auto& CurrentAchievement : Achievements)
227   Вызывает OutAchievements.Add(CurrentAchievement)
230 Возвращает EOnlineCachedResult::Success
```

<a id="sym-536697"></a>

## FOnlineAchievementsGooglePlay::GetCachedAchievementDescription

Plugins/Online/Android/OnlineSubsystemGooglePlay/Source/Private/OnlineAchievementsInterfaceGooglePlay.cpp, строка 234 · function

```
EOnlineCachedResult::Type FOnlineAchievementsGooglePlay::GetCachedAchievementDescription(const FString & AchievementId,FOnlineAchievementDesc & OutAchievementDesc)
```

AST · строки 234–245

```
236 Объявляет — FOnlineAchievementDesc* AchievementDescription = AchievementDescriptions.Find(AchievementId);
237 Если (!AchievementDescription)
239   Возвращает EOnlineCachedResult::NotFound
242 Записывает в OutAchievementDesc значение *AchievementDescription
244 Возвращает EOnlineCachedResult::Success
```

<a id="sym-536698"></a>

## FOnlineAchievementsGooglePlay::ResetAchievements

Plugins/Online/Android/OnlineSubsystemGooglePlay/Source/Private/OnlineAchievementsInterfaceGooglePlay.cpp, строка 248 · function

```
bool FOnlineAchievementsGooglePlay::ResetAchievements(const FUniqueNetId & PlayerId)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 248–252

```
251 Возвращает false
```

<a id="sym-536699"></a>

## FOnlineAchievementsGooglePlay::GetCachedAchievement

Plugins/Online/Android/OnlineSubsystemGooglePlay/Source/Private/OnlineAchievementsInterfaceGooglePlay.cpp, строка 255 · function

```
EOnlineCachedResult::Type FOnlineAchievementsGooglePlay::GetCachedAchievement(const FUniqueNetId & PlayerId,const FString & AchievementId,FOnlineAchievement & OutAchievement)
```

AST · строки 255–272

```
257 Если (!IsLocalPlayer(PlayerId))
259   Вызывает UE_LOG_ONLINE_ACHIEVEMENTS(Warning, TEXT("GetCachedAchievement failed because was called using non local player or local player is not logged in"))
260   Возвращает EOnlineCachedResult::NotFound
263 Объявляет — FOnlineAchievement* FoundAchievement = Achievements.FindByPredicate([AchievementId](const FOnlineAchievement& Achievement) { return Achievement.Id == AchievementId; });
264 Если (!FoundAchievement)
266   Возвращает EOnlineCachedResult::NotFound
269 Записывает в OutAchievement значение *FoundAchievement
271 Возвращает EOnlineCachedResult::Success
```

<a id="sym-536700"></a>

## FOnlineAchievementsGooglePlay::GetCachedAchievement::__anonf841fa300202

Plugins/Online/Android/OnlineSubsystemGooglePlay/Source/Private/OnlineAchievementsInterfaceGooglePlay.cpp, строка 263 · function

```
FOnlineAchievementsGooglePlay::GetCachedAchievement::__anonf841fa300202(const FOnlineAchievement& Achievement)
```

Лямбда AST · строки 263–263

```
263 Захват лямбды — [AchievementId]
263 Возвращает Achievement.Id == AchievementId
```

<a id="sym-536701"></a>

## FOnlineAchievementsGooglePlay::UpdateCache

Plugins/Online/Android/OnlineSubsystemGooglePlay/Source/Private/OnlineAchievementsInterfaceGooglePlay.cpp, строка 274 · function

```
void FOnlineAchievementsGooglePlay::UpdateCache(TArray<FOnlineAchievementGooglePlay> && Results,TArray<FOnlineAchievementDesc> && Descriptions)
```

AST · строки 274–294

```
276 Вызывает ensure(Results.Num() == Descriptions.Num())
278 Объявляет — int32 Count = FPlatformMath::Min(Results.Num(), Descriptions.Num());
279 Вызывает AchievementDescriptions.Reset()
280 Вызывает Achievements.Reset(Count)
282 Объявляет — auto Settings = GetDefault<UAndroidRuntimeSettings>();
284 Цикл — for (int32 Idx = 0; Idx < Count; ++Idx)
286   Объявляет — FOnlineAchievementGooglePlay& Achievement = Results[Idx];
287   Если (TOptional<FString> Id = GetUnrealAchievementIdFromGoogleAchievementId(Settings, Achievement.Id))
289     Записывает в Achievement.Id значение MoveTemp(*Id)
290     Вызывает AchievementDescriptions.Emplace(Achievement.Id, MoveTemp(Descriptions[Idx]))
291     Вызывает Achievements.Add(MoveTemp(Achievement))
```

<a id="sym-536702"></a>

## FOnlineAchievementsGooglePlay::UpdateCacheAfterWrite

Plugins/Online/Android/OnlineSubsystemGooglePlay/Source/Private/OnlineAchievementsInterfaceGooglePlay.cpp, строка 296 · function

```
void FOnlineAchievementsGooglePlay::UpdateCacheAfterWrite(const TArray<FGooglePlayAchievementWriteData> & WrittenData)
```

AST · строки 296–336

```
298 Объявляет — auto Settings = GetDefault<UAndroidRuntimeSettings>();
300 Перебор — for (const FGooglePlayAchievementWriteData& Data: WrittenData)
302   Объявляет — FOnlineAchievementGooglePlay* Achievement = nullptr;
304   Если (TOptional<FString> UnrealAchievementId = GetUnrealAchievementIdFromGoogleAchievementId(Settings, Data.GooglePlayAchievementId))
306     Записывает в Achievement значение Achievements.FindByPredicate([&UnrealAchievementId](const FOnlineAchievementGooglePlay& Achievement) { return Achievement.Id == *UnrealAchievementId; })
312   Если (!Achievement)
314     Вызывает UE_LOG_ONLINE_ACHIEVEMENTS(Error, TEXT("Unknown Google achievement id: %s"), *Data.GooglePlayAchievementId)
315     Переходит к следующей итерации — continue;
318   Выбор ветви — switch (Data.Action)
320     Ветка FGooglePlayAchievementWriteAction::WriteSteps
322       Объявляет — float NewProgress = (float)( (100. * Data.Steps) / Achievement->TotalSteps);
323       Если (NewProgress > Achievement->Progress)
325         Записывает в Achievement->Progress значение NewProgress
327       Выходит из ближайшего цикла или switch — break;
329     Ветка FGooglePlayAchievementWriteAction::Unlock
331       Записывает в Achievement->Progress значение 100.f
332       Выходит из ближайшего цикла или switch — break;
```

<a id="sym-536703"></a>

## FOnlineAchievementsGooglePlay::UpdateCacheAfterWrite::__anonf841fa300302

Plugins/Online/Android/OnlineSubsystemGooglePlay/Source/Private/OnlineAchievementsInterfaceGooglePlay.cpp, строка 307 · function

```
FOnlineAchievementsGooglePlay::UpdateCacheAfterWrite::__anonf841fa300302(const FOnlineAchievementGooglePlay& Achievement)
```

Лямбда AST · строки 307–309

```
306 Захват лямбды — [&UnrealAchievementId]
308 Возвращает Achievement.Id == *UnrealAchievementId
```

<a id="sym-536704"></a>

## FOnlineAchievementsGooglePlay::ClearCache

Plugins/Online/Android/OnlineSubsystemGooglePlay/Source/Private/OnlineAchievementsInterfaceGooglePlay.cpp, строка 338 · function

```
void FOnlineAchievementsGooglePlay::ClearCache()
```

Передаёт управление Achievements.Empty без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 338–341

```
340 Вызывает Achievements.Empty()
```

<a id="sym-536705"></a>

## FOnlineAchievementsGooglePlay::GetUnrealAchievementIdFromGoogleAchievementId

Plugins/Online/Android/OnlineSubsystemGooglePlay/Source/Private/OnlineAchievementsInterfaceGooglePlay.h, строка 26 · prototype

```
TOptional<FString> FOnlineAchievementsGooglePlay::GetUnrealAchievementIdFromGoogleAchievementId(const class UAndroidRuntimeSettings * Settings,const FString & GoogleId)
```

[Разбор связанной реализации](symbols-0537.md#sym-536688)

<a id="sym-536706"></a>

## FOnlineAchievementsGooglePlay::GetGoogleAchievementIdFromUnrealAchievementId

Plugins/Online/Android/OnlineSubsystemGooglePlay/Source/Private/OnlineAchievementsInterfaceGooglePlay.h, строка 27 · prototype

```
TOptional<FString> FOnlineAchievementsGooglePlay::GetGoogleAchievementIdFromUnrealAchievementId(const class UAndroidRuntimeSettings * Settings,const FString & UnrealId)
```

[Разбор связанной реализации](symbols-0537.md#sym-536689)

<a id="sym-536707"></a>

## FOnlineAchievementsGooglePlay::FinishAchievementWrite

Plugins/Online/Android/OnlineSubsystemGooglePlay/Source/Private/OnlineAchievementsInterfaceGooglePlay.h, строка 37 · prototype

```
void FOnlineAchievementsGooglePlay::FinishAchievementWrite(const FUniqueNetId & PlayerId,const bool bWasSuccessful,FOnlineAchievementsWriteRef WriteObject,FOnAchievementsWrittenDelegate Delegate)
```

[Разбор связанной реализации](symbols-0537.md#sym-536693)

Комментарий исходника

```
Using the WriteObject, fires off achievement progress calls to the Google Java backend. Non-blocking.

@param PlayerId the id of the player who's making progress
@param bWasSuccessful whether a previous QueryAchievements call was successful
@param WriteObject achievement write object provided by the user
@param Delegate delegate to execute when the write operation is finished
```

<a id="sym-536708"></a>

## FOnlineAchievementsGooglePlay::IsLocalPlayer

Plugins/Online/Android/OnlineSubsystemGooglePlay/Source/Private/OnlineAchievementsInterfaceGooglePlay.h, строка 44 · prototype

```
bool FOnlineAchievementsGooglePlay::IsLocalPlayer(const FUniqueNetId & PlayerId) const
```

[Разбор связанной реализации](symbols-0537.md#sym-536691)

Комментарий исходника

```
Asks the identity interface it this PlayerId refers to the local player. We can only get information about the local player from GooglePlay
```

<a id="sym-536709"></a>

## FOnlineAchievementsGooglePlay::UpdateCache

Plugins/Online/Android/OnlineSubsystemGooglePlay/Source/Private/OnlineAchievementsInterfaceGooglePlay.h, строка 50 · prototype

```
void FOnlineAchievementsGooglePlay::UpdateCache(TArray<FOnlineAchievementGooglePlay> && Results,TArray<FOnlineAchievementDesc> && Descriptions)
```

[Разбор связанной реализации](symbols-0537.md#sym-536701)

Комментарий исходника

```
Called from the query achievements task to fill in the cache.
```

<a id="sym-536710"></a>

## FOnlineAchievementsGooglePlay::UpdateCacheAfterWrite

Plugins/Online/Android/OnlineSubsystemGooglePlay/Source/Private/OnlineAchievementsInterfaceGooglePlay.h, строка 53 · prototype

```
void FOnlineAchievementsGooglePlay::UpdateCacheAfterWrite(const TArray<FGooglePlayAchievementWriteData> & WrittenData)
```

[Разбор связанной реализации](symbols-0537.md#sym-536702)

Комментарий исходника

```
Called from the write achievements task to update cache with written data.
```

<a id="sym-536711"></a>

## FOnlineAchievementsGooglePlay::WriteAchievements

Plugins/Online/Android/OnlineSubsystemGooglePlay/Source/Private/OnlineAchievementsInterfaceGooglePlay.h, строка 57 · prototype

```
void FOnlineAchievementsGooglePlay::WriteAchievements(const FUniqueNetId & PlayerId,FOnlineAchievementsWriteRef & WriteObject,const FOnAchievementsWrittenDelegate & Delegate=FOnAchievementsWrittenDelegate ())
```

[Разбор связанной реализации](symbols-0537.md#sym-536695)

Комментарий исходника

```
~ Begin IOnlineAchievements Interface
```

<a id="sym-536712"></a>

## FOnlineAchievementsGooglePlay::QueryAchievements

Plugins/Online/Android/OnlineSubsystemGooglePlay/Source/Private/OnlineAchievementsInterfaceGooglePlay.h, строка 58 · prototype

```
void FOnlineAchievementsGooglePlay::QueryAchievements(const FUniqueNetId & PlayerId,const FOnQueryAchievementsCompleteDelegate & Delegate=FOnQueryAchievementsCompleteDelegate ())
```

[Разбор связанной реализации](symbols-0537.md#sym-536690)

<a id="sym-536713"></a>

## FOnlineAchievementsGooglePlay::QueryAchievementDescriptions

Plugins/Online/Android/OnlineSubsystemGooglePlay/Source/Private/OnlineAchievementsInterfaceGooglePlay.h, строка 59 · prototype

```
void FOnlineAchievementsGooglePlay::QueryAchievementDescriptions(const FUniqueNetId & PlayerId,const FOnQueryAchievementsCompleteDelegate & Delegate=FOnQueryAchievementsCompleteDelegate ())
```

[Разбор связанной реализации](symbols-0537.md#sym-536692)

<a id="sym-536714"></a>

## FOnlineAchievementsGooglePlay::GetCachedAchievement

Plugins/Online/Android/OnlineSubsystemGooglePlay/Source/Private/OnlineAchievementsInterfaceGooglePlay.h, строка 60 · prototype

```
EOnlineCachedResult::Type FOnlineAchievementsGooglePlay::GetCachedAchievement(const FUniqueNetId & PlayerId,const FString & AchievementId,FOnlineAchievement & OutAchievement)
```

[Разбор связанной реализации](symbols-0537.md#sym-536699)

<a id="sym-536715"></a>

## FOnlineAchievementsGooglePlay::GetCachedAchievements

Plugins/Online/Android/OnlineSubsystemGooglePlay/Source/Private/OnlineAchievementsInterfaceGooglePlay.h, строка 61 · prototype

```
EOnlineCachedResult::Type FOnlineAchievementsGooglePlay::GetCachedAchievements(const FUniqueNetId & PlayerId,TArray<FOnlineAchievement> & OutAchievements)
```

[Разбор связанной реализации](symbols-0537.md#sym-536696)

<a id="sym-536716"></a>

## FOnlineAchievementsGooglePlay::GetCachedAchievementDescription

Plugins/Online/Android/OnlineSubsystemGooglePlay/Source/Private/OnlineAchievementsInterfaceGooglePlay.h, строка 62 · prototype

```
EOnlineCachedResult::Type FOnlineAchievementsGooglePlay::GetCachedAchievementDescription(const FString & AchievementId,FOnlineAchievementDesc & OutAchievementDesc)
```

[Разбор связанной реализации](symbols-0537.md#sym-536697)

<a id="sym-536717"></a>

## FOnlineAchievementsGooglePlay::ResetAchievements

Plugins/Online/Android/OnlineSubsystemGooglePlay/Source/Private/OnlineAchievementsInterfaceGooglePlay.h, строка 64 · prototype

```
bool FOnlineAchievementsGooglePlay::ResetAchievements(const FUniqueNetId & PlayerId)
```

[Разбор связанной реализации](symbols-0537.md#sym-536698)

<a id="sym-536718"></a>

## FOnlineAchievementsGooglePlay::FOnlineAchievementsGooglePlay

Plugins/Online/Android/OnlineSubsystemGooglePlay/Source/Private/OnlineAchievementsInterfaceGooglePlay.h, строка 73 · prototype

```
FOnlineAchievementsGooglePlay::FOnlineAchievementsGooglePlay(class FOnlineSubsystemGooglePlay * InSubsystem)
```

[Разбор связанной реализации](symbols-0537.md#sym-536687)

Комментарий исходника

```
Constructor

@param InSubsystem - A reference to the owning subsystem
```

<a id="sym-536719"></a>

## FOnlineAsyncTaskGooglePlayFlushLeaderboards::FOnlineAsyncTaskGooglePlayFlushLeaderboards

Plugins/Online/Android/OnlineSubsystemGooglePlay/Source/Private/OnlineAsyncTaskGooglePlayFlushLeaderboards.cpp, строка 8 · function

```
FOnlineAsyncTaskGooglePlayFlushLeaderboards::FOnlineAsyncTaskGooglePlayFlushLeaderboards(FOnlineSubsystemGooglePlay * InSubsystem,FName InSessionName,TArray<FGooglePlayLeaderboardScore> && InLeaderboardScores)
```

AST · строки 8–16

```
12 Инициализирует — : FOnlineAsyncTaskBasic(InSubsystem) , SessionName(InSessionName) , LeaderboardScores(MoveTemp(InLeaderboardScores))
15 Пустое тело функции.
```

<a id="sym-536720"></a>

## FOnlineAsyncTaskGooglePlayFlushLeaderboards::Tick

Plugins/Online/Android/OnlineSubsystemGooglePlay/Source/Private/OnlineAsyncTaskGooglePlayFlushLeaderboards.cpp, строка 18 · function

```
void FOnlineAsyncTaskGooglePlayFlushLeaderboards::Tick()
```

AST · строки 18–26

```
20 Если ( !bStarted)
22   Записывает в bStarted значение true
23   Записывает в bWasSuccessful значение Subsystem->GetGooglePlayGamesWrapper().FlushLeaderboardsScores(this, MoveTemp(LeaderboardScores))
24   Записывает в bIsComplete значение !bWasSuccessful
```

<a id="sym-536721"></a>

## FOnlineAsyncTaskGooglePlayFlushLeaderboards::TriggerDelegates

Plugins/Online/Android/OnlineSubsystemGooglePlay/Source/Private/OnlineAsyncTaskGooglePlayFlushLeaderboards.cpp, строка 28 · function

```
void FOnlineAsyncTaskGooglePlayFlushLeaderboards::TriggerDelegates()
```

AST · строки 28–31

```
30 Вызывает Subsystem->GetLeaderboardsGooglePlay()->TriggerOnLeaderboardFlushCompleteDelegates(SessionName, bWasSuccessful)
```

<a id="sym-536722"></a>

## FOnlineAsyncTaskGooglePlayFlushLeaderboards::FOnlineAsyncTaskGooglePlayFlushLeaderboards

Plugins/Online/Android/OnlineSubsystemGooglePlay/Source/Private/OnlineAsyncTaskGooglePlayFlushLeaderboards.h, строка 26 · prototype

```
FOnlineAsyncTaskGooglePlayFlushLeaderboards::FOnlineAsyncTaskGooglePlayFlushLeaderboards(FOnlineSubsystemGooglePlay * InSubsystem,FName InSessionName,TArray<FGooglePlayLeaderboardScore> && LeaderboardScores)
```

[Разбор связанной реализации](symbols-0537.md#sym-536719)

Комментарий исходника

```
@brief Construct a new FOnlineAsyncTaskGooglePlayFlushLeaderboards object

@param InSubsystem Owning subsystem 
@param InSessionName Session name to report using in the delegate
@param LeaderboardScores Achievement data to submit
```

<a id="sym-536723"></a>

## FOnlineAsyncTaskGooglePlayFlushLeaderboards::Tick

Plugins/Online/Android/OnlineSubsystemGooglePlay/Source/Private/OnlineAsyncTaskGooglePlayFlushLeaderboards.h, строка 32 · prototype

```
void FOnlineAsyncTaskGooglePlayFlushLeaderboards::Tick()
```

[Разбор связанной реализации](symbols-0537.md#sym-536720)

Комментарий исходника

```
FOnlineAsyncTask
```

<a id="sym-536724"></a>

## FOnlineAsyncTaskGooglePlayFlushLeaderboards::TriggerDelegates

Plugins/Online/Android/OnlineSubsystemGooglePlay/Source/Private/OnlineAsyncTaskGooglePlayFlushLeaderboards.h, строка 33 · prototype

```
void FOnlineAsyncTaskGooglePlayFlushLeaderboards::TriggerDelegates()
```

[Разбор связанной реализации](symbols-0537.md#sym-536721)

<a id="sym-536725"></a>

## FOnlineAsyncTaskGooglePlayFlushLeaderboards::ToString

Plugins/Online/Android/OnlineSubsystemGooglePlay/Source/Private/OnlineAsyncTaskGooglePlayFlushLeaderboards.h, строка 36 · function

```
FString FOnlineAsyncTaskGooglePlayFlushLeaderboards::ToString() const
```

Возвращает результат TEXT с аргументами "FlushLeaderboards". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 36–36

```
36 Возвращает TEXT("FlushLeaderboards")
```

<a id="sym-536726"></a>

## FOnlineAsyncTaskGooglePlayLogin::FOnlineAsyncTaskGooglePlayLogin

Plugins/Online/Android/OnlineSubsystemGooglePlay/Source/Private/OnlineAsyncTaskGooglePlayLogin.cpp, строка 7 · function

```
FOnlineAsyncTaskGooglePlayLogin::FOnlineAsyncTaskGooglePlayLogin(FOnlineSubsystemGooglePlay * InSubsystem,const FString & InAuthCodeClientId,bool InForceRefreshToken)
```

AST · строки 7–13

```
8 Инициализирует — : FOnlineAsyncTaskBasic(InSubsystem) , AuthCodeClientId(InAuthCodeClientId) , ForceRefreshToken(InForceRefreshToken) , ReceivedPlayerNetId(FUniqueNetIdGooglePlay::EmptyId())
12 Пустое тело функции.
```

<a id="sym-536727"></a>

## FOnlineAsyncTaskGooglePlayLogin::Tick

Plugins/Online/Android/OnlineSubsystemGooglePlay/Source/Private/OnlineAsyncTaskGooglePlayLogin.cpp, строка 15 · function

```
void FOnlineAsyncTaskGooglePlayLogin::Tick()
```

AST · строки 15–23

```
17 Если ( !bStarted)
19   Записывает в bStarted значение true
20   Записывает в bWasSuccessful значение Subsystem->GetGooglePlayGamesWrapper().Login(this, AuthCodeClientId, ForceRefreshToken)
21   Записывает в bIsComplete значение !bWasSuccessful
```

<a id="sym-536728"></a>

## FOnlineAsyncTaskGooglePlayLogin::Finalize

Plugins/Online/Android/OnlineSubsystemGooglePlay/Source/Private/OnlineAsyncTaskGooglePlayLogin.cpp, строка 25 · function

```
void FOnlineAsyncTaskGooglePlayLogin::Finalize()
```

AST · строки 25–38

```
27 Объявляет — FOnlineIdentityGooglePlayPtr IdentityInt = Subsystem->GetIdentityGooglePlay();
28 Объявляет — FUniqueNetIdPtr CurrentNetId = IdentityInt->GetUniquePlayerId(0);
29 Записывает в bWasLoggedIn значение CurrentNetId && CurrentNetId->IsValid()
30 Если (bWasSuccessful)
32   Вызывает IdentityInt->SetIdentityData(ReceivedPlayerNetId, MoveTemp(ReceivedDisplayName), MoveTemp(ReceivedAuthCode))
34 Иначе
36   Вызывает IdentityInt->ClearIdentity()
```

<a id="sym-536729"></a>

## FOnlineAsyncTaskGooglePlayLogin::TriggerDelegates

Plugins/Online/Android/OnlineSubsystemGooglePlay/Source/Private/OnlineAsyncTaskGooglePlayLogin.cpp, строка 40 · function

```
void FOnlineAsyncTaskGooglePlayLogin::TriggerDelegates()
```

AST · строки 40–49

```
42 Объявляет — FOnlineIdentityGooglePlayPtr IdentityInt = Subsystem->GetIdentityGooglePlay();
43 Вызывает IdentityInt->TriggerOnLoginCompleteDelegates(0, bWasSuccessful, *ReceivedPlayerNetId, TEXT(""))
44 Если (!bWasLoggedIn)
46   Вызывает IdentityInt->TriggerOnLoginStatusChangedDelegates(0, ELoginStatus::NotLoggedIn, ELoginStatus::LoggedIn, *ReceivedPlayerNetId)
47   Вызывает IdentityInt->TriggerOnLoginChangedDelegates(0)
```

<a id="sym-536730"></a>

## FOnlineAsyncTaskGooglePlayLogin::SetLoginData

Plugins/Online/Android/OnlineSubsystemGooglePlay/Source/Private/OnlineAsyncTaskGooglePlayLogin.cpp, строка 51 · function

```
void FOnlineAsyncTaskGooglePlayLogin::SetLoginData(FString && PlayerId,FString && DisplayName,FString && AuthCode)
```

AST · строки 51–56

```
53 Записывает в ReceivedPlayerNetId значение FUniqueNetIdGooglePlay::Create(MoveTemp(PlayerId))
54 Записывает в ReceivedDisplayName значение MoveTemp(DisplayName)
55 Записывает в ReceivedAuthCode значение MoveTemp(AuthCode)
```

<a id="sym-536731"></a>

## FOnlineAsyncTaskGooglePlayLogin::FOnlineAsyncTaskGooglePlayLogin

Plugins/Online/Android/OnlineSubsystemGooglePlay/Source/Private/OnlineAsyncTaskGooglePlayLogin.h, строка 26 · prototype

```
FOnlineAsyncTaskGooglePlayLogin::FOnlineAsyncTaskGooglePlayLogin(FOnlineSubsystemGooglePlay * InSubsystem,const FString & InAuthCodeClientId,bool InForceRefreshToken)
```

[Разбор связанной реализации](symbols-0537.md#sym-536726)

Комментарий исходника

```
@brief Construct a new FOnlineAsyncTaskGooglePlayLogin object

@param InSubsystem Owning subsystem
@param InAuthCodeClientId The client ID of the server that will perform the authorization code flow exchange. Won't request authorization code if empty
@param InForceRefreshToken If true a refresh token will be included in addition to the access token when the authorization code is exchanged
```

<a id="sym-536732"></a>

## FOnlineAsyncTaskGooglePlayLogin::Tick

Plugins/Online/Android/OnlineSubsystemGooglePlay/Source/Private/OnlineAsyncTaskGooglePlayLogin.h, строка 32 · prototype

```
void FOnlineAsyncTaskGooglePlayLogin::Tick()
```

[Разбор связанной реализации](symbols-0537.md#sym-536727)

Комментарий исходника

```
FOnlineAsyncTask
```

<a id="sym-536733"></a>

## FOnlineAsyncTaskGooglePlayLogin::Finalize

Plugins/Online/Android/OnlineSubsystemGooglePlay/Source/Private/OnlineAsyncTaskGooglePlayLogin.h, строка 33 · prototype

```
void FOnlineAsyncTaskGooglePlayLogin::Finalize()
```

[Разбор связанной реализации](symbols-0537.md#sym-536728)

<a id="sym-536734"></a>

## FOnlineAsyncTaskGooglePlayLogin::TriggerDelegates

Plugins/Online/Android/OnlineSubsystemGooglePlay/Source/Private/OnlineAsyncTaskGooglePlayLogin.h, строка 34 · prototype

```
void FOnlineAsyncTaskGooglePlayLogin::TriggerDelegates()
```

[Разбор связанной реализации](symbols-0537.md#sym-536729)

<a id="sym-536735"></a>

## FOnlineAsyncTaskGooglePlayLogin::ToString

Plugins/Online/Android/OnlineSubsystemGooglePlay/Source/Private/OnlineAsyncTaskGooglePlayLogin.h, строка 37 · function

```
FString FOnlineAsyncTaskGooglePlayLogin::ToString() const
```

Возвращает результат TEXT с аргументами "Login". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 37–37

```
37 Возвращает TEXT("Login")
```

<a id="sym-536736"></a>

## FOnlineAsyncTaskGooglePlayLogin::SetLoginData

Plugins/Online/Android/OnlineSubsystemGooglePlay/Source/Private/OnlineAsyncTaskGooglePlayLogin.h, строка 40 · prototype

```
void FOnlineAsyncTaskGooglePlayLogin::SetLoginData(FString && PlayerId,FString && PlayerDisplayName,FString && AuthCode)
```

[Разбор связанной реализации](symbols-0537.md#sym-536730)

Комментарий исходника

```
Set task result data. Accessed trhough GooglePlayGamesWrapper implementation
```

<a id="sym-536737"></a>

## FOnlineAsyncTaskGooglePlayQueryAchievements::FOnlineAsyncTaskGooglePlayQueryAchievements

Plugins/Online/Android/OnlineSubsystemGooglePlay/Source/Private/OnlineAsyncTaskGooglePlayQueryAchievements.cpp, строка 7 · function

```
FOnlineAsyncTaskGooglePlayQueryAchievements::FOnlineAsyncTaskGooglePlayQueryAchievements(FOnlineSubsystemGooglePlay * InSubsystem,const FUniqueNetIdPtr & InPlayerId,const FOnQueryAchievementsCompleteDelegate & InDelegate)
```

AST · строки 7–15

```
11 Инициализирует — : FOnlineAsyncTaskBasic(InSubsystem) , PlayerId(InPlayerId) , Delegate(InDelegate)
14 Пустое тело функции.
```

<a id="sym-536738"></a>

## FOnlineAsyncTaskGooglePlayQueryAchievements::SetAchievementsData

Plugins/Online/Android/OnlineSubsystemGooglePlay/Source/Private/OnlineAsyncTaskGooglePlayQueryAchievements.cpp, строка 17 · function

```
void FOnlineAsyncTaskGooglePlayQueryAchievements::SetAchievementsData(TArray<FOnlineAchievementGooglePlay> && InAchievementsData,TArray<FOnlineAchievementDesc> && InAchievementsDesc)
```

AST · строки 17–21

```
19 Записывает в AchievementsData значение MoveTemp(InAchievementsData)
20 Записывает в AchievementsDesc значение MoveTemp(InAchievementsDesc)
```

<a id="sym-536739"></a>

## FOnlineAsyncTaskGooglePlayQueryAchievements::Tick

Plugins/Online/Android/OnlineSubsystemGooglePlay/Source/Private/OnlineAsyncTaskGooglePlayQueryAchievements.cpp, строка 23 · function

```
void FOnlineAsyncTaskGooglePlayQueryAchievements::Tick()
```

AST · строки 23–31

```
25 Если ( !bStarted)
27   Записывает в bStarted значение true
28   Записывает в bWasSuccessful значение Subsystem->GetGooglePlayGamesWrapper().QueryAchievements(this)
29   Записывает в bIsComplete значение !bWasSuccessful
```

<a id="sym-536740"></a>

## FOnlineAsyncTaskGooglePlayQueryAchievements::Finalize

Plugins/Online/Android/OnlineSubsystemGooglePlay/Source/Private/OnlineAsyncTaskGooglePlayQueryAchievements.cpp, строка 33 · function

```
void FOnlineAsyncTaskGooglePlayQueryAchievements::Finalize()
```

AST · строки 33–45

```
35 Объявляет — FOnlineAchievementsGooglePlayPtr AchievementsInt = Subsystem->GetAchievementsGooglePlay();
37 Если (bWasSuccessful)
39   Вызывает AchievementsInt->UpdateCache(MoveTemp(AchievementsData), MoveTemp(AchievementsDesc))
41 Иначе
43   Вызывает AchievementsInt->ClearCache()
```

<a id="sym-536741"></a>

## FOnlineAsyncTaskGooglePlayQueryAchievements::TriggerDelegates

Plugins/Online/Android/OnlineSubsystemGooglePlay/Source/Private/OnlineAsyncTaskGooglePlayQueryAchievements.cpp, строка 47 · function

```
void FOnlineAsyncTaskGooglePlayQueryAchievements::TriggerDelegates()
```

Передаёт управление Delegate.ExecuteIfBound с аргументами *PlayerId, bWasSuccessful. Сам вызов записан как отдельная инструкция.

AST · строки 47–50

```
49 Вызывает Delegate.ExecuteIfBound(*PlayerId, bWasSuccessful)
```

<a id="sym-536742"></a>

## FOnlineAsyncTaskGooglePlayQueryAchievements::FOnlineAsyncTaskGooglePlayQueryAchievements

Plugins/Online/Android/OnlineSubsystemGooglePlay/Source/Private/OnlineAsyncTaskGooglePlayQueryAchievements.h, строка 27 · prototype

```
FOnlineAsyncTaskGooglePlayQueryAchievements::FOnlineAsyncTaskGooglePlayQueryAchievements(FOnlineSubsystemGooglePlay * InSubsystem,const FUniqueNetIdPtr & PlayerId,const FOnQueryAchievementsCompleteDelegate & InDelegate)
```

[Разбор связанной реализации](symbols-0537.md#sym-536737)

Комментарий исходника

```
@brief Construct a new FOnlineAsyncTaskGooglePlayQueryAchievements object

@param InSubsystem Owning subsystem
@param PlayerId PlayerId to report in the delegate. Only data for local player can be received from GooglePlay
@param InDelegate Delegate to invoke on task completion
```

<a id="sym-536743"></a>

## FOnlineAsyncTaskGooglePlayQueryAchievements::Tick

Plugins/Online/Android/OnlineSubsystemGooglePlay/Source/Private/OnlineAsyncTaskGooglePlayQueryAchievements.h, строка 33 · prototype

```
void FOnlineAsyncTaskGooglePlayQueryAchievements::Tick()
```

[Разбор связанной реализации](symbols-0537.md#sym-536739)

Комментарий исходника

```
FOnlineAsyncTask
```

<a id="sym-536744"></a>

## FOnlineAsyncTaskGooglePlayQueryAchievements::Finalize

Plugins/Online/Android/OnlineSubsystemGooglePlay/Source/Private/OnlineAsyncTaskGooglePlayQueryAchievements.h, строка 34 · prototype

```
void FOnlineAsyncTaskGooglePlayQueryAchievements::Finalize()
```

[Разбор связанной реализации](symbols-0537.md#sym-536740)

<a id="sym-536745"></a>

## FOnlineAsyncTaskGooglePlayQueryAchievements::TriggerDelegates

Plugins/Online/Android/OnlineSubsystemGooglePlay/Source/Private/OnlineAsyncTaskGooglePlayQueryAchievements.h, строка 35 · prototype

```
void FOnlineAsyncTaskGooglePlayQueryAchievements::TriggerDelegates()
```

[Разбор связанной реализации](symbols-0537.md#sym-536741)

<a id="sym-536746"></a>

## FOnlineAsyncTaskGooglePlayQueryAchievements::ToString

Plugins/Online/Android/OnlineSubsystemGooglePlay/Source/Private/OnlineAsyncTaskGooglePlayQueryAchievements.h, строка 38 · function

```
FString FOnlineAsyncTaskGooglePlayQueryAchievements::ToString() const
```

Возвращает результат TEXT с аргументами "QueryAchievements". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 38–38

```
38 Возвращает TEXT("QueryAchievements")
```

<a id="sym-536747"></a>

## FOnlineAsyncTaskGooglePlayQueryAchievements::SetAchievementsData

Plugins/Online/Android/OnlineSubsystemGooglePlay/Source/Private/OnlineAsyncTaskGooglePlayQueryAchievements.h, строка 41 · prototype

```
void FOnlineAsyncTaskGooglePlayQueryAchievements::SetAchievementsData(TArray<FOnlineAchievementGooglePlay> && InAchievementsData,TArray<FOnlineAchievementDesc> && InAchievementsDesc)
```

[Разбор связанной реализации](symbols-0537.md#sym-536738)

Комментарий исходника

```
Set task result data. Accessed trhough GooglePlayGamesWrapper implementation
```

<a id="sym-536748"></a>

## FOnlineAsyncTaskGooglePlayReadLeaderboard::FOnlineAsyncTaskGooglePlayReadLeaderboard

Plugins/Online/Android/OnlineSubsystemGooglePlay/Source/Private/OnlineAsyncTaskGooglePlayReadLeaderboard.cpp, строка 8 · function

```
FOnlineAsyncTaskGooglePlayReadLeaderboard::FOnlineAsyncTaskGooglePlayReadLeaderboard(FOnlineSubsystemGooglePlay * InSubsystem,const FOnlineLeaderboardReadRef & InReadObject,const FString & InLeaderboardId)
```

AST · строки 8–18

```
12 Инициализирует — : FOnlineAsyncTaskBasic(InSubsystem) , ReadObject(InReadObject) , LeaderboardId(InLeaderboardId)
16 Вызывает ReadObject->Rows.Empty()
17 Записывает в ReadObject->ReadState значение EOnlineAsyncTaskState::InProgress
```

<a id="sym-536749"></a>

## FOnlineAsyncTaskGooglePlayReadLeaderboard::Tick

Plugins/Online/Android/OnlineSubsystemGooglePlay/Source/Private/OnlineAsyncTaskGooglePlayReadLeaderboard.cpp, строка 20 · function

```
void FOnlineAsyncTaskGooglePlayReadLeaderboard::Tick()
```

AST · строки 20–28

```
22 Если ( !bStarted)
24   Записывает в bStarted значение true
25   Записывает в bWasSuccessful значение Subsystem->GetGooglePlayGamesWrapper().RequestLeaderboardScore(this, LeaderboardId)
26   Записывает в bIsComplete значение !bWasSuccessful
```

<a id="sym-536750"></a>

## FOnlineAsyncTaskGooglePlayReadLeaderboard::Finalize

Plugins/Online/Android/OnlineSubsystemGooglePlay/Source/Private/OnlineAsyncTaskGooglePlayReadLeaderboard.cpp, строка 30 · function

```
void FOnlineAsyncTaskGooglePlayReadLeaderboard::Finalize()
```

AST · строки 30–33

```
32 Записывает в ReadObject->ReadState значение bWasSuccessful? EOnlineAsyncTaskState::Done : EOnlineAsyncTaskState::Failed
```

<a id="sym-536751"></a>

## FOnlineAsyncTaskGooglePlayReadLeaderboard::TriggerDelegates

Plugins/Online/Android/OnlineSubsystemGooglePlay/Source/Private/OnlineAsyncTaskGooglePlayReadLeaderboard.cpp, строка 35 · function

```
void FOnlineAsyncTaskGooglePlayReadLeaderboard::TriggerDelegates()
```

AST · строки 35–38

```
37 Вызывает Subsystem->GetLeaderboardsGooglePlay()->TriggerOnLeaderboardReadCompleteDelegates(bWasSuccessful)
```

<a id="sym-536752"></a>

## FOnlineAsyncTaskGooglePlayReadLeaderboard::AddScore

Plugins/Online/Android/OnlineSubsystemGooglePlay/Source/Private/OnlineAsyncTaskGooglePlayReadLeaderboard.cpp, строка 40 · function

```
void FOnlineAsyncTaskGooglePlayReadLeaderboard::AddScore(const FString & DisplayName,const FString & PlayerId,int64 Rank,int64 RawScore)
```

AST · строки 40–76

```
42 Если (!PlayerId.IsEmpty())
44   Объявляет — FUniqueNetIdRef UserId = FUniqueNetIdGooglePlay::Create(PlayerId);
45   Объявляет — FOnlineStatsRow* UserRow = ReadObject->FindPlayerRecord(*UserId);
46   Если (UserRow == NULL)
48     Записывает в UserRow значение &ReadObject->Rows.Emplace_GetRef(DisplayName, UserId)
51   Записывает в UserRow->Rank значение Rank
53   Перебор — for (const FColumnMetaData& ColumnMeta: ReadObject->ColumnMetadata)
55     Выбор ветви — switch (ColumnMeta.DataType)
57       Ветка EOnlineKeyValuePairDataType::Int64
59         Вызывает UserRow->Columns.Add(ColumnMeta.ColumnName, FVariantData(RawScore))
60         Выходит из ближайшего цикла или switch — break;
62       Ветка EOnlineKeyValuePairDataType::Int32
64         Объявляет — int32 Value = (int32)FMath::Clamp(RawScore, MIN_int32, MAX_int32);
65         Вызывает UserRow->Columns.Add(ColumnMeta.ColumnName, FVariantData(Value))
66         Выходит из ближайшего цикла или switch — break;
69       Ветка default
71         Вызывает UE_LOG_ONLINE(Warning, TEXT("Unsupported key value pair during retrieval from Google Play %s"), *ColumnMeta.ColumnName)
72         Выходит из ближайшего цикла или switch — break;
```

<a id="sym-536753"></a>

## FOnlineAsyncTaskGooglePlayReadLeaderboard::FOnlineAsyncTaskGooglePlayReadLeaderboard

Plugins/Online/Android/OnlineSubsystemGooglePlay/Source/Private/OnlineAsyncTaskGooglePlayReadLeaderboard.h, строка 26 · prototype

```
FOnlineAsyncTaskGooglePlayReadLeaderboard::FOnlineAsyncTaskGooglePlayReadLeaderboard(FOnlineSubsystemGooglePlay * InSubsystem,const FOnlineLeaderboardReadRef & InReadObject,const FString & InLeaderboardId)
```

[Разбор связанной реализации](symbols-0537.md#sym-536748)

Комментарий исходника

```
@brief Construct a new FOnlineAsyncTaskGooglePlayReadLeaderboard object

@param InSubsystem Owning subsystem 
@param InReadObject Destination object for the leaderboard information received
@param InLeaderboardId GooglePlay leaderboard id to request
```

<a id="sym-536754"></a>

## FOnlineAsyncTaskGooglePlayReadLeaderboard::Tick

Plugins/Online/Android/OnlineSubsystemGooglePlay/Source/Private/OnlineAsyncTaskGooglePlayReadLeaderboard.h, строка 32 · prototype

```
void FOnlineAsyncTaskGooglePlayReadLeaderboard::Tick()
```

[Разбор связанной реализации](symbols-0537.md#sym-536749)

Комментарий исходника

```
FOnlineAsyncTask
```

<a id="sym-536755"></a>

## FOnlineAsyncTaskGooglePlayReadLeaderboard::Finalize

Plugins/Online/Android/OnlineSubsystemGooglePlay/Source/Private/OnlineAsyncTaskGooglePlayReadLeaderboard.h, строка 33 · prototype

```
void FOnlineAsyncTaskGooglePlayReadLeaderboard::Finalize()
```

[Разбор связанной реализации](symbols-0537.md#sym-536750)

<a id="sym-536756"></a>

## FOnlineAsyncTaskGooglePlayReadLeaderboard::TriggerDelegates

Plugins/Online/Android/OnlineSubsystemGooglePlay/Source/Private/OnlineAsyncTaskGooglePlayReadLeaderboard.h, строка 34 · prototype

```
void FOnlineAsyncTaskGooglePlayReadLeaderboard::TriggerDelegates()
```

[Разбор связанной реализации](symbols-0537.md#sym-536751)

<a id="sym-536757"></a>

## FOnlineAsyncTaskGooglePlayReadLeaderboard::ToString

Plugins/Online/Android/OnlineSubsystemGooglePlay/Source/Private/OnlineAsyncTaskGooglePlayReadLeaderboard.h, строка 37 · function

```
FString FOnlineAsyncTaskGooglePlayReadLeaderboard::ToString() const
```

Возвращает результат TEXT с аргументами "ReadLeaderboard". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 37–37

```
37 Возвращает TEXT("ReadLeaderboard")
```

<a id="sym-536758"></a>

## FOnlineAsyncTaskGooglePlayReadLeaderboard::AddScore

Plugins/Online/Android/OnlineSubsystemGooglePlay/Source/Private/OnlineAsyncTaskGooglePlayReadLeaderboard.h, строка 40 · prototype

```
void FOnlineAsyncTaskGooglePlayReadLeaderboard::AddScore(const FString & DisplayName,const FString & PlayerId,int64 Rank,int64 RawScore)
```

[Разбор связанной реализации](symbols-0537.md#sym-536752)

Комментарий исходника

```
Set task result data. Accessed trhough GooglePlayGamesWrapper implementation
```

<a id="sym-536759"></a>

## FOnlineAsyncTaskGooglePlayWriteAchievements::FOnlineAsyncTaskGooglePlayWriteAchievements

Plugins/Online/Android/OnlineSubsystemGooglePlay/Source/Private/OnlineAsyncTaskGooglePlayWriteAchievements.cpp, строка 8 · function

```
FOnlineAsyncTaskGooglePlayWriteAchievements::FOnlineAsyncTaskGooglePlayWriteAchievements(FOnlineSubsystemGooglePlay * InSubsystem,const FUniqueNetIdPtr & InPlayerId,TArray<FGooglePlayAchievementWriteData> && InWriteAchievements,const FOnAchievementsWrittenDelegate & InDelegate)
```

AST · строки 8–18

```
13 Инициализирует — : FOnlineAsyncTaskBasic(InSubsystem) , PlayerId(InPlayerId) , WriteAchievementsData(MoveTemp(InWriteAchievements)) , Delegate(InDelegate)
17 Пустое тело функции.
```

<a id="sym-536760"></a>

## FOnlineAsyncTaskGooglePlayWriteAchievements::Tick

Plugins/Online/Android/OnlineSubsystemGooglePlay/Source/Private/OnlineAsyncTaskGooglePlayWriteAchievements.cpp, строка 20 · function

```
void FOnlineAsyncTaskGooglePlayWriteAchievements::Tick()
```

AST · строки 20–28

```
22 Если ( !bStarted)
24   Записывает в bStarted значение true
25   Записывает в bWasSuccessful значение Subsystem->GetGooglePlayGamesWrapper().WriteAchievements(this, WriteAchievementsData)
26   Записывает в bIsComplete значение !bWasSuccessful
```

<a id="sym-536761"></a>

## FOnlineAsyncTaskGooglePlayWriteAchievements::SetSucceeded

Plugins/Online/Android/OnlineSubsystemGooglePlay/Source/Private/OnlineAsyncTaskGooglePlayWriteAchievements.cpp, строка 30 · function

```
bool FOnlineAsyncTaskGooglePlayWriteAchievements::SetSucceeded(const TArray<FString> & SucceededIds)
```

AST · строки 30–37

```
33 Возвращает 0 == WriteAchievementsData.RemoveAll([&SucceededIds](const FGooglePlayAchievementWriteData& Entry) { return Algo::NoneOf(SucceededIds, [&Entry](const FString& Id) { return Id == Entry.GooglePlayAchievementId;} ); })
```

<a id="sym-536762"></a>

## FOnlineAsyncTaskGooglePlayWriteAchievements::SetSucceeded::__anon93fe881b0102

Plugins/Online/Android/OnlineSubsystemGooglePlay/Source/Private/OnlineAsyncTaskGooglePlayWriteAchievements.cpp, строка 34 · function

```
FOnlineAsyncTaskGooglePlayWriteAchievements::SetSucceeded::__anon93fe881b0102(const FGooglePlayAchievementWriteData& Entry)
```

Лямбда AST · строки 34–36

```
33 Захват лямбды — [&SucceededIds]
35 Возвращает Algo::NoneOf(SucceededIds, [&Entry](const FString& Id) { return Id == Entry.GooglePlayAchievementId;} )
```

<a id="sym-536763"></a>

## FOnlineAsyncTaskGooglePlayWriteAchievements::SetSucceeded::__anon93fe881b0102::__anon93fe881b0202

Plugins/Online/Android/OnlineSubsystemGooglePlay/Source/Private/OnlineAsyncTaskGooglePlayWriteAchievements.cpp, строка 35 · function

```
FOnlineAsyncTaskGooglePlayWriteAchievements::SetSucceeded::__anon93fe881b0102::__anon93fe881b0202(const FString& Id)
```

Лямбда AST · строки 35–35

```
35 Захват лямбды — [&Entry]
35 Возвращает Id == Entry.GooglePlayAchievementId
```

<a id="sym-536764"></a>

## FOnlineAsyncTaskGooglePlayWriteAchievements::Finalize

Plugins/Online/Android/OnlineSubsystemGooglePlay/Source/Private/OnlineAsyncTaskGooglePlayWriteAchievements.cpp, строка 39 · function

```
void FOnlineAsyncTaskGooglePlayWriteAchievements::Finalize()
```

AST · строки 39–43

```
41 Объявляет — FOnlineAchievementsGooglePlayPtr AchievementsInt = Subsystem->GetAchievementsGooglePlay();
42 Вызывает AchievementsInt->UpdateCacheAfterWrite(WriteAchievementsData)
```

<a id="sym-536765"></a>

## FOnlineAsyncTaskGooglePlayWriteAchievements::TriggerDelegates

Plugins/Online/Android/OnlineSubsystemGooglePlay/Source/Private/OnlineAsyncTaskGooglePlayWriteAchievements.cpp, строка 45 · function

```
void FOnlineAsyncTaskGooglePlayWriteAchievements::TriggerDelegates()
```

Передаёт управление Delegate.ExecuteIfBound с аргументами *PlayerId, bWasSuccessful. Сам вызов записан как отдельная инструкция.

AST · строки 45–48

```
47 Вызывает Delegate.ExecuteIfBound(*PlayerId, bWasSuccessful)
```

<a id="sym-536766"></a>

## FOnlineAsyncTaskGooglePlayWriteAchievements::FOnlineAsyncTaskGooglePlayWriteAchievements

Plugins/Online/Android/OnlineSubsystemGooglePlay/Source/Private/OnlineAsyncTaskGooglePlayWriteAchievements.h, строка 28 · prototype

```
FOnlineAsyncTaskGooglePlayWriteAchievements::FOnlineAsyncTaskGooglePlayWriteAchievements(FOnlineSubsystemGooglePlay * InSubsystem,const FUniqueNetIdPtr & PlayerId,TArray<FGooglePlayAchievementWriteData> && InWriteAchievements,const FOnAchievementsWrittenDelegate & Delegate)
```

[Разбор связанной реализации](symbols-0537.md#sym-536759)

Комментарий исходника

```
@brief Construct a new FOnlineAsyncTaskGooglePlayWriteAchievements object

@param InSubsystem Owning subsystem
@param PlayerId PlayerId to report in the delegate. Only data for local player can be received from GooglePlay
@param InWriteAchievements Achievement data to send
@param Delegate Delegate to invoke on task completion
```

<a id="sym-536767"></a>

## FOnlineAsyncTaskGooglePlayWriteAchievements::SetSucceeded

Plugins/Online/Android/OnlineSubsystemGooglePlay/Source/Private/OnlineAsyncTaskGooglePlayWriteAchievements.h, строка 41 · prototype

```
bool FOnlineAsyncTaskGooglePlayWriteAchievements::SetSucceeded(const TArray<FString> & SucceededIds)
```

[Разбор связанной реализации](symbols-0537.md#sym-536761)

Комментарий исходника

```
@brief Notifies the list of achievement writes that succeeded

@param SucceededIds 
@return true If all achievements expected to be written succeeded
@return false Otherwise
```

<a id="sym-536768"></a>

## FOnlineAsyncTaskGooglePlayWriteAchievements::Tick

Plugins/Online/Android/OnlineSubsystemGooglePlay/Source/Private/OnlineAsyncTaskGooglePlayWriteAchievements.h, строка 44 · prototype

```
void FOnlineAsyncTaskGooglePlayWriteAchievements::Tick()
```

[Разбор связанной реализации](symbols-0537.md#sym-536760)

Комментарий исходника

```
FOnlineAsyncTask
```

<a id="sym-536769"></a>

## FOnlineAsyncTaskGooglePlayWriteAchievements::Finalize

Plugins/Online/Android/OnlineSubsystemGooglePlay/Source/Private/OnlineAsyncTaskGooglePlayWriteAchievements.h, строка 45 · prototype

```
void FOnlineAsyncTaskGooglePlayWriteAchievements::Finalize()
```

[Разбор связанной реализации](symbols-0537.md#sym-536764)

<a id="sym-536770"></a>

## FOnlineAsyncTaskGooglePlayWriteAchievements::TriggerDelegates

Plugins/Online/Android/OnlineSubsystemGooglePlay/Source/Private/OnlineAsyncTaskGooglePlayWriteAchievements.h, строка 46 · prototype

```
void FOnlineAsyncTaskGooglePlayWriteAchievements::TriggerDelegates()
```

[Разбор связанной реализации](symbols-0537.md#sym-536765)

<a id="sym-536771"></a>

## FOnlineAsyncTaskGooglePlayWriteAchievements::ToString

Plugins/Online/Android/OnlineSubsystemGooglePlay/Source/Private/OnlineAsyncTaskGooglePlayWriteAchievements.h, строка 49 · function

```
FString FOnlineAsyncTaskGooglePlayWriteAchievements::ToString() const
```

Возвращает результат TEXT с аргументами "QueryAchievements". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 49–49

```
49 Возвращает TEXT("QueryAchievements")
```

<a id="sym-536772"></a>

## FOnlineAsyncTaskManagerGooglePlay::FOnlineAsyncTaskManagerGooglePlay

Plugins/Online/Android/OnlineSubsystemGooglePlay/Source/Private/OnlineAsyncTaskManagerGooglePlay.h, строка 16 · function

```
FOnlineAsyncTaskManagerGooglePlay::FOnlineAsyncTaskManagerGooglePlay()
```

AST · строки 16–16

```
16 Пустое тело функции.
```

<a id="sym-536773"></a>

## FOnlineAsyncTaskManagerGooglePlay::OnlineTick

Plugins/Online/Android/OnlineSubsystemGooglePlay/Source/Private/OnlineAsyncTaskManagerGooglePlay.h, строка 19 · function

```
void FOnlineAsyncTaskManagerGooglePlay::OnlineTick()
```

AST · строки 19–19

```
19 Пустое тело функции.
```

<a id="sym-536774"></a>

## FOnlineExternalUIGooglePlay::FOnlineExternalUIGooglePlay

Plugins/Online/Android/OnlineSubsystemGooglePlay/Source/Private/OnlineExternalUIInterfaceGooglePlay.cpp, строка 8 · function

```
FOnlineExternalUIGooglePlay::FOnlineExternalUIGooglePlay(FOnlineSubsystemGooglePlay * InSubsystem)
```

AST · строки 8–12

```
9 Инициализирует — : Subsystem(InSubsystem)
11 Вызывает check(Subsystem != nullptr)
```

<a id="sym-536775"></a>

## FOnlineExternalUIGooglePlay::ShowLoginUI

Plugins/Online/Android/OnlineSubsystemGooglePlay/Source/Private/OnlineExternalUIInterfaceGooglePlay.cpp, строка 14 · function

```
bool FOnlineExternalUIGooglePlay::ShowLoginUI(const int ControllerIndex,bool bShowOnlineOnly,bool bShowSkipButton,const FOnLoginUIClosedDelegate & Delegate)
```

AST · строки 14–37

```
16 Объявляет — IOnlineIdentityPtr OnlineIdentity = Subsystem->GetIdentityInterface();
18 Если (FUniqueNetIdPtr UniqueNetId = OnlineIdentity->GetUniquePlayerId(ControllerIndex); UniqueNetId->IsValid())
20   Вызывает Delegate.ExecuteIfBound(UniqueNetId, ControllerIndex, FOnlineError::Success())
21   Возвращает true
24 Объявляет — TSharedPtr<FDelegateHandle> DelegateHandle = MakeShared<FDelegateHandle>();
25 Записывает в *DelegateHandle значение OnlineIdentity->AddOnLoginCompleteDelegate_Handle(ControllerIndex, FOnLoginCompleteDelegate::CreateLambda([this, DelegateHandle, Delegate](int32 LocalUserNum, bool bWasSuccessful, const FUniqueNetId& UserId, const FString& ErrorString) { FOnlineError Error(bWasSuccessful); Error.SetFromErrorCode(ErrorString); Delegate.ExecuteIfBound(UserId.IsValid()? UserId.AsShared() : FUniqueNetIdPtr(), LocalUserNum, Error); IOnlineIdentityPtr OnlineIdentity = Subsystem->GetIdentityInterface(); OnlineIdentity->ClearOnLoginCompleteDelegate_Handle(LocalUserNum, *DelegateHandle); }))
35 Вызывает OnlineIdentity->Login(ControllerIndex, FOnlineAccountCredentials())
36 Возвращает true
```

<a id="sym-536776"></a>

## FOnlineExternalUIGooglePlay::ShowLoginUI::__anonb49281750102

Plugins/Online/Android/OnlineSubsystemGooglePlay/Source/Private/OnlineExternalUIInterfaceGooglePlay.cpp, строка 26 · function

```
FOnlineExternalUIGooglePlay::ShowLoginUI::__anonb49281750102(int32 LocalUserNum, bool bWasSuccessful, const FUniqueNetId& UserId, const FString& ErrorString)
```

Лямбда AST · строки 26–34

```
25 Захват лямбды — [this, DelegateHandle, Delegate]
27 Объявляет — FOnlineError Error(bWasSuccessful);
28 Вызывает Error.SetFromErrorCode(ErrorString)
30 Вызывает Delegate.ExecuteIfBound(UserId.IsValid()? UserId.AsShared() : FUniqueNetIdPtr(), LocalUserNum, Error)
32 Объявляет — IOnlineIdentityPtr OnlineIdentity = Subsystem->GetIdentityInterface();
33 Вызывает OnlineIdentity->ClearOnLoginCompleteDelegate_Handle(LocalUserNum, *DelegateHandle)
```

<a id="sym-536777"></a>

## FOnlineExternalUIGooglePlay::ShowFriendsUI

Plugins/Online/Android/OnlineSubsystemGooglePlay/Source/Private/OnlineExternalUIInterfaceGooglePlay.cpp, строка 39 · function

```
bool FOnlineExternalUIGooglePlay::ShowFriendsUI(int32 LocalUserNum)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 39–42

```
41 Возвращает false
```

<a id="sym-536778"></a>

## FOnlineExternalUIGooglePlay::ShowInviteUI

Plugins/Online/Android/OnlineSubsystemGooglePlay/Source/Private/OnlineExternalUIInterfaceGooglePlay.cpp, строка 44 · function

```
bool FOnlineExternalUIGooglePlay::ShowInviteUI(int32 LocalUserNum,FName SessionName)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 44–47

```
46 Возвращает false
```

<a id="sym-536779"></a>

## FOnlineExternalUIGooglePlay::ShowAchievementsUI

Plugins/Online/Android/OnlineSubsystemGooglePlay/Source/Private/OnlineExternalUIInterfaceGooglePlay.cpp, строка 49 · function

```
bool FOnlineExternalUIGooglePlay::ShowAchievementsUI(int32 LocalUserNum)
```

AST · строки 49–53

```
51 Вызывает Subsystem->GetGooglePlayGamesWrapper().ShowAchievementsUI()
52 Возвращает true
```

<a id="sym-536780"></a>

## FOnlineExternalUIGooglePlay::ShowLeaderboardUI

Plugins/Online/Android/OnlineSubsystemGooglePlay/Source/Private/OnlineExternalUIInterfaceGooglePlay.cpp, строка 55 · function

```
bool FOnlineExternalUIGooglePlay::ShowLeaderboardUI(const FString & LeaderboardName)
```

AST · строки 55–68

```
57 Объявляет — auto Settings = GetDefault<UAndroidRuntimeSettings>();
59 Перебор — for(const auto& Mapping : Settings->LeaderboardMap)
61   Если (Mapping.Name == LeaderboardName)
63     Вызывает Subsystem->GetGooglePlayGamesWrapper().ShowLeaderboardUI(Mapping.LeaderboardID)
64     Возвращает true
67 Возвращает true
```

<a id="sym-536781"></a>

## FOnlineExternalUIGooglePlay::ShowWebURL

Plugins/Online/Android/OnlineSubsystemGooglePlay/Source/Private/OnlineExternalUIInterfaceGooglePlay.cpp, строка 70 · function

```
bool FOnlineExternalUIGooglePlay::ShowWebURL(const FString & Url,const FShowWebUrlParams & ShowParams,const FOnShowWebUrlClosedDelegate & Delegate)
```

AST · строки 70–75

```
72 Вызывает FPlatformProcess::LaunchURL(*Url, nullptr, nullptr)
74 Возвращает true
```

<a id="sym-536782"></a>

## FOnlineExternalUIGooglePlay::CloseWebURL

Plugins/Online/Android/OnlineSubsystemGooglePlay/Source/Private/OnlineExternalUIInterfaceGooglePlay.cpp, строка 77 · function

```
bool FOnlineExternalUIGooglePlay::CloseWebURL()
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 77–80

```
79 Возвращает false
```

<a id="sym-536783"></a>

## FOnlineExternalUIGooglePlay::ShowProfileUI

Plugins/Online/Android/OnlineSubsystemGooglePlay/Source/Private/OnlineExternalUIInterfaceGooglePlay.cpp, строка 82 · function

```
bool FOnlineExternalUIGooglePlay::ShowProfileUI(const FUniqueNetId & Requestor,const FUniqueNetId & Requestee,const FOnProfileUIClosedDelegate & Delegate)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 82–85

```
84 Возвращает false
```

<a id="sym-536784"></a>

## FOnlineExternalUIGooglePlay::ShowAccountUpgradeUI

Plugins/Online/Android/OnlineSubsystemGooglePlay/Source/Private/OnlineExternalUIInterfaceGooglePlay.cpp, строка 87 · function

```
bool FOnlineExternalUIGooglePlay::ShowAccountUpgradeUI(const FUniqueNetId & UniqueId)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 87–90

```
89 Возвращает false
```

<a id="sym-536785"></a>

## FOnlineExternalUIGooglePlay::ShowStoreUI

Plugins/Online/Android/OnlineSubsystemGooglePlay/Source/Private/OnlineExternalUIInterfaceGooglePlay.cpp, строка 92 · function

```
bool FOnlineExternalUIGooglePlay::ShowStoreUI(int32 LocalUserNum,const FShowStoreParams & ShowParams,const FOnShowStoreUIClosedDelegate & Delegate)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 92–95

```
94 Возвращает false
```

<a id="sym-536786"></a>

## FOnlineExternalUIGooglePlay::ShowSendMessageUI

Plugins/Online/Android/OnlineSubsystemGooglePlay/Source/Private/OnlineExternalUIInterfaceGooglePlay.cpp, строка 97 · function

```
bool FOnlineExternalUIGooglePlay::ShowSendMessageUI(int32 LocalUserNum,const FShowSendMessageParams & ShowParams,const FOnShowSendMessageUIClosedDelegate & Delegate)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 97–100

```
99 Возвращает false
```

<a id="sym-536787"></a>

## FOnlineExternalUIGooglePlay::FOnlineExternalUIGooglePlay

Plugins/Online/Android/OnlineSubsystemGooglePlay/Source/Private/OnlineExternalUIInterfaceGooglePlay.h, строка 23 · prototype

```
FOnlineExternalUIGooglePlay::FOnlineExternalUIGooglePlay(FOnlineSubsystemGooglePlay * InSubsystem)
```

[Разбор связанной реализации](symbols-0537.md#sym-536774)

<a id="sym-536788"></a>

## FOnlineExternalUIGooglePlay::ShowLoginUI

Plugins/Online/Android/OnlineSubsystemGooglePlay/Source/Private/OnlineExternalUIInterfaceGooglePlay.h, строка 25 · prototype

```
bool FOnlineExternalUIGooglePlay::ShowLoginUI(const int ControllerIndex,bool bShowOnlineOnly,bool bShowSkipButton,const FOnLoginUIClosedDelegate & Delegate=FOnLoginUIClosedDelegate ())
```

[Разбор связанной реализации](symbols-0537.md#sym-536775)

<a id="sym-536789"></a>

## FOnlineExternalUIGooglePlay::ShowAccountCreationUI

Plugins/Online/Android/OnlineSubsystemGooglePlay/Source/Private/OnlineExternalUIInterfaceGooglePlay.h, строка 26 · function

```
bool FOnlineExternalUIGooglePlay::ShowAccountCreationUI(const int ControllerIndex,const FOnAccountCreationUIClosedDelegate & Delegate=FOnAccountCreationUIClosedDelegate ())
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 26–26

```
26 Возвращает false
```

<a id="sym-536790"></a>

## FOnlineExternalUIGooglePlay::ShowFriendsUI

Plugins/Online/Android/OnlineSubsystemGooglePlay/Source/Private/OnlineExternalUIInterfaceGooglePlay.h, строка 27 · prototype

```
bool FOnlineExternalUIGooglePlay::ShowFriendsUI(int32 LocalUserNum)
```

[Разбор связанной реализации](symbols-0537.md#sym-536777)

<a id="sym-536791"></a>

## FOnlineExternalUIGooglePlay::ShowInviteUI

Plugins/Online/Android/OnlineSubsystemGooglePlay/Source/Private/OnlineExternalUIInterfaceGooglePlay.h, строка 28 · prototype

```
bool FOnlineExternalUIGooglePlay::ShowInviteUI(int32 LocalUserNum,FName SessionName)
```

[Разбор связанной реализации](symbols-0537.md#sym-536778)

<a id="sym-536792"></a>

## FOnlineExternalUIGooglePlay::ShowAchievementsUI

Plugins/Online/Android/OnlineSubsystemGooglePlay/Source/Private/OnlineExternalUIInterfaceGooglePlay.h, строка 29 · prototype

```
bool FOnlineExternalUIGooglePlay::ShowAchievementsUI(int32 LocalUserNum)
```

[Разбор связанной реализации](symbols-0537.md#sym-536779)

<a id="sym-536793"></a>

## FOnlineExternalUIGooglePlay::ShowLeaderboardUI

Plugins/Online/Android/OnlineSubsystemGooglePlay/Source/Private/OnlineExternalUIInterfaceGooglePlay.h, строка 30 · prototype

```
bool FOnlineExternalUIGooglePlay::ShowLeaderboardUI(const FString & LeaderboardName)
```

[Разбор связанной реализации](symbols-0537.md#sym-536780)

<a id="sym-536794"></a>

## FOnlineExternalUIGooglePlay::ShowWebURL

Plugins/Online/Android/OnlineSubsystemGooglePlay/Source/Private/OnlineExternalUIInterfaceGooglePlay.h, строка 31 · prototype

```
bool FOnlineExternalUIGooglePlay::ShowWebURL(const FString & Url,const FShowWebUrlParams & ShowParams,const FOnShowWebUrlClosedDelegate & Delegate=FOnShowWebUrlClosedDelegate ())
```

[Разбор связанной реализации](symbols-0537.md#sym-536781)

<a id="sym-536795"></a>

## FOnlineExternalUIGooglePlay::CloseWebURL

Plugins/Online/Android/OnlineSubsystemGooglePlay/Source/Private/OnlineExternalUIInterfaceGooglePlay.h, строка 32 · prototype

```
bool FOnlineExternalUIGooglePlay::CloseWebURL()
```

[Разбор связанной реализации](symbols-0537.md#sym-536782)

<a id="sym-536796"></a>

## FOnlineExternalUIGooglePlay::ShowProfileUI

Plugins/Online/Android/OnlineSubsystemGooglePlay/Source/Private/OnlineExternalUIInterfaceGooglePlay.h, строка 33 · prototype

```
bool FOnlineExternalUIGooglePlay::ShowProfileUI(const FUniqueNetId & Requestor,const FUniqueNetId & Requestee,const FOnProfileUIClosedDelegate & Delegate=FOnProfileUIClosedDelegate ())
```

[Разбор связанной реализации](symbols-0537.md#sym-536783)

<a id="sym-536797"></a>

## FOnlineExternalUIGooglePlay::ShowAccountUpgradeUI

Plugins/Online/Android/OnlineSubsystemGooglePlay/Source/Private/OnlineExternalUIInterfaceGooglePlay.h, строка 34 · prototype

```
bool FOnlineExternalUIGooglePlay::ShowAccountUpgradeUI(const FUniqueNetId & UniqueId)
```

[Разбор связанной реализации](symbols-0537.md#sym-536784)

<a id="sym-536798"></a>

## FOnlineExternalUIGooglePlay::ShowStoreUI

Plugins/Online/Android/OnlineSubsystemGooglePlay/Source/Private/OnlineExternalUIInterfaceGooglePlay.h, строка 35 · prototype

```
bool FOnlineExternalUIGooglePlay::ShowStoreUI(int32 LocalUserNum,const FShowStoreParams & ShowParams,const FOnShowStoreUIClosedDelegate & Delegate=FOnShowStoreUIClosedDelegate ())
```

[Разбор связанной реализации](symbols-0537.md#sym-536785)

<a id="sym-536799"></a>

## FOnlineExternalUIGooglePlay::ShowSendMessageUI

Plugins/Online/Android/OnlineSubsystemGooglePlay/Source/Private/OnlineExternalUIInterfaceGooglePlay.h, строка 36 · prototype

```
bool FOnlineExternalUIGooglePlay::ShowSendMessageUI(int32 LocalUserNum,const FShowSendMessageParams & ShowParams,const FOnShowSendMessageUIClosedDelegate & Delegate=FOnShowSendMessageUIClosedDelegate ())
```

[Разбор связанной реализации](symbols-0537.md#sym-536786)

<a id="sym-536800"></a>

## FUserOnlineAccountGooglePlay::FUserOnlineAccountGooglePlay

Plugins/Online/Android/OnlineSubsystemGooglePlay/Source/Private/OnlineIdentityInterfaceGooglePlay.cpp, строка 11 · function

```
FUserOnlineAccountGooglePlay::FUserOnlineAccountGooglePlay(const FUniqueNetIdGooglePlayRef & InPlayerNetId,FString InPlayerAlias,FString InAuthCode)
```

AST · строки 11–15

```
12 Инициализирует — : UniqueNetId(InPlayerNetId) , PlayerAlias(MoveTemp(InPlayerAlias)) , AuthCode(MoveTemp(InAuthCode))
15 Пустое тело функции.
```

<a id="sym-536801"></a>

## FUserOnlineAccountGooglePlay::GetUserId

Plugins/Online/Android/OnlineSubsystemGooglePlay/Source/Private/OnlineIdentityInterfaceGooglePlay.cpp, строка 18 · function

```
FUniqueNetIdRef FUserOnlineAccountGooglePlay::GetUserId() const
```

AST · строки 18–21

```
20 Возвращает UniqueNetId
```

<a id="sym-536802"></a>

## FUserOnlineAccountGooglePlay::GetRealName

Plugins/Online/Android/OnlineSubsystemGooglePlay/Source/Private/OnlineIdentityInterfaceGooglePlay.cpp, строка 23 · function

```
FString FUserOnlineAccountGooglePlay::GetRealName() const
```

Возвращает результат FString без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 23–26

```
25 Возвращает FString()
```

<a id="sym-536803"></a>

## FUserOnlineAccountGooglePlay::GetDisplayName

Plugins/Online/Android/OnlineSubsystemGooglePlay/Source/Private/OnlineIdentityInterfaceGooglePlay.cpp, строка 28 · function

```
FString FUserOnlineAccountGooglePlay::GetDisplayName(const FString & Platform=FString ()) const
```

AST · строки 28–31

```
30 Возвращает PlayerAlias
```

<a id="sym-536804"></a>

## FUserOnlineAccountGooglePlay::GetUserAttribute

Plugins/Online/Android/OnlineSubsystemGooglePlay/Source/Private/OnlineIdentityInterfaceGooglePlay.cpp, строка 33 · function

```
bool FUserOnlineAccountGooglePlay::GetUserAttribute(const FString & AttrName,FString & OutAttrValue) const
```

AST · строки 33–46

```
35 Если (AttrName == USER_ATTR_DISPLAYNAME)
37   Записывает в OutAttrValue значение PlayerAlias
38   Возвращает true
40 Иначе
40   Если (AttrName == USER_ATTR_ID)
42     Записывает в OutAttrValue значение UniqueNetId->ToString()
43     Возвращает true
45 Возвращает false
```

<a id="sym-536805"></a>

## FUserOnlineAccountGooglePlay::SetUserLocalAttribute

Plugins/Online/Android/OnlineSubsystemGooglePlay/Source/Private/OnlineIdentityInterfaceGooglePlay.cpp, строка 48 · function

```
bool FUserOnlineAccountGooglePlay::SetUserLocalAttribute(const FString & AttrName,const FString & InAttrValue)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 48–51

```
50 Возвращает false
```

<a id="sym-536806"></a>

## FUserOnlineAccountGooglePlay::GetAccessToken

Plugins/Online/Android/OnlineSubsystemGooglePlay/Source/Private/OnlineIdentityInterfaceGooglePlay.cpp, строка 54 · function

```
FString FUserOnlineAccountGooglePlay::GetAccessToken() const
```

Возвращает результат FString без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 54–57

```
56 Возвращает FString()
```

<a id="sym-536807"></a>

## FUserOnlineAccountGooglePlay::HasAccessTokenExpired

Plugins/Online/Android/OnlineSubsystemGooglePlay/Source/Private/OnlineIdentityInterfaceGooglePlay.cpp, строка 59 · function

```
bool FUserOnlineAccountGooglePlay::HasAccessTokenExpired(const FDateTime & Time) const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 59–62

```
61 Возвращает true
```

<a id="sym-536808"></a>

## FUserOnlineAccountGooglePlay::GetAuthAttribute

Plugins/Online/Android/OnlineSubsystemGooglePlay/Source/Private/OnlineIdentityInterfaceGooglePlay.cpp, строка 64 · function

```
bool FUserOnlineAccountGooglePlay::GetAuthAttribute(const FString & AttrName,FString & OutAttrValue) const
```

AST · строки 64–72

```
66 Если (AttrName == AUTH_ATTR_AUTHORIZATION_CODE && !AuthCode.IsEmpty())
68   Записывает в OutAttrValue значение AuthCode
69   Возвращает true
71 Возвращает false
```

<a id="sym-536809"></a>

## FUserOnlineAccountGooglePlay::SetUserAttribute

Plugins/Online/Android/OnlineSubsystemGooglePlay/Source/Private/OnlineIdentityInterfaceGooglePlay.cpp, строка 74 · function

```
bool FUserOnlineAccountGooglePlay::SetUserAttribute(const FString & AttrName,const FString & AttrValue)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 74–77

```
76 Возвращает false
```

<a id="sym-536810"></a>

## FOnlineIdentityGooglePlay::FOnlineIdentityGooglePlay

Plugins/Online/Android/OnlineSubsystemGooglePlay/Source/Private/OnlineIdentityInterfaceGooglePlay.cpp, строка 84 · function

```
FOnlineIdentityGooglePlay::FOnlineIdentityGooglePlay(FOnlineSubsystemGooglePlay * InSubsystem)
```

AST · строки 84–91

```
85 Инициализирует — : MainSubsystem(InSubsystem)
87 Вызывает UE_LOG_ONLINE_IDENTITY(Display, TEXT("FOnlineIdentityGooglePlay::FOnlineIdentityGooglePlay()"))
88 Вызывает check(MainSubsystem != nullptr)
90 Вызывает ClearIdentity()
```

<a id="sym-536811"></a>

## FOnlineIdentityGooglePlay::ClearIdentity

Plugins/Online/Android/OnlineSubsystemGooglePlay/Source/Private/OnlineIdentityInterfaceGooglePlay.cpp, строка 93 · function

```
void FOnlineIdentityGooglePlay::ClearIdentity()
```

Передаёт управление LocalPlayerAccount.Reset без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 93–96

```
95 Вызывает LocalPlayerAccount.Reset()
```

<a id="sym-536812"></a>

## FOnlineIdentityGooglePlay::GetUserAccount

Plugins/Online/Android/OnlineSubsystemGooglePlay/Source/Private/OnlineIdentityInterfaceGooglePlay.cpp, строка 98 · function

```
TSharedPtr<FUserOnlineAccount> FOnlineIdentityGooglePlay::GetUserAccount(const FUniqueNetId & UserId) const
```

AST · строки 98–105

```
100 Если (LocalPlayerAccount && *LocalPlayerAccount->GetUserId() == UserId)
102   Возвращает LocalPlayerAccount
104 Возвращает nullptr
```

<a id="sym-536813"></a>

## FOnlineIdentityGooglePlay::GetAllUserAccounts

Plugins/Online/Android/OnlineSubsystemGooglePlay/Source/Private/OnlineIdentityInterfaceGooglePlay.cpp, строка 107 · function

```
TArray<TSharedPtr<FUserOnlineAccount>> FOnlineIdentityGooglePlay::GetAllUserAccounts() const
```

AST · строки 107–116

```
109 Объявляет — TArray<TSharedPtr<FUserOnlineAccount> > Result;
110 Если (LocalPlayerAccount)
112   Вызывает Result.Add(LocalPlayerAccount)
115 Возвращает Result
```

<a id="sym-536814"></a>

## FOnlineIdentityGooglePlay::Login

Plugins/Online/Android/OnlineSubsystemGooglePlay/Source/Private/OnlineIdentityInterfaceGooglePlay.cpp, строка 118 · function

```
bool FOnlineIdentityGooglePlay::Login(int32 LocalUserNum,const FOnlineAccountCredentials & AccountCredentials)
```

AST · строки 118–137

```
120 Если (LocalUserNum > 0)
122   Вызывает TriggerOnLoginCompleteDelegates(LocalUserNum, false, *FUniqueNetIdGooglePlay::EmptyId(), FString("FOnlineIdentityGooglePlay does not support more than 1 local player"))
123   Возвращает false
126 Если (LocalPlayerAccount.IsValid())
128   Вызывает TriggerOnLoginCompleteDelegates(0, true, *LocalPlayerAccount->GetUserId(), TEXT(""))
129   Возвращает false
132 Объявляет — auto Settings = GetDefault<UAndroidRuntimeSettings>();
134 Вызывает MainSubsystem->QueueAsyncTask(new FOnlineAsyncTaskGooglePlayLogin(MainSubsystem, Settings->PlayGamesClientId, Settings->bForceRefreshToken))
136 Возвращает true
```

<a id="sym-536815"></a>

## FOnlineIdentityGooglePlay::SetIdentityData

Plugins/Online/Android/OnlineSubsystemGooglePlay/Source/Private/OnlineIdentityInterfaceGooglePlay.cpp, строка 139 · function

```
void FOnlineIdentityGooglePlay::SetIdentityData(const FUniqueNetIdGooglePlayPtr & InPlayerNetId,FString InPlayerAlias,FString InAuthCode)
```

AST · строки 139–142

```
141 Записывает в LocalPlayerAccount значение MakeShared<FUserOnlineAccountGooglePlay>(InPlayerNetId.ToSharedRef(), MoveTemp(InPlayerAlias), MoveTemp(InAuthCode))
```

<a id="sym-536816"></a>

## FOnlineIdentityGooglePlay::Logout

Plugins/Online/Android/OnlineSubsystemGooglePlay/Source/Private/OnlineIdentityInterfaceGooglePlay.cpp, строка 144 · function

```
bool FOnlineIdentityGooglePlay::Logout(int32 LocalUserNum)
```

AST · строки 144–157

```
146 Если (LocalUserNum == 0)
148   Объявляет — bool bWasLoggedIn = LocalPlayerAccount.IsValid();
149   Вызывает ClearIdentity()
150   Если (bWasLoggedIn)
152     Вызывает TriggerOnLoginStatusChangedDelegates(0, ELoginStatus::LoggedIn, ELoginStatus::NotLoggedIn, *FUniqueNetIdGooglePlay::EmptyId())
153     Вызывает TriggerOnLoginChangedDelegates(0)
156 Возвращает false
```

<a id="sym-536817"></a>

## FOnlineIdentityGooglePlay::AutoLogin

Plugins/Online/Android/OnlineSubsystemGooglePlay/Source/Private/OnlineIdentityInterfaceGooglePlay.cpp, строка 159 · function

```
bool FOnlineIdentityGooglePlay::AutoLogin(int32 LocalUserNum)
```

AST · строки 159–162

```
161 Возвращает Login(LocalUserNum, FOnlineAccountCredentials())
```

<a id="sym-536818"></a>

## FOnlineIdentityGooglePlay::GetLoginStatus

Plugins/Online/Android/OnlineSubsystemGooglePlay/Source/Private/OnlineIdentityInterfaceGooglePlay.cpp, строка 164 · function

```
ELoginStatus::Type FOnlineIdentityGooglePlay::GetLoginStatus(int32 LocalUserNum) const
```

AST · строки 164–174

```
166 Если (LocalUserNum == 0 && LocalPlayerAccount.IsValid())
168   Возвращает ELoginStatus::LoggedIn
170 Иначе
172   Возвращает ELoginStatus::NotLoggedIn
```

<a id="sym-536819"></a>

## FOnlineIdentityGooglePlay::GetLoginStatus

Plugins/Online/Android/OnlineSubsystemGooglePlay/Source/Private/OnlineIdentityInterfaceGooglePlay.cpp, строка 176 · function

```
ELoginStatus::Type FOnlineIdentityGooglePlay::GetLoginStatus(const FUniqueNetId & UserId) const
```

AST · строки 176–186

```
178 Если (UserId.IsValid() && LocalPlayerAccount && *LocalPlayerAccount->GetUserId() == UserId)
180   Возвращает ELoginStatus::LoggedIn
182 Иначе
184   Возвращает ELoginStatus::NotLoggedIn
```

<a id="sym-536820"></a>

## FOnlineIdentityGooglePlay::GetUniquePlayerId

Plugins/Online/Android/OnlineSubsystemGooglePlay/Source/Private/OnlineIdentityInterfaceGooglePlay.cpp, строка 188 · function

```
FUniqueNetIdPtr FOnlineIdentityGooglePlay::GetUniquePlayerId(int32 LocalUserNum) const
```

AST · строки 188–196

```
190 Если (LocalUserNum == 0 && LocalPlayerAccount)
192   Возвращает LocalPlayerAccount->GetUserId()
195 Возвращает FUniqueNetIdGooglePlay::EmptyId()
```

<a id="sym-536821"></a>

## FOnlineIdentityGooglePlay::CreateUniquePlayerId

Plugins/Online/Android/OnlineSubsystemGooglePlay/Source/Private/OnlineIdentityInterfaceGooglePlay.cpp, строка 198 · function

```
FUniqueNetIdPtr FOnlineIdentityGooglePlay::CreateUniquePlayerId(uint8 * Bytes,int32 Size)
```

AST · строки 198–210

```
200 Если ( Bytes && Size == sizeof(uint64) )
202   Объявляет — int32 StrLen = FCString::Strlen((TCHAR*)Bytes);
203   Если (StrLen > 0)
205     Объявляет — FString StrId((TCHAR*)Bytes);
206     Возвращает FUniqueNetIdGooglePlay::Create(StrId)
209 Возвращает NULL
```

<a id="sym-536822"></a>

## FOnlineIdentityGooglePlay::CreateUniquePlayerId

Plugins/Online/Android/OnlineSubsystemGooglePlay/Source/Private/OnlineIdentityInterfaceGooglePlay.cpp, строка 212 · function

```
FUniqueNetIdPtr FOnlineIdentityGooglePlay::CreateUniquePlayerId(const FString & Str)
```

Возвращает результат FUniqueNetIdGooglePlay::Create с аргументами Str. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 212–215

```
214 Возвращает FUniqueNetIdGooglePlay::Create(Str)
```

<a id="sym-536823"></a>

## FOnlineIdentityGooglePlay::GetPlayerNickname

Plugins/Online/Android/OnlineSubsystemGooglePlay/Source/Private/OnlineIdentityInterfaceGooglePlay.cpp, строка 217 · function

```
FString FOnlineIdentityGooglePlay::GetPlayerNickname(int32 LocalUserNum) const
```

AST · строки 217–227

```
219 Если (LocalUserNum == 0 && LocalPlayerAccount)
221   Возвращает LocalPlayerAccount->GetDisplayName()
223 Иначе
225   Возвращает FString()
```

<a id="sym-536824"></a>

## FOnlineIdentityGooglePlay::GetPlayerNickname

Plugins/Online/Android/OnlineSubsystemGooglePlay/Source/Private/OnlineIdentityInterfaceGooglePlay.cpp, строка 229 · function

```
FString FOnlineIdentityGooglePlay::GetPlayerNickname(const FUniqueNetId & UserId) const
```

AST · строки 229–239

```
231 Если (UserId.IsValid() && LocalPlayerAccount && *LocalPlayerAccount->GetUserId() == UserId)
233   Возвращает GetPlayerNickname(0)
235 Иначе
237   Возвращает FString()
```

<a id="sym-536825"></a>

## FOnlineIdentityGooglePlay::GetAuthToken

Plugins/Online/Android/OnlineSubsystemGooglePlay/Source/Private/OnlineIdentityInterfaceGooglePlay.cpp, строка 241 · function

```
FString FOnlineIdentityGooglePlay::GetAuthToken(int32 LocalUserNum) const
```

AST · строки 241–248

```
243 Если (LocalUserNum == 0 && LocalPlayerAccount)
245   Возвращает LocalPlayerAccount->GetAccessToken()
247 Возвращает FString()
```

<a id="sym-536826"></a>

## FOnlineIdentityGooglePlay::RevokeAuthToken

Plugins/Online/Android/OnlineSubsystemGooglePlay/Source/Private/OnlineIdentityInterfaceGooglePlay.cpp, строка 250 · function

```
void FOnlineIdentityGooglePlay::RevokeAuthToken(const FUniqueNetId & UserId,const FOnRevokeAuthTokenCompleteDelegate & Delegate)
```

AST · строки 250–258

```
252 Вызывает UE_LOG_ONLINE_IDENTITY(Display, TEXT("FOnlineIdentityGooglePlay::RevokeAuthToken not implemented"))
253 Объявляет — FUniqueNetIdRef UserIdRef(UserId.AsShared());
254 Вызывает MainSubsystem->ExecuteNextTick([UserIdRef, Delegate]() { Delegate.ExecuteIfBound(*UserIdRef, FOnlineError(FString(TEXT("RevokeAuthToken not implemented")))); })
```

<a id="sym-536827"></a>

## FOnlineIdentityGooglePlay::RevokeAuthToken::__anon4205c11e0102

Plugins/Online/Android/OnlineSubsystemGooglePlay/Source/Private/OnlineIdentityInterfaceGooglePlay.cpp, строка 255 · function

```
FOnlineIdentityGooglePlay::RevokeAuthToken::__anon4205c11e0102()
```

Лямбда AST · строки 255–257

```
254 Захват лямбды — [UserIdRef, Delegate]
256 Вызывает Delegate.ExecuteIfBound(*UserIdRef, FOnlineError(FString(TEXT("RevokeAuthToken not implemented"))))
```

<a id="sym-536828"></a>

## FOnlineIdentityGooglePlay::GetUserPrivilege

Plugins/Online/Android/OnlineSubsystemGooglePlay/Source/Private/OnlineIdentityInterfaceGooglePlay.cpp, строка 260 · function

```
void FOnlineIdentityGooglePlay::GetUserPrivilege(const FUniqueNetId & UserId,EUserPrivileges::Type Privilege,const FOnGetUserPrivilegeCompleteDelegate & Delegate,EShowPrivilegeResolveUI ShowResolveUI)
```

AST · строки 260–263

```
262 Вызывает Delegate.ExecuteIfBound(UserId, Privilege, (uint32)EPrivilegeResults::NoFailures)
```

<a id="sym-536829"></a>

## FOnlineIdentityGooglePlay::GetPlatformUserIdFromUniqueNetId

Plugins/Online/Android/OnlineSubsystemGooglePlay/Source/Private/OnlineIdentityInterfaceGooglePlay.cpp, строка 265 · function

```
FPlatformUserId FOnlineIdentityGooglePlay::GetPlatformUserIdFromUniqueNetId(const FUniqueNetId & NetId) const
```

AST · строки 265–277

```
267 Цикл — for (int i = 0; i < MAX_LOCAL_PLAYERS; ++i)
269   Объявляет — auto CurrentUniqueId = GetUniquePlayerId(i);
270   Если (CurrentUniqueId.IsValid() && (*CurrentUniqueId == NetId))
272     Возвращает GetPlatformUserIdFromLocalUserNum(i)
276 Возвращает PLATFORMUSERID_NONE
```

<a id="sym-536830"></a>

## FOnlineIdentityGooglePlay::GetAuthType

Plugins/Online/Android/OnlineSubsystemGooglePlay/Source/Private/OnlineIdentityInterfaceGooglePlay.cpp, строка 279 · function

```
FString FOnlineIdentityGooglePlay::GetAuthType() const
```

Возвращает результат TEXT с аргументами "". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 279–282

```
281 Возвращает TEXT("")
```

<a id="sym-536831"></a>

## TEMP_UNIQUENETIDSTRING_SUBCLASS

Plugins/Online/Android/OnlineSubsystemGooglePlay/Source/Private/OnlineIdentityInterfaceGooglePlay.h, строка 10 · prototype

```
TEMP_UNIQUENETIDSTRING_SUBCLASS(FUniqueNetIdGooglePlay,GOOGLEPLAY_SUBSYSTEM)
```

[Одноимённые определения макроса](macros.md#macro-1858)

Комментарий исходника

```
from OnlineSubsystemTypes.h
```

<a id="sym-536832"></a>

## FOnlineIdentityGooglePlay::SetIdentityData

Plugins/Online/Android/OnlineSubsystemGooglePlay/Source/Private/OnlineIdentityInterfaceGooglePlay.h, строка 26 · prototype

```
void FOnlineIdentityGooglePlay::SetIdentityData(const FUniqueNetIdGooglePlayPtr & PlayerNetId,FString PlayerAlias,FString AuthCode)
```

[Разбор связанной реализации](symbols-0537.md#sym-536815)

<a id="sym-536833"></a>

## FOnlineIdentityGooglePlay::ClearIdentity

Plugins/Online/Android/OnlineSubsystemGooglePlay/Source/Private/OnlineIdentityInterfaceGooglePlay.h, строка 27 · prototype

```
void FOnlineIdentityGooglePlay::ClearIdentity()
```

[Разбор связанной реализации](symbols-0537.md#sym-536811)

<a id="sym-536834"></a>

## FOnlineIdentityGooglePlay::GetUserAccount

Plugins/Online/Android/OnlineSubsystemGooglePlay/Source/Private/OnlineIdentityInterfaceGooglePlay.h, строка 32 · prototype

```
TSharedPtr<FUserOnlineAccount> FOnlineIdentityGooglePlay::GetUserAccount(const FUniqueNetId & UserId) const
```

[Разбор связанной реализации](symbols-0537.md#sym-536812)

Комментарий исходника

```
~ Begin IOnlineIdentity Interface
```

<a id="sym-536835"></a>

## FOnlineIdentityGooglePlay::GetAllUserAccounts

Plugins/Online/Android/OnlineSubsystemGooglePlay/Source/Private/OnlineIdentityInterfaceGooglePlay.h, строка 33 · prototype

```
TArray<TSharedPtr<FUserOnlineAccount>> FOnlineIdentityGooglePlay::GetAllUserAccounts() const
```

[Разбор связанной реализации](symbols-0537.md#sym-536813)

<a id="sym-536836"></a>

## FOnlineIdentityGooglePlay::Login

Plugins/Online/Android/OnlineSubsystemGooglePlay/Source/Private/OnlineIdentityInterfaceGooglePlay.h, строка 34 · prototype

```
bool FOnlineIdentityGooglePlay::Login(int32 LocalUserNum,const FOnlineAccountCredentials & AccountCredentials)
```

[Разбор связанной реализации](symbols-0537.md#sym-536814)

<a id="sym-536837"></a>

## FOnlineIdentityGooglePlay::Logout

Plugins/Online/Android/OnlineSubsystemGooglePlay/Source/Private/OnlineIdentityInterfaceGooglePlay.h, строка 35 · prototype

```
bool FOnlineIdentityGooglePlay::Logout(int32 LocalUserNum)
```

[Разбор связанной реализации](symbols-0537.md#sym-536816)

<a id="sym-536838"></a>

## FOnlineIdentityGooglePlay::AutoLogin

Plugins/Online/Android/OnlineSubsystemGooglePlay/Source/Private/OnlineIdentityInterfaceGooglePlay.h, строка 36 · prototype

```
bool FOnlineIdentityGooglePlay::AutoLogin(int32 LocalUserNum)
```

[Разбор связанной реализации](symbols-0537.md#sym-536817)

<a id="sym-536839"></a>

## FOnlineIdentityGooglePlay::GetUniquePlayerId

Plugins/Online/Android/OnlineSubsystemGooglePlay/Source/Private/OnlineIdentityInterfaceGooglePlay.h, строка 37 · prototype

```
FUniqueNetIdPtr FOnlineIdentityGooglePlay::GetUniquePlayerId(int32 LocalUserNum) const
```

[Разбор связанной реализации](symbols-0537.md#sym-536820)

<a id="sym-536840"></a>

## FOnlineIdentityGooglePlay::CreateUniquePlayerId

Plugins/Online/Android/OnlineSubsystemGooglePlay/Source/Private/OnlineIdentityInterfaceGooglePlay.h, строка 38 · prototype

```
FUniqueNetIdPtr FOnlineIdentityGooglePlay::CreateUniquePlayerId(uint8 * Bytes,int32 Size)
```

[Разбор связанной реализации](symbols-0537.md#sym-536821)

<a id="sym-536841"></a>

## FOnlineIdentityGooglePlay::CreateUniquePlayerId

Plugins/Online/Android/OnlineSubsystemGooglePlay/Source/Private/OnlineIdentityInterfaceGooglePlay.h, строка 39 · prototype

```
FUniqueNetIdPtr FOnlineIdentityGooglePlay::CreateUniquePlayerId(const FString & Str)
```

[Разбор связанной реализации](symbols-0537.md#sym-536822)

<a id="sym-536842"></a>

## FOnlineIdentityGooglePlay::GetLoginStatus

Plugins/Online/Android/OnlineSubsystemGooglePlay/Source/Private/OnlineIdentityInterfaceGooglePlay.h, строка 40 · prototype

```
ELoginStatus::Type FOnlineIdentityGooglePlay::GetLoginStatus(int32 LocalUserNum) const
```

[Разбор связанной реализации](symbols-0537.md#sym-536818)

<a id="sym-536843"></a>

## FOnlineIdentityGooglePlay::GetLoginStatus

Plugins/Online/Android/OnlineSubsystemGooglePlay/Source/Private/OnlineIdentityInterfaceGooglePlay.h, строка 41 · prototype

```
ELoginStatus::Type FOnlineIdentityGooglePlay::GetLoginStatus(const FUniqueNetId & UserId) const
```

[Разбор связанной реализации](symbols-0537.md#sym-536819)

<a id="sym-536844"></a>

## FOnlineIdentityGooglePlay::GetPlayerNickname

Plugins/Online/Android/OnlineSubsystemGooglePlay/Source/Private/OnlineIdentityInterfaceGooglePlay.h, строка 42 · prototype

```
FString FOnlineIdentityGooglePlay::GetPlayerNickname(int32 LocalUserNum) const
```

[Разбор связанной реализации](symbols-0537.md#sym-536823)

<a id="sym-536845"></a>

## FOnlineIdentityGooglePlay::GetPlayerNickname

Plugins/Online/Android/OnlineSubsystemGooglePlay/Source/Private/OnlineIdentityInterfaceGooglePlay.h, строка 43 · prototype

```
FString FOnlineIdentityGooglePlay::GetPlayerNickname(const FUniqueNetId & UserId) const
```

[Разбор связанной реализации](symbols-0537.md#sym-536824)

<a id="sym-536846"></a>

## FOnlineIdentityGooglePlay::GetAuthToken

Plugins/Online/Android/OnlineSubsystemGooglePlay/Source/Private/OnlineIdentityInterfaceGooglePlay.h, строка 44 · prototype

```
FString FOnlineIdentityGooglePlay::GetAuthToken(int32 LocalUserNum) const
```

[Разбор связанной реализации](symbols-0537.md#sym-536825)

<a id="sym-536847"></a>

## FOnlineIdentityGooglePlay::RevokeAuthToken

Plugins/Online/Android/OnlineSubsystemGooglePlay/Source/Private/OnlineIdentityInterfaceGooglePlay.h, строка 45 · prototype

```
void FOnlineIdentityGooglePlay::RevokeAuthToken(const FUniqueNetId & UserId,const FOnRevokeAuthTokenCompleteDelegate & Delegate)
```

[Разбор связанной реализации](symbols-0537.md#sym-536826)

<a id="sym-536848"></a>

## FOnlineIdentityGooglePlay::GetUserPrivilege

Plugins/Online/Android/OnlineSubsystemGooglePlay/Source/Private/OnlineIdentityInterfaceGooglePlay.h, строка 46 · prototype

```
void FOnlineIdentityGooglePlay::GetUserPrivilege(const FUniqueNetId & UserId,EUserPrivileges::Type Privilege,const FOnGetUserPrivilegeCompleteDelegate & Delegate,EShowPrivilegeResolveUI ShowResolveUI=EShowPrivilegeResolveUI::Default)
```

[Разбор связанной реализации](symbols-0537.md#sym-536828)

<a id="sym-536849"></a>

## FOnlineIdentityGooglePlay::GetPlatformUserIdFromUniqueNetId

Plugins/Online/Android/OnlineSubsystemGooglePlay/Source/Private/OnlineIdentityInterfaceGooglePlay.h, строка 47 · prototype

```
FPlatformUserId FOnlineIdentityGooglePlay::GetPlatformUserIdFromUniqueNetId(const FUniqueNetId & NetId) const
```

[Разбор связанной реализации](symbols-0537.md#sym-536829)

<a id="sym-536850"></a>

## FOnlineIdentityGooglePlay::GetAuthType

Plugins/Online/Android/OnlineSubsystemGooglePlay/Source/Private/OnlineIdentityInterfaceGooglePlay.h, строка 48 · prototype

```
FString FOnlineIdentityGooglePlay::GetAuthType() const
```

[Разбор связанной реализации](symbols-0537.md#sym-536830)

<a id="sym-536851"></a>

## UE::Jni::FGooglePlayGamesWrapper::nativeLoginSuccess

Plugins/Online/Android/OnlineSubsystemGooglePlay/Source/Private/OnlineJniGooglePlayGamesWrapper.h, строка 17 · prototype

```
void JNICALL UE::Jni::FGooglePlayGamesWrapper::nativeLoginSuccess(JNIEnv * env,jclass clazz,jlong TaskPtr,jstring InPlayerId,jstring InPlayerDisplayName,jstring InAuthCode)
```

[Разбор связанной реализации](symbols-0537.md#sym-536666)

<a id="sym-536852"></a>

## UE::Jni::FGooglePlayGamesWrapper::nativeLoginFailed

Plugins/Online/Android/OnlineSubsystemGooglePlay/Source/Private/OnlineJniGooglePlayGamesWrapper.h, строка 18 · prototype

```
void JNICALL UE::Jni::FGooglePlayGamesWrapper::nativeLoginFailed(JNIEnv * env,jclass clazz,jlong TaskPtr)
```

[Разбор связанной реализации](symbols-0537.md#sym-536667)

<a id="sym-536853"></a>

## UE::Jni::FGooglePlayGamesWrapper::nativeLeaderboardRequestSuccess

Plugins/Online/Android/OnlineSubsystemGooglePlay/Source/Private/OnlineJniGooglePlayGamesWrapper.h, строка 19 · prototype

```
void JNICALL UE::Jni::FGooglePlayGamesWrapper::nativeLeaderboardRequestSuccess(JNIEnv * env,jclass clazz,jlong TaskPtr,jstring InDisplayName,jstring InPlayerId,jlong InRank,jlong InRawScore)
```

[Разбор связанной реализации](symbols-0537.md#sym-536668)

<a id="sym-536854"></a>

## UE::Jni::FGooglePlayGamesWrapper::nativeLeaderboardRequestFailed

Plugins/Online/Android/OnlineSubsystemGooglePlay/Source/Private/OnlineJniGooglePlayGamesWrapper.h, строка 20 · prototype

```
void JNICALL UE::Jni::FGooglePlayGamesWrapper::nativeLeaderboardRequestFailed(JNIEnv * env,jclass clazz,jlong TaskPtr)
```

[Разбор связанной реализации](symbols-0537.md#sym-536669)

<a id="sym-536855"></a>

## UE::Jni::FGooglePlayGamesWrapper::nativeFlushLeaderboardsCompleted

Plugins/Online/Android/OnlineSubsystemGooglePlay/Source/Private/OnlineJniGooglePlayGamesWrapper.h, строка 21 · prototype

```
void JNICALL UE::Jni::FGooglePlayGamesWrapper::nativeFlushLeaderboardsCompleted(JNIEnv * env,jclass clazz,jlong TaskPtr,jboolean InSuccess)
```

[Разбор связанной реализации](symbols-0537.md#sym-536670)

<a id="sym-536856"></a>

## UE::Jni::FGooglePlayGamesWrapper::nativeQueryAchievementsSuccess

Plugins/Online/Android/OnlineSubsystemGooglePlay/Source/Private/OnlineJniGooglePlayGamesWrapper.h, строка 22 · prototype

```
void JNICALL UE::Jni::FGooglePlayGamesWrapper::nativeQueryAchievementsSuccess(JNIEnv * env,jclass clazz,jlong TaskPtr,Java::Lang::TArray<jstring> * InAchievementIds,Java::Lang::TArray<jint> * InTypes,Java::Lang::TArray<jint> * InSteps,Java::Lang::TArray<jint> * InTotalSteps,Java::Lang::TArray<jstring> * InTitles,Java::Lang::TArray<jstring> * InDescriptions,Java::Lang::TArray<jboolean> * InIsHidden,Java::Lang::TArray<jlong> * InLastUpdatedTimestamps)
```

[Разбор связанной реализации](symbols-0537.md#sym-536671)

<a id="sym-536857"></a>

## UE::Jni::FGooglePlayGamesWrapper::nativeQueryAchievementsFailed

Plugins/Online/Android/OnlineSubsystemGooglePlay/Source/Private/OnlineJniGooglePlayGamesWrapper.h, строка 23 · prototype

```
void JNICALL UE::Jni::FGooglePlayGamesWrapper::nativeQueryAchievementsFailed(JNIEnv * env,jclass clazz,jlong TaskPtr)
```

[Разбор связанной реализации](symbols-0537.md#sym-536672)

<a id="sym-536858"></a>

## UE::Jni::FGooglePlayGamesWrapper::nativeWriteAchievementsCompleted

Plugins/Online/Android/OnlineSubsystemGooglePlay/Source/Private/OnlineJniGooglePlayGamesWrapper.h, строка 24 · prototype

```
void JNICALL UE::Jni::FGooglePlayGamesWrapper::nativeWriteAchievementsCompleted(JNIEnv * env,jclass clazz,jlong TaskPtr,Java::Lang::TArray<jstring> * InSucceeded)
```

[Разбор связанной реализации](symbols-0537.md#sym-536673)

<a id="sym-536859"></a>

## UE::Jni::FGooglePlayStoreHelper::NativeQueryComplete

Plugins/Online/Android/OnlineSubsystemGooglePlay/Source/Private/OnlineJniGooglePlayStoreHelper.h, строка 17 · prototype

```
void JNICALL UE::Jni::FGooglePlayStoreHelper::NativeQueryComplete(JNIEnv * env,jobject thiz,jint ResponseCode,Java::Lang::TArray<jstring> * ProductIDs,Java::Lang::TArray<jstring> * Titles,Java::Lang::TArray<jstring> * Descriptions,Java::Lang::TArray<jstring> * Prices,Java::Lang::TArray<jlong> * PriceValuesRaw,Java::Lang::TArray<jstring> * CurrencyCodes,Java::Lang::TArray<jstring> * RegularPrices,Java::Lang::TArray<jlong> * RegularPriceValuesRaw,Java::Lang::TArray<jint> * DiscountTypes)
```

[Разбор связанной реализации](symbols-0537.md#sym-536951)

<a id="sym-536860"></a>

## UE::Jni::FGooglePlayStoreHelper::NativeQueryExistingPurchasesComplete

Plugins/Online/Android/OnlineSubsystemGooglePlay/Source/Private/OnlineJniGooglePlayStoreHelper.h, строка 18 · prototype

```
void JNICALL UE::Jni::FGooglePlayStoreHelper::NativeQueryExistingPurchasesComplete(JNIEnv * env,jobject thiz,jint ResponseCode,Java::Lang::TArray<jstring,2> * ProductIDs,Java::Lang::TArray<jint> * PurchaseStatesArray,Java::Lang::TArray<jstring> * PurchaseTokens,Java::Lang::TArray<jstring> * ReceiptsData,Java::Lang::TArray<jstring> * Signatures)
```

[Разбор связанной реализации](symbols-0537.md#sym-536930)

<a id="sym-536861"></a>

## UE::Jni::FGooglePlayStoreHelper::NativePurchaseComplete

Plugins/Online/Android/OnlineSubsystemGooglePlay/Source/Private/OnlineJniGooglePlayStoreHelper.h, строка 19 · prototype

```
void JNICALL UE::Jni::FGooglePlayStoreHelper::NativePurchaseComplete(JNIEnv * env,jobject thiz,jint JavaResponseCode,Java::Lang::TArray<jstring> * JavaProductIds,jint JavaPurchaseState,jstring JavaPurchaseToken,jstring JavaReceiptData,jstring JavaSignature)
```

[Разбор связанной реализации](symbols-0537.md#sym-536932)

<a id="sym-536862"></a>

## UE::Jni::FGooglePlayStoreHelper::NativeConsumeComplete

Plugins/Online/Android/OnlineSubsystemGooglePlay/Source/Private/OnlineJniGooglePlayStoreHelper.h, строка 20 · prototype

```
void JNICALL UE::Jni::FGooglePlayStoreHelper::NativeConsumeComplete(JNIEnv * env,jobject thiz,jint JavaResponseCode,jstring JavaPurchaseToken)
```

[Разбор связанной реализации](symbols-0537.md#sym-536934)

<a id="sym-536863"></a>

## UE::Jni::FGooglePlayStoreHelper::NativeAcknowledgeComplete

Plugins/Online/Android/OnlineSubsystemGooglePlay/Source/Private/OnlineJniGooglePlayStoreHelper.h, строка 21 · prototype

```
void JNICALL UE::Jni::FGooglePlayStoreHelper::NativeAcknowledgeComplete(JNIEnv * env,jobject thiz,jint JavaResponseCode,jstring JavaPurchaseToken)
```

[Разбор связанной реализации](symbols-0537.md#sym-536935)

<a id="sym-536864"></a>

## UE::Jni::FGooglePlayStoreHelper::NativeAlternativeBillingOnlyInformationDialogComplete

Plugins/Online/Android/OnlineSubsystemGooglePlay/Source/Private/OnlineJniGooglePlayStoreHelper.h, строка 22 · prototype

```
void JNICALL UE::Jni::FGooglePlayStoreHelper::NativeAlternativeBillingOnlyInformationDialogComplete(JNIEnv * env,jobject thiz,jint JavaResponseCode)
```

[Разбор связанной реализации](symbols-0537.md#sym-536936)

<a id="sym-536865"></a>

## LeaderboardsGooglePlayDetail::GetGooglePlayLeaderboardId

Plugins/Online/Android/OnlineSubsystemGooglePlay/Source/Private/OnlineLeaderboardInterfaceGooglePlay.cpp, строка 13 · function

```
TOptional<FString> LeaderboardsGooglePlayDetail::GetGooglePlayLeaderboardId(const UAndroidRuntimeSettings * Settings,const FString & LeaderboardName)
```

AST · строки 13–25

```
15 Перебор — for(const auto& Mapping : Settings->LeaderboardMap)
17   Если (Mapping.Name == LeaderboardName)
19     Возвращает Mapping.LeaderboardID
23 Вызывает UE_LOG_ONLINE_LEADERBOARD(Warning, TEXT( "GetGooglePlayLeaderboardId: No mapping for leaderboard %s"), *LeaderboardName )
24 Возвращает NullOpt
```

<a id="sym-536866"></a>

## FOnlineLeaderboardsGooglePlay::FOnlineLeaderboardsGooglePlay

Plugins/Online/Android/OnlineSubsystemGooglePlay/Source/Private/OnlineLeaderboardInterfaceGooglePlay.cpp, строка 28 · function

```
FOnlineLeaderboardsGooglePlay::FOnlineLeaderboardsGooglePlay(FOnlineSubsystemGooglePlay * InSubsystem)
```

AST · строки 28–32

```
29 Инициализирует — : Subsystem(InSubsystem)
31 Вызывает check(Subsystem)
```

<a id="sym-536867"></a>

## FOnlineLeaderboardsGooglePlay::IsLocalPlayer

Plugins/Online/Android/OnlineSubsystemGooglePlay/Source/Private/OnlineLeaderboardInterfaceGooglePlay.cpp, строка 34 · function

```
bool FOnlineLeaderboardsGooglePlay::IsLocalPlayer(const FUniqueNetId & PlayerId) const
```

AST · строки 34–43

```
36 Если (!PlayerId.IsValid())
38   Возвращает false
40 Объявляет — FOnlineIdentityGooglePlayPtr IdentityInt = Subsystem->GetIdentityGooglePlay();
41 Объявляет — FUniqueNetIdPtr LocalPlayerNetId = IdentityInt->GetUniquePlayerId(0);
42 Возвращает LocalPlayerNetId? *LocalPlayerNetId == PlayerId : false
```

<a id="sym-536868"></a>

## FOnlineLeaderboardsGooglePlay::ReadLeaderboards

Plugins/Online/Android/OnlineSubsystemGooglePlay/Source/Private/OnlineLeaderboardInterfaceGooglePlay.cpp, строка 45 · function

```
bool FOnlineLeaderboardsGooglePlay::ReadLeaderboards(const TArray<FUniqueNetIdRef> & Players,FOnlineLeaderboardReadRef & ReadObject)
```

AST · строки 45–62

```
47 Если (Algo::NoneOf(Players, [this](const FUniqueNetIdRef& PlayerId) { return IsLocalPlayer(*PlayerId); }))
49   Вызывает UE_LOG_ONLINE_LEADERBOARD(Warning, TEXT("ReadLeaderboards failed because was called using non local players or local player is not logged in"))
50   Возвращает false
53 Вызывает ReadObject->Rows.Empty()
55 Объявляет — auto Settings = GetDefault<UAndroidRuntimeSettings>();
56 Если (TOptional<FString> PlatformLeaderboardId = LeaderboardsGooglePlayDetail::GetGooglePlayLeaderboardId(Settings, ReadObject->LeaderboardName))
58   Вызывает Subsystem->QueueAsyncTask(new FOnlineAsyncTaskGooglePlayReadLeaderboard( Subsystem, ReadObject, *PlatformLeaderboardId))
59   Возвращает true
61 Возвращает false
```

<a id="sym-536869"></a>

## FOnlineLeaderboardsGooglePlay::ReadLeaderboards::__anon4800cd690102

Plugins/Online/Android/OnlineSubsystemGooglePlay/Source/Private/OnlineLeaderboardInterfaceGooglePlay.cpp, строка 47 · function

```
FOnlineLeaderboardsGooglePlay::ReadLeaderboards::__anon4800cd690102(const FUniqueNetIdRef& PlayerId)
```

Лямбда AST · строки 47–47

```
47 Захват лямбды — [this]
47 Возвращает IsLocalPlayer(*PlayerId)
```

<a id="sym-536870"></a>

## FOnlineLeaderboardsGooglePlay::ReadLeaderboardsForFriends

Plugins/Online/Android/OnlineSubsystemGooglePlay/Source/Private/OnlineLeaderboardInterfaceGooglePlay.cpp, строка 64 · function

```
bool FOnlineLeaderboardsGooglePlay::ReadLeaderboardsForFriends(int32 LocalUserNum,FOnlineLeaderboardReadRef & ReadObject)
```

AST · строки 64–69

```
66 Вызывает UE_LOG_ONLINE_LEADERBOARD(Warning, TEXT("ReadLeaderboardsForFriends is not supported on Google Play."))
67 Вызывает TriggerOnLeaderboardReadCompleteDelegates(false)
68 Возвращает false
```

<a id="sym-536871"></a>

## FOnlineLeaderboardsGooglePlay::FreeStats

Plugins/Online/Android/OnlineSubsystemGooglePlay/Source/Private/OnlineLeaderboardInterfaceGooglePlay.cpp, строка 71 · function

```
void FOnlineLeaderboardsGooglePlay::FreeStats(FOnlineLeaderboardRead & ReadObject)
```

AST · строки 71–74

```
72 Пустое тело функции.
```

<a id="sym-536872"></a>

## FOnlineLeaderboardsGooglePlay::WriteLeaderboards

Plugins/Online/Android/OnlineSubsystemGooglePlay/Source/Private/OnlineLeaderboardInterfaceGooglePlay.cpp, строка 76 · function

```
bool FOnlineLeaderboardsGooglePlay::WriteLeaderboards(const FName & SessionName,const FUniqueNetId & Player,FOnlineLeaderboardWrite & WriteObject)
```

AST · строки 76–133

```
78 Если (!IsLocalPlayer(Player))
80   Вызывает UE_LOG_ONLINE_LEADERBOARD(Warning, TEXT("WriteLeaderboards failed because was called using non local player or local player is not logged in"))
81   Возвращает false
84 Объявляет — bool bWroteAnyLeaderboard = false;
85 Объявляет — auto Settings = GetDefault<UAndroidRuntimeSettings>();
87 Цикл — for(int32 LeaderboardIdx = 0; LeaderboardIdx < WriteObject.LeaderboardNames.Num(); ++LeaderboardIdx)
89   Объявляет — FString LeaderboardName = WriteObject.LeaderboardNames[LeaderboardIdx];
90   Вызывает UE_LOG_ONLINE_LEADERBOARD(Display, TEXT("Going through stats for leaderboard :  %s "), *LeaderboardName)
92   Перебор — for(auto &[Key, Stat]: WriteObject.Properties)
94     Объявляет — TOptional<FString> GooglePlayLeaderboardId = LeaderboardsGooglePlayDetail::GetGooglePlayLeaderboardId(Settings, LeaderboardName);
95     Если (!GooglePlayLeaderboardId)
97       Переходит к следующей итерации — continue;
100     Объявляет — int64 Score = 0;
102     Выбор ветви — switch(Stat.GetType())
104       Ветка EOnlineKeyValuePairDataType::Int64
106         Вызывает Stat.GetValue(Score)
107         Выходит из ближайшего цикла или switch — break;
109       Ветка EOnlineKeyValuePairDataType::Int32
112         Объявляет — int32 Score32 = 0;
113         Вызывает Stat.GetValue(Score32)
114         Записывает в Score значение Score32
115         Выходит из ближайшего цикла или switch — break;
117       Ветка default
119         Вызывает UE_LOG_ONLINE_LEADERBOARD(Warning, TEXT("Unsupported stat type %s"), EOnlineKeyValuePairDataType::ToString(Stat.GetType()))
120         Переходит к следующей итерации — continue;
123     Вызывает UE_LOG_ONLINE_LEADERBOARD(Display, TEXT("FOnlineLeaderboardsGooglePlay::WriteLeaderboards() %s value Score: %s"), EOnlineKeyValuePairDataType::ToString(Stat.GetType()), *Stat.ToString())
124     Объявляет — FGooglePlayLeaderboardScore& UnreportedScore = UnreportedScores.Emplace_GetRef();
125     Записывает в UnreportedScore.GooglePlayLeaderboardId значение MoveTemp(*GooglePlayLeaderboardId)
126     Записывает в UnreportedScore.Score значение Score
127     Записывает в bWroteAnyLeaderboard значение true
132 Возвращает bWroteAnyLeaderboard
```

<a id="sym-536873"></a>

## FOnlineLeaderboardsGooglePlay::FlushLeaderboards

Plugins/Online/Android/OnlineSubsystemGooglePlay/Source/Private/OnlineLeaderboardInterfaceGooglePlay.cpp, строка 135 · function

```
bool FOnlineLeaderboardsGooglePlay::FlushLeaderboards(const FName & SessionName)
```

AST · строки 135–140

```
137 Вызывает Subsystem->QueueAsyncTask(new FOnlineAsyncTaskGooglePlayFlushLeaderboards( Subsystem, SessionName, MoveTemp(UnreportedScores)))
138 Вызывает UnreportedScores.Empty()
139 Возвращает true
```

<a id="sym-536874"></a>

## FOnlineLeaderboardsGooglePlay::ReadLeaderboardsAroundRank

Plugins/Online/Android/OnlineSubsystemGooglePlay/Source/Private/OnlineLeaderboardInterfaceGooglePlay.cpp, строка 142 · function

```
bool FOnlineLeaderboardsGooglePlay::ReadLeaderboardsAroundRank(int32 Rank,uint32 Range,FOnlineLeaderboardReadRef & ReadObject)
```

AST · строки 142–146

```
144 Вызывает UE_LOG_ONLINE_LEADERBOARD(Warning, TEXT("FOnlineLeaderboardsGooglePlay::ReadLeaderboardsAroundRank is currently not supported."))
145 Возвращает false
```

<a id="sym-536875"></a>

## FOnlineLeaderboardsGooglePlay::ReadLeaderboardsAroundUser

Plugins/Online/Android/OnlineSubsystemGooglePlay/Source/Private/OnlineLeaderboardInterfaceGooglePlay.cpp, строка 147 · function

```
bool FOnlineLeaderboardsGooglePlay::ReadLeaderboardsAroundUser(FUniqueNetIdRef Player,uint32 Range,FOnlineLeaderboardReadRef & ReadObject)
```

AST · строки 147–151

```
149 Вызывает UE_LOG_ONLINE_LEADERBOARD(Warning, TEXT("FOnlineLeaderboardsGooglePlay::ReadLeaderboardsAroundUser is currently not supported."))
150 Возвращает false
```

<a id="sym-536876"></a>

## FOnlineLeaderboardsGooglePlay::WriteOnlinePlayerRatings

Plugins/Online/Android/OnlineSubsystemGooglePlay/Source/Private/OnlineLeaderboardInterfaceGooglePlay.cpp, строка 153 · function

```
bool FOnlineLeaderboardsGooglePlay::WriteOnlinePlayerRatings(const FName & SessionName,int32 LeaderboardId,const TArray<FOnlinePlayerScore> & PlayerScores)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 153–157

```
156 Возвращает false
```

<a id="sym-536877"></a>

## FOnlineLeaderboardsGooglePlay::FOnlineLeaderboardsGooglePlay

Plugins/Online/Android/OnlineSubsystemGooglePlay/Source/Private/OnlineLeaderboardInterfaceGooglePlay.h, строка 16 · prototype

```
FOnlineLeaderboardsGooglePlay::FOnlineLeaderboardsGooglePlay(class FOnlineSubsystemGooglePlay * InSubsystem)
```

[Разбор связанной реализации](symbols-0537.md#sym-536866)

<a id="sym-536878"></a>

## FOnlineLeaderboardsGooglePlay::ReadLeaderboards

Plugins/Online/Android/OnlineSubsystemGooglePlay/Source/Private/OnlineLeaderboardInterfaceGooglePlay.h, строка 18 · prototype

```
bool FOnlineLeaderboardsGooglePlay::ReadLeaderboards(const TArray<FUniqueNetIdRef> & Players,FOnlineLeaderboardReadRef & ReadObject)
```

[Разбор связанной реализации](symbols-0537.md#sym-536868)

<a id="sym-536879"></a>

## FOnlineLeaderboardsGooglePlay::ReadLeaderboardsForFriends

Plugins/Online/Android/OnlineSubsystemGooglePlay/Source/Private/OnlineLeaderboardInterfaceGooglePlay.h, строка 19 · prototype

```
bool FOnlineLeaderboardsGooglePlay::ReadLeaderboardsForFriends(int32 LocalUserNum,FOnlineLeaderboardReadRef & ReadObject)
```

[Разбор связанной реализации](symbols-0537.md#sym-536870)

<a id="sym-536880"></a>

## FOnlineLeaderboardsGooglePlay::ReadLeaderboardsAroundRank

Plugins/Online/Android/OnlineSubsystemGooglePlay/Source/Private/OnlineLeaderboardInterfaceGooglePlay.h, строка 20 · prototype

```
bool FOnlineLeaderboardsGooglePlay::ReadLeaderboardsAroundRank(int32 Rank,uint32 Range,FOnlineLeaderboardReadRef & ReadObject)
```

[Разбор связанной реализации](symbols-0537.md#sym-536874)

<a id="sym-536881"></a>

## FOnlineLeaderboardsGooglePlay::ReadLeaderboardsAroundUser

Plugins/Online/Android/OnlineSubsystemGooglePlay/Source/Private/OnlineLeaderboardInterfaceGooglePlay.h, строка 21 · prototype

```
bool FOnlineLeaderboardsGooglePlay::ReadLeaderboardsAroundUser(FUniqueNetIdRef Player,uint32 Range,FOnlineLeaderboardReadRef & ReadObject)
```

[Разбор связанной реализации](symbols-0537.md#sym-536875)

<a id="sym-536882"></a>

## FOnlineLeaderboardsGooglePlay::FreeStats

Plugins/Online/Android/OnlineSubsystemGooglePlay/Source/Private/OnlineLeaderboardInterfaceGooglePlay.h, строка 22 · prototype

```
void FOnlineLeaderboardsGooglePlay::FreeStats(FOnlineLeaderboardRead & ReadObject)
```

[Разбор связанной реализации](symbols-0537.md#sym-536871)

<a id="sym-536883"></a>

## FOnlineLeaderboardsGooglePlay::WriteLeaderboards

Plugins/Online/Android/OnlineSubsystemGooglePlay/Source/Private/OnlineLeaderboardInterfaceGooglePlay.h, строка 23 · prototype

```
bool FOnlineLeaderboardsGooglePlay::WriteLeaderboards(const FName & SessionName,const FUniqueNetId & Player,FOnlineLeaderboardWrite & WriteObject)
```

[Разбор связанной реализации](symbols-0537.md#sym-536872)

<a id="sym-536884"></a>

## FOnlineLeaderboardsGooglePlay::FlushLeaderboards

Plugins/Online/Android/OnlineSubsystemGooglePlay/Source/Private/OnlineLeaderboardInterfaceGooglePlay.h, строка 24 · prototype

```
bool FOnlineLeaderboardsGooglePlay::FlushLeaderboards(const FName & SessionName)
```

[Разбор связанной реализации](symbols-0537.md#sym-536873)

<a id="sym-536885"></a>

## FOnlineLeaderboardsGooglePlay::WriteOnlinePlayerRatings

Plugins/Online/Android/OnlineSubsystemGooglePlay/Source/Private/OnlineLeaderboardInterfaceGooglePlay.h, строка 25 · prototype

```
bool FOnlineLeaderboardsGooglePlay::WriteOnlinePlayerRatings(const FName & SessionName,int32 LeaderboardId,const TArray<FOnlinePlayerScore> & PlayerScores)
```

[Разбор связанной реализации](symbols-0537.md#sym-536876)

<a id="sym-536886"></a>

## FOnlineLeaderboardsGooglePlay::GetLeaderboardID

Plugins/Online/Android/OnlineSubsystemGooglePlay/Source/Private/OnlineLeaderboardInterfaceGooglePlay.h, строка 31 · prototype

```
FString FOnlineLeaderboardsGooglePlay::GetLeaderboardID(const FString & LeaderboardName)
```

Реализация для этой записи пока не установлена.

<a id="sym-536887"></a>

## FOnlineLeaderboardsGooglePlay::IsLocalPlayer

Plugins/Online/Android/OnlineSubsystemGooglePlay/Source/Private/OnlineLeaderboardInterfaceGooglePlay.h, строка 37 · prototype

```
bool FOnlineLeaderboardsGooglePlay::IsLocalPlayer(const FUniqueNetId & PlayerId) const
```

[Разбор связанной реализации](symbols-0537.md#sym-536867)

Комментарий исходника

```
Asks the identity interface it this PlayerId refers to the local player. We can only get information about the local player from GooglePlay
```

<a id="sym-536888"></a>

## FGoogleTransactionData::FGoogleTransactionData

Plugins/Online/Android/OnlineSubsystemGooglePlay/Source/Private/OnlinePurchaseGooglePlay.cpp, строка 12 · function

```
FGoogleTransactionData::FGoogleTransactionData(const TArray<FString> & InOfferIds,const FString & InPurchaseToken,const FString & InReceiptData,const FString & InSignature,EGooglePlayPurchaseState InPurchaseState)
```

AST · строки 12–30

```
13 Инициализирует — : OfferIds(InOfferIds) , PurchaseToken(InPurchaseToken) , CombinedTransactionData(InOfferIds, InReceiptData, InSignature) , PurchaseState(InPurchaseState)
18 Если (PurchaseToken.IsEmpty())
20   Записывает в ErrorStr значение TEXT("Receipt does not contain purchase token")
22 Иначе
22   Если (CombinedTransactionData.ReceiptData.IsEmpty())
24     Записывает в ErrorStr значение TEXT("Receipt does not contain receipt data")
26   Иначе
26     Если (CombinedTransactionData.Signature.IsEmpty())
28       Записывает в ErrorStr значение TEXT("Receipt does not contain signature data")
```

<a id="sym-536889"></a>

## FGoogleTransactionData::ToDebugString

Plugins/Online/Android/OnlineSubsystemGooglePlay/Source/Private/OnlinePurchaseGooglePlay.cpp, строка 32 · function

```
FString FGoogleTransactionData::ToDebugString() const
```

AST · строки 32–40

```
34 Возвращает FString::Printf(TEXT("OfferIds: %s PurchaseState: %s TransactionId: %s ReceiptData: %s%s"), *FString::Join(OfferIds, TEXT(",")), LexToString(PurchaseState), *PurchaseToken, *CombinedTransactionData.ToJson(), ErrorStr.IsEmpty() ? TEXT("") : *FString::Printf(TEXT(" Error: %s"), *ErrorStr))
```

<a id="sym-536890"></a>

## FGoogleTransactionData::IsMatchingRequest

Plugins/Online/Android/OnlineSubsystemGooglePlay/Source/Private/OnlinePurchaseGooglePlay.cpp, строка 42 · function

```
bool FGoogleTransactionData::IsMatchingRequest(const FPurchaseCheckoutRequest & Request) const
```

AST · строки 42–56

```
44 Возвращает Algo::AllOf(GetOfferIds(), [&Request](const FString& OfferId) { return Request.PurchaseOffers.ContainsByPredicate([&OfferId](const FPurchaseCheckoutRequest::FPurchaseOfferEntry& Entry) { FStringView CheckedOutProductId(Entry.OfferId); int32 ColonPos = INDEX_NONE; if (CheckedOutProductId.FindChar(TEXT(':'), ColonPos)) { CheckedOutProductId = CheckedOutProductId.Left(ColonPos); } return (OfferId == CheckedOutProductId); }); })
```

<a id="sym-536891"></a>

## FGoogleTransactionData::IsMatchingRequest::__anond04986fe0102

Plugins/Online/Android/OnlineSubsystemGooglePlay/Source/Private/OnlinePurchaseGooglePlay.cpp, строка 44 · function

```
FGoogleTransactionData::IsMatchingRequest::__anond04986fe0102(const FString& OfferId)
```

Лямбда AST · строки 44–55

```
44 Захват лямбды — [&Request]
45 Возвращает Request.PurchaseOffers.ContainsByPredicate([&OfferId](const FPurchaseCheckoutRequest::FPurchaseOfferEntry& Entry) { FStringView CheckedOutProductId(Entry.OfferId); int32 ColonPos = INDEX_NONE; if (CheckedOutProductId.FindChar(TEXT(':'), ColonPos)) { CheckedOutProductId = CheckedOutProductId.Left(ColonPos); } return (OfferId == CheckedOutProductId); })
```

<a id="sym-536892"></a>

## FGoogleTransactionData::IsMatchingRequest::__anond04986fe0102::__anond04986fe0202

Plugins/Online/Android/OnlineSubsystemGooglePlay/Source/Private/OnlinePurchaseGooglePlay.cpp, строка 46 · function

```
FGoogleTransactionData::IsMatchingRequest::__anond04986fe0102::__anond04986fe0202(const FPurchaseCheckoutRequest::FPurchaseOfferEntry& Entry)
```

Лямбда AST · строки 46–54

```
45 Захват лямбды — [&OfferId]
47 Объявляет — FStringView CheckedOutProductId(Entry.OfferId);
48 Объявляет — int32 ColonPos = INDEX_NONE;
49 Если (CheckedOutProductId.FindChar(TEXT(':'), ColonPos))
51   Записывает в CheckedOutProductId значение CheckedOutProductId.Left(ColonPos)
53 Возвращает (OfferId == CheckedOutProductId)
```

<a id="sym-536893"></a>

## FGoogleTransactionData::FJsonReceiptData::FJsonReceiptData

Plugins/Online/Android/OnlineSubsystemGooglePlay/Source/Private/OnlinePurchaseGooglePlay.cpp, строка 58 · function

```
FGoogleTransactionData::FJsonReceiptData::FJsonReceiptData(const TArray<FString> & InOfferIds,const FString & InReceiptData,const FString & InSignature)
```

Границы Ctags · строки 58–66

```
62 Если (!InOfferIds.IsEmpty() && FOnlinePurchaseGooglePlay::IsSubscriptionProductId(InOfferIds[0]))
64   Записывает в IsSubscription значение true
```

<a id="sym-536894"></a>

## FOnlinePurchaseGooglePlay::FOnlinePurchaseInProgressTransaction::FOnlinePurchaseInProgressTransaction

Plugins/Online/Android/OnlineSubsystemGooglePlay/Source/Private/OnlinePurchaseGooglePlay.cpp, строка 74 · prototype

```
FOnlinePurchaseGooglePlay::FOnlinePurchaseInProgressTransaction::FOnlinePurchaseInProgressTransaction(const FPurchaseCheckoutRequest & InCheckoutRequest,const FUniqueNetId & InUserId,const EPurchaseTransactionState InPendingTransactionState,const FOnPurchaseCheckoutComplete & InCheckoutCompleteDelegate)
```

[Разбор связанной реализации](symbols-0537.md#sym-536899)

<a id="sym-536895"></a>

## FOnlinePurchaseGooglePlay::FOnlinePurchaseInProgressTransaction::GenerateReceipt

Plugins/Online/Android/OnlineSubsystemGooglePlay/Source/Private/OnlinePurchaseGooglePlay.cpp, строка 84 · prototype

```
TSharedRef<FPurchaseReceipt> FOnlinePurchaseGooglePlay::FOnlinePurchaseInProgressTransaction::GenerateReceipt()
```

[Разбор связанной реализации](symbols-0537.md#sym-536900)

Комментарий исходника

```
Generate a final receipt for all purchases made in this single transaction
```

<a id="sym-536896"></a>

## FOnlinePurchaseGooglePlay::FOnlinePurchaseInProgressTransaction::GenerateReceipt

Plugins/Online/Android/OnlineSubsystemGooglePlay/Source/Private/OnlinePurchaseGooglePlay.cpp, строка 87 · prototype

```
TSharedRef<FPurchaseReceipt> FOnlinePurchaseGooglePlay::FOnlinePurchaseInProgressTransaction::GenerateReceipt(const FGoogleTransactionData & Transaction)
```

[Разбор связанной реализации](symbols-0537.md#sym-536902)

Комментарий исходника

```
Generate one off receipts for transactions initiated outside the current run of the application
```

<a id="sym-536897"></a>

## FOnlinePurchaseGooglePlay::FOnlinePurchaseInProgressTransaction::AddCompletedOffer

Plugins/Online/Android/OnlineSubsystemGooglePlay/Source/Private/OnlinePurchaseGooglePlay.cpp, строка 90 · prototype

```
bool FOnlinePurchaseGooglePlay::FOnlinePurchaseInProgressTransaction::AddCompletedOffer(EPurchaseTransactionState Result,const FGoogleTransactionData & Transaction)
```

[Разбор связанной реализации](symbols-0537.md#sym-536903)

Комментарий исходника

```
Add the single completed transaction to this transaction
```

<a id="sym-536898"></a>

## FOnlinePurchaseGooglePlay::FOnlinePurchaseInProgressTransaction::FillReceiptContent

Plugins/Online/Android/OnlineSubsystemGooglePlay/Source/Private/OnlinePurchaseGooglePlay.cpp, строка 92 · prototype

```
void FOnlinePurchaseGooglePlay::FOnlinePurchaseInProgressTransaction::FillReceiptContent(FPurchaseReceipt & Receipt,const FGoogleTransactionData & Transaction)
```

[Разбор связанной реализации](symbols-0537.md#sym-536901)

<a id="sym-536899"></a>

## FOnlinePurchaseGooglePlay::FOnlinePurchaseInProgressTransaction::FOnlinePurchaseInProgressTransaction

Plugins/Online/Android/OnlineSubsystemGooglePlay/Source/Private/OnlinePurchaseGooglePlay.cpp, строка 107 · function

```
FOnlinePurchaseGooglePlay::FOnlinePurchaseInProgressTransaction::FOnlinePurchaseInProgressTransaction(const FPurchaseCheckoutRequest & InCheckoutRequest,const FUniqueNetId & InUserId,const EPurchaseTransactionState InPendingTransactionState,const FOnPurchaseCheckoutComplete & InCheckoutCompleteDelegate)
```

Выполняет присваивание PurchaseInfo.TransactionState из InPendingTransactionState. Для класса действие присваивания определяется выбранным оператором =.

Границы Ctags · строки 107–118

```
117 Записывает в PurchaseInfo.TransactionState значение InPendingTransactionState
```

<a id="sym-536900"></a>

## FOnlinePurchaseGooglePlay::FOnlinePurchaseInProgressTransaction::GenerateReceipt

Plugins/Online/Android/OnlineSubsystemGooglePlay/Source/Private/OnlinePurchaseGooglePlay.cpp, строка 120 · function

```
TSharedRef<FPurchaseReceipt> FOnlinePurchaseGooglePlay::FOnlinePurchaseInProgressTransaction::GenerateReceipt()
```

Границы Ctags · строки 120–142

```
122 Объявляет — TSharedRef<FPurchaseReceipt> Receipt = MakeShared<FPurchaseReceipt>();
124 Записывает в Receipt->TransactionState значение PurchaseInfo.TransactionState
125 Записывает в Receipt->TransactionId значение PurchaseInfo.TransactionId
127 Если (PurchaseInfo.TransactionState == EPurchaseTransactionState::Purchased || PurchaseInfo.TransactionState == EPurchaseTransactionState::Deferred)
130   Записывает в Receipt->ReceiptOffers значение PurchaseInfo.ReceiptOffers
132 Иначе
135   Перебор — for(const auto& RequestedOffer : CheckoutRequest.PurchaseOffers)
137     Вызывает Receipt->AddReceiptOffer(RequestedOffer.OfferNamespace, RequestedOffer.OfferId, RequestedOffer.Quantity)
141 Возвращает Receipt
```

<a id="sym-536901"></a>

## FOnlinePurchaseGooglePlay::FOnlinePurchaseInProgressTransaction::FillReceiptContent

Plugins/Online/Android/OnlineSubsystemGooglePlay/Source/Private/OnlinePurchaseGooglePlay.cpp, строка 144 · function

```
void FOnlinePurchaseGooglePlay::FOnlinePurchaseInProgressTransaction::FillReceiptContent(FPurchaseReceipt & Receipt,const FGoogleTransactionData & Transaction)
```

Границы Ctags · строки 144–161

```
147 Объявляет — const bool ShouldAddValidationInfo = (Transaction.GetPurchaseState() == EGooglePlayPurchaseState::Purchased);
148 Перебор — for(const FString& OfferId: Transaction.GetOfferIds())
150   Объявляет — FPurchaseReceipt::FReceiptOfferEntry ReceiptEntry(TEXT(""), OfferId, 1);
151   Объявляет — FPurchaseReceipt::FLineItemInfo& LineItem = ReceiptEntry.LineItems.Emplace_GetRef();
153   Записывает в LineItem.ItemName значение OfferId
154   Записывает в LineItem.UniqueId значение Transaction.GetTransactionIdentifier()
155   Если (ShouldAddValidationInfo)
157     Записывает в LineItem.ValidationInfo значение Transaction.GetCombinedReceiptData()
159   Вызывает Receipt.AddReceiptOffer(MoveTemp(ReceiptEntry))
```

<a id="sym-536902"></a>

## FOnlinePurchaseGooglePlay::FOnlinePurchaseInProgressTransaction::GenerateReceipt

Plugins/Online/Android/OnlineSubsystemGooglePlay/Source/Private/OnlinePurchaseGooglePlay.cpp, строка 163 · function

```
TSharedRef<FPurchaseReceipt> FOnlinePurchaseGooglePlay::FOnlinePurchaseInProgressTransaction::GenerateReceipt(const FGoogleTransactionData & Transaction)
```

Границы Ctags · строки 163–176

```
165 Объявляет — TSharedRef<FPurchaseReceipt> Receipt = MakeShared<FPurchaseReceipt>();
167 Записывает в Receipt->TransactionState значение Transaction.GetErrorStr().IsEmpty() ? EPurchaseTransactionState::Purchased : EPurchaseTransactionState::Failed
168 Записывает в Receipt->TransactionId значение Transaction.GetTransactionIdentifier()
170 Если (Receipt->TransactionState == EPurchaseTransactionState::Purchased)
172   Вызывает FillReceiptContent(*Receipt, Transaction)
175 Возвращает Receipt
```

<a id="sym-536903"></a>

## FOnlinePurchaseGooglePlay::FOnlinePurchaseInProgressTransaction::AddCompletedOffer

Plugins/Online/Android/OnlineSubsystemGooglePlay/Source/Private/OnlinePurchaseGooglePlay.cpp, строка 178 · function

```
bool FOnlinePurchaseGooglePlay::FOnlinePurchaseInProgressTransaction::AddCompletedOffer(EPurchaseTransactionState Result,const FGoogleTransactionData & Transaction)
```

Границы Ctags · строки 178–189

```
180 Объявляет — bool bIsFromThisRequest = Transaction.IsMatchingRequest(CheckoutRequest);
182 Если (!bIsFromThisRequest)
184   Возвращает false
187 Вызывает FillReceiptContent(PurchaseInfo, Transaction)
188 Возвращает true
```

<a id="sym-536904"></a>

## FOnlinePurchaseGooglePlay::FOnlinePurchaseGooglePlay

Plugins/Online/Android/OnlineSubsystemGooglePlay/Source/Private/OnlinePurchaseGooglePlay.cpp, строка 191 · function

```
FOnlinePurchaseGooglePlay::FOnlinePurchaseGooglePlay(FOnlineSubsystemGooglePlay * InSubsystem)
```

AST · строки 191–195

```
192 Инициализирует — : Subsystem(InSubsystem)
194 Вызывает UE_LOG_ONLINE_PURCHASE(Verbose, TEXT( "FOnlinePurchaseGooglePlay::FOnlinePurchaseGooglePlay" ))
```

<a id="sym-536905"></a>

## FOnlinePurchaseGooglePlay::~FOnlinePurchaseGooglePlay

Plugins/Online/Android/OnlineSubsystemGooglePlay/Source/Private/OnlinePurchaseGooglePlay.cpp, строка 197 · function

```
FOnlinePurchaseGooglePlay::~FOnlinePurchaseGooglePlay()
```

AST · строки 197–199

```
198 Пустое тело функции.
```

<a id="sym-536906"></a>

## FOnlinePurchaseGooglePlay::Init

Plugins/Online/Android/OnlineSubsystemGooglePlay/Source/Private/OnlinePurchaseGooglePlay.cpp, строка 201 · function

```
void FOnlinePurchaseGooglePlay::Init()
```

AST · строки 201–218

```
203 Вызывает UE_LOG_ONLINE_PURCHASE(Verbose, TEXT("FOnlinePurchaseGooglePlay::Init"))
205 Объявляет — FString GooglePlayLicenseKey;
206 Если (!GConfig->GetString(TEXT("/Script/AndroidRuntimeSettings.AndroidRuntimeSettings"), TEXT("GooglePlayLicenseKey"), GooglePlayLicenseKey, GEngineIni) || GooglePlayLicenseKey.IsEmpty())
208   Вызывает UE_LOG_ONLINE_STOREV2(Warning, TEXT("Missing GooglePlayLicenseKey key in /Script/AndroidRuntimeSettings.AndroidRuntimeSettings of DefaultEngine.ini"))
211 Вызывает GConfig->GetBool(TEXT("OnlineSubsystemGooglePlay.Store"), TEXT("bDisableLocalAcknowledgeAndConsume"), bDisableLocalAcknowledgeAndConsume, GEngineIni)
213 Объявляет — bool EnableAlternativeBillingOnly = false;
214 Вызывает GConfig->GetBool(TEXT("OnlineSubsystemGooglePlay.Store"), TEXT("EnableAlternativeBillingOnly"), EnableAlternativeBillingOnly, GEngineIni)
216 Объявляет — extern void AndroidThunkCpp_Iap_SetupIapService(const FString&, bool);
217 Вызывает AndroidThunkCpp_Iap_SetupIapService(GooglePlayLicenseKey, EnableAlternativeBillingOnly)
```

<a id="sym-536907"></a>

## FOnlinePurchaseGooglePlay::IsSubscriptionProductId

Plugins/Online/Android/OnlineSubsystemGooglePlay/Source/Private/OnlinePurchaseGooglePlay.cpp, строка 220 · function

```
bool FOnlinePurchaseGooglePlay::IsSubscriptionProductId(const FString & ProductId)
```

AST · строки 220–223

```
222 Возвращает ProductId.StartsWith(TEXT("s-"))
```

<a id="sym-536908"></a>

## FOnlinePurchaseGooglePlay::IsAllowedToPurchase

Plugins/Online/Android/OnlineSubsystemGooglePlay/Source/Private/OnlinePurchaseGooglePlay.cpp, строка 225 · function

```
bool FOnlinePurchaseGooglePlay::IsAllowedToPurchase(const FUniqueNetId & UserId)
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 225–228

```
227 Возвращает true
```

<a id="sym-536909"></a>

## FOnlinePurchaseGooglePlay::IsAllowedToPurchase

Plugins/Online/Android/OnlineSubsystemGooglePlay/Source/Private/OnlinePurchaseGooglePlay.cpp, строка 230 · function

```
bool FOnlinePurchaseGooglePlay::IsAllowedToPurchase(const FUniqueNetId & UserId,FOnlineError & Error)
```

AST · строки 230–234

```
232 Записывает в Error значение FOnlineError(EOnlineErrorResult::Success)
233 Возвращает true
```

<a id="sym-536910"></a>

## FOnlinePurchaseGooglePlay::IsBillingClientConnected

Plugins/Online/Android/OnlineSubsystemGooglePlay/Source/Private/OnlinePurchaseGooglePlay.cpp, строка 236 · function

```
bool FOnlinePurchaseGooglePlay::IsBillingClientConnected()
```

AST · строки 236–242

```
238 Объявляет — extern bool AndroidThunkCpp_Iap_IsAllowedToMakePurchases();
239 Объявляет — bool bIsBillingClientConnected = AndroidThunkCpp_Iap_IsAllowedToMakePurchases();
240 Вызывает UE_LOG_ONLINE_PURCHASE(Verbose, TEXT("FOnlinePurchaseGooglePlay::IsBillingClientConnected: %d"), bIsBillingClientConnected)
241 Возвращает bIsBillingClientConnected
```

<a id="sym-536911"></a>

## FOnlinePurchaseGooglePlay::Checkout

Plugins/Online/Android/OnlineSubsystemGooglePlay/Source/Private/OnlinePurchaseGooglePlay.cpp, строка 244 · function

```
void FOnlinePurchaseGooglePlay::Checkout(const FUniqueNetId & UserId,const FPurchaseCheckoutRequest & CheckoutRequest,const FOnPurchaseCheckoutComplete & Delegate)
```

AST · строки 244–309

```
246 Объявляет — bool bStarted = false;
247 Объявляет — FText ErrorMessage;
249 Если (InProgressTransaction != nullptr)
251   Вызывает UE_LOG_ONLINE_PURCHASE(Warning, TEXT("Previous purchase finished without notification"))
252   Вызывает InProgressTransaction.Reset()
255 Объявляет — TSharedPtr<FOnlinePurchaseInProgressTransaction> RequestedTransaction = MakeShared<FOnlinePurchaseInProgressTransaction>(CheckoutRequest, UserId, EPurchaseTransactionState::NotStarted, Delegate);
257 Если (IsBillingClientConnected())
259   Объявляет — int32 NumOffers = CheckoutRequest.PurchaseOffers.Num();
260   Если (NumOffers > 0)
262     Объявляет — extern bool AndroidThunkCpp_Iap_BeginPurchase(const TArray<FStringView>&, const FString&);
263     Объявляет — FString AccountId;
264     Если (CheckoutRequest.AccountId.IsSet())
266       Записывает в AccountId значение CheckoutRequest.AccountId.GetValue()
268     Объявляет — TArray<FStringView> ProductIds;
269     Вызывает Algo::Transform(CheckoutRequest.PurchaseOffers, ProductIds, [](const FPurchaseCheckoutRequest::FPurchaseOfferEntry& Offer) { return FStringView(Offer.OfferId);})
270     Записывает в bStarted значение AndroidThunkCpp_Iap_BeginPurchase(ProductIds, AccountId)
271     Если (bStarted)
273       Вызывает UE_LOG_ONLINE_PURCHASE(Display, TEXT("Created a transaction."))
274       Записывает в RequestedTransaction->PurchaseInfo.TransactionState значение EPurchaseTransactionState::Processing
276     Иначе
278       Вызывает UE_LOG_ONLINE_PURCHASE(Display, TEXT("Failed to create a transaction."))
279       Записывает в ErrorMessage значение NSLOCTEXT("GooglePlayPurchase", "ErrorFailedToBeginPurchase", "Failed to checkout, failed to begin the purchase.")
280       Записывает в RequestedTransaction->PurchaseInfo.TransactionState значение EPurchaseTransactionState::Failed
283   Иначе
285     Записывает в ErrorMessage значение NSLOCTEXT("GooglePlayPurchase", "ErrorNoOffersSpecified", "Failed to checkout, no offers given.")
286     Записывает в RequestedTransaction->PurchaseInfo.TransactionState значение EPurchaseTransactionState::Failed
289 Иначе
291   Записывает в ErrorMessage значение NSLOCTEXT("GooglePlayPurchase", "ErrorBillingClientNotConnected", "Failed to checkout, the billing client is not connected.")
292   Записывает в RequestedTransaction->PurchaseInfo.TransactionState значение EPurchaseTransactionState::Failed
295 Если (bStarted)
297   Записывает в InProgressTransaction значение MoveTemp(RequestedTransaction)
299 Иначе
301   Объявляет — TSharedRef<FPurchaseReceipt> FailReceipt = RequestedTransaction->GenerateReceipt();
303   Вызывает Subsystem->ExecuteNextTick([ErrorMessage, FailReceipt, Delegate]() { FOnlineError Error(ErrorMessage); Delegate.ExecuteIfBound(Error, FailReceipt); })
```

<a id="sym-536912"></a>

## FOnlinePurchaseGooglePlay::Checkout::__anond04986fe0302

Plugins/Online/Android/OnlineSubsystemGooglePlay/Source/Private/OnlinePurchaseGooglePlay.cpp, строка 269 · function

```
FOnlinePurchaseGooglePlay::Checkout::__anond04986fe0302(const FPurchaseCheckoutRequest::FPurchaseOfferEntry& Offer)
```

Лямбда AST · строки 269–269

```
269 Захват лямбды — []
269 Возвращает FStringView(Offer.OfferId)
```

<a id="sym-536913"></a>

## FOnlinePurchaseGooglePlay::Checkout::__anond04986fe0402

Plugins/Online/Android/OnlineSubsystemGooglePlay/Source/Private/OnlinePurchaseGooglePlay.cpp, строка 304 · function

```
FOnlinePurchaseGooglePlay::Checkout::__anond04986fe0402()
```

Лямбда AST · строки 304–307

```
303 Захват лямбды — [ErrorMessage, FailReceipt, Delegate]
305 Объявляет — FOnlineError Error(ErrorMessage);
306 Вызывает Delegate.ExecuteIfBound(Error, FailReceipt)
```

<a id="sym-536914"></a>

## FOnlinePurchaseGooglePlay::Checkout

Plugins/Online/Android/OnlineSubsystemGooglePlay/Source/Private/OnlinePurchaseGooglePlay.cpp, строка 311 · function

```
void FOnlinePurchaseGooglePlay::Checkout(const FUniqueNetId & UserId,const FPurchaseCheckoutRequest & CheckoutRequest,const FOnPurchaseReceiptlessCheckoutComplete & Delegate)
```

AST · строки 311–316

```
314 Вызывает UE_LOG_ONLINE(Error, TEXT("FOnlinePurchaseGooglePlay::Checkout (receiptless) is not currently supported"))
315 Вызывает Delegate.ExecuteIfBound(FOnlineError(EOnlineErrorResult::NotImplemented))
```

<a id="sym-536915"></a>

## FOnlinePurchaseGooglePlay::FinalizePurchase

Plugins/Online/Android/OnlineSubsystemGooglePlay/Source/Private/OnlinePurchaseGooglePlay.cpp, строка 318 · function

```
void FOnlinePurchaseGooglePlay::FinalizePurchase(const FUniqueNetId & UserId,const FString & ReceiptId)
```

AST · строки 318–343

```
320 Если (!bDisableLocalAcknowledgeAndConsume)
323   Объявляет — TSharedRef<FPurchaseReceipt>* MatchingReceipt = KnownTransactions.FindByPredicate([&ReceiptId](const TSharedRef<FPurchaseReceipt>& Receipt) { return ReceiptId == Receipt->TransactionId; });
327   Если (MatchingReceipt != nullptr)
329     Вызывает FinalizePurchase(UserId, ReceiptId, (*MatchingReceipt)->ReceiptOffers[0].LineItems[0].ValidationInfo)
331   Иначе
334     Объявляет — extern void AndroidThunkCpp_Iap_AcknowledgePurchase(const FString&);
335     Вызывает AndroidThunkCpp_Iap_AcknowledgePurchase(ReceiptId)
337     Вызывает UE_LOG_ONLINE_PURCHASE(Warning, TEXT("FOnlinePurchaseGooglePlay::Receipt not found matching transaction id %s. Will consume product to keep backwards compatibility"), *ReceiptId)
339     Объявляет — extern void AndroidThunkCpp_Iap_ConsumePurchase(const FString&);
340     Вызывает AndroidThunkCpp_Iap_ConsumePurchase(ReceiptId)
```

<a id="sym-536916"></a>

## FOnlinePurchaseGooglePlay::FinalizePurchase::__anond04986fe0502

Plugins/Online/Android/OnlineSubsystemGooglePlay/Source/Private/OnlinePurchaseGooglePlay.cpp, строка 324 · function

```
FOnlinePurchaseGooglePlay::FinalizePurchase::__anond04986fe0502(const TSharedRef<FPurchaseReceipt>& Receipt)
```

Лямбда AST · строки 324–326

```
323 Захват лямбды — [&ReceiptId]
325 Возвращает ReceiptId == Receipt->TransactionId
```

<a id="sym-536917"></a>

## FOnlinePurchaseGooglePlay::FinalizePurchase

Plugins/Online/Android/OnlineSubsystemGooglePlay/Source/Private/OnlinePurchaseGooglePlay.cpp, строка 345 · function

```
void FOnlinePurchaseGooglePlay::FinalizePurchase(const FUniqueNetId & UserId,const FString & ReceiptId,const FString & ReceiptInfo)
```

AST · строки 345–360

```
347 Если (!bDisableLocalAcknowledgeAndConsume)
349   Если (ReceiptInfo.Contains(FGoogleTransactionData::SubscriptionReceiptMarker))
351     Объявляет — extern void AndroidThunkCpp_Iap_AcknowledgePurchase(const FString&);
352     Вызывает AndroidThunkCpp_Iap_AcknowledgePurchase(ReceiptId)
354   Иначе
356     Объявляет — extern void AndroidThunkCpp_Iap_ConsumePurchase(const FString&);
357     Вызывает AndroidThunkCpp_Iap_ConsumePurchase(ReceiptId)
```

<a id="sym-536918"></a>

## FOnlinePurchaseGooglePlay::RedeemCode

Plugins/Online/Android/OnlineSubsystemGooglePlay/Source/Private/OnlinePurchaseGooglePlay.cpp, строка 362 · function

```
void FOnlinePurchaseGooglePlay::RedeemCode(const FUniqueNetId & UserId,const FRedeemCodeRequest & RedeemCodeRequest,const FOnPurchaseRedeemCodeComplete & Delegate)
```

AST · строки 362–367

```
365 Объявляет — FOnlineError Result;
366 Вызывает Delegate.ExecuteIfBound(Result, MakeShared<FPurchaseReceipt>())
```

<a id="sym-536919"></a>

## FOnlinePurchaseGooglePlay::QueryReceipts

Plugins/Online/Android/OnlineSubsystemGooglePlay/Source/Private/OnlinePurchaseGooglePlay.cpp, строка 369 · function

```
void FOnlinePurchaseGooglePlay::QueryReceipts(const FUniqueNetId & UserId,bool,const FOnQueryReceiptsComplete & Delegate)
```

AST · строки 369–401

```
371 Если (!bQueryingReceipts)
376   Записывает в bQueryingReceipts значение true
377   Записывает в QueryReceiptsComplete значение Delegate
379   Объявляет — extern bool AndroidThunkCpp_Iap_QueryExistingPurchases();
380   Если (!AndroidThunkCpp_Iap_QueryExistingPurchases())
382     Вызывает UE_LOG_ONLINE_PURCHASE(Verbose, TEXT("FOnlinePurchaseGooglePlay::QueryReceipts failed to start query"))
384     Вызывает Subsystem->ExecuteNextTick([this]() { FOnlineError Result(false); QueryReceiptsComplete.ExecuteIfBound(Result); QueryReceiptsComplete.Unbind(); bQueryingReceipts = false; })
392 Иначе
394   Вызывает UE_LOG_ONLINE_PURCHASE(Verbose, TEXT("FOnlinePurchaseGooglePlay::QueryReceipts already in progress."))
396   Вызывает Subsystem->ExecuteNextTick([Delegate = Delegate]() mutable { FOnlineError Result(false); Delegate.ExecuteIfBound(Result); })
```

<a id="sym-536920"></a>

## FOnlinePurchaseGooglePlay::QueryReceipts::__anond04986fe0602

Plugins/Online/Android/OnlineSubsystemGooglePlay/Source/Private/OnlinePurchaseGooglePlay.cpp, строка 384 · function

```
FOnlinePurchaseGooglePlay::QueryReceipts::__anond04986fe0602()
```

Лямбда AST · строки 384–389

```
384 Захват лямбды — [this]
385 Объявляет — FOnlineError Result(false);
386 Вызывает QueryReceiptsComplete.ExecuteIfBound(Result)
387 Вызывает QueryReceiptsComplete.Unbind()
388 Записывает в bQueryingReceipts значение false
```

<a id="sym-536921"></a>

## FOnlinePurchaseGooglePlay::QueryReceipts::__anond04986fe0702

Plugins/Online/Android/OnlineSubsystemGooglePlay/Source/Private/OnlinePurchaseGooglePlay.cpp, строка 396 · function

```
FOnlinePurchaseGooglePlay::QueryReceipts::__anond04986fe0702()
```

Лямбда AST · строки 396–399

```
396 Захват лямбды — [Delegate = Delegate]
397 Объявляет — FOnlineError Result(false);
398 Вызывает Delegate.ExecuteIfBound(Result)
```

<a id="sym-536922"></a>

## FOnlinePurchaseGooglePlay::GetReceipts

Plugins/Online/Android/OnlineSubsystemGooglePlay/Source/Private/OnlinePurchaseGooglePlay.cpp, строка 403 · function

```
void FOnlinePurchaseGooglePlay::GetReceipts(const FUniqueNetId & UserId,TArray<FPurchaseReceipt> & OutReceipts) const
```

AST · строки 403–413

```
405 Вызывает OutReceipts.Empty()
407 Перебор — for(const TSharedRef<FPurchaseReceipt>& Transaction: KnownTransactions)
409   Вызывает OutReceipts.Add(*Transaction)
412 Вызывает UE_LOG_ONLINE_PURCHASE(Log, TEXT("FOnlinePurchaseGooglePlay::GetReceipts - Final Number of OutReceipts - %d"), OutReceipts.Num())
```

<a id="sym-536923"></a>

## FOnlinePurchaseGooglePlay::ShowAlternativeBillingInformationDialog

Plugins/Online/Android/OnlineSubsystemGooglePlay/Source/Private/OnlinePurchaseGooglePlay.cpp, строка 415 · function

```
void FOnlinePurchaseGooglePlay::ShowAlternativeBillingInformationDialog(const FOnShowAlternativeBillingInformationDialogComplete & Delegate)
```

AST · строки 415–447

```
417 Вызывает UE_LOG_ONLINE_PURCHASE(Verbose, TEXT("FOnlinePurchaseGooglePlay::ShowAlternativeBillingOnlyInformationDialog"))
419 Если (!bRequestedAlternativeBillingOnlyInformationDialog)
421   Записывает в bRequestedAlternativeBillingOnlyInformationDialog значение true
422   Записывает в AlternativeBillingOnlyInformationDialogComplete значение Delegate
424   Объявляет — extern bool AndroidThunkJava_IapShowAlternativeBillingOnlyInformationDialog();
425   Если (!AndroidThunkJava_IapShowAlternativeBillingOnlyInformationDialog())
427     Вызывает UE_LOG_ONLINE_PURCHASE(Verbose, TEXT("FOnlinePurchaseGooglePlay::ShowAlternativeBillingInformationDialog failed to start dialog"))
429     Вызывает Subsystem->ExecuteNextTick([this]() { FOnlineError Result(EOnlineErrorResult::RequestFailure); AlternativeBillingOnlyInformationDialogComplete.ExecuteIfBound(Result); AlternativeBillingOnlyInformationDialogComplete.Unbind(); bRequestedAlternativeBillingOnlyInformationDialog = false; })
437 Иначе
440   Вызывает UE_LOG_ONLINE_PURCHASE(Verbose, TEXT("FOnlinePurchaseGooglePlay::ShowAlternativeBillingInformationDialog already in progress."))
442   Вызывает Subsystem->ExecuteNextTick([Delegate = Delegate]() mutable { FOnlineError Result(false); Delegate.ExecuteIfBound(Result); })
```

<a id="sym-536924"></a>

## FOnlinePurchaseGooglePlay::ShowAlternativeBillingInformationDialog::__anond04986fe0802

Plugins/Online/Android/OnlineSubsystemGooglePlay/Source/Private/OnlinePurchaseGooglePlay.cpp, строка 429 · function

```
FOnlinePurchaseGooglePlay::ShowAlternativeBillingInformationDialog::__anond04986fe0802()
```

Лямбда AST · строки 429–434

```
429 Захват лямбды — [this]
430 Объявляет — FOnlineError Result(EOnlineErrorResult::RequestFailure);
431 Вызывает AlternativeBillingOnlyInformationDialogComplete.ExecuteIfBound(Result)
432 Вызывает AlternativeBillingOnlyInformationDialogComplete.Unbind()
433 Записывает в bRequestedAlternativeBillingOnlyInformationDialog значение false
```

<a id="sym-536925"></a>

## FOnlinePurchaseGooglePlay::ShowAlternativeBillingInformationDialog::__anond04986fe0902

Plugins/Online/Android/OnlineSubsystemGooglePlay/Source/Private/OnlinePurchaseGooglePlay.cpp, строка 442 · function

```
FOnlinePurchaseGooglePlay::ShowAlternativeBillingInformationDialog::__anond04986fe0902()
```

Лямбда AST · строки 442–445

```
442 Захват лямбды — [Delegate = Delegate]
443 Объявляет — FOnlineError Result(false);
444 Вызывает Delegate.ExecuteIfBound(Result)
```

<a id="sym-536926"></a>

## FOnlinePurchaseGooglePlay::OnAlternativeBillingOnlyInformationDialogComplete

Plugins/Online/Android/OnlineSubsystemGooglePlay/Source/Private/OnlinePurchaseGooglePlay.cpp, строка 449 · function

```
void FOnlinePurchaseGooglePlay::OnAlternativeBillingOnlyInformationDialogComplete(EGooglePlayBillingResponseCode InResponseCode)
```

AST · строки 449–472

```
451 Вызывает UE_LOG_ONLINE_PURCHASE(Log, TEXT("FOnlinePurchaseGooglePlay::OnAlternativeBillingOnlyInformationDialogComplete %s"), LexToString(InResponseCode))
453 Если (bRequestedAlternativeBillingOnlyInformationDialog)
455   Объявляет — bool bSuccess = (InResponseCode == EGooglePlayBillingResponseCode::Ok);
456   Объявляет — FOnlineError Result(bSuccess);
458   Если (!bSuccess)
460     Вызывает Result.SetFromErrorCode(LexToString(InResponseCode))
461     Вызывает UE_LOG_ONLINE_PURCHASE(Log, TEXT("OnAlternativeBillingOnlyInformationDialogComplete failed %s"), LexToString(InResponseCode))
464   Вызывает AlternativeBillingOnlyInformationDialogComplete.ExecuteIfBound(Result)
465   Вызывает AlternativeBillingOnlyInformationDialogComplete.Unbind()
466   Записывает в bRequestedAlternativeBillingOnlyInformationDialog значение false
468 Иначе
470   Вызывает UE_LOG_ONLINE_PURCHASE(Warning, TEXT("FOnlinePurchaseGooglePlay::OnAlternativeBillingOnlyInformationDialogComplete unexpected call %s"), LexToString(InResponseCode))
```

<a id="sym-536927"></a>

## FOnlinePurchaseGooglePlay::OnTransactionCompleteResponse

Plugins/Online/Android/OnlineSubsystemGooglePlay/Source/Private/OnlinePurchaseGooglePlay.cpp, строка 474 · function

```
void FOnlinePurchaseGooglePlay::OnTransactionCompleteResponse(EGooglePlayBillingResponseCode InResponseCode,const FGoogleTransactionData & InTransactionData)
```

AST · строки 474–553

```
476 Вызывает UE_LOG_ONLINE_PURCHASE(Log, TEXT("FOnlinePurchaseGooglePlay::OnTransactionCompleteResponse %s. Transaction: %s"), LexToString(InResponseCode), *InTransactionData.ToDebugString())
477 Объявляет — EPurchaseTransactionState Result = ConvertGPResponseToPurchaseTransactionState(InResponseCode, InTransactionData.GetPurchaseState());
479 Объявляет — bool bIsInProgressTransaction = false;
481 Если (InProgressTransaction != nullptr)
483   Объявляет — bool bWasInProgressTransactionCanceled = (Result == EPurchaseTransactionState::Canceled && InTransactionData.GetOfferIds().IsEmpty());
484   Объявляет — bool bTransactionMatchesInProgressRequest = InTransactionData.IsMatchingRequest(InProgressTransaction->CheckoutRequest);
486   Записывает в bIsInProgressTransaction значение bWasInProgressTransactionCanceled || bTransactionMatchesInProgressRequest
489 Если (bIsInProgressTransaction)
491   Объявляет — const FString& ErrorStr = InTransactionData.GetErrorStr();
493   Объявляет — FOnlineError FinalResult;
494   Выбор ветви — switch (Result)
496     Ветка EPurchaseTransactionState::Failed
497       Вызывает FinalResult.SetFromErrorCode(FString::Printf(TEXT("com.epicgames.purchase.googleplay.failure[%d:%s]"), EnumToUnderlyingType(InResponseCode), LexToString(InResponseCode)))
498       Записывает в FinalResult.ErrorMessage значение !ErrorStr.IsEmpty() ? FText::FromString(ErrorStr) : LOCTEXT("GooglePlayTransactionFailed", "Transaction Failed")
499       Если (InResponseCode == EGooglePlayBillingResponseCode::BillingUnavailable)
501         Вызывает FinalResult.SetErrorRaw(FString::Printf(TEXT("%s.noDelayedRedeemAndError"), *FinalResult.GetErrorCode()))
503       Выходит из ближайшего цикла или switch — break;
504     Ветка EPurchaseTransactionState::Canceled
505       Вызывает FinalResult.SetFromErrorCode(TEXT("com.epicgames.catalog_helper.user_cancelled"))
506       Записывает в FinalResult.ErrorMessage значение !ErrorStr.IsEmpty() ? FText::FromString(ErrorStr) : LOCTEXT("GooglePlayTransactionCancel", "Transaction Canceled")
507       Выходит из ближайшего цикла или switch — break;
508     Ветка EPurchaseTransactionState::Purchased
509       Записывает в FinalResult.bSucceeded значение true
510       Выходит из ближайшего цикла или switch — break;
511     Ветка EPurchaseTransactionState::Deferred
512       Вызывает FinalResult.SetFromErrorCode(TEXT("com.epicgames.purchase.deferred"))
513       Записывает в FinalResult.ErrorMessage значение !ErrorStr.IsEmpty() ? FText::FromString(ErrorStr) : LOCTEXT("GooglePlayTransactionDeferred", "Transaction Deferred")
514       Выходит из ближайшего цикла или switch — break;
515     Ветка EPurchaseTransactionState::Invalid
516       Вызывает FinalResult.SetFromErrorCode(FString::Printf(TEXT("com.epicgames.purchase.googleplay.invalid[%d:%s]"), EnumToUnderlyingType(InResponseCode), LexToString(InResponseCode)))
517       Записывает в FinalResult.ErrorMessage значение !ErrorStr.IsEmpty() ? FText::FromString(ErrorStr) : LOCTEXT("GooglePlayInvalidState", "Invalid purchase result")
518       Выходит из ближайшего цикла или switch — break;
519     Ветка default
520       Вызывает UE_LOG_ONLINE_PURCHASE(Warning, TEXT("Unexpected EPurchaseTransactionState %d"), (int)Result)
521       Вызывает FinalResult.SetFromErrorCode(TEXT("com.epicgames.purchase.unexpected_state"))
522       Записывает в FinalResult.ErrorMessage значение !ErrorStr.IsEmpty() ? FText::FromString(ErrorStr) : LOCTEXT("GooglePlayUnexpectedState", "Unexpected purchase result")
523       Выходит из ближайшего цикла или switch — break;
526   Записывает в InProgressTransaction->PurchaseInfo.TransactionState значение Result
527   Записывает в InProgressTransaction->PurchaseInfo.TransactionId значение InTransactionData.GetTransactionIdentifier()
529   Если (Result == EPurchaseTransactionState::Purchased || Result == EPurchaseTransactionState::Deferred )
532     Вызывает InProgressTransaction->AddCompletedOffer(Result, InTransactionData)
535   Объявляет — TSharedRef<FPurchaseReceipt> FinalReceipt = InProgressTransaction->GenerateReceipt();
537   Если (Result == EPurchaseTransactionState::Purchased || Result == EPurchaseTransactionState::Deferred )
540     Вызывает KnownTransactions.Add(FinalReceipt)
542   Вызывает InProgressTransaction->CheckoutCompleteDelegate.ExecuteIfBound(FinalResult, FinalReceipt)
543   Вызывает InProgressTransaction.Reset()
545 Иначе
547   Если (Result == EPurchaseTransactionState::Purchased)
549     Вызывает UE_LOG_ONLINE_PURCHASE(Log, TEXT("Unexpected transaction completed (maybe a pending transaction finished?)"))
550     Вызывает TriggerOnUnexpectedPurchaseReceiptDelegates(*FUniqueNetIdGooglePlay::EmptyId())
```

<a id="sym-536928"></a>

## FOnlinePurchaseGooglePlay::OnQueryExistingPurchasesComplete

Plugins/Online/Android/OnlineSubsystemGooglePlay/Source/Private/OnlinePurchaseGooglePlay.cpp, строка 555 · function

```
void FOnlinePurchaseGooglePlay::OnQueryExistingPurchasesComplete(EGooglePlayBillingResponseCode InResponseCode,const TArray<FGoogleTransactionData> & InExistingPurchases)
```

AST · строки 555–587

```
557 Вызывает UE_LOG_ONLINE_PURCHASE(Log, TEXT("FOnlinePurchaseGooglePlay::OnQueryExistingPurchasesComplete Response: %s Num: %d"), LexToString(InResponseCode), InExistingPurchases.Num())
559 Если (bQueryingReceipts)
561   Объявляет — bool bSuccess = (InResponseCode == EGooglePlayBillingResponseCode::Ok);
562   Если (bSuccess)
564     Вызывает KnownTransactions.Empty()
566     Перебор — for(const FGoogleTransactionData& Purchase: InExistingPurchases)
568       Вызывает UE_LOG_ONLINE_PURCHASE(Log, TEXT("Adding existing receipt %s"), *Purchase.ToDebugString())
569       Объявляет — TSharedRef<FPurchaseReceipt> Receipt = FOnlinePurchaseInProgressTransaction::GenerateReceipt(Purchase);
570       Вызывает KnownTransactions.Add(Receipt)
573   Иначе
575     Вызывает UE_LOG_ONLINE_PURCHASE(Log, TEXT("OnQueryExistingPurchasesComplete failed"))
578   Объявляет — FOnlineError Result(bSuccess);
579   Вызывает QueryReceiptsComplete.ExecuteIfBound(Result)
580   Вызывает QueryReceiptsComplete.Unbind()
581   Записывает в bQueryingReceipts значение false
583 Иначе
585   Вызывает UE_LOG_ONLINE_PURCHASE(Warning, TEXT("FOnlinePurchaseGooglePlay::OnQueryExistingPurchasesComplete unexpected call"))
```

<a id="sym-536929"></a>

## FOnlinePurchaseGooglePlay::FinalizeReceiptValidationInfo

Plugins/Online/Android/OnlineSubsystemGooglePlay/Source/Private/OnlinePurchaseGooglePlay.cpp, строка 589 · function

```
void FOnlinePurchaseGooglePlay::FinalizeReceiptValidationInfo(const FUniqueNetId & UserId,FString & InReceiptValidationInfo,const FOnFinalizeReceiptValidationInfoComplete & Delegate)
```

AST · строки 589–593

```
591 Объявляет — FOnlineError DefaultSuccess(true);
592 Вызывает Delegate.ExecuteIfBound(DefaultSuccess, InReceiptValidationInfo)
```

<a id="sym-536930"></a>

## UE::Jni::FGooglePlayStoreHelper::NativeQueryExistingPurchasesComplete

Plugins/Online/Android/OnlineSubsystemGooglePlay/Source/Private/OnlinePurchaseGooglePlay.cpp, строка 595 · function

```
void JNICALL UE::Jni::FGooglePlayStoreHelper::NativeQueryExistingPurchasesComplete(JNIEnv * jenv,jobject,jint ResponseCode,Java::Lang::TArray<jstring,2> * ProductIDs,Java::Lang::TArray<jint> * PurchaseStatesArray,Java::Lang::TArray<jstring> * PurchaseTokens,Java::Lang::TArray<jstring> * ReceiptsData,Java::Lang::TArray<jstring> * Signatures)
```

Границы Ctags · строки 595–641

```
597 Объявляет — TArray<FGoogleTransactionData> ExistingPurchaseInfo;
599 Объявляет — EGooglePlayBillingResponseCode EGPResponse = (EGooglePlayBillingResponseCode)ResponseCode;
601 Объявляет — bool bWasSuccessful = (EGPResponse == EGooglePlayBillingResponseCode::Ok);
602 Вызывает UE_LOG_ONLINE_PURCHASE(Verbose, TEXT("NativeQueryExistingPurchasesComplete received response code: %s\n"), LexToString(EGPResponse))
604 Если (bWasSuccessful)
606   Объявляет — jsize NumProducts = jenv->GetArrayLength(ProductIDs);
607   Объявляет — jsize NumTransactionStates = jenv->GetArrayLength(PurchaseStatesArray);
608   Объявляет — jsize NumPurchaseTokens = jenv->GetArrayLength(PurchaseTokens);
609   Объявляет — jsize NumReceipts = jenv->GetArrayLength(ReceiptsData);
610   Объявляет — jsize NumSignatures = jenv->GetArrayLength(Signatures);
612   Вызывает ensure((NumProducts == NumPurchaseTokens) && (NumProducts == NumTransactionStates) && (NumProducts == NumReceipts) && (NumProducts == NumSignatures))
614   Объявляет — jint* PurchaseStates = jenv->GetIntArrayElements(PurchaseStatesArray, NULL);
616   Цикл — for (jsize Idx = 0; Idx < NumProducts; Idx++)
619     Объявляет — const auto OfferIds = FJavaHelper::ObjectArrayToFStringTArray(jenv, (jobjectArray)jenv->GetObjectArrayElement(ProductIDs, Idx));
620     Объявляет — const auto PurchaseToken = FJavaHelper::FStringFromLocalRef(jenv, (jstring)jenv->GetObjectArrayElement(PurchaseTokens, Idx));
621     Объявляет — const auto ReceiptData = FJavaHelper::FStringFromLocalRef(jenv, (jstring)jenv->GetObjectArrayElement(ReceiptsData, Idx));
622     Объявляет — const auto SignatureData = FJavaHelper::FStringFromLocalRef(jenv, (jstring)jenv->GetObjectArrayElement(Signatures, Idx));
623     Объявляет — const auto PurchaseState = (EGooglePlayPurchaseState)PurchaseStates[Idx];
625     Объявляет — FGoogleTransactionData ExistingPurchase(OfferIds, PurchaseToken, ReceiptData, SignatureData, PurchaseState);
626     Вызывает ExistingPurchaseInfo.Add(ExistingPurchase)
628     Вызывает UE_LOG_ONLINE_PURCHASE(Verbose, TEXT("Existing Product Identifier: %s"), *ExistingPurchase.ToDebugString())
630   Вызывает jenv->ReleaseIntArrayElements(PurchaseStatesArray, PurchaseStates, JNI_ABORT)
633 Если (auto OnlineSubGP = static_cast<FOnlineSubsystemGooglePlay* const>(IOnlineSubsystem::Get(GOOGLEPLAY_SUBSYSTEM)))
635   Вызывает OnlineSubGP->ExecuteNextTick([OnlineSubGP, EGPResponse, ExistingPurchaseInfo = MoveTemp(ExistingPurchaseInfo)]() { TSharedPtr<FOnlinePurchaseGooglePlay> PurchaseInt = StaticCastSharedPtr<FOnlinePurchaseGooglePlay>(OnlineSubGP->GetPurchaseInterface()); PurchaseInt->OnQueryExistingPurchasesComplete(EGPResponse, ExistingPurchaseInfo); })
```

<a id="sym-536931"></a>

## UE::Jni::FGooglePlayStoreHelper::NativeQueryExistingPurchasesComplete::__anond04986fe0a02

Plugins/Online/Android/OnlineSubsystemGooglePlay/Source/Private/OnlinePurchaseGooglePlay.cpp, строка 636 · function

```
UE::Jni::FGooglePlayStoreHelper::NativeQueryExistingPurchasesComplete::__anond04986fe0a02()
```

Лямбда AST · строки 636–639

```
635 Захват лямбды — [OnlineSubGP, EGPResponse, ExistingPurchaseInfo = MoveTemp(ExistingPurchaseInfo)]
637 Объявляет — TSharedPtr<FOnlinePurchaseGooglePlay> PurchaseInt = StaticCastSharedPtr<FOnlinePurchaseGooglePlay>(OnlineSubGP->GetPurchaseInterface());
638 Вызывает PurchaseInt->OnQueryExistingPurchasesComplete(EGPResponse, ExistingPurchaseInfo)
```

<a id="sym-536932"></a>

## UE::Jni::FGooglePlayStoreHelper::NativePurchaseComplete

Plugins/Online/Android/OnlineSubsystemGooglePlay/Source/Private/OnlinePurchaseGooglePlay.cpp, строка 643 · function

```
void JNICALL UE::Jni::FGooglePlayStoreHelper::NativePurchaseComplete(JNIEnv * jenv,jobject,jint JavaResponseCode,Java::Lang::TArray<jstring> * JavaProductIds,jint JavaPurchaseState,jstring JavaPurchaseToken,jstring JavaReceiptData,jstring JavaSignature)
```

Границы Ctags · строки 643–665

```
645 Объявляет — EGooglePlayBillingResponseCode EGPResponse = (EGooglePlayBillingResponseCode)JavaResponseCode;
646 Объявляет — EGooglePlayPurchaseState PurchaseState = (EGooglePlayPurchaseState)JavaPurchaseState;
648 Объявляет — TArray<FString> ProductIds = FJavaHelper::ObjectArrayToFStringTArray(jenv, JavaProductIds);
649 Объявляет — FString PurchaseToken = FJavaHelper::FStringFromParam(jenv, JavaPurchaseToken);
650 Объявляет — FString ReceiptData = FJavaHelper::FStringFromParam(jenv, JavaReceiptData);
651 Объявляет — FString Signature = FJavaHelper::FStringFromParam(jenv, JavaSignature);
653 Объявляет — FGoogleTransactionData TransactionData(ProductIds, PurchaseToken, ReceiptData, Signature, PurchaseState);
655 Вызывает UE_LOG_ONLINE_PURCHASE(Verbose, TEXT("NativePurchaseComplete received response code: %s. Transaction: %s\n"), LexToString(EGPResponse), *TransactionData.ToDebugString())
657 Если (auto OnlineSubGP = static_cast<FOnlineSubsystemGooglePlay* const>(IOnlineSubsystem::Get(GOOGLEPLAY_SUBSYSTEM)))
659   Вызывает OnlineSubGP->ExecuteNextTick([OnlineSubGP, EGPResponse, TransactionData = MoveTemp(TransactionData)]() { TSharedPtr<FOnlinePurchaseGooglePlay> PurchaseInt = StaticCastSharedPtr<FOnlinePurchaseGooglePlay>(OnlineSubGP->GetPurchaseInterface()); PurchaseInt->OnTransactionCompleteResponse(EGPResponse, TransactionData); })
```

<a id="sym-536933"></a>

## UE::Jni::FGooglePlayStoreHelper::NativePurchaseComplete::__anond04986fe0b02

Plugins/Online/Android/OnlineSubsystemGooglePlay/Source/Private/OnlinePurchaseGooglePlay.cpp, строка 660 · function

```
UE::Jni::FGooglePlayStoreHelper::NativePurchaseComplete::__anond04986fe0b02()
```

Лямбда AST · строки 660–663

```
659 Захват лямбды — [OnlineSubGP, EGPResponse, TransactionData = MoveTemp(TransactionData)]
661 Объявляет — TSharedPtr<FOnlinePurchaseGooglePlay> PurchaseInt = StaticCastSharedPtr<FOnlinePurchaseGooglePlay>(OnlineSubGP->GetPurchaseInterface());
662 Вызывает PurchaseInt->OnTransactionCompleteResponse(EGPResponse, TransactionData)
```

<a id="sym-536934"></a>

## UE::Jni::FGooglePlayStoreHelper::NativeConsumeComplete

Plugins/Online/Android/OnlineSubsystemGooglePlay/Source/Private/OnlinePurchaseGooglePlay.cpp, строка 667 · function

```
void JNICALL UE::Jni::FGooglePlayStoreHelper::NativeConsumeComplete(JNIEnv * jenv,jobject,jint JavaResponseCode,jstring JavaPurchaseToken)
```

Границы Ctags · строки 667–672

```
669 Объявляет — FString PurchaseToken = FJavaHelper::FStringFromParam(jenv, JavaPurchaseToken);
669 Операция — ;
670 Объявляет — EGooglePlayBillingResponseCode EGPResponse = (EGooglePlayBillingResponseCode)JavaResponseCode;
671 Вызывает UE_LOG_ONLINE_PURCHASE(Verbose, TEXT("NativeConsumeComplete received response code: %s. PurchaseToken: %s\n"), LexToString(EGPResponse), *PurchaseToken)
```

<a id="sym-536935"></a>

## UE::Jni::FGooglePlayStoreHelper::NativeAcknowledgeComplete

Plugins/Online/Android/OnlineSubsystemGooglePlay/Source/Private/OnlinePurchaseGooglePlay.cpp, строка 674 · function

```
void JNICALL UE::Jni::FGooglePlayStoreHelper::NativeAcknowledgeComplete(JNIEnv * jenv,jobject,jint JavaResponseCode,jstring JavaPurchaseToken)
```

Границы Ctags · строки 674–679

```
676 Объявляет — FString PurchaseToken = FJavaHelper::FStringFromParam(jenv, JavaPurchaseToken);
676 Операция — ;
677 Объявляет — EGooglePlayBillingResponseCode EGPResponse = (EGooglePlayBillingResponseCode)JavaResponseCode;
678 Вызывает UE_LOG_ONLINE_PURCHASE(Verbose, TEXT("NativeAcknowledgeComplete received response code: %s. PurchaseToken: %s\n"), LexToString(EGPResponse), *PurchaseToken)
```

<a id="sym-536936"></a>

## UE::Jni::FGooglePlayStoreHelper::NativeAlternativeBillingOnlyInformationDialogComplete

Plugins/Online/Android/OnlineSubsystemGooglePlay/Source/Private/OnlinePurchaseGooglePlay.cpp, строка 681 · function

```
void JNICALL UE::Jni::FGooglePlayStoreHelper::NativeAlternativeBillingOnlyInformationDialogComplete(JNIEnv * jenv,jobject,jint JavaResponseCode)
```

Границы Ctags · строки 681–695

```
683 Объявляет — EGooglePlayBillingResponseCode EGPResponse = (EGooglePlayBillingResponseCode)JavaResponseCode;
685 Вызывает UE_LOG_ONLINE_PURCHASE(Verbose, TEXT("NativeAlternativeBillingOnlyInformationDialogComplete received response code: %s\n"), LexToString(EGPResponse))
687 Если (auto OnlineSubGP = static_cast<FOnlineSubsystemGooglePlay* const>(IOnlineSubsystem::Get(GOOGLEPLAY_SUBSYSTEM)))
689   Вызывает OnlineSubGP->ExecuteNextTick([OnlineSubGP, EGPResponse]() { TSharedPtr<FOnlinePurchaseGooglePlay> PurchaseInt = StaticCastSharedPtr<FOnlinePurchaseGooglePlay>(OnlineSubGP->GetPurchaseInterface()); PurchaseInt->OnAlternativeBillingOnlyInformationDialogComplete(EGPResponse); })
```

<a id="sym-536937"></a>

## UE::Jni::FGooglePlayStoreHelper::NativeAlternativeBillingOnlyInformationDialogComplete::__anond04986fe0c02

Plugins/Online/Android/OnlineSubsystemGooglePlay/Source/Private/OnlinePurchaseGooglePlay.cpp, строка 690 · function

```
UE::Jni::FGooglePlayStoreHelper::NativeAlternativeBillingOnlyInformationDialogComplete::__anond04986fe0c02()
```

Лямбда AST · строки 690–693

```
689 Захват лямбды — [OnlineSubGP, EGPResponse]
691 Объявляет — TSharedPtr<FOnlinePurchaseGooglePlay> PurchaseInt = StaticCastSharedPtr<FOnlinePurchaseGooglePlay>(OnlineSubGP->GetPurchaseInterface());
692 Вызывает PurchaseInt->OnAlternativeBillingOnlyInformationDialogComplete(EGPResponse)
```

<a id="sym-536938"></a>

## FOnlineStoreGooglePlayV2::FOnlineStoreGooglePlayV2

Plugins/Online/Android/OnlineSubsystemGooglePlay/Source/Private/OnlineStoreGooglePlay.cpp, строка 11 · function

```
FOnlineStoreGooglePlayV2::FOnlineStoreGooglePlayV2(FOnlineSubsystemGooglePlay * InSubsystem)
```

AST · строки 11–16

```
12 Инициализирует — : bIsQueryInFlight(false) , Subsystem(InSubsystem)
15 Вызывает UE_LOG_ONLINE_STOREV2(Verbose, TEXT( "FOnlineStoreGooglePlayV2::FOnlineStoreGooglePlayV2" ))
```

<a id="sym-536939"></a>

## FOnlineStoreGooglePlayV2::FOnlineStoreGooglePlayV2

Plugins/Online/Android/OnlineSubsystemGooglePlay/Source/Private/OnlineStoreGooglePlay.cpp, строка 18 · function

```
FOnlineStoreGooglePlayV2::FOnlineStoreGooglePlayV2()
```

AST · строки 18–23

```
19 Инициализирует — : bIsQueryInFlight(false) , Subsystem(nullptr)
22 Вызывает UE_LOG_ONLINE_STOREV2(Verbose, TEXT( "FOnlineStoreGooglePlayV2::FOnlineStoreGooglePlayV2 empty" ))
```

<a id="sym-536940"></a>

## FOnlineStoreGooglePlayV2::~FOnlineStoreGooglePlayV2

Plugins/Online/Android/OnlineSubsystemGooglePlay/Source/Private/OnlineStoreGooglePlay.cpp, строка 25 · function

```
FOnlineStoreGooglePlayV2::~FOnlineStoreGooglePlayV2()
```

AST · строки 25–27

```
26 Пустое тело функции.
```

<a id="sym-536941"></a>

## ConvertProductToStoreOffer

Plugins/Online/Android/OnlineSubsystemGooglePlay/Source/Private/OnlineStoreGooglePlay.cpp, строка 29 · function

```
TSharedRef<FOnlineStoreOffer> ConvertProductToStoreOffer(const FOnlineStoreOffer & Product)
```

AST · строки 29–32

```
31 Возвращает MakeShared<FOnlineStoreOffer>(Product)
```

<a id="sym-536942"></a>

## FOnlineStoreGooglePlayV2::OnGooglePlayAvailableIAPQueryComplete

Plugins/Online/Android/OnlineSubsystemGooglePlay/Source/Private/OnlineStoreGooglePlay.cpp, строка 34 · function

```
void FOnlineStoreGooglePlayV2::OnGooglePlayAvailableIAPQueryComplete(EGooglePlayBillingResponseCode InResponseCode,const TArray<FProvidedProductInformation> & InProvidedProductInformation)
```

AST · строки 34–73

```
36 Вызывает UE_LOG_ONLINE_STOREV2(Verbose, TEXT("OnGooglePlayAvailableIAPQueryComplete Response: %s NumProucts: %d"), LexToString(InResponseCode), InProvidedProductInformation.Num())
38 Объявляет — bool bSuccess = (InResponseCode == EGooglePlayBillingResponseCode::Ok);
39 Объявляет — TArray<FUniqueOfferId> OfferIds;
40 Объявляет — FString ErrorStr;
42 Если (!bIsQueryInFlight)
44   Вызывает UE_LOG_ONLINE_STOREV2(Log, TEXT("OnGooglePlayAvailableIAPQueryComplete: No IAP query in flight"))
47 Если (bSuccess)
49   Перебор — for (const FProvidedProductInformation& Product : InProvidedProductInformation)
51     Объявляет — TSharedRef<FOnlineStoreOffer> NewProductOffer = ConvertProductToStoreOffer(Product);
53     Вызывает AddOffer(NewProductOffer)
54     Вызывает OfferIds.Add(NewProductOffer->OfferId)
56     Вызывает UE_LOG_ONLINE_STOREV2(Log, TEXT("Product Identifier: %s, Name: %s, Desc: %s, Long Desc: %s, Price: %s IntPrice: %lld"), *NewProductOffer->OfferId, *NewProductOffer->Title.ToString(), *NewProductOffer->Description.ToString(), *NewProductOffer->LongDescription.ToString(), *NewProductOffer->PriceText.ToString(), NewProductOffer->NumericPrice)
65 Иначе
67   Записывает в ErrorStr значение LexToString(InResponseCode)
70 Вызывает QueryOnlineStoreOffersCompleteDelegate.ExecuteIfBound(bSuccess, OfferIds, ErrorStr)
71 Вызывает QueryOnlineStoreOffersCompleteDelegate.Unbind()
72 Записывает в bIsQueryInFlight значение false
```

<a id="sym-536943"></a>

## FOnlineStoreGooglePlayV2::QueryCategories

Plugins/Online/Android/OnlineSubsystemGooglePlay/Source/Private/OnlineStoreGooglePlay.cpp, строка 75 · function

```
void FOnlineStoreGooglePlayV2::QueryCategories(const FUniqueNetId & UserId,const FOnQueryOnlineStoreCategoriesComplete & Delegate)
```

AST · строки 75–78

```
77 Вызывает Delegate.ExecuteIfBound(false, TEXT("No CatalogService"))
```

<a id="sym-536944"></a>

## FOnlineStoreGooglePlayV2::GetCategories

Plugins/Online/Android/OnlineSubsystemGooglePlay/Source/Private/OnlineStoreGooglePlay.cpp, строка 80 · function

```
void FOnlineStoreGooglePlayV2::GetCategories(TArray<FOnlineStoreCategory> & OutCategories) const
```

Передаёт управление OutCategories.Empty без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 80–83

```
82 Вызывает OutCategories.Empty()
```

<a id="sym-536945"></a>

## FOnlineStoreGooglePlayV2::QueryOffersByFilter

Plugins/Online/Android/OnlineSubsystemGooglePlay/Source/Private/OnlineStoreGooglePlay.cpp, строка 85 · function

```
void FOnlineStoreGooglePlayV2::QueryOffersByFilter(const FUniqueNetId & UserId,const FOnlineStoreFilter & Filter,const FOnQueryOnlineStoreOffersComplete & Delegate)
```

AST · строки 85–88

```
87 Вызывает Delegate.ExecuteIfBound(false, TArray<FUniqueOfferId>(), TEXT("No CatalogService"))
```

<a id="sym-536946"></a>

## FOnlineStoreGooglePlayV2::QueryOffersById

Plugins/Online/Android/OnlineSubsystemGooglePlay/Source/Private/OnlineStoreGooglePlay.cpp, строка 90 · function

```
void FOnlineStoreGooglePlayV2::QueryOffersById(const FUniqueNetId & UserId,const TArray<FUniqueOfferId> & OfferIds,const FOnQueryOnlineStoreOffersComplete & Delegate)
```

AST · строки 90–112

```
92 Вызывает UE_LOG_ONLINE_STOREV2(Verbose, TEXT("FOnlineStoreGooglePlayV2::QueryOffersById"))
94 Если (bIsQueryInFlight)
96   Вызывает Delegate.ExecuteIfBound(false, OfferIds, TEXT("Request already in flight"))
98 Иначе
98   Если (OfferIds.Num() == 0)
100     Вызывает Delegate.ExecuteIfBound(false, OfferIds, TEXT("No offers to query for"))
102   Иначе
104     Записывает в bIsQueryInFlight значение true
105     Записывает в QueryOnlineStoreOffersCompleteDelegate значение Delegate
106     Объявляет — extern bool AndroidThunkCpp_Iap_QueryInAppPurchases(const TArray<FString>&);
107     Если (!AndroidThunkCpp_Iap_QueryInAppPurchases(OfferIds))
109       Вызывает Delegate.ExecuteIfBound(false, OfferIds, TEXT("Query did not start"))
```

<a id="sym-536947"></a>

## FOnlineStoreGooglePlayV2::AddOffer

Plugins/Online/Android/OnlineSubsystemGooglePlay/Source/Private/OnlineStoreGooglePlay.cpp, строка 114 · function

```
void FOnlineStoreGooglePlayV2::AddOffer(const TSharedRef<FOnlineStoreOffer> & NewOffer)
```

AST · строки 114–126

```
116 Объявляет — TSharedRef<FOnlineStoreOffer>* Existing = CachedOffers.Find(NewOffer->OfferId);
117 Если (Existing != nullptr)
120   Записывает в *Existing значение NewOffer
122 Иначе
124   Вызывает CachedOffers.Add(NewOffer->OfferId, NewOffer)
```

<a id="sym-536948"></a>

## FOnlineStoreGooglePlayV2::GetOffers

Plugins/Online/Android/OnlineSubsystemGooglePlay/Source/Private/OnlineStoreGooglePlay.cpp, строка 128 · function

```
void FOnlineStoreGooglePlayV2::GetOffers(TArray<FOnlineStoreOfferRef> & OutOffers) const
```

AST · строки 128–135

```
130 Перебор — for (const auto& CachedEntry : CachedOffers)
132   Объявляет — const TSharedRef<FOnlineStoreOffer>& CachedOffer = CachedEntry.Value;
133   Вызывает OutOffers.Add(CachedOffer)
```

<a id="sym-536949"></a>

## FOnlineStoreGooglePlayV2::GetOffer

Plugins/Online/Android/OnlineSubsystemGooglePlay/Source/Private/OnlineStoreGooglePlay.cpp, строка 137 · function

```
TSharedPtr<FOnlineStoreOffer> FOnlineStoreGooglePlayV2::GetOffer(const FUniqueOfferId & OfferId) const
```

AST · строки 137–148

```
139 Объявляет — TSharedPtr<FOnlineStoreOffer> Result;
141 Объявляет — const TSharedRef<FOnlineStoreOffer>* Existing = CachedOffers.Find(OfferId);
142 Если (Existing != nullptr)
144   Записывает в Result значение (*Existing)
147 Возвращает Result
```

<a id="sym-536950"></a>

## __anona25af8900111::ConvertMicrosToMinorUnits

Plugins/Online/Android/OnlineSubsystemGooglePlay/Source/Private/OnlineStoreGooglePlay.cpp, строка 157 · function

```
int64 __anona25af8900111::ConvertMicrosToMinorUnits(jlong PriceMicros,const FNumberFormattingOptions & FormattingOptions)
```

AST · строки 157–163

```
161 Объявляет — const double Val = static_cast<double>(PriceMicros) * static_cast<double>(FMath::Pow(10.0f, FormattingOptions.MaximumFractionalDigits - 6));
162 Возвращает FMath::TruncToInt(Val + 0.5)
```

<a id="sym-536951"></a>

## UE::Jni::FGooglePlayStoreHelper::NativeQueryComplete

Plugins/Online/Android/OnlineSubsystemGooglePlay/Source/Private/OnlineStoreGooglePlay.cpp, строка 166 · function

```
void JNICALL UE::Jni::FGooglePlayStoreHelper::NativeQueryComplete(JNIEnv * jenv,jobject,jint ResponseCode,Java::Lang::TArray<jstring> * ProductIDs,Java::Lang::TArray<jstring> * Titles,Java::Lang::TArray<jstring> * Descriptions,Java::Lang::TArray<jstring> * Prices,Java::Lang::TArray<jlong> * PriceValuesRaw,Java::Lang::TArray<jstring> * CurrencyCodes,Java::Lang::TArray<jstring> * RegularPrices,Java::Lang::TArray<jlong> * RegularPriceValuesRaw,Java::Lang::TArray<jint> * DiscountTypes)
```

Границы Ctags · строки 166–256

```
168 Объявляет — TArray<FOnlineStoreOffer> ProvidedProductInformation;
169 Объявляет — EGooglePlayBillingResponseCode EGPResponse = (EGooglePlayBillingResponseCode)ResponseCode;
170 Объявляет — bool bWasSuccessful = (EGPResponse == EGooglePlayBillingResponseCode::Ok);
172 Если (jenv && bWasSuccessful)
174   Объявляет — jsize NumProducts = jenv->GetArrayLength(ProductIDs);
175   Объявляет — jsize NumTitles = jenv->GetArrayLength(Titles);
176   Объявляет — jsize NumDescriptions = jenv->GetArrayLength(Descriptions);
177   Объявляет — jsize NumPrices = jenv->GetArrayLength(Prices);
178   Объявляет — jsize NumPricesRaw = jenv->GetArrayLength(PriceValuesRaw);
179   Объявляет — jsize NumCurrencyCodes = jenv->GetArrayLength(CurrencyCodes);
180   Объявляет — jsize NumRegularPrices = jenv->GetArrayLength(RegularPrices);
181   Объявляет — jsize NumRegularPricesRaw = jenv->GetArrayLength(RegularPriceValuesRaw);
182   Объявляет — jsize NumDiscountTypes = jenv->GetArrayLength(DiscountTypes);
184   Вызывает ensure((NumProducts == NumTitles) && (NumProducts == NumDescriptions) && (NumProducts == NumPrices) && (NumProducts == NumPricesRaw) && (NumProducts == NumCurrencyCodes) && (NumProducts == NumRegularPrices) && (NumProducts == NumRegularPricesRaw) && (NumProducts == NumDiscountTypes))
186   Объявляет — jlong* PriceValues = jenv->GetLongArrayElements(PriceValuesRaw, 0);
187   Объявляет — jlong* RegularPriceValues = jenv->GetLongArrayElements(RegularPriceValuesRaw, 0);
188   Объявляет — jint* DiscountTypeValues = jenv->GetIntArrayElements(DiscountTypes, 0);
190   Цикл — for (jsize Idx = 0; Idx < NumProducts; Idx++)
192     Объявляет — FOnlineStoreOffer NewProductInfo;
194     Записывает в NewProductInfo.OfferId значение FJavaHelper::FStringFromLocalRef(jenv, (jstring)jenv->GetObjectArrayElement(ProductIDs, Idx))
196     Объявляет — int32 OpenParenIdx = -1;
197     Объявляет — int32 CloseParenIdx = -1;
198     Объявляет — FString Title = FJavaHelper::FStringFromLocalRef(jenv, (jstring)jenv->GetObjectArrayElement(Titles, Idx));
199     Если (Title.FindLastChar(TEXT(')'), CloseParenIdx) && Title.FindLastChar(TEXT('('), OpenParenIdx) && (OpenParenIdx < CloseParenIdx))
201       Записывает в Title значение Title.Left(OpenParenIdx).TrimEnd()
203     Записывает в NewProductInfo.Title значение FText::FromString(Title)
205     Записывает в NewProductInfo.Description значение FText::FromString(FJavaHelper::FStringFromLocalRef(jenv, (jstring)jenv->GetObjectArrayElement(Descriptions, Idx)))
206     Записывает в NewProductInfo.PriceText значение FText::FromString(FJavaHelper::FStringFromLocalRef(jenv, (jstring)jenv->GetObjectArrayElement(Prices, Idx)))
207     Записывает в NewProductInfo.CurrencyCode значение FJavaHelper::FStringFromLocalRef(jenv, (jstring)jenv->GetObjectArrayElement(CurrencyCodes, Idx))
210     Объявляет — FInternationalization& I18N = FInternationalization::Get();
211     Объявляет — const FCulture& Culture = *I18N.GetCurrentCulture();
213     Объявляет — const FDecimalNumberFormattingRules& FormattingRules = Culture.GetCurrencyFormattingRules(NewProductInfo.CurrencyCode);
214     Объявляет — const FNumberFormattingOptions& FormattingOptions = FormattingRules.CultureDefaultFormattingOptions;
216     Записывает в NewProductInfo.NumericPrice значение ConvertMicrosToMinorUnits(PriceValues[Idx], FormattingOptions)
219     Записывает в NewProductInfo.RegularPriceText значение FText::FromString(FJavaHelper::FStringFromLocalRef(jenv, (jstring)jenv->GetObjectArrayElement(RegularPrices, Idx)))
220     Записывает в NewProductInfo.RegularPrice значение (RegularPriceValues[Idx] >= 0) ? ConvertMicrosToMinorUnits(RegularPriceValues[Idx], FormattingOptions) : -1
223     Записывает в NewProductInfo.DiscountType значение static_cast<EOnlineStoreOfferDiscountType>(DiscountTypeValues[Idx])
225     Записывает в NewProductInfo.ReleaseDate значение FDateTime::MinValue()
226     Записывает в NewProductInfo.ExpirationDate значение FDateTime::MaxValue()
228     Вызывает ProvidedProductInformation.Add(NewProductInfo)
230     Вызывает UE_LOG_ONLINE_STOREV2(Verbose, TEXT("\nProduct Identifier: %s, Name: %s, Description: %s, Price: %s, Price Raw: %lld, Currency Code: %s, RegularPrice: %lld, RegularPriceText: %s, DiscountType: %d\n"), *NewProductInfo.OfferId, *NewProductInfo.Title.ToString(), *NewProductInfo.Description.ToString(), *NewProductInfo.GetDisplayPrice().ToString(), NewProductInfo.NumericPrice, *NewProductInfo.CurrencyCode, NewProductInfo.RegularPrice, *NewProductInfo.RegularPriceText.ToString(), static_cast<int32>(NewProductInfo.DiscountType))
241   Вызывает jenv->ReleaseLongArrayElements(PriceValuesRaw, PriceValues, JNI_ABORT)
242   Вызывает jenv->ReleaseLongArrayElements(RegularPriceValuesRaw, RegularPriceValues, JNI_ABORT)
243   Вызывает jenv->ReleaseIntArrayElements(DiscountTypes, DiscountTypeValues, JNI_ABORT)
246 Вызывает UE_LOG_ONLINE_STOREV2(Verbose, TEXT("QueryOffersById result Success: %d Response: %s"), bWasSuccessful, LexToString(EGPResponse))
248 Если (auto OnlineSubGP = static_cast<FOnlineSubsystemGooglePlay* const>(IOnlineSubsystem::Get(GOOGLEPLAY_SUBSYSTEM)))
250   Вызывает OnlineSubGP->ExecuteNextTick([OnlineSubGP, EGPResponse, Response = MoveTemp(ProvidedProductInformation)]() { TSharedPtr<FOnlineStoreGooglePlayV2> StoreInt = StaticCastSharedPtr<FOnlineStoreGooglePlayV2>(OnlineSubGP->GetStoreV2Interface()); StoreInt->OnGooglePlayAvailableIAPQueryComplete(EGPResponse, Response); })
```

<a id="sym-536952"></a>

## UE::Jni::FGooglePlayStoreHelper::NativeQueryComplete::__anona25af8900202

Plugins/Online/Android/OnlineSubsystemGooglePlay/Source/Private/OnlineStoreGooglePlay.cpp, строка 251 · function

```
UE::Jni::FGooglePlayStoreHelper::NativeQueryComplete::__anona25af8900202()
```

Лямбда AST · строки 251–254

```
250 Захват лямбды — [OnlineSubGP, EGPResponse, Response = MoveTemp(ProvidedProductInformation)]
252 Объявляет — TSharedPtr<FOnlineStoreGooglePlayV2> StoreInt = StaticCastSharedPtr<FOnlineStoreGooglePlayV2>(OnlineSubGP->GetStoreV2Interface());
253 Вызывает StoreInt->OnGooglePlayAvailableIAPQueryComplete(EGPResponse, Response)
```

<a id="sym-536953"></a>

## LexToString

Plugins/Online/Android/OnlineSubsystemGooglePlay/Source/Private/OnlineStoreGooglePlayCommon.h, строка 39 · function

```
const TCHAR * const LexToString(EGooglePlayBillingResponseCode InResponseCode)
```

AST · строки 39–72

```
41 Выбор ветви — switch (InResponseCode)
43   Ветка EGooglePlayBillingResponseCode::CustomLogicError
44     Возвращает TEXT("CustomLogicError")
45   Ветка EGooglePlayBillingResponseCode::FeatureNotSupported
46     Возвращает TEXT("FeatureNotSupported")
47   Ветка EGooglePlayBillingResponseCode::ServiceDisconnected
48     Возвращает TEXT("ServiceDisconnected")
49   Ветка EGooglePlayBillingResponseCode::Ok
50     Возвращает TEXT("Ok")
51   Ветка EGooglePlayBillingResponseCode::UserCancelled
52     Возвращает TEXT("UserCancelled")
53   Ветка EGooglePlayBillingResponseCode::ItemAlreadyOwned
54     Возвращает TEXT("ItemAlreadyOwned")
55   Ветка EGooglePlayBillingResponseCode::ItemNotOwned
56     Возвращает TEXT("ItemNotOwned")
57   Ветка EGooglePlayBillingResponseCode::ServiceUnavailable
58     Возвращает TEXT("ServiceUnavailable")
59   Ветка EGooglePlayBillingResponseCode::BillingUnavailable
60     Возвращает TEXT("BillingUnavailable")
61   Ветка EGooglePlayBillingResponseCode::ItemUnavailable
62     Возвращает TEXT("ItemUnavailable")
63   Ветка EGooglePlayBillingResponseCode::DeveloperError
64     Возвращает TEXT("DeveloperError")
65   Ветка EGooglePlayBillingResponseCode::Error
66     Возвращает TEXT("Error")
67   Ветка EGooglePlayBillingResponseCode::NetworkError
68     Возвращает TEXT("NetworkError")
69   Ветка default
70     Возвращает TEXT("UnknownError")
```

<a id="sym-536954"></a>

## LexToString

Plugins/Online/Android/OnlineSubsystemGooglePlay/Source/Private/OnlineStoreGooglePlayCommon.h, строка 74 · function

```
const TCHAR * const LexToString(EGooglePlayPurchaseState InTransactionState)
```

AST · строки 74–87

```
76 Выбор ветви — switch (InTransactionState)
78   Ветка EGooglePlayPurchaseState::UnspecifiedState
79     Возвращает TEXT("UnspecifiedState")
80   Ветка EGooglePlayPurchaseState::Purchased
81     Возвращает TEXT("Purchased")
82   Ветка EGooglePlayPurchaseState::Pending
83     Возвращает TEXT("Pending")
84   Ветка default
85     Возвращает TEXT("UnknownState")
```

<a id="sym-536955"></a>

## ConvertGPResponseCodeToIAPState

Plugins/Online/Android/OnlineSubsystemGooglePlay/Source/Private/OnlineStoreGooglePlayCommon.h, строка 89 · function

```
EInAppPurchaseState::Type ConvertGPResponseCodeToIAPState(const EGooglePlayBillingResponseCode InResponseCode)
```

AST · строки 89–112

```
91 Выбор ветви — switch (InResponseCode)
93   Ветка EGooglePlayBillingResponseCode::Ok
94     Возвращает EInAppPurchaseState::Success
95   Ветка EGooglePlayBillingResponseCode::UserCancelled
96     Возвращает EInAppPurchaseState::Cancelled
97   Ветка EGooglePlayBillingResponseCode::ItemAlreadyOwned
98     Возвращает EInAppPurchaseState::AlreadyOwned
99   Ветка EGooglePlayBillingResponseCode::ItemNotOwned
100     Возвращает EInAppPurchaseState::NotAllowed
101   Ветка EGooglePlayBillingResponseCode::CustomLogicError
102   Ветка EGooglePlayBillingResponseCode::FeatureNotSupported
103   Ветка EGooglePlayBillingResponseCode::ServiceDisconnected
104   Ветка EGooglePlayBillingResponseCode::ServiceUnavailable
105   Ветка EGooglePlayBillingResponseCode::BillingUnavailable
106   Ветка EGooglePlayBillingResponseCode::ItemUnavailable
107   Ветка EGooglePlayBillingResponseCode::DeveloperError
108   Ветка EGooglePlayBillingResponseCode::Error
109   Ветка default
110     Возвращает EInAppPurchaseState::Failed
```

<a id="sym-536956"></a>

## ConvertGPPurchaseStateToPurchaseTransactionState

Plugins/Online/Android/OnlineSubsystemGooglePlay/Source/Private/OnlineStoreGooglePlayCommon.h, строка 114 · function

```
EPurchaseTransactionState ConvertGPPurchaseStateToPurchaseTransactionState(const EGooglePlayPurchaseState InTransactionState)
```

AST · строки 114–125

```
116 Выбор ветви — switch(InTransactionState)
118   Ветка EGooglePlayPurchaseState::Purchased
119     Возвращает EPurchaseTransactionState::Purchased
120   Ветка EGooglePlayPurchaseState::Pending
121     Возвращает EPurchaseTransactionState::Deferred
122   Ветка default
123     Возвращает EPurchaseTransactionState::Invalid
```

<a id="sym-536957"></a>

## ConvertGPResponseToPurchaseTransactionState

Plugins/Online/Android/OnlineSubsystemGooglePlay/Source/Private/OnlineStoreGooglePlayCommon.h, строка 127 · function

```
EPurchaseTransactionState ConvertGPResponseToPurchaseTransactionState(const EGooglePlayBillingResponseCode InResponseCode,const EGooglePlayPurchaseState InPurchaseState)
```

AST · строки 127–151

```
129 Выбор ветви — switch (InResponseCode)
131   Ветка EGooglePlayBillingResponseCode::Ok
132     Возвращает ConvertGPPurchaseStateToPurchaseTransactionState(InPurchaseState)
133   Ветка EGooglePlayBillingResponseCode::UserCancelled
134     Возвращает EPurchaseTransactionState::Canceled
135   Ветка EGooglePlayBillingResponseCode::ItemAlreadyOwned
137     Возвращает EPurchaseTransactionState::Invalid
138   Ветка EGooglePlayBillingResponseCode::ItemNotOwned
139     Возвращает EPurchaseTransactionState::Invalid
140   Ветка EGooglePlayBillingResponseCode::CustomLogicError
141   Ветка EGooglePlayBillingResponseCode::FeatureNotSupported
142   Ветка EGooglePlayBillingResponseCode::ServiceDisconnected
143   Ветка EGooglePlayBillingResponseCode::ServiceUnavailable
144   Ветка EGooglePlayBillingResponseCode::BillingUnavailable
145   Ветка EGooglePlayBillingResponseCode::ItemUnavailable
146   Ветка EGooglePlayBillingResponseCode::DeveloperError
147   Ветка EGooglePlayBillingResponseCode::Error
148   Ветка default
149     Возвращает EPurchaseTransactionState::Failed
```

<a id="sym-536958"></a>

## DECLARE_MULTICAST_DELEGATE_TwoParams

Plugins/Online/Android/OnlineSubsystemGooglePlay/Source/Private/OnlineStoreGooglePlayCommon.h, строка 161 · prototype

```
DECLARE_MULTICAST_DELEGATE_TwoParams(FOnGooglePlayAvailableIAPQueryComplete,EGooglePlayBillingResponseCode,const TArray<FProvidedProductInformation> &)
```

Явное объявление · строки 161–161

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnGooglePlayAvailableIAPQueryComplete,EGooglePlayBillingResponseCode,const TArray<FProvidedProductInformation> &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:58  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type, Param2Type))
```

<a id="sym-536959"></a>

## DECLARE_MULTICAST_DELEGATE_TwoParams

Plugins/Online/Android/OnlineSubsystemGooglePlay/Source/Private/OnlineStoreGooglePlayCommon.h, строка 170 · prototype

```
DECLARE_MULTICAST_DELEGATE_TwoParams(FOnGooglePlayProcessPurchaseComplete,EGooglePlayBillingResponseCode,const FGoogleTransactionData &)
```

Явное объявление · строки 170–170

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnGooglePlayProcessPurchaseComplete,EGooglePlayBillingResponseCode,const FGoogleTransactionData &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:58  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type, Param2Type))
```

<a id="sym-536960"></a>

## DECLARE_MULTICAST_DELEGATE_TwoParams

Plugins/Online/Android/OnlineSubsystemGooglePlay/Source/Private/OnlineStoreGooglePlayCommon.h, строка 179 · prototype

```
DECLARE_MULTICAST_DELEGATE_TwoParams(FOnGooglePlayQueryExistingPurchasesComplete,EGooglePlayBillingResponseCode,const TArray<FGoogleTransactionData> &)
```

Явное объявление · строки 179–179

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnGooglePlayQueryExistingPurchasesComplete,EGooglePlayBillingResponseCode,const TArray<FGoogleTransactionData> &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:58  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type, Param2Type))
```

<a id="sym-536961"></a>

## DECLARE_MULTICAST_DELEGATE_TwoParams

Plugins/Online/Android/OnlineSubsystemGooglePlay/Source/Private/OnlineStoreGooglePlayCommon.h, строка 188 · prototype

```
DECLARE_MULTICAST_DELEGATE_TwoParams(FOnGooglePlayConsumePurchaseComplete,EGooglePlayBillingResponseCode,const FString &)
```

Явное объявление · строки 188–188

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnGooglePlayConsumePurchaseComplete,EGooglePlayBillingResponseCode,const FString &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:58  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type, Param2Type))
```

<a id="sym-536962"></a>

## FOnlineSubsystemGooglePlay::FOnlineSubsystemGooglePlay

Plugins/Online/Android/OnlineSubsystemGooglePlay/Source/Private/OnlineSubsystemGooglePlay.cpp, строка 19 · function

```
FOnlineSubsystemGooglePlay::FOnlineSubsystemGooglePlay(FName InInstanceName)
```

AST · строки 19–25

```
20 Инициализирует — : FOnlineSubsystemImpl(GOOGLEPLAY_SUBSYSTEM, InInstanceName) , IdentityInterface(nullptr) , LeaderboardsInterface(nullptr) , AchievementsInterface(nullptr)
24 Пустое тело функции.
```

<a id="sym-536963"></a>

## FOnlineSubsystemGooglePlay::GetIdentityInterface

Plugins/Online/Android/OnlineSubsystemGooglePlay/Source/Private/OnlineSubsystemGooglePlay.cpp, строка 27 · function

```
IOnlineIdentityPtr FOnlineSubsystemGooglePlay::GetIdentityInterface() const
```

AST · строки 27–30

```
29 Возвращает IdentityInterface
```

<a id="sym-536964"></a>

## FOnlineSubsystemGooglePlay::GetStoreV2Interface

Plugins/Online/Android/OnlineSubsystemGooglePlay/Source/Private/OnlineSubsystemGooglePlay.cpp, строка 32 · function

```
IOnlineStoreV2Ptr FOnlineSubsystemGooglePlay::GetStoreV2Interface() const
```

AST · строки 32–35

```
34 Возвращает StoreV2Interface
```

<a id="sym-536965"></a>

## FOnlineSubsystemGooglePlay::GetPurchaseInterface

Plugins/Online/Android/OnlineSubsystemGooglePlay/Source/Private/OnlineSubsystemGooglePlay.cpp, строка 37 · function

```
IOnlinePurchasePtr FOnlineSubsystemGooglePlay::GetPurchaseInterface() const
```

AST · строки 37–40

```
39 Возвращает PurchaseInterface
```

<a id="sym-536966"></a>

## FOnlineSubsystemGooglePlay::GetSessionInterface

Plugins/Online/Android/OnlineSubsystemGooglePlay/Source/Private/OnlineSubsystemGooglePlay.cpp, строка 42 · function

```
IOnlineSessionPtr FOnlineSubsystemGooglePlay::GetSessionInterface() const
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 42–45

```
44 Возвращает nullptr
```

<a id="sym-536967"></a>

## FOnlineSubsystemGooglePlay::GetFriendsInterface

Plugins/Online/Android/OnlineSubsystemGooglePlay/Source/Private/OnlineSubsystemGooglePlay.cpp, строка 47 · function

```
IOnlineFriendsPtr FOnlineSubsystemGooglePlay::GetFriendsInterface() const
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 47–50

```
49 Возвращает nullptr
```

<a id="sym-536968"></a>

## FOnlineSubsystemGooglePlay::GetPartyInterface

Plugins/Online/Android/OnlineSubsystemGooglePlay/Source/Private/OnlineSubsystemGooglePlay.cpp, строка 52 · function

```
IOnlinePartyPtr FOnlineSubsystemGooglePlay::GetPartyInterface() const
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 52–55

```
54 Возвращает nullptr
```

<a id="sym-536969"></a>

## FOnlineSubsystemGooglePlay::GetGroupsInterface

Plugins/Online/Android/OnlineSubsystemGooglePlay/Source/Private/OnlineSubsystemGooglePlay.cpp, строка 57 · function

```
IOnlineGroupsPtr FOnlineSubsystemGooglePlay::GetGroupsInterface() const
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 57–60

```
59 Возвращает nullptr
```

<a id="sym-536970"></a>

## FOnlineSubsystemGooglePlay::GetSharedCloudInterface

Plugins/Online/Android/OnlineSubsystemGooglePlay/Source/Private/OnlineSubsystemGooglePlay.cpp, строка 62 · function

```
IOnlineSharedCloudPtr FOnlineSubsystemGooglePlay::GetSharedCloudInterface() const
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 62–65

```
64 Возвращает nullptr
```

<a id="sym-536971"></a>

## FOnlineSubsystemGooglePlay::GetUserCloudInterface

Plugins/Online/Android/OnlineSubsystemGooglePlay/Source/Private/OnlineSubsystemGooglePlay.cpp, строка 67 · function

```
IOnlineUserCloudPtr FOnlineSubsystemGooglePlay::GetUserCloudInterface() const
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 67–70

```
69 Возвращает nullptr
```

<a id="sym-536972"></a>

## FOnlineSubsystemGooglePlay::GetLeaderboardsInterface

Plugins/Online/Android/OnlineSubsystemGooglePlay/Source/Private/OnlineSubsystemGooglePlay.cpp, строка 72 · function

```
IOnlineLeaderboardsPtr FOnlineSubsystemGooglePlay::GetLeaderboardsInterface() const
```

AST · строки 72–75

```
74 Возвращает LeaderboardsInterface
```

<a id="sym-536973"></a>

## FOnlineSubsystemGooglePlay::GetVoiceInterface

Plugins/Online/Android/OnlineSubsystemGooglePlay/Source/Private/OnlineSubsystemGooglePlay.cpp, строка 77 · function

```
IOnlineVoicePtr FOnlineSubsystemGooglePlay::GetVoiceInterface() const
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 77–80

```
79 Возвращает nullptr
```

<a id="sym-536974"></a>

## FOnlineSubsystemGooglePlay::GetExternalUIInterface

Plugins/Online/Android/OnlineSubsystemGooglePlay/Source/Private/OnlineSubsystemGooglePlay.cpp, строка 82 · function

```
IOnlineExternalUIPtr FOnlineSubsystemGooglePlay::GetExternalUIInterface() const
```

AST · строки 82–85

```
84 Возвращает ExternalUIInterface
```

<a id="sym-536975"></a>

## FOnlineSubsystemGooglePlay::GetTimeInterface

Plugins/Online/Android/OnlineSubsystemGooglePlay/Source/Private/OnlineSubsystemGooglePlay.cpp, строка 87 · function

```
IOnlineTimePtr FOnlineSubsystemGooglePlay::GetTimeInterface() const
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 87–90

```
89 Возвращает nullptr
```

<a id="sym-536976"></a>

## FOnlineSubsystemGooglePlay::GetTitleFileInterface

Plugins/Online/Android/OnlineSubsystemGooglePlay/Source/Private/OnlineSubsystemGooglePlay.cpp, строка 92 · function

```
IOnlineTitleFilePtr FOnlineSubsystemGooglePlay::GetTitleFileInterface() const
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 92–95

```
94 Возвращает nullptr
```

<a id="sym-536977"></a>

## FOnlineSubsystemGooglePlay::GetEntitlementsInterface

Plugins/Online/Android/OnlineSubsystemGooglePlay/Source/Private/OnlineSubsystemGooglePlay.cpp, строка 97 · function

```
IOnlineEntitlementsPtr FOnlineSubsystemGooglePlay::GetEntitlementsInterface() const
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 97–100

```
99 Возвращает nullptr
```

<a id="sym-536978"></a>

## FOnlineSubsystemGooglePlay::GetAchievementsInterface

Plugins/Online/Android/OnlineSubsystemGooglePlay/Source/Private/OnlineSubsystemGooglePlay.cpp, строка 102 · function

```
IOnlineAchievementsPtr FOnlineSubsystemGooglePlay::GetAchievementsInterface() const
```

AST · строки 102–105

```
104 Возвращает AchievementsInterface
```

<a id="sym-536979"></a>

## FOnlineSubsystemGooglePlay::Init

Plugins/Online/Android/OnlineSubsystemGooglePlay/Source/Private/OnlineSubsystemGooglePlay.cpp, строка 107 · function

```
bool FOnlineSubsystemGooglePlay::Init()
```

AST · строки 107–129

```
109 Вызывает FPlatformMisc::LowLevelOutputDebugStringf(TEXT("FOnlineSubsystemGooglePlay::Init"))
111 Вызывает OnlineAsyncTaskThreadRunnable.Reset(new FOnlineAsyncTaskManagerGooglePlay)
112 Вызывает OnlineAsyncTaskThread.Reset(FRunnableThread::Create(OnlineAsyncTaskThreadRunnable.Get(), *FString::Printf(TEXT("OnlineAsyncTaskThread %s"), *InstanceName.ToString())))
114 Вызывает GooglePlayGamesWrapper.Init()
116 Записывает в IdentityInterface значение MakeShareable(new FOnlineIdentityGooglePlay(this))
117 Записывает в LeaderboardsInterface значение MakeShareable(new FOnlineLeaderboardsGooglePlay(this))
118 Записывает в AchievementsInterface значение MakeShareable(new FOnlineAchievementsGooglePlay(this))
119 Записывает в ExternalUIInterface значение MakeShareable(new FOnlineExternalUIGooglePlay(this))
121 Если (IsInAppPurchasingEnabled())
123   Записывает в StoreV2Interface значение MakeShareable(new FOnlineStoreGooglePlayV2(this))
124   Записывает в PurchaseInterface значение MakeShareable(new FOnlinePurchaseGooglePlay(this))
125   Вызывает PurchaseInterface->Init()
128 Возвращает true
```

<a id="sym-536980"></a>

## FOnlineSubsystemGooglePlay::Tick

Plugins/Online/Android/OnlineSubsystemGooglePlay/Source/Private/OnlineSubsystemGooglePlay.cpp, строка 131 · function

```
bool FOnlineSubsystemGooglePlay::Tick(float DeltaTime)
```

AST · строки 131–146

```
133 Вызывает QUICK_SCOPE_CYCLE_COUNTER(STAT_FOnlineSubsystemGooglePlay_Tick)
135 Если (!FOnlineSubsystemImpl::Tick(DeltaTime))
137   Возвращает false
140 Если (OnlineAsyncTaskThreadRunnable)
142   Вызывает OnlineAsyncTaskThreadRunnable->GameTick()
145 Возвращает true
```

<a id="sym-536981"></a>

## FOnlineSubsystemGooglePlay::Shutdown

Plugins/Online/Android/OnlineSubsystemGooglePlay/Source/Private/OnlineSubsystemGooglePlay.cpp, строка 149 · function

```
bool FOnlineSubsystemGooglePlay::Shutdown()
```

AST · строки 149–177

```
151 Вызывает UE_LOG_ONLINE(VeryVerbose, TEXT("FOnlineSubsystemGooglePlay::Shutdown()"))
153 Вызывает FOnlineSubsystemImpl::Shutdown()
155 Операция — #define DESTRUCT_INTERFACE(Interface) \ if (Interface.IsValid()) \ { \ ensure(Interface.IsUnique()); \ Interface = NULL; \ }
163 Вызывает DESTRUCT_INTERFACE(StoreV2Interface)
164 Вызывает DESTRUCT_INTERFACE(PurchaseInterface)
165 Вызывает DESTRUCT_INTERFACE(ExternalUIInterface)
166 Вызывает DESTRUCT_INTERFACE(AchievementsInterface)
167 Вызывает DESTRUCT_INTERFACE(LeaderboardsInterface)
168 Вызывает DESTRUCT_INTERFACE(IdentityInterface)
169 Операция — #undef DESTRUCT_INTERFACE
171 Вызывает GooglePlayGamesWrapper.Reset()
173 Вызывает OnlineAsyncTaskThread.Reset()
174 Вызывает OnlineAsyncTaskThreadRunnable.Reset()
176 Возвращает true
```

<a id="sym-536982"></a>

## FOnlineSubsystemGooglePlay::GetAppId

Plugins/Online/Android/OnlineSubsystemGooglePlay/Source/Private/OnlineSubsystemGooglePlay.cpp, строка 180 · function

```
FString FOnlineSubsystemGooglePlay::GetAppId() const
```

Возвращает результат TEXT с аргументами  "AndroidAppIDPlaceHolder" . Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 180–184

```
183 Возвращает TEXT( "AndroidAppIDPlaceHolder" )
```

<a id="sym-536983"></a>

## FOnlineSubsystemGooglePlay::Exec

Plugins/Online/Android/OnlineSubsystemGooglePlay/Source/Private/OnlineSubsystemGooglePlay.cpp, строка 187 · function

```
bool FOnlineSubsystemGooglePlay::Exec(UWorld * InWorld,const TCHAR * Cmd,FOutputDevice & Ar)
```

AST · строки 187–194

```
189 Если (FOnlineSubsystemImpl::Exec(InWorld, Cmd, Ar))
191   Возвращает true
193 Возвращает false
```

<a id="sym-536984"></a>

## FOnlineSubsystemGooglePlay::GetOnlineServiceName

Plugins/Online/Android/OnlineSubsystemGooglePlay/Source/Private/OnlineSubsystemGooglePlay.cpp, строка 196 · function

```
FText FOnlineSubsystemGooglePlay::GetOnlineServiceName() const
```

Возвращает результат NSLOCTEXT с аргументами "OnlineSubsystemGooglePlay", "OnlineServiceName", "Google Play". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 196–199

```
198 Возвращает NSLOCTEXT("OnlineSubsystemGooglePlay", "OnlineServiceName", "Google Play")
```

<a id="sym-536985"></a>

## FOnlineSubsystemGooglePlay::IsEnabled

Plugins/Online/Android/OnlineSubsystemGooglePlay/Source/Private/OnlineSubsystemGooglePlay.cpp, строка 201 · function

```
bool FOnlineSubsystemGooglePlay::IsEnabled() const
```

AST · строки 201–214

```
203 Объявляет — bool bEnabled = false;
206 Если (!GConfig->GetBool(TEXT("/Script/AndroidRuntimeSettings.AndroidRuntimeSettings"), TEXT("bEnableGooglePlaySupport"), bEnabled, GEngineIni))
208   Вызывает UE_LOG_ONLINE(Warning, TEXT("The [/Script/AndroidRuntimeSettings.AndroidRuntimeSettings]:bEnableGooglePlaySupport flag has not been set"))
211   Записывает в bEnabled значение FOnlineSubsystemImpl::IsEnabled()
213 Возвращает bEnabled
```

<a id="sym-536986"></a>

## FOnlineSubsystemGooglePlay::IsInAppPurchasingEnabled

Plugins/Online/Android/OnlineSubsystemGooglePlay/Source/Private/OnlineSubsystemGooglePlay.cpp, строка 216 · function

```
bool FOnlineSubsystemGooglePlay::IsInAppPurchasingEnabled()
```

AST · строки 216–223

```
218 Объявляет — bool bSupportsInAppPurchasing = false;
219 Вызывает GConfig->GetBool(TEXT("OnlineSubsystemGooglePlay.Store"), TEXT("bSupportsInAppPurchasing"), bSupportsInAppPurchasing, GEngineIni)
221 Вызывает FPlatformMisc::LowLevelOutputDebugStringf(TEXT("FOnlineSubsystemGooglePlay::IsInAppPurchasingEnabled %d"), bSupportsInAppPurchasing)
222 Возвращает bSupportsInAppPurchasing
```

<a id="sym-536987"></a>

## FOnlineSubsystemGooglePlay::QueueAsyncTask

Plugins/Online/Android/OnlineSubsystemGooglePlay/Source/Private/OnlineSubsystemGooglePlay.cpp, строка 225 · function

```
void FOnlineSubsystemGooglePlay::QueueAsyncTask(FOnlineAsyncTask * AsyncTask)
```

AST · строки 225–229

```
227 Вызывает check(OnlineAsyncTaskThreadRunnable)
228 Вызывает OnlineAsyncTaskThreadRunnable->AddToInQueue(AsyncTask)
```

<a id="sym-536988"></a>

## IMPLEMENT_MODULE

Plugins/Online/Android/OnlineSubsystemGooglePlay/Source/Private/OnlineSubsystemGooglePlayModule.cpp, строка 6 · prototype

```
IMPLEMENT_MODULE(FOnlineSubsystemGooglePlayModule,OnlineSubsystemGooglePlay)
```

[Одноимённые определения макроса](macros.md#macro-656)

<a id="sym-536989"></a>

## FOnlineFactoryGooglePlay::DestroySubsystem

Plugins/Online/Android/OnlineSubsystemGooglePlay/Source/Private/OnlineSubsystemGooglePlayModule.cpp, строка 19 · function

```
void FOnlineFactoryGooglePlay::DestroySubsystem()
```

AST · строки 19–26

```
21 Если (GooglePlaySingleton.IsValid())
23   Вызывает GooglePlaySingleton->Shutdown()
24   Записывает в GooglePlaySingleton значение NULL
```

<a id="sym-536990"></a>

## FOnlineFactoryGooglePlay::FOnlineFactoryGooglePlay

Plugins/Online/Android/OnlineSubsystemGooglePlay/Source/Private/OnlineSubsystemGooglePlayModule.cpp, строка 30 · function

```
FOnlineFactoryGooglePlay::FOnlineFactoryGooglePlay()
```

AST · строки 30–30

```
30 Пустое тело функции.
```

<a id="sym-536991"></a>

## FOnlineFactoryGooglePlay::~FOnlineFactoryGooglePlay

Plugins/Online/Android/OnlineSubsystemGooglePlay/Source/Private/OnlineSubsystemGooglePlayModule.cpp, строка 31 · function

```
FOnlineFactoryGooglePlay::~FOnlineFactoryGooglePlay()
```

Передаёт управление DestroySubsystem без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 31–34

```
33 Вызывает DestroySubsystem()
```

<a id="sym-536992"></a>

## FOnlineFactoryGooglePlay::CreateSubsystem

Plugins/Online/Android/OnlineSubsystemGooglePlay/Source/Private/OnlineSubsystemGooglePlayModule.cpp, строка 36 · function

```
IOnlineSubsystemPtr FOnlineFactoryGooglePlay::CreateSubsystem(FName InstanceName)
```

AST · строки 36–60

```
38 Если (!GooglePlaySingleton.IsValid())
40   Записывает в GooglePlaySingleton значение MakeShared<FOnlineSubsystemGooglePlay, ESPMode::ThreadSafe>(InstanceName)
41   Если (GooglePlaySingleton->IsEnabled())
43     Если (!GooglePlaySingleton->Init())
45       Вызывает UE_LOG_ONLINE(Warning, TEXT("FOnlineSubsystemGooglePlayModule failed to initialize!"))
46       Вызывает DestroySubsystem()
49   Иначе
51     Вызывает UE_LOG_ONLINE(Warning, TEXT("FOnlineSubsystemGooglePlayModule was disabled"))
52     Вызывает DestroySubsystem()
55   Возвращает GooglePlaySingleton
58 Вызывает UE_LOG_ONLINE(Warning, TEXT("Can't create more than one instance of a Google Play online subsystem!"))
59 Возвращает NULL
```

<a id="sym-536993"></a>

## FOnlineSubsystemGooglePlayModule::StartupModule

Plugins/Online/Android/OnlineSubsystemGooglePlay/Source/Private/OnlineSubsystemGooglePlayModule.cpp, строка 66 · function

```
void FOnlineSubsystemGooglePlayModule::StartupModule()
```

AST · строки 66–74

```
68 Вызывает UE_LOG_ONLINE(Display, TEXT("OnlineSubsystemGooglePlayModule::StartupModule()"))
70 Записывает в GooglePlayFactory значение new FOnlineFactoryGooglePlay()
72 Объявляет — FOnlineSubsystemModule& OSS = FModuleManager::GetModuleChecked<FOnlineSubsystemModule>("OnlineSubsystem");
73 Вызывает OSS.RegisterPlatformService(GOOGLEPLAY_SUBSYSTEM, GooglePlayFactory)
```

<a id="sym-536994"></a>

## FOnlineSubsystemGooglePlayModule::ShutdownModule

Plugins/Online/Android/OnlineSubsystemGooglePlay/Source/Private/OnlineSubsystemGooglePlayModule.cpp, строка 77 · function

```
void FOnlineSubsystemGooglePlayModule::ShutdownModule()
```

AST · строки 77–83

```
79 Вызывает UE_LOG_ONLINE(Display, TEXT("FOnlineSubsystemGooglePlayModule::ShutdownModule()"))
81 Операция — delete GooglePlayFactory
82 Записывает в GooglePlayFactory значение nullptr
```

<a id="sym-536995"></a>

## FGoogleTransactionData::FGoogleTransactionData

Plugins/Online/Android/OnlineSubsystemGooglePlay/Source/Public/OnlinePurchaseGooglePlay.h, строка 18 · prototype

```
FGoogleTransactionData::FGoogleTransactionData(const TArray<FString> & InOfferIds,const FString & InPurchaseToken,const FString & InReceiptData,const FString & InSignature,EGooglePlayPurchaseState InPurchaseState)
```

[Разбор связанной реализации](symbols-0537.md#sym-536888)

<a id="sym-536996"></a>

## FGoogleTransactionData::ToDebugString

Plugins/Online/Android/OnlineSubsystemGooglePlay/Source/Public/OnlinePurchaseGooglePlay.h, строка 21 · prototype

```
FString FGoogleTransactionData::ToDebugString() const
```

[Разбор связанной реализации](symbols-0537.md#sym-536889)

Комментарий исходника

```
@return a string that prints useful debug information about this transaction
```

<a id="sym-536997"></a>

## FGoogleTransactionData::GetOfferId

Plugins/Online/Android/OnlineSubsystemGooglePlay/Source/Public/OnlinePurchaseGooglePlay.h, строка 23 · function

```
const FString & FGoogleTransactionData::GetOfferId() const
```

Возвращает результат индексирования OfferIds значением 0. Проверка допустимости индекса внутри оператора [] зависит от типа OfferIds.

Границы Ctags · строки 23–23

```
23 Возвращает OfferIds[0]
```

<a id="sym-536998"></a>

## FGoogleTransactionData::GetOfferIds

Plugins/Online/Android/OnlineSubsystemGooglePlay/Source/Public/OnlinePurchaseGooglePlay.h, строка 25 · function

```
const TArray<FString> & FGoogleTransactionData::GetOfferIds() const
```

Границы Ctags · строки 25–25

```
25 Возвращает OfferIds
```

<a id="sym-536999"></a>

## FGoogleTransactionData::GetCombinedReceiptData

Plugins/Online/Android/OnlineSubsystemGooglePlay/Source/Public/OnlinePurchaseGooglePlay.h, строка 27 · function

```
FString FGoogleTransactionData::GetCombinedReceiptData() const
```

Возвращает результат CombinedTransactionData.ToJson без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 27–27

```
27 Возвращает CombinedTransactionData.ToJson()
```

<a id="sym-537000"></a>

## FGoogleTransactionData::GetReceiptData

Plugins/Online/Android/OnlineSubsystemGooglePlay/Source/Public/OnlinePurchaseGooglePlay.h, строка 29 · function

```
const FString & FGoogleTransactionData::GetReceiptData() const
```

Границы Ctags · строки 29–29

```
29 Возвращает CombinedTransactionData.ReceiptData
```

