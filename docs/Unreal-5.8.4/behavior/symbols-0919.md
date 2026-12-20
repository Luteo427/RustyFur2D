# Записи 918001–919000

[По модулям](README.md) · [Предыдущий том](symbols-0918.md) · [Следующий том](symbols-0920.md)

<a id="sym-918001"></a>

## XGEController::AvoidUsingLocalMachine

Plugins/XGEController/Source/Private/XGEControllerModule.cpp, строка 97 · function

```
bool XGEController::AvoidUsingLocalMachine()
```

AST · строки 97–111

```
99 Выбор ветви — switch (XGEControllerVariables::AvoidUsingLocalMachine)
101   Ветка 0
102     Возвращает false
103   Ветка 2
104     Возвращает true
105   Ветка default
106     Выходит из ближайшего цикла или switch — break;
109 Объявляет — static bool bForceUsingLocalMachine = !FPlatformMisc::GetEnvironmentVariable(TEXT("UE-XGEControllerForceUsingLocalMachine")).IsEmpty();
110 Возвращает !bForceUsingLocalMachine && !GIsBuildMachine && !IsRunningCommandlet()
```

<a id="sym-918002"></a>

## FXGEControllerModule::FXGEControllerModule

Plugins/XGEController/Source/Private/XGEControllerModule.cpp, строка 114 · function

```
FXGEControllerModule::FXGEControllerModule()
```

AST · строки 114–126

```
115 Инициализирует — : bSupported(false) , bModuleInitialized(false) , bControllerInitialized(false) , ControlWorkerDirectory(FPaths::ConvertRelativePathToFull(GetControlWorkerBinariesPath())) , RootWorkingDirectory(FString::Printf(TEXT("%sUnrealXGEWorkingDir/"), FPlatformProcess::UserTempDir())) , WorkingDirectory(RootWorkingDirectory + FGuid::NewGuid().ToString(EGuidFormats::Digits)) , PipeName(FString::Printf(TEXT("UnrealEngine-XGE-%s"), *FGuid::NewGuid().ToString(EGuidFormats::Digits))) , TasksCS(new FCriticalSection) , bShutdown(false) , bRestartWorker(false) , LastEventTime(0)
126 Пустое тело функции.
```

<a id="sym-918003"></a>

## FXGEControllerModule::~FXGEControllerModule

Plugins/XGEController/Source/Private/XGEControllerModule.cpp, строка 128 · function

```
FXGEControllerModule::~FXGEControllerModule()
```

AST · строки 128–135

```
130 Если (TasksCS)
132   Операция — delete TasksCS
133   Записывает в TasksCS значение nullptr
```

<a id="sym-918004"></a>

## FXGEControllerModule::IsSupported

Plugins/XGEController/Source/Private/XGEControllerModule.cpp, строка 137 · function

```
bool FXGEControllerModule::IsSupported()
```

AST · строки 137–285

```
139 Если (bControllerInitialized)
141   Возвращает bSupported
144 Ветка препроцессора — #if PLATFORM_WINDOWS
146   Если (!FPlatformProcess::SupportsMultithreading())
148     Возвращает false
153   Если (FParse::Param(FCommandLine::Get(), TEXT("xgecontroller")))
155     Записывает в XGEControllerVariables::Enabled значение 1
157   Если (FParse::Param(FCommandLine::Get(), TEXT("noxgecontroller")) || FParse::Param(FCommandLine::Get(), TEXT("noxgeshadercompile")) || FParse::Param(FCommandLine::Get(), TEXT("noshaderworker")))
161     Записывает в XGEControllerVariables::Enabled значение 0
165   Если (XGEControllerVariables::Enabled == 1)
168     Объявляет — FString RegistryPathString;
170     Если (!FWindowsPlatformMisc::QueryRegKey(HKEY_LOCAL_MACHINE, TEXT("SOFTWARE\\Xoreax\\IncrediBuild\\Builder"), TEXT("Folder"), RegistryPathString))
172       Вызывает FWindowsPlatformMisc::QueryRegKey(HKEY_LOCAL_MACHINE, TEXT("SOFTWARE\\WOW6432Node\\Xoreax\\IncrediBuild\\Builder"), TEXT("Folder"), RegistryPathString)
175     Если (!RegistryPathString.IsEmpty())
177       Записывает в RegistryPathString значение FPaths::Combine(RegistryPathString, TEXT("xgConsole.exe"))
181     Объявляет — FString PathString;
183     Объявляет — FString EnvString = FPlatformMisc::GetEnvironmentVariable(TEXT("Path"));
184     Объявляет — int32 PathStart = EnvString.Find(TEXT("Xoreax\\IncrediBuild"), ESearchCase::IgnoreCase, ESearchDir::FromStart);
185     Если (PathStart != INDEX_NONE)
188       Записывает в PathStart значение EnvString.Find(TEXT(";"), ESearchCase::CaseSensitive, ESearchDir::FromEnd, PathStart) + 1
189       Объявляет — int32 PathEnd = EnvString.Find(TEXT(";"), ESearchCase::CaseSensitive, ESearchDir::FromStart, PathStart);
190       Если (PathEnd == INDEX_NONE)
192         Записывает в PathEnd значение EnvString.Len()
195       Объявляет — FString Directory = EnvString.Mid(PathStart, PathEnd - PathStart);
196       Записывает в PathString значение FPaths::Combine(Directory, TEXT("xgConsole.exe"))
201     Объявляет — const FString Paths[] = { *RegistryPathString, TEXT("C:\\Program Files\\Xoreax\\IncrediBuild\\xgConsole.exe"), TEXT("C:\\Program Files (x86)\\Xoreax\\IncrediBuild\\xgConsole.exe"), *PathString };
209     Объявляет — IPlatformFile& PlatformFile = FPlatformFileManager::Get().GetPlatformFile();
211     Объявляет — bool bFound = false;
212     Перебор — for (const FString& Path : Paths)
214       Если (!Path.IsEmpty() && PlatformFile.FileExists(*Path))
216         Записывает в bFound значение true
217         Записывает в XGConsolePath значение Path
218         Выходит из ближайшего цикла или switch — break;
222     Если (!bFound)
224       Вызывает UE_LOGF(LogXGEController, Log, "Cannot use XGE Controller as Incredibuild is not installed on this machine.")
225       Записывает в XGEControllerVariables::Enabled значение 0
227     Иначе
231       Объявляет — int32 Version = 0;
233       Объявляет — HKEY RegistryKey;
234       Если (RegOpenKeyEx(HKEY_LOCAL_MACHINE, TEXT("SOFTWARE\\Xoreax\\IncrediBuild\\Builder"), 0, KEY_READ, &RegistryKey) == ERROR_SUCCESS || RegOpenKeyEx(HKEY_LOCAL_MACHINE, TEXT("SOFTWARE\\WOW6432Node\\Xoreax\\IncrediBuild\\Builder"), 0, KEY_READ, &RegistryKey) == ERROR_SUCCESS)
237         Объявляет — DWORD Type;
238         Объявляет — BYTE Buffer[512] = {};
239         Объявляет — DWORD Size = sizeof(Buffer);
240         Если (RegQueryValueEx(RegistryKey, TEXT("Version"), nullptr, &Type, Buffer, &Size) == ERROR_SUCCESS)
242           Если (Type == REG_SZ && Size > 0 && FCString::IsNumeric((TCHAR*)Buffer))
244             Записывает в Version значение FCString::Atoi((TCHAR*)Buffer)
248         Вызывает RegCloseKey(RegistryKey)
251       Если (Version == 0)
253         Вызывает UE_LOGF(LogXGEController, Display, "Cannot determine XGE version. XGE Shader compilation with the interception interface may fail [%ls].", *XGConsolePath)
255       Иначе
255         Если (Version < 1002867)
257           Вызывает UE_LOGF(LogXGEController, Display, "XGE version 8.01 (build 1867) or higher is required for XGE shader compilation with the interception interface [%ls].", *XGConsolePath)
258           Записывает в XGEControllerVariables::Enabled значение 0
262       Объявляет — const TCHAR* XGEBuildServiceExecutableName = TEXT("BuildService.exe");
263       Если (!FPlatformProcess::IsApplicationRunning(XGEBuildServiceExecutableName))
265         Вызывает UE_LOGF(LogXGEController, Display, "XGE's background service (%ls) is not running - service is likely disabled on this machine [%ls].", XGEBuildServiceExecutableName, *XGConsolePath)
266         Записывает в XGEControllerVariables::Enabled значение 0
269       Если (!PlatformFile.FileExists(*GetControlWorkerExePath()))
271         Вызывает UE_LOGF(LogXGEController, Display, "XGEControlWorker.exe does not exist, XGE may be disabled in your Build Configuration, cannot use XGE [%ls].", *XGConsolePath)
272         Записывает в XGEControllerVariables::Enabled значение 0
277   Возвращает (bSupported = (XGEControllerVariables::Enabled == 1))
279   Ветка препроцессора — #else
282     Возвращает false
```

<a id="sym-918005"></a>

## FXGEControllerModule::CleanWorkingDirectory

Plugins/XGEController/Source/Private/XGEControllerModule.cpp, строка 287 · function

```
void FXGEControllerModule::CleanWorkingDirectory()
```

AST · строки 287–296

```
291 Если (FPlatformProcess::IsFirstInstance() && !FParse::Param(FCommandLine::Get(), TEXT("Multiprocess")))
293   Вызывает UE_LOGF(LogXGEController, Log, "Cleaning working directory: %ls", *RootWorkingDirectory)
294   Вызывает IFileManager::Get().DeleteDirectory(*RootWorkingDirectory, false, true)
```

<a id="sym-918006"></a>

## FXGEControllerModule::StartupModule

Plugins/XGEController/Source/Private/XGEControllerModule.cpp, строка 298 · function

```
void FXGEControllerModule::StartupModule()
```

AST · строки 298–305

```
300 Вызывает check(!bModuleInitialized)
302 Вызывает IModularFeatures::Get().RegisterModularFeature(GetModularFeatureType(), this)
304 Записывает в bModuleInitialized значение true
```

<a id="sym-918007"></a>

## FXGEControllerModule::ShutdownModule

Plugins/XGEController/Source/Private/XGEControllerModule.cpp, строка 307 · function

```
void FXGEControllerModule::ShutdownModule()
```

AST · строки 307–351

```
309 Вызывает check(bModuleInitialized)
311 Вызывает IModularFeatures::Get().UnregisterModularFeature(GetModularFeatureType(), this)
313 Если (IsSupported())
315   Записывает в bShutdown значение true
317   Если (bControllerInitialized)
319     Вызывает WriteOutThreadEvent->Trigger()
322     Если (WriteOutThreadFuture.IsValid())
324       Вызывает WriteOutThreadFuture.Wait()
325       Записывает в WriteOutThreadFuture значение TFuture<void>()
330   Цикл — for (auto Iter = DispatchedTasks.CreateIterator(); Iter; ++Iter)
332     Объявляет — FDistributedBuildTask* Task = Iter.Value();
333     Вызывает Task->Cancel()
334     Операция — delete Task
337   Объявляет — FDistributedBuildTask* Task;
338   Цикл с условием — while (PendingTasks.Dequeue(Task))
340     Вызывает Task->Cancel()
341     Операция — delete Task
344   Вызывает PendingTasks.Empty()
345   Вызывает DispatchedTasks.Empty()
348 Вызывает CleanWorkingDirectory()
349 Записывает в bModuleInitialized значение false
350 Записывает в bControllerInitialized значение false
```

<a id="sym-918008"></a>

## FXGEControllerModule::InitializeController

Plugins/XGEController/Source/Private/XGEControllerModule.cpp, строка 353 · function

```
void FXGEControllerModule::InitializeController()
```

AST · строки 353–371

```
355 Если (ensureAlwaysMsgf(!bControllerInitialized, TEXT("Multiple initialization of the XGE controller!")))
357   Вызывает CleanWorkingDirectory()
358   Записывает в bShutdown значение false
360   Если (IsSupported())
362     Записывает в WriteOutThreadFuture значение Async(EAsyncExecution::Thread, [this]() { WriteOutThreadProc(); })
363     Записывает в bControllerInitialized значение true
365     Вызывает UE_LOGF(LogXGEController, Display, "Initialized XGE controller. XGE tasks will %lsbe spawned on this machine.", XGEController::AvoidUsingLocalMachine() ? TEXT("not ") : TEXT("") )
```

<a id="sym-918009"></a>

## FXGEControllerModule::InitializeController::__anon0303f9b60202

Plugins/XGEController/Source/Private/XGEControllerModule.cpp, строка 362 · function

```
FXGEControllerModule::InitializeController::__anon0303f9b60202()
```

Лямбда AST · строки 362–362

```
362 Захват лямбды — [this]
362 Вызывает WriteOutThreadProc()
```

<a id="sym-918010"></a>

## FXGEControllerModule::SupportsLocalWorkers

Plugins/XGEController/Source/Private/XGEControllerModule.cpp, строка 373 · function

```
bool FXGEControllerModule::SupportsLocalWorkers()
```

AST · строки 373–378

```
376 Объявляет — const bool bAvoidLocalWorkers = XGEController::AvoidUsingLocalMachine();
377 Возвращает !bAvoidLocalWorkers
```

<a id="sym-918011"></a>

## FXGEControllerModule::WriteOutThreadProc

Plugins/XGEController/Source/Private/XGEControllerModule.cpp, строка 380 · function

```
void FXGEControllerModule::WriteOutThreadProc()
```

AST · строки 380–546

```
382 Тело цикла — do
384   Записывает в bRestartWorker значение false
386   Цикл с условием — while (!AreTasksPending() && !bShutdown)
388     Вызывает UE_LOGF(LogXGEController, Verbose, "Waiting for new tasks.")
389     Вызывает WriteOutThreadEvent->Wait()
392   Если (bShutdown)
394     Вызывает UE_LOGF(LogXGEController, Verbose, "Shutting down communication with the XGE controller.")
395     Завершает вызов без значения
400   Объявляет — FString XGConsoleArgs = FString::Printf(TEXT("/VIRTUALIZEDIRECTX /allowremote=\"%s\" %s /allowintercept=\"%s\" /title=\"Unreal Engine XGE Tasks\" /monitordirs=\"%s\" /command=\"%s -xgecontroller %s\""), XGE_INTERCEPT_EXE_NAMES, (XGEController::AvoidUsingLocalMachine() && (IsRunningCommandlet() || !GShaderCompilingManager->IgnoreAllThrottling())) ? TEXT("/avoidlocal=ON") : TEXT(""), XGE_CONTROL_WORKER_NAME, *WorkingDirectory, XGE_CONTROL_WORKER_FILENAME, *PipeName);
409   Если (!OutputNamedPipe.Create(FString::Printf(TEXT("\\\\.\\pipe\\%s-A"), *PipeName), true, false))
411     Вызывает UE_LOGF(LogXGEController, Fatal, "Failed to create the output XGE named pipe.")
414   Объявляет — const int32 PriorityModifier = 0;
416   Объявляет — uint32 XGConsoleProcID = 0;
417   Вызывает UE_LOGF(LogXGEController, Verbose, "Launching xgConsole")
418   Записывает в BuildProcessHandle значение FPlatformProcess::CreateProc(*XGConsolePath, *XGConsoleArgs, false, false, true, &XGConsoleProcID, PriorityModifier, *ControlWorkerDirectory, nullptr)
419   Если (!BuildProcessHandle.IsValid())
421     Вызывает UE_LOGF(LogXGEController, Fatal, "Failed to launch the XGE control worker process.")
426   Объявляет — uint32 BuildMonitorProcessID;
427   Вызывает UE_LOGF(LogXGEController, Verbose, "Launching XGEController to fan out tasks")
428   Объявляет — FString XGMonitorArgs = FString::Printf(TEXT("-xgemonitor %d %d"), FPlatformProcess::GetCurrentProcessId(), XGConsoleProcID);
429   Объявляет — FProcHandle BuildMonitorHandle = FPlatformProcess::CreateProc(*GetControlWorkerExePath(), *XGMonitorArgs, true, false, false, &BuildMonitorProcessID, PriorityModifier, nullptr, nullptr);
430   Вызывает FPlatformProcess::CloseProc(BuildMonitorHandle)
433   Если (!OutputNamedPipe.OpenConnection())
435     Вызывает UE_LOGF(LogXGEController, Fatal, "Failed to open a connection on the output XGE named pipe.")
439   Если (!InputNamedPipe.Create(FString::Printf(TEXT("\\\\.\\pipe\\%s-B"), *PipeName), false, false))
441     Вызывает UE_LOGF(LogXGEController, Fatal, "Failed to connect the input XGE named pipe.")
445   Если (!OutputNamedPipe.WriteBytes(sizeof(XGConsoleProcID), &XGConsoleProcID))
447     Вызывает UE_LOGF(LogXGEController, Fatal, "Failed to pass xgConsole process ID to XGE control worker.")
450   Записывает в LastEventTime значение FPlatformTime::Cycles()
453   Записывает в ReadBackThreadFuture значение Async(EAsyncExecution::Thread, [this]() { ReadBackThreadProc(); })
456   Объявляет — TArray<uint8> WriteBuffer;
457   Цикл с условием — while (true)
459     Вызывает WriteBuffer.Reset()
462     Цикл с условием — while (!bShutdown && !bRestartWorker && !AreTasksPending())
464       Объявляет — uint32 LastTime = (uint32)FPlatformAtomics::InterlockedAdd(reinterpret_cast<volatile int32*>(&LastEventTime), 0);
465       Объявляет — float ElapsedSeconds = (FPlatformTime::Cycles() - LastTime) * FPlatformTime::GetSecondsPerCycle();
466       Объявляет — float SecondsToWait = XGEControllerVariables::Timeout - ElapsedSeconds;
468       Если (!WriteOutThreadEvent->Wait(FMath::CeilToInt(SecondsToWait * 1000.0f)) && !AreTasksDispatchedOrPending())
471         Записывает в bRestartWorker значение true
472         Выходит из ближайшего цикла или switch — break;
476     Если (bShutdown || bRestartWorker)
477       Выходит из ближайшего цикла или switch — break;
480     Объявляет — FDistributedBuildTask* Task = nullptr;
482     Объявляет — FScopeLock Lock(TasksCS);
483     Вызывает PendingTasks.Dequeue(Task)
486     Если (Task)
488       Вызывает WriteBuffer.Reset()
489       Вызывает WriteBuffer.AddUninitialized(sizeof(uint32))
491       Объявляет — FMemoryWriter Writer(WriteBuffer, false, true);
493       Операция — Writer << Task->ID
494       Операция — Writer << Task->CommandData.Command
497       Объявляет — FString WorkerParameters = FString::Printf(TEXT("-xge_int %s"), *Task->CommandData.ExtraCommandArgs);
499       Операция — Writer << WorkerParameters
500       Записывает в *reinterpret_cast<uint32*>(WriteBuffer.GetData()) значение WriteBuffer.Num() - sizeof(uint32)
504       Объявляет — FScopeLock Lock(TasksCS);
505       Вызывает DispatchedTasks.Add(Task->ID, Task)
508       Если (!OutputNamedPipe.WriteBytes(WriteBuffer.Num(), WriteBuffer.GetData()))
512         Записывает в bRestartWorker значение true
516       Вызывает FPlatformAtomics::InterlockedExchange(reinterpret_cast<volatile int32*>(&LastEventTime), FPlatformTime::Cycles())
521   Вызывает OutputNamedPipe.Destroy()
524   Если (ReadBackThreadFuture.IsValid())
526     Вызывает ReadBackThreadFuture.Wait()
527     Записывает в ReadBackThreadFuture значение TFuture<void>()
531   Если (BuildProcessHandle.IsValid())
533     Если (FPlatformProcess::IsProcRunning(BuildProcessHandle))
534       Вызывает FPlatformProcess::WaitForProc(BuildProcessHandle)
536     Вызывает FPlatformProcess::CloseProc(BuildProcessHandle)
540   Цикл — for (auto Iter = DispatchedTasks.CreateIterator(); Iter; ++Iter)
541     Вызывает PendingTasks.Enqueue(Iter.Value())
543   Вызывает DispatchedTasks.Reset()
382 Условие продолжения — (!bShutdown)
```

<a id="sym-918012"></a>

## FXGEControllerModule::WriteOutThreadProc::__anon0303f9b60302

Plugins/XGEController/Source/Private/XGEControllerModule.cpp, строка 453 · function

```
FXGEControllerModule::WriteOutThreadProc::__anon0303f9b60302()
```

Лямбда AST · строки 453–453

```
453 Захват лямбды — [this]
453 Вызывает ReadBackThreadProc()
```

<a id="sym-918013"></a>

## FXGEControllerModule::ReadBackThreadProc

Plugins/XGEController/Source/Private/XGEControllerModule.cpp, строка 548 · function

```
void FXGEControllerModule::ReadBackThreadProc()
```

AST · строки 548–580

```
550 Цикл с условием — while (!bShutdown && !bRestartWorker)
552   Объявляет — FTaskResponse CompletedTaskResponse;
553   Если (!InputNamedPipe.ReadBytes(sizeof(CompletedTaskResponse), &CompletedTaskResponse))
557     Записывает в bRestartWorker значение true
559   Иначе
562     Вызывает FPlatformAtomics::InterlockedExchange(reinterpret_cast<volatile int32*>(&LastEventTime), FPlatformTime::Cycles())
566     Объявляет — FDistributedBuildTask* Task;
568     Объявляет — FScopeLock Lock(TasksCS);
569     Записывает в Task значение DispatchedTasks.FindAndRemoveChecked(CompletedTaskResponse.ID)
572     Вызывает Task->Finalize(CompletedTaskResponse.ReturnCode)
573     Операция — delete Task
576   Вызывает WriteOutThreadEvent->Trigger()
579 Вызывает InputNamedPipe.Destroy()
```

<a id="sym-918014"></a>

## FXGEControllerModule::CreateUniqueFilePath

Plugins/XGEController/Source/Private/XGEControllerModule.cpp, строка 582 · function

```
FString FXGEControllerModule::CreateUniqueFilePath()
```

AST · строки 582–586

```
584 Вызывает check(bSupported)
585 Возвращает FString::Printf(TEXT("%s/%d-xge"), *WorkingDirectory, NextFileID.Increment())
```

<a id="sym-918015"></a>

## FXGEControllerModule::EnqueueTask

Plugins/XGEController/Source/Private/XGEControllerModule.cpp, строка 588 · function

```
TFuture<FDistributedBuildTaskResult> FXGEControllerModule::EnqueueTask(const FTaskCommandData & CommandData)
```

AST · строки 588–605

```
590 Вызывает check(bSupported)
592 Объявляет — TPromise<FDistributedBuildTaskResult> Promise;
593 Объявляет — TFuture<FDistributedBuildTaskResult> Future = Promise.GetFuture();
596 Объявляет — FDistributedBuildTask* Task = new FDistributedBuildTask(NextTaskID.Increment(), CommandData, MoveTemp(Promise));
598 Объявляет — FScopeLock Lock(TasksCS);
599 Вызывает PendingTasks.Enqueue(Task)
602 Вызывает WriteOutThreadEvent->Trigger()
604 Возвращает MoveTemp(Future)
```

<a id="sym-918016"></a>

## FXGEControllerModule::Get

Plugins/XGEController/Source/Private/XGEControllerModule.cpp, строка 607 · function

```
FXGEControllerModule & FXGEControllerModule::Get()
```

Границы Ctags · строки 607–610

```
609 Возвращает FModuleManager::LoadModuleChecked<FXGEControllerModule>(TEXT("XGEController"))
```

<a id="sym-918017"></a>

## IMPLEMENT_MODULE

Plugins/XGEController/Source/Private/XGEControllerModule.cpp, строка 612 · prototype

```
IMPLEMENT_MODULE(FXGEControllerModule,XGEController)
```

[Одноимённые определения макроса](macros.md#macro-656)

<a id="sym-918018"></a>

## FXGEControllerModule::AreTasksPending

Plugins/XGEController/Source/Public/XGEControllerModule.h, строка 50 · function

```
bool FXGEControllerModule::AreTasksPending()
```

AST · строки 50–54

```
52 Объявляет — FScopeLock Lock(TasksCS);
53 Возвращает !PendingTasks.IsEmpty()
```

<a id="sym-918019"></a>

## FXGEControllerModule::AreTasksDispatchedOrPending

Plugins/XGEController/Source/Public/XGEControllerModule.h, строка 56 · function

```
bool FXGEControllerModule::AreTasksDispatchedOrPending()
```

AST · строки 56–60

```
58 Объявляет — FScopeLock Lock(TasksCS);
59 Возвращает DispatchedTasks.Num() > 0 || !PendingTasks.IsEmpty()
```

<a id="sym-918020"></a>

## FXGEControllerModule::FXGEControllerModule

Plugins/XGEController/Source/Public/XGEControllerModule.h, строка 63 · prototype

```
FXGEControllerModule::FXGEControllerModule()
```

[Разбор связанной реализации](symbols-0919.md#sym-918002)

<a id="sym-918021"></a>

## FXGEControllerModule::~FXGEControllerModule

Plugins/XGEController/Source/Public/XGEControllerModule.h, строка 64 · prototype

```
FXGEControllerModule::~FXGEControllerModule()
```

[Разбор связанной реализации](symbols-0919.md#sym-918003)

<a id="sym-918022"></a>

## FXGEControllerModule::StartupModule

Plugins/XGEController/Source/Public/XGEControllerModule.h, строка 66 · prototype

```
void FXGEControllerModule::StartupModule()
```

[Разбор связанной реализации](symbols-0919.md#sym-918006)

<a id="sym-918023"></a>

## FXGEControllerModule::ShutdownModule

Plugins/XGEController/Source/Public/XGEControllerModule.h, строка 67 · prototype

```
void FXGEControllerModule::ShutdownModule()
```

[Разбор связанной реализации](symbols-0919.md#sym-918007)

<a id="sym-918024"></a>

## FXGEControllerModule::InitializeController

Plugins/XGEController/Source/Public/XGEControllerModule.h, строка 69 · prototype

```
void FXGEControllerModule::InitializeController()
```

[Разбор связанной реализации](symbols-0919.md#sym-918008)

<a id="sym-918025"></a>

## FXGEControllerModule::SupportsLocalWorkers

Plugins/XGEController/Source/Public/XGEControllerModule.h, строка 70 · prototype

```
bool FXGEControllerModule::SupportsLocalWorkers()
```

[Разбор связанной реализации](symbols-0919.md#sym-918010)

<a id="sym-918026"></a>

## FXGEControllerModule::GetName

Plugins/XGEController/Source/Public/XGEControllerModule.h, строка 72 · function

```
const FString FXGEControllerModule::GetName()
```

Возвращает результат FString с аргументами "XGE Controller". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 72–72

```
72 Возвращает FString("XGE Controller")
```

<a id="sym-918027"></a>

## FXGEControllerModule::IsSupported

Plugins/XGEController/Source/Public/XGEControllerModule.h, строка 74 · prototype

```
bool FXGEControllerModule::IsSupported()
```

[Разбор связанной реализации](symbols-0919.md#sym-918004)

<a id="sym-918028"></a>

## FXGEControllerModule::CreateUniqueFilePath

Plugins/XGEController/Source/Public/XGEControllerModule.h, строка 76 · prototype

```
FString FXGEControllerModule::CreateUniqueFilePath()
```

[Разбор связанной реализации](symbols-0919.md#sym-918014)

<a id="sym-918029"></a>

## FXGEControllerModule::EnqueueTask

Plugins/XGEController/Source/Public/XGEControllerModule.h, строка 77 · prototype

```
TFuture<FDistributedBuildTaskResult> FXGEControllerModule::EnqueueTask(const FTaskCommandData & CommandData)
```

[Разбор связанной реализации](symbols-0919.md#sym-918015)

<a id="sym-918030"></a>

## FXGEControllerModule::Get

Plugins/XGEController/Source/Public/XGEControllerModule.h, строка 79 · prototype

```
FXGEControllerModule & FXGEControllerModule::Get()
```

[Разбор связанной реализации](symbols-0919.md#sym-918016)

<a id="sym-918031"></a>

## FXGEControllerModule::WriteOutThreadProc

Plugins/XGEController/Source/Public/XGEControllerModule.h, строка 81 · prototype

```
void FXGEControllerModule::WriteOutThreadProc()
```

[Разбор связанной реализации](symbols-0919.md#sym-918011)

<a id="sym-918032"></a>

## FXGEControllerModule::ReadBackThreadProc

Plugins/XGEController/Source/Public/XGEControllerModule.h, строка 82 · prototype

```
void FXGEControllerModule::ReadBackThreadProc()
```

[Разбор связанной реализации](symbols-0919.md#sym-918013)

<a id="sym-918033"></a>

## FXGEControllerModule::CleanWorkingDirectory

Plugins/XGEController/Source/Public/XGEControllerModule.h, строка 84 · prototype

```
void FXGEControllerModule::CleanWorkingDirectory()
```

[Разбор связанной реализации](symbols-0919.md#sym-918005)

<a id="sym-918034"></a>

## llvm::GetRealNumCallOperands

Programs/UnrealInstrumentation/Compiler/CustomMemoryInstrumentation.cpp, строка 100 · function

```
uint32_t llvm::GetRealNumCallOperands(CallInst * Call)
```

AST · строки 100–102

```
101 Возвращает Call->getNumOperands() - 1
```

<a id="sym-918035"></a>

## llvm::IsMSVCAtomicRefCallTarget

Programs/UnrealInstrumentation/Compiler/CustomMemoryInstrumentation.cpp, строка 114 · function

```
bool llvm::IsMSVCAtomicRefCallTarget(StringRef DemangledName)
```

AST · строки 114–147

```
115 Объявляет — auto IsAsciiSpace = [](char C) { return C == ' ' || C == '\t' || C == '\n' || C == '\r'; };
118 Объявляет — auto FirstArgEndsInRef = [&](size_t Start, size_t End) { while (End > Start && IsAsciiSpace(DemangledName[End - 1])) { --End; } return End > Start && DemangledName[End - 1] == '&'; };
125 Объявляет — size_t NamePos = DemangledName.find("std::_Atomic_");
126 Если (NamePos == StringRef::npos)
127   Возвращает false
129 Объявляет — size_t OpenAngle = DemangledName.find('<', NamePos);
130 Если (OpenAngle == StringRef::npos)
131   Возвращает false
133 Объявляет — int Depth = 1;
134 Цикл — for (size_t i = OpenAngle + 1; i < DemangledName.size(); ++i)
135   Объявляет — char C = DemangledName[i];
136   Если (C == '<')
137     Операция — ++Depth
138   Иначе
138     Если (C == '>')
139       Если (--Depth == 0)
140         Возвращает FirstArgEndsInRef(OpenAngle + 1, i)
142     Иначе
142       Если (C == ',' && Depth == 1)
143         Возвращает FirstArgEndsInRef(OpenAngle + 1, i)
146 Возвращает false
```

<a id="sym-918036"></a>

## llvm::IsMSVCAtomicRefCallTarget::__anon7ff35b8c0102

Programs/UnrealInstrumentation/Compiler/CustomMemoryInstrumentation.cpp, строка 115 · function

```
llvm::IsMSVCAtomicRefCallTarget::__anon7ff35b8c0102(char C)
```

Лямбда AST · строки 115–117

```
115 Захват лямбды — []
116 Возвращает C == ' ' || C == '\t' || C == '\n' || C == '\r'
```

<a id="sym-918037"></a>

## llvm::IsMSVCAtomicRefCallTarget::__anon7ff35b8c0202

Programs/UnrealInstrumentation/Compiler/CustomMemoryInstrumentation.cpp, строка 118 · function

```
llvm::IsMSVCAtomicRefCallTarget::__anon7ff35b8c0202(size_t Start, size_t End)
```

Лямбда AST · строки 118–123

```
118 Захват лямбды — [&]
119 Цикл с условием — while (End > Start && IsAsciiSpace(DemangledName[End - 1]))
120   Операция — --End
122 Возвращает End > Start && DemangledName[End - 1] == '&'
```

<a id="sym-918038"></a>

## llvm::IsRMWOpHandled

Programs/UnrealInstrumentation/Compiler/CustomMemoryInstrumentation.cpp, строка 149 · function

```
bool llvm::IsRMWOpHandled(RMWBinOp Op)
```

AST · строки 149–160

```
150 Выбор ветви — switch (Op)
151   Ветка RMWBinOp::Add
152   Ветка RMWBinOp::Sub
153   Ветка RMWBinOp::And
154   Ветка RMWBinOp::Or
155   Ветка RMWBinOp::Xor
156     Возвращает true
157   Ветка default
158     Возвращает false
```

<a id="sym-918039"></a>

## llvm::MemoryOrderFromLLVMOrdering

Programs/UnrealInstrumentation/Compiler/CustomMemoryInstrumentation.cpp, строка 175 · function

```
FAtomicMemoryOrder llvm::MemoryOrderFromLLVMOrdering(const AtomicOrdering & Ordering)
```

AST · строки 175–193

```
176 Выбор ветви — switch (Ordering)
177   Ветка AtomicOrdering::Acquire
178     Возвращает MEMORY_ORDER_ACQUIRE
179   Ветка AtomicOrdering::Release
180     Возвращает MEMORY_ORDER_RELEASE
181   Ветка AtomicOrdering::AcquireRelease
182     Возвращает MEMORY_ORDER_ACQ_REL
183   Ветка AtomicOrdering::Unordered
184   Ветка AtomicOrdering::Monotonic
185     Возвращает MEMORY_ORDER_RELAXED
186   Ветка AtomicOrdering::SequentiallyConsistent
187     Возвращает MEMORY_ORDER_SEQ_CST
188   Ветка AtomicOrdering::NotAtomic
189     Вызывает assert(false)
190     Выходит из ближайшего цикла или switch — break;
192 Вызывает llvm_unreachable("Should have a memory order.")
```

<a id="sym-918040"></a>

## llvm::MemoryOrderFromInst

Programs/UnrealInstrumentation/Compiler/CustomMemoryInstrumentation.cpp, строка 195 · function

```
FAtomicMemoryOrder llvm::MemoryOrderFromInst(Instruction * Inst)
```

AST · строки 195–205

```
196 Объявляет — AtomicOrdering Ordering = AtomicOrdering::NotAtomic;
197 Если (StoreInst *Store = dyn_cast<StoreInst>(Inst))
198   Записывает в Ordering значение Store->getOrdering()
199 Иначе
199   Если (LoadInst *Load = dyn_cast<LoadInst>(Inst))
200     Записывает в Ordering значение Load->getOrdering()
201   Иначе
201     Если (AtomicRMWInst *RMW = dyn_cast<AtomicRMWInst>(Inst))
202       Записывает в Ordering значение RMW->getOrdering()
204 Возвращает MemoryOrderFromLLVMOrdering(Ordering)
```

<a id="sym-918041"></a>

## llvm::GetMemoryAccessFlags

Programs/UnrealInstrumentation/Compiler/CustomMemoryInstrumentation.cpp, строка 209 · function

```
MemoryAccessFlags llvm::GetMemoryAccessFlags(Instruction * Inst)
```

AST · строки 209–224

```
210 Объявляет — MemoryAccessFlags Flags;
211 Записывает в Flags.bAtomic значение false
213 Если (StoreInst *Store = dyn_cast<StoreInst>(Inst))
214   Если (Store->isAtomic())
215     Записывает в Flags.bAtomic значение (getAtomicSyncScopeID(Inst) != SyncScope::SingleThread)
217 Иначе
217   Если (LoadInst *Store = dyn_cast<LoadInst>(Inst))
218     Если (Store->isAtomic())
219       Записывает в Flags.bAtomic значение (getAtomicSyncScopeID(Inst) != SyncScope::SingleThread)
223 Возвращает Flags
```

<a id="sym-918042"></a>

## llvm::RMWOpName

Programs/UnrealInstrumentation/Compiler/CustomMemoryInstrumentation.cpp, строка 226 · function

```
std::string llvm::RMWOpName(RMWBinOp Op)
```

AST · строки 226–230

```
227 Объявляет — std::string Str = AtomicRMWInst::getOperationName(Op).str();
228 Записывает в Str[0] значение std::toupper(Str[0])
229 Возвращает Str
```

<a id="sym-918043"></a>

## llvm::CustomMemoryInstrumentationPass::CreateCast

Programs/UnrealInstrumentation/Compiler/CustomMemoryInstrumentation.cpp, строка 232 · function

```
Value * llvm::CustomMemoryInstrumentationPass::CreateCast(IRBuilder<> & Builder,Value * Val,Type * DesiredType)
```

AST · строки 232–259

```
235 Если (Val->getType() == DesiredType)
236   Возвращает Val
239 Если (Val->getType() == Builder.getInt1Ty() && DesiredType == Builder.getInt8Ty())
241   Возвращает Builder.CreateIntCast(Val, DesiredType, false)
243 Если (Val->getType() == Builder.getInt8Ty() && DesiredType == Builder.getInt1Ty())
245   Возвращает Builder.CreateIntCast(Val, DesiredType, false)
248 Объявляет — uint32_t Size = CurrentModule->getDataLayout().getTypeStoreSize(Val->getType());
250 Объявляет — uint32_t DesiredSize = CurrentModule->getDataLayout().getTypeStoreSize(DesiredType);
252 Если (Size == DesiredSize)
253   Возвращает Builder.CreateBitOrPointerCast(Val, DesiredType)
256 Операция — errs() << "Cast not supported\n"
257 Вызывает assert(false && "Cast not supported")
258 Возвращает nullptr
```

<a id="sym-918044"></a>

## llvm::GetSretType

Programs/UnrealInstrumentation/Compiler/CustomMemoryInstrumentation.cpp, строка 261 · function

```
Type * llvm::GetSretType(CallInst * Call)
```

AST · строки 261–271

```
262 Объявляет — Type *Typ = nullptr;
263 Объявляет — Function *Func = Call->getCalledFunction();
264 Если (Func->hasStructRetAttr())
265   Записывает в Typ значение Func->getParamStructRetType(0)
266   Если (!Typ)
267     Записывает в Typ значение Func->getParamStructRetType(1)
270 Возвращает Typ
```

<a id="sym-918045"></a>

## llvm::GetPointeeSizeFromMSVCAtomicPointerFetchAddCall

Programs/UnrealInstrumentation/Compiler/CustomMemoryInstrumentation.cpp, строка 274 · function

```
uint64_t llvm::GetPointeeSizeFromMSVCAtomicPointerFetchAddCall(Function & MSVCFetchAdd)
```

AST · строки 274–290

```
276 Перебор — for (auto &BasicBlock : MSVCFetchAdd)
277   Перебор — for (auto &Instruction : BasicBlock)
278     Если (BinaryOperator *BinOp = dyn_cast<BinaryOperator>(&Instruction))
279       Если (BinOp->getOpcode() == Instruction::Mul)
280         Объявляет — Value *Op = BinOp->getOperand(1);
281         Если (ConstantInt *ConstOp = dyn_cast<ConstantInt>(Op))
282           Возвращает ConstOp->getSExtValue()
289 Возвращает 0
```

<a id="sym-918046"></a>

## llvm::GetPointeeSizeFromMSVCAtomicPointerFetchSubCall

Programs/UnrealInstrumentation/Compiler/CustomMemoryInstrumentation.cpp, строка 293 · function

```
uint64_t llvm::GetPointeeSizeFromMSVCAtomicPointerFetchSubCall(Function & MSVCFetchSub)
```

AST · строки 293–309

```
295 Перебор — for (auto &BasicBlock : MSVCFetchSub)
296   Перебор — for (auto &Instruction : BasicBlock)
297     Если (CallInst *Call = dyn_cast<CallInst>(&Instruction))
298       Объявляет — std::string FunctionName = demangle(Call->getCalledFunction()->getName().str());
300       Если (MSVCStdAtomicPointerFetchAddRegex.match(FunctionName))
301         Возвращает GetPointeeSizeFromMSVCAtomicPointerFetchAddCall( *Call->getCalledFunction())
308 Возвращает 0
```

<a id="sym-918047"></a>

## llvm::CustomMemoryInstrumentationPass::CacheOrGetPointeeSizeForMSVCAtomicPointerRMW

Programs/UnrealInstrumentation/Compiler/CustomMemoryInstrumentation.cpp, строка 312 · function

```
uint64_t llvm::CustomMemoryInstrumentationPass::CacheOrGetPointeeSizeForMSVCAtomicPointerRMW(CallInst * MSVCCall,RMWBinOp RMWOp)
```

AST · строки 312–330

```
314 Объявляет — Function *MSVCFunction = MSVCCall->getCalledFunction();
315 Объявляет — auto CachedPointeeSize = AtomicPointeeSizeCache.find(MSVCFunction);
316 Если (CachedPointeeSize != AtomicPointeeSizeCache.end())
317   Возвращает CachedPointeeSize->second
320 Объявляет — uint64_t PointeeSize = 0;
321 Если (RMWOp == RMWBinOp::Add)
322   Записывает в PointeeSize значение GetPointeeSizeFromMSVCAtomicPointerFetchAddCall(*MSVCFunction)
324 Иначе
325   Записывает в PointeeSize значение GetPointeeSizeFromMSVCAtomicPointerFetchSubCall(*MSVCFunction)
328 Записывает в AtomicPointeeSizeCache[MSVCFunction] значение PointeeSize
329 Возвращает PointeeSize
```

<a id="sym-918048"></a>

## llvm::CustomMemoryInstrumentationPass::CustomMemoryInstrumentationPass

Programs/UnrealInstrumentation/Compiler/CustomMemoryInstrumentation.cpp, строка 332 · function

```
llvm::CustomMemoryInstrumentationPass::CustomMemoryInstrumentationPass(bool MSVCStandardLibPrepass)
```

AST · строки 332–339

```
334 Инициализирует — : MSVCStandardLibPrepass(MSVCStandardLibPrepass)
336 Перебор — for (const auto &ExcludeRegex : Options.ExcludedFunctionNameRegexes.keys())
337   Вызывает CachedExcludedFunctionRegexes.push_back(Regex(ExcludeRegex))
```

<a id="sym-918049"></a>

## llvm::CustomMemoryInstrumentationPass::CustomMemoryInstrumentationPass

Programs/UnrealInstrumentation/Compiler/CustomMemoryInstrumentation.cpp, строка 341 · function

```
llvm::CustomMemoryInstrumentationPass::CustomMemoryInstrumentationPass(const CustomMemoryInstrumentationOptions & Options,bool MSVCStandardLibPrepass)
```

AST · строки 341–344

```
344 Инициализирует — : Options(Options), MSVCStandardLibPrepass(MSVCStandardLibPrepass)
344 Пустое тело функции.
```

<a id="sym-918050"></a>

## llvm::CustomMemoryInstrumentationPass::run

Programs/UnrealInstrumentation/Compiler/CustomMemoryInstrumentation.cpp, строка 347 · function

```
PreservedAnalyses llvm::CustomMemoryInstrumentationPass::run(Module & M,ModuleAnalysisManager & AM)
```

AST · строки 347–370

```
348 Объявляет — bool Instrumented = false;
349 Если (shouldInstrumentModule(M))
350   Записывает в CurrentModule значение &M
351   Вызывает cacheInstrumentationFunctions(M)
353   Если (MSVCStandardLibPrepass)
354     Обновляет Instrumented операцией |= с instrumentMSVCStandardLib(M)
355   Иначе
356     Записывает в Instrumented значение instrumentModule(M)
359   Если (Instrumented && verifyModule(M, &errs()))
360     Операция — errs() << "Broken module\n"
363     Вызывает exit(1)
366   Записывает в CurrentModule значение nullptr
369 Возвращает Instrumented ? PreservedAnalyses::none() : PreservedAnalyses::all()
```

<a id="sym-918051"></a>

## llvm::CustomMemoryInstrumentationPass::shouldInstrumentModule

Programs/UnrealInstrumentation/Compiler/CustomMemoryInstrumentation.cpp, строка 372 · function

```
bool llvm::CustomMemoryInstrumentationPass::shouldInstrumentModule(Module & M)
```

AST · строки 372–400

```
373 Объявляет — std::string Filename = M.getSourceFileName();
374 Объявляет — SmallString<256> CurrentModuleFilename = StringRef(Filename);
375 Вызывает sys::fs::make_absolute(CurrentModuleFilename)
377 Объявляет — bool Included = Options.IncludedModulesRegexes.empty();
378 Перебор — for (const auto &IncludeRegex : Options.IncludedModulesRegexes.keys())
379   Объявляет — Regex Reg(IncludeRegex);
380   Если (Reg.match(CurrentModuleFilename))
381     Записывает в Included значение true
382     Выходит из ближайшего цикла или switch — break;
386 Если (!Included)
387   Возвращает false
390 Перебор — for (const auto &ExcludeRegex : Options.FurtherExcludedModulesRegexes.keys())
392   Объявляет — Regex Reg(ExcludeRegex);
393   Если (Reg.match(CurrentModuleFilename))
394     Записывает в Included значение false
395     Выходит из ближайшего цикла или switch — break;
399 Возвращает Included
```

<a id="sym-918052"></a>

## llvm::CustomMemoryInstrumentationPass::shouldInstrumentFunction

Programs/UnrealInstrumentation/Compiler/CustomMemoryInstrumentation.cpp, строка 402 · function

```
bool llvm::CustomMemoryInstrumentationPass::shouldInstrumentFunction(Function & F)
```

AST · строки 402–434

```
403 Перебор — for (auto &InstrumentFunction : InstrumentFunctions)
404   Если (F.getName() == InstrumentFunction->getCallee()->getName())
405     Возвращает false
409 Объявляет — std::string DemangledName = demangle(F.getName().str());
411 Перебор — for (const auto &Reg : CachedExcludedFunctionRegexes)
412   Если (Reg.match(DemangledName))
413     Возвращает false
417 Если (F.hasFnAttribute(Attribute::Naked))
418   Возвращает false
421 Если (F.hasFnAttribute(Attribute::DisableSanitizerInstrumentation))
422   Возвращает false
429 Если (!F.hasFnAttribute(Attribute::SanitizeThread))
430   Вызывает F.addFnAttr(Attribute::SanitizeThread)
433 Возвращает true
```

<a id="sym-918053"></a>

## llvm::CustomMemoryInstrumentationPass::cacheInstrumentationFunctions

Programs/UnrealInstrumentation/Compiler/CustomMemoryInstrumentation.cpp, строка 436 · function

```
void llvm::CustomMemoryInstrumentationPass::cacheInstrumentationFunctions(Module & M)
```

AST с фрагментами · строки 436–601

```
437 Объявляет — IRBuilder Builder(M.getContext());
439 Объявляет — AttributeList Attrs;
440 Записывает в Attrs значение Attrs.addFnAttribute(M.getContext(), Attribute::NoUnwind)
441 Записывает в Attrs значение Attrs.addFnAttribute(M.getContext(), Attribute::NoInline)
442 Записывает в Attrs значение Attrs.addFnAttribute(M.getContext(), Attribute::DisableSanitizerInstrumentation)
446 Записывает в FuncEntryInstrumentFunction значение M.getOrInsertFunction("__Instrument_FuncEntry", Attrs, Builder.getVoidTy(), Builder.getPtrTy())
449 Записывает в FuncExitInstrumentFunction значение M.getOrInsertFunction( "__Instrument_FuncExit", Attrs, Builder.getVoidTy())
452 Вызывает InstrumentFunctions.push_back(&FuncEntryInstrumentFunction)
453 Вызывает InstrumentFunctions.push_back(&FuncExitInstrumentFunction)
456 Записывает в StoreVPtrInstrumentFunction значение M.getOrInsertFunction("__Instrument_VPtr_Store", Attrs, Builder.getVoidTy(), Builder.getPtrTy(), Builder.getPtrTy())
460 Записывает в LoadVPtrInstrumentFunction значение M.getOrInsertFunction("__Instrument_VPtr_Load", Attrs, Builder.getVoidTy(), Builder.getPtrTy())
465 Записывает в StoreInstrumentFunction значение M.getOrInsertFunction("__Instrument_Store", Attrs, Builder.getVoidTy(), Builder.getInt64Ty(), Builder.getInt32Ty())
468 Записывает в LoadInstrumentFunction значение M.getOrInsertFunction("__Instrument_Load", Attrs, Builder.getVoidTy(), Builder.getInt64Ty(), Builder.getInt32Ty())
471 Записывает в StoreRangeInstrumentFunction значение M.getOrInsertFunction( "__Instrument_StoreRange", Attrs, Builder.getVoidTy(), Builder.getInt64Ty(), Builder.getInt32Ty())
474 Записывает в LoadRangeInstrumentFunction значение M.getOrInsertFunction( "__Instrument_LoadRange", Attrs, Builder.getVoidTy(), Builder.getInt64Ty(), Builder.getInt32Ty())
478 Вызывает InstrumentFunctions.push_back(&StoreInstrumentFunction)
479 Вызывает InstrumentFunctions.push_back(&LoadInstrumentFunction)
480 Вызывает InstrumentFunctions.push_back(&StoreRangeInstrumentFunction)
481 Вызывает InstrumentFunctions.push_back(&LoadRangeInstrumentFunction)
484 Цикл — for (size_t i = 1; i <= MAX_ATOMIC_SIZE; i *= 2)
485   Объявляет — SmallString<64> FuncName("__Instrument_AtomicStore_int" + utostr(i * 8));
486   Записывает в AtomicStoreInstrumentFunctions[FunctionIndexFromSize(i)] значение M.getOrInsertFunction( FuncName, Attrs, Builder.getVoidTy(), // Return void. #if LLVM_VERSION_MAJOR >= 20 Builder.getPtrTy(), #else Builder.getIntNTy(i * 8)->getPointerTo(), #endif // Atomic pointer. Builder.getIntNTy(i * 8), // Value to store. Builder.getInt8Ty() // Memory order. )
499 Цикл — for (size_t i = 1; i <= MAX_ATOMIC_SIZE; i *= 2)
500   Объявляет — SmallString<64> FuncName("__Instrument_AtomicLoad_int" + utostr(i * 8));
501   Записывает в AtomicLoadInstrumentFunctions[FunctionIndexFromSize(i)] значение M.getOrInsertFunction( FuncName, Attrs, Builder.getIntNTy(i * 8), // Return loaded value. #if LLVM_VERSION_MAJOR >= 20 Builder.getPtrTy(), #else Builder.getIntNTy(i * 8)->getPointerTo(), #endif // Atomic pointer. Builder.getInt8Ty() // Memory order. )
512 Цикл — for (size_t i = 1; i <= MAX_ATOMIC_SIZE; i *= 2)
513   Объявляет — SmallString<64> FuncName("__Instrument_AtomicExchange_int" + utostr(i * 8));
514   Записывает в AtomicExchangeInstrumentFunctions[FunctionIndexFromSize(i)] значение M.getOrInsertFunction( FuncName, Attrs, Builder.getIntNTy(i * 8), // Return previous value. #if LLVM_VERSION_MAJOR >= 20 Builder.getPtrTy(), #else Builder.getIntNTy(i * 8)->getPointerTo(), #endif // Atomic pointer. Builder.getIntNTy(i * 8), // Value to store. Builder.getInt8Ty() // Memory order. )
526 Цикл — for (size_t i = 1; i <= MAX_ATOMIC_SIZE; i *= 2)
527   Объявляет — SmallString<64> FuncName("__Instrument_AtomicCompareExchange_int" + utostr(i * 8));
528   Записывает в AtomicCompareExchangeInstrumentFunctions[FunctionIndexFromSize(i)] значение M.getOrInsertFunction( FuncName, Attrs, Builder.getIntNTy(i * 8), // Return previous value. #if LLVM_VERSION_MAJOR >= 20 Builder.getPtrTy(), #else Builder.getIntNTy(i * 8)->getPointerTo(), #endif // Atomic pointer. #if LLVM_VERSION_MAJOR >= 20 Builder.getPtrTy(), #else Builder.getIntNTy(i * 8)->getPointerTo(), #endif // Expected pointer. Builder.getIntNTy(i * 8), // Value to store. Builder.getInt8Ty(), // Success memory order. Builder.getInt8Ty() // Failure memory order. )
547 Цикл — for (size_t i = 1; i <= MAX_ATOMIC_SIZE; i *= 2)
548   Цикл — for (unsigned b = 0; b < RMWBinOp::LAST_BINOP; ++b)
549     Если (!IsRMWOpHandled((RMWBinOp)b))
550       Переходит к следующей итерации — continue;
553     Объявляет — std::string OpName = RMWOpName((RMWBinOp)b);
555     Объявляет — SmallString<64> FuncName("__Instrument_AtomicFetch");
556     Вызывает FuncName.append(OpName)
557     Вызывает FuncName.append("_int")
558     Вызывает FuncName.append(utostr(i * 8))
559     Записывает в AtomicRMWInstrumentFunctions[b][FunctionIndexFromSize(i)] значение M.getOrInsertFunction( FuncName, Attrs, Builder.getIntNTy(i * 8), // Return previous value. #if LLVM_VERSION_MAJOR >= 20 Builder.getPtrTy(), #else Builder.getIntNTy(i * 8)->getPointerTo(), #endif // Atomic pointer. Builder.getIntNTy(i * 8), // Value to add. Builder.getInt8Ty() // Memory order. )
573   Записывает в AtomicRMWInstrumentFunctions[RMWBinOp::Xchg][FunctionIndexFromSize(i)] значение AtomicExchangeInstrumentFunctions[FunctionIndexFromSize(i)]
577 Цикл — for (size_t i = 0; i < NUM_ATOMIC_FUNCS; ++i)
578   Вызывает InstrumentFunctions.push_back(&AtomicStoreInstrumentFunctions[i])
579   Вызывает InstrumentFunctions.push_back(&AtomicLoadInstrumentFunctions[i])
580   Вызывает InstrumentFunctions.push_back(&AtomicExchangeInstrumentFunctions[i])
581   Вызывает InstrumentFunctions.push_back(&AtomicCompareExchangeInstrumentFunctions[i])
582   Цикл — for (size_t b = 0; b < RMWBinOp::LAST_BINOP; ++b)
583     Если (AtomicRMWInstrumentFunctions[b][i].getCallee() != nullptr)
584       Вызывает InstrumentFunctions.push_back(&AtomicRMWInstrumentFunctions[b][i])
589 Ветка препроцессора — #ifdef LLVM_HAS_AUTORTFM
593   Перебор — for (auto &F : M)
594     Если (F.getName().starts_with("__Instrument_"))
595       Вызывает F.addFnAttr(Attribute::get( M.getContext(), Attribute::AutoRTFM, static_cast<uint64_t>(autortfm_mode_internal)))
```

<a id="sym-918054"></a>

## llvm::CustomMemoryInstrumentationPass::instrumentMSVCStandardLib

Programs/UnrealInstrumentation/Compiler/CustomMemoryInstrumentation.cpp, строка 603 · function

```
bool llvm::CustomMemoryInstrumentationPass::instrumentMSVCStandardLib(Module & M)
```

AST · строки 603–649

```
604 Объявляет — bool AnyInstrumented = false;
605 Объявляет — SmallVector<std::pair<AtomicCallSite *, CallInst *>> Insts;
606 Перебор — for (auto &Function : M)
607   Если (!shouldInstrumentFunction(Function))
608     Переходит к следующей итерации — continue;
612   Перебор — for (auto &BasicBlock : Function)
613     Перебор — for (auto &Instruction : BasicBlock)
614       Если (CallInst *Call = dyn_cast<CallInst>(&Instruction))
615         Если (!Call->getCalledFunction())
616           Переходит к следующей итерации — continue;
619         Объявляет — std::string DemangledName = demangle(Call->getCalledFunction()->getName().str());
624         Перебор — for (auto &[FunctionNameRegex, CallSite] : MSVCAtomicCallSites)
625           Если (FunctionNameRegex->match(DemangledName))
626             Вызывает Insts.push_back({&CallSite, Call})
637 Перебор — for (auto &[CallSite, Inst] : Insts)
638   Если (CallSite->RequiresPointerArithmetic)
639     Вызывает CacheOrGetPointeeSizeForMSVCAtomicPointerRMW(Inst, CallSite->RMWOp)
644 Перебор — for (auto &[CallSite, Inst] : Insts)
645   Обновляет AnyInstrumented операцией |= с instrumentMSVCAtomicCallSite(Inst, *CallSite)
648 Возвращает AnyInstrumented
```

<a id="sym-918055"></a>

## llvm::CustomMemoryInstrumentationPass::instrumentModule

Programs/UnrealInstrumentation/Compiler/CustomMemoryInstrumentation.cpp, строка 651 · function

```
bool llvm::CustomMemoryInstrumentationPass::instrumentModule(Module & M)
```

AST · строки 651–730

```
652 Объявляет — bool AnyInstrumented = false;
653 Перебор — for (auto &Function : M)
654   Если (!shouldInstrumentFunction(Function))
655     Переходит к следующей итерации — continue;
658   Объявляет — bool SkipNonAtomics = Function.hasFnAttribute("no_sanitize_thread");
659   Объявляет — bool ContainsCalls = false;
660   Объявляет — bool FunctionInstrumented = false;
661   Перебор — for (auto &BasicBlock : Function)
662     Объявляет — SmallVector<StoreInst *> Stores;
663     Объявляет — SmallVector<LoadInst *> Loads;
664     Объявляет — SmallVector<AtomicCmpXchgInst *> CompareExchanges;
665     Объявляет — SmallVector<AtomicRMWInst *> RMWs;
666     Объявляет — SmallVector<MemTransferInst *> MemTransfers;
667     Объявляет — SmallVector<MemSetInst *> MemSets;
668     Перебор — for (auto &Instruction : BasicBlock)
669       Если (StoreInst *Store = dyn_cast<StoreInst>(&Instruction))
670         Вызывает Stores.push_back(Store)
671       Иначе
671         Если (LoadInst *Load = dyn_cast<LoadInst>(&Instruction))
672           Вызывает Loads.push_back(Load)
673         Иначе
673           Если (AtomicCmpXchgInst *Cmp = dyn_cast<AtomicCmpXchgInst>(&Instruction))
675             Вызывает CompareExchanges.push_back(Cmp)
676           Иначе
676             Если (AtomicRMWInst *RMW = dyn_cast<AtomicRMWInst>(&Instruction))
677               Вызывает RMWs.push_back(RMW)
678             Иначе
678               Если (MemTransferInst *MemCpy = dyn_cast<MemTransferInst>(&Instruction))
680                 Вызывает MemTransfers.push_back(MemCpy)
681               Иначе
681                 Если (MemSetInst *MemSet = dyn_cast<MemSetInst>(&Instruction))
682                   Вызывает MemSets.push_back(MemSet)
683                 Иначе
683                   Если (CallInst *Call = dyn_cast<CallInst>(&Instruction))
684                     Записывает в ContainsCalls значение true
688     Перебор — for (auto *Inst : Stores)
689       Обновляет FunctionInstrumented операцией |= с instrumentStore(Inst, SkipNonAtomics)
692     Перебор — for (auto *Inst : Loads)
693       Обновляет FunctionInstrumented операцией |= с instrumentLoad(Inst, SkipNonAtomics)
696     Перебор — for (auto *Inst : CompareExchanges)
697       Обновляет FunctionInstrumented операцией |= с instrumentCompareExchange(Inst)
700     Перебор — for (auto *Inst : RMWs)
701       Обновляет FunctionInstrumented операцией |= с instrumentRMW(Inst)
704     Если (!SkipNonAtomics)
705       Перебор — for (auto *Inst : MemTransfers)
706         Обновляет FunctionInstrumented операцией |= с instrumentMemTransfer(Inst)
709       Перебор — for (auto *Inst : MemSets)
710         Обновляет FunctionInstrumented операцией |= с instrumentMemSet(Inst)
721   Если (FunctionInstrumented || ContainsCalls)
722     Обновляет FunctionInstrumented операцией |= с instrumentFunctionEntry(Function)
723     Обновляет FunctionInstrumented операцией |= с instrumentFunctionExit(Function)
726   Обновляет AnyInstrumented операцией |= с FunctionInstrumented
729 Возвращает AnyInstrumented
```

<a id="sym-918056"></a>

## llvm::CustomMemoryInstrumentationPass::instrumentFunctionEntry

Programs/UnrealInstrumentation/Compiler/CustomMemoryInstrumentation.cpp, строка 732 · function

```
bool llvm::CustomMemoryInstrumentationPass::instrumentFunctionEntry(Function & F)
```

AST с фрагментами · строки 732–745

```
733 Ветка препроцессора — #if LLVM_VERSION_MAJOR >= 20
734   Объявляет — InstrumentationIRBuilder Builder(&*F.getEntryBlock().getFirstNonPHIIt());
735   Объявляет — Value *ReturnAddress = Builder.CreateCall( Intrinsic::getOrInsertDeclaration(F.getParent(), Intrinsic::returnaddress), #else InstrumentationIRBuilder Builder(F.getEntryBlock().getFirstNonPHI()); Value *ReturnAddress = Builder.CreateCall( Intrinsic::getDeclaration(F.getParent(), Intrinsic::returnaddress), #endif Builder.getInt32(0));
743   Вызывает Builder.CreateCall(FuncEntryInstrumentFunction, ReturnAddress)
744   Возвращает true
```

<a id="sym-918057"></a>

## llvm::CustomMemoryInstrumentationPass::instrumentFunctionExit

Programs/UnrealInstrumentation/Compiler/CustomMemoryInstrumentation.cpp, строка 747 · function

```
bool llvm::CustomMemoryInstrumentationPass::instrumentFunctionExit(Function & F)
```

AST · строки 747–755

```
748 Объявляет — EscapeEnumerator EE(F, "instrumentation_cleanup", /* HandleExceptions = */ false);
750 Цикл с условием — while (IRBuilder<> *Builder = EE.Next())
751   Вызывает InstrumentationIRBuilder::ensureDebugInfo(*Builder, F)
752   Вызывает Builder->CreateCall(FuncExitInstrumentFunction, {})
754 Возвращает true
```

<a id="sym-918058"></a>

## llvm::CustomMemoryInstrumentationPass::getInstrumentFunctionForMSVCAtomicCallSite

Programs/UnrealInstrumentation/Compiler/CustomMemoryInstrumentation.cpp, строка 758 · function

```
FunctionCallee & llvm::CustomMemoryInstrumentationPass::getInstrumentFunctionForMSVCAtomicCallSite(uint32_t Size,AtomicCallSite & CallSite)
```

AST · строки 758–775

```
760 Выбор ветви — switch (CallSite.Type)
761   Ветка CALL_SITE_LOAD
762     Возвращает AtomicLoadInstrumentFunctions[FunctionIndexFromSize(Size)]
763   Ветка CALL_SITE_STORE
764     Возвращает AtomicStoreInstrumentFunctions[FunctionIndexFromSize(Size)]
765   Ветка CALL_SITE_EXCHANGE
766     Возвращает AtomicExchangeInstrumentFunctions[FunctionIndexFromSize(Size)]
767   Ветка CALL_SITE_COMPARE_EXCHANGE
768     Возвращает AtomicCompareExchangeInstrumentFunctions[FunctionIndexFromSize( Size)]
770   Ветка CALL_SITE_RMW
771     Возвращает AtomicRMWInstrumentFunctions[CallSite.RMWOp] [FunctionIndexFromSize(Size)]
774 Вызывает llvm_unreachable("Should be handled")
```

<a id="sym-918059"></a>

## llvm::CustomMemoryInstrumentationPass::instrumentMSVCAtomicCallSite

Programs/UnrealInstrumentation/Compiler/CustomMemoryInstrumentation.cpp, строка 777 · function

```
bool llvm::CustomMemoryInstrumentationPass::instrumentMSVCAtomicCallSite(CallInst * Inst,AtomicCallSite CallSite)
```

AST с фрагментами · строки 777–898

```
779 Объявляет — Type *SretType = CallSite.AdjustCallSiteForSret(Inst);
781 Объявляет — InstrumentationIRBuilder Builder(Inst);
782 Объявляет — uint32_t Size = 0;
783 Если (SretType)
784   Записывает в Size значение CurrentModule->getDataLayout().getTypeStoreSize(SretType)
785 Иначе
785   Если (CallSite.SizeTypeOperand == -1)
786     Если (Inst->getType()->isVoidTy())
787       Операция — errs() << "Void type: " << *Inst << "\n"
788       Операция — errs() << demangle(Inst->getCalledFunction()->getName().str()) << "\n"
789       Операция — errs() << demangle(Inst->getFunction()->getName().str()) << "\n"
791     Записывает в Size значение CurrentModule->getDataLayout().getTypeStoreSize(Inst->getType())
792   Иначе
793     Записывает в Size значение CurrentModule->getDataLayout().getTypeStoreSize( Inst->getArgOperand(CallSite.SizeTypeOperand)->getType())
797 Если (Size > MAX_ATOMIC_SIZE)
798   Возвращает false
801 Объявляет — Value *RawPtr = Inst->getArgOperand(CallSite.PtrOperand);
808 Если (IsMSVCAtomicRefCallTarget( demangle(Inst->getCalledFunction()->getName().str())))
810   Записывает в RawPtr значение Builder.CreateAlignedLoad( Builder.getPtrTy(), RawPtr, Align(CurrentModule->getDataLayout().getPointerSize()))
815 Фрагмент с неоднозначным синтаксисом — Value *Ptr =
816 Ветка препроцессора — #if LLVM_VERSION_MAJOR >= 20
817   Вызывает Builder.CreatePointerCast(RawPtr, Builder.getPtrTy())
818   Ветка препроцессора — #else
819     Вызывает Builder.CreatePointerCast(RawPtr, Builder.getIntNTy(Size * 8)->getPointerTo())
823 Объявляет — Value *Val = nullptr;
824 Если (CallSite.StoreValueOperand)
825   Записывает в Val значение Inst->getArgOperand(*CallSite.StoreValueOperand)
829   Если (CallSite.RequiresPointerArithmetic)
830     Объявляет — uint64_t PointeeSize = CacheOrGetPointeeSizeForMSVCAtomicPointerRMW(Inst, CallSite.RMWOp);
832     Если (PointeeSize == 0)
833       Операция — errs() << "Failed to determine pointee size for atomic pointer RMW: " << *Inst << "\n"
835       Вызывает report_fatal_error(make_error<StringError>( "Failed to determine pointee size for atomic pointer RMW", inconvertibleErrorCode()))
839     Записывает в Val значение Builder.CreateMul( Val, ConstantInt::get(Builder.getInt64Ty(), PointeeSize))
844 Объявляет — Value *Expected = nullptr;
845 Если (CallSite.ExpectedOperand)
846   Ветка препроцессора — #if LLVM_VERSION_MAJOR >= 20
847     Записывает в Expected значение Builder.CreatePointerCast( Inst->getArgOperand(*CallSite.ExpectedOperand), Builder.getPtrTy())
850     Ветка препроцессора — #else
851       Записывает в Expected значение Builder.CreatePointerCast( Inst->getArgOperand(*CallSite.ExpectedOperand), Builder.getIntNTy(Size * 8)->getPointerTo())
857 Объявляет — Value *MemoryOrder = nullptr;
858 Если (CallSite.AtomicOrderOperand && GetRealNumCallOperands(Inst) > *CallSite.AtomicOrderOperand)
860   Объявляет — Value *StdMemoryOrder = Inst->getArgOperand(*CallSite.AtomicOrderOperand);
861   Записывает в MemoryOrder значение Builder.CreateIntCast(StdMemoryOrder, Builder.getInt8Ty(), true)
863 Иначе
864   Записывает в MemoryOrder значение ConstantInt::get(Builder.getInt8Ty(), FAtomicMemoryOrder::MEMORY_ORDER_SEQ_CST)
868 Объявляет — Value *FailureMemoryOrder = MemoryOrder;
869 Если (CallSite.FailureAtomicOrderOperand && GetRealNumCallOperands(Inst) > *CallSite.FailureAtomicOrderOperand)
871   Объявляет — Value *StdMemoryOrder = Inst->getArgOperand(*CallSite.FailureAtomicOrderOperand);
873   Записывает в FailureMemoryOrder значение Builder.CreateIntCast(StdMemoryOrder, Builder.getInt8Ty(), true)
877 Объявляет — Value *Sret = nullptr;
878 Если (CallSite.SretOperand)
879   Записывает в Sret значение Inst->getArgOperand(*CallSite.SretOperand)
882 Объявляет — FunctionCallee &InstrumentFunction = getInstrumentFunctionForMSVCAtomicCallSite(Size, CallSite);
885 Если (!InstrumentFunction.getCallee())
886   Возвращает false
889 Если (CallSite.Type == CALL_SITE_COMPARE_EXCHANGE)
890   Вызывает assert(!Sret)
891   Возвращает instrumentAtomicCompareExchangeMemoryInst( Builder, Inst, Ptr, Expected, Val, MemoryOrder, FailureMemoryOrder, InstrumentFunction, true /* return a single boolean value */)
896 Возвращает instrumentAtomicMemoryInst(Builder, Inst, Ptr, Val, FailureMemoryOrder, InstrumentFunction, Sret)
```

<a id="sym-918060"></a>

## llvm::CustomMemoryInstrumentationPass::shouldInstrumentAddr

Programs/UnrealInstrumentation/Compiler/CustomMemoryInstrumentation.cpp, строка 900 · function

```
bool llvm::CustomMemoryInstrumentationPass::shouldInstrumentAddr(Value * Addr)
```

AST · строки 900–910

```
903 Если (isa<AllocaInst>(getUnderlyingObject(Addr)) && !PointerMayBeCaptured(Addr, true, true))
906   Возвращает false
909 Возвращает true
```

<a id="sym-918061"></a>

## llvm::CustomMemoryInstrumentationPass::instrumentStore

Programs/UnrealInstrumentation/Compiler/CustomMemoryInstrumentation.cpp, строка 912 · function

```
bool llvm::CustomMemoryInstrumentationPass::instrumentStore(StoreInst * Inst,bool SkipNonAtomics)
```

AST · строки 912–961

```
914 Объявляет — InstrumentationIRBuilder Builder(Inst);
916 Объявляет — Value *Addr = Inst->getPointerOperand();
918 Если (!shouldInstrumentAddr(Addr))
920   Возвращает false
924 Если (MDNode *Metadata = Inst->getMetadata(LLVMContext::MD_tbaa))
925   Если (Metadata->isTBAAVtableAccess())
926     Объявляет — Value *ValueOperand = Inst->getValueOperand();
927     Если (isa<VectorType>(ValueOperand->getType()))
928       Записывает в ValueOperand значение Builder.CreateExtractElement( ValueOperand, ConstantInt::get(Builder.getInt32Ty(), 0))
931     Если (ValueOperand->getType()->isIntegerTy())
932       Записывает в ValueOperand значение Builder.CreateIntToPtr(ValueOperand, Builder.getPtrTy())
934     Вызывает Builder.CreateCall(StoreVPtrInstrumentFunction, {Addr, ValueOperand})
935     Возвращает true
939 Объявляет — Value *Ptr = Builder.CreateCast(Instruction::CastOps::PtrToInt, Inst->getPointerOperand(), Builder.getInt64Ty());
942 Объявляет — uint32_t Size = CurrentModule->getDataLayout().getTypeStoreSize( Inst->getValueOperand()->getType());
945 Если (Inst->isAtomic())
946   Вызывает assert(Size <= MAX_ATOMIC_SIZE)
948   Объявляет — Value *MemoryOrder = ConstantInt::get(Builder.getInt8Ty(), MemoryOrderFromInst(Inst));
951   Возвращает instrumentAtomicMemoryInst( Builder, Inst, Inst->getPointerOperand(), Inst->getValueOperand(), MemoryOrder, AtomicStoreInstrumentFunctions[FunctionIndexFromSize(Size)], nullptr)
955 Иначе
955   Если (SkipNonAtomics)
956     Возвращает false
959 Возвращает instrumentMemoryInst(Builder, Inst->getDebugLoc(), Ptr, Size, StoreInstrumentFunction)
```

<a id="sym-918062"></a>

## llvm::CustomMemoryInstrumentationPass::instrumentLoad

Programs/UnrealInstrumentation/Compiler/CustomMemoryInstrumentation.cpp, строка 963 · function

```
bool llvm::CustomMemoryInstrumentationPass::instrumentLoad(LoadInst * Inst,bool SkipNonAtomics)
```

AST · строки 963–1004

```
965 Объявляет — InstrumentationIRBuilder Builder(Inst);
967 Объявляет — Value* Addr = Inst->getPointerOperand();
969 Если (!shouldInstrumentAddr(Addr))
971   Возвращает false
975 Если (MDNode *Metadata = Inst->getMetadata(LLVMContext::MD_tbaa))
976   Если (Metadata->isTBAAVtableAccess())
977     Вызывает Builder.CreateCall(LoadVPtrInstrumentFunction, Addr)
978     Возвращает true
982 Объявляет — Value *Ptr = Builder.CreateCast(Instruction::CastOps::PtrToInt, Addr, Builder.getInt64Ty());
985 Объявляет — uint32_t Size = CurrentModule->getDataLayout().getTypeStoreSize(Inst->getType());
988 Если (Inst->isAtomic())
989   Вызывает assert(Size <= MAX_ATOMIC_SIZE)
991   Объявляет — Value *MemoryOrder = ConstantInt::get(Builder.getInt8Ty(), MemoryOrderFromInst(Inst));
994   Возвращает instrumentAtomicMemoryInst( Builder, Inst, Addr, nullptr /* value */, MemoryOrder, AtomicLoadInstrumentFunctions[FunctionIndexFromSize(Size)], nullptr)
998 Иначе
998   Если (SkipNonAtomics)
999     Возвращает false
1002 Возвращает instrumentMemoryInst(Builder, Inst->getDebugLoc(), Ptr, Size, LoadInstrumentFunction)
```

<a id="sym-918063"></a>

## llvm::CustomMemoryInstrumentationPass::instrumentCompareExchange

Programs/UnrealInstrumentation/Compiler/CustomMemoryInstrumentation.cpp, строка 1006 · function

```
bool llvm::CustomMemoryInstrumentationPass::instrumentCompareExchange(AtomicCmpXchgInst * Inst)
```

AST · строки 1006–1026

```
1008 Объявляет — InstrumentationIRBuilder Builder(Inst);
1010 Объявляет — uint32_t Size = CurrentModule->getDataLayout().getTypeStoreSize( Inst->getNewValOperand()->getType());
1012 Вызывает assert(Size <= MAX_ATOMIC_SIZE)
1014 Объявляет — Value *SuccessMemoryOrder = ConstantInt::get(Builder.getInt8Ty(), MemoryOrderFromLLVMOrdering(Inst->getSuccessOrdering()));
1017 Объявляет — Value *FailureMemoryOrder = ConstantInt::get(Builder.getInt8Ty(), MemoryOrderFromLLVMOrdering(Inst->getFailureOrdering()));
1021 Возвращает instrumentAtomicCompareExchangeMemoryInst( Builder, Inst, Inst->getPointerOperand(), Inst->getCompareOperand(), Inst->getNewValOperand(), SuccessMemoryOrder, FailureMemoryOrder, AtomicCompareExchangeInstrumentFunctions[FunctionIndexFromSize(Size)], false /* return both old val and success bool*/)
```

<a id="sym-918064"></a>

## llvm::CustomMemoryInstrumentationPass::instrumentRMW

Programs/UnrealInstrumentation/Compiler/CustomMemoryInstrumentation.cpp, строка 1028 · function

```
bool llvm::CustomMemoryInstrumentationPass::instrumentRMW(AtomicRMWInst * Inst)
```

AST · строки 1028–1051

```
1029 Объявляет — InstrumentationIRBuilder Builder(Inst);
1031 Объявляет — uint32_t Size = CurrentModule->getDataLayout().getTypeStoreSize( Inst->getValOperand()->getType());
1033 Вызывает assert(Size <= MAX_ATOMIC_SIZE)
1035 Объявляет — Value *MemoryOrder = ConstantInt::get(Builder.getInt8Ty(), MemoryOrderFromInst(Inst));
1038 Объявляет — FunctionCallee &InstrumentFunction = AtomicRMWInstrumentFunctions[Inst->getOperation()] [FunctionIndexFromSize(Size)];
1041 Если (InstrumentFunction.getCallee())
1042   Возвращает instrumentAtomicMemoryInst( Builder, Inst, Inst->getPointerOperand(), Inst->getValOperand(), MemoryOrder, AtomicRMWInstrumentFunctions[Inst->getOperation()] [FunctionIndexFromSize(Size)], nullptr)
1050 Возвращает false
```

<a id="sym-918065"></a>

## llvm::CustomMemoryInstrumentationPass::instrumentMemoryInst

Programs/UnrealInstrumentation/Compiler/CustomMemoryInstrumentation.cpp, строка 1053 · function

```
bool llvm::CustomMemoryInstrumentationPass::instrumentMemoryInst(InstrumentationIRBuilder & Builder,const DebugLoc & DebugLoc,Value * Ptr,uint32_t Size,FunctionCallee & InstrumentFunction)
```

AST · строки 1053–1059

```
1056 Вызывает Builder.CreateCall(InstrumentFunction, {Ptr, ConstantInt::get(Builder.getInt32Ty(), Size)})
1058 Возвращает true
```

<a id="sym-918066"></a>

## llvm::CustomMemoryInstrumentationPass::instrumentAtomicMemoryInst

Programs/UnrealInstrumentation/Compiler/CustomMemoryInstrumentation.cpp, строка 1061 · function

```
bool llvm::CustomMemoryInstrumentationPass::instrumentAtomicMemoryInst(InstrumentationIRBuilder & Builder,Instruction * Inst,Value * Ptr,Value * ValIfStore,Value * MemoryOrder,FunctionCallee & InstrumentFunction,Value * Sret)
```

AST · строки 1061–1092

```
1065 Объявляет — const DebugLoc &DebugLoc = Inst->getDebugLoc();
1067 Объявляет — CallInst *CallInstruction = nullptr;
1068 Объявляет — Value *Ret = nullptr;
1069 Если (ValIfStore)
1070   Объявляет — Value *Val = CreateCast( Builder, ValIfStore, InstrumentFunction.getFunctionType()->getFunctionParamType(1));
1073   Записывает в CallInstruction значение Builder.CreateCall(InstrumentFunction, {Ptr, Val, MemoryOrder})
1075   Вызывает CallInstruction->setDebugLoc(DebugLoc)
1076 Иначе
1077   Записывает в CallInstruction значение Builder.CreateCall(InstrumentFunction, {Ptr, MemoryOrder})
1079   Вызывает CallInstruction->setDebugLoc(DebugLoc)
1081 Если (Sret)
1082   Записывает в Ret значение Builder.CreateStore(CallInstruction, Sret)
1083 Иначе
1084   Записывает в Ret значение CreateCast(Builder, CallInstruction, Inst->getType())
1087 Вызывает Inst->replaceAllUsesWith(Ret)
1088 Вызывает Ret->takeName(Inst)
1089 Вызывает Inst->eraseFromParent()
1091 Возвращает true
```

<a id="sym-918067"></a>

## llvm::CustomMemoryInstrumentationPass::instrumentAtomicCompareExchangeMemoryInst

Programs/UnrealInstrumentation/Compiler/CustomMemoryInstrumentation.cpp, строка 1094 · function

```
bool llvm::CustomMemoryInstrumentationPass::instrumentAtomicCompareExchangeMemoryInst(InstrumentationIRBuilder & Builder,Instruction * Inst,Value * Ptr,Value * Expected,Value * Val,Value * SuccessMemoryOrder,Value * FailureMemoryOrder,FunctionCallee & InstrumentFunction,bool ReturnOnlyBool)
```

AST · строки 1094–1156

```
1099 Объявляет — const DebugLoc &DebugLoc = Inst->getDebugLoc();
1101 Объявляет — Value *ExpectedVal = nullptr;
1102 Объявляет — Value *ExpectedPtr = nullptr;
1103 Если (Expected->getType()->isPointerTy())
1104   Записывает в ExpectedPtr значение Expected
1105   Записывает в ExpectedVal значение Builder.CreateLoad(Val->getType(), Expected)
1106 Иначе
1107   Записывает в ExpectedVal значение Expected
1110   Объявляет — auto CurrentInsertPoint = Builder.GetInsertPoint();
1111   Вызывает Builder.SetInsertPoint( &*Inst->getFunction()->getEntryBlock().getFirstInsertionPt())
1114   Объявляет — AllocaInst *ExpectedPtrAlloca = Builder.CreateAlloca(Val->getType());
1115   Вызывает ExpectedPtrAlloca->setAlignment(llvm::Align(MAX_ATOMIC_SIZE))
1116   Записывает в ExpectedPtr значение ExpectedPtrAlloca
1118   Вызывает Builder.SetInsertPoint(Inst->getParent(), CurrentInsertPoint)
1119   Вызывает Builder.CreateStore(ExpectedVal, ExpectedPtrAlloca)
1122 Объявляет — Value *Ret = nullptr;
1123 Объявляет — Value *StoreVal = CreateCast(Builder, Val, InstrumentFunction.getFunctionType()->getFunctionParamType(2));
1126 Объявляет — Value *PrevVal = Builder.CreateCall( InstrumentFunction, {Ptr, ExpectedPtr, StoreVal, SuccessMemoryOrder, FailureMemoryOrder});
1129 Вызывает dyn_cast<CallInst>(PrevVal)->setDebugLoc(DebugLoc)
1132 Объявляет — Value *Success = Builder.CreateICmpEQ( PrevVal, CreateCast(Builder, ExpectedVal, PrevVal->getType()));
1136 Если (ReturnOnlyBool)
1137   Записывает в Ret значение Success
1138   Записывает в Ret значение CreateCast(Builder, Success, Inst->getType())
1139 Иначе
1140   Объявляет — AtomicCmpXchgInst *CmpXchg = dyn_cast<AtomicCmpXchgInst>(Inst);
1141   Вызывает assert(CmpXchg)
1143   Объявляет — Type *PrevValType = CmpXchg->getNewValOperand()->getType();
1144   Записывает в PrevVal значение CreateCast(Builder, PrevVal, PrevValType)
1146   Записывает в Ret значение Builder.CreateInsertValue(PoisonValue::get(Inst->getType()), PrevVal, 0)
1148   Записывает в Ret значение Builder.CreateInsertValue(Ret, Success, 1)
1151 Вызывает Inst->replaceAllUsesWith(Ret)
1152 Вызывает Ret->takeName(Inst)
1153 Вызывает Inst->eraseFromParent()
1155 Возвращает true
```

<a id="sym-918068"></a>

## llvm::CustomMemoryInstrumentationPass::instrumentMemTransfer

Programs/UnrealInstrumentation/Compiler/CustomMemoryInstrumentation.cpp, строка 1158 · function

```
bool llvm::CustomMemoryInstrumentationPass::instrumentMemTransfer(MemTransferInst * Inst)
```

AST · строки 1158–1168

```
1160 Объявляет — InstrumentationIRBuilder Builder(Inst);
1162 Вызывает instrumentMemoryInstRange(Builder, Inst->getDebugLoc(), Inst->getSource(), Inst->getLength(), LoadRangeInstrumentFunction)
1164 Вызывает instrumentMemoryInstRange(Builder, Inst->getDebugLoc(), Inst->getDest(), Inst->getLength(), StoreRangeInstrumentFunction)
1167 Возвращает true
```

<a id="sym-918069"></a>

## llvm::CustomMemoryInstrumentationPass::instrumentMemSet

Programs/UnrealInstrumentation/Compiler/CustomMemoryInstrumentation.cpp, строка 1170 · function

```
bool llvm::CustomMemoryInstrumentationPass::instrumentMemSet(MemSetInst * Inst)
```

AST · строки 1170–1176

```
1171 Объявляет — InstrumentationIRBuilder Builder(Inst);
1173 Возвращает instrumentMemoryInstRange(Builder, Inst->getDebugLoc(), Inst->getDest(), Inst->getLength(), StoreRangeInstrumentFunction)
```

<a id="sym-918070"></a>

## llvm::CustomMemoryInstrumentationPass::instrumentMemoryInstRange

Programs/UnrealInstrumentation/Compiler/CustomMemoryInstrumentation.cpp, строка 1178 · function

```
bool llvm::CustomMemoryInstrumentationPass::instrumentMemoryInstRange(InstrumentationIRBuilder & Builder,const DebugLoc & DebugLoc,Value * Ptr,Value * Length,FunctionCallee & InstrumentFunction)
```

AST · строки 1178–1188

```
1181 Объявляет — Value *Addr = Builder.CreatePtrToInt(Ptr, Builder.getInt64Ty());
1182 Объявляет — Value *Size = Builder.CreateIntCast(Length, Builder.getInt32Ty(), false);
1184 Объявляет — CallInst *Call = Builder.CreateCall(InstrumentFunction, {Addr, Size});
1185 Вызывает Call->setDebugLoc(DebugLoc)
1187 Возвращает true
```

<a id="sym-918071"></a>

## llvm::GetSretType

Programs/UnrealInstrumentation/Compiler/CustomMemoryInstrumentation.h, строка 23 · prototype

```
Type * llvm::GetSretType(CallInst * Call)
```

Реализация для этой записи пока не установлена.

<a id="sym-918072"></a>

## llvm::AtomicCallSite::AtomicCallSite

Programs/UnrealInstrumentation/Compiler/CustomMemoryInstrumentation.h, строка 34 · function

```
llvm::AtomicCallSite::AtomicCallSite(AtomicCallSiteType Type)
```

AST · строки 34–34

```
34 Инициализирует — : Type(Type)
34 Пустое тело функции.
```

<a id="sym-918073"></a>

## llvm::AtomicCallSite::LoadSite

Programs/UnrealInstrumentation/Compiler/CustomMemoryInstrumentation.h, строка 36 · function

```
AtomicCallSite llvm::AtomicCallSite::LoadSite(uint32_t PtrOperand,std::optional<uint32_t> AtomicOrderOperand=std::nullopt)
```

AST · строки 36–42

```
38 Объявляет — AtomicCallSite CallSite(CALL_SITE_LOAD);
39 Записывает в CallSite.PtrOperand значение PtrOperand
40 Записывает в CallSite.AtomicOrderOperand значение AtomicOrderOperand
41 Возвращает CallSite
```

<a id="sym-918074"></a>

## llvm::AtomicCallSite::StoreSite

Programs/UnrealInstrumentation/Compiler/CustomMemoryInstrumentation.h, строка 44 · function

```
AtomicCallSite llvm::AtomicCallSite::StoreSite(uint32_t PtrOperand,uint32_t SizeTypeOperand,uint32_t StoreValueOperand,uint32_t AtomicOrderOperand)
```

AST · строки 44–53

```
47 Объявляет — AtomicCallSite CallSite(CALL_SITE_STORE);
48 Записывает в CallSite.PtrOperand значение PtrOperand
49 Записывает в CallSite.SizeTypeOperand значение SizeTypeOperand
50 Записывает в CallSite.StoreValueOperand значение StoreValueOperand
51 Записывает в CallSite.AtomicOrderOperand значение AtomicOrderOperand
52 Возвращает CallSite
```

<a id="sym-918075"></a>

## llvm::AtomicCallSite::ExchangeSite

Programs/UnrealInstrumentation/Compiler/CustomMemoryInstrumentation.h, строка 55 · function

```
AtomicCallSite llvm::AtomicCallSite::ExchangeSite(uint32_t PtrOperand,uint32_t SizeTypeOperand,uint32_t StoreValueOperand,uint32_t AtomicOrderOperand)
```

AST · строки 55–65

```
59 Объявляет — AtomicCallSite CallSite(CALL_SITE_EXCHANGE);
60 Записывает в CallSite.PtrOperand значение PtrOperand
61 Записывает в CallSite.SizeTypeOperand значение SizeTypeOperand
62 Записывает в CallSite.StoreValueOperand значение StoreValueOperand
63 Записывает в CallSite.AtomicOrderOperand значение AtomicOrderOperand
64 Возвращает CallSite
```

<a id="sym-918076"></a>

## llvm::AtomicCallSite::CompareExchangeSite

Programs/UnrealInstrumentation/Compiler/CustomMemoryInstrumentation.h, строка 68 · function

```
AtomicCallSite llvm::AtomicCallSite::CompareExchangeSite(uint32_t PtrOperand,uint32_t SizeTypeOperand,uint32_t ExpectedOperand,uint32_t StoreValueOperand,uint32_t SuccessAtomicOrderOperand,std::optional<uint32_t> FailureAtomicOrderOperand)
```

AST · строки 68–82

```
72 Объявляет — AtomicCallSite CallSite(CALL_SITE_COMPARE_EXCHANGE);
73 Записывает в CallSite.PtrOperand значение PtrOperand
74 Записывает в CallSite.ExpectedOperand значение ExpectedOperand
75 Записывает в CallSite.SizeTypeOperand значение SizeTypeOperand
76 Записывает в CallSite.StoreValueOperand значение StoreValueOperand
77 Записывает в CallSite.AtomicOrderOperand значение SuccessAtomicOrderOperand
78 Записывает в CallSite.FailureAtomicOrderOperand значение FailureAtomicOrderOperand ? FailureAtomicOrderOperand : SuccessAtomicOrderOperand
81 Возвращает CallSite
```

<a id="sym-918077"></a>

## llvm::AtomicCallSite::RMWSite

Programs/UnrealInstrumentation/Compiler/CustomMemoryInstrumentation.h, строка 84 · function

```
AtomicCallSite llvm::AtomicCallSite::RMWSite(RMWBinOp Op,uint32_t PtrOperand,uint32_t SizeTypeOperand,uint32_t ValueOperand,uint32_t AtomicOrderOperand,bool RequiresPointerArithmetic=false)
```

AST · строки 84–96

```
88 Объявляет — AtomicCallSite CallSite(CALL_SITE_RMW);
89 Записывает в CallSite.PtrOperand значение PtrOperand
90 Записывает в CallSite.RMWOp значение Op
91 Записывает в CallSite.SizeTypeOperand значение SizeTypeOperand
92 Записывает в CallSite.StoreValueOperand значение ValueOperand
93 Записывает в CallSite.AtomicOrderOperand значение AtomicOrderOperand
94 Записывает в CallSite.RequiresPointerArithmetic значение RequiresPointerArithmetic
95 Возвращает CallSite
```

<a id="sym-918078"></a>

## llvm::AtomicCallSite::AdjustCallSiteForSret

Programs/UnrealInstrumentation/Compiler/CustomMemoryInstrumentation.h, строка 99 · function

```
Type * llvm::AtomicCallSite::AdjustCallSiteForSret(CallInst * Inst)
```

AST · строки 99–118

```
100 Объявляет — Function *Func = Inst->getCalledFunction();
101 Если (!Func->hasStructRetAttr())
102   Возвращает nullptr
104 Записывает в SretOperand значение Func->getParamStructRetType(0) != nullptr ? 0 : 1
105 Если (PtrOperand == 0 && SretOperand == 0)
106   Записывает в PtrOperand значение 1
108 Если (AtomicOrderOperand)
109   Записывает в AtomicOrderOperand значение *AtomicOrderOperand + 1
110 Если (StoreValueOperand)
111   Записывает в StoreValueOperand значение *StoreValueOperand + 1
112 Если (ExpectedOperand)
113   Записывает в ExpectedOperand значение *ExpectedOperand + 1
114 Если (FailureAtomicOrderOperand)
115   Записывает в FailureAtomicOrderOperand значение *FailureAtomicOrderOperand + 1
117 Возвращает GetSretType(Inst)
```

<a id="sym-918079"></a>

## llvm::CustomMemoryInstrumentationPass::CustomMemoryInstrumentationPass

Programs/UnrealInstrumentation/Compiler/CustomMemoryInstrumentation.h, строка 151 · prototype

```
llvm::CustomMemoryInstrumentationPass::CustomMemoryInstrumentationPass(bool MSVCStandardLibPrepass)
```

Реализация для этой записи пока не установлена.

<a id="sym-918080"></a>

## llvm::CustomMemoryInstrumentationPass::CustomMemoryInstrumentationPass

Programs/UnrealInstrumentation/Compiler/CustomMemoryInstrumentation.h, строка 152 · prototype

```
llvm::CustomMemoryInstrumentationPass::CustomMemoryInstrumentationPass(const CustomMemoryInstrumentationOptions & Options,bool MSVCStandardLibPrepass)
```

Реализация для этой записи пока не установлена.

<a id="sym-918081"></a>

## llvm::CustomMemoryInstrumentationPass::run

Programs/UnrealInstrumentation/Compiler/CustomMemoryInstrumentation.h, строка 155 · prototype

```
PreservedAnalyses llvm::CustomMemoryInstrumentationPass::run(Module & M,ModuleAnalysisManager & AM)
```

Реализация для этой записи пока не установлена.

<a id="sym-918082"></a>

## llvm::CustomMemoryInstrumentationPass::instrumentModule

Programs/UnrealInstrumentation/Compiler/CustomMemoryInstrumentation.h, строка 158 · prototype

```
bool llvm::CustomMemoryInstrumentationPass::instrumentModule(Module & M)
```

Реализация для этой записи пока не установлена.

<a id="sym-918083"></a>

## llvm::CustomMemoryInstrumentationPass::shouldInstrumentAddr

Programs/UnrealInstrumentation/Compiler/CustomMemoryInstrumentation.h, строка 159 · prototype

```
bool llvm::CustomMemoryInstrumentationPass::shouldInstrumentAddr(Value * Addr)
```

Реализация для этой записи пока не установлена.

<a id="sym-918084"></a>

## llvm::CustomMemoryInstrumentationPass::shouldInstrumentModule

Programs/UnrealInstrumentation/Compiler/CustomMemoryInstrumentation.h, строка 160 · prototype

```
bool llvm::CustomMemoryInstrumentationPass::shouldInstrumentModule(Module & M)
```

Реализация для этой записи пока не установлена.

<a id="sym-918085"></a>

## llvm::CustomMemoryInstrumentationPass::shouldInstrumentFunction

Programs/UnrealInstrumentation/Compiler/CustomMemoryInstrumentation.h, строка 161 · prototype

```
bool llvm::CustomMemoryInstrumentationPass::shouldInstrumentFunction(Function & F)
```

Реализация для этой записи пока не установлена.

<a id="sym-918086"></a>

## llvm::CustomMemoryInstrumentationPass::instrumentMSVCStandardLib

Programs/UnrealInstrumentation/Compiler/CustomMemoryInstrumentation.h, строка 163 · prototype

```
bool llvm::CustomMemoryInstrumentationPass::instrumentMSVCStandardLib(Module & M)
```

Реализация для этой записи пока не установлена.

<a id="sym-918087"></a>

## llvm::CustomMemoryInstrumentationPass::cacheInstrumentationFunctions

Programs/UnrealInstrumentation/Compiler/CustomMemoryInstrumentation.h, строка 165 · prototype

```
void llvm::CustomMemoryInstrumentationPass::cacheInstrumentationFunctions(Module & M)
```

Реализация для этой записи пока не установлена.

<a id="sym-918088"></a>

## llvm::CustomMemoryInstrumentationPass::CreateCast

Programs/UnrealInstrumentation/Compiler/CustomMemoryInstrumentation.h, строка 167 · prototype

```
Value * llvm::CustomMemoryInstrumentationPass::CreateCast(IRBuilder<> & Builder,Value * Val,Type * DesiredType)
```

Реализация для этой записи пока не установлена.

<a id="sym-918089"></a>

## llvm::CustomMemoryInstrumentationPass::instrumentFunctionEntry

Programs/UnrealInstrumentation/Compiler/CustomMemoryInstrumentation.h, строка 169 · prototype

```
bool llvm::CustomMemoryInstrumentationPass::instrumentFunctionEntry(Function & F)
```

Реализация для этой записи пока не установлена.

<a id="sym-918090"></a>

## llvm::CustomMemoryInstrumentationPass::instrumentFunctionExit

Programs/UnrealInstrumentation/Compiler/CustomMemoryInstrumentation.h, строка 170 · prototype

```
bool llvm::CustomMemoryInstrumentationPass::instrumentFunctionExit(Function & F)
```

Реализация для этой записи пока не установлена.

<a id="sym-918091"></a>

## llvm::CustomMemoryInstrumentationPass::getInstrumentFunctionForMSVCAtomicCallSite

Programs/UnrealInstrumentation/Compiler/CustomMemoryInstrumentation.h, строка 173 · prototype

```
FunctionCallee & llvm::CustomMemoryInstrumentationPass::getInstrumentFunctionForMSVCAtomicCallSite(uint32_t Size,AtomicCallSite & CallSite)
```

Реализация для этой записи пока не установлена.

<a id="sym-918092"></a>

## llvm::CustomMemoryInstrumentationPass::instrumentMSVCAtomicCallSite

Programs/UnrealInstrumentation/Compiler/CustomMemoryInstrumentation.h, строка 175 · prototype

```
bool llvm::CustomMemoryInstrumentationPass::instrumentMSVCAtomicCallSite(CallInst * Inst,AtomicCallSite CallSite)
```

Реализация для этой записи пока не установлена.

<a id="sym-918093"></a>

## llvm::CustomMemoryInstrumentationPass::instrumentStore

Programs/UnrealInstrumentation/Compiler/CustomMemoryInstrumentation.h, строка 176 · prototype

```
bool llvm::CustomMemoryInstrumentationPass::instrumentStore(StoreInst * Inst,bool SkipNonAtomics)
```

Реализация для этой записи пока не установлена.

<a id="sym-918094"></a>

## llvm::CustomMemoryInstrumentationPass::instrumentLoad

Programs/UnrealInstrumentation/Compiler/CustomMemoryInstrumentation.h, строка 177 · prototype

```
bool llvm::CustomMemoryInstrumentationPass::instrumentLoad(LoadInst * Inst,bool SkipNonAtomics)
```

Реализация для этой записи пока не установлена.

<a id="sym-918095"></a>

## llvm::CustomMemoryInstrumentationPass::instrumentCompareExchange

Programs/UnrealInstrumentation/Compiler/CustomMemoryInstrumentation.h, строка 178 · prototype

```
bool llvm::CustomMemoryInstrumentationPass::instrumentCompareExchange(AtomicCmpXchgInst * Inst)
```

Реализация для этой записи пока не установлена.

<a id="sym-918096"></a>

## llvm::CustomMemoryInstrumentationPass::instrumentRMW

Programs/UnrealInstrumentation/Compiler/CustomMemoryInstrumentation.h, строка 179 · prototype

```
bool llvm::CustomMemoryInstrumentationPass::instrumentRMW(AtomicRMWInst * Inst)
```

Реализация для этой записи пока не установлена.

<a id="sym-918097"></a>

## llvm::CustomMemoryInstrumentationPass::instrumentMemoryInst

Programs/UnrealInstrumentation/Compiler/CustomMemoryInstrumentation.h, строка 181 · prototype

```
bool llvm::CustomMemoryInstrumentationPass::instrumentMemoryInst(InstrumentationIRBuilder & Builder,const DebugLoc & DebugLoc,Value * Ptr,uint32_t Size,FunctionCallee & InstrumentFunction)
```

Реализация для этой записи пока не установлена.

<a id="sym-918098"></a>

## llvm::CustomMemoryInstrumentationPass::instrumentAtomicMemoryInst

Programs/UnrealInstrumentation/Compiler/CustomMemoryInstrumentation.h, строка 184 · prototype

```
bool llvm::CustomMemoryInstrumentationPass::instrumentAtomicMemoryInst(InstrumentationIRBuilder & Builder,Instruction * Inst,Value * Ptr,Value * ValIfStore,Value * MemoryOrder,FunctionCallee & InstrumentFunction,Value * Sret)
```

Реализация для этой записи пока не установлена.

<a id="sym-918099"></a>

## llvm::CustomMemoryInstrumentationPass::instrumentAtomicCompareExchangeMemoryInst

Programs/UnrealInstrumentation/Compiler/CustomMemoryInstrumentation.h, строка 189 · prototype

```
bool llvm::CustomMemoryInstrumentationPass::instrumentAtomicCompareExchangeMemoryInst(InstrumentationIRBuilder & Builder,Instruction * Inst,Value * Ptr,Value * Expected,Value * Val,Value * SuccessMemoryOrder,Value * FailureMemoryOrder,FunctionCallee & InstrumentFunction,bool ReturnOnlyBool)
```

Реализация для этой записи пока не установлена.

<a id="sym-918100"></a>

## llvm::CustomMemoryInstrumentationPass::instrumentMemTransfer

Programs/UnrealInstrumentation/Compiler/CustomMemoryInstrumentation.h, строка 195 · prototype

```
bool llvm::CustomMemoryInstrumentationPass::instrumentMemTransfer(MemTransferInst * Inst)
```

Реализация для этой записи пока не установлена.

<a id="sym-918101"></a>

## llvm::CustomMemoryInstrumentationPass::instrumentMemSet

Programs/UnrealInstrumentation/Compiler/CustomMemoryInstrumentation.h, строка 196 · prototype

```
bool llvm::CustomMemoryInstrumentationPass::instrumentMemSet(MemSetInst * Inst)
```

Реализация для этой записи пока не установлена.

<a id="sym-918102"></a>

## llvm::CustomMemoryInstrumentationPass::instrumentMemoryInstRange

Programs/UnrealInstrumentation/Compiler/CustomMemoryInstrumentation.h, строка 198 · prototype

```
bool llvm::CustomMemoryInstrumentationPass::instrumentMemoryInstRange(InstrumentationIRBuilder & Builder,const DebugLoc & DebugLoc,Value * Ptr,Value * Length,FunctionCallee & InstrumentFunction)
```

Реализация для этой записи пока не установлена.

<a id="sym-918103"></a>

## llvm::CustomMemoryInstrumentationPass::FunctionIndexFromSize

Programs/UnrealInstrumentation/Compiler/CustomMemoryInstrumentation.h, строка 231 · function

```
size_t llvm::CustomMemoryInstrumentationPass::FunctionIndexFromSize(size_t Size)
```

AST · строки 231–243

```
232 Выбор ветви — switch (Size)
233   Ветка 1
234     Возвращает 0
235   Ветка 2
236     Возвращает 1
237   Ветка 4
238     Возвращает 2
239   Ветка 8
240     Возвращает 3
242 Возвращает (size_t)-1
```

<a id="sym-918104"></a>

## llvm::CustomMemoryInstrumentationPass::CacheOrGetPointeeSizeForMSVCAtomicPointerRMW

Programs/UnrealInstrumentation/Compiler/CustomMemoryInstrumentation.h, строка 249 · prototype

```
uint64_t llvm::CustomMemoryInstrumentationPass::CacheOrGetPointeeSizeForMSVCAtomicPointerRMW(CallInst * MSVCCall,RMWBinOp RMWOp)
```

Реализация для этой записи пока не установлена.

<a id="sym-918105"></a>

## rgb_2_saturation

Shaders/Private/ACES/ACESCommon.ush, строка 140 · function

```
float rgb_2_saturation(float3 rgb)
```

AST · строки 140–145

```
142 Объявляет — float minrgb = min(min(rgb.r, rgb.g), rgb.b);
143 Объявляет — float maxrgb = max(max(rgb.r, rgb.g), rgb.b);
144 Возвращает (max(maxrgb, 1e-10) - max(minrgb, 1e-10)) / max(maxrgb, 1e-2)
```

<a id="sym-918106"></a>

## rgb_2_hue

Shaders/Private/ACES/ACESCommon.ush, строка 148 · function

```
float rgb_2_hue(float3 rgb)
```

AST · строки 148–164

```
152 Объявляет — float hue;
153 Если (rgb[0] == rgb[1] && rgb[1] == rgb[2])
155   Записывает в hue значение 0
157 Иначе
158   Записывает в hue значение (180. / PI) * atan2(sqrt(3.0) * (rgb[1] - rgb[2]), 2 * rgb[0] - rgb[1] - rgb[2])
161 Если (hue < 0.)
161   Записывает в hue значение hue + 360
163 Возвращает clamp(hue, 0, 360)
```

<a id="sym-918107"></a>

## center_hue

Shaders/Private/ACES/ACESCommon.ush, строка 166 · function

```
float center_hue(float hue,float centerH)
```

AST · строки 166–172

```
168 Объявляет — float hueCentered = hue - centerH;
169 Если (hueCentered < -180.)
169   Обновляет hueCentered операцией += с 360
170 Иначе
170   Если (hueCentered > 180.)
170     Обновляет hueCentered операцией -= с 360
171 Возвращает hueCentered
```

<a id="sym-918108"></a>

## XYZ_2_xyY

Shaders/Private/ACES/ACESCommon.ush, строка 176 · function

```
float3 XYZ_2_xyY(float3 XYZ)
```

AST · строки 176–186

```
178 Объявляет — float3 xyY;
179 Объявляет — float divisor = (XYZ[0] + XYZ[1] + XYZ[2]);
180 Если (divisor == 0.)
180   Записывает в divisor значение 1e-10
181 Записывает в xyY[0] значение XYZ[0] / divisor
182 Записывает в xyY[1] значение XYZ[1] / divisor
183 Записывает в xyY[2] значение XYZ[1]
185 Возвращает xyY
```

<a id="sym-918109"></a>

## xyY_2_XYZ

Shaders/Private/ACES/ACESCommon.ush, строка 188 · function

```
float3 xyY_2_XYZ(float3 xyY)
```

AST · строки 188–196

```
190 Объявляет — float3 XYZ;
191 Записывает в XYZ[0] значение xyY[0] * xyY[2] / max(xyY[1], 1e-10)
192 Записывает в XYZ[1] значение xyY[2]
193 Записывает в XYZ[2] значение (1.0 - xyY[0] - xyY[1]) * xyY[2] / max(xyY[1], 1e-10)
195 Возвращает XYZ
```

<a id="sym-918110"></a>

## ChromaticAdaptation

Shaders/Private/ACES/ACESCommon.ush, строка 199 · function

```
float3x3 ChromaticAdaptation(float2 src_xy,float2 dst_xy)
```

AST · строки 199–231

```
204 Объявляет — const float3x3 ConeResponse = { 0.8951, 0.2664, -0.1614, -0.7502, 1.7135, 0.0367, 0.0389, -0.0685, 1.0296, };
210 Объявляет — const float3x3 InvConeResponse = { 0.9869929, -0.1470543, 0.1599627, 0.4323053, 0.5183603, 0.0492912, -0.0085287, 0.0400428, 0.9684867, };
217 Объявляет — float3 src_XYZ = xyY_2_XYZ( float3( src_xy, 1 ) );
218 Объявляет — float3 dst_XYZ = xyY_2_XYZ( float3( dst_xy, 1 ) );
220 Объявляет — float3 src_coneResp = mul( ConeResponse, src_XYZ );
221 Объявляет — float3 dst_coneResp = mul( ConeResponse, dst_XYZ );
223 Объявляет — float3x3 VonKriesMat = { { dst_coneResp[0] / src_coneResp[0], 0.0, 0.0 }, { 0.0, dst_coneResp[1] / src_coneResp[1], 0.0 }, { 0.0, 0.0, dst_coneResp[2] / src_coneResp[2] } };
230 Возвращает mul( InvConeResponse, mul( VonKriesMat, ConeResponse ) )
```

<a id="sym-918111"></a>

## glow_fwd

Shaders/Private/ACES/ACESCommon.ush, строка 234 · function

```
float glow_fwd(float ycIn,float glowGainIn,float glowMid)
```

AST · строки 234–249

```
236 Объявляет — float glowGainOut;
238 Если (ycIn <= 2. / 3. * glowMid)
239   Записывает в glowGainOut значение glowGainIn
241 Иначе
241   Если (ycIn >= 2 * glowMid)
242     Записывает в glowGainOut значение 0
244   Иначе
245     Записывает в glowGainOut значение glowGainIn * (glowMid / ycIn - 0.5)
248 Возвращает glowGainOut
```

<a id="sym-918112"></a>

## glow_inv

Shaders/Private/ACES/ACESCommon.ush, строка 251 · function

```
float glow_inv(float ycOut,float glowGainIn,float glowMid)
```

AST · строки 251–266

```
253 Объявляет — float glowGainOut;
255 Если (ycOut <= ((1 + glowGainIn) * 2. / 3. * glowMid))
256   Записывает в glowGainOut значение -glowGainIn / (1 + glowGainIn)
258 Иначе
258   Если (ycOut >= (2. * glowMid))
259     Записывает в glowGainOut значение 0.
261   Иначе
262     Записывает в glowGainOut значение glowGainIn * (glowMid / ycOut - 1. / 2.) / (glowGainIn / 2. - 1.)
265 Возвращает glowGainOut
```

<a id="sym-918113"></a>

## rgb_2_yc

Shaders/Private/ACES/ACESCommon.ush, строка 268 · function

```
float rgb_2_yc(float3 rgb,float ycRadiusWeight=1.75)
```

AST · строки 268–290

```
283 Объявляет — float r = rgb[0];
284 Объявляет — float g = rgb[1];
285 Объявляет — float b = rgb[2];
287 Объявляет — float chroma = sqrt(b * (b - g) + g * (g - r) + r * (r - b));
289 Возвращает (b + g + r + ycRadiusWeight * chroma) / 3.
```

<a id="sym-918114"></a>

## sigmoid_shaper

Shaders/Private/ACES/ACESCommon.ush, строка 292 · function

```
float sigmoid_shaper(float x)
```

AST · строки 292–299

```
296 Объявляет — float t = max(1 - abs(0.5 * x), 0);
297 Объявляет — float y = 1 + sign(x) * (1 - t * t);
298 Возвращает 0.5 * y
```

<a id="sym-918115"></a>

## apply_white_scale

Shaders/Private/ACES/ACESDisplayEncoding.ush, строка 14 · function

```
float3 apply_white_scale(float3 XYZluminance,ODTParams PARAMS,bool _invert)
```

AST · строки 14–33

```
27 Объявляет — float3 RGB_w = mul( PARAMS.OUTPUT_XYZ_TO_RGB, PARAMS.XYZ_w_limit );
28 Объявляет — float3 RGB_w_f = (1./referenceLuminance) * RGB_w;
29 Объявляет — float scale = 1. / max( max(RGB_w_f[0], RGB_w_f[1]), RGB_w_f[2]);
32 Возвращает (_invert ? (1./scale) : scale) * XYZluminance
```

<a id="sym-918116"></a>

## clamp_zero_to_peakLuminance

Shaders/Private/ACES/ACESDisplayEncoding.ush, строка 35 · function

```
float3 clamp_zero_to_peakLuminance(float3 XYZ_in,ODTParams PARAMS)
```

AST · строки 35–46

```
38 Объявляет — float3 rgb = mul(PARAMS.LIMIT_XYZ_TO_RGB, XYZ_in);
41 Записывает в rgb значение clamp(rgb, 0.0, PARAMS.peakLuminance / referenceLuminance)
43 Объявляет — float3 XYZ = mul(PARAMS.LIMIT_RGB_TO_XYZ, rgb);
45 Возвращает XYZ
```

<a id="sym-918117"></a>

## wrap_to_360

Shaders/Private/ACES/ACESOutputTransform.ush, строка 100 · function

```
float wrap_to_360(float hue)
```

AST · строки 100–108

```
102 Объявляет — float y = fmod(hue, 360.);
103 Если (y < 0.)
105   Записывает в y значение y + 360.
107 Возвращает y
```

<a id="sym-918118"></a>

## hue_position_in_uniform_table

Shaders/Private/ACES/ACESOutputTransform.ush, строка 110 · function

```
int hue_position_in_uniform_table(float hue,int table_size)
```

AST · строки 110–115

```
112 Объявляет — const float wrapped_hue = wrap_to_360(hue);
113 Объявляет — int result = (wrapped_hue / 360. * table_size);
114 Возвращает result
```

<a id="sym-918119"></a>

## next_position_in_table

Shaders/Private/ACES/ACESOutputTransform.ush, строка 117 · function

```
int next_position_in_table(int entry,int table_size)
```

AST · строки 117–121

```
119 Объявляет — int result = (entry + 1) % table_size;
120 Возвращает result
```

<a id="sym-918120"></a>

## base_hue_for_position

Shaders/Private/ACES/ACESOutputTransform.ush, строка 123 · function

```
float base_hue_for_position(int i_lo,int table_size)
```

AST · строки 123–127

```
125 Объявляет — float result = i_lo * 360. / table_size;
126 Возвращает result
```

<a id="sym-918121"></a>

## post_adaptation_non_linear_response_compression_forward

Shaders/Private/ACES/ACESOutputTransform.ush, строка 130 · function

```
float3 post_adaptation_non_linear_response_compression_forward(float3 RGB,float F_L)
```

AST · строки 130–136

```
132 Объявляет — float3 F_L_RGB = spow(F_L * abs(RGB) / 100., 0.42);
133 Объявляет — float3 RGB_c = (400. * copysign(1., RGB) * F_L_RGB) / (27.13 + F_L_RGB);
135 Возвращает RGB_c
```

<a id="sym-918122"></a>

## post_adaptation_non_linear_response_compression_inverse

Shaders/Private/ACES/ACESOutputTransform.ush, строка 138 · function

```
float3 post_adaptation_non_linear_response_compression_inverse(float3 RGB,float F_L)
```

AST · строки 138–143

```
140 Объявляет — float3 RGB_p = sign(RGB) * 100. / F_L * spow((27.13 * abs(RGB)) / (400. - abs(RGB)), 1.0 / 0.42);
142 Возвращает RGB_p
```

<a id="sym-918123"></a>

## XYZ_to_Hellwig2022_JMh

Shaders/Private/ACES/ACESOutputTransform.ush, строка 145 · function

```
float3 XYZ_to_Hellwig2022_JMh(float3 XYZ,float3 XYZ_w)
```

AST · строки 145–201

```
149 Объявляет — float Y_w = XYZ_w[1];
152 Объявляет — float3 RGB_w = mul(XYZ_2_CAM16_MAT, XYZ_w);
155 Объявляет — float D = 1.0;
158 Объявляет — float k = 1. / (5. * L_A + 1.);
159 Объявляет — float k4 = pow(k, 4.);
160 Объявляет — float F_L = 0.2 * k4 * (5. * L_A) + 0.1 * pow((1. - k4), 2.) * spow(5. * L_A, 1. / 3.);
161 Объявляет — float n = Y_b / Y_w;
162 Объявляет — float z = 1.48 + sqrt(n);
164 Объявляет — float3 D_RGB = D * Y_w / RGB_w + 1. - D;
166 Объявляет — float3 RGB_wc = D_RGB * RGB_w;
168 Объявляет — float3 RGB_aw = post_adaptation_non_linear_response_compression_forward(RGB_wc, F_L);
169 Объявляет — float A_w = ra * RGB_aw[0] + RGB_aw[1] + ba * RGB_aw[2];
172 Объявляет — float3 RGB = mul(XYZ_2_CAM16_MAT, XYZ);
175 Объявляет — float3 RGB_c = D_RGB * RGB;
178 Объявляет — float3 RGB_a = post_adaptation_non_linear_response_compression_forward(RGB_c, F_L);
181 Объявляет — float a = RGB_a[0] - 12. * RGB_a[1] / 11. + RGB_a[2] / 11.;
182 Объявляет — float b = (RGB_a[0] + RGB_a[1] - 2. * RGB_a[2]) / 9.;
186 Объявляет — float hr = satan2(b, a);
187 Объявляет — float h = wrap_to_360(radians_to_degrees(hr));
190 Объявляет — float A = ra * RGB_a[0] + RGB_a[1] + ba * RGB_a[2];
193 Объявляет — float J = 100. * pow(A / A_w, surround[1] * z);
196 Объявляет — float M = (J == 0.0) ? 0.0 : 43. * surround[2] * sqrt(a * a + b * b);
198 Объявляет — float3 return_JMh = float3(J, M, h);
200 Возвращает return_JMh
```

<a id="sym-918124"></a>

## Hellwig2022_JMh_to_XYZ

Shaders/Private/ACES/ACESOutputTransform.ush, строка 203 · function

```
float3 Hellwig2022_JMh_to_XYZ(float3 JMh,float3 XYZ_w)
```

AST · строки 203–263

```
206 Объявляет — float J = JMh[0];
207 Объявляет — float M = JMh[1];
208 Объявляет — float h = JMh[2];
210 Объявляет — float Y_w = XYZ_w[1];
213 Объявляет — float3 RGB_w = mul(XYZ_2_CAM16_MAT, XYZ_w);
216 Объявляет — float D = 1.0;
219 Объявляет — float k = 1.0 / (5.0 * L_A + 1.0);
220 Объявляет — float k4 = pow(k, 4.0);
221 Объявляет — float F_L = 0.2 * k4 * (5.0 * L_A) + 0.1 * pow((1.0 - k4), 2.0) * spow(5.0 * L_A, 1.0 / 3.0);
222 Объявляет — float n = sdiv(Y_b, Y_w);
223 Объявляет — float z = 1.48 + sqrt(n);
225 Объявляет — float3 D_RGB = D * Y_w / RGB_w + 1.0 - D;
227 Объявляет — float3 RGB_wc = D_RGB * RGB_w;
229 Объявляет — float3 RGB_aw = post_adaptation_non_linear_response_compression_forward(RGB_wc, F_L);
231 Объявляет — float A_w = ra * RGB_aw[0] + RGB_aw[1] + ba * RGB_aw[2];
233 Объявляет — float hr = degrees_to_radians(h);
238 Объявляет — float A = A_w * spow(J / 100.0, 1.0 / (surround[1] * z));
241 Объявляет — float P_p_1 = 43.0 * surround[2];
242 Объявляет — float P_p_2 = A;
245 Объявляет — float gamma = M / P_p_1;
246 Объявляет — float a = gamma * cos(hr);
247 Объявляет — float b = gamma * sin(hr);
250 Объявляет — float3 vec = {P_p_2, a, b};
251 Объявляет — float3 RGB_a = (1.0 / 1403.0) * mul(panlrcm, vec);
254 Объявляет — float3 RGB_c = post_adaptation_non_linear_response_compression_inverse(RGB_a, F_L);
257 Объявляет — float3 RGB = RGB_c / D_RGB;
260 Объявляет — float3 XYZ = mul(CAM16_2_XYZ_MAT, RGB);
262 Возвращает XYZ
```

<a id="sym-918125"></a>

## Hellwig_J_to_Y

Shaders/Private/ACES/ACESOutputTransform.ush, строка 265 · function

```
float Hellwig_J_to_Y(float J,float surround=0.59,float L_A=100.,float Y_b=20.)
```

AST · строки 265–282

```
271 Объявляет — float k = 1.0 / (5. * L_A + 1.);
272 Объявляет — float k4 = k * k * k * k;
273 Объявляет — float F_L = 0.2 * k4 * (5. * L_A) + 0.1 * pow((1. - k4), 2.) * pow(5. * L_A, 1. / 3.);
274 Объявляет — float n = Y_b / 100.;
275 Объявляет — float z = 1.48 + sqrt(n);
276 Объявляет — float F_L_W = pow(F_L, 0.42);
277 Объявляет — float A_w = (400. * F_L_W) / (27.13 + F_L_W);
279 Объявляет — float A = A_w * pow(abs(J) / 100., 1. / (surround * z));
281 Возвращает sign(J) * 100. / F_L * pow((27.13 * A) / (400.0 - A), 1. / 0.42)
```

<a id="sym-918126"></a>

## Y_to_Hellwig_J

Shaders/Private/ACES/ACESOutputTransform.ush, строка 284 · function

```
float Y_to_Hellwig_J(float Y,float surround=0.59,float L_A=100.,float Y_b=20.)
```

AST · строки 284–301

```
290 Объявляет — float k = 1.0 / (5. * L_A + 1.);
291 Объявляет — float k4 = k * k * k * k;
292 Объявляет — float F_L = 0.2 * k4 * (5. * L_A) + 0.1 * pow((1. - k4), 2.) * pow(5. * L_A, 1. / 3.);
293 Объявляет — float n = Y_b / 100.;
294 Объявляет — float z = 1.48 + sqrt(n);
295 Объявляет — float F_L_W = pow(F_L, 0.42);
296 Объявляет — float A_w = (400. * F_L_W) / (27.13 + F_L_W);
298 Объявляет — float F_L_Y = pow(F_L * abs(Y) / 100., 0.42);
300 Возвращает sign(Y) * 100. * pow(((400. * F_L_Y) / (27.13 + F_L_Y)) / A_w, surround * z)
```

<a id="sym-918127"></a>

## clamp_AP1

Shaders/Private/ACES/ACESOutputTransform.ush, строка 303 · function

```
float3 clamp_AP1(float3 AP1,float peakLuminance)
```

AST · строки 303–313

```
305 Объявляет — const float upper_clamp_limit = 8. * (128 + 768 * (log(peakLuminance/100.)/log(10000./100.)));
309 Объявляет — float3 ap1_clamped = clamp(AP1, 0., upper_clamp_limit);
310 Объявляет — float3 XYZ_clamped = mul(AP1_2_XYZ_MAT, ap1_clamped);
312 Возвращает XYZ_clamped
```

<a id="sym-918128"></a>

## aces_to_JMh

Shaders/Private/ACES/ACESOutputTransform.ush, строка 315 · function

```
float3 aces_to_JMh(float3 aces,float peakLuminance)
```

AST · строки 315–332

```
319 Объявляет — float3 AP1 = mul(AP0_2_AP1_MAT, aces);
322 Объявляет — float3 XYZ = clamp_AP1(AP1, peakLuminance);
325 Объявляет — const float3 RGB_w = referenceLuminance;
326 Объявляет — float3 XYZ_w = mul(AP0_2_XYZ_MAT, RGB_w);
328 Объявляет — float3 XYZluminance = referenceLuminance * XYZ;
329 Объявляет — float3 JMh = XYZ_to_Hellwig2022_JMh(XYZluminance, XYZ_w);
331 Возвращает JMh
```

<a id="sym-918129"></a>

## JMh_to_aces

Shaders/Private/ACES/ACESOutputTransform.ush, строка 334 · function

```
float3 JMh_to_aces(float3 JMh,float peakLuminance)
```

AST · строки 334–349

```
337 Объявляет — const float3 RGB_w = referenceLuminance;
338 Объявляет — float3 XYZ_w_aces = mul(AP0_2_XYZ_MAT, RGB_w);
341 Объявляет — float3 XYZluminance = Hellwig2022_JMh_to_XYZ(JMh, XYZ_w_aces);
343 Объявляет — float3 XYZ = (1. / referenceLuminance) * XYZluminance;
346 Объявляет — float3 ACES = mul(XYZ_2_AP0_MAT, XYZ);
348 Возвращает ACES
```

<a id="sym-918130"></a>

## init_ODTParams

Shaders/Private/ACES/ACESOutputTransform.ush, строка 351 · function

```
ODTParams init_ODTParams(float peakLuminance,float3x3 LIMIT_RGB_TO_XYZ,float3x3 LIMIT_XYZ_TO_RGB,float3x3 OUTPUT_RGB_TO_XYZ,float3x3 OUTPUT_XYZ_TO_RGB,Texture2D<float> reach_table,Texture2D<float> gamut_table,Texture2D<float> gamma_table)
```

AST · строки 351–437

```
362 Объявляет — TSParams TSPARAMS = init_TSParams(peakLuminance);
364 Объявляет — float limitJmax = Y_to_Hellwig_J(peakLuminance);
365 Объявляет — float midJ = Y_to_Hellwig_J(TSPARAMS.c_t * 100.);
368 Объявляет — static const float chroma_compress = 2.4;
369 Объявляет — static const float chroma_compress_fact = 3.3;
370 Объявляет — static const float chroma_expand = 1.3;
371 Объявляет — static const float chroma_expand_fact = 0.69;
372 Объявляет — static const float chroma_expand_thr = 0.5;
375 Объявляет — const float log_peak = log10(TSPARAMS.n / TSPARAMS.n_r);
376 Объявляет — const float compr = chroma_compress + (chroma_compress * chroma_compress_fact) * log_peak;
377 Объявляет — const float sat = max(0.2, chroma_expand - (chroma_expand * chroma_expand_fact) * log_peak);
378 Объявляет — const float sat_thr = chroma_expand_thr / TSPARAMS.n;
379 Объявляет — const float chromaCompressScale = pow(0.03379 * TSPARAMS.n, 0.30596) - 0.45135;
381 Объявляет — const float model_gamma = 1. / (surround[1] * (1.48 + sqrt(Y_b / L_A)));
383 Объявляет — const float focusDist = focusDistance + focusDistance * focusDistanceScaling * log_peak;
386 Объявляет — static const float3 RGB_w = float3(100., 100., 100.);
388 Объявляет — const float lowerHullGamma = 1.14 + 0.07 * log_peak;
391 Объявляет — float3 XYZ_w_limit = mul(LIMIT_RGB_TO_XYZ, RGB_w);
394 Объявляет — float3 XYZ_w_output = mul(OUTPUT_RGB_TO_XYZ, RGB_w);
396 Объявляет — const ODTParams ODTPARAMS = { peakLuminance, // Tonescale TSPARAMS.n_r, // normalized white in nits (what 1.0 should be) TSPARAMS.g, // surround / contrast TSPARAMS.t_1, TSPARAMS.c_t, TSPARAMS.s_2, TSPARAMS.u_2, TSPARAMS.m_2, // Chroma Compression limitJmax, midJ, model_gamma, sat, sat_thr, compr, chromaCompressScale, focusDist, // Limit LIMIT_RGB_TO_XYZ, LIMIT_XYZ_TO_RGB, XYZ_w_limit, // Output OUTPUT_RGB_TO_XYZ, OUTPUT_XYZ_TO_RGB, XYZ_w_output, lowerHullGamma, // lowerHullGamma reach_table, gamut_table, gamma_table };
436 Возвращает ODTPARAMS
```

<a id="sym-918131"></a>

## chromaCompressionNorm

Shaders/Private/ACES/ACESOutputTransform.ush, строка 445 · function

```
float chromaCompressionNorm(float h,ODTParams PARAMS)
```

AST · строки 445–467

```
449 Объявляет — float hr = degrees_to_radians(h);
451 Объявляет — float a = cos(hr);
452 Объявляет — float b = sin(hr);
453 Объявляет — float cos_hr2 = a * a - b * b;
454 Объявляет — float sin_hr2 = 2.0 * a * b;
455 Объявляет — float cos_hr3 = 4.0 * a * a * a - 3.0 * a;
456 Объявляет — float sin_hr3 = 3.0 * b - 4.0 * b * b * b;
458 Объявляет — float M = 11.34072 * a + 16.46899 * cos_hr2 + 7.88380 * cos_hr3 + 14.66441 * b + -6.37224 * sin_hr2 + 9.19364 * sin_hr3 + 77.12896;
466 Возвращает M * PARAMS.chromaCompressScale
```

<a id="sym-918132"></a>

## toe_fwd

Shaders/Private/ACES/ACESOutputTransform.ush, строка 472 · function

```
float toe_fwd(float x,float limit,float k1_in,float k2_in)
```

AST · строки 472–487

```
477 Если (x > limit)
478   Возвращает x
480 Объявляет — const float k2 = max(k2_in, 0.001);
481 Объявляет — const float k1 = sqrt(k1_in * k1_in + k2 * k2);
482 Объявляет — const float k3 = (limit + k1) / (limit + k2);
483 Объявляет — const float minus_b = k3 * x - k1;
484 Объявляет — const float minus_c = k2 * k3 * x;
486 Возвращает 0.5 * (minus_b + sqrt(minus_b * minus_b + 4. * minus_c))
```

<a id="sym-918133"></a>

## toe_inv

Shaders/Private/ACES/ACESOutputTransform.ush, строка 489 · function

```
float toe_inv(float x,float limit,float k1_in,float k2_in)
```

AST · строки 489–502

```
494 Если (x > limit)
495   Возвращает x
497 Объявляет — float k2 = max(k2_in, 0.001);
498 Объявляет — float k1 = sqrt(k1_in * k1_in + k2 * k2);
499 Объявляет — float k3 = (limit + k1) / (limit + k2);
501 Возвращает (x * x + k1 * x) / (k3 * (x + k2))
```

<a id="sym-918134"></a>

## reachMFromTable

Shaders/Private/ACES/ACESOutputTransform.ush, строка 504 · function

```
float reachMFromTable(float h,Texture2D<float> reach_table)
```

AST · строки 504–513

```
507 Объявляет — int i_lo = hue_position_in_uniform_table(h, tableSize);
508 Объявляет — int i_hi = next_position_in_table(i_lo, tableSize);
510 Объявляет — float t = (h - i_lo) / (i_hi - i_lo);
512 Возвращает lerp(reach_table.Load(int3(i_lo, 0, 0)), reach_table.Load(int3(i_hi, 0, 0)), t)
```

<a id="sym-918135"></a>

## chromaCompression

Shaders/Private/ACES/ACESOutputTransform.ush, строка 520 · function

```
float chromaCompression(float3 JMh,float origJ,ODTParams PARAMS,bool _invert=false)
```

AST · строки 520–591

```
525 Объявляет — float J = JMh[0];
526 Объявляет — float M = JMh[1];
527 Объявляет — float h = JMh[2];
529 Если (M == 0.0)
531   Возвращает M
534 Объявляет — float nJ = J / PARAMS.limitJmax;
535 Объявляет — float snJ = max(0., 1. - nJ);
536 Объявляет — float Mnorm = chromaCompressionNorm(h, PARAMS);
537 Объявляет — float limit = pow(nJ, PARAMS.model_gamma) * reachMFromTable(h, PARAMS.reach_table) / Mnorm;
539 Объявляет — float toe_limit = limit - 0.001;
540 Объявляет — float toe_snJ_sat = snJ * PARAMS.sat;
541 Объявляет — float toe_sqrt_nJ_sat_thr = sqrt(nJ * nJ + PARAMS.sat_thr);
542 Объявляет — float toe_nJ_compr = nJ * PARAMS.compr;
544 Если (!_invert)
548   Записывает в M значение M * pow(J / origJ, PARAMS.model_gamma)
551   Записывает в M значение M / Mnorm
558   Записывает в M значение limit - toe_fwd(limit - M, toe_limit, toe_snJ_sat, toe_sqrt_nJ_sat_thr)
567   Записывает в M значение toe_fwd(M, limit, toe_nJ_compr, snJ)
573   Записывает в M значение M * Mnorm
575 Иначе
577   Записывает в M значение M / Mnorm
578   Записывает в M значение toe_inv(M, limit, toe_nJ_compr, snJ)
582   Записывает в M значение limit - toe_inv(limit - M, toe_limit, toe_snJ_sat, toe_sqrt_nJ_sat_thr)
586   Записывает в M значение M * Mnorm
587   Записывает в M значение M * pow(J / origJ, -PARAMS.model_gamma)
590 Возвращает M
```

<a id="sym-918136"></a>

## compressionFunction

Shaders/Private/ACES/ACESOutputTransform.ush, строка 593 · function

```
float compressionFunction(float v,float thr,float lim,bool _invert=false)
```

AST · строки 593–627

```
598 Объявляет — float s = (lim - thr) * (1.0 - thr) / (lim - 1.0);
599 Объявляет — float nd = (v - thr) / s;
601 Объявляет — float vCompressed;
603 Если (_invert)
605   Если (v < thr || lim <= 1.0001 || v > thr + s)
607     Записывает в vCompressed значение v
609   Иначе
611     Записывает в vCompressed значение thr + s * (-nd / (nd - 1))
614 Иначе
616   Если (v < thr || lim <= 1.0001)
618     Записывает в vCompressed значение v
620   Иначе
622     Записывает в vCompressed значение thr + s * nd / (1.0 + nd)
626 Возвращает vCompressed
```

<a id="sym-918137"></a>

## midpoint

Shaders/Private/ACES/ACESOutputTransform.ush, строка 629 · function

```
int midpoint(int low,int high)
```

AST · строки 629–632

```
631 Возвращает (low + high) / 2
```

<a id="sym-918138"></a>

## cuspFromTable

Shaders/Private/ACES/ACESOutputTransform.ush, строка 634 · function

```
float2 cuspFromTable(float h,Texture2D<float> gamut_table)
```

AST · строки 634–669

```
636 Объявляет — float3 lo;
637 Объявляет — float3 hi;
639 Объявляет — int low_i = 0;
640 Объявляет — int high_i = baseIndex + tableSize;
641 Объявляет — int i = hue_position_in_uniform_table(h, tableSize) + baseIndex;
643 Цикл с условием — while (low_i + 1 < high_i)
645   Если (h > gamut_table.Load(int3(2, i, 0)))
647     Записывает в low_i значение i
649   Иначе
651     Записывает в high_i значение i
653   Записывает в i значение midpoint(low_i, high_i)
655 Записывает в lo значение float3(gamut_table.Load(int3(0, high_i - 1, 0)), gamut_table.Load(int3(1, high_i - 1, 0)), gamut_table.Load(int3(2, high_i - 1, 0)))
658 Записывает в hi значение float3(gamut_table.Load(int3(0, high_i, 0)), gamut_table.Load(int3(1, high_i, 0)), gamut_table.Load(int3(2, high_i, 0)))
662 Объявляет — float t = (h - lo[2]) / (hi[2] - lo[2]);
663 Объявляет — float cuspJ = lerp(lo[0], hi[0], t);
664 Объявляет — float cuspM = lerp(lo[1], hi[1], t);
666 Объявляет — float2 cuspJM = float2(cuspJ, cuspM);
668 Возвращает cuspJM
```

<a id="sym-918139"></a>

## tonemapAndCompress_fwd

Shaders/Private/ACES/ACESOutputTransform.ush, строка 672 · function

```
float3 tonemapAndCompress_fwd(float3 inputJMh,ODTParams PARAMS)
```

AST · строки 672–693

```
675 Объявляет — float3 outputJMh;
677 Объявляет — float _linear = Hellwig_J_to_Y(inputJMh[0]) / referenceLuminance;
679 Объявляет — TSParams TSPARAMS = init_TSParams(PARAMS.peakLuminance);
680 Объявляет — float luminanceTS = tonescale_fwd(_linear, TSPARAMS);
682 Объявляет — float tonemappedJ = Y_to_Hellwig_J(luminanceTS);
684 Объявляет — float3 tonemappedJMh = float3(tonemappedJ, inputJMh[1], inputJMh[2]);
686 Записывает в outputJMh значение tonemappedJMh
687 Записывает в outputJMh[1] значение chromaCompression(outputJMh, inputJMh[0], PARAMS, false)
692 Возвращает outputJMh
```

<a id="sym-918140"></a>

## tonemapAndCompress_inv

Shaders/Private/ACES/ACESOutputTransform.ush, строка 695 · function

```
float3 tonemapAndCompress_inv(float3 JMh,ODTParams PARAMS)
```

AST · строки 695–716

```
698 Объявляет — float3 tonemappedJMh = JMh;
700 Объявляет — float luminance = Hellwig_J_to_Y(JMh[0]);
702 Объявляет — TSParams TSPARAMS = init_TSParams(PARAMS.peakLuminance);
703 Объявляет — float linear_c = tonescale_inv(luminance / referenceLuminance, TSPARAMS);
706 Объявляет — float untonemappedJ = Y_to_Hellwig_J(linear_c * referenceLuminance);
707 Объявляет — float3 untonemappedColorJMh = float3(untonemappedJ, tonemappedJMh[1], tonemappedJMh[2]);
710 Записывает в untonemappedColorJMh[1] значение chromaCompression(tonemappedJMh, untonemappedColorJMh[0], PARAMS, true)
715 Возвращает untonemappedColorJMh
```

<a id="sym-918141"></a>

## JMh_to_output_XYZ

Shaders/Private/ACES/ACESOutputTransform.ush, строка 718 · function

```
float3 JMh_to_output_XYZ(float3 JMh,ODTParams PARAMS)
```

AST · строки 718–727

```
721 Объявляет — float3 XYZluminance = Hellwig2022_JMh_to_XYZ(JMh, PARAMS.XYZ_w_limit);
724 Объявляет — float3 XYZ = (1. / referenceLuminance) * XYZluminance;
726 Возвращает XYZ
```

<a id="sym-918142"></a>

## XYZ_output_to_JMh

Shaders/Private/ACES/ACESOutputTransform.ush, строка 729 · function

```
float3 XYZ_output_to_JMh(float3 XYZ,ODTParams PARAMS)
```

AST · строки 729–738

```
732 Объявляет — float3 XYZluminance = referenceLuminance * XYZ;
734 Объявляет — float3 JMh = XYZ_to_Hellwig2022_JMh(XYZluminance, PARAMS.XYZ_w_limit);
737 Возвращает JMh
```

<a id="sym-918143"></a>

## hueDependentUpperHullGamma

Shaders/Private/ACES/ACESOutputTransform.ush, строка 740 · function

```
float hueDependentUpperHullGamma(float h,Texture2D<float> gamma_table)
```

AST · строки 740–754

```
743 Объявляет — uint3 gammaSize;
744 Вызывает gamma_table.GetDimensions(0, gammaSize.x, gammaSize.y, gammaSize.z)
746 Объявляет — const int i_lo = hue_position_in_uniform_table(h, tableSize) + baseIndex;
747 Объявляет — const int i_hi = next_position_in_table(i_lo, (int)gammaSize.x);
749 Объявляет — const float base_hue = base_hue_for_position(i_lo - baseIndex, tableSize);
751 Объявляет — const float t = wrap_to_360(h) - base_hue;
753 Возвращает lerp(gamma_table.Load(int3(i_lo, 0, 0)), gamma_table.Load(int3(i_hi, 0, 0)), t)
```

<a id="sym-918144"></a>

## getFocusGain

Shaders/Private/ACES/ACESOutputTransform.ush, строка 756 · function

```
float getFocusGain(float J,float cuspJ,float limitJmax)
```

AST · строки 756–773

```
761 Объявляет — float thr = lerp(cuspJ, limitJmax, focusGainBlend);
762 Если (J > thr)
765   Объявляет — float gain = (limitJmax - thr) / max(0.0001, limitJmax - J);
766   Возвращает pow(log10(gain), 1. / focusAdjustGain) + 1.
768 Иначе
771   Возвращает 1.
```

<a id="sym-918145"></a>

## solve_J_intersect

Shaders/Private/ACES/ACESOutputTransform.ush, строка 775 · function

```
float solve_J_intersect(float J,float M,float focusJ,float maxJ,float slope_gain)
```

AST · строки 775–816

```
781 Объявляет — float a = M / (focusJ * slope_gain);
782 Объявляет — float b = 0.0;
783 Объявляет — float c = 0.0;
784 Объявляет — float intersectJ = 0.0;
786 Если (J < focusJ)
788   Записывает в b значение 1.0 - M / slope_gain
790 Иначе
792   Записывает в b значение -(1.0 + M / slope_gain + maxJ * M / (focusJ * slope_gain))
795 Если (J < focusJ)
797   Записывает в c значение -J
799 Иначе
801   Записывает в c значение maxJ * M / slope_gain + J
804 Объявляет — float root = sqrt(b * b - 4.0 * a * c);
806 Если (J < focusJ)
808   Записывает в intersectJ значение 2.0 * c / (-b - root)
810 Иначе
812   Записывает в intersectJ значение 2.0 * c / (-b + root)
815 Возвращает intersectJ
```

<a id="sym-918146"></a>

## findGamutBoundaryIntersection

Shaders/Private/ACES/ACESOutputTransform.ush, строка 818 · function

```
float3 findGamutBoundaryIntersection(float3 JMh_s,float2 JM_cusp_in,float J_focus,float J_max,float slope_gain,float gamma_top,float gamma_bottom)
```

AST · строки 818–863

```
826 Объявляет — float slope = 0.0;
828 Объявляет — float s = max(0.000001, smoothCusps);
829 Объявляет — float2 JM_cusp = JM_cusp_in;
830 Записывает в JM_cusp[1] значение JM_cusp_in[1] * (1.0 + smoothM * s)
832 Объявляет — float J_intersect_source = solve_J_intersect(JMh_s[0], JMh_s[1], J_focus, J_max, slope_gain);
837 Объявляет — float J_intersect_cusp = solve_J_intersect(JM_cusp[0], JM_cusp[1], J_focus, J_max, slope_gain);
843 Если (J_intersect_source < J_focus)
845   Записывает в slope значение J_intersect_source * (J_intersect_source - J_focus) / (J_focus * slope_gain)
847 Иначе
849   Записывает в slope значение (J_max - J_intersect_source) * (J_intersect_source - J_focus) / (J_focus * slope_gain)
852 Объявляет — float M_boundary_lower = J_intersect_cusp * pow(J_intersect_source / J_intersect_cusp, 1. / gamma_bottom) / (JM_cusp[0] / JM_cusp[1] - slope);
854 Объявляет — float M_boundary_upper = JM_cusp[1] * (J_max - J_intersect_cusp) * pow((J_max - J_intersect_source) / (J_max - J_intersect_cusp), 1. / gamma_top) / (slope * JM_cusp[1] + J_max - JM_cusp[0]);
856 Объявляет — float M_boundary = JM_cusp[1] * smin(M_boundary_lower / JM_cusp[1], M_boundary_upper / JM_cusp[1], s);
858 Объявляет — float J_boundary = J_intersect_source + slope * M_boundary;
860 Объявляет — float3 return_JMh = {J_boundary, M_boundary, J_intersect_source};
862 Возвращает return_JMh
```

<a id="sym-918147"></a>

## getReachBoundary

Shaders/Private/ACES/ACESOutputTransform.ush, строка 865 · function

```
float3 getReachBoundary(float J,float M,float h,ODTParams PARAMS,float2 JMcusp,float focusJ)
```

AST · строки 865–894

```
872 Объявляет — float limitJmax = PARAMS.limitJmax;
873 Объявляет — float midJ = PARAMS.midJ;
874 Объявляет — float model_gamma = PARAMS.model_gamma;
875 Объявляет — float focusDist = PARAMS.focusDist;
877 Объявляет — const float reachMaxM = reachMFromTable(h, PARAMS.reach_table);
879 Объявляет — float slope_gain = limitJmax * focusDist * getFocusGain(J, JMcusp[0], limitJmax);
881 Объявляет — float intersectJ = solve_J_intersect(J, M, focusJ, limitJmax, slope_gain);
882 Объявляет — float slope;
883 Если (intersectJ < focusJ)
885   Записывает в slope значение intersectJ * (intersectJ - focusJ) / (focusJ * slope_gain)
887 Иначе
889   Записывает в slope значение (limitJmax - intersectJ) * (intersectJ - focusJ) / (focusJ * slope_gain)
891 Объявляет — float boundary = limitJmax * pow(intersectJ / limitJmax, model_gamma) * reachMaxM / (limitJmax - slope * reachMaxM);
892 Объявляет — float3 result = {J, boundary, h};
893 Возвращает result
```

<a id="sym-918148"></a>

## compressGamut

Shaders/Private/ACES/ACESOutputTransform.ush, строка 896 · function

```
float3 compressGamut(float3 JMh,ODTParams PARAMS,float Jx,bool _invert=false)
```

AST · строки 896–959

```
901 Объявляет — float limitJmax = PARAMS.limitJmax;
902 Объявляет — float midJ = PARAMS.midJ;
903 Объявляет — float focusDist = PARAMS.focusDist;
904 Объявляет — float model_gamma = PARAMS.model_gamma;
906 Объявляет — float2 project_from = float2(JMh[0], JMh[1]);
907 Объявляет — float2 JMcusp = cuspFromTable(JMh[2], PARAMS.gamut_table);
909 Если (JMh[1] < 0.0001 || JMh[0] > limitJmax)
911   Объявляет — float3 JMh_return = float3(JMh[0], 0.0, JMh[2]);
912   Возвращает JMh_return
916 Объявляет — float focusJ = lerp(JMcusp[0], midJ, min(1., cuspMidBlend - (JMcusp[0] / limitJmax)));
918 Объявляет — float slope_gain = limitJmax * focusDist * getFocusGain(Jx, JMcusp[0], limitJmax);
921 Объявляет — float gamma_top = hueDependentUpperHullGamma(JMh[2], PARAMS.gamma_table);
922 Объявляет — float gamma_bottom = PARAMS.lowerHullGamma;
924 Объявляет — float3 boundaryReturn = findGamutBoundaryIntersection(JMh, JMcusp, focusJ, limitJmax, slope_gain, gamma_top, gamma_bottom);
932 Объявляет — float2 JMboundary = float2(boundaryReturn[0], boundaryReturn[1]);
933 Объявляет — float2 project_to = float2(boundaryReturn[2], 0.0);
934 Объявляет — float projectJ = boundaryReturn[2];
937 Объявляет — float3 reachBoundary = getReachBoundary(JMboundary[0], JMboundary[1], JMh[2], PARAMS, JMcusp, focusJ);
944 Объявляет — float difference = max(1.0001, reachBoundary[1] / JMboundary[1]);
945 Объявляет — float threshold = max(compressionThreshold, 1. / difference);
948 Объявляет — float v = project_from[1] / JMboundary[1];
950 Записывает в v значение compressionFunction(v, threshold, difference, _invert)
955 Объявляет — float2 JMcompressed = project_to + v * (JMboundary - project_to);
956 Объявляет — float3 return_JMh = float3(JMcompressed[0], JMcompressed[1], JMh[2]);
958 Возвращает return_JMh
```

<a id="sym-918149"></a>

## gamutMap_fwd

Shaders/Private/ACES/ACESOutputTransform.ush, строка 961 · function

```
float3 gamutMap_fwd(float3 JMh,ODTParams PARAMS)
```

Возвращает результат compressGamut с аргументами JMh, PARAMS, JMh[0], false. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 961–966

```
965 Возвращает compressGamut(JMh, PARAMS, JMh[0], false)
```

<a id="sym-918150"></a>

## gamutMap_inv

Shaders/Private/ACES/ACESOutputTransform.ush, строка 968 · function

```
float3 gamutMap_inv(float3 JMh,ODTParams PARAMS)
```

AST · строки 968–990

```
971 Объявляет — float2 JMcusp = cuspFromTable(JMh[2], PARAMS.gamut_table);
972 Объявляет — float Jx = JMh[0];
975 Если (Jx <= lerp(JMcusp[0], PARAMS.limitJmax, focusGainBlend))
976   Возвращает compressGamut(JMh, PARAMS, Jx, true)
982 Записывает в Jx значение compressGamut(JMh, PARAMS, Jx, true)[0]
986 Возвращает compressGamut(JMh, PARAMS, Jx, true)
```

<a id="sym-918151"></a>

## outputTransform_fwd

Shaders/Private/ACES/ACESOutputTransform.ush, строка 992 · function

```
float3 outputTransform_fwd(float3 aces,ODTParams PARAMS)
```

AST · строки 992–1005

```
995 Объявляет — float3 JMh = aces_to_JMh(aces, PARAMS.peakLuminance);
997 Объявляет — float3 tonemappedJMh = tonemapAndCompress_fwd(JMh, PARAMS);
999 Объявляет — float3 compressedJMh = gamutMap_fwd(tonemappedJMh, PARAMS);
1001 Объявляет — float3 XYZ = JMh_to_output_XYZ(compressedJMh, PARAMS);
1004 Возвращает XYZ
```

<a id="sym-918152"></a>

## outputTransform_inv

Shaders/Private/ACES/ACESOutputTransform.ush, строка 1007 · function

```
float3 outputTransform_inv(float3 XYZ,ODTParams PARAMS)
```

AST · строки 1007–1023

```
1010 Объявляет — float3 compressedJMh = XYZ_output_to_JMh(XYZ, PARAMS);
1013 Объявляет — float3 tonemappedJMh = gamutMap_inv(compressedJMh, PARAMS);
1016 Объявляет — float3 JMh = tonemapAndCompress_inv(tonemappedJMh, PARAMS);
1019 Объявляет — float3 aces = JMh_to_aces(JMh, PARAMS.peakLuminance);
1022 Возвращает aces
```

<a id="sym-918153"></a>

## init_TSParams

Shaders/Private/ACES/ACESTonescale.ush, строка 28 · function

```
TSParams init_TSParams(float peakLuminance)
```

AST · строки 28–69

```
31 Объявляет — const float n = peakLuminance;
33 Объявляет — static const float n_r = 100.0;
34 Объявляет — static const float g = 1.15;
35 Объявляет — static const float c = 0.18;
36 Объявляет — static const float c_d = 10.013;
37 Объявляет — static const float w_g = 0.14;
38 Объявляет — static const float t_1 = 0.04;
39 Объявляет — static const float r_hit_min = 128.;
40 Объявляет — static const float r_hit_max = 896.;
43 Объявляет — const float r_hit = r_hit_min + (r_hit_max - r_hit_min) * (log(n/n_r)/log(10000./100.));
44 Объявляет — const float m_0 = (n / n_r);
45 Объявляет — const float m_1 = 0.5 * (m_0 + sqrt(m_0 * (m_0 + 4. * t_1)));
46 Объявляет — const float u = pow((r_hit/m_1)/((r_hit/m_1)+1),g);
47 Объявляет — const float m = m_1 / u;
48 Объявляет — const float w_i = log(n/100.)/log(2.);
49 Объявляет — const float c_t = c_d/n_r * (1. + w_i * w_g);
50 Объявляет — const float g_ip = 0.5 * (c_t + sqrt(c_t * (c_t + 4. * t_1)));
51 Объявляет — const float g_ipp2 = -(m_1 * pow((g_ip/m),(1./g))) / (pow( g_ip/m , 1./g)-1.);
52 Объявляет — const float w_2 = c / g_ipp2;
53 Объявляет — const float s_2 = w_2 * m_1;
54 Объявляет — const float u_2 = pow( (r_hit/m_1)/((r_hit/m_1) + w_2), g);
55 Объявляет — const float m_2 = m_1 / u_2;
57 Объявляет — TSParams TonescaleParams = { n, n_r, g, t_1, c_t, s_2, u_2, m_2 };
68 Возвращает TonescaleParams
```

<a id="sym-918154"></a>

## tonescale_fwd

Shaders/Private/ACES/ACESTonescale.ush, строка 73 · function

```
float tonescale_fwd(float x,TSParams params)
```

AST · строки 73–83

```
79 Объявляет — float f = params.m_2 * pow( max(0.0, x) / (x + params.s_2), params.g);
80 Объявляет — float h = max(0., f * f / (f + params.t_1));
82 Возвращает h * params.n_r
```

<a id="sym-918155"></a>

## tonescale_inv

Shaders/Private/ACES/ACESTonescale.ush, строка 85 · function

```
float tonescale_inv(float Y,TSParams params)
```

AST · строки 85–95

```
90 Объявляет — float Z = max(0., min(params.n / (params.u_2 * params.n_r), Y));
91 Объявляет — float h = (Z + sqrt(Z * (4. * params.t_1 + Z))) / 2.;
92 Объявляет — float f = params.s_2 / (pow((params.m_2 / h), (1. / params.g)) - 1.);
94 Возвращает f
```

<a id="sym-918156"></a>

## radians_to_degrees

Shaders/Private/ACES/ACESUtilities.ush, строка 15 · function

```
float radians_to_degrees(float radians)
```

AST · строки 15–18

```
17 Возвращает radians * 180.0 / PI
```

<a id="sym-918157"></a>

## degrees_to_radians

Shaders/Private/ACES/ACESUtilities.ush, строка 20 · function

```
float degrees_to_radians(float degrees)
```

AST · строки 20–23

```
22 Возвращает degrees / 180.0 * PI
```

<a id="sym-918158"></a>

## copysign

Shaders/Private/ACES/ACESUtilities.ush, строка 25 · function

```
float copysign(float x,float y)
```

AST · строки 25–28

```
27 Возвращает sign(y) * abs(x)
```

<a id="sym-918159"></a>

## copysign

Shaders/Private/ACES/ACESUtilities.ush, строка 30 · function

```
float3 copysign(float3 x,float3 y)
```

AST · строки 30–33

```
32 Возвращает sign(y) * abs(x)
```

<a id="sym-918160"></a>

## smin

Shaders/Private/ACES/ACESUtilities.ush, строка 35 · function

```
float smin(float a,float b,float s)
```

AST · строки 35–39

```
37 Объявляет — float h = max(s - abs(a - b), 0.0) / s;
38 Возвращает min(a, b) - h * h * h * s * (1.0 / 6.0)
```

<a id="sym-918161"></a>

## spow

Shaders/Private/ACES/ACESUtilities.ush, строка 43 · function

```
float spow(float base,float exponent)
```

AST · строки 43–46

```
45 Возвращает (base < 0.0 && exponent != floor(exponent)) ? 0.0 : pow(base, exponent)
```

<a id="sym-918162"></a>

## spow

Shaders/Private/ACES/ACESUtilities.ush, строка 48 · function

```
float3 spow(float3 base,float3 exponent)
```

AST · строки 48–55

```
50 Возвращает float3( spow(base[0], exponent[0]), spow(base[1], exponent[1]), spow(base[2], exponent[2]) )
```

<a id="sym-918163"></a>

## sdiv

Shaders/Private/ACES/ACESUtilities.ush, строка 57 · function

```
float sdiv(float a,float b)
```

AST · строки 57–60

```
59 Возвращает b == 0.0 ? 0.0 : a / b
```

<a id="sym-918164"></a>

## satan2

Shaders/Private/ACES/ACESUtilities.ush, строка 62 · function

```
float satan2(float y,float x)
```

AST · строки 62–65

```
64 Возвращает (x == 0.0 && y == 0.0) ? 0.0 : atan2(y, x)
```

<a id="sym-918165"></a>

## sdiv

Shaders/Private/ACES/ACESUtilities.ush, строка 71 · function

```
float sdiv(float a,float b)
```

AST · строки 71–74

```
73 Возвращает a / b
```

<a id="sym-918166"></a>

## pow10

Shaders/Private/ACES/ACES_v1.3.ush, строка 100 · function

```
float pow10(float x)
```

Возвращает результат pow с аргументами 10, x. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 100–103

```
102 Возвращает pow(10, x)
```

<a id="sym-918167"></a>

## cubic_basis_shaper

Shaders/Private/ACES/ACES_v1.3.ush, строка 106 · function

```
float cubic_basis_shaper(float x,float w)
```

AST · строки 106–150

```
112 Объявляет — float M[4][4] = { { -1. / 6, 3. / 6, -3. / 6, 1. / 6 }, { 3. / 6, -6. / 6, 3. / 6, 0. / 6 }, { -3. / 6, 0. / 6, 3. / 6, 0. / 6 }, { 1. / 6, 4. / 6, 1. / 6, 0. / 6 } };
117 Объявляет — float knots[5] = { -0.5 * w, -0.25 * w, 0, 0.25 * w, 0.5 * w };
119 Объявляет — float y = 0;
120 Если ((x > knots[0]) && (x < knots[4]))
121   Объявляет — float knot_coord = (x - knots[0]) * 4.0 / w;
122   Объявляет — int j = knot_coord;
123   Объявляет — float t = knot_coord - j;
125   Объявляет — float monomials[4] = { t * t * t, t * t, t, 1.0 };
128   Если (j == 3)
129     Записывает в y значение monomials[0] * M[0][0] + monomials[1] * M[1][0] + monomials[2] * M[2][0] + monomials[3] * M[3][0]
132   Иначе
132     Если (j == 2)
133       Записывает в y значение monomials[0] * M[0][1] + monomials[1] * M[1][1] + monomials[2] * M[2][1] + monomials[3] * M[3][1]
136     Иначе
136       Если (j == 1)
137         Записывает в y значение monomials[0] * M[0][2] + monomials[1] * M[1][2] + monomials[2] * M[2][2] + monomials[3] * M[3][2]
140       Иначе
140         Если (j == 0)
141           Записывает в y значение monomials[0] * M[0][3] + monomials[1] * M[1][3] + monomials[2] * M[2][3] + monomials[3] * M[3][3]
144         Иначе
145           Записывает в y значение 0.0
149 Возвращает y * 1.5
```

<a id="sym-918168"></a>

## roll_white_fwd

Shaders/Private/ACES/ACES_v1.3.ush, строка 165 · function

```
float roll_white_fwd(float inValue,float new_wht,float width)
```

AST · строки 165–188

```
171 Объявляет — const float x0 = -1.0;
172 Объявляет — const float x1 = x0 + width;
173 Объявляет — const float y0 = -new_wht;
174 Объявляет — const float y1 = x1;
175 Объявляет — const float m1 = (x1 - x0);
176 Объявляет — const float a = y0 - y1 + m1;
177 Объявляет — const float b = 2 * (y1 - y0) - m1;
178 Объявляет — const float c = y0;
179 Объявляет — const float t = (-inValue - x0) / (x1 - x0);
180 Объявляет — float outValue = 0.0;
181 Если (t < 0.0)
182   Записывает в outValue значение -(t * b + c)
183 Иначе
183   Если (t > 1.0)
184     Записывает в outValue значение inValue
185   Иначе
186     Записывает в outValue значение -((t * a + b) * t + c)
187 Возвращает outValue
```

<a id="sym-918169"></a>

## roll_white_rev

Shaders/Private/ACES/ACES_v1.3.ush, строка 190 · function

```
float roll_white_rev(float inValue,float new_wht,float width)
```

AST · строки 190–216

```
196 Объявляет — const float x0 = -1.0;
197 Объявляет — const float x1 = x0 + width;
198 Объявляет — const float y0 = -new_wht;
199 Объявляет — const float y1 = x1;
200 Объявляет — const float m1 = (x1 - x0);
201 Объявляет — const float a = y0 - y1 + m1;
202 Объявляет — const float b = 2. * (y1 - y0) - m1;
203 Объявляет — float c = y0;
204 Объявляет — float outValue = 0.0;
205 Если (-inValue < y0)
206   Записывает в outValue значение -x0
207 Иначе
207   Если (-inValue > y1)
208     Записывает в outValue значение inValue
209   Иначе
210     Записывает в c значение c + inValue
211     Объявляет — const float discrim = sqrt(b * b - 4. * a * c);
212     Объявляет — const float t = (2. * c) / (-discrim - b);
213     Записывает в outValue значение -((t * (x1 - x0)) + x0)
215 Возвращает outValue
```

<a id="sym-918170"></a>

## limit_to_primaries

Shaders/Private/ACES/ACES_v1.3.ush, строка 218 · function

```
float3 limit_to_primaries(float3 XYZ,FColorSpace LIMITING_PRI)
```

AST · строки 218–235

```
224 Объявляет — float3x3 XYZ_2_LIMITING_PRI_MAT = LIMITING_PRI.XYZtoRGB;
225 Объявляет — float3x3 LIMITING_PRI_2_XYZ_MAT = LIMITING_PRI.RGBtoXYZ;
228 Объявляет — float3 rgb = mul(XYZ_2_LIMITING_PRI_MAT, XYZ);
231 Объявляет — float3 limitedRgb = clamp(rgb, 0.0.xxx, 1.0.xxx);
234 Возвращает mul(LIMITING_PRI_2_XYZ_MAT, limitedRgb)
```

<a id="sym-918171"></a>

## interpolate1D

Shaders/Private/ACES/ACES_v1.3.ush, строка 238 · function

```
float interpolate1D(const float2 table[2],float value)
```

AST · строки 238–242

```
240 Объявляет — float t = saturate((value - table[0].x) / (table[1].x - table[0].x));
241 Возвращает lerp(table[0].y, table[1].y, t)
```

<a id="sym-918172"></a>

## lookup_ACESmin

Shaders/Private/ACES/ACES_v1.3.ush, строка 245 · function

```
float lookup_ACESmin(float minLum)
```

AST · строки 245–251

```
247 Объявляет — const float2 minTable[2] = { float2(log10(MIN_LUM_RRT), MIN_STOP_RRT), float2(log10(MIN_LUM_SDR), MIN_STOP_SDR) };
250 Возвращает 0.18 * pow(2., interpolate1D(minTable, log10(minLum)))
```

<a id="sym-918173"></a>

## lookup_ACESmax

Shaders/Private/ACES/ACES_v1.3.ush, строка 253 · function

```
float lookup_ACESmax(float maxLum)
```

AST · строки 253–259

```
255 Объявляет — const float2 maxTable[2] = { float2(log10(MAX_LUM_SDR), MAX_STOP_SDR), float2(log10(MAX_LUM_RRT), MAX_STOP_RRT) };
258 Возвращает 0.18 * pow(2., interpolate1D(maxTable, log10(maxLum)))
```

<a id="sym-918174"></a>

## init_coefsLow

Shaders/Private/ACES/ACES_v1.3.ush, строка 277 · function

```
void init_coefsLow(TsPoint TsPointLow,TsPoint TsPointMid,out float coefsLow[5])
```

AST · строки 277–304

```
284 Объявляет — float knotIncLow = (log10(TsPointMid.x) - log10(TsPointLow.x)) / 3.;
288 Записывает в coefsLow[0] значение (TsPointLow.slope * (log10(TsPointLow.x) - 0.5 * knotIncLow)) + (log10(TsPointLow.y) - TsPointLow.slope * log10(TsPointLow.x))
289 Записывает в coefsLow[1] значение (TsPointLow.slope * (log10(TsPointLow.x) + 0.5 * knotIncLow)) + (log10(TsPointLow.y) - TsPointLow.slope * log10(TsPointLow.x))
296 Записывает в coefsLow[3] значение (TsPointMid.slope * (log10(TsPointMid.x) - 0.5 * knotIncLow)) + (log10(TsPointMid.y) - TsPointMid.slope * log10(TsPointMid.x))
297 Записывает в coefsLow[4] значение (TsPointMid.slope * (log10(TsPointMid.x) + 0.5 * knotIncLow)) + (log10(TsPointMid.y) - TsPointMid.slope * log10(TsPointMid.x))
300 Объявляет — float2 bendsLow[2] = { float2(MIN_STOP_RRT, 0.18), float2(MIN_STOP_SDR, 0.35) };
302 Объявляет — float pctLow = interpolate1D(bendsLow, log2(TsPointLow.x / 0.18));
303 Записывает в coefsLow[2] значение log10(TsPointLow.y) + pctLow * (log10(TsPointMid.y) - log10(TsPointLow.y))
```

<a id="sym-918175"></a>

## init_coefsHigh

Shaders/Private/ACES/ACES_v1.3.ush, строка 306 · function

```
void init_coefsHigh(TsPoint TsPointMid,TsPoint TsPointMax,out float coefsHigh[5])
```

AST · строки 306–333

```
313 Объявляет — float knotIncHigh = (log10(TsPointMax.x) - log10(TsPointMid.x)) / 3.;
317 Записывает в coefsHigh[0] значение (TsPointMid.slope * (log10(TsPointMid.x) - 0.5 * knotIncHigh)) + (log10(TsPointMid.y) - TsPointMid.slope * log10(TsPointMid.x))
318 Записывает в coefsHigh[1] значение (TsPointMid.slope * (log10(TsPointMid.x) + 0.5 * knotIncHigh)) + (log10(TsPointMid.y) - TsPointMid.slope * log10(TsPointMid.x))
321 Записывает в coefsHigh[3] значение (TsPointMax.slope * (log10(TsPointMax.x) - 0.5 * knotIncHigh)) + (log10(TsPointMax.y) - TsPointMax.slope * log10(TsPointMax.x))
322 Записывает в coefsHigh[4] значение (TsPointMax.slope * (log10(TsPointMax.x) + 0.5 * knotIncHigh)) + (log10(TsPointMax.y) - TsPointMax.slope * log10(TsPointMax.x))
329 Объявляет — float2 bendsHigh[2] = { float2(MAX_STOP_SDR, 0.89) , float2(MAX_STOP_RRT, 0.90) };
331 Объявляет — float pctHigh = interpolate1D(bendsHigh, log2(TsPointMax.x / 0.18));
332 Записывает в coefsHigh[2] значение log10(TsPointMid.y) + pctHigh * (log10(TsPointMax.y) - log10(TsPointMid.y))
```

<a id="sym-918176"></a>

## shift

Shaders/Private/ACES/ACES_v1.3.ush, строка 335 · function

```
float shift(float inValue,float expShift)
```

AST · строки 335–338

```
337 Возвращает pow(2., (log2(inValue) - expShift))
```

<a id="sym-918177"></a>

## init_TsParams

Shaders/Private/ACES/ACES_v1.3.ush, строка 340 · function

```
TsParams init_TsParams(float minLum,float maxLum,float expShift=0)
```

AST · строки 340–366

```
346 Объявляет — TsPoint MIN_PT = { lookup_ACESmin(minLum), minLum, 0.0 };
347 Объявляет — TsPoint MID_PT = { 0.18, 4.8, 1.55 };
348 Объявляет — TsPoint MAX_PT = { lookup_ACESmax(maxLum), maxLum, 0.0 };
349 Объявляет — float cLow[5];
350 Вызывает init_coefsLow(MIN_PT, MID_PT, cLow)
351 Объявляет — float cHigh[5];
352 Вызывает init_coefsHigh(MID_PT, MAX_PT, cHigh)
353 Записывает в MIN_PT.x значение shift(lookup_ACESmin(minLum), expShift)
354 Записывает в MID_PT.x значение shift(0.18, expShift)
355 Записывает в MAX_PT.x значение shift(lookup_ACESmax(maxLum), expShift)
357 Объявляет — TsParams P = { {MIN_PT.x, MIN_PT.y, MIN_PT.slope}, {MID_PT.x, MID_PT.y, MID_PT.slope}, {MAX_PT.x, MAX_PT.y, MAX_PT.slope}, {cLow[0], cLow[1], cLow[2], cLow[3], cLow[4], cLow[4]}, {cHigh[0], cHigh[1], cHigh[2], cHigh[3], cHigh[4], cHigh[4]} };
365 Возвращает P
```

<a id="sym-918178"></a>

## ssts

Shaders/Private/ACES/ACES_v1.3.ush, строка 368 · function

```
float ssts(const float x,const TsParams C)
```

AST · строки 368–419

```
374 Объявляет — const int N_KNOTS_LOW = 4;
375 Объявляет — const int N_KNOTS_HIGH = 4;
379 Объявляет — float logx = log10(max(x, 1e-10));
380 Объявляет — float logy;
382 Если (logx <= log10(C.Min.x))
384   Записывает в logy значение logx * C.Min.slope + (log10(C.Min.y) - C.Min.slope * log10(C.Min.x))
387 Иначе
387   Если ((logx > log10(C.Min.x)) && (logx < log10(C.Mid.x)))
389     Объявляет — float knot_coord = (N_KNOTS_LOW - 1) * (logx - log10(C.Min.x)) / (log10(C.Mid.x) - log10(C.Min.x));
390     Объявляет — int j = knot_coord;
391     Объявляет — float t = knot_coord - j;
393     Объявляет — float3 cf = { C.coefsLow[j], C.coefsLow[j + 1], C.coefsLow[j + 2] };
395     Объявляет — float3 monomials = { t * t, t, 1.0 };
396     Записывает в logy значение dot(monomials, mul(cf, M1))
399   Иначе
399     Если ((logx >= log10(C.Mid.x)) && (logx < log10(C.Max.x)))
401       Объявляет — float knot_coord = (N_KNOTS_HIGH - 1) * (logx - log10(C.Mid.x)) / (log10(C.Max.x) - log10(C.Mid.x));
402       Объявляет — int j = knot_coord;
403       Объявляет — float t = knot_coord - j;
405       Объявляет — float3 cf = { C.coefsHigh[j], C.coefsHigh[j + 1], C.coefsHigh[j + 2] };
407       Объявляет — float3 monomials = { t * t, t, 1.0 };
408       Записывает в logy значение dot(monomials, mul(cf, M1))
411     Иначе
413       Записывает в logy значение logx * C.Max.slope + (log10(C.Max.y) - C.Max.slope * log10(C.Max.x))
417 Возвращает pow10(logy)
```

<a id="sym-918179"></a>

## inv_ssts

Shaders/Private/ACES/ACES_v1.3.ush, строка 421 · function

```
float inv_ssts(const float y,const TsParams C)
```

AST · строки 421–523

```
427 Объявляет — const int N_KNOTS_LOW = 4;
428 Объявляет — const int N_KNOTS_HIGH = 4;
430 Объявляет — const float KNOT_INC_LOW = (log10(C.Mid.x) - log10(C.Min.x)) / (N_KNOTS_LOW - 1.);
431 Объявляет — const float KNOT_INC_HIGH = (log10(C.Max.x) - log10(C.Mid.x)) / (N_KNOTS_HIGH - 1.);
434 Объявляет — float KNOT_Y_LOW[N_KNOTS_LOW];
437 Цикл — for (int i = 0; i < N_KNOTS_LOW; i = i + 1)
438   Записывает в KNOT_Y_LOW[i] значение (C.coefsLow[i] + C.coefsLow[i + 1]) / 2.
439 Операция — ;
443 Объявляет — float KNOT_Y_HIGH[N_KNOTS_HIGH];
446 Цикл — for (int i = 0; i < N_KNOTS_HIGH; i = i + 1)
447   Записывает в KNOT_Y_HIGH[i] значение (C.coefsHigh[i] + C.coefsHigh[i + 1]) / 2.
448 Операция — ;
451 Объявляет — float logy = log10(max(y, 1e-10));
453 Объявляет — float logx;
454 Если (logy <= log10(C.Min.y))
456   Записывает в logx значение log10(C.Min.x)
459 Иначе
459   Если ((logy > log10(C.Min.y)) && (logy <= log10(C.Mid.y)))
461     Объявляет — int j;
462     Объявляет — float3 cf;
463     Если (logy > KNOT_Y_LOW[0] && logy <= KNOT_Y_LOW[1])
464       Записывает в cf[0] значение C.coefsLow[0]
464       Записывает в cf[1] значение C.coefsLow[1]
464       Записывает в cf[2] значение C.coefsLow[2]
464       Записывает в j значение 0
466     Иначе
466       Если (logy > KNOT_Y_LOW[1] && logy <= KNOT_Y_LOW[2])
467         Записывает в cf[0] значение C.coefsLow[1]
467         Записывает в cf[1] значение C.coefsLow[2]
467         Записывает в cf[2] значение C.coefsLow[3]
467         Записывает в j значение 1
469       Иначе
469         Если (logy > KNOT_Y_LOW[2] && logy <= KNOT_Y_LOW[3])
470           Записывает в cf[0] значение C.coefsLow[2]
470           Записывает в cf[1] значение C.coefsLow[3]
470           Записывает в cf[2] значение C.coefsLow[4]
470           Записывает в j значение 2
473     Объявляет — const float3 tmp = mul(cf, M1);
475     Объявляет — float a = tmp[0];
476     Объявляет — float b = tmp[1];
477     Объявляет — float c = tmp[2];
478     Записывает в c значение c - logy
480     Объявляет — const float d = sqrt(b * b - 4. * a * c);
482     Объявляет — const float t = (2. * c) / (-d - b);
484     Записывает в logx значение log10(C.Min.x) + (t + j) * KNOT_INC_LOW
487   Иначе
487     Если ((logy > log10(C.Mid.y)) && (logy < log10(C.Max.y)))
489       Объявляет — int j;
490       Объявляет — float3 cf;
491       Если (logy >= KNOT_Y_HIGH[0] && logy <= KNOT_Y_HIGH[1])
492         Записывает в cf[0] значение C.coefsHigh[0]
492         Записывает в cf[1] значение C.coefsHigh[1]
492         Записывает в cf[2] значение C.coefsHigh[2]
492         Записывает в j значение 0
494       Иначе
494         Если (logy > KNOT_Y_HIGH[1] && logy <= KNOT_Y_HIGH[2])
495           Записывает в cf[0] значение C.coefsHigh[1]
495           Записывает в cf[1] значение C.coefsHigh[2]
495           Записывает в cf[2] значение C.coefsHigh[3]
495           Записывает в j значение 1
497         Иначе
497           Если (logy > KNOT_Y_HIGH[2] && logy <= KNOT_Y_HIGH[3])
498             Записывает в cf[0] значение C.coefsHigh[2]
498             Записывает в cf[1] значение C.coefsHigh[3]
498             Записывает в cf[2] значение C.coefsHigh[4]
498             Записывает в j значение 2
501       Объявляет — const float3 tmp = mul(cf, M1);
503       Объявляет — float a = tmp[0];
504       Объявляет — float b = tmp[1];
505       Объявляет — float c = tmp[2];
506       Записывает в c значение c - logy
508       Объявляет — const float d = sqrt(b * b - 4. * a * c);
510       Объявляет — const float t = (2. * c) / (-d - b);
512       Записывает в logx значение log10(C.Mid.x) + (t + j) * KNOT_INC_HIGH
515     Иначе
517       Записывает в logx значение log10(C.Max.x)
521 Возвращает pow10(logx)
```

<a id="sym-918180"></a>

## ssts_f3

Shaders/Private/ACES/ACES_v1.3.ush, строка 525 · function

```
float3 ssts_f3(const float3 x,const TsParams C)
```

AST · строки 525–537

```
531 Объявляет — float3 outValue;
532 Записывает в outValue[0] значение ssts(x[0], C)
533 Записывает в outValue[1] значение ssts(x[1], C)
534 Записывает в outValue[2] значение ssts(x[2], C)
536 Возвращает outValue
```

<a id="sym-918181"></a>

## inv_ssts_f3

Shaders/Private/ACES/ACES_v1.3.ush, строка 539 · function

```
float3 inv_ssts_f3(const float3 x,const TsParams C)
```

AST · строки 539–551

```
545 Объявляет — float3 outValue;
546 Записывает в outValue[0] значение inv_ssts(x[0], C)
547 Записывает в outValue[1] значение inv_ssts(x[1], C)
548 Записывает в outValue[2] значение inv_ssts(x[2], C)
550 Возвращает outValue
```

<a id="sym-918182"></a>

## moncurve_f

Shaders/Private/ACES/ACES_v1.3.ush, строка 553 · function

```
float moncurve_f(float x,float gamma,float offs)
```

AST · строки 553–564

```
556 Объявляет — float y;
557 Объявляет — const float fs = ((gamma - 1.0) / offs) * pow(offs * gamma / ((gamma - 1.0) * (1.0 + offs)), gamma);
558 Объявляет — const float xb = offs / (gamma - 1.0);
559 Если (x >= xb)
560   Записывает в y значение pow((x + offs) / (1.0 + offs), gamma)
561 Иначе
562   Записывает в y значение x * fs
563 Возвращает y
```

<a id="sym-918183"></a>

## moncurve_r

Shaders/Private/ACES/ACES_v1.3.ush, строка 566 · function

```
float moncurve_r(float y,float gamma,float offs)
```

AST · строки 566–577

```
569 Объявляет — float x;
570 Объявляет — const float yb = pow(offs * gamma / ((gamma - 1.0) * (1.0 + offs)), gamma);
571 Объявляет — const float rs = pow((gamma - 1.0) / offs, gamma - 1.0) * pow((1.0 + offs) / gamma, gamma);
572 Если (y >= yb)
573   Записывает в x значение (1.0 + offs) * pow(y, 1.0 / gamma) - offs
574 Иначе
575   Записывает в x значение y * rs
576 Возвращает x
```

<a id="sym-918184"></a>

## moncurve_f_f3

Shaders/Private/ACES/ACES_v1.3.ush, строка 579 · function

```
float3 moncurve_f_f3(float3 x,float gamma,float offs)
```

AST · строки 579–586

```
581 Объявляет — float3 y;
582 Записывает в y[0] значение moncurve_f(x[0], gamma, offs)
583 Записывает в y[1] значение moncurve_f(x[1], gamma, offs)
584 Записывает в y[2] значение moncurve_f(x[2], gamma, offs)
585 Возвращает y
```

<a id="sym-918185"></a>

## moncurve_r_f3

Shaders/Private/ACES/ACES_v1.3.ush, строка 588 · function

```
float3 moncurve_r_f3(float3 y,float gamma,float offs)
```

AST · строки 588–595

```
590 Объявляет — float3 x;
591 Записывает в x[0] значение moncurve_r(y[0], gamma, offs)
592 Записывает в x[1] значение moncurve_r(y[1], gamma, offs)
593 Записывает в x[2] значение moncurve_r(y[2], gamma, offs)
594 Возвращает x
```

<a id="sym-918186"></a>

## bt1886_f

Shaders/Private/ACES/ACES_v1.3.ush, строка 597 · function

```
float bt1886_f(float V,float gamma,float Lw,float Lb)
```

AST · строки 597–605

```
601 Объявляет — float a = pow(pow(Lw, 1. / gamma) - pow(Lb, 1. / gamma), gamma);
602 Объявляет — float b = pow(Lb, 1. / gamma) / (pow(Lw, 1. / gamma) - pow(Lb, 1. / gamma));
603 Объявляет — float L = a * pow(max(V + b, 0.), gamma);
604 Возвращает L
```

<a id="sym-918187"></a>

## bt1886_r

Shaders/Private/ACES/ACES_v1.3.ush, строка 607 · function

```
float bt1886_r(float L,float gamma,float Lw,float Lb)
```

AST · строки 607–615

```
611 Объявляет — float a = pow(pow(Lw, 1. / gamma) - pow(Lb, 1. / gamma), gamma);
612 Объявляет — float b = pow(Lb, 1. / gamma) / (pow(Lw, 1. / gamma) - pow(Lb, 1. / gamma));
613 Объявляет — float V = pow(max(L / a, 0.), 1. / gamma) - b;
614 Возвращает V
```

<a id="sym-918188"></a>

## bt1886_f_f3

Shaders/Private/ACES/ACES_v1.3.ush, строка 617 · function

```
float3 bt1886_f_f3(float3 V,float gamma,float Lw,float Lb)
```

AST · строки 617–624

```
619 Объявляет — float3 L;
620 Записывает в L[0] значение bt1886_f(V[0], gamma, Lw, Lb)
621 Записывает в L[1] значение bt1886_f(V[1], gamma, Lw, Lb)
622 Записывает в L[2] значение bt1886_f(V[2], gamma, Lw, Lb)
623 Возвращает L
```

<a id="sym-918189"></a>

## bt1886_r_f3

Shaders/Private/ACES/ACES_v1.3.ush, строка 626 · function

```
float3 bt1886_r_f3(float3 L,float gamma,float Lw,float Lb)
```

AST · строки 626–633

```
628 Объявляет — float3 V;
629 Записывает в V[0] значение bt1886_r(L[0], gamma, Lw, Lb)
630 Записывает в V[1] значение bt1886_r(L[1], gamma, Lw, Lb)
631 Записывает в V[2] значение bt1886_r(L[2], gamma, Lw, Lb)
632 Возвращает V
```

<a id="sym-918190"></a>

## smpteRange_to_fullRange

Shaders/Private/ACES/ACES_v1.3.ush, строка 637 · function

```
float smpteRange_to_fullRange(float inValue)
```

AST · строки 637–643

```
639 Объявляет — const float REFBLACK = (64. / 1023.);
640 Объявляет — const float REFWHITE = (940. / 1023.);
642 Возвращает ((inValue - REFBLACK) / (REFWHITE - REFBLACK))
```

<a id="sym-918191"></a>

## fullRange_to_smpteRange

Shaders/Private/ACES/ACES_v1.3.ush, строка 645 · function

```
float fullRange_to_smpteRange(float inValue)
```

AST · строки 645–651

```
647 Объявляет — const float REFBLACK = (64. / 1023.);
648 Объявляет — const float REFWHITE = (940. / 1023.);
650 Возвращает (inValue * (REFWHITE - REFBLACK) + REFBLACK)
```

<a id="sym-918192"></a>

## smpteRange_to_fullRange_f3

Shaders/Private/ACES/ACES_v1.3.ush, строка 653 · function

```
float3 smpteRange_to_fullRange_f3(float3 rgbIn)
```

AST · строки 653–661

```
655 Объявляет — float3 rgbOut;
656 Записывает в rgbOut[0] значение smpteRange_to_fullRange(rgbIn[0])
657 Записывает в rgbOut[1] значение smpteRange_to_fullRange(rgbIn[1])
658 Записывает в rgbOut[2] значение smpteRange_to_fullRange(rgbIn[2])
660 Возвращает rgbOut
```

<a id="sym-918193"></a>

## fullRange_to_smpteRange_f3

Shaders/Private/ACES/ACES_v1.3.ush, строка 663 · function

```
float3 fullRange_to_smpteRange_f3(float3 rgbIn)
```

AST · строки 663–671

```
665 Объявляет — float3 rgbOut;
666 Записывает в rgbOut[0] значение fullRange_to_smpteRange(rgbIn[0])
667 Записывает в rgbOut[1] значение fullRange_to_smpteRange(rgbIn[1])
668 Записывает в rgbOut[2] значение fullRange_to_smpteRange(rgbIn[2])
670 Возвращает rgbOut
```

<a id="sym-918194"></a>

## ST2084_2_Y

Shaders/Private/ACES/ACES_v1.3.ush, строка 688 · function

```
float ST2084_2_Y(float N)
```

AST · строки 688–699

```
692 Объявляет — float Np = pow(N, 1.0 / pq_m2);
693 Объявляет — float L = Np - pq_c1;
694 Если (L < 0.0)
695   Записывает в L значение 0.0
696 Записывает в L значение L / (pq_c2 - pq_c3 * Np)
697 Записывает в L значение pow(L, 1.0 / pq_m1)
698 Возвращает L * pq_C
```

<a id="sym-918195"></a>

## Y_2_ST2084

Shaders/Private/ACES/ACES_v1.3.ush, строка 705 · function

```
float Y_2_ST2084(float C)
```

AST · строки 705–715

```
710 Объявляет — float L = C / pq_C;
711 Объявляет — float Lm = pow(L, pq_m1);
712 Объявляет — float N = (pq_c1 + pq_c2 * Lm) / (1.0 + pq_c3 * Lm);
713 Записывает в N значение pow(N, pq_m2)
714 Возвращает N
```

<a id="sym-918196"></a>

## Y_2_ST2084_f3

Shaders/Private/ACES/ACES_v1.3.ush, строка 717 · function

```
float3 Y_2_ST2084_f3(float3 inValue)
```

AST · строки 717–727

```
721 Объявляет — float3 outValue;
722 Записывает в outValue[0] значение Y_2_ST2084(inValue[0])
723 Записывает в outValue[1] значение Y_2_ST2084(inValue[1])
724 Записывает в outValue[2] значение Y_2_ST2084(inValue[2])
726 Возвращает outValue
```

<a id="sym-918197"></a>

## ST2084_2_Y_f3

Shaders/Private/ACES/ACES_v1.3.ush, строка 729 · function

```
float3 ST2084_2_Y_f3(float3 inValue)
```

AST · строки 729–739

```
733 Объявляет — float3 outValue;
734 Записывает в outValue[0] значение ST2084_2_Y(inValue[0])
735 Записывает в outValue[1] значение ST2084_2_Y(inValue[1])
736 Записывает в outValue[2] значение ST2084_2_Y(inValue[2])
738 Возвращает outValue
```

<a id="sym-918198"></a>

## ST2084_2_HLG_1000nits_f3

Shaders/Private/ACES/ACES_v1.3.ush, строка 742 · function

```
float3 ST2084_2_HLG_1000nits_f3(float3 PQ)
```

AST · строки 742–798

```
745 Объявляет — float3 displayLinear = ST2084_2_Y_f3(PQ);
749 Объявляет — float Y_d = 0.2627 * displayLinear[0] + 0.6780 * displayLinear[1] + 0.0593 * displayLinear[2];
750 Объявляет — const float L_w = 1000.;
751 Объявляет — const float L_b = 0.;
752 Объявляет — const float alpha = (L_w - L_b);
753 Объявляет — const float beta = L_b;
754 Объявляет — const float gamma = 1.2;
756 Объявляет — float3 sceneLinear;
757 Если (Y_d == 0.)
762   Записывает в sceneLinear[0] значение 0.
763   Записывает в sceneLinear[1] значение 0.
764   Записывает в sceneLinear[2] значение 0.
766 Иначе
767   Записывает в sceneLinear[0] значение pow((Y_d - beta) / alpha, (1. - gamma) / gamma) * ((displayLinear[0] - beta) / alpha)
768   Записывает в sceneLinear[1] значение pow((Y_d - beta) / alpha, (1. - gamma) / gamma) * ((displayLinear[1] - beta) / alpha)
769   Записывает в sceneLinear[2] значение pow((Y_d - beta) / alpha, (1. - gamma) / gamma) * ((displayLinear[2] - beta) / alpha)
773 Объявляет — const float a = 0.17883277;
774 Объявляет — const float b = 0.28466892;
775 Объявляет — const float c = 0.55991073;
777 Объявляет — float3 HLG;
778 Если (sceneLinear[0] <= 1. / 12)
779   Записывает в HLG[0] значение sqrt(3. * sceneLinear[0])
781 Иначе
782   Записывает в HLG[0] значение a * log(12. * sceneLinear[0] - b) + c
784 Если (sceneLinear[1] <= 1. / 12)
785   Записывает в HLG[1] значение sqrt(3. * sceneLinear[1])
787 Иначе
788   Записывает в HLG[1] значение a * log(12. * sceneLinear[1] - b) + c
790 Если (sceneLinear[2] <= 1. / 12)
791   Записывает в HLG[2] значение sqrt(3. * sceneLinear[2])
793 Иначе
794   Записывает в HLG[2] значение a * log(12. * sceneLinear[2] - b) + c
797 Возвращает HLG
```

<a id="sym-918199"></a>

## HLG_2_ST2084_1000nits_f3

Shaders/Private/ACES/ACES_v1.3.ush, строка 802 · function

```
float3 HLG_2_ST2084_1000nits_f3(float3 HLG)
```

AST · строки 802–848

```
804 Объявляет — const float a = 0.17883277;
805 Объявляет — const float b = 0.28466892;
806 Объявляет — const float c = 0.55991073;
808 Объявляет — const float L_w = 1000.;
809 Объявляет — const float L_b = 0.;
810 Объявляет — const float alpha = (L_w - L_b);
811 Объявляет — const float beta = L_b;
812 Объявляет — const float gamma = 1.2;
816 Объявляет — float3 sceneLinear;
817 Если (HLG[0] >= 0. && HLG[0] <= 0.5)
818   Записывает в sceneLinear[0] значение pow(HLG[0], 2.) / 3.
820 Иначе
821   Записывает в sceneLinear[0] значение (exp((HLG[0] - c) / a) + b) / 12.
823 Если (HLG[1] >= 0. && HLG[1] <= 0.5)
824   Записывает в sceneLinear[1] значение pow(HLG[1], 2.) / 3.
826 Иначе
827   Записывает в sceneLinear[1] значение (exp((HLG[1] - c) / a) + b) / 12.
829 Если (HLG[2] >= 0. && HLG[2] <= 0.5)
830   Записывает в sceneLinear[2] значение pow(HLG[2], 2.) / 3.
832 Иначе
833   Записывает в sceneLinear[2] значение (exp((HLG[2] - c) / a) + b) / 12.
836 Объявляет — float Y_s = 0.2627 * sceneLinear[0] + 0.6780 * sceneLinear[1] + 0.0593 * sceneLinear[2];
839 Объявляет — float3 displayLinear;
840 Записывает в displayLinear[0] значение alpha * pow(Y_s, gamma - 1.) * sceneLinear[0] + beta
841 Записывает в displayLinear[1] значение alpha * pow(Y_s, gamma - 1.) * sceneLinear[1] + beta
842 Записывает в displayLinear[2] значение alpha * pow(Y_s, gamma - 1.) * sceneLinear[2] + beta
845 Объявляет — float3 PQ = Y_2_ST2084_f3(displayLinear);
847 Возвращает PQ
```

<a id="sym-918200"></a>

## rrt_sweeteners

Shaders/Private/ACES/ACES_v1.3.ush, строка 883 · function

```
float3 rrt_sweeteners(float3 inValue)
```

AST · строки 883–910

```
885 Объявляет — float3 aces = inValue;
888 Объявляет — float saturation = rgb_2_saturation(aces);
889 Объявляет — float ycIn = rgb_2_yc(aces);
890 Объявляет — float s = sigmoid_shaper((saturation - 0.4) / 0.2);
891 Объявляет — float addedGlow = 1 + glow_fwd(ycIn, RRT_GLOW_GAIN * s, RRT_GLOW_MID);
892 Обновляет aces операцией *= с addedGlow
895 Объявляет — float hue = rgb_2_hue(aces);
896 Объявляет — float centeredHue = center_hue(hue, RRT_RED_HUE);
897 Объявляет — float hueWeight = cubic_basis_shaper(centeredHue, RRT_RED_WIDTH);
899 Обновляет aces.r операцией += с hueWeight * saturation * (RRT_RED_PIVOT - aces.r) * (1. - RRT_RED_SCALE)
902 Записывает в aces значение clamp(aces, 0, HALF_POS_INF)
903 Объявляет — float3 rgbPre = mul(AP0_2_AP1_MAT, aces);
904 Записывает в rgbPre значение clamp(rgbPre, 0, HALF_MAX)
908 Записывает в rgbPre значение lerp(dot(rgbPre, AP1_RGB2Y).xxx, rgbPre, RRT_SAT_FACTOR)
909 Возвращает rgbPre
```

<a id="sym-918201"></a>

## inv_rrt_sweeteners

Shaders/Private/ACES/ACES_v1.3.ush, строка 912 · function

```
float3 inv_rrt_sweeteners(float3 inValue)
```

AST · строки 912–953

```
914 Объявляет — float3 rgbPost = inValue;
917 Записывает в rgbPost значение mul(RRT_SAT_MAT_INV, rgbPost)
919 Записывает в rgbPost значение clamp(rgbPost, 0.0.xxx, HALF_MAX.xxx)
922 Объявляет — float3 aces = mul(AP1_2_AP0_MAT, rgbPost);
924 Записывает в aces значение clamp(aces, 0.0.xxx, HALF_MAX.xxx)
927 Объявляет — float hue = rgb_2_hue(aces);
928 Объявляет — float centeredHue = center_hue(hue, RRT_RED_HUE);
929 Объявляет — float hueWeight = cubic_basis_shaper(centeredHue, RRT_RED_WIDTH);
931 Объявляет — float minChan;
932 Если (centeredHue < 0)
933   Записывает в minChan значение aces[1]
935 Иначе
936   Записывает в minChan значение aces[2]
939 Объявляет — float a = hueWeight * (1. - RRT_RED_SCALE) - 1.;
940 Объявляет — float b = aces[0] - hueWeight * (RRT_RED_PIVOT + minChan) * (1. - RRT_RED_SCALE);
941 Объявляет — float c = hueWeight * RRT_RED_PIVOT * minChan * (1. - RRT_RED_SCALE);
943 Записывает в aces[0] значение (-b - sqrt(b * b - 4. * a * c)) / (2. * a)
946 Объявляет — float saturation = rgb_2_saturation(aces);
947 Объявляет — float ycOut = rgb_2_yc(aces);
948 Объявляет — float s = sigmoid_shaper((saturation - 0.4) / 0.2);
949 Объявляет — float reducedGlow = 1. + glow_inv(ycOut, RRT_GLOW_GAIN * s, RRT_GLOW_MID);
951 Обновляет aces операцией *= с reducedGlow
952 Возвращает aces
```

<a id="sym-918202"></a>

## Y_2_linCV

Shaders/Private/ACES/ACES_v1.3.ush, строка 955 · function

```
float Y_2_linCV(float Y,float Ymax,float Ymin)
```

AST · строки 955–958

```
957 Возвращает (Y - Ymin) / (Ymax - Ymin)
```

<a id="sym-918203"></a>

## linCV_2_Y

Shaders/Private/ACES/ACES_v1.3.ush, строка 960 · function

```
float linCV_2_Y(float linCV,float Ymax,float Ymin)
```

AST · строки 960–963

```
962 Возвращает linCV * (Ymax - Ymin) + Ymin
```

<a id="sym-918204"></a>

## Y_2_linCV_f3

Shaders/Private/ACES/ACES_v1.3.ush, строка 965 · function

```
float3 Y_2_linCV_f3(float3 Y,float Ymax,float Ymin)
```

AST · строки 965–972

```
967 Объявляет — float3 linCV;
968 Записывает в linCV[0] значение Y_2_linCV(Y[0], Ymax, Ymin)
969 Записывает в linCV[1] значение Y_2_linCV(Y[1], Ymax, Ymin)
970 Записывает в linCV[2] значение Y_2_linCV(Y[2], Ymax, Ymin)
971 Возвращает linCV
```

<a id="sym-918205"></a>

## linCV_2_Y_f3

Shaders/Private/ACES/ACES_v1.3.ush, строка 974 · function

```
float3 linCV_2_Y_f3(float3 linCV,float Ymax,float Ymin)
```

AST · строки 974–981

```
976 Объявляет — float3 Y;
977 Записывает в Y[0] значение linCV_2_Y(linCV[0], Ymax, Ymin)
978 Записывает в Y[1] значение linCV_2_Y(linCV[1], Ymax, Ymin)
979 Записывает в Y[2] значение linCV_2_Y(linCV[2], Ymax, Ymin)
980 Возвращает Y
```

<a id="sym-918206"></a>

## darkSurround_to_dimSurround

Shaders/Private/ACES/ACES_v1.3.ush, строка 986 · function

```
float3 darkSurround_to_dimSurround(float3 linearCV)
```

AST · строки 986–996

```
988 Объявляет — float3 XYZ = mul(AP1_2_XYZ_MAT, linearCV);
990 Объявляет — float3 xyY = XYZ_2_xyY(XYZ);
991 Записывает в xyY[2] значение clamp(xyY[2], 0., HALF_POS_INF)
992 Записывает в xyY[2] значение pow(xyY[2], DIM_SURROUND_GAMMA)
993 Записывает в XYZ значение xyY_2_XYZ(xyY)
995 Возвращает mul(XYZ_2_AP1_MAT, XYZ)
```

<a id="sym-918207"></a>

## dimSurround_to_darkSurround

Shaders/Private/ACES/ACES_v1.3.ush, строка 998 · function

```
float3 dimSurround_to_darkSurround(float3 linearCV)
```

AST · строки 998–1008

```
1000 Объявляет — float3 XYZ = mul(AP1_2_XYZ_MAT, linearCV);
1002 Объявляет — float3 xyY = XYZ_2_xyY(XYZ);
1003 Записывает в xyY[2] значение clamp(xyY[2], 0., HALF_POS_INF)
1004 Записывает в xyY[2] значение pow(xyY[2], 1. / DIM_SURROUND_GAMMA)
1005 Записывает в XYZ значение xyY_2_XYZ(xyY)
1007 Возвращает mul(XYZ_2_AP1_MAT, XYZ)
```

<a id="sym-918208"></a>

## dark_to_dim

Shaders/Private/ACES/ACES_v1.3.ush, строка 1010 · function

```
float3 dark_to_dim(float3 XYZ)
```

AST · строки 1010–1016

```
1012 Объявляет — float3 xyY = XYZ_2_xyY(XYZ);
1013 Записывает в xyY[2] значение clamp(xyY[2], 0., HALF_POS_INF)
1014 Записывает в xyY[2] значение pow(xyY[2], DIM_SURROUND_GAMMA)
1015 Возвращает xyY_2_XYZ(xyY)
```

<a id="sym-918209"></a>

## dim_to_dark

Shaders/Private/ACES/ACES_v1.3.ush, строка 1018 · function

```
float3 dim_to_dark(float3 XYZ)
```

AST · строки 1018–1024

```
1020 Объявляет — float3 xyY = XYZ_2_xyY(XYZ);
1021 Записывает в xyY[2] значение clamp(xyY[2], 0., HALF_POS_INF)
1022 Записывает в xyY[2] значение pow(xyY[2], 1. / DIM_SURROUND_GAMMA)
1023 Возвращает xyY_2_XYZ(xyY)
```

<a id="sym-918210"></a>

## outputTransform

Shaders/Private/ACES/ACES_v1.3.ush, строка 1026 · function

```
float3 outputTransform(float3 inValue,TsParams PARAMS,FColorSpace DISPLAY_PRI,FColorSpace LIMITING_PRI,int EOTF,int SURROUND,bool STRETCH_BLACK=true,bool D60_SIM=false,bool LEGAL_RANGE=false)
```

AST · строки 1026–1201

```
1039 Объявляет — float3x3 XYZ_2_DISPLAY_PRI_MAT = DISPLAY_PRI.XYZtoRGB;
1046 Объявляет — float Y_MIN = PARAMS.Min.y;
1047 Объявляет — float Y_MAX = PARAMS.Max.y;
1050 Объявляет — float3 rgbPre = rrt_sweeteners(inValue);
1053 Объявляет — float3 rgbPost = ssts_f3(rgbPre, PARAMS);
1058 Объявляет — float3 linearCV = Y_2_linCV_f3(rgbPost, Y_MAX, Y_MIN);
1061 Объявляет — float3 XYZ = mul(AP1_2_XYZ_MAT, linearCV);
1074 Если (SURROUND == 0)
1080 Иначе
1080   Если (SURROUND == 1)
1082     Если ((EOTF == 1) || (EOTF == 2) || (EOTF == 3))
1088       Записывает в XYZ значение dark_to_dim(XYZ)
1094   Иначе
1094     Если (SURROUND == 2)
1103 Записывает в XYZ значение limit_to_primaries(XYZ, LIMITING_PRI)
1108 Если (D60_SIM == false)
1109   Если (DISPLAY_PRI.White != WhiteStandard_D60)
1110     Записывает в XYZ значение mul(D60_2_D65_CAT, XYZ)
1115 Записывает в linearCV значение mul(XYZ_2_DISPLAY_PRI_MAT, XYZ)
1121 Если (D60_SIM == true)
1126   Объявляет — float SCALE = 1.0;
1127   Если (DISPLAY_PRI.White == WhiteStandard_D65)
1128     Записывает в SCALE значение 0.96362
1130   Иначе
1130     Если (DISPLAY_PRI.White == WhiteStandard_DCI)
1131       Записывает в linearCV[0] значение roll_white_fwd(linearCV[0], 0.918, 0.5)
1132       Записывает в linearCV[1] значение roll_white_fwd(linearCV[1], 0.918, 0.5)
1133       Записывает в linearCV[2] значение roll_white_fwd(linearCV[2], 0.918, 0.5)
1134       Записывает в SCALE значение 0.96
1136   Обновляет linearCV операцией *= с SCALE
1143 Записывает в linearCV значение clamp(linearCV, 0.0.xxx, HALF_POS_INF.xxx)
1153 Объявляет — float3 outputCV;
1154 Если (EOTF == 0)
1159   Если (STRETCH_BLACK == true)
1160     Записывает в outputCV значение Y_2_ST2084_f3(clamp(linCV_2_Y_f3(linearCV, Y_MAX, 0.0), 0.0, HALF_POS_INF))
1162   Иначе
1163     Записывает в outputCV значение Y_2_ST2084_f3(linCV_2_Y_f3(linearCV, Y_MAX, Y_MIN))
1166 Иначе
1166   Если (EOTF == 1)
1167     Записывает в outputCV значение bt1886_r_f3(linearCV, 2.4, 1.0, 0.0)
1169   Иначе
1169     Если (EOTF == 2)
1170       Записывает в outputCV значение moncurve_r_f3(linearCV, 2.4, 0.055)
1172     Иначе
1172       Если (EOTF == 3)
1173         Записывает в outputCV значение pow(linearCV, (1. / 2.6).xxx)
1175       Иначе
1175         Если (EOTF == 4)
1177           Если (STRETCH_BLACK == true)
1178             Записывает в outputCV значение clamp(linCV_2_Y_f3(linearCV, Y_MAX, 0.0), 0.0, HALF_POS_INF)
1180           Иначе
1181             Записывает в outputCV значение linCV_2_Y_f3(linearCV, Y_MAX, Y_MIN)
1184         Иначе
1184           Если (EOTF == 5)
1187             Если (STRETCH_BLACK == true)
1188               Записывает в outputCV значение Y_2_ST2084_f3(clamp(linCV_2_Y_f3(linearCV, Y_MAX, 0.0), 0.0, HALF_POS_INF))
1190             Иначе
1191               Записывает в outputCV значение Y_2_ST2084_f3(linCV_2_Y_f3(linearCV, Y_MAX, Y_MIN))
1193             Записывает в outputCV значение ST2084_2_HLG_1000nits_f3(outputCV)
1196 Если (LEGAL_RANGE == true)
1197   Записывает в outputCV значение fullRange_to_smpteRange_f3(outputCV)
1200 Возвращает outputCV
```

<a id="sym-918211"></a>

## outputTransform

Shaders/Private/ACES/ACES_v1.3.ush, строка 1203 · function

```
float3 outputTransform(float3 inValue,float Y_MIN,float Y_MID,float Y_MAX,FColorSpace DISPLAY_PRI,FColorSpace LIMITING_PRI,int EOTF,int SURROUND,bool STRETCH_BLACK=true,bool D60_SIM=false,bool LEGAL_RANGE=false)
```

AST · строки 1203–1227

```
1222 Объявляет — TsParams PARAMS_DEFAULT = init_TsParams(Y_MIN, Y_MAX);
1223 Объявляет — float expShift = log2(inv_ssts(Y_MID, PARAMS_DEFAULT)) - log2(0.18);
1224 Объявляет — TsParams PARAMS = init_TsParams(Y_MIN, Y_MAX, expShift);
1226 Возвращает outputTransform(inValue, PARAMS, DISPLAY_PRI, LIMITING_PRI, EOTF, SURROUND, STRETCH_BLACK, D60_SIM, LEGAL_RANGE)
```

<a id="sym-918212"></a>

## invOutputTransform

Shaders/Private/ACES/ACES_v1.3.ush, строка 1229 · function

```
float3 invOutputTransform(float3 inValue,float Y_MIN,float Y_MID,float Y_MAX,FColorSpace DISPLAY_PRI,FColorSpace LIMITING_PRI,int EOTF,int SURROUND,bool STRETCH_BLACK=true,bool D60_SIM=false,bool LEGAL_RANGE=false)
```

AST · строки 1229–1377

```
1244 Объявляет — float3x3 DISPLAY_PRI_2_XYZ_MAT = DISPLAY_PRI.RGBtoXYZ;
1250 Объявляет — TsParams PARAMS_DEFAULT = init_TsParams(Y_MIN, Y_MAX);
1251 Объявляет — float expShift = log2(inv_ssts(Y_MID, PARAMS_DEFAULT)) - log2(0.18);
1252 Объявляет — TsParams PARAMS = init_TsParams(Y_MIN, Y_MAX, expShift);
1254 Объявляет — float3 outputCV = inValue;
1256 Если (LEGAL_RANGE == true)
1257   Записывает в outputCV значение smpteRange_to_fullRange_f3(outputCV)
1268 Объявляет — float3 linearCV;
1269 Если (EOTF == 0)
1270   Если (STRETCH_BLACK == true)
1271     Записывает в linearCV значение Y_2_linCV_f3(ST2084_2_Y_f3(outputCV), Y_MAX, 0.)
1273   Иначе
1274     Записывает в linearCV значение Y_2_linCV_f3(ST2084_2_Y_f3(outputCV), Y_MAX, Y_MIN)
1277 Иначе
1277   Если (EOTF == 1)
1278     Записывает в linearCV значение bt1886_f_f3(outputCV, 2.4, 1.0, 0.0)
1280   Иначе
1280     Если (EOTF == 2)
1281       Записывает в linearCV значение moncurve_f_f3(outputCV, 2.4, 0.055)
1283     Иначе
1283       Если (EOTF == 3)
1284         Записывает в linearCV значение pow(outputCV, 2.6)
1286       Иначе
1286         Если (EOTF == 4)
1287           Записывает в linearCV значение Y_2_linCV_f3(outputCV, Y_MAX, Y_MIN)
1289         Иначе
1289           Если (EOTF == 5)
1290             Записывает в outputCV значение HLG_2_ST2084_1000nits_f3(outputCV)
1291             Если (STRETCH_BLACK == true)
1292               Записывает в linearCV значение Y_2_linCV_f3(ST2084_2_Y_f3(outputCV), Y_MAX, 0.)
1294             Иначе
1295               Записывает в linearCV значение Y_2_linCV_f3(ST2084_2_Y_f3(outputCV), Y_MAX, Y_MIN)
1300 Если (D60_SIM == true)
1306   Объявляет — float SCALE = 1.0;
1307   Если (DISPLAY_PRI.White == WhiteStandard_D65)
1308     Записывает в SCALE значение 0.96362
1309     Обновляет linearCV операцией /= с SCALE
1311   Иначе
1311     Если (DISPLAY_PRI.White == WhiteStandard_DCI)
1312       Записывает в SCALE значение 0.96
1313       Записывает в linearCV[0] значение roll_white_rev(linearCV[0] / SCALE, 0.918, 0.5)
1314       Записывает в linearCV[1] значение roll_white_rev(linearCV[1] / SCALE, 0.918, 0.5)
1315       Записывает в linearCV[2] значение roll_white_rev(linearCV[2] / SCALE, 0.918, 0.5)
1321 Объявляет — float3 XYZ = mul(DISPLAY_PRI_2_XYZ_MAT, linearCV);
1324 Если (D60_SIM == false)
1325   Если (DISPLAY_PRI.White != WhiteStandard_D60)
1326     Записывает в XYZ значение mul(D65_2_D60_CAT, XYZ)
1341 Если (SURROUND == 0)
1347 Иначе
1347   Если (SURROUND == 1)
1349     Если ((EOTF == 1) || (EOTF == 2) || (EOTF == 3))
1355       Записывает в XYZ значение dim_to_dark(XYZ)
1361   Иначе
1361     Если (SURROUND == 2)
1366 Записывает в linearCV значение mul(XYZ_2_AP1_MAT, XYZ)
1368 Объявляет — float3 rgbPost = linCV_2_Y_f3(linearCV, Y_MAX, Y_MIN);
1371 Объявляет — float3 rgbPre = inv_ssts_f3(rgbPost, PARAMS);
1374 Объявляет — float3 aces = inv_rrt_sweeteners(rgbPre);
1376 Возвращает aces
```

<a id="sym-918213"></a>

## compress

Shaders/Private/ACES/ACES_v1.3.ush, строка 1399 · function

```
float compress(float dist,float lim,float thr,float pwr,bool invert)
```

AST · строки 1399–1431

```
1401 Объявляет — float comprDist;
1402 Объявляет — float scl;
1403 Объявляет — float nd;
1404 Объявляет — float p;
1406 Если (dist < thr)
1407   Записывает в comprDist значение dist
1409 Иначе
1411   Записывает в scl значение (lim - thr) / pow(pow((1.0 - thr) / (lim - thr), -pwr) - 1.0, 1.0 / pwr)
1414   Записывает в nd значение (dist - thr) / scl
1415   Записывает в p значение pow(nd, pwr)
1417   Если (!invert)
1418     Записывает в comprDist значение thr + scl * nd / (pow(1.0 + p, 1.0 / pwr))
1420   Иначе
1421     Если (dist > (thr + scl))
1422       Записывает в comprDist значение dist
1424     Иначе
1425       Записывает в comprDist значение thr + scl * pow(-(p / (p - 1.0)), 1.0 / pwr)
1430 Возвращает comprDist
```

<a id="sym-918214"></a>

## max_f3

Shaders/Private/ACES/ACES_v1.3.ush, строка 1433 · function

```
float max_f3(float3 a)
```

AST · строки 1433–1436

```
1435 Возвращает max(a[0], max(a[1], a[2]))
```

<a id="sym-918215"></a>

## compressColor

Shaders/Private/ACES/ACES_v1.3.ush, строка 1438 · function

```
float3 compressColor(const float3 ACES,const bool invert=false)
```

AST · строки 1438–1480

```
1445 Объявляет — float3 linAP1 = mul(AP0_2_AP1_MAT, ACES);
1448 Объявляет — float ach = max_f3(linAP1);
1451 Объявляет — float3 comprLinAP1;
1454 Если (ach < 1e-10f || any(ACES < 0))
1456   Записывает в comprLinAP1 значение linAP1
1458 Иначе
1459   Объявляет — float3 dist;
1460   Записывает в dist[0] значение (ach - linAP1[0]) / abs(ach)
1461   Записывает в dist[1] значение (ach - linAP1[1]) / abs(ach)
1462   Записывает в dist[2] значение (ach - linAP1[2]) / abs(ach)
1464   Объявляет — float3 comprDist = { compress(dist[0], LIM_CYAN, THR_CYAN, PWR, invert), compress(dist[1], LIM_MAGENTA, THR_MAGENTA, PWR, invert), compress(dist[2], LIM_YELLOW, THR_YELLOW, PWR, invert) };
1471   Записывает в comprLinAP1 значение float3( ach - comprDist[0] * abs(ach), ach - comprDist[1] * abs(ach), ach - comprDist[2] * abs(ach) )
1479 Возвращает mul(AP1_2_AP0_MAT, comprLinAP1)
```

<a id="sym-918216"></a>

## MaxNorm3

Shaders/Private/ASTCCompressionCommon.ush, строка 16 · function

```
float MaxNorm3(float3 v)
```

AST · строки 16–20

```
18 Записывает в v значение abs(v)
19 Возвращает max(max(v.x, v.y), v.z)
```

<a id="sym-918217"></a>

## MaxNorm4

Shaders/Private/ASTCCompressionCommon.ush, строка 22 · function

```
float MaxNorm4(float4 v)
```

AST · строки 22–26

```
24 Записывает в v значение abs(v)
25 Возвращает max(max(max(v.x, v.y), v.z), v.w)
```

<a id="sym-918218"></a>

## PCAOptimizeEndpoints3f

Shaders/Private/ASTCCompressionCommon.ush, строка 28 · function

```
void PCAOptimizeEndpoints3f(in float4 BlockRGBA[16],inout float4 BlockMin,inout float4 BlockMax)
```

AST · строки 28–104

```
31 Объявляет — float3 Mean = 0.0f;
32 Объявляет — float m00 = 0.0f, m01 = 0.0f, m02 = 0.0f;
33 Объявляет — float m11 = 0.0f, m12 = 0.0f, m22 = 0.0f;
34 Цикл — for (uint i = 0; i < 16; i++)
36   Объявляет — float3 c = BlockRGBA[i].rgb;
37   Обновляет Mean операцией += с c
38   Обновляет m00 операцией += с c.x * c.x
39   Обновляет m01 операцией += с c.x * c.y
40   Обновляет m02 операцией += с c.x * c.z
41   Обновляет m11 операцией += с c.y * c.y
42   Обновляет m12 операцией += с c.y * c.z
43   Обновляет m22 операцией += с c.z * c.z
45 Обновляет Mean операцией /= с 16.0f
47 Обновляет m00 операцией -= с 16.0f * Mean.x * Mean.x
48 Обновляет m01 операцией -= с 16.0f * Mean.x * Mean.y
49 Обновляет m02 операцией -= с 16.0f * Mean.x * Mean.z
50 Обновляет m11 операцией -= с 16.0f * Mean.y * Mean.y
51 Обновляет m12 операцией -= с 16.0f * Mean.y * Mean.z
52 Обновляет m22 операцией -= с 16.0f * Mean.z * Mean.z
55 Объявляет — float3 CovCol0 = float3(m00, m01, m02);
56 Объявляет — float3 CovCol1 = float3(m01, m11, m12);
57 Объявляет — float3 CovCol2 = float3(m02, m12, m22);
60 Объявляет — float3 CurrentAxis = CovCol0;
61 Объявляет — float CurrentNorm = MaxNorm3(CovCol0);
63 Объявляет — float CandidateNorm = MaxNorm3(CovCol1);
64 Если (CandidateNorm > CurrentNorm)
66   Записывает в CurrentAxis значение CovCol1
67   Записывает в CurrentNorm значение CandidateNorm
69 Записывает в CandidateNorm значение MaxNorm3(CovCol2)
70 Если (CandidateNorm > CurrentNorm)
72   Записывает в CurrentAxis значение CovCol2
73   Записывает в CurrentNorm значение CandidateNorm
76 Если (CurrentNorm != 0.0f)
78   Записывает в CurrentAxis значение normalize(CurrentAxis)
81   Цикл — for (uint iteration = 0; iteration < 3; iteration++)
83     Записывает в CurrentAxis значение normalize(CovCol0 * CurrentAxis.x + CovCol1 * CurrentAxis.y + CovCol2 * CurrentAxis.z)
86 Иначе
88   Записывает в CurrentAxis значение float3(1.0f, 0.0f, 0.0f)
92 Объявляет — float MinProj = 999999.0f;
93 Объявляет — float MaxProj = -999999.0f;
94 Цикл — for (uint i = 0; i < 16; i++)
96   Объявляет — float Projection = dot(BlockRGBA[i].rgb - Mean, CurrentAxis);
97   Записывает в MinProj значение min(MinProj, Projection)
98   Записывает в MaxProj значение max(MaxProj, Projection)
102 Записывает в BlockMin.rgb значение saturate(Mean + CurrentAxis * MinProj)
103 Записывает в BlockMax.rgb значение saturate(Mean + CurrentAxis * MaxProj)
```

<a id="sym-918219"></a>

## PCAOptimizeEndpoints3f_6x6

Shaders/Private/ASTCCompressionCommon.ush, строка 106 · function

```
void PCAOptimizeEndpoints3f_6x6(in float4 BlockRGBA[36],inout float3 BlockMin,inout float3 BlockMax)
```

AST · строки 106–181

```
109 Объявляет — float3 Mean = 0.0f;
110 Объявляет — float m00 = 0.0f, m01 = 0.0f, m02 = 0.0f;
111 Объявляет — float m11 = 0.0f, m12 = 0.0f, m22 = 0.0f;
112 Цикл — for (uint i = 0; i < 36; i++)
114   Объявляет — float3 c = BlockRGBA[i].rgb;
115   Обновляет Mean операцией += с c
116   Обновляет m00 операцией += с c.x * c.x
117   Обновляет m01 операцией += с c.x * c.y
118   Обновляет m02 операцией += с c.x * c.z
119   Обновляет m11 операцией += с c.y * c.y
120   Обновляет m12 операцией += с c.y * c.z
121   Обновляет m22 операцией += с c.z * c.z
123 Обновляет Mean операцией /= с 36.0f
126 Обновляет m00 операцией -= с 36.0f * Mean.x * Mean.x
127 Обновляет m01 операцией -= с 36.0f * Mean.x * Mean.y
128 Обновляет m02 операцией -= с 36.0f * Mean.x * Mean.z
129 Обновляет m11 операцией -= с 36.0f * Mean.y * Mean.y
130 Обновляет m12 операцией -= с 36.0f * Mean.y * Mean.z
131 Обновляет m22 операцией -= с 36.0f * Mean.z * Mean.z
134 Объявляет — float3 CovCol0 = float3(m00, m01, m02);
135 Объявляет — float3 CovCol1 = float3(m01, m11, m12);
136 Объявляет — float3 CovCol2 = float3(m02, m12, m22);
139 Объявляет — float3 CurrentAxis = CovCol0;
140 Объявляет — float CurrentNorm = MaxNorm3(CovCol0);
141 Объявляет — float CandidateNorm = MaxNorm3(CovCol1);
142 Если (CandidateNorm > CurrentNorm)
144   Записывает в CurrentAxis значение CovCol1
145   Записывает в CurrentNorm значение CandidateNorm
147 Записывает в CandidateNorm значение MaxNorm3(CovCol2)
148 Если (CandidateNorm > CurrentNorm)
150   Записывает в CurrentAxis значение CovCol2
151   Записывает в CurrentNorm значение CandidateNorm
155 Если (CurrentNorm != 0.0f)
157   Записывает в CurrentAxis значение normalize(CurrentAxis)
158   Цикл — for (uint iteration = 0; iteration < 3; iteration++)
160     Записывает в CurrentAxis значение normalize(CovCol0 * CurrentAxis.x + CovCol1 * CurrentAxis.y + CovCol2 * CurrentAxis.z)
163 Иначе
165   Записывает в CurrentAxis значение float3(1.0f, 0.0f, 0.0f)
169 Объявляет — float MinProj = 999999.0f;
170 Объявляет — float MaxProj = -999999.0f;
171 Цикл — for (uint i = 0; i < 36; i++)
173   Объявляет — float Projection = dot(BlockRGBA[i].rgb - Mean, CurrentAxis);
174   Записывает в MinProj значение min(MinProj, Projection)
175   Записывает в MaxProj значение max(MaxProj, Projection)
179 Записывает в BlockMin значение saturate(Mean + CurrentAxis * MinProj)
180 Записывает в BlockMax значение saturate(Mean + CurrentAxis * MaxProj)
```

<a id="sym-918220"></a>

## PCAOptimizeEndpoints4f

Shaders/Private/ASTCCompressionCommon.ush, строка 183 · function

```
void PCAOptimizeEndpoints4f(in float4 BlockRGBA[16],inout float4 BlockMin,inout float4 BlockMax)
```

AST · строки 183–273

```
186 Объявляет — float4 Mean = float4(0.0, 0.0, 0.0, 0.0);
187 Объявляет — float m00 = 0.0, m01 = 0.0, m02 = 0.0, m03 = 0.0;
188 Объявляет — float m11 = 0.0, m12 = 0.0, m13 = 0.0;
189 Объявляет — float m22 = 0.0, m23 = 0.0;
190 Объявляет — float m33 = 0.0;
191 Цикл — for (uint i = 0; i < 16; i++)
193   Объявляет — float4 c = BlockRGBA[i];
194   Обновляет Mean операцией += с c
195   Обновляет m00 операцией += с c.x * c.x
196   Обновляет m01 операцией += с c.x * c.y
197   Обновляет m02 операцией += с c.x * c.z
198   Обновляет m03 операцией += с c.x * c.w
199   Обновляет m11 операцией += с c.y * c.y
200   Обновляет m12 операцией += с c.y * c.z
201   Обновляет m13 операцией += с c.y * c.w
202   Обновляет m22 операцией += с c.z * c.z
203   Обновляет m23 операцией += с c.z * c.w
204   Обновляет m33 операцией += с c.w * c.w
206 Обновляет Mean операцией /= с 16.0
208 Обновляет m00 операцией -= с 16.0 * Mean.x * Mean.x
209 Обновляет m01 операцией -= с 16.0 * Mean.x * Mean.y
210 Обновляет m02 операцией -= с 16.0 * Mean.x * Mean.z
211 Обновляет m03 операцией -= с 16.0 * Mean.x * Mean.w
212 Обновляет m11 операцией -= с 16.0 * Mean.y * Mean.y
213 Обновляет m12 операцией -= с 16.0 * Mean.y * Mean.z
214 Обновляет m13 операцией -= с 16.0 * Mean.y * Mean.w
215 Обновляет m22 операцией -= с 16.0 * Mean.z * Mean.z
216 Обновляет m23 операцией -= с 16.0 * Mean.z * Mean.w
217 Обновляет m33 операцией -= с 16.0 * Mean.w * Mean.w
220 Объявляет — float4 CovCol0 = float4(m00, m01, m02, m03);
221 Объявляет — float4 CovCol1 = float4(m01, m11, m12, m13);
222 Объявляет — float4 CovCol2 = float4(m02, m12, m22, m23);
223 Объявляет — float4 CovCol3 = float4(m03, m13, m23, m33);
226 Объявляет — float4 CurrentAxis = CovCol0;
227 Объявляет — float CurrentNorm = MaxNorm4(CovCol0);
229 Объявляет — float CandidateNorm = MaxNorm4(CovCol1);
230 Если (CandidateNorm > CurrentNorm)
232   Записывает в CurrentAxis значение CovCol1
233   Записывает в CurrentNorm значение CandidateNorm
235 Записывает в CandidateNorm значение MaxNorm4(CovCol2)
236 Если (CandidateNorm > CurrentNorm)
238   Записывает в CurrentAxis значение CovCol2
239   Записывает в CurrentNorm значение CandidateNorm
241 Записывает в CandidateNorm значение MaxNorm4(CovCol3)
242 Если (CandidateNorm > CurrentNorm)
244   Записывает в CurrentAxis значение CovCol3
245   Записывает в CurrentNorm значение CandidateNorm
247 Если (CurrentNorm > 0.0)
249   Записывает в CurrentAxis значение normalize(CurrentAxis)
251   Цикл — for (uint iteration = 0; iteration < 5; iteration++)
253     Записывает в CurrentAxis значение normalize(CovCol0 * CurrentAxis.x + CovCol1 * CurrentAxis.y + CovCol2 * CurrentAxis.z + CovCol3 * CurrentAxis.w)
256 Иначе
258   Записывает в CurrentAxis значение float4(1.0, 0.0, 0.0, 0.0)
262 Объявляет — float minProj = 1e10;
263 Объявляет — float maxProj = -1e10;
264 Цикл — for (uint i = 0; i < 16; i++)
266   Объявляет — float proj = dot(BlockRGBA[i] - Mean, CurrentAxis);
267   Записывает в minProj значение min(minProj, proj)
268   Записывает в maxProj значение max(maxProj, proj)
271 Записывает в BlockMin значение saturate(Mean + CurrentAxis * minProj)
272 Записывает в BlockMax значение saturate(Mean + CurrentAxis * maxProj)
```

<a id="sym-918221"></a>

## LLSOptimizeEndpoints4f16

Shaders/Private/ASTCCompressionCommon.ush, строка 275 · function

```
void LLSOptimizeEndpoints4f16(float4 Texels[16],uint WeightRange,inout float4 BlockMin,inout float4 BlockMax)
```

AST · строки 275–310

```
277 Объявляет — float4 BlockVector = BlockMax - BlockMin;
278 Объявляет — float EndPoint0Pos = dot(BlockMin, BlockVector);
279 Объявляет — float EndPoint1Pos = dot(BlockMax, BlockVector);
281 Объявляет — float4 TexelSum = 0.0f;
282 Объявляет — float4 BetaTexelSum = 0.0f;
283 Объявляет — float BetaSum = 0.0f;
284 Объявляет — float BetaSqSum = 0.0f;
286 Цикл — for (uint i = 0; i < 16; ++i)
288   Объявляет — float Pos = dot(Texels[i], BlockVector);
289   Объявляет — float NormalizedPos = saturate((Pos - EndPoint0Pos) / (EndPoint1Pos - EndPoint0Pos));
290   Объявляет — uint Index = (uint) (NormalizedPos * WeightRange + 0.5f);
291   Объявляет — float Beta = Index / (float) WeightRange;
293   Обновляет TexelSum операцией += с Texels[i]
294   Обновляет BetaTexelSum операцией += с Texels[i] * Beta
295   Обновляет BetaSum операцией += с Beta
296   Обновляет BetaSqSum операцией += с Beta * Beta
299 Объявляет — float4 AlphaTexelSum = TexelSum - BetaTexelSum;
300 Объявляет — float AlphaSqSum = 16.0f - 2 * BetaSum + BetaSqSum;
301 Объявляет — float AlphaBetaSum = BetaSum - BetaSqSum;
303 Объявляет — float Det = AlphaSqSum * BetaSqSum - AlphaBetaSum * AlphaBetaSum;
304 Если (abs(Det) > 0.1f)
306   Объявляет — float RcpDet = 1.0f / Det;
307   Записывает в BlockMin значение saturate((AlphaTexelSum * BetaSqSum - BetaTexelSum * AlphaBetaSum) * RcpDet)
308   Записывает в BlockMax значение saturate((BetaTexelSum * AlphaSqSum - AlphaTexelSum * AlphaBetaSum) * RcpDet)
```

<a id="sym-918222"></a>

## LLSOptimizeEndpoints3f16

Shaders/Private/ASTCCompressionCommon.ush, строка 312 · function

```
void LLSOptimizeEndpoints3f16(float4 Texels[16],uint WeightRange,inout float3 BlockMin,inout float3 BlockMax)
```

AST · строки 312–347

```
314 Объявляет — float3 BlockVector = BlockMax - BlockMin;
315 Объявляет — float EndPoint0Pos = dot(BlockMin, BlockVector);
316 Объявляет — float EndPoint1Pos = dot(BlockMax, BlockVector);
318 Объявляет — float3 TexelSum = float3(0.0f, 0.0f, 0.0f);
319 Объявляет — float3 BetaTexelSum = float3(0.0f, 0.0f, 0.0f);
320 Объявляет — float BetaSum = 0.0f;
321 Объявляет — float BetaSqSum = 0.0f;
323 Цикл — for (uint i = 0; i < 16; ++i)
325   Объявляет — float Pos = dot(Texels[i].rgb, BlockVector);
326   Объявляет — float NormalizedPos = saturate((Pos - EndPoint0Pos) / (EndPoint1Pos - EndPoint0Pos));
327   Объявляет — uint Index = (uint)(NormalizedPos * WeightRange + 0.5f);
328   Объявляет — float Beta = Index / (float)WeightRange;
330   Обновляет TexelSum операцией += с Texels[i].rgb
331   Обновляет BetaTexelSum операцией += с Texels[i].rgb * Beta
332   Обновляет BetaSum операцией += с Beta
333   Обновляет BetaSqSum операцией += с Beta * Beta
336 Объявляет — float3 AlphaTexelSum = TexelSum - BetaTexelSum;
337 Объявляет — float AlphaSqSum = 16.0f - 2.0f * BetaSum + BetaSqSum;
338 Объявляет — float AlphaBetaSum = BetaSum - BetaSqSum;
340 Объявляет — float Det = AlphaSqSum * BetaSqSum - AlphaBetaSum * AlphaBetaSum;
341 Если (abs(Det) > 0.1f)
343   Объявляет — float RcpDet = 1.0f / Det;
344   Записывает в BlockMin значение saturate((AlphaTexelSum * BetaSqSum - BetaTexelSum * AlphaBetaSum) * RcpDet)
345   Записывает в BlockMax значение saturate((BetaTexelSum * AlphaSqSum - AlphaTexelSum * AlphaBetaSum) * RcpDet)
```

<a id="sym-918223"></a>

## BuildBlockMode

Shaders/Private/ASTCCompressionCommon.ush, строка 350 · function

```
uint BuildBlockMode(uint WeightQuantMethod,uint BlockSize)
```

AST · строки 350–366

```
352 Объявляет — uint H = (BlockSize - 2) & 0x3;
353 Объявляет — uint W = (BlockSize - 4) & 0x3;
355 Объявляет — uint DualPlane = 0;
356 Объявляет — uint Precision = (WeightQuantMethod < 6) ? 0 : 1;
357 Объявляет — uint Range = (WeightQuantMethod % 6) + 2;
359 Объявляет — uint BlockMode = (Range >> 1) & 0x3;
360 Обновляет BlockMode операцией |= с (Range & 0x1) << 4
361 Обновляет BlockMode операцией |= с H << 5
362 Обновляет BlockMode операцией |= с W << 7
363 Обновляет BlockMode операцией |= с Precision << 9
364 Обновляет BlockMode операцией |= с DualPlane << 10
365 Возвращает BlockMode
```

<a id="sym-918224"></a>

## EncodeWeights3f

Shaders/Private/ASTCCompressionCommon.ush, строка 368 · function

```
void EncodeWeights3f(in float4 BlockRGBA[16],uint WeightRange,uint WeightQuantMethod,float4 BlockMin,float4 BlockMax,inout uint4 BlockBuffer)
```

AST · строки 368–394

```
370 Объявляет — float3 BlockVector = BlockMax.rgb - BlockMin.rgb;
372 Объявляет — float EndPoint0Pos = dot(BlockMin.rgb, BlockVector);
373 Объявляет — float EndPoint1Pos = dot(BlockMax.rgb, BlockVector);
375 Объявляет — uint WeightedBlocks[16];
377 Цикл — for (uint ColorIndex = 0; ColorIndex < 16; ++ColorIndex)
379   Объявляет — float Pos = dot(BlockRGBA[ColorIndex].rgb, BlockVector);
380   Объявляет — float NormalizedPos = saturate((Pos - EndPoint0Pos) / (EndPoint1Pos - EndPoint0Pos));
381   Объявляет — uint QuantizedWeight = (uint) (NormalizedPos * WeightRange + 0.5f);
383   Объявляет — uint WeightIndex = WeightQuantMethod * WEIGHT_QUANTIZE_NUM + QuantizedWeight;
384   Записывает в WeightedBlocks[ColorIndex] значение AstcParameters.ScrambleTable[WeightIndex]
387 Объявляет — uint4 QuantWeights = uint4(0, 0, 0, 0);
388 Объявляет — uint QuantOffset = 0;
389 Вызывает EncodeWeightsQuant16(WeightQuantMethod, WeightedBlocks, QuantWeights, QuantOffset)
391 Записывает в BlockBuffer.w значение reversebits(QuantWeights.x)
392 Записывает в BlockBuffer.z значение reversebits(QuantWeights.y)
393 Записывает в BlockBuffer.y значение reversebits(QuantWeights.z)
```

<a id="sym-918225"></a>

## EncodeWeights4f

Shaders/Private/ASTCCompressionCommon.ush, строка 396 · function

```
void EncodeWeights4f(in float4 BlockRGBA[16],uint WeightRange,uint WeightQuantMethod,float4 BlockMin,float4 BlockMax,inout uint4 BlockBuffer)
```

AST · строки 396–422

```
398 Объявляет — float4 BlockVector = BlockMax - BlockMin;
400 Объявляет — float EndPoint0Pos = dot(BlockMin, BlockVector);
401 Объявляет — float EndPoint1Pos = dot(BlockMax, BlockVector);
403 Объявляет — uint WeightedBlocks[16];
405 Цикл — for (uint ColorIndex = 0; ColorIndex < 16; ++ColorIndex)
407   Объявляет — float Pos = dot(BlockRGBA[ColorIndex], BlockVector);
408   Объявляет — float NormalizedPos = saturate((Pos - EndPoint0Pos) / (EndPoint1Pos - EndPoint0Pos));
409   Объявляет — uint QuantizedWeight = (uint) (NormalizedPos * WeightRange + 0.5f);
411   Объявляет — uint WeightIndex = WeightQuantMethod * WEIGHT_QUANTIZE_NUM + QuantizedWeight;
412   Записывает в WeightedBlocks[ColorIndex] значение AstcParameters.ScrambleTable[WeightIndex]
415 Объявляет — uint4 QuantWeights = uint4(0, 0, 0, 0);
416 Объявляет — uint QuantOffset = 0;
417 Вызывает EncodeWeightsQuant16(WeightQuantMethod, WeightedBlocks, QuantWeights, QuantOffset)
419 Записывает в BlockBuffer.w значение reversebits(QuantWeights.x)
420 Записывает в BlockBuffer.z значение reversebits(QuantWeights.y)
421 Записывает в BlockBuffer.y значение reversebits(QuantWeights.z)
```

<a id="sym-918226"></a>

## Compress_ASTC_RGBA_4x4

Shaders/Private/ASTCCompressionCommon.ush, строка 424 · function

```
uint4 Compress_ASTC_RGBA_4x4(in float4 BlockRGBA[16])
```

AST · строки 424–572

```
427 Объявляет — float4 BlockMin = BlockRGBA[0];
428 Объявляет — float4 BlockMax = BlockRGBA[0];
429 Цикл — for (uint TexelIndex = 1; TexelIndex < 16; ++TexelIndex)
431   Записывает в BlockMin значение min(BlockMin, BlockRGBA[TexelIndex])
432   Записывает в BlockMax значение max(BlockMax, BlockRGBA[TexelIndex])
435 Объявляет — uint BlockSize = 4;
438 Если (all(BlockMin == BlockMax))
440   Объявляет — uint ColorEndpointMode = 12;
441   Объявляет — uint WeightQuantMethod = QUANT_4;
442   Объявляет — uint EndpointQuantMethod = QUANT_256;
443   Объявляет — uint WeightRange = 4u - 1u;
444   Объявляет — uint EndpointRange = 256u - 1u;
446   Объявляет — uint PartitionCount = 1;
448   Объявляет — uint BlockMode = BuildBlockMode(WeightQuantMethod, BlockSize);
449   Обновляет BlockMode операцией |= с (PartitionCount - 1) << 11
450   Обновляет BlockMode операцией |= с ColorEndpointMode << 13
452   Объявляет — uint4 BlockBuffer = uint4(BlockMode, 0, 0, 0);
453   Объявляет — uint BlockOffset = 11 + 2 + 4;
455   Объявляет — uint4 QuantizeEndpoint = uint4(BlockMin * EndpointRange + 0.5f);
457   Вызывает WriteBits(BlockBuffer, BlockOffset, QuantizeEndpoint.x, 8)
458   Вызывает WriteBits(BlockBuffer, BlockOffset, 0xFF, 8)
459   Вызывает WriteBits(BlockBuffer, BlockOffset, QuantizeEndpoint.y, 8)
460   Вызывает WriteBits(BlockBuffer, BlockOffset, 0xFF, 8)
461   Вызывает WriteBits(BlockBuffer, BlockOffset, QuantizeEndpoint.z, 8)
462   Вызывает WriteBits(BlockBuffer, BlockOffset, 0xFF, 8)
463   Вызывает WriteBits(BlockBuffer, BlockOffset, QuantizeEndpoint.w, 8)
464   Вызывает WriteBits(BlockBuffer, BlockOffset, 0xFF, 8)
465   Возвращает BlockBuffer
469 Объявляет — bool NoAlpha = BlockMin.a == 1.0f;
471 Объявляет — uint EndpointQuantMethod = QUANT_256;
472 Объявляет — uint EndpointRange = 256u - 1u;
474 Объявляет — uint4 BlockBuffer = uint4(0, 0, 0, 0);
475 Объявляет — uint BlockOffset = 11 + 2 + 4;
477 Если (NoAlpha)
479   Объявляет — uint ColorEndpointMode = 8;
480   Объявляет — uint WeightQuantMethod = QUANT_12;
481   Объявляет — uint WeightRange = 12u - 1u;
482   Объявляет — uint PartitionCount = 1;
484   Объявляет — uint BlockMode = BuildBlockMode(WeightQuantMethod, BlockSize);
485   Обновляет BlockMode операцией |= с (PartitionCount - 1) << 11
486   Обновляет BlockMode операцией |= с ColorEndpointMode << 13
487   Записывает в BlockBuffer.x значение BlockMode
489   Ветка препроцессора — #ifdef ASTC_HIGH_PROFILE
490     Вызывает PCAOptimizeEndpoints3f(BlockRGBA, BlockMin, BlockMax)
497   Объявляет — float3 offset = (1.0f / ((WeightRange + 1) * 4.f)) * (BlockMax.rgb - BlockMin.rgb);
498   Записывает в BlockMax.rgb значение ceil((BlockMax.rgb - offset) * 255.0f) / 255.0f
499   Записывает в BlockMin.rgb значение floor((BlockMin.rgb + offset) * 255.0f) / 255.0f
502   Объявляет — float SumMin = BlockMin.x + BlockMin.y + BlockMin.z;
503   Объявляет — float SumMax = BlockMax.x + BlockMax.y + BlockMax.z;
504   Если (SumMin > SumMax)
506     Объявляет — float4 tmp = BlockMin;
507     Записывает в BlockMin значение BlockMax
508     Записывает в BlockMax значение tmp
511   Вызывает EncodeWeights3f(BlockRGBA, WeightRange, WeightQuantMethod, BlockMin, BlockMax, BlockBuffer)
513   Объявляет — uint4 QuantizeEndpoint0 = uint4(BlockMin * EndpointRange + 0.5f);
514   Объявляет — uint4 QuantizeEndpoint1 = uint4(BlockMax * EndpointRange + 0.5f);
516   Вызывает WriteBits(BlockBuffer, BlockOffset, QuantizeEndpoint0.x, 8)
517   Вызывает WriteBits(BlockBuffer, BlockOffset, QuantizeEndpoint1.x, 8)
518   Вызывает WriteBits(BlockBuffer, BlockOffset, QuantizeEndpoint0.y, 8)
519   Вызывает WriteBits(BlockBuffer, BlockOffset, QuantizeEndpoint1.y, 8)
520   Вызывает WriteBits(BlockBuffer, BlockOffset, QuantizeEndpoint0.z, 8)
521   Вызывает WriteBits(BlockBuffer, BlockOffset, QuantizeEndpoint1.z, 8)
523 Иначе
525   Объявляет — uint ColorEndpointMode = 12;
526   Объявляет — uint WeightQuantMethod = QUANT_6;
527   Объявляет — uint WeightRange = 6u - 1u;
528   Объявляет — uint PartitionCount = 1;
530   Объявляет — uint BlockMode = BuildBlockMode(WeightQuantMethod, BlockSize);
531   Обновляет BlockMode операцией |= с (PartitionCount - 1) << 11
532   Обновляет BlockMode операцией |= с ColorEndpointMode << 13
533   Записывает в BlockBuffer.x значение BlockMode
535   Ветка препроцессора — #ifdef ASTC_HIGH_PROFILE
536     Вызывает PCAOptimizeEndpoints4f(BlockRGBA, BlockMin, BlockMax)
543   Объявляет — float3 offset = (1.0f / ((WeightRange + 1) * 4.f)) * (BlockMax.rgb - BlockMin.rgb);
544   Записывает в BlockMax.rgb значение ceil((BlockMax.rgb - offset) * 255.0f) / 255.0f
545   Записывает в BlockMin.rgb значение floor((BlockMin.rgb + offset) * 255.0f) / 255.0f
548   Объявляет — float SumMin = BlockMin.x + BlockMin.y + BlockMin.z;
549   Объявляет — float SumMax = BlockMax.x + BlockMax.y + BlockMax.z;
550   Если (SumMin > SumMax)
552     Объявляет — float4 tmp = BlockMin;
553     Записывает в BlockMin значение BlockMax
554     Записывает в BlockMax значение tmp
557   Вызывает EncodeWeights4f(BlockRGBA, WeightRange, WeightQuantMethod, BlockMin, BlockMax, BlockBuffer)
558   Объявляет — uint4 QuantizeEndpoint0 = uint4(BlockMin * EndpointRange + 0.5f);
559   Объявляет — uint4 QuantizeEndpoint1 = uint4(BlockMax * EndpointRange + 0.5f);
561   Вызывает WriteBits(BlockBuffer, BlockOffset, QuantizeEndpoint0.x, 8)
562   Вызывает WriteBits(BlockBuffer, BlockOffset, QuantizeEndpoint1.x, 8)
563   Вызывает WriteBits(BlockBuffer, BlockOffset, QuantizeEndpoint0.y, 8)
564   Вызывает WriteBits(BlockBuffer, BlockOffset, QuantizeEndpoint1.y, 8)
565   Вызывает WriteBits(BlockBuffer, BlockOffset, QuantizeEndpoint0.z, 8)
566   Вызывает WriteBits(BlockBuffer, BlockOffset, QuantizeEndpoint1.z, 8)
567   Вызывает WriteBits(BlockBuffer, BlockOffset, QuantizeEndpoint0.w, 8)
568   Вызывает WriteBits(BlockBuffer, BlockOffset, QuantizeEndpoint1.w, 8)
571 Возвращает BlockBuffer
```

<a id="sym-918227"></a>

## BuildBlockMode2

Shaders/Private/ASTCCompressionCommon.ush, строка 574 · function

```
uint BuildBlockMode2(uint WeightQuantMethod,uint BlockX,uint BlockY)
```

AST · строки 574–586

```
576 Объявляет — uint H = (BlockX - 6) & 0x3;
577 Объявляет — uint W = (BlockY - 6) & 0x3;
579 Объявляет — uint Range = (WeightQuantMethod % 6) + 2;
580 Объявляет — uint BlockMode = 0x100;
581 Обновляет BlockMode операцией |= с (Range & 0x1) << 4
582 Обновляет BlockMode операцией |= с ((Range >> 1) & 0x3) << 2
583 Обновляет BlockMode операцией |= с H << 9
584 Обновляет BlockMode операцией |= с W << 5
585 Возвращает BlockMode
```

<a id="sym-918228"></a>

## EncodeWeights3f_6x6

Shaders/Private/ASTCCompressionCommon.ush, строка 588 · function

```
void EncodeWeights3f_6x6(in float4 BlockRGBA[36],uint WeightRange,uint WeightQuantMethod,float3 BlockMin,float3 BlockMax,inout uint4 BlockBuffer)
```

AST · строки 588–614

```
590 Объявляет — float3 BlockVector = BlockMax - BlockMin;
592 Объявляет — float EndPoint0Pos = dot(BlockMin, BlockVector);
593 Объявляет — float EndPoint1Pos = dot(BlockMax, BlockVector);
595 Объявляет — uint WeightedBlocks[36];
597 Цикл — for (uint ColorIndex = 0; ColorIndex < 36; ++ColorIndex)
599   Объявляет — float Pos = dot(BlockRGBA[ColorIndex].rgb, BlockVector);
600   Объявляет — float NormalizedPos = saturate((Pos - EndPoint0Pos) / (EndPoint1Pos - EndPoint0Pos));
601   Объявляет — uint QuantizedWeight = (uint) (NormalizedPos * WeightRange + 0.5f);
603   Объявляет — uint WeightIndex = WeightQuantMethod * WEIGHT_QUANTIZE_NUM + QuantizedWeight;
604   Записывает в WeightedBlocks[ColorIndex] значение AstcParameters.ScrambleTable[WeightIndex]
607 Объявляет — uint4 QuantWeights = uint4(0, 0, 0, 0);
608 Объявляет — uint QuantOffset = 0;
609 Вызывает EncodeWeightsQuant36(WeightQuantMethod, WeightedBlocks, QuantWeights, QuantOffset)
611 Обновляет BlockBuffer.w операцией |= с reversebits(QuantWeights.x)
612 Обновляет BlockBuffer.z операцией |= с reversebits(QuantWeights.y)
613 Обновляет BlockBuffer.y операцией |= с reversebits(QuantWeights.z)
```

<a id="sym-918229"></a>

## Compress_ASTC_RGB_6x6

Shaders/Private/ASTCCompressionCommon.ush, строка 616 · function

```
uint4 Compress_ASTC_RGB_6x6(in float4 BlockRGBA[36])
```

AST · строки 616–709

```
619 Объявляет — float3 BlockMin = BlockRGBA[0].rgb;
620 Объявляет — float3 BlockMax = BlockRGBA[0].rgb;
621 Цикл — for (uint TexelIndex = 1; TexelIndex < 36; ++TexelIndex)
623   Записывает в BlockMin значение min(BlockMin, BlockRGBA[TexelIndex].rgb)
624   Записывает в BlockMax значение max(BlockMax, BlockRGBA[TexelIndex].rgb)
628 Если (all(BlockMin == BlockMax))
630   Объявляет — uint ColorEndpointMode = 8;
631   Объявляет — uint WeightQuantMethod = QUANT_4;
632   Объявляет — uint EndpointQuantMethod = QUANT_256;
633   Объявляет — uint WeightRange = 4u - 1u;
634   Объявляет — uint EndpointRange = 256u - 1u;
636   Объявляет — uint PartitionCount = 1;
638   Объявляет — uint BlockMode = BuildBlockMode2(WeightQuantMethod, 4, 4);
639   Обновляет BlockMode операцией |= с (PartitionCount - 1) << 11
640   Обновляет BlockMode операцией |= с ColorEndpointMode << 13
642   Объявляет — uint4 BlockBuffer = uint4(BlockMode, 0, 0, 0);
643   Объявляет — uint BlockOffset = 11 + 2 + 4;
645   Объявляет — uint3 QuantizeEndpoint = uint3(BlockMin * EndpointRange + 0.5f);
647   Вызывает WriteBits(BlockBuffer, BlockOffset, QuantizeEndpoint.x, 8)
648   Вызывает WriteBits(BlockBuffer, BlockOffset, 0xFF, 8)
649   Вызывает WriteBits(BlockBuffer, BlockOffset, QuantizeEndpoint.y, 8)
650   Вызывает WriteBits(BlockBuffer, BlockOffset, 0xFF, 8)
651   Вызывает WriteBits(BlockBuffer, BlockOffset, QuantizeEndpoint.z, 8)
652   Вызывает WriteBits(BlockBuffer, BlockOffset, 0xFF, 8)
653   Возвращает BlockBuffer
657 Объявляет — uint4 BlockBuffer = uint4(0, 0, 0, 0);
658 Объявляет — uint BlockOffset = 11 + 2 + 4;
660 Объявляет — uint EndpointQuantMethod = QUANT_80;
661 Объявляет — uint EndpointRange = 80u - 1u;
663 Объявляет — uint ColorEndpointMode = 8;
664 Объявляет — uint WeightQuantMethod = QUANT_4;
665 Объявляет — uint WeightRange = 4u - 1u;
666 Объявляет — uint PartitionCount = 1;
668 Объявляет — uint BlockMode = BuildBlockMode2(WeightQuantMethod, 6, 6);
669 Обновляет BlockMode операцией |= с (PartitionCount - 1) << 11
670 Обновляет BlockMode операцией |= с ColorEndpointMode << 13
671 Записывает в BlockBuffer.x значение BlockMode
674 Ветка препроцессора — #ifdef ASTC_HIGH_PROFILE
675   Вызывает PCAOptimizeEndpoints3f_6x6(BlockRGBA, BlockMin, BlockMax)
681 Объявляет — float3 offset = (1.0f / ((WeightRange + 1) * 4.f)) * (BlockMax - BlockMin);
682 Записывает в BlockMax значение ceil((BlockMax - offset) * (float) EndpointRange) / (float) EndpointRange
683 Записывает в BlockMin значение floor((BlockMin + offset) * (float) EndpointRange) / (float) EndpointRange
686 Объявляет — float SumMin = BlockMin.x + BlockMin.y + BlockMin.z;
687 Объявляет — float SumMax = BlockMax.x + BlockMax.y + BlockMax.z;
688 Если (SumMin > SumMax)
690   Объявляет — float3 tmp = BlockMin;
691   Записывает в BlockMin значение BlockMax
692   Записывает в BlockMax значение tmp
695 Вызывает EncodeWeights3f_6x6(BlockRGBA, WeightRange, WeightQuantMethod, BlockMin, BlockMax, BlockBuffer)
697 Объявляет — uint3 QuantizeEndpoint0 = uint3(BlockMin * 255.0f + 0.5f);
698 Объявляет — uint3 QuantizeEndpoint1 = uint3(BlockMax * 255.0f + 0.5f);
700 Объявляет — uint EndpointNumbers[6] = { AstcParameters.ColorScrambleTable80[QuantizeEndpoint0.x], AstcParameters.ColorScrambleTable80[QuantizeEndpoint1.x], AstcParameters.ColorScrambleTable80[QuantizeEndpoint0.y], AstcParameters.ColorScrambleTable80[QuantizeEndpoint1.y], AstcParameters.ColorScrambleTable80[QuantizeEndpoint0.z], AstcParameters.ColorScrambleTable80[QuantizeEndpoint1.z] };
707 Вызывает EncodeEndpointsQuant6(EndpointQuantMethod, EndpointNumbers, BlockBuffer, BlockOffset)
708 Возвращает BlockBuffer
```

<a id="sym-918230"></a>

## CompressBlock_ASTC_RGBA

Shaders/Private/ASTCCompressionCommon.ush, строка 711 · function

```
uint4 CompressBlock_ASTC_RGBA(in float3 BlockRGB[16],in float BlockA[16])
```

AST с фрагментами · строки 711–720

```
713 Объявляет — float4 B[16];
714 Фрагмент с неоднозначным синтаксисом — [unroll]
715 Цикл — for (int i = 0; i < 16; ++i)
717   Записывает в B[i] значение float4(BlockRGB[i], BlockA[i])
719 Возвращает Compress_ASTC_RGBA_4x4(B)
```

<a id="sym-918231"></a>

## CompressBlock_ASTC_SRGBA

Shaders/Private/ASTCCompressionCommon.ush, строка 722 · function

```
uint4 CompressBlock_ASTC_SRGBA(in float3 BlockRGB[16],in float BlockA[16])
```

AST с фрагментами · строки 722–731

```
724 Объявляет — float4 B[16];
725 Фрагмент с неоднозначным синтаксисом — [unroll]
726 Цикл — for (int i = 0; i < 16; ++i)
728   Записывает в B[i] значение float4(LinearToSrgb(BlockRGB[i]), BlockA[i])
730 Возвращает Compress_ASTC_RGBA_4x4(B)
```

<a id="sym-918232"></a>

## CompressBlock_ASTC_YCoCg

Shaders/Private/ASTCCompressionCommon.ush, строка 733 · function

```
uint4 CompressBlock_ASTC_YCoCg(in float3 BlockRGB[16])
```

AST с фрагментами · строки 733–743

```
735 Объявляет — float4 B[16];
736 Фрагмент с неоднозначным синтаксисом — [unroll]
737 Цикл — for (int i = 0; i < 16; ++i)
739   Объявляет — float3 YCoCg = RGB2YCoCg(BlockRGB[i]);
740   Записывает в B[i] значение float4(YCoCg.yz, 0.0, YCoCg.x)
742 Возвращает Compress_ASTC_RGBA_4x4(B)
```

<a id="sym-918233"></a>

## GetEnvDiffuseLighting

Shaders/Private/AmbientCubemapComposite.usf, строка 33 · function

```
float3 GetEnvDiffuseLighting(float3 InBentNormal)
```

AST · строки 33–37

```
35 Объявляет — const float AbsoluteDiffuseMip = AmbientCubemapMipAdjust.z;
36 Возвращает TextureCubeSampleLevel(AmbientCubemap, AmbientCubemapSampler, InBentNormal, AbsoluteDiffuseMip).rgb * AmbientCubemapColor.rgb
```

<a id="sym-918234"></a>

## GetEnvSpecularLighting

Shaders/Private/AmbientCubemapComposite.usf, строка 39 · function

```
float3 GetEnvSpecularLighting(float CompositeAlpha,float3 TranslatedWorldPosition,float3 SpecularDirection,float SpecularSafeRoughness,float IndirectIrradiance,float IndirectSpecularOcclusion,float3 ExtraIndirectSpecular,uint NumCulledReflectionCaptures,uint CaptureDataStartIndex)
```

AST · строки 39–52

```
50 Объявляет — const float SpecularMip = ComputeCubemapMipFromRoughness(SpecularSafeRoughness, AmbientCubemapMipAdjust.w);
51 Возвращает TextureCubeSampleLevel(AmbientCubemap, AmbientCubemapSampler, SpecularDirection, SpecularMip).rgb * AmbientCubemapColor.rgb
```

<a id="sym-918235"></a>

## DiffuseIBL

Shaders/Private/AmbientCubemapComposite.usf, строка 169 · function

```
float3 DiffuseIBL(uint2 Random,float3 DiffuseColor,float Roughness,float3 N,float3 V)
```

AST · строки 169–209

```
171 Записывает в N значение normalize( N )
172 Записывает в V значение normalize( V )
174 Объявляет — float3 DiffuseLighting = 0;
176 Объявляет — float NoV = saturate( dot( N, V ) );
178 Объявляет — const uint NumSamples = 32;
179 Цикл — for( uint i = 0; i < NumSamples; i++ )
181   Объявляет — float2 E = Hammersley( i, NumSamples, Random );
182   Объявляет — float3 L = TangentToWorld( CosineSampleHemisphere( E ).xyz, N );
183   Объявляет — float3 H = normalize(V + L);
185   Объявляет — float NoL = saturate( dot( N, L ) );
186   Объявляет — float NoH = saturate( dot( N, H ) );
187   Объявляет — float VoH = saturate( dot( V, H ) );
189   Если ( NoL > 0 )
191     Объявляет — float3 SampleColor = AmbientCubemap.SampleLevel( AmbientCubemapSampler, L, 0 ).rgb;
193     Объявляет — float FD90 = ( 0.5 + 2 * VoH * VoH ) * Roughness;
195     Объявляет — float FdV = 1 + (FD90 - 1) * pow( 1 - NoV, 5 );
196     Объявляет — float FdL = 1 + (FD90 - 1) * pow( 1 - NoL, 5 );
198     Ветка препроцессора — #if 1
201       Обновляет DiffuseLighting операцией += с SampleColor * DiffuseColor * FdV * FdL * ( 1 - 0.3333 * Roughness )
202       Ветка препроцессора — #else
203         Обновляет DiffuseLighting операцией += с SampleColor * DiffuseColor
208 Возвращает DiffuseLighting / NumSamples
```

<a id="sym-918236"></a>

## SpecularIBL

Shaders/Private/AmbientCubemapComposite.usf, строка 211 · function

```
float3 SpecularIBL(uint2 Random,float3 SpecularColor,float Roughness,float3 N,float3 V)
```

AST · строки 211–243

```
213 Объявляет — float3 SpecularLighting = 0;
215 Объявляет — const uint NumSamples = 32;
216 Цикл — for( uint i = 0; i < NumSamples; i++ )
218   Объявляет — float2 E = Hammersley( i, NumSamples, Random );
219   Объявляет — float3 H = TangentToWorld( ImportanceSampleGGX( E, Pow4(Roughness) ).xyz, N );
220   Объявляет — float3 L = 2 * dot( V, H ) * H - V;
222   Объявляет — float NoV = saturate( dot( N, V ) );
223   Объявляет — float NoL = saturate( dot( N, L ) );
224   Объявляет — float NoH = saturate( dot( N, H ) );
225   Объявляет — float VoH = saturate( dot( V, H ) );
227   Если ( NoL > 0 )
229     Объявляет — float3 SampleColor = AmbientCubemap.SampleLevel( AmbientCubemapSampler, L, 0 ).rgb;
231     Объявляет — float Vis = Vis_SmithJointApprox( Pow4(Roughness), NoV, NoL );
232     Объявляет — float Fc = pow( 1 - VoH, 5 );
233     Объявляет — float3 F = (1 - Fc) * SpecularColor + Fc;
238     Обновляет SpecularLighting операцией += с SampleColor * F * ( NoL * Vis * (4 * VoH / NoH) )
242 Возвращает SpecularLighting / NumSamples
```

<a id="sym-918237"></a>

## ImageBasedLightingMIS

Shaders/Private/AmbientCubemapComposite.usf, строка 246 · function

```
float3 ImageBasedLightingMIS(FGBufferData GBuffer,float3 V,float3 N,uint2 Random)
```

AST с фрагментами · строки 246–317

```
248 Объявляет — float3 Lighting = 0;
250 Объявляет — float Roughness1 = GBuffer.Roughness;
251 Объявляет — float Roughness2 = 0.1;
253 Объявляет — uint NumSamples[] = { 16, 16, 0, };
260 Объявляет — UNROLL for( uint Set = 0;
261 Операция — Set < 3
261 Фрагмент с неоднозначным синтаксисом — Set++ )
263 Объявляет — LOOP for( uint i = 0;
264 Операция — i < NumSamples[ Set ]
264 Фрагмент с неоднозначным синтаксисом — i++ )
266 Объявляет — float2 E = Hammersley( i, NumSamples[ Set ], Random );
268 Объявляет — float3 L, H;
269 Если ( Set == 0 )
271   Записывает в L значение TangentToWorld( CosineSampleHemisphere( E ).xyz, N )
272   Записывает в H значение normalize(V + L)
274 Иначе
274   Если ( Set == 1 )
276     Записывает в H значение TangentToWorld( ImportanceSampleGGX( E, Pow4(Roughness1) ).xyz, N )
277     Записывает в L значение 2 * dot( V, H ) * H - V
279   Иначе
281     Записывает в H значение TangentToWorld( ImportanceSampleGGX( E, Pow4(Roughness2) ).xyz, N )
282     Записывает в L значение 2 * dot( V, H ) * H - V
285 Объявляет — float NoL = saturate( dot(N, L) );
286 Объявляет — float NoH = saturate( dot(N, H) );
287 Объявляет — float VoH = saturate( dot(V, H) );
289 Если ( NoL > 0 && VoH > 0 )
291   Объявляет — float3 SampleColor = AmbientCubemap.SampleLevel( AmbientCubemapSampler, L, 0 ).rgb;
293   Объявляет — float PDF[] = { NoL / PI, D_GGX( Pow4(Roughness1), NoH ) * NoH / (4 * VoH), D_GGX( Pow4(Roughness2), NoH ) * NoH / (4 * VoH), };
301   Объявляет — float InvWeight = 0;
302   Объявляет — UNROLL for( uint j = 0;
302   Операция — j < 3
302   Фрагмент с неоднозначным синтаксисом — j++ )
304   Обновляет InvWeight операцией += с PDF[j] * NumSamples[j]
306   Объявляет — float Weight = rcp( InvWeight );
308   Объявляет — FShadowTerms Shadow = { 1, 1, 1, InitHairTransmittanceData() };
309   Объявляет — FDirectLighting LightingSample = EvaluateBxDF( GBuffer, N, V, L, NoL, Shadow );
311   Обновляет Lighting операцией += с SampleColor * Weight * ( LightingSample.Diffuse + LightingSample.Specular + LightingSample.Transmission )
316 Возвращает Lighting
```

<a id="sym-918238"></a>

## FilterEnvMap

Shaders/Private/AmbientCubemapComposite.usf, строка 319 · function

```
float3 FilterEnvMap(uint2 Random,float Roughness,float3 N,float3 V)
```

AST · строки 319–340

```
321 Объявляет — float3 FilteredColor = 0;
322 Объявляет — float Weight = 0;
324 Объявляет — const uint NumSamples = 64;
325 Цикл — for( uint i = 0; i < NumSamples; i++ )
327   Объявляет — float2 E = Hammersley( i, NumSamples, Random );
328   Объявляет — float3 H = TangentToWorld( ImportanceSampleGGX( E, Pow4(Roughness) ).xyz, N );
329   Объявляет — float3 L = 2 * dot( V, H ) * H - V;
331   Объявляет — float NoL = saturate( dot( N, L ) );
332   Если ( NoL > 0 )
334     Обновляет FilteredColor операцией += с AmbientCubemap.SampleLevel( AmbientCubemapSampler, L, 0 ).rgb * NoL
335     Обновляет Weight операцией += с NoL
339 Возвращает FilteredColor / max( Weight, 0.001 )
```

<a id="sym-918239"></a>

## PrefilterEnvMap

Shaders/Private/AmbientCubemapComposite.usf, строка 342 · function

```
float3 PrefilterEnvMap(uint2 Random,float Roughness,float3 R)
```

AST · строки 342–363

```
344 Объявляет — float3 FilteredColor = 0;
345 Объявляет — float Weight = 0;
347 Объявляет — const uint NumSamples = 64;
348 Цикл — for( uint i = 0; i < NumSamples; i++ )
350   Объявляет — float2 E = Hammersley( i, NumSamples, Random );
351   Объявляет — float3 H = TangentToWorld( ImportanceSampleGGX( E, Pow4(Roughness) ).xyz, R );
352   Объявляет — float3 L = 2 * dot( R, H ) * H - R;
354   Объявляет — float NoL = saturate( dot( R, L ) );
355   Если ( NoL > 0 )
357     Обновляет FilteredColor операцией += с AmbientCubemap.SampleLevel( AmbientCubemapSampler, L, 0 ).rgb * NoL
358     Обновляет Weight операцией += с NoL
362 Возвращает FilteredColor / max( Weight, 0.001 )
```

<a id="sym-918240"></a>

## IntegrateBRDF

Shaders/Private/AmbientCubemapComposite.usf, строка 365 · function

```
float3 IntegrateBRDF(uint2 Random,float Roughness,float NoV)
```

AST · строки 365–425

```
367 Объявляет — float3 V;
368 Записывает в V.x значение sqrt( 1.0f - NoV * NoV )
369 Записывает в V.y значение 0
370 Записывает в V.z значение NoV
372 Объявляет — float A = 0;
373 Объявляет — float B = 0;
374 Объявляет — float C = 0;
376 Объявляет — const uint NumSamples = 64;
377 Цикл — for( uint i = 0; i < NumSamples; i++ )
379   Объявляет — float2 E = Hammersley( i, NumSamples, Random );
382   Объявляет — float3 H = ImportanceSampleGGX( E, Pow4(Roughness) ).xyz;
383   Объявляет — float3 L = 2 * dot( V, H ) * H - V;
385   Объявляет — float NoL = saturate( L.z );
386   Объявляет — float NoH = saturate( H.z );
387   Объявляет — float VoH = saturate( dot( V, H ) );
389   Если ( NoL > 0 )
391     Объявляет — float a = Square( Roughness );
392     Объявляет — float a2 = a*a;
393     Объявляет — float Vis = Vis_SmithJointApprox( a2, NoV, NoL );
394     Объявляет — float Vis_SmithV = NoL * sqrt( NoV * (NoV - NoV * a2) + a2 );
395     Объявляет — float Vis_SmithL = NoV * sqrt( NoL * (NoL - NoL * a2) + a2 );
401     Объявляет — float NoL_Vis_PDF = NoL * Vis * (4 * VoH / NoH);
403     Объявляет — float Fc = pow( 1 - VoH, 5 );
404     Обновляет A операцией += с (1 - Fc) * NoL_Vis_PDF
405     Обновляет B операцией += с Fc * NoL_Vis_PDF
410   Объявляет — float3 L = CosineSampleHemisphere( E ).xyz;
411   Объявляет — float3 H = normalize(V + L);
413   Объявляет — float NoL = saturate( L.z );
414   Объявляет — float NoH = saturate( H.z );
415   Объявляет — float VoH = saturate( dot( V, H ) );
417   Объявляет — float FD90 = ( 0.5 + 2 * VoH * VoH ) * Roughness;
418   Объявляет — float FdV = 1 + (FD90 - 1) * pow( 1 - NoV, 5 );
419   Объявляет — float FdL = 1 + (FD90 - 1) * pow( 1 - NoL, 5 );
420   Обновляет C операцией += с FdV * FdL * ( 1 - 0.3333 * Roughness )
424 Возвращает float3( A, B, C ) / NumSamples
```

<a id="sym-918241"></a>

## ApproximateSpecularIBL

Shaders/Private/AmbientCubemapComposite.usf, строка 427 · function

```
float3 ApproximateSpecularIBL(uint2 Random,float3 SpecularColor,float Roughness,float3 N,float3 V)
```

AST · строки 427–439

```
430 Объявляет — float3 R = 2 * dot( V, N ) * N - V;
431 Объявляет — float3 PrefilteredColor = PrefilterEnvMap( Random, Roughness, R );
435 Объявляет — float NoV = saturate( dot( N, V ) );
436 Объявляет — float2 AB = IntegrateBRDF( Random, Roughness, NoV ).xy;
438 Возвращает PrefilteredColor * ( SpecularColor * AB.x + AB.y )
```

<a id="sym-918242"></a>

## ImageBasedLightingHair

Shaders/Private/AmbientCubemapComposite.usf, строка 442 · function

```
float3 ImageBasedLightingHair(FGBufferData GBuffer,float3 V,float3 N,uint2 Random)
```

AST с фрагментами · строки 442–472

```
444 Объявляет — float3 Lighting = 0;
446 Объявляет — uint NumSamples = 32;
448 Объявляет — FHairTransmittanceData HairTransmittance = InitHairTransmittanceData(true);
450 Объявляет — LOOP for( uint i = 0;
451 Операция — i < NumSamples
451 Фрагмент с неоднозначным синтаксисом — i++ )
453 Объявляет — float2 E = Hammersley( i, NumSamples, Random );
454 Объявляет — float3 L = UniformSampleSphere( E ).xyz;
457 Объявляет — float3 SampleColor = AmbientCubemap.SampleLevel( AmbientCubemapSampler, L, 0 ).rgb;
459 Объявляет — float PDF = 1.0 / (4 * PI);
461 Объявляет — float InvWeight = PDF * NumSamples;
462 Объявляет — float Weight = rcp( InvWeight );
464 Объявляет — float3 Shading = 0;
465 Записывает в Shading значение HairShading( GBuffer, L, V, N, 1, HairTransmittance, 0, 0, Random )
467 Обновляет Lighting операцией += с SampleColor * Shading * Weight
471 Возвращает Lighting
```

<a id="sym-918243"></a>

## StereoSetupPS

Shaders/Private/AmbientCubemapComposite.usf, строка 484 · prototype

```
StereoSetupPS(StereoInput)
```

Вхождение вызова · строки 484–484

```
484 В теле другой функции вызывается StereoSetupPS(StereoInput). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-918244"></a>

## StereoSetupVF

Shaders/Private/AnisotropyPassShader.usf, строка 45 · prototype

```
StereoSetupVF(Input,StereoOutput)
```

[Одноимённые определения макроса](macros.md#macro-1854)

Употребления имени в той же области · [строка 44](symbols-0925.md#sym-924829)

<a id="sym-918245"></a>

## StereoSetupPS

Shaders/Private/AnisotropyPassShader.usf, строка 105 · prototype

```
StereoSetupPS(StereoInput)
```

Вхождение вызова · строки 105–105

```
105 В теле другой функции вызывается StereoSetupPS(StereoInput). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-918246"></a>

## CalcMaterialParametersEx

Shaders/Private/AnisotropyPassShader.usf, строка 114 · prototype

```
CalcMaterialParametersEx(MaterialParameters,PixelMaterialInputs,SvPosition,ScreenPosition,bIsFrontFace,TranslatedWorldPosition,PixelPositionExcludingWPO)
```

Вхождение вызова · строки 114–114

```
114 В теле другой функции вызывается CalcMaterialParametersEx(MaterialParameters, PixelMaterialInputs, SvPosition, ScreenPosition, bIsFrontFace, TranslatedWorldPosition, PixelPositionExcludingWPO). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-918247"></a>

## CalcMaterialParameters

Shaders/Private/AnisotropyPassShader.usf, строка 116 · prototype

```
CalcMaterialParameters(MaterialParameters,PixelMaterialInputs,SvPosition,bIsFrontFace)
```

Вхождение вызова · строки 116–116

```
116 В теле другой функции вызывается CalcMaterialParameters(MaterialParameters, PixelMaterialInputs, SvPosition, bIsFrontFace). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-918248"></a>

## ApplyPixelDepthOffsetToMaterialParameters

Shaders/Private/AnisotropyPassShader.usf, строка 120 · prototype

```
ApplyPixelDepthOffsetToMaterialParameters(MaterialParameters,PixelMaterialInputs,OutDepth)
```

Вхождение вызова · строки 120–120

```
120 В теле другой функции вызывается ApplyPixelDepthOffsetToMaterialParameters(MaterialParameters, PixelMaterialInputs, OutDepth). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-918249"></a>

## SetIsRectLight

Shaders/Private/AreaLightCommon.ush, строка 25 · function

```
void SetIsRectLight(inout FAreaLight AreaLight,bool bIsRectLight)
```

AST · строки 25–28

```
27 Записывает в AreaLight.IsRectAndDiffuseMicroReflWeight значение (AreaLight.IsRectAndDiffuseMicroReflWeight & 0xFFFFFFFE) | (bIsRectLight ? 0x1 : 0x0)
```

<a id="sym-918250"></a>

## IsRectLight

Shaders/Private/AreaLightCommon.ush, строка 30 · function

```
bool IsRectLight(FAreaLight AreaLight)
```

AST · строки 30–33

```
32 Возвращает (AreaLight.IsRectAndDiffuseMicroReflWeight & 0x00000001) == 0x1
```

<a id="sym-918251"></a>

## SetAreaLightDiffuseMicroReflWeight

Shaders/Private/AreaLightCommon.ush, строка 35 · function

```
void SetAreaLightDiffuseMicroReflWeight(inout FAreaLight AreaLight,float Weight)
```

AST · строки 35–39

```
38 Записывает в AreaLight.IsRectAndDiffuseMicroReflWeight значение (AreaLight.IsRectAndDiffuseMicroReflWeight & 0x00000001) | (asuint(Weight) << 1)
```

<a id="sym-918252"></a>

## GetAreaLightDiffuseMicroReflWeight

Shaders/Private/AreaLightCommon.ush, строка 41 · function

```
float GetAreaLightDiffuseMicroReflWeight(FAreaLight AreaLight)
```

Возвращает результат asfloat с аргументами AreaLight.IsRectAndDiffuseMicroReflWeight >> 1. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 41–44

```
43 Возвращает asfloat(AreaLight.IsRectAndDiffuseMicroReflWeight >> 1)
```

<a id="sym-918253"></a>

## IsAreaLight

Shaders/Private/AreaLightCommon.ush, строка 46 · function

```
bool IsAreaLight(FAreaLight AreaLight)
```

AST · строки 46–49

```
48 Возвращает IsRectLight(AreaLight) || GetAreaLightDiffuseMicroReflWeight(AreaLight) < 1.0f
```

<a id="sym-918254"></a>

## InitAreaLight

Shaders/Private/AreaLightCommon.ush, строка 51 · function

```
FAreaLight InitAreaLight()
```

AST · строки 51–66

```
53 Объявляет — FAreaLight AreaLight;
54 Записывает в AreaLight.SphereSinAlpha значение 0
55 Записывает в AreaLight.SphereSinAlphaSoft значение 0
56 Записывает в AreaLight.LineCosSubtended значение 1
57 Записывает в AreaLight.DiffuseL значение 0
58 Записывает в AreaLight.SpecularL значение 0
59 Записывает в AreaLight.NoL значение 1
60 Записывает в AreaLight.Falloff значение 1
61 Записывает в AreaLight.FalloffColor значение 1
62 Записывает в AreaLight.Rect значение (FRect)0
63 Записывает в AreaLight.IsRectAndDiffuseMicroReflWeight значение 0
64 Записывает в AreaLight.Texture значение InitRectTexture()
65 Возвращает AreaLight
```

<a id="sym-918255"></a>

## CheckNop

Shaders/Private/AssertionMacros.ush, строка 61 · function

```
void CheckNop()
```

AST · строки 61–61

```
61 Пустое тело функции.
```

<a id="sym-918256"></a>

## GuardSlowNop

Shaders/Private/AssertionMacros.ush, строка 76 · function

```
void GuardSlowNop()
```

AST · строки 76–76

```
76 Пустое тело функции.
```

<a id="sym-918257"></a>

## RoundToUInt

Shaders/Private/BCCompressionCommon.ush, строка 20 · function

```
uint RoundToUInt(float X)
```

AST · строки 20–23

```
22 Возвращает (uint)round(X)
```

<a id="sym-918258"></a>

## Float3ToUint565

Shaders/Private/BCCompressionCommon.ush, строка 26 · function

```
uint Float3ToUint565(in float3 Color)
```

AST · строки 26–33

```
28 Объявляет — float3 Scale = float3(31.f, 63.f, 31.f);
29 Объявляет — float3 ColorScaled = round(saturate(Color) * Scale);
30 Объявляет — uint ColorPacked = ((uint)ColorScaled.r << 11) | ((uint)ColorScaled.g << 5) | (uint)ColorScaled.b;
32 Возвращает ColorPacked
```

<a id="sym-918259"></a>

## Float3ToUint565_Ceil

Shaders/Private/BCCompressionCommon.ush, строка 37 · function

```
uint Float3ToUint565_Ceil(inout float3 Color)
```

AST · строки 37–45

```
39 Объявляет — float3 Scale = float3(31.f, 63.f, 31.f);
40 Объявляет — float3 ColorScaled = ceil(saturate(Color) * Scale);
41 Объявляет — uint ColorPacked = ((uint)ColorScaled.r << 11) | ((uint)ColorScaled.g << 5) | (uint)ColorScaled.b;
42 Записывает в Color значение ColorScaled / Scale
44 Возвращает ColorPacked
```

<a id="sym-918260"></a>

## Float3ToUint565_Floor

Shaders/Private/BCCompressionCommon.ush, строка 49 · function

```
uint Float3ToUint565_Floor(inout float3 Color)
```

AST · строки 49–57

```
51 Объявляет — float3 Scale = float3(31.f, 63.f, 31.f);
52 Объявляет — float3 ColorScaled = floor(saturate(Color) * Scale);
53 Объявляет — uint ColorPacked = ((uint)ColorScaled.r << 11) | ((uint)ColorScaled.g << 5) | (uint)ColorScaled.b;
54 Записывает в Color значение ColorScaled / Scale
56 Возвращает ColorPacked
```

<a id="sym-918261"></a>

## GetMinMax

Shaders/Private/BCCompressionCommon.ush, строка 60 · function

```
void GetMinMax(in float Block[16],out float OutMin,out float OutMax)
```

AST · строки 60–70

```
62 Записывает в OutMin значение Block[0]
63 Записывает в OutMax значение Block[0]
65 Цикл — for (int i=1; i<16; ++i)
67   Записывает в OutMin значение min(OutMin, Block[i])
68   Записывает в OutMax значение max(OutMax, Block[i])
```

<a id="sym-918262"></a>

## GetMinMax

Shaders/Private/BCCompressionCommon.ush, строка 73 · function

```
void GetMinMax(in float Block0[16],in float Block1[16],out float OutMin0,out float OutMax0,out float OutMin1,out float OutMax1)
```

AST · строки 73–87

```
75 Записывает в OutMin0 значение Block0[0]
76 Записывает в OutMax0 значение Block0[0]
77 Записывает в OutMin1 значение Block1[0]
78 Записывает в OutMax1 значение Block1[0]
80 Цикл — for (int i=1; i<16; ++i)
82   Записывает в OutMin0 значение min(OutMin0, Block0[i])
83   Записывает в OutMax0 значение max(OutMax0, Block0[i])
84   Записывает в OutMin1 значение min(OutMin1, Block1[i])
85   Записывает в OutMax1 значение max(OutMax1, Block1[i])
```

<a id="sym-918263"></a>

## GetMinMax

Shaders/Private/BCCompressionCommon.ush, строка 90 · function

```
void GetMinMax(in float3 Block[16],out float3 OutMin,out float3 OutMax)
```

AST · строки 90–100

```
92 Записывает в OutMin значение Block[0]
93 Записывает в OutMax значение Block[0]
95 Цикл — for (int i=1; i<16; ++i)
97   Записывает в OutMin значение min(OutMin, Block[i])
98   Записывает в OutMax значение max(OutMax, Block[i])
```

<a id="sym-918264"></a>

## GetPackedColorBlockIndices

Shaders/Private/BCCompressionCommon.ush, строка 103 · function

```
uint GetPackedColorBlockIndices(in float3 Block[16],in float3 MinColor,in float3 MaxColor)
```

AST · строки 103–124

```
105 Объявляет — uint PackedIndices = 0;
108 Объявляет — float3 Range = MinColor - MaxColor;
109 Объявляет — float Scale = 3.f / dot(Range, Range);
110 Объявляет — float3 ScaledRange = Range * Scale;
111 Объявляет — float Bias = (dot(MaxColor, MaxColor) - dot(MaxColor, MinColor)) * Scale;
113 Цикл — for (int i=15; i>=0; --i)
116   Объявляет — uint Index = RoundToUInt(dot(Block[i], ScaledRange) + Bias);
118   Обновляет Index операцией += с (Index > 0) - (3 * (Index == 3))
120   Записывает в PackedIndices значение (PackedIndices<<2)|Index
123 Возвращает PackedIndices
```

<a id="sym-918265"></a>

## GetPackedAlphaBlockIndices

Shaders/Private/BCCompressionCommon.ush, строка 128 · function

```
uint2 GetPackedAlphaBlockIndices(in float Block[16],in float MinAlpha,in float MaxAlpha)
```

AST · строки 128–167

```
130 Объявляет — uint2 PackedIndices = 0;
133 Объявляет — float Range = MinAlpha - MaxAlpha;
134 Объявляет — float Scale = 7.f / Range;
135 Объявляет — float Bias = -Scale * MaxAlpha;
137 Объявляет — uint i = 0;
139 Цикл — for (i=0; i<5; ++i)
142   Объявляет — uint Index = RoundToUInt(Block[i] * Scale + Bias);
144   Обновляет Index операцией += с (Index > 0) - (7 * (Index == 7))
146   Обновляет PackedIndices.x операцией |= с (Index << (i*3 + 16))
151 Записывает в i значение 5
152 Объявляет — uint Index = RoundToUInt(Block[i] * Scale + Bias);
153 Обновляет Index операцией += с (Index > 0) - (7 * (Index == 7))
154 Обновляет PackedIndices.x операцией |= с (Index << 31)
155 Обновляет PackedIndices.y операцией |= с (Index >> 1)
159 Цикл — for (i=6; i<16; ++i)
161   Объявляет — uint Index = RoundToUInt(Block[i] * Scale + Bias);
162   Обновляет Index операцией += с (Index > 0) - (7 * (Index == 7 ? 1 : 0))
163   Обновляет PackedIndices.y операцией |= с (Index << (i*3 - 16))
166 Возвращает PackedIndices
```

<a id="sym-918266"></a>

## CompressBC1Block

Shaders/Private/BCCompressionCommon.ush, строка 170 · function

```
uint2 CompressBC1Block(in float3 Block[16])
```

AST · строки 170–185

```
172 Объявляет — float3 MinColor, MaxColor;
173 Вызывает GetMinMax( Block, MinColor, MaxColor )
175 Объявляет — uint MinColor565 = Float3ToUint565_Floor( MinColor );
176 Объявляет — uint MaxColor565 = Float3ToUint565_Ceil( MaxColor );
178 Объявляет — uint Indices = 0;
179 Если (MinColor565 < MaxColor565)
181   Записывает в Indices значение GetPackedColorBlockIndices( Block, MinColor, MaxColor )
184 Возвращает uint2((MinColor565 << 16) | MaxColor565, Indices)
```

<a id="sym-918267"></a>

## CompressBC1Block_SRGB

Shaders/Private/BCCompressionCommon.ush, строка 189 · function

```
uint2 CompressBC1Block_SRGB(in float3 Block[16])
```

AST · строки 189–204

```
191 Объявляет — float3 MinColor, MaxColor;
192 Вызывает GetMinMax( Block, MinColor, MaxColor )
194 Объявляет — uint MinColor565 = Float3ToUint565( LinearToSrgb(MinColor) );
195 Объявляет — uint MaxColor565 = Float3ToUint565( LinearToSrgb(MaxColor) );
197 Объявляет — uint Indices = 0;
198 Если (MinColor565 < MaxColor565)
200   Записывает в Indices значение GetPackedColorBlockIndices( Block, MinColor, MaxColor )
203 Возвращает uint2((MinColor565 << 16) | MaxColor565, Indices)
```

<a id="sym-918268"></a>

## CompressBC3Block

Shaders/Private/BCCompressionCommon.ush, строка 207 · function

```
uint4 CompressBC3Block(in float3 BlockRGB[16],in float BlockA[16])
```

AST · строки 207–234

```
209 Объявляет — float3 MinColor, MaxColor;
210 Вызывает GetMinMax( BlockRGB, MinColor, MaxColor )
212 Объявляет — uint MinColor565 = Float3ToUint565_Floor( MinColor );
213 Объявляет — uint MaxColor565 = Float3ToUint565_Ceil( MaxColor );
215 Объявляет — float MinAlpha, MaxAlpha;
216 Вызывает GetMinMax( BlockA, MinAlpha, MaxAlpha )
218 Объявляет — uint MinAlphaUint = RoundToUInt(MinAlpha * 255.f);
219 Объявляет — uint MaxAlphaUint = RoundToUInt(MaxAlpha * 255.f);
221 Объявляет — uint ColorIndices = 0;
222 Если (MinColor565 < MaxColor565)
224   Записывает в ColorIndices значение GetPackedColorBlockIndices( BlockRGB, MinColor, MaxColor )
227 Объявляет — uint2 AlphaIndices = 0;
228 Если (MinAlphaUint < MaxAlphaUint)
230   Записывает в AlphaIndices значение GetPackedAlphaBlockIndices(BlockA, MinAlpha, MaxAlpha)
233 Возвращает uint4((MinAlphaUint << 8) | MaxAlphaUint | AlphaIndices.x, AlphaIndices.y, (MinColor565 << 16) | MaxColor565, ColorIndices)
```

<a id="sym-918269"></a>

## CompressBC3Block_SRGB

Shaders/Private/BCCompressionCommon.ush, строка 238 · function

```
uint4 CompressBC3Block_SRGB(in float3 BlockRGB[16],in float BlockA[16])
```

AST · строки 238–265

```
240 Объявляет — float3 MinColor, MaxColor;
241 Вызывает GetMinMax( BlockRGB, MinColor, MaxColor )
243 Объявляет — uint MinColor565 = Float3ToUint565( LinearToSrgb( MinColor ) );
244 Объявляет — uint MaxColor565 = Float3ToUint565( LinearToSrgb( MaxColor ) );
246 Объявляет — float MinAlpha, MaxAlpha;
247 Вызывает GetMinMax( BlockA, MinAlpha, MaxAlpha )
249 Объявляет — uint MinAlphaUint = RoundToUInt(MinAlpha * 255.f);
250 Объявляет — uint MaxAlphaUint = RoundToUInt(MaxAlpha * 255.f);
252 Объявляет — uint ColorIndices = 0;
253 Если (MinColor565 < MaxColor565)
255   Записывает в ColorIndices значение GetPackedColorBlockIndices(BlockRGB, MinColor, MaxColor)
258 Объявляет — uint2 AlphaIndices = 0;
259 Если (MinAlphaUint < MaxAlphaUint)
261   Записывает в AlphaIndices значение GetPackedAlphaBlockIndices(BlockA, MinAlpha, MaxAlpha)
264 Возвращает uint4((MinAlphaUint << 8) | MaxAlphaUint | AlphaIndices.x, AlphaIndices.y, (MinColor565 << 16) | MaxColor565, ColorIndices)
```

<a id="sym-918270"></a>

## CompressBC4Block

Shaders/Private/BCCompressionCommon.ush, строка 268 · function

```
uint2 CompressBC4Block(in float Block[16])
```

AST · строки 268–287

```
270 Объявляет — float MinAlpha, MaxAlpha;
271 Вызывает GetMinMax( Block, MinAlpha, MaxAlpha )
273 Объявляет — uint MinAlphaUint = RoundToUInt(MinAlpha * 255.f);
274 Объявляет — uint MaxAlphaUint = RoundToUInt(MaxAlpha * 255.f);
276 Объявляет — uint2 Indices = 0;
277 Если (MinAlphaUint < MaxAlphaUint)
279   Записывает в Indices значение GetPackedAlphaBlockIndices( Block, MinAlpha, MaxAlpha )
282 Объявляет — uint2 BC4Block = 0;
283 Записывает в BC4Block.x значение (MinAlphaUint << 8) | MaxAlphaUint
284 Обновляет BC4Block.x операцией |= с Indices.x
285 Записывает в BC4Block.y значение Indices.y
286 Возвращает BC4Block
```

<a id="sym-918271"></a>

## CompressBC5Block

Shaders/Private/BCCompressionCommon.ush, строка 290 · function

```
uint4 CompressBC5Block(in float BlockU[16],in float BlockV[16])
```

AST · строки 290–313

```
292 Объявляет — float MinU, MaxU, MinV, MaxV;
293 Вызывает GetMinMax( BlockU, BlockV, MinU, MaxU, MinV, MaxV )
295 Объявляет — uint MinUUint = RoundToUInt(MinU * 255.f);
296 Объявляет — uint MaxUUint = RoundToUInt(MaxU * 255.f);
297 Объявляет — uint MinVUint = RoundToUInt(MinV * 255.f);
298 Объявляет — uint MaxVUint = RoundToUInt(MaxV * 255.f);
300 Объявляет — uint2 IndicesU = 0;
301 Если (MinUUint < MaxUUint)
303   Записывает в IndicesU значение GetPackedAlphaBlockIndices( BlockU, MinU, MaxU )
306 Объявляет — uint2 IndicesV = 0;
307 Если (MinVUint < MaxVUint)
309   Записывает в IndicesV значение GetPackedAlphaBlockIndices( BlockV, MinV, MaxV )
312 Возвращает uint4((MinUUint << 8) | MaxUUint | IndicesU.x, IndicesU.y, (MinVUint << 8) | MaxVUint | IndicesV.x, IndicesV.y)
```

<a id="sym-918272"></a>

## RGB2YCoCg

Shaders/Private/BCCompressionCommon.ush, строка 316 · function

```
float3 RGB2YCoCg(float3 RGB)
```

AST · строки 316–322

```
318 Объявляет — float Y = (RGB.r + 2.f * RGB.g + RGB.b) * 0.25f;
319 Объявляет — float Co = ((2.f * RGB.r - 2.f * RGB.b) * 0.25f + 128.f / 255.f);
320 Объявляет — float Cg = ((-RGB.r + 2.f * RGB.g - RGB.b) * 0.25f + 128.f / 255.f);
321 Возвращает float3(Y, Co, Cg)
```

<a id="sym-918273"></a>

## GetYCoCgScale

Shaders/Private/BCCompressionCommon.ush, строка 326 · function

```
float2 GetYCoCgScale(float2 MinCoCg,float2 MaxCoCg)
```

AST · строки 326–334

```
328 Записывает в MinCoCg значение abs(MinCoCg - 128.f / 255.f)
329 Записывает в MaxCoCg значение abs(MaxCoCg - 128.f / 255.f)
331 Объявляет — float MaxComponent = max(max(MinCoCg.x, MinCoCg.y), max(MaxCoCg.x, MaxCoCg.y));
333 Возвращает (MaxComponent < 32.f / 255.f) ? float2(4.f, 0.25f) : (MaxComponent < 64.f / 255.f) ? float2(2.f, 0.5f) : float2(1.f, 1.f)
```

<a id="sym-918274"></a>

## ApplyYCoCgScale

Shaders/Private/BCCompressionCommon.ush, строка 336 · function

```
void ApplyYCoCgScale(inout float2 MinCoCg,inout float2 MaxCoCg,float Scale)
```

AST · строки 336–340

```
338 Записывает в MinCoCg значение (MinCoCg - 128.f / 255.f) * Scale + 128.f / 255.f
339 Записывает в MaxCoCg значение (MaxCoCg - 128.f / 255.f) * Scale + 128.f / 255.f
```

<a id="sym-918275"></a>

## InsetCoCgEndPoints

Shaders/Private/BCCompressionCommon.ush, строка 343 · function

```
void InsetCoCgEndPoints(inout float2 MinCoCg,inout float2 MaxCoGg)
```

AST · строки 343–348

```
345 Объявляет — float2 Inset = (MaxCoGg - MinCoCg - (8.f / 255.f)) / 16.f;
346 Записывает в MinCoCg значение saturate(MinCoCg + Inset)
347 Записывает в MaxCoGg значение saturate(MaxCoGg - Inset)
```

<a id="sym-918276"></a>

## InsetLumaEndPoints

Shaders/Private/BCCompressionCommon.ush, строка 351 · function

```
void InsetLumaEndPoints(inout float MinY,inout float MaxY)
```

AST · строки 351–356

```
353 Объявляет — float Inset = (MaxY - MinY - (16.f / 255.f)) / 32.f;
354 Записывает в MinY значение saturate(MinY + Inset)
355 Записывает в MaxY значение saturate(MaxY - Inset)
```

<a id="sym-918277"></a>

## AdjustMinMaxDiagonalYCoCg

Shaders/Private/BCCompressionCommon.ush, строка 359 · function

```
void AdjustMinMaxDiagonalYCoCg(const float3 Block[16],inout float2 MinCoCg,inout float2 MaxCoGg)
```

AST · строки 359–375

```
361 Объявляет — float2 MidCoCg = (MaxCoGg + MinCoCg) * 0.5;
363 Объявляет — float Sum = 0.f;
364 Цикл — for (int i = 0; i < 16; i++)
366   Объявляет — float2 Diff = Block[i].yz - MidCoCg;
367   Обновляет Sum операцией += с Diff.x * Diff.y
369 Если (Sum < 0.f)
371   Объявляет — float Temp = MaxCoGg.y;
372   Записывает в MaxCoGg.y значение MinCoCg.y
373   Записывает в MinCoCg.y значение Temp
```

<a id="sym-918278"></a>

## CoCgToUint565

Shaders/Private/BCCompressionCommon.ush, строка 377 · function

```
uint CoCgToUint565(inout float2 CoCg)
```

AST · строки 377–385

```
379 Объявляет — float2 Scale = float2(31.f, 63.f);
380 Объявляет — float2 ColorScaled = round(saturate(CoCg) * Scale);
381 Объявляет — uint ColorPacked = ((uint)ColorScaled.r << 11) | ((uint)ColorScaled.g << 5);
382 Записывает в CoCg значение ColorScaled / Scale
384 Возвращает ColorPacked
```

<a id="sym-918279"></a>

## GetPackedCoCgBlockIndices

Shaders/Private/BCCompressionCommon.ush, строка 388 · function

```
uint GetPackedCoCgBlockIndices(in float3 Block[16],in float2 MinCoCg,in float2 MaxCoCg)
```

AST · строки 388–409

```
390 Объявляет — uint PackedIndices = 0;
393 Объявляет — float2 Range = MinCoCg - MaxCoCg;
394 Объявляет — float Scale = 3.f / dot(Range, Range);
395 Объявляет — float2 ScaledRange = Range * Scale;
396 Объявляет — float Bias = (dot(MaxCoCg, MaxCoCg) - dot(MaxCoCg, MinCoCg)) * Scale;
398 Цикл — for (int i = 15; i >= 0; --i)
401   Объявляет — uint Index = RoundToUInt(dot(Block[i].yz, ScaledRange) + Bias);
403   Обновляет Index операцией += с (Index > 0) - (3 * (Index == 3))
405   Записывает в PackedIndices значение (PackedIndices << 2) | Index
408 Возвращает PackedIndices
```

<a id="sym-918280"></a>

## GetPackedLumaBlockIndices

Shaders/Private/BCCompressionCommon.ush, строка 412 · function

```
uint2 GetPackedLumaBlockIndices(in float3 Block[16],in float MinAlpha,in float MaxAlpha)
```

AST · строки 412–451

```
414 Объявляет — uint2 PackedIndices = 0;
417 Объявляет — float Range = MinAlpha - MaxAlpha;
418 Объявляет — float Scale = 7.f / Range;
419 Объявляет — float Bias = -Scale * MaxAlpha;
421 Объявляет — uint i = 0;
423 Цикл — for (i = 0; i < 5; ++i)
426   Объявляет — uint Index = RoundToUInt(Block[i].x * Scale + Bias);
428   Обновляет Index операцией += с (Index > 0) - (7 * (Index == 7))
430   Обновляет PackedIndices.x операцией |= с (Index << (i * 3 + 16))
435 Записывает в i значение 5
436 Объявляет — uint Index = RoundToUInt(Block[i].x * Scale + Bias);
437 Обновляет Index операцией += с (Index > 0) - (7 * (Index == 7))
438 Обновляет PackedIndices.x операцией |= с (Index << 31)
439 Обновляет PackedIndices.y операцией |= с (Index >> 1)
443 Цикл — for (i = 6; i < 16; ++i)
445   Объявляет — uint Index = RoundToUInt(Block[i].x * Scale + Bias);
446   Обновляет Index операцией += с (Index > 0) - (7 * (Index == 7 ? 1 : 0))
447   Обновляет PackedIndices.y операцией |= с (Index << (i * 3 - 16))
450 Возвращает PackedIndices
```

<a id="sym-918281"></a>

## CompressBC3BlockYCoCg

Shaders/Private/BCCompressionCommon.ush, строка 454 · function

```
uint4 CompressBC3BlockYCoCg(in float3 Block[16])
```

AST · строки 454–487

```
456 Цикл — for (int i = 0; i < 16; ++i)
458   Записывает в Block[i] значение RGB2YCoCg(Block[i])
461 Объявляет — float3 MinColor, MaxColor;
462 Вызывает GetMinMax(Block, MinColor, MaxColor)
464 Вызывает AdjustMinMaxDiagonalYCoCg(Block, MinColor.yz, MaxColor.yz)
466 Объявляет — float2 Scale = GetYCoCgScale(MinColor.yz, MaxColor.yz);
468 Вызывает ApplyYCoCgScale(MinColor.yz, MaxColor.yz, Scale.x)
470 Вызывает InsetCoCgEndPoints(MinColor.yz, MaxColor.yz)
472 Объявляет — uint MinColor565 = CoCgToUint565(MinColor.yz) | ((uint)Scale.x - 1);
473 Объявляет — uint MaxColor565 = CoCgToUint565(MaxColor.yz) | ((uint)Scale.x - 1);
475 Вызывает ApplyYCoCgScale(MinColor.yz, MaxColor.yz, Scale.y)
477 Объявляет — uint CoCgIndices = GetPackedCoCgBlockIndices(Block, MinColor.yz, MaxColor.yz);
479 Вызывает InsetLumaEndPoints(MinColor.x, MaxColor.x)
481 Объявляет — uint MinLumaUint = RoundToUInt(MinColor.x * 255.f);
482 Объявляет — uint MaxLumaUint = RoundToUInt(MaxColor.x * 255.f);
484 Объявляет — uint2 Indices = GetPackedLumaBlockIndices(Block, MinColor.x, MaxColor.x);
486 Возвращает uint4((MinLumaUint << 8) | MaxLumaUint | Indices.x, Indices.y, (MinColor565 << 16) | MaxColor565, CoCgIndices)
```

<a id="sym-918282"></a>

## Quantize10

Shaders/Private/BCCompressionCommon.ush, строка 489 · function

```
float3 Quantize10(float3 X)
```

AST · строки 489–492

```
491 Возвращает (f32tof16(X) * 1024.0f) / (0x7bff + 1.0f)
```

<a id="sym-918283"></a>

## ComputeIndexBC6HIndex

Shaders/Private/BCCompressionCommon.ush, строка 494 · function

```
uint ComputeIndexBC6HIndex(float3 Color,float3 BlockVector,float EndPoint0Pos,float EndPoint1Pos)
```

AST · строки 494–499

```
496 Объявляет — float Pos = (float)f32tof16(dot(Color, BlockVector));
497 Объявляет — float NormalizedPos = saturate((Pos - EndPoint0Pos) / (EndPoint1Pos - EndPoint0Pos));
498 Возвращает (uint)clamp(NormalizedPos * 14.93333f + 0.03333f + 0.5f, 0.0f, 15.0f)
```

<a id="sym-918284"></a>

## CompressBC6HBlock

Shaders/Private/BCCompressionCommon.ush, строка 502 · function

```
uint4 CompressBC6HBlock(in float3 BlockRGB[16])
```

AST · строки 502–573

```
505 Объявляет — float3 BlockMin = BlockRGB[0];
506 Объявляет — float3 BlockMax = BlockRGB[0];
508 Цикл — for (uint TexelIndex = 1; TexelIndex < 16; ++TexelIndex)
510   Записывает в BlockMin значение min(BlockMin, BlockRGB[TexelIndex])
511   Записывает в BlockMax значение max(BlockMax, BlockRGB[TexelIndex])
515 Объявляет — float3 BlockVector = BlockMax - BlockMin;
516 Записывает в BlockVector значение BlockVector / (BlockVector.x + BlockVector.y + BlockVector.z)
518 Объявляет — float3 Endpoint0 = Quantize10(BlockMin);
519 Объявляет — float3 Endpoint1 = Quantize10(BlockMax);
520 Объявляет — float EndPoint0Pos = (float)f32tof16(dot(BlockMin, BlockVector));
521 Объявляет — float EndPoint1Pos = (float)f32tof16(dot(BlockMax, BlockVector));
524 Объявляет — uint FixupIndex = ComputeIndexBC6HIndex(BlockRGB[0], BlockVector, EndPoint0Pos, EndPoint1Pos);
525 Если (FixupIndex > 7)
527   Вызывает Swap(EndPoint0Pos, EndPoint1Pos)
528   Вызывает Swap(Endpoint0, Endpoint1)
532 Объявляет — uint Indices[16] = { 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0 };
533 Цикл — for (uint TexelIndex = 0; TexelIndex < 16; ++TexelIndex)
535   Записывает в Indices[TexelIndex] значение ComputeIndexBC6HIndex(BlockRGB[TexelIndex], BlockVector, EndPoint0Pos, EndPoint1Pos)
538 Объявляет — uint4 Block = 0;
541 Записывает в Block.x значение 0x03
544 Обновляет Block.x операцией |= с (uint)Endpoint0.x << 5
545 Обновляет Block.x операцией |= с (uint)Endpoint0.y << 15
546 Обновляет Block.x операцией |= с (uint)Endpoint0.z << 25
547 Обновляет Block.y операцией |= с (uint)Endpoint0.z >> 7
548 Обновляет Block.y операцией |= с (uint)Endpoint1.x << 3
549 Обновляет Block.y операцией |= с (uint)Endpoint1.y << 13
550 Обновляет Block.y операцией |= с (uint)Endpoint1.z << 23
551 Обновляет Block.z операцией |= с (uint)Endpoint1.z >> 9
554 Обновляет Block.z операцией |= с Indices[0] << 1
555 Обновляет Block.z операцией |= с Indices[1] << 4
556 Обновляет Block.z операцией |= с Indices[2] << 8
557 Обновляет Block.z операцией |= с Indices[3] << 12
558 Обновляет Block.z операцией |= с Indices[4] << 16
559 Обновляет Block.z операцией |= с Indices[5] << 20
560 Обновляет Block.z операцией |= с Indices[6] << 24
561 Обновляет Block.z операцией |= с Indices[7] << 28
562 Обновляет Block.w операцией |= с Indices[8] << 0
563 Обновляет Block.w операцией |= с Indices[9] << 4
564 Обновляет Block.w операцией |= с Indices[10] << 8
565 Обновляет Block.w операцией |= с Indices[11] << 12
566 Обновляет Block.w операцией |= с Indices[12] << 16
567 Обновляет Block.w операцией |= с Indices[13] << 20
568 Обновляет Block.w операцией |= с Indices[14] << 24
569 Обновляет Block.w операцией |= с Indices[15] << 28
572 Возвращает Block
```

<a id="sym-918285"></a>

## Quantize7

Shaders/Private/BCCompressionCommon.ush, строка 575 · function

```
uint3 Quantize7(float3 X)
```

AST · строки 575–578

```
577 Возвращает (uint3(X * 0xFF)) >> 1
```

<a id="sym-918286"></a>

## ComputeBC7Index

Shaders/Private/BCCompressionCommon.ush, строка 580 · function

```
uint ComputeBC7Index(float3 Color,float3 BlockVector,float EndPoint0Pos,float EndPoint1Pos)
```

AST · строки 580–585

```
582 Объявляет — float Pos = dot(Color, BlockVector);
583 Объявляет — float NormalizedPos = saturate((Pos - EndPoint0Pos) / (EndPoint1Pos - EndPoint0Pos));
584 Возвращает (uint)clamp(NormalizedPos * 14.93333f + 0.03333f + 0.5f, 0.0f, 15.0f)
```

<a id="sym-918287"></a>

## OptimizeEndpointsBC7

Shaders/Private/BCCompressionCommon.ush, строка 588 · function

```
void OptimizeEndpointsBC7(float3 Texels[16],inout float3 BlockMin,inout float3 BlockMax)
```

AST · строки 588–625

```
590 Объявляет — float3 BlockVector = BlockMax - BlockMin;
592 Объявляет — float EndPoint0Pos = dot(BlockMin, BlockVector);
593 Объявляет — float EndPoint1Pos = dot(BlockMax, BlockVector);
595 Объявляет — float3 AlphaTexelSum = 0.0f;
596 Объявляет — float3 BetaTexelSum = 0.0f;
597 Объявляет — float AlphaBetaSum = 0.0f;
598 Объявляет — float AlphaSqSum = 0.0f;
599 Объявляет — float BetaSqSum = 0.0f;
601 Цикл — for (uint TexelIndex = 0; TexelIndex < 16; ++TexelIndex)
603   Объявляет — uint Index = ComputeBC7Index(Texels[TexelIndex], BlockVector, EndPoint0Pos, EndPoint1Pos);
605   Объявляет — float Beta = saturate(Index / 15.0f);
606   Объявляет — float Alpha = 1.0f - Beta;
608   Обновляет AlphaTexelSum операцией += с Alpha * Texels[TexelIndex]
609   Обновляет BetaTexelSum операцией += с Beta * Texels[TexelIndex]
611   Обновляет AlphaBetaSum операцией += с Alpha * Beta
613   Обновляет AlphaSqSum операцией += с Alpha * Alpha
614   Обновляет BetaSqSum операцией += с Beta * Beta
617 Объявляет — float Det = AlphaSqSum * BetaSqSum - AlphaBetaSum * AlphaBetaSum;
619 Если (abs(Det) > 0.1f)
621   Объявляет — float RcpDet = rcp(Det);
622   Записывает в BlockMin значение saturate(RcpDet * (AlphaTexelSum * BetaSqSum - BetaTexelSum * AlphaBetaSum))
623   Записывает в BlockMax значение saturate(RcpDet * (BetaTexelSum * AlphaSqSum - AlphaTexelSum * AlphaBetaSum))
```

<a id="sym-918288"></a>

## CompressBC7Block

Shaders/Private/BCCompressionCommon.ush, строка 628 · function

```
uint4 CompressBC7Block(in float3 BlockRGB[16])
```

AST · строки 628–709

```
631 Объявляет — float3 BlockMin = BlockRGB[0];
632 Объявляет — float3 BlockMax = BlockRGB[0];
634 Цикл — for (uint TexelIndex = 1; TexelIndex < 16; ++TexelIndex)
636   Записывает в BlockMin значение min(BlockMin, BlockRGB[TexelIndex])
637   Записывает в BlockMax значение max(BlockMax, BlockRGB[TexelIndex])
641 Ветка препроцессора — #if LEAST_SQUARES_ENDPOINT_OPTIMIZATION
643   Вызывает OptimizeEndpointsBC7(BlockRGB, BlockMin, BlockMax)
647 Объявляет — float3 BlockVector = BlockMax - BlockMin;
649 Объявляет — uint3 Endpoint0 = Quantize7(BlockMin);
650 Объявляет — uint3 Endpoint1 = Quantize7(BlockMax);
651 Объявляет — float EndPoint0Pos = dot(BlockMin, BlockVector);
652 Объявляет — float EndPoint1Pos = dot(BlockMax, BlockVector);
655 Объявляет — uint FixupIndex = ComputeBC7Index(BlockRGB[0], BlockVector, EndPoint0Pos, EndPoint1Pos);
656 Если (FixupIndex > 7)
658   Вызывает Swap(EndPoint0Pos, EndPoint1Pos)
659   Вызывает Swap(Endpoint0, Endpoint1)
663 Объявляет — uint Indices[16] = { 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0 };
664 Цикл — for (uint TexelIndex = 0; TexelIndex < 16; ++TexelIndex)
666   Записывает в Indices[TexelIndex] значение ComputeBC7Index(BlockRGB[TexelIndex], BlockVector, EndPoint0Pos, EndPoint1Pos)
669 Объявляет — uint4 Block = 0;
670 Записывает в Block.x значение 0
671 Записывает в Block.y значение 0
672 Записывает в Block.z значение 0
673 Записывает в Block.w значение 0
676 Записывает в Block.x значение 0x40
679 Обновляет Block.x операцией |= с Endpoint0.x << 7
680 Обновляет Block.x операцией |= с Endpoint1.x << 14
681 Обновляет Block.x операцией |= с Endpoint0.y << 21
682 Обновляет Block.x операцией |= с Endpoint1.y << 28
683 Обновляет Block.y операцией |= с Endpoint1.y >> 4
684 Обновляет Block.y операцией |= с Endpoint0.z << 3
685 Обновляет Block.y операцией |= с Endpoint1.z << 10
690 Обновляет Block.z операцией |= с Indices[0] << 1
691 Обновляет Block.z операцией |= с Indices[1] << 4
692 Обновляет Block.z операцией |= с Indices[2] << 8
693 Обновляет Block.z операцией |= с Indices[3] << 12
694 Обновляет Block.z операцией |= с Indices[4] << 16
695 Обновляет Block.z операцией |= с Indices[5] << 20
696 Обновляет Block.z операцией |= с Indices[6] << 24
697 Обновляет Block.z операцией |= с Indices[7] << 28
698 Обновляет Block.w операцией |= с Indices[8] << 0
699 Обновляет Block.w операцией |= с Indices[9] << 4
700 Обновляет Block.w операцией |= с Indices[10] << 8
701 Обновляет Block.w операцией |= с Indices[11] << 12
702 Обновляет Block.w операцией |= с Indices[12] << 16
703 Обновляет Block.w операцией |= с Indices[13] << 20
704 Обновляет Block.w операцией |= с Indices[14] << 24
705 Обновляет Block.w операцией |= с Indices[15] << 28
708 Возвращает Block
```

<a id="sym-918289"></a>

## Quantize7A

Shaders/Private/BCCompressionCommon.ush, строка 711 · function

```
uint4 Quantize7A(float4 X)
```

AST · строки 711–714

```
713 Возвращает (uint4(X * 0xFF)) >> 1
```

<a id="sym-918290"></a>

## ComputeBC7AIndex

Shaders/Private/BCCompressionCommon.ush, строка 716 · function

```
uint ComputeBC7AIndex(float4 Color,float4 BlockVector,float EndPoint0Pos,float EndPoint1Pos)
```

AST · строки 716–721

```
718 Объявляет — float Pos = dot(Color, BlockVector);
719 Объявляет — float NormalizedPos = saturate((Pos - EndPoint0Pos) / (EndPoint1Pos - EndPoint0Pos));
720 Возвращает (uint)clamp(NormalizedPos * 14.93333f + 0.03333f + 0.5f, 0.0f, 15.0f)
```

<a id="sym-918291"></a>

## OptimizeEndpointsBC7A

Shaders/Private/BCCompressionCommon.ush, строка 724 · function

```
void OptimizeEndpointsBC7A(float4 Texels[16],inout float4 BlockMin,inout float4 BlockMax)
```

AST · строки 724–761

```
726 Объявляет — float4 BlockVector = BlockMax - BlockMin;
728 Объявляет — float EndPoint0Pos = dot(BlockMin, BlockVector);
729 Объявляет — float EndPoint1Pos = dot(BlockMax, BlockVector);
731 Объявляет — float4 AlphaTexelSum = 0.0f;
732 Объявляет — float4 BetaTexelSum = 0.0f;
733 Объявляет — float AlphaBetaSum = 0.0f;
734 Объявляет — float AlphaSqSum = 0.0f;
735 Объявляет — float BetaSqSum = 0.0f;
737 Цикл — for (uint TexelIndex = 0; TexelIndex < 16; ++TexelIndex)
739   Объявляет — uint Index = ComputeBC7AIndex(Texels[TexelIndex], BlockVector, EndPoint0Pos, EndPoint1Pos);
741   Объявляет — float Beta = saturate(Index / 15.0f);
742   Объявляет — float Alpha = 1.0f - Beta;
744   Обновляет AlphaTexelSum операцией += с Alpha * Texels[TexelIndex]
745   Обновляет BetaTexelSum операцией += с Beta * Texels[TexelIndex]
747   Обновляет AlphaBetaSum операцией += с Alpha * Beta
749   Обновляет AlphaSqSum операцией += с Alpha * Alpha
750   Обновляет BetaSqSum операцией += с Beta * Beta
753 Объявляет — float Det = AlphaSqSum * BetaSqSum - AlphaBetaSum * AlphaBetaSum;
755 Если (abs(Det) > 0.1f)
757   Объявляет — float RcpDet = rcp(Det);
758   Записывает в BlockMin значение saturate(RcpDet * (AlphaTexelSum * BetaSqSum - BetaTexelSum * AlphaBetaSum))
759   Записывает в BlockMax значение saturate(RcpDet * (BetaTexelSum * AlphaSqSum - AlphaTexelSum * AlphaBetaSum))
```

<a id="sym-918292"></a>

## CompressBC7ABlock

Shaders/Private/BCCompressionCommon.ush, строка 764 · function

```
uint4 CompressBC7ABlock(in float4 BlockRGBA[16])
```

AST · строки 764–846

```
767 Объявляет — float4 BlockMin = BlockRGBA[0];
768 Объявляет — float4 BlockMax = BlockRGBA[0];
770 Цикл — for (uint TexelIndex = 1; TexelIndex < 16; ++TexelIndex)
772   Записывает в BlockMin значение min(BlockMin, BlockRGBA[TexelIndex])
773   Записывает в BlockMax значение max(BlockMax, BlockRGBA[TexelIndex])
777 Ветка препроцессора — #if LEAST_SQUARES_ENDPOINT_OPTIMIZATION
779   Вызывает OptimizeEndpointsBC7A(BlockRGBA, BlockMin, BlockMax)
783 Объявляет — float4 BlockVector = BlockMax - BlockMin;
784 Объявляет — uint4 Endpoint0 = Quantize7A(BlockMin);
785 Объявляет — uint4 Endpoint1 = Quantize7A(BlockMax);
786 Объявляет — float EndPoint0Pos = dot(BlockMin, BlockVector);
787 Объявляет — float EndPoint1Pos = dot(BlockMax, BlockVector);
790 Объявляет — uint FixupIndex = ComputeBC7AIndex(BlockRGBA[0], BlockVector, EndPoint0Pos, EndPoint1Pos);
791 Если (FixupIndex > 7)
793   Вызывает Swap(EndPoint0Pos, EndPoint1Pos)
794   Вызывает Swap(Endpoint0, Endpoint1)
798 Объявляет — uint Indices[16] = { 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0 };
799 Цикл — for (uint TexelIndex = 0; TexelIndex < 16; ++TexelIndex)
801   Записывает в Indices[TexelIndex] значение ComputeBC7AIndex(BlockRGBA[TexelIndex], BlockVector, EndPoint0Pos, EndPoint1Pos)
804 Объявляет — uint4 Block = 0;
805 Записывает в Block.x значение 0
806 Записывает в Block.y значение 0
807 Записывает в Block.z значение 0
808 Записывает в Block.w значение 0
811 Записывает в Block.x значение 0x40
814 Обновляет Block.x операцией |= с Endpoint0.x << 7
815 Обновляет Block.x операцией |= с Endpoint1.x << 14
816 Обновляет Block.x операцией |= с Endpoint0.y << 21
817 Обновляет Block.x операцией |= с Endpoint1.y << 28
818 Обновляет Block.y операцией |= с Endpoint1.y >> 4
819 Обновляет Block.y операцией |= с Endpoint0.z << 3
820 Обновляет Block.y операцией |= с Endpoint1.z << 10
821 Обновляет Block.y операцией |= с Endpoint0.w << 17
822 Обновляет Block.y операцией |= с Endpoint1.w << 24
827 Обновляет Block.z операцией |= с Indices[0] << 1
828 Обновляет Block.z операцией |= с Indices[1] << 4
829 Обновляет Block.z операцией |= с Indices[2] << 8
830 Обновляет Block.z операцией |= с Indices[3] << 12
831 Обновляет Block.z операцией |= с Indices[4] << 16
832 Обновляет Block.z операцией |= с Indices[5] << 20
833 Обновляет Block.z операцией |= с Indices[6] << 24
834 Обновляет Block.z операцией |= с Indices[7] << 28
835 Обновляет Block.w операцией |= с Indices[8] << 0
836 Обновляет Block.w операцией |= с Indices[9] << 4
837 Обновляет Block.w операцией |= с Indices[10] << 8
838 Обновляет Block.w операцией |= с Indices[11] << 12
839 Обновляет Block.w операцией |= с Indices[12] << 16
840 Обновляет Block.w операцией |= с Indices[13] << 20
841 Обновляет Block.w операцией |= с Indices[14] << 24
842 Обновляет Block.w операцией |= с Indices[15] << 28
845 Возвращает Block
```

<a id="sym-918293"></a>

## Init

Shaders/Private/BRDF.ush, строка 24 · function

```
void Init(inout BxDFContext Context,half3 N,half3 V,half3 L)
```

AST · строки 24–41

```
26 Записывает в Context.NoL значение dot(N, L)
27 Записывает в Context.NoV значение dot(N, V)
28 Записывает в Context.VoL значение dot(V, L)
29 Объявляет — float InvLenH = rsqrt( 2 + 2 * Context.VoL );
30 Записывает в Context.NoH значение saturate( ( Context.NoL + Context.NoV ) * InvLenH )
31 Записывает в Context.VoH значение saturate( InvLenH + InvLenH * Context.VoL )
35 Записывает в Context.XoV значение 0.0f
36 Записывает в Context.XoL значение 0.0f
37 Записывает в Context.XoH значение 0.0f
38 Записывает в Context.YoV значение 0.0f
39 Записывает в Context.YoL значение 0.0f
40 Записывает в Context.YoH значение 0.0f
```

<a id="sym-918294"></a>

## Init

Shaders/Private/BRDF.ush, строка 43 · function

```
void Init(inout BxDFContext Context,half3 N,half3 X,half3 Y,half3 V,half3 L)
```

AST · строки 43–60

```
45 Записывает в Context.NoL значение dot(N, L)
46 Записывает в Context.NoV значение dot(N, V)
47 Записывает в Context.VoL значение dot(V, L)
48 Объявляет — float InvLenH = rsqrt( 2 + 2 * Context.VoL );
49 Записывает в Context.NoH значение saturate( ( Context.NoL + Context.NoV ) * InvLenH )
50 Записывает в Context.VoH значение saturate( InvLenH + InvLenH * Context.VoL )
54 Записывает в Context.XoV значение dot(X, V)
55 Записывает в Context.XoL значение dot(X, L)
56 Записывает в Context.XoH значение (Context.XoL + Context.XoV) * InvLenH
57 Записывает в Context.YoV значение dot(Y, V)
58 Записывает в Context.YoL значение dot(Y, L)
59 Записывает в Context.YoH значение (Context.YoL + Context.YoV) * InvLenH
```

<a id="sym-918295"></a>

## SphereMaxNoH

Shaders/Private/BRDF.ush, строка 63 · function

```
void SphereMaxNoH(inout BxDFContext Context,float SinAlpha,bool bNewtonIteration)
```

AST · строки 63–137

```
65 Если ( SinAlpha > 0 )
67   Объявляет — float CosAlpha = sqrt( 1 - Pow2( SinAlpha ) );
69   Объявляет — float RoL = 2 * Context.NoL * Context.NoV - Context.VoL;
70   Если ( RoL >= CosAlpha )
72     Записывает в Context.NoH значение 1
73     Записывает в Context.XoH значение 0
74     Записывает в Context.YoH значение 0
75     Записывает в Context.VoH значение abs( Context.NoV )
77   Иначе
79     Объявляет — float rInvLengthT = SinAlpha * rsqrt( 1 - RoL*RoL );
80     Объявляет — float NoTr = rInvLengthT * ( Context.NoV - RoL * Context.NoL );
82     Ветка препроцессора — #if 0
83       Объявляет — float XoTr = rInvLengthT * ( Context.XoV - RoL * Context.XoL );
84       Объявляет — float YoTr = rInvLengthT * ( Context.YoV - RoL * Context.YoL );
86     Объявляет — float VoTr = rInvLengthT * ( 2 * Context.NoV*Context.NoV - 1 - RoL * Context.VoL );
88     Если (bNewtonIteration)
91       Объявляет — float NxLoV = sqrt( saturate( 1 - Pow2(Context.NoL) - Pow2(Context.NoV) - Pow2(Context.VoL) + 2 * Context.NoL * Context.NoV * Context.VoL ) );
93       Объявляет — float NoBr = rInvLengthT * NxLoV;
94       Объявляет — float VoBr = rInvLengthT * NxLoV * 2 * Context.NoV;
96       Объявляет — float NoLVTr = Context.NoL * CosAlpha + Context.NoV + NoTr;
97       Объявляет — float VoLVTr = Context.VoL * CosAlpha + 1 + VoTr;
99       Объявляет — float p = NoBr * VoLVTr;
100       Объявляет — float q = NoLVTr * VoLVTr;
101       Объявляет — float s = VoBr * NoLVTr;
103       Объявляет — float xNum = q * ( -0.5 * p + 0.25 * VoBr * NoLVTr );
104       Объявляет — float xDenom = p*p + s * (s - 2*p) + NoLVTr * ( (Context.NoL * CosAlpha + Context.NoV) * Pow2(VoLVTr) + q * (-0.5 * (VoLVTr + Context.VoL * CosAlpha) - 0.5) );
105       Объявляет — float TwoX1 = 2 * xNum / ( Pow2(xDenom) + Pow2(xNum) );
106       Объявляет — float SinTheta = TwoX1 * xDenom;
107       Объявляет — float CosTheta = 1.0 - TwoX1 * xNum;
108       Записывает в NoTr значение CosTheta * NoTr + SinTheta * NoBr
109       Записывает в VoTr значение CosTheta * VoTr + SinTheta * VoBr
112     Записывает в Context.NoL значение Context.NoL * CosAlpha + NoTr
114     Ветка препроцессора — #if 0
115       Записывает в Context.XoL значение Context.XoL * CosAlpha + XoTr
116       Записывает в Context.YoL значение Context.YoL * CosAlpha + YoTr
118     Записывает в Context.VoL значение Context.VoL * CosAlpha + VoTr
120     Ветка препроцессора — #if SUBSTRATE_ENABLED
124       Записывает в Context.VoL значение clamp(Context.VoL, -1.0, 1.0)
127     Объявляет — float InvLenH = rsqrt( 2 + 2 * Context.VoL );
128     Записывает в Context.NoH значение saturate( ( Context.NoL + Context.NoV ) * InvLenH )
130     Ветка препроцессора — #if 0
131       Записывает в Context.XoH значение ((Context.XoL + Context.XoV) * InvLenH)
132       Записывает в Context.YoH значение ((Context.YoL + Context.YoV) * InvLenH)
134     Записывает в Context.VoH значение saturate( InvLenH + InvLenH * Context.VoL )
```

<a id="sym-918296"></a>

## Diffuse_Lambert

Shaders/Private/BRDF.ush, строка 157 · function

```
half3 Diffuse_Lambert(half3 DiffuseColor)
```

AST · строки 157–160

```
159 Возвращает DiffuseColor * (1 / PI)
```

<a id="sym-918297"></a>

## Diffuse_Burley

Shaders/Private/BRDF.ush, строка 163 · function

```
float3 Diffuse_Burley(float3 DiffuseColor,float Roughness,float NoV,float NoL,float VoH)
```

AST · строки 163–169

```
165 Объявляет — float FD90 = 0.5 + 2 * VoH * VoH * Roughness;
166 Объявляет — float FdV = 1 + (FD90 - 1) * Pow5( 1 - NoV );
167 Объявляет — float FdL = 1 + (FD90 - 1) * Pow5( 1 - NoL );
168 Возвращает DiffuseColor * ( (1 / PI) * FdV * FdL )
```

<a id="sym-918298"></a>

## Diffuse_OrenNayar

Shaders/Private/BRDF.ush, строка 172 · function

```
float3 Diffuse_OrenNayar(float3 DiffuseColor,float Roughness,float NoV,float NoL,float VoH)
```

AST · строки 172–182

```
174 Объявляет — float a = Roughness * Roughness;
175 Объявляет — float s = a;
176 Объявляет — float s2 = s * s;
177 Объявляет — float VoL = 2 * VoH * VoH - 1;
178 Объявляет — float Cosri = VoL - NoV * NoL;
179 Объявляет — float C1 = 1 - 0.5 * s2 / (s2 + 0.33);
180 Объявляет — float C2 = 0.45 * s2 / (s2 + 0.09) * Cosri * ( Cosri >= 0 ? rcp( max( NoL, NoV ) ) : 1 );
181 Возвращает DiffuseColor / PI * ( C1 + C2 ) * ( 1 + Roughness * 0.5 )
```

<a id="sym-918299"></a>

## Diffuse_Gotanda

Shaders/Private/BRDF.ush, строка 185 · function

```
float3 Diffuse_Gotanda(float3 DiffuseColor,float Roughness,float NoV,float NoL,float VoH)
```

AST · строки 185–210

```
187 Объявляет — float a = Roughness * Roughness;
188 Объявляет — float a2 = a * a;
189 Объявляет — float F0 = 0.04;
190 Объявляет — float VoL = 2 * VoH * VoH - 1;
191 Объявляет — float Cosri = VoL - NoV * NoL;
192 Ветка препроцессора — #if 1
193   Объявляет — float a2_13 = a2 + 1.36053;
194   Объявляет — float Fr = ( 1 - ( 0.542026*a2 + 0.303573*a ) / a2_13 ) * ( 1 - pow( 1 - NoV, 5 - 4*a2 ) / a2_13 ) * ( ( -0.733996*a2*a + 1.50912*a2 - 1.16402*a ) * pow( 1 - NoV, 1 + rcp(39*a2*a2+1) ) + 1 );
196   Объявляет — float Lm = ( max( 1 - 2*a, 0 ) * ( 1 - Pow5( 1 - NoL ) ) + min( 2*a, 1 ) ) * ( 1 - 0.5*a * (NoL - 1) ) * NoL;
197   Объявляет — float Vd = ( a2 / ( (a2 + 0.09) * (1.31072 + 0.995584 * NoV) ) ) * ( 1 - pow( 1 - NoL, ( 1 - 0.3726732 * NoV * NoV ) / ( 0.188566 + 0.38841 * NoV ) ) );
198   Объявляет — float Bp = Cosri < 0 ? 1.4 * NoV * NoL * Cosri : Cosri;
199   Объявляет — float Lr = (21.0 / 20.0) * (1 - F0) * ( Fr * Lm + Vd + Bp );
200   Возвращает DiffuseColor / PI * Lr
201   Ветка препроцессора — #else
202     Объявляет — float a2_13 = a2 + 1.36053;
203     Объявляет — float Fr = ( 1 - ( 0.542026*a2 + 0.303573*a ) / a2_13 ) * ( 1 - pow( 1 - NoV, 5 - 4*a2 ) / a2_13 ) * ( ( -0.733996*a2*a + 1.50912*a2 - 1.16402*a ) * pow( 1 - NoV, 1 + rcp(39*a2*a2+1) ) + 1 );
204     Объявляет — float Lm = ( max( 1 - 2*a, 0 ) * ( 1 - Pow5( 1 - NoL ) ) + min( 2*a, 1 ) ) * ( 1 - 0.5*a + 0.5*a * NoL );
205     Объявляет — float Vd = ( a2 / ( (a2 + 0.09) * (1.31072 + 0.995584 * NoV) ) ) * ( 1 - pow( 1 - NoL, ( 1 - 0.3726732 * NoV * NoV ) / ( 0.188566 + 0.38841 * NoV ) ) );
206     Объявляет — float Bp = Cosri < 0 ? 1.4 * NoV * Cosri : Cosri / max( NoL, 1e-8 );
207     Объявляет — float Lr = (21.0 / 20.0) * (1 - F0) * ( Fr * Lm + Vd + Bp );
208     Возвращает DiffuseColor / PI * Lr
```

<a id="sym-918300"></a>

## Diffuse_EON

Shaders/Private/BRDF.ush, строка 213 · function

```
float3 Diffuse_EON(float3 DiffuseColor,float Roughness,float NoV,float NoL,float VoL)
```

AST · строки 213–233

```
216 Объявляет — float3 Rho = DiffuseColor * (1.0 + (0.189468 - 0.189468 * DiffuseColor) * Roughness);
219 Объявляет — float S = VoL - NoV * NoL;
220 Объявляет — float SOverT = max(S * rcp(max(1e-6, max(NoV, NoL))), S);
221 Объявляет — const float constant1_FON = 0.5f - 2.0f / (3.0f * PI);
223 Объявляет — float AF = 1 - Roughness * (1 - 1 / (1 + constant1_FON));
224 Объявляет — float f_ss = AF * (1 + Roughness * SOverT);
227 Объявляет — const float g1 = 0.262048f;
228 Объявляет — float GoverPi_V = g1 - g1 * NoV;
230 Объявляет — float f_ms = 1.0f - AF * (1 + Roughness * GoverPi_V);
232 Возвращает Rho * (f_ss + Rho * f_ms) * (1.0 / PI)
```

<a id="sym-918301"></a>

## Diffuse_GGX_Rough

Shaders/Private/BRDF.ush, строка 238 · function

```
float3 Diffuse_GGX_Rough(float3 DiffuseColor,float Roughness,float NoV,float NoL,float VoH,float NoH,float RetroReflectivityWeight)
```

AST · строки 238–293

```
241 Записывает в NoV значение saturate(NoV)
242 Записывает в NoL значение saturate(NoL)
243 Записывает в VoH значение saturate(VoH)
244 Записывает в NoH значение saturate(NoH)
245 Ветка препроцессора — #if ROUGH_DIFFUSE_BRDF_VERSION == 3
248   Объявляет — float VoL = 2 * VoH * VoH - 1;
249   Возвращает Diffuse_EON(DiffuseColor, RetroReflectivityWeight * Roughness * 0.4, NoV, NoL, VoL)
250   Ветка препроцессора — #elif ROUGH_DIFFUSE_BRDF_VERSION == 2
252     Обновляет Roughness операцией *= с RetroReflectivityWeight
253     Объявляет — const float Alpha = Roughness * Roughness;
257     Объявляет — const float FSmooth = 1;
258     Объявляет — const float Scale = max(0.55 - 0.2 * Roughness, 1.25 - 1.6 * Roughness);
259     Объявляет — const float Bias = saturate(4 * Alpha);
260     Объявляет — const float FRough = Scale * (NoH + Bias) * rcp(NoH + 0.025) * VoH * VoH;
261     Объявляет — const float DiffuseSS = lerp(FSmooth, FRough, Roughness);
262     Объявляет — const float DiffuseMS = Alpha * 0.38;
263     Возвращает (1 / PI) * DiffuseColor * (DiffuseSS + DiffuseMS)
264     Ветка препроцессора — #else
267       Объявляет — float a2 = Pow4(Roughness);
269       Объявляет — float g = saturate( (1.0 / 18.0) * log2( 2 * rcpFast(a2) - 1 ) );
271       Объявляет — float F0 = VoH + Pow5( 1 - VoH );
272       Объявляет — float FdV = 1 - 0.75 * Pow5( 1 - NoV );
273       Объявляет — float FdL = 1 - 0.75 * Pow5( 1 - NoL );
276       Объявляет — float Fd = lerp( F0, FdV * FdL, saturate( 2.2 * g - 0.5 ) );
279       Объявляет — float Fb = ( (34.5 * g - 59 ) * g + 24.5 ) * VoH * exp2( -max( 73.2 * g - 21.2, 8.9 ) * sqrtFast( NoH ) );
281       Обновляет Fb операцией *= с RetroReflectivityWeight
283       Объявляет — float Lobe = (1 / PI) * (Fd + Fb);
289       Записывает в Lobe значение min(1.0, Lobe)
291       Возвращает DiffuseColor * Lobe
```

<a id="sym-918302"></a>

## D_Blinn

Shaders/Private/BRDF.ush, строка 296 · function

```
float D_Blinn(float a2,float NoH)
```

AST · строки 296–300

```
298 Объявляет — float n = 2 / a2 - 2;
299 Возвращает (n+2) / (2*PI) * PhongShadingPow( NoH, n )
```

<a id="sym-918303"></a>

## D_Beckmann

Shaders/Private/BRDF.ush, строка 303 · function

```
float D_Beckmann(float a2,float NoH)
```

AST · строки 303–307

```
305 Объявляет — float NoH2 = NoH * NoH;
306 Возвращает exp( (NoH2 - 1) / (a2 * NoH2) ) / ( PI * a2 * NoH2 * NoH2 )
```

<a id="sym-918304"></a>

## D_GGX

Shaders/Private/BRDF.ush, строка 311 · function

```
float D_GGX(float a2,float NoH)
```

AST · строки 311–315

```
313 Объявляет — float d = ( NoH * a2 - NoH ) * NoH + 1;
314 Возвращает a2 / ( PI*d*d )
```

<a id="sym-918305"></a>

## D_GGXaniso

Shaders/Private/BRDF.ush, строка 319 · function

```
float D_GGXaniso(float ax,float ay,float NoH,float XoH,float YoH)
```

AST · строки 319–332

```
322 Ветка препроцессора — #if 1
323   Объявляет — float a2 = ax * ay;
324   Объявляет — float3 V = float3(ay * XoH, ax * YoH, a2 * NoH);
325   Объявляет — float S = dot(V, V);
327   Возвращает (1.0f / PI) * a2 * Square(a2 / S)
328   Ветка препроцессора — #else
329     Объявляет — float d = XoH*XoH / (ax*ax) + YoH*YoH / (ay*ay) + NoH*NoH;
330     Возвращает 1.0f / ( PI * ax*ay * d*d )
```

<a id="sym-918306"></a>

## Vis_Implicit

Shaders/Private/BRDF.ush, строка 334 · function

```
float Vis_Implicit()
```

AST · строки 334–337

```
336 Возвращает 0.25
```

<a id="sym-918307"></a>

## Vis_Neumann

Shaders/Private/BRDF.ush, строка 340 · function

```
float Vis_Neumann(float NoV,float NoL)
```

AST · строки 340–343

```
342 Возвращает 1 / ( 4 * max( NoL, NoV ) )
```

<a id="sym-918308"></a>

## Vis_Kelemen

Shaders/Private/BRDF.ush, строка 346 · function

```
float Vis_Kelemen(float VoH)
```

Возвращает результат rcp с аргументами  4 * VoH * VoH + 1e-5. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 346–350

```
349 Возвращает rcp( 4 * VoH * VoH + 1e-5)
```

<a id="sym-918309"></a>

## Vis_Schlick

Shaders/Private/BRDF.ush, строка 354 · function

```
float Vis_Schlick(float a2,float NoV,float NoL)
```

AST · строки 354–360

```
356 Объявляет — float k = sqrt(a2) * 0.5;
357 Объявляет — float Vis_SchlickV = NoV * (1 - k) + k;
358 Объявляет — float Vis_SchlickL = NoL * (1 - k) + k;
359 Возвращает 0.25 / ( Vis_SchlickV * Vis_SchlickL )
```

<a id="sym-918310"></a>

## Vis_Smith

Shaders/Private/BRDF.ush, строка 364 · function

```
float Vis_Smith(float a2,float NoV,float NoL)
```

AST · строки 364–369

```
366 Объявляет — float Vis_SmithV = NoV + sqrt( NoV * (NoV - NoV * a2) + a2 );
367 Объявляет — float Vis_SmithL = NoL + sqrt( NoL * (NoL - NoL * a2) + a2 );
368 Возвращает rcp( Vis_SmithV * Vis_SmithL )
```

<a id="sym-918311"></a>

## Vis_SmithJointApprox

Shaders/Private/BRDF.ush, строка 373 · function

```
float Vis_SmithJointApprox(float a2,float NoV,float NoL)
```

AST · строки 373–379

```
375 Объявляет — float a = sqrt(a2);
376 Объявляет — float Vis_SmithV = NoL * ( NoV * ( 1 - a ) + a );
377 Объявляет — float Vis_SmithL = NoV * ( NoL * ( 1 - a ) + a );
378 Возвращает 0.5 * rcp( Vis_SmithV + Vis_SmithL )
```

<a id="sym-918312"></a>

## Vis_SmithJoint

Shaders/Private/BRDF.ush, строка 382 · function

```
float Vis_SmithJoint(float a2,float NoV,float NoL)
```

AST · строки 382–387

```
384 Объявляет — float Vis_SmithV = NoL * sqrt(NoV * (NoV - NoV * a2) + a2);
385 Объявляет — float Vis_SmithL = NoV * sqrt(NoL * (NoL - NoL * a2) + a2);
386 Возвращает 0.5 * rcp(Vis_SmithV + Vis_SmithL)
```

<a id="sym-918313"></a>

## Vis_SmithJointAniso

Shaders/Private/BRDF.ush, строка 390 · function

```
float Vis_SmithJointAniso(float ax,float ay,float NoV,float NoL,float XoV,float XoL,float YoV,float YoL)
```

AST · строки 390–395

```
392 Объявляет — float Vis_SmithV = NoL * length(float3(ax * XoV, ay * YoV, NoV));
393 Объявляет — float Vis_SmithL = NoV * length(float3(ax * XoL, ay * YoL, NoL));
394 Возвращает 0.5 * rcp(Vis_SmithV + Vis_SmithL)
```

<a id="sym-918314"></a>

## F_None

Shaders/Private/BRDF.ush, строка 397 · function

```
float3 F_None(float3 SpecularColor)
```

AST · строки 397–400

```
399 Возвращает SpecularColor
```

<a id="sym-918315"></a>

## F_Schlick

Shaders/Private/BRDF.ush, строка 403 · function

```
float3 F_Schlick(float3 SpecularColor,float VoH)
```

AST · строки 403–410

```
405 Объявляет — float Fc = Pow5( 1 - VoH );
409 Возвращает saturate( 50.0 * SpecularColor.g ) * Fc + (1 - Fc) * SpecularColor
```

<a id="sym-918316"></a>

## F_Schlick

Shaders/Private/BRDF.ush, строка 412 · function

```
float3 F_Schlick(float3 F0,float3 F90,float VoH)
```

AST · строки 412–416

```
414 Объявляет — float Fc = Pow5(1 - VoH);
415 Возвращает F90 * Fc + (1 - Fc) * F0
```

<a id="sym-918317"></a>

## F_AdobeF82

Shaders/Private/BRDF.ush, строка 418 · function

```
float3 F_AdobeF82(float3 F0,float3 F82,float VoH)
```

AST · строки 418–427

```
423 Объявляет — const float Fc = Pow5(1 - VoH);
424 Объявляет — const float K = 49.0 / 46656.0;
425 Объявляет — float3 b = (K - K * F82) * (7776.0 + 9031.0 * F0);
426 Возвращает saturate(F0 + Fc * ((1 - F0) - b * (VoH - VoH * VoH)))
```

<a id="sym-918318"></a>

## F_Fresnel

Shaders/Private/BRDF.ush, строка 429 · function

```
float3 F_Fresnel(float3 SpecularColor,float VoH)
```

AST · строки 429–435

```
431 Объявляет — float3 SpecularColorSqrt = sqrt( clamp(SpecularColor, float3(0, 0, 0), float3(0.99, 0.99, 0.99) ) );
432 Объявляет — float3 n = ( 1 + SpecularColorSqrt ) / ( 1 - SpecularColorSqrt );
433 Объявляет — float3 g = sqrt( n*n + VoH*VoH - 1 );
434 Возвращает 0.5 * Square( (g - VoH) / (g + VoH) ) * ( 1 + Square( ((g+VoH)*VoH - 1) / ((g-VoH)*VoH + 1) ) )
```

<a id="sym-918319"></a>

## SheenLTC_Cofficients

Shaders/Private/BRDF.ush, строка 443 · function

```
float4 SheenLTC_Cofficients(float NoV,float Roughness,Texture2D InSheenLTCTexture,SamplerState InSheenSampler)
```

AST · строки 443–467

```
445 Ветка препроцессора — #if 1
446   Объявляет — const float Alpha = sqrt(Roughness);
447   Объявляет — const float SatNoV = saturate(abs(NoV) + 1e-5);
448   Объявляет — float2 UV = float2(Alpha, SatNoV);
449   Записывает в UV значение UV * (31.0 / 32.0) + (0.5 / 32.0)
450   Возвращает InSheenLTCTexture.SampleLevel(SharedSheenLTCSampler, UV, 0)
451   Ветка препроцессора — #else
454     Объявляет — float x = saturate(abs(NoV) + 1e-5);
455     Объявляет — float y = sqrt(Roughness);
457     Объявляет — float A = ((2.58126 * x + 0.813703 * y) * y) / (1.0 + 0.310327 * x * x + 2.60994 * x * y);
458     Объявляет — float B = sqrt(1.0 - x) * (y - 1.0) * y * y * y / (0.0000254053 + 1.71228 * x - 1.71506 * x * y + 1.34174 * y * y);
460     Объявляет — float s = y * (0.0206607 + 1.58491 * y) / (0.0379424 + y * (1.32227 + y));
461     Объявляет — float m = y * (-0.193854 + y * (-1.14885 + y * (1.7932 - 0.95943 * y * y))) / (0.046391 + y);
462     Объявляет — float o = y * (0.000654023 + (-0.0207818 + 0.119681 * y) * y) / (1.26264 + y * (-1.92021 + y));
463     Объявляет — float R = exp(-0.5 * Square((x - m) / s)) / (s * sqrt(2.0 * PI)) + o;
465     Возвращает float4(A, B, R, 0.0f)
```

<a id="sym-918320"></a>

## SheenLTC_DirectionalAlbedo

Shaders/Private/BRDF.ush, строка 469 · function

```
float SheenLTC_DirectionalAlbedo(float NoV,float Roughness,Texture2D InSheenLTCTexture,SamplerState InSheenSampler)
```

AST · строки 469–472

```
471 Возвращает SheenLTC_Cofficients(NoV, Roughness, InSheenLTCTexture, InSheenSampler).z
```

<a id="sym-918321"></a>

## SheenLTC_Sample

Shaders/Private/BRDF.ush, строка 475 · function

```
float3 SheenLTC_Sample(float3 CosSample,float3 V,half3 N,float NoV,float Roughness,Texture2D InSheenLTCTexture,SamplerState InSheenSampler)
```

AST · строки 475–489

```
477 Объявляет — const float4 LTC = SheenLTC_Cofficients(NoV, Roughness, InSheenLTCTexture, InSheenSampler);
478 Объявляет — const float aInv = LTC.x;
479 Объявляет — const float bInv = LTC.y;
481 Объявляет — const float3 LocalL = normalize(float3(CosSample.x - CosSample.z * bInv, CosSample.y, aInv * CosSample.z));
484 Объявляет — const float3 T1 = normalize(V - N * NoV);
485 Объявляет — const float3 T2 = cross(N, T1);
486 Объявляет — const float3x3 TangentBasis = float3x3(T1, T2, N);
487 Объявляет — const float3 S = mul(LocalL, TangentBasis);
488 Возвращает S
```

<a id="sym-918322"></a>

## SheenLTC_Eval

Shaders/Private/BRDF.ush, строка 493 · function

```
float SheenLTC_Eval(float3 V,float3 L,half3 N,float NoV,float Roughness,Texture2D InSheenLTCTexture,SamplerState InSheenSampler,inout float OutDirectionalAlbedo)
```

AST · строки 493–526

```
496 Объявляет — const float3 T1 = normalize(V - N * NoV);
497 Объявляет — const float3 T2 = cross(N, T1);
498 Объявляет — const float3x3 TangentBasis = float3x3(T1, T2, N);
502 Объявляет — const float3 LocalL = mul(TangentBasis, L);
504 Объявляет — const float4 LTC = SheenLTC_Cofficients(NoV, Roughness, InSheenLTCTexture, InSheenSampler);
505 Объявляет — const float aInv = LTC.x;
506 Объявляет — const float bInv = LTC.y;
507 Записывает в OutDirectionalAlbedo значение LTC.z
509 Объявляет — float3 WrappedLocalL = float3( aInv * LocalL.x + bInv * LocalL.z, aInv * LocalL.y, LocalL.z);
514 Объявляет — const float InvLenWrappedLocalL2 = rcp(length2(WrappedLocalL));
518 Объявляет — const float Jacobian = Pow2(aInv * InvLenWrappedLocalL2);
522 Объявляет — const float CosDistribution = WrappedLocalL.z / PI;
523 Объявляет — const float Out = CosDistribution * Jacobian;
525 Возвращает max(Out, 0.f)
```

<a id="sym-918323"></a>

## ModifyGGXAnisotropicNormalRoughness

Shaders/Private/BRDF.ush, строка 531 · function

```
void ModifyGGXAnisotropicNormalRoughness(float3 WorldTangent,float Anisotropy,inout float Roughness,inout float3 N,float3 V)
```

AST · строки 531–548

```
533 Если (abs(Anisotropy) > 0.0f)
535   Объявляет — float3 X = WorldTangent;
536   Объявляет — float3 Y = normalize(cross(N, X));
538   Объявляет — float3 AnisotropicDir = Anisotropy >= 0.0f ? Y : X;
539   Объявляет — float3 AnisotropicT = cross(AnisotropicDir, V);
540   Объявляет — float3 AnisotropicN = cross(AnisotropicT, AnisotropicDir);
542   Объявляет — float AnisotropicStretch = abs(Anisotropy) * saturate(5.0f * Roughness);
543   Записывает в N значение normalize(lerp(N, AnisotropicN, AnisotropicStretch))
544   Ветка препроцессора — #if 0
545     Обновляет Roughness операцией *= с saturate(1.2f - abs(Anisotropy))
```

<a id="sym-918324"></a>

## GetAnisotropicRoughness

Shaders/Private/BRDF.ush, строка 551 · function

```
void GetAnisotropicRoughness(float Alpha,float Anisotropy,out float ax,out float ay)
```

AST · строки 551–563

```
553 Ветка препроцессора — #if 1
556   Записывает в ax значение max(Alpha * (1.0 + Anisotropy), 0.001f)
557   Записывает в ay значение max(Alpha * (1.0 - Anisotropy), 0.001f)
558   Ветка препроцессора — #else
559     Объявляет — float K = sqrt(1.0f - 0.95f * Anisotropy);
560     Записывает в ax значение max(Alpha / K, 0.001f)
561     Записывает в ay значение max(Alpha * K, 0.001f)
```

<a id="sym-918325"></a>

## GetAnisotropicRoughness

Shaders/Private/BRDF.ush, строка 566 · function

```
float2 GetAnisotropicRoughness(float Roughness,float Anisotropy)
```

AST · строки 566–575

```
570 Объявляет — float2 Out = saturate(Roughness);
571 Записывает в Anisotropy значение clamp(Anisotropy, -1.0, 1.0)
572 Записывает в Out.x значение max(Roughness * sqrt(1.0 + Anisotropy), 0.001f)
573 Записывает в Out.y значение max(Roughness * sqrt(1.0 - Anisotropy), 0.001f)
574 Возвращает Out
```

<a id="sym-918326"></a>

## GetAnisotropicFactor

Shaders/Private/BRDF.ush, строка 578 · function

```
void GetAnisotropicFactor(float RoughnessX,float RoughnessY,inout float Anisotropy,inout float OriginalRoughness)
```

AST · строки 578–584

```
580 Объявляет — const float MinRoughness = 0.001f;
581 Объявляет — float r = Pow2(max(RoughnessX, MinRoughness) / max(RoughnessY, MinRoughness));
582 Записывает в Anisotropy значение (r - 1.0) / (r + 1.0)
583 Записывает в OriginalRoughness значение (RoughnessX + RoughnessY) / (sqrt(1.0 + Anisotropy) + sqrt(1.0 - Anisotropy))
```

<a id="sym-918327"></a>

## EnvBRDF

Shaders/Private/BRDF.ush, строка 592 · function

```
half3 EnvBRDF(half3 SpecularColor,half Roughness,half NoV)
```

AST · строки 592–600

```
595 Объявляет — float2 AB = Texture2DSampleLevel( PreIntegratedGF, PreIntegratedGFSampler, float2( NoV, Roughness ), 0 ).rg;
598 Объявляет — float3 GF = SpecularColor * AB.x + saturate( 50.0 * SpecularColor.g ) * AB.y;
599 Возвращает GF
```

<a id="sym-918328"></a>

## EnvBRDF

Shaders/Private/BRDF.ush, строка 602 · function

```
half3 EnvBRDF(half3 F0,half3 F90,half Roughness,half NoV)
```

AST · строки 602–608

```
605 Объявляет — float2 AB = Texture2DSampleLevel(PreIntegratedGF, PreIntegratedGFSampler, float2(NoV, Roughness), 0).rg;
606 Объявляет — float3 GF = F0 * AB.x + F90 * AB.y;
607 Возвращает GF
```

<a id="sym-918329"></a>

## EnvBRDFApproxLazarov

Shaders/Private/BRDF.ush, строка 610 · function

```
half2 EnvBRDFApproxLazarov(half Roughness,half NoV)
```

AST · строки 610–620

```
614 Объявляет — const half4 c0 = { -1, -0.0275, -0.572, 0.022 };
615 Объявляет — const half4 c1 = { 1, 0.0425, 1.04, -0.04 };
616 Объявляет — half4 r = Roughness * c0 + c1;
617 Объявляет — half a004 = min(r.x * r.x, exp2(-9.28 * NoV)) * r.x + r.y;
618 Объявляет — half2 AB = half2(-1.04, 1.04) * a004 + r.zw;
619 Возвращает AB
```

<a id="sym-918330"></a>

## EnvBRDFApprox

Shaders/Private/BRDF.ush, строка 622 · function

```
half3 EnvBRDFApprox(half3 SpecularColor,half Roughness,half NoV)
```

AST · строки 622–631

```
624 Объявляет — half2 AB = EnvBRDFApproxLazarov(Roughness, NoV);
628 Объявляет — float F90 = saturate( 50.0 * SpecularColor.g );
630 Возвращает SpecularColor * AB.x + F90 * AB.y
```

<a id="sym-918331"></a>

## EnvBRDFApprox

Shaders/Private/BRDF.ush, строка 633 · function

```
half3 EnvBRDFApprox(half3 F0,half3 F90,half Roughness,half NoV)
```

AST · строки 633–637

```
635 Объявляет — half2 AB = EnvBRDFApproxLazarov(Roughness, NoV);
636 Возвращает F0 * AB.x + F90 * AB.y
```

<a id="sym-918332"></a>

## EnvBRDFApproxNonmetal

Shaders/Private/BRDF.ush, строка 639 · function

```
half EnvBRDFApproxNonmetal(half Roughness,half NoV)
```

AST · строки 639–646

```
642 Объявляет — const half2 c0 = { -1, -0.0275 };
643 Объявляет — const half2 c1 = { 1, 0.0425 };
644 Объявляет — half2 r = Roughness * c0 + c1;
645 Возвращает min( r.x * r.x, exp2( -9.28 * NoV ) ) * r.x + r.y
```

<a id="sym-918333"></a>

## EnvBRDFApproxFullyRough

Shaders/Private/BRDF.ush, строка 648 · function

```
void EnvBRDFApproxFullyRough(inout half3 DiffuseColor,inout half3 SpecularColor)
```

AST · строки 648–654

```
651 Обновляет DiffuseColor операцией += с SpecularColor * 0.45
652 Записывает в SpecularColor значение 0
```

<a id="sym-918334"></a>

## EnvBRDFApproxFullyRough

Shaders/Private/BRDF.ush, строка 655 · function

```
void EnvBRDFApproxFullyRough(inout half3 DiffuseColor,inout half SpecularColor)
```

AST · строки 655–659

```
657 Обновляет DiffuseColor операцией += с SpecularColor * 0.45
658 Записывает в SpecularColor значение 0
```

<a id="sym-918335"></a>

## EnvBRDFApproxFullyRough

Shaders/Private/BRDF.ush, строка 660 · function

```
void EnvBRDFApproxFullyRough(inout half3 DiffuseColor,inout half3 F0,inout half3 F90)
```

AST · строки 660–664

```
662 Обновляет DiffuseColor операцией += с F0 * 0.45
663 Записывает в F0 значение F90 = 0
```

<a id="sym-918336"></a>

## D_InvBlinn

Shaders/Private/BRDF.ush, строка 667 · function

```
float D_InvBlinn(float a2,float NoH)
```

AST · строки 667–674

```
669 Объявляет — float A = 4;
670 Объявляет — float Cos2h = NoH * NoH;
671 Объявляет — float Sin2h = 1 - Cos2h;
673 Возвращает rcp( PI * (1 + A*a2) ) * ( 1 + A * exp( -Cos2h / a2 ) )
```

<a id="sym-918337"></a>

## D_InvBeckmann

Shaders/Private/BRDF.ush, строка 676 · function

```
float D_InvBeckmann(float a2,float NoH)
```

AST · строки 676–683

```
678 Объявляет — float A = 4;
679 Объявляет — float Cos2h = NoH * NoH;
680 Объявляет — float Sin2h = 1 - Cos2h;
681 Объявляет — float Sin4h = Sin2h * Sin2h;
682 Возвращает rcp( PI * (1 + A*a2) * Sin4h ) * ( Sin4h + A * exp( -Cos2h / (a2 * Sin2h) ) )
```

<a id="sym-918338"></a>

## D_InvGGX

Shaders/Private/BRDF.ush, строка 685 · function

```
float D_InvGGX(float a2,float NoH)
```

AST · строки 685–690

```
687 Объявляет — float A = 4;
688 Объявляет — float d = ( NoH - a2 * NoH ) * NoH + a2;
689 Возвращает rcp( PI * (1 + A*a2) ) * ( 1 + 4 * a2*a2 / ( d*d ) )
```

<a id="sym-918339"></a>

## Vis_Cloth

Shaders/Private/BRDF.ush, строка 692 · function

```
float Vis_Cloth(float NoV,float NoL)
```

AST · строки 692–695

```
694 Возвращает rcp( 4 * ( NoL + NoV - NoL * NoV ) )
```

<a id="sym-918340"></a>

## D_Charlie

Shaders/Private/BRDF.ush, строка 697 · function

```
float D_Charlie(float Roughness,float NoH)
```

AST · строки 697–703

```
699 Объявляет — float InvR = 1 / Roughness;
700 Объявляет — float Cos2H = NoH * NoH;
701 Объявляет — float Sin2H = 1 - Cos2H;
702 Возвращает (2 + InvR) * pow(Sin2H, InvR * 0.5) / (2 * PI)
```

<a id="sym-918341"></a>

## Vis_Charlie_L

Shaders/Private/BRDF.ush, строка 706 · function

```
float Vis_Charlie_L(float x,float r)
```

AST · строки 706–718

```
708 Записывает в r значение saturate(r)
709 Записывает в r значение 1.0 - (1. - r) * (1. - r)
711 Объявляет — float a = lerp(25.3245 , 21.5473 , r);
712 Объявляет — float b = lerp( 3.32435, 3.82987, r);
713 Объявляет — float c = lerp( 0.16801, 0.19823, r);
714 Объявляет — float d = lerp(-1.27393, -1.97760, r);
715 Объявляет — float e = lerp(-4.85967, -4.32054, r);
717 Возвращает a * rcp( (1 + b * pow(x, c)) + d * x + e)
```

<a id="sym-918342"></a>

## Vis_Charlie

Shaders/Private/BRDF.ush, строка 719 · function

```
float Vis_Charlie(float Roughness,float NoV,float NoL)
```

AST · строки 719–725

```
721 Объявляет — float VisV = NoV < 0.5 ? exp(Vis_Charlie_L(NoV, Roughness)) : exp(2 * Vis_Charlie_L(0.5, Roughness) - Vis_Charlie_L(1 - NoV, Roughness));
722 Объявляет — float VisL = NoL < 0.5 ? exp(Vis_Charlie_L(NoL, Roughness)) : exp(2 * Vis_Charlie_L(0.5, Roughness) - Vis_Charlie_L(1 - NoL, Roughness));
724 Возвращает rcp(((1 + VisV + VisL) * (4 * NoV * NoL)))
```

<a id="sym-918343"></a>

## Vis_Ashikhmin

Shaders/Private/BRDF.ush, строка 727 · function

```
float Vis_Ashikhmin(float NoV,float NoL)
```

AST · строки 727–730

```
729 Возвращает rcp(4 * (NoL + NoV - NoL * NoV))
```

<a id="sym-918344"></a>

## SimpleClearCoatTransmittance

Shaders/Private/BRDF.ush, строка 733 · function

```
float3 SimpleClearCoatTransmittance(float NoL,float NoV,float Metallic,float3 BaseColor)
```

AST · строки 733–768

```
735 Объявляет — float3 Transmittance = 1.0;
737 Объявляет — float ClearCoatCoverage = Metallic;
738 Если (ClearCoatCoverage > 0.0)
740   Объявляет — float LayerThickness = 1.0;
744   Объявляет — float ThinDistance = LayerThickness * (rcp(NoV) + rcp(NoL));
747   Объявляет — float3 TransmittanceColor = Diffuse_Lambert(BaseColor);
750   Объявляет — float3 ExtinctionCoefficient = -log(max(TransmittanceColor,0.0001)) / (2.0 * LayerThickness);
754   Объявляет — float3 OpticalDepth = ExtinctionCoefficient * max(ThinDistance - 2.0 * LayerThickness, 0.0);
757   Записывает в Transmittance значение exp(-OpticalDepth)
759   Записывает в Transmittance значение lerp(1.0, Transmittance, ClearCoatCoverage)
767 Возвращает Transmittance
```

<a id="sym-918345"></a>

## ConvertRoughnessGGXToBeckmann

Shaders/Private/BRDF.ush, строка 772 · function

```
float ConvertRoughnessGGXToBeckmann(float Roughness)
```

AST · строки 772–778

```
776 Объявляет — const float Ctr = pow(Roughness, 0.7f);
777 Возвращает saturate(0.8388 * Ctr+ 0.7 * Pow4(Ctr))
```

<a id="sym-918346"></a>

## ConvertRoughnessGGXToBeckmann

Shaders/Private/BRDF.ush, строка 779 · function

```
float2 ConvertRoughnessGGXToBeckmann(float2 Roughness)
```

AST · строки 779–782

```
781 Возвращает float2(ConvertRoughnessGGXToBeckmann(Roughness.x), ConvertRoughnessGGXToBeckmann(Roughness.y))
```

<a id="sym-918347"></a>

## GGXToBeckmann

Shaders/Private/BRDF.ush, строка 791 · function

```
FBeckmannDesc GGXToBeckmann(float2 GGXSafeRoughness)
```

AST · строки 791–801

```
793 Объявляет — const float InvSqrt2 = 0.707106f;
795 Объявляет — FBeckmannDesc Out;
796 Записывает в Out.Roughness значение ConvertRoughnessGGXToBeckmann(GGXSafeRoughness)
797 Записывает в Out.Alpha значение Square(Out.Roughness)
798 Записывает в Out.Sigma значение Out.Alpha * InvSqrt2
799 Записывает в Out.Rho значение 0.0f
800 Возвращает Out
```

<a id="sym-918348"></a>

## HanrahanKrueger_Weight

Shaders/Private/BRDF.ush, строка 809 · function

```
float3 HanrahanKrueger_Weight(float NoV,float NoL,float3 Tr)
```

AST · строки 809–834

```
811 Объявляет — float3 SigmaT = -log(max(Tr, 1e-5));
812 Если (NoV > 0)
814   Если (NoL > 0)
817     Возвращает (1 - exp(-SigmaT * (rcp(NoL) + rcp(NoV)))) * NoL / (NoV + NoL)
819   Иначе
819     Если (NoL < 0)
821       Если (abs(NoV + NoL) > 1e-5)
824         Возвращает (exp(-SigmaT / NoV) - exp(SigmaT / NoL)) * -NoL / (NoV + NoL)
826       Иначе
829         Возвращает SigmaT * exp(-SigmaT / NoV) / NoV
833 Возвращает 0
```

<a id="sym-918349"></a>

## Lerp

Shaders/Private/Barycentrics.ush, строка 14 · function

```
TDual<T> Lerp(T Value0,T Value1,T Value2,FBarycentrics Barycentrics)
```

AST · строки 14–26

```
16 Объявляет — TDual<T> Result;
17 Записывает в Result.Value значение Value0 * Barycentrics.Value.x + Value1 * Barycentrics.Value.y + Value2 * Barycentrics.Value.z
18 Записывает в Result.Value_dx значение Value0 * Barycentrics.Value_dx.x + Value1 * Barycentrics.Value_dx.y + Value2 * Barycentrics.Value_dx.z
19 Записывает в Result.Value_dy значение Value0 * Barycentrics.Value_dy.x + Value1 * Barycentrics.Value_dy.y + Value2 * Barycentrics.Value_dy.z
21 Ветка препроцессора — #if NANITE_TESSELLATION
22   Записывает в Result.Value значение INVARIANT( Result.Value )
25 Возвращает Result
```

<a id="sym-918350"></a>

## GetSegmentBarycentrics

Shaders/Private/Barycentrics.ush, строка 28 · function

```
float3 GetSegmentBarycentrics(float2 PixelClip,float4 PointClip0,float4 PointClip1)
```

AST · строки 28–44

```
30 Объявляет — const float2 RcpW = rcp(float2(PointClip0.w, PointClip1.w));
31 Объявляет — const float3 Pos0 = PointClip0.xyz * RcpW.x;
32 Объявляет — const float3 Pos1 = PointClip1.xyz * RcpW.y;
33 Объявляет — const float2 P10 = Pos1.xy - Pos0.xy;
34 Объявляет — const float InvNorm= rcp(dot(P10, P10));
35 Объявляет — const float2 PRel = PixelClip - Pos0.xy;
36 Объявляет — const float S = clamp(dot(P10, PRel) * InvNorm, 0.f, 1.f);
38 Объявляет — const float u = 1 - S;
39 Объявляет — const float v = S;
40 Объявляет — const float u_perspective = u * RcpW.x;
41 Объявляет — const float v_perspective = v * RcpW.y;
42 Объявляет — const float denom = rcp(u_perspective + v_perspective);
43 Возвращает float3(u_perspective * denom, v_perspective * denom, 0)
```

<a id="sym-918351"></a>

## CalculateSegmentBarycentrics

Shaders/Private/Barycentrics.ush, строка 47 · function

```
FBarycentrics CalculateSegmentBarycentrics(float2 PixelClip,float4 PointClip0,float4 PointClip1,float2 ViewInvSize)
```

AST · строки 47–58

```
49 Объявляет — const float3 V = GetSegmentBarycentrics(PixelClip, PointClip0, PointClip1);
50 Объявляет — const float3 V10 = GetSegmentBarycentrics(PixelClip + float2(2.0f * ViewInvSize.x, 0), PointClip0, PointClip1);
51 Объявляет — const float3 V01 = GetSegmentBarycentrics(PixelClip + float2(0,-2.0f * ViewInvSize.y), PointClip0, PointClip1);
53 Объявляет — FBarycentrics Out;
54 Записывает в Out.Value значение V
55 Записывает в Out.Value_dx значение V10 - V
56 Записывает в Out.Value_dy значение V01 - V
57 Возвращает Out
```

<a id="sym-918352"></a>

## CalculateTriangleBarycentrics

Shaders/Private/Barycentrics.ush, строка 61 · function

```
FBarycentrics CalculateTriangleBarycentrics(float2 PixelClip,float4 PointClip0,float4 PointClip1,float4 PointClip2,float2 ViewInvSize)
```

AST · строки 61–102

```
63 Объявляет — FBarycentrics Barycentrics;
65 Объявляет — const float3 RcpW = rcp(float3(PointClip0.w, PointClip1.w, PointClip2.w));
66 Объявляет — const float3 Pos0 = PointClip0.xyz * RcpW.x;
67 Объявляет — const float3 Pos1 = PointClip1.xyz * RcpW.y;
68 Объявляет — const float3 Pos2 = PointClip2.xyz * RcpW.z;
70 Объявляет — const float3 Pos120X = float3(Pos1.x, Pos2.x, Pos0.x);
71 Объявляет — const float3 Pos120Y = float3(Pos1.y, Pos2.y, Pos0.y);
72 Объявляет — const float3 Pos201X = float3(Pos2.x, Pos0.x, Pos1.x);
73 Объявляет — const float3 Pos201Y = float3(Pos2.y, Pos0.y, Pos1.y);
75 Объявляет — const float3 C_dx = Pos201Y - Pos120Y;
76 Объявляет — const float3 C_dy = Pos120X - Pos201X;
78 Объявляет — const float3 C = C_dx * (PixelClip.x - Pos120X) + C_dy * (PixelClip.y - Pos120Y);
79 Объявляет — const float3 G = C * RcpW;
81 Объявляет — const float H = dot(C, RcpW);
82 Объявляет — const float RcpH = rcp(H);
85 Записывает в Barycentrics.Value значение G * RcpH
92 Объявляет — const float3 G_dx = C_dx * RcpW;
93 Объявляет — const float3 G_dy = C_dy * RcpW;
95 Объявляет — const float H_dx = dot(C_dx, RcpW);
96 Объявляет — const float H_dy = dot(C_dy, RcpW);
98 Записывает в Barycentrics.Value_dx значение (G_dx * H - G * H_dx) * (RcpH * RcpH) * ( 2.0f * ViewInvSize.x)
99 Записывает в Barycentrics.Value_dy значение (G_dy * H - G * H_dy) * (RcpH * RcpH) * (-2.0f * ViewInvSize.y)
101 Возвращает Barycentrics
```

<a id="sym-918353"></a>

## RayTriangleIntersectBarycentrics

Shaders/Private/Barycentrics.ush, строка 104 · function

```
float3 RayTriangleIntersectBarycentrics(float3 o,float3 rd,float3 v0,float3 v1,float3 v2)
```

AST · строки 104–119

```
107 Объявляет — float3 Edge01 = v1 - v0;
108 Объявляет — float3 Edge02 = v2 - v0;
109 Объявляет — float3 Origin0 = o - v0;
111 Объявляет — float3 Dirx02 = cross( rd, Edge02 );
112 Объявляет — float InvDet = 1.0 / dot( Edge01, Dirx02 );
114 Объявляет — float3 UVW;
115 Записывает в UVW.y значение InvDet * dot( Origin0, Dirx02 )
116 Записывает в UVW.z значение InvDet * dot( rd, cross( Origin0, Edge01) )
117 Записывает в UVW.x значение 1.0 - UVW.y - UVW.z
118 Возвращает UVW
```

<a id="sym-918354"></a>

## ClosestPointBarycentrics

Shaders/Private/Barycentrics.ush, строка 121 · function

```
float3 ClosestPointBarycentrics(float3 p,float3 v0,float3 v1,float3 v2)
```

AST · строки 121–127

```
124 Объявляет — float3 TriNormal = cross( v2 - v0, v1 - v0 );
126 Возвращает RayTriangleIntersectBarycentrics(p, TriNormal, v0, v1, v2)
```

<a id="sym-918355"></a>

## CalculateTriangleBarycentrics

Shaders/Private/Barycentrics.ush, строка 129 · function

```
FBarycentrics CalculateTriangleBarycentrics(float3 CameraLocal,float3 PositionPixel,float3 PositionPixelX,float3 PositionPixelY,float3 Position0,float3 Position1,float3 Position2,float3 Normal0,float3 Normal1,float3 Normal2)
```

AST · строки 129–186

```
153 Объявляет — uint NumIterations = 2;
154 Цикл — for( uint j = 0; j < NumIterations; j++ )
156   Объявляет — float3 UVW = ClosestPointBarycentrics( PositionPixel, Position0, Position1, Position2 );
157   Записывает в UVW значение max( 0, UVW )
158   Обновляет UVW операцией /= с dot( UVW, 1 )
160   Объявляет — float3 ClosestPoint;
161   Записывает в ClosestPoint значение Position0 * UVW.x
162   Обновляет ClosestPoint операцией += с Position1 * UVW.y
163   Обновляет ClosestPoint операцией += с Position2 * UVW.z
165   Объявляет — float3 ClosestNormal;
166   Записывает в ClosestNormal значение Normal0 * UVW.x
167   Обновляет ClosestNormal операцией += с Normal1 * UVW.y
168   Обновляет ClosestNormal операцией += с Normal2 * UVW.z
170   Объявляет — float Displace = dot( PositionPixel - ClosestPoint, ClosestNormal ) / dot( ClosestNormal, ClosestNormal );
172   Обновляет Position0 операцией += с Normal0 * Displace
173   Обновляет Position1 операцией += с Normal1 * Displace
174   Обновляет Position2 операцией += с Normal2 * Displace
177 Объявляет — FBarycentrics Barycentrics;
178 Записывает в Barycentrics.Value значение ClosestPointBarycentrics( PositionPixel, Position0, Position1, Position2 )
182 Записывает в Barycentrics.Value_dx значение RayTriangleIntersectBarycentrics( CameraLocal, PositionPixelX - CameraLocal, Position0, Position1, Position2 ) - Barycentrics.Value
183 Записывает в Barycentrics.Value_dy значение RayTriangleIntersectBarycentrics( CameraLocal, PositionPixelY - CameraLocal, Position0, Position1, Position2 ) - Barycentrics.Value
185 Возвращает Barycentrics
```

<a id="sym-918356"></a>

## DotSpecularSG

Shaders/Private/BasePassCommon.ush, строка 141 · function

```
float DotSpecularSG(float Roughness,float3 N,float3 V,FSphericalGaussian LightSG)
```

AST · строки 141–229

```
143 Объявляет — float a = Pow2( max( 0.02, Roughness ) );
144 Объявляет — float a2 = a*a;
146 Объявляет — float3 L = LightSG.Axis;
147 Объявляет — float3 H = normalize(V + L);
149 Объявляет — float NoV = saturate( abs( dot(N, V) ) + 1e-5 );
151 Объявляет — FSphericalGaussian NDF;
152 Записывает в NDF.Axis значение N
153 Записывает в NDF.Sharpness значение 2 / a2
154 Записывает в NDF.Amplitude значение rcp( PI * a2 )
156 Ветка препроцессора — #if 0
160   Объявляет — float3 R = 2 * NoV * N - V;
166   Ветка препроцессора — #if 0
168     Объявляет — FSphericalGaussian SpecularSG;
169     Записывает в SpecularSG.Axis значение R
170     Записывает в SpecularSG.Sharpness значение 0.5 / ( a2 * max( NoV, 0.1 ) )
171     Записывает в SpecularSG.Amplitude значение rcp( PI * a2 )
172     Ветка препроцессора — #else
173       Объявляет — FAnisoSphericalGaussian SpecularSG;
174       Записывает в SpecularSG.AxisZ значение R
175       Записывает в SpecularSG.AxisX значение normalize( cross( N, SpecularSG.AxisZ ) )
176       Записывает в SpecularSG.AxisY значение normalize( cross( R, SpecularSG.AxisX ) )
180       Записывает в SpecularSG.SharpnessX значение 0.25 / ( a2 * Pow2( max( NoV, 0.001 ) ) )
181       Записывает в SpecularSG.SharpnessY значение 0.25 / a2
182       Записывает в SpecularSG.Amplitude значение rcp( PI * a2 )
184   Возвращает Dot( SpecularSG, LightSG )
186   Ветка препроцессора — #elif 0
189     Ветка препроцессора — #if 0
190       Объявляет — FSphericalGaussian WarpedLightSG;
191       Записывает в WarpedLightSG.Axis значение H
192       Записывает в WarpedLightSG.Sharpness значение LightSG.Sharpness * 1.5 * NoV
193       Записывает в WarpedLightSG.Amplitude значение LightSG.Amplitude
194       Ветка препроцессора — #else
195         Объявляет — FAnisoSphericalGaussian WarpedLightSG;
196         Записывает в WarpedLightSG.AxisZ значение H
197         Записывает в WarpedLightSG.AxisX значение normalize( cross( N, WarpedLightSG.AxisZ ) )
198         Записывает в WarpedLightSG.AxisY значение normalize( cross( H, WarpedLightSG.AxisX ) )
202         Записывает в WarpedLightSG.SharpnessX значение LightSG.Sharpness * 2 * Pow2( NoV )
203         Записывает в WarpedLightSG.SharpnessY значение LightSG.Sharpness * 2
204         Записывает в WarpedLightSG.Amplitude значение LightSG.Amplitude
207     Возвращает Dot( WarpedLightSG, NDF )
209     Ветка препроцессора — #else
212       Объявляет — float SharpnessX = LightSG.Sharpness * 2 * Pow2( NoV );
213       Объявляет — float SharpnessY = LightSG.Sharpness * 2;
215       Объявляет — float nu = NDF.Sharpness * 0.5;
217       Объявляет — FSphericalGaussian ConvolvedNDF;
218       Записывает в ConvolvedNDF.Axis значение NDF.Axis
219       Записывает в ConvolvedNDF.Sharpness значение 2 * (nu * SharpnessY) / (nu + SharpnessY)
220       Записывает в ConvolvedNDF.Amplitude значение NDF.Amplitude * LightSG.Amplitude
221       Обновляет ConvolvedNDF.Amplitude операцией *= с PI * rsqrt( (nu + SharpnessX) * (nu + SharpnessY) )
226       Возвращает Evaluate( ConvolvedNDF, H )
```

<a id="sym-918357"></a>

## ApplyBentNormal

Shaders/Private/BasePassCommon.ush, строка 231 · function

```
FShadingOcclusion ApplyBentNormal(in half3 CameraVector,in half3 WorldNormal,in float3 WorldBentNormal0,in half Roughness,in half MaterialAO)
```

AST · строки 231–268

```
238 Объявляет — FShadingOcclusion Out;
239 Записывает в Out.DiffOcclusion значение MaterialAO
240 Записывает в Out.SpecOcclusion значение MaterialAO
241 Записывает в Out.BentNormal значение WorldNormal
243 Ветка препроцессора — #if NUM_MATERIAL_OUTPUTS_GETBENTNORMAL > 0
244   Записывает в Out.BentNormal значение WorldBentNormal0
246   Объявляет — FSphericalGaussian HemisphereSG = Hemisphere_ToSphericalGaussian(WorldNormal);
247   Объявляет — FSphericalGaussian NormalSG = ClampedCosine_ToSphericalGaussian(WorldNormal);
248   Объявляет — FSphericalGaussian VisibleSG = BentNormalAO_ToSphericalGaussian(Out.BentNormal, Out.DiffOcclusion );
249   Объявляет — FSphericalGaussian DiffuseSG = Mul( NormalSG, VisibleSG );
251   Объявляет — float VisibleCosAngle = sqrt( 1 - Out.DiffOcclusion );
253   Ветка препроцессора — #if 1 // Mix full resolution normal with low res bent normal
254     Записывает в Out.BentNormal значение DiffuseSG.Axis
256     Записывает в Out.DiffOcclusion значение saturate( Integral( DiffuseSG ) * 0.42276995 )
259   Объявляет — half3 N = WorldNormal;
260   Объявляет — half3 V = CameraVector;
262   Записывает в Out.SpecOcclusion значение DotSpecularSG( Roughness, N, V, VisibleSG )
263   Обновляет Out.SpecOcclusion операцией /= с DotSpecularSG( Roughness, N, V, HemisphereSG )
265   Записывает в Out.SpecOcclusion значение saturate(Out.SpecOcclusion )
267 Возвращает Out
```

<a id="sym-918358"></a>

## MaterialExpressionMainDirectionalLightIlluminance

Shaders/Private/BasePassCommonFunctions.ush, строка 9 · function

```
float3 MaterialExpressionMainDirectionalLightIlluminance()
```

AST · строки 9–17

```
12 Ветка препроцессора — #if defined(ForwardLightStruct)
13   Возвращает ForwardLightStruct.HasDirectionalLight ? ForwardLightStruct.DirectionalLightColor : float3(0.0f, 0.0f, 0.0f)
14   Ветка препроцессора — #else
15     Возвращает float3(0.0f, 0.0f, 0.0f)
```

<a id="sym-918359"></a>

## MaterialExpressionMainDirectionalLightDirection

Shaders/Private/BasePassCommonFunctions.ush, строка 19 · function

```
float3 MaterialExpressionMainDirectionalLightDirection()
```

AST · строки 19–27

```
22 Ветка препроцессора — #if defined(ForwardLightStruct)
23   Возвращает ForwardLightStruct.HasDirectionalLight ? ForwardLightStruct.DirectionalLightDirection : float3(0.0f, 0.0f, 1.0f)
24   Ветка препроцессора — #else
25     Возвращает float3(0.0f, 0.0f, 1.0f)
```

<a id="sym-918360"></a>

## ManualDepthTestEqual

Shaders/Private/BasePassPixelShader.usf, строка 231 · function

```
bool ManualDepthTestEqual(float4 SvPosition,float PSDeviceZWithOffset)
```

AST · строки 231–243

```
233 Объявляет — const float TexDeviceZWithOffset = OpaqueBasePass.ResolvedSceneDepthTexture.Load(int3(SvPosition.xy, 0)).r;
235 Объявляет — uint PSDeviceZWithOffsetUINT = uint(PSDeviceZWithOffset * 16777215.0f + 0.5f);
236 Объявляет — uint TexDeviceZWithOffsetUINT = uint(TexDeviceZWithOffset * 16777215.0f + 0.5f);
238 Объявляет — const bool DepthTest_Equal = OpaqueBasePass.Is24BitUnormDepthStencil ? (PSDeviceZWithOffsetUINT == TexDeviceZWithOffsetUINT || PSDeviceZWithOffsetUINT == (TexDeviceZWithOffsetUINT - 1)) : // 24 bit unorm, need to test a bit more, likely due to 24unorm conversion to float when loading form the texture. (PSDeviceZWithOffset == TexDeviceZWithOffset);
242 Возвращает DepthTest_Equal
```

<a id="sym-918361"></a>

## GetTranslucencyVolumeLighting

Shaders/Private/BasePassPixelShader.usf, строка 250 · function

```
void GetTranslucencyVolumeLighting(FMaterialPixelParameters MaterialParameters,FPixelMaterialInputs PixelMaterialInputs,FBasePassInterpolantsVSToPS BasePassInterpolants,FGBufferData GBuffer,float IndirectIrradiance,out float3 DiffuseLighting,out float3 SpecularLighting)
```

AST с фрагментами · строки 250–397

```
259 Объявляет — float4 VolumeLighting;
260 Записывает в DiffuseLighting значение 0
261 Записывает в SpecularLighting значение 0
263 Объявляет — float3 LightingPositionOffset = MaterialParameters.LightingPositionOffset;
265 Если (TranslucencyLightingRandomPositionOffsetRadius > 0.0f)
269   Объявляет — const float3 Random = float3(BlueNoiseVec2(MaterialParameters.SvPosition.xy, ResolvedView.StateFrameIndex), BlueNoiseScalar(MaterialParameters.SvPosition.xy, ResolvedView.StateFrameIndex));
270   Записывает в LightingPositionOffset значение (Random - 0.5f) * TranslucencyLightingRandomPositionOffsetRadius
273 Объявляет — float3 InnerVolumeUVs;
274 Объявляет — float3 OuterVolumeUVs;
275 Объявляет — float FinalLerpFactor;
276 Вызывает ComputeVolumeUVs(MaterialParameters.WorldPosition_CamRelative, LightingPositionOffset, InnerVolumeUVs, OuterVolumeUVs, FinalLerpFactor)
278 Ветка препроцессора — #if TRANSLUCENCY_LIGHTING_VOLUMETRIC_PERVERTEX_DIRECTIONAL
280   Вызывает GetVolumeLightingDirectional(float4(BasePassInterpolants.AmbientLightingVector, 1), BasePassInterpolants.DirectionalLightingVector, MaterialParameters.WorldNormal, GBuffer.DiffuseColor, GetMaterialTranslucencyDirectionalLightingIntensity(), DiffuseLighting, VolumeLighting)
282   Ветка препроцессора — #elif TRANSLUCENCY_LIGHTING_VOLUMETRIC_PERVERTEX_NONDIRECTIONAL
284     Вызывает GetVolumeLightingNonDirectional(float4(BasePassInterpolants.AmbientLightingVector, 1), GBuffer.DiffuseColor, DiffuseLighting, VolumeLighting)
286     Ветка препроцессора — #elif TRANSLUCENCY_LIGHTING_VOLUMETRIC_DIRECTIONAL || TRANSLUCENCY_LIGHTING_SURFACE_LIGHTINGVOLUME
288       Объявляет — float4 AmbientLightingVector = GetAmbientLightingVectorFromTranslucentLightingVolume(InnerVolumeUVs, OuterVolumeUVs, FinalLerpFactor);
289       Объявляет — float3 DirectionalLightingVector = GetDirectionalLightingVectorFromTranslucentLightingVolume(InnerVolumeUVs, OuterVolumeUVs, FinalLerpFactor);
290       Вызывает GetVolumeLightingDirectional(AmbientLightingVector, DirectionalLightingVector, MaterialParameters.WorldNormal, GBuffer.DiffuseColor, GetMaterialTranslucencyDirectionalLightingIntensity(), DiffuseLighting, VolumeLighting)
292       Ветка препроцессора — #elif TRANSLUCENCY_LIGHTING_VOLUMETRIC_NONDIRECTIONAL
294         Объявляет — float4 AmbientLightingVector = GetAmbientLightingVectorFromTranslucentLightingVolume(InnerVolumeUVs, OuterVolumeUVs, FinalLerpFactor);
295         Вызывает GetVolumeLightingNonDirectional(AmbientLightingVector, GBuffer.DiffuseColor, DiffuseLighting, VolumeLighting)
297         Ветка препроцессора — #elif TRANSLUCENCY_LIGHTING_SURFACE_FORWARDSHADING
299           Объявляет — float4 AmbientLightingVector = GetAmbientLightingVectorFromTranslucentLightingVolume(InnerVolumeUVs, OuterVolumeUVs, FinalLerpFactor);
300           Объявляет — float3 DirectionalLightingVector = GetDirectionalLightingVectorFromTranslucentLightingVolume(InnerVolumeUVs, OuterVolumeUVs, FinalLerpFactor);
301           Объявляет — FTwoBandSHVectorRGB TranslucentLighting = ReconstructSHCoefficients(AmbientLightingVector, DirectionalLightingVector);
303           Вызывает GetVolumeLightingDirectional(TranslucentLighting, AmbientLightingVector.a, MaterialParameters.WorldNormal, GBuffer.DiffuseColor, GetMaterialTranslucencyDirectionalLightingIntensity(), DiffuseLighting, VolumeLighting)
305           Объявляет — float3 ApproxSpecularDirection = GetSpecularDirectionFromTranslucentLightingVolume(InnerVolumeUVs, OuterVolumeUVs, FinalLerpFactor);
308           Объявляет — FTwoBandSHVector TransferSH = CalcDiffuseTransferSH(ApproxSpecularDirection, /*Exponent*/ 0.0f);
310           Объявляет — const float3 Color = max(0.0f, DotSH(TranslucentLighting, TransferSH));
312           Объявляет — FDeferredLightData LightData = (FDeferredLightData)0;
313           Записывает в LightData.Color значение Color
314           Записывает в LightData.FalloffExponent значение 0
315           Записывает в LightData.Direction значение ApproxSpecularDirection
316           Записывает в LightData.DistanceFadeMAD значение 0
317           Записывает в LightData.bRadialLight значение false
318           Записывает в LightData.SpecularScale значение 1.0f
319           Записывает в LightData.DiffuseScale значение 0.0f
320           Записывает в LightData.ShadowedBits значение 1
321           Записывает в LightData.HairTransmittance значение InitHairTransmittanceData()
322           Записывает в LightData.SourceRadius значение 0
323           Записывает в LightData.SoftSourceRadius значение 0
324           Записывает в LightData.IESAtlasIndex значение -1
325           Записывает в LightData.LightFunctionAtlasLightIndex значение 0
326           Записывает в LightData.bAffectsTranslucentLighting значение true
327           Записывает в LightData.ShadowMapChannelMask значение 0
329           Объявляет — float SurfaceShadow = 1.0f;
330           Объявляет — FDeferredLightingSplit ApproximateLighting = GetDynamicLightingSplit(MaterialParameters.WorldPosition_CamRelative, -MaterialParameters.CameraVector, GBuffer, 1, LightData, /*LightAttenuation*/ 1.0f, /*Dither*/ 0.0f, uint2(0,0), SurfaceShadow);
332           Обновляет SpecularLighting операцией += с ApproximateLighting.SpecularLighting.rgb
336 Ветка препроцессора — #if (TRANSLUCENCY_LIGHTING_VOLUMETRIC_DIRECTIONAL || TRANSLUCENCY_LIGHTING_VOLUMETRIC_NONDIRECTIONAL || TRANSLUCENCY_LIGHTING_SURFACE_LIGHTINGVOLUME) && TRANSLUCENT_SELF_SHADOWING
339   Если (TranslucentSelfShadow.DirectionalLightColor.a > 0)
343     Объявляет — float4 HomogeneousShadowPosition = mul(float4(WSHackToFloat(GetWorldPosition(MaterialParameters)) + MaterialParameters.LightingPositionOffset * ResolvedView.TranslucencyLightingVolumeInvSize[0].w, 1), TranslucentSelfShadow.WorldToShadowMatrix);
344     Объявляет — float2 ShadowUVs = HomogeneousShadowPosition.xy / HomogeneousShadowPosition.w;
345     Объявляет — float ShadowZ = 1 - HomogeneousShadowPosition.z;
347     Объявляет — float3 ShadowDensity = CalculateTranslucencyShadowingDensity(ShadowUVs, ShadowZ) / GetMaterialTranslucentMultipleScatteringExtinction();
349     Объявляет — float3 SelfShadowing = saturate(exp(-ShadowDensity * GetMaterialTranslucentSelfShadowDensityScale()));
352     Объявляет — float3 SelfShadowing2 = lerp(float3(1, 1, 1), saturate(exp(-ShadowDensity * GetMaterialTranslucentSelfShadowSecondDensityScale())), GetMaterialTranslucentSelfShadowSecondOpacity());
353     Записывает в SelfShadowing значение SelfShadowing * SelfShadowing2
357     Объявляет — FLATTEN if (any(or(ShadowUVs < TranslucentSelfShadow.ShadowUVMinMax.xy, ShadowUVs > TranslucentSelfShadow.ShadowUVMinMax.zw)))
360     Записывает в SelfShadowing значение 1
363     Объявляет — float3 BackscatteredLighting = 0;
365     Ветка препроцессора — #if MATERIAL_SHADINGMODEL_SUBSURFACE
366       Если (GBuffer.ShadingModelID == SHADINGMODELID_SUBSURFACE)
368         Объявляет — float InScatterPower = GetMaterialTranslucentBackscatteringExponent();
370         Объявляет — float InScattering = pow(saturate(dot(TranslucentSelfShadow.DirectionalLightDirection.xyz, MaterialParameters.CameraVector)), InScatterPower);
372         Объявляет — float4 SSData = GetMaterialSubsurfaceData(PixelMaterialInputs);
373         Объявляет — float3 SubsurfaceColor = SSData.rgb;
375         Записывает в BackscatteredLighting значение SubsurfaceColor * InScattering * TranslucentSelfShadow.DirectionalLightColor.rgb // Energy normalization, tighter lobes should be brighter * (InScatterPower + 2.0f) / 8.0f // Mask by shadowing, exaggerated * SelfShadowing * SelfShadowing * VolumeLighting.a
390     Объявляет — float3 SelfShadowingCorrection = TranslucentSelfShadow.DirectionalLightColor.rgb * VolumeLighting.a * (1 - SelfShadowing);
393     Записывает в DiffuseLighting значение (BackscatteredLighting + GBuffer.DiffuseColor * max(VolumeLighting.rgb - SelfShadowingCorrection, 0))
```

<a id="sym-918362"></a>

## GetSkyLighting

Shaders/Private/BasePassPixelShader.usf, строка 402 · function

```
void GetSkyLighting(FMaterialPixelParameters MaterialParameters,VTPageTableResult LightmapVTPageTableResult,bool bEvaluateBackface,float3 WorldNormal,LightmapUVType LightmapUV,uint LightmapDataIndex,float3 SkyOcclusionUV3D,out float3 OutDiffuseLighting,out float3 OutSubsurfaceLighting)
```

AST с фрагментами · строки 402–539

```
404 Записывает в OutDiffuseLighting значение 0
405 Записывает в OutSubsurfaceLighting значение 0
407 Ветка препроцессора — #if (MATERIALBLENDING_TRANSLUCENT || MATERIALBLENDING_ADDITIVE || MATERIALBLENDING_MODULATE) && PROJECT_SUPPORTS_LUMEN && !FORWARD_SHADING
408   Если (IsLumenTranslucencyGIEnabled())
410     Объявляет — const float3 VolumeUV = ComputeTranslucencyGIVolumeUV(MaterialParameters.AbsoluteWorldPosition, ResolvedView.WorldToClip);
412     Объявляет — float3 DiffuseLighting = 0;
413     Объявляет — float3 SubsurfaceLighting = 0;
415     Объявляет — float InvFadeLength = LumenGIVolumeStruct.TranslucencyGIGridSize.z / 0.5;
416     Объявляет — float FadeAmount = saturate((1.0 - VolumeUV.z) * InvFadeLength);
418     Если (FadeAmount > 0.0)
421       Объявляет — FTwoBandSHVectorRGB TranslucencyGISH = GetTranslucencyGIVolumeLighting(MaterialParameters.AbsoluteWorldPosition, ResolvedView.WorldToClip, true);
423       Ветка препроцессора — #if TRANSLUCENCY_LIGHTING_VOLUMETRIC_NONDIRECTIONAL || TRANSLUCENCY_LIGHTING_VOLUMETRIC_PERVERTEX_NONDIRECTIONAL
425         Объявляет — FOneBandSHVectorRGB TranslucencyGISH1;
426         Записывает в TranslucencyGISH1.R.V значение TranslucencyGISH.R.V.x
427         Записывает в TranslucencyGISH1.G.V значение TranslucencyGISH.G.V.x
428         Записывает в TranslucencyGISH1.B.V значение TranslucencyGISH.B.V.x
430         Объявляет — FOneBandSHVector DiffuseTransferSH = CalcDiffuseTransferSH1(1);
431         Записывает в DiffuseLighting значение max(float3(0,0,0), DotSH1(TranslucencyGISH1, DiffuseTransferSH)) / PI
433         Ветка препроцессора — #else
435           Объявляет — FTwoBandSHVector DiffuseTransferSH = CalcDiffuseTransferSH(WorldNormal, 1);
436           Записывает в DiffuseLighting значение max(half3(0,0,0), DotSH(TranslucencyGISH, DiffuseTransferSH)) / PI
438           Ветка препроцессора — #if SHADINGMODEL_REQUIRES_BACKFACE_LIGHTING
439             Если (bEvaluateBackface)
441               Объявляет — FTwoBandSHVector SubsurfaceTransferSH = CalcDiffuseTransferSH(-WorldNormal, 1);
442               Записывает в SubsurfaceLighting значение max(half3(0,0,0), DotSH(TranslucencyGISH, SubsurfaceTransferSH)) / PI
448     Если (FadeAmount < 1.0)
450       Записывает в DiffuseLighting значение lerp(GetEffectiveSkySHDiffuse(WorldNormal) * ResolvedView.SkyLightColor.rgb, DiffuseLighting, FadeAmount)
451       Ветка препроцессора — #if SHADINGMODEL_REQUIRES_BACKFACE_LIGHTING
452         Если (bEvaluateBackface)
454           Записывает в SubsurfaceLighting значение lerp(GetEffectiveSkySHDiffuse(-WorldNormal) * ResolvedView.SkyLightColor.rgb, SubsurfaceLighting, FadeAmount)
459     Обновляет OutDiffuseLighting операцией += с DiffuseLighting
460     Обновляет OutSubsurfaceLighting операцией += с SubsurfaceLighting
462   Фрагмент с неоднозначным синтаксисом — else
464 Если (UseBasePassSkylight > 0)
466   Ветка препроцессора — #if ENABLE_SKY_LIGHT
468     Объявляет — float SkyVisibility = 1;
469     Объявляет — float GeometryTerm = 1;
470     Объявляет — float3 SkyLightingNormal = WorldNormal;
472     Ветка препроцессора — #if HQ_TEXTURE_LIGHTMAP || CACHED_POINT_INDIRECT_LIGHTING || CACHED_VOLUME_INDIRECT_LIGHTING || PRECOMPUTED_IRRADIANCE_VOLUME_LIGHTING
473       Вложенное определение — BRANCH
525     Объявляет — float3 DiffuseLookup = GetEffectiveSkySHDiffuse(SkyLightingNormal) * ResolvedView.SkyLightColor.rgb;
528     Обновляет OutDiffuseLighting операцией += с DiffuseLookup * (SkyVisibility * GeometryTerm)
530     Ветка препроцессора — #if SHADINGMODEL_REQUIRES_BACKFACE_LIGHTING
531       Если (bEvaluateBackface)
533         Объявляет — float3 BackfaceDiffuseLookup = GetEffectiveSkySHDiffuse(-WorldNormal) * ResolvedView.SkyLightColor.rgb;
534         Обновляет OutSubsurfaceLighting операцией += с BackfaceDiffuseLookup * SkyVisibility
```

<a id="sym-918363"></a>

## GetPrecomputedIndirectLightingAndSkyLight

Shaders/Private/BasePassPixelShader.usf, строка 554 · function

```
void GetPrecomputedIndirectLightingAndSkyLight(FMaterialPixelParameters MaterialParameters,FVertexFactoryInterpolantsVSToPS Interpolants,FBasePassInterpolantsVSToPS BasePassInterpolants,VTPageTableResult LightmapVTPageTableResult,bool bEvaluateBackface,float3 DiffuseDir,float3 VolumetricLightmapBrickTextureUVs,out float3 OutDiffuseLighting,out float3 OutSubsurfaceLighting,out float OutIndirectIrradiance)
```

AST · строки 554–751

```
566 Записывает в OutIndirectIrradiance значение 0
567 Записывает в OutDiffuseLighting значение 0
568 Записывает в OutSubsurfaceLighting значение 0
569 Объявляет — LightmapUVType SkyOcclusionUV = (LightmapUVType)0;
570 Объявляет — uint SkyOcclusionDataIndex = 0u;
572 Ветка препроцессора — #if PRECOMPUTED_IRRADIANCE_VOLUME_LIGHTING
574   Ветка препроцессора — #if TRANSLUCENCY_LIGHTING_VOLUMETRIC_NONDIRECTIONAL || TRANSLUCENCY_LIGHTING_VOLUMETRIC_PERVERTEX_NONDIRECTIONAL
576     Ветка препроцессора — #if TRANSLUCENCY_LIGHTING_VOLUMETRIC_PERVERTEX_NONDIRECTIONAL
577       Объявляет — FOneBandSHVectorRGB IrradianceSH;
578       Записывает в IrradianceSH.R.V значение BasePassInterpolants.VertexIndirectAmbient.x
579       Записывает в IrradianceSH.G.V значение BasePassInterpolants.VertexIndirectAmbient.y
580       Записывает в IrradianceSH.B.V значение BasePassInterpolants.VertexIndirectAmbient.z
581       Ветка препроцессора — #else
582         Объявляет — FOneBandSHVectorRGB IrradianceSH = GetVolumetricLightmapSH1(VolumetricLightmapBrickTextureUVs);
585     Объявляет — FOneBandSHVector DiffuseTransferSH = CalcDiffuseTransferSH1(1);
586     Записывает в OutDiffuseLighting значение max(float3(0,0,0), DotSH1(IrradianceSH, DiffuseTransferSH)) / PI
588     Ветка препроцессора — #else
590       Ветка препроцессора — #if TRANSLUCENCY_LIGHTING_VOLUMETRIC_PERVERTEX_DIRECTIONAL
591         Объявляет — FThreeBandSHVectorRGB IrradianceSH = (FThreeBandSHVectorRGB)0;
592         Записывает в IrradianceSH.R.V0 значение BasePassInterpolants.VertexIndirectSH[0]
593         Записывает в IrradianceSH.G.V0 значение BasePassInterpolants.VertexIndirectSH[1]
594         Записывает в IrradianceSH.B.V0 значение BasePassInterpolants.VertexIndirectSH[2]
595         Ветка препроцессора — #elif TRANSLUCENCY_LIGHTING_VOLUMETRIC_DIRECTIONAL
597           Объявляет — FTwoBandSHVectorRGB IrradianceSH2 = GetVolumetricLightmapSH2(VolumetricLightmapBrickTextureUVs);
598           Объявляет — FThreeBandSHVectorRGB IrradianceSH = (FThreeBandSHVectorRGB)0;
599           Записывает в IrradianceSH.R.V0 значение IrradianceSH2.R.V
600           Записывает в IrradianceSH.G.V0 значение IrradianceSH2.G.V
601           Записывает в IrradianceSH.B.V0 значение IrradianceSH2.B.V
602           Ветка препроцессора — #else
603             Объявляет — FThreeBandSHVectorRGB IrradianceSH = GetVolumetricLightmapSH3(VolumetricLightmapBrickTextureUVs);
607       Объявляет — FThreeBandSHVector DiffuseTransferSH = CalcDiffuseTransferSH3(DiffuseDir, 1);
608       Записывает в OutDiffuseLighting значение max(float3(0,0,0), DotSH3(IrradianceSH, DiffuseTransferSH)) / PI
610       Ветка препроцессора — #if SHADINGMODEL_REQUIRES_BACKFACE_LIGHTING
611         Если (bEvaluateBackface)
613           Объявляет — FThreeBandSHVector SubsurfaceTransferSH = CalcDiffuseTransferSH3(-DiffuseDir, 1);
614           Обновляет OutSubsurfaceLighting операцией += с max(float3(0,0,0), DotSH3(IrradianceSH, SubsurfaceTransferSH)) / PI
623   Ветка препроцессора — #elif CACHED_VOLUME_INDIRECT_LIGHTING
624     Если (View.IndirectLightingCacheShowFlag > 0.0f)
627       Объявляет — float3 VolumeUVs = WSHackToFloat(GetWorldPosition(MaterialParameters)) * IndirectLightingCache.IndirectLightingCachePrimitiveScale + IndirectLightingCache.IndirectLightingCachePrimitiveAdd;
630       Записывает в VolumeUVs значение clamp(VolumeUVs, IndirectLightingCache.IndirectLightingCacheMinUV, IndirectLightingCache.IndirectLightingCacheMaxUV)
631       Объявляет — float4 Vector0 = Texture3DSample(IndirectLightingCache.IndirectLightingCacheTexture0, IndirectLightingCache.IndirectLightingCacheTextureSampler0, VolumeUVs);
634       Операция — #define AMBIENTONLY 0
635       Ветка препроцессора — #if AMBIENTONLY
637         Записывает в OutDiffuseLighting значение Vector0.rgb / SHAmbientFunction() / PI
639         Ветка препроцессора — #else
641           Объявляет — float4 Vector1 = Texture3DSample(IndirectLightingCache.IndirectLightingCacheTexture1, ILCSharedSampler1, VolumeUVs);
642           Объявляет — float4 Vector2 = Texture3DSample(IndirectLightingCache.IndirectLightingCacheTexture2, ILCSharedSampler2, VolumeUVs);
645           Объявляет — FTwoBandSHVectorRGB CachedSH;
646           Записывает в CachedSH.R.V значение float4(Vector0.x, Vector1.x, Vector2.x, Vector0.w)
647           Записывает в CachedSH.G.V значение float4(Vector0.y, Vector1.y, Vector2.y, Vector1.w)
648           Записывает в CachedSH.B.V значение float4(Vector0.z, Vector1.z, Vector2.z, Vector2.w)
651           Объявляет — FTwoBandSHVector DiffuseTransferSH = CalcDiffuseTransferSH(DiffuseDir, 1);
652           Записывает в OutDiffuseLighting значение max(half3(0,0,0), DotSH(CachedSH, DiffuseTransferSH)) / PI
654           Ветка препроцессора — #if SHADINGMODEL_REQUIRES_BACKFACE_LIGHTING
655             Если (bEvaluateBackface)
657               Объявляет — FTwoBandSHVector SubsurfaceTransferSH = CalcDiffuseTransferSH(-DiffuseDir, 1);
658               Обновляет OutSubsurfaceLighting операцией += с max(half3(0,0,0), DotSH(CachedSH, SubsurfaceTransferSH)) / PI
666     Ветка препроцессора — #elif CACHED_POINT_INDIRECT_LIGHTING
667       Если (View.IndirectLightingCacheShowFlag > 0.0f)
669         Ветка препроцессора — #if TRANSLUCENCY_LIGHTING_VOLUMETRIC_NONDIRECTIONAL
671           Объявляет — FOneBandSHVectorRGB PointIndirectLighting;
672           Записывает в PointIndirectLighting.R.V значение IndirectLightingCache.IndirectLightingSHCoefficients0[0].x
673           Записывает в PointIndirectLighting.G.V значение IndirectLightingCache.IndirectLightingSHCoefficients0[1].x
674           Записывает в PointIndirectLighting.B.V значение IndirectLightingCache.IndirectLightingSHCoefficients0[2].x
676           Объявляет — FOneBandSHVector DiffuseTransferSH = CalcDiffuseTransferSH1(1);
677           Записывает в OutDiffuseLighting значение DotSH1(PointIndirectLighting, DiffuseTransferSH)
679           Ветка препроцессора — #if SHADINGMODEL_REQUIRES_BACKFACE_LIGHTING
680             Если (bEvaluateBackface)
682               Объявляет — FOneBandSHVector SubsurfaceTransferSH = CalcDiffuseTransferSH1(1);
683               Обновляет OutSubsurfaceLighting операцией += с DotSH1(PointIndirectLighting, SubsurfaceTransferSH)
687           Ветка препроцессора — #else
689             Объявляет — FThreeBandSHVectorRGB PointIndirectLighting;
690             Записывает в PointIndirectLighting.R.V0 значение IndirectLightingCache.IndirectLightingSHCoefficients0[0]
691             Записывает в PointIndirectLighting.R.V1 значение IndirectLightingCache.IndirectLightingSHCoefficients1[0]
692             Записывает в PointIndirectLighting.R.V2 значение IndirectLightingCache.IndirectLightingSHCoefficients2[0]
694             Записывает в PointIndirectLighting.G.V0 значение IndirectLightingCache.IndirectLightingSHCoefficients0[1]
695             Записывает в PointIndirectLighting.G.V1 значение IndirectLightingCache.IndirectLightingSHCoefficients1[1]
696             Записывает в PointIndirectLighting.G.V2 значение IndirectLightingCache.IndirectLightingSHCoefficients2[1]
698             Записывает в PointIndirectLighting.B.V0 значение IndirectLightingCache.IndirectLightingSHCoefficients0[2]
699             Записывает в PointIndirectLighting.B.V1 значение IndirectLightingCache.IndirectLightingSHCoefficients1[2]
700             Записывает в PointIndirectLighting.B.V2 значение IndirectLightingCache.IndirectLightingSHCoefficients2[2]
702             Объявляет — FThreeBandSHVector DiffuseTransferSH = CalcDiffuseTransferSH3(DiffuseDir, 1);
704             Записывает в OutDiffuseLighting значение max(half3(0,0,0), DotSH3(PointIndirectLighting, DiffuseTransferSH))
706             Ветка препроцессора — #if SHADINGMODEL_REQUIRES_BACKFACE_LIGHTING
707               Если (bEvaluateBackface)
709                 Объявляет — FThreeBandSHVector SubsurfaceTransferSH = CalcDiffuseTransferSH3(-DiffuseDir, 1);
710                 Обновляет OutSubsurfaceLighting операцией += с max(half3(0, 0, 0), DotSH3(PointIndirectLighting, SubsurfaceTransferSH))
718       Ветка препроцессора — #elif HQ_TEXTURE_LIGHTMAP
719         Объявляет — LightmapUVType LightmapUV0, LightmapUV1;
720         Объявляет — uint LightmapDataIndex;
721         Вызывает GetLightMapCoordinates(Interpolants, LightmapUV0, LightmapUV1, LightmapDataIndex)
722         Записывает в SkyOcclusionUV значение LightmapUV0
723         Записывает в SkyOcclusionDataIndex значение LightmapDataIndex
724         Вызывает GetLightMapColorHQ(LightmapVTPageTableResult, LightmapUV0, LightmapUV1, LightmapDataIndex, DiffuseDir, MaterialParameters.SvPosition.xy, bEvaluateBackface, OutDiffuseLighting, OutSubsurfaceLighting)
727         Ветка препроцессора — #elif LQ_TEXTURE_LIGHTMAP
728           Объявляет — LightmapUVType LightmapUV0, LightmapUV1;
729           Объявляет — uint LightmapDataIndex;
730           Вызывает GetLightMapCoordinates(Interpolants, LightmapUV0, LightmapUV1, LightmapDataIndex)
731           Вызывает GetLightMapColorLQ(LightmapVTPageTableResult, LightmapUV0, LightmapUV1, LightmapDataIndex, DiffuseDir, bEvaluateBackface, OutDiffuseLighting, OutSubsurfaceLighting)
736 Обновляет OutDiffuseLighting операцией *= с View.PrecomputedIndirectLightingColorScale
737 Обновляет OutSubsurfaceLighting операцией *= с View.PrecomputedIndirectLightingColorScale
739 Объявляет — float3 SkyDiffuseLighting;
740 Объявляет — float3 SkySubsurfaceLighting;
741 Вызывает GetSkyLighting(MaterialParameters, LightmapVTPageTableResult, bEvaluateBackface, DiffuseDir, SkyOcclusionUV, SkyOcclusionDataIndex, VolumetricLightmapBrickTextureUVs, SkyDiffuseLighting, SkySubsurfaceLighting)
743 Обновляет OutSubsurfaceLighting операцией += с SkySubsurfaceLighting
746 Обновляет OutDiffuseLighting операцией += с SkyDiffuseLighting
748 Ветка препроцессора — #if HQ_TEXTURE_LIGHTMAP || LQ_TEXTURE_LIGHTMAP || CACHED_VOLUME_INDIRECT_LIGHTING || CACHED_POINT_INDIRECT_LIGHTING || PRECOMPUTED_IRRADIANCE_VOLUME_LIGHTING
749   Записывает в OutIndirectIrradiance значение Luminance(OutDiffuseLighting)
```

<a id="sym-918364"></a>

## CustomAlpha2Coverage

Shaders/Private/BasePassPixelShader.usf, строка 754 · function

```
uint CustomAlpha2Coverage(inout float4 InOutColor)
```

AST · строки 754–774

```
756 Объявляет — uint MaskedCoverage = 0xff;
758 Записывает в MaskedCoverage значение 0
760 Объявляет — uint EnabledSampleCount = 1;
765 Если (InOutColor.a > 0.01f)
765   Обновляет MaskedCoverage операцией |= с 0x1
766 Если (InOutColor.a > 0.25f)
766   Обновляет MaskedCoverage операцией |= с 0x2
766   Операция — ++EnabledSampleCount
767 Если (InOutColor.a > 0.50f)
767   Обновляет MaskedCoverage операцией |= с 0x4
767   Операция — ++EnabledSampleCount
768 Если (InOutColor.a > 0.75f)
768   Обновляет MaskedCoverage операцией |= с 0x8
768   Операция — ++EnabledSampleCount
771 Обновляет InOutColor операцией *= с (float)View.NumSceneColorMSAASamples / EnabledSampleCount
773 Возвращает MaskedCoverage
```

<a id="sym-918365"></a>

## ApplyPixelDepthOffsetForBasePass

Shaders/Private/BasePassPixelShader.usf, строка 777 · function

```
void ApplyPixelDepthOffsetForBasePass(inout FMaterialPixelParameters MaterialParameters,FPixelMaterialInputs PixelMaterialInputs,inout FBasePassInterpolantsVSToPS BasePassInterpolants,out float OutDepth)
```

AST · строки 777–791

```
779 Объявляет — float PixelDepthOffset = ApplyPixelDepthOffsetToMaterialParameters(MaterialParameters, PixelMaterialInputs, OutDepth);
781 Ветка препроцессора — #if WRITES_VELOCITY_TO_GBUFFER && !IS_NANITE_PASS
782   Если (IsOrthoProjection(ResolvedView))
784     Обновляет BasePassInterpolants.VelocityPrevScreenPosition.z операцией += с PixelDepthOffset
786   Иначе
788     Обновляет BasePassInterpolants.VelocityPrevScreenPosition.w операцией += с PixelDepthOffset
```

<a id="sym-918366"></a>

## GetDiffuseIndirectSampleOcclusion

Shaders/Private/BasePassPixelShader.usf, строка 795 · function

```
uint GetDiffuseIndirectSampleOcclusion(FSharedLocalBases SharedLocalBases,float3 V,float2 SvPosition,float MaterialAO)
```

AST с фрагментами · строки 795–830

```
797 Объявляет — uint DiffuseIndirectSampleOcclusion = 0;
798 Ветка препроцессора — #if SUBSTRATE_INLINE_SHADING && GBUFFER_HAS_DIFFUSE_SAMPLE_OCCLUSION && !MATERIAL_SHADINGMODEL_UNLIT
799   Если (MaterialAO < 1.0f)
801     Объявляет — uint OcclusionMask = 0x0;
804     Объявляет — UNROLL for (uint i = 0;
805     Операция — i < SharedLocalBases.Count
805     Фрагмент с неоднозначным синтаксисом — ++i)
807     Объявляет — const float3 WorldNormal = SharedLocalBases.Normals[i];
808     Объявляет — const float3 BentNormal = WorldNormal;
809     Объявляет — const FSphericalGaussian HemisphereSG = Hemisphere_ToSphericalGaussian(WorldNormal);
810     Объявляет — const FSphericalGaussian VisibleSG = BentNormalAO_ToSphericalGaussian(BentNormal, MaterialAO);
811     Объявляет — const float VisibilityThreshold = InterleavedGradientNoise(SvPosition, View.StateFrameIndexMod8);
813     Цикл — for (uint TracingRayIndex = 0; TracingRayIndex < INDIRECT_SAMPLE_COUNT; TracingRayIndex++)
815       Объявляет — const float4 E = ComputeIndirectLightingSampleE(SvPosition, TracingRayIndex, INDIRECT_SAMPLE_COUNT);
816       Объявляет — const FBxDFSample BxDFSample = SampleDiffuseBxDF(WorldNormal, E);
819       Объявляет — float LVisibility = saturate(Evaluate(VisibleSG, BxDFSample.L) / Evaluate(HemisphereSG, BxDFSample.L));
820       Объявляет — bool bIsBentNormalOccluded = LVisibility < VisibilityThreshold;
822       Обновляет OcclusionMask операцией |= с bIsBentNormalOccluded ? (1u << TracingRayIndex) : 0u
826     Записывает в DiffuseIndirectSampleOcclusion значение OcclusionMask
829 Возвращает DiffuseIndirectSampleOcclusion
```

<a id="sym-918367"></a>

## ApplyAlphaHoldOutToSubstrateOpaque

Shaders/Private/BasePassPixelShader.usf, строка 833 · function

```
void ApplyAlphaHoldOutToSubstrateOpaque(inout FSubstratePixelHeader SubstratePixelHeader,inout FSubstrateData SubstrateData)
```

AST · строки 833–838

```
836 Записывает в SubstrateData значение GetInitialisedSubstrateData()
837 Записывает в SubstratePixelHeader значение InitialiseSubstratePixelHeader()
```

<a id="sym-918368"></a>

## GetDiffuseIndirectSampleOcclusion

Shaders/Private/BasePassPixelShader.usf, строка 842 · function

```
uint GetDiffuseIndirectSampleOcclusion(FGBufferData GBuffer,float3 V,float3 WorldNormal,float3 WorldBentNormal,float2 SvPosition,float MaterialAO)
```

AST · строки 842–873

```
844 Объявляет — uint DiffuseIndirectSampleOcclusion = 0;
845 Ветка препроцессора — #if GBUFFER_HAS_DIFFUSE_SAMPLE_OCCLUSION && !MATERIAL_SHADINGMODEL_UNLIT
846   Если (MaterialAO < 1.0f)
848     Объявляет — FSphericalGaussian HemisphereSG = Hemisphere_ToSphericalGaussian(WorldNormal);
849     Объявляет — FSphericalGaussian VisibleSG = BentNormalAO_ToSphericalGaussian(WorldBentNormal, MaterialAO);
850     Объявляет — float VisibilityThreshold = InterleavedGradientNoise(SvPosition, View.StateFrameIndexMod8);
852     Объявляет — uint OcclusionMask = 0x0;
854     Цикл — for (uint TracingRayIndex = 0; TracingRayIndex < INDIRECT_SAMPLE_COUNT; TracingRayIndex++)
856       Объявляет — const uint TermMask = SHADING_TERM_DIFFUSE | SHADING_TERM_HAIR_R | SHADING_TERM_HAIR_TT | SHADING_TERM_HAIR_TRT;
858       Объявляет — float4 E = ComputeIndirectLightingSampleE(SvPosition, TracingRayIndex, INDIRECT_SAMPLE_COUNT);
860       Объявляет — FBxDFSample BxDFSample = SampleBxDF(TermMask, GBuffer, V, E);
863       Объявляет — float LVisibility = saturate(Evaluate(VisibleSG, BxDFSample.L) / Evaluate(HemisphereSG, BxDFSample.L));
864       Объявляет — bool bIsBentNormalOccluded = LVisibility < VisibilityThreshold;
866       Обновляет OcclusionMask операцией |= с bIsBentNormalOccluded ? (1u << TracingRayIndex) : 0u
869     Записывает в DiffuseIndirectSampleOcclusion значение OcclusionMask
872 Возвращает DiffuseIndirectSampleOcclusion
```

<a id="sym-918369"></a>

## GetSelectiveOutputMask

Shaders/Private/BasePassPixelShader.usf, строка 882 · function

```
uint GetSelectiveOutputMask()
```

AST · строки 882–898

```
884 Объявляет — uint Mask = 0;
885 Ветка препроцессора — #if MATERIAL_USES_ANISOTROPY && !IS_NANITE_PASS
886   Обновляет Mask операцией |= с HAS_ANISOTROPY_MASK
888 Ветка препроцессора — #if !GBUFFER_HAS_PRECSHADOWFACTOR
889   Обновляет Mask операцией |= с SKIP_PRECSHADOW_MASK
891 Ветка препроцессора — #if (GBUFFER_HAS_PRECSHADOWFACTOR && WRITES_PRECSHADOWFACTOR_ZERO)
892   Обновляет Mask операцией |= с ZERO_PRECSHADOW_MASK
894 Ветка препроцессора — #if !WRITES_VELOCITY_TO_GBUFFER
895   Обновляет Mask операцией |= с SKIP_VELOCITY_MASK
897 Возвращает Mask
```

<a id="sym-918370"></a>

## RemoveAnisotropyFromSelectiveOutputMask

Shaders/Private/BasePassPixelShader.usf, строка 900 · function

```
void RemoveAnisotropyFromSelectiveOutputMask(inout uint InMask)
```

AST · строки 900–905

```
902 Ветка препроцессора — #if MATERIAL_USES_ANISOTROPY && !IS_NANITE_PASS
903   Обновляет InMask операцией &= с ~(HAS_ANISOTROPY_MASK >> SELECTIVE_OUTPUT_MASK_OFFSET)
```

<a id="sym-918371"></a>

## FPixelShaderInOut_MainPS

Shaders/Private/BasePassPixelShader.usf, строка 910 · function

```
void FPixelShaderInOut_MainPS(FVertexFactoryInterpolantsVSToPS Interpolants,FBasePassInterpolantsVSToPS BasePassInterpolants,in FPixelShaderIn In,inout FPixelShaderOut Out,const uint EyeIndex,uint QuadPixelWriteMask=1,uint2 QuadPixelPos=0,bool bQuadShadingEnabled=false)
```

AST с фрагментами · строки 910–2713

```
921 Объявляет — float4 OutVelocity = 0;
924 Объявляет — float4 OutGBufferD = 0;
927 Объявляет — float4 OutGBufferE = 0;
929 Объявляет — FMaterialPixelParameters MaterialParameters = GetMaterialPixelParameters(Interpolants, In.SvPosition);
930 Объявляет — FPixelMaterialInputs PixelMaterialInputs;
932 Объявляет — VTPageTableResult LightmapVTPageTableResult = (VTPageTableResult)0.0f;
933 Ветка препроцессора — #if LIGHTMAP_VT_ENABLED
935   Объявляет — LightmapUVType LightmapUV0, LightmapUV1;
936   Объявляет — uint LightmapDataIndex;
937   Вызывает GetLightMapCoordinates(Interpolants, LightmapUV0, LightmapUV1, LightmapDataIndex)
938   Записывает в LightmapVTPageTableResult значение LightmapGetVTSampleInfo(LightmapUV0, LightmapDataIndex, In.SvPosition.xy)
942 Ветка препроцессора — #if HQ_TEXTURE_LIGHTMAP && USES_AO_MATERIAL_MASK && !MATERIAL_SHADINGMODEL_UNLIT
944   Объявляет — LightmapUVType LightmapUV0, LightmapUV1;
945   Объявляет — uint LightmapDataIndex;
946   Вызывает GetLightMapCoordinates(Interpolants, LightmapUV0, LightmapUV1, LightmapDataIndex)
948   Записывает в MaterialParameters.AOMaterialMask значение GetAOMaterialMask(LightmapVTPageTableResult, ScaleLightmapUV(LightmapUV0, float2(1, 2)), LightmapDataIndex, In.SvPosition.xy)
952 Ветка препроцессора — #if USE_WORLD_POSITION_EXCLUDING_SHADER_OFFSETS && !IS_NANITE_PASS
954   Объявляет — float4 ScreenPosition = SvPositionToResolvedScreenPosition(In.SvPosition);
955   Объявляет — float3 TranslatedWorldPosition = SvPositionToResolvedTranslatedWorld(In.SvPosition);
956   Вызывает CalcMaterialParametersEx(MaterialParameters, PixelMaterialInputs, In.SvPosition, ScreenPosition, In.bIsFrontFace, TranslatedWorldPosition, BasePassInterpolants.PixelPositionExcludingWPO)
958   Ветка препроцессора — #elif IS_NANITE_PASS
960     Объявляет — float3 TranslatedWorldPosition = MaterialParameters.WorldPosition_CamRelative;
961     Объявляет — float3 TranslatedWorldPosition_NoOffsets = MaterialParameters.WorldPosition_NoOffsets_CamRelative;
962     Вызывает CalcMaterialParametersEx(MaterialParameters, PixelMaterialInputs, In.SvPosition, MaterialParameters.ScreenPosition, In.bIsFrontFace, TranslatedWorldPosition, TranslatedWorldPosition_NoOffsets)
964     Ветка препроцессора — #else
966       Вызывает CalcMaterialParameters(MaterialParameters, PixelMaterialInputs, In.SvPosition, In.bIsFrontFace)
970 Ветка препроцессора — #if LIGHTMAP_VT_ENABLED
973   Вызывает StoreVirtualTextureFeedback(MaterialParameters.VirtualTextureFeedback, LightmapVTPageTableResult.PackedRequest, LightmapVTPageTableResult.PendingMips)
976 Ветка препроцессора — #if USE_EDITOR_COMPOSITING && (FEATURE_LEVEL >= FEATURE_LEVEL_SM4 || MOBILE_EMULATION)
977   Объявляет — const bool bEditorWeightedZBuffering = true;
978   Ветка препроцессора — #else
979     Объявляет — const bool bEditorWeightedZBuffering = false;
982 Ветка препроцессора — #if OUTPUT_PIXEL_DEPTH_OFFSET
983   Вызывает ApplyPixelDepthOffsetForBasePass(MaterialParameters, PixelMaterialInputs, BasePassInterpolants, Out.Depth)
985   Ветка препроцессора — #if APPLE_DEPTH_BIAS_HACK
986     Обновляет Out.Depth операцией -= с APPLE_DEPTH_BIAS_VALUE
991 Ветка препроцессора — #if !EARLY_Z_PASS_ONLY_MATERIAL_MASKING
992   Если (!bEditorWeightedZBuffering)
994     Ветка препроцессора — #if MATERIALBLENDING_MASKED_USING_COVERAGE
995       Записывает в Out.Coverage значение DiscardMaterialWithPixelCoverage(MaterialParameters, PixelMaterialInputs)
996       Ветка препроцессора — #else
997         Вызывает GetMaterialCoverageAndClipping(MaterialParameters, PixelMaterialInputs)
1002 Объявляет — const float Dither = InterleavedGradientNoise(MaterialParameters.SvPosition.xy, View.StateFrameIndexMod8);
1004 Ветка препроцессора — #if SUPPORT_MATERIAL_PRIMITIVE_ALPHA_HOLDOUT
1005   Ветка препроцессора — #if (MATERIALBLENDING_ALPHAHOLDOUT || SUBSTRATE_BLENDING_ALPHAHOLDOUT)
1006     Объявляет — const bool bIsHoldout = true;
1007     Ветка препроцессора — #else
1008       Объявляет — const bool bIsHoldout = (GetPrimitiveData(MaterialParameters).Flags & PRIMITIVE_SCENE_DATA_FLAG_HOLDOUT) && ResolvedView.bPrimitiveAlphaHoldoutEnabled;
1012 Ветка препроцессора — #if !SUBSTRATE_ENABLED
1014   Объявляет — half3 BaseColor = GetMaterialBaseColor(PixelMaterialInputs);
1015   Объявляет — half Metallic = GetMaterialMetallic(PixelMaterialInputs);
1016   Объявляет — half Specular = GetMaterialSpecular(PixelMaterialInputs);
1018   Объявляет — float Roughness = GetMaterialRoughness(PixelMaterialInputs);
1019   Объявляет — float Anisotropy = GetMaterialAnisotropy(PixelMaterialInputs);
1020   Объявляет — uint ShadingModel = GetMaterialShadingModel(PixelMaterialInputs);
1021   Объявляет — half Opacity = GetMaterialOpacity(PixelMaterialInputs);
1022   Ветка препроцессора — #else
1023     Объявляет — half3 BaseColor = 0;
1024     Объявляет — half Metallic = 0;
1025     Объявляет — half Specular = 0;
1027     Объявляет — float Roughness = 0;
1028     Объявляет — float Anisotropy = 0;
1029     Объявляет — uint ShadingModel = 0;
1030     Объявляет — half Opacity = 0;
1033 Объявляет — float MaterialAO = GetMaterialAmbientOcclusion(PixelMaterialInputs);
1036 Объявляет — float3 SubsurfaceColor = 0;
1038 Объявляет — float SubsurfaceProfile = 0;
1039 Ветка препроцессора — #if !SUBSTRATE_ENABLED
1040   Ветка препроцессора — #if MATERIAL_SHADINGMODEL_SUBSURFACE || MATERIAL_SHADINGMODEL_PREINTEGRATED_SKIN || MATERIAL_SHADINGMODEL_SUBSURFACE_PROFILE || MATERIAL_SHADINGMODEL_TWOSIDED_FOLIAGE || MATERIAL_SHADINGMODEL_CLOTH || MATERIAL_SHADINGMODEL_EYE
1041     Если (ShadingModel == SHADINGMODELID_SUBSURFACE || ShadingModel == SHADINGMODELID_PREINTEGRATED_SKIN || ShadingModel == SHADINGMODELID_SUBSURFACE_PROFILE || ShadingModel == SHADINGMODELID_TWOSIDED_FOLIAGE || ShadingModel == SHADINGMODELID_CLOTH || ShadingModel == SHADINGMODELID_EYE)
1043       Объявляет — float4 SubsurfaceData = GetMaterialSubsurfaceData(PixelMaterialInputs);
1045       Если (false)
1048       Ветка препроцессора — #if MATERIAL_SHADINGMODEL_SUBSURFACE || MATERIAL_SHADINGMODEL_PREINTEGRATED_SKIN || MATERIAL_SHADINGMODEL_TWOSIDED_FOLIAGE
1049         Объявляет — else if (ShadingModel == SHADINGMODELID_SUBSURFACE || ShadingModel == SHADINGMODELID_PREINTEGRATED_SKIN || ShadingModel == SHADINGMODELID_TWOSIDED_FOLIAGE)
1051         Записывает в SubsurfaceColor значение SubsurfaceData.rgb * View.DiffuseOverrideParameter.w + View.DiffuseOverrideParameter.xyz
1054       Ветка препроцессора — #if MATERIAL_SHADINGMODEL_CLOTH
1055         Объявляет — else if (ShadingModel == SHADINGMODELID_CLOTH)
1057         Записывает в SubsurfaceColor значение SubsurfaceData.rgb
1061       Записывает в SubsurfaceProfile значение SubsurfaceData.a
1066 Ветка препроцессора — #if SUBSTRATE_ENABLED
1068   Объявляет — FSubstrateData SubstrateData = PixelMaterialInputs.GetFrontSubstrateData();
1069   Объявляет — FSubstratePixelHeader SubstratePixelHeader = MaterialParameters.GetFrontSubstrateHeader();
1070   Ветка препроцессора — #if !SUBSTRATE_OPTIMIZED_UNLIT
1071     Записывает в SubstratePixelHeader.IrradianceAO.MaterialAO значение MaterialAO
1072     Вызывает SubstratePixelHeader.SetCastContactShadow(GetPrimitiveData(MaterialParameters).Flags & PRIMITIVE_SCENE_DATA_FLAG_HAS_CAST_CONTACT_SHADOW)
1073     Вызывает SubstratePixelHeader.SetDynamicIndirectShadowCasterRepresentation(GetPrimitiveData(MaterialParameters).Flags & PRIMITIVE_SCENE_DATA_FLAG_HAS_CAPSULE_REPRESENTATION)
1074     Вызывает SubstratePixelHeader.SetIsFirstPerson(GetPrimitiveData(MaterialParameters).Flags & PRIMITIVE_SCENE_DATA_FLAG_IS_FIRST_PERSON)
1078 Ветка препроцессора — #if SUBSTRATE_ENABLED && SUBSTRATE_INLINE_SINGLELAYERWATER
1079   Вызывает SubstratePixelHeader.SetMaterialMode(HEADER_MATERIALMODE_SLWATER)
1083   Вызывает SubstratePixelHeader.SubstrateTree.BSDFs[0].SubstrateSanitizeBSDF()
1084   Объявляет — FSubstrateBSDF SLWBSDF = SubstratePixelHeader.SubstrateTree.BSDFs[0];
1086   Записывает в BaseColor значение SLW_BASECOLOR(SLWBSDF)
1087   Записывает в Metallic значение SLW_METALLIC(SLWBSDF)
1088   Записывает в Specular значение SLW_SPECULAR(SLWBSDF)
1089   Записывает в Roughness значение SLW_ROUGHNESS(SLWBSDF)
1090   Записывает в Opacity значение SLW_TOPMATERIALOPACITY(SLWBSDF)
1092   Записывает в MaterialParameters.WorldNormal значение normalize(SubstratePixelHeader.SharedLocalBases.Normals[BSDF_GETSHAREDLOCALBASISID(SLWBSDF)])
1093   Объявляет — const float SLWWorldNormalSquaredLen = dot(MaterialParameters.WorldNormal, MaterialParameters.WorldNormal);
1094   Объявляет — BRANCH if (!IsFinite(SLWWorldNormalSquaredLen)) // A way to detect that the normalisation process was done on 0-length normal or with NaNs.
1098   Записывает в MaterialParameters.WorldNormal значение normalize(MaterialParameters.TangentToWorld[2])
1099   Ветка препроцессора — #if MATERIAL_TANGENTSPACENORMAL
1100     Обновляет MaterialParameters.WorldNormal операцией *= с MaterialParameters.TwoSidedSign
1102   Записывает в SubstratePixelHeader.SharedLocalBases.Normals[BSDF_GETSHAREDLOCALBASISID(SLWBSDF)] значение MaterialParameters.WorldNormal
1105   Записывает в Anisotropy значение 0.0f
1106   Записывает в ShadingModel значение MATERIAL_SHADINGMODEL_SINGLELAYERWATER
1109 Ветка препроцессора — #if USE_DBUFFER && !MATERIALBLENDING_ANY_TRANSLUCENT && !MATERIAL_SHADINGMODEL_SINGLELAYERWATER
1110   Ветка препроцессора — #if PC_D3D
1112     Объявляет — FLATTEN #else BRANCH
1116   Если ((GetPrimitiveData(MaterialParameters).Flags & PRIMITIVE_SCENE_DATA_FLAG_DECAL_RECEIVER) != 0 && View.ShowDecalsMask > 0)
1118     Ветка препроцессора — #if MATERIALDECALRESPONSEMASK
1120       Объявляет — uint ValidDBufferTargetMask = GetDBufferTargetMask(uint2(In.SvPosition.xy)) & MATERIALDECALRESPONSEMASK;
1122       Вложенное определение — BRANCH
1140 Объявляет — const float BaseMaterialCoverageOverWater = Opacity;
1141 Объявляет — const float WaterVisibility = 1.0 - BaseMaterialCoverageOverWater;
1143 Объявляет — float3 VolumetricLightmapBrickTextureUVs;
1145 Ветка препроцессора — #if PRECOMPUTED_IRRADIANCE_VOLUME_LIGHTING
1146   Записывает в VolumetricLightmapBrickTextureUVs значение ComputeVolumetricLightmapBrickTextureUVs(WSHackToFloat(GetWorldPosition(MaterialParameters)))
1149 Объявляет — FGBufferData GBuffer = (FGBufferData)0;
1151 Записывает в GBuffer.GBufferAO значение MaterialAO
1152 Записывает в GBuffer.PerObjectGBufferData значение GetPrimitive_PerObjectGBufferData(MaterialParameters.PrimitiveId)
1153 Записывает в GBuffer.Depth значение MaterialParameters.ScreenPosition.w
1154 Записывает в GBuffer.PrecomputedShadowFactors значение GetPrecomputedShadowMasks(LightmapVTPageTableResult, Interpolants, MaterialParameters, VolumetricLightmapBrickTextureUVs)
1156 Ветка препроцессора — #if !SUBSTRATE_ENABLED || SUBSTRATE_INLINE_SINGLELAYERWATER
1158   Вызывает SetGBufferForShadingModel( GBuffer, MaterialParameters, PixelMaterialInputs, Opacity, BaseColor, Metallic, Specular, Roughness, Anisotropy, SubsurfaceColor, SubsurfaceProfile, Dither, ShadingModel )
1176 Ветка препроцессора — #if SUBSTRATE_ENABLED && !SUBSTRATE_OPTIMIZED_UNLIT && GBUFFER_HAS_PRECSHADOWFACTOR
1179   Ветка препроцессора — #if WRITES_PRECSHADOWFACTOR_ZERO
1180     Вызывает SubstratePixelHeader.SetHasPrecShadowMask(false)
1181     Вызывает SubstratePixelHeader.SetZeroPrecShadowMask(true)
1182     Ветка препроцессора — #else
1183       Ветка препроцессора — #if ALLOW_STATIC_LIGHTING
1184         Объявляет — const bool bAllZero = all(GBuffer.PrecomputedShadowFactors == 0);
1185         Объявляет — const bool bAllOne = all(GBuffer.PrecomputedShadowFactors == 1);
1186         Если (!bAllZero && !bAllOne)
1188           Вызывает SubstratePixelHeader.SetHasPrecShadowMask(true)
1190         Иначе
1190           Если (bAllZero)
1192             Вызывает SubstratePixelHeader.SetHasPrecShadowMask(false)
1193             Вызывает SubstratePixelHeader.SetZeroPrecShadowMask(true)
1195           Иначе
1195             Если (bAllOne)
1195               Операция — 
1198       Вызывает SubstratePixelHeader.SetHasPrecShadowMask(false)
1199       Вызывает SubstratePixelHeader.SetZeroPrecShadowMask(false)
1205 Ветка препроцессора — #if USES_GBUFFER
1208   Записывает в GBuffer.SelectiveOutputMask значение GetSelectiveOutputMask() >> SELECTIVE_OUTPUT_MASK_OFFSET
1209   Ветка препроцессора — #if !ALLOW_STATIC_LIGHTING
1211     Если (GetPrimitiveData(MaterialParameters).Flags & PRIMITIVE_SCENE_DATA_FLAG_IS_FIRST_PERSON)
1213       Обновляет GBuffer.SelectiveOutputMask операцией |= с IS_FIRST_PERSON_MASK >> SELECTIVE_OUTPUT_MASK_OFFSET
1216   Записывает в GBuffer.Velocity значение 0
1219 Ветка препроцессора — #if !SUBSTRATE_ENABLED && USES_GBUFFER && SUBSTRATE_GBUFFER_FORMAT==0
1220   Если (!LegacyShadingModelSupportsAnisotropy(GBuffer.ShadingModelID))
1222     Вызывает RemoveAnisotropyFromSelectiveOutputMask(GBuffer.SelectiveOutputMask)
1227 Ветка препроцессора — #if WRITES_VELOCITY_TO_GBUFFER
1228   Объявляет — BRANCH if ((GetPrimitiveData(MaterialParameters).Flags & PRIMITIVE_SCENE_DATA_FLAG_OUTPUT_VELOCITY) != 0)
1232   Ветка препроцессора — #if IS_NANITE_PASS
1233     Объявляет — float3 Velocity = Calculate3DVelocity(MaterialParameters.ScreenPosition, MaterialParameters.PrevScreenPosition);
1234     Ветка препроцессора — #else
1235       Объявляет — float3 Velocity = Calculate3DVelocity(MaterialParameters.ScreenPosition, BasePassInterpolants.VelocityPrevScreenPosition);
1237   Объявляет — float TemporalResponsiveness = GetMaterialTemporalResponsiveness(MaterialParameters);
1238   Объявляет — float4 EncodedVelocity = EncodeVelocityToTexture(Velocity, (GetPrimitiveData(MaterialParameters).Flags & PRIMITIVE_SCENE_DATA_FLAG_HAS_PIXEL_ANIMATION) != 0, TemporalResponsiveness);
1240   Ветка препроцессора — #if USES_GBUFFER
1241     Записывает в GBuffer.Velocity значение EncodedVelocity
1242     Ветка препроцессора — #else
1243       Записывает в OutVelocity значение EncodedVelocity
1248 Объявляет — const bool bChecker = CheckerFromPixelPos(MaterialParameters.SvPosition.xy);
1249 Фрагмент с неоднозначным синтаксисом — #if !SUBSTRATE_ENABLED || SUBSTRATE_INLINE_SINGLELAYERWATER // So that the following code can still use DiffuseColor and SpecularColor. GBuffer.SpecularColor = ComputeF0(Specular, BaseColor, Metallic); #if MATERIAL_NORMAL_CURVATURE_TO_ROUGHNESS const float GeometricAARoughness = GetRoughnessFromNormalCurvature(MaterialParameters); GBuffer.Roughness = max(GBuffer.Roughness, GeometricAARoughness); #if MATERIAL_SHADINGMODEL_CLEAR_COAT if (GBuffer.ShadingModelID == SHADINGMODELID_CLEAR_COAT) { GBuffer.CustomData.y = max(GBuffer.CustomData.y, GeometricAARoughness); } #endif #endif #if POST_PROCESS_SUBSURFACE // SubsurfaceProfile applies the BaseColor in a later pass. Any lighting output in the base pass needs // to separate specular and diffuse lighting in a checkerboard pattern if (UseSubsurfaceProfile(GBuffer.ShadingModelID)) { AdjustBaseColorAndSpecularColorForSubsurfaceProfileLighting(BaseColor, GBuffer.SpecularColor, Specular, bChecker); } #endif GBuffer.DiffuseColor = BaseColor - BaseColor * Metallic; #if USE_DEVELOPMENT_SHADERS { // this feature is only needed for development/editor - we can compile it out for a shipping build (see r.CompileShadersForDevelopment cvar help) GBuffer.DiffuseColor = GBuffer.DiffuseColor * View.DiffuseOverrideParameter.w + View.DiffuseOverrideParameter.xyz; GBuffer.SpecularColor = GBuffer.SpecularColor * View.SpecularOverrideParameter.w + View.SpecularOverrideParameter.xyz; } #endif #if !FORCE_FULLY_ROUGH if (View.RenderingReflectionCaptureMask) // Force material rendered in reflection capture to have an expanded albedo to try to be energy conservative (when specular is removed). #endif { EnvBRDFApproxFullyRough(GBuffer.DiffuseColor, GBuffer.SpecularColor); // When rendering reflection captures, GBuffer.Roughness is already forced to 1 using RoughnessOverrideParameter in GetMaterialRoughness. } float3 InputBentNormal = MaterialParameters.WorldNormal; // Clear Coat Bottom Normal BRANCH if( GBuffer.ShadingModelID == SHADINGMODELID_CLEAR_COAT && CLEAR_COAT_BOTTOM_NORMAL) { const float2 oct1 = ((float2(GBuffer.CustomData.a, GBuffer.CustomData.z) * 4) - (512.0/255.0)) + UnitVectorToOctahedron(GBuffer.WorldNormal); InputBentNormal = OctahedronToUnitVector(oct1); } const FShadingOcclusion ShadingOcclusion = ApplyBentNormal(MaterialParameters.CameraVector, InputBentNormal, GetWorldBentNormalZero(MaterialParameters), GBuffer.Roughness, MaterialAO); // FIXME: ALLOW_STATIC_LIGHTING == 0 expects this to be AO GBuffer.GBufferAO = AOMultiBounce( Luminance( GBuffer.SpecularColor ), ShadingOcclusion.SpecOcclusion ).g; #if !SUBSTRATE_INLINE_SINGLELAYERWATER GBuffer.DiffuseIndirectSampleOcclusion = GetDiffuseIndirectSampleOcclusion(GBuffer, MaterialParameters.CameraVector, MaterialParameters.WorldNormal, GetWorldBentNormalZero(MaterialParameters), In.SvPosition.xy, MaterialAO); #endif #endif // !SUBSTRATE_ENABLED half3 DiffuseColor = 0; half3 Color = 0; float IndirectIrradiance = 0; half3 ColorSeparateSpecular = 0; half3 ColorSeparateEmissive = 0; float3 DiffuseIndirectLighting = 0; float3 SubsurfaceIndirectLighting = 0; float3 SeparatedWaterMainDirLightLuminance = float3(0, 0, 0); #if !SUBSTRATE_ENABLED || SUBSTRATE_INLINE_SINGLELAYERWATER #if !MATERIAL_SHADINGMODEL_UNLIT float3 DiffuseDir = ShadingOcclusion.BentNormal; float3 DiffuseColorForIndirect = GBuffer.DiffuseColor; #if MATERIAL_SHADINGMODEL_SUBSURFACE || MATERIAL_SHADINGMODEL_PREINTEGRATED_SKIN if (GBuffer.ShadingModelID == SHADINGMODELID_SUBSURFACE || GBuffer.ShadingModelID == SHADINGMODELID_PREINTEGRATED_SKIN) { // Add subsurface energy to diffuse //@todo - better subsurface handling for these shading models with skylight and precomputed GI DiffuseColorForIndirect += SubsurfaceColor; } #endif #if MATERIAL_SHADINGMODEL_CLOTH if (GBuffer.ShadingModelID == SHADINGMODELID_CLOTH) { DiffuseColorForIndirect += SubsurfaceColor * saturate(GetMaterialCustomData0(PixelMaterialInputs)); } #endif #if MATERIAL_SHADINGMODEL_HAIR if (GBuffer.ShadingModelID == SHADINGMODELID_HAIR) { #if USE_HAIR_COMPLEX_TRANSMITTANCE GBuffer.CustomData.a = 1.f / 255.f; #endif const float3 N = MaterialParameters.WorldNormal; const float3 V = MaterialParameters.CameraVector; DiffuseColorForIndirect = EvaluateEnvHair(GBuffer, V, N, DiffuseDir); } #endif const bool bEvaluateBackface = GetShadingModelRequiresBackfaceLighting(GBuffer.ShadingModelID); GetPrecomputedIndirectLightingAndSkyLight(MaterialParameters, Interpolants, BasePassInterpolants, LightmapVTPageTableResult, bEvaluateBackface, DiffuseDir, VolumetricLightmapBrickTextureUVs, DiffuseIndirectLighting, SubsurfaceIndirectLighting, IndirectIrradiance); float IndirectOcclusion = 1.0f; float2 NearestResolvedDepthScreenUV = 0; float DirectionalLightShadow = 1.0f; float DirectionalLightCloudShadow = 1.0f; #if FORWARD_SHADING && (MATERIALBLENDING_SOLID || MATERIALBLENDING_MASKED) float2 NDC = MaterialParameters.ScreenPosition.xy / MaterialParameters.ScreenPosition.w; float2 ScreenUV = NDC * ResolvedView.ScreenPositionScaleBias.xy + ResolvedView.ScreenPositionScaleBias.wz; NearestResolvedDepthScreenUV = CalculateNearestResolvedDepthScreenUV(ScreenUV, MaterialParameters.ScreenPosition.w); IndirectOcclusion = GetIndirectOcclusion(NearestResolvedDepthScreenUV, HasDynamicIndirectShadowCasterRepresentation(GBuffer)); DiffuseIndirectLighting *= IndirectOcclusion; SubsurfaceIndirectLighting *= IndirectOcclusion; IndirectIrradiance *= IndirectOcclusion; #endif DiffuseColor += (DiffuseIndirectLighting * DiffuseColorForIndirect + SubsurfaceIndirectLighting * SubsurfaceColor) * AOMultiBounce( GBuffer.BaseColor, ShadingOcclusion.DiffOcclusion ); #if MATERIAL_SHADINGMODEL_SINGLELAYERWATER // Fade out diffuse as this will be handled by the single scattering lighting in water material. // We do this after the just above GetPrecomputedIndirectLightingAndSkyLight to keep ambiant lighting avialable. // We also keep the SpecularColor for sun/water interactions. GBuffer.DiffuseColor *= BaseMaterialCoverageOverWater; DiffuseColor *= BaseMaterialCoverageOverWater; #endif #if TRANSLUCENCY_PERVERTEX_FORWARD_SHADING Color += BasePassInterpolants.VertexDiffuseLighting * GBuffer.DiffuseColor; #elif FORWARD_SHADING || TRANSLUCENCY_LIGHTING_SURFACE_FORWARDSHADING || TRANSLUCENCY_LIGHTING_SURFACE_LIGHTINGVOLUME || MATERIAL_SHADINGMODEL_SINGLELAYERWATER uint GridIndex = 0; #if FEATURE_LEVEL >= FEATURE_LEVEL_SM5 GridIndex = ComputeLightGridCellIndex((uint2)((MaterialParameters.SvPosition.xy - ResolvedView.ViewRectMin.xy) * View.LightProbeSizeRatioAndInvSizeRatio.zw), MaterialParameters.SvPosition.w, EyeIndex); #if NEEDS_BASEPASS_CLOUD_SHADOW_INTERPOLATOR DirectionalLightCloudShadow = BasePassInterpolants.VertexCloudShadow; #endif #if FORWARD_SHADING || TRANSLUCENCY_LIGHTING_SURFACE_FORWARDSHADING || MATERIAL_SHADINGMODEL_SINGLELAYERWATER // In some cases (eg: MegaLights) we shade SURFACE_FORWARDSHADING materials using Translucency Lighting Volume. // Pixels using front layer direct lighting still need to do per-pixel lighting evaluation here to handle non-MegaLights. bool bUseTranslucencyLightingVolume = TranslucencyLightingForwardUsingVolume; bool bUseTranslucencyLightingVolumeSpecular = TranslucencyLightingForwardUsingVolume; #if TRANSLUCENCY_LIGHTING_SURFACE_FORWARDSHADING #if PROJECT_SUPPORTS_MEGALIGHTS const bool bUseFrontLayerDirectLighting = UseFrontLayerDirectLighting(MaterialParameters.ViewBufferUV, MaterialParameters.ScreenPosition.w, MATERIAL_TRANSLUCENT_PASS_AFTERMOTIONBLUR); if (bUseFrontLayerDirectLighting) { float3 FrontLayerDirectLighting = SampleFrontLayerDirectLighting(MaterialParameters.ViewBufferUV); #if MATERIAL_SHADINGMODEL_THIN_TRANSLUCENT // FrontLayerDirectLighting already handles combining diffuse/specular for thin translucent // so here we just add it to ColorSeparateSpecular so TopMaterialCoverage isn't applied twice
							ColorSeparateSpecular += FrontLayerDirectLighting;
						#else
							Color += FrontLayerDirectLighting;
						#endif

						bUseTranslucencyLightingVolume = FrontLayerTranslucencyStruct.SpecularOnly > 0;
						bUseTranslucencyLightingVolumeSpecular = false;
					}
					#else // !PROJECT_SUPPORTS_MEGALIGHTS
					const bool bUseFrontLayerDirectLighting = false;
					#endif // !PROJECT_SUPPORTS_MEGALIGHTS

					if (bUseTranslucencyLightingVolume)
					{
						float3 TLVDiffuseLighting;
						float3 TLVSpecularLighting;
						GetTranslucencyVolumeLighting(MaterialParameters, PixelMaterialInputs, BasePassInterpolants, GBuffer, IndirectIrradiance, TLVDiffuseLighting, TLVSpecularLighting);
					
						#if MATERIAL_SHADINGMODEL_THIN_TRANSLUCENT
							DiffuseColor += TLVDiffuseLighting;
							if (bUseTranslucencyLightingVolumeSpecular)
							{
								ColorSeparateSpecular += TLVSpecularLighting;
							}
						#else
							Color += TLVDiffuseLighting;
							if (bUseTranslucencyLightingVolumeSpecular)
							{
								Color += TLVSpecularLighting;
							}
						#endif
					}
					else
					#endif // TRANSLUCENCY_LIGHTING_SURFACE_FORWARDSHADING
					{
						float3 DirectionalLightAtmosphereTransmittance = 1.0f;

						#if NEEDS_BASEPASS_PIXEL_FOGGING && PROJECT_SUPPORT_SKY_ATMOSPHERE
						const uint LightIndex = 0;
						if (ResolvedView.AtmosphereLightDiscCosHalfApexAngle_PPTrans[LightIndex].y > 0.0f)
						{
							// Only when using forward shading, we can evaluate per pixel atmosphere transmittance.
							const float3 PlanetCenterToTranslatedWorldPos = (GetTranslatedWorldPosition(MaterialParameters) - ResolvedView.SkyPlanetTranslatedWorldCenterAndViewHeight.xyz) * CM_TO_SKY_UNIT;
							DirectionalLightAtmosphereTransmittance = GetAtmosphereTransmittance(
								PlanetCenterToTranslatedWorldPos, ResolvedView.AtmosphereLightDirection[LightIndex].xyz, ResolvedView.SkyAtmosphereBottomRadiusKm, ResolvedView.SkyAtmosphereTopRadiusKm,
								View.TransmittanceLutTexture, SkyAtmTransmittanceSharedSampler);
						}
						#endif // NEEDS_BASEPASS_PIXEL_FOGGING && PROJECT_SUPPORT_SKY_ATMOSPHERE

						#if MATERIAL_SHADINGMODEL_SINGLELAYERWATER
						const bool bSkipMainDirLightVirtualShadowMapEvaluation = SingleLayerWater.bMainDirectionalLightVSMFiltering;
						const bool bSeparateWaterMainDirLightLuminance = (SINGLE_LAYER_WATER_SEPARATED_MAIN_LIGHT > 0) && SingleLayerWater.bSeparateMainDirLightLuminance;
						#else
						const bool bSkipMainDirLightVirtualShadowMapEvaluation = false;
						const bool bSeparateWaterMainDirLightLuminance = false;
						#endif
		
						#if TRANSLUCENCY_LIGHTING_SURFACE_FORWARDSHADING
						const bool bExcludeMegaLights = bUseFrontLayerDirectLighting;
						#else
						const bool bExcludeMegaLights = false;
						#endif

						FDeferredLightingSplit ForwardDirectLighting = GetForwardDirectLightingSplit(
							In.SvPosition.xy,
							GridIndex, MaterialParameters.WorldPosition_CamRelative, MaterialParameters.CameraVector, GBuffer, NearestResolvedDepthScreenUV, MaterialParameters.PrimitiveId, EyeIndex, bExcludeMegaLights, Dither,
							DirectionalLightCloudShadow, DirectionalLightAtmosphereTransmittance, DirectionalLightShadow,
							bSeparateWaterMainDirLightLuminance, SeparatedWaterMainDirLightLuminance,
							bSkipMainDirLightVirtualShadowMapEvaluation);
					
						#if MATERIAL_SHADINGMODEL_THIN_TRANSLUCENT
							DiffuseColor += ForwardDirectLighting.DiffuseLighting.rgb;
							ColorSeparateSpecular += ForwardDirectLighting.SpecularLighting.rgb;
						#else
							Color += ForwardDirectLighting.DiffuseLighting.rgb;
							Color += ForwardDirectLighting.SpecularLighting.rgb;
						#endif
					}
				#endif
			#endif
				// No IBL for water in deferred: that is skipped because it is done in the water composite pass. It should however be applied when using forward shading in order to get reflection without the water composite pass.
			#if !(MATERIAL_SINGLE_SHADINGMODEL && MATERIAL_SHADINGMODEL_HAIR) && (!MATERIAL_SHADINGMODEL_SINGLELAYERWATER || FORWARD_SHADING)
				if (GBuffer.ShadingModelID != SHADINGMODELID_HAIR)
				{
					int SingleCaptureIndex = GetPrimitiveData(MaterialParameters).SingleCaptureIndex;

					half3 ReflectionColor = GetImageBasedReflectionLighting(MaterialParameters, GBuffer.Roughness, GBuffer.SpecularColor, IndirectIrradiance, GridIndex, SingleCaptureIndex)
						* IndirectOcclusion
						* AOMultiBounce(GBuffer.SpecularColor, ShadingOcclusion.SpecOcclusion);

					#if MATERIAL_SHADINGMODEL_THIN_TRANSLUCENT
						ColorSeparateSpecular += ReflectionColor;
					#else
						Color += ReflectionColor;
					#endif
				}
			#endif
		#endif
	#endif

#else // !SUBSTRATE_ENABLED

	float DirectionalLightShadow = 1.0f; 
	float DirectionalLightCloudShadow = 1.0f;
	float IndirectOcclusion = 1.0f;
					
#endif // !SUBSTRATE_ENABLED

	#if NEEDS_BASEPASS_VERTEX_FOGGING
		float4 HeightFogging = BasePassInterpolants.VertexFog;
	#elif NEEDS_BASEPASS_PIXEL_FOGGING
		float4 HeightFogging = CalculateHeightFog(MaterialParameters.WorldPosition_CamRelative, EyeIndex, ResolvedView);
		#if LOCAL_FOG_VOLUME_ON_TRANSLUCENT
		const float4 LocalFogVolumeContrib = BasePassInterpolants.VertexFog;
		HeightFogging = float4(LocalFogVolumeContrib.rgb + HeightFogging.rgb * LocalFogVolumeContrib.a, LocalFogVolumeContrib.a * HeightFogging.a);
		#endif // LOCAL_FOG_VOLUME_ON_TRANSLUCENT
	#else
		float4 HeightFogging = float4(0,0,0,1);
	#endif

	float4 Fogging = HeightFogging;

#if LOCAL_FOG_VOLUME_PER_PIXEL_ON_TRANSLUCENT
	{
		float3 TranslatedWorldPosition = SvPositionToResolvedTranslatedWorld(In.SvPosition);
		uint2 TilePos = clamp(uint2(In.SvPosition.xy / float(LFVTilePixelSize)), uint2(0, 0), LFVTileDataResolution - 1);
		float4 LocalFogVolumeContrib = GetLFVContribution(ResolvedView, TilePos, TranslatedWorldPosition);
		Fogging = float4(LocalFogVolumeContrib.rgb + Fogging.rgb * LocalFogVolumeContrib.a, LocalFogVolumeContrib.a * Fogging.a);
	}
#endif

#if NEEDS_BASEPASS_PIXEL_VOLUMETRIC_FOGGING
	if (FogStruct.ApplyVolumetricFog > 0) 
	{
	#if ENABLE_LOCAL_FOG_VOLUMES_ON_OPAQUE_FORWARD
		float3 TranslatedWorldPosition = SvPositionToResolvedTranslatedWorld(In.SvPosition);
		uint2 TilePos = clamp(uint2(In.SvPosition.xy / float(LFVTilePixelSize)), uint2(0, 0), LFVTileDataResolution - 1);
		float4 LocalFogVolumeContrib = GetLFVContribution(ResolvedView, TilePos, TranslatedWorldPosition);
		Fogging = float4(LocalFogVolumeContrib.rgb + Fogging.rgb * LocalFogVolumeContrib.a, LocalFogVolumeContrib.a * Fogging.a);
	#endif 

		float3 VolumeUV = ComputeVolumeUV(MaterialParameters.AbsoluteWorldPosition, ResolvedView.WorldToClip, ResolvedView);
		Fogging = CombineVolumetricFog(Fogging, VolumeUV, EyeIndex, GBuffer.Depth, ResolvedView);
	}
#endif

#if ADAPTIVE_VOLUMETRIC_SHADOW_MAP
	float2 NDC = MaterialParameters.ScreenPosition.xy / MaterialParameters.ScreenPosition.w;
	float2 ScreenUV = NDC * ResolvedView.ScreenPositionScaleBias.xy + ResolvedView.ScreenPositionScaleBias.wz;
	float3 TranslatedWorldPosition = SvPositionToResolvedTranslatedWorld(In.SvPosition);
	float4 HeterogeneousVolumeResult = AVSM_SampleCameraRadianceAndTransmittance4(ScreenUV, TranslatedWorldPosition, ResolvedView.TranslatedWorldCameraOrigin);
	Fogging.rgb = HeterogeneousVolumeResult.rgb + Fogging.rgb * HeterogeneousVolumeResult.a;
	Fogging.a *= HeterogeneousVolumeResult.a;
#endif // ADAPTIVE_VOLUMETRIC_SHADOW_MAP

#if NEEDS_BASEPASS_PIXEL_FOGGING
	const float OneOverPreExposure = ResolvedView.OneOverPreExposure;
	float4 NDCPosition = mul(float4(MaterialParameters.WorldPosition_CamRelative.xyz, 1.0f), ResolvedView.TranslatedWorldToClip);
#endif

#if NEEDS_BASEPASS_PIXEL_FOGGING && PROJECT_SUPPORT_SKY_ATMOSPHERE && MATERIAL_IS_SKY==0 // Do not apply aerial perpsective on sky materials
	if (ResolvedView.SkyAtmosphereApplyCameraAerialPerspectiveVolume > 0.0f)
	{
		// Sample the aerial perspective (AP).
		Fogging = GetAerialPerspectiveLuminanceTransmittanceWithFogOver(
			ResolvedView.RealTimeReflectionCapture, ResolvedView.SkyAtmosphereCameraAerialPerspectiveVolumeSizeAndInvSize,
			NDCPosition, MaterialParameters.WorldPosition_CamRelative * CM_TO_SKY_UNIT,
			View.CameraAerialPerspectiveVolume, SkyAtmAerialPerspecSharedSampler,
			ResolvedView.SkyAtmosphereCameraAerialPerspectiveVolumeDepthResolutionInv,
			ResolvedView.SkyAtmosphereCameraAerialPerspectiveVolumeDepthResolution,
			ResolvedView.SkyAtmosphereAerialPerspectiveStartDepthKm,
			ResolvedView.SkyAtmosphereCameraAerialPerspectiveVolumeDepthSliceLengthKm,
			ResolvedView.SkyAtmosphereCameraAerialPerspectiveVolumeDepthSliceLengthKmInv,
			OneOverPreExposure, Fogging);
	}
#endif

#if NEEDS_BASEPASS_PIXEL_FOGGING && MATERIAL_ENABLE_TRANSLUCENCY_CLOUD_FOGGING

	if (TranslucentBasePass.ApplyVolumetricCloudOnTransparent > 0.0f)
	{
		Fogging = GetCloudLuminanceTransmittanceOverFog(
			NDCPosition, GetTranslatedWorldPosition(MaterialParameters), ResolvedView.TranslatedWorldCameraOrigin,
			TranslucentBasePass.VolumetricCloudColor, TranslucentBasePass.VolumetricCloudColorSampler,
			TranslucentBasePass.VolumetricCloudDepth, TranslucentBasePass.VolumetricCloudDepthSampler,
			OneOverPreExposure, Fogging, TranslucentBasePass.SoftBlendingDistanceKm, 
			TranslucentBasePass.VolumetricCloudColorUVScale, TranslucentBasePass.VolumetricCloudColorUVMax);
	}

#endif

	half3 Emissive = 0;
#if !SUBSTRATE_ENABLED

	// Volume lighting for lit translucency
#if (MATERIAL_SHADINGMODEL_DEFAULT_LIT || MATERIAL_SHADINGMODEL_SUBSURFACE) && (MATERIALBLENDING_TRANSLUCENT || MATERIALBLENDING_ADDITIVE) && !FORWARD_SHADING && !TRANSLUCENCY_LIGHTING_SURFACE_FORWARDSHADING
	if (GBuffer.ShadingModelID == SHADINGMODELID_DEFAULT_LIT || GBuffer.ShadingModelID == SHADINGMODELID_SUBSURFACE)
	{
		float3 TLVDiffuseLighting;
		float3 TLVSpecularLighting;
		GetTranslucencyVolumeLighting(MaterialParameters, PixelMaterialInputs, BasePassInterpolants, GBuffer, IndirectIrradiance, TLVDiffuseLighting, TLVSpecularLighting);
		Color += TLVDiffuseLighting;
		Color += TLVSpecularLighting;
	}
#endif

	#if !MATERIAL_SHADINGMODEL_UNLIT && USE_DEVELOPMENT_SHADERS
		float3 GBufferDiffuseColor = GBuffer.DiffuseColor;
		float3 GBufferSpecularColor = GBuffer.SpecularColor;
		EnvBRDFApproxFullyRough(GBufferDiffuseColor, GBufferSpecularColor);
		Color = lerp(Color, GBufferDiffuseColor, View.UnlitViewmodeMask);
	#endif

	Emissive = GetMaterialEmissive(PixelMaterialInputs);

#endif // !SUBSTRATE_ENABLED

#if USE_DEVELOPMENT_SHADERS
	float3 OutOfBoundsMaskLuminance = 0;
	// This feature is only needed for development/editor - we can compile it out for a shipping build (see r.CompileShadersForDevelopment cvar help)
	// The following block is disabled on Vulkan because it triggers an nvidia driver bug (UE-101609).
	#if !VULKAN_PROFILE_SM5 && !VULKAN_PROFILE_SM6
		#if METAL_SM5_PROFILE || METAL_SM6_PROFILE || SM6_PROFILE || SM5_PROFILE || VULKAN_PROFILE_SM5 || VULKAN_PROFILE_SM6
		BRANCH
		if (View.OutOfBoundsMask > 0)
		{
			FPrimitiveSceneData PrimitiveData = GetPrimitiveData(MaterialParameters);

			float3 ObjectBounds =
				float3(
					PrimitiveData.ObjectBoundsX,
					PrimitiveData.ObjectBoundsY,
					PrimitiveData.ObjectBoundsZ
				);

			if (any(abs(DFFastLocalSubtractDemote(MaterialParameters.AbsoluteWorldPosition, PrimitiveData.ObjectWorldPosition)) > ObjectBounds + 1))
			{
				// fairly cheap DF->F32, repeating every 2^16. Has seams, but that doesn't matter here float3 WorldPosModulo = DFFmodByPow2Demote(MaterialParameters.AbsoluteWorldPosition, 65536.0); float Gradient = frac(dot(WorldPosModulo, float3(.577f, .577f, .577f) / 500.0f)); OutOfBoundsMaskLuminance = lerp(float3(1,1,0), float3(0,1,1), Gradient.xxx > .5f); Emissive = OutOfBoundsMaskLuminance; Opacity = 1; } else if (PrimitiveData.MaxWPOExtent > 0.0f) { // this highlights pixels that are close to Max WPO Distance boundary (and might be getting clamped) const float3 OffsetAmt = abs(MaterialParameters.WorldPosition_CamRelative - MaterialParameters.WorldPosition_NoOffsets_CamRelative); const float MaxOffsetDim = max3(OffsetAmt.x, OffsetAmt.y, OffsetAmt.z); const float Proximity = 1.0f - saturate(abs(MaxOffsetDim - PrimitiveData.MaxWPOExtent) / 0.05f); Emissive = Proximity * float3(1, 0 ,1); Opacity = sign(Proximity); } } #endif #endif #endif #if MATERIAL_WORKS_WITH_DUAL_SOURCE_COLOR_BLENDING || SUBSTRATE_TRANSLUCENT_MATERIAL || SUBSTRATE_FORWARD_SHADING || SUBSTRATE_MATERIAL_EXPORT_EXECUTED || SUBSTRATE_OPTIMIZED_UNLIT float3 DualBlendSurfaceLuminancePostCoverage = 0.0f; float3 DualBlendSurfaceTransmittancePreCoverage = 1.0f; float DualBlendSurfaceCoverage = 1.0f; #endif #if !SUBSTRATE_ENABLED || SUBSTRATE_INLINE_SINGLELAYERWATER #if !POST_PROCESS_SUBSURFACE && !MATERIAL_SHADINGMODEL_THIN_TRANSLUCENT // For skin we need to keep them separate. We also keep them separate for thin translucent. // Otherwise just add them together. Color += DiffuseColor; #endif #if !MATERIAL_SHADINGMODEL_THIN_TRANSLUCENT Color += Emissive; #endif #endif // !SUBSTRATE_ENABLED #if MATERIAL_SHADINGMODEL_SINGLELAYERWATER || SUBSTRATE_INLINE_SINGLELAYERWATER { const bool CameraIsUnderWater = false; // Fade out the material contribution over to water contribution according to material opacity. float3 SunIlluminance = ResolvedView.DirectionalLightColor.rgb * PI; // times PI because it is divided by PI on CPU (=luminance) and we want illuminance here. float3 WaterDiffuseIndirectIlluminance = DiffuseIndirectLighting * PI;// DiffuseIndirectLighting is luminance. So we need to multiply by PI to get illuminance. #if USE_DEVELOPMENT_SHADERS SunIlluminance = lerp(SunIlluminance, 0.0f, View.UnlitViewmodeMask); WaterDiffuseIndirectIlluminance = lerp(WaterDiffuseIndirectIlluminance, PI, View.UnlitViewmodeMask); #endif const bool bSeparateWaterMainDirLightLuminance = (SINGLE_LAYER_WATER_SEPARATED_MAIN_LIGHT > 0) && SingleLayerWater.bSeparateMainDirLightLuminance; // Evaluate Fresnel effect const float3 N = MaterialParameters.WorldNormal; const float3 V = MaterialParameters.CameraVector; const float3 EnvBrdf = EnvBRDF(GBuffer.SpecularColor, GBuffer.Roughness, max(0.0, dot(N, V))); #if SINGLE_LAYER_WATER_SHADING_QUALITY == SINGLE_LAYER_WATER_SHADING_QUALITY_MOBILE_WITH_DEPTH_TEXTURE const float4 NullDistortionParams = 1.0f; WaterVolumeLightingOutput WaterLighting = EvaluateWaterVolumeLighting( MaterialParameters, PixelMaterialInputs, ResolvedView, DirectionalLightShadow * DirectionalLightCloudShadow, SingleLayerWater.SceneDepthWithoutSingleLayerWaterTexture, SingleLayerWaterSceneDepthSampler, // Scene depth texture SingleLayerWater.SceneWithoutSingleLayerWaterTextureSize, SingleLayerWater.SceneWithoutSingleLayerWaterInvTextureSize, Specular, NullDistortionParams, SunIlluminance, WaterDiffuseIndirectIlluminance, EnvBrdf, CameraIsUnderWater, WaterVisibility, EyeIndex, bSeparateWaterMainDirLightLuminance, SeparatedWaterMainDirLightLuminance); // Add water luminance contribution Color += WaterLighting.Luminance; // Combine top layer opacity with water transmittance (grey scale) Opacity = 1.0 - ((1.0 - Opacity) * dot(WaterLighting.WaterToSceneToLightTransmittance, float3(1.0 / 3.0, 1.0 / 3.0, 1.0 / 3.0))); #else const float4 SLWRefractionMinMaxUV = GetSingleLayerWaterRefractionUVMinMax(SingleLayerWater.SceneWithoutSingleLayerWaterTextureSize, SingleLayerWater.SceneWithoutSingleLayerWaterInvTextureSize); Color += EvaluateWaterVolumeLighting( MaterialParameters, PixelMaterialInputs, ResolvedView, DirectionalLightShadow * DirectionalLightCloudShadow, SingleLayerWater.SceneDepthWithoutSingleLayerWaterTexture, SingleLayerWaterSceneDepthSampler, SingleLayerWater.SceneWithoutSingleLayerWaterTextureSize, SingleLayerWater.SceneWithoutSingleLayerWaterInvTextureSize, SingleLayerWater.SceneColorWithoutSingleLayerWaterTexture, SingleLayerWaterSceneColorSampler, SLWRefractionMinMaxUV.xy, SLWRefractionMinMaxUV.zw, SingleLayerWater.RefractionMaskTexture, Specular, SingleLayerWater.DistortionParams, SunIlluminance, WaterDiffuseIndirectIlluminance, EnvBrdf, CameraIsUnderWater, WaterVisibility, EyeIndex, bSeparateWaterMainDirLightLuminance, SeparatedWaterMainDirLightLuminance #if USE_LIGHT_FUNCTION_ATLAS , GetLocalLightFunctionCommon(SvPositionToResolvedTranslatedWorld(In.SvPosition), GetDirectionalLightData().LightFunctionAtlasLightIndex) #endif ).Luminance; #endif } #endif // MATERIAL_SHADINGMODEL_SINGLELAYERWATER #if MATERIAL_SHADINGMODEL_THIN_TRANSLUCENT && !SUBSTRATE_ENABLED { AccumulateThinTranslucentModel( DualBlendSurfaceLuminancePostCoverage, DualBlendSurfaceTransmittancePreCoverage, DualBlendSurfaceCoverage, MaterialParameters, GBuffer, DiffuseColor, ColorSeparateSpecular, Emissive, Opacity); Color = 0; Opacity = 1.0f; } #endif // MATERIAL_SHADINGMODEL_THIN_TRANSLUCENT #if SUBSTRATE_MATERIAL_EXPORT_EXECUTED float4 SubstrateMaterialExport = float4(0, 0, 0, 0); #endif bool bSubstrateSubsurfaceEnable = false; #if SUBSTRATE_ENABLED && !SUBSTRATE_OPTIMIZED_UNLIT #if SUBSTRATE_INLINE_SHADING SanitizeAndNormalizeSharedLocalBases(SubstratePixelHeader.SharedLocalBases, MaterialParameters.TangentToWorld); #endif // Export non-unlit materials (opaque or translucent) #if SUBSTRATE_MATERIAL_EXPORT_EXECUTED FSubstrateIntegrationSettings Settings = InitSubstrateIntegrationSettings(false /*bForceFullyRough*/, false /*SubstrateStruct.bRoughDiffuse*/, SubstrateStruct.PeelLayersAboveDepth, SubstrateStruct.bRoughnessTracking); const float3 SurfaceWorldNormal = MaterialParameters.TangentToWorld[2].xyz; // Align V with N to not have any view dependent effect when exporting material data. const float3 FakeV = SurfaceWorldNormal; FExportResult Export = SubstrateMaterialExportOut( Settings, SubstratePixelHeader, SubstrateData, FakeV, SurfaceWorldNormal, MaterialParameters.WorldPosition_CamRelative, 0.0f /*MobileShadingPathCurvature*/); #if SUBSTRATE_MATERIAL_EXPORT_FROM_OPAQUE #if SUBSTRATE_MATERIAL_EXPORT_TYPE == SUBSTRATE_MATERIAL_EXPORT_BASE_COLOR_POST_COVERAGE SubstrateMaterialExport = float4(Export.BaseColorPostCoverage, 1.0); #elif SUBSTRATE_MATERIAL_EXPORT_TYPE == SUBSTRATE_MATERIAL_EXPORT_BASE_COLOR SubstrateMaterialExport = float4(Export.BaseColor, 1.0); #elif SUBSTRATE_MATERIAL_EXPORT_TYPE == SUBSTRATE_MATERIAL_EXPORT_NORMAL SubstrateMaterialExport = float4(Export.WorldNormal * 0.5 + 0.5, 1.0); #elif SUBSTRATE_MATERIAL_EXPORT_TYPE == SUBSTRATE_MATERIAL_EXPORT_EMISSIVE SubstrateMaterialExport = float4(Export.EmissiveLuminance, 1.0); #elif SUBSTRATE_MATERIAL_EXPORT_TYPE == SUBSTRATE_MATERIAL_EXPORT_SPECULAR SubstrateMaterialExport = float4(Export.Specular.xxx, 1.0f); #elif SUBSTRATE_MATERIAL_EXPORT_TYPE == SUBSTRATE_MATERIAL_EXPORT_ROUGHNESS SubstrateMaterialExport = float4(Export.Roughness.xxx, 1.0f); #elif SUBSTRATE_MATERIAL_EXPORT_TYPE == SUBSTRATE_MATERIAL_EXPORT_ANISOTROPY SubstrateMaterialExport = float4(Export.Anisotropy.xxx, 1.0f); #elif SUBSTRATE_MATERIAL_EXPORT_TYPE == SUBSTRATE_MATERIAL_EXPORT_METALLIC SubstrateMaterialExport = float4(Export.Metallic.xxx, 1.0f); #elif SUBSTRATE_MATERIAL_EXPORT_TYPE == SUBSTRATE_MATERIAL_EXPORT_TRANSMITTANCE SubstrateMaterialExport = float4(Export.TransmittancePreCoverage * Export.Coverage + (1.0f - Export.Coverage), 1.0f); #elif SUBSTRATE_MATERIAL_EXPORT_TYPE == SUBSTRATE_MATERIAL_EXPORT_OPACITY SubstrateMaterialExport = float4(Export.Coverage.xxx, 1.0f); #if SUBSTRATE_USE_PREMULTALPHA_OVERRIDE SubstrateMaterialExport = float4(GetMaterialOpacity(PixelMaterialInputs).xxx, 1.0f); #endif #elif SUBSTRATE_MATERIAL_EXPORT_TYPE == SUBSTRATE_MATERIAL_EXPORT_OPACITYMASK SubstrateMaterialExport = float4(PixelMaterialInputs.OpacityMask.xxx, 1.0f); #elif SUBSTRATE_MATERIAL_EXPORT_TYPE == SUBSTRATE_MATERIAL_EXPORT_CUSTOMDATA0 SubstrateMaterialExport = Export.CustomData0; #elif SUBSTRATE_MATERIAL_EXPORT_TYPE == SUBSTRATE_MATERIAL_EXPORT_CUSTOMDATA1 SubstrateMaterialExport = Export.CustomData1; #elif SUBSTRATE_MATERIAL_EXPORT_TYPE == SUBSTRATE_MATERIAL_EXPORT_SUBSURFACECOLOR SubstrateMaterialExport = float4(Export.SubsurfaceColor, 1.0f); #elif SUBSTRATE_MATERIAL_EXPORT_TYPE == SUBSTRATE_MATERIAL_EXPORT_TANGENT SubstrateMaterialExport = float4(Export.WorldTangent * 0.5 + 0.5, 1.0f); #elif SUBSTRATE_MATERIAL_EXPORT_TYPE == SUBSTRATE_MATERIAL_EXPORT_SHADINGMODEL SubstrateMaterialExport = float4(Export.ShadingModelID.xxx, 1.0f); #elif SUBSTRATE_MATERIAL_EXPORT_TYPE == SUBSTRATE_MATERIAL_EXPORT_MATERIAL_PREVIEW SubstrateMaterialExport = float4(PixelMaterialInputs.EmissiveColor, 1.0f); #endif #elif SUBSTRATE_MATERIAL_EXPORT_FROM_TRANSLUCENT #if SUBSTRATE_USES_CONVERSION_FROM_LEGACY #if SUBSTRATE_MATERIAL_EXPORT_TYPE == SUBSTRATE_MATERIAL_EXPORT_BASE_COLOR || SUBSTRATE_MATERIAL_EXPORT_TYPE == SUBSTRATE_MATERIAL_EXPORT_BASE_COLOR_POST_COVERAGE SubstrateMaterialExport = float4(0.0, 0.0, 0.0, 1.0); #elif SUBSTRATE_MATERIAL_EXPORT_TYPE == SUBSTRATE_MATERIAL_EXPORT_NORMAL SubstrateMaterialExport = float4(0.0, 0.0, 0.0, 1.0); #elif SUBSTRATE_MATERIAL_EXPORT_TYPE == SUBSTRATE_MATERIAL_EXPORT_EMISSIVE SubstrateMaterialExport = float4(Export.EmissiveLuminance, 1.0); #elif SUBSTRATE_MATERIAL_EXPORT_TYPE == SUBSTRATE_MATERIAL_EXPORT_TRANSMITTANCE #if SUBSTRATE_MATERIAL_EXPORT_LEGACY_BLEND_MODE == SUBSTRATE_MATERIAL_EXPORT_LEGACY_BLEND_MODULATE SubstrateMaterialExport = float4(Export.BaseColorPostCoverage, 1.0f); #else SubstrateMaterialExport = float4(Export.BaseColorPostCoverage + saturate(1.0f - Export.Coverage), 1.0f); #endif #elif SUBSTRATE_MATERIAL_EXPORT_TYPE == SUBSTRATE_MATERIAL_EXPORT_MATERIAL_PREVIEW SubstrateMaterialExport = float4(PixelMaterialInputs.EmissiveColor, 1.0f); #endif #else #if SUBSTRATE_MATERIAL_EXPORT_TYPE == SUBSTRATE_MATERIAL_EXPORT_BASE_COLOR || SUBSTRATE_MATERIAL_EXPORT_TYPE == SUBSTRATE_MATERIAL_EXPORT_BASE_COLOR_POST_COVERAGE SubstrateMaterialExport = float4(Export.BaseColorPostCoverage, 1.0); #elif SUBSTRATE_MATERIAL_EXPORT_TYPE == SUBSTRATE_MATERIAL_EXPORT_NORMAL SubstrateMaterialExport = float4(Export.WorldNormal * 0.5 + 0.5, 1.0); #elif SUBSTRATE_MATERIAL_EXPORT_TYPE == SUBSTRATE_MATERIAL_EXPORT_EMISSIVE SubstrateMaterialExport = float4(Export.EmissiveLuminance, 1.0); #elif SUBSTRATE_MATERIAL_EXPORT_TYPE == SUBSTRATE_MATERIAL_EXPORT_TRANSMITTANCE SubstrateMaterialExport = float4(Export.TransmittancePreCoverage * Coverage + (1.0f - Coverage), 1.0f); #elif SUBSTRATE_MATERIAL_EXPORT_TYPE == SUBSTRATE_MATERIAL_EXPORT_MATERIAL_PREVIEW SubstrateMaterialExport = float4(PixelMaterialInputs.EmissiveColor, 1.0f); #endif #endif #else #error Unhandled SUBSTRATE_MATERIAL_EXPORT #endif #else // SUBSTRATE_MATERIAL_EXPORT_EXECUTED #if SUBSTRATE_OPAQUE_DEFERRED #if SUBSTRATE_INLINE_SINGLELAYERWATER==0 // Need to reset color to make sure Substrate material are only lit using Substrate lighting passes. // Except for water doing some specialised and simplified lighting during the base pass Color = 0; #endif { SubstratePixelHeader.IrradianceAO = InitIrradianceAndOcclusion(); SubstratePixelHeader.IrradianceAO.MaterialAO = MaterialAO; // This is the material AO, it will be converted to multibounce AO using ShadingOcclusion.SpecOcclusion in the PackSubstrateOut function, also accounting for bent normal. SubstratePixelHeader.IrradianceAO.IndirectIrradiance = IndirectIrradiance; SubstratePixelHeader.IrradianceAO.DiffuseIndirectSampleOcclusion = GetDiffuseIndirectSampleOcclusion(SubstratePixelHeader.SharedLocalBases, MaterialParameters.CameraVector, In.SvPosition.xy, SubstratePixelHeader.IrradianceAO.MaterialAO); } // We only rely on this GBuffer structure for the write out to legacy render target such as velocity or precomputed shadow factors const float4 PrecomputedShadowFactors = GBuffer.PrecomputedShadowFactors; const uint SelectiveOutputMask = GBuffer.SelectiveOutputMask; const float4 EncodedVelocity = GBuffer.Velocity; GBuffer = (FGBufferData)0; GBuffer.PrecomputedShadowFactors = PrecomputedShadowFactors; GBuffer.SelectiveOutputMask = SelectiveOutputMask; GBuffer.Velocity = EncodedVelocity; #if OUTPUT_PIXEL_DEPTH_OFFSET && SUBSTRATE_INLINE_SINGLELAYERWATER==0 // When in deferred, opaque materials with pixel depth offset must execute a custom depth test in order to avoid conflicting UAV writes. // This is however not done for single layer water as the depth will never match. Note: that can lead overlapping SLW polys to cause flicker on screen. if (ManualDepthTestEqual(In.SvPosition, Out.Depth)) #endif { float3 EmissiveLuminance = 0.0f; float3 ScatteredPrecomputedLuminance = 0.0f; uint2 PixelPos = uint2(In.SvPosition.xy); const float3 WorldBentNormal0 = GetWorldBentNormalZero(MaterialParameters); FSubstrateSubsurfaceData SSSData = (FSubstrateSubsurfaceData)0; FSubstrateTopLayerData TopLayerData = (FSubstrateTopLayerData)0; FSubstrateOpaqueRoughRefractionData OpaqueRoughRefractionData = (FSubstrateOpaqueRoughRefractionData)0; FSubstrateIntegrationSettings Settings = InitSubstrateIntegrationSettings(false /*bForceFullyRough*/, SubstrateStruct.bRoughDiffuse, SubstrateStruct.PeelLayersAboveDepth, SubstrateStruct.bRoughnessTracking); #if SUBSTRATE_ADVANCED_DEBUG_ENABLED && SUBSTRATE_MATERIALCONTAINER_IS_VIEWRESOURCE Settings.SliceStoringDebugSubstrateTreeData = all(uint2(float2(View.CursorPosition) * View.ViewResolutionFraction) == PixelPos) ? SubstrateStruct.SliceStoringDebugSubstrateTreeDataWithoutMRT : Settings.SliceStoringDebugSubstrateTreeData; #endif #if SUPPORT_MATERIAL_PRIMITIVE_ALPHA_HOLDOUT if (bIsHoldout) { ApplyAlphaHoldOutToSubstrateOpaque(SubstratePixelHeader, SubstrateData); } #endif #if SUBSTRATE_GBUFFER_FORMAT==0 // GBuffer has been reset above already. const float3 SurfaceWorldNormal = MaterialParameters.TangentToWorld[2].xyz; const float3 V = MaterialParameters.CameraVector; FExportResult Export = SubstrateMaterialExportOut( Settings, SubstratePixelHeader, SubstrateData, V, SurfaceWorldNormal, MaterialParameters.WorldPosition_CamRelative, 0.0f, // Curvature Dither ); // Propagate some more data GBuffer.GBufferAO = MaterialAO; GBuffer.PerObjectGBufferData = GetPrimitive_PerObjectGBufferData(MaterialParameters.PrimitiveId); GBuffer.Depth = MaterialParameters.ScreenPosition.w; // GBuffer.SelectiveOutputMask is setup above. EmissiveLuminance = Export.EmissiveLuminance; #if USE_DEVELOPMENT_SHADERS TopLayerData.UnlitViewBaseColor = Export.UnlitViewBaseColor; #endif // Patch material parameter to not have to change SetGBufferForShadingModel for now MaterialParameters.WorldNormal = Export.WorldNormal; MaterialParameters.WorldTangent = Export.WorldTangent; #if USE_WORLDVERTEXNORMAL_CENTER_INTERPOLATION MaterialParameters.WorldVertexNormal_Center = Export.WorldNormal; // SUBSTRATE_TODO: how to evluate it for center? #endif MaterialParameters.TangentToWorld[2].xyz = Export.WorldTangent; // Use GBuffer.ShadingModelID after SetGBufferForShadingModel(..) because the ShadingModel input might not be the same as the output SetGBufferForShadingModel( GBuffer, MaterialParameters, PixelMaterialInputs, Export.Coverage, // Opacity Export.BaseColor, Export.Metallic, Export.Specular, Export.Roughness, Export.Anisotropy, Export.SubsurfaceColor, Export.SubsurfaceProfileIDFloat, Dither, Export.ShadingModelID ); // If a material is marked as aniso on the CPU, but actually does not have anisotropy for the current pixel, remove it. if (Export.Anisotropy == 0) { RemoveAnisotropyFromSelectiveOutputMask(GBuffer.SelectiveOutputMask); } GBuffer.SpecularColor = ComputeF0(GBuffer.Specular, GBuffer.BaseColor, GBuffer.Metallic); GBuffer.DiffuseColor = GBuffer.BaseColor - GBuffer.BaseColor * GBuffer.Metallic; // Set custom data from Substrate export after SetGBufferForShadingModel since it access MaterialParameters to set specific data not available with Substrate GBuffer.CustomData = Export.CustomData; GBuffer.StoredBaseColor = GBuffer.BaseColor; GBuffer.StoredMetallic = GBuffer.Metallic; GBuffer.StoredSpecular = GBuffer.Specular; #if MATERIAL_SHADINGMODEL_EYE if( GBuffer.ShadingModelID == SHADINGMODELID_EYE ) { GBuffer.Metallic = 0.0; #if IRIS_NORMAL GBuffer.Specular = 0.25; #endif } #endif // Water currently takes the legacy path for forward shading, so we need to skip it here so we don't apply this term twice if (MATERIAL_SUBSTRATE_OPAQUE_PRECOMPUTED_LIGHTING && GBuffer.ShadingModelID != SHADINGMODELID_UNLIT && SUBSTRATE_INLINE_SINGLELAYERWATER == 0) { float3 InputBentNormal = MaterialParameters.WorldNormal; // Clear Coat Bottom Normal BRANCH if (GBuffer.ShadingModelID == SHADINGMODELID_CLEAR_COAT && CLEAR_COAT_BOTTOM_NORMAL) { const float2 oct1 = ((float2(GBuffer.CustomData.a, GBuffer.CustomData.z) * 4) - (512.0 / 255.0)) + UnitVectorToOctahedron(GBuffer.WorldNormal); InputBentNormal = OctahedronToUnitVector(oct1); } const FShadingOcclusion ShadingOcclusion = ApplyBentNormal(MaterialParameters.CameraVector, InputBentNormal, GetWorldBentNormalZero(MaterialParameters), GBuffer.Roughness, MaterialAO); float3 DiffuseDir = ShadingOcclusion.BentNormal; float3 DiffuseColorForIndirect = GBuffer.DiffuseColor; if (GBuffer.ShadingModelID == SHADINGMODELID_SUBSURFACE || GBuffer.ShadingModelID == SHADINGMODELID_PREINTEGRATED_SKIN || GBuffer.ShadingModelID == SHADINGMODELID_CLOTH) { DiffuseColorForIndirect += SubsurfaceColor; } if (GBuffer.ShadingModelID == SHADINGMODELID_HAIR) { #if USE_HAIR_COMPLEX_TRANSMITTANCE GBuffer.CustomData.a = 1.f / 255.f; #endif const float3 N = MaterialParameters.WorldNormal; const float3 V = MaterialParameters.CameraVector; DiffuseColorForIndirect = EvaluateEnvHair(GBuffer, V, N, DiffuseDir); } const bool bEvaluateBackface = GetShadingModelRequiresBackfaceLighting(GBuffer.ShadingModelID); GetPrecomputedIndirectLightingAndSkyLight(MaterialParameters, Interpolants, BasePassInterpolants, LightmapVTPageTableResult, bEvaluateBackface, DiffuseDir, VolumetricLightmapBrickTextureUVs, DiffuseIndirectLighting, SubsurfaceIndirectLighting, IndirectIrradiance); float IndirectOcclusion = 1.0f; float2 NearestResolvedDepthScreenUV = 0; float DirectionalLightShadow = 1.0f; float DirectionalLightCloudShadow = 1.0f; #if FORWARD_SHADING && (MATERIALBLENDING_SOLID || MATERIALBLENDING_MASKED) float2 NDC = MaterialParameters.ScreenPosition.xy / MaterialParameters.ScreenPosition.w; float2 ScreenUV = NDC * ResolvedView.ScreenPositionScaleBias.xy + ResolvedView.ScreenPositionScaleBias.wz; NearestResolvedDepthScreenUV = CalculateNearestResolvedDepthScreenUV(ScreenUV, MaterialParameters.ScreenPosition.w); IndirectOcclusion = GetIndirectOcclusion(NearestResolvedDepthScreenUV, HasDynamicIndirectShadowCasterRepresentation(GBuffer)); DiffuseIndirectLighting *= IndirectOcclusion; SubsurfaceIndirectLighting *= IndirectOcclusion; IndirectIrradiance *= IndirectOcclusion; #endif Color += (DiffuseIndirectLighting * DiffuseColorForIndirect + SubsurfaceIndirectLighting * SubsurfaceColor) * AOMultiBounce(GBuffer.BaseColor, ShadingOcclusion.DiffOcclusion); } #else // SUBSTRATE_GBUFFER_FORMAT==0 if (!bQuadShadingEnabled) { QuadPixelPos = PixelPos; } // Generate the Substrate material data to write out FSubstrateAddressing SubstrateAddressing = GetSubstratePixelDataByteOffset(PixelPos, uint2(ResolvedView.BufferSizeAndInvSize.xy), SubstrateStruct.MaxBytesPerPixel); FRWSubstrateMaterialContainer RWSubstrateMaterialContainer = InitialiseRWSubstrateMaterialContainer(SubstrateStruct.MaterialTextureArrayUAVWithoutRTs, QuadPixelWriteMask, QuadPixelPos); PackSubstrateOut( RWSubstrateMaterialContainer, SubstrateStruct.MaterialTextureArrayUAVWithoutRTs, Dither, Settings, SubstrateAddressing, SubstratePixelHeader, SubstrateData, MaterialParameters.CameraVector, WorldBentNormal0, bSubstrateSubsurfaceEnable, EmissiveLuminance, SSSData, TopLayerData, OpaqueRoughRefractionData #if MATERIAL_SUBSTRATE_OPAQUE_PRECOMPUTED_LIGHTING ,MaterialParameters ,Interpolants ,BasePassInterpolants ,LightmapVTPageTableResult ,VolumetricLightmapBrickTextureUVs ,ScatteredPrecomputedLuminance #endif ); #if MATERIAL_SUBSTRATE_OPAQUE_PRECOMPUTED_LIGHTING // Add ScatteredPrecomputedLuminance to DiffuseColor in order to handle correctly SSS diffuse with precomputed lighting. // Luminance added to Color and to DiffuseColor are disjoint (emissive luminance vs. scattered precomputed luminance) DiffuseColor = ScatteredPrecomputedLuminance; #endif // Write out MRT data #if SUBSTRATE_BASE_PASS_MRT_OUTPUT_COUNT != 3 #error Substrate SUBSTRATE_BASE_PASS_MRT_OUTPUT_COUNT has been update but not SubstrateOutput #endif Out.SubstrateOutput[0] = RWSubstrateMaterialContainer.MaterialRenderTargets[0]; Out.SubstrateOutput[1] = RWSubstrateMaterialContainer.MaterialRenderTargets[1]; Out.SubstrateOutput[2] = RWSubstrateMaterialContainer.MaterialRenderTargets[2]; Out.SubstrateTopLayerData = SubstratePackTopLayerData(TopLayerData); #if SUBSTRATE_OUTPUT_ROUGH_REFRACTION OpaqueRoughRefractionData.OpaqueRoughRefractionEnabled = true; // As long as we output to rough refraction, we want it to be enabled for the tiling process. if (QuadPixelWriteMask>0) { const float3 OpaqueRefractionData = SubstratePackOpaqueRoughRefractionData(OpaqueRoughRefractionData); WriteDataToBuffer(SubstrateStruct.OpaqueRoughRefractionTextureUAV, OpaqueRefractionData, PixelPos, QuadPixelWriteMask, QuadPixelPos); } #endif // Only write SSS data if needed BRANCH if(SubstrateSubSurfaceHeaderGetIsValid(SSSData.Header) && QuadPixelWriteMask>0) { // Subsurface header { SubstrateStoreSubsurfaceHeader(SubstrateStruct.MaterialTextureArrayUAVWithoutRTs, SubstrateStruct.FirstSliceStoringSubstrateSSSDataWithoutMRT, PixelPos, SSSData.Header.Bytes, QuadPixelWriteMask, QuadPixelPos); } // Subsurface data if (SubstrateSubSurfaceHeaderHasExtras(SSSData.Header)) { SubstrateStoreSubsurfaceExtras(SubstrateStruct.MaterialTextureArrayUAVWithoutRTs, SubstrateStruct.FirstSliceStoringSubstrateSSSDataWithoutMRT, PixelPos, SSSData.Extras.Bytes, QuadPixelWriteMask, QuadPixelPos); } } #endif // SUBSTRATE_GBUFFER_FORMAT==0 // Unlit view mode #if USE_DEVELOPMENT_SHADERS Color = lerp(Color, TopLayerData.UnlitViewBaseColor, View.UnlitViewmodeMask); EmissiveLuminance += OutOfBoundsMaskLuminance; #endif Color += EmissiveLuminance; } #endif // SUBSTRATE_OPAQUE_DEFERRED #if (SUBSTRATE_TRANSLUCENT_FORWARD || SUBSTRATE_FORWARD_SHADING) && !SUBSTRATE_INLINE_SINGLELAYERWATER && !SUBSTRATE_OPTIMIZED_UNLIT //FORWARD_SHADING if (SubstratePixelHeader.ClosureCount > 0) { float2 ScreenUV = ScreenPositionToBufferUV(MaterialParameters.ScreenPosition); #if defined(FORCE_FULLY_ROUGH) && FORCE_FULLY_ROUGH const bool bForceFullyRough = true; #else const bool bForceFullyRough = View.RenderingReflectionCaptureMask > 0; #endif FSubstrateIntegrationSettings Settings = InitSubstrateIntegrationSettings(bForceFullyRough, SubstrateStruct.bRoughDiffuse, SubstrateStruct.PeelLayersAboveDepth, SubstrateStruct.bRoughnessTracking); float3 Throughput = 1.0f; Color = SubstrateForwardLighting( EyeIndex, In.SvPosition, Settings, BasePassInterpolants, Interpolants, LightmapVTPageTableResult, VolumetricLightmapBrickTextureUVs, MaterialParameters, GBuffer.Depth, ScreenUV, SubstratePixelHeader, SubstrateData, DualBlendSurfaceTransmittancePreCoverage, DualBlendSurfaceCoverage); #if SUBSTRATE_TRANSLUCENT_MATERIAL DualBlendSurfaceLuminancePostCoverage = Color; Color = 0.0f; Opacity = 1.0f; // nullify following operation #elif SUBSTRATE_FORWARD_SHADING // Color unchanged for opaque materials Opacity = 1.0f; #else #error Unhandled Substrate forward shading mode #endif } #endif // SUBSTRATE_TRANSLUCENT_FORWARD || SUBSTRATE_FORWARD_SHADING #endif // SUBSTRATE_MATERIAL_EXPORT_EXECUTED #elif SUBSTRATE_ENABLED && SUBSTRATE_OPTIMIZED_UNLIT // Unlit BSDF goes through the SubstrateTree to support weighting operations. Technically, layering and mixing could also be supported. float3 UnlitSurfaceNormal = 0.0f; SubstratePixelHeader.SubstrateUpdateTreeUnlit( uint2(In.SvPosition.xy), MaterialParameters.CameraVector, SubstrateData, Color, DualBlendSurfaceCoverage, DualBlendSurfaceTransmittancePreCoverage, UnlitSurfaceNormal); #if ((SUBSTRATE_OPAQUE_DEFERRED || (SUBSTRATE_OPAQUE_MATERIAL && SUBSTRATE_FORWARD_SHADING))) && !SUBSTRATE_MATERIAL_EXPORT_FROM_TRANSLUCENT Opacity = 1.0f; #if SUBSTRATE_MATERIAL_EXPORT_TYPE == SUBSTRATE_MATERIAL_EXPORT_BASE_COLOR || SUBSTRATE_MATERIAL_EXPORT_TYPE == SUBSTRATE_MATERIAL_EXPORT_BASE_COLOR_POST_COVERAGE SubstrateMaterialExport = float4(0.0, 0.0, 0.0, 1.0); #elif SUBSTRATE_MATERIAL_EXPORT_TYPE == SUBSTRATE_MATERIAL_EXPORT_NORMAL SubstrateMaterialExport = float4(0.0, 0.0, 0.0, 1.0); #elif SUBSTRATE_MATERIAL_EXPORT_TYPE == SUBSTRATE_MATERIAL_EXPORT_EMISSIVE SubstrateMaterialExport = float4(Color, 1.0); #elif SUBSTRATE_MATERIAL_EXPORT_TYPE == SUBSTRATE_MATERIAL_EXPORT_TRANSMITTANCE SubstrateMaterialExport = float4(PixelMaterialInputs.OpacityMask.xxx, 1.0f); // when not masked, OpacityMask default to 1. #elif SUBSTRATE_MATERIAL_EXPORT_TYPE == SUBSTRATE_MATERIAL_EXPORT_MATERIAL_PREVIEW SubstrateMaterialExport = float4(PixelMaterialInputs.EmissiveColor, 1.0f); #endif #else // SUBSTRATE_TRANSLUCENT_FORWARD || SUBSTRATE_FORWARD_SHADING || SUBSTRATE_MATERIAL_EXPORT_FROM_TRANSLUCENT DualBlendSurfaceLuminancePostCoverage = Color; // DualBlendSurfaceTransmittancePreCoverage and DualBlendSurfaceCoverage were fetch during SubstrateUpdateTree Color = 0.0f; Opacity = 1.0f; #if SUBSTRATE_USES_CONVERSION_FROM_LEGACY #if SUBSTRATE_MATERIAL_EXPORT_TYPE == SUBSTRATE_MATERIAL_EXPORT_BASE_COLOR || SUBSTRATE_MATERIAL_EXPORT_TYPE == SUBSTRATE_MATERIAL_EXPORT_BASE_COLOR_POST_COVERAGE SubstrateMaterialExport = float4(0.0, 0.0, 0.0, 1.0); #elif SUBSTRATE_MATERIAL_EXPORT_TYPE == SUBSTRATE_MATERIAL_EXPORT_NORMAL SubstrateMaterialExport = float4(0.0, 0.0, 0.0, 1.0); #elif SUBSTRATE_MATERIAL_EXPORT_TYPE == SUBSTRATE_MATERIAL_EXPORT_EMISSIVE SubstrateMaterialExport = float4(DualBlendSurfaceLuminancePostCoverage, 1.0); #elif SUBSTRATE_MATERIAL_EXPORT_TYPE == SUBSTRATE_MATERIAL_EXPORT_TRANSMITTANCE #if SUBSTRATE_MATERIAL_EXPORT_LEGACY_BLEND_MODE == SUBSTRATE_MATERIAL_EXPORT_LEGACY_BLEND_MODULATE SubstrateMaterialExport = float4(DualBlendSurfaceLuminancePostCoverage, 1.0f); #else SubstrateMaterialExport = float4(DualBlendSurfaceLuminancePostCoverage + saturate(1.0 - DualBlendSurfaceCoverage.xxx), 1.0f); #endif #elif SUBSTRATE_MATERIAL_EXPORT_TYPE == SUBSTRATE_MATERIAL_EXPORT_MATERIAL_PREVIEW SubstrateMaterialExport = float4(PixelMaterialInputs.EmissiveColor, 1.0f); #endif #else // SUBSTRATE_USES_CONVERSION_FROM_LEGACY // The legacy unlit to lightmass conversion is weird and very specialized. #if SUBSTRATE_MATERIAL_EXPORT_TYPE == SUBSTRATE_MATERIAL_EXPORT_BASE_COLOR || SUBSTRATE_MATERIAL_EXPORT_TYPE == SUBSTRATE_MATERIAL_EXPORT_BASE_COLOR_POST_COVERAGE SubstrateMaterialExport = float4(0.0, 0.0, 0.0, 1.0); #elif SUBSTRATE_MATERIAL_EXPORT_TYPE == SUBSTRATE_MATERIAL_EXPORT_NORMAL SubstrateMaterialExport = float4(0.0, 0.0, 0.0, 1.0); #elif SUBSTRATE_MATERIAL_EXPORT_TYPE == SUBSTRATE_MATERIAL_EXPORT_EMISSIVE SubstrateMaterialExport = float4(DualBlendSurfaceLuminancePostCoverage, 1.0); #elif SUBSTRATE_MATERIAL_EXPORT_TYPE == SUBSTRATE_MATERIAL_EXPORT_TRANSMITTANCE SubstrateMaterialExport = float4(DualBlendSurfaceTransmittancePreCoverage * DualBlendSurfaceCoverage + (1.0 - DualBlendSurfaceCoverage), 1.0f); #elif SUBSTRATE_MATERIAL_EXPORT_TYPE == SUBSTRATE_MATERIAL_EXPORT_MATERIAL_PREVIEW SubstrateMaterialExport = float4(PixelMaterialInputs.EmissiveColor, 1.0f); #endif #endif // SUBSTRATE_USES_CONVERSION_FROM_LEGACY #endif #endif #if MATERIAL_DOMAIN_POSTPROCESS #if MATERIAL_OUTPUT_OPACITY_AS_ALPHA Out.MRT[0] = half4(Color, Opacity); #else Out.MRT[0] = half4(Color, 0); #endif Out.MRT[0] = RETURN_COLOR(Out.MRT[0]); // MATERIAL_SHADINGMODEL_THIN_TRANSLUCENT must come first because it also has MATERIALBLENDING_TRANSLUCENT defined #elif MATERIAL_WORKS_WITH_DUAL_SOURCE_COLOR_BLENDING // Add fog luminance according to surfacecoverage and reduce surface luminance according to fog coverage. float3 AdjustedDualBlendAdd = DualBlendSurfaceCoverage * Fogging.rgb + Fogging.a * DualBlendSurfaceLuminancePostCoverage; // Fade the surface color transmittance out to 1 according to the surface coverage, and take into account the fog coverage to the surface. float3 AdjustedDualBlendMul = lerp(1.0f, Fogging.a * DualBlendSurfaceTransmittancePreCoverage, DualBlendSurfaceCoverage); #if DUAL_SOURCE_COLOR_BLENDING_ENABLED // no RETURN_COLOR because these values are explicit multiplies and adds Out.MRT[0] = half4(AdjustedDualBlendAdd,0.0); Out.MRT[1] = half4(AdjustedDualBlendMul,1.0); #else // In the fallback case, we are blending with the mode float AdjustedAlpha = saturate(1-dot(AdjustedDualBlendMul,float3(1.0f,1.0f,1.0f)/3.0f)); Out.MRT[0] = half4(AdjustedDualBlendAdd,AdjustedAlpha); Out.MRT[0] = RETURN_COLOR(Out.MRT[0]); #endif #elif SUBSTRATE_TRANSLUCENT_MATERIAL #if SUBSTRATE_USE_PREMULTALPHA_OVERRIDE // AlphaComposite - Premultiplied alpha blending DualBlendSurfaceTransmittancePreCoverage= 0.0; DualBlendSurfaceCoverage = GetMaterialOpacity(PixelMaterialInputs); #endif // Additive surfaces should not add any fog color contribution. They should only be attenuated according to fog transmittance. // This must be enforced here since coverage can be used to weight the emissive color. #if SUBSTRATE_OPTIMIZED_UNLIT && MATERIALBLENDING_ADDITIVE Fogging.rgb = 0; #endif // Add fog luminance according to surfacecoverage and reduce surface luminance according to fog coverage. float3 AdjustedDualBlendAdd = DualBlendSurfaceCoverage * Fogging.rgb + Fogging.a * DualBlendSurfaceLuminancePostCoverage; // Fade the surface color transmittance out to 1 according to the surface coverage, and take into account the fog coverage to the surface. float3 AdjustedDualBlendMul = lerp(1.0f, Fogging.a * DualBlendSurfaceTransmittancePreCoverage, DualBlendSurfaceCoverage); #if SUBSTRATE_BLENDING_COLOREDTRANSMITTANCEONLY // RETURN_COLOR not needed with modulative blending half3 FoggedColor = lerp(float3(1, 1, 1), DualBlendSurfaceTransmittancePreCoverage, Fogging.aaa* DualBlendSurfaceCoverage); Out.MRT[0] = half4(FoggedColor, 1.0f); #elif SUBSTRATE_BLENDING_ALPHAHOLDOUT float AdjustedAlpha = saturate(1 - dot(AdjustedDualBlendMul, float3(1.0f, 1.0f, 1.0f) / 3.0f)); Out.MRT[0] = half4(0.0f.xxx, AdjustedAlpha); Out.MRT[0] = RETURN_COLOR(Out.MRT[0]); #else // Pre multipled alpha blending float AdjustedAlpha = saturate(1 - dot(AdjustedDualBlendMul, float3(1.0f, 1.0f, 1.0f) / 3.0f)); #if MATERIALBLENDING_ADDITIVE AdjustedAlpha = 0.0f; #endif // Pre multipled alpha blending Out.MRT[0] = half4(AdjustedDualBlendAdd, AdjustedAlpha); Out.MRT[0] = RETURN_COLOR(Out.MRT[0]); #endif #elif MATERIALBLENDING_ALPHAHOLDOUT // not implemented for holdout Out.MRT[0] = half4(Color * Fogging.a + Fogging.rgb * Opacity, Opacity); Out.MRT[0] = RETURN_COLOR(Out.MRT[0]); #elif MATERIALBLENDING_ALPHACOMPOSITE Out.MRT[0] = half4(Color * Fogging.a + Fogging.rgb * Opacity, Opacity); Out.MRT[0] = RETURN_COLOR(Out.MRT[0]); #elif MATERIALBLENDING_TRANSLUCENT Out.MRT[0] = half4(Color * Fogging.a + Fogging.rgb, Opacity); Out.MRT[0] = RETURN_COLOR(Out.MRT[0]); #elif MATERIALBLENDING_ADDITIVE Out.MRT[0] = half4(Color * Fogging.a * Opacity, 0.0f); Out.MRT[0] = RETURN_COLOR(Out.MRT[0]); #elif MATERIALBLENDING_MODULATE // RETURN_COLOR not needed with modulative blending half3 FoggedColor = lerp(float3(1, 1, 1), Color, Fogging.aaa * Fogging.aaa); Out.MRT[0] = half4(FoggedColor, Opacity); #else { FLightAccumulator LightAccumulator = (FLightAccumulator)0; // Apply vertex fog Color = Color * Fogging.a + Fogging.rgb; #if POST_PROCESS_SUBSURFACE // Apply vertex fog to diffuse color DiffuseColor = DiffuseColor * Fogging.a + Fogging.rgb; if (UseSubsurfaceProfile(GBuffer.ShadingModelID) && View.bSubsurfacePostprocessEnabled > 0 && View.bCheckerboardSubsurfaceProfileRendering > 0 ) { // Adjust for checkerboard. only apply non-diffuse lighting (including emissive) // to the specular component, otherwise lighting is applied twice Color *= !bChecker; } LightAccumulator_Add(LightAccumulator, Color + DiffuseColor, DiffuseColor, 1.0f, UseSubsurfaceProfile(GBuffer.ShadingModelID) || bSubstrateSubsurfaceEnable); #else LightAccumulator_Add(LightAccumulator, Color, 0, 1.0f, false); #endif Out.MRT[0] = RETURN_COLOR(LightAccumulator_GetResult(LightAccumulator)); #if !USES_GBUFFER // Without deferred shading the SSS pass will not be run to reset scene color alpha for opaque / masked to 0 // Scene color alpha is used by scene captures and planar reflections Out.MRT[0].a = 0; #endif } #endif #if USES_GBUFFER // -0.5 .. 0.5, could be optimzed as lower quality noise would be sufficient float QuantizationBias = PseudoRandom( MaterialParameters.SvPosition.xy ) - 0.5f; GBuffer.IndirectIrradiance = IndirectIrradiance; GBuffer.NormalDistribution = 0.0f; // this is the new encode, the older encode is the #else, keeping it around briefly until the new version is confirmed stable. #if 1 { // change this so that we can pack everything into the gbuffer, but leave this for now #if GBUFFER_HAS_DIFFUSE_SAMPLE_OCCLUSION GBuffer.GenericAO = float(GBuffer.DiffuseIndirectSampleOcclusion) * (1.0f / 255.0f); #elif ALLOW_STATIC_LIGHTING // No space for AO. Multiply IndirectIrradiance by AO instead of storing. GBuffer.GenericAO = EncodeIndirectIrradiance(GBuffer.IndirectIrradiance * GBuffer.GBufferAO) + QuantizationBias * (1.0 / 255.0); // Stationary sky light path #else GBuffer.GenericAO = GBuffer.GBufferAO; // Movable sky light path #endif EncodeGBufferToMRT(Out, GBuffer, QuantizationBias); if (GBuffer.ShadingModelID == SHADINGMODELID_UNLIT && (!SUBSTRATE_ENABLED || SUBSTRATE_GBUFFER_FORMAT==0)) // Do not touch what Substrate outputs with Format=1 { Out.MRT[1] = 0; SetGBufferForUnlit(Out.MRT[2]); Out.MRT[3] = 0; Out.MRT[GBUFFER_HAS_VELOCITY ? 5 : 4] = 0; Out.MRT[GBUFFER_HAS_VELOCITY ? 6 : 5] = 0; } #if SINGLE_LAYER_WATER_SEPARATED_MAIN_LIGHT // In deferred, we always output the directional light in a separated buffer. // This is used to apply distance field shadows or light function to the main directional light. // Substrate also writes it through MRT because this is faster than through UAV. #if SUBSTRATE_ENABLED && SUBSTRATE_INLINE_SINGLELAYERWATER #if SUBSTRATE_GBUFFER_FORMAT==1 Out.MRT[(GBUFFER_HAS_VELOCITY ? 2 : 1) + (GBUFFER_HAS_PRECSHADOWFACTOR ? 1 : 0)] = float4(SeparatedWaterMainDirLightLuminance * View.PreExposure, 1.0f); #else Out.MRT[(GBUFFER_HAS_VELOCITY ? 5 : 4)] = float4(SeparatedWaterMainDirLightLuminance * View.PreExposure, 1.0f); #endif #else if (GBuffer.ShadingModelID == SHADINGMODELID_SINGLELAYERWATER) { Out.MRT[(GBUFFER_HAS_VELOCITY ? 5 : 4)] = float4(SeparatedWaterMainDirLightLuminance * View.PreExposure, 1.0f); } #endif #endif Out.SGGX = 0.0f; #if NANITE_USE_ANALYTIC_SGGX && IS_NANITE_PASS && MATERIAL_SHADINGMODEL_TWOSIDED_FOLIAGE if (GBuffer.ShadingModelID == SHADINGMODELID_TWOSIDED_FOLIAGE) { GBuffer.NormalDistribution = MaterialParameters.NormalDistribution; Out.SGGX = float4(EncodeNormal(GBuffer.NormalDistribution), 1.0f); } #endif } #else { float4 OutGBufferA = 0; float4 OutGBufferB = 0; float4 OutGBufferC = 0; EncodeGBuffer(GBuffer, OutGBufferA, OutGBufferB, OutGBufferC, OutGBufferD, OutGBufferE, OutVelocity, QuantizationBias); Out.MRT[1] = OutGBufferA; Out.MRT[2] = OutGBufferB; Out.MRT[3] = OutGBufferC; #if GBUFFER_HAS_VELOCITY Out.MRT[4] = OutVelocity; #endif Out.MRT[GBUFFER_HAS_VELOCITY ? 5 : 4] = OutGBufferD; #if GBUFFER_HAS_PRECSHADOWFACTOR Out.MRT[GBUFFER_HAS_VELOCITY ? 6 : 5] = OutGBufferE; #endif } #endif #else // If not using the full gbuffer (forward shading) the velocity buffer can still be written to in the basepass. #if GBUFFER_HAS_VELOCITY && !DUAL_SOURCE_COLOR_BLENDING_ENABLED Out.MRT[1] = OutVelocity; #endif #endif if(bEditorWeightedZBuffering) { Out.MRT[0].a = 1; #if MATERIALBLENDING_MASKED // some material might have a opacity value Out.MRT[0].a = GetMaterialMaskInputRaw(PixelMaterialInputs); #endif #if EDITOR_ALPHA2COVERAGE != 0 // per MSAA sample if(View.NumSceneColorMSAASamples > 1) { Out.Coverage = In.Coverage & CustomAlpha2Coverage(Out.MRT[0]); } else { // no MSAA is handle like per pixel clip(Out.MRT[0].a - GetMaterialOpacityMaskClipValue()); } #else // per pixel clip(Out.MRT[0].a - GetMaterialOpacityMaskClipValue()); #endif } #if !MATERIALBLENDING_MODULATE && !SUBSTRATE_BLENDING_COLOREDTRANSMITTANCEONLY #if MATERIAL_IS_SKY // Dynamic capture exposure is 1 as of today. const float ViewPreExposure = View.RealTimeReflectionCapture>0.0f ? View.RealTimeReflectionCapturePreExposure : View.PreExposure; #else const float ViewPreExposure = View.PreExposure; #endif // We need to multiply pre-exposure by all components including A, otherwise the ratio of // diffuse to specular lighting will get messed up in the SSS pass. // RGB: Full color (Diffuse + Specular) // A: Diffuse Intensity, but only if we are not blending #if MATERIAL_DOMAIN_POSTPROCESS || MATERIAL_SHADINGMODEL_THIN_TRANSLUCENT || MATERIALBLENDING_ALPHAHOLDOUT || MATERIALBLENDING_ALPHACOMPOSITE || MATERIALBLENDING_TRANSLUCENT || MATERIALBLENDING_ADDITIVE Out.MRT[0].rgb *= ViewPreExposure; #else Out.MRT[0].rgba *= ViewPreExposure; #endif #endif // If support OIT, then remove blending contribution and insert OIT sample // Note: Out.MRT[0] has already view pre-exposition applied #if OIT_ENABLED if (TranslucentBasePass.OIT.bOITEnable) { const float OpacityThreshold = 10e-4f; #if MATERIAL_WORKS_WITH_DUAL_SOURCE_COLOR_BLENDING { #if !SUBSTRATE_ENABLED float3 AdjustedDualBlendAdd = Out.MRT[0]; float3 AdjustedDualBlendMul = Out.MRT[1]; #endif // Add early out threshold? AddOITSample(uint2(In.SvPosition.xy), AdjustedDualBlendAdd, AdjustedDualBlendMul, MaterialParameters.ScreenPosition.w); Out.MRT[0] = half4(0, 0, 0, 0); Out.MRT[1] = half4(1, 1, 1, 1); } #elif SUBSTRATE_TRANSLUCENT_MATERIAL && !MATERIAL_DOMAIN_POSTPROCESS { #if SUBSTRATE_BLENDING_COLOREDTRANSMITTANCEONLY AddOITSample(uint2(In.SvPosition.xy), float3(0, 0, 0), FoggedColor, MaterialParameters.ScreenPosition.w); Out.MRT[0] = half4(1, 1, 1, 1); Out.MRT[1] = half4(0, 0, 0, 0); #else AddOITSample(uint2(In.SvPosition.xy), AdjustedDualBlendAdd, AdjustedDualBlendMul, MaterialParameters.ScreenPosition.w); Out.MRT[0] = half4(0, 0, 0, 0); Out.MRT[1] = half4(1, 1, 1, 1); #endif } #else { float3 WriteColor = Out.MRT[0].rgb; #if MATERIALBLENDING_ADDITIVE // NOP #elif MATERIALBLENDING_ALPHACOMPOSITE || MATERIALBLENDING_ALPHAHOLDOUT // Not clear what should be done in this case. #elif MATERIALBLENDING_TRANSLUCENT WriteColor *= Opacity; // WriteColor is premultiplied alpha color #else #error OIT is not support for this blend mode #endif if (Opacity > OpacityThreshold) { AddOITSample(uint2(In.SvPosition.xy), WriteColor, 1.f - Opacity, MaterialParameters.ScreenPosition.w); } Out.MRT[0] = half4(0, 0, 0, 0); } #endif } #endif // OIT_ENABLED Out.MRT[0].xyz = min(Out.MRT[0].xyz, View.MaterialMaxEmissiveValue.xxx); #if MATERIAL_VIRTUALTEXTURE_FEEDBACK || LIGHTMAP_VT_ENABLED #if OUTPUT_PIXEL_DEPTH_OFFSET // When in deferred, opaque materials with pixel depth offset must execute a custom depth test in order to avoid conflicting UAV writes. if (ManualDepthTestEqual(In.SvPosition, Out.Depth)) #endif { FinalizeVirtualTextureFeedback( MaterialParameters.VirtualTextureFeedback, MaterialParameters.SvPosition, View.VTFeedbackBuffer, VISUALIZE ); } #endif #if SUBSTRATE_MATERIAL_EXPORT_EXECUTED Out.MRT[0] = SubstrateMaterialExport; #endif #if SUPPORT_MATERIAL_PRIMITIVE_ALPHA_HOLDOUT //Calculate IoR for translucent material with ior and update holdout property #if (MATERIALBLENDING_TRANSLUCENT || SUBSTRATE_TRANSLUCENT_MATERIAL) && (REFRACTION_USE_INDEX_OF_REFRACTION || REFRACTION_USE_INDEX_OF_REFRACTION_FROM_F0) #if REFRACTION_USE_INDEX_OF_REFRACTION FMaterialRefractionData RefractionData = GetMaterialRefraction(PixelMaterialInputs); float MaterialIOR = GetMaterialRefractionIOR(RefractionData); #else // REFRACTION_USE_INDEX_OF_REFRACTION_FROM_F0 float MaterialIOR = DielectricF0RGBToIor(ComputeF0(Specular, BaseColor, Metallic)); #endif // When material IOR is active and not 1.0f, it is fully opaque and match path tracing. #if SUBSTRATE_TRANSLUCENT_MATERIAL #if !MATERIAL_SHADINGMODEL_THIN_TRANSLUCENT && !SUBSTRATE_BLENDING_ALPHAHOLDOUT float DualBlendSurfaceCoverageMix = 1.0f; DualBlendSurfaceCoverage = select(MaterialIOR != 0.0 && MaterialIOR != 1.0f, DualBlendSurfaceCoverageMix, DualBlendSurfaceCoverage); #endif #elif MATERIALBLENDING_TRANSLUCENT float OpacityMix = 1.0f; Opacity = select(MaterialIOR != 0.0 && MaterialIOR != 1.0f, OpacityMix, Opacity); #endif #endif // Only include the holdout logic if the Renderer is forwarding its alpha channel to post-processing if (bIsHoldout) { // Discard this pixel so that nothing gets written to the G-Buffers and alpha is kept as its default value (background) #if MATERIALBLENDING_SOLID || MATERIALBLENDING_MASKED // This catches the common case as well as handles cases where Opacity has a different meaning, such as for Subsurface materials Out.MRT[0] = half4(0.0, 0.0, 0.0, 1.0); #elif MATERIALBLENDING_MODULATE Out.MRT[0] = half4(0.0, 0.0, 0.0, Opacity); // Alternative method. Keep MRT[0] as it is to get a closer look to path tracing: // Out.MRT[0] = half4(FoggedColor, Opacity); // MATERIALBLENDING_MODULATE comments in the holdout pass. #elif SUBSTRATE_TRANSLUCENT_MATERIAL #if SUBSTRATE_BLENDING_ALPHAHOLDOUT //This is not the translucent holdout pass, do not reset Out.MRT[0] so holdout can accumulate color contribution. #elif SUBSTRATE_BLENDING_TRANSLUCENT_COLOREDTRANSMITTANCE Out.MRT[0] = half4(0.0, 0.0, 0.0, DualBlendSurfaceCoverage); #elif SUBSTRATE_BLENDING_TRANSLUCENT_GREYTRANSMITTANCE Out.MRT[0] = half4(0.0, 0.0, 0.0, DualBlendSurfaceCoverage); #endif #else #if MATERIAL_SHADINGMODEL_THIN_TRANSLUCENT Out.MRT[0] = half4(0.0, 0.0, 0.0, DualBlendSurfaceCoverage); #else // TODO: Not all translucent cases get the right alpha (compared to the path traced reference) Out.MRT[0] = half4(0.0, 0.0, 0.0, Opacity); #endif #endif #if USES_GBUFFER Out.MRT[1] = 0.0; Out.MRT[2] = 0.0; Out.MRT[3] = 0.0; #endif } #if MATERIALBLENDING_ANY_TRANSLUCENT || MATERIALBLENDING_ALPHACOMPOSITE || MATERIALBLENDING_ALPHAHOLDOUT // If this is translucency holdout pass, calculate the background visibility and path throughput. if (bIsTranslucentHoldoutPass && ResolvedView.bPrimitiveAlphaHoldoutEnabled) { // Default behavior is to preserve the destination alpha. half BackgroundVisibilityAdd = 0.0f; half PathThroughputMul = 1.0f; half FogPathThroughput = Fogging.a; half PrimitiveCoverageForFog = 0.0f; #if SUBSTRATE_TRANSLUCENT_MATERIAL #if SUBSTRATE_BLENDING_TRANSLUCENT_GREYTRANSMITTANCE BackgroundVisibilityAdd = bIsHoldout ? DualBlendSurfaceCoverage : 0; PathThroughputMul = 1 - DualBlendSurfaceCoverage; PrimitiveCoverageForFog = DualBlendSurfaceCoverage; #elif SUBSTRATE_BLENDING_TRANSLUCENT_COLOREDTRANSMITTANCE BackgroundVisibilityAdd = bIsHoldout ? DualBlendSurfaceCoverage : 0; PathThroughputMul = 1 - DualBlendSurfaceCoverage; PrimitiveCoverageForFog = DualBlendSurfaceCoverage; #elif SUBSTRATE_BLENDING_COLOREDTRANSMITTANCEONLY // TODO #elif MATERIALBLENDING_ALPHAHOLDOUT //alpha holdout should always contribute to the background visibility. BackgroundVisibilityAdd = 1 - AdjustedAlpha; PathThroughputMul = AdjustedAlpha; PrimitiveCoverageForFog = 1 - AdjustedAlpha; #endif #else #if MATERIAL_SHADINGMODEL_THIN_TRANSLUCENT //thin translucent shading model uses surface coverage as opacity. BackgroundVisibilityAdd = bIsHoldout ? DualBlendSurfaceCoverage : 0; PathThroughputMul = 1 - DualBlendSurfaceCoverage; PrimitiveCoverageForFog = DualBlendSurfaceCoverage; #elif MATERIALBLENDING_ALPHAHOLDOUT //alpha holdout should always contribute to the background visibility. BackgroundVisibilityAdd = Opacity; PathThroughputMul = (1 - Opacity); PrimitiveCoverageForFog = Opacity; #elif MATERIALBLENDING_TRANSLUCENT // Use Opacity as it is. BackgroundVisibilityAdd = bIsHoldout ? Opacity : 0; PathThroughputMul = 1 - Opacity; PrimitiveCoverageForFog = Opacity; #endif #endif #if MATERIALBLENDING_ADDITIVE // Not affecting alpha BackgroundVisibilityAdd = 0.0f; PathThroughputMul = 1.0f; PrimitiveCoverageForFog = 0.0f; #elif MATERIALBLENDING_MODULATE FogPathThroughput = Fogging.a * Fogging.a; // Match rendering pass BackgroundVisibilityAdd = bIsHoldout ? Opacity : 0; PathThroughputMul = (1 - Opacity); PrimitiveCoverageForFog = Opacity; //--------------------------------------------------------------------- // Another solution: use fogged color to calcualte throughput and background visibility // C = C * L + C * (1-L). // BackgroundVisibilityAdd = bIsHoldout ? (1-Luminance(FoggedColor)) : 0; // PathThroughputMul = Luminance(FoggedColor); // Issue: Need to fix modulate layer stacking does not match patch tracing. // Otherwise, we can only have one modulate in a scene that can be holdout as well. #endif // Fog holdout parameters const bool bIsExponentialFogHoldout = IsExponentialFogHoldout(View.EnvironmentComponentsFlags); half FogBackgroundVisibilityAdd = bIsExponentialFogHoldout ? (PrimitiveCoverageForFog * (1 - FogPathThroughput)) : 0; // Render far to close logic // Holdout = Holdout * PrimitivePathThroughput + (FogHoldout * PrimCoverage + HoldoutPrimCoverage * FogPathThroughput); Out.MRT[0].xyz = FogBackgroundVisibilityAdd + BackgroundVisibilityAdd * FogPathThroughput; Out.MRT[0].w = PathThroughputMul; } #endif #endif
```

<a id="sym-918372"></a>

## ComputeVolumeUVs

Shaders/Private/BasePassVertexShader.usf, строка 154 · prototype

```
ComputeVolumeUVs(WorldPositionForVertexLightingTranslated,LightingPositionOffset,InnerVolumeUVs,OuterVolumeUVs,FinalLerpFactor)
```

Вхождение вызова · строки 154–154

```
154 В теле другой функции вызывается ComputeVolumeUVs(WorldPositionForVertexLightingTranslated, LightingPositionOffset, InnerVolumeUVs, OuterVolumeUVs, FinalLerpFactor). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-918373"></a>

## ComputeVolumeUVs

Shaders/Private/BasePassVertexShader.usf, строка 175 · prototype

```
ComputeVolumeUVs(WorldPositionForVertexLightingTranslated,LightingPositionOffset,InnerVolumeUVs,OuterVolumeUVs,FinalLerpFactor)
```

Вхождение вызова · строки 175–175

```
175 В теле другой функции вызывается ComputeVolumeUVs(WorldPositionForVertexLightingTranslated, LightingPositionOffset, InnerVolumeUVs, OuterVolumeUVs, FinalLerpFactor). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-918374"></a>

## MESH_SHADER_TRIANGLE_ATTRIBUTES

Shaders/Private/BasePassVertexShader.usf, строка 277 · function

```
MESH_SHADER_TRIANGLE_ATTRIBUTES(BASEPASS_MESH_SHADER_TG_SIZE)
```

Границы Ctags · строки 277–328

```
285 Объявляет — uint LaneVertIndex = 0;
287 Объявляет — FVertexFactoryMeshShaderIntermediates MSIntermediates;
288 Записывает в MSIntermediates значение VertexFactoryMeshShaderGetIntermediates(GroupThreadID, GroupID)
290 Вызывает VertexFactoryDedupMeshShaderVertIndexes(MSIntermediates, GroupThreadID, LaneVertIndex)
292 Объявляет — uint UniqueVertexCount;
293 Объявляет — uint TriangleCount;
294 Вызывает VertexFactoryGetMeshShaderOutputCount(MSIntermediates, UniqueVertexCount, TriangleCount)
296 Вызывает SetMeshOutputCounts(UniqueVertexCount, TriangleCount)
298 Вложенное определение — BRANCH
```

<a id="sym-918375"></a>

## TDefaultCompare::Compare

Shaders/Private/BinarySearch.ush, строка 8 · function

```
int TDefaultCompare::Compare(T a,T b)
```

AST · строки 8–11

```
10 Возвращает int(a > b) - int(a < b)
```

<a id="sym-918376"></a>

## LowerBound

Shaders/Private/BinarySearch.ush, строка 17 · function

```
T LowerBound(TBuffer SearchBuffer,uint BufferOffset,uint BufferCount,T Key)
```

AST · строки 17–37

```
19 Объявляет — TCompare Comp = (TCompare)0;
20 Объявляет — uint Lo = BufferOffset;
21 Объявляет — uint Hi = BufferOffset + BufferCount;
23 Цикл с условием — while (Lo < Hi)
25   Объявляет — const uint Mid = Lo + ((Hi - Lo) >> 1u);
26   Если (Comp.Compare(SearchBuffer[Mid], Key) < 0)
28     Записывает в Lo значение Mid + 1u
30   Иначе
32     Записывает в Hi значение Mid
36 Возвращает Lo
```

<a id="sym-918377"></a>

## BinarySearch

Shaders/Private/BinarySearch.ush, строка 41 · function

```
bool BinarySearch(TBuffer SearchBuffer,uint BufferOffset,uint BufferCount,T Key,inout uint OutIndex)
```

AST · строки 41–50

```
43 Если (BufferCount == 0)
45   Возвращает false
47 Объявляет — const uint EndIndex = BufferOffset + BufferCount;
48 Записывает в OutIndex значение LowerBound<TBuffer, T, TCompare>(SearchBuffer, BufferOffset, BufferCount, Key)
49 Возвращает OutIndex < EndIndex && SearchBuffer[OutIndex] == Key
```

<a id="sym-918378"></a>

## BinarySearch

Shaders/Private/BinarySearch.ush, строка 53 · function

```
bool BinarySearch(TBuffer SearchBuffer,uint BufferOffset,uint BufferCount,T Key)
```

AST · строки 53–57

```
55 Объявляет — uint Index;
56 Возвращает BinarySearch<TBuffer, T, TCompare>(SearchBuffer, BufferOffset, BufferCount, Key, Index)
```

<a id="sym-918379"></a>

## BinarySearch

Shaders/Private/BinarySearch.ush, строка 60 · function

```
bool BinarySearch(TBuffer SearchBuffer,uint BufferOffset,uint BufferCount,T Key,inout uint OutIndex)
```

AST · строки 60–63

```
62 Возвращает BinarySearch< TBuffer, T, TDefaultCompare<T> >(SearchBuffer, BufferOffset, BufferCount, Key, OutIndex)
```

<a id="sym-918380"></a>

## BinarySearch

Shaders/Private/BinarySearch.ush, строка 66 · function

```
bool BinarySearch(TBuffer SearchBuffer,uint BufferOffset,uint BufferCount,T Key)
```

AST · строки 66–70

```
68 Объявляет — uint Index;
69 Возвращает BinarySearch<TBuffer, T>(SearchBuffer, BufferOffset, BufferCount, Key, Index)
```

<a id="sym-918381"></a>

## UnpackToUint3

Shaders/Private/BitPacking.ush, строка 5 · function

```
uint3 UnpackToUint3(uint Value,uint3 NumComponentBits)
```

AST · строки 5–10

```
7 Возвращает uint3(BitFieldExtractU32(Value, NumComponentBits.x, 0), BitFieldExtractU32(Value, NumComponentBits.y, NumComponentBits.x), BitFieldExtractU32(Value, NumComponentBits.z, NumComponentBits.x + NumComponentBits.y))
```

<a id="sym-918382"></a>

## UnpackToUint4

Shaders/Private/BitPacking.ush, строка 12 · function

```
uint4 UnpackToUint4(uint Value,uint4 NumComponentBits)
```

AST · строки 12–18

```
14 Возвращает uint4(BitFieldExtractU32(Value, NumComponentBits.x, 0), BitFieldExtractU32(Value, NumComponentBits.y, NumComponentBits.x), BitFieldExtractU32(Value, NumComponentBits.z, NumComponentBits.x + NumComponentBits.y), BitFieldExtractU32(Value, NumComponentBits.w, NumComponentBits.x + NumComponentBits.y + NumComponentBits.z))
```

<a id="sym-918383"></a>

## UnpackToFloat3

Shaders/Private/BitPacking.ush, строка 20 · function

```
float3 UnpackToFloat3(uint Value,uint3 NumComponentBits)
```

AST · строки 20–26

```
22 Вызывает checkSlow(NumComponentBits.x + NumComponentBits.y + NumComponentBits.z <= 32u)
23 Возвращает float3(BitFieldExtractFloat(Value, NumComponentBits.x, 0), BitFieldExtractFloat(Value, NumComponentBits.y, NumComponentBits.x), BitFieldExtractFloat(Value, NumComponentBits.z, NumComponentBits.x + NumComponentBits.y))
```

<a id="sym-918384"></a>

## UnpackToFloat3

Shaders/Private/BitPacking.ush, строка 28 · function

```
float3 UnpackToFloat3(uint Value,uint BitsPerElement)
```

AST · строки 28–31

```
30 Возвращает UnpackToFloat3(Value, uint3(BitsPerElement, BitsPerElement, BitsPerElement))
```

<a id="sym-918385"></a>

## FloatToUIntScaled

Shaders/Private/BitPacking.ush, строка 33 · function

```
uint FloatToUIntScaled(float Value,float Scale)
```

AST · строки 33–36

```
35 Возвращает (uint)floor(Value * Scale + 0.5f)
```

<a id="sym-918386"></a>

## Pack_Float4_To_R10G10B10A2_UNORM

Shaders/Private/BitPacking.ush, строка 38 · function

```
uint Pack_Float4_To_R10G10B10A2_UNORM(float4 Unpacked)
```

AST · строки 38–46

```
40 Объявляет — const float4 UnpackedClamped = saturate(Unpacked);
41 Объявляет — uint Packed = ((FloatToUIntScaled(UnpackedClamped.x, 1023)) | (FloatToUIntScaled(UnpackedClamped.y, 1023) << 10) | (FloatToUIntScaled(UnpackedClamped.z, 1023) << 20) | (FloatToUIntScaled(UnpackedClamped.w, 3) << 30));
45 Возвращает Packed
```

<a id="sym-918387"></a>

## Unpack_R10G10B10A2_UNORM_To_Float4

Shaders/Private/BitPacking.ush, строка 48 · function

```
float4 Unpack_R10G10B10A2_UNORM_To_Float4(uint Packed)
```

AST · строки 48–56

```
50 Объявляет — float4 Unpacked;
51 Записывает в Unpacked.x значение (float)(((Packed ) & 0x000003FF)) / 1023
52 Записывает в Unpacked.y значение (float)(((Packed >> 10) & 0x000003FF)) / 1023
53 Записывает в Unpacked.z значение (float)(((Packed >> 20) & 0x000003FF)) / 1023
54 Записывает в Unpacked.w значение (float)(((Packed >> 30) & 0x00000003)) / 3
55 Возвращает Unpacked
```

<a id="sym-918388"></a>

## PackNormToUintFloor

Shaders/Private/BitPacking.ush, строка 61 · function

```
uint PackNormToUintFloor(float FloatNorm,uint BitsPerElement)
```

AST · строки 61–64

```
63 Возвращает uint(floor(FloatNorm * float((1u << BitsPerElement) - 1u)))
```

<a id="sym-918389"></a>

## PackNormToUintCeil

Shaders/Private/BitPacking.ush, строка 69 · function

```
uint PackNormToUintCeil(float FloatNorm,uint BitsPerElement)
```

AST · строки 69–72

```
71 Возвращает uint(ceil(FloatNorm * float((1u << BitsPerElement) - 1u)))
```

<a id="sym-918390"></a>

## PackToUint

Shaders/Private/BitPacking.ush, строка 77 · function

```
uint PackToUint(uint3 Packed3,uint3 NumComponentBits)
```

AST · строки 77–81

```
79 Вызывает checkSlow(NumComponentBits.x + NumComponentBits.y + NumComponentBits.z <= 32u)
80 Возвращает Packed3.x | (Packed3.y << NumComponentBits.x) | (Packed3.z << (NumComponentBits.x + NumComponentBits.y))
```

<a id="sym-918391"></a>

## PackNormToUintFloor

Shaders/Private/BitPacking.ush, строка 86 · function

```
uint PackNormToUintFloor(float3 FloatNorm,uint3 NumComponentBits)
```

AST · строки 86–95

```
88 Возвращает PackToUint( uint3( PackNormToUintFloor(FloatNorm.x, NumComponentBits.x), PackNormToUintFloor(FloatNorm.y, NumComponentBits.y), PackNormToUintFloor(FloatNorm.z, NumComponentBits.z) ), NumComponentBits)
```

<a id="sym-918392"></a>

## PackNormToUintFloor

Shaders/Private/BitPacking.ush, строка 97 · function

```
uint PackNormToUintFloor(float3 FloatNorm,uint BitsPerElement)
```

AST · строки 97–100

```
99 Возвращает PackNormToUintFloor(FloatNorm, uint3(BitsPerElement, BitsPerElement, BitsPerElement))
```

<a id="sym-918393"></a>

## PackNormToUintCeil

Shaders/Private/BitPacking.ush, строка 105 · function

```
uint PackNormToUintCeil(float3 FloatNorm,uint3 NumComponentBits)
```

AST · строки 105–114

```
107 Возвращает PackToUint( uint3( PackNormToUintCeil(FloatNorm.x, NumComponentBits.x), PackNormToUintCeil(FloatNorm.y, NumComponentBits.y), PackNormToUintCeil(FloatNorm.z, NumComponentBits.z) ), NumComponentBits)
```

<a id="sym-918394"></a>

## PackNormToUintCeil

Shaders/Private/BitPacking.ush, строка 116 · function

```
uint PackNormToUintCeil(float3 FloatNorm,uint BitsPerElement)
```

AST · строки 116–119

```
118 Возвращает PackNormToUintCeil(FloatNorm, uint3(BitsPerElement,BitsPerElement,BitsPerElement))
```

<a id="sym-918395"></a>

## BitStreamReader_Create_Aligned

Shaders/Private/BitPacking.ush, строка 135 · function

```
FBitStreamReaderState BitStreamReader_Create_Aligned(uint AlignedByteAddress,uint BitOffset,uint CompileTimeMaxRemainingBits)
```

AST · строки 135–150

```
137 Объявляет — FBitStreamReaderState State;
139 Записывает в State.AlignedByteAddress значение AlignedByteAddress
140 Записывает в State.BitOffsetFromAddress значение BitOffset
142 Записывает в State.BufferBits значение 0
143 Записывает в State.BufferOffset значение 0
145 Записывает в State.CompileTimeMinBufferBits значение 0
146 Записывает в State.CompileTimeMinDwordBits значение 0
147 Записывает в State.CompileTimeMaxRemainingBits значение CompileTimeMaxRemainingBits
149 Возвращает State
```

<a id="sym-918396"></a>

## BitStreamReader_Create

Shaders/Private/BitPacking.ush, строка 152 · function

```
FBitStreamReaderState BitStreamReader_Create(uint ByteAddress,uint BitOffset,uint CompileTimeMaxRemainingBits)
```

AST · строки 152–157

```
154 Объявляет — uint AlignedByteAddress = ByteAddress & ~3u;
155 Обновляет BitOffset операцией += с (ByteAddress & 3u) << 3
156 Возвращает BitStreamReader_Create_Aligned(AlignedByteAddress, BitOffset, CompileTimeMaxRemainingBits)
```

<a id="sym-918397"></a>

## PutBits

Shaders/Private/BitPacking.ush, строка 172 · function

```
void PutBits(RWByteAddressBuffer Output,uint AlignedBaseAddress,uint BitOffset,uint Value,uint NumBits)
```

AST · строки 172–192

```
174 Объявляет — uint BitOffsetInDword = (BitOffset & 31u);
176 Объявляет — uint Bits = Value << BitOffsetInDword;
177 Объявляет — uint Address = AlignedBaseAddress + ((BitOffset >> 5) << 2);
178 Объявляет — uint EndBitPos = BitOffsetInDword + NumBits;
180 Если (EndBitPos >= 32)
182   Объявляет — uint Mask = 0xFFFFFFFFu << (EndBitPos & 31u);
183   Вызывает Output.InterlockedAnd(Address + 4, Mask)
184   Вызывает Output.InterlockedOr(Address + 4, Value >> (32 - BitOffsetInDword))
188 Объявляет — uint Mask = ~BitFieldMaskU32(NumBits, BitOffset);
189 Вызывает Output.InterlockedAnd(Address, Mask)
190 Вызывает Output.InterlockedOr(Address, Value << BitOffsetInDword)
```

<a id="sym-918398"></a>

## BitStreamWriter_Create_Aligned

Shaders/Private/BitPacking.ush, строка 205 · function

```
FBitStreamWriterState BitStreamWriter_Create_Aligned(uint AlignedBaseAddressInBytes,uint BitOffset)
```

AST · строки 205–219

```
207 Объявляет — FBitStreamWriterState State;
209 Записывает в State.StartAlignedByteAddress значение AlignedBaseAddressInBytes + ((BitOffset >> 5) << 2)
210 Обновляет BitOffset операцией &= с 31u
211 Записывает в State.StartBitOffset значение BitOffset
212 Записывает в State.StartBufferBits значение 0
214 Записывает в State.NextAlignedByteAddress значение State.StartAlignedByteAddress + 4u
215 Записывает в State.BitOffset значение BitOffset
216 Записывает в State.BufferBits значение 0
218 Возвращает State
```

<a id="sym-918399"></a>

## BitStreamWriter_Writer

Shaders/Private/BitPacking.ush, строка 221 · function

```
void BitStreamWriter_Writer(RWByteAddressBuffer Output,inout FBitStreamWriterState State,uint Value,int NumBits,int CompileTimeMaxBits)
```

AST · строки 221–245

```
223 Объявляет — const uint Tmp = Value << (State.BitOffset & 31u);
225 Если (State.BitOffset >= 32)
226   Обновляет State.BufferBits операцией |= с Tmp
227 Иначе
228   Обновляет State.StartBufferBits операцией |= с Tmp
230 Объявляет — const uint NextBitOffset = State.BitOffset + NumBits;
233 Если ((State.BitOffset ^ NextBitOffset) >= 32)
236   Если (State.BitOffset >= 32)
238     Вызывает Output.Store(State.NextAlignedByteAddress, State.BufferBits)
239     Обновляет State.NextAlignedByteAddress операцией += с 4
241   Записывает в State.BufferBits значение (CompileTimeMaxBits < 32 || (State.BitOffset & 31)) ? (Value >> ((32u - State.BitOffset) & 31u)) : 0u
244 Записывает в State.BitOffset значение NextBitOffset
```

<a id="sym-918400"></a>

## BitStreamWriter_Flush

Shaders/Private/BitPacking.ush, строка 247 · function

```
void BitStreamWriter_Flush(RWByteAddressBuffer Output,inout FBitStreamWriterState State)
```

AST · строки 247–263

```
250 Объявляет — const uint NumBits = State.BitOffset - State.StartBitOffset;
251 Объявляет — uint StartMask = NumBits >= 32 ? 0xFFFFFFFFu : BitFieldMaskU32(NumBits, 0);
253 Обновляет StartMask операцией <<= с State.StartBitOffset
254 Вызывает Output.InterlockedAnd(State.StartAlignedByteAddress, ~StartMask)
255 Вызывает Output.InterlockedOr(State.StartAlignedByteAddress, State.StartBufferBits)
257 Если (State.BitOffset > 32)
259   Объявляет — const uint Mask = BitFieldMaskU32(State.BitOffset & 31u, 0);
260   Вызывает Output.InterlockedAnd(State.NextAlignedByteAddress, ~Mask)
261   Вызывает Output.InterlockedOr(State.NextAlignedByteAddress, State.BufferBits)
```

<a id="sym-918401"></a>

## ReadBits

Shaders/Private/BitPacking.ush, строка 267 · function

```
uint ReadBits(uint4 Data,inout uint Position,uint NumBits)
```

AST · строки 267–282

```
269 Объявляет — uint DwordIndex = Position >> 5;
270 Объявляет — uint BitIndex = Position & 31;
272 Объявляет — uint Value = Data[DwordIndex] >> BitIndex;
273 Если (BitIndex + NumBits > 32)
275   Обновляет Value операцией |= с Data[DwordIndex + 1] << (32 - BitIndex)
278 Обновляет Position операцией += с NumBits
280 Объявляет — uint Mask = NumBits < 32 ? ((1u << NumBits) - 1u) : 0xFFFFFFFFu;
281 Возвращает Value & Mask
```

<a id="sym-918402"></a>

## WriteBits

Shaders/Private/BitPacking.ush, строка 284 · function

```
void WriteBits(inout uint4 Data,inout uint Position,uint Value,uint NumBits)
```

AST · строки 284–296

```
286 Объявляет — uint DwordIndex = Position >> 5;
287 Объявляет — uint BitIndex = Position & 31;
289 Обновляет Data[DwordIndex] операцией |= с Value << BitIndex
290 Если (BitIndex + NumBits > 32)
292   Обновляет Data[DwordIndex + 1] операцией |= с Value >> (32 - BitIndex)
295 Обновляет Position операцией += с NumBits
```

<a id="sym-918403"></a>

## CONCAT

Shaders/Private/BitStreamReaderImplementation.ush, строка 25 · function

```
uint CONCAT(BitStreamReader_Read_,TYPE_SUFFIX)
```

AST · строки 25–78

```
28 Если (CompileTimeMaxBits > State.CompileTimeMinBufferBits)
33   Обновляет State.BitOffsetFromAddress операцией += с State.BufferOffset
34   Объявляет — uint Address = State.AlignedByteAddress + ((State.BitOffsetFromAddress >> 5) << 2);
36   Объявляет — uint4 Data = InputBuffer.Load4(Address);
39   Записывает в State.BufferBits.x значение BitAlignU32(Data.y, Data.x, State.BitOffsetFromAddress)
40   Если (State.CompileTimeMaxRemainingBits > 32)
40     Записывает в State.BufferBits.y значение BitAlignU32(Data.z, Data.y, State.BitOffsetFromAddress)
41   Если (State.CompileTimeMaxRemainingBits > 64)
41     Записывает в State.BufferBits.z значение BitAlignU32(Data.w, Data.z, State.BitOffsetFromAddress)
42   Если (State.CompileTimeMaxRemainingBits > 96)
42     Записывает в State.BufferBits.w значение BitAlignU32(0, Data.w, State.BitOffsetFromAddress)
44   Записывает в State.BufferOffset значение 0
46   Записывает в State.CompileTimeMinDwordBits значение min(32, State.CompileTimeMaxRemainingBits)
47   Записывает в State.CompileTimeMinBufferBits значение min(97, State.CompileTimeMaxRemainingBits)
49 Иначе
49   Если (CompileTimeMaxBits > State.CompileTimeMinDwordBits)
52     Обновляет State.BitOffsetFromAddress операцией += с State.BufferOffset
57     Объявляет — const bool bOffset32 = State.CompileTimeMinDwordBits == 0 && State.BufferOffset == 32;
59     Записывает в State.BufferBits.x значение bOffset32 ? State.BufferBits.y : BitAlignU32(State.BufferBits.y, State.BufferBits.x, State.BufferOffset)
60     Если (State.CompileTimeMinBufferBits > 32)
60       Записывает в State.BufferBits.y значение bOffset32 ? State.BufferBits.z : BitAlignU32(State.BufferBits.z, State.BufferBits.y, State.BufferOffset)
61     Если (State.CompileTimeMinBufferBits > 64)
61       Записывает в State.BufferBits.z значение bOffset32 ? State.BufferBits.w : BitAlignU32(State.BufferBits.w, State.BufferBits.z, State.BufferOffset)
62     Если (State.CompileTimeMinBufferBits > 96)
62       Записывает в State.BufferBits.w значение bOffset32 ? 0u : BitAlignU32(0, State.BufferBits.w, State.BufferOffset)
64     Записывает в State.BufferOffset значение 0
66     Записывает в State.CompileTimeMinDwordBits значение min(32, State.CompileTimeMaxRemainingBits)
69 Объявляет — const bool bNumBits32 = (CompileTimeMaxBits >= 32) && NumBits == 32;
70 Объявляет — const uint Result = bNumBits32 ? State.BufferBits.x : BitFieldExtractU32(State.BufferBits.x, NumBits, State.BufferOffset);
72 Обновляет State.BufferOffset операцией += с NumBits
73 Обновляет State.CompileTimeMinBufferBits операцией -= с CompileTimeMaxBits
74 Обновляет State.CompileTimeMinDwordBits операцией -= с CompileTimeMaxBits
75 Обновляет State.CompileTimeMaxRemainingBits операцией -= с CompileTimeMaxBits
77 Возвращает Result
```

<a id="sym-918404"></a>

## CONCAT

Shaders/Private/BitStreamReaderImplementation.ush, строка 80 · function

```
uint2 CONCAT(BitStreamReader_Read2_,TYPE_SUFFIX)
```

AST · строки 80–86

```
83 Объявляет — uint ResultX = CONCAT(BitStreamReader_Read_, TYPE_SUFFIX)(InputBuffer, State, NumBits.x, CompileTimeMaxBits.x);
84 Объявляет — uint ResultY = CONCAT(BitStreamReader_Read_, TYPE_SUFFIX)(InputBuffer, State, NumBits.y, CompileTimeMaxBits.y);
85 Возвращает uint2(ResultX, ResultY)
```

<a id="sym-918405"></a>

## CONCAT

Shaders/Private/BitStreamReaderImplementation.ush, строка 88 · function

```
uint3 CONCAT(BitStreamReader_Read3_,TYPE_SUFFIX)
```

AST · строки 88–95

```
91 Объявляет — uint ResultX = CONCAT(BitStreamReader_Read_, TYPE_SUFFIX)(InputBuffer, State, NumBits.x, CompileTimeMaxBits.x);
92 Объявляет — uint ResultY = CONCAT(BitStreamReader_Read_, TYPE_SUFFIX)(InputBuffer, State, NumBits.y, CompileTimeMaxBits.y);
93 Объявляет — uint ResultZ = CONCAT(BitStreamReader_Read_, TYPE_SUFFIX)(InputBuffer, State, NumBits.z, CompileTimeMaxBits.z);
94 Возвращает uint3(ResultX, ResultY, ResultZ)
```

<a id="sym-918406"></a>

## CONCAT

Shaders/Private/BitStreamReaderImplementation.ush, строка 97 · function

```
uint4 CONCAT(BitStreamReader_Read4_,TYPE_SUFFIX)
```

AST · строки 97–105

```
100 Объявляет — uint ResultX = CONCAT(BitStreamReader_Read_, TYPE_SUFFIX)(InputBuffer, State, NumBits.x, CompileTimeMaxBits.x);
101 Объявляет — uint ResultY = CONCAT(BitStreamReader_Read_, TYPE_SUFFIX)(InputBuffer, State, NumBits.y, CompileTimeMaxBits.y);
102 Объявляет — uint ResultZ = CONCAT(BitStreamReader_Read_, TYPE_SUFFIX)(InputBuffer, State, NumBits.z, CompileTimeMaxBits.z);
103 Объявляет — uint ResultW = CONCAT(BitStreamReader_Read_, TYPE_SUFFIX)(InputBuffer, State, NumBits.w, CompileTimeMaxBits.w);
104 Возвращает uint4(ResultX, ResultY, ResultZ, ResultW)
```

<a id="sym-918407"></a>

## SharedIdx

Shaders/Private/BitonicSort.usf, строка 24 · function

```
uint SharedIdx(uint Idx)
```

AST · строки 24–27

```
26 Возвращает Idx + (Idx >> 5)
```

<a id="sym-918408"></a>

## SortPair

Shaders/Private/BitonicSort.usf, строка 40 · function

```
void SortPair(uint IdxA,uint IdxB,bool bAscending)
```

AST · строки 40–55

```
42 Объявляет — uint PA = SharedIdx(IdxA);
43 Объявляет — uint PB = SharedIdx(IdxB);
45 Объявляет — uint KeyA = SharedKeys[PA];
46 Объявляет — uint KeyB = SharedKeys[PB];
47 Объявляет — uint ValA = SharedValues[PA];
48 Объявляет — uint ValB = SharedValues[PB];
50 Объявляет — bool bSwap = (KeyA > KeyB) == bAscending;
51 Записывает в SharedKeys[PA] значение bSwap ? KeyB : KeyA
52 Записывает в SharedKeys[PB] значение bSwap ? KeyA : KeyB
53 Записывает в SharedValues[PA] значение bSwap ? ValB : ValA
54 Записывает в SharedValues[PB] значение bSwap ? ValA : ValB
```

<a id="sym-918409"></a>

## BitonicSubSteps

Shaders/Private/BitonicSort.usf, строка 58 · function

```
void BitonicSubSteps(uint ThreadId,uint StartStride,uint SortBlockSize,int ConstantAscending)
```

AST с фрагментами · строки 58–204

```
60 Объявляет — uint e, CompStride;
62 Цикл — for (CompStride = StartStride; CompStride >= LARGE_STRIDE_THRESHOLD; CompStride >>= 1)
64   Фрагмент с неоднозначным синтаксисом — [unroll]
65   Цикл — for (e = 0; e < BITONIC_ELEMENTS_PER_THREAD; ++e)
67     Объявляет — uint Idx = ThreadId * BITONIC_ELEMENTS_PER_THREAD + e;
68     Объявляет — uint Partner = Idx ^ CompStride;
69     Если (Partner > Idx)
71       Объявляет — bool bAsc = (ConstantAscending >= 0) ? (bool)ConstantAscending : ((Idx & SortBlockSize) == 0);
74       Вызывает SortPair(Idx, Partner, bAsc)
77   Вызывает GroupMemoryBarrierWithGroupSync()
80 Объявляет — uint Keys[BITONIC_ELEMENTS_PER_THREAD];
81 Объявляет — uint Vals[BITONIC_ELEMENTS_PER_THREAD];
83 Фрагмент с неоднозначным синтаксисом — [unroll]
84 Цикл — for (e = 0; e < BITONIC_ELEMENTS_PER_THREAD; ++e)
86   Объявляет — uint Idx = ThreadId * BITONIC_ELEMENTS_PER_THREAD + e;
87   Записывает в Keys[e] значение SharedKeys[SharedIdx(Idx)]
88   Записывает в Vals[e] значение SharedValues[SharedIdx(Idx)]
91 Объявляет — uint MaxRegStride = min(StartStride, (uint)(LARGE_STRIDE_THRESHOLD / 2));
96 Ветка препроцессора — #if SUBGROUP_SIZE != 32
97   Операция — #error "TIER2_STEP_COUNT assumes SUBGROUP_SIZE=32 -- recompute as log2(SUBGROUP_SIZE/2)+1 and update this define"
99 Операция — #define TIER2_STEP_COUNT 5
101 Фрагмент с неоднозначным синтаксисом — [unroll]
102 Цикл — for (uint T2Step = 0; T2Step < TIER2_STEP_COUNT; ++T2Step)
104   Объявляет — const uint T2CompStride = (uint)(LARGE_STRIDE_THRESHOLD / 2) >> T2Step;
105   Если (T2CompStride > MaxRegStride)
107     Переходит к следующей итерации — continue;
110   Ветка препроцессора — #if BITONIC_USE_WAVE_OPS && PLATFORM_SUPPORTS_WAVE_BROADCAST
112     Объявляет — const FWaveBroadcastSettings ShuffleSettings = InitWaveXorButterfly(T2CompStride / BITONIC_ELEMENTS_PER_THREAD);
114     Фрагмент с неоднозначным синтаксисом — [unroll]
115     Цикл — for (e = 0; e < BITONIC_ELEMENTS_PER_THREAD; ++e)
117       Объявляет — uint Idx = ThreadId * BITONIC_ELEMENTS_PER_THREAD + e;
118       Объявляет — bool bAsc = (ConstantAscending >= 0) ? (bool)ConstantAscending : ((Idx & SortBlockSize) == 0);
122       Объявляет — uint PartnerKey = WaveBroadcast(ShuffleSettings, Keys[e]);
123       Объявляет — uint PartnerVal = WaveBroadcast(ShuffleSettings, Vals[e]);
125       Объявляет — bool bIsLow = (Idx & T2CompStride) == 0;
126       Объявляет — bool bSwap = bIsLow ? ((Keys[e] > PartnerKey) == bAsc) : ((Keys[e] < PartnerKey) == bAsc);
130       Если (bSwap)
132         Записывает в Keys[e] значение PartnerKey
133         Записывает в Vals[e] значение PartnerVal
136     Ветка препроцессора — #else
138       Фрагмент с неоднозначным синтаксисом — [unroll]
139       Цикл — for (e = 0; e < BITONIC_ELEMENTS_PER_THREAD; ++e)
141         Записывает в SharedKeys[SharedIdx(ThreadId * BITONIC_ELEMENTS_PER_THREAD + e)] значение Keys[e]
142         Записывает в SharedValues[SharedIdx(ThreadId * BITONIC_ELEMENTS_PER_THREAD + e)] значение Vals[e]
144       Вызывает GroupMemoryBarrierWithGroupSync()
146       Фрагмент с неоднозначным синтаксисом — [unroll]
147       Цикл — for (e = 0; e < BITONIC_ELEMENTS_PER_THREAD; ++e)
149         Объявляет — uint SIdx = ThreadId * BITONIC_ELEMENTS_PER_THREAD + e;
150         Объявляет — uint SPartner = SIdx ^ T2CompStride;
151         Если (SPartner > SIdx)
153           Объявляет — bool SAsc = (ConstantAscending >= 0) ? (bool)ConstantAscending : ((SIdx & SortBlockSize) == 0);
156           Вызывает SortPair(SIdx, SPartner, SAsc)
159       Вызывает GroupMemoryBarrierWithGroupSync()
161       Фрагмент с неоднозначным синтаксисом — [unroll]
162       Цикл — for (e = 0; e < BITONIC_ELEMENTS_PER_THREAD; ++e)
164         Записывает в Keys[e] значение SharedKeys[SharedIdx(ThreadId * BITONIC_ELEMENTS_PER_THREAD + e)]
165         Записывает в Vals[e] значение SharedValues[SharedIdx(ThreadId * BITONIC_ELEMENTS_PER_THREAD + e)]
170 Операция — #undef TIER2_STEP_COUNT
173 Фрагмент с неоднозначным синтаксисом — [unroll]
174 Цикл — for (CompStride = BITONIC_ELEMENTS_PER_THREAD / 2; CompStride >= 1; CompStride >>= 1)
176   Фрагмент с неоднозначным синтаксисом — [unroll]
177   Цикл — for (e = 0; e < BITONIC_ELEMENTS_PER_THREAD; ++e)
179     Объявляет — uint Idx = ThreadId * BITONIC_ELEMENTS_PER_THREAD + e;
180     Объявляет — bool bAsc = (ConstantAscending >= 0) ? (bool)ConstantAscending : ((Idx & SortBlockSize) == 0);
184     Объявляет — uint PartnerE = e ^ CompStride;
185     Если (PartnerE > e)
187       Если ((Keys[e] > Keys[PartnerE]) == bAsc)
189         Объявляет — uint TmpK = Keys[e];
189         Записывает в Keys[e] значение Keys[PartnerE]
189         Записывает в Keys[PartnerE] значение TmpK
190         Объявляет — uint TmpV = Vals[e];
190         Записывает в Vals[e] значение Vals[PartnerE]
190         Записывает в Vals[PartnerE] значение TmpV
196 Фрагмент с неоднозначным синтаксисом — [unroll]
197 Цикл — for (e = 0; e < BITONIC_ELEMENTS_PER_THREAD; ++e)
199   Объявляет — uint Idx = ThreadId * BITONIC_ELEMENTS_PER_THREAD + e;
200   Записывает в SharedKeys[SharedIdx(Idx)] значение Keys[e]
201   Записывает в SharedValues[SharedIdx(Idx)] значение Vals[e]
203 Вызывает GroupMemoryBarrierWithGroupSync()
```

<a id="sym-918410"></a>

## GroupMemoryBarrierWithGroupSync

Shaders/Private/BitonicSort.usf, строка 237 · prototype

```
GroupMemoryBarrierWithGroupSync()
```

[Одноимённые определения макроса](macros.md#macro-613)

Употребления имени в той же области · [строка 77](symbols-0919.md#sym-918409) · [строка 213](symbols-0919.md#sym-918530) · [строка 485](symbols-0919.md#sym-918531) · [строка 771](symbols-0919.md#sym-918536)

<a id="sym-918411"></a>

## GroupMemoryBarrierWithGroupSync

Shaders/Private/BitonicSort.usf, строка 332 · prototype

```
GroupMemoryBarrierWithGroupSync()
```

[Одноимённые определения макроса](macros.md#macro-613)

Употребления имени в той же области · [строка 77](symbols-0919.md#sym-918409) · [строка 213](symbols-0919.md#sym-918530) · [строка 485](symbols-0919.md#sym-918531) · [строка 771](symbols-0919.md#sym-918536)

<a id="sym-918412"></a>

## ReadBlockRGB

Shaders/Private/BlockCompressionCommon.ush, строка 23 · function

```
void ReadBlockRGB(TextureType<float4> SourceTexture,SamplerState TextureSampler,CoordType UV,float2 TexelUVSize,out float3 Block[16])
```

AST · строки 23–67

```
26 Объявляет — float4 Red = SourceTexture.GatherRed(TextureSampler, UV);
27 Объявляет — float4 Green = SourceTexture.GatherGreen(TextureSampler, UV);
28 Объявляет — float4 Blue = SourceTexture.GatherBlue(TextureSampler, UV);
29 Записывает в Block[0] значение float3(Red[3], Green[3], Blue[3])
30 Записывает в Block[1] значение float3(Red[2], Green[2], Blue[2])
31 Записывает в Block[4] значение float3(Red[0], Green[0], Blue[0])
32 Записывает в Block[5] значение float3(Red[1], Green[1], Blue[1])
35 Объявляет — CoordType UVOffset = UV;
36 Обновляет UVOffset.x операцией += с 2.f * TexelUVSize.x
37 Объявляет — float4 Red = SourceTexture.GatherRed(TextureSampler, UVOffset);
38 Объявляет — float4 Green = SourceTexture.GatherGreen(TextureSampler, UVOffset);
39 Объявляет — float4 Blue = SourceTexture.GatherBlue(TextureSampler, UVOffset);
40 Записывает в Block[2] значение float3(Red[3], Green[3], Blue[3])
41 Записывает в Block[3] значение float3(Red[2], Green[2], Blue[2])
42 Записывает в Block[6] значение float3(Red[0], Green[0], Blue[0])
43 Записывает в Block[7] значение float3(Red[1], Green[1], Blue[1])
46 Объявляет — CoordType UVOffset = UV;
47 Обновляет UVOffset.y операцией += с 2.f * TexelUVSize.y
48 Объявляет — float4 Red = SourceTexture.GatherRed(TextureSampler, UVOffset);
49 Объявляет — float4 Green = SourceTexture.GatherGreen(TextureSampler, UVOffset);
50 Объявляет — float4 Blue = SourceTexture.GatherBlue(TextureSampler, UVOffset);
51 Записывает в Block[8] значение float3(Red[3], Green[3], Blue[3])
52 Записывает в Block[9] значение float3(Red[2], Green[2], Blue[2])
53 Записывает в Block[12] значение float3(Red[0], Green[0], Blue[0])
54 Записывает в Block[13] значение float3(Red[1], Green[1], Blue[1])
57 Объявляет — CoordType UVOffset = UV;
58 Обновляет UVOffset.xy операцией += с 2.f * TexelUVSize
59 Объявляет — float4 Red = SourceTexture.GatherRed(TextureSampler, UVOffset);
60 Объявляет — float4 Green = SourceTexture.GatherGreen(TextureSampler, UVOffset);
61 Объявляет — float4 Blue = SourceTexture.GatherBlue(TextureSampler, UVOffset);
62 Записывает в Block[10] значение float3(Red[3], Green[3], Blue[3])
63 Записывает в Block[11] значение float3(Red[2], Green[2], Blue[2])
64 Записывает в Block[14] значение float3(Red[0], Green[0], Blue[0])
65 Записывает в Block[15] значение float3(Red[1], Green[1], Blue[1])
```

<a id="sym-918413"></a>

## ReadBlockAlpha

Shaders/Private/BlockCompressionCommon.ush, строка 70 · function

```
void ReadBlockAlpha(TextureType<float4> SourceTexture,SamplerState TextureSampler,CoordType UV,float2 TexelUVSize,out float Block[16])
```

AST · строки 70–106

```
73 Объявляет — float4 Alpha = SourceTexture.GatherAlpha(TextureSampler, UV);
74 Записывает в Block[0] значение Alpha[3]
75 Записывает в Block[1] значение Alpha[2]
76 Записывает в Block[4] значение Alpha[0]
77 Записывает в Block[5] значение Alpha[1]
80 Объявляет — CoordType UVOffset = UV;
81 Обновляет UVOffset.x операцией += с 2.f * TexelUVSize.x
82 Объявляет — float4 Alpha = SourceTexture.GatherAlpha(TextureSampler, UVOffset);
83 Записывает в Block[2] значение Alpha[3]
84 Записывает в Block[3] значение Alpha[2]
85 Записывает в Block[6] значение Alpha[0]
86 Записывает в Block[7] значение Alpha[1]
89 Объявляет — CoordType UVOffset = UV;
90 Обновляет UVOffset.y операцией += с 2.f * TexelUVSize.y
91 Объявляет — float4 Alpha = SourceTexture.GatherAlpha(TextureSampler, UVOffset);
92 Записывает в Block[8] значение Alpha[3]
93 Записывает в Block[9] значение Alpha[2]
94 Записывает в Block[12] значение Alpha[0]
95 Записывает в Block[13] значение Alpha[1]
98 Объявляет — CoordType UVOffset = UV;
99 Обновляет UVOffset.xy операцией += с 2.f * TexelUVSize
100 Объявляет — float4 Alpha = SourceTexture.GatherAlpha(TextureSampler, UVOffset);
101 Записывает в Block[10] значение Alpha[3]
102 Записывает в Block[11] значение Alpha[2]
103 Записывает в Block[14] значение Alpha[0]
104 Записывает в Block[15] значение Alpha[1]
```

<a id="sym-918414"></a>

## ReadBlockRGBA

Shaders/Private/BlockCompressionCommon.ush, строка 108 · function

```
void ReadBlockRGBA(TextureType<float4> SourceTexture,SamplerState TextureSampler,CoordType UV,float2 TexelUVSize,out float4 Block[16])
```

AST · строки 108–158

```
111 Объявляет — float4 Red = SourceTexture.GatherRed(TextureSampler, UV);
112 Объявляет — float4 Green = SourceTexture.GatherGreen(TextureSampler, UV);
113 Объявляет — float4 Blue = SourceTexture.GatherBlue(TextureSampler, UV);
114 Объявляет — float4 Alpha = SourceTexture.GatherAlpha(TextureSampler, UV);
116 Записывает в Block[0] значение float4(Red[3], Green[3], Blue[3], Alpha[3])
117 Записывает в Block[1] значение float4(Red[2], Green[2], Blue[2], Alpha[2])
118 Записывает в Block[4] значение float4(Red[0], Green[0], Blue[0], Alpha[0])
119 Записывает в Block[5] значение float4(Red[1], Green[1], Blue[1], Alpha[1])
122 Объявляет — CoordType UVOffset = UV;
123 Обновляет UVOffset.x операцией += с 2.f * TexelUVSize.x
124 Объявляет — float4 Red = SourceTexture.GatherRed(TextureSampler, UVOffset);
125 Объявляет — float4 Green = SourceTexture.GatherGreen(TextureSampler, UVOffset);
126 Объявляет — float4 Blue = SourceTexture.GatherBlue(TextureSampler, UVOffset);
127 Объявляет — float4 Alpha = SourceTexture.GatherAlpha(TextureSampler, UVOffset);
129 Записывает в Block[2] значение float4(Red[3], Green[3], Blue[3], Alpha[3])
130 Записывает в Block[3] значение float4(Red[2], Green[2], Blue[2], Alpha[2])
131 Записывает в Block[6] значение float4(Red[0], Green[0], Blue[0], Alpha[0])
132 Записывает в Block[7] значение float4(Red[1], Green[1], Blue[1], Alpha[1])
135 Объявляет — CoordType UVOffset = UV;
136 Обновляет UVOffset.y операцией += с 2.f * TexelUVSize.y
137 Объявляет — float4 Red = SourceTexture.GatherRed(TextureSampler, UVOffset);
138 Объявляет — float4 Green = SourceTexture.GatherGreen(TextureSampler, UVOffset);
139 Объявляет — float4 Blue = SourceTexture.GatherBlue(TextureSampler, UVOffset);
140 Объявляет — float4 Alpha = SourceTexture.GatherAlpha(TextureSampler, UVOffset);
141 Записывает в Block[8] значение float4(Red[3], Green[3], Blue[3], Alpha[3])
142 Записывает в Block[9] значение float4(Red[2], Green[2], Blue[2], Alpha[2])
143 Записывает в Block[12] значение float4(Red[0], Green[0], Blue[0], Alpha[0])
144 Записывает в Block[13] значение float4(Red[1], Green[1], Blue[1], Alpha[1])
147 Объявляет — CoordType UVOffset = UV;
148 Обновляет UVOffset.xy операцией += с 2.f * TexelUVSize
149 Объявляет — float4 Red = SourceTexture.GatherRed(TextureSampler, UVOffset);
150 Объявляет — float4 Green = SourceTexture.GatherGreen(TextureSampler, UVOffset);
151 Объявляет — float4 Blue = SourceTexture.GatherBlue(TextureSampler, UVOffset);
152 Объявляет — float4 Alpha = SourceTexture.GatherAlpha(TextureSampler, UVOffset);
153 Записывает в Block[10] значение float4(Red[3], Green[3], Blue[3], Alpha[3])
154 Записывает в Block[11] значение float4(Red[2], Green[2], Blue[2], Alpha[2])
155 Записывает в Block[14] значение float4(Red[0], Green[0], Blue[0], Alpha[0])
156 Записывает в Block[15] значение float4(Red[1], Green[1], Blue[1], Alpha[1])
```

<a id="sym-918415"></a>

## ReadBlockX

Shaders/Private/BlockCompressionCommon.ush, строка 161 · function

```
void ReadBlockX(TextureType<float4> SourceTexture,SamplerState TextureSampler,CoordType UV,float2 TexelUVSize,out float Block[16])
```

AST · строки 161–197

```
164 Объявляет — float4 Red = SourceTexture.GatherRed(TextureSampler, UV);
165 Записывает в Block[0] значение Red[3]
166 Записывает в Block[1] значение Red[2]
167 Записывает в Block[4] значение Red[0]
168 Записывает в Block[5] значение Red[1]
171 Объявляет — CoordType UVOffset = UV;
172 Обновляет UVOffset.x операцией += с 2.f * TexelUVSize.x
173 Объявляет — float4 Red = SourceTexture.GatherRed(TextureSampler, UVOffset);
174 Записывает в Block[2] значение Red[3]
175 Записывает в Block[3] значение Red[2]
176 Записывает в Block[6] значение Red[0]
177 Записывает в Block[7] значение Red[1]
180 Объявляет — CoordType UVOffset = UV;
181 Обновляет UVOffset.y операцией += с 2.f * TexelUVSize.y
182 Объявляет — float4 Red = SourceTexture.GatherRed(TextureSampler, UVOffset);
183 Записывает в Block[8] значение Red[3]
184 Записывает в Block[9] значение Red[2]
185 Записывает в Block[12] значение Red[0]
186 Записывает в Block[13] значение Red[1]
189 Объявляет — CoordType UVOffset = UV;
190 Обновляет UVOffset.xy операцией += с 2.f * TexelUVSize
191 Объявляет — float4 Red = SourceTexture.GatherRed(TextureSampler, UVOffset);
192 Записывает в Block[10] значение Red[3]
193 Записывает в Block[11] значение Red[2]
194 Записывает в Block[14] значение Red[0]
195 Записывает в Block[15] значение Red[1]
```

<a id="sym-918416"></a>

## ReadBlockXY

Shaders/Private/BlockCompressionCommon.ush, строка 200 · function

```
void ReadBlockXY(TextureType<float4> SourceTexture,SamplerState TextureSampler,CoordType UV,float2 TexelUVSize,out float BlockX[16],out float BlockY[16])
```

AST · строки 200–240

```
203 Объявляет — float4 Red = SourceTexture.GatherRed(TextureSampler, UV);
204 Объявляет — float4 Green = SourceTexture.GatherGreen(TextureSampler, UV);
205 Записывает в BlockX[0] значение Red[3]
205 Записывает в BlockY[0] значение Green[3]
206 Записывает в BlockX[1] значение Red[2]
206 Записывает в BlockY[1] значение Green[2]
207 Записывает в BlockX[4] значение Red[0]
207 Записывает в BlockY[4] значение Green[0]
208 Записывает в BlockX[5] значение Red[1]
208 Записывает в BlockY[5] значение Green[1]
211 Объявляет — CoordType UVOffset = UV;
212 Обновляет UVOffset.x операцией += с 2.f * TexelUVSize.x
213 Объявляет — float4 Red = SourceTexture.GatherRed(TextureSampler, UVOffset);
214 Объявляет — float4 Green = SourceTexture.GatherGreen(TextureSampler, UVOffset);
215 Записывает в BlockX[2] значение Red[3]
215 Записывает в BlockY[2] значение Green[3]
216 Записывает в BlockX[3] значение Red[2]
216 Записывает в BlockY[3] значение Green[2]
217 Записывает в BlockX[6] значение Red[0]
217 Записывает в BlockY[6] значение Green[0]
218 Записывает в BlockX[7] значение Red[1]
218 Записывает в BlockY[7] значение Green[1]
221 Объявляет — CoordType UVOffset = UV;
222 Обновляет UVOffset.y операцией += с 2.f * TexelUVSize.y
223 Объявляет — float4 Red = SourceTexture.GatherRed(TextureSampler, UVOffset);
224 Объявляет — float4 Green = SourceTexture.GatherGreen(TextureSampler, UVOffset);
225 Записывает в BlockX[8] значение Red[3]
225 Записывает в BlockY[8] значение Green[3]
226 Записывает в BlockX[9] значение Red[2]
226 Записывает в BlockY[9] значение Green[2]
227 Записывает в BlockX[12] значение Red[0]
227 Записывает в BlockY[12] значение Green[0]
228 Записывает в BlockX[13] значение Red[1]
228 Записывает в BlockY[13] значение Green[1]
231 Объявляет — CoordType UVOffset = UV;
232 Обновляет UVOffset.xy операцией += с 2.f * TexelUVSize
233 Объявляет — float4 Red = SourceTexture.GatherRed(TextureSampler, UVOffset);
234 Объявляет — float4 Green = SourceTexture.GatherGreen(TextureSampler, UVOffset);
235 Записывает в BlockX[10] значение Red[3]
235 Записывает в BlockY[10] значение Green[3]
236 Записывает в BlockX[11] значение Red[2]
236 Записывает в BlockY[11] значение Green[2]
237 Записывает в BlockX[14] значение Red[0]
237 Записывает в BlockY[14] значение Green[0]
238 Записывает в BlockX[15] значение Red[1]
238 Записывает в BlockY[15] значение Green[1]
```

<a id="sym-918417"></a>

## ReadBlockXYA

Shaders/Private/BlockCompressionCommon.ush, строка 243 · function

```
void ReadBlockXYA(TextureType<float4> SourceTexture,SamplerState TextureSampler,CoordType UV,float2 TexelUVSize,out float BlockX[16],out float BlockY[16],out float BlockA[16])
```

AST · строки 243–287

```
246 Объявляет — float4 Red = SourceTexture.GatherRed(TextureSampler, UV);
247 Объявляет — float4 Green = SourceTexture.GatherGreen(TextureSampler, UV);
248 Объявляет — float4 Blue = SourceTexture.GatherBlue(TextureSampler, UV);
249 Записывает в BlockX[0] значение Red[3]
249 Записывает в BlockY[0] значение Green[3]
249 Записывает в BlockA[0] значение Blue[3]
250 Записывает в BlockX[1] значение Red[2]
250 Записывает в BlockY[1] значение Green[2]
250 Записывает в BlockA[1] значение Blue[2]
251 Записывает в BlockX[4] значение Red[0]
251 Записывает в BlockY[4] значение Green[0]
251 Записывает в BlockA[4] значение Blue[0]
252 Записывает в BlockX[5] значение Red[1]
252 Записывает в BlockY[5] значение Green[1]
252 Записывает в BlockA[5] значение Blue[1]
255 Объявляет — CoordType UVOffset = UV;
256 Обновляет UVOffset.x операцией += с 2.f * TexelUVSize.x
257 Объявляет — float4 Red = SourceTexture.GatherRed(TextureSampler, UVOffset);
258 Объявляет — float4 Green = SourceTexture.GatherGreen(TextureSampler, UVOffset);
259 Объявляет — float4 Blue = SourceTexture.GatherBlue(TextureSampler, UVOffset);
260 Записывает в BlockX[2] значение Red[3]
260 Записывает в BlockY[2] значение Green[3]
260 Записывает в BlockA[2] значение Blue[3]
261 Записывает в BlockX[3] значение Red[2]
261 Записывает в BlockY[3] значение Green[2]
261 Записывает в BlockA[3] значение Blue[2]
262 Записывает в BlockX[6] значение Red[0]
262 Записывает в BlockY[6] значение Green[0]
262 Записывает в BlockA[6] значение Blue[0]
263 Записывает в BlockX[7] значение Red[1]
263 Записывает в BlockY[7] значение Green[1]
263 Записывает в BlockA[7] значение Blue[1]
266 Объявляет — CoordType UVOffset = UV;
267 Обновляет UVOffset.y операцией += с 2.f * TexelUVSize.y
268 Объявляет — float4 Red = SourceTexture.GatherRed(TextureSampler, UVOffset);
269 Объявляет — float4 Green = SourceTexture.GatherGreen(TextureSampler, UVOffset);
270 Объявляет — float4 Blue = SourceTexture.GatherBlue(TextureSampler, UVOffset);
271 Записывает в BlockX[8] значение Red[3]
271 Записывает в BlockY[8] значение Green[3]
271 Записывает в BlockA[8] значение Blue[3]
272 Записывает в BlockX[9] значение Red[2]
272 Записывает в BlockY[9] значение Green[2]
272 Записывает в BlockA[9] значение Blue[2]
273 Записывает в BlockX[12] значение Red[0]
273 Записывает в BlockY[12] значение Green[0]
273 Записывает в BlockA[12] значение Blue[0]
274 Записывает в BlockX[13] значение Red[1]
274 Записывает в BlockY[13] значение Green[1]
274 Записывает в BlockA[13] значение Blue[1]
277 Объявляет — CoordType UVOffset = UV;
278 Обновляет UVOffset.xy операцией += с 2.f * TexelUVSize
279 Объявляет — float4 Red = SourceTexture.GatherRed(TextureSampler, UVOffset);
280 Объявляет — float4 Green = SourceTexture.GatherGreen(TextureSampler, UVOffset);
281 Объявляет — float4 Blue = SourceTexture.GatherBlue(TextureSampler, UVOffset);
282 Записывает в BlockX[10] значение Red[3]
282 Записывает в BlockY[10] значение Green[3]
282 Записывает в BlockA[10] значение Blue[3]
283 Записывает в BlockX[11] значение Red[2]
283 Записывает в BlockY[11] значение Green[2]
283 Записывает в BlockA[11] значение Blue[2]
284 Записывает в BlockX[14] значение Red[0]
284 Записывает в BlockY[14] значение Green[0]
284 Записывает в BlockA[14] значение Blue[0]
285 Записывает в BlockX[15] значение Red[1]
285 Записывает в BlockY[15] значение Green[1]
285 Записывает в BlockA[15] значение Blue[1]
```

<a id="sym-918418"></a>

## GroupMemoryBarrierWithGroupSync

Shaders/Private/Bloom/BloomFindKernelCenter.usf, строка 48 · prototype

```
GroupMemoryBarrierWithGroupSync()
```

[Одноимённые определения макроса](macros.md#macro-613)

Употребления имени в той же области · [строка 77](symbols-0919.md#sym-918409) · [строка 213](symbols-0919.md#sym-918530) · [строка 485](symbols-0919.md#sym-918531) · [строка 771](symbols-0919.md#sym-918536)

<a id="sym-918419"></a>

## InterlockedMax

Shaders/Private/Bloom/BloomFindKernelCenter.usf, строка 65 · prototype

```
InterlockedMax(MaxLuminance,asuint (TexelLuminance))
```

Вхождение вызова · строки 65–65

```
65 В теле другой функции вызывается InterlockedMax(MaxLuminance, asuint(TexelLuminance)). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-918420"></a>

## GroupMemoryBarrierWithGroupSync

Shaders/Private/Bloom/BloomFindKernelCenter.usf, строка 67 · prototype

```
GroupMemoryBarrierWithGroupSync()
```

[Одноимённые определения макроса](macros.md#macro-613)

Употребления имени в той же области · [строка 77](symbols-0919.md#sym-918409) · [строка 213](symbols-0919.md#sym-918530) · [строка 485](symbols-0919.md#sym-918531) · [строка 771](symbols-0919.md#sym-918536)

<a id="sym-918421"></a>

## GroupMemoryBarrierWithGroupSync

Shaders/Private/Bloom/BloomFindKernelCenter.usf, строка 75 · prototype

```
GroupMemoryBarrierWithGroupSync()
```

[Одноимённые определения макроса](macros.md#macro-613)

Употребления имени в той же области · [строка 77](symbols-0919.md#sym-918409) · [строка 213](symbols-0919.md#sym-918530) · [строка 485](symbols-0919.md#sym-918531) · [строка 771](symbols-0919.md#sym-918536)

<a id="sym-918422"></a>

## GroupMemoryBarrierWithGroupSync

Shaders/Private/Bloom/BloomFindKernelCenter.usf, строка 89 · prototype

```
GroupMemoryBarrierWithGroupSync()
```

[Одноимённые определения макроса](macros.md#macro-613)

Употребления имени в той же области · [строка 77](symbols-0919.md#sym-918409) · [строка 213](symbols-0919.md#sym-918530) · [строка 485](symbols-0919.md#sym-918531) · [строка 771](symbols-0919.md#sym-918536)

<a id="sym-918423"></a>

## GroupMemoryBarrierWithGroupSync

Shaders/Private/Bloom/BloomFindKernelCenter.usf, строка 105 · prototype

```
GroupMemoryBarrierWithGroupSync()
```

[Одноимённые определения макроса](macros.md#macro-613)

Употребления имени в той же области · [строка 77](symbols-0919.md#sym-918409) · [строка 213](symbols-0919.md#sym-918530) · [строка 485](symbols-0919.md#sym-918531) · [строка 771](symbols-0919.md#sym-918536)

<a id="sym-918424"></a>

## AllMemoryBarrier

Shaders/Private/Bloom/BloomFindKernelCenter.usf, строка 109 · prototype

```
AllMemoryBarrier()
```

Вхождение вызова · строки 109–109

```
109 В теле другой функции вызывается AllMemoryBarrier(). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-918425"></a>

## AllMemoryBarrier

Shaders/Private/Bloom/BloomFindKernelCenter.usf, строка 118 · prototype

```
AllMemoryBarrier()
```

Вхождение вызова · строки 118–118

```
118 В теле другой функции вызывается AllMemoryBarrier(). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-918426"></a>

## GroupMemoryBarrierWithGroupSync

Shaders/Private/Bloom/BloomFindKernelCenter.usf, строка 133 · prototype

```
GroupMemoryBarrierWithGroupSync()
```

[Одноимённые определения макроса](macros.md#macro-613)

Употребления имени в той же области · [строка 77](symbols-0919.md#sym-918409) · [строка 213](symbols-0919.md#sym-918530) · [строка 485](symbols-0919.md#sym-918531) · [строка 771](symbols-0919.md#sym-918536)

<a id="sym-918427"></a>

## GroupMemoryBarrierWithGroupSync

Shaders/Private/Bloom/BloomReduceKernelSurvey.usf, строка 55 · prototype

```
GroupMemoryBarrierWithGroupSync()
```

[Одноимённые определения макроса](macros.md#macro-613)

Употребления имени в той же области · [строка 77](symbols-0919.md#sym-918409) · [строка 213](symbols-0919.md#sym-918530) · [строка 485](symbols-0919.md#sym-918531) · [строка 771](symbols-0919.md#sym-918536)

<a id="sym-918428"></a>

## GroupMemoryBarrierWithGroupSync

Shaders/Private/Bloom/BloomReduceKernelSurvey.usf, строка 72 · prototype

```
GroupMemoryBarrierWithGroupSync()
```

[Одноимённые определения макроса](macros.md#macro-613)

Употребления имени в той же области · [строка 77](symbols-0919.md#sym-918409) · [строка 213](symbols-0919.md#sym-918530) · [строка 485](symbols-0919.md#sym-918531) · [строка 771](symbols-0919.md#sym-918536)

<a id="sym-918429"></a>

## GroupMemoryBarrierWithGroupSync

Shaders/Private/Bloom/BloomReduceKernelSurvey.usf, строка 76 · prototype

```
GroupMemoryBarrierWithGroupSync()
```

[Одноимённые определения макроса](macros.md#macro-613)

Употребления имени в той же области · [строка 77](symbols-0919.md#sym-918409) · [строка 213](symbols-0919.md#sym-918530) · [строка 485](symbols-0919.md#sym-918531) · [строка 771](symbols-0919.md#sym-918536)

<a id="sym-918430"></a>

## GroupMemoryBarrierWithGroupSync

Shaders/Private/Bloom/BloomSumScatterDispersionEnergy.usf, строка 56 · prototype

```
GroupMemoryBarrierWithGroupSync()
```

[Одноимённые определения макроса](macros.md#macro-613)

Употребления имени в той же области · [строка 77](symbols-0919.md#sym-918409) · [строка 213](symbols-0919.md#sym-918530) · [строка 485](symbols-0919.md#sym-918531) · [строка 771](symbols-0919.md#sym-918536)

<a id="sym-918431"></a>

## GroupMemoryBarrierWithGroupSync

Shaders/Private/Bloom/BloomSumScatterDispersionEnergy.usf, строка 65 · prototype

```
GroupMemoryBarrierWithGroupSync()
```

[Одноимённые определения макроса](macros.md#macro-613)

Употребления имени в той же области · [строка 77](symbols-0919.md#sym-918409) · [строка 213](symbols-0919.md#sym-918530) · [строка 485](symbols-0919.md#sym-918531) · [строка 771](symbols-0919.md#sym-918536)

<a id="sym-918432"></a>

## GroupMemoryBarrierWithGroupSync

Shaders/Private/Bloom/BloomSumScatterDispersionEnergy.usf, строка 69 · prototype

```
GroupMemoryBarrierWithGroupSync()
```

[Одноимённые определения макроса](macros.md#macro-613)

Употребления имени в той же области · [строка 77](symbols-0919.md#sym-918409) · [строка 213](symbols-0919.md#sym-918530) · [строка 485](symbols-0919.md#sym-918531) · [строка 771](symbols-0919.md#sym-918536)

<a id="sym-918433"></a>

## GroupMemoryBarrierWithGroupSync

Shaders/Private/Bloom/BloomSurveyKernelCenterEnergy.usf, строка 61 · prototype

```
GroupMemoryBarrierWithGroupSync()
```

[Одноимённые определения макроса](macros.md#macro-613)

Употребления имени в той же области · [строка 77](symbols-0919.md#sym-918409) · [строка 213](symbols-0919.md#sym-918530) · [строка 485](symbols-0919.md#sym-918531) · [строка 771](symbols-0919.md#sym-918536)

<a id="sym-918434"></a>

## GroupMemoryBarrierWithGroupSync

Shaders/Private/Bloom/BloomSurveyKernelCenterEnergy.usf, строка 70 · prototype

```
GroupMemoryBarrierWithGroupSync()
```

[Одноимённые определения макроса](macros.md#macro-613)

Употребления имени в той же области · [строка 77](symbols-0919.md#sym-918409) · [строка 213](symbols-0919.md#sym-918530) · [строка 485](symbols-0919.md#sym-918531) · [строка 771](symbols-0919.md#sym-918536)

<a id="sym-918435"></a>

## GroupMemoryBarrierWithGroupSync

Shaders/Private/Bloom/BloomSurveyKernelCenterEnergy.usf, строка 74 · prototype

```
GroupMemoryBarrierWithGroupSync()
```

[Одноимённые определения макроса](macros.md#macro-613)

Употребления имени в той же области · [строка 77](symbols-0919.md#sym-918409) · [строка 213](symbols-0919.md#sym-918530) · [строка 485](symbols-0919.md#sym-918531) · [строка 771](symbols-0919.md#sym-918536)

<a id="sym-918436"></a>

## GroupMemoryBarrierWithGroupSync

Shaders/Private/Bloom/BloomSurveyMaxScatterDispersion.usf, строка 51 · prototype

```
GroupMemoryBarrierWithGroupSync()
```

[Одноимённые определения макроса](macros.md#macro-613)

Употребления имени в той же области · [строка 77](symbols-0919.md#sym-918409) · [строка 213](symbols-0919.md#sym-918530) · [строка 485](symbols-0919.md#sym-918531) · [строка 771](symbols-0919.md#sym-918536)

<a id="sym-918437"></a>

## GroupMemoryBarrierWithGroupSync

Shaders/Private/Bloom/BloomSurveyMaxScatterDispersion.usf, строка 78 · prototype

```
GroupMemoryBarrierWithGroupSync()
```

[Одноимённые определения макроса](macros.md#macro-613)

Употребления имени в той же области · [строка 77](symbols-0919.md#sym-918409) · [строка 213](symbols-0919.md#sym-918530) · [строка 485](symbols-0919.md#sym-918531) · [строка 771](symbols-0919.md#sym-918536)

<a id="sym-918438"></a>

## BlueNoiseScalar

Shaders/Private/BlueNoise.ush, строка 13 · function

```
float BlueNoiseScalar(uint2 ScreenCoord,uint FrameIndex)
```

Возвращает результат GetBlueNoiseScalar с аргументами BlueNoise.ScalarTexture, BlueNoise.Dimensions, BlueNoise.ModuloMasks, ScreenCoord, FrameIndex. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 13–16

```
15 Возвращает GetBlueNoiseScalar(BlueNoise.ScalarTexture, BlueNoise.Dimensions, BlueNoise.ModuloMasks, ScreenCoord, FrameIndex)
```

<a id="sym-918439"></a>

## BlueNoiseVec2

Shaders/Private/BlueNoise.ush, строка 23 · function

```
float2 BlueNoiseVec2(uint2 ScreenCoord,uint FrameIndex)
```

Возвращает результат GetBlueNoiseVec2 с аргументами BlueNoise.Vec2Texture, BlueNoise.Dimensions, BlueNoise.ModuloMasks, ScreenCoord, FrameIndex. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 23–26

```
25 Возвращает GetBlueNoiseVec2(BlueNoise.Vec2Texture, BlueNoise.Dimensions, BlueNoise.ModuloMasks, ScreenCoord, FrameIndex)
```

<a id="sym-918440"></a>

## GetBlueNoiseScalar

Shaders/Private/BlueNoiseCommon.ush, строка 5 · function

```
float GetBlueNoiseScalar(Texture2D<float> InTexture,int3 InDimensions,int3 InModuloMasks,uint2 InScreenCoord,uint InFrameIndex)
```

AST · строки 5–10

```
7 Объявляет — uint3 WrappedCoordinate = uint3(InScreenCoord, InFrameIndex) & InModuloMasks;
8 Объявляет — uint3 TextureCoordinate = uint3(WrappedCoordinate.x, WrappedCoordinate.z * InDimensions.y + WrappedCoordinate.y, 0);
9 Возвращает InTexture.Load(TextureCoordinate, 0).x
```

<a id="sym-918441"></a>

## GetBlueNoiseVec2

Shaders/Private/BlueNoiseCommon.ush, строка 12 · function

```
float2 GetBlueNoiseVec2(Texture2D<float2> InTexture,int3 InDimensions,int3 InModuloMasks,uint2 InScreenCoord,uint InFrameIndex)
```

AST · строки 12–17

```
14 Объявляет — uint3 WrappedCoordinate = uint3(InScreenCoord, InFrameIndex) & InModuloMasks;
15 Объявляет — uint3 TextureCoordinate = uint3(WrappedCoordinate.x, WrappedCoordinate.z * BlueNoise.Dimensions.y + WrappedCoordinate.y, 0);
16 Возвращает InTexture.Load(TextureCoordinate, 0).xy
```

<a id="sym-918442"></a>

## GetBlueNoiseDitheredCoverage

Shaders/Private/BlueNoiseCommon.ush, строка 19 · function

```
float GetBlueNoiseDitheredCoverage(Texture2D<float> InTexture,int3 InDimensions,int3 InModuloMasks,uint2 InScreenCoord,uint InFrameIndex,float InCoverage)
```

AST · строки 19–26

```
22 Объявляет — const float Noise2 = GetBlueNoiseScalar(InTexture, InDimensions, InModuloMasks, InScreenCoord, InFrameIndex);
23 Объявляет — const float LegacyAdjustement = 0.83f;
24 Объявляет — float Dither = LegacyAdjustement * Noise2;
25 Возвращает InCoverage + Dither - 0.5f
```

<a id="sym-918443"></a>

## MakeBoneTransform

Shaders/Private/BoneTransform.ush, строка 30 · function

```
FBoneTransform MakeBoneTransform(FQuat Rotation,float3 Location)
```

AST · строки 30–36

```
32 Объявляет — FBoneTransform Transform;
33 Записывает в Transform.Rotation значение Rotation
34 Записывает в Transform.Location значение Location
35 Возвращает Transform
```

<a id="sym-918444"></a>

## MakeBoneTransformIdentity

Shaders/Private/BoneTransform.ush, строка 38 · function

```
FBoneTransform MakeBoneTransformIdentity()
```

AST · строки 38–44

```
40 Возвращает MakeBoneTransform( QuatIdentity(), float3(0.0f, 0.0f, 0.0f) )
```

<a id="sym-918445"></a>

## MultiplyBoneTransform

Shaders/Private/BoneTransform.ush, строка 46 · function

```
FBoneTransform MultiplyBoneTransform(FBoneTransform Atom1,FBoneTransform Atom2)
```

AST · строки 46–51

```
48 Объявляет — FQuat Rotation = QuatMultiply(Atom2.Rotation, Atom1.Rotation);
49 Объявляет — float3 Location = QuatRotateVector(Atom2.Rotation, Atom1.Location) + Atom2.Location;
50 Возвращает MakeBoneTransform(Rotation, Location)
```

<a id="sym-918446"></a>

## InvertBoneTransform

Shaders/Private/BoneTransform.ush, строка 53 · function

```
FBoneTransform InvertBoneTransform(FBoneTransform Transform)
```

AST · строки 53–58

```
55 Объявляет — FQuat Rotation = QuatConjugate(Transform.Rotation);
56 Объявляет — float3 Location = -QuatRotateVector(Rotation, Transform.Location);
57 Возвращает MakeBoneTransform(Rotation, Location)
```

<a id="sym-918447"></a>

## RemoveBoneTransformScale

Shaders/Private/BoneTransform.ush, строка 60 · function

```
FBoneTransform RemoveBoneTransformScale(FBoneTransformWithScale Transform)
```

AST · строки 60–66

```
62 Объявляет — FBoneTransform Result;
63 Записывает в Result.Location значение Transform.Location
64 Записывает в Result.Rotation значение QuatNormalize(Transform.Rotation)
65 Возвращает Result
```

<a id="sym-918448"></a>

## RemoveBoneTransformUniformScale

Shaders/Private/BoneTransform.ush, строка 68 · function

```
FBoneTransform RemoveBoneTransformUniformScale(FBoneTransformWithUniformScale Transform)
```

AST · строки 68–74

```
70 Объявляет — FBoneTransform Result;
71 Записывает в Result.Location значение Transform.Location
72 Записывает в Result.Rotation значение QuatNormalize(Transform.Rotation)
73 Возвращает Result
```

<a id="sym-918449"></a>

## MatrixFromBoneTransform

Shaders/Private/BoneTransform.ush, строка 76 · function

```
float4x4 MatrixFromBoneTransform(FBoneTransform Transform)
```

AST · строки 76–86

```
78 Объявляет — float3x3 RotationMatrix = QuatToMatrix(Transform.Rotation);
80 Объявляет — float4x4 OutMatrix;
81 Записывает в OutMatrix[0] значение float4(RotationMatrix[0], 0.0)
82 Записывает в OutMatrix[1] значение float4(RotationMatrix[1], 0.0)
83 Записывает в OutMatrix[2] значение float4(RotationMatrix[2], 0.0)
84 Записывает в OutMatrix[3] значение float4(Transform.Location, 1.0)
85 Возвращает OutMatrix
```

<a id="sym-918450"></a>

## BlendBoneTransforms

Shaders/Private/BoneTransform.ush, строка 88 · function

```
FBoneTransform BlendBoneTransforms(FBoneTransform Atom1,FBoneTransform Atom2,float Alpha)
```

AST · строки 88–94

```
90 Объявляет — FBoneTransform Blended;
91 Записывает в Blended.Location значение lerp(Atom1.Location, Atom2.Location, Alpha)
92 Записывает в Blended.Rotation значение QuatSlerpApproximate(Atom1.Rotation, Atom2.Rotation, Alpha)
93 Возвращает Blended
```

<a id="sym-918451"></a>

## MakeBoneTransformWithScale

Shaders/Private/BoneTransform.ush, строка 98 · function

```
FBoneTransformWithScale MakeBoneTransformWithScale(FQuat Rotation,float3 Location,float3 Scale)
```

AST · строки 98–105

```
100 Объявляет — FBoneTransformWithScale Transform;
101 Записывает в Transform.Rotation значение Rotation
102 Записывает в Transform.Location значение Location
103 Записывает в Transform.Scale значение Scale
104 Возвращает Transform
```

<a id="sym-918452"></a>

## MakeBoneTransformWithScaleIdentity

Shaders/Private/BoneTransform.ush, строка 107 · function

```
FBoneTransformWithScale MakeBoneTransformWithScaleIdentity()
```

AST · строки 107–110

```
109 Возвращает MakeBoneTransformWithScale(QuatIdentity(), float3(0.0f, 0.0f, 0.0f), float3(1.0f, 1.0f, 1.0f))
```

<a id="sym-918453"></a>

## MultiplyBoneTransformWithScale

Shaders/Private/BoneTransform.ush, строка 112 · function

```
FBoneTransformWithScale MultiplyBoneTransformWithScale(FBoneTransformWithScale Atom1,FBoneTransformWithScale Atom2)
```

AST · строки 112–119

```
115 Объявляет — FQuat Rotation = QuatMultiply(Atom2.Rotation, Atom1.Rotation);
116 Объявляет — float3 Location = QuatRotateVector(Atom2.Rotation, Atom2.Scale * Atom1.Location) + Atom2.Location;
117 Объявляет — float3 Scale = Atom1.Scale * Atom2.Scale;
118 Возвращает MakeBoneTransformWithScale(Rotation, Location, Scale)
```

<a id="sym-918454"></a>

## MatrixFromBoneTransformWithScale

Shaders/Private/BoneTransform.ush, строка 121 · function

```
float4x4 MatrixFromBoneTransformWithScale(FBoneTransformWithScale Transform)
```

AST · строки 121–135

```
123 Объявляет — float3x3 RotationMatrix = QuatToMatrix(Transform.Rotation);
125 Обновляет RotationMatrix[0] операцией *= с Transform.Scale.xxx
126 Обновляет RotationMatrix[1] операцией *= с Transform.Scale.yyy
127 Обновляет RotationMatrix[2] операцией *= с Transform.Scale.zzz
129 Объявляет — float4x4 OutMatrix;
130 Записывает в OutMatrix[0] значение float4(RotationMatrix[0], 0.0)
131 Записывает в OutMatrix[1] значение float4(RotationMatrix[1], 0.0)
132 Записывает в OutMatrix[2] значение float4(RotationMatrix[2], 0.0)
133 Записывает в OutMatrix[3] значение float4(Transform.Location, 1.0)
134 Возвращает OutMatrix
```

<a id="sym-918455"></a>

## BlendBoneTransformsWithScale

Shaders/Private/BoneTransform.ush, строка 137 · function

```
FBoneTransformWithScale BlendBoneTransformsWithScale(FBoneTransformWithScale Atom1,FBoneTransformWithScale Atom2,float Alpha)
```

AST · строки 137–144

```
139 Объявляет — FBoneTransformWithScale Blended;
140 Записывает в Blended.Location значение lerp(Atom1.Location, Atom2.Location, Alpha)
141 Записывает в Blended.Rotation значение QuatSlerpApproximate(Atom1.Rotation, Atom2.Rotation, Alpha)
142 Записывает в Blended.Scale значение lerp(Atom1.Scale, Atom2.Scale, Alpha)
143 Возвращает Blended
```

<a id="sym-918456"></a>

## MakeBoneTransformWithUniformScale

Shaders/Private/BoneTransform.ush, строка 148 · function

```
FBoneTransformWithUniformScale MakeBoneTransformWithUniformScale(FQuat Rotation,float3 Location,float Scale)
```

AST · строки 148–155

```
150 Объявляет — FBoneTransformWithUniformScale Transform;
151 Записывает в Transform.Rotation значение Rotation
152 Записывает в Transform.Location значение Location
153 Записывает в Transform.Scale значение Scale
154 Возвращает Transform
```

<a id="sym-918457"></a>

## MakeBoneTransformWithUniformScaleIdentity

Shaders/Private/BoneTransform.ush, строка 157 · function

```
FBoneTransformWithUniformScale MakeBoneTransformWithUniformScaleIdentity()
```

AST · строки 157–160

```
159 Возвращает MakeBoneTransformWithUniformScale(QuatIdentity(), float3(0.0f, 0.0f, 0.0f), 1.0)
```

<a id="sym-918458"></a>

## MultiplyBoneTransformWithUniformScale

Shaders/Private/BoneTransform.ush, строка 162 · function

```
FBoneTransformWithUniformScale MultiplyBoneTransformWithUniformScale(FBoneTransformWithUniformScale Atom1,FBoneTransformWithUniformScale Atom2)
```

AST · строки 162–169

```
165 Объявляет — FQuat Rotation = QuatMultiply(Atom2.Rotation, Atom1.Rotation);
166 Объявляет — float3 Location = QuatRotateVector(Atom2.Rotation, Atom2.Scale * Atom1.Location) + Atom2.Location;
167 Объявляет — float Scale = Atom1.Scale * Atom2.Scale;
168 Возвращает MakeBoneTransformWithUniformScale(Rotation, Location, Scale)
```

<a id="sym-918459"></a>

## MatrixFromBoneTransformWithUniformScale

Shaders/Private/BoneTransform.ush, строка 171 · function

```
float4x4 MatrixFromBoneTransformWithUniformScale(FBoneTransformWithUniformScale Transform)
```

AST · строки 171–185

```
173 Объявляет — float3x3 RotationMatrix = QuatToMatrix(Transform.Rotation);
175 Обновляет RotationMatrix[0] операцией *= с Transform.Scale
176 Обновляет RotationMatrix[1] операцией *= с Transform.Scale
177 Обновляет RotationMatrix[2] операцией *= с Transform.Scale
179 Объявляет — float4x4 OutMatrix;
180 Записывает в OutMatrix[0] значение float4(RotationMatrix[0], 0.0)
181 Записывает в OutMatrix[1] значение float4(RotationMatrix[1], 0.0)
182 Записывает в OutMatrix[2] значение float4(RotationMatrix[2], 0.0)
183 Записывает в OutMatrix[3] значение float4(Transform.Location, 1.0)
184 Возвращает OutMatrix
```

<a id="sym-918460"></a>

## BlendBoneTransformsWithUniformScale

Shaders/Private/BoneTransform.ush, строка 187 · function

```
FBoneTransformWithUniformScale BlendBoneTransformsWithUniformScale(FBoneTransformWithUniformScale Atom1,FBoneTransformWithUniformScale Atom2,float Alpha)
```

AST · строки 187–194

```
189 Объявляет — FBoneTransformWithUniformScale Blended;
190 Записывает в Blended.Location значение lerp(Atom1.Location, Atom2.Location, Alpha)
191 Записывает в Blended.Rotation значение QuatSlerpApproximate(Atom1.Rotation, Atom2.Rotation, Alpha)
192 Записывает в Blended.Scale значение lerp(Atom1.Scale, Atom2.Scale, Alpha)
193 Возвращает Blended
```

<a id="sym-918461"></a>

## ApplyAdditiveLocalSpace

Shaders/Private/BoneTransform.ush, строка 196 · function

```
FBoneTransformWithUniformScale ApplyAdditiveLocalSpace(FBoneTransformWithUniformScale Base,FBoneTransformWithUniformScale Additive,float Weight)
```

AST · строки 196–205

```
198 Объявляет — FQuat AdditiveRotation = QuatSlerpApproximate(QuatIdentity(), Additive.Rotation, Weight);
200 Объявляет — FBoneTransformWithUniformScale Result;
201 Записывает в Result.Rotation значение QuatNormalize(QuatMultiply(AdditiveRotation, Base.Rotation))
202 Записывает в Result.Location значение Base.Location + Weight * Additive.Location
203 Записывает в Result.Scale значение Base.Scale * lerp(1.0, Additive.Scale, Weight)
204 Возвращает Result
```

<a id="sym-918462"></a>

## Burley_Profile

Shaders/Private/BurleyNormalizedSSSCommon.ush, строка 10 · function

```
float3 Burley_Profile(float Radius,float3 Albedo,float3 S3D,float L)
```

AST · строки 10–17

```
12 Объявляет — float3 D = 1 / S3D;
13 Объявляет — float R = Radius / L;
14 Объявляет — const float Inv8Pi = 1.0 / (8 * PI);
15 Объявляет — float3 NegRbyD = -R / D;
16 Возвращает Albedo * max((exp(NegRbyD) + exp(NegRbyD / 3.0)) / (D*L)*Inv8Pi, 0)
```

<a id="sym-918463"></a>

## GetDiffuseReflectProfile

Shaders/Private/BurleyNormalizedSSSCommon.ush, строка 23 · function

```
float GetDiffuseReflectProfile(float D,float Radius)
```

AST · строки 23–30

```
27 Объявляет — const float Inv8Pi = 1.0 / (8 * PI);
28 Объявляет — float NegRbyD = -Radius / D;
29 Возвращает (exp(NegRbyD) + exp(NegRbyD / 3.0)) / (D*Radius)*Inv8Pi
```

<a id="sym-918464"></a>

## GetDiffuseReflectProfileWithDiffuseMeanFreePath

Shaders/Private/BurleyNormalizedSSSCommon.ush, строка 32 · function

```
float3 GetDiffuseReflectProfileWithDiffuseMeanFreePath(float3 L,float3 S3D,float Radius)
```

AST · строки 32–40

```
35 Объявляет — float3 D = 1 / S3D;
36 Объявляет — float3 R = Radius / L;
37 Объявляет — const float Inv8Pi = 1.0 / (8 * PI);
38 Объявляет — float3 NegRbyD = -R / D;
39 Возвращает max((exp(NegRbyD) + exp(NegRbyD / 3.0)) / (D * L) * Inv8Pi, 0.000000000001f /*Fix color shift due to precision issue for substrate per-pixel MFP SSS*/)
```

<a id="sym-918465"></a>

## GetComponentForScalingFactorEstimation

Shaders/Private/BurleyNormalizedSSSCommon.ush, строка 42 · function

```
float GetComponentForScalingFactorEstimation(float4 SurfaceAlbedo)
```

AST · строки 42–45

```
44 Возвращает SurfaceAlbedo.a
```

<a id="sym-918466"></a>

## GetDiffuseMeanFreePathForSampling

Shaders/Private/BurleyNormalizedSSSCommon.ush, строка 47 · function

```
float GetDiffuseMeanFreePathForSampling(float4 DiffuseMeanFreePath)
```

AST · строки 47–50

```
49 Возвращает DiffuseMeanFreePath.a
```

<a id="sym-918467"></a>

## GetPerpendicularScalingFactor

Shaders/Private/BurleyNormalizedSSSCommon.ush, строка 56 · function

```
float GetPerpendicularScalingFactor(float SurfaceAlbedo)
```

AST · строки 56–61

```
59 Объявляет — float Value = abs(SurfaceAlbedo - 0.8);
60 Возвращает 1.85 - SurfaceAlbedo + 7 * Value * Value * Value
```

<a id="sym-918468"></a>

## GetPerpendicularScalingFactor3D

Shaders/Private/BurleyNormalizedSSSCommon.ush, строка 63 · function

```
float3 GetPerpendicularScalingFactor3D(float3 SurfaceAlbedo)
```

AST · строки 63–67

```
65 Объявляет — float3 Value = abs(SurfaceAlbedo - 0.8);
66 Возвращает 1.85 - SurfaceAlbedo + 7 * Value * Value * Value
```

<a id="sym-918469"></a>

## GetDiffuseSurfaceScalingFactor

Shaders/Private/BurleyNormalizedSSSCommon.ush, строка 71 · function

```
float GetDiffuseSurfaceScalingFactor(float SurfaceAlbedo)
```

AST · строки 71–75

```
73 Объявляет — float Value = SurfaceAlbedo - 0.8;
74 Возвращает 1.9 - SurfaceAlbedo + 3.5 * Value * Value
```

<a id="sym-918470"></a>

## GetDiffuseSurfaceScalingFactor3D

Shaders/Private/BurleyNormalizedSSSCommon.ush, строка 77 · function

```
float3 GetDiffuseSurfaceScalingFactor3D(float3 SurfaceAlbedo)
```

AST · строки 77–81

```
79 Объявляет — float3 Value = SurfaceAlbedo - 0.8;
80 Возвращает 1.9 - SurfaceAlbedo + 3.5 * Value * Value
```

<a id="sym-918471"></a>

## GetSearchLightDiffuseScalingFactor

Shaders/Private/BurleyNormalizedSSSCommon.ush, строка 85 · function

```
float GetSearchLightDiffuseScalingFactor(float SurfaceAlbedo)
```

AST · строки 85–89

```
87 Объявляет — float Value = SurfaceAlbedo - 0.33;
88 Возвращает 3.5 + 100 * Value * Value * Value * Value
```

<a id="sym-918472"></a>

## GetSearchLightDiffuseScalingFactor3D

Shaders/Private/BurleyNormalizedSSSCommon.ush, строка 91 · function

```
float3 GetSearchLightDiffuseScalingFactor3D(float3 SurfaceAlbedo)
```

AST · строки 91–95

```
93 Объявляет — float3 Value = SurfaceAlbedo - 0.33;
94 Возвращает 3.5 + 100 * Value * Value * Value * Value
```

<a id="sym-918473"></a>

## GetMFPFromDMFPCoeff

Shaders/Private/BurleyNormalizedSSSCommon.ush, строка 105 · function

```
float3 GetMFPFromDMFPCoeff(float3 DMFPSurfaceAlbedo,float3 MFPSurfaceAlbedo,float Dmfp2MfpMagicNumber=0.6f)
```

AST · строки 105–108

```
107 Возвращает Dmfp2MfpMagicNumber * GetPerpendicularScalingFactor3D(MFPSurfaceAlbedo) / GetSearchLightDiffuseScalingFactor3D(DMFPSurfaceAlbedo)
```

<a id="sym-918474"></a>

## GetMFPFromDMFPApprox

Shaders/Private/BurleyNormalizedSSSCommon.ush, строка 110 · function

```
float3 GetMFPFromDMFPApprox(float3 SurfaceAlbedo,float3 TargetSurfaceAlbedo,float3 DMFP)
```

AST · строки 110–113

```
112 Возвращает GetMFPFromDMFPCoeff(SurfaceAlbedo, TargetSurfaceAlbedo) * DMFP
```

<a id="sym-918475"></a>

## GetDMFPFromMFPApprox

Shaders/Private/BurleyNormalizedSSSCommon.ush, строка 115 · function

```
float3 GetDMFPFromMFPApprox(float3 SurfaceAlbedo,float3 MFP)
```

AST · строки 115–119

```
117 Объявляет — float3 MFPFromDMFPCoeff = GetMFPFromDMFPCoeff(SurfaceAlbedo, SurfaceAlbedo);
118 Возвращает MFP / MFPFromDMFPCoeff
```

<a id="sym-918476"></a>

## GetSubsurfaceProfileMFPInCm

Shaders/Private/BurleyNormalizedSSSCommon.ush, строка 122 · function

```
float4 GetSubsurfaceProfileMFPInCm(int SubsurfaceProfileInt)
```

AST · строки 122–128

```
124 Объявляет — float4 DMFP = GetSubsurfaceProfileDMFPInCm(SubsurfaceProfileInt);
125 Объявляет — float4 SurfaceAlbedo = GetSubsurfaceProfileSurfaceAlbedo(SubsurfaceProfileInt);
127 Возвращает float4(GetMFPFromDMFPApprox(SurfaceAlbedo.xyz, SurfaceAlbedo.xyz, DMFP.xyz),0.0f)
```

<a id="sym-918477"></a>

## GetScalingFactor

Shaders/Private/BurleyNormalizedSSSCommon.ush, строка 130 · function

```
float GetScalingFactor(float A)
```

AST · строки 130–140

```
132 Ветка препроцессора — #if LIGHT_PERPENDICULAR
133   Объявляет — float S = GetPerpendicularScalingFactor(A);
134   Ветка препроцессора — #elif (LIGHT_DIFFUSESURFACE)
135     Объявляет — float S = GetDiffuseSurfaceScalingFactor(A);
136     Ветка препроцессора — #elif (LIGHT_PERPENDICULAR_DIFFUSE_SURFACE)
137       Объявляет — float S = GetSearchLightDiffuseScalingFactor(A);
139 Возвращает S
```

<a id="sym-918478"></a>

## GetScalingFactor3D

Shaders/Private/BurleyNormalizedSSSCommon.ush, строка 142 · function

```
float3 GetScalingFactor3D(float3 SurfaceAlbedo)
```

AST · строки 142–152

```
144 Ветка препроцессора — #if LIGHT_PERPENDICULAR
145   Объявляет — float3 S3D = GetPerpendicularScalingFactor3D(SurfaceAlbedo);
146   Ветка препроцессора — #elif (LIGHT_DIFFUSESURFACE)
147     Объявляет — float3 S3D = GetDiffuseSurfaceScalingFactor3D(SurfaceAlbedo);
148     Ветка препроцессора — #elif (LIGHT_PERPENDICULAR_DIFFUSE_SURFACE)
149       Объявляет — float3 S3D = GetSearchLightDiffuseScalingFactor3D(SurfaceAlbedo);
151 Возвращает S3D
```

<a id="sym-918479"></a>

## GetCDF3D

Shaders/Private/BurleyNormalizedSSSCommon.ush, строка 154 · function

```
float3 GetCDF3D(float3 D,float X)
```

AST · строки 154–157

```
156 Возвращает 1 - 0.25 * exp(-X / D) - 0.75 * exp(-X / (3 * D))
```

<a id="sym-918480"></a>

## GetCDF

Shaders/Private/BurleyNormalizedSSSCommon.ush, строка 159 · function

```
float GetCDF(float D,float X,float XI)
```

AST · строки 159–162

```
161 Возвращает 1 - 0.25*exp(-X / D) - 0.75*exp(-X / (3 * D)) - XI
```

<a id="sym-918481"></a>

## GetCDFDeriv1

Shaders/Private/BurleyNormalizedSSSCommon.ush, строка 163 · function

```
float GetCDFDeriv1(float D,float X)
```

AST · строки 163–166

```
165 Возвращает 0.25 / D * (exp(-X / D) + exp(-X / (3 * D)))
```

<a id="sym-918482"></a>

## GetCDFDeriv1InversD

Shaders/Private/BurleyNormalizedSSSCommon.ush, строка 167 · function

```
float GetCDFDeriv1InversD(float InvD,float X)
```

AST · строки 167–170

```
169 Возвращает 0.25 * InvD * (exp(-X*InvD)+exp(-3*X*InvD))
```

<a id="sym-918483"></a>

## GetCDFDeriv2

Shaders/Private/BurleyNormalizedSSSCommon.ush, строка 172 · function

```
float GetCDFDeriv2(float D,float X)
```

AST · строки 172–175

```
174 Возвращает exp(-X / D)*(-0.0833333*exp(2 * X / (3 * D)) - 0.25) / (D*D)
```

<a id="sym-918484"></a>

## RadiusRootFindAnalytic

Shaders/Private/BurleyNormalizedSSSCommon.ush, строка 177 · function

```
float RadiusRootFindAnalytic(float D,float RandomNumber)
```

AST · строки 177–197

```
192 Объявляет — float U = 1 - RandomNumber;
193 Объявляет — float G = 1.0f + 4*U*(2*U + sqrt(1+4*U*U));
194 Объявляет — float Inv3 = 1.0f / 3.0f;
195 Объявляет — float X = D * (3 * log( (1+pow(G,-Inv3)+pow(G,Inv3))/(4*U)));
196 Возвращает X
```

<a id="sym-918485"></a>

## RadiusRootFinding

Shaders/Private/BurleyNormalizedSSSCommon.ush, строка 205 · function

```
float RadiusRootFinding(float D,float RandomNumber,float X0)
```

AST с фрагментами · строки 205–224

```
212 Объявляет — const int NumOfIteration = 10;
213 Объявляет — float Xn = X0;
215 Объявляет — UNROLL for (int i = 0;
215 Операция — i < NumOfIteration
215 Фрагмент с неоднозначным синтаксисом — ++i)
217 Объявляет — float Fx = GetCDF(D, Xn, RandomNumber);
218 Объявляет — float DFx = GetCDFDeriv1(D, Xn);
219 Объявляет — float DFxx = GetCDFDeriv2(D, Xn);
220 Записывает в Xn значение Xn - 2 * Fx*DFx / (2 * DFx*DFx - Fx * DFxx)
223 Возвращает Xn
```

<a id="sym-918486"></a>

## RadiusRootFindByApproximation

Shaders/Private/BurleyNormalizedSSSCommon.ush, строка 227 · function

```
float RadiusRootFindByApproximation(float D,float RandomNumber)
```

AST · строки 227–230

```
229 Возвращает D * ((2 - 2.6)*RandomNumber - 2)*log(1 - RandomNumber)
```

<a id="sym-918487"></a>

## GetPdf

Shaders/Private/BurleyNormalizedSSSCommon.ush, строка 233 · function

```
float GetPdf(float Radius,float L,float S)
```

AST · строки 233–240

```
238 Объявляет — float Pdf = GetCDFDeriv1(L / S, Radius);
239 Возвращает max(Pdf, CLAMP_PDF)
```

<a id="sym-918488"></a>

## GetPdfInvD

Shaders/Private/BurleyNormalizedSSSCommon.ush, строка 242 · function

```
float GetPdfInvD(float Radius,float InvD)
```

AST · строки 242–246

```
244 Объявляет — float Pdf = GetCDFDeriv1InversD(InvD,Radius);
245 Возвращает max(Pdf, CLAMP_PDF)
```

<a id="sym-918489"></a>

## InternalGetBurleyTransmissionProfile

Shaders/Private/BurleyNormalizedSSSCommon.ush, строка 270 · function

```
float3 InternalGetBurleyTransmissionProfile(float3 SubsurfaceAlebdo,float3 MeanFreePathInCm,float ThicknessInCm)
```

AST · строки 270–281

```
276 Объявляет — const float3 ScalingFactor = GetPerpendicularScalingFactor3D(SubsurfaceAlebdo);
277 Объявляет — const float3 r = ThicknessInCm / MeanFreePathInCm.xyz;
278 Объявляет — const float3 Output = 0.25 * SubsurfaceAlebdo * (exp(-ScalingFactor * r) + 3 * exp(-ScalingFactor * r / 3));
280 Возвращает Output
```

<a id="sym-918490"></a>

## GetBurleyTransmission

Shaders/Private/BurleyNormalizedSSSCommon.ush, строка 283 · function

```
float3 GetBurleyTransmission(float3 SubsurfaceAlebdo,float3 MeanFreePathInCm,float ThicknessInCm)
```

AST · строки 283–290

```
288 Объявляет — const float TransmissionMFPScaleFactor = 100.f;
289 Возвращает InternalGetBurleyTransmissionProfile(SubsurfaceAlebdo, MeanFreePathInCm * TransmissionMFPScaleFactor, ThicknessInCm)
```

<a id="sym-918491"></a>

## GetBurleyTransmissionProfile

Shaders/Private/BurleyNormalizedSSSCommon.ush, строка 292 · function

```
float3 GetBurleyTransmissionProfile(float3 SubsurfaceAlebdo,float3 MeanFreePathInCm,float ThicknessInCm)
```

AST · строки 292–317

```
297 Объявляет — const float TransmissionMFPScaleFactor = 100.f;
298 Объявляет — const float3 TransmissionThroughput = InternalGetBurleyTransmissionProfile(SubsurfaceAlebdo, MeanFreePathInCm * TransmissionMFPScaleFactor, ThicknessInCm).xyz;
314 Объявляет — const float FadeDistance = 1.0f - saturate(ThicknessInCm * BSSS_TRANSMISSION_PROFILE_SIZE - SSSS_MAX_TRANSMISSION_PROFILE_DISTANCE * (BSSS_TRANSMISSION_PROFILE_SIZE - 0.5f));
316 Возвращает TransmissionThroughput * FadeDistance
```

<a id="sym-918492"></a>

## MakeUint8

Shaders/Private/ByteBuffer.usf, строка 45 · function

```
FUint8 MakeUint8(uint InValue)
```

AST · строки 45–49

```
47 Объявляет — const FUint8 Uint8Value = {InValue,InValue,InValue,InValue,InValue,InValue,InValue,InValue };
48 Возвращает Uint8Value
```

<a id="sym-918493"></a>

## LoadAndIncrementOffset

Shaders/Private/ByteBuffer.ush, строка 5 · function

```
void LoadAndIncrementOffset(inout uint Value,ByteAddressBuffer InBuffer,inout uint Offset)
```

AST · строки 5–9

```
7 Записывает в Value значение InBuffer.Load(Offset)
8 Обновляет Offset операцией += с 4
```

<a id="sym-918494"></a>

## LoadAndIncrementOffset

Shaders/Private/ByteBuffer.ush, строка 11 · function

```
void LoadAndIncrementOffset(inout uint2 Value,ByteAddressBuffer InBuffer,inout uint Offset)
```

AST · строки 11–15

```
13 Записывает в Value значение InBuffer.Load2(Offset)
14 Обновляет Offset операцией += с 8
```

<a id="sym-918495"></a>

## LoadAndIncrementOffset

Shaders/Private/ByteBuffer.ush, строка 17 · function

```
void LoadAndIncrementOffset(inout uint3 Value,ByteAddressBuffer InBuffer,inout uint Offset)
```

AST · строки 17–21

```
19 Записывает в Value значение InBuffer.Load3(Offset)
20 Обновляет Offset операцией += с 12
```

<a id="sym-918496"></a>

## LoadAndIncrementOffset

Shaders/Private/ByteBuffer.ush, строка 23 · function

```
void LoadAndIncrementOffset(inout uint4 Value,ByteAddressBuffer InBuffer,inout uint Offset)
```

AST · строки 23–27

```
25 Записывает в Value значение InBuffer.Load4(Offset)
26 Обновляет Offset операцией += с 16
```

<a id="sym-918497"></a>

## LoadAndIncrementOffset

Shaders/Private/ByteBuffer.ush, строка 29 · function

```
void LoadAndIncrementOffset(inout float Value,ByteAddressBuffer InBuffer,inout uint Offset)
```

AST · строки 29–34

```
31 Объявляет — uint UintValue;
32 Вызывает LoadAndIncrementOffset(UintValue, InBuffer, Offset)
33 Записывает в Value значение asfloat(UintValue)
```

<a id="sym-918498"></a>

## LoadAndIncrementOffset

Shaders/Private/ByteBuffer.ush, строка 36 · function

```
void LoadAndIncrementOffset(inout float2 Value,ByteAddressBuffer InBuffer,inout uint Offset)
```

AST · строки 36–41

```
38 Объявляет — uint2 UintValue;
39 Вызывает LoadAndIncrementOffset(UintValue, InBuffer, Offset)
40 Записывает в Value значение asfloat(UintValue)
```

<a id="sym-918499"></a>

## LoadAndIncrementOffset

Shaders/Private/ByteBuffer.ush, строка 43 · function

```
void LoadAndIncrementOffset(inout float3 Value,ByteAddressBuffer InBuffer,inout uint Offset)
```

AST · строки 43–48

```
45 Объявляет — uint3 UintValue;
46 Вызывает LoadAndIncrementOffset(UintValue, InBuffer, Offset)
47 Записывает в Value значение asfloat(UintValue)
```

<a id="sym-918500"></a>

## LoadAndIncrementOffset

Shaders/Private/ByteBuffer.ush, строка 50 · function

```
void LoadAndIncrementOffset(inout float4 Value,ByteAddressBuffer InBuffer,inout uint Offset)
```

AST · строки 50–55

```
52 Объявляет — uint4 UintValue;
53 Вызывает LoadAndIncrementOffset(UintValue, InBuffer, Offset)
54 Записывает в Value значение asfloat(UintValue)
```

<a id="sym-918501"></a>

## LoadAndIncrementOffset

Shaders/Private/ByteBuffer.ush, строка 57 · function

```
void LoadAndIncrementOffset(inout float4x4 Value,ByteAddressBuffer InBuffer,inout uint Offset)
```

AST · строки 57–63

```
59 Вызывает LoadAndIncrementOffset(Value[0], InBuffer, Offset)
60 Вызывает LoadAndIncrementOffset(Value[1], InBuffer, Offset)
61 Вызывает LoadAndIncrementOffset(Value[2], InBuffer, Offset)
62 Вызывает LoadAndIncrementOffset(Value[3], InBuffer, Offset)
```

<a id="sym-918502"></a>

## StoreAndIncrementOffset

Shaders/Private/ByteBuffer.ush, строка 65 · function

```
void StoreAndIncrementOffset(uint Value,RWByteAddressBuffer OutBuffer,inout uint Offset)
```

AST · строки 65–69

```
67 Вызывает OutBuffer.Store(Offset, Value)
68 Обновляет Offset операцией += с 4
```

<a id="sym-918503"></a>

## StoreAndIncrementOffset

Shaders/Private/ByteBuffer.ush, строка 71 · function

```
void StoreAndIncrementOffset(uint2 Value,RWByteAddressBuffer OutBuffer,inout uint Offset)
```

AST · строки 71–75

```
73 Вызывает OutBuffer.Store2(Offset, Value)
74 Обновляет Offset операцией += с 8
```

<a id="sym-918504"></a>

## StoreAndIncrementOffset

Shaders/Private/ByteBuffer.ush, строка 77 · function

```
void StoreAndIncrementOffset(uint3 Value,RWByteAddressBuffer OutBuffer,inout uint Offset)
```

AST · строки 77–81

```
79 Вызывает OutBuffer.Store3(Offset, Value)
80 Обновляет Offset операцией += с 12
```

<a id="sym-918505"></a>

## StoreAndIncrementOffset

Shaders/Private/ByteBuffer.ush, строка 83 · function

```
void StoreAndIncrementOffset(uint4 Value,RWByteAddressBuffer OutBuffer,inout uint Offset)
```

AST · строки 83–87

```
85 Вызывает OutBuffer.Store4(Offset, Value)
86 Обновляет Offset операцией += с 16
```

<a id="sym-918506"></a>

## StoreAndIncrementOffset

Shaders/Private/ByteBuffer.ush, строка 89 · function

```
void StoreAndIncrementOffset(float Value,RWByteAddressBuffer OutBuffer,inout uint Offset)
```

AST · строки 89–92

```
91 Вызывает StoreAndIncrementOffset(asuint(Value), OutBuffer, Offset)
```

<a id="sym-918507"></a>

## StoreAndIncrementOffset

Shaders/Private/ByteBuffer.ush, строка 94 · function

```
void StoreAndIncrementOffset(float2 Value,RWByteAddressBuffer OutBuffer,inout uint Offset)
```

AST · строки 94–97

```
96 Вызывает StoreAndIncrementOffset(asuint(Value), OutBuffer, Offset)
```

<a id="sym-918508"></a>

## StoreAndIncrementOffset

Shaders/Private/ByteBuffer.ush, строка 99 · function

```
void StoreAndIncrementOffset(float3 Value,RWByteAddressBuffer OutBuffer,inout uint Offset)
```

AST · строки 99–102

```
101 Вызывает StoreAndIncrementOffset(asuint(Value), OutBuffer, Offset)
```

<a id="sym-918509"></a>

## StoreAndIncrementOffset

Shaders/Private/ByteBuffer.ush, строка 104 · function

```
void StoreAndIncrementOffset(float4 Value,RWByteAddressBuffer OutBuffer,inout uint Offset)
```

AST · строки 104–107

```
106 Вызывает StoreAndIncrementOffset(asuint(Value), OutBuffer, Offset)
```

<a id="sym-918510"></a>

## StoreAndIncrementOffset

Shaders/Private/ByteBuffer.ush, строка 109 · function

```
void StoreAndIncrementOffset(float4x4 Value,RWByteAddressBuffer OutBuffer,inout uint Offset)
```

AST · строки 109–115

```
111 Вызывает StoreAndIncrementOffset(Value[0], OutBuffer, Offset)
112 Вызывает StoreAndIncrementOffset(Value[1], OutBuffer, Offset)
113 Вызывает StoreAndIncrementOffset(Value[2], OutBuffer, Offset)
114 Вызывает StoreAndIncrementOffset(Value[3], OutBuffer, Offset)
```

<a id="sym-918511"></a>

## ClipToHorizon

Shaders/Private/CapsuleLight.ush, строка 14 · function

```
void ClipToHorizon(inout float3 Line0,inout float3 Line1,float3 N)
```

AST · строки 14–20

```
16 Объявляет — float NoP0 = dot( N, Line0 );
17 Объявляет — float NoP1 = dot( N, Line1 );
18 Если ( NoP0 < 0 )
18   Записывает в Line0 значение ( Line0 * NoP1 - Line1 * NoP0 ) / ( NoP1 - NoP0 )
19 Если ( NoP1 < 0 )
19   Записывает в Line1 значение ( -Line0 * NoP1 + Line1 * NoP0 ) / ( -NoP1 + NoP0 )
```

<a id="sym-918512"></a>

## ClosestPointLineToPoint

Shaders/Private/CapsuleLight.ush, строка 23 · function

```
float3 ClosestPointLineToPoint(float3 Line0,float3 Line1,float Length)
```

AST · строки 23–27

```
25 Объявляет — float3 Line01 = Line1 - Line0;
26 Возвращает Line0 + Line01 * saturate( -dot( Line01, Line0 ) / Pow2( Length ) )
```

<a id="sym-918513"></a>

## ClosestPointLineToRay

Shaders/Private/CapsuleLight.ush, строка 30 · function

```
float3 ClosestPointLineToRay(float3 Line0,float3 Line1,float Length,float3 R)
```

AST · строки 30–42

```
32 Объявляет — float3 L0 = Line0;
33 Объявляет — float3 L1 = Line1;
34 Объявляет — float3 Line01 = Line1 - Line0;
37 Объявляет — float A = Square( Length );
38 Объявляет — float B = dot( R, Line01 );
39 Объявляет — float t = saturate( dot( Line0, B*R - Line01 ) / (A - B*B) );
41 Возвращает Line0 + t * Line01
```

<a id="sym-918514"></a>

## SmallestAnglePointOnLineToRay

Shaders/Private/CapsuleLight.ush, строка 44 · function

```
float3 SmallestAnglePointOnLineToRay(float3 Line0,float3 Line1,float Length,float3 R)
```

AST · строки 44–58

```
46 Объявляет — float3 L0 = Line0;
47 Объявляет — float3 L1 = Line1;
48 Объявляет — float3 Line01 = Line1 - Line0;
50 Объявляет — float A = Square( Length );
51 Объявляет — float B = 2 * dot( Line0, Line01 );
52 Объявляет — float C = dot( Line0, Line0 );
53 Объявляет — float D = dot( R, Line0 );
54 Объявляет — float E = dot( R, Line01 );
55 Объявляет — float t = saturate( (B*D - 2*C*E) / (B*E - 2*A*D) );
57 Возвращает Line0 + t * Line01
```

<a id="sym-918515"></a>

## LineIrradiance

Shaders/Private/CapsuleLight.ush, строка 60 · function

```
void LineIrradiance(float3 Line0,float3 Line1,float DistanceBiasSqr,out float CosSubtended,out float Falloff,out half3 L)
```

AST · строки 60–71

```
62 Объявляет — float LengthSqr0 = dot( Line0, Line0 );
63 Объявляет — float LengthSqr1 = dot( Line1, Line1 );
64 Объявляет — float InvLength0 = rsqrt( LengthSqr0 );
65 Объявляет — float InvLength1 = rsqrt( LengthSqr1 );
66 Объявляет — float InvLength01 = InvLength0 * InvLength1;
68 Записывает в CosSubtended значение dot( Line0, Line1 ) * InvLength01
69 Записывает в Falloff значение InvLength01 / ( CosSubtended * 0.5 + 0.5 + DistanceBiasSqr * InvLength01 )
70 Записывает в L значение 0.5 * ( Line0 * InvLength0 + Line1 * InvLength1 )
```

<a id="sym-918516"></a>

## SphereHorizonCosWrap

Shaders/Private/CapsuleLight.ush, строка 74 · function

```
float SphereHorizonCosWrap(float NoL,float SinAlphaSqr)
```

AST · строки 74–107

```
76 Ветка препроцессора — #if 1
77   Объявляет — float SinAlpha = sqrt( SinAlphaSqr );
79   Если ( NoL < SinAlpha )
81     Записывает в NoL значение max( NoL, -SinAlpha )
82     Ветка препроцессора — #if 0
84       Объявляет — float CosBeta = NoL;
85       Объявляет — float SinBeta = sqrt( 1 - CosBeta * CosBeta );
86       Объявляет — float TanBeta = SinBeta / CosBeta;
88       Объявляет — float x = sqrt( 1 / SinAlphaSqr - 1 );
89       Объявляет — float y = -x / TanBeta;
90       Объявляет — float z = SinBeta * sqrt(1 - y*y);
92       Записывает в NoL значение NoL * acos(y) - x * z + atan( z / x ) / SinAlphaSqr
93       Обновляет NoL операцией /= с PI
94       Ветка препроцессора — #else
99         Записывает в NoL значение Pow2( SinAlpha + NoL ) / ( 4 * SinAlpha )
102   Ветка препроцессора — #else
103     Записывает в NoL значение saturate( ( NoL + SinAlphaSqr ) / ( 1 + SinAlphaSqr ) )
106 Возвращает NoL
```

<a id="sym-918517"></a>

## IntegrateLight

Shaders/Private/CapsuleLightIntegrate.ush, строка 13 · function

```
float IntegrateLight(FCapsuleLight Capsule,bool bInverseSquared)
```

AST с фрагментами · строки 13–34

```
15 Объявляет — float Falloff;
17 Объявляет — BRANCH if( Capsule.Length > 0 )
20 Объявляет — float LineCosSubtended = 1;
21 Объявляет — half3 L;
22 Вызывает LineIrradiance( Capsule.LightPos[0], Capsule.LightPos[1], Capsule.DistBiasSqr, LineCosSubtended, Falloff, L )
24 Операция — else { float3 ToLight = Capsule.LightPos[0]
27 Объявляет — float DistSqr = dot( ToLight, ToLight );
28 Записывает в Falloff значение rcp( DistSqr + Capsule.DistBiasSqr )
```

<a id="sym-918518"></a>

## CreateAreaLight

Shaders/Private/CapsuleLightIntegrate.ush, строка 36 · function

```
FAreaLight CreateAreaLight(float Roughness,half3 N,half3 V,FCapsuleLight Capsule,bool bInverseSquared)
```

AST с фрагментами · строки 36–105

```
38 Объявляет — FAreaLight AreaLight = InitAreaLight();
46 Объявляет — BRANCH if( Capsule.Length > 0 )
49 Вызывает LineIrradiance( Capsule.LightPos[0], Capsule.LightPos[1], Capsule.DistBiasSqr, AreaLight.LineCosSubtended, AreaLight.Falloff, AreaLight.DiffuseL )
50 Записывает в AreaLight.NoL значение dot( N, AreaLight.DiffuseL )
51 Записывает в AreaLight.DiffuseL значение normalize( AreaLight.DiffuseL )
53 Операция — else { float DistSqr = dot( Capsule.LightPos[0], Capsule.LightPos[0] ); AreaLight.Falloff = rcp( DistSqr + Capsule.DistBiasSqr ); AreaLight.DiffuseL = Capsule.LightPos[0] * rsqrt( DistSqr ); AreaLight.NoL = dot( N, AreaLight.DiffuseL )
```

<a id="sym-918519"></a>

## IntegrateBxDF

Shaders/Private/CapsuleLightIntegrate.ush, строка 108 · function

```
FDirectLighting IntegrateBxDF(FGBufferData GBuffer,half3 N,half3 V,FCapsuleLight Capsule,FShadowTerms Shadow,bool bInverseSquared)
```

AST · строки 108–113

```
110 Записывает в GBuffer.Roughness значение max( GBuffer.Roughness, View.MinRoughness )
111 Объявляет — FAreaLight AreaLight = CreateAreaLight(GBuffer.Roughness, N, V, Capsule, bInverseSquared);
112 Возвращает IntegrateBxDF( GBuffer, N, V, AreaLight, Shadow )
```

<a id="sym-918520"></a>

## IntegrateBxDF

Shaders/Private/CapsuleLightIntegrate.ush, строка 116 · function

```
FDirectLighting IntegrateBxDF(FGBufferData GBuffer,half3 N,half3 V,FCapsuleLight Capsule,FShadowTerms Shadow,uint2 SVPos)
```

AST с фрагментами · строки 116–276

```
118 Объявляет — FDirectLighting Lighting = (FDirectLighting)0;
120 Записывает в Capsule.Radius значение max( 1, Capsule.Radius )
122 Объявляет — const float SphereArea = (4*PI) * Pow2( Capsule.Radius );
123 Объявляет — const float CylinderArea = (2*PI) * Capsule.Radius * Capsule.Length;
124 Объявляет — const float SurfaceArea = SphereArea + CylinderArea;
125 Объявляет — const float SurfaceColor = 4.0 / SurfaceArea;
127 Объявляет — float3 ToLight = 0.5 * ( Capsule.LightPos[0] + Capsule.LightPos[1] );
128 Объявляет — float3 CapsuleAxis = normalize( Capsule.LightPos[1] - Capsule.LightPos[0] );
130 Объявляет — float DistanceSqr = dot( ToLight, ToLight );
131 Объявляет — float3 ConeAxis = ToLight * rsqrt( DistanceSqr );
132 Объявляет — float SineConeSqr = saturate(Pow2(Capsule.Radius) / DistanceSqr);
134 Объявляет — FCapsuleSphericalBounds CapsuleBounds = CapsuleGetSphericalBounds(ToLight, CapsuleAxis, Capsule.Radius, Capsule.Length);
136 Объявляет — const uint NumSets = 3;
137 Объявляет — const uint NumSamples[ NumSets ] = { 0, // Cosine hemisphere 16, // GGX 16, // Light area };
144 Объявляет — UNROLL for( uint Set = 0;
145 Операция — Set < NumSets
145 Фрагмент с неоднозначным синтаксисом — Set++ )
147 Объявляет — LOOP for( uint i = 0;
148 Операция — i < NumSamples[ Set ]
148 Фрагмент с неоднозначным синтаксисом — i++ )
150 Объявляет — FRandomSequence RandSequence = RandomSequenceCreate( uint3( SVPos.xy, View.StateFrameIndex ), i, NumSamples[ Set ] );
151 Записывает в RandSequence.SampleSeed значение StrongIntegerHash( Set )
153 Объявляет — float2 E = RandSequence.Get2D();
155 Объявляет — float3 L, H;
156 Если ( Set == 0 )
158   Записывает в L значение TangentToWorld( CosineSampleHemisphere( E ).xyz, N )
159   Записывает в H значение normalize(V + L)
161 Иначе
161   Если ( Set == 1 )
163     Записывает в H значение TangentToWorld( ImportanceSampleGGX( E, Pow4(GBuffer.Roughness) ).xyz, N )
164     Записывает в L значение 2 * dot( V, H ) * H - V
166   Иначе
216     Если ( Capsule.Length > 0 )
218       Объявляет — float3 ToArea = SampleCapsuleBounds(CapsuleBounds, E).xyz;
219       Записывает в L значение normalize( ToArea )
220       Записывает в H значение normalize( V + L )
222     Иначе
224       Записывает в L значение TangentToWorld( UniformSampleConeRobust( E, SineConeSqr).xyz, ConeAxis )
225       Записывает в H значение normalize(V + L)
229 Объявляет — float NoL = saturate( dot(N, L) );
230 Объявляет — float NoH = saturate( dot(N, H) );
231 Объявляет — float VoH = saturate( dot(V, H) );
234 Если ( VoH > 0 )
237   Объявляет — float3 ToSphere = ClosestPointLineToRay( Capsule.LightPos[0], Capsule.LightPos[1], Capsule.Length, L );
239   Если ( length2( cross( L, ToSphere ) ) > Pow2( Capsule.Radius ) )
242     Переходит к следующей итерации — continue;
246   Объявляет — float PDF[] = { NoL / PI, D_GGX(Pow4(GBuffer.Roughness), NoH) * NoH / (4 * VoH), rcp(GetCapsuleBoundsInversePdf(L, CapsuleBounds)) };
253   Если ( Capsule.Length == 0 )
255     Записывает в PDF[2] значение 1.0 / UniformConeSolidAngle(SineConeSqr)
259   Объявляет — float InvWeight = 0;
260   Объявляет — UNROLL for( uint j = 0;
260   Операция — j < NumSets
260   Фрагмент с неоднозначным синтаксисом — j++ )
262   Обновляет InvWeight операцией += с Square( PDF[j] * NumSamples[j] )
264   Объявляет — float Weight = rcp( InvWeight ) * PDF[Set] * NumSamples[Set];
266   Объявляет — FDirectLighting LightingSample = EvaluateBxDF( GBuffer, N, V, L, NoL, Shadow );
268   Обновляет Lighting.Diffuse операцией += с SurfaceColor * Weight * LightingSample.Diffuse
269   Обновляет Lighting.Specular операцией += с SurfaceColor * Weight * LightingSample.Specular
270   Обновляет Lighting.Transmission операцией += с SurfaceColor * Weight * LightingSample.Transmission
275 Возвращает Lighting
```

<a id="sym-918521"></a>

## SqrtOneMinusX

Shaders/Private/CapsuleLightSampling.ush, строка 7 · function

```
float SqrtOneMinusX(float x)
```

AST · строки 7–10

```
9 Возвращает x < 0.01 ? 1 - x * (0.5 + x * 0.125) : sqrt(1 - x)
```

<a id="sym-918522"></a>

## GetCapsuleBoundsInversePdf

Shaders/Private/CapsuleLightSampling.ush, строка 22 · function

```
float GetCapsuleBoundsInversePdf(float3 Direction,FCapsuleSphericalBounds Bounds)
```

AST · строки 22–31

```
24 Если (Bounds.ConeSolidAngle < Bounds.SphericalRect.SolidAngle)
26   Возвращает Bounds.ConeSolidAngle
28 Объявляет — float LocalDirZ = dot(Direction, Bounds.SphericalRect.Axis[2]);
29 Объявляет — float DistanceSquared = Square(Bounds.SphericalRect.z0 / LocalDirZ);
30 Возвращает GetSphericalRectInversePdf(Direction, DistanceSquared, Bounds.SphericalRect)
```

<a id="sym-918523"></a>

## SampleCapsuleBounds

Shaders/Private/CapsuleLightSampling.ush, строка 34 · function

```
float4 SampleCapsuleBounds(FCapsuleSphericalBounds Bounds,float2 E)
```

AST · строки 34–45

```
36 Если (Bounds.ConeSolidAngle < Bounds.SphericalRect.SolidAngle)
38   Возвращает float4(TangentToWorld(UniformSampleConeRobust(E, Bounds.ConeSinThetaMax2).xyz, Bounds.ConeAxis), Bounds.ConeSolidAngle)
40 Иначе
42   Объявляет — FSphericalRectSample Result = UniformSampleSphericalRect(E, Bounds.SphericalRect);
43   Возвращает float4(Result.Direction, Result.InvPdf)
```

<a id="sym-918524"></a>

## CapsuleGetSphericalBounds

Shaders/Private/CapsuleLightSampling.ush, строка 48 · function

```
FCapsuleSphericalBounds CapsuleGetSphericalBounds(float3 Origin,float3 Axis,float Radius,float Length)
```

AST · строки 48–120

```
50 Объявляет — float h = dot(Axis, Origin);
51 Объявляет — float3 ClosestPointOnAxis = Origin - Axis * h;
53 Объявляет — float DistanceToAxisSqr = dot(ClosestPointOnAxis, ClosestPointOnAxis);
54 Объявляет — float RadiusSqr = Pow2(Radius);
56 Если (DistanceToAxisSqr <= RadiusSqr)
59   Объявляет — float3 CapCenter = Origin - Axis * Length * 0.5 * sign(h);
60   Объявляет — float LightDistanceSquared = dot(CapCenter, CapCenter);
61   Объявляет — float SinThetaMax2 = saturate(RadiusSqr / LightDistanceSquared);
63   Объявляет — FCapsuleSphericalBounds Result;
64   Записывает в Result.SphericalRect значение (FSphericalRect)0
65   Записывает в Result.SphericalRect.SolidAngle значение POSITIVE_INFINITY
66   Записывает в Result.ConeAxis значение normalize(CapCenter)
67   Записывает в Result.ConeSinThetaMax2 значение SinThetaMax2
68   Записывает в Result.ConeSolidAngle значение UniformConeSolidAngle(SinThetaMax2)
69   Возвращает Result
73 Объявляет — FRect Rect;
74 Записывает в Rect.Origin значение Origin
75 Записывает в Rect.Axis[1] значение Axis
76 Записывает в Rect.Axis[2] значение normalize(-ClosestPointOnAxis)
77 Записывает в Rect.Axis[0] значение cross(Rect.Axis[1], Rect.Axis[2])
79 Объявляет — float SinCylinderAngle = Radius * rsqrt(DistanceToAxisSqr);
81 Объявляет — float RectRadius = Radius * rsqrt(1 - Pow2(SinCylinderAngle));
83 Объявляет — float Extension[2];
84 Цикл — for (int i = 0; i < 2; i++)
86   Объявляет — float hi = Length * (i > 0 ? 0.5 : -0.5);
87   Объявляет — float3 PointPos = Origin + Axis * hi;
89   Объявляет — float InverseDist = rsqrt(dot(PointPos, PointPos));
91   Объявляет — float SinSphereAngle = saturate(Radius * InverseDist);
92   Объявляет — float CosSphereAngle = SqrtOneMinusX(Pow2(SinSphereAngle));
94   Объявляет — float CosAxisAngle = -dot(Axis, PointPos) * InverseDist;
95   Записывает в CosAxisAngle значение sign(CosAxisAngle * hi) * saturate(abs(CosAxisAngle))
96   Объявляет — float SinAxisAngle = SqrtOneMinusX(Pow2(CosAxisAngle));
98   Объявляет — float CosExtension = SinAxisAngle * CosSphereAngle + CosAxisAngle * SinSphereAngle;
99   Записывает в Extension[i] значение Radius / CosExtension
102 Объявляет — float Translate = 0.5 * (Extension[1] - Extension[0]);
103 Объявляет — float Extend = 0.5 * (Extension[0] + Extension[1]);
105 Обновляет Rect.Origin операцией += с Translate * Rect.Axis[1]
106 Записывает в Rect.Extent значение float2(RectRadius, 0.5 * Length + Extend)
109 Объявляет — float3 R0 = Rect.Origin - Rect.Axis[1] * Rect.Extent.y;
110 Объявляет — float3 R1 = Rect.Origin + Rect.Axis[1] * Rect.Extent.y;
111 Объявляет — float InvDistR0 = rsqrt(dot(R0, R0));
112 Объявляет — float InvDistR1 = rsqrt(dot(R1, R1));
114 Объявляет — FCapsuleSphericalBounds Result;
115 Записывает в Result.SphericalRect значение BuildSphericalRect(Rect)
116 Записывает в Result.ConeAxis значение normalize(lerp(R0, R1, saturate(InvDistR1 / (InvDistR0 + InvDistR1))))
117 Записывает в Result.ConeSinThetaMax2 значение saturate(0.5 - 0.5 * dot(R0, R1) * InvDistR0 * InvDistR1)
118 Записывает в Result.ConeSolidAngle значение UniformConeSolidAngle(Result.ConeSinThetaMax2)
119 Возвращает Result
```

<a id="sym-918525"></a>

## CapsuleIntersect

Shaders/Private/CapsuleLightSampling.ush, строка 125 · function

```
float CapsuleIntersect(float3 Rd,float3 Center,float3 Axis,float Radius2,float Length)
```

AST · строки 125–157

```
127 Объявляет — float3 ba = Axis;
128 Объявляет — float3 oa = -Center;
129 Объявляет — float bard = dot(ba, Rd);
130 Объявляет — float baoa = dot(ba, oa);
131 Объявляет — float rdoa = dot(Rd, oa);
132 Объявляет — float oaoa = dot(oa, oa);
133 Объявляет — float a = 1 - bard * bard;
134 Объявляет — float b = rdoa - baoa * bard;
135 Объявляет — float c = oaoa - baoa * baoa - Radius2;
136 Объявляет — float h = b * b - a * c;
137 Если (h >= 0.0)
139   Объявляет — float t = (-b - sqrt(h)) / a;
140   Объявляет — float y = baoa + t * bard;
142   Если (abs(y) < 0.5 * Length)
144     Возвращает t
148   Объявляет — float3 oc = oa - (sign(y) * 0.5 * Length) * ba;
149   Записывает в b значение dot(Rd, oc)
150   Записывает в h значение Radius2 - length2(oc - b * Rd)
151   Если (h > 0.0)
153     Возвращает -b - sqrt(h)
156 Возвращает -1.0
```

<a id="sym-918526"></a>

## CapsuleTest

Shaders/Private/CapsuleLightSampling.ush, строка 161 · function

```
float CapsuleTest(float3 Rd,float3 Center,float3 Axis,float Radius2,float Length)
```

AST · строки 161–169

```
164 Объявляет — float B = dot(Rd, Axis);
165 Объявляет — float t = clamp(dot(Center, B * Rd - Axis) / (1 - B * B), -0.5 * Length, 0.5 * Length);
166 Объявляет — float3 ToSphere = Center + t * Axis;
167 Объявляет — float3 C = cross(Rd, ToSphere);
168 Возвращает dot(C, C) <= Radius2 ? length(ToSphere) : -1.0
```

<a id="sym-918527"></a>

## DecodeLightDirectionW

Shaders/Private/CapsuleShadowShaders.usf, строка 75 · function

```
void DecodeLightDirectionW(float LightDirectionW,out float LightAngle,out float MinVisibility)
```

AST · строки 75–80

```
77 Объявляет — uint WInt = asuint(LightDirectionW);
78 Записывает в LightAngle значение f16tof32(WInt)
79 Записывает в MinVisibility значение f16tof32(WInt >> 16)
```

<a id="sym-918528"></a>

## EncodeLightDirectionW

Shaders/Private/CapsuleShadowShaders.usf, строка 82 · function

```
float EncodeLightDirectionW(float LightAngle,float MinVisibility)
```

AST · строки 82–85

```
84 Возвращает asfloat(f32tof16(LightAngle) | f32tof16(MinVisibility) << 16)
```

<a id="sym-918529"></a>

## GetLightDirectionData

Shaders/Private/CapsuleShadowShaders.usf, строка 87 · function

```
void GetLightDirectionData(uint ShapeIndex,bool bDistanceFieldCaster,out float3 LightDirection,out float LightAngle,out float MinVisibility)
```

AST · строки 87–95

```
90 Объявляет — uint BaseLightDataIndex = bDistanceFieldCaster ? NumShadowCapsules : 0;
92 Объявляет — float4 VectorValue = LightDirectionData[ShapeIndex + BaseLightDataIndex];
93 Записывает в LightDirection значение VectorValue.xyz
94 Вызывает DecodeLightDirectionW(VectorValue.w, LightAngle, MinVisibility)
```

<a id="sym-918530"></a>

## SetupTileCullingData

Shaders/Private/CapsuleShadowShaders.usf, строка 190 · function

```
void SetupTileCullingData(float SceneDepth,float MaxDepth,uint ThreadIndex,uint2 GroupId,out FTileCullingData TileCullingData0,out FTileCullingData TileCullingData1,out bool bTileShouldComputeShadowing,out uint GroupIndex)
```

AST с фрагментами · строки 190–367

```
201 Если (ThreadIndex == 0)
203   Записывает в IntegerTileMinZ значение 0x7F7FFFFF
204   Записывает в IntegerTileMaxZ значение 0
205   Записывает в IntegerTileMinZ2 значение 0x7F7FFFFF
206   Записывает в IntegerTileMaxZ2 значение 0
207   Записывает в TileNumCapsules0 значение 0
208   Записывает в TileNumCapsules1 значение 0
209   Записывает в TileNumDistanceFields0 значение 0
210   Записывает в TileNumDistanceFields1 значение 0
213 Вызывает GroupMemoryBarrierWithGroupSync()
219 Если (SceneDepth < MaxDepth)
221   Вызывает InterlockedMin(IntegerTileMinZ, asuint(SceneDepth))
222   Вызывает InterlockedMax(IntegerTileMaxZ, asuint(SceneDepth))
225 Вызывает GroupMemoryBarrierWithGroupSync()
227 Объявляет — float MinTileZ = asfloat(IntegerTileMinZ);
228 Объявляет — float MaxTileZ = asfloat(IntegerTileMaxZ);
230 Объявляет — float HalfZ = .5f * (MinTileZ + MaxTileZ);
232 Если (SceneDepth < MaxDepth)
236   Если (SceneDepth >= HalfZ)
238     Вызывает InterlockedMin(IntegerTileMinZ2, asuint(SceneDepth))
241   Если (SceneDepth <= HalfZ)
243     Вызывает InterlockedMax(IntegerTileMaxZ2, asuint(SceneDepth))
247 Вызывает GroupMemoryBarrierWithGroupSync()
249 Объявляет — float MinTileZ2 = asfloat(IntegerTileMinZ2);
250 Объявляет — float MaxTileZ2 = asfloat(IntegerTileMaxZ2);
252 Записывает в bTileShouldComputeShadowing значение true
254 Если (IntegerTileMinZ == 0x7F7FFFFF && IntegerTileMaxZ == 0)
256   Записывает в bTileShouldComputeShadowing значение false
259 Объявляет — float3 ViewTileMin;
260 Объявляет — float3 ViewTileMax;
262 Объявляет — float3 ViewTileMin2;
263 Объявляет — float3 ViewTileMax2;
265 Объявляет — bool bCenteredProjection = abs(View.ViewToClip[2][0]) < .00001f && abs(View.ViewToClip[2][1]) < .00001f;
267 Вложенное определение — BRANCH
289 Операция — else { float2 TileSize = 2 * ScissorRectMinAndSize.zw / ((float2)View.ViewSizeAndInvSize.xy * NumGroups)
292 Объявляет — float2 UnitPlaneMin = -1 + 2 * (ScissorRectMinAndSize.xy - View.ViewRectMin.xy) * View.ViewSizeAndInvSize.zw;
294 Объявляет — float2 UnitPlaneTileMin = (GroupId.xy * TileSize + UnitPlaneMin) * float2(1, -1);
295 Объявляет — float2 UnitPlaneTileMax = ((GroupId.xy + 1) * TileSize + UnitPlaneMin) * float2(1, -1);
298 Объявляет — float MinTileDeviceZ = ConvertToDeviceZ(MinTileZ);
299 Объявляет — float4 MinDepthMinCorner = mul(float4(UnitPlaneTileMin.x, UnitPlaneTileMin.y, MinTileDeviceZ, 1), View.ClipToView);
300 Объявляет — float4 MinDepthMaxCorner = mul(float4(UnitPlaneTileMax.x, UnitPlaneTileMax.y, MinTileDeviceZ, 1), View.ClipToView);
302 Объявляет — float MaxTileDeviceZ = ConvertToDeviceZ(MaxTileZ2);
303 Объявляет — float4 MaxDepthMinCorner = mul(float4(UnitPlaneTileMin.x, UnitPlaneTileMin.y, MaxTileDeviceZ, 1), View.ClipToView);
304 Объявляет — float4 MaxDepthMaxCorner = mul(float4(UnitPlaneTileMax.x, UnitPlaneTileMax.y, MaxTileDeviceZ, 1), View.ClipToView);
306 Записывает в ViewTileMin.xy значение min(MinDepthMinCorner.xy / MinDepthMinCorner.w, MaxDepthMinCorner.xy / MaxDepthMinCorner.w)
307 Записывает в ViewTileMax.xy значение max(MinDepthMaxCorner.xy / MinDepthMaxCorner.w, MaxDepthMaxCorner.xy / MaxDepthMaxCorner.w)
308 Записывает в ViewTileMin.z значение MinTileZ
309 Записывает в ViewTileMax.z значение MaxTileZ2
313 Объявляет — float MinTileDeviceZ = ConvertToDeviceZ(MinTileZ2);
314 Объявляет — float4 MinDepthMinCorner = mul(float4(UnitPlaneTileMin.x, UnitPlaneTileMin.y, MinTileDeviceZ, 1), View.ClipToView);
315 Объявляет — float4 MinDepthMaxCorner = mul(float4(UnitPlaneTileMax.x, UnitPlaneTileMax.y, MinTileDeviceZ, 1), View.ClipToView);
317 Объявляет — float MaxTileDeviceZ = ConvertToDeviceZ(MaxTileZ);
318 Объявляет — float4 MaxDepthMinCorner = mul(float4(UnitPlaneTileMin.x, UnitPlaneTileMin.y, MaxTileDeviceZ, 1), View.ClipToView);
319 Объявляет — float4 MaxDepthMaxCorner = mul(float4(UnitPlaneTileMax.x, UnitPlaneTileMax.y, MaxTileDeviceZ, 1), View.ClipToView);
321 Записывает в ViewTileMin2.xy значение min(MinDepthMinCorner.xy / MinDepthMinCorner.w, MaxDepthMinCorner.xy / MaxDepthMinCorner.w)
322 Записывает в ViewTileMax2.xy значение max(MinDepthMaxCorner.xy / MinDepthMaxCorner.w, MaxDepthMaxCorner.xy / MaxDepthMaxCorner.w)
323 Записывает в ViewTileMin2.z значение MinTileZ2
324 Записывает в ViewTileMax2.z значение MaxTileZ
```

<a id="sym-918531"></a>

## CullCapsuleShapesToTile

Shaders/Private/CapsuleShadowShaders.usf, строка 374 · function

```
uint CullCapsuleShapesToTile(uint ThreadIndex,uint GroupIndex,float MaxOcclusionDistance,FTileCullingData TileCullingData0,FTileCullingData TileCullingData1)
```

AST с фрагментами · строки 374–488

```
381 Ветка препроцессора — #if LIGHT_SOURCE_MODE == LIGHT_SOURCE_PUNCTUAL
383   Объявляет — const float3 ConeAxis0 = TileCullingData0.ConeAxis;
384   Объявляет — const float ConeAngleCos0 = TileCullingData0.ConeAngleCos;
385   Объявляет — const float ConeAngleSin0 = TileCullingData0.ConeAngleSin;
386   Объявляет — const float3 ConeAxis1 = TileCullingData1.ConeAxis;
387   Объявляет — const float ConeAngleCos1 = TileCullingData1.ConeAngleCos;
388   Объявляет — const float ConeAngleSin1 = TileCullingData1.ConeAngleSin;
392 Объявляет — LOOP for (uint ShapeIndex = ThreadIndex;
393 Операция — ShapeIndex < NumShadowCapsules
393 Фрагмент с неоднозначным синтаксисом — ShapeIndex += THREADGROUP_SIZEX * THREADGROUP_SIZEY)
395 Ветка препроцессора — #if LIGHT_SOURCE_MODE == LIGHT_SOURCE_FROM_CAPSULE
397   Объявляет — float3 ConeAxis0;
398   Объявляет — float LightAngle;
399   Объявляет — float Unused;
400   Вызывает GetLightDirectionData(ShapeIndex, false, ConeAxis0, LightAngle, Unused)
402   Объявляет — float ConeAngleCos0 = cos(LightAngle);
403   Объявляет — float ConeAngleSin0 = sin(LightAngle);
405   Объявляет — float3 ConeAxis1 = ConeAxis0;
406   Объявляет — float ConeAngleCos1 = ConeAngleCos0;
407   Объявляет — float ConeAngleSin1 = ConeAngleSin0;
411 Объявляет — FCapsuleShape CapsuleShape = ShadowCapsuleShapes[ShapeIndex];
413 Объявляет — float3 TransformedSphereTranslatedCenter = CapsuleShape.TranslatedCenter;
414 Объявляет — float TransformedSphereRadius = CapsuleShape.Radius;
415 Объявляет — float3 TransformedTileTranslatedBoundingSphereCenter0 = TileCullingData0.TranslatedBoundingSphere.xyz;
416 Объявляет — float3 TransformedTileTranslatedBoundingSphereCenter1 = TileCullingData1.TranslatedBoundingSphere.xyz;
418 Ветка препроцессора — #if LIGHT_SOURCE_MODE != LIGHT_SOURCE_FROM_RECEIVER
419   Объявляет — float3 TransformedConeAxis0 = ConeAxis0;
420   Объявляет — float3 TransformedConeAxis1 = ConeAxis1;
423 Ветка препроцессора — #if USE_SCALED_SPHERE_INTERSECTION
424   Объявляет — float3 CapsuleSpaceX;
425   Объявляет — float3 CapsuleSpaceY;
426   Объявляет — float3 CapsuleSpaceZ = CapsuleShape.Orientation;
427   Вызывает GenerateCoordinateSystem(CapsuleSpaceZ, CapsuleSpaceX, CapsuleSpaceY)
430   Объявляет — float CapsuleZScale = CapsuleShape.Radius / (.5f * CapsuleShape.Length + CapsuleShape.Radius);
431   Обновляет CapsuleSpaceZ операцией *= с CapsuleZScale
434   Записывает в TransformedSphereTranslatedCenter значение 0
437   Записывает в TransformedSphereRadius значение CapsuleShape.Radius
440   Объявляет — float3 CapsuleCenterToTileCenter0 = TileCullingData0.TranslatedBoundingSphere.xyz - CapsuleShape.TranslatedCenter;
441   Записывает в TransformedTileTranslatedBoundingSphereCenter0 значение float3(dot(CapsuleCenterToTileCenter0, CapsuleSpaceX), dot(CapsuleCenterToTileCenter0, CapsuleSpaceY), dot(CapsuleCenterToTileCenter0, CapsuleSpaceZ))
443   Объявляет — float3 CapsuleCenterToTileCenter1 = TileCullingData1.TranslatedBoundingSphere.xyz - CapsuleShape.TranslatedCenter;
444   Записывает в TransformedTileTranslatedBoundingSphereCenter1 значение float3(dot(CapsuleCenterToTileCenter1, CapsuleSpaceX), dot(CapsuleCenterToTileCenter1, CapsuleSpaceY), dot(CapsuleCenterToTileCenter1, CapsuleSpaceZ))
446   Ветка препроцессора — #if LIGHT_SOURCE_MODE != LIGHT_SOURCE_FROM_RECEIVER
448     Записывает в TransformedConeAxis0 значение normalize(float3(dot(ConeAxis0, CapsuleSpaceX), dot(ConeAxis0, CapsuleSpaceY), dot(ConeAxis0, CapsuleSpaceZ)))
449     Записывает в TransformedConeAxis1 значение normalize(float3(dot(ConeAxis1, CapsuleSpaceX), dot(ConeAxis1, CapsuleSpaceY), dot(ConeAxis1, CapsuleSpaceZ)))
451   Ветка препроцессора — #else
453     Записывает в TransformedSphereRadius значение CapsuleShape.Radius + .5f * CapsuleShape.Length
456 Объявляет — BRANCH if (SphereIntersectSphere(float4(TransformedSphereTranslatedCenter, TransformedSphereRadius + MaxOcclusionDistance), float4(TransformedTileTranslatedBoundingSphereCenter0, TileCullingData0.TranslatedBoundingSphere.w)) #if LIGHT_SOURCE_MODE != LIGHT_SOURCE_FROM_RECEIVER && SphereIntersectConeWithMaxDistance(float4(TransformedSphereTranslatedCenter, TransformedSphereRadius + TileCullingData0.TranslatedBoundingSphere.w), TransformedTileTranslatedBoundingSphereCenter0, TransformedConeAxis0, ConeAngleCos0, ConeAngleSin0, MaxOcclusionDistance) #endif )
463 Объявляет — uint ListIndex;
464 Вызывает InterlockedAdd(TileNumCapsules0, 1U, ListIndex)
466 Записывает в ListIndex значение min(ListIndex, (uint)(MAX_INTERSECTING_SHAPES - 1))
467 Записывает в IntersectingShapeIndices[MAX_INTERSECTING_SHAPES * 0 + ListIndex] значение ShapeIndex
470 Объявляет — BRANCH if (SphereIntersectSphere(float4(TransformedSphereTranslatedCenter, TransformedSphereRadius + MaxOcclusionDistance), float4(TransformedTileTranslatedBoundingSphereCenter1, TileCullingData1.TranslatedBoundingSphere.w)) #if LIGHT_SOURCE_MODE != LIGHT_SOURCE_FROM_RECEIVER && SphereIntersectConeWithMaxDistance(float4(TransformedSphereTranslatedCenter, TransformedSphereRadius + TileCullingData1.TranslatedBoundingSphere.w), TransformedTileTranslatedBoundingSphereCenter1, TransformedConeAxis1, ConeAngleCos1, ConeAngleSin1, MaxOcclusionDistance) #endif )
477 Объявляет — uint ListIndex;
478 Вызывает InterlockedAdd(TileNumCapsules1, 1U, ListIndex)
480 Записывает в ListIndex значение min(ListIndex, (uint)(MAX_INTERSECTING_SHAPES - 1))
481 Записывает в IntersectingShapeIndices[MAX_INTERSECTING_SHAPES * 1 + ListIndex] значение ShapeIndex
485 Вызывает GroupMemoryBarrierWithGroupSync()
487 Возвращает min(GroupIndex == 0 ? TileNumCapsules0 : TileNumCapsules1, (uint)MAX_INTERSECTING_SHAPES)
```

<a id="sym-918532"></a>

## SphericalCapIntersectionAreaFast

Shaders/Private/CapsuleShadowShaders.usf, строка 494 · function

```
float SphericalCapIntersectionAreaFast(float fRadius0,float fRadius1,float fDist)
```

AST · строки 494–517

```
496 Объявляет — float fArea;
498 Если ( fDist <= max(fRadius0, fRadius1) - min(fRadius0, fRadius1) )
501   Записывает в fArea значение 6.283185308f - 6.283185308f * cos( min(fRadius0,fRadius1) )
503 Иначе
503   Если ( fDist >= fRadius0 + fRadius1 )
506     Записывает в fArea значение 0
508   Иначе
510     Объявляет — float fDiff = abs(fRadius0 - fRadius1);
511     Записывает в fArea значение smoothstep(0.0f, 1.0f, 1.0f - saturate((fDist-fDiff)/(fRadius0+fRadius1-fDiff)))
514     Обновляет fArea операцией *= с 6.283185308f - 6.283185308f * cos( min(fRadius0,fRadius1) )
516 Возвращает fArea
```

<a id="sym-918533"></a>

## ApplyFadeToCapsuleRadius

Shaders/Private/CapsuleShadowShaders.usf, строка 522 · function

```
void ApplyFadeToCapsuleRadius(inout float CapsuleRadius,float3 LightDirection)
```

AST · строки 522–529

```
524 Ветка препроцессора — #if LIGHT_SOURCE_MODE == LIGHT_SOURCE_FROM_CAPSULE
526   Объявляет — float ShapeFadeAlpha = 1 - saturate(2 * (-LightDirection.z - CosFadeStartAngle.x) * CosFadeStartAngle.y);
527   Обновляет CapsuleRadius операцией *= с ShapeFadeAlpha
```

<a id="sym-918534"></a>

## ShadowConeTraceAgainstCulledCapsuleShapes

Shaders/Private/CapsuleShadowShaders.usf, строка 531 · function

```
float ShadowConeTraceAgainstCulledCapsuleShapes(float3 TranslatedWorldRayStart,float3 UnitRayDirection,float LightVectorLength,float LightAngle,float InvMaxOcclusionDistance,uint CulledDataParameter,uint NumIntersectingCapsules,uniform bool bUseCulling)
```

AST с фрагментами · строки 531–658

```
541 Объявляет — float ConeVisibility = 1;
542 Объявляет — float AreaOfLight = 6.283185308f - 6.283185308f * cos(LightAngle);
544 Объявляет — LOOP for (uint TileCulledObjectIndex = 0;
545 Операция — TileCulledObjectIndex < NumIntersectingCapsules
545 Фрагмент с неоднозначным синтаксисом — TileCulledObjectIndex++)
547 Объявляет — uint ObjectIndex;
549 Если (bUseCulling)
551   Объявляет — uint GroupIndex = CulledDataParameter;
552   Записывает в ObjectIndex значение IntersectingShapeIndices[MAX_INTERSECTING_SHAPES * GroupIndex + TileCulledObjectIndex]
554 Иначе
556   Записывает в ObjectIndex значение TileCulledObjectIndex
559 Объявляет — float MinVisibility = 0.0f;
561 Ветка препроцессора — #if LIGHT_SOURCE_MODE == LIGHT_SOURCE_FROM_CAPSULE
562   Вызывает GetLightDirectionData(ObjectIndex, false, UnitRayDirection, LightAngle, MinVisibility)
563   Записывает в AreaOfLight значение 6.283185308f - 6.283185308f * cos(LightAngle)
566 Операция — #define OVERRIDE_LIGHT_DEBUG 0
567 Ветка препроцессора — #if OVERRIDE_LIGHT_DEBUG
569   Записывает в UnitRayDirection значение float3(0, 0, 1)
570   Записывает в LightAngle значение .3f
573 Объявляет — FCapsuleShape CapsuleShape = ShadowCapsuleShapes[ObjectIndex];
575 Вызывает ApplyFadeToCapsuleRadius(CapsuleShape.Radius, UnitRayDirection)
577 Объявляет — float DistanceToShadowSphere;
578 Объявляет — float3 UnitVectorToShadowSphere;
579 Объявляет — float3 UnitRayDirectionInCorrectSpace = UnitRayDirection;
581 Объявляет — BRANCH if (CapsuleShape.Length > 0)
584 Ветка препроцессора — #if USE_SCALED_SPHERE_INTERSECTION
586   Объявляет — float3 CapsuleSpaceX;
587   Объявляет — float3 CapsuleSpaceY;
588   Объявляет — float3 CapsuleSpaceZ = CapsuleShape.Orientation;
589   Вызывает GenerateCoordinateSystem(CapsuleSpaceZ, CapsuleSpaceX, CapsuleSpaceY)
591   Объявляет — float CapsuleZScale = CapsuleShape.Radius / (.5f * CapsuleShape.Length + CapsuleShape.Radius);
592   Обновляет CapsuleSpaceZ операцией *= с CapsuleZScale
594   Объявляет — float3 CapsuleCenterToRayStart = TranslatedWorldRayStart - CapsuleShape.TranslatedCenter;
595   Объявляет — float3 CapsuleSpaceRayStart = float3(dot(CapsuleCenterToRayStart, CapsuleSpaceX), dot(CapsuleCenterToRayStart, CapsuleSpaceY), dot(CapsuleCenterToRayStart, CapsuleSpaceZ));
597   Объявляет — float3 CapsuleSpaceRayDirection = float3(dot(UnitRayDirection, CapsuleSpaceX), dot(UnitRayDirection, CapsuleSpaceY), dot(UnitRayDirection, CapsuleSpaceZ));
599   Записывает в DistanceToShadowSphere значение length(CapsuleSpaceRayStart)
600   Записывает в UnitVectorToShadowSphere значение -CapsuleSpaceRayStart / DistanceToShadowSphere
601   Записывает в UnitRayDirectionInCorrectSpace значение normalize(CapsuleSpaceRayDirection)
602   Ветка препроцессора — #else
603     Объявляет — float3 VectorToCapsuleCenter = CapsuleShape.TranslatedCenter - TranslatedWorldRayStart;
606     Объявляет — float3 L01 = CapsuleShape.Orientation * CapsuleShape.Length;
607     Объявляет — float3 L0 = VectorToCapsuleCenter - 0.5 * L01;
608     Объявляет — float3 L1 = VectorToCapsuleCenter + 0.5 * L01;
611     Объявляет — float CapsuleOrientationProjectedOntoRay = dot(UnitRayDirection, L01);
613     Объявляет — float3 PerpendicularSpanningVector = CapsuleOrientationProjectedOntoRay * UnitRayDirection - L01;
615     Объявляет — float PerpendicularDistance = Square(CapsuleShape.Length) - CapsuleOrientationProjectedOntoRay * CapsuleOrientationProjectedOntoRay;
617     Объявляет — float t = saturate(dot(L0, PerpendicularSpanningVector) / PerpendicularDistance);
619     Объявляет — float3 VectorToShadowSphere = L0 + t * L01;
621     Записывает в DistanceToShadowSphere значение length(VectorToShadowSphere)
622     Записывает в UnitVectorToShadowSphere значение VectorToShadowSphere / DistanceToShadowSphere
627     Записывает в DistanceToShadowSphere значение min(DistanceToShadowSphere, length(L0))
628     Записывает в DistanceToShadowSphere значение min(DistanceToShadowSphere, length(L1))
631 Операция — else { DistanceToShadowSphere = length(CapsuleShape.TranslatedCenter - TranslatedWorldRayStart)
634 Записывает в UnitVectorToShadowSphere значение (CapsuleShape.TranslatedCenter - TranslatedWorldRayStart) / DistanceToShadowSphere
637 Объявляет — float AngleBetween = acosFast(dot(UnitVectorToShadowSphere, UnitRayDirectionInCorrectSpace));
638 Объявляет — float IntersectionArea = SphericalCapIntersectionAreaFast(LightAngle, atanFastPos(CapsuleShape.Radius / DistanceToShadowSphere), AngleBetween);
639 Ветка препроцессора — #if POINT_LIGHT
643   Записывает в IntersectionArea значение lerp(IntersectionArea, 0, saturate((DistanceToShadowSphere - LightVectorLength + CapsuleShape.Radius) / CapsuleShape.Radius))
645 Объявляет — float ConeConeIntersection = 1 - saturate(IntersectionArea / AreaOfLight);
646 Объявляет — float DistanceFadeAlpha = saturate(DistanceToShadowSphere * InvMaxOcclusionDistance * 3 - 2);
647 Записывает в ConeConeIntersection значение lerp(ConeConeIntersection, 1, DistanceFadeAlpha)
649 Ветка препроцессора — #if LIGHT_SOURCE_MODE != LIGHT_SOURCE_PUNCTUAL
651   Записывает в ConeConeIntersection значение lerp(MinVisibility, 1, ConeConeIntersection)
654 Обновляет ConeVisibility операцией *= с ConeConeIntersection
```

<a id="sym-918535"></a>

## TileBoundsIntersectDistanceFieldCaster

Shaders/Private/CapsuleShadowShaders.usf, строка 663 · function

```
bool TileBoundsIntersectDistanceFieldCaster(uint ObjectIndex,FDFObjectBounds DFObjectBounds,float4 TileTranslatedBoundingSphere,float3 TileConeAxis,float TileConeAngleCos,float TileConeAngleSin,float MaxOcclusionDistance)
```

AST с фрагментами · строки 663–698

```
672 Объявляет — const float3 TranslatedBoundsCenter = DFFastToTranslatedWorld(DFObjectBounds.Center, PrimaryView.PreViewTranslation);
673 Объявляет — BRANCH if (SphereIntersectSphere(float4(TranslatedBoundsCenter, DFObjectBounds.SphereRadius + MaxOcclusionDistance), TileTranslatedBoundingSphere) #if LIGHT_SOURCE_MODE != LIGHT_SOURCE_FROM_RECEIVER // This 'can object cast on tile bounds' test has to be disabled because the weight used to combine occlusion from multiple objects is computed based on distance to occluder only //&& SphereIntersectConeWithMaxDistance(float4(SphereCenterAndRadius.xyz, SphereCenterAndRadius.w + TileBoundingSphere.w), TileBoundingSphere.xyz, TileConeAxis, TileConeAngleCos, TileConeAngleSin, MaxOcclusionDistance) #endif )
681 Ветка препроцессора — #if USE_DISTANCE_FIELD_FOR_TILE_CULLING
682   Объявляет — FDFObjectData DFObjectData = LoadDFObjectData(ObjectIndex);
683   Объявляет — float4x4 TranslatedWorldToVolume = DFFastToTranslatedWorld(DFObjectData.WorldToVolume, PrimaryView.PreViewTranslation);
684   Объявляет — float3 VolumeSamplePosition = mul(float4(TileTranslatedBoundingSphere.xyz, 1), TranslatedWorldToVolume).xyz;
685   Объявляет — float3 ClampedSamplePosition = clamp(VolumeSamplePosition, -DFObjectData.VolumePositionExtent, DFObjectData.VolumePositionExtent);
686   Объявляет — float DistanceToClamped = length(ClampedSamplePosition - VolumeSamplePosition);
687   Объявляет — float WorldDistanceToOccluder = (DistanceToMeshSurfaceStandalone(ClampedSamplePosition, DFObjectData) + DistanceToClamped) * DFObjectData.VolumeScale;
689   Объявляет — float ErrorTolerance = 1.1f;
691   Возвращает WorldDistanceToOccluder - TileTranslatedBoundingSphere.w < MaxOcclusionDistance * ErrorTolerance
692   Ветка препроцессора — #else
693     Возвращает true
697 Возвращает false
```

<a id="sym-918536"></a>

## CullDistanceFieldCastersToTile

Shaders/Private/CapsuleShadowShaders.usf, строка 700 · function

```
uint CullDistanceFieldCastersToTile(uint ThreadIndex,uint GroupIndex,float MaxOcclusionDistance,FTileCullingData TileCullingData0,FTileCullingData TileCullingData1)
```

AST с фрагментами · строки 700–774

```
707 Ветка препроцессора — #if LIGHT_SOURCE_MODE == LIGHT_SOURCE_PUNCTUAL
709   Объявляет — float3 ConeAxis0 = TileCullingData0.ConeAxis;
710   Объявляет — float ConeAngleCos0 = TileCullingData0.ConeAngleCos;
711   Объявляет — float ConeAngleSin0 = TileCullingData0.ConeAngleSin;
712   Объявляет — float3 ConeAxis1 = TileCullingData1.ConeAxis;
713   Объявляет — float ConeAngleCos1 = TileCullingData1.ConeAngleCos;
714   Объявляет — float ConeAngleSin1 = TileCullingData1.ConeAngleSin;
716   Ветка препроцессора — #else
718     Объявляет — float3 ConeAxis0 = 0;
719     Объявляет — float ConeAngleCos0 = 0;
720     Объявляет — float ConeAngleSin0 = 0;
721     Объявляет — float3 ConeAxis1 = 0;
722     Объявляет — float ConeAngleCos1 = 0;
723     Объявляет — float ConeAngleSin1 = 0;
727 Объявляет — LOOP for (uint ListObjectIndex = ThreadIndex;
728 Операция — ListObjectIndex < NumMeshDistanceFieldCasters
728 Фрагмент с неоднозначным синтаксисом — ListObjectIndex += THREADGROUP_SIZEX * THREADGROUP_SIZEY)
730 Объявляет — uint ObjectIndex = MeshDistanceFieldCasterIndices[ListObjectIndex];
732 Ветка препроцессора — #if LIGHT_SOURCE_MODE == LIGHT_SOURCE_FROM_CAPSULE
734   Объявляет — float LightAngle;
735   Объявляет — float Unused;
736   Вызывает GetLightDirectionData(ListObjectIndex, true, ConeAxis0, LightAngle, Unused)
738   Записывает в ConeAngleCos0 значение cos(LightAngle)
739   Записывает в ConeAngleSin0 значение sin(LightAngle)
741   Записывает в ConeAxis1 значение ConeAxis0
742   Записывает в ConeAngleCos1 значение ConeAngleCos0
743   Записывает в ConeAngleSin1 значение ConeAngleSin0
747 Объявляет — FDFObjectBounds DFObjectBounds = LoadDFObjectBounds(ObjectIndex);
748 Объявляет — float EffectiveMaxOcclusionDistance = MaxOcclusionDistance + .5f * DFObjectBounds.SphereRadius;
750 Объявляет — BRANCH if (TileBoundsIntersectDistanceFieldCaster(ObjectIndex, DFObjectBounds, TileCullingData0.TranslatedBoundingSphere, ConeAxis0, ConeAngleCos0, ConeAngleSin0, EffectiveMaxOcclusionDistance))
753 Объявляет — uint ListIndex;
754 Вызывает InterlockedAdd(TileNumDistanceFields0, 1U, ListIndex)
756 Записывает в ListIndex значение min(ListIndex, (uint)(MAX_INTERSECTING_DISTANCE_FIELDS - 1))
757 Записывает в IntersectingMeshDistanceFieldIndices[MAX_INTERSECTING_DISTANCE_FIELDS * 0 + ListIndex] значение ListObjectIndex
760 Объявляет — BRANCH if (TileBoundsIntersectDistanceFieldCaster(ObjectIndex, DFObjectBounds, TileCullingData1.TranslatedBoundingSphere, ConeAxis1, ConeAngleCos1, ConeAngleSin1, EffectiveMaxOcclusionDistance))
763 Объявляет — uint ListIndex;
764 Вызывает InterlockedAdd(TileNumDistanceFields1, 1U, ListIndex)
766 Записывает в ListIndex значение min(ListIndex, (uint)(MAX_INTERSECTING_DISTANCE_FIELDS - 1))
767 Записывает в IntersectingMeshDistanceFieldIndices[MAX_INTERSECTING_DISTANCE_FIELDS * 1 + ListIndex] значение ListObjectIndex
771 Вызывает GroupMemoryBarrierWithGroupSync()
773 Возвращает min(GroupIndex == 0 ? TileNumDistanceFields0 : TileNumDistanceFields1, (uint)MAX_INTERSECTING_DISTANCE_FIELDS)
```

<a id="sym-918537"></a>

## ShadowConeTraceAgainstCulledDistanceFieldCasters

Shaders/Private/CapsuleShadowShaders.usf, строка 776 · function

```
float ShadowConeTraceAgainstCulledDistanceFieldCasters(float3 TranslatedWorldRayStart,float3 UnitRayDirection,float LightAngle,float MaxOcclusionDistance,uint CulledDataParameter,uint NumIntersectingCasters,uniform bool bUseCulling,inout uint NumTraceSteps)
```

AST с фрагментами · строки 776–921

```
786 Объявляет — float TanConeAngle = tan(LightAngle);
788 Объявляет — float GeometricMeanNumerator = 0;
789 Объявляет — float TotalWeight = 0;
791 Объявляет — LOOP for (uint TileCulledObjectIndex = 0;
792 Операция — TileCulledObjectIndex < NumIntersectingCasters
792 Фрагмент с неоднозначным синтаксисом — TileCulledObjectIndex++)
794 Объявляет — uint ListObjectIndex = TileCulledObjectIndex;
796 Если (bUseCulling)
798   Объявляет — uint GroupIndex = CulledDataParameter;
799   Записывает в ListObjectIndex значение IntersectingMeshDistanceFieldIndices[MAX_INTERSECTING_DISTANCE_FIELDS * GroupIndex + TileCulledObjectIndex]
802 Объявляет — float MinVisibility = 0.0f;
804 Ветка препроцессора — #if LIGHT_SOURCE_MODE == LIGHT_SOURCE_FROM_CAPSULE
805   Вызывает GetLightDirectionData(ListObjectIndex, true, UnitRayDirection, LightAngle, MinVisibility)
806   Записывает в TanConeAngle значение tan(LightAngle)
809 Объявляет — uint ObjectIndex = MeshDistanceFieldCasterIndices[ListObjectIndex];
811 Объявляет — FDFObjectBounds DFObjectBounds = LoadDFObjectBounds(ObjectIndex);
812 Объявляет — FDFObjectData DFObjectData = LoadDFObjectData(ObjectIndex);
813 Объявляет — float4x4 TranslatedWorldToVolume = DFFastToTranslatedWorld(DFObjectData.WorldToVolume, PrimaryView.PreViewTranslation);
817 Объявляет — float EffectiveMaxOcclusionDistance = MaxOcclusionDistance + .5f * DFObjectBounds.SphereRadius;
819 Объявляет — float MaxSphereRadius = TanConeAngle * EffectiveMaxOcclusionDistance;
820 Объявляет — float3 TranslatedWorldRayEnd = TranslatedWorldRayStart + UnitRayDirection * EffectiveMaxOcclusionDistance;
822 Объявляет — float3 VolumeRayStart = mul(float4(TranslatedWorldRayStart, 1), TranslatedWorldToVolume).xyz;
823 Объявляет — float3 VolumeRayEnd = mul(float4(TranslatedWorldRayEnd, 1), TranslatedWorldToVolume).xyz;
824 Объявляет — float3 VolumeRayDirection = VolumeRayEnd - VolumeRayStart;
825 Объявляет — float VolumeRayLength = length(VolumeRayDirection);
826 Обновляет VolumeRayDirection операцией /= с VolumeRayLength
827 Объявляет — float VolumeMaxSphereRadius = MaxSphereRadius / DFObjectData.VolumeScale;
830 Объявляет — FDFAssetData DFAssetData = LoadDFAssetDataHighestResolution(DFObjectData.AssetIndex);
832 Объявляет — const float MaxEncodedDistance = DFAssetData.DistanceFieldToVolumeScaleBias.x + DFAssetData.DistanceFieldToVolumeScaleBias.y;
835 Записывает в VolumeMaxSphereRadius значение min(VolumeMaxSphereRadius, MaxEncodedDistance)
837 Объявляет — float MinTraceVisibility = 1;
839 Объявляет — float StartOffset = .02f;
840 Объявляет — uint MaxSteps = 32;
841 Объявляет — float MinStepSize = 1.0f / (4 * MaxSteps);
844 Объявляет — float FullVisibilityMaxStepFraction = .1f;
845 Объявляет — float OcclusionExponent = .8f;
847 Объявляет — float SampleRayTime = StartOffset;
848 Объявляет — uint StepIndex = 0;
850 Объявляет — LOOP for (;
851 Операция — StepIndex < MaxSteps
851 Фрагмент с неоднозначным синтаксисом — StepIndex++)
853 Объявляет — float3 SampleVolumePosition = VolumeRayStart + VolumeRayDirection * SampleRayTime;
854 Объявляет — float3 ClampedSamplePosition = clamp(SampleVolumePosition, -DFObjectData.VolumePositionExtent, DFObjectData.VolumePositionExtent);
855 Объявляет — float DistanceToClamped = length(ClampedSamplePosition - SampleVolumePosition);
856 Объявляет — float VolumeDistanceToOccluder = SampleSparseMeshSignedDistanceField(ClampedSamplePosition, DFAssetData) + DistanceToClamped;
858 Объявляет — float SphereRadius = clamp(TanConeAngle * SampleRayTime, 0, VolumeMaxSphereRadius);
859 Объявляет — float StepVisibility = pow(saturate(VolumeDistanceToOccluder / SphereRadius), OcclusionExponent);
861 Объявляет — float OccluderDistanceFraction = (SampleRayTime + VolumeDistanceToOccluder) * DFObjectData.VolumeScale / EffectiveMaxOcclusionDistance;
865 Записывает в StepVisibility значение max(StepVisibility, saturate(OccluderDistanceFraction))
867 Записывает в MinTraceVisibility значение min(MinTraceVisibility, StepVisibility)
869 Объявляет — float StepDistance = min(VolumeDistanceToOccluder, StepVisibility * FullVisibilityMaxStepFraction * VolumeRayLength);
871 Записывает в StepDistance значение max(StepDistance, MinStepSize)
872 Обновляет SampleRayTime операцией += с StepDistance
873 Операция — NumTraceSteps++
876 Если (VolumeDistanceToOccluder <= 0 || SampleRayTime > VolumeRayLength)
879   Выходит из ближайшего цикла или switch — break;
883 Ветка препроцессора — #if LIGHT_SOURCE_MODE != LIGHT_SOURCE_PUNCTUAL
886   Обновляет MinVisibility операцией *= с MinVisibility
889   Записывает в MinTraceVisibility значение lerp(MinVisibility, 1, MinTraceVisibility)
892 Объявляет — float WeightDistance = EffectiveMaxOcclusionDistance;
895 Объявляет — float3 SampleVolumePosition = VolumeRayStart;
896 Объявляет — float3 ClampedSamplePosition = clamp(SampleVolumePosition, -DFObjectData.VolumePositionExtent, DFObjectData.VolumePositionExtent);
897 Объявляет — float DistanceToClamped = length(ClampedSamplePosition - SampleVolumePosition);
898 Объявляет — float VolumeDistanceToOccluder = SampleSparseMeshSignedDistanceField(ClampedSamplePosition, DFAssetData) + DistanceToClamped;
900 Записывает в WeightDistance значение VolumeDistanceToOccluder * DFObjectData.VolumeScale
904 Объявляет — float Weight = 1 - saturate(WeightDistance / EffectiveMaxOcclusionDistance);
905 Записывает в Weight значение pow(Weight, 4)
908 Обновляет GeometricMeanNumerator операцией += с Weight * log2(MinTraceVisibility)
909 Обновляет TotalWeight операцией += с Weight
913 Объявляет — float ConeVisibility = 1;
915 Если (TotalWeight > 0)
917   Записывает в ConeVisibility значение exp2(GeometricMeanNumerator / TotalWeight)
920 Возвращает ConeVisibility
```

<a id="sym-918538"></a>

## ApplySelfShadowingIntensityForDeferred

Shaders/Private/CapsuleShadowShaders.usf, строка 923 · function

```
void ApplySelfShadowingIntensityForDeferred(float2 ScreenUV,inout float Visibility,float2 SVPos)
```

AST с фрагментами · строки 923–943

```
925 Объявляет — BRANCH if (View.IndirectCapsuleSelfShadowingIntensity < 1)
928 Ветка препроцессора — #if SUBSTRATE_GBUFFER_FORMAT==1
929   Объявляет — FSubstrateAddressing SubstrateAddressing = GetSubstratePixelDataByteOffset(SVPos.xy, uint2(View.BufferSizeAndInvSize.xy), Substrate.MaxBytesPerPixel);
930   Объявляет — FSubstratePixelHeader SubstratePixelHeader = UnpackSubstrateHeaderIn(Substrate.MaterialTextureArray, SubstrateAddressing, Substrate.TopLayerTexture);
931   Объявляет — const bool bHasDynamicIndirectShadowCasterRepresentation = SubstratePixelHeader.HasDynamicIndirectShadowCasterRepresentation();
932   Ветка препроцессора — #else
933     Ветка препроцессора — #if SHADING_PATH_MOBILE
934       Объявляет — FGBufferData GBufferData = MobileFetchAndDecodeGBuffer(ScreenUV, SVPos);
934       Операция — ;
935       Ветка препроцессора — #else
936         Объявляет — FGBufferData GBufferData = GetGBufferData(ScreenUV);
938     Объявляет — const bool bHasDynamicIndirectShadowCasterRepresentation = HasDynamicIndirectShadowCasterRepresentation(GBufferData);
941 Записывает в Visibility значение lerp(1, Visibility, bHasDynamicIndirectShadowCasterRepresentation ? View.IndirectCapsuleSelfShadowingIntensity : 1)
```

<a id="sym-918539"></a>

## DepthToCoc

Shaders/Private/CircleDOFCommon.ush, строка 10 · function

```
float DepthToCoc(float SceneDepth)
```

AST · строки 10–28

```
13 Объявляет — float4 CircleDofParams = View.CircleDOFParams;
17 Объявляет — float Focus = View.DepthOfFieldFocalDistance;
18 Объявляет — float Radius = CircleDofParams.x;
19 Объявляет — float CocRadius = ((SceneDepth - Focus) / SceneDepth) * Radius;
20 Объявляет — float DepthBlurRadius = (1.0 - exp2(-SceneDepth * CircleDofParams.y)) * CircleDofParams.z;
21 Объявляет — float ReturnCoc = max(abs(CocRadius), DepthBlurRadius);
22 Если (CocRadius < 0.0)
25   Записывает в ReturnCoc значение -ReturnCoc
27 Возвращает ReturnCoc
```

<a id="sym-918540"></a>

## GetClearCoatBottomNormal

Shaders/Private/ClearCoatCommon.ush, строка 5 · function

```
float3 GetClearCoatBottomNormal(FGBufferData GBuffer,float3 WorldNormal)
```

AST · строки 5–14

```
7 Если (GBuffer.ShadingModelID == SHADINGMODELID_CLEAR_COAT && CLEAR_COAT_BOTTOM_NORMAL)
9   Объявляет — const float2 oct1 = ((float2(GBuffer.CustomData.a, GBuffer.CustomData.z) * 4) - (512.0 / 255.0)) + UnitVectorToOctahedron(WorldNormal);
10   Записывает в WorldNormal значение OctahedronToUnitVector(oct1)
13 Возвращает WorldNormal
```

<a id="sym-918541"></a>

## GetClearCoatRoughness

Shaders/Private/ClearCoatCommon.ush, строка 16 · function

```
float GetClearCoatRoughness(FGBufferData GBuffer)
```

AST · строки 16–19

```
18 Возвращает GBuffer.ShadingModelID == SHADINGMODELID_CLEAR_COAT ? GBuffer.CustomData.y : GBuffer.Roughness
```

<a id="sym-918542"></a>

## RemapClearCoatDiffuseAndSpecularColor

Shaders/Private/ClearCoatCommon.ush, строка 21 · function

```
void RemapClearCoatDiffuseAndSpecularColor(FGBufferData GBuffer,half NoV,inout half3 DiffuseColor,inout half3 SpecularColor)
```

AST · строки 21–45

```
23 Если (GBuffer.ShadingModelID == SHADINGMODELID_CLEAR_COAT)
26   Объявляет — half RefractionScale = ((NoV * 0.5 + 0.5) * NoV - 1) * saturate(1.25 - 1.25 * GBuffer.Roughness) + 1;
28   Объявляет — half MetalSpec = 0.9;
29   Объявляет — half3 AbsorptionColor = GBuffer.BaseColor * (1 / MetalSpec);
30   Объявляет — half3 Absorption = AbsorptionColor * ((NoV - 1) * 0.85 * (1 - lerp(AbsorptionColor, Square(AbsorptionColor), -0.78)) + 1);
32   Объявляет — half F0 = 0.04;
33   Объявляет — half Fc = Pow5(1 - NoV);
34   Объявляет — half F = Fc + (1 - Fc) * F0;
35   Объявляет — half ClearCoat = GBuffer.CustomData.x;
36   Объявляет — half LayerAttenuation = lerp(1, (1 - F), ClearCoat);
38   Объявляет — half3 BaseColor = lerp(GBuffer.BaseColor * LayerAttenuation, MetalSpec * Absorption * RefractionScale, GBuffer.Metallic * ClearCoat);
40   Записывает в DiffuseColor значение BaseColor - BaseColor * GBuffer.Metallic
42   Объявляет — half Specular = lerp(GBuffer.Specular, RefractionScale, ClearCoat);
43   Записывает в SpecularColor значение ComputeF0(Specular, BaseColor, GBuffer.Metallic) * View.SpecularOverrideParameter.w + View.SpecularOverrideParameter.xyz
```

<a id="sym-918543"></a>

## RemapClearCoatDiffuseAndSpecularColor

Shaders/Private/ClearCoatCommon.ush, строка 47 · function

```
void RemapClearCoatDiffuseAndSpecularColor(FGBufferData GBuffer,float2 ScreenPosition,inout half3 DiffuseColor,inout half3 SpecularColor)
```

AST · строки 47–57

```
49 Если (GBuffer.ShadingModelID == SHADINGMODELID_CLEAR_COAT)
51   Объявляет — float3 TranslatedWorldPosition = mul(float4(GetScreenPositionForProjectionType(ScreenPosition, GBuffer.Depth), GBuffer.Depth, 1), View.ScreenToTranslatedWorld).xyz;
52   Объявляет — half3 V = -GetCameraVectorFromTranslatedWorldPosition(TranslatedWorldPosition);
53   Объявляет — half NoV = saturate(dot(GBuffer.WorldNormal, V));
55   Вызывает RemapClearCoatDiffuseAndSpecularColor(GBuffer, NoV, DiffuseColor, SpecularColor)
```

<a id="sym-918544"></a>

## ClearCoatLayerCombine

Shaders/Private/ClearCoatCommon.ush, строка 59 · function

```
float3 ClearCoatLayerCombine(FGBufferData GBuffer,float NoV,float3 TopLayerReflections,float3 BottomLayerReflections,float3 SpecularColor)
```

AST · строки 59–74

```
61 Объявляет — const float ClearCoat = GBuffer.CustomData.x;
62 Объявляет — const float ClearCoatRoughness = GBuffer.CustomData.y;
65 Объявляет — float2 AB = PreIntegratedGF.SampleLevel( PreIntegratedGFSampler, float2( NoV, GBuffer.Roughness ), 0 ).rg;
66 Обновляет BottomLayerReflections операцией *= с SpecularColor * AB.x + AB.y * saturate( 50 * SpecularColor.g ) * (1 - ClearCoat)
69 Объявляет — float F = EnvBRDF( 0.04, ClearCoatRoughness, NoV ).x;
71 Обновляет F операцией *= с ClearCoat
73 Возвращает BottomLayerReflections * (1 - F) + TopLayerReflections * F
```

<a id="sym-918545"></a>

## GetClusterDebugColor

Shaders/Private/ClusteredDeferredShadingPixelShader.usf, строка 81 · function

```
bool GetClusterDebugColor(float2 LocalPosition,float SceneDepth,FCulledLightsGridHeader GridData,inout float4 OutColor)
```

AST · строки 81–111

```
83 Записывает в OutColor значение 0.0f
84 Ветка препроцессора — #if GRID_DEBUG_ENABLE
85   Объявляет — uint ZSlice = (uint)(max(0, log2(SceneDepth * GridData.LightGridZParams.x + GridData.LightGridZParams.y) * GridData.LightGridZParams.z));
86   Записывает в ZSlice значение min(ZSlice, (uint)(GridData.CulledGridSize.z - 1))
87   Объявляет — uint3 GridCoordinate = uint3(uint2(LocalPosition.x, LocalPosition.y) >> GridData.LightGridPixelSizeShift, ZSlice);
89   Если (ZSlice % 2)
91     Записывает в OutColor значение float(ZSlice) / float(GridData.CulledGridSize.z - 1)
93   Иначе
95     Записывает в OutColor значение 1.0f - float(ZSlice) / float(GridData.CulledGridSize.z - 1)
98   Если (GridCoordinate.x % 2)
100     Записывает в OutColor.xyz значение 1.0f - OutColor.xyz
102   Если (GridCoordinate.y % 2)
104     Записывает в OutColor.xyz значение 1.0f - OutColor.xyz
106   Записывает в OutColor.w значение 0.0f
107   Возвращает true
108   Ветка препроцессора — #else
109     Возвращает false
```

<a id="sym-918546"></a>

## GetLightGridLocalLighting

Shaders/Private/ClusteredDeferredShadingPixelShader.usf, строка 117 · function

```
float4 GetLightGridLocalLighting(FSubstrateAddressing SubstrateAddressing,FSubstratePixelHeader SubstratePixelHeader,inout float3 OutOpaqueRoughRefractionSceneColor,inout float3 OutSubSurfaceSceneColor,const FCulledLightsGridHeader InLightGridHeader,float3 TranslatedWorldPosition,float3 CameraVector,float2 ScreenUV,float SceneDepth,uint EyeIndex,float Dither,uint SampleIndex=0,uint TotalSampleCount=0,uint2 PixelCoord=0,uint HairLightChannelMask=0)
```

Границы Ctags с фрагментами · строки 117–285

```
138 Объявляет — float4 DirectLighting = 0;
142 Объявляет — const uint NumLightsInGridCell = min(InLightGridHeader.NumLights, GetMaxLightsPerCell());
144 Объявляет — int2 PixelPos = int2( ScreenUV.xy * View.BufferSizeAndInvSize.xy );
145 Объявляет — uint4 ShadowMask = ShadowMaskBits[ PixelPos ];
146 Ветка препроцессора — #if USE_HAIR_LIGHTING
147   Объявляет — uint LightChannelMask = HairLightChannelMask;
148   Ветка препроцессора — #else
149     Объявляет — uint LightChannelMask = GetSceneLightingChannel(PixelPos);
152 Объявляет — LOOP for (uint GridLightListIndex = 0;
153 Операция — GridLightListIndex < NumLightsInGridCell
153 Фрагмент с неоднозначным синтаксисом — GridLightListIndex++)
155 Объявляет — const FLocalLightData LocalLight = GetLocalLightDataFromGrid(InLightGridHeader.DataStartIndex + GridLightListIndex, EyeIndex);
159 Если (!UnpackIsClusteredDeferredSupported(LocalLight))
161   Выходит из ближайшего цикла или switch — break;
164 Если (!IsLightVisible(LocalLight, TranslatedWorldPosition))
166   Переходит к следующей итерации — continue;
169 Если ((LightChannelMask & UnpackLightingChannelMask(LocalLight)) == 0)
171   Переходит к следующей итерации — continue;
174 Объявляет — FDeferredLightData LightData = ConvertToDeferredLight(LocalLight);
175 Записывает в LightData.ShadowedBits значение 1
176 Записывает в LightData.bRectLight значение LightData.bRectLight && USE_RECT_LIGHT
177 Ветка препроцессора — #if USE_IES_PROFILE
178   Обновляет LightData.Color операцией *= с ComputeLightProfileMultiplier(TranslatedWorldPosition, LightData.TranslatedWorldPosition, -LightData.Direction, LightData.Tangent, LightData.IESAtlasIndex)
180 Объявляет — float4 LightAttenuation = float4(1, 1, 1, 1);
185 Объявляет — uint VSMGridLightListIndex = GridLightListIndex;
186 Если (LocalLight.Internal.VirtualShadowMapId != INDEX_NONE)
188   Записывает в LightAttenuation значение GetVirtualShadowMapMaskForLight( ShadowMask, uint2(PixelPos), SceneDepth, LocalLight.Internal.VirtualShadowMapId, TranslatedWorldPosition, VSMGridLightListIndex).xxxx
197 Ветка препроцессора — #if USE_HAIR_LIGHTING
198   Если (LightAttenuation.x > 0)
200     Объявляет — const float3 L = normalize(LightData.TranslatedWorldPosition - TranslatedWorldPosition);
201     Объявляет — const float3 V = normalize(-CameraVector);
206     Объявляет — FHairTransmittanceMask TransmittanceMask = InitHairTransmittanceMask();
207     Если (LocalLight.Internal.VirtualShadowMapId != INDEX_NONE && VSMGridLightListIndex < GetPackedShadowMaskMaxLightCount())
209       Объявляет — const uint TransmittanceSampleIndex = SampleIndex + VSMGridLightListIndex * TotalSampleCount;
210       Объявляет — const uint TransmittanceSampleMaxCount = TotalSampleCount * GetPackedShadowMaskMaxLightCount();
211       Если (TransmittanceSampleIndex < TransmittanceSampleMaxCount)
213         Записывает в TransmittanceMask значение UnpackTransmittanceMask(HairTransmittanceBuffer[TransmittanceSampleIndex])
218     Записывает в LightData.HairTransmittance значение GetHairTransmittance( V, L, ScreenSpaceData.GBuffer, TransmittanceMask, View.HairScatteringLUTTexture, HairScatteringLUTSampler, View.HairComponents)
228     Записывает в LightAttenuation значение min(LightAttenuation, LightData.HairTransmittance.OpaqueVisibility.xxxx)
232 Ветка препроцессора — #if SUBSTRATE_GBUFFER_FORMAT==1 && USE_HAIR_LIGHTING == 0
234   Объявляет — FSubstrateShadowTermInputParameters SubstrateShadowTermInputParameters = GetInitialisedSubstrateShadowTermInputParameters();
235   Записывает в SubstrateShadowTermInputParameters.bEvaluateShadowTerm значение true
236   Записывает в SubstrateShadowTermInputParameters.SceneDepth значение CalcSceneDepth(ScreenUV)
237   Записывает в SubstrateShadowTermInputParameters.PrecomputedShadowFactors значение SubstrateReadPrecomputedShadowFactors(SubstratePixelHeader, PixelPos, SceneTexturesStruct.GBufferETexture)
238   Записывает в SubstrateShadowTermInputParameters.TranslatedWorldPosition значение TranslatedWorldPosition
239   Записывает в SubstrateShadowTermInputParameters.LightAttenuation значение LightAttenuation
240   Записывает в SubstrateShadowTermInputParameters.Dither значение Dither
242   Объявляет — const float3 V = -CameraVector;
243   Объявляет — float3 ToLight, L;
244   Объявляет — const float LightMask = GetLocalLightAttenuation(TranslatedWorldPosition, LightData, ToLight, L);
246   Объявляет — FSubstrateDeferredLighting SubstrateLighting = (FSubstrateDeferredLighting)0;
247   Ветка препроцессора — #if SUPPORT_SUBSTRATE_LIGHTING
248     Записывает в SubstrateLighting значение SubstrateDeferredLighting( LightData, V, L, ToLight, LightMask, SubstrateShadowTermInputParameters, Substrate.MaterialTextureArray, SubstrateAddressing, SubstratePixelHeader)
260   Обновляет DirectLighting операцией += с SubstrateLighting.SceneColor
261   Ветка препроцессора — #if SUBSTRATE_OPAQUE_ROUGH_REFRACTION_ENABLED
262     Обновляет OutOpaqueRoughRefractionSceneColor операцией += с SubstrateLighting.OpaqueRoughRefractionSceneColor
263     Обновляет OutSubSurfaceSceneColor операцией += с SubstrateLighting.SubSurfaceSceneColor
266   Ветка препроцессора — #elif 1
269     Объявляет — float SurfaceShadow = 1.0f;
270     Обновляет DirectLighting операцией += с GetDynamicLighting(TranslatedWorldPosition, CameraVector, ScreenSpaceData.GBuffer, ScreenSpaceData.AmbientOcclusion, LightData,LightAttenuation, Dither, uint2(0, 0), SurfaceShadow)
271     Ветка препроцессора — #else // 1
272       Объявляет — FSimpleDeferredLightData SimpleLightData = (FSimpleDeferredLightData)0;
273       Записывает в SimpleLightData.TranslatedWorldPosition значение LightData.TranslatedWorldPosition
274       Записывает в SimpleLightData.InvRadius значение LightData.InvRadius
275       Записывает в SimpleLightData.Color значение LightData.Color
276       Записывает в SimpleLightData.FalloffExponent значение LightData.FalloffExponent
277       Записывает в SimpleLightData.bInverseSquared значение LightData.bInverseSquared
278       Обновляет DirectLighting операцией += с GetSimpleDynamicLighting(TranslatedWorldPosition, CameraVector, ScreenSpaceData.GBuffer.WorldNormal, ScreenSpaceData.AmbientOcclusion, ScreenSpaceData.GBuffer.DiffuseColor, ScreenSpaceData.GBuffer.SpecularColor, ScreenSpaceData.GBuffer.Roughness, SimpleLightData)
284 Возвращает DirectLighting
```

<a id="sym-918547"></a>

## GET_LIGHT_GRID_LOCAL_LIGHTING_SINGLE_SM

Shaders/Private/ClusteredDeferredShadingPixelShader.usf, строка 423 · prototype

```
GET_LIGHT_GRID_LOCAL_LIGHTING_SINGLE_SM(SHADINGMODELID_DEFAULT_LIT,PixelShadingModelID,CompositedLighting,ScreenUV,CulledLightGridHeader,Dither)
```

[Одноимённые определения макроса](macros.md#macro-582)

<a id="sym-918548"></a>

## GET_LIGHT_GRID_LOCAL_LIGHTING_SINGLE_SM

Shaders/Private/ClusteredDeferredShadingPixelShader.usf, строка 424 · prototype

```
GET_LIGHT_GRID_LOCAL_LIGHTING_SINGLE_SM(SHADINGMODELID_SUBSURFACE,PixelShadingModelID,CompositedLighting,ScreenUV,CulledLightGridHeader,Dither)
```

[Одноимённые определения макроса](macros.md#macro-582)

<a id="sym-918549"></a>

## GET_LIGHT_GRID_LOCAL_LIGHTING_SINGLE_SM

Shaders/Private/ClusteredDeferredShadingPixelShader.usf, строка 425 · prototype

```
GET_LIGHT_GRID_LOCAL_LIGHTING_SINGLE_SM(SHADINGMODELID_PREINTEGRATED_SKIN,PixelShadingModelID,CompositedLighting,ScreenUV,CulledLightGridHeader,Dither)
```

[Одноимённые определения макроса](macros.md#macro-582)

<a id="sym-918550"></a>

## GET_LIGHT_GRID_LOCAL_LIGHTING_SINGLE_SM

Shaders/Private/ClusteredDeferredShadingPixelShader.usf, строка 426 · prototype

```
GET_LIGHT_GRID_LOCAL_LIGHTING_SINGLE_SM(SHADINGMODELID_CLEAR_COAT,PixelShadingModelID,CompositedLighting,ScreenUV,CulledLightGridHeader,Dither)
```

[Одноимённые определения макроса](macros.md#macro-582)

<a id="sym-918551"></a>

## GET_LIGHT_GRID_LOCAL_LIGHTING_SINGLE_SM

Shaders/Private/ClusteredDeferredShadingPixelShader.usf, строка 427 · prototype

```
GET_LIGHT_GRID_LOCAL_LIGHTING_SINGLE_SM(SHADINGMODELID_SUBSURFACE_PROFILE,PixelShadingModelID,CompositedLighting,ScreenUV,CulledLightGridHeader,Dither)
```

[Одноимённые определения макроса](macros.md#macro-582)

<a id="sym-918552"></a>

## GET_LIGHT_GRID_LOCAL_LIGHTING_SINGLE_SM

Shaders/Private/ClusteredDeferredShadingPixelShader.usf, строка 428 · prototype

```
GET_LIGHT_GRID_LOCAL_LIGHTING_SINGLE_SM(SHADINGMODELID_TWOSIDED_FOLIAGE,PixelShadingModelID,CompositedLighting,ScreenUV,CulledLightGridHeader,Dither)
```

[Одноимённые определения макроса](macros.md#macro-582)

<a id="sym-918553"></a>

## GET_LIGHT_GRID_LOCAL_LIGHTING_SINGLE_SM

Shaders/Private/ClusteredDeferredShadingPixelShader.usf, строка 429 · prototype

```
GET_LIGHT_GRID_LOCAL_LIGHTING_SINGLE_SM(SHADINGMODELID_HAIR,PixelShadingModelID,CompositedLighting,ScreenUV,CulledLightGridHeader,Dither)
```

[Одноимённые определения макроса](macros.md#macro-582)

<a id="sym-918554"></a>

## GET_LIGHT_GRID_LOCAL_LIGHTING_SINGLE_SM

Shaders/Private/ClusteredDeferredShadingPixelShader.usf, строка 430 · prototype

```
GET_LIGHT_GRID_LOCAL_LIGHTING_SINGLE_SM(SHADINGMODELID_CLOTH,PixelShadingModelID,CompositedLighting,ScreenUV,CulledLightGridHeader,Dither)
```

[Одноимённые определения макроса](macros.md#macro-582)

<a id="sym-918555"></a>

## GET_LIGHT_GRID_LOCAL_LIGHTING_SINGLE_SM

Shaders/Private/ClusteredDeferredShadingPixelShader.usf, строка 431 · prototype

```
GET_LIGHT_GRID_LOCAL_LIGHTING_SINGLE_SM(SHADINGMODELID_EYE,PixelShadingModelID,CompositedLighting,ScreenUV,CulledLightGridHeader,Dither)
```

[Одноимённые определения макроса](macros.md#macro-582)

<a id="sym-918556"></a>

## GET_LIGHT_GRID_LOCAL_LIGHTING_SINGLE_SM

Shaders/Private/ClusteredDeferredShadingPixelShader.usf, строка 432 · prototype

```
GET_LIGHT_GRID_LOCAL_LIGHTING_SINGLE_SM(SHADINGMODELID_SINGLELAYERWATER,PixelShadingModelID,CompositedLighting,ScreenUV,CulledLightGridHeader,Dither)
```

[Одноимённые определения макроса](macros.md#macro-582)

<a id="sym-918557"></a>

## ConvertSourceRGBToDeficientRGB

Shaders/Private/ColorDeficiency.ush, строка 157 · function

```
float3 ConvertSourceRGBToDeficientRGB(float3 SourceRGB,float ColorVisionDeficiencySeverity,float ColorVisionDeficiencyType)
```

AST · строки 157–178

```
159 Объявляет — float3 DeficientRGB = SourceRGB;
160 Объявляет — int Index = (int)ColorVisionDeficiencySeverity * 3;
161 Если (ColorVisionDeficiencyType == CDV_Deuteranope)
163   Объявляет — float3x3 Mat = float3x3(RGB_2_Deuteranomaly[Index], RGB_2_Deuteranomaly[Index + 1], RGB_2_Deuteranomaly[Index + 2]);
164   Записывает в DeficientRGB значение mul(Mat, SourceRGB)
166 Иначе
166   Если (ColorVisionDeficiencyType == CDV_Protanope)
168     Объявляет — float3x3 Mat = float3x3(RGB_2_Protanomaly[Index], RGB_2_Protanomaly[Index + 1], RGB_2_Protanomaly[Index + 2]);
169     Записывает в DeficientRGB значение mul(Mat, SourceRGB)
171   Иначе
171     Если (ColorVisionDeficiencyType == CDV_Tritanope)
173       Объявляет — float3x3 Mat = float3x3(RGB_2_Tritanomaly[Index], RGB_2_Tritanomaly[Index + 1], RGB_2_Tritanomaly[Index + 2]);
174       Записывает в DeficientRGB значение mul(Mat, SourceRGB)
177 Возвращает DeficientRGB
```

<a id="sym-918558"></a>

## ColorDeficiency

Shaders/Private/ColorDeficiency.ush, строка 212 · function

```
float3 ColorDeficiency(float3 SourceRGB,float ColorVisionDeficiencyType,float ColorVisionDeficiencySeverity,float bCorrectDeficiency,float bSimulateCorrectionWithDeficiency)
```

AST · строки 212–254

```
214 Объявляет — float3 DeficientRGB = ConvertSourceRGBToDeficientRGB(SourceRGB, ColorVisionDeficiencySeverity, ColorVisionDeficiencyType);
216 Объявляет — float3 OutRGB = DeficientRGB;
218 Если (bCorrectDeficiency == 1)
220   Ветка препроцессора — #if USE_RGB_SPACE_CDV_CORRECTION
222     Объявляет — float3 ErrorRGB = (SourceRGB - DeficientRGB);
224     Ветка препроцессора — #if USE_SINGLE_DALTONIZE_MATRIX
226       Объявляет — float3 CorrectionRGB = mul(RGB_DALTONIZE_MAT, ErrorRGB);
227       Ветка препроцессора — #else
228         Объявляет — float3 CorrectionRGB = float3(0.0, 0.0, 0.0);
229         Если (ColorVisionDeficiencyType == CDV_Deuteranope)
231           Записывает в CorrectionRGB значение mul(RGB_DALTONIZE_GREEN_BLIND, ErrorRGB)
233         Иначе
233           Если (ColorVisionDeficiencyType == CDV_Protanope)
235             Записывает в CorrectionRGB значение mul(RGB_DALTONIZE_RED_BLIND, ErrorRGB)
237           Иначе
237             Если (ColorVisionDeficiencyType == CDV_Tritanope)
239               Записывает в CorrectionRGB значение mul(RGB_DALTONIZE_BLUE_BLIND, ErrorRGB)
244     Записывает в OutRGB значение SourceRGB + CorrectionRGB
247   Если (bSimulateCorrectionWithDeficiency == 1)
249     Записывает в OutRGB значение ConvertSourceRGBToDeficientRGB(OutRGB, ColorVisionDeficiencySeverity, ColorVisionDeficiencyType)
253 Возвращает OutRGB
```

<a id="sym-918559"></a>

## DeltaE_CIE76

Shaders/Private/ColorDifference.ush, строка 10 · function

```
float DeltaE_CIE76(float3 Lab0,float3 Lab1)
```

Возвращает результат length с аргументами Lab0 - Lab1. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 10–13

```
12 Возвращает length(Lab0 - Lab1)
```

<a id="sym-918560"></a>

## DeltaE_CIE94

Shaders/Private/ColorDifference.ush, строка 23 · function

```
float DeltaE_CIE94(float3 Lab0,float3 Lab1)
```

AST · строки 23–42

```
25 Объявляет — float Delta_L = Lab0.x - Lab1.x;
26 Объявляет — float C_1 = length(Lab0.yz);
27 Объявляет — float C_2 = length(Lab1.yz);
28 Объявляет — float Delta_C_ab = C_1 - C_2;
30 Объявляет — float2 Delta_ab = Lab0.yz - Lab1.yz;
31 Объявляет — float Delta_H_ab_sqr = length2(Delta_ab) - 2 * Delta_C_ab * Delta_C_ab;
33 Объявляет — float S_L = 1;
34 Объявляет — float S_C = 1 + CIE_K_1 * C_1;
35 Объявляет — float S_H = 1 + CIE_K_2 * C_2;
37 Возвращает sqrt( Delta_L * Delta_L / ((CIE_k_L * S_L) * (CIE_k_L * S_L)) + Delta_C_ab * Delta_C_ab / ((CIE_k_C * S_C) * (CIE_k_C * S_C)) + Delta_H_ab_sqr / ((CIE_k_H * S_H) * (CIE_k_H * S_H)) )
```

<a id="sym-918561"></a>

## CosDeg

Shaders/Private/ColorDifference.ush, строка 44 · function

```
float CosDeg(float Degree)
```

Возвращает результат cos с аргументами Degree * PI / 180.0f. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 44–47

```
46 Возвращает cos(Degree * PI / 180.0f)
```

<a id="sym-918562"></a>

## SinDeg

Shaders/Private/ColorDifference.ush, строка 49 · function

```
float SinDeg(float Degree)
```

Возвращает результат sin с аргументами Degree * PI / 180.0f. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 49–52

```
51 Возвращает sin(Degree * PI / 180.0f)
```

<a id="sym-918563"></a>

## DeltaE_CIE2000

Shaders/Private/ColorDifference.ush, строка 60 · function

```
float DeltaE_CIE2000(float3 Lab0,float3 Lab1)
```

AST · строки 60–130

```
62 Объявляет — float3 Lch0 = LAB_2_LCH(Lab0);
63 Объявляет — float3 Lch1 = LAB_2_LCH(Lab1);
65 Объявляет — float Delta_L = Lab1.x - Lab0.x;
66 Объявляет — float L_bar = (Lab1.x + Lab0.x) * 0.5f;
67 Объявляет — float C_bar = (Lch0.y + Lch1.y) * 0.5f;
69 Объявляет — float component = sqrt(pow(C_bar, 7) / (pow(C_bar, 7) + pow(25, 7)));
70 Объявляет — float G = 0.5f * (1.0f - component);
71 Объявляет — float a_1 = Lab0.y * (1.0f + G);
72 Объявляет — float a_2 = Lab1.y * (1.0f + G);
74 Объявляет — float C = (Lch0.y + Lch1.y) * 0.5f;
76 Объявляет — float3 Lch0_ap = LAB_2_LCH(float3(Lab0.x, a_1, Lab0.z));
77 Объявляет — float3 Lch1_ap = LAB_2_LCH(float3(Lab1.x, a_2, Lab1.z));
78 Объявляет — float C_bar_ap = (Lch0_ap.y + Lch1_ap.y) * 0.5f;
79 Объявляет — float Delta_C_ap = Lch1_ap.y - Lch0_ap.y;
81 Объявляет — float h1_ap = Lch0_ap.z;
82 Объявляет — float h2_ap = Lch1_ap.z;
84 Объявляет — float Abs_h2_ap_minus_h1_ap = abs(h1_ap - h2_ap);
85 Объявляет — float Delta_h_ap = (Abs_h2_ap_minus_h1_ap <= 180) ? (h2_ap - h1_ap) : ( (Abs_h2_ap_minus_h1_ap > 180 && h2_ap <= h1_ap) ? (h2_ap - h1_ap + 360) : (h2_ap - h1_ap - 360) );
90 Если (Lch0_ap.y == 0 || Lch1_ap.y == 0)
92   Записывает в Delta_h_ap значение 0.0f
96 Объявляет — float Delta_H_ap = 2 * sqrt(Lch0_ap.y * Lch1_ap.y) * SinDeg(Delta_h_ap * 0.5f);
97 Объявляет — float h1_ap_plus_h2_ap = h1_ap + h2_ap;
98 Объявляет — float H_bar_ap = (Abs_h2_ap_minus_h1_ap <= 180) ? (h1_ap_plus_h2_ap * 0.5f) : ( (Abs_h2_ap_minus_h1_ap > 180 && h1_ap_plus_h2_ap < 360) ? ((h1_ap_plus_h2_ap + 360) * 0.5f) : ((h1_ap_plus_h2_ap - 360) * 0.5f) );
104 Если (Lch0_ap.y == 0 || Lch1_ap.y == 0)
106   Записывает в H_bar_ap значение h1_ap_plus_h2_ap
110 Объявляет — float T = 1 - 0.17f * CosDeg(H_bar_ap - 30.0f) + 0.24f * CosDeg(2.0f * H_bar_ap) + 0.32f * CosDeg(3.0f * H_bar_ap + 6.0f) - 0.20f * CosDeg(4.0f * H_bar_ap - 63.0f);
113 Объявляет — float L_bar_minus_50_power2 = (L_bar - 50.0f) * (L_bar - 50.0f);
114 Объявляет — float S_L = 1 + 0.015f * L_bar_minus_50_power2 / sqrt(20.0f + L_bar_minus_50_power2);
115 Объявляет — float S_C = 1 + 0.045f * C_bar_ap;
116 Объявляет — float S_H = 1 + 0.015f * C_bar_ap * T;
117 Объявляет — float component_bar = sqrt(pow(C_bar_ap, 7) / (pow(C_bar_ap, 7) + pow(25, 7)));
118 Объявляет — float R_T = -2.0f * component_bar * SinDeg(60.0f * exp(-pow((H_bar_ap - 275.0f) / 25.0f, 2.0f)));
120 Объявляет — float C_component = Delta_C_ap / (CIE_k_C * S_C);
121 Объявляет — float H_component = Delta_H_ap / (CIE_k_H * S_H);
122 Объявляет — float Delta_E_Star_00 = sqrt( pow(Delta_L / (CIE_k_L * S_L), 2.0f) + pow(C_component, 2.0f) + pow(H_component, 2.0f) + R_T * C_component * H_component );
129 Возвращает Delta_E_Star_00
```

<a id="sym-918564"></a>

## ColorMapViridis

Shaders/Private/ColorMap.ush, строка 10 · function

```
float3 ColorMapViridis(float t)
```

AST · строки 10–22

```
12 Объявляет — const float3 c0 = float3(0.2777273272234177, 0.005407344544966578, 0.3340998053353061);
13 Объявляет — const float3 c1 = float3(0.1050930431085774, 1.404613529898575, 1.384590162594685);
14 Объявляет — const float3 c2 = float3(-0.3308618287255563, 0.214847559468213, 0.09509516302823659);
15 Объявляет — const float3 c3 = float3(-4.634230498983486, -5.799100973351585, -19.33244095627987);
16 Объявляет — const float3 c4 = float3(6.228269936347081, 14.17993336680509, 56.69055260068105);
17 Объявляет — const float3 c5 = float3(4.776384997670288, -13.74514537774601, -65.35303263337234);
18 Объявляет — const float3 c6 = float3(-5.435455855934631, 4.645852612178535, 26.3124352495832);
20 Записывает в t значение saturate(t)
21 Возвращает c0+t*(c1+t*(c2+t*(c3+t*(c4+t*(c5+t*c6)))))
```

<a id="sym-918565"></a>

## ColorMapPlasma

Shaders/Private/ColorMap.ush, строка 24 · function

```
float3 ColorMapPlasma(float t)
```

AST · строки 24–36

```
26 Объявляет — const float3 c0 = float3(0.05873234392399702, 0.02333670892565664, 0.5433401826748754);
27 Объявляет — const float3 c1 = float3(2.176514634195958, 0.2383834171260182, 0.7539604599784036);
28 Объявляет — const float3 c2 = float3(-2.689460476458034, -7.455851135738909, 3.110799939717086);
29 Объявляет — const float3 c3 = float3(6.130348345893603, 42.3461881477227, -28.51885465332158);
30 Объявляет — const float3 c4 = float3(-11.10743619062271, -82.66631109428045, 60.13984767418263);
31 Объявляет — const float3 c5 = float3(10.02306557647065, 71.41361770095349, -54.07218655560067);
32 Объявляет — const float3 c6 = float3(-3.658713842777788, -22.93153465461149, 18.19190778539828);
34 Записывает в t значение saturate(t)
35 Возвращает c0+t*(c1+t*(c2+t*(c3+t*(c4+t*(c5+t*c6)))))
```

<a id="sym-918566"></a>

## ColorMapMagma

Shaders/Private/ColorMap.ush, строка 38 · function

```
float3 ColorMapMagma(float t)
```

AST · строки 38–50

```
40 Объявляет — const float3 c0 = float3(-0.002136485053939582, -0.000749655052795221, -0.005386127855323933);
41 Объявляет — const float3 c1 = float3(0.2516605407371642, 0.6775232436837668, 2.494026599312351);
42 Объявляет — const float3 c2 = float3(8.353717279216625, -3.577719514958484, 0.3144679030132573);
43 Объявляет — const float3 c3 = float3(-27.66873308576866, 14.26473078096533, -13.64921318813922);
44 Объявляет — const float3 c4 = float3(52.17613981234068, -27.94360607168351, 12.94416944238394);
45 Объявляет — const float3 c5 = float3(-50.76852536473588, 29.04658282127291, 4.23415299384598);
46 Объявляет — const float3 c6 = float3(18.65570506591883, -11.48977351997711, -5.601961508734096);
48 Записывает в t значение saturate(t)
49 Возвращает c0+t*(c1+t*(c2+t*(c3+t*(c4+t*(c5+t*c6)))))
```

<a id="sym-918567"></a>

## ColorMapInferno

Shaders/Private/ColorMap.ush, строка 52 · function

```
float3 ColorMapInferno(float t)
```

AST · строки 52–64

```
54 Объявляет — const float3 c0 = float3(0.0002189403691192265, 0.001651004631001012, -0.01948089843709184);
55 Объявляет — const float3 c1 = float3(0.1065134194856116, 0.5639564367884091, 3.932712388889277);
56 Объявляет — const float3 c2 = float3(11.60249308247187, -3.972853965665698, -15.9423941062914);
57 Объявляет — const float3 c3 = float3(-41.70399613139459, 17.43639888205313, 44.35414519872813);
58 Объявляет — const float3 c4 = float3(77.162935699427, -33.40235894210092, -81.80730925738993);
59 Объявляет — const float3 c5 = float3(-71.31942824499214, 32.62606426397723, 73.20951985803202);
60 Объявляет — const float3 c6 = float3(25.13112622477341, -12.24266895238567, -23.07032500287172);
62 Записывает в t значение saturate(t)
63 Возвращает c0+t*(c1+t*(c2+t*(c3+t*(c4+t*(c5+t*c6)))))
```

<a id="sym-918568"></a>

## ColorMapTurbo

Shaders/Private/ColorMap.ush, строка 68 · function

```
float3 ColorMapTurbo(float t)
```

AST · строки 68–80

```
70 Объявляет — const float3 c0 = float3(0.1140890109226559, 0.06288340699912215, 0.2248337216805064);
71 Объявляет — const float3 c1 = float3(6.716419496985708, 3.182286745507602, 7.571581586103393);
72 Объявляет — const float3 c2 = float3(-66.09402360453038, -4.9279827041226, -10.09439367561635);
73 Объявляет — const float3 c3 = float3(228.7660791526501, 25.04986699771073, -91.54105330182436);
74 Объявляет — const float3 c4 = float3(-334.8351565777451, -69.31749712757485, 288.5858850615712);
75 Объявляет — const float3 c5 = float3(218.7637218434795, 67.52150567819112, -305.2045772184957);
76 Объявляет — const float3 c6 = float3(-52.88903478218835, -21.54527364654712, 110.5174647748972);
78 Записывает в t значение saturate(t)
79 Возвращает c0+t*(c1+t*(c2+t*(c3+t*(c4+t*(c5+t*c6)))))
```

<a id="sym-918569"></a>

## GetHSVDebugColor

Shaders/Private/ColorMap.ush, строка 88 · function

```
float3 GetHSVDebugColor(float x)
```

AST · строки 88–92

```
90 Объявляет — float c = (1 - saturate(x)) * 0.6;
91 Возвращает x > 0 ? HSV_2_LinearRGB(float3(c, 1, 1)) : float3(0, 0, 0)
```

<a id="sym-918570"></a>

## sRGB_2_LMS

Shaders/Private/ColorSpace.ush, строка 25 · function

```
float3 sRGB_2_LMS(float3 RGB)
```

Возвращает результат mul с аргументами sRGB_2_LMS_MAT, RGB. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 25–28

```
27 Возвращает mul(sRGB_2_LMS_MAT, RGB)
```

<a id="sym-918571"></a>

## LMS_2_sRGB

Shaders/Private/ColorSpace.ush, строка 30 · function

```
float3 LMS_2_sRGB(float3 LMS)
```

Возвращает результат mul с аргументами LMS_2_sRGB_MAT, LMS. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 30–33

```
32 Возвращает mul(LMS_2_sRGB_MAT, LMS)
```

<a id="sym-918572"></a>

## LinearRGB_2_XYZ

Shaders/Private/ColorSpace.ush, строка 54 · function

```
float3 LinearRGB_2_XYZ(float3 LinearRGB)
```

AST · строки 54–61

```
56 Ветка препроцессора — #if WORKING_COLOR_SPACE_IS_SRGB
57   Возвращает mul(Linear_sRGB_2_XYZ_MAT, LinearRGB)
58   Ветка препроцессора — #else
59     Возвращает mul(WORKING_COLOR_SPACE_RGB_TO_XYZ_MAT, LinearRGB)
```

<a id="sym-918573"></a>

## XYZ_2_LinearRGB

Shaders/Private/ColorSpace.ush, строка 63 · function

```
float3 XYZ_2_LinearRGB(float3 XYZ)
```

AST · строки 63–70

```
65 Ветка препроцессора — #if WORKING_COLOR_SPACE_IS_SRGB
66   Возвращает mul(XYZ_2_Linear_sRGB_MAT, XYZ)
67   Ветка препроцессора — #else
68     Возвращает mul(XYZ_TO_RGB_WORKING_COLOR_SPACE_MAT, XYZ)
```

<a id="sym-918574"></a>

## xyz_otherwise

Shaders/Private/ColorSpace.ush, строка 89 · function

```
float xyz_otherwise(float t)
```

AST · строки 89–92

```
91 Возвращает (t / (3.0 * XYZ_2_LAB_DELTA_SQUARED)) + 4.0 / 29.0
```

<a id="sym-918575"></a>

## LinearRGB_2_LAB

Shaders/Private/ColorSpace.ush, строка 94 · function

```
float3 LinearRGB_2_LAB(float3 LinearRGB)
```

AST · строки 94–111

```
96 Объявляет — float3 XYZ = LinearRGB_2_XYZ(LinearRGB);
98 Объявляет — float t_X = XYZ.x / XYZ_WHITE_REF_NOMINAL.x;
99 Объявляет — float t_Y = XYZ.y / XYZ_WHITE_REF_NOMINAL.y;
100 Объявляет — float t_Z = XYZ.z / XYZ_WHITE_REF_NOMINAL.z;
102 Объявляет — float f_X = (t_X > XYZ_2_LAB_DELTA_CUBED) ? pow(max(t_X, XYZ_2_LAB_DELTA_CUBED), 1.0 / 3.0) : xyz_otherwise(t_X);
103 Объявляет — float f_Y = (t_Y > XYZ_2_LAB_DELTA_CUBED) ? pow(max(t_Y, XYZ_2_LAB_DELTA_CUBED), 1.0 / 3.0) : xyz_otherwise(t_Y);
104 Объявляет — float f_Z = (t_Z > XYZ_2_LAB_DELTA_CUBED) ? pow(max(t_Z, XYZ_2_LAB_DELTA_CUBED), 1.0 / 3.0) : xyz_otherwise(t_Z);
106 Объявляет — float L = ( 116.0 * f_Y ) - 16.0;
107 Объявляет — float a = 500.0 * ( f_X - f_Y );
108 Объявляет — float b = 200.0 * ( f_Y - f_Z );
110 Возвращает float3(L, a, b)
```

<a id="sym-918576"></a>

## lab_otherwise

Shaders/Private/ColorSpace.ush, строка 113 · function

```
float lab_otherwise(float t)
```

AST · строки 113–116

```
115 Возвращает (3.0 * XYZ_2_LAB_DELTA_SQUARED) * (t - (4.0 / 29.0))
```

<a id="sym-918577"></a>

## LAB_2_LinearRGB

Shaders/Private/ColorSpace.ush, строка 118 · function

```
float3 LAB_2_LinearRGB(float3 LAB)
```

AST · строки 118–152

```
120 Объявляет — float L = LAB.x;
121 Объявляет — float a = LAB.y;
122 Объявляет — float b = LAB.z;
124 Объявляет — float t_y = (L + 16.0) / 116.0;
125 Объявляет — float t_x = t_y + (a / 500.0);
126 Объявляет — float t_z = t_y - (b / 200.0);
128 Объявляет — float f_x = pow(t_x, 3.0);
129 Объявляет — float f_y = pow(t_y, 3.0);
130 Объявляет — float f_z = pow(t_z, 3.0);
132 Если (f_x <= XYZ_2_LAB_DELTA_CUBED)
134   Записывает в f_x значение lab_otherwise(t_x)
137 Если (f_y <= XYZ_2_LAB_DELTA_CUBED)
139   Записывает в f_y значение lab_otherwise(t_y)
142 Если (f_z <= XYZ_2_LAB_DELTA_CUBED)
144   Записывает в f_z значение lab_otherwise(t_z)
147 Объявляет — float X = XYZ_WHITE_REF_NOMINAL.x * f_x;
148 Объявляет — float Y = XYZ_WHITE_REF_NOMINAL.y * f_y;
149 Объявляет — float Z = XYZ_WHITE_REF_NOMINAL.z * f_z;
151 Возвращает XYZ_2_LinearRGB(float3(X, Y, Z))
```

<a id="sym-918578"></a>

## LinearRGB_2_YCoCg

Shaders/Private/ColorSpace.ush, строка 166 · function

```
float3 LinearRGB_2_YCoCg(float3 RGB)
```

AST · строки 166–174

```
168 Объявляет — float Y = dot(RGB, float3(1, 2, 1));
169 Объявляет — float Co = dot(RGB, float3(2, 0, -2));
170 Объявляет — float Cg = dot(RGB, float3(-1, 2, -1));
172 Объявляет — float3 YCoCg = float3(Y, Co, Cg);
173 Возвращает YCoCg
```

<a id="sym-918579"></a>

## YCoCg_2_LinearRGB

Shaders/Private/ColorSpace.ush, строка 176 · function

```
float3 YCoCg_2_LinearRGB(float3 YCoCg)
```

AST · строки 176–188

```
178 Объявляет — float Y = YCoCg.x * 0.25;
179 Объявляет — float Co = YCoCg.y * 0.25;
180 Объявляет — float Cg = YCoCg.z * 0.25;
182 Объявляет — float R = Y + Co - Cg;
183 Объявляет — float G = Y + Cg;
184 Объявляет — float B = Y - Co - Cg;
186 Объявляет — float3 RGB = float3(R, G, B);
187 Возвращает RGB
```

<a id="sym-918580"></a>

## YCoCg_2_LCoCg

Shaders/Private/ColorSpace.ush, строка 190 · function

```
float3 YCoCg_2_LCoCg(float3 YCoCg)
```

AST · строки 190–195

```
192 Возвращает float3( YCoCg.x, YCoCg.yz * (YCoCg.x > 0 ? rcp(YCoCg.x) : 0))
```

<a id="sym-918581"></a>

## LCoCg_2_YCoCg

Shaders/Private/ColorSpace.ush, строка 197 · function

```
float3 LCoCg_2_YCoCg(float3 LCoCg)
```

Возвращает результат float3 с аргументами LCoCg.x, LCoCg.x * LCoCg.yz. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 197–200

```
199 Возвращает float3(LCoCg.x, LCoCg.x * LCoCg.yz)
```

<a id="sym-918582"></a>

## LinearRGB_2_LCoCg

Shaders/Private/ColorSpace.ush, строка 202 · function

```
float3 LinearRGB_2_LCoCg(float3 RGB)
```

AST · строки 202–205

```
204 Возвращает YCoCg_2_LCoCg(LinearRGB_2_YCoCg(RGB))
```

<a id="sym-918583"></a>

## LCoCg_2_LinearRGB

Shaders/Private/ColorSpace.ush, строка 207 · function

```
float3 LCoCg_2_LinearRGB(float3 LCoCg)
```

AST · строки 207–210

```
209 Возвращает YCoCg_2_LinearRGB(LCoCg_2_YCoCg(LCoCg))
```

<a id="sym-918584"></a>

## LinearRGB_2_NormalisedYCoCg

Shaders/Private/ColorSpace.ush, строка 213 · function

```
float3 LinearRGB_2_NormalisedYCoCg(float3 RGB)
```

AST · строки 213–216

```
215 Возвращает LinearRGB_2_YCoCg(RGB) * float3(1.0f / LINEARRGB_2_YCOCG_LUMA_MULTIPLIER, 0.25f, 0.25f) + float3(0.0f, 0.5f, 0.5f)
```

<a id="sym-918585"></a>

## NormalisedYCoCg_2_LinearRGB

Shaders/Private/ColorSpace.ush, строка 218 · function

```
float3 NormalisedYCoCg_2_LinearRGB(float3 YCoCg)
```

AST · строки 218–221

```
220 Возвращает YCoCg_2_LinearRGB(YCoCg * float3(LINEARRGB_2_YCOCG_LUMA_MULTIPLIER, 4.0f, 4.0f) + float3(0.0f, -2.0f, -2.0f))
```

<a id="sym-918586"></a>

## HUE_2_LinearRGB

Shaders/Private/ColorSpace.ush, строка 227 · function

```
float3 HUE_2_LinearRGB(in float H)
```

AST · строки 227–233

```
229 Объявляет — float R = abs(H * 6 - 3) - 1;
230 Объявляет — float G = 2 - abs(H * 6 - 2);
231 Объявляет — float B = 2 - abs(H * 6 - 4);
232 Возвращает saturate(float3(R, G, B))
```

<a id="sym-918587"></a>

## HSV_2_LinearRGB

Shaders/Private/ColorSpace.ush, строка 235 · function

```
float3 HSV_2_LinearRGB(in float3 HSV)
```

AST · строки 235–239

```
237 Объявляет — float3 RGB = HUE_2_LinearRGB(HSV.x);
238 Возвращает ((RGB - 1) * HSV.y + 1) * HSV.z
```

<a id="sym-918588"></a>

## RGB_2_HCV

Shaders/Private/ColorSpace.ush, строка 241 · function

```
float3 RGB_2_HCV(in float3 RGB)
```

AST · строки 241–249

```
244 Объявляет — float4 P = (RGB.g < RGB.b) ? float4(RGB.bg, -1.0f, 2.0f / 3.0f): float4(RGB.gb, 0.0f, -1.0f / 3.0f);
245 Объявляет — float4 Q = (RGB.r < P.x) ? float4(P.xyw, RGB.r) : float4(RGB.r, P.yzx);
246 Объявляет — float Chroma = Q.x - min(Q.w, Q.y);
247 Объявляет — float Hue = abs((Q.w - Q.y) / (6.0f * Chroma + 1e-10f) + Q.z);
248 Возвращает float3(Hue, Chroma, Q.x)
```

<a id="sym-918589"></a>

## LinearRGB_2_HSV

Shaders/Private/ColorSpace.ush, строка 251 · function

```
float3 LinearRGB_2_HSV(in float3 RGB)
```

AST · строки 251–256

```
253 Объявляет — float3 HCV = RGB_2_HCV(RGB);
254 Объявляет — float s = HCV.y / (HCV.z + 1e-10f);
255 Возвращает float3(HCV.x, s, HCV.z)
```

<a id="sym-918590"></a>

## HSV_2_LinearRGB_Smooth

Shaders/Private/ColorSpace.ush, строка 259 · function

```
float3 HSV_2_LinearRGB_Smooth(float3 HSV)
```

AST · строки 259–264

```
261 Объявляет — float3 RGB = clamp(abs((HSV.x * 6.0 + float3(0.0, 4.0, 2.0)) % 6.0 - 3.0) - 1.0, 0.0, 1.0);
262 Записывает в RGB значение RGB * RGB * (3.0 - 2.0 * RGB)
263 Возвращает HSV.z * lerp(float3(1.0, 1.0, 1.0), RGB, HSV.y)
```

<a id="sym-918591"></a>

## LAB_2_LCH

Shaders/Private/ColorSpace.ush, строка 270 · function

```
float3 LAB_2_LCH(float3 LAB)
```

AST · строки 270–284

```
272 Объявляет — float3 LCH;
273 Записывает в LCH.x значение LAB.x
274 Записывает в LCH.y значение length(LAB.yz)
275 Объявляет — float HInDegree0To360 = 0.0f;
277 Если (LAB.z != 0 || LAB.y != 0)
279   Записывает в HInDegree0To360 значение atan2(LAB.z, LAB.y) * 180 / 3.1415926535897932f
280   Обновляет HInDegree0To360 операцией += с lerp(0, 360.0f, HInDegree0To360 < 0)
282 Записывает в LCH.z значение HInDegree0To360
283 Возвращает LCH
```

<a id="sym-918592"></a>

## SRGBCoefficientsToWorkingColorSpace

Shaders/Private/ColorSpace.ush, строка 290 · function

```
float3 SRGBCoefficientsToWorkingColorSpace(in float3 CoefficientsSRGB)
```

AST · строки 290–299

```
292 Ветка препроцессора — #if WORKING_COLOR_SPACE_IS_SRGB
293   Возвращает CoefficientsSRGB
294   Ветка препроцессора — #else
295     Объявляет — float3 TransmittanceSRGB = exp(-CoefficientsSRGB);
296     Объявляет — float3 TransmittanceWCS = mul(SRGB_TO_WORKING_COLOR_SPACE_MAT, TransmittanceSRGB);
297     Возвращает -log(TransmittanceWCS)
```

<a id="sym-918593"></a>

## SRGBColorToWorkingColorSpace

Shaders/Private/ColorSpace.ush, строка 301 · function

```
float3 SRGBColorToWorkingColorSpace(in float3 ColorSRGB)
```

AST · строки 301–308

```
303 Ветка препроцессора — #if WORKING_COLOR_SPACE_IS_SRGB
304   Возвращает ColorSRGB
305   Ветка препроцессора — #else
306     Возвращает mul(SRGB_TO_WORKING_COLOR_SPACE_MAT, ColorSRGB)
```

<a id="sym-918594"></a>

## ReplicateChannel

Shaders/Private/ColorUtils.ush, строка 11 · function

```
void ReplicateChannel(inout float4 BaseColor,half4 InComponentReplicate,half4 InComponentReplicateAlpha)
```

AST · строки 11–22

```
13 Ветка препроцессора — #if FEATURE_LEVEL >= FEATURE_LEVEL_SM4
16   Если (any(InComponentReplicate != 0.0))
18     Записывает в BaseColor значение dot(BaseColor,InComponentReplicate)
21 Записывает в BaseColor.a значение dot(BaseColor,InComponentReplicateAlpha)
```

<a id="sym-918595"></a>

## YuvToRgb

Shaders/Private/ColorUtils.ush, строка 25 · function

```
float3 YuvToRgb(float3 YUV,float4x4 ColorTransform,uint SrgbToLinear)
```

AST · строки 25–38

```
27 Объявляет — float3x3 Coeff = float3x3( ColorTransform[0].xyz, ColorTransform[1].xyz, ColorTransform[2].xyz );
34 Обновляет YUV операцией -= с float3(ColorTransform[0].w, ColorTransform[1].w, ColorTransform[2].w)
35 Объявляет — float3 sRGB = mul(Coeff, YUV);
37 Возвращает (SrgbToLinear == 1) ? sRGBToLinear(sRGB) : sRGB
```

<a id="sym-918596"></a>

## RgbToYuv

Shaders/Private/ColorUtils.ush, строка 41 · function

```
float3 RgbToYuv(float3 RGB,float4x4 ColorTransform,uint InLinearToSrgb)
```

AST · строки 41–58

```
43 Объявляет — float3 TempRGB = RGB;
44 Если (InLinearToSrgb == 1)
46   Записывает в TempRGB значение LinearToSrgb(RGB)
51 Объявляет — float3 YUV = mul(ColorTransform, float4(TempRGB, 1.0f)).xyz;
53 Возвращает float3( clamp(YUV.x, 0.0f, 1.0f), clamp(YUV.y, 0.0f, 1.0f), clamp(YUV.z, 0.0f, 1.0f) )
```

<a id="sym-918597"></a>

## ConstructFloatDeriv

Shaders/Private/Common.ush, строка 66 · function

```
FloatDeriv ConstructFloatDeriv(float InValue,float InDdx,float InDdy)
```

AST · строки 66–73

```
68 Объявляет — FloatDeriv Ret;
69 Записывает в Ret.Value значение InValue
70 Записывает в Ret.Ddx значение InDdx
71 Записывает в Ret.Ddy значение InDdy
72 Возвращает Ret
```

<a id="sym-918598"></a>

## ConstructFloatDeriv2

Shaders/Private/Common.ush, строка 75 · function

```
FloatDeriv2 ConstructFloatDeriv2(float2 InValue,float2 InDdx,float2 InDdy)
```

AST · строки 75–82

```
77 Объявляет — FloatDeriv2 Ret;
78 Записывает в Ret.Value значение InValue
79 Записывает в Ret.Ddx значение InDdx
80 Записывает в Ret.Ddy значение InDdy
81 Возвращает Ret
```

<a id="sym-918599"></a>

## ConstructFloatDeriv3

Shaders/Private/Common.ush, строка 84 · function

```
FloatDeriv3 ConstructFloatDeriv3(float3 InValue,float3 InDdx,float3 InDdy)
```

AST · строки 84–91

```
86 Объявляет — FloatDeriv3 Ret;
87 Записывает в Ret.Value значение InValue
88 Записывает в Ret.Ddx значение InDdx
89 Записывает в Ret.Ddy значение InDdy
90 Возвращает Ret
```

<a id="sym-918600"></a>

## ConstructFloatDeriv4

Shaders/Private/Common.ush, строка 93 · function

```
FloatDeriv4 ConstructFloatDeriv4(float4 InValue,float4 InDdx,float4 InDdy)
```

AST · строки 93–100

```
95 Объявляет — FloatDeriv4 Ret;
96 Записывает в Ret.Value значение InValue
97 Записывает в Ret.Ddx значение InDdx
98 Записывает в Ret.Ddy значение InDdy
99 Возвращает Ret
```

<a id="sym-918601"></a>

## NearestDeviceDepth

Shaders/Private/Common.ush, строка 117 · function

```
float NearestDeviceDepth(float DepthA,float DepthB,float DepthC=FarDepthValue)
```

Возвращает результат max3 с аргументами DepthA, DepthB, DepthC. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 117–123

```
122 Возвращает max3(DepthA, DepthB, DepthC)
```

<a id="sym-918602"></a>

## FarthestDeviceDepth

Shaders/Private/Common.ush, строка 125 · function

```
float FarthestDeviceDepth(float DepthA,float DepthB,float DepthC=NearDepthValue)
```

Возвращает результат min3 с аргументами DepthA, DepthB, DepthC. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 125–131

```
130 Возвращает min3(DepthA, DepthB, DepthC)
```

<a id="sym-918603"></a>

## FmodFloor

Shaders/Private/Common.ush, строка 193 · function

```
float FmodFloor(float Lhs,float Rhs)
```

AST · строки 193–196

```
195 Возвращает Lhs - floor(Lhs / Rhs) * Rhs
```

<a id="sym-918604"></a>

## FmodFloor

Shaders/Private/Common.ush, строка 198 · function

```
float2 FmodFloor(float2 Lhs,float2 Rhs)
```

AST · строки 198–201

```
200 Возвращает Lhs - floor(Lhs / Rhs) * Rhs
```

<a id="sym-918605"></a>

## FmodFloor

Shaders/Private/Common.ush, строка 203 · function

```
float3 FmodFloor(float3 Lhs,float3 Rhs)
```

AST · строки 203–206

```
205 Возвращает Lhs - floor(Lhs / Rhs) * Rhs
```

<a id="sym-918606"></a>

## FmodFloor

Shaders/Private/Common.ush, строка 208 · function

```
float4 FmodFloor(float4 Lhs,float4 Rhs)
```

AST · строки 208–211

```
210 Возвращает Lhs - floor(Lhs / Rhs) * Rhs
```

<a id="sym-918607"></a>

## VectorSum

Shaders/Private/Common.ush, строка 213 · function

```
float VectorSum(float V)
```

AST · строки 213–213

```
213 Возвращает V
```

<a id="sym-918608"></a>

## VectorSum

Shaders/Private/Common.ush, строка 214 · function

```
float VectorSum(float2 V)
```

AST · строки 214–214

```
214 Возвращает V.x + V.y
```

<a id="sym-918609"></a>

## VectorSum

Shaders/Private/Common.ush, строка 215 · function

```
float VectorSum(float3 V)
```

AST · строки 215–215

```
215 Возвращает V.x + V.y + V.z
```

<a id="sym-918610"></a>

## VectorSum

Shaders/Private/Common.ush, строка 216 · function

```
float VectorSum(float4 V)
```

AST · строки 216–216

```
216 Возвращает V.x + V.y + V.z + V.w
```

<a id="sym-918611"></a>

## ComputeRayConeLod

Shaders/Private/Common.ush, строка 269 · function

```
float ComputeRayConeLod(Texture2D Tex)
```

AST · строки 269–279

```
271 Ветка препроцессора — #if USE_RAYTRACED_TEXTURE_RAYCONE_LOD
272   Объявляет — uint2 Dimensions;
273   Вызывает Tex.GetDimensions(Dimensions.x, Dimensions.y)
274   Объявляет — int TexArea = Dimensions.x * Dimensions.y;
275   Возвращает 0.5f * log2(GlobalRayCone_TexArea * TexArea)
276   Ветка препроцессора — #else
277     Возвращает FORCED_TEXTURE_MIP
```

<a id="sym-918612"></a>

## ClampToHalfFloatRange

Shaders/Private/Common.ush, строка 281 · function

```
float ClampToHalfFloatRange(float X)
```

AST · строки 281–281

```
281 Возвращает clamp(X, float(0), MaxHalfFloat)
```

<a id="sym-918613"></a>

## ClampToHalfFloatRange

Shaders/Private/Common.ush, строка 282 · function

```
float2 ClampToHalfFloatRange(float2 X)
```

AST · строки 282–282

```
282 Возвращает clamp(X, float(0).xx, MaxHalfFloat.xx)
```

<a id="sym-918614"></a>

## ClampToHalfFloatRange

Shaders/Private/Common.ush, строка 283 · function

```
float3 ClampToHalfFloatRange(float3 X)
```

AST · строки 283–283

```
283 Возвращает clamp(X, float(0).xxx, MaxHalfFloat.xxx)
```

<a id="sym-918615"></a>

## ClampToHalfFloatRange

Shaders/Private/Common.ush, строка 284 · function

```
float4 ClampToHalfFloatRange(float4 X)
```

AST · строки 284–284

```
284 Возвращает clamp(X, float(0).xxxx, MaxHalfFloat.xxxx)
```

<a id="sym-918616"></a>

## Texture1DSample

Shaders/Private/Common.ush, строка 288 · function

```
MaterialFloat4 Texture1DSample(Texture1D Tex,SamplerState Sampler,float UV)
```

AST · строки 288–295

```
290 Ветка препроцессора — #if USE_FORCE_TEXTURE_MIP
291   Возвращает Tex.SampleLevel(Sampler, UV, 0)
292   Ветка препроцессора — #else
293     Возвращает Tex.Sample(Sampler, UV)
```

<a id="sym-918617"></a>

## Texture2DSample

Shaders/Private/Common.ush, строка 296 · function

```
MaterialFloat4 Texture2DSample(Texture2D Tex,SamplerState Sampler,float2 UV)
```

AST · строки 296–303

```
298 Ветка препроцессора — #if USE_FORCE_TEXTURE_MIP
299   Возвращает Tex.SampleLevel(Sampler, UV, ComputeRayConeLod(Tex) + GlobalTextureMipBias)
300   Ветка препроцессора — #else
301     Возвращает Tex.Sample(Sampler, UV)
```

<a id="sym-918618"></a>

## Texture2DSample

Shaders/Private/Common.ush, строка 304 · function

```
MaterialFloat4 Texture2DSample(Texture2D Tex,SamplerState Sampler,FloatDeriv2 UV)
```

AST · строки 304–311

```
306 Ветка препроцессора — #if USE_FORCE_TEXTURE_MIP
307   Возвращает Tex.SampleLevel(Sampler, UV.Value, ComputeRayConeLod(Tex) + GlobalTextureMipBias)
308   Ветка препроцессора — #else
309     Возвращает Tex.SampleGrad(Sampler, UV.Value, UV.Ddx, UV.Ddy)
```

<a id="sym-918619"></a>

## Texture2DSample_A8

Shaders/Private/Common.ush, строка 312 · function

```
MaterialFloat Texture2DSample_A8(Texture2D Tex,SamplerState Sampler,float2 UV)
```

AST с фрагментами · строки 312–319

```
314 Ветка препроцессора — #if USE_FORCE_TEXTURE_MIP
315   Возвращает Tex.SampleLevel(Sampler, UV, ComputeRayConeLod(Tex) + GlobalTextureMipBias)
315   Операция — A8_SAMPLE_MASK
316   Ветка препроцессора — #else
317     Возвращает Tex.Sample(Sampler, UV)
317     Операция — A8_SAMPLE_MASK
```

<a id="sym-918620"></a>

## Texture3DSample

Shaders/Private/Common.ush, строка 320 · function

```
MaterialFloat4 Texture3DSample(Texture3D Tex,SamplerState Sampler,float3 UV)
```

AST · строки 320–327

```
322 Ветка препроцессора — #if USE_FORCE_TEXTURE_MIP
323   Возвращает Tex.SampleLevel(Sampler, UV, 0)
324   Ветка препроцессора — #else
325     Возвращает Tex.Sample(Sampler, UV)
```

<a id="sym-918621"></a>

## TextureCubeSample

Shaders/Private/Common.ush, строка 328 · function

```
MaterialFloat4 TextureCubeSample(TextureCube Tex,SamplerState Sampler,float3 UV)
```

AST · строки 328–335

```
330 Ветка препроцессора — #if USE_FORCE_TEXTURE_MIP
331   Возвращает Tex.SampleLevel(Sampler, UV, 0)
332   Ветка препроцессора — #else
333     Возвращает Tex.Sample(Sampler, UV)
```

<a id="sym-918622"></a>

## Texture2DArraySample

Shaders/Private/Common.ush, строка 336 · function

```
MaterialFloat4 Texture2DArraySample(Texture2DArray Tex,SamplerState Sampler,float3 UV)
```

AST · строки 336–343

```
338 Ветка препроцессора — #if USE_FORCE_TEXTURE_MIP
339   Возвращает Tex.SampleLevel(Sampler, UV, 0)
340   Ветка препроцессора — #else
341     Возвращает Tex.Sample(Sampler, UV)
```

<a id="sym-918623"></a>

## Texture1DSampleLevel

Shaders/Private/Common.ush, строка 344 · function

```
MaterialFloat4 Texture1DSampleLevel(Texture1D Tex,SamplerState Sampler,float UV,MaterialFloat Mip)
```

Возвращает результат Tex.SampleLevel с аргументами Sampler, UV, Mip. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 344–347

```
346 Возвращает Tex.SampleLevel(Sampler, UV, Mip)
```

<a id="sym-918624"></a>

## Texture2DSampleLevel

Shaders/Private/Common.ush, строка 348 · function

```
MaterialFloat4 Texture2DSampleLevel(Texture2D Tex,SamplerState Sampler,float2 UV,MaterialFloat Mip)
```

Возвращает результат Tex.SampleLevel с аргументами Sampler, UV, Mip. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 348–351

```
350 Возвращает Tex.SampleLevel(Sampler, UV, Mip)
```

<a id="sym-918625"></a>

## Texture2DSampleBias

Shaders/Private/Common.ush, строка 352 · function

```
MaterialFloat4 Texture2DSampleBias(Texture2D Tex,SamplerState Sampler,float2 UV,MaterialFloat MipBias)
```

AST · строки 352–359

```
354 Ветка препроцессора — #if USE_FORCE_TEXTURE_MIP
355   Возвращает Tex.SampleLevel(Sampler, UV, ComputeRayConeLod(Tex) + MipBias + GlobalTextureMipBias)
356   Ветка препроцессора — #else
357     Возвращает Tex.SampleBias(Sampler, UV, MipBias)
```

<a id="sym-918626"></a>

## Texture2DSampleGrad

Shaders/Private/Common.ush, строка 360 · function

```
MaterialFloat4 Texture2DSampleGrad(Texture2D Tex,SamplerState Sampler,float2 UV,MaterialFloat2 DDX,MaterialFloat2 DDY)
```

Возвращает результат Tex.SampleGrad с аргументами Sampler, UV, DDX, DDY. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 360–363

```
362 Возвращает Tex.SampleGrad(Sampler, UV, DDX, DDY)
```

<a id="sym-918627"></a>

## Texture3DSampleLevel

Shaders/Private/Common.ush, строка 364 · function

```
MaterialFloat4 Texture3DSampleLevel(Texture3D Tex,SamplerState Sampler,float3 UV,MaterialFloat Mip)
```

Возвращает результат Tex.SampleLevel с аргументами Sampler, UV, Mip. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 364–367

```
366 Возвращает Tex.SampleLevel(Sampler, UV, Mip)
```

<a id="sym-918628"></a>

## Texture3DSampleBias

Shaders/Private/Common.ush, строка 368 · function

```
MaterialFloat4 Texture3DSampleBias(Texture3D Tex,SamplerState Sampler,float3 UV,MaterialFloat MipBias)
```

AST · строки 368–375

```
370 Ветка препроцессора — #if USE_FORCE_TEXTURE_MIP
371   Возвращает Tex.SampleLevel(Sampler, UV, 0)
372   Ветка препроцессора — #else
373     Возвращает Tex.SampleBias(Sampler, UV, MipBias)
```

<a id="sym-918629"></a>

## Texture3DSampleGrad

Shaders/Private/Common.ush, строка 376 · function

```
MaterialFloat4 Texture3DSampleGrad(Texture3D Tex,SamplerState Sampler,float3 UV,MaterialFloat3 DDX,MaterialFloat3 DDY)
```

Возвращает результат Tex.SampleGrad с аргументами Sampler, UV, DDX, DDY. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 376–379

```
378 Возвращает Tex.SampleGrad(Sampler, UV, DDX, DDY)
```

<a id="sym-918630"></a>

## Texture2DArraySampleLevel

Shaders/Private/Common.ush, строка 380 · function

```
MaterialFloat4 Texture2DArraySampleLevel(Texture2DArray Tex,SamplerState Sampler,float3 UV,MaterialFloat Mip)
```

Возвращает результат Tex.SampleLevel с аргументами Sampler, UV, Mip. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 380–383

```
382 Возвращает Tex.SampleLevel(Sampler, UV, Mip)
```

<a id="sym-918631"></a>

## TextureCubeSampleLevel

Shaders/Private/Common.ush, строка 384 · function

```
MaterialFloat4 TextureCubeSampleLevel(TextureCube Tex,SamplerState Sampler,float3 UV,MaterialFloat Mip)
```

Возвращает результат Tex.SampleLevel с аргументами Sampler, UV, Mip. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 384–387

```
386 Возвращает Tex.SampleLevel(Sampler, UV, Mip)
```

<a id="sym-918632"></a>

## TextureCubeSampleDepthLevel

Shaders/Private/Common.ush, строка 388 · function

```
MaterialFloat TextureCubeSampleDepthLevel(TextureCube TexDepth,SamplerState Sampler,float3 UV,MaterialFloat Mip)
```

AST · строки 388–391

```
390 Возвращает TexDepth.SampleLevel(Sampler, UV, Mip).x
```

<a id="sym-918633"></a>

## TextureCubeSampleBias

Shaders/Private/Common.ush, строка 392 · function

```
MaterialFloat4 TextureCubeSampleBias(TextureCube Tex,SamplerState Sampler,float3 UV,MaterialFloat MipBias)
```

AST · строки 392–399

```
394 Ветка препроцессора — #if USE_FORCE_TEXTURE_MIP
395   Возвращает Tex.SampleLevel(Sampler, UV, 0)
396   Ветка препроцессора — #else
397     Возвращает Tex.SampleBias(Sampler, UV, MipBias)
```

<a id="sym-918634"></a>

## TextureCubeSampleGrad

Shaders/Private/Common.ush, строка 400 · function

```
MaterialFloat4 TextureCubeSampleGrad(TextureCube Tex,SamplerState Sampler,float3 UV,MaterialFloat3 DDX,MaterialFloat3 DDY)
```

Возвращает результат Tex.SampleGrad с аргументами Sampler, UV, DDX, DDY. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 400–403

```
402 Возвращает Tex.SampleGrad(Sampler, UV, DDX, DDY)
```

<a id="sym-918635"></a>

## TextureExternalSample

Shaders/Private/Common.ush, строка 404 · function

```
MaterialFloat4 TextureExternalSample(TextureExternal Tex,SamplerState Sampler,float2 UV)
```

AST · строки 404–415

```
406 Ветка препроцессора — #if USE_FORCE_TEXTURE_MIP
407   Ветка препроцессора — #if SUPPORTS_TEXTURE_EXTERNAL
408     Возвращает Tex.SampleLevel(Sampler, UV, 0)
409     Ветка препроцессора — #else
410       Возвращает Tex.SampleLevel(Sampler, UV, ComputeRayConeLod(Tex) + GlobalTextureMipBias)
412   Ветка препроцессора — #else
413     Возвращает Tex.Sample(Sampler, UV)
```

<a id="sym-918636"></a>

## TextureExternalSampleGrad

Shaders/Private/Common.ush, строка 416 · function

```
MaterialFloat4 TextureExternalSampleGrad(TextureExternal Tex,SamplerState Sampler,float2 UV,MaterialFloat2 DDX,MaterialFloat2 DDY)
```

Возвращает результат Tex.SampleGrad с аргументами Sampler, UV, DDX, DDY. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 416–419

```
418 Возвращает Tex.SampleGrad(Sampler, UV, DDX, DDY)
```

<a id="sym-918637"></a>

## TextureExternalSampleLevel

Shaders/Private/Common.ush, строка 420 · function

```
MaterialFloat4 TextureExternalSampleLevel(TextureExternal Tex,SamplerState Sampler,float2 UV,MaterialFloat Mip)
```

Возвращает результат Tex.SampleLevel с аргументами Sampler, UV, Mip. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 420–423

```
422 Возвращает Tex.SampleLevel(Sampler, UV, Mip)
```

<a id="sym-918638"></a>

## Texture2DGatherRed

Shaders/Private/Common.ush, строка 424 · function

```
MaterialFloat4 Texture2DGatherRed(Texture2D Tex,SamplerState Sampler,float2 UV)
```

Возвращает результат Tex.GatherRed с аргументами Sampler, UV. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 424–427

```
426 Возвращает Tex.GatherRed(Sampler, UV)
```

<a id="sym-918639"></a>

## Texture2DGatherGreen

Shaders/Private/Common.ush, строка 428 · function

```
MaterialFloat4 Texture2DGatherGreen(Texture2D Tex,SamplerState Sampler,float2 UV)
```

Возвращает результат Tex.GatherGreen с аргументами Sampler, UV. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 428–431

```
430 Возвращает Tex.GatherGreen(Sampler, UV)
```

<a id="sym-918640"></a>

## Texture2DGatherBlue

Shaders/Private/Common.ush, строка 432 · function

```
MaterialFloat4 Texture2DGatherBlue(Texture2D Tex,SamplerState Sampler,float2 UV)
```

Возвращает результат Tex.GatherBlue с аргументами Sampler, UV. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 432–435

```
434 Возвращает Tex.GatherBlue(Sampler, UV)
```

<a id="sym-918641"></a>

## Texture2DGatherAlpha

Shaders/Private/Common.ush, строка 436 · function

```
MaterialFloat4 Texture2DGatherAlpha(Texture2D Tex,SamplerState Sampler,float2 UV)
```

Возвращает результат Tex.GatherAlpha с аргументами Sampler, UV. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 436–439

```
438 Возвращает Tex.GatherAlpha(Sampler, UV)
```

<a id="sym-918642"></a>

## TextureCubeGatherRed

Shaders/Private/Common.ush, строка 440 · function

```
MaterialFloat4 TextureCubeGatherRed(TextureCube Tex,SamplerState Sampler,float3 UV)
```

AST · строки 440–444

```
442 Объявляет — uint StatusIgnored;
443 Возвращает Tex.GatherRed(Sampler, UV, StatusIgnored)
```

<a id="sym-918643"></a>

## TextureCubeGatherGreen

Shaders/Private/Common.ush, строка 445 · function

```
MaterialFloat4 TextureCubeGatherGreen(TextureCube Tex,SamplerState Sampler,float3 UV)
```

AST · строки 445–449

```
447 Объявляет — uint StatusIgnored;
448 Возвращает Tex.GatherGreen(Sampler, UV, StatusIgnored)
```

<a id="sym-918644"></a>

## TextureCubeGatherBlue

Shaders/Private/Common.ush, строка 450 · function

```
MaterialFloat4 TextureCubeGatherBlue(TextureCube Tex,SamplerState Sampler,float3 UV)
```

AST · строки 450–454

```
452 Объявляет — uint StatusIgnored;
453 Возвращает Tex.GatherBlue(Sampler, UV, StatusIgnored)
```

<a id="sym-918645"></a>

## TextureCubeGatherAlpha

Shaders/Private/Common.ush, строка 455 · function

```
MaterialFloat4 TextureCubeGatherAlpha(TextureCube Tex,SamplerState Sampler,float3 UV)
```

AST · строки 455–459

```
457 Объявляет — uint StatusIgnored;
458 Возвращает Tex.GatherAlpha(Sampler, UV, StatusIgnored)
```

<a id="sym-918646"></a>

## Texture2DArrayGatherRed

Shaders/Private/Common.ush, строка 460 · function

```
MaterialFloat4 Texture2DArrayGatherRed(Texture2DArray Tex,SamplerState Sampler,float3 UV)
```

Возвращает результат Tex.GatherRed с аргументами Sampler, UV. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 460–463

```
462 Возвращает Tex.GatherRed(Sampler, UV)
```

<a id="sym-918647"></a>

## Texture2DArrayGatherGreen

Shaders/Private/Common.ush, строка 464 · function

```
MaterialFloat4 Texture2DArrayGatherGreen(Texture2DArray Tex,SamplerState Sampler,float3 UV)
```

Возвращает результат Tex.GatherGreen с аргументами Sampler, UV. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 464–467

```
466 Возвращает Tex.GatherGreen(Sampler, UV)
```

<a id="sym-918648"></a>

## Texture2DArrayGatherBlue

Shaders/Private/Common.ush, строка 468 · function

```
MaterialFloat4 Texture2DArrayGatherBlue(Texture2DArray Tex,SamplerState Sampler,float3 UV)
```

Возвращает результат Tex.GatherBlue с аргументами Sampler, UV. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 468–471

```
470 Возвращает Tex.GatherBlue(Sampler, UV)
```

<a id="sym-918649"></a>

## Texture2DArrayGatherAlpha

Shaders/Private/Common.ush, строка 472 · function

```
MaterialFloat4 Texture2DArrayGatherAlpha(Texture2DArray Tex,SamplerState Sampler,float3 UV)
```

Возвращает результат Tex.GatherAlpha с аргументами Sampler, UV. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 472–475

```
474 Возвращает Tex.GatherAlpha(Sampler, UV)
```

<a id="sym-918650"></a>

## Texture1DSample_Decal

Shaders/Private/Common.ush, строка 480 · function

```
MaterialFloat4 Texture1DSample_Decal(Texture1D Tex,SamplerState Sampler,float UV)
```

AST · строки 480–487

```
482 Ветка препроцессора — #if METAL_ES3_1_PROFILE || COMPILER_GLSL_ES3_1
483   Возвращает Texture1DSampleLevel(Tex, Sampler, UV, 0)
484   Ветка препроцессора — #else
485     Возвращает Texture1DSample(Tex, Sampler, UV)
```

<a id="sym-918651"></a>

## Texture2DSample_Decal

Shaders/Private/Common.ush, строка 488 · function

```
MaterialFloat4 Texture2DSample_Decal(Texture2D Tex,SamplerState Sampler,float2 UV)
```

AST · строки 488–495

```
490 Ветка препроцессора — #if METAL_ES3_1_PROFILE || COMPILER_GLSL_ES3_1
491   Возвращает Texture2DSampleLevel(Tex, Sampler, UV, 0)
492   Ветка препроцессора — #else
493     Возвращает Texture2DSample(Tex, Sampler, UV)
```

<a id="sym-918652"></a>

## Texture3DSample_Decal

Shaders/Private/Common.ush, строка 496 · function

```
MaterialFloat4 Texture3DSample_Decal(Texture3D Tex,SamplerState Sampler,float3 UV)
```

AST · строки 496–503

```
498 Ветка препроцессора — #if METAL_ES3_1_PROFILE || COMPILER_GLSL_ES3_1
499   Возвращает Texture3DSampleLevel(Tex, Sampler, UV, 0)
500   Ветка препроцессора — #else
501     Возвращает Texture3DSample(Tex, Sampler, UV)
```

<a id="sym-918653"></a>

## Texture2DArraySample_Decal

Shaders/Private/Common.ush, строка 504 · function

```
MaterialFloat4 Texture2DArraySample_Decal(Texture2DArray Tex,SamplerState Sampler,float3 UV)
```

AST · строки 504–511

```
506 Ветка препроцессора — #if METAL_ES3_1_PROFILE || COMPILER_GLSL_ES3_1
507   Возвращает Texture2DArraySampleLevel(Tex, Sampler, UV, 0)
508   Ветка препроцессора — #else
509     Возвращает Texture2DArraySample(Tex, Sampler, UV)
```

<a id="sym-918654"></a>

## TextureCubeSample_Decal

Shaders/Private/Common.ush, строка 512 · function

```
MaterialFloat4 TextureCubeSample_Decal(TextureCube Tex,SamplerState Sampler,float3 UV)
```

AST · строки 512–519

```
514 Ветка препроцессора — #if METAL_ES3_1_PROFILE || COMPILER_GLSL_ES3_1
515   Возвращает TextureCubeSampleLevel(Tex, Sampler, UV, 0)
516   Ветка препроцессора — #else
517     Возвращает TextureCubeSample(Tex, Sampler, UV)
```

<a id="sym-918655"></a>

## TextureExternalSample_Decal

Shaders/Private/Common.ush, строка 520 · function

```
MaterialFloat4 TextureExternalSample_Decal(TextureExternal Tex,SamplerState Sampler,float2 UV)
```

AST · строки 520–527

```
522 Ветка препроцессора — #if METAL_ES3_1_PROFILE || COMPILER_GLSL_ES3_1
523   Возвращает TextureExternalSampleLevel(Tex, Sampler, UV, 0)
524   Ветка препроцессора — #else
525     Возвращает TextureExternalSample(Tex, Sampler, UV)
```

<a id="sym-918656"></a>

## Texture2DArraySampleBias

Shaders/Private/Common.ush, строка 529 · function

```
MaterialFloat4 Texture2DArraySampleBias(Texture2DArray Tex,SamplerState Sampler,float3 UV,MaterialFloat MipBias)
```

AST · строки 529–536

```
531 Ветка препроцессора — #if USE_FORCE_TEXTURE_MIP
532   Возвращает Tex.SampleLevel(Sampler, UV, 0)
533   Ветка препроцессора — #else
534     Возвращает Tex.SampleBias(Sampler, UV, MipBias)
```

<a id="sym-918657"></a>

## Texture2DArraySampleGrad

Shaders/Private/Common.ush, строка 537 · function

```
MaterialFloat4 Texture2DArraySampleGrad(Texture2DArray Tex,SamplerState Sampler,float3 UV,MaterialFloat2 DDX,MaterialFloat2 DDY)
```

Возвращает результат Tex.SampleGrad с аргументами Sampler, UV, DDX, DDY. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 537–540

```
539 Возвращает Tex.SampleGrad(Sampler, UV, DDX, DDY)
```

<a id="sym-918658"></a>

## Tile1Dto2D

Shaders/Private/Common.ush, строка 543 · function

```
float2 Tile1Dto2D(float xsize,float idx)
```

AST · строки 543–550

```
545 Объявляет — float2 xyidx = 0;
546 Записывает в xyidx.y значение floor(idx / xsize)
547 Записывает в xyidx.x значение idx - xsize * xyidx.y
549 Возвращает xyidx
```

<a id="sym-918659"></a>

## PseudoVolumeTexture

Shaders/Private/Common.ush, строка 563 · function

```
float4 PseudoVolumeTexture(Texture2D Tex,SamplerState TexSampler,float3 InPos,float2 XYSize,float NumFrames,uint MipMode=0,float MipLevel=0,float2 InDDX=0,float2 InDDY=0)
```

AST · строки 563–598

```
566 Объявляет — float Z = InPos.z - 0.5f / NumFrames;
567 Объявляет — float ZFrame = floor(Z * NumFrames);
568 Объявляет — float ZPhase = frac(Z * NumFrames);
570 Объявляет — float2 UV = frac(InPos.xy) / XYSize;
572 Объявляет — float2 CurFrame = Tile1Dto2D(XYSize.x, ZFrame) / XYSize;
573 Объявляет — float2 NextFrame = Tile1Dto2D(XYSize.x, ZFrame + 1) / XYSize;
575 Объявляет — float2 UVCurFrame = UV + CurFrame;
576 Объявляет — float2 UVNextFrame = UV + NextFrame;
578 Объявляет — float4 SampleA = 0, SampleB = 0;
579 Выбор ветви — switch (MipMode)
581   Ветка 0
582     Записывает в SampleA значение Tex.SampleLevel(TexSampler, UVCurFrame, MipLevel)
583     Записывает в SampleB значение Tex.SampleLevel(TexSampler, UVNextFrame, MipLevel)
584     Выходит из ближайшего цикла или switch — break;
585   Ветка 1
586     Записывает в SampleA значение Texture2DSample(Tex, TexSampler, UVCurFrame)
587     Записывает в SampleB значение Texture2DSample(Tex, TexSampler, UVNextFrame)
588     Выходит из ближайшего цикла или switch — break;
589   Ветка 2
590     Записывает в SampleA значение Tex.SampleGrad(TexSampler, UVCurFrame, InDDX, InDDY)
591     Записывает в SampleB значение Tex.SampleGrad(TexSampler, UVNextFrame, InDDX, InDDY)
592     Выходит из ближайшего цикла или switch — break;
593   Ветка default
594     Выходит из ближайшего цикла или switch — break;
597 Возвращает lerp(SampleA, SampleB, ZPhase)
```

<a id="sym-918660"></a>

## PseudoVolumeTexture2ChannelPacked

Shaders/Private/Common.ush, строка 611 · function

```
float2 PseudoVolumeTexture2ChannelPacked(Texture2D Tex,SamplerState TexSampler,float3 InPos,float2 XYSize,float NumFrames,uint MipMode=0,float MipLevel=0,float2 InDDX=0,float2 InDDY=0)
```

AST · строки 611–641

```
614 Объявляет — float Z = InPos.z - 0.5f / NumFrames;
615 Объявляет — float ZFrame = floor(Z * NumFrames);
616 Объявляет — float ZPhase = frac(Z * NumFrames);
618 Объявляет — float2 UV = frac(InPos.xy) / XYSize;
620 Объявляет — float2 CurFrame = Tile1Dto2D(XYSize.x, ZFrame) / XYSize;
622 Объявляет — float2 UVCurFrame = UV + CurFrame;
624 Объявляет — float4 Sample = 0;
625 Выбор ветви — switch (MipMode)
627   Ветка 0
628     Записывает в Sample значение Tex.SampleLevel(TexSampler, UVCurFrame, MipLevel)
629     Выходит из ближайшего цикла или switch — break;
630   Ветка 1
631     Записывает в Sample значение Texture2DSample(Tex, TexSampler, UVCurFrame)
632     Выходит из ближайшего цикла или switch — break;
633   Ветка 2
634     Записывает в Sample значение Tex.SampleGrad(TexSampler, UVCurFrame, InDDX, InDDY)
635     Выходит из ближайшего цикла или switch — break;
636   Ветка default
637     Выходит из ближайшего цикла или switch — break;
640 Возвращает lerp(Sample.rb, Sample.ga, ZPhase)
```

<a id="sym-918661"></a>

## TextureCubeArraySample

Shaders/Private/Common.ush, строка 644 · function

```
MaterialFloat4 TextureCubeArraySample(TextureCubeArray Tex,SamplerState Sampler,float4 UV)
```

Возвращает результат Tex.Sample с аргументами Sampler, UV. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 644–647

```
646 Возвращает Tex.Sample(Sampler, UV)
```

<a id="sym-918662"></a>

## TextureCubeArraySampleLevel

Shaders/Private/Common.ush, строка 649 · function

```
MaterialFloat4 TextureCubeArraySampleLevel(TextureCubeArray Tex,SamplerState Sampler,float4 UV,MaterialFloat Mip)
```

Возвращает результат Tex.SampleLevel с аргументами Sampler, UV, Mip. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 649–652

```
651 Возвращает Tex.SampleLevel(Sampler, UV, Mip)
```

<a id="sym-918663"></a>

## TextureCubeArraySampleBias

Shaders/Private/Common.ush, строка 654 · function

```
MaterialFloat4 TextureCubeArraySampleBias(TextureCubeArray Tex,SamplerState Sampler,float4 UV,MaterialFloat MipBias)
```

AST · строки 654–661

```
656 Ветка препроцессора — #if USE_FORCE_TEXTURE_MIP
657   Возвращает Tex.SampleLevel(Sampler, UV, 0)
658   Ветка препроцессора — #else
659     Возвращает Tex.SampleBias(Sampler, UV, MipBias)
```

<a id="sym-918664"></a>

## TextureCubeArraySampleGrad

Shaders/Private/Common.ush, строка 663 · function

```
MaterialFloat4 TextureCubeArraySampleGrad(TextureCubeArray Tex,SamplerState Sampler,float4 UV,MaterialFloat3 DDX,MaterialFloat3 DDY)
```

Возвращает результат Tex.SampleGrad с аргументами Sampler, UV, DDX, DDY. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 663–666

```
665 Возвращает Tex.SampleGrad(Sampler, UV, DDX, DDY)
```

<a id="sym-918665"></a>

## TextureCubeArraySampleLevel

Shaders/Private/Common.ush, строка 669 · function

```
MaterialFloat4 TextureCubeArraySampleLevel(TextureCubeArray Tex,SamplerState Sampler,float3 UV,float ArrayIndex,MaterialFloat Mip)
```

AST · строки 669–672

```
671 Возвращает TextureCubeArraySampleLevel(Tex, Sampler, float4(UV, ArrayIndex), Mip)
```

<a id="sym-918666"></a>

## TextureCubeArrayGatherRed

Shaders/Private/Common.ush, строка 674 · function

```
MaterialFloat4 TextureCubeArrayGatherRed(TextureCubeArray Tex,SamplerState Sampler,float4 UV)
```

AST · строки 674–678

```
676 Объявляет — uint StatusIgnored;
677 Возвращает Tex.GatherRed(Sampler, UV, StatusIgnored)
```

<a id="sym-918667"></a>

## TextureCubeArrayGatherGreen

Shaders/Private/Common.ush, строка 679 · function

```
MaterialFloat4 TextureCubeArrayGatherGreen(TextureCubeArray Tex,SamplerState Sampler,float4 UV)
```

AST · строки 679–683

```
681 Объявляет — uint StatusIgnored;
682 Возвращает Tex.GatherGreen(Sampler, UV, StatusIgnored)
```

<a id="sym-918668"></a>

## TextureCubeArrayGatherBlue

Shaders/Private/Common.ush, строка 684 · function

```
MaterialFloat4 TextureCubeArrayGatherBlue(TextureCubeArray Tex,SamplerState Sampler,float4 UV)
```

AST · строки 684–688

```
686 Объявляет — uint StatusIgnored;
687 Возвращает Tex.GatherBlue(Sampler, UV, StatusIgnored)
```

<a id="sym-918669"></a>

## TextureCubeArrayGatherAlpha

Shaders/Private/Common.ush, строка 689 · function

```
MaterialFloat4 TextureCubeArrayGatherAlpha(TextureCubeArray Tex,SamplerState Sampler,float4 UV)
```

AST · строки 689–693

```
691 Объявляет — uint StatusIgnored;
692 Возвращает Tex.GatherAlpha(Sampler, UV, StatusIgnored)
```

<a id="sym-918670"></a>

## LuminanceFactors

Shaders/Private/Common.ush, строка 730 · function

```
float3 LuminanceFactors()
```

AST · строки 730–741

```
732 Ветка препроцессора — #if UE_LEGACY_LUMINANCE_FACTORS
733   Возвращает float3(0.3, 0.59, 0.11)
734   Ветка препроцессора — #else
735     Ветка препроцессора — #if WORKING_COLOR_SPACE_IS_SRGB || MATERIAL_DOMAIN_UI
736       Возвращает float3(0.2126390059, 0.7151686788, 0.0721923154)
737       Ветка препроцессора — #else
738         Возвращает float3(WORKING_COLOR_SPACE_RGB_TO_XYZ_MAT._m10_m11_m12)
```

<a id="sym-918671"></a>

## Luminance

Shaders/Private/Common.ush, строка 743 · function

```
MaterialFloat Luminance(MaterialFloat3 LinearColor)
```

AST · строки 743–746

```
745 Возвращает dot( LinearColor, MaterialFloat3(LuminanceFactors()))
```

<a id="sym-918672"></a>

## length2

Shaders/Private/Common.ush, строка 748 · function

```
float length2(float2 v)
```

Возвращает результат dot с аргументами v, v. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 748–751

```
750 Возвращает dot(v, v)
```

<a id="sym-918673"></a>

## length2

Shaders/Private/Common.ush, строка 752 · function

```
float length2(float3 v)
```

Возвращает результат dot с аргументами v, v. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 752–755

```
754 Возвращает dot(v, v)
```

<a id="sym-918674"></a>

## length2

Shaders/Private/Common.ush, строка 756 · function

```
float length2(float4 v)
```

Возвращает результат dot с аргументами v, v. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 756–759

```
758 Возвращает dot(v, v)
```

<a id="sym-918675"></a>

## Mod

Shaders/Private/Common.ush, строка 761 · function

```
uint Mod(uint a,uint b)
```

AST · строки 761–768

```
763 Ветка препроцессора — #if FEATURE_LEVEL >= FEATURE_LEVEL_ES3_1
764   Возвращает a % b
765   Ветка препроцессора — #else
766     Возвращает a - (b * (uint)((float)a / (float)b))
```

<a id="sym-918676"></a>

## Mod

Shaders/Private/Common.ush, строка 770 · function

```
uint2 Mod(uint2 a,uint2 b)
```

AST · строки 770–777

```
772 Ветка препроцессора — #if FEATURE_LEVEL >= FEATURE_LEVEL_ES3_1
773   Возвращает a % b
774   Ветка препроцессора — #else
775     Возвращает a - (b * (uint2)((float2)a / (float2)b))
```

<a id="sym-918677"></a>

## Mod

Shaders/Private/Common.ush, строка 779 · function

```
uint3 Mod(uint3 a,uint3 b)
```

AST · строки 779–786

```
781 Ветка препроцессора — #if FEATURE_LEVEL >= FEATURE_LEVEL_ES3_1
782   Возвращает a % b
783   Ветка препроцессора — #else
784     Возвращает a - (b * (uint3)((float3)a / (float3)b))
```

<a id="sym-918678"></a>

## ClampedPow

Shaders/Private/Common.ush, строка 791 · function

```
MaterialFloat ClampedPow(MaterialFloat X,MaterialFloat Y)
```

AST · строки 791–794

```
793 Возвращает pow(max(abs(X),POW_CLAMP),Y)
```

<a id="sym-918679"></a>

## ClampedPow

Shaders/Private/Common.ush, строка 795 · function

```
MaterialFloat2 ClampedPow(MaterialFloat2 X,MaterialFloat2 Y)
```

AST · строки 795–798

```
797 Возвращает pow(max(abs(X),MaterialFloat2(POW_CLAMP,POW_CLAMP)),Y)
```

<a id="sym-918680"></a>

## ClampedPow

Shaders/Private/Common.ush, строка 799 · function

```
MaterialFloat3 ClampedPow(MaterialFloat3 X,MaterialFloat3 Y)
```

AST · строки 799–802

```
801 Возвращает pow(max(abs(X),MaterialFloat3(POW_CLAMP,POW_CLAMP,POW_CLAMP)),Y)
```

<a id="sym-918681"></a>

## ClampedPow

Shaders/Private/Common.ush, строка 803 · function

```
MaterialFloat4 ClampedPow(MaterialFloat4 X,MaterialFloat4 Y)
```

AST · строки 803–806

```
805 Возвращает pow(max(abs(X),MaterialFloat4(POW_CLAMP,POW_CLAMP,POW_CLAMP,POW_CLAMP)),Y)
```

<a id="sym-918682"></a>

## PositiveClampedPow

Shaders/Private/Common.ush, строка 811 · function

```
MaterialFloat PositiveClampedPow(MaterialFloat Base,MaterialFloat Exponent)
```

AST · строки 811–814

```
813 Возвращает (Base <= 2.980233e-8) ? 0.0f : pow(Base, Exponent)
```

<a id="sym-918683"></a>

## PositiveClampedPow

Shaders/Private/Common.ush, строка 815 · function

```
MaterialFloat2 PositiveClampedPow(MaterialFloat2 Base,MaterialFloat2 Exponent)
```

AST · строки 815–818

```
817 Возвращает MaterialFloat2(PositiveClampedPow(Base.x, Exponent.x), PositiveClampedPow(Base.y, Exponent.y))
```

<a id="sym-918684"></a>

## PositiveClampedPow

Shaders/Private/Common.ush, строка 819 · function

```
MaterialFloat3 PositiveClampedPow(MaterialFloat3 Base,MaterialFloat3 Exponent)
```

AST · строки 819–822

```
821 Возвращает MaterialFloat3(PositiveClampedPow(Base.xy, Exponent.xy), PositiveClampedPow(Base.z, Exponent.z))
```

<a id="sym-918685"></a>

## PositiveClampedPow

Shaders/Private/Common.ush, строка 823 · function

```
MaterialFloat4 PositiveClampedPow(MaterialFloat4 Base,MaterialFloat4 Exponent)
```

AST · строки 823–826

```
825 Возвращает MaterialFloat4(PositiveClampedPow(Base.xy, Exponent.xy), PositiveClampedPow(Base.zw, Exponent.zw))
```

<a id="sym-918686"></a>

## DDX

Shaders/Private/Common.ush, строка 828 · function

```
float DDX(float Input)
```

AST · строки 828–835

```
830 Ветка препроцессора — #if USE_FORCE_TEXTURE_MIP
831   Возвращает 0
832   Ветка препроцессора — #else
833     Возвращает ddx(Input)
```

<a id="sym-918687"></a>

## DDX

Shaders/Private/Common.ush, строка 837 · function

```
float2 DDX(float2 Input)
```

AST · строки 837–844

```
839 Ветка препроцессора — #if USE_FORCE_TEXTURE_MIP
840   Возвращает 0
841   Ветка препроцессора — #else
842     Возвращает ddx(Input)
```

<a id="sym-918688"></a>

## DDX

Shaders/Private/Common.ush, строка 846 · function

```
float3 DDX(float3 Input)
```

AST · строки 846–853

```
848 Ветка препроцессора — #if USE_FORCE_TEXTURE_MIP
849   Возвращает 0
850   Ветка препроцессора — #else
851     Возвращает ddx(Input)
```

<a id="sym-918689"></a>

## DDX

Shaders/Private/Common.ush, строка 855 · function

```
float4 DDX(float4 Input)
```

AST · строки 855–862

```
857 Ветка препроцессора — #if USE_FORCE_TEXTURE_MIP
858   Возвращает 0
859   Ветка препроцессора — #else
860     Возвращает ddx(Input)
```

<a id="sym-918690"></a>

## DDY

Shaders/Private/Common.ush, строка 864 · function

```
float DDY(float Input)
```

AST · строки 864–871

```
866 Ветка препроцессора — #if USE_FORCE_TEXTURE_MIP
867   Возвращает 0
868   Ветка препроцессора — #else
869     Возвращает ddy(Input)
```

<a id="sym-918691"></a>

## DDY

Shaders/Private/Common.ush, строка 873 · function

```
float2 DDY(float2 Input)
```

AST · строки 873–880

```
875 Ветка препроцессора — #if USE_FORCE_TEXTURE_MIP
876   Возвращает 0
877   Ветка препроцессора — #else
878     Возвращает ddy(Input)
```

<a id="sym-918692"></a>

## DDY

Shaders/Private/Common.ush, строка 882 · function

```
float3 DDY(float3 Input)
```

AST · строки 882–889

```
884 Ветка препроцессора — #if USE_FORCE_TEXTURE_MIP
885   Возвращает 0
886   Ветка препроцессора — #else
887     Возвращает ddy(Input)
```

<a id="sym-918693"></a>

## DDY

Shaders/Private/Common.ush, строка 891 · function

```
float4 DDY(float4 Input)
```

AST · строки 891–898

```
893 Ветка препроцессора — #if USE_FORCE_TEXTURE_MIP
894   Возвращает 0
895   Ветка препроцессора — #else
896     Возвращает ddy(Input)
```

<a id="sym-918694"></a>

## PhongShadingPow

Shaders/Private/Common.ush, строка 907 · function

```
MaterialFloat PhongShadingPow(MaterialFloat X,MaterialFloat Y)
```

Возвращает результат ClampedPow с аргументами X, Y. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 907–926

```
925 Возвращает ClampedPow(X, Y)
```

<a id="sym-918695"></a>

## ConvertTangentUnormToSnorm8

Shaders/Private/Common.ush, строка 954 · function

```
float ConvertTangentUnormToSnorm8(float Input)
```

AST · строки 954–960

```
956 Объявляет — int IntVal = int(round(Input * 255.0f));
958 Записывает в IntVal значение select(IntVal > 127, IntVal | 0xFFFFFF80, IntVal)
959 Возвращает clamp(IntVal / 127.0f, -1, 1)
```

<a id="sym-918696"></a>

## ConvertTangentUnormToSnorm8

Shaders/Private/Common.ush, строка 961 · function

```
float2 ConvertTangentUnormToSnorm8(float2 Input)
```

AST · строки 961–967

```
963 Объявляет — int2 IntVal = int2(round(Input * 255.0f));
965 Записывает в IntVal значение select(IntVal > 127, IntVal | 0xFFFFFF80, IntVal)
966 Возвращает clamp(IntVal / 127.0f, -1, 1)
```

<a id="sym-918697"></a>

## ConvertTangentUnormToSnorm8

Shaders/Private/Common.ush, строка 968 · function

```
float3 ConvertTangentUnormToSnorm8(float3 Input)
```

AST · строки 968–973

```
970 Объявляет — int3 IntVal = int3(round(Input * 255.0f));
971 Записывает в IntVal значение select(IntVal > 127, IntVal | 0xFFFFFF80, IntVal)
972 Возвращает clamp(IntVal / 127.0f, -1, 1)
```

<a id="sym-918698"></a>

## ConvertTangentUnormToSnorm8

Shaders/Private/Common.ush, строка 974 · function

```
float4 ConvertTangentUnormToSnorm8(float4 Input)
```

AST · строки 974–980

```
976 Объявляет — int4 IntVal = int4(round(Input * 255.0f));
978 Записывает в IntVal значение select(IntVal > 127, IntVal | 0xFFFFFF80, IntVal)
979 Возвращает clamp(IntVal / 127.0f, -1, 1)
```

<a id="sym-918699"></a>

## ConvertTangentUnormToSnorm16

Shaders/Private/Common.ush, строка 981 · function

```
float ConvertTangentUnormToSnorm16(float Input)
```

AST · строки 981–987

```
983 Объявляет — int IntVal = int(round(Input * 65535.0f));
985 Записывает в IntVal значение select(IntVal > 32767, IntVal | 0xFFFF8000, IntVal)
986 Возвращает clamp(IntVal / 32767.0f, -1, 1)
```

<a id="sym-918700"></a>

## ConvertTangentUnormToSnorm16

Shaders/Private/Common.ush, строка 988 · function

```
float2 ConvertTangentUnormToSnorm16(float2 Input)
```

AST · строки 988–994

```
990 Объявляет — int2 IntVal = int2(round(Input * 65535.0f));
992 Записывает в IntVal значение select(IntVal > 32767, IntVal | 0xFFFF8000, IntVal)
993 Возвращает clamp(IntVal / 32767.0f, -1, 1)
```

<a id="sym-918701"></a>

## ConvertTangentUnormToSnorm16

Shaders/Private/Common.ush, строка 995 · function

```
float3 ConvertTangentUnormToSnorm16(float3 Input)
```

AST · строки 995–1000

```
997 Объявляет — int3 IntVal = int3(round(Input * 65535.0f));
998 Записывает в IntVal значение select(IntVal > 32767, IntVal | 0xFFFF8000, IntVal)
999 Возвращает clamp(IntVal / 32767.0f, -1, 1)
```

<a id="sym-918702"></a>

## ConvertTangentUnormToSnorm16

Shaders/Private/Common.ush, строка 1001 · function

```
float4 ConvertTangentUnormToSnorm16(float4 Input)
```

AST · строки 1001–1007

```
1003 Объявляет — int4 IntVal = int4(round(Input * 65535.0f));
1005 Записывает в IntVal значение select(IntVal > 32767, IntVal | 0xFFFF8000, IntVal)
1006 Возвращает clamp(IntVal / 32767.0f, -1, 1)
```

<a id="sym-918703"></a>

## ConvertTangentSnormToUnorm8

Shaders/Private/Common.ush, строка 1008 · function

```
float ConvertTangentSnormToUnorm8(float Input)
```

AST · строки 1008–1012

```
1010 Объявляет — float Res = select(Input >= 0.0f, Input * 127, ((Input + 1.0) * 127) + 128);
1011 Возвращает clamp(Res / 255, 0.0f, 0.99f)
```

<a id="sym-918704"></a>

## ConvertTangentSnormToUnorm8

Shaders/Private/Common.ush, строка 1013 · function

```
float2 ConvertTangentSnormToUnorm8(float2 Input)
```

AST · строки 1013–1017

```
1015 Объявляет — float2 Res = select(Input >= 0.0f, Input * 127, ((Input + 1.0) * 127) + 128);
1016 Возвращает clamp(Res / 255, 0.0f, 0.99f)
```

<a id="sym-918705"></a>

## ConvertTangentSnormToUnorm8

Shaders/Private/Common.ush, строка 1018 · function

```
float3 ConvertTangentSnormToUnorm8(float3 Input)
```

AST · строки 1018–1022

```
1020 Объявляет — float3 Res = select(Input >= 0.0f, Input * 127, ((Input + 1.0) * 127) + 128);
1021 Возвращает clamp(Res / 255, 0.0f, 0.99f)
```

<a id="sym-918706"></a>

## ConvertTangentSnormToUnorm8

Shaders/Private/Common.ush, строка 1023 · function

```
float4 ConvertTangentSnormToUnorm8(float4 Input)
```

AST · строки 1023–1027

```
1025 Объявляет — float4 Res = select(Input >= 0.0f, Input * 127, ((Input + 1.0) * 127) + 128);
1026 Возвращает clamp(Res / 255, 0.0f, 0.99f)
```

<a id="sym-918707"></a>

## ConvertTangentSnormToUnorm16

Shaders/Private/Common.ush, строка 1028 · function

```
float ConvertTangentSnormToUnorm16(float Input)
```

AST · строки 1028–1032

```
1030 Объявляет — float Res = select(Input >= 0.0f, Input * 32767, ((Input + 1.0) * 32767) + 32768);
1031 Возвращает clamp(Res / 65535, 0.0f, 0.99f)
```

<a id="sym-918708"></a>

## ConvertTangentSnormToUnorm16

Shaders/Private/Common.ush, строка 1033 · function

```
float2 ConvertTangentSnormToUnorm16(float2 Input)
```

AST · строки 1033–1037

```
1035 Объявляет — float2 Res = select(Input >= 0.0f, Input * 32767, ((Input + 1.0) * 32767) + 32768);
1036 Возвращает clamp(Res / 65535, 0.0f, 0.99f)
```

<a id="sym-918709"></a>

## ConvertTangentSnormToUnorm16

Shaders/Private/Common.ush, строка 1038 · function

```
float3 ConvertTangentSnormToUnorm16(float3 Input)
```

AST · строки 1038–1042

```
1040 Объявляет — float3 Res = select(Input >= 0.0f, Input * 32767, ((Input + 1.0) * 32767) + 32768);
1041 Возвращает clamp(Res / 65535, 0.0f, 0.99f)
```

<a id="sym-918710"></a>

## ConvertTangentSnormToUnorm16

Shaders/Private/Common.ush, строка 1043 · function

```
float4 ConvertTangentSnormToUnorm16(float4 Input)
```

AST · строки 1043–1047

```
1045 Объявляет — float4 Res = select(Input >= 0.0f, Input * 32767, ((Input + 1.0) * 32767) + 32768);
1046 Возвращает clamp(Res / 65535, 0.0f, 0.99f)
```

<a id="sym-918711"></a>

## Square

Shaders/Private/Common.ush, строка 1054 · function

```
float Square(float x)
```

AST · строки 1054–1057

```
1056 Возвращает x*x
```

<a id="sym-918712"></a>

## Square

Shaders/Private/Common.ush, строка 1059 · function

```
float2 Square(float2 x)
```

AST · строки 1059–1062

```
1061 Возвращает x*x
```

<a id="sym-918713"></a>

## Square

Shaders/Private/Common.ush, строка 1064 · function

```
float3 Square(float3 x)
```

AST · строки 1064–1067

```
1066 Возвращает x*x
```

<a id="sym-918714"></a>

## Square

Shaders/Private/Common.ush, строка 1069 · function

```
float4 Square(float4 x)
```

AST · строки 1069–1072

```
1071 Возвращает x*x
```

<a id="sym-918715"></a>

## Pow2

Shaders/Private/Common.ush, строка 1074 · function

```
float Pow2(float x)
```

AST · строки 1074–1077

```
1076 Возвращает x*x
```

<a id="sym-918716"></a>

## Pow2

Shaders/Private/Common.ush, строка 1079 · function

```
float2 Pow2(float2 x)
```

AST · строки 1079–1082

```
1081 Возвращает x*x
```

<a id="sym-918717"></a>

## Pow2

Shaders/Private/Common.ush, строка 1084 · function

```
float3 Pow2(float3 x)
```

AST · строки 1084–1087

```
1086 Возвращает x*x
```

<a id="sym-918718"></a>

## Pow2

Shaders/Private/Common.ush, строка 1089 · function

```
float4 Pow2(float4 x)
```

AST · строки 1089–1092

```
1091 Возвращает x*x
```

<a id="sym-918719"></a>

## Pow3

Shaders/Private/Common.ush, строка 1094 · function

```
float Pow3(float x)
```

AST · строки 1094–1097

```
1096 Возвращает x*x*x
```

<a id="sym-918720"></a>

## Pow3

Shaders/Private/Common.ush, строка 1099 · function

```
float2 Pow3(float2 x)
```

AST · строки 1099–1102

```
1101 Возвращает x*x*x
```

<a id="sym-918721"></a>

## Pow3

Shaders/Private/Common.ush, строка 1104 · function

```
float3 Pow3(float3 x)
```

AST · строки 1104–1107

```
1106 Возвращает x*x*x
```

<a id="sym-918722"></a>

## Pow3

Shaders/Private/Common.ush, строка 1109 · function

```
float4 Pow3(float4 x)
```

AST · строки 1109–1112

```
1111 Возвращает x*x*x
```

<a id="sym-918723"></a>

## Pow4

Shaders/Private/Common.ush, строка 1114 · function

```
float Pow4(float x)
```

AST · строки 1114–1118

```
1116 Объявляет — float xx = x*x;
1117 Возвращает xx * xx
```

<a id="sym-918724"></a>

## Pow4

Shaders/Private/Common.ush, строка 1120 · function

```
float2 Pow4(float2 x)
```

AST · строки 1120–1124

```
1122 Объявляет — float2 xx = x*x;
1123 Возвращает xx * xx
```

<a id="sym-918725"></a>

## Pow4

Shaders/Private/Common.ush, строка 1126 · function

```
float3 Pow4(float3 x)
```

AST · строки 1126–1130

```
1128 Объявляет — float3 xx = x*x;
1129 Возвращает xx * xx
```

<a id="sym-918726"></a>

## Pow4

Shaders/Private/Common.ush, строка 1132 · function

```
float4 Pow4(float4 x)
```

AST · строки 1132–1136

```
1134 Объявляет — float4 xx = x*x;
1135 Возвращает xx * xx
```

<a id="sym-918727"></a>

## Pow5

Shaders/Private/Common.ush, строка 1138 · function

```
float Pow5(float x)
```

AST · строки 1138–1142

```
1140 Объявляет — float xx = x*x;
1141 Возвращает xx * xx * x
```

<a id="sym-918728"></a>

## Pow5

Shaders/Private/Common.ush, строка 1144 · function

```
float2 Pow5(float2 x)
```

AST · строки 1144–1148

```
1146 Объявляет — float2 xx = x*x;
1147 Возвращает xx * xx * x
```

<a id="sym-918729"></a>

## Pow5

Shaders/Private/Common.ush, строка 1150 · function

```
float3 Pow5(float3 x)
```

AST · строки 1150–1154

```
1152 Объявляет — float3 xx = x*x;
1153 Возвращает xx * xx * x
```

<a id="sym-918730"></a>

## Pow5

Shaders/Private/Common.ush, строка 1156 · function

```
float4 Pow5(float4 x)
```

AST · строки 1156–1160

```
1158 Объявляет — float4 xx = x*x;
1159 Возвращает xx * xx * x
```

<a id="sym-918731"></a>

## Pow6

Shaders/Private/Common.ush, строка 1162 · function

```
float Pow6(float x)
```

AST · строки 1162–1166

```
1164 Объявляет — float xx = x*x;
1165 Возвращает xx * xx * xx
```

<a id="sym-918732"></a>

## Pow6

Shaders/Private/Common.ush, строка 1168 · function

```
float2 Pow6(float2 x)
```

AST · строки 1168–1172

```
1170 Объявляет — float2 xx = x*x;
1171 Возвращает xx * xx * xx
```

<a id="sym-918733"></a>

## Pow6

Shaders/Private/Common.ush, строка 1174 · function

```
float3 Pow6(float3 x)
```

AST · строки 1174–1178

```
1176 Объявляет — float3 xx = x*x;
1177 Возвращает xx * xx * xx
```

<a id="sym-918734"></a>

## Pow6

Shaders/Private/Common.ush, строка 1180 · function

```
float4 Pow6(float4 x)
```

AST · строки 1180–1184

```
1182 Объявляет — float4 xx = x*x;
1183 Возвращает xx * xx * xx
```

<a id="sym-918735"></a>

## AtanFast

Shaders/Private/Common.ush, строка 1187 · function

```
MaterialFloat AtanFast(MaterialFloat x)
```

AST · строки 1187–1192

```
1190 Объявляет — MaterialFloat3 A = x < 1 ? MaterialFloat3( x, 0, 1 ) : MaterialFloat3( 1/x, 0.5 * PI, -1 );
1191 Возвращает A.y + A.z * ( ( ( -0.130234 * A.x - 0.0954105 ) * A.x + 1.00712 ) * A.x - 0.00001203333 )
```

<a id="sym-918736"></a>

## EncodeLightAttenuation

Shaders/Private/Common.ush, строка 1195 · function

```
MaterialFloat EncodeLightAttenuation(MaterialFloat InColor)
```

Возвращает результат sqrt с аргументами InColor. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1195–1200

```
1199 Возвращает sqrt(InColor)
```

<a id="sym-918737"></a>

## EncodeLightAttenuation

Shaders/Private/Common.ush, строка 1203 · function

```
MaterialFloat4 EncodeLightAttenuation(MaterialFloat4 InColor)
```

Возвращает результат sqrt с аргументами InColor. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1203–1206

```
1205 Возвращает sqrt(InColor)
```

<a id="sym-918738"></a>

## DecodeLightAttenuation

Shaders/Private/Common.ush, строка 1209 · function

```
MaterialFloat DecodeLightAttenuation(MaterialFloat InColor)
```

Возвращает результат Square с аргументами InColor. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1209–1212

```
1211 Возвращает Square(InColor)
```

<a id="sym-918739"></a>

## DecodeLightAttenuation

Shaders/Private/Common.ush, строка 1215 · function

```
MaterialFloat4 DecodeLightAttenuation(MaterialFloat4 InColor)
```

Возвращает результат Square с аргументами InColor. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1215–1218

```
1217 Возвращает Square(InColor)
```

<a id="sym-918740"></a>

## RGBTEncode

Shaders/Private/Common.ush, строка 1221 · function

```
MaterialFloat4 RGBTEncode(MaterialFloat3 Color)
```

AST · строки 1221–1229

```
1223 Объявляет — MaterialFloat4 RGBT;
1224 Объявляет — MaterialFloat Max = max(max(Color.r, Color.g), max(Color.b, 1e-6));
1225 Объявляет — MaterialFloat RcpMax = rcp(Max);
1226 Записывает в RGBT.rgb значение Color.rgb * RcpMax
1227 Записывает в RGBT.a значение Max * rcp(1.0 + Max)
1228 Возвращает RGBT
```

<a id="sym-918741"></a>

## RGBTDecode

Shaders/Private/Common.ush, строка 1231 · function

```
MaterialFloat3 RGBTDecode(MaterialFloat4 RGBT)
```

AST · строки 1231–1235

```
1233 Записывает в RGBT.a значение RGBT.a * rcp(1.0 - RGBT.a)
1234 Возвращает RGBT.rgb * RGBT.a
```

<a id="sym-918742"></a>

## RGBMEncode

Shaders/Private/Common.ush, строка 1239 · function

```
MaterialFloat4 RGBMEncode(MaterialFloat3 Color)
```

AST · строки 1239–1248

```
1241 Обновляет Color операцией *= с 1.0 / 64.0
1243 Объявляет — float4 rgbm;
1244 Записывает в rgbm.a значение saturate( max( max( Color.r, Color.g ), max( Color.b, 1e-6 ) ) )
1245 Записывает в rgbm.a значение ceil( rgbm.a * 255.0 ) / 255.0
1246 Записывает в rgbm.rgb значение Color / rgbm.a
1247 Возвращает rgbm
```

<a id="sym-918743"></a>

## RGBMEncodeFast

Shaders/Private/Common.ush, строка 1250 · function

```
MaterialFloat4 RGBMEncodeFast(MaterialFloat3 Color)
```

AST · строки 1250–1259

```
1253 Объявляет — MaterialFloat4 rgbm;
1254 Записывает в rgbm.a значение dot( Color, 255.0 / 64.0 )
1255 Записывает в rgbm.a значение ceil( rgbm.a )
1256 Записывает в rgbm.rgb значение Color / rgbm.a
1257 Обновляет rgbm операцией *= с MaterialFloat4( 255.0 / 64.0, 255.0 / 64.0, 255.0 / 64.0, 1.0 / 255.0 )
1258 Возвращает rgbm
```

<a id="sym-918744"></a>

## RGBMDecode

Shaders/Private/Common.ush, строка 1261 · function

```
MaterialFloat3 RGBMDecode(MaterialFloat4 rgbm,MaterialFloat MaxValue)
```

AST · строки 1261–1264

```
1263 Возвращает rgbm.rgb * (rgbm.a * MaxValue)
```

<a id="sym-918745"></a>

## RGBMDecode

Shaders/Private/Common.ush, строка 1266 · function

```
MaterialFloat3 RGBMDecode(MaterialFloat4 rgbm)
```

AST · строки 1266–1269

```
1268 Возвращает rgbm.rgb * (rgbm.a * 64.0f)
```

<a id="sym-918746"></a>

## RGBTEncode8BPC

Shaders/Private/Common.ush, строка 1271 · function

```
MaterialFloat4 RGBTEncode8BPC(MaterialFloat3 Color,MaterialFloat Range)
```

AST · строки 1271–1286

```
1273 Объявляет — MaterialFloat Max = max(max(Color.r, Color.g), max(Color.b, 1e-6));
1274 Записывает в Max значение min(Max, Range)
1276 Объявляет — MaterialFloat4 RGBT;
1277 Записывает в RGBT.a значение (Range + 1) / Range * Max / (1 + Max)
1280 Записывает в RGBT.a значение ceil(RGBT.a*255.0) / 255.0
1281 Записывает в Max значение RGBT.a / (1 + 1 / Range - RGBT.a)
1283 Объявляет — MaterialFloat RcpMax = rcp(Max);
1284 Записывает в RGBT.rgb значение Color.rgb * RcpMax
1285 Возвращает RGBT
```

<a id="sym-918747"></a>

## RGBTDecode8BPC

Shaders/Private/Common.ush, строка 1288 · function

```
MaterialFloat3 RGBTDecode8BPC(MaterialFloat4 RGBT,MaterialFloat Range)
```

AST · строки 1288–1292

```
1290 Записывает в RGBT.a значение RGBT.a / (1 + 1 / Range - RGBT.a)
1291 Возвращает RGBT.rgb * RGBT.a
```

<a id="sym-918748"></a>

## DecodeRTWriteMask

Shaders/Private/Common.ush, строка 1298 · function

```
uint DecodeRTWriteMask(uint2 PixelPos,Texture2D<uint> RTWriteMaskTexture,uint NumEncodedTextures)
```

AST · строки 1298–1307

```
1300 Объявляет — uint2 TileIndex = PixelPos >> 3;
1301 Объявляет — uint2 TileOffset = (PixelPos >> 2) & 1;
1303 Объявляет — uint Shift = (TileOffset.y * 2 + TileOffset.x) * NumEncodedTextures;
1304 Объявляет — uint Mask = ~((~0u) << NumEncodedTextures);
1306 Возвращает (RTWriteMaskTexture.Load(uint3(TileIndex, 0)) >> Shift) & Mask
```

<a id="sym-918749"></a>

## CalcScreenUVFromOffsetFraction

Shaders/Private/Common.ush, строка 1311 · function

```
float2 CalcScreenUVFromOffsetFraction(float4 ScreenPosition,float2 OffsetFraction)
```

AST · строки 1311–1319

```
1313 Объявляет — float2 NDC = ScreenPosition.xy / ScreenPosition.w;
1317 Объявляет — float2 OffsetNDC = clamp(NDC + OffsetFraction * float2(2, -2), -.999f, .999f);
1318 Возвращает float2(OffsetNDC * ResolvedView.ScreenPositionScaleBias.xy + ResolvedView.ScreenPositionScaleBias.wz)
```

<a id="sym-918750"></a>

## GetPerPixelLightAttenuation

Shaders/Private/Common.ush, строка 1321 · function

```
float4 GetPerPixelLightAttenuation(float2 UV)
```

AST · строки 1321–1324

```
1323 Возвращает DecodeLightAttenuation(Texture2DSampleLevel(LightAttenuationTexture, LightAttenuationTextureSampler, UV, 0))
```

<a id="sym-918751"></a>

## IsOrthoProjection

Shaders/Private/Common.ush, строка 1327 · function

```
bool IsOrthoProjection(float4x4 ViewToClip)
```

Результат определяет оператор >= для левого операнда ViewToClip._44 и правого операнда 1.0f.

AST · строки 1327–1330

```
1329 Возвращает ViewToClip._44 >= 1.0f
```

<a id="sym-918752"></a>

## IsOrthoProjection

Shaders/Private/Common.ush, строка 1333 · function

```
bool IsOrthoProjection(ViewState InView)
```

Возвращает результат IsOrthoProjection с аргументами InView.ViewToClip. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1333–1336

```
1335 Возвращает IsOrthoProjection(InView.ViewToClip)
```

<a id="sym-918753"></a>

## IsOrthoProjection

Shaders/Private/Common.ush, строка 1339 · function

```
bool IsOrthoProjection()
```

Возвращает результат IsOrthoProjection с аргументами View.ViewToClip. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1339–1342

```
1341 Возвращает IsOrthoProjection(View.ViewToClip)
```

<a id="sym-918754"></a>

## IsOrthoProjectionFloat

Shaders/Private/Common.ush, строка 1345 · function

```
float IsOrthoProjectionFloat()
```

AST · строки 1345–1348

```
1347 Возвращает select(IsOrthoProjection(), 1.0f, 0.0f)
```

<a id="sym-918755"></a>

## ConvertToDeviceZ

Shaders/Private/Common.ush, строка 1354 · function

```
float ConvertToDeviceZ(float SceneDepth)
```

AST с фрагментами · строки 1354–1367

```
1356 Вложенное определение — FLATTEN
1362 Операция — else { // Perspective return 1.0f / ((SceneDepth + View.InvDeviceZToWorldZTransform[3]) * View.InvDeviceZToWorldZTransform[2]); }
```

<a id="sym-918756"></a>

## ConvertFromDeviceZ

Shaders/Private/Common.ush, строка 1373 · function

```
float ConvertFromDeviceZ(float DeviceZ)
```

AST · строки 1373–1377

```
1376 Возвращает DeviceZ * View.InvDeviceZToWorldZTransform[0] + View.InvDeviceZToWorldZTransform[1] + 1.0f / (DeviceZ * View.InvDeviceZToWorldZTransform[2] - View.InvDeviceZToWorldZTransform[3])
```

<a id="sym-918757"></a>

## AdjustClipToPrevClipForProjectionType

Shaders/Private/Common.ush, строка 1379 · function

```
float2 AdjustClipToPrevClipForProjectionType(float2 Velocity,float DeviceZ)
```

AST · строки 1379–1394

```
1381 Если (IsOrthoProjection())
1391   Обновляет Velocity операцией *= с DeviceZ
1393 Возвращает Velocity
```

<a id="sym-918758"></a>

## GetScreenPositionDepth

Shaders/Private/Common.ush, строка 1396 · function

```
float GetScreenPositionDepth(float4 ScreenPosition)
```

AST · строки 1396–1404

```
1398 Ветка препроцессора — #if RAYTRACINGSHADER
1400   Возвращает select(IsOrthoProjection(ResolveView()), ConvertFromDeviceZ(ScreenPosition.z), ScreenPosition.w)
1401   Ветка препроцессора — #else
1402     Возвращает select(IsOrthoProjection(ResolvedView), ConvertFromDeviceZ(ScreenPosition.z), ScreenPosition.w)
```

<a id="sym-918759"></a>

## GetCameraVector

Shaders/Private/Common.ush, строка 1406 · function

```
float3 GetCameraVector(ViewState InView,float3 Position,float3 CameraPosition)
```

AST · строки 1406–1409

```
1408 Возвращает select(IsOrthoProjection(InView), InView.ViewForward, normalize(Position - CameraPosition))
```

<a id="sym-918760"></a>

## GetCameraVector

Shaders/Private/Common.ush, строка 1411 · function

```
float3 GetCameraVector(float3 Position,float3 CameraPosition)
```

Возвращает результат GetCameraVector с аргументами PrimaryView, Position, CameraPosition. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1411–1414

```
1413 Возвращает GetCameraVector(PrimaryView, Position, CameraPosition)
```

<a id="sym-918761"></a>

## GetCameraVectorFromWorldPosition

Shaders/Private/Common.ush, строка 1416 · function

```
float3 GetCameraVectorFromWorldPosition(float3 WorldPosition)
```

AST · строки 1416–1419

```
1418 Возвращает GetCameraVector(WorldPosition, DFHackToFloat(PrimaryView.WorldCameraOrigin))
```

<a id="sym-918762"></a>

## GetCameraVectorFromTranslatedWorldPosition

Shaders/Private/Common.ush, строка 1421 · function

```
float3 GetCameraVectorFromTranslatedWorldPosition(ViewState InView,float3 TranslatedWorldPosition)
```

Возвращает результат GetCameraVector с аргументами TranslatedWorldPosition, InView.TranslatedWorldCameraOrigin. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1421–1424

```
1423 Возвращает GetCameraVector(TranslatedWorldPosition, InView.TranslatedWorldCameraOrigin)
```

<a id="sym-918763"></a>

## GetCameraVectorFromTranslatedWorldPosition

Shaders/Private/Common.ush, строка 1426 · function

```
float3 GetCameraVectorFromTranslatedWorldPosition(float3 TranslatedWorldPosition)
```

Возвращает результат GetCameraVectorFromTranslatedWorldPosition с аргументами PrimaryView, TranslatedWorldPosition. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1426–1429

```
1428 Возвращает GetCameraVectorFromTranslatedWorldPosition(PrimaryView, TranslatedWorldPosition)
```

<a id="sym-918764"></a>

## GetDistanceToCameraFromViewVector

Shaders/Private/Common.ush, строка 1431 · function

```
float GetDistanceToCameraFromViewVector(float3 DistanceVector)
```

AST · строки 1431–1443

```
1433 Объявляет — float DistanceToCamera = length(DistanceVector);
1434 Если (IsOrthoProjection())
1440   Обновляет DistanceToCamera операцией *= с DistanceToCamera / dot(DistanceVector, View.ViewForward)
1442 Возвращает DistanceToCamera
```

<a id="sym-918765"></a>

## GetDistanceToCameraFromViewVectorSqr

Shaders/Private/Common.ush, строка 1445 · function

```
float GetDistanceToCameraFromViewVectorSqr(float3 DistanceVector)
```

AST · строки 1445–1453

```
1447 Если (IsOrthoProjection())
1449   Объявляет — float Distance = GetDistanceToCameraFromViewVector(DistanceVector);
1450   Возвращает Distance * Distance
1452 Возвращает dot(DistanceVector, DistanceVector)
```

<a id="sym-918766"></a>

## ScreenPositionToBufferUV

Shaders/Private/Common.ush, строка 1455 · function

```
float2 ScreenPositionToBufferUV(float4 ScreenPosition)
```

Возвращает результат float2 с аргументами ScreenPosition.xy / ScreenPosition.w * ResolvedView.ScreenPositionScaleBias.xy + ResolvedView.ScreenPositionScaleBias.wz. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1455–1458

```
1457 Возвращает float2(ScreenPosition.xy / ScreenPosition.w * ResolvedView.ScreenPositionScaleBias.xy + ResolvedView.ScreenPositionScaleBias.wz)
```

<a id="sym-918767"></a>

## ScreenVectorFromScreenRect

Shaders/Private/Common.ush, строка 1460 · function

```
float3 ScreenVectorFromScreenRect(float4 Position)
```

AST · строки 1460–1466

```
1465 Возвращает select(IsOrthoProjection(), View.ViewForward, mul(Position,View.ScreenToTranslatedWorld).xyz)
```

<a id="sym-918768"></a>

## ScreenVectorFromScreenRect

Shaders/Private/Common.ush, строка 1468 · function

```
float3 ScreenVectorFromScreenRect(float4 Position,ViewState InView)
```

AST · строки 1468–1474

```
1473 Возвращает select(IsOrthoProjection(), InView.ViewForward, mul(Position, InView.ScreenToTranslatedWorld).xyz)
```

<a id="sym-918769"></a>

## GetScreenPositionForProjectionType

Shaders/Private/Common.ush, строка 1477 · function

```
float2 GetScreenPositionForProjectionType(float2 ScreenPosition,float SceneDepth)
```

AST · строки 1477–1482

```
1481 Возвращает select(IsOrthoProjection(), ScreenPosition, ScreenPosition * SceneDepth)
```

<a id="sym-918770"></a>

## ConvertGivenDepthRadiusForProjectionType

Shaders/Private/Common.ush, строка 1484 · function

```
float ConvertGivenDepthRadiusForProjectionType(float Radius,float SceneDepth,bool bForceOrthoView=false)
```

AST · строки 1484–1487

```
1486 Возвращает select(IsOrthoProjection() || bForceOrthoView, Radius, Radius * SceneDepth)
```

<a id="sym-918771"></a>

## GetDepthPixelRadiusForProjectionType

Shaders/Private/Common.ush, строка 1489 · function

```
float GetDepthPixelRadiusForProjectionType(float SceneDepth)
```

AST · строки 1489–1492

```
1491 Возвращает View.WorldDepthToPixelWorldRadius.x * SceneDepth + View.WorldDepthToPixelWorldRadius.y
```

<a id="sym-918772"></a>

## GetScreenRayLengthMultiplierForProjectionType

Shaders/Private/Common.ush, строка 1496 · function

```
float2 GetScreenRayLengthMultiplierForProjectionType(float SceneDepth)
```

AST · строки 1496–1499

```
1498 Возвращает View.ScreenRayLengthMultiplier.xy * SceneDepth + View.ScreenRayLengthMultiplier.zw
```

<a id="sym-918773"></a>

## SvPositionToBufferUV

Shaders/Private/Common.ush, строка 1501 · function

```
float2 SvPositionToBufferUV(float4 SvPosition)
```

AST · строки 1501–1504

```
1503 Возвращает SvPosition.xy * View.BufferSizeAndInvSize.zw
```

<a id="sym-918774"></a>

## SvPositionToTranslatedWorld

Shaders/Private/Common.ush, строка 1507 · function

```
float3 SvPositionToTranslatedWorld(float4 SvPosition)
```

AST · строки 1507–1512

```
1509 Объявляет — float4 HomWorldPos = mul(float4(SvPosition.xyz, 1), View.SVPositionToTranslatedWorld);
1511 Возвращает HomWorldPos.xyz / HomWorldPos.w
```

<a id="sym-918775"></a>

## SvPositionToResolvedTranslatedWorld

Shaders/Private/Common.ush, строка 1515 · function

```
float3 SvPositionToResolvedTranslatedWorld(float4 SvPosition)
```

AST · строки 1515–1520

```
1517 Объявляет — float4 HomWorldPos = mul(float4(SvPosition.xyz, 1), ResolvedView.SVPositionToTranslatedWorld);
1519 Возвращает HomWorldPos.xyz / HomWorldPos.w
```

<a id="sym-918776"></a>

## SvPositionToWorld

Shaders/Private/Common.ush, строка 1523 · function

```
FDFVector3 SvPositionToWorld(float4 SvPosition)
```

AST · строки 1523–1527

```
1525 Объявляет — float3 TranslatedWorldPosition = SvPositionToTranslatedWorld(SvPosition);
1526 Возвращает DFFastSubtract(TranslatedWorldPosition, PrimaryView.PreViewTranslation)
```

<a id="sym-918777"></a>

## SvPositionToScreenPosition

Shaders/Private/Common.ush, строка 1530 · function

```
float4 SvPositionToScreenPosition(float4 SvPosition)
```

AST · строки 1530–1542

```
1535 Объявляет — float2 PixelPos = SvPosition.xy - View.ViewRectMin.xy;
1538 Объявляет — float3 NDCPos = float3( (PixelPos * View.ViewSizeAndInvSize.zw - 0.5f) * float2(2, -2), SvPosition.z);
1541 Возвращает float4(NDCPos.xyz, 1) * SvPosition.w
```

<a id="sym-918778"></a>

## SvPositionToResolvedScreenPosition

Shaders/Private/Common.ush, строка 1545 · function

```
float4 SvPositionToResolvedScreenPosition(float4 SvPosition)
```

AST · строки 1545–1554

```
1547 Объявляет — float2 PixelPos = SvPosition.xy - ResolvedView.ViewRectMin.xy;
1550 Объявляет — float3 NDCPos = float3( (PixelPos * ResolvedView.ViewSizeAndInvSize.zw - 0.5f) * float2(2, -2), SvPosition.z);
1553 Возвращает float4(NDCPos.xyz, 1) * SvPosition.w
```

<a id="sym-918779"></a>

## SvPositionToResolvedScreenPositionDeriv

Shaders/Private/Common.ush, строка 1556 · function

```
void SvPositionToResolvedScreenPositionDeriv(float4 SvPosition,float2 PPZ_DDX_DDY,float2 W_DDX_DDY,inout float4 ScreenPosition,inout float4 ScreenPositionDDX,inout float4 ScreenPositionDDY)
```

AST · строки 1556–1568

```
1558 Объявляет — float2 PixelPos = SvPosition.xy - ResolvedView.ViewRectMin.xy;
1561 Объявляет — float4 NDCPos = float4((PixelPos * ResolvedView.ViewSizeAndInvSize.zw - 0.5f) * float2(2, -2), SvPosition.z, 1.0f);
1562 Объявляет — float4 NDCPosDDX = float4(ResolvedView.ViewSizeAndInvSize.z * 2.0f, 0.0f, PPZ_DDX_DDY.x, 0.0f);
1563 Объявляет — float4 NDCPosDDY = float4(ResolvedView.ViewSizeAndInvSize.w * 2.0f, 0.0f, PPZ_DDX_DDY.y, 0.0f);
1565 Записывает в ScreenPosition значение NDCPos * SvPosition.w
1566 Записывает в ScreenPositionDDX значение NDCPos * W_DDX_DDY.x + NDCPosDDX * SvPosition.w
1567 Записывает в ScreenPositionDDY значение NDCPos * W_DDX_DDY.y + NDCPosDDY * SvPosition.w
```

<a id="sym-918780"></a>

## GetTranslatedWorldCameraPosFromView

Shaders/Private/Common.ush, строка 1570 · function

```
float3 GetTranslatedWorldCameraPosFromView(ViewState InView,float2 SvPosition,bool bForceAddOrthoHeight=false)
```

AST · строки 1570–1585

```
1573 Если (IsOrthoProjection(InView))
1577   Объявляет — float3 CameraPosition = SvPositionToTranslatedWorld(float4(SvPosition, 1.0f, 1.0f));
1578   Обновляет CameraPosition.z операцией += с select(bForceAddOrthoHeight, View.ClipToView[1][1], 0.0f)
1579   Возвращает CameraPosition
1581 Иначе
1583   Возвращает InView.TranslatedWorldCameraOrigin
```

<a id="sym-918781"></a>

## GetWorldCameraPosFromView

Shaders/Private/Common.ush, строка 1587 · function

```
FDFVector3 GetWorldCameraPosFromView(ViewState InView,float2 SvPosition,bool bForceAddOrthoHeight=false)
```

AST · строки 1587–1601

```
1589 Если (IsOrthoProjection(InView))
1593   Объявляет — FDFVector3 CameraPosition = SvPositionToWorld(float4(SvPosition, 1.0f, 1.0f));
1594   Записывает в CameraPosition значение DFFastAdd(select(bForceAddOrthoHeight, float3(0.0f, 0.0f, View.ClipToView[1][1]), float3(0.0f,0.0f,0.0f)), CameraPosition)
1595   Возвращает CameraPosition
1597 Иначе
1599   Возвращает InView.WorldCameraOrigin
```

<a id="sym-918782"></a>

## GetTranslatedWorldCameraPosFromView

Shaders/Private/Common.ush, строка 1603 · function

```
float3 GetTranslatedWorldCameraPosFromView(float2 SvPosition,bool bForceAddOrthoHeight=false)
```

Возвращает результат GetTranslatedWorldCameraPosFromView с аргументами PrimaryView, SvPosition, bForceAddOrthoHeight. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1603–1606

```
1605 Возвращает GetTranslatedWorldCameraPosFromView(PrimaryView, SvPosition, bForceAddOrthoHeight)
```

<a id="sym-918783"></a>

## GetScreenWorldDir

Shaders/Private/Common.ush, строка 1608 · function

```
float3 GetScreenWorldDir(in float4 SVPos)
```

AST · строки 1608–1614

```
1610 Объявляет — float2 ScreenPosition = SvPositionToScreenPosition(SVPos).xy;
1611 Объявляет — const float Depth = 1000000.0f;
1612 Объявляет — float4 TranslatedWorldPos = mul(float4(GetScreenPositionForProjectionType(ScreenPosition, Depth), Depth, 1), PrimaryView.ScreenToTranslatedWorld);
1613 Возвращает GetCameraVectorFromTranslatedWorldPosition(TranslatedWorldPos.xyz)
```

<a id="sym-918784"></a>

## SvPositionToViewportUV

Shaders/Private/Common.ush, строка 1616 · function

```
float2 SvPositionToViewportUV(float4 SvPosition)
```

AST · строки 1616–1622

```
1619 Объявляет — float2 PixelPos = SvPosition.xy - ResolvedView.ViewRectMin.xy;
1621 Возвращает PixelPos.xy * ResolvedView.ViewSizeAndInvSize.zw
```

<a id="sym-918785"></a>

## BufferUVToViewportUV

Shaders/Private/Common.ush, строка 1624 · function

```
float2 BufferUVToViewportUV(float2 BufferUV)
```

AST · строки 1624–1633

```
1626 Ветка препроцессора — #if INSTANCED_STEREO || MOBILE_MULTI_VIEW
1627   Объявляет — float2 PixelPos = BufferUV.xy * ResolvedView.BufferSizeAndInvSize.xy - ResolvedView.ViewRectMin.xy;
1628   Возвращает PixelPos.xy * ResolvedView.ViewSizeAndInvSize.zw
1629   Ветка препроцессора — #else
1630     Объявляет — float2 PixelPos = BufferUV.xy * View.BufferSizeAndInvSize.xy - View.ViewRectMin.xy;
1631     Возвращает PixelPos.xy * View.ViewSizeAndInvSize.zw
```

<a id="sym-918786"></a>

## ViewportUVToBufferUV

Shaders/Private/Common.ush, строка 1635 · function

```
float2 ViewportUVToBufferUV(float2 ViewportUV)
```

AST · строки 1635–1644

```
1637 Ветка препроцессора — #if INSTANCED_STEREO || MOBILE_MULTI_VIEW
1638   Объявляет — float2 PixelPos = ViewportUV * ResolvedView.ViewSizeAndInvSize.xy;
1639   Возвращает (PixelPos + ResolvedView.ViewRectMin.xy) * ResolvedView.BufferSizeAndInvSize.zw
1640   Ветка препроцессора — #else
1641     Объявляет — float2 PixelPos = ViewportUV * View.ViewSizeAndInvSize.xy;
1642     Возвращает (PixelPos + View.ViewRectMin.xy) * View.BufferSizeAndInvSize.zw
```

<a id="sym-918787"></a>

## ViewportUVToScreenPos

Shaders/Private/Common.ush, строка 1647 · function

```
float2 ViewportUVToScreenPos(float2 ViewportUV)
```

Возвращает результат float2 с аргументами 2 * ViewportUV.x - 1, 1 - 2 * ViewportUV.y. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1647–1650

```
1649 Возвращает float2(2 * ViewportUV.x - 1, 1 - 2 * ViewportUV.y)
```

<a id="sym-918788"></a>

## ScreenPosToViewportUV

Shaders/Private/Common.ush, строка 1652 · function

```
float2 ScreenPosToViewportUV(float2 ScreenPos)
```

Возвращает результат float2 с аргументами 0.5 + 0.5 * ScreenPos.x, 0.5 - 0.5 * ScreenPos.y. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1652–1655

```
1654 Возвращает float2(0.5 + 0.5 * ScreenPos.x, 0.5 - 0.5 * ScreenPos.y)
```

<a id="sym-918789"></a>

## ScreenToViewPos

Shaders/Private/Common.ush, строка 1659 · function

```
float3 ScreenToViewPos(float2 ViewportUV,float SceneDepth)
```

AST · строки 1659–1666

```
1661 Объявляет — float2 ProjViewPos;
1663 Записывает в ProjViewPos.x значение ViewportUV.x * View.ScreenToViewSpace.x + View.ScreenToViewSpace.z
1664 Записывает в ProjViewPos.y значение ViewportUV.y * View.ScreenToViewSpace.y + View.ScreenToViewSpace.w
1665 Возвращает float3(GetScreenPositionForProjectionType(ProjViewPos, SceneDepth), SceneDepth)
```

<a id="sym-918790"></a>

## ScreenAlignedPosition

Shaders/Private/Common.ush, строка 1674 · function

```
MaterialFloat2 ScreenAlignedPosition(float4 ScreenPosition)
```

AST · строки 1674–1677

```
1676 Возвращает MaterialFloat2(ScreenPositionToBufferUV(ScreenPosition))
```

<a id="sym-918791"></a>

## ScreenAlignedUV

Shaders/Private/Common.ush, строка 1682 · function

```
MaterialFloat2 ScreenAlignedUV(MaterialFloat2 UV)
```

AST · строки 1682–1685

```
1684 Возвращает (UV*MaterialFloat2(2,-2) + MaterialFloat2(-1,1))*View.ScreenPositionScaleBias.xy + View.ScreenPositionScaleBias.wz
```

<a id="sym-918792"></a>

## GetViewportCoordinates

Shaders/Private/Common.ush, строка 1690 · function

```
MaterialFloat2 GetViewportCoordinates(MaterialFloat2 InFragmentCoordinates)
```

AST · строки 1690–1693

```
1692 Возвращает InFragmentCoordinates
```

<a id="sym-918793"></a>

## UnpackNormalMap

Shaders/Private/Common.ush, строка 1698 · function

```
MaterialFloat4 UnpackNormalMap(MaterialFloat4 TextureSample)
```

AST · строки 1698–1711

```
1700 Ветка препроцессора — #if DXT5_NORMALMAPS
1701   Объявляет — MaterialFloat2 NormalXY = TextureSample.ag;
1702   Ветка препроцессора — #elif LA_NORMALMAPS
1703     Объявляет — MaterialFloat2 NormalXY = TextureSample.ra;
1704     Ветка препроцессора — #else
1705       Объявляет — MaterialFloat2 NormalXY = TextureSample.rg;
1708 Записывает в NormalXY значение NormalXY * MaterialFloat2(2.0f,2.0f) - MaterialFloat2(1.0f,1.0f)
1709 Объявляет — MaterialFloat NormalZ = sqrt( saturate( 1.0f - dot( NormalXY, NormalXY ) ) );
1710 Возвращает MaterialFloat4( NormalXY.xy, NormalZ, 1.0f )
```

<a id="sym-918794"></a>

## UnpackNormalMapVT

Shaders/Private/Common.ush, строка 1713 · function

```
MaterialFloat4 UnpackNormalMapVT(MaterialFloat4 TextureSample)
```

AST · строки 1713–1721

```
1716 Ветка препроцессора — #if LA_NORMALMAPS
1717   Возвращает UnpackNormalMap(TextureSample.rggg)
1718   Ветка препроцессора — #else
1719     Возвращает UnpackNormalMap(TextureSample)
```

<a id="sym-918795"></a>

## AntialiasedTextureMask

Shaders/Private/Common.ush, строка 1724 · function

```
float AntialiasedTextureMask(Texture2D Tex,SamplerState Sampler,float2 UV,float ThresholdConst,int Channel)
```

AST · строки 1724–1770

```
1727 Объявляет — MaterialFloat4 MaskConst = MaterialFloat4(Channel == 0, Channel == 1, Channel == 2, Channel == 3);
1730 Объявляет — const float WidthConst = 1.0f;
1731 Объявляет — float InvWidthConst = 1 / WidthConst;
1754 Объявляет — float Result;
1757 Объявляет — float Sample1 = dot(MaskConst, Texture2DSample(Tex, Sampler, UV));
1760 Объявляет — float2 TexDD = float2(DDX(Sample1), DDY(Sample1));
1762 Объявляет — float TexDDLength = max(abs(TexDD.x), abs(TexDD.y));
1763 Объявляет — float Top = InvWidthConst * (Sample1 - ThresholdConst);
1764 Записывает в Result значение Top / TexDDLength + ThresholdConst
1767 Записывает в Result значение saturate(Result)
1769 Возвращает Result
```

<a id="sym-918796"></a>

## Noise3D_Multiplexer

Shaders/Private/Common.ush, строка 1774 · function

```
float Noise3D_Multiplexer(int Function,float3 Position,int Quality,bool bTiling,float RepeatSize)
```

AST · строки 1774–1793

```
1777 Выбор ветви — switch(Function)
1779   Ветка 0
1780     Возвращает SimplexNoise3D_TEX(Position)
1781   Ветка 1
1782     Возвращает GradientNoise3D_TEX(Position, bTiling, RepeatSize)
1783   Ветка 2
1784     Возвращает FastGradientPerlinNoise3D_TEX(Position)
1785   Ветка 3
1786     Возвращает GradientNoise3D_ALU(Position, bTiling, RepeatSize)
1787   Ветка 4
1788     Возвращает ValueNoise3D_ALU(Position, bTiling, RepeatSize)
1789   Ветка default
1790     Возвращает VoronoiNoise3D_ALU(Position, Quality, bTiling, RepeatSize, true).w * 2. - 1.
1792 Возвращает 0
```

<a id="sym-918797"></a>

## MaterialExpressionNoise

Shaders/Private/Common.ush, строка 1797 · function

```
MaterialFloat MaterialExpressionNoise(float3 Position,float Scale,int Quality,int Function,bool bTurbulence,uint Levels,float OutputMin,float OutputMax,float LevelScale,float FilterWidth,bool bTiling,float RepeatSize)
```

AST с фрагментами · строки 1797–1834

```
1799 Обновляет Position операцией *= с Scale
1800 Обновляет FilterWidth операцией *= с Scale
1802 Объявляет — float Out = 0.0f;
1803 Объявляет — float OutScale = 1.0f;
1804 Объявляет — float InvLevelScale = 1.0f / LevelScale;
1806 Объявляет — LOOP for(uint i = 0;
1806 Операция — i < Levels
1806 Фрагмент с неоднозначным синтаксисом — ++i)
1809 Обновляет OutScale операцией *= с saturate(1.0 - FilterWidth)
1811 Если (bTurbulence)
1813   Обновляет Out операцией += с abs(Noise3D_Multiplexer(Function, Position, Quality, bTiling, RepeatSize)) * OutScale
1815 Иначе
1817   Обновляет Out операцией += с Noise3D_Multiplexer(Function, Position, Quality, bTiling, RepeatSize) * OutScale
1820 Обновляет Position операцией *= с LevelScale
1821 Обновляет RepeatSize операцией *= с LevelScale
1822 Обновляет OutScale операцией *= с InvLevelScale
1823 Обновляет FilterWidth операцией *= с LevelScale
1826 Если (!bTurbulence)
1829   Записывает в Out значение Out * 0.5f + 0.5f
1833 Возвращает lerp(OutputMin, OutputMax, Out)
```

<a id="sym-918798"></a>

## MaterialExpressionNoise

Shaders/Private/Common.ush, строка 1836 · function

```
MaterialFloat MaterialExpressionNoise(FDFVector3 LWCPosition,float Scale,int Quality,int Function,bool bTurbulence,uint Levels,float OutputMin,float OutputMax,float LevelScale,float FilterWidth,bool bTiling,float RepeatSize)
```

AST · строки 1836–1841

```
1838 Объявляет — const float TileSize = 65536;
1839 Объявляет — float3 Position = abs(TileSize * DFFracDemote(DFDivideByPow2(LWCPosition, TileSize)));
1840 Возвращает MaterialExpressionNoise(Position, Scale, Quality, Function, bTurbulence, Levels, OutputMin, OutputMax, LevelScale, FilterWidth, bTiling, RepeatSize)
```

<a id="sym-918799"></a>

## MaterialExpressionNoise

Shaders/Private/Common.ush, строка 1843 · function

```
MaterialFloat MaterialExpressionNoise(FLWCVector3 LWCPosition,float Scale,int Quality,int Function,bool bTurbulence,uint Levels,float OutputMin,float OutputMax,float LevelScale,float FilterWidth,bool bTiling,float RepeatSize)
```

AST · строки 1843–1847

```
1845 Объявляет — float3 Position = LWCNormalizeTile(LWCPosition).Offset;
1846 Возвращает MaterialExpressionNoise(Position, Scale, Quality, Function, bTurbulence, Levels, OutputMin, OutputMax, LevelScale, FilterWidth, bTiling, RepeatSize)
```

<a id="sym-918800"></a>

## MaterialExpressionVectorNoise

Shaders/Private/Common.ush, строка 1852 · function

```
MaterialFloat4 MaterialExpressionVectorNoise(MaterialFloat3 Position,int Quality,int Function,bool bTiling,float TileSize)
```

AST · строки 1852–1877

```
1854 Объявляет — float4 result = float4(0,0,0,1);
1855 Объявляет — float3x4 Jacobian = JacobianSimplex_ALU(Position, bTiling, TileSize);
1858 Выбор ветви — switch (Function)
1860   Ветка 0
1861     Записывает в result.xyz значение float3(Rand3DPCG16(int3(floor(NoiseTileWrap(Position, bTiling, TileSize))))) / 0xffff
1862     Выходит из ближайшего цикла или switch — break;
1863   Ветка 1
1864     Записывает в result.xyz значение float3(Jacobian[0].w, Jacobian[1].w, Jacobian[2].w)
1865     Выходит из ближайшего цикла или switch — break;
1866   Ветка 2
1867     Записывает в result значение Jacobian[0]
1868     Выходит из ближайшего цикла или switch — break;
1869   Ветка 3
1870     Записывает в result.xyz значение float3(Jacobian[2][1] - Jacobian[1][2], Jacobian[0][2] - Jacobian[2][0], Jacobian[1][0] - Jacobian[0][1])
1871     Выходит из ближайшего цикла или switch — break;
1872   Ветка default
1873     Записывает в result значение VoronoiNoise3D_ALU(Position, Quality, bTiling, TileSize, false)
1874     Выходит из ближайшего цикла или switch — break;
1876 Возвращает result
```

<a id="sym-918801"></a>

## LineBoxIntersect

Shaders/Private/Common.ush, строка 1893 · function

```
float2 LineBoxIntersect(float3 RayOrigin,float3 RayEnd,float3 BoxMin,float3 BoxMax)
```

AST · строки 1893–1913

```
1895 Объявляет — float3 InvRayDir = 1.0f / (RayEnd - RayOrigin);
1898 Объявляет — float3 FirstPlaneIntersections = (BoxMin - RayOrigin) * InvRayDir;
1900 Объявляет — float3 SecondPlaneIntersections = (BoxMax - RayOrigin) * InvRayDir;
1902 Объявляет — float3 ClosestPlaneIntersections = min(FirstPlaneIntersections, SecondPlaneIntersections);
1904 Объявляет — float3 FurthestPlaneIntersections = max(FirstPlaneIntersections, SecondPlaneIntersections);
1906 Объявляет — float2 BoxIntersections;
1908 Записывает в BoxIntersections.x значение max(ClosestPlaneIntersections.x, max(ClosestPlaneIntersections.y, ClosestPlaneIntersections.z))
1910 Записывает в BoxIntersections.y значение min(FurthestPlaneIntersections.x, min(FurthestPlaneIntersections.y, FurthestPlaneIntersections.z))
1912 Возвращает saturate(BoxIntersections)
```

<a id="sym-918802"></a>

## ComputeDistanceFromBoxToPoint

Shaders/Private/Common.ush, строка 1916 · function

```
MaterialFloat ComputeDistanceFromBoxToPoint(MaterialFloat3 Mins,MaterialFloat3 Maxs,MaterialFloat3 InPoint)
```

AST · строки 1916–1925

```
1918 Объявляет — MaterialFloat3 DistancesToMin = select(InPoint < Mins, abs(InPoint - Mins), MaterialFloat(0.0));
1919 Объявляет — MaterialFloat3 DistancesToMax = select(InPoint > Maxs, abs(InPoint - Maxs), MaterialFloat(0.0));
1922 Объявляет — MaterialFloat Distance = dot(DistancesToMin, 1);
1923 Обновляет Distance операцией += с dot(DistancesToMax, 1)
1924 Возвращает Distance
```

<a id="sym-918803"></a>

## ComputeSquaredDistanceFromBoxToPoint

Shaders/Private/Common.ush, строка 1928 · function

```
MaterialFloat ComputeSquaredDistanceFromBoxToPoint(MaterialFloat3 BoxCenter,MaterialFloat3 BoxExtent,MaterialFloat3 InPoint)
```

AST · строки 1928–1932

```
1930 Объявляет — MaterialFloat3 AxisDistances = max(abs(InPoint - BoxCenter) - BoxExtent, 0);
1931 Возвращает dot(AxisDistances, AxisDistances)
```

<a id="sym-918804"></a>

## ComputeDistanceFromBoxToPointInside

Shaders/Private/Common.ush, строка 1935 · function

```
float ComputeDistanceFromBoxToPointInside(float3 BoxCenter,float3 BoxExtent,float3 InPoint)
```

AST · строки 1935–1941

```
1937 Объявляет — float3 DistancesToMin = max(InPoint - BoxCenter + BoxExtent, 0);
1938 Объявляет — float3 DistancesToMax = max(BoxCenter + BoxExtent - InPoint, 0);
1939 Объявляет — float3 ClosestDistances = min(DistancesToMin, DistancesToMax);
1940 Возвращает min(ClosestDistances.x, min(ClosestDistances.y, ClosestDistances.z))
```

<a id="sym-918805"></a>

## RayHitSphere

Shaders/Private/Common.ush, строка 1943 · function

```
bool RayHitSphere(float3 RayOrigin,float3 UnitRayDirection,float3 SphereCenter,float SphereRadius)
```

AST · строки 1943–1948

```
1945 Объявляет — float3 ClosestPointOnRay = max(0, dot(SphereCenter - RayOrigin, UnitRayDirection)) * UnitRayDirection;
1946 Объявляет — float3 CenterToRay = RayOrigin + ClosestPointOnRay - SphereCenter;
1947 Возвращает dot(CenterToRay, CenterToRay) <= Square(SphereRadius)
```

<a id="sym-918806"></a>

## RaySegmentHitSphere

Shaders/Private/Common.ush, строка 1950 · function

```
bool RaySegmentHitSphere(float3 RayOrigin,float3 UnitRayDirection,float RayLength,float3 SphereCenter,float SphereRadius)
```

AST · строки 1950–1956

```
1952 Объявляет — float DistanceAlongRay = dot(SphereCenter - RayOrigin, UnitRayDirection);
1953 Объявляет — float3 ClosestPointOnRay = DistanceAlongRay * UnitRayDirection;
1954 Объявляет — float3 CenterToRay = RayOrigin + ClosestPointOnRay - SphereCenter;
1955 Возвращает dot(CenterToRay, CenterToRay) <= Square(SphereRadius) && DistanceAlongRay > -SphereRadius && DistanceAlongRay - SphereRadius < RayLength
```

<a id="sym-918807"></a>

## RayIntersectSphere

Shaders/Private/Common.ush, строка 1962 · function

```
float2 RayIntersectSphere(float3 RayOrigin,float3 RayDirection,float4 Sphere)
```

AST с фрагментами · строки 1962–1985

```
1964 Объявляет — float3 LocalPosition = RayOrigin - Sphere.xyz;
1965 Объявляет — float LocalPositionSqr = dot(LocalPosition, LocalPosition);
1967 Объявляет — float3 QuadraticCoef;
1968 Записывает в QuadraticCoef.x значение dot(RayDirection, RayDirection)
1969 Записывает в QuadraticCoef.y значение 2 * dot(RayDirection, LocalPosition)
1970 Записывает в QuadraticCoef.z значение LocalPositionSqr - Sphere.w * Sphere.w
1972 Объявляет — float Discriminant = QuadraticCoef.y * QuadraticCoef.y - 4 * QuadraticCoef.x * QuadraticCoef.z;
1974 Объявляет — float2 Intersections = -1;
1977 Объявляет — FLATTEN if (Discriminant >= 0)
1980 Объявляет — float SqrtDiscriminant = sqrt(Discriminant);
1981 Записывает в Intersections значение (-QuadraticCoef.y + float2(-1, 1) * SqrtDiscriminant) / (2 * QuadraticCoef.x)
1984 Возвращает Intersections
```

<a id="sym-918808"></a>

## TransformTangentVectorToWorld

Shaders/Private/Common.ush, строка 1988 · function

```
MaterialFloat3 TransformTangentVectorToWorld(MaterialFloat3x3 TangentToWorld,MaterialFloat3 InTangentVector)
```

Возвращает результат mul с аргументами InTangentVector, TangentToWorld. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1988–1993

```
1992 Возвращает mul(InTangentVector, TangentToWorld)
```

<a id="sym-918809"></a>

## TransformWorldVectorToTangent

Shaders/Private/Common.ush, строка 1996 · function

```
MaterialFloat3 TransformWorldVectorToTangent(MaterialFloat3x3 TangentToWorld,MaterialFloat3 InWorldVector)
```

Возвращает результат mul с аргументами TangentToWorld, InWorldVector. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1996–2001

```
2000 Возвращает mul(TangentToWorld, InWorldVector)
```

<a id="sym-918810"></a>

## TransformWorldVectorToView

Shaders/Private/Common.ush, строка 2003 · function

```
float3 TransformWorldVectorToView(float3 InTangentVector)
```

AST · строки 2003–2007

```
2006 Возвращает mul(InTangentVector, (float3x3)ResolvedView.TranslatedWorldToView)
```

<a id="sym-918811"></a>

## GetBoxPushout

Shaders/Private/Common.ush, строка 2010 · function

```
MaterialFloat GetBoxPushout(MaterialFloat3 Normal,MaterialFloat3 Extent)
```

AST · строки 2010–2013

```
2012 Возвращает dot(abs(Normal * Extent), MaterialFloat3(1.0f, 1.0f, 1.0f))
```

<a id="sym-918812"></a>

## GenerateCoordinateSystem

Shaders/Private/Common.ush, строка 2016 · function

```
void GenerateCoordinateSystem(float3 ZAxis,out float3 XAxis,out float3 YAxis)
```

AST · строки 2016–2030

```
2018 Если (abs(ZAxis.x) > abs(ZAxis.y))
2020   Объявляет — float InverseLength = 1.0f / sqrt(dot(ZAxis.xz, ZAxis.xz));
2021   Записывает в XAxis значение float3(-ZAxis.z * InverseLength, 0.0f, ZAxis.x * InverseLength)
2023 Иначе
2025   Объявляет — float InverseLength = 1.0f / sqrt(dot(ZAxis.yz, ZAxis.yz));
2026   Записывает в XAxis значение float3(0.0f, ZAxis.z * InverseLength, -ZAxis.y * InverseLength)
2029 Записывает в YAxis значение cross(ZAxis, XAxis)
```

<a id="sym-918813"></a>

## EvaluateAttributeAtSample

Shaders/Private/Common.ush, строка 2034 · function

```
float EvaluateAttributeAtSample(float Attribute,uint SampleIndex)
```

AST · строки 2034–2034

```
2034 Возвращает Attribute
```

<a id="sym-918814"></a>

## EvaluateAttributeAtSample

Shaders/Private/Common.ush, строка 2035 · function

```
float2 EvaluateAttributeAtSample(float2 Attribute,uint SampleIndex)
```

AST · строки 2035–2035

```
2035 Возвращает Attribute
```

<a id="sym-918815"></a>

## EvaluateAttributeAtSample

Shaders/Private/Common.ush, строка 2036 · function

```
float3 EvaluateAttributeAtSample(float3 Attribute,uint SampleIndex)
```

AST · строки 2036–2036

```
2036 Возвращает Attribute
```

<a id="sym-918816"></a>

## EvaluateAttributeAtSample

Shaders/Private/Common.ush, строка 2037 · function

```
float4 EvaluateAttributeAtSample(float4 Attribute,uint SampleIndex)
```

AST · строки 2037–2037

```
2037 Возвращает Attribute
```

<a id="sym-918817"></a>

## EncodeVelocityToTexture

Shaders/Private/Common.ush, строка 2064 · function

```
ENCODED_VELOCITY_TYPE EncodeVelocityToTexture(float3 V,uint TemporalResponsivenessMask)
```

AST · строки 2064–2089

```
2066 Ветка препроцессора — #if VELOCITY_ENCODE_GAMMA
2067   Записывает в V.xy значение sign(V.xy) * sqrt(abs(V.xy)) * (2.0 / sqrt(2.0))
2072 Объявляет — float4 EncodedV;
2073 Записывает в EncodedV.xy значение V.xy * (0.499f * 0.5f) + 32767.0f / 65535.0f
2075 Ветка препроцессора — #if VELOCITY_ENCODE_DEPTH
2076   Объявляет — uint Vz = asuint(V.z);
2078   Записывает в EncodedV.z значение saturate(float((Vz >> 16) & 0xFFFF) * rcp(65535.0f) + (0.1 / 65535.0f))
2079   Записывает в EncodedV.w значение saturate(float(((Vz >> 0) & VELOCITY_Z_LOW_MASK) | (TemporalResponsivenessMask & TEMPORAL_RESPONSIVENESS_MASK)) * rcp(65535.0f) + (0.1 / 65535.0f))
2080   Ветка препроцессора — #else
2081     Записывает в EncodedV.zw значение 0.0
2084 Ветка препроцессора — #if COMPILER_GLSL_ES3_1
2085   Возвращает uint4(EncodedV * 65535.0 + 0.5f)
2086   Ветка препроцессора — #else
2087     Возвращает EncodedV
```

<a id="sym-918818"></a>

## EncodeVelocityToTexture

Shaders/Private/Common.ush, строка 2091 · function

```
ENCODED_VELOCITY_TYPE EncodeVelocityToTexture(float3 V,bool bHasPixelAnimation,float TemporalResponsiveness)
```

AST · строки 2091–2098

```
2093 Объявляет — uint TemporalResponsivenessMask = uint(bHasPixelAnimation);
2094 Ветка препроцессора — #if VELOCITY_ENCODE_TEMPORAL_RESPONSIVENESS
2095   Обновляет TemporalResponsivenessMask операцией |= с select(TemporalResponsiveness > 0.5f, 3U, uint(TemporalResponsiveness>0))
2097 Возвращает EncodeVelocityToTexture(V, TemporalResponsivenessMask)
```

<a id="sym-918819"></a>

## EncodeVelocityToTexture

Shaders/Private/Common.ush, строка 2100 · function

```
ENCODED_VELOCITY_TYPE EncodeVelocityToTexture(float3 V,bool bHasPixelAnimation)
```

AST · строки 2100–2103

```
2102 Возвращает EncodeVelocityToTexture(V, /* TemporalResponsivenessMask = */uint(bHasPixelAnimation))
```

<a id="sym-918820"></a>

## EncodeVelocityToTexture

Shaders/Private/Common.ush, строка 2105 · function

```
ENCODED_VELOCITY_TYPE EncodeVelocityToTexture(float3 V)
```

Возвращает результат EncodeVelocityToTexture с аргументами V, /* TemporalResponsivenessMask = */ 0. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 2105–2108

```
2107 Возвращает EncodeVelocityToTexture(V, /* TemporalResponsivenessMask = */ 0)
```

<a id="sym-918821"></a>

## DecodeVelocityFromTexture

Shaders/Private/Common.ush, строка 2111 · function

```
float3 DecodeVelocityFromTexture(ENCODED_VELOCITY_TYPE InEncodedV)
```

AST · строки 2111–2134

```
2113 Ветка препроцессора — #if COMPILER_GLSL_ES3_1
2114   Объявляет — float4 EncodedV = InEncodedV / 65535.0f;
2115   Ветка препроцессора — #else
2116     Объявляет — float4 EncodedV = InEncodedV;
2118 Объявляет — const float InvDiv = 1.0f / (0.499f * 0.5f);
2120 Объявляет — float3 V;
2121 Записывает в V.xy значение EncodedV.xy * InvDiv - 32767.0f / 65535.0f * InvDiv
2123 Ветка препроцессора — #if VELOCITY_ENCODE_DEPTH
2124   Записывает в V.z значение asfloat((uint(round(EncodedV.z * 65535.0f)) << 16) | (uint(round(EncodedV.w * 65535.0f)) & VELOCITY_Z_LOW_MASK))
2125   Ветка препроцессора — #else
2126     Записывает в V.z значение 0.0
2129 Ветка препроцессора — #if VELOCITY_ENCODE_GAMMA
2130   Записывает в V.xy значение (V.xy * abs(V.xy)) * 0.5
2133 Возвращает V
```

<a id="sym-918822"></a>

## DecodeHasPixelAnimationFromVelocityTexture

Shaders/Private/Common.ush, строка 2138 · function

```
bool DecodeHasPixelAnimationFromVelocityTexture(ENCODED_VELOCITY_TYPE EncodedV)
```

AST · строки 2138–2141

```
2140 Возвращает (uint(round(EncodedV.w * 65535.0f)) & 0x1) != 0x0
```

<a id="sym-918823"></a>

## DecodeDisableAnimationAAFromVelocityTexture

Shaders/Private/Common.ush, строка 2145 · function

```
bool DecodeDisableAnimationAAFromVelocityTexture(ENCODED_VELOCITY_TYPE EncodedV)
```

AST · строки 2145–2148

```
2147 Возвращает (uint(round(EncodedV.w * 65535.0f)) & 0x2) != 0x0
```

<a id="sym-918824"></a>

## GetGIReplaceState

Shaders/Private/Common.ush, строка 2152 · function

```
bool GetGIReplaceState()
```

AST · строки 2152–2159

```
2154 Ветка препроцессора — #if REFLECTIVE_SHADOW_MAP
2155   Возвращает true
2156   Ветка препроцессора — #else
2157     Возвращает false
```

<a id="sym-918825"></a>

## GetNaniteReplaceState

Shaders/Private/Common.ush, строка 2162 · function

```
bool GetNaniteReplaceState()
```

AST · строки 2162–2169

```
2164 Ветка препроцессора — #if IS_NANITE_PASS
2165   Возвращает true
2166   Ветка препроцессора — #else
2167     Возвращает false
```

<a id="sym-918826"></a>

## GetRayTracingQualitySwitch

Shaders/Private/Common.ush, строка 2171 · function

```
bool GetRayTracingQualitySwitch()
```

AST · строки 2171–2178

```
2173 Ветка препроцессора — #if (RAYTRACINGSHADER || LUMEN_CARD_CAPTURE) && !PATH_TRACING
2174   Возвращает true
2175   Ветка препроцессора — #else
2176     Возвращает false
```

<a id="sym-918827"></a>

## GetPathTracingQualitySwitch

Shaders/Private/Common.ush, строка 2183 · function

```
bool GetPathTracingQualitySwitch()
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 2183–2183

```
2183 Возвращает false
```

<a id="sym-918828"></a>

## GetPathTracingIsShadow

Shaders/Private/Common.ush, строка 2184 · function

```
bool GetPathTracingIsShadow()
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 2184–2184

```
2184 Возвращает false
```

<a id="sym-918829"></a>

## GetPathTracingIsIndirectDiffuse

Shaders/Private/Common.ush, строка 2185 · function

```
bool GetPathTracingIsIndirectDiffuse()
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 2185–2185

```
2185 Возвращает false
```

<a id="sym-918830"></a>

## GetPathTracingIsIndirectSpecular

Shaders/Private/Common.ush, строка 2186 · function

```
bool GetPathTracingIsIndirectSpecular()
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 2186–2186

```
2186 Возвращает false
```

<a id="sym-918831"></a>

## GetPathTracingIsIndirectVolume

Shaders/Private/Common.ush, строка 2187 · function

```
bool GetPathTracingIsIndirectVolume()
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 2187–2187

```
2187 Возвращает false
```

<a id="sym-918832"></a>

## GetLightmassReplaceState

Shaders/Private/Common.ush, строка 2190 · function

```
bool GetLightmassReplaceState()
```

AST · строки 2190–2197

```
2192 Ветка препроцессора — #if RAYTRACINGSHADER && PATH_TRACING && SIMPLIFIED_MATERIAL_SHADER
2193   Возвращает true
2194   Ветка препроцессора — #else
2195     Возвращает false
```

<a id="sym-918833"></a>

## DrawRectangle

Shaders/Private/Common.ush, строка 2207 · function

```
void DrawRectangle(in float4 InPosition,in float2 InTexCoord,out float4 OutPosition,out float2 OutTexCoord)
```

AST · строки 2207–2217

```
2213 Записывает в OutPosition значение InPosition
2214 Записывает в OutPosition.xy значение -1.0f + 2.0f * (DrawRectangleParameters.PosScaleBias.zw + (InPosition.xy * DrawRectangleParameters.PosScaleBias.xy)) * DrawRectangleParameters.InvTargetSizeAndTextureSize.xy
2215 Обновляет OutPosition.xy операцией *= с float2( 1, -1 )
2216 Записывает в OutTexCoord.xy значение (DrawRectangleParameters.UVScaleBias.zw + (InTexCoord.xy * DrawRectangleParameters.UVScaleBias.xy)) * DrawRectangleParameters.InvTargetSizeAndTextureSize.zw
```

<a id="sym-918834"></a>

## DrawRectangle

Shaders/Private/Common.ush, строка 2220 · function

```
void DrawRectangle(in float4 InPosition,in float2 InTexCoord,out float4 OutPosition,out float4 OutUVAndScreenPos)
```

AST · строки 2220–2228

```
2226 Вызывает DrawRectangle(InPosition, InTexCoord, OutPosition, OutUVAndScreenPos.xy)
2227 Записывает в OutUVAndScreenPos.zw значение OutPosition.xy
```

<a id="sym-918835"></a>

## DrawRectangle

Shaders/Private/Common.ush, строка 2231 · function

```
void DrawRectangle(in float4 InPosition,out float4 OutPosition)
```

AST · строки 2231–2236

```
2233 Записывает в OutPosition значение InPosition
2234 Записывает в OutPosition.xy значение -1.0f + 2.0f * (DrawRectangleParameters.PosScaleBias.zw + (InPosition.xy * DrawRectangleParameters.PosScaleBias.xy)) * DrawRectangleParameters.InvTargetSizeAndTextureSize.xy
2235 Обновляет OutPosition.xy операцией *= с float2( 1, -1 )
```

<a id="sym-918836"></a>

## SafeSaturate_Def

Shaders/Private/Common.ush, строка 2250 · function

```
float SafeSaturate_Def(float2)
```

Границы Ctags · строки 2250–2297

```
2292 Ветка препроцессора — #if SHADOW_DEPTH_SHADER
2293   Возвращает true
2294   Ветка препроцессора — #else
2295     Возвращает false
```

<a id="sym-918837"></a>

## IsShadowDepthShader

Shaders/Private/Common.ush, строка 2299 · function

```
float IsShadowDepthShader()
```

AST · строки 2299–2302

```
2301 Возвращает GetShadowReplaceState() ? 1.0f : 0.0f
```

<a id="sym-918838"></a>

## GetReflectionCapturePassSwitchState

Shaders/Private/Common.ush, строка 2306 · function

```
bool GetReflectionCapturePassSwitchState()
```

Результат определяет оператор > для левого операнда View.RenderingReflectionCaptureMask и правого операнда 0.0f.

AST · строки 2306–2309

```
2308 Возвращает View.RenderingReflectionCaptureMask > 0.0f
```

<a id="sym-918839"></a>

## DecodePackedTwoChannelValue

Shaders/Private/Common.ush, строка 2315 · function

```
float DecodePackedTwoChannelValue(float2 PackedHeight)
```

AST · строки 2315–2318

```
2317 Возвращает PackedHeight.x * 255.0 * 256.0 + PackedHeight.y * 255.0
```

<a id="sym-918840"></a>

## DecodeHeightValue

Shaders/Private/Common.ush, строка 2320 · function

```
float DecodeHeightValue(float InValue)
```

AST · строки 2320–2323

```
2322 Возвращает (InValue - 32768.0) * TERRAIN_ZSCALE
```

<a id="sym-918841"></a>

## DecodePackedHeight

Shaders/Private/Common.ush, строка 2325 · function

```
float DecodePackedHeight(float2 PackedHeight)
```

AST · строки 2325–2328

```
2327 Возвращает DecodeHeightValue(DecodePackedTwoChannelValue(PackedHeight))
```

<a id="sym-918842"></a>

## ReverseBitsN

Shaders/Private/Common.ush, строка 2331 · function

```
uint ReverseBitsN(uint Bitfield,const uint BitCount)
```

AST · строки 2331–2334

```
2333 Возвращает reversebits(Bitfield) >> (32 - BitCount)
```

<a id="sym-918843"></a>

## Flatten2D

Shaders/Private/Common.ush, строка 2337 · function

```
uint Flatten2D(uint2 Coord,uint2 Dim)
```

AST · строки 2337–2340

```
2339 Возвращает Coord.x + Coord.y * Dim.x
```

<a id="sym-918844"></a>

## Unflatten2D

Shaders/Private/Common.ush, строка 2343 · function

```
uint2 Unflatten2D(uint Index,uint2 Dim)
```

Возвращает результат uint2 с аргументами Index % Dim.x, Index / Dim.x. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 2343–2346

```
2345 Возвращает uint2(Index % Dim.x, Index / Dim.x)
```

<a id="sym-918845"></a>

## ZOrder2D

Shaders/Private/Common.ush, строка 2348 · function

```
uint2 ZOrder2D(uint Index,const uint SizeLog2)
```

AST с фрагментами · строки 2348–2360

```
2350 Объявляет — uint2 Coord = 0;
2352 Объявляет — UNROLL for (uint i = 0;
2353 Операция — i < SizeLog2
2353 Фрагмент с неоднозначным синтаксисом — i++)
2355 Обновляет Coord.x операцией |= с ((Index >> (2 * i + 0)) & 0x1) << i
2356 Обновляет Coord.y операцией |= с ((Index >> (2 * i + 1)) & 0x1) << i
2359 Возвращает Coord
```

<a id="sym-918846"></a>

## ZOrder3D

Shaders/Private/Common.ush, строка 2362 · function

```
uint3 ZOrder3D(uint Index,const uint SizeLog2)
```

AST с фрагментами · строки 2362–2375

```
2364 Объявляет — uint3 Coord = 0;
2366 Объявляет — UNROLL for (uint i = 0;
2367 Операция — i < SizeLog2
2367 Фрагмент с неоднозначным синтаксисом — i++)
2369 Обновляет Coord.x операцией |= с ((Index >> (3 * i + 0)) & 0x1) << i
2370 Обновляет Coord.y операцией |= с ((Index >> (3 * i + 1)) & 0x1) << i
2371 Обновляет Coord.z операцией |= с ((Index >> (3 * i + 2)) & 0x1) << i
2374 Возвращает Coord
```

<a id="sym-918847"></a>

## ZOrder3DEncode

Shaders/Private/Common.ush, строка 2377 · function

```
uint ZOrder3DEncode(uint3 Coord,const uint SizeLog2)
```

AST с фрагментами · строки 2377–2390

```
2379 Объявляет — uint Index = 0;
2381 Объявляет — UNROLL for (uint i = 0;
2382 Операция — i < SizeLog2
2382 Фрагмент с неоднозначным синтаксисом — i++)
2384 Обновляет Index операцией |= с ((Coord.x >> i) & 0x1) << (3 * i + 0)
2385 Обновляет Index операцией |= с ((Coord.y >> i) & 0x1) << (3 * i + 1)
2386 Обновляет Index операцией |= с ((Coord.z >> i) & 0x1) << (3 * i + 2)
2389 Возвращает Index
```

<a id="sym-918848"></a>

## RoundUpToPowerOfTwo

Shaders/Private/Common.ush, строка 2392 · function

```
uint RoundUpToPowerOfTwo(uint Val)
```

AST · строки 2392–2395

```
2394 Возвращает Val > 1 ? 1u << (firstbithigh(Val - 1) + 1) : 1
```

<a id="sym-918849"></a>

## DivideAndRoundUp

Shaders/Private/Common.ush, строка 2397 · function

```
uint DivideAndRoundUp(uint Dividend,uint Divisor)
```

AST · строки 2397–2400

```
2399 Возвращает (Dividend + Divisor - 1) / Divisor
```

<a id="sym-918850"></a>

## DivideAndRoundUp

Shaders/Private/Common.ush, строка 2403 · function

```
uint DivideAndRoundUp(uint Dividend,uint Divisor,uint DivisorAsBitShift)
```

AST · строки 2403–2406

```
2405 Возвращает (Dividend + Divisor - 1) >> DivisorAsBitShift
```

<a id="sym-918851"></a>

## UNorm16ToF32

Shaders/Private/Common.ush, строка 2417 · function

```
float UNorm16ToF32(uint UNorm)
```

AST · строки 2417–2420

```
2419 Возвращает (UNorm & 0xFFFFu) / 65535.0f
```

<a id="sym-918852"></a>

## SNorm16ToF32

Shaders/Private/Common.ush, строка 2422 · function

```
float SNorm16ToF32(uint SNorm)
```

AST · строки 2422–2425

```
2424 Возвращает UNorm16ToF32(SNorm) * 2.0f - 1.0f
```

<a id="sym-918853"></a>

## ComputeZSliceFromDepth

Shaders/Private/Common.ush, строка 2427 · function

```
float ComputeZSliceFromDepth(float3 GridZParams,float SceneDepth)
```

AST · строки 2427–2430

```
2429 Возвращает log2(SceneDepth * GridZParams.x + GridZParams.y) * GridZParams.z
```

<a id="sym-918854"></a>

## ComputeNormalizedZSliceFromDepth

Shaders/Private/Common.ush, строка 2432 · function

```
float ComputeNormalizedZSliceFromDepth(float3 GridZParams,float InvGridSizeZ,float SceneDepth)
```

AST · строки 2432–2435

```
2434 Возвращает ComputeZSliceFromDepth(GridZParams, SceneDepth) * InvGridSizeZ
```

<a id="sym-918855"></a>

## ComputeDepthFromZSlice

Shaders/Private/Common.ush, строка 2437 · function

```
float ComputeDepthFromZSlice(float3 GridZParams,float ZSlice)
```

AST · строки 2437–2441

```
2439 Объявляет — float SliceDepth = (exp2(ZSlice / GridZParams.z) - GridZParams.y) / GridZParams.x;
2440 Возвращает SliceDepth
```

<a id="sym-918856"></a>

## SwapGeneric

Shaders/Private/Common.ush, строка 2478 · function

```
uint SwapGeneric(uint2)
```

Границы Ctags · строки 2478–2524

```
2517 Объявляет — float4 DeviceZ = Texture.GatherRed(GlobalBilinearClampedSampler, UV);
2519 Возвращает float4( ConvertFromDeviceZ(DeviceZ.x), ConvertFromDeviceZ(DeviceZ.y), ConvertFromDeviceZ(DeviceZ.z), ConvertFromDeviceZ(DeviceZ.w))
```

<a id="sym-918857"></a>

## GetTanHalfFieldOfView

Shaders/Private/CommonViewUniformBuffer.ush, строка 12 · function

```
float2 GetTanHalfFieldOfView()
```

AST · строки 12–15

```
14 Возвращает View.TanAndInvTanHalfFOV.xy
```

<a id="sym-918858"></a>

## GetPrevTanHalfFieldOfView

Shaders/Private/CommonViewUniformBuffer.ush, строка 17 · function

```
float2 GetPrevTanHalfFieldOfView()
```

AST · строки 17–20

```
19 Возвращает View.PrevTanAndInvTanHalfFOV.xy
```

<a id="sym-918859"></a>

## GetCotanHalfFieldOfView

Shaders/Private/CommonViewUniformBuffer.ush, строка 24 · function

```
float2 GetCotanHalfFieldOfView()
```

AST · строки 24–27

```
26 Возвращает View.TanAndInvTanHalfFOV.zw
```

<a id="sym-918860"></a>

## GetPrevCotanHalfFieldOfView

Shaders/Private/CommonViewUniformBuffer.ush, строка 31 · function

```
float2 GetPrevCotanHalfFieldOfView()
```

AST · строки 31–34

```
33 Возвращает View.PrevTanAndInvTanHalfFOV.zw
```

<a id="sym-918861"></a>

## GetPowerOfTwoModulatedFrameIndex

Shaders/Private/CommonViewUniformBuffer.ush, строка 37 · function

```
uint GetPowerOfTwoModulatedFrameIndex(uint Pow2Modulus)
```

AST · строки 37–41

```
40 Возвращает View.StateFrameIndex & uint(Pow2Modulus - 1)
```

<a id="sym-918862"></a>

## LinearizeColor

Shaders/Private/CompositeUIPixelShader.usf, строка 39 · function

```
float3 LinearizeColor(float3 EncodedColor)
```

AST · строки 39–42

```
41 Возвращает (UICompositeEOTF == 0) ? pow(EncodedColor, UICompositeEOTFGamma) : sRGBToLinear(EncodedColor)
```

<a id="sym-918863"></a>

## ComposeUIAndScene

Shaders/Private/CompositeUIPixelShader.usf, строка 44 · function

```
float3 ComposeUIAndScene(float3 SceneColor,float4 InUIColor,float InUILevel)
```

AST с фрагментами · строки 44–93

```
46 Объявляет — BRANCH if (InUIColor.a > 0.f)
49 Обновляет InUIColor.rgb операцией *= с InUILevel
51 Объявляет — BRANCH if (InUIColor.a < 1.f)
54 Вложенное определение — BRANCH
73 Операция — else { // Convert inputs to gamma blend space InUIColor.rgb = pow(saturate(InUIColor.rgb / UE_PQ_WHITE_NITS), UICompositeBlendInvGamma)
77 Записывает в SceneColor значение pow(saturate(SceneColor / UE_PQ_WHITE_NITS), UICompositeBlendInvGamma)
80 Записывает в SceneColor значение lerp(SceneColor, InUIColor.rgb, InUIColor.a)
83 Записывает в SceneColor значение pow(SceneColor, UICompositeBlendGamma) * UE_PQ_WHITE_NITS
86 Операция — else { SceneColor = InUIColor.rgb; }
```

<a id="sym-918864"></a>

## ApplyColorDeficiency

Shaders/Private/CompositeUIPixelShader.usf, строка 95 · function

```
float3 ApplyColorDeficiency(float3 Rec2020Color)
```

AST · строки 95–106

```
97 Ветка препроцессора — #if APPLY_COLOR_DEFICIENCY
98   Объявляет — const float3x3 Rec2020_2_sRGB = mul(XYZ_2_sRGB_MAT, Rec2020_2_XYZ_MAT);
99   Объявляет — const float3x3 sRGB_2_Rec2020 = mul(XYZ_2_Rec2020_MAT, sRGB_2_XYZ_MAT);
100   Объявляет — float3 SRGBColor = mul(Rec2020_2_sRGB, Rec2020Color.xyz);
101   Записывает в SRGBColor значение ColorDeficiency(SRGBColor, ColorVisionDeficiencyType, ColorVisionDeficiencySeverity, bCorrectDeficiency, bSimulateCorrectionWithDeficiency)
102   Записывает в Rec2020Color значение mul(sRGB_2_Rec2020, SRGBColor)
105 Возвращает Rec2020Color
```

<a id="sym-918865"></a>

## ComputeHDRUIColor

Shaders/Private/CompositeUIPixelShader.usf, строка 111 · function

```
float4 ComputeHDRUIColor(float2 InputUV)
```

AST · строки 111–122

```
113 Объявляет — const float3x3 sRGB_2_Rec2020 = mul(XYZ_2_Rec2020_MAT, sRGB_2_XYZ_MAT);
114 Объявляет — float4 UIColor = Texture2DSample(UITexture, UISampler, InputUV);
117 Записывает в UIColor.rgb значение (UIColor.a > 0.) ? (UIColor.rgb / UIColor.a) : 0.
119 Записывает в UIColor.rgb значение LinearizeColor(UIColor.rgb)
120 Записывает в UIColor.rgb значение mul(sRGB_2_Rec2020, UIColor.rgb) * UILuminance
121 Возвращает UIColor
```

<a id="sym-918866"></a>

## ComputeHDRSceneColor

Shaders/Private/CompositeUIPixelShader.usf, строка 124 · function

```
float3 ComputeHDRSceneColor(float3 SceneColor)
```

AST · строки 124–133

```
126 Ветка препроцессора — #if !SCRGB_ENCODING
127   Записывает в SceneColor значение ST2084ToLinear(SceneColor)
128   Ветка препроцессора — #else
129     Объявляет — const float3x3 sRGB_2_Rec2020 = mul(XYZ_2_Rec2020_MAT, sRGB_2_XYZ_MAT);
130     Записывает в SceneColor значение mul(sRGB_2_Rec2020, SceneColor) * UE_SCRGB_WHITE_NITS
132 Возвращает SceneColor
```

<a id="sym-918867"></a>

## GetShadingGroup

Shaders/Private/ComputeShaderOutputCommon.ush, строка 27 · function

```
COMPILER_ALLOW_CS_DERIVATIVES MAX_OCCUPANCY DISABLE_TARGET_OCCUPANCY_WARNING uint GetShadingGroup()
```

Возвращает результат GetRootConstant0 без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 27–27

```
27 Возвращает GetRootConstant0()
```

<a id="sym-918868"></a>

## GetShadingGroupCount

Shaders/Private/ComputeShaderOutputCommon.ush, строка 28 · function

```
uint GetShadingGroupCount()
```

Возвращает результат GetRootConstant1 без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 28–28

```
28 Возвращает GetRootConstant1()
```

<a id="sym-918869"></a>

## GetShadingBinCount

Shaders/Private/ComputeShaderOutputCommon.ush, строка 29 · function

```
uint GetShadingBinCount()
```

Возвращает результат GetRootConstant2 без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 29–29

```
29 Возвращает GetRootConstant2()
```

<a id="sym-918870"></a>

## GetQuadBinning

Shaders/Private/ComputeShaderOutputCommon.ush, строка 30 · function

```
bool GetQuadBinning()
```

AST · строки 30–30

```
30 Возвращает (GetRootConstant3() & 1u) != 0u
```

<a id="sym-918871"></a>

## GetHighPrecision

Shaders/Private/ComputeShaderOutputCommon.ush, строка 31 · function

```
bool GetHighPrecision()
```

AST · строки 31–31

```
31 Возвращает (GetRootConstant3() & 2u) != 0u
```

<a id="sym-918872"></a>

## GetShadingBinMetaOffset

Shaders/Private/ComputeShaderOutputCommon.ush, строка 34 · function

```
uint GetShadingBinMetaOffset()
```

AST · строки 34–37

```
36 Возвращает GetShadingGroupCount() * 16
```

<a id="sym-918873"></a>

## GetShadingBinDataOffset

Shaders/Private/ComputeShaderOutputCommon.ush, строка 39 · function

```
uint GetShadingBinDataOffset()
```

AST · строки 39–42

```
41 Возвращает GetShadingBinMetaOffset() + GetShadingBinCount() * NANITE_SHADING_BIN_META_BYTES
```

<a id="sym-918874"></a>

## ShadePixel

Shaders/Private/ComputeShaderOutputCommon.ush, строка 58 · function

```
FPixelShaderOut ShadePixel(const float2 SVPositionXY,uint QuadIndex,uint QuadPixelWriteMask,uint2 QuadPixelPos)
```

AST · строки 58–111

```
61 Объявляет — const bool bHighPrecision = GetHighPrecision();
63 Ветка препроцессора — #if PIXELSHADEROUTPUT_INTERPOLANTS || PIXELSHADEROUTPUT_BASEPASS
64   Ветка препроцессора — #if IS_NANITE_PASS
65     Объявляет — FNaniteFullscreenVSToPS NaniteInterpolants = (FNaniteFullscreenVSToPS)0;
66     Записывает в NaniteInterpolants.TileIndex значение QuadIndex
67     Ветка препроцессора — #else
68       Объявляет — FVertexFactoryInterpolantsVSToPS Interpolants = (FVertexFactoryInterpolantsVSToPS)0;
72 Объявляет — const float4 SvPosition = float4(SVPositionXY, 0.0f, 1.0f);
73 Объявляет — uint EyeIndex = 0;
75 Ветка препроцессора — #if IS_NANITE_PASS && (PIXELSHADEROUTPUT_INTERPOLANTS || PIXELSHADEROUTPUT_BASEPASS)
76   Объявляет — FVertexFactoryInterpolantsVSToPS Interpolants = (FVertexFactoryInterpolantsVSToPS)0;
77   Записывает в Interpolants.PixelPos значение int2(SVPositionXY)
78   Записывает в Interpolants.ViewIndex значение NaniteInterpolants.ViewIndex
80   Ветка препроцессора — #if INSTANCED_STEREO
82     Записывает в Interpolants.EyeIndex значение (SvPosition.x >= (View.ViewRectMin.x + View.ViewSizeAndInvSize.x)) ? 1 : 0
83     Вызывает StereoSetupCS(Interpolants.EyeIndex)
84     Записывает в EyeIndex значение Interpolants.EyeIndex
85     Ветка препроцессора — #else
86       Вызывает StereoSetupCS()
90 Объявляет — FPixelShaderIn PixelShaderIn = (FPixelShaderIn)0;
91 Объявляет — FPixelShaderOut PixelShaderOut = (FPixelShaderOut)0;
93 Записывает в PixelShaderIn.SvPosition значение SvPosition
96 Записывает в PixelShaderIn.bIsFrontFace значение false
98 Ветка препроцессора — #if PIXELSHADEROUTPUT_BASEPASS
99   Объявляет — FBasePassInterpolantsVSToPS BasePassInterpolants = (FBasePassInterpolantsVSToPS)0;
100   Вызывает FPixelShaderInOut_MainPS(Interpolants, BasePassInterpolants, PixelShaderIn, PixelShaderOut, EyeIndex, QuadPixelWriteMask, QuadPixelPos, true/*QuadShadingEnabled*/)
103 Ветка препроцессора — #if !SUBSTRATE_ENABLED || (SUBSTRATE_ENABLED && SUBSTRATE_GBUFFER_FORMAT == 0)
104   Если (!bHighPrecision)
106     Записывает в PixelShaderOut.MRT[3] значение float4(LinearToSrgb(PixelShaderOut.MRT[3].rgb), PixelShaderOut.MRT[3].a)
110 Возвращает PixelShaderOut
```

<a id="sym-918875"></a>

## SubstrateExport

Shaders/Private/ComputeShaderOutputCommon.ush, строка 115 · function

```
void SubstrateExport(uint2 PixelPos,FPixelShaderOut ShadedPixel,uint Index)
```

AST · строки 115–118

```
117 Записывает в ComputeShadingOutputs.OutTargets[uint3(PixelPos, Index)] значение ShadedPixel.SubstrateOutput[Index]
```

<a id="sym-918876"></a>

## SubstrateExport

Shaders/Private/ComputeShaderOutputCommon.ush, строка 120 · function

```
void SubstrateExport(uint2 PixelPos,SUBSTRATE_TOP_LAYER_TYPE TopLayerData)
```

AST · строки 120–123

```
122 Записывает в ComputeShadingOutputs.OutTopLayerTarget[PixelPos] значение TopLayerData
```

<a id="sym-918877"></a>

## ExportPixel

Shaders/Private/ComputeShaderOutputCommon.ush, строка 127 · function

```
void ExportPixel(const uint2 PixelPos,FPixelShaderOut ShadedPixel)
```

AST с фрагментами · строки 127–194

```
129 Ветка препроцессора — #if PIXELSHADEROUTPUT_COVERAGE || PIXELSHADEROUTPUT_A2C
133 Ветка препроцессора — #if OUTPUT_PIXEL_DEPTH_OFFSET
137 Ветка препроцессора — #if PIXELSHADEROUTPUT_MRT0
138   Записывает в ComputeShadingOutputs.OutTarget0[PixelPos] значение ShadedPixel.MRT[0]
141 Ветка препроцессора — #if PIXELSHADEROUTPUT_MRT1
142   Записывает в ComputeShadingOutputs.OutTarget1[PixelPos] значение ShadedPixel.MRT[1]
145 Ветка препроцессора — #if PIXELSHADEROUTPUT_MRT2
146   Записывает в ComputeShadingOutputs.OutTarget2[PixelPos] значение ShadedPixel.MRT[2]
149 Ветка препроцессора — #if PIXELSHADEROUTPUT_MRT3
150   Записывает в ComputeShadingOutputs.OutTarget3[PixelPos] значение ShadedPixel.MRT[3]
153 Ветка препроцессора — #if SUBSTRATE_OPAQUE_DEFERRED_ADAPTATIVE_GBUFFER
164   Объявляет — UNROLL for (uint LayerIt=0;
165   Операция — LayerIt<SUBSTRATE_BASE_PASS_MRT_OUTPUT_COUNT
165   Фрагмент с неоднозначным синтаксисом — ++LayerIt)
167   Вызывает SubstrateExport(PixelPos, ShadedPixel, LayerIt)
169   Вызывает SubstrateExport(PixelPos, ShadedPixel.SubstrateTopLayerData)
171   Ветка препроцессора — #else // SUBSTRATE_OPAQUE_DEFERRED_ADAPTATIVE_GBUFFER
173     Ветка препроцессора — #if PIXELSHADEROUTPUT_MRT4
174       Записывает в ComputeShadingOutputs.OutTarget4[PixelPos] значение ShadedPixel.MRT[4]
177     Ветка препроцессора — #if PIXELSHADEROUTPUT_MRT5
178       Записывает в ComputeShadingOutputs.OutTarget5[PixelPos] значение ShadedPixel.MRT[5]
181     Ветка препроцессора — #if PIXELSHADEROUTPUT_MRT6
182       Записывает в ComputeShadingOutputs.OutTarget6[PixelPos] значение ShadedPixel.MRT[6]
185     Ветка препроцессора — #if PIXELSHADEROUTPUT_MRT7
186       Записывает в ComputeShadingOutputs.OutTarget7[PixelPos] значение ShadedPixel.MRT[7]
189     Ветка препроцессора — #if NANITE_USE_ANALYTIC_SGGX && IS_NANITE_PASS && PIXELSHADEROUTPUT_BASEPASS && MATERIAL_SHADINGMODEL_TWOSIDED_FOLIAGE
190       Записывает в ComputeShadingOutputs.OutSGGX[PixelPos] значение ShadedPixel.SGGX
```

<a id="sym-918878"></a>

## ProcessPixel

Shaders/Private/ComputeShaderOutputCommon.ush, строка 198 · function

```
void ProcessPixel(uint ShadingBin,const uint2 PixelPos,const float2 SVPositionXY,uint QuadIndex,uint DispatchIndex,uint PixelWriteMask,uint HelperLaneCount)
```

AST с фрагментами · строки 198–245

```
201 Объявляет — FPixelShaderOut ShadedPixel = ShadePixel(SVPositionXY, QuadIndex, PixelWriteMask, PixelPos /*QuadPixelPos*/);
203 Ветка препроцессора — #if VIS_HELPER_LANES
204   Записывает в ShadedPixel.MRT[3].rgb значение ColorMapTurbo(float(HelperLaneCount) / 4.0f)
205   Ветка препроцессора — #elif 0
206     Записывает в ShadedPixel.MRT[3].rgb значение ColorMapTurbo(50.0)
207     Ветка препроцессора — #elif 0
209       Объявляет — float R = (DispatchIndex & 0xFFu) / 255.0f;
210       Объявляет — float G = ((DispatchIndex & 0xFF00u) >> 8u) / 255.0f;
211       Объявляет — float B = ((DispatchIndex & 0xFF0000u) >> 16u) / 255.0f;
212       Записывает в ShadedPixel.MRT[3].rgb значение float3(R, G, B)
213       Ветка препроцессора — #elif 0
214         Записывает в ShadedPixel.MRT[3].rgb значение IntToColor(ShadingBin)
215         Ветка препроцессора — #elif 0
216           Записывает в ShadedPixel.MRT[3].rgb значение IntToColor(QuadIndex)
217           Ветка препроцессора — #elif 0
218             Записывает в ShadedPixel.MRT[3].rgb значение VisualizeShadingRate(ShadingRate).rgb
222 Объявляет — BRANCH if (PixelWriteMask & 1u)
225 Вызывает ExportPixel(PixelPos, ShadedPixel)
228 Объявляет — BRANCH if (PixelWriteMask & 2u) // Copy H
231 Вызывает ExportPixel(PixelPos + uint2(1, 0), ShadedPixel)
234 Объявляет — BRANCH if (PixelWriteMask & 4u) // Copy V
237 Вызывает ExportPixel(PixelPos + uint2(0, 1), ShadedPixel)
240 Объявляет — BRANCH if (PixelWriteMask & 8u) // Copy D
243 Вызывает ExportPixel(PixelPos + uint2(1, 1), ShadedPixel)
```

<a id="sym-918879"></a>

## GetShadingBinMeta

Shaders/Private/ComputeShaderOutputCommon.ush, строка 247 · function

```
FNaniteShadingBinMeta GetShadingBinMeta(uint ShadingBin)
```

AST · строки 247–250

```
249 Возвращает NaniteShading.ShadingBinData.Load<FNaniteShadingBinMeta>(GetShadingBinMetaOffset() + ShadingBin * NANITE_SHADING_BIN_META_BYTES)
```

<a id="sym-918880"></a>

## ProcessPixel

Shaders/Private/ComputeShaderOutputCommon.ush, строка 365 · prototype

```
ProcessPixel(ShadingBin,PixelPos,SVPositionXY,ElementIndex,PixelIndex,PixelWriteMask,HelperLaneCount)
```

Реализация для этой записи пока не установлена.

<a id="sym-918881"></a>

## GetUnWrappedDispatchGroupId

Shaders/Private/ComputeShaderUtils.ush, строка 12 · function

```
uint GetUnWrappedDispatchGroupId(uint3 GroupId)
```

AST · строки 12–15

```
14 Возвращает GroupId.x + (GroupId.z * WRAPPED_GROUP_STRIDE + GroupId.y) * WRAPPED_GROUP_STRIDE
```

<a id="sym-918882"></a>

## GetUnWrappedDispatchThreadId

Shaders/Private/ComputeShaderUtils.ush, строка 21 · function

```
uint GetUnWrappedDispatchThreadId(uint3 GroupId,uint GroupThreadIndex,uint ThreadGroupSize)
```

AST · строки 21–24

```
23 Возвращает GetUnWrappedDispatchGroupId(GroupId) * ThreadGroupSize + GroupThreadIndex
```

<a id="sym-918883"></a>

## GetGroupCountWrapped

Shaders/Private/ComputeShaderUtils.ush, строка 32 · function

```
uint3 GetGroupCountWrapped(const uint TargetGroupCount,uint2 DimensionLimit)
```

AST · строки 32–49

```
34 Объявляет — uint3 GroupCount = uint3(TargetGroupCount, 1, 1);
36 Если (GroupCount.x > DimensionLimit.x)
38   Записывает в GroupCount.y значение (GroupCount.x + WRAPPED_GROUP_STRIDE - 1u) / WRAPPED_GROUP_STRIDE
39   Записывает в GroupCount.x значение WRAPPED_GROUP_STRIDE
42 Если (GroupCount.y > DimensionLimit.y)
44   Записывает в GroupCount.z значение (GroupCount.y + WRAPPED_GROUP_STRIDE - 1u) / WRAPPED_GROUP_STRIDE
45   Записывает в GroupCount.y значение WRAPPED_GROUP_STRIDE
48 Возвращает GroupCount
```

<a id="sym-918884"></a>

## CopyCubeDepthGS

Shaders/Private/CopyShadowMaps.usf, строка 33 · function

```
[maxvertexcount (18)]void CopyCubeDepthGS(triangle FScreenVertexOutput Input[3],inout TriangleStream<FCubeCopyGSToPS> OutStream)
```

AST с фрагментами · строки 33–51

```
35 Объявляет — UNROLL // Clone the triangle to each face for (uint CubeFaceIndex = 0;
37 Операция — CubeFaceIndex < 6
37 Фрагмент с неоднозначным синтаксисом — CubeFaceIndex++)
39 Объявляет — FCubeCopyGSToPS Output;
40 Записывает в Output.RTIndex значение CubeFaceIndex
41 Записывает в Output.FaceIndex значение CubeFaceIndex
43 Объявляет — UNROLL for (uint VertexIndex = 0;
44 Операция — VertexIndex < 3
44 Фрагмент с неоднозначным синтаксисом — VertexIndex++)
46 Записывает в Output.Vertex значение Input[VertexIndex]
47 Вызывает OutStream.Append(Output)
49 Вызывает OutStream.RestartStrip()
```

<a id="sym-918885"></a>

## GetCubemapVector

Shaders/Private/CopyShadowMaps.usf, строка 53 · function

```
float3 GetCubemapVector(float2 ScaledUVs,uint CubeFace)
```

AST · строки 53–83

```
55 Объявляет — float3 CubeCoordinates;
57 Если (CubeFace == 0)
59   Записывает в CubeCoordinates значение float3(1, -ScaledUVs.y, -ScaledUVs.x)
61 Иначе
61   Если (CubeFace == 1)
63     Записывает в CubeCoordinates значение float3(-1, -ScaledUVs.y, ScaledUVs.x)
65   Иначе
65     Если (CubeFace == 2)
67       Записывает в CubeCoordinates значение float3(ScaledUVs.x, 1, ScaledUVs.y)
69     Иначе
69       Если (CubeFace == 3)
71         Записывает в CubeCoordinates значение float3(ScaledUVs.x, -1, -ScaledUVs.y)
73       Иначе
73         Если (CubeFace == 4)
75           Записывает в CubeCoordinates значение float3(ScaledUVs.x, -ScaledUVs.y, 1)
77         Иначе
79           Записывает в CubeCoordinates значение float3(-ScaledUVs.x, -ScaledUVs.y, -1)
82 Возвращает CubeCoordinates
```

<a id="sym-918886"></a>

## ComputeCubemapMipFromRoughness

Shaders/Private/CubemapCommon.ush, строка 19 · function

```
half ComputeCubemapMipFromRoughness(half Roughness,half MipCount)
```

AST · строки 19–24

```
22 Объявляет — half Level = 3 - 1.15 * log2( Roughness );
23 Возвращает MipCount - 1 - Level
```

<a id="sym-918887"></a>

## ComputeAmbientCubemapAvgColor

Shaders/Private/CubemapCommon.ush, строка 27 · function

```
float3 ComputeAmbientCubemapAvgColor()
```

AST · строки 27–30

```
29 Возвращает TextureCubeSampleLevel(AmbientCubemap, AmbientCubemapSampler, float3(0, 0, 0), 20.0f).rgb * AmbientCubemapColor.rgb
```

<a id="sym-918888"></a>

## GetDBufferTargetMask

Shaders/Private/DBufferDecalShared.ush, строка 53 · function

```
uint GetDBufferTargetMask(uint2 PixelPos)
```

AST · строки 53–71

```
55 Ветка препроцессора — #if USE_DBUFFER && ENABLE_DBUFFER_TEXTURES && !RAYHITGROUPSHADER && !LUMEN_CARD_CAPTURE
57   Ветка препроцессора — # if PLATFORM_SUPPORTS_RENDERTARGET_WRITE_MASK
58     Возвращает DecodeRTWriteMask(PixelPos, OpaqueBasePassDBufferRenderMask, 3)
59     Ветка препроцессора — # elif PLATFORM_SUPPORTS_PER_PIXEL_DBUFFER_MASK
60       Объявляет — uint Mask = OpaqueBasePassDBufferRenderMask.Load(uint3(PixelPos, 0));
61       Возвращает Mask > 0 ? 0x07 : 0x00
62       Ветка препроцессора — # else
63         Возвращает 0x07
66   Ветка препроцессора — #elif USE_DBUFFER && RAYHITGROUPSHADER
67     Возвращает 0x07
68     Ветка препроцессора — #else
69       Возвращает 0
```

<a id="sym-918889"></a>

## ConvertFromMetalness

Shaders/Private/DBufferDecalShared.ush, строка 76 · function

```
void ConvertFromMetalness(in float3 BaseColor,in float Specular,in float Metallic,inout float3 DiffuseAlbedo,inout float3 F0)
```

AST · строки 76–85

```
83 Записывает в DiffuseAlbedo значение lerp(BaseColor, 0, Metallic)
84 Записывает в F0 значение lerp(DielectricSpecularToF0(Specular), BaseColor, Metallic)
```

<a id="sym-918890"></a>

## ConvertToMetalness

Shaders/Private/DBufferDecalShared.ush, строка 87 · function

```
void ConvertToMetalness(in float3 DiffuseAlbedo,in float3 F0,inout float3 BaseColor,inout float Specular,inout float Metallic)
```

AST · строки 87–97

```
94 Записывает в Metallic значение F0RGBToMetallic(F0)
95 Записывает в Specular значение F0RGBToDielectricSpecular(F0)
96 Записывает в BaseColor значение lerp(DiffuseAlbedo, F0, Metallic)
```

<a id="sym-918891"></a>

## SubstrateGetDBufferData

Shaders/Private/DBufferDecalShared.ush, строка 100 · function

```
FSubstrateDBuffer SubstrateGetDBufferData(float2 BufferUV,uint RTMaskBit,uint EyeIndex)
```

AST с фрагментами · строки 100–125

```
105 Объявляет — float4 DBufferA = float4(0.0, 0.0, 0.0, 1.0);
106 Объявляет — float4 DBufferB = float4(128.0f / 255.0f, 128.f / 255.5f, 128.f / 255.5f, 1.0);
107 Объявляет — float4 DBufferC = float4(0.0, 0.0, 0.0, 1.0);
109 Ветка препроцессора — #if USE_DBUFFER && ENABLE_DBUFFER_TEXTURES && !RAYHITGROUPSHADER && !LUMEN_CARD_CAPTURE
110   Объявляет — BRANCH if (RTMaskBit & 0x1)
111   Записывает в DBufferA значение Texture2DSampleLevel(OpaqueBasePassDBufferATexture, OpaqueBasePassDBufferATextureSampler, BufferUV, 0)
112   Объявляет — BRANCH if (RTMaskBit & 0x2)
113   Записывает в DBufferB значение Texture2DSampleLevel(OpaqueBasePassDBufferBTexture, OpaqueBasePassDBufferBTextureSampler, BufferUV, 0)
114   Объявляет — BRANCH if (RTMaskBit & 0x4)
115   Записывает в DBufferC значение Texture2DSampleLevel(OpaqueBasePassDBufferCTexture, OpaqueBasePassDBufferCTextureSampler, BufferUV, 0)
116   Ветка препроцессора — #elif USE_DBUFFER && RAYHITGROUPSHADER
117     Объявляет — BRANCH if (RTMaskBit & 0x1)
118     Записывает в DBufferA значение CurrentPayloadDBufferA
119     Объявляет — BRANCH // SubstrateUnpackDBuffer expects DBufferB to have a specific scale and bias if (RTMaskBit & 0x2)
120     Записывает в DBufferB значение float4(CurrentPayloadDBufferB.rgb * 0.5f + 128.0f / 255.0f, CurrentPayloadDBufferB.a)
121     Объявляет — BRANCH if (RTMaskBit & 0x4)
122     Записывает в DBufferC значение CurrentPayloadDBufferC
124 Возвращает SubstrateUnpackDBuffer(DBufferA, DBufferB, DBufferC)
```

<a id="sym-918892"></a>

## SubstrateGetDBufferData

Shaders/Private/DBufferDecalShared.ush, строка 127 · function

```
FSubstrateDBuffer SubstrateGetDBufferData(float2 BufferUV,uint RTMaskBit)
```

Возвращает результат SubstrateGetDBufferData с аргументами BufferUV, RTMaskBit, 0 /*EyeIndex*/. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 127–130

```
129 Возвращает SubstrateGetDBufferData(BufferUV, RTMaskBit, 0 /*EyeIndex*/)
```

<a id="sym-918893"></a>

## ApplyDBufferData

Shaders/Private/DBufferDecalShared.ush, строка 149 · function

```
void ApplyDBufferData(in FSubstrateDBuffer SubstrateDBufferData,inout FSubstratePixelHeader SubstratePixelHeader,inout FSubstrateData SubstrateData)
```

AST с фрагментами · строки 149–371

```
154 Ветка препроцессора — #if SUBSTRATE_DBUFFER_RESPONSE_NORMAL && SUBSTRATE_INLINE_SHADING
155   Если (any(SubstrateDBufferData.WorldNormal != 0.0) || SubstrateDBufferData.OneMinusCoverage_WorldNormal < 1.0)
157     Объявляет — UNROLL for (uint i = 0;
158     Операция — i < SubstratePixelHeader.SharedLocalBases.Count
158     Фрагмент с неоднозначным синтаксисом — ++i)
168     Записывает в SubstratePixelHeader.SharedLocalBases.Normals[i] значение normalize(SubstratePixelHeader.SharedLocalBases.Normals[i] * SubstrateDBufferData.OneMinusCoverage_WorldNormal + SubstrateDBufferData.WorldNormal)
177 Объявляет — const bool bAffectDiffuse = any(SubstrateDBufferData.BaseColor > 0) || SubstrateDBufferData.OneMinusCoverage_BaseColor < 1.0;
178 Объявляет — const bool bAffectF0Rough = any(SubstrateDBufferData.Metallic > 0) || any(SubstrateDBufferData.Specular > 0) || any(SubstrateDBufferData.Roughness > 0) || SubstrateDBufferData.OneMinusCoverage_Roughness < 1.0;
179 Если (!bAffectDiffuse && !bAffectF0Rough)
181   Завершает вызов без значения
185 Вложенное определение — Substrate_for_unroll(int BSDFIdx = 0, BSDFIdx < SubstratePixelHeader.SubstrateTree.BSDFCount, ++BSDFIdx)
```

<a id="sym-918894"></a>

## EncodeDBufferData

Shaders/Private/DBufferDecalShared.ush, строка 400 · function

```
void EncodeDBufferData(FGBufferData GBufferData,float3 MultiOpacity,out float4 DBufferA,out float4 DBufferB,out float4 DBufferC)
```

AST · строки 400–413

```
406 Записывает в DBufferA значение float4(GBufferData.BaseColor, MultiOpacity.x)
409 Записывает в DBufferB значение float4(GBufferData.WorldNormal * 0.5f + 128.0f/255.0f, MultiOpacity.y)
412 Записывает в DBufferC значение float4(GBufferData.Metallic, GBufferData.Specular, GBufferData.Roughness, MultiOpacity.z)
```

<a id="sym-918895"></a>

## DecodeDBufferData

Shaders/Private/DBufferDecalShared.ush, строка 416 · function

```
FDBufferData DecodeDBufferData(float4 DBufferA,float4 DBufferB,float4 DBufferC)
```

AST · строки 416–438

```
421 Объявляет — FDBufferData ret;
424 Записывает в ret.PreMulColor значение DBufferA.rgb
425 Записывает в ret.ColorOpacity значение DBufferA.a
428 Записывает в ret.PreMulWorldNormal значение DBufferB.rgb * 2 - (256.0 / 255.0)
429 Записывает в ret.NormalOpacity значение DBufferB.a
432 Записывает в ret.PreMulMetallic значение DBufferC.r
433 Записывает в ret.PreMulSpecular значение DBufferC.g
434 Записывает в ret.PreMulRoughness значение DBufferC.b
435 Записывает в ret.RoughnessOpacity значение DBufferC.a
437 Возвращает ret
```

<a id="sym-918896"></a>

## GetDBufferData

Shaders/Private/DBufferDecalShared.ush, строка 441 · function

```
FDBufferData GetDBufferData(float2 BufferUV,uint RTMaskBit,uint EyeIndex)
```

AST с фрагментами · строки 441–500

```
444 Объявляет — float4 DBufferA = float4(0.0, 0.0, 0.0, 1.0);
445 Объявляет — float4 DBufferB = float4(128.0f / 255.0f, 128.f / 255.5f, 128.f / 255.5f, 1.0);
446 Объявляет — float4 DBufferC = float4(0.0, 0.0, 0.0, 1.0);
448 Ветка препроцессора — #if USE_DBUFFER && ENABLE_DBUFFER_TEXTURES && !RAYHITGROUPSHADER && !LUMEN_CARD_CAPTURE
449   Объявляет — BRANCH if (RTMaskBit & 0x1)
452   Ветка препроцессора — #if MOBILE_MULTI_VIEW && SHADING_PATH_MOBILE
453     Записывает в DBufferA значение Texture2DArraySampleLevel(OpaqueBasePassDBufferATextureArray, OpaqueBasePassDBufferATextureSampler, float3(BufferUV.xy, EyeIndex), 0)
454     Ветка препроцессора — #else
455       Записывает в DBufferA значение Texture2DSampleLevel(OpaqueBasePassDBufferATexture, OpaqueBasePassDBufferATextureSampler, BufferUV, 0)
459   Объявляет — BRANCH if (RTMaskBit & 0x2)
462   Ветка препроцессора — #if MOBILE_MULTI_VIEW && SHADING_PATH_MOBILE
463     Записывает в DBufferB значение Texture2DArraySampleLevel(OpaqueBasePassDBufferBTextureArray, OpaqueBasePassDBufferBTextureSampler, float3(BufferUV.xy, EyeIndex), 0)
464     Ветка препроцессора — #else
465       Записывает в DBufferB значение Texture2DSampleLevel(OpaqueBasePassDBufferBTexture, OpaqueBasePassDBufferBTextureSampler, BufferUV, 0)
469   Объявляет — BRANCH if (RTMaskBit & 0x4)
472   Ветка препроцессора — #if MOBILE_MULTI_VIEW && SHADING_PATH_MOBILE
473     Записывает в DBufferC значение Texture2DArraySampleLevel(OpaqueBasePassDBufferCTextureArray, OpaqueBasePassDBufferCTextureSampler, float3(BufferUV.xy, EyeIndex), 0)
474     Ветка препроцессора — #else
475       Записывает в DBufferC значение Texture2DSampleLevel(OpaqueBasePassDBufferCTexture, OpaqueBasePassDBufferCTextureSampler, BufferUV, 0)
478   Ветка препроцессора — #elif USE_DBUFFER && RAYHITGROUPSHADER
479     Объявляет — BRANCH if (RTMaskBit & 0x1)
482     Записывает в DBufferA значение CurrentPayloadDBufferA
485     Объявляет — BRANCH if (RTMaskBit & 0x2)
489     Записывает в DBufferB значение float4(CurrentPayloadDBufferB.rgb * 0.5f + 128.0f / 255.0f, CurrentPayloadDBufferB.a)
492     Объявляет — BRANCH if (RTMaskBit & 0x4)
495     Записывает в DBufferC значение CurrentPayloadDBufferC
499 Возвращает DecodeDBufferData(DBufferA, DBufferB, DBufferC)
```

<a id="sym-918897"></a>

## GetDBufferData

Shaders/Private/DBufferDecalShared.ush, строка 502 · function

```
FDBufferData GetDBufferData(float2 BufferUV,uint RTMaskBit)
```

Возвращает результат GetDBufferData с аргументами BufferUV, RTMaskBit, 0. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 502–505

```
504 Возвращает GetDBufferData(BufferUV, RTMaskBit, 0)
```

<a id="sym-918898"></a>

## ApplyDBufferData

Shaders/Private/DBufferDecalShared.ush, строка 508 · function

```
void ApplyDBufferData(FDBufferData DBufferData,inout float3 WorldNormal,inout float3 SubsurfaceColor,inout float Roughness,inout float3 BaseColor,inout float Metallic,inout float Specular)
```

AST · строки 508–527

```
512 Ветка препроцессора — #if (MATERIALDECALRESPONSEMASK & 0x1)
513   Записывает в BaseColor значение BaseColor * DBufferData.ColorOpacity + DBufferData.PreMulColor
514   Обновляет SubsurfaceColor операцией *= с DBufferData.ColorOpacity
517 Ветка препроцессора — #if (MATERIALDECALRESPONSEMASK & 0x2)
519   Записывает в WorldNormal значение normalize(WorldNormal * DBufferData.NormalOpacity + DBufferData.PreMulWorldNormal)
522 Ветка препроцессора — #if (MATERIALDECALRESPONSEMASK & 0x4)
523   Записывает в Roughness значение Roughness * DBufferData.RoughnessOpacity + DBufferData.PreMulRoughness
524   Записывает в Metallic значение Metallic * DBufferData.RoughnessOpacity + DBufferData.PreMulMetallic
525   Записывает в Specular значение Specular * DBufferData.RoughnessOpacity + DBufferData.PreMulSpecular
```

<a id="sym-918899"></a>

## DeferredDecalPostProcessVelocityLookup

Shaders/Private/DBufferNormalReprojection.ush, строка 16 · function

```
float2 DeferredDecalPostProcessVelocityLookup(float Depth,float2 UV,float4 EncodedVelocity)
```

AST · строки 16–32

```
18 Объявляет — float2 Velocity;
19 Если ( EncodedVelocity.x > 0.0 )
21   Записывает в Velocity значение DecodeVelocityFromTexture(EncodedVelocity).xy
23 Иначе
25   Объявляет — float4 ThisClip = float4( UV, Depth, 1 );
26   Объявляет — float4 PrevClip = mul( ThisClip, View.ClipToPrevClip );
27   Объявляет — float2 PrevScreen = PrevClip.xy / PrevClip.w;
28   Записывает в Velocity значение UV - PrevScreen
31 Возвращает Velocity
```

<a id="sym-918900"></a>

## TakeSmallerAbsDelta

Shaders/Private/DBufferNormalReprojection.ush, строка 35 · function

```
float TakeSmallerAbsDelta(float left,float mid,float right)
```

AST · строки 35–41

```
37 Объявляет — float a = mid - left;
38 Объявляет — float b = right - mid;
40 Возвращает (abs(a) < abs(b)) ? a : b
```

<a id="sym-918901"></a>

## ReconstructNormalFromDepthBuffer

Shaders/Private/DBufferNormalReprojection.ush, строка 45 · function

```
float3 ReconstructNormalFromDepthBuffer(int2 BaseCoord)
```

AST · строки 45–66

```
48 Объявляет — float DeviceZ = SceneTexturesStruct.SceneDepthTexture.Load(int3(BaseCoord + int2(0, 0),0)).x;
49 Объявляет — float DeviceZLeft = SceneTexturesStruct.SceneDepthTexture.Load(int3(BaseCoord + int2(-1, 0), 0)).x;
50 Объявляет — float DeviceZTop = SceneTexturesStruct.SceneDepthTexture.Load(int3(BaseCoord + int2(0, -1), 0)).x;
51 Объявляет — float DeviceZRight = SceneTexturesStruct.SceneDepthTexture.Load(int3(BaseCoord + int2(1, 0), 0)).x;
52 Объявляет — float DeviceZBottom = SceneTexturesStruct.SceneDepthTexture.Load(int3(BaseCoord + int2(0, 1), 0)).x;
55 Объявляет — float DeviceZDdx = TakeSmallerAbsDelta(DeviceZLeft, DeviceZ, DeviceZRight);
56 Объявляет — float DeviceZDdy = TakeSmallerAbsDelta(DeviceZTop, DeviceZ, DeviceZBottom);
58 Объявляет — float2 SvPosition = float2(BaseCoord) + float2(.5f, .5f);
61 Объявляет — float3 Mid = SvPositionToTranslatedWorld(float4(SvPosition.xy + float2(0, 0), DeviceZ, 1));
62 Объявляет — float3 Right = SvPositionToTranslatedWorld(float4(SvPosition.xy + float2(1, 0), DeviceZ + DeviceZDdx, 1)) - Mid;
63 Объявляет — float3 Down = SvPositionToTranslatedWorld(float4(SvPosition.xy + float2(0, 1), DeviceZ + DeviceZDdy, 1)) - Mid;
65 Возвращает normalize(cross(Right, Down))
```

<a id="sym-918902"></a>

## GetDBufferReprojectedWorldNormal

Shaders/Private/DBufferNormalReprojection.ush, строка 68 · function

```
float4 GetDBufferReprojectedWorldNormal(float2 UV)
```

AST · строки 68–123

```
70 Объявляет — int2 BaseCoord = (int2)trunc(UV * View.BufferSizeAndInvSize.xy);
73 Ветка препроцессора — #if SUBSTRATE_ENABLED && SUBSTRATE_GBUFFER_FORMAT == 1 && SUBSTRATE_USE_DBUFFER_PASS
74   Объявляет — float3 N = SubstrateUnpackTopLayerData(SubstrateStruct.TopLayerTexture.Load(int3(BaseCoord, 0))).WorldNormal;
75   Ветка препроцессора — #elif SUBSTRATE_ENABLED && SUBSTRATE_GBUFFER_FORMAT == 0 && SUBSTRATE_USE_DBUFFER_PASS
76     Объявляет — float3 N = GetGBufferDataUint(BaseCoord).WorldNormal;
77     Ветка препроцессора — #else
78       Объявляет — float DeviceZ = SceneTexturesStruct.SceneDepthTexture.Load(int3(BaseCoord,0)).x;
81       Объявляет — float4 EncodedVelocity = SceneTexturesStruct.GBufferVelocityTexture.Load(int3(BaseCoord,0));
82       Объявляет — float3 FacetedNorm = ReconstructNormalFromDepthBuffer(BaseCoord);
84       Объявляет — float3 N = FacetedNorm;
86       Если (DeferredDecal.NormalReprojectionEnabled)
89         Объявляет — float2 ViewportUV = (UV*2.0f - 1.0f) * float2(1.0f,-1.0f);
91         Объявляет — float2 Velocity = DeferredDecalPostProcessVelocityLookup(DeviceZ, ViewportUV, EncodedVelocity);
93         Объявляет — float4 ThisClip = float4(ViewportUV, DeviceZ, 1);
94         Объявляет — float4 PrevClip = mul( ThisClip, View.ClipToPrevClip );
95         Объявляет — float2 PrevScreen = PrevClip.xy / PrevClip.w;
99         Объявляет — float2 ReprojUV = ((UV - Velocity*float2(1,-1)*.5f));
101         Объявляет — bool bIsEdgeOcclusion = ReprojUV.x < 0 || ReprojUV.y < 0 || ReprojUV.x >= 1.0f || ReprojUV.y >= 1.0f;
107         Объявляет — float3 ReprojNormTex = Texture2DSampleLevel(DeferredDecal.PreviousFrameNormal, GlobalBilinearClampedSampler, ReprojUV, 0.0f).rgb;
109         Объявляет — float3 ReprojNorm = normalize(ReprojNormTex * 2.0f - 1.0f);
111         Объявляет — float DotFacet = saturate(dot(ReprojNorm,FacetedNorm));
113         Объявляет — float Influence = saturate((DotFacet - DeferredDecal.NormalReprojectionThresholdLow) * DeferredDecal.NormalReprojectionThresholdScaleHelper);
114         Если (bIsEdgeOcclusion)
116           Записывает в Influence значение 0.0f
118         Записывает в N значение normalize(lerp(FacetedNorm,ReprojNorm,Influence))
122 Возвращает float4(N,1.0f)
```

<a id="sym-918903"></a>

## GetDBufferReprojectedWorldNormal

Shaders/Private/DBufferNormalReprojection.ush, строка 127 · function

```
float4 GetDBufferReprojectedWorldNormal(float2 UV)
```

Возвращает результат float4 с аргументами 0, 0, 1, 1. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 127–131

```
130 Возвращает float4(0, 0, 1, 1)
```

<a id="sym-918904"></a>

## FSubstratePixelHeader::PreUpdateAllBSDFWithBottomUpOperatorVisit

Shaders/Private/DebugProbes.usf, строка 23 · function

```
void FSubstratePixelHeader::PreUpdateAllBSDFWithBottomUpOperatorVisit(float3 V)
```

AST · строки 23–23

```
23 Пустое тело функции.
```

<a id="sym-918905"></a>

## FSubstratePixelHeader::UpdateAllBSDFsOperatorCoverageTransmittance

Shaders/Private/DebugProbes.usf, строка 24 · function

```
void FSubstratePixelHeader::UpdateAllBSDFsOperatorCoverageTransmittance(FSubstrateIntegrationSettings Settings,float3 V)
```

AST · строки 24–24

```
24 Пустое тело функции.
```

<a id="sym-918906"></a>

## FSubstratePixelHeader::UpdateAllOperatorsCoverageTransmittance

Shaders/Private/DebugProbes.usf, строка 25 · function

```
void FSubstratePixelHeader::UpdateAllOperatorsCoverageTransmittance()
```

AST · строки 25–25

```
25 Пустое тело функции.
```

<a id="sym-918907"></a>

## FSubstratePixelHeader::UpdateAllBSDFWithBottomUpOperatorVisit

Shaders/Private/DebugProbes.usf, строка 26 · function

```
void FSubstratePixelHeader::UpdateAllBSDFWithBottomUpOperatorVisit()
```

AST · строки 26–26

```
26 Пустое тело функции.
```

<a id="sym-918908"></a>

## FSubstratePixelHeader::PreUpdateAllBSDFWithBottomUpOperatorVisit_FullySimplified

Shaders/Private/DebugProbes.usf, строка 27 · function

```
void FSubstratePixelHeader::PreUpdateAllBSDFWithBottomUpOperatorVisit_FullySimplified(float3 V)
```

AST · строки 27–27

```
27 Пустое тело функции.
```

<a id="sym-918909"></a>

## FSubstratePixelHeader::UpdateAllBSDFsOperatorCoverageTransmittance_FullySimplified

Shaders/Private/DebugProbes.usf, строка 28 · function

```
void FSubstratePixelHeader::UpdateAllBSDFsOperatorCoverageTransmittance_FullySimplified(FSubstrateIntegrationSettings Settings,float3 V)
```

AST · строки 28–28

```
28 Пустое тело функции.
```

<a id="sym-918910"></a>

## FSubstratePixelHeader::UpdateAllOperatorsCoverageTransmittance_FullySimplified

Shaders/Private/DebugProbes.usf, строка 29 · function

```
void FSubstratePixelHeader::UpdateAllOperatorsCoverageTransmittance_FullySimplified()
```

AST · строки 29–29

```
29 Пустое тело функции.
```

<a id="sym-918911"></a>

## FSubstratePixelHeader::UpdateAllBSDFWithBottomUpOperatorVisit_FullySimplified

Shaders/Private/DebugProbes.usf, строка 30 · function

```
void FSubstratePixelHeader::UpdateAllBSDFWithBottomUpOperatorVisit_FullySimplified()
```

AST · строки 30–30

```
30 Пустое тело функции.
```

<a id="sym-918912"></a>

## DebugSphereIntersection

Shaders/Private/DebugProbes.usf, строка 49 · function

```
void DebugSphereIntersection(float3 RayOrig,float3 RayDir,float3 SphereCenter,float SphereRadius,int NewProbeMode,in bool bNewProbeAttachedToCamera,inout int ProbeMode,inout float RayT,inout float3 WorlPosition,inout float3 Normal,inout bool bProbeAttachedToCamera)
```

AST · строки 49–72

```
53 Объявляет — float2 RayTs = RayIntersectSphere(RayOrig, RayDir, float4(SphereCenter, SphereRadius));
54 Объявляет — float NewRayT = max(0.0f, min(RayTs.x, RayTs.y));
56 Если (NewRayT > 0.0f && (NewRayT < RayT || RayT==-1.0f))
58   Записывает в RayT значение NewRayT
59   Записывает в ProbeMode значение NewProbeMode
60   Записывает в WorlPosition значение RayOrig + RayDir * RayT
61   Записывает в Normal значение normalize(WorlPosition - SphereCenter)
62   Записывает в bProbeAttachedToCamera значение bNewProbeAttachedToCamera
64   Если (ProbeMode == PROBE_MODE_BOTH)
66     Объявляет — bool bOn = Normal.z > 0.0f;
67     Записывает в bOn значение Normal.y > 0.0f ? !bOn : bOn
68     Записывает в bOn значение Normal.x > 0.0f ? !bOn : bOn
69     Записывает в ProbeMode значение bOn ? PROBE_MODE_SPECULAR : PROBE_MODE_DIFFUSE
```

<a id="sym-918913"></a>

## WriteOutMaterial

Shaders/Private/DebugProbes.usf, строка 75 · function

```
void WriteOutMaterial(in uint2 PixelCoord,in float3 RayDir,in float PerObjectGBufferData,in float SelectiveOutputMask,in float3 BaseColor,in float Metallic,in float Specular,in float Roughness,in float IndirectIrradianceAndAO,in float3 Normal,inout float4 OutGBufferA,inout uint SubstrateMat0,inout uint SubstrateMat1,inout uint SubstrateMat2,inout SUBSTRATE_TOP_LAYER_TYPE SubstrateTopLayerData,inout uint OutGBufferE)
```

AST · строки 75–205

```
103 Ветка препроцессора — #if SUBSTRATE_GBUFFER_FORMAT==1
105   Ветка препроцессора — #if SUBSTRATE_BASE_PASS_MRT_OUTPUT_COUNT!=3
106     Операция — #error Please update debug probe MRT code.
109   Объявляет — FSubstratePixelHeader SubstratePixelHeader = InitialiseSubstratePixelHeader();
110   Записывает в SubstratePixelHeader.SubstrateTree значение GetInitialisedSubstrateTree()
111   Записывает в SubstratePixelHeader.IrradianceAO значение InitIrradianceAndOcclusion()
112   Записывает в SubstratePixelHeader.IrradianceAO.MaterialAO значение 1.0f - IndirectIrradianceAndAO
113   Вызывает SubstratePixelHeader.SetCastContactShadow(0)
115   Объявляет — uint SharedLocalBasisIndex = 0;
116   Объявляет — const float3 NormalizedNormal = normalize(Normal);
117   Записывает в SubstratePixelHeader.SharedLocalBases.Normals[SharedLocalBasisIndex] значение NormalizedNormal
118   Записывает в SubstratePixelHeader.SharedLocalBases.Count значение 1
120   Объявляет — FSubstratePixelFootprint PixelFootprint = (FSubstratePixelFootprint)0;
121   Объявляет — FSubstrateData SubstrateSlabData = GetSubstrateSlabBSDF( /**FSubstratePixelFootprint PixelFootprint */PixelFootprint, /*float3 Normal */NormalizedNormal, /*float3 DiffuseAlbedo */ComputeDiffuseAlbedo(BaseColor, Metallic), /*float3 F0 */ComputeF0(Specular, BaseColor, Metallic), /*float3 F90 */1.0f, /*float Roughness */Roughness, /*float Anisotropy */0.0f, /*uint SSSProfileID */0, /*bool bSupportDefaultSSSProfile */false, /*float3 SSSMFP */0.0f, /*float SSSMFPScale */0.0f, /*float SSSPhaseAniso */0.0f, /*float SSSType */SSS_TYPE_NONE, /*float3 Emissive */0.0f, /*float SecondRoughness */0.0f, /*float SecondRoughnessWeight */0.0f, /*float SecondRoughnessAsSimpleClearCoat*/0.0f, /*float ClearCoatUseSecondNormal */0.0f, /*float3 ClearCoatBottomNormal */0.0f.xxx, /*float FuzzAmount */0.0f, /*float3 FuzzColor */0.0f, /*float FuzzRoughness */0.0f, /*float GlintValue */1.0f, /*float GlintUV */0.0f.xx, /*float SpecularProfile */0.0f, /*float Thickness */1.0f, /*bool bIsThinSurface */false, /*bool bIsAtTheBottomOfTopology */false, /*uint SharedLocalBasisIndex */SharedLocalBasisIndex, /*inout uint SharedLocalBasisTypes */SubstratePixelHeader.SharedLocalBases.Types);
153   Объявляет — FSubstrateData SubstrateData = SubstratePixelHeader.SubstrateTree.PromoteParameterBlendedBSDFToOperator(SubstrateSlabData, /*int OperatorIndex*/0, /*int BSDFIndex*/0, /*int LayerDepth*/0, /*int bIsBottom*/1);
154   Записывает в SubstratePixelHeader.SubstrateTree.BSDFs[0].LuminanceWeightV значение 1.0f
155   Записывает в SubstratePixelHeader.SubstrateTree.BSDFs[0].TransmittanceAboveAlongN значение 1.0f
156   Записывает в SubstratePixelHeader.SubstrateTree.BSDFs[0].TopLayerDataWeight значение 1.0f
158   Объявляет — FSubstrateSubsurfaceData SSSData = (FSubstrateSubsurfaceData)0;
159   Объявляет — FSubstrateTopLayerData TopLayerData = (FSubstrateTopLayerData)0;
160   Объявляет — FSubstrateOpaqueRoughRefractionData OpaqueRoughRefractionData = (FSubstrateOpaqueRoughRefractionData)0;
162   Объявляет — float3 EmissiveLuminance = 0.0f;
163   Объявляет — bool bSubstrateSubsurfaceEnable = false;
164   Объявляет — const float Dither = 0.0f;
165   Объявляет — const FSubstrateIntegrationSettings Settings = InitSubstrateIntegrationSettings(false /*bForceFullyRough*/, bRoughDiffuse, 0/*PeelLayersAboveDepth*/, false/*bRoughnessTracking*/);
167   Объявляет — FSubstrateAddressing SubstrateAddressing = GetSubstratePixelDataByteOffset(PixelCoord, uint2(ResolvedView.BufferSizeAndInvSize.xy), MaxBytesPerPixel);
168   Объявляет — FRWSubstrateMaterialContainer RWSubstrateMaterialContainer = InitialiseRWSubstrateMaterialContainer(MaterialTextureArrayUAV, 1/*QuadPixelWriteMask*/, PixelCoord);
169   Вызывает PackSubstrateOut( RWSubstrateMaterialContainer, MaterialTextureArrayUAV, Dither, Settings, SubstrateAddressing, SubstratePixelHeader, SubstrateData, -RayDir, NormalizedNormal, bSubstrateSubsurfaceEnable, EmissiveLuminance, SSSData, TopLayerData, OpaqueRoughRefractionData)
179   Записывает в OutGBufferA значение 0
180   Записывает в SubstrateMat0 значение RWSubstrateMaterialContainer.MaterialRenderTargets[0]
181   Записывает в SubstrateMat1 значение RWSubstrateMaterialContainer.MaterialRenderTargets[1]
182   Записывает в SubstrateMat2 значение RWSubstrateMaterialContainer.MaterialRenderTargets[2]
183   Записывает в SubstrateTopLayerData значение SubstratePackTopLayerData(TopLayerData)
184   Записывает в OutGBufferE значение 0
186   Ветка препроцессора — #else // SUBSTRATE_ENABLED
190     Записывает в OutGBufferA значение float4( EncodeNormal(Normal), PerObjectGBufferData)
194     Записывает в OutGBufferB значение float4( Metallic, Specular, Roughness, EncodeShadingModelIdAndSelectiveOutputMask(SHADINGMODELID_DEFAULT_LIT, SelectiveOutputMask))
200     Записывает в OutGBufferC значение float4(BaseColor, IndirectIrradianceAndAO)
201     Записывает в OutGBufferD значение float4(0.0f, 0.0f, 0.0f, 0.0f)
202     Записывает в OutGBufferE значение float4(1.0f, 1.0f, 1.0f, 1.0f)
```

<a id="sym-918914"></a>

## DebugSphereIntersection

Shaders/Private/DebugProbes.usf, строка 363 · prototype

```
DebugSphereIntersection(RayOrig,RayDir,SphereCenter,SphereRadius,PROBE_MODE_SPECULAR,true,ProbeMode,RayT,WorldPosition,WorldNormal,bProbeAttachedToCamera)
```

Вхождение вызова · строки 363–365

```
363 В теле другой функции вызывается DebugSphereIntersection( RayOrig, RayDir, SphereCenter, SphereRadius, PROBE_MODE_SPECULAR, true, ProbeMode, RayT, WorldPosition, WorldNormal, bProbeAttachedToCamera). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-918915"></a>

## DebugSphereIntersection

Shaders/Private/DebugProbes.usf, строка 371 · prototype

```
DebugSphereIntersection(RayOrig,RayDir,SphereCenter,SphereRadius,PROBE_MODE_DIFFUSE,true,ProbeMode,RayT,WorldPosition,WorldNormal,bProbeAttachedToCamera)
```

Вхождение вызова · строки 371–373

```
371 В теле другой функции вызывается DebugSphereIntersection( RayOrig, RayDir, SphereCenter, SphereRadius, PROBE_MODE_DIFFUSE, true, ProbeMode, RayT, WorldPosition, WorldNormal, bProbeAttachedToCamera). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-918916"></a>

## DebugSphereIntersection

Shaders/Private/DebugProbes.usf, строка 412 · prototype

```
DebugSphereIntersection(RayOrig,RayDir,SphereCenter,SphereRadius,PROBE_MODE_BOTH,false,ProbeMode,RayT,WorldPosition,WorldNormal,bProbeAttachedToCamera)
```

Вхождение вызова · строки 412–414

```
412 В теле другой функции вызывается DebugSphereIntersection( RayOrig, RayDir, SphereCenter, SphereRadius, PROBE_MODE_BOTH, false, ProbeMode, RayT, WorldPosition, WorldNormal, bProbeAttachedToCamera). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-918917"></a>

## DebugSphereIntersection

Shaders/Private/DebugProbes.usf, строка 461 · prototype

```
DebugSphereIntersection(RayOrig,RayDir,SphereCenter,SphereRadius,PROBE_MODE_BOTH,false,ProbeMode,RayT,WorldPosition,WorldNormal,bProbeAttachedToCamera)
```

Вхождение вызова · строки 461–463

```
461 В теле другой функции вызывается DebugSphereIntersection( RayOrig, RayDir, SphereCenter, SphereRadius, PROBE_MODE_BOTH, false, ProbeMode, RayT, WorldPosition, WorldNormal, bProbeAttachedToCamera). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-918918"></a>

## WriteOutMaterial

Shaders/Private/DebugProbes.usf, строка 517 · prototype

```
WriteOutMaterial(PixelCoord,RayDir,PerObjectGBufferData,SelectiveOutputMask,BaseColor,Metallic,Specular,Roughness,IndirectIrradianceAndAO,WorldNormal,OutGBufferA,SubstrateMat0,SubstrateMat1,SubstrateMat2,SubstrateTopLayerData,OutGBufferE)
```

Вхождение вызова · строки 517–542

```
517 В теле другой функции вызывается WriteOutMaterial( PixelCoord, RayDir, PerObjectGBufferData, SelectiveOutputMask, BaseColor, Metallic, Specular, Roughness, IndirectIrradianceAndAO, WorldNormal, #if SUBSTRATE_GBUFFER_FORMAT==1 OutGBufferA, SubstrateMat0, SubstrateMat1, SubstrateMat2, SubstrateTopLayerData, OutGBufferE #else OutGBufferA, OutGBufferB, OutGBufferC, OutGBufferD, OutGBufferE #endif ). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-918919"></a>

## GetMaterialPixelParameters

Shaders/Private/DebugViewModeCommon.ush, строка 62 · function

```
FMaterialPixelParameters GetMaterialPixelParameters(FDebugPSIn DebugInputs,float4 SvPosition)
```

AST · строки 62–92

```
65 Объявляет — FMaterialPixelParameters Result = MakeInitializedMaterialPixelParameters();
67 Записывает в Result.VertexColor значение DebugInputs.VertexColor
69 Записывает в Result.TangentToWorld значение half3x3(half3(DebugInputs.TangentToWorld0), half3(DebugInputs.TangentToWorld1), half3(DebugInputs.TangentToWorld2))
71 Ветка препроцессора — #if NUM_MATERIAL_TEXCOORDS > 0
72   Записывает в Result.TexCoords[0].xy значение DebugInputs.TexCoord01.xy
74 Ветка препроцессора — #if NUM_MATERIAL_TEXCOORDS > 1
75   Записывает в Result.TexCoords[1].xy значение DebugInputs.TexCoord01.zw
77 Ветка препроцессора — #if NUM_MATERIAL_TEXCOORDS > 2
78   Записывает в Result.TexCoords[2].xy значение DebugInputs.TexCoord23.xy
80 Ветка препроцессора — #if NUM_MATERIAL_TEXCOORDS > 3
81   Записывает в Result.TexCoords[3].xy значение DebugInputs.TexCoord23.zw
83 Ветка препроцессора — #if NUM_MATERIAL_TEXCOORDS > 4
84   Цикл — for(int CoordinateIndex = 4; CoordinateIndex < NUM_MATERIAL_TEXCOORDS; CoordinateIndex++)
86     Записывает в Result.TexCoords[CoordinateIndex] значение DebugInputs.TexCoord01.xy
90 Записывает в Result.TwoSidedSign значение 1
91 Возвращает Result
```

<a id="sym-918920"></a>

## GetComponent

Shaders/Private/DebugViewModePixelShader.usf, строка 51 · function

```
float GetComponent(float4 V,int Index)
```

AST с фрагментами · строки 51–60

```
53 Объявляет — FLATTEN if (Index == 0)
54 Возвращает V.x
55 Объявляет — FLATTEN if (Index == 1)
56 Возвращает V.y
57 Объявляет — FLATTEN if (Index == 2)
58 Возвращает V.z
59 Возвращает V.w
```

<a id="sym-918921"></a>

## StoreTexCoordScale

Shaders/Private/DebugViewModePixelShader.usf, строка 84 · function

```
MaterialFloat StoreTexCoordScale(in out FTexCoordScalesParams Params,float2 UV,int TextureReferenceIndex)
```

AST · строки 84–124

```
87 Объявляет — float GPUScaleX = length(ddx(UV));
88 Объявляет — float GPUScaleY = length(ddy(UV));
90 Если (TextureReferenceIndex >= 0 && TextureReferenceIndex < MAX_NUM_TEXTURE_REGISTER)
92   Объявляет — float OneOverCPUScale = OneOverCPUTexCoordScales[TextureReferenceIndex / 4][TextureReferenceIndex % 4];
94   Объявляет — int TexCoordIndex = TexCoordIndices[TextureReferenceIndex / 4][TextureReferenceIndex % 4];
96   Объявляет — float GPUScale = min(GPUScaleX * GetComponent(Params.OneOverDDU, TexCoordIndex), GPUScaleY * GetComponent(Params.OneOverDDV, TexCoordIndex));
99   Объявляет — const bool bUpdateMinMax = (OneOverCPUScale > 0 && (TextureAnalysisIndex == -1 || TextureAnalysisIndex == TextureReferenceIndex));
100   Записывает в Params.MinScale значение bUpdateMinMax ? min(Params.MinScale, GPUScale * OneOverCPUScale) : Params.MinScale
101   Записывает в Params.MaxScale значение bUpdateMinMax ? max(Params.MaxScale, GPUScale * OneOverCPUScale) : Params.MaxScale
104   Объявляет — const bool bUpdateScale = (bOutputScales && Params.PixelPosition.x / TILE_RESOLUTION == TextureReferenceIndex / 4);
105   Записывает в Params.ScalesPerIndex[TextureReferenceIndex % 4] значение bUpdateScale ? min(Params.ScalesPerIndex[TextureReferenceIndex % 4], GPUScale) : Params.ScalesPerIndex[TextureReferenceIndex % 4]
108 Ветка препроцессора — #if FEATURE_LEVEL >= FEATURE_LEVEL_SM5
109   Объявляет — float2 CoordDDX = ddx_fine(UV);
110   Объявляет — float2 CoordDDY = ddy_fine(UV);
111   Ветка препроцессора — #else
112     Объявляет — float2 CoordDDX = ddx(UV);
113     Объявляет — float2 CoordDDY = ddy(UV);
116 Если (TextureAnalysisIndex == TextureReferenceIndex)
118   Объявляет — float MinDelta = min(length(CoordDDX), length(CoordDDY));
119   Объявляет — float RequiredResolution = (1 / max(MinDelta, 0.0000000001f));
120   Записывает в Params.RequiredResolution значение max(Params.RequiredResolution, RequiredResolution)
123 Возвращает 1.f
```

<a id="sym-918922"></a>

## StoreTexSample

Shaders/Private/DebugViewModePixelShader.usf, строка 126 · function

```
MaterialFloat StoreTexSample(in out FTexCoordScalesParams Params,float4 C,int TextureReferenceIndex)
```

AST · строки 126–136

```
129 Если (TextureAnalysisIndex == TextureReferenceIndex)
131   Записывает в Params.TexSample значение TextureAnalysisIndex == TextureReferenceIndex ? lerp(.4f, 1.f, saturate(Luminance(C.rgb))) : Params.TexSample
133 Записывает в Params.TexSampleAverage значение TextureAnalysisIndex == TextureReferenceIndex ? lerp(.4f, 1.f, saturate((C.r + C.g + C.b) / 3)) : Params.TexSample
135 Возвращает 1.f
```

<a id="sym-918923"></a>

## AccuracyColorLookup

Shaders/Private/DebugViewModePixelShader.usf, строка 150 · function

```
float3 AccuracyColorLookup(float Accuracy)
```

AST · строки 150–158

```
152 Записывает в Accuracy значение clamp(Accuracy, -1.99, 1.99)
153 Объявляет — int ColorIndex = floor(Accuracy) + 2;
154 Объявляет — float3 Color0 = DebugViewModeStruct.AccuracyColors[ColorIndex].rgb;
155 Объявляет — float3 Color1 = DebugViewModeStruct.AccuracyColors[ColorIndex + 1].rgb;
156 Объявляет — float ColorLerp = frac(Accuracy);
157 Возвращает lerp(Color0, Color1, ColorLerp)
```

<a id="sym-918924"></a>

## GetCPUTexelFactor

Shaders/Private/DebugViewModePixelShader.usf, строка 160 · function

```
float GetCPUTexelFactor(int CoordIndex)
```

AST с фрагментами · строки 160–169

```
162 Объявляет — FLATTEN if (CoordIndex == 0)
163 Возвращает CPUTexelFactor.x
164 Объявляет — FLATTEN if (CoordIndex == 1)
165 Возвращает CPUTexelFactor.y
166 Объявляет — FLATTEN if (CoordIndex == 2)
167 Возвращает CPUTexelFactor.z
168 Возвращает CPUTexelFactor.w
```

<a id="sym-918925"></a>

## GetTexCoord

Shaders/Private/DebugViewModePixelShader.usf, строка 171 · function

```
float2 GetTexCoord(in FDebugPSIn Inputs,int CoordIndex)
```

AST с фрагментами · строки 171–180

```
173 Объявляет — FLATTEN if (CoordIndex == 0)
174 Возвращает Inputs.TexCoord01.xy
175 Объявляет — FLATTEN if (CoordIndex == 1)
176 Возвращает Inputs.TexCoord01.zw
177 Объявляет — FLATTEN if (CoordIndex == 2)
178 Возвращает Inputs.TexCoord23.xy
179 Возвращает Inputs.TexCoord23.zw
```

<a id="sym-918926"></a>

## GetTexCoordSizeAccuracy

Shaders/Private/DebugViewModePixelShader.usf, строка 182 · function

```
float GetTexCoordSizeAccuracy(in FDebugPSIn Inputs,int CoordIndex,float CPUSize)
```

AST · строки 182–206

```
184 Объявляет — float3 WorldPosition = SvPositionToResolvedTranslatedWorld(Inputs.SvPosition);
186 Объявляет — float2 TexCoord = GetTexCoord(Inputs, CoordIndex);
188 Ветка препроцессора — #if FEATURE_LEVEL >= FEATURE_LEVEL_SM5
189   Объявляет — float2 CoordDDX = ddx_fine(TexCoord);
190   Объявляет — float2 CoordDDY = ddy_fine(TexCoord);
191   Объявляет — float3 WorldPosDDX = ddx_fine(WorldPosition);
192   Объявляет — float3 WorldPosDDY = ddy_fine(WorldPosition);
193   Ветка препроцессора — #else
194     Объявляет — float2 CoordDDX = ddx(TexCoord);
195     Объявляет — float2 CoordDDY = ddy(TexCoord);
196     Объявляет — float3 WorldPosDDX = ddx(WorldPosition);
197     Объявляет — float3 WorldPosDDY = ddy(WorldPosition);
200 Объявляет — float UVAera = abs(CoordDDX.x * CoordDDY.y - CoordDDX.y * CoordDDY.x);
201 Объявляет — float WorldAera = length(cross(WorldPosDDX, WorldPosDDY));
203 Объявляет — float GPUTexelFactor = sqrt(WorldAera / max(UVAera, 0.0000000001f));
205 Возвращает clamp(log2(CPUSize) - log2(GPUTexelFactor), -1.99, 1.99)
```

<a id="sym-918927"></a>

## VisualizeMaterialTexCoordScales

Shaders/Private/DebugViewModePixelShader.usf, строка 208 · function

```
float4 VisualizeMaterialTexCoordScales(in FDebugPSIn DebugInputs,in bool bIsFrontFace)
```

AST с фрагментами · строки 208–308

```
211 Объявляет — float3 Result = float3(UNDEFINED_ACCURACY, UNDEFINED_ACCURACY, UNDEFINED_ACCURACY);
213 Объявляет — FTexCoordScalesParams Params;
216 Записывает в Params.PixelPosition значение DebugInputs.SvPosition.xy
217 Записывает в Params.OneOverDDU значение 1 / float4(length(ddx(DebugInputs.TexCoord01.xy)), length(ddx(DebugInputs.TexCoord01.zw)), length(ddx(DebugInputs.TexCoord23.xy)), length(ddx(DebugInputs.TexCoord23.zw)))
218 Записывает в Params.OneOverDDV значение 1 / float4(length(ddy(DebugInputs.TexCoord01.xy)), length(ddy(DebugInputs.TexCoord01.zw)), length(ddy(DebugInputs.TexCoord23.xy)), length(ddy(DebugInputs.TexCoord23.zw)))
220 Записывает в Params.TexSample значение 1.f
221 Записывает в Params.TexSampleAverage значение 1.f
222 Записывает в Params.MinScale значение INITIAL_GPU_SCALE
223 Записывает в Params.MaxScale значение 0
224 Записывает в Params.ScalesPerIndex значение INITIAL_GPU_SCALE
225 Записывает в Params.RequiredResolution значение 0
227 Объявляет — FMaterialPixelParameters MaterialParameters = GetMaterialPixelParameters(DebugInputs, DebugInputs.SvPosition);
230 Вложенное определение — FLATTEN
251 Объявляет — half3 BaseColor;
252 Записывает в MaterialParameters.TexCoordScalesParams значение Params
254 Объявляет — FPixelMaterialInputs PixelMaterialInputs;
255 Вызывает CalcMaterialParameters(MaterialParameters, PixelMaterialInputs, DebugInputs.SvPosition, bIsFrontFace)
258 Записывает в BaseColor значение GetMaterialBaseColorRaw(PixelMaterialInputs)
259 Объявляет — half Metallic = GetMaterialMetallicRaw(PixelMaterialInputs);
260 Объявляет — half Specular = GetMaterialSpecularRaw(PixelMaterialInputs);
261 Объявляет — float Roughness = GetMaterialRoughnessRaw(PixelMaterialInputs);
262 Объявляет — half3 Normal = GetMaterialNormalRaw(PixelMaterialInputs);
263 Объявляет — half3 Emissive = GetMaterialEmissiveRaw(PixelMaterialInputs);
264 Объявляет — half Opacity = GetMaterialOpacityRaw(PixelMaterialInputs);
265 Ветка препроцессора — #if MATERIALBLENDING_MASKED
266   Объявляет — half Mask = GetMaterialMask(PixelMaterialInputs);
267   Если (!bOutputScales)
269     Вызывает clip(GetMaterialMask(PixelMaterialInputs))
272 Объявляет — half4 SSData = GetMaterialSubsurfaceDataRaw(PixelMaterialInputs);
273 Объявляет — float Custom0 = GetMaterialCustomData0(PixelMaterialInputs);
274 Объявляет — float Custom1 = GetMaterialCustomData1(PixelMaterialInputs);
275 Объявляет — float MaterialAO = GetMaterialAmbientOcclusionRaw(PixelMaterialInputs);
276 Объявляет — float PixelDepthOffset = GetMaterialPixelDepthOffset(PixelMaterialInputs);
277 Ветка препроцессора — #if CLEAR_COAT_BOTTOM_NORMAL && NUM_MATERIAL_OUTPUTS_CLEARCOATBOTTOMNORMAL > 0
278   Объявляет — float3 BottomNormal = ClearCoatBottomNormal0(MaterialParameters);
281 Записывает в Params значение MaterialParameters.TexCoordScalesParams
283 Обновляет Result операцией *= с saturate(Luminance(BaseColor))
285 Объявляет — float4 OutColor;
286 Если (bOutputScales)
289   Записывает в OutColor значение Params.ScalesPerIndex
291 Иначе
293   Объявляет — float PixelScale = ((Params.PixelPosition.x & 0x08) == (Params.PixelPosition.y & 0x08) || TextureAnalysisIndex != -1) ? Params.MinScale : Params.MaxScale;
296   Если (Params.MinScale != INITIAL_GPU_SCALE)
298     Записывает в Params.TexSample значение TextureAnalysisIndex == -1 ? lerp(.4f, 1.f, saturate(Luminance(BaseColor))) : Params.TexSample
300     Объявляет — float Accuracy = clamp(log2(PixelScale), -1.99, 1.99);
301     Объявляет — int ColorIndex = floor(Accuracy) + 2;
302     Записывает в Result значение Params.TexSample * lerp(DebugViewModeStruct.AccuracyColors[ColorIndex].rgb, DebugViewModeStruct.AccuracyColors[ColorIndex + 1].rgb, frac(Accuracy))
305   Записывает в OutColor значение float4(Result, PrimitiveAlpha)
307 Возвращает OutColor
```

<a id="sym-918928"></a>

## VisualizeMeshTexCoordSizeAccuracy

Shaders/Private/DebugViewModePixelShader.usf, строка 310 · function

```
float4 VisualizeMeshTexCoordSizeAccuracy(in FDebugPSIn DebugInputs,in bool bIsFrontFace)
```

AST с фрагментами · строки 310–352

```
312 Объявляет — float3 Result = float3(UNDEFINED_ACCURACY, UNDEFINED_ACCURACY, UNDEFINED_ACCURACY);
314 Если (TexCoordAnalysisIndex >= 0)
316   Объявляет — float CPUSize = GetCPUTexelFactor(TexCoordAnalysisIndex);
317   Если (CPUSize > 0)
319     Объявляет — float Accuracy = GetTexCoordSizeAccuracy(DebugInputs, TexCoordAnalysisIndex, CPUSize);
320     Объявляет — int ColorIndex = floor(Accuracy) + 2;
321     Записывает в Result значение lerp(DebugViewModeStruct.AccuracyColors[ColorIndex].rgb, DebugViewModeStruct.AccuracyColors[ColorIndex + 1].rgb, frac(Accuracy))
324 Иначе
326   Объявляет — float MinAccuracy = UNDEF_ACCURACY;
327   Объявляет — float MaxAccuracy = -UNDEF_ACCURACY;
329   Фрагмент с неоднозначным синтаксисом — [unroll]
330   Цикл — for (int CoordIndex = 0; CoordIndex < 4; ++CoordIndex)
332     Объявляет — float CPUSize = GetCPUTexelFactor(CoordIndex);
333     Если (CPUSize > 0)
335       Объявляет — float Accuracy = GetTexCoordSizeAccuracy(DebugInputs, CoordIndex, CPUSize);
336       Записывает в MinAccuracy значение min(Accuracy, MinAccuracy)
337       Записывает в MaxAccuracy значение max(Accuracy, MaxAccuracy)
341   Объявляет — int2 PixelPosition = DebugInputs.SvPosition.xy;
342   Объявляет — float Accuracy = (PixelPosition.x & 0x08) == (PixelPosition.y & 0x08) ? MinAccuracy : MaxAccuracy;
344   Если (abs(Accuracy) != UNDEF_ACCURACY)
346     Объявляет — int ColorIndex = floor(Accuracy) + 2;
347     Записывает в Result значение lerp(DebugViewModeStruct.AccuracyColors[ColorIndex].rgb, DebugViewModeStruct.AccuracyColors[ColorIndex + 1].rgb, frac(Accuracy))
351 Возвращает float4(Result, PrimitiveAlpha)
```

<a id="sym-918929"></a>

## VisualizePrimitiveDistanceAccuracy

Shaders/Private/DebugViewModePixelShader.usf, строка 354 · function

```
float4 VisualizePrimitiveDistanceAccuracy(in FDebugPSIn DebugInputs,in bool bIsFrontFace)
```

AST · строки 354–370

```
356 Объявляет — float3 Result = float3(UNDEFINED_ACCURACY, UNDEFINED_ACCURACY, UNDEFINED_ACCURACY);
358 Если (CPULogDistance >= 0)
360   Объявляет — float ViewDistance = length(SvPositionToResolvedTranslatedWorld(DebugInputs.SvPosition));
361   Объявляет — float GPULogDistance = log2(max(1, ViewDistance));
363   Объявляет — float Accuracy = clamp(GPULogDistance - CPULogDistance, -1.99, 1.99);
364   Объявляет — int ColorIndex = floor(Accuracy) + 2;
366   Записывает в Result значение lerp(DebugViewModeStruct.AccuracyColors[ColorIndex].rgb, DebugViewModeStruct.AccuracyColors[ColorIndex + 1].rgb, frac(Accuracy))
369 Возвращает float4(Result, PrimitiveAlpha)
```

<a id="sym-918930"></a>

## VisualizeRequiredTextureResolution

Shaders/Private/DebugViewModePixelShader.usf, строка 372 · function

```
float4 VisualizeRequiredTextureResolution(in FDebugPSIn DebugInputs,in bool bIsFrontFace)
```

AST · строки 372–428

```
374 Объявляет — FMaterialPixelParameters MaterialParameters = GetMaterialPixelParameters(DebugInputs, DebugInputs.SvPosition);
376 Записывает в MaterialParameters.TexCoordScalesParams.RequiredResolution значение 0
377 Записывает в MaterialParameters.TexCoordScalesParams.TexSample значение 0
379 Объявляет — half3 BaseColor;
381 Объявляет — FPixelMaterialInputs PixelMaterialInputs;
382 Вызывает CalcMaterialParameters(MaterialParameters, PixelMaterialInputs, DebugInputs.SvPosition, bIsFrontFace)
385 Записывает в BaseColor значение GetMaterialBaseColorRaw(PixelMaterialInputs)
386 Объявляет — half Metallic = GetMaterialMetallicRaw(PixelMaterialInputs);
387 Объявляет — half Specular = GetMaterialSpecularRaw(PixelMaterialInputs);
388 Объявляет — float Roughness = GetMaterialRoughnessRaw(PixelMaterialInputs);
389 Объявляет — half3 Normal = GetMaterialNormalRaw(PixelMaterialInputs);
390 Объявляет — half3 Emissive = GetMaterialEmissiveRaw(PixelMaterialInputs);
391 Объявляет — half Opacity = GetMaterialOpacityRaw(PixelMaterialInputs);
392 Ветка препроцессора — #if MATERIALBLENDING_MASKED
393   Объявляет — half Mask = GetMaterialMask(PixelMaterialInputs);
394   Вызывает clip(GetMaterialMask(PixelMaterialInputs))
396 Объявляет — half4 SSData = GetMaterialSubsurfaceDataRaw(PixelMaterialInputs);
397 Объявляет — float Custom0 = GetMaterialCustomData0(PixelMaterialInputs);
398 Объявляет — float Custom1 = GetMaterialCustomData1(PixelMaterialInputs);
399 Объявляет — float MaterialAO = GetMaterialAmbientOcclusionRaw(PixelMaterialInputs);
400 Объявляет — float PixelDepthOffset = GetMaterialPixelDepthOffset(PixelMaterialInputs);
401 Ветка препроцессора — #if CLEAR_COAT_BOTTOM_NORMAL && NUM_MATERIAL_OUTPUTS_CLEARCOATBOTTOMNORMAL > 0
402   Объявляет — float3 BottomNormal = ClearCoatBottomNormal0(MaterialParameters);
406 Объявляет — float3 Result = float3(UNDEFINED_ACCURACY, UNDEFINED_ACCURACY, UNDEFINED_ACCURACY);
407 Обновляет Result операцией *= с saturate(Luminance(BaseColor))
409 Если (VisualizeMode == DVSM_RequiredTextureResolution)
411   Если (MaterialParameters.TexCoordScalesParams.RequiredResolution > 0)
413     Объявляет — float Accuracy = log2(TextureResolution / MaterialParameters.TexCoordScalesParams.RequiredResolution);
414     Записывает в Result значение AccuracyColorLookup(Accuracy)
415     Обновляет Result операцией *= с MaterialParameters.TexCoordScalesParams.TexSample
419 Ветка препроцессора — #if MATERIAL_VIRTUALTEXTURE_FEEDBACK || LIGHTMAP_VT_ENABLED
420   Вызывает FinalizeVirtualTextureFeedback( MaterialParameters.VirtualTextureFeedback, MaterialParameters.SvPosition, View.VTFeedbackBuffer )
427 Возвращает float4(Result, PrimitiveAlpha)
```

<a id="sym-918931"></a>

## VisualizeShaderComplexityAccumulate

Shaders/Private/DebugViewModePixelShader.usf, строка 430 · function

```
float4 VisualizeShaderComplexityAccumulate(in FDebugPSIn DebugInputs,in bool bIsFrontFace)
```

AST с фрагментами · строки 430–457

```
432 Объявляет — float3 Result = float3(1, 0, 1);
433 Если (bOutputQuadOverdraw)
435   Объявляет — float3 FinalComplexity = NormalizedComplexity.xyz;
437   Ветка препроцессора — #if !(COMPILER_METAL) && (OUTPUT_QUAD_OVERDRAW)
438     Фрагмент с неоднозначным синтаксисом — [branch]
439     Если (bShowQuadOverdraw && NormalizedComplexity.x > 0)
441       Объявляет — uint Coverage = ComputeQuadCoverage(DebugInputs.SvPosition.xy, DebugInputs.SvPrimitiveID, 24, false, false, 0);
443       Обновляет FinalComplexity.x операцией *= с 4.f / (float)(Coverage)
448   Записывает в Result значение FinalComplexity
450 Иначе
452   Записывает в Result значение NormalizedComplexity.xyz
456 Возвращает float4(Result, 1)
```

<a id="sym-918932"></a>

## ApplyDebugColor

Shaders/Private/DebugViewModePixelShader.usf, строка 459 · function

```
float4 ApplyDebugColor(in FDebugPSIn DebugInputs,in bool bIsFrontFace,in float3 DebugColor)
```

AST · строки 459–498

```
461 Объявляет — float3 Result = DebugColor;
463 Объявляет — FMaterialPixelParameters MaterialParameters = GetMaterialPixelParameters(DebugInputs, DebugInputs.SvPosition);
465 Объявляет — half3 BaseColor;
466 Объявляет — half Opacity;
468 Объявляет — FPixelMaterialInputs PixelMaterialInputs;
469 Вызывает CalcMaterialParameters(MaterialParameters, PixelMaterialInputs, DebugInputs.SvPosition, bIsFrontFace)
472 Записывает в BaseColor значение GetMaterialBaseColor(PixelMaterialInputs)
473 Записывает в Opacity значение GetMaterialOpacity(PixelMaterialInputs)
475 Объявляет — half3 Emissive = GetMaterialEmissive(PixelMaterialInputs);
476 Ветка препроцессора — #if MATERIALBLENDING_ADDITIVE
477   Записывает в Opacity значение (.05 + .95 * Luminance(Emissive))
478   Ветка препроцессора — #else
479     Обновляет BaseColor операцией += с Emissive
482 Ветка препроцессора — #if MATERIALBLENDING_MASKED
483   Вызывает clip(GetMaterialMask(PixelMaterialInputs))
487 Обновляет Result операцией *= с (.05 + .95 * Luminance(BaseColor))
489 Ветка препроцессора — #if MATERIAL_VIRTUALTEXTURE_FEEDBACK || LIGHTMAP_VT_ENABLED
490   Вызывает FinalizeVirtualTextureFeedback( MaterialParameters.VirtualTextureFeedback, MaterialParameters.SvPosition, View.VTFeedbackBuffer )
497 Возвращает float4(Result, Opacity)
```

<a id="sym-918933"></a>

## VisualizeLODColoration

Shaders/Private/DebugViewModePixelShader.usf, строка 500 · function

```
float4 VisualizeLODColoration(in FDebugPSIn DebugInputs,in bool bIsFrontFace)
```

AST · строки 500–504

```
502 Объявляет — float3 Color = DebugViewModeStruct.LODColors[LODIndex].rgb;
503 Возвращает ApplyDebugColor(DebugInputs, bIsFrontFace, Color)
```

<a id="sym-918934"></a>

## VisualizeGPUSkinCache

Shaders/Private/DebugViewModePixelShader.usf, строка 506 · function

```
float4 VisualizeGPUSkinCache(in FDebugPSIn DebugInputs,in bool bIsFrontFace)
```

Возвращает результат ApplyDebugColor с аргументами DebugInputs, bIsFrontFace, SkinCacheDebugColor. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 506–509

```
508 Возвращает ApplyDebugColor(DebugInputs, bIsFrontFace, SkinCacheDebugColor)
```

<a id="sym-918935"></a>

## VisualizeStreamingDeficit

Shaders/Private/DebugViewModePixelShader.usf, строка 511 · function

```
float4 VisualizeStreamingDeficit(in FDebugPSIn DebugInputs,in bool bIsFrontFace)
```

AST · строки 511–515

```
513 Объявляет — float3 Color = DebugViewModeStruct.LODColors[clamp(LODIndex, 0, NUM_LOD_COLORATION_COLORS - 1)].rgb;
514 Возвращает ApplyDebugColor(DebugInputs, bIsFrontFace, Color)
```

<a id="sym-918936"></a>

## StoreTexCoordScale

Shaders/Private/DebugViewModeVertexShader.usf, строка 19 · function

```
MaterialFloat StoreTexCoordScale(in out FTexCoordScalesParams Params,float2 UV,int TextureReferenceIndex)
```

AST · строки 19–22

```
21 Возвращает 1.f
```

<a id="sym-918937"></a>

## StoreTexSample

Shaders/Private/DebugViewModeVertexShader.usf, строка 24 · function

```
MaterialFloat StoreTexSample(in out FTexCoordScalesParams Params,float4 C,int TextureReferenceIndex)
```

AST · строки 24–27

```
26 Возвращает 1.f
```

<a id="sym-918938"></a>

## DecalCommonOutput

Shaders/Private/DecalCommon.ush, строка 16 · function

```
FSubstrateDBuffer DecalCommonOutput(inout FPixelShaderOut Out,in FSubstratePixelHeader InHeader,in FSubstrateBSDF InBSDF,in float FadeOutWeight,in float CoverageOverBackground)
```

AST · строки 16–86

```
23 Объявляет — FSubstrateDBuffer OutDBuffer = InHeader.SubstrateConvertToDBuffer(InBSDF);
25 Обновляет OutDBuffer.Coverage операцией *= с FadeOutWeight
27 Объявляет — float3 Color = OutDBuffer.Emissive;
29 Ветка препроцессора — #if DECAL_RENDERSTAGE == DECAL_RENDERSTAGE_MOBILE
31   Обновляет Color операцией += с OutDBuffer.BaseColor
32   Ветка препроцессора — #if MATERIALBLENDING_MODULATE
33     Обновляет Color операцией *= с OutDBuffer.Coverage
35   Ветка препроцессора — #elif DECAL_RENDERSTAGE == DECAL_RENDERSTAGE_AO
37     Ветка препроцессора — #if SUBSTRATE_INLINE_SHADING
38       Записывает в Color значение lerp(1, InHeader.IrradianceAO.MaterialAO, OutDBuffer.Coverage)
39       Ветка препроцессора — #else
40         Операция — #error Substrate - Decals must be evaluated inline.
44 Ветка препроцессора — #if DECAL_RENDERTARGETMODE == DECAL_RENDERTARGETMODE_SCENECOLOR
45   Обновляет Color операцией *= с View.PreExposure
46   Ветка препроцессора — #if SUBSTRATE_USES_CONVERSION_FROM_LEGACY && MATERIALBLENDING_ALPHACOMPOSITE
49     Обновляет Color операцией *= с CoverageOverBackground
54 Записывает в Out.MRT[0] значение float4(Color, OutDBuffer.Coverage)
56 Ветка препроцессора — #if DECAL_RENDERTARGETMODE == DECAL_RENDERTARGETMODE_DBUFFER
58   Вызывает SubstratePackDBuffer(OutDBuffer, Out.MRT[0], Out.MRT[1], Out.MRT[2])
60   Ветка препроцессора — #if DECAL_RENDERTARGET_COUNT == 4
61     Записывает в Out.MRT[3] значение 1.0f
65   Записывает в Out.MRT[0].a значение CoverageOverBackground
66   Записывает в Out.MRT[1].a значение CoverageOverBackground
67   Записывает в Out.MRT[2].a значение CoverageOverBackground
72 Ветка препроцессора — #if !DECAL_OUT_MRT0
73   Записывает в Out.MRT[0] значение 0
75 Ветка препроцессора — #if !DECAL_OUT_MRT1
76   Записывает в Out.MRT[1] значение 0
78 Ветка препроцессора — #if !DECAL_OUT_MRT2
79   Записывает в Out.MRT[2] значение 0
81 Ветка препроцессора — #if !DECAL_OUT_MRT3
82   Записывает в Out.MRT[3] значение 0
85 Возвращает OutDBuffer
```

<a id="sym-918939"></a>

## DecalCommonOutput

Shaders/Private/DecalCommon.ush, строка 89 · function

```
void DecalCommonOutput(inout FPixelShaderIn In,inout FPixelShaderOut Out,float3 Color,float Opacity,FGBufferData Data)
```

AST · строки 89–168

```
91 Ветка препроцессора — #if DECAL_RENDERSTAGE == DECAL_RENDERSTAGE_MOBILE
93   Обновляет Color операцией += с Data.BaseColor
94   Ветка препроцессора — #if MATERIALBLENDING_MODULATE
95     Обновляет Color операцией *= с Opacity
97   Ветка препроцессора — #elif DECAL_RENDERSTAGE == DECAL_RENDERSTAGE_AO
99     Записывает в Color значение lerp(1, Data.GBufferAO, Opacity)
102 Ветка препроцессора — #if DECAL_RENDERTARGETMODE == DECAL_RENDERTARGETMODE_SCENECOLOR || DECAL_RENDERTARGETMODE == DECAL_RENDERTARGETMODE_GBUFFER || DECAL_RENDERTARGETMODE == DECAL_RENDERTARGETMODE_GBUFFER_NONORMAL
103   Обновляет Color операцией *= с View.PreExposure
106 Записывает в Out.MRT[0] значение float4(Color, Opacity)
108 Ветка препроцессора — #if DECAL_RENDERTARGETMODE == DECAL_RENDERTARGETMODE_DBUFFER
110   Объявляет — float3 MultiOpacity = Opacity;
112   Вызывает EncodeDBufferData(Data, MultiOpacity, Out.MRT[0], Out.MRT[1], Out.MRT[2])
114   Ветка препроцессора — #if DECAL_RENDERTARGET_COUNT == 4
115     Записывает в Out.MRT[3] значение 1.0f
121 Ветка препроцессора — #if DECAL_RENDERTARGETMODE == DECAL_RENDERTARGETMODE_GBUFFER || DECAL_RENDERTARGETMODE == DECAL_RENDERTARGETMODE_GBUFFER_NONORMAL
124   Объявляет — float4 OutTarget1 = 0;
125   Объявляет — float4 OutTarget4 = 0;
126   Объявляет — float4 OutTarget5 = 0;
127   Объявляет — float4 OutTarget6 = 0;
129   Ветка препроцессора — #if DECAL_RENDERTARGETMODE == DECAL_RENDERTARGETMODE_GBUFFER
131     Вызывает EncodeGBuffer(Data, Out.MRT[1], Out.MRT[2], Out.MRT[3], OutTarget4, OutTarget5, OutTarget6)
133     Ветка препроцессора — #elif DECAL_RENDERTARGETMODE == DECAL_RENDERTARGETMODE_GBUFFER_NONORMAL
135       Вызывает EncodeGBuffer(Data, OutTarget1, Out.MRT[1], Out.MRT[2], OutTarget4, OutTarget5, OutTarget6)
139   Ветка препроцессора — #if MATERIALBLENDING_MODULATE
141     Ветка препроцессора — #if DECAL_RENDERTARGETMODE == DECAL_RENDERTARGETMODE_GBUFFER
142       Обновляет Out.MRT[3].rgb операцией *= с Opacity
143       Ветка препроцессора — #elif DECAL_RENDERTARGETMODE == DECAL_RENDERTARGETMODE_GBUFFER_NONORMAL
144         Обновляет Out.MRT[2].rgb операцией *= с Opacity
148   Записывает в Out.MRT[1].a значение Opacity
149   Записывает в Out.MRT[2].a значение Opacity
150   Записывает в Out.MRT[3].a значение Opacity
156 Ветка препроцессора — #if !DECAL_OUT_MRT0
157   Записывает в Out.MRT[0] значение 0
159 Ветка препроцессора — #if !DECAL_OUT_MRT1
160   Записывает в Out.MRT[1] значение 0
162 Ветка препроцессора — #if !DECAL_OUT_MRT2
163   Записывает в Out.MRT[2] значение 0
165 Ветка препроцессора — #if !DECAL_OUT_MRT3
166   Записывает в Out.MRT[3] значение 0
```

<a id="sym-918940"></a>

## DoesPixelContainSSR

Shaders/Private/DefaultSSRTiles.usf, строка 38 · function

```
bool DoesPixelContainSSR(uint2 PixelPos)
```

AST с фрагментами · строки 38–118

```
40 Ветка препроцессора — #if USE_SSR_PRE_PASS_STENCIL
41   Объявляет — uint Stencil = SSRDepthStencilTexture.Load(uint3(PixelPos, 0))
41   Операция — STENCIL_COMPONENT_SWIZZLE
42   Возвращает (Stencil & 1U) != 0U
43   Ветка препроцессора — #else // !USE_SSR_PRE_PASS_STENCIL
44     Ветка препроцессора — #if SUBSTRATE_GBUFFER_FORMAT==1
45       Объявляет — FSubstrateAddressing SubstrateAddressing = GetSubstratePixelDataByteOffset(PixelPos, uint2(View.BufferSizeAndInvSize.xy), Substrate.MaxBytesPerPixel);
46       Объявляет — FSubstratePixelHeader SubstratePixelHeader = UnpackSubstrateHeaderIn(Substrate.MaterialTextureArray, SubstrateAddressing, Substrate.TopLayerTexture);
47       Объявляет — const FSubstrateTopLayerData TopLayerData = SubstrateUnpackTopLayerData(SubstratePixelHeader.PackedTopLayerData);
49       Объявляет — bool bRoughnessIsValid = TopLayerData.Roughness <= MaxRoughness;
50       Объявляет — bool bContainValidPixels = SubstratePixelHeader.ClosureCount > 0 && bRoughnessIsValid;
51       Объявляет — BRANCH if (SubstratePixelHeader.ClosureCount == 1) // Only non complex materials will be interpreted for exclusion for now when it comes to Specular values or legacy shading models.
54       Объявляет — const bool bSkipSSSMaterialOverride = true;
55       Объявляет — FSubstrateBSDF BSDF = UnpackSubstrateBSDFIn(Substrate.MaterialTextureArray, SubstrateAddressing, SubstratePixelHeader, bSkipSSSMaterialOverride);
57       Объявляет — const float BSDFSpecular = F0ToDielectricSpecular(max3(SLAB_F0(BSDF).x, SLAB_F0(BSDF).y, SLAB_F0(BSDF).z));
59       Записывает в bContainValidPixels значение bRoughnessIsValid && BSDFSpecular >= MinSpecular && !SubstratePixelHeader.IsHair() && !SubstratePixelHeader.IsSingleLayerWater()
65       Записывает в bContainValidPixels значение bContainValidPixels && (bEnableTwoSidedFoliage ? true : (BSDF_GETSSSTYPE(BSDF) != SSS_TYPE_TWO_SIDED_WRAP))
67       Объявляет — const uint BSDFType = BSDF_GETTYPE(BSDF);
68       Выбор ветви — switch (BSDFType)
70         Ветка SUBSTRATE_BSDF_TYPE_SLAB
73           Если (SLAB_ROUGHNESS(BSDF) == 0 && BSDFSpecular == 0)
75             Записывает в bContainValidPixels значение false
79           Объявляет — const bool bHaziness = BSDF_GETHASHAZINESS(BSDF);
80           Если (bHaziness)
82             Объявляет — const FHaziness Haziness = UnpackHaziness(SLAB_HAZINESS(BSDF));
83             Объявляет — const bool bHazeAsSimpleClearCoat = Haziness.bSimpleClearCoat;
84             Записывает в bContainValidPixels значение bContainValidPixels || bHazeAsSimpleClearCoat
86           Выходит из ближайшего цикла или switch — break;
91       Возвращает bContainValidPixels
92       Ветка препроцессора — #else
93         Объявляет — float2 BufferUV = (PixelPos + 0.5f) * View.BufferSizeAndInvSize.zw;
94         Объявляет — FGBufferData GBuffer = GetGBufferDataFromSceneTextures(BufferUV);
96         Объявляет — bool bContainValidPixels = GBuffer.Roughness <= MaxRoughness && GBuffer.Specular >= MinSpecular && (GBuffer.ShadingModelID != SHADINGMODELID_UNLIT) && (GBuffer.ShadingModelID != SHADINGMODELID_HAIR) && (GBuffer.ShadingModelID != SHADINGMODELID_SINGLELAYERWATER);
104         Записывает в bContainValidPixels значение bContainValidPixels && (bEnableTwoSidedFoliage ? true : (GBuffer.ShadingModelID != SHADINGMODELID_TWOSIDED_FOLIAGE))
107         Если (GBuffer.Roughness == 0 && GBuffer.Specular == 0)
109           Записывает в bContainValidPixels значение false
113         Записывает в bContainValidPixels значение bContainValidPixels || (GBuffer.ShadingModelID == SHADINGMODELID_CLEAR_COAT)
115         Возвращает bContainValidPixels
```

<a id="sym-918941"></a>

## GroupMemoryBarrierWithGroupSync

Shaders/Private/DefaultSSRTiles.usf, строка 165 · prototype

```
GroupMemoryBarrierWithGroupSync()
```

[Одноимённые определения макроса](macros.md#macro-613)

Употребления имени в той же области · [строка 77](symbols-0919.md#sym-918409) · [строка 213](symbols-0919.md#sym-918530) · [строка 485](symbols-0919.md#sym-918531) · [строка 771](symbols-0919.md#sym-918536)

<a id="sym-918942"></a>

## GroupMemoryBarrierWithGroupSync

Shaders/Private/DefaultSSRTiles.usf, строка 172 · prototype

```
GroupMemoryBarrierWithGroupSync()
```

[Одноимённые определения макроса](macros.md#macro-613)

Употребления имени в той же области · [строка 77](symbols-0919.md#sym-918409) · [строка 213](symbols-0919.md#sym-918530) · [строка 485](symbols-0919.md#sym-918531) · [строка 771](symbols-0919.md#sym-918536)

<a id="sym-918943"></a>

## GroupMemoryBarrierWithGroupSync

Shaders/Private/DefaultSSRTiles.usf, строка 183 · prototype

```
GroupMemoryBarrierWithGroupSync()
```

[Одноимённые определения макроса](macros.md#macro-613)

Употребления имени в той же области · [строка 77](symbols-0919.md#sym-918409) · [строка 213](symbols-0919.md#sym-918530) · [строка 485](symbols-0919.md#sym-918531) · [строка 771](symbols-0919.md#sym-918536)

<a id="sym-918944"></a>

## GroupMemoryBarrierWithGroupSync

Shaders/Private/DefaultSSRTiles.usf, строка 189 · prototype

```
GroupMemoryBarrierWithGroupSync()
```

[Одноимённые определения макроса](macros.md#macro-613)

Употребления имени в той же области · [строка 77](symbols-0919.md#sym-918409) · [строка 213](symbols-0919.md#sym-918530) · [строка 485](symbols-0919.md#sym-918531) · [строка 771](symbols-0919.md#sym-918536)

<a id="sym-918945"></a>

## GroupMemoryBarrierWithGroupSync

Shaders/Private/DefaultSSRTiles.usf, строка 194 · prototype

```
GroupMemoryBarrierWithGroupSync()
```

[Одноимённые определения макроса](macros.md#macro-613)

Употребления имени в той же области · [строка 77](symbols-0919.md#sym-918409) · [строка 213](symbols-0919.md#sym-918530) · [строка 485](symbols-0919.md#sym-918531) · [строка 771](symbols-0919.md#sym-918536)

<a id="sym-918946"></a>

## GroupMemoryBarrierWithGroupSync

Shaders/Private/DefaultSSRTiles.usf, строка 203 · prototype

```
GroupMemoryBarrierWithGroupSync()
```

[Одноимённые определения макроса](macros.md#macro-613)

Употребления имени в той же области · [строка 77](symbols-0919.md#sym-918409) · [строка 213](symbols-0919.md#sym-918530) · [строка 485](symbols-0919.md#sym-918531) · [строка 771](symbols-0919.md#sym-918536)

<a id="sym-918947"></a>

## GroupMemoryBarrierWithGroupSync

Shaders/Private/DefaultSSRTiles.usf, строка 208 · prototype

```
GroupMemoryBarrierWithGroupSync()
```

[Одноимённые определения макроса](macros.md#macro-613)

Употребления имени в той же области · [строка 77](symbols-0919.md#sym-918409) · [строка 213](symbols-0919.md#sym-918530) · [строка 485](symbols-0919.md#sym-918531) · [строка 771](symbols-0919.md#sym-918536)

<a id="sym-918948"></a>

## GroupMemoryBarrierWithGroupSync

Shaders/Private/DefaultSSRTiles.usf, строка 213 · prototype

```
GroupMemoryBarrierWithGroupSync()
```

[Одноимённые определения макроса](macros.md#macro-613)

Употребления имени в той же области · [строка 77](symbols-0919.md#sym-918409) · [строка 213](symbols-0919.md#sym-918530) · [строка 485](symbols-0919.md#sym-918531) · [строка 771](symbols-0919.md#sym-918536)

<a id="sym-918949"></a>

## GroupMemoryBarrierWithGroupSync

Shaders/Private/DefaultSSRTiles.usf, строка 268 · prototype

```
GroupMemoryBarrierWithGroupSync()
```

[Одноимённые определения макроса](macros.md#macro-613)

Употребления имени в той же области · [строка 77](symbols-0919.md#sym-918409) · [строка 213](symbols-0919.md#sym-918530) · [строка 485](symbols-0919.md#sym-918531) · [строка 771](symbols-0919.md#sym-918536)

<a id="sym-918950"></a>

## GroupMemoryBarrierWithGroupSync

Shaders/Private/DefaultSSRTiles.usf, строка 298 · prototype

```
GroupMemoryBarrierWithGroupSync()
```

[Одноимённые определения макроса](macros.md#macro-613)

Употребления имени в той же области · [строка 77](symbols-0919.md#sym-918409) · [строка 213](symbols-0919.md#sym-918530) · [строка 485](symbols-0919.md#sym-918531) · [строка 771](symbols-0919.md#sym-918536)

<a id="sym-918951"></a>

## InterlockedAdd

Shaders/Private/DefaultSSRTiles.usf, строка 303 · prototype

```
InterlockedAdd(DrawIndirectDataUAV[1],SharedNumTiles,SharedGlobalTileOffset)
```

Вхождение вызова · строки 303–303

```
303 В теле другой функции вызывается InterlockedAdd(DrawIndirectDataUAV[1], SharedNumTiles, SharedGlobalTileOffset). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-918952"></a>

## InterlockedAdd

Shaders/Private/DefaultSSRTiles.usf, строка 304 · prototype

```
InterlockedAdd(DispatchIndirectDataUAV[0],SharedNumTiles)
```

Вхождение вызова · строки 304–304

```
304 В теле другой функции вызывается InterlockedAdd(DispatchIndirectDataUAV[0], SharedNumTiles). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-918953"></a>

## GroupMemoryBarrierWithGroupSync

Shaders/Private/DefaultSSRTiles.usf, строка 307 · prototype

```
GroupMemoryBarrierWithGroupSync()
```

[Одноимённые определения макроса](macros.md#macro-613)

Употребления имени в той же области · [строка 77](symbols-0919.md#sym-918409) · [строка 213](symbols-0919.md#sym-918530) · [строка 485](symbols-0919.md#sym-918531) · [строка 771](symbols-0919.md#sym-918536)

<a id="sym-918954"></a>

## StereoSetupVS

Shaders/Private/DeferredDecal.usf, строка 69 · prototype

```
StereoSetupVS(StereoInput,StereoOutput)
```

Вхождение вызова · строки 69–69

```
69 В теле другой функции вызывается StereoSetupVS(StereoInput, StereoOutput). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-918955"></a>

## SvPositionToScreenPosition2

Shaders/Private/DeferredDecal.usf, строка 105 · function

```
float4 SvPositionToScreenPosition2(float4 SvPosition)
```

AST · строки 105–122

```
109 Объявляет — float4 Ret;
111 Записывает в Ret.x значение ((SvPosition.x - ResolvedView.ViewRectMin.x) * ResolvedView.ViewSizeAndInvSize.z) * 2 - 1
112 Записывает в Ret.y значение ((SvPosition.y - ResolvedView.ViewRectMin.y) * ResolvedView.ViewSizeAndInvSize.w) * -2 + 1
113 Записывает в Ret.z значение ConvertFromDeviceZ(SvPosition.z)
114 Записывает в Ret.w значение 1
116 Обновляет Ret.xy операцией *= с Ret.z
121 Возвращает Ret
```

<a id="sym-918956"></a>

## FPixelShaderInOut_MainPS

Shaders/Private/DeferredDecal.usf, строка 125 · function

```
void FPixelShaderInOut_MainPS(inout FPixelShaderIn In,inout FPixelShaderOut Out,uint ArrayIndex)
```

AST · строки 125–313

```
127 Объявляет — float2 ScreenUV = SvPositionToBufferUV(In.SvPosition);
130 Ветка препроцессора — #if MOBILE_MULTI_VIEW
131   Записывает в In.SvPosition.z значение LookupDeviceZ(ScreenUV, ArrayIndex)
132   Объявляет — float4x4 SvPositionToDecalForSlice = ArrayIndex ? RightEyeSvPositionToDecal : SvPositionToDecal;
133   Ветка препроцессора — #else
134     Записывает в In.SvPosition.z значение LookupDeviceZ(ScreenUV)
135     Объявляет — float4x4 SvPositionToDecalForSlice = SvPositionToDecal;
137 Записывает в In.SvPosition.w значение ConvertFromDeviceZ(In.SvPosition.z)
139 Объявляет — float4 DecalVectorHom = mul(float4(In.SvPosition.xyz,1), SvPositionToDecalForSlice);
140 Объявляет — float3 OSPosition = DecalVectorHom.xyz / DecalVectorHom.w;
144 Вызывает clip(OSPosition.xyz + 1.0f)
145 Вызывает clip(1.0f - OSPosition.xyz)
147 Объявляет — float3 TranslatedWorldPosition = SvPositionToTranslatedWorld(In.SvPosition);
149 Объявляет — float3 CameraVector = normalize(ResolvedView.TranslatedWorldCameraOrigin - TranslatedWorldPosition);
152 Объявляет — float3 DecalVector = OSPosition * 0.5f + 0.5f;
155 Объявляет — float3 SwizzlePos = DecalVector.zyx;
158 Объявляет — float2 DecalUVs = SwizzlePos.xy;
160 Объявляет — FMaterialPixelParameters MaterialParameters = MakeInitializedMaterialPixelParameters();
161 Ветка препроцессора — #if NUM_MATERIAL_TEXCOORDS
162   Цикл — for(int CoordinateIndex = 0;CoordinateIndex < NUM_MATERIAL_TEXCOORDS;CoordinateIndex++)
164     Записывает в MaterialParameters.TexCoords[CoordinateIndex] значение DecalUVs
167 Записывает в MaterialParameters.TwoSidedSign значение 1
168 Записывает в MaterialParameters.VertexColor значение 1
169 Записывает в MaterialParameters.CameraVector значение CameraVector
170 Записывает в MaterialParameters.SvPosition значение In.SvPosition
171 Записывает в MaterialParameters.ScreenPosition значение SvPositionToResolvedScreenPosition(In.SvPosition)
172 Записывает в MaterialParameters.LightVector значение SwizzlePos
174 Записывает в MaterialParameters.AbsoluteWorldPosition значение MaterialParameters.WorldPosition_NoOffsets = DFFastSubtract(TranslatedWorldPosition, PrimaryView.PreViewTranslation)
175 Записывает в MaterialParameters.WorldPosition_CamRelative значение MaterialParameters.WorldPosition_NoOffsets_CamRelative = TranslatedWorldPosition
176 Записывает в MaterialParameters.LWCData значение MakeMaterialLWCData(MaterialParameters)
178 Ветка препроцессора — #if MATERIAL_VIRTUALTEXTURE_FEEDBACK
179   Вызывает InitializeVirtualTextureFeedback(MaterialParameters.VirtualTextureFeedback)
182 Объявляет — FPixelMaterialInputs PixelMaterialInputs;
183 Вызывает CalcPixelMaterialInputs(MaterialParameters, PixelMaterialInputs)
185 Объявляет — const float DecalFading = saturate(4 - 4 * abs(SwizzlePos.z * 2 - 1)) * DecalParams.x;
187 Ветка препроцессора — #if SUBSTRATE_ENABLED && TEMPLATE_USES_SUBSTRATE
188   Объявляет — FSubstratePixelHeader SubstrateHeader = MaterialParameters.GetFrontSubstrateHeader();
189   Объявляет — const float MaterialAO = GetMaterialAmbientOcclusion(PixelMaterialInputs);
190   Записывает в SubstrateHeader.IrradianceAO.MaterialAO значение MaterialAO
192   Ветка препроцессора — #if MOBILE_SUBSTRATE_USES_BLENDABLE_GBUFFER
194     Объявляет — float3 EmissiveColor = 0.0f.xxx;
195     Объявляет — float Opacity = 0.0f;
196     Объявляет — FGBufferData DBufferData = (FGBufferData)0;
197     Если (SubstrateHeader.SubstrateTree.BSDFCount > 0)
199       Объявляет — const FSubstrateIntegrationSettings Settings = InitSubstrateIntegrationSettings(false /*bForceFullyRough*/, false /*bRoughDiffuseEnabled*/, 0, false/*bRoughnessTracking*/);
200       Объявляет — const float3 SurfaceWorldNormal = MaterialParameters.TangentToWorld[2].xyz;
201       Объявляет — FExportResult Export = SubstrateMaterialExportOut( Settings, SubstrateHeader, PixelMaterialInputs.GetFrontSubstrateData(), CameraVector, SurfaceWorldNormal, MaterialParameters.WorldPosition_CamRelative, 0.0f /*MobileShadingPathCurvature*/);
211       Объявляет — float CoverageOverBackground = Export.Coverage * DecalFading;
212       Ветка препроцессора — #if SUBSTRATE_USE_PREMULTALPHA_OVERRIDE // AlphaComposite - Premultiplied alpha blending
213         Записывает в CoverageOverBackground значение GetMaterialOpacity(PixelMaterialInputs) * DecalFading
215       Записывает в Opacity значение CoverageOverBackground
216       Записывает в EmissiveColor значение Export.EmissiveLuminance
218       Записывает в DBufferData.WorldNormal значение Export.WorldNormal
219       Записывает в DBufferData.BaseColor значение Export.BaseColor
220       Записывает в DBufferData.Metallic значение Export.Metallic
221       Записывает в DBufferData.Specular значение Export.Specular
222       Записывает в DBufferData.Roughness значение Export.Roughness
223       Записывает в DBufferData.CustomData значение 0
224       Записывает в DBufferData.IndirectIrradiance значение 0
225       Записывает в DBufferData.PrecomputedShadowFactors значение 1
226       Записывает в DBufferData.GBufferAO значение MaterialAO
227       Записывает в DBufferData.ShadingModelID значение Export.ShadingModelID
228       Записывает в DBufferData.SelectiveOutputMask значение 0
229       Записывает в DBufferData.PerObjectGBufferData значение 1
230       Записывает в DBufferData.DiffuseIndirectSampleOcclusion значение 0
231       Записывает в DBufferData.Velocity значение 0
233       Вызывает DecalCommonOutput(In, Out, EmissiveColor, Opacity, DBufferData)
236     Ветка препроцессора — #else
238       Объявляет — float Coverage = 0.0;
239       Объявляет — FSubstrateDBuffer DBufferData =(FSubstrateDBuffer)0;
240       Если (SubstrateHeader.SubstrateTree.BSDFCount > 0)
242         Объявляет — const float3 V = MaterialParameters.CameraVector;
245         Объявляет — const FSubstrateIntegrationSettings Settings = InitSubstrateIntegrationSettings(false /*bForceFullyRough*/, false /*bRoughDiffuseEnabled*/, 0, false/*bRoughnessTracking*/);
246         Вызывает SubstrateHeader.SubstrateUpdateTree(V, Settings)
249         Объявляет — float CoverageOverBackground = SubstrateHeader.SubstrateTree.BSDFs[0].Coverage * DecalFading;
250         Ветка препроцессора — #if SUBSTRATE_USE_PREMULTALPHA_OVERRIDE // AlphaComposite - Premultiplied alpha blending
251           Записывает в CoverageOverBackground значение GetMaterialOpacity(PixelMaterialInputs) * DecalFading
255         Записывает в DBufferData значение DecalCommonOutput(Out, SubstrateHeader, SubstrateHeader.SubstrateTree.BSDFs[0], DecalFading, CoverageOverBackground)
257       Объявляет — const float Opacity = DBufferData.Coverage;
258       Объявляет — const float3 EmissiveColor = DBufferData.Emissive;
262   Ветка препроцессора — #else // SUBSTRATE_ENABLED
264     Объявляет — float3 EmissiveColor = GetMaterialEmissive(PixelMaterialInputs);
266     Объявляет — float Opacity = GetMaterialOpacity(PixelMaterialInputs) * DecalFading;
268     Объявляет — FGBufferData DBufferData;
269     Записывает в DBufferData.WorldNormal значение MaterialParameters.WorldNormal
270     Записывает в DBufferData.BaseColor значение GetMaterialBaseColor(PixelMaterialInputs)
271     Записывает в DBufferData.Metallic значение GetMaterialMetallic(PixelMaterialInputs)
272     Записывает в DBufferData.Specular значение GetMaterialSpecular(PixelMaterialInputs)
273     Записывает в DBufferData.Roughness значение GetMaterialRoughness(PixelMaterialInputs)
274     Записывает в DBufferData.CustomData значение 0
275     Записывает в DBufferData.IndirectIrradiance значение 0
276     Записывает в DBufferData.PrecomputedShadowFactors значение 1
277     Записывает в DBufferData.GBufferAO значение GetMaterialAmbientOcclusion(PixelMaterialInputs)
278     Записывает в DBufferData.ShadingModelID значение SHADINGMODELID_DEFAULT_LIT
279     Записывает в DBufferData.SelectiveOutputMask значение 0
280     Записывает в DBufferData.PerObjectGBufferData значение 1
281     Записывает в DBufferData.DiffuseIndirectSampleOcclusion значение 0
282     Записывает в DBufferData.Velocity значение 0
284     Вызывает DecalCommonOutput(In, Out, EmissiveColor, Opacity, DBufferData)
287 Ветка препроцессора — #if DECAL_RENDERSTAGE == DECAL_RENDERSTAGE_MOBILE
288   Ветка препроцессора — #if DECAL_MOBILE_FORWARD_LIT
289     Записывает в Out.MRT[0].rgb значение ForwardDecalLighting( TranslatedWorldPosition, MaterialParameters.ScreenPosition.xy, MaterialParameters.ScreenPosition.w, CameraVector, MaterialParameters.TangentToWorld[2], ReflectionAboutCustomWorldNormal(MaterialParameters, MaterialParameters.WorldNormal, false), DBufferData.WorldNormal, DBufferData.Specular, DBufferData.BaseColor, DBufferData.Metallic, DBufferData.Roughness, EmissiveColor, Opacity)
306 Ветка препроцессора — #if MATERIAL_VIRTUALTEXTURE_FEEDBACK
307   Вызывает FinalizeVirtualTextureFeedback( MaterialParameters.VirtualTextureFeedback, MaterialParameters.SvPosition, View.VTFeedbackBuffer )
```

<a id="sym-918957"></a>

## FPixelShaderInOut_MainPS

Shaders/Private/DeferredDecal.usf, строка 315 · function

```
void FPixelShaderInOut_MainPS(inout FPixelShaderIn In,inout FPixelShaderOut Out)
```

Передаёт управление FPixelShaderInOut_MainPS с аргументами In, Out, 0. Сам вызов записан как отдельная инструкция.

AST · строки 315–318

```
317 Вызывает FPixelShaderInOut_MainPS(In, Out, 0)
```

<a id="sym-918958"></a>

## GetDerivedParams

Shaders/Private/DeferredLightPixelShaders.usf, строка 102 · function

```
FDerivedParams GetDerivedParams(in FInputParams Input,in float SceneDepth)
```

AST · строки 102–116

```
104 Объявляет — FDerivedParams Out;
105 Ветка препроцессора — #if LIGHT_SOURCE_SHAPE > 0
108   Объявляет — float2 ClipPosition = GetScreenPositionForProjectionType(Input.ScreenPosition.xy / Input.ScreenPosition.w, SceneDepth);
109   Записывает в Out.TranslatedWorldPosition значение mul(float4(ClipPosition, SceneDepth, 1), View.ScreenToTranslatedWorld).xyz
110   Записывает в Out.CameraVector значение GetCameraVectorFromTranslatedWorldPosition(Out.TranslatedWorldPosition)
111   Ветка препроцессора — #else
112     Записывает в Out.TranslatedWorldPosition значение Input.ScreenVector * SceneDepth + GetTranslatedWorldCameraPosFromView(Input.PixelPos)
113     Записывает в Out.CameraVector значение normalize(Input.ScreenVector)
115 Возвращает Out
```

<a id="sym-918959"></a>

## GetLightingChannelMask

Shaders/Private/DeferredLightPixelShaders.usf, строка 121 · function

```
uint GetLightingChannelMask(float2 UV)
```

AST · строки 121–130

```
123 Объявляет — uint2 IntegerUV = UV * View.BufferSizeAndInvSize.xy;
124 Объявляет — uint Out = 0xFFu;
125 Вложенное определение — IF_UBERSHADER(bLightingChannelEnabled)
129 Возвращает Out
```

<a id="sym-918960"></a>

## GetExposure

Shaders/Private/DeferredLightPixelShaders.usf, строка 132 · function

```
float GetExposure()
```

AST · строки 132–135

```
134 Возвращает View.PreExposure
```

<a id="sym-918961"></a>

## GetLightAttenuationFromShadow

Shaders/Private/DeferredLightPixelShaders.usf, строка 144 · function

```
float4 GetLightAttenuationFromShadow(in FInputParams InputParams,float SceneDepth,float3 TranslatedWorldPosition)
```

AST с фрагментами · строки 144–164

```
146 Объявляет — float4 LightAttenuation = float4(1, 1, 1, 1);
148 Ветка препроцессора — #if USE_VIRTUAL_SHADOW_MAP_MASK
149   Если (VirtualShadowMapId != INDEX_NONE)
151     Объявляет — float ShadowMask = GetVirtualShadowMapMaskForLight( ShadowMaskBits[InputParams.PixelPos], uint2(InputParams.PixelPos), SceneDepth, VirtualShadowMapId, TranslatedWorldPosition);
157     Возвращает ShadowMask.xxxx
159   Фрагмент с неоднозначным синтаксисом — else
162 Возвращает GetPerPixelLightAttenuation(InputParams.ScreenUV)
```

<a id="sym-918962"></a>

## GetAtmosphericLightTransmittance

Shaders/Private/DeferredLightPixelShaders.usf, строка 171 · function

```
float3 GetAtmosphericLightTransmittance(in float3 StableTranslatedLargeWorldPosition,in float2 ScreenUV,in float3 LightDirection)
```

AST · строки 171–181

```
174 Объявляет — const float3 PlanetCenterToWorldPos = (StableTranslatedLargeWorldPosition - View.SkyPlanetTranslatedWorldCenterAndViewHeight.xyz) * CM_TO_SKY_UNIT;
176 Объявляет — const float3 AtmosphereTransmittance = GetAtmosphereTransmittance( PlanetCenterToWorldPos, LightDirection, View.SkyAtmosphereBottomRadiusKm, View.SkyAtmosphereTopRadiusKm, View.TransmittanceLutTexture, View.TransmittanceLutTextureSampler);
180 Возвращает AtmosphereTransmittance
```

<a id="sym-918963"></a>

## GetAtmosphereAndCloudAttenuation

Shaders/Private/DeferredLightPixelShaders.usf, строка 187 · function

```
float3 GetAtmosphereAndCloudAttenuation(float3 StableTranslatedLargeWorldPosition,float2 ScreenUV)
```

AST · строки 187–207

```
189 Объявляет — float3 Out = 1;
191 Ветка препроцессора — #if USE_ATMOSPHERE_TRANSMITTANCE
192   Вложенное определение — IF_UBERSHADER(bAtmosphereTransmittanceEnabled)
198 Ветка препроцессора — #if USE_CLOUD_TRANSMITTANCE
199   Вложенное определение — IF_UBERSHADER(bCloudShadowEnabled)
206 Возвращает Out
```

<a id="sym-918964"></a>

## GetStableTranslatedLargeWorldPosition

Shaders/Private/DeferredLightPixelShaders.usf, строка 209 · function

```
float3 GetStableTranslatedLargeWorldPosition(float2 SVPos,float DeviceZ)
```

AST · строки 209–216

```
211 Объявляет — float3 StableTranslatedLargeWorldPosition = 0;
212 Ветка препроцессора — #if USE_ATMOSPHERE_TRANSMITTANCE || USE_CLOUD_TRANSMITTANCE
213   Записывает в StableTranslatedLargeWorldPosition значение SvPositionToTranslatedWorld(float4(SVPos, DeviceZ, 1.0))
215 Возвращает StableTranslatedLargeWorldPosition
```

<a id="sym-918965"></a>

## SubstrateReadPrecomputedShadowFactors

Shaders/Private/DeferredLightPixelShaders.usf, строка 222 · function

```
float4 SubstrateReadPrecomputedShadowFactors(FSubstratePixelHeader SubstratePixelHeader,int2 PixelPos)
```

AST · строки 222–234

```
224 Если (SubstratePixelHeader.HasPrecShadowMask())
226   Ветка препроцессора — #if ALLOW_STATIC_LIGHTING
227     Объявляет — float4 GBufferE = SceneTexturesStruct.GBufferETexture.Load(int3(PixelPos, 0));
228     Ветка препроцессора — #else
229       Объявляет — float4 GBufferE = 1;
231   Возвращает GBufferE
233 Возвращает SubstratePixelHeader.HasZeroPrecShadowMask() ? 0.0f : 1.0f
```

<a id="sym-918966"></a>

## UpdateLightDataColor

Shaders/Private/DeferredLightPixelShaders.usf, строка 242 · function

```
void UpdateLightDataColor(inout float3 LightDataColor,float2 InScreenPos,float2 InScreenUV,float InDeviceZ,float3 InTranslatedWorldPosition)
```

AST · строки 242–248

```
244 Объявляет — const float Attenuation = ComputeLightProfileMultiplier(InTranslatedWorldPosition, GetDeferredLightTranslatedWorldPosition(), -DeferredLightUniforms.Direction, DeferredLightUniforms.Tangent, DeferredLightUniforms.IESAtlasIndex);
245 Объявляет — const float3 AttenuationRGB = Attenuation * GetAtmosphereAndCloudAttenuation(GetStableTranslatedLargeWorldPosition(InScreenPos, InDeviceZ), InScreenUV);
247 Обновляет LightDataColor операцией *= с AttenuationRGB
```

<a id="sym-918967"></a>

## UpdateLightDataColor

Shaders/Private/DeferredLightPixelShaders.usf, строка 250 · function

```
void UpdateLightDataColor(inout float3 LightDataColor,FInputParams InputParams,float3 InTranslatedWorldPosition)
```

AST · строки 250–253

```
252 Вызывает UpdateLightDataColor(LightDataColor, InputParams.PixelPos, InputParams.ScreenUV, LookupDeviceZ(InputParams.ScreenUV), InTranslatedWorldPosition)
```

<a id="sym-918968"></a>

## GetTransmittanceDataFromTransmitttanceMask

Shaders/Private/DeferredLightPixelShaders.usf, строка 474 · function

```
FHairTransmittanceData GetTransmittanceDataFromTransmitttanceMask(FDeferredLightData LightData,FGBufferData GBufferData,FHairTransmittanceMask TransmittanceMask,float3 TranslatedWorldPosition,float3 CameraVector)
```

AST · строки 474–500

```
481 Объявляет — float3 L = float3(0, 0, 1);
482 Если (LightData.bRadialLight)
484   Записывает в L значение normalize(LightData.TranslatedWorldPosition - TranslatedWorldPosition)
486 Иначе
488   Записывает в L значение LightData.Direction
491 Объявляет — const float3 V = normalize(-CameraVector);
492 Возвращает GetHairTransmittance( V, L, GBufferData, TransmittanceMask, View.HairScatteringLUTTexture, HairScatteringLUTSampler, View.HairComponents)
```

<a id="sym-918969"></a>

## DrawFullScreenRect

Shaders/Private/DeferredLightVertexShaders.usf, строка 22 · function

```
void DrawFullScreenRect(in float4 InPosition,in float2 InTexCoord,out float4 OutPosition,out float2 OutTexCoord)
```

AST · строки 22–32

```
28 Записывает в OutPosition значение InPosition
29 Записывает в OutPosition.xy значение -1.0f + 2.0f * (PosScaleBias.zw + (InPosition.xy * PosScaleBias.xy)) * InvTargetSizeAndTextureSize.xy
30 Обновляет OutPosition.xy операцией *= с float2(1, -1)
31 Записывает в OutTexCoord.xy значение (UVScaleBias.zw + (InTexCoord.xy * UVScaleBias.xy)) * InvTargetSizeAndTextureSize.zw
```

<a id="sym-918970"></a>

## DistanceFromCameraFade

Shaders/Private/DeferredLightingCommon.ush, строка 38 · function

```
float DistanceFromCameraFade(float SceneDepth,FDeferredLightData LightData)
```

AST · строки 38–43

```
41 Объявляет — float Fade = saturate(SceneDepth * LightData.DistanceFadeMAD.x + LightData.DistanceFadeMAD.y);
42 Возвращает Fade * Fade
```

<a id="sym-918971"></a>

## ShadowRayCast

Shaders/Private/DeferredLightingCommon.ush, строка 48 · function

```
float ShadowRayCast(float3 RayOriginTranslatedWorld,float3 RayDirection,float RayLength,int NumSteps,float Dither,bool bHairNoShadowLight,out bool bOutHitCastContactShadow)
```

AST · строки 48–83

```
53 Объявляет — const float CompareToleranceScale = 2.0f;
55 Объявляет — float2 HitUV;
56 Объявляет — float HitDistance = CastScreenSpaceShadowRay(RayOriginTranslatedWorld, RayDirection, RayLength, NumSteps, Dither, CompareToleranceScale, bHairNoShadowLight, HitUV);
58 Записывает в bOutHitCastContactShadow значение false
59 Если (HitDistance > 0.0)
61   Ветка препроцессора — #if SHADING_PATH_MOBILE
62     Объявляет — const uint2 HitPixelCoord = uint2(HitUV * View.BufferSizeAndInvSize.xy);
63     Объявляет — FGBufferData SampleGBuffer = MobileFetchAndDecodeGBuffer(HitUV, HitPixelCoord);
64     Записывает в bOutHitCastContactShadow значение CastContactShadow(SampleGBuffer)
65     Ветка препроцессора — #else
66       Ветка препроцессора — #if SUBSTRATE_GBUFFER_FORMAT==1
67         Ветка препроцессора — #if SUBSTRATE_RAYCAST_ENABLED && SUBSTRATE_MATERIALCONTAINER_IS_VIEWRESOURCE
68           Объявляет — uint2 PixelPos = View.ViewRectMin.xy + View.ViewSizeAndInvSize.xy * HitUV;
69           Объявляет — FSubstrateAddressing SubstrateAddressing = GetSubstratePixelDataByteOffset(PixelPos, uint2(View.BufferSizeAndInvSize.xy), SubstrateRayCast.MaxBytesPerPixel);
70           Объявляет — FSubstratePixelHeader SubstratePixelHeader = UnpackSubstrateHeaderIn(SubstrateRayCast.MaterialTextureArray, SubstrateAddressing, SubstrateRayCast.TopLayerTexture);
73           Записывает в bOutHitCastContactShadow значение SubstratePixelHeader.DoesCastContactShadow() && SubstratePixelHeader.SubstrateGetBSDFType() != SUBSTRATE_BSDF_TYPE_EYE
75         Ветка препроцессора — #else
76           Объявляет — FGBufferData SampleGBuffer = GetGBufferData(HitUV);
77           Записывает в bOutHitCastContactShadow значение CastContactShadow(SampleGBuffer)
82 Возвращает HitDistance
```

<a id="sym-918972"></a>

## GetShadowTermsBase

Shaders/Private/DeferredLightingCommon.ush, строка 90 · function

```
void GetShadowTermsBase(float SceneDepth,half4 PrecomputedShadowFactors,FDeferredLightData LightData,half4 LightAttenuation,inout FShadowTerms OutShadow)
```

AST с фрагментами · строки 90–149

```
97 Объявляет — BRANCH if (LightData.ShadowedBits)
109 Ветка препроцессора — #if ALLOW_STATIC_LIGHTING
110   Объявляет — half UsesStaticShadowMap = dot(LightData.ShadowMapChannelMask, half4(1, 1, 1, 1));
111   Объявляет — half StaticShadowing = lerp(1, dot(PrecomputedShadowFactors, LightData.ShadowMapChannelMask), UsesStaticShadowMap);
112   Ветка препроцессора — #else
113     Объявляет — half StaticShadowing = 1.0f;
116 Если (LightData.bRadialLight || SHADING_PATH_MOBILE)
120   Записывает в OutShadow.SurfaceShadow значение LightAttenuation.z * StaticShadowing
123   Записывает в OutShadow.TransmissionShadow значение LightAttenuation.w * StaticShadowing
125   Записывает в OutShadow.TransmittanceOrOpticalThickness значение LightAttenuation.w
127 Иначе
133   Объявляет — float DynamicShadowFraction = DistanceFromCameraFade(SceneDepth, LightData);
135   Записывает в OutShadow.SurfaceShadow значение lerp(LightAttenuation.x, StaticShadowing, DynamicShadowFraction)
137   Записывает в OutShadow.TransmissionShadow значение min(lerp(LightAttenuation.y, StaticShadowing, DynamicShadowFraction), LightAttenuation.w)
139   Обновляет OutShadow.SurfaceShadow операцией *= с LightAttenuation.z
140   Обновляет OutShadow.TransmissionShadow операцией *= с LightAttenuation.z
143   Записывает в OutShadow.TransmittanceOrOpticalThickness значение min(LightAttenuation.y, LightAttenuation.w)
147 Записывает в OutShadow.HairTransmittance значение LightData.HairTransmittance
148 Записывает в OutShadow.HairTransmittance.OpaqueVisibility значение OutShadow.SurfaceShadow
```

<a id="sym-918973"></a>

## ApplyContactShadowWithShadowTerms

Shaders/Private/DeferredLightingCommon.ush, строка 151 · function

```
void ApplyContactShadowWithShadowTerms(float SceneDepth,uint ShadingModelID,float ContactShadowOpacity,FDeferredLightData LightData,float3 TranslatedWorldPosition,half3 L,float Dither,inout FShadowTerms OutShadow)
```

AST с фрагментами · строки 151–225

```
161 Ветка препроцессора — #if SUPPORT_CONTACT_SHADOWS
163   Объявляет — float ContactShadowLength = 0.0f;
164   Объявляет — const float ContactShadowLengthScreenScale = GetScreenRayLengthMultiplierForProjectionType(SceneDepth).y;
166   Объявляет — FLATTEN if (LightData.ShadowedBits > 1 && LightData.ContactShadowLength > 0)
169   Записывает в ContactShadowLength значение LightData.ContactShadowLength * (LightData.ContactShadowLengthInWS ? 1.0f : ContactShadowLengthScreenScale)
172   Если (LightData.ShadowedBits < 2 && (ShadingModelID == SHADINGMODELID_HAIR))
174     Записывает в ContactShadowLength значение 0.2 * ContactShadowLengthScreenScale
177   Если (ShadingModelID == SHADINGMODELID_EYE)
179     Записывает в ContactShadowLength значение 0.5
183   Ветка препроцессора — #if MATERIAL_CONTACT_SHADOWS
184     Записывает в ContactShadowLength значение 0.2 * ContactShadowLengthScreenScale
187   Объявляет — BRANCH if (ContactShadowLength > 0.0)
190   Объявляет — bool bHitCastContactShadow = false;
191   Объявляет — bool bHairNoShadowLight = ShadingModelID == SHADINGMODELID_HAIR && !LightData.ShadowedBits;
192   Объявляет — float HitDistance = ShadowRayCast( TranslatedWorldPosition, L, ContactShadowLength, 8, Dither, bHairNoShadowLight, bHitCastContactShadow );
194   Если ( HitDistance > 0.0 )
196     Объявляет — float ContactShadowOcclusion = bHitCastContactShadow ? LightData.ContactShadowCastingIntensity : LightData.ContactShadowNonCastingIntensity;
200     Объявляет — BRANCH if (ContactShadowOcclusion > 0.0 && IsSubsurfaceModel(ShadingModelID) && ShadingModelID != SHADINGMODELID_HAIR && ShadingModelID != SHADINGMODELID_EYE && ShadingModelID != SHADINGMODELID_SUBSURFACE_PROFILE)
210     Объявляет — float Density = SubsurfaceDensityFromOpacity(ContactShadowOpacity);
211     Обновляет ContactShadowOcclusion операцией *= с 1.0 - saturate( exp( -Density * HitDistance ) )
214     Объявляет — float ContactShadow = 1.0 - ContactShadowOcclusion;
216     Обновляет OutShadow.SurfaceShadow операцией *= с ContactShadow
217     Обновляет OutShadow.TransmissionShadow операцией *= с ContactShadow
221   Записывает в OutShadow.HairTransmittance значение LightData.HairTransmittance
222   Записывает в OutShadow.HairTransmittance.OpaqueVisibility значение OutShadow.SurfaceShadow
```

<a id="sym-918974"></a>

## GetShadowTerms

Shaders/Private/DeferredLightingCommon.ush, строка 227 · function

```
void GetShadowTerms(float SceneDepth,half4 PrecomputedShadowFactors,uint ShadingModelID,float ContactShadowOpacity,FDeferredLightData LightData,float3 TranslatedWorldPosition,half3 L,half4 LightAttenuation,float Dither,inout FShadowTerms OutShadow)
```

AST · строки 227–244

```
240 Вызывает GetShadowTermsBase(SceneDepth, PrecomputedShadowFactors, LightData, LightAttenuation, OutShadow)
243 Вызывает ApplyContactShadowWithShadowTerms (SceneDepth, ShadingModelID, ContactShadowOpacity, LightData, TranslatedWorldPosition, L, Dither, OutShadow)
```

<a id="sym-918975"></a>

## GetLocalLightAttenuation

Shaders/Private/DeferredLightingCommon.ush, строка 246 · function

```
float GetLocalLightAttenuation(float3 TranslatedWorldPosition,FDeferredLightData LightData,inout float3 ToLight,inout float3 L)
```

AST · строки 246–286

```
252 Записывает в ToLight значение LightData.TranslatedWorldPosition - TranslatedWorldPosition
254 Объявляет — float DistanceSqr = dot( ToLight, ToLight );
255 Записывает в L значение ToLight * rsqrt( DistanceSqr )
257 Объявляет — float LightMask;
258 Если (LightData.bInverseSquared)
260   Записывает в LightMask значение Square( saturate( 1 - Square( DistanceSqr * Square(LightData.InvRadius) ) ) )
262   Ветка препроцессора — #if SHADING_PATH_MOBILE && TRANSLUCENCY_SH_LIGHTING
263     Если (!LightData.bRectLight)
265       Обновляет LightMask операцией *= с 1.0f / (DistanceSqr + 1.0f)
269 Иначе
271   Записывает в LightMask значение RadialAttenuation(ToLight * LightData.InvRadius, LightData.FalloffExponent)
274 Если (LightData.bSpotLight)
276   Обновляет LightMask операцией *= с SpotAttenuation(L, -LightData.Direction, LightData.SpotAngles)
279 Если ( LightData.bRectLight )
282   Записывает в LightMask значение dot( LightData.Direction, L ) < 0 ? 0 : LightMask
285 Возвращает LightMask
```

<a id="sym-918976"></a>

## GetRect

Shaders/Private/DeferredLightingCommon.ush, строка 290 · function

```
FRect GetRect(float3 ToLight,FDeferredLightData LightData)
```

Возвращает результат GetRect с аргументами  ToLight, LightData.Direction, LightData.Tangent, LightData.SourceRadius, LightData.SourceLength, LightData.RectLightData.BarnCosAngle, LightData.RectLightData.BarnLength, RECLIGHT_BARNDOOR. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 290–301

```
292 Возвращает GetRect( ToLight, LightData.Direction, LightData.Tangent, LightData.SourceRadius, LightData.SourceLength, LightData.RectLightData.BarnCosAngle, LightData.RectLightData.BarnLength, RECLIGHT_BARNDOOR)
```

<a id="sym-918977"></a>

## GetCapsule

Shaders/Private/DeferredLightingCommon.ush, строка 303 · function

```
FCapsuleLight GetCapsule(float3 ToLight,FDeferredLightData LightData)
```

AST · строки 303–313

```
305 Объявляет — FCapsuleLight Capsule;
306 Записывает в Capsule.Length значение LightData.SourceLength
307 Записывает в Capsule.Radius значение LightData.SourceRadius
308 Записывает в Capsule.SoftRadius значение LightData.SoftSourceRadius
309 Записывает в Capsule.DistBiasSqr значение 1
310 Записывает в Capsule.LightPos[0] значение ToLight - 0.5 * Capsule.Length * LightData.Tangent
311 Записывает в Capsule.LightPos[1] значение ToLight + 0.5 * Capsule.Length * LightData.Tangent
312 Возвращает Capsule
```

<a id="sym-918978"></a>

## AccumulateDynamicLighting

Shaders/Private/DeferredLightingCommon.ush, строка 316 · function

```
FLightAccumulator AccumulateDynamicLighting(float3 TranslatedWorldPosition,half3 CameraVector,FGBufferData GBuffer,half AmbientOcclusion,FDeferredLightData LightData,half4 LightAttenuation,float Dither,uint2 SVPos,inout float SurfaceShadow)
```

AST с фрагментами · строки 316–437

```
321 Объявляет — FLightAccumulator LightAccumulator = (FLightAccumulator)0;
323 Объявляет — half3 V = -CameraVector;
324 Объявляет — half3 N = GBuffer.WorldNormal;
325 Объявляет — BRANCH if( GBuffer.ShadingModelID == SHADINGMODELID_CLEAR_COAT && CLEAR_COAT_BOTTOM_NORMAL)
327 Объявляет — const float2 oct1 = ((float2(GBuffer.CustomData.a, GBuffer.CustomData.z) * 4) - (512.0/255.0)) + UnitVectorToOctahedron(GBuffer.WorldNormal);
328 Записывает в N значение OctahedronToUnitVector(oct1)
331 Объявляет — float3 L = LightData.Direction;
332 Объявляет — float3 ToLight = L;
333 Объявляет — float3 MaskedLightColor = LightData.Color;
334 Объявляет — float LightMask = 1;
335 Если (LightData.bRadialLight)
337   Записывает в LightMask значение GetLocalLightAttenuation( TranslatedWorldPosition, LightData, ToLight, L )
338   Обновляет MaskedLightColor операцией *= с LightMask
341 Обновляет LightAccumulator.EstimatedCost операцией += с 0.3f
343 Объявляет — BRANCH if( LightMask > 0 )
346 Объявляет — FShadowTerms Shadow;
347 Записывает в Shadow.SurfaceShadow значение AmbientOcclusion
348 Записывает в Shadow.TransmissionShadow значение 1
349 Записывает в Shadow.TransmittanceOrOpticalThickness значение 1
350 Записывает в Shadow.HairTransmittance.OpaqueVisibility значение 1
351 Объявляет — const float ContactShadowOpacity = GBuffer.CustomData.a;
352 Вызывает GetShadowTerms(GBuffer.Depth, GBuffer.PrecomputedShadowFactors, GBuffer.ShadingModelID, ContactShadowOpacity, LightData, TranslatedWorldPosition, L, LightAttenuation, Dither, Shadow)
354 Записывает в SurfaceShadow значение Shadow.SurfaceShadow
356 Обновляет LightAccumulator.EstimatedCost операцией += с 0.3f
358 Ветка препроцессора — #if !COMPILER_FXC // Work around "error X3524: duplicate attribute branch" in cases where this branch is constant
359   Фрагмент с неоднозначным синтаксисом — BRANCH
361 Если ( Shadow.SurfaceShadow + Shadow.TransmissionShadow > 0 )
363   Объявляет — const bool bNeedsSeparateSubsurfaceLightAccumulation = UseSubsurfaceProfile(GBuffer.ShadingModelID);
365   Ветка препроцессора — #if NON_DIRECTIONAL_DIRECT_LIGHTING
366     Объявляет — float Lighting;
368     Если ( LightData.bRectLight )
370       Объявляет — FRect Rect = GetRect( ToLight, LightData );
372       Записывает в Lighting значение IntegrateLight( Rect )
374     Иначе
376       Объявляет — FCapsuleLight Capsule = GetCapsule( ToLight, LightData );
378       Записывает в Lighting значение IntegrateLight( Capsule, LightData.bInverseSquared )
381     Объявляет — float3 LightingDiffuse = Diffuse_Lambert( GBuffer.DiffuseColor ) * Lighting;
382     Вызывает LightAccumulator_AddSplit(LightAccumulator, LightingDiffuse, 0.0f, 0, MaskedLightColor * Shadow.SurfaceShadow, bNeedsSeparateSubsurfaceLightAccumulation)
383     Ветка препроцессора — #else
384       Объявляет — FDirectLighting Lighting;
386       Если (LightData.bRectLight)
388         Объявляет — FRect Rect = GetRect( ToLight, LightData );
389         Объявляет — const FRectTexture SourceTexture = ConvertToRectTexture(LightData);
391         Ветка препроцессора — #if REFERENCE_QUALITY
392           Записывает в Lighting значение IntegrateBxDF( GBuffer, N, V, Rect, Shadow, SourceTexture, SVPos )
393           Ветка препроцессора — #else
394             Записывает в Lighting значение IntegrateBxDF( GBuffer, N, V, Rect, Shadow, SourceTexture)
397       Иначе
399         Объявляет — FCapsuleLight Capsule = GetCapsule( ToLight, LightData );
401         Ветка препроцессора — #if REFERENCE_QUALITY
402           Записывает в Lighting значение IntegrateBxDF( GBuffer, N, V, Capsule, Shadow, SVPos )
403           Ветка препроцессора — #else
404             Записывает в Lighting значение IntegrateBxDF( GBuffer, N, V, Capsule, Shadow, LightData.bInverseSquared )
408       Обновляет Lighting.Specular операцией *= с LightData.SpecularScale
409       Обновляет Lighting.Diffuse операцией *= с LightData.DiffuseScale
410       Обновляет Lighting.Transmission операцией *= с LightData.DiffuseScale
412       Ветка препроцессора — #if USE_LIGHT_FUNCTION_ATLAS
413         Обновляет MaskedLightColor операцией *= с GetLocalLightFunctionCommon(TranslatedWorldPosition, LightData.LightFunctionAtlasLightIndex)
416       Вызывает LightAccumulator_AddSplit( LightAccumulator, Lighting.Diffuse, Lighting.Specular, Lighting.Diffuse, MaskedLightColor * Shadow.SurfaceShadow, bNeedsSeparateSubsurfaceLightAccumulation )
419       Объявляет — bool bOutputSpecularOnly = false;
420       Ветка препроцессора — #if USE_TRANSMISSION && ALLOW_SSS_MATERIAL_OVERRIDE && ALLOW_SSS_MATERIAL_CHECKERBOARD_OVERRIDE
421         Если (View.bSubsurfacePostprocessEnabled > 0 && View.bCheckerboardSubsurfaceProfileRendering > 0 && bNeedsSeparateSubsurfaceLightAccumulation)
423           Записывает в bOutputSpecularOnly значение !CheckerFromPixelPos(SVPos)
427       Если (!bOutputSpecularOnly)
429         Вызывает LightAccumulator_AddSplit( LightAccumulator, Lighting.Transmission, 0.0f, Lighting.Transmission, MaskedLightColor * Shadow.TransmissionShadow, bNeedsSeparateSubsurfaceLightAccumulation )
432       Обновляет LightAccumulator.EstimatedCost операцией += с 0.4f
436 Возвращает LightAccumulator
```

<a id="sym-918979"></a>

## GetDynamicLightingSplit

Shaders/Private/DeferredLightingCommon.ush, строка 441 · function

```
FDeferredLightingSplit GetDynamicLightingSplit(float3 TranslatedWorldPosition,float3 CameraVector,FGBufferData GBuffer,float AmbientOcclusion,FDeferredLightData LightData,float4 LightAttenuation,float Dither,uint2 SVPos,inout float SurfaceShadow)
```

AST · строки 441–448

```
446 Объявляет — FLightAccumulator LightAccumulator = AccumulateDynamicLighting(TranslatedWorldPosition, CameraVector, GBuffer, AmbientOcclusion, LightData, LightAttenuation, Dither, SVPos, SurfaceShadow);
447 Возвращает LightAccumulator_GetResultSplit(LightAccumulator)
```

<a id="sym-918980"></a>

## GetDynamicLighting

Shaders/Private/DeferredLightingCommon.ush, строка 451 · function

```
float4 GetDynamicLighting(float3 TranslatedWorldPosition,float3 CameraVector,FGBufferData GBuffer,float AmbientOcclusion,FDeferredLightData LightData,float4 LightAttenuation,float Dither,uint2 SVPos,inout float SurfaceShadow)
```

AST · строки 451–462

```
456 Объявляет — FDeferredLightingSplit SplitLighting = GetDynamicLightingSplit( TranslatedWorldPosition, CameraVector, GBuffer, AmbientOcclusion, LightData, LightAttenuation, Dither, SVPos, SurfaceShadow);
461 Возвращает SplitLighting.SpecularLighting + SplitLighting.DiffuseLighting
```

<a id="sym-918981"></a>

## GetSimpleDynamicLighting

Shaders/Private/DeferredLightingCommon.ush, строка 469 · function

```
float3 GetSimpleDynamicLighting(float3 TranslatedWorldPosition,float3 CameraVector,float3 WorldNormal,float AmbientOcclusion,float3 DiffuseColor,float3 SpecularColor,float Roughness,FSimpleDeferredLightData LightData)
```

AST с фрагментами · строки 469–512

```
471 Объявляет — float3 V = -CameraVector;
472 Объявляет — float3 N = WorldNormal;
473 Объявляет — float3 ToLight = LightData.TranslatedWorldPosition - TranslatedWorldPosition;
474 Объявляет — float DistanceAttenuation = 1;
476 Объявляет — float DistanceSqr = dot( ToLight, ToLight );
477 Объявляет — float3 L = ToLight * rsqrt( DistanceSqr );
478 Объявляет — float NoL = saturate( dot( N, L ) );
480 Если (LightData.bInverseSquared)
483   Записывает в DistanceAttenuation значение 1 / ( DistanceSqr + 1 )
485   Объявляет — float LightRadiusMask = Square( saturate( 1 - Square( DistanceSqr * Square(LightData.InvRadius) ) ) );
486   Обновляет DistanceAttenuation операцией *= с LightRadiusMask
488 Иначе
490   Записывает в DistanceAttenuation значение RadialAttenuation(ToLight * LightData.InvRadius, LightData.FalloffExponent)
493 Объявляет — float3 OutLighting = 0;
495 Объявляет — BRANCH if (DistanceAttenuation > 0)
498 Объявляет — const float3 LightColor = LightData.Color;
501 Объявляет — float Attenuation = DistanceAttenuation * AmbientOcclusion;
503 Ветка препроцессора — #if NON_DIRECTIONAL_DIRECT_LIGHTING
504   Объявляет — float3 VolumeLighting = Diffuse_Lambert(DiffuseColor);
505   Обновляет OutLighting операцией += с LightColor * Attenuation * VolumeLighting
506   Ветка препроцессора — #else
507     Обновляет OutLighting операцией += с LightColor * (NoL * Attenuation) * SimpleShading(DiffuseColor, SpecularColor, max(Roughness, .04f), L, V, N)
511 Возвращает OutLighting
```

<a id="sym-918982"></a>

## GetIrradianceForLight

Shaders/Private/DeferredLightingCommon.ush, строка 514 · function

```
float3 GetIrradianceForLight(FDeferredLightData LightData,float3 WorldNormal,float3 TranslatedWorldPosition,bool bSupportRectLight)
```

AST · строки 514–557

```
516 Объявляет — float3 LightColor = LightData.Color;
517 Объявляет — float3 L = LightData.Direction;
518 Объявляет — float3 ToLight = L;
519 Объявляет — float3 AreaLightFalloffColor = 1;
520 Объявляет — float CombinedAttenuation = 1;
521 Объявляет — float NoL = saturate(dot(WorldNormal, L));
523 Если (LightData.bRadialLight)
525   Объявляет — FAreaLight AreaLight = InitAreaLight();
526   Объявляет — float LightMask = GetLocalLightAttenuation(TranslatedWorldPosition, LightData, ToLight, L);
528   Объявляет — float Attenuation = 0.0f;
529   Объявляет — float Roughness = 1;
530   Объявляет — float3 V = float3(1, 0, 0);
532   Если (bSupportRectLight && LightData.bRectLight)
534     Объявляет — FRect Rect = GetRect(ToLight, LightData);
535     Записывает в Attenuation значение IntegrateLight(Rect)
537     Если (IsRectVisible(Rect))
539       Объявляет — const FRectTexture SourceTexture = ConvertToRectTexture(LightData);
540       Записывает в AreaLight значение CreateAreaLight(Roughness, WorldNormal, V, Rect, SourceTexture)
543   Иначе
545     Объявляет — FCapsuleLight Capsule = GetCapsule(ToLight, LightData);
546     Записывает в Capsule.DistBiasSqr значение 0
547     Записывает в AreaLight значение CreateAreaLight(Roughness, WorldNormal, V, Capsule, LightData.bInverseSquared)
548     Записывает в Attenuation значение IntegrateLight(Capsule, LightData.bInverseSquared)
551   Записывает в CombinedAttenuation значение Attenuation * LightMask
552   Записывает в AreaLightFalloffColor значение AreaLight.FalloffColor
553   Записывает в NoL значение AreaLight.NoL
556 Возвращает LightColor * AreaLightFalloffColor * (CombinedAttenuation * NoL * LightData.DiffuseScale)
```

<a id="sym-918983"></a>

## GetSpotLightVolumetricSoftFading

Shaders/Private/DeferredLightingCommon.ush, строка 559 · function

```
float GetSpotLightVolumetricSoftFading(in const FDeferredLightData LightData,float LightVolumetricSoftFadeDistance,in float3 ToLight)
```

AST · строки 559–578

```
561 Объявляет — const float CosOuterCone = LightData.SpotAngles.x;
562 Если (CosOuterCone > 0)
564   Объявляет — const float SinOuterCone = sqrt(1 - CosOuterCone * CosOuterCone);
565   Объявляет — const float TanOuterCone = SinOuterCone / CosOuterCone;
567   Объявляет — const float DistanceAlongSpotDir = dot(LightData.Direction, ToLight);
568   Объявляет — const float ApertureAtProjectedDistance = DistanceAlongSpotDir * TanOuterCone;
569   Объявляет — const float DistanceFromProjected = length(ToLight - LightData.Direction * DistanceAlongSpotDir);
571   Объявляет — const float Diff = ApertureAtProjectedDistance - DistanceFromProjected;
572   Если (Diff < LightVolumetricSoftFadeDistance)
574     Возвращает saturate(Diff / LightVolumetricSoftFadeDistance)
577 Возвращает 1.0f
```

<a id="sym-918984"></a>

## GetRectLightVolumetricSoftFading

Shaders/Private/DeferredLightingCommon.ush, строка 580 · function

```
float GetRectLightVolumetricSoftFading(in const FDeferredLightData LightData,in FRect Rect,in float LightVolumetricSoftFadeDistance,in float3 ToLight)
```

AST · строки 580–646

```
582 Объявляет — const float LightVolumetricSoftFadeDistanceInv = 1.0f / LightVolumetricSoftFadeDistance;
583 Объявляет — float FinalFadeOut = 1.0f;
586 Объявляет — const float DistanceToPlane = dot(LightData.Direction, ToLight);
587 Обновляет FinalFadeOut операцией *= с saturate(DistanceToPlane * LightVolumetricSoftFadeDistanceInv)
589 Объявляет — float3 LocalToLight = mul(Rect.Axis, ToLight);
591 Объявляет — const float BarnLength = LightData.RectLightData.BarnLength;
592 Объявляет — const float CosTheta = LightData.RectLightData.BarnCosAngle;
593 Объявляет — const float SinTheta = sqrt(1.0f - CosTheta * CosTheta);
594 Объявляет — const float BarnLengthOrtho = BarnLength * CosTheta;
596 Объявляет — const float FadeFroxelCount = 4.0f;
597 Если (DistanceToPlane < (BarnLengthOrtho + FadeFroxelCount * LightVolumetricSoftFadeDistance))
600   Объявляет — float BarnDoorTipFadeOut = saturate((DistanceToPlane - BarnLengthOrtho) / (FadeFroxelCount * LightVolumetricSoftFadeDistance));
602   Записывает в BarnDoorTipFadeOut значение lerp(BarnDoorTipFadeOut, 1.0f, 1.0f - saturate(BarnLength * LightVolumetricSoftFadeDistanceInv))
604   Объявляет — const float2 Extent = float2(LightData.SourceRadius, LightData.SourceLength);
605   Объявляет — float BarnDoorFadeOut = 1.0f;
607   Объявляет — float3 PlaneO = float3(Extent.x, 0.0f, 0.0f);
608   Объявляет — float3 PlaneN = float3(-CosTheta, 0.0f, SinTheta);
609   Объявляет — float4 PlanePosX = float4(PlaneN, -dot(PlaneO, PlaneN));
611   Объявляет — float d = dot(PlanePosX, float4(LocalToLight, 1.0f));
612   Обновляет BarnDoorFadeOut операцией *= с saturate(d * LightVolumetricSoftFadeDistanceInv)
616   Объявляет — float3 PlaneO = float3(-Extent.x, 0.0f, 0.0f);
617   Объявляет — float3 PlaneN = float3(CosTheta, 0.0f, SinTheta);
618   Объявляет — float4 PlaneNegX = float4(PlaneN, -dot(PlaneO, PlaneN));
620   Объявляет — float d = dot(PlaneNegX, float4(LocalToLight, 1.0f));
621   Обновляет BarnDoorFadeOut операцией *= с saturate(d * LightVolumetricSoftFadeDistanceInv)
625   Объявляет — float3 PlaneO = float3(0.0f, Extent.y, 0.0f);
626   Объявляет — float3 PlaneN = float3(0.0f, -CosTheta, SinTheta);
627   Объявляет — float4 PlanePosY = float4(PlaneN, -dot(PlaneO, PlaneN));
629   Объявляет — float d = dot(PlanePosY, float4(LocalToLight, 1.0f));
630   Обновляет BarnDoorFadeOut операцией *= с saturate(d * LightVolumetricSoftFadeDistanceInv)
634   Объявляет — float3 PlaneO = float3(0.0f, -Extent.y, 0.0f);
635   Объявляет — float3 PlaneN = float3(0.0f, CosTheta, SinTheta);
636   Объявляет — float4 PlaneNegY = float4(PlaneN, -dot(PlaneO, PlaneN));
638   Объявляет — float d = dot(PlaneNegY, float4(LocalToLight, 1.0f));
639   Обновляет BarnDoorFadeOut операцией *= с saturate(d * LightVolumetricSoftFadeDistanceInv)
642   Обновляет FinalFadeOut операцией *= с lerp(BarnDoorFadeOut, 1.0f, BarnDoorTipFadeOut)
645 Возвращает FinalFadeOut
```

<a id="sym-918985"></a>

## SampleDeviceZFromSceneTextures

Shaders/Private/DeferredShadingCommon.ush, строка 64 · function

```
float SampleDeviceZFromSceneTextures(float2 UV)
```

AST · строки 64–67

```
66 Возвращает SceneDepthTexture.SampleLevel(SceneDepthTextureSampler, UV, 0).r
```

<a id="sym-918986"></a>

## RGBToYCoCg

Shaders/Private/DeferredShadingCommon.ush, строка 77 · function

```
float3 RGBToYCoCg(float3 RGB)
```

AST · строки 77–85

```
79 Объявляет — float Y = dot( RGB, float3( 1, 2, 1 ) ) * 0.25;
80 Объявляет — float Co = dot( RGB, float3( 2, 0, -2 ) ) * 0.25 + ( 0.5 * 256.0 / 255.0 );
81 Объявляет — float Cg = dot( RGB, float3( -1, 2, -1 ) ) * 0.25 + ( 0.5 * 256.0 / 255.0 );
83 Объявляет — float3 YCoCg = float3( Y, Co, Cg );
84 Возвращает YCoCg
```

<a id="sym-918987"></a>

## YCoCgToRGB

Shaders/Private/DeferredShadingCommon.ush, строка 87 · function

```
float3 YCoCgToRGB(float3 YCoCg)
```

AST · строки 87–99

```
89 Объявляет — float Y = YCoCg.x;
90 Объявляет — float Co = YCoCg.y - ( 0.5 * 256.0 / 255.0 );
91 Объявляет — float Cg = YCoCg.z - ( 0.5 * 256.0 / 255.0 );
93 Объявляет — float R = Y + Co - Cg;
94 Объявляет — float G = Y + Cg;
95 Объявляет — float B = Y - Co - Cg;
97 Объявляет — float3 RGB = float3( R, G, B );
98 Возвращает RGB
```

<a id="sym-918988"></a>

## Pack1212To888

Shaders/Private/DeferredShadingCommon.ush, строка 101 · function

```
float3 Pack1212To888(float2 x)
```

AST · строки 101–117

```
104 Ветка препроцессора — #if 0
105   Объявляет — uint2 x1212 = (uint2)( x * 4095.0 );
106   Объявляет — uint2 High = x1212 >> 8;
107   Объявляет — uint2 Low = x1212 & 255;
108   Объявляет — uint3 x888 = uint3( Low, High.x | (High.y << 4) );
109   Возвращает x888 / 255.0
110   Ветка препроцессора — #else
111     Объявляет — float2 x1212 = floor( x * 4095 );
112     Объявляет — float2 High = floor( x1212 / 256 );
113     Объявляет — float2 Low = x1212 - High * 256;
114     Объявляет — float3 x888 = float3( Low, High.x + High.y * 16 );
115     Возвращает saturate( x888 / 255 )
```

<a id="sym-918989"></a>

## Pack888To1212

Shaders/Private/DeferredShadingCommon.ush, строка 119 · function

```
float2 Pack888To1212(float3 x)
```

AST · строки 119–135

```
122 Ветка препроцессора — #if 0
123   Объявляет — uint3 x888 = (uint3)( x * 255.0 );
124   Объявляет — uint High = x888.z >> 4;
125   Объявляет — uint Low = x888.z & 15;
126   Объявляет — uint2 x1212 = x888.xy | uint2( Low << 8, High << 8 );
127   Возвращает x1212 / 4095.0
128   Ветка препроцессора — #else
129     Объявляет — float3 x888 = floor( x * 255 );
130     Объявляет — float High = floor( x888.z / 16 );
131     Объявляет — float Low = x888.z - High * 16;
132     Объявляет — float2 x1212 = x888.xy + float2( Low, High ) * 256;
133     Возвращает saturate( x1212 / 4095 )
```

<a id="sym-918990"></a>

## EncodeNormal

Shaders/Private/DeferredShadingCommon.ush, строка 137 · function

```
float3 EncodeNormal(float3 N)
```

AST · строки 137–141

```
139 Возвращает N * 0.5 + 0.5
```

<a id="sym-918991"></a>

## DecodeNormal

Shaders/Private/DeferredShadingCommon.ush, строка 143 · function

```
float3 DecodeNormal(float3 N)
```

AST · строки 143–147

```
145 Возвращает N * 2 - 1
```

<a id="sym-918992"></a>

## EncodeNormal

Shaders/Private/DeferredShadingCommon.ush, строка 149 · function

```
void EncodeNormal(inout float3 N,out uint Face)
```

AST · строки 149–176

```
151 Ветка препроцессора — #if 1
152   Объявляет — uint Axis = 2;
153   Если ( abs(N.x) >= abs(N.y) && abs(N.x) >= abs(N.z) )
155     Записывает в Axis значение 0
157   Иначе
157     Если ( abs(N.y) > abs(N.z) )
159       Записывает в Axis значение 1
161   Записывает в Face значение Axis * 2
162   Ветка препроцессора — #else
164     Записывает в Face значение v_cubeid_f32( N )
165     Объявляет — uint Axis = Face >> 1;
168 Записывает в N значение Axis == 0 ? N.yzx : N
169 Записывает в N значение Axis == 1 ? N.xzy : N
171 Объявляет — float MaxAbs = 1.0 / sqrt(2.0);
173 Обновляет Face операцией += с N.z > 0 ? 0 : 1
174 Обновляет N.xy операцией *= с N.z > 0 ? 1 : -1
175 Записывает в N.xy значение N.xy * (0.5 / MaxAbs) + 0.5
```

<a id="sym-918993"></a>

## DecodeNormal

Shaders/Private/DeferredShadingCommon.ush, строка 178 · function

```
void DecodeNormal(inout float3 N,in uint Face)
```

AST · строки 178–190

```
180 Объявляет — uint Axis = Face >> 1;
182 Объявляет — float MaxAbs = 1.0 / sqrt(2.0);
184 Записывает в N.xy значение N.xy * (2 * MaxAbs) - (1 * MaxAbs)
185 Записывает в N.z значение sqrt( 1 - dot( N.xy, N.xy ) )
187 Записывает в N значение Axis == 0 ? N.zxy : N
188 Записывает в N значение Axis == 1 ? N.xzy : N
189 Обновляет N операцией *= с (Face & 1) ? -1 : 1
```

<a id="sym-918994"></a>

## EncodeBaseColor

Shaders/Private/DeferredShadingCommon.ush, строка 192 · function

```
float3 EncodeBaseColor(float3 BaseColor)
```

AST · строки 192–196

```
195 Возвращает BaseColor
```

<a id="sym-918995"></a>

## DecodeBaseColor

Shaders/Private/DeferredShadingCommon.ush, строка 198 · function

```
float3 DecodeBaseColor(float3 BaseColor)
```

AST · строки 198–202

```
201 Возвращает BaseColor
```

<a id="sym-918996"></a>

## EncodeSubsurfaceColor

Shaders/Private/DeferredShadingCommon.ush, строка 204 · function

```
float3 EncodeSubsurfaceColor(float3 SubsurfaceColor)
```

AST · строки 204–207

```
206 Возвращает sqrt(saturate(SubsurfaceColor))
```

<a id="sym-918997"></a>

## EncodeSubsurfaceProfile

Shaders/Private/DeferredShadingCommon.ush, строка 210 · function

```
float3 EncodeSubsurfaceProfile(float SubsurfaceProfile)
```

Возвращает результат float3 с аргументами SubsurfaceProfile, 0, 0. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 210–213

```
212 Возвращает float3(SubsurfaceProfile, 0, 0)
```

<a id="sym-918998"></a>

## SubsurfaceDensityFromOpacity

Shaders/Private/DeferredShadingCommon.ush, строка 216 · function

```
float SubsurfaceDensityFromOpacity(float Opacity)
```

AST · строки 216–219

```
218 Возвращает (-0.05f * log(1.0f - min(Opacity, 0.99f)))
```

<a id="sym-918999"></a>

## EncodeIndirectIrradiance

Shaders/Private/DeferredShadingCommon.ush, строка 221 · function

```
float EncodeIndirectIrradiance(float IndirectIrradiance)
```

AST · строки 221–227

```
223 Объявляет — float L = IndirectIrradiance;
224 Обновляет L операцией *= с View.PreExposure
225 Объявляет — const float LogBlackPoint = 0.00390625;
226 Возвращает log2( L + LogBlackPoint ) / 16 + 0.5
```

<a id="sym-919000"></a>

## DecodeIndirectIrradiance

Shaders/Private/DeferredShadingCommon.ush, строка 229 · function

```
float DecodeIndirectIrradiance(float IndirectIrradiance)
```

AST · строки 229–235

```
232 Объявляет — float LogL = IndirectIrradiance;
233 Объявляет — const float LogBlackPoint = 0.00390625;
234 Возвращает View.OneOverPreExposure * (exp2( LogL * 16 - 8 ) - LogBlackPoint)
```

